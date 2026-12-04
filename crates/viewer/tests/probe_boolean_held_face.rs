//! **Probe (VNEWS, measure only): a boolean of two picked world copies
//! that refuses, and what the held face pick says afterwards**
//! (`work/vnews/a-subtraction-of-two-picked-parts-refuses-its-face-as-not-in-the-document.md`).
//!
//! Through the session doors the GUI uses: two bodies placed in the
//! world, a viewport-style face pick on each (the name the pick index
//! gives the patch, on the drawn copy), each fed to the boolean tool as
//! `Tools::feed` feeds it (`seat_node`, `seat_body`), then the tool's
//! one commit. The geometry refuses (`CoincidentShell`, the same pair
//! `failure_site` uses).
#![cfg(feature = "app")]
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::fmt::Write as _;

use crate::common;
use pncad::document::{Bodies, BodyRead, Doc, Node, Operand, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::topo::BooleanOp;
use viewer::combine::BooleanTool;
use viewer::session::{DocSession, FaceSelection, Selection, SessionOp, Standing};

const SIDE: f64 = 0.02;

fn block(
    doc: &Doc<ProfileProgram>,
    at: [f64; 2],
    [w, h]: [f64; 2],
    depth: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, profile) = common::inserted(doc, common::rectangle(at, w, h), tol);
    common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(depth),
        },
        tol,
    )
}

/// A pocketed block and a plain block, each placed into the world: the
/// document and the two `Place`s.
fn two_world_copies(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc = Doc::empty_derived("probe-boolean-held-face", tol);
    let (doc, plain) = block(&doc, [0.0, 0.0], [SIDE, SIDE], SIDE, tol);
    let (doc, raw) = block(&doc, [0.0, 0.0], [0.004, 0.004], SIDE / 2.0, tol);
    // The pocket joins the block's space (each extrude has its own).
    let (doc, pocket) = crate::fixture::slid(doc, plain, raw, [0.001, 0.015, 0.0]);
    let (doc, pocketed) = common::inserted(
        &doc,
        Node::Subtract {
            from: plain.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(pocket))]),
        },
        tol,
    );
    let (doc, a) = common::world_copy(&doc, pocketed, tol);
    let (doc, b) = common::world_copy(&doc, plain, tol);
    (doc, a, b)
}

fn first_face(session: &DocSession, node: RecipeNodeId) -> FaceSelection {
    let index = common::plate_index(session);
    let id = *index
        .ids_of_node(node)
        .first()
        .expect("the copy draws a patch");
    FaceSelection {
        name: index.name_of(id).expect("a drawn patch is named").clone(),
        node,
        body: 0,
    }
}

fn said(session: &DocSession) -> String {
    let standing = session.standing();
    // As `pane::properties::standing_ui` speaks it.
    let by = viewer::frame::landed_speaker(session.landed_pair()).or_held(session.selection_said());
    let words = match standing.unresolved() {
        Some(pncad::select::Resolution::Indeterminate(cause)) => {
            viewer::app::indeterminate_wording("face", cause, by)
        }
        Some(other) => format!("{other:?}"),
        None => "(resolves, or nothing to say)".to_owned(),
    };
    let (kind, standing_dbg) = match &standing {
        Standing::Face { resolution, .. } => ("face", format!("{resolution:?}")),
        other => ("other", format!("{other:?}")),
    };
    format!(
        "selection={:?}\n  standing[{kind}]={standing_dbg}\n  tone={:?}\n  words={words}",
        session.selection(),
        standing.tone()
    )
}

/// A pocketed block and a plain block, each in its own space and drawn
/// unplaced, as the GUI draws a freshly made body: the document and the
/// two bodies.
fn two_unplaced_bodies(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc = Doc::empty_derived("probe-boolean-held-face-unplaced", tol);
    let (doc, plain) = block(&doc, [0.0, 0.0], [SIDE, SIDE], SIDE, tol);
    let (doc, raw) = block(&doc, [0.0, 0.0], [0.004, 0.004], SIDE / 2.0, tol);
    let (doc, pocket) = crate::fixture::slid(doc, plain, raw, [0.001, 0.015, 0.0]);
    let (doc, pocketed) = common::inserted(
        &doc,
        Node::Subtract {
            from: plain.into(),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::from(pocket))]),
        },
        tol,
    );
    let (doc, other) = block(&doc, [0.0, 0.0], [SIDE, SIDE], SIDE, tol);
    (doc, pocketed, other)
}

#[test]
fn probe_a_refused_boolean_of_two_picked_copies_and_its_held_face() {
    let tol = Tol::witness();
    let (doc, a, b) = two_world_copies(tol);
    let (log, held) = probe(doc, a, b, BooleanOp::Subtract, tol);
    assert!(
        held.live(),
        "MEASURED: the held face still resolves after the refused boolean\n{log}"
    );
}

#[test]
fn probe_a_refused_subtract_of_two_picked_unplaced_bodies_and_its_held_face() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    let (log, held) = probe(doc, a, b, BooleanOp::Subtract, tol);
    assert!(
        held.live(),
        "MEASURED: the held face still resolves after the refused boolean\n{log}"
    );
}

#[test]
fn probe_a_refused_intersect_of_two_picked_unplaced_bodies_and_its_held_face() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    let (log, held) = probe(doc, a, b, BooleanOp::Intersect, tol);
    assert!(
        held.live(),
        "MEASURED: the held face still resolves after the refused boolean\n{log}"
    );
}

fn probe(
    doc: Doc<ProfileProgram>,
    a: RecipeNodeId,
    b: RecipeNodeId,
    op: BooleanOp,
    tol: Tol,
) -> (String, Standing) {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let mut log = String::new();
    writeln!(log, "op={op:?} a={a} b={b}").ok();

    let mut tool = BooleanTool::new();
    tool.set_operation(op);
    for node in [a, b] {
        let face = first_face(&session, node);
        writeln!(log, "pick on {node}: {face:?}").ok();
        let pick = Selection::Face(face);
        let outcome = session.perform(SessionOp::Select(pick.clone()));
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let doc = session.committed_doc().clone();
        tool.pick_at(&doc, pick.seat_node().expect("a node"), pick.seat_body());
    }
    writeln!(log, "before commit: {}", said(&session)).ok();
    let spec = tool.spec().expect("seated");
    let ops = vec![SessionOp::AddBoolean { spec }];
    let outcome = session.perform(ops[0].clone());
    let made = outcome.made;
    writeln!(
        log,
        "commit: made={made:?} refusal={:?} minted={:?}",
        outcome.refusal, outcome.minted
    )
    .ok();
    writeln!(log, "after commit, before pump: {}", said(&session)).ok();
    session.pump();
    writeln!(log, "after pump: {}", said(&session)).ok();

    let committed = session.committed_doc();
    let (landed_doc, run) = session.landed_pair().expect("landed");
    writeln!(
        log,
        "committed holds a={} b={}; landed doc holds a={} b={}; landed==committed {}",
        committed.node(a).is_some(),
        committed.node(b).is_some(),
        landed_doc.node(a).is_some(),
        landed_doc.node(b).is_some(),
        *landed_doc == *committed
    )
    .ok();
    writeln!(
        log,
        "run.usable(a)={:?} run.usable(b)={:?}",
        run.usable(a).err(),
        run.usable(b).err()
    )
    .ok();
    if let Some(made) = made {
        writeln!(
            log,
            "made node: {:?}\n  error: {:?}",
            committed.node(made),
            run.node_error(made).map(|e| e.spoken(committed, run))
        )
        .ok();
    }
    let status = viewer::frame::frame_status(
        &[],
        &ops,
        outcome.refusal.as_ref(),
        pncad::document::Speaker::of(committed),
    );
    writeln!(log, "frame_status of the commit batch: {status:?}").ok();
    let rows = viewer::tree::rows(committed, Some(run), &viewer::parts::PartFiles::default());
    for row in &rows {
        writeln!(log, "row {:?}: {:?}", row.id, row.status).ok();
    }
    for id in common::authored_ids(committed) {
        writeln!(log, "node {id}: {:?}", committed.node(id)).ok();
    }
    (log, session.standing())
}

/// The unplaced subtract refused, then a pick on the picture as it now
/// stands (the failed node's stand-in), then: (a) nothing, (b) an undo,
/// (c) the boolean tool's second commit (an intersect) of the picks
/// taken off the stand-in.
#[test]
fn probe_a_pick_on_a_failed_booleans_stand_in_then_undo_or_recommit() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let mut log = String::new();
    let spec = viewer::session::BooleanSpec::Subtract {
        from: a.into(),
        tool: vec![b.into()],
    };
    let outcome = session.perform(SessionOp::AddBoolean { spec });
    session.pump();
    // The `Place` the commit wrote to bring `b` into `a`'s space
    // (`session::in_one_space`), minted before the boolean itself.
    let inserted = outcome.minted[0];
    writeln!(
        log,
        "first commit: made={:?} minted={:?} refusal={:?}",
        outcome.made, outcome.minted, outcome.refusal
    )
    .ok();
    let index = common::plate_index(&session);
    let mut drawn = Vec::new();
    for id in common::authored_ids(session.committed_doc()) {
        let ids = index.ids_of_node(id);
        if !ids.is_empty() {
            writeln!(
                log,
                "drawn node {id} ({:?}): {} patches, stands in for {:?}",
                format!("{:?}", session.committed_doc().node(id))
                    .chars()
                    .take(24)
                    .collect::<String>(),
                ids.len(),
                index.stands_in_for(id, 0)
            )
            .ok();
            drawn.push(id);
        }
    }
    let mut picks = Vec::new();
    for &node in &drawn {
        let face = first_face(&session, node);
        writeln!(log, "stand-in pick on {node}: {face:?}").ok();
        picks.push(face);
    }
    // (a) the last pick, held.
    let last = picks.last().expect("something is drawn").clone();
    session.perform(SessionOp::Select(Selection::Face(last.clone())));
    session.pump();
    writeln!(log, "(a) held stand-in pick: {}", said(&session)).ok();
    let snapshot = session.committed_doc().clone();

    // (c) the tool's second commit, from the stand-in picks.
    let mut tool = BooleanTool::new();
    tool.set_operation(BooleanOp::Intersect);
    for face in &picks {
        let pick = Selection::Face(face.clone());
        session.perform(SessionOp::Select(pick.clone()));
        tool.pick_at(&snapshot, face.node, Some(face.body));
    }
    match tool.spec() {
        Ok(spec) => {
            let outcome = session.perform(SessionOp::AddBoolean { spec });
            writeln!(
                log,
                "(c) second commit: made={:?} refusal={:?}",
                outcome.made, outcome.refusal
            )
            .ok();
            writeln!(log, "(c) before pump: {}", said(&session)).ok();
            session.pump();
            writeln!(log, "(c) after pump: {}", said(&session)).ok();
            if let (Some(made), Some(run)) = (outcome.made, session.evaluation()) {
                writeln!(
                    log,
                    "(c) error: {:?}",
                    run.node_error(made)
                        .map(|e| e.spoken(session.committed_doc(), run))
                )
                .ok();
            }
            session.perform(SessionOp::Undo);
            session.pump();
        }
        Err(e) => {
            writeln!(log, "(c) tool refused to form: {e:?}").ok();
        }
    }

    // (b) undo the first commit, holding a stand-in pick.
    session.perform(SessionOp::Select(Selection::Face(last)));
    session.pump();
    writeln!(log, "(b) before undo: {}", said(&session)).ok();
    let outcome = session.perform(SessionOp::Undo);
    writeln!(log, "(b) undo refusal={:?}", outcome.refusal).ok();
    writeln!(log, "(b) after undo, before pump: {}", said(&session)).ok();
    session.pump();
    writeln!(log, "(b) after undo, after pump: {}", said(&session)).ok();
    let held = session.standing();
    assert!(
        matches!(
            held.unresolved(),
            Some(pncad::select::Resolution::Indeterminate(cause))
                if cause.standing == pncad::document::NodeStanding::NotInDocument { node: inserted }
        ),
        "MEASURED (VNEWS row): after the undo the held stand-in pick is \
         Indeterminate(NotInDocument) of the Place the refused commit inserted\n{log}"
    );
    assert_eq!(
        held.tone(),
        viewer::frame::Tone::Actionable,
        "drawn red\n{log}"
    );
    let words = said(&session);
    assert!(
        words.contains("Place")
            && words.contains("is not a node of the document this evaluation ran over"),
        "{log}"
    );
}

/// The unplaced subtract refused, a pick on the inserted `Place`'s
/// stand-in, then the failed boolean deleted.
#[test]
fn probe_a_pick_on_a_failed_booleans_stand_in_then_the_boolean_deleted() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let mut log = String::new();
    let outcome = session.perform(SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Subtract {
            from: a.into(),
            tool: vec![b.into()],
        },
    });
    session.pump();
    let made = outcome.made.expect("the boolean is written");
    let place = outcome.minted[0];
    let face = first_face(&session, place);
    session.perform(SessionOp::Select(Selection::Face(face)));
    session.pump();
    writeln!(log, "held stand-in pick: {}", said(&session)).ok();
    let outcome = session.perform(SessionOp::DeleteNode { node: made });
    writeln!(
        log,
        "delete: refusal={:?} committed={}",
        outcome.refusal,
        outcome.committed.len()
    )
    .ok();
    session.pump();
    writeln!(
        log,
        "after delete: place held={} {}",
        session.committed_doc().node(place).is_some(),
        said(&session)
    )
    .ok();
    assert!(
        session.committed_doc().node(place).is_some() && session.standing().live(),
        "MEASURED: deleting the failed boolean keeps the inserted Place, and the pick on it resolves\n{log}"
    );
}
