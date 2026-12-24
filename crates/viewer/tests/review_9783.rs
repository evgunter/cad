//! Review of PR 9783: states of a mated group its own rows do not reach.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Node, Operand, ProfileProgram, RecipeNodeId, SlotId};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use viewer::recourse::ProductAct;
use viewer::session::{DocSession, SessionOp};

const BOLT: [f64; 3] = [0.005, 0.005, 0.02];

fn cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(doc, body, end)],
    }
}

fn did(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made
}

fn placed(session: &mut DocSession, body: RecipeNodeId, name: &'static str) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, name);
    did(session, op).expect("a copy")
}

fn add_op(node: RecipeNodeId) -> SessionOp {
    SessionOp::AddToProduct { node, body: None }
}

fn out_op(node: RecipeNodeId) -> SessionOp {
    SessionOp::TakeFromProduct { node, body: None }
}

fn new_session(tag: &str) -> DocSession {
    let tol = Tol::witness();
    common::inline_without_door(Doc::empty_derived(tag, tol), tol)
}

/// `copy`, a copy of `of`, moved into `on`'s space and rested on its top.
fn rest_in(
    session: &mut DocSession,
    copy: RecipeNodeId,
    of: RecipeNodeId,
    on: RecipeNodeId,
    root: RecipeNodeId,
) {
    let home = session.committed_doc().node_space(on).expect("a body");
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(session, copy, home);
        session.pump();
    }
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(
                    Operand::Node(of),
                    vec![cap(session.committed_doc(), of, CapEnd::Start)],
                ),
                Operand::select(
                    Operand::Node(on),
                    vec![cap(session.committed_doc(), root, CapEnd::End)],
                ),
            )),
            values: Vec::new(),
        },
    );
    session.pump();
}

/// The product door's control on `node`, once tried.
fn act_on(session: &mut DocSession, node: RecipeNodeId) -> ProductAct {
    let act = session.tried_out(|session| session.product_act(node, None));
    assert_eq!(act.waits, None);
    act.answer.expect("a body")
}

/// What the door says of `node`'s body, alone and placed nowhere.
fn placing(session: &DocSession, node: RecipeNodeId) -> String {
    let said = viewer::nodes::name_of(session.committed_doc(), node);
    format!("Place {said} into the world and add to the product")
}

/// Why `copy` has no space of its own to go to, once tried.
fn leave_of(
    session: &mut DocSession,
    copy: RecipeNodeId,
) -> Option<std::borrow::Cow<'static, str>> {
    let held = session.tried_out(|session| session.own_space_held(copy));
    assert_eq!(held.waits, None);
    held.answer
}

/// What every `⊔` outside the product's own lists.
fn lists(doc: &Doc<ProfileProgram>) -> Vec<(RecipeNodeId, Vec<RecipeNodeId>)> {
    let own = viewer::world::products_own_list(doc);
    doc.ids()
        .into_iter()
        .filter(|&id| Some(id) != own)
        .filter_map(|id| match doc.node(id)? {
            Node::Assemble { members } => Some((
                id,
                members
                    .rows()
                    .into_iter()
                    .filter_map(|(_, read)| doc.operation_of(read.read))
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

fn plate_and_bolt(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = new_session(tag);
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.005]);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    (session, plate, bolt)
}

/// A plate and a bolt mated on it in its space, brought in by one press.
fn grouped(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let (mut session, plate, bolt) = plate_and_bolt(tag);
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    did(&mut session, add_op(copy));
    (session, plate, bolt, copy)
}

fn length(node: RecipeNodeId, slot: SlotId, metres: f64) -> SessionOp {
    SessionOp::SetSlot {
        node,
        slot,
        value: viewer::props::SlotValue::of(pncad::document::Dimension::Length, metres)
            .expect("a finite length"),
    }
}

fn filleted(session: &mut DocSession, body: RecipeNodeId, radius: f64) -> RecipeNodeId {
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), body)
        .into_iter()
        .next()
        .expect("an edge");
    did(
        session,
        SessionOp::AddFillet {
            target: body,
            radius: common::len(radius),
            selection: vec![edge],
        },
    )
    .expect("a fillet")
}

fn patterned(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let made = did(
        session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    made.expect("a family")
}

/// Whether any `⊔` lists both `a` and `b`.
fn listed_together(session: &DocSession, a: RecipeNodeId, b: RecipeNodeId) -> bool {
    lists(session.committed_doc())
        .iter()
        .any(|(_, listed)| listed.contains(&a) && listed.contains(&b))
}

/// **A body an edit repairs is offered to the product once it lands**,
/// where a frame was drawn before the landing.
///
/// Red if the act read before the landing is kept after it.
#[test]
fn a_repaired_body_is_offered_once_its_run_lands() {
    let (mut session, plate, _) = plate_and_bolt("r9783-repaired");
    did(&mut session, length(plate, SlotId::Distance, 0.0));
    assert!(session.run_standing().lacks(plate), "the premise");
    let out = session.perform(length(plate, SlotId::Distance, 0.005));
    assert!(out.refusal.is_none());
    // The frame drawn while the run is outstanding.
    let _ = session.product_act(plate, None);
    session.pump();
    assert!(!session.run_standing().lacks(plate), "it builds");
    let act = act_on(&mut session, plate);
    assert_eq!(act.held, None);
}

/// **"Into a space of its own" is offered once what held it is gone**,
/// where a frame was drawn before the landing.
#[test]
fn a_copy_taken_out_of_the_product_is_offered_a_space_once_it_lands() {
    let (mut session, plate, _) = plate_and_bolt("r9783-own-space");
    did(&mut session, add_op(plate));
    let copy = session.committed_doc().placements_of(plate)[0];
    let out = session.perform(out_op(copy));
    assert!(out.refusal.is_none());
    let _ = session.own_space_held(copy);
    session.pump();
    assert_eq!(leave_of(&mut session, copy), None);
}

/// **The steps said beside a copy are one sentence**, with no run of
/// spaces in it.
#[test]
fn the_steps_to_a_space_of_its_own_hold_no_run_of_spaces() {
    let (mut session, plate, _) = plate_and_bolt("r9783-spaces");
    did(&mut session, add_op(plate));
    let copy = session.committed_doc().placements_of(plate)[0];
    let steps = leave_of(&mut session, copy).expect("the product reads it");
    assert!(!steps.contains("  "), "{steps:?}");
}

/// **A member is listed once, as the body it is now**: the plate's fillet
/// has no value at the press, and is repaired after it.
///
/// Red if the next press lists the plate and its own fillet, one over the
/// other.
#[test]
fn a_fillet_repaired_after_the_press_is_not_listed_beside_its_plate() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783-fillet");
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let fillet = filleted(&mut session, plate, 1.0);
    assert!(session.run_standing().lacks(fillet), "the premise");
    did(&mut session, add_op(copy));
    did(&mut session, length(fillet, SlotId::Radius, 0.001));
    assert!(!session.run_standing().lacks(fillet), "it builds");
    let _ = session.perform(add_op(fillet));
    session.pump();
    assert!(
        !listed_together(&session, plate, fillet),
        "the plate is listed as itself and as its fillet"
    );
}

/// **Two bodies made from one are not mated to each other**: a blank
/// filleted from the plate, and the plate cut by a bolt mated on it.
///
/// Red if adding the blank brings the cut plate with it.
#[test]
fn two_bodies_made_from_one_mated_body_are_not_a_group() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783-branches");
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let cut = did(
        &mut session,
        SessionOp::AddBoolean {
            relates: Vec::new(),
            spec: viewer::session::BooleanSpec::Subtract {
                from: plate.into(),
                tool: vec![copy.into()],
            },
        },
    )
    .expect("a cut");
    let blank = filleted(&mut session, plate, 0.001);
    assert!(!session.run_standing().lacks(cut) && !session.run_standing().lacks(blank));
    let doc = session.committed_doc();
    let Some(Node::Subtract { from, .. }) = doc.node(cut) else {
        panic!("a cut")
    };
    assert_eq!(
        Some(from.read),
        doc.output(plate, 0),
        "the cut reads the plate, not the blank"
    );
    let act = act_on(&mut session, blank);
    assert_eq!(act.label, placing(&session, blank), "{:?}", act.held);
}

/// **Taking a pattern out of a group leaves the plate it was mated on**:
/// the bolt is repeated after the group was brought in.
///
/// Red if the product is emptied.
#[test]
fn a_pattern_made_after_the_press_is_taken_out_alone() {
    let (mut session, _, _, copy) = grouped("r9783-pattern-out");
    let family = patterned(&mut session, copy);
    did(&mut session, out_op(family));
    assert_eq!(
        viewer::world::product_reads(session.committed_doc()).len(),
        1,
        "the plate stays"
    );
}

/// **A body mated on after a member was repeated still joins.**
///
/// Red if the one placement the world holds is said to be two.
#[test]
fn a_body_mated_on_after_a_pattern_joins() {
    let (mut session, plate, bolt, copy) = grouped("r9783-pattern-join");
    patterned(&mut session, copy);
    let later = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, later, bolt, plate, plate);
    let act = act_on(&mut session, later);
    assert_eq!(act.held, None);
}

/// **A second copy of a body the product holds, mated onto that body,
/// joins it**: both placements read the one source a Place shares.
///
/// Red if the press is refused as a cycle.
#[test]
fn a_second_copy_mated_on_its_own_body_joins() {
    let mut session = new_session("r9783-stacked");
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    did(&mut session, add_op(bolt));
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, bolt, bolt);
    let act = act_on(&mut session, copy);
    assert_eq!(act.held, None);
}

/// **A press on one plate a bolt is mated to adds one bolt**: the plate
/// stands twice in the product, both copies read from the source a Place
/// shares, so the bolt says to click the one it is for.
///
/// Red if the bolt also lands on the plate's other copy, which the
/// control does not say.
#[test]
fn a_press_leaves_the_plates_other_copy_as_it_was() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783-two-plates");
    did(&mut session, add_op(plate));
    let other = placed(&mut session, plate, "plate");
    let slide = common::placed_with(&mut session, other, &common::slides([0.1, 0.0, 0.0]));
    did(&mut session, slide);
    did(&mut session, add_op(other));
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let copies = |session: &DocSession| {
        let doc = session.committed_doc();
        doc.through_sources(doc.copied_read(other).expect("a copy"))
            .read
    };
    let was = copies(&session);
    // The bolt's own press does not say which plate it is for.
    let held = act_on(&mut session, copy).held.expect("held");
    let doc = session.committed_doc();
    let plates = doc.placements_of(plate);
    let [first, _] = plates[..] else {
        panic!("two plates")
    };
    for plate in plates {
        let named = viewer::nodes::name_of(doc, plate);
        assert!(held.contains(&named), "{named}: {held}");
    }
    did(&mut session, add_op(first));
    assert_eq!(copies(&session), was);
}

/// **Bodies mated to one datum alone are no group**: no mate of either
/// reads a body.
#[test]
fn bodies_mated_to_one_datum_are_not_a_group() {
    use pncad::document::MateSense;
    use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
    let (mut session, plate, bolt) = plate_and_bolt("r9783-datum");
    let home = session.committed_doc().node_space(plate).expect("a space");
    let datum = did(
        &mut session,
        SessionOp::AddDatum {
            space: home,
            seat: None,
        },
    )
    .expect("a datum");
    let frame = session.committed_doc().output(datum, 0).expect("its frame");
    let mut copies = Vec::new();
    for _ in 0..2 {
        let copy = placed(&mut session, bolt, "bolt");
        common::into_space(&mut session, copy, home);
        session.pump();
        let on = Operand::Pose(Box::new(PoseDef::Plane {
            face: Operand::select(
                Operand::Node(bolt),
                vec![cap(session.committed_doc(), bolt, CapEnd::Start)],
            ),
        }));
        let mate = crate::fixture::sensed(
            RoleRead::plain(on),
            RoleRead::through(Operand::Var(frame), PoseRole::Xy),
            MateSense::Same,
        );
        did(
            &mut session,
            SessionOp::AddMate {
                placement: copy,
                mate: Box::new(mate),
                values: Vec::new(),
            },
        );
        copies.push(copy);
    }
    let act = act_on(&mut session, copies[0]);
    assert_eq!(act.label, placing(&session, copies[0]));
}

/// **Every member taken out in turn, and one put back**: the placement
/// and the `⊔` stay throughout, and nothing is written twice.
#[test]
fn members_are_taken_out_in_turn_and_put_back() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783-in-turn");
    let first = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, first, bolt, plate, plate);
    let second = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, second, bolt, first, bolt);
    did(&mut session, add_op(plate));
    let nodes = session.committed_doc().ids();
    for (out, left) in [(first, 1), (plate, 1), (second, 0)] {
        did(&mut session, out_op(out));
        let doc = session.committed_doc();
        assert_eq!(viewer::world::product_reads(doc).len(), left);
        assert_eq!(doc.ids(), nodes, "no node is written or deleted");
    }
    did(&mut session, add_op(first));
    assert_eq!(session.committed_doc().ids(), nodes);
    assert!(listed_together(&session, plate, second));
    assert!(session.product_fault().is_none());
}
