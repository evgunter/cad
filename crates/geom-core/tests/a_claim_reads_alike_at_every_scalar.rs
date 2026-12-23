//! **A claim on a bound reads alike at every scalar**
//! (`k_stats::decide_bound`, DESIGN `[verdicts.bound]`): the rule written
//! out over the two ends of the margin, at `f64`, at `Interval` (points,
//! boxes, ends one ulp either side of each band edge, ends at infinity),
//! at a dual over each, and at the symbolic scalar over a box.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::interval::Interval;
use geom_core::k_stats::{self, Bracket, Kept, decide, decide_bound};
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::sym::with_session;
use geom_core::{Dual, ParamSymbol, Sym, Tol};
use geom_core::{NonzeroSign, Real};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance has a linear band")
}

/// The clause, over the ends of how far inside its bound the value is.
fn rule(lo: f64, hi: f64, band: Band) -> Option<Kept> {
    if lo >= -band.zero() {
        Some(Kept::Holds)
    } else if hi <= -band.escalate() {
        Some(Kept::Fails)
    } else {
        None
    }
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
            let says = rule(lo, hi, band);
            let one = decide_bound("claim", Margin::of(within), band);
            assert_eq!(one.as_ref().ok(), says.as_ref(), "[{lo:e}, {hi:e}]");
            match says {
                Some(Kept::Holds) => held += 1,
                Some(Kept::Fails) => failed += 1,
                None => open += 1,
            }
            // What stays open is the whole margin's own refusal.
            if let Err(e) = &one {
                let two = decide("claim", Margin::of(within), band).unwrap_err();
                assert_eq!(e, &two, "[{lo:e}, {hi:e}]");
            }
            // A dual over the enclosure reads its value.
            let dual = decide_bound("claim", Margin::of(Dual::variable(within)), band);
            assert_eq!(dual.ok(), says, "dual over [{lo:e}, {hi:e}]");
            if lo == hi {
                let at = decide_bound("claim", Margin::of(lo), band);
                assert_eq!(at.ok(), says, "{lo:e} at f64");
                let dual = decide_bound("claim", Margin::of(Dual::variable(lo)), band);
                assert_eq!(dual.ok(), says, "dual at {lo:e}");
            }
        }
    }
    assert!(
        held > 50 && failed > 20 && open > 50,
        "{held} {failed} {open}"
    );
}

/// **One record for one claim**, whatever decided it, and the record of
/// a claim that holds on its second reading carries the whole margin.
#[test]
fn a_claim_over_a_box_logs_one_record() {
    let band = band();
    let z = band.zero();
    for (lo, hi, sign) in [
        (-0.5 * z, 40.0 * z, Some(Sign::Zero)),
        (3.0 * z, 5.0 * z, Some(Sign::Zero)),
        (-0.5 * z, 0.5 * z, Some(Sign::Zero)),
        (40.0 * z, 50.0 * z, Some(Sign::Positive)),
        (-50.0 * z, -40.0 * z, Some(Sign::Negative)),
        (-3.0 * z, 40.0 * z, None),
        (-5.0 * z, -3.0 * z, None),
    ] {
        let bracket = Bracket::open();
        let _ = decide_bound("claim", Margin::of(Interval::from_bounds(lo, hi)), band);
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
/// does, a margin that is zero as a form holds both ways, and the part
/// past the bound is proved zero of no margin that reaches past it.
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
            decide_bound("claim", Margin::of(over("w", lo, hi)), band)
        });
        assert_eq!(
            one.ok(),
            rule(lo, hi, band),
            "a parameter over [{lo:e}, {hi:e}]"
        );
        // The mirror claim, on the negated margin.
        let (mirror, _) = with_session(budget, || {
            decide_bound("claim", Margin::of(-over("w", lo, hi)), band)
        });
        assert_eq!(
            mirror.ok(),
            rule(-hi, -lo, band),
            "mirror of [{lo:e}, {hi:e}]"
        );
        // Zero as a form: both claims hold, however wide the number.
        let (same, _) = with_session(budget, || {
            let w = over("w", lo, hi);
            let m = w * w - w * w;
            (
                decide_bound("claim", Margin::of(m), band).ok(),
                decide_bound("claim", Margin::of(-m), band).ok(),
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
            decide_bound("claim", Margin::of(w * w), band).ok(),
            decide_bound("claim", Margin::of(-(w * w)), band).ok(),
        )
    });
    assert_eq!(square, (Some(Kept::Holds), None));
}

/// **The recording scalar leaves one sample for one claim.** Red on
/// `0ecd49c32`: a claim that holds on its second reading leaves an
/// `Indeterminate` sample at its margin and a `Zero` one at margin 0.
#[test]
#[ignore = "red on the reviewed head: two samples for one claim"]
#[cfg(feature = "probe")]
fn a_claim_leaves_one_sample_at_the_recording_scalar() {
    use geom_core::k_stats::{Probe, start_recording, take_samples};
    let band = band();
    let z = band.zero();
    for within in [40.0 * z, 3.0 * z, 0.0, -3.0 * z, -40.0 * z] {
        start_recording();
        let _ = decide_bound("claim", Margin::of(Probe(within)), band);
        let samples = take_samples();
        assert_eq!(samples.len(), 1, "{within:e}: {samples:?}");
    }
}

/// **The shape report reads one decision for one claim**, answered as
/// the claim was: a claim that holds on its second reading is no
/// blocked decision. Red on `0ecd49c32`: the report reads an
/// `Indeterminate` decision and a `NumericZero` one.
#[test]
#[ignore = "red on the reviewed head: two decisions for one claim"]
fn a_claim_is_one_decision_in_the_shape_report() {
    use geom_core::sym::report::{ShapeOutcome, start_shape_report, take_shape_report};
    let band = band();
    let z = band.zero();
    let budget = crate::m10_10_r2_probes::shipped_budget();
    start_shape_report();
    let (kept, _) = with_session(budget, || {
        decide_bound("claim", Margin::of(over("w", -0.5 * z, 40.0 * z)), band)
    });
    let shapes = take_shape_report();
    assert_eq!(kept.ok(), Some(Kept::Holds));
    let outcomes: Vec<_> = shapes.iter().map(|s| (s.predicate, s.outcome)).collect();
    assert_eq!(outcomes.len(), 1, "{outcomes:?}");
    assert_ne!(outcomes[0].1, ShapeOutcome::Indeterminate, "{outcomes:?}");
}

/// The reading `topo::clearance` had before the door (PR 10161's
/// `decide_one_sided`), copied: the whole margin's sign, and where the
/// band leaves it open, a Zero of its part on the side that fails.
fn one_sided_before(
    margin: Interval,
    fails: NonzeroSign,
    band: Band,
) -> Result<Sign, geom_core::Indeterminate> {
    let (whole, whole_run) = k_stats::detached(|| decide("claim", Margin::of(margin), band));
    if whole.is_err() {
        let zero = Interval::from_f64(0.0);
        let past = match fails {
            NonzeroSign::Negative => margin.min(zero),
            NonzeroSign::Positive => margin.max(zero),
        };
        let (part, part_run) = k_stats::detached(|| decide("claim", Margin::of(past), band));
        if let Ok(Sign::Zero) = part {
            drop(whole_run);
            k_stats::splice(part_run);
            return Ok(Sign::Zero);
        }
        drop(part_run);
    }
    k_stats::splice(whole_run);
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
/// ends, and each leaves one record. For an upper bound the door reads
/// the margin mirrored, so its record's sign is the mirror.
#[test]
fn the_door_answers_as_the_reading_it_replaced() {
    let band = band();
    let ends = ends(band);
    let mirror = |s: &Sign| match s {
        Sign::Positive => Sign::Negative,
        Sign::Negative => Sign::Positive,
        Sign::Zero => Sign::Zero,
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
                logged(|| decide_bound("claim", Margin::of(margin), band));
            assert_eq!(
                old.as_ref().ok().map(|s| *s == Sign::Negative),
                new.as_ref().ok().map(|k| *k == Kept::Fails),
                "a lower bound at [{lo:e}, {hi:e}]"
            );
            assert_eq!(
                (&old_signs, old_esc),
                (&new_signs, new_esc),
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
                logged(|| decide_bound("claim", Margin::of(-margin), band));
            assert_eq!(
                old.as_ref().ok().map(|s| *s != Sign::Positive),
                new.as_ref().ok().map(|k| *k == Kept::Holds),
                "an upper bound at [{lo:e}, {hi:e}]"
            );
            let mirrored: Vec<Sign> = new_signs.iter().map(mirror).collect();
            assert_eq!(
                (&old_signs, old_esc),
                (&mirrored, new_esc),
                "[{lo:e}, {hi:e}]"
            );
            if let (Err(old), Err(new)) = (&old, &new) {
                assert_eq!(
                    (old.terminal_sliver, old.margin.is_invalid()),
                    (new.terminal_sliver, new.margin.is_invalid()),
                    "an upper bound's refusal at [{lo:e}, {hi:e}]"
                );
            }
            // A gap past an upper bound: the old bar's `past`.
            let past = matches!(
                decide("claim", Margin::of(margin), band),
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
