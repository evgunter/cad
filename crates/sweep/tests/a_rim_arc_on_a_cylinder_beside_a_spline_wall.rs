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
//! The tube's walls are cut at each half arc's sub-arc joint, four
//! quarter walls, and a seam of the tube starts on the cylinder's top rim
//! and leaves the cylinder's wall across it, tangent to the wall to
//! fourth order. The seam's meeting with the wall is read as its own
//! start, which the seam leaves the face from across the rim (the
//! off-face reading's exit, `topo`'s `boolean::carrier_touch`), and the
//! union goes on to describe the edges it mints.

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
/// The tube's seams at its quarter joints start on the cylinder's top
/// rim tangent to its wall, and are read off the wall's face. The union
/// stops at the result, where a minted edge of the tube's spline wall
/// and a plane face does not certify its description
/// (`EdgeUndescribed`, `PlaneNurbs(TubeStraddles)`,
/// `work/ssiedge/a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero.md`).
/// The same holds with every reduction taking its vertex pairs and their
/// records in reverse (`test_support::with_vertex_pairs_reversed`).
#[test]
fn a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder() {
    let union = || topo::union(&cylinder(), &tube(Point3::new(1.5, 0.0, 3.0)), tol());
    let (reversed, _) = topo::test_support::with_vertex_pairs_reversed(union);
    for (order, got) in [("as read", union()), ("reversed", reversed)] {
        let Err(BooleanError::EdgeUndescribed {
            edge,
            failure: topo::EdgeDescribeFailure::Intersection,
            cause: Some(cause),
            fitted: false,
        }) = &got
        else {
            panic!(
                "{order}: past the rim arc and the seams, the union stops at a minted \
                 intersection edge's description: {got:?}"
            )
        };
        let topo::EulerOpError::DescriptionUncertified {
            edge: topo::EdgeSubject::Keyed(described),
            error:
                geom_brep::CertifyError::PlaneNurbs(geom_brep::PlaneNurbsRefusal::TubeStraddles {
                    verdict: geom_brep::recourse::Refused::Zero(_),
                    ..
                }),
        } = cause.as_ref()
        else {
            panic!("{order}: a plane and a spline wall's edge straddles no tube: {got:?}")
        };
        assert_eq!(described, edge, "{order}: the refusal names its own edge");
    }
}

/// **The tube's sub-arc joints are edges, and smooth ones.** The tube
/// sweeps one section, two half arcs, so every station holds its joints
/// at one place on the section: the sweep cuts each half arc's wall
/// there, four quarter walls with no interior `u` knot, and the edge
/// between two of them is a 180° wedge, the one-sided normals of its two
/// walls agreeing along it. The same holds at the profile's own two
/// vertices, where the half arcs meet tangent.
#[test]
fn the_tube_walls_sub_arc_joints_are_smooth_edges() {
    let t = tube(Point3::new(1.5, 0.0, 3.0));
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
