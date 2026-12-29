//! **A continuation is a new question on a surface already read**
//! (`[tolerance.measure]`, `topo::Budget`): its budget is a multiple of
//! the reading, and the rounds the validity gate already ran cost it
//! nothing. So one reading's budget buys nothing past the reading at the
//! door that reads the surface fresh (`topo::mass_properties`), and a
//! reading's worth of refinement past the gate's rounds through the
//! continuation (`AtRestBody::measure`, which every Python door is).

#![allow(clippy::panic)]

use crate::common::{PATH, PATH_DEGREE, bowed_strip_section, stacked};
use geom_core::Tol;
use sweep::test_support::finished;

/// **At `readings(1)` the continuation refines past the reading and the
/// fresh door does not.** A bar 2 wide, 1 thick and 2 long, bowed one way
/// across and lofted through six bows, flatter with the length, at a degree that
/// the grid reads ([`PATH`]), so that its measure takes rounds, and so that a
/// reading's worth buys a round of some of its walls' cells. It is asked
/// a resolution of ε, which no budget here reaches: fresh, the budget is
/// spent on the reading and the walk stops at it; continued, it is spent
/// past the gate's rounds, so the bracket is narrower. Both hold its volume,
/// 4 ([`bowed_strip_section`]).
#[test]
fn one_readings_budget_refines_a_continuation_and_not_a_fresh_measurement() {
    let t = Tol::witness();
    let bar = sweep::loft_body::<f64>(
        &[0.4, 0.38, 0.36, 0.34, 0.32, 0.3]
            .map(|bulge| bowed_strip_section(1.0, 1.0, false, bulge)),
        &stacked(&PATH, 2.0),
        &sweep::LoftMatch::InOrder,
        PATH_DEGREE,
        t,
    )
    .unwrap_or_else(|e| panic!("the bar lofts: {e:?}"))
    .body
    .into_body();
    let body = finished("the bar", bar, t);
    let ask = || topo::Question {
        budget: topo::Budget::readings(1.0),
        ..topo::test_support::resolution(t.eps())
    };
    let fresh = topo::mass_properties(&body, t, ask())
        .unwrap_or_else(|e| panic!("the fresh question measures: {e}"));
    let continued = body
        .measure(ask())
        .unwrap_or_else(|e| panic!("the continuation measures: {e}"));
    let truth = 4.0;
    for (what, m) in [("fresh", &fresh), ("continued", &continued)] {
        let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
        assert!((v - truth).abs() <= pad, "{what}: {v} ± {pad:e} holds 4");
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
