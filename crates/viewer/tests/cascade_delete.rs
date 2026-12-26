//! **Deleting a feature out of a chain-shaped model.**
//!
//! The die is the shape this suite is about: a blank, twenty-one
//! placed pips subtracted one boolean at a time, and two fillets over
//! the result. Every node in that chain but the outermost is an input
//! to something, so `DocEdit::DeleteNode` alone can delete exactly one
//! node in the whole document — the reason a user reports that
//! deleting a feature is impossible.
//!
//! The recipe SHAPE is what these rows are about, so they build it
//! from cheap geometry rather than loading the tour's gallery file:
//! the gallery is a generated artifact, and a test that reads one is
//! pinned to whether somebody has run the demo. The cascade is a
//! statement about the document, so the rows about it evaluate nothing:
//! the session's inline evaluator only runs inside `pump` (placing each
//! pip reads the blank's geometry, which is the fixture's evaluation,
//! not the session's). The rows on what a delete leaves standing do.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use pncad::document::{
    Doc, DocEdit, Node, Operand, OperandSlot, ProfileProgram, RecipeNodeId, cascade_delete_order,
};
use pncad::geom_core::Tol;
use pncad::prelude::{RoleSeg, StableName};
use viewer::session::{BooleanSpec, DocSession, Repicked, SessionOp};

/// How many pips the fixture cuts — the die's own count, which is what
/// makes the label sentence this suite pins a realistic one.
const PIPS: usize = 21;

/// A die-shaped recipe: `PIPS` booleans in a chain, each subtracting
/// one placed pip from the last, under two stacked fillets.
struct Die {
    doc: Doc<ProfileProgram>,
    /// The pip placements — inputs to the chain, each reading the
    /// blank's geometry and the pip's.
    placements: Vec<RecipeNodeId>,
    /// The subtraction chain, in order.
    booleans: Vec<RecipeNodeId>,
    /// The inner and outer fillet, in that order.
    fillets: [RecipeNodeId; 2],
}

fn die_shaped(tol: Tol) -> Die {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("cascade-die", tol);
    let (doc, blank_profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, blank) = common::inserted(
        &doc,
        Node::Extrude {
            profile: blank_profile.into(),
            distance: common::len(0.04),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, pip_profile) = common::square_profile(&doc, 0.004, tol);
    let (mut doc, pip) = common::inserted(
        &doc,
        Node::Extrude {
            profile: pip_profile.into(),
            distance: common::len(0.004),
            slide: pncad::document::straight(),
        },
        tol,
    );
    // Every pip placed against the blank first — a placement reads the
    // blank's geometry, so each is placed over a document that holds no
    // boolean yet — then the chain.
    let mut placements = Vec::new();
    for i in 0..PIPS {
        let dx = 0.001 * f64::from(u32::try_from(i).expect("a small index"));
        let (next, placed) = crate::fixture::slid(doc, blank, pip, [dx, 0.0, 0.0]);
        doc = next;
        placements.push(placed);
    }
    let mut booleans = Vec::new();
    let mut body = blank;
    for &placed in &placements {
        let (next, cut) = common::inserted(
            &doc,
            Node::Subtract {
                from: body.into(),
                tool: placed.into(),
            },
            tol,
        );
        doc = next;
        booleans.push(cut);
        body = cut;
    }
    // One edge-shaped name each: an edge set holds at least one, and
    // nothing here evaluates, so it need not resolve.
    let edge = |node| {
        vec![pncad::prelude::StableName {
            kind: pncad::prelude::EntityKind::Edge,
            node,
            path: Vec::new(),
        }]
    };
    let (doc, inner) = common::inserted(
        &doc,
        Node::fillet(body, common::len(0.001), edge(body)),
        tol,
    );
    let (doc, outer) = common::inserted(
        &doc,
        Node::fillet(inner, common::len(0.0005), edge(inner)),
        tol,
    );
    Die {
        doc,
        placements,
        booleans,
        fillets: [inner, outer],
    }
}

/// The live node ids, sorted — a document's identity for these rows.
fn live(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    let mut ids = doc.ids().to_vec();
    ids.sort_unstable();
    ids
}

/// Deleting a boolean out of the middle of the chain takes exactly the
/// nodes downstream of it — the rest of the chain and both fillets —
/// and leaves everything that merely FED it alone.
#[test]
fn a_mid_chain_delete_takes_exactly_the_downstream_cone() {
    let tol = Tol::witness();
    let die = die_shaped(tol);
    let cut = 10;
    let target = die.booleans[cut];

    // The order the operation applies: consumers first, target last.
    let mut expected = vec![die.fillets[1], die.fillets[0]];
    expected.extend(die.booleans[cut..].iter().rev().copied());
    assert_eq!(
        cascade_delete_order(&die.doc, target),
        expected,
        "the cone is the rest of the chain plus both fillets, consumers first"
    );

    let before = live(&die.doc);
    let mut session = DocSession::inline(die.doc.clone(), tol);
    let outcome = session.perform(SessionOp::DeleteNode { node: target });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(
        outcome.committed.len(),
        expected.len(),
        "one edit per node the cone holds"
    );

    let after = session.committed_doc();
    for &gone in &expected {
        assert!(after.node(gone).is_none(), "node {gone:?} is gone");
    }
    for (i, &kept) in die.booleans.iter().enumerate().take(cut) {
        assert!(
            after.node(kept).is_some(),
            "boolean {i} is upstream and stays"
        );
    }
    for (i, &placed) in die.placements.iter().enumerate() {
        assert!(
            after.node(placed).is_some(),
            "pip {i}'s placement only FED the cut and stays: a cut deleted \
             continues nothing (DM6)"
        );
    }
    assert_eq!(
        after.ids().len(),
        before.len() - expected.len(),
        "nothing else moved"
    );

    // The whole cascade is ONE history state, hence one undo.
    assert_eq!(session.history().len(), 2, "root plus one action");
    assert!(session.history().can_undo());

    // And one undo restores all of it.
    let out = session.perform(SessionOp::Undo);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        live(session.committed_doc()),
        before,
        "one undo brings the whole cone back"
    );
    assert!(
        session.history().can_redo(),
        "and redo can take it away again"
    );
}

/// A feature nothing depends on still takes the single-edit path: one
/// edit in the outcome.
#[test]
fn deleting_a_leaf_commits_exactly_one_edit() {
    let tol = Tol::witness();
    let die = die_shaped(tol);
    let outer = die.fillets[1];
    assert_eq!(cascade_delete_order(&die.doc, outer), vec![outer]);

    let mut session = DocSession::inline(die.doc, tol);
    let outcome = session.perform(SessionOp::DeleteNode { node: outer });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(outcome.committed, vec![DocEdit::DeleteNode { id: outer }]);
}

/// The button states the cost before it is paid: the count is in the
/// LABEL, and the hover breaks it down by kind.
#[test]
fn the_delete_affordance_names_the_count_and_the_kinds() {
    let tol = Tol::witness();
    let die = die_shaped(tol);
    let session = DocSession::inline(die.doc, tol);

    let leaf = session.delete_affordance(die.fillets[1]);
    assert_eq!(leaf.label, "Delete Fillet");
    assert_eq!(
        leaf.hover, None,
        "nothing depends on it, so nothing to warn"
    );

    let mid = session.delete_affordance(die.booleans[10]);
    assert_eq!(mid.label, "Delete Subtract and 12 dependent features");
    assert_eq!(
        mid.hover.as_deref(),
        Some("Also deletes 12 features that depend on it: 10 × Subtract, 2 × Fillet"),
        "grouped by kind, most numerous first"
    );

    // The blank is under the entire chain: everything but the pips and
    // their placements goes with it.
    let blank_cascade = session.delete_affordance(die.booleans[0]);
    assert_eq!(
        blank_cascade.label,
        "Delete Subtract and 22 dependent features"
    );

    // A fillet continues its input, so its reader is handed over and
    // nothing goes with it; the reader selects an edge the fillet
    // minted, which no hand-over can return to the chain.
    let inner = session.delete_affordance(die.fillets[0]);
    assert_eq!(
        inner.label, "Delete Fillet, stranding 1 name",
        "the outer fillet is handed to the chain, not deleted"
    );
    assert_eq!(
        inner.hover.as_deref(),
        Some("Strands 1 name that the document keeps and that resolves to nothing until rebound")
    );

    // Singular reads as singular: a pip's cut continues its target once
    // the pip goes, so the cut alone goes with it.
    let one = session.delete_affordance(die.placements[3]);
    assert_eq!(
        one.label,
        "Delete copy 4 of Extrude and 1 dependent feature"
    );
    assert_eq!(
        one.hover.as_deref(),
        Some("Also deletes 1 feature that depends on it: 1 × Subtract")
    );
}

/// A saved cascade is the document's state: the file holds the
/// document the cascade left, and its reopened history starts there.
#[test]
fn a_saved_cascade_reopens_as_its_document() {
    let tol = Tol::witness();
    let die = die_shaped(tol);
    let target = die.booleans[10];
    let mut session = DocSession::inline(die.doc, tol);
    assert!(
        session
            .perform(SessionOp::DeleteNode { node: target })
            .refusal
            .is_none()
    );

    let dir = common::tempdir("cascade-delete");
    let file = dir.join("die.pncad");
    assert!(
        session
            .perform(SessionOp::Save(file.clone()))
            .refusal
            .is_none(),
        "the cascaded document saves, so it is valid"
    );

    let mut reopened = DocSession::inline(die_shaped(tol).doc, tol);
    assert!(reopened.perform(SessionOp::Open(file)).refusal.is_none());
    assert_eq!(
        live(reopened.committed_doc()),
        live(session.committed_doc()),
        "the reopened document is the one that was saved"
    );
    assert_eq!(
        reopened.history().len(),
        session.history().len(),
        "the opened document, with the history the folder keeps"
    );
    assert!(reopened.history().can_undo(), "undo reaches past the open");
}

/// A 40 mm blank with a row of four through-pins, each its own cut: the
/// blank, the pins and the cuts.
struct Drilled {
    doc: Doc<ProfileProgram>,
    blank: RecipeNodeId,
    pins: Vec<RecipeNodeId>,
    cuts: Vec<RecipeNodeId>,
}

fn drilled(tol: Tol) -> Drilled {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("cascade-drilled", tol);
    let prism = |doc: Doc<ProfileProgram>, side: f64, height: f64| {
        let (doc, profile) = common::square_profile(&doc, side, tol);
        let node = Node::Extrude {
            profile: profile.into(),
            distance: common::len(height),
            slide: pncad::document::straight(),
        };
        common::inserted(&doc, node, tol)
    };
    let (doc, blank) = prism(doc, 0.04, 0.02);
    let (mut doc, pin) = prism(doc, 0.002, 0.04);
    let mut pins = Vec::new();
    for i in 0..4 {
        let x = 0.004 * f64::from(i) - 0.006;
        let (next, placed) = crate::fixture::slid(doc, blank, pin, [x, 0.0, -0.01]);
        doc = next;
        pins.push(placed);
    }
    let mut cuts = Vec::new();
    let mut body = blank;
    for &placed in &pins {
        let node = Node::Subtract {
            from: body.into(),
            tool: placed.into(),
        };
        let (next, cut) = common::inserted(&doc, node, tol);
        doc = next;
        cuts.push(cut);
        body = cut;
    }
    Drilled {
        doc,
        blank,
        pins,
        cuts,
    }
}

/// `node`'s names for the blank's upright edges, however many bodies
/// carried them in.
fn uprights(session: &DocSession, node: RecipeNodeId, blank: RecipeNodeId) -> Vec<StableName> {
    let run = session.evaluation().expect("a landed run");
    pncad::select::all_edges(run, node)
        .into_iter()
        .filter(|name| {
            let mut at: &StableName = name;
            while let [RoleSeg::From { of, .. }] = at.path.as_slice() {
                at = of;
            }
            at.node == blank && matches!(at.path.as_slice(), [RoleSeg::LateralEdge(_)])
        })
        .collect()
}

/// Every node of the committed document has a value in the landed run.
#[track_caller]
fn all_build(session: &mut DocSession) {
    session.pump();
    let run = session.evaluation().expect("a landed run");
    for id in session.committed_doc().ids() {
        assert!(
            run.stand(id).is_ok(),
            "{id} builds: {:?}",
            run.node_error(id)
        );
    }
}

/// **A pin deleted from the middle of a chain takes its own cut, and the
/// chain past it builds.** The button's words count that cut alone, and
/// nothing is left broken that it does not say.
#[test]
fn a_pin_deleted_mid_chain_leaves_the_cuts_past_it_standing() {
    let tol = Tol::witness();
    let of = drilled(tol);
    let mut session = DocSession::inline(of.doc, tol);
    all_build(&mut session);
    let said = session.delete_affordance(of.pins[1]);
    assert_eq!(
        said.label,
        "Delete copy 2 of Extrude and 1 dependent feature"
    );
    let outcome = session.perform(SessionOp::DeleteNode { node: of.pins[1] });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.committed_doc().node(of.cuts[1]).is_none());
    assert!(session.committed_doc().node(of.cuts[3]).is_some());
    all_build(&mut session);
}

/// **A fillet put into the chain by hand and deleted leaves the document
/// as it was**, and it builds.
#[test]
fn a_fillet_put_into_a_chain_and_deleted_leaves_it_as_it_was() {
    let tol = Tol::witness();
    let of = drilled(tol);
    let was = of.doc.clone();
    let mut session = DocSession::inline(of.doc, tol);
    all_build(&mut session);
    let edge = uprights(&session, of.cuts[1], of.blank)[0].clone();
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: of.cuts[1],
            radius: common::len(0.001),
            selection: vec![edge],
        },
    );
    let outcome = session.perform(SessionOp::Repick {
        node: of.cuts[2],
        slot: OperandSlot::From,
        pick: Repicked::Read(fillet.into()),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    all_build(&mut session);
    let outcome = session.perform(SessionOp::DeleteNode { node: fillet });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let doc = session.committed_doc();
    assert_eq!(doc.ids(), was.ids());
    for id in was.ids() {
        assert_eq!(doc.node(id), was.node(id), "{id}");
    }
    all_build(&mut session);
}

/// **A union left with one body hands on the names that later features
/// hold of it**: a fillet of the union, and a chamfer of the fillet, each
/// at an edge of the body that stays. The button says that nothing is
/// stranded, and both build.
#[test]
fn a_member_deleted_from_a_union_strands_nothing_further_on() {
    let tol = Tol::witness();
    let of = drilled(tol);
    let mut session = DocSession::inline(of.doc, tol);
    let union = common::session_insert(
        &mut session,
        SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![
                Operand::Node(of.blank).into(),
                Operand::Node(of.pins[0]).into(),
            ]),
            relates: Vec::new(),
        },
    );
    all_build(&mut session);
    let edge = uprights(&session, union, of.blank)[0].clone();
    let fillet = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: union,
            radius: common::len(0.001),
            selection: vec![edge],
        },
    );
    all_build(&mut session);
    let edge = uprights(&session, fillet, of.blank)[1].clone();
    let chamfer = common::session_insert(
        &mut session,
        SessionOp::AddChamfer {
            target: fillet,
            distance: common::len(0.001),
            selection: vec![edge],
        },
    );
    all_build(&mut session);
    // The pin goes, and with it the union and the first cut.
    assert_eq!(session.delete_affordance(of.pins[0]).stranded, 0);
    let outcome = session.perform(SessionOp::DeleteNode { node: of.pins[0] });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.committed_doc().node(union).is_none());
    assert!(session.committed_doc().node(chamfer).is_some());
    all_build(&mut session);
}
