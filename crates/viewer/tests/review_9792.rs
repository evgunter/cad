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

const TWO_FLAT: &str = "an axis mate cannot read the two flat faces it held";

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
                loops: vec![common::circle_at([x, 0.0], r).into()],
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
            // Held, and said why: by the body that failed.
            let said = tool.pending().map(ToString::to_string);
            let failed = viewer::nodes::spelled(&session.committed_doc().spoken(pin));
            assert!(
                said.as_deref()
                    .is_some_and(|said| said.ends_with(&format!("is not known: {failed} failed"))),
                "{said:?}"
            );
            // The same draft once the body stands.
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
        let outcome = session.perform(SessionOp::AddDatum { space, seat: None });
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

/// **Every face and edge drawn has a carrier the editor finds**, so a
/// direction mate given it is never told its body does not evaluate, and
/// one it cannot read is said by its shape: a pin beside a block, its halves,
/// its mirror, a row of it, and an instance.
#[test]
fn every_entity_drawn_is_known_by_its_carrier() {
    use pncad::document::Operand;
    use viewer::placement::{MatePick, PlacementError};
    let tol = Tol::witness();
    let build = |op: &str| {
        let mut session = common::inline_without_door(Doc::empty_derived(op, tol), tol);
        let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.02]);
        let circle = common::session_insert(
            &mut session,
            SessionOp::AddProfile {
                loops: vec![common::circle_at([0.01, 0.01], 0.004).into()],
            },
        );
        let pin = common::session_insert(
            &mut session,
            SessionOp::AddExtrude {
                profile: circle,
                distance: common::len(0.03),
            },
        );
        let row = |input: Operand, axis| SessionOp::AddPattern {
            input,
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(axis),
                spacing: common::len(0.05),
            },
        };
        use pncad::document::TargetAxis as T;
        let _ = match op {
            "instance" => {
                let bench = asm::bench("r9792-carriers", tol);
                return asm::open_bench(&bench, tol);
            }
            "plain" => pin,
            "row" => common::session_insert(&mut session, row(pin.into(), T::X)),
            "split" => {
                let plane = common::cut_across(&session, pin, 0.01);
                common::session_insert(
                    &mut session,
                    SessionOp::AddSplit {
                        target: pin.into(),
                        plane,
                    },
                )
            }
            "mirror" => {
                let plane = common::cut_across(&session, pin, 0.04);
                common::session_insert(
                    &mut session,
                    SessionOp::AddMirror {
                        body: pin.into(),
                        plane,
                    },
                )
            }
            _ => unreachable!(),
        };
        session.pump();
        let (_, _) =
            common::place_and_edit(&mut session, if op == "plain" { pin } else { block }.into());
        session.pump();
        session
    };
    let mut wrong = Vec::new();
    for op in ["plain", "row", "split", "mirror", "instance"] {
        let session = build(op);
        let doc = session.committed_doc();
        let index = asm::index_of(&session);
        let copies = common::drawn_copies(doc);
        let mut picks: Vec<MatePick> = (1..)
            .map_while(|id| index.face_of(id).ok())
            .map(MatePick::from)
            .collect();
        let faces = picks.len();
        for node in viewer::world::drawn_nodes(doc, &viewer::world::RunStanding::healthy()) {
            for body in 0..8 {
                for &id in index.edges_in(node, body) {
                    picks.push(
                        viewer::session::EdgeSelection {
                            name: index.edge_name_of(id).expect("named").clone(),
                            node,
                            body,
                        }
                        .into(),
                    );
                }
            }
        }
        eprintln!(
            "{op}: {faces} faces, {} picks, {} copies",
            picks.len(),
            copies.len()
        );
        assert!(faces > 6 && !copies.is_empty(), "premise: {op} is drawn");
        for copy in &copies {
            let blank = PlacementEditor::edit(doc, *copy).expect("placement");
            // A row's own member on its own side is
            // `a_standing_bodys_face_is_not_said_to_have_no_value`'s.
            let own = |pick: &&MatePick| op != "row" || pick.node() != *copy;
            for pick in picks.iter().filter(own) {
                for kind in [VarKind::Direction, VarKind::Point] {
                    // Both sides of one row, the pick on each in turn.
                    let mut tool = blank.clone();
                    tool.add_mate(kind);
                    let events = tool.pick(doc, pick.clone());
                    let _ = tool.reconcile(doc, session.landed_pair().expect("landed"));
                    let said = tool.let_go(0);
                    if said
                        .as_deref()
                        .is_some_and(|said| said.contains("the face") || said.contains("the edge"))
                    {
                        wrong.push(format!("{op}: {pick:?} {events:?}: {said:?}"));
                    }
                    let far = picks
                        .iter()
                        .find(|p| p.node() != pick.node() && p.node() != *copy);
                    if let Some(far) = far {
                        let _ = tool.pick(doc, far.clone());
                        let (d, ev) = session.landed_pair().expect("landed");
                        let out = tool.proposal(d, ev, tol);
                        if matches!(
                            out,
                            Err(PlacementError::EntityUnknown { .. }
                                | PlacementError::MemberUnread { .. })
                        ) {
                            wrong.push(format!("{op}: {pick:?}, {far:?}: {out:?}"));
                        }
                    }
                }
            }
        }
    }
    let n = wrong.len();
    wrong.truncate(6);
    assert!(n == 0, "{n}: {wrong:#?}");
}

/// The sentence of a pick whose body has no value is one sentence.
#[test]
fn the_unknown_entitys_sentence_is_spaced_as_one() {
    let said = viewer::placement::PlacementError::EntityUnknown {
        row: viewer::placement::RowAt {
            row: 0,
            mate: 1,
            pair: None,
        },
        side: MateSide::To,
        kind: VarKind::Direction,
        failed: None,
    }
    .to_string();
    assert!(!said.contains("  "), "{said:?}");
}

/// **A row of copies mated by a face of one of its members** is refused
/// as a plane mate by the door; as a direction mate it is not told that
/// its body, which stands, does not evaluate.
#[test]
fn a_standing_bodys_face_is_not_said_to_have_no_value() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("r9792-row", tol), tol);
    let block = common::xy_box_in(&mut session, [0.02, 0.02, 0.02]);
    let pin = common::xy_box_in(&mut session, [0.01, 0.01, 0.03]);
    let row = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: pin.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.05),
            },
        },
    );
    let (_, copy) = common::place_and_edit(&mut session, block.into());
    session.pump();
    let doc = session.committed_doc();
    let index = asm::index_of(&session);
    let cap = |node: RecipeNodeId| {
        (1..)
            .map_while(|id| index.face_of(id).ok())
            .find(|face| face.node == node && format!("{:?}", face.name.path).contains("Cap(End, "))
            .expect("a cap")
    };
    let mut got = Vec::new();
    for kind in [VarKind::Plane, VarKind::Direction] {
        let mut tool = PlacementEditor::edit(doc, row).expect("the row is a placement");
        tool.add_mate(kind);
        for face in [cap(row), cap(copy)] {
            let events = tool.pick(doc, face);
            assert!(events.is_none(), "{events:?}");
        }
        common::into_to_space(&session, &mut tool);
        let op = offered(&session, &mut tool);
        let pending = tool.pending().map(ToString::to_string);
        let refusal = op.is_some().then(|| {
            let (d, ev) = session.landed_pair().expect("landed");
            tool.proposal(d, ev, tol).err().map(|e| e.to_string())
        });
        got.push((kind, op.is_some(), pending, refusal));
    }
    assert!(!got[0].1, "premise: the plane mate is refused: {got:#?}");
    assert!(
        !got[1]
            .2
            .as_deref()
            .is_some_and(|said| said.contains("does not evaluate, so")),
        "{got:#?}"
    );
}

/// **No two new rows of one editor share a key**, whatever reloads its
/// draft between them: a discard, a Place landing.
#[test]
fn a_new_rows_key_is_never_given_again() {
    let tol = Tol::witness();
    let bench = asm::bench("r9792-keys", tol);
    let session = asm::open_bench(&bench, tol);
    let doc = session.committed_doc();
    let mut tool = PlacementEditor::edit(doc, bench.post_b).expect("a placement");
    let mut keys = Vec::new();
    let mut add = |tool: &mut PlacementEditor| {
        tool.add_mate(VarKind::Plane);
        keys.push(tool.rows().last().expect("the new row").key());
    };
    add(&mut tool);
    tool.discard(doc);
    add(&mut tool);
    // The placement gone from the document, then back.
    let without = Doc::empty_derived("r9792-other", tol);
    tool.placed(&without, bench.post_b);
    assert!(tool.door().is_none(), "premise: the draft is gone");
    tool.placed(doc, bench.post_b);
    add(&mut tool);
    assert!(
        keys[0] != keys[1] && keys[1] != keys[2] && keys[0] != keys[2],
        "{keys:?}"
    );
}
