//! **`NurbsSurface`'s reversal is total and exact.**
//!
//! Each door reflects through 0: the net's rows or columns reversed
//! onto that direction's knots negated, on `[−hi, −lo]`. Negation does
//! not round, so no knot vector is refused, and these rows hold both
//! doors to their contract
//! (`assert_reversal_contract`) over two populations: interior pairs
//! a user types as mirrored, and the knot vectors the kernel's own loft
//! producer mints for `k` equally spaced sections.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol};
use profile::SketchPlane;

// The contract's one statement, `geom`'s own, reached through this
// binary's helper module.
use crate::reversal_contract::assert_reversal_contract;

/// A `3 × nv` net with no symmetry of its own, on a given `knots_v`.
fn surface_on(knots_v: Vec<f64>, pv: usize) -> NurbsSurface<f64> {
    let kv = KnotVector::clamped(knots_v, pv).unwrap();
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let nv = kv.control_count();
    let mut control = Vec::new();
    let mut weights = Vec::new();
    for iu in 0..3usize {
        for iv in 0..nv {
            control.push(Point3::new(
                iu as f64 + 0.37 * iv as f64,
                (iv * iv) as f64 * 0.11 - iu as f64,
                ((iu * 7 + iv * 3) % 5) as f64 * 0.5,
            ));
            weights.push(1.0 + ((iu * 3 + iv * 5) % 7) as f64 * 0.25);
        }
    }
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// Interior pairs a user writes as mirrored about `[0, 1]`, and a
/// vector with no symmetry at all: the reflection through 0 takes every
/// one.
#[test]
fn decimal_and_asymmetric_interiors_all_reverse_exactly() {
    let pairs: [(&str, f64, f64); 8] = [
        ("thirds", 1.0 / 3.0, 2.0 / 3.0),
        ("0.1/0.9", 0.1, 0.9),
        ("0.2/0.8", 0.2, 0.8),
        ("0.3/0.7", 0.3, 0.7),
        ("0.45/0.55", 0.45, 0.55),
        ("0.4/0.6", 0.4, 0.6),
        ("0.125/0.875", 0.125, 0.875),
        ("0.25/0.75", 0.25, 0.75),
    ];
    for (name, a, b) in pairs {
        assert_reversal_contract(
            &surface_on(vec![0.0, 0.0, 0.0, a, b, 1.0, 1.0, 1.0], 2),
            name,
        );
    }
    assert_reversal_contract(
        &surface_on(vec![0.5, 0.5, 0.5, 0.5, 0.7, 1.1, 3.0, 3.0, 3.0, 3.0], 3),
        "an asymmetric cubic off the origin",
    );
}

/// The unit square, through the crate's own section helper.
fn square() -> sweep::Section {
    crate::common::quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)])
}

/// A wall of a `k`-section loft of equally spaced squares.
fn lofted_wall(k: usize) -> NurbsSurface<f64> {
    let sections: Vec<_> = (0..k).map(|_| square()).collect();
    let places: Vec<_> = (0..k)
        .map(|j| SketchPlane::xy_at(Point3::new(0.0, 0.0, j as f64)))
        .collect();
    let lofted = sweep::test_support::loft_body_on_nets::<f64>(
        &sections,
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the loft builds");
    let fk = lofted.side_faces[0][0][0][0].unwrap();
    let sk = lofted.body.get_face(fk).unwrap().surface;
    match lofted.body.get_surface(sk) {
        Ok(Surface::Nurbs(n)) => (**n).clone(),
        other => panic!("a lofted wall is a NURBS chart: {other:?}"),
    }
}

/// On the kernel's OWN producer: the walls `skin::interpolate_columns`
/// mints for `k` equally spaced sections, whose `knots_v` are averaged
/// chord parameters.
#[test]
fn a_lofted_wall_reverses_exactly_at_every_section_count() {
    for k in 3..=8usize {
        assert_reversal_contract(&lofted_wall(k), &format!("k = {k}"));
    }
}
