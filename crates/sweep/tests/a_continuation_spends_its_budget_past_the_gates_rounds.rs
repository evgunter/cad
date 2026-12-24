//! **A continuation is a new question on a surface already read**
//! (`[tolerance.measure]`, `topo::Budget`): its budget is a multiple of
//! the reading, and the rounds the validity gate already ran cost it
//! nothing. So a budget that holds a round and not the reading beside it
//! buys nothing past the reading at the door that reads the surface fresh
//! (`topo::mass_properties`), and that round past the gate's through the
//! continuation (`AtRestBody::measure`, which every Python door is).

#![allow(clippy::panic)]

use core::f64::consts::PI;

use geom_core::Tol;
use sweep::test_support::{finished, lofted_cylinder};

/// **At `readings(2.5)` the continuation refines past the reading and the
/// fresh door does not.** The lofted cylinder (radius 1, height 2) is
/// asked a resolution of ε, which its reading does not reach. Round 1 of its
/// walls costs a little over two readings: fresh, the reading leaves one
/// and a half, and the walk stops at it; continued, it fits, so the
/// bracket is narrower. Both hold `2π`.
#[test]
fn one_budget_refines_a_continuation_and_not_a_fresh_measurement() {
    let t = Tol::witness();
    let body = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let ask = || topo::Question {
        budget: topo::Budget::readings(2.5),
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
    }
    assert_eq!(
        fresh.stop,
        topo::Stop::Wall,
        "the budget ran out: {fresh:?}"
    );
    assert!(
        continued.enclosure.volume_pad < fresh.enclosure.volume_pad,
        "one budget refines past the gate's rounds and not past a fresh reading: \
         continued ±{:e}, fresh ±{:e}",
        continued.enclosure.volume_pad,
        fresh.enclosure.volume_pad
    );
}
