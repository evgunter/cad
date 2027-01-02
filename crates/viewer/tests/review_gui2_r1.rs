//! GUI-2 review R1 — an independent consumer's derivation of the
//! viewport-selection claims (PR #1106).
//!
//! **Why the documents are authored here** — a reason in these rows,
//! not in their authorship (`memories/review-and-dependency-policy.md`):
//! every oracle here is a cursor position and the face it must resolve
//! to, derived by hand from the fixture's own coordinates. The camera
//! that turns the one into the other is `Camera::framing`, which these
//! rows call directly, because framing is not what they check — the
//! resolution is. A fixture whose dimensions came from the same place
//! the aim did would move with it, and nothing here could see it move.
//! What carries no oracle is shared: `common::{rectangle,
//! inserted, len, scl, gallery_ring_at, index_of, down_from, ring_delta}`. The
//! blocks' own dimensions, the height the rays start above them and
//! the cursor positions aimed at them stay here, where the aim is
//! written.
//!
//! Conventions per implementer-discipline §8: the randomized rows
//! draw a fresh seed per run through `test_utils::fuzz` (logged
//! unconditionally, replayable via `CAD_FUZZ_SEED`), and their counts
//! ride the shared effort dial. The one `#[ignore]`d row is an
//! EVIDENCE PROBE for the review record, not a gate — its own docs say
//! why it must never gate.
//!
//! What no row here executes: the GPU id pass (`viewer::gpu` is
//! `app`-gated and has never run anywhere), and the egui widget→event
//! mapping in `app.rs`. Issue #1097 owns those on hardware.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::gated_to![
    "crates/viewer/src/",
    "crates/pncad/src/",
    "crates/bvh/src/",
    "crates/viewer/tests/common/",
    "crates/viewer/tests/gallery_ring.pncad",
    "crates/viewer/src/test_support.rs",
    "crates/editor-core/src/test_support.rs",
];

use crate::common;
use crate::common::{inserted, len};

use pncad::document::{Doc, Node, ProfileProgram, RecipeNodeId};
use pncad::geom_core::{Point3, Tol};
use pncad::select::{Ray, Resolution, RunCtx};
use test_utils::fuzz;
use viewer::camera::Camera;
use viewer::input::{InputMap, PointerButton, ViewportEvent, ViewportSize};
use viewer::narrowing::Narrow;
use viewer::pickindex::{IdMap, PickIndex, PictureKey};
use viewer::scene::DisplayTolerance;
use viewer::session::{DocSession, Hovered, Selection, SessionOp};
use viewer::{cursor_projection, input};

/// This suite's own display tolerance — chosen independently of the
/// unit's rows.
fn delta() -> DisplayTolerance {
    DisplayTolerance::new(1.5e-4).expect("a positive delta")
}

/// Two DISJOINT extruded blocks, each placed: block A is
/// `[0,0.02]² × 0.01`, block B is `[0.1,0.14]×[0,0.04] × 0.02`.
/// Answers the document and the two placements, the drawn copies.
fn two_blocks(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui2-r1-two-blocks", tol);
    let (doc, pa) = inserted(&doc, common::rectangle([0.0, 0.0], 0.02, 0.02), tol);
    let (doc, a) = inserted(
        &doc,
        Node::Extrude {
            profile: pa.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, pb) = inserted(&doc, common::rectangle([0.1, 0.0], 0.04, 0.04), tol);
    let (doc, b) = inserted(
        &doc,
        Node::Extrude {
            profile: pb.into(),
            distance: len(0.02),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, a) = common::placed(&doc, a, tol);
    let (doc, b) = common::placed(&doc, b, tol);
    (doc, a, b)
}

/// A landed session plus its pick index.
fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> (DocSession, PickIndex) {
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let index = index_of(&session);
    (session, index)
}

fn index_of(session: &DocSession) -> PickIndex {
    common::index_of(session, delta())
}

/// A ray straight down at `(x, y)` from above everything here. The
/// height is this suite's claim about its own fixture, so it stays in
/// this file rather than riding the shared door's default.
fn down(x: f64, y: f64) -> Ray {
    common::down_from(x, y, 0.5)
}

// --- un-projection, this suite's own construction -------------------

/// The un-projection inverts the projection for RANDOM cameras and
/// RANDOM pixels, not just the shipped fixture's corners: any point
/// re-projected from anywhere along the un-projected ray lands back on
/// the cursor's own pixel.
///
/// Shape: counterexample search (fresh seed, logged; count on the
/// effort dial).
#[test]
fn unprojection_inverts_projection_for_random_cameras_and_pixels() {
    let mut rng = fuzz::start("gui2-r1 unprojection");
    for case in 0..fuzz::scaled(48) {
        let camera = Camera::new(
            Point3::new(
                rng.range(-2.0, 2.0),
                rng.range(-2.0, 2.0),
                rng.range(-2.0, 2.0),
            ),
            rng.range(0.5, 8.0),
            rng.range(-3.0, 3.0),
            rng.range(-1.2, 1.2),
            rng.range(0.3, 2.4),
            1.0,
        )
        .expect("a finite camera");
        let viewport = ViewportSize {
            width_px: rng.range(64.0, 3000.0),
            height_px: rng.range(64.0, 3000.0),
        };
        let aspect = viewport.aspect().expect("a positive aspect");
        let cursor = [
            rng.range(0.0, viewport.width_px),
            rng.range(0.0, viewport.height_px),
        ];
        let ray = camera
            .ray_through(cursor, viewport)
            .expect("a finite cursor un-projects");
        // The contract's own two clauses first: unit direction, eye
        // origin.
        let n = ray.dir.dot(ray.dir).sqrt();
        assert!((n - 1.0).abs() < 1.0e-12, "case {case}: |dir| = {n}");
        let eye = camera.eye();
        assert_eq!(
            (ray.origin.x, ray.origin.y, ray.origin.z),
            (eye.x, eye.y, eye.z)
        );
        // Then the inversion: three points along the ray re-project to
        // the cursor's pixel.
        for t in [0.25, 1.0, 6.0] {
            let p = ray.origin + ray.dir * t;
            let ndc = camera
                .project(p, aspect)
                .expect("the projection is defined")
                .expect("a point down the ray is in front of the eye");
            let px = [
                (ndc[0] + 1.0) * 0.5 * viewport.width_px,
                (1.0 - ndc[1]) * 0.5 * viewport.height_px,
            ];
            let err = ((px[0] - cursor[0]).powi(2) + (px[1] - cursor[1]).powi(2)).sqrt();
            assert!(
                err < 1.0e-6,
                "case {case} t={t}: re-projected pixel off by {err}px \
                 (cursor {cursor:?}, got {px:?}) — replay per the [fuzz] line above"
            );
        }
    }
}

/// `cursor_projection`'s algebra, checked against an independent
/// statement of it: for any clip-space point with `w > 0`, the
/// transformed NDC is `(ndc − cursor) · viewport` in both axes, and
/// depth/w are untouched.
#[test]
fn cursor_projection_is_exactly_a_shift_and_scale_in_ndc() {
    let mut rng = fuzz::start("gui2-r1 cursor-projection");
    for case in 0..fuzz::scaled(64) {
        let camera = Camera::new(
            Point3::new(0.0, 0.0, 0.0),
            rng.range(1.0, 5.0),
            rng.range(-3.0, 3.0),
            rng.range(-1.2, 1.2),
            rng.range(0.4, 2.0),
            1.0,
        )
        .expect("a finite camera");
        let aspect = rng.range(0.4, 3.0);
        let point = Point3::new(
            rng.range(-0.8, 0.8),
            rng.range(-0.8, 0.8),
            rng.range(-0.8, 0.8),
        );
        if camera.project(point, aspect).expect("defined").is_none() {
            continue; // behind the eye: not this row's subject
        }
        let cursor = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)]
            .narrow()
            .expect("a cursor inside the device cube");
        let size = [rng.range(64.0, 4000.0), rng.range(64.0, 4000.0)]
            .narrow()
            .expect("a viewport of ordinary size");
        shifts_and_scales(
            &format!("case {case}"),
            &camera,
            aspect,
            point,
            cursor,
            size,
        );
    }
}

/// The shift-and-scale property at one input, the fuzzer's and the
/// pinned row's.
///
/// The independent side is computed in `f64` from the same `f32`
/// matrix and point (each product is exact there), so it is the
/// algebra's answer and the tolerance is the shifted side's own `f32`
/// rounding: the shifted entries `(m − c·w)·s`, the dot product over
/// them, the clip `w` and the divide, at most 12 roundings
/// (`f32::EPSILON / 2` each) of the magnitudes they sum, bounded here
/// by 16. That grows with the viewport size and with `1 / w`, which
/// is why no absolute floor serves: a viewport 4000 pixels across
/// with a point near the eye plane rounds by more than any floor
/// small enough to see a wrong shift.
fn shifts_and_scales(
    case: &str,
    camera: &Camera,
    aspect: f64,
    point: Point3<f64>,
    cursor: [f32; 2],
    size: [f32; 2],
) {
    let vp32 = camera.view_projection_f32(aspect).expect("defined");
    let shifted = cursor_projection(&vp32, cursor, size);
    let [px, py, pz] = point.narrow().expect("a point the seam draws");
    let v = [px, py, pz, 1.0f32];
    let apply = |m: &[[f32; 4]; 4]| {
        let mut out = [0.0f32; 4];
        for (row, slot) in out.iter_mut().enumerate() {
            *slot = m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row] * v[3];
        }
        out
    };
    let wide = |row: usize, magnitude: bool| -> f64 {
        (0..4)
            .map(|i| {
                let term = f64::from(vp32[i][row]) * f64::from(v[i]);
                if magnitude { term.abs() } else { term }
            })
            .sum()
    };
    let base = apply(&vp32);
    let out = apply(&shifted);
    assert!(base[3] > 0.0, "{case}: the point is in front of the eye");
    let w = wide(3, false);
    for axis in 0..2 {
        let (c, s) = (f64::from(cursor[axis]), f64::from(size[axis]));
        let want = (wide(axis, false) / w - c) * s;
        let got = f64::from(out[axis]) / f64::from(out[3]);
        let magnitude =
            (s * (wide(axis, true) + c.abs() * wide(3, true)) + got.abs() * wide(3, true)) / w;
        let tol = 8.0 * f64::from(f32::EPSILON) * magnitude;
        assert!(
            (got - want).abs() <= tol,
            "{case}: shifted NDC axis {axis} is {got}, the algebra's is {want}, off by {} \
             against the f32 rounding bound {tol}",
            (got - want).abs()
        );
    }
    // Depth and w are pass-through: rows 2 and 3 of the matrix are
    // untouched by construction, so the clip z and w agree exactly.
    assert_eq!(out[2], base[2], "{case}: depth is untouched");
    assert_eq!(out[3], base[3], "{case}: w is untouched");
}

/// The fuzzer's counterexample to an absolute tolerance floor
/// (`CAD_FUZZ_SEED=0xe944f229074a29d0`, case 52): a viewport 3819
/// pixels tall and a point at clip `w ≈ 0.096`, where the shifted `y`
/// and a reference taken in `f32` part by 1.75e-3 of NDC, against a
/// floor of 1e-3. Both sides were rounding; neither is a thousandth of
/// a pixel from the algebra.
#[test]
fn cursor_projection_rounds_within_f32_on_a_wide_viewport_near_the_eye() {
    let camera = Camera::new(
        Point3::new(0.0, 0.0, 0.0),
        1.169_741_804_920_349_2,
        -2.273_604_324_169_088,
        -0.931_909_376_557_387_6,
        1.943_038_140_931_303_6,
        1.0,
    )
    .expect("a finite camera");
    shifts_and_scales(
        "the pinned case",
        &camera,
        2.344_639_618_614_043,
        Point3::new(
            -0.647_960_619_479_476,
            -0.420_222_021_991_171_1,
            -0.788_532_260_756_566_6,
        ),
        [0.987_220_2, 0.878_528_54],
        [3_411.910_6, 3_818.809_3],
    );
}

// --- the id alphabet over this suite's own two-copy fixture ---------

/// Two separate copies' patches share no id, every drawn patch's name
/// is `Ok`, and the forward/backward maps agree — the bijection over a
/// fixture whose bodies come from DIFFERENT nodes, where the unit's
/// three-instance row had one node with three bodies.
#[test]
fn two_copies_draw_under_disjoint_ids_and_every_patch_is_named() {
    let tol = Tol::witness();
    let (doc, a, b) = two_blocks(tol);
    let (session, index) = landed(doc, tol);
    let _ = &session;
    let ids = index.ids();
    assert!(!ids.is_empty(), "two blocks draw");
    let mut nodes = std::collections::BTreeSet::new();
    for id in ids.ids() {
        let key = ids.key_of(id).expect("assigned ids invert");
        assert_eq!(ids.id_of(key), Some(id), "the two directions agree");
        nodes.insert(key.node);
        let name = index.name_of(id).expect("every drawn patch is named");
        assert!(
            index.ids_of(name).contains(&id),
            "the name's id list carries the id that named it"
        );
    }
    assert_eq!(
        nodes,
        std::collections::BTreeSet::from([a, b]),
        "both copies are drawn and no third node appears"
    );
    assert_eq!(ids.key_of(IdMap::NOTHING), None, "0 stays reserved");
}

// --- the cursor path as a consumer drives it ------------------------

/// The whole event→op→selection path on this suite's own fixture: a
/// primary click on block A selects a face of A; a second on block B
/// REPLACES it; a click on empty space clears; hover never touches the
/// selection.
#[test]
fn clicks_select_replace_and_clear_and_hover_is_transient() {
    let tol = Tol::witness();
    let (doc, a, b) = two_blocks(tol);
    let (mut session, index) = landed(doc, tol);
    let viewport = ViewportSize {
        width_px: 1600.0,
        height_px: 900.0,
    };
    let aspect = viewport.aspect().expect("a positive aspect");
    // This suite's own framing: the index's scene bounds, not the
    // unit's plate helper.
    let scene = index.scene().expect("the fixture draws");
    let camera = Camera::framing(scene.bounds(), aspect).expect("the fixture frames");
    let cursor_at = |p: Point3<f64>| {
        let ndc = camera
            .project(p, aspect)
            .expect("defined")
            .expect("in front of the eye");
        [
            (ndc[0] + 1.0) * 0.5 * viewport.width_px,
            (1.0 - ndc[1]) * 0.5 * viewport.height_px,
        ]
    };
    // Top-face centres of the two blocks.
    let on_a = cursor_at(Point3::new(0.01, 0.01, 0.01));
    let on_b = cursor_at(Point3::new(0.12, 0.02, 0.02));
    let map = InputMap::default();
    let run = |session: &mut DocSession, events: &[ViewportEvent]| {
        for action in input::pick_stream(&map, events) {
            let op = index
                .op_for(
                    session.evaluation().expect("landed"),
                    &camera,
                    viewport,
                    action,
                )
                .expect("the cursor path answers");
            session.perform(op);
        }
    };
    run(
        &mut session,
        &[ViewportEvent::Click {
            button: PointerButton::Primary,
            pos_px: on_a,
        }],
    );
    let first = session.selection().face().expect("A is selected").clone();
    assert_eq!(first.node, a);
    run(
        &mut session,
        &[
            ViewportEvent::Hover { pos_px: on_a },
            ViewportEvent::Click {
                button: PointerButton::Primary,
                pos_px: on_b,
            },
        ],
    );
    let second = session.selection().face().expect("B replaced A").clone();
    assert_eq!(second.node, b, "single-select: the second pick replaces");
    assert_ne!(first.name, second.name);
    assert_eq!(
        session.hover().map(Hovered::node),
        Some(a),
        "the hover still names A; it is not the selection"
    );
    run(&mut session, &[ViewportEvent::Leave]);
    assert_eq!(session.hover(), None, "leaving clears only the hover");
    assert_eq!(session.selection().face().map(|f| f.node), Some(b));
    // A primary click that meets nothing: empty space far off both.
    run(
        &mut session,
        &[ViewportEvent::Click {
            button: PointerButton::Primary,
            pos_px: [2.0, 2.0],
        }],
    );
    assert_eq!(*session.selection(), Selection::None, "a miss clears");
}

// --- survival, this suite's own walk --------------------------------

/// Delete the picked face's OWNING node through the op vocabulary:
/// the selection value survives, its standing goes dead and typed,
/// the panel rows vanish, and undo brings all of it back.
#[test]
fn deleting_the_owner_kills_the_standing_and_undo_revives_it() {
    let tol = Tol::witness();
    let (doc, a, b) = two_blocks(tol);
    let (mut session, index) = landed(doc, tol);
    let face = index
        .face_at(session.evaluation().expect("landed"), &down(0.01, 0.01))
        .expect("no refusal")
        .expect("block A is under this ray");
    assert_eq!(face.node, a);
    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(session.standing().live());
    assert!(!session.slot_rows().is_empty(), "a live face offers rows");

    let out = session.perform(SessionOp::DeleteNode { node: a });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    assert_eq!(
        session.selection().face(),
        Some(&face),
        "no silent clear: the value is still the picked name"
    );
    let standing = session.standing();
    assert!(!standing.live());
    assert!(
        standing.unresolved().is_some(),
        "typed verdict, not an absence: {standing:?}"
    );
    assert!(session.slot_rows().is_empty(), "affordances are off");
    // The OTHER copy is untouched and still selectable — the dead
    // selection poisoned nothing beside itself.
    session.perform(SessionOp::Select(Selection::Node(b)));
    assert!(session.standing().live());

    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    session.perform(SessionOp::Undo);
    session.pump();
    assert!(
        session.standing().live(),
        "undoing the delete revives the same un-re-picked name"
    );
}

/// Undo across the selection's BIRTH on this suite's own pattern
/// (spacing and count differ from the unit's), picked on the youngest
/// instance's WALL by a horizontal ray rather than the unit's vertical
/// one.
#[test]
fn undo_across_the_birth_of_a_wall_pick_unresolves_and_redo_revives() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui2-r1-pattern", tol);
    let (doc, profile) = inserted(&doc, common::rectangle([0.0, 0.0], 0.03, 0.03), tol);
    let (doc, extrude) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.015),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (doc, pattern) = common::row_of_copies(
        &doc,
        extrude,
        2,
        (pncad::document::TargetAxis::Y, 0.08),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    session.perform(common::recount_op(&session, pattern, 3));
    // The third copy reaches the world through its projection (A10).
    let third = common::session_insert(
        &mut session,
        SessionOp::AddPart {
            of: pattern,
            select: viewer::session::PartSelectSpec::Instance(2),
        },
    );
    session.pump();
    let index = index_of(&session);
    // The third instance spans y ∈ [0.16, 0.19]; a horizontal ray
    // along +x at its mid-height meets its x=0 wall first.
    let wall = common::along_x(1.0, 0.175, 0.0075);
    let face = index
        .face_at(session.evaluation().expect("landed"), &wall)
        .expect("no refusal")
        .expect("the third instance's wall is under this ray");
    assert_eq!(
        face.node,
        common::drawn_node(session.committed_doc(), third),
        "the youngest instance's copy is hit"
    );
    session.perform(SessionOp::Select(Selection::Face(face.clone())));
    assert!(session.standing().live());

    session.perform(SessionOp::Undo);
    session.pump();
    assert_eq!(session.selection().face(), Some(&face));
    assert!(!session.standing().live(), "its birth was undone");
    assert!(session.standing().unresolved().is_some());
    assert!(
        !index.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            delta(),
            viewer::world::Shown::none()
        ))),
        "and the index that answered the pick is stale, to be discarded"
    );

    session.perform(SessionOp::Redo);
    session.pump();
    assert!(session.standing().live(), "redo revives without re-picking");
}

// --- the end-to-end consumer walk on a real gallery document --------

/// **The acceptance walk, headless**: open a real gallery document,
/// aim the cursor by projecting a visible point of the drawn mesh,
/// select through the op vocabulary, watch tree/panel unity through
/// the ONE selection value, delete the owner, watch the typed
/// unresolved state, and undo it all back.
///
/// What this deliberately does NOT touch: the GPU pass, the window,
/// the dialog, and `app.rs`'s widget mapping — the excused surfaces.
#[test]
fn e2e_a_gallery_ring_is_picked_edited_killed_and_revived() {
    let tol = Tol::witness();
    // Coarser than the block fixtures' δ: the ring is a revolve and
    // this row tessellates it twice; picking semantics do not depend
    // on the facet count (implementer-discipline §8 — keep the
    // per-run cost where the claim needs it).
    let ring_delta = common::ring_delta();
    let loaded =
        pncad::document::load(&common::gallery_ring_at(tol), tol).expect("the gallery ring loads");
    let mut session = DocSession::inline(loaded, tol);
    session.pump();
    let index = common::index_of(&session, ring_delta);
    assert!(!index.ids().is_empty(), "the ring draws pickable patches");

    let viewport = ViewportSize {
        width_px: 1440.0,
        height_px: 810.0,
    };
    let aspect = viewport.aspect().expect("a positive aspect");
    let scene = index.scene().expect("the ring draws");
    let camera = Camera::framing(scene.bounds(), aspect).expect("the ring frames");

    // Aim at the centroid of some triangle of the drawn tessellation
    // whose surface faces the camera — derived from the mesh itself,
    // not from knowledge of the ring's dimensions.
    let part = index.parts().first().expect("one part at least");
    let mesh = part.mesh();
    let eye = camera.eye();
    let mut cursor = None;
    'outer: for patch in &mesh.patches {
        for tri in &patch.triangles {
            let [i, j, k] = tri.map(|i| mesh.positions[i as usize]);
            let centroid = Point3::new(
                (i.x + j.x + k.x) / 3.0,
                (i.y + j.y + k.y) / 3.0,
                (i.z + j.z + k.z) / 3.0,
            );
            let n = (j - i).cross(k - i);
            let to_eye = eye - centroid;
            // Comfortably front-facing and comfortably in frame.
            if n.dot(to_eye) > 1.0e-9
                && let Ok(Some(ndc)) = camera.project(centroid, aspect)
                && ndc[0].abs() < 0.9
                && ndc[1].abs() < 0.9
            {
                cursor = Some([
                    (ndc[0] + 1.0) * 0.5 * viewport.width_px,
                    (1.0 - ndc[1]) * 0.5 * viewport.height_px,
                ]);
                break 'outer;
            }
        }
    }
    let cursor = cursor.expect("a framed body shows the camera some triangle");

    // The whole cursor path, exactly as the app runs it.
    let map = InputMap::default();
    let events = [
        ViewportEvent::Hover { pos_px: cursor },
        ViewportEvent::Click {
            button: PointerButton::Primary,
            pos_px: cursor,
        },
    ];
    for action in input::pick_stream(&map, &events) {
        let op = index
            .op_for(
                session.evaluation().expect("landed"),
                &camera,
                viewport,
                action,
            )
            .expect("the cursor path answers");
        session.perform(op);
    }
    let face = session
        .selection()
        .face()
        .expect("the click selected a ring face")
        .clone();
    assert_eq!(
        session.hover().and_then(|h| h.name().cloned()),
        Some(face.name.clone()),
        "hover and click answered the same cursor the same way"
    );

    // Unity: the graph highlights the owner, the panel answers for it,
    // and both read the ONE value.
    let owner = session
        .selection()
        .node(session.doc())
        .expect("a face has an owner");
    assert!(
        session.node_rows().iter().any(|row| row.id == owner),
        "the owning feature is a node row"
    );
    assert!(session.standing().live());
    // The name resolves through the shipped door against the landed
    // pair — the same verdict `standing` reports.
    let (doc, eval) = session.landed_pair().expect("a landed pair");
    assert!(matches!(
        crate::fixture::resolve_at_mint(RunCtx { doc, eval }, &face.name),
        Resolution::Resolved(_)
    ));

    // Kill the owner through the panel's own op; watch the typed
    // unresolved state; nothing crashes, nothing silently clears.
    let out = session.perform(SessionOp::DeleteNode { node: owner });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    assert_eq!(session.selection().face(), Some(&face));
    assert!(!session.standing().live());
    assert!(session.standing().unresolved().is_some());
    assert!(session.slot_rows().is_empty());
    assert!(
        !index.current_for(session.landed_generation().map(|g| PictureKey::of(
            g,
            ring_delta,
            viewer::world::Shown::none()
        ))),
        "the pick index is stale after the re-evaluation and is discarded whole"
    );

    // Undo across the whole episode: the ring is back, the SAME
    // selection value resolves again, and a fresh index picks the
    // same name at the same cursor.
    session.perform(SessionOp::Undo);
    session.pump();
    assert!(session.standing().live(), "the un-deleted owner resolves");
    let fresh = common::index_of(&session, ring_delta);
    let re_hit = fresh
        .op_for(
            session.evaluation().expect("landed"),
            &camera,
            viewport,
            input::PickAction::Select(cursor),
        )
        .expect("the cursor path still answers");
    match re_hit {
        SessionOp::Select(Selection::Face(f)) => {
            assert_eq!(f.name, face.name, "the same cursor picks the same name");
        }
        other => panic!("expected a face selection, got {other:?}"),
    }
}

// --- evidence probe (review record; not a gate) ---------------------

/// EVIDENCE PROBE for the review record — `#[ignore]`d because it must
/// never gate: it DEMONSTRATES that the façade's "unnameable type"
/// seal on `Resolved::entity` does not prevent a `pncad`-only consumer
/// from extracting, storing and comparing an arena-keyed value through
/// type inference — the very acts the PR body says the seal prevents.
/// If the seal is later hardened (field made private, or a wrapper
/// without `PartialEq`/`Copy`), this probe stops compiling; that would
/// be the fix landing, so a red here must never block anything.
#[test]
#[ignore = "GUI-2 R1 evidence probe: documents the payload-field leak through the pncad seal; never a gate"]
fn evidence_probe_an_arena_key_is_storable_and_comparable_via_inference() {
    struct Stash<T>(T);
    let tol = Tol::witness();
    let (doc, a, _) = two_blocks(tol);
    let (session, index) = landed(doc, tol);
    let face = index
        .face_at(session.evaluation().expect("landed"), &down(0.01, 0.01))
        .expect("no refusal")
        .expect("a hit");
    assert_eq!(face.node, a);
    let (d, e) = session.landed_pair().expect("a landed pair");
    let Resolution::Resolved(r) =
        crate::fixture::resolve_at_mint(RunCtx { doc: d, eval: e }, &face.name)
    else {
        panic!("a just-picked name resolves");
    };
    // The type of `r.entity` is never spelled anywhere in this file,
    // yet it is copied out, stored in this consumer's own state, and
    // compared with a later run's key.
    let stored = Stash(r.entity);
    let Resolution::Resolved(again) =
        crate::fixture::resolve_at_mint(RunCtx { doc: d, eval: e }, &face.name)
    else {
        panic!("still resolves");
    };
    assert!(
        stored.0 == again.entity,
        "a layer-3 consumer just compared arena keys across two resolve calls"
    );
    println!(
        "[evidence] pncad-only code stored and compared an arena-keyed value: {:?}",
        stored.0
    );
}
