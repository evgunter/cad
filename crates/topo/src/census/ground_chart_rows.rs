//! [`along_faces`] beside a spline face: the direction and its error, against
//! the direction that the face's own chart gives its intersection with the
//! other face, over random charts.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/census/ground.rs",
    "crates/geom-brep/src/offset_meters.rs",
];

use std::sync::Arc;

use super::*;
use geom::{Curve3, Frame, NurbsCurve2, NurbsCurve3, NurbsSurface, Radius, Surface};
use geom_brep::Pcurve;
use geom_core::spline::KnotVector;
use geom_core::{Point2, Tol};
use test_utils::fuzz::{self, Rng};

type P = Point3<f64>;
type V = Vec3<f64>;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn clamped(degree: usize, spans: usize) -> KnotVector {
    let inner = (1..spans).map(|i| i as f64 / spans as f64);
    let knots = std::iter::repeat_n(0.0, degree + 1)
        .chain(inner)
        .chain(std::iter::repeat_n(1.0, degree + 1))
        .collect();
    KnotVector::clamped(knots, degree).unwrap()
}

/// A chart over a square of side `size`, its net heaved by up to `heave` of
/// that, rational or not.
fn chart(rng: &mut Rng, size: f64, heave: f64) -> NurbsSurface<f64> {
    let (du, dv) = (1 + rng.below(3), 1 + rng.below(3));
    let smooth = |rng: &mut Rng, d: usize| if d == 1 { 1 } else { 1 + rng.below(3) };
    let (su, sv) = (smooth(rng, du), smooth(rng, dv));
    let (nu, nv) = (du + su, dv + sv);
    let rational = rng.below(2) == 0;
    let mut points = Vec::new();
    let mut weights = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let at = |k: usize, n: usize| k as f64 / (n - 1) as f64;
            let mut off = |by: f64| rng.range(-by, by) * heave;
            let (x, y, z) = (off(0.3 / nu as f64), off(0.3 / nv as f64), off(1.0));
            points.push(P::origin() + V::new(at(i, nu) + x, at(j, nv) + y, z) * size);
            weights.push(if rational { rng.range(0.6, 1.6) } else { 1.0 });
        }
    }
    NurbsSurface::new(clamped(du, su), clamped(dv, sv), points, weights).unwrap()
}

/// A face through `at` of unit normal `n` there: a plane, or a cylinder of
/// radius `r` about an axis square to `n`.
fn through(rng: &mut Rng, at: P, n: V, r: f64) -> Surface<f64> {
    let side = n.orthonormal_basis().0;
    if rng.below(2) == 0 {
        return Surface::Plane {
            frame: Frame::new(at, n, side),
        };
    }
    let turn = rng.range(0.0, core::f64::consts::TAU);
    let axis = side * turn.cos() + n.cross(side) * turn.sin();
    Surface::Cylinder {
        frame: Frame::new(at - n * r, axis, n),
        radius: Radius::fixture(r, tol()),
    }
}

/// The chart's point nearest `p` from `uv`, by Newton on its first order.
fn foot(chart: &NurbsSurface<f64>, p: P, mut uv: (f64, f64)) -> (f64, f64) {
    for _ in 0..20 {
        let jet = chart.ders(uv.0, uv.1);
        let (d, across) = (p - jet.point, jet.du.cross(jet.dv));
        let area = across.norm_squared();
        uv.0 += d.cross(jet.dv).dot(across) / area;
        uv.1 += jet.du.cross(d).dot(across) / area;
    }
    uv
}

/// A place both faces hold, a step from `uv` along their meeting.
fn meeting(
    chart: &NurbsSurface<f64>,
    other: &Surface<f64>,
    mut uv: (f64, f64),
) -> Option<(f64, f64)> {
    for _ in 0..30 {
        let jet = chart.ders(uv.0, uv.1);
        let gap = geom_brep::implicit_residual(other, jet.point);
        let g = geom_brep::implicit_gradient(other, jet.point);
        let (a, b) = (g.dot(jet.du), g.dot(jet.dv));
        let s = gap / (a * a + b * b);
        uv = (uv.0 - a * s, uv.1 - b * s);
    }
    let inside = |x: f64| (0.0..=1.0).contains(&x);
    (inside(uv.0) && inside(uv.1)).then_some(uv)
}

/// **The error holds the true edge, and the faces' planes there, wherever a
/// chart, the other face, the angle between them and the point's standing off
/// both are drawn**: the point up to `ε` off each, and the edge's image up to
/// `ε` from it.
///
/// The true edge's direction is the chart's own: `S_u·a + S_v·b` along which
/// the other face's residual does not change.
#[test]
fn the_error_beside_a_spline_face_holds_the_edge() {
    let mut rng = fuzz::start("the_error_beside_a_spline_face_holds_the_edge");
    let eps = tol().eps();
    let (mut read, mut asked, mut closest) = (0, 0, 0.0_f64);
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(400) {
        let size = rng.log_uniform(0.01, 10.0);
        let heave = rng.log_uniform(0.01, 0.6);
        let chart = chart(&mut rng, size, heave);
        // Edges of a chart as often as its inside.
        let side = |rng: &mut Rng| match rng.below(4) {
            0 => 0.0,
            1 => 1.0,
            _ => rng.range(0.05, 0.95),
        };
        let on = (side(&mut rng), side(&mut rng));
        let jet = chart.ders(on.0, on.1);
        let across = jet.du.cross(jet.dv);
        if across.norm() < 0.05 * size * size {
            continue;
        }
        let n1 = across.normalize();
        let turn = rng.range(0.0, core::f64::consts::TAU);
        let (e1, e2) = n1.orthonormal_basis();
        let along = e1 * turn.cos() + e2 * turn.sin();
        let theta = rng.log_uniform(0.003, core::f64::consts::FRAC_PI_2);
        let n2 = n1 * theta.cos() + along.cross(n1) * theta.sin();
        let radius = size * rng.log_uniform(0.2, 5.0);
        let other = through(&mut rng, jet.point, n2, radius);
        let g = geom_brep::implicit_gradient(&other, jet.point);
        let t = (jet.dv * g.dot(jet.du) - jet.du * g.dot(jet.dv)).normalize();
        // The other end of the edge, a stretch on that both faces hold.
        let stretch = size * rng.log_uniform(1e-4, 0.3);
        let to = foot(&chart, jet.point + t * stretch, on);
        let (t, end) = match meeting(&chart, &other, to) {
            Some(end) => (t, end),
            None => {
                let back = foot(&chart, jet.point - t * stretch, on);
                let Some(end) = meeting(&chart, &other, back) else {
                    continue;
                };
                (-t, end)
            }
        };
        let q = chart.eval(end.0, end.1);
        // The point: off the chart by `a`, and off the other by `b`.
        let mut off = || rng.range(-1.0, 1.0) * 0.6 * eps;
        let (a, b, aside, down) = (off(), off(), off(), off());
        let square = t.cross(n1);
        let sine = n2.dot(square);
        let p = jet.point + n1 * a + square * ((b - a * n2.dot(n1)) / sine);
        // The edge's image, off the point's foot by a part of ε.
        let image = foot(&chart, p + t * aside + square * down, on);
        let edge = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(clamped(1, 1), vec![p, q], vec![1.0; 2]).unwrap(),
        ));
        let uv = |(u, v): (f64, f64)| Point2::new(u, v);
        let image = Pcurve::General(Arc::new(
            NurbsCurve2::new(clamped(1, 1), vec![uv(image), uv(end)], vec![1.0; 2]).unwrap(),
        ));
        asked += 1;
        let Some(first) = Sheet::on_chart(&chart, &image, (p, 0.0), band()) else {
            continue;
        };
        let sheets = [first, Sheet::at(&other, p)];
        let normals = sheets.each_ref().map(|s| s.normal);
        let extent = geom_core::test_support::fixture_lever((q - p).norm());
        let Ok(Some(got)) = along_faces(&sheets, &edge, p, (0.0, 1.0), (extent, band())) else {
            continue;
        };
        let Some(DirError::Across { turn, lean }) = got.error else {
            continue;
        };
        read += 1;
        // Past the error, what the row's own arithmetic rounds by.
        let rounds = 1e-13 / theta;
        let off = (got.dir.get() - t).norm();
        let tilts = [(normals[0], n1), (normals[1], g.normalize())].map(|(n, m)| (n - m).norm());
        closest = closest
            .max(off / turn)
            .max(tilts[0] / lean)
            .max(tilts[1] / lean);
        if off > turn + rounds || tilts.iter().any(|&tilt| tilt > lean + rounds) {
            wrong.push(format!(
                "case {case}: size {size:e}, heave {heave}, θ {theta:e}, at {on:?}, off ({a:e}, \
                 {b:e}): {off:e} from the edge, error {turn:e}; planes {tilts:?}, lean {lean:e}"
            ));
        }
    }
    println!("{read} read of {asked}; the closest to its error {closest}");
    assert!(wrong.is_empty(), "{}\n{}", fuzz::replay(), wrong.join("\n"));
}
