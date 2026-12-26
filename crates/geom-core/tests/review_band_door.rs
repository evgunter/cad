//! Reviewer's rows of `k_stats::decide_past` against `decide`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{BandSide, Bracket, decide, decide_past};
use geom_core::sym::{ParamSymbol, with_session};
use geom_core::{Band, Interval, Margin, Real, Sign, Sym, Tol};

geom_core::decisions! {
    /// What these rows decide.
    enum Asked {
        Length,
    }
}

fn over(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// **At the symbolic scalar the reading, its zero and its sign's
/// escalation are `decide`'s**, on lengths whose value and expression
/// have different enclosures: `a·w − b·w + c`.
#[test]
fn review_the_symbolic_reading_keeps_decides_zero_and_escalation() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    let mut seen = [0; 4];
    let (mut parted, mut flags) = (Vec::new(), Vec::new());
    for a in [1.0, 2.0, 5.0] {
        for b in [0.0, 1.0, 2.0, 5.0] {
            if b > a {
                continue;
            }
            for c in [0.0, 0.4, 0.9, 1.0, 1.5, 6.0, 9.5, 10.0, 11.0] {
                for (lo, hi) in [
                    (0.0, 0.05),
                    (0.0, 0.5),
                    (0.5, 0.9),
                    (0.0, 2.0),
                    (1.0, 3.0),
                    (0.0, 9.0),
                ] {
                    let at = format!("{a}w-{b}w+{c}, w in [{lo},{hi}]");
                    with_session(budget, || {
                        let w = over("review_w", lo * z, hi * z);
                        let k = Sym::<Interval>::from_f64;
                        let m = || Margin::of(w * k(a) - w * k(b) + k(c * z));
                        let past = decide_past(Asked::Length, m(), band);
                        let sign = decide(Asked::Length, m(), band);
                        match past {
                            Ok(BandSide::Past) => {
                                seen[0] += 1;
                                assert_eq!(sign, Ok(Sign::Positive), "{at}");
                            }
                            Ok(BandSide::Within(within)) => {
                                assert_ne!(sign.as_ref().ok(), Some(&Sign::Positive), "{at}");
                                if within.is_zero() != sign.is_ok() {
                                    parted.push(format!(
                                        "{at}: is_zero {} where decide says {sign:?}",
                                        within.is_zero()
                                    ));
                                }
                                let frame = Bracket::open();
                                let zero = within.is_zero();
                                let left = within.escalate();
                                assert_eq!(
                                    frame.finish().escalations.len(),
                                    usize::from(left.is_some())
                                );
                                let want = sign.err().map(geom_core::Escalation::erased);
                                if let (Some(l), Some(w)) = (left, want)
                                    && l.terminal_sliver != w.terminal_sliver
                                {
                                    flags.push(format!(
                                        "{at}: final {} where decide's is {}",
                                        l.terminal_sliver, w.terminal_sliver
                                    ));
                                }
                                seen[1 + usize::from(zero)] += 1;
                            }
                            Err(e) => {
                                seen[3] += 1;
                                assert!(sign.is_err(), "{at}");
                                assert!(!e.source().terminal_sliver, "{at}");
                            }
                        }
                    });
                }
            }
        }
    }
    println!("past, sliver, zero, undecided: {seen:?}");
    assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
    println!(
        "{} parted zeros, {} parted flags",
        parted.len(),
        flags.len()
    );
    for l in parted.iter().take(4).chain(flags.iter().take(4)) {
        println!("  {l}");
    }
    assert!(
        parted.is_empty() && flags.is_empty(),
        "not as decide reads it"
    );
}

/// **A length that rounds or encloses below zero is within the band**, and
/// one that encloses below its far edge is undecided.
#[test]
fn review_a_length_that_reaches_below_zero() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let read = |lo: f64, hi: f64| {
        decide_past(
            Asked::Length,
            Margin::of(Interval::from_bounds(lo * z, hi * z)),
            band,
        )
        .ok()
        .map(|p| p == BandSide::Past)
    };
    assert_eq!(read(-5.0, 5.0), Some(false));
    assert_eq!(read(-20.0, 20.0), None);
    assert_eq!(
        decide_past(Asked::Length, Margin::of(-5.0 * z), band).map(|p| p == BandSide::Past),
        Ok(false)
    );
    for bad in [f64::NAN, f64::NEG_INFINITY] {
        let got =
            std::panic::catch_unwind(|| decide_past(Asked::Length, Margin::of(bad), band).is_err());
        println!("{bad}: {got:?}");
    }
}
