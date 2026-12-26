//! **Every one-pick mate kind, picked through the cursor and committed.**
//!
//! The placement editor reads a plane off a face, an axis off a face's carrier
//! or an edge's line, a point off a vertex or a carrier's or a circle's
//! centre, and a direction off a flat face's normal, a round face's
//! axis or an edge's line. Each
//! row aims a cursor at drawn geometry (the cursor DERIVED from the
//! drawn polyline through the camera, never typed in), feeds the pick
//! the cursor path answers to the open tool through `Tools::feed`, and
//! commits the proposal through the session's one door; then it reads
//! the drawn picture back to see the mate hold.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::asm;
use pncad::document::{MateSide, RecipeNodeId, VarKind};
use pncad::geom_core::{Point3, Tol};
use pncad::select::EntityKind;
use viewer::camera::Camera;
use viewer::display::DisplayView;
use viewer::input::ViewportSize;
use viewer::pickindex::{PickIndex, PickKinds, PickedKind};
use viewer::placement::{PlacementChoice, PlacementError};
use viewer::session::{DocSession, Hovered, SessionOp};
use viewer::tools::{ToolKind, Tools};

/// The pane every row picks in.
fn pane() -> ViewportSize {
    ViewportSize {
        width_px: 1280.0,
        height_px: 720.0,
    }
}

/// An eye in front of the scene (toward `-y`), a little above it.
fn front_camera(target: Point3<f64>) -> Camera {
    Camera::new(
        target,
        0.3,
        -std::f64::consts::FRAC_PI_2 + 0.2,
        0.35,
        std::f64::consts::FRAC_PI_4,
        0.2,
    )
    .expect("a camera")
}

/// Where a world point lands in the pane, in physical pixels.
fn pixel_of(camera: &Camera, point: Point3<f64>) -> [f64; 2] {
    let aspect = pane().aspect().expect("a positive aspect");
    let ndc = camera
        .project(point, aspect)
        .expect("the projection is defined")
        .expect("a framed point is in front of the eye");
    pane().cursor_of([ndc[0], ndc[1]]).expect("a positive area")
}

/// **What the cursor at `point` picks under `kinds`**, by the viewport's
/// own door.
fn hovered(
    session: &DocSession,
    index: &PickIndex,
    camera: &Camera,
    point: Point3<f64>,
    kinds: PickKinds,
) -> Hovered {
    let (_, eval) = session.landed_pair().expect("landed");
    index
        .hovered_for(
            eval,
            camera,
            pane(),
            pixel_of(camera, point),
            &session.display_view(),
            kinds,
        )
        .expect("the pick answers")
        .expect("the cursor is over the scene")
}

/// The drawn edge of `node` every point of which `on` holds, and its
/// polyline.
fn edge_where(
    index: &PickIndex,
    node: RecipeNodeId,
    on: impl Fn(Point3<f64>) -> bool,
) -> Vec<Point3<f64>> {
    index
        .edges_in(node, 0)
        .iter()
        .map(|&id| index.edge_polyline_for(id, &DisplayView::none()))
        .find(|points| !points.is_empty() && points.iter().all(|&p| on(p)))
        .expect("the fixture draws the edge")
}

/// A polyline's middle point.
fn middle(points: &[Point3<f64>]) -> Point3<f64> {
    let (a, b) = (points[0], points[points.len() - 1]);
    if points.len() > 2 {
        return points[points.len() / 2];
    }
    Point3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0, (a.z + b.z) / 2.0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The placement editor opened, fed `picks` by the selection ops a click on
/// each makes, as the frame feeds them — the first twice: its opening
/// click only chooses the placement.
fn mate_fed(session: &DocSession, index: &PickIndex, picks: &[Hovered]) -> Tools {
    let mut tools = Tools::new();
    tools.open(ToolKind::Place);
    let ops: Vec<SessionOp> = picks
        .iter()
        .take(1)
        .chain(picks)
        .map(|pick| SessionOp::Select(pick.selection()))
        .collect();
    let notices = tools.feed(session.doc(), Ok(index), &ops);
    assert!(notices.is_empty(), "every pick is taken: {notices:?}");
    tools
}

fn choice(kind: VarKind, flip: bool) -> PlacementChoice {
    PlacementChoice {
        kind,
        flip,
        values: Vec::new(),
    }
}

/// **The cursor's rule admits exactly what the chosen kind reads**:
/// for every offered kind, the entities the rule may answer are the
/// entities the kind's poses read (`placement::reads`, the kernel's
/// seats), so a plane's cursor can never land on an edge and a point's
/// can always land on a vertex; with no placement editor open the kind chosen
/// changes nothing.
#[test]
fn the_cursors_rule_admits_what_the_chosen_kind_reads() {
    let mut tools = Tools::new();
    assert_eq!(tools.pick_kinds_choosing(VarKind::Point), PickKinds::Any);
    tools.open(ToolKind::Place);
    let entities = [EntityKind::Face, EntityKind::Edge, EntityKind::Vertex];
    for (kind, _) in viewer::placement::MATE_KINDS {
        let rule = tools.pick_kinds_choosing(kind);
        let admitted: Vec<EntityKind> = entities
            .into_iter()
            .filter(|&entity| PickedKind::of(entity).is_some_and(|picked| rule.admits(picked)))
            .collect();
        let reads = viewer::placement::reads(kind);
        assert!(
            reads.iter().all(|entity| admitted.contains(entity)),
            "{kind:?}: the rule {rule:?} admits what the kind reads"
        );
        // A frame reads edges and vertices, and no rule admits those two
        // without faces: its rule admits faces too, which its seats
        // refuse at the verdict.
        if kind != VarKind::Frame {
            assert_eq!(
                admitted, reads,
                "{kind:?}: the rule {rule:?} admits nothing more"
            );
        }
        assert!(
            !rule.admits(PickedKind::Outline),
            "{kind:?}: no mate reads a profile, so the rule {rule:?} offers none"
        );
        assert!(
            [VarKind::Direction, VarKind::Flag, VarKind::Pivot].contains(&kind)
                || rule.admits(PickedKind::Datum),
            "{kind:?}: a datum is a far side through its role, so the rule {rule:?} offers it"
        );
    }
    assert_eq!(
        viewer::placement::reads(VarKind::Plane),
        [EntityKind::Face],
        "a plane reads a face alone"
    );
    assert!(
        viewer::placement::reads(VarKind::Point).contains(&EntityKind::Vertex),
        "a point reads a vertex"
    );
}

/// **Two posts' vertical edges, made collinear** (`Axis` on straight
/// edges): each post's front-right edge (inside its silhouette from the
/// eye, so a cursor on it is over the body), each
/// picked by a cursor on its middle; after the commit post_b's edge is
/// drawn on post_a's line. A plane chosen over the same picks refuses
/// them typed, naming the side and the entity.
#[test]
fn two_straight_edges_mated_as_axes_are_collinear() {
    let tol = Tol::witness();
    let bench = asm::bench("matekinds-axis", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let x_a = asm::POST_SECTION;
    let x_b = asm::POST_B_AT[0] + asm::POST_SECTION;
    let vertical_at = |x: f64| move |p: Point3<f64>| near(p.x, x) && near(p.y, 0.0);
    let on_b = edge_where(&index, bench.post_b, vertical_at(x_b));
    let on_a = edge_where(&index, bench.post_a, vertical_at(x_a));
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let picks =
        [&on_b, &on_a].map(|edge| hovered(&session, &index, &camera, middle(edge), PickKinds::Any));
    let [Hovered::Edge(b_edge), Hovered::Edge(a_edge)] = &picks else {
        panic!("a cursor on each edge's middle picks the edge: {picks:?}")
    };
    assert_eq!((b_edge.node, a_edge.node), (bench.post_b, bench.post_a));
    asm::unpin(&mut session, bench.post_b);
    let tools = mate_fed(&session, &index, &picks);
    let mut tool = tools.placement().expect("the Place tool is open").clone();
    // post_b is in a space of its own: its "into" row set to the other
    // body's.
    common::into_to_space(&session, &mut tool);
    let tool = &tool;
    match common::proposed(&session, tool, choice(VarKind::Plane, true)) {
        Err(PlacementError::KindDoesNotRead {
            side, kind, entity, ..
        }) => {
            assert_eq!(
                (side, kind, entity),
                (MateSide::On, VarKind::Plane, EntityKind::Edge)
            );
        }
        other => panic!("a plane reads no edge: {other:?}"),
    }
    let proposal = common::proposed(&session, tool, choice(VarKind::Axis, false))
        .expect("two edges mate as axes");
    assert_eq!(proposal.door.placement, bench.post_b, "the on pick's copy");
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let ids = index.edges_of_target(b_edge);
    let [id] = ids[..] else {
        panic!("post_b draws its edge once: {ids:?}")
    };
    let moved = index.edge_polyline_for(id, &DisplayView::none());
    assert!(
        !moved.is_empty()
            && moved
                .iter()
                .all(|p| near(p.x, x_a) && near(p.y, 0.0) && p.z > -1.0e-6),
        "post_b's edge lies on post_a's line: {moved:?}"
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A vertex on a vertex** (`Point`): post_b's top front-right corner
/// onto post_a's. The cursor on a corner picks the
/// vertex under a point's rule and an edge under the bare rule; a flip
/// on a point refuses (`NoSense`); the commit draws post_b's corner at
/// post_a's.
#[test]
fn a_vertex_mated_on_a_vertex_coincides() {
    let tol = Tol::witness();
    let bench = asm::bench("matekinds-point", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let corner_b = Point3::new(asm::POST_B_AT[0] + asm::POST_SECTION, 0.0, top);
    let corner_a = Point3::new(asm::POST_SECTION, 0.0, top);
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    assert!(
        matches!(
            hovered(&session, &index, &camera, corner_b, PickKinds::Any),
            Hovered::Edge(_)
        ),
        "under the bare rule a corner is an edge's"
    );
    let picks = [corner_b, corner_a]
        .map(|at| hovered(&session, &index, &camera, at, PickKinds::WithVertices));
    let [Hovered::Vertex(b_vertex), Hovered::Vertex(a_vertex)] = &picks else {
        panic!("a cursor on each corner picks the vertex: {picks:?}")
    };
    assert_eq!((b_vertex.node, a_vertex.node), (bench.post_b, bench.post_a));
    assert_eq!(b_vertex.name.kind, EntityKind::Vertex);
    // The vertex is drawn where it was aimed at: its mark crosses there.
    let crossing = |index: &PickIndex, vertex| {
        let legs = index.vertex_legs_for(vertex, &DisplayView::none());
        let [from, to] = *legs.first().expect("a drawn vertex is marked");
        Point3::new(
            (from.x + to.x) / 2.0,
            (from.y + to.y) / 2.0,
            (from.z + to.z) / 2.0,
        )
    };
    let was = crossing(&index, b_vertex);
    assert!(
        near(was.x, corner_b.x) && near(was.y, 0.0) && near(was.z, top),
        "post_b's corner is marked where it is drawn: {was:?}"
    );
    asm::unpin(&mut session, bench.post_b);
    let tools = mate_fed(&session, &index, &picks);
    let mut tool = tools.placement().expect("the Place tool is open").clone();
    // post_b is in a space of its own: its "into" row set to the other
    // body's.
    common::into_to_space(&session, &mut tool);
    let tool = &tool;
    assert!(
        matches!(
            common::proposed(&session, tool, choice(VarKind::Point, true)),
            Err(PlacementError::NoSense {
                kind: VarKind::Point
            })
        ),
        "a point has no sense to turn round"
    );
    let proposal = common::proposed(&session, tool, choice(VarKind::Point, false))
        .expect("two vertices mate as points");
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let now = crossing(&index, b_vertex);
    assert!(
        near(now.x, corner_a.x) && near(now.y, corner_a.y) && near(now.z, corner_a.z),
        "post_b's corner is drawn on post_a's: {now:?}"
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **An edge kept parallel to an edge** (`Direction`): post_b's
/// vertical front-left edge made parallel to the shelf's long top front
/// edge, so post_b lies along the shelf; after the commit post_b's edge
/// runs along `x`.
#[test]
fn an_edge_mated_as_a_direction_runs_parallel() {
    let tol = Tol::witness();
    let bench = asm::bench("matekinds-direction", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let [_, shelf_y, shelf_z] = asm::SHELF_AT;
    let on_b = edge_where(&index, bench.post_b, |p| {
        near(p.x, asm::POST_B_AT[0]) && near(p.y, 0.0)
    });
    let along = edge_where(&index, bench.shelf_i, |p| {
        near(p.y, shelf_y) && near(p.z, shelf_z + asm::SHELF_THICKNESS)
    });
    let camera = front_camera(Point3::new(0.04, 0.04, 0.025));
    let picks = [
        middle(&on_b),
        Point3::new(0.04, shelf_y, shelf_z + asm::SHELF_THICKNESS),
    ]
    .map(|at| hovered(&session, &index, &camera, at, PickKinds::Any));
    let [Hovered::Edge(b_edge), Hovered::Edge(shelf_edge)] = &picks else {
        panic!("a cursor on each edge picks it: {picks:?}")
    };
    assert_eq!(shelf_edge.node, bench.shelf_i);
    assert!(along.len() >= 2, "the shelf's edge is drawn");
    asm::unpin(&mut session, bench.post_b);
    let tools = mate_fed(&session, &index, &picks);
    let mut tool = tools.placement().expect("the Place tool is open").clone();
    common::into_to_space(&session, &mut tool);
    let proposal = common::proposed(&session, &tool, choice(VarKind::Direction, false))
        .expect("two edges mate as directions");
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let ids = index.edges_of_target(b_edge);
    let moved = index.edge_polyline_for(ids[0], &DisplayView::none());
    let (a, b) = (moved[0], moved[moved.len() - 1]);
    assert!(
        near((b.x - a.x).abs(), asm::POST_HEIGHT) && near(b.y, a.y) && near(b.z, a.z),
        "post_b's edge runs along x: {a:?} → {b:?}"
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A circular edge made coaxial with a cylinder's face** (`Axis` on
/// a circular edge and on a face's carrier): a small peg's top rim
/// onto a large peg's side, each peg's body placed in the world; after the commit the rim is drawn about the large peg's
/// axis.
#[test]
fn a_circular_edge_is_coaxial_with_a_cylinder_face() {
    const BIG: f64 = 0.01;
    const SMALL: f64 = 0.005;
    const SMALL_AT: [f64; 2] = [0.05, 0.03];
    let tol = Tol::witness();
    let mut session = DocSession::inline(
        pncad::document::Doc::empty_derived("mate-kinds-pegs", tol),
        tol,
    );
    let peg = |session: &mut DocSession, centre, radius, height| {
        let profile = common::session_insert(
            session,
            SessionOp::AddProfile {
                loops: vec![common::circle_at(centre, radius).into()],
            },
        );
        common::session_insert(
            session,
            SessionOp::AddExtrude {
                profile,
                distance: common::len(height),
            },
        )
    };
    let big = peg(&mut session, [0.0, 0.0], BIG, 0.02);
    let small = peg(&mut session, SMALL_AT, SMALL, 0.01);
    // A new body lands unplaced: each peg is placed in the world by
    // hand, as a person would, so the mate has copies to place.
    let doc = session.committed_doc().clone();
    let (doc, big_copy) = common::world_copy(&doc, big, tol);
    let (doc, small_copy) = common::world_copy(&doc, small, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = asm::index_of(&session);
    let camera = front_camera(Point3::new(0.025, 0.015, 0.01));
    let rim_front = Point3::new(SMALL_AT[0], SMALL_AT[1] - SMALL, 0.01);
    let side_front = Point3::new(0.0, -BIG, 0.01);
    let picks = [
        hovered(&session, &index, &camera, rim_front, PickKinds::Any),
        hovered(&session, &index, &camera, side_front, PickKinds::FacesOnly),
    ];
    let [Hovered::Edge(rim), Hovered::Face(side)] = &picks else {
        panic!("the rim's front is an edge and the side's a face: {picks:?}")
    };
    assert_eq!((rim.node, side.node), (small_copy, big_copy));
    let tools = mate_fed(&session, &index, &picks);
    let proposal = common::proposed(
        &session,
        tools.placement().expect("the Place tool is open"),
        choice(VarKind::Axis, false),
    )
    .expect("a rim and a cylinder mate as axes");
    assert_eq!(
        proposal.door.placement, small_copy,
        "the rim's copy is placed"
    );
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let ids = index.edges_of_target(rim);
    let moved = index.edge_polyline_for(ids[0], &DisplayView::none());
    assert!(
        moved.len() >= 2
            && moved
                .iter()
                .all(|p| ((p.x * p.x + p.y * p.y).sqrt() - SMALL).abs() < 1.0e-6),
        "the rim is drawn about the big peg's axis: {moved:?}"
    );
}

/// **A cylinder's face kept parallel to an edge** (`Direction` on a
/// round face): a peg's side reads its carrier's axis, never its plane,
/// so mated parallel to a block's long top front edge the peg lies
/// along `x`; after the commit its rims are drawn across `x`.
#[test]
fn a_cylinder_face_mated_as_a_direction_runs_parallel() {
    const RADIUS: f64 = 0.005;
    const BLOCK_AT: [f64; 2] = [0.05, 0.0];
    const BLOCK: [f64; 2] = [0.02, 0.01];
    let tol = Tol::witness();
    let mut session = DocSession::inline(
        pncad::document::Doc::empty_derived("mate-kinds-peg-direction", tol),
        tol,
    );
    let extruded = |session: &mut DocSession, shape, height| {
        let profile = common::session_insert(session, SessionOp::AddProfile { loops: vec![shape] });
        common::session_insert(
            session,
            SessionOp::AddExtrude {
                profile,
                distance: common::len(height),
            },
        )
    };
    let peg = extruded(
        &mut session,
        common::circle_at([0.0, 0.0], RADIUS).into(),
        0.02,
    );
    let block = extruded(
        &mut session,
        common::rectangle_at(BLOCK_AT, BLOCK[0], BLOCK[1]).into(),
        0.01,
    );
    let doc = session.committed_doc().clone();
    let (doc, peg_copy) = common::world_copy(&doc, peg, tol);
    let (doc, block_copy) = common::world_copy(&doc, block, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = asm::index_of(&session);
    let camera = front_camera(Point3::new(0.025, 0.0, 0.01));
    let side_front = Point3::new(0.0, -RADIUS, 0.01);
    let edge_front = Point3::new(BLOCK_AT[0], BLOCK_AT[1] - BLOCK[1] / 2.0, 0.01);
    let picks = [
        hovered(&session, &index, &camera, side_front, PickKinds::FacesOnly),
        hovered(&session, &index, &camera, edge_front, PickKinds::Any),
    ];
    let [Hovered::Face(side), Hovered::Edge(edge)] = &picks else {
        panic!("the peg's side is a face and the block's top front an edge: {picks:?}")
    };
    assert_eq!((side.node, edge.node), (peg_copy, block_copy));
    let tools = mate_fed(&session, &index, &picks);
    let proposal = common::proposed(
        &session,
        tools.placement().expect("the Place tool is open"),
        choice(VarKind::Direction, false),
    )
    .expect("a cylinder's face and an edge mate as directions");
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let rims: Vec<_> = index
        .edges_in(peg_copy, 0)
        .iter()
        .map(|&id| index.edge_polyline_for(id, &DisplayView::none()))
        .filter(|points| points.len() > 2)
        .collect();
    assert!(!rims.is_empty(), "the peg's rims are drawn");
    for rim in &rims {
        let spread = |of: fn(&Point3<f64>) -> f64| {
            let (lo, hi) = rim
                .iter()
                .map(of)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                });
            hi - lo
        };
        assert!(
            spread(|p| p.x) < 1.0e-6 && spread(|p| p.z) > RADIUS,
            "the peg's rim stands across x: {rim:?}"
        );
    }
}

/// **A frame on a frame** (`Frame`): post_b's frame through its front
/// right vertical edge and its top front left corner, onto post_a's
/// through the same two — an axis seat an edge fills and a point seat a
/// vertex fills on each side, written `PoseDef::Through`. The two posts
/// are one part, so the commit draws post_b's corner on post_a's and its
/// edge on post_a's edge: every freedom is fixed, and no value is left.
/// An offset on its far side then stands it off along the edge.
#[test]
fn a_frame_mated_on_a_frame_coincides() {
    use pncad::document::{Operand, pose::PoseDef};
    use viewer::placement::{MateSeat, PlacementEditor};
    const INSIDE: f64 = 2.0e-4;
    let tol = Tol::witness();
    let bench = asm::bench("matekinds-frame", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let s = asm::POST_SECTION;
    let edge_of = |node, x: f64| edge_where(&index, node, |p| near(p.x, x) && near(p.y, 0.0));
    let (on_b, on_a) = (
        edge_of(bench.post_b, asm::POST_B_AT[0] + s),
        edge_of(bench.post_a, s),
    );
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let vertex_at =
        |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::WithVertices);
    let edge_at = |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::Any);
    let picks = [
        edge_at(middle(&on_b)),
        // Aimed a hair inside the corner, which stands on the posts'
        // silhouette from this eye.
        vertex_at(Point3::new(
            asm::POST_B_AT[0] + INSIDE,
            INSIDE,
            top - INSIDE,
        )),
        edge_at(middle(&on_a)),
        vertex_at(Point3::new(INSIDE, INSIDE, top - INSIDE)),
    ];
    let [
        Hovered::Edge(_),
        Hovered::Vertex(b_vertex),
        Hovered::Edge(_),
        Hovered::Vertex(_),
    ] = &picks
    else {
        panic!("each cursor picks its edge or its vertex: {picks:?}")
    };
    asm::unpin(&mut session, bench.post_b);
    // The frame chosen before its seats are picked: under one seat a
    // second pick would replace the first.
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.add_mate(VarKind::Frame);
    for pick in &picks {
        let event = match pick.selection() {
            viewer::session::Selection::Edge(edge) => tool.pick(session.doc(), edge),
            viewer::session::Selection::Vertex(vertex) => tool.pick(session.doc(), vertex),
            other => panic!("an edge or a vertex: {other:?}"),
        };
        assert!(event.is_none(), "the pick is taken: {event:?}");
    }
    let row = &tool.rows()[tool.active().expect("a pick focused a row")];
    for side in [MateSide::On, MateSide::To] {
        for seat in [MateSeat::Axis, MateSeat::Point] {
            assert!(
                row.side(side).pick(seat).is_some(),
                "the {side:?} {seat:?} seat is held"
            );
        }
    }
    common::into_to_space(&session, &mut tool);
    let proposal = common::proposed(&session, &tool, choice(VarKind::Frame, false))
        .expect("two frames propose");
    let mate = &proposal.mates[0].mate;
    assert!(
        matches!(&mate.on.read, Operand::Pose(def) if matches!(**def, PoseDef::Through { .. })),
        "the on side is a frame through an axis and a point: {:?}",
        mate.on
    );
    assert!(proposal.values.is_empty(), "a frame leaves no freedom");
    common::commit_mate(&mut session, proposal.op());
    let index = asm::index_of(&session);
    let legs = index.vertex_legs_for(b_vertex, &DisplayView::none());
    let [from, to] = *legs.first().expect("a drawn vertex is marked");
    let now = Point3::new(
        (from.x + to.x) / 2.0,
        (from.y + to.y) / 2.0,
        (from.z + to.z) / 2.0,
    );
    assert!(
        near(now.x, 0.0) && near(now.y, 0.0) && near(now.z, top),
        "post_b's corner is drawn on post_a's: {now:?}"
    );
    let moved = edge_where(&index, bench.post_b, |p| near(p.x, s) && near(p.y, 0.0));
    assert!(moved.len() >= 2, "post_b's edge is drawn on post_a's");

    // An offset on the frame's far side slides it along its own `z`,
    // the edge's line: the corner moves along the edge, by the offset,
    // up: the sign this edge's own direction gives its `z`.
    const OFFSET: f64 = 0.005;
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.set_offset(0, Some(common::len(OFFSET)));
    let proposal = common::proposed(&session, &tool, choice(VarKind::Frame, false))
        .expect("the frame stood off proposes");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let index = asm::index_of(&session);
    let legs = index.vertex_legs_for(b_vertex, &DisplayView::none());
    let [from, to] = *legs.first().expect("a drawn vertex is marked");
    let off = Point3::new(
        (from.x + to.x) / 2.0,
        (from.y + to.y) / 2.0,
        (from.z + to.z) / 2.0,
    );
    assert!(
        near(off.x, 0.0) && near(off.y, 0.0) && near(off.z - top, OFFSET),
        "post_b's corner stands off post_a's along the edge: {off:?}"
    );
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A point beside a direction, struck out one at a time, drops
/// nothing silently**: post_b's top cap kept parallel to the shelf's
/// underside (a direction, reversed) and its top front right corner on
/// post_a's (a point), its spin about the direction reading `pa`. Each
/// mate struck out in the editor leaves a draft in which every loaded
/// value is a value row or is said dropped, and `pa` is read by one or
/// said dropped by its name.
#[test]
fn striking_a_point_or_a_direction_drops_nothing_silently() {
    use pncad::document::{Coord, Dimension, SlotId, VarName};
    use viewer::placement::{PlacementEditor, ValueFrom};
    let tol = Tol::witness();
    let bench = asm::bench("matekinds-strike", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let [Hovered::Vertex(b_vertex), Hovered::Vertex(a_vertex)] = [
        Point3::new(asm::POST_B_AT[0] + asm::POST_SECTION, 0.0, top),
        Point3::new(asm::POST_SECTION, 0.0, top),
    ]
    .map(|at| hovered(&session, &index, &camera, at, PickKinds::WithVertices)) else {
        panic!("a cursor on each corner picks the vertex")
    };
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.add_mate(VarKind::Direction);
    tool.pick(session.doc(), post_top);
    tool.pick(session.doc(), shelf_bottom);
    tool.set_sense(0, true);
    tool.add_mate(VarKind::Point);
    tool.pick(session.doc(), b_vertex);
    tool.pick(session.doc(), a_vertex);
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("a point beside a direction proposes");
    let coords: Vec<Coord<pncad::document::Operand>> = proposal
        .values
        .iter()
        .map(|row| row.coord.clone())
        .collect();
    assert_eq!(
        coords,
        [Coord::SPIN],
        "the pair leaves the spin about the direction"
    );
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let outcome = session.perform(SessionOp::DeclareVar {
        name: VarName::new("pa").expect("a name"),
        value: pncad::document::FreeVar::continuous(Dimension::Angle, 0.3),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let bundle = |session: &DocSession| {
        let doc = session.committed_doc();
        match doc.node(bench.post_b).map(|node| node.authored(doc)) {
            Some(pncad::document::Node::InstantiatePart { constraints, .. }) => constraints,
            other => panic!("post_b is an instance: {other:?}"),
        }
    };
    let spin = bundle(&session)
        .iter()
        .find_map(|c| c.value().filter(|v| v.coord == Coord::SPIN).map(|_| c.id))
        .expect("the spin");
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: bench.post_b,
        slot: SlotId::ValueSpin { constraint: spin },
        text: "pa".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let mates: Vec<_> = bundle(&session)
        .iter()
        .filter(|c| c.mate().is_some())
        .map(|c| pncad::document::MateRef::new(bench.post_b, c.id))
        .collect();
    assert_eq!(mates.len(), 2, "two mates");
    let loaded: Vec<_> = bundle(&session)
        .iter()
        .filter(|c| c.value().is_some())
        .map(|c| c.id)
        .collect();
    let (doc, ev) = session.landed_pair().expect("landed");
    for mate in mates {
        let struck = PlacementEditor::edit_striking(doc, mate)
            .expect("a mate of the bundle")
            .proposal(doc, ev, tol)
            .unwrap_or_else(|error| panic!("striking {mate:?} proposes: {error}"));
        for id in &loaded {
            let kept = struck
                .values
                .iter()
                .chain(&struck.dropped)
                .chain(&struck.retired)
                .any(|row| row.from == ValueFrom::Loaded(*id));
            let replaced = struck
                .values
                .iter()
                .any(|row| row.from == ValueFrom::Measured);
            assert!(
                kept || replaced,
                "striking {mate:?}: loaded value {id:?} is neither a row nor said dropped: \
                 {:?} / {:?}",
                struck.values,
                struck.dropped
            );
        }
        let read = |rows: &[viewer::placement::ValueRow]| {
            rows.iter()
                .any(|row| viewer::placement::value_text(doc, &row.by).contains("pa"))
        };
        assert!(
            read(&struck.values) || read(&struck.dropped),
            "striking {mate:?}: pa is read or said dropped: {:?} / {:?}",
            struck.values,
            struck.dropped
        );
    }
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **A landed frame mate stands through reconcile and its
/// line says each seat as itself, and each side's copy apart**: the
/// frame of `a_frame_mated_on_a_frame_coincides`, landed, loaded,
/// reconciled, then read by `PlacementEditor::seats`.
#[test]
fn a_landed_frame_mate_says_each_seat_and_each_side() {
    use viewer::placement::PlacementEditor;
    const INSIDE: f64 = 2.0e-4;
    let tol = Tol::witness();
    let bench = asm::bench("landed-frame-said", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let s = asm::POST_SECTION;
    let edge_of = |node, x: f64| edge_where(&index, node, |p| near(p.x, x) && near(p.y, 0.0));
    let (on_b, on_a) = (
        edge_of(bench.post_b, asm::POST_B_AT[0] + s),
        edge_of(bench.post_a, s),
    );
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let vertex_at =
        |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::WithVertices);
    let edge_at = |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::Any);
    let picks = [
        edge_at(middle(&on_b)),
        vertex_at(Point3::new(
            asm::POST_B_AT[0] + INSIDE,
            INSIDE,
            top - INSIDE,
        )),
        edge_at(middle(&on_a)),
        vertex_at(Point3::new(INSIDE, INSIDE, top - INSIDE)),
    ];
    asm::unpin(&mut session, bench.post_b);
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.add_mate(VarKind::Frame);
    for pick in &picks {
        let event = match pick.selection() {
            viewer::session::Selection::Edge(edge) => tool.pick(session.doc(), edge),
            viewer::session::Selection::Vertex(vertex) => tool.pick(session.doc(), vertex),
            other => panic!("an edge or a vertex: {other:?}"),
        };
        assert!(event.is_none(), "the pick is taken: {event:?}");
    }
    let picked =
        viewer::test_support::mate_line(&tool, 0, pncad::document::Speaker::of(session.doc()));
    common::into_to_space(&session, &mut tool);
    let proposal = common::proposed(&session, &tool, choice(VarKind::Frame, false))
        .expect("two frames propose");
    common::commit_mate(&mut session, proposal.op());
    let mut tool = PlacementEditor::edit(session.committed_doc(), bench.post_b)
        .expect("post_b is a placement");
    let loaded = tool.rows().to_vec();
    let events = tool.reconcile(
        session.committed_doc(),
        session.name_run().expect("a landed run"),
    );
    assert!(events.is_empty(), "reconcile lost nothing: {events:?}");
    assert_eq!(
        tool.rows(),
        loaded,
        "the loaded frame mate stands as written"
    );
    let line = viewer::test_support::mate_line(
        &tool,
        0,
        pncad::document::Speaker::of(session.committed_doc()),
    );
    eprintln!("frame, picked: {picked}");
    eprintln!("frame, landed: {line}");
    eprintln!("frame, written to: {:?}", tool.rows()[0].side(MateSide::To));
    let text = viewer::nodes::said(&line);
    let said: Vec<&str> = text.split("; ").collect();
    let seat = |role: &str| {
        said.iter()
            .find_map(|part| part.strip_prefix(role))
            .unwrap_or_else(|| panic!("`{role}` in {line}"))
            .to_owned()
    };
    let mut wrong = Vec::new();
    if seat("on axis: ") == seat("on point: ") {
        wrong.push("the on axis seat says the point seat's entity");
    }
    // Each side's seats are read on its own copy: `on` on post_b, `to` on
    // post_a. (Two unlabelled copies are said alike in plain text, the
    // pick line's words as well, so the copies are told apart here by
    // what each seat holds.)
    use viewer::placement::{MateSideDraft, SeatHold, SeatOn, SeatReads, WrittenReads};
    let bodies = |side: MateSide| match tool.rows()[0].side(side).given() {
        MateSideDraft::Written {
            reads: WrittenReads::Seats(seats),
            ..
        } => seats
            .iter()
            .map(|seat| match seat {
                SeatHold::Written(_, SeatReads::Entities(_, SeatOn::Body(on), _), _) => {
                    Some(on.node())
                }
                SeatHold::Written(_, SeatReads::Entities(..), _) => None,
                other => panic!("{side:?}: a seat reads an entity: {other:?}"),
            })
            .collect::<Vec<_>>(),
        other => panic!("{side:?}: as written, seat by seat: {other:?}"),
    };
    if bodies(MateSide::On) != [Some(bench.post_b); 2] {
        wrong.push("on's seats are not read on post_b's copy");
    }
    if bodies(MateSide::To) != [Some(bench.post_a); 2] {
        wrong.push("to's seats are not read on post_a's copy");
    }
    assert!(wrong.is_empty(), "{wrong:?}: {line}");
    assert_eq!(line, picked, "the landed frame reads as its picks did");

    // One seat of the loaded `to` picked again: the other stays as
    // written, and the mate still proposes.
    use viewer::placement::MateSeat;
    tool.focus(0);
    let viewer::session::Selection::Edge(edge) = picks[2].selection() else {
        panic!("the third pick is an edge")
    };
    assert!(tool.pick(session.committed_doc(), edge).is_none());
    let to = tool.rows()[0].side(MateSide::To);
    assert!(
        matches!(to.seat(MateSeat::Axis), Some(SeatHold::Picked(..)))
            && matches!(to.seat(MateSeat::Point), Some(SeatHold::Written(..))),
        "the axis seat re-seated, the point seat kept as written: {to:?}"
    );
    assert_eq!(
        viewer::test_support::mate_line(
            &tool,
            0,
            pncad::document::Speaker::of(session.committed_doc())
        ),
        picked,
        "the re-seated frame reads as before"
    );
    common::proposed(&session, &tool, choice(VarKind::Frame, false))
        .expect("the re-seated frame proposes");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}

/// **Two landed mates, a direction and a point; mate 1
/// struck through the live loop (offer, landed, reconcile) leaves the
/// point mate as mate 1, as written, reading as itself**.
#[test]
#[allow(clippy::result_large_err)]
fn a_struck_first_mate_renumbers_the_second_as_written() {
    use viewer::placement::PlacementEditor;
    let tol = Tol::witness();
    let bench = asm::bench("struck-renumbers", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let [Hovered::Vertex(b_vertex), Hovered::Vertex(a_vertex)] = [
        Point3::new(asm::POST_B_AT[0] + asm::POST_SECTION, 0.0, top),
        Point3::new(asm::POST_SECTION, 0.0, top),
    ]
    .map(|at| hovered(&session, &index, &camera, at, PickKinds::WithVertices)) else {
        panic!("a cursor on each corner picks the vertex")
    };
    let (post_top, shelf_bottom) = asm::seat_picks(&session, &bench);
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.add_mate(VarKind::Direction);
    tool.pick(session.doc(), post_top);
    tool.pick(session.doc(), shelf_bottom);
    tool.set_sense(0, true);
    tool.add_mate(VarKind::Point);
    tool.pick(session.doc(), b_vertex);
    tool.pick(session.doc(), a_vertex);
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool.proposal(doc, ev, tol).expect("proposes");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let mut tool = PlacementEditor::edit(session.committed_doc(), bench.post_b)
        .expect("post_b is a placement");
    let events = tool.reconcile(
        session.committed_doc(),
        session.name_run().expect("a landed run"),
    );
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(tool.rows().len(), 2, "two loaded mates");
    let point_line = viewer::test_support::mate_line(
        &tool,
        1,
        pncad::document::Speaker::of(session.committed_doc()),
    );
    let point_row = tool.rows()[1].clone();
    tool.strike(0, true);
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the strike commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(dropped.is_empty(), "{dropped:?}");
    let events = tool.reconcile(
        session.committed_doc(),
        session.name_run().expect("a landed run"),
    );
    assert!(events.is_empty(), "{events:?}");
    let line = viewer::test_support::mate_line(
        &tool,
        0,
        pncad::document::Speaker::of(session.committed_doc()),
    );
    eprintln!("renumber, point before: {point_line}");
    eprintln!("renumber, mate 1 after: {line}");
    std::fs::remove_dir_all(&bench.dir).expect("removable");
    assert_eq!(tool.rows().len(), 1, "one mate left");
    assert_eq!(
        tool.rows()[0].kind(),
        VarKind::Point,
        "the point mate is mate 1"
    );
    for side in [MateSide::On, MateSide::To] {
        assert!(
            tool.rows()[0].side(side).is_written(),
            "{side:?} as written"
        );
    }
    assert_eq!(
        tool.rows()[0].side(MateSide::To),
        point_row.side(MateSide::To),
        "mate 1's to is the point mate's"
    );
    assert!(tool.closing_loses().is_none() && tool.pending().is_none());
    assert_eq!(line, point_line, "mate 1 reads as the point mate read");
}

/// **A loaded frame mate turned over and stood off,
/// one seat of each side picked again on the very entity it was written
/// on, proposes the bundle it was loaded from**: the kept seat's read as
/// written sits in the side under the row's sense and offset as a picked
/// seat's does, so neither the flip nor the offset is lost or doubled.
#[test]
fn a_turned_offset_frame_reseated_on_its_own_entities_proposes_itself() {
    use viewer::placement::{MateSeat, PlacementEditor, SeatHold};
    const INSIDE: f64 = 2.0e-4;
    let tol = Tol::witness();
    let bench = asm::bench("turned-offset-reseat", tol);
    let mut session = asm::open_bench(&bench, tol);
    let index = asm::index_of(&session);
    let top = asm::POST_HEIGHT;
    let s = asm::POST_SECTION;
    let edge_of = |node, x: f64| edge_where(&index, node, |p| near(p.x, x) && near(p.y, 0.0));
    let (on_b, on_a) = (
        edge_of(bench.post_b, asm::POST_B_AT[0] + s),
        edge_of(bench.post_a, s),
    );
    let camera = front_camera(Point3::new(0.04, 0.0, 0.025));
    let vertex_at =
        |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::WithVertices);
    let edge_at = |at: Point3<f64>| hovered(&session, &index, &camera, at, PickKinds::Any);
    let picks = [
        edge_at(middle(&on_b)),
        vertex_at(Point3::new(
            asm::POST_B_AT[0] + INSIDE,
            INSIDE,
            top - INSIDE,
        )),
        edge_at(middle(&on_a)),
        vertex_at(Point3::new(INSIDE, INSIDE, top - INSIDE)),
    ];
    let pick = |tool: &mut PlacementEditor,
                doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
                at: usize| {
        let event = match picks[at].selection() {
            viewer::session::Selection::Edge(edge) => tool.pick(doc, edge),
            viewer::session::Selection::Vertex(vertex) => tool.pick(doc, vertex),
            other => panic!("an edge or a vertex: {other:?}"),
        };
        assert!(event.is_none(), "pick {at} is taken: {event:?}");
    };
    asm::unpin(&mut session, bench.post_b);
    let mut tool =
        PlacementEditor::edit(session.doc(), bench.post_b).expect("post_b is a placement");
    tool.add_mate(VarKind::Frame);
    for at in 0..picks.len() {
        pick(&mut tool, session.doc(), at);
    }
    tool.set_offset(0, Some(viewer::test_support::len(0.005)));
    common::into_to_space(&session, &mut tool);
    let proposal = common::proposed(&session, &tool, choice(VarKind::Frame, true))
        .expect("two frames, turned and stood off, propose");
    common::commit_mate(&mut session, proposal.op());
    let landed = |session: &DocSession| {
        let doc = session.committed_doc();
        match doc.node(bench.post_b).map(|node| node.authored(doc)) {
            Some(pncad::document::Node::InstantiatePart { constraints, .. }) => constraints
                .iter()
                .find_map(|c| c.mate().cloned())
                .expect("the landed frame mate"),
            other => panic!("post_b is an instance: {other:?}"),
        }
    };
    let written = landed(&session);
    eprintln!("written: {written:?}");
    let stood = {
        let (doc, _) = session.landed_pair().expect("landed");
        common::solve(&session, doc, tol)
            .placement(doc, bench.post_b)
            .expect("the frame mate places post_b")
    };
    // Each side re-seated at each seat in turn, on the entity it was
    // written on: what the editor proposes is the bundle's own mate.
    for (side, seat, at) in [
        (MateSide::To, MateSeat::Point, 3),
        (MateSide::To, MateSeat::Axis, 2),
        (MateSide::On, MateSeat::Axis, 0),
        (MateSide::On, MateSeat::Point, 1),
    ] {
        let mut tool = PlacementEditor::edit(session.committed_doc(), bench.post_b)
            .expect("post_b is a placement");
        let events = tool.reconcile(
            session.committed_doc(),
            session.name_run().expect("a landed run"),
        );
        assert!(events.is_empty(), "{events:?}");
        tool.focus(0);
        pick(&mut tool, session.committed_doc(), at);
        let drafted = tool.rows()[0].side(side);
        assert!(
            matches!(drafted.seat(seat), Some(SeatHold::Picked(..))),
            "{side:?} {seat:?} re-seated: {drafted:?}"
        );
        let other = MateSeat::of(VarKind::Frame)
            .iter()
            .copied()
            .find(|&s| s != seat)
            .expect("a frame has two seats");
        assert!(
            matches!(drafted.seat(other), Some(SeatHold::Written(..))),
            "{side:?} {other:?} kept as written: {drafted:?}"
        );
        let (doc, ev) = session.landed_pair().expect("landed");
        let again = tool
            .proposal(doc, ev, tol)
            .unwrap_or_else(|e| panic!("{side:?} {seat:?} re-seated proposes: {e}"));
        let mate = &again.mates[0].mate;
        eprintln!("{side:?} {seat:?} re-seated: {mate:?}");
        // Landed, the copy stands where the written mate stood it.
        let outcome = session.perform(again.op());
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        asm::assert_solved_at(
            &session,
            bench.post_b,
            &stood,
            &format!("{side:?} {seat:?} re-seated on its own entity stands the copy as written"),
        );
    }
    std::fs::remove_dir_all(&bench.dir).expect("removable");
}
