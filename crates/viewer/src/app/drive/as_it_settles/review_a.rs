//! **Review probes of PR 10950 (A)**: which run and which document a thing
//! is read against, through the whole app.
//!
//! Module kind: **driver** — tests of the app driver.

use super::*;
use crate::evalseam::{IndexDone, IndexRequest, IndexService, InlineIndexer};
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
    fn reopened(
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

    fn top(&self, node: RecipeNodeId) -> Option<f64> {
        let index = self.driver.app.drawn.index()?;
        let body = (index.parts().iter().chain(index.held())).find(|p| p.node() == node)?;
        let heights = body.mesh().positions.iter().map(|at| at.z);
        Some((heights.fold(0.0, f64::max) * 1e3).round())
    }

    fn ops(&mut self, ops: Vec<SessionOp>) {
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
    println!(
        "outstanding {:?} checker {} says_pending {}",
        bench.driver.session().outstanding(),
        bench.driver.session().checking(),
        bench.says(crate::frame::CHECKS_PENDING)
    );
    println!("{}", bench.driver.dump());
    println!("settle {:?}", bench.driver.settle());
    assert!(!bench.driver.session().checking(), "nothing checks it");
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
            _ => Box::new(crate::evalseam::ThreadEvaluator::spawn().expect("spawns")),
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
        let before = bench.drawn();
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
        println!(
            "{kind}: before {before:?} now {index:?} {:?} part {} older {}",
            bench.driver.session().outstanding(),
            bench.says("showing what was worked out"),
            bench.says("showing an older result")
        );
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
    let took = bench.driver.app.tools.shell().and_then(|t| t.target());
    println!(
        "took {took:?}; says {}",
        bench.says("still being worked out")
    );
    shut.store(false, std::sync::atomic::Ordering::SeqCst);
    bench.driver.settle().expect("settles");
    println!(
        "later {:?}",
        bench.driver.app.tools.shell().and_then(|t| t.target())
    );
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
    let took = bench.driver.app.tools.shell().and_then(|t| t.target());
    println!("{}", bench.driver.dump());
    assert!(took.is_none(), "the uncut plate is taken: {took:?}");
}

/// **An undo draws nothing of the step it went back from.**
#[test]
fn an_undo_holds_no_body_of_the_step_undone() {
    let mut bench = Bench::at_rest();
    bench.heights(15.0);
    bench.driver.settle().expect("settles");
    bench.paced.hold(Some(bench.cut));
    bench.ops(vec![SessionOp::Undo]);
    bench.until_held();
    let (top, held) = (bench.top(bench.cut), bench.drawn()[1].clone());
    println!("the cut is {top:?} high, held {held:?}");
    bench.frames(PAST_A_GLANCE);
    println!("{}", bench.driver.dump());
    assert_ne!(top, Some(15.0), "the step undone is drawn");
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
            for _ in 0..6 {
                bench.frames(1);
                let run = bench.driver.session().landed_run().cloned();
                println!(
                    "overtaken {:?} whole {:?} owed fit {}",
                    run.as_ref().map(|r| r.overtaken()),
                    run.as_ref().map(|r| r.is_whole()),
                    bench.driver.app.derived.fit_delta
                );
            }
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
    println!("{ways:?}");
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
            pncad::document::sentence!(pncad::document::Speaker::of(doc).node(n)).to_string()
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
    println!("meanwhile {meanwhile:?}\nsettled   {settled:?}");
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
        loops: vec![pncad::document::LoopProgram::circle(0.02, 0.1, 0.02).expect("a circle")],
        ids: Vec::new(),
        on: None,
    });
    let (doc, disc) = inserted(&doc, disc, tol);
    let (doc, rod) = inserted(
        &doc,
        Node::Extrude {
            profile: disc.into(),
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
        .find(|f| !crate::onface::is_flat(f, run))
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
    let run = bench.driver.session().evaluation().expect("a run");
    let flat = crate::onface::is_flat(&face, run);
    println!("flat meanwhile: {flat}");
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
    let before = bench.driver.session().doc().ids().len();
    bench.driver.click("New profile on a face", 0).ok();
    bench.driver.settle().expect("settles");
    println!(
        "held {held}, nodes {before} then {}\n{}",
        bench.driver.session().doc().ids().len(),
        bench.driver.dump()
    );
    assert!(!held, "a curved face is what the profile is drawn on");
}

/// What an idle frame spends on the document.
#[test]
fn an_idle_pump_copies_no_document() {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("many", tol);
    for i in 0..300 {
        doc = block_of(&doc, [0.03 * f64::from(i), 0.0], [0.02, 0.02, 0.02]).0;
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let t = std::time::Instant::now();
    for _ in 0..20 {
        session.pump();
    }
    let pump = t.elapsed() / 20;
    let t = std::time::Instant::now();
    for _ in 0..20 {
        std::hint::black_box(session.doc().clone());
    }
    println!(
        "an idle pump {pump:?}, a copy of the document {:?}",
        t.elapsed() / 20
    );
}

/// **A cancel takes away no body that the edit did not touch**: the block
/// alone is edited, and is what runs when the run is stopped.
#[test]
fn a_cancel_keeps_the_bodies_that_the_edit_did_not_touch() {
    let mut bench = Bench::at_rest();
    picture(&bench, "1-at-rest");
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
    picture(&bench, "2-running");
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(PAST_A_GLANCE);
    let drawn = bench.drawn();
    picture(&bench, "3-cancelled");
    // The next edit holds no last body of the cut.
    bench.paced.hold(Some(bench.cut));
    bench.heights(12.0);
    bench.until_held();
    let next = bench.drawn();
    picture(&bench, "4-next-edit");
    let names = |set: &BTreeSet<RecipeNodeId>| {
        let all = [
            ("height", bench.height),
            ("block", bench.block),
            ("plate", bench.plate),
            ("plate there", bench.inputs[0]),
            ("cutter there", bench.inputs[1]),
            ("cutter", bench.cutter),
            ("cut", bench.cut),
        ];
        set.iter()
            .map(|n| all.iter().find(|a| a.1 == *n).map_or("?", |a| a.0))
            .collect::<Vec<_>>()
    };
    println!(
        "cancelled {:?} {:?}; next edit {:?} {:?}",
        names(&drawn[0]),
        names(&drawn[1]),
        names(&next[0]),
        names(&next[1])
    );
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
    bench.until_held();
    bench.ops(vec![SessionOp::CancelEvaluation]);
    bench.frames(40);
    let row = bench.driver.session().node_row(asked).expect("a row");
    let judged = row.requirement().map(|r| r.judged());
    println!(
        "{:?} judged {judged:?} certifying {}",
        row.status,
        bench.driver.session().certifying()
    );
    assert_ne!(
        judged,
        Some(crate::nodes::Judged::Pending),
        "nothing judges it"
    );
}

/// The window as it is painted, to look at, where a folder is named.
fn picture(bench: &Bench, name: &str) {
    let Some(folder) = std::env::var_os("REVIEW_PICTURES") else {
        return;
    };
    let (device, queue) = pollster::block_on(super::super::picture_device()).expect("a device");
    let picture = bench.driver.picture(&device, &queue).expect("a picture");
    let mut out = format!("P6 {} {} 255\n", picture.size[0], picture.size[1]).into_bytes();
    out.extend(picture.rgba.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
    std::fs::write(
        std::path::Path::new(&folder).join(format!("{name}.ppm")),
        out,
    )
    .expect("writes");
}
