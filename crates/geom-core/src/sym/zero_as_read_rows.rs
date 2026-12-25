//! **A margin whose zero is taken as read answers as an unmarked one does**
//! ([`Margin::zero_as_read`]): at every width of a box, sign for sign and
//! undecided for undecided. The two differ in the walks a zero costs.

#![allow(clippy::unwrap_used)]

use super::{ParamSymbol, Sym, SymBudget, profile, with_session};
use crate::test_support::StandIn;
use crate::{Band, Interval, Margin, Real, Sign};

type S = Sym<Interval>;

/// The margins read, `x` and `y` over the box: a zero in a spelling that
/// cancels, a constant in one, a floor clamped at zero, a definite size, and
/// one that no reading decides over a wide box.
fn margins(x: S, y: S) -> [S; 5] {
    let c = S::from_f64;
    let nothing = (x + y).powi(2) - (x.powi(2) + x * y * c(2.0) + y.powi(2));
    [
        nothing,
        nothing + c(1.0),
        (y - x - c(5.0)).max(c(0.0)),
        x + c(4.0),
        x - c(1.0),
    ]
}

/// Red where an undecided margin is left at its number (as a bound is), and
/// where a zero that the number reads is asked for its proof.
#[test]
fn a_zero_taken_as_read_answers_as_an_unmarked_margin_does() {
    let band = Band::linear(crate::Tol::witness()).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 16,
    };
    let (mut proved, mut open) = (0, 0);
    for half in [0.0, 1e-6, 1e-2, 0.5] {
        let _ = with_session(budget, || {
            let p = |id, at: f64| {
                let (lo, hi) = (at - half, at + half);
                S::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
            };
            let row = StandIn::Reading;
            for (i, m) in margins(p(1, 1.0), p(2, 2.0)).into_iter().enumerate() {
                let read = Margin::of(m).zero_as_read();
                profile::start_profile();
                let marked = crate::k_stats::decide(row, read, band).ok();
                let walked = !profile::take_profile().walk_ledger().is_empty();
                let value = crate::k_stats::decide(row, Margin::of(m), band).ok();
                assert_eq!(marked, value, "margin {i}, half width {half}");
                if half == 0.0 {
                    assert!(!walked, "margin {i}: its number says it");
                }
                proved += usize::from(walked && marked == Some(Sign::Zero));
                open += usize::from(marked.is_none());
            }
        });
    }
    assert!(proved > 0 && open > 0, "{proved} proved, {open} open");
}
