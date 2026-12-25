//! The door's own rows: what it admits and refuses at the scalars that
//! certify, on a residual written out by hand.

#![allow(clippy::expect_used)]

use super::{
    Checked, Unadmitted, Unreached, decide_admit, decide_lengthened, decide_reaching,
    decide_reaching_signed,
};
use crate::real::Real as _;
use crate::test_support::RawEnds as _;
use crate::test_support::{Stated, enclosure};
use crate::{Band, Decide, ErrorTextReading, Interval, Margin, Sign, Tol};

crate::decisions! {
    /// What this file's rows decide.
    enum SolvedAsked {
        SolvedRow,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

/// An enclosure about `0.25` of length `along`.
fn held(along: f64) -> Stated {
    enclosure((0.2, 0.3), along)
}

/// The residual of `t` against the root `root`, widened by `spread`
/// on each side: the gap a family of carriers reads at one parameter
/// (`f64` holds no hull, so its rows pass no spread).
fn residual_about<T: crate::SpanLocate>(root: f64, spread: f64) -> impl FnOnce(T) -> Checked<T, T> {
    move |t: T| {
        let off = t - T::from_f64(root);
        let widened = if spread == 0.0 {
            off
        } else {
            off + T::from_f64(-spread).enclosure_hull(T::from_f64(spread))
        };
        Checked {
            residual: Margin::of(widened),
            witness: off,
        }
    }
}

#[test]
fn a_candidate_on_its_root_is_admitted_with_what_its_residual_read() {
    let (admitted, witness) = decide_admit::<f64, f64>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(3e-7),
        band(),
        residual_about(0.25, 0.0),
    )
    .expect("a candidate on its root");
    let (value, bound) = admitted.into_parts();
    assert_eq!(
        (value, witness),
        (0.25, 0.0),
        "the candidate is the admitted value and the residual's witness rides with it"
    );
    assert_eq!(
        (bound.across(), bound.along()),
        (band().zero(), 3e-7),
        "the bound is the band's zero across and the enclosure's length along"
    );
}

/// An enclosure that bounds nothing admits nothing, whatever the
/// residual reads: a value with no bound has no reader that decides for
/// every candidate.
#[test]
fn an_enclosure_that_bounds_nothing_admits_nothing() {
    let unbounded = [
        enclosure((0.2, 0.3), f64::NAN),
        enclosure((0.2, 0.3), f64::INFINITY),
        enclosure((0.2, 0.3), -1.0),
        enclosure((f64::NAN, 0.3), 0.1),
        enclosure((0.3, 0.2), 0.1),
    ];
    for held in unbounded {
        let refused = decide_admit::<f64, f64>(
            SolvedAsked::SolvedRow,
            0.25,
            &held,
            band(),
            residual_about(0.25, 0.0),
        );
        assert!(
            matches!(
                refused,
                Err(Unadmitted::Unbounded { row, .. }) if row == SolvedAsked::SolvedRow.erased()
            ),
            "{held:?}: {refused:?}"
        );
    }
}

/// **No candidate outside the enclosure is admitted, however its
/// residual reads**, and one at either end of it is. The residual here
/// reads zero everywhere, so only the enclosure refuses.
///
/// Mutants: the door widening the enclosure by the band's zero, or
/// skipping its containment test, admit the parameters beside it.
#[test]
fn a_candidate_outside_the_enclosure_is_refused_and_its_ends_are_admitted() {
    let (lo, hi) = (0.25, 0.25 + 1e-12);
    let held = enclosure((lo, hi), 1e-12);
    let anywhere = |t: f64| Checked {
        residual: Margin::of(0.0 * t),
        witness: (),
    };
    for t in [lo, hi] {
        let got = decide_admit::<f64, ()>(SolvedAsked::SolvedRow, t, &held, band(), anywhere);
        assert!(got.is_ok(), "{t}, an end of the enclosure: {got:?}");
    }
    let zero = band().zero();
    for t in [lo.next_down(), hi.next_up(), lo - zero, hi + zero] {
        let got = decide_admit::<f64, ()>(SolvedAsked::SolvedRow, t, &held, band(), anywhere);
        assert_eq!(
            got,
            Err(Unadmitted::Outside {
                row: SolvedAsked::SolvedRow.erased(),
                candidate: t,
                over: (lo, hi),
            }),
            "{t}, outside [{lo}, {hi}], is no candidate"
        );
    }
}

/// A distance decided with a reach is the answer at every point within
/// the reach of the one it was read at: past the band only where the
/// nearest such point is, zero only where the farthest is, and the
/// band's escalation between, a straddle where each end decided.
#[test]
fn a_distance_is_decided_for_every_candidate_within_the_reach() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let read = |length: f64, reach: f64| {
        decide_reaching(SolvedAsked::SolvedRow, Margin::of(length), reach, band())
    };
    assert_eq!(read(3.0 * escalate, escalate).ok(), Some(Sign::Positive));
    assert_eq!(read(0.25 * zero, 0.5 * zero).ok(), Some(Sign::Zero));
    let straddle = read(0.25 * zero, 2.0 * escalate);
    assert!(
        matches!(straddle, Err(d) if d.predicate == Some(SolvedAsked::SolvedRow.erased())),
        "on at the point, past the band at the reach: {straddle:?}"
    );
    let near = read(1.5 * escalate, escalate);
    assert!(
        matches!(near, Err(d) if d.predicate == Some(SolvedAsked::SolvedRow.erased())),
        "past the band at the point, in its gap at the nearest candidate: {near:?}"
    );
}

/// **A distance lengthened by a reach is past the band only where the
/// nearest candidate is**, with one record for the one question: a reading
/// whose far end alone is past is undecided, and with no reach it is read
/// at its point. Red where the far end's sign is the answer.
#[test]
fn a_lengthened_distance_is_past_only_at_the_nearest_candidate() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let read = |length: f64, reach: Option<f64>| {
        let (got, run) = crate::k_stats::detached(|| {
            decide_lengthened(SolvedAsked::SolvedRow, Margin::of(length), reach, band())
                .map(|d| d.sign)
                .map_err(|e| e.erased())
        });
        let r = run.recorded();
        assert_eq!(r.verdicts.len() + r.escalations.len(), 1, "one record");
        got
    };
    assert_eq!(read(0.25 * zero, Some(0.5 * zero)), Ok(Sign::Zero));
    assert_eq!(read(3.0 * escalate, Some(escalate)), Ok(Sign::Positive));
    assert!(read(0.25 * zero, Some(2.0 * escalate)).is_err());
    assert!(read(1.5 * escalate, Some(escalate)).is_err());
    assert_eq!(read(1.5 * escalate, None), Ok(Sign::Positive));
}

/// **An undecided distance is said from zero up**, however far its reach
/// passes it: no candidate stands at a negative distance. Red where the
/// nearer end is the length less the reach unfloored.
#[test]
fn an_undecided_distance_is_never_said_to_be_negative() {
    fn rows<T: Decide>(at: impl Fn(f64) -> T) {
        let escalate = band().escalate();
        for (length, reach, nearest) in [
            (0.25 * escalate, 3.0 * escalate, 0.0),
            (0.0, 3.0 * escalate, 0.0),
            (1.5 * escalate, escalate, 0.5 * escalate),
        ] {
            let refused = decide_lengthened(
                SolvedAsked::SolvedRow,
                Margin::of(at(length)),
                Some(reach),
                band(),
            )
            .map(|d| d.sign)
            .map_err(|e| e.erased())
            .expect_err("the candidates do not agree");
            println!("{refused}");
            let ErrorTextReading::Enclosure { lo, hi } =
                refused.margin.diagnostic_f64_for_error_text()
            else {
                panic!("two ends: {refused:?}");
            };
            assert!(
                (lo - nearest).abs() <= 1e-6 * escalate && lo >= 0.0,
                "{length:e} within {reach:e}: said from {lo:e}"
            );
            assert!((hi - (length + reach)).abs() <= 1e-6 * escalate, "{hi:e}");
        }
    }
    rows::<f64>(|x| x);
    rows::<Interval>(Interval::from_f64);
}

/// **A signed length is decided where both bounds agree**: a sign at
/// both, `Zero` at both, and a straddle for a `Zero` against a sign or
/// for opposite signs, at `f64` and at `Interval`; with no reach it is
/// read once, as a plain decision.
#[test]
fn a_signed_length_is_decided_where_both_bounds_agree() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let at = |value: f64, reach: Option<f64>| {
        let f = decide_reaching_signed(SolvedAsked::SolvedRow, value, reach, band());
        let i = decide_reaching_signed(
            SolvedAsked::SolvedRow,
            Interval::from_bounds(value, value),
            reach.map(|r| Interval::from_bounds(r, r)),
            band(),
        );
        (f, i)
    };
    let both = |label: &str, value: f64, reach: Option<f64>, want: Result<Sign, bool>| {
        let (f, i) = at(value, reach);
        for (lane, got) in [("f64", f), ("Interval", i)] {
            let read = match got {
                Ok(sign) => Ok(sign),
                Err(Unreached::Straddle(d)) => {
                    assert_eq!(
                        d.predicate,
                        Some(SolvedAsked::SolvedRow.erased()),
                        "{label}, {lane}"
                    );
                    Err(true)
                }
                Err(Unreached::InBand(_)) => Err(false),
            };
            assert_eq!(read, want, "{label}, {lane}: {got:?}");
        }
    };
    both(
        "clear ahead",
        3.0 * escalate,
        Some(escalate),
        Ok(Sign::Positive),
    );
    both(
        "clear behind",
        -3.0 * escalate,
        Some(escalate),
        Ok(Sign::Negative),
    );
    both(
        "zero at both",
        0.25 * zero,
        Some(0.5 * zero),
        Ok(Sign::Zero),
    );
    both(
        "zero against a sign",
        2.0 * escalate + 0.5 * zero,
        Some(2.0 * escalate),
        Err(true),
    );
    both(
        "opposite signs",
        0.5 * escalate,
        Some(5.0 * escalate),
        Err(true),
    );
    both(
        "a bound in band",
        1.5 * escalate,
        Some(escalate),
        Err(false),
    );
    both(
        "no reach, read once",
        -3.0 * escalate,
        None,
        Ok(Sign::Negative),
    );
}

/// **A bound in band beside a sign across zero is the straddle**, at
/// two bands: a value `2e-5 − 5e-9` with a reach of `2e-5` reads its
/// lower bound `−5e-9`, in the gap of `(1e-9, 1e-8)` and decided at
/// `(1e-12, 1e-11)`, and its upper `4e-5`; no tighter tolerance decides
/// the two alike, so both bands answer the straddle, its margin the
/// hull. A bound in band beside one on its own side of zero stays in
/// band. Mutant: the class chosen from the first bound in band alone.
#[test]
fn a_bound_in_band_across_zero_from_the_other_is_the_straddle() {
    let wide = Band::new(1e-9, 1e-8).expect("a band");
    for band in [wide, Band::new(1e-12, 1e-11).expect("a band")] {
        let got = decide_reaching_signed(SolvedAsked::SolvedRow, 2e-5 - 5e-9, Some(2e-5), band);
        assert!(
            matches!(got, Err(Unreached::Straddle(d)) if d.predicate == Some(SolvedAsked::SolvedRow.erased())),
            "band {band:?}: {got:?}"
        );
    }
    let near = decide_reaching_signed(SolvedAsked::SolvedRow, 1e-8, Some(4e-9), wide);
    assert!(matches!(near, Err(Unreached::InBand(_))), "{near:?}");
}

#[test]
fn a_candidate_off_its_root_is_refused_off_by_its_row() {
    let refused = decide_admit::<f64, f64>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.5, 0.0),
    );
    assert_eq!(
        refused,
        Err(Unadmitted::Off {
            row: SolvedAsked::SolvedRow.erased(),
            candidate: 0.25,
        }),
        "a residual definitely past the band refuses, naming the check and the candidate"
    );
}

#[test]
fn at_interval_one_point_is_admitted_only_where_every_member_reads_on() {
    let zero = band().zero();
    let narrow = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 0.25 * zero),
    );
    assert!(
        matches!(narrow.map(|(a, _)| a.into_parts().0), Ok(t) if t.lo() == 0.25 && t.hi() == 0.25),
        "a family whose members all read on at the candidate admits the candidate as one point: {narrow:?}"
    );
    let wide = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 1.0),
    );
    assert!(
        matches!(wide, Err(Unadmitted::Undecided(_))),
        "a family whose residual at the candidate reaches past the band refuses at the door: {wide:?}"
    );
}

/// The band is the one the door decides against, not a looser one: a
/// family spread three times the band's zero about the candidate reads
/// in the escalation and refuses, where a band ten times wider would
/// admit it.
#[test]
fn at_interval_a_family_spread_past_the_bands_zero_refuses_by_its_row() {
    let zero = band().zero();
    assert!(
        3.0 * zero < band().escalate(),
        "the spread sits inside the escalation"
    );
    let spread = decide_admit::<Interval, Interval>(
        SolvedAsked::SolvedRow,
        0.25,
        &held(0.0),
        band(),
        residual_about(0.25, 3.0 * zero),
    );
    assert!(
        matches!(spread, Err(Unadmitted::Undecided(d)) if d.predicate == Some(SolvedAsked::SolvedRow.erased())),
        "a family spread 3·zero about the candidate refuses at the door, named: {spread:?}"
    );
}
