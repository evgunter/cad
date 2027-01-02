//! **The reader door** (`k_stats::read_in_turn`, ERROR-DESIGN E6): a
//! question read off attempts tried in turn records its answer once and
//! nothing of its route; an attempt answers only from readings definite
//! over the run; where none answers, one escalation, the question's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Bracket, DoorRead, Ended, Pick, Recorded, Says, Unanswered,
    ask_in_turn, check_unlogged, decide, read_in_turn, read_in_turn_with, steer, unanswered,
};
use geom_core::ladder::Aborts;
use geom_core::{Band, Interval, Margin, Sign, Tol};

geom_core::decisions! {
    /// What this file's rows decide.
    enum Asked {
        DoorRowA,
        DoorRowAt,
        DoorRowB,
        DoorRowC,
        DoorRowChoice,
        DoorRowLast,
        DoorRowLogged,
        DoorRowQuestion,
        DoorRowStep,
        DoorRowUnlogged,
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A margin the band does not decide at `f64`: inside `(zero, escalate)`.
fn in_band(b: Band) -> f64 {
    f64::midpoint(b.zero(), b.escalate())
}

fn names(r: &Recorded) -> Vec<geom_core::Predicate> {
    r.verdicts.iter().map(|v| v.predicate).collect()
}

fn escalated(r: &Recorded) -> Vec<geom_core::Predicate> {
    r.escalations.iter().map(|e| e.predicate()).collect()
}

/// What one attempt read: its answer, or why it ended.
type Read = Result<Result<Sign, Ended<()>>, ()>;

/// One attempt: decide `steps` definite readings, then `last` (answer
/// with its sign where it decides, end on it where it does not).
fn attempt(b: Band, steps: &[Asked], last: f64) -> Read {
    for &step in steps {
        decide(step, Margin::of(1.0f64), b).unwrap();
    }
    claims(decide(Asked::DoorRowLast, Margin::of(last), b).map_err(AttemptEnd::from))
}

/// An attempt that claims `read` and decides nothing.
fn claims(read: Result<Sign, AttemptEnd>) -> Read {
    Ok(read.map_err(|ending| Ended { ending, report: () }))
}

/// **An attempt leaves nothing on the record, abandoned or answering**:
/// the first attempt decides two readings and ends undecided, the second
/// decides one and answers; the open frame holds the answer, once, under
/// the question's name, and no verdict and no escalation of either.
/// Red where an attempt's run reaches the frame (a splice of it, or the
/// attempt run under the caller's frame).
#[test]
fn an_attempt_leaves_no_step_and_no_escalation_on_the_record() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn(Asked::DoorRowQuestion, [0, 1], |i| match i {
        0 => attempt(b, &[Asked::DoorRowA, Asked::DoorRowB], in_band(b)),
        _ => attempt(b, &[Asked::DoorRowC], -1.0),
    });
    let log = scope.finish();
    assert_eq!(read, Ok(Ok(Sign::Negative)), "the second attempt answers");
    assert_eq!(
        names(&log),
        [Asked::DoorRowQuestion.erased()],
        "the answer, once"
    );
    assert_eq!(log.verdicts[0].sign, Sign::Negative, "the answer as read");
    assert!(
        log.escalations.is_empty(),
        "no attempt's escalation: {log:?}"
    );
    assert!(log.marks.is_empty(), "no attempt's mark: {log:?}");
}

/// **The door hands back what it recorded and nothing else**: over every
/// sign an answer can take, the returned sign is the recorded verdict's.
/// Red where the door returns another value than it records.
#[test]
fn the_door_returns_the_sign_it_records() {
    let b = band();
    for margin in [-1.0f64, 0.0, 1.0] {
        let scope = Bracket::open();
        let read = read_in_turn(Asked::DoorRowQuestion, [()], |()| attempt(b, &[], margin));
        let log = scope.finish();
        let Ok(Ok(sign)) = read else {
            panic!("a decided attempt answers at {margin}: {read:?}")
        };
        assert_eq!(log.verdicts.len(), 1, "one record at {margin}: {log:?}");
        assert_eq!(
            log.verdicts[0].sign, sign,
            "returned as recorded at {margin}"
        );
    }
}

/// **Unanswered: one escalation, the question's**, on the first undecided
/// attempt's margin in the question's order, whatever the attempts
/// decided before ending; terminal only where every undecided ending is.
#[test]
fn an_unanswered_question_records_one_escalation_named_for_it() {
    let b = band();
    let (near, far) = (b.zero() * 2.0, in_band(b));
    let scope = Bracket::open();
    let read = read_in_turn(Asked::DoorRowQuestion, [near, far], |m| {
        attempt(b, &[Asked::DoorRowA], m)
    });
    let log = scope.finish();
    let Ok(Err(Unanswered::Escalated {
        escalation,
        attempts,
    })) = read
    else {
        panic!("nothing answers: {read:?}")
    };
    assert_eq!(attempts.len(), 2, "every attempt was read");
    assert_eq!(
        escalated(&log),
        [Asked::DoorRowQuestion.erased()],
        "one, the question's"
    );
    assert!(log.verdicts.is_empty(), "no attempt's verdict: {log:?}");
    assert_eq!(
        log.escalations[0].source, escalation,
        "returned as recorded"
    );
    let first = decide(Asked::DoorRowLast, Margin::of(near), b)
        .unwrap_err()
        .erased();
    assert_eq!(escalation.margin, first.margin, "the first ending's margin");
}

/// **An enclosure wholly in the band is terminal for the question only
/// where every undecided attempt's is**: one attempt whose enclosure
/// straddles the band (a narrower box may decide it) makes the
/// question's escalation refinable.
#[test]
fn the_questions_escalation_is_terminal_only_where_every_ending_is() {
    let b = band();
    let inside = in_band(b);
    let wholly = Interval::from_bounds(inside * 0.9, inside * 1.1);
    let straddling = Interval::from_bounds(-1.0, 1.0);
    let read = |second: Interval| {
        read_in_turn(Asked::DoorRowQuestion, [wholly, second], |m| {
            claims(decide(Asked::DoorRowLast, Margin::of(m), b).map_err(AttemptEnd::from))
        })
    };
    let Ok(Err(Unanswered::Escalated { escalation, .. })) = read(wholly) else {
        panic!("two terminal attempts answer nothing")
    };
    assert!(
        escalation.terminal_sliver,
        "every ending terminal: terminal"
    );
    let Ok(Err(Unanswered::Escalated { escalation, .. })) = read(straddling) else {
        panic!("a terminal and a straddling attempt answer nothing")
    };
    assert!(
        !escalation.terminal_sliver,
        "one refinable ending: refinable"
    );
}

/// **An answer past an undecided reading keeps that reading on the
/// record**, through the unlogged door too: an attempt that catches an
/// undecided outcome and answers anyway answers the question, and the
/// escalation it caught stands on the frame beside the answer (so no leaf
/// certifies on it), while nothing else of it does. Red where `check_unlogged`
/// drops its escalations inside an attempt (the M19 shape: an answer
/// built past a reading the record never sees), or where an attempt's
/// escalations leave with its frame.
#[test]
fn an_answer_past_an_undecided_reading_keeps_that_reading_on_the_record() {
    let b = band();
    for (logged, caught_as) in [
        (false, Asked::DoorRowUnlogged.erased()),
        (true, Asked::DoorRowLogged.erased()),
    ] {
        let scope = Bracket::open();
        let read = read_in_turn(Asked::DoorRowQuestion, [0, 1], |i| {
            if i == 0 {
                decide(Asked::DoorRowStep, Margin::of(1.0f64), b).unwrap();
                let caught = if logged {
                    decide(Asked::DoorRowLogged, Margin::of(in_band(b)), b).is_err()
                } else {
                    check_unlogged(Asked::DoorRowUnlogged, in_band(b), b, "F23").is_err()
                };
                claims(Ok(if caught { Sign::Positive } else { Sign::Zero }))
            } else {
                claims(Ok(Sign::Negative))
            }
        });
        let log = scope.finish();
        assert_eq!(
            read,
            Ok(Ok(Sign::Positive)),
            "the first attempt answers (logged {logged})"
        );
        assert_eq!(
            names(&log),
            [Asked::DoorRowQuestion.erased()],
            "no step of it: {log:?}"
        );
        assert_eq!(
            escalated(&log),
            [caught_as],
            "the reading it caught: {log:?}"
        );
    }
}

/// **An attempt that ends on an unlogged undecided reading ends on its
/// margin**: what it says of itself (`Unread`) does not hide the reading.
#[test]
fn an_unlogged_undecided_reading_is_the_attempts_ending() {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn(Asked::DoorRowQuestion, [()], |()| {
        let _ = check_unlogged(Asked::DoorRowUnlogged, in_band(b), b, "F23");
        claims(Err(AttemptEnd::Unread))
    });
    let log = scope.finish();
    assert!(
        matches!(read, Ok(Err(Unanswered::Escalated { .. }))),
        "the unlogged reading is the question's escalation: {read:?}"
    );
    assert_eq!(escalated(&log), [Asked::DoorRowQuestion.erased()]);
}

/// **Outside an attempt `check_unlogged` leaves nothing**, as its ledger
/// rows rest on: the forwarding is the door's alone.
#[test]
fn outside_an_attempt_the_unlogged_door_leaves_nothing() {
    let b = band();
    let scope = Bracket::open();
    let _ = check_unlogged(Asked::DoorRowUnlogged, in_band(b), b, "F23");
    assert_eq!(scope.finish(), Recorded::default());
}

/// **Every attempt definitely unread records nothing**: no reading a
/// narrower box may decide, so no escalation and no verdict.
#[test]
fn a_question_no_attempt_reads_records_nothing() {
    let scope = Bracket::open();
    let read = read_in_turn(Asked::DoorRowQuestion, [(), ()], |()| {
        claims(Err(AttemptEnd::Unread))
    });
    assert!(matches!(read, Ok(Err(Unanswered::Unrecorded { .. }))));
    assert_eq!(scope.finish(), Recorded::default());
}

/// **An answer over a question that ended on no margin rests on it**: the
/// word that it did stands ahead of the answer, once however many ended so, and
/// through a question around it. What an attempt that did not answer left goes
/// with the attempt.
#[test]
fn an_answer_over_a_question_left_unanswered_says_so() {
    let unread = || Ended {
        ending: AttemptEnd::Unread,
        report: (),
    };
    let asked = |attempts: &[usize]| {
        let scope = Bracket::open();
        let read = read_in_turn(Asked::DoorRowQuestion, [()], |()| {
            let inner = read_in_turn(Asked::DoorRowA, attempts, |&open: &usize| {
                (0..open).for_each(|_| unanswered());
                Ok::<_, ()>(if open == 9 {
                    Err(unread())
                } else {
                    Ok(Sign::Positive)
                })
            });
            assert!(matches!(inner, Ok(Ok(Sign::Positive))));
            Ok::<Result<_, Ended<()>>, ()>(Ok(Sign::Negative))
        });
        assert!(matches!(read, Ok(Ok(Sign::Negative))));
        names(&scope.finish())
    };
    let (word, answer) = (
        DoorRead::Unanswered.erased(),
        Asked::DoorRowQuestion.erased(),
    );
    assert_eq!(asked(&[0]), [answer]);
    assert_eq!(asked(&[1]), [word, answer]);
    assert_eq!(asked(&[2]), [word, answer]);
    assert_eq!(asked(&[9, 0]), [answer]);
}

/// **A logged door's undecided outcome, caught and carried on, stays on
/// the frame** (the census's `logged` shape, and why it never parts a
/// leaf): over a box whose enclosure straddles the band, `decide`
/// records its escalation before its caller sees the `Err`, so a caller
/// that reads it as "not definitely positive" and goes on leaves it on
/// the node, and the leaf bisects. Red where a door's escalation reaches
/// its caller and not the frame.
#[test]
fn a_caught_logged_undecided_reading_stays_on_the_frame() {
    let b = band();
    let scope = Bracket::open();
    let positive = decide(
        Asked::DoorRowLogged,
        Margin::of(Interval::from_bounds(-1.0, 1.0)),
        b,
    )
    .is_ok_and(|s| s == Sign::Positive);
    let log = scope.finish();
    assert!(!positive, "a straddling box is not definitely positive");
    assert_eq!(escalated(&log), [Asked::DoorRowLogged.erased()], "{log:?}");
}

/// **A choice inside an attempt hands nothing on**: a heuristic's pick
/// between sound candidates (`steer`) is no reading, so its tie over a
/// margin the band does not decide puts no escalation beside the answer
/// built after it, as it puts none on the frame anywhere. Red where every
/// unlogged scope hands its escalations on inside an attempt (the driver
/// would bisect on a cue no box answers).
#[test]
fn a_choice_inside_an_attempt_puts_nothing_beside_its_answer() {
    let scope = Bracket::open();
    let read = read_in_turn(Asked::DoorRowQuestion, [()], |()| {
        let pick = steer(
            Asked::DoorRowChoice,
            Margin::of(Interval::from_bounds(-1.0, 1.0)),
            "F32",
        );
        claims(Ok(if pick == Pick::Tie {
            Sign::Positive
        } else {
            Sign::Negative
        }))
    });
    let log = scope.finish();
    assert_eq!(read, Ok(Ok(Sign::Positive)), "the tie was read: {read:?}");
    assert_eq!(names(&log), [Asked::DoorRowQuestion.erased()]);
    assert!(
        log.escalations.is_empty(),
        "a choice is no reading: {log:?}"
    );
}

/// An answer that is more than a sign: which of three, with a value
/// beside one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Off,
    Start,
    Inside,
}

impl Answer for Spot {
    fn says(self) -> Says {
        let (sign, at) = match self {
            Self::Off => (Sign::Positive, None),
            Self::Start => (
                Sign::Zero,
                Some((Asked::DoorRowAt.erased(), Sign::Negative)),
            ),
            Self::Inside => (Sign::Zero, Some((Asked::DoorRowAt.erased(), Sign::Zero))),
        };
        Says {
            sign,
            beside: [at, None],
        }
    }

    fn carries(self) -> bool {
        self == Self::Inside
    }
}

/// `answered` read by an attempt that decides a reading of its own first.
fn spot(answered: Answered<Spot, f64>) -> (Answered<Spot, f64>, Recorded) {
    let b = band();
    let scope = Bracket::open();
    let read = read_in_turn_with(Asked::DoorRowQuestion, [()], |(), _| {
        decide(Asked::DoorRowA, Margin::of(1.0f64), b).unwrap();
        Ok::<_, ()>(Ok::<_, Ended<()>>(answered))
    });
    let log = scope.finish();
    (read.unwrap().expect("the attempt answers"), log)
}

/// **An answer that is more than a sign is recorded whole, and its value
/// not at all**: the record holds the verdicts the answer states, in
/// their order, and nothing of the attempt; the answer and the value come
/// back as the attempt gave them. Red where a verdict beside the
/// question's is dropped.
#[test]
fn an_answer_that_is_more_than_a_sign_is_recorded_whole() {
    for (answered, says) in [
        (
            Answered::bare(Spot::Off),
            vec![(Asked::DoorRowQuestion.erased(), Sign::Positive)],
        ),
        (
            Answered::bare(Spot::Start),
            vec![
                (Asked::DoorRowQuestion.erased(), Sign::Zero),
                (Asked::DoorRowAt.erased(), Sign::Negative),
            ],
        ),
        (
            Answered::with(Spot::Inside, 0.25),
            vec![
                (Asked::DoorRowQuestion.erased(), Sign::Zero),
                (Asked::DoorRowAt.erased(), Sign::Zero),
            ],
        ),
    ] {
        let (read, log) = spot(answered);
        assert_eq!(read, answered, "handed back as given");
        let recorded: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        assert_eq!(recorded, says, "{answered:?}");
        assert!(log.escalations.is_empty(), "{log:?}");
    }
}

/// **A value where the answer carries none stops the door**: its presence
/// would be a choice the record does not hold.
#[test]
#[should_panic(expected = "an answer's value is there exactly where the answer carries one")]
fn a_value_the_answer_does_not_carry_stops_the_door() {
    let _ = spot(Answered::with(Spot::Off, 0.25));
}

/// **An answer that carries a value and hands back none stops the door.**
#[test]
#[should_panic(expected = "an answer's value is there exactly where the answer carries one")]
fn a_missing_value_stops_the_door() {
    let _ = spot(Answered::bare(Spot::Inside));
}

/// **A question of several attempts refuses as its last one does, and an abort
/// ends it there**: no later attempt is asked, and the abort comes back.
#[test]
fn several_attempts_refuse_as_the_last_and_stop_at_an_abort() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Said {
        Yes,
        Limit(u8),
        Fault,
    }
    let ask = |attempts: &[Said]| {
        let asked = std::cell::Cell::new(0);
        let scope = Bracket::open();
        let read = ask_in_turn(
            Asked::DoorRowQuestion,
            attempts,
            |&said| {
                asked.set(asked.get() + 1);
                decide(Asked::DoorRowStep, Margin::of(1.0f64), band()).unwrap();
                match said {
                    Said::Yes => Ok(Answered::<bool, ()>::bare(true)),
                    refused => Err(refused),
                }
            },
            |refused| match refused {
                Said::Fault => Err(Aborts),
                _ => Ok(AttemptEnd::Unread),
            },
        );
        let read = read.map(|answered| answered.answer);
        (read, asked.get(), names(&scope.finish()))
    };
    let answered = vec![Asked::DoorRowQuestion.erased()];
    let refused = vec![DoorRead::Unanswered.erased()];
    let (one, two) = (Said::Limit(1), Said::Limit(2));
    assert_eq!(ask(&[one, Said::Yes]), (Ok(true), 2, answered));
    assert_eq!(ask(&[one, two]), (Err(two), 2, refused));
    assert_eq!(
        ask(&[Said::Fault, Said::Yes]),
        (Err(Said::Fault), 1, vec![])
    );
}
