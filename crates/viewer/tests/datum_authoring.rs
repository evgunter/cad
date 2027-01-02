//! **A datum, created then edited** (D10 `[placement.datums]`): New
//! plane inserts a datum into a body's space at its origin, the
//! placement editor opens on it, and a face pick fills its first mate
//! row's far side; the datum's own xy plane is the near side.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use pncad::document::pose::{PoseRole, RoleRead};
use pncad::document::{Node, Operand, VarKind};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use viewer::placement::PlacementEditor;
use viewer::session::{DatumSeat, DocSession, FaceSelection, SessionOp};

#[test]
fn a_new_plane_is_a_datum_its_editor_mates_flush_on_a_picked_face() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-authoring", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::AddDatum { space, seat: None });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let datum = outcome.made.expect("the op makes the datum");
    assert!(
        matches!(session.doc().node(datum), Some(Node::Datum { .. })),
        "the node is a datum"
    );
    assert_eq!(
        session.doc().node_space(datum),
        Some(space),
        "in the block's space"
    );

    let mut tool =
        PlacementEditor::edit(session.doc(), datum).expect("the editor opens on a datum");
    tool.add_mate(VarKind::Plane);
    let top = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    assert!(tool.pick(session.doc(), top).is_none(), "the pick is taken");
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("the datum's bundle proposes");
    let [mate] = &proposal.mates[..] else {
        panic!("one mate: {:?}", proposal.mates)
    };
    assert_eq!(
        mate.mate.on,
        RoleRead::through(
            Operand::Output {
                node: datum,
                port: 0
            },
            PoseRole::Xy
        ),
        "the near side is the datum's own xy plane"
    );
    assert!(!mate.to.is_empty(), "the far side is the picked face");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let Some(Node::Datum { constraints, .. }) = session.doc().node(datum) else {
        panic!("still a datum")
    };
    assert_eq!(
        constraints.iter().filter(|c| c.mate().is_some()).count(),
        1,
        "the datum is mated on the face"
    );
    session.pump();
    assert!(
        session.node_rows().iter().any(|row| row.id == datum),
        "the datum has a row"
    );
    assert_eq!(
        crate::common::constraints_of(&session, datum)
            .iter()
            .filter(|c| c.is_mate)
            .count(),
        1,
        "the datum holds its mate, which the edit placement button edits"
    );
    let outcome = session.perform(SessionOp::DeleteNode { node: datum });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert!(session.doc().node(datum).is_none(), "the datum deletes");
}

/// **A datum is drawn as a display aid in its space, a fixed size on
/// screen**: its xy plane's square about its origin, at
/// [`viewer::sketch::DATUM_HALF_PX`] at the origin's depth whatever the
/// zoom, which the pick index measures a cursor against at the size
/// drawn, so a pick on it selects the datum from near and from far.
#[test]
fn a_datum_is_drawn_and_picked_at_a_fixed_size_on_screen() {
    use pncad::geom_core::Point3;
    use viewer::camera::Camera;
    use viewer::input::ViewportSize;
    use viewer::pickindex::{PickIndex, PickKinds, PictureKey};
    use viewer::session::Hovered;
    let tol = Tol::witness();
    let doc = pncad::document::Doc::empty_derived("datum-drawn", tol);
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        })
        .made
        .expect("the op makes the datum");
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let drawn = viewer::sketch::committed(doc, ev, 1e-4, None);
    let datum_drawn = drawn
        .drawn
        .iter()
        .find(|d| d.node == datum)
        .expect("the datum is drawn");
    let display = session.display_view();
    let shown = viewer::sketch::shown_datum(datum_drawn, &display).expect("shown");
    assert_eq!(
        [shown.origin.x, shown.origin.y, shown.origin.z],
        [0.0; 3],
        "a datum at the world's origin is shown there"
    );
    let index = PickIndex::build(
        doc,
        ev,
        PictureKey::of(
            session.generation(),
            viewer::test_support::plate_delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("the datum indexes");
    let pane = ViewportSize {
        width_px: 1280.0,
        height_px: 720.0,
    };
    let aspect = pane.aspect().expect("a positive aspect");
    let px = |camera: &Camera, at: Point3<f64>| {
        let ndc = camera
            .project(at, aspect)
            .expect("projects")
            .expect("in front of the eye");
        pane.cursor_of([ndc[0], ndc[1]]).expect("a positive area")
    };
    let origin = Point3::new(0.0, 0.0, 0.0);
    for distance in [0.05, 50.0] {
        let camera = Camera::new(
            origin,
            distance,
            std::f64::consts::FRAC_PI_6,
            std::f64::consts::FRAC_PI_4,
            std::f64::consts::FRAC_PI_4,
            distance,
        )
        .expect("a camera");
        let view = viewer::screen::view_of(&camera, pane).expect("a view");
        let half = view
            .screen_metres_at(origin, viewer::sketch::DATUM_HALF_PX)
            .expect("a length");
        let square = &shown.sized(Some(view))[0];
        let corner = square[2];
        assert!(
            (corner.x - half).abs() < 1e-12 * half && (corner.y - half).abs() < 1e-12 * half,
            "from {distance} m the square's corner is {corner:?}, at {half} m: \
             DATUM_HALF_PX at the origin's depth"
        );
        let hovered = |at: Point3<f64>| {
            index
                .hovered_for(ev, &camera, pane, px(&camera, at), &display, PickKinds::Any)
                .expect("the pick answers")
        };
        let on_its_axis = Point3::new(0.9 * half, 0.0, 0.0);
        assert_eq!(
            hovered(on_its_axis),
            Some(Hovered::Datum(datum)),
            "from {distance} m a cursor on the drawn x axis picks the datum"
        );
        let past_it = Point3::new(4.0 * half, 0.0, 0.0);
        assert_eq!(
            hovered(past_it),
            None,
            "from {distance} m a cursor well past the drawn square picks nothing"
        );
        let seen = display.clone().seen_through(Some(view));
        for (what, lit) in ["selected", "hovered"]
            .into_iter()
            .zip(lit_reach(&index, &seen, datum))
        {
            assert!(
                (lit - half).abs() < 1e-6 * half,
                "from {distance} m the {what} datum is lit at the size drawn: {lit} against {half}"
            );
        }
    }
    // Seen through no view, it is drawn, picked and lit at a stated size.
    let unseen = viewer::sketch::DATUM_HALF_UNSEEN;
    let corner = shown.sized(None)[0][2];
    assert!(
        (corner.x - unseen).abs() < 1e-15 && (corner.y - unseen).abs() < 1e-15,
        "with no view the square's corner is at the stated half side: {corner:?}"
    );
    for lit in lit_reach(&index, &display, datum) {
        assert!(
            (lit - unseen).abs() < 1e-6 * unseen,
            "with no view the datum is lit at the stated size: {lit}"
        );
    }
    // Selected and hovered at once, it is marked as the selection alone.
    let both = viewer::marks::edge_overlay(
        &index,
        &display,
        &viewer::session::Selection::Node(datum),
        Some(&Hovered::Datum(datum)),
    );
    assert!(!both.selected_outline.is_empty() && both.hovered_outline.is_empty());
}

/// How far along `x` the marks of `datum` selected, and hovered, reach
/// under `display`: half the side its square is lit at, zero unlit.
fn lit_reach(
    index: &viewer::pickindex::PickIndex,
    display: &viewer::display::DisplayView,
    datum: pncad::document::RecipeNodeId,
) -> [f64; 2] {
    use viewer::session::{Hovered, Selection};
    let reach =
        |legs: &[[f32; 3]]| (legs.iter().map(|p| f64::from(p[0].abs()))).fold(0.0, f64::max);
    let marks = |selection: &Selection, hover: Option<&Hovered>| {
        viewer::marks::edge_overlay(index, display, selection, hover)
    };
    [
        reach(&marks(&Selection::Node(datum), None).selected_outline),
        reach(&marks(&Selection::None, Some(&Hovered::Datum(datum))).hovered_outline),
    ]
}

/// **A copy rests on a datum picked whole**: the placement editor on the
/// block's world copy, its bottom cap picked on the copy and a world
/// datum picked whole, mates the cap's plane to the datum's xy plane,
/// opposed to face it, even with the datum at all-zero values.
#[test]
fn a_datum_picked_whole_is_a_mates_far_side_through_its_role() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-far-side", tol);
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        })
        .made
        .expect("the op makes the datum");
    session.pump();
    let doc = session.doc();
    let copy = doc
        .placements()
        .into_iter()
        .find(|&p| {
            doc.copied_read(p)
                .is_some_and(|read| doc.operation_of(doc.through_sources(read).read) == Some(block))
        })
        .expect("the block's copy");
    let mut tool = crate::common::graph_picked(doc, copy).expect("the editor opens on the copy");
    tool.add_mate(VarKind::Plane);
    let bottom = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                doc,
                block,
                CapEnd::Start,
                geom_core::Tol::witness(),
            )],
        },
        node: copy,
        body: 0,
    };
    assert!(tool.pick(doc, bottom).is_none(), "the cap is taken");
    tool.pick_datum(doc, datum);
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("the copy's bundle proposes");
    let [mate] = &proposal.mates[..] else {
        panic!("one mate: {:?}", proposal.mates)
    };
    let own = RoleRead::through(
        Operand::Output {
            node: datum,
            port: 0,
        },
        PoseRole::Xy,
    );
    assert_eq!(
        (&mate.mate.to, mate.mate.sense()),
        (&own, Some(pncad::document::MateSense::Opposed)),
        "the far side is the datum's xy plane, opposed to face the cap"
    );
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
}

/// **A datum picked whole fills the split's and the mirror's plane**,
/// read through its xy plane, as a frame variable picked in the
/// variables list does.
#[test]
fn a_datum_picked_whole_is_a_plane_seats_plane_through_its_xy() {
    use viewer::combine::HeldPlane;
    use viewer::session::Selection;
    use viewer::tools::{ToolKind, Tools};
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-plane-seat", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum { space, seat: None })
        .made
        .expect("the op makes the datum");
    let doc = session.committed_doc();
    for kind in [ToolKind::Split, ToolKind::Mirror] {
        let mut tools = Tools::new();
        tools.open(kind);
        let notices = tools.feed(
            doc,
            Err(viewer::pickcache::NotIndexed::Absent),
            &[
                SessionOp::Select(Selection::Node(block)),
                SessionOp::Select(Selection::Node(datum)),
            ],
        );
        assert!(notices.is_empty(), "{kind:?}: both picks land: {notices:?}");
        let (body, plane) = match kind {
            ToolKind::Split => {
                let tool = tools.split().expect("the split is open");
                (tool.body(), tool.plane())
            }
            _ => {
                let tool = tools.mirror().expect("the mirror is open");
                (tool.body(), tool.plane())
            }
        };
        assert_eq!(body, Some(block), "{kind:?}: the block is the body");
        assert!(
            matches!(
                plane,
                Some(HeldPlane::Defined {
                    through: Some(PoseRole::Xy),
                    ..
                })
            ),
            "{kind:?}: the plane is the datum's frame through its xy: {plane:?}"
        );
    }
}

/// **A datum offset from a face** is its plane mate's far side slid along
/// the face's outward normal (the editor's offset row, `set_offset`):
/// the datum stands `0.005` above the block's top cap, its `z` the cap's
/// outward normal.
#[test]
fn a_datum_offset_from_a_face_stands_off_it_along_its_normal() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-offset", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let depth = viewer::test_support::BOSS_BLOCK[2];
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum { space, seat: None })
        .made
        .expect("the op makes the datum");
    let mut tool =
        PlacementEditor::edit(session.doc(), datum).expect("the editor opens on a datum");
    tool.add_mate(VarKind::Plane);
    let top = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    assert!(tool.pick(session.doc(), top).is_none(), "the pick is taken");
    tool.set_offset(0, Some(viewer::test_support::len(0.005)));
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("the datum's bundle proposes");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let (_, ev) = session.landed_pair().expect("landed");
    let Ok(value) = ev.usable(datum) else {
        panic!("the datum evaluates: {:?}", ev.stand(datum))
    };
    let pncad::document::ValuePayload::Datum(held) = &value.payload else {
        panic!("a datum's value is its frame: {:?}", value.payload)
    };
    let frame = held.frame();
    let origin = frame.origin();
    let z = frame.linear().c2;
    assert!(
        (origin.z - (depth + 0.005)).abs() < 1e-12,
        "the datum stands 0.005 above the cap at {depth}: {origin:?}"
    );
    assert!(
        (z.z - 1.0).abs() < 1e-12,
        "its z is the cap's outward normal: {z:?}"
    );
}

/// **The datum door's row stays focused across its landings**: every
/// pick fills its far side (create, then edit). The block's top picked
/// and landed, then its bottom picked: still one row, its far side
/// re-seated on the bottom.
#[test]
#[allow(clippy::result_large_err)]
fn the_datum_doors_row_takes_every_pick_across_its_landings() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-refocus", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum { space, seat: None })
        .made
        .expect("the op makes the datum");
    session.pump();
    let mut tool =
        PlacementEditor::edit(session.doc(), datum).expect("the editor opens on a datum");
    tool.add_mate(VarKind::Plane);
    let drawn = session.committed_doc().clone();
    let cap = |end| FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                &drawn,
                block,
                end,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    assert!(tool.pick(session.doc(), cap(CapEnd::End)).is_none());
    let (doc, ev) = session.landed_pair().expect("landed");
    let op = tool
        .offer(doc, ev, tol, |op| session.bundle_door(op))
        .unwrap_or_else(|| panic!("the datum's mate commits: {:?}", tool.pending()));
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let dropped = tool.landed(session.committed_doc());
    assert!(dropped.is_empty(), "{dropped:?}");
    assert_eq!(tool.active(), Some(0), "the datum's row stays focused");
    assert!(
        tool.pick(session.committed_doc(), cap(CapEnd::Start))
            .is_none()
    );
    assert_eq!(tool.rows().len(), 1, "still one row: {:?}", tool.rows());
    assert_eq!(
        tool.rows()[0]
            .side(pncad::document::MateSide::To)
            .pick(viewer::placement::MateSeat::One)
            .and_then(|held| held.pick().face())
            .map(|face| face.name.clone()),
        Some(cap(CapEnd::Start).name),
        "its far side re-seated on the bottom"
    );
}

/// **A datum picked whole stands through the frame's reconcile, and so
/// does the mate once landed and loaded, its line saying the datum as
/// the picks did**: the default set's guard that no per-frame read
/// rewrites a side.
#[test]
fn a_datum_side_stands_through_reconcile_and_reads_landed() {
    use pncad::document::{MateSide, Speaker};
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-side-reconciled", tol);
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        })
        .made
        .expect("the op makes the datum");
    session.pump();
    let doc = session.doc();
    let copy = doc
        .placements()
        .into_iter()
        .find(|&p| {
            doc.copied_read(p)
                .is_some_and(|read| doc.operation_of(doc.through_sources(read).read) == Some(block))
        })
        .expect("the block's copy");
    let mut tool = crate::common::graph_picked(doc, copy).expect("the editor opens on the copy");
    tool.add_mate(VarKind::Plane);
    let bottom = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                doc,
                block,
                CapEnd::Start,
                geom_core::Tol::witness(),
            )],
        },
        node: copy,
        body: 0,
    };
    assert!(tool.pick(doc, bottom).is_none(), "the cap is taken");
    tool.pick_datum(doc, datum);
    let before = tool.rows().to_vec();
    let events = tool.reconcile(
        session.committed_doc(),
        session.name_run().expect("a landed run"),
    );
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(tool.rows(), before, "reconcile leaves the datum side");
    assert_eq!(tool.rows()[0].side(MateSide::To).datum(), Some(datum));
    let picked = viewer::test_support::mate_line(&tool, 0, Speaker::of(session.committed_doc()));
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool.proposal(doc, ev, tol).expect("proposes");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let mut loaded = PlacementEditor::edit(session.committed_doc(), copy).expect("a placement");
    let rows = loaded.rows().to_vec();
    let events = loaded.reconcile(
        session.committed_doc(),
        session.name_run().expect("a landed run"),
    );
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(
        loaded.rows(),
        rows,
        "reconcile leaves a loaded mate as written"
    );
    for side in [MateSide::On, MateSide::To] {
        assert!(
            loaded.rows()[0].side(side).is_written(),
            "{side:?} as written"
        );
    }
    assert!(loaded.closing_loses().is_none() && loaded.pending().is_none());
    let line = viewer::test_support::mate_line(&loaded, 0, Speaker::of(session.committed_doc()));
    eprintln!("datum, picked: {picked}");
    eprintln!("datum, landed: {line}");
    assert_eq!(line, picked, "the landed mate reads as its picks did");
}

/// **An empty profile drawn on a datum's frame evaluates**, as the same
/// profile with a loop does, on a datum mated flush with a block's top
/// and stood off it, its frame off the space's origin. The datum's own
/// turn is decided over what its reader carries from the datum's origin
/// (`mate::value::Pending::carries`), so the profile's reach reaches the
/// verdict: a profile with no loop reaches nowhere, a reach of zero
/// (`eval::anchor::loops_reach`), and is not refused for want of extent.
#[test]
fn an_empty_profile_on_a_datums_frame_evaluates() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("empty-on-a-datum", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let mut session = DocSession::inline(doc, tol);
    let datum = session
        .perform(SessionOp::AddDatum { space, seat: None })
        .made
        .expect("the op makes the datum");
    let mut tool =
        PlacementEditor::edit(session.doc(), datum).expect("the editor opens on a datum");
    tool.add_mate(VarKind::Plane);
    let top = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    assert!(tool.pick(session.doc(), top).is_none(), "the pick is taken");
    tool.set_offset(0, Some(viewer::test_support::len(0.005)));
    session.pump();
    let (doc, ev) = session.landed_pair().expect("landed");
    let proposal = tool
        .proposal(doc, ev, tol)
        .expect("the datum's bundle proposes");
    let outcome = session.perform(proposal.op());
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let doc = session.committed_doc().clone();
    let own = doc.output(datum, 0).expect("a datum defines its frame");
    for loops in [
        Vec::new(),
        vec![crate::common::circle_at([0.0, 0.0], 0.003).into()],
    ] {
        let empty = loops.is_empty();
        let (doc, profile) = crate::common::inserted(
            &doc,
            Node::Profile(pncad::document::ProfileProgram {
                loops,
                ids: Vec::new(),
                on: Some(pncad::document::DrawnOn {
                    frame: Operand::Var(own),
                    faces: Vec::new(),
                }),
            }),
            tol,
        );
        let ev = editor_core::test_support::evaluate::<f64>(
            &doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            tol,
        );
        let Some(value) = ev.value(profile) else {
            panic!(
                "empty {empty}: {:?}",
                ev.node_error(profile).map(|e| e.kind.to_string())
            )
        };
        let pncad::document::ValuePayload::Profile(drawn) = &value.payload else {
            panic!("a profile's value is a profile: {:?}", value.payload)
        };
        let origin = drawn.drawn_frame().expect("drawn on a frame").origin();
        let top = viewer::test_support::BOSS_BLOCK[2] + 0.005;
        assert!(
            (origin.z - top).abs() < 1e-12,
            "empty {empty}: the frame stands on the datum, off the space's origin: {origin:?}"
        );
    }
}

/// **A plane made on a face is one step**: the datum and the mate seating
/// it, the bundle the editor would write for that face in a step of its
/// own; and the editor opens on that mate, holding nothing. Red where the
/// seat is a second step, or writes another bundle.
#[test]
fn a_plane_made_on_a_face_is_seated_in_the_step_that_makes_it() {
    let tol = Tol::witness();
    let (doc, block, _) = viewer::test_support::boss_on_block("datum-seated", tol);
    let space = doc.node_space(block).expect("the block is in its space");
    let top = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                &doc,
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: block,
        body: 0,
    };
    let bundle = |session: &DocSession, datum| {
        session
            .doc()
            .node(datum)
            .and_then(Node::bundle)
            .expect("a placement")
            .iter()
            .map(|constraint| constraint.kind.clone())
            .collect::<Vec<_>>()
    };

    let mut apart = DocSession::inline(doc.clone(), tol);
    let datum = apart
        .perform(SessionOp::AddDatum { space, seat: None })
        .made
        .expect("made");
    apart.pump();
    let mut tool = PlacementEditor::edit(apart.doc(), datum).expect("the editor opens");
    tool.add_mate(VarKind::Plane);
    assert!(tool.pick(apart.doc(), top.clone()).is_none(), "taken");
    let (landed, ev) = apart.landed_pair().expect("landed");
    let op = tool.proposal(landed, ev, tol).expect("proposes").op();
    assert!(apart.perform(op).refusal.is_none());

    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let states = session.history().len();
    let op = SessionOp::AddDatum {
        space,
        seat: Some(Box::new(DatumSeat {
            kind: VarKind::Plane,
            face: top.clone(),
        })),
    };
    let made = session.perform(op.clone()).made.expect("made");
    assert_eq!(session.history().len(), states + 1, "one step");
    assert_eq!(made, datum, "the same document, the same id");
    assert_eq!(bundle(&session, made), bundle(&apart, datum));

    let mut tools = viewer::tools::Tools::new();
    tools.awaiting_datum(VarKind::Plane, Some(top));
    let dropped = tools.answered(&op, Some(made), true, session.committed_doc());
    assert!(
        dropped.is_empty(),
        "a datum made drops nothing: {dropped:?}"
    );
    let tool = tools.placement().expect("the editor opened");
    assert_eq!(tool.rows().len(), 1, "on the mate that seats it");
    assert_eq!(tool.active(), Some(0), "which the next pick re-seats");
    assert!(tool.closing_loses().is_none(), "holding nothing");
}

/// **A new space selected is the space a datum goes in**: it stands in
/// none, and names its own.
#[test]
fn a_datum_made_with_a_space_selected_goes_in_that_space() {
    let tol = Tol::witness();
    let doc = pncad::document::Doc::empty_derived("datum-in-a-space", tol);
    let (doc, node) = viewer::test_support::inserted(&doc, Node::Space, tol);
    let own = *doc.outputs(node).first().expect("a space defines itself");
    let standing = viewer::world::RunStanding::healthy();
    assert_eq!(viewer::world::datum_space(&doc, &standing, node), Ok(own));
}
