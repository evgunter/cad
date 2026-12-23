//! never-merge: the review of PR 10069 at 428bf445c. Worth taking in: the
//! seam, the far seam (its Interval half) and the i32 rows; the last is red
//! at that head. The fuzz computes its lengths off the cyclic data.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use std::sync::Arc;

use geom::carrier_speed::length_hi;
use geom::{Curve3, PeriodicNurbs3};
use geom_core::scalar_map::Included as _;
use geom_core::{Bounds, Interval, Point3, Real};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.u() * k as f64) as usize).min(k - 1)
    }
}

/// The loop's cyclic data and a length table of its own.
struct Mine {
    u: Vec<f64>,
    d: Vec<[f64; 3]>,
    t: f64,
    spans: Vec<f64>,
}
impl Mine {
    fn new(u: Vec<f64>, d: Vec<[f64; 3]>, t: f64) -> Self {
        let mut m = Self {
            u,
            d,
            t,
            spans: vec![],
        };
        let n = m.u.len();
        m.spans = (0..n).map(|i| m.in_span(i, 0.0, 1.0)).collect();
        m
    }
    /// Knot `u0 + (u_i - u0) + kT` relative to u0.
    fn k(&self, i: i64) -> f64 {
        let n = self.u.len() as i64;
        (self.u[i.rem_euclid(n) as usize] - self.u[0]) + i.div_euclid(n) as f64 * self.t
    }
    fn speed(&self, i: usize, x: f64) -> f64 {
        let n = self.u.len() as i64;
        let i = i as i64;
        // d_j lives on knots j-1, j, j+1: C' = quadratic on q_j = 3(d_{j+1}-d_j)/(k_{j+2}-k_{j-1}).
        let q = |j: i64| {
            let w = 3.0 / (self.k(j + 2) - self.k(j - 1));
            let (a, b) = (
                self.d[j.rem_euclid(n) as usize],
                self.d[(j + 1).rem_euclid(n) as usize],
            );
            [0, 1, 2].map(|c| (b[c] - a[c]) * w)
        };
        let mix = |a: [f64; 3], b: [f64; 3], s: f64| [0, 1, 2].map(|c| a[c] * (1.0 - s) + b[c] * s);
        let at = |a: i64, b: i64| (x - self.k(a)) / (self.k(b) - self.k(a));
        let (q0, q1, q2) = (q(i - 1), q(i), q(i + 1));
        let r = mix(
            mix(q0, q1, at(i - 1, i + 1)),
            mix(q1, q2, at(i, i + 2)),
            at(i, i + 1),
        );
        (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()
    }
    /// Fractions of span i, Gauss 3 on 64 pieces.
    fn in_span(&self, i: usize, f0: f64, f1: f64) -> f64 {
        let (a, w) = (self.k(i as i64), self.k(i as i64 + 1) - self.k(i as i64));
        let m = 64;
        let h = (f1 - f0) / m as f64;
        let g = 0.6f64.sqrt();
        (0..m)
            .map(|p| {
                let c = f0 + h * (p as f64 + 0.5);
                [(-g, 5.0), (0.0, 8.0), (g, 5.0)]
                    .iter()
                    .map(|(x, wt)| wt / 18.0 * self.speed(i, a + w * (c + x * h / 2.0)))
                    .sum::<f64>()
            })
            .sum::<f64>()
            * h
            * w
    }
    fn turn(&self) -> f64 {
        self.spans.iter().sum()
    }
    /// Length from the turn's start to `r` past it, `r` in [0, T].
    fn upto(&self, r: f64) -> f64 {
        let mut s = 0.0;
        for i in 0..self.u.len() {
            let (a, b) = (self.k(i as i64), self.k(i as i64 + 1));
            if r >= b {
                s += self.spans[i];
            } else {
                if r > a {
                    s += self.in_span(i, 0.0, (r - a) / (b - a));
                }
                break;
            }
        }
        s
    }
    /// Length between turns-and-remainders.
    fn between(&self, a: (f64, f64), b: (f64, f64)) -> f64 {
        ((b.0 - a.0) * self.turn() + self.upto(b.1) - self.upto(a.1)).abs()
    }
    /// A stored parameter as (turn, remainder).
    fn split(&self, x: f64) -> (f64, f64) {
        let y = x - self.u[0];
        let k = (y / self.t).floor();
        (k, (y - k * self.t).clamp(0.0, self.t))
    }
}

fn make(rng: &mut Rng, kind: usize) -> (Mine, PeriodicNurbs3<f64>) {
    let n = 3 + rng.n(8);
    let t = match kind % 5 {
        0 => 1.0,
        1 => 0.7,
        2 => core::f64::consts::TAU,
        3 => rng.r(1e-3, 1e3),
        _ => 1.0 / 3.0,
    };
    let start = [0.0, 0.3, -5.1, 1234.567][rng.n(4)];
    let mut g: Vec<f64> = (0..n)
        .map(|_| {
            if kind % 2 == 0 {
                rng.r(0.5, 1.5)
            } else {
                10f64.powf(rng.r(-5.0, 0.0))
            }
        })
        .collect();
    let s: f64 = g.iter().sum();
    g.iter_mut().for_each(|x| *x *= t / s);
    let mut u = vec![start];
    for i in 0..n - 1 {
        u.push(u[i] + g[i]);
    }
    let d: Vec<[f64; 3]> = (0..n)
        .map(|_| [rng.r(-2., 2.), rng.r(-2., 2.), rng.r(-2., 2.)])
        .collect();
    let net = d.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect();
    let l = PeriodicNurbs3::new(u.clone(), net, t).unwrap();
    (Mine::new(u, d, t), l)
}

fn jitter(rng: &mut Rng, x: f64) -> f64 {
    let mut y = x;
    for _ in 0..rng.n(5) {
        y = y.next_up();
    }
    for _ in 0..rng.n(5) {
        y = y.next_down();
    }
    y
}

fn param(rng: &mut Rng, m: &Mine, far: bool) -> f64 {
    let k = if far {
        rng.r(-9000., 9000.).floor()
    } else {
        rng.r(-5., 5.).floor()
    };
    let base = match rng.n(3) {
        0 => m.u[rng.n(m.u.len())] + k * m.t,
        1 => m.u[0] + k * m.t,
        _ => m.u[0] + (k + rng.u()) * m.t,
    };
    if rng.n(2) == 0 {
        jitter(rng, base)
    } else {
        base
    }
}

/// Upper bound at f64 and Interval, point and box; the box holds members.
#[test]
fn review_fuzz() {
    let mut rng = Rng(0x9e3779b97f4a7c15);
    let (mut below, mut zero, mut unheld, mut count) = (vec![], 0, vec![], 0);
    let (mut worst_f64, mut worst_iv, mut worst_box) = (0f64, 0f64, 0f64);
    let (mut loosest, mut refused) = (0f64, 0);
    for case in 0..15 {
        let (m, l) = make(&mut rng, case);
        let l = if case % 3 == 1 { l.reversed() } else { l };
        let sign = if case % 3 == 1 { -1.0 } else { 1.0 };
        let sup = l.speed_upper_bound().get();
        let c = Curve3::Periodic(Arc::new(l));
        let ci = c.included::<Interval>();
        for j in 0..60 {
            let far = j % 5 == 4;
            let (a, b) = {
                let a = param(&mut rng, &m, far);
                let b = match rng.n(4) {
                    0 => jitter(&mut rng, a),
                    1 => a + rng.r(-1.5, 1.5) * m.t,
                    _ => {
                        let far = far && rng.n(2) == 0;
                        param(&mut rng, &m, far)
                    }
                };
                (a, b)
            };
            let truth = m.between(m.split(a), m.split(b));
            let (sa, sb) = (sign * a, sign * b);
            // The reading's own rounding of a parameter, at the greatest speed.
            let ulp = sup * (a.abs() + b.abs() + m.t) * 1e-15 + truth * 1e-9;
            count += 1;
            let f = length_hi(&c, sa, sb);
            let p = Interval::from_f64;
            let i = length_hi(&ci, p(sa), p(sb));
            if f.is_nan() || i.hi().is_nan() {
                below.push(format!("poison {case} {a} {b}"));
                continue;
            }
            if a != b && f == 0.0 {
                zero += 1;
            }
            worst_f64 = worst_f64.max(truth - f - ulp);
            worst_iv = worst_iv.max(truth - i.hi() - ulp);
            if truth > f + ulp || truth > i.hi() + ulp {
                below.push(format!(
                    "{case} [{a:?},{b:?}] truth {truth} f64 {f} iv {i:?}"
                ));
            }
            if !(i.lo() <= f + ulp && f <= i.hi() + ulp) {
                unheld.push(format!("point {case} [{a:?},{b:?}] {f} {i:?}"));
            }
            if truth > 0.5 * m.turn() {
                loosest = loosest.max(i.hi() / truth);
            }
            // A box about each end.
            let mut wide = |x: f64| {
                let w = [0.0, 1e-17, 1e-9, 0.3, 1.0, 2.5, 7.4][rng.n(7)] * m.t;
                let (w0, w1) = (w * rng.u(), w * rng.u());
                (x - w0, x + w1)
            };
            let (wa, wb) = (wide(sa), wide(sb));
            let bx = length_hi(
                &ci,
                Interval::from_bounds(wa.0, wa.1),
                Interval::from_bounds(wb.0, wb.1),
            );
            let turns = (wa.1 - wa.0).max(wb.1 - wb.0) / m.t;
            if bx.hi().is_nan() && turns > 7.9 {
                refused += 1;
                continue;
            }
            if bx.hi().is_nan() {
                unheld.push(format!("box poison {case} {wa:?} {wb:?}"));
                continue;
            }
            for h in 0..9 {
                let pick = |w: (f64, f64), r: f64| (w.0 + (w.1 - w.0) * r).clamp(w.0, w.1);
                let (x, y) = match h {
                    0..=3 => (pick(wa, f64::from(h & 1)), pick(wb, f64::from(h >> 1))),
                    _ => (pick(wa, rng.u()), pick(wb, rng.u())),
                };
                let own = length_hi(&c, x, y);
                let t = m.between(m.split(sign * x), m.split(sign * y));
                let ulp = sup * (x.abs() + y.abs() + m.t) * 1e-15 * 4.0 + t * 1e-9;
                worst_box = worst_box
                    .max(t - bx.hi())
                    .max(own - bx.hi())
                    .max(bx.lo() - own);
                if t > bx.hi() + ulp || own > bx.hi() + ulp || bx.lo() > own + ulp {
                    unheld.push(format!(
                        "box {case} {wa:?} {wb:?} at {x} {y}: true {t} own {own} box {bx:?}"
                    ));
                }
            }
        }
    }
    println!(
        "{count} stretches; below {}; unheld {}; f64 zero on a!=b {zero}",
        below.len(),
        unheld.len()
    );
    println!(
        "worst excess f64 {worst_f64:e} iv {worst_iv:e} box {worst_box:e}; loosest {loosest}; refused {refused}"
    );
    for s in below.iter().chain(&unheld).take(12) {
        println!("{s}");
    }
    assert!(below.is_empty() && unheld.is_empty());
}

fn plain() -> PeriodicNurbs3<f64> {
    let net = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)];
    PeriodicNurbs3::new(
        vec![0.0, 0.25, 0.5, 0.75],
        net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        1.0,
    )
    .unwrap()
}

/// A bracket wider than an `i32` counts is refused.
#[test]
fn review_a_bracket_past_i32_turns_is_refused() {
    let c = Curve3::Periodic(Arc::new(plain())).included::<Interval>();
    let wide = Interval::from_bounds(-1.5e9, 1.5e9);
    assert!(length_hi(&c, wide, Interval::from_f64(1.6e9)).hi().is_nan());
}

/// At `Interval` a period with width.
#[test]
fn review_a_period_with_width() {
    let l = plain().fixture_at(|x: f64| {
        if x == 1.0 {
            Interval::from_bounds(x, x.next_up())
        } else {
            Interval::from_f64(x)
        }
    });
    let c = Curve3::Periodic(Arc::new(l));
    println!(
        "{:?}",
        length_hi(&c, Interval::from_f64(0.1), Interval::from_f64(0.2))
    );
}

/// How much `f64` drops where a turn's shift is rounded, past what the seam
/// charge allows: a stretch across a far turn's end.
#[test]
fn review_far_seam_at_f64() {
    let t = 0.7;
    let (mut lost, mut worst, mut zeros) = (0, 0f64, 0);
    let net = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)];
    let l = PeriodicNurbs3::new(
        vec![0.3, 0.45, 0.65, 0.8],
        net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        t,
    )
    .unwrap();
    let (lo, hi) = (l.speed_lower_bound().get(), l.speed_upper_bound().get());
    let c = Curve3::Periodic(Arc::new(l));
    let ci = c.included::<Interval>();
    let mut iv_low = 0;
    for k in 1..200 {
        let s = 0.3 + f64::from(k) * t;
        let mut a = s;
        (0..3).for_each(|_| a = a.next_down());
        let mut b = s;
        (0..3).for_each(|_| b = b.next_up());
        for (a, b) in [(a, b), (a, s), (s, b), (s.next_down(), s), (s, s.next_up())] {
            let f = length_hi(&c, a, b);
            let i = length_hi(&ci, Interval::from_f64(a), Interval::from_f64(b)).hi();
            let least = lo * (b - a);
            if f < least * 0.999 {
                lost += 1;
                worst = worst.max(1.0 - f / least);
            }
            if f == 0.0 {
                zeros += 1;
            }
            if i < least {
                iv_low += 1;
            }
        }
    }
    println!(
        "speeds {lo} {hi}; f64 below least-speed length {lost} of 14995, zeros {zeros}, worst share lost {worst}; interval below {iv_low}"
    );
    assert_eq!(iv_low, 0);
}

/// **The charge between two turns.** On a base knot of 0.9 and a period of
/// `2^53` the base opening ends at `2^53`, 0.9 short of a period, so a
/// stretch of 3 across the turn's end loses 0.9 with no seam charge.
#[test]
fn review_the_seam_between_turns_is_charged() {
    let (u, t) = (0.9, 2f64.powi(53));
    let net = [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)];
    let l = PeriodicNurbs3::new(
        vec![u, t / 4.0, t / 2.0, t * 0.75],
        net.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
        t,
    )
    .unwrap();
    assert_eq!(l.base_span().1, t, "the sum rounds to the period");
    let least = l.speed_lower_bound().get();
    let c = Curve3::Periodic(Arc::new(l));
    let ci = c.included::<Interval>();
    let (a, b) = (t - 1.0, t + 2.0);
    let p = Interval::from_f64;
    let (f, i) = (length_hi(&c, a, b), length_hi(&ci, p(a), p(b)).hi());
    let length = least * (b - a);
    println!("seam: length at least {length:e}, f64 {f:e}, Interval {i:e}");
    assert!(length <= i && length <= f);
}
