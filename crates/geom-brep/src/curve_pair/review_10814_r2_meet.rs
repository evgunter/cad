//! Review probe (PR 10814, reviewer R2, second round): `meet` of two spans of
//! conics in one plane, one an ellipse at least, where the two carriers pass
//! in the band's gap somewhere off the first span. The certified subdivision
//! now reads past a piece that it refuses off the asked arc
//! (`half_angle::certified_subdivision_touching`), so `meet` answers there
//! where it refused. Each answer is held against a reference that shares
//! nothing with the reader: the first span sampled densely, each sample's
//! distance to the second carrier by Newton from a dense seed.
//!
//! Does nothing without `R2_MEET_OUT`. `R2_MEET_N` poses (default 2000),
//! `R2_MEET_SEED`, `R2_EPS` (default 1e-9).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::fmt::Write as _;

use geom::Curve3;
use geom_core::Band;

use super::meet_rows::{circle, ellipse};
use super::{MeetingKind, Span, meet};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[(self.next() % of.len() as u64) as usize]
    }
}

/// An ellipse of the plane `z = 0`: centre, semi-axes, the angle of the first.
#[derive(Clone, Copy, Debug)]
struct Oval {
    c: [f64; 2],
    a: f64,
    b: f64,
    rot: f64,
}

impl Oval {
    fn at(&self, t: f64) -> [f64; 2] {
        let (s, c) = self.rot.sin_cos();
        let (x, y) = (self.a * t.cos(), self.b * t.sin());
        [self.c[0] + c * x - s * y, self.c[1] + s * x + c * y]
    }
    fn tangent(&self, t: f64) -> [f64; 2] {
        let (s, c) = self.rot.sin_cos();
        let (x, y) = (-self.a * t.sin(), self.b * t.cos());
        let n = x.hypot(y);
        [(c * x - s * y) / n, (s * x + c * y) / n]
    }
    /// The nearest point's parameter to `p`, by Newton from the best of `seeds`
    /// samples, and its distance, signed: positive outside.
    fn foot(&self, p: [f64; 2], seeds: usize) -> (f64, f64) {
        let d2 = |t: f64| {
            let q = self.at(t);
            (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)
        };
        let mut best = 0.0;
        for k in 0..seeds {
            let t = TAU * k as f64 / seeds as f64;
            if d2(t) < d2(best) {
                best = t;
            }
        }
        let (s, c) = self.rot.sin_cos();
        let w = [p[0] - self.c[0], p[1] - self.c[1]];
        let local = [c * w[0] + s * w[1], -s * w[0] + c * w[1]];
        let mut t = best;
        for _ in 0..40 {
            // g(t) = (X(t) - p)·X'(t), in the oval's own frame.
            let (x, y) = (self.a * t.cos(), self.b * t.sin());
            let (dx, dy) = (-self.a * t.sin(), self.b * t.cos());
            let g = (x - local[0]) * dx + (y - local[1]) * dy;
            let dg = dx * dx + dy * dy + (x - local[0]) * (-x) + (y - local[1]) * (-y);
            if dg.abs() < 1e-300 {
                break;
            }
            let step = (g / dg).clamp(-0.2, 0.2);
            t -= step;
            if step.abs() < 1e-16 {
                break;
            }
        }
        let inside = (local[0] / self.a).powi(2) + (local[1] / self.b).powi(2) < 1.0;
        let d = d2(t).sqrt();
        (t, if inside { -d } else { d })
    }
    /// The same oval with its parameter the kernel's: the longer semi-axis
    /// first, and a circle from the plane's first axis.
    fn normal(self) -> Self {
        if self.a == self.b {
            Self { rot: 0.0, ..self }
        } else if self.a > self.b {
            self
        } else {
            Self {
                a: self.b,
                b: self.a,
                rot: self.rot + 0.5 * PI,
                ..self
            }
        }
    }
    fn curve(&self) -> Curve3<f64> {
        if self.a == self.b {
            return circle([self.c[0], self.c[1], 0.0], [0.0, 0.0, 1.0], self.a);
        }
        let (s, c) = self.rot.sin_cos();
        ellipse(
            [self.c[0], self.c[1], 0.0],
            [0.0, 0.0, 1.0],
            [c, s, 0.0],
            self.a,
            self.b,
        )
    }
}

/// Whether `t` is in the arc from `t0` to `t1`, further in than `by` radians
/// (out by it, where `by` is negative).
fn within(t: f64, (t0, t1): (f64, f64), by: f64) -> bool {
    let run = (t - t0).rem_euclid(TAU);
    if t1 - t0 >= TAU - 1e-12 {
        return true;
    }
    run > by && run < (t1 - t0) - by
}

struct Pose {
    first: Oval,
    second: Oval,
    span_a: (f64, f64),
    span_b: (f64, f64),
    what: String,
}

/// Two ovals that pass `gap` apart at the first's parameter `tau` (a touch, a
/// near miss or a shallow lens), and a span of the first that leaves that
/// place out, by little or by much.
fn pose(rng: &mut Rng, eps: f64) -> Pose {
    let first = Oval {
        c: [0.3, -0.2],
        a: 0.8 + rng.unit(),
        b: 0.4 + 0.4 * rng.unit(),
        rot: rng.unit() * PI,
    };
    let tau = rng.unit() * TAU;
    let gap = rng.pick(&[3.0, 5.0, 8.0, -3.0, -5.0, 2.0, -2.0, 0.5, 15.0, 30.0]) * eps;
    let p = first.at(tau);
    let t = first.tangent(tau);
    let out = [t[1], -t[0]];
    let inner = rng.unit() < 0.5;
    // The second: its tip on the first's normal at `tau`, outside the first or
    // inside it.
    let round = rng.unit() < 0.4;
    let reach = if inner {
        0.05 + 0.25 * rng.unit()
    } else {
        0.2 + 1.5 * rng.unit()
    };
    let other = if round {
        reach
    } else {
        reach * (0.4 + 1.2 * rng.unit())
    };
    let sign = if inner { -1.0 } else { 1.0 };
    let centre = [
        p[0] + out[0] * sign * (reach + gap),
        p[1] + out[1] * sign * (reach + gap),
    ];
    let second = Oval {
        c: centre,
        a: reach,
        b: other,
        rot: out[1].atan2(out[0]),
    }
    .normal();
    // A span of the first that starts a little or a lot past `tau`, and runs
    // short of coming back to it, by a little or a lot.
    let near = |rng: &mut Rng| {
        let reach = (2.0 * eps).sqrt();
        rng.pick(&[0.3, 1.0, 3.0, 10.0, 30.0, 100.0, 1e3, 1e4]) * reach * (0.5 + rng.unit())
    };
    let (lead, tail) = (near(rng), near(rng));
    let span_a = match rng.next() % 4 {
        0 => (tau + lead, tau + lead + rng.unit() * (TAU - lead - tail)),
        1 => (
            tau + TAU - tail - rng.unit() * (TAU - lead - tail),
            tau + TAU - tail,
        ),
        _ => (tau + lead, tau + TAU - tail),
    };
    let span_b = if rng.unit() < 0.5 {
        (-PI, PI)
    } else {
        let from = rng.unit() * TAU - PI;
        (from, from + 0.2 + rng.unit() * 5.5)
    };
    Pose {
        first,
        second,
        span_a,
        span_b,
        what: format!(
            "gap {:.1}eps {} lead {:.2e} tail {:.2e}",
            gap / eps,
            if inner { "inner" } else { "outer" },
            lead,
            tail
        ),
    }
}

/// What the reference finds on the first span: the clean crossings (the signed
/// distance to the second carrier changes sign between two samples past
/// `clear`, the foot inside the second span), and the least distance of a
/// point of it whose foot is inside the second span, each dip of the samples
/// searched to its bottom.
fn reference(pose: &Pose, eps: f64) -> (Vec<[f64; 2]>, f64) {
    let n = 8_000;
    let (t0, t1) = pose.span_a;
    let clear = 200.0 * eps;
    let at = |t: f64| pose.second.foot(pose.first.at(t), 16);
    let ts: Vec<f64> = (0..=n)
        .map(|k| t0 + (t1 - t0) * f64::from(k) / f64::from(n))
        .collect();
    let read: Vec<(f64, f64)> = ts.iter().map(|&t| at(t)).collect();
    let mut crossings = Vec::new();
    let mut least = f64::INFINITY;
    for (k, &(tb, d)) in read.iter().enumerate() {
        if within(tb, pose.span_b, 1e-4) {
            least = least.min(d.abs());
        }
        // A dip: searched between its neighbours.
        if k > 0
            && k + 1 < read.len()
            && d.abs() <= read[k - 1].1.abs()
            && d.abs() <= read[k + 1].1.abs()
        {
            let (mut lo, mut hi) = (ts[k - 1], ts[k + 1]);
            for _ in 0..80 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if at(m1).1.abs() < at(m2).1.abs() {
                    hi = m2;
                } else {
                    lo = m1;
                }
            }
            let (tb, d) = at(0.5 * (lo + hi));
            if within(tb, pose.span_b, 1e-4) {
                least = least.min(d.abs());
            }
        }
    }
    // The last sample past `clear`, with its sign.
    let mut last: Option<(usize, f64)> = None;
    for (k, &(_, d)) in read.iter().enumerate() {
        if d.abs() <= clear {
            continue;
        }
        if let Some((from, was)) = last
            && was * d < 0.0
        {
            let (mut lo, mut hi) = (ts[from], ts[k]);
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if at(mid).1 * was > 0.0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let mid = 0.5 * (lo + hi);
            let (tb, _) = at(mid);
            // Clean: well inside both spans, and steep (few samples wide).
            if k - from < 50 && within(tb, pose.span_b, 1e-3) && within(mid, pose.span_a, 1e-3) {
                crossings.push(pose.first.at(mid));
            }
        }
        last = Some((k, d));
    }
    (crossings, least)
}

#[test]
fn review_10814_r2_meet_past_a_refused_piece() {
    let Ok(out_path) = std::env::var("R2_MEET_OUT") else {
        return;
    };
    let num = |name: &str, default: f64| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(default)
    };
    let eps = num("R2_EPS", 1e-9);
    let count = num("R2_MEET_N", 2000.0) as usize;
    let mut rng = Rng(num("R2_MEET_SEED", 7.0) as u64 * 0x9e37_79b9 + 0x1234_5678_9abc);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut out = String::new();
    for case in 0..count {
        let pose = pose(&mut rng, eps);
        let (ca, cb) = (pose.first.curve(), pose.second.curve());
        let whole = |s: (f64, f64)| s.1 - s.0 >= TAU - 1e-12;
        let span = |c, s: (f64, f64)| {
            let span = Span::new(c, s);
            if whole(s) { span.endless() } else { span }
        };
        let (sa, sb) = (span(&ca, pose.span_a), span(&cb, pose.span_b));
        let mut found: Option<(Vec<[f64; 2]>, f64)> = None;
        for (order, read) in [("ab", meet(&sa, &sb, band)), ("ba", meet(&sb, &sa, band))] {
            let (said, points, open) = match &read {
                Ok(met) => (
                    "Ok",
                    &met.points,
                    met.undecided.is_some() || met.shared.is_some(),
                ),
                Err(refused) => ("Err", &refused.found, true),
            };
            let kinds: String = points
                .iter()
                .map(|m| match m.kind {
                    MeetingKind::Touch { .. } => 'T',
                    MeetingKind::Crossing => 'X',
                    MeetingKind::Along => 'A',
                    MeetingKind::AtEnd => 'E',
                    MeetingKind::Undecided => 'U',
                })
                .collect();
            let mut flags = String::new();
            if said == "Ok" {
                let (crossings, least) = found.get_or_insert_with(|| reference(&pose, eps)).clone();
                let near = |p: [f64; 2], by: f64| {
                    points.iter().any(|m| {
                        let q = m.point;
                        (q.x - p[0]).hypot(q.y - p[1]) < by
                    })
                };
                // A clean crossing of the reference that the list does not
                // hold.
                for c in &crossings {
                    if !near(*c, 1e3 * eps) {
                        write!(flags, " MISSED-CROSSING@{:.9},{:.9}", c[0], c[1]).unwrap();
                    }
                }
                // A listed meeting that is no point of both curves.
                for m in points {
                    let p = [m.point.x, m.point.y];
                    let (da, db) = (pose.first.foot(p, 256).1, pose.second.foot(p, 256).1);
                    if da.abs() > 30.0 * eps || db.abs() > 30.0 * eps {
                        write!(
                            flags,
                            " BOGUS@{:.9},{:.9}:{:.1e},{:.1e}",
                            p[0], p[1], da, db
                        )
                        .unwrap();
                    }
                }
                // The spans come within the zero of each other and the list
                // is empty and says that it is whole.
                if points.is_empty() && !open && least < 0.5 * eps {
                    write!(flags, " MISSED-NEAR:{:.2}eps", least / eps).unwrap();
                }
                if points.is_empty() && !open && least >= 0.5 * eps && least < 10.0 * eps {
                    write!(flags, " silent-in-band:{:.2}eps", least / eps).unwrap();
                }
                write!(flags, " ref={}x,{:.1e}", crossings.len(), least / eps).unwrap();
            }
            writeln!(
                out,
                "{case} {order} {said}:{kinds}:{open}{flags} | {}",
                pose.what
            )
            .unwrap();
        }
    }
    std::fs::write(out_path, out).unwrap();
}
