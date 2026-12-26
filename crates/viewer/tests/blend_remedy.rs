//! **A refused blend's remedy, followed at the window** (GUI-DESIGN
//! G6): two blends too big for the face they share are offered the
//! radius that builds, that radius typed at the field the offer opens
//! builds, and nothing on screen says to make them in two blends,
//! which no order of these two can do.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used, clippy::panic)]

use crate::common;
use eframe::egui;
use pncad::analysis::{ClearanceAnswer, ClearanceMemo, ClearanceOutcome, clearances_at_nominal};
use pncad::document::{
    ClearanceBounds, Dimension, Formula, FreeVar, RecipeNodeId, SlotId, Stop, VarName,
};
use pncad::geom_core::Tol;
use pncad::prelude::MM;
use viewer::app::drive::Driver;
use viewer::nodes::RowStatus;
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, SessionOp};

/// An 80 × 50 × 6 mm plate with two vertical edges of one 50 mm side
/// filleted at 40 mm. The radius is the variable `r` where
/// `by_variable`.
fn filleted(label: &str, by_variable: bool) -> (DocSession, RecipeNodeId) {
    let tol = Tol::witness();
    let doc = pncad::document::Doc::empty_derived(label, tol);
    let mut session = DocSession::inline(doc, tol);
    let plate = common::xy_box_in(&mut session, [0.08, 0.05, 0.006]);
    // The app opens only on a document that has a product.
    let product = session.perform(SessionOp::AddToProduct {
        node: plate,
        body: None,
    });
    assert!(product.refusal.is_none(), "{:?}", product.refusal);
    session.pump();
    let laterals: Vec<_> = {
        let eval = session.evaluation().expect("landed");
        pncad::select::all_edges(eval, plate)
            .into_iter()
            .filter(|name| format!("{name:?}").contains("LateralEdge"))
            .collect()
    };
    assert_eq!(laterals.len(), 4, "the premise: four vertical edges");
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: plate,
            radius: Formula::length_in(40.0, MM).expect("finite"),
            selection: vec![laterals[1].clone(), laterals[2].clone()],
        },
    );
    if by_variable {
        let declared = session.perform(SessionOp::DeclareVar {
            name: VarName::new("r").expect("a name"),
            value: FreeVar::continuous(Dimension::Length, 0.04),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        let var = (session.committed_doc().var_named("r")).expect("r is declared");
        for op in [
            SessionOp::SetVariableText {
                var,
                text: "40 mm".to_owned(),
            },
            SessionOp::SetSlotExpression {
                node: fillet,
                slot: SlotId::Radius,
                text: "r".to_owned(),
            },
        ] {
            let done = session.perform(op);
            assert!(done.refusal.is_none(), "{:?}", done.refusal);
        }
    }
    session.pump();
    (session, fillet)
}

/// The app open on [`filleted`]'s document, the fillet selected.
fn shown(label: &str, session: &DocSession, fillet: RecipeNodeId) -> Driver {
    let mut driver = Driver::start_on(
        common::tempdir(label).join("prefs.toml"),
        Tol::witness(),
        Some(session.committed_doc().clone()),
    )
    .expect("the app starts");
    driver.settle().expect("settles");
    driver.select(fillet).expect("selects");
    driver.settle().expect("settles");
    assert!(
        !builds(driver.session(), fillet),
        "the premise: 40 mm is refused"
    );
    driver
}

fn builds(session: &DocSession, node: RecipeNodeId) -> bool {
    (session.evaluation().expect("landed"))
        .node_error(node)
        .is_none()
}

/// What the refusal offers on screen: the size that builds, and no word
/// of an order that does not.
fn assert_offered(driver: &Driver, size: &str) {
    let painted = driver.dump_all();
    assert!(
        driver.shows(size),
        "the size that builds is not on screen: {painted}"
    );
    assert!(
        !painted.contains("made on its result"),
        "a split that no order builds is on screen: {painted}"
    );
}

/// Red on a size that is not stated (`24.9 mm builds` is not painted),
/// on the split's words anywhere on screen, and on a stated size that
/// is refused when typed.
#[test]
fn driven_the_radius_offered_to_two_blends_builds_when_typed() {
    let label = "blend-remedy-typed";
    let (session, fillet) = filleted(label, false);
    let mut driver = shown(label, &session, fillet);
    assert_offered(&driver, "24.9 mm builds");
    driver.click("radius…", 0).expect("the offer");
    driver.settle().expect("settles");
    driver
        .key(egui::Key::A, egui::Modifiers::COMMAND)
        .expect("the field has the keyboard");
    driver.type_text("24.9 mm").expect("types");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("commits");
    driver.settle().expect("settles");
    assert!(
        builds(driver.session(), fillet),
        "24.9 mm typed is refused: {}",
        driver.dump()
    );
}

/// The same refusal of a radius written as a variable states the same
/// size, and the variable set to it builds.
#[test]
fn driven_a_radius_by_variable_is_offered_the_size_its_variable_builds_at() {
    let label = "blend-remedy-variable";
    let (mut session, fillet) = filleted(label, true);
    // In the unit `r` is written in.
    assert_offered(&shown(label, &session, fillet), "24.9 mm builds");
    let var = (session.committed_doc().var_named("r")).expect("r is declared");
    let set = session.perform(SessionOp::SetVariableText {
        var,
        text: "24.9 mm".to_owned(),
    });
    assert!(set.refusal.is_none(), "{:?}", set.refusal);
    session.pump();
    assert!(builds(&session, fillet), "r = 24.9 mm is refused");
}

/// **Under a clearance too the picture's run says the size that builds, and
/// the certify door does not look for one.** The clearance is within the
/// blended body, whose faces share a space. Its row points at the
/// blend, whose failure on screen has the size; and the door, whose answer that
/// row does not show, answers as a run from nothing that asks for no size.
///
/// Red if the door's run searches where the one from nothing does not, or if
/// the row shows the door's sentence in place of the picture's.
#[test]
fn driven_a_clearance_over_a_refused_blend_leaves_its_size_on_screen() {
    let label = "blend-remedy-clearance";
    let tol = Tol::witness();
    let (mut session, fillet) = filleted(label, false);
    let clearance = common::session_insert(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Body(fillet.into()),
            b: AssertedSeat::Body(fillet.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(
                Formula::length_in(1.0, MM).expect("finite"),
            )),
        },
    );
    session.pump();

    let doc = session.committed_doc();
    let answers =
        clearances_at_nominal(doc, &mut ClearanceMemo::new(), None, &Stop::default(), tol)
            .expect("it finishes");
    let [
        ClearanceAnswer {
            answer: ClearanceOutcome::Unanswered { sentence },
            ..
        },
    ] = &answers[..]
    else {
        panic!("the blend is refused there too: {answers:?}");
    };
    assert!(!sentence.to_string().contains("24.9"), "{sentence}");
    assert_eq!(answers, crate::certify_reads_review::whole(doc, None, tol));

    let rows = session.node_rows();
    let row = common::row_of(&rows, clearance);
    assert!(
        matches!(row.status, RowStatus::Poisoned { through, .. } if through == fillet),
        "{:?}",
        row.status
    );
    assert!(row.readout.is_none(), "{:?}", row.readout);
    assert_offered(&shown(label, &session, fillet), "24.9 mm builds");
}
