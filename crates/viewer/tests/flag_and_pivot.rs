//! **The flag and the pivot, picked, mated and loaded again** (DESIGN
//! `[variables.poses]`): a face and then its edge or a second face, and a
//! rim, or a face and then its corner, each landed through the session's
//! door as the panel lands it, and read back off where the copy stands.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
// The door's refusal is the session's, as the panel hands it on.
#![allow(clippy::result_large_err)]

use pncad::document::pose::{PoseDef, PoseRole, PoseValue, RoleRead};
use pncad::document::{
    AuthoredNode, Constraint, ConstraintKind, Coord, Dimension, DocEdit, Formula, Mate, MateSense,
    Node, Operand, Placed, RecipeNodeId, Sensed, VarKind, VarName,
};
use pncad::geom_core::Tol;
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use pncad::prelude::StableName;
use viewer::placement::{MatePick, PlacementEditor};
use viewer::session::{DocSession, EdgeSelection, FaceSelection, SessionOp, VertexSelection};
use viewer::test_support::{
    MATING_AT, MATING_HEIGHT, TUBE_RADII, block_section, len, tube_section, two_mating_bodies,
};

/// Which body: the left is the target, the right's copy is mated.
const LEFT: usize = 0;
const RIGHT: usize = 1;

/// The plate's side and the block's.
const SIDE: [f64; 2] = [0.05, 0.04];

const X: [f64; 3] = [1.0, 0.0, 0.0];
const FRONT: [f64; 3] = [0.0, -1.0, 0.0];
const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

struct Scene {
    session: DocSession,
    bodies: [RecipeNodeId; 2],
    copies: [RecipeNodeId; 2],
}

impl Scene {
    fn of(section: [&dyn Fn([f64; 2]) -> AuthoredNode; 2]) -> Self {
        let tol = Tol::witness();
        let (doc, bodies, copies) = two_mating_bodies(section, tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        Self {
            session,
            bodies,
            copies,
        }
    }

    /// A square plate and a smaller block beside it.
    fn blocks() -> Self {
        Self::of([&|at| block_section(at, SIDE[LEFT]), &|at| {
            block_section(at, SIDE[RIGHT])
        }])
    }

    fn tubes() -> Self {
        Self::of([&tube_section, &tube_section])
    }

    /// The name of `body`'s flat face whose outward normal is `dir`.
    fn face_named(&self, body: usize, dir: [f64; 3]) -> StableName {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        pncad::select::all_faces(ev, node)
            .into_iter()
            .find(|name| {
                let read =
                    pncad::select::entity_pose(ev, node, name, VarKind::Plane, self.session.tol());
                matches!(read, Ok(Ok(Some(PoseValue::Plane { normal, .. })))
                    if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9)
            })
            .expect("a face that way")
    }

    fn face(&self, body: usize, dir: [f64; 3]) -> MatePick {
        FaceSelection {
            name: self.face_named(body, dir),
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The name of `body`'s straight edge through `at`, off the body's axis
    /// at its foot, running along `dir`.
    fn edge_named(&self, body: usize, at: [f64; 3], dir: [f64; 3]) -> StableName {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        let at = Point3::new(MATING_AT[body] + at[0], at[1], at[2]);
        pncad::select::all_edges(ev, node)
            .into_iter()
            .find(|name| {
                pncad::select::edge_frame(ev, node, name).is_ok_and(|pose| {
                    let off = at - pose.origin;
                    pose.axis.cross(Vec3::from_array(dir)).norm() < 1e-9
                        && off.cross(pose.axis).norm() < 1e-9
                })
            })
            .expect("an edge there")
    }

    fn edge(&self, body: usize, name: StableName) -> MatePick {
        EdgeSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The front edge of `body`'s face at the height `z`.
    fn front_edge(&self, body: usize, z: f64) -> MatePick {
        self.edge(body, self.edge_named(body, [0.0, -SIDE[body] / 2.0, z], X))
    }

    /// The outer rim of the tube `body` at the height `z`.
    fn rim_named(&self, body: usize, z: f64) -> StableName {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        pncad::select::all_edges(ev, node)
            .into_iter()
            .find(|name| {
                let read =
                    pncad::select::entity_pose(ev, node, name, VarKind::Pivot, self.session.tol());
                let centred = matches!(read, Ok(Ok(Some(PoseValue::Pivot { point, .. })))
                    if (point.z - z).abs() < 1e-9);
                let ends = pncad::select::boundary_corners(ev, node, &[], name);
                centred
                    && ends.is_ok_and(|ends| {
                        ends.iter().flat_map(|edge| &edge.ends).all(|(_, at)| {
                            ((at.x - MATING_AT[body]).hypot(at.y) - TUBE_RADII[1]).abs() < 1e-9
                        })
                    })
            })
            .expect("a rim there")
    }

    fn rim(&self, body: usize, z: f64) -> MatePick {
        self.edge(body, self.rim_named(body, z))
    }

    /// The name of `body`'s corner at `at`, off its axis at its foot.
    fn corner_named(&self, body: usize, at: [f64; 3]) -> StableName {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let want = Point3::new(MATING_AT[body] + at[0], at[1], at[2]);
        pncad::select::all_vertices(ev, self.bodies[body])
            .into_iter()
            .find(|name| {
                pncad::select::vertex_position(ev, self.bodies[body], name)
                    .is_ok_and(|p| (p - want).norm() < 1e-9)
            })
            .expect("a corner there")
    }

    /// The corner at `body`'s `-x`, `-y`, at the height `z`.
    fn corner(&self, body: usize, z: f64) -> MatePick {
        let half = SIDE[body] / 2.0;
        VertexSelection {
            name: self.corner_named(body, [-half, -half, z]),
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    fn editor(&self) -> PlacementEditor {
        PlacementEditor::edit(self.session.committed_doc(), self.copies[RIGHT])
            .expect("a placement")
    }

    /// A new row of `kind` given `picks` in order, as a person clicks them:
    /// no sense is chosen.
    fn picked(&self, kind: VarKind, picks: Vec<MatePick>) -> PlacementEditor {
        let mut tool = self.editor();
        tool.add_mate(kind);
        self.give(&mut tool, picks);
        tool
    }

    fn give(&self, tool: &mut PlacementEditor, picks: Vec<MatePick>) {
        for pick in picks {
            let said = tool.pick_drawn(
                self.session.committed_doc(),
                self.session.landed_pair(),
                pick,
            );
            assert!(said.is_none(), "the pick seats: {said:?}");
        }
    }

    /// `tool`'s draft offered as the panel offers it, and landed where the
    /// door takes it.
    fn offered(&mut self, tool: &mut PlacementEditor) -> bool {
        let session = &self.session;
        let Some(op) = tool.offer_proposed(
            |tool| session.placement_proposal(tool),
            |op| session.bundle_door(op),
        ) else {
            return false;
        };
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        self.session.pump();
        let said = tool.landed(self.session.committed_doc());
        assert!(said.is_empty(), "{said:?}");
        true
    }

    fn lands(&mut self, tool: &mut PlacementEditor) {
        assert!(self.offered(tool), "it lands: {:?}", tool.pending());
    }

    /// Where the right copy stands.
    fn stands(&self) -> Affine3<f64> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        pncad::document::SolvedPoses::of(doc, ev)
            .relative_map(self.copies[RIGHT])
            .expect("the copy stands")
    }

    /// Where the copy's point `at`, off its body's axis at its foot, is.
    fn at(&self, at: [f64; 3]) -> [f64; 3] {
        let p = Point3::new(MATING_AT[RIGHT] + at[0], at[1], at[2]);
        let p = self.stands().transform_point(p);
        [p.x, p.y, p.z]
    }

    /// The right copy's bundle, as the document holds it.
    fn bundle(&self) -> Vec<Constraint<Formula>> {
        let tool = self.editor();
        tool.door().expect("open").base.constraints.clone()
    }

    /// The one mate of the bundle, its sides as written, and the freedoms
    /// beside it.
    fn one_mate(&self) -> (Mate<Formula>, Vec<Coord<Operand>>) {
        let bundle = self.bundle();
        let mates: Vec<_> = bundle.iter().filter_map(Constraint::mate).collect();
        let [mate] = mates[..] else {
            panic!("one mate: {mates:?}")
        };
        let values = bundle.iter().filter_map(Constraint::value);
        let doc = self.session.committed_doc();
        let written = |side: &RoleRead<Operand>| RoleRead {
            read: viewer::placement::written_side(doc, &side.read),
            role: side.role,
        };
        let mate = Mate {
            on: written(&mate.on),
            to: written(&mate.to),
            sensed: mate.sensed,
        };
        (mate, values.map(|v| v.coord.clone()).collect())
    }

    /// The bundle written straight to the document, with zero for each
    /// freedom `mate` leaves.
    fn write(&mut self, mate: Mate<Formula>) {
        let doc = self.session.committed_doc();
        let tool = self.editor();
        let op = SessionOp::SetBundle {
            placement: self.copies[RIGHT],
            base: tool.door().expect("open").base.clone(),
            target: tool.target().expect("open").clone(),
            constraints: Placed::of(doc, vec![mate], Vec::new()).bundle().to_vec(),
        };
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        self.session.pump();
    }
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-9)
}

/// The block's half side.
const HALF: f64 = SIDE[RIGHT] / 2.0;

/// The plate's top, and its front.
const TOP: f64 = MATING_HEIGHT[LEFT];
const PLATE_FRONT: f64 = -SIDE[LEFT] / 2.0;

/// The block stands on the plate the way up it was, its front level with the
/// plate's, moved no way along it.
fn flush_on_the_plate(scene: &Scene, said: &str) {
    let x = MATING_AT[RIGHT];
    for (on, want) in [
        ([0.0, -HALF, 0.0], [x, PLATE_FRONT, TOP]),
        (
            [0.0, -HALF, MATING_HEIGHT[RIGHT]],
            [x, PLATE_FRONT, TOP + MATING_HEIGHT[RIGHT]],
        ),
        ([HALF, -HALF, 0.0], [x + HALF, PLATE_FRONT, TOP]),
    ] {
        let at = scene.at(on);
        assert!(near(at, want), "{said}: {on:?} is at {at:?}, not {want:?}");
    }
}

/// **A face and then its edge, picked on each part, seats the block flush
/// with the plate's edge and on top of it**, in one mate that leaves one
/// slide, though nobody chose a sense: the two outward normals agree as
/// read, so a flag mated as read stands the block inside the plate and
/// nothing refuses.
///
/// *Red if* a flag opens as read, or its two seats are written the other
/// way about.
#[test]
fn a_face_and_its_edge_on_each_part_stack_them_flush() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.face(RIGHT, DOWN),
            scene.front_edge(RIGHT, 0.0),
            scene.face(LEFT, UP),
            scene.front_edge(LEFT, TOP),
        ],
    );
    assert!(tool.rows()[0].flip(), "it opens with the faces opposed");
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "face and edge");
    let (mate, values) = scene.one_mate();
    assert!(mate.sensed.is_none(), "a flag mate holds no sense");
    assert_eq!(values, [Coord::Slide(None)], "one slide is left");

    // The other sense is the person's to ask for: the same faces level.
    let mut tool = scene.editor();
    tool.set_sense(0, false);
    scene.lands(&mut tool);
    let (foot, head) = (
        scene.at([0.0, 0.0, 0.0]),
        scene.at([0.0, 0.0, MATING_HEIGHT[RIGHT]]),
    );
    assert!(
        (foot[2] - TOP).abs() < 1e-9 && head[2] < TOP,
        "flush, the block hangs below the plate's top: {foot:?} to {head:?}"
    );
    // And back: the flip is taken off, never doubled.
    let mut tool = scene.editor();
    tool.set_sense(0, true);
    scene.lands(&mut tool);
    assert_eq!(
        scene.one_mate().0,
        mate,
        "and back again it is the mate it was"
    );

    // One seat of the landed side picked again keeps the other: along the
    // plate's `-x` edge, and back.
    let side = scene.edge_named(LEFT, [PLATE_FRONT, 0.0, TOP], [0.0, 1.0, 0.0]);
    for (edge, back) in [
        (scene.edge(LEFT, side), false),
        (scene.front_edge(LEFT, TOP), true),
    ] {
        let mut tool = scene.editor();
        tool.focus(0);
        scene.give(&mut tool, vec![edge]);
        scene.lands(&mut tool);
        assert_eq!(scene.one_mate().0 == mate, back, "along each edge in turn");
    }
}

/// **The seats take their picks in any order**: the edge first, and the
/// target's side before the copy's.
#[test]
fn a_flags_picks_come_in_any_order() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.front_edge(LEFT, TOP),
            scene.front_edge(RIGHT, 0.0),
            scene.face(RIGHT, DOWN),
            scene.face(LEFT, UP),
        ],
    );
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "edges first");
}

/// **"This side level with that side"**: two faces picked on each part are
/// a flag cut from two planes, the first face the plane, and seat the block
/// as its edges do. A third face on a side that has both starts the side
/// again.
///
/// *Red if* a second face replaces the first, or the two are cut the other
/// way about (the block then stands on its front).
#[test]
fn two_faces_on_each_part_are_a_flag_cut_from_two_planes() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            // Both, and then again from the start.
            scene.face(RIGHT, FRONT),
            scene.face(RIGHT, UP),
            scene.face(RIGHT, DOWN),
            scene.face(RIGHT, FRONT),
            scene.face(LEFT, UP),
            scene.face(LEFT, FRONT),
        ],
    );
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "two faces");
    let (mate, values) = scene.one_mate();
    assert_eq!(values, [Coord::Slide(None)]);
    let on = &mate.on.read;
    assert!(
        matches!(on, Operand::Pose(def) if matches!(**def, PoseDef::Cut { .. })),
        "{on:?}"
    );

    // One seat of a landed side picked again, by an edge: the face it was
    // written beside stays.
    let mut tool = scene.editor();
    tool.focus(0);
    scene.give(&mut tool, vec![scene.front_edge(LEFT, TOP)]);
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "its line picked again");
    let (again, _) = scene.one_mate();
    assert_eq!(again.on, mate.on, "the copy's side is as it was");
    assert_ne!(again.to, mate.to, "and the target's reads the edge");
}

/// **The one slide a flag leaves is typed as any value is**, along the
/// plate's edge, and its offset stands the block off the plate's face.
#[test]
fn a_flags_slide_and_offset_move_the_copy() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.face(RIGHT, DOWN),
            scene.front_edge(RIGHT, 0.0),
            scene.face(LEFT, UP),
            scene.front_edge(LEFT, TOP),
        ],
    );
    scene.lands(&mut tool);
    let mate = scene.one_mate().0;
    tool.type_value(Coord::Slide(None), len(0.004));
    tool.set_offset(0, Some(len(0.003)));
    scene.lands(&mut tool);
    let at = scene.at([0.0, -HALF, 0.0]);
    // The value is measured from the space's origin along the edge, which
    // runs with the plate's top on its left: towards +x along its front.
    // The block's own coordinates start `MATING_AT` before it.
    let want = [MATING_AT[RIGHT] + 0.004, PLATE_FRONT, TOP + 0.003];
    assert!(near(at, want), "{at:?}, not {want:?}");
    let mut tool = scene.editor();
    assert_eq!(tool.rows()[0].offset(), Some(&len(0.003)), "read back");
    tool.set_offset(0, None);
    scene.lands(&mut tool);
    assert_eq!(scene.one_mate().0, mate, "with the offset off, as it was");
}

/// **A rim on a rim seats a tube on a tube**: coaxial, and centre on centre,
/// one mate that leaves the spin.
///
/// *Red if* a rim fills the axis alone and the row waits for a corner.
#[test]
fn a_rim_on_a_rim_is_one_pivot_mate() {
    let mut scene = Scene::tubes();
    let picks = vec![scene.rim(RIGHT, 0.0), scene.rim(LEFT, TOP)];
    let mut tool = scene.picked(VarKind::Pivot, picks);
    scene.lands(&mut tool);
    for z in [0.0, MATING_HEIGHT[RIGHT]] {
        let at = scene.at([0.0, 0.0, z]);
        assert!(near(at, [0.0, 0.0, TOP + z]), "{at:?}");
    }
    let (mate, values) = scene.one_mate();
    assert_eq!(values, [Coord::SPIN]);
    assert_eq!(mate.sense(), Some(MateSense::Same));

    // A gap between the two is an offset along the target's axis.
    tool.set_offset(0, Some(len(0.002)));
    scene.lands(&mut tool);
    let at = scene.at([0.0, 0.0, 0.0]);
    assert!(
        (at[2] - TOP).abs() > 1e-3 && at[0].hypot(at[1]) < 1e-9,
        "{at:?}"
    );
    assert!(((at[2] - TOP).abs() - 0.002).abs() < 1e-9, "{at:?}");
}

/// **A face and then its corner on each part is a pivot whose faces meet**:
/// both outward normals are read, so it opens opposed, as a plane mate does,
/// and the block stands on the plate, corner on corner, the way it faced.
#[test]
fn a_face_and_its_corner_on_each_part_rest_one_on_the_other() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Pivot,
        vec![
            scene.face(RIGHT, DOWN),
            scene.corner(RIGHT, 0.0),
            scene.face(LEFT, UP),
            scene.corner(LEFT, TOP),
        ],
    );
    assert!(tool.rows()[0].flip(), "two faces meet");
    scene.lands(&mut tool);
    let (mate, values) = scene.one_mate();
    assert_eq!(mate.sense(), Some(MateSense::Opposed));
    assert_eq!(values, [Coord::SPIN]);
    for (on, want) in [
        ([-HALF, -HALF, 0.0], [PLATE_FRONT, PLATE_FRONT, TOP]),
        (
            [HALF, -HALF, MATING_HEIGHT[RIGHT]],
            [
                PLATE_FRONT + SIDE[RIGHT],
                PLATE_FRONT,
                TOP + MATING_HEIGHT[RIGHT],
            ],
        ),
    ] {
        let at = scene.at(on);
        assert!(near(at, want), "{on:?} is at {at:?}, not {want:?}");
    }

    // Another corner of the plate, its face kept.
    let half = SIDE[LEFT] / 2.0;
    let other = VertexSelection {
        name: scene.corner_named(LEFT, [half, half, TOP]),
        node: scene.copies[LEFT],
        body: 0,
    };
    tool.focus(0);
    scene.give(&mut tool, vec![other.into()]);
    scene.lands(&mut tool);
    let at = scene.at([-HALF, -HALF, 0.0]);
    assert!(near(at, [half, half, TOP]), "{at:?}");
}

/// **Choosing a finer kind keeps what was picked**: a plane mate's faces are
/// a flag's planes, which then wait for a line, and an axis mate's rims are
/// pivots at once.
#[test]
fn a_kind_change_reads_the_same_picks() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Plane,
        vec![scene.face(RIGHT, DOWN), scene.face(LEFT, UP)],
    );
    tool.choose_kind(0, VarKind::Flag, scene.session.landed_pair());
    assert!(tool.incomplete(0), "its lines are still to pick");
    tool.focus(0);
    scene.give(
        &mut tool,
        vec![scene.face(RIGHT, FRONT), scene.front_edge(LEFT, TOP)],
    );
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "a face on one side, an edge on the other");

    // Back to a plane, the faces that rest are the ones it reads.
    let mut tool = scene.editor();
    tool.choose_kind(0, VarKind::Plane, scene.session.landed_pair());
    scene.lands(&mut tool);
    let (mate, values) = scene.one_mate();
    assert_eq!(values.len(), 3, "a plane leaves two slides and a spin");
    let on = format!("{:?}", mate.on.read);
    let rests = |dir| format!("{:?}", scene.face_named(RIGHT, dir));
    assert!(
        on.contains(&rests(DOWN)) && !on.contains(&rests(FRONT)),
        "{on}"
    );

    let mut scene = Scene::tubes();
    let picks = vec![scene.rim(RIGHT, 0.0), scene.rim(LEFT, TOP)];
    let mut tool = scene.picked(VarKind::Axis, picks);
    scene.lands(&mut tool);
    assert_eq!(scene.one_mate().1.len(), 2, "an axis leaves two");
    let mut tool = scene.editor();
    tool.choose_kind(0, VarKind::Pivot, scene.session.landed_pair());
    scene.lands(&mut tool);
    assert_eq!(scene.one_mate().1, [Coord::SPIN]);
}

/// **What neither kind reads is said by name and writes nothing**: an edge
/// of another face, two parallel faces, and a straight edge for a pivot.
#[test]
fn what_a_flag_or_a_pivot_does_not_read_holds_the_draft() {
    let mut scene = Scene::blocks();
    let before = scene.bundle();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.face(RIGHT, DOWN),
            scene.front_edge(RIGHT, MATING_HEIGHT[RIGHT]),
            scene.face(LEFT, UP),
            scene.front_edge(LEFT, TOP),
        ],
    );
    assert!(!scene.offered(&mut tool), "the edge is not of the face");
    let said = tool.pending().expect("held").to_string();
    assert!(said.contains("the edge does not bound the face"), "{said}");

    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.face(RIGHT, DOWN),
            scene.face(RIGHT, UP),
            scene.face(LEFT, UP),
            scene.front_edge(LEFT, TOP),
        ],
    );
    assert!(!scene.offered(&mut tool), "no line in two parallel faces");
    let said = tool.pending().expect("held").to_string();
    assert!(said.contains("the planes are parallel"), "{said}");

    let picks = vec![scene.front_edge(RIGHT, 0.0), scene.front_edge(LEFT, TOP)];
    let mut tool = scene.picked(VarKind::Pivot, picks);
    tool.reconcile(
        scene.session.committed_doc(),
        scene.session.landed_pair().expect("landed"),
    );
    assert!(tool.incomplete(0), "it waits for its picks");
    assert_eq!(
        tool.let_go(0).as_deref(),
        Some("a pivot mate cannot read the two straight edges it held")
    );
    assert!(!scene.offered(&mut tool));
    assert_eq!(scene.bundle(), before, "and nothing is written");
}

/// **A document that holds either kind opens in the editor and is written
/// again unchanged**, however its sides are spelled: a flag off an edge, one
/// cut from two planes, turned over on either side, and a pivot off a rim or
/// off a corner. A value typed beside it changes the value alone, and the
/// document saves and opens bit for bit.
///
/// *Red if* a side is taken apart and put together as another, or a flip is
/// moved to the other side.
#[test]
fn a_mate_of_either_kind_is_loaded_and_written_unchanged() {
    let flipped = |def| PoseDef::Flip {
        pose: RoleRead::plain(Operand::Pose(Box::new(def))),
    };
    let pose = |def| RoleRead::plain(Operand::Pose(Box::new(def)));
    let blocks = |scene: &Scene, body: usize, dir, z| {
        let of = |name| Operand::select(Operand::Node(scene.copies[body]), vec![name]);
        let source = |name| {
            let (doc, copy) = (scene.session.committed_doc(), scene.copies[body]);
            let copied = viewer::world::copy_source(doc, copy, 0).expect("a source");
            Operand::select(Operand::Var(copied.var), vec![name])
        };
        let read = |name: StableName| {
            if body == RIGHT {
                source(name)
            } else {
                of(name)
            }
        };
        let half = SIDE[body] / 2.0;
        let face = scene.face_named(body, dir);
        let front = scene.face_named(body, FRONT);
        let plane = |name| pose(PoseDef::Plane { face: read(name) });
        (
            PoseDef::Flag {
                face: read(face.clone()),
                edge: read(scene.edge_named(body, [0.0, -half, z], X)),
            },
            PoseDef::Cut {
                pose: plane(face.clone()),
                by: plane(front),
            },
            PoseDef::PivotAt {
                face: read(face),
                vertex: read(scene.corner_named(body, [-half, -half, z])),
            },
        )
    };
    let on = |scene: &Scene| blocks(scene, RIGHT, DOWN, 0.0);
    let to = |scene: &Scene| blocks(scene, LEFT, UP, TOP);
    let opposed = Some(Sensed {
        sense: MateSense::Opposed,
        orient: pncad::document::Orientation::IDENTITY,
    });
    type Sides = (PoseDef<Operand, Formula>, PoseDef<Operand, Formula>);
    type Case<'a> = (&'a str, &'a dyn Fn(&Scene) -> Sides, bool);
    let cases: [Case<'_>; 5] = [
        ("an edge", &|s| (on(s).0, flipped(to(s).0)), false),
        ("two planes", &|s| (on(s).1, flipped(to(s).1)), false),
        ("one of each", &|s| (on(s).1, flipped(to(s).0)), false),
        (
            "the copy's flipped",
            &|s| (flipped(on(s).0), to(s).0),
            false,
        ),
        ("a corner", &|s| (on(s).2, to(s).2), true),
    ];
    for (said, sides, sensed) in cases {
        let mut scene = Scene::blocks();
        let (on, to) = sides(&scene);
        scene.write(Mate {
            on: pose(on),
            to: pose(to),
            sensed: if sensed { opposed } else { None },
        });
        written_again_unchanged(&mut scene, said);
    }
    let mut scene = Scene::tubes();
    let of = |scene: &Scene, body: usize, z| {
        let copy = scene.copies[body];
        let copied = viewer::world::copy_source(scene.session.committed_doc(), copy, 0);
        let read = match (body, copied) {
            (RIGHT, Some(copied)) => Operand::Var(copied.var),
            _ => Operand::Node(copy),
        };
        pose(PoseDef::Pivot {
            of: Operand::select(read, vec![scene.rim_named(body, z)]),
        })
    };
    let (on, to) = (of(&scene, RIGHT, 0.0), of(&scene, LEFT, TOP));
    let sensed = Some(Sensed {
        sense: MateSense::Same,
        orient: pncad::document::Orientation::IDENTITY,
    });
    scene.write(Mate { on, to, sensed });
    written_again_unchanged(&mut scene, "a rim");
}

/// **The axis two planes meet in is a cut's line, and is said as that**: an
/// axis mate that reads one on each side opens, says so, and is written
/// again unchanged.
///
/// *Red if* the side is said as the flag the cut makes.
#[test]
fn a_cuts_line_mated_as_an_axis_is_said_as_its_line() {
    let mut scene = Scene::blocks();
    let line = |body: usize, dir| {
        let doc = scene.session.committed_doc();
        let read = match body {
            RIGHT => {
                let copied = viewer::world::copy_source(doc, scene.copies[body], 0);
                Operand::Var(copied.expect("a source").var)
            }
            _ => Operand::Node(scene.copies[body]),
        };
        let plane = |dir| {
            let face = Operand::select(read.clone(), vec![scene.face_named(body, dir)]);
            RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane { face })))
        };
        let cut = PoseDef::Cut {
            pose: plane(dir),
            by: plane(FRONT),
        };
        RoleRead::through(Operand::Pose(Box::new(cut)), PoseRole::Line)
    };
    let mate = Mate {
        on: line(RIGHT, DOWN),
        to: line(LEFT, UP),
        sensed: Some(Sensed {
            sense: MateSense::Opposed,
            orient: pncad::document::Orientation::IDENTITY,
        }),
    };
    scene.write(mate);
    let tool = scene.editor();
    assert_eq!(tool.rows()[0].kind(), VarKind::Axis);
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, scene.session.tol())
        .expect("a bundle");
    assert_eq!(proposal.bundle, scene.bundle(), "as it was loaded");
    let seats = tool.seats(0, pncad::document::Speaker::of(doc));
    assert_eq!(seats.len(), 2, "{seats:?}");
    for seat in seats {
        let viewer::placement::SeatHolds::This(said, _) = &seat.holds else {
            panic!("it reads something: {seat:?}")
        };
        let said = said.to_string();
        assert!(
            said.starts_with("the line of ") && said.contains(" cut by "),
            "{said}"
        );
    }
}

/// The scene's one mate, opened, offered, and offered with its value typed.
fn written_again_unchanged(scene: &mut Scene, said: &str) {
    let before = scene.bundle();
    let stood = scene.stands();
    let mut tool = scene.editor();
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, scene.session.tol())
        .unwrap_or_else(|refused| panic!("{said}: {refused}"));
    assert_eq!(proposal.bundle, before, "{said}: as it was loaded");
    assert!(
        tool.pairs(0).len() >= 2,
        "{said}: what it reads is lit: {:?}",
        tool.pairs(0)
    );
    let [value] = &proposal.values[..] else {
        panic!("{said}: one value: {:?}", proposal.values)
    };
    let typed = match value.coord.dimension() {
        Dimension::Length => len(0.002),
        _ => viewer::test_support::ang(0.25),
    };
    tool.type_value(value.coord.clone(), typed);
    scene.lands(&mut tool);
    let after = scene.bundle();
    for (was, now) in before.iter().zip(&after) {
        assert_eq!(was.id, now.id, "{said}");
        if let ConstraintKind::Mate(_) = &was.kind {
            assert_eq!(was, now, "{said}: the mate is as it was");
        } else {
            assert_ne!(was, now, "{said}: the value is the one typed");
        }
    }
    assert_ne!(
        format!("{:?}", scene.stands()),
        format!("{stood:?}"),
        "{said}: and the copy moved"
    );
    crate::common::saves_and_reloads_bit_for_bit(&mut scene.session, said);
    assert!(
        scene
            .session
            .committed_doc()
            .node(scene.copies[RIGHT])
            .is_some_and(|node| matches!(node, Node::Place { .. })),
        "{said}"
    );
}

/// `node`'s flat face up (or, `up` false, down) and its front edge there,
/// each among the names it draws whose every corner `within` holds.
fn face_and_front_edge(
    session: &DocSession,
    (node, body): (RecipeNodeId, u32),
    up: bool,
    within: impl Fn(Point3<f64>) -> bool,
) -> [MatePick; 2] {
    let (_, ev) = session.landed_pair().expect("landed");
    let vars = ev.named_outputs(node);
    let [var] = vars[..] else {
        panic!("one output: {vars:?}")
    };
    let corners = |name: &StableName| -> Vec<Point3<f64>> {
        let round = pncad::select::boundary_corners(ev, var, &[], name).unwrap_or_default();
        round
            .into_iter()
            .flat_map(|edge| edge.ends)
            .map(|(_, at)| at)
            .filter(|&at| within(at))
            .collect()
    };
    let level = |at: &[Point3<f64>]| at.iter().all(|p| (p.z - at[0].z).abs() < 1e-9);
    let mut flat: Vec<_> = pncad::select::all_faces(ev, var)
        .into_iter()
        .map(|name| (corners(&name), name))
        .filter(|(at, _)| !at.is_empty() && level(at))
        .collect();
    flat.sort_by(|(a, _), (b, _)| a[0].z.total_cmp(&b[0].z));
    let (at, face) = if up {
        flat.pop()
    } else {
        flat.into_iter().next()
    }
    .expect("a level face");
    let front = at.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let edge = pncad::select::all_edges(ev, var)
        .into_iter()
        .find(|name| {
            let ends = corners(name);
            !ends.is_empty()
                && ends
                    .iter()
                    .all(|p| (p.z - at[0].z).abs() < 1e-9 && (p.y - front).abs() < 1e-9)
        })
        .expect("its front edge");
    [
        FaceSelection {
            name: face,
            node,
            body,
        }
        .into(),
        EdgeSelection {
            name: edge,
            node,
            body,
        }
        .into(),
    ]
}

/// **`placement`'s one mate, a flag picked and landed, is opened by a fresh
/// editor, lit whole and written again unchanged**, and its slide typed
/// leaves the mate as it was.
fn landed_flag_is_kept(session: &mut DocSession, placement: RecipeNodeId, said: &str) {
    let mut tool = PlacementEditor::edit(session.committed_doc(), placement).expect("open");
    let base = tool.door().expect("open").base.constraints.clone();
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool.proposal(doc, ev, session.tol()).expect("a bundle");
    assert_eq!(proposal.bundle, base, "{said}: as it was loaded");
    assert_eq!(tool.rows().len(), 1, "{said}");
    assert_eq!(tool.rows()[0].kind(), VarKind::Flag, "{said}");
    assert_eq!(tool.pairs(0).len(), 4, "{said}: {:?}", tool.pairs(0));
    tool.type_value(Coord::Slide(None), len(0.002));
    lands_in(session, &mut tool, said);
    let after = PlacementEditor::edit(session.committed_doc(), placement).expect("open");
    let mates = |of: &[Constraint<Formula>]| -> Vec<_> {
        of.iter().filter(|c| c.mate().is_some()).cloned().collect()
    };
    let after = &after.door().expect("open").base.constraints;
    assert_eq!(mates(after), mates(&base), "{said}: the mate is as it was");
    assert_ne!(*after, base, "{said}: and the value is the one typed");
}

fn lands_in(session: &mut DocSession, tool: &mut PlacementEditor, said: &str) {
    let of = &*session;
    let op = tool.offer_proposed(|tool| of.placement_proposal(tool), |op| of.bundle_door(op));
    let op = op.unwrap_or_else(|| panic!("{said}: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{said}: {:?}", outcome.refusal);
    session.pump();
    let _ = tool.landed(session.committed_doc());
}

/// `placement` flag-mated by `on` onto `to`, as a person picks them.
fn flag_mated(
    session: &mut DocSession,
    placement: RecipeNodeId,
    picks: [[MatePick; 2]; 2],
    said: &str,
) {
    let mut tool = PlacementEditor::edit(session.committed_doc(), placement).expect("open");
    tool.add_mate(VarKind::Flag);
    for pick in picks.into_iter().flatten() {
        let event = tool.pick_drawn(session.committed_doc(), session.landed_pair(), pick);
        assert!(event.is_none(), "{said}: {event:?}");
    }
    // The copy is placed into the space of what it meets, if it is not there.
    let (doc, ev) = session.landed_pair().expect("landed");
    if !tool.off_target(doc, ev).is_empty() {
        crate::common::into_to_space(session, &mut tool);
    }
    lands_in(session, &mut tool, said);
}

/// **A flag onto a pattern's member is kept as its member's**: the row that
/// loads it lights and writes back the member picked, and no other.
#[test]
fn a_flag_onto_a_patterns_member_is_loaded_and_written_unchanged() {
    const PITCH: f64 = 0.2;
    let tol = Tol::witness();
    let sections: [&dyn Fn([f64; 2]) -> AuthoredNode; 2] =
        [&|at| block_section(at, SIDE[LEFT]), &|at| {
            block_section(at, SIDE[RIGHT])
        }];
    let (doc, _, copies) = two_mating_bodies(sections, tol);
    let (doc, row) = viewer::test_support::row_of_copies(
        &doc,
        Operand::output(copies[LEFT], 0),
        3,
        (pncad::document::TargetAxis::X, PITCH),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let on = face_and_front_edge(&session, (copies[RIGHT], 0), false, |_| true);
    let to = face_and_front_edge(&session, (row, 1), true, |at| {
        (at.x - PITCH).abs() < PITCH / 2.0
    });
    flag_mated(&mut session, copies[RIGHT], [on, to], "a member");
    landed_flag_is_kept(&mut session, copies[RIGHT], "a member");
}

/// **A flag onto a copy of a copy is kept as it was picked**: its names
/// wear one member per level.
#[test]
fn a_flag_onto_a_nested_copy_is_loaded_and_written_unchanged() {
    use crate::common::asm;
    let tol = Tol::witness();
    let bench = asm::bench("flagnest", tol);
    let (mut session, [_, shelf, .., outer_one]) =
        crate::placement_editor::nested_session(&bench, "flag-nested-copy", tol);
    let nested = crate::common::copy_of(session.committed_doc(), outer_one);
    let on = face_and_front_edge(&session, (shelf, 0), false, |_| true);
    let to = face_and_front_edge(&session, (nested, 0), true, |_| true);
    asm::unpin(&mut session, shelf);
    flag_mated(&mut session, shelf, [on, to], "a nested copy");
    landed_flag_is_kept(&mut session, shelf, "a nested copy");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A flag whose side is a pose variable with a name is kept as that
/// read**, and so is one cut from a plane that has a name: the row says and
/// writes the variable, and never its definition in its place.
#[test]
fn a_flag_read_from_a_named_pose_is_loaded_and_written_unchanged() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![
            scene.face(RIGHT, DOWN),
            scene.face(RIGHT, FRONT),
            scene.face(LEFT, UP),
            scene.front_edge(LEFT, TOP),
        ],
    );
    scene.lands(&mut tool);
    let doc = scene.session.committed_doc().clone();
    let mate = scene
        .bundle()
        .iter()
        .find_map(|c| c.mate().cloned())
        .expect("a mate");
    // The copy's cut plane, and the whole of the target's side.
    let Operand::Var(on) = mate.on.read else {
        panic!("a side is a variable: {mate:?}")
    };
    let plane = match doc.var(on).map(|var| var.def().clone()) {
        Some(pncad::document::VarDef::Pose(def)) => match def {
            PoseDef::Cut { pose, .. } => pose.read,
            other => panic!("a cut: {other:?}"),
        },
        other => panic!("a pose: {other:?}"),
    };
    let Operand::Var(to) = mate.to.read else {
        panic!("a side is a variable: {mate:?}")
    };
    let mut named = doc;
    for (var, name) in [(plane, "under"), (to, "ledge")] {
        named = viewer::test_support::edited(
            &named,
            DocEdit::RenameVar {
                var: var.into(),
                name: Some(VarName::new(name).expect("a name")),
            },
            scene.session.tol(),
        )
        .0;
    }
    let mut session = DocSession::inline(named, scene.session.tol());
    session.pump();
    let copy = scene.copies[RIGHT];
    let mut tool = PlacementEditor::edit(session.committed_doc(), copy).expect("open");
    let base = tool.door().expect("open").base.constraints.clone();
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool.proposal(doc, ev, session.tol()).expect("a bundle");
    assert_eq!(proposal.bundle, base, "as it was loaded");
    let said: Vec<String> = tool
        .seats(0, pncad::document::Speaker::of(doc))
        .into_iter()
        .map(|seat| format!("{seat:?}"))
        .collect();
    assert!(
        said.iter().any(|s| s.contains("under")) && said.iter().any(|s| s.contains("ledge")),
        "{said:#?}"
    );
    tool.type_value(Coord::Slide(None), len(0.002));
    lands_in(&mut session, &mut tool, "named");
    let after = PlacementEditor::edit(session.committed_doc(), copy).expect("open");
    let after = &after.door().expect("open").base.constraints;
    let mates = |of: &[Constraint<Formula>]| -> Vec<_> {
        of.iter().filter_map(|c| c.mate().cloned()).collect()
    };
    assert_eq!(mates(after), mates(&base), "the mate is as it was");
}
