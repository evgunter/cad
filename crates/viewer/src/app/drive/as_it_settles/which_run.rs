//! **Which run a thing is read against**, where a run lands in part, is
//! replaced, or is stopped: through the whole app.
//!
//! Module kind: **driver** — tests of the app driver.

use super::*;
use crate::evalseam::{IndexDone, IndexRequest, IndexService, InlineIndexer};
use crate::session::Outstanding;
use crate::tools::ToolKind;

/// The inline index seam, which answers nothing while it is shut: a body
/// that takes long to tessellate.
#[derive(Default)]
struct Slow {
    inner: InlineIndexer,
    shut: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl IndexService for Slow {
    fn submit(&mut self, request: IndexRequest) {
        self.inner.submit(request);
    }
    fn poll(&mut self) -> Option<IndexDone> {
        if self.shut.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        self.inner.poll()
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
    fn builds(&self, run: crate::generation::Generation) -> bool {
        self.inner.builds(run)
    }
}

impl Bench {
    /// `doc` opened over a paced evaluator, and an index seam that can be shut.
    pub(super) fn reopened(
        &mut self,
        doc: Doc<ProfileProgram>,
    ) -> std::sync::Arc<std::sync::atomic::AtomicBool> {
        let paced = PacedEvaluator::default();
        let slow = Slow::default();
        let shut = std::sync::Arc::clone(&slow.shut);
        self.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(paced.clone()));
        self.driver.app.picks = crate::pickcache::PickCache::new(Box::new(slow));
        self.driver.app.document_replaced();
        self.paced = paced;
        shut
    }

    pub(super) fn ops(&mut self, ops: Vec<SessionOp>) {
        self.driver.app.perform_batch(ops);
    }
}

/// **After Cancel nothing is being checked, and the window says so.**
#[test]
fn a_cancelled_run_leaves_no_check_running() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(60);
    let session = bench.driver.session();
    assert!(!session.checking(), "nothing checks it");
    assert!(!bench.says(crate::frame::CHECKS_PENDING));
    let run = session.landed_run().expect("a run");
    assert!(run.unchecked().is_some_and(|why| why.contains("canceled")));
    bench.driver.settle().expect("settles");
}

/// **Cancel answers at once**, though the operation the run is in goes on:
/// the toolbar says that it is being canceled and offers no second Cancel,
/// and says so until the run has ended.
///
/// *Red if* a run told to stop reads as one that goes on.
#[test]
fn cancel_answers_before_the_operation_has_ended() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    let live = |bench: &Bench| {
        let mut runs = bench.driver.screen().iter();
        let button = runs.find(|run| run.text == "Cancel")?;
        button.visible().map(|at| at.center())
    };
    assert!(bench.says("evaluating…"), "the premise");
    let cancel = live(&bench).expect("the premise");
    bench.paced.keep_quiet(true);
    bench.press(cancel);
    for frame in 0..5 {
        bench.frames(1);
        let session = bench.driver.session();
        assert!(session.busy(), "the premise: the operation goes on");
        assert_eq!(session.outstanding(), Outstanding::Canceling, "{frame}");
        assert!(bench.says("canceling…"), "{frame}");
        assert!(
            !bench.says("evaluating…") && live(&bench).is_none(),
            "{frame}"
        );
    }
    bench.paced.keep_quiet(false);
    bench.frames(2);
    let session = bench.driver.session();
    assert_eq!(session.outstanding(), Outstanding::Canceled);
    assert!(!bench.says("canceling…"));
    // An edit after it is worked out as any is.
    bench.paced.hold(None);
    bench.heights(20.0);
    assert_eq!(
        bench.driver.session().outstanding(),
        Outstanding::Evaluating
    );
    bench.driver.settle().expect("settles");
    let session = bench.driver.session();
    assert_eq!(session.outstanding(), Outstanding::Current);
}

/// What the toolbar says of how far the run has come.
fn how_far(bench: &Bench) -> Option<String> {
    (bench.driver.screen().iter())
        .find(|run| run.visible().is_some() && run.text.contains(" done"))
        .map(|run| run.text.clone())
}

/// The nodes of the bench's document that a run has a result for.
fn nodes_run(bench: &Bench) -> usize {
    let doc = bench.driver.session().doc();
    (doc.ids().iter())
        .filter(|&&id| !matches!(doc.node(id), Some(Node::Space)))
        .count()
}

/// **The toolbar says how far the run has come, and names the node it is
/// in, once each has gone on for a glance**: beside Cancel, which stays where
/// it is, and until the run has ended or is told to stop.
///
/// *Red if* it is said at once, said of a node by another name than the
/// graph's, or moves the button.
#[test]
fn the_toolbar_says_how_far_the_run_has_come() {
    let mut bench = Bench::at_rest();
    assert_eq!(how_far(&bench), None);
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    let cancel = |bench: &Bench| {
        let mut runs = bench.driver.screen().iter();
        runs.find(|run| run.text == "Cancel")?.visible()
    };
    bench.frames(1);
    assert!(bench.says("evaluating…"), "the premise");
    let (at, mut said) = (cancel(&bench).expect("a button"), vec![how_far(&bench)]);
    for _ in 0..PAST_A_GLANCE {
        bench.frames(1);
        said.push(how_far(&bench));
        assert_eq!(cancel(&bench), Some(at), "the button stays");
    }
    assert!(said[..A_GLANCE].iter().all(Option::is_none), "{said:?}");
    let nodes = nodes_run(&bench);
    let name = crate::nodes::name_of(bench.driver.session().doc(), bench.cut);
    let whole = format!("{} of {nodes} features done, working out {name}", nodes - 1);
    assert_eq!(said.last(), Some(&Some(whole)));
    let button = at.center();
    bench.paced.keep_quiet(true);
    bench.press(button);
    bench.frames(1);
    assert!(bench.says("canceling…"), "the premise");
    assert_eq!(how_far(&bench), None);
    bench.paced.keep_quiet(false);
    bench.paced.hold(None);
    bench.frames(2);
    assert_eq!(how_far(&bench), None);
}

/// **How far a run has come is said while it cannot be shown**: the display
/// fit is busy, and no state of the run lands until it has answered.
///
/// *Red if* the toolbar reads the landed state alone.
#[test]
fn how_far_a_run_has_come_is_said_while_a_fit_is_busy() {
    let mut bench = Bench::at_rest();
    let fit = SlowFit::default();
    fit.shut.store(true, std::sync::atomic::Ordering::SeqCst);
    let tol = Tol::witness();
    // The bench's document names no product: a fit of another is busy as well.
    let (plate, _) = crate::scene::plate_with_hole(tol).expect("authors");
    let mut priced = DocSession::inline(plate, tol);
    priced.pump();
    let app = &mut bench.driver.app;
    app.fit = Box::new(fit);
    (app.fit).submit(priced.fit_request(app.delta).expect("a body to fit"));
    let landed = app.session.landed_generation();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.frames(PAST_A_GLANCE);
    let session = bench.driver.session();
    assert!(bench.driver.app.fit.busy(), "the premise");
    assert_eq!(session.landed_generation(), landed, "the premise");
    let (of, name) = (
        nodes_run(&bench),
        crate::nodes::name_of(session.doc(), bench.cut),
    );
    let whole = format!("{} of {of} features done, working out {name}", of - 1);
    assert_eq!(how_far(&bench), Some(whole));
}

/// **A node that has run for a glance is named as soon as the one named
/// before it ends**, and one that starts anew waits anew.
///
/// *Red if* only the node named is timed, or a node's time outlives its run.
#[test]
fn the_name_passes_to_the_node_that_ran_beside() {
    use crate::app::drawn::{GLANCE, Told};
    let (plate, two) = crate::scene::plate_with_hole(Tol::witness()).expect("authors");
    let one = plate.ids()[0];
    assert_ne!(one, two, "the premise");
    let run = crate::generation::Generation::FIRST;
    let mut telling = crate::app::drawn::Telling::default();
    let mut at =
        |glances: f64, running: &[RecipeNodeId]| telling.tells(run, running, glances * GLANCE);
    assert_eq!(at(0.0, &[one]), Told::Nothing { before: false });
    assert_eq!(at(0.5, &[one, two]), Told::Nothing { before: false });
    assert_eq!(at(1.25, &[one, two]), Told::Naming(one));
    assert_eq!(at(2.0, &[two]), Told::Naming(two));
    assert_eq!(at(2.5, &[two, one]), Told::Naming(two));
    assert_eq!(at(3.0, &[one]), Told::Count);
    assert_eq!(at(4.0, &[one]), Told::Naming(one));
}

/// **What stands after the words keeps its place**: while they get shorter,
/// and from the start of a run that follows one that was told of. A run that
/// follows one that was not has no room kept.
///
/// *Red if* the words' room is not kept, or is given up between two such runs.
#[test]
fn what_follows_how_far_a_run_has_come_keeps_its_place() {
    let mut bench = Bench::at_rest();
    let badge = |bench: &Bench| {
        let mut runs = bench.driver.screen().iter();
        let run = runs.find(|run| run.text.starts_with("checks"));
        run.and_then(|run| run.visible()).expect("a badge").left()
    };
    let edit = |bench: &mut Bench, mm| {
        bench.paced.hold(Some(bench.plate));
        bench.heights(mm);
        bench.frames(2);
        assert!(bench.says("evaluating…"), "the premise");
        assert_eq!(how_far(bench), None, "the premise");
        badge(bench)
    };
    let close = edit(&mut bench, 15.0);
    bench.frames(PAST_A_GLANCE);
    let (named, apart) = (how_far(&bench).expect("told"), badge(&bench));
    assert!(named.contains("working out") && apart > close, "{named}");
    bench.paced.hold(Some(bench.cut));
    bench.until_held();
    let count = how_far(&bench).expect("told");
    assert!(count.len() < named.len(), "the premise: {count}");
    assert_eq!(badge(&bench), apart, "the words got shorter");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(edit(&mut bench, 16.0), apart, "after one that was told of");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(edit(&mut bench, 17.0), close, "after one that was not");
}

/// **A quick run says nothing of how far it has come, nor does a drag of
/// them**, however long the drag.
///
/// *Red if* the wait is the worker's and not the run's.
#[test]
fn quick_runs_say_nothing_of_how_far_they_have_come() {
    let mut bench = Bench::at_rest();
    let mut seen = false;
    for step in 0..PAST_A_GLANCE {
        bench.paced.hold(Some(bench.cut));
        bench.heights(11.0 + step as f64);
        for frame in 0..A_GLANCE - 1 {
            bench.frames(1);
            let session = bench.driver.session();
            seen |= session.running() && session.newest_state().is_some();
            assert_eq!(how_far(&bench), None, "step {step}, frame {frame}");
        }
    }
    assert!(seen, "the premise: how far the runs had come was seen");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
}

/// **A long run of quick nodes counts them and names none**, and the count
/// only rises.
///
/// *Red if* each node's name is shown for a frame.
#[test]
fn quick_nodes_are_counted_and_not_named() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let steps = PacedEvaluator::by_steps();
    bench.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(steps));
    bench.driver.app.document_replaced();
    let mut said = Vec::new();
    while bench.driver.session().running() {
        bench.frames(1);
        said.extend(how_far(&bench));
    }
    let of = format!(" of {} features done", nodes_run(&bench));
    let counts: Vec<usize> = (said.iter())
        .map(|line| {
            let count = line.strip_suffix(&of);
            count.unwrap_or_else(|| panic!("a count alone: {line}"))
        })
        .map(|count| count.parse().expect("a number"))
        .collect();
    assert!(counts.is_sorted(), "{counts:?}");
    assert!(counts.first() < counts.last(), "{counts:?}");
}

/// **What is shown and hidden is as the document, the run and the toggles
/// have it, in every frame** ([`Bench::frames`] asks), while each of the three
/// changes: a hide and a show during a run, a node that the run comes to and
/// refuses, a cancel, a deletion and an undo.
///
/// *Red if* a kept view outlives what it was read of.
#[test]
fn what_is_hidden_follows_the_document_and_the_run() {
    let mut bench = Bench::at_rest();
    let toggle = |bench: &mut Bench, on| {
        let node = bench.block;
        bench.ops(vec![SessionOp::SetBodyOn { node, on }]);
        bench.frames(2);
        let shows = bench.driver.session().toggles().body_on(node);
        assert_eq!(shows, on, "the toggle reads as it was set");
    };
    toggle(&mut bench, false);
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    toggle(&mut bench, true);
    toggle(&mut bench, false);
    // A plate of no height is refused, and what reads it has no value.
    bench.paced.hold(None);
    bench.frames(6);
    bench.heights(0.0);
    bench.frames(6);
    let row = bench.row(bench.plate);
    assert!(
        matches!(row, RowStatus::Failed { .. }),
        "the premise: {row:?}"
    );
    bench.paced.hold(Some(bench.cut));
    bench.heights(20.0);
    bench.until_held();
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(4);
    bench.paced.hold(None);
    let node = bench.cut;
    bench.ops(vec![SessionOp::DeleteNode { node }]);
    bench.frames(6);
    bench.ops(vec![SessionOp::Undo]);
    bench.frames(6);
    toggle(&mut bench, true);
}

/// The inline fitter, which answers nothing while it is shut.
#[derive(Default)]
struct SlowFit {
    inner: crate::evalseam::InlineFitter,
    ready: std::collections::VecDeque<crate::evalseam::FitDone>,
    shut: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl crate::evalseam::FitService for SlowFit {
    fn submit(&mut self, request: crate::evalseam::FitRequest) {
        self.inner.submit(request);
        self.ready.extend(self.inner.poll());
    }
    fn poll(&mut self) -> Option<crate::evalseam::FitDone> {
        if self.shut.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        self.ready.pop_front()
    }
    fn busy(&self) -> bool {
        !self.ready.is_empty()
    }
}

/// **An edit that lands while the whole document is being priced leaves the
/// tolerance to be settled**: the price of the run before it is not used, and
/// the run after it is priced.
///
/// *Red if* a dropped price is the last one asked for.
#[test]
fn an_edit_while_the_whole_is_priced_does_not_lose_the_opening_tolerance() {
    let opened = |edited: bool| {
        let mut bench = Bench::at_rest();
        let doc = rings();
        let ring = (doc.ids().into_iter())
            .find(|&id| matches!(doc.node(id), Some(Node::Revolve { .. })))
            .expect("a ring");
        let fit = SlowFit::default();
        let shut = std::sync::Arc::clone(&fit.shut);
        let app = &mut bench.driver.app;
        app.session = DocSession::inline(doc, Tol::witness());
        app.picks = crate::pickcache::PickCache::new(Box::new(Asked::default()));
        app.fit = Box::new(fit);
        app.document_replaced();
        app.delta = crate::scene::DisplayTolerance::new(FINE).expect("a tolerance");
        shut.store(edited, std::sync::atomic::Ordering::SeqCst);
        bench.frames(3);
        if edited {
            assert!(bench.driver.app.fit.busy(), "the premise: it is priced");
            bench.ops(vec![SessionOp::SetSlot {
                node: ring,
                slot: SlotId::RevolveAngle,
                value: crate::props::SlotValue::Continuous(6.0),
            }]);
            bench.frames(3);
            shut.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        bench.frames(10);
        let app = &bench.driver.app;
        assert!(!app.fit.busy() && !app.derived.fit_delta, "settled");
        app.delta.get()
    };
    let (plain, edited) = (opened(false), opened(true));
    assert!(plain > FINE && edited > FINE, "{plain} {edited}");
}

/// **A cancel before the run has worked anything out leaves a picture.**
#[test]
fn a_cancel_at_once_leaves_the_older_picture() {
    let mut seen = Vec::new();
    for kind in ["paced", "inline", "thread"] {
        let mut bench = Bench::at_rest();
        let doc = bench.driver.session().doc().clone();
        let seam: Box<dyn crate::evalseam::EvalService> = match kind {
            "paced" => Box::new(bench.paced.clone()),
            "inline" => Box::new(crate::evalseam::InlineEvaluator::new()),
            _ => Box::new(crate::evalseam::ThreadEvaluator::new()),
        };
        if kind != "paced" {
            bench.driver.app.session = DocSession::new(doc, Tol::witness(), seam);
            bench.driver.app.picks = crate::pickcache::PickCache::inline();
            bench.driver.app.document_replaced();
            bench.driver.settle().expect("settles");
        }
        bench
            .paced
            .hold(bench.driver.session().doc().ids().first().copied());
        bench.heights(15.0);
        bench.ops(vec![SessionOp::CancelEvaluation]);
        for _ in 0..30 {
            bench.frames(1);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let index = bench
            .driver
            .app
            .drawn
            .index()
            .map(|i| (i.parts().len(), i.held().len()));
        seen.push((kind, index));
    }
    for (kind, index) in seen {
        assert!(
            index.is_some_and(|(parts, held)| parts + held > 0),
            "{kind}: a blank picture"
        );
    }
}

/// **A tool takes no input drawn in the place of a body that is worked out
/// and not drawn yet.**
#[test]
fn a_tool_refuses_an_input_until_the_body_is_drawn() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let shut = bench.reopened(doc);
    bench.paced.hold(Some(bench.cut));
    bench.until_held();
    bench.frames(2);
    shut.store(true, std::sync::atomic::Ordering::SeqCst);
    bench.paced.hold(None);
    bench.frames(PAST_A_GLANCE);
    assert!(
        !bench.driver.session().busy(),
        "the premise: the run is whole"
    );
    assert!(
        bench.drawn()[0].contains(&bench.inputs[0]),
        "the premise: the input is drawn"
    );
    bench.driver.app.tools.open(ToolKind::Shell);
    bench.frames(2);
    bench.click_at([0.005, 0.02, 0.01]);
    bench.frames(2);
    let took = bench
        .driver
        .app
        .tools
        .shell()
        .and_then(|t| t.faces.target());
    shut.store(false, std::sync::atomic::Ordering::SeqCst);
    bench.driver.settle().expect("settles");
    assert!(took.is_none(), "the uncut plate is taken: {took:?}");
}

/// **A tool opened on a selected stand-in does not take it.**
#[test]
fn a_tool_opened_on_a_selected_input_does_not_take_it() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let _ = bench.reopened(doc);
    bench.paced.hold(Some(bench.cut));
    bench.until_held();
    bench.click_at([0.005, 0.02, 0.01]);
    bench.frames(2);
    let selected = bench.driver.session().selection().clone();
    assert_eq!(selected.seat_node(), Some(bench.inputs[0]), "the premise");
    bench.driver.app.tools.open_on(ToolKind::Shell, &selected);
    bench.frames(3);
    let took = bench
        .driver
        .app
        .tools
        .shell()
        .and_then(|t| t.faces.target());
    assert!(took.is_none(), "the uncut plate is taken: {took:?}");
}

/// **The tolerance a document opens at is priced on the document that
/// stands**, where an edit overtakes the run that opens it.
#[test]
fn an_overtaken_whole_run_does_not_settle_the_opening_tolerance() {
    let open = |edit_while_it_runs: bool, [from, to]: [f64; 2]| {
        let mut bench = Bench::at_rest();
        let doc = turned(rings(), from);
        let ids: Vec<_> = doc.ids().into_iter().collect();
        let last = *ids.last().expect("nodes");
        let paced = PacedEvaluator::default();
        let asked = Asked::default();
        let app = &mut bench.driver.app;
        app.session = DocSession::new(doc, Tol::witness(), Box::new(paced.clone()));
        app.picks = crate::pickcache::PickCache::new(Box::new(asked.clone()));
        app.document_replaced();
        app.delta = crate::scene::DisplayTolerance::new(FINE).expect("a tolerance");
        bench.paced = paced;
        let edits: Vec<_> = (bench.driver.session().doc().ids().into_iter())
            .filter(|&id| {
                matches!(
                    bench.driver.session().doc().node(id),
                    Some(Node::Revolve { .. })
                )
            })
            .map(|node| SessionOp::SetSlot {
                node,
                slot: SlotId::RevolveAngle,
                value: crate::props::SlotValue::Continuous(to),
            })
            .collect();
        assert_eq!(edits.len(), 3);
        if edit_while_it_runs {
            bench.paced.hold(Some(last));
            bench.paced.finishes();
            bench.until_held();
            while bench.driver.app.fit.busy() {
                bench.frames(1);
            }
            bench.frames(2);
            bench.ops(edits);
            bench.frames(6);
            bench.paced.hold(None);
        } else {
            // Edited before anything of it is seen.
            bench.ops(edits);
        }
        for _ in 0..400 {
            bench.frames(1);
            if !bench.driver.app.session.busy()
                && !bench.driver.app.fit.busy()
                && !bench.driver.app.derived.fit_delta
            {
                break;
            }
        }
        bench.frames(3);
        bench.driver.app.delta.get()
    };
    let full = core::f64::consts::TAU;
    let ways = [[full, 1.0], [1.0, full]].map(|way| (open(false, way), open(true, way)));
    for (stands, overtaken) in ways {
        assert_eq!(stands.to_bits(), overtaken.to_bits());
    }
}

/// `doc`, each ring of it turned by `angle`.
fn turned(doc: Doc<ProfileProgram>, angle: f64) -> Doc<ProfileProgram> {
    let mut session = DocSession::inline(doc, Tol::witness());
    for node in session.doc().ids() {
        if matches!(session.doc().node(node), Some(Node::Revolve { .. })) {
            let made = session.perform(SessionOp::SetSlot {
                node,
                slot: SlotId::RevolveAngle,
                value: crate::props::SlotValue::Continuous(angle),
            });
            assert!(made.refusal.is_none());
        }
    }
    session.committed_doc().clone()
}

/// **A pick made on part of a run is read in that run** once a later one
/// replaced it: a face of a member that the last whole run has not.
#[test]
fn a_pick_on_a_new_member_is_read_as_that_member() {
    let mut bench = Bench::at_rest();
    let made = bench.driver.app.session.perform(SessionOp::AddPattern {
        input: bench.block.into(),
        count: 2,
        rule: crate::session::PatternRuleSpec::Linear {
            direction: crate::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
            spacing: len(0.03),
        },
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    let pattern = made.made.expect("a pattern");
    bench.driver.settle().expect("settles");
    // What is slow, after the pattern.
    let doc = bench.driver.session().doc().clone();
    let (doc, late) = block_of(&doc, [0.0, 0.1], [0.01, 0.01, 0.01]);
    let _ = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    let reach = bench.driver.session().doc().node_reach(pattern);
    let &[var] = reach.chain().expect("a family") else {
        panic!("one index")
    };
    let set = |node, mm: f64| SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(mm * 1e-3),
    };
    let count = SessionOp::SetVariable {
        var,
        value: crate::props::SlotValue::Count(4),
    };
    bench.ops(vec![count.clone()]);
    bench.driver.settle().expect("settles");
    bench.driver.click("Zoom to fit", 0).expect("framed");
    bench.driver.settle().expect("settles");
    bench.ops(vec![SessionOp::Undo]);
    bench.driver.settle().expect("settles");
    // The last whole run has two members. The recount is seen in part.
    bench.paced.hold(Some(late));
    bench.ops(vec![set(late, 12.0), count]);
    bench.until_held();
    let owed = |bench: &Bench, node| bench.driver.session().landed_run().unwrap().owed(node);
    assert!(
        owed(&bench, pattern).is_none() && owed(&bench, late).is_some(),
        "the premise"
    );
    bench.click_at([0.16, 0.01, 0.02]);
    bench.frames(2);
    let Selection::Face(face) = bench.driver.session().selection().clone() else {
        panic!(
            "a face: {:?}\n{}",
            bench.driver.session().selection(),
            bench.driver.dump()
        );
    };
    assert_eq!((face.node, face.body), (pattern, 3), "the premise");
    let ask = |a: &crate::session::FaceSelection, b: RecipeNodeId| SessionOp::AddAssertion {
        a: crate::session::AssertedSeat::Face(a.clone()),
        b: crate::session::AssertedSeat::Body(b.into()),
        claim: crate::session::AssertedClaim::Clearance(pncad::document::ClearanceBounds::AtLeast(
            len(0.005),
        )),
    };
    let authored = |bench: &mut Bench| {
        let op = ask(&face, bench.cut);
        let made = bench.driver.app.session.perform(op);
        let doc = bench.driver.session().committed_doc();
        let of = made.made.map(|n| {
            crate::nodes::said_in(
                doc,
                &pncad::document::sentence!(pncad::document::Speaker::of(doc).node(n)),
            )
        });
        let vars: Vec<_> = doc
            .ids()
            .into_iter()
            .next_back()
            .and_then(|n| doc.node(n).map(|n| n.operand_rows()))
            .into_iter()
            .flatten()
            .map(|(_, v)| format!("{:?}", doc.written_operand(v)))
            .collect();
        bench.ops(vec![SessionOp::Undo]);
        (made.refusal.map(|r| format!("{r:?}")), of, vars)
    };
    // An edit replaces that run, and the pattern is to be worked out again.
    bench.paced.hold(Some(pattern));
    bench.ops(vec![set(bench.height, 25.0)]);
    bench.until_held();
    assert!(owed(&bench, pattern).is_some(), "the premise");
    let meanwhile = authored(&mut bench);
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    let settled = authored(&mut bench);
    assert_eq!(meanwhile, settled);
}

/// **A profile is drawn on a flat face alone**, also where the form opens
/// while the face's body is being worked out.
#[test]
fn a_curved_face_is_not_latched_while_its_body_is_worked_out() {
    let mut bench = Bench::at_rest();
    let tol = Tol::witness();
    let doc = bench.driver.session().doc().clone();
    let disc = Node::Profile(ProfileProgram {
        loops: vec![
            pncad::document::LoopProgram::circle(0.02, 0.1, 0.02)
                .expect("a circle")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, disc) = inserted(&doc, disc, tol);
    let (doc, rod) = inserted(
        &doc,
        Node::Extrude {
            profile: disc.into(),
            slide: pncad::document::straight(),
            distance: len(0.03),
        },
        tol,
    );
    let _ = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    let run = bench.driver.session().evaluation().expect("a run");
    let index = bench.driver.index().expect("an index");
    let body = index
        .parts()
        .iter()
        .find(|p| {
            p.node() == rod
                || bench
                    .driver
                    .session()
                    .doc()
                    .ids()
                    .iter()
                    .rev()
                    .take(1)
                    .any(|n| *n == p.node())
        })
        .expect("the rod is drawn")
        .node();
    let face = pncad::select::all_faces(run, body)
        .into_iter()
        .map(|name| crate::session::FaceSelection {
            name,
            node: body,
            body: 0,
        })
        .find(|f| crate::onface::is_flat(f, run) == Some(false))
        .expect("a curved face");
    bench.ops(vec![SessionOp::Select(Selection::Face(face.clone()))]);
    bench.frames(2);
    bench.paced.hold(Some(body));
    bench.ops(vec![SessionOp::SetSlot {
        node: rod,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.035),
    }]);
    bench.until_held();
    bench.driver.app.tools.open(ToolKind::ProfileOnFace);
    bench.frames(2);
    let button = bench
        .driver
        .find("use the picked face", 0)
        .expect("the button");
    bench.press(button);
    bench.frames(2);
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    let held = bench
        .driver
        .app
        .tools
        .on_face()
        .and_then(|t| t.face())
        .is_some();
    bench.driver.click("New profile on a face", 0).ok();
    bench.driver.settle().expect("settles");
    assert!(!held, "a curved face is what the profile is drawn on");
}

/// **A cancel takes away no body that the edit did not touch**: the block
/// alone is edited, and is what runs when the run is stopped.
#[test]
fn a_cancel_keeps_the_bodies_that_the_edit_did_not_touch() {
    let mut bench = Bench::at_rest();
    bench.paced.finishes();
    bench.paced.hold(Some(bench.height));
    let edit = |bench: &Bench, mm: f64| SessionOp::SetSlot {
        node: bench.height,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(mm * 1e-3),
    };
    let op = edit(&bench, 15.0);
    bench.ops(vec![op]);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(PAST_A_GLANCE);
    let drawn = bench.drawn();
    assert!(
        drawn[0].contains(&bench.cut),
        "the cut that nobody touched is gone"
    );
}

/// **A requirement whose certifying nothing does says so.**
#[test]
fn a_cancelled_run_leaves_no_clearance_pending() {
    let mut bench = Bench::at_rest();
    let [_, cutter] = bench.inputs;
    let ask = SessionOp::AddAssertion {
        a: crate::session::AssertedSeat::Body(cutter.into()),
        b: crate::session::AssertedSeat::Body(bench.block.into()),
        claim: crate::session::AssertedClaim::Clearance(pncad::document::ClearanceBounds::AtLeast(
            len(0.005),
        )),
    };
    bench.ops(vec![ask]);
    bench.driver.settle().expect("settles");
    let doc = bench.driver.session().doc().clone();
    let asked = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Assertion(_))))
        .expect("asked");
    let (doc, late) = block_of(&doc, [0.0, 0.1], [0.01, 0.01, 0.01]);
    let _ = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    bench.paced.hold(Some(late));
    bench.heights(15.0);
    bench.ops(vec![SessionOp::SetSlot {
        node: late,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.015),
    }]);
    bench.until_held();
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(40);
    let row = (bench.driver.session().node_row(asked)).expect("a row");
    let judged = row.requirement().map(|r| r.judged());
    assert_ne!(
        judged,
        Some(crate::nodes::Judged::Pending),
        "nothing judges it"
    );
}

/// **Nothing that an edit does not reach is marked**: the block alone is
/// edited, and held back.
///
/// *Red if* the cut, which reads nothing of it, is drawn or said as a body
/// from before.
#[test]
fn what_an_edit_does_not_reach_is_never_marked() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.height));
    bench.ops(vec![SessionOp::SetSlot {
        node: bench.height,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.015),
    }]);
    for frame in 0..PAST_A_GLANCE {
        bench.frames(1);
        let waiting = bench.driver.app.drawn.waiting();
        let marked: BTreeSet<_> = waiting.keys().map(|&(node, _)| node).collect();
        assert!(
            marked.is_subset(&[bench.block].into()),
            "frame {frame}: {waiting:?}"
        );
    }
}

/// **A value typed at a draft whose last change is still worked out leaves
/// the draft's rows where they are**: the panel under the pointer does not
/// lose them and get them back.
///
/// *Red if* a draft changed since its run began has no proposal until the
/// run has what it reads.
#[test]
fn a_draft_changed_while_it_is_worked_out_keeps_its_rows() {
    let mut bench = Bench::at_rest();
    for at in ["Add", "New frame"] {
        bench.driver.click(at, 0).expect("clicked");
        bench.driver.settle().expect("settles");
    }
    let rows = |bench: &Bench| {
        let screen = bench.driver.screen();
        screen
            .iter()
            .filter(|run| run.text.starts_with("slide along"))
            .count()
    };
    assert_eq!(rows(&bench), 3, "the premise");
    let edited = bench.driver.app.tools.edited_node().expect("the frame");
    // While a run is part-way the draft is judged beside the store, so the
    // frame it moves is for the next run to work out.
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    // Nothing here waits for the app to settle, which it does not while the
    // run is held. The first field is the offset of a mate with nothing
    // picked, which changes no document.
    let modifiers = egui::Modifiers::NONE;
    for value in ["4 m", "5 m", "6 m"] {
        let field = (bench.driver.screen().iter())
            .filter(|run| run.visible().is_some())
            .find_map(|run| run.at("0 m"));
        let pos = field.unwrap_or_else(|| panic!("a field: {}", bench.driver.dump()));
        bench.driver.step(vec![egui::Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            let button = egui::PointerButton::Primary;
            bench.driver.step(vec![egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers,
            }]);
        }
        bench.driver.step(vec![egui::Event::Text(value.to_owned())]);
        bench.driver.step(vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }]);
        if value != "4 m" {
            bench.until_held();
            let run = bench.driver.session().landed_run().expect("a run");
            assert!(run.owed(edited).is_some(), "the premise");
        }
        let shown = (rows(&bench), bench.says(value));
        assert_eq!(shown, (3, true), "{value}: {}", bench.driver.dump());
    }
}

/// **An act tried on the first part of a run is pressed for nothing after the
/// last**: both are of one document. The act has a placed plate copy its
/// rounded one, and the copy and the cut that reads it are worked out for it.
///
/// *Red if* a later part of a run lets go of what was tried on an earlier.
#[test]
fn an_act_tried_on_part_of_a_run_is_pressed_for_nothing_after_its_last() {
    let mut bench = Bench::at_rest();
    let [placed, _] = bench.inputs;
    let session = &mut bench.driver.app.session;
    let mut round = |target: RecipeNodeId, at: usize| {
        let ev = session.evaluation().expect("landed");
        let lateral = |name: &pncad::prelude::StableName| {
            matches!(
                name.path.as_slice(),
                [pncad::select::RoleSeg::LateralEdge(_)]
            )
        };
        let mut edges = pncad::select::all_edges(ev, target);
        edges.retain(lateral);
        let made = session.perform(SessionOp::AddFillet {
            target,
            radius: len(0.001),
            selection: vec![edges[at].clone()],
        });
        assert!(made.refusal.is_none(), "{:?}", made.refusal);
        made.made.expect("a fillet")
    };
    let _ = round(placed, 0);
    let onto = round(bench.plate, 1);
    let doc = session.committed_doc().clone();
    let (doc, late) = block_of(&doc, [0.0, 0.1], [0.01, 0.01, 0.01]);
    let source = doc.copied_read(placed).expect("its source");
    let begun = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let log = std::sync::Arc::clone(&begun);
    let begun = || std::mem::take(&mut *begun.lock().expect("unpoisoned"));
    let _ = bench.reopened(doc.clone());
    bench.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(bench.paced.clone()))
        .with_kept(pncad::document::KeptResults::rehearsing(move |node| {
            log.lock().expect("unpoisoned").push(node);
        }));
    bench.driver.app.document_replaced();
    bench.driver.settle().expect("settles");

    bench.paced.hold(Some(late));
    bench.ops(vec![SessionOp::SetSlot {
        node: late,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.012),
    }]);
    bench.until_held();
    let run = bench.driver.session().landed_run().expect("a run");
    assert!(run.owed(late).is_some(), "the premise: it is part of a run");
    begun();
    let act = SessionOp::RepointPlacements {
        source,
        onto: onto.into(),
    };
    let refused = bench.driver.session().creation_refusal(&act);
    assert!(refused.is_none(), "{refused:?}");
    let tried = begun();
    for node in [placed, bench.cut] {
        assert!(tried.contains(&node), "the premise: {tried:?}");
    }

    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    begun();
    let pressed = bench.driver.app.session.perform(act);
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    let again = begun();
    // The fillet's own pick moves with the act; these read none.
    for node in [placed, bench.cut] {
        assert!(!again.contains(&node), "worked out at the press: {again:?}");
    }
    bench.driver.settle().expect("settles");
    let ran = bench.driver.session().evaluation().expect("landed");
    assert!(
        ran.recomputed <= 1,
        "the fillet at most: {}",
        ran.recomputed
    );
}

/// **The recipe graph is built once for each landing**, a part of a run or the
/// whole: not in a frame of a window at rest, nor for a pointer
/// that goes over it.
///
/// *Red if* the kept graph's key holds what changes in every frame.
#[test]
fn the_graph_is_built_once_for_each_landing() {
    let mut bench = Bench::at_rest();
    let built = || crate::graph::BUILT.with(std::cell::Cell::get);
    let at_rest = built();
    for step in 0..20 {
        let along = step as f32 / 20.0;
        let pos = egui::pos2(1280.0 * along, 800.0 * along);
        bench.driver.step(vec![egui::Event::PointerMoved(pos)]);
    }
    assert_eq!(built(), at_rest, "nothing landed");

    let state = |bench: &Bench| {
        let session = bench.driver.session();
        session.landed_run().expect("a run").state().0
    };
    let mut states = vec![state(&bench)];
    for step in 0..12 {
        bench.heights(11.0 + f64::from(step));
        for _ in 0..3 {
            bench.driver.step(Vec::new());
            let now = state(&bench);
            if states.last() != Some(&now) {
                states.push(now);
            }
        }
    }
    let landed = states.len() - 1;
    assert!(landed >= 12, "the premise: {landed}");
    assert_eq!(built() - at_rest, landed);
}

/// The profile-on-a-face form open on the block's top, and the wall of the
/// block that the camera sees, picked and not traced yet.
fn drawing_on_the_block() -> (Bench, crate::session::FaceSelection) {
    let mut bench = Bench::at_rest();
    bench.driver.app.tools.open(ToolKind::ProfileOnFace);
    bench.driver.settle().expect("settles");
    let mut picked = |at| {
        bench.click_at(at);
        bench.driver.settle().expect("settles");
        match bench.driver.session().selection() {
            Selection::Face(face) => face.clone(),
            other => panic!("the premise: a face is picked: {other:?}"),
        }
    };
    let _top = picked([0.07, 0.01, 0.02]);
    let wall = picked([0.07, 0.0, 0.01]);
    (bench, wall)
}

/// `wall` taken as the face to trace.
fn trace(bench: &mut Bench, wall: &crate::session::FaceSelection) {
    let doc = bench.driver.session().doc().clone();
    let tool = bench.driver.app.tools.on_face_mut().expect("open");
    tool.latch_trace(wall, &doc);
}

/// **A face first traced while the run goes on has no trace to size a profile
/// by: the button is grey and says that the last change is not evaluated yet**,
/// until the run is whole.
///
/// *Red if* the button takes the press, which adds a profile as large as if
/// nothing were drawn.
#[test]
fn a_profile_waits_for_a_trace_that_the_run_has_not_read() {
    const BUTTON: &str = "New profile on a face";
    let (mut bench, wall) = drawing_on_the_block();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    trace(&mut bench, &wall);
    bench.frames(3);
    let before = bench.driver.session().committed_doc().clone();
    let waits = crate::nodes::Waits::RUN;
    assert!(
        bench.says(&format!("the trace: {waits}")),
        "{}",
        bench.driver.dump()
    );
    let _refused = bench.driver.click(BUTTON, 0);
    bench.frames(3);
    assert!(
        *bench.driver.session().committed_doc() == before,
        "it is grey"
    );

    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(!bench.says(waits), "{}", bench.driver.dump());
    bench.driver.click(BUTTON, 0).expect("live");
    bench.driver.settle().expect("settles");
    assert!(
        *bench.driver.session().committed_doc() != before,
        "it adds one"
    );
}

/// **The trace a profile on a face starts from is shown, and is what the
/// profile is as large as, while the document's run goes on**, and it is read
/// again once that is whole.
///
/// *Red if* the trace is read again off a part of the run, which answers for
/// no name: its points go, and the profile added then is as large as if
/// nothing were drawn.
#[test]
fn a_trace_is_kept_while_the_run_goes_on() {
    let (mut bench, wall) = drawing_on_the_block();
    trace(&mut bench, &wall);
    bench.driver.settle().expect("settles");
    let points = |bench: &Bench| {
        let shown = bench.driver.app.drafts.trace_shown.as_ref().expect("read");
        (shown.read.as_ref()).map_or_else(|why| Err(why.to_string()), |it| Ok(it.marks.marks.len()))
    };
    let profile = |bench: &Bench| {
        let app = &bench.driver.app;
        let tool = app.tools.on_face().expect("open");
        let op = app.drafts.on_face_op(tool, app.session.notation());
        format!("{:?}", op.expect("an op"))
    };
    let (at_rest, starts) = (points(&bench), profile(&bench));
    assert!(
        at_rest.as_ref().is_ok_and(|&n| n > 0),
        "the premise: {at_rest:?}"
    );

    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    assert!(
        bench.driver.session().waits_for(bench.cut).is_some(),
        "the premise: part of the run has landed"
    );
    assert_eq!(points(&bench), at_rest);
    assert_eq!(profile(&bench), starts);

    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(points(&bench).is_ok_and(|n| n > 0));
}
