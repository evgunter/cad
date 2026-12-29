//! **Tier 3's check 12 refuses exactly what `merge_coplanar_faces`
//! glues** (`docs/DESIGN.md`, maximal faces; Ev's PR 7891 ruling 1:
//! "maximal" means exactly what the merge leaves), on CURVED pairs: a
//! sphere dome split in two by a meridian arc, both halves on the
//! sphere's one record facing one way. The merge glues them, so check
//! 12 names that arc, and the merged body passes it. The first cut of
//! the check read planar pairs alone and finished this body (PR 7941's
//! review).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point3, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
use topo::{Body, EdgeKey, HalfEdgeKey, LoopBoundary, MergeCoplanarError, ValidationError};

/// A unit sphere's cap above `z = ½`, its chart's axis along `axis` and its
/// seam along `seam`, and its flat disc on `z = ½`, the rim cut at `y = 0`.
/// The half-edges of the cap that leave the rim's ends at `x > 0` and at
/// `x < 0` with it.
fn dome(axis: Vec3<f64>, seam: Vec3<f64>) -> (Body<f64>, [HalfEdgeKey; 2]) {
    let tol = Tol::witness();
    let h = 0.5f64;
    let r = (1.0 - h * h).sqrt();
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
    let c = Point3::new(0.0, 0.0, h);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(c + x * r, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: geom::Surface::Sphere {
                frame: geom::Frame::new(o, axis, seam),
                radius: geom::Radius::fixture(1.0, tol),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let rim = geom::Curve3::circle(c, z, geom_core::Size::fixture(r), x);
    let made = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(rim),
                0.0,
                core::f64::consts::TAU,
            )
            .unwrap(),
            FaceSurface::New {
                surface: geom::Surface::Plane {
                    frame: geom::Frame::new(c, -z, x),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    body.split_edge(made.edge, core::f64::consts::PI, tol)
        .unwrap();
    let outer = body.get_face(seed.face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the dome's loop is a cycle");
    };
    let cycle = body.loop_cycle(first).unwrap();
    let x_of = |he| {
        let v = body.get_half_edge(he).unwrap().start;
        body.get_point(body.get_vertex(v).unwrap().point).unwrap().x
    };
    let he0 = *cycle.iter().find(|&&he| x_of(he) > 0.0).unwrap();
    let he1 = *cycle.iter().find(|&&he| x_of(he) < 0.0).unwrap();
    (body, [he0, he1])
}

/// The unit sphere's great circle in the plane `y = 0`, from `+x` at zero
/// through `+z`.
fn upright() -> geom::Curve3<f64> {
    let (o, x) = (Point3::origin(), Vec3::unit_x());
    geom::Curve3::circle(o, -Vec3::unit_y(), geom_core::Size::fixture(1.0), x)
}

/// Every edge of `body` described at rest.
fn described(mut body: Body<f64>) -> Body<f64> {
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for e in edges {
        body.describe_at_rest(e, Tol::witness()).unwrap();
    }
    body
}

/// The [`dome`] with its chart's axis along `x`, so no pole lies in the cap,
/// the cap cut in two by the great circle through `(0, 0, 1)` in the
/// `xz`-plane. The split arc's key with it.
fn split_dome() -> (Body<f64>, EdgeKey) {
    let (mut body, [he0, he1]) = dome(Vec3::unit_x(), Vec3::unit_z());
    let pi = core::f64::consts::PI;
    let arc = body
        .mef(
            MefSite::Chords { he1: he0, he2: he1 },
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(upright()),
                pi / 6.0,
                5.0 * pi / 6.0,
            )
            .unwrap(),
            FaceSurface::Inherit,
            Tol::witness(),
        )
        .unwrap()
        .edge;
    (described(body), arc)
}

/// **A curved pair the merge glues is not maximal at rest**: the split
/// dome is a closed solid whose one finding is check 12's, at the
/// meridian arc; the merge kills that arc and nothing else, and its
/// result passes tier 3.
#[test]
fn a_sphere_dome_split_by_a_meridian_is_refused_where_the_merge_glues_it() {
    let tol = Tol::witness();
    let (body, arc) = split_dome();
    assert_eq!(topo::validate_closed(&body), Ok(()), "a closed solid");
    let found = topo::test_support::validate_completed(&body, tol);
    assert!(
        matches!(
            found.as_ref().map_err(Vec::as_slice),
            Err([ValidationError::MergeableFacesAtRest { edge, .. }]) if *edge == arc
        ),
        "check 12 refuses the split, at the arc, and nothing else: {found:?}"
    );
    reads_no_cover_at_a_finish(&body);
    let mut merged = body.clone();
    let outcome = merged
        .merge_coplanar_faces(tol)
        .expect("the merge glues it");
    let killed: Vec<EdgeKey> = outcome
        .groups
        .iter()
        .flat_map(|g| g.killed_edges.iter().copied())
        .collect();
    assert_eq!(killed, [arc], "the merge kills the arc and nothing else");
    assert!(outcome.skipped.is_empty(), "nothing recorded as skipped");
    assert_eq!(
        topo::test_support::validate_completed(&merged, tol),
        Ok(()),
        "what the merge leaves is maximal"
    );
}

/// Check 12 of `body` at its finish finds, and leaves on the log, what it
/// does of the body alone, its scan's balls and its trial merge's taken off
/// the finish's boxes and no cover read again.
fn reads_no_cover_at_a_finish(body: &Body<f64>) {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let [alone, finishing] = topo::test_support::check_12_both_ways(body, band, tol);
    assert_eq!((finishing.found, finishing.log), (alone.found, alone.log));
    assert!(alone.covers > 0, "the premise: the pairs ask for balls");
    assert_eq!(finishing.covers, 0);
}

/// **A dome whose chart has its pole in one half stays split.** The chart's
/// axis is the dome's own, and the cap is cut from rim to rim round the
/// pole's side: up a meridian to latitude 60°, half way round there, and
/// down the opposite one. Taking the first edge leaves the other two
/// dangling, their free ends 30° off the pole, where nothing keeps them; the
/// merged face's rim would then run once round the pole, and closes in no
/// lift of the chart. So the outline's reading leaves the run as it stands.
///
/// Red where that reading is made only after a kill that makes a ring, or
/// only on a spline chart.
#[test]
fn a_split_dome_with_its_charts_pole_in_one_half_stays_split() {
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    let (sin, cos) = (pi / 3.0).sin_cos();
    let (mut body, [he0, he1]) = dome(Vec3::unit_z(), -Vec3::unit_y());
    let arc = |circle, from, to| geom_brep::EdgeCurveSpec::arc_of_circle(circle, from, to).unwrap();
    let round = geom::Curve3::circle(
        Point3::new(0.0, 0.0, sin),
        Vec3::unit_z(),
        geom_core::Size::fixture(cos),
        Vec3::unit_x(),
    );
    let up = body
        .mev(
            MevSite::Fan { he1: he0, he2: he0 },
            Point3::new(cos, 0.0, sin),
            arc(geom_brep::StatedCurve::new(upright()), pi / 6.0, pi / 3.0),
            tol,
        )
        .unwrap();
    let across = body
        .mev(
            MevSite::Fan {
                he1: up.he_minus,
                he2: up.he_minus,
            },
            Point3::new(-cos, 0.0, sin),
            arc(geom_brep::StatedCurve::new(round), 0.0, pi),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: across.he_minus,
            he2: he1,
        },
        arc(
            geom_brep::StatedCurve::new(upright()),
            2.0 * pi / 3.0,
            5.0 * pi / 6.0,
        ),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    let mut body = described(body);
    let was = |b: &Body<f64>| (b.faces().count(), b.edges().count(), b.vertices().count());
    assert_eq!(was(&body), (3, 5, 4), "the two halves and the disc");
    let outcome = body.merge_coplanar_faces(tol).expect("a curved run skips");
    assert!(
        outcome.groups.is_empty()
            && matches!(
                &outcome.skipped[..],
                [skip] if matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. })
            ),
        "{outcome:?}"
    );
    assert_eq!(was(&body), (3, 5, 4), "the body is as it was found");
    reads_no_cover_at_a_finish(&body);
}

/// **An island with a corner on the chart's pole stays**: a dome poled inside
/// its cap, and a triangle cut out of it by two meridians and a parallel, one
/// corner on the pole. The rim gone, the cap would hold its chart's pole at no
/// vertex, which tier 3 refuses. The same island goes from the same cap with
/// the sphere poled at the rim's corner, where the outline holds the pole.
///
/// *Breaks if* the last edge of a ring goes and only one of its ends is asked,
/// or if it never goes.
#[test]
fn an_island_with_a_corner_on_the_pole_stays() {
    let tol = Tol::witness();
    let turn = core::f64::consts::PI;
    let (sin, cos) = (turn / 3.0).sin_cos();
    let corner = Vec3::new(0.75f64.sqrt(), 0.0, 0.5);
    for (axis, seam, stays) in [
        (Vec3::unit_z(), -Vec3::unit_y(), true),
        (corner, Vec3::unit_y(), false),
    ] {
        let (mut body, [he0, _]) = dome(axis, seam);
        let circle = |centre, normal, radius, from| {
            geom::Curve3::circle(centre, normal, geom_core::Size::fixture(radius), from)
        };
        let round = circle(
            Point3::new(0.0, 0.0, sin),
            Vec3::unit_z(),
            cos,
            Vec3::unit_x(),
        );
        let across = circle(Point3::origin(), Vec3::unit_x(), 1.0, Vec3::unit_y());
        let mut strut = |at, to, curve, from, until| {
            let spec = geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(curve),
                from,
                until,
            );
            let site = MevSite::Fan { he1: at, he2: at };
            body.mev(site, to, spec.unwrap(), tol).unwrap()
        };
        // Up to the parallel, along it, and up to the pole.
        let bridge = strut(
            he0,
            Point3::new(cos, 0.0, sin),
            upright(),
            turn / 6.0,
            turn / 3.0,
        );
        let base = strut(
            bridge.he_minus,
            Point3::new(0.0, cos, sin),
            round,
            0.0,
            turn / 2.0,
        );
        let up = strut(
            base.he_minus,
            Point3::new(0.0, 0.0, 1.0),
            across,
            turn / 3.0,
            turn / 2.0,
        );
        body.mef(
            MefSite::Chords {
                he1: base.he_plus,
                he2: up.he_minus,
            },
            geom_brep::EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(upright()),
                turn / 3.0,
                turn / 2.0,
            )
            .unwrap(),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
        body.kemr(bridge.he_plus, bridge.he_minus).unwrap();
        let mut body = described(body);
        assert_eq!(
            topo::validate_geometric(&body, tol),
            Ok(()),
            "a finished body"
        );
        let was = |b: &Body<f64>| (b.faces().count(), b.edges().count(), b.vertices().count());
        assert_eq!(was(&body), (3, 5, 5), "the cap, the island and the disc");
        let outcome = body.merge_coplanar_faces(tol).expect("a curved run skips");
        if stays {
            assert!(
                outcome.groups.is_empty()
                    && matches!(
                        &outcome.skipped[..],
                        [skip] if matches!(skip.reason, MergeCoplanarError::ChartVertex { .. })
                    ),
                "{outcome:?}"
            );
            assert_eq!(was(&body), (3, 5, 5), "the island stays");
        } else {
            assert!(outcome.skipped.is_empty(), "{outcome:?}");
            assert_eq!(was(&body), (2, 2, 2), "the cap and the disc");
            assert_eq!(
                topo::validate_geometric(&body, tol),
                Ok(()),
                "finished still"
            );
        }
    }
}
