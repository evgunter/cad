//! **The reader door under review** (`k_stats::read_in_turn`): rows
//! for the paths its own rows leave open, a parallel map inside an
//! attempt and an attempt that faults. Each names what it is red under.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{
    Bracket, Ended, check_unlogged, decide, map_detached, read_in_turn, splice,
};
use geom_core::{Band, Margin, Sign, Tol};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A margin the band does not decide at `f64`: inside `(zero, escalate)`.
fn in_band(b: Band) -> f64 {
    f64::midpoint(b.zero(), b.escalate())
}

/// **An unlogged reading taken in a parallel job inside an attempt is
/// the attempt's**: the jobs run on rayon's workers, whose own count of
/// open attempts is none, so the door sees the reading only where the
/// map hands its jobs the spawner's count. An attempt that answers past
/// it keeps it beside the answer. Red where the map does not carry the
/// count into its jobs (the job's `check_unlogged` drops its escalation,
/// and the leaf would certify on an answer read past it).
#[test]
fn an_unlogged_reading_in_a_parallel_job_inside_an_attempt_is_the_attempts() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn("door_review_question", [()], |()| {
        let runs = map_detached(&[0u8, 1, 2, 3], |_| {
            check_unlogged("door_review_unlogged", in_band(b), b, "F23").is_err()
        });
        let mut caught = false;
        for (c, run) in runs {
            caught |= c;
            splice(run);
        }
        assert!(caught, "the job's reading is undecided");
        Ok::<_, ()>(Ok::<_, Ended<()>>(Sign::Positive))
    });
    let log = scope.finish();
    assert_eq!(read, Ok(Ok(Sign::Positive)));
    let escalated: Vec<_> = log.escalations.iter().map(|e| e.predicate()).collect();
    assert_eq!(
        escalated.len(),
        4,
        "each job's reading stands beside the answer: {log:?}"
    );
    assert!(escalated.iter().all(|&p| p == "door_review_unlogged"));
}

/// **A faulting attempt leaves its escalations and nothing else**: the
/// door stops with the fault, and the frame holds the undecided reading
/// the fault may rest on, and no verdict of the faulting attempt or of
/// the attempt before it. Red where the fault drops its attempt's
/// escalations (a leaf refused on a fault that a narrower box would
/// not meet bisects with no cue), or where an attempt's steps reach the
/// frame.
#[test]
fn a_faulting_attempt_leaves_its_escalations_and_nothing_else() {
    let b = band();
    let scope = Bracket::open();
    let read: Result<Result<Sign, _>, &str> = read_in_turn("door_review_question", [0, 1], |i| {
        decide("door_review_step", Margin::of(1.0f64), b).unwrap();
        if i == 0 {
            let _ = decide("door_review_abandoned", Margin::of(in_band(b)), b);
            return Ok(Err(Ended {
                ending: geom_core::k_stats::AttemptEnd::Unread,
                report: (),
            }));
        }
        let _ = decide("door_review_rests_on", Margin::of(in_band(b)), b);
        Err("a corrupt face")
    });
    let log = scope.finish();
    assert_eq!(read, Err("a corrupt face"));
    assert!(log.verdicts.is_empty(), "no attempt's step: {log:?}");
    assert_eq!(
        log.escalations
            .iter()
            .map(|e| e.predicate())
            .collect::<Vec<_>>(),
        ["door_review_rests_on"],
        "the faulting attempt's reading, and nothing of the abandoned one: {log:?}"
    );
}
