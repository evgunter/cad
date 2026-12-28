//! **Cursor in, selection out** — the viewport-selection unit's
//! headless half.
//!
//! Everything about picking except the pixels is a value here: the
//! un-projection is a camera operation, the ray path is the shipped
//! hit-test service, the id buffer's alphabet is a pure function pair,
//! and the selection is a typed layer-3 value the panels and the
//! viewport share. So the rows below drive synthetic cursors through
//! the same functions the application drives and assert on the
//! selection state and the names that came out.
//!
//! What is NOT here, and cannot be: the GPU pass itself. Its geometry
//! is checked through [`viewer::cursor_projection`] — the transform
//! that decides which pixel it samples — and the rest is issue #1097's
//! hardware checklist.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use crate::common::plate_index;

use std::collections::BTreeMap;

use pncad::document::{Doc, Evaluation, Node, ProfileProgram, RecipeNodeId, TargetAxis};
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::select::{HitTestError, Ray, Resolution};
use viewer::camera::Camera;
use viewer::display::DisplayView;
use viewer::input::{Binding, InputMap, PickAction, PointerButton, ViewportEvent, ViewportSize};
use viewer::narrowing::Narrow;
use viewer::pickindex::{IdMap, PatchId, PickIndex, PictureKey};
use viewer::scene::{self, PLATE_EXTENT};
use viewer::session::{DocSession, Hovered, Selection, SessionOp, Standing};
use viewer::{cursor_projection, input, marks};

/// A session over the spike plate, evaluated and landed.
fn plate_session(tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    (session, extrude)
}

/// The landed evaluation, for the doors that take one.
fn eval_of(session: &DocSession) -> &Evaluation<f64> {
    session.evaluation().expect("an evaluation has landed")
}

/// A row of `count` small blocks, each member read and placed (A10,
/// D10) — the fixture for the rows that need SEVERAL drawn bodies of
/// one feature, and for the count edit that consumes one of them.
///
/// Answers the document, the extrude node, the family's placement and
/// the members' world copies, in member order.
fn patterned_blocks(
    tol: Tol,
    count: i64,
) -> (
    Doc<ProfileProgram>,
    RecipeNodeId,
    RecipeNodeId,
    Vec<RecipeNodeId>,
) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui2-pattern", tol);
    let (doc, profile) = common::square_profile(&doc, 0.02, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, pattern) = common::row_of_copies(&doc, extrude, count, (TargetAxis::X, 0.05), tol);
    let (doc, copies) = (0..count).fold((doc, Vec::new()), |(doc, mut copies), at| {
        let (doc, member) = common::member_read(&doc, pattern, at, tol);
        let (doc, copy) = common::placed(&doc, member, tol);
        copies.push(copy);
        (doc, copies)
    });
    (doc, extrude, pattern, copies)
}

// --- the un-projection --------------------------------------------

#[test]
fn a_projected_point_unprojects_to_the_ray_through_it() {
    let viewport = ViewportSize {
        width_px: 1280.0,
        height_px: 720.0,
    };
    let aspect = viewport.aspect().expect("a positive aspect");
    let camera = common::framed(aspect);
    let bounds = common::plate_bounds();
    for point in common::corners(&bounds) {
        let ndc = camera
            .project(point, aspect)
            .expect("the projection is defined")
            .expect("a framed corner is in front of the eye");
        // NDC → the pixel the cursor would be at, `+y` down.
        let cursor = viewport
            .cursor_of([ndc[0], ndc[1]])
            .expect("a positive area");
        let ray = camera
            .ray_through(cursor, viewport)
            .expect("a cursor inside the viewport un-projects");
        let to_point = point - ray.origin;
        // The point lies on the ray: no perpendicular component, and
        // in front of the eye rather than behind it.
        let along = ray.dir.dot(to_point);
        assert!(along > 0.0, "the point is in front of the eye");
        let perpendicular = to_point - ray.dir * along;
        let residual = perpendicular.dot(perpendicular).sqrt();
        assert!(
            residual < 1.0e-12 * along.max(1.0),
            "the un-projected ray misses its own projected point by {residual}"
        );
    }
}

#[test]
fn the_pane_centre_unprojects_to_the_view_axis() {
    let viewport = ViewportSize {
        width_px: 800.0,
        height_px: 600.0,
    };
    let camera = common::framed(viewport.aspect().expect("a positive aspect"));
    let ray = camera
        .ray_through([400.0, 300.0], viewport)
        .expect("the centre un-projects");
    let forward = camera.forward();
    for (got, want) in [
        (ray.dir.x, forward.x),
        (ray.dir.y, forward.y),
        (ray.dir.z, forward.z),
    ] {
        assert!((got - want).abs() < 1.0e-12, "{got} vs {want}");
    }
}

#[test]
fn a_viewport_with_no_area_and_a_non_finite_cursor_are_both_refused() {
    let camera = common::framed(1.0);
    let empty = ViewportSize {
        width_px: 0.0,
        height_px: 600.0,
    };
    assert!(camera.ray_through([1.0, 1.0], empty).is_err());
    let viewport = ViewportSize {
        width_px: 800.0,
        height_px: 600.0,
    };
    assert!(camera.ray_through([f64::NAN, 1.0], viewport).is_err());
}

// --- the id mapping ------------------------------------------------

#[test]
fn every_id_round_trips_to_the_patch_it_names() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let ids = index.ids();
    assert!(ids.len() >= 3, "the plate draws at least three patches");
    for id in ids.ids() {
        let key = ids.key_of(id).expect("an assigned id names a patch");
        assert_eq!(ids.id_of(key), Some(id), "the round trip is the identity");
    }
}

#[test]
fn distinct_patches_never_share_an_id_across_bodies() {
    let tol = Tol::witness();
    let (doc, _extrude, _pattern, copies) = patterned_blocks(tol, 3);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let ids = index.ids();

    let mut drawn = std::collections::BTreeSet::new();
    let mut seen_ids = std::collections::BTreeSet::new();
    for id in ids.ids() {
        let key = ids.key_of(id).expect("an assigned id names a patch");
        assert_eq!(key.body, 0, "a copy is one body");
        drawn.insert(key.node);
        assert!(seen_ids.insert(id), "ids are distinct");
    }
    assert_eq!(
        drawn.into_iter().collect::<Vec<_>>(),
        copies,
        "three copies, three drawn parts"
    );
    // The collision the id map exists to make impossible: two patches
    // at the same position in DIFFERENT bodies must not answer to one
    // id.
    let first: Vec<Option<u32>> = copies
        .iter()
        .map(|&node| {
            ids.id_of(PatchId {
                node,
                body: 0,
                patch: 0,
            })
        })
        .collect();
    assert!(
        first.iter().all(Option::is_some),
        "patch 0 of every copy is drawn"
    );
    let distinct: std::collections::BTreeSet<_> = first.iter().collect();
    assert_eq!(distinct.len(), first.len(), "one id per copy's patch 0");
}

#[test]
fn nothing_is_reserved_and_a_repeated_patch_is_refused() {
    let key = PatchId {
        node: RecipeNodeId::new(0, 1),
        body: 0,
        patch: 0,
    };
    let map = IdMap::build([key]).expect("one key assigns");
    assert_eq!(map.key_of(IdMap::NOTHING), None, "0 names no patch");
    assert_eq!(map.id_of(key), Some(1), "ids start at 1");
    assert!(
        IdMap::build([key, key]).is_err(),
        "a repeated patch is a pairing bug, not a deduplication"
    );
}

#[test]
fn re_indexing_one_generation_gives_the_same_ids() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let first = plate_index(&session);
    let second = plate_index(&session);
    assert_eq!(
        first.ids(),
        second.ids(),
        "the same evaluation at the same delta re-tessellates to the same id map"
    );
}

// --- the ray path --------------------------------------------------

#[test]
fn a_ray_down_the_hole_axis_is_a_typed_miss() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let [width, depth, _] = PLATE_EXTENT;
    let hit = index
        .pick(
            eval_of(&session),
            &common::down_at(width * 0.5, depth * 0.5),
        )
        .expect("the hit test does not refuse");
    assert!(
        hit.is_none(),
        "the hole's axis meets no triangle — a typed miss, not an error"
    );
}

#[test]
fn a_ray_onto_the_top_face_names_it_and_the_name_resolves() {
    let tol = Tol::witness();
    let (session, extrude) = plate_session(tol);
    let index = plate_index(&session);
    let hit = index
        .pick(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("the hit test does not refuse")
        .expect("a ray onto the plate hits it");
    assert_eq!(
        hit.node,
        common::copy_of(session.committed_doc(), extrude),
        "the plate's drawn copy is the extrude's placement"
    );
    let (doc, eval) = session.landed_pair().expect("a landed pair");
    assert!(
        matches!(
            viewer::nodes::pick_resolution(doc, eval, hit.node, hit.body, &hit.name),
            Resolution::Resolved(_)
        ),
        "a just-picked name resolves in the run it was picked from"
    );
    let [_, _, thickness] = PLATE_EXTENT;
    assert!(
        (hit.point.z - thickness).abs() < 1.0e-9,
        "the nearest hit is the TOP face, not the bottom one"
    );
}

#[test]
fn two_cursors_on_one_face_agree_and_a_wall_is_a_different_face() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let eval = eval_of(&session);
    let a = index
        .pick(eval, &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");
    let b = index
        .pick(eval, &common::down_at(0.05, 0.03))
        .expect("no refusal")
        .expect("a hit");
    assert_eq!(a.name, b.name, "one planar cap face, two cursors");

    let wall = at_the_wall();
    let side = index
        .pick(eval, &wall)
        .expect("no refusal")
        .expect("a hit on the wall");
    assert_ne!(a.name, side.name, "a wall is not the cap");
}

#[test]
fn the_ray_paths_answer_is_the_id_maps_inverse() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let hit = index
        .pick(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");
    // The id path, inverted: the name the RAY answered is drawn under
    // some id, and that id names a patch whose own name is the same.
    // This is the headless expression of "where both paths answer the
    // same query, they agree".
    let ids = index.ids_of(&hit.name);
    assert!(!ids.is_empty(), "the picked face is drawn under some id");
    for id in ids {
        let key = index
            .ids()
            .key_of(*id)
            .expect("a drawn id names a drawn patch");
        assert_eq!(key.node, hit.node);
        assert_eq!(key.body, hit.body);
        let name = index.name_of(*id).expect("the face is named");
        assert_eq!(*name, hit.name, "the id map inverts to the ray's answer");
    }
}

#[test]
fn the_id_passs_transform_samples_the_pixel_the_ray_was_cast_through() {
    // The GPU pass renders into a 1×1 target through
    // `cursor_projection`. If that transform is right, the world point
    // the ray path hit lands at the CENTRE of that target — which is
    // the geometric half of the two paths agreeing, checkable with no
    // GPU.
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let viewport = ViewportSize {
        width_px: 1024.0,
        height_px: 768.0,
    };
    let aspect = viewport.aspect().expect("a positive aspect");
    let camera = common::framed(aspect);
    // A cursor aimed at a point that is certainly on the plate's top
    // face: derived from the projection rather than guessed, so the row
    // tests the transform and not the framing.
    let ndc_of_target = camera
        .project(Point3::new(0.008, 0.006, PLATE_EXTENT[2]), aspect)
        .expect("defined")
        .expect("in front of the eye");
    let cursor = viewport
        .cursor_of([ndc_of_target[0], ndc_of_target[1]])
        .expect("a positive area");
    let ray = camera
        .ray_through(cursor, viewport)
        .expect("the cursor un-projects");
    let hit = index
        .pick(eval_of(&session), &ray)
        .expect("no refusal")
        .expect("the cursor is aimed at a point on the plate");

    let vp = camera
        .view_projection_f32(aspect)
        .expect("the projection is defined");
    let extent = [viewport.width_px, viewport.height_px]
        .narrow()
        .expect("a viewport of ordinary size");
    let ndc = viewport
        .ndc_of(cursor)
        .expect("a positive area")
        .narrow()
        .expect("an ordinary cursor");
    let sampled = cursor_projection(&vp, ndc, extent);
    let clip = mul_point(&sampled, hit.point);
    assert!(clip[3] > 0.0, "the hit is in front of the eye");
    // Within half a target pixel of the centre: the target is one
    // pixel wide, so its whole extent is ±1 in this space.
    assert!(
        (clip[0] / clip[3]).abs() < 1.0 && (clip[1] / clip[3]).abs() < 1.0,
        "the hit point lands inside the sampled pixel: {clip:?}"
    );

    // **The centre alone is the transform's FIXED POINT**, where every
    // scale and every sign is invisible — the row above stayed green
    // under `* -sx` and under `* (sy * 100.0)`. What pins those is the
    // pixel's WIDTH and its ORIENTATION.
    //
    // The hit point does not move; the SAMPLED WINDOW does. So moving
    // the cursor one pixel RIGHT slides the window right and the fixed
    // point lands one whole target-width LEFT (`x ≈ −2`, the target
    // spanning ±1) — and one pixel DOWN slides the window down, which
    // in the `+y`-up device frame puts the point ABOVE centre
    // (`y ≈ +2`). Both the magnitude and both signs are asserted:
    // magnitude catches a wrong scale, sign catches a flipped axis.
    for (step_px, want) in [([1.0, 0.0], [-2.0, 0.0]), ([0.0, 1.0], [0.0, 2.0])] {
        let moved = [cursor[0] + step_px[0], cursor[1] + step_px[1]];
        let ndc_moved = viewport.ndc_of(moved).expect("a positive area");
        let shifted =
            cursor_projection(&vp, ndc_moved.narrow().expect("an ordinary cursor"), extent);
        let at = mul_point(&shifted, hit.point);
        assert!(at[3] > 0.0);
        let got = [at[0] / at[3], at[1] / at[3]];
        assert!(
            (got[0] - want[0]).abs() < 0.25 && (got[1] - want[1]).abs() < 0.25,
            "a one-pixel cursor step should move the sample by {want:?}, \
             got {got:?} — a scale or a sign is wrong"
        );
    }
}

/// A column-major matrix applied to a world point.
fn mul_point(m: &[[f32; 4]; 4], p: Point3<f64>) -> [f32; 4] {
    let [x, y, z] = p.narrow().expect("a point the seam draws");
    let v = [x, y, z, 1.0];
    let mut out = [0.0f32; 4];
    for (row, slot) in out.iter_mut().enumerate() {
        *slot = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row] * v[3];
    }
    out
}

// --- the selection-op fold -----------------------------------------

/// A viewport whose pixels are the cursor coordinates the rows below
/// use, and the camera framed on it.
fn viewport_and_camera() -> (ViewportSize, Camera) {
    let viewport = ViewportSize {
        width_px: 1024.0,
        height_px: 768.0,
    };
    let camera = common::framed(viewport.aspect().expect("a positive aspect"));
    (viewport, camera)
}

#[test]
fn the_primary_button_is_the_select_binding_and_moves_no_camera() {
    let map = InputMap::default();
    assert!(
        map.bindings.contains(&Binding::Click {
            button: PointerButton::Primary
        }),
        "the default table binds the primary click"
    );
    let click = ViewportEvent::Click {
        button: PointerButton::Primary,
        pos_px: [10.0, 20.0],
    };
    let (viewport, camera) = viewport_and_camera();
    assert_eq!(map.map(&click, viewport, &camera), None, "no camera move");
    assert_eq!(map.pick(&click), Some(PickAction::Select([10.0, 20.0])));
    // A click on a button that is not the select binding picks nothing.
    let other = ViewportEvent::Click {
        button: PointerButton::Middle,
        pos_px: [10.0, 20.0],
    };
    assert_eq!(map.pick(&other), None);
}

#[test]
fn an_event_stream_selects_a_face_and_a_click_on_nothing_clears_it() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let index = plate_index(&session);
    let (viewport, camera) = viewport_and_camera();
    let map = InputMap::default();

    // A cursor onto the plate's near corner region, found by projecting
    // a point that is on the body and off the hole.
    let aspect = viewport.aspect().expect("a positive aspect");
    let on_face = Point3::new(0.005, 0.005, PLATE_EXTENT[2]);
    let ndc = camera
        .project(on_face, aspect)
        .expect("defined")
        .expect("in front of the eye");
    let cursor = viewport
        .cursor_of([ndc[0], ndc[1]])
        .expect("a positive area");
    // Far outside the pane: the ray leaves the frustum and meets
    // nothing, which is the "click on empty space" case.
    let empty = [-4000.0, -4000.0];

    let events = [
        ViewportEvent::Click {
            button: PointerButton::Primary,
            pos_px: cursor,
        },
        ViewportEvent::Hover { pos_px: cursor },
    ];
    let actions = input::pick_stream(&map, &events);
    assert_eq!(actions.len(), 2, "a click and a hover, in that order");
    for action in actions {
        let op = index
            .op_for(eval_of(&session), &camera, viewport, action)
            .expect("the cursor un-projects and the hit test does not refuse");
        session.perform(op);
    }
    let face = session
        .selection()
        .face()
        .expect("the click selected a face")
        .clone();
    assert_eq!(face.node, common::copy_of(session.committed_doc(), extrude));
    assert_eq!(
        session.hover().and_then(|h| h.name().cloned()),
        Some(face.name.clone()),
        "the hover names the same face the click did"
    );

    let clear = index
        .op_for(
            eval_of(&session),
            &camera,
            viewport,
            PickAction::Select(empty),
        )
        .expect("an off-model cursor is a miss, not a refusal");
    session.perform(clear);
    assert_eq!(
        *session.selection(),
        Selection::None,
        "a click that hits nothing clears the selection"
    );
}

#[test]
fn hovering_never_touches_the_selection_and_leaving_clears_only_the_hover() {
    let tol = Tol::witness();
    let (mut session, _) = plate_session(tol);
    let index = plate_index(&session);
    let (viewport, camera) = viewport_and_camera();

    let aspect = viewport.aspect().expect("a positive aspect");
    let ndc = camera
        .project(Point3::new(0.005, 0.005, PLATE_EXTENT[2]), aspect)
        .expect("defined")
        .expect("in front");
    let cursor = viewport
        .cursor_of([ndc[0], ndc[1]])
        .expect("a positive area");
    let eval_ptr = eval_of(&session);
    let select = index
        .op_for(eval_ptr, &camera, viewport, PickAction::Select(cursor))
        .expect("no refusal");
    session.perform(select);
    let selected = session.selection().clone();
    assert!(matches!(selected, Selection::Face(_)));

    // Hover somewhere else, then leave.
    let elsewhere = index
        .op_for(
            eval_of(&session),
            &camera,
            viewport,
            PickAction::Hover([-4000.0, -4000.0]),
        )
        .expect("no refusal");
    session.perform(elsewhere);
    assert_eq!(session.hover(), None, "a hover onto nothing is no hover");
    assert_eq!(*session.selection(), selected, "the selection is untouched");

    let leave = index
        .op_for(eval_of(&session), &camera, viewport, PickAction::ClearHover)
        .expect("clearing the hover needs no ray");
    session.perform(leave);
    assert_eq!(session.hover(), None);
    assert_eq!(*session.selection(), selected);
}

#[test]
fn selecting_twice_keeps_exactly_one_selection() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let index = plate_index(&session);
    let cap = index
        .face_at(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");
    let wall = index
        .face_at(eval_of(&session), &at_the_wall())
        .expect("no refusal")
        .expect("a hit");
    assert_ne!(cap.name, wall.name);

    session.perform(SessionOp::Select(Selection::Face(cap)));
    session.perform(SessionOp::Select(Selection::Face(wall.clone())));
    // Single-select: the second pick REPLACES the first. There is no
    // set here and nothing accumulates.
    assert_eq!(*session.selection(), Selection::Face(wall));
    assert_eq!(session.selection().node(session.doc()), Some(extrude));
}

// --- one selection value, two panels -------------------------------

#[test]
fn a_face_pick_selects_the_owning_node_in_the_tree() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let index = plate_index(&session);
    let face = index
        .face_at(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");
    session.perform(SessionOp::Select(Selection::Face(face)));

    // What the recipe graph highlights, and what the property panel
    // shows rows for, are both this one inversion.
    assert_eq!(session.selection().node(session.doc()), Some(extrude));
    assert!(
        session.node_rows().iter().any(|row| row.id == extrude),
        "the owning node is a row in the graph"
    );
    assert!(
        !session.slot_rows().is_empty(),
        "the property panel shows the owning feature's slots"
    );
}

#[test]
fn a_tree_selection_needs_no_viewport_pick() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    assert_eq!(session.selection().node(session.doc()), Some(extrude));
    assert_eq!(session.selection().face(), None, "no face is implied");
    assert!(!session.slot_rows().is_empty());
    assert!(session.standing().live());
}

#[test]
fn the_highlight_is_a_function_of_the_scene_and_the_selection() {
    let tol = Tol::witness();
    let (mut session, _) = plate_session(tol);
    let index = plate_index(&session);
    let face = index
        .face_at(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");

    let nothing = marks::highlight(&index, &Selection::None, None);
    assert_eq!(nothing.selected, IdMap::NOTHING);
    assert_eq!(nothing.hovered, IdMap::NOTHING);

    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    session.perform(SessionOp::Hover(Some(Hovered::Face(face.clone()))));
    let lit = marks::highlight(&index, session.selection(), session.hover());
    assert_ne!(lit.selected, IdMap::NOTHING, "the selected patch is marked");
    assert_eq!(lit.hovered, lit.selected, "the same patch is under both");
    assert_eq!(
        index.ids_of(&face.name).first().copied(),
        Some(lit.selected),
        "the mark is the id the name is drawn under"
    );

    // Recomputing from the same inputs gives the same answer, which is
    // what "pure function" means here and why no widget retains it.
    assert_eq!(
        lit,
        marks::highlight(&index, session.selection(), session.hover())
    );
}

// --- survival ------------------------------------------------------

#[test]
fn deleting_the_selected_feature_leaves_a_typed_unresolved_selection() {
    let tol = Tol::witness();
    let (doc, _extrude, pattern, copies) = patterned_blocks(tol, 2);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    let face = index
        .face_at(eval_of(&session), &common::down_at(0.01, 0.01))
        .expect("no refusal")
        .expect("the first block is under this ray");
    assert_eq!(face.node, copies[0], "the first copy is hit");
    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(session.standing().live());

    let outcome = session.perform(SessionOp::DeleteNode { node: pattern });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();

    // No crash, no silent clear: the selection is still the name that
    // was picked, and its standing says it denotes nothing.
    assert_eq!(session.selection().face(), Some(&face));
    let standing = session.standing();
    assert!(!standing.live(), "a deleted feature's face is not live");
    assert!(
        standing.unresolved().is_some(),
        "the failure is a typed verdict, not an absence: {standing:?}"
    );
    assert!(
        session.slot_rows().is_empty(),
        "dependent affordances are off"
    );
}

#[test]
fn a_structural_edit_that_consumes_the_selected_face_leaves_it_unresolved() {
    let tol = Tol::witness();
    let (doc, _extrude, pattern, copies) = patterned_blocks(tol, 3);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    // The third instance sits two spacings along +x.
    let face = index
        .face_at(eval_of(&session), &common::down_at(0.11, 0.01))
        .expect("no refusal")
        .expect("the third block is under this ray");
    assert_eq!(face.node, copies[2], "the third copy is hit");
    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(session.standing().live());

    // The count edit that consumes it: two members, no third.
    let outcome = session.perform(common::recount_op(&session, pattern, 2));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();

    assert_eq!(session.selection().face(), Some(&face));
    let standing = session.standing();
    assert!(
        !standing.live(),
        "the consumed face is not live: {standing:?}"
    );
    assert!(standing.unresolved().is_some());
}

#[test]
fn undo_across_the_selections_birth_leaves_it_unresolved() {
    let tol = Tol::witness();
    let (doc, _extrude, pattern, _copies) = patterned_blocks(tol, 2);
    let mut session = DocSession::inline(doc, tol);
    session.pump();

    // Grow the pattern and place its third copy, then pick a face that
    // exists only because of those edits — the selection is BORN here.
    session.perform(common::recount_op(&session, pattern, 3));
    common::session_insert(
        &mut session,
        SessionOp::AddPart {
            of: pattern,
            select: viewer::session::PartSelectSpec::Instance(2),
        },
    );
    session.pump();
    let index = plate_index(&session);
    let face = index
        .face_at(eval_of(&session), &common::down_at(0.11, 0.01))
        .expect("no refusal")
        .expect("the third block exists now");
    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(session.standing().live());

    session.perform(SessionOp::Undo);
    session.pump();
    assert_eq!(session.selection().face(), Some(&face));
    let standing = session.standing();
    assert!(
        !standing.live(),
        "undoing past the selection's birth un-resolves it: {standing:?}"
    );
    assert!(standing.unresolved().is_some());

    // And redoing brings it back: the selection was never destroyed,
    // so nothing has to be re-picked.
    session.perform(SessionOp::Redo);
    session.pump();
    assert!(
        session.standing().live(),
        "the name resolves again once its referent is back"
    );
}

/// **A held node id is judged by the document in hand**
/// (`crates/editor-core/IDENTITY.md`, DI1): undoing past its mint makes
/// it foreign and redoing restores it; on a sibling branch a different
/// insert leaves it foreign, and the identical one mints it again.
#[test]
fn a_held_node_is_foreign_on_a_sibling_branch_until_the_identical_insert() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("held-across-branches", tol);
    let (doc, profile) = common::square_profile(&doc, 0.02, tol);
    let mut session = DocSession::inline(doc, tol);
    let extrude = |session: &mut DocSession, depth: f64| {
        common::session_insert(
            session,
            SessionOp::AddExtrude {
                profile,
                distance: common::len(depth),
            },
        )
    };
    let step = |session: &mut DocSession, op: SessionOp| {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    };
    // Whether the document in hand minted the held node, and whether
    // the selection holding it is live.
    let held = |session: &DocSession, node: RecipeNodeId| {
        assert_eq!(
            session.selection(),
            &Selection::Node(node),
            "the hold itself never moves"
        );
        (
            session.committed_doc().has_minted(node),
            session.standing().live(),
        )
    };

    let picked = extrude(&mut session, 0.01);
    step(&mut session, SessionOp::Select(Selection::Node(picked)));
    assert_eq!(held(&session, picked), (true, true));

    step(&mut session, SessionOp::Undo);
    assert_eq!(held(&session, picked), (false, false), "undone: foreign");
    step(&mut session, SessionOp::Redo);
    assert_eq!(held(&session, picked), (true, true), "redone: restored");

    step(&mut session, SessionOp::Undo);
    let other = extrude(&mut session, 0.02);
    assert_ne!(other, picked, "a different insert mints a different id");
    assert_eq!(
        held(&session, picked),
        (false, false),
        "the sibling branch never minted the held id"
    );

    step(&mut session, SessionOp::Undo);
    let again = extrude(&mut session, 0.01);
    assert_eq!(again, picked, "the identical insert mints the same id");
    assert_eq!(held(&session, picked), (true, true));
}

#[test]
fn a_selection_with_no_evaluation_behind_it_is_not_reported_as_live() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    // A name that never came from a pick: the standing machinery must
    // answer, not panic, and "cannot tell" is not "yes".
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    assert!(matches!(session.standing(), Standing::Node { .. }));
    assert!(session.standing().live());
    let deleted = session.perform(SessionOp::DeleteNode { node: extrude });
    assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    assert!(
        !session.standing().live(),
        "a node selection survives the node's deletion as a dead standing"
    );
}

// --- generation invalidation ---------------------------------------

#[test]
fn a_pick_index_from_an_older_generation_is_not_current() {
    let tol = Tol::witness();
    let (doc, _extrude, pattern, _copies) = patterned_blocks(tol, 2);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    assert!(
        index.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            common::plate_delta(),
            viewer::world::Shown::none()
        ))),
        "freshly built, it describes the run on screen"
    );

    session.perform(common::recount_op(&session, pattern, 3));
    session.pump();
    assert!(
        !index.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            common::plate_delta(),
            viewer::world::Shown::none()
        ))),
        "a re-evaluation invalidates the index — it is DISCARDED, not repaired"
    );
    // A different display tolerance invalidates it too: the parts are
    // the tessellations the picture is drawn from.
    let coarser = common::plate_delta().scaled(2.0).expect("a positive delta");
    let rebuilt = plate_index(&session);
    assert!(
        rebuilt.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            common::plate_delta(),
            viewer::world::Shown::none()
        )))
    );
    assert!(
        !rebuilt.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            coarser,
            viewer::world::Shown::none()
        )))
    );
}

#[test]
fn the_index_and_the_picture_are_one_tessellation() {
    let tol = Tol::witness();
    let (session, _) = plate_session(tol);
    let index = plate_index(&session);
    let scene = index.scene().expect("the index draws");
    let triangles: usize = index
        .parts()
        .iter()
        .map(|part| {
            part.mesh()
                .patches
                .iter()
                .map(|patch| patch.triangles.len())
                .sum::<usize>()
        })
        .sum();
    assert_eq!(
        scene.positions().len(),
        triangles * 3,
        "the drawn corners are the indexed triangles' corners"
    );
    assert_eq!(scene.ids().len(), scene.positions().len());
    // Every drawn corner carries the id of a patch this index holds.
    for id in scene.ids() {
        assert!(
            index.ids().key_of(*id).is_some(),
            "a drawn corner's id names a patch"
        );
    }
    assert_eq!(
        scene.stats().faces,
        index.ids().len(),
        "one id per drawn patch"
    );
}

#[test]
fn a_product_scene_carries_no_ids_and_is_therefore_unpickable() {
    // The startup scene, drawn from the gathered product before the
    // first evaluation lands: its patches belong to the aggregate and
    // to no node, so nothing in it is addressable.
    let tol = Tol::witness();
    let (doc, _) = scene::plate_with_hole(tol).expect("the plate authors");
    let scene = scene::scene_of(&doc, common::plate_delta(), tol).expect("the plate tessellates");
    assert!(!scene.ids().is_empty());
    assert!(
        scene.ids().iter().all(|id| *id == IdMap::NOTHING),
        "an unowned part draws under no id"
    );
}

// --- moved and unmoved copies in one pick -------------------------

/// **Two identical boxes, each placed, at one place.**
///
/// The display view is what separates them: a copy it free-moves is
/// drawn under that move, the other as it stands, and both are offered
/// to one `pick_face` call. So this one document offers a tie on the
/// unmoved copy (a ray across a top rim edge meets the top face and the
/// wall under it) and a second copy the view can put anywhere along
/// the ray.
///
/// Answers the document and the two placements, the drawn copies.
fn two_boxes(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui2-two-roots", tol);
    let box_of = |doc: &Doc<ProfileProgram>| {
        let (doc, profile) = common::square_profile(doc, 0.02, tol);
        let (doc, extrude) = common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        common::placed(&doc, extrude, tol)
    };
    let (doc, first) = box_of(&doc);
    let (doc, second) = box_of(&doc);
    (doc, first, second)
}

/// The index for a document, at this file's display tolerance.
fn indexed(doc: Doc<ProfileProgram>, tol: Tol) -> (DocSession, PickIndex) {
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = plate_index(&session);
    (session, index)
}

/// A ray along +x at the plate's mid-depth and mid-thickness: it
/// meets the plate's x = 0 wall, the one face a downward ray cannot
/// reach.
fn at_the_wall() -> Ray {
    let [_, depth, thickness] = PLATE_EXTENT;
    common::along_x(1.0, depth * 0.5, thickness * 0.5)
}

/// The ray across the first box's top rim edge: it meets the top face
/// and the wall below it at ONE point, so the two tie.
fn across_the_rim() -> Ray {
    Ray {
        origin: Point3::new(0.6, 0.01, 2.01),
        dir: Vec3::new(-0.3, 0.0, -1.0),
    }
}

/// **A tie behind a nearer face does not shadow it.**
///
/// The unmoved copy alone refuses — the ray crosses a top rim edge,
/// and the top face and the wall under it are one tie — while the
/// second copy is free-moved to sit squarely in front of it. Its face
/// is ordered before both tied ones, so it is the answer: the pick is
/// a function of the whole crossing set, whatever the display view
/// moved.
#[test]
fn a_moved_face_in_front_of_a_tied_batch_is_the_answer() {
    let tol = Tol::witness();
    let (doc, first, second) = two_boxes(tol);
    let (session, index) = indexed(doc, tol);
    let eval = session.evaluation().expect("an evaluation has landed");
    let ray = across_the_rim();

    // The premise: with the second copy free-moved out of the ray, the
    // unmoved batch is the first box alone and it REFUSES.
    let away = DisplayView {
        moved_nodes: BTreeMap::from([(second, editor_core::test_support::shift([0.0, 0.5, 0.0]))]),
        ..DisplayView::none()
    };
    let refusal = index
        .pick_for(eval, &ray, &away)
        .expect_err("the rim ray ties the top face with the wall under it");
    let HitTestError::Ambiguous { hits } = refusal else {
        panic!("the tie between faces: {refusal}")
    };
    assert_eq!(hits.len(), 2, "the top face and the wall: {hits:?}");
    assert!(
        hits.iter().all(|hit| hit.node == first),
        "both of them the unmoved copy's: {hits:?}"
    );

    // The second copy, put in front of that tie along the same ray.
    let ahead = DisplayView {
        moved_nodes: BTreeMap::from([(second, editor_core::test_support::shift([0.29, 0.0, 1.0]))]),
        ..DisplayView::none()
    };
    let hit = index
        .pick_for(eval, &ray, &ahead)
        .expect("a face in front of a tie is not tied with it")
        .expect("the moved box is on the ray");
    assert_eq!(
        hit.node, second,
        "the moved copy's face is the answer, not the refusal of the batch behind it"
    );
    assert!(
        hit.t < hits[0].t && hit.t < hits[1].t,
        "and it is in front of both tied faces: {hit:?} vs {hits:?}"
    );
}

/// **Two coincident faces, one moved and one not, refuse with both.**
///
/// The second copy is free-moved to exactly where the first one is
/// drawn, so a ray down the two boxes' shared top face meets two faces
/// the band does not order — one drawn as it stands, one under the
/// move — and the door names both.
#[test]
fn two_coincident_faces_across_groups_refuse_with_both() {
    let tol = Tol::witness();
    let (doc, first, second) = two_boxes(tol);
    let (session, index) = indexed(doc, tol);
    let eval = session.evaluation().expect("an evaluation has landed");
    // The identity displacement: the copy is drawn where it always
    // was, and is drawn under the display view's (identity) move.
    let held = DisplayView {
        moved_nodes: BTreeMap::from([(second, editor_core::test_support::shift([0.0, 0.0, 0.0]))]),
        ..DisplayView::none()
    };
    let refusal = index
        .pick_for(eval, &common::down_at(0.01, 0.01), &held)
        .expect_err("two coincident top faces cannot be ordered");
    let HitTestError::Ambiguous { hits } = refusal else {
        panic!("the tie between faces: {refusal}")
    };
    assert_eq!(
        hits.iter().map(|hit| hit.node).collect::<Vec<_>>(),
        vec![first, second],
        "one hit per copy, in the parts' order: {hits:?}"
    );
    assert_eq!(
        hits[0].t, hits[1].t,
        "the two faces are coincident, so they answer one variable: {hits:?}"
    );
}
