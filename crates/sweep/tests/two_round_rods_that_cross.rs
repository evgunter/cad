//! **Two round rods whose axes cross at right angles unite**, at radii where
//! some path to a piece of the section grazes it. Each rod is a full circle as
//! `extrude` leaves it, its seams at azimuth 0 and a half turn.
//!
//! The section winds as every decided path to it says. A path that grazes it is
//! kept undecided, and on some of these radii its search divides by nothing on
//! the way, which says nothing of the paths that decided.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult, SweepStrategy};

/// The upright rod's radius.
const WIDE: f64 = 0.6;

/// A rod of radius `r` from `at` along `u × v`, `length` long.
fn rod(at: Point3<f64>, (u, v): (Vec3<f64>, Vec3<f64>), r: f64, length: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let circle = [(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
    let plane = sketch_from_axes(at, u, v, tol);
    let body = extruded(plane, vec![bulge_loop(circle.to_vec())], length, tol);
    at_rest(&body, tol)
}

/// The volume that two rods of radii `wide` and `thin`, no wider, share.
fn shared(wide: f64, thin: f64) -> f64 {
    // Over the thin rod's disc at `x = thin·sin t`, by Simpson's rule.
    let at = |t: f64| {
        let (x, half) = (thin * t.sin(), thin * t.cos());
        4.0 * half * half * (wide * wide - x * x).sqrt()
    };
    let n = 2_000;
    let step = core::f64::consts::PI / f64::from(n);
    let sum: f64 = (0..=n)
        .map(|k| {
            let weight = match k {
                0 => 1.0,
                k if k == n => 1.0,
                k if k % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * at(f64::from(k) * step - core::f64::consts::FRAC_PI_2)
        })
        .sum();
    sum * step / 3.0
}

/// The union of the upright rod of radius [`WIDE`] and one of radius `thin`
/// across it, or the refusal.
fn united(thin: f64) -> Result<AtRestBody<f64>, String> {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let upright = rod(Point3::origin(), (x, y), WIDE, 4.0);
    let across = rod(Point3::new(0.0, -3.0, 2.0), (z, x), thin, 6.0);
    let (op, strategy) = (BooleanOp::Union, SweepStrategy::Realized);
    let made = topo::boolean_op_with(op, &upright, &across, strategy, Tol::witness());
    let made = made.map_err(|e| format!("{thin}: {e}"))?;
    match made {
        BooleanResult::Body(made) => Ok(made.body),
        BooleanResult::Empty => Err(format!("{thin}: nothing")),
    }
}

/// **The rods unite**, at a radius that refused as a ring run whose winding is
/// undecided, while a path's search that met a reading that is no number kept
/// the paths that decided from answering.
#[test]
fn two_rods_that_cross_at_right_angles_unite() {
    let body = united(0.4).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(body.shells().count(), 1);
}

/// **The rods unite at their volume**, at the radii that refused and one that
/// did not.
#[test]
fn two_rods_that_cross_unite_at_their_volume() {
    let tol = Tol::witness();
    for thin in [0.4, 0.46, 0.5, 0.599, 0.45] {
        let body = united(thin).unwrap_or_else(|e| panic!("{e}"));
        let volume = topo::test_support::pinned_volume("the rods", &body, tol).volume;
        let whole = core::f64::consts::PI * (4.0 * WIDE * WIDE + 6.0 * thin * thin);
        let want = whole - shared(WIDE, thin);
        let bound = tol.eps().max(1e-9);
        assert!(
            (volume - want).abs() < bound,
            "{thin}: {volume}, not {want}"
        );
    }
}
