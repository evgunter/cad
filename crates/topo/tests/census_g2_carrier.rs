//! **The declared planar pair's world-carrier chart** (census gap 2,
//! #1063; `docs/CENSUS-G2-SPEC.md`).
//!
//! These rows are about the PREDICATE, not the census: they call
//! [`topo::glued_pair_overlap`] directly, so each one can hand Door
//! 1's verdict in and pin what Door 2 does with it. The census-level
//! rows — the flush seat certifying end to end — live with the seat, in
//! `m9_c1_rest_face_rung.rs`.
//!
//! **ε posture.** Two kinds of row here, deliberately separated:
//!
//! - the SEAT rows are exact at every ε the matrix runs (the two
//!   descriptions' shared coordinates are the same `f64` literals, so
//!   the carrier residue is a bit-zero, not a small number);
//! - the CARRIER-TILT rows ride the band ON PURPOSE — the whole content
//!   of `topo::ChartRegionRead::CarrierTilt` is where a residue falls relative to
//!   ε — so their fixtures are built ε-RELATIVE from
//!   [`Tol::witness`]`.eps()`. A fixed literal tilt would pass at one ε
//!   row and contradict at the next, which would be a fact about the
//!   fixture rather than about the predicate.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use topo::construction::Construct;

use geom::Surface;
use geom_core::{Band, Point3, Tol};
use topo::construction::FaceSurface;
use topo::{Body, ChartOverlap, ChartRegionError, FaceKey, glued_pair_overlap};

fn band() -> Band {
    let tol = Tol::witness();
    Band::linear(tol).unwrap()
}

/// The one planar face of `body` whose outward normal points along
/// `sign · ẑ`. Read by NORMAL, never by height: a sheared plate's
/// underside plane has its origin at the face centroid, which is not
/// on the contact line.
fn z_face(body: &Body<f64>, sign: f64) -> FaceKey {
    let mut found = None;
    for (k, f) in body.faces() {
        if let Ok(Surface::Plane { frame, .. }) = body.face_surface(k) {
            let normal = frame.axis();
            let out = geom_brep::OutwardNormal::from_chart(normal, f.sense).vec();
            if out.z * sign > 0.5 {
                assert!(
                    found.is_none(),
                    "the z-facing face is unique in this fixture"
                );
                found = Some(k);
            }
        }
    }
    found.expect("a z-facing planar face")
}

// ---------------------------------------------------------------------
// Fixtures — two independently authored bodies, never one arena, so no
// structural chart identity exists and the world-carrier arm is the
// only authority in play. The shape is #943's own: a plate seated on a
// slab, FLUSH with the slab's `x = 0` end and narrower in y, so the two
// trims share a boundary segment and the region walk must refuse it
// before the interior-witness rung can answer. (A pair whose trims are
// one region is answered by its matched area and never reaches the
// rung at all — which is why the fixture is not two equal squares.)
// ---------------------------------------------------------------------

/// The slab, its TOP the A-side face: `[0, len] × [0, 1]` at `z = 1`.
fn slab(len: f64) -> Body<f64> {
    common::mapped_cube(|x, y, z| Point3::new(x * len, y, z), Tol::witness())
}

/// The plate, its UNDERSIDE the B-side face: `[0, len] × [0.25, 0.75]`,
/// TILTED by `slope`, so the two carriers meet exactly at `x = 0` and
/// are `slope · len` apart at the far end.
fn plate(len: f64, slope: f64) -> Body<f64> {
    common::mapped_cube(
        |x, y, z| Point3::new(x * len, 0.25 + y * 0.5, 1.0 + slope * x * len + z),
        Tol::witness(),
    )
}

/// The declared pair of a slab/plate fixture: the slab's top and the
/// plate's underside.
fn pair(slab: &Body<f64>, plate: &Body<f64>) -> (FaceKey, FaceKey) {
    (z_face(slab, 1.0), z_face(plate, -1.0))
}

// ---------------------------------------------------------------------
// The world carrier answers where the structural rung cannot
// ---------------------------------------------------------------------

/// INVARIANT: two independently authored coincident planar faces share
/// no `SurfaceKey` and do not read bit-identical, and the world-carrier
/// arm answers them anyway — with definite area, not a guess. This is the
/// gap #1063 names, closed.
#[test]
fn a_declared_planar_pair_with_no_structural_chart_certifies_on_the_world_carrier() {
    let (a, b) = (slab(1.0), plate(1.0, 0.0));
    let (fa, fb) = pair(&a, &b);
    // The structural door still refuses it — the arm is an ADDITION
    // below that rung, never a weakening of it.
    match topo::chart_region_overlap(&a, fa, &b, fb, band()) {
        Err(ChartRegionError::ChartDivergence { .. }) => {}
        other => panic!("the structural rung must still refuse: {other:?}"),
    }
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
    );
}

/// INVARIANT (argument-order symmetry, the spec's third binding
/// condition): `overlap(A, B)` and `overlap(B, A)` agree. The verdict is
/// a property of the pair, not of which description was taken as the
/// representative frame — the lemma at `world_carrier`.
#[test]
fn the_verdict_does_not_depend_on_which_frame_is_representative() {
    let eps = Tol::witness().eps();
    let cases: Vec<(&str, Body<f64>, Body<f64>, topo::CarrierPremise)> = vec![
        (
            "coincident",
            slab(1.0),
            plate(1.0, 0.0),
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
        ),
        (
            "a peg-extent tilt the pair absorbs",
            slab(1.0),
            plate(1.0, eps / 2.0),
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
        ),
        (
            "a table-extent tilt the pair does not",
            slab(100.0),
            plate(100.0, eps / 2.0),
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
        ),
        (
            "an in-band premise, whose witness rung declines",
            slab(1.0),
            plate(1.0, 0.0),
            topo::CarrierPremise::InBand(topo::Facing::Opposite),
        ),
    ];
    for (what, a, b, verdict) in cases {
        let (fa, fb) = pair(&a, &b);
        let ab = verdict_class(glued_pair_overlap(&a, fa, &b, fb, verdict, band()));
        let ba = verdict_class(glued_pair_overlap(&b, fb, &a, fa, verdict, band()));
        assert_eq!(
            ab, ba,
            "{what}: the two argument orders disagreed — {ab} vs {ba}"
        );
    }
}

// ---------------------------------------------------------------------
// `topo::ChartRegionRead::CarrierTilt` — the lever is the PAIR'S OWN EXTENT
// ---------------------------------------------------------------------

/// INVARIANT (the spec's second binding condition): the residue is
/// metered at the pair's own chart extent, so ONE tilt gets TWO honest
/// answers depending on how big the contact is. Door 1's pinned 1 m
/// lever arm cannot tell these two apart — it sees the same angle and
/// passes both.
#[test]
fn one_tilt_two_extents_two_answers() {
    let slope = Tol::witness().eps() / 2.0;

    // A peg: the same slope subtends half an ε over the whole contact,
    // so the two carriers agree everywhere the trims reach.
    let (a, b) = (slab(1.0), plate(1.0, slope));
    let (fa, fb) = pair(&a, &b);
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
        "at a peg's extent the tilt is below the band and the carrier is a chart",
    );

    // A table: the same slope, a hundredfold extent, and the far end of
    // the contact is definitely off the representative carrier.
    let (a, b) = (slab(100.0), plate(100.0, slope));
    let (fa, fb) = pair(&a, &b);
    match glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::CarrierTilt) => {}
        other => panic!("at the table's own extent the same tilt must refuse typed, got {other:?}"),
    }
}

/// INVARIANT (the row's THIRD outcome, pinned rather than asserted in
/// prose): a carrier disagreement that lands IN the band escalates
/// typed and names the predicate. Without this row two of
/// `topo::ChartRegionRead::CarrierTilt`'s outcomes are exercised and the
/// genuine-residue one is only claimed.
///
/// The fixture is ε-relative for the reason the module header gives:
/// the whole content of this row is where a residue falls relative to
/// ε. `3ε` of separation over the pair's own extent is strictly inside
/// `(ε, Kε)` at every ε the matrix runs, since `K = 10`.
#[test]
fn an_in_band_carrier_disagreement_escalates_naming_the_row() {
    let eps = Tol::witness().eps();
    // Extent 1 m, so the far end's separation IS the slope: 3ε.
    let (a, b) = (slab(1.0), plate(1.0, 3.0 * eps));
    let (fa, fb) = pair(&a, &b);
    match glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::Escalated(diag)) => {
            assert_eq!(
                diag.predicate,
                Some(topo::ChartRegionRead::CarrierTilt.erased()),
                "the escalation names the row that could not decide: {diag:?}"
            );
        }
        other => panic!("an in-band carrier residue escalates typed, got {other:?}"),
    }
}

/// INVARIANT: the tilt refusal is a REFUSAL, not a contradiction and
/// not an `Empty`. The pair may well be in contact; what the door says
/// is that it cannot certify the overlap in either description's frame,
/// which is the honest third outcome.
#[test]
fn the_tilt_refusal_is_never_an_empty() {
    let slope = Tol::witness().eps() / 2.0;
    let (a, b) = (slab(100.0), plate(100.0, slope));
    let (fa, fb) = pair(&a, &b);
    let v = glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    );
    assert!(
        !matches!(v, Ok(ChartOverlap::Empty)),
        "a carrier the door cannot read is not evidence of disjointness: {v:?}"
    );
}

// ---------------------------------------------------------------------
// Door 1's verdict, consumed
// ---------------------------------------------------------------------

/// INVARIANT (the spec's first binding condition, where it bites): the
/// interior-witness rung discharges `contfp`'s "q already on the plane
/// of `face`" precondition by carrier agreement, and an in-band premise
/// says the carriers stand in band of each other, so a point on one is
/// not on the other: the rung declines and the region walk's typed refusal
/// stands.
#[test]
fn a_bridged_door_one_declines_the_interior_witness_rung() {
    // A pair sharing their whole boundary: the region walk refuses
    // `TouchingBoundary` and only the witness rung can answer.
    let (a, b) = (slab(1.0), plate(1.0, 0.0));
    let (fa, fb) = pair(&a, &b);
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
        "on the geometry's own evidence the rung proves the disc",
    );
    match glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::InBand(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::TouchingBoundary) => {}
        other => panic!("a bridged pair must keep the region walk's refusal, got {other:?}"),
    }
}

// ---------------------------------------------------------------------
// What stays refused
// ---------------------------------------------------------------------

/// INVARIANT (re-blessed at MATE-5, the deliberate flip this row was
/// pinned FOR — the asm_r2b `row3_b` precedent): the #1063 scope line
/// "cross-instance CURVED declared pairs stay refused" narrowed when
/// issue 943's cylinder residue closed. Per kind now:
///
/// - CYLINDER pairs engage the certified-ε enclosure arm
///   (`mate5_cyl_eps_rung.rs` holds the certifying corpus); THIS
///   fixture's faces carry no cylinder chart images at all, and the
///   arm says exactly that — `MissingCache`, a typed refusal from
///   INSIDE the arm, where #1063 refused `ChartDivergence` at the
///   door. This row alone cannot red on a FALSE certification (its
///   fixture never reaches the walk); the rows that can are the
///   adopted false-positive probes — `r1_mate5_probe.rs`'s probe 7/7b
///   and 1b, `r2_probes.rs`'s tilted-disjoint and bridged-band rows —
///   each red on the pre-fix head and green only because the gates
///   now refuse those pairs.
/// - SPHERE / CONE / TORUS pairs keep the door refusal unchanged,
///   with each kind's residue restated at the refusal site
///   (`glued_pair_overlap`'s kind gate).
#[test]
fn a_declared_curved_cross_instance_pair_is_still_refused() {
    let build = |surface: &Surface<f64>, b_surface: &Surface<f64>| {
        let a: common::Prism<f64> = common::prism_z(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let b: common::Prism<f64> = common::prism_z(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            1.0,
            2.0,
            Tol::witness(),
        );
        // Re-describe both interface faces as one curved locus: two
        // independently authored curved descriptions, each in its own
        // arena, with no shared key.
        let (mut a_body, mut b_body) = (a.body, b.body);
        // Lifts RechartStrandsDescriptions: two independently authored curved descriptions are the declared pair.
        a_body
            .set_face_surface_unvouched_for_tests(
                a.top_face,
                FaceSurface::New {
                    surface: surface.clone(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        // Lifts RechartStrandsDescriptions: two independently authored curved descriptions are the declared pair.
        b_body
            .set_face_surface_unvouched_for_tests(
                b.bottom_face,
                FaceSurface::New {
                    surface: b_surface.clone(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        (a_body, a.top_face, b_body, b.bottom_face)
    };
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let (a_body, fa, b_body, fb) = build(&cyl, &cyl);
    match glued_pair_overlap(
        &a_body,
        fa,
        &b_body,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::MissingCache { .. }) => {}
        other => panic!("the cylinder arm engages and refuses the uncached trims: {other:?}"),
    }
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    // B charts the sphere from another reference direction: one
    // description in both would be one chart by its bits.
    let sphere_b = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 1.0),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let (a_body, fa, b_body, fb) = build(&sphere, &sphere_b);
    match glued_pair_overlap(
        &a_body,
        fa,
        &b_body,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::ChartDivergence { .. }) => {}
        other => panic!("a sphere cross-instance declared pair stays refused: {other:?}"),
    }
}

// ---------------------------------------------------------------------
// Argument-order symmetry, under ROTATIONS (the #1063 fix pass)
// ---------------------------------------------------------------------
//
// The corpus above builds both bodies from ONE cube mapper, so the map
// between the two frames is always a reflection with axis-aligned
// `u_ref`s — which exercises the orientation half of the lemma and
// nothing else. The rows below rotate the B-side body in its own plane
// by angles that are not multiples of a right angle, so the map between
// the two chart frames is a genuine rotation and the trims land on
// edges of every length ratio against each other.
//
// This is where the ONE real asymmetry was found: `ChartRegionRead::Parallel`
// levered its determinant by the FIRST polygon's edge length, so a short
// edge against a long one at a near-parallel angle read a margin a
// length-ratio apart in the two orders — mid-band one way, definite the
// other, which is a different GATE VERDICT and not the few-ulp frame
// variance the lemma concedes. Both levers are union-max forms now.

/// A plate whose underside is the rectangle `[0, w] × [0, d]` at
/// `z = 1`, ROTATED by `deg` about the z-axis through the origin and
/// then translated by `(tx, ty)`.
fn turned_plate(w: f64, d: f64, deg: f64, tx: f64, ty: f64) -> Body<f64> {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    common::mapped_cube(
        |x, y, z| {
            let (px, py) = (x * w, y * d);
            Point3::new(px * c - py * s + tx, px * s + py * c + ty, 1.0 + z)
        },
        Tol::witness(),
    )
}

/// The VERDICT of one call, as the thing a caller may branch on.
///
/// Deliberately NOT the `Debug` rendering. An `Indeterminate` carries
/// its margin VALUE, which `geom_core` documents in terms as being
/// "here for error messages and margin telemetry, not to be branched
/// on" — so a symmetry row that compared it would be asserting
/// bit-identical DIAGNOSTICS, which the frame-invariance lemma never
/// claimed and floating-point rotation arithmetic does not deliver.
/// What the lemma claims, and what a mate's author actually depends
/// on, is the outcome: certified positive, certified empty, or refused
/// — and for a refusal, WHICH row refused, since that is the part a
/// recourse sentence is built from.
///
/// Measured, so the distinction is not theoretical: a 1 x 1 plate
/// turned by 1.1e-7 degrees escalates `ChartRegionRead::Parallel` in both
/// orders with margins -2.0000000544584395e-9 and
/// -2.0000001099695908e-9 — the same verdict on the same row, 2.8e-8
/// apart in relative terms. That IS the conceded few-ulp variance.
/// The defect this battery exists to catch is a different shape
/// entirely: `Ok(PositiveArea)` one way and `Err(Escalated)` the
/// other.
fn verdict_class(r: Result<ChartOverlap, ChartRegionError>) -> String {
    match r {
        Ok(o) => format!("Ok({o:?})"),
        Err(ChartRegionError::Escalated(diag)) => {
            format!(
                "Escalated({})",
                diag.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE)
            )
        }
        // By VARIANT only: a refusal that names a face names A's in one
        // order and B's in the other, which is the two descriptions
        // being different objects and not the door disagreeing.
        Err(e) => format!(
            "Err({})",
            match e {
                ChartRegionError::ChartDivergence { .. } => "ChartDivergence",
                ChartRegionError::NonPlanarTrim { .. } => "NonPlanarTrim",
                ChartRegionError::TrimOffFace { .. } => "TrimOffFace",
                ChartRegionError::MissingCache { .. } => "MissingCache",
                ChartRegionError::ArmUnbounded { .. } => "ArmUnbounded",
                ChartRegionError::KindUnbuilt { .. } => "KindUnbuilt",
                ChartRegionError::SeamBranch { .. } => "SeamBranch",
                ChartRegionError::LoopWinds { .. } => "LoopWinds",
                ChartRegionError::RestOfSurface { .. } => "RestOfSurface",
                ChartRegionError::PeriodFold => "PeriodFold",
                ChartRegionError::CarrierTilt => "CarrierTilt",
                ChartRegionError::TouchingBoundary => "TouchingBoundary",
                ChartRegionError::DegenerateLoop { .. } => "DegenerateLoop",
                ChartRegionError::SenseInverted { .. } => "SenseInverted",
                ChartRegionError::ShortLoop { .. } => "ShortLoop",
                ChartRegionError::NoOutline(_) => "NoOutline",
                ChartRegionError::RayExhausted => "RayExhausted",
                ChartRegionError::WitnessSegmentCapExceeded { .. } => "WitnessSegmentCapExceeded",
                ChartRegionError::WitnessCellCapExceeded { .. } => "WitnessCellCapExceeded",
                ChartRegionError::EdgeScale => "EdgeScale",
                ChartRegionError::FaceUncovered(_) => "FaceUncovered",
                ChartRegionError::PendingFace { .. } => "PendingFace",
                ChartRegionError::Corrupt => "Corrupt",
                ChartRegionError::Escalated(_) => unreachable!("handled above"),
            }
        ),
    }
}

/// Both argument orders of one configuration, as verdict classes.
fn both_orders(a: &Body<f64>, b: &Body<f64>) -> (String, String) {
    let (fa, fb) = pair(a, b);
    (
        verdict_class(glued_pair_overlap(
            a,
            fa,
            b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band(),
        )),
        verdict_class(glued_pair_overlap(
            b,
            fb,
            a,
            fa,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band(),
        )),
    )
}

/// INVARIANT (the spec's third binding condition, under rotations): on
/// WELL-CONDITIONED configurations the gate's verdict is a property of
/// the PAIR. Not "the certified answers agree when both are certified"
/// — the two calls must land on the same outcome, refusals included,
/// because a declaration that certifies only when the mate happens to
/// name the post before the shelf is not a certification.
///
/// "Well-conditioned" is a real boundary and it is drawn here rather
/// than assumed. The crossing machinery divides by
/// `denom = |r||s| sin θ`, so the crossing fractions carry a relative
/// conditioning of `1/sin θ`. The two argument orders read the trims in
/// two DIFFERENT chart frames — A's and B's — related by an isometry
/// that floating point cannot represent exactly, so each order starts
/// from coordinates a few ulps apart. At a coarse angle that difference
/// stays a few ulps all the way to the verdict; at `sin θ ~ ε` it is
/// multiplied by `1/sin θ` and can cross a band threshold. The
/// near-parallel regime therefore gets its own row below, asserting
/// what is true there, instead of being asserted about here.
#[test]
fn the_verdict_is_argument_order_symmetric_under_rotation() {
    let base = slab(1.0);
    let mut checked = 0usize;
    for &deg in &[0.0, 1.0, 7.0, 17.0, 30.0, 45.0, 63.5, 89.0, 91.0, 137.0] {
        for &(w, d) in &[(1.0, 1.0), (0.05, 0.05), (0.9, 0.05), (0.05, 0.9)] {
            for &(tx, ty) in &[(0.0, 0.0), (0.3, 0.2), (0.5, 0.5), (0.95, 0.0)] {
                let b = turned_plate(w, d, deg, tx, ty);
                let (ab, ba) = both_orders(&base, &b);
                assert_eq!(
                    ab, ba,
                    "deg = {deg}, plate = {w} x {d}, at ({tx}, {ty}): the two \
                     argument orders disagreed — {ab} vs {ba}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 160, "the battery is the size it says it is");
}

/// INVARIANT (**the near-parallel regime, where the lemma's claim
/// narrows to the half that is safety-critical**): the two argument
/// orders never produce two DIFFERENT CERTIFIED answers. One may
/// certify where the other escalates — that is the conditioning above,
/// and it costs a caller a refusal, never a wrong assembly — but
/// `PositiveArea` one way and `Empty` the other would be the door
/// contradicting itself, and that never happens.
///
/// This is the claim R1's own 384-pair battery confirmed held even
/// BEFORE the lever fix, and it is the one worth pinning across the
/// ill-conditioned cells: a contradiction here would mean a declared
/// seat could be certified or called stale depending on which face the
/// mate named first.
///
/// The row also checks the FORM half, which is what the #1063 defect
/// actually was: whenever both orders escalate on the same predicate,
/// their margins must agree to a small relative tolerance. A wrong
/// lever separates them by a length RATIO — 20x at a 5 cm edge against
/// a 1 m one — while frame noise leaves them within ~1e-8 relative.
/// 1e-6 admits the noise and excludes the ratio by fourteen orders.
#[test]
fn near_parallel_pairs_never_contradict_and_agree_on_their_margins() {
    let eps = Tol::witness().eps();
    let base = slab(1.0);
    // Carried as the multiple of ε, because the noise bound below is a
    // function of sin θ and a bare angle would hide that.
    let ks = [2.0, 10.0, 30.0, 100.0, 300.0, 3000.0];
    let margin_of = |r: &Result<ChartOverlap, ChartRegionError>| match r {
        Err(ChartRegionError::Escalated(d)) => match d.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(v) => d.predicate.map(|p| (p, v)),
            _ => None,
        },
        _ => None,
    };
    let (mut contradictions, mut compared, mut split) = (0usize, 0usize, 0usize);
    for &k in &ks {
        let sin_theta = k * eps;
        let deg = sin_theta.atan().to_degrees();
        // THE TOLERANCE IS DERIVED, NOT PICKED. The two orders read the
        // trims in two chart frames related by an isometry floating
        // point cannot represent exactly, so each starts from
        // coordinates ~`f64::EPSILON` apart in relative terms. The
        // parallel row's margin is `|r||s| sin θ / min(|r|, |s|)`, and
        // a coordinate perturbation enters it through a cancelling
        // determinant, so the relative noise it inherits goes as
        // `EPSILON / sin θ` — it GROWS as the configuration approaches
        // parallel, and as ε tightens. A fixed number here would encode
        // an ε: measured, the same cell reads 2.8e-8 relative at
        // ε = 1e-9 and 2.8e-5 at ε = 1e-12, and a 1e-6 constant passes
        // one and fails the other while saying nothing about either.
        //
        // The constant 1e3 is headroom over the observed factor (~250);
        // the 0.5 cap is what keeps the row from going vacuous at the
        // tightest ε, and is still an order of magnitude below the
        // signature it exists to catch — a wrong lever separates the
        // two margins by a LENGTH RATIO, 20x (relative 0.95) on the
        // 0.05-against-1 cells below.
        let noise_bound = (1.0e3 * f64::EPSILON / sin_theta).clamp(1e-9, 0.5);
        for &(w, d) in &[(1.0, 1.0), (0.05, 0.05), (0.9, 0.05), (0.05, 0.9)] {
            for &(tx, ty) in &[(0.0, 0.0), (0.3, 0.2), (0.5, 0.5), (0.95, 0.0)] {
                let b = turned_plate(w, d, deg, tx, ty);
                let (fa, fb) = pair(&base, &b);
                let ab = glued_pair_overlap(
                    &base,
                    fa,
                    &b,
                    fb,
                    topo::CarrierPremise::Decided(topo::Facing::Opposite),
                    band(),
                );
                let ba = glued_pair_overlap(
                    &b,
                    fb,
                    &base,
                    fa,
                    topo::CarrierPremise::Decided(topo::Facing::Opposite),
                    band(),
                );
                match (&ab, &ba) {
                    (Ok(x), Ok(y)) if x != y => contradictions += 1,
                    (Ok(_), Err(_)) | (Err(_), Ok(_)) => split += 1,
                    _ => {}
                }
                if let (Some((pa, x)), Some((pb, y))) = (margin_of(&ab), margin_of(&ba))
                    && pa == pb
                {
                    // MAGNITUDES, and the sign deliberately excluded:
                    // `perp_dot(r, s)` is the exact negative of
                    // `perp_dot(s, r)`, and that sign is the crossing's
                    // ORIENTATION — whether A's boundary enters B's
                    // interior here or leaves it. Swapping the pair
                    // swaps enter for leave, which is the two
                    // descriptions being read from opposite sides and
                    // is the answer being right, not the door
                    // disagreeing. What must agree is how far from
                    // parallel the row found them.
                    let rel =
                        (x.abs() - y.abs()).abs() / x.abs().max(y.abs()).max(f64::MIN_POSITIVE);
                    assert!(
                        rel < noise_bound,
                        "sin θ = {k}ε, plate = {w} x {d}, at ({tx}, {ty}): {pa} \
                         computed {x} one way and {y} the other — a relative \
                         {rel} against a frame-noise bound of {noise_bound}. \
                         That is a LEVER apart, not noise"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(
        contradictions, 0,
        "the door never certifies two different answers for one pair"
    );
    // Reported, not asserted to a number: how many cells sit close
    // enough to a threshold that conditioning decides them. It is data
    // about the regime, and pinning it would pin an ε.
    println!(
        "near-parallel battery: {} cells, {compared} margin comparisons, \
         {split} certify/refuse splits",
        ks.len() * 16
    );
}

/// INVARIANT, the R1 probe that found the defect, kept as a row: a SHORT
/// edge crossing a LONG edge's line at a near-parallel angle, far off
/// the segment, with a fat overlap between the two trims.
///
/// Before the fix this pair read `Ok(PositiveArea)` one way and
/// `Err(Escalated)` the other, because the parallel row's margin was
/// `|denom| / |r|` — the perpendicular height of the SECOND edge across
/// the first's line, which is a length-ratio apart from its mirror. The
/// union-max lever makes the margin `max(|r|, |s|) · sin θ` in both
/// orders. The pair is a plainly-overlapping one, so the symmetric
/// answer it settles on is also the RIGHT one: certified, not refused.
#[test]
fn the_short_against_long_near_parallel_edge_pair_agrees_both_ways() {
    // Angle chosen so the near-parallel margin sits where the two
    // one-sided levers straddled the band: the long edge's height
    // across the short edge's line is definite, the short edge's across
    // the long one's is not.
    let eps = Tol::witness().eps();
    let deg = (100.0 * eps).atan().to_degrees();
    let base = slab(1.0);
    let b = turned_plate(0.05, 0.9, deg, 0.3, 0.05);
    let (ab, ba) = both_orders(&base, &b);
    assert_eq!(ab, ba, "the probe disagreed: {ab} vs {ba}");
    assert_eq!(
        ab, "Ok(PositiveArea)",
        "and a pair whose trims plainly overlap certifies rather than \
         escalating: {ab}"
    );
}

/// INVARIANT (**where the frame-invariance lemma stops, pinned as a
/// PROPERTY rather than as a fixture placement**).
///
/// The two argument orders read the trims in two different chart
/// frames, related by an isometry floating point cannot represent
/// exactly. So they compute the parallel row's margin by two arithmetic
/// routes that agree only to noise — and at a band THRESHOLD, noise
/// decides the verdict. That is the caveat `world_carrier`'s lemma
/// states in prose, and this row is its measurement.
///
/// **Re-derived after the row went red at ε = 1e-12 on main.** The
/// first version built ONE fixture at `sin θ = K·ε` and asserted that
/// at least one order escalates. That is not ε-robust, and the reason
/// is worth stating because it is the opposite of the obvious guess:
/// the angle round trip `(10ε).atan().to_degrees()` →
/// `to_radians().sin()` is EXACT at 1e-9 and 1e-12 (measured; it loses
/// 5e-16 relative only at 1e-6). Landing exactly ON the threshold is
/// precisely the problem — `decide` calls `|m| >= K·ε` definite, so a
/// fixture placed on the boundary is decided by whatever the kernel's
/// own arithmetic adds, which differs with ε. A row whose subject is
/// "the edge is where noise decides" cannot itself depend on a fixture
/// landing on that edge.
///
/// So the operating point is fixed and the scale is SWEPT: cells at
/// `sin θ = kε` for `k` straddling `K = 10`. Non-vacuity is then
/// structural rather than lucky — `k = 5, 8, 9` are strictly inside
/// `(ε, K·ε)` at every ε, so they escalate whatever the noise does.
///
/// Three claims, none of which depends on where a cell lands:
///
/// 1. the door never certifies two DIFFERENT answers for one pair —
///    the safety-critical half, and the one R1's own battery confirmed
///    held even before the lever fix;
/// 2. when both orders escalate on the same row, their margin
///    MAGNITUDES agree to the derived frame-noise bound (a wrong lever
///    separates them by a length RATIO instead);
/// 3. a certify-versus-refuse split may happen ONLY where the margin
///    is within that same noise bound of a band threshold. This is the
///    honest, checkable form of "the disagreement is confined to the
///    edge": a split anywhere in the interior would be a real defect
///    and this row would catch it.
#[test]
fn the_band_edge_is_where_the_lemma_stops_and_the_margins_still_agree() {
    let eps = Tol::witness().eps();
    let k_eps = Tol::witness().k() * eps;
    let base = slab(1.0);
    let margin_of = |r: &Result<ChartOverlap, ChartRegionError>| match r {
        Err(ChartRegionError::Escalated(d)) => match d.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(v) => d.predicate.map(|p| (p, v)),
            _ => None,
        },
        _ => None,
    };
    let (mut escalations, mut compared, mut splits) = (0usize, 0usize, 0usize);
    for k in [5.0, 8.0, 9.0, 10.0, 11.0, 12.0, 20.0] {
        let sin_theta = k * eps;
        // The frame noise the margin inherits, derived (not picked):
        // the two orders start from coordinates ~`f64::EPSILON` apart
        // in relative terms, and that enters a cancelling determinant,
        // so the relative noise goes as `EPSILON / sin θ` — growing
        // both as the pair approaches parallel and as ε tightens. The
        // 1e3 is headroom over the observed factor; the 0.5 cap keeps
        // the row from going vacuous at the tightest ε and is still an
        // order of magnitude under the signature it excludes.
        let noise = (1.0e3 * f64::EPSILON / sin_theta).clamp(1e-9, 0.5);
        let b = turned_plate(1.0, 1.0, sin_theta.atan().to_degrees(), 0.0, 0.0);
        let (fa, fb) = pair(&base, &b);
        // An in-band premise, so the interior-witness rung declines and the
        // region walk's own margins are what each order reports: a
        // certified interior point would answer an in-band walk
        // `PositiveArea` in both orders, which is no measurement of
        // where the walk's frames part.
        let ab = glued_pair_overlap(
            &base,
            fa,
            &b,
            fb,
            topo::CarrierPremise::InBand(topo::Facing::Opposite),
            band(),
        );
        let ba = glued_pair_overlap(
            &b,
            fb,
            &base,
            fa,
            topo::CarrierPremise::InBand(topo::Facing::Opposite),
            band(),
        );

        // (1) never two different certified answers.
        if let (Ok(x), Ok(y)) = (&ab, &ba) {
            assert_eq!(
                x, y,
                "sin θ = {k}ε: the door certified two different answers for \
                 one pair — {x:?} one way and {y:?} the other"
            );
        }
        // (2) same row, same margin to noise.
        if let (Some((pa, x)), Some((pb, y))) = (margin_of(&ab), margin_of(&ba))
            && pa == pb
        {
            // Magnitudes: `perp_dot(r, s)` is the exact negative of
            // `perp_dot(s, r)`, and that sign is the crossing's
            // ORIENTATION — enter versus leave — which flips with the
            // pair by construction.
            let rel = (x.abs() - y.abs()).abs() / x.abs().max(y.abs()).max(f64::MIN_POSITIVE);
            assert!(
                rel < noise,
                "sin θ = {k}ε: {pa} computed {x} one way and {y} the other \
                 — relative {rel} against a frame-noise bound of {noise}. \
                 That is a LEVER apart, not noise"
            );
            compared += 1;
        }
        if margin_of(&ab).is_some() || margin_of(&ba).is_some() {
            escalations += 1;
        }
        // (3) a split is legitimate only AT a threshold.
        let split = matches!((&ab, &ba), (Ok(_), Err(_)) | (Err(_), Ok(_)));
        if split {
            splits += 1;
            let (_, m) = margin_of(&ab)
                .or_else(|| margin_of(&ba))
                .expect("the refusing order of a split reports its margin");
            let to_upper = (m.abs() - k_eps).abs() / k_eps;
            let to_lower = (m.abs() - eps).abs() / eps;
            assert!(
                to_upper.min(to_lower) < noise,
                "sin θ = {k}ε: one order certified and the other refused with \
                 margin {m}, which is {to_upper} from the definite threshold \
                 and {to_lower} from the zero threshold — both beyond the \
                 frame-noise bound {noise}. A split away from a threshold is \
                 a real disagreement, not the conceded one"
            );
        }
    }
    // Non-vacuity, structural: k = 5, 8, 9 are strictly inside
    // (ε, K·ε) at every ε the matrix runs, so they cannot fail to
    // escalate. If this ever trips, the band itself moved.
    assert!(
        escalations >= 3,
        "the sweep must reach the band: only {escalations} cells escalated"
    );
    println!(
        "band-edge sweep: {escalations} escalating cells, {compared} margin \
         comparisons, {splits} certify/refuse splits"
    );
}
