//! **The certificate's `tangent_gap_hull_sup` reads the pair's SIGNED
//! separation** `r₁ − σ·r₂` between samples, on one partition both
//! surfaces share, never the two surfaces' distances summed. Two
//! fixtures, a unit sphere and a unit cylinder about one axis:
//!
//! - the sphere's centre `δ` off the axis, read along the circle halfway
//!   between them: the separation is `−δ·cos t`, each residual half of
//!   it, so the edge certifies up to the band's edge, `δ = 0.985ε`, where
//!   a sum of the two distances would read `0.985ε` plus both bounds'
//!   slack;
//! - the two exactly touching along their shared equator, the witness
//!   circle displaced `0.8ε` off both along the shared normal: each
//!   distance is `0.8ε` and their sum `1.6ε`, while the separation, the
//!   claim, is zero, and the edge certifies.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::arena2;
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::{Point3, Vec3};

fn frame(o: Point3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
}

/// The edge along `carrier` over `[0, π]` between a unit sphere centred
/// at `ball` and the unit cylinder about the z axis.
fn certify(ball: Point3<f64>, carrier: Curve3<f64>) -> Result<EdgeCurve<f64>, CertifyError> {
    let sphere = Surface::Sphere {
        frame: frame(ball),
        radius: 1.0,
    };
    let bore = Surface::Cylinder {
        frame: frame(Point3::origin()),
        radius: 1.0,
    };
    let pi = core::f64::consts::PI;
    let (k1, k2, map) = arena2(sphere, bore);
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
    EdgeCurve::certify(
        spec,
        p0,
        p1,
        |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_core::test_support::fixture_lever(1.0),
        band(),
        geom_brep::NurbsLane::certified(),
    )
}

fn circle(center: Point3<f64>, radius: f64) -> Curve3<f64> {
    Curve3::circle(
        center,
        Vec3::new(0.0, 0.0, 1.0),
        radius,
        Vec3::new(1.0, 0.0, 0.0),
    )
}

#[test]
fn an_off_axis_ball_certifies_to_the_bands_edge() {
    let eps = band().zero();
    for delta in [0.5 * eps, 0.985 * eps] {
        let got = certify(
            Point3::new(delta, 0.0, 0.0),
            circle(Point3::new(0.5 * delta, 0.0, 0.0), 1.0),
        );
        assert!(got.is_ok(), "δ = {delta:e}: {got:?}");
    }
}

#[test]
fn a_witness_displaced_along_the_normal_reads_the_separation_not_the_sum() {
    let eps = band().zero();
    let lift = 0.8 * eps;
    let carrier = circle(Point3::origin(), 1.0 + lift);
    // The premise: the witness stands `0.8ε` off each surface, so the
    // two distances sum past ε.
    let p = carrier.eval(1.0);
    let sphere = Surface::Sphere {
        frame: frame(Point3::origin()),
        radius: 1.0,
    };
    let bore = Surface::Cylinder {
        frame: frame(Point3::origin()),
        radius: 1.0,
    };
    let (r1, r2) = (
        geom_brep::implicit_residual(&sphere, p),
        geom_brep::implicit_residual(&bore, p),
    );
    assert!(r1.abs() + r2.abs() > eps, "the sum: {r1:e} + {r2:e}");
    let got = certify(Point3::origin(), carrier);
    assert!(got.is_ok(), "the separation is zero: {got:?}");
}
