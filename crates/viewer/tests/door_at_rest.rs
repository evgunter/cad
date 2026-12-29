//! **The coincidence door runs at rest.** A landing draws at once and
//! its checks report reads the door *pending*; the job's findings
//! settle into that same report when it lands, an answer for a landing
//! since replaced is dropped, and the next request cancels the job.
//!
//! The seam here holds each job for the row to answer by hand, so what
//! is asserted is the session's bookkeeping, not a thread's timing.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::{Arc, Mutex};

use pncad::document::coincide::KeptProofs;
use pncad::document::{CancelToken, CheckId, coincide};
use pncad::geom_core::Tol;
use viewer::evalseam::{DoorDone, DoorRequest, DoorService, InlineEvaluator};
use viewer::frame::{Tone, checks_badge, pending_line};
use viewer::session::{DocSession, SessionOp};

use crate::{common, corpus};

/// What the held seam saw, and the answers it hands back on `poll`.
#[derive(Default)]
struct Seen {
    requests: Vec<DoorRequest>,
    cancels: usize,
    answers: Vec<DoorDone>,
}

/// A door seam that runs nothing: it keeps each request, counts the
/// cancels, and answers what the row put in [`Seen::answers`].
#[derive(Clone, Default)]
struct Held(Arc<Mutex<Seen>>);

impl Held {
    fn seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.0.lock().expect("an unpoisoned lock")
    }
}

impl DoorService for Held {
    fn submit(&mut self, request: DoorRequest) {
        self.seen().requests.push(request);
    }

    fn cancel(&mut self) {
        self.seen().cancels += 1;
    }

    fn poll(&mut self) -> Option<DoorDone> {
        self.seen().answers.pop()
    }

    fn busy(&self) -> bool {
        false
    }
}

/// The scene both rows below land: a boss typed tangent to a cylinder and
/// joined to it.
fn scene() -> pncad::document::ProfileDoc {
    corpus::boss_tangent_by_value::document().doc
}

/// The scene's unproven rows: the tangency, the two of the boss's corners
/// that lie on the cylinder's wall or rim, and the meeting of the two
/// bases' edges, all typed and none constructed
/// (`coincidence_door::a_boss_typed_tangent_to_a_cylinder_glues_one_unproven_tangency`).
/// Read by `a_landings_door_reads_pending_until_its_own_answer_settles`
/// and `the_threaded_door_seam_answers_the_newest_landing`.
const UNPROVEN: usize = 4;

/// The `unproven-coincidence` findings of the landed report.
fn unproven(session: &DocSession) -> usize {
    session
        .checks()
        .expect("the registry ran")
        .findings
        .iter()
        .filter(|f| f.check == CheckId::UnprovenCoincidence)
        .count()
}

#[test]
fn a_landings_door_reads_pending_until_its_own_answer_settles() {
    let tol = Tol::witness();
    let doc = scene();
    let held = Held::default();
    let mut session = DocSession::new(doc, tol, Box::new(InlineEvaluator::new()))
        .with_door(Box::new(held.clone()));
    session.pump();

    let report = session.checks().expect("the registry ran");
    assert_eq!(report.pending, [CheckId::UnprovenCoincidence], "{report}");
    assert_eq!(unproven(&session), 0, "pending is not a finding");
    assert!(
        pending_line(report).is_some_and(|l| l.contains("unproven-coincidence")),
        "the Checks window says what is pending"
    );
    let badge = checks_badge(
        Some(report),
        None,
        viewer::frame::RequirementCount::default(),
        true,
    );
    assert_eq!(
        (badge.label().as_str(), badge.tone()),
        ("checks: pending", Tone::Advisory),
        "pending alone is advisory"
    );
    let first = {
        let seen = held.seen();
        assert_eq!(seen.requests.len(), 1, "one landing, one door job");
        seen.requests[0].clone()
    };

    // An answer for a landing the session has since replaced is
    // dropped, and the request that replaced it canceled the job.
    let cancels = held.seen().cancels;
    let outcome = session.perform(SessionOp::Reevaluate);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(
        held.seen().cancels,
        cancels + 1,
        "the next request cancels the door"
    );
    session.pump();
    let second = held.seen().requests.last().expect("a second job").clone();
    assert_ne!(second.generation, first.generation);
    let stale = first
        .job
        .run(
            &first.doc,
            &pncad::document::Stop::default(),
            &KeptProofs::default(),
        )
        .expect("an uncanceled door");
    held.seen().answers.push(DoorDone {
        generation: first.generation,
        findings: Ok(stale),
    });
    session.pump();
    let report = session.checks().expect("the registry ran");
    assert_eq!(
        report.pending,
        [CheckId::UnprovenCoincidence],
        "a stale answer settles nothing"
    );

    // A canceled answer for this landing leaves it pending.
    held.seen().answers.push(DoorDone {
        generation: second.generation,
        findings: Err(coincide::Canceled),
    });
    session.pump();
    assert_eq!(
        session.checks().expect("the registry ran").pending,
        [CheckId::UnprovenCoincidence]
    );

    // Its own answer settles: no longer pending, and the door's findings
    // are in the report.
    let found = second
        .job
        .run(
            &second.doc,
            &pncad::document::Stop::default(),
            &KeptProofs::default(),
        )
        .expect("an uncanceled door");
    held.seen().answers.push(DoorDone {
        generation: second.generation,
        findings: Ok(found),
    });
    session.pump();
    let report = session.checks().expect("the registry ran");
    assert!(report.pending.is_empty(), "{report}");
    assert_eq!(
        unproven(&session),
        UNPROVEN,
        "the scene's unproven rows: {report}"
    );
    assert!(pending_line(report).is_none());

    // A second answer for the settled landing is dropped, not settled
    // twice.
    let again = second
        .job
        .run(
            &second.doc,
            &pncad::document::Stop::default(),
            &KeptProofs::default(),
        )
        .expect("an uncanceled door");
    held.seen().answers.push(DoorDone {
        generation: second.generation,
        findings: Ok(again),
    });
    session.pump();
    assert_eq!(unproven(&session), UNPROVEN, "settled once");
}

/// **What the door proved is asked once, and goes with its document**: a
/// landing that changes nothing it read sends it no job, and a document
/// opened in its place starts with nothing kept, though it is written
/// alike.
#[test]
fn an_opened_document_starts_with_no_answers_kept() {
    let tol = Tol::witness();
    let held = Held::default();
    let mut session = DocSession::new(scene(), tol, Box::new(InlineEvaluator::new()))
        .with_door(Box::new(held.clone()));
    session.pump();
    let asked = held.seen().requests.last().expect("a job").clone();
    asked
        .job
        .run(&asked.doc, &pncad::document::Stop::default(), &asked.kept)
        .expect("an uncanceled door");
    let land = |session: &mut DocSession, op| {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        (held.seen().requests.len(), unproven(session))
    };
    assert_eq!(land(&mut session, SessionOp::Reevaluate), (1, UNPROVEN));

    let path = common::tempdir("door-reopened").join("scene.cad");
    std::fs::write(&path, session.document_text().expect("it saves")).expect("a file");
    assert_eq!(land(&mut session, SessionOp::Open(path)), (2, 0));
}

/// **The threaded door seam answers the newest landing only.** Two jobs
/// submitted back to back: the second cancels the first and waits
/// behind it, the first's answer is dropped inside the seam when it
/// comes back, and the one answer handed up is the second's, its
/// findings whole. Dropping the seam then joins a worker with nothing
/// left to do.
#[cfg(not(target_family = "wasm"))]
#[test]
fn the_threaded_door_seam_answers_the_newest_landing() {
    use editor_core::test_support::evaluate;
    use pncad::document::{
        ChecksConfig, EvalOptions, Subject, product_recorded, run_checks_at_rest_on,
    };
    use viewer::evalseam::ThreadProver;
    use viewer::generation::Generation;

    let tol = Tol::witness();
    let doc = Arc::new(scene());
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let gathered = product_recorded(&doc, &ev, tol).expect("the product gathers");
    let (_, job) = run_checks_at_rest_on(
        &doc,
        &ev,
        Subject::Product(&gathered),
        &ChecksConfig::default(),
        tol,
    )
    .expect("the checks run");
    let job = job.expect("a row asks for the door");
    let (first, second) = (Generation::FIRST, Generation::FIRST.next());

    let mut seam = ThreadProver::spawn().expect("the worker starts");
    for generation in [first, second] {
        seam.submit(DoorRequest {
            generation,
            doc: Arc::clone(&doc),
            job: job.clone(),
            kept: KeptProofs::default(),
        });
    }
    let mut answers = Vec::new();
    for _ in 0..60_000 {
        answers.extend(seam.poll());
        if !seam.busy() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(!seam.busy(), "the seam answered within a minute");
    let [done] = &answers[..] else {
        panic!("one answer, the newest landing's: {answers:?}")
    };
    assert_eq!(done.generation, second);
    let findings = done.findings.as_ref().expect("an uncanceled door");
    let mut report = pncad::document::run_checks_at_rest_on(
        &doc,
        &ev,
        Subject::Product(&gathered),
        &ChecksConfig::default(),
        tol,
    )
    .expect("the checks run")
    .0;
    report.settle(findings.clone());
    assert_eq!(
        report
            .findings
            .iter()
            .filter(|f| f.check == CheckId::UnprovenCoincidence)
            .count(),
        UNPROVEN,
        "{report}"
    );
    drop(seam);
}

/// Review of #10773: **an undo while the door is out settles at once, a
/// finding for finding as before the edit**, the late answer to the edited
/// document changes nothing, and a redo owes the door again only what it
/// had not answered.
#[test]
fn review_an_undo_while_the_door_is_out_says_what_it_said() {
    use pncad::document::{Node, SlotId};
    let run = |request: &DoorRequest| {
        let stop = pncad::document::Stop::default();
        DoorDone {
            generation: request.generation,
            findings: request.job.run(&request.doc, &stop, &request.kept),
        }
    };
    let held = Held::default();
    let mut session = DocSession::new(scene(), Tol::witness(), Box::new(InlineEvaluator::new()))
        .with_door(Box::new(held.clone()));
    session.pump();
    let first = held.seen().requests.last().expect("a job").clone();
    held.seen().answers.push(run(&first));
    session.pump();
    let said = |session: &DocSession| session.checks().expect("the checks ran").to_string();
    let stood = said(&session);
    assert_eq!(unproven(&session), UNPROVEN);

    let boss = (session.doc().ids().into_iter())
        .filter(|&id| matches!(session.doc().node(id), Some(Node::Extrude { .. })))
        .nth(1)
        .expect("the boss");
    let land = |session: &mut DocSession, op| {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
    };
    land(
        &mut session,
        SessionOp::SetSlot {
            node: boss,
            slot: SlotId::Distance,
            value: viewer::props::SlotValue::Continuous(0.25),
        },
    );
    let edited = held.seen().requests.last().expect("a job").clone();
    assert_ne!(
        edited.generation, first.generation,
        "the door owes the edit"
    );
    assert_eq!(
        session.checks().expect("the checks ran").pending,
        [CheckId::UnprovenCoincidence]
    );
    let asked = held.seen().requests.len();
    land(&mut session, SessionOp::Undo);
    assert_eq!(said(&session), stood, "the undo says what it said");
    assert_eq!(held.seen().requests.len(), asked, "and asks nothing");

    // The worker answers late, for the document undone.
    held.seen().answers.push(run(&edited));
    session.pump();
    assert_eq!(said(&session), stood, "an older document's answer");

    // What it proved is kept, so the redo owes nothing.
    land(&mut session, SessionOp::Redo);
    assert_eq!(
        held.seen().requests.len(),
        asked,
        "a redo of what was proved"
    );
    assert!(session.checks().expect("the checks ran").pending.is_empty());
}

/// Review of #10773: **the badge in the app never reads clear while a
/// check is owed**, frame by frame through a value typed that the rows
/// read, and its undo pressed while the door still owes the edit. The
/// events are raw, since a driver's own verbs settle.
#[cfg(feature = "app")]
#[test]
fn review_the_badge_never_reads_clear_while_a_check_is_owed() {
    use eframe::egui::{Event, Key, Modifiers, PointerButton, vec2};
    use viewer::app::drive::Driver;
    let dir = common::tempdir("review-10773-badge");
    let mut driver = Driver::start_on(dir.join("prefs.toml"), Tol::witness(), Some(scene()))
        .expect("the app starts");
    driver.resize(vec2(1800.0, 1700.0));
    driver.click("Fit", 0).expect("the graph fits");
    driver.click("Extrude", 1).expect("the boss");
    let badge = |driver: &Driver| {
        (driver.screen().iter())
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("checks:"))
            .unwrap_or_else(|| "none".to_owned())
    };
    // Each reading of the badge, with whether anything is owed, until
    // `until` holds.
    let watch = |driver: &mut Driver, until: &dyn Fn(bool, bool) -> bool| {
        let mut said: Vec<(String, bool)> = Vec::new();
        for _ in 0..5_000 {
            driver.step(Vec::new());
            let report = driver.session().checks();
            let pending = report.is_none_or(|report| !report.pending.is_empty());
            let landed =
                driver.session().landed_generation() == Some(driver.session().generation());
            let owed = pending || !landed || driver.session().checking();
            let now = (badge(driver), owed);
            assert!(!(pending && now.0 == "checks: clear"), "{said:?}");
            if said.last() != Some(&now) {
                said.push(now);
            }
            if until(landed && pending, owed) {
                return said;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("never: {said:?}")
    };
    let press = |driver: &mut Driver, key, modifiers| {
        for pressed in [true, false] {
            let event = Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            };
            driver.step(vec![event]);
        }
    };
    let stood = badge(&driver);
    let type_over = |driver: &mut Driver, from: &str, to: &str| {
        let at = driver.find(from, 0).expect("the distance");
        driver
            .click_at(at, PointerButton::Primary, Modifiers::NONE, 2)
            .expect("the field");
        driver.key(Key::A, Modifiers::COMMAND).expect("all of it");
        driver.type_text(to).expect("typed");
    };
    type_over(&mut driver, "0.5 m", "0.6 m");
    press(&mut driver, Key::Enter, Modifiers::NONE);
    println!("typed: {:?}", watch(&mut driver, &|_, owed| !owed));
    assert!(driver.shows("0.6 m"), "{}", driver.dump());
    type_over(&mut driver, "0.6 m", "0.7 m");
    press(&mut driver, Key::Enter, Modifiers::NONE);
    println!("typed again: {:?}", watch(&mut driver, &|door, _| door));
    for _ in 0..2 {
        press(&mut driver, Key::Z, Modifiers::COMMAND);
    }
    println!("undone twice: {:?}", watch(&mut driver, &|_, owed| !owed));
    driver.settle().expect("settles");
    assert!(driver.shows("0.5 m"), "{}", driver.dump());
    assert_eq!(badge(&driver), stood, "what it said before");
}
