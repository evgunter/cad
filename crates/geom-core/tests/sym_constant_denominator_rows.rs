//! **No constant stands below the line** (`sym::form`'s module docs: a
//! denominator's scale goes above it when its keys are minted):
//! a quotient whose denominator is a constant is the numerator divided
//! by it, over one, so a quotient of integers and the literal of the
//! same number are one form. Each row is asked of the PLAIN form alone
//! (`SymRules::none()`), where nothing else could reach it, and each
//! theorem is checked against the margin's value at the point.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::with_session_rules;
use geom_core::{ParamSymbol, Real, Sym, SymBudget, SymRules};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        SymConstantDenominatorRow,
    }
}

fn band() -> Band {
    Band::new(1.0e-9, 1.0e-8).unwrap()
}

fn p(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// Whether the plain form proves `build()` zero under `budget`, after
/// checking that a proof is numerically zero at the point.
fn proven(budget: SymBudget, build: impl FnOnce() -> Sym<f64>) -> bool {
    proven_under(budget, SymRules::none(), build)
}

/// [`proven`] under the given rules.
fn proven_under(budget: SymBudget, rules: SymRules, build: impl FnOnce() -> Sym<f64>) -> bool {
    let ((out, value), counts) = with_session_rules(budget, rules, || {
        let m = build();
        (
            geom_core::k_stats::decide(Asked::SymConstantDenominatorRow, Margin::of(m), band()),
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

/// **One file assembles a form.** The invariant above is held by
/// `Form`'s constructors (`sym/form.rs`, `Form::held` and `poison`), so
/// no other file of the symbolic tier may write a `Form { .. }` literal
/// and route round them. A literal is `Form {` that is not a return type
/// (`-> Form {`), an `impl` or `for` head, or the struct's declaration.
#[test]
fn no_file_of_the_tier_but_form_writes_a_form_literal() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("sym.rs")];
    let dir = std::fs::read_dir(src.join("sym")).unwrap();
    files.extend(
        dir.map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs") && !p.ends_with("form.rs")),
    );
    assert!(files.len() > 10, "the tier's files: {files:?}");
    let mut literals = Vec::new();
    for path in &files {
        let text = test_utils::source::code_only(&std::fs::read_to_string(path).unwrap());
        for (n, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(at) = rest.find("Form {") {
                let word = rest[..at]
                    .chars()
                    .last()
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
                let before = rest[..at].trim_end();
                let named = ["->", "impl", " for", "struct"]
                    .iter()
                    .any(|head| before.ends_with(head));
                if word && !named {
                    literals.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                }
                rest = &rest[at + "Form {".len()..];
            }
        }
    }
    assert!(
        literals.is_empty(),
        "a Form literal outside sym/form.rs: {literals:#?}"
    );
}

/// **A fold-sensitive non-zero stays unproved.** Margins that vanish
/// only at `x = 0`, each one a wrong fold would close: `x/3 − 3x` (a fold
/// that multiplies by its constant), `x/3 − x·fl(1/3)` (one that reads
/// the rational as its rounded share), `x/(−2) − x/2` (one that drops a
/// negative constant's sign) and `x/(−2) + x/3`. Each is asked at
/// `x = 1e-11`, where its value is inside the zero band, so the decision
/// asks the tier rather than reading the value's sign. None is proved,
/// plain or shipped; a proof where the value is not zero is `proven`'s
/// UNSOUND.
#[test]
fn a_fold_sensitive_non_zero_stays_unproved() {
    type Case = fn() -> Sym<f64>;
    fn small() -> Sym<f64> {
        p("x", 1.0e-11)
    }
    let cases: [(&str, Case); 4] = [
        ("x/3 - 3x", || {
            let x = small();
            x / Sym::integer(3_u32) - x * Sym::integer(3_u32)
        }),
        ("x/3 - x*fl(1/3)", || {
            let x = small();
            x / Sym::integer(3_u32) - x * Sym::share(geom_core::Share::of(1_u32, 3_u32))
        }),
        ("x/(-2) - x/2", || {
            let x = small();
            x / (-Sym::<f64>::integer(2_u32)) - x / Sym::integer(2_u32)
        }),
        ("x/(-2) + x/3", || {
            let x = small();
            x / (-Sym::<f64>::integer(2_u32)) + x / Sym::integer(3_u32)
        }),
    ];
    for (what, build) in cases {
        for (rules, name) in [
            (SymRules::none(), "plain"),
            (SymRules::shipped(), "shipped"),
        ] {
            assert!(
                !proven_under(wide(), rules, build),
                "{what} proved zero under {name} rules"
            );
        }
    }
}
