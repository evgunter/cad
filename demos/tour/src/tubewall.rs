//! **The tube door with a WALL** — `pncad::sweep::tube_along_arc_hollow`,
//! in its two window policies, side by side.
//!
//! `tube` next door renders the SOLID torus door: intent parameters in,
//! stored bit-exactly, over a window `[t0, t1]`. This module renders the
//! same door's hollow sibling on the same spine, the same outer radius
//! and the same window, plus one number the solid door has no seat for —
//! a `wall` thickness. Two scenes, because the door's two window
//! policies produce two genuinely different SOLIDS and the difference is
//! what the pair is for:
//!
//! - **the windowed hollow elbow** — an open elbow of annular
//!   cross-section. Its ends are open, so nothing is enclosed: ONE
//!   shell, no cavity, and the bore is visible in an OPAQUE render at a
//!   camera that looks into a cap. This is the panel that shows a wall
//!   without any translucency trick.
//! - **the full-period hollow torus** — the same tube closed on itself.
//!   The inner wall stops being a visible surface and becomes a
//!   CAVITY: two shells in one solid, the inner one inserted through
//!   the shared void-insertion door by the revolve's own holed path.
//!   A cavity cannot be read from an opaque render at any camera, so
//!   this one is drawn see-through at 45, exactly as the hollow ring
//!   and the bottle's loop tubes are.
//!
//! # What each panel PINS that the other cannot
//!
//! The elbow pins the door's storage contract on a body whose inner
//! wall is a wall: both outer half-walls store the caller's
//! `minor_radius` bit for bit (the solid door's contract, unchanged by
//! growing a bore), and both inner half-walls store
//! `minor_radius - wall` — ONE IEEE subtraction of the caller's own two
//! numbers, which a consumer recovers by writing the same subtraction.
//! It also pins the OUTER walls' triangle counts against the solid
//! tube's: same surface, same window, same δ, so `tube_along_arc`'s
//! outer half-walls and this elbow's must mesh identically, and a
//! sizing change that moved one and not the other would be a fork.
//! And it pins the RECIPE spelling: one placed `Node::HollowTube`
//! evaluates to this elbow, its census, stored bits, per-class triangle
//! counts, corners, volume and area equal to the door's.
//!
//! The torus pins the cavity: `Revolved::cavities` names it,
//! `classify_shells` gives it the `Void` role, and its signed volume is
//! the bore's own closed form negated — the capacity of the pipe, asked
//! for directly rather than inferred from the difference of two
//! numbers.
//!
//! # The torus scene's STEP
//!
//! **The full-period hollow tube leaves as STEP and comes back.** The
//! writer reads its cavity as the void it is and writes one
//! `BREP_WITH_VOIDS`; the scene imports that text back
//! ([`crate::step_round_trip`]), and the import is one solid with one
//! cavity and the same volume — the hollow ring's answer, on the
//! parameter door's shape.
//!
//! # Findings this scene records (the demo-purpose rule)
//!
//! 1. **A wall costs the caller one argument and costs the body its
//!    shell count — but only at the full period.** The two window
//!    policies are one door and one `wall` number, and the caller does
//!    not choose between "a shell" and "an open pipe": the WINDOW
//!    chooses. A consumer who wants a bore they can see into asks for
//!    an arc; a consumer who wants a closed toroidal cavity asks for
//!    the full period and gets a second shell they did not name. Both
//!    are right and neither is announced in the signature — the
//!    `Revolved::cavities` list is where the body says which one
//!    happened, and both scenes read it rather than assuming.
//! 2. **The hollow door is the solid door plus a subtraction, and the
//!    elbow's mesh proves it face for face.** The outer walls are not
//!    "the same kind of surface" as the solid tube's; they are the same
//!    surface, and the assertion below is on triangle counts, which is
//!    the strongest statement the tour can make without reaching into
//!    the sizing lane.
//! 3. **The elbow has a recipe spelling, and it is the same body.**
//!    `recipe_elbow` writes it as one `Node::HollowTube` in a `Doc` —
//!    the node a person modelling a bent pipe would reach for — placed
//!    onto this scene's `+y` axis, and the scene holds the two equal:
//!    census, stored bits, triangle counts per face class (outer walls,
//!    inner walls, caps), corners, and volume and area to the bit. The
//!    hollow ring (`ring`) is the PROFILE door's spelling of a hollow
//!    tube and stays one; this is the parameter door's, through the
//!    document.
//! 4. **Both hollow curved bodies round-trip through STEP.** The
//!    hollow ring and this torus are one shape through two doors, and
//!    each re-imports as one solid with its one cavity.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::geom::Surface;
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::sweep::{CavityOrigin, TubeWindow, tube_along_arc, tube_along_arc_hollow};
use pncad::topo::Body;

use crate::{SceneBody, TourStop, View};

// The spine, the window, the outer radius and the chord budget are
// IMPORTED from `tube`, which owns them. This panel's headline
// assertion is that the two doors' outer walls mesh face for face, and
// that is a statement about the DOORS only if the two scenes cannot
// differ in the fixture — a second copy here would demote it to a
// claim that two constant tables agree. (They are
// `verbs_tubewall.rs`'s constants too, R for R and window for window.)
use crate::scalar::axis_frame;
use crate::tube::{DELTA as DELTA_ELBOW, MINOR as OUTER, R, T0, T1};
use pncad::document::{
    CancelToken, Coord, Dimension, Doc, DocEdit, EvalOptions, Formula, Node, ProfileProgram,
    TargetAxis, apply, evaluate,
};

/// The wall thickness — the one number the solid door has no seat for
/// (`verbs_tubewall.rs::WALL`).
const WALL: f64 = 0.125;
/// The bore's radius, as the caller recovers it: ONE IEEE subtraction.
const INNER: f64 = OUTER - WALL;
/// The full period sweeps 2π of spine where the window sweeps 1.5 rad
/// — 4.2× the arc at the same chord budget — so this panel spends a
/// coarser one. It is a montage panel, not a measurement of the
/// schedule; the elbow is where the schedule is compared.
const DELTA_TORUS: f64 = 2e-2;

/// The hollow door at this scene's constants, for either window.
fn hollow(window: TubeWindow<f64>, tol: Tol) -> pncad::sweep::Revolved<f64> {
    tube_along_arc_hollow::<f64>(
        axis_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol,
        ),
        R,
        window,
        OUTER,
        WALL,
        tol,
    )
    .expect("the hollow tube builds")
}

/// **The same elbow, as a recipe** — one `Node::HollowTube`, the
/// spelling a person modelling in a `Doc` writes for "a bent pipe of
/// this radius and this wall", placed so its spine axis stands on the
/// world's `+y` where the door call above puts it. The node is built
/// about its own `z`, its window read from its own `x`; a quarter turn
/// back about `x` carries that `z` onto `+y` and leaves `x` where it
/// is.
fn recipe_elbow(tol: Tol) -> pncad::topo::AtRestBody<f64> {
    let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a finite length");
    let ang = |v: f64| Formula::literal(v, Dimension::Angle).expect("a finite angle");
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("hollow-elbow", tol);
    let node = Node::HollowTube {
        major_radius: len(R),
        // Qualified because this module also holds the sweep door's
        // `TubeWindow`, a different type under the same name
        // (work/pydoor/the-preludes-tube-window-is-not-the-tube-nodes.md).
        window: pncad::document::TubeWindow::Arc {
            t0: ang(T0),
            t1: ang(T1),
        },
        minor_radius: len(OUTER),
        wall: len(WALL),
    };
    // Inserted by hand: Rust's document authoring has no `Doc::insert`
    // (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md).
    let applied = apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the edit applies");
    doc = applied.doc;
    let tube = applied.record.minted.expect("insert mints an id");
    let placed = crate::world::in_world_by(
        &doc,
        tube,
        vec![(
            Coord::Spin(Some(TargetAxis::X)),
            crate::world::turn(4, true),
        )],
        tol,
    );
    let ev = evaluate::<f64>(
        &placed.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    let value = ev
        .value(placed.placement)
        .expect("the placed hollow tube evaluated");
    match value.payload.one_body() {
        Some(Some(b)) => crate::world::in_its_space(b, tol).at_f64().clone(),
        _ => panic!("expected a body, got {:?}", value.payload),
    }
}

/// Every torus wall's stored minor radius, as the body holds it.
fn stored_minors(body: &Body<f64>) -> Vec<f64> {
    body.faces()
        .filter_map(|(fk, _)| match body.face_surface(fk) {
            Ok(Surface::Torus { ring, .. }) => Some(ring.minor_radius()),
            _ => None,
        })
        .collect()
}

/// **The door's storage contract, executed on the scene body.** The
/// outer wall carries the caller's number; the inner carries the
/// caller's own subtraction. `==` on the bits, not a tolerance — that
/// is what the door exists for.
fn assert_intent_stored_bit_exact(body: &Body<f64>, what: &str) {
    let mut got: Vec<u64> = stored_minors(body).iter().map(|r| r.to_bits()).collect();
    got.sort_unstable();
    let mut want = vec![
        INNER.to_bits(),
        INNER.to_bits(),
        OUTER.to_bits(),
        OUTER.to_bits(),
    ];
    want.sort_unstable();
    assert_eq!(
        got, want,
        "{what}: two half-walls per circle, each storing the authored outer radius \
         {OUTER} or the caller's own subtraction {OUTER} - {WALL} = {INNER}, BIT for \
         bit — if this drifts, the profile -> bulge -> radius reconstruction the door \
         retired has come back through the wall"
    );
}

/// The triangle count of every torus face of `body` whose stored minor
/// radius is `r`, read off a mesh of that body — one tessellation per
/// body, since the scene compares two bodies' walls and not two
/// budgets.
fn wall_triangles(body: &Body<f64>, mesh: &pncad::mesh::Mesh, r: f64) -> Vec<usize> {
    let mut counts: Vec<usize> = body
        .faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(Surface::Torus { ring, .. }) if ring.minor_radius().to_bits() == r.to_bits()
            )
        })
        .map(|(k, _)| {
            mesh.patches
                .iter()
                .find(|p| p.face == k)
                .expect("every face is meshed")
                .triangles
                .len()
        })
        .collect();
    // Sorted, so what the comparison below means is "the same multiset
    // of wall meshes" rather than "the same faces in the same iteration
    // order". Face order is the slotmap's business, and a reorder would
    // false-red an assertion that is about the SCHEDULE.
    counts.sort_unstable();
    counts
}

/// The triangle count of every planar face of `body` — the elbow's
/// annular caps — read off `mesh`, sorted as [`wall_triangles`] is.
fn cap_triangles(body: &Body<f64>, mesh: &pncad::mesh::Mesh) -> Vec<usize> {
    let mut counts: Vec<usize> = mesh
        .patches
        .iter()
        .filter(|p| matches!(body.face_surface(p.face), Ok(Surface::Plane { .. })))
        .map(|p| p.triangles.len())
        .collect();
    counts.sort_unstable();
    counts
}

pub fn stops(tol: Tol) -> Vec<TourStop> {
    let mut out = Vec::new();

    // ---- the windowed hollow elbow: a wall you can look down ----
    let elbow = hollow(TubeWindow::Arc { t0: T0, t1: T1 }, tol);
    assert_eq!(
        elbow.body.shells().count(),
        1,
        "an open elbow encloses nothing: one shell"
    );
    assert!(
        elbow.cavities.is_empty(),
        "a window has open ends, so it has no cavity"
    );
    assert_eq!(
        elbow.body.faces().count(),
        6,
        "two half-walls per circle + two annular caps"
    );
    assert_intent_stored_bit_exact(&elbow.body, "the elbow");

    // Pappus on the ANNULUS: section area A = π(rₒ² − rᵢ²), centroid on
    // the spine at distance R, swept θ. The walls are the curve form
    // (θ·R·2πr each), the caps flat annuli.
    let theta = T1 - T0;
    let area = PI * (OUTER * OUTER - INNER * INNER);
    let v_elbow = theta * R * area;
    let a_elbow = theta * R * 2.0 * PI * (OUTER + INNER) + 2.0 * area;
    let props = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&elbow.body, tol),
        tol,
        crate::printed(),
    )
    .expect("mass properties");
    assert!(
        ((props.enclosure.volume - v_elbow) / v_elbow).abs() < 1e-12,
        "elbow V = {} vs the Pappus form {v_elbow}",
        props.enclosure.volume
    );
    assert!(
        ((props.enclosure.surface_area - a_elbow) / a_elbow).abs() < 1e-12,
        "elbow A = {} vs the closed form {a_elbow}",
        props.enclosure.surface_area
    );
    assert_eq!(props.enclosure.volume_pad, 0.0, "closed forms need no pad");

    // The elbow is hollow as a NUMBER: the solid tube of the same
    // window over the same spine is heavier by exactly the bore, which
    // is the same Pappus form on the inner disc.
    let solid = tube_along_arc::<f64>(
        axis_frame(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_y(),
            Vec3::unit_x(),
            tol,
        ),
        R,
        TubeWindow::Arc { t0: T0, t1: T1 },
        OUTER,
        tol,
    )
    .expect("the solid elbow builds")
    .body;
    let solid_props = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&solid, tol),
        tol,
        crate::printed(),
    )
    .expect("mass properties");
    let bore = theta * R * PI * INNER * INNER;
    assert!(
        ((solid_props.enclosure.volume - props.enclosure.volume - bore) / bore).abs() < 1e-12,
        "the bore is {}, closed form {bore}",
        solid_props.enclosure.volume - props.enclosure.volume
    );

    // Finding 2, executed: the outer walls are the SOLID door's own
    // surface over the same window at the same δ, so they mesh
    // identically. A sizing change that moved one and not the other
    // would be a semantic fork the census could not see.
    let elbow_mesh = pncad::mesh::tessellate(&elbow.body, DELTA_ELBOW, tol)
        .expect("the hollow elbow tessellates");
    let solid_mesh =
        pncad::mesh::tessellate(&solid, DELTA_ELBOW, tol).expect("the solid elbow tessellates");
    let outer_here = wall_triangles(&elbow.body, &elbow_mesh, OUTER);
    let outer_solid = wall_triangles(&solid, &solid_mesh, OUTER);
    assert_eq!(
        outer_here, outer_solid,
        "the hollow door's OUTER walls are the solid door's, face for face at δ = \
         {DELTA_ELBOW} — growing a bore must not resize the wall outside it"
    );
    let inner_here = wall_triangles(&elbow.body, &elbow_mesh, INNER);

    let (ve, ee, fe) = (
        elbow.body.vertices().count(),
        elbow.body.edges().count(),
        elbow.body.faces().count(),
    );
    // The census, pinned ABSOLUTELY: each annular cap splits both of
    // its circles at the two seam meridians (2 outer + 2 inner
    // vertices, 4 arcs), and the four longitudinal seams run cap to
    // cap. A face appearing or vanishing fails here rather than only
    // shifting the tessellation baseline's per-scene total.
    assert_eq!((ve, ee, fe), (8, 12, 6), "elbow census");

    // ---- the same elbow through the recipe: `Node::HollowTube` ----
    let twin = recipe_elbow(tol);
    assert_intent_stored_bit_exact(&twin, "the recipe elbow");
    assert_eq!(
        (
            twin.shells().count(),
            twin.vertices().count(),
            twin.edges().count(),
            twin.faces().count(),
        ),
        (1, ve, ee, fe),
        "the recipe's hollow tube has the door's census"
    );
    let twin_mesh =
        pncad::mesh::tessellate(&twin, DELTA_ELBOW, tol).expect("the recipe elbow tessellates");
    let door_caps = cap_triangles(&elbow.body, &elbow_mesh);
    assert_eq!(door_caps.len(), 2, "the door's elbow has two planar caps");
    for (class, twin_counts, door_counts) in [
        (
            "outer walls",
            wall_triangles(&twin, &twin_mesh, OUTER),
            outer_here.clone(),
        ),
        (
            "inner walls",
            wall_triangles(&twin, &twin_mesh, INNER),
            inner_here.clone(),
        ),
        ("caps", cap_triangles(&twin, &twin_mesh), door_caps),
    ] {
        assert_eq!(
            twin_counts, door_counts,
            "the recipe elbow's {class} mesh at the door's triangle counts at δ = {DELTA_ELBOW}"
        );
    }
    // The meshes and the measures below cannot see a mirrored window,
    // so the placement is held to the door's frame by its corners.
    let corners = |b: &Body<f64>| {
        let mut ps: Vec<[f64; 3]> = b.vertex_points().map(|(_, p)| [p.x, p.y, p.z]).collect();
        ps.sort_by(|a, b| a.partial_cmp(b).expect("finite coordinates"));
        ps
    };
    for (got, want) in corners(&twin).iter().zip(corners(&elbow.body)) {
        let gap = (0..3).map(|k| (got[k] - want[k]).abs()).fold(0.0, f64::max);
        assert!(
            gap < 1e-12,
            "the placed recipe elbow's corner {got:?} stands where the door's {want:?} does"
        );
    }
    let twin_props =
        pncad::topo::mass_properties(&crate::booleans::at_rest(&twin, tol), tol, crate::printed())
            .expect("mass properties");
    assert_eq!(
        (
            twin_props.enclosure.volume,
            twin_props.enclosure.surface_area
        ),
        (props.enclosure.volume, props.enclosure.surface_area),
        "the recipe and the door build one solid: V and A equal to the bit"
    );

    out.push(TourStop {
        name: "hollowelbow",
        caption: "THE WINDOWED HOLLOW ELBOW (a wall, and an open bore)".to_string(),
        // Montage cell RETIRED by the montage-v3 curation (Ev,
        // 2026-08-30), with `hollowtorus` and `hollowring`. This was
        // the sheet's one picture of a WALL THICKNESS without a
        // translucency trick, and it goes with the cavity panels it
        // was the contrast for: the trio spent three cells on one
        // idea. Everything the panel pinned is a number or an export,
        // not a pixel — the stored `minor_radius`/`minor_radius - wall`
        // bits, the triangle-count identity against the solid tube —
        // and all of it stays, on the standalone render.
        montage: false,
        story: "the tube door's hollow sibling over `tube`'s own wedge — same spine, \
                same outer radius, same window, plus a wall. The ends are OPEN, so the \
                annular section is on screen and the bore reads without any \
                transparency",
        ops: "sweep::tube_along_arc_hollow(origin, +y, +x, R = 2, Arc{t0 = 0.25, \
              t1 = 1.75}, r = 0.5, wall = 0.125): the annular section is a second \
              directly constructed traversal at r - wall, handed to the SAME revolve \
              machinery as a hole loop — no second construction, no fork. Its recipe \
              twin is Node::HollowTube, the same five numbers in a Doc, placed",
        delta: DELTA_ELBOW,
        note: Some(format!(
            "{ve} vertices, {ee} edges, {fe} faces in ONE shell and no cavity — a \
             window has open ends, so nothing is enclosed and `Revolved::cavities` is \
             empty. Hollow as a number: V = {:.9} m³ = θ·R·π(rₒ²−rᵢ²) by Pappus on the \
             ANNULUS, and the SOLID tube over the same window is heavier by exactly the \
             bore, {bore:.9} m³; A = {:.9} m² counts the inner wall and both annular \
             caps. Both at zero enclosure pad. The door's storage contract survives the \
             wall: both outer half-walls store minor_radius == {OUTER} bit for bit, and \
             both inner half-walls store minor_radius - wall == {INNER}, ONE IEEE \
             subtraction of the caller's own two numbers (asserted with == on the bits). \
             At δ = {DELTA_ELBOW} the outer walls mesh at {outer_here:?} triangles — \
             EQUAL, face for face, to the solid `tube_along_arc` panel's, since they are \
             the same surface over the same window — and the inner walls at \
             {inner_here:?}. The SAME elbow written as a recipe — one \
             Node::HollowTube {{ major_radius, window: Arc, minor_radius, wall }}, placed \
             a quarter turn about x so its own z stands on +y — evaluates to this body: \
             the same census, the same stored bits, the same triangle counts on its \
             outer walls, inner walls and caps, the same corners, and V and A equal to \
             the bit",
            props.enclosure.volume, props.enclosure.surface_area
        )),
        // `tube`'s camera: the ring lies in the world XZ plane (its
        // axis is +y), and 18 degrees off +y is where the window reads
        // as an angle AND the near cap is shaded rather than flat. On
        // this body that cap is an ANNULUS, which is the panel's whole
        // subject.
        view: View {
            elev: 28.0,
            azim: 72.0,
            up: 'z',
        },
        bodies: vec![SceneBody::plain(
            "hollowelbow",
            [0.72, 0.55, 0.38],
            elbow.body.into_body(),
        )],
    });

    // ---- the full period: the inner wall becomes a cavity ----
    let torus = hollow(TubeWindow::Full, tol);
    assert_eq!(
        torus.body.shells().count(),
        2,
        "outer boundary + the cavity, in ONE solid"
    );
    assert_eq!(torus.cavities.len(), 1, "one cavity per hole loop");
    let bore = torus
        .cavity(CavityOrigin::Hole { loop_index: 1 })
        .expect("the bore's cavity");
    assert_ne!(bore, torus.regions[0].shell, "the cavity is not the outer");
    assert_eq!(
        torus.body.get_shell(bore).expect("the cavity shell").solid,
        torus.regions[0].solid,
        "the cavity belongs to the tube's own solid"
    );
    assert_intent_stored_bit_exact(&torus.body, "the torus shell");

    // The torus closed forms — outer minus bore, and an area that
    // counts the inner wall.
    // Finished once: the props and the shell roles below both read it.
    let torus_at_rest = crate::booleans::at_rest(&torus.body, tol);
    let props_t = pncad::topo::mass_properties(&torus_at_rest, tol, crate::printed())
        .expect("mass properties");
    let v_solid_t = 2.0 * PI * PI * R * OUTER * OUTER;
    let v_want = 2.0 * PI * PI * R * (OUTER * OUTER - INNER * INNER);
    let a_want = 4.0 * PI * PI * R * (OUTER + INNER);
    assert!(
        ((props_t.enclosure.volume - v_want) / v_want).abs() < 1e-12,
        "torus V = {} vs the closed form {v_want}",
        props_t.enclosure.volume
    );
    assert!(
        ((props_t.enclosure.surface_area - a_want) / a_want).abs() < 1e-12,
        "torus A = {} vs the closed form {a_want}",
        props_t.enclosure.surface_area
    );
    assert_eq!(
        props_t.enclosure.volume_pad, 0.0,
        "closed forms need no pad"
    );

    // The cavity's own capacity, asked for directly (the hollow ring's
    // finding 2, on this door's shape): the `Void`-role shell IS the
    // named cavity, and its signed volume is the bore's closed form
    // negated by the orientation convention.
    let classes =
        pncad::topo::classify_shells(&torus_at_rest, tol).expect("per-shell classification");
    let voids: Vec<_> = classes
        .iter()
        .filter(|c| c.role == pncad::topo::ShellRole::Void)
        .collect();
    assert_eq!(voids.len(), 1, "one cavity, one Void shell");
    assert_eq!(voids[0].shell, bore, "the Void shell is the named cavity");
    let v_bore_t = 2.0 * PI * PI * R * INNER * INNER;
    assert!(
        ((voids[0].enclosure.volume + v_bore_t) / v_bore_t).abs() < 1e-12,
        "the cavity's capacity is {} vs the closed form -{v_bore_t}",
        voids[0].enclosure.volume
    );

    let (vt, et, ft) = (
        torus.body.vertices().count(),
        torus.body.edges().count(),
        torus.body.faces().count(),
    );
    // Absolute, and the same numbers the one-call hollow ring carries:
    // per shell, 2 half-tube walls, 2 seam meridians, 2 full-period
    // rims and 2 vertices, twice over.
    assert_eq!((vt, et, ft), (4, 8, 4), "torus-shell census");
    let trip = crate::step_round_trip("hollowtorus", &torus.body, tol);

    out.push(TourStop {
        name: "hollowtorus",
        caption: "THE FULL-PERIOD HOLLOW TUBE (the bore becomes a cavity)".to_string(),
        // Montage cell RETIRED by the montage-v3 curation (Ev,
        // 2026-08-30) — see `hollowelbow` above and `ring::hollowring`,
        // which is this same shape through the profile door and goes
        // with it. The cavity, its `Void` shell role and the negated
        // bore volume are printed; the STEP round trip still runs on
        // every pass.
        montage: false,
        story: "the SAME door, the same spine and the same wall, closed on itself. At \
                the full period the inner wall stops being a visible surface and \
                becomes a toroidal CAVITY — a second shell the caller never named",
        ops: "sweep::tube_along_arc_hollow(origin, +y, +x, R = 2, TubeWindow::Full, \
              r = 0.5, wall = 0.125): the inner traversal closes and enters as a \
              REVERSED cavity shell through the shared void-insertion door, by the \
              revolve's own holed-profile path — the hollow ring's route, reached \
              from the parameter door",
        delta: DELTA_TORUS,
        note: Some(format!(
            "{vt} vertices, {et} edges, {ft} faces over TWO shells in one solid — the \
             hollow ring's census exactly, reached through the INTENT-parameter door \
             instead of through a holed profile. V = {:.9} m³ against 2π²R(rₒ²−rᵢ²), \
             where the solid tube of the same outer radius would be {v_solid_t:.9}; \
             A = {:.9} m² = 4π²R(rₒ+rᵢ). The cavity is asked for directly rather than \
             inferred: `classify_shells` gives it the Void role and its signed volume is \
             {:.9} m³, the bore's own capacity negated by the orientation convention. \
             Drawn see-through at 45 because a cavity cannot be read from an opaque \
             render at any camera — the elbow panel next door is the same wall with the \
             ends OPEN, which is why that one needs no transparency. It leaves as STEP — \
             one BREP_WITH_VOIDS, the cavity its void — and imports back as one solid \
             with {} cavity and V = {:.9} m³. δ = {DELTA_TORUS} rather than the elbow's \
             {DELTA_ELBOW}: the full period sweeps 2π of spine where the window sweeps \
             {theta}, so the same chord budget would cost 4.2x the mesh",
            props_t.enclosure.volume,
            props_t.enclosure.surface_area,
            voids[0].enclosure.volume,
            trip.voids,
            trip.volume
        )),
        // The hollow ring's camera, for the same reason and on the same
        // kind of body: the tube axis is +y, and this elevation shows
        // the bore's silhouette through the wall.
        view: View {
            elev: 24.0,
            azim: -55.0,
            up: 'y',
        },
        bodies: vec![
            SceneBody::plain("hollowtorus", [0.52, 0.60, 0.78], torus.body.into_body())
                .transparent(45),
        ],
    });

    out
}
