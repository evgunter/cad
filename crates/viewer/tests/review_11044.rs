//! Review of PR 11044: which acts a trial serves at the press, what else a
//! window tries beside them and how long that is held, and whether the
//! window's own thread waits for a trial.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
#![allow(clippy::result_large_err)]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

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

/// **An act's trial and its press mint alike**, so a trial of it would serve
/// the press: ids and keys, by act. The product's acts are staged by one
/// function (`Bench::staged`); the others' presses are written by functions of
/// their own. Which of them a window does try is not said here
/// (`crates/viewer/README.md`, "An offered act has been tried").
#[test]
fn an_acts_trial_and_its_press_mint_alike() {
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
        loops: vec![common::rectangle_at([0.0, 0.0], 0.05, 0.03).into()],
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

/// Longer than anything here takes.
const LONG: Duration = Duration::from_secs(20);

/// Options whose first operation of `at` says that it started, and waits.
fn holding(at: RecipeNodeId) -> (EvalOptions, Receiver<()>, Sender<()>) {
    let (begins, began) = channel();
    let (let_go, go) = channel::<()>();
    let seat = Mutex::new(Some((begins, go)));
    let before = move |id| {
        if id == at
            && let Some((begins, go)) = seat.lock().expect("one at a time").take()
        {
            let _ = begins.send(());
            // Past it the run goes on, and the other end finds this one gone.
            let _ = go.recv_timeout(LONG);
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

/// **The window waits for no other act's trial**: a press that is judged on
/// the window's own thread (a copy moved, which the cut reads) starts its cut
/// at once, though another act's trial is in an older version of it. Red (it
/// goes on once the trial is let go) if the two take turns.
#[test]
fn a_press_judged_in_the_window_waits_for_no_other_acts_trial() {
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
        target: PlaceTarget::space(doc.node_space(copy).expect("a space")),
        constraints: pncad::document::stand().bundle(),
    };
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let watch = RunWatch::new();
            let over = (&kept, RunOf::Trial);
            let token = CancelToken::new();
            let _ = evaluate_kept(&tried, over, &token, &opts, &watch, Tol::witness());
        });
        began
            .recv_timeout(LONG)
            .expect("the trial comes to the cut");
        let done = session.perform(press);
        assert!(done.refusal.is_none(), "{:?}", done.refusal);
        let_go.send(()).expect("the trial is still held");
    });
}

/// How many results the store holds.
fn held(kept: &KeptResults<f64>) -> usize {
    let said = format!("{kept:?}");
    let digits: String = said.chars().filter(char::is_ascii_digit).collect();
    digits.parse().expect("KeptResults { held: n, .. }")
}

/// A draft of `copy`'s placement, moved to `x`, judged as the panel judges it.
fn judged(session: &DocSession, copy: RecipeNodeId, x: f64) {
    let mut draft = viewer::placement::PlacementEditor::edit(session.committed_doc(), copy)
        .expect("a placement's editor");
    for (coord, by) in common::slides([x, 0.01, -0.005]) {
        draft.type_value(coord, by);
    }
    let (doc, ev) = session.landed_pair().expect("landed");
    let offered = draft.offer(doc, ev, session.tol(), |op| session.bundle_door(op));
    assert!(offered.is_some(), "the draft is judged, and stands");
}

/// **A draft that the window judges leaves its results until the next is
/// judged, and takes nothing from the acts offered**: of thirty values typed in
/// the Place tool, each of which moves the tool of a cut, the last one's cut
/// alone is held, and then an act that was tried before them is pressed for
/// nothing. Red if the drafts pile up, or if they push the offer out.
#[test]
fn drafts_judged_meanwhile_leave_the_offered_acts_tried() {
    let (mut session, kept, [plate, copy, _]) = cut();
    let add = SessionOp::AddToProduct {
        node: plate,
        body: None,
    };
    session.tried_out(|session| session.clears(Answers::Probe, &add));
    let offered = held(&kept);
    let mut counts = Vec::new();
    for at in 1..=30 {
        judged(&session, copy, 0.01 + 1e-4 * f64::from(at));
        counts.push(held(&kept));
    }
    assert!(counts[0] > offered, "a draft works out the cut");
    assert_eq!(counts, [counts[0]; 30], "no more than one draft's");
    let pressed = session.perform(add);
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    session.pump();
    assert_eq!(session.evaluation().expect("landed").recomputed, 0);
}

/// **What the acts tried left goes as the next state lands**, however many
/// they were, and until then every one is held, over the session's own store.
#[test]
fn what_acts_tried_left_goes_as_the_next_state_lands() {
    let (mut session, kept, [plate, ..]) = cut();
    let var = (session.committed_doc().slot(plate, SlotId::Distance)).expect("a depth");
    let deep = |at: i32| SessionOp::SetVariable {
        var,
        value: SlotValue::Continuous(0.012 + 1e-4 * f64::from(at)),
    };
    let edit = |session: &mut DocSession, at| {
        let edited = session.perform(deep(at));
        assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
        session.pump();
        session.evaluation().expect("landed").recomputed
    };
    // As many states as are ever held.
    for at in 100..104 {
        assert!(edit(&mut session, at) > 0);
    }
    let states = held(&kept);
    for at in 0..12 {
        session.tried_out(|session| session.clears(Answers::Probe, &deep(at)));
    }
    assert!(held(&kept) >= states + 12, "each one's cut at least");
    assert_eq!(edit(&mut session, 0), 0, "the first is pressed for nothing");
    assert_eq!(held(&kept), states);
}

/// The real window over bodies that nothing uses.
#[cfg(feature = "app")]
mod driven {
    use super::*;
    use viewer::app::drive::Driver;

    /// **Whichever act a window offers is pressed for nothing**, the first
    /// that it tried too: eight blocks that nothing uses beside the product's,
    /// each offered to the product in the Checks window. Red if what a trial
    /// made goes before its offer does.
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
        let first = offered.first().expect("an offer").clone();
        d.click(&first, 0).expect("the first is pressed");
        d.settle().expect("settles");
        let ran = d.session().evaluation().expect("landed").recomputed;
        assert_eq!(ran, 0, "worked out again at the press");
    }
}
