//! M5 S10 acceptance: the face orientation bit (`topo::Face::sense`).
//!
//! S10 landed the ratified fix for PR 9c's contract gap — a face's
//! outward normal is its surface's chart normal negated where `sense`
//! is `false`,
//! rather than the chart normal outright. At S10 every constructor
//! still minted `sense: true`; what the acceptance rows prove is that
//! the outward-normal consumers **actually read the bit**. Since M5
//! S11 the sweep constructors mint the honest bit (`false` on walls
//! whose material lies against the chart normal — concave arc walls
//! and revolve's inward walls), and the S10 `finding_*` rows below
//! flipped to construction rows pinning the fixed behaviour.
//!
//! **Two instruments, and every row says which it used.**
//! `Body::flipped_face_sense_for_tests` inverts ONE face's bit and
//! nothing else; `Body::set_face_sense` is the PUBLIC door, and the
//! rows that use it invert EVERY face of a body at once. Either way
//! the result is deliberately an incoherent body — by the
//! interior-left rule a face's outer loop winds CCW about its
//! *outward* normal, so writing the bit alone puts the two encodings
//! of orientation (the bit and the winding) into disagreement. Each
//! row below picks a consumer and asks whether it noticed.
//!
//! **Tolerance shape.** These rows are STRUCTURAL, in the sense of the
//! `PartialSphereFace` precedent (M5 PR 9c): the sense is a `bool`
//! selecting a negation, never a decided quantity, so the
//! discriminations are exact arithmetic sign changes and typed
//! refusals. Where a row needs a numeric comparison it is against an
//! ANALYTIC constant with a generous absolute slack, not against a
//! band. That is not the same as "nothing here is ε-coupled": this
//! corpus contains bodies whose walls are RATIONAL, and on those the
//! fixed quadrature schedule honestly runs out of budget at a tight ε.
//! A row over such a body states its claim over the door's whole
//! OUTCOME — a refusal is as much an output as a number is — rather
//! than over a volume that may not exist at every point of the matrix.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::pellet;
use crate::revolve_common;
use sweep::ExtrudeSide;
use topo::construction::Construct;

use core::f64::consts::{FRAC_PI_8, PI};
use profile::RawLoop;

use geom::Surface;
use geom_core::Tol;
use geom_core::{Band, Point2, Point3};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use revolve_common::{axis_y, validated};
use sweep::test_support::finished;
use sweep::{Extrusion, Revolution, extrude, revolve};
use topo::boolean::point_in_solid;
use topo::{Body, FaceKey};

/// The unit ball centred at the origin, cut into two half-sphere lunes
/// on ONE sphere surface, each **rimless** (bounded by meridians only).
fn ball() -> Body<f64> {
    ball_at(0.0)
}

/// The unit ball centred at `(0, cy, 0)`, revolved from the PR 9c
/// `ball` acceptance's half-disc (a unit semicircle closed by its
/// on-axis diameter), then split along the meridian opposite its wrap
/// edge into two lunes: the revolve's one face reads the whole sphere,
/// whose vector area vanishes, so only a band short of the whole sphere
/// separates the sense's flux term from the winding-derived one.
/// `cy ≠ 0` is what the anchored-versus-vector-area row needs: it makes
/// the `c·A⃗` terms nonzero.
fn ball_at(cy: f64) -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, cy - 1.0), 1.0),
        (Point2::new(0.0, cy + 1.0), 0.0),
    ]);
    let mut ball = revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body();
    crate::seam_region_common::two_lunes(&mut ball, Tol::witness());
    ball
}

/// The first face of `body` in arena order.
fn first_face(body: &Body<f64>) -> FaceKey {
    body.faces().next().unwrap().0
}

// =====================================================================
// Row: the props sign flip (the rimless sphere band).
// =====================================================================

/// What each face's own arm measures of `body`, summed: the volume
/// (`Σ flux / 3`) and the surface area, read face by face
/// (`topo::props::face_flux_terms`). A body with one sphere band flipped
/// is refused whole at the door, as a seam region whose members' bits
/// disagree; these rows pin how the band's own arm reads its bit.
fn per_face(body: &topo::Body<f64>) -> (f64, f64) {
    let terms = topo::props::face_flux_terms(
        body,
        Tol::witness(),
        topo::test_support::pinned_len(Tol::witness()),
    )
    .unwrap();
    let flux: f64 = terms.iter().map(|t| t.1).sum();
    let area: f64 = terms.iter().map(|t| t.2).sum();
    (flux / 3.0, area)
}

/// The door refuses a ball with one band flipped: the two bands' seam
/// region's bits disagree, a lamina tier 3 names at check 4.
fn refused_at_the_door(body: &topo::Body<f64>) {
    // Raw door: the measured body is a lamina (a flipped band), which tier 3 refuses (LaminaWedge).
    let door = topo::test_support::measure_unvalidated(
        body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    );
    assert!(
        matches!(
            door,
            Err(topo::MassPropsError::Face {
                source: geom_brep::props::PropsError::SeamRegionSensesDisagree,
                ..
            })
        ),
        "the door refuses one flipped band as a lamina: {door:?}"
    );
}

/// **Acceptance row (props).** The unit ball's two lunes are the
/// one face population in the kernel whose flux sign the BOUNDARY does
/// not encode: a rimless band has no rim to recover `s_f` from, and
/// its two meridians are traversed identically whichever side is
/// material. `props/curved.rs` used to hardcode `s_f = +1` there,
/// justified by "M2 sweeps emit single outward shells only". S10 makes
/// an inward band representable, so the hardcode became
/// the face's `sense` bit — and this row is what proves it is read.
///
/// With both bands outward the ball meters `4π/3`. Flip ONE band's
/// sense and that band's anchored term changes sign; since the sphere
/// is centred on the origin the `c·A⃗` terms vanish and the two bands'
/// contributions are equal and opposite, so the metered volume
/// collapses to zero. If the bit were ignored the volume would not
/// move at all — the discrimination is total, not marginal.
#[test]
fn props_flux_flips_with_the_rimless_band_sense() {
    let b = topo::test_support::finished("b", ball(), Tol::witness());
    let honest = topo::mass_properties(
        &b,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    assert!(
        (honest.enclosure.volume - 4.0 * PI / 3.0).abs() < 1e-9,
        "the unit ball meters 4π/3, got {}",
        honest.enclosure.volume
    );

    let flipped = b
        .flipped_face_sense_for_tests(first_face(&b), geom_core::Tol::witness())
        .unwrap();
    refused_at_the_door(&flipped);
    let (volume, area) = per_face(&flipped);
    assert!(
        volume.abs() < 1e-9,
        "flipping one band's sense must negate its flux (the two halves \
         then cancel); got {volume} — props is still ignoring Face::sense"
    );
    // The surface area is a norm and must NOT move: it is
    // sense-invariant, and a consumer that flipped it too would be
    // double-counting.
    assert!(
        (area - honest.enclosure.surface_area).abs() < 1e-9,
        "surface area is orientation-free and must not follow the bit"
    );
}

/// **Adopted review row (charter B): the double-count blind spot.**
///
/// The row above uses an ORIGIN-CENTRED ball, where every anchored
/// term is `c·A⃗ = 0` identically. That makes it blind to the one
/// mistake this unit's discipline exists to prevent: it cannot
/// distinguish a correct SINGLE application of the sense from a
/// double-count that also negates the winding-derived vector-area
/// term, because both give zero.
///
/// An OFF-CENTRE ball separates them. Under the correct discipline the
/// flip touches only the rimless band's `s_f`, so the two bands'
/// anchored halves still cancel and the `c·A⃗` terms — untouched,
/// winding-derived, and summing to zero over a closed shell — leave
/// the total at zero. If the sense were ALSO applied to the vector
/// area, `2·c·A⃗_band ≠ 0` would survive. Zero here is therefore
/// evidence of single application, not merely of symmetry.
#[test]
fn offcentre_flipped_ball_still_cancels() {
    let b = topo::test_support::finished("b", ball_at(5.0), Tol::witness());
    let honest = topo::mass_properties(
        &b,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    assert!(
        (honest.enclosure.volume - 4.0 * PI / 3.0).abs() < 1e-9,
        "the off-centre unit ball still meters 4π/3, got {}",
        honest.enclosure.volume
    );

    let flipped = b
        .flipped_face_sense_for_tests(first_face(&b), geom_core::Tol::witness())
        .unwrap();
    refused_at_the_door(&flipped);
    let (volume, _) = per_face(&flipped);
    assert!(
        volume.abs() < 1e-9,
        "off-centre flipped ball must STILL meter zero (anchored halves \
         cancel; the A⃗ terms are winding-derived and close). Got {volume} — \
         a nonzero here means the sense is ALSO reaching a winding-derived \
         term: the double-count this unit's discipline forbids"
    );
}

/// **Adopted review row (charter E): wrong-but-NONZERO.**
///
/// Both ball rows land on zero, which is a suspiciously tidy answer —
/// a consumer that returned zero for some unrelated reason would pass
/// them. This row removes that escape: a disjoint assembly of the ball
/// and a cuboid, built through the PUBLIC `union`. Flipping one band
/// kills exactly the ball's `4π/3` and leaves the cuboid's `6` standing,
/// so the sense's effect is read off as a specific wrong number rather
/// than as an absence.
#[test]
fn assembly_flip_is_wrong_but_nonzero() {
    let ball = ball_at(0.0);
    let lp = <ProfileLoop<f64> as RawLoop<f64>>::polygon([
        Point2::new(5.0, 0.0),
        Point2::new(6.0, 0.0),
        Point2::new(6.0, 2.0),
        Point2::new(5.0, 2.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let cuboid = extrude(
        &vp,
        Extrusion::Distance {
            depth: 3.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    let ball = finished("the ball", ball, Tol::witness());
    let cuboid = finished("the cuboid", cuboid, Tol::witness());
    let r = topo::boolean::union(&ball, &cuboid, Tol::witness()).unwrap();
    let body = &r.body().expect("a disjoint assembly is a body").body;
    let honest = topo::mass_properties(
        body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .unwrap();
    assert!(
        (honest.enclosure.volume - (4.0 * PI / 3.0 + 6.0)).abs() < 1e-9,
        "the assembly meters ball + cuboid, got {}",
        honest.enclosure.volume
    );

    let band_face = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .map(|(k, _)| k)
        .expect("the assembly keeps the ball's sphere bands");
    let flipped = body
        .flipped_face_sense_for_tests(band_face, geom_core::Tol::witness())
        .unwrap();
    refused_at_the_door(&flipped);
    let (volume, _) = per_face(&flipped);
    assert!(
        (volume - 6.0).abs() < 1e-9,
        "wrong-but-nonzero: the bands cancel and the cuboid stands, so \
         the flip must meter exactly 6; got {volume}"
    );
}

/// **Adopted review row (charter E): the tier-3 refusal is SURGICAL.**
///
/// Row 1 asserts that check 6 fires. That is weaker than it looks: a
/// refusal that also threw incidental errors at every other face would
/// still satisfy it, and would mean the gate is detecting collateral
/// damage rather than the winding-vs-sense disagreement itself. This
/// row flips EVERY face of a cuboid in turn and requires that the
/// error set is non-empty and contains nothing but `LoopRoleInverted`
/// naming that exact face.
#[test]
fn tier_three_refusal_is_surgical() {
    let lp = <ProfileLoop<f64> as RawLoop<f64>>::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(0.0, 1.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let body = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
    .body;
    assert_eq!(
        topo::validate::validate_geometric(&body, Tol::witness()),
        Ok(())
    );
    for (face, _) in body.faces() {
        let flipped = body
            .flipped_face_sense_for_tests(face, geom_core::Tol::witness())
            .unwrap();
        let errs = topo::validate::validate_geometric(&flipped, Tol::witness()).unwrap_err();
        assert!(!errs.is_empty(), "face {face:?}: the flip must be refused");
        assert!(
            errs.iter().all(|e| matches!(
                e,
                topo::ValidationError::LoopRoleInverted { face: f, .. } if *f == face
            )),
            "face {face:?}: incidental errors leaked: {errs:?}"
        );
    }
}

// =====================================================================
// Construction rows (M5 S11): concave sweep walls mint sense: false.
// These began life as S10 `finding_*` rows pinning the pre-S11 defect
// (concave walls stamped `true`, the cylinder door misreporting the
// notch, `union` silently swallowing a disjoint pellet); S11 taught
// extrude the exact turn-sign criterion and the rows flipped to pin
// the CORRECT behaviour, per the S9 finding→construction pattern.
// =====================================================================

/// The mixed convex/concave extrusion of `review_m2_pr4`'s assignment
/// 5: a square whose bottom edge is a CONVEX arc and whose top edge is
/// a CONCAVE one (bowing into the region).
fn mixed_turn_arcs() -> sweep::Extruded<f64> {
    let b = FRAC_PI_8.tan();
    // Leaving bulges: the bottom arc bows out (+b), the top one bows
    // into the region (-b); the two sides are straight.
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), b),
        (Point2::new(2.0, 0.0), 0.0),
        (Point2::new(2.0, 1.5), -b),
        (Point2::new(0.0, 1.5), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .unwrap()
}

/// **Construction row (M5 S11, flipped from S10's finding).**
///
/// `extrude` mints a cylinder wall for every arc segment, and the
/// cylinder's chart normal is unconditionally the **radially outward**
/// radial. For a CONCAVE arc the material lies OUTSIDE that cylinder,
/// so the face's outward normal is radially INWARD: the honest sense
/// is `false`, decided from the profile's stored turn sign against
/// the loop's canonical winding (S11 — never a numeric derivation).
///
/// This row pins the two halves of the fix:
///
/// 1. **Structure**: the concave wall (material outside its carrier,
///    `|interior probe − axis| > radius`) carries `sense: false`;
///    every other wall of the fixture keeps `true`.
/// 2. **Consequence**: `point_in_solid` — whose cylinder door reads
///    the chart normal with `sense` folded in as outward — now reports `Out`
///    throughout the notch the concave arc cuts. At `x = 1` the true
///    boundary is `y = 2.5 − √2 ≈ 1.0858`; before S11 the door did
///    not turn over until `y ≈ 1.5`.
#[test]
fn fixed_concave_arc_wall_sense_is_false() {
    let t = mixed_turn_arcs();
    // (1) The concave wall's material is OUTSIDE its cylinder, and
    // exactly that wall carries the reversed bit.
    let mut saw_concave = false;
    for &fk in &t.side_faces()[0] {
        let sk = t.body.get_face(fk).unwrap().surface;
        let Surface::Cylinder { frame, radius, .. } = *t.body.get_surface(sk).unwrap() else {
            // Planar walls stay `true` (Newell-outward by
            // construction).
            assert_eq!(
                t.body.get_face(fk).unwrap().sense,
                geom_brep::FaceSense::ALONG
            );
            continue;
        };
        let origin = frame.origin();
        // The region's interior probe, in the sketch plane.
        let d = Point2::new(1.0, 0.75) - Point2::new(origin.x, origin.y);
        if d.norm() > radius.get() {
            saw_concave = true;
            assert!(
                t.body.get_face(fk).unwrap().sense == geom_brep::FaceSense::AGAINST,
                "the concave wall's material lies against the chart \
                 normal: S11 mints sense: false here"
            );
        } else {
            assert!(
                t.body.get_face(fk).unwrap().sense == geom_brep::FaceSense::ALONG,
                "the convex wall keeps sense: true"
            );
        }
    }
    assert!(saw_concave, "the fixture must contain a concave arc wall");

    // (2) The consequence: point_in_solid is honest in the notch.
    let band = Band::linear(Tol::witness()).unwrap();
    let truth_hi = 2.5 - 2.0_f64.sqrt(); // ≈ 1.0858
    let inside = point_in_solid(&t.body, Point3::new(1.0, 0.5, 0.5), band, Tol::witness()).unwrap();
    assert_eq!(inside, topo::boolean::SolidContainment::In);
    for y in [1.2_f64, 1.3, 1.4] {
        assert!(y > truth_hi, "these probes are OUTSIDE the solid");
        assert_eq!(
            point_in_solid(&t.body, Point3::new(1.0, y, 0.5), band, Tol::witness()).unwrap(),
            topo::boolean::SolidContainment::Out,
            "the cylinder door reads the sense-signed radial as \
             outward, so the concave notch reads as void (S11)"
        );
    }
    // And still In just below the true arc boundary.
    assert_eq!(
        point_in_solid(
            &t.body,
            Point3::new(1.0, truth_hi - 0.05, 0.5),
            band,
            Tol::witness()
        )
        .unwrap(),
        topo::boolean::SolidContainment::In,
        "the fix must not overshoot: just inside the arc is material"
    );
}

/// **Construction row (M5 S11, e2e half — flipped from S10's
/// finding, per its own flip instruction).**
///
/// `union(notched, pellet)` on two DISJOINT solids has no surface
/// intersections, so the operation falls back to mutual containment
/// to decide the arrangement — and it asks `point_in_solid`. Before
/// S11 the concave wall's `sense: true` made the door answer `In` for
/// the pellet's points, so the PUBLIC `union` shipped a well-formed,
/// tier-3-valid body that was silently **missing a solid** (volume
/// `3.000` instead of `3.008`, one shell instead of two). With the
/// honest bit the pellet survives as its own shell and the volumes
/// add exactly.
#[test]
fn fixed_union_keeps_a_pellet_in_a_concave_notch() {
    let a = finished(
        "the mixed-turn revolve",
        mixed_turn_arcs().body,
        Tol::witness(),
    );
    let b = finished("the pellet", pellet::<f64>(), Tol::witness());
    let vol_a = topo::test_support::pinned_volume("the measured body", &a, Tol::witness()).volume;
    let vol_b = topo::test_support::pinned_volume("the measured body", &b, Tol::witness()).volume;
    assert!(
        (vol_b - 0.008).abs() < 1e-12,
        "the pellet meters 0.008, got {vol_b}"
    );

    let r = topo::boolean::union(&a, &b, Tol::witness()).unwrap();
    let out = r.body().expect("union of two non-empty solids");
    let vol =
        topo::test_support::pinned_volume("the measured body", &out.body, Tol::witness()).volume;
    let shells = out.body.shells().count();

    assert!(
        (vol - (vol_a + vol_b)).abs() < 1e-9,
        "the disjoint union must keep both solids: expected \
         {} (= {vol_a} + {vol_b}), got {vol}",
        vol_a + vol_b
    );
    assert_eq!(
        shells, 2,
        "two disjoint solids union into two shells; the pre-S11 door \
         swallowed the pellet into one"
    );
}

// =====================================================================
// What the sense bit means on an arc-capped loft, and where tier 3
// reads it.
//
// Inverting EVERY face's sense on the three-station arc loft is refused
// at its two planar caps, exactly as on the square loft: check 6's
// planar arm winds a loop of `Line`, `Circle` and `Ellipse` carriers
// exactly (the chord polygon plus each arc's conic segment), so an arc
// cap is as falsifiable as a polygonal one. The spline walls are refused
// too, by check 6's reading of each wall's chart area, and a planar loop
// riding a NURBS or spiric carrier stays outside the planar arm; the rows
// below pin both arms' refusals, and the ellipse-bounded face's.
//
// They live here and not in `topo`'s `tier3_tests` because the bodies
// are `sweep` output: `topo` cannot reach the constructors that build
// them, and a hand-assembled stand-in would pin a fixture rather than
// the verbs' own bodies.
//
// The two lofts are the crate's shared `arc_prism` and `square_prism`
// (`common`), which differ in the bulge, the station count and the
// v-degree; the arc carrier alone decided the verdict under the
// line-only arm (the 2×2 in
// `work/atrest/sense-inversion-is-invisible-to-tier-3-on-arc-capped-lofts.md`).
// =====================================================================

/// Every face's sense inverted, through the PUBLIC door
/// [`topo::Body::set_face_sense`] — not the `_for_tests` hand-flip.
fn sense_inverted_everywhere(body: &Body<f64>) -> Body<f64> {
    let mut out = body.clone();
    let flips: Vec<(FaceKey, geom_brep::FaceSense)> =
        out.faces().map(|(k, f)| (k, f.sense)).collect();
    for (k, sense) in flips {
        out.set_face_sense(k, !sense).expect("the face is live");
    }
    out
}

/// `face`'s sense alone inverted, through the same public door.
fn sense_inverted_at(body: &Body<f64>, face: FaceKey) -> Body<f64> {
    let mut out = body.clone();
    let sense = out.get_face(face).expect("the face is live").sense;
    out.set_face_sense(face, !sense).expect("the face is live");
    out
}

/// The certified carriers of `l`'s cycle, in cycle order; empty for a
/// loop that is not a `Cycle`.
fn loop_carriers(body: &Body<f64>, l: topo::LoopKey) -> Vec<geom::Curve3<f64>> {
    let Some(topo::entity::LoopBoundary::Cycle { first }) = body.get_loop(l).map(|ld| ld.boundary)
    else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .expect("a live cycle closes")
        .iter()
        .map(|&he| {
            body.get_half_edge(he)
                .and_then(|hd| body.get_edge(hd.edge))
                .and_then(|e| body.get_curve_geom(e.curve))
                .and_then(topo::null::CurveGeom::certified)
                .expect("every edge of an at-rest body carries a certified curve")
                .carrier()
                .clone()
        })
        .collect()
}

/// **The (face, loop) pairs check 6's PLANAR arm examines** on `body`,
/// re-derived here from the same stored data the arm reads, in the
/// arm's order:
///
/// - the face's surface is a `Plane` (the arm `continue`s on every
///   other kind);
/// - the loop is the outer loop OR one of `face.rings`;
/// - the loop's boundary is a `Cycle` (an empty ring bounds no area and
///   is NOT examined);
/// - every certified carrier on the cycle is a `Line`, a `Circle`, an
///   `Ellipse` or a NURBS (a plane wall's seam with a net beside it) — a
///   spiric carrier puts the loop outside.
///
/// A `(face, loop)` PAIR and not a face, because `LoopRoleInverted`
/// names both and a face can refuse once per loop.
fn planar_arm_reaches(body: &Body<f64>) -> Vec<(FaceKey, topo::LoopKey)> {
    let mut out = Vec::new();
    for (fk, _) in body.faces() {
        if !matches!(body.face_surface(fk), Ok(Surface::Plane { .. })) {
            continue;
        }
        for (l, _, _) in body.face(fk).expect("a live face").loops() {
            let carriers = loop_carriers(body, l);
            if !carriers.is_empty()
                && carriers.iter().all(|c| {
                    matches!(
                        c,
                        geom::Curve3::Line(_)
                            | geom::Curve3::Circle(..)
                            | geom::Curve3::Ellipse(..)
                            | geom::Curve3::Nurbs(_)
                    )
                })
            {
                out.push((fk, l));
            }
        }
    }
    out.sort();
    out
}

/// Whether any loop of `pairs` carries a `Circle` — the premise that
/// makes a row over them a row about ARC-bearing loops.
fn some_loop_rides_an_arc(body: &Body<f64>, pairs: &[(FaceKey, topo::LoopKey)]) -> bool {
    pairs.iter().any(|&(_, l)| {
        loop_carriers(body, l)
            .iter()
            .any(|c| matches!(c, geom::Curve3::Circle(..)))
    })
}

/// The `(face, loop)` pairs of `LoopRoleInverted` in `errs`, sorted;
/// panics on any other refusal, naming it.
fn role_inversions(errs: &[topo::ValidationError]) -> Vec<(FaceKey, topo::LoopKey)> {
    let (pairs, walls) = sense_inversions(errs);
    assert!(
        walls.is_empty(),
        "only check 6's planar arm should speak here; got {errs:?}"
    );
    pairs
}

/// Check 6's two refusals in `errs`, each sorted: the `(face, loop)`
/// pairs of `LoopRoleInverted` and the faces of `CurvedSenseInverted`;
/// panics on any other refusal, naming it.
fn sense_inversions(
    errs: &[topo::ValidationError],
) -> (Vec<(FaceKey, topo::LoopKey)>, Vec<FaceKey>) {
    let (mut pairs, mut walls) = (Vec::new(), Vec::new());
    for e in errs {
        match e {
            topo::ValidationError::LoopRoleInverted { face, r#loop } => {
                pairs.push((*face, *r#loop))
            }
            topo::ValidationError::CurvedSenseInverted { face } => walls.push(*face),
            other => panic!("only check 6 should speak here; got {other:?}"),
        }
    }
    pairs.sort();
    walls.sort();
    (pairs, walls)
}

/// The NURBS walls of `body`, sorted.
fn spline_walls(body: &Body<f64>) -> Vec<FaceKey> {
    let mut walls: Vec<FaceKey> = body
        .faces()
        .filter(|(k, _)| matches!(body.face_surface(*k), Ok(Surface::Nurbs(_))))
        .map(|(k, _)| k)
        .collect();
    walls.sort();
    walls
}

/// **A whole-body inversion refuses at every face, the planar caps arcs
/// included.** On the square prism and the arc prism alike, the refusal
/// set is check 6's and nothing else: `LoopRoleInverted` at exactly the
/// `(face, loop)` pairs its planar arm examines — the two caps, and the
/// arc prism's three flat walls — and `CurvedSenseInverted` at each spline
/// wall, read off its loops' signed area in its chart: the square prism's
/// four, held as nets, and the arc prism's one, which is rational. The arc
/// prism's cap loops carry a `Circle`, so the caps' verdict is the
/// arc-exact winding's.
///
/// **How it goes red.** An arm that went back to skipping arc-bearing
/// loops, or spline walls, leaves a face of the inverted body unrefused.
/// A loft that stopped minting an arc carrier for a bulged segment fails
/// the arc premise. The runtime values are the error vectors from
/// `validate_geometric` and the stored carrier discriminants.
#[test]
fn a_whole_body_sense_inversion_refuses_at_every_cap_and_wall() {
    let tol = Tol::witness();
    for (name, body, planes) in [
        ("square prism", crate::common::square_prism(), 2),
        ("arc prism", crate::common::arc_prism(), 5),
    ] {
        assert!(
            topo::validate_geometric(&body, tol).is_ok(),
            "the {name} is honest at rest"
        );
        let examined = planar_arm_reaches(&body);
        assert_eq!(
            examined.len(),
            planes,
            "check 6's planar arm examines the {name}'s caps and plane walls; got {examined:?}"
        );
        let errs = topo::validate_geometric(&sense_inverted_everywhere(&body), tol)
            .expect_err("a whole-body inversion is refused");
        assert_eq!(
            sense_inversions(&errs),
            (examined, spline_walls(&body)),
            "every (face, loop) the planar arm examines on the {name} refuses under a \
             whole-body inversion, and every spline wall, and nothing else does"
        );
    }
    let arc = crate::common::arc_prism();
    assert!(
        some_loop_rides_an_arc(&arc, &planar_arm_reaches(&arc)),
        "the arc prism's caps carry a `Circle` — the premise of the arc half"
    );
}

/// **An inverted arc-bounded planar face refuses by name.** One cap of
/// the arc prism has its bit inverted through the public door; the
/// refusal is exactly `LoopRoleInverted` naming THAT face and ITS outer
/// loop — the loop of three lines and one arc.
///
/// **How it goes red.** An arm that skips arc-bearing loops leaves the
/// body `Ok`; one that mis-signed the arc's segment term would still
/// see the three-line chord polygon's sign here (the quarter-circle's
/// bulge is small beside the square), so the SIGN of the bulge is
/// pinned by the ring row below, where the chord term is zero. The
/// runtime value is the error vector.
#[test]
fn an_inverted_arc_bounded_planar_cap_refuses_naming_its_face_and_loop() {
    let tol = Tol::witness();
    let arc = crate::common::arc_prism();
    let caps = planar_arm_reaches(&arc);
    assert!(some_loop_rides_an_arc(&arc, &caps), "the caps carry arcs");
    for &(face, l) in &caps {
        assert_eq!(
            arc.get_face(face).map(|f| f.outer),
            Some(l),
            "a cap's loop is outer"
        );
        let errs = topo::validate_geometric(&sense_inverted_at(&arc, face), tol)
            .expect_err("an arc cap whose bit disagrees with its winding is refused");
        assert_eq!(
            role_inversions(&errs),
            vec![(face, l)],
            "the refusal names the inverted cap and its outer loop, and nothing else"
        );
    }
}

/// The extruded washer: a unit-radius disc with a concentric hole of
/// radius ½, each loop a full circle of two semicircular arcs, extruded
/// one unit. Both planar caps carry an outer loop and a ring of
/// `Circle` carriers only, so every chord polygon is a DIGON: its
/// Newell term is zero and the winding is the arcs' segment terms alone.
fn washer() -> Body<f64> {
    let circle = |r: f64| {
        bulge_loop(vec![
            (Point2::new(-r, 0.0), 1.0),
            (Point2::new(r, 0.0), 1.0),
        ])
    };
    let prof = Profile::new(SketchPlane::xy(), vec![circle(1.0), circle(0.5)])
        .validate(Tol::witness())
        .expect("the washer profile validates");
    extrude(
        &prof,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the washer extrudes")
    .body
    .into_body()
}

/// **A ring carrying an arc refuses too.** Each cap of the extruded
/// washer has its bit inverted in turn; the refusal names that face
/// twice — its outer loop AND its ring — and nothing else. Every loop
/// here is a digon of two semicircles, so the chord term is zero and
/// the verdict is the arcs' segment terms alone: an arm that dropped
/// the bulge would see `Zero` and exempt both loops, and one that
/// applied it with the wrong sign would refuse the HONEST washer.
///
/// **How it goes red.** An arm that skips arc-bearing loops, or one
/// that drops the segment term, leaves the inverted cap `Ok`; a
/// mis-signed segment term refuses the honest body in the first
/// assertion. The runtime values are the error vectors.
#[test]
fn an_inverted_cap_refuses_at_its_arc_ring_as_well_as_its_outline() {
    let tol = Tol::witness();
    let body = washer();
    assert!(
        topo::validate_geometric(&body, tol).is_ok(),
        "the washer is honest at rest"
    );
    let examined = planar_arm_reaches(&body);
    let caps: Vec<FaceKey> = body
        .faces()
        .filter(|(_, f)| !f.rings.is_empty())
        .map(|(k, _)| k)
        .collect();
    assert_eq!(caps.len(), 2, "the washer has two ringed caps");
    for face in caps {
        let f = body.get_face(face).expect("the cap is live");
        let mut expected = vec![(face, f.outer), (face, f.rings[0])];
        expected.sort();
        assert!(
            expected.iter().all(|pair| examined.contains(pair)),
            "check 6's planar arm examines both of the cap's loops"
        );
        let errs = topo::validate_geometric(&sense_inverted_at(&body, face), tol)
            .expect_err("a washer cap whose bit disagrees with its winding is refused");
        assert_eq!(
            role_inversions(&errs),
            expected,
            "the refusal names the cap's outline and its arc ring, and nothing else"
        );
    }
}

/// The notched slab: a 0.5 × 0.08 rectangle whose top edge is a
/// CONCAVE arc of radius ½ spanning 60°, dipping to 0.013 above the
/// floor, extruded 0.1. Its caps are narrowly positive — twice their
/// area is `2(w·h − R²(Δ − sin Δ)/2)` with `w·h = 0.04` and a circular
/// segment of 0.0227 — so the arc term's MAGNITUDE decides their sign,
/// not just its sign. `R ≠ 1` and `Δ ≠ π` on purpose: at a unit radius
/// or a semicircle the mutants below are invisible.
fn notched_slab() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(0.5, 0.0), 0.0),
        // Bulge −tan(Δ/4), Δ = 60°: a clockwise arc, bowing INTO the
        // counterclockwise region. Chord 0.5 = 2R sin 30° gives R = ½.
        (Point2::new(0.5, 0.08), -(15f64.to_radians().tan())),
        (Point2::new(0.0, 0.08), 0.0),
    ]);
    let prof = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the notched profile validates");
    extrude(
        &prof,
        Extrusion::Distance {
            depth: 0.1,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the notched slab extrudes")
    .body
    .into_body()
}

/// **The arc term's magnitude is pinned, not only its sign.** The
/// notched slab's caps are wound positive by a margin smaller than the
/// arc term it subtracts, so the HONEST body certifies only if the
/// segment `R²(Δ − sin Δ)` is computed right, and each cap inverted
/// through the public door refuses by name.
///
/// **How it goes red — the mutants it kills.** Twice the honest cap
/// area is 0.0347. Replacing the arc term flips the honest caps
/// negative, so `validate_geometric` on the honest body refuses:
/// dropping `sin Δ` (→ −0.182), dropping `R²` (→ −0.101), `R` for `R²`
/// (→ −0.011), `sin(Δ/2)` for `sin Δ` (→ −0.057), and `sin|Δ|` on the
/// reverse-traversed cap (→ −0.398). What it does NOT kill — the arc
/// term dropped or its sign flipped leaves these caps positive — is
/// the washer row's job, where the chord term is zero. The runtime
/// values are the two error vectors.
#[test]
fn a_narrow_arc_cap_certifies_honest_and_refuses_inverted() {
    let tol = Tol::witness();
    let body = notched_slab();
    assert!(
        topo::validate_geometric(&body, tol).is_ok(),
        "the honest notched slab certifies: its caps' arc-exact winding is positive"
    );
    let caps = planar_arm_reaches(&body)
        .into_iter()
        .filter(|&(_, l)| {
            loop_carriers(&body, l)
                .iter()
                .any(|c| matches!(c, geom::Curve3::Circle(..)))
        })
        .collect::<Vec<_>>();
    assert_eq!(caps.len(), 2, "both caps carry the concave arc");
    for &(face, l) in &caps {
        let errs = topo::validate_geometric(&sense_inverted_at(&body, face), tol)
            .expect_err("an inverted narrow arc cap is refused");
        assert_eq!(role_inversions(&errs), vec![(face, l)]);
    }
}

/// **An inverted ellipse-bounded planar face refuses by name.**
/// `tilted_cut_upper`'s cut face is a plane bounded by one exact
/// `Ellipse`; its bottom cap is bounded by circle arcs. Inverting the
/// bit of either is refused, as exactly one `LoopRoleInverted` naming
/// that face and its outer loop: check 6's planar arm winds an elliptic
/// arc by its exact segment `axis · major·minor · (Δ − sin Δ)`, as it
/// winds a circular one.
///
/// **How it goes red.** An arm narrowed back to `Line` and `Circle`
/// carriers leaves the inverted cut face `Ok`, and the `expect_err`
/// fails; a mis-signed elliptic segment term refuses the honest body in
/// the first assertion. A split that stopped minting an `Ellipse` for
/// the tilted cut fails the carrier premise. The runtime values are the
/// stored carrier discriminants and the validation results.
#[test]
fn an_inverted_ellipse_bounded_planar_face_refuses_by_name() {
    let tol = Tol::witness();
    let body = crate::common::tilted_cut_upper();
    assert!(
        topo::validate_geometric(&body, tol).is_ok(),
        "the tilted cut is honest at rest"
    );
    let planar = |pred: fn(&geom::Curve3<f64>) -> bool| -> Vec<(FaceKey, topo::LoopKey)> {
        body.faces()
            .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Plane { .. })))
            .filter(|(_, f)| loop_carriers(&body, f.outer).iter().any(pred))
            .map(|(k, f)| (k, f.outer))
            .collect()
    };
    let elliptic = planar(|c| matches!(c, geom::Curve3::Ellipse(..)));
    let circular = planar(|c| matches!(c, geom::Curve3::Circle(..)));
    assert_eq!(elliptic.len(), 1, "the tilted cut face rides an `Ellipse`");
    assert_eq!(circular.len(), 1, "the bottom cap rides circle arcs");
    assert!(
        planar_arm_reaches(&body).contains(&elliptic[0]),
        "the ellipse-bounded loop is inside the planar arm"
    );

    for (face, l) in [circular[0], elliptic[0]] {
        let errs = topo::validate_geometric(&sense_inverted_at(&body, face), tol)
            .expect_err("an inverted planar face's winding disagrees with its bit");
        assert_eq!(role_inversions(&errs), vec![(face, l)]);
    }
}

/// **The public door's inversion of an arc loft is refused at rest.**
/// [`sense_inverted_everywhere`] builds the inverted body with
/// [`topo::Body::set_face_sense`] alone, which is `pub` and callable
/// from outside `topo` — this integration test is the witness that the
/// state is reachable through the public API, and tier 3 refuses it at
/// exactly the caps its planar arm examines and at every spline wall, as
/// it does the square control. The refusal SET is asserted, not `is_err`: an `is_err`
/// would still pass the day either body started refusing for an
/// unrelated reason.
///
/// **How it goes red.** Making `set_face_sense` private breaks
/// compilation. An arm that stops catching the inversion on either body
/// fails its refusal-set assertion. The runtime values are the two
/// error vectors and the per-face `sense` bits.
#[test]
fn the_public_sense_door_inversion_of_an_arc_loft_is_refused_at_its_caps_and_walls() {
    let tol = Tol::witness();
    let arc = crate::common::arc_prism();
    let inverted = sense_inverted_everywhere(&arc);
    // Keyed, not positional: the claim is about each face's own bit,
    // and a `zip` over two iterators would rest on the unstated premise
    // that arena order survives `clone`.
    for (k, before) in arc.faces() {
        let after = inverted
            .get_face(k)
            .expect("the clone keeps every face key");
        assert_ne!(before.sense, after.sense, "face {k:?}'s bit is inverted");
    }
    let errs = topo::validate_geometric(&inverted, tol)
        .expect_err("a body built inverted through the public door is refused at rest");
    assert_eq!(
        sense_inversions(&errs),
        (planar_arm_reaches(&arc), spline_walls(&arc))
    );

    let square = crate::common::square_prism();
    let errs = topo::validate_geometric(&sense_inverted_everywhere(&square), tol)
        .expect_err("the same public door on the line-bounded control IS refused");
    assert_eq!(
        sense_inversions(&errs),
        (planar_arm_reaches(&square), spline_walls(&square))
    );
}

/// The C-shape: a counterclockwise region bounded by ONE convex 350°
/// arc of radius 1 (from 1∠5° to 1∠355°), a radial line in to
/// 0.9∠355°, a clockwise polyline through 0.9∠270°, 0.9∠180°, 0.9∠90°
/// to 0.9∠5°, and a radial line out. Twice its true area is +2.87, but
/// its vertex polygon winds CLOCKWISE (−3.41), and so does the polygon
/// of its vertices plus the arc's apex (−3.06): a convex arc makes the
/// inscribed polygon smaller than the region, and a big one flips it.
fn c_shape(dx: f64) -> Vec<ProfileLoop<f64>> {
    let d =
        |deg: f64, r: f64| Point2::new(dx + r * deg.to_radians().cos(), r * deg.to_radians().sin());
    vec![bulge_loop(vec![
        (d(5.0, 1.0), 87.5f64.to_radians().tan()),
        (d(355.0, 1.0), 0.0),
        (d(355.0, 0.9), 0.0),
        (d(270.0, 0.9), 0.0),
        (d(180.0, 0.9), 0.0),
        (d(90.0, 0.9), 0.0),
        (d(5.0, 0.9), 0.0),
    ])]
}

/// The planar faces of `body` as `(face, outer loop, stored plane
/// origin z, stored plane normal z)`.
fn planar_caps(body: &Body<f64>) -> Vec<(FaceKey, topo::LoopKey, f64, f64)> {
    body.faces()
        .filter_map(|(k, f)| match body.face_surface(k) {
            Ok(Surface::Plane { frame, .. }) => {
                let (origin, normal) = (frame.origin(), frame.axis());
                Some((k, f.outer, origin.z, normal.z))
            }
            _ => None,
        })
        .filter(|&(_, l, _, _)| {
            loop_carriers(body, l)
                .iter()
                .any(|c| matches!(c, geom::Curve3::Circle(..)))
        })
        .collect()
}

/// **The C-shape's caps point out of the material, and tier 3
/// certifies them.** Its inscribed polygon winds against the region,
/// so a cap oriented by Newell over the profile's vertices and arc
/// apexes comes out inside out; `extrude` and `loft_body` orient their
/// caps by the region's winding instead (`sweep`'s `cap_plane`). The
/// bottom cap (z = 0) has outward normal `−z`, the top (z = 1) `+z`,
/// and check 6's planar arm, which reaches arc-bearing loops, accepts
/// both bodies.
///
/// **How it goes red.** A cap oriented by its inscribed polygon flips
/// `outward_z`'s sign at both caps, and the body refuses with
/// `LoopRoleInverted` at them. An arm that stopped reaching arc-bearing
/// loops would leave the inverted body certified, which the companion
/// `an_inverted_arc_bounded_planar_cap_refuses_naming_its_face_and_loop`
/// row catches. The runtime values are the stored plane normals and
/// the validation result.
#[test]
fn a_convex_arc_c_shape_extrude_and_loft_caps_point_out_and_certify() {
    let tol = Tol::witness();
    let prof = Profile::new(SketchPlane::xy(), c_shape(0.0))
        .validate(tol)
        .expect("the C-shape is a valid counterclockwise profile");
    let extruded = extrude(
        &prof,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .expect("extrude builds the C-shape")
    .body;
    let lofted = sweep::loft_body::<f64>(
        &[c_shape(0.0), c_shape(0.0)],
        &crate::common::stacked(&[0.0, 1.0], 1.0),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("loft builds the C-shape")
    .body;
    for (verb, body) in [("extrude", extruded), ("loft", lofted)] {
        let caps = planar_caps(&body);
        assert_eq!(caps.len(), 2, "{verb}: two arc-bearing caps");
        for &(face, _, z, nz) in &caps {
            let sense = body.get_face(face).expect("live").sense;
            let outward_z = sense.signed(nz);
            let want = if z < 0.5 { -1.0 } else { 1.0 };
            assert!(
                (outward_z - want).abs() < 1e-12,
                "{verb}: the cap at z = {z} has outward normal z-component {outward_z}, \
                 want {want} (out of the material)"
            );
        }
        if let Err(errs) = topo::validate_geometric(&body, tol) {
            panic!("{verb}: the C-shape body certifies at rest, refused with {errs:?}");
        }
    }
}

/// **The same through a partial revolve.** The C-shape moved three
/// units off the axis (the sketch y axis) and revolved a quarter turn:
/// the rotation carries it toward `−z`, so the start cap (on the sketch
/// plane) faces `+z` and the end cap (in the plane x = 0) faces `−x`,
/// both out of the wedge, and the body certifies.
///
/// **How it goes red.** A wedge cap oriented by its inscribed polygon
/// flips the outward normal's sign at both caps, and tier 3 refuses
/// them with `LoopRoleInverted`. The runtime values are the two stored
/// cap normals and the validation result.
#[test]
fn a_convex_arc_c_shape_partial_revolve_caps_point_out_and_certify() {
    let tol = Tol::witness();
    let body = revolve(
        &validated(c_shape(3.0)),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol,
    )
    .expect("the partial revolve builds the C-shape")
    .body;
    let mut outward: Vec<[f64; 3]> = body
        .faces()
        .filter_map(|(fk, f)| match body.face_surface(fk) {
            Ok(Surface::Plane { frame, .. }) => {
                let normal = frame.axis();
                let n = f.sense.signed(normal);
                Some([n.x, n.y, n.z])
            }
            _ => None,
        })
        .collect();
    outward.sort_by(|a, b| a.partial_cmp(b).expect("finite normals"));
    let want = [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    assert_eq!(
        outward.len(),
        2,
        "a partial revolve has two planar wedge caps"
    );
    for (got, want) in outward.iter().zip(&want) {
        assert!(
            got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12),
            "a wedge cap's outward normal is {got:?}, want {want:?} (out of the wedge); \
             all: {outward:?}"
        );
    }
    if let Err(errs) = topo::validate_geometric(&body, tol) {
        panic!("the C-shape wedge certifies at rest, refused with {errs:?}");
    }
}

/// **The C-shape's caps point out whichever way the sweep runs.** An
/// extrusion against the sketch normal reverses the swept chain, and so
/// does a partial revolve through a negative angle: each flips the cap's
/// expected outward normal, so a sign error in either term would mint
/// the caps inside out here and not on the forward rows above.
///
/// **How it goes red.** A dropped `reverse` term leaves the
/// `Against` caps facing into the material (`out` ±1 the wrong way) and
/// tier 3 refuses both bodies with `LoopRoleInverted`. The runtime
/// values are the stored cap normals and the two validation results.
#[test]
fn a_convex_arc_c_shape_caps_point_out_against_the_normal_and_reversed() {
    let tol = Tol::witness();
    let prof = Profile::new(SketchPlane::xy(), c_shape(0.0))
        .validate(tol)
        .expect("the C-shape is a valid counterclockwise profile");
    let body = extrude(
        &prof,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Against,
        },
        tol,
    )
    .expect("extrude builds the C-shape against the normal")
    .body;
    let caps = planar_caps(&body);
    assert_eq!(caps.len(), 2, "two arc-bearing caps");
    for &(face, _, z, nz) in &caps {
        let out = body.get_face(face).expect("live").sense.signed(nz);
        let want = if z < -0.5 { -1.0 } else { 1.0 };
        assert!(
            (out - want).abs() < 1e-12,
            "Against: the cap at z = {z} has outward normal z-component {out}, want {want}"
        );
    }
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "the C-shape extruded against the normal certifies"
    );
    let wedge = revolve(
        &validated(c_shape(3.0)),
        axis_y(),
        Revolution::Partial(-core::f64::consts::FRAC_PI_2),
        tol,
    )
    .expect("the reversed partial revolve builds the C-shape")
    .body;
    assert_eq!(
        topo::validate_geometric(&wedge, tol),
        Ok(()),
        "the C-shape revolved through a negative quarter turn certifies"
    );
}
