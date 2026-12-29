//! **A body holds an edge that ends at a crossing tangency only where
//! the tangency stands within ε of the edge's end** (C2's node end), at
//! the construction doors, where an edge's carrier is its author's.
//!
//! The rod along `x` about `(0, 0, 1)` of radius `1/√2` crosses the 45°
//! cone about `z` at `(0, ±½, ½)`, and one arc pair of their section is the
//! ellipse of the plane `z = ½ + x/√2`. The rod's stub above that plane is
//! capped by it; the cap is described on the cone instead, whose
//! section with the wall is the same ellipse, so the solid is the rod less
//! the cone's other side and every face stays where it was. Its rim is
//! split `off` ε past each crossing, and each arc is described as the
//! section on a spline carrier.
//!
//! With the splits within ε of the crossings the body is built and
//! finishes. Past ε on either side the door refuses each rim's description
//! at limb 3: the rim runs over the node, or stops short of it, and no
//! certificate says that it ends there. Red under a node taken as the
//! end's wherever it is found, 40 ε off: every pose then builds, and
//! finishes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4, PI};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::{
    AnalyticRung3Refusal, CertifyError, CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec,
    FaceSense, Rung3Limb, SurfacePair,
};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point2, Point3, Tol, UnitVec3, Vec3};
use profile::{ProfileLoop, RawLoop};
use sweep::{Revolution, revolve};
use topo::construction::{Construct as _, FaceSurface, MevSite, Rechart, Redescription};
use topo::{Body, Built, EulerOpError};

use crate::revolve_common::{axis_y, validated};

/// The ellipse at angle `t`, the crossings at `±3π/4`, where its speed is
/// one.
fn at(t: f64) -> Point3<f64> {
    let x = FRAC_1_SQRT_2 + t.cos();
    Point3::new(x, t.sin() * FRAC_1_SQRT_2, 0.5 + x * FRAC_1_SQRT_2)
}

fn velocity(t: f64) -> Vec3<f64> {
    Vec3::new(-t.sin(), t.cos() * FRAC_1_SQRT_2, -t.sin() * FRAC_1_SQRT_2)
}

fn angle(p: Point3<f64>) -> f64 {
    (p.y / FRAC_1_SQRT_2).atan2(p.x - FRAC_1_SQRT_2)
}

/// The ellipse from angle `a` to `b` as a `C¹` cubic, its spans doubling
/// from each end up to a step whose cubic stays within a tenth of ε of it.
fn arc(a: f64, b: f64, tol: Tol) -> NurbsCurve3<f64> {
    let half = 0.5 * (b - a);
    // A cubic Hermite span of length `h` misses by `h⁴/384`.
    let step = (30.0 * tol.eps()).powf(0.25);
    let mut side = vec![0.0];
    let mut x = half * 0.5f64.powi(16);
    while x.abs() < half.abs() {
        side.push(x);
        x += x.signum() * x.abs().min(step);
    }
    // The middle is a break, so the span that joins the two sides is no
    // longer than the others.
    let mut breaks: Vec<f64> = side.iter().map(|x| a + x).collect();
    breaks.push(a + half);
    breaks.extend(side.iter().rev().map(|x| b - x));
    let (mut control, mut knots) = (vec![at(a)], vec![0.0; 4]);
    for p in breaks.windows(2) {
        let h = (p[1] - p[0]) / 3.0;
        control.extend([at(p[0]) + velocity(p[0]) * h, at(p[1]) - velocity(p[1]) * h]);
        let k = (p[1] - a) / (b - a);
        knots.extend([k, k]);
    }
    control.push(at(b));
    knots.truncate(knots.len() - 2);
    knots.extend([1.0; 4]);
    let weights = vec![1.0; control.len()];
    NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), control, weights).unwrap()
}

/// The rod's stub above the plane `z = ½ + x/√2`.
fn stub(tol: Tol) -> Body<f64> {
    let (half, r) = (3.0, FRAC_1_SQRT_2);
    let rect = ProfileLoop::polygon([
        Point2::new(0.0, -half),
        Point2::new(r, -half),
        Point2::new(r, half),
        Point2::new(0.0, half),
    ]);
    let rod = revolve(&validated(vec![rect]), axis_y(), Revolution::Full, tol)
        .unwrap()
        .body;
    let along_x = Affine3::translation(Vec3::unit_z())
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -0.5 * PI)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.4);
    let rod = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&along_x, tol)).unwrap();
    let rod = sweep::test_support::finished("the rod along x", rod, tol);
    let plane = topo::splitting::SplitPlane {
        origin: Point3::new(0.0, 0.0, 0.5),
        normal: UnitVec3::new(
            Vec3::new(-FRAC_1_SQRT_2, 0.0, 1.0),
            topo::PoseQueryRead::UnitNorm,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    };
    let halves = topo::splitting::split(&rod, &plane, tol).expect("the plane splits the rod");
    Body::clone(halves.above.body().expect("the stub"))
}

/// Splits the ellipse edge that runs through angle `t` there.
fn split_at(body: &mut Body<f64>, t: f64, tol: Tol) {
    let want = at(t);
    let (edge, param) = body
        .edges()
        .find_map(|(key, e)| {
            let c = body.get_curve_geom(e.curve)?.certified()?;
            let Curve3::Ellipse(_) = c.carrier() else {
                return None;
            };
            let (t0, t1) = c.params();
            let off = |s: f64| (c.carrier().eval(s) - want).norm();
            let mut s = (0..=200)
                .map(|i| t0 + (t1 - t0) * f64::from(i) / 200.0)
                .min_by(|a, b| off(*a).total_cmp(&off(*b)))?;
            for _ in 0..20 {
                let v = c.carrier().deriv(s);
                s += (want - c.carrier().eval(s)).dot(v) / v.dot(v);
            }
            (t0 < s && s < t1 && off(s) < 1e-13).then_some((key, s))
        })
        .expect("an ellipse edge runs through the split");
    body.split_edge(edge, param, tol).expect("the rim splits");
}

/// The stub, its slanted cap described on the cone and its rim split `off`
/// ε past each crossing, with the cone's apex a vertex of the cap: a ruling
/// runs to it from the rim's vertex furthest from the crossings.
fn coned(stub: &Body<f64>, off: f64, tol: Tol) -> Result<Body<f64>, EulerOpError> {
    let mut b = Body::clone(stub);
    let node = 3.0 * FRAC_PI_4;
    for t in [node, 2.0 * PI - node] {
        split_at(&mut b, t + off * tol.eps(), tol);
    }
    let face = |b: &Body<f64>, wanted: fn(&Surface<f64>) -> bool| {
        let found = b
            .faces()
            .find(|(f, _)| b.face_surface(*f).is_ok_and(wanted));
        found.map(|(f, face)| (f, face.surface)).unwrap()
    };
    let (cap, _) = face(
        &b,
        |s| matches!(s, Surface::Plane { frame, .. } if frame.axis().z.abs() > 0.1),
    );
    let (_, wall) = face(&b, |s| matches!(s, Surface::Cylinder { .. }));
    // The cone goes in on a solid of its own, so that the rim's
    // descriptions can name its key.
    let seed = b.mvfs(Point3::new(9.0, 9.0, 9.0), FaceSense::ALONG)?;
    let cone = b.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
            )),
            sense: FaceSense::ALONG,
        },
    )?;
    let rim: Vec<_> = b
        .edges()
        .filter_map(|(key, e)| {
            let c = b.get_curve_geom(e.curve)?.certified()?;
            let Curve3::Ellipse(_) = c.carrier() else {
                return None;
            };
            let (t0, t1) = c.params();
            let [a, mut m, mut z] = [t0, 0.5 * (t0 + t1), t1].map(|t| angle(c.carrier().eval(t)));
            // The arc's own turn, from its start through its middle.
            m -= 2.0 * PI * ((m - a) / (2.0 * PI)).round();
            z -= 2.0 * PI * ((z - m) / (2.0 * PI)).round();
            let carrier = arc(a, z, tol);
            Some((
                key,
                Redescription::TakesCurve(EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(cone, wall),
                        selector: CurveSelector::Witness(carrier.eval(0.5)),
                    },
                    carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(carrier))),
                    param_start: 0.0,
                    param_end: 1.0,
                }),
            ))
        })
        .collect();
    assert!(rim.len() >= 2, "FIXTURE: the rim is the ellipse's arcs");
    b.set_face_surfaces_describing(
        vec![Rechart::shared(cone, cap, FaceSense::ALONG)],
        &rim,
        tol,
    )?;
    b.kvfs(seed.solid)?;
    let (he, from) = b
        .half_edges()
        .filter(|(he, _)| b.face_of_half_edge(*he) == Some(cap))
        .map(|(he, _)| (he, b.half_edge_start_point(he).unwrap()))
        .min_by(|(_, p), (_, q)| p.y.abs().total_cmp(&q.y.abs()))
        .unwrap();
    let mut ruling = EdgeCurveSpec::line_between(from, Point3::origin());
    ruling.description = EdgeDescriptionSpec::Chart {
        surface: cone,
        image: None,
        wrap: true,
        declared: None,
    };
    let site = MevSite::Fan { he1: he, he2: he };
    b.mev(site, Point3::origin(), ruling, tol)?;
    Ok(b)
}

#[test]
fn a_cap_is_described_on_the_cone_only_where_its_rim_ends_at_the_crossings() {
    let tol = Tol::witness();
    let stub = stub(tol);
    for off in [0.0, 0.5, -0.5] {
        let body = coned(&stub, off, tol)
            .unwrap_or_else(|e| panic!("{off} ε past the crossings the cap is described: {e:?}"));
        if let Err(e) = topo::finish(Built::of(body), tol) {
            panic!("{off} ε past the crossings the body finishes: {e:?}");
        }
    }
    for off in [35.0, -35.0, 1.1, -1.1] {
        match coned(&stub, off, tol) {
            Err(EulerOpError::DescriptionUncertified {
                error:
                    CertifyError::AnalyticRung3(AnalyticRung3Refusal::Escalated {
                        limb: Rung3Limb::Tube,
                        ..
                    }),
                ..
            }) => {}
            Err(e) => panic!("{off} ε past the crossings, refused otherwise: {e:?}"),
            Ok(body) => panic!(
                "{off} ε past the crossings the cap is described, and the body's finish is {:?}",
                topo::finish(Built::of(body), tol).map(drop)
            ),
        }
    }
}
