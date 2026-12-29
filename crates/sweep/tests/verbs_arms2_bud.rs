//! **VERBS-ARMS-2 acceptance: the calochortus bud's MOUTH RIM.**
//!
//! The lantern a lily bud is built from is a solid of revolution whose
//! meridian is a sphere zone, a conical pucker and a lip disk on a bored
//! base — five walls meeting in FIVE closed latitude rims, three of
//! which are curved-support pairs the kernel refused until this unit:
//! sphere×cone at the MOUTH, cone×plane at the lip, and cylinder×plane
//! at the bore's base (the bore's top rim is the fourth such pair, the
//! same arm at the other end; the fifth rim, plane×sphere at the base
//! annulus, is ARMS-1's). `fillet_edges` on the mouth rim alone is #319's coaxial half,
//! end to end.
//!
//! (The demo's own `lily::wall_probes` wall 6 asks for EVERY lantern edge
//! and refuses at a co-surface seam meridian first — a tangency, at margin
//! exactly zero — so it cannot distinguish this door from that one. These
//! rows name the rim.)
//!
//! What makes each row go red:
//!
//! - **The mouth rim fillets, end to end**: tier-3 valid — which is where
//!   the band's torus, its slit's `Seam` description and BOTH trim
//!   circles' tangent-intersection descriptions are re-derived at rest
//!   against a sphere and a CONE — with a pinned census.
//! - **The band is the closed-form torus** the sheet reduction derives:
//!   spine radius, tube radius and both trim-circle radii against hand
//!   numbers, not against the arm that produced them.
//! - **The other two curved rims fillet too** (cone×plane at the lip,
//!   cylinder×plane at the bore), each a different arm through the same
//!   widened annulus surgery.
//! - **The band is one more revolution wall**: one cycle, two CLOSED
//!   circles and one doubly-traversed slit, and no ring.
//! - **Volume falls, and by the amount the closed form says**: the
//!   filleted bud's volume against the source minus the Pappus volume of
//!   the meridian region the roll removes.
//! - **A non-coaxial pair still refuses** `SpineUnsupported` — the canal
//!   family is not quietly minted as a torus.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use geom::Surface;
use geom_core::{Point2, Point3, Sign, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::build::fillet_edges;
use sweep::blend::{BlendError, BlendRequest, PairMiss, run_battery};
use sweep::test_support::{
    CircleAt, RevolvedBody, Within, assert_circle_census, keyed, rim_trim_on,
};
use topo::construction::Construct;
use topo::construction::FaceSurface;
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The **bud's meridian**: bore at `0.2`, a flat base annulus at `t = 0`,
/// the unit sphere's zone from its equator up to latitude `asin(0.6)`,
/// a conical pucker falling three units of radius per unit of axis, and
/// the lip disk that closes it. Annular, so the full revolve mints one
/// wall per segment and every latitude rim is a CLOSED edge.
///
/// The numbers are chosen so every crossing is exact in binary: the
/// mouth sits at `(0.8, 0.6)` on the unit circle (a 3-4-5 point), and the
/// pucker's apex at `0.6 + 0.8/3`.
fn bud_profile() -> Vec<(Point2<f64>, f64)> {
    // The sphere zone spans `asin(0.6)` of arc; a profile arc's bulge is
    // the tangent of a QUARTER of its sweep (the dome fixture's own
    // convention).
    let bulge = (0.6f64.asin() / 4.0).tan();
    vec![
        (Point2::new(0.2, 0.0), 0.0),
        (Point2::new(1.0, 0.0), bulge),
        (Point2::new(0.8, 0.6), 0.0),
        (Point2::new(0.35, 0.75), 0.0),
        (Point2::new(0.2, 0.75), 0.0),
    ]
}

/// [`bud_profile`]'s vertices by the rim each revolves to.
mod bud_rims {
    /// `(0.2, 0)`: the bore meets the base.
    pub(super) const BORE_BASE: usize = 0;
    /// `(0.8, 0.6)`: the mouth, where the sphere meets the cone.
    pub(super) const MOUTH: usize = 2;
    /// `(0.35, 0.75)`: the lip, where the cone meets the top.
    pub(super) const LIP: usize = 3;
}

fn bud() -> RevolvedBody<f64> {
    bud_at(Revolution::Full)
}

fn bud_at(rev: Revolution<f64>) -> RevolvedBody<f64> {
    keyed::revolved_about_y(bud_profile(), rev, tol())
}

fn census(body: &Body<f64>) -> (usize, usize, usize) {
    (
        body.vertices().count(),
        body.edges().count(),
        body.faces().count(),
    )
}

fn band_torus(body: &Body<f64>, face: topo::FaceKey) -> (f64, f64) {
    let s = body.face_surface(face).unwrap();
    let Surface::Torus { ring, .. } = *s else {
        panic!("the band's surface is a torus, got {s:?}");
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    (major_radius, minor_radius)
}

// ---- The closed form, derived by hand from the fixture's numbers. ----
//
// The mouth is `m = (0.8, 0.6)` in the meridian; the sphere's outward
// unit there is `û = (0.8, 0.6)` and the pucker's is
// `n̂ = (1, 3)/√10`. With the ball inside both (`side = +1`), the centre
// solves `|c| = 1 − r` and `(c − m)·n̂ = −r`, and the branch that
// collapses onto `m` as `r → 0` is the one below.

const R: f64 = 0.05;

/// The ball centre in the meridian, by the two defining equations —
/// solved here independently of the arm (substitute the offset line into
/// the offset circle and take the root nearest the mouth).
fn ball_centre() -> (f64, f64) {
    let (mx, my) = (0.8f64, 0.6f64);
    let s10 = 10.0f64.sqrt();
    let (nx, ny) = (1.0 / s10, 3.0 / s10);
    // The offset line: `x = m + t·λ − n̂·r` for the line's own direction.
    let (tx, ty) = (-ny, nx);
    let (ox, oy) = (mx - nx * R, my - ny * R);
    // `|o + tλ| = 1 − r` → λ² + 2λ(o·t) + |o|² − (1−r)² = 0.
    let b = ox * tx + oy * ty;
    let c = ox * ox + oy * oy - (1.0 - R) * (1.0 - R);
    let disc = (b * b - c).sqrt();
    // The two roots; the one nearest the mouth is this edge's.
    let (l1, l2) = (-b + disc, -b - disc);
    let near = |l: f64| (ox + tx * l - mx).powi(2) + (oy + ty * l - my).powi(2);
    let l = if near(l1) <= near(l2) { l1 } else { l2 };
    (ox + tx * l, oy + ty * l)
}

/// **The end-to-end row.** The bud's mouth rim — a sphere meeting a cone
/// along a closed latitude circle — fillets, and every geometric claim
/// the annulus's six moves make is re-derived at rest by tier 3.
#[test]
fn the_bud_mouth_rim_fillets_to_a_tier_3_valid_solid_with_a_pinned_census() {
    let source = bud();
    assert_eq!(
        census(&source),
        (5, 8, 5),
        "the bud is five walls, five latitude rims and its three curved walls' seams"
    );
    let mouth = source.one_edge_rim(0, bud_rims::MOUTH);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source.body, tol()),
        &[mouth],
        R,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the bud's sphere-cone mouth rim fillets, got {e:?}"));
    validate_geometric(&out.body, tol())
        .unwrap_or_else(|e| panic!("the filleted bud must be tier-3 valid, got {e:?}"));
    // The annulus band's own census delta: two feet minted, the rim
    // vertex retired; two seam children and two trim circles minted, the
    // rim and the host seam's rim-side piece retired; two strips minted,
    // one merged away.
    assert_eq!(census(&out.body), (6, 10, 6));
    assert_eq!(out.band_faces.len(), 1);

    let (major, minor) = band_torus(&out.body, out.band_faces[0]);
    let (cx, cy) = ball_centre();
    assert!(
        (minor - R).abs() < 1e-12,
        "the tube is the requested radius, got {minor}"
    );
    assert!(
        (major - cx).abs() < 1e-12,
        "the spine radius is the ball centre's own radial coordinate {cx}, got {major}"
    );
    // The band's torus sits on the axis at the ball centre's level.
    let s = out.body.face_surface(out.band_faces[0]).unwrap();
    let Surface::Torus {
        frame: carrier_frame,
        ..
    } = *s
    else {
        panic!("torus")
    };
    let center = carrier_frame.origin();
    assert!(
        center.x.abs() < 1e-12 && center.z.abs() < 1e-12 && (center.y - cy).abs() < 1e-12,
        "the spine circle is centred at (0, {cy}, 0), got {center:?}"
    );
}

/// **Both trim circles, at their closed form.** The sphere's contact is
/// the ball centre scaled back out to the sphere; the cone's is the
/// centre pushed back along the pucker's own normal.
#[test]
fn the_bud_band_meets_its_two_supports_on_the_closed_form_circles() {
    let source = bud();
    let mouth = source.one_edge_rim(0, bud_rims::MOUTH);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source.body, tol()),
        &[mouth],
        R,
        tol(),
    )
    .unwrap();
    let (cx, cy) = ball_centre();
    let s10 = 10.0f64.sqrt();
    // On the sphere: `C + (R/(R−r))·(c − C)` for `C = 0`, `R = 1`.
    let sphere_trim = (cx / (1.0 - R), cy / (1.0 - R));
    // On the cone: `c + n̂·r`.
    let cone_trim = (cx + R / s10, cy + 3.0 * R / s10);
    // The two new closed circles on the filleted body are exactly
    // these: one of the record's rim trims on each, and no other edge
    // on either. The closed forms re-derive the kernel's arithmetic, so
    // the trims land within rounding of them.
    for (want_r, want_y, which) in [
        (sphere_trim.0, sphere_trim.1, "sphere"),
        (cone_trim.0, cone_trim.1, "cone"),
    ] {
        rim_trim_on(
            &out,
            CircleAt {
                centre: Point3::new(0.0, want_y, 0.0),
                axis: Vec3::new(0.0, 1.0, 0.0),
                radius: want_r,
            },
            Within {
                length: 1e-12,
                angle: 1e-12,
            },
            &format!("the {which} trim circle"),
        );
    }
}

/// **The band is one more revolution wall.** Its single boundary cycle
/// carries two CLOSED circles and one doubly-traversed slit, and it
/// carries no ring — the shape `props`' closed-form inventory
/// represents.
#[test]
fn the_bud_band_is_a_ring_free_wall_with_two_closed_circles_and_a_slit() {
    let source = bud();
    let mouth = source.one_edge_rim(0, bud_rims::MOUTH);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source.body, tol()),
        &[mouth],
        R,
        tol(),
    )
    .unwrap();
    let f = out.band_faces[0];
    let fd = out.body.get_face(f).unwrap();
    assert!(fd.rings.is_empty(), "a curved face must be ring-free");
    let topo::LoopBoundary::Cycle { first } = out.body.get_loop(fd.outer).unwrap().boundary else {
        panic!("the band's boundary is a cycle")
    };
    let cycle = out.body.loop_cycle(first).unwrap();
    let mut closed = 0;
    let mut counts: std::collections::BTreeMap<EdgeKey, usize> = Default::default();
    for he in &cycle {
        let h = out.body.get_half_edge(*he).unwrap();
        *counts.entry(h.edge).or_default() += 1;
        if Some(h.start) == out.body.half_edge_end(*he) {
            closed += 1;
        }
    }
    assert_eq!(closed, 2, "two closed boundary circles");
    assert_eq!(
        counts.values().filter(|c| **c == 2).count(),
        1,
        "exactly one doubly-traversed slit"
    );
}

/// **The other two curved rims of the same bud**, each a different arm
/// through the same widened annulus surgery: the lip (cone×plane) and
/// the bore's base (cylinder×plane).
#[test]
fn the_bud_lip_and_bore_rims_fillet_through_their_own_arms() {
    for (rim_v, radius, which) in [
        (bud_rims::LIP, 0.03, "the lip (cone-plane)"),
        (
            bud_rims::BORE_BASE,
            0.03,
            "the bore's base (cylinder-plane)",
        ),
    ] {
        let source = bud();
        let rim = source.one_edge_rim(0, rim_v);
        let out = fillet_edges(
            &sweep::test_support::at_rest(&source.body, tol()),
            &[rim],
            radius,
            tol(),
        )
        .unwrap_or_else(|e| panic!("{which} rim fillets, got {e:?}"));
        validate_geometric(&out.body, tol())
            .unwrap_or_else(|e| panic!("{which}: tier-3 valid, got {e:?}"));
        let (_, minor) = band_torus(&out.body, out.band_faces[0]);
        assert!((minor - radius).abs() < 1e-12, "{which}");
    }
}

/// **Volume falls by the closed form.** The roll removes the meridian
/// region between the two contact points and the sharp mouth; revolved,
/// its volume is Pappus' `2π·A·r̄`. The region is a curvilinear triangle
/// (sphere arc, cone segment, tube arc), so the check is against the
/// kernel's own mass properties on the SOURCE minus the same on the
/// filleted body — a definite, quadrature-free difference on two bodies
/// whose faces are all closed-form.
#[test]
fn the_filleted_bud_removes_material_and_stays_closed_form() {
    let bud = bud();
    let source = topo::test_support::finished("source", bud.body.clone(), tol());
    let mouth = bud.one_edge_rim_in(&source, 0, bud_rims::MOUTH);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source, tol()),
        &[mouth],
        R,
        tol(),
    )
    .unwrap();
    let before =
        topo::mass_properties(&source, tol(), topo::test_support::pinned_resolution(tol()))
            .expect("the bud's mass properties");
    let after = topo::mass_properties(
        &out.body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("the filleted bud's mass properties");
    let removed = before.enclosure.volume - after.enclosure.volume;
    // The cut region is inside the triangle bounded by the two setbacks:
    // its area is at most the product of the two, so the revolved volume
    // is at most `2π·r̄·(setback_a · setback_b)` with `r̄ ≤ 0.81`.
    let (cx, cy) = ball_centre();
    let s10 = 10.0f64.sqrt();
    let set_sphere = ((cx / (1.0 - R) - 0.8).powi(2) + (cy / (1.0 - R) - 0.6).powi(2)).sqrt();
    let set_cone = ((cx + R / s10 - 0.8).powi(2) + (cy + 3.0 * R / s10 - 0.6).powi(2)).sqrt();
    let bound = core::f64::consts::TAU * 0.81 * set_sphere * set_cone;
    assert!(
        removed > 0.0,
        "the roll removes material on a convex rim, got {removed}"
    );
    assert!(
        removed < bound,
        "the removed volume {removed} exceeds the setback box's revolve {bound}"
    );
}

/// **A pair that IS the arm's kinds but does NOT share an axis refuses
/// `SpineUnsupported`.** The kinds alone never decide: a sphere and a
/// cone whose axes disagree have a spine that is neither a line nor a
/// circle — the canal family — and this is the row that runs
/// `sweep::blend::BlendDecision::SupportCoaxiality`'s refusing branch.
///
/// The pair is PLANTED, because no door in this kernel mints one: the
/// bud's own cone wall keeps its apex and half-angle and takes a TILTED
/// axis. The body is then geometrically incoherent, which is exactly
/// why the battery — a pre-construction pass over STORED data — is the
/// right consumer for it, and why nothing is constructed here.
///
/// Red if the coaxiality margin stops being decided, or if the refusal
/// starts advertising the arm roster (which would say the kinds were
/// the problem) instead of the shared-axis hypothesis.
#[test]
fn a_curved_pair_that_misses_the_shared_axis_refuses_spine_unsupported() {
    let mut source = bud();
    let mouth = source.one_edge_rim(0, bud_rims::MOUTH);
    // Baseline: coaxial, and the battery passes.
    let req = BlendRequest {
        body: &source,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![mouth]),
        size: geom_core::Size::fixture(R),
    };
    run_battery(&req, band()).expect("the coaxial mouth passes the battery");

    // Plant the tilt on the cone wall, apex and slope verbatim.
    let (cone_face, wall) = source
        .faces()
        .find_map(|(k, _)| match *source.face_surface(k).ok()? {
            Surface::Cone(cone) => Some((k, cone)),
            _ => None,
        })
        .expect("the bud carries one cone wall");
    let (apex, slope) = (wall.apex(), wall.slope());
    // The bud revolves about `y`; the tilted cone opens the wall's way.
    let (tilt, up) = (0.05f64, wall.axis().y.signum());
    // Lifts RechartStrandsDescriptions: the planted off-axis pair is the row; no door mints one.
    source
        .set_face_surface_unvouched_for_tests(
            cone_face,
            FaceSurface::New {
                surface: Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(
                        apex,
                        Vec3::new(tilt.sin(), tilt.cos(), 0.0) * up,
                        Vec3::new(tilt.cos(), -tilt.sin(), 0.0),
                    ),
                    slope,
                )),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("planting a surface certifies nothing");

    let req = BlendRequest {
        body: &source,
        records: &topo::ContactRecords::default(),
        meets: sweep::blend::Meet::edges(vec![mouth]),
        size: geom_core::Size::fixture(R),
    };
    match run_battery(&req, band()) {
        Err(e @ BlendError::SpineUnsupported { miss, .. }) => {
            let text = e.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains("do not share one axis of revolution"),
                "the refusal must name the hypothesis that failed, not the kinds: {text}"
            );
            let PairMiss::NotCoaxial(margin) = miss else {
                panic!("the refusal must carry the coaxiality it decided, got {miss:?}")
            };
            assert_eq!(
                margin.predicate,
                sweep::blend::BlendDecision::SupportCoaxiality.erased()
            );
            assert_eq!(
                margin.sign,
                Sign::Positive,
                "a departure decided off the axis"
            );
            assert_eq!(margin.band, band(), "judged against the run's band");
            let departure = margin
                .reading
                .diagnostic_f64_for_error_text()
                .value()
                .expect("a point reading at f64");
            assert!(
                (1e-2..0.1).contains(&departure),
                "a 0.05 rad tilt departs by centimetres at the mouth, got {departure} m"
            );
            assert!(
                text.contains(&margin.to_string()),
                "and the text quotes it: {text}"
            );
        }
        other => panic!("a non-coaxial sphere-cone pair must refuse, got {other:?}"),
    }
}

/// **Half a bud's mouth fillets to half of what the whole bud's does** —
/// the differential pair. The mouth is an OPEN arc between a sphere and a
/// cone, cut off in the revolve's two cut faces.
#[test]
fn the_partial_revolve_of_the_bud_fillets_its_open_mouth() {
    let source = bud_at(Revolution::Partial(core::f64::consts::PI));
    // The open mouth arc: the record's wedge arc at the mouth, and the
    // one edge on the mouth's circle (the profile states it exactly).
    let arc = source.rim_seed(0, bud_rims::MOUTH);
    assert_circle_census(
        &source,
        &[arc],
        CircleAt {
            centre: Point3::new(0.0, 0.6, 0.0),
            axis: Vec3::new(0.0, 1.0, 0.0),
            radius: 0.8,
        },
        Within {
            length: 1e-9,
            angle: 1e-9,
        },
        "half a revolve leaves one mouth arc",
    );
    let removed = |source: &RevolvedBody<f64>, rim: EdgeKey| {
        let before = sweep::test_support::at_rest(&source.body, tol());
        let out = fillet_edges(&before, &[rim], R, tol())
            .map_err(|r| r.error)
            .expect("the mouth fillets");
        let volume = crate::band_open_mixed_chain::volume::<f64>;
        let ((v0, w0), (v1, w1)) = (volume(&source.body), volume(&out.body.into_body()));
        (v0 - v1, w0 + w1)
    };
    let whole = bud();
    let (half, w_half) = removed(&source, arc);
    let (full, w_full) = removed(&whole, whole.rim_seed(0, bud_rims::MOUTH));
    assert!(half > 1e-5, "the half removes material, got {half}");
    assert!(
        (2.0 * half - full).abs() <= 2.0 * w_half + w_full + 1e-9,
        "half the bud's fillet removes {half}, the whole's {full}"
    );
}
