//! **A point at the apex of a cone whose face stops short of it is placed**
//! by point-in-solid: the wall of a frustum, or of a pit with a flat floor,
//! lies on a cone whose apex is no point of the body's boundary. Every ray
//! from there has both its roots of that cone at its own start, so a ray set
//! aside for them leaves none, whatever its direction.
//!
//! The frustum's apex lies outside it and the pit's in the material over it.
//! The answers are the bodies' closed forms.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, PointInSolidError, SolidContainment};

/// The apex both cones share, over a base of radius 1 at `y = 0`.
const APEX: Point3<f64> = Point3::new(0.0, 2.0, 0.0);

fn tol() -> Tol {
    Tol::witness()
}

fn turned(polygon: &[(f64, f64)]) -> AtRestBody<f64> {
    let corners = polygon
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let body = ts::revolved_about_y(corners, Revolution::Full, tol());
    ts::finished("a turned body", body, tol())
}

/// The cone's lower half.
fn frustum() -> AtRestBody<f64> {
    turned(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)])
}

fn in_frustum(p: Point3<f64>) -> bool {
    p.y > 0.0 && p.y < 1.0 && p.x.hypot(p.z) < 1.0 - p.y / 2.0
}

/// A plate three thick, less [`frustum`].
fn pitted() -> AtRestBody<f64> {
    turned(&[
        (0.0, 1.0),
        (0.5, 1.0),
        (1.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (0.0, 3.0),
    ])
}

fn in_pitted(p: Point3<f64>) -> bool {
    p.y > 0.0 && p.y < 3.0 && p.x.hypot(p.z) < 3.0 && !(p.y < 1.0 && in_frustum(p))
}

/// The two bodies as turned, and in a pose that rounds the apex.
fn poses() -> [Affine3<f64>; 2] {
    let about = Vec3::new(0.3, -0.5, 0.8).normalize();
    let skew = Affine3::rotation_about_axis(Point3::new(0.4, -0.2, 0.7), about, 1.1);
    [Affine3::identity(), skew]
}

type Holds = fn(Point3<f64>) -> bool;

/// Each body's own answers at `points`, in each pose.
fn placed(points: &[Point3<f64>], may_refuse: impl Fn(Point3<f64>, &PointInSolidError) -> bool) {
    let band = Band::linear(tol()).unwrap();
    let bodies: [(&str, _, Holds); 2] = [
        ("the frustum", frustum(), in_frustum),
        ("the pitted plate", pitted(), in_pitted),
    ];
    for (name, body, holds) in bodies {
        for pose in poses() {
            let by = geom_core::test_support::rigid(&pose, tol());
            let body = topo::transform_rigid(&body, &by).unwrap();
            for &p in points {
                let want = if holds(p) {
                    SolidContainment::In
                } else {
                    SolidContainment::Out
                };
                match topo::point_in_solid(&body, pose.transform_point(p), band, tol()) {
                    Ok(got) => assert_eq!(got, want, "{name} at {p:?}"),
                    Err(e) => assert!(may_refuse(p, &e), "{name} at {p:?}: {e:?}"),
                }
            }
        }
    }
}

#[test]
fn the_apex_is_outside_the_frustum_and_inside_the_pitted_plate() {
    assert!(!in_frustum(APEX) && in_pitted(APEX));
    placed(&[APEX], |_, _| false);
}

/// Points on the cone's own generators, short of the wall and past the apex
/// on the mirror nappe, and points off them: from each, some rays pass
/// through the apex or run along the cone.
#[test]
fn points_about_the_apex_are_placed() {
    let mut points = Vec::new();
    for k in 0..12 {
        let az = TAU * f64::from(k) / 12.0;
        for lean in [0.0, 0.2, 0.5_f64.atan(), 1.2] {
            let down = Vec3::new(lean.sin() * az.cos(), -lean.cos(), lean.sin() * az.sin());
            for along in [0.01, 0.2, 0.7] {
                points.extend([APEX + down * along, APEX - down * along]);
            }
        }
    }
    placed(&points, |_, _| false);
}

/// Points within a few bands of the apex, where a ray's two roots are not
/// yet one place nor yet two: each is placed, or refused, and none is put on
/// the wrong side.
#[test]
fn points_within_a_few_bands_of_the_apex_are_never_misplaced() {
    let eps = tol().eps();
    let mut points = Vec::new();
    for off in [0.1, 0.5, 0.9, 1.5, 4.0, 9.0, 30.0, 1e3] {
        for dir in [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.5, -1.0, 0.0),
            Vec3::new(-0.3, 0.8, 0.6),
        ] {
            points.push(APEX + dir.normalize() * (off * eps));
        }
    }
    placed(&points, |p, _| p.distance(APEX) > 0.0);
}
