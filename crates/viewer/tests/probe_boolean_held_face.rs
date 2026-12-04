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
    let by = viewer::frame::landed_speaker(session.landed_pair());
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
    panic!("PROBE DUMP\n{}", probe(doc, a, b, BooleanOp::Subtract, tol));
}

#[test]
fn probe_a_refused_subtract_of_two_picked_unplaced_bodies_and_its_held_face() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    panic!("PROBE DUMP\n{}", probe(doc, a, b, BooleanOp::Subtract, tol));
}

#[test]
fn probe_a_refused_intersect_of_two_picked_unplaced_bodies_and_its_held_face() {
    let tol = Tol::witness();
    let (doc, a, b) = two_unplaced_bodies(tol);
    panic!(
        "PROBE DUMP\n{}",
        probe(doc, a, b, BooleanOp::Intersect, tol)
    );
}

fn probe(
    doc: Doc<ProfileProgram>,
    a: RecipeNodeId,
    b: RecipeNodeId,
    op: BooleanOp,
    tol: Tol,
) -> String {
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
    log
}
