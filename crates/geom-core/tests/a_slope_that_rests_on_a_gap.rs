//! **A form that holds only while a gap stays zero has no slope along what
//! opens the gap** (`Decide::slope_resting_on`): the slope is unknown there,
//! in that slot alone, and every value keeps its bits.
#![allow(clippy::unwrap_used, clippy::float_cmp, clippy::panic)]

use geom_core::scalar_map::slope_resting_on;
use geom_core::{
    Arc2, Band, Decide, Dual, Dual64, DualInterval, Interval, Point2, Real, Slots, TangentSlot, Tol,
};

#[test]
fn a_slope_is_unknown_only_where_the_gap_moves() {
    let x = Dual64::new(2.0, 3.0);
    for (slope, known) in [
        (0.0, true),
        (-0.0, true),
        (1e-300, false),
        (-1.0, false),
        (f64::NAN, false),
        (f64::INFINITY, false),
    ] {
        // The gap's value is not read: it is the tolerance's to have read.
        for gap in [0.0, 0.3e-9] {
            let got = x.slope_resting_on(Dual64::new(gap, slope));
            assert_eq!(got.value.to_bits(), x.value.to_bits());
            assert_eq!(got.deriv == 3.0, known, "a gap of slope {slope}");
            assert_eq!(got.deriv.is_nan(), !known, "a gap of slope {slope}");
            // No arithmetic gives an unknown slope back as a known one.
            assert_eq!((got * Dual64::constant(0.0)).deriv.is_nan(), !known);
            let band = Band::linear(Tol::witness()).unwrap();
            assert_eq!(
                got.sign_within(band).unwrap(),
                x.sign_within(band).unwrap(),
                "a verdict reads the value"
            );
        }
    }
}

/// Each slot answers for its own parameter.
#[test]
fn a_slot_whose_parameter_leaves_the_gap_alone_keeps_its_slope() {
    let seeded = |v: f64, k: usize| Dual::<f64, Slots<f64, 4>>::seeded(v, TangentSlot(k)).unwrap();
    let (a, b) = (seeded(1.0, 0), seeded(1.0, 1));
    let got = (a + b + seeded(5.0, 2)).slope_resting_on(a - b);
    let slot = |k| got.slot(TangentSlot(k)).unwrap();
    assert!(slot(0).is_nan() && slot(1).is_nan());
    assert_eq!((slot(2), slot(3)), (1.0, 0.0));
    // Two sizes that move together open no gap.
    let same = (a + a).slope_resting_on(a - a);
    assert_eq!(same.slot(TangentSlot(0)), Some(2.0));
}

/// Over an enclosure the gap has to be still at every member.
#[test]
fn an_enclosed_slope_is_known_only_at_the_point_zero() {
    let x = DualInterval::new(Interval::from_f64(2.0), Interval::from_f64(3.0));
    for (lo, hi, known) in [(0.0, 0.0, true), (0.0, 1e-300, false), (-1.0, 1.0, false)] {
        let gap = DualInterval::new(Interval::from_f64(0.0), Interval::from_bounds(lo, hi));
        let got = x.slope_resting_on(gap);
        assert_eq!(got.deriv.is_certified(), known, "[{lo}, {hi}]");
        assert_eq!(format!("{:?}", got.value), format!("{:?}", x.value));
        let zeroed = got * DualInterval::constant(Interval::from_f64(0.0));
        assert_eq!(zeroed.deriv.is_certified(), known, "[{lo}, {hi}]");
    }
}

/// A record's numbers each answer, and a scalar with no derivative reads
/// nothing.
#[test]
fn a_records_every_number_answers() {
    let arc = Arc2 {
        centre: Point2::new(Dual64::new(1.0, 2.0), Dual64::constant(0.0)),
        radius: Dual64::new(3.0, 1.0),
        sweep: Dual64::constant(1.0),
    };
    let still = slope_resting_on(&arc, Dual64::constant(0.0));
    assert_eq!((still.centre.x.deriv, still.radius.deriv), (2.0, 1.0));
    let moved = slope_resting_on(&arc, Dual64::new(0.0, 1.0));
    for (n, was) in [
        (moved.centre.x, arc.centre.x),
        (moved.centre.y, arc.centre.y),
        (moved.radius, arc.radius),
        (moved.sweep, arc.sweep),
    ] {
        assert!(n.deriv.is_nan());
        assert_eq!(n.value.to_bits(), was.value.to_bits());
    }
    assert_eq!(2.5_f64.slope_resting_on(1.0), 2.5);
}

/// **A factor of an exact zero need have no slope** (`Decide::weighed_by`):
/// the product's is the weight's own over the factor's value. A weight that
/// is not exactly zero, or only holds zero, reads the factor's slope.
#[test]
fn a_factor_of_an_exact_zero_need_have_no_slope() {
    let product = |w: Dual64, x: Dual64| (w * x.weighed_by(w)).deriv;
    let unknown = Dual64::new(3.0, f64::NAN);
    for w in [0.0, -0.0] {
        assert_eq!(product(Dual64::new(w, 2.0), unknown), 6.0);
    }
    assert!(product(Dual64::new(1e-300, 2.0), unknown).is_nan());
    assert_eq!(product(Dual64::new(0.5, 2.0), Dual64::new(3.0, 4.0)), 8.0);

    let pt = |x: f64| Interval::from_bounds(x, x);
    let open = Interval::from_bounds(-1.0, 1.0) / Interval::from_bounds(-1.0, 1.0);
    let product = |w: Interval| {
        let w = DualInterval::new(w, pt(2.0));
        (w * DualInterval::new(pt(3.0), open).weighed_by(w)).deriv
    };
    assert!(product(pt(0.0)).is_bounded());
    assert!(!product(Interval::from_bounds(-1e-9, 1e-9)).is_bounded());
}
