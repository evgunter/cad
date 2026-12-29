//! Rows for [`super::turn_of`] and what it reads: a cycle with a vertex
//! on its chart's axis, and the turn of a closed carrier about it, where
//! the axis pierces the carrier's plane within a twelfth of its radius of
//! it. Each carrier is read from every seam, so some reading has the axis
//! past the chord of any fixed spacing of stations.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::{Turn, cycle_of, cycles_wrap, edge_turn, meets_axis, turn_of};
use crate::Body;
use crate::chart::Chart;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use core::f64::consts::{FRAC_1_SQRT_2, TAU};
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Size, Tol, Vec3};

/// How far from its middle the axis pierces a carrier, of its radius.
const NEAR: [f64; 4] = [0.0, 0.9, 0.96, 0.99];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn z() -> Vec3<f64> {
    Vec3::new(0.0, 0.0, 1.0)
}

/// The unit sphere at the origin whose axis pierces the plane `z = ½` at
/// `(x, 0)`.
fn sphere(x: f64) -> Surface<f64> {
    let axis = Vec3::new(x, 0.0, 0.5).normalize();
    Surface::Sphere {
        frame: Frame::new(Point3::origin(), axis, Vec3::new(0.0, 1.0, 0.0)),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    }
}

/// `carrier` turns once about `surface`'s axis, or not at all.
fn turns(carrier: &Curve3<f64>, span: (f64, f64), surface: &Surface<f64>, once: bool, at: &str) {
    let turn = edge_turn(carrier, span, surface, band()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let want = if once { TAU } else { 0.0 };
    assert!((turn.abs() - want).abs() < 1e-9, "{at}: {turn}, not {want}");
}

/// **A circle on a tilted sphere** winds where the axis pierces its disc
/// and comes back where it passes outside, from each of 24 seams.
#[test]
fn a_circle_turns_once_about_an_axis_through_its_disc_and_not_past_it() {
    let r = 0.75f64.sqrt();
    let circle = Curve3::circle(Point3::new(0.0, 0.0, 0.5), z(), Size::fixture(r), {
        Vec3::new(1.0, 0.0, 0.0)
    });
    for d in NEAR.into_iter().chain([1.01, 1.1]) {
        for k in 0..24 {
            let t0 = f64::from(k) * TAU / 24.0;
            let at = format!("d = {d}, seam {k}");
            turns(&circle, (t0, t0 + TAU), &sphere(d * r), d < 1.0, &at);
        }
    }
}

/// **The same circle on a spline**, its nine-control rational quadratic.
#[test]
fn a_spline_circle_turns_as_its_circle_does() {
    let r = 0.75f64.sqrt();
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
    for d in NEAR.into_iter().chain([1.01, 1.1]) {
        for k in 0..8 {
            let (s, c) = (f64::from(k) * TAU / 64.0).sin_cos();
            let control = corners
                .iter()
                .map(|&(x, y)| Point3::new(r * (c * x - s * y), r * (s * x + c * y), 0.5))
                .collect();
            let weights = (0..9)
                .map(|i| if i % 2 == 0 { 1.0 } else { FRAC_1_SQRT_2 })
                .collect();
            let knots = geom_core::spline::KnotVector::clamped(
                vec![
                    0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
                ],
                2,
            )
            .unwrap();
            let net = geom::NurbsCurve3::new(knots, control, weights).unwrap();
            let spline = Curve3::Nurbs(std::sync::Arc::new(net));
            let at = format!("d = {d}, seam {k}");
            turns(&spline, (0.0, 1.0), &sphere(d * r), d < 1.0, &at);
        }
    }
}

/// **An ellipse on a cone** winds: the plane `z = 1 + m·x` cuts the 45°
/// cone in one whose middle the axis passes at `m` of its long radius.
#[test]
fn an_ellipse_on_a_cone_turns_once_however_long_it_is() {
    let cone = Surface::Cone(geom::Cone::at_apex(
        Frame::new(Point3::origin(), z(), Vec3::new(1.0, 0.0, 0.0)),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
    for m in [0.3_f64, 0.9, 0.96] {
        let (long, x) = (1.0 / (1.0 - m * m), m / (1.0 - m * m));
        let slope = m.hypot(1.0);
        let along = Vec3::new(1.0, 0.0, m) / slope;
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(
                Point3::new(x, 0.0, 1.0 + m * x),
                along.cross(Vec3::new(0.0, 1.0, 0.0)),
                along,
            ),
            Size::fixture(long * slope),
            Size::fixture(long.sqrt()),
        ));
        for k in 0..24 {
            let t0 = f64::from(k) * TAU / 24.0;
            turns(
                &ellipse,
                (t0, t0 + TAU),
                &cone,
                true,
                &format!("m = {m}, seam {k}"),
            );
        }
    }
}

/// **A vertex on the axis answers past one in band of it**, whatever
/// the others read. With none on the axis the one in band refuses.
#[test]
fn a_vertex_on_the_axis_answers_past_one_in_band_of_it() {
    let band = band();
    let in_band = 0.5 * (band.zero() + band.escalate());
    assert_eq!(meets_axis(&[1.0, in_band, 0.0], band).ok(), Some(true));
    assert!(meets_axis(&[1.0, in_band], band).is_err());
    assert_eq!(meets_axis(&[1.0, 0.5, 2.0], band).ok(), Some(false));
}

/// The unit square's prism between `z = 0` and `z = 1`, and the cylinder
/// about its edge at the origin.
fn square_about_its_edge() -> (crate::test_support_fixtures::Prism<f64>, Surface<f64>) {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let about = Surface::Cylinder {
        frame: Frame::new(Point3::origin(), z(), Vec3::new(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    (
        crate::test_support_fixtures::prism_z(&square, 0.0, 1.0, Tol::witness()),
        about,
    )
}

/// The cycle of `face`'s outer loop.
fn rim(body: &Body<f64>, face: FaceKey) -> Vec<HalfEdgeKey> {
    cycle_of(body, body.proven_face(face).outer().0)
}

/// **A cycle meets the axis at whichever of its vertices is on it.** A
/// square's cycle is walked from each of its corners, about an axis
/// through one of them.
#[test]
fn a_cycle_meets_the_axis_at_any_of_its_vertices() {
    let (prism, about) = square_about_its_edge();
    let chart = Chart::of(&about).unwrap();
    let mut cycle = rim(&prism.body, prism.top_face);
    assert_eq!(cycle.len(), 4);
    for from in 0..4 {
        let turn = turn_of(&prism.body, (&about, &chart), &cycle, band());
        assert!(matches!(turn, Ok(Turn::MeetsAxis)), "walk {from}");
        cycle.rotate_left(1);
    }
}

/// **What wraps beside a cycle that meets the axis**: a vertex inside
/// that is on the axis, or a second cycle that meets it elsewhere. The
/// top square alone does not, nor with an inside vertex off the axis.
#[test]
fn a_cycle_through_the_axis_wraps_by_what_else_meets_it() {
    let (prism, about) = square_about_its_edge();
    let body = &prism.body;
    let chart = Chart::of(&about).unwrap();
    let (top, bottom) = (rim(body, prism.top_face), rim(body, prism.bottom_face));
    // The upright edge at `(x, y)`, its lower end off the top's cycle.
    let upright = |x: f64, y: f64| {
        let at = |v: VertexKey| body.linked_vertex_point(v, EntityId::Vertex(v), "end");
        body.edges()
            .map(|(edge, _)| edge)
            .find(|&edge| {
                let (s, t) = crate::query::edge_ends(body, edge);
                [at(s), at(t)].iter().all(|p| p.x == x && p.y == y)
            })
            .unwrap()
    };
    let wraps = |interior: &[EdgeKey], cycles: &[Vec<HalfEdgeKey>]| {
        cycles_wrap(body, (&about, &chart), interior, cycles, band()).unwrap()
    };
    let top = [top];
    assert!(!wraps(&[], &top), "a window with a corner on the axis");
    assert!(
        !wraps(&[upright(1.0, 1.0)], &top),
        "an inside vertex off it"
    );
    assert!(wraps(&[upright(0.0, 0.0)], &top), "an inside vertex on it");
    let [top] = top;
    assert!(wraps(&[], &[top, bottom]), "two cycles, each through it");
}
