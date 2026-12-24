//! **A rim that touches a tangent wall at one of its ends and again
//! inside itself carries both touches**: three quarters of a puck with a
//! rod lying along `x` on its top. The puck's rim arc starts or ends on
//! the ruling the rod touches the top along, at `(1, 0, 0)`, and meets
//! it again at `(−1, 0, 0)`, where neither body has a vertex.
//!
//! The same holds of a rod nearer the puck's edge, whose ruling cuts a
//! short chord of the arc, wherever the arc starts beside that chord.
//!
//! The arc's plane is tangent to the rod's wall, so the arc lies in one
//! side of it (`topo/README.md` C4). The arms that read such a covered
//! arc against each other kind of surface have rows of their own
//! (`topo`'s `boolean/inside_touch_rows.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Band, Point3, Tol, Vec3};
use topo::{BooleanResult, BooleanResultKind};

use crate::common::operands::about_y;

fn tol() -> Tol {
    Tol::witness()
}

fn eps() -> f64 {
    Band::linear(tol()).unwrap().zero()
}

/// The point of the puck's rim at angle `a`.
fn rim(a: f64) -> Point3<f64> {
    Point3::new(a.cos(), 0.0, -a.sin())
}

/// The sector of the puck `r = 1`, `y ∈ [−0.3, 0]`, whose rim arc runs
/// from [`rim`]`(from)` through the angle `sweep`.
fn puck(from: f64, sweep: f64) -> topo::AtRestBody<f64> {
    let puck = about_y(tol(), (0.0, 1.0), (-0.3, 0.0), Some(sweep), from, 0.0);
    topo::finish(topo::Built::of(puck), tol()).unwrap()
}

/// A rod along `x` over `[−1.5, 1.5]` that touches the plane of the
/// puck's top along the line `z = −d`.
#[derive(Clone, Copy)]
struct Rod {
    r: f64,
    d: f64,
    /// How far above the puck's top it stands.
    gap: f64,
    /// Where its seam is: at [`ON_THE_RULING`] along the line it touches.
    seam: f64,
}

const ON_THE_RULING: f64 = 0.0;

/// The rod `r = 0.25` across the middle of the puck's top, its seam off
/// the ruling it touches along.
const MIDDLE: Rod = Rod {
    r: 0.25,
    d: 0.0,
    gap: 0.0,
    seam: 0.7,
};

fn rod(rod: Rod) -> topo::AtRestBody<f64> {
    let lay = Affine3::translation(Vec3::new(0.0, rod.r + rod.gap, -rod.d))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_2);
    let rod = topo::transform_rigid(
        &about_y(tol(), (0.0, rod.r), (-1.5, 1.5), None, rod.seam, 0.0),
        &geom_core::test_support::rigid(&lay, tol()),
    )
    .unwrap();
    topo::finish(topo::Built::of(rod), tol()).unwrap()
}

/// Whether `curve`, over its span, passes through `p`.
fn passes_through(curve: &geom_brep::EdgeCurve<f64>, p: Point3<f64>) -> bool {
    let (t0, t1) = curve.params();
    let off = |t: f64| (curve.carrier().eval(t) - p).norm();
    let n = 256;
    let step = (t1 - t0) / f64::from(n);
    let nearest = |a: f64, b: f64| if off(b) < off(a) { b } else { a };
    let mut at = (0..=n).map(|i| t0 + step * f64::from(i)).fold(t0, nearest);
    let mut h = step;
    for _ in 0..60 {
        h *= 0.5;
        at = [at - h, at + h]
            .into_iter()
            .map(|t| t.clamp(t0, t1))
            .fold(at, nearest);
    }
    off(at) < 10.0 * eps()
}

/// The records of `r` that may be the puck's rim arc touching at `p`: the
/// record's cells but faces all pass through `p`, and one is a vertex or a
/// curved edge. (The rod's seam runs along the line it touches, and
/// passes through every touch there.)
fn records_at(r: &topo::BooleanBody<f64>, p: Point3<f64>) -> Vec<(topo::Cell, topo::Cell)> {
    let body: &topo::Body<f64> = &r.body;
    let holds = |c: topo::Cell| match c {
        topo::Cell::Vertex(v) => {
            let (_, q) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
            (q - p).norm() < 10.0 * eps()
        }
        topo::Cell::Edge(e) => {
            passes_through(body.edge(e).unwrap().certified().expect("a curve"), p)
        }
        topo::Cell::Face(_) => true,
    };
    let of_the_arc = |c: topo::Cell| match c {
        topo::Cell::Vertex(_) => true,
        topo::Cell::Edge(e) => {
            let curve = body.edge(e).unwrap().certified();
            curve.is_some_and(|c| c.carrier().is_curved())
        }
        topo::Cell::Face(_) => false,
    };
    r.contacts()
        .cell_pairs()
        .filter(|&(x, y)| holds(x) && holds(y) && (of_the_arc(x) || of_the_arc(y)))
        .collect()
}

/// Whether `p` is strictly inside an edge of the record `pair`: a record
/// is a pair of cells, so one edge that touches one face at two such
/// points has one record for both.
fn inside_its_edge(
    r: &topo::BooleanBody<f64>,
    pair: (topo::Cell, topo::Cell),
    p: Point3<f64>,
) -> bool {
    [pair.0, pair.1].into_iter().any(|c| match c {
        topo::Cell::Edge(e) => {
            let curve = r.body.edge(e).unwrap().certified().expect("a curve");
            let (t0, t1) = curve.params();
            passes_through(curve, p)
                && [t0, t1]
                    .iter()
                    .all(|&t| (curve.carrier().eval(t) - p).norm() > 10.0 * eps())
        }
        topo::Cell::Vertex(_) | topo::Cell::Face(_) => false,
    })
}

/// ∪ of the pair in both orders: `true` where it builds, with a record at
/// each of `touches`, and `false` where it escalates.
fn unions(
    what: &str,
    puck: &topo::AtRestBody<f64>,
    rod: &topo::AtRestBody<f64>,
    touches: &[Point3<f64>],
) -> bool {
    [("puck, rod", puck, rod), ("rod, puck", rod, puck)].map(|(order, p, q)| {
        match topo::union(p, q, tol()) {
            Ok(BooleanResult::Body(u)) => {
                // An arc the union leaves whole passes through both of its
                // touches, so each takes a record of its own, the one with
                // fewer to choose from first, unless both are inside one
                // edge of one record.
                let mut at: Vec<_> = touches.iter().map(|&t| (t, records_at(&u, t))).collect();
                at.sort_by_key(|(_, records)| records.len());
                let mut taken: Vec<((topo::Cell, topo::Cell), Point3<f64>)> = Vec::new();
                for (t, records) in &at {
                    let own = records.iter().find(|&&r| {
                        taken.iter().all(|&(other, q)| {
                            other != r || inside_its_edge(&u, r, *t) && inside_its_edge(&u, r, q)
                        })
                    });
                    assert!(
                        own.is_some(),
                        "{what}, {order}: ∪ builds with no record of the touch at {t:?}: {at:?}"
                    );
                    taken.extend(own.map(|&r| (r, *t)));
                }
                true
            }
            Err(topo::BooleanError::Escalated { .. }) => false,
            other => panic!("{what}, {order}: ∪ {other:?}"),
        }
    }) == [true; 2]
}

/// ∖ of the pair is its first operand and ∩ is empty, in both orders.
fn cuts_nothing(what: &str, puck: &topo::AtRestBody<f64>, rod: &topo::AtRestBody<f64>) {
    for (order, p, q) in [("puck, rod", puck, rod), ("rod, puck", rod, puck)] {
        match topo::subtract(p, q, tol()) {
            Ok(BooleanResult::Body(d)) => {
                assert_eq!(d.kind, BooleanResultKind::OperandA, "{what}, {order}: ∖");
            }
            other => panic!("{what}, {order}: ∖ {other:?}"),
        }
        let common = topo::intersect(p, q, tol());
        assert!(
            matches!(common, Ok(BooleanResult::Empty)),
            "{what}, {order}: ∩ {common:?}"
        );
    }
}

/// **The inner touch is never dropped in silence**, the puck's arc
/// starting or ending on the ruling, the rod at the top or half a zero
/// band off it, in both operand orders. ∖ is its first operand and ∩ is
/// empty. ∪ builds with both touches on record, the rod's seam on the
/// ruling or off it. Off it, the result gate confirms the inner touch's
/// record where the arc meets the ruling.
///
/// Mutant: the covered arc placed by its ends alone, red: ∪ builds with
/// no record at `(−1, 0, 0)`.
#[test]
fn a_rim_arc_touching_a_rod_at_an_end_and_inside_is_not_dropped() {
    let touches = [rim(0.0), rim(PI)];
    for gap in [0.0, 0.5 * eps()] {
        for seam in [MIDDLE.seam, ON_THE_RULING] {
            let rod = rod(Rod {
                gap,
                seam,
                ..MIDDLE
            });
            for (pose, from) in [("starts", 0.0), ("ends", FRAC_PI_2)] {
                let puck = puck(from, 1.5 * PI);
                let what = format!("the arc {pose} on the ruling, {gap:e} off, seam at {seam}");
                assert!(unions(&what, &puck, &rod, &touches), "{what}: ∪ escalates");
                cuts_nothing(&what, &puck, &rod);
            }
        }
    }
}

/// **An end beside one touch does not hide the other.** The rod lies near
/// the puck's side, so its ruling cuts a chord off the top whose arc rises
/// `1/2` or 10 times `√ε` over it, and the puck's arc starts beside that
/// chord's end: outside it, on it, or inside, up to halfway. In band of
/// the wall the start is on it by the band alone, and the arc's one
/// meeting with the ruling may be the far one. ∪ in both orders records
/// every touch the arc holds, or escalates. Today six of the eight poses
/// build. The two that escalate start a fifth of the way in at the lower
/// rise, and a tenth outside at the higher. The row passes either way.
///
/// Mutant: the one meeting in an end's stretch taken for that end's, red.
#[test]
fn a_touch_across_a_short_chord_is_not_the_starts() {
    for rise in [0.5, 10.0].map(|k| k * eps().sqrt()) {
        let d = 1.0 - rise;
        let near = d.asin();
        let rod = rod(Rod { d, ..MIDDLE });
        for f in [-0.1, 0.0, 0.2, 1.0] {
            let from = near + f * (FRAC_PI_2 - near);
            let what = format!("rise {rise:e}, start {f} of the way in");
            let mut touches = vec![rim(PI - near)];
            if f <= 0.0 {
                touches.push(rim(near));
            }
            unions(&what, &puck(from, 1.5 * PI), &rod, &touches);
        }
    }
}

/// **A short arc that leaves the ruling holds one touch and builds**: 10
/// times `√ε` of the rim, starting or ending on the ruling of a rod of
/// radius 3, so the crossing reading answers it with the whole arc. The
/// meetings with the ruling account for it, and every op is right.
///
/// Mutant: a stretch that is the whole of an arc refused, red.
#[test]
fn a_short_arc_leaving_the_ruling_builds() {
    let d = 0.99_f64;
    let (at, sweep) = (d.asin(), 10.0 * eps().sqrt());
    let rod = rod(Rod {
        r: 3.0,
        d,
        ..MIDDLE
    });
    for (pose, from) in [("starts", at), ("ends", at - sweep)] {
        let what = format!("the short arc {pose} on the ruling");
        let puck = puck(from, sweep);
        assert!(
            unions(&what, &puck, &rod, &[rim(at)]),
            "{what}: ∪ escalates"
        );
        cuts_nothing(&what, &puck, &rod);
    }
}
