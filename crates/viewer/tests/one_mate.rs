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
    AuthoredNode, Dimension, EditError, FreeVar, MateFault, RecipeNodeId, VarKind, VarName,
};
use pncad::geom_core::Tol;
use pncad::geom_core::linalg::{Affine3, Point3};
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::one_mate::{OneMate, Says};
use viewer::placement::{MatePick, PlacementEditor, ValueFrom, typed_value};
use viewer::session::{
    DocSession, EdgeSelection, FaceSelection, Refusal, SessionOp, VertexSelection,
};
use viewer::test_support::{MATING_AT, MATING_HEIGHT, block_section, len, two_mating_bodies};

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
                path: vec![RoleSeg::Cap(end)],
            },
        )
    }

    /// A side wall that is a plane.
    fn wall(&self, body: usize) -> MatePick {
        let (_, ev) = self.session.landed_pair().expect("landed");
        let name = pncad::select::all_faces(ev, self.bodies[body])
            .into_iter()
            .find(|name| {
                !matches!(name.path[..], [RoleSeg::Cap(_)])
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
            .one_mate(&tool)
            .unwrap_or_else(|| panic!("{said}: one mate is offered"));
        assert!(matches!(one.says, Says::Frame(_)), "{said}: {one:?}");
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
    let one = scene.session.one_mate(&tool).expect("offered");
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
    let one = scene.session.one_mate(&tool).expect("offered");
    assert!(matches!(one.says, Says::Frame(_)), "{one:?}");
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
    let one = scene.session.one_mate(&tool).expect("offered");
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
        scene.session.one_mate(&tool)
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
        offered(EVEN, &|scene| [
            (Axis, true, scene.axes(EVEN)),
            (Plane, true, scene.ends()),
        ]),
        None,
        "the axes one way and the faces the other: no copy holds both"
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
        assert_eq!(scene.session.one_mate(&tool).is_some(), offers, "{text}");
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
    let one = scene.session.one_mate(&tool).expect("offered");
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

/// **A target that is one member of a pattern**: its face's corners are
/// read in the member picked, never in another.
#[test]
fn a_pattern_members_axis_and_plane_are_offered_one_frame_mate() {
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
                member == [MEMBER] && matches!(own.path[..], [RoleSeg::Cap(CapEnd::End)])
            })
            .expect("the member's top");
        FaceSelection {
            name,
            node: row,
            body: MEMBER,
        }
    };
    let target = upright_near(&session, row, MEMBER, [-corner, along - corner]);
    let mut scene = Scene {
        session,
        bodies,
        copies,
    };
    let axes = [scene.upright(RIGHT, SIDE), target];
    let planes = [scene.cap(RIGHT, CapEnd::Start), top.into()];
    let tool = scene.refused([(VarKind::Axis, false, axes), (VarKind::Plane, true, planes)]);
    let one = scene.session.one_mate(&tool).expect("offered");
    // The offer was solved on the member: its copy held the axis and the
    // end of member 2. Its landing is refused with every change that
    // takes a mate off a member
    // (`work/doctail/a-mate-on-a-pattern-member-cannot-be-struck.md`).
    assert!(matches!(one.says, Says::Frame(_)), "{one:?}");
}
