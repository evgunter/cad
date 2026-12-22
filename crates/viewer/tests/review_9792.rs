//! Reviewer's rows for PR 9792: what a mate row's kind change says and
//! carries over where the entities are a part instance's, a pattern
//! member's, a body's that failed, or gone from the picture.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
// The door answers the session's own `Refusal`, whatever its width.
#![allow(clippy::result_large_err)]

use crate::common;

use common::asm;
use pncad::document::{Dimension, Doc, MateSide, Node, Operand, RecipeNodeId, SlotId, VarKind};
use pncad::geom_core::Tol;
use viewer::placement::PlacementEditor;
use viewer::session::{DocSession, PatternRuleSpec, SessionOp};

const TWO_FLAT: &str = "an axis mate cannot read the two flat faces it held: pick a cylindrical, \
                        conical or ring-shaped face, or a straight or round edge for each side";

/// **A part instance's faces are said as flat**: post_b seated under the
/// shelf, both instances.
#[test]
fn a_part_instances_faces_are_read_by_their_carriers() {
    let tol = Tol::witness();
    let bench = asm::bench("r9792-instance", tol);
    let mut session = asm::open_bench(&bench, tol);
    asm::unpin(&mut session, bench.post_b);
    common::commit_mate_in_one_change(
        &mut session,
        asm::seat_op(&bench, bench.post_b, asm::middle_seat_values()),
    );
    session.pump();
    let mut tool = PlacementEditor::edit(session.committed_doc(), bench.post_b).expect("placement");
    tool.choose_kind(0, VarKind::Axis, session.landed_pair());
    assert_eq!(tool.let_go(0).as_deref(), Some(TWO_FLAT));
}

/// **A pattern member's faces are said as flat**, as the target of the
/// shelf's mate and as the family's own copy.
#[test]
fn a_pattern_members_faces_are_read_by_their_carriers() {
    let tol = Tol::witness();
    let bench = asm::bench("r9792-pattern", tol);
    let mut session = asm::open_bench(&bench, tol);
    let pattern = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: bench.post_b.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.04),
            },
        },
    );
    session.pump();
    let member = asm::pick_face(
        &session,
        &asm::down_at(
            asm::POST_B_AT[0] + 0.04 + asm::POST_SECTION / 2.0,
            asm::POST_B_AT[1] + asm::POST_SECTION / 2.0,
        ),
    );
    assert_eq!(member.name.node, pattern, "premise: a member's name");
    let under = asm::shelf_underside(&session);
    // Picked, the shelf placed on the member.
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.shelf_i).expect("placement");
    for pick in [&under, &member] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    let at = tool.active().expect("a new row");
    tool.choose_kind(at, VarKind::Axis, session.landed_pair());
    assert_eq!(tool.let_go(at).as_deref(), Some(TWO_FLAT), "picked");

    // Landed, and loaded as written.
    asm::unpin(&mut session, bench.shelf_i);
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.shelf_i).expect("placement");
    for pick in [&under, &member] {
        assert!(tool.pick(doc, pick.clone()).is_none());
    }
    common::into_to_space(&session, &mut tool);
    let (landed, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(landed, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("it commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let mut tool =
        PlacementEditor::edit(session.committed_doc(), bench.shelf_i).expect("placement");
    tool.choose_kind(0, VarKind::Axis, session.landed_pair());
    let said = tool.let_go(0);
    // The side the row does not name, once the named one is picked.
    let edge = {
        let index = asm::index_of(&session);
        let id = *index.edges_in(bench.shelf_i, 0).first().expect("edges");
        viewer::session::EdgeSelection {
            name: index.edge_name_of(id).expect("named").clone(),
            node: bench.shelf_i,
            body: 0,
        }
    };
    tool.focus(0);
    let events = tool.pick(session.committed_doc(), edge);
    let op = offered(&session, &mut tool);
    eprintln!(
        "the named side picked: {events:?} offered {} says {:?} pending {:?}",
        op.is_some(),
        tool.let_go(0),
        tool.pending().map(ToString::to_string)
    );
    assert_eq!(said.as_deref(), Some(TWO_FLAT), "as written");
}

/// A post on the origin, a cylinder, and a second one beside it placed
/// and mated axis to axis by its wall: the session, the copy, and the
/// second cylinder's extrude.
fn coaxial(label: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(label, tol), tol);
    let mut post = |x: f64, r: f64| {
        let profile = common::session_insert(
            &mut session,
            SessionOp::AddProfile {
                loops: vec![common::circle_at([x, 0.0], r)],
            },
        );
        common::session_insert(
            &mut session,
            SessionOp::AddExtrude {
                profile,
                distance: common::len(0.02),
            },
        )
    };
    let _base = post(0.0, 0.01);
    let pin = post(0.1, 0.005);
    session.pump();
    let (mut tool, copy) = common::place_and_edit(&mut session, pin.into());
    let index = asm::index_of(&session);
    let wall = common::displayed_face_at(&session, &index, &common::along_x(-1.0, 0.001, 0.01));
    let base = common::displayed_face_at(&session, &index, &common::along_x(1.0, 0.001, 0.01));
    tool.add_mate(VarKind::Axis);
    assert!(tool.pick(session.doc(), wall).is_none());
    assert!(tool.pick(session.doc(), base).is_none());
    common::into_to_space(&session, &mut tool);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("it commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    (session, copy, pin)
}

fn set_height(session: &mut DocSession, node: RecipeNodeId, height: f64) {
    let outcome = session.perform(SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: viewer::props::SlotValue::of(Dimension::Length, height).expect("a length"),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
}

fn offered(session: &DocSession, tool: &mut PlacementEditor) -> Option<SessionOp> {
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.offer(doc, ev, session.tol(), |op| session.bundle_door(op))
}

fn fault_of(session: &DocSession, copy: RecipeNodeId) -> Option<String> {
    let (doc, _) = session.landed_pair().expect("landed");
    common::solve(session, doc, session.tol())
        .fault(copy)
        .map(|fault| format!("{fault:?}"))
}

/// **An axis mate on two walls becomes a direction mate and lands**, its
/// walls read by their axes, whether or not a body it reads stands when
/// the kind is chosen: with the pin's height broken, the change made and
/// the height put back, the mate solves as it does otherwise.
#[test]
fn a_walls_direction_chosen_while_its_body_fails_solves_once_it_stands() {
    for broken in [false, true] {
        let (mut session, copy, pin) = coaxial("r9792-coaxial");
        assert_eq!(fault_of(&session, copy), None, "premise");
        if broken {
            set_height(&mut session, pin, 0.0);
            eprintln!("broken fault: {:?}", fault_of(&session, copy));
        }
        let mut tool = PlacementEditor::edit(session.committed_doc(), copy).expect("placement");
        tool.choose_kind(0, VarKind::Direction, session.landed_pair());
        eprintln!("broken {broken}: let go {:?}", tool.let_go(0));
        let op = offered(&session, &mut tool);
        eprintln!(
            "broken {broken}: offered {} pending {:?}",
            op.is_some(),
            tool.pending().map(ToString::to_string)
        );
        let Some(op) = op else {
            // Held: the same draft once the body stands.
            set_height(&mut session, pin, 0.02);
            let pair = session.landed_pair().expect("landed");
            let events = tool.reconcile(session.committed_doc(), pair);
            eprintln!("events {events:?}");
            tool.set_sense(0, tool.rows()[0].flip());
            let again = offered(&session, &mut tool);
            assert!(
                again.is_some(),
                "held though the body stands again: {:?}; the row says {:?}",
                tool.pending().map(ToString::to_string),
                tool.let_go(0)
            );
            continue;
        };
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        if broken {
            set_height(&mut session, pin, 0.02);
        }
        assert_eq!(fault_of(&session, copy), None, "broken {broken}");
    }
}

/// **A side the bundle wrote on a datum's x axis is not carried as its
/// z axis**: changed to a point and back, the row reads another axis than
/// the one written, with nothing said.
#[test]
fn a_mate_on_a_datums_x_axis_does_not_come_back_on_its_z_axis() {
    use pncad::document::pose::{PoseRole, RoleRead};
    let (mut session, copy, _) = coaxial("r9792-datum");
    let datum = {
        let space = session.committed_doc().node_space(copy).expect("a space");
        let outcome = session.perform(SessionOp::AddDatum { space });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        outcome.made.expect("a datum")
    };
    session.pump();
    let doc = session.committed_doc();
    let Some(Node::Place { constraints, .. }) = doc.node(copy).map(|n| n.written(doc)) else {
        panic!("a placement")
    };
    let mut mate = constraints
        .iter()
        .find_map(|c| c.mate().cloned())
        .expect("a mate");
    // Its far side as the API may write it: the datum's x axis.
    mate.to = RoleRead {
        read: Operand::Node(datum),
        role: Some(PoseRole::X),
    };
    let mut tool = PlacementEditor::edit(doc, copy).expect("placement");
    tool.add_written(doc, &mate);
    let at = tool.active().expect("the written row");
    assert_eq!(tool.rows()[at].kind(), VarKind::Axis, "premise");
    tool.choose_kind(at, VarKind::Point, session.landed_pair());
    tool.choose_kind(at, VarKind::Axis, session.landed_pair());
    let to = tool.rows()[at].side(MateSide::To);
    eprintln!("carried: {to:?} {:?}", tool.let_go(at));
    assert_eq!(to.datum(), None, "the x axis came back as the z axis");
}
