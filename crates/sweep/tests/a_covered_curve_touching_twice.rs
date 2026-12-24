//! **A rim that touches a tangent wall at one of its ends and again
//! inside itself carries both touches**: three quarters of a puck with a
//! rod lying along `x` on its top. The puck's rim arc starts or ends on
//! the ruling the rod touches the top along, at `(1, 0, 0)`, and meets
//! it again at `(−1, 0, 0)`, where neither body has a vertex.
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

/// Three quarters of the puck `r = 1`, `y ∈ [−0.3, 0]`, spun by `spin`
/// about `y`: at 0 its rim arc starts at `(1, 0, 0)`, at a quarter turn
/// it ends there.
fn puck(spin: f64) -> topo::AtRestBody<f64> {
    let puck = about_y(tol(), (0.0, 1.0), (-0.3, 0.0), Some(1.5 * PI), spin, 0.0);
    topo::finish(topo::Built::of(puck), tol()).unwrap()
}

/// The rod `r = 0.25` along `x` over `[−1.5, 1.5]`, `gap` above the
/// puck's top, its seam 0.7 rad off the ruling it touches along.
fn rod(gap: f64) -> topo::AtRestBody<f64> {
    let lay = Affine3::translation(Vec3::new(0.0, 0.25 + gap, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_2);
    let rod = topo::transform_rigid(
        &about_y(tol(), (0.0, 0.25), (-1.5, 1.5), None, 0.7, 0.0),
        &geom_core::test_support::rigid(&lay, tol()),
    )
    .unwrap();
    topo::finish(topo::Built::of(rod), tol()).unwrap()
}

/// Whether a record of `r` names a vertex at `p`, or the puck's rim arc
/// through it, which the union may keep whole across the touch: of the
/// edges these poses record, only that arc has an end off `z = 0`.
fn touch_is_recorded(r: &topo::BooleanBody<f64>, p: Point3<f64>) -> bool {
    let body: &topo::Body<f64> = &r.body;
    let at = |v| {
        let (_, q) = body.vertex_points().find(|(k, _)| *k == v).unwrap();
        q
    };
    let holds = |c: topo::Cell| match c {
        topo::Cell::Vertex(v) => (at(v) - p).norm() < 1e-6,
        topo::Cell::Edge(e) => {
            let (u, v) = body.edge_vertices(e).unwrap();
            at(u).z.abs() > 0.5 || at(v).z.abs() > 0.5
        }
        topo::Cell::Face(_) => false,
    };
    r.contacts().cell_pairs().any(|(x, y)| holds(x) || holds(y))
}

/// **The inner touch is never dropped in silence**, the puck's arc
/// starting or ending on the ruling, the rod at the top or half a zero
/// band off it, in both operand orders. ∖ is its first operand and ∩ is
/// empty. ∪ carries the touch as a record, and the result gate's confirm
/// of that record is what answers today: it root-finds the rim's double
/// root on the wall and escalates
/// (`work/censusread/an-edge-face-record-ending-a-glued-line-touch-is-confirmed-by-root-finding-its-double-root.md`),
/// so the row takes that refusal too.
///
/// Mutant: the covered arc placed by its ends alone, red: ∪ builds with
/// no record at `(−1, 0, 0)`.
#[test]
fn a_rim_arc_touching_a_rod_at_an_end_and_inside_is_not_dropped() {
    let inner = Point3::new(-1.0, 0.0, 0.0);
    for gap in [0.0, 0.5 * Band::linear(tol()).unwrap().zero()] {
        let rod = rod(gap);
        for (pose, spin) in [("starts", 0.0), ("ends", FRAC_PI_2)] {
            let puck = puck(spin);
            for (order, p, q) in [("puck, rod", &puck, &rod), ("rod, puck", &rod, &puck)] {
                let what = format!("the arc {pose} on the ruling, {gap:e} off, {order}");
                match topo::union(p, q, tol()) {
                    Ok(BooleanResult::Body(u)) => assert!(
                        touch_is_recorded(&u, inner),
                        "{what}: ∪ builds with no record of the inner touch"
                    ),
                    Err(topo::BooleanError::Escalated {
                        decision: topo::BooleanDecision::Census(topo::CensusDecision::Touch),
                        diag,
                    }) if diag.predicate == Some(geom_brep::ConicQuadricRead::SubSide.key()) => {}
                    other => panic!("{what}: ∪ {other:?}"),
                }
                match topo::subtract(p, q, tol()) {
                    Ok(BooleanResult::Body(d)) => {
                        assert_eq!(d.kind, BooleanResultKind::OperandA, "{what}: ∖");
                    }
                    other => panic!("{what}: ∖ {other:?}"),
                }
                let common = topo::intersect(p, q, tol());
                assert!(
                    matches!(common, Ok(BooleanResult::Empty)),
                    "{what}: ∩ {common:?}"
                );
            }
        }
    }
}
