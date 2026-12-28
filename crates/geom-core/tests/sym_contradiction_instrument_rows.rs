//! **The two channels, checked where an answer is returned** (ERROR-DESIGN
//! E12): planted rows for the enclosure check on a symbolic `Zero` at
//! `Sym<Interval>` and for the test instrument that asks the tier about
//! the margins the numbers decided (`geom_core::sym::contradiction`).
//!
//! The contradictions are planted with one parameter symbol bound at two
//! values: the symbol's form is one indeterminate, so `x₁ − x₂` is the
//! zero form while its value channel reads `x₁`'s number minus `x₂`'s.
//! Each row names the change that turns it red.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::contradiction::{self, Event, Report};
use geom_core::sym::revalue::record;
use geom_core::sym::{Rung, with_session_retry};
use geom_core::{
    Decide, Interval, ParamSymbol, Real, SpanLocate, Sym, SymBudget, SymCounts, SymRetry, SymRules,
};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        SymContradiction,
    }
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

/// `x` bound at the point `v`.
fn x_at(v: f64) -> Sym<Interval> {
    Sym::param(
        ParamSymbol::new(test_utils::symbol_id("x")),
        Interval::from_bounds(v, v),
    )
}

/// `c^5` as a left-associated chain less `c²·c³`, `c = 1/3`: the zero
/// form only past the shipped ring's 256 bits (`sym_9_retry_rows`), so
/// the first attempt freezes the two spellings apart and a 512-bit retry
/// closes it.
fn past_the_ring() -> Sym<Interval> {
    let c = || Sym::<Interval>::from_f64(1.0 / 3.0);
    let chain = |k: usize| (1..k).fold(c(), |acc, _| acc * c());
    chain(5) - chain(2) * chain(3)
}

fn ring_512() -> SymRetry {
    SymRetry {
        bits: Some(512),
        ..SymRetry::none()
    }
}

/// One decision of `build`'s margin, by a caller that keeps the proof of a
/// zero, so that every attempt is made, in a session with `retry`, and the
/// instrument's report of it when `instrument`.
fn decide(
    retry: SymRetry,
    instrument: bool,
    build: impl FnOnce() -> Sym<Interval>,
) -> (Option<Sign>, SymCounts, Option<Report>) {
    let ((sign, report), counts) = with_session_retry(budget(), SymRules::shipped(), retry, || {
        let (out, decisions) = record(|| {
            geom_core::k_stats::decide_keeping_proof(
                Asked::SymContradiction,
                Margin::of(build()),
                band(),
            )
            .map(|sought| sought.decided().sign)
        });
        let report = instrument.then(|| contradiction::check(&decisions).expect("in session"));
        (out.ok(), report)
    });
    (sign, counts, report)
}

fn found(report: &Report) -> Vec<(Event, Rung, u8)> {
    report
        .contradictions
        .iter()
        .map(|c| (c.event, c.rung, c.attempt))
        .collect()
}

/// **The algebra against a certified enclosure.** `x(1) − x(2)` reads
/// `[-1, -1]`, a definite sign, and its form is zero at the plain rung:
/// the instrument reports [`Event::Enclosure`]. The decision returns the
/// numeric sign and the tier is asked nothing for it. Red if `check`
/// reads the witness as inexact (it would say [`Event::Rounded`]), or
/// stops asking the algebra.
#[test]
fn an_algebraic_zero_under_a_certified_sign_is_an_enclosure_contradiction() {
    let (sign, counts, report) = decide(SymRetry::none(), true, || x_at(1.0) - x_at(2.0));
    let report = report.unwrap();
    assert_eq!(sign, Some(Sign::Negative), "the numeric sign is the answer");
    assert_eq!((counts.symbolic, counts.numeric), (0, 1), "{counts:?}");
    assert_eq!(report.checked, 1, "{report:?}");
    assert_eq!(found(&report), [(Event::Enclosure, Rung::Plain, 0)]);
}

/// **A retry's zero under a certified sign**: `c⁵ − c²·c³` plus the
/// planted `x(1) − x(2)` is zero only at the 512-bit retry, so the
/// instrument, which offers the whole ladder, reports it at attempt 1,
/// and its walks leave the session's receipt as a run without it reads.
/// Red if the instrument's ladder stops after the first attempt (no
/// report), or if `check` stops restoring the receipt (`retried` moves).
#[test]
fn a_retrys_zero_under_a_certified_sign_is_reported_at_its_attempt() {
    let planted = || past_the_ring() + (x_at(1.0) - x_at(2.0));
    let (sign, counts, report) = decide(ring_512(), true, planted);
    let report = report.unwrap();
    assert_eq!(sign, Some(Sign::Negative));
    assert_eq!(
        found(&report),
        [(Event::Enclosure, Rung::Early, 1)],
        "{report:?}"
    );
    let (_, bare, _) = decide(ring_512(), false, planted);
    assert_eq!(counts, bare, "the instrument writes nothing to the receipt");
    // Without the ladder the same margin is no zero at any rung.
    let (_, _, report) = decide(SymRetry::none(), true, planted);
    assert_eq!(found(&report.unwrap()), []);
}

/// **A margin that is not zero is reported by no one**: `x(1) + x(2)`.
#[test]
fn a_margin_that_is_not_zero_is_no_contradiction() {
    let (sign, _, report) = decide(SymRetry::none(), true, || x_at(1.0) + x_at(2.0));
    let report = report.unwrap();
    assert_eq!(sign, Some(Sign::Positive));
    assert_eq!((report.checked, found(&report)), (1, vec![]));
}

/// **A zero the tier returns lies in its own enclosure** — the planted
/// breach: `x(1) − x(1 + 5e-10)` reads `[-5e-10, -5e-10]`, inside the
/// zero band, so the numeric channel answers no definite sign and the
/// tier proves the form zero over an enclosure that excludes 0. Red if
/// the check on a proven zero (`sym::discharge_checked`) goes.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the check is a debug_assert!")]
#[should_panic(expected = "at the Plain rung (attempt 0) and its certified enclosure")]
fn a_proven_zero_whose_enclosure_excludes_zero_panics() {
    let _ = decide(SymRetry::none(), false, || x_at(1.0) - x_at(1.0 + 5.0e-10));
}

/// **And at a retry**: the same breach where only the 512-bit attempt
/// proves the zero. Red if the check is taken on the first attempt's
/// zeros alone.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the check is a debug_assert!")]
#[should_panic(expected = "(attempt 1) and its certified enclosure")]
fn a_retrys_zero_whose_enclosure_excludes_zero_panics() {
    let _ = decide(ring_512(), false, || {
        past_the_ring() + (x_at(1.0) - x_at(1.0 + 5.0e-10))
    });
}

/// **`Decide::free_identity` is the exception**, at the scalar: a
/// measured bound `[5e-10, 6e-10]`, in the zero band and clear of 0,
/// carrying an identity that discharges. The tier proves it zero, the
/// check passes it for what its value says its number is, and the
/// instrument leaves it out under a definite sign too. Red if the check
/// stops reading that (the first case panics), or the instrument stops
/// leaving such margins out (the second reports).
#[test]
fn a_free_identity_zero_is_checked_against_no_enclosure() {
    let identity = |at: f64| {
        move || {
            Sym::<Interval>::from_f64(at)
                .enclosure_hull(Sym::from_f64(at + 1.0e-10))
                .free_identity(|free| {
                    let t = free(Sym::from_f64(0.5));
                    t - t
                })
        }
    };
    let (sign, counts, _) = decide(SymRetry::none(), false, identity(5.0e-10));
    assert_eq!(
        (sign, counts.symbolic),
        (Some(Sign::Zero), 1),
        "proven zero over a bound clear of 0: {counts:?}"
    );
    let (sign, _, report) = decide(SymRetry::none(), true, identity(1.0));
    let report = report.unwrap();
    assert_eq!(sign, Some(Sign::Positive));
    assert_eq!((report.free, found(&report)), (1, vec![]), "{report:?}");
}

/// The instrument outside a session has nothing to read.
#[test]
fn the_instrument_outside_a_session_answers_none() {
    let (_, decisions) = record(|| x_at(1.0).sign_within(band()).map(|d| d.sign));
    assert_eq!(contradiction::check(&decisions), None);
}

/// **A deferring session's reader is handed no zero its enclosure
/// excludes**: the planted breach taken in a deferring session, where the
/// decision is the numeric `Zero` and the tier is asked only when a
/// reader discharges it (`deferred::discharge`). Red if the deferred
/// discharge skips the check.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the check is a debug_assert!")]
#[should_panic(expected = "at the Plain rung (attempt 0) and its certified enclosure")]
fn a_deferred_discharge_whose_enclosure_excludes_zero_panics() {
    use geom_core::sym::deferred::{discharge, with_deferred_session};
    let _ = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let d = geom_core::k_stats::decide_reported(
            Asked::SymContradiction,
            Margin::of(x_at(1.0) - x_at(1.0 + 5.0e-10)),
            band(),
        )
        .expect("in the zero band");
        discharge(d.margin)
    });
}

/// **`Sym<Dual<Interval>>` is an exact witness, and its zeros are checked
/// too**: `Dual` reads its enclosure off its value channel, which is what
/// it decides on. Red if `Dual` reads no enclosure (the check then fires
/// on the missing one) or the check skips this scalar.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the check is a debug_assert!")]
#[should_panic(expected = "at the Plain rung (attempt 0) and its certified enclosure")]
fn a_zero_at_sym_dual_interval_whose_enclosure_excludes_zero_panics() {
    type D = geom_core::Dual<Interval>;
    let x = |v: f64| -> Sym<D> {
        Sym::param(
            ParamSymbol::new(test_utils::symbol_id("x")),
            D::constant(Interval::from_bounds(v, v)),
        )
    };
    let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
        geom_core::k_stats::decide(
            Asked::SymContradiction,
            Margin::of(x(1.0) - x(1.0 + 5.0e-10)),
            band(),
        )
    });
}

/// Two registrations the witness admits (`lo = a − 0.2` and `hi = a +
/// 0.2` each meet `a`'s enclosure at an endpoint), so the registry makes
/// `lo − hi` the zero form over `[-0.6, -0.2]`.
fn registered_apart() -> (Sym<Interval>, Sym<Interval>) {
    let a = Sym::param(
        ParamSymbol::new(test_utils::symbol_id("a")),
        Interval::from_bounds(0.9, 1.1),
    );
    let lo = a - Sym::from_f64(0.2);
    let hi = a + Sym::from_f64(0.2);
    let tol = geom_core::Tol::witness();
    assert_eq!(
        (lo.register_equal(a, tol), hi.register_equal(a, tol)),
        (
            geom_core::sym::SymRegistration::Recorded,
            geom_core::sym::SymRegistration::Recorded
        ),
        "the touching enclosures satisfy the witness"
    );
    (lo, hi)
}

/// **The check at the registry door's rung**: the registered `lo − hi`
/// scaled into the zero band (`[-6e-11, -2e-11]`), a zero only the door
/// proves, over an enclosure clear of 0. Red if the check is not taken on
/// the door's zeros.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the check is a debug_assert!")]
#[should_panic(expected = "at the Door rung (attempt 0) and its certified enclosure")]
fn a_doors_zero_whose_enclosure_excludes_zero_panics() {
    let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
        let (lo, hi) = registered_apart();
        geom_core::k_stats::decide(
            Asked::SymContradiction,
            Margin::of((lo - hi) * Sym::from_f64(1.0e-10)),
            band(),
        )
    });
}

/// **A registration only a retry's door reaches, under a definite sign**:
/// `c⁵ − c²·c³` (zero at the 512-bit retry alone) plus the registered
/// `lo − hi`. The instrument reports it at attempt 1. Red if the
/// instrument's door stops at the first attempt.
#[test]
fn a_registration_only_a_retrys_door_reaches_is_reported_at_its_attempt() {
    let ((sign, report), _) = with_session_retry(budget(), SymRules::shipped(), ring_512(), || {
        let (lo, hi) = registered_apart();
        let (out, decisions) = record(|| {
            geom_core::k_stats::decide(
                Asked::SymContradiction,
                Margin::of(past_the_ring() + (lo - hi)),
                band(),
            )
        });
        (
            out.ok(),
            contradiction::check(&decisions).expect("in session"),
        )
    });
    assert_eq!(sign, Some(Sign::Negative));
    assert_eq!(
        found(&report),
        [(Event::Registration, Rung::Door, 1)],
        "{report:?}"
    );
}

/// `[lo, hi]`, a bound, carrying `identity`.
fn bounding(
    (lo, hi): (f64, f64),
    identity: impl FnOnce(&dyn Fn(Sym<Interval>) -> Sym<Interval>) -> Sym<Interval>,
) -> Sym<Interval> {
    Sym::<Interval>::from_f64(lo)
        .enclosure_hull(Sym::from_f64(hi))
        .free_identity(identity)
}

/// A parameter over `[lo, hi]`.
fn over(name: &str, (lo, hi): (f64, f64)) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// **A value computed from a free identity's margin is read by its number
/// alone**, though its form is zero: the form is of another real. With `m`
/// bounding `|h|` beside `h`, `m − h` is `2|h|`; `min(m, 0)` and a select
/// on `m` take the bound's arm for the number and the identity's for the
/// form; and a breach beside `m − m` stays the breach it is. None is
/// proven, as a decision or as a question. Red where a computed value keeps
/// its margin's mark (`Zero`, proven).
#[test]
fn a_value_computed_from_a_free_identity_is_read_by_its_number_alone() {
    let zero = || Sym::<Interval>::from_f64(0.0);
    type Row<'a> = (&'static str, Option<Sign>, &'a dyn Fn() -> Sym<Interval>);
    let rows: [Row<'_>; 5] = [
        ("m - h", None, &|| {
            let h = over("h", (-1.0e-4, 0.0));
            bounding((0.0, 1.0e-4), |_| h) - h
        }),
        ("min(m, 0)", None, &|| {
            bounding((-0.5, 1.0), |_| over("p", (0.5, 1.0))).min(zero())
        }),
        ("select on m", None, &|| {
            bounding((0.5, 1.0), |_| over("n", (-1.0, -0.5)))
                .select_le_zero(zero(), over("y", (-1.0, 1.0)))
        }),
        ("m levered", None, &|| {
            bounding((0.0, 1.0e-4), |_| x_at(1.0) - x_at(1.0)) * Sym::from_f64(2.0)
        }),
        ("a breach beside m - m", Some(Sign::Zero), &|| {
            let m = bounding((5.0e-10, 6.0e-10), |_| x_at(1.0) - x_at(1.0));
            (m - m) + (x_at(1.0) - x_at(1.0 + 5.0e-10))
        }),
    ];
    for (what, by_its_number, margin) in rows {
        let (sign, counts, _) = decide(SymRetry::none(), false, margin);
        assert_eq!(
            (sign, counts.symbolic),
            (by_its_number, 0),
            "{what}: {counts:?}"
        );
        let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
            let asked = margin()
                .expression()
                .and_then(geom_core::Expression::proves_zero);
            assert!(asked.is_none(), "{what}: the structural question");
        });
    }
}

/// **A marked number witnesses nothing of its node**: `m` bounds a real in
/// `[0, 1]` beside `n` over `[−1, −0.5]`, and `p` over `[0.2, 0.3]` meets
/// the bound and not `n`. Nothing is recorded, so `n − p` stays no zero.
/// Red where the registration reads the bound as `n`'s number.
#[test]
fn a_free_identitys_bound_registers_no_equality_of_its_node() {
    let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
        let (n, p) = (over("n", (-1.0, -0.5)), over("p", (0.2, 0.3)));
        let m = bounding((0.0, 1.0), |_| n);
        let tol = geom_core::Tol::witness();
        for got in [m.register_equal(p, tol), p.register_equal(m, tol)] {
            assert_eq!(got, geom_core::sym::SymRegistration::Unwitnessed);
        }
        let zero = (n - p)
            .expression()
            .and_then(geom_core::Expression::proves_zero);
        assert!(zero.is_none());
    });
}

/// **A free identity's margin has its own number's ends**, and so has a
/// value computed from it: `[0, 1e-4]` beside `h` over `[−1e-4, 0]` met is
/// `[0, 0]`, a bracket of neither real, and the root of a bound that dips
/// below zero does not certify, though the root of `h + 1` beside it is
/// defined at every member. Neither is one number with another margin
/// of the same bracket and identity, which can bound another real. Red
/// where either is met with the expression's enclosure, and where one node
/// is one number.
#[test]
fn a_free_identitys_margin_has_its_own_numbers_ends() {
    use geom_core::{Bounds as _, CertifiedEnclosure as _, Ends};
    let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
        let one = Sym::<Interval>::from_f64(1.0);
        let h = over("h", (-1.0e-4, 0.0));
        let narrowed = ((h + h) - h).ends().map(Ends::pair);
        assert!(
            narrowed.is_some_and(|(lo, hi)| lo > -1.1e-4 && hi < 1.0e-5),
            "the control is read through its expression: {narrowed:?}"
        );
        assert!(!(h + one).sqrt().is_poison(), "and so is its root");
        let margin = |bound| bounding(bound, |_| h);
        let m = margin((0.0, 1.0e-4));
        let own = |x: Sym<Interval>| {
            let read = x.ends().map(Ends::pair);
            assert_eq!(read, x.certified_bracket().map(Ends::pair));
            assert!(!x.is_poison() && x.is_bounded());
            read
        };
        assert_eq!(own(m), Some((0.0, 1.0e-4)));
        let (lo, hi) = own(m + one).expect("a number is held");
        assert!(lo <= 1.0 && 1.0 + 1.0e-4 <= hi, "computed: [{lo}, {hi}]");
        let root = (margin((-2.0, 1.0)) + one).sqrt();
        let number = Interval::from_bounds(-1.0, 2.0).sqrt();
        assert_eq!(root.is_poison(), number.is_poison());
        assert!(number.certified_bracket().is_none(), "past the root");
        assert!(root.certified_bracket().is_none() && root.ends().is_none());
        let other = margin((0.0, 1.0e-4));
        assert_eq!(m.node(), other.node(), "one identity, two bounds");
        for (a, b) in [(m, other), (m, m), (m, h), (h, m), (m + one, other + one)] {
            assert!(!a.same_number(b), "{a:?} and {b:?}");
        }
        let at = |v| margin((v, v));
        assert!(at(0.5).same_number(at(0.5)) && !at(0.5).same_number(at(0.25)));
    });
}

/// **An identity that never asks for its variable is a free identity as
/// any other**: its bound clear of 0 is no breach. Red where the exception
/// is read off the expression.
#[test]
fn an_identity_that_never_mints_its_variable_is_exempt_from_the_check() {
    let (sign, counts, _) = decide(SymRetry::none(), false, || {
        bounding((5.0e-10, 6.0e-10), |_| x_at(1.0) - x_at(1.0))
    });
    assert_eq!((sign, counts.symbolic), (Some(Sign::Zero), 1), "{counts:?}");
}

/// **A bound is met with no enclosure of its identity**, whose real is
/// another one: `[0, 1e-4]` beside an identity over `h`'s box `[−1e-4, 0]`
/// shares 0 alone with it, and one beside `h + 1` is no sign of the bound.
/// The number leaves each undecided, `h` is no identity, and so is the
/// margin, whether the identity never names its variable or names one that
/// cancels in the form. Red where the read door is
/// asked of it: a `Zero`, or a `Positive`, of nothing.
#[test]
fn a_free_identitys_bound_is_met_with_no_enclosure_of_its_expression() {
    let h = || over("h", (-1.0e-4, 0.0));
    let cancelled = |free: &dyn Fn(Sym<Interval>) -> Sym<Interval>| {
        let t = free(Sym::from_f64(0.5));
        t - t
    };
    let bound = (0.0, 1.0e-4);
    type Row<'a> = (&'static str, &'a dyn Fn() -> Sym<Interval>);
    let rows: [Row<'_>; 3] = [
        ("no variable", &|| bounding(bound, |_| h())),
        ("one that cancels", &|| {
            bounding(bound, |free| cancelled(free) + h())
        }),
        ("off zero", &|| {
            bounding((-1.0, 1.0), |_| h() + Sym::from_f64(1.0))
        }),
    ];
    for (what, margin) in rows {
        let (sign, counts, _) = decide(SymRetry::none(), false, margin);
        assert_eq!((sign, counts.symbolic), (None, 0), "{what}: {counts:?}");
    }
}

/// **A frozen walk reads as agreement**: the planted contradiction
/// `(x(1) + 1)² − (x(2)² + 2·x(2) + 1)` (zero form, value −5) at a
/// budget of one term freezes `x + 1` before the two sides can cancel,
/// so the instrument checks the decision and reports nothing. What that report
/// speaks for is the instrument's module doc's first item.
#[test]
fn a_frozen_walk_is_checked_and_reports_nothing() {
    let starved = SymBudget {
        max_terms: 1,
        max_degree: 2,
    };
    let one = || Sym::<Interval>::from_f64(1.0);
    let planted = move || {
        (x_at(1.0) + one()) * (x_at(1.0) + one())
            - (x_at(2.0) * x_at(2.0) + Sym::from_f64(2.0) * x_at(2.0) + one())
    };
    let ((sign, report), counts) =
        geom_core::sym::with_session_rules(starved, SymRules::shipped(), || {
            let (out, decisions) = record(|| {
                geom_core::k_stats::decide(Asked::SymContradiction, Margin::of(planted()), band())
            });
            (
                out.ok(),
                contradiction::check(&decisions).expect("in session"),
            )
        });
    assert_eq!(sign, Some(Sign::Negative));
    assert_eq!(counts.frozen, 0, "the decision built no form: {counts:?}");
    assert_eq!(
        (report.checked, found(&report)),
        (1, vec![]),
        "checked, frozen, and silent: {report:?}"
    );
    let (_, _, full) = decide(SymRetry::none(), true, planted);
    assert_eq!(
        found(&full.unwrap()).len(),
        1,
        "at the shipped budget it reports"
    );
}

/// **The instrument is asked last**: a decision in the session after
/// `contradiction::check` would read the forms the instrument walked, so
/// the session refuses it. Red if a decision may follow the instrument.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the guard is a debug_assert!")]
#[should_panic(expected = "a decision after `contradiction::check`")]
fn a_decision_after_the_instrument_panics() {
    let _ = with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
        let (_, decisions) = record(|| {
            geom_core::k_stats::decide(
                Asked::SymContradiction,
                Margin::of(x_at(1.0) - x_at(2.0)),
                band(),
            )
        });
        let _ = contradiction::check(&decisions);
        geom_core::k_stats::decide(
            Asked::SymContradiction,
            Margin::of(x_at(1.0) + x_at(2.0)),
            band(),
        )
    });
}

/// **A retry the cap withholds is counted**: past the instrument's cap on
/// a retry attempt's memo the attempt is not offered, and the report
/// says how many decisions went unasked at it. Two definite margins past
/// the ring with a retry cap of one form: the first is asked at the
/// retry; the second finds the attempt full.
#[test]
fn a_retry_the_cap_withholds_is_counted() {
    let capped = SymRetry {
        bits: Some(512),
        max_forms: 1,
        ..SymRetry::none()
    };
    let ((), report) = {
        let ((r, ()), _) = with_session_retry(budget(), SymRules::shipped(), capped, || {
            let (_, decisions) = record(|| {
                let _ = geom_core::k_stats::decide(
                    Asked::SymContradiction,
                    Margin::of(past_the_ring() + (x_at(1.0) - x_at(2.0))),
                    band(),
                );
                let _ = geom_core::k_stats::decide(
                    Asked::SymContradiction,
                    Margin::of(past_the_ring() * Sym::from_f64(3.0) + (x_at(1.0) - x_at(3.0))),
                    band(),
                );
            });
            (contradiction::check(&decisions).expect("in session"), ())
        });
        ((), r)
    };
    assert_eq!(report.checked, 2, "{report:?}");
    assert!(
        report.withheld >= 1,
        "the full attempt is counted: {report:?}"
    );
}

/// **Every margin of one decision holds whether that decision was
/// answered**: a bound with no sign beside a measured miss is answered, a
/// measurement that reads zero beside a bound that shows nothing is not, and
/// a decision before them keeps its own. Red where an entry holds whether
/// its own margin gave a sign.
#[test]
fn a_margin_holds_whether_the_decision_it_was_compared_in_was_answered() {
    let read = |bound: f64, point: f64| {
        let (decisions, _) =
            with_session_retry(budget(), SymRules::shipped(), SymRetry::none(), || {
                let at = Sym::<f64>::from_f64;
                let ((), decisions) = record(|| {
                    let _ = geom_core::k_stats::decide(
                        Asked::SymContradiction,
                        Margin::of(at(1.0)),
                        band(),
                    );
                    let _ = geom_core::k_stats::decide_measured(
                        Asked::SymContradiction,
                        Margin::held(geom_core::Held::<Sym<f64>>::bound(bound)).upper_bound(),
                        || at(point),
                        band(),
                    );
                });
                decisions
            });
        let seen: Vec<_> = decisions.iter().map(|d| (d.sign, d.answered)).collect();
        assert_eq!(seen[0], (Some(Sign::Positive), true), "the one before");
        seen[1..].to_vec()
    };
    assert_eq!(read(1.0e-10, 0.0), [(Some(Sign::Zero), true)]);
    // In the band, so the bound's margin has no sign of its own.
    assert_eq!(
        read(5.0e-9, 1.0),
        [(None, true), (Some(Sign::Positive), true)]
    );
    assert_eq!(
        read(5.0e-9, 0.0),
        [(None, false), (Some(Sign::Zero), false)]
    );
}
