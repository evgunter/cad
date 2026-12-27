//! **A placement's target is its own property, and no mate changes it**
//! (Ev, `[ev]` PR 6600; `crates/viewer/README.md`, the placement
//! section): the placement editor's first row is the target, "into:
//! <space>", and re-seating it is the one edit that changes a
//! placement's target — a live change, one `SetBundle` carrying it, one
//! undo step. Every door that re-targets a placement uses that edit: the
//! row, Add to the product, and Into a space of its own, a door's change
//! over a copy whose own constraints read its space held in that copy's
//! editor; the combine re-targets nothing. The held cross-space `to` and its "Into <space>"
//! are `place_live`'s rows.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{
    AuthoredNode, Bodies, BodyRead, Doc, Maintenance, Node, Operand, ProfileProgram, RecipeNodeId,
    SolvedPoses, VarId, stand,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use viewer::nodes::RowStatus;
use viewer::placement::PlacementEditor;
use viewer::session::{BooleanSpec, DocSession, PlaceTarget, Refusal, SessionOp};

/// The bolt: 5 × 5 × 20 mm.
const BOLT: [f64; 3] = [0.005, 0.005, 0.02];
/// The plate: 40 × 40 × 5 mm.
const PLATE: [f64; 3] = [0.04, 0.04, 0.005];

/// `body`'s cap face at `end`, by the name the extrude gives it.
fn cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

/// One Place of `body` into its own space, landed.
fn placed(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, "bracket");
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made.expect("a copy")
}

/// `node` inserted by hand: a fresh landed session and the node.
fn with(session: &DocSession, node: AuthoredNode, tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, id) = viewer::test_support::inserted(session.committed_doc(), node, tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    (session, id)
}

/// The bolt, and two copies of it Placed in its own space, copy 2
/// resting on copy 1's top cap: the session, the bolt, and the copies.
fn mated_bolts(tag: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let [start, end] =
        [CapEnd::Start, CapEnd::End].map(|end| cap(session.committed_doc(), bolt, end));
    common::commit_mate(
        &mut session,
        SessionOp::AddMate {
            placement: c2,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(bolt), vec![start]),
                Operand::select(Operand::Node(c1), vec![end]),
            )),
            values: Vec::new(),
        },
    );
    (session, bolt, c1, c2)
}

/// The editor's change offered as the panel offers it.
// The door answers the session's own `Refusal`, whatever its width.
#[allow(clippy::result_large_err)]
fn offered(session: &DocSession, tool: &mut PlacementEditor) -> Option<SessionOp> {
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.offer(doc, ev, session.tol(), |op| session.bundle_door(op))
}

/// Where `placement`'s copy stands in its space.
fn stands(
    session: &DocSession,
    placement: RecipeNodeId,
) -> Option<pncad::geom_core::RigidMotion<f64>> {
    let (doc, ev) = session.landed_pair().expect("landed");
    SolvedPoses::of(doc, ev).relative(placement)
}

/// Whether two frames agree to well inside the witness tolerance.
fn near(a: &pncad::geom_core::RigidMotion<f64>, b: &pncad::geom_core::RigidMotion<f64>) -> bool {
    a.linear()
        .to_cols_array()
        .iter()
        .flatten()
        .chain(&a.origin().to_array())
        .zip(
            b.linear()
                .to_cols_array()
                .iter()
                .flatten()
                .chain(&b.origin().to_array()),
        )
        .all(|(x, y)| (x - y).abs() < 1e-9)
}

/// `placement` as authored.
fn held(doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> Option<AuthoredNode> {
    doc.node(placement).map(|node| node.authored(doc))
}

/// `placement`'s bundle as authored.
fn bundle(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
) -> Vec<pncad::document::Constraint<pncad::document::Formula>> {
    match held(doc, placement) {
        Some(Node::Place { constraints, .. }) => constraints,
        other => panic!("{placement:?} is a placement: {other:?}"),
    }
}

/// **Place carries its target, and the row re-targets in one step**:
/// Place names the body's own space; re-seating the editor's first row
/// at the world is one `SetBundle` carrying the target, one history
/// state, every value keeping its number; one undo takes it back.
/// Setting the target back in the draft restores it (it writes
/// nothing), and setting it back once landed restores the placement.
#[test]
fn the_target_row_re_targets_a_placement_in_one_step() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("target-row", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    let plate = common::xy_box_in(&mut session, PLATE);
    session.pump();
    let own = session
        .committed_doc()
        .node_space(bolt)
        .expect("the bolt is in a space");
    assert_ne!(
        own,
        VarId::WORLD,
        "premise: a construction is in a space of its own"
    );
    let op = common::place_named(session.committed_doc(), bolt, "bracket");
    assert_eq!(
        op,
        SessionOp::Place {
            body: bolt.into(),
            target: Operand::Var(own),
            name: None,
        },
        "the viewer's Place names the body's own space"
    );
    let copy = placed(&mut session, bolt);
    let lift = common::placed_with(&mut session, copy, &common::slides([0.0, 0.0, 0.01]));
    assert!(session.perform(lift).refusal.is_none());
    session.pump();
    let before = session.committed_doc().clone();
    let was = stands(&session, copy).expect("the copy stands");

    // In the draft: the world, then back where it is, writes nothing.
    let mut tool = PlacementEditor::edit(session.committed_doc(), copy).expect("a placement");
    assert_eq!(
        tool.target(),
        Some(&PlaceTarget::space(own)),
        "into: the bolt's space"
    );
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    assert!(
        tool.closing_loses().is_some(),
        "a target change is a change"
    );
    tool.set_target(PlaceTarget::space(own));
    assert!(
        tool.closing_loses().is_none(),
        "setting the target back restores the draft"
    );
    assert_eq!(offered(&session, &mut tool), None, "and it writes nothing");

    // A body picked after "pick a body" names its space, and seats no mate.
    let with_plate = session.committed_doc();
    tool.pick_target();
    assert!(tool.picking_target());
    let picked = tool.pick(
        with_plate,
        viewer::session::FaceSelection {
            name: cap(session.committed_doc(), plate, CapEnd::End),
            node: plate,
            body: 0,
        },
    );
    assert!(picked.is_none(), "the pick is taken: {picked:?}");
    assert_eq!(
        tool.target(),
        with_plate
            .node_space(plate)
            .map(PlaceTarget::space)
            .as_ref(),
        "the picked body's space"
    );
    assert!(tool.rows().is_empty(), "no mate row is seated");
    assert!(!tool.picking_target(), "one pick names the target");

    // Landed: one `SetBundle` carrying the target, one undo step.
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    let op = offered(&session, &mut tool).expect("the change passes");
    assert!(
        matches!(&op, SessionOp::SetBundle { target, constraints, base, .. }
            if *target == PlaceTarget::space(VarId::WORLD) && *constraints == base.constraints),
        "one SetBundle, the target its one change: {op:?}"
    );
    let states = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(session.history().len(), states + 1, "one history state");
    assert_eq!(session.committed_doc().node_space(copy), Some(VarId::WORLD));
    assert_eq!(
        bundle(session.committed_doc(), copy),
        bundle(&before, copy),
        "every value keeps its number"
    );
    let now = stands(&session, copy).expect("the copy stands");
    assert!(near(&now, &was), "on the world's axes: {now:?} vs {was:?}");
    let mut back = PlacementEditor::edit(session.committed_doc(), copy).expect("a placement");
    back.set_target(PlaceTarget::space(own));
    let op = offered(&session, &mut back).expect("back passes");
    assert!(session.perform(op).refusal.is_none());
    session.pump();
    assert_eq!(
        held(session.committed_doc(), copy),
        held(&before, copy),
        "setting the target back restores the placement"
    );
    for step in 0..2 {
        let undone = session.perform(SessionOp::Undo);
        assert!(
            undone.refusal.is_none(),
            "undo {step}: {:?}",
            undone.refusal
        );
    }
    assert!(
        session.committed_doc().bit_eq(&before),
        "each change was one undo step"
    );
}

/// **A re-target holds on a mate reading the old space, until it is
/// struck**: copy 2 rests on copy 1 in the bolt's space; its target set
/// to the world, its mate still reads the bolt's space, so the copy
/// would not stand and the door holds the change
/// (`Refusal::PlacementFails`), the row marked. "Remove the 1 that reads
/// <old space>" is one change, its freed values measured where the copy
/// stood, and the whole lands as one step.
#[test]
fn a_re_target_holds_on_an_old_space_mate_until_it_is_struck() {
    let tol = Tol::witness();
    let (mut session, _, _, c2) = mated_bolts("target-old-mate", tol);
    let old = session.committed_doc().node_space(c2).expect("placed");
    let was = stands(&session, c2).expect("copy 2 stands on copy 1");
    let mut tool = PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    assert_eq!(
        offered(&session, &mut tool),
        None,
        "the door holds the change"
    );
    assert!(
        matches!(tool.pending(), Some(Refusal::PlacementFails { .. })),
        "the copy would not stand: {:?}",
        tool.pending()
    );
    let (doc, ev) = session.landed_pair().expect("landed");
    assert_eq!(
        tool.off_target(doc, ev),
        [(viewer::placement::Reading::Mate(0), old)],
        "the mate's row is marked as reading the old space"
    );
    let states = session.history().len();
    tool.strike_reading(doc, ev, old);
    assert!(tool.rows()[0].struck(), "the row is struck");
    let op = offered(&session, &mut tool).expect("the struck draft passes");
    let SessionOp::SetBundle { constraints, .. } = &op else {
        panic!("a SetBundle: {op:?}")
    };
    assert!(
        constraints.iter().all(|c| c.mate().is_none()),
        "the mate is struck: {constraints:?}"
    );
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(session.history().len(), states + 1, "one step");
    assert_eq!(session.committed_doc().node_space(c2), Some(VarId::WORLD));
    let now = stands(&session, c2).expect("copy 2 stands in the world");
    assert!(
        near(&now, &was),
        "the freed values are measured where it stood: {now:?} vs {was:?}"
    );
}

/// **A re-target admits the reads of the copy it leaves in the old
/// space, and reports each**: a `⊔` reads copy 1 in the bolt's space;
/// re-targeting copy 1 into the world lands, the outcome names the `⊔`
/// (`Maintenance::StrandedSpace`), the `⊔`'s node row is marked failed,
/// and one undo takes it back.
#[test]
fn a_re_target_admits_and_reports_a_stranded_reader() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("target-strand", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let (mut session, reader) = with(
        &session,
        Node::Assemble {
            members: Bodies::spelled(vec![
                BodyRead::plain(Operand::Node(c1)),
                BodyRead::plain(Operand::Node(c2)),
            ]),
        },
        tol,
    );
    let before = session.committed_doc().clone();
    let mut tool = PlacementEditor::edit(session.committed_doc(), c1).expect("a placement");
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    let op = offered(&session, &mut tool).expect("the re-target is admitted");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(
        outcome.maintenance.iter().any(|row| matches!(row,
            Maintenance::StrandedSpace { node, .. } if node.id() == reader)),
        "the outcome names the stranded reader: {:?}",
        outcome.maintenance
    );
    session.pump();
    let row = session
        .node_rows()
        .into_iter()
        .find(|row| row.id == reader)
        .expect("the reader's row");
    assert!(
        matches!(row.status, RowStatus::Failed { .. }),
        "its row is marked: {row:?}"
    );
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo takes it back"
    );
}

/// **A door's target change over a copy whose own constraints read its
/// space opens the placement editor holding it**: `op` refuses
/// `Refusal::TargetHeld` naming `target`, recording nothing, and the
/// tools open the editor on `placement` with that target set — answered.
fn held_in_editor(
    session: &mut DocSession,
    op: SessionOp,
    placement: RecipeNodeId,
    target: &PlaceTarget,
) -> PlacementEditor {
    let states = session.history().len();
    let refused = session.perform(op);
    let Some(refusal) = refused.refusal else {
        panic!("the door holds the change")
    };
    assert!(
        matches!(&refusal, Refusal::TargetHeld { placement: p, target: t, reading: 1, .. }
            if *p == placement && t == target),
        "held, naming the copy and the target: {refusal:?}"
    );
    assert_eq!(session.history().len(), states, "nothing is recorded");
    let leads = viewer::recourse::offers(viewer::recourse::Failure::Refused(&refusal)).heard;
    let [
        viewer::recourse::Heard::HoldTarget {
            placement: led,
            target: held,
        },
    ] = &leads[..]
    else {
        panic!("the held change leads to the editor: {leads:?}")
    };
    let mut tools = viewer::tools::Tools::new();
    let news = tools.hold_target(*led, held.clone(), session.committed_doc());
    assert!(news.is_none(), "the editor opens: {news:?}");
    let tool = tools
        .placement()
        .expect("the placement editor is open")
        .clone();
    assert_eq!(tool.door().map(|door| door.placement), Some(placement));
    assert_eq!(tool.target(), Some(target), "with the door's target set");
    tool
}

/// **The held change in the editor a door opened**: offered, it holds
/// `PlacementFails` with the mate reading `old` marked; "remove the 1
/// that read <old>" lands it as one step. Answers the step's outcome.
fn struck_and_landed(
    session: &mut DocSession,
    mut tool: PlacementEditor,
    old: VarId,
) -> viewer::session::OpOutcome {
    assert_eq!(offered(session, &mut tool), None, "the change is held");
    assert!(
        matches!(tool.pending(), Some(Refusal::PlacementFails { .. })),
        "{:?}",
        tool.pending()
    );
    let (doc, ev) = session.landed_pair().expect("landed");
    assert_eq!(
        tool.off_target(doc, ev),
        [(viewer::placement::Reading::Mate(0), old)],
        "the mate's row is marked"
    );
    tool.strike_reading(doc, ev, old);
    let op = offered(session, &mut tool).expect("the struck change passes");
    let states = session.history().len();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert_eq!(session.history().len(), states + 1, "one step");
    outcome
}

/// **Into a space of its own is the target edit**: a `new_space()` and
/// the placement re-targeted into it, the values kept rather than
/// zeroed. On a copy whose own mate reads the space it leaves, the change
/// is held in the copy's placement editor, its target set to a new space;
/// striking the mate there lands it.
#[test]
fn into_own_space_keeps_the_values_and_holds_a_mated_copy_in_its_editor() {
    let tol = Tol::witness();
    let (mut session, bolt, c1, c2) = mated_bolts("target-own-space", tol);
    let lift = common::placed_with(&mut session, c1, &common::slides([0.0, 0.0, 0.01]));
    assert!(session.perform(lift).refusal.is_none());
    session.pump();
    let was = stands(&session, c1).expect("copy 1 stands");
    let kept = bundle(session.committed_doc(), c1);
    let old = session.committed_doc().node_space(c2).expect("placed");
    let tool = held_in_editor(
        &mut session,
        SessionOp::IntoOwnSpace { placement: c2 },
        c2,
        &PlaceTarget::NewSpace,
    );
    struck_and_landed(&mut session, tool, old);
    let doc = session.committed_doc();
    let own = doc.node_space(c2).expect("placed");
    assert!(
        doc.defined_by(own).is_some_and(|(node, _)| doc
            .node(node)
            .is_some_and(pncad::document::Node::is_new_space)),
        "copy 2 in a space of its own"
    );

    let outcome = session.perform(SessionOp::IntoOwnSpace { placement: c1 });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let doc = session.committed_doc();
    let space = doc.node_space(c1).expect("placed");
    assert!(
        doc.defined_by(space).is_some_and(|(node, _)| doc
            .node(node)
            .is_some_and(pncad::document::Node::is_new_space)),
        "a space of its own"
    );
    assert_ne!(Some(space), doc.node_space(bolt));
    assert_eq!(bundle(doc, c1), kept, "the values are kept, not zeroed");
    let now = stands(&session, c1).expect("copy 1 stands");
    assert!(near(&now, &was), "standing as it stood, on the new axes");
}

/// **Add to the product moves an unread copy by the target edit**: the
/// copy's placement re-targeted into the world, its values kept.
#[test]
fn add_to_the_product_re_targets_by_the_one_edit() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("target-product", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let copy = placed(&mut session, bolt);
    let lift = common::placed_with(&mut session, copy, &common::slides([0.0, 0.0, 0.01]));
    assert!(session.perform(lift).refusal.is_none());
    session.pump();
    let kept = bundle(session.committed_doc(), copy);
    let outcome = session.perform(SessionOp::AddToProduct {
        node: copy,
        body: None,
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(copy), Some(VarId::WORLD), "into the world");
    assert_eq!(bundle(doc, copy), kept, "its values kept");
}

/// **Add to the product on a mated copy brings what it is mated to**:
/// the move is not held in the copy's editor, neither copy leaves its
/// space, and the one placement written copies the two together.
#[test]
fn add_to_the_product_on_a_mated_copy_leaves_it_where_it_is() {
    let tol = Tol::witness();
    let (mut session, _, c1, c2) = mated_bolts("target-product-mated", tol);
    let was = session.committed_doc().clone();
    added(&mut session, c2);
    let doc = session.committed_doc();
    for copy in [c1, c2] {
        assert_eq!(doc.node(copy), was.node(copy), "{copy:?} is as it was");
    }
    assert_eq!(doc.placements().len(), was.placements().len() + 1);
    assert!(session.product_fault().is_none());
}

/// Copy `copy` re-targeted into `home` and rested there on `on`'s top cap.
fn mated_away(
    session: &mut DocSession,
    bolt: RecipeNodeId,
    [copy, on]: [RecipeNodeId; 2],
    home: VarId,
) {
    common::into_space(session, copy, home);
    session.pump();
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(
                    Operand::Node(bolt),
                    vec![cap(session.committed_doc(), bolt, CapEnd::Start)],
                ),
                Operand::select(
                    Operand::Node(on),
                    vec![cap(session.committed_doc(), bolt, CapEnd::End)],
                ),
            )),
            values: Vec::new(),
        },
    );
}

/// `node` through the product door, landed.
fn added(session: &mut DocSession, node: RecipeNodeId) {
    let out = session.perform(SessionOp::AddToProduct { node, body: None });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
}

/// The bolt, copy 1 in its own space, and copy 2 in the product, then
/// moved back into the bolt's space and rested on copy 1 there: the
/// session, the bolt, the copies, and the bolt's space.
fn mated_outside_the_world(
    tag: &str,
    tol: Tol,
) -> (DocSession, RecipeNodeId, [RecipeNodeId; 2], VarId) {
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let home = session.committed_doc().node_space(c2).expect("placed");
    added(&mut session, c2);
    mated_away(&mut session, bolt, [c2, c1], home);
    (session, bolt, [c1, c2], home)
}

/// **Every offer the product's fault makes answers it**: each pressed
/// on its own is admitted, one history step, and leaves the product with
/// no fault; undone, the document is as it was. The labels, in order.
fn every_offer_lands(session: &mut DocSession) -> Vec<String> {
    let offers =
        session.tried_out(|session| viewer::test_support::product_commits(session.whole_run()));
    offers
        .into_iter()
        .map(|viewer::recourse::Commit { label, op, .. }| {
            let before = session.committed_doc().clone();
            let steps = session.history().len();
            let pressed = session.perform(op);
            assert!(
                pressed.refusal.is_none(),
                "{label} is refused: {:?}",
                pressed.refusal
            );
            session.pump();
            assert_eq!(session.history().len(), steps + 1, "{label}: one action");
            assert!(
                session.product_fault().is_none(),
                "{label} leaves the fault: {:?}",
                session.product_fault()
            );
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            session.pump();
            assert_eq!(session.committed_doc().ids(), before.ids(), "{label}: undo");
            assert_eq!(session.committed_doc().product(), before.product());
            label
        })
        .collect()
}

fn outside_the_world(session: &DocSession) {
    let fault = session.product_fault();
    assert!(
        matches!(
            fault.map(pncad::document::ProductError::kind),
            Some(pncad::document::ProductErrorKind::ProductOutsideWorld)
        ),
        "the premise: the product reads a copy outside the world: {fault:?}"
    );
}

/// **The fault's offer on a mated copy lands, and the mate is kept**: the
/// product reads copy 2, moved into the bolt's space and rested on copy 1
/// there. The one offer names both and places them in the world as one
/// body; copy 2's target and bundle are as they were, and the group
/// stands in the world where it stands in its space.
///
/// Red if the offer is the held re-target (the press is refused
/// `TargetHeld`), if it strikes or moves copy 2, leaves copy 1 behind, or
/// places the group off the identity.
#[test]
fn the_faults_offer_on_a_mated_copy_lands_and_keeps_its_mate() {
    let tol = Tol::witness();
    let (mut session, bolt, [c1, c2], home) = mated_outside_the_world("target-outside", tol);
    outside_the_world(&session);
    let labels = every_offer_lands(&mut session);
    assert!(
        matches!(&labels[..], [label]
            if label.starts_with("Bring ") && label.ends_with(" into the world")),
        "one offer: {labels:?}"
    );
    let kept = [c1, c2].map(|copy| bundle(session.committed_doc(), copy));
    let stood = stands(&session, c2).expect("copy 2 stands");
    assert!(
        (stood.origin().to_array()[2] - BOLT[2]).abs() < 1e-9,
        "the premise: the mate stands copy 2 on copy 1: {stood:?}"
    );
    let [press] = &session
        .tried_out(|session| viewer::test_support::product_commits(session.whole_run()))[..]
    else {
        panic!("one offer")
    };
    assert!(session.perform(press.op.clone()).refusal.is_none());
    session.pump();
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(c2), Some(home), "copy 2 stays in its space");
    assert_eq!([c1, c2].map(|copy| bundle(doc, copy)), kept, "mates kept");
    let [read] = viewer::world::product_reads(doc)[..] else {
        panic!("the product reads the group alone")
    };
    let group = doc.operation_of(read).expect("a placement");
    assert_eq!(doc.node_space(group), Some(VarId::WORLD));
    let identity = stands(&session, group).expect("the group stands");
    assert!(
        near(&identity, &pncad::geom_core::RigidMotion::identity()),
        "by the identity: {identity:?}"
    );
    assert!(doc.placements_of(bolt).len() == 2, "no further bolt");
}

/// **Several bodies outside the world are answered by one press**: the
/// product reads copies 1 and 2, both moved into the bolt's space, so
/// moving either alone leaves the other.
///
/// Red if a stray is offered alone, or neither is.
#[test]
fn the_faults_offer_brings_every_stray_at_once() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("target-strays", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let lift = common::placed_with(&mut session, c2, &common::slides([0.0, 0.0, 0.03]));
    assert!(session.perform(lift).refusal.is_none());
    session.pump();
    let home = session.committed_doc().node_space(c2).expect("placed");
    for copy in [c1, c2] {
        added(&mut session, copy);
    }
    for copy in [c1, c2] {
        common::into_space(&mut session, copy, home);
        session.pump();
    }
    outside_the_world(&session);
    let labels = every_offer_lands(&mut session);
    assert!(
        matches!(&labels[..], [label] if label.starts_with("Move ")),
        "one offer for both: {labels:?}"
    );
}

/// **What the product reads in the world stays as it is**: copy 2,
/// moved out of the world and mated, is read beside a plate in it. The
/// one offer reads its group's copy in copy 2's place, before the plate.
///
/// Red if the plate is dropped, placed again or moved in the order.
#[test]
fn the_faults_offer_keeps_what_the_product_reads_in_the_world() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("target-mixed", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    let plate = common::xy_box_in(&mut session, PLATE);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let home = session.committed_doc().node_space(c2).expect("placed");
    added(&mut session, c2);
    added(&mut session, plate);
    let in_world = viewer::world::product_reads(session.committed_doc())[1];
    mated_away(&mut session, bolt, [c2, c1], home);
    outside_the_world(&session);
    let [press] = &session
        .tried_out(|session| viewer::test_support::product_commits(session.whole_run()))[..]
    else {
        panic!("one offer")
    };
    assert!(session.perform(press.op.clone()).refusal.is_none());
    session.pump();
    assert!(
        session.product_fault().is_none(),
        "{:?}",
        session.product_fault()
    );
    let doc = session.committed_doc();
    let [group, plate] = viewer::world::product_reads(doc)[..] else {
        panic!("two bodies")
    };
    assert_eq!(plate, in_world, "the plate as it was, still second");
    assert_eq!(doc.space_of(group), Some(VarId::WORLD));
}

/// **A stranded product's offers land, on a mated copy too**: the slot
/// reads a body that is gone, and copy 2 rests on copy 1 in the bolt's
/// space. Every body offered lands when pressed; the two copies are one
/// offer, naming both.
///
/// Red if either copy is offered alone, or the group twice.
#[test]
fn a_stranded_products_offers_all_land() {
    let tol = Tol::witness();
    let (mut session, _, c1, c2) = mated_bolts("target-stranded", tol);
    let plate = common::xy_box_in(&mut session, PLATE);
    session.pump();
    added(&mut session, plate);
    let [gone] = session.committed_doc().placements_of(plate)[..] else {
        panic!("one copy of the plate")
    };
    let (doc, _) = viewer::test_support::edited(
        session.committed_doc(),
        pncad::document::DocEdit::DeleteNode { id: gone },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    assert!(
        matches!(
            session.product_fault(),
            Some(pncad::document::ProductError::StrandedProduct { .. })
        ),
        "the premise: {:?}",
        session.product_fault()
    );
    let labels = every_offer_lands(&mut session);
    let doc = session.committed_doc();
    let named = |node| viewer::nodes::name_of(doc, node);
    let group = format!(
        "Place {} and {} into the world and add to the product",
        named(c1),
        named(c2)
    );
    assert_eq!(
        labels.iter().filter(|label| **label == group).count(),
        1,
        "{labels:?}"
    );
    assert!(
        labels.contains(&format!(
            "Place {} into the world and add to the product",
            named(plate)
        )),
        "{labels:?}"
    );
}

/// **An unused mated copy's offer lands**: the Checks window reports
/// copy 2 unused, and its offer pressed puts it in the product, its mate
/// kept.
///
/// Red if the offer is the door's held act.
#[test]
fn an_unused_mated_copys_offer_lands() {
    use viewer::recourse::Offer;
    let tol = Tol::witness();
    let (mut session, _, _, c2) = mated_bolts("target-unused", tol);
    let kept = bundle(session.committed_doc(), c2);
    let offers = session
        .tried_out(|session| viewer::test_support::finding_offers(session.whole_run()))
        .expect("a current run");
    let commits: Vec<_> = session
        .checks()
        .expect("the registry ran")
        .findings
        .iter()
        .zip(offers)
        .filter(|(f, _)| f.subject == pncad::document::FindingSubject::Node(c2))
        .flat_map(|(_, offers)| offers)
        .collect();
    let [Offer::Commit(commit)] = &commits[..] else {
        panic!("copy 2 is unused and offers one act: {commits:?}")
    };
    let pressed = session.perform(commit.op.clone());
    assert!(pressed.refusal.is_none(), "{:?}", pressed.refusal);
    session.pump();
    assert!(session.product_fault().is_none());
    assert_eq!(
        viewer::world::product_reads(session.committed_doc()).len(),
        1
    );
    assert_eq!(
        bundle(session.committed_doc(), c2),
        kept,
        "its mate is kept"
    );
    assert!(
        !session.checks().expect("ran").findings.iter().any(|f| {
            f.subject == pncad::document::FindingSubject::Node(c2)
                && matches!(f.evidence, pncad::document::CheckEvidence::Unused { .. })
        }),
        "copy 2 is used"
    );
}

/// **A copy placed by a slide along another body's edge direction in
/// the bolt's space**: the session, the copy, and the bolt's space its
/// value reads.
fn valued_off_the_bolts_space(seed: &str, tol: Tol) -> (DocSession, RecipeNodeId, VarId) {
    use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
    let mut session = common::inline_without_door(Doc::empty_derived(seed, tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let space = session.committed_doc().node_space(c1).expect("placed");
    let along = RoleRead::through(
        Operand::Pose(Box::new(PoseDef::Plane {
            face: Operand::select(
                Operand::Node(c1),
                vec![cap(session.committed_doc(), bolt, CapEnd::End)],
            ),
        })),
        PoseRole::Normal,
    );
    let values = vec![(pncad::document::Coord::SlideAlong(along), common::len(0.01))];
    let (session, c2) = with(
        &session,
        Node::place(
            BodyRead::plain(Operand::Node(bolt)),
            Operand::Var(space),
            pncad::document::Placed::unmated(values).bundle(),
        ),
        tol,
    );
    (session, c2, space)
}

/// **A value read off the old space is marked and struck like a mate**:
/// a copy placed by a slide along another body's edge direction in the
/// bolt's space, re-targeted into the world. The value reads the bolt's
/// space, so the change is held with that value marked; "remove the 1
/// that read <old>" measures its freedom afresh, and the change lands.
#[test]
fn a_value_read_off_the_old_space_is_marked_and_struck() {
    let tol = Tol::witness();
    let (mut session, c2, space) = valued_off_the_bolts_space("target-value", tol);
    let was = stands(&session, c2).expect("copy 2 stands");
    let mut tool = PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    assert_eq!(offered(&session, &mut tool), None, "the change is held");
    let (doc, ev) = session.landed_pair().expect("landed");
    let off = tool.off_target(doc, ev);
    let [(viewer::placement::Reading::Value(id), read)] = off[..] else {
        panic!("the value is marked as reading the bolt's space: {off:?}")
    };
    assert_eq!(read, space);
    tool.strike_reading(doc, ev, space);
    assert_eq!(tool.struck_values(), [id], "the value is struck");
    let op = offered(&session, &mut tool).expect("the struck change passes");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(c2), Some(VarId::WORLD));
    assert!(
        bundle(doc, c2).iter().all(|c| c
            .target_reads()
            .into_iter()
            .all(|read| doc.operand_space(read) != Some(space))),
        "nothing in the bundle reads the bolt's space"
    );
    let now = stands(&session, c2).expect("copy 2 stands in the world");
    assert!(
        near(&now, &was),
        "measured where it stood: {now:?} vs {was:?}"
    );
}

/// **A changed input derives a fresh proposal**: the editor's bundle is
/// kept per draft state (`DocSession::placement_proposal`), and a retarget and
/// a struck value each change that state, so each derives a new bundle
/// over the change rather than answering the one kept before it.
#[test]
fn a_retarget_and_a_struck_value_each_derive_a_fresh_proposal() {
    use viewer::placement::ValueFrom;
    let tol = Tol::witness();
    let (session, c2, space) = valued_off_the_bolts_space("target-fresh-proposal", tol);
    let kept = |tool: &PlacementEditor| {
        session
            .placement_proposal(tool)
            .expect("a run has landed")
            .proposed
    };
    let mut tool = PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    let loaded = kept(&tool);
    assert!(
        std::sync::Arc::ptr_eq(&loaded, &kept(&tool)),
        "premise: one draft state answers its kept proposal"
    );
    let world = PlaceTarget::space(VarId::WORLD);
    tool.set_target(world.clone());
    let retargeted = kept(&tool);
    assert!(
        !std::sync::Arc::ptr_eq(&loaded, &retargeted),
        "a retarget derives afresh"
    );
    let retargeted = (*retargeted)
        .as_ref()
        .expect("the retargeted draft proposes");
    assert_eq!(retargeted.target, world, "over the new target");
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.strike_reading(doc, ev, space);
    let [id] = tool.struck_values()[..] else {
        panic!("one value struck: {:?}", tool.struck_values())
    };
    assert!(
        retargeted
            .values
            .iter()
            .any(|row| row.from == ValueFrom::Loaded(id)),
        "premise: before the strike the value is the loaded one: {:?}",
        retargeted.values
    );
    let struck = kept(&tool);
    let struck = (*struck).as_ref().expect("the struck draft proposes");
    assert!(
        struck
            .values
            .iter()
            .all(|row| row.from != ValueFrom::Loaded(id)),
        "a struck value derives afresh, its freedom measured: {:?}",
        struck.values
    );
}

/// **A combine moves no copy something else reads where it is**
/// (PLACING's probe, filed as
/// `work/placing/a-combine-re-targets-a-copy-another-copy-is-mated-to.md`):
/// a plate copy in a space of its own, and copy 1 of the bolt, which
/// copy 2 rests on. Copy 1 taken from the plate refuses with no relation
/// named, naming copy 1, and with the move named, naming copy 2 and pointing
/// at copy 1's "into" row; nothing is recorded, so copy 2 is not stranded.
/// (A cut, since a union of the two would stand in copy 1's space, the plate
/// brought there.) A body nothing places is placed where the combine stands.
#[test]
fn the_combine_moves_no_copy_another_reads() {
    let tol = Tol::witness();
    let (session, _, c1, _) = mated_bolts("target-combine", tol);
    let (mut session, room) = with(&session, Node::Space, tol);
    let room = session.committed_doc().output(room, 0).expect("a space");
    let plate_box = common::xy_box_in(&mut session, PLATE);
    session.pump();
    let (mut session, plate) = with(
        &session,
        Node::place(
            BodyRead::plain(Operand::Node(plate_box)),
            Operand::Var(room),
            stand().bundle(),
        ),
        tol,
    );
    let before = session.committed_doc().clone();
    let refused = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![c1.into()],
        },
        relates: Vec::new(),
    });
    assert!(
        matches!(&refused.refusal, Some(Refusal::OperandInAnotherSpace { operand: copy, into, .. })
            if copy.id() == c1 && into.id() == room),
        "the copy in another space refuses, naming it: {:?}",
        refused.refusal
    );
    let refused = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![c1.into()],
        },
        relates: vec![viewer::session::Relation::Move {
            placement: c1,
            into: room,
        }],
    });
    assert!(
        matches!(&refused.refusal, Some(Refusal::SpaceStillRead { placement, .. })
            if *placement == Some(c1)),
        "copy 2 reads copy 1 where it is: {:?}",
        refused.refusal
    );
    let said = refused
        .refusal
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_default();
    assert!(
        said.contains("\"into\" row"),
        "it points at the copy's into row: {said}"
    );
    assert!(
        session.committed_doc().bit_eq(&before),
        "nothing is recorded"
    );

    let loose = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let combine = common::named(
        &session,
        BooleanSpec::Union(vec![plate.into(), loose.into()]),
    );
    let union = common::session_insert(&mut session, combine);
    let doc = session.committed_doc();
    assert_eq!(
        doc.node_space(union),
        Some(room),
        "the union is in the plate's space"
    );
    assert!(
        doc.placements().into_iter().any(|p| doc
            .copied_read(p)
            .map(|s| doc.through_sources(s).read)
            == doc.read_of_node(loose)
            && doc.node_space(p) == Some(room)),
        "the body nothing placed is placed into the union's space"
    );
}

/// The reviewer's bench (PR 6850's review): [`mated_bolts`] and the plate
/// beside them, in a space of its own.
fn bolts_and_plate(
    tag: &str,
    tol: Tol,
) -> (
    DocSession,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
    RecipeNodeId,
) {
    let (mut session, bolt, c1, c2) = mated_bolts(tag, tol);
    let plate = common::xy_box_in(&mut session, PLATE);
    session.pump();
    (session, bolt, plate, c1, c2)
}

/// `bolt`'s underside resting on `to`.
fn rest_on(
    doc: &editor_core::ProfileDoc,
    bolt: RecipeNodeId,
    to: Operand,
) -> pncad::document::Mate<pncad::document::Formula> {
    crate::fixture::rest(
        Operand::select(Operand::Node(bolt), vec![cap(doc, bolt, CapEnd::Start)]),
        to,
    )
}

/// **"Into" the loaded space keeps what the draft holds** (PR 6850's
/// review, M1): copy 2's target set to the world is held, and x typed
/// over it. Its row offers "Into <bolt's space>", the space it was
/// loaded in; clicking it sets the target back, x still in the draft and
/// offered with it — nothing set aside, nothing replayed later.
#[test]
fn into_the_loaded_space_keeps_the_typed_value() {
    let tol = Tol::witness();
    let (mut session, _, _, _, c2) = bolts_and_plate("target-into-back", tol);
    let old = session.committed_doc().node_space(c2).expect("placed");
    let mut tool = PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    tool.set_target(PlaceTarget::space(VarId::WORLD));
    assert_eq!(offered(&session, &mut tool), None, "held");
    let (x, by) = common::slides([0.003, 0.0, 0.0]).remove(0);
    tool.type_value(x, by);
    assert_eq!(offered(&session, &mut tool), None, "still held");
    let (doc, ev) = session.landed_pair().expect("landed");
    assert_eq!(
        tool.off_target(doc, ev),
        [(viewer::placement::Reading::Mate(0), old)],
        "Into <old> offered"
    );
    tool.set_target(PlaceTarget::space(old));
    assert_eq!(tool.typed().len(), 1, "x is kept in the draft");
    let op = offered(&session, &mut tool).expect("x passes over the loaded target");
    assert!(
        matches!(&op, SessionOp::SetBundle { target, .. } if *target == PlaceTarget::space(old)),
        "{op:?}"
    );
    let mut tools = viewer::tools::Tools::new();
    tools.open_placement(tool);
    let outcome = session.perform(op.clone());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tools.answered(&op, outcome.made, true, session.committed_doc());
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    let editor = tools.placement_mut().expect("open");
    assert!(
        editor.closing_loses().is_none(),
        "nothing waits to be made again"
    );
    assert_eq!(offered(&session, editor), None, "and nothing is replayed");
}

/// **"Into" writes the target and everything the draft holds in one
/// step**: a loaded rest struck, a rest onto the plate and x typed; the
/// target alone would be refused (the loaded rest reads the bolt's space).
#[test]
fn into_writes_the_target_and_the_whole_draft_at_once() {
    let tol = Tol::witness();
    let (mut session, bolt, plate, _, c2) = bolts_and_plate("target-into-mix", tol);
    let plate_space = session
        .committed_doc()
        .node_space(plate)
        .expect("in a space");
    let before = session.committed_doc().clone();
    let states = session.history().len();
    let mut tool = PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    tool.strike(0, true);
    tool.add_written(
        session.committed_doc(),
        &rest_on(
            session.committed_doc(),
            bolt,
            Operand::select(
                Operand::Node(plate),
                vec![cap(session.committed_doc(), plate, CapEnd::End)],
            ),
        ),
    );
    let (x, by) = common::slides([0.003, 0.0, 0.0]).remove(0);
    tool.type_value(x, by);
    assert_eq!(
        offered(&session, &mut tool),
        None,
        "the cross-space to is held"
    );
    let rows = tool.rows().to_vec();
    tool.set_target(PlaceTarget::space(plate_space));
    let op = offered(&session, &mut tool)
        .unwrap_or_else(|| panic!("the whole draft passes: {:?}", tool.pending()));
    assert_eq!(tool.rows(), &rows[..], "the rows are the draft's");
    let SessionOp::SetBundle {
        target,
        constraints,
        ..
    } = &op
    else {
        panic!("{op:?}")
    };
    assert_eq!(*target, PlaceTarget::space(plate_space));
    assert_eq!(constraints.iter().filter(|c| c.mate().is_some()).count(), 1);
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    assert_eq!(session.history().len(), states + 1, "one step");
    let after = session.committed_doc().clone();
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&before), "one undo");
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&after), "one redo");
}

/// **An undo of "Into" reloads the editor** (the editor's rule for any
/// draft over a bundle an undo changed, `PlacementEvent::Reloaded`): the
/// target and the held rest land as one step, one undo restores the
/// document exactly, and the editor reloads the bundle as it now is.
#[test]
fn an_undo_of_into_reloads_the_editor() {
    let tol = Tol::witness();
    let (mut session, bolt, plate, c1, _) = bolts_and_plate("target-undo-mid", tol);
    let plate_space = session
        .committed_doc()
        .node_space(plate)
        .expect("in a space");
    let before = session.committed_doc().clone();
    let states = session.history().len();
    let mut tool = PlacementEditor::edit(session.committed_doc(), c1).expect("a placement");
    tool.add_written(
        session.committed_doc(),
        &rest_on(
            session.committed_doc(),
            bolt,
            Operand::select(
                Operand::Node(plate),
                vec![cap(session.committed_doc(), plate, CapEnd::End)],
            ),
        ),
    );
    assert_eq!(offered(&session, &mut tool), None, "held");
    tool.set_target(PlaceTarget::space(plate_space));
    let mut tools = viewer::tools::Tools::new();
    tools.open_placement(tool);
    let into = offered(&session, tools.placement_mut().expect("open")).expect("the whole draft");
    let out = session.perform(into.clone());
    session.pump();
    let dropped = tools.answered(
        &into,
        out.made,
        out.refusal.is_none(),
        session.committed_doc(),
    );
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    assert_eq!(session.history().len(), states + 1, "one step");
    assert_eq!(session.committed_doc().node_space(c1), Some(plate_space));
    assert_eq!(tools.placement().expect("open").rows().len(), 1, "the rest");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    assert!(session.committed_doc().bit_eq(&before), "one undo");
    let committed = session.committed_doc().clone();
    let events = tools
        .placement_mut()
        .expect("open")
        .reconcile(&committed, session.landed_pair().expect("landed"));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, viewer::placement::PlacementEvent::Reloaded { .. })),
        "the reload is said: {events:?}"
    );
    let editor = tools.placement().expect("open");
    assert!(editor.rows().is_empty(), "the bundle as it now is");
    assert!(editor.closing_loses().is_none());
}

/// **A target set while a change lands waits on it** (PR 6850's review,
/// N2): x typed and landing, then the plate's space and a y typed after
/// it. Once x lands, both follow over it as one step.
#[test]
fn a_target_set_while_a_change_lands_follows_it() {
    let tol = Tol::witness();
    let mut session =
        common::inline_without_door(Doc::empty_derived("target-into-landing", tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    let plate = common::xy_box_in(&mut session, PLATE);
    session.pump();
    let copy = placed(&mut session, bolt);
    let plate_space = session
        .committed_doc()
        .node_space(plate)
        .expect("in a space");
    let mut tools = viewer::tools::Tools::new();
    tools
        .open_placement(PlacementEditor::edit(session.committed_doc(), copy).expect("a placement"));
    let [x, y, _] = <[_; 3]>::try_from(common::slides([0.003, 0.004, 0.0])).expect("three slides");
    tools.placement_mut().expect("open").type_value(x.0, x.1);
    let first = offered(&session, tools.placement_mut().expect("open")).expect("x passes");
    tools
        .placement_mut()
        .expect("open")
        .set_target(PlaceTarget::space(plate_space));
    tools
        .placement_mut()
        .expect("open")
        .type_value(y.0.clone(), y.1);
    let states = session.history().len();
    let out = session.perform(first.clone());
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    let dropped = tools.answered(&first, out.made, true, session.committed_doc());
    assert!(
        dropped.is_empty(),
        "the landing made every change: {dropped:?}"
    );
    let then = offered(&session, tools.placement_mut().expect("open")).expect("both pass");
    let SessionOp::SetBundle {
        target,
        constraints,
        ..
    } = &then
    else {
        panic!("{then:?}")
    };
    assert_eq!(*target, PlaceTarget::space(plate_space), "the target");
    assert!(
        constraints
            .iter()
            .any(|c| c.value().is_some_and(|v| v.coord == y.0)),
        "with y"
    );
    assert!(session.perform(then).refusal.is_none());
    assert_eq!(
        session.history().len(),
        states + 2,
        "x, then the target and y"
    );
}

/// **The door moves no copy an op does not name**: a third copy of the
/// bolt, never mated, and the plate. Refused with no relation carried,
/// and moved by the op that carries it.
#[test]
fn the_combine_moves_an_unmated_copy_only_where_it_is_named() {
    let tol = Tol::witness();
    let (mut session, bolt, plate, _, _) = bolts_and_plate("target-combine-unmated", tol);
    let c3 = placed(&mut session, bolt);
    let before = session.committed_doc().clone();
    let out = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![plate.into(), c3.into()]),
        relates: Vec::new(),
    });
    assert!(
        matches!(&out.refusal, Some(Refusal::OperandInAnotherSpace { operand: copy, .. }) if copy.id() == c3),
        "{:?}",
        out.refusal
    );
    assert!(session.committed_doc().bit_eq(&before));
    let combine = common::named(&session, BooleanSpec::Union(vec![plate.into(), c3.into()]));
    let union = common::session_insert(&mut session, combine);
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(c3), doc.node_space(plate), "c3 is moved");
    assert_eq!(doc.node_space(union), doc.node_space(plate));
}

/// **A combine moves no copy the product reads elsewhere**: a copy in
/// the world, and a shell of it the product reads. Taken into the
/// plate's space, the copy would carry the shell out of the world with
/// it, so the combine refuses by the product, and records nothing.
#[test]
fn the_combine_moves_no_copy_the_product_reads_through() {
    let tol = Tol::witness();
    let (mut session, bolt, plate, _, _) = bolts_and_plate("target-combine-product", tol);
    let c3 = placed(&mut session, bolt);
    let shell_of =
        |node: RecipeNodeId| Node::shell(Operand::Node(node), common::len(0.001), Vec::new());
    let to_product = |session: &mut DocSession, node| {
        let out = session.perform(SessionOp::AddToProduct { node, body: None });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
    };
    to_product(&mut session, c3);
    let (mut session, shell) = with(&session, shell_of(c3), tol);
    to_product(&mut session, shell);
    let before = session.committed_doc().clone();
    assert_eq!(before.node_space(shell), Some(VarId::WORLD), "the premise");
    // The offer brings the plate to the copy instead.
    let offer = session.combine_offer(&BooleanSpec::Union(vec![plate.into(), c3.into()]));
    assert!(
        matches!(&offer.op, Ok(SessionOp::AddBoolean { relates, .. })
            if matches!(relates[..], [viewer::session::Relation::Place { into: VarId::WORLD, .. }])),
        "{offer:?}"
    );
    let refused = session.perform(SessionOp::AddBoolean {
        spec: BooleanSpec::Union(vec![plate.into(), c3.into()]),
        relates: vec![viewer::session::Relation::Move {
            placement: c3,
            into: before.node_space(plate).expect("a space"),
        }],
    });
    assert!(
        matches!(&refused.refusal, Some(Refusal::SpaceStillRead { placement, reader: viewer::session::StillReads::Product { built: None }, .. })
            if *placement == Some(c3)),
        "{:?}",
        refused.refusal
    );
    assert!(session.committed_doc().bit_eq(&before));
}

/// **A body built on a moved copy goes with it**: a copy and a shell of
/// it, both combined with a plate in another space. The commit names the
/// copy's move alone, and no copy of the shell is placed.
#[test]
fn the_combine_places_no_body_its_move_brings_along() {
    let tol = Tol::witness();
    let (mut session, bolt, plate, _, _) = bolts_and_plate("target-combine-along", tol);
    let c3 = placed(&mut session, bolt);
    let (mut session, shell) = with(
        &session,
        Node::shell(Operand::Node(c3), common::len(0.001), Vec::new()),
        tol,
    );
    let before = session.committed_doc().clone();
    let room = before.node_space(plate).expect("a space");
    // The shell first: the order of the picks decides nothing.
    let spec = BooleanSpec::Union(vec![plate.into(), shell.into(), c3.into()]);
    let combine = common::named(&session, spec);
    assert!(
        matches!(&combine, SessionOp::AddBoolean { relates, .. }
            if *relates == [viewer::session::Relation::Move { placement: c3, into: room }]),
        "the move alone: {combine:?}"
    );
    let made = common::session_insert(&mut session, combine);
    let doc = session.committed_doc();
    assert_eq!(doc.node_space(shell), Some(room), "the shell went along");
    assert_eq!(doc.node_space(made), Some(room));
    assert_eq!(doc.placements().len(), before.placements().len());
}
