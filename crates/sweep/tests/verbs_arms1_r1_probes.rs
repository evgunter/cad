//! **Reviewer consumer probes for PR #932 (VERBS-ARMS-1)** — solids of
//! revolution authored HERE, not the PR's fixtures, filleted through
//! the public API at varied radii and profiles. What each row goes red
//! on:
//!
//! - **The bored dome family**: an annular-profile revolve's equator
//!   fillets at three radii and matches a closed-form volume derived
//!   independently (general plane depth, not the PR's special case) —
//!   red if the band's geometry moves or a face leaves the closed-form
//!   inventory.
//! - **The off-equator zone, two sequential calls**: a sphere zone
//!   whose two latitude rims sit at NONZERO plane depths of both
//!   signs, filleted one after the other — the second call runs on the
//!   first call's output, so it exercises the annulus door on a body
//!   whose sphere wall already carries a band — red if the wall-shape
//!   gates or the `h = depth + r` arm only hold at the equator, or if
//!   a filleted body stops being fillet-able.
//! - **The one-call pair on a shared wall BUILDS and IS the sequential
//!   composition** to the bit (#935's seam refresh; AMENDED twice —
//!   the reviewer's stale-seam finding, then the upfront gate, now the
//!   served door) — red if it refuses again, dies mid-carve, or drifts
//!   from the sequential result.
//! - **The unbored hemisphere refuses typed**: a profile touching the
//!   axis mints half-walls (two seam azimuths), so its equator is a
//!   two-arc chain over two half-disc supports — outside the annulus
//!   door. Red if that starts panicking or silently building.
//! - **Near-limit radii refuse typed**: `s ≤ r` refuses
//!   `SpineIrregular` (predicate 3); an infeasible ball escalates; a
//!   trim circle reaching the bore refuses
//!   `FaceClearanceUncertified` (predicate 2 — the pairs deviation 2
//!   says it meters). Red if any turns into a panic, silent geometry,
//!   or success.
//! - **`DegenerateTorusEscalated` is reachable**: a torus whose
//!   `R − r` margin lands inside the band is reported ESCALATED, not
//!   silently classified — red if the escalation arm is dead code.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use topo::construction::Construct;

use geom::Surface;
use geom::SurfaceKind;
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::blend::BlendError;
use sweep::blend::build::fillet_edges;
use sweep::test_support::sphere_zone_rims::{SPHERE_HI, SPHERE_LO};
use sweep::test_support::{RevolvedBody, keyed, revolved_about_y};
use topo::construction::FaceSurface;
use topo::query::{self, SurfaceKindSet};
use topo::{Body, EdgeKey, ValidationError, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn revolved(verts: Vec<(Point2<f64>, f64)>, rev: Revolution<f64>) -> Body<f64> {
    revolved_about_y(verts, rev, tol())
}

/// The reviewer's bored dome: unit sphere zone from the equator up to
/// `y = 0.8`, bored at `x = 0.3` — annular profile, so the full
/// revolve mints one wall per segment and CLOSED latitude rims. Not
/// the PR's 45° fixture.
fn bored_dome() -> RevolvedBody<f64> {
    let y_hi = 0.8f64;
    let x_hi = (1.0 - y_hi * y_hi).sqrt();
    let th = (y_hi).asin();
    let bulge = (th / 4.0).tan();
    keyed::revolved_about_y(
        vec![
            (Point2::new(0.3, 0.0), 0.0),
            (Point2::new(1.0, 0.0), bulge),
            (Point2::new(x_hi, y_hi), 0.0),
            (Point2::new(0.3, y_hi), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The unbored hemisphere dome: a unit half-ball on its own equator
/// disc, profile touching the axis at both ends.
fn hemisphere() -> Body<f64> {
    let quarter = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    revolved(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), quarter),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
    )
}

/// A sphere zone off the equator — `test_support::sphere_zone` (homed
/// in the #935 fix pass): sphere `R = 2` about the origin, sliced at
/// `y = −0.5` and `y = 1`, bored at `x = bore`. Both rims are
/// plane–sphere circles at NONZERO plane depth, of opposite signs.
fn zone(bore: f64, rev: Revolution<f64>) -> RevolvedBody<f64> {
    keyed::sphere_zone(bore, rev, tol())
}

/// The bored dome's equator in `body` (the dome or a body derived from
/// it): its profile vertex `(1, 0)`, where the unit sphere meets the
/// base plane.
fn bored_dome_equator(dome: &RevolvedBody<f64>, body: &Body<f64>) -> EdgeKey {
    dome.one_edge_rim_in(body, 0, 1)
}

/// The [`zone`] rim at profile vertex `v` ([`SPHERE_LO`] at `y = −0.5`,
/// [`SPHERE_HI`] at `y = 1`), in `body`, the zone or a body derived
/// from it.
fn zone_rim(zone: &RevolvedBody<f64>, body: &Body<f64>, v: usize) -> EdgeKey {
    zone.one_edge_rim_in(body, 0, v)
}

// --- the corner-cut washer integral, derived independently ----------
//
// A convex plane–sphere fillet of radius `r` on a solid of revolution
// (sphere radius `R` about the origin, cutting plane at height `y_p`
// with the material on the side containing more of the sphere) removes
// the volume between the sphere's silhouette `x = √(R² − y²)` and the
// fillet arc `x = x_c + √(r² − (y − y_c)²)`, between the plane and the
// sphere contact height. All pieces are elementary; none of this reads
// the kernel or the PR's derivation.

/// ∫ √(r² − u²) du, the antiderivative (clamped at the endpoints so a
/// half-ulp of rounding on `u = ±r` cannot poison the closed form).
fn arc_int(r: f64, u: f64) -> f64 {
    0.5 * u * (r * r - u * u).max(0.0).sqrt() + 0.5 * r * r * (u / r).clamp(-1.0, 1.0).asin()
}

/// The cut volume for one rim. `sign = +1` for a plane below the
/// material (outward −y), `−1` for a plane above it (outward +y).
fn corner_cut(big_r: f64, r: f64, y_p: f64, sign: f64) -> f64 {
    let y_c = y_p + sign * r;
    let x_c = ((big_r - r).powi(2) - y_c * y_c).sqrt();
    let y_s = y_c * big_r / (big_r - r);
    let (a, b) = if sign > 0.0 { (y_p, y_s) } else { (y_s, y_p) };
    let i_sphere = big_r * big_r * (b - a) - (b.powi(3) - a.powi(3)) / 3.0;
    let i_const = x_c * x_c * (b - a);
    let i_lin = 2.0 * x_c * (arc_int(r, b - y_c) - arc_int(r, a - y_c));
    let i_quad = r * r * (b - a) - ((b - y_c).powi(3) - (a - y_c).powi(3)) / 3.0;
    PI * (i_sphere - (i_const + i_lin + i_quad))
}

/// The unfilleted washer volume between `y_lo` and `y_hi` against a
/// bore of radius `bore`, sphere radius `big_r` about the origin.
fn washer(big_r: f64, bore: f64, y_lo: f64, y_hi: f64) -> f64 {
    PI * (big_r * big_r * (y_hi - y_lo)
        - (y_hi.powi(3) - y_lo.powi(3)) / 3.0
        - bore * bore * (y_hi - y_lo))
}

/// **The bored dome's equator fillets at three radii** and matches the
/// independently derived closed form; every CURVED wall of the source
/// is ring-free (the dumped-body claim deviation 1 rests on, re-verified
/// on a fixture the PR never built), and each plane annulus carries its
/// inner circle as its one ring.
#[test]
fn the_bored_dome_equator_fillets_at_three_radii() {
    for r in [0.05, 0.1, 0.2] {
        let body = bored_dome();
        for (fk, f) in body.faces() {
            let plane = matches!(body.face_surface(fk), Ok(Surface::Plane { .. }));
            assert_eq!(
                f.rings.len(),
                usize::from(plane),
                "a full revolve's curved walls carry no rings, its plane annuli one"
            );
        }
        let rim = bored_dome_equator(&body, &body);
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body.body, tol()),
            &[rim],
            r,
            tol(),
        )
        .unwrap_or_else(|e| panic!("the bored dome fillets at r = {r}, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("tier 3 at r = {r}, got {e:?}"));
        assert_eq!(out.band_faces.len(), 1);
        let props = topo::mass_properties(
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol(),
            topo::test_support::pinned_resolution(tol()),
        )
        .expect("mass properties");
        assert_eq!(
            props.enclosure.volume_pad, 0.0,
            "closed-form faces only at r = {r}"
        );
        let expect = washer(1.0, 0.3, 0.0, 0.8) - corner_cut(1.0, r, 0.0, 1.0);
        assert!(
            (props.enclosure.volume - expect).abs() <= 1e-12 * expect,
            "bored dome r = {r}: got {}, closed form {expect}",
            props.enclosure.volume
        );
    }
}

/// **Both zone rims fillet in SEQUENTIAL calls** — the second call
/// runs on the first call's output, whose sphere wall already carries
/// a band and a shortened seam — and the result matches the closed
/// form with a zero pad.
#[test]
fn both_zone_rims_fillet_sequentially_and_match_the_closed_form() {
    let r = 0.08;
    let body = zone(0.6, Revolution::Full);
    assert_eq!(
        (
            body.vertices().count(),
            body.edges().count(),
            body.faces().count()
        ),
        (4, 6, 4),
        "the zone is four revolution walls, its two plane annuli unslit"
    );
    let first = fillet_edges(
        &sweep::test_support::at_rest(&body.body, tol()),
        &[zone_rim(&body, &body, SPHERE_LO)],
        r,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the bottom rim fillets, got {e:?}"));
    let second = fillet_edges(
        &sweep::test_support::at_rest(&first.body, tol()),
        &[zone_rim(&body, &first.body, SPHERE_HI)],
        r,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the top rim fillets on the filleted body, got {e:?}"));
    validate_geometric(&second.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    assert_eq!(
        (
            second.body.vertices().count(),
            second.body.edges().count(),
            second.body.faces().count()
        ),
        (6, 10, 6),
        "each annulus band adds one vertex, two edges, one face"
    );
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&second.body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(props.enclosure.volume_pad, 0.0);
    let expect =
        washer(2.0, 0.6, -0.5, 1.0) - corner_cut(2.0, r, -0.5, 1.0) - corner_cut(2.0, r, 1.0, -1.0);
    assert!(
        (props.enclosure.volume - expect).abs() <= 1e-12 * expect,
        "zone: got {}, closed form {expect}",
        props.enclosure.volume
    );
}

/// **Both zone rims in ONE call BUILD, and the result IS the
/// sequential composition** — to the bit, in both sequential orders —
/// and therefore the closed form the sequential row verifies.
///
/// AMENDED TWICE, each time deliberately. The reviewer wrote this row
/// against the mid-carve stale-seam death (`UnsupportedChain`, "a
/// trimline does not cross its support's seam meridian inside its
/// span" — a statement about geometry raised by staleness the geometry
/// did not have); the #932 fix pass re-pointed it at the upfront
/// `shared_support_gate` refusal. #935 (BLEND-2) now serves the
/// request: the carve re-reads each later rim's crossing seam KEYS
/// against the partially-carved body immediately before that rim's own
/// phase — identity only; every decision stays in the plan, resolved
/// against the source — so the one-call pair carves both bands.
/// `blend_tworims.rs` carries the widened door's own rows (seam-split
/// pairs, chained sharing, naming totality, the colliding-band
/// boundary).
///
/// Red if the one-call pair goes back to refusing, dies mid-carve, or
/// drifts from the sequential composition by even one bit.
#[test]
fn both_zone_rims_in_one_call_match_the_sequential_composition() {
    let r = 0.08;
    let zone = zone(0.6, Revolution::Full);
    let body = sweep::test_support::finished("body", zone.body.clone(), tol());
    let rims = [
        zone_rim(&zone, &body, SPHERE_LO),
        zone_rim(&zone, &body, SPHERE_HI),
    ];
    let one = fillet_edges(&body, &rims, r, tol())
        .unwrap_or_else(|e| panic!("the one-call shared-wall pair builds (#935), got {e:?}"));
    validate_geometric(&one.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
    assert_eq!(one.band_faces.len(), 2, "one band per rim");
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&one.body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(props.enclosure.volume_pad, 0.0);

    let seq = |first: usize, second: usize| {
        let a = fillet_edges(&body, &[zone_rim(&zone, &body, first)], r, tol())
            .expect("the first sequential call");
        let b = fillet_edges(
            &sweep::test_support::at_rest(&a.body, tol()),
            &[zone_rim(&zone, &a.body, second)],
            r,
            tol(),
        )
        .expect("the second sequential call");
        topo::test_support::pinned_volume(
            "mass properties",
            &topo::test_support::finished("the measured body", topo::Body::clone(&b.body), tol()),
            tol(),
        )
        .volume
    };
    let (v_lo_hi, v_hi_lo) = (seq(SPHERE_LO, SPHERE_HI), seq(SPHERE_HI, SPHERE_LO));
    assert!(
        props.enclosure.volume == v_lo_hi && props.enclosure.volume == v_hi_lo,
        "one call is the sequential composition to the bit, both orders: \
         {:.17e} vs {v_lo_hi:.17e} / {v_hi_lo:.17e}",
        props.enclosure.volume
    );
    let expect =
        washer(2.0, 0.6, -0.5, 1.0) - corner_cut(2.0, r, -0.5, 1.0) - corner_cut(2.0, r, 1.0, -1.0);
    assert!(
        (props.enclosure.volume - expect).abs() <= 1e-12 * expect,
        "one call matches the closed form: got {}, expect {expect}",
        props.enclosure.volume
    );
}

/// **The unbored hemisphere's equator carves as ONE band.** A profile
/// touching the axis mints HALF-walls (two seam azimuths): the equator
/// is two arcs over two half-disc plane supports, which is a rim a
/// chart seam has split rather than a rim of one edge. The annulus door
/// takes it whole — one torus band over both arcs, the walk carrying
/// through the two seam vertices — so an on-axis profile is no longer
/// the boundary of the closed-rim doors.
#[test]
fn the_unbored_hemisphere_equator_carves_as_one_band() {
    let body = hemisphere();
    // The equator's two arcs: the plane–sphere edges of the body, named
    // through the kernel's own unordered adjacency predicate.
    let arcs: Vec<EdgeKey> = query::all_edges(&body)
        .into_iter()
        .filter(|&k| {
            query::edge_adjacent_matches(
                &body,
                k,
                SurfaceKindSet::just(SurfaceKind::Plane),
                SurfaceKindSet::just(SurfaceKind::Sphere),
            )
        })
        .collect();
    assert_eq!(arcs.len(), 1, "the equator is one closed edge");
    assert!(
        arcs.iter().all(|k| {
            let (start, end) = body.edge_vertices(*k).unwrap();
            start == end
        }),
        "a full revolve's rim is a closed edge"
    );
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &arcs,
        0.1,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the hemisphere equator carves whole, got {e:?}"));
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("the filleted hemisphere must be tier-3 valid, got {e:?}"));
    assert_eq!(out.band_faces.len(), 1, "one band over both arcs");
}

/// **Near-limit radii refuse typed.** `s ≤ r` is predicate 3's
/// refusal; an infeasible ball (no spine circle at all) refuses
/// `BallDoesNotFit` on the offsets' room; a trim circle reaching the
/// bore is predicate 2's `FaceClearanceUncertified` — the exact pair family deviation 2
/// says the consumption sweep meters for annulus rims. None of them
/// may panic, succeed, or mint silent geometry.
#[test]
fn near_limit_radii_refuse_typed() {
    // s = √(1 − 2r) = 0.316 < r = 0.45: the spine folds. In verb-level
    // practice predicate 2's conservative screen fires FIRST on the
    // huge setbacks such a radius implies (the battery's own stated
    // ordering); predicate 3 is the backstop. Either is the honest
    // typed refusal.
    let dome = bored_dome();
    let body = sweep::test_support::finished("body", dome.body.clone(), tol());
    let rim = bored_dome_equator(&dome, &body);
    match fillet_edges(&body, &[rim], 0.45, tol()).map_err(|r| r.error) {
        Err(BlendError::SpineIrregular { .. } | BlendError::FaceClearanceUncertified { .. }) => {}
        other => panic!("s < r must refuse typed, got {other:?}"),
    }
    // r = 0.51 > R/2 on a plane through the sphere's centre: no spine
    // circle exists, and the room `R − 2r` says so before any arm reads
    // a root of it.
    match fillet_edges(&body, &[rim], 0.51, tol()).map_err(|r| r.error) {
        Err(BlendError::BallDoesNotFit { margin, radius, .. }) => {
            assert_eq!(margin.predicate, "fillet3_ball_room");
            assert_eq!(margin.sign, geom_core::Sign::Negative);
            let m = margin
                .reading
                .diagnostic_f64_for_error_text()
                .value()
                .expect("an f64 margin");
            assert!(
                (m - (1.0 - 2.0 * 0.51)).abs() < 1e-12,
                "room R − 2r, got {m}"
            );
            assert!((radius - 0.51).abs() < 1e-15);
        }
        other => panic!("an infeasible ball must refuse that it does not fit, got {other:?}"),
    }
    // The narrow-bore zone: at r = 0.35 the bottom trim circle's
    // setback (≈ 0.29) exceeds the ≈ 0.24 gap to the bore rim.
    let narrow_zone = zone(1.7, Revolution::Full);
    let narrow = sweep::test_support::finished("narrow", narrow_zone.body.clone(), tol());
    let bottom = zone_rim(&narrow_zone, &narrow, SPHERE_LO);
    match fillet_edges(&narrow, &[bottom], 0.35, tol()).map_err(|r| r.error) {
        Err(BlendError::FaceClearanceUncertified { .. }) => {}
        other => panic!("a trim circle at the bore must refuse clearance, got {other:?}"),
    }
    // And well inside the same gap it builds and validates.
    let out = fillet_edges(&narrow, &[bottom], 0.15, tol())
        .unwrap_or_else(|e| panic!("r = 0.15 clears the bore, got {e:?}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("tier 3, got {e:?}"));
}

/// **The differential pair on the reviewer's own profile.** The zone
/// revolved partially leaves open plane–sphere arcs; they refuse
/// through the open-chain gates, not through the annulus door.
#[test]
fn the_partial_zone_refuses_through_its_own_gates() {
    let body = zone(0.6, Revolution::Partial(2.0));
    let open_arc = query::all_edges(&body)
        .into_iter()
        .find(|&k| {
            let (start, end) = body.edge_vertices(k).unwrap();
            let closed = start == end;
            !closed
                && query::edge_adjacent_matches(
                    &body,
                    k,
                    SurfaceKindSet::just(SurfaceKind::Plane),
                    SurfaceKindSet::just(SurfaceKind::Sphere),
                )
        })
        .expect("an open plane–sphere arc");
    match fillet_edges(
        &sweep::test_support::at_rest(&body.body, tol()),
        &[open_arc],
        0.08,
        tol(),
    )
    .map_err(|r| r.error)
    {
        Err(BlendError::UnsupportedChain { .. } | BlendError::UnbuiltEnd(_)) => {}
        other => panic!("the open arc refuses through its own gates, got {other:?}"),
    }
}

/// **The `DegenerateTorusEscalated` arm is reachable.** A torus whose
/// `R − r` margin lands INSIDE the decision band cannot be classified
/// at this tolerance; tier 3 must say so (escalate), not silently pick
/// a side. Red if the escalation arm of the new net is dead code.
#[test]
fn a_torus_on_the_ring_convention_boundary_escalates_at_tier_3() {
    let body = bored_dome();
    let rim = bored_dome_equator(&body, &body);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body.body, tol()),
        &[rim],
        0.1,
        tol(),
    )
    .unwrap();
    validate_geometric(&out.body, tol()).expect("tier-3 valid before the plant");
    let band_face = out.band_faces[0];
    let surface = out.body.face_surface(band_face).unwrap().clone();
    let Surface::Torus {
        frame: carrier_frame,
        ring,
        ..
    } = surface
    else {
        panic!("the band is a torus");
    };
    let major_radius = ring.major_radius();
    // Lifts RechartStrandsDescriptions: the in-band torus is what tier 3 must escalate.
    let mut body = out.body.clone().into_body();
    body.set_face_surface_unvouched_for_tests(
        band_face,
        FaceSurface::New {
            surface: Surface::Torus {
                frame: carrier_frame,
                ring: geom::RingTorus::fixture(
                    major_radius,
                    major_radius - tol().eps() * tol().k().sqrt(),
                    geom_core::Tol::witness(),
                ),
            },
            sense: true,
        },
    )
    .unwrap();
    let errors = validate_geometric(&body, tol()).expect_err("the boundary cannot pass");
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, ValidationError::DegenerateTorusEscalated { .. })),
        "R − r in-band must escalate, got {errors:?}"
    );
    assert!(
        !errors
            .iter()
            .any(|e| matches!(e, ValidationError::DegenerateTorus { .. })),
        "an in-band margin must not be silently classified, got {errors:?}"
    );
}
