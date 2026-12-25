//! **What a press would do is tried off the frame**
//! (`viewer::evalseam::TrialService`): the panes read the last answer
//! while the next is on its way, and ask nothing they already know.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::{Arc, Mutex};

use crate::common;
use pncad::document::{Doc, Node, RecipeNodeId, SlotId};
use pncad::geom_core::Tol;
use viewer::evalseam::{InlineTrier, ThreadTrier, TrialDone, TrialRequest, TrialService};
use viewer::generation::Waits;
use viewer::recourse::{Failure, Question, offers};
use viewer::session::{DocSession, PlaceTarget, PlacementBase, SessionOp};
use viewer::test_support::{CLEARANCE_SIDE as SIDE, inserted, len, rectangle};

/// What a [`Watched`] seam was asked, a job to an entry, and whether its
/// answers are held back.
#[derive(Default)]
struct Log {
    jobs: Vec<Vec<Question>>,
    held: bool,
}

/// The inline seam, its jobs written down. It finishes a job it is told
/// to hold only when released, and past a cancel, as a worker that did
/// not look at its token in time would.
struct Watched {
    inner: InlineTrier,
    log: Arc<Mutex<Log>>,
}

impl TrialService for Watched {
    fn submit(&mut self, request: TrialRequest) {
        let mut log = self.log.lock().expect("one thread");
        log.jobs.push(request.questions.clone());
        self.inner.submit(request);
    }

    fn cancel(&mut self) {}

    fn poll(&mut self) -> Option<TrialDone> {
        if self.log.lock().expect("one thread").held {
            return None;
        }
        self.inner.poll()
    }

    fn busy(&self) -> bool {
        self.inner.busy()
    }
}

/// Two extruded blocks apart, neither in the product, landed on a watched
/// seam.
fn blocks() -> (DocSession, [RecipeNodeId; 2], Arc<Mutex<Log>>) {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("trials", tol);
    let mut bodies = Vec::new();
    for x in [0.0, 3.0 * SIDE] {
        let (with, profile) = inserted(&doc, rectangle([x, 0.0], SIDE, SIDE), tol);
        let (with, block) = inserted(
            &with,
            Node::Extrude {
                profile: pncad::document::Operand::Node(profile),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        bodies.push(block);
        doc = with;
    }
    let log = Arc::new(Mutex::new(Log::default()));
    let mut session = DocSession::inline(doc, tol).with_trials(Box::new(Watched {
        inner: InlineTrier::new(),
        log: Arc::clone(&log),
    }));
    session.pump();
    (session, [bodies[0], bodies[1]], log)
}

fn asked(log: &Mutex<Log>) -> Vec<Vec<Question>> {
    core::mem::take(&mut log.lock().expect("one thread").jobs)
}

fn hold(log: &Mutex<Log>, held: bool) {
    log.lock().expect("one thread").held = held;
}

fn drag(session: &mut DocSession, node: RecipeNodeId, to: f64) {
    let slot = SlotId::Distance;
    for op in [
        SessionOp::BeginGesture { node, slot },
        SessionOp::PreviewGesture {
            node,
            slot,
            value: to,
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    session.pump();
}

/// What every finding's offers draw, as the Checks window asks them.
fn draw_checks(session: &DocSession) {
    let current = session.current().expect("landed");
    for ran in current.findings() {
        offers(Failure::Run(ran));
    }
}

/// **A body first asked about is greyed as being checked, and the frame
/// that asked tried nothing**; the pump after it does, and each body's
/// answer is kept beside the others'.
///
/// Red if reading the control tries the act, or if one body's answer
/// drops another's.
#[test]
fn a_first_answer_is_waited_for_and_every_bodys_is_kept() {
    let (mut session, [near, far], log) = blocks();
    let first = session.product_act(near, None);
    assert_eq!(first.waits, Some(Waits::Trial));
    let drawn = first.answer.expect("a body");
    assert_eq!(drawn.label, viewer::recourse::ADD_TO_THE_PRODUCT);
    assert!(session.trying() && asked(&log).is_empty());
    for body in [near, far] {
        let act = session.tried_out(|session| session.product_act(body, None));
        assert_eq!(act.waits, None);
        assert_eq!(act.answer.expect("a body").held, None);
    }
    let door = |body| vec![Question::Door((body, None))];
    assert_eq!(asked(&log), [door(near), door(far)]);
    for body in [near, far, near] {
        assert_eq!(session.product_act(body, None).waits, None);
    }
    session.pump();
    assert!(!session.trying() && asked(&log).is_empty());
}

/// **Nothing is asked during a gesture**: every control draws its last
/// answer, greyed, and the act is tried once the gesture is over.
///
/// Red if a preview's frame asks.
#[test]
fn a_gesture_asks_nothing() {
    let (mut session, [near, _], log) = blocks();
    let before = session.tried_out(|session| session.product_act(near, None));
    asked(&log);
    drag(&mut session, near, 0.02);
    for _ in 0..3 {
        let during = session.product_act(near, None);
        assert_eq!(during.waits, Some(Waits::Run));
        assert_eq!(during.answer, before.answer);
        assert!(!session.trying());
        session.pump();
    }
    assert_eq!(asked(&log), Vec::<Vec<Question>>::new());
    let done = session.perform(SessionOp::CommitGesture {
        node: near,
        slot: SlotId::Distance,
    });
    assert!(done.refusal.is_none(), "{:?}", done.refusal);
    session.pump();
    let after = session.tried_out(|session| session.product_act(near, None));
    assert_eq!((after.waits, after.answer), (None, before.answer));
}

/// **What is selected is answered before what the findings offer**, and a
/// body selected while they are being tried is answered next.
///
/// Red if the questions are taken in the order they were asked.
#[test]
fn the_selected_body_is_answered_before_the_findings() {
    let (mut session, [near, far], log) = blocks();
    draw_checks(&session);
    session.product_act(near, None);
    session.pump();
    let jobs = asked(&log);
    assert_eq!(jobs, [vec![Question::Door((near, None))]]);
    session.pump();
    let jobs = asked(&log);
    assert!(
        matches!(&jobs[..], [findings] if !findings.is_empty()),
        "then the findings': {jobs:?}"
    );
    draw_checks(&session);
    session.own_space_held(far);
    session.pump();
    let jobs = asked(&log);
    assert_eq!(jobs, [vec![Question::OwnSpace(far)]]);
}

/// **An answer that arrives after its document is gone is dropped**: the
/// control stays greyed on the last one until its own is in.
///
/// Red if an answer is kept under the moment it arrives in.
#[test]
fn an_answer_to_an_earlier_document_is_dropped() {
    let (mut session, [near, _], log) = blocks();
    hold(&log, true);
    session.product_act(near, None);
    session.pump();
    let add = session.perform(SessionOp::AddToProduct {
        node: near,
        body: None,
    });
    assert!(add.refusal.is_none(), "{:?}", add.refusal);
    session.pump();
    assert_eq!(session.product_act(near, None).waits, Some(Waits::Trial));
    hold(&log, false);
    session.pump();
    let now = session.tried_out(|session| session.product_act(near, None));
    let held = now.answer.expect("a body").held;
    assert!(held.is_some(), "it is in the product already");
}

/// **An act pressed after it was tried works out nothing again**, though
/// another was tried after it: each of two bodies is put in the product,
/// which their findings offer and try. Red if a trial keeps nothing for the
/// document's runs, or if the next trial takes its place.
#[test]
fn a_tried_act_is_pressed_for_nothing() {
    for body in 0..2 {
        let (mut session, bodies, log) = blocks();
        let add = |node| SessionOp::AddToProduct { node, body: None };
        session.tried_out(draw_checks);
        let tried = asked(&log);
        for node in bodies {
            let tried = tried.iter().flatten().any(
                |question| matches!(question, Question::Act((op, Some(_))) if **op == add(node)),
            );
            assert!(tried, "its finding offers it");
        }
        let nodes = |doc: &Doc<_>| doc.ids().len();
        let before = nodes(session.committed_doc());
        let pressed = session.perform(add(bodies[body]));
        assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
        session.pump();
        assert!(nodes(session.committed_doc()) > before);
        common::assert_tried_before(&session, "into the product");
    }
}

/// **A new document lets go of the old one's run**, though an act was tried
/// on it. Red if what the trials run on outlives its document: that is the
/// run, and all the results that the document's runs kept.
#[test]
fn a_new_document_lets_go_of_what_was_tried_on() {
    let (mut session, [near, _], _) = blocks();
    session.tried_out(|session| session.product_act(near, None));
    let run = Arc::downgrade(session.evaluation_arc().expect("landed"));
    let new = session.perform(SessionOp::NewDocument {
        name: "another".to_owned(),
    });
    assert!(new.refusal.is_none(), "{:?}", new.refusal);
    session.pump();
    assert_eq!(run.strong_count(), 0);
}

/// **A worker's answers are the inline seam's.**
#[test]
fn a_worker_answers_as_the_inline_seam_does() {
    let (mut inline, bodies, _) = blocks();
    let doc = inline.committed_doc().clone();
    let mut threaded = DocSession::inline(doc, Tol::witness())
        .with_trials(Box::new(ThreadTrier::spawn().expect("a thread")));
    threaded.pump();
    for body in bodies {
        let ask = |session: &DocSession| {
            draw_checks(session);
            (
                session.product_act(body, None),
                session.own_space_held(body),
            )
        };
        assert_eq!(inline.tried_out(ask), threaded.tried_out(ask));
    }
}

/// **An act judged on the window's thread waits for no other act's trial**: a
/// copy is moved while the worker is held in the same copy, tried in a space of
/// its own. Red (it goes on once the trial is let go) if one trial's
/// version of a node keeps another's from starting.
#[cfg(not(target_family = "wasm"))]
#[test]
fn a_press_waits_for_no_other_acts_trial() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let tol = Tol::witness();
    let (doc, _, block) = common::parametric_plate(tol);
    let [(doc, copy), (moved, _)] =
        [0.0, 0.05].map(|x| common::placed_at(&doc, block, [x, 0.0, 0.0], tol));
    let [base, moved] = [&doc, &moved].map(|doc| {
        let node = doc.node(copy).expect("placed in both").authored(doc);
        PlacementBase {
            target: node.placement_target().expect("a placement").clone(),
            constraints: node.bundle().expect("a placement").to_vec(),
        }
    });
    let press = SessionOp::SetBundle {
        placement: copy,
        target: PlaceTarget::space(pncad::document::VarId::WORLD),
        base,
        constraints: moved.constraints,
    };
    let [holds, let_go] = [false; 2].map(|is| Arc::new(AtomicBool::new(is)));
    let (starts, began) = std::sync::mpsc::channel();
    let kept = pncad::document::KeptResults::rehearsing({
        let (holds, let_go) = (Arc::clone(&holds), Arc::clone(&let_go));
        let starts = Mutex::new(starts);
        move |id| {
            if id == copy && holds.swap(false, Ordering::SeqCst) {
                let _ = starts.lock().expect("one at a time").send(());
                let over = std::time::Instant::now() + std::time::Duration::from_secs(20);
                while !let_go.load(Ordering::SeqCst) && std::time::Instant::now() < over {
                    std::thread::yield_now();
                }
                let_go.store(true, Ordering::SeqCst);
            }
        }
    });
    let mut session = DocSession::inline(doc, tol)
        .with_kept(kept)
        .with_trials(Box::new(ThreadTrier::spawn().expect("a thread")));
    session.pump();
    holds.store(true, Ordering::SeqCst);
    session.own_space_held(copy);
    session.pump();
    let long = std::time::Duration::from_secs(20);
    began
        .recv_timeout(long)
        .expect("the trial comes to the copy");
    let pressed = session.perform(press);
    assert!(
        !let_go.swap(true, Ordering::SeqCst),
        "pressed beside the trial"
    );
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
}
