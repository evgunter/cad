//! **The rows of the Zeros a value rests on**
//! ([`geom_core::sym::resting`]): a number marked with the Zero its form
//! was chosen on hands that mark to whatever is computed from it, a
//! cancellation included, and a proof that reads it discharges only
//! where that Zero is itself an identity.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, MarginDiag, Sign};
use geom_core::scalar_map;
use geom_core::sym::deferred::{Undischarged, discharge, rests_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::{Decide, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, SymRetry, SymRules};

fn deferring<X>(f: impl FnOnce() -> X) -> X {
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 128,
    };
    with_deferred_session(budget, SymRules::shipped(), SymRetry::none(), f).0
}

fn p(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// `margin`'s reading, decided Zero.
fn zero<T: Decide>(margin: T) -> MarginDiag {
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let d = geom_core::k_stats::decide_reported(
        geom_core::test_support::StandIn::Reading,
        Margin::of(margin),
        band,
    )
    .unwrap();
    assert_eq!(d.sign, Sign::Zero);
    d.margin
}

/// A wall's radius `a`, a cylinder's only where its two ends agree, less
/// the same radius of a copy: the margin is the zero form and discharges,
/// and what it rests on does not. Red where a mark is read off the
/// reduced polynomial, or dropped by an operation.
#[test]
fn a_mark_outlives_the_number_that_carried_it_cancelling() {
    deferring(|| {
        let (a, b) = (p("a", 1.0), p("b", 1.0));
        let radius = a.resting_on(zero(a - b));
        let row = zero((radius * p("s", 2.0)).sqrt() - (radius * p("s", 2.0)).sqrt());
        assert!(discharge(row));
        assert_eq!(rests_or_why(Rests::on(row)), Err(Undischarged::Otherwise));
        assert_eq!(rests_or_why(radius.rests()), Err(Undischarged::Otherwise));
    });
}

/// The same wall whose two ends read one variable: its Zero is an
/// identity, and the row resting on it is proven.
#[test]
fn a_mark_of_an_identity_discharges() {
    deferring(|| {
        let a = p("a", 1.0);
        let radius = a.resting_on(zero(a - a));
        let row = Rests::on(zero(radius - radius));
        assert_ne!(row, Rests::NONE);
        assert_eq!(rests_or_why(row), Ok(()));
    });
}

/// A Zero rests on what its own margin rests on: a form chosen on an
/// identity of numbers that were themselves chosen on a coincidence is
/// not discharged by the identity.
#[test]
fn a_zero_hands_on_what_its_margin_rests_on() {
    deferring(|| {
        let (a, b) = (p("a", 1.0), p("b", 1.0));
        let marked = a.resting_on(zero(a - b));
        let second = p("c", 3.0).resting_on(zero(marked - marked));
        assert_eq!(rests_or_why(second.rests()), Err(Undischarged::Otherwise));
    });
}

/// Every number of a marked record carries the mark, none has moved, and
/// [`Rests::of_all`] reads a mark any one of them carries.
#[test]
fn a_record_is_marked_whole() {
    deferring(|| {
        let (a, b) = (p("a", 1.0), p("b", 1.0));
        let at = Point3::new(a, b, p("c", 3.0));
        assert_eq!(Rests::of_all(&at), Rests::NONE);
        let marked = scalar_map::resting_on(&at, zero(a - b));
        for (n, m) in scalar_map::numbers(&at)
            .into_iter()
            .zip(scalar_map::numbers(&marked))
        {
            assert_eq!(m.rests(), marked.x.rests());
            assert!(discharge(zero(n - m)), "the mark is no part of the form");
        }
        let one = Point3::new(a, b, marked.z);
        assert_eq!(Rests::of_all(&one), marked.z.rests());
        assert_ne!(Rests::of_all(&one), Rests::NONE);
    });
}

/// A mark carried out of its session, or made on another session's Zero,
/// is discharged by none. Red where an unknown set reads as the empty
/// one.
#[test]
fn a_mark_of_another_session_is_never_discharged() {
    let (foreign, margin) = deferring(|| {
        let a = p("a", 1.0);
        let margin = zero(a - a);
        (a.resting_on(margin).rests(), margin)
    });
    assert_eq!(rests_or_why(foreign), Err(Undischarged::Otherwise));
    deferring(|| {
        assert!(rests_or_why(foreign).is_err());
        assert!(rests_or_why(Rests::on(margin)).is_err());
        assert!(rests_or_why(foreign.and(Rests::on(zero(p("a", 1.0) - p("a", 1.0))))).is_err());
        assert_eq!(rests_or_why(Rests::NONE), Ok(()));
    });
}

/// At `f64` a mark is the number itself, bit for bit.
#[test]
fn a_mark_moves_no_number_at_f64() {
    for x in [0.0, -0.0, 0.1, f64::MIN_POSITIVE, 1.0e300] {
        assert_eq!(x.resting_on(zero(0.0)).to_bits(), x.to_bits());
    }
}

/// The meet of two readings, narrowed by the second where the scalar
/// meets, rests on what both do. Red where the second's marks are
/// dropped.
#[test]
fn a_meet_rests_on_both_its_readings() {
    deferring(|| {
        let v = |name: &str| {
            Sym::<Interval>::param(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_f64(1.0),
            )
        };
        let (a, b, c) = (v("a"), v("b"), v("c"));
        let (first, second) = (a.resting_on(zero(a - b)), a.resting_on(zero(a - c)));
        assert_eq!(
            Real::meet_readings(first, || second).rests(),
            first.rests().and(second.rests())
        );
        assert_ne!(second.rests().and(first.rests()), first.rests());
    });
}
