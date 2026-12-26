//! **A draft is a document node** (`docs/DRAFT-DESIGN.md`):
//! `Node::Draft { walls, neutral, pull, angle }` turns the selected
//! walls of a body about their lines in the neutral plane until each
//! makes `angle` with the pull. It reads a `Faces` selection, a `Plane`
//! and a heading, and every cell keeps its name.
//!
//! The closed forms are of the part's sections: a wall drafted by `α`
//! from `z = z₀` stands at height `z` by `(z − z₀)·tan α` further into
//! its material, so a drafted box's section is its rectangle less twice
//! that on each side, and a pocket's its rectangle plus twice that.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::eval;
use crate::fixture::{self, ang, fname, len};
use editor_core::names::{EntityKey, EntityRef};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    AuthoredNode, BodyRead, CapEnd, DocEdit, EditError, EntityKind, EvalOptions, Evaluation, Node,
    NodeErrorKind, Operand, OperandSlot, ProfileDoc, RecipeNodeId, RoleSeg, SiteName, SlotId,
    SlotKind, StableName, VarKind, apply, load, save,
};
use geom_core::{Dual64, Interval, Tol};
use topo::{Body, DraftError};

const DEG: f64 = core::f64::consts::PI / 180.0;
const TWO: f64 = 2.0 * DEG;

fn body<T: editor_core::test_support::AnyEvaluate>(
    ev: &Evaluation<T>,
    id: RecipeNodeId,
) -> &Body<T> {
    match ev.usable(id) {
        Ok(v) => (v.payload.output_body(0).expect("one body")).body(),
        Err(_) => panic!("node {id:?} did not build: {:?}", ev.node_error(id)),
    }
}

#[track_caller]
fn volume_is(b: &Body<f64>, want: f64) {
    let measured = topo::test_support::finished("the measured body", b.clone(), Tol::witness());
    let got =
        topo::test_support::pinned_volume("the measured body", &measured, Tol::witness()).volume;
    assert!(
        (got - want).abs() < 1e-9,
        "volume {got}, closed form {want}"
    );
}

fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The outline extruded `h` up its own z.
fn slab(doc: ProfileDoc, loops: Vec<Vec<(f64, f64)>>, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(loops)));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    )
}

fn empty(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

/// `[0,4] × [0,3] × [0,2]`.
fn block() -> (ProfileDoc, RecipeNodeId) {
    slab(
        empty("drafted_block"),
        vec![rect((0.0, 4.0), (0.0, 3.0))],
        2.0,
    )
}

/// The block's four side walls, by name.
fn sides(doc: &ProfileDoc, block: RecipeNodeId) -> Vec<StableName> {
    (0..4)
        .map(|i| fname(block, fixture::wall(doc, block, i)))
        .collect()
}

/// `base` less the slab of `outline` over `z`, in `base`'s coordinates.
fn pocketed_by(
    (doc, base): (ProfileDoc, RecipeNodeId),
    outline: Vec<(f64, f64)>,
    z: (f64, f64),
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, tool) = slab(doc, vec![outline], z.1 - z.0);
    let at = editor_core::Frame {
        translation: [0.0, 0.0, z.0],
        ..editor_core::Frame::IDENTITY
    };
    let (doc, tool) =
        fixture::against(doc, Operand::output(base, 0), Operand::output(tool, 0), &at);
    fixture::insert(
        doc,
        Node::Subtract {
            from: Operand::output(base, 0).into(),
            tool: Operand::output(tool, 0).into(),
        },
    )
}

/// The block with the pocket `[1,3] × [1,2]` cut from the top down to
/// `z = 0.5`.
fn pocketed() -> (ProfileDoc, RecipeNodeId) {
    pocketed_by(block(), rect((1.0, 3.0), (1.0, 2.0)), (0.5, 3.0))
}

/// The plane faces of `node`'s body whose outward normal is level.
fn upright(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    faces(ev, node, |n, _| n[2].abs() < 0.5)
}

/// The names of the plane faces `wanted` of (outward normal, origin).
fn faces(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    wanted: impl Fn([f64; 3], &dyn Fn([f64; 3]) -> f64) -> bool,
) -> Vec<StableName> {
    let solid = body(ev, node);
    let table = ev.table_at(node).expect("a table");
    solid
        .faces()
        .filter_map(|(face, _)| {
            let p = topo::face_normal::face_plane(solid, face)?;
            let off = |at: [f64; 3]| {
                (geom_core::Point3::new(at[0], at[1], at[2]) - p.origin).dot(p.normal)
            };
            wanted(p.normal.to_array(), &off).then(|| {
                table
                    .name_of(&EntityRef {
                        body: 0,
                        key: EntityKey::Face(face),
                    })
                    .expect("every face is named")
                    .clone()
            })
        })
        .collect()
}

/// The one plane face of outward normal `n` through `at`.
fn facing(doc: &ProfileDoc, node: RecipeNodeId, n: [f64; 3], at: [f64; 3]) -> StableName {
    let ev = eval::<f64>(doc);
    let mut found = faces(&ev, node, |m, off| {
        (0..3).all(|i| (m[i] - n[i]).abs() < 1e-6) && off(at).abs() < 1e-6
    });
    assert_eq!(found.len(), 1, "one face stands there");
    found.remove(0)
}

/// `target`'s `walls` drafted by `angle` along its z from its level
/// plane at `z0`, both read off its own faces.
fn from_level(
    doc: &ProfileDoc,
    target: RecipeNodeId,
    walls: Vec<StableName>,
    z0: f64,
    angle: f64,
) -> AuthoredNode {
    let read = Operand::output(target, 0);
    let level = |z| fixture::plane_on(doc, read.clone(), [0.0, 0.0, z], [0.0, 0.0, 1.0]);
    Node::draft(
        read.clone(),
        walls,
        level(z0),
        RoleRead::through(level(0.0).read, PoseRole::Normal),
        ang(angle),
    )
}

/// The block drafted at 2° from its middle.
fn drafted_block() -> (ProfileDoc, RecipeNodeId) {
    let (doc, block) = block();
    let draft = from_level(&doc, block, sides(&doc, block), 1.0, TWO);
    fixture::insert(doc, draft)
}

/// `∫ (a + p·s)(b + p·s) ds` over `s` in `from..to`.
fn frustum(a: f64, b: f64, p: f64, from: f64, to: f64) -> f64 {
    let at = |s: f64| a * b * s + (a + b) * p * s * s / 2.0 + p * p * s * s * s / 3.0;
    at(to) - at(from)
}

fn block_volume(z0: f64, angle: f64) -> f64 {
    frustum(4.0, 3.0, -2.0 * angle.tan(), -z0, 2.0 - z0)
}

fn pocket_volume(z0: f64, angle: f64) -> f64 {
    frustum(2.0, 1.0, 2.0 * angle.tan(), 0.5 - z0, 2.0 - z0)
}

/// `doc` with `node`'s draft angle set to `angle`.
fn at_angle(doc: &ProfileDoc, node: RecipeNodeId, angle: f64) -> ProfileDoc {
    apply(
        doc,
        &DocEdit::SetParam {
            node,
            slot: SlotId::DraftAngle,
            value: ang(angle).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the angle edits")
    .doc
}

fn refusal(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = eval::<f64>(doc);
    match fixture::own_failure(&ev, node) {
        Some(e) => e.kind.clone(),
        None => panic!("expected a refusal at {node:?}, got {:?}", ev.stand(node)),
    }
}

/// The draft's own refusal, and the names its site cites, in order.
fn draft_refusal(doc: &ProfileDoc, node: RecipeNodeId) -> (DraftError<f64>, Vec<StableName>) {
    match refusal(doc, node) {
        NodeErrorKind::Draft { error, site } => {
            let names = site
                .entries
                .iter()
                .map(|e| match &e.cited {
                    SiteName::Named(name) => name.clone(),
                    other => panic!("every cell of the operand is named, got {other:?}"),
                })
                .collect();
            (*error, names)
        }
        other => panic!("expected the draft's refusal, got {other:?}"),
    }
}

// ---- What it builds. ----

/// **The box**: four walls drafted from the base, the middle and the top
/// match the closed form, and each name of the block is read on the
/// drafted body at the same kind of cell, with one row of the draft's
/// own, its body's.
#[test]
fn a_drafted_box_is_its_frustum_under_the_boxs_names() {
    let (doc, block) = block();
    let walls = sides(&doc, block);
    for (z0, angle) in [(0.0, TWO), (1.0, TWO), (2.0, -TWO)] {
        let node = from_level(&doc, block, walls.clone(), z0, angle);
        let (doc, draft) = fixture::insert(doc.clone(), node);
        let ev = eval::<f64>(&doc);
        volume_is(body(&ev, draft), block_volume(z0, angle));
        let (was, is) = (ev.table_at(block).unwrap(), ev.table_at(draft).unwrap());
        let cells = |t: &editor_core::NameTable| {
            t.iter()
                .filter(|(n, _)| n.kind != EntityKind::Body)
                .map(|(n, e)| (n.clone(), e.clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(cells(was), cells(is), "every cell keeps its name");
        let own: Vec<_> = is.iter().filter(|(n, _)| n.node == draft).collect();
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].0.kind, EntityKind::Body);
    }
}

/// **A wall with a round hole through it drafts**: the hole keeps its
/// bore, whose axis meets the turned wall as far in as the wall is at its
/// height, and every name stands.
#[test]
fn a_drafted_wall_keeps_its_round_hole() {
    let (doc, base) = block();
    let disc = editor_core::LoopProgram::circle(0.0, 0.0, 0.5).expect("finite");
    let outline = editor_core::ProfileProgram {
        loops: vec![disc.into()],
        ..fixture::desc(Vec::new())
    };
    let (doc, disc) = fixture::insert(doc, Node::Profile(outline));
    let (doc, rod) = fixture::insert(
        doc,
        Node::Extrude {
            profile: disc.into(),
            distance: len(6.0),
            slide: editor_core::straight(),
        },
    );
    // The rod's own z along the block's x.
    let at = editor_core::Frame {
        columns: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        translation: [-1.0, 1.5, 1.2],
    };
    let (base, rod) = (Operand::output(base, 0), Operand::output(rod, 0));
    let (doc, rod) = fixture::against(doc, base.clone(), rod, &at);
    let (doc, part) = fixture::insert(
        doc,
        Node::Subtract {
            from: base.into(),
            tool: Operand::output(rod, 0).into(),
        },
    );
    let wall = facing(&doc, part, [1.0, 0.0, 0.0], [4.0, 0.0, 0.0]);
    let angle = 5.0 * DEG;
    let node = from_level(&doc, part, vec![wall], 0.0, angle);
    let (doc, draft) = fixture::insert(doc, node);
    let ev = eval::<f64>(&doc);
    let drafted =
        topo::test_support::finished("the drafted body", body(&ev, draft).clone(), Tol::witness());
    let got = topo::test_support::pinned_volume("the drafted body", &drafted, Tol::witness());
    let hole = core::f64::consts::PI * 0.25 * (4.0 - 1.2 * angle.tan());
    let want = 24.0 - 6.0 * angle.tan() - hole;
    assert!((got.volume - want).abs() < 1e-5, "{} is {want}", got.volume);
}

/// **The rounds on a block's upright edges draft with its walls**: each
/// section is the rounded rectangle moved in all round, and every name
/// stands.
#[test]
fn a_block_drafts_with_the_rounds_on_its_edges() {
    let (doc, base) = block();
    let ev = eval::<f64>(&doc);
    let upright: Vec<StableName> = (ev.table_at(base).expect("a table").iter())
        .map(|(name, _)| name.clone())
        .filter(|name| matches!(name.path[..], [editor_core::RoleSeg::LateralEdge(_)]))
        .collect();
    assert_eq!(upright.len(), 4);
    let r = 0.5;
    let (doc, part) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(r),
            selection: Operand::select(Operand::output(base, 0), upright),
        },
    );
    let ev = eval::<f64>(&doc);
    let caps = faces(&ev, part, |n, _| n[2].abs() > 0.5);
    let walls: Vec<StableName> = (ev.table_at(part).expect("a table").iter())
        .map(|(name, _)| name.clone())
        .filter(|name| name.kind == EntityKind::Face && !caps.contains(name))
        .collect();
    assert_eq!(walls.len(), 8);
    let node = from_level(&doc, part, walls, 0.0, TWO);
    let (doc, draft) = fixture::insert(doc, node);
    let ev = eval::<f64>(&doc);
    let drafted =
        topo::test_support::finished("the drafted body", body(&ev, draft).clone(), Tol::witness());
    let got = topo::test_support::pinned_volume("the drafted body", &drafted, Tol::witness());
    // ∫₀² (r − z·tan α)² dz.
    let squares = (r.powi(3) - (r - 2.0 * TWO.tan()).powi(3)) / (3.0 * TWO.tan());
    let want = block_volume(0.0, TWO) - (4.0 - core::f64::consts::PI) * squares;
    assert!((got.volume - want).abs() < 1e-5, "{} is {want}", got.volume);
}

/// **The box with a pocket**, every upright wall selected by name off the
/// evaluated part: the block widens downward and the pocket narrows to
/// its floor.
#[test]
fn a_drafted_pocket_is_its_frusta() {
    let (doc, part) = pocketed();
    let walls = upright(&eval::<f64>(&doc), part);
    assert_eq!(walls.len(), 8);
    let node = from_level(&doc, part, walls, 2.0, TWO);
    let (doc, draft) = fixture::insert(doc, node);
    let want = |a| block_volume(2.0, a) - pocket_volume(2.0, a);
    volume_is(body(&eval::<f64>(&doc), draft), want(TWO));

    // It saves and loads as the document it was, and an edit of the angle
    // replays, there and back.
    let text = save(&doc, Tol::witness()).expect("saves");
    let back = load(&text, Tol::witness()).expect("loads");
    assert!(back.bit_eq(&doc));
    assert_eq!(save(&back, Tol::witness()).expect("re-saves"), text);
    let three = at_angle(&back, draft, 3.0 * DEG);
    let (before, after) = (eval::<f64>(&back), eval::<f64>(&three));
    volume_is(body(&after, draft), want(3.0 * DEG));
    assert_ne!(
        before.value(draft).unwrap().content_key,
        after.value(draft).unwrap().content_key
    );
    let again = eval::<f64>(&at_angle(&three, draft, TWO));
    assert_eq!(
        again.value(draft).unwrap().content_key,
        before.value(draft).unwrap().content_key
    );
}

/// **The angle is the wall's own with the pull**, not an amount added to
/// its lean: a draft of a drafted part sets the same walls, named as the
/// box named them, to the second angle.
#[test]
fn a_second_draft_sets_the_angle_and_reads_the_first_boxs_names() {
    let (doc, first) = drafted_block();
    let block = doc.selected_names_body(first);
    let node = from_level(&doc, first, sides(&doc, block), 1.0, 5.0 * DEG);
    let (doc, second) = fixture::insert(doc, node);
    volume_is(
        body(&eval::<f64>(&doc), second),
        block_volume(1.0, 5.0 * DEG),
    );
}

/// The box at the certified scalar; and a dual, which certifies nothing,
/// refuses typed.
#[test]
fn the_interval_drafts_and_a_dual_refuses() {
    let (doc, draft) = drafted_block();
    body(&eval::<Interval>(&doc), draft);
    let ev = eval::<Dual64>(&doc);
    assert!(matches!(
        fixture::own_failure(&ev, draft).map(|e| &e.kind),
        Some(NodeErrorKind::DraftLaneUnsupported { scalar: "dual" })
    ));
}

/// **A drafted part goes on being modelled**: an edge between two drafted
/// walls, by the box's name for it, takes a fillet, and deleting the
/// draft leaves the fillet on the box.
#[test]
fn a_drafted_edge_fillets_and_a_deleted_draft_hands_its_readers_the_box() {
    let (doc, draft) = drafted_block();
    let block = doc.selected_names_body(draft);
    let edge = fixture::prism_edges(&doc, block, 4)[2].clone();
    let (doc, fillet) = fixture::insert(
        doc,
        Node::fillet(Operand::output(draft, 0), len(0.25), vec![edge]),
    );
    let ev = eval::<f64>(&doc);
    assert_eq!(body(&ev, fillet).faces().count(), 7);

    // The delete gesture hands the fillet the body the draft continues.
    let splice = editor_core::continuation::splice(&doc, draft)
        .expect("the delete splices")
        .expect("the draft is live");
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut run).expect("the splice applies");
    let doc = run.finish().expect("the action finishes").doc;
    let ev = eval::<f64>(&doc);
    let quarter = 0.25 * 0.25 * (1.0 - core::f64::consts::FRAC_PI_4) * 2.0;
    volume_is(body(&ev, fillet), 24.0 - quarter);
}

/// **A name read in a draft goes on when what it was drafted from is
/// deleted**: a copy of a chamfered block, drafted, and chamfered again
/// at the opposite edge, by the first chamfer's name for it. Deleting the
/// first chamfer drafts a copy of the block, and the edge returns to the
/// block's name.
#[test]
fn a_name_carried_through_a_draft_returns_when_its_minter_is_deleted() {
    let (doc, block) = block();
    let struts = fixture::prism_edges(&doc, block, 4);
    let (near, far) = (struts[2].clone(), struts[8].clone());
    let read = |node| Operand::output(node, 0);
    let (doc, first) = fixture::insert(doc, Node::chamfer(read(block), len(0.5), vec![near]));
    let (doc, copy) = fixture::insert(doc, fixture::stood(read(first)));
    // The block's own four walls, and not the one the chamfer made.
    let walls = sides(&doc, block);
    let carried = far;
    let base = caps(block)[0].clone();
    let at = |name| Operand::select(read(copy), vec![name]);
    let node = Node::draft(
        read(copy),
        walls,
        fixture::plane(at(base)),
        fixture::axis(at(carried.clone())),
        ang(TWO),
    );
    let (doc, draft) = fixture::insert(doc, node);
    let (doc, last) = fixture::insert(doc, Node::chamfer(read(draft), len(0.25), vec![carried]));
    assert_eq!(body(&eval::<f64>(&doc), last).faces().count(), 8);

    let splice = editor_core::continuation::splice(&doc, first)
        .expect("the delete splices")
        .expect("the chamfer is live");
    let mut run = editor_core::Recording::start(&doc, Tol::witness());
    splice.apply(&mut run).expect("the splice applies");
    let doc = run.finish().expect("the action finishes").doc;
    assert_eq!(body(&eval::<f64>(&doc), last).faces().count(), 7);
}

/// **The draft computes in its part's frame**: a copy of the block placed
/// turned and moved, drafted along its own axis read off it, is the same
/// frustum.
#[test]
fn a_placed_copy_drafts_as_its_source_does() {
    let (doc, block) = block();
    let walls = sides(&doc, block);
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(block, 0)));
    let at = editor_core::Frame {
        translation: [7.0, -2.0, 5.0],
        ..editor_core::Frame::IDENTITY
    };
    let doc = fixture::pin(doc, copy, &at, &EvalOptions::default());
    // The base and the axis are read off the copy's own faces.
    let read = Operand::output(copy, 0);
    let base = Operand::select(
        read.clone(),
        vec![fname(block, RoleSeg::Cap(CapEnd::Start))],
    );
    let plane = fixture::plane(base);
    let (doc, draft) = fixture::insert(
        doc,
        Node::draft(
            read,
            walls,
            plane.clone(),
            RoleRead::through(fixture::flip(plane), PoseRole::Normal),
            ang(TWO),
        ),
    );
    volume_is(body(&eval::<f64>(&doc), draft), block_volume(0.0, TWO));
}

// ---- What its slots admit. ----

/// The neutral plane admits a plane alone, the pull a direction or an
/// axis, or a role that is one, and the walls faces alone.
#[test]
fn each_seat_admits_its_kinds() {
    let (doc, block) = block();
    let read = || Operand::output(block, 0);
    let plane = || fixture::plane_on(&doc, read(), [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let axis = || fixture::axis_on(&doc, read(), [0.0; 3], [0.0, 0.0, 1.0]);
    let refused = |neutral, pull| {
        let node = Node::draft(read(), sides(&doc, block), neutral, pull, ang(TWO));
        match fixture::insert_refused(&doc, node) {
            EditError::SlotVarKind {
                expected, found, ..
            } => (expected, found),
            other => panic!("a kind the seat does not admit refuses at the door, got {other:?}"),
        }
    };
    assert_eq!(
        refused(axis(), axis()),
        (SlotKind::Is(VarKind::Plane), VarKind::Axis)
    );
    assert_eq!(
        refused(plane(), plane()),
        (
            SlotKind::Pose(editor_core::pose::PoseAdmits::Heading),
            VarKind::Plane
        )
    );
    let strut = fixture::prism_edges(&doc, block, 4)[2].clone();
    assert!(matches!(
        fixture::insert_refused(
            &doc,
            Node::draft(read(), vec![strut], plane(), axis(), ang(TWO))
        ),
        EditError::SelectionNameKind {
            found: EntityKind::Edge,
            expected: EntityKind::Face,
            ..
        }
    ));
}

/// The construction door keeps each wall's first occurrence, and the
/// node's slots and labels read as a person reads them.
#[test]
fn the_draft_door_drops_repeats_and_says_its_slots() {
    let (doc, block) = block();
    let walls = sides(&doc, block);
    let (a, b) = (walls[0].clone(), walls[1].clone());
    let node = from_level(&doc, block, vec![b.clone(), a.clone(), b.clone()], 1.0, TWO);
    let names: Vec<_> = node
        .selected_names()
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(names, vec![&b, &a]);
    assert_eq!(node.own_slots(), vec![SlotId::DraftAngle]);
    assert_eq!(
        SlotId::DraftAngle.label(profile::ReadAs::Loops),
        "draft angle"
    );
    assert_eq!(
        SlotId::DraftAngle.dimension(),
        Some(editor_core::Dimension::Angle)
    );
    let (doc, draft) = fixture::insert(doc.clone(), node);
    let stored = doc.node(draft).unwrap();
    let seats: Vec<_> = stored.operand_rows().into_iter().map(|(s, _)| s).collect();
    assert_eq!(
        seats,
        [OperandSlot::Walls, OperandSlot::Neutral, OperandSlot::Pull]
    );
}

/// A plane read off another construction is in another space, and the
/// insert refuses it.
#[test]
fn a_neutral_plane_off_another_part_refuses_at_the_door() {
    let (doc, block) = block();
    let (doc, other) = slab(doc, vec![rect((0.0, 1.0), (0.0, 1.0))], 1.0);
    let read = Operand::output(block, 0);
    let foreign = fixture::plane_on(
        &doc,
        Operand::output(other, 0),
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    );
    let node = Node::draft(
        read.clone(),
        sides(&doc, block),
        foreign,
        fixture::axis_on(&doc, read, [0.0; 3], [0.0, 0.0, 1.0]),
        ang(TWO),
    );
    assert!(matches!(
        fixture::insert_refused(&doc, node),
        EditError::SpaceMismatch { .. }
    ));
}

// ---- What it refuses. ----

/// No wall is the kernel's own refusal, and a wall the part does not hold
/// stops at the selection, as it does for every verb.
#[test]
fn an_empty_and_a_stale_selection_refuse() {
    let (doc, block) = block();
    let (none, draft) = fixture::insert(doc.clone(), from_level(&doc, block, Vec::new(), 1.0, TWO));
    let (error, cited) = draft_refusal(&none, draft);
    assert!(matches!(error, DraftError::NoWalls), "{error:?}");
    assert!(cited.is_empty());
    assert_eq!(
        refusal(&none, draft).to_string(),
        "the draft op refused: no wall was selected to draft. Recourse: select at least one wall"
    );

    let ghost = fname(block, RoleSeg::Lateral(fixture::no_piece_of(&doc).into()));
    let (stale, draft) =
        fixture::insert(doc.clone(), from_level(&doc, block, vec![ghost], 1.0, TWO));
    assert!(matches!(
        refusal(&stale, draft),
        NodeErrorKind::SelectResolve { .. }
    ));
}

/// **A slot whose name is a plural takes a plural verb**: a draft and a
/// shell whose body was deleted say what their walls and their open faces
/// read.
#[test]
fn a_deleted_body_leaves_its_walls_and_open_faces_reading_nothing() {
    let (doc, block) = block();
    let [_, top] = caps(block);
    let (doc, draft) = fixture::insert(
        doc.clone(),
        from_level(&doc, block, sides(&doc, block), 1.0, TWO),
    );
    let (doc, shell) = fixture::insert(
        doc,
        Node::shell(Operand::output(block, 0), len(0.2), vec![top]),
    );
    let gone = apply(&doc, &DocEdit::DeleteNode { id: block }, Tol::witness());
    let doc = gone.expect("the kernel's delete strands").doc;
    for (node, slot) in [(draft, "its walls read "), (shell, "its open faces read ")] {
        let text = refusal(&doc, node).to_string();
        assert!(text.starts_with(slot), "{text}");
    }
}

/// **A refusal says its walls by their document names**: the pocket's
/// wall that carries its side into the block's names all three, as the
/// document does, and no kernel key. The angle that fits builds.
#[test]
fn a_refusal_names_its_walls_as_the_document_does() {
    // A pocket 0.1 inside the block's x = 4 wall.
    let (doc, part) = pocketed_by(block(), rect((1.0, 3.9), (1.0, 2.0)), (0.5, 3.0));
    let outside = facing(&doc, part, [1.0, 0.0, 0.0], [4.0, 1.5, 1.0]);
    let inside = facing(&doc, part, [-1.0, 0.0, 0.0], [3.9, 1.5, 1.0]);
    let side = facing(&doc, part, [0.0, -1.0, 0.0], [2.0, 2.0, 1.0]);
    // From the floor, 1.5 below the top, it reaches the block's wall
    // where 1.5·tan α = 0.1.
    let meets = (0.1_f64 / 1.5).atan();
    let node = from_level(&doc, part, vec![inside.clone()], 0.5, meets + 1e-3);
    let (doc, draft) = fixture::insert(doc, node);
    let (error, cited) = draft_refusal(&doc, draft);
    assert!(matches!(error, DraftError::Interfere { .. }), "{error:?}");
    assert_eq!(cited, [inside.clone(), side.clone(), outside.clone()]);
    let text = refusal(&doc, draft).to_string();
    assert_eq!(
        text,
        format!(
            "the draft op refused: at the draft angle {inside} carries {side} into {outside}. Recourse: \
             use an angle nearer to zero, or move the neutral plane closer to where the walls \
             come together"
        )
    );
    body(&eval::<f64>(&at_angle(&doc, draft, meets - 1e-3)), draft);
}

/// **A feature passed by several walls at once is refused of the draft,
/// not of one wall**: an open box with walls 0.2 thick, drafted inside
/// and out from half its height. By the rim each side has moved
/// `tan 8° = 0.14` into the wall between them, so the mouth has outgrown
/// the outline, and which wall did it is not known.
#[test]
fn a_box_too_thin_for_the_angle_refuses_of_no_one_wall() {
    let (doc, block) = block();
    let open = caps(block)[1].clone();
    let (doc, part) = fixture::insert(
        doc,
        Node::shell(Operand::output(block, 0), len(0.2), vec![open]),
    );
    let walls = upright(&eval::<f64>(&doc), part);
    assert_eq!(walls.len(), 8);
    let node = from_level(&doc, part, walls, 1.0, 8.0 * DEG);
    let (doc, draft) = fixture::insert(doc, node);
    let (error, cited) = draft_refusal(&doc, draft);
    assert!(
        matches!(error, DraftError::Passes { wall: None, .. }),
        "{error:?}"
    );
    // What was passed is said by its name, and no wall is.
    let [feature] = cited.as_slice() else {
        panic!("the feature alone is cited, got {cited:?}")
    };
    let said = format!(
        "the draft op refused: at the draft angle some of the selected walls have moved past the \
         whole feature bounded by {feature}. Recourse: use an angle nearer to zero, or "
    );
    let text = refusal(&doc, draft).to_string();
    assert!(text.starts_with(&said), "{text}");
    // 5° leaves 0.025 between them.
    body(&eval::<f64>(&at_angle(&doc, draft, 5.0 * DEG)), draft);
}

/// The refusals of one wall: the plane that misses it, a cap parallel to
/// it, and an angle past a right angle, which is about none.
#[test]
fn a_wall_the_plane_misses_a_cap_and_a_right_angle_refuse() {
    let (doc, block) = block();
    let wall = sides(&doc, block).remove(1);
    let one = |walls: &[&StableName], z0, angle| {
        let walls = walls.iter().map(|&w| w.clone()).collect();
        let node = from_level(&doc, block, walls, z0, angle);
        let (doc, draft) = fixture::insert(doc.clone(), node);
        draft_refusal(&doc, draft)
    };
    let (error, cited) = one(&[&wall], 2.5, TWO);
    assert!(
        matches!(error, DraftError::PivotMissesWall { gap, .. } if (gap - 0.5).abs() < 1e-12),
        "{error:?}"
    );
    assert_eq!(cited, std::slice::from_ref(&wall));
    let cap = fname(block, RoleSeg::Cap(CapEnd::End));
    let (error, cited) = one(&[&cap], 1.0, TWO);
    assert!(
        matches!(error, DraftError::ParallelToNeutral { .. }),
        "{error:?}"
    );
    assert_eq!(cited, [cap]);
    let (error, cited) = one(&[&wall], 1.0, 100.0 * DEG);
    assert!(matches!(error, DraftError::Angle { .. }), "{error:?}");
    assert!(cited.is_empty());
}

// ---- What reads it. ----

/// **A drafted part is one a mate can place**: a copy of it rests by its
/// base on the floor, the base read by the box's name for it.
#[test]
fn a_drafted_part_rests_by_a_face_the_box_named() {
    let (doc, draft) = drafted_block();
    let block = doc.selected_names_body(draft);
    let (doc, floor, _) = fixture::floor(doc, Vec::new());
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(draft, 0)));
    let base = fixture::head_at(draft, fname(block, RoleSeg::Cap(CapEnd::Start)));
    let (doc, _) = fixture::constrain_at(doc, copy, fixture::opposed(fixture::plane(base), floor));
    let poses = fixture::solve(&doc, &EvalOptions::default(), Tol::witness());
    let placed = poses.placement(&doc, copy);
    assert!(placed.is_ok(), "{placed:?}");
}

/// **What the draft leaves alone is the box's own**: its caps are read
/// through it as the box's faces, while a wall it turned, and an edge
/// that wall may have moved, are the draft's.
#[test]
fn a_face_the_draft_left_alone_is_the_boxs_own() {
    use editor_core::coincide::{Map, construction};
    let (doc, draft) = drafted_block();
    let block = doc.selected_names_body(draft);
    let maps = |node, name: &StableName| {
        let read = doc.output(node, 0).expect("a body");
        construction(&doc, read, name, Tol::witness()).expect("the cell walks")
    };
    let cap = fname(block, RoleSeg::Cap(CapEnd::Start));
    assert_eq!(maps(draft, &cap), maps(block, &cap));
    let edge = fixture::prism_edges(&doc, block, 4)[0].clone();
    for name in [&sides(&doc, block)[0], &edge] {
        let (was, is) = (maps(block, name), maps(draft, name));
        assert_eq!(is.origin, was.origin);
        assert_eq!((was.maps, is.maps), (vec![], vec![Map::Drafted(draft)]));
    }
}

/// A body a draft reads, and what the draft is of: the walls it selects,
/// a neutral plane and a pull read in that body.
struct Scene {
    what: &'static str,
    doc: ProfileDoc,
    read: BodyRead<editor_core::Formula>,
    walls: Vec<StableName>,
    neutral: RoleRead<Operand>,
    pull: RoleRead<Operand>,
}

impl Scene {
    /// The walls `walls` of `read`, drafted along the outward normal of
    /// its face `top` from the plane of its face `level`.
    fn new(
        what: &'static str,
        doc: ProfileDoc,
        read: BodyRead<editor_core::Formula>,
        walls: Vec<StableName>,
        [level, top]: [StableName; 2],
    ) -> Self {
        let plane = |name| fixture::plane(Operand::select(read.clone(), vec![name]));
        Self {
            what,
            neutral: plane(level).into(),
            pull: RoleRead::through(plane(top), PoseRole::Normal),
            doc,
            read,
            walls,
        }
    }

    /// The draft at `angle`, in `doc`.
    fn drafted(&self, doc: ProfileDoc, angle: f64) -> (ProfileDoc, RecipeNodeId) {
        fixture::insert(
            doc,
            Node::draft(
                self.read.clone(),
                self.walls.clone(),
                self.neutral.clone(),
                self.pull.clone(),
                ang(angle),
            ),
        )
    }
}

/// The two caps of the extrude `solid`, start first.
fn caps(solid: RecipeNodeId) -> [StableName; 2] {
    [CapEnd::Start, CapEnd::End].map(|end| fname(solid, RoleSeg::Cap(end)))
}

/// Two blocks of the outline `[0,4] × [0,3]`, 2 and 2.5 tall, one per
/// member of an index, yielded.
fn blocks() -> (ProfileDoc, RecipeNodeId) {
    let (doc, k) = fixture::index(empty("drafted_members"), "k", 2);
    let (doc, family) = blocks_over(doc, k);
    (fixture::yielded(doc, family), family)
}

/// The blocks of [`blocks`] over the index `k`, in its binder alone.
fn blocks_over(doc: ProfileDoc, k: editor_core::VarId) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let taller = editor_core::Formula::mul(fixture::scalar_of(k), len(0.5)).expect("a length");
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: editor_core::Formula::add(len(2.0), taller).expect("a length"),
            slide: editor_core::straight(),
        },
    )
}

/// The block, copied and turned a quarter about `x`.
fn turned_copy() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, block) = block();
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(block, 0)));
    let at = editor_core::Frame {
        columns: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        translation: [7.0, -2.0, 5.0],
    };
    let doc = fixture::pin(doc, copy, &at, &EvalOptions::default());
    (doc, block, copy)
}

/// A draft of each kind of body a draft can read, two walls of it turned
/// and two left.
fn scenes() -> Vec<Scene> {
    let two = |doc: &ProfileDoc, solid| {
        let walls = sides(doc, solid);
        vec![walls[1].clone(), walls[2].clone()]
    };
    let mut out = Vec::new();

    let (doc, solid) = block();
    let walls = two(&doc, solid);
    let read = BodyRead::plain(Operand::output(solid, 0));
    out.push(Scene::new("a plain box", doc, read, walls, caps(solid)));

    let (doc, family) = blocks();
    let walls = two(&doc, family);
    let read = BodyRead::member(family, &[1]);
    out.push(Scene::new(
        "a family's member",
        doc,
        read,
        walls,
        caps(family),
    ));

    let (doc, solid) = block();
    let (doc, other) = slab(doc, vec![rect((10.0, 12.0), (0.0, 1.0))], 1.0);
    let (doc, here) = fixture::insert(doc, fixture::stood(Operand::output(solid, 0)));
    let (doc, there) = fixture::insert(doc, fixture::stood(Operand::output(other, 0)));
    let one = |id| editor_core::Spell::One(BodyRead::plain(Operand::output(id, 0)));
    let (doc, pair) = fixture::insert(
        doc,
        Node::Assemble {
            members: editor_core::Bodies::Spelled(vec![one(here), one(there)]),
        },
    );
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(pair, 0)));
    let piece = doc.output(here, 0).expect("a copy's body");
    // The walls are named as the piece names them, and the plane's face
    // as the whole copy does.
    let walls = two(&doc, solid);
    let of_pair = |name| fixture::member_name(&doc, pair, here, name);
    let caps_of = caps(solid).map(of_pair);
    let read = BodyRead::plain(Operand::pick(Operand::Node(copy), vec![piece]));
    out.push(Scene::new("a pick", doc.clone(), read, walls, caps_of));

    let (doc, solid, copy) = turned_copy();
    let walls = two(&doc, solid);
    let read = BodyRead::plain(Operand::output(copy, 0));
    out.push(Scene::new("a turned copy", doc, read, walls, caps(solid)));

    let (doc, part) = pocketed();
    let level = facing(&doc, part, [0.0, 0.0, -1.0], [0.0, 0.0, 0.0]);
    let top = facing(&doc, part, [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]);
    let walls = vec![
        facing(&doc, part, [1.0, 0.0, 0.0], [4.0, 1.5, 1.0]),
        facing(&doc, part, [0.0, -1.0, 0.0], [2.0, 0.0, 1.0]),
    ];
    let read = BodyRead::plain(Operand::output(part, 0));
    out.push(Scene::new(
        "a boolean's result",
        doc,
        read,
        walls,
        [level, top],
    ));
    out
}

/// `node`'s faces by name, each with its plane.
fn planes(doc: &ProfileDoc, node: RecipeNodeId) -> Vec<(StableName, [f64; 4])> {
    let ev = eval::<f64>(doc);
    let solid = body(&ev, node);
    let table = ev.table_at(node).expect("a table");
    let named = solid.faces().map(|(face, _)| {
        let p = topo::face_normal::face_plane(solid, face).expect("a plane face");
        let [x, y, z] = p.normal.to_array();
        let off = (p.origin - geom_core::Point3::origin()).dot(p.normal);
        let key = EntityKey::Face(face);
        let name = table.name_of(&EntityRef { body: 0, key });
        (name.expect("every face is named").clone(), [x, y, z, off])
    });
    named.collect()
}

/// **The faces the coincidence walk says are the source's own are exactly
/// those whose surface the draft left as it was**, whatever the draft
/// reads: a plain box, a family's member, a pick, a turned copy, and a
/// boolean's result. What the draft left is read off the body, against a
/// copy of what it read, and not off the selection.
#[test]
fn the_faces_the_walk_calls_the_sources_are_those_the_draft_left() {
    use editor_core::coincide::{Map, construction};
    for scene in scenes() {
        let what = scene.what;
        let (doc, source) = fixture::insert(scene.doc.clone(), fixture::stood(scene.read.clone()));
        let (doc, draft) = scene.drafted(doc, TWO);
        let was = planes(&doc, source);
        let read = doc.output(draft, 0).expect("a body");
        let mut turned = 0;
        for (name, is) in planes(&doc, draft) {
            let (_, before) = was
                .iter()
                .find(|(held, _)| *held == name)
                .unwrap_or_else(|| panic!("{what}: {name} is no face of what the draft read"));
            let left = before.iter().zip(is).all(|(a, b)| (a - b).abs() < 1e-9);
            let walk = |read| {
                construction(&doc, read, &name, Tol::witness())
                    .unwrap_or_else(|e| panic!("{what}: {name} walks: {e}"))
            };
            let walked = walk(read);
            let copied = walk(doc.output(source, 0).expect("a body"));
            assert_eq!(walked.origin, copied.origin, "{what}: {name}");
            assert_eq!(
                walked.maps.contains(&Map::Drafted(draft)),
                !left,
                "{what}: {name}: {walked:?}"
            );
            turned += usize::from(!left);
        }
        assert_eq!(turned, 2, "{what}: the two walls turned, and nothing else");
    }
}

/// **A family of drafts turns each member's own walls**: one draft per
/// member of an index, of the block of that member, read as the member's
/// own body or as `blocks[j]` of another family. The walls it selects are
/// named in one spelling and each member's faces in another, and what
/// each member's draft left is still told from what it turned.
#[test]
fn a_family_of_drafts_turns_each_members_own_walls() {
    use editor_core::coincide::{Map, construction};
    let count = |k| editor_core::Formula::var(k, editor_core::Dimension::Count);
    for own in [true, false] {
        let (doc, k) = fixture::index(empty("a_family_of_drafts"), "k", 2);
        let (doc, blocks) = blocks_over(doc, k);
        let (doc, read) = if own {
            (doc, BodyRead::plain(Operand::output(blocks, 0)))
        } else {
            let doc = fixture::yielded(doc, blocks);
            let (doc, j) = fixture::index(doc, "j", 2);
            (
                doc,
                BodyRead::indexed(Operand::output(blocks, 0), vec![count(j)]),
            )
        };
        let walls = sides(&doc, blocks)[1..3].to_vec();
        let scene = Scene::new("a family", doc, read, walls.clone(), caps(blocks));
        let (doc, drafts) = scene.drafted(scene.doc.clone(), TWO);
        let doc = fixture::yielded(doc, drafts);
        for i in 0..2 {
            let (doc, one) =
                fixture::insert(doc.clone(), fixture::stood(BodyRead::member(drafts, &[i])));
            let read = doc.output(one, 0).expect("a body");
            let faces = planes(&doc, one);
            let turned = |name: &StableName| {
                let walked = construction(&doc, read, name, Tol::witness())
                    .unwrap_or_else(|e| panic!("own {own}, {name} walks: {e}"));
                walked.maps.contains(&Map::Drafted(drafts))
            };
            // A cap is level, a wall that was left is square to an axis.
            let leans = |n: &[f64; 4]| n[..3].iter().all(|c| c.abs() < 1.0 - 1e-6);
            assert_eq!(faces.iter().filter(|(_, n)| leans(n)).count(), 2);
            for (name, plane) in &faces {
                assert_eq!(
                    turned(name),
                    leans(plane),
                    "own {own}, member {i}: {name:?}"
                );
            }
        }
    }
}

/// **Two drafts of one member are two walls and one cap**: at different
/// angles, a wall both turned is no one construction with the other's,
/// and a cap both left is one.
#[test]
fn two_drafts_of_one_member_share_what_both_left_alone() {
    use editor_core::coincide::{Map, construction};
    let (doc, family) = blocks();
    let walls = sides(&doc, family);
    let read = BodyRead::member(family, &[0]);
    let scene = Scene::new("a member", doc, read, walls.clone(), caps(family));
    let (doc, a) = scene.drafted(scene.doc.clone(), TWO);
    let (doc, b) = scene.drafted(doc, 5.0 * DEG);
    let names: Vec<_> = planes(&doc, a).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names.len(), 6);
    let of = |node, name: &StableName| {
        let read = doc.output(node, 0).expect("a body");
        construction(&doc, read, name, Tol::witness()).expect("the cell walks")
    };
    for name in &names {
        let RoleSeg::Member { of: bare, .. } = &name.path[0] else {
            panic!("a member's face is named in its family, got {name}")
        };
        let turned = walls.contains(bare);
        assert_eq!(of(a, name) == of(b, name), !turned, "{name}");
        assert_eq!(
            of(a, name).maps.contains(&Map::Drafted(a)),
            turned,
            "{name}"
        );
    }
}

// ---- What the evaluation hands the kernel. ----

/// **A turned copy drafts as its source does**: its base's plane and its
/// axis are read where the copy stands, a quarter turn from where the
/// block's own are, and the draft reads both into the frame it computes
/// in.
#[test]
fn a_turned_copy_drafts_as_its_source_does() {
    let (doc, block, copy) = turned_copy();
    let read = BodyRead::plain(Operand::output(copy, 0));
    let walls = sides(&doc, block);
    let scene = Scene::new("a turned copy", doc, read, walls, caps(block));
    let (doc, draft) = scene.drafted(scene.doc.clone(), TWO);
    volume_is(body(&eval::<f64>(&doc), draft), block_volume(0.0, TWO));
}

/// **A neutral plane that is not square to the pull turns a wall about a
/// line that climbs**: the wall `x = 4` drafted by `α` up `z` from
/// `z = 1.5 + s·(y − 1.5)` stands at `x = 4 − a·(z − 1.5 − s·(y − 1.5))`,
/// where its normal `(1, −a·s, a)` makes `sin α` with the pull, so
/// `a = sin α / √(cos² α − s²·sin² α)`. Over the wall's `3 × 2` the block
/// gains `a · 6 · 0.5`.
#[test]
fn a_sloping_neutral_plane_turns_the_wall_about_its_own_line() {
    let (doc, block) = block();
    let wall = facing(&doc, block, [1.0, 0.0, 0.0], [4.0, 1.5, 1.0]);
    let read = Operand::output(block, 0);
    let (slope, angle) = (0.5, 20.0 * DEG);
    let neutral = fixture::plane_on_frame(&doc, read.clone(), [4.0, 1.5, 1.5], [0.0, -slope, 1.0]);
    let up = fixture::axis_on(&doc, read.clone(), [0.0; 3], [0.0, 0.0, 1.0]);
    let (doc, draft) = fixture::insert(doc, Node::draft(read, vec![wall], neutral, up, ang(angle)));
    let (sin, cos) = angle.sin_cos();
    let a = sin / (cos * cos - slope * slope * sin * sin).sqrt();
    volume_is(body(&eval::<f64>(&doc), draft), 24.0 + 3.0 * a);
}

/// **An edit of the walls replays as a fresh build**: which walls are
/// drafted is part of what the node's stored result is keyed by.
#[test]
fn an_edit_of_the_walls_replays_as_a_fresh_build() {
    let (doc, draft) = drafted_block();
    let block = doc.selected_names_body(draft);
    let walls = sides(&doc, block);
    let fewer = apply(
        &doc,
        &DocEdit::SetParam {
            node: draft,
            slot: SlotId::Operand(OperandSlot::Walls),
            value: Operand::select(Operand::output(block, 0), vec![walls[1].clone()]).into(),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the walls are written over")
    .doc;
    let (before, fresh) = (eval::<f64>(&doc), eval::<f64>(&fewer));
    let over = fixture::run_with_prior(&fewer, &before);
    let key = |ev: &Evaluation<f64>| ev.value(draft).expect("a value").content_key;
    assert_ne!(key(&before), key(&fresh), "one key is one body");
    let bits = |ev| fixture::built_bits(ev, draft);
    assert_ne!(bits(&before), bits(&fresh));
    assert_eq!(bits(&over), bits(&fresh));
}

/// The body a draft's walls are selected in, by its operation.
trait WallsOf {
    fn selected_names_body(&self, draft: RecipeNodeId) -> RecipeNodeId;
}

impl WallsOf for ProfileDoc {
    fn selected_names_body(&self, draft: RecipeNodeId) -> RecipeNodeId {
        match self.node(draft) {
            Some(Node::Draft { walls, .. }) => self.read_operation(*walls).expect("a body"),
            other => panic!("a draft, got {other:?}"),
        }
    }
}
