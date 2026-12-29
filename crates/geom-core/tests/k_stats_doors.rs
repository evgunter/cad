//! The public classification doors write ONE recording stream.
//!
//! `decide`, `decide_reported` and `decide_flagged`
//! share a private `classify` (`decide_reported` hands back the verdict
//! whole, its reporting margin beside the sign), and the gate doors (`decide_positive`, `decide_negative`, `decide_nonzero`,
//! `gate_measured`) share the one write to the escalation channel with
//! it, so the predicate-name channel and both verdict channels are
//! written in one place. These suites pin the observable consequence:
//! the same verdicts, in the same order, with each door's own name,
//! whichever door a decision came through.
//!
//! **Order is the property, not presence.** `editor_core::resolve::vdiff`
//! compares two runs' verdict logs POSITIONALLY, so a stream with the
//! right multiset in the wrong order is a wrong diff rather than a slow
//! one. Both fixtures therefore assert an exact vector.
//!
//! These use the public API only — deliberately, so the same suite can
//! be run against a tree where the doors carry three separate bodies and
//! against one where they delegate, and the two compared.
//!
//! **CI EXECUTES BOTH HALVES.** The ungated tests run on every merge;
//! `every_door_names_its_own_sample_for_the_recording_scalar` carries
//! the `probe` gate, and this file is rostered in
//! `scripts/gates/probe-suite-census.sh` (`RUN_FLOOR`) and run under the
//! DEFAULT selection by `scripts/k_probe_sweep.sh`, whose tally is floored
//! by `--check-executed`. The name-channel claim is therefore a gate. By
//! hand:
//! `cargo test -p geom-core --features probe --test all -- k_stats_doors::`.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::NonzeroSign;
use geom_core::SizedPass;
use geom_core::Tol;
use geom_core::k_stats::{
    Bracket, Escalation, Magnitude, OneSided, Recorded, Role, Verdict, Wanting, checking, decide,
    decide_flagged, decide_magnitude, decide_negative, decide_nonzero, decide_positive,
    decide_reported, gate_measured, one_sided, prove_one_sided, proved, step,
};
use geom_core::{
    Band, Decided, ErrorTextReading, Indeterminate, Interval, Margin, MarginDiag, Sign,
};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        OneSided,
        Swing,
        SwingFloor,
        ReportedBound,
        DoorA,
        DoorB,
        DoorC,
        DoorD,
        DoorE,
        DoorF,
        DoorG,
        DoorH,
        DoorR,
        DoorS,
        GateA,
        GateB,
        GateC,
        GateCertain,
        GateD,
        GateE,
        GateEdge,
        GateEnclosed,
        GateF,
        GateInBand,
        GateNegZero,
        GateNegZeroEnclosure,
        GateNegative,
        GatePosZero,
        GateWord,
        GateZero,
        GateZeroEnclosure,
        MagA,
        MagB,
        MagC,
        MagNegative,
        Measured,
        NameA,
        NameB,
        NameC,
        NameD,
        Row,
        RowFloor,
        Unbracketed,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// **A one-sided test leaves nothing, shown or not, until its reader says
/// the outcome rests on it**: then its verdict, or its escalation, goes
/// where the reader is, in the role it was read in.
#[test]
fn a_test_read_aside_is_on_the_record_only_where_the_search_rests_on_it() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let read = |m: f64| one_sided(Asked::OneSided, Margin::of(m), b, "a row's own");
    let bracket = Bracket::open();
    assert_eq!(read(1.0).prunes(SizedPass::AnySign), Some(Sign::Positive));
    assert_eq!(read(-1.0).prunes(SizedPass::AnySign), Some(Sign::Negative));
    assert_eq!(read(0.0).prunes(SizedPass::AnySign), Some(Sign::Zero));
    assert_eq!(read(mid).prunes(SizedPass::AnySign), None);
    assert_eq!(
        [1.0, -1.0, 0.0, mid].map(|m| read(m).prunes(SizedPass::Positive).is_some()),
        [true, false, false, false]
    );
    assert!(read(mid).undecided().is_some());
    // The band's gap is past the least band: proved, and still not logged.
    let exact = |m: f64| {
        prove_one_sided(Asked::OneSided, Margin::of(m), "a row's own").prunes(SizedPass::AnySign)
    };
    assert_eq!(exact(mid), Some(Sign::Positive));
    assert_eq!(exact(-mid), Some(Sign::Negative));
    assert_eq!(bracket.finish(), Recorded::default());

    let bracket = Bracket::open();
    let held = checking(|| read(-1.0));
    assert_eq!(held.rests().map(|d| d.sign), Ok(Sign::Negative));
    let source = read(mid).rests().unwrap_err();
    let recorded = bracket.finish();
    assert_eq!(
        recorded.verdicts,
        [Verdict {
            predicate: Asked::OneSided.erased(),
            sign: Sign::Negative,
            role: Role::Check,
        }]
    );
    assert_eq!(recorded.escalations, [Escalation { source }]);
    assert_eq!(source.predicate, Asked::OneSided.erased());
}

/// The sign that `answers` gives of `margin`, and how many escalations it
/// leaves; it leaves no verdict.
fn answered<T: geom_core::Decide>(margin: T, band: Band, by: SizedPass) -> (Option<Sign>, usize) {
    let bracket = Bracket::open();
    let got = one_sided(Asked::OneSided, Margin::of(margin), band, "a row's own").answers(by);
    let left = bracket.finish();
    assert!(left.verdicts.is_empty() && left.marks.is_empty());
    (got, left.escalations.len())
}

/// **A test that answers leaves its reading exactly where some member would
/// show it and the box does not**, read at the band's edges as a decision
/// reads them: an end at the escalation is past it, one at the zero is in it,
/// and one a float short of either is not. Red where the whole of every
/// undecided reading is left, or none is, or an edge is read a float off.
#[test]
fn a_test_that_answers_leaves_what_parts_the_boxs_members() {
    use SizedPass::{Negative, NonNegative, NonPositive, NonZero, Positive, Zero};
    let b = band();
    let (zero, past) = (b.zero(), b.escalate());
    let mid = f64::midpoint(zero, past);
    let over = |lo: f64, hi: f64, by| answered(Interval::from_bounds(lo, hi), b, by);
    // Each end at an edge, a float short of it, and at a member there.
    for (hi, parted) in [(past, 1), (past.next_down(), 0)] {
        assert_eq!(over(mid, hi, Positive), (None, parted), "up to {hi:e}");
        assert_eq!(over(-hi, -mid, Negative), (None, parted), "down to {hi:e}");
        for by in [Positive, NonZero, NonNegative] {
            let member = answered(hi, b, by).0;
            assert_eq!(member.is_some(), parted == 1, "{by:?} at {hi:e}");
        }
    }
    for (lo, parted) in [(zero, 1), (zero.next_up(), 0)] {
        for by in [Zero, NonPositive] {
            assert_eq!(over(lo, mid, by), (None, parted), "{by:?} from {lo:e}");
            assert_eq!(answered(lo, b, by).0.is_some(), parted == 1);
        }
        assert_eq!(over(-mid, -lo, NonNegative), (None, parted));
    }
    // Undecided, and no member shows it: from the zero up into the band.
    assert_eq!(over(0.0, mid, Positive), (None, 0));
    assert_eq!(over(0.0, mid, Negative), (None, 0));
    assert_eq!(over(0.0, mid, Zero), (None, 1));
    // Wholly in the band, no sign shows it, whichever is asked.
    for by in [Positive, Negative, Zero, NonZero, NonNegative, NonPositive] {
        assert_eq!(over(mid, mid, by), (None, 0), "{by:?}");
        assert_eq!(over(-1.0, 1.0, by), (None, 1), "{by:?}");
    }
    // Decided, it leaves nothing, shown or shown otherwise.
    assert_eq!(over(1.0, 2.0, NonZero), (Some(Sign::Positive), 0));
    assert_eq!(over(-2.0, -1.0, NonZero), (Some(Sign::Negative), 0));
    assert_eq!(over(1.0, 2.0, NonPositive), (None, 0));
    // A margin that cannot be read may be any.
    let poisoned = Interval::from_bounds(-1.0, 1.0) / Interval::from_bounds(0.0, 0.0);
    assert_eq!(answered(poisoned, b, Positive), (None, 1));
}

/// **A search that asks such a test of many pieces leaves one reading for
/// them**, the first that parts the box's members, and none where none does.
/// Red where each piece leaves its own, or where an undecided reading that no
/// member shows is kept.
#[test]
fn a_test_that_answers_among_many_leaves_one() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let search = |pieces: &[(f64, f64)]| {
        let bracket = Bracket::open();
        let mut parted = Wanting::default();
        for &(lo, hi) in pieces {
            let m = Margin::of(Interval::from_bounds(lo, hi));
            let read = one_sided(Asked::OneSided, m, b, "a row's own");
            let got = read.answers_among(SizedPass::Positive, &mut parted);
            assert_eq!(got.is_some(), lo >= b.escalate());
        }
        let _ = parted.rests();
        let left = bracket.finish().escalations;
        left.iter().map(|e| e.source.margin).collect::<Vec<_>>()
    };
    let parts = |hi: f64| (mid, hi);
    let first = search(&[parts(1.0)]);
    assert_eq!(first.len(), 1);
    let in_band = (mid, mid);
    assert_eq!(search(&[in_band, (1.0, 2.0), (-2.0, -1.0)]), []);
    assert_eq!(
        search(&[in_band, parts(1.0), parts(2.0), parts(3.0)]),
        first
    );
}

/// **A reading under an `f64` bound goes on the record wherever it is
/// undecided over a box**, since its members' own bounds are less: 13.1 zeros
/// less 4 lies in the band, and a member with no bound to take off is past it.
/// Red where the enclosure's own ends are asked, in the band and across its
/// lower edge alike.
#[test]
fn a_test_that_answers_leaves_a_reading_under_a_bound() {
    let b = band();
    let nano = |x: f64| x * b.zero();
    let less = |lo: f64, hi: f64, bound: f64, by| {
        let bracket = Bracket::open();
        let over = Interval::from_bounds(nano(lo), nano(hi));
        let read = one_sided(
            Asked::OneSided,
            Margin::of(over).less(nano(bound)),
            b,
            "a row's own",
        );
        let got = read.answers(by);
        (got, bracket.finish().escalations.len())
    };
    assert_eq!(
        answered(nano(13.1), b, SizedPass::Positive).0,
        Some(Sign::Positive)
    );
    for by in [SizedPass::Positive, SizedPass::Zero, SizedPass::NonPositive] {
        assert_eq!(
            less(13.09, 13.11, 4.0, by),
            (None, 1),
            "in the band, {by:?}"
        );
        assert_eq!(less(4.0, 9.0, 4.0, by), (None, 1), "from zero, {by:?}");
    }
    // Decided, as ever.
    assert_eq!(
        less(23.0, 24.0, 4.0, SizedPass::Positive),
        (Some(Sign::Positive), 0)
    );
    // At one number the bound is its own.
    let bracket = Bracket::open();
    let at = one_sided(
        Asked::OneSided,
        Margin::of(nano(13.1)).less(nano(4.0)),
        b,
        "a row's own",
    );
    assert_eq!(at.answers(SizedPass::Positive), None);
    assert!(bracket.finish().escalations.is_empty());
}

/// **A scalar that holds one number leaves nothing**, in the band or
/// poisoned: `f64`, a dual of it, and the symbolic one over it. Red where the
/// reading's own shape is asked, which a poison does not tell.
#[test]
fn a_test_that_answers_at_a_point_leaves_nothing() {
    fn row<T: geom_core::Decide>() {
        let b = band();
        for m in [f64::midpoint(b.zero(), b.escalate()), f64::NAN] {
            for by in [SizedPass::Positive, SizedPass::Zero, SizedPass::NonZero] {
                assert_eq!(answered(T::from_f64(m), b, by), (None, 0), "{by:?} of {m}");
            }
        }
        assert_eq!(
            answered(T::from_f64(1.0), b, SizedPass::Positive),
            (Some(Sign::Positive), 0)
        );
    }
    row::<f64>();
    row::<geom_core::Dual<f64>>();
    row::<geom_core::Sym<f64>>();
    // Over a box each leaves it.
    let b = band();
    let wide = Interval::from_bounds(0.0, 1.0);
    assert_eq!(answered(wide, b, SizedPass::Positive), (None, 1));
    let dual = geom_core::Dual::<Interval>::constant(wide);
    assert_eq!(answered(dual, b, SizedPass::Positive), (None, 1));
}

/// **At `Sym<Interval>`, which the documents are driven at, a test that
/// answers leaves what it leaves at `Interval`**: of a number with no
/// expression, and of a parameter over its box and an expression of it. An
/// identity that decides leaves nothing, though its enclosure straddles. Red
/// where the reading is left at one of the two scalars alone.
#[test]
fn a_test_that_answers_reads_the_symbolic_box_as_the_box() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Real as _, Sym, SymBudget};
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 16,
    };
    let symbolic = |f: &dyn Fn() -> (Option<Sign>, usize)| with_session(budget, f).0;
    for (lo, hi) in [(mid, 1.0), (0.0, mid), (0.0, 1.0), (mid, mid), (1.0, 2.0)] {
        for by in [SizedPass::Positive, SizedPass::Zero, SizedPass::NonPositive] {
            let boxed = Interval::from_bounds(lo, hi);
            let want = answered(boxed, b, by);
            let param = || {
                let symbol = ParamSymbol::new(test_utils::symbol_id("p"));
                Sym::param_over(symbol, boxed, lo, hi)
            };
            let said = format!("{by:?} of [{lo:e}, {hi:e}]");
            assert_eq!(
                symbolic(&|| answered(Sym::opaque(boxed), b, by)),
                want,
                "{said}"
            );
            assert_eq!(symbolic(&|| answered(param(), b, by)), want, "{said}");
            let twice = answered(boxed + boxed, b, by);
            assert_eq!(
                symbolic(&|| answered(param() + param(), b, by)),
                twice,
                "{said}"
            );
            // The parameter less itself is zero, and the box's own is not told so.
            let none = symbolic(&|| answered(param() - param(), b, by));
            assert_eq!(none, answered(Interval::zero(), b, by), "{said}");
        }
    }
}

/// **A test that prunes leaves nothing, whatever it straddles**, and gives
/// only a sign that shows it.
#[test]
fn a_test_that_prunes_leaves_nothing() {
    let b = band();
    let run = |lo: f64, hi: f64| {
        let bracket = Bracket::open();
        let m = Margin::of(Interval::from_bounds(lo, hi));
        let read = one_sided(Asked::OneSided, m, b, "a row's own");
        let got = read.prunes(SizedPass::Positive);
        assert_eq!(bracket.finish(), Recorded::default());
        got
    };
    assert_eq!(run(1.0, 2.0), Some(Sign::Positive));
    assert_eq!(run(-2.0, -1.0), None);
    assert_eq!(run(-1.0, 1.0), None);
}

/// **What [`geom_core::k_stats::OneSided::rests`] leaves is what
/// `decide_reported` leaves in its place**: the reading handed back, both
/// channels, the order among the decisions beside it, and the role.
#[test]
fn a_reading_that_rests_leaves_what_the_logged_door_leaves() {
    fn row<T: geom_core::Decide>(margins: &[T]) {
        let b = band();
        for as_check in [false, true] {
            for &m in margins {
                let run = |read: &dyn Fn() -> Result<Decided, Indeterminate>| {
                    let bracket = Bracket::open();
                    let _ = decide(Asked::DoorA, Margin::of(1.0), b);
                    let got = if as_check { checking(read) } else { read() };
                    let _ = decide(Asked::DoorB, Margin::of(-1.0), b);
                    (got, bracket.finish())
                };
                let logged = run(&|| {
                    decide_reported(Asked::OneSided, Margin::of(m), b)
                        .map_err(geom_core::Escalation::erased)
                });
                let rested =
                    run(&|| one_sided(Asked::OneSided, Margin::of(m), b, "a row's own").rests());
                assert_eq!(rested, logged, "as a check: {as_check}");
                let left = logged.1.verdicts.len() + logged.1.escalations.len();
                assert_eq!(left, 3, "the reading is on the record");
            }
        }
    }
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    row(&[1.0, -1.0, 0.0, mid]);
    row(&[
        Interval::from_bounds(1.0, 2.0),
        Interval::from_bounds(-1.0, 1.0),
        Interval::from_bounds(mid, mid),
    ]);
}

/// **What a search went without leaves one escalation, the first read, and
/// claims no more than all of them do**: final only where every one is a
/// sliver, so a sliver read first does not end a question that a narrower
/// box may settle. A decided test adds nothing.
#[test]
fn what_a_search_went_without_is_one_escalation_final_only_where_all_are() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let read = |lo: f64, hi: f64| {
        let m = Margin::of(Interval::from_bounds(lo, hi));
        one_sided(Asked::OneSided, m, b, "a row's own")
    };
    let sliver = || read(mid, mid);
    let straddle = || read(-1.0, 1.0);
    let run = |reads: &[OneSided]| {
        let mut wanting = Wanting::default();
        reads.iter().for_each(|r| wanting.note(r));
        let bracket = Bracket::open();
        let (may, _) = (wanting.may_settle(), wanting.rests());
        let recorded = bracket.finish();
        assert!(recorded.verdicts.is_empty());
        let left: Vec<_> = recorded.escalations.iter().map(|e| e.source).collect();
        (may, left)
    };
    assert_eq!(run(&[read(1.0, 2.0)]), (false, Vec::new()));
    // Alone, or among its like, a reading is left as it was read.
    let alone = |r: OneSided| r.undecided().unwrap();
    assert_eq!(run(&[sliver(), sliver()]), (false, vec![alone(sliver())]));
    assert_eq!(run(&[straddle()]), (true, vec![alone(straddle())]));
    let (may, left) = run(&[read(1.0, 2.0), sliver(), straddle()]);
    let [first] = left[..] else {
        panic!("one escalation: {left:?}")
    };
    assert!(may && alone(sliver()).terminal_sliver && !first.terminal_sliver);
    assert_eq!(first, alone(sliver()).beside_unsettled(), "the first read");
    // A test of several readings holds what they left undecided.
    let bracket = Bracket::open();
    let (sign, held) = Wanting::reading("a row's own", || {
        let _ = decide(Asked::DoorA, Margin::of(mid), b);
        decide(Asked::DoorB, Margin::of(1.0), b)
    });
    assert_eq!(
        (sign, bracket.finish()),
        (Ok(Sign::Positive), Recorded::default())
    );
    assert_eq!(held.undecided().unwrap().predicate, Asked::DoorA.erased());
    // A point is no sliver, and no box narrows it.
    let mut point = Wanting::default();
    point.note(&one_sided(
        Asked::OneSided,
        Margin::of(mid),
        b,
        "a row's own",
    ));
    assert!(point.undecided().is_some() && !point.may_settle());
}

/// **A question asked one way and then the other leaves the signs it was
/// shown**, and no escalation where neither way is.
#[test]
fn a_question_of_two_ways_leaves_the_signs_shown() {
    let run = |lo: f64, hi: f64| {
        let bracket = Bracket::open();
        let m = Margin::of(Interval::from_bounds(lo, hi));
        let shown = proved(Asked::OneSided, m, "the other way is asked");
        let left = bracket.finish();
        assert!(left.escalations.is_empty());
        (
            shown,
            left.verdicts.iter().map(|v| v.sign).collect::<Vec<_>>(),
        )
    };
    assert_eq!(run(1.0, 2.0), (true, vec![Sign::Positive]));
    assert_eq!(run(-2.0, -1.0), (false, vec![Sign::Negative]));
    assert_eq!(run(-1.0, 1.0), (false, Vec::new()));
}

/// **A question of two ways leaves a record that says which way it
/// went.** A margin and its opposite are each shown one of the ways, and the
/// two records part. Red where the first way's negative sign is left off.
#[test]
fn a_question_of_two_ways_says_which_way_it_went() {
    let run = |m: f64| {
        let bracket = Bracket::open();
        let way = |m| proved(Asked::OneSided, Margin::of(m), "the other way is asked");
        assert!(way(m) || way(-m));
        bracket.finish()
    };
    assert_ne!(run(1.0), run(-1.0));
}

/// **A step the answer does not rest on leaves neither channel**; one it
/// does rest on leaves both.
#[test]
fn a_settled_step_leaves_nothing_and_an_unsettled_one_its_whole_record() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let run = |settled| {
        let bracket = Bracket::open();
        step(
            "a row's own",
            || {
                let _ = decide(Asked::DoorA, Margin::of(1.0), b);
                let _ = decide(Asked::DoorB, Margin::of(mid), b);
            },
            |()| settled,
        );
        bracket.finish()
    };
    assert_eq!(run(true), Recorded::default());
    let kept = run(false);
    assert_eq!((kept.verdicts.len(), kept.escalations.len()), (1, 1));
}

/// The fixture interleaves the doors deliberately — a run that grouped
/// them would pass under any per-door ordering.
#[test]
fn the_doors_share_one_verdict_stream_in_decision_order() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let bracket = Bracket::open();
    assert_eq!(
        decide(Asked::DoorA, Margin::of(1.0f64), b),
        Ok(Sign::Positive)
    );
    assert_eq!(
        decide(Asked::DoorB, Margin::of(-1.0f64), b),
        Ok(Sign::Negative)
    );
    assert_eq!(
        decide_flagged(Asked::DoorC, 1.0f64, b, "test fixture: door interleaving"),
        Ok(Sign::Positive)
    );
    let half = b.zero() / 2.0;
    assert_eq!(
        decide_reported(Asked::DoorR, Margin::of(half), b),
        Ok(Decided {
            sign: Sign::Zero,
            margin: MarginDiag::value(half),
            predicate: Asked::DoorR.erased(),
        })
    );
    // One indeterminate per door: escalated outcomes are not verdicts,
    // so none of these may appear or shift the positions after them —
    // they are the frame's OTHER channel, in their own decision order.
    let d = decide(Asked::DoorD, Margin::of(mid), b)
        .unwrap_err()
        .erased();
    let e = decide_flagged(Asked::DoorE, mid, b, "test fixture: door interleaving")
        .unwrap_err()
        .erased();
    let f = decide(Asked::DoorF, Margin::of(mid), b)
        .unwrap_err()
        .erased();
    let s = decide_reported(Asked::DoorS, Margin::of(mid), b)
        .unwrap_err()
        .erased();
    assert_eq!(
        decide_flagged(Asked::DoorG, 0.0f64, b, "test fixture: door interleaving"),
        Ok(Sign::Zero)
    );
    assert_eq!(
        decide(Asked::DoorH, Margin::of(-1.0f64), b),
        Ok(Sign::Negative)
    );
    let recorded = bracket.finish();
    assert_eq!(
        recorded.verdicts,
        vec![
            Verdict {
                predicate: Asked::DoorA.erased(),
                sign: Sign::Positive,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::DoorB.erased(),
                sign: Sign::Negative,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::DoorC.erased(),
                sign: Sign::Positive,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::DoorR.erased(),
                sign: Sign::Zero,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::DoorG.erased(),
                sign: Sign::Zero,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::DoorH.erased(),
                sign: Sign::Negative,
                role: Role::Choice,
            },
        ]
    );
    assert_eq!(
        recorded.escalations,
        vec![
            Escalation { source: d },
            Escalation { source: e },
            Escalation { source: f },
            Escalation { source: s },
        ]
    );
    assert_eq!(
        recorded
            .escalations
            .iter()
            .map(Escalation::predicate)
            .collect::<Vec<_>>(),
        [
            Asked::DoorD.erased(),
            Asked::DoorE.erased(),
            Asked::DoorF.erased(),
            Asked::DoorS.erased()
        ]
    );
}

/// The other channel every door writes: the predicate name the recording
/// scalar reads. A door that stopped setting the name would tag its
/// sample with whatever the previous decision left behind — a silently
/// misattributed margin rather than a missing one.
#[test]
#[cfg(feature = "probe")]
fn every_door_names_its_own_sample_for_the_recording_scalar() {
    use geom_core::k_stats::{Probe, start_recording, take_samples};

    let b = band();
    start_recording();
    decide(Asked::NameA, Margin::of(Probe(1.0)), b).unwrap();
    decide(Asked::NameB, Margin::of(Probe(-1.0)), b).unwrap();
    decide_flagged(Asked::NameC, Probe(1.0), b, "test fixture: name channel").unwrap();
    decide_reported(Asked::NameD, Margin::of(Probe(1.0)), b).unwrap();
    let names: Vec<geom_core::Predicate> = take_samples().iter().map(|s| s.predicate).collect();
    assert_eq!(
        names,
        vec![
            Asked::NameA.erased(),
            Asked::NameB.erased(),
            Asked::NameC.erased(),
            Asked::NameD.erased()
        ]
    );
}

/// **A gate's rejection is the funnel's escalation, on the frame.**
///
/// The gate doors exist so that a predicate whose question needs a
/// definitely-positive arm (or a definitely-nonzero discriminant) never
/// holds `decide`'s answer long enough to reject it in private. The
/// observable consequence is this: one gated rejection puts the
/// classifier's definite verdict on the verdict channel AND the gate's
/// escalation on the escalation channel, in decision order, under the
/// same name, carrying the margin the classifier decided.
#[test]
fn a_rejected_gate_records_both_channels_under_its_own_name() {
    let b = band();
    let bracket = Bracket::open();
    assert_eq!(decide_positive(Asked::GateA, Margin::of(1.0f64), b), Ok(()));
    let rejected = decide_positive(Asked::GateB, Margin::of(-1.0f64), b)
        .unwrap_err()
        .erased();
    assert_eq!(
        decide_nonzero(Asked::GateC, Margin::of(-1.0f64), b),
        Ok(NonzeroSign::Negative)
    );
    let zeroed = decide_nonzero(Asked::GateD, Margin::of(0.0f64), b)
        .unwrap_err()
        .erased();
    assert_eq!(
        decide_negative(Asked::GateE, Margin::of(-1.0f64), b),
        Ok(())
    );
    let unsigned = decide_negative(Asked::GateF, Margin::of(1.0f64), b)
        .unwrap_err()
        .erased();
    let recorded = bracket.finish();
    assert_eq!(
        (
            unsigned.margin.diagnostic_f64_for_error_text(),
            unsigned.margin.rejected_sign()
        ),
        (ErrorTextReading::Value(1.0), Some(Sign::Positive)),
        "decided positive"
    );
    assert_eq!(unsigned.predicate, Asked::GateF.erased());

    assert_eq!(
        (
            rejected.margin.diagnostic_f64_for_error_text(),
            rejected.margin.rejected_sign()
        ),
        (ErrorTextReading::Value(-1.0), Some(Sign::Negative)),
        "decided negative"
    );
    assert_eq!(rejected.predicate, Asked::GateB.erased());
    assert_eq!(
        (
            zeroed.margin.diagnostic_f64_for_error_text(),
            zeroed.margin.rejected_sign()
        ),
        (ErrorTextReading::Value(0.0), Some(Sign::Zero)),
        "decided zero"
    );
    assert_eq!(zeroed.predicate, Asked::GateD.erased());
    assert_eq!(
        recorded.verdicts,
        [
            Verdict {
                predicate: Asked::GateA.erased(),
                sign: Sign::Positive,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::GateB.erased(),
                sign: Sign::Negative,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::GateC.erased(),
                sign: Sign::Negative,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::GateD.erased(),
                sign: Sign::Zero,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::GateE.erased(),
                sign: Sign::Negative,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::GateF.erased(),
                sign: Sign::Positive,
                role: Role::Choice,
            },
        ],
        "gating leaves the verdict channel exactly as `decide` left it"
    );
    assert_eq!(
        recorded.escalations,
        [
            Escalation { source: rejected },
            Escalation { source: zeroed },
            Escalation { source: unsigned },
        ]
    );
}

/// **A rejection's text says what was decided.** A decided zero reads
/// as within the zero band and offers the tolerance its margin gives
/// (D4 ¶1 (i)) where that lies above `EPS_MIN` (D4 ¶4); a decided sign
/// on the rejected side reads as past the band, at both scalars, with no tolerance arm and no subdivision arm:
/// it is sign-certain, and a sub-box keeps its sign.
#[test]
fn a_rejection_tells_the_decided_margin_it_carries() {
    let b = band();
    let small = 0.5 * b.zero();
    let zeroed = decide_positive(Asked::GateZero, Margin::of(small), b)
        .unwrap_err()
        .erased()
        .to_string();
    assert!(zeroed.contains("lies within the zero band"), "{zeroed}");
    assert_eq!(
        zeroed.contains("tighten the tolerance below"),
        b.offer_deciding(small).is_some(),
        "an offer exactly where its tolerance lies above EPS_MIN: {zeroed}"
    );

    let negative = decide_positive(Asked::GateNegative, Margin::of(-1.0f64), b)
        .unwrap_err()
        .erased()
        .to_string();
    let enclosed = decide_positive(
        Asked::GateEnclosed,
        Margin::of(Interval::from_bounds(-2.0, -1.0)),
        b,
    )
    .unwrap_err()
    .erased()
    .to_string();
    for text in [&negative, &enclosed] {
        assert!(text.contains("lies past the ambiguity band"), "{text}");
        assert!(
            text.contains("a decided sign this decision cannot use"),
            "{text}"
        );
        assert!(!text.contains("tighten"), "sign-certain: {text}");
        assert!(!text.contains("subdivide"), "decided: {text}");
        assert!(!text.contains("invalid"), "nothing was poisoned: {text}");
    }
}

/// **A gate's rejected sign's word rides the payload, and is said
/// once.** Where a gate rejected a sign decided past the band, its
/// payload says what that reading is after the placement, so a door
/// that composes the payload with its own decision's ending tells it
/// ([`Indeterminate::undecided`]), and the escalation's own sentence
/// says it once. A rejected zero is told by its placement, and a
/// reading inside the band was not decided: both keep their word in the
/// tail. A reading past the band that no gate tagged (a bound reported
/// where it stands) was decided by nobody, and says no such word.
#[test]
fn a_decided_signs_word_rides_the_payload_once() {
    let b = band();
    let rejected = |margin: f64| {
        decide_positive(Asked::GateWord, Margin::of(margin), b)
            .unwrap_err()
            .erased()
    };
    let decided = "a decided sign this decision cannot use";
    let near = "a near-coincidence";
    for cause in [
        rejected(-1.0),
        decide_positive(
            Asked::GateWord,
            Margin::of(Interval::from_bounds(-2.0, -1.0)),
            b,
        )
        .unwrap_err()
        .erased(),
    ] {
        let payload = cause.payload().to_string();
        let whole = cause.to_string();
        assert_eq!(
            cause.margin.rejected_sign(),
            Some(Sign::Negative),
            "the gate's tag: {payload}"
        );
        assert!(
            payload.ends_with(&format!(" — {decided}")),
            "the payload: {payload}"
        );
        assert_eq!(whole.matches(decided).count(), 1, "said once: {whole}");
        assert!(
            whole.starts_with(&format!("{payload}; ")),
            "the tail: {whole}"
        );
        assert_eq!(
            cause.undecided("whether S", "E").to_string(),
            format!("whether S is undecided: {payload}. E"),
            "a composed ending"
        );
    }
    for (cause, tag) in [
        (rejected(0.5 * b.zero()), Some(Sign::Zero)),
        (rejected(f64::midpoint(b.zero(), b.escalate())), None),
    ] {
        let payload = cause.payload().to_string();
        assert_eq!(
            cause.margin.rejected_sign(),
            tag,
            "the gate's tag: {payload}"
        );
        assert!(
            !payload.contains(" — "),
            "no word in the payload: {payload}"
        );
        assert!(
            cause.to_string().contains(&format!(" — {near}; ")),
            "the tail's word: {cause}"
        );
    }
    for margin in [MarginDiag::value(-1.0), MarginDiag::enclosure(1.0, 2.0)] {
        let reported = Indeterminate {
            margin,
            band: b,
            predicate: Asked::ReportedBound.erased(),
            terminal_sliver: false,
        };
        let payload = reported.payload().to_string();
        assert!(
            payload.ends_with(&format!(
                "lies past the ambiguity band ({:e}, {:e})",
                b.zero(),
                b.escalate()
            )),
            "an untagged reading past the band: {payload}"
        );
        assert!(!payload.contains(decided), "no word: {payload}");
        let whole = reported.to_string();
        assert!(!whole.contains(decided), "no word in the tail: {whole}");
    }
}

/// **The magnitude door** answers `Zero` or `Positive` and records the
/// verdict as `decide` does; a margin it cannot call escalates through
/// the funnel, once.
#[test]
fn the_magnitude_door_reads_zero_and_positive() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let bracket = Bracket::open();
    assert_eq!(
        decide_magnitude(Asked::MagA, Margin::of(0.0f64), b),
        Ok(Magnitude::Zero)
    );
    assert_eq!(
        decide_magnitude(Asked::MagB, Margin::of(1.0f64), b),
        Ok(Magnitude::Positive)
    );
    let escalated = decide_magnitude(Asked::MagC, Margin::of(mid), b)
        .unwrap_err()
        .erased();
    let recorded = bracket.finish();
    assert_eq!(escalated.margin, MarginDiag::value(mid));
    assert_eq!(
        recorded.verdicts,
        [
            Verdict {
                predicate: Asked::MagA.erased(),
                sign: Sign::Zero,
                role: Role::Choice,
            },
            Verdict {
                predicate: Asked::MagB.erased(),
                sign: Sign::Positive,
                role: Role::Choice,
            },
        ]
    );
    assert_eq!(recorded.escalations, [Escalation { source: escalated }]);
}

/// A decided `Negative` breaks the door's precondition, and the panic
/// names the predicate and the margin a reader debugging it wants.
#[test]
#[should_panic(expected = "::Asked::MagNegative` decided a magnitude Negative (margin -1e0")]
fn the_magnitude_door_panics_on_a_decided_negative() {
    let _ = decide_magnitude(Asked::MagNegative, Margin::of(-1.0f64), band());
}

/// An IN-BAND margin escalates through `classify` itself, and the gate
/// adds nothing: one escalation, carrying the real margin rather than
/// `Invalid`. A gate that re-recorded what it received would double
/// every in-band decision on the log.
#[test]
fn a_gate_over_an_in_band_margin_records_one_escalation_with_its_margin() {
    let b = band();
    let mid = f64::midpoint(b.zero(), b.escalate());
    let bracket = Bracket::open();
    let escalated = decide_positive(Asked::GateInBand, Margin::of(mid), b)
        .unwrap_err()
        .erased();
    let recorded = bracket.finish();
    assert_eq!(escalated.margin, MarginDiag::value(mid));
    assert!(recorded.verdicts.is_empty());
    assert_eq!(
        recorded.escalations,
        [Escalation { source: escalated }],
        "the funnel recorded it once; the gate never saw a definite sign to reject"
    );
}

/// The measurement gate decides nothing, so it writes no verdict — and
/// on a poisoned value it writes the same escalation the classifier
/// would have written for a poisoned margin.
#[test]
fn the_measurement_gate_records_only_its_escalation() {
    let b = band();
    let bracket = Bracket::open();
    assert_eq!(gate_measured(Asked::Measured, 0.5f64, b), Ok(0.5f64));
    let poisoned = gate_measured(Asked::Measured, f64::NAN, b).unwrap_err();
    let recorded = bracket.finish();
    assert_eq!(poisoned.margin, MarginDiag::INVALID);
    assert_eq!(poisoned.predicate, Asked::Measured.erased());
    assert!(
        recorded.verdicts.is_empty(),
        "no comparand, no sign, no verdict: {:?}",
        recorded.verdicts
    );
    assert_eq!(recorded.escalations, [Escalation { source: poisoned }]);
}

/// Outside every bracket a gate records nowhere and still refuses — the
/// same posture `decide` has, so an op is not obliged to be bracketed to
/// be correct.
#[test]
fn a_gate_outside_every_bracket_still_refuses() {
    let b = band();
    assert_eq!(
        decide_positive(Asked::Unbracketed, Margin::of(-1.0f64), b)
            .unwrap_err()
            .erased()
            .predicate,
        Asked::Unbracketed.erased()
    );
    assert_eq!(
        gate_measured(Asked::Unbracketed, f64::NAN, b)
            .unwrap_err()
            .predicate,
        Asked::Unbracketed.erased()
    );
}

/// **A decided zero enclosure offers no subdivision.** A gate's
/// rejection of an enclosure decided zero is a decided reading: a
/// sub-box keeps its sign, so the refusal reads within the zero band
/// and names no subdivision.
#[test]
fn a_decided_zero_enclosure_rejection_offers_no_subdivision() {
    let b = band();
    let half = 0.5 * b.zero();
    let text = decide_positive(
        Asked::GateZeroEnclosure,
        Margin::of(Interval::from_bounds(-half, half)),
        b,
    )
    .unwrap_err()
    .erased()
    .to_string();
    assert!(text.contains("lies within the zero band"), "{text}");
    assert!(!text.contains("subdivide"), "decided: {text}");
    assert!(!text.contains("cannot be classified"), "decided: {text}");
}

/// **The text places a margin where the classifier does, at the band's
/// edge**: a margin of exactly `escalate` on the rejected side is
/// decided, so it reads past the band and offers no tolerance.
#[test]
fn a_rejection_at_the_escalation_edge_reads_past_the_band() {
    let b = band();
    for text in [
        decide_positive(Asked::GateEdge, Margin::of(-b.escalate()), b)
            .unwrap_err()
            .erased()
            .to_string(),
        decide_negative(Asked::GateEdge, Margin::of(b.escalate()), b)
            .unwrap_err()
            .erased()
            .to_string(),
    ] {
        assert!(text.contains("lies past the ambiguity band"), "{text}");
        assert!(!text.contains("tighten"), "sign-certain: {text}");
    }
}

/// **A zero on the side a gate rejects offers no tolerance.** A smaller
/// tolerance decides such a margin onto the rejected sign, so no
/// tolerance is offered (D4 ¶1 (i)) and the text says the zero stays
/// rejected — at both scalars, for both one-sided gates. The same zero
/// on the passing side keeps its offer where one lies above `EPS_MIN`,
/// and ends saying no tolerance a run admits decides it where none does
/// (the whole sentence, said once, is `predicate`'s floor row).
#[test]
fn a_zero_on_the_rejected_side_offers_no_tolerance() {
    let b = band();
    let small = 0.5 * b.zero();
    let rejected = [
        decide_positive(Asked::GateNegZero, Margin::of(-small), b),
        decide_positive(
            Asked::GateNegZeroEnclosure,
            Margin::of(Interval::from_bounds(-small, -0.5 * small)),
            b,
        ),
        decide_negative(Asked::GatePosZero, Margin::of(small), b),
    ];
    for refusal in rejected {
        let text = refusal.unwrap_err().erased().to_string();
        assert!(!text.contains("tighten"), "{text}");
        assert!(
            text.contains("a reading with no size on the side this decision accepts"),
            "{text}"
        );
    }
    let passing = decide_positive(Asked::GatePosZero, Margin::of(small), b)
        .unwrap_err()
        .erased();
    assert_eq!(passing.margin.rejected_sign(), Some(Sign::Zero));
    let text = passing.to_string();
    assert_eq!(
        text.contains("tighten the tolerance below"),
        b.offer_deciding(small).is_some(),
        "{text}"
    );
    if b.offer_deciding(small).is_none() {
        assert!(
            text.ends_with(&geom_core::floor_note("size")),
            "a zero only a tolerance below EPS_MIN moves says so: {text}"
        );
    }
}

/// **A sign-certain rejection names the geometry.** A margin decided
/// past the band is no coincidence, so its refusal's recourse is the
/// geometry (D4 ¶1 (i)).
#[test]
fn a_past_band_rejection_offers_no_declaration() {
    let rejected = decide_positive(Asked::GateCertain, Margin::of(-1.0f64), band())
        .unwrap_err()
        .erased();
    assert_eq!(rejected.margin.rejected_sign(), Some(Sign::Negative));
    let text = rejected.to_string();
    assert!(text.contains("move the geometry"), "{text}");
}

/// **A row read across a swing offers what this band's bracket
/// supports.** In a band of `1e-9`:
///
/// - a reading of `6e-9` beside a fixed swing of `2e-9`: the far row,
///   `8e-9`, is in band, and its refusal quotes the floor, `4e-9`. At
///   the offered band the row decides; at the band the far reading
///   itself would offer (`8e-10`) it refuses again, on its floor;
/// - a reading of `3e-9` beside a swing of `0.8` bands that scales with
///   the band: the offer, off the floor `2.2e-9`, decides the row at
///   the smaller band, where the swing has shrunk with it;
/// - a bracket that holds zero offers none and keeps the far reading:
///   a zero reading beside `9.9` bands, and readings of `3e-10` and
///   `1e-9` inside their swings;
/// - on the `Interval` lane the floor's enclosure is quoted at its
///   nearer end where it is wholly positive, and none is offered where
///   the bracket holds zero.
#[test]
fn a_row_across_a_swing_offers_what_its_floor_decides_at() {
    use geom_core::k_stats::decide_across;
    use geom_core::{Band, ErrorTextReading, Interval, Sign};
    let band = Band::new(1e-9, 1e-8).unwrap();
    let k = band.k();

    let fixed = decide_across([Asked::Row, Asked::RowFloor], 6e-9, 2e-9, band)
        .unwrap_err()
        .erased();
    assert_eq!(fixed.predicate, Asked::Row.erased());
    assert_eq!(
        fixed.margin.diagnostic_f64_for_error_text(),
        ErrorTextReading::Value(6e-9 - 2e-9),
        "the floor is quoted"
    );
    let offered = fixed.offered_band().unwrap();
    assert_eq!(offered.zero(), band.offer_deciding(6e-9 - 2e-9).unwrap());
    assert_eq!(
        decide_across([Asked::Row, Asked::RowFloor], 6e-9, 2e-9, offered),
        Ok(Sign::Positive)
    );
    assert_eq!(
        decide_across([Asked::Row, Asked::RowFloor], -6e-9, 2e-9, offered),
        Ok(Sign::Negative)
    );
    let far_offer = Band::new(8e-9 / k, 8e-9).unwrap();
    assert_eq!(
        decide_across([Asked::Row, Asked::RowFloor], 6e-9, 2e-9, far_offer)
            .unwrap_err()
            .erased()
            .predicate,
        Asked::RowFloor.erased(),
        "the far reading's own offer leaves the floor in band"
    );

    let scaled = |datum: f64, bands: f64, band: Band| {
        decide_across(
            [Asked::Row, Asked::RowFloor],
            datum,
            bands * band.zero(),
            band,
        )
    };
    let tie = scaled(0.0, 9.9, band).unwrap_err().erased();
    assert_eq!(tie.predicate, Asked::Row.erased());
    assert!(!tie.offers_tolerance(), "a reading that is its own swing");
    assert_eq!(tie.offered_band(), None);
    assert_eq!(
        tie.margin.diagnostic_f64_for_error_text(),
        ErrorTextReading::Value(9.9 * band.zero()),
        "the far reading is kept"
    );
    for (datum, bands) in [(3e-10, 9.9), (1e-9, 1.5)] {
        let within = scaled(datum, bands, band).unwrap_err().erased();
        assert!(
            !within.offers_tolerance(),
            "{datum:e} inside {bands} bands: the bracket holds zero at this band"
        );
    }

    let sized = scaled(3e-9, 0.8, band).unwrap_err().erased();
    assert_eq!(sized.predicate, Asked::Row.erased());
    let smaller = sized.offered_band().unwrap();
    assert_eq!(
        smaller.zero(),
        band.offer_deciding(3e-9 - 0.8 * band.zero()).unwrap()
    );
    assert_eq!(scaled(3e-9, 0.8, smaller), Ok(Sign::Positive));

    let boxed = |lo: f64, hi: f64, swing: f64| {
        decide_across(
            [Asked::Row, Asked::RowFloor],
            Interval::from_bounds(lo, hi),
            Interval::from_bounds(swing, swing),
            band,
        )
        .unwrap_err()
        .erased()
    };
    let positive = boxed(5.5e-9, 6e-9, 2e-9);
    assert_eq!(
        positive.offered_band().map(Band::zero),
        band.offer_deciding(5.5e-9 - 2e-9),
        "the floor's nearer end"
    );
    assert!(
        !boxed(-1e-10, 3e-10, 9.9e-9).offers_tolerance(),
        "an enclosure whose bracket holds zero"
    );
}

/// **"No tolerance offered" is the door's word on this band's bracket,
/// not on every tolerance.** A swing the caller scaled from the band
/// shrinks with it: readings of `1e-9` beside `1.5` bands (refused on
/// the far row) and of `3e-10` and `5e-9` beside `9.9` bands (refused
/// on the floor) are each offered none in a band of `1e-9`, and each is
/// decided Positive in a smaller band, at `ε′ ≤ |m|/(K + c)`. The door
/// is handed the swing as a length and cannot name that tolerance; a
/// fixed swing of the same size stays undecided there.
#[test]
fn a_band_scaled_swing_is_decided_below_a_band_that_offers_none() {
    use geom_core::k_stats::decide_across;
    use geom_core::{Band, Sign};
    let band = Band::new(1e-9, 1e-8).unwrap();
    let k = band.k();
    for (datum, bands, refused_on) in [
        (1e-9, 1.5, Asked::Row.erased()),
        (3e-10, 9.9, Asked::RowFloor.erased()),
        (5e-9, 9.9, Asked::RowFloor.erased()),
    ] {
        let refusal = decide_across(
            [Asked::Row, Asked::RowFloor],
            datum,
            bands * band.zero(),
            band,
        )
        .unwrap_err()
        .erased();
        assert_eq!(refusal.predicate, refused_on, "{datum:e}");
        assert!(!refusal.offers_tolerance(), "{datum:e}: offered none");
        let eps = 0.99 * datum / (k + bands);
        let smaller = Band::new(eps, k * eps).unwrap();
        assert_eq!(
            decide_across(
                [Asked::Row, Asked::RowFloor],
                datum,
                bands * smaller.zero(),
                smaller
            ),
            Ok(Sign::Positive),
            "{datum:e}: decided at {eps:e} with the swing scaled to it"
        );
        assert!(
            decide_across(
                [Asked::Row, Asked::RowFloor],
                datum,
                bands * band.zero(),
                smaller
            )
            .is_err(),
            "{datum:e}: the same swing held fixed is not"
        );
    }
}

/// **What a reading across a swing records does not depend on what the
/// swing reads**, and the margin served carries the sign
/// (`decide_across_served`), in a band of `(1e-9, 1e-8)`: a definite sign
/// is the far row and the floor row, a Zero the far row alone, at a swing
/// of zero, at a real one, and over an enclosure that holds zero.
#[test]
fn a_swings_reading_sets_no_count_of_records() {
    use geom_core::k_stats::{Bracket, decide_across_served};
    use geom_core::{Band, Decide, Interval, Sign};
    fn read<T: Decide>(datum: T, swing: T) -> (Sign, Vec<(geom_core::Predicate, Sign)>) {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let bracket = Bracket::open();
        let served =
            decide_across_served([Asked::Swing, Asked::SwingFloor], datum, swing, band).unwrap();
        let log = bracket.finish();
        assert!(log.escalations.is_empty());
        let kept = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        (served.sign, kept)
    }
    for (m, sign) in [
        (1.0, Sign::Positive),
        (-1.0, Sign::Negative),
        (0.0, Sign::Zero),
    ] {
        let want = if sign == Sign::Zero {
            vec![(Asked::Swing.erased(), Sign::Zero)]
        } else {
            vec![
                (Asked::Swing.erased(), Sign::Positive),
                (Asked::SwingFloor.erased(), sign),
            ]
        };
        for swing in [0.0, 9e-10] {
            assert_eq!(read(m, swing), (sign, want.clone()), "{m} across {swing:e}");
        }
        let boxed = read(
            Interval::from_bounds(m, m),
            Interval::from_bounds(0.0, 9e-10),
        );
        assert_eq!(boxed, (sign, want), "{m} over a box");
    }
    let band = Band::new(1e-9, 1e-8).unwrap();
    for (m, near) in [(1.0, 1.0 - 0.25), (-1.0, 0.25 - 1.0)] {
        let served =
            decide_across_served([Asked::Swing, Asked::SwingFloor], m, 0.25, band).unwrap();
        assert_eq!(
            served.margin.diagnostic_f64_for_error_text(),
            geom_core::ErrorTextReading::Value(near),
            "{m}: the reading nearest the flip, on the sign's own side"
        );
        assert_eq!(
            served.predicate,
            Asked::SwingFloor.erased(),
            "{m}: a side is the floor's answer"
        );
    }
    let on = decide_across_served([Asked::Swing, Asked::SwingFloor], 0.0, 0.0, band).unwrap();
    assert_eq!(
        on.predicate,
        Asked::Swing.erased(),
        "a Zero is the far row's"
    );
}

/// **The door against the funnel at `f64`**: over every box with its ends at
/// and a float either side of the band's edges, at zero, far out and
/// infinite, a reading is left exactly where the box is undecided and some
/// member is decided a sign that shows the test, and a shown box is shown so
/// at every member.
#[test]
fn the_door_over_a_box_agrees_with_the_funnel_at_each_member() {
    use SizedPass::{Negative, NonNegative, NonPositive, NonZero, Positive, Zero};
    let b = band();
    let mut ends = vec![
        0.0,
        1.0,
        f64::INFINITY,
        f64::midpoint(b.zero(), b.escalate()),
    ];
    for edge in [b.zero(), b.escalate()] {
        ends.extend([edge, edge.next_up(), edge.next_down()]);
    }
    let mut ends: Vec<f64> = ends.iter().flat_map(|&e| [e, -e]).collect();
    ends.sort_by(f64::total_cmp);
    let mut seen = [0_usize; 2];
    for (i, &lo) in ends.iter().enumerate() {
        for &hi in &ends[i..] {
            let members: Vec<f64> = ends
                .iter()
                .copied()
                .filter(|m| m.is_finite() && lo <= *m && *m <= hi)
                .collect();
            if members.is_empty() {
                continue;
            }
            for by in [Negative, NonNegative, NonPositive, NonZero, Positive, Zero] {
                let (got, left) = answered(Interval::from_bounds(lo, hi), b, by);
                let each = members.iter().map(|&m| answered(m, b, by).0);
                let said = format!("{by:?} of [{lo:e}, {hi:e}]");
                if got.is_some() {
                    assert!(each.clone().all(|m| m == got), "{said}");
                }
                let shown = each.flatten().count();
                assert_eq!(left == 1, got.is_none() && shown > 0, "{said}");
                seen[left] += 1;
            }
        }
    }
    assert!(seen.iter().all(|&n| n > 100), "{seen:?}");
}

/// **A step that settles nothing leaves no judged sample, and the search
/// that ends on it does** ([`geom_core::k_stats::search_step`]). Red where a
/// step that settled is set aside, where another decision's sample goes with
/// it, where a margin that is no number is, or where a refusal leaves its
/// reading set aside.
#[test]
#[cfg(feature = "probe")]
fn a_step_that_settles_nothing_is_not_shown_until_the_search_ends_on_it() {
    use geom_core::SizedPass;
    use geom_core::bisect::{Budget, Step, bisect_within};
    use geom_core::k_stats::{
        Probe, SampleOutcome, Wanting, one_sided, rests_on_the_last, search_step, start_recording,
        take_samples,
    };
    let b = band();
    let in_band = (b.zero() + b.escalate()) / 2.0;
    let outcomes = || -> Vec<SampleOutcome> { take_samples().iter().map(|s| s.outcome).collect() };
    let read = |x: f64, wanting: &mut Wanting| {
        let at = one_sided(Asked::NameA, Margin::of(Probe(x)), b, "test fixture");
        wanting.note(&at);
        at.prunes(SizedPass::NonZero)
    };
    let positive = SampleOutcome::Definite(Sign::Positive);

    // Two sides and one in the gap: no step of them settles, and the other
    // decision's sample is its own.
    let mut wanting = Wanting::default();
    start_recording();
    let step = search_step(Asked::NameA, || {
        decide(Asked::NameB, Margin::of(Probe(1.0)), b).unwrap();
        let _poisoned = read(f64::NAN, &mut Wanting::default());
        read(1.0, &mut wanting)?;
        read(in_band, &mut wanting)
    });
    assert_eq!(step, None);
    let left = [
        positive,
        SampleOutcome::Invalid,
        SampleOutcome::NotShown,
        SampleOutcome::NotShown,
    ];
    assert_eq!(outcomes(), left);

    // One that settles stays judged, at a margin as near the band as it is.
    start_recording();
    let near = b.escalate() * 1.5;
    let step = search_step(Asked::NameA, || read(near, &mut Wanting::default()));
    assert_eq!(step, Some(Sign::Positive));
    assert_eq!(outcomes(), [positive]);

    // A walk out of pieces refuses on the first step that it was left on.
    start_recording();
    let nearer = f64::midpoint(b.zero(), in_band);
    let walked = bisect_within([in_band], &mut Budget::new(3), |x| {
        let mut wanting = Wanting::default();
        match search_step(Asked::NameA, || read(x, &mut wanting)) {
            Some(_) => Step::Stop(()),
            None => Step::HalveWanting([nearer, nearer], wanting),
        }
    });
    assert!(walked.is_err());
    let set_aside = SampleOutcome::NotShown;
    let first = [SampleOutcome::Indeterminate, set_aside, set_aside];
    assert_eq!(outcomes(), first);

    // Nor does a search that gives up on decided sides leave none judged.
    start_recording();
    let sides = |a: f64, c: f64| {
        search_step(Asked::NameA, || {
            let _ = read(a, &mut Wanting::default());
            let _ = read(c, &mut Wanting::default());
            None::<()>
        })
    };
    assert_eq!((sides(1.0, -1.0), sides(near, -near)), (None, None));
    rests_on_the_last(Asked::NameA);
    let last = SampleOutcome::Definite(Sign::Negative);
    assert_eq!(outcomes(), [set_aside, set_aside, set_aside, last]);
}
