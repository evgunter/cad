//! Reviewer rows for the place node ([`Numbered::Place`](super::Numbered::Place),
//! [`Real::from_place`]): each of the read door's two methods alone, a
//! place the session did not mint, a `select` whose decision is a place,
//! the point reading, each scalar's own step, and the door's sign against
//! members' own.

use super::super::{ParamSymbol, Sym, SymBudget, SymRules, point, with_session_rules};
use super::*;
use crate::predicate::Band;
use crate::real::Expression;
use crate::test_support::RawEnds as _;
use crate::tolerance::Tol;

type S = Sym<Interval>;

/// The two numbers a run holds for its whole box
/// ([`Numbered`](super::Numbered)): a place at `x`, and a margin's bound.
fn numbered(x: f64) -> [S; 2] {
    [S::from_place(x), S::bound(Interval::from_f64(x), x)]
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("a linear band")
}

/// `name` over `[lo, hi]`, its bracket recorded.
fn param(name: &str, lo: f64, hi: f64) -> S {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn shipped<R>(f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), f).0
}

/// `1/((x + p) − x − ¼) − 1`: at `p = ½` the divisor is `¼` at every
/// `x`, and its interval over `x ∈ [0, 1]` holds zero.
fn through_a_divisor<T: Real>(x: T, p: T) -> T {
    T::one() / ((x + p) - x - T::from_f64(0.25)) - T::one()
}

/// `x·(x + p) − x·x − p·x + p − ¼`: `p − ¼` at every `x`, which the
/// first-order read of three products over `[0, 1]` leaves `¼ ± ½`.
fn through_products<T: Real>(x: T, p: T) -> T {
    x * (x + p) - x * x - p * x + p - T::from_f64(0.25)
}

/// **An invalid value is decided through a place by the first-order read
/// alone**, the junction's shape: the value divides by an interval that
/// holds zero, so it is no number, the normal form is not asked of it,
/// and the first-order read finds the divisor `¼` with the place at its
/// point. Over an opaque value of the same number the read declines.
/// Red where the first-order read declines a place (the normal form's
/// reading of one does not reach an invalid value), or reads an opaque
/// value at its number. A bound is read as the place is.
#[test]
fn an_invalid_value_is_decided_through_a_place_by_the_first_order_read_alone() {
    for kind in 0..2 {
        let (valid, decided, counts) = shipped(|| {
            let m = through_a_divisor(param("x", 0.0, 1.0), numbered(0.5)[kind]);
            (
                m.value().is_certified(),
                m.sign_within(band()),
                read_counts().expect("in a session"),
            )
        });
        assert!(!valid, "the value is no number");
        assert_eq!(decided.map(|d| d.sign), Ok(Sign::Positive));
        assert_eq!((counts.decided, counts.by_form), (1, 0), "{counts:?}");
    }
    let opaque = shipped(|| {
        through_a_divisor(param("x", 0.0, 1.0), S::opaque(Interval::from_f64(0.5)))
            .sign_within(band())
    });
    assert!(opaque.is_err(), "over an opaque value: {opaque:?}");
}

/// **A valid value the first-order read leaves unsettled is decided
/// through a place by the normal form alone**, and over an opaque value
/// of the same number it stays undecided. Red where the normal form's
/// enclosure finds a place unbracketed (`signed::enclose_form` not
/// finding its node), or encloses an opaque value. A bound is read as the
/// place is.
#[test]
fn a_margin_is_decided_through_a_place_by_the_normal_form_alone() {
    for kind in 0..2 {
        let (decided, counts) = shipped(|| {
            let m = through_products(param("x", 0.0, 1.0), numbered(0.5)[kind]);
            (m.sign_within(band()), read_counts().expect("in a session"))
        });
        assert_eq!(decided.map(|d| d.sign), Ok(Sign::Positive));
        assert_eq!((counts.decided, counts.by_form), (1, 1), "{counts:?}");
    }
    let opaque = shipped(|| {
        through_products(param("x", 0.0, 1.0), S::opaque(Interval::from_f64(0.5)))
            .sign_within(band())
    });
    assert!(opaque.is_err(), "over an opaque value: {opaque:?}");
}

/// **A place the session did not mint is read by neither method**: its
/// node is in no table of the session, so neither the first-order walk
/// nor the form reaches its number, and both margins above stay
/// undecided. Red where a place's number is read from anywhere but its
/// node in this session's table.
#[test]
fn a_place_minted_outside_the_session_is_not_read() {
    let p = S::from_place(0.5);
    let out = shipped(|| {
        let x = param("x", 0.0, 1.0);
        [
            through_a_divisor(x, p).sign_within(band()).is_err(),
            through_products(x, p).sign_within(band()).is_err(),
        ]
    });
    assert_eq!(out, [true, true]);
}

/// **A `select` whose decision is a place takes no arm in the identity
/// test, and takes the value's arm at the door.** The margin is
/// `select(p − 1, x, x + 1) − x` at `p = ½`: the value takes the `≤` arm
/// and reads `x − x`, which straddles. The identity test proves nothing:
/// the decision read finds the place unbracketed, so no zero is proved
/// through the number this run chose. The door reads the arm the value
/// took and measures a zero. Red where a place's number is among the
/// brackets the decision read encloses over.
#[test]
fn a_select_on_a_place_takes_no_arm_in_the_identity_test() {
    let (proved, decided) = shipped(|| {
        let x = param("x", 0.0, 1.0);
        let d = S::from_place(0.5) - S::from_f64(1.0);
        let m = d.select_le_zero(x, x + S::from_f64(1.0)) - x;
        (m.node().proves_zero().is_some(), m.sign_within(band()))
    });
    assert!(!proved, "no theorem through the number");
    let d = decided.expect("the door reads the arm the value took");
    assert_eq!(d.sign, Sign::Zero);
    assert!(!d.margin.proven(), "a read is no theorem");
}

/// **The point reading reads a place as its number**, so a margin that
/// is no identity is refuted before the tier is asked, and a place less
/// itself is not. An opaque value declines the reading. Red where the
/// point reading declines a place, or a bound.
#[test]
fn the_point_reading_refutes_through_a_place() {
    let out = shipped(|| {
        let x = param("x", 0.0, 1.0);
        let m = |p: S| (x + p) - x - S::from_f64(0.25);
        let [p, b] = numbered(0.5);
        [
            point::refutes(m(p).node()),
            point::refutes(m(b).node()),
            point::refutes(m(S::opaque(Interval::from_f64(0.5))).node()),
            point::refutes((x + p - p - x).node()),
        ]
    });
    assert_eq!(out, [true, true, false, false]);
}

/// **The report of what froze names neither a place nor a bound**: each is
/// an unknown of the form, and no node frozen on its budget. Red where the
/// report takes either for one.
#[test]
fn the_frozen_report_names_no_place_and_no_bound() {
    let out = shipped(|| {
        let x = param("x", 0.0, 1.0);
        let [p, b] = numbered(0.5);
        [x + p, x + b].map(|m| super::super::report::explain_frozen(m.node(), 1).len())
    });
    assert_eq!(out, [0, 0]);
}

/// **Each scalar's place is its number, and moves with nothing**: the
/// bits at `f64`, the point at `Interval`, a zero tangent at a dual, and
/// the lane's own at `Sym`. Red where `Interval`'s step widens the
/// point, or a dual's carries a tangent.
#[test]
fn every_scalars_place_is_its_number_and_moves_with_nothing() {
    let x = 0.1_f64 + 0.2;
    assert_eq!(<f64 as Real>::from_place(x).to_bits(), x.to_bits());
    let i = <Interval as Real>::from_place(x);
    assert_eq!(
        (i.lo().to_bits(), i.hi().to_bits()),
        (x.to_bits(), x.to_bits())
    );
    let d = <crate::Dual64 as Real>::from_place(x);
    assert_eq!(
        (d.value.to_bits(), d.deriv.to_bits()),
        (x.to_bits(), 0.0_f64.to_bits())
    );
    let s = <Sym<crate::Dual64> as Real>::from_place(x).value();
    assert_eq!(
        (s.value.to_bits(), s.deriv.to_bits()),
        (x.to_bits(), 0.0_f64.to_bits())
    );
    let s = S::from_place(x).value();
    assert_eq!(
        (s.lo().to_bits(), s.hi().to_bits()),
        (x.to_bits(), x.to_bits())
    );
}

/// **A computed number at a dual is its base scalar's**, and at `Sym` over
/// a dual an unknown over that: the number's own bits, and no tangent for
/// either to hold. Red where an impl answers another number, or `Sym`'s
/// answers a literal.
#[test]
fn a_computed_number_at_a_dual_is_its_base_scalars() {
    let x = 0.1_f64 + 0.2;
    let d: f64 = <crate::Dual64 as Real>::from_computed(x);
    assert_eq!(d.to_bits(), x.to_bits());
    let out = with_session(budget(), || {
        let s: Sym<f64> = <Sym<crate::Dual64> as Real>::from_computed(x);
        assert_eq!(s.value().to_bits(), x.to_bits());
        assert_ne!(s.node(), <Sym<f64> as Real>::from_f64(x).node());
    });
    let ((), _) = out;
}

/// **The door's sign through a place is each member's own at that
/// place**: both margins above at `f64`, at members across the box.
/// Red where the door reads a place as anything but the number the
/// members compute with.
#[test]
fn the_doors_sign_through_a_place_is_every_members_at_that_place() {
    let leaf = shipped(|| {
        let (x, p) = (param("x", 0.0, 1.0), S::from_place(0.5));
        [
            through_a_divisor(x, p).sign_within(band()).map(|d| d.sign),
            through_products(x, p).sign_within(band()).map(|d| d.sign),
        ]
    });
    for x in [0.0, 0.125, 0.5, 0.875, 1.0] {
        let p = <f64 as Real>::from_place(0.5);
        let member = [through_a_divisor(x, p), through_products(x, p)]
            .map(|m| m.sign_within(band()).map(|d| d.sign));
        assert_eq!(leaf, member, "at x = {x}");
    }
}

/// **A leaf decides through a place as the leaf before it did**: two
/// leaves of one drive make the same margin over the same place (one
/// name, one number, so one node), which only the normal form settles.
/// The second leaf is served the first's form from the drive's table.
/// Red where a served form's place has no number in the leaf it is
/// served to, so that what a leaf decides depends on which leaf built
/// the form.
#[test]
fn a_leaf_served_a_form_through_a_place_decides_as_the_leaf_that_built_it() {
    use super::super::{DriveMemo, with_session_memo};
    use std::sync::Arc;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let memo = Arc::new(DriveMemo::new(budget, SymRules::shipped()));
    let leaf = || {
        with_session_memo(budget, SymRules::shipped(), &memo, || {
            let m = through_products(param("x", 0.0, 1.0), S::from_place(0.5));
            m.sign_within(band()).map(|d| d.sign)
        })
        .0
    };
    let (first, second) = (leaf(), leaf());
    assert_eq!(first, Ok(Sign::Positive), "the leaf that built the form");
    assert_eq!(second, first, "the leaf that was served it");
}

/// **A place of another leaf is not read at a number this leaf noted
/// under its name.** Two leaves of one drive: the first mints the place
/// `0.5` and hands it on; the second mints `0.75` under the same name
/// (each is its session's first root-scope mint). The second leaf reads
/// the first's place in `p − 0.6` (`−0.1` at every member), then decides
/// a margin through its own place by the normal form, then reads the
/// first's place again in `p − 0.7`, its form already built. Red where a
/// place's indeterminate is keyed by its name without its number, so
/// that the form's enclosure reads one leaf's place at the number the
/// other noted last.
#[test]
fn a_place_of_another_leaf_is_not_read_at_a_number_noted_under_its_name() {
    use super::super::{DriveMemo, with_session_memo};
    use std::sync::Arc;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let memo = Arc::new(DriveMemo::new(budget, SymRules::shipped()));
    let theirs = with_session_memo(budget, SymRules::shipped(), &memo, || S::from_place(0.5)).0;
    let out = with_session_memo(budget, SymRules::shipped(), &memo, || {
        let x = param("x", 0.0, 1.0);
        let own = S::from_place(0.75);
        let m = |p: S, less: f64| through_products(x, p) - S::from_f64(less);
        [m(theirs, 0.35), m(own, 0.35), m(theirs, 0.45)]
            .map(|m| m.sign_within(band()).map(|d| d.sign))
    })
    .0;
    assert_eq!(
        out,
        [Ok(Sign::Negative), Ok(Sign::Positive), Ok(Sign::Negative)],
        "theirs at -0.1, this leaf's own at 0.15, theirs again at -0.2"
    );
}
