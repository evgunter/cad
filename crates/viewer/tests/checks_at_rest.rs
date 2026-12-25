//! **The picture lands and its checks follow it.** A landing's product
//! is gathered and checked by the check seam, and until that settles its
//! report reads every check pending; an answer for a landing since
//! replaced is dropped, and the coincidence door follows the checks that
//! ask for it.
//!
//! The seam here holds each job for the row to answer by hand, so what
//! is asserted is the session's bookkeeping, not a thread's timing.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::{Arc, Mutex};

use pncad::document::{CheckId, Doc, Node, ProfileProgram, SlotId};
use pncad::geom_core::Tol;
use viewer::evalseam::{
    CheckDone, CheckRequest, CheckService, DoorDone, DoorRequest, DoorService, FitSubject,
    InlineChecker, InlineEvaluator,
};
use viewer::frame::{CHECKS_PENDING, RequirementCount, checks_badge, pending_line};
use viewer::props::SlotValue;
use viewer::scene::DisplayTolerance;
use viewer::session::{AtRestBadge, DocSession, Landing, SessionOp};

use crate::common;

/// The requests a held seam was handed, and the answers it hands back.
struct Kept<R, D> {
    requests: Vec<R>,
    answers: Vec<D>,
}

/// A seam that runs nothing: it keeps each request and answers what the
/// row gave it.
struct Held<R, D>(Arc<Mutex<Kept<R, D>>>);

type HeldChecks = Held<CheckRequest, CheckDone>;
type HeldDoor = Held<DoorRequest, DoorDone>;

impl<R, D> Held<R, D> {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(Kept {
            requests: Vec::new(),
            answers: Vec::new(),
        })))
    }

    /// Another handle on the same seam: one for the session, one for the
    /// row.
    fn shared(&self) -> Box<Self> {
        Box::new(Self(Arc::clone(&self.0)))
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Kept<R, D>> {
        self.0.lock().expect("an unpoisoned lock")
    }
}

impl CheckService for HeldChecks {
    fn submit(&mut self, request: CheckRequest) {
        self.kept().requests.push(request);
    }
    fn poll(&mut self) -> Option<CheckDone> {
        self.kept().answers.pop()
    }
    fn busy(&self) -> bool {
        false
    }
}

impl DoorService for HeldDoor {
    fn submit(&mut self, request: DoorRequest) {
        self.kept().requests.push(request);
    }
    fn cancel(&mut self) {}
    fn poll(&mut self) -> Option<DoorDone> {
        self.kept().answers.pop()
    }
    fn busy(&self) -> bool {
        false
    }
}

/// What the seam answers `request`.
fn checked(request: CheckRequest) -> CheckDone {
    let mut seam = InlineChecker::new();
    seam.submit(request);
    seam.poll().expect("the inline seam answers its request")
}

/// Two placed blocks that overlap 2 mm along `x`, the first's height the
/// variable `common::thickness_var` answers.
fn overlapping(tol: Tol) -> Doc<ProfileProgram> {
    let (doc, _, _) = common::parametric_plate(tol);
    let (doc, profile) = common::inserted(&doc, common::rectangle([0.038, 0.0], 0.04, 0.04), tol);
    let (doc, block) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    common::placed(&doc, block, tol).0
}

/// The overlap's session, its checks held.
fn held_session(tol: Tol) -> (DocSession, HeldChecks) {
    let held = HeldChecks::new();
    let session = DocSession::new(overlapping(tol), tol, Box::new(InlineEvaluator::new()))
        .with_checker(held.shared());
    (session, held)
}

fn thicker(session: &mut DocSession, to: f64) {
    let var = common::thickness_var(session.committed_doc());
    let outcome = session.perform(SessionOp::SetVariable {
        var,
        value: SlotValue::Continuous(to),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

#[test]
fn a_landing_reads_every_check_pending_until_its_own_answer_settles() {
    let tol = Tol::witness();
    let (mut session, held) = held_session(tol);
    assert_eq!(session.pump(), vec![Landing::Landed], "the picture lands");

    let reads_pending = |session: &DocSession, why: &str| {
        assert!(session.checking(), "{why}");
        let report = session.checks().expect("a report that is owed");
        assert_eq!(report.pending, CheckId::ALL, "{why}: {report}");
        assert!(report.findings.is_empty(), "{why}: {report}");
        assert!(pending_line(report).is_some(), "{why}");
        let badge = checks_badge(Some(report), None, RequirementCount::default(), true);
        assert_eq!(badge.label(), CHECKS_PENDING, "{why}");
        assert!(session.product_fault().is_none(), "{why}");
        assert_eq!(session.at_rest(), None, "{why}");
        assert!(session.landed_body().is_none(), "{why}");
    };
    reads_pending(&session, "nothing is in");
    // The display fit is not kept waiting: it gathers for itself.
    let fit = session
        .fit_request(DisplayTolerance::new(1e-4).expect("a display tolerance"))
        .expect("the document names a product");
    assert!(matches!(fit.subject, FitSubject::Ungathered { .. }));

    let first = held.kept().requests.pop().expect("one landing, one job");
    thicker(&mut session, 0.009);
    reads_pending(&session, "an edit leaves the landing's checks owed");
    session.pump();
    let second = held.kept().requests.pop().expect("a second job");
    assert_ne!(first.generation, second.generation);

    held.kept().answers.push(checked(first));
    session.pump();
    reads_pending(&session, "a replaced landing's answer settles nothing");
    held.kept().answers.push(CheckDone {
        generation: second.generation,
        read: None,
    });
    session.pump();
    reads_pending(&session, "nor does a stopped job's");

    held.kept().answers.push(checked(second.clone()));
    session.pump();
    let settled = |session: &DocSession| {
        assert!(!session.checking());
        let report = session.checks().expect("the registry ran");
        assert!(report.pending.is_empty(), "{report}");
        assert_eq!(report.findings.len(), 1, "the overlap: {report}");
        assert_eq!(
            session.at_rest(),
            Some(&AtRestBadge {
                loud: 1,
                quiet: 0,
                could_not_look: 0
            })
        );
        assert!(session.landed_body().is_some(), "the body is kept");
    };
    settled(&session);
    held.kept().answers.push(checked(second));
    session.pump();
    settled(&session);
}

/// **An edit made while the checks run lands before they end**, and so
/// does every step of a drag: as many landings as steps, over an overlap
/// whose checks never come in.
#[test]
fn every_run_of_a_drag_lands_while_its_checks_are_held() {
    let tol = Tol::witness();
    let (mut session, held) = held_session(tol);
    session.pump();
    let steps = 8;
    for step in 1..=steps {
        thicker(&mut session, 0.008 + 0.0002 * f64::from(step));
        assert_eq!(session.pump(), vec![Landing::Landed], "step {step}");
        assert_eq!(session.landed_generation(), Some(session.generation()));
    }
    let asked = held.kept().requests.len();
    assert_eq!(asked, 1 + steps as usize, "one job for each landing");
    let last = held.kept().requests.pop().expect("the last landing's");
    held.kept().answers.push(checked(last));
    session.pump();
    assert_eq!(
        session.checks().expect("the registry ran").findings.len(),
        1,
        "the checks finish once the drag rests"
    );
}

/// **The coincidence door follows the checks**: its job is handed on when
/// they settle, and not where the document has moved on by then, whose
/// report stays pending of the door alone until the next landing.
#[test]
fn the_coincidence_door_starts_when_the_checks_are_in() {
    let tol = Tol::witness();
    let doc = crate::corpus::boss_tangent_by_value::document().doc;
    let (checks, door) = (HeldChecks::new(), HeldDoor::new());
    let mut session = DocSession::new(doc, tol, Box::new(InlineEvaluator::new()))
        .with_checker(checks.shared())
        .with_door(door.shared());
    session.pump();
    assert!(door.kept().requests.is_empty(), "the checks are not in");
    let first = checks.kept().requests.pop().expect("the landing's");
    checks.kept().answers.push(checked(first));
    session.pump();
    let pending =
        |session: &DocSession| session.checks().expect("the registry ran").pending.clone();
    assert_eq!(pending(&session), [CheckId::UnprovenCoincidence]);
    assert_eq!(door.kept().requests.len(), 1, "now the door is asked");

    let outcome = session.perform(SessionOp::Reevaluate);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let second = checks.kept().requests.pop().expect("the next landing's");
    let outcome = session.perform(SessionOp::Reevaluate);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.settle(viewer::session::LateAnswer::Checks(checked(second)));
    assert_eq!(pending(&session), [CheckId::UnprovenCoincidence]);
    assert_eq!(door.kept().requests.len(), 1, "no door for a document left");
}

/// **An edit cancelled while the landed run's checks were on their way
/// leaves none of them pending** (review of PR 10425): nothing is running
/// and nothing is owed, so a badge that says a check still runs says what
/// is not so. The door is asked for the run that stays landed.
#[test]
fn review_checks_settle_after_the_edit_that_overtook_them_is_cancelled() {
    let tol = Tol::witness();
    let doc = crate::corpus::boss_tangent_by_value::document().doc;
    let checks = HeldChecks::new();
    let mut session =
        DocSession::new(doc, tol, Box::new(InlineEvaluator::new())).with_checker(checks.shared());
    session.pump();
    let landed = session.landed_generation();
    // An edit: a request that finds every result kept is whole, canceled or
    // not.
    let extrude = (session.committed_doc().ids().into_iter())
        .find(|&id| matches!(session.committed_doc().node(id), Some(Node::Extrude { .. })))
        .expect("a boss on a disc");
    let deeper = SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "7 mm".to_owned(),
    };
    for op in [deeper, SessionOp::CancelEvaluation] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    let first = checks.kept().requests.pop().expect("the landing's");
    checks.kept().answers.push(checked(first));
    for _ in 0..4 {
        session.pump();
    }
    assert_eq!(
        session.landed_generation(),
        landed,
        "the premise: cancelled"
    );
    assert!(!session.checking() && !session.proving(), "nothing runs");
    let report = session.checks().expect("the registry ran");
    assert!(
        report.pending.is_empty(),
        "and nothing is pending: {:?}",
        report.pending
    );
}

/// **A door that a request stopped is asked again when the request lands
/// nothing**: the landed run is still the one on screen, and its report
/// still waits for that door.
#[test]
fn a_door_stopped_by_a_request_that_is_cancelled_is_asked_again() {
    let tol = Tol::witness();
    let doc = crate::corpus::boss_tangent_by_value::document().doc;
    let door = HeldDoor::new();
    let mut session =
        DocSession::new(doc, tol, Box::new(InlineEvaluator::new())).with_door(door.shared());
    session.pump();
    session.pump();
    let landed = session.landed_generation();
    let asked = |door: &HeldDoor| -> Vec<_> {
        door.kept()
            .requests
            .iter()
            .map(|at| at.generation)
            .collect()
    };
    assert_eq!(asked(&door), [landed.expect("it landed")]);
    session.pump();
    assert_eq!(asked(&door).len(), 1, "once");

    let extrude = (session.committed_doc().ids().into_iter())
        .find(|&id| matches!(session.committed_doc().node(id), Some(Node::Extrude { .. })))
        .expect("a boss on a disc");
    let deeper = SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "7 mm".to_owned(),
    };
    for op in [deeper, SessionOp::CancelEvaluation] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    session.pump();
    session.pump();
    assert_eq!(session.landed_generation(), landed, "nothing landed since");
    assert_eq!(
        asked(&door),
        [landed.expect("it landed"); 2],
        "asked again, once"
    );
}

/// **The threaded seam answers the newest landing**, whole, and wakes the
/// window that looks for it; and one
/// dropped mid-job is not waited for.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_check_seam_answers_the_newest_landing() {
    let tol = Tol::witness();
    let (mut session, held) = held_session(tol);
    session.pump();
    thicker(&mut session, 0.009);
    session.pump();
    let requests = std::mem::take(&mut held.kept().requests);
    let newest = requests.last().expect("two landings").generation;
    let (woke, wakes) = std::sync::mpsc::channel();
    let mut seam = viewer::evalseam::ThreadChecker::spawn(std::sync::Arc::new(move || {
        let _ = woke.send(());
    }))
    .expect("the worker starts");
    for request in requests {
        seam.submit(request);
    }
    // Looked at only when it wakes the window, as a window at rest does.
    let mut answers = Vec::new();
    while seam.busy() {
        wakes
            .recv_timeout(std::time::Duration::from_secs(60))
            .expect("an answer wakes the window");
        answers.extend(seam.poll());
    }
    let [done] = &answers[..] else {
        panic!("one answer, the newest landing's: {answers:?}")
    };
    assert_eq!(done.generation, newest);
    let read = done.read.as_ref().expect("nothing stopped it");
    let (report, _) = read
        .checks
        .as_ref()
        .expect("a product")
        .as_ref()
        .expect("the registry ran");
    assert_eq!(report.findings.len(), 1, "{report}");
}
