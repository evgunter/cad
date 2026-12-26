//! **A coaxial pair touches along the circle its meridian profiles are
//! tangent at** (`geom_brep::coaxial_tangent`,
//! `geom_brep::coaxial_tangent_circles`), for a cone against a sphere or a
//! torus and for two tori, in either order.
//!
//! The first promises that the circle is all of where the two whole
//! surfaces meet; the second gives every circle they touch along. They
//! part where a torus touches one nappe of a cone and meets the other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{ConeSlope, Curve3, Frame, Radius, RingTorus, Surface};
use geom_brep::{
    CoaxialTangent, SectionError, coaxial_tangent, coaxial_tangent_circles, implicit_residual,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Tol, Vec3};

fn at(x: f64, z: f64) -> Frame<f64> {
    Frame::new(Point3::new(x, 0.0, z), Vec3::unit_z(), Vec3::unit_x())
}

/// The cone of half angle `degrees` with its apex at the origin.
fn cone(degrees: f64) -> Surface<f64> {
    Surface::Cone {
        frame: at(0.0, 0.0),
        slope: ConeSlope::fixture_half_angle(degrees.to_radians()),
    }
}

fn ball((x, z): (f64, f64), r: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: at(x, z),
        radius: Radius::fixture(r, Tol::witness()),
    }
}

/// The torus whose tube of radius `r` is centred `big` from the axis at
/// height `z`, its axis `x` off the cone's.
fn ring((x, z): (f64, f64), big: f64, r: f64) -> Surface<f64> {
    Surface::Torus {
        frame: at(x, z),
        ring: RingTorus::fixture(big, r, Tol::witness()),
    }
}

/// The tube's centre, `along` a wall of half angle `degrees` from the apex
/// and `off` it outward, as `(radius, height)`.
fn beside(degrees: f64, along: f64, off: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    (along * sin + off * cos, along * cos - off * sin)
}

fn alone(a: &Surface<f64>, b: &Surface<f64>) -> Result<Option<CoaxialTangent<f64>>, SectionError> {
    coaxial_tangent(a, b, fixture_lever(10.0), band())
}

fn every(a: &Surface<f64>, b: &Surface<f64>) -> Result<Vec<Curve3<f64>>, SectionError> {
    coaxial_tangent_circles(a, b, fixture_lever(10.0), band())
}

/// A circle's `(radius, height)`.
#[track_caller]
fn station(curve: &Curve3<f64>) -> (f64, f64) {
    let circle = curve.as_circle().expect("a tangent parallel is a circle");
    (circle.radius(), curve.eval(0.0).z)
}

fn near((x, y): (f64, f64), (p, q): (f64, f64)) -> bool {
    (x - p).abs() < 1e-12 && (y - q).abs() < 1e-12
}

/// **A pair whose profiles touch once and never cross answers its
/// circle**, and the radius the two part at: the curved profile's own
/// against a line, `r₁r₂/(r₁ + r₂)` for two circles outside each other,
/// `r₁r₂/|r₁ − r₂|` for one inside the other.
#[test]
fn a_pair_that_touches_once_answers_its_circle_in_either_order() {
    let outside = beside(20.0, 2.0, 0.2);
    let inside = beside(20.0, 2.0, -0.1);
    let below = beside(20.0, -2.0, -0.2);
    let on_wall = beside(20.0, 2.0, 0.0);
    let rows = [
        (
            "a ball in a cone",
            cone(30.0),
            ball((0.0, 1.0), 0.5),
            (0.75 * 30.0_f64.to_radians().tan(), 0.75),
            0.5,
        ),
        (
            "a ball in a cone's lower nappe",
            cone(30.0),
            ball((0.0, -1.0), 0.5),
            (0.75 * 30.0_f64.to_radians().tan(), -0.75),
            0.5,
        ),
        (
            "a ring round a cone",
            cone(20.0),
            ring((0.0, outside.1), outside.0, 0.2),
            on_wall,
            0.2,
        ),
        (
            "a ring in a cone",
            cone(20.0),
            ring((0.0, inside.1), inside.0, 0.1),
            on_wall,
            0.1,
        ),
        (
            "a ring round a cone's lower nappe",
            cone(20.0),
            ring((0.0, below.1), -below.0, 0.2),
            (on_wall.0, -on_wall.1),
            0.2,
        ),
        (
            "two rings outside each other",
            ring((0.0, 0.0), 2.0, 0.5),
            ring((0.0, 0.6), 2.8, 0.5),
            (2.4, 0.3),
            0.25,
        ),
        (
            "a ring inside a ring",
            ring((0.0, 0.0), 2.0, 0.5),
            ring((0.0, 0.4), 2.0, 0.1),
            (2.0, 0.5),
            0.125,
        ),
        (
            "a ball on a ring of its own radius",
            ball((0.0, 0.6), 0.5),
            ring((0.0, 0.0), 0.8, 0.5),
            (0.4, 0.3),
            0.25,
        ),
        (
            "a ball inside a ring's hole",
            ball((0.0, 0.0), 1.5),
            ring((0.0, 0.0), 2.0, 0.5),
            (1.5, 0.0),
            0.375,
        ),
    ];
    for (name, a, b, want, parting) in rows {
        for (a, b) in [(&a, &b), (&b, &a)] {
            let got = alone(a, b)
                .unwrap_or_else(|e| panic!("{name}: the pose reads, {e:?}"))
                .unwrap_or_else(|| panic!("{name}: a tangent circle"));
            assert!(
                near(station(&got.circle), want),
                "{name}: at {want:?}, got {:?}",
                station(&got.circle)
            );
            for t in [0.0, 1.1, 2.7, 4.9] {
                let p = got.circle.eval(t);
                assert!(
                    implicit_residual(a, p).abs() < 1e-12 && implicit_residual(b, p).abs() < 1e-12,
                    "{name}: the circle lies on both at {t}"
                );
            }
            assert!(
                got.parting.is_some_and(|rho| (rho - parting).abs() < 1e-12),
                "{name}: parts at {parting}, got {:?}",
                got.parting
            );
            let circles = every(a, b).expect("the pose reads");
            assert_eq!(circles.len(), 1, "{name}: one circle");
            assert!(near(station(&circles[0]), want), "{name}");
        }
    }
}

/// **A torus that touches one nappe and meets the other has its circles
/// and no promise**: a flat cone's lower nappe passes through the tube of
/// a ring its upper nappe rests on, and a ring wedged in the angle between
/// the nappes touches both.
#[test]
fn a_torus_that_meets_both_nappes_has_circles_and_no_one_circle() {
    let (wide, high) = 80.0_f64.to_radians().sin_cos();
    // Tube centre `(1, z)`, 0.3 under the upper wall.
    let under = ring((0.0, (high - 0.3) / wide), 1.0, 0.3);
    let foot = wide + high * (high - 0.3) / wide;
    let wedged = ring((0.0, 0.0), 1.0, 45.0_f64.to_radians().sin());
    for (name, cone, torus, want) in [
        (
            "a ring under a dish",
            cone(80.0),
            under,
            vec![(foot * wide, foot * high)],
        ),
        (
            "a wedged ring",
            cone(45.0),
            wedged,
            vec![(0.5, 0.5), (0.5, -0.5)],
        ),
    ] {
        for (a, b) in [(&cone, &torus), (&torus, &cone)] {
            assert!(
                alone(a, b).expect("the pose reads").is_none(),
                "{name}: the two meet off the circle"
            );
            let got: Vec<_> = every(a, b)
                .expect("the pose reads")
                .iter()
                .map(station)
                .collect();
            assert_eq!(got.len(), want.len(), "{name}: {got:?}");
            for w in &want {
                assert!(got.iter().any(|g| near(*g, *w)), "{name}: {w:?} in {got:?}");
            }
        }
    }
}

/// **A pair that crosses, stands clear or leaves the axis has no circle,
/// and one in the band of tangent refuses**: each of three kissing pairs
/// with its second operand's own radius moved, or its axis.
#[test]
fn a_pair_off_its_kiss_has_no_circle_and_one_in_the_band_escalates() {
    let outside = beside(20.0, 2.0, 0.2);
    type Moved = Box<dyn Fn(f64, f64) -> Surface<f64>>;
    let rows: [(&str, Surface<f64>, Moved); 3] = [
        (
            "a cone and a ball",
            cone(30.0),
            Box::new(|x, dr| ball((x, 1.0), 0.5 + dr)),
        ),
        (
            "a cone and a ring",
            cone(20.0),
            Box::new(move |x, dr| ring((x, outside.1), outside.0, 0.2 + dr)),
        ),
        (
            "two rings",
            ring((0.0, 0.0), 2.0, 0.5),
            Box::new(|x, dr| ring((x, 0.6), 2.8, 0.5 + dr)),
        ),
    ];
    let zero = band().zero();
    for (name, still, moved) in rows {
        for (what, x, dr) in [
            ("crossing", 0.0, 0.05),
            ("clear", 0.0, -0.05),
            ("off the axis", 0.01, 0.0),
        ] {
            let other = moved(x, dr);
            for (a, b) in [(&still, &other), (&other, &still)] {
                assert!(matches!(alone(a, b), Ok(None)), "{name}, {what}: no circle");
                assert!(
                    matches!(every(a, b), Ok(circles) if circles.is_empty()),
                    "{name}, {what}: no circle to describe an edge on"
                );
            }
        }
        for (what, x, dr) in [
            ("a radius in the band", 0.0, 3.0 * zero),
            ("a radius in the band, short", 0.0, -3.0 * zero),
            ("an axis in the band", 3.0 * zero, 0.0),
        ] {
            let other = moved(x, dr);
            for (a, b) in [(&still, &other), (&other, &still)] {
                let got = alone(a, b).map(|t| t.map(|t| station(&t.circle)));
                assert!(
                    matches!(got, Err(SectionError::Escalated(_))),
                    "{name}, {what}: escalates, got {got:?}"
                );
                assert!(
                    matches!(every(a, b), Err(SectionError::Escalated(_))),
                    "{name}, {what}: escalates"
                );
            }
        }
    }
}
