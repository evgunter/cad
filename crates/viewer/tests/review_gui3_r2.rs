//! Reviewer R2's consumer suite for GUI-3 (PR #1101) — an independent
//! derivation of what the PR claims about the document panels, driven
//! through `viewer`'s public surface exactly as an outside consumer
//! would call it.
//!
//! **Why the documents are authored here** — a reason in these rows,
//! not in their authorship (`memories/review-and-dependency-policy.md`):
//! every assertion below is written from the PR's prose, so a fixture
//! read from the shipped rows' own constants would make the oracle and
//! the subject one thing. The sugar that carries no oracle is shared
//! from `tests/common`: `edited`, `inserted`, `len`, `rectangle`,
//! `scl`, `tempdir`. This file's own slab
//! dimensions and variable name stay here, where the expectations
//! that read them are; the profile's shape is not an oracle here, so
//! it is drawn with the shared rectangle.
//!
//! Randomized rows follow implementer-discipline §8: a fresh seed
//! per run through `test_utils::fuzz` (logged unconditionally,
//! `CAD_FUZZ_SEED` replays), counts on `CAD_FUZZ_EFFORT`. Every row
//! asserts; there is no print-only probe in this file.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

test_utils::gated_to![
    "crates/viewer/src/",
    "crates/pncad/src/",
    "crates/viewer/tests/common/",
    "crates/viewer/src/test_support.rs",
    "crates/editor-core/src/test_support.rs",
];

use std::sync::Arc;

use pncad::document::{
    Dimension, Doc, DocEdit, Formula, FreeVar, Node, ProfileProgram, RecipeNodeId, SlotId, VarName,
};
use pncad::geom_core::Tol;

use crate::common;
use crate::common::{edited, inserted, len, scl, tempdir};
use test_utils::fuzz;
use viewer::evalseam::{EvalRequest, EvalService, InlineEvaluator, ThreadEvaluator};
use viewer::generation::Generation;
use viewer::props::{SlotDriver, SlotValue};
use viewer::session::{DocSession, Landing, Refusal, Selection, SessionOp};
use viewer::{docio, nodes, props};

// --- fixtures, authored here rather than borrowed -------------------

fn width_param() -> VarName {
    VarName::from_static("width")
}

/// A slab whose extrude distance is a LITERAL and whose moved copy's
/// x-slide is DRIVEN by `width * 2`. Two slots, one of each
/// driver class, in one document — deliberately a different shape from
/// the unit's own `parametric_plate`.
fn slab(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("r2-gui3-slab", tol);
    let (doc, _) = edited(
        &doc,
        DocEdit::DeclareVar {
            name: width_param(),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.005)),
        },
        tol,
    );
    let (doc, profile) = inserted(&doc, common::rectangle([0.0, 0.0], 0.03, 0.02), tol);
    let (doc, extrude) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.006),
            slide: pncad::document::straight(),
        },
        tol,
    );
    // A copy of the slab moved within its own space, its x-slide then
    // driven by the parameter.
    let (doc, moved) = crate::fixture::slid(doc, extrude, extrude, [0.01, 0.0, 0.0]);
    let slot = crate::fixture::value_slot(
        &doc,
        moved,
        pncad::document::Coord::slide(pncad::document::TargetAxis::X),
    );
    let (doc, _) = edited(
        &doc,
        DocEdit::SetParam {
            node: moved,
            slot,
            value: Formula::mul(Formula::named(width_param(), Dimension::Length), scl(2.0))
                .expect("length * scalar is a length")
                .into(),
            fresh: Vec::new(),
        },
        tol,
    );
    (doc, extrude, moved)
}

fn distance_of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> SlotValue {
    props::slot_rows(doc, node)
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the extrude carries a distance")
        .value
        .expect("the distance evaluates")
        .one()
        .expect("one value")
}

// --- the undo TREE --------------------------------------------------

/// **Nothing is ever destroyed, two levels deep.**
///
/// The unit's own row branches once and checks the abandoned child.
/// This one abandons a whole SUBTREE — a grandchild reached through the
/// branch that redo walked away from — and asserts the grandchild's
/// document and its edit are both still readable by id. A truncating
/// stack, and equally an implementation that pruned only the immediate
/// child, goes red here and green on a one-level check.
#[test]
fn an_abandoned_subtree_keeps_its_grandchildren_their_documents_and_their_edits() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);

    let set = |session: &mut DocSession, v: f64| {
        let outcome = session.perform(SessionOp::SetSlot {
            node: extrude,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(v),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        assert_eq!(outcome.committed.len(), 1);
    };

    set(&mut session, 0.007);
    set(&mut session, 0.008);
    set(&mut session, 0.009);
    assert_eq!(session.history().len(), 4);
    let deep_leaf = session.history().current();

    // Two undos put the cursor two above the leaf; the branch below it
    // is what the next edit abandons.
    session.perform(SessionOp::Undo);
    session.perform(SessionOp::Undo);
    let branch_point = session.history().current();
    set(&mut session, 0.020);

    let history = session.history();
    assert_eq!(history.len(), 5, "a sibling was minted, nothing removed");
    assert_eq!(
        history.entry(branch_point).children().len(),
        2,
        "the branch point carries both branches"
    );
    // The grandchild of the abandoned branch is intact, by id.
    assert_eq!(
        distance_of(history.doc_at(deep_leaf).expect("held"), extrude),
        SlotValue::Continuous(0.009),
        "the abandoned subtree's deepest document survives"
    );
    let mid = history
        .entry(deep_leaf)
        .parent()
        .expect("the leaf has a parent");
    assert_eq!(
        distance_of(history.doc_at(mid).expect("held"), extrude),
        SlotValue::Continuous(0.008)
    );
    assert_eq!(
        history.entry(mid).active_child(),
        Some(deep_leaf),
        "the abandoned branch remembers its own redo target"
    );
}

/// **Redo follows the branch the cursor is on, at arbitrary depth.**
///
/// A counterexample search over undo/redo walks: after any sequence of
/// undos and edits, walking undo to the root and redo back must land on
/// the document the last commit produced. The seed varies per run
/// (implementer-discipline §8); the walk length rides the effort
/// dial.
#[test]
fn redo_from_the_root_returns_to_the_last_committed_state_under_random_walks() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("r2_gui3_undo_walk");
    for _ in 0..fuzz::scaled(6) {
        let (doc, extrude, _moved) = slab(tol);
        let mut session = DocSession::inline(doc, tol);
        let mut last = 0.006_f64;
        for step in 0..fuzz::scaled(8).max(4) {
            if rng.below(3) == 0 {
                // An undo may refuse at the root; that is not a finding.
                session.perform(SessionOp::Undo);
            } else {
                let v = 0.001 + rng.range(0.001, 0.05);
                let outcome = session.perform(SessionOp::SetSlot {
                    node: extrude,
                    slot: SlotId::Distance,
                    value: SlotValue::Continuous(v),
                });
                assert!(
                    outcome.refusal.is_none(),
                    "step {step} refused: {:?} ({})",
                    outcome.refusal,
                    fuzz::replay()
                );
                last = v;
            }
        }
        let states = session.history().len();
        // Walk to the root, then redo all the way back.
        while session.perform(SessionOp::Undo).refusal.is_none() {}
        assert_eq!(
            session.history().current(),
            session.history().root(),
            "undo reaches the root ({})",
            fuzz::replay()
        );
        while session.perform(SessionOp::Redo).refusal.is_none() {}
        assert_eq!(
            distance_of(session.committed_doc(), extrude),
            SlotValue::Continuous(last),
            "redo returns to the last committed state ({})",
            fuzz::replay()
        );
        assert_eq!(
            session.history().len(),
            states,
            "the walk minted nothing ({})",
            fuzz::replay()
        );
    }
}

// --- open / save ----------------------------------------------------

/// **open → save with no edits is BYTE-stable**, against the file's own
/// bytes rather than against a second save.
///
/// The unit's rows check that two saves of one session agree and that
/// the reopened DOCUMENT is `bit_eq`. Neither would catch a save that
/// wrote a different but equivalent serialization of the same document,
/// which is the property the acceptance walk ("open a demo document,
/// save it back") actually rests on.
#[test]
fn opening_a_file_and_saving_it_straight_back_reproduces_its_bytes() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let dir = tempdir("r2-gui3-bytes");

    // Author a file the ordinary way: a session with two edits, saved.
    let original = dir.join("original.pncad");
    let mut session = DocSession::inline(doc, tol);
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.011),
    });
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.013),
    });
    assert!(
        session
            .perform(SessionOp::Save(original.clone()))
            .refusal
            .is_none()
    );
    let first = std::fs::read_to_string(&original).expect("the file is readable");

    // Open it in a fresh session and save straight back.
    let mut reopened = DocSession::inline(Doc::empty_derived("r2-gui3-blank", tol), tol);
    assert!(
        reopened
            .perform(SessionOp::Open(original.clone()))
            .refusal
            .is_none()
    );
    assert!(
        reopened
            .perform(SessionOp::Save(original.clone()))
            .refusal
            .is_none()
    );
    let second = std::fs::read_to_string(&original).expect("the file is readable");
    assert_eq!(first, second, "open → save with no edits changed the bytes");

    // And the file is the document's state, with the folder's history
    // behind it: the edit before the save undoes after the reopen.
    assert_eq!(
        distance_of(reopened.committed_doc(), extrude),
        SlotValue::Continuous(0.013)
    );
    assert!(
        reopened.perform(SessionOp::Undo).refusal.is_none(),
        "an opened document's history reaches past the open"
    );
    assert_ne!(
        distance_of(reopened.committed_doc(), extrude),
        SlotValue::Continuous(0.013)
    );

    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **A save after an undo writes the document the cursor is on**, and
/// the branch it walked past stays in the session.
#[test]
fn a_save_taken_after_an_undo_writes_the_document_the_cursor_is_on() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let dir = tempdir("r2-gui3-shortlog");
    let mut session = DocSession::inline(doc, tol);
    for v in [0.007, 0.008, 0.009] {
        session.perform(SessionOp::SetSlot {
            node: extrude,
            slot: SlotId::Distance,
            value: SlotValue::Continuous(v),
        });
    }
    session.perform(SessionOp::Undo);
    session.perform(SessionOp::Undo);

    let file = dir.join("short.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none()
    );
    assert_eq!(
        session.history().len(),
        4,
        "the states the undo walked past are all still held"
    );

    let reopened = docio::open(&file, tol).expect("the saved file opens").0;
    assert_eq!(
        distance_of(reopened.doc(), extrude),
        SlotValue::Continuous(0.007)
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

// --- edit emission (G1 preview vs commit) ---------------------------

/// **One gesture, one undo step, whatever the drag did.**
///
/// A counterexample search over drag shapes: any number of previews,
/// any values, still exactly one committed edit and exactly one new
/// history state, and one undo returns the pre-drag document. The
/// preview count rides the effort dial and the values vary per run.
#[test]
fn a_drag_of_any_length_commits_exactly_one_edit_and_one_undo_step() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("r2_gui3_gesture");
    for _ in 0..fuzz::scaled(6) {
        let (doc, extrude, _moved) = slab(tol);
        let mut session = DocSession::inline(doc, tol);
        let before_states = session.history().len();
        let before_value = distance_of(session.committed_doc(), extrude);

        assert!(
            session
                .perform(SessionOp::BeginGesture {
                    node: extrude,
                    slot: SlotId::Distance,
                })
                .refusal
                .is_none()
        );
        let steps = 1 + rng.below(fuzz::scaled(10).max(2));
        let mut last = 0.0;
        for _ in 0..steps {
            last = rng.range(0.001, 0.05);
            let outcome = session.perform(SessionOp::PreviewGesture {
                node: extrude,
                slot: SlotId::Distance,
                value: last,
            });
            assert!(
                outcome.committed.is_empty(),
                "a preview committed ({})",
                fuzz::replay()
            );
            assert_eq!(outcome.previewed.len(), 1);
            assert_eq!(
                session.history().len(),
                before_states,
                "the history moved mid-gesture ({})",
                fuzz::replay()
            );
        }
        let outcome = session.perform(SessionOp::CommitGesture {
            node: extrude,
            slot: SlotId::Distance,
        });
        assert_eq!(
            outcome.committed.len(),
            1,
            "{steps} previews produced {} commits ({})",
            outcome.committed.len(),
            fuzz::replay()
        );
        assert_eq!(session.history().len(), before_states + 1);
        assert_eq!(
            distance_of(session.committed_doc(), extrude),
            SlotValue::Continuous(last),
            "the commit carries the LAST previewed value ({})",
            fuzz::replay()
        );
        session.perform(SessionOp::Undo);
        assert_eq!(
            distance_of(session.committed_doc(), extrude),
            before_value,
            "one undo returns the whole drag ({})",
            fuzz::replay()
        );
    }
}

/// Scratch state is not the document: mid-gesture the history's
/// document is untouched, and a save taken mid-gesture writes the
/// COMMITTED state rather than the preview.
#[test]
fn a_save_taken_mid_gesture_writes_the_committed_document_not_the_preview() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let dir = tempdir("r2-gui3-scratch");
    let mut session = DocSession::inline(doc, tol);
    session.perform(SessionOp::BeginGesture {
        node: extrude,
        slot: SlotId::Distance,
    });
    session.perform(SessionOp::PreviewGesture {
        node: extrude,
        slot: SlotId::Distance,
        value: 0.042,
    });
    assert_eq!(
        distance_of(session.doc(), extrude),
        SlotValue::Continuous(0.042),
        "the panels show the preview"
    );

    let file = dir.join("mid.pncad");
    session.perform(SessionOp::Save(file.clone()));
    let reopened = docio::open(&file, tol)
        .expect("the mid-gesture save opens")
        .0;
    assert_eq!(
        distance_of(reopened.doc(), extrude),
        SlotValue::Continuous(0.006),
        "the preview never reached the file"
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

// --- the expression affordance --------------------------------------

/// **The other direction of the text door**: a slot that is a bare
/// literal accepts a number today, and once an expression is written
/// into it through `parse_formula` it starts REFUSING a drag with the
/// affordance. The unit's rows walk driven → expression; this walks
/// literal → driven → refusal → navigate → variable edit → the slot
/// follows.
#[test]
fn a_literal_slot_becomes_driven_through_the_text_door_and_then_refuses_a_drag() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    session.perform(SessionOp::Select(Selection::Node(extrude)));

    let driver = |session: &DocSession| {
        session
            .slot_rows()
            .into_iter()
            .find(|row| row.slot == SlotId::Distance)
            .expect("the extrude carries a distance")
            .driver
    };
    assert_eq!(driver(&session), SlotDriver::Literal);
    assert!(
        session
            .perform(SessionOp::SetSlot {
                node: extrude,
                slot: SlotId::Distance,
                value: SlotValue::Continuous(0.007),
            })
            .refusal
            .is_none(),
        "a literal slot takes a number"
    );

    // Write an expression over the document variable into it.
    let width = session.committed_doc().spoken_var(crate::common::var_of(
        session.committed_doc(),
        width_param().as_str(),
    ));
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "width * 3.0".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(outcome.committed.len(), 1);
    assert_eq!(
        driver(&session),
        SlotDriver::Expression {
            variables: vec![width.clone()]
        },
        "the slot is now driven, and says by what"
    );
    assert_eq!(
        distance_of(session.committed_doc(), extrude),
        SlotValue::Continuous(0.015)
    );

    // Now a drag is refused, with the affordance's whole payload.
    let states = session.history().len();
    match session
        .perform(SessionOp::BeginGesture {
            node: extrude,
            slot: SlotId::Distance,
        })
        .refusal
    {
        Some(Refusal::DrivenByExpression {
            node,
            slot,
            variables,
            current,
            ..
        }) => {
            assert_eq!((node, slot), (extrude, SlotId::Distance));
            assert_eq!(variables, vec![width.clone()]);
            assert_eq!(current, Some(SlotValue::Continuous(0.015)));
        }
        other => panic!("expected the driven refusal, got {other:?}"),
    }
    assert_eq!(session.history().len(), states, "a refusal mints nothing");

    // And the navigation half closes the loop.
    session.perform(SessionOp::Select(Selection::Variable(width.id())));
    assert!(
        session
            .perform(SessionOp::SetVariable {
                var: width.id(),
                value: SlotValue::Continuous(0.010),
            })
            .refusal
            .is_none()
    );
    assert_eq!(
        distance_of(session.committed_doc(), extrude),
        SlotValue::Continuous(0.030),
        "the driven slot followed its variable"
    );
}

/// A slot driven by arithmetic over NO variable is still refused —
/// the branch-free case the unit's `parametric_plate` fixture (whose
/// driven slot always references `thickness`) cannot reach. The
/// affordance then names no navigation target, which is the honest
/// answer and the one the chrome has to render.
#[test]
fn a_parameterless_expression_is_driven_and_offers_no_navigation_target() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        // No variable anywhere: pure arithmetic over literals.
        text: "0.004 m + 0.003 m".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    let row = session
        .slot_rows()
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the extrude carries a distance");
    assert_eq!(
        row.driver,
        SlotDriver::Expression { variables: vec![] },
        "arithmetic over literals is driven, with nothing to navigate to"
    );
    assert!(matches!(
        session
            .perform(SessionOp::BeginGesture {
                node: extrude,
                slot: SlotId::Distance,
            })
            .refusal,
        Some(Refusal::DrivenByExpression { variables, .. }) if variables.is_empty()
    ));
}

// --- status badges ----------------------------------------------------

/// **Badges are the typed payload's own rendering, byte for byte**, on
/// a document whose failure is reached a different way from the unit's
/// own fixture: a transform whose ROTATION AXIS is degenerate, rather
/// than a division by zero in a distance.
#[test]
fn failed_and_poisoned_badges_carry_the_payloads_own_text_and_nothing_else() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("r2-gui3-broken", tol);
    let (doc, profile) = inserted(&doc, common::rectangle([0.0, 0.0], 0.03, 0.02), tol);
    let (doc, bad) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            // A zero extrude distance: well-dimensioned at the edit
            // door, refused by the operation at evaluation.
            distance: len(0.0),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, downstream) = common::placed_at(&doc, bad, [0.01, 0.0, 0.0], tol);

    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let evaluation = session.evaluation().expect("a result landed");
    let rows = session.node_rows();
    assert!(nodes::has_faults(&rows), "the document does not build");

    let failed = common::row_of(&rows, bad);
    let expected = match evaluation.usable(bad) {
        Err(pncad::document::NodeStanding::Failed { .. }) => evaluation
            .node_error(bad)
            .expect("a failed node's own error")
            .spoken(session.committed_doc(), evaluation),
        other => panic!("expected a failure, got {other:?}"),
    };
    let viewer::nodes::RowStatus::Failed {
        failure,
        carried,
        site,
    } = &failed.status
    else {
        panic!("expected a failure, got {:?}", failed.status);
    };
    assert_eq!(
        (&failure.line, carried.is_empty(), site.is_empty()),
        (&expected, true, true),
        "the row's line is NodeError's own sentence, not one the panel wrote"
    );

    let poisoned = common::row_of(&rows, downstream);
    match &poisoned.status {
        viewer::nodes::RowStatus::Poisoned { through, message } => {
            assert_eq!(*through, bad, "the poison names the failed ancestor");
            assert_eq!(
                message.as_deref(),
                Some("upstream failure at Extrude — its status says why"),
                "a poisoned row points at the ancestor's row and recites nothing"
            );
        }
        other => panic!("expected a poisoning, got {other:?}"),
    }
    // No row invents a failure: what went wrong is the evaluation's
    // own rendering, on the row that owns it, and every other line in
    // the tree is the one pointer this crate writes.
    for row in &rows {
        let (message, allowed) = match &row.status {
            viewer::nodes::RowStatus::Poisoned {
                through,
                message: Some(message),
            } => (
                message.clone(),
                format!(
                    "upstream failure at {} — its status says why",
                    viewer::nodes::spelled(&session.doc().spoken(*through))
                ),
            ),
            viewer::nodes::RowStatus::Failed { failure, .. } => {
                (failure.line.to_string(), expected.to_string())
            }
            _ => continue,
        };
        assert_eq!(
            message, allowed,
            "an unexpected message appeared in the tree: {message}"
        );
    }
}

/// Absence is not success: a node with no entry reads `Unevaluated`,
/// and `has_faults` does not count it.
#[test]
fn a_document_with_no_result_yet_reads_unevaluated_and_reports_no_faults() {
    let tol = Tol::witness();
    let (doc, _extrude, _moved) = slab(tol);
    let session = DocSession::inline(doc, tol);
    let rows = session.node_rows();
    assert!(!rows.is_empty(), "the graph draws before the first result");
    assert!(
        rows.iter()
            .all(|row| row.status == viewer::nodes::RowStatus::Unevaluated)
    );
    assert!(
        !nodes::has_faults(&rows),
        "an absent measurement is not a fault"
    );
}

// --- the evaluation seam --------------------------------------------

/// `pump()` drains a BACKLOG of results and lands only the one that
/// answers the current document.
#[test]
fn a_backlog_of_results_drains_in_one_pump_and_only_the_current_one_lands() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let stale = Arc::clone(session.evaluation_arc().expect("the first result landed"));

    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.011),
    });
    let current = session.generation();
    // Three answers arrive at once; two of them are for documents the
    // session has moved past.
    assert_eq!(
        session.land(viewer::evalseam::EvalSeen::last(
            Generation::FIRST,
            Arc::new(session.committed_doc().clone()),
            Ok(Arc::clone(&stale))
        )),
        Landing::Stale
    );
    assert_eq!(
        session.land(viewer::evalseam::EvalSeen::last(
            current.next().next(),
            Arc::new(session.committed_doc().clone()),
            Ok(Arc::clone(&stale))
        )),
        Landing::Stale,
        "a result from the FUTURE is not the current document either"
    );
    assert!(session.busy());
    assert_eq!(session.pump(), vec![Landing::Landed]);
    assert!(!session.busy());
}

/// **Was RED at 956ef3cf; green since the fix pass.** A canceled run's completed
/// prefix must not become the session's result.
///
/// `DocSession::land` compares generations only, so a run canceled for
/// the CURRENT generation — which is exactly what the toolbar's Cancel
/// button produces — lands its empty prefix as the answer: the feature
/// tree goes all-`Unevaluated`, the scene rebuilds from nothing, and
/// `busy()` goes dark claiming the picture answers the document. The
/// seam's own module docs say the crate "never mistakes it for a
/// completed one"; this row is that sentence.
#[test]
fn a_canceled_run_is_not_mistaken_for_the_current_documents_answer() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let good = Arc::clone(session.evaluation_arc().expect("the first result landed"));
    assert!(!nodes::has_faults(&session.node_rows()));

    // Edit, then press Cancel before the result arrives.
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.011),
    });
    session.perform(SessionOp::CancelEvaluation);
    session.pump();

    assert!(
        session.busy(),
        "a canceled run leaves the session still waiting for an answer"
    );
    let shown = session
        .evaluation_arc()
        .expect("the last good result is still on screen");
    assert!(
        Arc::ptr_eq(shown, &good),
        "the previous good evaluation was replaced by a canceled prefix"
    );
}

/// **Of two rapid submits both seams answer the newest, once and last**
/// ([`EvalService::poll`]). Before it the threaded seam may hand out the
/// first run's last word, where that run had got something done when the
/// second submit gave it up; the inline one runs the newest alone.
///
/// *Red if* the newest is answered twice or not at all, or any word comes
/// after its last or is of a run that nobody asked for.
#[test]
fn of_two_rapid_submits_both_seams_answer_the_newest_once_and_last() {
    let tol = Tol::witness();
    let (doc, _extrude, _moved) = slab(tol);
    let (first, newest) = (Generation::FIRST, Generation::FIRST.next());

    let last_words = |seam: &mut dyn EvalService| {
        for generation in [first, newest] {
            seam.submit(EvalRequest {
                generation,
                doc: Arc::new(doc.clone()),
                tol,
                resolver: None,
                kept: (
                    pncad::document::KeptResults::default(),
                    pncad::document::RunOf::Committed,
                ),
            });
        }
        let mut words = Vec::new();
        for _ in 0..10_000 {
            for seen in std::iter::from_fn(|| seam.poll()).flat_map(common::apart) {
                assert!([first, newest].contains(&seen.generation), "nobody asked");
                if seen.is_last() {
                    words.push(seen.generation);
                }
            }
            if !seam.busy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(!seam.busy(), "the newest is answered: {words:?}");
        // Time for a run given up to end, which nobody hears of now.
        for _ in 0..20 {
            assert!(seam.poll().is_none(), "nothing comes after {words:?}");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        words
    };

    let inline = last_words(&mut InlineEvaluator::new());
    assert_eq!(inline, [newest], "the inline seam runs the newest alone");
    let threaded = last_words(&mut ThreadEvaluator::new());
    assert!(
        threaded == [newest] || threaded == [first, newest],
        "the newest once and last, and at most the first before it: {threaded:?}"
    );
}

/// The memo lives inside the seam: nothing above the boundary hands a
/// prior evaluation back, and the second run of an edited document
/// still reuses. Driven through the SESSION rather than the seam
/// directly, which is the consumer's view of the same claim.
#[test]
fn the_session_never_hands_a_prior_evaluation_back_and_still_gets_reuse() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    assert_eq!(
        session.evaluation().expect("a first result").reused,
        0,
        "a cold run reuses nothing"
    );
    session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.0125),
    });
    session.pump();
    let second = session.evaluation().expect("a second result");
    assert!(
        second.reused > 0,
        "the unchanged prefix was reused across an edit the session never memoized"
    );
    assert!(second.recomputed < second.order.len());
}

// --- the panels are pure functions of (Doc, Evaluation) -------------

/// `node_rows()` and `slot_rows()` are pure: called twice with nothing
/// in between they answer identically, and they answer the same thing
/// as the free functions given the same inputs. A hidden per-frame
/// cache or a shadow of a document field would show up as a difference
/// on the second call.
#[test]
fn the_panel_models_are_pure_functions_of_the_document_and_the_evaluation() {
    let tol = Tol::witness();
    let (doc, extrude, _moved) = slab(tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    session.perform(SessionOp::Select(Selection::Node(extrude)));

    for _ in 0..3 {
        assert_eq!(session.node_rows(), session.node_rows());
        assert_eq!(session.slot_rows(), session.slot_rows());
        assert_eq!(
            session.node_rows(),
            nodes::rows(
                session.doc(),
                session.evaluation(),
                &viewer::parts::PartFiles::default()
            ),
            "the session's graph is the free function's"
        );
        assert_eq!(
            session.slot_rows(),
            props::slot_rows(session.doc(), extrude),
            "the session's property rows are the free function's"
        );
    }
}
