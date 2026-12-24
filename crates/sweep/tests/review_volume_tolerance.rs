//! **What an undetermined claim on a volume is told it would hold with is
//! the least that it would, or close to it** (`docs/DESIGN.md`
//! `[tolerance.measure]`: "with the least tolerance that the claim would
//! hold at"), on a body whose volume is read by quadrature: a rod lofted
//! between two circles, sized by the run's ε.
//!
//! Slow: each ask walks the rod's wall.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::stacked_at;
use topo::{Body, Budget, HoldsAt, MassPropsError, Settle, SettleVerdict, Stop};

const HOLDS: Result<Stop, MassPropsError> = Ok(Stop::Settled(SettleVerdict::Holds(true)));

/// A rod `r` in radius and `h` long, in units of ε, and its volume.
fn rod(r: f64, h: f64) -> (Body<f64>, f64) {
    let tol = Tol::witness();
    let (r, h) = (r * tol.eps(), h * tol.eps());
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
    (body, PI * r * r * h)
}

fn at_most(
    body: &Body<f64>,
    bound: f64,
    tolerance: f64,
    budget: Budget,
) -> Result<Stop, MassPropsError> {
    let settle = Settle::AtMost {
        bound,
        tolerance,
        name: "review_volume_tolerance",
    };
    // Raw door: the measurement's own refusal is the subject.
    topo::test_support::measure_unvalidated(body, Tol::witness(), settle.within(budget))
        .map(|measured| measured.stop)
}

/// The bracket's width, the change and the tolerance `body` is told when
/// it is held to at most its own `volume` and no more.
fn told(body: &Body<f64>, volume: f64, budget: Budget) -> (f64, f64, f64) {
    match at_most(body, volume, 0.0, budget) {
        Err(MassPropsError::Undetermined {
            volume: (lo, hi),
            change,
            holds_at: HoldsAt::Tolerance(least),
            ..
        }) => {
            println!(
                "bracket {:.4} of the change {change:e}; told {least:e}",
                (hi - lo) / change
            );
            (hi - lo, change, least)
        }
        other => panic!("a claim at the volume itself is undetermined: {other:?}"),
    }
}

/// **The claim holds at what it is told, and not at a quarter of the
/// change under it**: the number is over the least by an eighth of the
/// change at most, so twice that is under it. The verdict itself is
/// settled on a bracket wider than the change is.
///
/// Red where the number is read off the round that settles the verdict.
#[test]
fn a_little_under_what_it_was_told_the_claim_does_not_hold() {
    let (body, volume) = rod(4e8, 6e8);
    let budget = topo::test_support::pinned_budget();
    let (_, change, least) = told(&body, volume, budget);
    assert_eq!(at_most(&body, volume, least, budget), HOLDS, "at it");
    let under = at_most(&body, volume, least - change / 4.0, budget);
    assert_ne!(under, HOLDS, "{least:e} is told as the least");
}

/// **A budget that ends while the number is refined leaves the claim
/// undetermined**, told off the bracket it reached: a tolerance that the
/// claim holds with, though not so near the least.
///
/// Red where the spent budget makes the settled verdict `Undecided`.
#[test]
fn a_budget_that_ends_first_leaves_the_claim_undetermined() {
    let (body, volume) = rod(1e7, 5e7);
    let (width, change, least) = told(&body, volume, Budget::readings(128.0));
    assert!(
        width > change / 8.0,
        "the budget ended before the number was close: {width:e} of {change:e}"
    );
    let pinned = topo::test_support::pinned_budget();
    assert_eq!(at_most(&body, volume, least, pinned), HOLDS, "at it");
    let (_, _, closer) = told(&body, volume, pinned);
    assert!(closer < least, "a larger budget tells {closer:e}");
}
