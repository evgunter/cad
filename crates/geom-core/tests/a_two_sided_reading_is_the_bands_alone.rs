//! **A reading against a band is what the band alone says**, at every
//! scalar, whatever a claim on a bound reads beside it
//! (`predicate::Against`, DESIGN `[verdicts.bound]`): the two-sided rule
//! written out over the ends of the margin, and held at `f64`, at
//! `Interval`, at a dual over each, at the symbolic scalar and, under
//! `--features probe`, at the recording scalar. And a claim held between
//! the band's zero and its escalation is one hit of the margin watch, at
//! its own margin.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI at a merge: one row,
//! `a_two_sided_sample_is_the_bands_alone`. Run it with
//! `--features probe`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::interval::Interval;
use geom_core::k_stats::{Kept, decide, decide_bound, margin_watch};
use geom_core::predicate::{Band, Decide, Margin, Sign};
use geom_core::sym::with_session;
use geom_core::{Dual, ParamSymbol, Sym, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        Sign,
        Claim,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance has a linear band")
}

/// Each band edge and its two neighbours on both sides of zero, zero,
/// values between and beyond, and the infinities.
fn ends(band: Band) -> Vec<f64> {
    let (z, k) = (band.zero(), band.escalate());
    let mut out = vec![f64::NEG_INFINITY, -1.0, 0.0, -0.0, 1.0, f64::INFINITY];
    for edge in [z, k, 0.5 * z, 0.5 * (z + k), 4.0 * k] {
        for at in [edge.next_down(), edge, edge.next_up()] {
            out.extend([at, -at]);
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// The band's rule over a margin's two ends: `Some` where it is decided,
/// and whether what is not is a sliver no split cures.
fn two_sided((lo, hi): (f64, f64), band: Band) -> (Option<Sign>, bool) {
    let (z, k) = (band.zero(), band.escalate());
    if -z <= lo && hi <= z {
        (Some(Sign::Zero), false)
    } else if lo >= k {
        (Some(Sign::Positive), false)
    } else if hi <= -k {
        (Some(Sign::Negative), false)
    } else {
        (None, (z < lo && hi < k) || (-k < lo && hi < -z))
    }
}

#[test]
fn a_two_sided_reading_is_the_bands_alone_at_every_scalar() {
    let band = band();
    let ends = ends(band);
    let mut open = 0;
    for &lo in &ends {
        for &hi in &ends {
            if lo > hi || (lo.is_infinite() && lo == hi) {
                continue;
            }
            let what = format!("[{lo:e}, {hi:e}]");
            let (says, sliver) = two_sided((lo, hi), band);
            let within = Interval::from_bounds(lo, hi);
            let read = within.sign_within(band);
            assert_eq!(read.as_ref().ok().map(|d| d.sign), says, "{what}");
            if let Err(e) = &read {
                open += 1;
                assert_eq!(e.terminal_sliver, sliver, "{what}");
                assert_eq!(e.band, band, "{what}");
            }
            let door = decide(Asked::Sign, Margin::of(within), band);
            assert_eq!(door.ok(), says, "the door at {what}");
            let dual = Dual::variable(within).sign_within(band);
            assert_eq!(dual.ok().map(|d| d.sign), says, "a dual over {what}");
            if lo == hi {
                let at = lo.sign_within(band);
                assert_eq!(at.as_ref().ok().map(|d| d.sign), says, "{lo:e} at f64");
                if let Err(e) = &at {
                    assert!(!e.terminal_sliver, "a point says nothing of a box: {lo:e}");
                }
                let dual = Dual::variable(lo).sign_within(band);
                assert_eq!(dual.ok().map(|d| d.sign), says, "a dual at {lo:e}");
            }
            // A claim read just before leaves the next two-sided reading
            // alone.
            let _ = decide_bound(Asked::Claim, Margin::of(within), band);
            let again = within.sign_within(band);
            assert_eq!(again.ok().map(|d| d.sign), says, "after a claim: {what}");
        }
    }
    assert!(open > 100, "the lattice reaches the open cases: {open}");
}

fn over(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// **At the symbolic scalar** a box between the band's zero and its
/// escalation on the allowed side holds a claim and is no sign: the same
/// margin, asked for its sign in the session that held the claim, is
/// undecided.
#[test]
fn a_sign_asked_after_a_claim_is_the_bands_alone_at_the_symbolic_scalar() {
    let band = band();
    let (z, k) = (band.zero(), band.escalate());
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for (lo, hi) in [
        (z.next_up(), k.next_down()),
        (-0.5 * z, 4.0 * k),
        (0.5 * (z + k), 4.0 * k),
        (-z, z),
        (k, 4.0 * k),
        (-4.0 * k, -k),
    ] {
        let ((claim, sign, alone), _) = with_session(budget, || {
            let w = over("w", lo, hi);
            (
                decide_bound(Asked::Claim, Margin::of(w), band).ok(),
                decide(Asked::Sign, Margin::of(w), band).ok(),
                w.sign_within(band).ok().map(|d| d.sign),
            )
        });
        let says = two_sided((lo, hi), band).0;
        assert_eq!(sign, says, "[{lo:e}, {hi:e}]");
        assert_eq!(alone, says, "[{lo:e}, {hi:e}]");
        assert_eq!(
            claim,
            if lo >= -z {
                Some(Kept::Holds)
            } else {
                Some(Kept::Fails)
            },
            "[{lo:e}, {hi:e}]"
        );
    }
}

/// **The margin watch reads a held claim as one hit at its own margin**,
/// between the band's zero and its escalation as anywhere.
#[test]
fn a_held_claim_is_one_hit_of_the_margin_watch() {
    let band = band();
    let (z, k) = (band.zero(), band.escalate());
    for within in [z.next_up(), 0.5 * (z + k), k.next_down(), 0.0, -0.5 * z] {
        let watch = margin_watch::watch(&[within]);
        let kept = decide_bound(Asked::Claim, Margin::of(within), band);
        let hits = watch.finish();
        assert_eq!(kept.ok(), Some(Kept::Holds), "{within:e}");
        assert_eq!(hits.len(), 1, "{within:e}: {hits:?}");
    }
    // Over a box, each watched end it has is the one classification's.
    let watch = margin_watch::watch(&[-0.5 * z, 4.0 * k]);
    let boxed = Interval::from_bounds(-0.5 * z, 4.0 * k);
    assert_eq!(
        decide_bound(Asked::Claim, Margin::of(boxed), band).ok(),
        Some(Kept::Holds)
    );
    let hits = watch.finish();
    assert!(
        (1..=2).contains(&hits.len()),
        "one classification's ends: {hits:?}"
    );
}

/// **The recording scalar's sample of a two-sided reading is the band's
/// alone**: undecided between the band's zero and its escalation on
/// either side, where a claim's sample on the allowed side is a zero.
#[cfg(feature = "probe")]
#[test]
fn a_two_sided_sample_is_the_bands_alone() {
    use geom_core::k_stats::{Probe, SampleOutcome, start_recording, take_samples};
    let band = band();
    for &m in &ends(band) {
        if m.is_infinite() {
            continue;
        }
        let says = two_sided((m, m), band).0;
        start_recording();
        let sign = decide(Asked::Sign, Margin::of(Probe(m)), band);
        let _ = decide_bound(Asked::Claim, Margin::of(Probe(m)), band);
        let samples: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.margin, s.band_zero, s.band_escalate, s.outcome))
            .collect();
        assert_eq!(sign.ok(), says, "{m:e}");
        let (z, k) = (band.zero(), band.escalate());
        let two = says.map_or(SampleOutcome::Indeterminate, SampleOutcome::Definite);
        let claim = if m >= -z && m < k {
            SampleOutcome::Definite(Sign::Zero)
        } else {
            two
        };
        assert_eq!(samples, [(m, z, k, two), (m, z, k, claim)], "{m:e}");
    }
}

/// **At the symbolic scalar over a point** there is no box for the read
/// door to read, so the claim is the value's own reading: it holds from
/// the band's zero past the bound upward, and the same value asked for
/// its sign is undecided between the band's zero and its escalation.
#[test]
fn a_claim_at_a_point_of_the_symbolic_scalar_is_the_values_own() {
    let band = band();
    let (z, k) = (band.zero(), band.escalate());
    let budget = crate::m10_10_r2_probes::shipped_budget();
    for within in [
        -4.0 * k,
        -0.5 * (z + k),
        -z,
        0.0,
        z.next_up(),
        0.5 * (z + k),
        k.next_down(),
        4.0 * k,
    ] {
        let ((claim, sign), _) = with_session(budget, || {
            let w = Sym::param(ParamSymbol::new(test_utils::symbol_id("w")), within);
            (
                decide_bound(Asked::Claim, Margin::of(w), band).ok(),
                decide(Asked::Sign, Margin::of(w), band).ok(),
            )
        });
        assert_eq!(sign, two_sided((within, within), band).0, "{within:e}");
        assert_eq!(
            claim,
            geom_core::test_support::claim_on_a_bound((within, within), band),
            "{within:e}"
        );
    }
}
