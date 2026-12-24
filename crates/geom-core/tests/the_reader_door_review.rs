//! **The reader door, its reviewers' rows** (`k_stats::read_in_turn`):
//! the door inside a door, a recorded parallel map inside an attempt, an
//! attempt that unwinds, an attempt that faults, and the terminal flag
//! of an unanswered question whose attempt claimed less than its frame
//! holds. Two reviews wrote rows for the parallel map and the fault
//! path; each pair is folded into one row holding both assertions.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{
    AttemptEnd, Bracket, Ended, Recorded, Unanswered, check_unlogged, decide, map_detached,
    read_in_turn, splice,
};
use geom_core::{Band, Interval, Margin, Sign, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        ReviewAbandoned,
        ReviewAfter,
        ReviewCaught,
        ReviewFaulting,
        ReviewInner,
        ReviewOuter,
        ReviewStep,
        ReviewTerminal,
        ReviewWorkerCheck,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A margin the band does not decide at `f64`.
fn in_band(b: Band) -> f64 {
    f64::midpoint(b.zero(), b.escalate())
}

fn names(r: &Recorded) -> Vec<geom_core::Predicate> {
    r.verdicts.iter().map(|v| v.predicate).collect()
}

fn escalated(r: &Recorded) -> Vec<geom_core::Predicate> {
    r.escalations.iter().map(|e| e.predicate()).collect()
}

type Read = Result<Result<Sign, Ended<()>>, ()>;

fn claims(read: Result<Sign, AttemptEnd>) -> Read {
    Ok(read.map_err(|ending| Ended { ending, report: () }))
}

/// **A door inside an attempt of another door**: the inner question's
/// answer is a step of the outer attempt and leaves with its frame; the
/// reading the inner answer was read past stays beside the outer answer;
/// one verdict, the outer question's. Red where the inner door's verdict
/// reaches the node, or the reading it answered past does not.
#[test]
fn a_door_inside_an_attempt_leaves_its_caught_reading_and_not_its_answer() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn(Asked::ReviewOuter, [()], |()| {
        let inner = read_in_turn(Asked::ReviewInner, [0, 1], |i| {
            if i == 0 {
                // Abandoned: nothing of it anywhere.
                claims(
                    decide(Asked::ReviewAbandoned, Margin::of(in_band(b)), b).map_err(Into::into),
                )
            } else {
                let _ = check_unlogged(Asked::ReviewCaught, in_band(b), b, "F23");
                claims(Ok(Sign::Negative))
            }
        });
        claims(Ok(inner.unwrap().unwrap()))
    });
    let log = scope.finish();
    assert_eq!(read, Ok(Ok(Sign::Negative)));
    assert_eq!(names(&log), [Asked::ReviewOuter.erased()], "{log:?}");
    assert_eq!(escalated(&log), [Asked::ReviewCaught.erased()], "{log:?}");
}

/// **An inner question nobody answered ends the outer attempt on its
/// escalation, and the node holds one escalation, the outer
/// question's.** Red where the inner question's escalation reaches the
/// node beside the outer's (two cues for one question).
#[test]
fn an_unanswered_inner_door_is_the_outer_attempts_ending() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn(Asked::ReviewOuter, [()], |()| {
        let inner: Result<Result<Sign, Unanswered<()>>, ()> =
            read_in_turn(Asked::ReviewInner, [()], |()| {
                claims(decide(Asked::ReviewStep, Margin::of(in_band(b)), b).map_err(Into::into))
            });
        assert!(matches!(inner, Ok(Err(Unanswered::Escalated { .. }))));
        // The outer attempt says it read nothing; its frame says otherwise.
        claims(Err(AttemptEnd::Unread))
    });
    let log = scope.finish();
    assert!(
        matches!(read, Ok(Err(Unanswered::Escalated { .. }))),
        "{read:?}"
    );
    assert_eq!(escalated(&log), [Asked::ReviewOuter.erased()], "{log:?}");
    assert!(log.verdicts.is_empty(), "{log:?}");
}

/// **A check taken on a worker inside an attempt reaches the attempt's
/// frame**: a recorded parallel map's jobs run on rayon's workers, whose
/// own count of open attempts is none, so the door sees a job's reading
/// only where the map hands its jobs the spawner's count. A
/// `check_unlogged` on a worker then hands its escalation to the job's
/// detached frame, which the attempt splices, and the answer read past
/// it keeps it beside the answer. Red where `par_map` does not carry the
/// count into its jobs (the answer then stands past a reading the node
/// never sees, and the leaf would certify on it).
#[test]
fn a_check_on_a_worker_inside_an_attempt_reaches_the_record() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn(Asked::ReviewOuter, [()], |()| {
        let items: Vec<usize> = (0..64).collect();
        for (caught, run) in map_detached(&items, |_| {
            check_unlogged(Asked::ReviewWorkerCheck, in_band(b), b, "F23").is_err()
        }) {
            assert!(caught, "the job's reading is undecided");
            splice(run);
        }
        claims(Ok(Sign::Positive))
    });
    let log = scope.finish();
    assert_eq!(read, Ok(Ok(Sign::Positive)));
    assert_eq!(names(&log), [Asked::ReviewOuter.erased()]);
    let escalated = escalated(&log);
    assert_eq!(
        escalated.len(),
        64,
        "every worker's caught check is beside the answer: {log:?}"
    );
    assert!(
        escalated
            .iter()
            .all(|&p| p == Asked::ReviewWorkerCheck.erased())
    );
}

/// **An attempt that unwinds closes the door behind it**: its frame is
/// popped and no attempt is left open on the thread, so a check taken
/// afterwards, outside any attempt, hands nothing on. Red where the
/// attempt count outlives a panic.
#[test]
fn an_attempt_that_unwinds_leaves_no_attempt_open() {
    let b = band();
    let scope = Bracket::open();
    let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _: Result<Result<Sign, Unanswered<()>>, ()> =
            read_in_turn(Asked::ReviewOuter, [()], |()| {
                decide(Asked::ReviewStep, Margin::of(1.0f64), b).unwrap();
                panic!("the attempt unwinds")
            });
    }));
    assert!(unwound.is_err());
    let _ = check_unlogged(Asked::ReviewAfter, in_band(b), b, "F23");
    assert_eq!(scope.finish(), Recorded::default());
}

/// **A fault stops the door with the faulting attempt's escalations and
/// nothing else**: the frame holds the undecided reading the fault may
/// rest on, and no verdict of the faulting attempt or of the attempt
/// before it, nor that earlier attempt's escalation. Red where the fault
/// drops its attempt's escalations (a leaf refused on a fault that a
/// narrower box would not meet bisects with no cue), or where an
/// attempt's steps or an abandoned attempt's escalation reach the frame.
#[test]
fn a_fault_records_the_faulting_attempts_readings_alone() {
    let b = band();
    let scope = Bracket::open();
    let read: Result<Result<Sign, Unanswered<()>>, &str> =
        read_in_turn(Asked::ReviewOuter, [0, 1], |i| {
            decide(Asked::ReviewStep, Margin::of(1.0f64), b).unwrap();
            if i == 0 {
                let e = decide(Asked::ReviewAbandoned, Margin::of(in_band(b)), b).unwrap_err();
                Ok(Err(Ended {
                    ending: e.into(),
                    report: (),
                }))
            } else {
                let _ = decide(Asked::ReviewFaulting, Margin::of(in_band(b)), b);
                Err("a fault")
            }
        });
    let log = scope.finish();
    assert_eq!(read, Err("a fault"));
    assert!(log.verdicts.is_empty(), "no attempt's step: {log:?}");
    assert_eq!(escalated(&log), [Asked::ReviewFaulting.erased()], "{log:?}");
}

/// **An ending that did not settle keeps the question refinable, whatever
/// the attempt's frame holds** (`read_in_turn`'s doc: terminal "only
/// where every undecided ending was terminal and none was
/// `Unsettled`"): an attempt that caught a reading wholly in the band
/// and then ended unsettled is an ending a narrower box may settle.
/// Red on the door as written at 653fe28eb3: the frame's first
/// escalation replaces the `Unsettled` ending, and the question's
/// escalation comes out terminal.
#[test]
fn an_unsettled_ending_over_a_terminal_reading_is_not_terminal() {
    let b = band();
    let inside = in_band(b);
    let wholly = Interval::from_bounds(inside * 0.9, inside * 1.1);
    let read: Result<Result<Sign, Unanswered<()>>, ()> =
        read_in_turn(Asked::ReviewOuter, [()], |()| {
            let _ = decide(Asked::ReviewTerminal, Margin::of(wholly), b);
            claims(Err(AttemptEnd::Unsettled))
        });
    let Ok(Err(Unanswered::Escalated { escalation, .. })) = read else {
        panic!("{read:?}")
    };
    assert!(
        !escalation.terminal_sliver,
        "an unsettled ending is one a narrower box may settle: {escalation:?}"
    );
}

/// **An unanswered question's escalation does not rest on the order its
/// attempts were tried in, but for whose margin it quotes**: over every
/// order of a terminal ending, a refinable one and an unread one, one
/// escalation is recorded, the question's, refinable. Red where the
/// terminal flag is read off the first ending alone, or an escalation is
/// minted per ending.
#[test]
fn an_unanswered_questions_flag_is_the_same_in_every_order() {
    let b = band();
    let inside = in_band(b);
    let endings = [
        Some(Interval::from_bounds(inside * 0.9, inside * 1.1)),
        Some(Interval::from_bounds(-1.0, 1.0)),
        None,
    ];
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let scope = Bracket::open();
        let read: Result<Result<Sign, Unanswered<()>>, ()> =
            read_in_turn(Asked::ReviewOuter, order, |i| match endings[i] {
                Some(m) => claims(decide(Asked::ReviewStep, Margin::of(m), b).map_err(Into::into)),
                None => claims(Err(AttemptEnd::Unread)),
            });
        let log = scope.finish();
        let Ok(Err(Unanswered::Escalated { escalation, .. })) = read else {
            panic!("{order:?}: {read:?}")
        };
        assert_eq!(escalated(&log), [Asked::ReviewOuter.erased()], "{order:?}");
        assert!(!escalation.terminal_sliver, "{order:?}: {escalation:?}");
    }
}
