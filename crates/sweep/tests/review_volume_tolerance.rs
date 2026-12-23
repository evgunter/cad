//! **What an undetermined claim on a volume is told it would hold with is
//! the least that it would** (`docs/DESIGN.md` `[tolerance.measure]`:
//! "with the least tolerance that the claim would hold at"), on a body
//! whose volume is read by quadrature: a rational wall at ordinary size.
//!
//! Review row for PR 10159. Slow: each ask walks the wall.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use topo::{Body, HoldsAt, MassPropsError, Settle, SettleVerdict, Stop};

const NAME: &str = "review_volume_tolerance";

fn at_most(body: &Body<f64>, bound: f64, tolerance: f64) -> Result<Stop, MassPropsError> {
    let settle = Settle::AtMost {
        bound,
        tolerance,
        name: NAME,
    };
    // Raw door: the measurement's own refusal is the subject.
    topo::test_support::measure_unvalidated(
        body,
        Tol::witness(),
        settle.within(topo::test_support::pinned_budget()),
    )
    .map(|measured| measured.stop)
}

/// **A little under the tolerance it was told, the claim does not hold.**
/// A lofted rod 0.4 m in radius and 0.6 m long, held to at most its own
/// volume with no tolerance: the walk gives the claim up as soon as no
/// narrower bracket could decide it as stated, on a bracket nearly as
/// wide as what a move changes, and reads the tolerance off that bracket.
/// Stated again with nine tenths of it, the claim is refined further and
/// holds, so what was told was not the least.
///
/// Red at the PR's head: told 3.705e-9 m³, and the claim holds with
/// 0.9 and with 0.75 of it.
#[test]
fn a_little_under_what_it_was_told_the_claim_does_not_hold() {
    let tol = Tol::witness();
    let (r, h) = (0.4, 0.6);
    let circle = |s: f64| {
        bulge_loop(vec![
            (Point2::new(s, 0.0), 1.0),
            (Point2::new(-s, 0.0), 1.0),
        ])
    };
    let body = sweep::loft_body::<f64>(
        &[vec![circle(r)], vec![circle(r)]],
        &stacked_at(&[0.0, h]),
        1,
        tol,
    )
    .expect("the circle lofts")
    .body
    .into_body();
    // The bracket the walk gives the rod's own volume up on, and then the
    // claim at that bracket's middle.
    let bracket = match at_most(&body, PI * r * r * h, 0.0) {
        Err(MassPropsError::Undetermined { volume, .. }) => volume,
        other => panic!("a claim at the volume itself is undetermined: {other:?}"),
    };
    let bound = 0.5 * (bracket.0 + bracket.1);
    let (volume, change, least) = match at_most(&body, bound, 0.0) {
        Err(MassPropsError::Undetermined {
            volume,
            change,
            holds_at: HoldsAt::Tolerance(least),
            ..
        }) => (volume, change, least),
        other => panic!("a claim inside the bracket is undetermined: {other:?}"),
    };
    println!(
        "bracket {volume:?}, {:.3} of the change {change:e}; told {least:e}",
        (volume.1 - volume.0) / change
    );
    let holds = Ok(Stop::Settled(SettleVerdict::Holds(true)));
    assert_eq!(at_most(&body, bound, least), holds, "at what it was told");
    let under = at_most(&body, bound, 0.9 * least);
    assert_ne!(
        under, holds,
        "told {least:e} m³ as the least tolerance, and the claim holds with nine tenths of it"
    );
}
