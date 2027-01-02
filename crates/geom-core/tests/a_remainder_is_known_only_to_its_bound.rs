//! **[`Real::left_out`] answers a remainder known only to its bound**, at
//! each scalar by that scalar's own contract: every value within the
//! bound at an enclosure, the rule's own reading at a value scalar, and
//! no identity at a recording one.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::interval::Interval;
use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds;
use geom_core::{
    Dual, DualInterval, Expression, ParamSymbol, Real, RestsOn, Sym, SymBudget, SymRules,
};

/// What a remainder rests on at a scalar that carries no tangent, which
/// does not ask.
fn unasked<T>() -> RestsOn<T> {
    panic!("a scalar with no tangent asks what a remainder rests on")
}

#[test]
fn an_enclosure_holds_every_value_within_the_bound() {
    for (lo, hi) in [(0.25, 0.25), (-0.25, 0.125), (-0.5, -0.25), (0.0, 0.0)] {
        let most = f64::max(-lo, hi);
        let left = Interval::from_bounds(lo, hi).left_out(unasked);
        assert!(left.lo() <= -most && most <= left.hi(), "{lo} {hi}");
        assert!(left.hi() <= most * (1.0 + f64::EPSILON), "{lo} {hi}");
    }
}

#[test]
fn a_value_scalar_reads_its_rule_and_keeps_poison() {
    assert_eq!(3.0_f64.left_out(unasked), 0.0);
    assert!(f64::NAN.left_out(unasked).is_nan() && f64::INFINITY.left_out(unasked).is_nan());
    let x = Dual::variable(3.0_f64);
    let dual = x.left_out(|| RestsOn::unbounded([x]));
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
        let (a, b) = (bound.left_out(unasked), bound.left_out(unasked));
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

/// **A dual over an enclosure holds the remainder's rate** in each slot by
/// every number that it names, either way; where none of them moves, by
/// nothing; and where one moves whose slope is not bounded or is no number,
/// by the whole line. The remainder's own bound may be nothing. Under `Sym`
/// too.
///
/// Mutants: a slope, or how a number moves, read at its middle or its least
/// over the box; a slope taken with its sign; the first number alone; the slope
/// times the bound; an unbounded number that stands still read as moving.
#[test]
fn a_duals_remainder_has_the_rate_it_is_bounded_by() {
    let i = Interval::from_f64;
    let (x, y) = (
        DualInterval::new(i(2.0), i(3.0)),
        DualInterval::new(i(5.0), i(-0.5)),
    );
    let still = DualInterval::constant(i(7.0));
    let c = |x: f64| DualInterval::constant(i(x));
    let ends = |rests: RestsOn<DualInterval>| {
        let of = |bound: DualInterval| bound.left_out(|| rests.clone()).deriv;
        let (none, some) = (of(c(0.0)), of(c(0.25)));
        assert_eq!((none.lo(), none.hi()), (some.lo(), some.hi()));
        (none.lo(), none.hi())
    };
    let holds = |(lo, hi): (f64, f64), most: f64| {
        assert!(lo <= -most && most <= hi, "[{lo}, {hi}] holds {most}");
        assert!(hi <= most * (1.0 + 1e-14) && -lo <= most * (1.0 + 1e-14));
    };
    holds(ends(RestsOn::at_most(c(-2.0), [x, still])), 6.0);
    // The most that either is over the box.
    let range = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
    let wide = DualInterval::constant(range(0.0, 2.0));
    let tilts = DualInterval::new(i(2.0), range(-4.0, 1.0));
    holds(ends(RestsOn::at_most(wide, [tilts])), 8.0);
    let both = RestsOn::at_most(c(2.0), [x]).and(RestsOn::at_most(c(4.0), [y]));
    holds(ends(both), 8.0);
    assert_eq!(ends(RestsOn::unbounded([still, still])), (0.0, 0.0));
    let line = (f64::NEG_INFINITY, f64::INFINITY);
    assert_eq!(ends(RestsOn::unbounded([still, y])), line);
    assert_eq!(ends(RestsOn::at_most(c(1.0) / c(0.0), [x])), line);

    let name = ParamSymbol::new(test_utils::symbol_id("moved"));
    let moved = Sym::param(name, x);
    let sym = Sym::from_f64(0.0).left_out(|| RestsOn::at_most(Sym::from_f64(2.0), [moved]));
    holds((sym.value().deriv.lo(), sym.value().deriv.hi()), 6.0);
}
