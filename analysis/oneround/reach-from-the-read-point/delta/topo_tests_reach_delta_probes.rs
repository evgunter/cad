//! Delta-review probes for PR 7661's fix pass (G2): poison at `root_along`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, UnitVec3, Vec3};

fn floor() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn tilted_line(s: f64) -> Curve3<f64> {
    Curve3::Line(geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::squared(Vec3::new((1.0 - s * s).sqrt(), 0.0, s)),
    })
}

fn circle() -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::origin(), Vec3::new(0.0, -0.6, 0.8), Vec3::unit_x()),
        1.0,
    ))
}

/// An infinite span: no cover, the reach poison. The line closed form.
#[test]
fn probe_g2_line_infinite_span() {
    let c = tilted_line(0.8e-9);
    let got = topo::root_along(&floor(), &c, 0.0, (&c, (f64::NEG_INFINITY, f64::INFINITY)), band());
    eprintln!("PROBE g2 line infinite span: {got:?}");
    assert!(got.is_err(), "a reach that is no number escalates: {got:?}");
}

/// An infinite span on a circle (the Newton).
#[test]
fn probe_g2_circle_infinite_span() {
    let c = circle();
    let got = topo::root_along(&floor(), &c, 0.1, (&c, (0.0, f64::INFINITY)), band());
    eprintln!("PROBE g2 circle infinite span: {got:?}");
    assert!(got.is_err(), "a reach that is no number escalates: {got:?}");
}

/// A NaN seed: the Newton stands at a NaN point.
#[test]
fn probe_g2_circle_nan_seed() {
    let c = circle();
    let got = topo::root_along(&floor(), &c, f64::NAN, (&c, (-1.0, 1.0)), band());
    eprintln!("PROBE g2 circle nan seed: {got:?}");
    assert!(got.is_err(), "a reach that is no number escalates: {got:?}");
}

/// A NaN-carrying edge region (a finite carrier, a NaN span end).
#[test]
fn probe_g2_circle_nan_span() {
    let c = circle();
    let got = topo::root_along(&floor(), &c, 0.1, (&c, (f64::NAN, 1.0)), band());
    eprintln!("PROBE g2 circle nan span: {got:?}");
    assert!(got.is_err(), "a reach that is no number escalates: {got:?}");
}

/// A Newton iterate at a cone's apex: the gradient vanishes, the sine is
/// 0/0, the reach finite.
#[test]
fn probe_g2_line_through_a_cone_apex() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: 0.5,
    };
    let c = Curve3::Line(geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::squared(Vec3::new(0.3, 0.2, 1.0)),
    });
    let got = topo::root_along(&cone, &c, 0.0, (&c, (-1.0, 1.0)), band());
    eprintln!("PROBE g2 line at the cone apex: {got:?}");
    assert!(
        !matches!(got, Ok(Err(topo::CornerVerdict::Graze { sine })) if sine.is_nan()),
        "a sine that is no number is no decided graze: {got:?}"
    );
}
