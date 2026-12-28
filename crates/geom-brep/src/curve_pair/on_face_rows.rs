//! [`super::apart_past_ends`] of two edges of a curved face that leave the
//! end they share along one ray: the side of the one that the other keeps
//! to is read across the edge within the face.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, Frame, Surface};
use geom_core::{Point3, Size, UnitVec3, Vec3};

use super::meet_rows::{band, circle, ellipse};
use super::on_face::past_on;
use super::{Span, SpanEnd, apart_past_ends};

const START: [(SpanEnd, SpanEnd); 1] = [(SpanEnd::Start, SpanEnd::Start)];

fn upright() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

/// The cylinder of radius 1 about the `z` axis.
fn rod() -> Surface<f64> {
    Surface::Cylinder {
        frame: upright(),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// A cubic through 129 points of `at`, over shares from 0 to 1.
fn through(at: impl Fn(f64) -> Point3<f64>) -> Curve3<f64> {
    let points: Vec<_> = (0..=128).map(|k| at(f64::from(k) / 128.0)).collect();
    Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::interpolate(&points, 3).unwrap(),
    ))
}

/// A curve on [`rod`] by its `(azimuth, height)`.
fn drawn(at: impl Fn(f64) -> (f64, f64)) -> Curve3<f64> {
    through(|t| {
        let (u, z) = at(t);
        Point3::new(u.cos(), u.sin(), z)
    })
}

/// Whether the two are shown apart, alike in either order.
#[track_caller]
fn apart(on: &Surface<f64>, a: &Span<'_, f64>, b: &Span<'_, f64>) -> bool {
    let said = past_on(on, (a, b), &START, band());
    assert_eq!(said, past_on(on, (b, a), &START, band()), "in either order");
    said
}

/// **Two edges that leave one end along one ray are apart past it on a
/// curved face**, however slowly they part: a rod's rim and a section that
/// touches it, two circles of a ball that touch, and a line and a spline on a
/// rod. With no face to read a side in they are not shown so.
#[test]
fn two_edges_that_leave_along_one_ray_are_apart_on_a_curved_face() {
    let ball = Surface::Sphere {
        frame: upright(),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let rim = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    // The section by `z = m(x − 1)`, from its touch at `(1, 0, 0)`.
    let section = |m: f64| {
        let long = f64::hypot(1.0, m);
        ellipse([0.0, 0.0, -m], [-m, 0.0, 1.0], [1.0, 0.0, m], long, 1.0)
    };
    // The ball's circle through `(1, 0, 0)`, along `y` there.
    let cap = |tilt: f64| {
        let axis = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
        let middle = axis * axis.x;
        let from = Vec3::unit_x() - middle;
        Curve3::circle(
            Point3::origin() + middle,
            axis,
            Size::fixture(from.norm()),
            from.normalize(),
        )
    };
    for m in [1.0, 0.1, 1e-3, 1e-5] {
        let (a, b) = (section(m), cap(m));
        for (what, on, from, other) in [
            ("a section", &rod(), &rim, &a),
            ("a cap", &ball, &cap(0.0), &b),
        ] {
            let run = (0.0, 1.5);
            let from = Span::new(from, run);
            let other = Span::new(other, run);
            assert!(apart(on, &from, &other), "{what}, {m}");
            let bare = apart_past_ends(&from, &other, &START, None, band());
            assert!(!bare, "{what}, {m}: with no face");
        }
    }
    for bend in [3.0, 1.0, 0.1, 1e-2, 1e-3] {
        for long in [1.0, 0.05] {
            let bowed = drawn(|t| (0.5 * bend * (long * t).powi(2), long * t));
            // Along the fit's own end tangent, a rounding off the ruling.
            let line = Curve3::line(bowed.eval(0.0), UnitVec3::along(bowed.deriv(0.0)));
            let (line, bowed) = (Span::new(&line, (0.0, long)), Span::new(&bowed, (0.0, 1.0)));
            let parts = 0.5 * bend * long * long > 2.0 * band().escalate();
            assert_eq!(apart(&rod(), &line, &bowed), parts, "{bend} over {long}");
        }
    }
}

/// **A pass over the other edge by more than the escalation is seen**, just
/// past the end where the two leave along one ray: a curve on a rod that dips
/// under the rim by `deep` before it climbs away over it.
#[test]
fn an_edge_that_passes_over_just_past_the_end_is_not_apart() {
    let rim = circle([0.0; 3], [0.0, 0.0, 1.0], 1.0);
    let read = |deep: f64| {
        // `s²(s − turn)/10`, whose dip is `turn³·4/270`.
        let turn = (deep * 270.0 / 4.0).cbrt();
        let curve = drawn(|s| (s, 0.1 * s * s * (s - turn)));
        let (rim, curve) = (Span::new(&rim, (0.0, 1.2)), Span::new(&curve, (0.0, 1.0)));
        apart(&rod(), &rim, &curve)
    };
    let e = band().escalate();
    for deep in [0.0, 0.3, 0.8] {
        assert!(read(deep * e), "{deep} escalations");
    }
    for deep in [1.2, 2.0, 10.0, 1e3] {
        assert!(!read(deep * e), "{deep} escalations");
    }
}

/// **No side is read at a cone's apex**, which has no normal: a ruling and a
/// curve that leaves the apex along it are not shown apart, and the same two
/// are from any other point of the ruling.
#[test]
fn two_edges_that_leave_a_cones_apex_along_one_ray_are_not_shown_apart() {
    let half: f64 = 0.5;
    let slope = geom::ConeSlope::fixture_half_angle(half);
    let cone = Surface::Cone(geom::Cone::at_apex(upright(), slope));
    let at = |u: f64, s: f64| {
        let (sin, cos) = half.sin_cos();
        Point3::new(s * sin * u.cos(), s * sin * u.sin(), s * cos)
    };
    for bend in [3.0, 0.1, 1e-3] {
        for (from, parts) in [(0.0, false), (1e3 * band().zero(), true), (1.0, true)] {
            let bowed = through(|t| at(0.5 * bend * t * t, from + t));
            let line = Curve3::line(bowed.eval(0.0), UnitVec3::along(bowed.deriv(0.0)));
            let (line, bowed) = (Span::new(&line, (0.0, 1.0)), Span::new(&bowed, (0.0, 1.0)));
            assert_eq!(apart(&cone, &line, &bowed), parts, "{bend} from {from}");
        }
    }
}
