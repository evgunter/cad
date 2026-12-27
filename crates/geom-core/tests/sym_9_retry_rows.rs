//! **The retry ladder at the scalar door** (`geom_core::SymRetry`) —
//! decisions the FIRST attempt refuses, driven through
//! `sym::with_session_retry` at each shape through the public API, with
//! the receipt read.
//!
//! Every margin here is identically zero as a real, so a `theorem` is
//! a true claim and a `numeric` is the tier declining; the rows read
//! `SymCounts`, not the answer, because the numeric channel answers
//! `Zero` inside the band either way.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::{with_session_retry, with_session_rules};
use geom_core::{ParamSymbol, Real, Sym, SymBudget, SymCounts, SymRetry, SymRules};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        Sym9Retry,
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

fn p(name: &str, v: f64) -> Sym<f64> {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), v)
}

/// `margin`'s decision by a caller that keeps the proof of its zero: at a
/// point scalar the number of a zero is one already, and the ring's attempt is
/// made only where the proof is kept (`geom_core::sym::Asks::KeptProof`).
fn decide(margin: Margin<Sym<f64>>) -> Result<Sign, geom_core::Escalation<Asked>> {
    geom_core::k_stats::decide_keeping_proof(Asked::Sym9Retry, margin, band())
        .map(|sought| sought.decided().sign)
}

fn label(out: Result<Sign, geom_core::Escalation<Asked>>, c: &SymCounts) -> String {
    match out {
        Ok(Sign::Zero) if c.symbolic == 1 => "proven".to_owned(),
        Ok(s) => format!("numeric {s:?}"),
        Err(e) => format!("refused {:?}", e.source().margin),
    }
}

/// One decision through the ladder `retry`, answering `(label, counts)`.
fn through(retry: SymRetry, build: impl FnOnce() -> Sym<f64>) -> (String, SymCounts) {
    let (out, counts) = with_session_retry(budget(), SymRules::shipped(), retry, || {
        decide(Margin::of(build()))
    });
    (label(out, &counts), counts)
}

/// `c^n` as a left-associated chain, and as `(c^a)·(c^(n-a))` — two
/// spellings of ONE constant whose partial products differ, so the
/// ring refuses them at different nodes and the two freeze into
/// different indeterminates.
fn two_spellings(n: usize, a: usize) -> Sym<f64> {
    let c = || Sym::<f64>::from_f64(1.0 / 3.0);
    let chain = |k: usize| (1..k).fold(c(), |acc, _| acc * c());
    chain(n) - chain(a) * chain(n - a)
}

/// **The ring retry, end to end**: `(1/3)^5` is a 263-bit odd
/// mantissa, so the shipped ring (256) refuses the products and both
/// spellings freeze; a 512-bit retry builds them and the difference is
/// the zero polynomial. The identity of reals is the same at either
/// width — the integers are exact — so the retry's zero is a theorem.
#[test]
fn a_product_past_256_that_fits_at_512_is_closed_by_the_ring_retry() {
    let (none, c0) = through(SymRetry::none(), || two_spellings(5, 2));
    println!("no ladder      : {none} {c0:?}");
    assert_eq!(c0.numeric, 1, "the shipped ring refuses 263 bits");
    assert_eq!(c0.retried, 0);

    let r512 = SymRetry {
        bits: Some(512),
        ..SymRetry::none()
    };
    let (l512, c512) = through(r512, || two_spellings(5, 2));
    println!("ring 512       : {l512} {c512:?}");
    assert_eq!(l512, "proven", "512 bits builds both products");
    assert_eq!(c512.symbolic, 1);
    assert_eq!(c512.retried, 1, "`retried` says the ladder carried it");
    assert_eq!(c512.numeric, 0);

    // The measured ladder has no ring attempt at all.
    let (shipped, cs) = through(SymRetry::kept_atom(), || two_spellings(5, 2));
    println!("kept_atom      : {shipped} {cs:?}");
    assert_eq!(cs.numeric, 1, "`kept_atom` offers no wider ring");
    assert_eq!(cs.retried, 0);
}

/// **And one that fits at neither.** `(1/3)^11` is 577 bits: past 256
/// and past 512, so the ring retry is offered and declines and the
/// decision stays numeric with `retried` at zero — the spec's negative
/// row, built independently.
#[test]
fn a_product_past_512_stays_numeric_under_a_512_bit_ladder() {
    let r512 = SymRetry {
        bits: Some(512),
        ..SymRetry::kept_atom()
    };
    let (l, c) = through(r512, || two_spellings(11, 5));
    println!("ring 512 + kept atom on 577 bits: {l} {c:?}");
    assert_eq!(c.numeric, 1, "577 bits is past 512 too");
    assert_eq!(c.symbolic, 0);
    assert_eq!(c.retried, 0, "a refused ladder carries nothing");

    let r1024 = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    let (l, c) = through(r1024, || two_spellings(11, 5));
    println!("ring 1024 on 577 bits          : {l} {c:?}");
    assert_eq!(l, "proven", "1024 bits reaches it");
    assert_eq!(c.retried, 1);
}

/// **The widened bound does not leak to the NEXT decision.** Two
/// decisions in one session, each past the shipped ring and inside
/// 512: if `with_coeff_bound`'s guard left the ring wide, the second
/// decision's FIRST attempt would close it and `retried` would read 1
/// instead of 2.
#[test]
fn a_retrys_wider_ring_does_not_leak_into_the_next_decision() {
    let retry = SymRetry {
        bits: Some(512),
        ..SymRetry::none()
    };
    let (_, counts) = with_session_retry(budget(), SymRules::shipped(), retry, || {
        let a = decide(Margin::of(two_spellings(5, 2)));
        let b = decide(Margin::of(two_spellings(6, 2)));
        (a, b)
    });
    println!("two decisions under a 512 ladder: {counts:?}");
    assert_eq!(counts.symbolic, 2, "both close on their retry");
    assert_eq!(
        counts.retried, 2,
        "each paid its own retry — a bound left wide would have closed the second \
         on its FIRST attempt and left `retried` at 1"
    );
}

/// **And not into the next SESSION**: the same margin, decided in a
/// session with no ladder after one with a 1024-bit ladder, is numeric
/// again.
#[test]
fn a_retrys_wider_ring_does_not_leak_into_the_next_session() {
    let r1024 = SymRetry {
        bits: Some(1024),
        ..SymRetry::none()
    };
    let (_, wide) = through(r1024, || two_spellings(11, 5));
    assert_eq!(wide.symbolic, 1);
    let (after, c) = through(SymRetry::none(), || two_spellings(11, 5));
    println!("after a 1024 session, with no ladder: {after} {c:?}");
    assert_eq!(c.numeric, 1, "the session's ring is COEFF_BITS again");
}

/// **A retry's form never serves the FIRST attempt** — the separation
/// `Session::retries` is for. The SAME margin is decided twice in one
/// session under a 512-bit ladder: the node ids are hash-consed, so
/// the second decision asks the same nodes the first one's retry
/// built. If a retry's forms went into `forms_early`/`forms_door`, the
/// second decision would close on its FIRST attempt and `retried`
/// would read 1 while `symbolic` read 2.
#[test]
fn a_retrys_form_never_serves_the_first_attempt() {
    let retry = SymRetry {
        bits: Some(512),
        ..SymRetry::none()
    };
    let (_, counts) = with_session_retry(budget(), SymRules::shipped(), retry, || {
        let a = decide(Margin::of(two_spellings(5, 2)));
        let b = decide(Margin::of(two_spellings(5, 2)));
        (a, b)
    });
    println!("the same margin twice under a 512 ladder: {counts:?}");
    assert_eq!(counts.symbolic, 2, "both close");
    assert_eq!(
        counts.retried, 2,
        "each closed on its OWN retry — a retry form served to the first attempt would \
         have closed the second there and left `retried` at 1"
    );
}

/// **The rule-E loss SYM-9's fewer-rules retry was built against is
/// closed at the first attempt.** The fixture is
/// `sym_rule_e_rows::rule_e_can_cost_a_theorem_to_the_coefficient_ring`
/// — a residual SYM-5's rule E froze on the coefficient ring, because
/// its scale step pushed a product past `COEFF_BITS`, and which a retry
/// with the rule shut recovered. The normal form is now in lowest terms
/// with no scale step and no dial, so the shipped tier proves it with no
/// ladder and nothing is re-asked; the ladder's own mechanism is pinned
/// by the 512-bit rows above.
fn rule_e_residual() -> Sym<f64> {
    let l33 = 5_559_060_566_555_523.0_f64; // 3^33, exact in f64
    let l27 = 7_625_597_484_987.0_f64; // 3^27
    let x = p("x", 1.5);
    let y = p("y", 1.5);
    let one = Sym::from_f64(1.0);
    let q = Sym::from_f64(l33) * Sym::from_f64(l33) * Sym::from_f64(l33) * Sym::from_f64(l27);
    let inv_q = one / q;
    let c = Sym::from_f64(0.1);
    let pf = (x + inv_q.abs()) / (x + c);
    let h = y + (one / Sym::from_f64(1000.0)).abs();
    (pf.sqrt().powi(2) * h).sqrt() - (pf * h).sqrt()
}

#[test]
fn the_rule_e_loss_is_closed_at_the_first_attempt() {
    for (name, retry) in [
        ("none", SymRetry::none()),
        ("kept_atom", SymRetry::kept_atom()),
    ] {
        let (l, c) = through(retry, rule_e_residual);
        println!("{name:<10}: {l} {c:?}");
        assert_eq!(l, "proven", "lowest terms reaches it ({name})");
        assert_eq!(c.symbolic, 1);
        assert_eq!(c.retried, 0, "the first attempt closes it ({name})");
    }
}

/// **A plain theorem is never re-asked, at any ladder.** The receipt
/// is bit-identical at `SymRetry::none()` and at every shape, and
/// `retried` is zero throughout — the "first attempt is identical with
/// the ladder and without it" claim, read off the counts.
#[test]
fn a_plain_theorem_is_the_same_receipt_at_every_shape() {
    let margin = || {
        let x = p("w", 0.37);
        x + Sym::from_f64(2.0) * x - Sym::from_f64(3.0) * x
    };
    let (_, base) = with_session_rules(budget(), SymRules::shipped(), || {
        decide(Margin::of(margin()))
    });
    for (name, retry) in [
        ("none", SymRetry::none()),
        ("kept_atom", SymRetry::kept_atom()),
        (
            "ring_512",
            SymRetry {
                bits: Some(512),
                ..SymRetry::kept_atom()
            },
        ),
    ] {
        let (l, c) = through(retry, margin);
        println!("{name:<10}: {l} {c:?}");
        assert_eq!(l, "proven");
        assert_eq!(
            (c.symbolic, c.numeric),
            (base.symbolic, base.numeric),
            "{name}: the ladder moved the first attempt's receipt"
        );
        assert_eq!(c.retried, 0, "{name}: the ladder was never entered");
        assert_eq!(c.frozen, base.frozen, "{name}: the plain walk's work moved");
    }
}

/// **The measured ladder's masks, applied to the shipped set, are the
/// shipped set minus one rule each, and minus rule D's folds of an arcsine
/// and of a direction's angle in both** (`SymRules::trig_of_asin`, whose doc
/// says why) — and the rule-G attempt is otherwise
/// `SymRules::without_canonical_root()`, rule G's two
/// halves shut with it as every constructor that shuts rule G spells
/// them.
#[test]
fn the_measured_ladders_masks_shut_one_rule_each_and_the_new_folds() {
    let s = SymRules::shipped();
    let [g, a] = SymRetry::kept_atom().without;
    let g = s.masked_by(g.unwrap());
    let a = s.masked_by(a.unwrap());
    println!("shipped   : {s:?}");
    println!("G shut    : {g:?}");
    println!("A shut    : {a:?}");
    assert_eq!(
        g,
        SymRules {
            trig_of_asin: false,
            ..SymRules::without_canonical_root()
        },
        "the rule-G attempt shuts rule G and the new folds"
    );
    assert_eq!(
        SymRules {
            sqrt_square: true,
            trig_of_asin: true,
            ..a
        },
        s,
        "the rule-A mask took away more than rule A and the new folds"
    );
    assert!(
        !a.sqrt_square && !a.trig_of_asin,
        "the rule-A attempt shuts rule A and the new folds"
    );
}
