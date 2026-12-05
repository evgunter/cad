//! REVIEW r2 CONFIRMING PROBES (PR 7942 at a31780dc0f), public surface
//! (reaches minted with the test-support `fixture_at`).

use geom_brep::{EdgeReach, LeverBounds, SideLength};
use geom_core::{Band, Point3, Sign};

/// **K4.** A placed reach read as unplaced: `SideLength::unplaced()` is
/// public and keeps the placed (widened) bounds while dropping where the
/// ray leaves, so the pair's gap is gone.
#[test]
fn probe_a_placed_side_is_read_as_unplaced() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let o = Point3::<f64>::origin();
    let mint = Point3::new(0.0, 5e-9, 0.0);
    let exact = |l| LeverBounds::Exact(geom_core::test_support::fixture_lever(l));
    let placed: SideLength<f64> = EdgeReach::fixture_at(exact(1.0), mint).placed_at(o).into();
    let other: SideLength<f64> = EdgeReach::fixture_at(exact(1.0), o).into();
    let x = 1.2e-8;
    let with = placed.decide_levered(other, ("r2", "r2_straddle"), x, band);
    let without = placed
        .unplaced()
        .decide_levered(other, ("r2", "r2_straddle"), x, band);
    eprintln!(
        "R2C placed side: with its origin {:?}; after unplaced() {:?}",
        with.as_ref().map_err(|e| e.predicate),
        without.as_ref().map_err(|e| e.predicate)
    );
    assert!(with.is_err());
    assert_eq!(without, Ok(Sign::Positive));
}

/// **K2.** Two placed sides read at two different points: the gap is the
/// distance between their mints and nothing asks whether they are read
/// at one point (the arm asserts it; the wedge's side does not).
#[test]
fn probe_two_sides_read_at_two_points_make_a_pair() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let exact = |l| LeverBounds::Exact(geom_core::test_support::fixture_lever(l));
    let m = Point3::<f64>::origin();
    let a: SideLength<f64> = EdgeReach::fixture_at(exact(1.0), m)
        .placed_at(Point3::new(0.0, 0.0, 0.0))
        .into();
    let b: SideLength<f64> = EdgeReach::fixture_at(exact(1.0), m)
        .placed_at(Point3::new(1000.0, 0.0, 0.0))
        .into();
    let got = a.decide_levered(b, ("r2", "r2_straddle"), 1.2e-8, band);
    eprintln!("R2C two sides of one mint read 1000 apart: {:?}", got.as_ref().map_err(|e| e.predicate));
    assert_eq!(got, Ok(Sign::Positive));
}
