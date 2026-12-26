//! **A slot is written with every read that an insert writes there**
//! (REFERENCES DM6): a pose through its role and a member at its indices,
//! by the slot door and by the delete gesture, which hands a reader over
//! through that door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, ang, fname, len};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    Applied, AuthoredNode, BodyRead, CapEnd, Dimension, DocEdit, EditError, Formula, FreeVar,
    FreshEntry, Node, Operand, OperandSlot, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    SeatRead, SlotId, SlotKind, SlotValue, StableName, VarDecl, VarKind, apply,
};
use geom_core::Tol;

fn read(node: RecipeNodeId) -> Operand {
    Operand::output(node, 0)
}

/// `[0,4] × [0,3] × [0,2]`, extruded into `doc`.
fn slab(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let outline = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    )
}

/// Two of it, 2 and 2.5 tall, one per member of an index, yielded.
fn family(name: &str) -> (ProfileDoc, RecipeNodeId) {
    let (doc, k) = fixture::index(empty(name), "k", 2);
    let outline = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
    let taller = Formula::mul(fixture::scalar_of(k), len(0.5)).expect("a length");
    let (doc, family) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::add(len(2.0), taller).expect("a length"),
            slide: editor_core::straight(),
        },
    );
    (fixture::yielded(doc, family), family)
}

fn empty(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

fn cap(block: RecipeNodeId) -> StableName {
    fname(block, RoleSeg::Cap(CapEnd::End))
}

/// `node` deleted by the gesture.
fn deleted(doc: &ProfileDoc, node: RecipeNodeId) -> ProfileDoc {
    let splice = editor_core::continuation::splice(doc, node)
        .expect("the delete splices")
        .expect("the node is live");
    let mut run = editor_core::Recording::start(doc, Tol::witness());
    splice.apply(&mut run).expect("every hand-over is written");
    run.finish().expect("the action finishes").doc
}

/// The node `read` reads at `seat` of `node`, and through which role.
fn seated(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    seat: OperandSlot,
) -> (Operand, Option<PoseRole>, usize) {
    let held = doc.node(node).expect("the reader stays");
    let var = (held.operand_rows().into_iter())
        .find_map(|(at, var)| (at == seat).then_some(var))
        .expect("the seat");
    (
        doc.written_operand(var),
        held.seat_role(seat),
        held.body_read(seat).map_or(0, |read| read.at.len()),
    )
}

/// **The delete gesture hands over a pose read through a role with that
/// role**: a draft's pull along the normal of a plane on the deleted
/// chamfer, and a mirror and a split at the plane of a flag on it. Each
/// reads the block's own pose afterwards, through the role it read, and
/// builds.
///
/// Red if the seat is written with the pose and not its role: the door
/// refuses the kind.
#[test]
fn a_delete_hands_over_a_pose_with_the_role_it_is_read_through() {
    let (doc, block) = slab(empty("role_handed_over"));
    let struts = fixture::prism_edges(&doc, block, 4);
    let (doc, chamfer) = fixture::insert(
        doc,
        Node::chamfer(read(block), len(0.5), vec![struts[2].clone()]),
    );
    // The top's edge over the wall furthest from the chamfered strut.
    let rim = struts[4].clone();
    let normal = |on| {
        let top = Operand::select(read(on), vec![cap(block)]);
        RoleRead::through(fixture::plane(top), PoseRole::Normal)
    };
    let flag = |on| {
        let def = PoseDef::Flag {
            face: Operand::select(read(on), vec![cap(block)]),
            edge: Operand::select(read(on), vec![rim.clone()]),
        };
        RoleRead::through(Operand::Pose(Box::new(def)), PoseRole::Plane)
    };
    let draft = |on| -> AuthoredNode {
        let wall = fname(block, fixture::wall(&doc, block, 0));
        Node::draft(
            read(on),
            vec![wall],
            fixture::plane(Operand::select(read(on), vec![cap(block)])),
            normal(on),
            ang(0.03),
        )
    };
    let mirror = |on| Node::mirror(read(on), flag(on));
    let split = |on| Node::Split {
        target: read(on).into(),
        tool: RoleRead {
            read: Operand::Pose(Box::new(PoseDef::Slide {
                pose: flag(on),
                along: normal(on),
                by: len(-1.0),
            })),
            role: None,
        },
    };
    let readers: [(&str, OperandSlot, AuthoredNode, AuthoredNode); 3] = [
        ("draft", OperandSlot::Pull, draft(chamfer), draft(block)),
        ("mirror", OperandSlot::Plane, mirror(chamfer), mirror(block)),
        ("split", OperandSlot::Tool, split(chamfer), split(block)),
    ];
    for (what, seat, on_chamfer, on_block) in readers {
        let (held, reader) = fixture::insert(doc.clone(), on_chamfer);
        let after = deleted(&held, chamfer);
        // The same reader, inserted on the block.
        let (direct, twin) = fixture::insert(doc.clone(), on_block);
        assert_eq!(
            seated(&after, reader, seat),
            seated(&direct, twin, seat),
            "{what}: it reads what one inserted on the block reads"
        );
        let ev = eval::<f64>(&after);
        assert!(
            fixture::own_failure(&ev, reader).is_none(),
            "{what}: {:?}",
            ev.node_error(reader)
        );
    }
}

/// **A body seat is handed the member that the deleted node continues**,
/// at its index: a mirror's body and a split's, on a fillet of one member,
/// and on one member of a fillet of each.
///
/// Red if the gesture refuses, or hands over the family whole.
#[test]
fn a_delete_hands_a_body_seat_the_member_its_node_continues() {
    let (doc, family) = family("member_handed_over");
    let strut = fixture::prism_edges(&doc, family, 4)[2].clone();
    let k = doc.var_named("k").expect("the family's index");
    let own = BodyRead::indexed(family, vec![Formula::var(k, Dimension::Count)]);
    let member = || BodyRead::member(family, &[1]);
    let fillet = |of, doc: &ProfileDoc| {
        fixture::insert(
            doc.clone(),
            Node::fillet(of, len(0.25), vec![strut.clone()]),
        )
    };
    let (one, of_one) = fillet(member(), &doc);
    let (each, of_each) = fillet(own, &doc);
    let each = fixture::yielded(each, of_each);
    let top =
        |body: &BodyRead<Formula>| fixture::plane(Operand::select(body.clone(), vec![cap(family)]));
    let mirror = |body: BodyRead<Formula>| -> AuthoredNode {
        let plane = top(&body).into();
        Node::Mirror { body, plane }
    };
    let split = |target: BodyRead<Formula>| -> AuthoredNode {
        let tool = Operand::Pose(Box::new(PoseDef::Slide {
            pose: top(&target).into(),
            along: RoleRead::through(top(&target), PoseRole::Normal),
            by: len(-1.0),
        }));
        let tool = tool.into();
        Node::Split { target, tool }
    };
    for (what, held, fillet, body) in [
        ("a fillet of one", one, of_one, read(of_one).into()),
        (
            "one fillet of each",
            each,
            of_each,
            BodyRead::member(of_each, &[1]),
        ),
    ] {
        for (seat, on_fillet, on_member) in [
            (OperandSlot::Body, mirror(body.clone()), mirror(member())),
            (OperandSlot::Target, split(body.clone()), split(member())),
        ] {
            let (held, reader) = fixture::insert(held.clone(), on_fillet);
            let after = deleted(&held, fillet);
            let (direct, twin) = fixture::insert(doc.clone(), on_member);
            assert_eq!(
                seated(&after, reader, seat),
                seated(&direct, twin, seat),
                "{what}, {seat:?}"
            );
            assert_eq!(seated(&after, reader, seat).2, 1, "{what}: one index");
            let ev = eval::<f64>(&after);
            assert!(
                fixture::own_failure(&ev, reader).is_none(),
                "{what}, {seat:?}: {:?}",
                ev.node_error(reader)
            );
        }
    }
}

/// `read` written at operand `seat` of `node`.
fn written(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    seat: OperandSlot,
    read: impl Into<SeatRead>,
) -> Result<Applied<ProfileProgram>, EditError> {
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Operand(seat),
        value: SlotValue::Read(read.into()),
        fresh: Vec::new(),
    };
    apply(doc, &edit, Tol::witness())
}

/// Two boxes, 2 and 2.5 tall, one per member of an index; and in their
/// space a body that is the first of them, a datum, and a split of that
/// body at its middle.
struct Scene {
    doc: ProfileDoc,
    family: RecipeNodeId,
    single: RecipeNodeId,
    frame: editor_core::VarId,
    split: RecipeNodeId,
    middle: Operand,
}

fn scene() -> Scene {
    let (doc, family) = family("slot_door");
    let (doc, single) = fixture::insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![BodyRead::member(family, &[0])]),
        },
    );
    let home = fixture::space(&doc, single);
    let stand = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(home), stand));
    let frame = doc.output(datum, 0).expect("a datum's frame");
    let top: RoleRead<Operand> = RoleRead::plain(fixture::plane(Operand::select(
        BodyRead::member(family, &[0]),
        vec![cap(family)],
    )));
    let middle = Operand::Pose(Box::new(PoseDef::Slide {
        along: RoleRead::through(top.read.clone(), PoseRole::Normal),
        pose: top,
        by: len(-1.0),
    }));
    let (doc, split) = fixture::insert(
        doc,
        Node::Split {
            target: read(single).into(),
            tool: middle.clone().into(),
        },
    );
    Scene {
        doc,
        family,
        single,
        frame,
        split,
        middle,
    }
}

/// **The slot door replaces a read whole**: a role is written and taken
/// off again, and so is a member's index. A role that yields another kind
/// than the seat's is refused with the kind it yields, as the insert
/// refuses it; a role at a seat that reads no pose, or at a number, is
/// refused the same way; and an index at a seat that reads no body is a
/// slot the node does not have.
///
/// Red if the door keeps the part of the read the seat had, or drops the
/// one written.
#[test]
fn the_slot_door_writes_a_read_whole() {
    let Scene {
        doc,
        family,
        single,
        frame,
        split,
        middle,
    } = scene();
    let tool = OperandSlot::Tool;
    let was = seated(&doc, split, tool);
    let through = |role| RoleRead::through(Operand::Var(frame), role);
    let onto = written(&doc, split, tool, through(PoseRole::Xy))
        .expect("a plane slot reads a frame's xy")
        .doc;
    let on_the_frame = |role| (Operand::Var(frame), Some(role), 0);
    assert_eq!(seated(&onto, split, tool), on_the_frame(PoseRole::Xy));
    let turned = written(&onto, split, tool, through(PoseRole::Yz))
        .expect("and its yz")
        .doc;
    assert_eq!(seated(&turned, split, tool), on_the_frame(PoseRole::Yz));
    let back = written(&onto, split, tool, middle)
        .expect("a plane read plainly")
        .doc;
    assert_eq!(
        seated(&back, split, tool),
        was,
        "the role goes with the read"
    );

    let kind_refused =
        |refused: Result<Applied<ProfileProgram>, EditError>, at: SlotId| match refused {
            Err(EditError::SlotVarKind {
                slot,
                found,
                expected,
                ..
            }) if slot == at => (found, expected),
            other => panic!("refused by kind: {:?}", other.map(|held| held.record)),
        };
    let axis = (VarKind::Axis, SlotKind::Is(VarKind::Plane));
    let refused = written(&doc, split, tool, through(PoseRole::X));
    assert_eq!(kind_refused(refused, SlotId::Operand(tool)), axis);
    let node = Node::Split {
        target: read(single).into(),
        tool: through(PoseRole::X),
    };
    let refused = Err(fixture::insert_refused(&doc, node));
    assert_eq!(kind_refused(refused, SlotId::Operand(tool)), axis);

    let target = OperandSlot::Target;
    let refused = written(&doc, split, target, through(PoseRole::Xy));
    assert_eq!(
        kind_refused(refused, SlotId::Operand(target)),
        (VarKind::Plane, SlotKind::Is(VarKind::Body))
    );
    let member = BodyRead::member(family, &[1]);
    let refused = written(&doc, split, tool, member.clone());
    assert!(
        matches!(
            refused,
            Err(EditError::UnknownSlot { slot: SlotId::Index { seat, k: 0 }, .. }) if seat == tool
        ),
        "{:?}",
        refused.map(|held| held.record)
    );

    let one = written(&doc, split, target, member)
        .expect("a member at its index")
        .doc;
    let held = |doc: &ProfileDoc| seated(doc, split, target);
    let out = |doc: &ProfileDoc, node| Operand::Var(doc.output(node, 0).expect("a body"));
    assert_eq!(held(&one), (out(&one, family), None, 1));
    let plain = written(&one, split, target, read(single))
        .expect("a body read whole")
        .doc;
    assert_eq!(held(&plain), (out(&plain, single), None, 0));

    // At a number.
    let block = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .expect("an extrude");
    let edit = DocEdit::SetParam {
        node: block,
        slot: SlotId::Distance,
        value: through(PoseRole::Xy).into(),
        fresh: Vec::new(),
    };
    let refused = apply(&doc, &edit, Tol::witness());
    assert_eq!(kind_refused(refused, SlotId::Distance).0, VarKind::Plane);
}

/// **An index written with its read reads the edit's fresh table**, as an
/// insert's does. Red if the door refuses the entry as read by nothing.
#[test]
fn a_member_written_reads_the_edits_fresh_table() {
    let Scene {
        doc, family, split, ..
    } = scene();
    let which = BodyRead::indexed(family, vec![Formula::fresh(0, Dimension::Count)]);
    let edit = |value: SeatRead| DocEdit::SetParam {
        node: split,
        slot: SlotId::Operand(OperandSlot::Target),
        value: SlotValue::Read(value),
        fresh: vec![FreshEntry {
            name: None,
            decl: VarDecl::Free(FreeVar::Count { value: 1 }),
        }],
    };
    let applied = apply(&doc, &edit(which.into()), Tol::witness()).expect("the index is fresh");
    let [index] = applied.record.fresh[..] else {
        panic!("one minted: {:?}", applied.record)
    };
    let held = (applied.doc.node(split))
        .and_then(|node| node.body_read(OperandSlot::Target))
        .expect("the target");
    assert_eq!(held.at, [index]);
    let refused = apply(&doc, &edit(read(split).into()), Tol::witness());
    assert!(refused.is_err(), "an entry nothing reads");
}

/// **A read is serialized as the insert's is**, whichever part of what it
/// reads the seat takes, and read back as itself.
#[test]
fn a_seat_read_is_serialized_as_an_inserts_is() {
    let node = RecipeNodeId::new(3, 7);
    let role = RoleRead::through(read(node), PoseRole::Xy);
    let member = BodyRead::member(node, &[1]);
    for (seat, inserted) in [
        (SeatRead::from(read(node)), as_json(&read(node))),
        (role.clone().into(), as_json(&role)),
        (member.clone().into(), as_json(&member)),
    ] {
        let json = as_json(&seat);
        assert_eq!(json, inserted);
        let back: SeatRead = serde_json::from_str(&json).expect("reads back");
        assert_eq!(back, seat);
    }
    for broken in [
        r#"{"read": {"Node": "3:0000000000000007"}}"#,
        r#"{"role": "Xy"}"#,
        r#"{"read": {"Node": "3:0000000000000007"}, "at": []}"#,
        r#"{"read": {"Node": "3:0000000000000007"}, "at": [], "role": "Xy"}"#,
    ] {
        assert!(
            serde_json::from_str::<SeatRead>(broken).is_err(),
            "{broken}"
        );
    }
}

fn as_json(value: &impl serde::Serialize) -> String {
    serde_json::to_string(value).expect("serializes")
}

/// **A split, an inline and a flatten carry a read's role** where they
/// re-point it: a mirror that is kept reads the plane of a flag on a copy
/// that is cut away, on the instance's copy, on the inlined one and, once
/// that is flattened, on the copied body.
///
/// Red if the re-point writes the pose and not its role: each refuses.
#[test]
fn a_split_and_its_inline_carry_a_role() {
    let (doc, block) = slab(empty("role_across_a_cut"));
    let (doc, copy) = fixture::place(doc, block);
    let edge = fixture::prism_edges(&doc, block, 4)[4].clone();
    let on = |name| Operand::select(read(copy), vec![name]);
    let flag = PoseDef::Flag {
        face: on(cap(block)),
        edge: on(edge),
    };
    let plane = RoleRead::through(Operand::Pose(Box::new(flag)), PoseRole::Plane);
    let (doc, image) = fixture::insert(doc, Node::mirror(read(copy), plane));
    let role = |doc: &ProfileDoc| seated(doc, image, OperandSlot::Plane).1;
    assert_eq!(role(&doc), Some(PoseRole::Plane), "the premise");

    let profile = (doc.ids().into_iter())
        .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
        .expect("the box's profile");
    let cut = [profile, block, copy].into();
    let part = editor_core::DocumentId::derive("role_across_a_cut_part");
    let out = fixture::split_world(&doc, &cut, part, Tol::witness(), None)
        .unwrap_or_else(|error| panic!("splits: {error}"));
    assert_eq!(role(&out.remainder), Some(PoseRole::Plane));
    let mut store = fixture::resolver::PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
    let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|error| panic!("inlines: {error}"));
    assert_eq!(role(&back.doc), Some(PoseRole::Plane));
    let flat = fixture::round_trip::flat(&back);
    assert_eq!(role(&flat), Some(PoseRole::Plane));
    let ev = eval::<f64>(&flat);
    assert!(
        fixture::own_failure(&ev, image).is_none(),
        "{:?}",
        ev.node_error(image)
    );
}
