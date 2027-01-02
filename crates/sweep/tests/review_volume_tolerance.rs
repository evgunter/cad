//! **What an undetermined claim on a volume is told it would hold with is
//! the least that it would, or close to it** (`docs/DESIGN.md`
//! `[tolerance.measure]`), on a body whose volume is read by quadrature: a
//! bar lofted between two bows, sized by the run's ε.
//!
//! Slow: each ask walks the bar's walls.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::{PATH, PATH_DEGREE, grid_strip_sections, moving_strip_sections};
use geom_core::Tol;
use sweep::test_support::stacked_at;
use topo::{Body, Budget, HoldsAt, MassPropsError, Settle, SettleVerdict, Stop};

const HOLDS: Result<Stop, MassPropsError> = Ok(Stop::Settled(SettleVerdict::Holds(true)));

/// A bar `2r` wide, `r` thick and `h` long, in units of ε, and its volume:
/// bowed one way across, by other bulges at its two ends, so that its walls'
/// weights move along `v` and its measure takes rounds.
fn bar(r: f64, h: f64) -> (Body<f64>, f64) {
    let tol = Tol::witness();
    let (r, h) = (r * tol.eps(), h * tol.eps());
    let body = sweep::loft_body::<f64>(
        &moving_strip_sections(r, r, false),
        &stacked_at(&[0.0, h]),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the bar lofts")
    .body
    .into_body();
    (body, 2.0 * r * r * h)
}

/// [`bar`] with walls that the grid reads, whose rounds a budget can end.
fn grid_bar(r: f64, h: f64) -> (Body<f64>, f64) {
    let tol = Tol::witness();
    let (r, h) = (r * tol.eps(), h * tol.eps());
    let body = sweep::loft_body::<f64>(
        &grid_strip_sections(r, r, false),
        &stacked_at(&PATH.map(|z| z * h)),
        &sweep::LoftMatch::InOrder,
        PATH_DEGREE,
        tol,
    )
    .expect("the bar lofts")
    .body
    .into_body();
    (body, 2.0 * r * r * h)
}

fn asked(body: &Body<f64>, settle: Settle<f64>, budget: Budget) -> Result<Stop, MassPropsError> {
    // Raw door: the measurement's own refusal is the subject.
    topo::test_support::measure_unvalidated(body, Tol::witness(), settle.within(budget))
        .map(|measured| measured.stop)
}

fn at_most(bound: f64, tolerance: f64) -> Settle<f64> {
    Settle::AtMost {
        bound,
        tolerance,
        name: geom_core::test_support::StandIn::Reading.erased(),
    }
}

fn contains(lo: f64, hi: f64) -> Settle<f64> {
    Settle::Contains {
        lo,
        hi,
        name: geom_core::test_support::StandIn::Reading.erased(),
    }
}

/// **Told `t`, the claim holds with `t`, and not with an eighth of the
/// change under it** (and a thousandth of the change for the rounding
/// that `HoldsAt` allows itself).
#[test]
fn an_eighth_of_the_change_under_what_it_was_told_the_claim_does_not_hold() {
    let (body, volume) = bar(3e6, 4.5e6);
    let budget = topo::test_support::pinned_budget();
    let began = std::time::Instant::now();
    let (width, change, least) = match asked(&body, at_most(volume, 0.0), budget) {
        Err(MassPropsError::Undetermined {
            volume: (lo, hi),
            change,
            holds_at: HoldsAt::Tolerance(least),
            ..
        }) => (hi - lo, change, least),
        other => panic!("undetermined: {other:?}"),
    };
    println!(
        "bracket {:.4} of the change {change:e}; told {least:e}; {:?}",
        width / change,
        began.elapsed()
    );
    assert!(width <= change / 8.0, "the bracket told off is narrow");
    assert_eq!(asked(&body, at_most(volume, least), budget), HOLDS, "at it");
    let under = least - change * (1.0 / 8.0 + 1e-3);
    assert_ne!(
        asked(&body, at_most(volume, under), budget),
        HOLDS,
        "{least:e} is told, and the claim holds an eighth of the change under it"
    );
}

/// **Where the budget ends the sharpening, the claim restated under that
/// same budget holds with what it was told.** The budget is the least that
/// says the claim is undetermined, found by raising it from one reading, so
/// it ends before the bracket is sharp whatever a reading or a round costs.
#[test]
fn told_under_a_budget_that_ends_first_the_claim_holds_under_that_budget() {
    let (body, volume) = grid_bar(1e5, 5e5);
    let budget = Budget::readings(24.0);
    let (width, change, least) = match asked(&body, at_most(volume, 0.0), budget) {
        Err(MassPropsError::Undetermined {
            volume: (lo, hi),
            change,
            holds_at: HoldsAt::Tolerance(least),
            ..
        }) => (hi - lo, change, least),
        other => panic!("undetermined: {other:?}"),
    };
    println!(
        "{budget:?}: bracket {:.4} of the change; told {least:e}",
        width / change
    );
    assert!(width > change / 8.0, "the budget ended first");
    assert_eq!(
        asked(&body, at_most(volume, least), budget),
        HOLDS,
        "at what it was told, under the budget it was told under"
    );
}

/// **A containment is told a range that it holds with, and not one an
/// eighth of the change narrower at either end.**
#[test]
fn a_containment_holds_with_the_range_it_is_told_and_no_narrower() {
    let (body, volume) = bar(3e6, 4.5e6);
    let budget = topo::test_support::pinned_budget();
    let (change, lo, hi) = match asked(&body, contains(volume, volume), budget) {
        Err(MassPropsError::Undetermined {
            change,
            holds_at: HoldsAt::Range { lo, hi },
            volume,
            ..
        }) => {
            println!(
                "bracket {:.4} of the change {change:e}; told [{lo:e}, {hi:e}]",
                (volume.1 - volume.0) / change
            );
            (change, lo, hi)
        }
        other => panic!("undetermined: {other:?}"),
    };
    assert_eq!(asked(&body, contains(lo, hi), budget), HOLDS, "at it");
    let by = change * (1.0 / 8.0 + 1e-3);
    assert_ne!(
        asked(&body, contains(lo + by, hi), budget),
        HOLDS,
        "low end"
    );
    assert_ne!(
        asked(&body, contains(lo, hi - by), budget),
        HOLDS,
        "high end"
    );
}
