//! Reviewer probes of the hull-against-hull gap beside a spline face
//! ([`super::off_cell`], `super::super::support_gap`): wider random nets
//! and pieces than `spline_rows`' own, and directions of any length.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Interval, Point3, Vec3};
use test_utils::fuzz::Rng;

fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// A clamped knot vector over `[0, 1]` with random interior knots, some
/// repeated (a crease at full multiplicity). Its count of control points.
fn knots(rng: &mut Rng, degree: usize) -> (KnotVector, usize) {
    let mut inner = Vec::new();
    for _ in 0..rng.below(3) {
        let k = rng.range(0.1, 0.9);
        for _ in 0..=rng.below(degree) {
            inner.push(k);
        }
    }
    inner.sort_by(f64::total_cmp);
    let n = degree + 1 + inner.len();
    let all = [vec![0.0; degree + 1], inner, vec![1.0; degree + 1]].concat();
    (KnotVector::clamped(all, degree).unwrap(), n)
}

fn weight(rng: &mut Rng, mode: usize) -> f64 {
    match mode {
        0 => 1.0,
        1 => rng.log_uniform(1e-6, 1e6),
        2 => rng.log_uniform(1e-12, 1.0),
        _ => rng.range(0.5, 2.0),
    }
}

fn step(rng: &mut Rng) -> Vec3<f64> {
    Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    )
}

/// A random patch: degrees 1 to 3, interior knots and creases, weights by
/// `mode`, sometimes a side collapsed to a point, sometimes folded.
fn patch(rng: &mut Rng) -> NurbsSurface<f64> {
    let (pu, pv) = (1 + rng.below(3), 1 + rng.below(3));
    let ((ku, nu), (kv, nv)) = (knots(rng, pu), knots(rng, pv));
    let mode = rng.below(4);
    let wild = rng.below(3) == 0;
    let collapsed = rng.below(4) == 0;
    let mut net = Vec::new();
    let mut weights = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            #[allow(clippy::cast_precision_loss)]
            let (x, y) = (i as f64, j as f64);
            let r = if wild { 2.5 } else { 0.4 };
            let q = if collapsed && i == 0 {
                p(0.0, 0.0, 0.0)
            } else {
                p(
                    x + rng.range(-r, r),
                    y + rng.range(-r, r),
                    rng.range(-2.0 * r, 2.0 * r),
                )
            };
            net.push(q);
            weights.push(weight(rng, mode));
        }
    }
    NurbsSurface::new(ku, kv, net, weights).unwrap()
}

/// A random piece's curve and a span of it, long spans among them.
fn piece(rng: &mut Rng) -> (Curve3<f64>, (f64, f64)) {
    let (d, e) = (step(rng), step(rng));
    let span = |rng: &mut Rng, reach: f64| {
        let long = rng.log_uniform(1e-4, reach);
        let from = rng.range(-reach, reach);
        (from, from + long)
    };
    match rng.below(4) {
        0 => (
            Curve3::line(Point3::origin(), geom_core::UnitVec3::chord(d).0),
            span(rng, 50.0),
        ),
        1 => (
            Curve3::circle(
                Point3::origin(),
                d.cross(e),
                geom_core::Size::fixture(rng.log_uniform(1e-3, 30.0)),
                d,
            ),
            span(rng, 12.0),
        ),
        2 => {
            let (a, b) = (rng.log_uniform(1e-3, 30.0), rng.log_uniform(1e-3, 30.0));
            let u = d - d.cross(e).normalize() * 0.0;
            let u = u - d.cross(e) * (u.dot(d.cross(e)) / d.cross(e).dot(d.cross(e)));
            (
                Curve3::ellipse(
                    Point3::origin(),
                    d.cross(e),
                    geom_core::Size::fixture(a),
                    geom_core::Size::fixture(b),
                    u,
                )
                .unwrap(),
                span(rng, 12.0),
            )
        }
        _ => {
            let degree = 1 + rng.below(3);
            let (k, n) = knots(rng, degree);
            let mode = rng.below(4);
            let points = (0..n).map(|_| Point3::origin() + step(rng)).collect();
            let weights = (0..n).map(|_| weight(rng, mode)).collect();
            let long = rng.log_uniform(1e-4, 1.0);
            let from = rng.range(0.0, 1.0 - long);
            (
                Curve3::Nurbs(Arc::new(NurbsCurve3::new(k, points, weights).unwrap())),
                (from, (from + long).min(1.0)),
            )
        }
    }
}

/// A span of `[0, 1]`: any length, sometimes none at all.
fn cell_span(rng: &mut Rng) -> (f64, f64) {
    let long = rng.log_uniform(1e-4, 1.0);
    let from = rng.range(0.0, 1.0 - long);
    match rng.below(8) {
        0 => (from, from),
        1 => (0.0, 1.0),
        _ => (from, (from + long).min(1.0)),
    }
}

struct Case {
    curve: Curve3<f64>,
    t: (f64, f64),
    chart: NurbsSurface<f64>,
    u: (f64, f64),
    v: (f64, f64),
    /// The least distance sampled, an upper bound on the true one.
    least: f64,
}

fn case(rng: &mut Rng) -> Case {
    let chart = patch(rng);
    let (curve, t) = piece(rng);
    let (u, v) = (cell_span(rng), cell_span(rng));
    let within = |rng: &mut Rng, (lo, hi): (f64, f64)| match rng.below(4) {
        0 => lo,
        1 => hi,
        _ => rng.range(lo, hi),
    };
    let (us, vs, ts) = (within(rng, u), within(rng, v), within(rng, t));
    let off = step(rng);
    let apart = off * (rng.log_uniform(1e-9, 0.3) / off.norm());
    let shift = (curve.eval(ts) + apart) - chart.eval(us, vs);
    let chart = chart.map_points(|q| q + shift);
    let mut least = apart.norm();
    let at = |(lo, hi): (f64, f64), k: u32, n: u32| lo + (hi - lo) * f64::from(k) / f64::from(n);
    for i in 0..=24 {
        let c = curve.eval(at(t, i, 24));
        for j in 0..=10 {
            for k in 0..=10 {
                least = least.min((c - chart.eval(at(u, j, 10), at(v, k, 10))).norm());
            }
        }
    }
    Case {
        curve,
        t,
        chart,
        u,
        v,
        least,
    }
}

/// The hull gap of a wide family of patches and pieces is never more than
/// a sampled distance between them.
#[test]
fn probe_the_gap_over_wild_nets_and_long_pieces() {
    let mut rng = test_utils::fuzz::start("probe_the_gap_over_wild_nets");
    let replay = test_utils::fuzz::replay();
    let (mut read, mut positive, mut tight) = (0, 0, 0);
    let mut worst: f64 = 0.0;
    let n = test_utils::fuzz::scaled(6000);
    for _ in 0..n {
        let c = case(&mut rng);
        let lifted = geom::Surface::Nurbs(Arc::new(c.chart.clone()))
            .fixture_at(geom_core::lift::Certified);
        let carrier: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&c.curve);
        let piece = super::piece_of(&carrier, c.t, &lifted);
        let cell = super::Cell {
            u: c.u,
            v: c.v,
            enc: lifted.point_eval(c.u.0, c.v.0),
            capped: false,
        };
        let Some(gap) = super::off_cell(&lifted, &piece, cell) else {
            continue;
        };
        read += 1;
        if gap > 0.0 {
            positive += 1;
        }
        if gap > 0.5 * c.least {
            tight += 1;
        }
        worst = worst.max(gap - c.least);
        assert!(
            gap <= c.least + 1e-11 * (1.0 + c.least),
            "a gap of {gap:e} where they stand {:e} apart: cell {:?} x {:?}, piece {:?} of {:?}, \
             chart {:?}; {replay}",
            c.least,
            c.u,
            c.v,
            c.t,
            c.curve,
            c.chart
        );
    }
    println!("{n} cases, {read} read, {positive} positive, {tight} past half the distance, worst excess {worst:e}");
    assert!(positive > n / 20, "the probe reads too few positive gaps");
}

/// `support_gap` along any direction, of any length, zero, or no number:
/// a certified gap is never more than the sampled distance.
#[test]
fn probe_any_direction_gives_a_distance_from_below() {
    let mut rng = test_utils::fuzz::start("probe_any_direction");
    let replay = test_utils::fuzz::replay();
    let (mut some, mut certified, mut positive) = (0, 0, 0);
    let n = test_utils::fuzz::scaled(4000);
    for _ in 0..n {
        let c = case(&mut rng);
        let lifted = geom::Surface::Nurbs(Arc::new(c.chart.clone()))
            .fixture_at(geom_core::lift::Certified);
        let carrier: Curve3<Interval> = geom_core::scalar_map::Reads::read_brackets(&c.curve);
        let piece = super::piece_of(&carrier, c.t, &lifted);
        let cell = super::Cell {
            u: c.u,
            v: c.v,
            enc: lifted.point_eval(c.u.0, c.v.0),
            capped: false,
        };
        let cell_hull = super::Hull::of(&lifted, cell);
        let (hull, _) = &**piece.hull.as_ref().unwrap();
        for _ in 0..6 {
            let scale = match rng.below(8) {
                0 => 0.0,
                1 => f64::NAN,
                2 => f64::INFINITY,
                3 => 5e-324,
                4 => rng.log_uniform(1e-320, 1e-150),
                5 => rng.log_uniform(1e150, 1e307),
                _ => rng.log_uniform(1e-3, 1e3),
            };
            let mut n = step(&mut rng) * scale;
            if rng.below(6) == 0 {
                n = Vec3::new(n.x, 0.0, 0.0);
            }
            let Some(gap) = super::super::support_gap(hull, &cell_hull, n) else {
                continue;
            };
            some += 1;
            if !gap.is_certified() {
                continue;
            }
            certified += 1;
            if gap.lo() > 0.0 {
                positive += 1;
            }
            assert!(
                gap.lo() <= c.least + 1e-11 * (1.0 + c.least),
                "a gap of {:e} along {n:?} where they stand {:e} apart: cell {:?} x {:?}, piece \
                 {:?} of {:?}; {replay}",
                gap.lo(),
                c.least,
                c.u,
                c.v,
                c.t,
                c.curve
            );
            assert!(!gap.lo().is_nan(), "a certified gap that is no number along {n:?}; {replay}");
        }
    }
    println!("{n} cases: {some} gaps, {certified} certified, {positive} positive");
}

use super::spline_rows::{Part, band, every_row, quarter, whole};
use crate::spline_region::rows::{rect, sheet, twisted};

/// **Beside a saddle** (`z = c·u·v`, a twisted loft's wall), over its
/// middle: a line in the tangent plane lifted `h` along the normal. Along
/// the diagonal the saddle falls away on, its distance is `h`, at its
/// middle. Along the diagonal it rises on, the saddle comes up through the
/// line `sqrt(h/c)` from the middle: it crosses the face. Along an iso
/// line, which is straight in the saddle, it stands `h` less the normal's
/// turn off it.
#[test]
fn probe_a_line_over_a_saddles_middle() {
    let c = 0.6;
    let chart = twisted(c);
    let face = |s: &geom::NurbsSurface<f64>| sheet(s, &rect((0.1, 0.9), (0.1, 0.9)));
    let k = band().escalate();
    let n = Vec3::new(-c * 0.5, -c * 0.5, 1.0).normalize();
    let mid = chart.eval(0.5, 0.5);
    let line = |h: f64, d: Vec3<f64>, half: f64| {
        let d = d.normalize() * half;
        Part::Line(mid + n * h - d, mid + n * h + d)
    };
    let falls = Vec3::new(1.0, -1.0, 0.0);
    let rises = Vec3::new(1.0, 1.0, c);
    let iso = Vec3::new(0.0, 1.0, c * 0.5);
    let wrong = every_row(
        (&chart, &face),
        &[
            ("falling away, eleven eps", line(1.1 * k, falls, 0.25), 1.1),
            ("falling away, nine eps", line(0.9 * k, falls, 0.25), 0.9),
            ("falling away, under it, eleven eps", line(-1.1 * k, rises, 0.25), 1.1),
            ("rising through it, eleven eps", line(1.1 * k, rises, 0.25), 0.0),
            ("rising through it, a thousand eps", line(100.0 * k, rises, 0.25), 0.0),
            ("along an iso, twelve eps", line(1.2 * k, iso, 0.2), 1.1),
            ("along an iso, nine eps", line(0.9 * k, iso, 0.2), 0.9),
            ("short and falling away, eleven eps", line(1.1 * k, falls, 1e-4), 1.1),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Over a cylinder spline's interior**: a slanted line of the tangent
/// plane lifted off it, nearest at its middle; an arc concentric with it.
#[test]
fn probe_parts_over_a_cylinder_splines_interior() {
    let k = band().escalate();
    let (s, c) = (0.7_f64).sin_cos();
    let slant = |r: f64| {
        let d = Vec3::new(-s * 0.6, c * 0.6, 0.8) * 0.2;
        let at = p(r * c, r * s, 0.5);
        Part::Line(at - d, at + d)
    };
    let arc = |r: f64| {
        Part::Arc(
            p(0.0, 0.0, 0.5),
            Vec3::unit_z(),
            Vec3::unit_x(),
            r,
            (0.3, 1.2),
        )
    };
    let wrong = every_row(
        (&quarter(), &whole),
        &[
            ("a slanted tangent at eleven eps outside", slant(1.0 + 1.1 * k), 1.1),
            ("a slanted tangent at nine eps outside", slant(1.0 + 0.9 * k), 0.9),
            ("a slanted chord at eleven eps inside its middle", slant(1.0 - 1.1 * k), 0.0),
            ("an arc at a thousand eps outside", arc(1.0 + 100.0 * k), 100.0),
            ("an arc at a thousand eps inside", arc(1.0 - 100.0 * k), 100.0),
            ("an arc at eleven eps outside", arc(1.0 + 1.1 * k), 1.1),
            ("an arc at nine eps outside", arc(1.0 - 0.9 * k), 0.9),
        ],
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}
