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
    Node, Operand, Placed, ProfileProgram, RecipeNodeId, Sensed, VarKind, VarName,
};
use pncad::geom_core::Tol;
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use pncad::prelude::StableName;
use viewer::placement::{MatePick, MateSeat, PlacementEditor, PlacementEvent};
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

pub(crate) struct Scene {
    pub(crate) session: DocSession,
    pub(crate) bodies: [RecipeNodeId; 2],
    pub(crate) copies: [RecipeNodeId; 2],
}

impl Scene {
    pub(crate) fn of(section: [&dyn Fn([f64; 2]) -> AuthoredNode; 2]) -> Self {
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
    pub(crate) fn blocks() -> Self {
        Self::of([&|at| block_section(at, SIDE[LEFT]), &|at| {
            block_section(at, SIDE[RIGHT])
        }])
    }

    pub(crate) fn tubes() -> Self {
        Self::of([&tube_section, &tube_section])
    }

    /// The name of `body`'s flat face whose outward normal is `dir`.
    pub(crate) fn face_named(&self, body: usize, dir: [f64; 3]) -> StableName {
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

    pub(crate) fn face(&self, body: usize, dir: [f64; 3]) -> MatePick {
        FaceSelection {
            name: self.face_named(body, dir),
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The name of `body`'s straight edge through `at`, off the body's axis
    /// at its foot, running along `dir`.
    pub(crate) fn edge_named(&self, body: usize, at: [f64; 3], dir: [f64; 3]) -> StableName {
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

    pub(crate) fn edge(&self, body: usize, name: StableName) -> MatePick {
        EdgeSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The front edge of `body`'s face at the height `z`.
    pub(crate) fn front_edge(&self, body: usize, z: f64) -> MatePick {
        self.edge(body, self.edge_named(body, [0.0, -SIDE[body] / 2.0, z], X))
    }

    /// The outer rim of the tube `body` at the height `z`.
    pub(crate) fn rim_named(&self, body: usize, z: f64) -> StableName {
        self.rim_of(body, z, TUBE_RADII[1])
    }

    /// The rim of the tube `body` of `radius` at the height `z`.
    pub(crate) fn rim_of(&self, body: usize, z: f64, radius: f64) -> StableName {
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
                            ((at.x - MATING_AT[body]).hypot(at.y) - radius).abs() < 1e-9
                        })
                    })
            })
            .expect("a rim there")
    }

    pub(crate) fn rim(&self, body: usize, z: f64) -> MatePick {
        self.edge(body, self.rim_named(body, z))
    }

    /// The name of `body`'s corner at `at`, off its axis at its foot.
    pub(crate) fn corner_named(&self, body: usize, at: [f64; 3]) -> StableName {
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
    pub(crate) fn corner(&self, body: usize, z: f64) -> MatePick {
        let half = SIDE[body] / 2.0;
        VertexSelection {
            name: self.corner_named(body, [-half, -half, z]),
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    pub(crate) fn editor(&self) -> PlacementEditor {
        PlacementEditor::edit(self.session.committed_doc(), self.copies[RIGHT])
            .expect("a placement")
    }

    /// A new row of `kind` given `picks` in order, as a person clicks them:
    /// no sense is chosen.
    pub(crate) fn picked(&self, kind: VarKind, picks: Vec<MatePick>) -> PlacementEditor {
        let mut tool = self.editor();
        tool.add_mate(kind);
        self.give(&mut tool, picks);
        tool
    }

    pub(crate) fn give(&self, tool: &mut PlacementEditor, picks: Vec<MatePick>) {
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
    pub(crate) fn offered(&mut self, tool: &mut PlacementEditor) -> bool {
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

    pub(crate) fn lands(&mut self, tool: &mut PlacementEditor) {
        assert!(self.offered(tool), "it lands: {:?}", tool.pending());
    }

    /// Where the right copy stands.
    pub(crate) fn stands(&self) -> Affine3<f64> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        pncad::document::SolvedPoses::of(doc, ev)
            .relative(self.copies[RIGHT])
            .expect("the copy stands")
            .to_affine()
    }

    /// Where the copy's point `at`, off its body's axis at its foot, is.
    pub(crate) fn at(&self, at: [f64; 3]) -> [f64; 3] {
        let p = Point3::new(MATING_AT[RIGHT] + at[0], at[1], at[2]);
        let p = self.stands().transform_point(p);
        [p.x, p.y, p.z]
    }

    /// The right copy's bundle, as the document holds it.
    pub(crate) fn bundle(&self) -> Vec<Constraint<Formula>> {
        let tool = self.editor();
        tool.door().expect("open").base.constraints.clone()
    }

    /// The one mate of the bundle, its sides as written, and the freedoms
    /// beside it.
    pub(crate) fn one_mate(&self) -> (Mate<Formula>, Vec<Coord<Operand>>) {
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
    pub(crate) fn write(&mut self, mate: Mate<Formula>) {
        self.write_with(mate, Vec::new());
    }

    /// [`Self::write`], with `values` for the freedoms they name.
    pub(crate) fn write_with(
        &mut self,
        mate: Mate<Formula>,
        values: Vec<(Coord<Operand>, Formula)>,
    ) {
        let doc = self.session.committed_doc();
        let tool = self.editor();
        let op = SessionOp::SetBundle {
            placement: self.copies[RIGHT],
            base: tool.door().expect("open").base.clone(),
            target: tool.target().expect("open").clone(),
            constraints: Placed::of(doc, vec![mate], values).bundle().to_vec(),
        };
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        self.session.pump();
    }
}

pub(crate) fn near(a: [f64; 3], b: [f64; 3]) -> bool {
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

    // Landed, it lists the pairs of faces, one a row.
    let rows = scene
        .editor()
        .rows()
        .iter()
        .map(|row| row.kind())
        .collect::<Vec<_>>();
    assert_eq!(rows, [VarKind::Plane; 2]);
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
    assert_eq!(
        tool.let_go(0).as_deref(),
        Some("a pivot mate cannot read the two straight edges it held")
    );
    assert!(!scene.offered(&mut tool), "and the draft is held");
    let said = tool.pending().expect("held").to_string();
    assert!(
        said.contains("on pick is a straight edge, and a pivot mate reads"),
        "{said}"
    );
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

/// **A mate that reads a role of a pose says the role**: the line of a cut or
/// of a flag, its plane, the axis or the point of a pivot. Each opens, and is
/// written again unchanged.
///
/// *Red if* a side is said as the whole pose, or one case alone is told.
#[test]
fn a_side_that_reads_a_role_says_the_role() {
    let through = |of: RoleRead<Operand>, role| RoleRead::through(of.read, role);
    let cut = |scene: &Scene, body: usize, dir| {
        posed(PoseDef::Cut {
            pose: scene.plane(body, dir),
            by: scene.plane(body, FRONT),
        })
    };
    let pivot = |scene: &Scene, body: usize, dir, z| {
        posed(PoseDef::PivotAt {
            face: scene.read(body, scene.face_named(body, dir)),
            vertex: scene.read(
                body,
                scene.corner_named(body, [-SIDE[body] / 2.0, -SIDE[body] / 2.0, z]),
            ),
        })
    };
    type Whole<'a> = &'a dyn Fn(&Scene, usize, [f64; 3], f64) -> RoleRead<Operand>;
    let cut: Whole<'_> = &|s, body, dir, _| cut(s, body, dir);
    let flag: Whole<'_> = &|s, body, dir, z| s.flag(body, dir, z);
    let pivot: Whole<'_> = &pivot;
    for (whole, role, kind, words) in [
        (cut, PoseRole::Line, VarKind::Axis, "the line of "),
        (cut, PoseRole::Plane, VarKind::Plane, "the plane of "),
        (
            flag,
            PoseRole::Line,
            VarKind::Axis,
            "the line of the flag of ",
        ),
        (
            flag,
            PoseRole::Plane,
            VarKind::Plane,
            "the plane of the flag of ",
        ),
        (
            pivot,
            PoseRole::Axis,
            VarKind::Axis,
            "the axis of the pivot of ",
        ),
        (
            pivot,
            PoseRole::Point,
            VarKind::Point,
            "the point of the pivot of ",
        ),
    ] {
        let mut scene = Scene::blocks();
        let on = through(whole(&scene, RIGHT, DOWN, 0.0), role);
        let to = through(whole(&scene, LEFT, UP, TOP), role);
        let sensed = (kind != VarKind::Point).then_some(Sensed {
            sense: MateSense::Opposed,
            orient: pncad::document::Orientation::IDENTITY,
        });
        let values = match role {
            PoseRole::Axis => vec![(Coord::slide(pncad::document::TargetAxis::Z), len(0.0))],
            _ => Vec::new(),
        };
        scene.write_with(Mate { on, to, sensed }, values);
        let tool = scene.editor();
        assert_eq!(tool.rows()[0].kind(), kind, "{words}");
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        assert_eq!(proposal.bundle, scene.bundle(), "{words}: as it was loaded");
        let seats = tool.seats(0, pncad::document::Speaker::of(doc));
        assert_eq!(seats.len(), 2, "{seats:?}");
        for seat in seats {
            let viewer::placement::SeatHolds::This(said, _) = &seat.holds else {
                panic!("it reads something: {seat:?}")
            };
            let said = said.to_string();
            assert!(said.starts_with(words), "{said}, not {words}");
        }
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

pub(crate) fn posed(def: PoseDef<Operand, Formula>) -> RoleRead<Operand> {
    RoleRead::plain(Operand::Pose(Box::new(def)))
}

pub(crate) fn flipped(side: RoleRead<Operand>) -> RoleRead<Operand> {
    posed(PoseDef::Flip { pose: side })
}

impl Scene {
    /// The entity `name` of `body`, as a mate's side reads it: in the
    /// copy's source, or on the target's copy.
    fn read(&self, body: usize, name: StableName) -> Operand {
        let doc = self.session.committed_doc();
        let of = if body == RIGHT {
            let copied = viewer::world::copy_source(doc, self.copies[body], 0);
            Operand::Var(copied.expect("a source").var)
        } else {
            Operand::Node(self.copies[body])
        };
        Operand::select(of, vec![name])
    }

    fn plane(&self, body: usize, dir: [f64; 3]) -> RoleRead<Operand> {
        posed(PoseDef::Plane {
            face: self.read(body, self.face_named(body, dir)),
        })
    }

    /// The flag of `body`'s face `dir`, at the height `z`, along its front
    /// edge.
    fn flag(&self, body: usize, dir: [f64; 3], z: f64) -> RoleRead<Operand> {
        let edge = self.edge_named(body, [0.0, -SIDE[body] / 2.0, z], X);
        posed(PoseDef::Flag {
            face: self.read(body, self.face_named(body, dir)),
            edge: self.read(body, edge),
        })
    }

    /// **`tool`'s draft landed, and where the copy then stands**, by an
    /// evaluation alone: no contact is checked, which for round parts in
    /// contact costs seconds. The session is left unread.
    fn lands_unchecked(&mut self, tool: &mut PlacementEditor) -> Affine3<f64> {
        let session = &self.session;
        let op = tool.offer_proposed(
            |tool| session.placement_proposal(tool),
            |op| session.bundle_door(op),
        );
        let op = op.unwrap_or_else(|| panic!("it lands: {:?}", tool.pending()));
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let doc = self.session.committed_doc();
        let ev = editor_core::test_support::evaluate::<f64>(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            self.session.tol(),
        );
        pncad::document::SolvedPoses::of(doc, &ev)
            .relative(self.copies[RIGHT])
            .expect("the copy stands")
            .to_affine()
    }

    /// Where the block's foot and head stand.
    fn feet(&self) -> [[f64; 3]; 2] {
        [0.0, MATING_HEIGHT[RIGHT]].map(|z| self.at([0.0, -HALF, z]))
    }
}

/// **A seat picked again where it is leaves the mate as it was written,
/// wherever the bundle holds the flip**: on the copy's side, on both, on
/// neither, or inside a cut, of a flag and of a frame. The row says the one
/// sense the mate has, and keeps it. A line picked by an edge where a face
/// cut it is written anew, and stands the copy where it stood.
///
/// *Red if* the sense is kept in more than one place: a re-picked side then
/// gains a flip beside the other's, or loses its own.
#[test]
fn a_seat_picked_again_keeps_the_sense_wherever_its_flip_is() {
    let frame = |scene: &Scene, body: usize, z: f64| {
        let half = SIDE[body] / 2.0;
        let edge = scene.edge_named(body, [0.0, -half, z], X);
        let corner = scene.corner_named(body, [-half, half, z]);
        posed(PoseDef::Through {
            axis: posed(PoseDef::Axis {
                of: scene.read(body, edge),
            }),
            point: posed(PoseDef::Point {
                of: scene.read(body, corner),
            }),
        })
    };
    let cut = |scene: &Scene| {
        posed(PoseDef::Cut {
            pose: flipped(scene.plane(RIGHT, DOWN)),
            by: scene.plane(RIGHT, FRONT),
        })
    };
    type Sides<'a> = &'a dyn Fn(&Scene) -> [RoleRead<Operand>; 2];
    let on = |s: &Scene| s.flag(RIGHT, DOWN, 0.0);
    let to = |s: &Scene| s.flag(LEFT, UP, TOP);
    let cases: [(&str, Sides<'_>, bool); 7] = [
        ("the target's", &|s| [on(s), flipped(to(s))], true),
        ("the copy's", &|s| [flipped(on(s)), to(s)], true),
        ("both", &|s| [flipped(on(s)), flipped(to(s))], false),
        ("neither", &|s| [on(s), to(s)], false),
        ("inside the copy's cut", &|s| [cut(s), to(s)], true),
        (
            "a frame's, the copy's",
            &|s| [flipped(frame(s, RIGHT, 0.0)), frame(s, LEFT, TOP)],
            true,
        ),
        (
            "a frame's, both",
            &|s| [flipped(frame(s, RIGHT, 0.0)), flipped(frame(s, LEFT, TOP))],
            false,
        ),
    ];
    for (said, sides, turned) in cases {
        for body in [RIGHT, LEFT] {
            let mut scene = Scene::blocks();
            let [on, to] = sides(&scene);
            scene.write(Mate {
                on,
                to,
                sensed: None,
            });
            let stood = scene.feet();
            let mut tool = scene.editor();
            assert_eq!(tool.rows()[0].flip(), turned, "{said}: the row's sense");
            tool.focus(0);
            let (dir, z) = [(UP, TOP), (DOWN, 0.0)][body];
            let half = SIDE[body] / 2.0;
            let picks = |scene: &Scene| {
                if scene.editor().rows()[0].kind() == VarKind::Flag {
                    return vec![scene.face(body, dir), scene.front_edge(body, z)];
                }
                let far = VertexSelection {
                    name: scene.corner_named(body, [-half, half, z]),
                    node: scene.copies[body],
                    body: 0,
                };
                vec![scene.front_edge(body, z), far.into()]
            };
            let before = scene.bundle();
            let again = picks(&scene);
            scene.give(&mut tool, again);
            assert_eq!(tool.rows()[0].flip(), turned, "{said}: it keeps it");
            // An edge in place of the face a line was cut by is another read.
            let cut_by_a_face = said == "inside the copy's cut" && body == RIGHT;
            let map = if cut_by_a_face {
                scene.lands_unchecked(&mut tool)
            } else {
                assert!(!scene.offered(&mut tool), "{said}, body {body}");
                assert!(tool.pending().is_none(), "{said}, body {body}");
                assert_eq!(scene.bundle(), before, "{said}, body {body}");
                scene.stands()
            };
            let stands = [0.0, MATING_HEIGHT[RIGHT]].map(|z| {
                let at = Point3::new(MATING_AT[RIGHT], -HALF, z);
                let at = map.transform_point(at);
                [at.x, at.y, at.z]
            });
            for (at, was) in stands.into_iter().zip(stood) {
                assert!(
                    near(at, was),
                    "{said}, body {body}: {stands:?}, not {stood:?}"
                );
            }
            let kept = scene.editor().rows()[0].flip();
            assert_eq!(kept, turned, "{said}, body {body}: the row still says it");
        }
    }
}

/// **A face picked while the line held is an edge of another face is the
/// line**, as the refusal asks, and the face held stays; the same face
/// clicked twice fills no line; and after two parallel faces a third starts
/// the side again.
///
/// *Red if* following the refusal's advice loses the face, or leaves no way
/// back from a wrong first one.
#[test]
fn a_second_face_replaces_an_edge_that_is_not_the_faces() {
    let mut scene = Scene::blocks();
    let stray = scene.front_edge(RIGHT, MATING_HEIGHT[RIGHT]);
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), stray]);
    assert!(!scene.offered(&mut tool), "it waits for the other side");
    let said = tool
        .pending()
        .expect("said as it is picked, the row half given")
        .to_string();
    assert!(said.contains("the edge does not bound the face"), "{said}");
    let rest = vec![
        scene.face(RIGHT, FRONT),
        scene.face(LEFT, UP),
        scene.face(LEFT, UP),
    ];
    scene.give(&mut tool, rest);
    assert!(tool.incomplete(0), "one face, clicked twice, is no line");
    assert!(!scene.offered(&mut tool) && tool.pending().is_none());
    let line = vec![scene.front_edge(LEFT, TOP)];
    scene.give(&mut tool, line);
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "the face replaced the edge");

    // The wrong face first, and the right one parallel to it.
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![scene.face(RIGHT, UP), scene.face(RIGHT, DOWN)],
    );
    assert!(!scene.offered(&mut tool) && tool.pending().is_some());
    let again = vec![
        scene.face(RIGHT, DOWN),
        scene.front_edge(RIGHT, 0.0),
        scene.face(LEFT, UP),
        scene.front_edge(LEFT, TOP),
    ];
    scene.give(&mut tool, again);
    scene.lands(&mut tool);
    flush_on_the_plate(&scene, "started again");
}

/// **An offset runs out of the target's face however its side is written,
/// and is offered only where it can**: a cut of a flipped plane stands off
/// outward still, and a side that is a named flag, whose plane's normal no
/// slide can name, takes none.
///
/// *Red if* the slide runs along the flipped plane's normal, into the plate,
/// or an offset is offered and dropped.
#[test]
fn an_offset_runs_out_of_the_face_or_is_not_offered() {
    let mut scene = Scene::blocks();
    let to = posed(PoseDef::Cut {
        pose: flipped(scene.plane(LEFT, UP)),
        by: scene.plane(LEFT, FRONT),
    });
    let on = scene.flag(RIGHT, DOWN, 0.0);
    scene.write(Mate {
        on,
        to,
        sensed: None,
    });
    let mut tool = scene.editor();
    assert!(tool.rows()[0].offset_role().is_some());
    tool.set_offset(0, Some(len(0.003)));
    scene.lands(&mut tool);
    let [foot, head] = scene.feet();
    assert!(
        (foot[2] - TOP - 0.003).abs() < 1e-9 && head[2] > foot[2],
        "{foot:?} {head:?}"
    );
    let mut tool = scene.editor();
    assert_eq!(tool.rows()[0].offset(), Some(&len(0.003)), "read back");
    tool.set_offset(0, None);
    scene.lands(&mut tool);
    assert!((scene.feet()[0][2] - TOP).abs() < 1e-9);

    let mut scene = Scene::blocks();
    let (on, to) = (scene.flag(RIGHT, DOWN, 0.0), scene.flag(LEFT, UP, TOP));
    scene.write(Mate {
        on,
        to: to.clone(),
        sensed: None,
    });
    let bundle = scene.bundle();
    let Some(Operand::Var(side)) = bundle.iter().find_map(|c| Some(c.mate()?.to.read.clone()))
    else {
        panic!("a side is a variable: {bundle:?}")
    };
    let (named, _) = viewer::test_support::edited(
        scene.session.committed_doc(),
        DocEdit::RenameVar {
            var: side.into(),
            name: Some(VarName::new("ledge").expect("a name")),
        },
        scene.session.tol(),
    );
    scene.session = DocSession::inline(named, scene.session.tol());
    scene.session.pump();
    let mut tool = scene.editor();
    assert_eq!(
        tool.rows()[0].offset_role(),
        None,
        "a named flag takes none"
    );
    tool.set_offset(0, Some(len(0.003)));
    assert_eq!(tool.rows()[0].offset(), None);
}

/// **A rim opens in the sense that sets its flat face against the other
/// side's**: a tube stands on a tube whichever of the rims are picked,
/// though the outer and the inner run opposite ways, and a gap typed runs
/// along the target rim's own axis, as its arrow is drawn.
///
/// *Red if* a rim opens as its axis runs.
#[test]
fn a_rim_opens_with_its_face_against_the_others() {
    let mut ran = Vec::new();
    for on_bore in [false, true] {
        for to_bore in [false, true] {
            let mut scene = Scene::tubes();
            let foot = scene.rim_of(RIGHT, 0.0, TUBE_RADII[usize::from(!on_bore)]);
            let top = scene.rim_of(LEFT, TOP, TUBE_RADII[usize::from(!to_bore)]);
            let (_, ev) = scene.session.landed_pair().expect("landed");
            let up = pncad::select::edge_frame(ev, scene.bodies[LEFT], &top)
                .expect("a rim")
                .axis
                .z;
            let picks = vec![scene.edge(RIGHT, foot), scene.edge(LEFT, top)];
            let mut tool = scene.picked(VarKind::Pivot, picks);
            tool.set_offset(0, Some(len(0.002)));
            let map = scene.lands_unchecked(&mut tool);
            for z in [0.0, MATING_HEIGHT[RIGHT]] {
                let at = map.transform_point(Point3::new(MATING_AT[RIGHT], 0.0, z));
                let want = [0.0, 0.0, TOP + z + 0.002 * up];
                assert!(
                    near([at.x, at.y, at.z], want),
                    "{on_bore} {to_bore}: {at:?}, not {want:?}"
                );
            }
            ran.push(up > 0.0);
        }
    }
    assert!(ran.contains(&true) && ran.contains(&false), "{ran:?}");
}

/// **A pivot picked again on the tube's other rim leaves the copy the way up
/// it stood**: outer rim on outer landed, seated or turned over by the
/// person, then either side picked again on the bore's rim, whose axis runs
/// the other way; and so where the pick was made while a change landed.
///
/// *Red if* the sense kept is the axes', and not how the faces look at each
/// other, or is read only where the pick finds the rims already read.
#[test]
fn a_pivot_picked_again_on_the_other_rim_keeps_the_copy_the_way_up_it_was() {
    let [bore, outer] = TUBE_RADII;
    let rim = |scene: &Scene, body: usize, radius: f64| {
        let z = if body == LEFT { TOP } else { 0.0 };
        scene.edge(body, scene.rim_of(body, z, radius))
    };
    let head = Point3::new(MATING_AT[RIGHT], 0.0, MATING_HEIGHT[RIGHT]);
    for (turned, body) in [(false, LEFT), (false, RIGHT), (true, LEFT)] {
        let mut scene = Scene::tubes();
        let picks = vec![rim(&scene, RIGHT, outer), rim(&scene, LEFT, outer)];
        let mut tool = scene.picked(VarKind::Pivot, picks);
        let was = tool.rows()[0].flip() != turned;
        tool.set_sense(0, was);
        scene.lands(&mut tool);
        let stood = scene.stands().transform_point(head).z;
        let up = if turned { -1.0 } else { 1.0 };
        let want = TOP + up * MATING_HEIGHT[RIGHT];
        assert!((stood - want).abs() < 1e-9, "turned {turned}: {stood}");

        let pick = rim(&scene, body, bore);
        let mut tool = scene.editor();
        tool.focus(0);
        // Picked with no evaluation to read the rims in.
        let said = tool.pick_drawn(scene.session.committed_doc(), None, pick);
        assert!(said.is_none(), "{said:?}");
        let stands = scene.lands_unchecked(&mut tool).transform_point(head).z;
        assert!(
            (stands - stood).abs() < 1e-9,
            "turned {turned}, {body} on the bore: {stands} from {stood}"
        );
        let now = scene.editor().rows()[0].flip();
        assert_ne!(was, now, "the two rims' axes run opposite ways");
    }
}

/// **A bolt sits in its hole head up, whichever way its axis was drawn**: the
/// head's underside rim on the hole's top rim, the bolt turned about its
/// axis read one way and the other.
///
/// *Red if* the sense is the axes' alone: one of the two then lands head
/// down in the plate.
#[test]
fn a_bolt_seats_head_up_whichever_way_its_axis_runs() {
    const HOLE: f64 = 0.004;
    const THICK: f64 = 0.01;
    const SEAT: f64 = 0.005;
    const TIP: f64 = 0.025;
    // The bolt is drawn clear of the plate.
    const ASIDE: f64 = 0.05;
    let tol = Tol::witness();
    for down in [false, true] {
        let doc = pncad::document::Doc::empty_derived("bolt", tol);
        let plate = Node::Profile(ProfileProgram {
            loops: vec![
                viewer::test_support::rectangle_loop([-0.025, -0.025], 0.05, 0.05).into(),
                pncad::document::LoopProgram::circle(0.0, 0.0, HOLE)
                    .expect("a circle")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let (doc, drawn) = viewer::test_support::inserted(&doc, plate, tol);
        let plate = Node::Extrude {
            profile: drawn.into(),
            distance: len(THICK),
            slide: pncad::document::straight(),
        };
        let (doc, plate) = viewer::test_support::inserted(&doc, plate, tol);
        let (doc, under) = viewer::test_support::placed(&doc, plate, tol);
        // The head at the foot of the drawing, the shank up from it.
        let outline = [
            (0.0, 0.0),
            (0.008, 0.0),
            (0.008, SEAT),
            (HOLE, SEAT),
            (HOLE, TIP),
            (0.0, TIP),
        ];
        let outline = outline.map(|(x, y)| (ASIDE + x, y)).to_vec();
        let half = Node::Profile(crate::fixture::desc(vec![outline]));
        let (doc, drawn) = viewer::test_support::inserted(&doc, half, tol);
        let quarter = Formula::turn_over(4).expect("a turn");
        let toward = if down {
            Formula::neg(quarter).expect("a turn")
        } else {
            quarter
        };
        let whole = Formula::turn_over(1).expect("a turn");
        let turned = crate::fixture::revolve_about(drawn, (ASIDE, 0.0), toward, whole);
        let (doc, bolt) = viewer::test_support::inserted(&doc, turned, tol);
        let (doc, copy) = viewer::test_support::placed_read(&doc, Operand::output(bolt, 0), tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut scene = Scene {
            session,
            bodies: [plate, bolt],
            copies: [under, copy],
        };
        let rim = |body: usize, centre: [f64; 3]| {
            let (_, ev) = scene.session.landed_pair().expect("landed");
            let of = ev.named_outputs(scene.copies[body])[0];
            let centre = Point3::from_array(centre);
            let name = pncad::select::all_edges(ev, of)
                .into_iter()
                .find(|name| {
                    let round = pncad::select::boundary_corners(ev, of, &[], name);
                    let small = round.is_ok_and(|round| {
                        round
                            .iter()
                            .flat_map(|edge| &edge.ends)
                            .all(|(_, at)| ((*at - centre).norm() - HOLE).abs() < 1e-9)
                    });
                    small
                        && pncad::select::edge_carrier_kind(ev, of, name)
                            .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
                        && pncad::select::edge_frame(ev, of, name)
                            .is_ok_and(|at| (at.origin - centre).norm() < 1e-9)
                })
                .expect("a rim there");
            scene.edge(body, name)
        };
        let picks = vec![rim(RIGHT, [ASIDE, SEAT, 0.0]), rim(LEFT, [0.0, 0.0, THICK])];
        let mut tool = scene.picked(VarKind::Pivot, picks);
        let map = scene.lands_unchecked(&mut tool);
        let up = |y: f64| map.transform_point(Point3::new(ASIDE, y, 0.0)).z;
        let stands = [up(0.0), up(SEAT), up(TIP)];
        for (at, want) in stands.iter().zip([THICK + SEAT, THICK, THICK + SEAT - TIP]) {
            assert!((at - want).abs() < 1e-9, "axis down {down}: {stands:?}");
        }
    }
}

/// **A pivot asks for a corner once it has a flat face, and one flat side
/// alone opens no sense**: with nothing given each side asks for one thing.
#[test]
fn a_pivots_seats_and_sense_wait_for_what_is_picked() {
    let scene = Scene::blocks();
    let mut tool = scene.picked(VarKind::Pivot, Vec::new());
    let count = |tool: &PlacementEditor| {
        let doc = scene.session.committed_doc();
        tool.seats(0, pncad::document::Speaker::of(doc)).len()
    };
    assert_eq!(count(&tool), 2, "one line a side");
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    let corners = |tool: &PlacementEditor| {
        let MatePick::Vertex(corner) = scene.corner(RIGHT, 0.0) else {
            unreachable!("a corner")
        };
        tool.point_candidates(doc, Some(ev), core::iter::once(corner))
            .len()
    };
    assert_eq!(corners(&tool), 0, "no corner is dotted before a face");
    let face = vec![scene.face(RIGHT, DOWN)];
    scene.give(&mut tool, face);
    assert_eq!((count(&tool), corners(&tool)), (3, 1), "then its corner");
    assert!(!tool.rows()[0].flip(), "one flat side says no sense");
    let other = vec![scene.face(LEFT, UP)];
    scene.give(&mut tool, other);
    assert!(tool.rows()[0].flip(), "two do");
}

/// **A cut whose planes are not two faces as read is kept whole**: its line's
/// plane flipped keeps the other side of the line, which no seat holds, so
/// picking the other side of the mate again leaves it as written.
#[test]
fn a_cut_by_a_flipped_plane_is_read_whole() {
    let mut scene = Scene::blocks();
    let to = posed(PoseDef::Cut {
        pose: scene.plane(LEFT, UP),
        by: flipped(scene.plane(LEFT, FRONT)),
    });
    let on = scene.flag(RIGHT, DOWN, 0.0);
    scene.write(Mate {
        on,
        to,
        sensed: None,
    });
    let doc = scene.session.committed_doc();
    let whole: Vec<bool> = scene
        .editor()
        .seats(0, pncad::document::Speaker::of(doc))
        .iter()
        .filter(|seat| seat.side == pncad::document::MateSide::To)
        .map(|seat| seat.word.is_none())
        .collect();
    assert_eq!(whole, [true], "one read, of no seat");
    let (was, stood) = (scene.one_mate().0, scene.feet());
    let mut tool = scene.editor();
    tool.focus(0);
    let picks = vec![scene.face(RIGHT, DOWN), scene.face(RIGHT, FRONT)];
    scene.give(&mut tool, picks);
    scene.lands(&mut tool);
    assert_eq!(scene.one_mate().0.to, was.to, "the target's side is kept");
    for (at, was) in scene.feet().into_iter().zip(stood) {
        assert!(near(at, was), "{at:?}, not {was:?}");
    }
}

/// **A flag's line that goes is said as its line**, and its plane stays: two
/// faces of one kind are told apart by the seat each was given at.
#[test]
fn a_line_that_goes_is_said_as_the_line() {
    let tol = Tol::witness();
    let scene = Scene::blocks();
    let (doc, third) = viewer::test_support::placed_read(
        scene.session.committed_doc(),
        Operand::Node(scene.bodies[LEFT]),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let mut scene = Scene { session, ..scene };
    let line = FaceSelection {
        name: scene.face_named(LEFT, FRONT),
        node: third,
        body: 0,
    };
    let picks = vec![scene.face(LEFT, UP), line.into()];
    let mut tool = scene.picked(VarKind::Flag, picks);
    let gone = scene.session.perform(SessionOp::DeleteNode { node: third });
    assert!(gone.refusal.is_none(), "{:?}", gone.refusal);
    scene.session.pump();
    let events = tool.reconcile(
        scene.session.committed_doc(),
        scene.session.landed_pair().expect("landed"),
    );
    let seats: Vec<MateSeat> = events
        .iter()
        .filter_map(|event| match event {
            PlacementEvent::PickLost { seat, .. } => Some(*seat),
            _ => None,
        })
        .collect();
    assert_eq!(seats, [MateSeat::Line], "{events:?}");
    let to = tool.rows()[0].side(pncad::document::MateSide::To);
    assert!(to.pick(MateSeat::Plane).is_some(), "the face stays");
}
