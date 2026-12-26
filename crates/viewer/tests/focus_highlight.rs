//! **What the picture marks because of what the panel is showing**
//! (`marks::focus`), as values rather than as pixels.
//!
//! The GPU's contribution to this feature is one `mix` against one
//! flag bit; everything that could be WRONG about it is upstream of
//! that and is a pure function — which ids a selection is responsible
//! for, and whether the scene carries the flag on exactly those
//! corners. Both are asserted here, headlessly, exactly as the
//! free-move probe's own distinctness marker is.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use std::collections::BTreeSet;

use pncad::document::{Node, RecipeNodeId, StepId};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target};
use viewer::display::DisplayView;
use viewer::marks;
use viewer::pickindex::PickIndex;
use viewer::scene::{self, DisplayTolerance, SceneMesh};
use viewer::session::{DocSession, Selection, SessionOp};

/// This suite's own δ, kept rather than taken from
/// `common::plate_delta`: no row outside this file has to agree with
/// it, so sharing would buy agreement nobody needs and cost a reader
/// the value at the point of use.
fn delta() -> DisplayTolerance {
    DisplayTolerance::new(0.0005).expect("a positive δ")
}

/// A session over the spike plate, evaluated and landed.
fn plate_session(tol: Tol) -> (DocSession, RecipeNodeId) {
    let (doc, extrude) = scene::plate_with_hole(tol).expect("the plate authors");
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    (session, extrude)
}

fn index_of(session: &DocSession) -> PickIndex {
    common::index_of(session, delta())
}

/// Selecting nothing marks nothing — and the empty answer is the same
/// value the "no selection" case produces, not a separate path.
#[test]
fn an_empty_selection_marks_nothing() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let index = index_of(&session);
    let focus = marks::focus(&index, session.doc(), &Selection::None);
    assert!(focus.is_empty());
    let scene = index
        .scene_focused(&DisplayView::none(), &focus)
        .expect("a scene builds");
    assert_eq!(scene.stats().focus_patches, 0);
    assert!(
        scene.flags().iter().all(|f| f & SceneMesh::FLAG_FOCUS == 0),
        "no corner is marked"
    );
}

/// **Selecting a feature marks every patch it drew** — not one, and
/// not the whole picture.
#[test]
fn selecting_a_feature_marks_every_patch_it_drew() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    let index = index_of(&session);

    let focus = marks::focus(&index, session.doc(), session.selection());
    let drawn: BTreeSet<u32> = index
        .ids_of_node(common::copy_of(session.committed_doc(), extrude))
        .into_iter()
        .collect();
    assert!(!drawn.is_empty(), "the plate draws patches");
    assert_eq!(focus, drawn, "exactly the feature's own patches");

    let scene = index
        .scene_focused(&DisplayView::none(), &focus)
        .expect("a scene builds");
    assert_eq!(
        scene.stats().focus_patches,
        drawn.len(),
        "one marked patch per focused id"
    );
    // The flag lands on the corners of those ids and on no others —
    // the property the shader's `mix` rests on.
    for (flag, id) in scene.flags().iter().zip(scene.ids()) {
        assert_eq!(
            flag & SceneMesh::FLAG_FOCUS != 0,
            focus.contains(id),
            "corner of id {id} is marked {flag}"
        );
    }
}

/// A face pick marks the feature the face belongs to — the SAME set
/// selecting that feature in the graph marks.
///
/// That is the whole "highlight what the side panel is showing" claim:
/// the panel shows the owning node's slots for a face pick, so the
/// picture marks the owning node's extent, and which route the user
/// took to get there does not change what is drawn.
#[test]
fn a_face_pick_marks_its_owning_feature() {
    let tol = Tol::witness();
    let (mut session, extrude) = plate_session(tol);
    let index = index_of(&session);
    let id = index
        .ids_of_node(common::copy_of(session.committed_doc(), extrude))
        .first()
        .copied()
        .expect("the plate draws at least one patch");
    let patch = index.ids().key_of(id).expect("the id maps back");
    let name = index.name_of(id).cloned().expect("a drawn patch is named");
    session.perform(SessionOp::Select(Selection::Face(
        viewer::session::FaceSelection {
            node: patch.node,
            body: patch.body,
            name,
        },
    )));
    let by_face = marks::focus(&index, session.doc(), session.selection());
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    let by_node = marks::focus(&index, session.doc(), session.selection());
    assert_eq!(by_face, by_node, "one feature, one extent");
    assert!(by_face.contains(&id));
}

/// **A feature that draws nothing marks what was built from it.**
///
/// A profile is not drawn — it has no body — so the empty answer
/// would be technically true and useless. What the user is looking at
/// when they select a profile is the shape of the walls above it, and
/// that is what lights up.
#[test]
fn a_profile_marks_the_body_built_from_it() {
    let tol = Tol::witness();
    let (doc, profile, extrude) = common::parametric_plate(tol);
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let index = index_of(&session);
    assert!(
        index.ids_of_node(profile).is_empty(),
        "a profile draws no patches of its own"
    );

    session.perform(SessionOp::Select(Selection::Node(profile)));
    let by_profile = marks::focus(&index, session.doc(), session.selection());
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    let by_extrude = marks::focus(&index, session.doc(), session.selection());
    assert!(
        !by_profile.is_empty(),
        "the profile marks the extrude's body"
    );
    assert_eq!(by_profile, by_extrude);
}

/// **Selecting a document variable marks what that number moves** —
/// every feature whose expressions read it, including through
/// arithmetic.
///
/// The fixture's extrude distance is `thickness / 2`, so the variable
/// is reached through a division rather than named bare, which is the
/// case a shallow "is this expression the variable" test would miss.
#[test]
fn selecting_a_parameter_marks_the_features_it_drives() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let index = index_of(&session);

    session.perform(SessionOp::Select(Selection::Variable(
        common::thickness_var(session.committed_doc()),
    )));
    let driven = marks::focus(&index, session.doc(), session.selection());
    let extrude_ids: BTreeSet<u32> = index
        .ids_of_node(common::copy_of(session.committed_doc(), extrude))
        .into_iter()
        .collect();
    assert!(!extrude_ids.is_empty());
    assert_eq!(driven, extrude_ids, "the variable drives the extrude");

    // A variable nothing reads marks nothing — the honest answer, not
    // "everything" and not a panic.
    let unused = pncad::document::VarId::new(0, 0x756e_7573_6564);
    let quiet = marks::focus(&index, session.doc(), &Selection::Variable(unused));
    assert!(quiet.is_empty());
}

/// An id the scene does not draw is ignored rather than refused: a
/// hidden part's ids are legitimately absent from the picture, and a
/// focus is a request to mark what is there.
#[test]
fn a_focus_on_an_undrawn_id_marks_nothing_and_refuses_nothing() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let index = index_of(&session);
    let absent: BTreeSet<u32> = BTreeSet::from([u32::MAX]);
    let scene = index
        .scene_focused(&DisplayView::none(), &absent)
        .expect("an unmatched focus is not an error");
    assert_eq!(scene.stats().focus_patches, 0);
}

/// The unfocused door and the focused one with an empty set are the
/// same picture — so `scene_for`'s existing callers cannot have been
/// changed by this feature.
#[test]
fn the_unfocused_scene_is_the_focused_one_with_nothing_focused() {
    let tol = Tol::witness();
    let (session, _extrude) = plate_session(tol);
    let index = index_of(&session);
    let plain = index.scene_for(&DisplayView::none()).expect("a scene");
    let empty = index
        .scene_focused(&DisplayView::none(), &BTreeSet::new())
        .expect("a scene");
    assert_eq!(plain.flags(), empty.flags());
    assert_eq!(plain.ids(), empty.ids());
    assert_eq!(plain.stats().focus_patches, 0);
}

// ---- the die: a feature's extent is what it MADE ------------------

/// The tour's composed die, as `editor-core`'s corpus committed it:
/// the document `demos/tour/src/diefillet.rs` authors — 21 pips cut
/// from a cube in one grouped tool, its twelve box edges blended, then
/// its 21 pip rims banded — loaded from the save file that corpus
/// registers.
///
/// Read from the corpus asset rather than copied beside this suite. A
/// second copy of a 400 kB document is a second thing to regenerate
/// when the scene moves, and the corpus carries the CI gate that keeps
/// the bytes current with the tour.
const DIE_DOCUMENT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../editor-core/tests/corpus/tour/die_composed_tour.pncad"
);

/// The die document, ε re-stamped for this run.
///
/// A saved snapshot records the ε it was written under and `load`
/// refuses one that is not the process's ("one process, one ε"), while
/// the CI matrix sweeps ε — so the ONE ε line is replaced with what
/// this run's serializer writes, exactly as `doc_io` does for the
/// gallery ring. The recipe below it is ε-free: the die's two fillet
/// selections travel as stored names.
fn die_document(tol: Tol) -> pncad::document::Doc<pncad::document::ProfileProgram> {
    let recourse = "regenerate it: cd demos/tour && cargo run --release -- die-corpus \
                    ../../crates/editor-core/tests/corpus/tour/die_composed_tour.pncad";
    let text = std::fs::read_to_string(DIE_DOCUMENT)
        .unwrap_or_else(|e| panic!("the corpus die document is unreadable: {e} — {recourse}"));
    let restamped = editor_core::test_support::restamped_at(&text, tol);
    pncad::document::load(&restamped, tol)
        .unwrap_or_else(|e| panic!("the die document refuses: {e:?} — {recourse}"))
}

/// The die's nodes, found by STRUCTURE — the recipe's shape, never a
/// transcribed id, so the fixture follows the scene instead of pinning
/// numbers that would go quietly wrong.
struct Die {
    session: DocSession,
    /// The rim-band fillet: the body the die's one placement places.
    composed: RecipeNodeId,
    /// The box-edge fillet it stands on.
    box_blend: RecipeNodeId,
    /// The subtract that cut the pips.
    cut: RecipeNodeId,
    /// The cube's extrude.
    cube: RecipeNodeId,
    /// The master ball's revolve — every pip cavity's origin.
    ball: RecipeNodeId,
    /// One pip placement: a `Place` of the master ball, which mints
    /// nothing.
    pip: RecipeNodeId,
}

fn die(tol: Tol) -> Die {
    use pncad::document::Node;
    type DieDoc = pncad::document::Doc<pncad::document::ProfileProgram>;
    let doc = die_document(tol);
    let input_of = |doc: &DieDoc, id| {
        doc.upstream(id)
            .first()
            .copied()
            .expect("the die's chain is unbroken")
    };
    let first =
        |doc: &DieDoc,
         want: fn(&pncad::document::Node<pncad::document::ProfileProgram>) -> bool| {
            doc.ids()
                .iter()
                .copied()
                .find(|&id| want(doc.node(id).expect("an ordered node exists")))
                .expect("the die has this node kind")
        };
    let [copy] = crate::common::drawn_copies(&doc)[..] else {
        panic!("the die is placed once")
    };
    let composed = viewer::world::original_of(&doc, copy);
    let box_blend = input_of(&doc, composed);
    let cut = input_of(&doc, box_blend);
    let cube = input_of(&doc, cut);
    assert!(
        matches!(doc.node(composed), Some(Node::Fillet { .. }))
            && matches!(doc.node(box_blend), Some(Node::Fillet { .. }))
            && matches!(doc.node(cut), Some(Node::Subtract { .. }))
            && matches!(doc.node(cube), Some(Node::Extrude { .. })),
        "the die is rim-blend over box-blend over cut over extrude"
    );
    let ball = first(&doc, |n| matches!(n, Node::Revolve { .. }));
    let pip = doc
        .ids()
        .iter()
        .copied()
        .find(|&id| id != copy && matches!(doc.node(id), Some(Node::Place { .. })))
        .expect("the die places its pips");
    // The corpus keeps a fillet of the cube nothing reads, which the
    // picture draws in the cube's own space: deleted, so the index holds
    // the die's faces alone.
    let others: Vec<RecipeNodeId> =
        viewer::world::drawn_nodes(&doc, &viewer::world::RunStanding::healthy())
            .into_iter()
            .filter(|&node| node != copy)
            .collect();
    let mut session = crate::common::inline_without_door(doc, tol);
    for node in others {
        let deleted = session.perform(SessionOp::DeleteNode { node });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
    }
    session.pump();
    Die {
        session,
        composed,
        box_blend,
        cut,
        cube,
        ball,
        pip,
    }
}

/// The die's faces, by what made them — the geometry, counted, not a
/// number read off a run.
///
/// - the cube's extrude makes SIX planar faces (two caps, four walls);
///   cutting a dimple into one punches a hole in it and mints no face;
/// - the box-edge fillet makes TWENTY: a quarter-cylinder blend for
///   each of the cube's twelve edges, a sphere octant at each of its
///   eight corners;
/// - the master ball's revolve makes the pip cavities. Each cavity is
///   ONE face, the revolve's one band, whose wrap edge is the
///   meridian, so the rim fillet's stored selection is one arc per pip;
/// - the rim fillet makes ONE torus band per pip rim — a rim is a
///   closed chain, and a closed chain is one band.
const DIE_FLATS: usize = 6;
const DIE_BLENDS: usize = 12 + 8;
const DIE_CAVITIES: usize = 21;
const DIE_BANDS: usize = 21;
const DIE_FACES: usize = DIE_FLATS + DIE_BLENDS + DIE_CAVITIES + DIE_BANDS;

/// **The reported bug, as a value.** Every face of the die is drawn
/// under the outer fillet, so "the patches drawn under the selected
/// node" made that fillet answer the whole die — pips, flats and all.
/// What it made is the torus bands.
///
/// Each of the four makers answers its own faces, the four are
/// disjoint, and together they are the body: every drawn face has
/// exactly one maker.
#[test]
fn each_die_face_is_marked_by_the_feature_that_made_it() {
    let tol = Tol::witness();
    let die = die(tol);
    let index = index_of(&die.session);
    let drawn: BTreeSet<u32> = index
        .ids_of_node(common::copy_of(die.session.committed_doc(), die.composed))
        .into_iter()
        .collect();
    assert_eq!(drawn.len(), DIE_FACES, "the die's drawn faces");

    let of = |node| marks::focus(&index, die.session.doc(), &Selection::Node(node));
    let bands = of(die.composed);
    let blends = of(die.box_blend);
    let flats = of(die.cube);
    let cavities = of(die.ball);

    assert_eq!(bands.len(), DIE_BANDS, "the rim fillet made the bands");
    assert!(
        bands.len() < drawn.len(),
        "and strictly fewer patches than the body it filleted"
    );
    assert!(bands.is_subset(&drawn));
    assert_eq!(blends.len(), DIE_BLENDS, "the box-edge fillet's own faces");
    assert_eq!(flats.len(), DIE_FLATS, "the cube's own faces");
    assert_eq!(cavities.len(), DIE_CAVITIES, "the ball's own faces");

    let parts = [&bands, &blends, &flats, &cavities];
    for (i, left) in parts.iter().enumerate() {
        for right in parts.iter().skip(i + 1) {
            assert!(
                left.intersection(right).next().is_none(),
                "a face has one maker, not two"
            );
        }
    }
    let union: BTreeSet<u32> = parts.iter().flat_map(|s| s.iter().copied()).collect();
    assert_eq!(union, drawn, "four makers account for the whole die");
}

/// **A node that made nothing drawn marks what passed through it**, by
/// the name where the op re-named what it carried and by the recipe
/// where it did not.
///
/// The cut mints no face of its own — a subtract carries A's faces and
/// B's — so it marks exactly those: the cube's six and the cavities'
/// twenty-one. The blends are NOT among them: they were made above the
/// cut, out of it, and a name records what an op carried, not what was
/// later built on top.
///
/// A pip placement is a `Place` of the master ball, which mints
/// nothing: what it carries is what was minted below it. That is the master ball's
/// cavities — every pip's, not this pip's, because all twenty-one
/// placements copy ONE ball and a copy belongs to the master.
#[test]
fn a_node_that_made_nothing_marks_what_passed_through_it() {
    let tol = Tol::witness();
    let die = die(tol);
    let index = index_of(&die.session);
    let of = |node| marks::focus(&index, die.session.doc(), &Selection::Node(node));
    let drawn: BTreeSet<u32> = index
        .ids_of_node(common::copy_of(die.session.committed_doc(), die.composed))
        .into_iter()
        .collect();

    let carried_by_the_cut: BTreeSet<u32> = of(die.cube).union(&of(die.ball)).copied().collect();
    assert_eq!(of(die.cut), carried_by_the_cut);
    assert_eq!(of(die.cut).len(), DIE_FLATS + DIE_CAVITIES);
    assert!(
        of(die.cut).len() < drawn.len(),
        "not the whole die: the blends are above the cut, not through it"
    );

    assert_eq!(of(die.pip), of(die.ball), "a copy belongs to the master");
    assert_eq!(of(die.pip).len(), DIE_CAVITIES);
}

/// **The click path, which is the one Ev reported.** Every face of
/// the die is drawn under the outer fillet, so a pick that inverted to
/// "whose body did the ray meet" answered that fillet for a flat, a
/// blend and a band alike. It inverts to the feature that MADE the
/// face instead, and the graph highlight, the property rows and the
/// picture all read that one answer.
#[test]
fn clicking_a_die_face_reaches_the_feature_that_made_it() {
    let tol = Tol::witness();
    let mut die = die(tol);
    let index = index_of(&die.session);
    let of = |node| marks::focus(&index, die.session.doc(), &Selection::Node(node));
    let flats = of(die.cube);
    let bands = of(die.composed);

    let die_copy = common::copy_of(die.session.committed_doc(), die.composed);
    let selection_for = |id: u32| {
        let patch = index.ids().key_of(id).expect("the id maps back");
        assert_eq!(
            patch.node, die_copy,
            "every patch of the die is DRAWN under the outer fillet's copy"
        );
        Selection::Face(viewer::session::FaceSelection {
            node: patch.node,
            body: patch.body,
            name: index.name_of(id).cloned().expect("a drawn patch is named"),
        })
    };

    // A flat: made by the cube's extrude, carried through the cut and
    // both fillets.
    let flat = selection_for(*flats.first().expect("the die has flats"));
    die.session.perform(SessionOp::Select(flat));
    assert_eq!(
        die.session.selection().node(die.session.doc()),
        Some(die.cube),
        "the flat's feature is the extrude that swept it"
    );
    let lit = marks::focus(&index, die.session.doc(), die.session.selection());
    assert_eq!(lit, flats, "and the picture marks that feature's faces");
    assert!(
        lit.intersection(&bands).next().is_none(),
        "clicking a flat lights no band"
    );

    // A band: made by the rim fillet, which also happens to draw it.
    let band = selection_for(*bands.first().expect("the die has bands"));
    die.session.perform(SessionOp::Select(band));
    assert_eq!(
        die.session.selection().node(die.session.doc()),
        Some(die.composed)
    );
    assert_eq!(
        marks::focus(&index, die.session.doc(), die.session.selection()),
        bands,
        "the fillet's extent is the blends it made"
    );
}

// --- one profile step's walls (`marks::step_focus`) ------------------

/// The fixtures' extrude depth, metres.
const DEPTH: f64 = 0.01;

/// **A session over one profile of `loops`, extruded by [`DEPTH`]** —
/// the profile drawn by `SessionOp::AddProfile` and extruded by
/// `SessionOp::AddExtrude`, as the chrome draws them. Answers the
/// session, the profile and the extrude.
fn extruded(
    label: &str,
    loops: &[&[Step<f64>]],
    tol: Tol,
) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let doc = pncad::document::Doc::empty_derived(label, tol);
    let mut session = common::inline_without_door(doc, tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: loops
                .iter()
                .map(|steps| common::shape(steps).into())
                .collect(),
        },
    );
    let extrude = common::session_insert(
        &mut session,
        SessionOp::AddExtrude {
            profile,
            distance: common::len(DEPTH),
        },
    );
    session.pump();
    assert!(
        !marks::focus(
            &common::index_of(&session, delta()),
            session.doc(),
            &Selection::Node(profile)
        )
        .is_empty(),
        "the fixture's extrude draws a body"
    );
    (session, profile, extrude)
}

/// The minted id of `profile`'s step `step` of loop `loop_`.
fn step_id(session: &DocSession, profile: RecipeNodeId, loop_: usize, step: usize) -> StepId {
    let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
        panic!("{profile:?} is a profile")
    };
    program.ids[loop_][step]
}

/// The walls `profile`'s step `step` of loop `loop_` lights.
fn lit(
    index: &PickIndex,
    session: &DocSession,
    profile: RecipeNodeId,
    (loop_, step): (usize, usize),
) -> BTreeSet<u32> {
    let step = step_id(session, profile, loop_, step);
    marks::step_focus(index, session.doc(), marks::EditedStep { profile, step })
        .expect("every face of the fixture is named")
        .lit
}

/// Every drawn corner of the patch `id`, in world coordinates.
fn corners_of(index: &PickIndex, id: u32) -> Vec<[f32; 3]> {
    let scene = index
        .scene_focused(&DisplayView::none(), &BTreeSet::new())
        .expect("a scene builds");
    scene
        .positions()
        .iter()
        .zip(scene.ids())
        .filter(|(_, of)| **of == id)
        .map(|(at, _)| *at)
        .collect()
}

/// Whether every corner of the patch `id` lies on the vertical plane
/// through `from` and `to` (the profile's plane is the world's xy, the
/// extrude along z).
fn on_wall(index: &PickIndex, id: u32, from: [f64; 2], to: [f64; 2]) -> bool {
    let corners = corners_of(index, id);
    let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    let length = dx.hypot(dy);
    !corners.is_empty()
        && corners.iter().all(|c| {
            let off = (f64::from(c[0]) - from[0]) * dy - (f64::from(c[1]) - from[1]) * dx;
            (off / length).abs() < 1e-6
        })
}

fn start(x: f64, y: f64) -> Step<f64> {
    Step::Start(Point2::new(x, y))
}
fn at(x: f64, y: f64) -> Step<f64> {
    Step::At(Point2::new(x, y))
}

fn line_to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}

/// **Each step of a drawn rectangle lights exactly the wall it swept**,
/// and its entry lights nothing.
///
/// The rectangle is a chain, `start` and four `line_to`s, so step k ≥ 1 is
/// the leg from corner k−1 to corner k and the wall over it is the one
/// on that leg's line. The walls are told apart by where they stand,
/// never by their names, so a step lighting its neighbour's wall, or
/// the whole body, is red here.
#[test]
fn each_rectangle_step_lights_the_wall_it_swept() {
    let tol = Tol::witness();
    let (w, h) = (0.04, 0.03);
    let corners = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    let (session, profile, _) = extruded(
        "focus-step-rectangle",
        &[&[
            start(0.0, 0.0),
            line_to(w, 0.0),
            line_to(w, h),
            line_to(0.0, h),
            Step::LineTo(Target::Start),
        ]],
        tol,
    );
    let index = index_of(&session);
    assert!(
        lit(&index, &session, profile, (0, 0)).is_empty(),
        "the entry verb draws no piece, so it lights nothing"
    );
    let mut every = BTreeSet::new();
    for k in 1..=4 {
        let walls = lit(&index, &session, profile, (0, k));
        let [wall] = walls.iter().copied().collect::<Vec<_>>()[..] else {
            panic!("step {k} lights one wall: {walls:?}")
        };
        let (from, to) = (corners[k - 1], corners[k % 4]);
        assert!(
            on_wall(&index, wall, from, to),
            "step {k} lights the wall over {from:?} -> {to:?}"
        );
        every.insert(wall);
    }
    assert_eq!(every.len(), 4, "four steps, four walls");
    let body = marks::focus(&index, session.doc(), &Selection::Node(profile));
    assert_eq!(body.len(), 6, "the box draws four walls and two caps");
}

/// **Each fillet step lights its own arc's wall**, and no other step
/// lights a curved one; the steps together light every side wall and
/// never a cap.
///
/// The loop is the profile crate's filleted square: four lines, each
/// `at` a point and an `angle`, joined by a `fillet` at each corner and
/// closed by a last `fillet` into the start. A fillet step's arc is
/// told by where it stands — every corner `r` from its own corner's
/// centre — so a fillet lighting its neighbour's arc is red here.
#[test]
fn each_fillet_step_lights_its_own_arc() {
    let tol = Tol::witness();
    let (half, r) = (0.01, 0.0025);
    let (east, north) = (0.0, core::f64::consts::FRAC_PI_2);
    let (west, south) = (core::f64::consts::PI, -north);
    let fillet = Step::Fillet { radius: r };
    let (session, profile, _) = extruded(
        "focus-step-fillet",
        &[&[
            start(0.0, -half),
            Step::Angle(east),
            fillet,
            at(half, 0.0),
            Step::Angle(north),
            fillet,
            at(0.0, half),
            Step::Angle(west),
            fillet,
            at(-half, 0.0),
            Step::Angle(south),
            fillet,
            Step::CloseTo,
        ]],
        tol,
    );
    let index = index_of(&session);
    let by_step: Vec<BTreeSet<u32>> = (0..13)
        .map(|k| lit(&index, &session, profile, (0, k)))
        .collect();
    // The arc about the corner at `(sx, sy) * half`, by its centre.
    let arc_at = |id: u32, (sx, sy): (f64, f64)| {
        let centre = [sx * (half - r), sy * (half - r)];
        corners_of(&index, id).iter().all(|c| {
            let off = (f64::from(c[0]) - centre[0]).hypot(f64::from(c[1]) - centre[1]);
            (off - r).abs() < 1e-4
        })
    };
    let corners = [
        (2, (1.0, -1.0)),
        (5, (1.0, 1.0)),
        (8, (-1.0, 1.0)),
        (11, (-1.0, -1.0)),
    ];
    for (k, corner) in corners {
        let own: Vec<u32> = by_step[k]
            .iter()
            .copied()
            .filter(|&id| arc_at(id, corner))
            .collect();
        assert_eq!(
            own.len(),
            1,
            "fillet step {k} lights its arc at {corner:?}: {by_step:?}"
        );
    }
    for (k, walls) in by_step.iter().enumerate() {
        if corners.iter().any(|(fillet, _)| *fillet == k) {
            continue;
        }
        for &wall in walls {
            assert!(
                corners.iter().all(|(_, corner)| !arc_at(wall, *corner)),
                "step {k} is no fillet, and lights an arc: {by_step:?}"
            );
        }
    }
    // What else each fillet lights is its run in: the side between two
    // fillets, bound by binders alone, is the run in of the fillet it
    // runs into (N1), so each holds one side beside its arc. A change to
    // that attribution moves these counts.
    let counts: Vec<usize> = by_step.iter().map(BTreeSet::len).collect();
    assert_eq!(
        counts,
        [0, 0, 2, 0, 0, 2, 0, 0, 2, 0, 0, 2, 0],
        "each fillet lights its arc and its run in: {by_step:?}"
    );
    let union: BTreeSet<u32> = by_step.iter().flatten().copied().collect();
    let body = marks::focus(&index, session.doc(), &Selection::Node(profile));
    assert_eq!(
        body.len(),
        union.len() + 2,
        "the steps light every side wall and neither cap: {by_step:?}"
    );
}

/// **A `circle_split` is one step, and lights every wall of its
/// carrier and nothing of the loop around it.**
#[test]
fn a_circle_split_step_lights_its_whole_carrier() {
    let tol = Tol::witness();
    let (w, centre, radius) = (0.04, [0.02, 0.02], 0.006);
    let (session, profile, _) = extruded(
        "focus-step-circle-split",
        &[
            &[
                start(0.0, 0.0),
                line_to(w, 0.0),
                line_to(w, w),
                line_to(0.0, w),
                Step::LineTo(Target::Start),
            ],
            &[Step::CircleSplit {
                centre: Point2::new(centre[0], centre[1]),
                radius,
                n: 3,
                phase: 0.0,
            }],
        ],
        tol,
    );
    let index = index_of(&session);
    let bore = lit(&index, &session, profile, (1, 0));
    assert_eq!(
        bore.len(),
        3,
        "a three-way split draws three walls: {bore:?}"
    );
    for &wall in &bore {
        for c in corners_of(&index, wall) {
            let off = (f64::from(c[0]) - centre[0]).hypot(f64::from(c[1]) - centre[1]);
            assert!(
                (off - radius).abs() < 1e-4,
                "wall {wall} stands on the carrier: a corner {off} from its centre"
            );
        }
    }
    for k in 0..5 {
        assert!(
            lit(&index, &session, profile, (0, k)).is_disjoint(&bore),
            "outer step {k} lights none of the bore"
        );
    }
}

/// **A step no drawn face mentions lights nothing, and so does a step
/// of another profile**: the answer is the empty set, not the profile's
/// whole body.
#[test]
fn a_step_that_swept_nothing_drawn_lights_nothing() {
    let tol = Tol::witness();
    let (session, profile, extrude) = extruded(
        "focus-step-empty",
        &[&[
            start(0.0, 0.0),
            line_to(0.02, 0.0),
            line_to(0.0, 0.02),
            Step::LineTo(Target::Start),
        ]],
        tol,
    );
    let index = index_of(&session);
    let entry = step_id(&session, profile, 0, 0);
    let by_panel = marks::panel_focus(
        &index,
        session.doc(),
        &Selection::Node(profile),
        Some(marks::EditedStep {
            profile,
            step: entry,
        }),
    );
    assert!(
        by_panel == marks::PanelFocus::default(),
        "the entry step lights nothing and owes no note: {by_panel:?}"
    );
    // Under another selection the step is not what the panel shows,
    // and the selection's own extent is lit.
    let elsewhere = marks::panel_focus(
        &index,
        session.doc(),
        &Selection::Node(extrude),
        Some(marks::EditedStep {
            profile,
            step: step_id(&session, profile, 0, 1),
        }),
    );
    assert_eq!(
        elsewhere,
        marks::PanelFocus {
            lit: marks::focus(&index, session.doc(), &Selection::Node(extrude)),
            note: None,
        },
        "a step of a node the panel is not showing narrows nothing"
    );
}

/// **A copy of `body` in the world**, standing where its body stands,
/// with the product left alone: a row that draws a union of copies sets
/// the product to the union itself.
fn world_copy(doc: &mut pncad::document::ProfileDoc, body: RecipeNodeId, tol: Tol) -> RecipeNodeId {
    use pncad::document::{BodyRead, Operand, VarId};
    common::insert_into(
        doc,
        Node::place(
            BodyRead::plain(Operand::from(body)),
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    )
}

/// **A part's wall is no wall of the host's step, whatever its ids.**
///
/// A mint chain starts empty in every document, so a part and a host
/// that open with the same profile and extrude mint the same ids for
/// them, step ids included. The host unions its block with an
/// instance's copy of the part, standing half a block over: the copy's
/// walls enter the union spelled in the part's ids, which are the
/// host's own, and only where the walk reads them — through the
/// instance — tells them apart. Each host step lights only the host
/// block's wall on that step's leg.
#[test]
fn a_parts_wall_is_no_wall_of_the_hosts_step_whatever_its_ids() {
    use pncad::document::{Bodies, BodyRead, DocEdit, DocumentId, Operand, ProfileDoc};

    let tol = Tol::witness();
    let (w, d) = (0.04, 0.03);
    let corners = [[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]];
    let block = |label: &str| {
        let mut doc = ProfileDoc::empty(DocumentId::derive(label), tol);
        let profile = common::insert_into(&mut doc, common::rectangle([0.0, 0.0], w, d), tol);
        let extrude = common::insert_into(
            &mut doc,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(DEPTH),
                slide: pncad::document::straight(),
            },
            tol,
        );
        (doc, profile, extrude)
    };
    let (part, part_profile, part_extrude) = block("focus-part");
    let (mut host, profile, extrude) = block("focus-host");
    let ids = |doc: &ProfileDoc, node| match doc.node(node) {
        Some(Node::Profile(program)) => program.ids.clone(),
        other => panic!("a profile: {other:?}"),
    };
    assert_eq!(
        (profile, extrude, ids(&host, profile)),
        (part_profile, part_extrude, ids(&part, part_profile)),
        "the fixture's two documents mint the same ids"
    );
    let part = common::placed(&part, part_extrude, tol).0;
    let mut store = crate::fixture::resolver::PartStore::new();
    let part_ref = store.insert(part, tol);
    let opts = crate::fixture::resolver::with_resolver(store);
    let instance =
        common::asm::instance_at(&mut host, part_ref, [w / 2.0, d / 2.0, 0.0], &opts, tol);
    let placed = world_copy(&mut host, extrude, tol);
    let union = common::insert_into(
        &mut host,
        Node::Union {
            members: Bodies::spelled(vec![
                BodyRead::plain(Operand::Node(instance)),
                BodyRead::plain(Operand::Node(placed)),
            ]),
        },
        tol,
    );
    common::edit_into(
        &mut host,
        DocEdit::SetProduct {
            product: Some(Operand::from(union)),
        },
        tol,
    );
    let eval = editor_core::test_support::evaluate(
        &host,
        None,
        &pncad::document::CancelToken::new(),
        &opts,
        tol,
    );
    let index = PickIndex::build(
        &host,
        &eval,
        viewer::pickindex::PictureKey::of(
            viewer::generation::Generation::FIRST,
            delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("the host indexes");
    let program = ids(&host, profile);
    for k in 1..=4 {
        let edited = marks::EditedStep {
            profile,
            step: program[0][k],
        };
        let walls = marks::step_focus(&index, &host, edited)
            .expect("every face is named")
            .lit;
        let (from, to) = (corners[k - 1], corners[k % 4]);
        assert!(
            !walls.is_empty(),
            "step {k} lights the host's wall: {walls:?}"
        );
        for &wall in &walls {
            assert!(
                on_wall(&index, wall, from, to),
                "step {k} lights only walls on {from:?} -> {to:?}, not the part's: {walls:?}"
            );
        }
    }
}

/// **A wall a union merged with its neighbour lights as the merged
/// face, and is counted as one.** Two blocks stand side by side and are
/// unioned: their `y = 0` walls are coplanar and touch, so the union
/// draws them as one merged face. Each block's step over its `y = 0`
/// leg lights that face, which reaches across both blocks, and says it
/// is merged; the wall between the blocks is gone, and its step lights
/// nothing.
#[test]
fn a_merged_wall_lights_whole_and_is_counted() {
    use pncad::document::{Bodies, BodyRead, DocEdit, DocumentId, Operand, ProfileDoc};

    let tol = Tol::witness();
    let (w, d) = (0.02, 0.03);
    let mut doc = ProfileDoc::empty(DocumentId::derive("focus-merged"), tol);
    let mut block = |x0: f64| {
        let profile = common::insert_into(&mut doc, common::rectangle([x0, 0.0], w, d), tol);
        let extrude = common::insert_into(
            &mut doc,
            Node::Extrude {
                profile: profile.into(),
                distance: common::len(DEPTH),
                slide: pncad::document::straight(),
            },
            tol,
        );
        (profile, extrude)
    };
    let (left, left_body) = block(0.0);
    let (right, right_body) = block(w);
    let left_copy = world_copy(&mut doc, left_body, tol);
    let right_copy = world_copy(&mut doc, right_body, tol);
    let union = common::insert_into(
        &mut doc,
        Node::Union {
            members: Bodies::spelled(vec![
                BodyRead::plain(Operand::Node(left_copy)),
                BodyRead::plain(Operand::Node(right_copy)),
            ]),
        },
        tol,
    );
    common::edit_into(
        &mut doc,
        DocEdit::SetProduct {
            product: Some(Operand::from(union)),
        },
        tol,
    );
    let eval = editor_core::test_support::evaluate(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        tol,
    );
    let index = PickIndex::build(
        &doc,
        &eval,
        viewer::pickindex::PictureKey::of(
            viewer::generation::Generation::FIRST,
            delta(),
            viewer::world::Shown::none(),
        ),
        tol,
    )
    .expect("the union indexes");
    let step = |profile, k: usize| {
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        marks::step_focus(
            &index,
            &doc,
            marks::EditedStep {
                profile,
                step: program.ids[0][k],
            },
        )
        .expect("every face is named")
    };
    let (by_left, by_right) = (step(left, 1), step(right, 1));
    let [face] = by_left.lit.iter().copied().collect::<Vec<_>>()[..] else {
        panic!("the left block's y = 0 leg lights one face: {by_left:?}")
    };
    assert_eq!(by_left.merged, 1, "and it is a merged face: {by_left:?}");
    assert_eq!(
        by_left, by_right,
        "the right block's leg lights the same face"
    );
    assert!(
        on_wall(&index, face, [0.0, 0.0], [2.0 * w, 0.0]),
        "the face stands on y = 0"
    );
    let reach = corners_of(&index, face)
        .iter()
        .map(|c| f64::from(c[0]))
        .fold(f64::MIN, f64::max);
    assert!(
        (reach - 2.0 * w).abs() < 1e-6,
        "the face is drawn across both blocks, to x = {reach}"
    );
    assert_eq!(
        step(left, 2),
        marks::StepWalls::default(),
        "the wall between the blocks is gone, and its step lights nothing"
    );
}
