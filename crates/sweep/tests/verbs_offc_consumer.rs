//! **The body-reachable consumer**: a lofted prism's NURBS walls carry
//! certified `Surface::Approx` surfaces at rest, and tier 3 validates
//! the body end to end by RE-DERIVING each face's certificate per call.
//!
//! All four walls convert together, and that is forced rather than
//! chosen: a vertical edge is shared by two walls, and the iso lane's
//! seam class requires the carrier and the chart's boundary row to sit
//! in ONE spline space, so one converted wall beside three unconverted
//! ones has no consistent carrier. The caps stay planar.
//!
//! # What the consumer is, and what it deliberately is not
//!
//! No new public verb. The replacement runs through the attach layer's
//! existing doors in the M6-1 surgery order — surfaces
//! (`set_face_surface`), then descriptions, then `mint_pcurves` — which
//! is the smallest honest path that makes an `Approx` face reachable.
//! A named `replace_face_surface` verb would be OFF-D's face-
//! replacement primitive built early, and the shell/rim surgery it
//! implies is fenced out of this unit.
//!
//! # Why the base is the wall PULLED BACK by `d`
//!
//! A face's edges lie on its surface. Replacing a wall's surface with
//! the offset of that same wall would move the face `d` away from its
//! own boundary — geometrically incoherent, and every edge certificate
//! would (correctly) go red. So the description used here names the
//! base whose OFFSET is the wall: the wall's own control net pulled
//! back `d` along the chart normal. `Offset { base, d }` then
//! describes exactly the surface the face already had, the fit
//! reproduces it to the certified tolerance, and what is under test is
//! the storage, the delegation and the re-derivation rather than a
//! geometry change nothing else in the body knows about.
//!
//! That the wall is planar is what makes the pull-back exact: a rigid
//! translation of a planar net has the same chart normal everywhere,
//! so `base + d·n` is the wall, bit for bit in exact arithmetic.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use sweep::ExtrudeSide;
use topo::construction::Construct;

use geom::{NurbsSurface, Surface};
use geom_core::{Affine3, Tol, Vec3};
use sweep::test_support::finished;
use topo::construction::FaceSurface;
use topo::{Body, FaceKey};

use crate::common;
use common::approx::{approx_walls, band, box_with_approx_cap, moved_box, prism, unit_box};

/// The fixed target every planar fixture here is fitted at — a mint
/// target chosen for the fixture, not the run's ε (which the map and
/// tier 3 classify at, and which a planar offset meets at every row).
const MINT_TARGET: f64 = 1e-9;

/// The prism with all four walls carrying certified `Approx` surfaces
/// at the given signed distance.
fn prism_with_approx_walls(d: f64, tolerance: f64) -> (Body<f64>, Vec<FaceKey>) {
    let mut body = prism();
    let faces = approx_walls(&mut body, d, tolerance);
    (body, faces)
}

// ---------------------------------------------------------------------

/// **The end-to-end row, both signs of `d`.** The body carries an
/// `Approx` face and validates at tier 3 — which means the per-face
/// re-derivation ran and agreed, the face's edges still certify
/// against the new chart, and its pcurves re-minted through the spline
/// lane on the fit.
#[test]
fn an_approx_faced_body_validates_at_tier_three() {
    for d in [0.05_f64, -0.05] {
        let (body, faces) = prism_with_approx_walls(d, MINT_TARGET);
        let face = faces[0];
        assert!(
            matches!(body.face_surface(face), Ok(Surface::Approx(_))),
            "d = {d}: the face carries the approximating surface"
        );
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "d = {d}: tier 3 on an Approx-faced body"
        );
    }
}

/// Every half-edge of the `Approx` face carries a STORED pcurve cache
/// at rest: the chart mints, and it mints through the spline lane —
/// the iso images of the fit, not a closed-form harmonic table.
#[test]
fn the_approx_face_mints_its_iso_caches() {
    let (body, faces) = prism_with_approx_walls(0.05, MINT_TARGET);
    let face = faces[0];
    let outer = body.get_face(face).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the wall's outer loop is a cycle");
    };
    let mut hes = 0usize;
    for he in body.loop_cycle(first).unwrap() {
        hes += 1;
        let cache = body
            .pcurve(he)
            .unwrap_or_else(|| panic!("half-edge {he:?} of an Approx face carries no cache"));
        assert!(
            matches!(cache.pcurve(), topo::Pcurve::IsoLine { .. }),
            "a planar wall's rims and seams are exact iso lines, got {:?}",
            cache.pcurve()
        );
    }
    assert_eq!(hes, 4, "the wall is a quadrilateral");
}

/// **A moved support, at the body.** Degrade the stored fit behind an
/// otherwise-valid body, the slot keeping a certificate that says it is
/// fine with the support it was derived on, and tier 3 derives on the
/// face's surface and reports `ApproxCertification` naming the face.
#[test]
fn a_degraded_fit_on_a_face_goes_red_at_tier_three() {
    let d = 0.05;
    let (mut body, faces) = prism_with_approx_walls(d, MINT_TARGET);
    let face = faces[0];
    let Ok(Surface::Approx(live)) = body.face_surface(face) else {
        panic!("the wall carries an approximating surface")
    };
    let geom::SurfaceDescription::Offset { base, .. } = live.description() else {
        panic!("an offset describes this surface")
    };
    let base = Arc::clone(base);
    let honest =
        geom_brep::approx_offset_surface_at(Arc::clone(&base), d, MINT_TARGET, band()).unwrap();
    let good = &honest;

    // Coarsen one control point of the FIT by a millimetre, and keep
    // the honest certificate: a planted claim.
    let fit = good.fit();
    let mut control = fit.control().to_vec();
    control[0] = control[0] + Vec3::new(0.0, 0.0, 1e-3);
    let coarsened = NurbsSurface::new(
        fit.knots_u_f64_interim().clone(),
        fit.knots_v_f64_interim().clone(),
        control,
        fit.weights().to_vec(),
    )
    .unwrap();
    let planted = plant(
        geom::SurfaceDescription::Offset { base, d },
        coarsened,
        good.window(),
        *good.certificate(),
    );

    // Lifts RechartStrandsDescriptions: the degraded fit behind an honest certificate is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: planted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    // The re-mint refuses on the degraded chart: its rows' carriers no
    // longer lie on it, which its incidence read shows. Tier 3's claim
    // is checked after.
    let minted = topo::mint_pcurves(&mut body, Tol::witness());
    let Err(topo::PcurveMintError::Certify {
        half_edge,
        ref error,
    }) = minted
    else {
        panic!("the re-mint refuses a row on the degraded chart: {minted:?}")
    };
    assert!(
        matches!(
            geom_brep::IncidenceRead::of(error),
            Some(geom_brep::IncidenceRead::Off(_))
        ),
        "the re-mint reads the degraded chart's carriers off it: {minted:?}"
    );
    assert_eq!(
        topo::readback::face_carrier_kind(&body, body.face_of_half_edge(half_edge).unwrap()),
        Ok(geom::SurfaceKind::Approx),
        "the row read off is on the degraded chart"
    );
    assert_eq!(
        error.chart_carrier_kinds().map(|(chart, _)| chart),
        Some(geom::SurfaceKind::Approx),
        "the refusal names the degraded chart: {minted:?}"
    );
    let errors = topo::validate_geometric(&body, Tol::witness())
        .expect_err("a degraded fit must not validate");
    assert!(
        errors.iter().any(|e| matches!(
            e,
            topo::ValidationError::ApproxCertification { face: f, .. } if *f == face
        )),
        "tier 3 must report the re-derivation failure on face {face:?}, got {errors:?}"
    );
}

/// **The boolean gate refuses the operand pair-scoped**, by kind, and
/// does NOT admit the face on the authority of the `Nurbs` its fit is.
/// The refusal names the GERM PAIR — `(approx, plane)` — which is the
/// pair-scoped gate's own shape: a kind disqualifies an operation only
/// through a pair it could enter.
///
/// The body here is an extruded BOX, not the lofted prism: the gate's
/// edge rule runs first, and a loft's wall carriers are rung-3
/// splines, so a lofted operand refuses at the edge rule whatever its
/// faces carry. A box has `Line` carriers throughout, so the FACE rule
/// is the one that decides — which is the rule under test. The control
/// row is the same box unmodified, which unions cleanly.
#[test]
fn the_boolean_gate_refuses_an_approx_operand_by_kind() {
    // Control: two overlapping boxes union through the gate.
    let tol = Tol::witness();
    let moved = finished("the moved box", moved_box(), tol);
    topo::union(&finished("the unit box", unit_box(), tol), &moved, tol)
        .expect("two planar boxes union through the gate");

    // The same box with its top face carrying an approximating
    // surface — a planar patch over the face's own footprint,
    // described as the offset of that patch pulled back by `d`.
    let (a, face) = box_with_approx_cap(0.05, MINT_TARGET);

    let e = topo::union(
        &finished("the approx-capped box", a.clone(), tol),
        &moved,
        tol,
    )
    .expect_err("an Approx operand is unsupported-kind for the boolean gate");
    assert!(
        matches!(
            e,
            topo::BooleanError::CurvedPairUnsupported {
                kind: geom::SurfaceKind::Approx,
                other_kind: geom::SurfaceKind::Plane,
                face: f,
                ..
            } if f == face
        ),
        "expected the pair-scoped gate's germ-pair refusal naming SurfaceKind::Approx on \
         {face:?}, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
}

/// **Tessellation delegates**: the `Approx` face meshes through the
/// spline lane on its fit, producing triangles like any described
/// NURBS wall.
#[test]
fn the_approx_face_tessellates_through_the_delegate_path() {
    let (body, faces) = prism_with_approx_walls(0.05, MINT_TARGET);
    let face = faces[0];
    let mesh = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        0.05,
        Tol::witness(),
    )
    .expect("an Approx-faced body meshes");
    let patch = mesh
        .patches
        .iter()
        .find(|p| p.face == face)
        .expect("the Approx face has a patch");
    assert!(
        !patch.triangles.is_empty(),
        "the delegate path produced no triangles for the Approx face"
    );
}

// ---------------------------------------------------------------------
// The rigid map of an Approx-faced body
// ---------------------------------------------------------------------

/// A rotation about ẑ composed with a translation — `det = +1`, the
/// kernel's rigid contract, and general enough that no coordinate of
/// the moved body is the coordinate it started with.
fn rigid() -> Affine3<f64> {
    let mut map = Affine3::rotation_about_axis(
        geom_core::Point3::origin(),
        Vec3::unit_z(),
        core::f64::consts::FRAC_PI_3,
    );
    map.translation = map.translation + Vec3::new(0.3, -0.2, 1.1);
    map
}

/// The approximating surface `face` wears.
/// The certificate `face`'s slot holds.
fn held(body: &Body<f64>, face: FaceKey) -> geom::OffsetCertificate {
    let record = body.get_face(face).unwrap().surface;
    *body
        .surface_slot(record)
        .and_then(topo::SurfaceSlot::certificate)
        .and_then(geom::FitCertificate::offset)
        .expect("an approximating face's slot holds a certificate")
}

fn approx_face_surface(body: &Body<f64>, face: FaceKey) -> Arc<geom::ApproxSurface<f64>> {
    match body.face_surface(face) {
        Ok(Surface::Approx(a)) => Arc::clone(a),
        other => panic!("{face:?} must wear an approximating surface, got {other:?}"),
    }
}

/// Two nets are the same net, bit for bit — control points, weights and
/// both knot vectors. `Point3` carries no `PartialEq`, so the
/// coordinates are compared one by one.
fn same_net(a: &NurbsSurface<f64>, b: &NurbsSurface<f64>, what: &str) {
    assert_eq!(a.weights(), b.weights(), "{what}: weights are invariants");
    assert_eq!(
        a.knots_u_f64_interim().knots(),
        b.knots_u_f64_interim().knots(),
        "{what}: knots u"
    );
    assert_eq!(
        a.knots_v_f64_interim().knots(),
        b.knots_v_f64_interim().knots(),
        "{what}: knots v"
    );
    assert_eq!(a.control().len(), b.control().len(), "{what}: net size");
    for (i, (p, q)) in a.control().iter().zip(b.control()).enumerate() {
        assert!(
            p.equals_exactly(*q),
            "{what}: control point {i} is {p:?}, not the mapped {q:?}"
        );
    }
}

/// A slot on parts holding `cert` as a stale certificate
/// (`SurfaceSlot::stale_for_tests`, which forges) — the planted-claim
/// primitive every corruption row below uses: a certificate that is not
/// one of the slot's surface, whose support is not that surface, which
/// is the shape a finish derives on (O5).
fn plant(
    description: geom::SurfaceDescription<f64>,
    fit: NurbsSurface<f64>,
    window: geom::ApproxWindow,
    cert: geom::OffsetCertificate,
) -> topo::SurfaceSlot<f64> {
    topo::SurfaceSlot::stale_for_tests(
        geom::SurfaceSpec {
            description,
            fit,
            window,
        },
        geom::FitCertificate::Offset(cert),
        geom_brep::run_classification(Tol::witness()).unwrap(),
    )
}

/// **The end-to-end row, both signs of `d`: an `Approx`-faced body
/// moves.** What the map produces is the mapped base description, the
/// mapped fit, the same `d` and window, and a certificate re-derived on
/// the mapped pair at the run's ε — the stored one is never carried.
///
/// The nets are compared BIT for bit against the same affine map
/// applied here: nothing in the mapping is an approximation, so a
/// tolerance would be the wrong instrument. The certificate's sampled
/// limb is compared to 1e-12 instead, because it is measured on the
/// mapped geometry and a residual is a DISTANCE that a rigid map
/// preserves only up to rounding.
///
/// **Tier 3 is read as a difference, not as a verdict.** The fixture's
/// cap edges carry descriptions naming the plane the cap had before the
/// replacement (see [`box_with_approx_cap`] for the two gates that
/// force that), so the body reports `DescriptionNotAdjacent` there
/// whatever a map does. The claim a map can make is that it introduces
/// no finding — in particular no `ApproxCertification`, which is tier
/// 3's own independent re-derivation of the mapped certificate against
/// the mapped description, run per call and never off the stored copy.
#[test]
fn an_approx_faced_body_moves_under_a_rigid_map() {
    let map = rigid();
    for d in [0.05_f64, -0.05] {
        let (body, face) = box_with_approx_cap(d, MINT_TARGET);
        let moved =
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, Tol::witness()))
                .unwrap_or_else(|e| {
                    panic!(
                        "d = {d}: an Approx-faced body must move: {e_at}",
                        e_at = e.render(geom_brep::recourse::Reading::Build)
                    )
                });

        let before = approx_face_surface(&body, face);
        let after = approx_face_surface(&moved, face);
        let geom::SurfaceDescription::Offset { base: b0, d: d0 } = before.description() else {
            panic!("an offset describes this surface")
        };
        let geom::SurfaceDescription::Offset { base: b1, d: d1 } = after.description() else {
            panic!("an offset describes this surface")
        };
        assert_eq!(d1, d0, "d = {d}: the offset distance is a rigid invariant");
        assert_eq!(
            after.window(),
            before.window(),
            "d = {d}: the window is a parameter-space fact"
        );
        same_net(
            b1,
            &b0.map_points(|p| map.transform_point(p)),
            "the description's base",
        );
        same_net(
            after.fit(),
            &before.fit().map_points(|p| map.transform_point(p)),
            "the fit",
        );

        let (c0, c1) = (&held(&body, face), &held(&moved, face));
        assert_eq!(
            c1.distance, c0.distance,
            "d = {d}: the certificate is about the same distance"
        );
        // The SAMPLED limb is a distance and survives the map. The
        // certified BOUND survives it to the image's rounding (geom-brep's
        // `a_rigid_map_of_an_offset_is_the_offset_of_the_rigid_map`
        // pins that), and on this exact planar cap it is dust either
        // side, so nothing is asserted of it here beyond the map having
        // re-certified at all.
        assert!(
            (c1.on_locus_max - c0.on_locus_max).abs() <= 1e-12,
            "d = {d}: the sampled residual is a distance: {} vs {}",
            c1.on_locus_max,
            c0.on_locus_max
        );

        // The independent check: tier 3 re-derives the mapped
        // certificate itself, and finds nothing, either side of the map:
        // the operand is minted, so check 7 weighs it.
        assert_eq!(
            topo::validate_geometric(&body, Tol::witness()),
            Ok(()),
            "d = {d}: the operand is valid at rest"
        );
        assert_eq!(
            topo::validate_geometric(&moved, Tol::witness()),
            Ok(()),
            "d = {d}: a rigid map introduces no tier-3 finding"
        );
    }
}

/// **Volume and area are rigid invariants, read as enclosures.** The
/// image's volume and area brackets overlap the operand's, up to the map's
/// own rounding. Both bodies finish and both measure, so a map that
/// disturbed the geometry would move the brackets apart.
#[test]
fn the_props_lanes_verdict_is_the_same_either_side_of_the_map() {
    let (body, _) = box_with_approx_cap(0.05, MINT_TARGET);
    let moved = topo::transform_rigid(
        &body,
        &geom_core::test_support::rigid(&rigid(), Tol::witness()),
    )
    .expect("the body moves");
    let read = |b: &Body<f64>| {
        let m = topo::mass_properties(
            &topo::test_support::finished(
                "the measured body",
                topo::Body::clone(b),
                Tol::witness(),
            ),
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .expect("the props lane measures the body");
        (
            m.enclosure.volume,
            m.enclosure.surface_area,
            m.enclosure.volume_pad,
            m.enclosure.area_pad,
        )
    };
    let ((v0, a0, vp0, ap0), (v1, a1, vp1, ap1)) = (read(&body), read(&moved));
    let dust = 1e-12;
    assert!(
        (v1 - v0).abs() <= vp0 + vp1 + dust,
        "volume is a rigid invariant: {v1} vs {v0} (pads {vp0} and {vp1})"
    );
    assert!(
        (a1 - a0).abs() <= ap0 + ap1 + dust,
        "area is a rigid invariant: {a1} vs {a0} (pads {ap0} and {ap1})"
    );
}

/// **Composition, read off the body.**
///
/// The two-sided form — `offset(transform(b))` against
/// `transform(offset(b))` — is not constructible, and the reason is
/// structural. The face-level offset door (`topo::replace_face_offset`)
/// mints an `Approx` from a `Surface::Nurbs` operand, and this pass
/// refuses that kind, so `transform(b)` does not exist for any `b` the
/// door could offset.
///
/// What is pinned instead is the law at the surface, read off the moved
/// body: the mapped face's description names a mapped base, and a FRESH
/// fit of that base's offset — the offset door run on the mapped
/// description alone, with nothing of the original body in it, at the
/// target the cap was fitted at — certifies to the same bound. That is
/// `M(S + d·n)` and `M(S) + d·n_M` meeting at the body's own face.
#[test]
fn the_mapped_face_is_a_certified_fit_of_the_mapped_description() {
    for d in [0.05_f64, -0.05] {
        let (body, face) = box_with_approx_cap(d, MINT_TARGET);
        let moved = topo::transform_rigid(
            &body,
            &geom_core::test_support::rigid(&rigid(), Tol::witness()),
        )
        .expect("the body moves");
        let after = approx_face_surface(&moved, face);
        let geom::SurfaceDescription::Offset { base, .. } = after.description() else {
            panic!("an offset describes this surface")
        };
        let fresh = geom_brep::approx_offset_surface_at(Arc::clone(base), d, MINT_TARGET, band())
            .unwrap_or_else(|e| {
                panic!(
                    "d = {d}: the mapped description must still fit: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                )
            });
        let (a, b) = (&held(&moved, face), fresh.certificate());
        // Same frame, same base, same `d`: here the two runs really do
        // measure the same quantities, so both limbs are compared —
        // and tightly, at a thousandth of the mint target rather than
        // at it.
        assert!(
            (a.hull_sup - b.hull_sup).abs() <= 1e-12
                && (a.on_locus_max - b.on_locus_max).abs() <= 1e-12,
            "d = {d}: the mapped fit and a fresh fit of the mapped description must certify \
             to the same bound — hull_sup {} vs {}, on_locus_max {} vs {}",
            a.hull_sup,
            b.hull_sup,
            a.on_locus_max,
            b.on_locus_max
        );
    }
}

/// `body` moved by [`rigid`], and the at-rest findings on `face` of the
/// image: the map is construction state and carries what it is handed,
/// so a face that does not certify is the finish's to refuse.
fn findings_after_the_map(body: &Body<f64>, face: FaceKey) -> Vec<String> {
    let moved = topo::transform_rigid(
        body,
        &geom_core::test_support::rigid(&rigid(), Tol::witness()),
    )
    .unwrap_or_else(|e| panic!("the map moves what it is handed: {e:?}"));
    match topo::validate_geometric(&moved, Tol::witness()) {
        Ok(()) => Vec::new(),
        Err(errors) => errors
            .iter()
            .filter(|e| matches!(e, topo::ValidationError::ApproxCertification { face: f, .. } if *f == face))
            .map(|e| format!("{e:?}"))
            .collect(),
    }
}

/// **A degraded fit is moved and refused at rest.** The same planted
/// corruption [`a_degraded_fit_on_a_face_goes_red_at_tier_three`] uses —
/// a fit edited after certification, carrying an honest-looking
/// certificate — is moved by the map, which carries what it is handed,
/// and tier 3 refuses the image on the fit door's limb, as it refuses
/// the source.
#[test]
fn a_degraded_fit_is_moved_and_refused_at_rest() {
    let d = 0.05;
    let (mut body, face) = box_with_approx_cap(d, MINT_TARGET);
    let good = approx_face_surface(&body, face);
    let geom::SurfaceDescription::Offset { base, .. } = good.description() else {
        panic!("an offset describes this surface")
    };
    let base = Arc::clone(base);
    let fit = good.fit();
    let mut control = fit.control().to_vec();
    control[0] = control[0] + Vec3::new(0.0, 0.0, 1e-3);
    let coarsened = NurbsSurface::new(
        fit.knots_u_f64_interim().clone(),
        fit.knots_v_f64_interim().clone(),
        control,
        fit.weights().to_vec(),
    )
    .unwrap();
    let planted = plant(
        geom::SurfaceDescription::Offset { base, d },
        coarsened,
        good.window(),
        held(&body, face),
    );
    // Lifts RechartStrandsDescriptions: the degraded fit behind an honest certificate is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: planted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();

    let findings = findings_after_the_map(&body, face);
    assert!(
        findings.iter().any(|f| f.contains("Limb")),
        "tier 3 refuses the degraded fit's image on its limb: {findings:?}"
    );
}

/// **The map does not change what the pcurve pass can reach.**
///
/// `the_approx_face_mints_its_iso_caches`'s claim cannot be asserted on
/// a mapped body, and the obstruction is not this door's: the only
/// bodies whose `Approx` faces carry stored caches are lofts, whose
/// wall seams are `Curve3::Nurbs` carriers this pass refuses, while the
/// body it CAN move has line carriers, for which the iso lane's seam
/// class has no construction. So what is measurable is that the pass's
/// verdict on the `Approx` chart is the same either side of the map —
/// the map neither wins nor loses reach — which is asserted here by
/// running the pass on both.
///
/// **Decorative until issue record 1346 lifts the NURBS-carrier
/// refusal**: the loft's `Approx` walls already carry iso caches, so
/// the claim this row wants becomes assertable the day that body
/// moves.
#[test]
fn the_pcurve_pass_reaches_the_same_charts_either_side_of_the_map() {
    let (mut body, _) = box_with_approx_cap(0.05, MINT_TARGET);
    let mut moved = topo::transform_rigid(
        &body,
        &geom_core::test_support::rigid(&rigid(), Tol::witness()),
    )
    .expect("the body moves");
    let here = topo::mint_pcurves(&mut body, Tol::witness())
        .map_err(|e| e.render(geom_brep::recourse::Reading::Build));
    let there = topo::mint_pcurves(&mut moved, Tol::witness())
        .map_err(|e| e.render(geom_brep::recourse::Reading::Build));
    // The TEXT, not the boolean: both sides refuse today, so comparing
    // `is_ok()` would compare `false` with `false` and pass on any two
    // refusals whatever.
    assert_eq!(
        there, here,
        "the map changed what the pcurve pass says about this chart"
    );
    let Err(text) = &here else {
        // The row is not wrong if the pass ever mints here — it is
        // finished. Say so rather than assert a refusal.
        return;
    };
    assert!(
        text.contains("seam"),
        "the fixture's cap refuses at the iso lane's seam class; got {text}"
    );
}

/// **The window rule is one rule, and both doors enforce it.** A window
/// narrower than the base's chart rectangle is a bound the derivation
/// never proved, planted here behind an otherwise honest surface. It
/// must refuse at the validator (which re-derives per call) AND at the
/// map — the two doors read the same surface, so a disagreement between
/// them would be a body one door calls sound and the other refuses.
///
/// Both refusals go through `geom_brep::certify_offset_over`, the one
/// home; deleting the check there reds this row twice.
#[test]
fn a_narrowed_window_refuses_at_rest_either_side_of_the_map() {
    let d = 0.05;
    let (mut body, face) = box_with_approx_cap(d, MINT_TARGET);
    let good = approx_face_surface(&body, face);
    let w = good.window();
    let narrowed = geom::ApproxWindow {
        u: (w.u.0, (w.u.0 + w.u.1) * 0.5),
        v: w.v,
    };
    let planted = plant(
        good.description().clone(),
        good.fit().clone(),
        narrowed,
        held(&body, face),
    );
    // Lifts RechartStrandsDescriptions: the narrowed window behind an honest surface is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: planted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();

    // The validator, through production code (the offset-fit door
    // check 1 reads off `AtRestPolicy`, which is what tier 3 calls per face).
    let findings = match topo::validate_geometric(&body, Tol::witness()) {
        Ok(()) => Vec::new(),
        Err(e) => e.iter().map(|f| format!("{f:?}")).collect(),
    };
    assert!(
        findings.iter().any(|f| f.contains("ApproxCertification")),
        "tier 3 must report the window it cannot honour on {face:?}: {findings:?}"
    );

    let findings = findings_after_the_map(&body, face);
    assert!(
        findings.iter().any(|f| f.contains("WindowUnsupported")),
        "tier 3 refuses the narrowed window's image: {findings:?}"
    );
}

/// **The re-derivation classifies against the run's ε.** An interior
/// fit control point nudged by ten times ε — at the default ε a hundred
/// thousand times smaller than a visible coarsening, and away from the
/// corners every on-locus sample hits — still refuses, because the hull
/// limb is a sup over the whole rectangle rather than over the
/// schedule.
///
/// The row is the guard on the classification tolerance: the hull
/// excess a nudge of `10·ε` measures is about `2.17·ε` (2.17e-9 at the
/// default ε), so re-deriving at anything looser than about twice ε
/// lets this surface through.
#[test]
fn a_micro_edit_of_an_interior_control_point_is_refused_at_rest() {
    let d = 0.05;
    let (mut body, face) = box_with_approx_cap(d, MINT_TARGET);
    let good = approx_face_surface(&body, face);
    let fit = good.fit();
    let mut control = fit.control().to_vec();
    let mid = control.len() / 2;
    let eps = Tol::witness().eps();
    control[mid] = control[mid] + Vec3::new(0.0, 0.0, 10.0 * eps);
    let nudged = NurbsSurface::new(
        fit.knots_u_f64_interim().clone(),
        fit.knots_v_f64_interim().clone(),
        control,
        fit.weights().to_vec(),
    )
    .unwrap();
    let planted = plant(
        good.description().clone(),
        nudged,
        good.window(),
        held(&body, face),
    );
    // Lifts RechartStrandsDescriptions: the nudged fit control point is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: planted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let findings = findings_after_the_map(&body, face);
    assert!(
        findings.iter().any(|f| f.contains("Limb")),
        "an edit of ten times ε does not certify at ε, after the map as before: {findings:?}"
    );
}

/// **The map carries the certificate it is handed.** A bogus
/// certificate — every limb zero, the wrong distance, a made-up cell
/// count — planted behind a GOOD pair comes back verbatim: the map
/// derives nothing, and only a finish reads a certificate against its
/// geometry.
#[test]
fn a_planted_certificate_is_carried_by_the_map() {
    let d = 0.05;
    let (mut body, face) = box_with_approx_cap(d, MINT_TARGET);
    let good = approx_face_surface(&body, face);
    let bogus = geom::OffsetCertificate {
        distance: 42.0,
        cells: 999,
        samples: 1,
        on_locus_max: 0.0,
        hull_sup: 0.0,
        normal_floor: 0.0,
        curvature_reach: 0.0,
    };
    let planted = plant(
        good.description().clone(),
        good.fit().clone(),
        good.window(),
        bogus,
    );
    // Lifts RechartStrandsDescriptions: the planted certificate behind a good pair is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: planted,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let moved = topo::transform_rigid(
        &body,
        &geom_core::test_support::rigid(&rigid(), Tol::witness()),
    )
    .expect("a good pair moves");
    assert_eq!(
        format!("{:?}", held(&moved, face)),
        format!("{bogus:?}"),
        "the map carries the certificate it is handed, field by field"
    );
}

/// **An `Approx` face moves at a scalar with no fit lane.** The offset
/// fit is derived at `f64` only, and the map derives nothing: it carries
/// the face's certificate, which bounds a distance the isometry keeps.
/// The face is an `f64`-certified one read at `Interval` with its
/// certificate carried (`topo::test_support::stale_approx_slot`):
/// no door of the kernel mints one at a scalar with no fit lane.
#[test]
fn an_approx_face_moves_at_a_scalar_with_no_fit_lane() {
    use common::approx::{planar_patch, pulled_back};
    use geom_core::Interval;
    use profile::{Profile, SketchPlane, test_support::bulge_loop};

    let approx_f64 = geom_brep::approx_offset_surface_at(
        Arc::new(pulled_back(&planar_patch(1.0), 0.05)),
        0.05,
        MINT_TARGET,
        band(),
    )
    .expect("a planar patch's offset fits");
    let slot =
        topo::test_support::stale_approx_slot::<Interval>(&approx_f64, geom_core::Tol::witness());

    use crate::common::interval::{iv, p2, v3};

    let v = |x: f64, y: f64| (p2(x, y), iv(0.0));
    let lp = bulge_loop(vec![v(0.0, 0.0), v(2.0, 0.0), v(2.0, 2.0), v(0.0, 2.0)]);
    let profile = Profile::new(SketchPlane::<Interval>::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("a square is a valid profile");
    let mut body = sweep::extrude(
        &profile,
        sweep::Extrusion::Distance {
            depth: iv(1.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("a square prism extrudes at Interval")
    .body
    .into_body();
    let face = body
        .faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                // The outward cap: `Interval` orders no better than its
                // bracket does, so the choice reads the enclosure's low
                // end — definite on these exact dyadic coordinates.
                Ok(Surface::Plane { frame, .. })
                    if geom_core::test_support::RawEnds::lo(frame.axis().z) > 0.5 && geom_core::test_support::RawEnds::lo(frame.origin().z) > 0.5
            )
        })
        .map(|(k, _)| k)
        .expect("the extruded box has a top cap");
    // Lifts RechartStrandsDescriptions: the Approx face at a scalar with no fit lane is the row.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .expect("the attach-layer door accepts a live face");

    topo::transform_rigid(
        &body,
        &geom_core::RigidMotion::translation(v3(1.0, 0.0, 0.0)).unwrap(),
    )
    .unwrap_or_else(|e| panic!("the map carries the face's certificate at Interval: {e:?}"));
}

/// **What an `Approx`-capped part can and cannot do once placed,
/// pinned so that a move either way is loud.** The fixture ends with a
/// whole-body mint (rows are mandatory at rest), and every cap edge's row
/// derives and certifies, so the two doors that want stored caches
/// answer on the placed part:
///
/// - **mass properties** weigh it, at the operand's own volume and area;
/// - **tessellation** meshes it;
/// - **STEP export** refuses by kind: the writer has no printer for an
///   approximating surface (`OFFSET_SURFACE` is the entity it would
///   need), so it declines rather than emitting the fit as if the fit
///   were the described geometry.
///
/// `work/shell/no-approx-faced-body-is-both-movable-and-valid.md` is the
/// file that tracks the walls.
#[test]
fn the_walls_a_placed_approx_capped_part_still_meets() {
    let (body, _) = box_with_approx_cap(0.05, MINT_TARGET);
    let placed = topo::test_support::finished(
        "placed",
        topo::transform_rigid(
            &body,
            &geom_core::test_support::rigid(&rigid(), Tol::witness()),
        )
        .expect("the part places"),
        Tol::witness(),
    );

    let here = topo::mass_properties(
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&body),
            Tol::witness(),
        ),
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("the operand weighs");
    let props = topo::mass_properties(
        &placed,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("the placed part weighs");
    assert!(
        (props.enclosure.volume - here.enclosure.volume).abs()
            <= props.enclosure.volume_pad + here.enclosure.volume_pad
            && (props.enclosure.surface_area - here.enclosure.surface_area).abs()
                <= props.enclosure.area_pad + here.enclosure.area_pad,
        "a rigid map moves neither volume nor area: {here:?} -> {props:?}"
    );

    let mesh = mesh::tessellate(&placed, 0.05, Tol::witness()).expect("the placed part meshes");
    assert_eq!(
        mesh.patches.len(),
        placed.faces().count(),
        "every face of the placed part is meshed"
    );

    let step = step_export::step_string(
        &placed,
        &step_export::StepOptions::default(),
        Tol::witness(),
    )
    .expect_err("the STEP writer has no printer for the kind");
    assert!(
        matches!(
            step,
            step_export::StepExportError::UnsupportedSurface { kind: "approx", .. }
        ),
        "expected the kind refusal, got {step_at}",
        step_at = step.render(geom_brep::recourse::Reading::Build)
    );
}

/// **A rim stated as a ROW in another chart takes its own image, never a
/// constant one.** The approximated cap is moved onto a fresh key
/// holding the same surface, so its rims stay described as iso images
/// in the OLD chart, and two of them are rows there (`v` fixed, `u`
/// moving). Re-derived on the new chart, each of the cap's four rims is
/// an exact iso line with one moving channel, and each certifies. A
/// derivation that read a stated row as a column would build
/// `pl = (0, 0)`, a point, which certification refuses.
#[test]
fn a_rim_stated_as_a_row_in_another_chart_takes_its_own_image() {
    let d = 0.05;
    let (mut body, face) = box_with_approx_cap(d, MINT_TARGET);
    let record = body.get_face(face).unwrap().surface;
    let same = body.surface_slot(record).unwrap().clone();
    // Lifts RechartStrandsDescriptions: the cap on a fresh key holding
    // the same slot, its rims still described in the old chart, is the
    // row's premise.
    body.set_face_surface_unvouched_for_tests(
        face,
        FaceSurface::Slot {
            slot: same,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    let chart = body.face_surface(face).unwrap().clone();
    let rims: Vec<_> = body
        .half_edges()
        .map(|(k, _)| k)
        .filter(|&k| body.face_of_half_edge(k) == Some(face))
        .collect();
    assert_eq!(rims.len(), 4, "the cap has four rims");
    for h in rims {
        let mut fresh = body.clone();
        fresh.detach_pcurve(h);
        let image = topo::pcurve_of(&fresh, h, band).unwrap();
        let Some((_, pl)) = image.iso_line_form() else {
            panic!("{h:?}: a straight rim on the cap's chart is an iso line: {image:?}")
        };
        assert!(
            (pl.x == 0.0) != (pl.y == 0.0),
            "{h:?}: exactly one channel moves, so the image is a row or a column: {pl:?}"
        );
        let curve = fresh
            .get_curve_geom(
                fresh
                    .get_edge(fresh.get_half_edge(h).unwrap().edge)
                    .unwrap()
                    .curve,
            )
            .and_then(topo::CurveGeom::certified)
            .unwrap();
        let (t0, t1) = curve.params();
        geom_brep::PcurveCache::certify(image, t0, t1, curve.carrier(), &chart, band)
            .unwrap_or_else(|e| panic!("{h:?}: the rim's image certifies: {e:?}"));
    }
}
