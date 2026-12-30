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
    through_many(128, at)
}

/// A cubic through the points of `at` at `n` equal steps of the shares from 0
/// to 1.
fn through_many(n: u32, at: impl Fn(f64) -> Point3<f64>) -> Curve3<f64> {
    let step = f64::from(n).recip();
    let points: Vec<_> = (0..=n).map(|k| at(f64::from(k) * step)).collect();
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

/// **A pass over and back between the places the walk looks is seen by the
/// side alone, and the side is read by the normal there**: a curve that climbs
/// off a rod's rim so slowly that it keeps in the band for nine tenths of its
/// run, and dips under the rim a little past the middle. No point the walk
/// stops at lies in the dip. The curve dips on the near side of a quarter turn
/// and leaves the band on the far side of it, where the normal at the edge's
/// start points the other way: read by that one it would keep to one side.
/// The curve without the dip is apart.
#[test]
fn a_dip_between_the_walks_places_is_seen_by_the_side() {
    let e = band().escalate();
    // A thin rod: the walk cuts a wide one's rim into thousands of pieces.
    let radius = 1e3 * e;
    let rod = Surface::Cylinder {
        frame: upright(),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    };
    let rim = circle([0.0; 3], [0.0, 0.0, 1.0], radius);
    let read = |deep: f64| {
        let curve = through_many(1000, |s| {
            let near = ((s - 0.53) / 0.02).abs().min(1.0);
            let dip = deep * e * (1.0 - near * near).powi(3);
            let u = 2.5 * s;
            let z = e * (s / 0.85).powi(6) - dip;
            Point3::new(radius * u.cos(), radius * u.sin(), z)
        });
        let (rim, curve) = (Span::new(&rim, (0.0, 2.6)), Span::new(&curve, (0.0, 1.0)));
        apart(&rod, &rim, &curve)
    };
    assert!(read(0.0));
    for deep in [3.0, 6.0] {
        assert!(!read(deep), "{deep} escalations");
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
