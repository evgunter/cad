//! **A continuation is a new question on a surface already read**
//! (`[tolerance.measure]`, `topo::Budget`): its budget is a multiple of
//! the reading, and the rounds the validity gate already ran cost it
//! nothing. So a budget that holds a round, and not the reading beside it,
//! buys that round through the continuation (`AtRestBody::measure`, which
//! every Python door is), and nothing past the reading at the door that
//! reads the surface fresh (`topo::mass_properties`).

#![allow(clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::Tol;
use sweep::test_support::finished;

use crate::common::try_disc_at;

/// **At `readings(2.5)` the continuation refines past the reading and the
/// fresh door does not.** The disc of radius and height 1, its walls read
/// on the grid, asked a resolution of ε, which no budget here reaches:
/// round 1 costs about two readings, so fresh the reading leaves too
/// little and the walk stops at it, and continued it fits, so the bracket
/// is narrower. Both hold `π`.
#[test]
fn one_budget_refines_a_continuation_and_not_a_fresh_measurement() {
    let t = Tol::witness();
    let body = finished(
        "the disc",
        try_disc_at(1.0, 0.0).expect("the disc lofts"),
        t,
    );
    let ask = || topo::Question {
        budget: topo::Budget::readings(2.5),
        ..topo::test_support::resolution(t.eps())
    };
    let fresh = topo::mass_properties(&body, t, ask())
        .unwrap_or_else(|e| panic!("the fresh question measures: {e}"));
    let continued = body
        .measure(ask())
        .unwrap_or_else(|e| panic!("the continuation measures: {e}"));
    let truth = PI;
    for (what, m) in [("fresh", &fresh), ("continued", &continued)] {
        let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        assert!((v - truth).abs() <= pad, "{what}: {v} ± {pad:e} holds π");
        assert_eq!(
            m.stop,
            topo::Stop::Wall,
            "{what}: the budget ran out: {m:?}"
        );
    }
    assert!(
        continued.enclosure.volume_pad < fresh.enclosure.volume_pad,
        "one budget refines past the gate's rounds and not past a fresh reading: \
         continued ±{:e}, fresh ±{:e}",
        continued.enclosure.volume_pad,
        fresh.enclosure.volume_pad
    );
}
