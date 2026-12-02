//! **A continuation is a new question on a surface already read**
//! (`[tolerance.measure]`, `topo::Budget`): its budget is a multiple of
//! the reading, and the rounds the validity gate already ran cost it
//! nothing. So one reading's budget buys nothing past the reading at the
//! door that reads the surface fresh (`topo::mass_properties`), and a
//! reading's worth of refinement past the gate's rounds through the
//! continuation (`AtRestBody::measure`, which every Python door is).

#![allow(clippy::panic)]

use core::f64::consts::PI;

use geom_core::Tol;
use sweep::test_support::{finished, lofted_cylinder};

/// **At `readings(1)` the continuation refines past the reading and the
/// fresh door does not.** The lofted cylinder (radius 1, height 2) asked
/// a resolution of ε, which no budget here reaches: fresh, the budget is
/// spent on the reading and the walk stops at it; continued, it is spent
/// past the gate's rounds, so the bracket is narrower. Both hold `2π`.
/// Measured at the default ε (`volume_pad`): `±2.776e-3` fresh against
/// `±1.544e-3` continued.
#[test]
fn one_readings_budget_refines_a_continuation_and_not_a_fresh_measurement() {
    let t = Tol::witness();
    let body = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let ask = || topo::Question {
        budget: topo::Budget::readings(1.0),
        ..topo::test_support::resolution(t.eps())
    };
    let fresh = topo::mass_properties(&body, t, ask())
        .unwrap_or_else(|e| panic!("the fresh question measures: {e}"));
    let continued = body
        .measure(ask())
        .unwrap_or_else(|e| panic!("the continuation measures: {e}"));
    let truth = 2.0 * PI;
    for (what, m) in [("fresh", &fresh), ("continued", &continued)] {
        let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        assert!((v - truth).abs() <= pad, "{what}: {v} ± {pad:e} holds 2π");
        assert_eq!(
            m.stop,
            topo::Stop::Wall,
            "{what}: the budget ran out: {m:?}"
        );
    }
    assert!(
        continued.enclosure.volume_pad < fresh.enclosure.volume_pad,
        "one reading's budget refines past the gate's rounds and not past a fresh reading: \
         continued ±{:e}, fresh ±{:e}",
        continued.enclosure.volume_pad,
        fresh.enclosure.volume_pad
    );
}
