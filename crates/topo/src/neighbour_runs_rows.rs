//! Rows for the runs of neighbours a merge reads ([`run_is_one`],
//! [`NeighbourRuns`]): what holds a run together, what leaves it,
//! and that a run which is left is as it was.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Real, Tol, Vec3};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey};
use crate::euler::FaceSurface;
use crate::geometry::SurfaceKey;
use crate::merge_faces::{MergeCoplanarError, MergeCoplanarOutcome, SkippedRun};
use crate::neighbour_runs::{Link, NeighbourRuns, run_is_one};
use crate::test_support_fixtures::{plant_ring_face, prism_z};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn surface(body: &Body<f64>, face: FaceKey) -> SurfaceKey {
    body.get_face(face).unwrap().surface
}

fn between(body: &Body<f64>, [a, b]: [FaceKey; 2]) -> EdgeKey {
    body.edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let sides = crate::edge_faces(body, e);
            sides == [a, b] || sides == [b, a]
        })
        .expect("the faces share an edge")
}

/// [`wall_through`] `(i, y[i]·ε)`: unit-wide strips.
fn wall(y: &[f64]) -> (Body<f64>, Vec<FaceKey>) {
    let through: Vec<_> = y.iter().enumerate().map(|(i, &y)| (i as f64, y)).collect();
    wall_through(&through)
}

/// A prism over `z` in `[0, 1]` whose front wall is a row of strips through
/// the points `(x, y·ε)`, the first at x = 0, and those strips in order. The
/// strips' own edges, too flat for a corner, rest in a chart.
fn wall_through(points: &[(f64, f64)]) -> (Body<f64>, Vec<FaceKey>) {
    let n = points.len() - 1;
    let mut profile: Vec<(f64, f64)> = points.iter().map(|&(x, y)| (x, y * tol().eps())).collect();
    profile.push((points[n].0, 1.0));
    profile.push((0.0, 1.0));
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let (mut body, mut strips) = (prism.body, prism.side_faces);
    strips.truncate(n);
    for pair in strips.windows(2) {
        let edge = between(&body, [pair[0], pair[1]]);
        let chart = surface(&body, pair[0]);
        let curve = body.proven_edge(edge).certified().unwrap().clone();
        body.set_edge_curve(edge, curve.restated_in_chart(chart), tol())
            .expect("a strip's edge lies in its plane");
    }
    (body, strips)
}

/// Slopes 0.1 to 0.4 and back through a level crest 1.6ε up: every strip
/// is one plane with the next, and no strip's plane holds the wall.
const BUMP: [f64; 18] = [
    0.0, 0.0, 0.1, 0.3, 0.6, 1.0, 1.3, 1.5, 1.6, 1.6, 1.5, 1.3, 1.0, 0.6, 0.3, 0.1, 0.0, 0.0,
];

/// The one run `out` left, its faces and why.
fn left(out: &MergeCoplanarOutcome) -> (&[FaceKey], &MergeCoplanarError) {
    let [run] = &out.skipped[..] else {
        panic!("one run is left: {:?}", out.skipped);
    };
    assert_eq!(run.run, SkippedRun::Neighbours);
    (&run.faces, &run.reason)
}

/// **A face that faces the other way holds its run apart, and so does one
/// whose facing is not decided**: the class reading holds both, since one
/// plane holds every cell. A quarter of the top on its host's plane, and
/// told to face down; and a triangle narrower than ε on a plane square to
/// it, which the top's plane holds as it holds any point. Red where the
/// predicate reads the class alone.
#[test]
fn a_run_that_is_not_shown_to_face_one_way_stays() {
    let top = || {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol());
        let outer = prism.body.get_face(prism.top_face).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = prism.body.get_loop(outer).unwrap().boundary
        else {
            panic!("the top's outline is a cycle");
        };
        (prism.body, prism.top_face, first)
    };
    let (down, side) = (Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 1.0, 0.0));
    for (what, normal, wide) in [
        ("facing down", down, 1.0),
        ("square to it, and narrower than ε", side, 0.4 * tol().eps()),
    ] {
        let corners =
            [(1.0, 1.0), (2.0, 1.0), (1.5, 1.0 + wide)].map(|(x, y)| Point3::new(x, y, 1.0));
        let (mut body, host, at) = top();
        let planted = plant_ring_face(&mut body, at, &corners, tol())
            .membrane
            .face;
        // Lifts RechartStrandsDescriptions: the triangle's plane is the row, not its sides' descriptions.
        body.set_face_surface_unvouched_for_tests(
            planted,
            FaceSurface::New {
                surface: crate::Surface::Plane {
                    frame: geom::Frame::new(corners[0], normal, Vec3::new(1.0, 0.0, 0.0)),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let faces = [host, planted];
        let held = body.class_token(&faces, &[], band());
        assert!(
            matches!(&held, Ok(Some(t)) if t.kept() == surface(&body, host)),
            "{what}: the top's plane holds every cell: {held:?}"
        );
        let read = run_is_one(&body, &faces, &[], band());
        assert_eq!(
            read.err(),
            Some(MergeCoplanarError::RunFacing { faces }),
            "{what}: and the run stays"
        );
    }
}

/// **A glue inside a run that stays acts, and the run stays** (DESIGN
/// `[topology.conventions]`): the bump's first two strips, glued, are one
/// face on the first's plane, and every other strip is as it was. Red
/// where the run's reading holds the glue back, or the glue carries the run.
#[test]
fn a_glue_inside_a_run_that_stays_acts_alone() {
    let (mut body, strips) = wall(&BUMP);
    let before: Vec<SurfaceKey> = strips.iter().map(|&f| surface(&body, f)).collect();
    let out = body
        .merge_coplanar_faces_glued(&[(strips[0], strips[1])], tol())
        .expect("the glue acts");
    let [group] = &out.groups[..] else {
        panic!("one group: {:?}", out.groups);
    };
    assert_eq!(
        (group.kept, &group.absorbed[..]),
        (strips[0], &strips[1..2])
    );
    let (faces, why) = left(&out);
    assert_eq!(faces, strips, "the run is the whole wall");
    assert!(
        matches!(why, MergeCoplanarError::ClassUnheld { .. }),
        "{why:?}"
    );
    for (i, &f) in strips.iter().enumerate().filter(|&(i, _)| i != 1) {
        assert_eq!(surface(&body, f), before[i], "strip {i} keeps its record");
    }
    assert_eq!(crate::validate_geometric(&body, tol()), Ok(()));
}

/// **Two neighbours a glue leaves on one record merge, though their run
/// stays**: the bump's last strip wears the first's record, and is glued to
/// the second, which moves there beside the first. Two neighbours on one
/// side of one record are one face, which check 12 holds a body to. Red
/// where the merge joins only the links that were one before the acts.
#[test]
fn neighbours_a_glue_leaves_on_one_record_merge_in_a_run_that_stays() {
    let (mut body, strips) = wall(&BUMP);
    let (first, second, last) = (strips[0], strips[1], *strips.last().unwrap());
    let record = body.get_face(first).unwrap().clone();
    // Lifts RechartStrandsDescriptions: the last strip lies on the first's plane; its edges name the plane it leaves.
    body.set_face_surface_unvouched_for_tests(
        last,
        FaceSurface::Shared {
            key: record.surface,
            sense: record.sense,
        },
    )
    .unwrap();
    let out = body
        .merge_coplanar_faces_glued(&[(last, second)], tol())
        .expect("the glue acts");
    let [group] = &out.groups[..] else {
        panic!("one group: {:?}", out.groups);
    };
    assert_eq!((group.kept, &group.absorbed[..]), (first, &[second][..]));
    assert_eq!(left(&out).0, strips, "the run stays");
    assert_eq!(
        crate::validate::mergeable_at_rest_errors(&body, band(), tol()),
        [],
        "no two neighbours are left on one record"
    );
}

/// **A run that may be one face and whose merge refuses stays whole, with
/// the refusal it met**: a wall of two strips on one plane, the strips'
/// edge and the bottom cap's end leaning in band off them, so that the
/// kept face's boundary cannot be described. No record, vertex or edge of
/// the body moves. Red where the call refuses, or the attempt's moves are
/// kept.
#[test]
fn a_run_whose_merge_refuses_stays_whole_and_says_why() {
    let (body, kept, absorbed, _) =
        crate::merge_faces::kept_rows::wall_beside_a_leaning_neighbour(tol());
    // The run of the two flat strips alone, as if the leaning wall were
    // decided apart.
    let links = [Link {
        faces: [kept, absorbed],
        one: false,
    }];
    let mut runs = NeighbourRuns::read(&body, &links, &[], band());
    let run = runs.whole_at(kept).expect("the run may be one face");
    let before = crate::fixtures::deep_snapshot(&body);
    let (refused, why) = body
        .merged_as(&runs, &body.kind_census().unwrap().kinds, band(), tol())
        .expect("no refusal but the run's own")
        .expect_err("the kept face's boundary has an edge no reading describes");
    assert_eq!(refused, run);
    assert!(
        matches!(why, MergeCoplanarError::KeptBoundaryUndecided { .. }),
        "{why:?}"
    );
    runs.leave(run, why.clone());
    let (merged, out) = body
        .merged_as(&runs, &body.kind_census().unwrap().kinds, band(), tol())
        .unwrap()
        .expect("what is left merges nothing");
    assert!(merged.is_none(), "nothing is written");
    let (faces, reason) = left(&out);
    assert_eq!((faces, reason), (&[kept, absorbed][..], &why));
    assert_eq!(crate::fixtures::deep_snapshot(&body), before);
}

/// **Two faces of no area on one plane stay two**, through the door: the
/// pillow, whose merge would shrink its outline to a vertex. The same two
/// on one record refuse the call, since no body rests on them.
#[test]
fn a_pillow_stays_two_faces_and_on_one_record_refuses() {
    let (body, _) = crate::tier3_tests::coplanar_pillow(tol());
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let mut work = body.clone();
    let out = work.merge_coplanar_faces(tol()).expect("the run stays");
    assert!(out.groups.is_empty() && out.joins.is_empty(), "{out:?}");
    let (run, why) = left(&out);
    assert_eq!(run, faces);
    assert!(
        !matches!(
            why,
            MergeCoplanarError::ClassUnheld { .. } | MergeCoplanarError::RunFacing { .. }
        ),
        "one plane holds both, and the merge met this: {why:?}"
    );
    assert_eq!(
        crate::fixtures::deep_snapshot(&work),
        crate::fixtures::deep_snapshot(&body)
    );
    let mut shared = body;
    let host = shared.get_face(faces[0]).unwrap().clone();
    // Lifts RechartStrandsDescriptions: the two faces' one record is the row.
    shared
        .set_face_surface_unvouched_for_tests(
            faces[1],
            FaceSurface::Shared {
                key: host.surface,
                sense: host.sense,
            },
        )
        .unwrap();
    let refused = shared.merge_coplanar_faces(tol());
    assert_eq!(refused.as_ref().err(), Some(why), "the call's own refusal");
}

/// **An undecided run is an undecided question of the leaf that reads it**
/// (ERROR-DESIGN E6): at `Interval`, over a box in which a wall's bend is
/// anywhere from none to 3ε, the merge leaves the two strips and records
/// that it did not decide, so that a driver splits the box rather than
/// certifying two faces across it. Over a box where every bend is under ε
/// it merges them, with nothing undecided on the record.
#[test]
fn an_interval_leaf_that_cannot_show_a_run_records_the_question() {
    use crate::test_support_fixtures::{FaceGeometry, identity_map, prism_ops};
    use geom_core::{Interval, k_stats};
    for (bend, merges) in [(0.5, true), (3.0, false)] {
        let mut body = Body::<Interval>::new();
        let ops = prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            (0.0, 1.0),
            identity_map,
            FaceGeometry::Certified,
            tol(),
        );
        let faces = [ops.sides[0].face, ops.sides[1].face];
        // The second strip's plane turns about the fold by the box.
        let turned = body.get_face(faces[1]).unwrap().surface;
        let crate::Surface::Plane { frame } = body.get_surface(turned).unwrap() else {
            panic!("a strip is flat");
        };
        let lean = Interval::from_bounds(0.0, bend * tol().eps());
        let axis = frame.axis() + Vec3::new(lean, Interval::from_f64(0.0), Interval::from_f64(0.0));
        let fold = Point3::new(1.0, 0.0, 0.0).map(Interval::from_f64);
        let along = frame.u_ref();
        *body.surface_mut(turned).unwrap() = crate::Surface::Plane {
            frame: geom::Frame::new(fold, axis, along),
        };
        let (out, log) = k_stats::detached(|| body.merge_coplanar_faces(tol()));
        let out = out.unwrap_or_else(|e| panic!("a bend up to {bend}ε: {e:?}"));
        let undecided = !log.recorded().escalations.is_empty();
        let left = out
            .skipped
            .iter()
            .any(|s| s.run == SkippedRun::Neighbours && s.faces == faces);
        assert_eq!(
            (out.groups.len(), left, undecided),
            if merges {
                (1, false, false)
            } else {
                (0, true, true)
            },
            "a bend up to {bend}ε: {out:?}"
        );
    }
}

/// **Two faces a cut draws on one half are one, though the run they are in
/// stays** (`editor-core`'s names rest on it: `emit_topo`'s
/// `BETWEEN_SECTIONS`). A bar with a groove whose bottom line lies in the
/// cut, beside a step that falls away in two strips: the first within ε of
/// the plane, the second undecided against the first and 12ε off the plane
/// at its far side. The half below the cut has a section face on each side
/// of the groove, one run with both strips, and no plane holds the run. Red
/// where a run that stays keeps its neighbours on one record apart.
#[test]
fn two_faces_a_cut_draws_are_one_in_a_run_that_stays() {
    let eps = tol().eps();
    let profile: Vec<(f64, f64)> = [
        (-600.0, -300.0),
        (1100.0, -300.0),
        (1100.0, -12.0),
        (100.0, -0.9),
        (0.0, 0.0),
        (0.0, 300.0),
        (-100.0, 300.0),
        (-200.0, 0.0),
        (-300.0, 300.0),
        (-600.0, 300.0),
    ]
    .map(|(x, y)| (x * eps, y * eps))
    .to_vec();
    let mut body = prism_z::<f64>(&profile, 0.0, 1e5 * eps, tol()).body;
    crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
    let body = crate::test_support::finished("the grooved bar", body, tol());
    let plane = crate::test_support_fixtures::split_plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol(),
    );
    let halves = crate::splitting::split(&body, &plane, tol()).expect("the cut");
    let crate::splitting::SplitPart::Body(below) = &halves.below else {
        panic!("the half below holds the bar's foot");
    };
    let drawn: Vec<FaceKey> = below
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| halves.naming.holds_section(f))
        .collect();
    let mut runs = halves
        .naming
        .merge_skipped
        .iter()
        .filter(|(_, s)| s.run == SkippedRun::Neighbours);
    let (Some((_, run)), None) = (runs.next(), runs.next()) else {
        panic!("one run stays: {:?}", halves.naming.merge_skipped);
    };
    assert!(
        matches!(run.reason, MergeCoplanarError::ClassUnheld { .. }),
        "{:?}",
        run.reason
    );
    assert_eq!(run.faces.len(), 4, "both sections and both strips: {run:?}");
    assert_eq!(drawn.len(), 1, "one face is drawn below: {drawn:?}");
}

/// **Two spline neighbours that no reading decides stay two.** The wall's
/// two strips on nets of their own, each the strip's plane well past its
/// ends, so neither face leaves the other's patch: apart by up to 4.5ε at the
/// second strip's far edge, in the band. The merge leaves both as they are, with the reading on the record,
/// and nothing at rest refuses the pair. Under ε apart the same nets read
/// one surface. Red where the nets' answer is read as a refusal.
#[test]
fn two_spline_neighbours_undecided_stay_two() {
    use crate::boolean::PairVerdict;
    use geom_core::k_stats;
    let eps = tol().eps();
    // The plane through `(x, y)` with slope `m` in y, over a net 1 past the
    // wall every way.
    let net = |m: f64| {
        let knots =
            || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let control = [-1.0, 1.0, 11.0]
            .into_iter()
            .flat_map(|x| [-1.0, 0.5, 2.0].map(|z| Point3::new(x, m * eps * (x - 1.0), z)))
            .collect();
        let net = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap();
        crate::Surface::Nurbs(std::sync::Arc::new(net))
    };
    for (slope, stays) in [(0.05, false), (0.5, true)] {
        let (mut body, strips) = wall_through(&[(0.0, 0.0), (1.0, 0.0), (10.0, 9.0 * slope)]);
        for (&strip, m) in strips.iter().zip([0.0, slope]) {
            let key = surface(&body, strip);
            *body.surface_mut(key).unwrap() = net(m);
        }
        let read = crate::boolean::carrier_pair_decided(&body, strips[0], &body, strips[1], band());
        if !stays {
            assert!(matches!(read, Ok(Ok(PairVerdict::One(_)))), "{read:?}");
            continue;
        }
        assert!(
            matches!(read, Ok(Ok(PairVerdict::NetsUndecided(_)))),
            "{read:?}"
        );
        let before = crate::fixtures::deep_snapshot(&body);
        let (out, log) = k_stats::detached(|| body.merge_coplanar_faces(tol()));
        let out = out.expect("the strips stay");
        assert_eq!(left(&out).0, strips);
        assert!(!log.recorded().escalations.is_empty());
        assert_eq!(crate::fixtures::deep_snapshot(&body), before);
        assert!(crate::merge_faces::unmerged_pairs(&body, band(), tol()).is_empty());
    }
}
