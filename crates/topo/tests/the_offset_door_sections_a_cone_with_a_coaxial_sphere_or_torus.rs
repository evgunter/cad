//! **The offset door sections a cone with a coaxial sphere or torus**
//! (`topo::section_near`, the derive `offset_derive::section_closed`
//! shares): the section value names the coaxial door
//! (`geom_brep::ClosedDoor::ConeSphereCoaxial` or `ConeTorusCoaxial`),
//! the door reads the circles, and the circle nearest the seed is the
//! section's. A native row of the arm the STEP
//! build reaches through the same door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

fn on_both(c: &Curve3<f64>, a: &Surface<f64>, b: &Surface<f64>) {
    for t in [0.0, 1.3, 2.9, 4.4] {
        let p = c.eval(t);
        let r = |s: &Surface<f64>| geom_brep::implicit_residual(s, p).abs();
        assert!(
            r(a) < 1e-12 && r(b) < 1e-12,
            "the section lies on both at t = {t}: {c:?}"
        );
    }
}

fn derived(cone: &Surface<f64>, other: &Surface<f64>, seed: &Curve3<f64>) -> Curve3<f64> {
    let span = (0.0, core::f64::consts::TAU);
    let region = geom_brep::Reach::of_span(seed, span).expect("the seed has a region");
    let band = Band::linear(Tol::witness()).expect("the run's band forms");
    match topo::section_near(
        None::<geom_core::NoLane>,
        (cone, other),
        (seed, span),
        (&region).into(),
        geom_core::test_support::fixture_lever(1.0),
        band,
    ) {
        Ok(Ok(c)) => c,
        other => panic!("the coaxial pair derives a circle: {other:?}"),
    }
}

#[test]
fn a_cone_and_a_coaxial_sphere_derive_their_circle() {
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u_ref),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), axis, u_ref),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let seed = Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        axis,
        geom_core::Size::fixture(1.0),
        u_ref,
    );
    let c = derived(&cone, &sphere, &seed);
    on_both(&c, &cone, &sphere);
    assert!(
        matches!(&c, Curve3::Circle(k) if (k.radius() - 1.0).abs() < 1e-12),
        "the circle at the sphere's equator, away from the apex: {c:?}"
    );
}

#[test]
fn a_cone_and_a_coaxial_torus_derive_their_circle() {
    let axis = Vec3::new(0.0, 1.0, 0.0);
    let u_ref = Vec3::new(1.0, 0.0, 0.0);
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::new(0.0, -0.65625, 0.0), axis, u_ref),
        geom::ConeSlope::fixture(1.0_f64 / 6.0),
    ));
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.109375, 0.0), axis, u_ref),
        ring: geom::RingTorus::fixture(0.140625, 0.078125, geom_core::Tol::witness()),
    };
    let seed = Curve3::circle(
        Point3::new(0.0, 0.1875, 0.0),
        axis,
        geom_core::Size::fixture(0.140625),
        u_ref,
    );
    let c = derived(&cone, &torus, &seed);
    on_both(&c, &cone, &torus);
    assert!(
        matches!(&c, Curve3::Circle(k) if (k.radius() - 0.140625).abs() < 1e-12
            && (k.frame().origin().y - 0.1875).abs() < 1e-12),
        "the torus's top parallel, which the cone passes through: {c:?}"
    );
}
