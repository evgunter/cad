//! **A claim on a bound reads alike at every scalar**
//! (`k_stats::decide_bound`, DESIGN `[verdicts.bound]`): the rule written
//! out over the two ends of the margin, at `f64`, at `Interval` (points,
//! boxes, ends one ulp either side of each band edge, ends at infinity),
//! at a dual over each, and at the symbolic scalar over a box.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI at a merge: it is one row,
//! `a_claim_leaves_one_sample_at_the_recording_scalar`, whose sample
//! `tools/k-lint`'s litmus reads there too, one for one claim. Run it
//! with `--features probe`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::interval::Interval;
use geom_core::k_stats::{Bracket, Kept, decide, decide_bound};
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::with_session;
use geom_core::test_support::claim_on_a_bound;
use geom_core::{Dual, ParamSymbol, Sym, Tol};
use geom_core::{NonzeroSign, Real};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        Claim,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance has a linear band")
}

/// Ends that matter: each band edge and its two neighbours, on both
/// sides of zero, zero, far values and the infinities.
fn ends(band: Band) -> Vec<f64> {
    let (z, k) = (band.zero(), band.escalate());
    let mut out = vec![f64::NEG_INFINITY, -1.0, 0.0, -0.0, 1.0, f64::INFINITY];
    for edge in [z, k, 0.5 * z, 3.0 * z, 40.0 * z] {
        for at in [edge.next_down(), edge, edge.next_up()] {
            out.extend([at, -at]);
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

#[test]
fn the_rule_holds_at_every_end_at_interval_and_its_dual() {
    let band = band();
    let ends = ends(band);
    let (mut held, mut failed, mut open) = (0, 0, 0);
    for &lo in &ends {
        for &hi in &ends {
            if lo > hi || (lo.is_infinite() && lo == hi) {
                continue;
            }
            let within = Interval::from_bounds(lo, hi);
            let says = claim_on_a_bound((lo, hi), band);
            let one = decide_bound(Asked::Claim, Margin::of(within), band);
            assert_eq!(one.as_ref().ok(), says.as_ref(), "[{lo:e}, {hi:e}]");
            match says {
                Some(Kept::Holds) => held += 1,
                Some(Kept::Fails) => failed += 1,
                None => open += 1,
            }
            // What stays open is the whole margin's own refusal.
            if let Err(e) = &one {
                let two = decide(Asked::Claim, Margin::of(within), band).unwrap_err();
                assert_eq!(e, &two, "[{lo:e}, {hi:e}]");
            }
            // A dual over the enclosure reads its value.
            let dual = decide_bound(Asked::Claim, Margin::of(Dual::variable(within)), band);
            assert_eq!(dual.ok(), says, "dual over [{lo:e}, {hi:e}]");
            if lo == hi {
                let at = decide_bound(Asked::Claim, Margin::of(lo), band);
                assert_eq!(at.ok(), says, "{lo:e} at f64");
                let dual = decide_bound(Asked::Claim, Margin::of(Dual::variable(lo)), band);
                assert_eq!(dual.ok(), says, "dual at {lo:e}");
            }
        }
    }
    assert!(
        held > 50 && failed > 20 && open > 50,
        "{held} {failed} {open}"
    );
}

/// **One record for one claim**, its answer: `Zero` where it holds, on
/// whichever side of the bound, and `Negative` where it fails.
#[test]
fn a_claim_over_a_box_logs_one_record() {
    let band = band();
    let z = band.zero();
    for (lo, hi, sign) in [
        (-0.5 * z, 40.0 * z, Some(Sign::Zero)),
        (3.0 * z, 5.0 * z, Some(Sign::Zero)),
        (-0.5 * z, 0.5 * z, Some(Sign::Zero)),
        (40.0 * z, 50.0 * z, Some(Sign::Zero)),
        (-50.0 * z, -40.0 * z, Some(Sign::Negative)),
        (-3.0 * z, 40.0 * z, None),
        (-5.0 * z, -3.0 * z, None),
    ] {
        let bracket = Bracket::open();
        let _ = decide_bound(
            Asked::Claim,
            Margin::of(Interval::from_bounds(lo, hi)),
            band,
        );
        let r = bracket.finish();
        let signs: Vec<_> = r.verdicts.iter().map(|v| v.sign).collect();
        assert_eq!(
            (signs, r.escalations.len()),
            (sign.into_iter().collect(), usize::from(sign.is_none())),
            "[{lo:e}, {hi:e}]"
        );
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

/// **At the symbolic scalar** a margin over a box reads as its enclosure
/// does, a margin that is zero as a form holds both ways, and no claim
/// holds on a margin that reaches past its bound.
#[test]
fn the_rule_holds_at_the_symbolic_scalar() {
    let band = band();
    let z = band.zero();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for (lo, hi) in [
        (-0.5 * z, 40.0 * z),
        (3.0 * z, 5.0 * z),
        (-3.0 * z, 40.0 * z),
        (-3.0 * z, 3.0 * z),
        (-5.0 * z, -3.0 * z),
        (-50.0 * z, -40.0 * z),
        (-1.0, 1.0),
        (0.0, 1.0),
    ] {
        let (one, _) = with_session(budget, || {
            decide_bound(Asked::Claim, Margin::of(over("w", lo, hi)), band)
        });
        assert_eq!(
            one.ok(),
            claim_on_a_bound((lo, hi), band),
            "a parameter over [{lo:e}, {hi:e}]"
        );
        // The mirror claim, on the negated margin.
        let (mirror, _) = with_session(budget, || {
            decide_bound(Asked::Claim, Margin::of(-over("w", lo, hi)), band)
        });
        assert_eq!(
            mirror.ok(),
            claim_on_a_bound((-hi, -lo), band),
            "mirror of [{lo:e}, {hi:e}]"
        );
        // Zero as a form: both claims hold, however wide the number.
        let (same, _) = with_session(budget, || {
            let w = over("w", lo, hi);
            let m = w * w - w * w;
            (
                decide_bound(Asked::Claim, Margin::of(m), band).ok(),
                decide_bound(Asked::Claim, Margin::of(-m), band).ok(),
            )
        });
        assert_eq!(
            same,
            (Some(Kept::Holds), Some(Kept::Holds)),
            "[{lo:e}, {hi:e}]"
        );
    }
    // A margin that is a square is never past its bound, and one that is
    // a square's negation is never short of it: what the box's number
    // says of each, and no more.
    let (square, _) = with_session(budget, || {
        let w = over("w", -1.0, 1.0);
        (
            decide_bound(Asked::Claim, Margin::of(w * w), band).ok(),
            decide_bound(Asked::Claim, Margin::of(-(w * w)), band).ok(),
        )
    });
    assert_eq!(square, (Some(Kept::Holds), None));
}

/// **A claim is read through the read door too**: `2w − w` over
/// `w ∈ [0, 40ε]` has a value that reaches 40ε past the bound and an
/// expression that reaches none of the way, and the claim holds on the
/// expression; moved 3ε down, the expression reaches past the band's zero
/// and the claim is undecided, its band the plain one.
#[test]
fn a_claim_is_read_on_its_margins_expression() {
    let band = band();
    let z = band.zero();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    let read = |down: f64| {
        with_session(budget, || {
            let w = over("w", 0.0, 40.0 * z);
            let m = w * Sym::from_f64(2.0) - w - Sym::from_f64(down);
            decide_bound(Asked::Claim, Margin::of(m), band)
        })
        .0
    };
    assert_eq!(read(0.0).ok(), Some(Kept::Holds));
    assert_eq!(read(3.0 * z).map_err(|e| e.source().band), Err(band));
}

/// **The recording scalar leaves one sample for one claim**, at the
/// claim's own margin: a claim that holds is no refusal in the K sweep's
/// count, and one that holds in the band's allowed side is a `Zero` past
/// `band_zero`, which is no evidence about K (`decide_bound`'s docs).
#[test]
#[cfg(feature = "probe")]
fn a_claim_leaves_one_sample_at_the_recording_scalar() {
    use geom_core::k_stats::{Probe, SampleOutcome, start_recording, take_samples};
    let band = band();
    let z = band.zero();
    for (within, outcome) in [
        (40.0 * z, SampleOutcome::Definite(Sign::Positive)),
        (3.0 * z, SampleOutcome::Definite(Sign::Zero)),
        (0.0, SampleOutcome::Definite(Sign::Zero)),
        (-3.0 * z, SampleOutcome::Indeterminate),
        (-40.0 * z, SampleOutcome::Definite(Sign::Negative)),
    ] {
        start_recording();
        let _ = decide_bound(Asked::Claim, Margin::of(Probe(within)), band);
        let samples: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.predicate, s.margin, s.band_zero, s.outcome))
            .collect();
        assert_eq!(samples, [(Asked::Claim.erased(), within, z, outcome)]);
    }
}

/// The margins a claim is asked about at the symbolic scalar: held with a sign and with none, at its bound,
/// undecided and broken.
fn asked(z: f64) -> [(f64, f64); 6] {
    [
        (40.0 * z, 50.0 * z),
        (3.0 * z, 5.0 * z),
        (-0.5 * z, 40.0 * z),
        (-0.5 * z, 0.5 * z),
        (-3.0 * z, 40.0 * z),
        (-50.0 * z, -40.0 * z),
    ]
}

/// **The shape report reads one decision for one claim**, answered as
/// the claim was: a claim that holds is no blocked decision.
#[test]
fn a_claim_is_one_decision_in_the_shape_report() {
    use geom_core::sym::report::{ShapeOutcome, start_shape_report, take_shape_report};
    let band = band();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for (lo, hi) in asked(band.zero()) {
        start_shape_report();
        let (kept, _) = with_session(budget, || {
            decide_bound(Asked::Claim, Margin::of(over("w", lo, hi)), band)
        });
        let shapes = take_shape_report();
        let outcomes: Vec<_> = shapes.iter().map(|s| (s.predicate, s.outcome)).collect();
        let [(asked, outcome)] = outcomes[..] else {
            panic!("[{lo:e}, {hi:e}]: {outcomes:?}");
        };
        assert_eq!(asked, Asked::Claim.erased());
        assert_eq!(
            outcome == ShapeOutcome::Indeterminate,
            kept.is_err(),
            "[{lo:e}, {hi:e}]: {outcome:?}"
        );
    }
}

/// **The session counts one decision for one claim**, as it counts one
/// for a sign asked of the same margin, and the margin is all it works
/// on: the receipt is the sign's own. Red where a claim is read twice, or
/// on a margin of its own.
#[test]
fn a_claim_is_one_decision_in_the_sessions_counts() {
    let band = band();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for (lo, hi) in asked(band.zero()) {
        let (_, claim) = with_session(budget, || {
            decide_bound(Asked::Claim, Margin::of(over("w", lo, hi)), band).is_ok()
        });
        let (_, sign) = with_session(budget, || {
            decide(Asked::Claim, Margin::of(over("w", lo, hi)), band).is_ok()
        });
        assert_eq!(claim.symbolic + claim.numeric, 1, "[{lo:e}, {hi:e}]");
        assert_eq!(claim, sign, "[{lo:e}, {hi:e}]");
    }
}

/// The reading `topo::clearance` had before the door (PR 10161's
/// `decide_one_sided`), copied: the whole margin's sign, and where the
/// band leaves it open, a Zero of its part on the side that fails.
fn one_sided_before(
    margin: Interval,
    fails: NonzeroSign,
    band: Band,
) -> Result<Sign, geom_core::Escalation<Asked>> {
    let (whole, whole_run) =
        geom_core::k_stats::detached(|| decide(Asked::Claim, Margin::of(margin), band));
    if whole.is_err() {
        let zero = Interval::from_f64(0.0);
        let past = match fails {
            NonzeroSign::Negative => margin.min(zero),
            NonzeroSign::Positive => margin.max(zero),
        };
        let (part, part_run) =
            geom_core::k_stats::detached(|| decide(Asked::Claim, Margin::of(past), band));
        if let Ok(Sign::Zero) = part {
            drop(whole_run);
            geom_core::k_stats::splice(part_run);
            return Ok(Sign::Zero);
        }
        drop(part_run);
    }
    geom_core::k_stats::splice(whole_run);
    whole
}

/// What a reading left on the log: its verdicts' signs and how many
/// escalations.
fn logged<R>(read: impl FnOnce() -> R) -> (R, Vec<Sign>, usize) {
    let bracket = Bracket::open();
    let out = read();
    let r = bracket.finish();
    (
        out,
        r.verdicts.iter().map(|v| v.sign).collect(),
        r.escalations.len(),
    )
}

/// **The door answers as the reading it replaced did**, for a lower
/// bound, an upper bound and a lower bound on a gap, over every pair of
/// ends, and each leaves one record. The door's is the claim's answer, where
/// the old reading left the margin's sign: `Negative` where the claim fails
/// and `Zero` where it holds. For an upper bound the door reads the margin
/// mirrored.
#[test]
fn the_door_answers_as_the_reading_it_replaced() {
    let band = band();
    let ends = ends(band);
    // The answer that an old sign gave, where `fails` is the one it broke on.
    let answers = |signs: &[Sign], fails: Sign| -> Vec<Sign> {
        let answer = |s: &Sign| {
            if *s == fails {
                Sign::Negative
            } else {
                Sign::Zero
            }
        };
        signs.iter().map(answer).collect()
    };
    let mut compared = 0;
    for &lo in &ends {
        for &hi in &ends {
            if lo > hi || (lo.is_infinite() && lo == hi) {
                continue;
            }
            // `margin` is `d - bound`, as the old reading took it.
            let margin = Interval::from_bounds(lo, hi);
            // A lower bound: answered (broken) or clear.
            let (old, old_signs, old_esc) =
                logged(|| one_sided_before(margin, NonzeroSign::Negative, band));
            let (new, new_signs, new_esc) =
                logged(|| decide_bound(Asked::Claim, Margin::of(margin), band));
            assert_eq!(
                old.as_ref().ok().map(|s| *s == Sign::Negative),
                new.as_ref().ok().map(|k| *k == Kept::Fails),
                "a lower bound at [{lo:e}, {hi:e}]"
            );
            assert_eq!(
                (answers(&old_signs, Sign::Negative), old_esc),
                (new_signs, new_esc),
                "[{lo:e}, {hi:e}]"
            );
            assert_eq!(old_signs.len() + old_esc, 1, "[{lo:e}, {hi:e}]");
            if let (Err(old), Err(new)) = (&old, &new) {
                assert_eq!(old, new, "a lower bound's refusal at [{lo:e}, {hi:e}]");
            }
            // A gap's lower bound clears where the old bar's `at` did.
            assert_eq!(
                matches!(old, Ok(Sign::Positive | Sign::Zero)),
                new == Ok(Kept::Holds),
                "a gap at [{lo:e}, {hi:e}]"
            );
            // An upper bound: answered (kept) or clear (broken).
            let (old, old_signs, old_esc) =
                logged(|| one_sided_before(margin, NonzeroSign::Positive, band));
            let (new, new_signs, new_esc) =
                logged(|| decide_bound(Asked::Claim, Margin::of(-margin), band));
            assert_eq!(
                old.as_ref().ok().map(|s| *s != Sign::Positive),
                new.as_ref().ok().map(|k| *k == Kept::Holds),
                "an upper bound at [{lo:e}, {hi:e}]"
            );
            assert_eq!(
                (answers(&old_signs, Sign::Positive), old_esc),
                (new_signs, new_esc),
                "[{lo:e}, {hi:e}]"
            );
            if let (Err(old), Err(new)) = (&old, &new) {
                assert_eq!(
                    (
                        old.source().terminal_sliver,
                        old.source().margin.is_invalid()
                    ),
                    (
                        new.source().terminal_sliver,
                        new.source().margin.is_invalid()
                    ),
                    "an upper bound's refusal at [{lo:e}, {hi:e}]"
                );
            }
            // A gap past an upper bound: the old bar's `past`.
            let past = matches!(
                decide(Asked::Claim, Margin::of(margin), band),
                Ok(Sign::Positive)
            );
            assert_eq!(
                past,
                new == Ok(Kept::Fails),
                "a gap past at [{lo:e}, {hi:e}]"
            );
            compared += 1;
        }
    }
    assert!(compared > 600, "{compared}");
}
