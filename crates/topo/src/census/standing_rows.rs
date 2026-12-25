//! **Each search of the census names the candidates that stand in it**
//! ([`geom_core::k_stats::read_candidate`]): one small body for each pass,
//! with the names its search leaves written out.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::separating::SeparatingRead;
use std::collections::BTreeMap;

use geom_core::k_stats::{Bracket, CandidateRead, MarkItem};
use geom_core::{Band, Point3, Tol, Vec3};

use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet, prism_z, set_sheet_sense};
use crate::{AtRestPolicy as _, Body};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The candidates `run` finds, by search, in the order read. Every verdict of
/// a search lies inside one of its candidates.
fn standing(run: impl FnOnce()) -> BTreeMap<&'static str, Vec<[u32; 2]>> {
    let bracket = Bracket::open();
    run();
    let marks = bracket.finish().marks;
    for pair in marks.windows(2) {
        if let [closed, next] = pair
            && closed.item == MarkItem::Closed
            && matches!(next.item, MarkItem::Named(..))
        {
            assert_eq!(
                closed.before, next.before,
                "{}: a verdict between two candidates belongs to neither",
                next.site.name
            );
        }
    }
    let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for mark in marks {
        if let MarkItem::Named(CandidateRead::Stands, pair) = mark.item {
            out.entry(mark.site.name).or_default().push(pair);
        }
    }
    out
}

/// The whole census of `body` with the region doors and no record.
fn census(body: &Body<f64>) {
    let region = Some(<f64 as crate::AtRestPolicy>::RegionLane::certified());
    let _ = super::census_and_certify(body, &Default::default(), band(), Tol::witness(), region);
}

/// Two solids of one body.
fn beside(a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    let mut body = a.clone();
    crate::graft_disjoint_all_keyed(&mut body, b).unwrap();
    body
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    brick::<f64>(x, y, z, Tol::witness())
}

const UNIT: (f64, f64) = (0.0, 1.0);

/// A wall sheet about +z through `x`, over `±u` about the seam `seam` and
/// heights `v`, its back face of the other sense.
fn wall(body: &mut Body<f64>, x: f64, (r, seam): (f64, f64), u: f64, v: (f64, f64)) {
    let frame = CylFrame {
        origin: Point3::new(x, 0.0, 0.0),
        axis: Vec3::unit_z(),
        radius: r,
        u_ref: Vec3::unit_x() * seam,
    };
    let front = cyl_wall_sheet(body, frame, (-u, u), v, Tol::witness());
    let outer = body.get_face(front).unwrap().outer;
    let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("a sheet's loop is a cycle")
    };
    let across = body.mate(first).unwrap();
    let back = body.get_half_edge(across).unwrap().parent_loop;
    let back = body.get_loop(back).unwrap().face;
    set_sheet_sense(body, back, geom_brep::FaceSense::AGAINST, Tol::witness());
}

/// A half-disc post, 0.3 in radius and half a unit high, its axis corner
/// at `at`.
fn post(at: (f64, f64, f64)) -> Body<f64> {
    crate::tier3_tests::half_disc(0.3, 0.5, at, false, Tol::witness())
}

/// A sheet of [`walls`], as [`wall`] takes it.
type Sheet = (f64, (f64, f64), f64, (f64, f64));

/// Two wall sheets of one body, filed under one solid where the row says.
fn walls(sheets: [Sheet; 2], one_solid: bool) -> Body<f64> {
    let mut body = Body::new();
    for (x, on, u, v) in sheets {
        wall(&mut body, x, on, u, v);
    }
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    if one_solid {
        body.merge_all_solids().unwrap();
    }
    body
}

/// The unit block with two triangular rings planted in its top, meeting at
/// one point.
fn two_rings_touching() -> Body<f64> {
    let tol = Tol::witness();
    let mut body = block(UNIT, UNIT, UNIT);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let outer = body.face(top).unwrap().record().outer;
    let on_top = |(he, h): (_, &crate::entity::HalfEdge)| (h.parent_loop == outer).then_some(he);
    let at = body.half_edges.iter().find_map(on_top).unwrap();
    let p = |x, y| Point3::new(x, y, 1.0);
    for rim in [
        [p(0.2, 0.2), p(0.5, 0.5), p(0.2, 0.8)],
        [p(0.5, 0.5), p(0.8, 0.2), p(0.8, 0.8)],
    ] {
        crate::test_support_fixtures::plant_ring_face(&mut body, at, &rim, tol);
    }
    body
}

/// **Every search names the candidates that stand in it**, by their places
/// in the lists it reads: a body for each pass, and for each reading of a
/// pass that finds something of its own (two planes facing one way and two
/// facing opposite ways, an edge through a face and an edge in one).
///
/// Red where any of these passes answers a candidate that stands clear: its
/// finding is made all the same, and its name is off the record.
#[test]
fn every_search_names_the_candidates_that_stand() {
    let tol = Tol::witness();
    let unit = block(UNIT, UNIT, UNIT);
    let with = |other: &Body<f64>| beside(&unit, other);
    let side = with(&block((1.0, 2.0), UNIT, UNIT));
    let groups: BTreeMap<_, u32> = side.solids().map(|(s, _)| s).zip(0..).collect();
    let (splines, _) = crate::test_support_fixtures::two_cubes_on_one_spline_edge(tol);
    let rings = two_rings_touching();
    let pad = crate::boxes::sweep_pad(band());
    let stacked = beside(&post((0.5, 0.5, 1.0)), &post((0.5, 0.5, 1.2)));
    // Inside the angle's box and outside its material: the pair the solids'
    // gate cannot part, which the probe then reads both ways.
    let notched = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    let hung = beside(
        &prism_z::<f64>(&notched, 0.0, 1.0, tol).body,
        &block((1.8, 2.2), (1.8, 2.2), (0.2, 0.8)),
    );
    let on_arc = beside(
        &post((0.0, 0.0, 0.0)),
        &block((ARC, 1.0), (ARC, 1.0), (0.5, 1.0)),
    );
    type Row<'a> = (
        &'a str,
        BTreeMap<&'static str, Vec<[u32; 2]>>,
        &'a [(&'a str, &'a [[u32; 2]])],
    );
    let of = |body: &Body<f64>| standing(|| census(body));
    let rows: &[Row<'_>] = &[
        (
            "corner on corner",
            of(&with(&block((1.0, 2.0), (1.0, 2.0), (1.0, 2.0)))),
            &[("census_vertex_vertex", &[[6, 8]])],
        ),
        (
            "an edge along an edge",
            of(&with(&block((1.0, 2.0), (1.0, 2.0), (0.5, 1.5)))),
            &[
                ("census_vertex_edge", &[[6, 16], [8, 6]]),
                ("census_edge_edge", &[[6, 16]]),
            ],
        ),
        (
            "a block resting on a face",
            of(&with(&block((0.25, 0.75), (0.25, 0.75), (1.0, 2.0)))),
            &[
                // The two faces that rest answer for the cells between them.
                ("census_vertex_face", &[]),
                ("census_edge_face", &[]),
                ("census_planar_face_pairs", &[[0, 7]]),
                ("census_backstop_solids", &[[0, 1]]),
            ],
        ),
        (
            "a wedge standing with one edge in a side",
            of(&with(
                &prism_z::<f64>(&[(1.0, 0.5), (2.0, 0.2), (2.0, 0.8)], 0.2, 0.6, tol).body,
            )),
            &[
                ("census_vertex_face", &[[8, 3], [11, 3]]),
                ("census_edge_face", &[[15, 3]]),
                ("census_planar_face_pairs", &[]),
            ],
        ),
        (
            "two blocks lapped on one floor",
            of(&with(&block((0.5, 1.5), (0.5, 1.5), UNIT))),
            &[("census_planar_face_pairs", &[[0, 6], [1, 7]])],
        ),
        (
            "a block through a face",
            of(&with(&block((0.25, 0.75), (0.25, 0.75), (0.5, 2.0)))),
            &[("census_edge_face", &[[16, 0], [17, 0], [18, 0], [19, 0]])],
        ),
        (
            "a corner on an arc",
            of(&on_arc),
            &[("census_vertex_curved_edge", &[[4, 0]])],
        ),
        (
            "a block's edges across an arc",
            of(&beside(
                &post((0.0, 0.0, 0.0)),
                &block((0.1, 1.0), (0.1, 1.0), (0.5, 1.0)),
            )),
            &[("census_curved_edge_line", &[[0, 4], [0, 7]])],
        ),
        (
            "two posts lapped on one floor",
            of(&beside(&post((0.5, 0.5, 1.0)), &post((0.6, 0.5, 1.0)))),
            &[("census_curved_edge_curved", &[[0, 2], [1, 3]])],
        ),
        (
            "a pin hung in an angle's notch, touching nothing",
            of(&hung),
            &[("census_backstop_solids", &[[0, 1]])],
        ),
        (
            "a post on a face, whose touch is named where it was found",
            of(&with(&post((0.5, 0.5, 1.0)))),
            &[("census_backstop_reaches", &[])],
        ),
        (
            "two posts run into each other at two heights",
            of(&beside(&post((0.0, 0.0, 0.0)), &post((0.1, 0.0, 0.2)))),
            &[(
                "census_backstop_reaches",
                &[[0, 1], [0, 6], [0, 7], [1, 2], [1, 4], [2, 7], [4, 6]],
            )],
        ),
        (
            "two posts on one carrier",
            of(&stacked),
            &[("census_curved_same_side", &[[2, 6]])],
        ),
        (
            "two rods touching in one solid",
            of(&walls(
                [
                    (0.0, (1.0, 1.0), 0.5, UNIT),
                    (2.0, (1.0, -1.0), 0.3, (0.2, 0.8)),
                ],
                true,
            )),
            &[("census_tangent_lines", &[[0, 2]])],
        ),
        (
            "a wall's straight edges in another of its solid",
            of(&walls(
                [
                    (0.0, (1.0, 1.0), 0.5, UNIT),
                    (0.0, (1.0, 1.0), 0.3, (0.2, 0.8)),
                ],
                true,
            )),
            &[("census_edge_in_curved_face", &[[2, 0], [3, 0]])],
        ),
        (
            "two blocks side by side, at rest",
            standing(|| {
                let _ = f64::flush_at_rest(&side, &|s| groups.get(&s).copied(), band(), tol);
            }),
            &[("census_flush_pairs", &[[0, 6], [1, 7], [2, 8], [4, 10]])],
        ),
        (
            "a cut's straight edges",
            standing(|| {
                let along = with(&block((1.0, 2.0), (1.0, 2.0), (0.5, 1.5)));
                super::collinear_overlaps(&along, band()).unwrap();
            }),
            &[("census_collinear_edges", &[[6, 16]])],
        ),
        (
            "a cut's curved edges",
            standing(|| {
                let boxed = |e| crate::boxes::edge_box(&splines, e, pad);
                let _ = super::curved_overlaps(&splines, band(), boxed);
            }),
            &[("census_curved_overlaps", &[[0, 1]])],
        ),
        (
            "two rings of one face touching",
            standing(|| {
                let _ = crate::validate::validate_geometric_structural(&rings, tol);
            }),
            &[("validate_ring_pairs", &[[1, 0]])],
        ),
    ];
    let mut wrong = Vec::new();
    for (what, left, names) in rows {
        for (search, pairs) in *names {
            let left = left.get(search).map_or(&[][..], Vec::as_slice);
            if left != *pairs {
                wrong.push(format!("{what}: {search} names {left:?}, not {pairs:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Where a post's rim meets the diagonal: `0.3 / √2` along each axis.
const ARC: f64 = 0.3 * core::f64::consts::FRAC_1_SQRT_2;

/// The whole census of `body`: its findings, the verdicts and the names it
/// leaves on the record, and the edge-face pairs its boxes handed on.
fn census_record(body: &Body<f64>) -> (Vec<crate::ValidationError>, [usize; 2], usize) {
    let tol = Tol::witness();
    let region = Some(<f64 as crate::AtRestPolicy>::RegionLane::certified());
    let mut trace = super::CensusTrace::default();
    let bracket = Bracket::open();
    let found = super::census_with(
        body,
        &Default::default(),
        band(),
        tol,
        region,
        super::CensusStrategy::Realized,
        None,
        super::Asked::Every,
        Some(&mut trace),
    );
    let log = bracket.finish();
    let names = log.marks.iter().filter(|m| m.candidate().is_some()).count();
    (
        found,
        [log.verdicts.len(), names],
        trace.ef.examined().len(),
    )
}

/// **Two solids a little past the band's edge leave the census nothing on
/// the record**: their boxes, padded by more than the gap, hand the passes
/// their pairs, and each is read clear. Two blocks; and a drum beside a
/// block, their caps on one plane facing the same way or opposite ways,
/// whose arc the region door does not walk.
///
/// Red with any pass keeping a pair it reads clear, and with the opposed
/// caps read by the region door alone.
#[test]
fn two_solids_apart_leave_the_census_nothing() {
    let gap = 1.1 * band().escalate();
    assert!(gap < 2.0 * super::sweep_pad(band()), "the boxes meet");
    let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, Tol::witness());
    let near = (1.0 + gap, 2.0);
    for (what, body) in [
        (
            "two blocks",
            beside(&block(UNIT, UNIT, UNIT), &block(near, UNIT, UNIT)),
        ),
        (
            "aligned caps",
            beside(&drum, &block(near, (-0.5, 0.5), UNIT)),
        ),
        (
            "opposed caps",
            beside(&drum, &block(near, (-0.5, 0.5), (1.0, 2.0))),
        ),
    ] {
        let (found, left, handed) = census_record(&body);
        assert!(handed > 0, "{what}: the boxes hand the passes pairs");
        assert_eq!(found, [], "{what}: nothing touches");
        assert_eq!(left, [0, 0], "{what}: every pair reads clear");
    }
}

/// What the census of a drum and `outline` under it leaves undecided, the
/// top of `outline` below the plane of the drum's foot by five bands' zeros.
fn left_under_a_drum(outline: &[(f64, f64)]) -> Vec<Option<geom_core::Predicate>> {
    let tol = Tol::witness();
    let drum = crate::test_support_fixtures::seamless_drum::<f64>(0.12, 0.5, tol);
    let top = -5.0 * band().zero();
    let body = beside(&drum, &prism_z::<f64>(outline, -1.0, top, tol).body);
    let bracket = Bracket::open();
    census(&body);
    let left = bracket.finish().escalations;
    left.iter().map(|e| e.source.predicate).collect()
}

/// **A curved pair that the backstop proves apart leaves nothing undecided,
/// though its gap along a world axis is in the band**: a drum beside a cut
/// block, its foot in the gap over the plane of the block's top. Red where
/// the axis's reading stays on the record of the pair that another parts.
#[test]
fn a_curved_pair_that_a_direction_parts_leaves_nothing_undecided() {
    let cut = [(-0.85, -0.85), (0.15, -0.85), (-0.85, 0.15)];
    assert_eq!(left_under_a_drum(&cut), []);
}

/// **One that nothing parts leaves its question undecided**: the drum in the
/// gap over the block itself. Red where the gap in the band leaves nothing.
#[test]
fn a_curved_pair_that_nothing_parts_keeps_its_gap_undecided() {
    let under = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let apart = Some(SeparatingRead::Apart.erased());
    let left = left_under_a_drum(&under);
    assert!(left.contains(&apart), "{left:?}");
}

/// **A pair with a touch on record that its heights leave undecided is asked
/// one question and is one finding**: a drum on a corner of its foot's rim,
/// tilted so little that the far side of the rim is in the gap over the block.
/// Red where the question of what parts the two is asked beside the question
/// of its touches.
#[test]
fn a_recorded_touch_with_heights_in_band_is_one_question_and_one_finding() {
    let tol = Tol::witness();
    let drum = crate::test_support_fixtures::seamless_drum::<f64>(0.12, 0.5, tol);
    // Up by five of the band's zeros across the foot, about its one corner.
    let slope = 5.0 * band().zero() / 0.24;
    let tilt =
        geom_core::Affine3::rotation_about_axis(Point3::new(0.12, 0.0, 0.0), Vec3::unit_y(), slope);
    let tilt = geom_core::test_support::rigid(&tilt, tol);
    let drum = crate::transform_rigid(&drum, &tilt).unwrap();
    let body = beside(&block((-0.5, 0.5), (-0.5, 0.5), (-1.0, 0.0)), &drum);
    let face = |is: &dyn Fn(&geom::Surface<f64>) -> bool| {
        let mut of = body.faces().map(|(f, _)| f);
        of.find(|&f| is(body.face_surface(f).unwrap())).unwrap()
    };
    let wall = face(&|s| matches!(s, geom::Surface::Cylinder { .. }));
    let top = face(&|s| {
        matches!(s, geom::Surface::Plane { frame }
            if frame.origin().z.abs() < 1e-12 && frame.axis().x == 0.0 && frame.axis().z > 0.9)
    });
    let foot = (body.vertex_points())
        .find(|(_, p)| (*p - Point3::new(0.12, 0.0, 0.0)).norm() < 1e-12)
        .unwrap()
        .0;
    let mut held = crate::ContactRecords::default();
    let corner = crate::Contact::new(&body, crate::Cell::Vertex(foot), crate::Cell::Face(top));
    held.extend([crate::Cited::new(corner.unwrap(), crate::Cites::decided(0))]);
    let region = Some(<f64 as crate::AtRestPolicy>::RegionLane::certified());
    let bracket = Bracket::open();
    let found = super::census_and_certify(&body, &held, band(), tol, region);
    let left = bracket.finish().escalations;
    let of_pair = |e: &&crate::ValidationError| {
        let named = format!("{e:?}");
        named.contains(&format!("{wall:?}")) && named.contains(&format!("{top:?}"))
    };
    let named: Vec<_> = found.iter().filter(of_pair).collect();
    assert_eq!(named.len(), 1, "{found:?}");
    let count = |name: geom_core::Predicate| {
        let asked = left.iter().filter(|e| e.source.predicate == Some(name));
        asked.count()
    };
    let stands = count(super::StandsOnRead::Stands.erased());
    assert!(stands > 0, "the premise: the heights are left undecided");
    assert_eq!(count(SeparatingRead::Apart.erased()), 0, "{left:?}");
    let undecided = (found.iter())
        .filter(|e| {
            matches!(
                e,
                crate::ValidationError::CensusUndecidable {
                    a: crate::EntityId::Face(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(stands, undecided, "{found:?}");
}
