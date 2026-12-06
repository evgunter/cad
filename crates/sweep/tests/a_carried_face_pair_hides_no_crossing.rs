//! **A body carrying a crossing in a pair its door touched still
//! refuses** (`[topology.tiers]`'s carry): the carvetail fold, whose
//! walls 0 and 1 cross, finished beside a holding loft built on the
//! same bottom pentagon. The finish carries the pairs it finds unchanged
//! there (the bottom cap against itself) and asks every pair with a new
//! wall, so it meets the crossing.

#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use topo::{Built, ValidationError};

/// A pentagon section.
fn pent(pts: [(f64, f64); 5]) -> Vec<ProfileLoop<f64>> {
    vec![ProfileLoop::polygon(
        pts.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// A loft from `bottom` at `z = 0` to `top` at `z = 1`, bare.
fn lofted(bottom: [(f64, f64); 5], top: [(f64, f64); 5], tol: Tol) -> topo::Body<f64> {
    let places = [0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    sweep::test_support::loft_body_construction::<f64>(&[pent(bottom), pent(top)], &places, 1, tol)
        .expect("the loft builds")
        .body
}

#[test]
fn a_crossing_in_a_pair_with_a_new_face_refuses_beside_a_carried_operand() {
    let tol = Tol::witness();
    let bottom = [
        (0.0, 0.0),
        (2.0, 0.0),
        (0.03, 0.347),
        (-2.0, 1.0),
        (-2.0, -1.0),
    ];
    let shifted = bottom.map(|(x, y)| (x + 0.25, y));
    let holding = topo::finish(Built::of(lofted(bottom, shifted, tol)), tol)
        .expect("the straight loft holds");
    let carvetail = lofted(
        bottom,
        [
            (0.0, 0.0),
            (2.0, 0.0),
            (0.03, -0.347),
            (3.0, -3.0),
            (3.0, 3.0),
        ],
        tol,
    );
    let n = carvetail.faces().count();
    let before = topo::pairs_asked_on_this_thread();
    let refused = topo::finish(Built::of(carvetail).built_from([&holding]), tol)
        .expect_err("the carvetail crosses itself");
    let asked = usize::try_from(topo::pairs_asked_on_this_thread() - before).expect("a count");
    assert!(
        asked < n * (n + 1) / 2,
        "the bottom cap's own pair is carried: {asked} of {} asked",
        n * (n + 1) / 2
    );
    assert!(
        refused
            .as_slice()
            .iter()
            .any(|f| matches!(f, ValidationError::BoundaryMeetsItself { .. })),
        "the crossing refuses where a new wall meets another: {refused:?}"
    );
}
