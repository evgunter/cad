//! **Where a rim row stated at two levels can be reached from,
//! measured** (issue 1588). These rows pin the one door that builds one
//! with on-surface data, and what the import re-mint and the mesh lane
//! do with it.
//!
//! The shape is a sphere whose one rim row is stated as TWO arcs at
//! latitudes `v` and `v + Δv`, both circles exactly on the sphere, the
//! two junction vertices at the mean latitude. Certification pins each
//! junction to each carrier within ε, so the row constructs while
//! `R·Δv/2` is inside the endpoint band: the row's two levels are up
//! to `2ε` apart where a certifying door builds it. Both edges are decided by
//! rounding at the band's own boundary — at `R·Δv = 2ε` each junction
//! sits exactly `ε` off its carriers, which the endpoint pin escalates
//! at the default ε and admits at `ε = 1e-6` (residual
//! `9.999999995839272e-7`) — so the rows pin the interior of the
//! window and the escalation past it, never the edges. MESH-8's argument that a rim through two points is unique
//! holds for exact incidence; the endpoint band is what opens this
//! window.
//!
//! **The pcurve re-mint does not close the window.** It decides each
//! junction's deck element and not its chart-v jump (a joint's 3-D
//! coincidence follows from the rows' envelopes and the endpoint
//! pinning), so it mints every gap the certifying doors construct, and
//! the import door, which re-mints through it, no longer refuses
//! `R·Δv ≥ ε` there. Its reach through import is unmeasured since
//! (`work/tesslane/rim-continuation-import-reach-reopened-by-the-deck-element-walk.md`).
//!
//! **Through the Euler doors the shape is a rim-only cap**: a sphere
//! face whose one loop is two rim arcs and no meridian. With the gap
//! inside the band, the shape door and the flux lane answer on the same
//! undecidable gap (the shape door on `props_rim_side`, the flux lane
//! on its loop's closure, `props_loop_closed`); at `Δv = 0` the
//! door admits the face and the flux lane measures it under its bit —
//! the two caps sum to the sphere's closed forms. `mesh::tessellate`
//! refuses it typed either way, at the lift's door: as built the body
//! stores no chart row (`DomainUnread { Gap }`), and minted, the cap's
//! loop winds the chart round the pole (`DomainUnread { OuterOpen }`).
//!
//! Offsets are derived from the run's own ε: this file is on CI's
//! `eps ∈ {default, 1e-6, 1e-12}` matrix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_brep::certify::{CertCheck, CertifyError};
use geom_brep::props::{
    PropsError, curved_face, iso_rectangle_sides, require_iso_rectangle, require_one_chart_branch,
};
use geom_core::Tol;
use geom_core::{Band, Point3, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};
use topo::{Body, EulerOpError};

/// The sphere under every row: R = 10 mm about +Z at the origin.
const RS: f64 = 0.010;
/// The lower rim's latitude.
const V1: f64 = 0.5;

/// The cap above a rim row stated as two on-sphere arcs at latitudes
/// `V1` and `V1 + dv`, and its complement, through the Euler doors;
/// the two junctions sit at the mean latitude. `Err` is the door's own
/// typed answer, which is the row's when the junctions leave the
/// endpoint band.
fn two_level_rim_cap(dv: f64) -> Result<Body<f64>, EulerOpError> {
    let tol = Tol::witness();
    let vm = V1 + 0.5 * dv;
    let a = Point3::new(RS * vm.cos(), 0.0, RS * vm.sin());
    let b = Point3::new(-RS * vm.cos(), 0.0, RS * vm.sin());
    let rim = |v: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, RS * v.sin()),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(RS * v.cos()),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, true).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(RS, geom_core::Tol::witness()),
            },
            sense: true,
        },
    )
    .unwrap();
    let e1 = body.mev(
        MevSite::Lone {
            r#loop: seed.r#loop,
        },
        b,
        EdgeCurveSpec::arc_of_circle(rim(V1), 0.0, core::f64::consts::PI).unwrap(),
        tol,
    )?;
    body.mef(
        MefSite::Chords {
            he1: e1.he_minus,
            he2: e1.he_plus,
        },
        EdgeCurveSpec::arc_of_circle(rim(V1 + dv), core::f64::consts::PI, core::f64::consts::TAU)
            .unwrap(),
        FaceSurface::Inherit,
        tol,
    )?;
    Ok(body)
}

/// **The certifying doors build a two-level rim row inside the
/// endpoint band, and escalate past it**: at `R·Δv = 0.5ε`, `1.5ε` and
/// `1.9ε` the body constructs; at `3ε` (each junction `1.5ε` off its
/// carriers, inside the endpoint pin's ambiguity band) the door
/// ESCALATES at `EndpointStart` before any body exists — a typed
/// `Escalated`, not a refusal. The `2ε` edge is rounding-decided
/// (module docs) and is not pinned.
#[test]
fn the_certifying_doors_build_a_two_level_rim_row_inside_the_endpoint_band() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for f in [0.5, 1.5, 1.9] {
        assert!(
            two_level_rim_cap(f * eps / RS).is_ok(),
            "the two-level row builds at {f} ε"
        );
    }
    let escalated = two_level_rim_cap(3.0 * eps / RS);
    assert!(
        matches!(
            &escalated,
            Err(EulerOpError::DescriptionUncertified {
                error: CertifyError::Escalated {
                    check: CertCheck::EndpointStart,
                    ..
                },
                ..
            })
        ),
        "a junction 1.5ε off both carriers is the endpoint pin's to escalate: {escalated:?}"
    );
}

/// **The rim-only cap the Euler doors state is no face of this kernel**:
/// each of its two faces holds a pole inside it, so tier 3 names the
/// north pole in one and the south in the other.
#[test]
fn tier_3_refuses_each_rim_only_cap_for_the_pole_inside_it() {
    use geom_brep::chart_singularity::Singularity;
    let tol = Tol::witness();
    let body = two_level_rim_cap(1.5 * tol.eps() / RS).unwrap();
    let errors = topo::validate_geometric(&body, tol).unwrap_err();
    let mut named: Vec<(topo::FaceKey, Singularity)> = errors
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::ChartSingularityNotAVertex {
                face,
                point,
                lies: topo::SingularityLies::Interior,
            } => Some((*face, *point)),
            _ => None,
        })
        .collect();
    named.sort_by_key(|&(_, p)| p == Singularity::South);
    let faces: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
    assert_eq!(named.len(), 2, "one pole per face: {errors:?}");
    assert_eq!(
        (named[0].1, named[1].1),
        (Singularity::North, Singularity::South),
        "{errors:?}"
    );
    assert!(
        named[0].0 != named[1].0 && named.iter().all(|(f, _)| faces.contains(f)),
        "each face holds its own pole: {errors:?}"
    );
}

/// **The re-mint admits every gap the certifying doors build — the
/// record, pinned on one body with no file.** `topo::mint_pcurves` is
/// the gate `import_step` re-mints through, and it no longer decides the
/// junction's chart-v jump: a joint's 3-D coincidence follows from the
/// two rows' envelopes and the endpoint pinning, and the walk decides
/// only its deck element. So every gap the certifying doors construct
/// (`R·Δv` inside the endpoint band) mints.
#[test]
fn the_remint_admits_every_gap_the_certifying_doors_build() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mint_ok = |f: f64| {
        two_level_rim_cap(f * eps / RS)
            .ok()
            .is_some_and(|mut body| topo::mint_pcurves(&mut body, tol).is_ok())
    };
    for f in [0.5, 1.5, 1.9] {
        assert!(mint_ok(f), "the row at {f}ε mints");
    }
    // Past the joint bound nothing reaches the walk: the door that
    // builds the cap refuses a 100ε gap (its endpoint pin), and a
    // minted rim row moved 100ε along the meridian does not certify, so
    // no row can carry the gap to a joint.
    assert!(
        two_level_rim_cap(100.0 * eps / RS).is_err(),
        "a 100ε gap is refused where the cap is built"
    );
    let mut body = two_level_rim_cap(0.5 * eps / RS).unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    let band = Band::linear(tol).unwrap();
    let moved = body
        .half_edges()
        .find_map(|(he, h)| {
            let row = body.pcurve(he)?;
            row.pcurve().harmonic_form()?;
            let edge = body.get_edge(h.edge)?;
            let Some(topo::CurveGeom::Certified(curve)) = body.get_curve_geom(edge.curve) else {
                return None;
            };
            let face = body.face_of_half_edge(he)?;
            let sphere = body.face_surface(face).ok()?;
            let shifted = row.pcurve().translate(0.0, 100.0 * eps / RS);
            let (t0, t1) = row.params();
            Some(geom_brep::PcurveCache::certify(
                shifted,
                t0,
                t1,
                curve.carrier(),
                sphere,
                band,
            ))
        })
        .expect("the cap stores a harmonic rim row");
    assert!(
        moved.is_err(),
        "a rim row 100ε off its carrier does not certify"
    );
}

/// **Nothing that meshes or measures consumes the discarded
/// coordinate**, and the branch door, the shape door and the flux lane
/// each answer the rim-only cap on their own terms. The BRANCH door
/// admits it either way — no span contains a pole, which is a question
/// about arcs and not about the gap — while the other two turn on the
/// GAP, which is the coordinate this unit's row is about:
///
/// * **`Δv = 0`** — the two arcs state ONE rim circle, so the body is a
///   sphere split by one rim into two caps, each holding a pole in its
///   interior. The rim has a pole on each side, so its loop encodes no
///   side and each cap measures under its bit by Gauss–Bonnet: the two
///   sum to `4πR³/3`, which `topo/tests/props_sphere_cap_door.rs`
///   weighs directly. The shape door admits
///   it: with `lo == hi` no rim sits at an extreme rather than the
///   other, so its rim-side companion has nothing to compare and extent
///   is not a shape question.
/// * **`R·Δv` inside the ambiguity band** — the two arcs end a sub-band
///   gap apart, so whether they meet is exactly what cannot be decided.
///   **Both** the shape door and the flux lane say so: the door's
///   rim-side unanimity asks which extreme each rim sits at and
///   escalates `props_rim_side` typed, and the flux lane escalates its
///   closure decide `props_loop_closed` typed.
///
/// What `mesh::tessellate` answers for the same two bodies is the next
/// row.
#[test]
fn the_shape_door_admits_the_rim_only_cap_and_the_flux_lane_reads_the_gap() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut caps = Vec::new();
    for (f, in_band) in [(1.5, true), (0.0, false)] {
        let body = two_level_rim_cap(f * tol.eps() / RS).unwrap();
        for (fk, face) in body.faces() {
            let surface = body.face_surface(fk).unwrap();
            let (outer, _) =
                topo::props::loop_edges(body.cycle_loop(face.outer).expect("a cycle loop"))
                    .unwrap();
            assert_eq!(outer.len(), 2, "a rim-only loop: two arcs, no meridian");
            assert_eq!(require_one_chart_branch(surface, &outer, band), Ok(()));
            let door = require_iso_rectangle(surface, &outer, band);
            let flux = curved_face(surface, &outer, face.sense, band);
            if in_band {
                assert!(
                    matches!(
                        &door,
                        Err(PropsError::Escalated { cause, .. })
                            if cause.predicate == Some("props_rim_side")
                    ),
                    "the gap is undecidable at the door too: {door:?}"
                );
                assert!(
                    matches!(
                        &flux,
                        Err(PropsError::Escalated { cause, .. })
                            if cause.predicate == Some("props_loop_closed")
                    ),
                    "{flux:?}"
                );
            } else {
                assert_eq!(door, Ok(()));
                assert_eq!(
                    iso_rectangle_sides(surface, &outer, band),
                    Ok(vec![geom_brep::IsoFamily::V; 2]),
                    "a rim-only cap: both arcs certified rims"
                );
                caps.push(flux.unwrap_or_else(|e| panic!("a rim-only cap measures: {e:?}")));
            }
        }
    }
    // The two caps of one sphere: their areas sum to `4πR²` and their
    // fluxes to `3V = 4πR³`.
    let area: f64 = caps.iter().map(|c| c.area).sum();
    let flux: f64 = caps.iter().map(|c| c.flux).sum();
    let tau = core::f64::consts::TAU;
    assert_eq!(caps.len(), 2, "one sphere, two rim-only caps");
    assert!(
        (area - 2.0 * tau * RS * RS).abs() < 1e-12 * area,
        "the two caps' areas sum to 4πR²: {area}"
    );
    assert!(
        (flux - 2.0 * tau * RS.powi(3)).abs() < 1e-12 * flux,
        "and their fluxes to 3V = 4πR³: {flux}"
    );
}

/// **The mesh lane refuses the rim-only cap typed, at zero gap and in
/// the band, at one door.** Both faces of the body are rim-only sphere
/// caps, so `tessellate` answers for the first in arena order. As built
/// the body stores no chart row, and a face with none refuses `Gap`; with
/// its rows minted, the cap's loop winds the chart once round the pole
/// and refuses `OuterOpen`, at zero gap and in the band alike.
#[test]
fn the_mesh_lane_refuses_the_rim_only_cap_typed_at_zero_gap_and_in_the_band() {
    use topo::pcurves::RingPlacementError as Door;
    let tol = Tol::witness();
    let first_face = |body: &Body<f64>| {
        let (first, _) = body.faces().next().expect("the body has two faces");
        first
    };
    for gap in [0.0, 1.5 * tol.eps() / RS] {
        let body = two_level_rim_cap(gap).unwrap();
        let first = first_face(&body);
        let got = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-4,
            tol,
        )
        .map(|_| ());
        assert!(
            matches!(&got, Err(mesh::TessellateError::DomainUnread { face, cause })
                if *face == first && matches!(**cause, Door::Gap(_))),
            "gap {gap:e}, as built: {got:?}"
        );
        let mut minted = body;
        topo::mint_pcurves(&mut minted, tol)
            .unwrap_or_else(|e| panic!("gap {gap:e}: the cap's rows mint: {e:?}"));
        let got = mesh::tessellate(
            &topo::test_support::finished("the body", minted.clone(), geom_core::Tol::witness()),
            1e-4,
            tol,
        )
        .map(|_| ());
        assert!(
            matches!(&got, Err(mesh::TessellateError::DomainUnread { face, cause })
                if *face == first && matches!(**cause, Door::OuterOpen { .. })),
            "gap {gap:e}, minted: {got:?}"
        );
    }
}
