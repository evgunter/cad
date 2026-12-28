//! **A [`Held`] computes what its scalar does, and is final only where no
//! bound went in** (the crate README, DL5.2).

#![allow(clippy::unwrap_used, clippy::float_cmp)]

use super::*;
use crate::interval::Interval;
use crate::real::Real;
use crate::sym::{Sym, SymBudget, with_session};
use crate::test_support::{RawEnds as _, fixture_lever};
use crate::{Dual, k_stats};

crate::decisions! {
    /// What this file's rows decide.
    enum HeldAsked {
        HeldRows,
    }
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn read<T: Decide, A: MarginTerms>(m: Margin<T, A>) -> Result<Decided, Indeterminate> {
    k_stats::decide_reported(HeldAsked::HeldRows, m, band()).map_err(|e| e.erased())
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

/// A parameter over `[0, 1]`.
fn over_the_unit_box() -> Sym<Interval> {
    Sym::param_over(
        crate::sym::ParamSymbol::new(test_utils::symbol_id("held_rows_box")),
        Interval::from_bounds(0.0, 1.0),
        0.0,
        1.0,
    )
}

/// A formula with every operation of [`Arithmetic`] in it.
fn formula<S: Arithmetic>(x: S, y: S, b: S) -> S {
    let folded = Arithmetic::min(x, b) + Arithmetic::max(y, b);
    let root = Arithmetic::sqrt(Arithmetic::abs(folded / b));
    -(Arithmetic::powi(root, 3) * x - y)
}

/// Each operation is the value scalar's own, over readings and a bound
/// alike: the same bits at `f64` and the same ends at `Interval`. Red
/// where an operation is swapped, reordered or rounded another way.
#[test]
fn a_held_formula_is_its_scalars_arithmetic() {
    let (x, y, b) = (0.7_f64, -1.3, 0.4);
    let at = |h: Held<f64>| Margin::held(h).reading;
    let got = formula(Held::read(x), Held::read(y), Held::bound(b));
    assert_eq!(at(got).to_bits(), formula(x, y, b).to_bits());
    let wide = Interval::from_bounds(0.6, 0.8);
    let (yi, bi) = (Interval::from_f64(y), Interval::from_f64(b));
    let got = formula(Held::read(wide), Held::read(yi), Held::bound(b));
    let ends_of = |i: Interval| (i.lo().to_bits(), i.hi().to_bits());
    assert_eq!(
        ends_of(Margin::held(got).reading),
        ends_of(formula(wide, yi, bi))
    );
    let ends = got.ends().unwrap();
    assert!(ends.lo() < at(formula(Held::read(x), Held::read(y), Held::bound(b))));
    assert!(ends.hi() > formula(x, y, b));
}

/// At a dual the reading's tangent is left at the door, so the decision
/// is the base scalar's.
#[test]
fn a_dual_enters_at_its_value() {
    let held: Held<Dual<f64>> = Held::read(Dual::new(0.25, 7.0)) - Held::bound(0.5);
    let value: f64 = Margin::held(held).reading;
    assert_eq!(value, -0.25);
}

/// **The ends of a held number at `Sym` are the read door's**: a length
/// that is one number at every member reads through its expression, a
/// bound with it, as the door reads the scalar's own spelling, and
/// narrower than its interval, two wide. Poison has none. Red where the
/// ends skip the door.
#[test]
fn the_ends_at_sym_are_the_read_doors() {
    use crate::CertifiedEnclosure as _;
    let ((), _) = with_session(budget(), || {
        type S = Sym<Interval>;
        let x = over_the_unit_box();
        let settled = (x + S::from_f64(0.25)) - x;
        let ends = (Held::<S>::read(settled) - Held::bound(0.125))
            .ends()
            .unwrap();
        let read = (settled - S::from_f64(0.125)).certified_bracket().unwrap();
        let (lo, hi) = read.pair();
        assert_eq!((ends.lo(), ends.hi()), (lo, hi));
        assert!(lo <= 0.125 && 0.125 <= hi && hi - lo < 1e-9, "{lo} {hi}");
        assert!(Held::<S>::bound(f64::NAN).ends().is_none());
    });
}

/// **A refusal is final exactly where no bound went in**, whichever
/// operand it was and whatever it was combined by, through each door. The
/// first of each is the ordinary margin's own refusal.
#[test]
fn a_refusal_is_final_only_where_no_bound_went_in() {
    type H = Held<Interval>;
    let r = |x: f64| H::read(Interval::from_f64(x));
    let b = H::bound;
    let arm = fixture_lever(Interval::from_f64(1.0));
    let plain = read(Margin::of(Interval::from_f64(5e-9))).unwrap_err();
    assert!(plain.terminal_sliver);
    let held = |h: H| read(Margin::held(h)).unwrap_err();
    for (got, is_final, what) in [
        (held(r(5e-9)), true, "a reading"),
        (held(r(3e-9) + r(2e-9)), true, "two readings"),
        (held(b(5e-9)), false, "a bound"),
        (
            held(H::bound_read(Interval::from_f64(5e-9))),
            false,
            "a bound formed at the scalar",
        ),
        (held(r(3e-9) + b(2e-9)), false, "a sum's right"),
        (held(b(3e-9) + r(2e-9)), false, "a sum's left"),
        (held(r(8e-9) - b(3e-9)), false, "a difference"),
        (held(r(5e-9) * b(1.0)), false, "a product"),
        (held(r(5e-9) / b(1.0)), false, "a quotient"),
        (held(-b(-5e-9)), false, "a negation"),
        (held(Arithmetic::min(r(5e-9), b(1.0))), false, "a min"),
        (held(Arithmetic::max(b(0.0), r(5e-9))), false, "a max"),
        (held(Arithmetic::abs(b(-5e-9))), false, "an abs"),
        (held(Arithmetic::powi(b(5e-9), 1)), false, "a power"),
        (held(Arithmetic::sqrt(b(2.5e-17))), false, "a root"),
        (
            read(Margin::held_levered(r(5e-9), arm.held_read())).unwrap_err(),
            true,
            "a read arm",
        ),
        (
            read(Margin::held_levered(
                r(5e-9),
                fixture_lever(1.0).held_bound(),
            ))
            .unwrap_err(),
            false,
            "a bound arm",
        ),
        (
            read(Margin::held_levered(b(5e-9), arm.held_read()).hull_bound()).unwrap_err(),
            false,
            "a bound over a stretch",
        ),
    ] {
        assert_eq!(got.terminal_sliver, is_final, "{what}: {got:?}");
        assert!(crate::ladder::in_band(&got), "{what} is in the band");
    }
    assert_eq!(
        read(Margin::held_levered(r(5e-9), arm.held_read()).hull_bound())
            .unwrap_err()
            .terminal_sliver,
        read(Margin::levered(Interval::from_f64(5e-9), arm).hull_bound())
            .unwrap_err()
            .terminal_sliver,
        "over a stretch with no bound, the plain margin's own"
    );
}

/// **An end of a hull at a bound arm shows only that it is past the band**:
/// a shorter arm than the number's own reads it zero, or past the band the
/// other way, with nothing shown. At an arm that is read it keeps every
/// answer. Red where a hull's terms drop the arm's.
#[test]
fn a_hull_end_at_a_bound_arm_is_positive_or_open() {
    let at = |x: f64, bound: bool| {
        let arm = fixture_lever(Interval::from_f64(1.0));
        let arm = if bound {
            fixture_lever(1.0).held_bound()
        } else {
            arm.held_read()
        };
        read(
            Margin::held_levered(Held::read(Interval::from_f64(x)), arm)
                .hull_bound()
                .lower_bound(),
        )
        .map(|d| d.sign)
    };
    for bound in [true, false] {
        assert_eq!(at(1.0, bound).unwrap(), Sign::Positive);
    }
    for (x, read) in [(0.0, Sign::Zero), (-1.0, Sign::Negative)] {
        assert_eq!(at(x, false).unwrap(), read, "a read arm, {x:e}");
        let open = at(x, true).unwrap_err();
        assert!(!open.terminal_sliver && !open.in_band(), "{x:e}: {open:?}");
    }
}

/// **Over a box a bound is a number and proves nothing**: a reading that
/// is one length at every member decides past a bound and short of it,
/// where the same bound as an iterate leaves it undecided, and a bound
/// equal to the reading gives a zero that is not proved. Red where
/// [`Held::bound`] enters by another door.
#[test]
fn over_a_box_a_bound_is_read_at_its_number() {
    let ((), _) = with_session(budget(), || {
        type S = Sym<Interval>;
        let x = over_the_unit_box();
        // `0.25` at every member, its interval two wide.
        let settled = (x + S::from_f64(0.25)) - x;
        let two = S::from_f64(2.0);
        let less = |b: f64| {
            read(Margin::held(
                (Held::<S>::read(settled) - Held::bound(b)) * Held::read(two),
            ))
        };
        assert_eq!(less(0.125).unwrap().sign, Sign::Positive);
        assert_eq!(less(0.5).unwrap().sign, Sign::Negative);
        let zero = less(0.25).unwrap();
        assert_eq!(
            (zero.sign, zero.margin.marked_proven()),
            (Sign::Zero, false)
        );
        let unknown = (settled - S::from_computed(0.125)) * two;
        assert!(read(Margin::of(unknown)).is_err(), "an iterate");
    });
}
