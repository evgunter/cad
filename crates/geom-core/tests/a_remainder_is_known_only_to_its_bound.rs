//! **[`Real::left_out`] answers a remainder known only to its bound**, at
//! each scalar by that scalar's own contract: every value within the
//! bound at an enclosure, the rule's own reading at a value scalar, and
//! no identity at a recording one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::interval::Interval;
use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds;
use geom_core::{Dual, Expression, Real, Sym, SymBudget, SymRules};

#[test]
fn an_enclosure_holds_every_value_within_the_bound() {
    for (lo, hi) in [(0.25, 0.25), (-0.25, 0.125), (-0.5, -0.25), (0.0, 0.0)] {
        let most = f64::max(-lo, hi);
        let left = Interval::from_bounds(lo, hi).left_out();
        assert!(left.lo() <= -most && most <= left.hi(), "{lo} {hi}");
        assert!(left.hi() <= most * (1.0 + f64::EPSILON), "{lo} {hi}");
    }
}

#[test]
fn a_value_scalar_reads_its_rule_and_keeps_poison() {
    assert_eq!(3.0_f64.left_out(), 0.0);
    assert!(f64::NAN.left_out().is_nan() && f64::INFINITY.left_out().is_nan());
    let dual = Dual::variable(3.0_f64).left_out();
    assert_eq!(dual.value, 0.0);
    assert_eq!(dual.deriv, 0.0);
}

/// Two remainders of one bound are two reals: their difference is not
/// the zero form, and neither is one of them.
#[test]
fn a_recording_scalar_proves_nothing_over_a_remainder() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let bound = Sym::<Interval>::from_f64(0.25);
        let (a, b) = (bound.left_out(), bound.left_out());
        for form in [a, a - b] {
            assert!(
                form.expression()
                    .and_then(Expression::proves_zero)
                    .is_none()
            );
        }
        assert!(
            (a - a)
                .expression()
                .and_then(Expression::proves_zero)
                .is_some(),
            "one remainder is itself"
        );
    });
}
