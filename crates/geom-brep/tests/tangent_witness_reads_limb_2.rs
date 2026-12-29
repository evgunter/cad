//! **A tangent witness's zeroth order is C2's limb 2** (C7): the carrier
//! within ε of each surface between samples, read by the reader every
//! `Intersection` carrier's limb 2 reads through. A torus's meridian, a
//! Villarceau circle and a coaxial latitude each lie on the torus exactly,
//! and limb 2 bounds each within ε of it and of its partner; a meridian
//! lifted a hundred ε off (`1e-7` m at the default row) is limb 2's
//! measured miss. The edge certificate then reads the meridian to the
//! drift gate (the circle is off the torus's axis) and certifies the
//! coaxial latitude.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::surf::arena2;
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{
    AnalyticRung3Refusal, CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, NurbsLane,
    SurfacePair,
};
use geom_core::{Point3, Vec3};

fn frame(o: Point3<f64>, axis: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, axis, u)
}

/// Torus `R = 1`, `r = 0.2` about z.
fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: frame(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(1.0, 0.2, geom_core::Tol::witness()),
    }
}

/// The ball on the torus's spine at `(1, 0, 0)`, and the meridian there
/// lifted radially by `lift`.
fn meridian(lift: f64) -> (Surface<f64>, Curve3<f64>) {
    let ball = Surface::Sphere {
        frame: frame(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.2, geom_core::Tol::witness()),
    };
    let circle = Curve3::circle(
        Point3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        geom_core::Size::fixture(0.2 + lift),
        Vec3::new(1.0, 0.0, 0.0),
    );
    (ball, circle)
}

/// The bitangent plane of [`torus`] and one of its Villarceau circles.
fn villarceau() -> (Surface<f64>, Curve3<f64>) {
    let (big, small) = (1.0f64, 0.2f64);
    let tilt = (small / big).asin();
    let m = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
    let u = Vec3::new(tilt.cos(), 0.0, tilt.sin());
    let plane = Surface::Plane {
        frame: frame(Point3::origin(), m, u),
    };
    (
        plane,
        Curve3::circle(
            Point3::new(0.0, small, 0.0),
            m,
            geom_core::Size::fixture(big),
            u,
        ),
    )
}

/// The cylinder about the torus's axis tangent to its outer equator, and
/// that equator.
fn equator() -> (Surface<f64>, Curve3<f64>) {
    let bore = Surface::Cylinder {
        frame: frame(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.2, geom_core::Tol::witness()),
    };
    let circle = Curve3::circle(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.2),
        Vec3::new(1.0, 0.0, 0.0),
    );
    (bore, circle)
}

const WHOLE: (f64, f64) = (0.0, core::f64::consts::TAU);

#[test]
fn the_meridian_villarceau_and_coaxial_witnesses_clear_through_limb_2() {
    let lane = NurbsLane::<f64>::certified();
    for (what, (partner, circle)) in [
        ("meridian", meridian(0.0)),
        ("villarceau", villarceau()),
        ("coaxial", equator()),
    ] {
        for (side, surface) in [("torus", torus()), ("partner", partner)] {
            let got = lane.tangent_witness(&circle, WHOLE, &surface, band());
            assert_eq!(got, Ok(()), "{what}, {side}: limb 2 clears");
        }
    }
}

#[test]
fn a_meridian_lifted_a_hundred_eps_is_limb_2s_measured_miss() {
    let lane = NurbsLane::<f64>::certified();
    let (ball, circle) = meridian(100.0 * band().zero());
    for (side, surface) in [("torus", torus()), ("ball", ball)] {
        match lane.tangent_witness(&circle, WHOLE, &surface, band()) {
            Err(AnalyticRung3Refusal::Limb { margin, .. }) => {
                assert!(!margin.is_invalid(), "{side}: the measured margin");
            }
            other => panic!("{side}: a measured miss: {other:?}"),
        }
    }
}

/// The edge certificate along the half circle `[0, π]` of `circle`
/// between the torus and `partner`.
fn certify(partner: Surface<f64>, circle: Curve3<f64>) -> Result<EdgeCurve<f64>, CertifyError> {
    let pi = core::f64::consts::PI;
    let (k1, k2, map) = arena2(torus(), partner);
    let (p0, p1) = (circle.eval(0.0), circle.eval(pi));
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::TangentIntersection {
            pair: SurfacePair::new(k1, k2),
            witness: circle.eval(0.5 * pi),
        },
        carrier: geom_brep::StatedCurve::new(circle),
        param_start: 0.0,
        param_end: pi,
    };
    EdgeCurve::certify(
        spec,
        p0,
        p1,
        |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
}

#[test]
fn the_certificate_reads_the_meridian_to_the_drift_gate_and_certifies_the_equator() {
    let (ball, circle) = meridian(0.0);
    match certify(ball, circle) {
        Err(CertifyError::TangentDriftUnargued {
            surface: geom::SurfaceKind::Torus,
        }) => {}
        other => panic!("the meridian is off the torus's axis: {other:?}"),
    }
    let (bore, circle) = equator();
    let got = certify(bore, circle);
    assert!(got.is_ok(), "the coaxial equator certifies: {got:?}");
}

/// **A small torus's limb 2 reads its lever as the length it is**: a
/// torus `R = 900ε`, `r = 100ε` and its top latitude circle, exactly on
/// it. The lever's sign is `ρ + R − r`'s, about `1700ε`, while the area
/// `(ρ + R)² − r²` it carries lies under ε at ε 1e-9 and 1e-12, where an
/// area decided against the band read zero and the limb had no bound.
#[test]
fn a_small_toruss_lever_is_decided_as_a_length() {
    let eps = band().zero();
    let s = 100.0 * eps;
    let small = Surface::Torus {
        frame: frame(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(9.0 * s, s, geom_core::Tol::witness()),
    };
    let top = Surface::Plane {
        frame: frame(
            Point3::new(0.0, 0.0, s),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let latitude = Curve3::circle(
        Point3::new(0.0, 0.0, s),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(9.0 * s),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let got = geom_brep::analytic_edge_limbs(&latitude, WHOLE, &small, &top, band());
    assert_eq!(
        got.map(|_| ()),
        Ok(()),
        "limb 2 bounds the latitude against both"
    );
}
