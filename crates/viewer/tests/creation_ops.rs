//! **From nothing to a solid, replayed headlessly** (GAUTH-1): the
//! creation op vocabulary driving the real `DocSession` with no
//! renderer — the new-document door, the profile/extrude/revolve/drawn-on-face
//! inserts with their typed refusals, a seat's held pick across a new
//! document, and the ring acceptance stream.
//!
//! # The ring row's comparison, and its strength
//!
//! The acceptance stream — `NewDocument("hollow-ring")`, one profile
//! of two concentric circle loops, a full-turn revolve about an axis
//! in the profile's own plane — is asserted against the committed gallery fixture
//! (`gallery_ring.pncad`: the ring demo's document as the
//! exporter saved it, ε re-stamped per `common::gallery_ring_at`).
//! The authored document is compared under the fixture's id, because
//! the door mints a random one where the demo derives its own.
//! The comparator is **`Doc::bit_eq`** — spec D7's replay-identity
//! comparator, the strongest equality the document layer supports:
//! every float compares by bits, identity/order/placements structurally.
//! `PartialEq` would conflate `±0.0`; nothing weaker would be a claim
//! about the same document. The row goes red when the fixture is
//! regenerated from a deliberately changed demo recipe — and then the
//! question is whether the creation vocabulary still spells the new
//! recipe, never how to get the old bytes back.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use core::f64::consts::TAU;

use common::{ang, body_volume, circle_at, len, near, rectangle_at, scl, session_insert};
use pncad::document::{
    Dimension, DimensionError, Doc, DocumentId, Formula, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, RecordedProgramError, SlotId,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName, ValuePayload};
use pncad::quantity::{WrittenAngle, WrittenLength};
use viewer::props;
use viewer::props::Notation;
use viewer::seats::{Seat, Seats};
use viewer::session::{
    DocSession, FaceSelection, Hovered, NodeKindWanted, Refusal, Selection, SessionOp,
};

/// The ring demo's constants (`demos/tour/src/ring.rs`): mean radius,
/// tube outer radius, bore radius.
const R: f64 = 0.30;
const RO: f64 = 0.07;
const RI: f64 = 0.05;

/// A session over a throwaway document — creation starts from an
/// arbitrary "whatever was open".
fn session(tol: Tol) -> DocSession {
    DocSession::inline(Doc::empty_derived("creation-start", tol), tol)
}

/// A synthetic face selection for the hover row: `Hover` stores the
/// value without resolving it, so any well-formed name will do.
fn synthetic_face(node: RecipeNodeId) -> FaceSelection {
    FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node,
            path: vec![],
        },
        node,
        body: 0,
    }
}

/// The acceptance stream: the ring, authored through the ops.
/// Answers the session and the revolve node.
fn authored_ring(tol: Tol) -> (DocSession, RecipeNodeId) {
    let mut session = session(tol);
    let outcome = session.perform(SessionOp::NewDocument {
        name: "hollow-ring".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: [RO, RI]
                .map(|radius| {
                    LoopProgram::Circle {
                        centre: [len(R), Formula::zero(Dimension::Length)],
                        radius: len(radius),
                    }
                    .into()
                })
                .into(),
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            // The revolve's axis, in the sketch it turns: the frame's
            // v is world +Y, so this is its own +y through (0, 0).
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        },
    );
    (session, revolve)
}

/// **A revolve lands unplaced, whatever its axis reads**: the gesture
/// inserts the revolve alone — no placement, so nothing reads the ring
/// and it is drawn in its own space where it was made — and the outcome
/// carries no notice. Breaks if the gesture writes a placement beside
/// it, or says something about the ordinary answer.
#[test]
fn a_revolve_lands_unplaced_whatever_its_axis_reads() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let outcome = session.perform(SessionOp::AddRevolve {
        profile,
        axis: pncad::document::Pose2Def::moved(
            pncad::document::SketchAxis::X,
            [len(0.0), len(0.0)],
            Formula::turn_over(4).expect("a quarter turn"),
        ),
        angle: ang(TAU),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [revolve] = outcome.minted[..] else {
        panic!("the revolve alone: {:?}", outcome.minted)
    };
    assert_eq!(outcome.made, Some(revolve));
    assert_eq!(
        viewer::frame::outcome_notices(&outcome).count(),
        0,
        "the ordinary answer carries no notice"
    );
    let doc = session.committed_doc();
    assert!(doc.placements().is_empty(), "nothing is placed");
    assert!(
        viewer::world::is_drawn(doc, &session.run_standing(), revolve),
        "the ring is drawn in its own space"
    );
}

#[test]
fn the_ring_stream_reproduces_the_gallery_document_bit_for_bit() {
    let tol = Tol::witness();
    let (mut session, revolve) = authored_ring(tol);

    // The record of comparison: the committed gallery fixture — the
    // demo's own document through the exporter — not a hand twin that
    // could drift from both (the module header carries the strength
    // argument).
    let fixture = pncad::document::load(&common::gallery_ring_at(tol), tol)
        .expect("the gallery fixture loads at this run's ε");
    // The demo places the ring into the world and makes it the product;
    // a new body lands unplaced, so the ops stream's document gets the
    // same two edits by hand.
    let (placed, placement) = common::inserted(
        session.committed_doc(),
        common::world_place(pncad::document::Operand::output(revolve, 0)),
        tol,
    );
    let (placed, _) = common::edited(
        &placed,
        pncad::document::DocEdit::SetProduct {
            product: Some(pncad::document::Operand::Node(placement)),
        },
        tol,
    );
    assert!(
        placed.clone().under_identity(fixture.id()).bit_eq(&fixture),
        "the ops-authored ring, placed by hand, and the demo's saved \
         document are one document's content under D7's replay-identity \
         comparator"
    );
    assert_eq!(
        common::world(&placed),
        [revolve],
        "placed by hand, the world is the revolve"
    );

    // End to end: the authored document evaluates, and the revolve's
    // body is the demo's two-shell hollow ring.
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    match &eval.value(revolve).expect("the revolve evaluated").payload {
        ValuePayload::Body(body) => {
            assert_eq!(
                body.body().shells().count(),
                2,
                "outer torus + toroidal cavity, in one solid"
            );
        }
        other => panic!("expected a body, got {other:?}"),
    }
}

/// **A new body lands unplaced** (Ev, 2026-10-31): the extrude gesture
/// is the extrude alone, one recorded action — no placement, so the
/// body is drawn in its own space, outside the product — and a fresh
/// extrude raises only `unused`: nothing reads it, and the product
/// door is its recourse. ONE undo takes it. Breaks if the gesture
/// writes a world placement (a second insert, a placed badge), or the
/// fresh body opens with any other finding.
#[test]
fn a_fresh_extrude_lands_unplaced_and_raises_only_unused() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = common::rectangle_in(&mut session, 0.02, 0.01);
    let before = session.committed_doc().clone();
    let outcome = session.perform(SessionOp::AddExtrude {
        profile,
        distance: len(0.005),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [extrude] = outcome.minted[..] else {
        panic!("one insert: {:?}", outcome.minted);
    };
    assert_eq!(outcome.made, Some(extrude), "the extrude is what it made");
    assert_eq!(outcome.committed.len(), 1, "the extrude alone");
    let doc = session.committed_doc();
    assert!(matches!(doc.node(extrude), Some(Node::Extrude { .. })));
    assert!(doc.placements().is_empty(), "nothing is placed");
    assert_eq!(
        viewer::world::drawn_nodes(doc, &session.run_standing()),
        [extrude],
        "the extrude is drawn, in its own space"
    );
    assert!(
        common::row_of(&session.node_rows(), extrude)
            .placements
            .is_empty(),
        "no world badge"
    );
    session.pump();
    let report = session.checks().expect("the registry ran");
    let found: Vec<_> = report.findings.iter().map(|f| f.check).collect();
    assert_eq!(
        found,
        [pncad::document::CheckId::Unused],
        "a fresh extrude raises only `unused`: {:?}",
        report.findings
    );
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo takes the body"
    );
}

#[test]
fn the_authored_ring_survives_save_and_reload() {
    let tol = Tol::witness();
    let (mut session, _) = authored_ring(tol);
    let dir = common::tempdir("gauth1-ring");
    let path = dir.join("hollow-ring.pncad");

    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    let authored = session.committed_doc().clone();

    // Reload into the same session through the ordinary open door.
    let opened = session.perform(SessionOp::Open(path));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    assert!(
        session.committed_doc().bit_eq(&authored),
        "save → reload is bit-identity on the authored document"
    );
}

/// A different part than the ring through the same doors — rectangle
/// profile, extrude — with the volume as the oracle,
/// then save/reload (the volume bit-identical across it) and an
/// undo/redo walk over the creations. Promoted from the review lane's
/// e2e exercise.
#[test]
fn a_bracket_block_authors_saves_reloads_and_undoes() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let out = session.perform(SessionOp::NewDocument {
        name: "bracket".to_owned(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);

    // Rectangle profile → extrude: a 40 × 20 × 10 mm block.
    let (profile, extrude) = common::box_in(&mut session, [0.04, 0.02, 0.01]);
    let v = body_volume(&mut session, extrude, tol);
    let want = 0.04 * 0.02 * 0.01;
    assert!(
        ((v - want) / want).abs() < 1e-12,
        "extruded block volume: {v} vs {want}"
    );

    // Undo walks the session's actions back to the empty document, and
    // redo restores the whole of it.
    let authored = session.committed_doc().clone();
    let mut steps = 0;
    while session.perform(SessionOp::Undo).refusal.is_none() {
        steps += 1;
    }
    assert!(steps > 0, "the authoring is undoable");
    assert!(session.committed_doc().is_empty(), "back to empty");
    assert!(session.committed_doc().node(profile).is_none());
    for _ in 0..steps {
        assert!(session.perform(SessionOp::Redo).refusal.is_none());
    }
    assert!(session.committed_doc().bit_eq(&authored), "redo restores");

    // Save → reload → bit identity, and the SOLID is the same too.
    let dir = common::tempdir("gauth1-bracket");
    let path = dir.join("bracket.pncad");
    let saved = session.perform(SessionOp::Save(path.clone()));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    let opened = session.perform(SessionOp::Open(path));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    assert!(session.committed_doc().bit_eq(&authored));
    let v2 = body_volume(&mut session, extrude, tol);
    assert_eq!(v.to_bits(), v2.to_bits(), "same volume after reload");

    // The folder keeps the history: undo reaches past the open, back
    // to the empty document the authoring began from.
    let mut undone = 0;
    while session.perform(SessionOp::Undo).refusal.is_none() {
        undone += 1;
    }
    assert_eq!(
        undone, steps,
        "every authoring step is undoable after the open"
    );
    assert!(session.committed_doc().is_empty(), "back to empty");
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// The op vocabulary deliberately exceeds the chrome's templates — a
/// rectangle outer with two circle holes is spellable through
/// `AddProfile` though no form says it — and what it authors is real:
/// the extruded plate's volume matches the closed form. Promoted from
/// the review lane's e2e exercise (the disclosed loop-list deviation,
/// probed at its full scope).
#[test]
fn the_op_vocabulary_exceeds_the_chrome_templates_and_that_works() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                rectangle_at([0.0, 0.0], 0.06, 0.03).into(),
                circle_at([-0.015, 0.0], 0.005).into(),
                circle_at([0.015, 0.0], 0.005).into(),
            ],
        },
    );
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    let v = body_volume(&mut session, extrude, tol);
    let want = (0.06 * 0.03 - 2.0 * core::f64::consts::PI * 0.005 * 0.005) * 0.01;
    assert!(near(v, want), "plate with two bores: {v} vs {want}");
}

#[test]
fn new_document_mints_its_id_and_clears_the_session() {
    let tol = Tol::witness();
    let mut session = session(tol);
    // Give the session things to clear: a selection, a hover, and —
    // via Save — a backing path and its directory resolver.
    let profile = common::rectangle_in(&mut session, 0.02, 0.01);
    session.perform(SessionOp::Select(Selection::Node(profile)));
    session.perform(SessionOp::Hover(Some(Hovered::Face(synthetic_face(
        profile,
    )))));
    let dir = common::tempdir("gauth1-new");
    let saved = session.perform(SessionOp::Save(dir.join("old.pncad")));
    assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    assert!(session.path().is_some());
    assert!(session.resolve_dir().is_some(), "save bound the resolver");
    assert!(session.hover().is_some());

    let outcome = session.perform(SessionOp::NewDocument {
        name: "fresh-part".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(outcome.committed.is_empty(), "a replacement, not an edit");
    let doc = session.committed_doc();
    let fresh = doc.id();
    assert_ne!(
        fresh,
        DocumentId::derive("fresh-part"),
        "the id is minted, not derived from the typed name"
    );
    assert!(doc.is_empty(), "an empty document");
    assert_eq!(session.selection(), &Selection::None);
    assert!(session.hover().is_none(), "hover cleared");
    assert!(session.path().is_none(), "no backing file until saved");
    assert!(
        session.resolve_dir().is_none(),
        "no resolver: references refuse typed until the document is saved"
    );
    assert!(
        !session.history().can_undo(),
        "the old document's history is gone, not underneath"
    );

    // One name twice is two documents.
    let outcome = session.perform(SessionOp::NewDocument {
        name: "fresh-part".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_ne!(
        session.committed_doc().id(),
        fresh,
        "a second document of one name is a second identity"
    );
}

#[test]
fn new_document_refuses_a_blank_name_and_a_gesture_in_flight() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let outcome = session.perform(SessionOp::NewDocument {
        name: "   ".to_owned(),
    });
    assert!(
        matches!(outcome.refusal, Some(Refusal::EmptyName)),
        "{:?}",
        outcome.refusal
    );

    // Mid-gesture, every creation door refuses — and so does Open,
    // which shares NewDocument's policy (both replace the document a
    // drag is previewing against).
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], 0.01).into()],
        },
    );
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    let begun = session.perform(SessionOp::BeginGesture {
        node: extrude,
        slot: SlotId::Distance,
    });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    for op in [
        SessionOp::NewDocument {
            name: "mid-gesture".to_owned(),
        },
        SessionOp::Open(std::env::temp_dir().join("gauth1-never-read.pncad")),
        SessionOp::DrawOnFace {
            face: FaceSelection {
                name: StableName {
                    kind: EntityKind::Face,
                    node: extrude,
                    path: vec![editor_core::test_support::cap_role(
                        session.committed_doc(),
                        extrude,
                        CapEnd::End,
                        geom_core::Tol::witness(),
                    )],
                },
                node: extrude,
                body: 0,
            },
            traced: Vec::new(),
            chains: vec![common::rectangle_chain([0.0, 0.0], 0.002, 0.002)],
        },
        SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], 0.01).into()],
        },
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        },
    ] {
        let refused = session.perform(op);
        assert!(
            matches!(refused.refusal, Some(Refusal::GestureInFlight)),
            "{:?}",
            refused.refusal
        );
    }
}

#[test]
fn the_rectangle_template_is_the_rectangle_as_written() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![rectangle_at([0.005, -0.002], 0.04, 0.02).into()],
        },
    );
    // The session's only profile: its one `rectangle` step is every id
    // the document has minted.
    let doc = session.committed_doc();
    let Some(Node::Profile(minted)) = doc.node(profile) else {
        panic!("the profile is live");
    };
    assert_eq!(
        minted
            .ids
            .iter()
            .flatten()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        doc.mint().steps().collect(),
        "the profile's steps are the document's only mints"
    );
    assert_eq!(minted.ids.iter().flatten().count(), 1, "one step");
    let want = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::rectangle(0.005, -0.002, 0.04, 0.02)
                .expect("finite fields")
                .into(),
        ],
        ids: minted.ids.clone(),
        on: None,
    });
    let doc = session.committed_doc();
    assert_eq!(
        doc.node(profile).expect("the profile is live").written(doc),
        want,
        "the centre, width and height as written"
    );
}

/// **A profile with no loops is a document state**: New profile's
/// op (`SessionOp::AddProfile` with no loops) inserts it, it evaluates to the empty region, and its node row
/// is an ordinary profile row. What sweeps it refuses at its own door,
/// on its own row, in the words `EmptyProfile` has.
#[test]
fn a_profile_with_no_loops_inserts_and_what_sweeps_it_refuses() {
    use pncad::document::NodeErrorKind;
    use pncad::sweep::{ExtrudeError, RevolveError};
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(&mut session, SessionOp::AddProfile { loops: vec![] });
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        },
    );
    session.pump();
    let eval = session.evaluation().expect("evaluated");
    assert!(
        matches!(
            eval.value(profile).map(|v| &v.payload),
            Some(ValuePayload::Profile(p)) if p.validated.regions().is_empty()
        ),
        "the profile evaluates to no loops: {:?}",
        eval.node_error(profile)
    );
    let refused = |node| eval.node_error(node).map(|e| &e.kind);
    assert!(
        matches!(
            refused(extrude),
            Some(NodeErrorKind::Extrude(ExtrudeError::EmptyProfile))
        ),
        "the extrude refuses at its own door: {:?}",
        refused(extrude)
    );
    assert!(
        matches!(
            refused(revolve),
            Some(NodeErrorKind::Revolve(RevolveError::EmptyProfile))
        ),
        "the revolve refuses at its own door: {:?}",
        refused(revolve)
    );
    let rows = session.node_rows();
    assert_eq!(
        common::status_of(&rows, profile),
        viewer::nodes::RowStatus::Ok,
        "the profile's row is an ordinary row"
    );
    match common::status_of(&rows, extrude) {
        viewer::nodes::RowStatus::Failed { failure, .. } => assert!(
            failure
                .line
                .to_string()
                .contains("profile has no loops — nothing to sweep"),
            "the extrude's badge says it: {}",
            failure.line
        ),
        other => panic!("the extrude's row is its own failure: {other:?}"),
    }
}

/// A split circle's written count is the EDIT DOOR's to refuse, and a
/// profile's values are evaluation's (`[recipe.doors]`), so the sentence
/// a hand-written program gets and the sentence the template gets are
/// one sentence; no rule about them is restated in the session.
#[test]
fn profile_refusals_are_typed_at_the_door() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let states = session.history().len();

    let one_arc = session.perform(SessionOp::AddProfile {
        loops: vec![common::one_arc_circle().into()],
    });
    assert!(
        matches!(one_arc.refusal, Some(Refusal::Edit(_))),
        "{:?}",
        one_arc.refusal
    );

    // A non-finite field refuses at the literal door — which is now
    // BEFORE the op exists, not inside it. The op carries `Expr`s, and
    // an `Expr` cannot hold a non-finite value, so a session that
    // refused this would be refusing a state nothing can build: the
    // lowering is where the number is judged, and the form puts its
    // refusal on the status line.
    let non_finite = viewer::sketch::path_program(
        &[pncad::profile::Step::Rectangle {
            centre: pncad::geom_core::Point2::origin(),
            width: f64::INFINITY,
            height: 0.01,
        }],
        Notation::CANONICAL,
        &|_, _| None,
    );
    assert!(
        matches!(
            non_finite,
            Err(RecordedProgramError::Literal(
                DimensionError::NonFiniteLiteral
            ))
        ),
        "{non_finite:?}"
    );

    assert_eq!(
        session.history().len(),
        states,
        "a refused creation leaves no history state behind"
    );

    // Degenerate loops, zero and negative radius, are admitted and
    // refuse at evaluation.
    for radius in [0.0, -0.01] {
        let degenerate = session.perform(SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], radius).into()],
        });
        assert!(degenerate.refusal.is_none(), "{:?}", degenerate.refusal);
        let [profile] = degenerate.minted.as_slice() else {
            panic!("one profile minted: {:?}", degenerate.minted)
        };
        let ev = editor_core::test_support::evaluate::<f64>(
            session.committed_doc(),
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        assert!(
            ev.node_error(*profile).is_some(),
            "radius {radius} refuses at evaluation"
        );
    }
}

/// One refusal from each of the five creation doors, and none of them
/// commits an edit or leaves a history state.
#[test]
fn a_refusal_at_any_creation_door_leaves_no_history_state() {
    let tol = Tol::witness();
    let mut session = session(tol);
    // A body: no profile to extrude or revolve, and its face is on a
    // body, so the profile drawn on it refuses on its coordinates
    // instead.
    let block = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    let states = session.history().len();
    for op in [
        SessionOp::NewDocument {
            name: String::new(),
        },
        SessionOp::AddProfile {
            loops: vec![common::one_arc_circle().into()],
        },
        SessionOp::AddExtrude {
            profile: block,
            distance: len(0.01),
        },
        SessionOp::AddRevolve {
            profile: block,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        },
        // A dimensionless coordinate in a Length argument refuses at
        // the edit door, one rule for authored and hand-written
        // documents.
        SessionOp::DrawOnFace {
            face: FaceSelection {
                name: StableName {
                    kind: EntityKind::Face,
                    node: block,
                    path: vec![editor_core::test_support::cap_role(
                        session.committed_doc(),
                        block,
                        CapEnd::End,
                        geom_core::Tol::witness(),
                    )],
                },
                node: block,
                body: 0,
            },
            traced: Vec::new(),
            chains: vec![
                pncad::trace::Chain::start(scl(0.0), scl(0.0))
                    .line_to(pncad::document::ProgramTarget::Point([
                        len(0.002),
                        len(0.0),
                    ]))
                    .line_to(pncad::document::ProgramTarget::Point([
                        len(0.002),
                        len(0.002),
                    ]))
                    .line_to(pncad::document::ProgramTarget::Start),
            ],
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_some(), "the door refuses");
        assert!(outcome.committed.is_empty(), "and commits nothing");
    }
    assert_eq!(session.history().len(), states, "no history state minted");
}

#[test]
fn extrude_and_revolve_require_their_node_kinds() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.02),
        },
    );

    // The extrude door: an extrude node is not a profile, and neither
    // is an id the document never held.
    for wrong in [extrude, RecipeNodeId::new(0, 999)] {
        let refused = session.perform(SessionOp::AddExtrude {
            profile: wrong,
            distance: len(0.02),
        });
        assert!(
            matches!(
                &refused.refusal,
                Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Profile, each: None })
                    if node.id() == wrong
            ),
            "{:?}",
            refused.refusal
        );
    }

    // The revolve door's one seat: a feature or a placement is not a
    // profile. The axis is no pick — two coordinate pairs in the
    // profile's own plane — so there is no second seat to refuse.
    // A copy in the world, added to the product: a new body lands unplaced.
    let (mut session, copy) = common::world_copy_in(&session, extrude, tol);
    for wrong in [extrude, copy] {
        let refused = session.perform(SessionOp::AddRevolve {
            profile: wrong,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        });
        assert!(
            matches!(
                &refused.refusal,
                Some(Refusal::WrongNodeKind { node, wanted: NodeKindWanted::Profile, each: None })
                    if node.id() == wrong
            ),
            "{:?}",
            refused.refusal
        );
    }

    // The happy path inserts the revolve, its axis on the node itself.
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            // The frame's v is world +Y, so this is its own +y
            // through (0, 0).
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU),
        },
    );
    assert!(matches!(
        session.committed_doc().node(revolve),
        Some(Node::Revolve { .. })
    ));
}

/// A NewDocument under a held pick: a reconciling consumer hears the
/// drop, typed: the new document does not hold the picked node.
#[test]
fn reconcile_drops_the_pick_across_a_new_document() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let body = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: len(0.01),
        },
    );
    let mut seats = Seats::one(Seat::MirrorBody);
    seats.pick(session.committed_doc(), body);
    let out = session.perform(SessionOp::NewDocument {
        name: "fresh".to_owned(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let events = seats.reconcile(session.committed_doc());
    assert_eq!(events.len(), 1, "the pick dropped, loudly: {events:?}");
    assert_eq!(seats.held(0), None);
}

/// **The reported defect, end to end: a form authoring in millimetres
/// produces a document that reads back in millimetres.**
///
/// Before this, every creation op carried a bare canonical `f64`, so
/// the form's unit picker moved what was on SCREEN and nothing else:
/// the session minted a unit-less literal and the panel rendered it in
/// metres until the user reached for the panel's own picker. The op
/// vocabulary is what closed it — an `Expr` carries the notation the
/// form built it with — so this row drives the same door the chrome
/// does and asserts on what the PANEL then says, not on the op.
///
/// It walks all three shapes the report covers: a scalar slot
/// (`AddExtrude`), a vector one (`AddRevolve`, whose axis point the form
/// writes from one picker), and a profile, whose template is lowered
/// in the form's notation rather than in the session.
#[test]
fn a_form_authoring_in_millimetres_reads_back_in_millimetres() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let mm = Notation {
        length: pncad::quantity::MM,
        angle: pncad::quantity::DEG,
    };

    // The extrude button's default, written the way the chrome does:
    // the value is canonical, the notation says how it is written.
    let extrude_distance = Formula::written_length(WrittenLength::canonical_in(0.01, mm.length))
        .expect("10 mm is a length");
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                viewer::sketch::path_program(
                    &[pncad::profile::Step::Circle {
                        centre: pncad::geom_core::Point2::origin(),
                        radius: 0.005,
                    }],
                    mm,
                    &|_, _| None,
                )
                .expect("a 5 mm circle")
                .into(),
            ],
        },
    );
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: extrude_distance,
        },
    );

    let row = props::slot_rows(session.committed_doc(), extrude)
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the extrude has a distance");
    assert_eq!(
        row.unit.map(|u| u.symbol()),
        Some("mm"),
        "the panel row remembers the form's unit, with no picker touched"
    );
    assert_eq!(
        common::literal_field_text(&row, Notation::DEFAULT),
        "10",
        "and the field reads 10, not 0.01"
    );
    // The canonical value is untouched by any of it.
    assert_eq!(
        row.value
            .expect("a value")
            .one()
            .expect("one value")
            .as_f64()
            .to_bits(),
        0.01_f64.to_bits()
    );

    // The profile's literals took the same notation through the
    // template lowering — the form's job, not the session's.
    let radius = props::slot_rows(session.committed_doc(), profile)
        .into_iter()
        .find(|row| matches!(row.value, Ok(ref v) if v.one().expect("one value").as_f64() == 0.005))
        .expect("the circle's radius");
    assert_eq!(radius.unit.map(|u| u.symbol()), Some("mm"));

    // A revolve's axis line: each of its slides written in the unit it
    // was authored in, clear of the circle. And an ANGLE authored in degrees, the other half of the
    // picker pair — a right angle reads as 90, not as
    // 1.5707963267948966.
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [0.006, 0.001].map(|metres| {
                    Formula::written_length(WrittenLength::canonical_in(metres, mm.length))
                        .expect("a finite length")
                }),
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: Formula::written_angle(WrittenAngle::canonical_in(
                core::f64::consts::FRAC_PI_2,
                mm.angle,
            ))
            .expect("a right angle"),
        },
    );
    let point: Vec<props::SlotRow> = props::slot_rows(session.committed_doc(), revolve)
        .into_iter()
        .filter(|row| row.slot.dimension() == Some(Dimension::Length))
        .collect();
    assert_eq!(point.len(), 2, "the axis line's two slides");
    for row in point {
        assert_eq!(
            row.unit.map(|u| u.symbol()),
            Some("mm"),
            "each slide, not just the first"
        );
    }
    let row = props::slot_rows(session.committed_doc(), revolve)
        .into_iter()
        .find(|row| row.slot == SlotId::RevolveAngle)
        .expect("the revolve has an angle");
    assert_eq!(row.unit.map(|u| u.symbol()), Some("deg"));
    assert_eq!(common::literal_field_text(&row, Notation::DEFAULT), "90");
}

/// **From nothing to a boss on a picked face, headlessly** — the
/// gesture AUTH-1 exists for, driven through the op vocabulary alone.
///
/// A document, a square, an extrude; then the box's top cap is PICKED
/// the way the viewport picks it (a `FaceSelection` carrying the name
/// and the node whose body the ray met), `DrawOnFace` draws a footprint
/// on its chart, `AddExtrude` extrudes it off the cap and `AddBoolean`
/// fuses it on: three actions.
///
/// **The boss's own volume discriminates nothing** — a boss on the
/// bottom cap, on a side, or at the wrong height extrudes the same
/// block — so what pins it is where the boss stands in the block's
/// coordinates, asserted whole: a footprint 6 × 3 mm in its chart's
/// first quadrant spans the box whose corner is the cap's centre, its
/// height along the cap's outward normal, its long side along the
/// block's +x. A boss on the bottom cap hangs below the block; one on a
/// side spans another box; one turned spans another quadrant. The
/// union's volume is the evidence that it fused, flush.
#[test]
fn a_boss_is_authored_on_a_picked_face() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.04, 0.02, 0.01]);
    session.pump();

    // The pick, as the viewport makes it: the name, and the node whose
    // body the ray met.
    let cap = StableName {
        kind: EntityKind::Face,
        node: block,
        path: vec![editor_core::test_support::cap_role(
            session.committed_doc(),
            block,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    };
    let picked = FaceSelection {
        name: cap,
        node: block,
        body: 0,
    };
    let footprint = [0.006, 0.003, 0.004];
    let (_, boss) = common::drawn_boss(
        &mut session,
        picked,
        common::rectangle_chain([0.0, 0.0], footprint[0], footprint[1]),
        footprint[2],
    );
    let union = session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: viewer::session::BooleanSpec::Union(vec![block.into(), boss.into()]),
            relates: Vec::new(),
        },
    );
    let v = body_volume(&mut session, union, tol);
    let want = 0.04 * 0.02 * 0.01 + footprint.iter().product::<f64>();
    assert!(near(v, want), "the boss fused, flush: {v} vs {want}");

    // The boss stands ON the cap: this is what "drawn on that face"
    // means geometrically, and it is the assertion a boss on another
    // face, at another height or turned fails.
    let (lo, hi) = common::drawn::extent(&mut session, boss);
    let close = |got: [f64; 3], want: [f64; 3], what: &str| {
        for (g, w) in got.into_iter().zip(want) {
            assert!((g - w).abs() <= 1e-12, "{what}: {got:?} vs {want:?}");
        }
    };
    close(
        lo,
        [0.0, 0.0, 0.01],
        "the footprint's corner is the cap's centre, 10 mm up",
    );
    close(
        hi,
        [footprint[0], footprint[1], 0.01 + footprint[2]],
        "and the boss rises along the cap's outward normal, its long side on +x",
    );
}

/// **An add mints exactly the profile**: one node, the profile, on its
/// own plane.
#[test]
fn an_add_profile_mints_only_the_profile() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let outcome = session.perform(SessionOp::AddProfile {
        loops: vec![circle_at([0.0, 0.0], RO).into()],
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(outcome.minted.len(), 1, "{:?}", outcome.minted);
    assert!(matches!(
        session.committed_doc().node(outcome.minted[0]),
        Some(Node::Profile(_))
    ));
}

/// **A viewport pick on a revolve's body is that body, not a half**: a
/// revolve defines a body and an axis, so the pick seats its body's
/// port; the seat line says no half, and the pattern of it lands.
#[test]
fn a_viewport_picked_revolve_is_its_body_not_a_split_half() {
    use viewer::combine::{PatternOutputChoice, PatternTool};
    let tol = Tol::witness();
    let (mut session, revolve) = authored_ring(tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let mut tool = PatternTool::new();
    tool.pick_at(&doc, revolve, Some(0));
    let line = viewer::nodes::said(&viewer::seats::seat_line(
        tool.seats(),
        pncad::document::Speaker::of(&doc),
    ));
    assert!(
        !line.contains("half"),
        "a revolve is said as a split half: {line}"
    );
    let outcome = session.perform(
        tool.linear_op(
            PatternOutputChoice::Instances,
            2,
            viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
            len(0.1),
        )
        .expect("seated"),
    );
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

/// **A document made in the viewer says what it makes**: two fresh
/// boxes land unplaced and are no product until the author adds them,
/// one by one, through the one door; the product is then their copies'
/// `⊔`, and taking one out leaves the other alone. The `⊔` the product
/// read before goes with the old answer.
#[test]
fn the_product_is_what_the_author_adds_to_it() {
    let tol = Tol::witness();
    let mut session = DocSession::inline(
        pncad::document::Doc::empty_derived("viewer-product-gesture", tol),
        tol,
    );
    let big = common::xy_box_in(&mut session, [0.04, 0.02, 0.01]);
    let small = common::xy_box_in(&mut session, [0.02, 0.01, 0.006]);
    assert!(
        viewer::world::product_reads(session.committed_doc()).is_empty(),
        "nothing joins the product by being made"
    );
    for body in [big, small] {
        let outcome = session.perform(SessionOp::AddToProduct {
            node: body,
            body: None,
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    let [big, small] = [big, small].map(|body| {
        let doc = session.committed_doc();
        viewer::world::world_copy(doc, common::copy_of(doc, body)).expect("a world copy")
    });
    let doc = session.committed_doc();
    assert_eq!(viewer::world::product_reads(doc), vec![big, small]);
    let assembles = |doc: &pncad::document::Doc<pncad::document::ProfileProgram>| {
        doc.ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(pncad::document::Node::Assemble { .. })))
            .count()
    };
    assert_eq!(assembles(doc), 1, "one `⊔`, the product's");
    let bodies = vec![pncad::document::Operand::Var(small)];
    let outcome = session.perform(SessionOp::SetProduct { bodies });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let doc = session.committed_doc();
    assert_eq!(viewer::world::product_reads(doc), vec![small]);
    assert_eq!(assembles(doc), 0, "the old `⊔` went with the old answer");
}

/// **A tube is authored from nothing, then edited** (create, then
/// edit): `AddTube` inserts the one `Node::Tube` it was given and
/// nothing beside it — no placement, so it is drawn in its own space —
/// and the tube evaluates to a body. Selected, its Properties rows are
/// the tube's numbers, and a slot written there is the tube's new
/// value. Breaks if the door writes a second node, drops or rewrites
/// a number it was given, or the tube's slots are not offered.
#[test]
fn a_tube_is_inserted_alone_and_edited_in_its_slot_rows() {
    use pncad::document::TubeWindow;

    let tol = Tol::witness();
    for (window, slots) in [
        (
            TubeWindow::Full,
            vec![SlotId::TubeMajorRadius, SlotId::TubeMinorRadius],
        ),
        (
            TubeWindow::Arc {
                t0: ang(0.0),
                t1: ang(TAU / 4.0),
            },
            vec![
                SlotId::TubeMajorRadius,
                SlotId::TubeMinorRadius,
                SlotId::TubeWindowStart,
                SlotId::TubeWindowEnd,
            ],
        ),
    ] {
        let mut session = session(tol);
        let outcome = session.perform(SessionOp::AddTube {
            major_radius: len(0.02),
            window: window.clone(),
            minor_radius: len(0.005),
        });
        assert!(
            outcome.refusal.is_none(),
            "{window:?}: {:?}",
            outcome.refusal
        );
        let [tube] = outcome.minted[..] else {
            panic!("{window:?}: the tube alone: {:?}", outcome.minted)
        };
        assert_eq!(outcome.made, Some(tube), "{window:?}: the made node");
        let doc = session.committed_doc();
        let Some(Node::Tube { window: kept, .. }) = doc.node(tube) else {
            panic!("{window:?}: a tube: {:?}", doc.node(tube))
        };
        assert_eq!(
            matches!(kept, TubeWindow::Full),
            matches!(window, TubeWindow::Full),
            "{window:?}: the window kind as given: {kept:?}"
        );
        let given = |slot| match (slot, &window) {
            (SlotId::TubeMajorRadius, _) => Some(len(0.02)),
            (SlotId::TubeMinorRadius, _) => Some(len(0.005)),
            (SlotId::TubeWindowStart, TubeWindow::Arc { t0, .. }) => Some(t0.clone()),
            (SlotId::TubeWindowEnd, TubeWindow::Arc { t1, .. }) => Some(t1.clone()),
            _ => None,
        };
        for &slot in &slots {
            assert_eq!(
                doc.slot_expansion(tube, slot),
                given(slot),
                "{window:?}: {slot:?} as given"
            );
        }
        session.pump();
        let eval = session.evaluation().expect("the inline seam landed");
        assert!(
            eval.value(tube)
                .and_then(|value| value.payload.one_body().flatten())
                .is_some(),
            "{window:?}: the tube is a body: {:?}",
            eval.node_error(tube)
        );

        session.perform(SessionOp::Select(Selection::Node(tube)));
        let rows: Vec<SlotId> = session.slot_rows().iter().map(|row| row.slot).collect();
        assert_eq!(rows, slots, "{window:?}: the tube's slot rows");
        let edited = session.perform(SessionOp::SetSlot {
            node: tube,
            slot: SlotId::TubeMinorRadius,
            value: props::SlotValue::of(Dimension::Length, 0.004).expect("a length"),
        });
        assert!(edited.refusal.is_none(), "{window:?}: {:?}", edited.refusal);
        let minor_radius = session
            .committed_doc()
            .slot_expansion(tube, SlotId::TubeMinorRadius);
        assert!(
            minor_radius
                .as_ref()
                .and_then(Formula::literal_value)
                .is_some_and(|written| near(written, 0.004)),
            "{window:?}: the slot row wrote the tube's minor radius: {minor_radius:?}"
        );
    }
}

/// **A tube's radii are the tube's to refuse, not the door's**: a
/// minor radius past the major one is admitted, inserted, and refused
/// where the tube evaluates, on its own badge
/// (`NodeErrorKind::Tube`). Breaks if the door pre-checks the radii, or
/// the refusal arrives as some other kind.
#[test]
fn a_tubes_bad_radii_refuse_at_evaluation_on_its_badge() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let tube = session_insert(
        &mut session,
        SessionOp::AddTube {
            major_radius: len(0.005),
            window: pncad::document::TubeWindow::Full,
            minor_radius: len(0.02),
        },
    );
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let error = eval.node_error(tube).expect("the tube refuses");
    assert!(
        matches!(error.kind, pncad::document::NodeErrorKind::Tube(_)),
        "the tube's own refusal: {:?}",
        error.kind
    );
}

/// **A hollow tube is the tube's twin, wall and all**: `AddHollowTube`
/// inserts one `Node::HollowTube`, alone, its four numbers as given;
/// it evaluates to a body; and its slot rows are the tube's and its
/// wall. A wall as thick as the outer radius leaves no bore, which the
/// door admits and the tube refuses where it evaluates, on its own
/// badge. Breaks if the op writes a solid tube, drops the wall, or
/// pre-checks it.
#[test]
fn a_hollow_tube_is_inserted_alone_and_its_wall_refuses_at_evaluation() {
    use pncad::document::TubeWindow;

    let tol = Tol::witness();
    let mut session = session(tol);
    let outcome = session.perform(SessionOp::AddHollowTube {
        major_radius: len(0.02),
        window: TubeWindow::Full,
        minor_radius: len(0.005),
        wall: len(0.001),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [tube] = outcome.minted[..] else {
        panic!("the hollow tube alone: {:?}", outcome.minted)
    };
    let doc = session.committed_doc();
    assert!(
        matches!(
            doc.node(tube),
            Some(Node::HollowTube {
                window: TubeWindow::Full,
                ..
            })
        ),
        "a hollow ring: {:?}",
        doc.node(tube)
    );
    for (slot, given) in [
        (SlotId::TubeMajorRadius, 0.02),
        (SlotId::TubeMinorRadius, 0.005),
        (SlotId::TubeWall, 0.001),
    ] {
        assert_eq!(
            doc.slot_expansion(tube, slot),
            Some(len(given)),
            "{slot:?} as given"
        );
    }
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        eval.value(tube)
            .and_then(|value| value.payload.one_body().flatten())
            .is_some(),
        "the hollow tube is a body: {:?}",
        eval.node_error(tube)
    );
    session.perform(SessionOp::Select(Selection::Node(tube)));
    let rows: Vec<SlotId> = session.slot_rows().iter().map(|row| row.slot).collect();
    assert!(
        rows.contains(&SlotId::TubeWall),
        "the wall is a slot row: {rows:?}"
    );

    let edited = session.perform(SessionOp::SetSlot {
        node: tube,
        slot: SlotId::TubeWall,
        value: props::SlotValue::of(Dimension::Length, 0.005).expect("a length"),
    });
    assert!(edited.refusal.is_none(), "{:?}", edited.refusal);
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    let error = eval.node_error(tube).expect("a wall with no bore refuses");
    assert!(
        matches!(
            &error.kind,
            pncad::document::NodeErrorKind::Tube(tube)
                if matches!(**tube, pncad::sweep::TubeError::WallExceedsRadius { .. })
        ),
        "the wall arm: no bore is left: {:?}",
        error.kind
    );
}

/// **A loft is authored by picking its sections in skin order**: the
/// loft tool holds each node pick as the next section, withholds its
/// commit while it holds one, and commits `AddLoft` through the held
/// profiles, each later one slid a step further up the first's `z`.
/// The door inserts the one `Node::Loft`, its sections in pick order
/// and their ids minted; it evaluates to a body, and its stations and
/// degree are slot rows. The sections are picked OUT of the order they
/// were made in, so a tool that sorts its picks by node is caught.
/// Breaks if the pick order is not the skin order, the commit goes out
/// with one section, or a station is not the step read off the
/// sections' longest side.
#[test]
fn a_loft_is_picked_in_skin_order_committed_and_edited_in_its_slot_rows() {
    use pncad::document::{Axis3, StationMove};
    use viewer::combine::loft_op;
    use viewer::tools::{ToolKind, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let made = [
        common::rectangle_in(&mut session, 0.02, 0.02),
        common::rectangle_in(&mut session, 0.01, 0.01),
        common::rectangle_in(&mut session, 0.02, 0.01),
    ];
    // Picked in the order 3, 1, 2 of their making: the skin follows the
    // picks, not the nodes' ids.
    let sections = [made[2], made[0], made[1]];
    let mut tools = Tools::new();
    tools.open(ToolKind::Loft);
    let pick = |tools: &mut Tools, session: &DocSession, node| {
        let notices = tools.feed(
            session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Node(node))],
        );
        assert!(
            notices.is_empty(),
            "a section pick says nothing: {notices:?}"
        );
    };
    pick(&mut tools, &session, sections[0]);
    let one = tools.loft().expect("the loft tool is open").sections();
    assert!(
        matches!(
            one,
            Err(viewer::seats::SeatError::OnlyOne {
                seat: Seat::LoftSection
            })
        ),
        "one section is withheld, as one and not as none: {one:?}"
    );
    assert_eq!(
        one.map(|_| ()).map_err(|fault| fault.to_string()),
        Err("one loft section picked: pick a second".to_owned()),
        "the withheld commit's reason"
    );
    for &node in &sections[1..] {
        pick(&mut tools, &session, node);
    }
    let (first, then) = tools
        .loft()
        .expect("the loft tool is open")
        .sections()
        .expect("three sections");
    assert_eq!(first, sections[0], "the first pick is the first section");
    assert_eq!(then, sections[1..], "the later picks, in pick order");

    let op = loft_op(
        first,
        &then,
        Some(0.02),
        pncad::document::LoftMatch::InOrder,
        Notation::CANONICAL,
    )
    .expect("the steps are lengths");
    assert!(
        tools.commits_open_tool(&op),
        "the loft is the loft tool's edit"
    );
    assert!(op.selects_what_it_makes(), "the loft is selected once made");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let [loft] = outcome.minted[..] else {
        panic!("the loft alone: {:?}", outcome.minted)
    };
    let doc = session.committed_doc();
    let read: Vec<_> = doc
        .operand_reads(loft)
        .into_iter()
        .map(|read| (read.seat, read.reaches))
        .collect();
    assert_eq!(
        read,
        sections
            .iter()
            .enumerate()
            .map(|(i, &node)| (pncad::document::OperandSlot::Section(i), vec![node]))
            .collect::<Vec<_>>(),
        "the sections read the picked profiles, in skin order"
    );
    let Some(loft_node @ Node::Loft { then: stations, .. }) = doc.node(loft) else {
        panic!("a loft: {:?}", doc.node(loft))
    };
    assert_eq!(
        loft_node
            .loft_section_ids()
            .map(|ids| ids.iter().all(Option::is_some)),
        Some(true),
        "every section's id is minted"
    );
    for (k, section) in stations.iter().enumerate() {
        let [StationMove::Slide { along, .. }] = section.station[..] else {
            panic!("section {}: one slide: {:?}", k + 1, section.station)
        };
        assert_eq!(along, Axis3::Z, "section {}: along the first's z", k + 1);
    }
    session.pump();
    let eval = session.evaluation().expect("the inline seam landed");
    assert!(
        eval.value(loft)
            .and_then(|value| value.payload.one_body().flatten())
            .is_some(),
        "the loft is a body: {:?}",
        eval.node_error(loft)
    );

    session.perform(SessionOp::Select(Selection::Node(loft)));
    let rows = session.slot_rows();
    let slides: Vec<_> = rows
        .iter()
        .filter(|row| matches!(row.slot, SlotId::StationSlide { .. }))
        .collect();
    assert_eq!(slides.len(), 2, "one slide row per later section: {rows:?}");
    for (k, row) in slides.iter().enumerate() {
        let want = 0.005 * (k + 1) as f64;
        let doc = session.committed_doc();
        let written = doc
            .slot_expansion(loft, row.slot)
            .as_ref()
            .and_then(Formula::literal_value);
        assert!(
            written.is_some_and(|written| near(written, want)),
            "section {}'s slide is {want}: {written:?}",
            k + 1
        );
    }
    assert!(
        rows.iter().any(|row| row.slot == SlotId::VDegree),
        "the degree is a slot row: {rows:?}"
    );
}

/// **A loft's step is a quarter of its sections' longest side at one
/// figure**, and each station reads as a whole number of steps: three
/// steps of 0.7 mm are 2.1 mm, with no float noise after them.
#[test]
fn a_lofts_step_is_read_off_its_sections() {
    use pncad::quantity::MM;
    use viewer::combine::{loft_op, loft_step};
    for (longest, want) in [(None, 0.01), (Some(0.08), 0.02), (Some(0.0028), 0.0007)] {
        assert!(near(loft_step(longest, MM), want), "{longest:?}: {want}");
    }
    let node = |at| pncad::document::RecipeNodeId::new(0, at);
    let op = loft_op(
        node(1),
        &[node(2), node(3), node(4)],
        Some(0.0028),
        pncad::document::LoftMatch::InOrder,
        Notation::DEFAULT,
    );
    let Ok(SessionOp::AddLoft { then, .. }) = op else {
        panic!("a loft: {op:?}")
    };
    let written: Vec<_> = then
        .iter()
        .map(|(_, station)| match &station[..] {
            [pncad::document::StationMove::Slide { by, .. }] => by.literal_value(),
            other => panic!("one slide: {other:?}"),
        })
        .collect();
    assert_eq!(written, [Some(0.0007), Some(0.0014), Some(0.0021)]);
}

/// **A loft section whose profile is deleted leaves the tool's list**,
/// loudly: the survival step drops it with a `PickLost` naming the loft
/// section, and the sections after it close up. Breaks if a deleted
/// section is carried to the commit, or dropped silently.
#[test]
fn a_deleted_loft_section_leaves_the_tool_loudly() {
    use viewer::tools::{ToolKind, ToolNotice, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let [a, b, c] = [0.02, 0.01, 0.015].map(|side| common::rectangle_in(&mut session, side, side));
    let mut tools = Tools::new();
    tools.open(ToolKind::Loft);
    let picks: Vec<SessionOp> = [a, b, c]
        .map(|node| SessionOp::Select(Selection::Node(node)))
        .into();
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &picks,
    );
    let out = session.perform(SessionOp::DeleteNode { node: b });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let notices = tools.reconcile(session.committed_doc(), None);
    assert!(
        matches!(
            &notices[..],
            [ToolNotice::Seated {
                tool: ToolKind::Loft,
                event: viewer::seats::SeatEvent::PickLost {
                    seat: Seat::LoftSection,
                    node,
                },
            }] if node.id() == b
        ),
        "the deleted section is dropped, said: {notices:?}"
    );
    assert_eq!(
        tools.loft().expect("still open").picks(),
        vec![a, c],
        "the sections after it close up"
    );
}

/// A cap of the extrude `body`, picked on its own drawn body.
fn cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId, end: CapEnd) -> FaceSelection {
    FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::cap_role(
                doc,
                body,
                end,
                geom_core::Tol::witness(),
            )],
        },
        node: body,
        body: 0,
    }
}

/// **A shell is authored by picking the faces it opens, in order, on
/// one body**: the shell tool holds each face pick after the last; a
/// held face picked again closes, and picked once more opens LAST; a
/// face on another body is refused without touching what it holds.
/// The picks are the start cap then the end cap — NOT sorted order
/// (`CapEnd` orders the end before the start), so a tool or a door that
/// sorted the faces as a set would commit them the other way round.
/// The commit inserts one `Node::Shell` whose stored faces are the picks
/// in pick order, at the default millimetre wall, selects it, and its
/// wall is the selection's slot row. Breaks if the tool or the door
/// sorts the faces, the toggle restores a face to its old place, the
/// tool takes a face of a second body, or the shell is not selected.
#[test]
fn a_shell_opens_its_picked_faces_in_pick_order() {
    use viewer::facelist::FaceListEvent;
    use viewer::tools::{ToolKind, ToolNotice, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let other = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    let mut tools = Tools::new();
    tools.open(ToolKind::Shell);
    let pick = |tools: &mut Tools, face: FaceSelection| {
        tools.feed(
            session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            &[SessionOp::Select(Selection::Face(face))],
        )
    };
    let shell = |tools: &Tools| tools.shell().expect("the shell tool is open").faces.faces();
    let (end, start) = (
        cap(session.committed_doc(), block, CapEnd::End),
        cap(session.committed_doc(), block, CapEnd::Start),
    );
    assert!(
        end.name < start.name,
        "the end cap sorts first, so start-then-end is not sorted order"
    );
    // [A, B, A] with A the start cap: A closes, leaving B.
    for face in [start.clone(), end.clone(), start.clone()] {
        let notices = pick(&mut tools, face);
        assert!(notices.is_empty(), "a face pick says nothing: {notices:?}");
    }
    assert_eq!(
        shell(&tools),
        std::slice::from_ref(&end.name),
        "[A, B, A] holds B"
    );
    // B closed and opened again goes last too: [start, end].
    for face in [end.clone(), start.clone(), end.clone()] {
        let notices = pick(&mut tools, face);
        assert!(notices.is_empty(), "{notices:?}");
    }
    assert_eq!(
        shell(&tools),
        [start.name.clone(), end.name.clone()],
        "a face picked once more opens last, so the held order is the pick order"
    );
    let notices = pick(&mut tools, cap(session.committed_doc(), other, CapEnd::End));
    assert!(
        matches!(
            &notices[..],
            [ToolNotice::Shell(FaceListEvent::OtherTarget { .. })]
        ),
        "a face on another body is refused, typed: {notices:?}"
    );
    assert_eq!(
        shell(&tools),
        [start.name.clone(), end.name.clone()],
        "and the held faces stand"
    );

    let op = viewer::shelltool::op(tools.shell().expect("the shell tool is open"), len(0.001))
        .expect("a body is held");
    assert!(
        tools.commits_open_tool(&op),
        "the shell is the shell tool's edit"
    );
    assert!(
        op.selects_what_it_makes(),
        "the shell is selected once made"
    );
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let made = outcome.made.expect("the shell");
    let doc = session.committed_doc();
    let Some(Node::Shell { open, .. }) = doc.node(made) else {
        panic!("a shell: {:?}", doc.node(made))
    };
    let stored = doc
        .selection(open.opening().expect("an opened shell").faces)
        .expect("the shell reads a selection");
    assert_eq!(
        stored.names,
        [start.name, end.name],
        "the faces as picked, in pick order"
    );
    assert_eq!(
        doc.slot_expansion(made, SlotId::ShellThickness),
        Some(len(0.001)),
        "the wall as given"
    );
}

/// **A held face the landed body no longer has leaves the list,
/// loudly, and the rest keep their order**: with three faces held, one
/// a name the body's landed table does not carry (what an upstream
/// edit that removes a face leaves behind), the survival step drops it
/// with a `FacesLost` naming it and counting the two kept, which stay
/// in pick order. Nothing is asked before a run lands. Breaks if a
/// stranded face is carried to the commit, dropped silently, or the
/// survivors are reordered.
#[test]
fn a_held_face_the_body_no_longer_has_leaves_the_shell_tool_loudly() {
    use viewer::facelist::FaceListEvent;
    use viewer::tools::{ToolKind, ToolNotice, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let (start, end) = (
        cap(session.committed_doc(), block, CapEnd::Start),
        cap(session.committed_doc(), block, CapEnd::End),
    );
    let stranded = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: [CapEnd::Start, CapEnd::End]
                .map(|end| {
                    editor_core::test_support::cap_role(
                        session.committed_doc(),
                        block,
                        end,
                        geom_core::Tol::witness(),
                    )
                })
                .into(),
        },
        ..start.clone()
    };
    let mut tools = Tools::new();
    tools.open(ToolKind::Shell);
    let picks: Vec<SessionOp> = [start.clone(), stranded.clone(), end.clone()]
        .map(|face| SessionOp::Select(Selection::Face(face)))
        .into();
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &picks,
    );
    assert!(
        tools.reconcile(session.committed_doc(), None).is_empty(),
        "nothing landed: not asked"
    );
    session.pump();
    let notices = tools.reconcile(session.committed_doc(), session.landed_pair());
    match &notices[..] {
        [ToolNotice::Shell(FaceListEvent::FacesLost { names, kept, .. })] => {
            assert_eq!(names, &[stranded.name], "the stranded face, named");
            assert_eq!(*kept, 2, "two faces kept");
        }
        other => panic!("one FacesLost: {other:?}"),
    }
    assert_eq!(
        tools.shell().expect("the shell tool is open").faces.faces(),
        [start.name.clone(), end.name.clone()],
        "the survivors in pick order"
    );
    // A graph pick while faces are held takes nothing, and says why.
    let notices = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(block))],
    );
    assert!(
        matches!(
            &notices[..],
            [ToolNotice::Shell(FaceListEvent::FacesHeld { picked, .. })] if *picked == block
        ),
        "a graph pick with faces held is refused, typed: {notices:?}"
    );
    assert_eq!(
        tools.shell().expect("the shell tool is open").faces.faces(),
        [start.name, end.name],
        "and the faces stand"
    );
}

/// **A shell opening no face is the sealed hollow, and the tool makes
/// one from a graph pick**: with nothing held its commit is withheld for
/// the body, in the panel's words; a graph pick holds the body with no
/// face, and the commit inserts a shell that evaluates to a body
/// smaller than the box. Breaks if the tool needs a face to commit, or
/// the door refuses an empty face list.
#[test]
fn a_tree_pick_shells_the_body_sealed() {
    use viewer::tools::{ToolKind, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.02]);
    let mut tools = Tools::new();
    tools.open(ToolKind::Shell);
    let none = viewer::shelltool::op(tools.shell().expect("the shell tool is open"), len(0.001));
    assert!(
        matches!(
            &none,
            Err(viewer::seats::SeatError::Empty {
                seat: Seat::ShelledBody
            })
        ),
        "nothing held: {none:?}"
    );
    assert_eq!(
        none.map(|_| ()).map_err(|fault| fault.to_string()),
        Err("no shelled body picked yet".to_owned())
    );
    let notices = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(block))],
    );
    assert!(notices.is_empty(), "{notices:?}");
    let op = viewer::shelltool::op(tools.shell().expect("the shell tool is open"), len(0.001))
        .expect("the body is held");
    assert_eq!(
        tools
            .shell()
            .expect("the shell tool is open")
            .faces
            .target(),
        Some(viewer::facelist::FacesOn::Whole(block)),
        "a graph pick holds the node whole, not a body of it"
    );
    let SessionOp::AddShell { target, open, .. } = &op else {
        panic!("the shell op: {op:?}")
    };
    assert_eq!((*target, open), (block, &None), "the body, no face");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let made = outcome.made.expect("the shell");
    let whole = body_volume(&mut session, block, tol);
    let hollow = body_volume(&mut session, made, tol);
    assert!(
        hollow > 0.0 && hollow < whole,
        "a sealed hollow is less material than the box: {hollow} of {whole}"
    );
}

/// **The shelled body deleted takes the tool's picks with it, loudly**:
/// the survival step drops the body and its faces with a `TargetLost`
/// that counts them, and the commit waits for a body again. Breaks if a
/// deleted body is carried to the commit, or dropped silently.
#[test]
fn a_deleted_shelled_body_leaves_the_tool_loudly() {
    use viewer::facelist::FaceListEvent;
    use viewer::tools::{ToolKind, ToolNotice, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let mut tools = Tools::new();
    tools.open(ToolKind::Shell);
    let _ = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(cap(
            session.committed_doc(),
            block,
            CapEnd::End,
        )))],
    );
    let out = session.perform(SessionOp::DeleteNode { node: block });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let notices = tools.reconcile(session.committed_doc(), None);
    assert!(
        matches!(
            &notices[..],
            [ToolNotice::Shell(FaceListEvent::TargetLost {
                faces: 1,
                ..
            })]
        ),
        "the body and its one face dropped, said: {notices:?}"
    );
    let shell = &tools.shell().expect("the shell tool is open").faces;
    assert_eq!(shell.target(), None);
    assert!(shell.faces().is_empty());
}

/// **A live shell's open faces re-pick on its input as it stood, after
/// the insert, and land**: a box shelled open at its top. At the
/// document's end the `+x` wall a person clicks is the shell's; with
/// the re-pick tool open on the shell's open faces the picture stands
/// before the shell (`SessionOp::ShowBefore`), the same ray meets the
/// box's own wall, and the shell is open there instead: one `SetShellOpen`,
/// and more material left, the side being the smaller opening.
///
/// *Breaks if* the picture does not stand before the shell while the
/// tool is open, or the re-pick writes anything but the open faces.
#[test]
fn a_live_shells_open_faces_re_pick_on_its_input_as_it_stood() {
    use viewer::tools::{ToolKind, Tools};

    let tol = Tol::witness();
    let mut session = session(tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    session.pump();
    let top = common::displayed_face_at(
        &session,
        &common::plate_index(&session),
        &common::down_at(0.0, 0.0),
    );
    let mut tools = Tools::new();
    tools.open(ToolKind::Shell);
    let held = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(top))],
    );
    assert!(held.is_empty(), "{held:?}");
    let op = viewer::shelltool::op(tools.shell().expect("the shell tool is open"), len(0.001))
        .expect("the body is held");
    let shell = session_insert(&mut session, op);
    tools.close();
    let open_top = body_volume(&mut session, shell, tol);
    let side_ray = common::along_x(-1.0, 0.0, 0.005);
    assert_ne!(
        common::displayed_face_at(&session, &common::plate_index(&session), &side_ray).node,
        block,
        "at the document's end the wall is the shell's"
    );

    crate::re_pick_holds_its_read::assert_opens_on_what_it_reads(&session, &["faces"]);
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            shell,
            pncad::document::OperandSlot::Open,
            session.tol(),
        )
        .expect("a shell's open faces re-pick"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    let side = common::displayed_face_at(&session, &common::plate_index(&session), &side_ray);
    assert_eq!(
        side.node, block,
        "standing before the shell, the wall is the box's"
    );
    let held = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Face(side))],
    );
    assert!(held.is_empty(), "{held:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a face is held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        matches!(
            &outcome.committed[..],
            [pncad::document::DocEdit::SetShellOpen {
                node,
                open: pncad::document::ShellOpen::Faces(opening),
                ..
            }] if *node == shell && opening.mode == pncad::topo::OpeningMode::Flat
        ),
        "one write of the shell's open faces, its walls ending as they did: {:?}",
        outcome.committed
    );
    let open_side = body_volume(&mut session, shell, tol);
    assert!(
        open_side > open_top,
        "the side is the smaller opening: {open_side} vs {open_top}"
    );
}

/// **An extrude's profile re-picks onto another profile, and the solid
/// follows**: a 10 × 10 mm square extruded 10 mm, its profile re-picked
/// through the re-pick tool onto a 20 × 10 mm rectangle picked in the
/// tree. The commit is one `SetParam`; the extrude's volume doubles, and
/// the document saves and reloads bit for bit.
///
/// *Breaks if* a profile seat's pick is written as anything but the
/// profile read whole.
#[test]
fn an_extrudes_profile_re_picks_and_the_solid_follows() {
    use viewer::tools::Tools;

    let tol = Tol::witness();
    let mut session = session(tol);
    let square = common::rectangle_in(&mut session, 0.01, 0.01);
    let extrude = session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile: square,
            distance: len(0.01),
        },
    );
    let wide = common::rectangle_in(&mut session, 0.02, 0.01);
    let before = body_volume(&mut session, extrude, tol);

    let mut tools = Tools::new();
    tools.open_repick(
        viewer::combine::RepickTool::aimed(
            session.committed_doc(),
            extrude,
            pncad::document::OperandSlot::Profile,
            session.tol(),
        )
        .expect("an extrude's profile re-picks"),
    );
    common::stand_as_the_tool_does(&mut session, &tools);
    let declined = tools.feed(
        session.committed_doc(),
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(wide))],
    );
    assert!(declined.is_empty(), "{declined:?}");
    let op = tools
        .repick()
        .expect("the re-pick tool is open")
        .op(session.committed_doc(), session.evaluation())
        .expect("a profile is held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        matches!(
            &outcome.committed[..],
            [pncad::document::DocEdit::SetParam {
                node,
                slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Profile),
                ..
            }] if *node == extrude
        ),
        "one write of the extrude's profile: {:?}",
        outcome.committed
    );
    let after = body_volume(&mut session, extrude, tol);
    assert!(
        near(after, 2.0 * before),
        "the solid is the wide rectangle's: {after} vs {before}"
    );
    tools.close();
    common::stand_as_the_tool_does(&mut session, &tools);
    common::saves_and_reloads_bit_for_bit(&mut session, "repick-profile");
}

/// **A revolve over a profile that failed draws no axis, and its
/// profile stands in.** The axis drawn is the revolve's own `axis`
/// output (`revolve_axes`, through `bound_pose`), which a revolve
/// poisoned by its profile never answers, so there is no axis to draw;
/// the profile is drawn as the loops it wrote all the same
/// (`sketch::committed`). Two circles crossing fail the profile.
///
/// *Breaks if* an axis is drawn from a value the revolve never made, or
/// the failed profile is not drawn in its place.
#[test]
fn a_revolve_over_a_failed_profile_draws_no_axis_and_its_profile_stands_in() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![
                circle_at([R, 0.0], RO).into(),
                circle_at([R, RO], RO).into(),
            ],
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU / 4.0),
        },
    );
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    assert!(
        ev.value(profile).is_none(),
        "the premise: the two circles cross and the profile fails"
    );
    let display = session.display_view();
    assert!(
        viewer::sketch::revolve_axes(doc, ev, revolve, &display, 1e-4, tol).is_empty(),
        "no axis: the revolve answered none"
    );
    let drawn = viewer::sketch::committed(doc, ev, 1e-4, None);
    assert!(
        (drawn.drawn.iter()).any(|outline| outline.node == profile
            && matches!(outline.kind, viewer::sketch::OutlineDrawing::StandIn(_))
            && outline.loops.len() == 2),
        "the profile stands in as its two circles: {:?}",
        drawn.drawn
    );
}

/// **A revolve's axis is drawn while it or its profile is selected**:
/// on the profile's plane, along the axis its `axis` output answers,
/// spanning the profile's extent along it — here the free profile's
/// `+y` through its origin, beside a circle at `x = R` of radius `RO` —
/// and turning right-handed for a positive angle. Nothing else selected
/// draws it.
#[test]
fn a_revolves_axis_is_drawn_on_its_profiles_plane() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU / 4.0),
        },
    );
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let display = session.display_view();
    let axes = |selected| viewer::sketch::revolve_axes(doc, ev, selected, &display, 1e-4, tol);
    for selected in [revolve, profile] {
        let [axis] = &axes(selected)[..] else {
            panic!(
                "one axis while {selected:?} is selected: {:?}",
                axes(selected)
            )
        };
        let [tail, head] = axis.ends;
        for end in [tail, head] {
            assert!(
                end.x.abs() < 1e-12 && end.z.abs() < 1e-12,
                "on the line x = 0 of the profile's plane z = 0: {end:?}"
            );
        }
        assert!(
            tail.y < -RO && head.y > RO && tail.y > -2.0 * RO && head.y < 2.0 * RO,
            "running +y across the circle's span with a margin: {tail:?} to {head:?}"
        );
        assert!(axis.right_handed, "a positive angle turns right-handed");
        assert!(
            (axis.normal.z.abs() - 1.0).abs() < 1e-12,
            "square to the profile's plane: {:?}",
            axis.normal
        );
    }
    let block = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([0.0, 0.0], RO).into()],
        },
    );
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    assert!(
        viewer::sketch::revolve_axes(doc, ev, block, &session.display_view(), 1e-4, tol).is_empty(),
        "a profile no revolve reads draws no axis"
    );
}

/// **The turn arrow runs the way the revolve's angle evaluates**: a
/// negative angle turns left-handed about the axis (the kernel turns a
/// positive one right-handed, `sweep::revolve`), so the three-quarter
/// arc about the head ends on the far side of the profile's plane from
/// where a positive angle's does — from the plane's in-plane square
/// `p = n × d`, a right-handed turn of 270° ends at `−n`, a left-handed
/// one at `+n`, a fixed number of pixels out.
#[test]
fn a_revolves_turn_arrow_follows_its_evaluated_angle() {
    use viewer::camera::Camera;
    use viewer::input::ViewportSize;
    let tol = Tol::witness();
    let pane = ViewportSize {
        width_px: 1280.0,
        height_px: 720.0,
    };
    let camera = Camera::new(
        pncad::geom_core::Point3::origin(),
        0.2,
        core::f64::consts::FRAC_PI_6,
        core::f64::consts::FRAC_PI_4,
        core::f64::consts::FRAC_PI_4,
        0.2,
    )
    .expect("a camera");
    let view = viewer::screen::view_of(&camera, pane).expect("a view");
    for (angle, right_handed) in [(TAU / 4.0, true), (-TAU / 4.0, false)] {
        let mut session = session(tol);
        let profile = session_insert(
            &mut session,
            SessionOp::AddProfile {
                loops: vec![circle_at([R, 0.0], RO).into()],
            },
        );
        let revolve = session_insert(
            &mut session,
            SessionOp::AddRevolve {
                profile,
                axis: pncad::document::Pose2Def::moved(
                    pncad::document::SketchAxis::X,
                    [len(0.0), len(0.0)],
                    Formula::turn_over(4).expect("a quarter turn"),
                ),
                angle: ang(angle),
            },
        );
        session.pump();
        let (doc, ev) = session.landed_pair().expect("landed");
        let display = session.display_view();
        let [axis] = &viewer::sketch::revolve_axes(doc, ev, revolve, &display, 1e-4, tol)[..]
        else {
            panic!("one axis");
        };
        assert_eq!(axis.right_handed, right_handed, "angle {angle}");
        let head = axis.ends[1];
        let r = view
            .screen_metres_at(head, viewer::sketch::AXIS_TURN_PX)
            .expect("a length");
        let arc = viewer::sketch::RevolveAxis::polylines(axis, Some(view))
            .into_iter()
            .find(|line| line.len() > 2)
            .expect("the turn's arc");
        let (n, _) = axis.normal.direction_and_length();
        let start = arc[0] - head;
        let end = *arc.last().expect("an end") - head;
        let p = (axis.ends[1] - axis.ends[0]).direction_and_length().0;
        let p = n.cross(p);
        assert!(
            (start - p * r).norm() < 1e-9 * r,
            "the arc starts at p, {r} m out: {start:?}"
        );
        let want = if right_handed { n * -r } else { n * r };
        assert!(
            (end - want).norm() < 1e-9 * r,
            "angle {angle}: the arc ends at {want:?}, not {end:?}"
        );
    }
}

/// **The turn arrow reads the angle as it evaluates, not as it is
/// written**: a revolve whose angle is written `-a`, `a` holding a
/// quarter turn, turns left-handed. Its slot reads a formula, which has
/// no number of its own to read off; a bare `a` would not do, since its
/// slot reads the free variable itself, whose number is written.
#[test]
fn a_revolve_angle_written_as_a_negated_variable_turns_left_handed() {
    let tol = Tol::witness();
    let a = pncad::document::VarName::new("a").expect("a name");
    let (doc, _) = common::edited(
        &Doc::empty_derived("negated-angle", tol),
        pncad::document::DocEdit::DeclareVar {
            name: a.clone(),
            def: pncad::document::VarDecl::Free(pncad::document::FreeVar::continuous(
                Dimension::Angle,
                core::f64::consts::FRAC_PI_2,
            )),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: Formula::neg(Formula::named(a, Dimension::Angle)).expect("-a"),
        },
    );
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    assert!(ev.value(revolve).is_some(), "the revolve builds");
    let display = session.display_view();
    let [axis] = &viewer::sketch::revolve_axes(doc, ev, revolve, &display, 1e-4, tol)[..] else {
        panic!("one axis");
    };
    assert!(!axis.right_handed, "-a = -90°: left-handed");
}

/// **A revolve's axis is drawn as its profile's outline is shown**:
/// free-moved, the profile carries its axis with it, square to the
/// plane the move left it on; its toggle off, the axis goes with it.
#[test]
fn a_revolves_axis_is_carried_and_hidden_with_its_profile() {
    let tol = Tol::witness();
    let mut session = session(tol);
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![circle_at([R, 0.0], RO).into()],
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU / 4.0),
        },
    );
    session.pump();
    let axes = |session: &DocSession| {
        let (doc, ev) = session.landed_pair().expect("landed");
        viewer::sketch::revolve_axes(doc, ev, revolve, &session.display_view(), 1e-4, tol)
    };
    let [still] = &axes(&session)[..] else {
        panic!("one axis")
    };
    let shift = 0.25;
    // A quarter turn about `x`, then `shift` up: the profile's plane
    // stands upright, its normal along the space's `-y`.
    let moved = pncad::document::rotate_by_turns_then_translate(
        [1.0, 0.0, 0.0],
        pncad::geom_core::Turns::quarters(1),
        [0.0, 0.0, shift],
        common::band(),
    )
    .expect("a frame");
    for op in [
        SessionOp::BeginFreeMove { node: profile },
        SessionOp::PreviewFreeMove {
            node: profile,
            frame: moved.into(),
        },
        SessionOp::CommitFreeMove { node: profile },
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    let [carried] = &axes(&session)[..] else {
        panic!("one axis, moved")
    };
    for (was, now) in still.ends.iter().zip(&carried.ends) {
        let want = pncad::geom_core::Point3::new(was.x, -was.z, was.y + shift);
        assert!(
            (*now - want).norm() < 1e-12,
            "an end is carried by the move: {now:?}, not {want:?}"
        );
    }
    assert!(
        (carried.normal.y.abs() - 1.0).abs() < 1e-12,
        "square to the plane the move left it on: {:?}",
        carried.normal
    );
    let outcome = session.perform(SessionOp::SetBodyOn {
        node: profile,
        on: false,
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        axes(&session).is_empty(),
        "the profile hidden, its axis is drawn nowhere"
    );
}

/// **A revolve's axis is drawn where a copy stands its profile**: a
/// profile drawn on a block's top cap stands in the block's space, and
/// with the block and the revolve each placed into the world a shift
/// along `x` away, that space is shown only through the copies, so each
/// axis is drawn there: the axis as drawn before the copies, carried by
/// the shift.
#[test]
fn a_revolves_axis_is_drawn_where_a_copy_stands_its_profile() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("axis-on-a-copy", tol);
    let (doc, section) = common::inserted(&doc, common::rectangle([0.0, 0.0], 0.04, 0.04), tol);
    let (doc, block) = common::inserted(
        &doc,
        Node::Extrude {
            profile: section.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let top = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    let profile = session_insert(
        &mut session,
        SessionOp::DrawOnFace {
            face: top,
            traced: Vec::new(),
            chains: vec![common::rectangle_chain([0.004, 0.004], 0.006, 0.004)],
        },
    );
    let revolve = session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
            angle: ang(TAU / 4.0),
        },
    );
    session.pump();
    assert_eq!(
        session.committed_doc().node_space(profile),
        session.committed_doc().node_space(block),
        "premise: the profile stands in the block's space"
    );
    let axes = |session: &DocSession| {
        let (doc, ev) = session.landed_pair().expect("landed");
        viewer::sketch::revolve_axes(doc, ev, revolve, &session.display_view(), 1e-4, tol)
    };
    let [own] = &axes(&session)[..] else {
        panic!("one axis, where the block's space is shown")
    };
    let shift = 0.5;
    let (doc, _) = common::placed_at(session.committed_doc(), block, [shift, 0.0, 0.0], tol);
    // `common::placed_at`, the revolve's body port read by name: a
    // revolve answers its axis too.
    let (doc, copy) = common::inserted(
        &doc,
        common::world_place(pncad::document::Operand::output(revolve, 0)),
        tol,
    );
    let doc = common::pin(
        &doc,
        copy,
        &editor_core::test_support::shift([shift, 0.0, 0.0]),
        &pncad::document::EvalOptions::default(),
        tol,
    );
    let mut placed = common::inline_without_door(doc, tol);
    placed.pump();
    let carried = axes(&placed);
    assert!(!carried.is_empty(), "an axis is drawn on the copies");
    for axis in &carried {
        for (now, was) in axis.ends.iter().zip(&own.ends) {
            let want = pncad::geom_core::Point3::new(was.x + shift, was.y, was.z);
            assert!(
                (*now - want).norm() < 1e-12,
                "an end is carried by its copy: {now:?}, not {want:?}"
            );
        }
        assert!(
            (axis.normal - own.normal).norm() < 1e-12,
            "a shift leaves the axis's normal: {:?}",
            axis.normal
        );
    }
}
