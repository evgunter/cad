//! **No constant stands below the line** (`sym::form`'s module docs):
//! a quotient whose denominator is a constant is the numerator divided
//! by it, over one, so a quotient of integers and the literal of the
//! same number are one form. Each row is asked of the PLAIN form alone
//! (`SymRules::none()`), where nothing else could reach it, and each
//! theorem is checked against the margin's value at the point.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::with_session_rules;
use geom_core::{ParamSymbol, Real, Sym, SymBudget, SymRules};

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

fn p(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// Whether the plain form proves `build()` zero under `budget`, after
/// checking that a proof is numerically zero at the point.
fn proven(budget: SymBudget, build: impl FnOnce() -> Sym<f64>) -> bool {
    let ((out, value), counts) = with_session_rules(budget, SymRules::none(), || {
        let m = build();
        (
            geom_core::k_stats::decide("sym_constant_denominator_row", Margin::of(m), band()),
            m.value(),
        )
    });
    let proof = matches!(out, Ok(Sign::Zero)) && counts.symbolic == 1;
    assert!(
        !proof || value.abs() <= 1.0e-12,
        "proved identically zero, but the value at the point is {value:e}: UNSOUND"
    );
    proof
}

fn wide() -> SymBudget {
    SymBudget {
        max_terms: 4096,
        max_degree: 128,
    }
}

/// An atom keyed on `3·8⁻¹·x` is the atom keyed on `0.375·x`: the two
/// arguments are one form, so `sqrt` of each is one indeterminate and
/// their difference is the zero form. Were `8` left below the line the
/// two digests would differ and the atoms would not cancel.
#[test]
fn a_quotient_of_integers_and_its_literal_key_one_atom() {
    let atom_difference = || {
        let x = p("x", 2.0);
        let three_eighths = Sym::<f64>::integer(3_u32) / Sym::<f64>::integer(8_u32);
        (x * three_eighths).sqrt() - (x * Sym::from_f64(0.375)).sqrt()
    };
    assert!(proven(wide(), atom_difference));
    // The rational `1/3` is not its rounded share: the fold divides
    // exactly, so the atom over `x·3⁻¹` is not the atom over `x` times
    // the `f64` nearest a third.
    let rounded = || {
        let x = p("x", 2.0);
        let third = Sym::<f64>::integer(1_u32) / Sym::<f64>::integer(3_u32);
        (x * third).sqrt() - (x * Sym::share(geom_core::Share::of(1_u32, 3_u32))).sqrt()
    };
    assert!(!proven(wide(), rounded));
}

/// **Sums over one atom keep one denominator.** Twelve terms `x_k / A`,
/// every other one scaled by `1·3⁻¹`, summed, against the same sum with
/// `A` divided once at the end. Folded, every term is over `A` and the
/// sums share it; with `3·A` below half the terms, each sum would
/// cross-multiply `A` and `3·A` and the denominator's degree would climb
/// with the term count, past a budget of degree 8.
#[test]
fn sums_scaled_by_a_quotient_of_integers_share_their_denominator() {
    let tight = SymBudget {
        max_terms: 4096,
        max_degree: 8,
    };
    let sums = || {
        let a = p("a", 2.0).sqrt();
        let third = Sym::<f64>::integer(1_u32) / Sym::<f64>::integer(3_u32);
        let terms: Vec<(Sym<f64>, Sym<f64>)> = (0..12_u32)
            .map(|k| {
                let w = if k % 2 == 1 { third } else { Sym::one() };
                (p(&format!("x{k}"), f64::from(k) + 1.0), w)
            })
            .collect();
        let each = terms
            .iter()
            .fold(Sym::zero(), |acc, &(x, w)| acc + (x / a) * w);
        let once = terms.iter().fold(Sym::zero(), |acc, &(x, w)| acc + x * w) / a;
        each - once
    };
    assert!(proven(tight, sums));
}
