//! **A rim arc lying on a cylinder, beside a spline wall.** A cylinder
//! `r = 0.5`, `z ∈ [0, 1]`, and a tube of the same section lofted from its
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
use sweep::test_support::loft_along;
use sweep::{ExtrudeSide, Extrusion, extrude};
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
        Extrusion::straight(1.0, ExtrudeSide::Along),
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

/// The circle lofted along [`spine`] to `end`, through `copies` of it, cubic
/// along the spine.
fn tube(end: Point3<f64>, copies: usize) -> AtRestBody<f64> {
    let path = spine(end);
    let place = normal_start_place(&path);
    let body = loft_along::<f64>(&[circle()], place, &path, copies, 3, tol())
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
/// `work/ssi/a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes.md`.
/// The same holds with every reduction taking its vertex pairs and their
/// records in reverse (`test_support::with_vertex_pairs_reversed`), where
/// that edge is minted `9v3`.
///
/// At ε 1e-6 the union stops before the rim, in both orders: a bound's
/// side charged for the other sector's curvature
/// (`topo::BoundSideRead::SectorSideCurved`) is a bound, entered as one, so
/// its margin reads as the enclosure `[3.977e-6, ∞)`. Its floor lies
/// inside the band `[1e-6, 1e-5]`, and the read escalates `PierceCurvature`;
/// asserted, floor and band. At the default ε and at 1e-12 the union
/// passes that charge and stops at the description above.
///
/// The tube is lofted through five copies, whose walls leave the rim up to
/// 1.2° off upright. Through nine it builds
/// ([`the_cylinder_and_a_tube_through_nine_copies_are_one_body`]).
#[test]
fn a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder() {
    let union = || topo::union(&cylinder(), &tube(Point3::new(1.5, 0.0, 3.0), 5), tol());
    let (reversed, _) = topo::test_support::with_vertex_pairs_reversed(union);
    let runs = [
        ("as read", "EdgeKey(11v3)", union()),
        ("reversed", "EdgeKey(9v3)", reversed),
    ];
    if test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]) {
        for (order, _, got) in runs {
            let in_band = crate::common::escalation::lower_bound_in_band_on(
                &got,
                topo::BoundSideRead::SectorSideCurved.erased(),
            );
            assert_eq!(
                in_band.as_deref(),
                Some("≥ 3.977e-6 in Band { zero: 1e-6, escalate: 9.999999999999999e-6 }"),
                "{order}: at ε 1e-6 the sector side's curvature charge escalates at a bound \
                 whose floor is in band: {got:?}"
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
    let (a, b) = (cylinder(), tube(Point3::new(1.5, 0.0, 3.0), 9));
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

/// **The tube's sub-arc joints are edges, and smooth ones.** The tube
/// lofts one section, two half arcs, so every copy holds its joints
/// at one place on the section: the loft cuts each half arc's wall
/// there, four quarter walls with no interior `u` knot, and the edge
/// between two of them is a 180° wedge, the one-sided normals of its two
/// walls agreeing along it. The same holds at the profile's own two
/// vertices, where the half arcs meet tangent.
#[test]
fn the_tube_walls_sub_arc_joints_are_smooth_edges() {
    let t = tube(Point3::new(1.5, 0.0, 3.0), 9);
    let walls: Vec<_> = t
        .faces()
        .filter_map(|(k, _)| match t.face_surface(k) {
            Ok(geom::Surface::Nurbs(s)) => Some(s.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(walls.len(), 4, "the tube's wall is four quarter walls");
    for s in &walls {
        let ku: Vec<(f64, usize)> = s.knot_values_u().runs().collect();
        assert_eq!(ku.len(), 2, "a quarter wall is one span in u: {ku:?}");
    }
    let normal = |s: &geom::NurbsSurface<f64>, u: f64, v: f64| {
        let h = 1e-7;
        let du = (s.eval((u + h).min(1.0), v) - s.eval((u - h).max(0.0), v)) / h;
        let dv = (s.eval(u, v + h) - s.eval(u, v - h)) / (2.0 * h);
        let n = du.cross(dv);
        n / n.norm()
    };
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
    assert_eq!(seams, 4, "four seams, each between two quarter walls");
}

/// **The cylinder and a tube through nine copies are one body.** The tube's
/// walls leave the rim within 0.3° of upright, and the union holds all that
/// the two hold: they share the top disc and nothing more. At ε 1e-6 it
/// escalates on the pierce's curvature, as the tube through five does.
#[test]
fn the_cylinder_and_a_tube_through_nine_copies_are_one_body() {
    let (a, b) = (cylinder(), tube(Point3::new(1.5, 0.0, 3.0), 9));
    let union = topo::union(&a, &b, tol());
    if test_utils::kernel_limit::at_row(tol().eps(), &[1e-6]) {
        assert!(
            matches!(union, Err(BooleanError::Escalated(_))),
            "{union:?}"
        );
        return;
    }
    let union = union.unwrap_or_else(|e| panic!("the union builds: {e:?}"));
    let body = &union.body().expect("one body").body;
    assert_eq!(
        body.faces().count(),
        8,
        "two ends, two half walls, four quarters"
    );
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a body", b, tol());
    let (a, b, all) = (volume(&a), volume(&b), volume(body));
    let off = (all.volume - a.volume - b.volume).abs();
    assert!(
        off <= all.volume_pad + a.volume_pad + b.volume_pad + 1e-12,
        "{all:?} against {a:?} and {b:?}"
    );
}
