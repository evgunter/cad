//! **The deferring session's rows**: a decision several Zeros back is
//! proven only when every one of them is ([`MarginDiag::jointly`]),
//! and a margin read in a session that did not decide it is no Zero
//! there ([`deferred::discharge`]); a margin that is not proven
//! says whether what kept it open is an opaque atom
//! ([`deferred::discharge_or_why`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, MarginDiag, Sign};
use geom_core::sym::deferred::{Undischarged, discharge, discharge_or_why, with_deferred_session};
use geom_core::sym::resting::Rests;
use geom_core::{ParamSymbol, Sym, SymBudget, SymRetry, SymRules};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        SymDeferredRow,
    }
}

fn budget() -> SymBudget {
    SymBudget {
        max_terms: 256,
        max_degree: 128,
    }
}

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

fn p(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// `margin`'s reading, decided Zero.
fn zero(margin: Sym<f64>) -> MarginDiag {
    let d = geom_core::k_stats::decide_reported(Asked::SymDeferredRow, Margin::of(margin), band())
        .expect("decided");
    assert_eq!(d.sign, Sign::Zero);
    d.margin
}

/// In one session: `x − x`, an identity, and `x − y` at `x = y`, a
/// coincidence of values. Joined either way round, the decision is no
/// proven; joined with itself, it is.
#[test]
fn a_joint_decision_is_proven_only_when_both_are() {
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let x = p("x", 1.0);
        let thm = zero(x - x);
        let open = zero(x - p("y", 1.0));
        [
            discharge(thm),
            discharge(open),
            discharge(thm.jointly(open)),
            discharge(open.jointly(thm)),
            discharge(thm.jointly(thm)),
        ]
    });
    assert_eq!(got, [true, false, false, false, true]);
}

/// A margin carried out of its session reads as no Zero in another one,
/// even one whose own entry would discharge.
#[test]
fn a_margin_discharges_only_in_its_own_session() {
    let (open, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let open = zero(p("x", 1.0) - p("y", 1.0));
        assert!(!discharge(open));
        open
    });
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let z = p("z", 1.0);
        let thm = zero(z - z);
        (discharge(thm), discharge(open))
    });
    assert_eq!(got, (true, false));
    assert!(!discharge(open), "outside every session");
}

/// The tier's word rides in the reading's padding: a margin is the size
/// of its numbers.
const _: () = assert!(core::mem::size_of::<MarginDiag>() == 24);

/// **What keeps a margin open**, read off the Zero that failed. `x − y`
/// at `x = y` is a polynomial in two parameters: open, and no opaque
/// atom. An opaque value against a parameter keeps one. Joined with an
/// identity in front, the identity discharges and the open Zero is the
/// one read; joined with the opaque one in front of the parameter one,
/// the first that fails decides. Reds if a parameter reads as opaque,
/// or an opaque value as a parameter.
#[test]
fn an_open_margin_says_whether_it_keeps_an_opaque_atom() {
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let x = p("x", 1.0);
        let thm = zero(x - x);
        let open = zero(x - p("y", 1.0));
        let opaque = zero(Sym::opaque(1.0) - p("z", 1.0));
        [
            discharge_or_why(thm),
            discharge_or_why(open),
            discharge_or_why(opaque),
            discharge_or_why(thm.jointly(open)),
            discharge_or_why(thm.jointly(opaque)),
        ]
    });
    assert_eq!(
        got,
        [
            Ok(()),
            Err(Undischarged::Otherwise),
            Err(Undischarged::KeepsAnOpaqueAtom),
            Err(Undischarged::Otherwise),
            Err(Undischarged::KeepsAnOpaqueAtom),
        ]
    );
}

/// **A place keeps a margin open, and says so apart from an opaque
/// value**: a place against a parameter is a Zero by value that no
/// rebuilding of the variables exposes, since the place is an unknown of
/// its own to the form, and the reason names the place, whose recourse
/// is not an assertion. Red where the reason reads a place as a
/// parameter, or as an opaque value.
#[test]
fn an_open_margin_through_a_place_keeps_a_place() {
    use geom_core::Real;
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        discharge_or_why(zero(Sym::<f64>::from_place(1.0) - p("z", 1.0)))
    });
    assert_eq!(got, Err(Undischarged::KeepsAPlace));
}

/// **A margin that keeps a place and an opaque value says the place**:
/// a place against an opaque value of its number is a Zero by value
/// that keeps both, and the reason read is the place's, whose recourse
/// is not an assertion. Red where the opaque value is read first.
#[test]
fn an_open_margin_through_a_place_and_an_opaque_value_says_the_place() {
    use geom_core::Real;
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        discharge_or_why(zero(Sym::<f64>::from_place(1.0) - Sym::opaque(1.0)))
    });
    assert_eq!(got, Err(Undischarged::KeepsAPlace));
}

/// **A form too big for the budget is no opaque value, and says the
/// budget.** `xy + yz + zx − 3` at `x = y = z = 1` decides Zero by
/// value; at a budget of two terms its form freezes, so it does not
/// discharge, and what keeps it open is a frozen form over the
/// parameters alone, not a value computed apart from them, though the
/// session holds an opaque value elsewhere. Reds if a frozen node reads
/// as opaque, or as a form read whole (`x − y` above is one, and says
/// `Otherwise`).
#[test]
fn a_frozen_form_over_the_parameters_keeps_no_opaque_atom() {
    let tight = SymBudget {
        max_terms: 2,
        max_degree: 128,
    };
    let (got, _) = with_deferred_session(tight, SymRules::shipped(), SymRetry::none(), || {
        let _elsewhere = Sym::opaque(1.0) - p("w", 1.0);
        let (x, y, z) = (p("x", 1.0), p("y", 1.0), p("z", 1.0));
        let three = <Sym<f64> as geom_core::Real>::from_f64(3.0);
        let frozen = zero(x * y + y * z + z * x - three);
        discharge_or_why(frozen)
    });
    assert_eq!(got, Err(Undischarged::OverTheBudget));
}

/// **A cancellation the budget could not afford says the budget**,
/// though nothing froze. `sqrt(u(x + 1) / (u(y + 2))) − sqrt((x + 1) /
/// (y + 2))` for `u = x²⁰ + y` decides Zero by value; with room the
/// gcd cancels `u`, the two roots key one atom, and it discharges. At a
/// four-term budget every form still fits, but the gcd that would
/// cancel `u` runs out of work, so the roots are two atoms and the
/// margin is not the zero form — kept open by the budget
/// (`form::fell_short`), not by the algebra. Reds if a form the budget
/// left uncancelled reads `Otherwise`.
#[test]
fn a_cancellation_out_of_work_is_over_the_budget() {
    let at = |terms: usize| {
        let b = SymBudget {
            max_terms: terms,
            max_degree: 128,
        };
        with_deferred_session(b, SymRules::shipped(), SymRetry::none(), || {
            let (x, y) = (p("x", 1.0), p("y", 1.0));
            let k = |v: f64| <Sym<f64> as geom_core::Real>::from_f64(v);
            let u = (0..19).fold(x, |acc, _| acc * x) + y;
            let shared = geom_core::Real::sqrt(u * (x + k(1.0)) / (u * (y + k(2.0))));
            let plain = geom_core::Real::sqrt((x + k(1.0)) / (y + k(2.0)));
            discharge_or_why(zero(shared - plain))
        })
        .0
    };
    assert_eq!(at(4096), Ok(()), "with room it is a theorem");
    assert_eq!(at(4), Err(Undischarged::OverTheBudget));
}

/// **A form the ring's guards freeze is not over the budget.**
/// `x·c⁸ − y·c⁸` at `x = y = 1`, `c = 0.1`, decides Zero by value; the
/// products' coefficients outgrow the ring's coefficient bound well
/// inside a generous term budget, so the form freezes and does not
/// discharge, and what keeps it open is no budget a larger one would
/// read past. Reds if a guard's freeze reads as the budget's.
#[test]
fn a_form_the_rings_guards_freeze_is_not_over_the_budget() {
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let c = || <Sym<f64> as geom_core::Real>::from_f64(0.1);
        let scaled = |v: Sym<f64>| (0..8).fold(v, |acc, _| acc * c());
        let frozen = zero(scaled(p("x", 1.0)) - scaled(p("y", 1.0)));
        discharge_or_why(frozen)
    });
    assert_eq!(got, Err(Undischarged::Otherwise));
}

/// **The worst of two Zeros** ([`MarginDiag::worst`]): the reading
/// farther from zero, either way round, proven only when both are, and
/// poisoned by a poisoned one.
#[test]
fn the_worst_of_two_zeros_reads_the_larger_and_is_proven_only_when_both_are() {
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let x = p("x", 1.0);
        let thm = zero(x - x);
        let open = zero(x - p("y", 1.0 + 5.0e-10));
        let reach = |m: MarginDiag| match m.diagnostic_f64_for_error_text() {
            geom_core::predicate::ErrorTextReading::Value(v) => v.abs(),
            other => panic!("a point reading, got {other:?}"),
        };
        [
            (discharge(thm.worst(open)), reach(thm.worst(open)) > 4.0e-10),
            (discharge(open.worst(thm)), reach(open.worst(thm)) > 4.0e-10),
            (discharge(thm.worst(thm)), reach(thm.worst(thm)) == 0.0),
        ]
    });
    assert_eq!(got, [(false, true), (false, true), (true, true)]);
    let (near, far) = (MarginDiag::value(1.0e-10), MarginDiag::value(-3.0e-10));
    assert_eq!(
        near.worst(far),
        far,
        "the farther reading, either way round"
    );
    assert_eq!(
        far.worst(near),
        far,
        "the farther reading, either way round"
    );
    assert_eq!(
        near.worst(MarginDiag::INVALID),
        MarginDiag::INVALID,
        "poison poisons"
    );
}

/// **A margin that is a difference of two symbols names them**, in
/// their order, and every other margin names nothing. Each case is
/// labelled by the property it pins, so a failure names it.
///
/// Reds if a sum, a product, an opaque value, a symbol's power, a
/// symbol in the denominator, coefficients that do not cancel or two
/// pairs read as one difference, or a difference, scaled, under `abs`
/// or joined with what discharges or names the same pair stops naming
/// both.
#[test]
fn a_difference_of_two_symbols_names_both() {
    use geom_core::sym::deferred::difference_of_two_symbols;
    let s = |name: &str| ParamSymbol::new(test_utils::symbol_id(name));
    let xy = {
        let (x, y) = (s("x"), s("y"));
        Some([x.min(y), x.max(y)])
    };
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let (x, y, z, w) = (p("x", 1.0), p("y", 1.0), p("z", 1.0), p("w", 2.0));
        let c = |v: f64| <Sym<f64> as geom_core::Real>::from_f64(v);
        let apart = zero(x - y);
        [
            ("x − y", apart, xy),
            ("3·(y − x)/2, scaled", zero(c(1.5) * (y - x)), xy),
            ("|y − x|, under abs", zero(geom_core::Real::abs(y - x)), xy),
            ("(x − z) + (z − y), z cancels", zero((x - z) + (z - y)), xy),
            (
                "x − y joined with an identity",
                apart.jointly(zero(z - z)),
                xy,
            ),
            (
                "x − y joined with |y − x|, one pair",
                apart.jointly(zero(geom_core::Real::abs(y - x))),
                xy,
            ),
            (
                "x + y − 2, constants do not cancel",
                zero(x + y - c(2.0)),
                None,
            ),
            ("x·y − x, a product", zero(x * y - x), None),
            ("1 − x, an opaque value", zero(Sym::opaque(1.0) - x), None),
            (
                "2x − w, coefficients do not cancel",
                zero(c(2.0) * x - w),
                None,
            ),
            ("(x − y)/w, a symbol below", zero((x - y) / w), None),
            ("x² − y², a power", zero(x * x - y * y), None),
            (
                "x − y joined with y − z, two pairs",
                apart.jointly(zero(y - z)),
                None,
            ),
            ("x − x, an identity", zero(x - x), None),
        ]
        .map(|(case, margin, want)| (case, difference_of_two_symbols(Rests::on(margin)), want))
    });
    for (case, got, want) in got {
        assert_eq!(got, want, "{case}");
    }
}

/// **A Zero under a bound keeps an opaque atom, and no place**: what keeps
/// a margin open is asked for its recourse, a place being rebuilt at one
/// construction and a bound being no choice of the code's. The second
/// margin is an identity but for its bound.
#[test]
fn an_open_margin_under_a_bound_keeps_an_opaque_atom() {
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let x = p("x", 1.0);
        [p("z", 1.0) - p("w", 1.0), x - x].map(|r| {
            let d = geom_core::k_stats::decide_reported(
                "sym_deferred_row",
                Margin::of(r).less(-1e-12),
                band(),
            )
            .expect("decided");
            assert_eq!(d.sign, Sign::Zero);
            discharge_or_why(d.margin)
        })
    });
    assert_eq!(got, [Err(Undischarged::KeepsAnOpaqueAtom); 2]);
}

/// **A margin formed with a bound rests on what its reading rests on, and
/// what is marked with a Zero decided under one rests on an open Zero.**
/// The first is asked of a scaled identity, whose own Zero discharges under
/// its bound, so what is left open is the mark its reading carried in. The
/// second is an identity less a bound of zero: measured, and never proved.
#[test]
fn a_margin_under_a_bound_keeps_its_readings_marks_and_marks_as_open() {
    use geom_core::Decide as _;
    use geom_core::sym::deferred::{difference_of_two_symbols, rests_or_why};
    use geom_core::test_support::fixture_lever;
    let (got, _) = with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
        let on_zero = |m: Margin<Sym<f64>, geom_core::Allowance>| {
            let d = geom_core::k_stats::decide_reported("sym_deferred_row", m, band())
                .expect("decided");
            assert_eq!(d.sign, Sign::Zero);
            d.margin
        };
        let (x, z) = (p("x", 1.0), p("z", 1.0));
        let open = zero(x - p("y", 1.0));
        let scaled = |r| Rests::on(on_zero(Margin::levered_at(r, fixture_lever(2.0))));
        let marked = z.resting_on(open);
        let under = z.resting_on(on_zero(Margin::of(x - x).less(0.0)));
        [
            rests_or_why(scaled(z - z)).is_ok(),
            rests_or_why(scaled(marked - marked)).is_ok(),
            difference_of_two_symbols(scaled(marked - marked)).is_some(),
            rests_or_why(under.rests()).is_ok(),
        ]
    });
    assert_eq!(got, [true, false, true, false]);
}

#[test]
fn zz_false_zero_at_the_origin() {
    use geom_core::{Band, Decide, ParamSymbol, Real, Sym, SymBudget, SymRules};
    let band = Band::new(1e-9, 1e-8).unwrap();
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let k = Sym::<f64>::from_f64;
    for (what, at, y0) in [("the origin", 0.0, 0.0), ("off it", 2.0, 0.0), ("the origin, held off", 0.0, 1.0)] {
        let (said, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let l = Sym::param(ParamSymbol::new(1), at);
            let (a, b) = (k(1.0), k(1e-4));
            let s = l * l + k(y0);
            let c = (s * b).atan2(s * a).sin_cos().0;
            let c2 = (s * b).atan2(s * a).sin_cos().1;
            let r = (a * a + b * b).sqrt();
            ((c2 - a / r).sign_within(band), (c - b / r).sign_within(band), (c2 - a / r).value())
        });
        println!("ZF {what}: cos {:?} sin {:?} value {:e}", said.0, said.1, said.2);
    }
}
