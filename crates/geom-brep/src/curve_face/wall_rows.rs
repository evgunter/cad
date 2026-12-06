//! **A curve's side of a bound's wall, one row per wall kind**
//! ([`super::carrier_distance::departure_from_curve`],
//! [`super::carrier_distance::wall`]): each row reads a curve leaving the
//! vertex to each side of the bound and asserts the two answers are
//! opposite, the side the curve stands on.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Curve3;
use geom_core::{Band, Point3, Vec3};

use super::carrier_distance::{Leaves, departure_from_curve};
use crate::curve_pair::{Span, SpanEnd};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn line(origin: [f64; 3], dir: [f64; 3]) -> Curve3<f64> {
    let [x, y, z] = dir;
    Curve3::line(
        Point3::new(origin[0], origin[1], origin[2]),
        geom_core::UnitVec3::squared(Vec3::new(x, y, z)),
    )
}

fn circle(centre: [f64; 3], axis: [f64; 3], u: [f64; 3]) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(centre[0], centre[1], centre[2]),
        Vec3::new(axis[0], axis[1], axis[2]),
        geom_core::Size::fixture(1.0),
        Vec3::new(u[0], u[1], u[2]),
    )
}

/// The side `curve` over `params` leaves its end `from` to, against
/// `bound`'s wall over `window` in the face with normal `n`.
fn side(
    curve: &Curve3<f64>,
    params: (f64, f64),
    from: SpanEnd,
    bound: (&Curve3<f64>, (f64, f64)),
    n: Vec3<f64>,
) -> Leaves {
    departure_from_curve(&Span::new(curve, params), from, bound, n, band()).unwrap()
}

/// The unit circle about the z axis through `(1, 0, 0)`, whole.
fn rim() -> Curve3<f64> {
    circle([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])
}

/// A line's wall in a plane face is the plane through it holding the
/// face's normal: a line leaving to its left reads `Above`, to its right
/// `Below`, and so does an arc crossing it there.
#[test]
fn a_line_in_a_plane_face_reads_its_two_sides() {
    let n = Vec3::unit_z();
    let bound = line([0.0; 3], [1.0, 0.0, 0.0]);
    let window = (&bound, (-2.0, 2.0));
    let left = line([0.0; 3], [1.0, 1.0, 0.0]);
    let right = line([0.0; 3], [1.0, -1.0, 0.0]);
    assert_eq!(
        side(&left, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&right, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Below
    );
    // Arcs of radius 1 through the vertex leaving along (0.8, ±0.6).
    let up = circle([-0.6, 0.8, 0.0], [0.0, 0.0, 1.0], [0.6, -0.8, 0.0]);
    let down = circle([-0.6, -0.8, 0.0], [0.0, 0.0, -1.0], [0.6, 0.8, 0.0]);
    assert_eq!(
        side(&up, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&down, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Below
    );
}

/// A circle in a plane face (its axis along the face's normal) has the
/// cylinder over it: a line leaving it outward reads `Above`, inward
/// `Below`, its second meeting with the circle the stretch's end.
#[test]
fn a_circle_in_a_plane_face_reads_outside_and_inside() {
    let n = Vec3::unit_z();
    let bound = rim();
    let window = (&bound, (-PI, PI));
    let out = line([1.0, 0.0, 0.0], [1.0, 0.3, 0.0]);
    let inward = line([1.0, 0.0, 0.0], [-1.0, 0.3, 0.0]);
    assert_eq!(
        side(&out, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&inward, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Below
    );
}

/// A rim on a cylinder face (its axis square to the face's normal) has
/// its own plane: a ruling leaving it up reads `Above` (along the rim's
/// axis), down `Below`. The cylinder over the rim is the face itself,
/// which reads neither.
#[test]
fn a_rim_on_a_cylinder_reads_a_ruling_up_and_down() {
    let n = Vec3::unit_x();
    let bound = rim();
    let window = (&bound, (-PI, PI));
    let up = line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let down = line([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]);
    assert_eq!(
        side(&up, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&down, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Below
    );
}

/// An equator on a sphere has its own plane: a meridian leaving it up
/// reads `Above`, down `Below`, from either end of its span. The cylinder
/// over the equator is tangent to the sphere along it and reads neither.
#[test]
fn an_equator_on_a_sphere_reads_a_meridian_up_and_down() {
    let n = Vec3::unit_x();
    let bound = rim();
    let window = (&bound, (-PI, PI));
    // Through (1, 0, 0) at 0, rising with its parameter.
    let meridian = circle([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0]);
    assert_eq!(
        side(&meridian, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&meridian, (-0.5, 0.0), SpanEnd::Stop, window, n),
        Leaves::Below
    );
}

/// A rim on a cone (its axis neither along nor square to the face's
/// normal) has its own plane: a ruling toward the apex reads `Above`,
/// away from it `Below`.
#[test]
fn a_rim_on_a_cone_reads_a_ruling_toward_and_away_from_the_apex() {
    // The cone with apex (0, 0, 1) through the rim: its normal at
    // (1, 0, 0) is square to the ruling (-1, 0, 1) and to the rim.
    let n = Vec3::new(1.0, 0.0, 1.0).normalize();
    let bound = rim();
    let window = (&bound, (-PI, PI));
    let toward = line([1.0, 0.0, 0.0], [-1.0, 0.0, 1.0]);
    let away = line([1.0, 0.0, 0.0], [1.0, 0.0, -1.0]);
    assert_eq!(
        side(&toward, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Above
    );
    assert_eq!(
        side(&away, (0.0, 0.5), SpanEnd::Start, window, n),
        Leaves::Below
    );
}
