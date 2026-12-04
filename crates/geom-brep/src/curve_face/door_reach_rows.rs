//! MEASUREMENT (temporary on main's code).
#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Bounds, Interval, Point3, Vec3};

use super::cross::place;
use super::{Door, OnSpan, Place, Proposal, cross};
use crate::curve_pair::Span;

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// A unit circle leaning out of the plane square to the unit cylinder's
/// axis, its centre `2 − δ` from the axis: it crosses the wall near
/// `θ = π` at a shallow angle.
fn shallow_circle(delta: f64) -> (Curve3<f64>, Surface<f64>) {
    let (s, c) = 0.5f64.sin_cos();
    let circle = Curve3::circle(
        Point3::new(2.0 - delta, 0.0, 0.0),
        Vec3::new(0.0, -s, c),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    (circle, wall)
}

/// A plane chart over `[−1, 1]²` and a line through `(0.13, 0.2, 0)` at
/// a sine of `sin` to it, its parameter zero half a metre before.
fn shallow_line(sin: f64) -> (Curve3<f64>, Surface<f64>) {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(-1.0, -1.0, 0.0),
        Point3::new(-1.0, 1.0, 0.0),
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
    ];
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let dir = Vec3::new((1.0 - sin * sin).sqrt() * 0.8, (1.0 - sin * sin).sqrt() * 0.6, sin);
    let from = Point3::new(0.13, 0.2, 0.0) - dir * 0.5;
    (
        Curve3::line(from, geom::stated_direction(dir.normalize())),
        Surface::Nurbs(std::sync::Arc::new(chart)),
    )
}

fn residual_root(carrier: &Curve3<f64>, surface: &Surface<f64>, (mut lo, mut hi): (f64, f64)) -> f64 {
    let r = |t: f64| crate::implicit_residual(surface, carrier.eval(t));
    let left = r(lo) > 0.0;
    for _ in 0..80 {
        let c = 0.5 * (lo + hi);
        if !(lo < c && c < hi) {
            break;
        }
        if (r(c) > 0.0) == left { lo = c } else { hi = c }
    }
    0.5 * (lo + hi)
}

fn proposal<T: crate::ScalarLanes>(carrier: &Curve3<T>, span: (T, T), surface: &Surface<T>) -> Proposal<T> {
    let span = Span::new(carrier, span);
    let found = cross(&span, surface, band()).expect("the crossing reads");
    let inside: Vec<_> = found.meetings.iter().filter(|m| matches!(m.on_span, OnSpan::Inside)).collect();
    let [m] = inside[..] else { panic!("one crossing inside: {:?}", found.meetings) };
    let Place::Proposed(found) = m.place else { panic!("proposed") };
    found
}

fn where_placed(carrier: &Curve3<f64>, span: (f64, f64), t: f64) -> String {
    let span = Span::new(carrier, span);
    let placed = place(&span, &[t], &[], &|_| false, band());
    format!("{:?} refused={:?}", placed.meetings.first().map(|m| m.1), placed.refused.len())
}

#[test]
fn measure_the_doors() {
    use core::f64::consts::PI;
    let point = |x: f64| Interval::from_bounds(x, x);
    for (label, (carrier, surface), wide, door, speed) in [
        ("conic", shallow_circle(2.5e-4), (PI, PI + 0.1), Door::ConicQuadric, 1.0),
        ("line", shallow_line(0.03), (0.0, 1.0), Door::SplineFace, 1.0),
    ] {
        let found = proposal(&carrier, wide, &surface);
        let (lo, hi) = found.bracket();
        let t_star = if label == "conic" { residual_root(&carrier, &surface, wide) } else { 0.5 };
        let h = 1e-6;
        let sine = if label == "conic" {
            (crate::implicit_residual(&surface, carrier.eval(t_star + h)) - crate::implicit_residual(&surface, carrier.eval(t_star - h))).abs() / (2.0 * h)
        } else { 0.03 };
        eprintln!(
            "MEASURE {label} f64: candidate={:e} bracket=({lo:e},{hi:e}) width={:e} adjacent={} ulps={} zero_bands={:e} t*={t_star:e} sine={sine:e} candidate-t*={:e}",
            found.candidate(), hi - lo, hi == lo.next_up(), hi.to_bits() as i64 - lo.to_bits() as i64, (hi - lo) * speed / ZERO, found.candidate() - t_star,
        );
        // Interval, every datum a point.
        let (c_iv, s_iv) = (
            carrier.map_scalar(geom_core::lift::Stated(&point)),
            surface.map_scalar(geom_core::lift::Stated(&point)),
        );
        let found_iv = proposal(&c_iv, (point(wide.0), point(wide.1)), &s_iv);
        let (l, r) = found_iv.bracket();
        eprintln!(
            "MEASURE {label} Interval: candidate=[{:e},{:e}] bracket=([{:e},{:e}],[{:e},{:e}]) spread_zero_bands={:e}",
            found_iv.candidate().lo(), found_iv.candidate().hi(), l.lo(), l.hi(), r.lo(), r.hi(), (r.hi() - l.lo()) * speed / ZERO,
        );
        let iv_span = Span::new(&c_iv, (point(wide.0), point(wide.1)));
        let stored_iv = Place::Proposed(found_iv).stored(&iv_span, &s_iv, band()).map(|s| s.into_parts());
        eprintln!("MEASURE {label} Interval stored: {:?}", stored_iv.map(|(t, _, b)| ((t.lo(), t.hi()), format!("{b:?}"))));
        // Two candidates the stored check admits, read by the placement.
        let end = t_star + 6.5e-9;
        let (a, b) = (end - 0.5e-9, t_star - 6e-9);
        let near = (wide.0, end);
        let span = Span::new(&carrier, near);
        for (name, t) in [("A", a), ("B", b), ("t*", t_star)] {
            let off = crate::implicit_residual(&surface, carrier.eval(t)).abs();
            let stored = Place::Proposed(Proposal::stated_in(&carrier, t, (lo, hi), door))
                .stored(&span, &surface, band())
                .map(|s| { let (t, _, bounded) = s.into_parts(); (t, format!("{bounded:?}")) });
            eprintln!(
                "MEASURE {label} candidate {name}={t:e} (t-t*={:e}) off={off:e} placed={} stored={stored:?} stored-t*={:?}",
                t - t_star, where_placed(&carrier, near, t), stored.as_ref().ok().map(|s| s.0 - t_star),
            );
        }
    }
}
