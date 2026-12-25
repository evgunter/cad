//! **A rim arc lying on a cylinder, beside a spline wall.** A cylinder
//! `r = 0.5`, `z ∈ [0, 1]`, and a tube of the same section swept from its
//! top: the tube's flat start cap sits flush on the cylinder's top disc,
//! so each arc of the cap's rim lies on the cylinder's wall, and one of
//! the arc's two faces is the tube's spline wall. The boolean reads the
//! arc on the wall (`LiesOn`) and takes it when both its faces are
//! decided distinct from the wall; the spline one is read distinct where
//! every Bézier piece of its net has a point off the cylinder
//! (`reduce::spline_off_carrier`).
//!
//! The union then reads past the tube's seams, each ending on the
//! cylinder's top rim within the band of its wall: the boundary pass reads
//! the seam's meeting with the rim at its start, whose stretch is the
//! start's, and the run past it, placed once, lies off the wall's face
//! (C5's curve × face clause, `crates/geom-brep/README.md`). It stops
//! further on, describing an edge it minted between the cylinder's top
//! disc and a tube wall. At ε 1e-6 the union stops before the rim, on a
//! sector side's curvature charge read in band.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Arc2, Point2, Point3, Tol};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude, sweep_body};
use topo::{AtRestBody, BooleanError};

use crate::common::normal_start_place;

const R: f64 = 0.5;

fn tol() -> Tol {
    Tol::witness()
}

/// The circle of radius [`R`] about the sketch origin, as two half arcs.
fn circle() -> ProfileLoop<f64> {
    RawLoop::new((0..2).map(|k| {
        let at = PI * f64::from(k);
        (
            Point2::new(R * at.cos(), R * at.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: R,
                sweep: PI,
            }),
        )
    }))
}

/// The cylinder `r = R`, `z ∈ [0, 1]`.
fn cylinder() -> AtRestBody<f64> {
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle()])
        .validate(tol())
        .unwrap();
    let body = extrude(
        &profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .unwrap()
    .body;
    topo::test_support::finished("the cylinder", body, tol())
}

/// The quadratic spine from `(0, 0, 1)` leaving along `+z`, through
/// `(0, 0, 2)` toward `end`.
fn spine(end: Point3<f64>) -> NurbsCurve3<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = vec![Point3::new(0.0, 0.0, 1.0), Point3::new(0.0, 0.0, 2.0), end];
    NurbsCurve3::new(kv, control, vec![1.0; 3]).unwrap()
}

/// The circle swept along [`spine`] to `end`, at nine stations, cubic
/// along the spine.
fn tube(end: Point3<f64>) -> AtRestBody<f64> {
    let path = spine(end);
    let body = sweep_body::<f64>(&[circle()], normal_start_place(&path), &path, 9, 3, tol())
        .unwrap()
        .body;
    topo::test_support::finished("the tube", body, tol())
}

/// The tube bends toward `+x`, so its wall leaves the cylinder above
/// the rim on every piece: the rim arc is taken, and the union goes on.
/// Past the tube's seams on the rim, the stretch of each seam's start is
/// the start's and the run past it lies off the cylinder's wall, so no
/// seam escalates against the rim (the stop before, `CurvedPierceEscalated`
/// on the seam `6v1` against the wall `3v1`, `Crossing(OnEdge)`). The
/// union stops describing the edge `11v3` it minted on the cylinder's top
/// disc and a tube wall, whose certificate's transversality tube reads
/// an enclosure holding zero and reaching past the band
/// (about `[−2.7e-5, 5.1e-7]` at the default ε), which proves no bound
/// and so escalates as the tube's failure to read the crossing
/// (`geom_brep::ssi::certify::tube_enclosure_undecided`, PR 8922), not as
/// a decided sliver (`TubeStraddles`) as it did before that PR. Its cost:
/// `work/ssiedge/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes.md`.
/// The same holds with every reduction taking its vertex pairs and their
/// records in reverse (`test_support::with_vertex_pairs_reversed`), where
/// that edge is minted `9v3`.
///
/// At ε 1e-6 the union stops before the rim, in both orders: a bound's
/// side charged for the other sector's curvature
/// (`topo::BoundSideRead::SectorSideCurved`) reads the valid margin `1.397e-6`,
/// inside the band `[1e-6, 1e-5]`, and escalates `PierceCurvature`;
/// asserted, margin and band. At the default ε and at 1e-12 the union
/// passes that charge and stops at the description above.
#[test]
fn a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder() {
    let union = || topo::union(&cylinder(), &tube(Point3::new(1.5, 0.0, 3.0)), tol());
    let (reversed, _) = topo::test_support::with_vertex_pairs_reversed(union);
    let runs = [
        ("as read", "EdgeKey(11v3)", union()),
        ("reversed", "EdgeKey(9v3)", reversed),
    ];
    if test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]) {
        for (order, _, got) in runs {
            let in_band = crate::common::escalation::in_band_on(
                &got,
                topo::BoundSideRead::SectorSideCurved.erased(),
            );
            assert_eq!(
                in_band.as_deref(),
                Some("1.397e-6 in Band { zero: 1e-6, escalate: 9.999999999999999e-6 }"),
                "{order}: at ε 1e-6 the sector side's curvature charge escalates at a valid \
                 margin in band: {got:?}"
            );
        }
        return;
    }
    for (order, minted, got) in runs {
        assert!(
            !matches!(
                got,
                Err(BooleanError::CurvedPierceUnsupported { .. }
                    | BooleanError::CurvedPierceEscalated { .. })
            ),
            "{order}: the cap's rim arc is taken, and the seams on the rim read past: {got:?}"
        );
        // The structure, not its text: the minted edge, the intersection
        // describer, and the certificate's tube whose enclosure holds zero.
        let straddles = |cause: &Option<Box<topo::EulerOpError>>| {
            matches!(
                cause.as_deref(),
                Some(topo::EulerOpError::DescriptionUncertified {
                    error: geom_brep::CertifyError::Escalated {
                        check: geom_brep::CertCheck::TransversalityTube,
                        cause,
                        ..
                    },
                    ..
                }) if geom_brep::ssi::certify::tube_enclosure_undecided(cause)
            )
        };
        assert!(
            matches!(
                &got,
                Err(BooleanError::EdgeUndescribed {
                    edge,
                    failure: topo::EdgeDescribeFailure::Intersection,
                    cause,
                    fitted: false,
                }) if format!("{edge:?}") == minted && straddles(cause)
            ),
            "{order}: the union stops describing the edge {minted} it minted on the top \
             disc and a tube wall: {got:?}"
        );
    }
}

/// **The cylinder's wall and each of the tube's clear by the two faces'
/// own reading.** The tube stands on the rim and leaves the cylinder's
/// wall there, so all of each wall but its first row stands past the end
/// of the cylinder's face, whatever the two surfaces do above it. Red
/// without that reading: a pair is refused at a tangency of the surfaces.
#[test]
fn the_tubes_walls_stand_past_the_cylinders_face() {
    let (a, b) = (cylinder(), tube(Point3::new(1.5, 0.0, 3.0)));
    let kind = |body: &topo::Body<f64>, face| body.face_surface(face).unwrap().kind();
    let pairs: Vec<String> = topo::test_support::no_event_section_report(&a, &b, &[], tol())
        .expect("the section pass reads every pair")
        .into_iter()
        .filter(|(fa, fb, _)| {
            (kind(&a, *fa), kind(&b, *fb))
                == (geom::SurfaceKind::Cylinder, geom::SurfaceKind::Nurbs)
        })
        .map(|(_, _, verdict)| verdict)
        .collect();
    assert!(
        !pairs.is_empty() && pairs.iter().all(|v| v == "Ok([Faces])"),
        "{pairs:?}"
    );
}

/// **The tube is as many walls as its section has arcs, smooth all round.**
/// The section is two half arcs, each written in two pieces: each sweeps one
/// wall, whose normal is one across the place where the pieces join. At the
/// profile's own two vertices, where the half arcs meet tangent, the edge
/// between the two walls is a 180° wedge.
#[test]
fn the_tubes_two_walls_run_smoothly_round_it() {
    let t = tube(Point3::new(1.5, 0.0, 3.0));
    let walls: Vec<_> = t
        .faces()
        .filter_map(|(k, _)| match t.face_surface(k) {
            Ok(geom::Surface::Nurbs(s)) => Some(s.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(walls.len(), 2, "one wall a half arc");
    for s in &walls {
        let ku: Vec<(f64, usize)> = s.knot_values_u().runs().collect();
        assert!(
            matches!(ku[..], [(_, 4), (joint, 2), (_, 4)] if joint == 0.5),
            "a cubic with a C¹ joint between its arc's pieces: {ku:?}"
        );
    }
    let normal = |s: &geom::NurbsSurface<f64>, u: f64, v: f64| {
        let h = 1e-7;
        let du = (s.eval((u + h).min(1.0), v) - s.eval((u - h).max(0.0), v)) / h;
        let dv = (s.eval(u, v + h) - s.eval(u, v - h)) / (2.0 * h);
        let n = du.cross(dv);
        n / n.norm()
    };
    for s in &walls {
        for v in [0.1, 0.5, 0.9] {
            let (before, after) = (normal(s, 0.5 - 1e-6, v), normal(s, 0.5 + 1e-6, v));
            assert!(
                (before - after).norm() <= 1e-5,
                "the wall's normal across its arc's middle, v = {v}: {before:?} and {after:?}"
            );
        }
    }
    let mut seams = 0;
    for a in &walls {
        for b in &walls {
            if a.eval(1.0, 0.5).distance(b.eval(0.0, 0.5)) > 1e-9 {
                continue;
            }
            seams += 1;
            for v in [0.1, 0.5, 0.9] {
                let (na, nb) = (normal(a, 1.0, v), normal(b, 0.0, v));
                assert!(
                    (na - nb).norm() <= 1e-5,
                    "the two walls' normals at a seam, v = {v}: {na:?} and {nb:?}"
                );
            }
        }
    }
    assert_eq!(seams, 2, "one seam at each of the profile's vertices");
}
