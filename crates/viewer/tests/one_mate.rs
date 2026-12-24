//! **One mate for two refused together** (`viewer::one_mate`): an axis
//! mate and a plane mate on faces square to it are offered the frame
//! mate that says both, which lands as one step and stands the copy
//! where the two ask; the pairs one of whose mates says both are offered
//! that one; and a pair no one mate says is offered nothing.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]
// The door's refusal is the session's, as the panel hands it on.
#![allow(clippy::result_large_err)]

use crate::common::asm;

use pncad::document::{
    AuthoredNode, Dimension, EditError, FreeVar, MateFault, Node, RecipeNodeId, VarKind, VarName,
};
use pncad::geom_core::Tol;
use pncad::geom_core::linalg::{Affine3, Point3};
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::one_mate::{OneMate, Says};
use viewer::placement::{MatePick, PlacementEditor, ValueFrom, typed_value};
use viewer::session::{
    DocSession, EdgeSelection, FaceSelection, Refusal, SessionOp, VertexSelection,
};
use viewer::test_support::{
    MATING_AT, MATING_HEIGHT, TUBE_RADII, block_section, len, tube_section, two_mating_bodies,
};

/// A mate asked for: its kind, whether it is turned, and its two picks,
/// the copy's first.
type Asked = (VarKind, bool, [MatePick; 2]);

/// Two bodies in a session, the right one's copy the one mated.
struct Scene {
    session: DocSession,
    bodies: [RecipeNodeId; 2],
    copies: [RecipeNodeId; 2],
}

/// A block's side, and the wider one a near miss mates against.
const SIDE: f64 = 0.04;
const WIDE: f64 = 0.05;
const EVEN: [f64; 2] = [SIDE; 2];

/// Which body, left (the target) or right (the copy mated).
const LEFT: usize = 0;
const RIGHT: usize = 1;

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

    /// Two square blocks, each `side` on a side.
    fn blocks(side: [f64; 2]) -> Self {
        Self::of([&|at| block_section(at, side[LEFT]), &|at| {
            block_section(at, side[RIGHT])
        }])
    }

    fn face(&self, body: usize, name: StableName) -> MatePick {
        FaceSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    fn cap(&self, body: usize, end: CapEnd) -> MatePick {
        self.face(
            body,
            StableName {
                kind: EntityKind::Face,
                node: self.bodies[body],
                path: vec![editor_core::test_support::cap_role(
                    self.session.committed_doc(),
                    self.bodies[body],
                    end,
                )],
            },
        )
    }

    /// A side wall that is a plane.
    fn wall(&self, body: usize) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let name = pncad::select::all_faces(ev, self.bodies[body])
            .into_iter()
            .find(|name| {
                !matches!(name.path[..], [RoleSeg::Cap(..)])
                    && pncad::select::face_carrier_kind(ev, self.bodies[body], name)
                        .is_ok_and(|kind| kind == pncad::geom::SurfaceKind::Plane)
            })
            .expect("a flat wall");
        self.face(body, name)
    }

    /// The upright edge at the block's `-x`, `-y` corner, whose line is
    /// the axis every row here mates.
    fn upright(&self, body: usize, side: f64) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let node = self.bodies[body];
        let name = pncad::select::all_edges(ev, node)
            .into_iter()
            .find(|name| {
                pncad::select::edge_frame(ev, node, name).is_ok_and(|pose| {
                    let foot = pose.origin;
                    let corner = [MATING_AT[body] - side / 2.0, -side / 2.0];
                    (foot.x - corner[0]).abs() < 1e-9
                        && (foot.y - corner[1]).abs() < 1e-9
                        && pose.axis.z.abs() > 0.5
                })
            })
            .expect("an upright edge at that corner");
        EdgeSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// An upright edge of each block, the copy's first.
    fn axes(&self, side: [f64; 2]) -> [MatePick; 2] {
        [
            self.upright(RIGHT, side[RIGHT]),
            self.upright(LEFT, side[LEFT]),
        ]
    }

    /// The copy's bottom and the target's top.
    fn ends(&self) -> [MatePick; 2] {
        [self.cap(RIGHT, CapEnd::Start), self.cap(LEFT, CapEnd::End)]
    }

    /// The vertex at `at`, off the body's axis at its foot.
    fn vertex(&self, body: usize, at: [f64; 3]) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let want = Point3::new(MATING_AT[body] + at[0], at[1], at[2]);
        let name = pncad::select::all_vertices(ev, self.bodies[body])
            .into_iter()
            .find(|name| {
                pncad::select::vertex_position(ev, self.bodies[body], name)
                    .is_ok_and(|p| (p - want).norm() < 1e-9)
            })
            .expect("a vertex there");
        VertexSelection {
            name,
            node: self.copies[body],
            body: 0,
        }
        .into()
    }

    /// The editor on the right copy, as the document holds it.
    fn editor(&self) -> PlacementEditor {
        PlacementEditor::edit(self.session.committed_doc(), self.copies[RIGHT])
            .expect("a placement")
    }

    /// `tool` with one more mate of `kind`, turned as `flip` says.
    fn mated(&self, tool: &mut PlacementEditor, kind: VarKind, flip: bool, picks: [MatePick; 2]) {
        tool.add_mate(kind);
        for pick in picks {
            assert!(
                tool.pick(self.session.committed_doc(), pick).is_none(),
                "the pick seats"
            );
        }
        tool.set_sense(tool.rows().len() - 1, flip);
    }

    /// `tool`'s draft offered as the panel offers it; landed, and the
    /// editor on what it wrote, where the door takes it.
    fn offered(&mut self, tool: &mut PlacementEditor) -> bool {
        let session = &self.session;
        let op = tool.offer_proposed(
            |tool| session.placement_proposal(tool),
            |op| session.bundle_door(op),
        );
        let Some(op) = op else {
            return false;
        };
        let outcome = self.session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        self.session.pump();
        let said = tool.landed(self.session.committed_doc());
        assert!(said.is_empty(), "{said:?}");
        true
    }

    /// The first mate landed, the second refused over it: what the panel
    /// holds.
    fn refused(&mut self, mates: [Asked; 2]) -> PlacementEditor {
        let [first, second] = mates;
        let mut tool = self.editor();
        self.mated(&mut tool, first.0, first.1, first.2);
        assert!(
            self.offered(&mut tool),
            "the first mate lands: {:?}",
            tool.pending()
        );
        self.mated(&mut tool, second.0, second.1, second.2);
        assert!(!self.offered(&mut tool), "the second is refused");
        overconstrained(&tool);
        tool
    }

    /// Where the right copy stands.
    fn stands(&self) -> Affine3<f64> {
        let (doc, ev) = self.session.landed_pair().expect("landed");
        pncad::document::SolvedPoses::of(doc, ev)
            .relative_map(self.copies[RIGHT])
            .expect("the copy stands")
    }

    /// The kinds of the right copy's mates and how many values it holds,
    /// as a fresh editor reads the document.
    fn holds(&self) -> (Vec<VarKind>, usize) {
        let mates = self.editor().rows().iter().map(|row| row.kind()).collect();
        let doc = self.session.committed_doc();
        let values = doc
            .node(self.copies[RIGHT])
            .and_then(pncad::document::Node::bundle)
            .expect("a placement")
            .iter()
            .filter(|c| c.value().is_some())
            .count();
        (mates, values)
    }
}

/// The premise of every row: the draft is held as overconstrained.
fn overconstrained(tool: &PlacementEditor) {
    let Some(Refusal::Edit(error)) = tool.pending() else {
        panic!("the draft is held on an edit refused: {:?}", tool.pending())
    };
    assert!(
        matches!(
            &**error,
            EditError::MateRefused { fault, .. }
                if matches!(**fault, MateFault::Overconstrained { .. })
        ),
        "{error:?}"
    );
}

fn near(a: Point3<f64>, b: [f64; 3]) -> bool {
    (a - Point3::from_array(b)).norm() < 1e-9
}

/// The offer taken: put in the draft, landed as one step.
fn taken(scene: &mut Scene, tool: &mut PlacementEditor, one: &OneMate) {
    let states = scene.session.history().len();
    one.put(scene.session.committed_doc(), tool);
    assert!(
        scene.offered(tool),
        "the one mate lands: {:?}",
        tool.pending()
    );
    assert_eq!(scene.session.history().len(), states + 1, "in one step");
}

/// **Two bodies on one axis, end on end**: whichever sense the axis runs in,
/// whichever mate came first, however the copy is turned and whatever
/// the ends stand off, the frame mate offered lands as one step, leaves
/// one mate and no value, and stands the copy with its axis on the
/// target's, its end where the plane mate asks, and its turn about the
/// axis as it was.
#[test]
fn an_axis_and_a_plane_square_to_it_become_one_frame_mate() {
    struct Case {
        said: &'static str,
        /// The end of the copy that rests, and the target's it rests on.
        ends: [CapEnd; 2],
        turned: f64,
        gap: f64,
        plane_first: bool,
    }
    let case = |said, ends, turned, gap, plane_first| Case {
        said,
        ends,
        turned,
        gap,
        plane_first,
    };
    let on_top = [CapEnd::Start, CapEnd::End];
    for case in [
        case("butted", on_top, 0.0, 0.0, false),
        case("plane first", on_top, 0.0, 0.003, true),
        case("turned", on_top, 0.3, 0.003, false),
        case("upside down", [CapEnd::End; 2], 0.3, 0.003, false),
        case("below", [CapEnd::End, CapEnd::Start], 0.0, 0.003, false),
    ] {
        let Case {
            said,
            ends: [end, onto],
            turned,
            gap,
            plane_first,
        } = case;
        let mut scene = Scene::blocks(EVEN);
        let mut tool = scene.editor();
        let spin = |scene: &Scene, tool: &PlacementEditor| {
            let (doc, ev) = scene.session.landed_pair().expect("landed");
            tool.proposal(doc, ev, scene.session.tol())
                .expect("a bundle")
                .values
                .into_iter()
                .rfind(|row| row.coord.dimension() == Dimension::Angle)
                .expect("a turn")
                .coord
        };
        // Like ends face only with the axes run opposite ways.
        let over = end == onto;
        let axis = (VarKind::Axis, over, scene.axes(EVEN));
        let plane = (
            VarKind::Plane,
            true,
            [scene.cap(RIGHT, end), scene.cap(LEFT, onto)],
        );
        let (first, second) = if plane_first {
            (plane, axis)
        } else {
            (axis, plane)
        };
        scene.mated(&mut tool, first.0, first.1, first.2);
        assert!(scene.offered(&mut tool), "{said}: the first lands");
        if turned != 0.0 {
            let coord = spin(&scene, &tool);
            tool.type_value(
                coord,
                pncad::document::Formula::literal(turned, Dimension::Angle).expect("an angle"),
            );
            assert!(scene.offered(&mut tool), "{said}: the turn lands");
        }
        let before = scene.stands();
        scene.mated(&mut tool, second.0, second.1, second.2);
        if gap != 0.0 {
            let plane = tool
                .rows()
                .iter()
                .position(|row| row.kind() == VarKind::Plane);
            tool.set_offset(plane.expect("the plane mate"), Some(len(gap)));
        }
        assert!(!scene.offered(&mut tool), "{said}: refused");
        let one = scene
            .session
            .way_out(&tool)
            .one
            .unwrap_or_else(|| panic!("{said}: one mate is offered"));
        assert!(matches!(one.says, Says::Frame { .. }), "{said}: {one:?}");
        assert_eq!(
            one.label(),
            "replace mates 1 and 2 with one frame mate",
            "{said}"
        );
        taken(&mut scene, &mut tool, &one);

        assert_eq!(scene.holds(), (vec![VarKind::Frame], 0), "{said}");
        let at = scene.stands();
        let (corner, height) = (SIDE / 2.0, MATING_HEIGHT[RIGHT]);
        let resting = if end == CapEnd::End { height } else { 0.0 };
        let (outward, face) = match onto {
            CapEnd::End => (1.0, MATING_HEIGHT[LEFT]),
            CapEnd::Start => (-1.0, 0.0),
        };
        let rests = face + outward * gap;
        let end_at = at.transform_point(Point3::new(MATING_AT[RIGHT] - corner, -corner, resting));
        let other = at.transform_point(Point3::new(
            MATING_AT[RIGHT] - corner,
            -corner,
            height - resting,
        ));
        assert!(
            near(end_at, [-corner, -corner, rests])
                && near(other, [-corner, -corner, rests + outward * height]),
            "{said}: coaxial, butted and outside: {end_at:?} {other:?}"
        );
        // The first mate landed either way round leaves a turn; the
        // frame keeps it.
        let (was, is) = (before.linear, at.linear);
        for (was, is) in [(was.c0, is.c0), (was.c1, is.c1), (was.c2, is.c2)] {
            assert!((was - is).norm() < 1e-9, "{said}: turned: {was:?} {is:?}");
        }
        let undone = scene.session.perform(SessionOp::Undo);
        assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
        assert_eq!(
            scene.holds().0,
            [first.0],
            "{said}: one undo takes the replacement back"
        );
    }
}

/// **The frame written keeps the editor's offset**, so the row it leaves
/// still holds the number the plane mate stood off by.
#[test]
fn the_frame_mate_keeps_the_plane_mates_offset_as_its_own() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    let axis = scene.axes(EVEN);
    let plane = scene.ends();
    scene.mated(&mut tool, VarKind::Axis, false, axis);
    assert!(scene.offered(&mut tool));
    scene.mated(&mut tool, VarKind::Plane, true, plane);
    tool.set_offset(1, Some(len(0.003)));
    assert!(!scene.offered(&mut tool));
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    let offset = scene.editor().rows()[0]
        .offset()
        .and_then(pncad::document::Formula::literal_value);
    assert_eq!(offset, Some(0.003));
}

/// **An axis mate and a point mate off the axis become the frame mate
/// through the same picks**: the blocks' far corners on each other.
#[test]
fn an_axis_and_a_point_off_it_become_one_frame_mate() {
    let mut scene = Scene::blocks(EVEN);
    let axis = scene.axes(EVEN);
    let point = [
        scene.vertex(RIGHT, [0.02, 0.02, 0.0]),
        scene.vertex(LEFT, [0.02, 0.02, MATING_HEIGHT[LEFT]]),
    ];
    let mut tool = scene.refused([(VarKind::Axis, false, axis), (VarKind::Point, false, point)]);
    let one = scene.session.way_out(&tool).one.expect("offered");
    assert!(matches!(one.says, Says::Frame { .. }), "{one:?}");
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds(), (vec![VarKind::Frame], 0));
    let at = scene.stands();
    let corner = at.transform_point(Point3::new(MATING_AT[RIGHT] + 0.02, 0.02, 0.0));
    let foot = at.transform_point(Point3::new(MATING_AT[RIGHT] - 0.02, -0.02, 0.0));
    let top = MATING_HEIGHT[LEFT];
    assert!(
        near(corner, [0.02, 0.02, top]) && near(foot, [-0.02, -0.02, top]),
        "corner on corner, coaxial: {corner:?} {foot:?}"
    );
}

/// **A direction mate beside a mate along the same direction says
/// nothing more**: the other alone is offered, the direction struck.
#[test]
fn a_direction_the_other_mate_already_fixes_is_offered_struck() {
    let mut scene = Scene::blocks(EVEN);
    let direction = scene.ends();
    let axis = scene.axes(EVEN);
    let mut tool = scene.refused([
        (VarKind::Direction, true, direction),
        (VarKind::Axis, false, axis),
    ]);
    let one = scene.session.way_out(&tool).one.expect("offered");
    assert_eq!(one.says, Says::Row(1));
    assert_eq!(one.label(), "keep only mate 2");
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds().0, [VarKind::Axis]);
}

/// **A near miss is offered nothing**, each by the one thing it lacks.
#[test]
fn a_pair_no_one_mate_says_is_offered_nothing() {
    use VarKind::{Axis, Plane, Point};
    let top = MATING_HEIGHT[LEFT];
    let offered = |side: [f64; 2], mates: &dyn Fn(&Scene) -> [Asked; 2]| {
        let mut scene = Scene::blocks(side);
        let mates = mates(&scene);
        let tool = scene.refused(mates);
        scene.session.way_out(&tool).one
    };
    assert_eq!(
        offered(EVEN, &|scene| [
            (Axis, false, scene.axes(EVEN)),
            (Plane, true, [scene.wall(RIGHT), scene.wall(LEFT)]),
        ]),
        None,
        "faces along the axis"
    );
    assert_eq!(
        offered(EVEN, &|scene| [
            (Axis, false, scene.axes(EVEN)),
            (
                Plane,
                true,
                [scene.cap(RIGHT, CapEnd::Start), scene.wall(LEFT)]
            ),
        ]),
        None,
        "one face square to the axis and one not"
    );
    assert_eq!(
        offered([SIDE, WIDE], &|scene| [
            (Axis, false, scene.axes([SIDE, WIDE])),
            (
                Point,
                false,
                [
                    scene.vertex(RIGHT, [0.025, 0.025, 0.0]),
                    scene.vertex(LEFT, [0.02, 0.02, top]),
                ]
            ),
        ]),
        None,
        "corners at two distances from the axis: they cannot meet"
    );
    assert_eq!(
        offered(EVEN, &|scene| [
            (Axis, false, scene.axes(EVEN)),
            (
                Point,
                false,
                [
                    scene.vertex(RIGHT, [-0.02, -0.02, 0.0]),
                    scene.vertex(LEFT, [-0.02, -0.02, top]),
                ]
            ),
        ]),
        None,
        "points on the axis: no frame runs through them"
    );
}

/// **A turn the person drives is not frozen**: with the copy's spin
/// about the axis reading a variable, no frame mate is offered; the same
/// pair with a number there is.
#[test]
fn a_spin_that_reads_a_variable_is_offered_no_frame() {
    for (text, offers) in [("a", false), ("20 deg", true)] {
        let mut scene = Scene::blocks(EVEN);
        let declared = scene.session.perform(SessionOp::DeclareVar {
            name: VarName::new("a").expect("a name"),
            value: FreeVar::continuous(Dimension::Angle, 0.3),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        scene.session.pump();
        let mut tool = scene.editor();
        let axis = scene.axes(EVEN);
        let ends = scene.ends();
        scene.mated(&mut tool, VarKind::Axis, false, axis);
        assert!(scene.offered(&mut tool));
        let coord = {
            let (doc, ev) = scene.session.landed_pair().expect("landed");
            tool.proposal(doc, ev, scene.session.tol())
                .expect("a bundle")
                .values
                .into_iter()
                .find(|row| {
                    row.coord.dimension() == Dimension::Angle
                        && matches!(row.from, ValueFrom::Loaded(_))
                })
                .expect("the spin")
                .coord
        };
        let by = typed_value(scene.session.committed_doc(), coord.clone(), text)
            .unwrap_or_else(|error| panic!("{text} parses: {error}"));
        tool.type_value(coord, by);
        assert!(scene.offered(&mut tool), "{text} lands");
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        assert!(!scene.offered(&mut tool), "refused");
        assert_eq!(scene.session.way_out(&tool).one.is_some(), offers, "{text}");
    }
}

/// **A turn typed and not landed is the person's too**: the frame would
/// freeze the copy where it stood before it.
#[test]
fn a_turn_typed_beside_the_pair_is_offered_no_frame() {
    for typed in [false, true] {
        let mut scene = Scene::blocks(EVEN);
        let mut tool = scene.editor();
        let axes = scene.axes(EVEN);
        let ends = scene.ends();
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(scene.offered(&mut tool));
        if typed {
            let by = pncad::document::Formula::literal(0.3, Dimension::Angle).expect("an angle");
            tool.type_value(pncad::document::Coord::SPIN, by);
        }
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        assert!(!scene.offered(&mut tool), "refused");
        overconstrained(&tool);
        assert_eq!(scene.session.way_out(&tool).one.is_some(), !typed);
    }
}

/// **Rounding never chooses the corners**: half a quarter turn off, the
/// corners beside each block's edge stand as near one way round as the
/// other, and a hair either side of it the same two are taken: a hair is
/// a tenth of the least turn that the tolerance tells from none.
#[test]
fn a_tie_between_corners_is_settled_by_their_order() {
    let half = core::f64::consts::FRAC_PI_4;
    let least = Tol::witness().eps() / pncad::geom_core::tolerance::SESSION_BOX_EXTENT;
    let hair = 0.1 * least;
    let taken = [half - hair, half, half + hair].map(|turned| {
        let mut scene = Scene::blocks(EVEN);
        let mut tool = scene.editor();
        let axes = scene.axes(EVEN);
        let ends = scene.ends();
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(scene.offered(&mut tool));
        spun(&mut scene, &mut tool, turned);
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        assert!(!scene.offered(&mut tool), "refused");
        let one = scene.session.way_out(&tool).one.expect("offered");
        assert!(
            one.hover().contains("keeps the turn it has now, 45°"),
            "{}",
            one.hover()
        );
        let Says::Frame { mate, fixes } = one.says else {
            panic!("a frame mate")
        };
        (format!("{:?}", mate.on), fixes.expect("a turn").written)
    });
    for (on, turn) in &taken {
        assert_eq!(on, &taken[0].0, "one corner of the copy's");
        assert!((turn - taken[0].1).abs() < 1e-9, "one way round: {taken:?}");
    }
}

/// **Two round tubes, their axes picked on their round walls**, the outer
/// or the bore, one's end on the other's or the two level: offered the
/// frame, which stands them coaxial.
#[test]
fn two_tubes_picked_by_their_walls_are_offered_the_frame() {
    for wall in [0, 1] {
        for opposed in [true, false] {
            let mut scene = Scene::of([&tube_section, &tube_section]);
            let (_, ev) = scene.session.landed_pair().expect("landed");
            let round = |body: usize| {
                let node = scene.bodies[body];
                let reach = |name: &StableName| {
                    let var = scene.session.committed_doc().output(node, 0).expect("one");
                    let ends = pncad::select::boundary_corners(ev, var, &[], name).expect("reads");
                    (ends[0].ends[0].1.x - MATING_AT[body]).hypot(ends[0].ends[0].1.y)
                };
                let name = pncad::select::all_faces(ev, node)
                    .into_iter()
                    .filter(|name| {
                        pncad::select::face_carrier_kind(ev, node, name)
                            .is_ok_and(|kind| kind == pncad::geom::SurfaceKind::Cylinder)
                    })
                    .find(|name| (reach(name) - TUBE_RADII[wall]).abs() < 1e-9)
                    .expect("a round wall");
                scene.face(body, name)
            };
            let axes = [round(RIGHT), round(LEFT)];
            let copy_end = if opposed { CapEnd::Start } else { CapEnd::End };
            let ends = [scene.cap(RIGHT, copy_end), scene.cap(LEFT, CapEnd::End)];
            let mut tool = scene.refused([
                (VarKind::Axis, false, axes),
                (VarKind::Plane, opposed, ends),
            ]);
            let one = scene.session.way_out(&tool).one.expect("offered");
            assert!(matches!(one.says, Says::Frame { .. }), "{one:?}");
            taken(&mut scene, &mut tool, &one);
            let foot = scene
                .stands()
                .transform_point(Point3::new(MATING_AT[RIGHT], 0.0, 0.0));
            let [left, right] = MATING_HEIGHT;
            let height = if opposed { left } else { left - right };
            assert!(near(foot, [0.0, 0.0, height]), "{foot:?} not at {height}");
        }
    }
}

/// A block with a round hole through its middle.
fn drilled(centre: [f64; 2]) -> AuthoredNode {
    let (Node::Profile(block), Node::Profile(mut tube)) =
        (block_section(centre, SIDE), tube_section(centre))
    else {
        panic!("profiles")
    };
    tube.loops[0] = block.loops.into_iter().next().expect("the block's loop");
    Node::Profile(tube)
}

/// **A hole's own seam is the corner taken, never the block's**, though
/// the block's stand as near the turn: a later change of the block's
/// sides would move their direction off the axis, and turn the copy.
#[test]
fn a_holes_seam_is_the_corner_taken_and_not_the_blocks() {
    let mut scene = Scene::of([&drilled, &drilled]);
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let rim = |body: usize| -> MatePick {
        let node = scene.bodies[body];
        let name = pncad::select::all_edges(ev, node)
            .into_iter()
            .find(|name| {
                pncad::select::edge_carrier_kind(ev, node, name)
                    .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
            })
            .expect("the hole's rim");
        EdgeSelection {
            name,
            node: scene.copies[body],
            body: 0,
        }
        .into()
    };
    let axes = [rim(RIGHT), rim(LEFT)];
    let ends = scene.ends();
    let tool = scene.refused([(VarKind::Axis, false, axes), (VarKind::Plane, true, ends)]);
    let one = scene.session.way_out(&tool).one.expect("offered");
    let Says::Frame { mate, .. } = one.says else {
        panic!("a frame mate")
    };
    let (_, ev) = scene.session.landed_pair().expect("landed");
    for (side, body, end) in [
        (&mate.on, RIGHT, CapEnd::Start),
        (&mate.to, LEFT, CapEnd::End),
    ] {
        let node = scene.bodies[body];
        let var = scene
            .session
            .committed_doc()
            .output(node, 0)
            .expect("a body");
        let cap = StableName {
            kind: EntityKind::Face,
            node,
            path: vec![editor_core::test_support::cap_role(
                scene.session.committed_doc(),
                node,
                end,
            )],
        };
        let round = pncad::select::boundary_corners(ev, var, &[], &cap).expect("reads");
        let said = format!("{side:?}");
        let taken: Vec<f64> = round
            .iter()
            .flat_map(|edge| &edge.ends)
            .filter(|(name, _)| said.contains(&format!("{name:?}")))
            .map(|(_, at)| (at.x - MATING_AT[body]).hypot(at.y))
            .collect();
        assert!(!taken.is_empty(), "premise: a corner of the face: {said}");
        for off in taken {
            assert!((off - TUBE_RADII[0]).abs() < 1e-9, "{off} off the axis");
        }
    }
}

/// **A mate said twice keeps the first**, whichever kind it is.
#[test]
fn a_mate_said_twice_is_offered_the_first() {
    let point = |s: &Scene| {
        [
            s.vertex(RIGHT, [0.02, 0.02, 0.0]),
            s.vertex(LEFT, [0.02, 0.02, MATING_HEIGHT[LEFT]]),
        ]
    };
    type Picks<'a> = &'a dyn Fn(&Scene) -> [MatePick; 2];
    let twice: [(VarKind, bool, Picks<'_>); 3] = [
        (VarKind::Axis, false, &|s| s.axes(EVEN)),
        (VarKind::Plane, true, &Scene::ends),
        (VarKind::Point, false, &point),
    ];
    for (kind, flip, picks) in twice {
        let mut scene = Scene::blocks(EVEN);
        let mate = (kind, flip, picks(&scene));
        let mut tool = scene.refused([mate.clone(), mate]);
        let one = scene.session.way_out(&tool).one.expect("offered");
        assert_eq!(one.says, Says::Row(0), "{kind:?}");
        // The landed bundle stands: the press takes the refusal away.
        one.put(scene.session.committed_doc(), &mut tool);
        assert!(!scene.offered(&mut tool), "{kind:?}: nothing to write");
        assert!(tool.pending().is_none(), "{kind:?}: {:?}", tool.pending());
        assert_eq!(scene.holds().0, [kind]);
    }
}

/// The upright edge of `node`'s output nearest `at`, on the body drawn
/// at `body`.
fn upright_near(session: &DocSession, node: RecipeNodeId, body: u32, at: [f64; 2]) -> MatePick {
    let (_, ev) = session.landed_pair().expect("landed");
    let off = |name: &StableName| {
        let pose = pncad::select::edge_frame(ev, node, name).expect("a straight edge");
        let from = (pose.origin.x - at[0]).abs() + (pose.origin.y - at[1]).abs();
        (pose.axis.z.abs() > 0.5).then_some(from)
    };
    let (name, _) = pncad::select::all_edges(ev, node)
        .into_iter()
        .filter_map(|name| off(&name).map(|from| (name, from)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("an upright edge");
    EdgeSelection { name, node, body }.into()
}

/// **A part's copy mated to a part**: an instance's side reads its own
/// output, which stands where the copy stands, so its corners are
/// carried back to the shape before they are matched. post_b under the
/// shelf, corner under corner.
#[test]
fn an_instances_axis_and_plane_become_one_frame_mate() {
    let tol = Tol::witness();
    let bench = asm::bench("one-mate", tol);
    let session = asm::open_bench(&bench, tol);
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let [bx, by, _] = asm::POST_B_AT;
    let [sx, sy, sz] = asm::SHELF_AT;
    let axes = [
        upright_near(&session, bench.post_b, 0, [bx, by]),
        upright_near(&session, bench.shelf_i, 0, [sx, sy]),
    ];
    let mut scene = Scene {
        session,
        bodies: [bench.shelf_i, bench.post_b],
        copies: [bench.shelf_i, bench.post_b],
    };
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    assert!(scene.offered(&mut tool), "the axis lands");
    // Turned about the axis, so its corners stand off the shape's.
    let spin = {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let proposal = tool.proposal(doc, ev, tol).expect("a bundle");
        let turn = |row: &viewer::placement::ValueRow| row.coord.dimension() == Dimension::Angle;
        proposal.values.into_iter().find(turn).expect("a turn")
    };
    let by = pncad::document::Formula::literal(0.3, Dimension::Angle).expect("an angle");
    tool.type_value(spin.coord, by);
    assert!(scene.offered(&mut tool), "the turn lands");
    let before = scene.stands().linear;
    scene.mated(
        &mut tool,
        VarKind::Plane,
        true,
        [post_top.into(), shelf_bottom.into()],
    );
    assert!(!scene.offered(&mut tool), "refused");
    overconstrained(&tool);
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds(), (vec![VarKind::Frame], 0));
    let top = scene
        .stands()
        .transform_point(Point3::new(0.0, 0.0, asm::POST_HEIGHT));
    let turned = (scene.stands().linear.c0 - before.c0).norm();
    assert!(turned < 1e-9, "its turn as it was: {turned}");
    assert!(near(top, [sx, sy, sz]), "corner under corner: {top:?}");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **Two mates on one member of a pattern become one as two on a body
/// do**: the copy's corner stands on that member's, and no other's. Red if
/// no change is offered: taking such a mate off once left the member's
/// index behind, which no save takes.
#[test]
fn a_pattern_members_axis_and_plane_become_one_frame_mate() {
    const PITCH: f64 = 0.1;
    const MEMBER: u32 = 2;
    let tol = Tol::witness();
    let block = |at| block_section(at, SIDE);
    let (doc, bodies, copies) = two_mating_bodies([&block, &block], tol);
    let (doc, row) = viewer::test_support::row_of_copies(
        &doc,
        copies[LEFT],
        3,
        (pncad::document::TargetAxis::Y, PITCH),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let along = f64::from(MEMBER) * PITCH;
    let corner = SIDE / 2.0;
    let top = {
        let (_, ev) = session.landed_pair().expect("landed");
        let name = pncad::select::all_faces(ev, row)
            .into_iter()
            .find(|name| {
                let Some((member, own)) = pncad::select::member_entity(ev, row, name) else {
                    return false;
                };
                member == [MEMBER] && matches!(own.path[..], [RoleSeg::Cap(CapEnd::End, ..)])
            })
            .expect("the member's top");
        FaceSelection {
            name,
            node: row,
            body: MEMBER,
        }
    };
    // A member's corners are read in the member asked for.
    {
        let (doc, ev) = session.landed_pair().expect("landed");
        let (_, own) = pncad::select::member_entity(ev, row, &top.name).expect("a member's");
        let var = doc.output(row, 0).expect("an output");
        let round = pncad::select::boundary_corners(ev, var, &[MEMBER], &own).expect("read");
        assert_eq!(round.len(), 4, "{round:?}");
        for (_, at) in round.iter().flat_map(|edge| &edge.ends) {
            let off = [
                at.x.abs(),
                (at.y - along).abs(),
                at.z - MATING_HEIGHT[LEFT] + corner,
            ];
            assert!(off.iter().all(|off| (off - corner).abs() < 1e-9), "{at:?}");
        }
    }
    let target = upright_near(&session, row, MEMBER, [-corner, along - corner]);
    let mut scene = Scene {
        session,
        bodies,
        copies,
    };
    let axes = [scene.upright(RIGHT, SIDE), target];
    let planes = [scene.cap(RIGHT, CapEnd::Start), top.into()];
    let mut tool = scene.refused([(VarKind::Axis, false, axes), (VarKind::Plane, true, planes)]);
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds(), (vec![VarKind::Frame], 0));
    let foot = Point3::new(MATING_AT[RIGHT] - corner, -corner, 0.0);
    let foot = scene.stands().transform_point(foot);
    let member = [-corner, along - corner, MATING_HEIGHT[LEFT]];
    assert!(near(foot, member), "corner on corner: {foot:?}");
}

// ---- Reviewer rows (9796) ------------------------------------------

/// `tool` with one more mate of `kind` and any number of picks.
fn mated_by(scene: &Scene, tool: &mut PlacementEditor, kind: VarKind, picks: Vec<MatePick>) {
    tool.add_mate(kind);
    for pick in picks {
        assert!(tool.pick(scene.session.committed_doc(), pick).is_none());
    }
}

/// **Two frame mates that disagree are offered nothing**: `keep only
/// mate 1` says the first "already holds what mate 2 asks", and the
/// second here asks another height and another turn.
#[test]
fn rv_two_frame_mates_that_disagree_are_offered_nothing() {
    let mut scene = Scene::blocks(EVEN);
    let top = MATING_HEIGHT[LEFT];
    let [on, to] = scene.axes(EVEN);
    let mut tool = scene.editor();
    let point = scene.vertex(RIGHT, [0.02, 0.02, 0.0]);
    mated_by(
        &scene,
        &mut tool,
        VarKind::Frame,
        vec![
            on.clone(),
            point.clone(),
            to.clone(),
            scene.vertex(LEFT, [0.02, 0.02, top]),
        ],
    );
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    mated_by(
        &scene,
        &mut tool,
        VarKind::Frame,
        vec![on, point, to, scene.vertex(LEFT, [0.02, -0.02, 0.0])],
    );
    assert!(!scene.offered(&mut tool), "refused");
    overconstrained(&tool);
    let one = scene.session.way_out(&tool).one;
    assert_eq!(one, None, "{:?}", one.as_ref().map(OneMate::hover));
}

/// **Every agreeing pair of ends, senses, turn, offset and order is
/// offered the frame, and stands as the two ask; every contradicting
/// one is offered the frame with the plane mate turned**, which keeps
/// the copy the way round the axis mate stands it. Judged here from the geometry, not from the
/// module's own reading.
#[test]
fn rv_sweep_of_senses_turns_and_offsets_from_the_copys_start() {
    sweep(CapEnd::Start);
}

/// The same from its other end.
#[test]
fn rv_sweep_of_senses_turns_and_offsets_from_the_copys_end() {
    sweep(CapEnd::End);
}

fn sweep(end: CapEnd) {
    let mut wrong = Vec::new();
    {
        for onto in [CapEnd::Start, CapEnd::End] {
            for axis_flip in [false, true] {
                for plane_flip in [false, true] {
                    for (turned, gap) in [(0.0, -0.004), (0.7, 0.003), (-2.9, -0.002), (3.0, 0.0)] {
                        let said = format!(
                            "{end:?} on {onto:?} axis {axis_flip} plane {plane_flip} turn {turned} gap {gap}"
                        );
                        let mut scene = Scene::blocks(EVEN);
                        let mut tool = scene.editor();
                        let axes = scene.axes(EVEN);
                        scene.mated(&mut tool, VarKind::Axis, axis_flip, axes);
                        assert!(scene.offered(&mut tool));
                        if turned != 0.0 {
                            let coord = {
                                let (doc, ev) = scene.session.landed_pair().expect("landed");
                                tool.proposal(doc, ev, scene.session.tol())
                                    .expect("a bundle")
                                    .values
                                    .into_iter()
                                    .rfind(|row| row.coord.dimension() == Dimension::Angle)
                                    .expect("a turn")
                                    .coord
                            };
                            tool.type_value(
                                coord,
                                pncad::document::Formula::literal(turned, Dimension::Angle)
                                    .expect("an angle"),
                            );
                            assert!(scene.offered(&mut tool));
                        }
                        let before = scene.stands().linear;
                        let picks = [scene.cap(RIGHT, end), scene.cap(LEFT, onto)];
                        scene.mated(&mut tool, VarKind::Plane, plane_flip, picks);
                        if gap != 0.0 {
                            tool.set_offset(1, Some(len(gap)));
                        }
                        assert!(!scene.offered(&mut tool));
                        // The copy's end's outward normal, turned as the
                        // axis mate stands it, against the target's.
                        let sign = |end| if end == CapEnd::End { 1.0 } else { -1.0 };
                        let outward = sign(end) * before.c2.z;
                        let agrees = (outward * sign(onto) < 0.0) == plane_flip;
                        let one = scene.session.way_out(&tool).one;
                        let turns = one.as_ref().map(|one| one.turned.map(|t| (t.row, t.flip)));
                        if turns != Some((!agrees).then_some((1, !plane_flip))) {
                            wrong.push(format!("{said}: offered {one:?}"));
                            continue;
                        }
                        let Some(one) = one else { continue };
                        taken(&mut scene, &mut tool, &one);
                        let at = scene.stands();
                        let height = if end == CapEnd::End {
                            MATING_HEIGHT[RIGHT]
                        } else {
                            0.0
                        };
                        let c = SIDE / 2.0;
                        let foot =
                            at.transform_point(Point3::new(MATING_AT[RIGHT] - c, -c, height));
                        let face = if onto == CapEnd::End {
                            MATING_HEIGHT[LEFT]
                        } else {
                            0.0
                        };
                        let rests = face + sign(onto) * gap;
                        let turn =
                            (at.linear.c0 - before.c0).norm() + (at.linear.c1 - before.c1).norm();
                        if !near(foot, [-c, -c, rests]) || turn > 1e-9 {
                            wrong.push(format!("{said}: {foot:?} wants {rests}, turned {turn}"));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The block's profile node, rewritten as a `w` by `h` rectangle at
/// `origin`, its steps kept.
fn resized(scene: &mut Scene, body: usize, origin: [f64; 2], w: f64, h: f64) {
    let doc = scene.session.committed_doc();
    let [profile] = doc.upstream(scene.bodies[body])[..] else {
        panic!("an extrude reads one profile")
    };
    let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
        panic!("a profile")
    };
    let base = viewer::sketch::written_program(doc, program);
    let op = SessionOp::EditProfile {
        node: profile,
        ids: base.kept_in_place(),
        base,
        loops: vec![viewer::test_support::rectangle_loop(origin, w, h)],
    };
    let out = scene.session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    scene.session.pump();
}

/// Its spin, set to `turned`.
fn spun(scene: &mut Scene, tool: &mut PlacementEditor, turned: f64) {
    let coord = {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        tool.proposal(doc, ev, scene.session.tol())
            .expect("a bundle")
            .values
            .into_iter()
            .rfind(|row| row.coord.dimension() == Dimension::Angle)
            .expect("a turn")
            .coord
    };
    tool.type_value(
        coord,
        pncad::document::Formula::literal(turned, Dimension::Angle).expect("an angle"),
    );
    assert!(scene.offered(tool));
}

/// **Widening the target after the offer leaves the copy's turn**, as
/// the axis mate it replaced does. Answers the turn, in degrees, that
/// widening the target from 40 to 60 mm gives a copy that stood turned
/// by `turned`, without the offer and with it.
fn widened(turned: f64) -> [f64; 2] {
    [false, true].map(|take| {
        let mut scene = Scene::blocks(EVEN);
        let mut tool = scene.editor();
        let axes = scene.axes(EVEN);
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(scene.offered(&mut tool));
        if turned != 0.0 {
            spun(&mut scene, &mut tool, turned);
        }
        if take {
            let ends = scene.ends();
            scene.mated(&mut tool, VarKind::Plane, true, ends);
            assert!(!scene.offered(&mut tool));
            let one = scene.session.way_out(&tool).one.expect("offered");
            taken(&mut scene, &mut tool, &one);
        }
        let was = scene.stands().linear;
        resized(&mut scene, LEFT, [-SIDE / 2.0; 2], 0.06, SIDE);
        let is = scene.stands().linear;
        was.c0.cross(is.c0).z.atan2(was.c0.dot(is.c0)).to_degrees()
    })
}

#[test]
fn rv_widening_the_target_keeps_an_unturned_copys_turn() {
    let [without, with] = widened(0.0);
    assert!(
        (with - without).abs() < 1e-6,
        "without the offer {without} deg, with it {with} deg"
    );
}

#[test]
fn rv_widening_the_target_keeps_a_turned_copys_turn() {
    let mut off = Vec::new();
    for turned in [0.2, 0.3, 0.5, 0.7, 1.0, 1.2] {
        let [without, with] = widened(turned);
        if (with - without).abs() > 1e-6 {
            off.push((turned, without, with));
        }
    }
    assert!(off.is_empty(), "(turn, without, with): {off:?}");
}

/// **The rows are named by their numbers past a struck one**: an axis
/// mate, a direction mate struck out, and a plane mate.
#[test]
fn rv_the_rows_are_numbered_past_a_struck_one() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    let axes = scene.axes(EVEN);
    let ends = scene.ends();
    scene.mated(&mut tool, VarKind::Direction, true, ends.clone());
    assert!(scene.offered(&mut tool), "a mate lands");
    tool.strike(0, true);
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    assert!(!scene.offered(&mut tool));
    let one = scene.session.way_out(&tool).one.expect("offered");
    assert_eq!(one.label(), "replace mates 2 and 3 with one frame mate");
    // Neither has landed, so each row goes as it is struck.
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds().0, [VarKind::Frame]);
}

/// **The offset's variable goes on driving the copy** through the frame.
#[test]
fn rv_an_offset_reading_a_variable_still_drives() {
    for onto in [CapEnd::End, CapEnd::Start] {
        let mut scene = Scene::blocks(EVEN);
        let name = VarName::new("gap").expect("a name");
        let declared = scene.session.perform(SessionOp::DeclareVar {
            name: name.clone(),
            value: FreeVar::continuous(Dimension::Length, 0.003),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        scene.session.pump();
        let mut tool = scene.editor();
        let axes = scene.axes(EVEN);
        let end = if onto == CapEnd::End {
            CapEnd::Start
        } else {
            CapEnd::End
        };
        let ends = [scene.cap(RIGHT, end), scene.cap(LEFT, onto)];
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(scene.offered(&mut tool));
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        let by = viewer::placement::typed_offset(scene.session.committed_doc(), "gap")
            .expect("it parses");
        tool.set_offset(1, by);
        assert!(!scene.offered(&mut tool));
        let one = scene.session.way_out(&tool).one.expect("offered");
        taken(&mut scene, &mut tool, &one);
        let was = scene.stands().translation.z;
        let var = scene
            .session
            .committed_doc()
            .var_named(name.as_str())
            .expect("declared");
        let set = scene.session.perform(SessionOp::SetVariableText {
            var,
            text: "8 mm".to_owned(),
        });
        assert!(set.refusal.is_none(), "{:?}", set.refusal);
        scene.session.pump();
        let moved = scene.stands().translation.z - was;
        let wants = if onto == CapEnd::End { 0.005 } else { -0.005 };
        assert!((moved - wants).abs() < 1e-9, "{onto:?}: moved {moved}");
    }
}

/// **The kept row is the one that holds the other, whichever came
/// first**, and so where the other asks for that direction the other way
/// round: it adds nothing that the kept one does not already fix.
#[test]
fn rv_keep_only_is_the_row_that_implies_the_other() {
    use VarKind::{Axis, Direction, Plane};
    let offered = |mates: &dyn Fn(&Scene) -> [Asked; 2]| {
        let mut scene = Scene::blocks(EVEN);
        let mates = mates(&scene);
        let tool = scene.refused(mates);
        scene.session.way_out(&tool).one.map(|one| one.says)
    };
    let said = [
        offered(&|s| [(Axis, false, s.axes(EVEN)), (Direction, true, s.ends())]),
        offered(&|s| [(Direction, true, s.ends()), (Axis, false, s.axes(EVEN))]),
        offered(&|s| [(Plane, true, s.ends()), (Direction, true, s.ends())]),
        offered(&|s| [(Direction, true, s.ends()), (Plane, true, s.ends())]),
        offered(&|s| [(Axis, false, s.axes(EVEN)), (Direction, false, s.ends())]),
        offered(&|s| [(Direction, false, s.ends()), (Axis, false, s.axes(EVEN))]),
    ];
    assert_eq!(
        said,
        [
            Some(Says::Row(0)),
            Some(Says::Row(1)),
            Some(Says::Row(0)),
            Some(Says::Row(1)),
            Some(Says::Row(0)),
            Some(Says::Row(1)),
        ]
    );
}

/// **A frame mate finished beside a landed one that disagrees is not
/// said to hold it**: the first row waits for a pick while the second
/// lands, then is finished.
#[test]
fn rv_a_frame_finished_over_a_landed_one_is_not_said_to_hold_it() {
    let mut scene = Scene::blocks(EVEN);
    let top = MATING_HEIGHT[LEFT];
    let [on, to] = scene.axes(EVEN);
    let point = scene.vertex(RIGHT, [0.02, 0.02, 0.0]);
    let mut tool = scene.editor();
    mated_by(
        &scene,
        &mut tool,
        VarKind::Frame,
        vec![on.clone(), point.clone(), to.clone()],
    );
    assert!(!scene.offered(&mut tool), "incomplete");
    mated_by(
        &scene,
        &mut tool,
        VarKind::Frame,
        vec![on, point, to, scene.vertex(LEFT, [0.02, 0.02, top])],
    );
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    let was = scene.stands();
    tool.focus(0);
    let other = scene.vertex(LEFT, [0.02, -0.02, 0.0]);
    assert!(tool.pick(scene.session.committed_doc(), other).is_none());
    assert!(!scene.offered(&mut tool), "refused");
    overconstrained(&tool);
    let Some(one) = scene.session.way_out(&tool).one else {
        return;
    };
    let (label, hover) = (one.label(), one.hover());
    taken(&mut scene, &mut tool, &one);
    let moved = (scene.stands().translation - was.translation).norm();
    panic!("offered {label:?}, saying {hover:?}; pressed, the copy moved {moved} m");
}

/// **A target in a space of its own**: the left copy moved into its own
/// space, the right copy placed there and mated to it.
#[test]
fn rv_a_target_in_another_space_is_offered_the_frame() {
    let mut scene = Scene::blocks(EVEN);
    let out = scene.session.perform(SessionOp::IntoOwnSpace {
        placement: scene.copies[LEFT],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    scene.session.pump();
    let space = scene
        .session
        .committed_doc()
        .node_space(scene.copies[LEFT])
        .expect("a space");
    let mut tool = scene.editor();
    tool.set_target(viewer::session::PlaceTarget::space(space));
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    let axes = scene.axes(EVEN);
    let ends = scene.ends();
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    spun(&mut scene, &mut tool, 0.4);
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    assert!(!scene.offered(&mut tool), "refused");
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    let foot = scene
        .stands()
        .transform_point(Point3::new(MATING_AT[RIGHT] - 0.02, -0.02, 0.0));
    assert!(near(foot, [-0.02, -0.02, MATING_HEIGHT[LEFT]]), "{foot:?}");
}

/// **A slide the person drives by a variable is not dropped unsaid**:
/// where the offer takes it, the draft said so before the press.
#[test]
fn rv_a_driven_slide_is_said_dropped_before_the_offer() {
    let mut scene = Scene::blocks(EVEN);
    let declared = scene.session.perform(SessionOp::DeclareVar {
        name: VarName::new("lift").expect("a name"),
        value: FreeVar::continuous(Dimension::Length, 0.05),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    scene.session.pump();
    let mut tool = scene.editor();
    let axes = scene.axes(EVEN);
    let ends = scene.ends();
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    assert!(scene.offered(&mut tool));
    let rows = |scene: &Scene, tool: &PlacementEditor| {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        tool.proposal(doc, ev, scene.session.tol())
            .expect("a bundle")
    };
    let coord = rows(&scene, &tool)
        .values
        .into_iter()
        .find(|row| row.coord.dimension() == Dimension::Length)
        .expect("a slide")
        .coord;
    let by = typed_value(scene.session.committed_doc(), coord.clone(), "lift")
        .unwrap_or_else(|error| panic!("{error}"));
    tool.type_value(coord, by);
    assert!(scene.offered(&mut tool));
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    assert!(!scene.offered(&mut tool));
    let dropped = rows(&scene, &tool).dropped.len();
    let one = scene.session.way_out(&tool).one;
    if let Some(one) = one {
        taken(&mut scene, &mut tool, &one);
        assert_eq!(scene.holds(), (vec![VarKind::Frame], 0), "the slide went");
        assert_eq!(dropped, 1, "and its loss was said before the press");
    }
}

/// **Small bodies, and bodies far from the origin.** A corner's own
/// rounding turns the frame through it: by about `1e-14` for these
/// blocks at 5 m, which over the session box is `1e-11` m. A tolerance
/// finer than that cannot tell that the copy keeps its turn, and no
/// frame is offered there, so the far blocks are asked of the others.
#[test]
fn rv_small_and_far_bodies_are_offered_the_frame() {
    let tol = Tol::witness();
    let near = [(1e-3, 0.0), (1e-2, 0.0)];
    let far = [(1.0, 5.0), (1.0, 100.0), (1e-2, 5.0)];
    let told = tol.eps() >= 1e-9;
    for (scale, at) in near.into_iter().chain(far.into_iter().filter(|_| told)) {
        let side = SIDE * scale;
        let heights = [0.02 * scale, 0.03 * scale];
        let centres = [at, at + 2.0 * side];
        let mut doc = pncad::document::Doc::empty_derived("rv-scale", tol);
        let (mut bodies, mut copies) = ([RecipeNodeId::WORLD; 2], [RecipeNodeId::WORLD; 2]);
        for i in 0..2 {
            let (with, profile) =
                viewer::test_support::inserted(&doc, block_section([centres[i], 0.0], side), tol);
            let (with, body) = viewer::test_support::inserted(
                &with,
                pncad::document::Node::Extrude {
                    profile: profile.into(),
                    distance: len(heights[i]),
                },
                tol,
            );
            let (with, copy) = viewer::test_support::placed(&with, body, tol);
            (doc, bodies[i], copies[i]) = (with, body, copy);
        }
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut scene = Scene {
            session,
            bodies,
            copies,
        };
        let c = side / 2.0;
        let axes = [
            upright_near(&scene.session, bodies[RIGHT], 0, [centres[RIGHT] - c, -c]),
            upright_near(&scene.session, bodies[LEFT], 0, [centres[LEFT] - c, -c]),
        ]
        .map(|pick| match pick {
            MatePick::Edge(edge) => {
                let copy = copies[usize::from(edge.node == bodies[RIGHT])];
                MatePick::Edge(EdgeSelection { node: copy, ..edge })
            }
            other => other,
        });
        let ends = scene.ends();
        let mut tool = scene.editor();
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(
            scene.offered(&mut tool),
            "scale {scale} at {at}: {:?}",
            tool.pending()
        );
        spun(&mut scene, &mut tool, 0.3);
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        assert!(!scene.offered(&mut tool));
        let one = scene.session.way_out(&tool).one;
        assert!(one.is_some(), "scale {scale} at {at}: offered");
        taken(&mut scene, &mut tool, &one.expect("offered"));
        let foot = scene
            .stands()
            .transform_point(Point3::new(centres[RIGHT] - c, -c, 0.0));
        let off = (foot - Point3::new(centres[LEFT] - c, -c, heights[LEFT])).norm();
        assert!(off < 1e-9, "scale {scale} at {at}: {off}");
    }
}

/// **What asking for the offer costs**, and that a drag of an upstream
/// value asks for it again at every landing.
#[test]
fn rv_what_the_offer_costs() {
    let mut scene = Scene::blocks(EVEN);
    // A document with more in it than the pair.
    for i in 0..4 {
        let doc = scene.session.committed_doc().clone();
        let tol = scene.session.tol();
        let (doc, copy) = viewer::test_support::placed(&doc, scene.bodies[i % 2], tol);
        let _ = copy;
        scene.session = DocSession::inline(doc, tol);
        scene.session.pump();
    }
    let axes = scene.axes(EVEN);
    let ends = scene.ends();
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    assert!(scene.offered(&mut tool));
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    let time = |f: &mut dyn FnMut()| {
        let at = std::time::Instant::now();
        f();
        at.elapsed()
    };
    let refusal = time(&mut || assert!(!scene.offered(&mut tool)));
    let first = time(&mut || assert!(scene.session.way_out(&tool).one.is_some()));
    let again = time(&mut || assert!(scene.session.way_out(&tool).one.is_some()));
    eprintln!("refusal {refusal:?}, the offer {first:?}, asked again {again:?}");
    // The target's height dragged with the draft held.
    let slot = pncad::document::SlotId::Distance;
    let node = scene.bodies[LEFT];
    let begun = scene
        .session
        .perform(SessionOp::BeginGesture { node, slot });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let mut said = Vec::new();
    for step in 1..=2 {
        let value = MATING_HEIGHT[LEFT] + 0.001 * f64::from(step);
        let out = scene
            .session
            .perform(SessionOp::PreviewGesture { node, slot, value });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let run = time(&mut || {
            scene.session.pump();
        });
        let mut one = None;
        let ask = time(&mut || one = scene.session.way_out(&tool).one);
        eprintln!(
            "drag {step}: run {run:?}, asking {ask:?}, offered {}",
            one.is_some()
        );
        said.push(one.is_some());
    }
    assert!(
        said.iter().all(|&one| one),
        "the button stays through a drag: {said:?}"
    );
}

/// **A frame written at a turn still shows its offset and its turn**:
/// the row the offer leaves is one a person can read and edit.
#[test]
fn rv_a_turned_frames_row_shows_its_offset_and_its_turn() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    let axes = scene.axes(EVEN);
    let ends = scene.ends();
    scene.mated(&mut tool, VarKind::Axis, false, axes);
    assert!(scene.offered(&mut tool));
    spun(&mut scene, &mut tool, 0.3);
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    tool.set_offset(1, Some(len(0.003)));
    assert!(!scene.offered(&mut tool));
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    let editor = scene.editor();
    let offset = editor.rows()[0]
        .offset()
        .and_then(pncad::document::Formula::literal_value);
    assert_eq!(offset, Some(0.003));
    let said = editor.seats(
        0,
        pncad::document::Speaker::of(scene.session.committed_doc()),
    );
    let said = format!("{said:?}");
    assert!(
        said.contains("turn") || said.contains("spun") || said.contains("deg"),
        "the turn is said: {said}"
    );
}

/// **A mirrored body's copy**: the image of the right block across its
/// own top, placed, is offered the frame as the block is.
#[test]
fn rv_a_mirrored_copy_is_offered_the_frame() {
    let tol = Tol::witness();
    let block = |at| block_section(at, SIDE);
    let (doc, bodies, copies) = two_mating_bodies([&block, &block], tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let plane = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: bodies[RIGHT],
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                bodies[RIGHT],
                CapEnd::End,
            )],
        },
        node: bodies[RIGHT],
        body: 0,
    };
    let out = session.perform(SessionOp::AddMirror {
        body: bodies[RIGHT].into(),
        plane: viewer::session::ToolPlane::Face(plane),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc().clone();
    let image = out
        .minted
        .iter()
        .copied()
        .find(|&n| matches!(doc.node(n), Some(pncad::document::Node::Mirror { .. })))
        .expect("the image");
    let (doc, copy) = viewer::test_support::placed(&doc, image, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let (c, height) = (SIDE / 2.0, MATING_HEIGHT[RIGHT]);
    let edge = upright_near(&session, image, 0, [MATING_AT[RIGHT] - c, -c]);
    let MatePick::Edge(edge) = edge else {
        panic!("an edge")
    };
    let end = {
        let (_, ev) = session.landed_pair().expect("landed");
        pncad::select::all_faces(ev, image)
            .into_iter()
            .find(|name| {
                pncad::select::face_frame(ev, image, name)
                    .is_ok_and(|at| (at.origin.z - height).abs() < 1e-9 && at.axis.z.abs() > 0.5)
            })
            .expect("the image's bottom")
    };
    let mut scene = Scene {
        session,
        bodies,
        copies: [copies[LEFT], copy],
    };
    let up = |scene: &Scene, node, name: &StableName| {
        let (_, ev) = scene.session.landed_pair().expect("landed");
        pncad::select::edge_frame(ev, node, name)
            .expect("an edge")
            .axis
            .z
    };
    let target = scene.upright(LEFT, SIDE);
    let MatePick::Edge(to) = &target else {
        panic!("an edge")
    };
    let flip = up(&scene, image, &edge.name) * up(&scene, bodies[LEFT], &to.name) < 0.0;
    let axes = [EdgeSelection { node: copy, ..edge }.into(), target.clone()];
    let ends = [
        FaceSelection {
            name: end,
            node: copy,
            body: 0,
        }
        .into(),
        scene.cap(LEFT, CapEnd::End),
    ];
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, flip, axes);
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    spun(&mut scene, &mut tool, 0.3);
    scene.mated(&mut tool, VarKind::Plane, true, ends);
    assert!(!scene.offered(&mut tool), "refused");
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    let foot = scene
        .stands()
        .transform_point(Point3::new(MATING_AT[RIGHT] - c, -c, height));
    assert!(near(foot, [-c, -c, MATING_HEIGHT[LEFT]]), "{foot:?}");
}

/// **The turn the hover says is the turn the copy has**: what the panel's
/// own spin row reads before the press.
#[test]
fn rv2_the_hover_says_the_turn_the_copy_has() {
    let mut wrong = Vec::new();
    for degrees in [30.0_f64, 45.0, 70.0, 120.0, 180.0, -30.0, -120.0] {
        let mut scene = Scene::blocks(EVEN);
        let mut tool = scene.editor();
        let axes = scene.axes(EVEN);
        let ends = scene.ends();
        scene.mated(&mut tool, VarKind::Axis, false, axes);
        assert!(scene.offered(&mut tool));
        spun(&mut scene, &mut tool, degrees.to_radians());
        let c0 = scene.stands().linear.c0;
        let stands = c0.y.atan2(c0.x).to_degrees();
        scene.mated(&mut tool, VarKind::Plane, true, ends);
        assert!(!scene.offered(&mut tool));
        let one = scene.session.way_out(&tool).one.expect("offered");
        let hover = one.hover();
        let said = format!("the turn it has now, {degrees}°");
        if !hover.contains(&said) {
            wrong.push(format!("spin {degrees}° (turned {stands:.1}°): {hover}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A tube on one whose end is chamfered, picked by its outer wall**,
/// which stops short of the end: the end's own rim, at another radius,
/// has its seam the same way off the axis, and is the corner taken.
#[test]
fn a_chamfered_end_picked_by_its_wall_is_offered_the_frame() {
    use pncad::document::{Doc, Operand};
    use viewer::test_support::{inserted, placed_read};
    let tol = Tol::witness();
    let [_, outer] = TUBE_RADII;
    let mut doc = Doc::empty_derived("chamfered-tubes", tol);
    let mut bodies = [RecipeNodeId::WORLD; 2];
    let mut copies = bodies;
    let round = |session: &DocSession, node: RecipeNodeId, at: f64, of: Vec<StableName>| {
        let (doc, ev) = session.landed_pair().expect("landed");
        let var = doc.output(node, 0).expect("an output");
        of.into_iter()
            .filter(|name| {
                pncad::select::boundary_corners(ev, var, &[], name).is_ok_and(|edges| {
                    let mut ends = edges.iter().flat_map(|edge| &edge.ends);
                    ends.all(|(_, p)| ((p.x - at).hypot(p.y) - outer).abs() < 1e-9)
                })
            })
            .collect::<Vec<_>>()
    };
    for body in [LEFT, RIGHT] {
        let at = MATING_AT[body];
        let (with, profile) = inserted(&doc, tube_section([at, 0.0]), tol);
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: len(MATING_HEIGHT[body]),
        };
        let (with, tube) = inserted(&with, extrude, tol);
        if body == RIGHT {
            let (with, copy) = placed_read(&with, Operand::output(tube, 0), tol);
            (doc, bodies[body], copies[body]) = (with, tube, copy);
            continue;
        }
        let mut session = DocSession::inline(with.clone(), tol);
        session.pump();
        let (_, ev) = session.landed_pair().expect("landed");
        let rims = pncad::select::all_edges(ev, tube)
            .into_iter()
            .filter(|name| {
                pncad::select::edge_carrier_kind(ev, tube, name)
                    .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
                    && pncad::select::edge_frame(ev, tube, name).is_ok_and(|at| at.origin.z > 0.01)
            })
            .collect();
        let rims = round(&session, tube, at, rims);
        assert_eq!(rims.len(), 2, "the top outer rim, two arcs");
        let (with, cut) = inserted(&with, Node::chamfer(tube, len(0.0005), rims), tol);
        let (with, copy) = placed_read(&with, Operand::output(cut, 0), tol);
        (doc, bodies[body], copies[body]) = (with, cut, copy);
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let scene = Scene {
        session,
        bodies,
        copies,
    };
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let walls = |body: usize| {
        let node = scene.bodies[body];
        let cylinders = pncad::select::all_faces(ev, node)
            .into_iter()
            .filter(|name| {
                pncad::select::face_carrier_kind(ev, node, name)
                    .is_ok_and(|kind| kind == pncad::geom::SurfaceKind::Cylinder)
            })
            .collect();
        scene.face(
            body,
            round(&scene.session, node, MATING_AT[body], cylinders).remove(0),
        )
    };
    let end = |body: usize, up: bool| {
        let node = scene.bodies[body];
        let name = pncad::select::all_faces(ev, node)
            .into_iter()
            .find(|name| {
                pncad::select::face_carrier_kind(ev, node, name)
                    .is_ok_and(|kind| kind == pncad::geom::SurfaceKind::Plane)
                    && pncad::select::face_frame(ev, node, name)
                        .is_ok_and(|at| (at.origin.z > 0.01) == up)
            })
            .expect("a flat end");
        scene.face(body, name)
    };
    let axes = [walls(RIGHT), walls(LEFT)];
    let ends = [end(RIGHT, false), end(LEFT, true)];
    let mut scene = scene;
    let mut tool = scene.refused([(VarKind::Axis, false, axes), (VarKind::Plane, true, ends)]);
    let one = scene.session.way_out(&tool).one.expect("offered");
    taken(&mut scene, &mut tool, &one);
    let foot = scene
        .stands()
        .transform_point(Point3::new(MATING_AT[RIGHT], 0.0, 0.0));
    assert!(near(foot, [0.0, 0.0, MATING_HEIGHT[LEFT]]), "{foot:?}");
}

/// A pick with the way it faces in its body's own axes.
type Faces = (MatePick, f64);

impl Scene {
    /// A cap of `body`, facing out of it.
    fn facing(&self, body: usize, end: CapEnd) -> Faces {
        let out = if end == CapEnd::End { 1.0 } else { -1.0 };
        (self.cap(body, end), out)
    }

    /// The upright edge of `body`, as it runs.
    fn running(&self, body: usize) -> Faces {
        let pick = self.upright(body, SIDE);
        let (_, ev) = self.session.landed_pair().expect("landed");
        let MatePick::Edge(edge) = &pick else {
            panic!("an edge: {pick:?}")
        };
        let run = pncad::select::edge_frame(ev, self.bodies[body], &edge.name)
            .expect("a straight edge")
            .axis
            .z;
        (pick, run)
    }

    /// `tool` with a mate of `kind` added and picked in the order given,
    /// its sense left as it opens; the sense its row then shows.
    fn opened(&self, tool: &mut PlacementEditor, kind: VarKind, picks: Vec<MatePick>) -> bool {
        mated_by(self, tool, kind, picks);
        let landed = self.session.placement_proposal(tool).expect("landed");
        let proposal = (*landed.proposed).as_ref().expect("a bundle");
        tool.open_senses(proposal);
        tool.rows().last().expect("the row").flip()
    }

    /// Which way the right copy's own up runs in the target.
    fn up(&self) -> f64 {
        self.stands().linear.c2.z
    }
}

/// **A new mate opens in the sense that agrees with the mate before it**:
/// over every pair of kinds that fix the way the copy faces, either sense
/// of the first, each end of the copy, and either side picked first. What
/// agrees is read here off where the first mate stands the copy.
///
/// *Red if* a new row takes its kind's own sense whatever stands before
/// it: half the rows then open `flip` the wrong way round.
fn opens_the_way_round_it_stands_the_copy(first: VarKind) {
    use VarKind::{Axis, Direction, Plane};
    let mut wrong = Vec::new();
    let mut turned = [0, 0];
    {
        for first_flip in [false, true] {
            let mut scene = Scene::blocks(EVEN);
            let mut landed = scene.editor();
            let picks = if first == Axis {
                scene.axes(EVEN)
            } else {
                scene.ends()
            };
            scene.mated(&mut landed, first, first_flip, picks);
            assert!(scene.offered(&mut landed), "{first} {first_flip} lands");
            let up = scene.up();
            for second in [Axis, Plane, Direction] {
                for end in [CapEnd::Start, CapEnd::End] {
                    for to_first in [false, true] {
                        let (on, to) = if second == Axis {
                            (scene.running(RIGHT), scene.running(LEFT))
                        } else {
                            (scene.facing(RIGHT, end), scene.facing(LEFT, CapEnd::End))
                        };
                        let agrees = on.1 * up * to.1 < 0.0;
                        let mut picks = vec![on.0, to.0];
                        if to_first {
                            picks.reverse();
                        }
                        let mut tool = landed.clone();
                        let opens = scene.opened(&mut tool, second, picks);
                        turned[usize::from(agrees)] += 1;
                        if opens != agrees {
                            wrong.push(format!(
                                "{second} on {end:?} (target first: {to_first}) after {first} \
                                 flip {first_flip}: opens {opens}"
                            ));
                        }
                        assert!(!scene.offered(&mut tool), "two directions never land");
                        assert_eq!(scene.session.way_out(&tool).opposite, None);
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(
        turned.iter().all(|&n| n >= 4),
        "both ways round: {turned:?}"
    );
}

#[test]
fn a_new_mate_opens_the_way_round_an_axis_mate_stands_the_copy() {
    opens_the_way_round_it_stands_the_copy(VarKind::Axis);
}

#[test]
fn a_new_mate_opens_the_way_round_a_plane_mate_stands_the_copy() {
    opens_the_way_round_it_stands_the_copy(VarKind::Plane);
}

#[test]
fn a_new_mate_opens_the_way_round_a_direction_mate_stands_the_copy() {
    opens_the_way_round_it_stands_the_copy(VarKind::Direction);
}

/// **Where nothing fixes the way the copy faces, a mate opens in its
/// kind's own sense**: the first of all, and one beside a point.
///
/// *Red if* a plane opens `flush` beside any mate, or a point is read as
/// fixing a direction.
#[test]
fn a_mate_nothing_before_it_turns_opens_as_its_kind_does() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    let ends = scene.ends().to_vec();
    assert!(scene.opened(&mut tool, VarKind::Plane, ends.clone()));

    let mut tool = scene.editor();
    let point = [
        scene.vertex(RIGHT, [0.02, 0.02, 0.0]),
        scene.vertex(LEFT, [0.02, 0.02, MATING_HEIGHT[LEFT]]),
    ];
    scene.mated(&mut tool, VarKind::Point, false, point);
    assert!(scene.offered(&mut tool));
    assert!(scene.opened(&mut tool, VarKind::Plane, ends), "opposed");
}

/// **A mate the first says nothing of opens in its kind's own sense**:
/// faces along the axis the first mates.
///
/// *Red if* a plane opens `flush` beside any axis mate.
#[test]
fn a_mate_across_the_first_opens_as_its_kind_does() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, true, scene.axes(EVEN));
    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    let walls = vec![scene.wall(RIGHT), scene.wall(LEFT)];
    assert!(
        scene.opened(&mut tool, VarKind::Plane, walls),
        "faces along the axis"
    );
}

/// **A sense the person chose stands, and one that opened follows its
/// picks and outlives the mate it followed.**
///
/// *Red if* the sense is worked out again over a chosen one, kept when
/// the row is picked onto the other end, or dropped with the first mate:
/// removing that one would turn the copy over.
#[test]
fn a_chosen_sense_stands_and_an_opened_one_follows_its_picks() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, false, scene.axes(EVEN));
    assert!(scene.offered(&mut tool));
    let tops = vec![scene.cap(RIGHT, CapEnd::End), scene.cap(LEFT, CapEnd::End)];
    let level = scene.opened(&mut tool, VarKind::Plane, tops.clone());
    let again = scene.opened(&mut tool.clone(), VarKind::Plane, scene.ends().to_vec());
    assert_ne!(level, again, "the copy's two ends face two ways");

    let mut chosen = scene.editor();
    mated_by(&scene, &mut chosen, VarKind::Plane, tops);
    chosen.set_sense(1, !level);
    let proposal = scene.session.placement_proposal(&chosen).expect("landed");
    chosen.open_senses((*proposal.proposed).as_ref().expect("a bundle"));
    assert_eq!(chosen.rows()[1].flip(), !level, "the person's own");

    // Picked onto the copy's other end, the row follows.
    let mut picked = tool.clone();
    picked.focus(1);
    picked.pick(
        scene.session.committed_doc(),
        scene.cap(RIGHT, CapEnd::Start),
    );
    let proposal = scene.session.placement_proposal(&picked).expect("landed");
    picked.open_senses((*proposal.proposed).as_ref().expect("a bundle"));
    assert_eq!(picked.rows()[1].flip(), again);

    tool.strike(0, true);
    assert!(
        scene.offered(&mut tool),
        "the plane alone: {:?}",
        tool.pending()
    );
    assert_eq!(scene.editor().rows()[0].flip(), level);
    assert!(scene.up() > 0.0, "the copy is not turned over");
}

/// **Two mates that ask the copy to face opposite ways are said to, and
/// one press lands the way out**; two that ask the same twice are left
/// to the kernel's words.
///
/// *Red if* the contradiction is not told apart (`opposite` is `None`),
/// the press leaves the draft refused, or the frame it writes stands the
/// copy the way the later mate asked.
#[test]
fn a_contradiction_is_said_and_one_press_lands_the_way_out() {
    let mut scene = Scene::blocks(EVEN);
    let tops = [scene.cap(RIGHT, CapEnd::End), scene.cap(LEFT, CapEnd::End)];
    let axes = scene.axes(EVEN);
    let mut tool = scene.refused([
        (VarKind::Axis, false, axes.clone()),
        (VarKind::Plane, true, tops),
    ]);
    let up = scene.up();
    let way = scene.session.way_out(&tool);
    assert_eq!(
        way.opposite.expect("told apart").to_string(),
        "mates 1 and 2 ask the copy to face opposite ways, so nowhere it stands holds both. As \
         flush, mate 2 asks it to face the way mate 1 does"
    );
    let one = way.one.expect("offered");
    assert_eq!(
        one.label(),
        "replace mates 1 and 2 with one frame mate, mate 2 flush"
    );
    taken(&mut scene, &mut tool, &one);
    assert_eq!(scene.holds(), (vec![VarKind::Frame], 0));
    assert!((scene.up() - up).abs() < 1e-9, "the way mate 1 stands it");
    let top = scene.stands().transform_point(Point3::new(
        MATING_AT[RIGHT] - 0.02,
        -0.02,
        MATING_HEIGHT[RIGHT],
    ));
    assert!(near(top, [-0.02, -0.02, MATING_HEIGHT[LEFT]]), "{top:?}");

    // One of the two alone, where the other then says nothing more.
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.refused([
        (VarKind::Axis, false, axes),
        (VarKind::Direction, false, scene.ends()),
    ]);
    let way = scene.session.way_out(&tool);
    assert!(way.opposite.is_some());
    let one = way.one.expect("offered");
    assert_eq!(one.label(), "keep only mate 1");
    assert_eq!(
        one.hover(),
        "mate 2 asks the copy to face the other way: removes mate 2"
    );
    // Mate 1 is what the document holds, so nothing is left to land.
    one.put(scene.session.committed_doc(), &mut tool);
    assert!(!scene.offered(&mut tool));
    assert!(tool.pending().is_none(), "{:?}", tool.pending());
    assert_eq!(tool.rows().len(), 1);
    assert_eq!(scene.holds().0, [VarKind::Axis]);
}

/// **Two mates that ask the same direction twice are no contradiction**.
///
/// *Red if* every pair refused is said to face opposite ways.
#[test]
fn two_mates_that_agree_are_not_said_to_contradict() {
    let mut scene = Scene::blocks(EVEN);
    let walls = [scene.wall(RIGHT), scene.wall(LEFT)];
    let tool = scene.refused([
        (VarKind::Plane, true, walls.clone()),
        (VarKind::Direction, true, walls),
    ]);
    assert_eq!(scene.session.way_out(&tool).opposite, None);
}

/// **A contradiction no one press lands says the step that does**: with
/// the copy's turn driven by hand no frame may replace the pair.
///
/// *Red if* the sentence stops at the contradiction with no button under
/// it.
#[test]
fn a_contradiction_with_no_button_says_what_to_remove() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, false, scene.axes(EVEN));
    assert!(scene.offered(&mut tool));
    spun(&mut scene, &mut tool, 0.3);
    let coord = {
        let (doc, ev) = scene.session.landed_pair().expect("landed");
        let bundle = tool
            .proposal(doc, ev, scene.session.tol())
            .expect("a bundle");
        bundle
            .values
            .into_iter()
            .find(|row| row.coord.dimension() == Dimension::Angle)
            .expect("a turn")
            .coord
    };
    let tops = [scene.cap(RIGHT, CapEnd::End), scene.cap(LEFT, CapEnd::End)];
    scene.mated(&mut tool, VarKind::Plane, true, tops);
    tool.type_value(
        coord,
        pncad::document::Formula::literal(0.5, Dimension::Angle).expect("an angle"),
    );
    assert!(!scene.offered(&mut tool));
    let way = scene.session.way_out(&tool);
    assert_eq!(way.one, None);
    assert_eq!(
        way.opposite.expect("told apart").to_string(),
        "mates 1 and 2 ask the copy to face opposite ways, so nowhere it stands holds both. \
         Remove one of them. As flush, mate 2 asks it to face the way mate 1 does"
    );
}

// ---- Reviewer rows (10093) ------------------------------------------

/// **The sense a contradiction names is one that agrees**: with the row
/// it names read as it says, the two no longer ask opposite ways. Swept
/// over a direction mate along each axis of a frame mate, either first.
#[test]
fn rv_the_sense_named_is_one_that_agrees() {
    let mut wrong = Vec::new();
    let mut told = 0;
    for frame_first in [false, true] {
        for along in ["the frame's x", "the frame's z"] {
            for flip in [false, true] {
                let mut scene = Scene::blocks(EVEN);
                let [on, to] = scene.axes(EVEN);
                let top = MATING_HEIGHT[LEFT];
                let frame = vec![
                    on,
                    scene.vertex(RIGHT, [0.02, -0.02, 0.0]),
                    to,
                    scene.vertex(LEFT, [0.02, -0.02, top]),
                ];
                let direction = if along == "the frame's z" {
                    scene.ends().to_vec()
                } else {
                    vec![
                        rv_wall_along_x(&scene, RIGHT),
                        rv_wall_along_x(&scene, LEFT),
                    ]
                };
                let mut tool = scene.editor();
                let mates = [(VarKind::Frame, frame), (VarKind::Direction, direction)];
                let order = if frame_first { [0, 1] } else { [1, 0] };
                for (nth, at) in order.into_iter().enumerate() {
                    let (kind, picks) = mates[at].clone();
                    mated_by(&scene, &mut tool, kind, picks);
                    let sense = kind == VarKind::Direction && flip;
                    tool.set_sense(nth, sense);
                    assert_eq!(scene.offered(&mut tool), nth == 0, "{:?}", tool.pending());
                }
                let Some(opposite) = scene.session.way_out(&tool).opposite else {
                    continue;
                };
                told += 1;
                let mut turned = tool.clone();
                let Some(named) = opposite.turned else {
                    continue;
                };
                turned.set_sense(named.row, named.flip);
                assert!(!scene.offered(&mut turned));
                if let Some(still) = scene.session.way_out(&turned).opposite {
                    wrong.push(format!(
                        "{along}, frame first {frame_first}: said {:?}; so turned: {:?}",
                        opposite.to_string(),
                        still.to_string()
                    ));
                }
            }
        }
    }
    assert!(told > 0, "some pair contradicts");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The wall of `body` facing its own `+x`.
fn rv_wall_along_x(scene: &Scene, body: usize) -> MatePick {
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let node = scene.bodies[body];
    let name = pncad::select::all_faces(ev, node)
        .into_iter()
        .find(|name| pncad::select::face_frame(ev, node, name).is_ok_and(|pose| pose.axis.x > 0.5))
        .expect("a wall facing +x");
    scene.face(body, name)
}

/// **A mate that replaces a landed one leaves the copy the way round it
/// stands**, and a row given another kind opens as that kind does.
///
/// *Red if* a landed mate struck out is not asked which way the copy
/// stands: the plane mate opens `opposed` and turns the copy over; or if
/// a row keeps the sense it opened in under its last kind.
#[test]
fn a_mate_in_place_of_a_landed_one_turns_no_copy_over() {
    let mut scene = Scene::blocks(EVEN);
    let mut tool = scene.editor();
    scene.mated(&mut tool, VarKind::Axis, false, scene.axes(EVEN));
    assert!(scene.offered(&mut tool));
    assert!(scene.up() > 0.0, "the premise");
    let mut tool = scene.editor();
    tool.strike(0, true);
    let tops = vec![scene.cap(RIGHT, CapEnd::End), scene.cap(LEFT, CapEnd::End)];
    assert!(!scene.opened(&mut tool, VarKind::Plane, tops), "flush");

    let mut other = tool.clone();
    other.choose_kind(1, VarKind::Axis, scene.session.landed_pair());
    other.choose_kind(1, VarKind::Plane, scene.session.landed_pair());
    assert!(
        other.rows()[1].flip(),
        "the kind's own, until it is read again"
    );

    assert!(scene.offered(&mut tool), "{:?}", tool.pending());
    assert_eq!(scene.holds().0, [VarKind::Plane]);
    assert!(scene.up() > 0.0, "the copy is not turned over");
}
