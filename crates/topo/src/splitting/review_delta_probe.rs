//! REVIEW PROBE, `embedcorner/review-past-corner-delta`: never merged.
//!
//! - `probe_grazing_eps_ladder`: the grazing row's body at each ε, and a
//!   search for an exhausting graze at ε = 1e-6.
//! - `probe_circle_cover_is_exact`: whether a circle arc's pieces ever
//!   clear what its cover does not (f64 and Interval), with ellipses as
//!   the control that can.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use super::*;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Bounds as _, Interval, Real as _, Tol};

fn ellipse<T: geom_core::Real>(a: f64, b: f64) -> geom::Curve3<T> {
    let at = T::from_f64;
    geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(at(0.0), at(0.0), at(0.0)),
            Vec3::new(at(0.0), at(0.0), at(1.0)),
            Vec3::new(at(1.0), at(0.0), at(0.0)),
        ),
        at(a),
        at(b),
    ))
}

/// The row's body: (walk ran out, cover clears, floor clears, cell ball clears).
fn grazing(band: Band, b: f64, frac: f64) -> (bool, bool, bool, bool, f64) {
    let (a, h) = (1.0_f64, 1.0_f64);
    let d = |t: f64| (h * h + (a * t.cos()).powi(2) + (b * t.sin()).powi(2)).sqrt();
    let delta = d(0.0) - d(FRAC_PI_2);
    let r = d(0.0) - (1.0 - frac) * delta;
    let span = (0.0, FRAC_PI_2);
    let e: geom::Curve3<f64> = ellipse(a, b);
    let q = Point3::new(0.0, 0.0, h);
    let lever = |gap: f64| {
        matches!(
            decide("containment_test_gap", Margin::of(gap - r), band),
            Ok(Sign::Positive)
        )
    };
    let hi = geom::carrier_speed::speed_range(&e).1;
    let walk = e.point_walk(q, span, hi, |p| {
        if !lever(p.gap) {
            return geom::PieceStep::Stop(());
        }
        if lever(p.gap - p.reach) {
            return geom::PieceStep::Settled;
        }
        geom::PieceStep::Halve
    });
    let floor = arc_distance_floor(&e, span, q).unwrap();
    let ei: geom::Curve3<Interval> = ellipse(a, b);
    let qi = q.map(Interval::from_f64);
    let ball = crate::cell_region::Ball::holding(
        qi,
        Point3::new(qi.x + Interval::from_f64(r), qi.y, qi.z),
    );
    let ball_clear = ball.clear_of_arc_as(
        &ei,
        (Interval::from_f64(span.0), Interval::from_f64(span.1)),
        band,
    );
    (
        walk.is_err(),
        lever(floor.near),
        floor.clears(lever),
        ball_clear,
        (r - d(FRAC_PI_2)) / band.escalate(),
    )
}

#[test]
fn probe_grazing_eps_ladder() {
    eprintln!(
        "M2 switch: {}",
        std::env::var_os("PROBE_M2").is_some()
    );
    let run = Band::linear(Tol::witness()).unwrap();
    eprintln!("run's band: zero {:e} escalate {:e}", run.zero(), run.escalate());
    for (name, band) in [
        ("1e-12", Band::linear_at(Tol::witness(), 1e-12).unwrap()),
        ("1e-9 ", Band::linear_at(Tol::witness(), 1e-9).unwrap()),
        ("1e-6 ", Band::linear_at(Tol::witness(), 1e-6).unwrap()),
        ("run  ", run),
    ] {
        let (err, cover, floor, ball, past) = grazing(band, 0.9999, 0.1);
        eprintln!(
            "row at eps {name}: walk ran out {err}, cover clears {cover}, floor clears {floor}, \
             ball clears {ball}, intrusion/escalate {past:.2}"
        );
    }
    // Is the guard load-bearing at ε = 1e-6 on some graze of this family?
    let band = Band::linear_at(Tol::witness(), 1e-6).unwrap();
    let mut found = 0;
    for k in 0..40 {
        let b = 1.0 - 10f64.powf(-5.5 + 3.5 * f64::from(k) / 39.0);
        for frac in [0.05, 0.1, 0.2, 0.3, 0.5] {
            let (err, _cover, floor, ball, past) = grazing(band, b, frac);
            if err && past > 1.0 {
                found += 1;
                if found <= 6 {
                    eprintln!(
                        "eps 1e-6 witness: b = 1 − {:.2e}, frac {frac}: walk ran out, \
                         intrusion/escalate {past:.2}, floor clears {floor}, ball clears {ball}",
                        1.0 - b
                    );
                }
            }
        }
    }
    eprintln!("eps 1e-6: {found} exhausting grazes with an intrusion past the escalation");
}

struct Lcg(test_utils::fuzz::Rng);

impl Lcg {
    fn unit_vec(&mut self) -> [f64; 3] {
        loop {
            let v = [
                self.0.range(-1.0, 1.0),
                self.0.range(-1.0, 1.0),
                self.0.range(-1.0, 1.0),
            ];
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if (0.2..=1.0).contains(&n) {
                return [v[0] / n, v[1] / n, v[2] / n];
            }
        }
    }
}

fn conic<T: geom_core::Real>(
    c: [f64; 3],
    n: [f64; 3],
    u: [f64; 3],
    (a, b): (T, T),
    circle: bool,
) -> geom::Curve3<T> {
    let at = T::from_f64;
    let frame = geom::Frame::new(
        Point3::new(at(c[0]), at(c[1]), at(c[2])),
        Vec3::new(at(n[0]), at(n[1]), at(n[2])),
        Vec3::new(at(u[0]), at(u[1]), at(u[2])),
    );
    if circle {
        geom::Curve3::Circle(geom::Circle::new(frame, a))
    } else {
        geom::Curve3::Ellipse(geom::Ellipse::new(frame, a, b))
    }
}

/// The true distance from `q` to the arc, sampled and refined.
fn true_distance(e: &geom::Curve3<f64>, (t0, t1): (f64, f64), q: Point3<f64>) -> f64 {
    let dist = |t: f64| (e.eval(t) - q).norm();
    let n = 4000;
    let mut best = (dist(t0), t0);
    for i in 0..=n {
        let t = t0 + (t1 - t0) * f64::from(i) / f64::from(n);
        let d = dist(t);
        if d < best.0 {
            best = (d, t);
        }
    }
    let h = (t1 - t0) / f64::from(n);
    let (mut lo, mut hi) = ((best.1 - h).max(t0), (best.1 + h).min(t1));
    for _ in 0..200 {
        let m1 = lo + (hi - lo) / 3.0;
        let m2 = hi - (hi - lo) / 3.0;
        if dist(m1) < dist(m2) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    best.0.min(dist(0.5 * (lo + hi))).min(dist(t1))
}

#[derive(Default, Debug)]
struct Tally {
    cases: usize,
    cover_clears: usize,
    pieces_clear: usize,
    walk_adds: usize,
    false_cover: usize,
    false_pieces: usize,
    near_above_true: f64,
    near_below_true: f64,
}

fn fuzz(circle: bool, interval_width: Option<f64>, n: usize, seed: u64) -> Tally {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Lcg(test_utils::fuzz::Rng::from_seed(seed));
    let mut t = Tally::default();
    for _ in 0..n {
        let c = [
            rng.0.range(-2.0, 2.0),
            rng.0.range(-2.0, 2.0),
            rng.0.range(-2.0, 2.0),
        ];
        let nrm = rng.unit_vec();
        let u = rng.unit_vec();
        let ra = rng.0.log_uniform(1e-2, 10.0);
        let rb = if circle {
            ra
        } else {
            ra * rng.0.log_uniform(1e-3, 30.0)
        };
        let t0 = rng.0.range(-PI, PI);
        let len = if rng.0.below(5) == 0 {
            TAU - rng.0.log_uniform(1e-6, 1.0)
        } else {
            rng.0.log_uniform(1e-4, TAU)
        };
        let span = (t0, t0 + len);
        let e: geom::Curve3<f64> = conic(c, nrm, u, (ra, rb), circle);
        let scale = ra.max(rb);
        let off = rng.unit_vec();
        let q = match rng.0.below(4) {
            0 => {
                let s = rng.0.log_uniform(1e-6, 1.0) * scale;
                let p = e.eval(t0 + len * rng.0.unit());
                Point3::new(p.x + off[0] * s, p.y + off[1] * s, p.z + off[2] * s)
            }
            1 => {
                let s = rng.0.log_uniform(1e-6, 1.0) * scale;
                let p = e.eval(t0 + len + (TAU - len) * rng.0.unit());
                Point3::new(p.x + off[0] * s, p.y + off[1] * s, p.z + off[2] * s)
            }
            2 => {
                let s = rng.0.range(-1.0, 1.0) * scale;
                Point3::new(c[0] + nrm[0] * s, c[1] + nrm[1] * s, c[2] + nrm[2] * s)
            }
            _ => Point3::new(
                c[0] + rng.0.range(-3.0, 3.0) * scale,
                c[1] + rng.0.range(-3.0, 3.0) * scale,
                c[2] + rng.0.range(-3.0, 3.0) * scale,
            ),
        };
        let truth = true_distance(&e, span, q);
        if truth < 1e-6 {
            continue;
        }
        let rel = rng.0.log_uniform(1e-10, 0.5);
        let r = if rng.0.below(4) == 0 {
            truth * (1.0 + rel)
        } else {
            truth * (1.0 - rel)
        };
        t.cases += 1;
        let (cover, pieces, near) = match interval_width {
            None => {
                let lever = |gap: f64| {
                    matches!(
                        decide("containment_test_gap", Margin::of(gap - r), band),
                        Ok(Sign::Positive)
                    )
                };
                let floor = arc_distance_floor(&e, span, q).unwrap();
                let pieces = ArcPieces {
                    carrier: &e,
                    span,
                    q,
                }
                .clear(lever);
                (lever(floor.near), pieces, floor.near)
            }
            Some(w) => {
                let wide = |x: f64| Interval::from_bounds(x * (1.0 - w), x * (1.0 + w));
                let ei: geom::Curve3<Interval> = conic(c, nrm, u, (wide(ra), wide(rb)), circle);
                let qi = q.map(Interval::from_f64);
                let ri = Interval::from_f64(r);
                let spani = (Interval::from_f64(span.0), Interval::from_f64(span.1));
                let lever = |gap: Interval| {
                    matches!(
                        decide("containment_test_gap", Margin::of(gap - ri), band),
                        Ok(Sign::Positive)
                    )
                };
                let floor = arc_distance_floor(&ei, spani, qi).unwrap();
                let pieces = ArcPieces {
                    carrier: &ei,
                    span: spani,
                    q: qi,
                }
                .clear(lever);
                (lever(floor.near), pieces, floor.near.lo())
            }
        };
        t.cover_clears += usize::from(cover);
        t.pieces_clear += usize::from(pieces);
        t.walk_adds += usize::from(pieces && !cover);
        t.false_cover += usize::from(cover && truth <= r);
        t.false_pieces += usize::from(pieces && truth <= r);
        let gap = (near - truth) / truth.max(1.0);
        if gap > t.near_above_true {
            t.near_above_true = gap;
        }
        if -gap > t.near_below_true {
            t.near_below_true = -gap;
        }
    }
    t
}

#[test]
fn probe_circle_cover_is_exact() {
    let n = std::env::var("PROBE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4000);
    for (name, circle, w) in [
        ("circle f64", true, None),
        ("circle Interval point", true, Some(0.0)),
        ("circle Interval w1e-12", true, Some(1e-12)),
        ("circle Interval w1e-9", true, Some(1e-9)),
        ("ellipse f64 (control)", false, None),
        ("ellipse Interval (control)", false, Some(0.0)),
    ] {
        let t = fuzz(circle, w, n, 0x5eed_cafe);
        eprintln!("{name}: {t:?}");
    }
}
