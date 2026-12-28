//! [`along_faces`] against faces whose meeting is known in closed form:
//! the direction and its error hold the true one, and where the faces do
//! not say, nothing is read.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use super::*;
use geom::{Curve3, Frame, NurbsCurve3, Radius, Surface};
use geom_core::Tol;
use geom_core::spline::KnotVector;

type P = Point3<f64>;
type V = Vec3<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// [`super::along_faces`] of an edge a metre long, at the run's band.
fn along_faces(
    faces: [&Surface<f64>; 2],
    edge: &Curve3<f64>,
    p: P,
    toward: (f64, f64),
) -> Option<Grounded<f64>> {
    let metre = geom_core::test_support::fixture_lever(1.0);
    let band = Band::linear(tol()).unwrap();
    super::along_faces(faces, edge, p, toward, (metre, band))
}

/// Past the direction's error, what the row's own arithmetic rounds by.
const ROUNDS: f64 = 1e-15;

fn plane(n: V, through: P) -> Surface<f64> {
    let n = n.normalize();
    let side = if n.x.abs() < 0.9 {
        V::unit_x()
    } else {
        V::unit_y()
    };
    Surface::Plane {
        frame: Frame::new(through, n, n.cross(side).normalize()),
    }
}

/// The cylinder of radius 1 about `z`.
fn cylinder() -> Surface<f64> {
    Surface::Cylinder {
        frame: Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        radius: Radius::fixture(1.0, tol()),
    }
}

fn spline(points: Vec<P>, weights: Vec<f64>, knots: Vec<f64>, degree: usize) -> Curve3<f64> {
    let knots = KnotVector::clamped(knots, degree).unwrap();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, points, weights).unwrap()))
}

/// The straight spline from `a` to `b`, over 0..1.
fn straight(a: P, b: P) -> Curve3<f64> {
    spline(vec![a, b], vec![1.0; 2], vec![0.0, 0.0, 1.0, 1.0], 1)
}

/// The unit circle at `z = 0` as a closed spline, from `x` toward `y`,
/// over 0..1.
fn round() -> Curve3<f64> {
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let corners = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    spline(
        corners.map(|(x, y)| P::new(x, y, 0.0)).to_vec(),
        (0..9).map(|i| if i % 2 == 0 { 1.0 } else { w }).collect(),
        vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ],
        2,
    )
}

/// **The error holds the true direction where the point stands off its two
/// faces and they meet at a small angle**: on the unit cylinder and a
/// plane that crosses its tangent plane at `(1, 0, 0)` at `θ`, along the
/// diagonal of it. A point `r` off both, one each way, stands `2r/θ` from
/// the edge, so the wall's normal under it is that much turned, and the
/// line of the two planes by `1/θ` of that again.
///
/// Red with a bound of `(κ₁ + κ₂)(r₁ + r₂)/sin θ`, one factor of `sin θ`
/// short, which the row reads the true direction outside of.
#[test]
fn the_error_holds_the_edge_at_a_small_angle_between_its_faces() {
    let r = 0.9 * tol().eps();
    let (n1, t) = (V::unit_x(), V::new(0.0, 1.0, 1.0).normalize());
    let at = P::new(1.0, 0.0, 0.0);
    for theta in [0.05_f64, 0.2, 1.0] {
        let n2 = n1 * theta.cos() + t.cross(n1) * theta.sin();
        for (a, b) in [(r, r), (r, -r), (-r, r), (-r, -r)] {
            // The offset square to the edge that stands `a` and `b` off.
            let across = t.cross(n1);
            let p = at + n1 * a + across * ((b - a * theta.cos()) / theta.sin());
            let faces = [&cylinder(), &plane(n2, at)];
            let stretch = 1e4 * r / theta;
            let edge = straight(p, at + t * stretch);
            let got = along_faces(faces, &edge, p, (0.0, 1.0))
                .unwrap_or_else(|| panic!("θ {theta}, off ({a:e}, {b:e}): not read"));
            let off = (got.dir.get() - t).norm();
            assert!(
                off <= got.error + ROUNDS,
                "θ {theta}, off ({a:e}, {b:e}): {off:e} from the edge, error {:e}",
                got.error
            );
            if theta < 0.1 && a * b < 0.0 {
                let short = (2.0 * r) / theta.sin();
                assert!(
                    off > short,
                    "θ {theta}: {off:e} within the short bound {short:e}"
                );
            }
        }
    }
}

/// **The error holds on a stretched quadric, whose normal off the wall is no
/// foot's**: an elliptic cylinder and a spheroid at their round and their
/// sharp places, each crossed by a plane at small and wide angles, the point
/// off both either way. At the coarser ε the smallest angle is not read.
#[test]
fn the_error_holds_the_edge_on_a_stretched_quadric() {
    /// Both walls' least radius of curvature, `0.5²/2`.
    const SHARPEST: f64 = 0.125;
    let r = 0.9 * tol().eps();
    let upright = Frame::new(P::origin(), V::unit_z(), V::unit_x());
    let wall = Surface::EllipticCylinder {
        frame: upright,
        section: geom::SectionAxes::fixture_at(2.0, 0.5, tol()),
    };
    let egg = Surface::Spheroid {
        frame: upright,
        radii: geom::SpheroidRadii::fixture_at(0.5, 2.0, tol()),
    };
    for (what, face, axes) in [
        ("an elliptic cylinder", &wall, V::new(2.0, 0.5, 0.0)),
        ("a spheroid", &egg, V::new(0.5, 0.5, 2.0)),
    ] {
        for (azimuth, height) in [(0.0_f64, 0.0_f64), (0.1, 0.9), (0.8, 0.5), (1.5, 0.2)] {
            let ring = (1.0 - height * height).sqrt();
            let (x, y) = (axes.x * azimuth.cos(), axes.y * azimuth.sin());
            let at = if axes.z > 0.0 {
                P::new(x * ring, y * ring, axes.z * height)
            } else {
                P::new(x, y, height)
            };
            let n1 = geom_brep::implicit_gradient(face, at).normalize();
            let side = n1.cross(V::new(0.3, -0.2, 1.0)).normalize();
            let t = (side + n1.cross(side)).normalize();
            let across = t.cross(n1);
            for theta in [0.05_f64, 0.3, 1.2] {
                let n2 = n1 * theta.cos() + across * theta.sin();
                for (a, b) in [(r, r), (r, -r), (-r, r), (-r, -r)] {
                    let p = at + n1 * a + across * ((b - a * theta.cos()) / theta.sin());
                    let edge = straight(p, at + t * (1e3 * r / theta));
                    let got = along_faces([face, &plane(n2, at)], &edge, p, (0.0, 1.0));
                    // Where the point stands off by much against the wall's bend
                    // and the angle, no ball is wide enough to hold both it and
                    // one strand, and nothing is read.
                    let Some(got) = got else {
                        let coarse = r / (SHARPEST * theta * theta);
                        assert!(coarse > 1e-5, "{what} at {at:?}, θ {theta}: not read");
                        continue;
                    };
                    let off = (got.dir.get() - t).norm();
                    assert!(
                        off <= got.error + ROUNDS / theta,
                        "{what} at {at:?}, θ {theta}, off ({a:e}, {b:e}): {off:e} from the \
                         edge, error {:e}",
                        got.error
                    );
                }
            }
        }
    }
}

/// **The way the edge runs is read off a place on it**: a closed edge
/// leaves its one vertex both ways, and an edge is read toward either of
/// its ends from inside it, whatever slope its spline has there.
#[test]
fn an_edge_runs_the_way_its_spline_goes() {
    let (wall, floor) = (cylinder(), plane(V::unit_z(), P::origin()));
    let start = P::new(1.0, 0.0, 0.0);
    for (toward, way) in [((0.0, 1.0), 1.0), ((1.0, 0.0), -1.0)] {
        let got = along_faces([&wall, &floor], &round(), start, toward).expect("a closed edge");
        assert!(
            (got.dir.get() - V::unit_y() * way).norm() <= got.error + ROUNDS,
            "{toward:?}: {got:?}"
        );
    }
    // Two planes along `x`, and a spline that leaves its start backward.
    let (a, b) = (
        plane(V::unit_z(), P::origin()),
        plane(V::unit_y(), P::origin()),
    );
    let hook = 0.1 * tol().eps();
    let x = |x: f64| P::new(x, 0.0, 0.0);
    let back = spline(
        vec![x(0.0), x(-hook), x(0.6), x(1.0)],
        vec![1.0; 4],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );
    let (d, _) = back.deriv(0.0).checked_direction().unwrap();
    assert!(d.x < 0.0, "the spline's own tangent points back");
    for (t, far, way) in [(0.0, 1.0, 1.0), (0.5, 1.0, 1.0), (0.5, 0.0, -1.0)] {
        let got = along_faces([&a, &b], &back, back.eval(t), (t, far)).expect("read");
        assert!(
            (got.dir.get() - V::unit_x() * way).norm() <= got.error + ROUNDS,
            "from {t} toward {far}: {got:?}"
        );
    }
}

/// **Where the faces do not say, nothing is read**: two faces with one
/// tangent plane, a face with no normal at the point, a spline face, and
/// an edge no longer than its ends stand off its faces. An edge as short,
/// with its ends on them, is read.
#[test]
fn what_the_faces_do_not_say_is_not_read() {
    let at = P::new(1.0, 0.0, 0.0);
    let up = straight(at, at + V::unit_z());
    let none = |faces: [&Surface<f64>; 2], edge: &Curve3<f64>, p: P, what: &str| {
        let got = along_faces(faces, edge, p, (0.0, 1.0));
        assert!(got.is_none(), "{what}: {got:?}");
    };
    let (wall, wall_tangent) = (cylinder(), plane(V::unit_x(), at));
    none(
        [&wall, &wall_tangent],
        &up,
        at,
        "a wall and its tangent plane",
    );
    let cone = Surface::Cone(geom::Cone::at_apex(
        Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        geom::ConeSlope::fixture_half_angle(0.5),
    ));
    let ruling = V::new(0.5_f64.sin(), 0.0, 0.5_f64.cos());
    let from_apex = straight(P::origin(), P::origin() + ruling);
    let through = plane(V::unit_y(), P::origin());
    none([&cone, &through], &from_apex, P::origin(), "a cone's apex");
    let mid = P::origin() + ruling;
    let onward = straight(mid, mid + ruling);
    assert!(
        along_faces([&cone, &through], &onward, mid, (0.0, 1.0)).is_some(),
        "the same ruling off the apex"
    );
    let (floor, r) = (plane(V::unit_z(), P::origin()), 0.9 * tol().eps());
    let off = |y: f64| P::new(1.0 + r, y, r);
    none(
        [&wall, &floor],
        &straight(off(0.0), off(r)),
        off(0.0),
        "a short edge",
    );
    let on = P::new(1.0, 0.0, 0.0);
    let near = P::new(1e-6_f64.cos(), 1e-6_f64.sin(), 0.0);
    assert!(
        along_faces([&wall, &floor], &straight(on, near), on, (0.0, 1.0)).is_some(),
        "a micron edge between ends on its faces"
    );
}
