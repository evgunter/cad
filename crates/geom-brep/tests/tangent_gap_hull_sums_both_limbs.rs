//! **The certificate's `tangent_gap_hull_sup` reads the SUM of the two
//! surfaces' limb-2 bounds.** A unit sphere in a unit cylinder, its
//! centre `δ` off the axis, certified along the half circle halfway
//! between them: the separation is `−δ·cos t`, each residual half of it,
//! so every sample and each surface's limb 2 is within ε at `δ ≤ ε`, and
//! only the touch, their bounds summed, refuses at the band's edge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::arena2;
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{
    CertCheck, CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair,
};
use geom_core::{Point3, Vec3};

fn certify_half_circle(delta: f64) -> ([f64; 2], Result<EdgeCurve<f64>, CertifyError>) {
    let ball = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(delta, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    };
    let bore = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    };
    let carrier = Curve3::circle(
        Point3::new(0.5 * delta, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        1.0,
        Vec3::new(1.0, 0.0, 0.0),
    );
    let pi = core::f64::consts::PI;
    let lane = geom_brep::NurbsLane::<f64>::certified();
    let limb = |s: &Surface<f64>| {
        lane.tangent_witness(&carrier, (0.0, pi), s, band())
            .unwrap()
    };
    let bounds = [limb(&ball), limb(&bore)];
    let (k1, k2, map) = arena2(ball, bore);
    let (p0, p1) = (carrier.eval(0.0), carrier.eval(pi));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::TangentIntersection {
            pair: SurfacePair::new(k1, k2),
            witness: carrier.eval(0.5 * pi),
        },
        carrier,
        param_start: 0.0,
        param_end: pi,
    };
    (
        bounds,
        EdgeCurve::certify(
            spec,
            p0,
            p1,
            |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
            geom_core::test_support::fixture_lever(1.0),
            band(),
            lane,
        ),
    )
}

#[test]
fn the_certificates_gap_hull_sums_both_limbs() {
    let eps = band().zero();
    let (bounds, got) = certify_half_circle(0.985 * eps);
    // The fixture's premise: each surface's limb 2 clears alone, about
    // half the separation each, and their sum puts the touch past ε.
    assert!(
        bounds.iter().all(|&b| b <= 0.6 * eps),
        "each limb: {bounds:?}"
    );
    assert!(bounds[0] + bounds[1] > eps, "the sum: {bounds:?}");
    let (_, inside) = certify_half_circle(0.5 * eps);
    assert!(inside.is_ok(), "0.5ε certifies: {inside:?}");
    match got {
        Err(CertifyError::Escalated {
            check: CertCheck::TangentHull,
            ..
        }) => {}
        other => panic!("0.985ε: the gap hull refuses on the summed limbs: {other:?}"),
    }
}
