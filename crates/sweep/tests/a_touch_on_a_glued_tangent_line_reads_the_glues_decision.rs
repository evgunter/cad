//! **An edge touching the partner only on a glued tangent line is read
//! as the touch the glue decided** (`crates/topo/README.md` C7): the
//! glue door glues two walls tangent along a ruling, and an edge of one
//! operand that meets the other's wall only where it crosses that ruling
//! (a rim with no vertex there) is split and recorded at the crossing,
//! where the edge meets the locus, rather than root-found as a graze
//! whose double root lands in band.
//!
//! Two families, each with no vertex of either operand on the ruling,
//! at rest and turned, in every op and both orders:
//!
//! - a cylinder `r = 0.3`, `z ∈ [−1, 1]`, through the plate
//!   `[−1, 1]² × [−0.5, 0]` holed by `r = 0.1` about `(0.4, 0)` (tangent
//!   outside the wall along the ruling through `(0.3, 0)`) or about
//!   `(0.2, 0)` (tangent inside), with one-segment or two-arc rims;
//! - two unit discs about `(0, 0)` and `(2, 0)`, `z ∈ [0, 1]`, kissing
//!   along the ruling through `(1, 0)`, their chart seams off it.
//!
//! Each op the material sectors read as a touch or as one sheet bounding
//! the result builds at its closed form, tier 3 and 3′ valid, with the
//! touch's record as C7 states. The op whose crescents are material owes
//! two coincident cusp edges along the ruling, which no arm builds
//! (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`),
//! and refuses typed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::{finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{
    AtRestBody, BooleanErrorKind, BooleanResult, BooleanResultKind, ContactKind, EntityId,
    ValidationError,
};

use crate::common::differential::every_op_both_orders;
use crate::common::touch_union::only_curved_within_reach;

/// Whether every 3′ finding on a union of two solids is the census's
/// cross-solid frontier for curved parts within reach of each other
/// (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`):
/// [`only_curved_within_reach`], or that backstop on face pairs across
/// the two solids beside the solid pair it leaves unexamined.
fn only_the_census_frontier(body: &AtRestBody<f64>, errs: &[ValidationError]) -> bool {
    let solid = |f| body.solid_of_face(f);
    let across = |e: &ValidationError| match e {
        ValidationError::CensusUndecidable {
            a: EntityId::Face(a),
            b: EntityId::Face(b),
            what,
            ..
        } => {
            what.starts_with("a curved face of one is within reach of the other")
                && solid(*a).is_some()
                && solid(*a) != solid(*b)
        }
        ValidationError::CensusUndecidable {
            a: EntityId::Solid(a),
            b: EntityId::Solid(b),
            what,
            ..
        } => what.starts_with("another finding left their boundaries unchecked") && a != b,
        _ => false,
    };
    only_curved_within_reach(body, errs) || errs.iter().all(across)
}

fn tol() -> Tol {
    Tol::witness()
}

/// A circle about `(cx, cy)` of radius `r` as two half arcs, its
/// vertices at azimuths `at` and `at + π`.
fn two_arcs(cx: f64, cy: f64, r: f64, at: f64) -> ProfileLoop<f64> {
    let p = |a: f64| Point2::new(cx + r * a.cos(), cy + r * a.sin());
    bulge_loop(vec![(p(at), 1.0), (p(at + PI), 1.0)])
}

/// A circle about `(cx, cy)` of radius `r` as one arc, its vertex at
/// azimuth `at`.
fn one_arc(cx: f64, cy: f64, r: f64, at: f64) -> ProfileLoop<f64> {
    profile::RawLoop::new([(
        Point2::new(cx + r * at.cos(), cy + r * at.sin()),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(cx, cy),
            radius: r,
            sweep: std::f64::consts::TAU,
        }),
    )])
}

fn square() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(1.0, 1.0), 0.0),
        (Point2::new(-1.0, 1.0), 0.0),
    ])
}

/// The turn the turned rows apply to both operands: about an axis along
/// no frame direction, so neither the ruling nor any carrier stays
/// axis-aligned.
fn turn() -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7)
}

/// `loops` on the plane `z = z0`, extruded `h` along `+z`, turned by
/// [`turn`] where `turned`.
fn solid(
    what: &str,
    loops: Vec<ProfileLoop<f64>>,
    z0: f64,
    h: f64,
    turned: bool,
) -> AtRestBody<f64> {
    let profile = Profile::new(sketch_at(z0), loops)
        .validate(tol())
        .expect("the fixture's profile validates");
    let mut body = extrude(
        &profile,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the fixture extrudes")
    .body
    .into_body();
    if turned {
        body = topo::transform_rigid(&body, &geom_core::test_support::rigid(&turn(), tol()))
            .expect("the turn is rigid");
    }
    finished(what, body, tol())
}

/// Where a pose's point lands, at rest or turned.
fn placed(p: Point3<f64>, turned: bool) -> Point3<f64> {
    if turned { turn().transform_point(p) } else { p }
}

/// Every vertex of `body` within `1e-7` of the segment `line`.
fn vertices_on(body: &topo::Body<f64>, line: [Point3<f64>; 2]) -> Vec<Point3<f64>> {
    let d = line[1] - line[0];
    body.vertices()
        .map(|(_, v)| *body.get_point(v.point).expect("a live vertex's point"))
        .filter(|&p| {
            let s = ((p - line[0]).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            (p - (line[0] + d * s)).norm() < 1e-7
        })
        .collect()
}

/// The holed-plate poses: the cylinder's rim, the hole's rim, and
/// whether the hole lies outside the cylinder's wall.
fn plate_poses() -> Vec<(&'static str, ProfileLoop<f64>, ProfileLoop<f64>, bool)> {
    vec![
        (
            "one segment, outside, the cylinder's vertex at 1",
            one_arc(0.0, 0.0, 0.3, 1.0),
            one_arc(0.4, 0.0, 0.1, 0.0),
            true,
        ),
        (
            "one segment, outside, the cylinder's vertex at π",
            one_arc(0.0, 0.0, 0.3, PI),
            one_arc(0.4, 0.0, 0.1, 0.0),
            true,
        ),
        (
            "one segment, inside",
            one_arc(0.0, 0.0, 0.3, 1.0),
            one_arc(0.2, 0.0, 0.1, PI),
            false,
        ),
        (
            "two arcs, outside",
            two_arcs(0.0, 0.0, 0.3, 1.0),
            two_arcs(0.4, 0.0, 0.1, 2.0),
            true,
        ),
        (
            "two arcs, inside",
            two_arcs(0.0, 0.0, 0.3, 1.0),
            two_arcs(0.2, 0.0, 0.1, 2.0),
            false,
        ),
    ]
}

/// **A cylinder through a holed plate, its wall tangent to the hole's
/// along a ruling with no vertex of either rim there, answers every op.**
/// The volumes are the closed forms: the cylinder `0.18π`, the plate
/// `2 − 0.005π`, their common part the cylinder's slab `0.045π` less the
/// hole where the hole lies inside it. Every op but the material
/// crescent's builds tier 3 and 3′ valid, with no record: along the
/// ruling one sheet bounds the result and the other runs through it, or
/// neither does. The material crescent's op (the plate less the
/// cylinder, the hole outside; the common part, the hole inside) owes
/// two coincident cusp edges no arm builds, and refuses at the carry of
/// the walls' face–face record.
#[test]
fn a_cylinder_through_a_hole_tangent_along_a_ruling_with_no_vertex_there_answers_every_op() {
    let (vc, vp) = (0.18 * PI, 2.0 - 0.005 * PI);
    for turned in [false, true] {
        for (name, rim, hole, outside) in plate_poses() {
            let label = format!("{name}{}", if turned { ", turned" } else { "" });
            let cylinder = solid("the cylinder", vec![rim], -1.0, 2.0, turned);
            let plate = solid("the plate", vec![square(), hole], -0.5, 0.5, turned);
            let common = if outside { 0.045 * PI } else { 0.04 * PI };
            for (op, got, want) in every_op_both_orders(&cylinder, &plate, (vc, vp, common), tol())
            {
                let label = format!("{label}, {op}");
                let crescent = if outside {
                    op == "B ∖ A"
                } else {
                    op.contains('∩')
                };
                if crescent {
                    match got {
                        Err(e) => assert_eq!(
                            e.kind(),
                            BooleanErrorKind::CarryRefused,
                            "{label}: the material crescent's refusal, got {e:?}"
                        ),
                        Ok(r) => panic!("{label}: the material crescent built {r:?}"),
                    }
                    continue;
                }
                let r = match got {
                    Ok(BooleanResult::Body(r)) => r,
                    other => panic!("{label}: a body, got {other:?}"),
                };
                let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
                assert!(
                    (v - want).abs() < 1e-9 * want,
                    "{label}: volume {v}, want {want}"
                );
                assert_eq!(
                    topo::validate_geometric(&r.body, tol()),
                    Ok(()),
                    "{label}: tier 3"
                );
                assert_eq!(
                    topo::validate_pseudomanifold(&r.body, &r.contacts, tol()),
                    Ok(()),
                    "{label}: tier 3′"
                );
                assert!(
                    r.contacts.is_empty(),
                    "{label}: no touch to record, got {:?}",
                    r.contacts
                );
            }
        }
    }
}

/// **Two discs kissing along a ruling with their chart seams off it
/// touch at every op**: each difference returns its operand, the
/// intersection is empty, and the union is the two solids, tier 3 and 3′
/// valid (3′ ending at the census's curved cross-solid backstop alone,
/// [`only_the_census_frontier`]), carrying the touch's record as C7
/// states: the face–face record of the two walls, through whose
/// interiors the ruling runs, bounded by an edge–edge record at each end,
/// where each disc's rim crosses the ruling. No vertex is left on the
/// ruling: the split the crossing layer makes there is joined again.
#[test]
fn two_discs_kissing_with_their_seams_off_the_kiss_touch_at_every_op() {
    for turned in [false, true] {
        for at in [PI / 2.0, 0.7] {
            let label = format!("seams at {at}{}", if turned { ", turned" } else { "" });
            let left = solid(
                "the left disc",
                vec![two_arcs(0.0, 0.0, 1.0, at)],
                0.0,
                1.0,
                turned,
            );
            let right = solid(
                "the right disc",
                vec![two_arcs(2.0, 0.0, 1.0, at)],
                0.0,
                1.0,
                turned,
            );
            let ruling =
                [Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)].map(|p| placed(p, turned));
            for (op, got, want) in every_op_both_orders(&left, &right, (PI, PI, 0.0), tol()) {
                let label = format!("{label}, {op}");
                if op.contains('∩') {
                    assert!(
                        matches!(got, Ok(BooleanResult::Empty)),
                        "{label}: empty, got {got:?}"
                    );
                    continue;
                }
                let r = match got {
                    Ok(BooleanResult::Body(r)) => r,
                    other => panic!("{label}: a body, got {other:?}"),
                };
                let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
                assert!(
                    (v - want).abs() < 1e-9 * want,
                    "{label}: volume {v}, want {want}"
                );
                assert_eq!(
                    topo::validate_geometric(&r.body, tol()),
                    Ok(()),
                    "{label}: tier 3"
                );
                let on = vertices_on(&r.body, ruling);
                assert!(
                    on.is_empty(),
                    "{label}: no vertex on the ruling, got {on:?}"
                );
                if op.contains('∖') {
                    assert_eq!(r.kind, BooleanResultKind::OperandA, "{label}");
                    assert!(
                        r.contacts.is_empty(),
                        "{label}: no record, got {:?}",
                        r.contacts
                    );
                    continue;
                }
                assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
                assert_eq!(r.body.solids().count(), 2, "{label}: two solids");
                let verdict = topo::validate_pseudomanifold(&r.body, &r.contacts, tol());
                assert!(
                    verdict
                        .as_ref()
                        .err()
                        .is_none_or(|errs| only_the_census_frontier(&r.body, errs)),
                    "{label}: 3′ on its records: {verdict:?}"
                );
                let mut ff = 0;
                let mut ends = Vec::new();
                for kind in r.contacts.kinds() {
                    match kind {
                        ContactKind::FaceFace(..) => ff += 1,
                        ContactKind::EdgeEdge(x, y) => ends.push((x, y)),
                        other => panic!("{label}: an unexpected record {other:?}"),
                    }
                }
                assert_eq!(ff, 1, "{label}: one face–face record, of the walls");
                assert_eq!(ends.len(), 2, "{label}: an edge–edge record at each end");
                let solid_of = |e| {
                    let edge = r.body.get_edge(e).expect("a recorded edge is live");
                    r.body
                        .face_of_half_edge(edge.he_plus)
                        .and_then(|f| r.body.solid_of_face(f))
                };
                for (x, y) in ends {
                    assert_ne!(solid_of(x), solid_of(y), "{label}: one rim per solid");
                }
            }
        }
    }
}

/// **Near the kiss, both operand orders agree.** The right disc, or the
/// plate's hole, moved off the kiss a hair apart or a hair overlapping,
/// at multiples of ε: inside the zero band the pair is the kiss, in its
/// gap it escalates, and past it the discs part or cross. Whatever an op
/// answers, it answers the same kind in both orders, and inside the band
/// it is the kiss's own answer.
#[test]
fn a_hair_off_the_kiss_answers_one_kind_in_both_orders() {
    let eps = tol().eps();
    let kind = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(r) => Ok(r.body().map(|b| b.kind)),
        Err(e) => Err(e.kind()),
    };
    let poses = |d: f64| {
        [
            (
                "the discs",
                solid(
                    "the left disc",
                    vec![two_arcs(0.0, 0.0, 1.0, 0.7)],
                    0.0,
                    1.0,
                    false,
                ),
                solid(
                    "the right disc",
                    vec![two_arcs(2.0 + d, 0.0, 1.0, 0.7)],
                    0.0,
                    1.0,
                    false,
                ),
            ),
            (
                "the plate",
                solid(
                    "the cylinder",
                    vec![one_arc(0.0, 0.0, 0.3, 1.0)],
                    -1.0,
                    2.0,
                    false,
                ),
                solid(
                    "the plate",
                    vec![square(), one_arc(0.4 + d, 0.0, 0.1, 0.0)],
                    -0.5,
                    0.5,
                    false,
                ),
            ),
        ]
    };
    let answers = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        [
            [
                kind(topo::union(a, b, tol())),
                kind(topo::union(b, a, tol())),
            ],
            [
                kind(topo::intersect(a, b, tol())),
                kind(topo::intersect(b, a, tol())),
            ],
        ]
    };
    let kissing: Vec<_> = poses(0.0).iter().map(|(_, a, b)| answers(a, b)).collect();
    for k in [0.1, 3.0, 30.0, 1e3] {
        for d in [k * eps, -k * eps] {
            for ((name, a, b), kiss) in poses(d).iter().zip(&kissing) {
                let label = format!("{name}, {d:e} off the kiss");
                let got = answers(a, b);
                for (op, [ab, ba]) in ["∪", "∩"].into_iter().zip(&got) {
                    assert_eq!(ab, ba, "{label}, {op}: one kind in both orders");
                }
                if k < 1.0 {
                    assert_eq!(&got, kiss, "{label}: inside the band, the kiss's answers");
                }
            }
        }
    }
}

/// **A round boss whose flat cap is tangent to a disc's wall touches at
/// every op**, the plane-and-cylinder line: the boss `r = 0.3` along `x`
/// over `[1, 2]`, its cap the plane `x = 1` about `(1, 0, 0.5)`, against
/// the unit disc about the `z` axis over `[0, 1]`, tangent along the
/// ruling through `(1, 0)` from `z = 0.2` to `0.8`. The cap's rim crosses
/// the ruling at both ends of the touch: once on each of two arcs whose
/// vertices are off it, or twice on one closed arc. The union is the two
/// solids carrying the face–face record of the cap and the wall, the
/// touch running through both interiors, bounded by the edge–face
/// records of the rim against the wall (one for the closed arc, which
/// holds both ends); no vertex is left on the ruling.
#[test]
fn a_flat_cap_tangent_to_a_wall_touches_at_every_op() {
    let place = Affine3::translation(Vec3::new(1.0, 0.0, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 2.0);
    for (name, rim, records) in [
        ("two arcs", two_arcs(0.0, 0.0, 0.3, PI / 2.0), 2),
        ("one closed arc", one_arc(0.0, 0.0, 0.3, PI / 2.0), 1),
    ] {
        let disc = solid(
            "the disc",
            vec![two_arcs(0.0, 0.0, 1.0, PI / 2.0)],
            0.0,
            1.0,
            false,
        );
        let boss = solid("the boss", vec![rim], 0.0, 1.0, false).into_body();
        let boss = finished(
            "the boss",
            topo::transform_rigid(&boss, &geom_core::test_support::rigid(&place, tol()))
                .expect("the placing is rigid"),
            tol(),
        );
        let ruling = [Point3::new(1.0, 0.0, 0.2), Point3::new(1.0, 0.0, 0.8)];
        for (op, got, want) in every_op_both_orders(&disc, &boss, (PI, 0.09 * PI, 0.0), tol()) {
            let label = format!("{name}, {op}");
            if op.contains('∩') {
                assert!(
                    matches!(got, Ok(BooleanResult::Empty)),
                    "{label}: empty, got {got:?}"
                );
                continue;
            }
            let r = match got {
                Ok(BooleanResult::Body(r)) => r,
                other => panic!("{label}: a body, got {other:?}"),
            };
            let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
            assert!(
                (v - want).abs() < 1e-9 * want,
                "{label}: volume {v}, want {want}"
            );
            assert_eq!(
                topo::validate_geometric(&r.body, tol()),
                Ok(()),
                "{label}: tier 3"
            );
            let on = vertices_on(&r.body, ruling);
            assert!(
                on.is_empty(),
                "{label}: no vertex on the ruling, got {on:?}"
            );
            if op.contains('∖') {
                assert_eq!(r.kind, BooleanResultKind::OperandA, "{label}");
                assert!(
                    r.contacts.is_empty(),
                    "{label}: no record, got {:?}",
                    r.contacts
                );
                continue;
            }
            assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
            // The census confirms each edge–face record by root-finding the
            // rim's double root on the wall, which escalates
            // (`work/censusread/an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root.md`).
            let confirm_graze = |e: &ValidationError| {
                matches!(
                    e,
                    ValidationError::CensusEscalated { cause }
                        if cause.predicate == Some("conic_quadric_sub_side")
                )
            };
            let verdict = topo::validate_pseudomanifold(&r.body, &r.contacts, tol());
            assert!(
                verdict.as_ref().err().is_none_or(|errs| {
                    let (grazes, rest): (Vec<_>, Vec<_>) =
                        errs.iter().cloned().partition(confirm_graze);
                    grazes.len() <= records && only_the_census_frontier(&r.body, &rest)
                }),
                "{label}: 3′ on its records: {verdict:?}"
            );
            let (mut ff, mut ef) = (0, 0);
            for kind in r.contacts.kinds() {
                match kind {
                    ContactKind::FaceFace(..) => ff += 1,
                    ContactKind::EdgeFace(..) => ef += 1,
                    other => panic!("{label}: an unexpected record {other:?}"),
                }
            }
            assert_eq!(
                ff, 1,
                "{label}: one face–face record, of the cap and the wall"
            );
            assert_eq!(ef, records, "{label}: the rim's edge–face records");
        }
    }
}

/// **A disc kissing a rod from outside it, internally tangent, answers
/// every op but its crescent's.** The disc `r = 2` about `(0, 2)`,
/// `z ∈ [0, 1]`, holds the rod `r = 1` about `(0, 1)`, `z ∈ [−1, 4]`,
/// tangent inside its wall along the ruling through the origin, with no
/// vertex of either there. The rod runs through both caps, so the join
/// divides its wall where the walls' face–face record names it: that
/// record's two faces are the operands' own, keyed apart however their
/// keys compare. The union, the common part and the rod less the disc
/// build at their closed forms, tier 3 and 3′ valid with no record; the
/// disc less the rod leaves the crescents material and refuses at the
/// carry.
#[test]
fn a_disc_round_a_rod_tangent_inside_answers_every_op_but_its_crescent() {
    let disc = solid(
        "the disc",
        vec![two_arcs(0.0, 2.0, 2.0, 0.0)],
        0.0,
        1.0,
        false,
    );
    let rod = solid(
        "the rod",
        vec![two_arcs(0.0, 1.0, 1.0, 0.0)],
        -1.0,
        5.0,
        false,
    );
    for (op, got, want) in every_op_both_orders(&disc, &rod, (4.0 * PI, 5.0 * PI, PI), tol()) {
        if op == "A ∖ B" {
            assert!(
                matches!(got, Err(ref e) if e.kind() == BooleanErrorKind::CarryRefused),
                "{op}: the material crescent's refusal, got {got:?}"
            );
            continue;
        }
        let r = match got {
            Ok(BooleanResult::Body(r)) => r,
            other => panic!("{op}: a body, got {other:?}"),
        };
        let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
        assert!(
            (v - want).abs() < 1e-9 * want,
            "{op}: volume {v}, want {want}"
        );
        assert_eq!(
            topo::validate_geometric(&r.body, tol()),
            Ok(()),
            "{op}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&r.body, &r.contacts, tol()),
            Ok(()),
            "{op}: tier 3′"
        );
        assert!(
            r.contacts.is_empty(),
            "{op}: no record, got {:?}",
            r.contacts
        );
    }
}
