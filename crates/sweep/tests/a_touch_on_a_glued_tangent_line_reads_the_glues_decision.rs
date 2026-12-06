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
    AtRestBody, BooleanErrorKind, BooleanResult, BooleanResultKind, ContactKind, ValidationError,
};

use crate::common::differential::every_op_both_orders;
use crate::common::touch_union::only_the_census_frontier;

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
                    topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
                    Ok(()),
                    "{label}: tier 3′"
                );
                assert!(
                    r.contacts().is_empty(),
                    "{label}: no touch to record, got {:?}",
                    r.contacts()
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
                        r.contacts().is_empty(),
                        "{label}: no record, got {:?}",
                        r.contacts()
                    );
                    continue;
                }
                assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
                assert_eq!(r.body.solids().count(), 2, "{label}: two solids");
                let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
                assert!(
                    verdict
                        .as_ref()
                        .err()
                        .is_none_or(|errs| only_the_census_frontier(&r.body, errs)),
                    "{label}: 3′ on its records: {verdict:?}"
                );
                let mut ff = 0;
                let mut ends = Vec::new();
                for kind in r.contacts().kinds() {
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

/// The area two circles of radii `r1` and `r2` with centres `d` apart
/// share.
fn lens(r1: f64, r2: f64, d: f64) -> f64 {
    if d >= r1 + r2 {
        return 0.0;
    }
    let a1 = ((d * d + r1 * r1 - r2 * r2) / (2.0 * d * r1))
        .clamp(-1.0, 1.0)
        .acos();
    let a2 = ((d * d + r2 * r2 - r1 * r1) / (2.0 * d * r2))
        .clamp(-1.0, 1.0)
        .acos();
    let k = ((-d + r1 + r2) * (d + r1 - r2) * (d - r1 + r2) * (d + r1 + r2)).max(0.0);
    r1 * r1 * a1 + r2 * r2 * a2 - 0.5 * k.sqrt()
}

/// **Near the kiss, both operand orders agree.** The right disc, or the
/// plate's hole, moved off the kiss a hair apart or a hair overlapping,
/// at multiples of ε, in every op and both orders. Inside the zero band
/// the pair is the kiss and every op answers the kiss's own answer; in
/// the band's gap every op escalates, in both orders; past it the discs
/// part or cross. A union and a common part answer the same kind in
/// either order, and every body built holds its closed form: the discs'
/// lens, or the hole's lens with the cylinder over the plate's height.
#[test]
fn a_hair_off_the_kiss_answers_one_kind_in_both_orders() {
    let eps = tol().eps();
    let kind = |r: &Result<BooleanResult<f64>, topo::BooleanError>| match r {
        Ok(r) => Ok(r.body().map(|b| b.kind)),
        Err(e) => Err(e.kind()),
    };
    // Each pose with its operands' volumes and their common part at `d`.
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
                (PI, PI, lens(1.0, 1.0, 2.0 + d)),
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
                (
                    0.18 * PI,
                    2.0 - 0.005 * PI,
                    0.5 * (0.09 * PI - lens(0.3, 0.1, 0.4 + d)),
                ),
            ),
        ]
    };
    let answers = |(a, b, volumes): (&AtRestBody<f64>, &AtRestBody<f64>, (f64, f64, f64))| {
        every_op_both_orders(a, b, volumes, tol())
    };
    let kissing: Vec<Vec<_>> = poses(0.0)
        .iter()
        .map(|(_, a, b, v)| {
            answers((a, b, *v))
                .iter()
                .map(|(_, r, _)| kind(r))
                .collect()
        })
        .collect();
    for k in [0.1, 3.0, 30.0, 1e3] {
        for d in [k * eps, -k * eps] {
            for ((name, a, b, v), kiss) in poses(d).iter().zip(&kissing) {
                let label = format!("{name}, {d:e} off the kiss");
                let got = answers((a, b, *v));
                let kinds: Vec<_> = got.iter().map(|(_, r, _)| kind(r)).collect();
                // every_op_both_orders lists ∪ and ∩ each in both orders.
                assert_eq!(kinds[0], kinds[1], "{label}, ∪: one kind in both orders");
                assert_eq!(kinds[2], kinds[3], "{label}, ∩: one kind in both orders");
                if k < 1.0 {
                    assert_eq!(&kinds, kiss, "{label}: inside the band, the kiss's answers");
                }
                if (1.0..10.0).contains(&k) {
                    for (op, r, _) in &got {
                        assert_eq!(
                            kind(r),
                            Err(topo::BooleanErrorKind::Escalated),
                            "{label}, {op}: in the band's gap, every op escalates"
                        );
                    }
                }
                for (op, r, want) in &got {
                    if let Ok(BooleanResult::Body(r)) = r {
                        let got =
                            topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
                        assert!(
                            (got - want).abs() < 1e-9 * want.max(1.0),
                            "{label}, {op}: volume {got}, want {want}"
                        );
                    }
                }
            }
        }
    }
}

/// The boss `r = 0.3` along `x` over `[1, 2]` whose profile is `loops`,
/// its flat cap the plane `x = 1` about `(1, 0, 0.5)`: profile `y` is
/// `y`, and profile `x` runs down `z` from `0.5`.
fn boss(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    let place = Affine3::translation(Vec3::new(1.0, 0.0, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 2.0);
    let boss = solid("the boss", loops, 0.0, 1.0, false).into_body();
    finished(
        "the boss",
        topo::transform_rigid(&boss, &geom_core::test_support::rigid(&place, tol()))
            .expect("the placing is rigid"),
        tol(),
    )
}

/// The unit disc about the `z` axis over `[0, 1]`, its seams off the
/// ruling through `(1, 0)`.
fn unit_disc() -> AtRestBody<f64> {
    solid(
        "the disc",
        vec![two_arcs(0.0, 0.0, 1.0, PI / 2.0)],
        0.0,
        1.0,
        false,
    )
}

/// Whether `got` is the result gate's refusal on the census's own
/// confirm of a rim's edge–face record against the wall, which
/// root-finds the rim's double root there and escalates
/// (`work/censusread/an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root.md`).
fn the_confirm_graze(got: &Result<BooleanResult<f64>, topo::BooleanError>) -> bool {
    matches!(
        got,
        Err(topo::BooleanError::ResultInvalid { findings })
            if findings.as_slice().iter().all(|e| matches!(
                e,
                ValidationError::CensusEscalated { cause }
                    if cause.predicate == Some("conic_quadric_sub_side")
            ))
    )
}

/// **A round boss whose flat cap is tangent to a disc's wall touches at
/// every op**, the plane-and-cylinder line: [`boss`] against
/// [`unit_disc`], tangent along the ruling through `(1, 0)` from
/// `z = 0.2` to `0.8`. The cap's rim crosses the ruling at both ends of
/// the touch: once on each of two arcs whose vertices are off it, or
/// twice on one closed arc. Each difference returns its operand and the
/// common part is empty. The union is the two solids carrying the
/// face–face record of the cap and the wall, the touch running through
/// both interiors, bounded by the edge–face records of the rim against
/// the wall (one for the closed arc, which holds both ends), with no
/// vertex left on the ruling; until the census confirms those records
/// from the glue's decision, the result gate refuses it on their confirm
/// ([`the_confirm_graze`]).
#[test]
fn a_flat_cap_tangent_to_a_wall_touches_at_every_op() {
    for (name, rim, records) in [
        ("two arcs", two_arcs(0.0, 0.0, 0.3, PI / 2.0), 2),
        ("one closed arc", one_arc(0.0, 0.0, 0.3, PI / 2.0), 1),
    ] {
        let (disc, boss) = (unit_disc(), boss(vec![rim]));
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
            if op.contains('∪') && the_confirm_graze(&got) {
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
                    r.contacts().is_empty(),
                    "{label}: no record, got {:?}",
                    r.contacts()
                );
                continue;
            }
            assert_eq!(r.kind, BooleanResultKind::Assembly, "{label}");
            let verdict = topo::validate_pseudomanifold(&r.body, r.contacts(), tol());
            assert!(
                verdict
                    .as_ref()
                    .err()
                    .is_none_or(|errs| only_the_census_frontier(&r.body, errs)),
                "{label}: 3′ on its records: {verdict:?}"
            );
            let (mut ff, mut ef) = (0, 0);
            for kind in r.contacts().kinds() {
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

/// **A rim passing the glued line within the band's strip keeps the
/// crossing layer's refusal.** [`boss`] bored by `r = 0.1` about
/// `(1, 0.1 + s, 0.5)`, its vertices off the ruling, against
/// [`unit_disc`]: the bore's rim passes the ruling at `s` in the cap's
/// plane, so its least distance from the disc's wall is `s²/2`. The
/// offsets are the fixed `0`, `3e-5`, `1e-4` and `1e-3`, and two sized at
/// this ε inside the zero band (`s²/2` a tenth and six tenths of its
/// width), where the only reading that keeps the refusal is the deferral
/// the glued line does not meet. Where `s²/2` is inside the band's
/// escalation width, the rim's residual reaches the band beside the line
/// while it meets the line nowhere: the union and the common part in both
/// orders, and both differences, refuse `CurvedPierceUnsupported`, as the
/// reduction refused it before the line was read
/// (`work/tang/an-edge-within-the-band-strip-of-a-glued-line-is-not-read-as-a-touch.md`).
/// Past it the rim clears the wall: each difference returns its operand,
/// the common part is empty, and the union answers as the unbored boss's
/// does. At `s = 0` the rim is tangent to the line in the cap and meets
/// it at one point, read there.
#[test]
fn a_bore_rim_beside_the_glued_line_refuses_within_the_strip() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let (zero, escalate) = (band.zero(), band.escalate());
    let vboss = (0.09 - 0.01) * PI;
    let inside = [(0.2 * zero).sqrt(), (1.2 * zero).sqrt()];
    for s in [0.0, 3e-5, 1e-4, 1e-3, inside[0], inside[1]] {
        let boss = boss(vec![
            two_arcs(0.0, 0.0, 0.3, PI / 2.0),
            two_arcs(0.0, 0.1 + s, 0.1, 0.0),
        ]);
        let disc = unit_disc();
        let strip = s > 0.0 && 0.5 * s * s < escalate;
        for (op, got) in [
            ("disc ∪ boss", topo::union(&disc, &boss, tol())),
            ("boss ∪ disc", topo::union(&boss, &disc, tol())),
            ("disc ∩ boss", topo::intersect(&disc, &boss, tol())),
            ("boss ∩ disc", topo::intersect(&boss, &disc, tol())),
            ("disc ∖ boss", topo::subtract(&disc, &boss, tol())),
            ("boss ∖ disc", topo::subtract(&boss, &disc, tol())),
        ] {
            let label = format!("s = {s:e}, {op}");
            if strip {
                assert!(
                    matches!(got, Err(topo::BooleanError::CurvedPierceUnsupported { .. })),
                    "{label}: within the strip, the crossing layer's refusal, got {:?}",
                    got.map(|_| ())
                );
                continue;
            }
            if op.contains('∩') {
                assert!(
                    matches!(got, Ok(BooleanResult::Empty)),
                    "{label}: empty, got {:?}",
                    got.map(|_| ())
                );
                continue;
            }
            if op.contains('∪') {
                if the_confirm_graze(&got) {
                    continue;
                }
                let Ok(BooleanResult::Body(r)) = got else {
                    panic!("{label}: a body, got {:?}", got.map(|_| ()));
                };
                let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
                let want = PI + vboss;
                assert!(
                    (v - want).abs() < 1e-9 * want,
                    "{label}: volume {v}, want {want}"
                );
                continue;
            }
            let want = if op.starts_with("disc") { PI } else { vboss };
            let Ok(BooleanResult::Body(r)) = got else {
                panic!("{label}: a body, got {:?}", got.map(|_| ()));
            };
            assert_eq!(r.kind, BooleanResultKind::OperandA, "{label}");
            let v = topo::test_support::pinned_volume("the result", &r.body, tol()).volume;
            assert!(
                (v - want).abs() < 1e-9 * want,
                "{label}: volume {v}, want {want}"
            );
        }
    }
}

/// **A material crescent the locus reading reaches refuses typed at the
/// result gate.** Two poses whose difference leaves the crescents between
/// the walls material: a disc `r = 2` about the origin less a disc
/// `r = 0.8` about `(1.2, 0)` over `z ∈ [0.25, 0.75]`, tangent inside it
/// along the ruling through `(2, 0)`; and a disc `r = 2` about the origin
/// less a unit disc about `(1, 0)` over the same height, its caps
/// coplanar. Neither has a vertex on the ruling, and nothing divides the
/// inner wall, so the walls' face–face record lands. At rest and turned,
/// each difference refuses `ResultInvalid` on that record alone: the
/// finish's record reading finds the crescent material
/// (`ContactContradicted`, the tangent table's `Overlap` row). The line
/// owes two coincident cusp edges, which no arm builds
/// (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`).
#[test]
fn a_material_crescent_the_reading_reaches_refuses_typed() {
    for turned in [false, true] {
        for (name, z0, h, inner) in [
            (
                "the inner disc partway up",
                0.25,
                0.5,
                two_arcs(1.2, 0.0, 0.8, PI / 2.0),
            ),
            (
                "the caps coplanar",
                0.0,
                1.0,
                two_arcs(1.0, 0.0, 1.0, PI / 2.0),
            ),
        ] {
            let label = format!("{name}{}", if turned { ", turned" } else { "" });
            let big = solid(
                "the big disc",
                vec![two_arcs(0.0, 0.0, 2.0, PI / 2.0)],
                0.0,
                1.0,
                turned,
            );
            let small = solid("the inner disc", vec![inner], z0, h, turned);
            let got = topo::subtract(&big, &small, tol());
            assert!(
                matches!(
                    &got,
                    Err(topo::BooleanError::ResultInvalid { findings })
                        if matches!(
                            findings.as_slice(),
                            [ValidationError::ContactContradicted {
                                verdict: topo::ContactVerdict::Tangent(topo::TangentRuling::Row {
                                    row: topo::TangentRow::Overlap,
                                    ..
                                }),
                                ..
                            }]
                        )
                ),
                "{label}: the gate refuses the record on its material crescent, got {:?}",
                got.map(|_| ())
            );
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
            topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
            Ok(()),
            "{op}: tier 3′"
        );
        assert!(
            r.contacts().is_empty(),
            "{op}: no record, got {:?}",
            r.contacts()
        );
    }
}
