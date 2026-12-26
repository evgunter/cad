//! Rows on the two-ended doors: one decision leaves one sample at the
//! recording scalar, and an undecided bound at a point scalar names no box
//! to split.
#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::k_stats::{self, Probe, SampleOutcome};
use geom_core::solved::Reach;
use geom_core::test_support::StandIn;
use geom_core::{Band, DistanceFloor, Held, Margin, MarginTerms, Real, Sign};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// What `m` answers, and the samples it leaves.
fn samples<A: MarginTerms>(m: Margin<Probe, A>) -> (Option<Sign>, Vec<SampleOutcome>) {
    let (got, run) = k_stats::detached(|| k_stats::decide(StandIn::Reading, m, band()).ok());
    (got, run.samples().iter().map(|s| s.outcome).collect())
}

/// **One decision is one sample at the recording scalar**, whichever door
/// it is asked through.
#[test]
fn a_two_ended_decision_leaves_one_sample() {
    let at = Probe::from_f64;
    let mut wrong = Vec::new();
    let mut row = |what: &str, (got, left): (Option<Sign>, Vec<SampleOutcome>)| {
        println!("{what}: {got:?} {left:?}");
        if left.len() != 1 {
            wrong.push(format!("{what}: {got:?} left {left:?}"));
        }
    };
    row("at_most zero", samples(Margin::<Probe>::at_most(1e-10)));
    row("at_most past", samples(Margin::<Probe>::at_most(1.0)));
    row("at_most in band", samples(Margin::<Probe>::at_most(5e-9)));
    row("at_least past", samples(Margin::<Probe>::at_least(1.0)));
    row("at_least zero", samples(Margin::<Probe>::at_least(0.0)));
    row(
        "between straddling",
        samples(Margin::<Probe>::between(-1.0, 1.0)),
    );
    row(
        "less_between +",
        samples(Margin::of(at(1.0)).less_between(0.25, 0.5)),
    );
    row(
        "less_between -",
        samples(Margin::of(at(0.0)).less_between(0.25, 0.5)),
    );
    row(
        "less_between 0",
        samples(Margin::of(at(0.25)).less_between(0.25, 0.25)),
    );
    row(
        "less_between ?",
        samples(Margin::of(at(0.375)).less_between(0.25, 0.5)),
    );
    row(
        "upper_bound past",
        samples(Margin::held(Held::read(at(1.0))).upper_bound()),
    );
    for (what, point) in [("measured past", 0.5), ("measured zero", 0.0)] {
        let bound = Margin::held(Held::read(at(1.0))).upper_bound();
        let (got, run) = k_stats::detached(|| {
            k_stats::decide_measured(StandIn::Reading, bound, || at(point), band()).ok()
        });
        let left = run.samples().iter().map(|s| s.outcome).collect();
        row(what, (got.map(|d| d.sign), left));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A question of one sign that a length in the band answers leaves that
/// answer's sample**: the length on the other side is `Within`, with no reach
/// and under one, and not a landing in the band that nothing decided. On the
/// side asked for it is one. Red where the end's own reading is the sample.
#[test]
fn a_length_in_the_band_that_answers_leaves_no_undecided_sample() {
    for reach in [None, Some(Reach::metres(1e-10))] {
        for side in [1.0, -1.0] {
            let read = |x: f64| {
                let (row, m) = (StandIn::Reading, Margin::of(Probe::from_f64(x)));
                let (got, run) = k_stats::detached(|| {
                    if side > 0.0 {
                        k_stats::decide_whether_positive(row, m, reach, band())
                    } else {
                        k_stats::decide_whether_negative(row, m, reach, band())
                    }
                    .ok()
                });
                let left: Vec<_> = run.samples().iter().map(|s| s.outcome).collect();
                (got, left)
            };
            let what = format!("{side} under {reach:?}");
            assert_eq!(
                read(-side * 5e-9),
                (Some(false), vec![SampleOutcome::Within]),
                "{what}"
            );
            assert_eq!(
                read(side * 5e-9),
                (None, vec![SampleOutcome::Indeterminate]),
                "{what}"
            );
        }
    }
}

/// **A lower bound that shows nothing apart leaves a sample that says so**,
/// wherever it lies short of the band's far edge.
#[test]
fn a_floor_that_shows_nothing_leaves_its_own_sample() {
    for (x, want) in [
        (1.0, SampleOutcome::Definite(Sign::Positive)),
        (5e-9, SampleOutcome::NotShown),
        (0.0, SampleOutcome::NotShown),
        (-1.0, SampleOutcome::NotShown),
        (f64::NEG_INFINITY, SampleOutcome::NotShown),
    ] {
        let floor = DistanceFloor::of(Probe::from_f64(x));
        let (_, run) =
            k_stats::detached(|| k_stats::decide_apart(StandIn::Reading, floor, band()).is_ok());
        let left: Vec<_> = run.samples().iter().map(|s| s.outcome).collect();
        assert_eq!(left, [want], "{x}");
    }
}

/// **A sample never says a sign that the decision beside it did not
/// answer.** Red where the one end asked at the scalar is recorded as
/// decided.
#[test]
fn no_sample_says_a_sign_that_was_not_answered() {
    let mut wrong = Vec::new();
    for (what, (got, left)) in [
        ("at_most past", samples(Margin::<Probe>::at_most(1.0))),
        ("at_least zero", samples(Margin::<Probe>::at_least(0.0))),
        ("between", samples(Margin::<Probe>::between(-1.0, 1.0))),
        (
            "less_between",
            samples(Margin::of(Probe::from_f64(0.375)).less_between(0.25, 0.5)),
        ),
        (
            "upper_bound",
            samples(Margin::held(Held::read(Probe::from_f64(1.0))).upper_bound()),
        ),
    ] {
        assert_eq!(got, None, "{what}");
        if left.iter().any(|s| matches!(s, SampleOutcome::Definite(_))) {
            wrong.push(format!("{what}: undecided, and left {left:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **An undecided bound at `f64` names no parameter box to split**: there
/// is none at a point scalar.
#[test]
fn an_undecided_bound_at_f64_names_no_box() {
    let end = |m: Result<Sign, _>| match m {
        Err(e) => {
            let e: geom_core::decision::Escalation<_> = e;
            let e = e.erased();
            format!("{e} || {}", e.ending("move it"))
        }
        Ok(s) => panic!("{s:?}"),
    };
    let plain = end(k_stats::decide(StandIn::Reading, Margin::of(5e-9), band()));
    let least = end(k_stats::decide(
        StandIn::Reading,
        Margin::<f64>::at_least(5e-9),
        band(),
    ));
    let most = end(k_stats::decide(
        StandIn::Reading,
        Margin::<f64>::at_most(1.0),
        band(),
    ));
    println!("plain: {plain}\nat_least: {least}\nat_most: {most}");
    for (what, text) in [("at_least", least), ("at_most", most)] {
        assert!(
            !text.contains("subdivide the parameter box"),
            "{what}: {text}"
        );
    }
}
