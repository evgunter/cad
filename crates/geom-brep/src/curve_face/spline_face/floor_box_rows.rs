//! **What stands beside an end on a loft's side**: a spline edge that starts on
//! the side of a leaning lofted wall and leaves it. The boxes beside the end
//! are cut where they bend, and come to the floor slivers.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::{ChartMeeting, SplineFaceRefusal};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

type Read = Result<Vec<ChartMeeting<f64>>, SplineFaceRefusal>;

fn read(carrier: &Curve3<f64>, params: (f64, f64), chart: &NurbsSurface<f64>) -> Read {
    crate::NurbsLane::<f64>::certified().chart_meetings(carrier, params, chart, band())
}

/// The radius of a triangle loft's corners at the height `z`, 1, 1.3 and 1 at
/// 0, ½ and 1, as the control radii of its quadratic.
const RADII: [f64; 3] = [1.0, 1.6, 1.0];

fn radius(z: f64) -> f64 {
    1.0 + 1.2 * z * (1.0 - z)
}

/// The control points of a corner edge about `(x, y)` at the azimuth `at`.
fn corner((x, y): (f64, f64), at: f64) -> [Point3<f64>; 3] {
    let (s, c) = at.sin_cos();
    [0, 1, 2].map(|k: usize| Point3::new(x + RADII[k] * c, y + RADII[k] * s, k as f64 / 2.0))
}

fn quadratic() -> KnotVector {
    KnotVector::bezier(2, (0.0, 1.0)).unwrap()
}

/// The wall of a triangle loft about `about` from its corner at `from`, the
/// next corner a third of a turn on round `way`.
fn wall(about: (f64, f64), from: f64, way: f64) -> NurbsSurface<f64> {
    let rows = [corner(about, from), corner(about, from + way * TAU / 3.0)];
    let across = KnotVector::bezier(1, (0.0, 1.0)).unwrap();
    NurbsSurface::new(across, quadratic(), rows.concat(), vec![1.0; 6]).unwrap()
}

/// **An edge that crosses a wall's side at both its ends is clear of the wall
/// between**: the corner edge of a triangle loft between the heights that it
/// crosses another's corner edge at, against each of that one's two walls
/// there, however the other is turned. Red where a sliver at the floor is grown
/// by its own sides alone: it reaches no end's box, and refuses.
#[test]
fn an_edge_between_two_crossings_of_a_walls_side_is_clear_of_it() {
    let edge = NurbsCurve3::new(quadratic(), corner((0.0, 0.0), 0.0).to_vec(), vec![1.0; 3]);
    let edge = Curve3::Nurbs(Arc::new(edge.unwrap()));
    for (from, turn) in [
        // Refused so at ε 1e-9,
        (0.168, 0.946),
        (0.252, 0.903),
        // at 1e-6,
        (0.112, 0.903),
        (0.2, 0.9),
        (0.42, 0.86),
        // and at neither.
        (0.2, 0.0),
        (0.3, 0.4),
    ] {
        let r = radius(from);
        let about = (r + r * f64::cos(turn), r * f64::sin(turn));
        for way in [1.0, -1.0] {
            let got = read(&edge, (from, 1.0 - from), &wall(about, PI + turn, way));
            assert!(
                matches!(got.as_deref(), Ok([])),
                "from {from}, turned {turn}, {way}: {got:?}"
            );
        }
    }
}

/// A polynomial by its coefficients, lowest first.
fn times(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// The span over `s ∈ [0, 1]` that starts on [`wall`]'s side at the height
/// 0.8 and runs over its chart along `(du, dv)`, standing off it by `off(s)`
/// along `d`.
fn beside(turn: f64, (du, dv): (f64, f64), off: &[f64], d: Vec3<f64>) -> Curve3<f64> {
    let v = [0.8, dv];
    let q: Vec<f64> = {
        let up = times(&v, &[1.0 - v[0], -v[1]]);
        vec![1.0 + 1.2 * up[0], 1.2 * up[1], 1.2 * up[2]]
    };
    let dirs = [PI + turn, PI + turn + TAU / 3.0].map(|a: f64| [a.cos(), a.sin()]);
    let mut power: [Vec<f64>; 3] = core::array::from_fn(|c| {
        if c == 2 {
            return vec![v[0], v[1], 0.0, 0.0];
        }
        times(&q, &[dirs[0][c], du * (dirs[1][c] - dirs[0][c])])
    });
    for (row, d) in power.iter_mut().zip([d.x, d.y, d.z]) {
        for (c, off) in row.iter_mut().zip(off) {
            *c += off * d;
        }
    }
    let choose = [
        [1.0, 0.0, 0.0, 0.0],
        [1.0, 1.0, 0.0, 0.0],
        [1.0, 2.0, 1.0, 0.0],
        [1.0, 3.0, 3.0, 1.0],
    ];
    let control = (0..4)
        .map(|k| {
            let at = |c: usize| {
                (0..=k)
                    .map(|j| choose[k][j] / choose[3][j] * power[c][j])
                    .sum()
            };
            Point3::new(at(0), at(1), at(2))
        })
        .collect();
    let knots = KnotVector::bezier(3, (0.0, 1.0)).unwrap();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap(),
    ))
}

/// The poses of [`beside`]: the wall's turn, the way over its chart, how strongly
/// the span leaves it, and how far from its end, in bands, it comes back.
fn poses() -> impl Iterator<Item = (f64, (f64, f64), f64, f64)> {
    let ways = [(0.4, 0.05), (0.6, 0.15)];
    [0.1, 0.9].into_iter().flat_map(move |turn| {
        ways.into_iter().flat_map(move |way| {
            [0.5, 20.0]
                .into_iter()
                .flat_map(move |a| [5.0, 20.0, 100.0].map(|k| (turn, way, a, k)))
        })
    })
}

/// The wall of [`beside`], and the parameter of a span over it `k` bands past
/// its start.
fn over(turn: f64, (du, dv): (f64, f64), k: f64) -> (NurbsSurface<f64>, f64) {
    let chart = wall((0.0, 0.0), PI + turn, 1.0);
    let at = chart.ders(0.0, 0.8);
    let speed = (at.du * du + at.dv * dv).norm();
    (chart, k * band().escalate() / speed)
}

/// The wall's unit normal where the span starts.
fn normal(chart: &NurbsSurface<f64>) -> Vec3<f64> {
    let at = chart.ders(0.0, 0.8);
    at.du.cross(at.dv).normalize()
}

/// **A touch beside an end on the wall's side refuses**, from 5 bands off the
/// end to 100.
#[test]
fn a_touch_beside_an_end_on_a_walls_side_refuses() {
    for (turn, way, a, k) in poses() {
        let (chart, s) = over(turn, way, k);
        let n = normal(&chart);
        // Off by `a·t·(t − s)²`.
        let off = [0.0, a * s * s, -2.0 * a * s, a];
        let got = read(&beside(turn, way, &off, n), (0.0, 1.0), &chart);
        assert!(
            got.is_err(),
            "turned {turn}, {way:?}, {a}, {k} bands: {got:?}"
        );
    }
}

/// **A crossing beside an end on the wall's side is listed or refused**, from 5
/// bands off the end to 100.
#[test]
fn a_crossing_beside_an_end_on_a_walls_side_is_not_dropped() {
    for (turn, way, a, k) in poses() {
        let (chart, s) = over(turn, way, k);
        let n = normal(&chart);
        // Off by `a·t·(t − s)`.
        let off = [0.0, -a * s, a, 0.0];
        let got = read(&beside(turn, way, &off, n), (0.0, 1.0), &chart);
        if let Ok(found) = &got {
            let [one] = found[..] else {
                panic!("turned {turn}, {way:?}, {a}, {k} bands: {found:?}")
            };
            assert!((one.t - s).abs() < 0.1 * s, "{one:?} for {s:e}");
        }
    }
}

/// **A grown box that holds an end and a second meeting settles neither**: the
/// end's bound reads the whole of the box and does not come within the band, and
/// the one solution's test does not hold. The same box about the end alone is the
/// end's, however far past its own sides a sliver was grown for it. The walk
/// takes a grown box on these two readings alone.
#[test]
fn a_grown_box_that_holds_a_second_meeting_is_not_the_ends() {
    use super::{Cell, NurbsBoxes, Pair, Path, SpanCarrier, Wanting};
    let whole = Cell([(0.0, 1.0); 3]);
    let settles = |span: &Curve3<f64>, chart: &NurbsSurface<f64>, s: f64| {
        let carrier = SpanCarrier::of(span);
        let boxes = NurbsBoxes::new(chart);
        let domain = super::window((0.0, 1.0), (0.0, 1.0)).unwrap();
        let path = Path::of(&carrier).unwrap();
        let speeds = [
            path.speeds((0.0, 1.0)).0,
            boxes.speed_sup(domain, true),
            boxes.speed_sup(domain, false),
        ];
        let pair = Pair {
            path,
            boxes,
            cover: None,
            speeds,
        };
        let end = pair.end_state(0.0, chart, band(), &mut Vec::new()).unwrap();
        // A sliver along `v` beside the end, as the walk's cuts leave one. Grown,
        // its box reaches four times as far along the span as `s`.
        let side = 2.0 * s * speeds[0];
        let wide = |k: usize| side / speeds[k];
        let v = 0.8 + 0.3 * wide(2);
        let sliver = Cell([(0.0, wide(0)), (0.0, wide(1)), (v, v + 0.02 * wide(2))]);
        assert!(!end.at.within(sliver.grown(4.0, whole)), "its own sides");
        let grown = sliver.evened(side, speeds, whole).grown(1.0, whole);
        assert!(end.at.within(grown));
        let jac = pair.jacobian(grown);
        let ends = pair.holds_an_end(grown, &jac, &[end], band(), &mut Wanting::default());
        (ends, pair.krawczyk(grown).is_some(), grown)
    };
    for turn in [0.1, 0.9] {
        for k in [5.0, 20.0, 100.0] {
            let way = (0.4, 0.05);
            let (chart, s) = over(turn, way, k);
            let n = normal(&chart);
            // The end alone, left at one in one.
            let alone = beside(turn, way, &[0.0, 1.0, 0.0, 0.0], n);
            let (ends, _, _) = settles(&alone, &chart, s);
            assert!(ends, "turned {turn}, {k}: the end's own box");
            for (what, off) in [
                ("a crossing", [0.0, -s, 1.0, 0.0]),
                ("a touch", [0.0, s * s, -2.0 * s, 1.0]),
                ("a steep crossing", [0.0, -1e3 * s, 1e3, 0.0]),
            ] {
                let span = beside(turn, way, &off, n);
                let (ends, one, grown) = settles(&span, &chart, s);
                assert!(grown.0[0].0 <= s && s <= grown.0[0].1, "it holds both");
                assert!(!ends && !one, "turned {turn}, {k}, {what}: {ends} {one}");
            }
        }
    }
}
