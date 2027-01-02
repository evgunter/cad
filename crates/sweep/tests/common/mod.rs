//! Shared vocabulary for the sweep test corpus: section authoring
//! below, the orientation checking in [`orient`], the vented-cavity
//! fixtures in [`cavity`] and the closed forms in [`oracles`].
//!
//! **Routing rule**, so a further home does not appear without one.
//! These are the places a `sweep` suite can share from, and an item
//! lives at the narrowest one all of its consumers can reach:
//!
//! - `sweep::test_support` — fixtures the LIBRARY can build, reachable
//!   from in-crate tests, from here, and (behind the same dev-only
//!   feature) from another crate's suites, which is where a fixture
//!   with consumers OUTSIDE this crate has to live: the lofted elbow
//!   the `mesh` and `step-export` suites meter is there for that
//!   reason;
//! - this module — section authoring, the profile vocabulary a suite
//!   builds a body FROM;
//! - [`interval`] — the `Interval` literals (`iv`, `p2`, `v2`, `p3`,
//!   `v3`) an interval-lane suite authors with (section authoring,
//!   same routing);
//! - [`orient`] — what a suite CHECKS of a body it built, by reading
//!   POSITIONS off the shipped charts;
//! - [`cap_rims`] — what a suite checks of a body's CAP RIMS: the
//!   boundary walk, the face across a rim, and the description each
//!   rim carries. A reader, not an evaluator, which is why it is not
//!   [`orient`];
//! - [`census`] — a built body's ring count and genus through the
//!   kernel's census door: a check of a body, so beside [`orient`];
//! - [`operands`] — the plain named bodies a boolean row puts
//!   something else against: the shared boxes and the conic corpus's
//!   rounded plate (body authoring, same routing);
//! - [`beside`] — what a blend or a draft says of the solids beside the
//!   one it changes: a check of what a door hands back, beside [`census`];
//! - [`draft_scene`] — the block, the cuts and the picks of a face that
//!   the draft rows build and select with (body authoring plus the one
//!   reader that goes with it);
//! - [`approx`] — the `Surface::Approx` surgery vocabulary (body
//!   authoring, so it routes to this module rather than to a suite);
//! - [`cavity`] — the vented-cavity fixture vocabulary (body
//!   authoring, same routing);
//! - [`bores`] — bored bodies, the plane cuts through them and the
//!   section faces of a half (body authoring plus one reader, as
//!   [`latitude_seam`]);
//! - [`charts`] — a body's faces grouped by the surface they wear, and
//!   the `ChartMove` sets the offset doors take: what a suite drives a
//!   door WITH, which is neither a body nor a check of one;
//! - [`oracles`] — closed-form volumes, which are neither: a truth
//!   derived without the kernel, so its own doc carries the rule for
//!   which per-suite spellings may come here at all;
//! - [`sphere_recut`] — the certified sphere-recut fixture and the one
//!   measurement taken of it, a group two suites' rows name (body
//!   authoring, same routing);
//! - [`germ_pair`] — the intersecting equal-radius cylinder pair (body
//!   authoring, same routing);
//! - [`cone_nappe`] — the cone-nappe fixtures and the corner walk a
//!   cone face is checked with (body authoring plus the one reader that
//!   goes with it);
//! - [`latitude_seam`] — the same-surface latitude-seam fixtures and the
//!   readers their rows run over them (body authoring plus readers that
//!   evaluate no surface);
//! - [`shell_operands`] — the `shell` verb's operands and the two role
//!   readers its rows run over them (body authoring plus readers that
//!   evaluate no surface, as [`latitude_seam`]);
//! - [`torus_walls`] — the torus-walled revolves the offset-axial door
//!   is measured on, and the cavity it carves in one (body authoring,
//!   same routing);
//! - [`bead`] — the drilled bead, the smallest valid body whose faces
//!   wrap the azimuth alone (body authoring, same routing);
//! - [`cert_corpus`] — the valid and corrupt bodies the certified doors
//!   and their `_structural` twins are walked over (body authoring,
//!   same routing);
//! - [`pcurve_rows`], [`bitdump`] and [`contact_edges`] — what a suite
//!   reads OFF a body it built to diff or count it: every stored pcurve
//!   row as text, the whole body bit for bit, and how its contact edges
//!   are described. Readers of stored data that evaluate nothing, so
//!   they route beside [`cap_rims`] rather than into [`orient`];
//! - [`poses`] — the rigid poses a re-posed row asks its question at:
//!   what a suite drives a door WITH, as [`charts`];
//! - [`certificates`] — a built body's stored edge certificates
//!   against a fresh re-certification: a check of a body that
//!   evaluates, so it routes beside [`orient`] rather than beside the
//!   readers of stored data;
//! - [`touch_union`] — every op on two operands that touch only along
//!   a line, held to what the touch owes: a check of a body, so beside
//!   [`solid_truth`];
//! - [`revert_ops`] — ∖ in both operand orders and ∩: what a suite
//!   drives a door WITH, as [`poses`];
//! - [`differential`] — the differential batteries' polygon oracles,
//!   their one per-pose `outcome` line, the reflex-corner pose and the
//!   near-tangent corner poses: a
//!   truth derived without the kernel plus the check every battery
//!   prints, so beside [`oracles`];
//! - [`stations`] — a station cut back into a rim by hand, and the
//!   reader that finds stations on a body: body authoring plus the one
//!   reader its rows check with, as [`cone_nappe`];
//! - [`oblique`] — the oblique clip, a body cut by a turned cube so
//!   its corners are oblique trihedra (body authoring, same routing);
//! - [`op_census`] — every op of an operand and a partner held to a
//!   typed refusal or a measured body, and the ops that build to one
//!   `V(O ∩ B)`: a check of a body, so beside [`solid_truth`];
//! - [`pinch_cones`] — a boolean's cones at a point from the operands'
//!   convex pieces, and the vertices a built body holds there: a truth
//!   derived without the kernel plus the check against it, so beside
//!   [`differential`];
//! - [`solid_truth`] — the operands' point membership in closed form
//!   and the check of a boolean's body against it (volume, tier 3,
//!   `point_in_solid`): a truth plus the check against it, so beside
//!   [`differential`];
//! - [`quadrature`] — the 7–15 Gauss–Kronrod panel the volume oracles
//!   integrate with: a tool for deriving a truth without the kernel,
//!   so beside [`oracles`];
//! - [`enclosure`] — the box an `Interval` loft row lofts over, and
//!   the check of the enclosing body against one member's `f64` loft:
//!   a check of a body, so beside [`orient`];
//! - [`crossing`] — which recorded predicates are the Boolean's
//!   crossing pipeline: what a suite checks of a `k_stats` bracket, so
//!   beside [`census`];
//! - [`k_rows`] — the ε a child process at a K of its own runs at:
//!   what a suite drives a door WITH, as [`poses`];
//! - [`rolling`] — a fitted band against the ball it stands for, and the
//!   rod cut off out of square: a check of a body that evaluates, so
//!   beside [`orient`];
//! - `revolve_common` — the revolve suites' own, and the place `eps`
//!   presently lives despite belonging to no verb.
//!
//! A helper one suite uses stays in that suite.
//!
//! **Two rules bind every module here, and both are checkable by
//! reading**: each module says which of its neighbours it deliberately
//! did NOT absorb, as a list that claims to be the whole of it; and
//! every suite that keeps its own copy of something this tree holds
//! says why AT the copy.
//!
//! The second rule has a MARKER so it can be compared rather than
//! sampled: every such copy's note carries the literal
//! ``NOT `common::`` naming the item it is not, on ONE line, so
//!
//! ```text
//! grep -rn 'NOT `common::' crates/sweep/tests
//! ```
//!
//! returns exactly the kept copies inside this crate and nothing else.
//! Its hits and the modules' own lists name the same set; a hit
//! missing from a list, or a list entry with no hit, is the rule
//! broken. (Copies OUTSIDE `crates/sweep` are out of the recipe's
//! scope by construction — [`oracles`]'s list names the ones it knows
//! of, and they are tracked as their own item.)
//!
//! Section authoring (LIB-U3): loft sections in the profile
//! vocabulary, one copy per crate. Cross-crate constant deduplication
//! (the 1/16-offset table relation) is LIB-U6's territory,
//! deliberately not built here.

#![allow(dead_code)]
// one instance per binary; no single consumer uses all of it
// Why a helper tree allows these: `crates/editor-core/tests/fixture/mod.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

/// Orientation checking: the face-facing probe and the two level-set
/// indexes it decides against. Split out because it is a different kind
/// of shared thing from the section authoring below — not a fixture,
/// but the check several suites make of a body they built.
pub mod orient;

/// Reading a built body's cap rims — the boundary walk, the face
/// across a rim, and the description each rim carries. What a suite
/// CHECKS of a body it built, so it routes beside [`orient`] rather
/// than into it: nothing here evaluates a surface.
pub mod cap_rims;

/// An escalation read by its valid margin in band, for the rows that pin
/// one.
pub mod escalation;

/// The Euler–Poincaré census — a built body's ring count and genus,
/// through the kernel's census door. A check several suites make of
/// a body they built, so it routes beside [`orient`].
pub mod census;

/// The plain named operands — the axis-aligned boxes more than one
/// suite builds a boolean from, and the rounded plate the conic
/// corpus cuts against. Body authoring, so it routes here.
pub mod operands;

/// Two bars at rest across each other whose seat holds an arc, and the
/// prism they are made of. Body authoring, so it routes here.
pub mod arc_seats;

/// The `Surface::Approx` surgery vocabulary — the pulled-back base,
/// the fixtures the OFF-C rows convert, and the surface + carrier +
/// pcurve surgery itself. Body authoring, so it routes here.
pub mod approx;
pub mod beside;
pub mod draft_scene;

/// The vented-cavity fixture vocabulary the concave blend suites
/// carve — brick, rod, prism, the vented cavity itself and the
/// find-an-edge-by-its-endpoints traversal. Body authoring, so it
/// routes here.
pub mod cavity;

/// Bored bodies and the plane cuts through them, and the section faces
/// a split half carries. Body authoring plus the one reader the split
/// suites share, so it routes here.
pub mod bores;

/// A body's charts — its faces grouped by the surface they wear — and
/// the `ChartMove` sets the simultaneous offset doors take. What a
/// suite drives a door WITH, so it routes here rather than into a
/// suite.
pub mod charts;

/// The intersecting equal-radius cylinder pair — the germ lane's
/// fixture and the parameter-identity channel's, one authoring for
/// the one door both read. Body authoring, so it routes here.
pub mod germ_pair;

/// The cone-nappe fixtures and the corner walk the SHELL-6 suites
/// share — two mirrored frustums, the coned tube, and the reader that
/// takes a face's own corner stations. Body authoring plus the one
/// reader three suites check a cone face with, so it routes here.
pub mod cone_nappe;

/// A pole or a cone's apex reached by one wrap edge, built from a full
/// revolve by Euler operators: the fixture the wrap-tip suites read.
/// Body authoring, so it routes here.
pub mod wrap_tip;

/// A built body against its analytic region: closed-form volume, tiers 3
/// and 3′, and point membership at a lattice. A check several suites
/// make of a body they built, so it routes beside [`orient`].
pub mod membership;

/// The same-surface latitude-seam fixtures the SHELL-9 suites and
/// `revert_plane_charts` share — the collinear-cap drum, the two-arc
/// sphere, the axial door's cavity of either — and the three readers
/// their rows run over one (the graft's meter, the void evidence, a
/// body's plane-chart images). Body authoring plus readers that
/// evaluate no surface, so it routes here.
pub mod latitude_seam;

pub mod k_rows;

/// The keel trees in the plane: a block less V-grooves whose floors
/// meet end to end, at any scalar. Body authoring, so it routes here.
pub mod keel_tree;

pub mod semicircle_wall;

/// The `Interval` literals — a scalar, and points and vectors from
/// exact `f64` coordinates. What an interval-lane
/// suite authors its profile and placements with, so it routes here.
pub mod interval;

/// The closed-form volumes those suites meter against. Not a fixture
/// and not a check of a body, but a truth derived WITHOUT the kernel;
/// its module doc carries the rule for which per-suite spellings come
/// here and which are second derivations that must not.
pub mod oracles;

/// The certified sphere-recut fixture — its plate, its ball and the
/// enclosure width its subtract is measured to escalate on — which two
/// suites' rows run as one fixture. Body authoring, so it routes here.
pub mod sphere_recut;

/// Whether a result's sphere faces are maximal over the cuts its
/// operands wrote ([`maximal_spheres::assert_spheres_maximal`]). A reader
/// over stored carriers that evaluates no surface, so it routes here.
pub mod maximal_spheres;

/// The `shell` verb's operands — the vessel, the tube, the hollow box
/// and the two-void box — and the two role readers a shell row runs
/// over them. Body authoring plus readers that evaluate no surface, so
/// it routes here.
pub mod shell_operands;

/// The torus-walled revolves — the barrel, the teapot's belly and the
/// sectioned vessel with its cavity through the axial door. Body
/// authoring, so it routes here.
pub mod torus_walls;

/// The certification corpus — valid bodies, their reverted twins and
/// the `f64`-only corrupt constructions — the certified/`_structural`
/// door pairs are walked over. Body authoring, so it routes here.
pub mod cert_corpus;

/// Every stored pcurve row of a body as text: the bit-for-bit form two
/// bodies' rows are compared by, and the dump form a base/head diff
/// reads. What a suite CHECKS of a body, so it routes here.
pub mod pcurve_rows;

/// The reviewer bit-identity dump and the `BITDUMP_DIR` channel that
/// arms it. What a suite reads off a body, so it routes here.
pub mod bitdump;

/// The counts of a carved body's contact-edge descriptions — intrinsic
/// tangency, or chart image. What a suite CHECKS of a body, so it
/// routes here.
pub mod contact_edges;

/// The rigid poses a re-posed row asks its question at: the torax
/// rows' one re-pose and the six-pose set. What a suite drives a door
/// WITH, so it routes here.
pub mod poses;

/// ∖ in both operand orders and ∩. What a suite drives a door WITH, so
/// it routes here.
pub mod revert_ops;

/// The drilled bead: a bore cylinder and a sphere zone, each a whole
/// turn. Body authoring, so it routes here.
pub mod bead;

/// A built body's stored edge certificates against a fresh
/// re-certification: the check the carrying grafts are pinned with.
pub mod certificates;
/// The differential batteries' polygon oracles, per-pose outcome line
/// and reflex-corner pose.
pub mod differential;
/// The cones of a boolean's boundary at a point, read without the
/// kernel from the operands' convex pieces, and the vertices a built
/// body holds there: a truth plus the check of a body against it, so
/// beside [`differential`].
pub mod pinch_cones;
/// The operands' point membership in closed form, and the check every
/// body a boolean returns is held to against it (volume, tier 3,
/// `point_in_solid`): a truth plus the check of a body against it, so
/// beside [`differential`].
pub mod solid_truth;
/// Every op on two operands that touch only along a line, held to
/// what a touch owes (the operand back, empty, two solids with the
/// edge–edge record): a check of a body, so beside [`solid_truth`].
pub mod touch_union;

/// The 7–15 Gauss–Kronrod panel the volume oracles integrate with.
pub mod quadrature;

/// What a rod or a second donut in general pose adds to a donut, read
/// line by line: a truth that reads no kernel code.
pub mod donut_lines;
/// The volume of a boolean of the donut and a straight rod, sliced along
/// the donut's axis: a truth that reads no kernel code.
pub mod donut_slices;

/// The volume of a boolean of two crossed finite cylinders, sliced
/// parallel to both axes: a truth that reads no kernel code.
pub mod crossed_cylinders;

/// Whether a loft at `Interval` encloses one member of its family: a
/// check of a body, so beside [`orient`].
pub mod enclosure;

/// A station cut back into a rim by hand, and the reader that finds a
/// body's stations, curved carriers included. Body authoring plus the
/// one reader the run-wall and blend rows check with, so it routes
/// here.
pub mod stations;

/// The oblique clip: a body cut by a turned cube so its corners are
/// oblique trihedra. Body authoring, so it routes here.
pub mod oblique;

/// Which recorded predicates the Boolean's crossing pipeline decides:
/// what a "no intersection machinery" row checks of a bracket, so it
/// routes beside [`census`].
pub mod crossing;

/// Every op of an operand and a partner held to a typed refusal or a
/// measured body, and the ops that build to one `V(O ∩ B)`: a check of a
/// body, so beside [`solid_truth`].
pub mod op_census;

/// The refusals at ε 1e-12 the carrier frames cost (PR 7131), with
/// their two causes: what a re-pinned row checks of its refusal, so
/// beside [`op_census`].
pub mod frame_cost;

/// The gate's ask over a union's solids, refused at the departure arm
/// past the clearance walk's depth floor: what two pinned rows check of
/// their unions, so beside [`frame_cost`].
pub mod departure_floor;

/// A fitted band against the ball it stands for, and the rod cut off out
/// of square whose rim no closed form takes: a check of a body, so beside
/// [`orient`].
pub mod rolling;

use geom::NurbsCurve3;
use geom_core::{Affine3, Band, Mat3, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, SketchPlane, Start, start};
use profile::{RawLoop, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::{ProfileLoop, Section};
use topo::Body;

/// **A sketch plane from a placement a suite holds as twelve numbers**,
/// admitted at the suites' door (`geom_core::test_support::rigid`) at
/// the witness tolerance: a suite that writes its plane as a matrix
/// asks this before the plane exists. Panics, naming the refusal, when
/// the map is not rigid.
pub fn plane_of(map: &Affine3<f64>) -> SketchPlane<f64> {
    SketchPlane::from_frame(geom_core::test_support::rigid(map, Tol::witness()))
}

/// `stations` sections placed along a planar circular arc of UNIT
/// RADIUS turning through `curl` toward `+z`, each section's plane
/// normal the spine's own tangent there: lily's leaf-A spine with a
/// constant section (`demos/tour/src/lily.rs::lofted_blade`). Station
/// `i` sits at `θ = curl·i/(stations − 1)`, at `(sin θ, 0, 1 − cos θ)`
/// with tangent `(cos θ, 0, sin θ)`. A slab's displacement makes an
/// angle of half the slab's turn with its base tangent, so the slab
/// margin goes negative exactly when the SLAB turns past π; and the
/// spine closes on itself at `curl = 2π`, past which the body passes
/// through itself.
pub fn arc_spine_places(curl: f64, stations: usize) -> Vec<SketchPlane<f64>> {
    (0..stations)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let theta = curl * (i as f64) / ((stations - 1) as f64);
            let (s, c) = theta.sin_cos();
            let linear = Mat3::from_cols(
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(-s, 0.0, c),
                Vec3::new(c, 0.0, s),
            );
            plane_of(&Affine3::from_parts(linear, Vec3::new(s, 0.0, 1.0 - c)))
        })
        .collect()
}

/// **The frame normal to a path at `point`, along `tangent`**:
/// the world frame there turned onto the tangent by the least turn
/// (`RigidMotion::turned_onto`). Its local +Z is the tangent, so its
/// local XY plane is the plane the profile is drawn in, and its roll is
/// the world frame's, carried.
///
/// A fixture whose tangent has no direction, or is the world −z, is a
/// fixture bug, so this unwraps with the refusal in the message.
pub fn start_frame(point: Point3<f64>, tangent: Vec3<f64>) -> RigidMotion<f64> {
    let band = Band::linear(Tol::witness()).unwrap();
    let tangent = UnitVec3::new(tangent, geom_core::test_support::StandIn::Reading, band)
        .unwrap_or_else(|e| panic!("the start tangent must have a direction: {e:?}"));
    RigidMotion::axes_xy(point)
        .turned_onto(
            tangent,
            geom_core::Lever::session_box(),
            geom_core::test_support::StandIn::Reading,
            band,
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("the start tangent must be off the world -z: {e:?}"))
}

/// The placement normal to a path at its start: [`start_frame`] at its
/// start point and start tangent.
/// `sweep::sweep_places` carries this frame along the path by the
/// rotation-minimizing frame (`crates/sweep/README.md`
/// `[sweep.frame]`), so a section placed here stays normal to the path.
pub fn normal_start_place(path: &NurbsCurve3<f64>) -> SketchPlane<f64> {
    let (lo, _) = path.domain();
    SketchPlane::from_frame(start_frame(path.eval(lo), path.deriv(lo)))
}

/// The geometry of the loft of one `section` along `path`
/// (`sweep::test_support::loft_along`), at the loft's own parameters.
pub fn loft_along_geometry(
    section: &Section,
    start: SketchPlane<f64>,
    path: &NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
) -> Result<sweep::LoftGeometry, sweep::SkinError> {
    let tol = Tol::witness();
    let places = sweep::sweep_places(start, path, stations, tol)?;
    let sections = vec![section.clone(); stations];
    let matching = sweep::LoftMatch::InOrder;
    let params = sweep::loft_parameters(&sections, &places, &matching, v_degree, tol)?;
    sweep::loft_geometry(&sections, &places, &matching, v_degree, &params, tol)
}

/// A closed four-line quad section (one loop, four vertices) — the
/// plainest INTEGRAL profile: unit weights, no arc anywhere.
pub fn quad(pts: [(f64, f64); 4]) -> Section {
    vec![ProfileLoop::polygon(
        pts.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// The M5 PR 10 review section: a square-with-an-arc loop scaled by
/// `s` — three lines and one bulge-0.25 arc, so the skin exercises
/// the rational lane.
pub fn chain(s: f64) -> Section {
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x * s, y * s), bulge);
    vec![bulge_loop(vec![
        v(0.0, 0.0, 0.0),
        v(2.0, 0.0, 0.25),
        v(2.0, 1.0, 0.0),
        v(0.0, 1.0, 0.0),
    ])]
}

/// **The arc section**: a square of half-width `s` with a
/// quarter-circle bulge on the `+x` side — the arc-bearing profile
/// whose lofted wall is RATIONAL (weights `1, cos 45°, 1` over one 90°
/// sub-arc: its sweep `4·atan(tan(π/8))` rounds just past π/2, which
/// the sub-arc rule's η keeps at one; C6), and so the cheapest profile
/// in this corpus that puts a body's enclosure on the QUADRATURE lane
/// rather than a closed form.
///
/// One copy for the crate. It was four — `m8_3_rational_volume`,
/// `cert5_offgrid_knot_rational` and the certificate suite each held a
/// byte-identical spelling of it, and each restated the same weights
/// comment. `step-import`'s copies (`nurbs_import`, `rw2_probes`,
/// `review_probes_m7_3`, `recognize_pins`) are NOT folded in here:
/// cross-crate constant deduplication is LIB-U6's territory, which
/// this module's routing rule says is deliberately not built here.
pub fn arc_section(s: f64) -> Section {
    // tan(π/8): a quarter-circle bulge-out.
    bulged_section(s, 0.4142135623730951)
}

/// [`arc_section`] with its one arc of bulge `b`: lofted between two bulges
/// its wall's weights move along `v`, and its measure takes rounds.
pub fn bulged_section(s: f64, b: f64) -> Section {
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    vec![bulge_loop(vec![
        v(-s, -s, 0.0),
        v(s, -s, b),
        v(s, s, 0.0),
        v(-s, s, 0.0),
    ])]
}

/// **The three-arc circle**: radius `radius` about `centre`, as three
/// 120° arcs whose first joint sits at `first` degrees (any angle; the
/// suites use 0, 60, 90 and 120-degree steps of them). Each joint's
/// angle is reduced mod 360 before it is evaluated, so a start of 240
/// puts its joints at 240, 0 and 120 — never at 360, whose `sin` is
/// not zero in `f64`.
///
/// One loop for the crate's three-arc cylinders, collars and pegs: a
/// cylinder built from it is one curved surface cut by three seam
/// struts, which is the shape the MATE-2 rows and the conic corpus
/// both depend on.
pub fn three_arc(centre: Point2<f64>, radius: f64, first: f64) -> ProfileLoop<f64> {
    let b120 = (core::f64::consts::PI / 6.0).tan();
    let at = |deg: f64| {
        let th: f64 = (deg % 360.0).to_radians();
        Point2::new(centre.x + radius * th.cos(), centre.y + radius * th.sin())
    };
    bulge_loop(vec![
        (at(first), b120),
        (at(first + 120.0), b120),
        (at(first + 240.0), b120),
    ])
}

/// **The rounded rectangle**: `w × h` with its lower-left corner at the
/// sketch origin, each corner a tangent fillet of radius `r`. Its
/// straight walls end where the fillets start, which is the flush site
/// the join refuses when another solid's wall lies on that line.
pub fn rounded(w: f64, h: f64, r: f64) -> ProfileLoop<f64> {
    let t = Tol::witness();
    start(Point2::new(w / 2.0, 0.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(w, h / 2.0), t)
        .unwrap()
        .toward(0.0, 1.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(w / 2.0, h), t)
        .unwrap()
        .toward(-1.0, 0.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .at(Point2::new(0.0, h / 2.0), t)
        .unwrap()
        .toward(0.0, -1.0, t)
        .unwrap()
        .fillet(r, t)
        .unwrap()
        .to(Start, t)
        .unwrap()
        .into()
}

/// **The bulge of the minor arc from `a` to `b` about `c`**:
/// `tan(θ/4)`, `θ` the signed angle `a − c` turns through to `b − c`
/// (counter-clockwise positive, `|θ| ≤ π`). The profile vocabulary a
/// suite spells an off-axis meridian arc in — a torus wall's — when
/// what it knows is the arc's centre.
///
/// Not `profile::bulge_from_center`, which takes the winding as
/// an argument and reduces the angle by another chain: the fixtures
/// that spell their arcs this way are pinned at this computation's
/// bits, and a body built from the other would be a different body.
pub fn bulge(a: Point2<f64>, b: Point2<f64>, c: Point2<f64>) -> f64 {
    let (u, v) = (a - c, b - c);
    (u.perp_dot(v).atan2(u.dot(v)) / 4.0).tan()
}

/// **Runs `run` on a pool of exactly `threads` threads**, and answers
/// its value.
///
/// One home for the rule, which every caller would otherwise restate:
/// `RAYON_NUM_THREADS` configures the GLOBAL pool once per process, so
/// it cannot give one test binary a one-thread row and a four-thread
/// row. A `ThreadPool` can, and `ThreadPool::install` runs the closure
/// on that pool's worker — which is also the pool `topo::props`' face
/// map then uses, so everything a row measures sits inside the width it
/// names. (`benches/` is a separate cargo root and cannot reach this;
/// its copy carries a one-line pointer here.)
pub fn on_pool<R: Send>(threads: usize, run: impl Fn() -> R + Send + Sync) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("the pool builds")
        .install(run)
}

/// The quintic prism: six square sections of DIFFERING scale at
/// v-degree 5, which is outside the exact per-span rule window (> 4 per
/// direction), so its walls take the patch engine's COMPOSITE rounds
/// and the round they stop at is an ε question.
///
/// The scale is chosen so the committed rows DIFFER across the matrix:
/// the composite's starting width lands between the 1e-12 target and
/// the 1e-9 one, so this body refuses on budget at the tight ε and
/// certifies at the other two. The sections must differ, or the walls
/// are flat — a flat patch's second derivatives are zero, the
/// composite's remainder vanishes and round 0 certifies at
/// ring-rounding width whatever ε is.
pub fn quintic_prism() -> Body<f64> {
    let s = 0.1;
    let sq = |k: f64| {
        quad([
            (-k * s, -k * s),
            (k * s, -k * s),
            (k * s, k * s),
            (-k * s, k * s),
        ])
    };
    sweep::loft_body::<f64>(
        &[sq(1.0), sq(1.05), sq(1.15), sq(1.3), sq(1.5), sq(1.75)],
        &stacked(&[0.0, 0.4, 0.8, 1.2, 1.6, 2.0], s),
        &sweep::LoftMatch::InOrder,
        5,
        Tol::witness(),
    )
    .expect("the quintic prism lofts")
    .body
    .into_body()
}

/// **The square prism**: two identical unbulged unit squares two apart,
/// v-degree 1 — planar caps whose loops are four `Line` carriers, and
/// four degree-1 NURBS walls, which the patch engine answers on its
/// exact per-span arm.
///
/// The line-bounded control for any row about tier 3's check 6: it is
/// [`arc_prism`] with the bulge taken out, so a row that runs both
/// isolates the CARRIER and nothing else.
pub fn square_prism() -> Body<f64> {
    let sq = || quad([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]);
    sweep::loft_body::<f64>(
        &[sq(), sq()],
        &stacked(&[0.0, 2.0], 1.0),
        &sweep::LoftMatch::InOrder,
        1,
        Tol::witness(),
    )
    .expect("the square prism lofts")
    .body
    .into_body()
}

/// **The arc prism**: three identical [`arc_section`]s stacked one
/// apart at v-degree 2, so every wall is a RATIONAL patch and the
/// quotient composite answers. Each planar cap's loop carries three
/// `Line`s and one `Circle`.
///
/// One copy for the crate, for [`arc_section`]'s reason: the digest
/// suite, the S10 sense suite and `m8_3_rational_volume` each held a
/// byte-identical spelling. The scaled and two-station variants
/// elsewhere in this corpus are NOT folded in — each states at its own
/// site why its shape differs.
pub fn arc_prism() -> Body<f64> {
    sweep::loft_body::<f64>(
        &[arc_section(1.0), arc_section(1.0), arc_section(1.0)],
        &stacked(&[0.0, 1.0, 2.0], 1.0),
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the arc prism lofts")
    .body
    .into_body()
}

/// The tilted cylinder cut, upper part: a cylinder split by a plane at
/// `φ = 0.3`, whose wall pieces are bounded by exact `Ellipse`
/// carriers — the CYLINDER chart's Green form, which no loft
/// can produce (its walls carry iso boundaries and take the closed
/// forms).
pub fn tilted_cut_upper() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(-0.5, 0.0), 1.0),
        (Point2::new(0.5, 0.0), 1.0),
    ]);
    let disc = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the disc profile validates");
    let cylinder = sweep::extrude::<f64>(
        &disc,
        sweep::Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("the cylinder extrudes")
    .body;
    let cylinder = sweep::test_support::finished("the cylinder", cylinder, Tol::witness());
    let phi = 0.3f64;
    let result = topo::splitting::split(
        &cylinder,
        &topo::test_support::split_plane(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            geom_core::Tol::witness(),
        ),
        Tol::witness(),
    )
    .expect("the tilted cut splits");
    let topo::splitting::SplitPart::Body(above) = result.above else {
        panic!("both sides of the tilted cut carry material");
    };
    above.into_body()
}

/// The tilted cut's plane normal: `0.3` rad about `y` from `+z`. The
/// plane passes through the axis point `(0, 0, 1.25)`.
pub fn tilted_cut_normal() -> Vec3<f64> {
    Vec3::new(0.3f64.sin(), 0.0, 0.3f64.cos())
}

/// How far a [`tilted_cut_cylinder`] half's volume may sit from its
/// closed form `π · 1.25`: the tilted section's wall flux is a
/// QUADRATURE converged to the run's ε, measured `2.2e-6` m³ off at
/// ε = 1e-6. The bound only confirms a body is the half its truth
/// describes, so it sits well above that and far below the `0.064` m³
/// a missed `0.4` box would move.
pub const TILTED_CUT_WALL_VOLUME: f64 = 1e-4;

/// **The tilted-cut unit cylinder**: a unit disc prism of height `2.5`
/// split by the plane through `(0, 0, 1.25)` with normal
/// [`tilted_cut_normal`]; `above` picks the half. The cut face's rim is
/// two exact `Ellipse` arcs (semi-axes `1/cos 0.3` and `1`) over two
/// vertices. Asserts it is that half: the volume within
/// [`TILTED_CUT_WALL_VOLUME`] of `π · 1.25`, and ellipse carriers on
/// the rim.
///
/// Not [`tilted_cut_upper`], a half-unit cylinder of height 1 cut at
/// mid-height — a different body read by other rows.
pub fn tilted_cut_cylinder(above: bool) -> Body<f64> {
    let tol = Tol::witness();
    let tall = sweep::test_support::prism(
        vec![(Point2::new(-1.0, 0.0), 1.0), (Point2::new(1.0, 0.0), 1.0)],
        2.5,
        tol,
    );
    let tall = sweep::test_support::finished("the tall", tall, tol);
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, 1.25),
        tilted_cut_normal(),
        geom_core::Tol::witness(),
    );
    let result = topo::splitting::split(&tall, &plane, tol).expect("the plane cuts the prism");
    let part = if above { result.above } else { result.below };
    let topo::splitting::SplitPart::Body(half) = part else {
        panic!("each half carries material");
    };
    let v = topo::test_support::pinned_volume("props", &half, tol).volume;
    assert!(
        (v - core::f64::consts::PI * 1.25).abs() < TILTED_CUT_WALL_VOLUME,
        "the plane halves the cylinder: {v}"
    );
    assert!(
        half.edges().any(|(_, e)| half
            .get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Ellipse(..)))),
        "the cut face is bounded by ellipse arcs"
    );
    half.into_body()
}

/// **A bore tilted 0.4 rad about `x`**: a radius-0.1 disc prism of
/// height 0.8 turned about the `x` axis and centred at `(0.5, 0.5,
/// 0.5)`, so cut from a unit cube it pierces the top face (and the
/// bottom) in ELLIPSES — a ring no clearance meter of the blend reads.
pub fn tilted_bore() -> Body<f64> {
    let tol = Tol::witness();
    let bore = sweep::test_support::prism(
        vec![(Point2::new(-0.1, 0.0), 1.0), (Point2::new(0.1, 0.0), 1.0)],
        0.8,
        tol,
    );
    let tilt = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        0.4,
    );
    let bore = topo::transform_rigid(&bore, &geom_core::test_support::rigid(&tilt, tol))
        .expect("the bore turns");
    topo::transform_rigid(
        &bore,
        &geom_core::RigidMotion::translation(Vec3::new(0.5, 0.5, 0.5)).unwrap(),
    )
    .expect("the bore moves")
}

/// The bulged extrusion: an analytic cylinder wall with a CURVED trim
/// loop — the cylinder chart's Green form.
pub fn bulged_extrusion() -> Body<f64> {
    let prof = Profile::new(SketchPlane::xy(), arc_section(1.0))
        .validate(Tol::witness())
        .expect("the profile validates");
    sweep::extrude::<f64>(
        &prof,
        sweep::Extrusion::straight(2.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("extrude")
    .body
    .into_body()
}

/// The **sup-norm distance** between two points — the largest
/// coordinate disagreement, which is the honest meter for "these two
/// constructions produced the same point": it bounds every coordinate
/// at once and never averages a bad axis away, as a Euclidean norm
/// would. Lives here because a per-coordinate comparison is what any
/// exactness row in this tree wants, and a fourth hand-rolled copy is
/// how a suite ends up with a subtly different one.
pub fn sup_dist(a: Point3<f64>, b: Point3<f64>) -> f64 {
    (a - b).norm_inf()
}

/// **A margin strictly inside the run's ambiguity band** — the
/// midpoint of `(ε, K·ε)`, which is the number a row reaches for when
/// it wants a classification that can neither be accepted nor refused.
///
/// One spelling. `0.5·(1 + K)·ε` was hand-written at each site that
/// wanted it, and a band whose edges are read off the run's tolerance
/// deserves better than a formula re-derived per suite: a row that
/// wrote `0.5·K·ε` by slip would sit inside the band for `K = 10` and
/// outside it for `K = 2`, and nothing would say so.
pub fn band_midpoint(tol: Tol) -> f64 {
    0.5 * (1.0 + tol.k()) * tol.eps()
}

/// **The certified quadrature's rounds, counted rather than timed** —
/// the face-lane rounds the kernel ran while `run` executed
/// (`geom_brep::props::quad::rounds_run_by`). One certificate over one
/// body at one band runs a fixed number of them; two run twice that,
/// and a caller that stopped early runs fewer.
///
/// Here rather than in a suite because three suites count the same
/// thing (`tcost_k3_certificate`, `sign_walk_plus_v`, and
/// `step-import`'s import-path row across the crate boundary), and a
/// counter that drifts between them is two different instruments
/// reporting one number. The routing rule above does not have a slot
/// for an instrument; this is the slot.
pub fn quad_rounds(run: impl FnOnce()) -> usize {
    geom_brep::props::quad::rounds_run_by(run).1
}

/// **FNV-1a over a byte stream** — an order- and element-sensitive
/// fold of a recorded channel into one hex word, so a golden line
/// stays a line. Not a cryptographic claim: what it has to do is
/// change when any element, sign or position changes, which is what a
/// golden compares.
///
/// Beside [`quad_rounds`] for its reason: the thread-count goldens
/// of two walks read the same channels through the same fold, and a
/// digest that drifts between them is two instruments reporting one
/// number.
///
/// **This is the home for THAT fold, not for the basis**, and the
/// distinction is what `work/perf/fnv-digest-and-memo-machinery-copies.md`
/// tracks. Two spellings in this crate stay where they are because
/// neither is this function: `blend4_r1_probes`' is the same byte-wise
/// fold accumulated IN PLACE over a coordinate stream it never
/// materialises, and `verbs_tubewall_r1_fingerprint`'s is WORD-wise
/// (one `u64` per step, not one byte), which is a different digest of
/// the same name. Each says so at its own site.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x1000_0000_01b3);
    }
    h
}

/// **The recorded channels of one walk, folded**: the counts
/// (readable) and the order-sensitive hash (complete). What a
/// thread-count golden compares, for any walk that composes a
/// worker's K-funnel recording back into the caller's frame.
pub fn channels(r: &geom_core::k_stats::Recorded) -> String {
    let mut v = Vec::new();
    for verdict in &r.verdicts {
        v.extend_from_slice(verdict.predicate.name().as_bytes());
        v.push(1);
        v.extend_from_slice(format!("{:?}", verdict.sign).as_bytes());
        v.push(0);
    }
    let mut e = Vec::new();
    for esc in &r.escalations {
        e.extend_from_slice(esc.predicate().name().as_bytes());
        e.push(0);
    }
    format!(
        "verdicts n={} h={:016x} esc n={} h={:016x}",
        r.verdicts.len(),
        fnv1a(&v),
        r.escalations.len(),
        fnv1a(&e),
    )
}

/// A thin curved STRIP section: a rectangle `[-s, s] × [0, delta]`
/// whose two long sides are quarter-circle bulges in OPPOSITE
/// directions, so the loft's two big rational walls contribute fluxes
/// that nearly cancel and the body's volume is `≈ 2·s·delta` per unit
/// height — arbitrarily small against the enclosure width the walls
/// themselves carry.
///
/// That is what makes it the fixture for an UNDECIDED sign: at a small
/// enough `delta/s` the round-0 enclosure straddles zero, and at a
/// large enough `s` the schedule has already run out. `reversed`
/// builds the same strip traversed the other way, which is the
/// inside-out twin — the body an orientation check exists to catch.
pub fn strip_section(s: f64, delta: f64, reversed: bool) -> Section {
    // tan(π/8): a quarter-circle bulge-out, as `arc_section` uses.
    bowed_strip_section(s, delta, reversed, 0.414_213_562_373_095_1)
}

/// [`strip_section`] with its long sides of bulge `b`. One long side is the
/// other moved by `delta` at any bulge, so the section's area is
/// `2·s·delta` whatever `b` is. A loft between two of them keeps that at every
/// height, since the two long walls have the same weights and their points
/// stay that move apart: its volume is `2·s·delta` by its height. Between two
/// bulges a wall's weights move along `v`, so its measure takes rounds, where
/// a wall of one bulge is read once.
pub fn bowed_strip_section(s: f64, delta: f64, reversed: bool, b: f64) -> Section {
    let v = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
    if reversed {
        return vec![bulge_loop(vec![
            v(-s, 0.0, 0.0),
            v(-s, delta, b),
            v(s, delta, 0.0),
            v(s, 0.0, -b),
        ])];
    }
    vec![bulge_loop(vec![
        v(-s, 0.0, b),
        v(s, 0.0, 0.0),
        v(s, delta, -b),
        v(-s, delta, 0.0),
    ])]
}

/// The bulge that [`moving_arc_sections`] and [`moving_strip_sections`]
/// change to: other than the quarter circle's beside it.
const OTHER_BULGE: f64 = 0.3;

/// Three [`arc_section`]s to loft, the middle one's arc flatter, so that its
/// wall's weights move along `v` and its measure takes rounds. A wall of
/// weights along `u` alone is read once, to its rounding, and shows nothing of
/// a walk.
pub fn moving_arc_sections(s: f64) -> [Section; 3] {
    [
        arc_section(s),
        bulged_section(s, OTHER_BULGE),
        arc_section(s),
    ]
}

/// **Six stations over a unit height, for a loft of degree 5** along its
/// path. A wall whose weights move both ways is read by the high-order
/// quadrature rule up to degree 4, and its first reading settles most
/// questions. One of degree 5 is read on the grid, whose rounds a walk's rows
/// are about.
pub const PATH: [f64; 6] = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];

/// The degree of a loft over [`PATH`].
pub const PATH_DEGREE: usize = 5;

/// The sections over [`PATH`] of a [`strip_section`]'s loft whose walls the
/// grid reads, its bows flatter with the height: its volume is `2·s·delta` by
/// its height ([`bowed_strip_section`]).
pub fn grid_strip_sections(s: f64, delta: f64, reversed: bool) -> [Section; 6] {
    let quarter = 0.414_213_562_373_095_1;
    PATH.map(|h| {
        let bulge = quarter + h * (OTHER_BULGE - quarter);
        bowed_strip_section(s, delta, reversed, bulge)
    })
}

/// The two ends of a [`strip_section`]'s loft whose walls' weights move both
/// ways, the far end's bows flatter: its volume is `2·s·delta` by its height
/// ([`bowed_strip_section`]). Its walls are read by the high-order rule, to
/// about a millionth of their flux at round 0 and by later rounds past that.
pub fn moving_strip_sections(s: f64, delta: f64, reversed: bool) -> [Section; 2] {
    [
        strip_section(s, delta, reversed),
        bowed_strip_section(s, delta, reversed, OTHER_BULGE),
    ]
}

/// Loft placements: the given heights, each scaled by `s`, as pure
/// `+z` translations — the stacking that makes a loft of identical
/// sections reproduce the EXTRUSION of that section exactly.
pub fn stacked(z: &[f64], s: f64) -> Vec<SketchPlane<f64>> {
    sweep::test_support::stacked_at(&z.iter().map(|h| h * s).collect::<Vec<_>>())
}

/// The extrusion whose far cap sits at signed offset `d` along the
/// sketch normal: depth `|d|`, toward the side `d`'s sign names — how
/// a row that runs "both directions" over one signed offset spells it
/// at the door, which takes the pair. What a suite drives a door WITH,
/// so it routes here.
pub fn to_offset(d: f64) -> sweep::Extrusion<f64> {
    sweep::Extrusion::straight(
        d.abs(),
        if d < 0.0 {
            sweep::ExtrudeSide::Against
        } else {
            sweep::ExtrudeSide::Along
        },
    )
}

/// **The session box's recourse** where the body or its cover reaches
/// past the box: the geometry moves.
pub const SESSION_BOX_RECOURSE: &str =
    "Recourse: place the geometry nearer the origin, or model it at a smaller size";

/// **The margin of the farthest face a box refusal `finding` reaches
/// past**, read off a refusal's `Debug`: the least of its faces' point
/// margins (each the box's extent less the reach toward that face).
/// `None` where `debug` holds no such finding, or a face's margin is no
/// point value.
fn farthest_margin(debug: &str, finding: &str) -> Option<f64> {
    let (_, rest) = debug.split_once(&format!("{finding} {{ walls: PastWalls(["))?;
    let (walls, _) = rest.split_once("]) }")?;
    walls
        .split("margin: MarginDiag(")
        .skip(1)
        .map(|m| {
            m.strip_prefix("Value(")?
                .split_once(',')?
                .0
                .parse::<f64>()
                .ok()
        })
        .try_fold(f64::INFINITY, |least, m| Some(least.min(m?)))
        .filter(|least| least.is_finite())
}

/// **The session box's refusal** (`[tolerance.units]`): `got`, a door's
/// answer on a body whose largest `|coordinate|` is `reach`, past the
/// 1 km box, is its refusal by the box: `OutsideSessionBox`, and its
/// sentence, read at the build door, the box's one recourse
/// (`topo::FindingFamily::SessionBox`). The finished body's finding has
/// its margin the box's extent less `reach` (to a part in 1e9 of
/// `reach`); an edge's certification refuses at the first edge past the
/// box, a point of the body, so its margin lies between that and zero.
/// Its sentence is the box's recourse ([`SESSION_BOX_RECOURSE`]). `what`
/// names the body.
///
/// # Panics
///
/// Where the door builds, or refuses otherwise.
pub fn refused_by_the_session_box<T, E: geom_brep::recourse::Ended + core::fmt::Debug>(
    what: &str,
    reach: f64,
    got: Result<T, E>,
) {
    let Err(e) = got else {
        panic!("{what}: past the session box, yet the door builds it");
    };
    let recourse = SESSION_BOX_RECOURSE;
    let (said, debug) = (
        e.ended(geom_brep::recourse::Reading::Build.into()),
        format!("{e:?}"),
    );
    // A body past the session box whose carrier's stored extent also
    // passes the box the door asks it against (at the least ε, the session
    // box itself) may be refused by that ask first, at an edge the box
    // holds: the same door's other refusal, a limit of the kernel.
    let tol = geom_core::Tol::witness();
    if debug.contains("PastRoundingReach")
        && reach > geom_core::tolerance::stored_extent_bound(tol.eps(), tol.k())
    {
        assert!(
            said.contains(geom_brep::session_box::STORED_REACH_RECOURSE)
                || said.contains(geom_brep::session_box::STORED_POINT_RECOURSE),
            "{what}: refused by its carrier's stored extent, the recourse names it: {said}"
        );
        return;
    }
    // The finished body's finding names the faces of the box it reaches
    // past; an edge's certification, one margin.
    let margin = farthest_margin(&debug, "OutsideSessionBox")
        .or_else(|| {
            debug
                .split_once("OutsideSessionBox { margin: MarginDiag(Value(")
                .and_then(|(_, rest)| rest.split_once(',')?.0.parse::<f64>().ok())
        })
        .unwrap_or_else(|| panic!("{what}: the door refuses by the session box: {debug}"));
    let want = geom_core::tolerance::SESSION_BOX_EXTENT - reach;
    let at_an_edge =
        debug.contains("DescriptionUncertified {") && debug.contains("error: OutsideSessionBox");
    assert!(
        if at_an_edge {
            margin >= want - 1e-9 * reach && margin < 0.0
        } else {
            (margin - want).abs() <= 1e-9 * reach
        },
        "{what}: the box's margin is its extent less the body's reach {reach}, {want}, got \
         {margin}"
    );
    assert!(
        said.contains(recourse),
        "{what}: the box's refusal says its recourse: {said}"
    );
}

/// **A fixture inside the session box whose cover alone reaches past it,
/// refused as a limit** (`ValidationError::SessionBoxUnshown`): the
/// margin is the box's extent less `cover_reach`, the reach of the cover
/// that bounds it, and the refusal says the box's recourse.
pub fn refused_as_a_session_box_limit<T, E: core::fmt::Display + core::fmt::Debug>(
    what: &str,
    cover_reach: f64,
    got: Result<T, E>,
) {
    let Err(e) = got else {
        panic!("{what}: its cover reaches past the session box, yet the door builds it");
    };
    let (said, debug) = (e.to_string(), format!("{e:?}"));
    let margin = farthest_margin(&debug, "SessionBoxUnshown")
        .unwrap_or_else(|| panic!("{what}: the door refuses as the box's limit: {debug}"));
    let want = geom_core::tolerance::SESSION_BOX_EXTENT - cover_reach;
    assert!(
        (margin - want).abs() <= 1e-9 * cover_reach,
        "{what}: the limit's margin is the box's extent less the cover's reach {cover_reach}, \
         {want}, got {margin}"
    );
    let recourse = SESSION_BOX_RECOURSE;
    assert!(
        said.contains(recourse) && said.contains("not built yet"),
        "{what}: the limit says it and the box's recourse: {said}"
    );
}

/// **The far end a row places its farthest fixture at**: nine tenths
/// of the session box's extent (`[tolerance.units]`), 900 m, clear of
/// the box's band.
pub const FAR_END: f64 = 0.9 * geom_core::tolerance::SESSION_BOX_EXTENT;

/// **The length a fixture scaled with ε is built in**: ε, or less where
/// a fixture reaching `reach` of them would pass `far`, but never under
/// `floor`. A row measures such a fixture at [`unit_resolution`], so its
/// size against its resolution is the same at every ε row; a `floor`
/// of `ε/1024` keeps that resolution no finer than ε
/// (`Settle::Resolution`). Where the floor holds the unit up, the
/// fixture may pass the box: [`in_the_box`] says.
pub fn box_unit(reach: f64, far: f64, floor: f64) -> f64 {
    (far / reach).clamp(floor, Tol::witness().get().eps)
}

/// Whether a fixture reaching `reach` [`box_unit`]s of `unit` lies in
/// the session box.
pub fn in_the_box(reach: f64, unit: f64) -> bool {
    reach * unit <= geom_core::tolerance::SESSION_BOX_EXTENT
}

/// The pinned `1024·ε`, in [`box_unit`]s.
pub fn unit_resolution<T: geom_core::Real>(unit: f64) -> topo::Question<T> {
    topo::test_support::resolution(1024.0 * unit)
}

/// `body` hollowed to a wall of `t` with `open` opened flat, or closed
/// where `open` is empty.
pub fn shell_flat<F: topo::FinishedBody>(
    body: &F,
    t: F::Scalar,
    open: &[topo::FaceKey],
    tol: Tol,
    allowance: geom_core::WorkAllowance,
) -> Result<topo::Shelled<F::Scalar>, topo::ShellError<F::Scalar>>
where
    F::Scalar: topo::CertifiedPolicy + geom_core::CertifiedBounds,
{
    match topo::test_support::flat(open.to_vec()) {
        None => topo::shell(body, t, tol, allowance),
        Some(opening) => topo::shell_open(body, t, &opening, tol, allowance),
    }
}
