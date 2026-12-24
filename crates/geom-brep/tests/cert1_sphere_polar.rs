//! **The sphere's polar acceptance defects (issue 723 and issue 893),
//! pinned by closed forms.**
//!
//! Two mechanisms, both accepting-direction, both sphere-only:
//!
//! * **Extent from endpoints** (issue 723). The sphere arms take
//!   `(lo, hi)` from `min_max` over meridian ENDPOINT latitudes, and a
//!   great-circle arc contains both poles: an arc whose parameter span
//!   crosses a pole reaches latitude ±1 in its INTERIOR, where an
//!   endpoint fold never looks. The face is accepted and measures
//!   short — executed at −47% through the STEP door (rim-bearing arm)
//!   and −29.3% on the rimless two-band arm. The extent must come from
//!   the arc's **stored span** — the torus's own derivation — not from
//!   its endpoints.
//! * **The rim lever must not collapse toward the poles** (issue 893).
//!   A sphere rim level of the axial sine alone, `(sin v, 0)`, makes the
//!   level chord the AXIAL separation `R·|Δ sin v|`, which vanishes as
//!   `cos v̄ → 0`: two genuinely distinct near-polar rims would decide
//!   `Zero` and a non-rectangular domain would PASS the iso-rectangle
//!   predicate. A `UnitLevel` carries the full `(sin v, cos v)` pair.
//!
//! Every row asserts the closed form (or the typed refusal), never a
//! regression capture. Offsets in the near-polar rows come from the
//! run's OWN `Band`, never from an ε literal — this file is on CI's
//! `eps ∈ {default, 1e-6, 1e-12}` matrix, and a literal states a
//! claim about one of the three.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf;
use crate::shared::tol::band;
use crate::shared::topo;
use geom::Surface;
use geom_brep::props::{LoopEdge, PropsError, curved_face};

/// The sphere under every row: R = 10 mm about +Z at the origin.
const RS: f64 = 0.010;

fn sphere() -> Surface<f64> {
    surf::sphere(RS)
}

/// The rim at latitude `v` (an axis-parallel circle), `u0 → u1`.
fn rim(v: f64, u0: f64, u1: f64, a: u32, b: u32) -> LoopEdge<f64> {
    topo::sphere_rim(RS, v, u0, u1, a, b)
}

/// The meridian great circle whose plane contains the axis at azimuth
/// `u`; its parameter IS the latitude on the `u` side, so `t = π/2` is
/// the north pole and `t ∈ (π/2, 3π/2)` descends the `u + π` side.
fn great(u: f64, t0: f64, t1: f64, a: u32, b: u32) -> LoopEdge<f64> {
    topo::sphere_great(RS, u, t0, t1, a, b)
}

fn accepts_exactly(kind: &str, edges: &[LoopEdge<f64>], exact_area: f64) {
    let band = band();
    match curved_face(&sphere(), edges, geom_brep::FaceSense::ALONG, band) {
        Ok(fc) => {
            let rel = (fc.area - exact_area).abs() / exact_area;
            assert!(
                rel < 1e-12,
                "{kind}: area {:.15e} != exact {exact_area:.15e} (rel {rel:.3e})",
                fc.area
            );
        }
        Err(e) => panic!("{kind}: refused: {e:?}"),
    }
}

// ---------------------------------------------------------------------
// Issue 723 — the extent, on both sphere arms
// ---------------------------------------------------------------------

/// **The rim-bearing arm: a pole-crossing meridian arc measures the
/// half-cap exactly.** The domain is `[0, π] × [b, π/2]` — issue 723's
/// executed face: one rim half-circle at latitude `b` and one meridian
/// great-circle arc from `(0, b)` over the north pole down to
/// `(π, b)`, split by one ordinary vertex at `t = 1.0` (the split is
/// what made the wrong number reachable: without it the endpoint fold
/// sees `lo == hi` and refuses degenerate; with it the face was
/// ACCEPTED at `R²·π·(sin 1 − sin b)` — −30.45% of the closed form).
/// The exact area is the half-cap's: `R²·π·(1 − sin b)`.
#[test]
fn a_pole_crossing_meridian_arc_measures_the_half_cap_exactly() {
    let b = 0.5;
    let split = 1.0;
    let half_cap = vec![
        rim(b, 0.0, core::f64::consts::PI, 0, 1),
        great(0.0, core::f64::consts::PI - b, split, 1, 2),
        great(0.0, split, b, 2, 0),
    ];
    accepts_exactly(
        "half-cap (pole-crossing meridian, split)",
        &half_cap,
        RS * RS * core::f64::consts::PI * (1.0 - b.sin()),
    );
}

/// **The rimless hemisphere split at ±π/4 still measures `2πR²`.**
/// The same set of points as the pole-split loop — one great circle,
/// both halves on the SAME carrier — with the two vertices moved off
/// the poles to latitudes ±π/4. Both poles then fall in the
/// arcs' INTERIORS; the endpoint fold gave `(∓√2/2)` and the face
/// measured −29.2893% (issue 723, comment 4). Pure topology must not
/// move the answer: the area is the hemisphere's, `2πR²`.
#[test]
fn the_rimless_hemisphere_split_off_its_poles_still_measures() {
    let q = core::f64::consts::FRAC_PI_4;
    let band = vec![
        great(0.0, q, 5.0 * q, 0, 1),
        great(0.0, 5.0 * q, 9.0 * q, 1, 0),
    ];
    accepts_exactly(
        "rimless hemisphere split at ±π/4",
        &band,
        2.0 * core::f64::consts::PI * RS * RS,
    );
}

/// **A split vertex a hair off the pole is ordinary input, not an
/// escalation.** The split lands the pole within the run's own band
/// of a span end, so `geom_brep::MeridianRead::Pole`'s margin is indeterminate
/// — and an indeterminate here carries no information about the
/// answer: the two fold choices differ by ~band²/2 in latitude,
/// utterly sub-band in area (the fn doc's own continuity argument).
/// The fold must therefore include the pole level on an in-band or
/// indeterminate outcome rather than refusing a solid whose exact
/// area is not in doubt. Both reviewer-executed offsets are pinned
/// (1e-6 and 1e-7 rad off the pole — 10 nm and 1 nm at R = 10 mm,
/// bracketing the default band), plus a mid-band offset derived from
/// the run's own band so the row means the same at every ε.
#[test]
fn a_split_vertex_a_hair_off_the_pole_still_certifies() {
    let band = band();
    let b: f64 = 0.5;
    let exact = RS * RS * core::f64::consts::PI * (1.0 - b.sin());
    let mid_band = 0.5 * (band.zero() + band.escalate()) / RS;
    for d in [1.0e-6, 1.0e-7, mid_band] {
        let split = core::f64::consts::FRAC_PI_2 - d;
        let half_cap = vec![
            rim(b, 0.0, core::f64::consts::PI, 0, 1),
            great(0.0, core::f64::consts::PI - b, split, 1, 2),
            great(0.0, split, b, 2, 0),
        ];
        accepts_exactly(
            &format!("half-cap split {d:e} rad off the pole"),
            &half_cap,
            exact,
        );
    }
}

/// **A span past the winding bound is refused, not folded** (issue
/// 1601). A `3π + π` pair: the first arc covers the north pole twice,
/// and the pole fold's membership test, whose zero set is the two span
/// endpoints only while `dt ≤ 2π`, has no honest answer for it. A span past τ is not a datum the certified
/// world produces (certification bounds `0 < Δt ≤ τ` per edge; the
/// import door normalises into `(0, τ]`), and answering it exactly
/// would be a closed form over an uncertified premise. The parse
/// therefore re-decides certification's bound per arc
/// (`geom_brep::SphereFaceRead::ArcSpanWinding`, the same margin at the same band,
/// levered by the arc's radius, which a meridian's is the sphere's) and
/// refuses under that name — the disposition the torus
/// fold already takes for a span it reconstructs across pieces. The
/// other three rows of this issue's block still ride the fold: their
/// arcs contain a pole and stay within one period.
#[test]
fn a_multi_wrap_span_is_refused_at_the_parse() {
    let pi = core::f64::consts::PI;
    let band = band();
    let pair = vec![
        great(0.0, 0.0, 3.0 * pi, 0, 1),
        great(0.0, 3.0 * pi, 4.0 * pi, 1, 0),
    ];
    assert!(
        matches!(
            curved_face(&sphere(), &pair, geom_brep::FaceSense::ALONG, band),
            Err(PropsError::SphereLoop {
                what
            }) if what == geom_brep::SphereFaceRead::ArcSpanWinding.erased()),
        "a 3π meridian span is past the per-edge winding bound and refuses by its name"
    );
}

// ---------------------------------------------------------------------
// Issue 893 — the rim lever, near the pole
// ---------------------------------------------------------------------

/// The near-polar staircase: `u ∈ [−1, 1]` over `[v0, v1]` plus
/// `u ∈ [0, 1]` over `[v1, v2]`, with `v1 < v2` both near the north
/// pole — `w(v)` changes at `v1`, so the domain is NOT an
/// iso-rectangle. `dv = v2 − v1` (the rim separation, radians) is the
/// knob the rows below turn against the run's own band. The step is
/// a meridian edge of span `dv`, which is how the certified world
/// states a step ABOVE the band; inside the band that edge is one
/// certification refuses as not forward (`geom_brep::IntervalSpan::Forward`,
/// re-decided at the parse as `geom_brep::MeridianRead::SpanForward`), and the
/// step is stated as [`near_polar_two_level_row`] instead.
fn near_polar_staircase(v0: f64, v1: f64, v2: f64) -> Vec<LoopEdge<f64>> {
    vec![
        rim(v0, -1.0, 1.0, 0, 1),
        great(1.0, v0, v2, 1, 2),
        rim(v2, 1.0, 0.0, 2, 3),
        great(0.0, v2, v1, 3, 4),
        rim(v1, 0.0, -1.0, 4, 5),
        great(-1.0, v1, v0, 5, 0),
    ]
}

/// The near-polar TWO-LEVEL rim row: `u ∈ [−1, 1]` over `[v0, v2]`
/// whose top side is stated as two rims, at `v2` over `u ∈ [0, 1]` and
/// at `v1` over `u ∈ [−1, 0]`, meeting at a junction with no meridian
/// between them. This is how the certified world states a step of
/// sub-band height: two on-sphere rims a band apart with their
/// junction inside the endpoint band construct through the Euler
/// doors (`mesh/tests/mesh12_rim_row_reach.rs`), and the parse then
/// asks `geom_brep::RimRead::Level` whether the two rims are one level — the
/// same decide, at the same lever, the staircase asks above the band.
fn near_polar_two_level_row(v0: f64, v1: f64, v2: f64) -> Vec<LoopEdge<f64>> {
    vec![
        rim(v0, -1.0, 1.0, 0, 1),
        great(1.0, v0, v2, 1, 2),
        rim(v2, 1.0, 0.0, 2, 3),
        rim(v1, 0.0, -1.0, 3, 4),
        great(-1.0, v1, v0, 4, 0),
    ]
}

/// **Two genuinely distinct near-polar rims are not one level** (issue
/// 893's ask 1 — the row no suite had). At `δ0 = 0.002` off the pole
/// with rim separation `dv = 10·escalate/R`, the rims' true point
/// separation is `~R·dv = 10·escalate` — decisively distinct at any ε
/// and any K — while their AXIAL separation is
/// `R·Δsin v ≈ R·dv·(δ0 + dv/2) < 0.007·(10·escalate) < zero`: the
/// collapsed `(sin v, 0)` lever decided the pair `Zero` and the
/// staircase passed as a rectangle. The shape door refuses
/// it by the one named predicate; the flux lane reads no level and
/// measures the staircase's own area.
#[test]
fn two_distinct_near_polar_rims_are_not_one_level() {
    let band = band();
    let d0 = 0.002;
    let dv = 10.0 * band.escalate() / RS;
    let v2 = core::f64::consts::FRAC_PI_2 - d0;
    let edges = near_polar_staircase(0.2, v2 - dv, v2);
    assert!(
        matches!(
            geom_brep::props::require_iso_rectangle(&sphere(), &edges, band),
            Err(PropsError::NotIsoRectangle {
                what
            }) if what == geom_brep::RimRead::Level.erased()),
        "two near-polar rims 10·escalate apart must not pass as one level"
    );
    let area = curved_face(&sphere(), &edges, geom_brep::FaceSense::ALONG, band)
        .expect("the staircase measures")
        .area;
    let exact = RS * RS * ((v2 - dv).sin() + v2.sin() - 2.0 * 0.2_f64.sin());
    assert!(
        (area - exact).abs() / exact < 1e-12,
        "staircase area {area:e} vs {exact:e}"
    );
}

/// **The refusal floor itself, pinned.** The headline near-polar row
/// pins one decisively-distinct separation (10·escalate); this one
/// pins the FLOOR the reviews measured: refusal begins as soon as the
/// rims' true point separation (the direction chord at R) clears the
/// run's own coincidence threshold. At `3·zero` — above the
/// coincidence band, inside the escalation band at the default K —
/// the pair must NOT pass as one level: the honest outcomes are the
/// iso-rectangle refusal or a typed escalation, never acceptance. A
/// degraded lever (the axial `(sin v, 0)` collapse) would read this
/// separation as `~3·zero·δ0 ≪ zero`, decide `Zero`, and accept —
/// which is what this row exists to redden. The step is stated as the
/// two-level row: a `3·zero` meridian is inside certification's own
/// ambiguity band for a span, and a staircase would escalate on that
/// premise before the rim levels were ever compared. Asked of the shape
/// door, whose parse compares rim levels; the flux lane compares none.
#[test]
fn the_near_polar_refusal_floor_is_the_coincidence_threshold() {
    let band = band();
    let d0 = 0.002;
    let dv = 3.0 * band.zero() / RS;
    let v2 = core::f64::consts::FRAC_PI_2 - d0;
    let edges = near_polar_two_level_row(0.2, v2 - dv, v2);
    match geom_brep::props::require_iso_rectangle(&sphere(), &edges, band) {
        Err(PropsError::NotIsoRectangle { .. }) | Err(PropsError::Escalated { .. }) => {}
        other => panic!(
            "two near-polar rims 3·zero of point separation apart must not \
             pass as one level: {other:?}"
        ),
    }
}

/// **The floor's other side: a step WITHIN the band is one level.**
/// The two-level row with the rim separation shrunk until the true
/// point separation (the direction chord at R) is `0.5·zero` — the
/// two rims are the same level by the run's own tolerance, so the
/// face is a genuine iso-rectangle at this ε and must stay ACCEPTED.
/// A lever fix that refused everything near the pole could not keep
/// this row green. The asserted area is the rectangle closed form
/// `2R²·(sin v2 − sin v0)`; the sub-tolerance step displaces it by
/// `R²·Δsin ≈ R·(0.5·zero)·δ0 ≲ 1e-8` relative, so the bound is 1e-6.
#[test]
fn a_near_polar_step_within_the_band_is_still_one_level() {
    let band = band();
    let d0 = 0.002;
    let dv = 0.5 * band.zero() / RS;
    let v0 = 0.2;
    let v2 = core::f64::consts::FRAC_PI_2 - d0;
    let edges = near_polar_two_level_row(v0, v2 - dv, v2);
    assert_eq!(
        geom_brep::props::require_iso_rectangle(&sphere(), &edges, band),
        Ok(()),
        "the shape door reads one level"
    );
    let got = curved_face(&sphere(), &edges, geom_brep::FaceSense::ALONG, band)
        .expect("a rim step half an epsilon of point separation is one level");
    let closed = 2.0 * RS * RS * (v2.sin() - v0.sin());
    let rel = (got.area - closed).abs() / closed;
    assert!(
        rel < 1e-6,
        "area {:.15e} != rectangle closed form {closed:.15e} (rel {rel:.3e})",
        got.area
    );
}
