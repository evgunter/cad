//! **The torus-walled vessel** — a wall whose meridian arc is centred
//! OFF the axis, hollowed.
//!
//! The teapot next door is `shell`'s designated demo and its belly is a
//! SPHERE zone: one arc about a centre ON the axis. Push that centre
//! off the axis and the revolve mints a TORUS, and until #1494 that one
//! step made the body structurally unhollowable — the meridian
//! reduction had no torus arm, the body fell to the per-chart loop, and
//! the C5 table refused its plane × torus pair. `teapot`'s wall 1 was
//! exactly that shape, pinned by exactly that refusal.
//!
//! Both doors are open now. TORAX (#1494) taught the offset-axial
//! reduction that a coaxial torus's meridian is a circle centred
//! `(R, h_c)` — the sphere's circle with one more number — and C5ARMS
//! PR-1 (#1577) routed the plane × torus SECTION the same bodies' rims
//! ask for. So this scene is the shape the teapot's wall 1 was standing
//! in front of, built as a part: a vessel with a genuine donut band in
//! its wall, hollowed, opened, and metered against closed forms it
//! derives here.
//!
//! Three panels, one meridian:
//!
//! - **the sealed vessel** — `shell`, a wall and a cavity in one solid.
//!   Drawn see-through, because a cavity cannot be read from an opaque
//!   render at any camera (the hollow ring's founding reason). It
//!   leaves as STEP — one `BREP_WITH_VOIDS` — and comes back
//!   ([`crate::step_round_trip`]) as one solid with its cavity.
//! - **the opened cup** — `shell_open` at the mouth chart. One shell,
//!   one annular rim, genus 0, and it leaves as STEP too.
//! - **the quarter vessel** — a quarter turn of the same meridian,
//!   sealed and hollowed: a tank for a corner, with a wall behind each
//!   of its flat sides ([`quarter_stop`]).
//!
//! # Findings this scene records (the demo-purpose rule)
//!
//! 1. **The torus arm's offset sense is read off the FACE, and the
//!    BELLIED sense — the one no fixture had — moves the minor radius
//!    the other way.** `torax_axial`'s two consumers are both WAISTED:
//!    their arcs bulge toward the axis about a centre outside them, so
//!    the material faces the axis and an inward wall moves the minor
//!    radius OUT, to `r + t`. This vessel's band is BELLIED — the arc
//!    bulges away from the axis, the material is the tube's own inside,
//!    and an inward wall moves the minor radius IN, to `r − t`. Both
//!    are asserted here on ONE meridian and TWO centres: the same two
//!    junction stations, the same `5/64` tube radius, the two centres
//!    on their perpendicular bisector. The bellied twin is what the
//!    scene ships; the waisted twin is built and measured beside it,
//!    because a sense claim needs both signs.
//!
//!    `tests/verbs_torus_vessel.rs` is the CLASS behind those two
//!    bodies: both senses over four wall thicknesses and two scales,
//!    the corner asserted at the closed form AND absent at the
//!    quadratic's other root, plus one body carrying BOTH bands whose
//!    hollow moves each chart its own way in a single `shell` call —
//!    which is the row neither single-sense body can make, since a
//!    door reading the surface KIND would move both the same way and
//!    still leave a tier-3 solid.
//! 2. **The bellied sense cannot reach the floor TORAX brackets, and
//!    the reason is arithmetic rather than luck.** The waisted arm's
//!    own floor is the ring convention closing — `r + t` climbing to
//!    `R`, which `torax_the_torus_arms_floor_is_the_ring_closing`
//!    pins at the `OffsetError::TorusRing` mint. An inward wall on a
//!    BELLIED band SHRINKS the minor radius, so `R > r` only gets
//!    safer and that mint is unreachable from this side. What stops
//!    this vessel instead is the OPERAND's own `wall_clearance` gate,
//!    on a pair that has nothing to do with the torus: the two
//!    shoulder annuli, facing each other across the belly. Bracketed
//!    below, with the payload.
//! 3. **The 1031B coda is retired at its source.** The opened cup
//!    used to carry the seam-split coplanar annuli the teapot cup did —
//!    the revolve's seam cut every latitude annulus in half — and
//!    `merge_coplanar_faces` repaired them, 25 → 19 faces. A full
//!    revolve now sweeps a planar wall whole (BAND, one wall per run),
//!    and each curved wall is one face too (LATHE, one band), so the
//!    cup arrives at 13 faces and the merge, still run, finds nothing
//!    to join and no full-period run to decline.
//! 4. **A QUARTER of the vessel hollows, measures and meshes.** Revolve this
//!    same meridian a quarter turn and the moved meridian cap, a wall
//!    off the axis and parallel to it, cuts the torus in a SPIRIC, which
//!    the axial door mints as the exact `Curve3::Spiric` rim it is. The
//!    hollow passes tier 3, its spiric-bounded caps and torus wall
//!    measured by the spiric quadrature lane (the klein elbow's wall, on
//!    this scene's own body), and the trimmed tessellation lane meshes
//!    the torus wall from the torus chart's row, the caps on the planar
//!    lane. Its cavity is no revolve, so its volume is held to one
//!    written a slice at a time ([`quarter_cavity`]). The
//!    sphere half of the same rim family hollows and renders through:
//!    its cavity's lens face is bounded by circles tilted against the
//!    sphere's chart, which the flux arm measures by Gauss–Bonnet
//!    (`torax_the_sphere_lune_hollows_to_its_closed_form`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::authoring::{p2, validated};
use pncad::geom::Surface;
use pncad::geom_core::{Point3, Tol, Vec2};
use pncad::prelude::{Open, Start};
use pncad::profile::{ArcSweep, Center, ConstructedLoop, SketchPlane};
use pncad::sweep::{Revolution, RevolveAxis, revolve};
use pncad::topo::EulerCounts;
use pncad::topo::readback::euler_counts;
use pncad::topo::{Body, FaceKey, ShellError};

use crate::{SceneBody, TourStop, View};

// ---------------------------------------------------------------------
// The meridian. Every station is a dyadic rational in metres, so the
// profile's own arithmetic is exact and the closed forms below are
// compared against numbers no rounding entered.
// ---------------------------------------------------------------------

/// The foot's radius — the cylinder the vessel stands on.
const R_FOOT: f64 = 5.0 / 64.0;
/// The radius the band starts and ends at: both shoulders' outer rim.
const R_BAND: f64 = 9.0 / 64.0;
/// The neck's radius, which the mouth's rim reads.
const R_NECK: f64 = 7.0 / 64.0;
/// Where the foot ends and the lower shoulder steps out.
const Y_FOOT: f64 = 4.0 / 64.0;
/// Where the band ends and the upper shoulder steps back in.
const Y_SHOULDER: f64 = 12.0 / 64.0;
/// The mouth's plane.
const Y_MOUTH: f64 = 24.0 / 64.0;

/// The band's tube radius — the meridian arc's own radius.
const R_TUBE: f64 = 5.0 / 64.0;
/// The band's half-height: both junction stations stand this far from
/// the tube's centre station, so the arc is the 3-4-5 twice over and
/// both junction residuals are exactly zero.
const A_HALF: f64 = 4.0 / 64.0;
/// The tube's centre station, the midpoint of the two junctions.
const H_TUBE: f64 = 8.0 / 64.0;

/// **The BELLIED centre**: `3/64` inside the junctions' radius, so the
/// arc bulges AWAY from the axis to `R + r = 11/64` and the material is
/// the tube's own inside. `R > r` by `1/64`, which is the ring
/// convention with room to spare — and an inward wall gives it more.
const R_BELLIED: f64 = 6.0 / 64.0;
/// **The WAISTED centre**: the OTHER point of the junctions'
/// perpendicular bisector at distance [`R_TUBE`], `3/64` outside them,
/// so the same arc bulges TOWARD the axis to `R − r = 7/64` and the
/// material faces the axis. `torax_axial`'s two fixtures' sense.
const R_WAISTED: f64 = 12.0 / 64.0;

/// The wall thickness. A TENTH of the band's tube radius and a tenth
/// of the foot's — the narrowest run the cavity has to fit inside — so
/// every junction below is transversal by a wide margin rather than by
/// a hair, and the clearance gate is nowhere near it.
const WALL: f64 = 1.0 / 128.0;

/// The chord budget: an absolute sagitta, half the hollow ring's on a
/// body of about the ring's size. The vessel is `3/8` m tall and its
/// belly reaches `11/64` m, and the wall this scene is about is
/// `1/128` m thick — so the budget has to be small against the WALL
/// and not just against the body, or the two boundaries' meshes would
/// read as one surface at the rim.
const DELTA: f64 = 1e-3;

/// **Finding 2's premise, checked where it is authored.** The floor
/// bracket below asserts that this vessel's wall is stopped by the
/// OPERAND's clearance gate on the two shoulder annuli, and that the
/// bellied arm therefore has no mint floor of its own to reach. That
/// reading holds because the shoulders' half-clearance is below the
/// tube radius: a wall can never grow far enough to pinch the tube to
/// nothing. Re-proportion the meridian past this line and the finding
/// needs re-deriving, so the compiler refuses the build rather than
/// letting the prose go quietly stale.
const _: () = assert!(R_TUBE > (Y_SHOULDER - Y_FOOT) / 2.0);

/// **The vessel's meridian, once, for either sense.** Base disc, foot,
/// lower shoulder, ONE ARC, upper shoulder, neck, mouth disc — and the
/// only thing `centre_rho` and `winding` change is which side of the
/// junction chord the arc bulges to. That is the whole of the sense
/// claim, expressed where it cannot drift: two bodies, one profile
/// builder, one pair of stations.
fn meridian(centre_rho: f64, winding: ArcSweep, tol: Tol) -> ConstructedLoop<f64> {
    Open.at(p2(0.0, 0.0))
        .line_to(p2(R_FOOT, 0.0), tol)
        .expect("the base disc")
        .line_to(p2(R_FOOT, Y_FOOT), tol)
        .expect("the foot")
        .line_to(p2(R_BAND, Y_FOOT), tol)
        .expect("the lower shoulder")
        .arc_to(
            Center {
                c: p2(centre_rho, H_TUBE),
                winding,
                p: p2(R_BAND, Y_SHOULDER),
            },
            tol,
        )
        .expect("an arc about a centre off the axis is a torus")
        .line_to(p2(R_NECK, Y_SHOULDER), tol)
        .expect("the upper shoulder")
        .line_to(p2(R_NECK, Y_MOUTH), tol)
        .expect("the neck")
        .line_to(p2(0.0, Y_MOUTH), tol)
        .expect("the mouth disc")
        .line_to(Start, tol)
        .expect("the axis closes the meridian")
        .into()
}

/// The meridian revolved about `+y` through the origin, so a vertex's
/// axial coordinates are `(hypot(x, z), y)`.
fn revolved(lp: ConstructedLoop<f64>, turn: Revolution<f64>, tol: Tol) -> Body<f64> {
    revolve(
        &validated(SketchPlane::xy(), vec![lp], tol).expect("the meridian validates"),
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        turn,
        tol,
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// The scene's own body: the bellied vessel, fully revolved.
fn bellied(tol: Tol) -> Body<f64> {
    revolved(
        meridian(R_BELLIED, ArcSweep::Ccw, tol),
        Revolution::Full,
        tol,
    )
}

/// The sense twin: the same stations, the other centre.
fn waisted(tol: Tol) -> Body<f64> {
    revolved(
        meridian(R_WAISTED, ArcSweep::Cw, tol),
        Revolution::Full,
        tol,
    )
}

// ---------------------------------------------------------------------
// The closed forms. One function for both senses and every wall
// thickness, so the operand's numbers and the cavity's are two
// evaluations of one form and the wall is their difference.
// ---------------------------------------------------------------------

/// `sense = +1` on the tube's OUTER half (bellied), `−1` on its inner
/// half (waisted).
fn sense_of(centre_rho: f64) -> f64 {
    if centre_rho < R_BAND { 1.0 } else { -1.0 }
}

/// **The vessel's boundary moved inward by `t`, in closed form**:
/// `(volume, area)` of the solid of revolution it bounds.
///
/// `t = 0` is the operand's own boundary; `t = WALL` is the cavity's.
/// Every station moves by `t` along its own inward normal, so the three
/// runs keep their heights exactly (both ends of each shift together)
/// and only the radii move:
///
/// ```text
/// foot    ρ = R_FOOT − t          over Y_FOOT
/// band    ρ = R ± √(r'² − u²)     over u ∈ [−a', a'],  r' = r ∓ t, a' = a − t
/// neck    ρ = R_NECK − t          over Y_MOUTH − Y_SHOULDER
/// ```
///
/// with the sign the tube's material side. The band's volume is
/// `π∫ρ² du` integrated term by term (the cross term is the circular
/// segment's own `∫√(r²−u²)`), and its area is Pappus on the arc,
/// `2π∫ρ ds = 4πr'(R·θ₀ + sense·a')` with `sin θ₀ = a'/r'` — the `r'
/// sin θ₀ = a'` cancellation is why that one is so short.
fn boundary(centre_rho: f64, t: f64) -> (f64, f64) {
    let s = sense_of(centre_rho);
    let big_r = centre_rho;
    let r = R_TUBE - s * t;
    let a = A_HALF - t;
    let theta0 = (a / r).asin();

    let (foot, neck) = (R_FOOT - t, R_NECK - t);
    // The band's own junction radius — the SAME closed form the corner
    // rows below assert against, called rather than re-typed, so an
    // area that agreed with a corner nobody had is not a thing this
    // scene can produce.
    let junction = junction_rho(centre_rho, t);

    let v_band = PI
        * (2.0 * a * big_r * big_r
            + 2.0 * s * big_r * (a * (r * r - a * a).sqrt() + r * r * theta0)
            + 2.0 * r * r * a
            - 2.0 * a * a * a / 3.0);
    let volume = PI * foot * foot * Y_FOOT + v_band + PI * neck * neck * (Y_MOUTH - Y_SHOULDER);

    let a_band = 4.0 * PI * r * (big_r * theta0 + s * a);
    let area = PI * foot * foot
        + 2.0 * PI * foot * Y_FOOT
        + PI * (junction * junction - foot * foot)
        + a_band
        + PI * (junction * junction - neck * neck)
        + 2.0 * PI * neck * (Y_MOUTH - Y_SHOULDER)
        + PI * neck * neck;
    (volume, area)
}

/// The junction corner the cavity's shoulder × band meeting solves to,
/// in closed form: the moved shoulder plane is a station `a − t` from
/// the tube's centre, the moved profile circle has radius `r ∓ t`
/// about `(R, h_c)`, and the corner is the root on the tube's own
/// material side.
fn junction_rho(centre_rho: f64, t: f64) -> f64 {
    let s = sense_of(centre_rho);
    let r = R_TUBE - s * t;
    let a = A_HALF - t;
    centre_rho + s * (r * r - a * a).sqrt()
}

// ---------------------------------------------------------------------
// Reading the built bodies from outside
// ---------------------------------------------------------------------

/// `p` in the `(ρ, h)` half-plane of the `y` axis.
fn axial(p: Point3<f64>) -> (f64, f64) {
    ((p.x * p.x + p.z * p.z).sqrt(), p.y)
}

/// `(ρ, h)` is among `body`'s corners to `1e-14` m — an ABSOLUTE bound
/// on a body whose radii are ~1e-1 m, so a relative agreement of about
/// `1e-13`, stated both ways. `torax_axial::has_corner`'s bound, on
/// this scene's own bodies.
fn assert_corner(body: &Body<f64>, rho: f64, h: f64, what: &str) {
    let all: Vec<(f64, f64)> = body.vertex_points().map(|(_, p)| axial(p)).collect();
    assert!(
        all.iter()
            .any(|q| (q.0 - rho).abs() <= 1e-14 && (q.1 - h).abs() <= 1e-14),
        "{what}: no corner at the closed form (ρ, h) = ({rho}, {h}); the body has {all:?}"
    );
}

/// Every torus face's stored minor radius, sorted and deduplicated.
fn stored_minors(body: &Body<f64>) -> Vec<f64> {
    let mut out: Vec<f64> = body
        .faces()
        .filter_map(|(fk, _)| match body.face_surface(fk) {
            Ok(Surface::Torus { ring, .. }) => Some(ring.minor_radius()),
            _ => None,
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| a.to_bits() == b.to_bits());
    out
}

/// The faces of the plane chart at station `y`.
pub fn plane_chart_at(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. }) if (frame.origin().y - y).abs() < 1e-12)
        })
        .map(|(k, _)| k)
        .collect()
}

fn census(body: &Body<f64>) -> (i64, i64, i64) {
    let EulerCounts { v, e, f, .. } = euler_counts(body);
    (v, e, f)
}

/// **The sense assertion, run on a built body**: the cavity's torus
/// chart stores `r ∓ t` for the material side its face declares, BIT
/// for bit — both numbers are dyadic, so a tolerance here would be
/// hiding the claim rather than making it.
fn assert_offset_sense(hollow: &Body<f64>, centre_rho: f64, what: &str) {
    let s = sense_of(centre_rho);
    let moved = R_TUBE - s * WALL;
    let got: Vec<u64> = stored_minors(hollow).iter().map(|r| r.to_bits()).collect();
    let mut want = vec![R_TUBE.to_bits(), moved.to_bits()];
    want.sort_unstable();
    assert_eq!(
        got,
        want,
        "{what}: the outer band keeps the authored {R_TUBE} and the cavity's stores \
         {moved} = r {} t — if this flips, the offset is reading the KIND and not the \
         face",
        if s > 0.0 { "−" } else { "+" }
    );
}

/// **The quarter vessel**: a quarter turn of the bellied meridian,
/// hollowed at the scene's wall. The moved meridian cap stands a wall off
/// the axis and parallel to it, and cuts the torus band in a SPIRIC; the
/// hollow passes tier 3 with its spiric-bounded faces measured by the
/// spiric quadrature lane.
fn quarter(tol: Tol) -> Body<f64> {
    let quarter = revolved(
        meridian(R_BELLIED, ArcSweep::Ccw, tol),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol,
    );
    let quarter = pncad::topo::finish(pncad::topo::Built::of(quarter), tol)
        .expect("the quarter vessel is a valid body");
    pncad::topo::shell(&quarter, WALL, tol, pncad::geom_core::WorkAllowance::ONE)
        .expect("the quarter vessel hollows through tier 3")
        .body
        .into_body()
}

/// The band's outer radius a height `u` off its centre, moved in by `t`:
/// the bellied sense's `ρ` of [`boundary`].
fn band_rho(t: f64, u: f64) -> f64 {
    let r = R_TUBE - t;
    R_BELLIED + (r * r - u * u).sqrt()
}

/// **The quarter vessel's cavity, in closed form but for one integral
/// over the height**.
///
/// The flat sides are walled too, so a slice of the cavity is a quarter
/// disc of the moved boundary's radius `ρ` with a strip `t` wide taken
/// off each straight side: `ρ²(π/4 − asin(t/ρ)) − t(√(ρ² − t²) − t)`. It
/// is one area over the foot's height and one over the neck's. Over the
/// band `ρ` turns with the height, and the slices are summed by Simpson's
/// rule, whose steps are fine enough that rounding is all that is left.
fn quarter_cavity(t: f64) -> f64 {
    let slice = |rho: f64| {
        let chord = (rho * rho - t * t).sqrt();
        rho * rho * (PI / 4.0 - (t / rho).asin()) - t * (chord - t)
    };
    let a = A_HALF - t;
    let steps = 1024_u32;
    let du = 2.0 * a / f64::from(steps);
    let band: f64 = (0..=steps)
        .map(|k| {
            let weight = match k {
                0 => 1.0,
                k if k == steps => 1.0,
                k if k % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * slice(band_rho(t, f64::from(k) * du - a))
        })
        .sum::<f64>()
        * du
        / 3.0;
    slice(R_FOOT - t) * Y_FOOT + band + slice(R_NECK - t) * (Y_MOUTH - Y_SHOULDER)
}

/// The corners of the quarter vessel's boundary moved in by `t`; at
/// `t = 0`, its outside's. There is one where each station's circle
/// meets each of the two moved flat sides, and one where the two sides
/// meet, at the top and at the bottom. The turn takes `+x` to `−z`.
fn quarter_corners(t: f64) -> Vec<[f64; 3]> {
    let junction = junction_rho(R_BELLIED, t);
    let stations = [
        (R_FOOT - t, t),
        (R_FOOT - t, Y_FOOT + t),
        (junction, Y_FOOT + t),
        (junction, Y_SHOULDER - t),
        (R_NECK - t, Y_SHOULDER - t),
        (R_NECK - t, Y_MOUTH - t),
    ];
    let mut corners = vec![[t, t, -t], [t, Y_MOUTH - t, -t]];
    for (rho, h) in stations {
        let along = (rho * rho - t * t).sqrt();
        corners.extend([[along, h, -t], [t, h, -along]]);
    }
    corners
}

/// The volume of the quarter vessel's wall: a quarter of the operand's
/// [`boundary`], less [`quarter_cavity`].
pub fn quarter_volume() -> f64 {
    boundary(R_BELLIED, 0.0).0 / 4.0 - quarter_cavity(WALL)
}

/// The chordal deviation the scene meshes at.
pub const SCENE_DELTA: f64 = DELTA;

pub fn stops(tol: Tol) -> Vec<TourStop> {
    let body = pncad::topo::finish(pncad::topo::Built::of(bellied(tol)), tol)
        .expect("the operand: tier 3");
    assert_eq!(
        census(&body),
        (6, 9, 7),
        "the vessel's operand census: each wall one face"
    );
    assert_eq!(euler_counts(&body).h(), Ok(0), "a vessel is a ball");
    let props =
        pncad::topo::mass_properties(&body, tol, crate::printed()).expect("the operand's props");
    let (v_out, a_out) = boundary(R_BELLIED, 0.0);
    assert!(
        ((props.enclosure.volume - v_out) / v_out).abs() < 1e-12,
        "operand V = {} vs the closed form {v_out}",
        props.enclosure.volume
    );
    assert!(
        ((props.enclosure.surface_area - a_out) / a_out).abs() < 1e-12,
        "operand A = {} vs the closed form {a_out}",
        props.enclosure.surface_area
    );
    assert_eq!(props.enclosure.volume_pad, 0.0, "closed forms need no pad");

    // ---- THE HERO: the sealed hollow ----
    //
    // Structurally impossible before #1494: the meridian reduction had
    // no torus arm, so this body fell to the per-chart loop and the C5
    // table refused its plane x torus pair. It is ATTEMPTED live on
    // every pass, exactly as the wall it replaced was.
    let sealed = pncad::topo::shell(&body, WALL, tol, pncad::geom_core::WorkAllowance::ONE)
        .expect("a torus-walled vessel hollows through the axial door's torus arm")
        .body;
    assert_eq!(
        pncad::topo::validate_geometric(&sealed, tol),
        Ok(()),
        "the sealed vessel: tier 3"
    );
    assert_eq!(sealed.shells().count(), 2, "outer boundary + cavity");
    assert_eq!(
        census(&sealed),
        (12, 18, 14),
        "the operand's 6/9/7 twice — the cavity is that same boundary offset inward \
         and inserted whole through the shared void door"
    );
    assert_eq!(
        euler_counts(&sealed).h(),
        Ok(0),
        "a sealed hollow is genus 0"
    );
    assert_offset_sense(&sealed, R_BELLIED, "the bellied vessel");

    // The corner solves, against the closed forms derived above. Both
    // shoulders stand `A_HALF - WALL` from the tube's centre station,
    // so both junctions take the SAME radius — the band is centred on
    // its own two stations.
    let rho = junction_rho(R_BELLIED, WALL);
    assert_corner(
        &sealed,
        rho,
        Y_FOOT + WALL,
        "the cavity's lower shoulder x band junction",
    );
    assert_corner(
        &sealed,
        rho,
        Y_SHOULDER - WALL,
        "the cavity's upper shoulder x band junction",
    );
    // The two line x line corners of the same cavity, for completeness:
    // a corner solved onto the wrong root would still leave a valid
    // two-shell body, which is the claim these rows exist to break.
    assert_corner(
        &sealed,
        R_FOOT - WALL,
        Y_FOOT + WALL,
        "the cavity's foot x lower shoulder junction",
    );
    assert_corner(
        &sealed,
        R_NECK - WALL,
        Y_SHOULDER - WALL,
        "the cavity's neck x upper shoulder junction",
    );

    // The wall and the capacity, both against the same closed form at
    // two thicknesses.
    let (v_cav, a_cav) = boundary(R_BELLIED, WALL);
    // Finished once: the props and the shell roles below both read it.
    let sealed_at_rest = crate::booleans::at_rest(&sealed, tol);
    let props_s = pncad::topo::mass_properties(&sealed_at_rest, tol, crate::printed())
        .expect("the sealed vessel's props");
    let v_wall = v_out - v_cav;
    assert!(
        ((props_s.enclosure.volume - v_wall) / v_wall).abs() < 1e-12,
        "sealed V = {} vs the two boundaries' difference {v_wall}",
        props_s.enclosure.volume
    );
    assert!(
        ((props_s.enclosure.surface_area - (a_out + a_cav)) / (a_out + a_cav)).abs() < 1e-12,
        "sealed A = {} vs the two boundaries' sum {}",
        props_s.enclosure.surface_area,
        a_out + a_cav
    );
    assert_eq!(
        props_s.enclosure.volume_pad, 0.0,
        "closed forms need no pad"
    );

    // The capacity, asked for DIRECTLY of the body rather than
    // inferred from a difference: the cavity is the `Void`-role shell
    // and its signed volume is that closed form negated.
    let classes =
        pncad::topo::classify_shells(&sealed_at_rest, tol).expect("per-shell classification");
    let voids: Vec<_> = classes
        .iter()
        .filter(|c| c.role == pncad::topo::ShellRole::Void)
        .collect();
    assert_eq!(voids.len(), 1, "one cavity, one Void shell");
    assert!(
        ((voids[0].enclosure.volume + v_cav) / v_cav).abs() < 1e-12,
        "the capacity is {} vs the closed form -{v_cav}",
        voids[0].enclosure.volume
    );
    let litres = v_cav * 1000.0;
    let trip = crate::step_round_trip("torusvessel", &sealed, tol);

    // ---- THE SENSE TWIN: the same stations, the other centre ----
    let twin = pncad::topo::finish(pncad::topo::Built::of(waisted(tol)), tol)
        .expect("the twin is a finished body");
    assert_eq!(
        census(&twin),
        (6, 9, 7),
        "the twin's operand census: each wall one face"
    );
    let twin_hollow = pncad::topo::shell(&twin, WALL, tol, pncad::geom_core::WorkAllowance::ONE)
        .expect("the waisted twin hollows through the same arm")
        .body;
    assert_eq!(
        pncad::topo::validate_geometric(&twin_hollow, tol),
        Ok(()),
        "the waisted twin: tier 3"
    );
    assert_eq!(twin_hollow.shells().count(), 2, "outer boundary + cavity");
    assert_offset_sense(&twin_hollow, R_WAISTED, "the waisted twin");
    let twin_rho = junction_rho(R_WAISTED, WALL);
    assert_corner(
        &twin_hollow,
        twin_rho,
        Y_FOOT + WALL,
        "the twin's lower shoulder x band junction",
    );
    assert_corner(
        &twin_hollow,
        twin_rho,
        Y_SHOULDER - WALL,
        "the twin's upper shoulder x band junction",
    );
    let (twin_v_out, _) = boundary(R_WAISTED, 0.0);
    let (twin_v_cav, _) = boundary(R_WAISTED, WALL);
    let twin_wall = twin_v_out - twin_v_cav;
    let twin_props = pncad::topo::mass_properties(
        &crate::booleans::at_rest(&twin_hollow, tol),
        tol,
        crate::printed(),
    )
    .expect("the waisted twin's props");
    assert!(
        ((twin_props.enclosure.volume - twin_wall) / twin_wall).abs() < 1e-12,
        "the twin's wall V = {} vs the same closed form at the other sense {twin_wall}",
        twin_props.enclosure.volume
    );

    // ---- THE FLOOR, bracketed, and it is NOT the torus arm's ----
    //
    // Finding 2, executed. The waisted arm's floor is the ring
    // convention closing; the bellied arm has none, because an inward
    // wall shrinks the minor radius. What stops this vessel is the
    // operand's own clearance gate on the two SHOULDER annuli, which
    // face each other across the belly at Y_SHOULDER - Y_FOOT.
    let below = Y_SHOULDER - Y_FOOT - WALL;
    pncad::topo::shell(
        &body,
        below / 2.0,
        tol,
        pncad::geom_core::WorkAllowance::ONE,
    )
    .expect("a wall just under half the shoulders' clearance hollows");
    let at = pncad::topo::shell(
        &body,
        (Y_SHOULDER - Y_FOOT) / 2.0,
        tol,
        pncad::geom_core::WorkAllowance::ONE,
    )
    .expect_err("two walls that consume the shoulders' whole clearance leave no cavity");
    let ShellError::WallClearance {
        gap,
        needed,
        face,
        other,
    } = at
    else {
        panic!("the floor here is the operand clearance gate's, got {at}");
    };
    assert_ne!(face, other, "the gate names two distinct faces");
    assert!(
        (gap - (Y_SHOULDER - Y_FOOT)).abs() <= 1e-15
            && (needed - (Y_SHOULDER - Y_FOOT)).abs() <= 1e-15,
        "the shoulders stand {} m apart and two walls of half that need all of it, got \
         gap {gap} needed {needed}",
        Y_SHOULDER - Y_FOOT
    );

    // ---- THE OPENED CUP ----
    let mouth = plane_chart_at(&body, Y_MOUTH);
    assert_eq!(
        mouth.len(),
        1,
        "the mouth is ONE plane worn by one disc — a full revolve sweeps a planar \
         wall whole"
    );
    let cup = pncad::topo::shell_open(
        &body,
        WALL,
        &mouth,
        tol,
        pncad::geom_core::WorkAllowance::ONE,
    )
    .expect("the vessel opens at its mouth")
    .body;
    assert_eq!(
        pncad::topo::validate_geometric(&cup, tol),
        Ok(()),
        "the cup: tier 3"
    );
    let counts = euler_counts(&cup);
    assert_eq!(
        (counts.r, counts.h(), counts.s),
        (5, Ok(0), 1),
        "the mouth's ONE rim annulus carrying ONE ring, beside the four latitude \
         annuli whole with their rings; genus 0 as `topo::shell`'s docs promise a cup \
         is, and the cavity fused into the boundary"
    );
    let cup_census = census(&cup);
    assert_eq!(cup_census, (12, 18, 13), "the cup's census");
    let props_c =
        pncad::topo::mass_properties(&crate::booleans::at_rest(&cup, tol), tol, crate::printed())
            .expect("the cup's props");
    // Opening lifts the cavity's mouth cap from its own station up to
    // the mouth plane, so the cup is the WALL less that plug — a
    // cylinder of the cavity's neck radius, one wall tall.
    let plug = PI * (R_NECK - WALL) * (R_NECK - WALL) * WALL;
    let v_cup = v_wall - plug;
    assert!(
        ((props_c.enclosure.volume - v_cup) / v_cup).abs() < 1e-12,
        "cup V = {} vs the wall's closed form less the lifted mouth plug {v_cup}",
        props_c.enclosure.volume
    );

    // The coda, retired at its source. The revolve's seam used to cut
    // every latitude annulus in half, and `merge_coplanar_faces` put
    // them back, 25 -> 19 faces. A full revolve sweeps every wall
    // whole now, so the cup arrives at 13 and the merge, still run,
    // joins nothing, and each curved wall is one face, so no run that
    // would close its chart's full period is left for it to decline.
    let merged = cup
        .clone()
        .into_body()
        .merge_coplanar_faces(tol)
        .expect("the merge runs on the cup");
    let closures = merged
        .skipped
        .iter()
        .filter(|s| {
            matches!(
                s.reason,
                pncad::topo::MergeCoplanarError::PeriodClosure { .. }
            )
        })
        .count();
    assert_eq!(
        (merged.groups.len(), closures),
        (0, 0),
        "no coplanar pair to join, no period-closure skip"
    );

    let (sv, se, sf) = census(&sealed);
    let (cv, ce, cf) = cup_census;

    vec![
        TourStop {
            name: "torusvessel",
            caption: "THE TORUS-WALLED VESSEL, HOLLOWED (a donut band in the wall)".to_string(),
            // Montage membership is CURATED (Ev, montage-v3,
            // 2026-08-30), and this scene has not been through that
            // pass. Everything it pins is a number, an export or a
            // typed refusal, none of which is a pixel; the standalone
            // render is where the shape is looked at.
            montage: false,
            story: "the teapot's belly is a sphere zone — one arc about a centre ON the \
                    axis. Push that centre OFF the axis and the wall is a TORUS, which \
                    is the shape `teapot`'s wall 1 used to pin as unhollowable. It \
                    hollows: a wall 7.8 mm thick around a cavity the size of the \
                    contents, in ONE solid. Drawn see-through, because a cavity cannot \
                    be read from an opaque render at any camera",
            ops: "revolve(meridian, +y, Full) -> shell(vessel, t = 7.8125 mm): the \
                  offset-axial reduction takes the band's meridian as a circle centred \
                  (R, h_c) — the sphere's circle with one more number — and every \
                  corner is solved against all the surfaces meeting it at once",
            delta: DELTA,
            note: Some(format!(
                "{sv} vertices, {se} edges, {sf} faces over TWO shells in one solid — \
                 the operand's 6/9/7 twice, since the cavity is that same boundary \
                 offset inward and inserted whole through the shared void door. Genus \
                 0, tier 3. THE BAND IS A REAL TORUS: R = {R_BELLIED} m, r = {R_TUBE} \
                 m, its arc the 3-4-5 twice over about ({R_BELLIED}, {H_TUBE}), so both \
                 junction residuals are exactly zero. V = {:.9} m³ of WALL against the \
                 difference of two evaluations of ONE closed form — the boundary moved \
                 inward by t, whose band term is π∫(R + √(r'²−u²))² du integrated term \
                 by term — and A = {:.9} m² against their sum, at zero enclosure pad. \
                 The capacity is asked for DIRECTLY: `classify_shells` gives the cavity \
                 the Void role and its signed volume is {:.9} m³, its {litres:.4} litres \
                 negated by the orientation convention. THE OFFSET SENSE IS THE FINDING. \
                 `torax_axial`'s two consumers are both WAISTED — their arcs bulge \
                 toward the axis about a centre outside them, so the material faces the \
                 axis and an inward wall moves the minor radius OUT, to r + t. This \
                 band is BELLIED: it bulges away from the axis, the material is the \
                 tube's own inside, and the cavity's chart stores r − t = {} m, \
                 asserted BIT for bit because both numbers are dyadic. Run on ONE \
                 meridian and TWO centres — the same two junction stations, the same \
                 {R_TUBE} m tube radius, the two points of their perpendicular \
                 bisector at that distance — so the sense claim cannot drift into a \
                 claim that two fixtures agree: the WAISTED twin is built beside this \
                 body on every pass and its cavity stores {} m. Both junction corners \
                 solve to ρ = R + √((r−t)² − (a−t)²) = {rho:.15} m at h = {} and {} — \
                 the moved shoulder plane against the moved profile circle, a \
                 circle-line root in the meridian half-plane, on the tube's own \
                 material side. THE FLOOR IS NOT THE TORUS ARM'S, AND CANNOT BE. The \
                 waisted arm's own floor is the ring convention closing, r + t \
                 climbing to R, which `torax_the_torus_arms_floor_is_the_ring_closing` \
                 pins at the OffsetError::TorusRing mint; an inward wall on a bellied \
                 band SHRINKS r, so R > r only gets safer and that mint is unreachable \
                 from this side. What stops this vessel is the OPERAND's own \
                 wall_clearance gate on a pair with no torus in it — the two shoulder \
                 annuli, facing each other across the belly: {gap} m of clearance, \
                 which a wall of half that consumes entirely. Bracketed on every pass. \
                 A QUARTER turn of this meridian is a stop of its own \
                 (`torusvesselquarter`): its hollow's moved meridian cap cuts the torus \
                 band in a SPIRIC. The klein elbow's wall \
                 (`torax_the_klein_elbow_hollows_to_its_measured_volume`) mints the same \
                 carrier and measures the same way. The SPHERE half of the \
                 same rim family hollows through: the CAVITY's lens face — bounded by \
                 the moved caps' off-centre sections, circles tilted against the \
                 sphere's chart — measures by Gauss–Bonnet over its arcs \
                 (`torax_the_sphere_lune_hollows_to_its_closed_form`). THE \
                 SEALED BODY LEAVES AS STEP — one BREP_WITH_VOIDS, the cavity its void — \
                 and imports back as one solid with {} cavity and V = {:.9} m³",
                props_s.enclosure.volume,
                props_s.enclosure.surface_area,
                voids[0].enclosure.volume,
                R_TUBE - WALL,
                R_TUBE + WALL,
                Y_FOOT + WALL,
                Y_SHOULDER - WALL,
                trip.voids,
                trip.volume,
            )),
            // The vessel's axis is +y, and 24 degrees up is where the
            // TRANSPARENT read is best: the cavity's own neck and foot
            // are visible through the wall, which is the only thing a
            // sealed hollow has to show.
            //
            // Stated because it is easy to want otherwise: the two
            // shoulder annuli — the pair the clearance gate names — are
            // NOT visible at this camera or any other. The band bulges
            // to 11/64 past both of their 9/64 rims, so they sit under
            // its overhang from every direction. That is the shape
            // being what it is rather than the camera being wrong, and
            // it is why the gate's payload is asserted as two numbers
            // above instead of being pointed at in the picture.
            view: View {
                elev: 24.0,
                azim: -58.0,
                up: 'y',
            },
            bodies: vec![
                SceneBody::plain("torusvessel", [0.76, 0.48, 0.36], sealed.into_body())
                    .transparent(45),
            ],
        },
        TourStop {
            name: "torusvesselcup",
            caption: "THE SAME VESSEL, OPENED AT ITS MOUTH (one annular rim)".to_string(),
            montage: false,
            story: "`shell_open` on the same meridian, designating the mouth's chart. \
                    The cavity fuses into the boundary and the wall's thickness comes \
                    back as an annular RIM you can look down — one shell, genus 0, no \
                    transparency needed",
            ops: "revolve(meridian, +y, Full) -> shell_open(vessel, t = 7.8125 mm, the \
                  mouth's chart): the full revolve sweeps every planar wall whole, so \
                  each latitude annulus arrives as ONE face carrying its ring",
            delta: DELTA,
            note: Some(format!(
                "{cv} vertices, {ce} edges, {cf} faces in ONE shell, genus 0, tier 3. \
                 FIVE rings: the mouth's annular rim, plus the four latitude annuli — \
                 the two shoulders and their cavity twins — each swept whole. THE 1031B \
                 CODA IS RETIRED AT ITS SOURCE: the revolve's seam used to cut every \
                 latitude annulus in half and `merge_coplanar_faces` put them back, \
                 25 → 19 faces; a full revolve now sweeps every wall whole, so the cup \
                 arrives at 13 and the merge, still run, joins nothing and declines \
                 nothing. \
                 V = {:.9} m³ against the sealed wall's closed form less the plug the \
                 lift opens (a cylinder of the cavity's neck radius, one wall tall). \
                 A = {:.9} m². The cup leaves as STEP like the sealed panel next door, as \
                 one shell rather than a solid with a void",
                props_c.enclosure.volume, props_c.enclosure.surface_area,
            )),
            // Ten degrees higher than the sealed panel and swung round
            // to the other quadrant: the subject here is the annular
            // RIM at the top of the neck, which needs elevation to
            // read as an annulus rather than as a line, and the belly
            // still fills the frame beneath it.
            view: View {
                elev: 34.0,
                azim: -122.0,
                up: 'y',
            },
            bodies: vec![SceneBody::plain(
                "torusvesselcup",
                [0.76, 0.48, 0.36],
                cup.into_body(),
            )],
        },
    ]
}

/// The quarter vessel's stop, last in the tour's order.
pub fn quarter_stop(tol: Tol) -> TourStop {
    let body = quarter(tol);
    // The torus walls and the flat ones are bounded by spirics, which are
    // measured by quadrature, so the closed form is held to the enclosure.
    let props =
        pncad::topo::mass_properties(&crate::booleans::at_rest(&body, tol), tol, crate::printed())
            .expect("the quarter vessel's props")
            .enclosure;
    let want = quarter_volume();
    assert!(
        props.volume_pad < 1e-7 * want
            && (props.volume - want).abs() <= props.volume_pad + 1e-12 * want,
        "the quarter vessel's V = {} ± {}, closed form {want}",
        props.volume,
        props.volume_pad
    );
    // Its outside's corners and its cavity's, and no others.
    let stands: Vec<_> = body.vertex_points().map(|(_, p)| p).collect();
    let corners = [quarter_corners(0.0), quarter_corners(WALL)].concat();
    assert_eq!(stands.len(), corners.len(), "the quarter vessel's vertices");
    for want in &corners {
        let [x, y, z] = *want;
        assert!(
            stands
                .iter()
                .any(|p| (p.x - x).hypot(p.y - y).hypot(p.z - z) <= 1e-12),
            "the quarter vessel has no vertex at {want:?}"
        );
    }
    assert_eq!(body.shells().count(), 2, "outer boundary + cavity");
    assert_eq!(euler_counts(&body).h(), Ok(0), "a sealed hollow is genus 0");
    TourStop {
        name: "torusvesselquarter",
        caption: "A QUARTER OF THE VESSEL, HOLLOWED (a tank for a corner)".to_string(),
        // As the other two panels.
        montage: false,
        story: "the same meridian turned through 90 degrees and hollowed in one call: a \
                sealed tank that stands in a corner, with a wall behind each of its two \
                flat sides as thick as the rest. Drawn see-through, as the sealed vessel is",
        ops: "revolve(meridian, +y, a quarter turn) -> shell(vessel, t = 7.8125 mm)",
        delta: DELTA,
        note: Some(format!(
            "each flat side's inner face stands {WALL} m off the axis and parallel to it, so \
             it cuts the band's torus in a SPIRIC. V = {:.9} m³ ± {:.0e} by quadrature, \
             against a quarter of the sealed vessel's outside less a cavity summed a slice \
             at a time; every corner stands where the dimensions put it",
            props.volume, props.volume_pad,
        )),
        // One flat side is toward the camera, so the meridian reads off it.
        view: View {
            elev: 24.0,
            azim: -58.0,
            up: 'y',
        },
        bodies: vec![
            SceneBody::plain("torusvesselquarter", [0.76, 0.48, 0.36], body).transparent(45),
        ],
    }
}
