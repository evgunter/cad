//! [`along_faces`] beside a spline face: the direction and its error, against
//! the direction that the face's own chart gives its intersection with the
//! other face, over random charts; and what a row of the chart says.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use super::*;
use geom::{Curve3, Frame, NurbsCurve2, NurbsCurve3, NurbsSurface, Radius, Surface};
use geom_brep::Pcurve;
use geom_core::Tol;
use geom_core::spline::KnotVector;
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

/// The plane through `at` of normal `n` as a skewed net, `at` at its middle.
fn flat(at: P, n: V, size: f64) -> NurbsSurface<f64> {
    let (a, b) = n.orthonormal_basis();
    let points = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
        .map(|(s, t)| at + (a * (s + 0.3 * t) + b * t) * (4.0 * size));
    NurbsSurface::new(clamped(1, 1), clamped(1, 1), points.to_vec(), vec![1.0; 4]).unwrap()
}

/// The straight image from one chart point to another.
fn image_through(ends: [(f64, f64); 2]) -> Pcurve<f64> {
    let points = ends.map(|(u, v)| Point2::new(u, v)).to_vec();
    Pcurve::General(Arc::new(
        NurbsCurve2::new(clamped(1, 1), points, vec![1.0; 2]).unwrap(),
    ))
}

/// **The error holds the true edge, and the faces' planes there, wherever a
/// chart, the other face, the angle between them and the point's standing off
/// both are drawn**: the point up to `ε` off each, and the edge's image up to
/// `ε` from it.
///
/// The true edge's direction is the chart's own: `S_u·a + S_v·b` along which
/// the other face's residual does not change.
///
/// Red where the chart is taken to be flat, where the point's distance off it
/// is left out, and where its arm is taken sixteen times as long. The error is
/// conservative by a factor of about six at the closest pose drawn, so an arm
/// four times as long still holds.
#[test]
fn the_error_beside_a_spline_face_holds_the_edge() {
    let mut rng = fuzz::start("the_error_beside_a_spline_face_holds_the_edge");
    let eps = tol().eps();
    let (mut read, mut asked, mut closest) = (0, 0, 0.0_f64);
    let mut wrong = Vec::new();
    for case in 0..fuzz::scaled(100) {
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
        // The edge runs the way its far end lies from the chart point, which
        // the search from a step along `t` can place behind it.
        let toward = (q - jet.point).normalize().dot(t);
        if toward.abs() < 0.5 {
            continue;
        }
        let t = t * toward.signum();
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
        let image = image_through([image, end]);
        asked += 1;
        let Some(first) = Sheet::on_chart(&chart, &image, (p, 0.0), band()) else {
            continue;
        };
        // A plane is a net as often as not, read where the edge's image on it is.
        let as_net = match &other {
            Surface::Plane { .. } if rng.below(2) == 0 => {
                let net = flat(jet.point, n2, size);
                let ends = [p + t * down, q].map(|x| foot(&net, x, (0.5, 0.5)));
                Some((net, image_through(ends)))
            }
            _ => None,
        };
        let second = match &as_net {
            Some((net, on_net)) => Sheet::on_chart(net, on_net, (p, 0.0), band()),
            None => Some(Sheet::at(&other, p)),
        };
        let Some(second) = second else {
            continue;
        };
        let sheets = [first, second];
        let normals = sheets.each_ref().map(|s| s.normal);
        let extent = geom_core::test_support::fixture_lever((q - p).norm());
        let Ok(got) = along_faces((&sheets, [None; 2]), &edge, p, (0.0, 1.0), (extent, band()))
        else {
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

/// The chart of `z = (x²·a + 2·x·y·b + y²·c)/2` over the square of half-side
/// `half`, exactly, on parameters skewed to `x` and `y`: `x = X + Y/3`.
fn quadric_chart(half: f64, (a, b, c): (f64, f64, f64)) -> NurbsSurface<f64> {
    let gap = |p: V, q: V| p.x * q.x * a + (p.x * q.y + p.y * q.x) * b + p.y * q.y * c;
    let place = |s: f64, t: f64| V::new(half * (s + t / 3.0), half * t, 0.0);
    // Each point's height is the form's blossom at the net's own knots.
    let ends = [[-1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]];
    let mut points = Vec::new();
    for s in ends {
        for t in ends {
            let height = gap(place(s[0], t[0]), place(s[1], t[1]))
                + gap(place(s[0], t[1]), place(s[1], t[0]));
            let mid = place(0.5 * (s[0] + s[1]), 0.5 * (t[0] + t[1]));
            points.push(P::origin() + mid + V::unit_z() * (height * 0.25));
        }
    }
    NurbsSurface::new(clamped(2, 1), clamped(2, 1), points, vec![1.0; 9]).unwrap()
}

/// The image of an edge that runs along `x` from the middle of a
/// [`quadric_chart`], a fifth of a metre on one a metre wide.
fn from_middle() -> Pcurve<f64> {
    image_through([(0.5, 0.5), (0.7, 0.5)])
}

/// **A spline face and one it is tangent to say no direction** of an edge that
/// is a row of neither: neither where
/// the gap between them takes one sign, nor where it takes both, for want of
/// a bound on how fast the spline's bend changes. Red where either reads a
/// slope that no face vouches for.
#[test]
fn beside_a_spline_a_tangent_face_says_no_direction() {
    let floor = Surface::Plane {
        frame: Frame::new(P::origin(), V::unit_z(), V::unit_x()),
    };
    let toward = V::new(0.3, 0.3, 0.0);
    let edge = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            clamped(1, 1),
            vec![P::origin(), P::origin() + toward],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let extent = geom_core::test_support::fixture_lever(toward.norm());
    let read = |form| {
        let (chart, image) = (quadric_chart(0.5, form), from_middle());
        let first = Sheet::on_chart(&chart, &image, (P::origin(), 0.0), band()).unwrap();
        let sheets = [first, Sheet::at(&floor, P::origin())];
        along_faces(
            (&sheets, [None; 2]),
            &edge,
            P::origin(),
            (0.0, 1.0),
            (extent, band()),
        )
    };
    for (what, form) in [
        ("a dome on", (1.0, 0.0, 1.0)),
        ("a saddle through", (1.0, 0.0, -1.0)),
    ] {
        let got = read(form);
        assert!(
            matches!(got, Err(TouchUnread::Curved(CurvedUnread::EdgeDirection))),
            "{what} its plane: {got:?}"
        );
    }
}

/// The unit along `x` on the surface of [`quadric_chart`]'s `form` at `(x, y)`.
fn along_x((a, b, _): (f64, f64, f64), (x, y): (f64, f64)) -> V {
    V::new(1.0, 0.0, a * x + b * y).normalize()
}

/// [`row_way`] of an edge a metre long over the parameters `0..1`.
fn way_at(chart: &NurbsSurface<f64>, image: &Pcurve<f64>, t: f64) -> Option<(UnitVec3<f64>, f64)> {
    let metre = geom_core::test_support::fixture_lever(1.0);
    row_way(chart, image, (t, [0.0, 1.0]), (metre, band()))
}

/// **A row of a chart runs as the surface does along it**, the way its edge's
/// parameter runs, at an end of the chart and inside it. Red where the row's
/// own way is not read.
#[test]
fn a_row_of_a_chart_says_the_way_it_runs() {
    let form = (0.7, -0.4, 0.2);
    let chart = quadric_chart(0.5, form);
    for (v, y) in [(1.0, 0.5), (0.5, 0.0), (0.0, -0.5)] {
        for t in [0.0, 0.3, 1.0] {
            let runs = |ends, u: f64, way: f64| {
                let image = Pcurve::iso_row(v, ends, (0.0, 1.0));
                let got = way_at(&chart, &image, t).unwrap().0.get();
                let want = along_x(form, (0.5 * (2.0 * u - 1.0 + (2.0 * v - 1.0) / 3.0), y)) * way;
                assert!(
                    (got - want).norm() < 1e-13,
                    "{v} at {t}: {got:?}, not {want:?}"
                );
            };
            runs((0.0, 1.0), t, 1.0);
            runs((1.0, 0.0), 1.0 - t, -1.0);
        }
    }
    let fitted = from_middle();
    assert!(way_at(&chart, &fitted, 0.0).is_none(), "no row");
}

/// A rational roof over `x` in `0..1`, its ridge at `u = 1/2`, and a smooth
/// knot past it.
fn roof() -> NurbsSurface<f64> {
    let mut points = Vec::new();
    for x in [0.0, 0.25, 0.5, 0.625, 0.875, 1.0_f64] {
        points.extend([0.0, 1.0].map(|y| P::new(x, y, -0.4 * (x - 0.5).abs())));
    }
    let mut weights = vec![1.0; 12];
    (weights[4], weights[5]) = (1.2, 1.2);
    let along = vec![0.0, 0.0, 0.0, 0.5, 0.5, 0.75, 1.0, 1.0, 1.0];
    let along = KnotVector::clamped(along, 2).unwrap();
    NurbsSurface::new(along, clamped(1, 1), points, weights).unwrap()
}

/// **A row that turns a corner says no way at it**: one across a roof's ridge,
/// within the band of it. It says one beside it, and at a knot it is smooth
/// at, and the row along the ridge says one. Red where a corner's row is read
/// on one side of it.
#[test]
fn a_row_across_a_crease_says_nothing_on_it() {
    let roof = roof();
    let across = Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
    let near = 0.5 * tol().eps();
    for (t, says) in [
        (0.5, false),
        (0.5 + near, false),
        (0.5 - near, false),
        (0.4, true),
        (0.6, true),
        (0.75, true),
    ] {
        let got = way_at(&roof, &across, t);
        assert_eq!(got.is_some(), says, "at {t}: {got:?}");
    }
    let ridge = Pcurve::iso_column(0.5, (0.0, 1.0), (0.0, 1.0));
    let got = way_at(&roof, &ridge, 0.5).expect("along the ridge").0;
    assert!((got.get() - V::unit_y()).norm() < 1e-14, "{got:?}");
}

/// **Two rows say one direction, off by what they part by**, and none where
/// they part by more than the band's zero over the edge, or one is no row.
#[test]
fn two_rows_are_one_edge_only_where_they_part_by_no_length() {
    let eps = tol().eps();
    let metre = geom_core::test_support::fixture_lever(1.0);
    let way = |by: f64| Some((UnitVec3::along(V::new(1.0, by, 0.0)), 0.0));
    let got = one_row([way(0.0), way(0.5 * eps)], metre, band()).expect("one edge");
    let Some(DirError::Across { turn, lean }) = got.error else {
        panic!("{got:?}")
    };
    assert!((turn - 0.5 * eps).abs() < 1e-15 && lean >= turn, "{got:?}");
    for rows in [[way(0.0), way(1.5 * eps)], [way(0.0), None], [None; 2]] {
        assert!(one_row(rows, metre, band()).is_none(), "{rows:?}");
    }
}

/// **Where two faces are tangent, the edge is the row that one of them ends
/// at**: a trough that a floor touches along the row `y = 0`. The error is
/// what the row leaves the floor by. Red where the floor's tilt is left out,
/// or the way toward the edge's start is the way of its parameter.
#[test]
fn a_smooth_edge_runs_as_the_row_it_is() {
    let trough = quadric_chart(0.5, (0.0, 0.0, 1.0));
    let image = Pcurve::iso_row(0.5, (0.5, 0.7), (0.0, 1.0));
    let edge = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            clamped(1, 1),
            vec![P::origin(), P::origin() + V::unit_x() * 0.2],
            vec![1.0; 2],
        )
        .unwrap(),
    ));
    let extent = geom_core::test_support::fixture_lever(0.2);
    for tilt in [0.0, 0.5 * tol().eps()] {
        let floor = Surface::Plane {
            frame: Frame::new(
                P::origin(),
                V::new(-tilt, 0.0, 1.0).normalize(),
                V::unit_y(),
            ),
        };
        for (t, far, way) in [(0.0, 1.0, 1.0), (1.0, 0.0, -1.0)] {
            let p = edge.eval(t);
            let first = Sheet::on_chart(&trough, &image, (p, t), band()).unwrap();
            let sheets = [first, Sheet::at(&floor, p)];
            let rows = [way_at(&trough, &image, t), None];
            assert!(rows[0].is_some());
            let got = along_faces((&sheets, rows), &edge, p, (t, far), (extent, band()));
            let got = got.expect("a row");
            assert!(
                (got.dir.get() - V::unit_x() * way).norm() < 1e-13,
                "{got:?}"
            );
            let Some(DirError::Across { turn, lean }) = got.error else {
                panic!("{got:?}")
            };
            assert!(
                (lean - tilt).abs() < 1e-13 && turn >= lean,
                "{tilt}: {got:?}"
            );
        }
    }
}

/// **A chart that bounds no normal at the point says none**: at a pole and on
/// a crease, and it is read beside either. A crease takes the chart's cells
/// along it too. Red where the reach is not cut short of the crease.
#[test]
fn a_chart_is_read_beside_a_pole_or_a_crease_and_not_on_it() {
    let r2 = core::f64::consts::FRAC_1_SQRT_2;
    // A quarter disc about the origin, collapsed at `u = 0`.
    let rim = [(1.0, 0.0, 1.0), (1.0, 1.0, r2), (0.0, 1.0, 1.0)];
    let mut points = vec![P::origin(); 3];
    points.extend(rim.map(|(x, y, _)| P::new(x, y, 0.0)));
    let weights = [rim.map(|r| r.2), rim.map(|r| r.2)].concat();
    let pole = NurbsSurface::new(clamped(1, 1), clamped(2, 1), points, weights).unwrap();
    let roof = roof();
    let read = |chart: &NurbsSurface<f64>, u: f64| {
        let image = image_through([(u, 0.5), (1.0, 0.5)]);
        Sheet::on_chart(chart, &image, (chart.eval(u, 0.5), 0.0), band()).is_some()
    };
    for (what, chart, at, by) in [("a pole", &pole, 0.0, 0.2), ("a crease", &roof, 0.5, 0.4)] {
        assert!(!read(chart, at), "{what}");
        assert!(read(chart, at + by), "beside {what}");
    }
}

/// **A chart is read at `Interval` too**, and the box holds the direction
/// read at `f64`, with an error no less.
#[test]
fn a_chart_is_read_at_interval() {
    use geom_core::{Bounds as _, Interval, lift::Stated};
    let lift = Interval::from_f64;
    let chart = quadric_chart(0.5, (0.7, -0.4, 0.2));
    let wall = Surface::Plane {
        frame: Frame::new(P::origin(), V::unit_y(), V::unit_x()),
    };
    let image = from_middle();
    let Pcurve::General(on_chart) = &image else {
        unreachable!("made general")
    };
    let to = V::unit_x() * 0.2;
    let edge = NurbsCurve3::new(
        clamped(1, 1),
        vec![P::origin(), P::origin() + to],
        vec![1.0; 2],
    );
    let edge = Curve3::Nurbs(Arc::new(edge.unwrap()));
    let extent = geom_core::test_support::fixture_lever(to.norm());
    let sheets = [
        Sheet::on_chart(&chart, &image, (P::origin(), 0.0), band()).unwrap(),
        Sheet::at(&wall, P::origin()),
    ];
    let got = along_faces(
        (&sheets, [None; 2]),
        &edge,
        P::origin(),
        (0.0, 1.0),
        (extent, band()),
    );
    let want = got.expect("the faces cross");
    let (chart, wall) = (chart.fixture_at(lift), wall.fixture_at(Stated(&lift)));
    let image = Pcurve::General(Arc::new(on_chart.fixture_at(lift)));
    let at = Point3::<Interval>::origin();
    let sheets = [
        Sheet::on_chart(&chart, &image, (at, Interval::zero()), band()).unwrap(),
        Sheet::at(&wall, at),
    ];
    let extent = geom_core::test_support::fixture_lever(lift(to.norm()));
    let edge = edge.fixture_at(Stated(&lift));
    let toward = (Interval::zero(), Interval::one());
    let got = along_faces((&sheets, [None; 2]), &edge, at, toward, (extent, band()));
    let got = got.expect("the faces cross");
    let (d, w) = (got.dir.get(), want.dir.get());
    for (x, y) in [(d.x, w.x), (d.y, w.y), (d.z, w.z)] {
        let e = x.ends().expect("a number");
        assert!(
            e.lo() <= y && y <= e.hi() && e.hi() - e.lo() < 1e-9,
            "{x:?} of {y}"
        );
    }
}

/// **An edge that runs past the seam of a closed chart is read on the chart**,
/// and not on its net's extension: a rim of a round wall, whose image starts
/// before the seam and ends past it, as a row and as an image that is none.
/// Red where an image past the seam is not named in the net's domain: the row
/// then runs along the extension, and the other is not read.
#[test]
fn past_the_seam_of_a_closed_chart_the_chart_is_read() {
    let wall = crate::test_support::barrel(1.0, 0.0);
    let (from, to) = (0.9, 1.2);
    let row = Pcurve::iso_row(0.0, (from, to), (0.0, 1.0));
    let fitted = image_through([(from, 0.0), (to, 0.0)]);
    for t in [0.0, 0.2, 0.5, 1.0] {
        let u = from + t * (to - from);
        let on = if u > 1.0 { u - 1.0 } else { u };
        let jet = wall.ders(on, 0.0);
        let got = way_at(&wall, &row, t).unwrap().0.get();
        let want = jet.du.normalize();
        assert!((got - want).norm() < 1e-12, "{t}: {got:?}, not {want:?}");
        let sheet = Sheet::on_chart(&wall, &fitted, (jet.point, t), band())
            .unwrap_or_else(|| panic!("{t}: not read"));
        let normal = jet.du.cross(jet.dv).normalize();
        assert!(sheet.normal.cross(normal).norm() < 1e-12, "{t}");
        assert!(sheet.off(jet.point, t) < 1e-12, "{t}");
    }
}

/// **A row that passes the seam of a chart that closes in a corner says no way
/// at it**: a tube of a teardrop's section, its point at the seam. A row that
/// ends at the seam has the slope of the side that it lies on, whichever end of
/// the net its image names, and one that passes the seam of a round wall has
/// the one slope there. Red where the seam is not looked at: the row that
/// passes it reads one side's slope, as certain, and one that starts at the
/// domain's high end and runs past it reads the side it is not on.
#[test]
fn a_row_across_a_seam_that_is_a_corner_says_nothing_on_it() {
    let ring = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
    let net = ring
        .iter()
        .flat_map(|&(x, y)| [P::new(x, y, 0.0), P::new(x, y, 1.0)])
        .collect();
    let drop = NurbsSurface::new(clamped(4, 1), clamped(1, 1), net, vec![1.0; 10]).unwrap();
    let row = |ends| Pcurve::iso_row(0.0, ends, (0.0, 1.0));
    let near = 0.1 * tol().eps();
    for t in [0.5 - near, 0.5, 0.5 + near] {
        let got = way_at(&drop, &row((0.9, 1.1)), t);
        assert!(got.is_none(), "at {t}: {got:?}");
    }
    let [leaves, comes] = [V::new(-1.0, 1.0, 0.0), V::new(1.0, 1.0, 0.0)].map(V::normalize);
    for (ends, t, want) in [
        ((0.0, 0.5), 0.0, leaves),
        ((1.0, 1.5), 0.0, leaves),
        ((0.5, 1.0), 1.0, comes),
        ((-0.5, 0.0), 1.0, comes),
        ((1.0, 0.5), 0.0, -comes),
        ((0.0, -0.5), 0.0, -comes),
        ((0.5, 0.0), 1.0, -leaves),
        ((1.5, 1.0), 1.0, -leaves),
        // The whole ring, from the seam to the seam.
        ((0.0, 1.0), 0.0, leaves),
        ((0.0, 1.0), 1.0, comes),
    ] {
        let (got, turns) = way_at(&drop, &row(ends), t).unwrap();
        assert!((got.get() - want).norm() < 1e-13, "{ends:?} {t}: {got:?}");
        assert_eq!(turns, 0.0, "{ends:?}");
    }
    let wall = crate::test_support::barrel(1.0, 0.0);
    let (got, turns) = way_at(&wall, &row((0.75, 1.25)), 0.5).unwrap();
    let want = wall.ders(0.0, 0.0).du.normalize();
    assert!(
        (got.get() - want).norm() < 1e-12 && turns < 1e-12,
        "{got:?}"
    );
}
