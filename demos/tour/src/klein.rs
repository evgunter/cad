//! **The Klein bottle** — the tour's non-orientable stop, and the
//! kernel's densest wall list so far.
//!
//! # What is actually built
//!
//! A Klein bottle is a 2-manifold, and this kernel is manifold-first
//! and SOLID-first (D1): a zero-thickness sheet is not a body it can
//! hold. So the model is the honest 3-D stand-in Ev asked for — a
//! THIN 3-manifold with boundary whose midsurface is the classic
//! immersed Klein bottle. Every piece is a wall of thickness
//! [`WALL`] wrapped around a spine, and the spine is the bottle's own
//! tube:
//!
//! - the **bulb** — the neck, the flaring body wall, the wide bottom
//!   rim it turns back on, and the straight tube that comes back UP
//!   through that rim's hole — is ONE full `revolve` of ONE meridian
//!   band about the z-axis. Cylinder, torus, cone, torus, cylinder,
//!   two annular caps: seven surface runs, each appearing twice (once
//!   per wall face), all exact analytic surfaces.
//! - the **top loop** — the handle that carries the neck over the top
//!   and back down INTO the bulb — is ONE `path_sweep` of the annular
//!   cross-section along the loop's whole spine: a 270° turn over the
//!   top, then a 90° turn back onto the bottle's axis, tangent where
//!   they meet. Two planar caps and eight torus walls, all exact
//!   (finding 5).
//!
//! The two bodies MEET on two annular faces, each of the loop's caps
//! flat on the bulb's rim it meets (finding 11).
//! They are not joined, because the kernel does not yet finish the join
//! (wall 3). The loop's descent passes THROUGH the bulb's cone wall
//! with no hole cut in it, because the kernel does not yet finish the
//! cut (wall 4) — which is, by luck, exactly how the classic picture is
//! drawn, but it is a refusal and not a choice.
//!
//! # Why the construction has this shape
//!
//! Ev's sketch was: torus loop → fillet → cone → tangent → wide
//! torus → fillet → straight tube → back to the loop. Two of those
//! steps do not survive contact with the geometry, and both
//! substitutions are recorded here rather than hidden:
//!
//! **(a) "the top loop is just a torus" cannot close.** The loop must
//! leave the neck along the bottle's axis and arrive at the inner
//! tube along that same axis. A circle meets a line in at most two
//! points and is TANGENT to it at only one, so one circular arc
//! cannot be tangent to the axis at two different heights: no single
//! torus has both of the loop's ends. Two tangent arcs can, and that
//! is what the loop is. (This is geometry, not a kernel limit, and
//! it does not make the loop two bodies: one sweep carries the
//! annulus along both arcs.)
//!
//! **(b) "fillet that torus–cone junction".** Taken literally — blend
//! the loop's torus against the bulb's cone — the two supports share
//! no axis, so the rolling ball's spine is neither a line nor a
//! circle and the blend is a general canal surface: DESIGN frontier
//! (f), the hardest thing in the register, not a missing table row.
//! Taken as a modeller means it, the junction wants a tangent NECK
//! between the loop and the flare, and then the blend is a surface of
//! revolution about the bottle's own axis — a torus. That torus is in
//! the meridian band as an ARC, authored by `.fillet(r)` on the
//! profile, so the bulb's every blend is exact and free. The same
//! trick is what makes the wide rim and its two tangencies exact, and
//! it generalizes: **any** blend between two COAXIAL surfaces of
//! revolution is itself one, so it belongs in the meridian rather
//! than in a rolling ball afterwards (Ev, 2026-08-16 — the
//! substitution is an improvement on the sketch, not a workaround for
//! it). Asking `fillet_edges` for that same torus on the sharp band's
//! full revolve rolls it, and the rolled bulb has the authored one's
//! volume; so does a partial revolve's, by its share of the turn
//! (findings entry 3).
//!
//! # The findings (each one a wall probe below, except where noted)
//!
//! 1. **There is no `shell`, and this model is nothing but shell.**
//!    Every wall here is authored as its own two offsets: the
//!    meridian band spells the tube radius twice (`R ± WALL/2`) and
//!    every blend radius twice (`R_f ∓ WALL/2`, and the sign depends
//!    on which side of the spine the centre of curvature is on), and
//!    [`meridian`] computes the offset tangent points the author
//!    would otherwise have to transcribe. Nothing about that is
//!    wrong; it is just the whole `shell / offset` row of
//!    `docs/KERNEL-VERBS.md` being paid for by hand, once per wall.
//!    NOT a probe: there is no verb to call, so there is no refusal
//!    to pin.
//! 2. **A closed rim now meters an honest lever arm** (the two
//!    revolves' rolls — the pair is the evidence). A full revolve's latitude
//!    rims are CLOSED circles: start vertex == end vertex, so an
//!    endpoint chord collapses to ~0 there. The battery's lever arm
//!    is the maximum pairwise chord over the samples
//!    `{t0, mid, t1}`, which meters a full circular rim at ~its
//!    diameter — so the neck→flare corner on the FULL revolve DECIDES
//!    its 30° dihedral, as the SAME profile revolved PARTIALLY does.
//!    (This pair once split: the
//!    endpoint-chord lever read ~0 on the closed rim and the
//!    dihedral classifier decided Zero — a false zero wedge on
//!    a 30° corner, #554. Both forms are still probed back to back
//!    because agreement between them is exactly what #554 restored.)
//! 3. **`fillet_edges` rolls the blend the meridian draws** (not a
//!    wall; its open-rim twin was wall 2, retired). The cone×cylinder arm is
//!    coaxial, and the ball rolls outside both neck walls' cylinders
//!    and outside the flare's cone — the turn's centre lies away from
//!    the axis — so no support bends toward it and the curvature
//!    headroom sets no limit at `RF ± WALL/2`. The rolled full revolve
//!    is tier-3 valid with the authored bulb's volume. What bounds the
//!    inner corner's radius is the wall it stands in: past r ≈ 1.47 the
//!    band crosses the outer wall and the reach meter refuses it
//!    (`FaceClearance`). The meridian arc stays the authoring: it is
//!    exact and free, and the roll is the check that the two agree. On
//!    the partial revolve the open rim's bands are cut off in the cut
//!    faces, which hold the rim's axis, and the rolled body has the
//!    authored bulb's volume by its share of the turn.
//! 4. **Neither join can finish** (walls 3, 4). Both are joined,
//!    described and pass the result gate, and both stop at the
//!    interior-loop guard, on one pair: the inner wall's neck→flare
//!    blend against the loop's outer wall over the top, a torus each
//!    ([`join_pinned`]). The two FACES are nowhere near each other, the
//!    blend ending below the neck and the loop's wall starting on the
//!    neck's rim. The guard reads the two whole tori, which cross
//!    beside the neck, past both faces. Their section comes within
//!    0.40 mm of touching itself there, at a saddle, and its march runs
//!    out of its cell budget. So the bottle
//!    cannot be one body, and the self-intersection — the neck piercing
//!    the bulb, the one place a Klein bottle MUST cross itself in
//!    3-space — cannot be trimmed.
//! 5. **The loop is ONE exact body** (walls 5, 8 and 9, all retired). Its
//!    spine is two arcs in one plane, and `path_sweep` turns the annulus
//!    along them, so every wall is a torus of the authored radii and its
//!    volume is Pappus's A·L to rounding. No station count, degree or
//!    fit enters it. The one-call hollow ring (finding 7) is the same
//!    annulus turned all the way round.
//! 6. **`tube_along_arc` WAS solid-only — RETIRED by VERBS-TUBEWALL.**
//!    The torus door took a `minor_radius` and no wall, so a hollow
//!    tube had to be re-said as a revolve of an annulus and gave up
//!    the door's whole point: the caller's intent parameters stored
//!    bit-exactly. The door now has a hollow sibling,
//!    `tube_along_arc_hollow`, taking the outer minor radius plus a
//!    `wall` — the outer wall's radii and frame are still the caller's
//!    numbers bit for bit, and the inner wall's radius is
//!    `minor_radius - wall`, one IEEE subtraction the caller can
//!    repeat. Both window policies are on the tour:
//!    `tubewall::hollowelbow` (an open elbow of annular section, which
//!    asserts the storage contract on the scene body itself) and
//!    `tubewall::hollowtorus` (the full period, whose bore is a
//!    cavity). Never a probe here and none is owed: the gap was a
//!    MISSING PARAMETER, so there was nothing to refuse.
//! 7. **The one-call hollow ring BUILDS and round-trips through STEP**
//!    (wall 6, retired). A full revolve of a holed profile revolves
//!    into a two-shell solid (torus + toroidal cavity) through the
//!    shared void-insertion door, tier-valid, and the writer writes it
//!    as one `BREP_WITH_VOIDS`, the cavity its void, which imports back
//!    as one solid with its one cavity ([`crate::step_round_trip`]).
//!    Both are asserted every run.
//! 8. **Edge selection by adjacent surface kinds works at BOTH
//!    seats.** `select_where` + `GeomPred::AdjacentKinds` says "the
//!    cone×cylinder corners" over an `Evaluation` (the die scene says
//!    exactly that); a body built by calling `revolve` directly says
//!    the same thing through the kernel query seat —
//!    [`corner_edges`] below is `query::all_edges` filtered by
//!    `query::edge_adjacent_matches`, the one implementation the
//!    document door delegates to.
//! 9. **A valid body the tessellator refused, at ordinary
//!    proportions — CLOSED, and wall 7 retired with it.**
//!    `mesh::planar`'s module docs used to bank exactly one uncovered
//!    case: when a planar face's boundary points carry off-plane
//!    noise, the chart frame's FAR point has an *engineered*
//!    exact-zero v-coordinate whose float residue is ~ν², which for
//!    small ν is nonzero but below spade's coordinate floor
//!    (`MIN_ALLOWED_VALUE` = 2⁻¹⁴²), and the face refused
//!    `Triangulation`. That paragraph called the case "synthetic
//!    today (no corpus body hits it)"; **this bottle hit it**, which
//!    is what took the case off the bank. The bulb's annular top rim
//!    — a slit annulus, 0.05 m wide, at plain coordinates — refused
//!    at EVERY δ, its far point projecting to
//!    (0.4978884624952486, -2.19e-48), so no δ the caller could pick
//!    was an escape. Whether it refused was a roundoff lottery over
//!    parameters with nothing to do with the cap: sweeping the flare
//!    angle against the rim radius, the refusal appeared at
//!    (30°, 0.85 m) and (34°, 1.00 m) — and, re-swept on the tree that
//!    fixed it, at (24°, 0.85 m) and (26°, 0.75 m) as well, so the
//!    lottery was denser than the first sweep recorded. `mesh::planar`
//!    now WRITES that coordinate as the zero its own construction
//!    produced rather than reading the residue back off the dot
//!    product — not value snapping but its opposite, a refusal to
//!    invent a nonzero the frame never had; the module's prose carries
//!    that argument against its own no-snapping doctrine. Wall 7 no
//!    longer pins a refusal: it re-runs all four of those lattice
//!    points and requires them to mesh.
//! 10. **What went RIGHT, and is worth stating.** The bottle's hole
//!     is the tube's diameter — Ev's own constraint — so the neck
//!     wall and the inner tube wall are literally the same cylinder
//!     about the same axis, twice, in one profile loop. Everything
//!     downstream copes: the band validates, the full revolve builds,
//!     the body is tier-3 green and exports STEP. What it does NOT do
//!     is notice: the revolve's cosurface merge is a run-ADJACENCY
//!     decision, and these two runs are not adjacent, so the bulb
//!     carries 12 faces on 12 surface keys — four cylinder faces that
//!     are geometrically two cylinders, described four ways (four
//!     different chart origins; the two outer walls do carry the one
//!     authored radius, since the lattice stores the carriers it builds).
//!     Any predicate whose certified lane is "same `SurfaceKey`" —
//!     M9-2's chart-region rule is the live example — sees two charts
//!     where the model has one. [`stops`] pins the whole picture.
//! 11. **The loop leaves the neck exactly along it.** A turn starts the
//!     section moving along its own normal, so each wall of the loop is a
//!     torus whose centre lies in the rim's plane and whose tube has the
//!     neck wall's radius, bit for bit: the two walls are tangent all the
//!     way round the rim. Where the loop lands on the inner tube, at
//!     z = 0.6, the radii are again the same to the bit, but the turns
//!     place the centres, so the walls are tangent there to rounding and
//!     not to the bit. [`stops`] asserts both.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use pncad::topo::LeafBody as _;

use pncad::authoring::{p2, v2, validated};
use pncad::geom_core::{Point3, RigidMotion, Tol, Turns, UnitVec3, Vec3};
use pncad::prelude::{ConstructedLoop, Open, Start, SurfaceKindSet, circle, query};
use pncad::prelude::{Convexity, SurfaceKind};
use pncad::profile::SketchPlane;
use pncad::sweep::blend::{BlendError, fillet_edges};
use pncad::sweep::{PathLeg, Revolution, RevolveAxis, path_sweep, revolve};
use pncad::topo::readback::euler_counts;
use pncad::topo::{
    AtRestBody, Body, BooleanError, BooleanOp, EdgeKey, Operand, PairRefusalSite, Surface,
};

use crate::booleans::finished;
use crate::scalar::Scalar;
use crate::{SceneBody, TourStop, View};

// ---------------------------------------------------------------
// The bottle's dimensions (metres). Chosen, not measured: a stylized
// bottle the kernel can state exactly beats a literal one it must
// approximate (the lily's rule).
// ---------------------------------------------------------------

/// Spine radius of the tube — half Ev's "tube diameter", the one
/// number the whole bottle is keyed to: the top loop's tube, the
/// neck, the straight inner tube and the wide rim's HOLE are all this
/// size.
const R: f64 = 0.25;
/// Wall thickness of the thin manifold. There is no `shell`, so this
/// is spelled into both offsets of every run by hand (finding 1).
const WALL: f64 = 0.05;
/// Half-angle of the body's flare, from the axis.
const ALPHA: f64 = 30.0 * PI / 180.0;
/// Height of the neck's top rim, where the loop attaches.
pub const ZTOP: f64 = 3.0;
/// Height of the spine corner where the neck turns into the flare.
const ZNECK: f64 = 2.5;
/// Spine radius of the neck→flare blend (authored in the meridian;
/// `fillet_edges` rolls the same blend — findings entry 3).
pub const RF: f64 = 0.30;
/// Spine radius of the wide bottom rim — the "wide torus" the surface
/// turns back on. Its hole comes out at exactly `R` by construction.
const RRIM: f64 = 0.80;
/// Spine radius of each of the top loop's two arcs.
pub const RLOOP: f64 = 1.20;

/// The 270° arc, over the top.
const SWEEP_OVER: f64 = 1.5 * PI;
/// The 90° arc, turning back onto the bottle's axis.
const SWEEP_IN: f64 = 0.5 * PI;
/// The stop's mesh tolerance.
const DELTA: f64 = 1e-2;
/// The loop's own, finer, so that it looks as smooth as it is: at the
/// scene's, the facets that start on the neck's rim visibly lean off the
/// neck, to which the wall is tangent.
const LOOP_DELTA: f64 = 6e-4;

/// The meridian's derived geometry, in sketch coordinates
/// `(radius, height)`. Structure selection is f64 (C6): these are the
/// tangent points and centres the band is authored from, chosen once
/// and embedded into whatever scalar the scene runs at.
pub struct Meridian {
    /// Spine radius of the neck→flare blend (a parameter, not a
    /// constant, because wall 7 builds bottles at other proportions).
    rf: f64,
    /// Outer and inner offsets of the tube radius.
    pub ro: f64,
    pub ri: f64,
    /// The flare's direction, `(sin α, −cos α)`.
    dir: (f64, f64),
    /// Where the rim arc leaves the flare, on the outer offset…
    g_out: (f64, f64),
    /// …and on the inner one.
    g_in: (f64, f64),
    /// Where the rim arc that continues the INNER flare offset lands
    /// on the inner tube — at radius `R + WALL/2`, the tube's OUTER
    /// wall. The offsets swap sides at the rim, because that is what
    /// "the surface turns back on itself" means; keeping the swap
    /// straight is the shell operation's bookkeeping, done by hand
    /// (finding 1).
    h_from_in: (f64, f64),
    /// …and where the OUTER flare offset's rim arc lands: radius
    /// `R − WALL/2`, the tube's inner wall.
    h_from_out: (f64, f64),
    /// Height of the rim arc's centre (its radius is `R + RRIM`).
    rim_z: f64,
    /// Height of the inner tube's top rim, where the loop re-enters.
    z_tube: f64,
}

/// The meridian's closed form.
///
/// The rim is the constraint that fixes everything else: it is
/// tangent to the flare and comes back up VERTICALLY at radius `R`,
/// which is what "the wide torus's inner diameter is the tube
/// diameter" means. A circle tangent to a vertical line at radius `R`
/// on its far side has centre radius `R + RRIM`; walking the flare
/// line out to the radius where its perpendicular hits that centre
/// gives the tangent point, and the centre's height follows.
pub fn meridian() -> Meridian {
    meridian_at(ALPHA, RF, RRIM, RLOOP)
}

/// The meridian at any proportions. Only wall 7 asks for proportions
/// other than the bottle's own: it re-runs the flare-angle × rim-radius
/// lattice points that used to decide whether the cap meshed.
pub fn meridian_at(alpha: f64, rf: f64, rrim: f64, rloop: f64) -> Meridian {
    let half = WALL / 2.0;
    let (sa, ca) = alpha.sin_cos();
    // The flare line runs from the spine corner (R, ZNECK) along dir.
    let gx = R + rrim * (1.0 + ca);
    let gz = ZNECK - rrim * (1.0 + ca) * ca / sa;
    let rim_z = gz - rrim * sa;
    // The offsets: `(cos α, sin α)` is the flare's left normal (left
    // of travel is AWAY from the axis on the way down).
    Meridian {
        rf,
        ro: R + half,
        ri: R - half,
        dir: (sa, -ca),
        g_out: (gx + half * ca, gz + half * sa),
        g_in: (gx - half * ca, gz - half * sa),
        // The rim arc ends at the centre radius (R + RRIM) minus its
        // own (RRIM ∓ half), i.e. R ± half — the two walls of the
        // inner tube, with the sides swapped.
        h_from_in: (R + half, rim_z),
        h_from_out: (R - half, rim_z),
        rim_z,
        z_tube: ZTOP - 2.0 * rloop,
    }
}

/// The bulb's meridian band: one closed loop, walked once down the
/// OUTSIDE of the wall and once back up the inside.
///
/// Read it as the bottle's own surface, twice: neck down, blend,
/// flare out, rim around, inner tube up, across the tube's rim, and
/// back. The two blends are `.fillet(r)` corners and the two rim
/// tangencies are `.tangent()` declarations, so every G1 joint in the
/// bulb is a construction and not a coincidence.
///
/// Every radius appears twice, `∓ WALL/2`, and which sign goes with
/// which side depends on where the centre of curvature is: the
/// neck→flare blend curves AWAY from the axis (outer offset is the
/// smaller radius), the rim curves toward it. That bookkeeping is
/// finding 1 in its most concrete form.
pub fn band<S: Scalar>(m: &Meridian, tol: Tol) -> ConstructedLoop<S> {
    let half = S::from_f64(WALL / 2.0);
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    Open.at(p2::<S>(m.ri, ZTOP))
        .toward(S::from_f64(0.0), S::from_f64(-1.0), tol)
        .expect("the neck runs down")
        .fillet(S::from_f64(m.rf) + half, tol)
        .expect("the inner neck→flare blend")
        .toward(S::from_f64(m.dir.0), S::from_f64(m.dir.1), tol)
        .expect("the flare runs down and out")
        .to(p2::<S>(m.g_in.0, m.g_in.1), tol)
        .expect("the inner flare ends where the rim takes over")
        .tangent()
        .tangent_arc_to(p2::<S>(m.h_from_in.0, m.h_from_in.1), tol)
        .expect("the rim arc, minor radius RRIM − WALL/2")
        .tangent()
        .line(S::from_f64(m.z_tube - m.rim_z), tol)
        .expect("the inner tube runs back up")
        .line_to(p2::<S>(m.ri, m.z_tube), tol)
        .expect("the inner tube's top rim")
        .line_to(p2::<S>(m.h_from_out.0, m.h_from_out.1), tol)
        .expect("and down its other wall")
        .tangent()
        .tangent_arc_to(p2::<S>(m.g_out.0, m.g_out.1), tol)
        .expect("the rim arc, minor radius RRIM + WALL/2")
        .tangent()
        .fillet(S::from_f64(m.rf) - half, tol)
        .expect("the outer flare→neck blend")
        .toward(S::from_f64(0.0), S::from_f64(1.0), tol)
        .expect("the neck runs up")
        .to(p2::<S>(m.ro, ZTOP), tol)
        .expect("the outer neck ends at the top rim")
        .line_to(Start, tol)
        .expect("the neck's top rim closes the band")
        .into()
}

/// The same band with the two blends taken OUT: a hard corner where
/// the neck meets the flare. Built only to ask `fillet_edges` for the
/// blend the band authors for free (findings entry 3).
fn sharp_band<S: Scalar>(m: &Meridian, tol: Tol) -> ConstructedLoop<S> {
    // Where the flare's two offsets cross the neck's two walls.
    let corner = |g: (f64, f64), x: f64| {
        let s = (x - g.0) / m.dir.0;
        p2::<S>(x, g.1 + s * m.dir.1)
    };
    // The outer flare's straight run, from the rim's tangent point
    // back up to the sharp corner: the line parameter itself, since
    // `dir` is a unit vector.
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    let flare_run = S::from_f64(((m.ro - m.g_out.0) / m.dir.0).abs());
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    Open.at(p2::<S>(m.ri, ZTOP))
        .line_to(corner(m.g_in, m.ri), tol)
        .expect("the neck runs down to the sharp corner")
        .line_to(p2::<S>(m.g_in.0, m.g_in.1), tol)
        .expect("the inner flare")
        .tangent()
        .tangent_arc_to(p2::<S>(m.h_from_in.0, m.h_from_in.1), tol)
        .expect("the rim arc, minor radius RRIM − WALL/2")
        .tangent()
        .line(S::from_f64(m.z_tube - m.rim_z), tol)
        .expect("the inner tube runs back up")
        .line_to(p2::<S>(m.ri, m.z_tube), tol)
        .expect("the inner tube's top rim")
        .line_to(p2::<S>(m.h_from_out.0, m.h_from_out.1), tol)
        .expect("and down its other wall")
        .tangent()
        .tangent_arc_to(p2::<S>(m.g_out.0, m.g_out.1), tol)
        .expect("the rim arc, minor radius RRIM + WALL/2")
        .tangent()
        .line(flare_run, tol)
        .expect("the outer flare")
        .line_to(p2::<S>(m.ro, ZTOP), tol)
        .expect("the outer neck runs up to the top rim")
        .line_to(Start, tol)
        .expect("the neck's top rim closes the band")
        .into()
}

/// **The bottle's meridian plane**: the world xy plane turned a
/// quarter turn about x̂, so sketch `u` runs out along x̂ and `v` up
/// the bottle's axis ẑ.
fn meridian_plane<S: Scalar>() -> SketchPlane<S> {
    SketchPlane::from_frame(RigidMotion::turned(
        Point3::origin(),
        UnitVec3::exact_x(),
        Turns::quarters(1),
    ))
}

/// Revolves a meridian band about the bottle's axis. `Full` is the
/// bulb; the partial form exists only to ask the same questions of an
/// OPEN rim (findings entries 2 and 3).
pub fn bulb<S: Scalar>(loop_: ConstructedLoop<S>, revolution: Revolution<S>, tol: Tol) -> Body<S> {
    let plane = meridian_plane::<S>();
    revolve(
        &validated(plane, vec![loop_], tol).expect("the meridian band validates"),
        RevolveAxis {
            origin: p2::<S>(0.0, 0.0),
            dir: v2::<S>(0.0, 1.0),
        },
        revolution,
        tol,
    )
    .expect("the meridian band revolves")
    .body
    .into_body()
}

/// The spine's descent, at angle `psi` on the 90° arc centred one
/// `RLOOP` to the +x side of the inner tube's top rim: `psi = π/2` is
/// where it meets the 270° arc over the top, `psi = π` is the rim,
/// reached straight down.
fn into_arc(m: &Meridian, psi: f64) -> (f64, f64) {
    (RLOOP * (1.0 + psi.cos()), m.z_tube + RLOOP * psi.sin())
}

/// The tube's annular cross-section, the meridian's two wall radii
/// about `(cx, 0)` in its sketch plane.
pub fn annulus<S: Scalar>(m: &Meridian, cx: f64, tol: Tol) -> Vec<ConstructedLoop<S>> {
    [m.ro, m.ri]
        .into_iter()
        .map(|r| {
            // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the
            //   demo's program wrote or computed at f64, entered at the scene's scalar
            circle(p2::<S>(cx, 0.0), S::from_f64(r), tol)
                .expect("a wall")
                .into()
        })
        .collect()
}

/// **The top loop**: the annulus on the neck's top rim, turned 270° over
/// the top about an axis one `RLOOP` to its +x side, then 90° back about
/// one the same distance to the other side, which lands it on the inner
/// tube's rim. Each axis is written in the section's own coordinates,
/// where the second one lies at −x because the first turn has carried the
/// section round.
fn top_loop<S: Scalar>(m: &Meridian, tol: Tol) -> AtRestBody<S> {
    let turn = |x: f64, dir: f64, angle: f64| PathLeg::Turn {
        axis: RevolveAxis {
            origin: p2::<S>(x, 0.0),
            dir: v2::<S>(0.0, dir),
        },
        // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the
        //   demo's program wrote or computed at f64, entered at the scene's scalar
        angle: S::from_f64(angle),
    };
    let rim = RigidMotion::translation(Vec3::new(
        S::from_f64(0.0),
        S::from_f64(0.0),
        S::from_f64(ZTOP),
    ))
    .expect("the neck's top rim is a finite height");
    let section = validated(SketchPlane::from_frame(rim), annulus::<S>(m, 0.0, tol), tol)
        .expect("the annulus validates");
    let swept = path_sweep(
        &section,
        &[turn(RLOOP, 1.0, SWEEP_OVER), turn(-RLOOP, -1.0, SWEEP_IN)],
        tol,
    )
    .expect("the annulus turns along the loop's two arcs");
    finished("the loop", swept.body, tol)
}

/// The bottle: the bulb and the loop, each finished.
pub struct Bottle<S: Scalar> {
    pub bulb: AtRestBody<S>,
    pub top: AtRestBody<S>,
}

pub fn bottle<S: Scalar>(tol: Tol) -> Bottle<S> {
    let m = meridian();
    Bottle {
        bulb: finished(
            "the bulb",
            bulb(band::<S>(&m, tol), Revolution::Full, tol),
            tol,
        ),
        top: top_loop(&m, tol),
    }
}

/// The two joins' one pinned refusal, walls 3 (`Union`) and 4
/// (`Subtract`): the result is joined, described and gated, and the
/// interior-loop guard cannot read the section of the bulb's inner
/// neck→flare blend with a wall of the loop (findings entry 4). Shared
/// with `verbs_gate_r1_probes`, so the two cannot drift.
pub fn join_pinned<S: Scalar>(
    e: &BooleanError,
    op: BooleanOp,
    bulb: &Body<S>,
    top: &Body<S>,
) -> bool {
    let BooleanError::CurvedPairUnsupported {
        op: Some(refused),
        site: PairRefusalSite::InteriorLoopGuard,
        operand: Operand::A,
        face,
        kind: SurfaceKind::Torus,
        other_face,
        other_kind: SurfaceKind::Torus,
    } = e
    else {
        return false;
    };
    // The inner wall's blend is the torus with the wider tube; the bulb's
    // other tori have tubes of `RF − WALL/2` and `RRIM ± WALL/2`.
    let blend = matches!(
        bulb.face_surface(*face),
        Ok(Surface::Torus { ring, .. })
            if (ring.minor_radius().f() - (RF + WALL / 2.0)).abs() < 1e-9
    );
    // The loop's outer wall on its first turn, over the top: the one torus
    // of the outer radius that is centred at the neck's rim.
    let over = matches!(
        top.face_surface(*other_face),
        Ok(Surface::Torus { frame, ring })
            if (ring.minor_radius().f() - (R + WALL / 2.0)).abs() < 1e-9
                && (frame.origin().z.f() - ZTOP).abs() < 1e-9
    );
    *refused == op && blend && over
}

/// Every edge of `body` whose two faces are a cone and a cylinder
/// (finding 8): the kernel query seat's adjacent-kind predicate over
/// its materializer — what `select_where(&ev, node, &edges,
/// &[GeomPred::AdjacentKinds(cone, cylinder)], &params)` says at the
/// document layer, said in keys at the body layer through the same
/// one implementation.
fn corner_edges<S: Scalar>(body: &Body<S>, a: SurfaceKind, b: SurfaceKind) -> Vec<EdgeKey> {
    query::all_edges(body)
        .into_iter()
        .filter(|&e| {
            query::edge_adjacent_matches(body, e, SurfaceKindSet::just(a), SurfaceKindSet::just(b))
        })
        .collect()
}

/// The sharp band's two neck→flare corners rolled by `fillet_edges`
/// at the blend radii the meridian authors: `RF + WALL/2` on the inner
/// wall's corner, `RF − WALL/2` on the outer's (findings entry 1's
/// bookkeeping — the centre of curvature lies away from the axis).
fn roll_the_meridian_blends<S: Scalar>(
    sharp: &AtRestBody<S>,
    corners: &[EdgeKey],
    m: &Meridian,
    tol: Tol,
) -> Body<S> {
    let (inner, outer) = corners_by_wall(sharp, corners);
    let half = WALL / 2.0;
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    let once = fillet_edges(sharp, &[inner], S::from_f64(m.rf + half), tol)
        .unwrap_or_else(|e| panic!("the inner corner rolls at RF + WALL/2: {e:?}"))
        .body;
    // The outer corner's key survives the first roll: that blend's
    // surgery touches the inner wall's faces only.
    // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
    //   program wrote or computed at f64, entered at the scene's scalar
    fillet_edges(
        &finished("once", once, tol),
        &[outer],
        S::from_f64(m.rf - half),
        tol,
    )
    .unwrap_or_else(|e| panic!("the outer corner rolls at RF − WALL/2: {e:?}"))
    .body
    .into_body()
}

/// A sharp band's two neck→flare corners as `(inner wall's, outer
/// wall's)`, told apart by their rims' size: the inner wall's is the
/// smaller circle.
fn corners_by_wall<S: Scalar>(sharp: &Body<S>, corners: &[EdgeKey]) -> (EdgeKey, EdgeKey) {
    let [a, b] = corners else {
        panic!(
            "a sharp band has two neck→flare corners, found {}",
            corners.len()
        )
    };
    if lever_arm(sharp, *a) < lever_arm(sharp, *b) {
        (*a, *b)
    } else {
        (*b, *a)
    }
}

/// A body's exact volume, read out at `f64`.
fn volume<S: Scalar>(b: &Body<S>, tol: Tol) -> f64 {
    pncad::topo::mass_properties(&crate::booleans::at_rest(b, tol), tol, crate::printed())
        .expect("the volume integrates")
        .enclosure
        .volume
        .f()
}

/// The lever arm every angular fillet predicate is metered against —
/// the maximum pairwise chord over the battery's own per-link sample
/// schedule (`sweep::blend::CHAIN_SAMPLES`). Findings
/// entry 2 is a statement about this number: it stays ~the rim's
/// diameter whether or not the rim closes.
fn lever_arm<S: Scalar>(body: &Body<S>, edge: EdgeKey) -> f64 {
    let e = body.get_edge(edge).expect("edge");
    let c = body
        .get_curve_geom(e.curve)
        .expect("curve")
        .certified()
        .expect("a revolved rim carries a certified carrier");
    let (t0, t1) = c.params();
    let carrier = c.carrier();
    let n = pncad::sweep::blend::CHAIN_SAMPLES;
    let pts: Vec<_> = (0..n)
        .map(|i| {
            // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the
            //   demo's program wrote or computed at f64, entered at the scene's scalar
            let f = S::from_f64(f64::from(i) / f64::from(n - 1));
            carrier.eval(t0 + (t1 - t0) * f)
        })
        .collect();
    let mut best = S::from_f64(0.0);
    for (i, a) in pts.iter().enumerate() {
        for b in &pts[(i + 1)..] {
            best = best.max((*b - *a).norm());
        }
    }
    best.f()
}

/// The bottle stop.
pub fn stops(tol: Tol) -> Vec<TourStop> {
    let m = meridian();
    let Bottle { bulb, top } = bottle::<f64>(tol);

    // The loop's volume is the annulus's area times the spine's length
    // (Pappus: a planar spine, the section's centroid ON it and the
    // section symmetric about its plane), A·L with L = RLOOP·2π.
    let ring = PI * (m.ro.powi(2) - m.ri.powi(2));
    let pappus = ring * RLOOP * (SWEEP_OVER + SWEEP_IN);
    let measured = pncad::topo::mass_properties(&top, tol, crate::printed())
        .unwrap_or_else(|refusal| panic!("the loop's mass properties: {refusal}"))
        .enclosure;
    let (v, pad) = (measured.volume, measured.volume_pad);
    assert!(
        (v - pappus).abs() <= pad + 1e-12 * pappus && pad <= 1e-12 * pappus,
        "the loop's volume {v} ± {pad:e} is Pappus's A·L = {pappus} to rounding"
    );
    // The census: two annular caps, and for each of the two turns one
    // wall per half circle of the section — a hollow tube, so one
    // handle.
    let census = euler_counts(&top);
    assert_eq!(
        (census.v, census.e, census.f, census.r, census.s, census.h()),
        (12, 20, 10, 2, 1, Ok(1)),
        "the loop is one genus-1 shell of 10 faces; got {census:?}"
    );

    // Findings entry 10, executed: the same cylinder, said four ways.
    // Ev's constraint — the rim's hole is the tube's diameter —
    // makes the neck wall and the inner tube wall THE SAME cylinder
    // about THE SAME axis. The revolve's cosurface merge is a
    // run-ADJACENCY decision inside one loop, and these two runs are
    // not adjacent, so each gets its own surface key: 12 faces on 12
    // keys, four of them cylinders that are geometrically two.
    let (faces, surfaces) = (bulb.faces().count(), bulb.described_surfaces().count());
    assert_eq!(
        (faces, surfaces),
        (12, 12),
        "got {faces} faces on {surfaces} surfaces"
    );
    let cylinders: Vec<(Point3<f64>, f64)> = bulb
        .described_surfaces()
        .filter_map(|(_, s)| match s {
            Surface::Cylinder { frame, radius, .. } => {
                let origin = frame.origin();
                Some((origin, radius.get()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(cylinders.len(), 4, "neck + inner tube, two walls each");
    // Not one description: the chart origin is anchored at each run's
    // OWN start point, so the four differ in `origin.z` even where
    // they are the same surface.
    let origins: Vec<f64> = cylinders.iter().map(|(o, _)| o.z).collect();
    let mut sorted = origins.clone();
    sorted.sort_by(f64::total_cmp);
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        4,
        "each run anchors its own chart origin; got {origins:?}"
    );
    // Findings entry 11, measured on the body: the loop's ends stand on
    // the two rims, and each wall there is tangent to the bulb's cylinder
    // all the way round.
    let mut wall_radii: Vec<u64> = cylinders.iter().map(|(_, r)| r.to_bits()).collect();
    wall_radii.sort_unstable();
    wall_radii.dedup();
    assert_eq!(wall_radii.len(), 2, "one inner radius and one outer");
    for (z, what) in [(ZTOP, "the neck's rim"), (m.z_tube, "the inner tube's rim")] {
        let flat = |v: Vec3<f64>| v.x.hypot(v.y) <= 1e-12 * v.norm();
        assert!(
            top.described_surfaces().any(|(_, s)| matches!(
                s,
                Surface::Plane { frame, .. }
                    if (frame.origin() - Point3::new(0.0, 0.0, z)).norm() < 1e-12
                        && flat(frame.axis())
            )),
            "no cap of the loop lies flat on {what}, on the bottle's axis"
        );
        // A torus is tangent to a cylinder along a whole circle of it
        // where its own centre is in the circle's plane, one major radius
        // from the cylinder's axis, its axis square to that radius and to
        // the cylinder's, and its tube has the cylinder's radius.
        let mut tangent: Vec<u64> = top
            .described_surfaces()
            .filter_map(|(_, s)| match s {
                Surface::Torus { frame, ring }
                    if (frame.origin() - Point3::new(RLOOP, 0.0, z)).norm() < 1e-12
                        && frame.axis().x.hypot(frame.axis().z) < 1e-12
                        && ring.major_radius().to_bits() == RLOOP.to_bits() =>
                {
                    Some(ring.minor_radius().to_bits())
                }
                _ => None,
            })
            .collect();
        tangent.sort_unstable();
        assert_eq!(
            tangent, wall_radii,
            "the loop's inner and outer wall at {what} are each tangent to the tube's all round"
        );
    }

    // The self-intersection is REAL and it is where a Klein bottle
    // has to have one: the loop's descent starts outside the bulb's
    // flare and ends inside it. (The flare's spine radius at height z
    // is R + (ZNECK − z)·tan α.)
    let flare_at = |z: f64| R + (ZNECK - z) * ALPHA.tan();
    let (out_x, out_z) = into_arc(&m, 0.5 * PI);
    let (in_x, in_z) = into_arc(&m, 5.0 * PI / 6.0);
    assert!(
        out_x > flare_at(out_z) && in_x < flare_at(in_z),
        "the loop's descent must cross the flare: ({out_x}, {out_z}) vs \
         {}, ({in_x}, {in_z}) vs {}",
        flare_at(out_z),
        flare_at(in_z)
    );

    let story = "a Klein bottle — as a THIN 3-manifold, because a 2-manifold sheet is not a \
                 body this kernel holds. The bulb (neck, flare, the wide rim it turns back \
                 on, and the straight tube coming back up through that rim's hole) is ONE \
                 full revolve of ONE meridian band; the loop over the top is ONE exact \
                 sweep of the annulus along its two arcs. The two MEET on annular \
                 faces, each cap flat on the bulb's rim, \
                 and they cannot be joined: union and subtract both stop at the guard \
                 against a section loop no edge meets, on two torus walls that stand apart \
                 but whose whole tori cross near a tangency. The neck passes through the flare uncut \
                 for that reason";
    vec![TourStop {
        name: "klein",
        caption: "Klein bottle — two bodies the kernel cannot join".to_string(),
        montage: true,
        story,
        ops: "revolve(Full) of a filleted meridian band + path_sweep of an annulus \
              (two circles) along two tangent turns, 270° and 90°; \
              NO boolean, NO shell — see klein::wall_probes",
        delta: DELTA,
        note: Some(format!(
            "tube diameter {:.2} m, wall {:.2} m; the wide rim's hole comes out at the \
             tube diameter by construction (centre radius R + RRIM = {:.3}, minor radii \
             {:.3}/{:.3}). Every blend in the bulb is an ARC IN THE MERIDIAN, exact and \
             free, and `fillet_edges` rolls the same blend on the sharp band. The loop's \
             walls are tori of the authored radii: its volume {v:.9} m^3 is Pappus's ring \
             area {ring:.6} m^2 times spine length to rounding. Its caps lie flat on the \
             neck's and the inner tube's rims, and its walls are tangent to theirs all \
             the way round",
            2.0 * R,
            WALL,
            R + RRIM,
            RRIM + WALL / 2.0,
            RRIM - WALL / 2.0,
        )),
        // The whole model is symmetric about the world xz-plane, so
        // that plane is the ONE camera to avoid: from it the loop
        // reads as a flat ring and the place where the neck enters
        // the flare — the crossing that makes this a Klein bottle —
        // is seen edge-on and hides behind the bulb's silhouette. 40°
        // out of it puts the loop in three-quarter view and the
        // crossing in the open, and the raised elevation keeps the
        // annular rims reading as rims rather than as lines.
        view: View {
            elev: 22.0,
            azim: -40.0,
            up: 'z',
        },
        bodies: vec![
            // See-through, and not for looks: the bottle's SUBJECT is
            // what happens inside the bulb — the neck crossing the
            // body wall and running down to the rim's hole. An opaque
            // render hides the half of the shape that makes it a
            // Klein bottle at any camera.
            SceneBody::plain("klein_bulb", [0.38, 0.62, 0.72], bulb.into_body()).transparent(55),
            // A colour of its own: the loop is the piece that runs
            // INSIDE the bulb, and seeing where it enters is the point.
            SceneBody::plain("klein_loop", [0.80, 0.34, 0.24], top.into_body())
                .transparent(45)
                .finer(LOOP_DELTA),
        ],
    }]
}

/// The angle the sharp band's partial revolve turns through, radians.
const PART: f64 = 5.0;

/// The bottle's frontier, run live (the lily's rule): every shape
/// this model wanted and the kernel would not state, attempted for
/// real and pinned by its own typed refusal. Wall 6's retirement is
/// asserted through `validate_geometric`, whose +V invariant reads a
/// certified volume enclosure — [`Scalar`] certifies, so the bound is
/// already the one that assertion needs.
pub fn wall_probes<S: Scalar>(tol: Tol) {
    println!("\n-- the Klein bottle's walls: what a non-orientable surface asks for --");
    let m = meridian();
    let Bottle {
        bulb: bulb_body,
        top,
    } = bottle::<S>(tol);

    // ONE question asked of two bodies, and the pair is the finding:
    // the same corner, on a full and a partial revolve of the SAME
    // band, whose corners roll on both.
    let sharp_full = finished(
        "sharp_full",
        bulb::<S>(sharp_band::<S>(&m, tol), Revolution::Full, tol),
        tol,
    );
    let sharp_part = finished(
        "sharp_part",
        bulb::<S>(
            sharp_band::<S>(&m, tol),
            Revolution::Partial(S::from_f64(PART)),
            tol,
        ),
        tol,
    );
    let full_edges = corner_edges(&sharp_full, SurfaceKind::Cone, SurfaceKind::Cylinder);
    let part_edges = corner_edges(&sharp_part, SurfaceKind::Cone, SurfaceKind::Cylinder);
    assert_eq!(
        (full_edges.len(), part_edges.len()),
        (2, 2),
        "each sharp band has two cone×cylinder corners, one per wall"
    );
    let (lever_full, lever_part) = (
        lever_arm(&sharp_full, full_edges[0]),
        lever_arm(&sharp_part, part_edges[0]),
    );
    println!(
        "   the fillet battery's lever arm on this corner: {lever_full:.3e} m when the \
         rim is CLOSED (full revolve), {lever_part:.3e} m when it is open (partial). \
         Same corner, same 30° dihedral, honest levers both."
    );
    // `fillet_edges` rolls the very blends the meridian authors. The ball rolls OUTSIDE both neck
    // walls' cylinders and outside the flare's cone — the turn's centre
    // lies away from the axis — so none of the three supports bends
    // toward it and the curvature headroom sets no limit. Each corner
    // takes its own wall's offset of the blend (`RF ± WALL/2`), and the
    // rolled body IS the authored bulb: the same volume.
    let rolled = roll_the_meridian_blends(&sharp_full, &full_edges, &m, tol);
    pncad::topo::validate_geometric(&rolled, tol)
        .unwrap_or_else(|e| panic!("the rolled bulb is tier-3 valid: {e:?}"));
    let (got, want) = (volume(&rolled, tol), volume(&bulb_body, tol));
    assert!(
        (got - want).abs() <= 1e-9 * want,
        "the full revolve rolled at RF ± WALL/2 is the authored bulb: volume {got} vs {want}"
    );
    println!(
        "   the full revolve's neck→flare corners, rolled by `fillet_edges` at RF ± WALL/2: \
         volume {got:.9} m^3, the authored bulb's {want:.9}"
    );
    // Nothing bends toward the ball, so what bounds the inner corner's
    // radius is the wall it stands in: past r ≈ 1.47 the band's
    // deepest point, on the corner's bisector, crosses the outer wall,
    // and the reach meter refuses it against that face.
    let (inner, _) = corners_by_wall(&sharp_full, &full_edges);
    let near = fillet_edges(&sharp_full, &[inner], S::from_f64(1.4), tol)
        .unwrap_or_else(|e| panic!("the inner corner rolls at r = 1.4, inside the wall: {e:?}"));
    pncad::topo::validate_geometric(&near.body, tol)
        .unwrap_or_else(|e| panic!("r = 1.4: tier 3, got {e:?}"));
    for r in [1.5, 1.6] {
        // from_f64: owed(the-tour-authors-its-numbers-through-the-bare-door) — a number the demo's
        //   program wrote or computed at f64, entered at the scene's scalar
        match fillet_edges(&sharp_full, &[inner], S::from_f64(r), tol) {
            Err(e)
                if matches!(
                    e.error,
                    BlendError::FaceClearance {
                        chain: Convexity::Convex,
                        ..
                    }
                ) => {}
            other => panic!(
                "r = {r}: the band leaves through the outer wall, so the reach meter \
                 refuses it (FaceClearance, Convex); got {:?}",
                other.map(|_| ()).map_err(|e| e.error)
            ),
        }
    }
    let far = fillet_edges(&sharp_full, &[inner], S::from_f64(2.0), tol);
    assert!(
        matches!(&far, Err(e) if matches!(e.error, BlendError::FaceClearanceUncertified { .. })),
        "r = 2.0 refuses on clearance, got {:?}",
        far.map(|_| ()).map_err(|e| e.error)
    );
    // Wall 2 — RETIRED: the SAME corners on a partial revolve, whose
    // open rims' bands are cut off in the revolve's two cut faces. Every
    // half-plane through the axis cuts the one meridian from the rolled
    // body, so it holds the authored bulb's volume by its share of the
    // turn; and each corner's rim becomes a band face, two trims and two
    // sections, on two new vertices at each end's place of one.
    let rolled = roll_the_meridian_blends(&sharp_part, &part_edges, &m, tol);
    pncad::topo::validate_geometric(&rolled, tol)
        .unwrap_or_else(|e| panic!("the rolled partial revolve is tier-3 valid: {e:?}"));
    let (got, share) = (volume(&rolled, tol), want * PART / (2.0 * PI));
    assert!(
        (got - share).abs() <= 1e-9 * share,
        "the partial revolve rolled at RF ± WALL/2 is the authored bulb's {PART} rad: volume \
         {got} vs {share}"
    );
    let (before, after) = (euler_counts(&sharp_part), euler_counts(&rolled));
    assert_eq!(
        (after.v, after.e, after.f),
        (before.v + 4, before.e + 6, before.f + 2),
        "two rims rolled: a band, two trims and two sections each"
    );
    println!(
        "   wall 2 — RETIRED: the partial revolve's open corners roll too: volume {got:.9} m^3, \
         the authored bulb's share {share:.9}"
    );

    // Wall 3: the bottle is ONE surface. Its two bodies meet on
    // annular faces — the REST mate — and the union is built, then
    // refused by the interior-loop guard.
    crate::walls::join_wall(
        "bottle",
        3,
        "join the loop to the bulb (annular mate)",
        pncad::topo::union(&bulb_body, &top, tol),
        |e| join_pinned(e, BooleanOp::Union, &bulb_body, &top),
        "make the bottle a single body",
    );

    // Wall 4: the self-intersection. A Klein bottle immersed in
    // 3-space MUST cross itself once; the honest picture cuts the
    // flare where the neck goes through.
    crate::walls::join_wall(
        "bottle",
        4,
        "cut the flare where the descending neck passes through it",
        pncad::topo::subtract(&bulb_body, &top, tol),
        |e| join_pinned(e, BooleanOp::Subtract, &bulb_body, &top),
        "trim the self-intersection instead of letting the walls interpenetrate",
    );

    // Wall 5 — RETIRED. The tour's gate holds the scene's loop to tier 3
    //      at each ε row the tour runs, so no probe repeats it.

    // Wall 6 (RE-BASELINED by VERBS-RING): the one-call hollow ring —
    // what the loop would be if it closed on itself instead of
    // entering the bulb — now BUILDS: the holed full revolve executes
    // as revolve(outer) − revolve(hole-as-outer) through the shared
    // void-insertion door (the degenerate no-crossing arm), so the
    // probe asserts the two-shell tier-valid build it used to pin as
    // a refusal. Its STEP export, the wall that remained, is retired
    // too: the ring leaves as BREP_WITH_VOIDS and comes back, and both
    // stay live below.
    let ring_plane = meridian_plane::<S>();
    let ring =
        validated(ring_plane, annulus::<S>(&m, RLOOP, tol), tol).expect("the annulus validates");
    let hollow = revolve::<S>(
        &ring,
        RevolveAxis {
            origin: p2::<S>(0.0, 0.0),
            dir: v2::<S>(0.0, 1.0),
        },
        Revolution::Full,
        tol,
    )
    .expect("the hollow ring builds in one call (VERBS-RING)");
    assert_eq!(
        hollow.body.shells().count(),
        2,
        "the ring is a two-shell solid: outer torus + toroidal cavity"
    );
    assert_eq!(hollow.cavities.len(), 1);
    assert_eq!(pncad::topo::validate(&hollow.body), Ok(()));
    assert_eq!(pncad::topo::validate_closed(&hollow.body), Ok(()));
    assert_eq!(
        pncad::topo::validate_geometric(&hollow.body, tol),
        Ok(()),
        "the hollow ring is tier-3 valid"
    );
    // f64: `step_export` is a rendering/interchange-side door and
    // takes the run's own numbers (the wall-7 posture).
    let ring_f64 = validated(meridian_plane::<f64>(), annulus::<f64>(&m, RLOOP, tol), tol)
        .expect("the annulus validates at f64");
    let hollow64 = revolve::<f64>(
        &ring_f64,
        RevolveAxis {
            origin: p2::<f64>(0.0, 0.0),
            dir: v2::<f64>(0.0, 1.0),
        },
        Revolution::Full,
        tol,
    )
    .expect("the hollow ring builds at f64");
    let trip = crate::step_round_trip("hollow_ring", &hollow64.body, tol);
    println!(
        "   wall 6 RETIRED — the annulus revolves to a two-shell hollow ring in one \
         call (VERBS-RING), and it leaves as STEP and imports back as one solid with \
         {} cavity, V = {:.9} m³",
        trip.voids, trip.volume
    );

    // Wall 7 is RETIRED, per its own instruction: `mesh::planar`'s
    // banked sub-floor case is CLOSED. It pinned a valid body the
    // tessellator refused — the bulb's annular top rim, at a bottom
    // rim of 0.85 m rather than the 0.80 m this scene ships, the face
    // refusing on a parameter its own geometry does not depend on.
    // The chart frame's far point had an engineered exact-zero
    // v-coordinate whose float residue landed below spade's
    // coordinate floor; the projection now writes that coordinate as
    // the zero it is, and the rim meshes.
    //
    // Kept LIVE rather than turned into a comment, for the reason
    // walls are live at all (`crate::walls`): a closure is a claim
    // about the kernel, and a claim the tour stops attempting is a
    // claim nobody re-checks. The lattice points swept when the
    // refusal was characterised are the ones re-run here — the two
    // this scene's findings entry named, plus two more the same sweep
    // turned up — so a regression reappears where it was first seen
    // rather than somewhere a fresh probe happened to look.
    //
    // f64: `mesh::tessellate` is the one door in this scene that is
    // not generic over the scalar — meshing is a rendering-side
    // operation and takes the run's own numbers.
    for (alpha_deg, rim) in [
        (24.0_f64, 0.85_f64),
        (26.0, 0.75),
        (30.0, 0.85),
        (34.0, 1.00),
    ] {
        let body = crate::booleans::at_rest(
            &bulb::<f64>(
                band::<f64>(&meridian_at(alpha_deg * PI / 180.0, RF, rim, RLOOP), tol),
                Revolution::Full,
                tol,
            ),
            tol,
        );
        let m = pncad::mesh::tessellate(&body, 1e-2, tol).unwrap_or_else(|e| {
            panic!(
                "the bottle at (flare {alpha_deg}°, rim {rim} m) refuses {e:?} — \
                 `mesh::planar`'s sub-floor case was closed and findings entry 9 \
                 says so; re-derive BOTH before trusting either"
            )
        });
        println!(
            "   wall 7 RETIRED — the bottle at (flare {alpha_deg}°, rim {rim} m) \
             tessellates: {} triangles",
            pncad::mesh::validate::triangle_count(&m)
        );
    }

    // Walls 8 and 9, RETIRED: the mesh of a loop with spline walls, and
    // the loop's sweep along its exact spine. The scene's loop is that
    // sweep, and its stop meshes it. Its walls are tori, so the spline
    // walls' mesh is held by the fitted loop's own row
    // (`demos/tour/tests/rim_tangent_loft.rs`).
}
