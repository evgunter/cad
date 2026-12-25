//! Review of PR 11044: which acts a trial serves at the press, what else a
//! window tries beside them, and whether the window's own thread waits for
//! a trial.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::common;
use editor_core::Rehearsal;
use pncad::document::{
    CancelToken, CarriedAssertion, Doc, DocEdit, EvalOptions, KeptResults, Node, Operand,
    RecipeNodeId, RunOf, RunWatch, SlotId, evaluate_kept,
};
use pncad::geom_core::Tol;
use viewer::evalseam::{EvalRequest, EvalSeen, EvalService, InlineEvaluator};
use viewer::props::SlotValue;
use viewer::recourse::{Answers, Found};
use viewer::session::{BooleanSpec, DocSession, PlaceTarget, SessionOp};

/// `op` tried as its control tries it, then pressed: how many nodes the run
/// after the press worked out, and how many the document has.
fn tried_then_pressed(session: &mut DocSession, op: &SessionOp) -> (Found, usize) {
    session.pump();
    let found = session.tried_out(|session| session.clears(Answers::Probe, op));
    let pressed = session.perform(op.clone());
    assert!(pressed.refusal.is_none(), "{op:?}: {:?}", pressed.refusal);
    session.pump();
    (found, session.evaluation().expect("landed").recomputed)
}

fn boxes(tag: &str) -> (DocSession, [RecipeNodeId; 2]) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let plate = common::xy_box_in(&mut session, [0.03, 0.03, 0.01]);
    let bolt = common::xy_box_in(&mut session, [0.005, 0.005, 0.02]);
    session.pump();
    (session, [plate, bolt])
}

/// **Every act that is tried is pressed for nothing**, and not the product's
/// alone, whose one staging function (`Bench::staged`) is the press's too:
/// the others' presses are written by functions of their own.
#[test]
fn each_act_that_is_tried_is_pressed_for_nothing() {
    let mut made = Vec::new();
    let mut say =
        |what: &str, (found, ran): (Found, usize)| made.push((what.to_owned(), found, ran));

    let (mut session, [plate, _]) = boxes("r11044-product");
    let add = SessionOp::AddToProduct {
        node: plate,
        body: None,
    };
    say("add", tried_then_pressed(&mut session, &add));
    let node = session
        .committed_doc()
        .placements_of(plate)
        .first()
        .copied()
        .unwrap_or(plate);
    let out = SessionOp::TakeFromProduct { node, body: None };
    say("out", tried_then_pressed(&mut session, &out));

    let (mut session, [_, bolt]) = boxes("r11044-space");
    let copy = common::moved_to(&mut session, bolt, [0.05, 0.0, 0.0]);
    session.pump();
    if session.committed_doc().node_space(copy) != Some(pncad::document::VarId::WORLD) {
        common::into_space(&mut session, copy, pncad::document::VarId::WORLD);
    }
    let own = SessionOp::IntoOwnSpace { placement: copy };
    say("own space", tried_then_pressed(&mut session, &own));

    let tol = Tol::witness();
    let (doc, profile, _) = common::parametric_plate(tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let var = common::thickness_var(session.committed_doc());
    let value = SlotValue::Continuous(0.012);
    say(
        "variable",
        tried_then_pressed(&mut session, &SessionOp::SetVariable { var, value }),
    );
    let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
        panic!("a profile")
    };
    let base = viewer::sketch::written_program(session.committed_doc(), program);
    let steps = SessionOp::EditSteps {
        node: profile,
        ids: vec![vec![None]],
        base,
        loops: vec![common::rectangle_at([0.0, 0.0], 0.05, 0.03)],
    };
    say("steps", tried_then_pressed(&mut session, &steps));

    let (mut session, _, recount) = crate::offers::miscounted();
    say(
        "recount",
        tried_then_pressed(&mut session, &SessionOp::Recount { recount }),
    );

    // The count undone, and its assertion: the finding offers that again.
    let (mut session, _, _) = crate::offers::miscounted();
    for _ in 0..2 {
        let undone = session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        session.pump();
    }
    let report = session.checks().expect("checked");
    let quieting = (report.findings.iter())
        .find_map(|finding| match finding.carried_assertion()? {
            CarriedAssertion::Claim(claim) => Some(claim.clone()),
            _ => None,
        })
        .expect("the union carries one");
    say(
        "assertion",
        tried_then_pressed(&mut session, &SessionOp::AssertQuieting { quieting }),
    );

    // A bolt on a plate that the product holds: one press takes the plate's
    // copy over with the two as one body.
    let (mut session, plate, bolt) = crate::product_group::plate_and_bolt("r11044-takeover");
    let _ = crate::product_group::another_in_product(&mut session, plate);
    let bolt = crate::product_group::rested(&mut session, plate, bolt);
    let add = SessionOp::AddToProduct {
        node: bolt,
        body: None,
    };
    say("takeover", tried_then_pressed(&mut session, &add));

    eprintln!("{made:#?}");
    let again: Vec<_> = made.iter().filter(|(_, _, ran)| *ran > 0).collect();
    assert!(again.is_empty(), "worked out again: {again:?}");
}

/// The inline seam, which hands out the store that the session's runs share.
struct Handing {
    inner: InlineEvaluator,
    kept: Arc<Mutex<Option<KeptResults<f64>>>>,
}

impl EvalService for Handing {
    fn submit(&mut self, request: EvalRequest) {
        *self.kept.lock().expect("one thread") = Some(request.kept.0.clone());
        self.inner.submit(request);
    }
    fn cancel(&mut self) {
        self.inner.cancel();
    }
    fn poll(&mut self) -> Option<EvalSeen> {
        self.inner.poll()
    }
    fn busy(&self) -> bool {
        self.inner.busy()
    }
}

/// A plate with a bolt's copy cut out of it, in one space: the session, its
/// store, the plate, the copy and the cut.
fn cut() -> (DocSession, KeptResults<f64>, [RecipeNodeId; 3]) {
    let tol = Tol::witness();
    let kept = Arc::new(Mutex::new(None));
    let seam = Handing {
        inner: InlineEvaluator::new(),
        kept: Arc::clone(&kept),
    };
    let doc = Doc::empty_derived("r11044-cut", tol);
    let mut session = DocSession::new(doc, tol, Box::new(seam));
    session.pump();
    let plate = common::xy_box_in(&mut session, [0.03, 0.03, 0.01]);
    let bolt = common::xy_box_in(&mut session, [0.005, 0.005, 0.02]);
    session.pump();
    let space = session.committed_doc().node_space(plate).expect("a space");
    let copy = common::moved_in_space(&mut session, bolt, [0.01, 0.01, -0.005], space);
    session.pump();
    let op = common::named(
        &session,
        BooleanSpec::Subtract {
            from: Operand::Node(plate).into(),
            tool: vec![Operand::Node(copy).into()],
        },
    );
    let cut = common::session_insert(&mut session, op);
    session.pump();
    let kept = kept.lock().expect("one thread").clone().expect("a run");
    (session, kept, [plate, copy, cut])
}

/// Options whose operation of `at` says that it started, and waits.
fn holding(at: RecipeNodeId) -> (EvalOptions, Receiver<()>, Sender<()>) {
    let (begins, began) = channel();
    let (let_go, go) = channel::<()>();
    let seat = Mutex::new((begins, go));
    let before = move |id| {
        if id == at {
            let (begins, go) = &*seat.lock().expect("one at a time");
            let _ = begins.send(());
            let _ = go.recv();
        }
    };
    let opts = EvalOptions {
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(before)),
        }),
        ..EvalOptions::default()
    };
    (opts, began, let_go)
}

/// How long a press takes that the window judges on its own thread (a copy
/// moved, which the cut reads), while another act's trial is in its cut for
/// `held`.
fn pressed_beside_a_trial(held: Duration) -> Duration {
    let (mut session, kept, [plate, copy, cut]) = cut();
    let doc = session.committed_doc().clone();
    let thicker = DocEdit::SetParam {
        node: plate,
        slot: SlotId::Distance,
        value: common::len(0.012).into(),
        fresh: Vec::new(),
    };
    let tried = pncad::document::apply(&doc, &thicker, Tol::witness())
        .expect("a depth")
        .doc;
    let (opts, began, let_go) = holding(cut);
    let base = viewer::placement::PlacementEditor::edit(&doc, copy)
        .expect("a placement's editor")
        .door()
        .expect("the editor is on the placement")
        .base
        .clone();
    let press = SessionOp::SetBundle {
        placement: copy,
        base,
        target: PlaceTarget::NewSpace,
        constraints: pncad::document::stand().bundle(),
    };
    // Moved within its space.
    let press = match press {
        SessionOp::SetBundle {
            placement, base, ..
        } => {
            let space = doc.node_space(placement).expect("a space");
            SessionOp::SetBundle {
                placement,
                base,
                target: PlaceTarget::space(space),
                constraints: pncad::document::stand().bundle(),
            }
        }
        other => other,
    };
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let watch = RunWatch::new();
            let over = (&kept, RunOf::Trial);
            let token = CancelToken::new();
            let _ = evaluate_kept(&tried, over, &token, &opts, &watch, Tol::witness());
        });
        began
            .recv_timeout(Duration::from_secs(60))
            .expect("the trial comes to the cut");
        scope.spawn(move || {
            std::thread::sleep(held);
            let _ = let_go.send(());
        });
        let start = Instant::now();
        let done = session.perform(press);
        let took = start.elapsed();
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        took
    })
}

/// **The window waits for no trial**: a press that is judged on the window's
/// own thread starts its operation at once, though another act's trial is in
/// an older version of it. Red if the two take turns.
#[test]
fn a_press_judged_in_the_window_waits_for_no_other_acts_trial() {
    let held = Duration::from_secs(3);
    let took = pressed_beside_a_trial(held);
    eprintln!("the press took {took:?} beside a trial held for {held:?}");
    assert!(took < held / 2, "the window stood still for {took:?}");
}

/// **What the window tries for a draft takes no place from the acts that it
/// offers.** Four drafts of a placement are judged, as dragging a value does,
/// and then an act that was tried is pressed.
#[test]
fn drafts_judged_meanwhile_leave_the_offered_acts_tried() {
    let (mut session, _, [plate, copy, _]) = cut();
    let add = SessionOp::AddToProduct {
        node: plate,
        body: None,
    };
    session.tried_out(|session| session.clears(Answers::Probe, &add));
    for at in 1..=4 {
        let mut draft = viewer::placement::PlacementEditor::edit(session.committed_doc(), copy)
            .expect("a placement's editor");
        let by = common::slides([0.01 + 0.001 * f64::from(at), 0.01, -0.005]);
        for (coord, by) in by {
            draft.type_value(coord, by);
        }
        let (doc, ev) = session.landed_pair().expect("landed");
        let offered = draft.offer(doc, ev, session.tol(), |op| session.bundle_door(op));
        assert!(offered.is_some(), "the draft is judged, and stands");
    }
    let pressed = session.perform(add);
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    session.pump();
    assert_eq!(session.evaluation().expect("landed").recomputed, 0);
}

/// **A hundred acts tried and none pressed hold what four made**, over the
/// session's own store, and the next edit's run lets go of them.
#[test]
fn a_hundred_tried_acts_hold_what_four_made() {
    let (mut session, kept, [plate, ..]) = cut();
    let held = || -> usize {
        let said = format!("{kept:?}");
        let digits: String = said.chars().filter(char::is_ascii_digit).collect();
        digits.parse().expect("KeptResults { held: n, .. }")
    };
    let var = (session.committed_doc().slot(plate, SlotId::Distance)).expect("a depth");
    let deep = |at: i32| SessionOp::SetVariable {
        var,
        value: SlotValue::Continuous(0.012 + 1e-5 * f64::from(at)),
    };
    let mut counts = vec![held()];
    for at in 0..100 {
        session.tried_out(|session| session.clears(Answers::Probe, &deep(at)));
        counts.push(held());
    }
    let nodes = session.committed_doc().ids().len();
    session.perform(deep(1000));
    session.pump();
    let after = held();
    eprintln!("{nodes} nodes; held {counts:?}, then {after} after an edit");
    let most = counts.iter().max().expect("counted");
    assert!(*most <= counts[0] + 4 * nodes, "{most}");
    assert_eq!(counts[5], counts[100], "it does not grow");
    assert!(after <= counts[0] + 2 * nodes, "{after}");
}

/// The real window over bodies that nothing uses.
#[cfg(feature = "app")]
mod driven {
    use super::*;
    use viewer::app::drive::Driver;

    /// **Whichever act a window offers is pressed for nothing**, the first
    /// that it tried too: eight blocks that nothing uses beside the product's, each offered to the
    /// product in the Checks window. Red if the window tries more acts than
    /// the store keeps trials of.
    #[test]
    fn the_first_of_many_offered_acts_is_pressed_for_nothing() {
        let tol = Tol::witness();
        let mut doc = Doc::empty_derived("r11044-many", tol);
        let mut blocks = Vec::new();
        for at in 0..9 {
            let block = viewer::test_support::rectangle([0.05 * f64::from(at), 0.0], 0.02, 0.02);
            let (with, profile) = common::inserted(&doc, block, tol);
            let extrude = Node::Extrude {
                profile: Operand::Node(profile),
                distance: common::len(0.01),
                slide: pncad::document::straight(),
            };
            let (with, block) = common::inserted(&with, extrude, tol);
            blocks.push(block);
            doc = with;
        }
        let (doc, _) = common::placed(&doc, blocks[0], tol);
        let prefs = common::tempdir("r11044-many").join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        let badge = (d.screen().iter())
            .find(|landed| landed.text.starts_with("checks: "))
            .expect("the badge")
            .text
            .clone();
        d.click(&badge, 0).expect("the badge opens the window");
        d.settle().expect("settles");
        let offered: Vec<String> = (d.screen().iter())
            .filter(|landed| landed.text.contains("to the product"))
            .map(|landed| landed.text.clone())
            .collect();
        eprintln!("{offered:#?}");
        let first = offered.first().expect("an offer").clone();
        d.click(&first, 0).expect("the first is pressed");
        d.settle().expect("settles");
        let ran = d.session().evaluation().expect("landed").recomputed;
        assert_eq!(ran, 0, "worked out again at the press");
    }
}
