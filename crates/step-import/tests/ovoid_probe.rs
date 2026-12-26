//! **What a body with an exact rational NURBS wall of revolution does
//! today** (`work/splinewall/measure-what-an-exact-nurbs-wall-of-revolution-does-today.md`).
//! Probe branch only: it asserts nothing about the kernel and merges
//! nowhere.
//!
//! One cell runs per process, so that each has its own time limit:
//!
//! ```text
//! OVOID_BODY=egg OVOID_TURN=full4 OVOID_STAGE=import \
//!   timeout 90 <the ovoid test binary> --exact cell --nocapture
//! ```
//!
//! `ovoid-grid.sh` beside this file runs many. Bodies: `sphere`,
//! `spheroid` (one cubic semicircle meridian), `sphere2`, `spheroid2`
//! (the designer's two quadratic quarters), `egg` (poles), `vase` (none).
//! Turns: `quarter`; the full turn as `full4` (four quarter arcs, one wall
//! each), `full2` (two cubic semicircles), `full1q` (one wall, a
//! single-span quintic), `full1c` (one wall, a two-span quartic C¹ at its
//! inner knot and across its seam).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines,
    clippy::print_stderr,
    clippy::float_cmp,
    dead_code,
    unreachable_pub
)]

use core::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::time::Instant;

use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use topo::AtRestBody;

#[path = "common/step_text.rs"]
mod step_text;
use step_text::{Text, refs};

/// A rational plane curve: `(x, y)` control points with weights.
#[derive(Clone, Debug)]
pub struct Curve {
    pub degree: usize,
    /// The clamped knots, repeated.
    pub knots: Vec<f64>,
    pub pts: Vec<(f64, f64)>,
    pub w: Vec<f64>,
}

impl Curve {
    fn bezier(pts: Vec<(f64, f64)>, w: Vec<f64>) -> Self {
        let n = pts.len();
        Self {
            degree: n - 1,
            knots: [vec![0.0; n], vec![1.0; n]].concat(),
            pts,
            w,
        }
    }
    /// The point and its first derivative, by de Boor on the homogeneous
    /// net, written apart from the kernel's own evaluator.
    pub fn at(&self, t: f64) -> ((f64, f64), (f64, f64)) {
        let p = self.degree;
        let n = self.pts.len();
        let span = (p..n)
            .rev()
            .find(|&k| self.knots[k] <= t && self.knots[k] < self.knots[k + 1])
            .unwrap();
        let hom: Vec<[f64; 3]> = (0..n)
            .map(|i| {
                let ((x, y), w) = (self.pts[i], self.w[i]);
                [x * w, y * w, w]
            })
            .collect();
        let boor = |c: &[[f64; 3]], p: usize, u: &[f64], span: usize| {
            let mut d: Vec<[f64; 3]> = (0..=p).map(|j| c[j + span - p]).collect();
            for r in 1..=p {
                for j in (r..=p).rev() {
                    let i = j + span - p;
                    let a = (t - u[i]) / (u[i + p + 1 - r] - u[i]);
                    for k in 0..3 {
                        d[j][k] = (1.0 - a) * d[j - 1][k] + a * d[j][k];
                    }
                }
            }
            d[p]
        };
        let c = boor(&hom, p, &self.knots, span);
        let der: Vec<[f64; 3]> = (0..n - 1)
            .map(|i| {
                let h = self.knots[i + p + 1] - self.knots[i + 1];
                core::array::from_fn(|k| {
                    if h == 0.0 {
                        0.0
                    } else {
                        p as f64 * (hom[i + 1][k] - hom[i][k]) / h
                    }
                })
            })
            .collect();
        let d = boor(&der, p - 1, &self.knots[1..self.knots.len() - 1], span - 1);
        let (x, y) = (c[0] / c[2], c[1] / c[2]);
        ((x, y), ((d[0] - x * d[2]) / c[2], (d[1] - y * d[2]) / c[2]))
    }
}

/// A quarter arc of the unit circle from the angle `q` quarters.
fn quarter(q: usize) -> Curve {
    let c = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let (a, b) = (c[q % 4], c[(q + 1) % 4]);
    Curve::bezier(
        vec![a, (a.0 + b.0, a.1 + b.1), b],
        vec![1.0, FRAC_1_SQRT_2, 1.0],
    )
}

/// The cubic semicircle from the angle `h` halves: weights 1, ⅓, ⅓, 1.
fn half(h: usize) -> Curve {
    let s = if h % 2 == 0 { 1.0 } else { -1.0 };
    let w = 1.0 / 3.0;
    Curve::bezier(
        vec![(s, 0.0), (s, 2.0 * s), (-s, 2.0 * s), (-s, 0.0)],
        vec![1.0, w, w, 1.0],
    )
}

/// The whole circle on one quintic span: `x + iy = z²`, `w = |z|²` with
/// `z = (1 − 2t) + 2i t(1 − t)`, raised once so that every weight is
/// positive.
fn whole_quintic() -> Curve {
    // The quartic's Bernstein coefficients of x, y, w.
    let q = |t: f64| {
        let (a, b) = (1.0 - 2.0 * t, 2.0 * t * (1.0 - t));
        [a * a - b * b, 2.0 * a * b, a * a + b * b]
    };
    let quartic = bernstein(4, &q);
    Curve::of_hom(&raised(&quartic))
}

/// The whole circle on two quartic spans meeting C¹ in homogeneous
/// coordinates, at the inner knot and across the seam: each half the
/// quadratic semicircle times `1 + 2t − 2t²`, whose derivative cancels
/// the weight's at both ends.
fn whole_c1() -> Curve {
    let h = |s: f64| {
        bernstein(4, &move |t: f64| {
            let g = 1.0 + 2.0 * t * (1.0 - t);
            let (a, b) = (1.0 - t, t);
            [s * g * (a * a - b * b), s * g * 2.0 * a * b, g * (a * a + b * b)]
        })
    };
    let (a, b) = (h(1.0), h(-1.0));
    // The joint's control point is the mean of its neighbours, so a triple
    // knot (C¹) holds it.
    for k in 0..3 {
        let mean = 0.5 * (a[3][k] + b[1][k]);
        assert!((a[4][k] - mean).abs() < 1e-14, "the joint is C¹");
        assert!(
            (a[0][k] - 0.5 * (a[1][k] + b[3][k])).abs() < 1e-14,
            "so is the seam"
        );
    }
    let hom: Vec<[f64; 3]> = a[..4].iter().chain(&b[1..]).copied().collect();
    let mut c = Curve::of_hom(&hom);
    c.degree = 4;
    c.knots = [vec![0.0; 5], vec![0.5; 3], vec![1.0; 5]].concat();
    c
}

/// The product of two polynomials in Bernstein form, a homogeneous curve's
/// and a factor's.
fn times(a: &[[f64; 3]], b: &[f64]) -> Vec<[f64; 3]> {
    let binom = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut r = vec![[0.0; 3]; m + n + 1];
    for i in 0..=m {
        for j in 0..=n {
            for k in 0..3 {
                r[i + j][k] += binom(m, i) * binom(n, j) / binom(m + n, i + j) * a[i][k] * b[j];
            }
        }
    }
    r
}

/// `n` equal spans over `deg` degrees on one chart, each the quadratic arc
/// times `factors(c)[span]`, meeting C¹ in homogeneous coordinates at each
/// inner knot, whose multiplicity is one under the degree.
fn spanned(deg: usize, n: usize, factors: &dyn Fn(f64) -> Vec<Vec<f64>>) -> Curve {
    // cos and sin of a whole number of eighths of a degree, exact on the axes.
    let cs = |e: usize| {
        let e = e % 2880;
        let (q, r) = (e / 720, e % 720);
        let a = r as f64 / 2880.0 * TAU;
        let (c, s) = if r == 0 { (1.0, 0.0) } else { (a.cos(), a.sin()) };
        [(c, s), (-s, c), (-c, -s), (s, -c)][q]
    };
    let step = deg * 8 / n;
    let c = (step as f64 / 2.0 / 2880.0 * TAU).cos();
    let mut hom: Vec<[f64; 3]> = Vec::new();
    for (k, g) in factors(c).iter().enumerate() {
        let (a, b, z) = (cs(k * step), cs(k * step + step / 2), cs((k + 1) * step));
        let h = times(&[[a.0, a.1, 1.0], [b.0, b.1, c], [z.0, z.1, 1.0]], g);
        if let Some(end) = hom.pop() {
            for i in 0..3 {
                let mean = 0.5 * (hom.last().unwrap()[i] + h[1][i]);
                assert!((end[i] - h[0][i]).abs() < 1e-14 && (end[i] - mean).abs() < 1e-14, "C¹");
            }
            hom.extend(&h[1..]);
        } else {
            hom = h;
        }
    }
    let degree = 2 + factors(c)[0].len() - 1;
    let mut out = Curve::of_hom(&hom);
    out.degree = degree;
    out.knots = vec![0.0; degree + 1];
    for k in 1..n {
        out.knots.extend(vec![k as f64 / n as f64; degree - 1]);
    }
    out.knots.extend(vec![1.0; degree + 1]);
    out.ended(deg)
}

/// Degree 4: the factor `1 + 2(1 − c)·t(1 − t)` on every span.
fn quartic_spans(deg: usize, n: usize) -> Curve {
    spanned(deg, n, &|c| vec![vec![1.0, 2.0 - c, 1.0]; n])
}

/// Degree 3: linear factors, each span's fixed by the one before, the free
/// slope scanned for the least ratio of weights.
fn cubic_spans(deg: usize, n: usize) -> Curve {
    spanned(deg, n, &|c| {
        let mut best = (f64::MAX, Vec::new());
        for i in 0..=4000 {
            let g = -0.999 + 1.999 * f64::from(i) / 4000.0;
            let mut e = vec![vec![1.0, 1.0 + g]];
            for _ in 1..n {
                let l = e.last().unwrap();
                let slope = (l[1] - l[0]) + 4.0 * (1.0 - c) * l[1];
                e.push(vec![l[1], l[1] + slope]);
            }
            let w: Vec<f64> = e
                .iter()
                .flat_map(|e| times(&[[1.0; 3], [c; 3], [1.0; 3]], e))
                .map(|p| p[2])
                .collect();
            let (lo, hi) = w.iter().fold((f64::MAX, 0.0f64), |(a, b), &w| (a.min(w), b.max(w)));
            if lo > 0.0 && hi / lo < best.0 {
                best = (hi / lo, e);
            }
        }
        best.1
    })
}

/// Each span of a chart whose inner knots are one under the degree, as its
/// own chart: the joint is the mean of its neighbours again.
fn split_at_joints(c: &Curve) -> Vec<Curve> {
    let p = c.degree;
    let n = (c.pts.len() - 2) / (p - 1);
    let mut full = c.clone();
    for k in 1..n {
        full = full.inserted(k as f64 / n as f64);
    }
    (0..n)
        .map(|k| {
            let at = k * p..=(k + 1) * p;
            Curve::bezier(full.pts[at.clone()].to_vec(), full.w[at].to_vec())
        })
        .collect()
}

/// The one-span quintic circle with `k` equally spaced single knots.
fn quintic_knots(k: usize) -> Curve {
    let mut c = whole_quintic();
    for i in 1..=k {
        c = c.inserted(i as f64 / (k + 1) as f64);
    }
    c.ended(360)
}

/// That circle's first 270°: cut where it reaches (0, −1), `k` knots.
fn quintic_270(k: usize) -> Curve {
    let q = whole_quintic();
    let (mut a, mut b) = (0.5, 1.0 - 1e-15);
    for _ in 0..80 {
        let t = 0.5 * (a + b);
        // Past (−1, 0) the abscissa rises, through 0 at 270°.
        if q.at(t).0.0 < 0.0 { a = t } else { b = t }
    }
    let mut c = q;
    for _ in 0..5 {
        c = c.inserted(a);
    }
    c.pts.truncate(6);
    c.w.truncate(6);
    c.knots = [vec![0.0; 6], vec![1.0; 6]].concat();
    for i in 1..=k {
        c = c.inserted(i as f64 / (k + 1) as f64);
    }
    c.ended(270)
}

/// The Bernstein coefficients of a polynomial of degree `n`, by solving at
/// `n + 1` points.
fn bernstein(n: usize, f: &dyn Fn(f64) -> [f64; 3]) -> Vec<[f64; 3]> {
    let binom = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
    let mut m: Vec<Vec<f64>> = (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let mut r: Vec<f64> = (0..=n)
                .map(|k| binom(n, k) * t.powi(k as i32) * (1.0 - t).powi((n - k) as i32))
                .collect();
            r.extend(f(t));
            r
        })
        .collect();
    for c in 0..=n {
        let p = (c..=n)
            .max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))
            .unwrap();
        m.swap(c, p);
        for r in 0..=n {
            if r != c {
                let k = m[r][c] / m[c][c];
                for j in c..n + 4 {
                    let v = m[c][j];
                    m[r][j] -= k * v;
                }
            }
        }
    }
    // These charts' coefficients are all multiples of 1/120.
    (0..=n)
        .map(|r| {
            core::array::from_fn(|k| {
                let v = m[r][n + 1 + k] / m[r][r];
                (v * 120.0).round() / 120.0
            })
        })
        .collect()
}

fn raised(c: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let n = c.len();
    (0..=n)
        .map(|i| {
            let a = i as f64 / n as f64;
            core::array::from_fn(|k| {
                let lo = if i > 0 { a * c[i - 1][k] } else { 0.0 };
                let hi = if i < n { (1.0 - a) * c[i][k] } else { 0.0 };
                lo + hi
            })
        })
        .collect()
}

impl Curve {
    fn of_hom(h: &[[f64; 3]]) -> Self {
        Self::bezier(
            h.iter().map(|p| (p[0] / p[2], p[1] / p[2])).collect(),
            h.iter().map(|p| p[2]).collect(),
        )
    }

    /// The same curve with the knot `t` inserted once (Boehm).
    fn inserted(&self, t: f64) -> Self {
        let p = self.degree;
        let k = self.knots.iter().rposition(|&u| u <= t).unwrap();
        let hom = |i: usize| [self.pts[i].0 * self.w[i], self.pts[i].1 * self.w[i], self.w[i]];
        let h: Vec<[f64; 3]> = (0..=self.pts.len())
            .map(|i| {
                if i + p <= k {
                    hom(i)
                } else if i > k {
                    hom(i - 1)
                } else {
                    let a = (t - self.knots[i]) / (self.knots[i + p] - self.knots[i]);
                    let (lo, hi) = (hom(i - 1), hom(i));
                    core::array::from_fn(|c| (1.0 - a) * lo[c] + a * hi[c])
                }
            })
            .collect();
        let mut knots = self.knots.clone();
        knots.insert(k + 1, t);
        Self { degree: p, knots, ..Self::of_hom(&h) }
    }

    /// The chart with its two ends the stored points the turn has there: a
    /// full turn's last is its first, bit for bit.
    fn ended(mut self, deg: usize) -> Self {
        let end = if deg == 360 { (1.0, 0.0) } else { (0.0, -1.0) };
        for (at, p) in [(0, (1.0, 0.0)), (self.pts.len() - 1, end)] {
            let q = self.pts[at];
            assert!((q.0 - p.0).hypot(q.1 - p.1) < 1e-14, "{q:?} is not {p:?}");
            self.pts[at] = p;
        }
        self
    }
}

/// How a turn is built: its walls' arcs in order, and whether it closes.
pub fn turn(name: &str) -> (Vec<Curve>, bool) {
    match name {
        "quarter" => (vec![quarter(0)], false),
        "full4" => ((0..4).map(quarter).collect(), true),
        "full2" => ((0..2).map(half).collect(), true),
        "full1q" => (vec![whole_quintic()], true),
        "full1c" => (vec![whole_c1()], true),
        // `q4n4`'s own four spans, a wall each, and `c3n4`'s: the same nets
        // as one wall holds, so what differs is that it is one.
        "full4q4" => (split_at_joints(&quartic_spans(360, 4)), true),
        "full4c3" => (split_at_joints(&cubic_spans(360, 4)), true),
        // One wall over a whole turn, or over 270°.
        "q4n4" => (vec![quartic_spans(360, 4)], true),
        "q4n3" => (vec![quartic_spans(360, 3)], true),
        "c3n4" => (vec![cubic_spans(360, 4)], true),
        "q5k3" => (vec![quintic_knots(3)], true),
        "q5k7" => (vec![quintic_knots(7)], true),
        "w270q4" => (vec![quartic_spans(270, 3)], false),
        "w270c3" => (vec![cubic_spans(270, 3)], false),
        "w270q5" => (vec![quintic_270(0)], false),
        "w270q5k3" => (vec![quintic_270(3)], false),
        _ => panic!("no turn {name}"),
    }
}

/// The angle a turn sweeps, as a share of the whole.
pub fn share_of(name: &str) -> f64 {
    match name {
        "quarter" => 0.25,
        _ if name.starts_with("w270") => 0.75,
        _ => 1.0,
    }
}

/// A body's meridian as `(r, z)`, from its south end to its north.
pub fn meridian(name: &str) -> Curve {
    let w = 1.0 / 3.0;
    let third = |a: f64| {
        Curve::bezier(
            vec![(0.0, -a), (2.0, -a), (2.0, a), (0.0, a)],
            vec![1.0, w, w, 1.0],
        )
    };
    let two = |a: f64| Curve {
        degree: 2,
        knots: vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        pts: vec![(0.0, -a), (1.0, -a), (1.0, 0.0), (1.0, a), (0.0, a)],
        w: vec![1.0, FRAC_1_SQRT_2, 1.0, FRAC_1_SQRT_2, 1.0],
    };
    let spline = |pts: Vec<(f64, f64)>| Curve {
        degree: 3,
        knots: vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        pts,
        w: vec![1.0, 1.1, 0.9, 1.05, 1.0],
    };
    match name {
        "sphere" => third(1.0),
        "spheroid" => third(1.6),
        "sphere2" => two(1.0),
        "spheroid2" => two(1.6),
        // Horizontal at both poles, so the egg is smooth there.
        "egg" => spline(vec![
            (0.0, -1.0),
            (0.95, -1.0),
            (1.0, 0.35),
            (0.5, 1.3),
            (0.0, 1.3),
        ]),
        // The same polygons with no weight along the meridian: a wall whose
        // weights vary along the turn alone.
        "eggp" => Curve { w: vec![1.0; 5], ..meridian("egg") },
        "vasep" => Curve { w: vec![1.0; 5], ..meridian("vase") },
        "vase" => spline(vec![
            (0.6, -1.0),
            (0.95, -0.4),
            (0.95, 0.3),
            (0.6, 0.8),
            (0.5, 1.0),
        ]),
        _ => panic!("no body {name}"),
    }
}

/// The volume the whole turn encloses, `π∫r²dz`, by Gauss–Legendre on 400
/// panels a knot span, with no kernel code.
pub fn volume(m: &Curve) -> f64 {
    let (x, w) = (
        [0.0, 0.538_469_310_105_683, 0.906_179_845_938_664],
        [
            0.568_888_888_888_888_9,
            0.478_628_670_499_366_5,
            0.236_926_885_056_189_1,
        ],
    );
    let panels = 800;
    let mut v = 0.0;
    for i in 0..panels {
        let (a, h) = (i as f64 / panels as f64, 0.5 / panels as f64);
        for k in 0..3 {
            for s in if k == 0 { vec![0.0] } else { vec![-1.0, 1.0] } {
                let ((r, _), (_, dz)) = m.at(a + h + s * h * x[k]);
                v += w[k] * h * r * r * dz;
            }
        }
    }
    PI * v
}

/// The wall's control net over one arc: `(points, weights)`, `u` round the
/// axis and `v` up the meridian, listed by `u`.
pub fn net(arc: &Curve, m: &Curve) -> (Vec<[f64; 3]>, Vec<f64>) {
    let (mut p, mut w) = (Vec::new(), Vec::new());
    for (&(x, y), &wa) in arc.pts.iter().zip(&arc.w) {
        for (&(r, z), &wm) in m.pts.iter().zip(&m.w) {
            p.push([r * x, r * y, z]);
            w.push(wa * wm);
        }
    }
    (p, w)
}

/// Every chart and meridian is what it says: the arcs lie on the unit
/// circle and run once round it, and a net's rational point is its
/// meridian's turned.
#[test]
fn the_charts_are_exact() {
    for t in [
        "quarter", "full4", "full2", "full1q", "full1c", "q4n4", "q4n3", "c3n4", "q5k3", "q5k7", "full4q4", "full4c3",
        "w270q4", "w270c3", "w270q5", "w270q5k3",
    ] {
        let (arcs, closed) = turn(t);
        let (first, last) = (arcs[0].pts[0], *arcs.last().unwrap().pts.last().unwrap());
        assert!(!closed || first == last, "{t}: it closes on the stored point");
        let mut swept = 0.0;
        let (mut speed_lo, mut speed_hi) = (f64::MAX, 0.0f64);
        for a in &arcs {
            assert!(a.w.iter().all(|&w| w > 0.0), "{t}: positive weights");
            let mut last: Option<f64> = None;
            for i in 0..=4000 {
                let ((x, y), (dx, dy)) = a.at((i as f64 / 4000.0).min(1.0 - 1e-15));
                assert!((x.hypot(y) - 1.0).abs() < 1e-14, "{t}: on the circle");
                let s = x * dy - y * dx;
                assert!(s > 0.0, "{t}: it runs one way");
                speed_lo = speed_lo.min(s);
                speed_hi = speed_hi.max(s);
                let th = y.atan2(x);
                if let Some(l) = last {
                    swept += (th - l).rem_euclid(TAU);
                }
                last = Some(th);
            }
        }
        let want = share_of(t) * TAU;
        assert!((swept - want).abs() < 1e-9, "{t}: swept {swept}");
        let lo = arcs.iter().flat_map(|a| a.w.clone()).fold(f64::MAX, f64::min);
        eprintln!(
            "{t}: {} wall(s), degree {}, {} control columns, least weight {lo:.4}, speed {:.3}..{:.3}, {:?}",
            arcs.len(), arcs[0].degree, arcs.iter().map(|a| a.pts.len()).sum::<usize>(),
            speed_lo, speed_hi, arcs[0],
        );
    }
    for b in ["sphere", "spheroid", "egg", "vase"] {
        let m = meridian(b);
        eprintln!("{b}: V = {:.12}", volume(&m));
        for i in 0..=1000 {
            let ((r, z), (dr, dz)) = m.at((i as f64 / 1000.0).min(1.0 - 1e-15));
            assert!(r > -1e-15, "{b}: right of the axis");
            assert!(dr.hypot(dz) > 0.1, "{b}: regular");
            let a = match b {
                "sphere" => 1.0,
                "spheroid" => 1.6,
                _ => continue,
            };
            assert!((r.hypot(z / a) - 1.0).abs() < 4e-15);
        }
    }
    assert!((volume(&meridian("spheroid")) - 4.0 / 3.0 * PI * 1.6).abs() < 1e-11);
    assert!((volume(&meridian("spheroid2")) - 4.0 / 3.0 * PI * 1.6).abs() < 1e-11);
}

/// Millimetres in the file per unit of the model, so a unit is
/// `OVOID_SCALE` metres (1 by default).
fn scale() -> f64 {
    std::env::var("OVOID_SCALE").map_or(1.0, |s| s.parse().unwrap())
}

/// The body as a STEP file: a wall per arc, planes for the wedge's sides
/// and for the vase's ends.
pub fn step(body: &str, turn_name: &str) -> String {
    let mm = 1000.0 * scale();
    let m = meridian(body);
    let (arcs, closed) = turn(turn_name);
    let poles = m.pts[0].0 == 0.0;
    let mut t = Text::default();
    let list = |v: &[f64]| {
        let v: Vec<String> = v.iter().map(|x| format!("{x:?}")).collect();
        v.join(",")
    };
    // Distinct knots and multiplicities.
    let runs = |k: &[f64]| {
        let (mut v, mut n): (Vec<f64>, Vec<usize>) = (vec![], vec![]);
        for &x in k {
            if v.last() == Some(&x) {
                *n.last_mut().unwrap() += 1;
            } else {
                v.push(x);
                n.push(1);
            }
        }
        let n: Vec<String> = n.iter().map(ToString::to_string).collect();
        format!("({})", n.join(",")) + "|" + &format!("({})", list(&v))
    };
    let runs = |k: &[f64]| {
        let s = runs(k);
        let (a, b) = s.split_once('|').unwrap();
        (a.to_owned(), b.to_owned())
    };
    let (mm_v, mk_v) = runs(&m.knots);
    // The stations round the axis: each arc's start, and the last one's
    // end on an open turn.
    let mut stations: Vec<(f64, f64)> = arcs.iter().map(|a| a.pts[0]).collect();
    if !closed {
        stations.push(*arcs.last().unwrap().pts.last().unwrap());
    }
    let ends = [m.pts[0], *m.pts.last().unwrap()];
    let place = |(x, y): (f64, f64), (r, z): (f64, f64)| [mm * r * x, mm * r * y, mm * z];
    // Vertices: a pole once, else one per station.
    let verts: Vec<[usize; 2]> = {
        let pole = poles.then(|| ends.map(|e| t.vertex(place((1.0, 0.0), e))));
        stations
            .iter()
            .map(|&s| pole.unwrap_or_else(|| ends.map(|e| t.vertex(place(s, e)))))
            .collect()
    };
    let meridians: Vec<usize> = stations
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let ps: Vec<usize> = m.pts.iter().map(|&p| t.point(place(s, p))).collect();
            let c = t.add(format!(
                "( BOUNDED_CURVE() B_SPLINE_CURVE({},({}),.UNSPECIFIED.,.F.,.F.) \
                 B_SPLINE_CURVE_WITH_KNOTS({mm_v},{mk_v},.UNSPECIFIED.) CURVE() \
                 GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE(({})) \
                 REPRESENTATION_ITEM('') )",
                m.degree,
                refs(&ps),
                list(&m.w)
            ));
            t.edge(verts[i][0], verts[i][1], c)
        })
        .collect();
    let next = |i: usize| if closed { (i + 1) % stations.len() } else { i + 1 };
    let mut rims = [Vec::new(), Vec::new()];
    if !poles {
        for (e, rim) in rims.iter_mut().enumerate() {
            for i in 0..arcs.len() {
                let c = t.circle(
                    [0.0, 0.0, mm * ends[e].1],
                    [0.0, 0.0, 1.0],
                    [stations[i].0, stations[i].1, 0.0],
                    mm * ends[e].0,
                );
                rim.push(t.edge(verts[i][e], verts[next(i)][e], c));
            }
        }
    }
    let mut faces = Vec::new();
    for (i, arc) in arcs.iter().enumerate() {
        let (p, w) = net(arc, &m);
        let ids: Vec<usize> = p.iter().map(|q| t.point(q.map(|c| c * mm))).collect();
        let rows = |f: &dyn Fn(usize) -> String| {
            let n = m.pts.len();
            let r: Vec<String> = (0..arc.pts.len())
                .map(|j| {
                    let c: Vec<String> = (j * n..(j + 1) * n).map(f).collect();
                    format!("({})", c.join(","))
                })
                .collect();
            r.join(",")
        };
        let (um, uk) = runs(&arc.knots);
        let s = t.add(format!(
            "( BOUNDED_SURFACE() B_SPLINE_SURFACE({},{},({}),.UNSPECIFIED.,.F.,.F.,.F.) \
             B_SPLINE_SURFACE_WITH_KNOTS({um},{mm_v},{uk},{mk_v},.UNSPECIFIED.) \
             GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_SURFACE(({})) \
             REPRESENTATION_ITEM('') SURFACE() )",
            arc.degree,
            m.degree,
            rows(&|k| format!("#{}", ids[k])),
            rows(&|k| format!("{:?}", w[k]))
        ));
        let mut uses = Vec::new();
        if !poles {
            uses.push((rims[0][i], true));
        }
        uses.push((meridians[next(i)], true));
        if !poles {
            uses.push((rims[1][i], false));
        }
        uses.push((meridians[i], false));
        faces.push(t.face(s, &uses));
    }
    let n = stations.len();
    let mut spokes = [vec![0; n], vec![0; n]];
    if !closed {
        let axis_ends = if poles {
            verts[0]
        } else {
            ends.map(|e| t.vertex([0.0, 0.0, mm * e.1]))
        };
        let l = t.line([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let axis = t.edge(axis_ends[0], axis_ends[1], l);
        if !poles {
            for e in 0..2 {
                for i in 0..n {
                    let l = t.line([0.0, 0.0, mm * ends[e].1], [stations[i].0, stations[i].1, 0.0]);
                    spokes[e][i] = t.edge(axis_ends[e], verts[i][e], l);
                }
            }
        }
        // The two sides: at the first station the outward normal runs back
        // round the axis, at the last on round it.
        for (i, s) in [(0, -1.0), (n - 1, 1.0)] {
            let (x, y) = stations[i];
            let f = t.frame([0.0; 3], [-s * y, s * x, 0.0], [x, y, 0.0]);
            let p = t.add(format!("PLANE('',#{f})"));
            let mut uses = vec![(meridians[i], true)];
            if !poles {
                uses.push((spokes[1][i], false));
            }
            uses.push((axis, false));
            if !poles {
                uses.push((spokes[0][i], true));
            }
            if s > 0.0 {
                uses.reverse();
                for u in &mut uses {
                    u.1 = !u.1;
                }
            }
            faces.push(t.face(p, &uses));
        }
    }
    if !poles {
        for (e, up) in [(0, -1.0), (1, 1.0)] {
            let f = t.frame([0.0, 0.0, mm * ends[e].1], [0.0, 0.0, up], [1.0, 0.0, 0.0]);
            let p = t.add(format!("PLANE('',#{f})"));
            let mut uses: Vec<(usize, bool)> = rims[e].iter().map(|&r| (r, true)).collect();
            if !closed {
                uses.push((spokes[e][n - 1], false));
                uses.insert(0, (spokes[e][0], true));
            }
            if e == 0 {
                uses.reverse();
                for u in &mut uses {
                    u.1 = !u.1;
                }
            }
            faces.push(t.face(p, &uses));
        }
    }
    t.solid(&faces, "1.E-06")
}

fn describe(body: &topo::Body<f64>) {
    let kinds: Vec<String> = body
        .faces()
        .map(|(fk, _)| match body.face_surface(fk) {
            Ok(geom::Surface::Nurbs(n)) => format!(
                "Nurbs{:?}deg({},{})",
                n.control_counts(),
                n.knot_values_u().degree(),
                n.knot_values_v().degree()
            ),
            Ok(s) => format!("{:?}", s.kind()),
            Err(e) => format!("{e:?}"),
        })
        .collect();
    eprintln!(
        "  {} vertices, {} edges, {} faces: {}",
        body.vertices().count(),
        body.edges().count(),
        kinds.len(),
        kinds.join(" ")
    );
    if std::env::var("OVOID_EDGES").is_ok() {
        for (k, e) in body.edges() {
            let d = body
                .edge(k)
                .and_then(topo::EdgeView::certified)
                .map(|c| format!("{:?}", c.restated_spec().description));
            eprintln!("  edge {k:?} {:?}: {}", e, clip(&format!("{d:?}")));
        }
    }
}

pub fn clip(s: &str) -> String {
    let n = std::env::var("OVOID_CLIP").map_or(700, |s| s.parse().unwrap());
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n).collect::<String>())
    } else {
        s.to_owned()
    }
}

struct Clock(Instant);
impl Clock {
    fn start() -> Self {
        Self(Instant::now())
    }
    fn said(&self) -> String {
        format!("[{:.2} s]", self.0.elapsed().as_secs_f64())
    }
}

fn vol(what: &str, body: &AtRestBody<f64>, want: Option<f64>) {
    let c = Clock::start();
    match body.measure(topo::test_support::pinned_resolution::<f64>(Tol::witness())) {
        Ok(m) => {
            let (v, pad) = (m.enclosure.volume, m.enclosure.volume_pad);
            let verdict = want.map_or(String::new(), |w| {
                let off = (v - w).abs();
                format!(
                    ", want {w:.12}, off {off:.2e}: {}",
                    if off <= pad + 1e-12 { "HOLDS" } else { "WRONG" }
                )
            });
            eprintln!(
                "{what}: V = {v:.12} ± {pad:.2e}, stop {:?}{verdict} {}",
                m.stop,
                c.said()
            );
        }
        Err(e) => eprintln!("{what}: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
    }
}

/// The volume of the turned meridian below `z = h`.
fn below(m: &Curve, h: f64) -> f64 {
    // The parameter where the meridian, rising, stands at h.
    let (mut a, mut b) = (0.0, 1.0 - 1e-15);
    for _ in 0..80 {
        let c = 0.5 * (a + b);
        if m.at(c).0.1 < h { a = c } else { b = c }
    }
    let n = 40_000;
    let mut v = 0.0;
    // Simpson, over a stretch the meridian is C² on.
    let mut ends = vec![0.0];
    if a > 0.5 {
        ends.push(0.5);
    }
    ends.push(a);
    for w in ends.windows(2) {
        let d = (w[1] - w[0]) / f64::from(n);
        for i in 0..=n {
            let k = if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
            let ((r, _), (_, dz)) = m.at(w[0] + d * f64::from(i));
            v += k * d / 3.0 * r * r * dz;
        }
    }
    PI * v
}

fn cut(body: &AtRestBody<f64>, at: [f64; 3], n: [f64; 3], want: Option<[f64; 2]>, tol: Tol) {
    let s = scale();
    let plane = topo::SplitPlane {
        origin: Point3::new(at[0] * s, at[1] * s, at[2] * s),
        normal: UnitVec3::new(
            Vec3::new(n[0], n[1], n[2]),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap(),
    };
    let what = format!("CUT at {at:?} normal {n:?}");
    let c = Clock::start();
    match topo::split(body, &plane, tol) {
        Ok(r) => {
            eprintln!("{what}: builds {}", c.said());
            for (side, part, w) in [("above", &r.above, 1), ("below", &r.below, 0)] {
                match part.body() {
                    Some(b) => {
                        describe(b);
                        vol(&format!("  {side}"), b, want.map(|v| v[w]));
                    }
                    None => eprintln!("  {side}: empty"),
                }
            }
        }
        Err(e) => eprintln!("{what}: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
    }
}

fn boolean(name: &str, body: &AtRestBody<f64>, b: &AtRestBody<f64>, only: &str, tol: Tol) {
    let mut got = Vec::new();
    for op in ["union", "subtract", "intersect"] {
        if !only.is_empty() && only != op {
            continue;
        }
        let c = Clock::start();
        let r = match op {
            "union" => topo::union(body, b, tol),
            "subtract" => topo::subtract(body, b, tol),
            _ => topo::intersect(body, b, tol),
        };
        match r {
            Ok(topo::BooleanResult::Body(bb)) => {
                eprintln!("BOOL {name} {op}: builds {}", c.said());
                describe(&bb.body);
                if let Ok(m) = bb.body.measure(topo::test_support::pinned_resolution::<f64>(Tol::witness())) {
                    got.push((op, m.enclosure.volume, m.enclosure.volume_pad));
                }
                vol("  result", &bb.body, None);
            }
            Ok(topo::BooleanResult::Empty) => {
                got.push((op, 0.0, 0.0));
                eprintln!("BOOL {name} {op}: empty {}", c.said());
            }
            Err(e) => eprintln!("BOOL {name} {op}: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
        }
    }
    eprintln!("BOOL {name} volumes: {got:?}");
}

/// Every stage named in `stages` on a finished body, whose volume is `want`.
pub fn stages(body: &AtRestBody<f64>, m: &Curve, share: f64, stages: &str, tol: Tol) {
    let s = scale();
    let s3 = s.powi(3);
    let want = volume(m) * share * s3;
    let (z0, z1) = (m.pts[0].1, m.pts.last().unwrap().1);
    for stage in stages.split(',') {
        let c = Clock::start();
        match stage {
            "import" | "build" => {}
            "measure" => vol("MEASURE", body, Some(want)),
            "mesh" => match mesh::tessellate(body, 1e-3 * s, tol) {
                Ok(t) => {
                    let took = c.said();
                    let v = mesh::validate::signed_volume(&t);
                    eprintln!(
                        "MESH: check {}, volume {v:.6} against {want:.6} (off {:.2e}), {} triangles {took}",
                        clip(&format!("{:?}", mesh::validate::check_mesh(&t))),
                        (v - want).abs(),
                        t.patches.iter().map(|p| p.triangles.len()).sum::<usize>()
                    );
                }
                Err(e) => eprintln!("MESH: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
            },
            "export" => {
                match step_export::step_string(body, &step_export::StepOptions::default(), tol) {
                    Ok(t) => {
                        eprintln!(
                            "EXPORT: {} bytes, {} spline surfaces {}",
                            t.len(),
                            t.matches("B_SPLINE_SURFACE(").count(),
                            c.said()
                        );
                        let c = Clock::start();
                        match import_step(&t, &ImportOptions::default(), tol) {
                            Ok(StepImport::Solid { body: b, .. }) => {
                                eprintln!("REIMPORT: ok {}", c.said());
                                describe(&b);
                                vol("  reimported", &b, Some(want));
                            }
                            Ok(_) => eprintln!("REIMPORT: no solid"),
                            Err(e) => eprintln!("REIMPORT: REFUSES {} {}", clip(&e.render()), c.said()),
                        }
                    }
                    Err(e) => eprintln!("EXPORT: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
                }
            }
            // Across the axis, along it off every meridian, and leaning.
            "cutz" => {
                let h = 0.3;
                let v = below(m, h) * share * s3;
                cut(body, [0.0, 0.0, h], [0.0, 0.0, 1.0], Some([v, want - v]), tol);
            }
            // Beside the poles, where the section is a small ring.
            "cutpole" => {
                let h = z1 - 0.05 * (z1 - z0);
                let v = below(m, h) * share * s3;
                cut(body, [0.0, 0.0, h], [0.0, 0.0, 1.0], Some([v, want - v]), tol);
            }
            // Through both poles, 30° off a meridian.
            "cutaxis" => {
                let (sn, cs) = (0.5, 0.75f64.sqrt());
                let part = if share == 1.0 { [want / 2.0, want / 2.0] } else { [want / 3.0, want * 2.0 / 3.0] };
                cut(body, [0.0; 3], [-sn, cs, 0.0], Some(part), tol);
            }
            "cutmeridian" => {
                let part = [want / 2.0, want / 2.0];
                cut(body, [0.0; 3], [0.0, 1.0, 0.0], Some(part), tol);
            }
            "cutoff" => cut(body, [0.4, 0.1, 0.0], [0.8, 0.6, 0.0], None, tol),
            "cutlean" => cut(body, [0.1, 0.05, 0.1], [0.48, 0.36, 0.8], None, tol),
            _ if stage.starts_with("bool") => {
                // boolside, boolcap, boolin, booltop; a ":op" suffix runs one.
                let (which, op) = stage.split_once(':').unwrap_or((stage, ""));
                let (x, y, z) = match which {
                    // Across the wall, from outside it, about 45° round.
                    "boolside" => ((0.3, 2.0), (0.25, 0.45), (-0.2, 0.2)),
                    // The slab over the north end, off the pole's height.
                    // The same across the seam, at the angle 0.
                    "boolseam" => ((0.3, 2.0), (-0.1, 0.1), (-0.2, 0.2)),
                    "boolcap" => ((-2.0, 2.0), (-2.0, 2.0), (z0 + 0.75 * (z1 - z0), z1 + 1.0)),
                    "boolin" => ((0.1, 0.3), (0.1, 0.3), (-0.1, 0.1)),
                    // A post down through the north pole.
                    "boolpost" => ((-0.1, 0.13), (-0.12, 0.11), (0.5, 2.0)),
                    _ => panic!("no stage {stage}"),
                };
                let k = |(a, b): (f64, f64)| (a * s, b * s);
                let b = topo::test_support::finished(
                    "brick",
                    topo::test_support::brick_with_fresh_keys::<f64>(k(x), k(y), k(z), tol),
                    tol,
                );
                boolean(which, body, &b, op, tol);
            }
            _ => panic!("no stage {stage}"),
        }
    }
}


/// **The body assembled in memory as a revolve door would lay it**: the
/// exact walls handed over, no net split and no recognition run. Chords
/// first, then the surfaces, then each edge on the carrier it is, then
/// each edge described as it rests (`describe_at_rest`), as the revolve's
/// and the loft's upgrade passes do.
pub fn built<T>(body: &str, turn_name: &str, tol: Tol) -> Result<topo::Body<T>, String>
where
    T: geom_core::Decide + topo::AtRestPolicy,
{
    use std::sync::Arc;
    use geom::{Curve3, NurbsSurface, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
    use geom_core::spline::KnotVector;
    use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
    let m = meridian(body);
    let (arcs, closed) = turn(turn_name);
    let s = scale();
    let poles = m.pts[0].0 == 0.0;
    let f = T::from_f64;
    let at = |p: [f64; 3]| Point3::new(f(p[0] * s), f(p[1] * s), f(p[2] * s));
    let knots = |c: &Curve| {
        geom_core::spline::Knots::from(KnotVector::clamped(c.knots.clone(), c.degree).unwrap())
            .fixture_at(T::from_f64)
    };
    let walls: Vec<Arc<NurbsSurface<T>>> = arcs
        .iter()
        .map(|a| {
            let (p, w) = net(a, &m);
            Arc::new(
                NurbsSurface::new(
                    knots(a),
                    knots(&m),
                    p.into_iter().map(at).collect(),
                    w.into_iter().map(f).collect(),
                )
                .unwrap(),
            )
        })
        .collect();
    let n = arcs.len();
    let sweep = share_of(turn_name);
    let ends = [m.pts[0], *m.pts.last().unwrap()];
    // The far end of an open turn, and its side's outward normal.
    let (fx, fy) = *arcs[n - 1].pts.last().unwrap();
    // The plan's corners in order round it: the arcs' starts, or a wedge's
    // axis and its arc's two ends.
    let plan: Vec<(f64, f64)> = if closed || poles {
        arcs.iter().map(|a| a.pts[0]).collect()
    } else {
        vec![(0.0, 0.0), arcs[0].pts[0], (fx, fy)]
    };
    let point = |i: usize, e: usize| {
        let (x, y) = plan[i % plan.len()];
        at([ends[e].0 * x, ends[e].0 * y, ends[e].1])
    };
    let circle = |i: usize, e: usize, back: bool| {
        let (x, y) = arcs[i].pts[0];
        let axis = if back { -Vec3::unit_z() } else { Vec3::unit_z() };
        let c = geom::Circle::new(
            geom::Frame::new(at([0.0, 0.0, ends[e].1]), axis, Vec3::new(f(x), f(y), T::zero())),
            geom_core::Size::new(f(ends[e].0 * s)).unwrap(),
        );
        let turn = f(TAU * sweep / n as f64);
        EdgeCurveSpec::arc_of_circle(StatedCurve::new(Curve3::Circle(c)), T::zero(), turn)
            .expect("a circle states an arc")
    };
    let fail = |what: &str| {
        let what = what.to_owned();
        move |e: topo::EulerOpError| format!("{what}: {}", clip(&format!("{e:?}")))
    };
    let mut b = topo::Body::<T>::new();
    let seed = b.mvfs(point(0, 0), FaceSense::ALONG).map_err(fail("mvfs"))?;
    let lone = MevSite::Lone { r#loop: seed.r#loop };
    let mut wall_faces = vec![seed.face; n];
    let mut planes: Vec<(topo::FaceKey, Surface<T>)> = Vec::new();
    let mut meridians = Vec::new();
    let plane = |o: [f64; 3], n: [f64; 3], u: [f64; 3]| {
        let v = |a: [f64; 3]| Vec3::new(f(a[0]), f(a[1]), f(a[2]));
        Surface::Plane { frame: geom::Frame::new(at(o), v(n), v(u)) }
    };
    let mut rims: Vec<(topo::EdgeKey, usize, usize, bool)> = Vec::new();
    if poles {
        let up = b.mev_line(lone, point(0, 1), tol).map_err(fail("mev"))?;
        meridians.push(up.edge);
        if closed {
            let mut right = up.he_plus;
            let mut rest = Vec::new();
            for i in (1..n).rev() {
                let c = b
                    .mef_chord(MefSite::Chords { he1: right, he2: up.he_minus }, tol)
                    .map_err(fail("mef"))?;
                wall_faces[i] = c.face;
                rest.push(c.edge);
                right = c.he_plus;
            }
            meridians.extend(rest.into_iter().rev());
        } else {
            let axis = b
                .mef_chord(MefSite::Chords { he1: up.he_minus, he2: up.he_plus }, tol)
                .map_err(fail("axis"))?;
            let far = b
                .mef_chord(MefSite::Chords { he1: axis.he_minus, he2: up.he_minus }, tol)
                .map_err(fail("far"))?;
            wall_faces[0] = axis.face;
            meridians.push(far.edge);
            planes.push((seed.face, plane([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])));
            planes.push((far.face, plane([0.0; 3], [-fy, fx, 0.0], [fx, fy, 0.0])));
        }
    } else {
        let (floor, bottoms, top);
        // How many sides the plan has, a wedge's two planes among them, and
        // which of its corners stands under wall `i`'s start.
        let (k, wedge) = (plan.len(), !closed);
        let mut sides = vec![seed.face; k];
        if closed && n == 1 {
            let c = b
                .mef(MefSite::Lone { r#loop: seed.r#loop }, circle(0, 0, false), FaceSurface::Inherit, tol)
                .map_err(fail("floor"))?;
            floor = c.face;
            rims.push((c.edge, 0, 0, false));
            let at = MevSite::Fan { he1: c.he_plus, he2: c.he_plus };
            let up = b.mev_line(at, point(0, 1), tol).map_err(fail("up"))?;
            meridians.push(up.edge);
            let c = b
                .mef(
                    MefSite::Chords { he1: up.he_minus, he2: up.he_minus },
                    circle(0, 1, true),
                    FaceSurface::Inherit,
                    tol,
                )
                .map_err(fail("top"))?;
            top = c.face;
            rims.push((c.edge, 0, 1, true));
        } else {
            let first = b.mev_line(lone, point(1, 0), tol).map_err(fail("mev"))?;
            let mut run = vec![(first.edge, first.he_plus)];
            let mut back = first.he_minus;
            for i in 2..k {
                let site = MevSite::Fan { he1: back, he2: back };
                let e = b.mev_line(site, point(i, 0), tol).map_err(fail("mev"))?;
                run.push((e.edge, e.he_plus));
                back = e.he_minus;
            }
            let c = b
                .mef_chord(MefSite::Chords { he1: back, he2: first.he_plus }, tol)
                .map_err(fail("floor"))?;
            floor = c.face;
            run.push((c.edge, c.he_plus));
            for (i, r) in run.iter().enumerate() {
                if !wedge {
                    rims.push((r.0, i, 0, false));
                } else if i == 1 {
                    rims.push((r.0, 0, 0, false));
                }
            }
            bottoms = run;
            let mut ups = Vec::new();
            for (i, r) in bottoms.iter().enumerate() {
                let site = MevSite::Fan { he1: r.1, he2: r.1 };
                let u = b.mev_line(site, point(i, 1), tol).map_err(fail("up"))?;
                if !wedge || i > 0 {
                    meridians.push(u.edge);
                }
                ups.push(u.he_minus);
            }
            let mut start = None;
            for i in 0..k {
                let he2 = if i + 1 < k { ups[i + 1] } else { start.unwrap() };
                let c = b
                    .mef_chord(MefSite::Chords { he1: ups[i], he2 }, tol)
                    .map_err(fail("rim"))?;
                sides[i] = c.face;
                if !wedge {
                    rims.push((c.edge, i, 1, false));
                } else if i == 1 {
                    rims.push((c.edge, 0, 1, false));
                }
                start = start.or(Some(c.he_plus));
            }
            if wedge {
                wall_faces[0] = sides[1];
            } else {
                wall_faces.clone_from(&sides);
            }
            top = seed.face;
        }
        planes.push((floor, plane([0.0, 0.0, ends[0].1], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0])));
        planes.push((top, plane([0.0, 0.0, ends[1].1], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])));
        if wedge {
            planes.push((sides[0], plane([0.0; 3], [0.0, -1.0, 0.0], [1.0, 0.0, 0.0])));
            planes.push((sides[2], plane([0.0; 3], [-fy, fx, 0.0], [fx, fy, 0.0])));
        }
    }
    let mut keys = Vec::new();
    for (w, &face) in walls.iter().zip(&wall_faces) {
        let surface = FaceSurface::New { surface: Surface::Nurbs(Arc::clone(w)), sense: FaceSense::ALONG };
        keys.push(b.set_face_surface(face, surface).map_err(fail("wall surface"))?);
    }
    let mut plane_keys = Vec::new();
    for (face, surface) in planes {
        let surface = FaceSurface::New { surface, sense: FaceSense::ALONG };
        plane_keys.push(b.set_face_surface(face, surface).map_err(fail("plane"))?);
    }
    // Rims first: a wall's rows are minted whole once its last edge is one.
    for &(e, i, end, back) in &rims {
        let mut spec = circle(i, end, back);
        spec.description = EdgeDescriptionSpec::chart(plane_keys[end]);
        b.set_edge_curve(e, spec, tol).map_err(fail("rim carrier"))?;
    }
    let wrap = closed && n == 1;
    for (i, &e) in meridians.iter().enumerate() {
        let (w, last) = if i < n { (i, false) } else { (n - 1, true) };
        let u = if last { walls[w].knot_values_u().domain().1 } else { T::zero() };
        let (zero, one) = (T::zero(), T::one());
        let iso = if wrap { EdgeDescriptionSpec::wrap_iso } else { EdgeDescriptionSpec::iso };
        let spec = EdgeCurveSpec {
            description: iso(keys[w], u, zero, one, zero, one),
            carrier: StatedCurve::new(Curve3::Nurbs(Arc::new(
                geom_brep::boundary_iso_u(&walls[w], last).unwrap(),
            ))),
            param_start: zero,
            param_end: one,
        };
        b.set_edge_curve(e, spec, tol).map_err(fail("meridian carrier"))?;
    }
    // What each edge's wedge demands (`swept::store_demanded`): a crease is
    // the pair's intersection, and a smooth join keeps its chart line, or
    // with OVOID_SHARED is the row both walls share, as the loft states its
    // struts.
    let band = Band::linear(tol).unwrap();
    let edges: Vec<_> = b.edges().map(|(k, _)| k).collect();
    for e in edges {
        if wrap && meridians.contains(&e) {
            continue;
        }
        let sides = topo::edge_faces(&b, e).map(|f| b.get_face(f).unwrap().surface);
        if sides[0] == sides[1] {
            continue;
        }
        let across = b
            .dihedral_across(e, sides, band)
            .map_err(fail(&format!("dihedral {e:?}")))?;
        match across {
            Ok(across) => {
                if let geom_brep::MustCarryDescription::Intrinsic(d) = across.description {
                    b.restate_stored_edge(e, d, tol).map_err(fail(&format!("restate {e:?}")))?;
                    continue;
                }
            }
            // Agreed at the stations and carried by no span: the validator
            // asks nothing of it, and it keeps its chart line, as the
            // sweep's and the loft's wall joins do.
            // A rim the wall's chart holds no image of yet keeps the
            // plane's description, as the finish mints its rows.
            Err(geom_brep::WedgeRefusal::InBand(e))
                if matches!(e.rung(), geom_brep::WedgeRung::Span | geom_brep::WedgeRung::Image) =>
            {
                eprintln!("BUILD: {:?} unread over its span", e.rung());
            }
            Err(why) => return Err(format!("dihedral {e:?}: {}", clip(&format!("{why:?}")))),
        }
        let Some(i) = meridians.iter().position(|&m| m == e) else { continue };
        if var("OVOID_SHARED").is_some() {
            let (zero, one) = (T::zero(), T::one());
            let column = |u| geom_brep::Pcurve::iso_column(u, (zero, one), (zero, one));
            let prev = (i + n - 1) % n;
            let (ka, kb) = (keys[i], keys[prev]);
            let pair = geom_brep::SurfacePair::new(ka, kb);
            let last = walls[prev].knot_values_u().domain().1;
            let row = geom_brep::SharedRow::new(pair, (ka, column(zero)), (kb, column(last))).unwrap();
            let d = EdgeDescriptionSpec::Intersection {
                pair,
                selector: geom_brep::CurveSelector::Structural(geom_brep::Structural::SharedRow(row)),
            };
            b.restate_stored_edge(e, d, tol).map_err(fail(&format!("shared row {e:?}")))?;
        }
    }
    Ok(b)
}

fn finished<T: geom_core::Decide + topo::AtRestPolicy>() -> Option<(T::Finished, String, String)> {
    let (b, t) = (var("OVOID_BODY")?, var("OVOID_TURN")?);
    let tol = Tol::witness();
    let c = Clock::start();
    let raw = match built::<T>(&b, &t, tol) {
        Ok(raw) => raw,
        Err(e) => {
            eprintln!("BUILD: REFUSES {e} {}", c.said());
            return None;
        }
    };
    eprintln!("BUILD: laid {}", c.said());
    let c = Clock::start();
    match topo::finish(topo::Built::of(raw), tol) {
        Ok(done) => {
            eprintln!("REST: ok {}", c.said());
            Some((done, b, t))
        }
        Err(e) => {
            for e in e.as_slice() {
                eprintln!("REST: REFUSES {} || {}", clip(&e.to_string()), clip(&format!("{e:?}")));
            }
            eprintln!("REST: refused {}", c.said());
            None
        }
    }
}

/// One cell of the grid, assembled in memory at `f64`.
#[test]
fn native() {
    let Some((body, b, t)) = finished::<f64>() else { return };
    describe(&body);
    let share = share_of(&t);
    stages(&body, &meridian(&b), share, &var("OVOID_STAGE").unwrap(), Tol::witness());
}

/// The stages a scalar with no exporter and no mesher has: a cut and the
/// Booleans, timed, their verdicts alone.
fn lane<T>(body: &T::Finished, m: &Curve, stage: &str)
where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let (tol, s, f) = (Tol::witness(), scale(), T::from_f64);
    let c = Clock::start();
    match stage.split_once(':').unwrap_or((stage, "")) {
        ("cutz", _) => {
            let plane = topo::SplitPlane {
                origin: Point3::new(T::zero(), T::zero(), f(0.3 * s)),
                normal: UnitVec3::new(
                    Vec3::unit_z(),
                    geom_core::test_support::StandIn::Reading,
                    Band::linear(tol).unwrap(),
                )
                .unwrap(),
            };
            match topo::split(body, &plane, tol) {
                Ok(r) => eprintln!("CUT: builds, both sides {} {}", r.above.body().is_some() && r.below.body().is_some(), c.said()),
                Err(e) => eprintln!("CUT: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
            }
        }
        ("boolcap", op) => {
            let (z0, z1) = (m.pts[0].1, m.pts.last().unwrap().1);
            let k = |a: f64, b: f64| (a * s, b * s);
            let raw = topo::test_support::brick_with_fresh_keys::<T>(k(-2.0, 2.0), k(-2.0, 2.0), k(z0 + 0.75 * (z1 - z0), z1 + 1.0), tol);
            let brick = topo::finish(topo::Built::of(raw), tol).expect("the slab");
            let r = match op {
                "subtract" => topo::subtract(body, &brick, tol),
                "intersect" => topo::intersect(body, &brick, tol),
                _ => topo::union(body, &brick, tol),
            };
            match r {
                Ok(topo::BooleanResult::Body(b)) => eprintln!("BOOL {op}: builds, {} faces {}", b.body.faces().count(), c.said()),
                Ok(topo::BooleanResult::Empty) => eprintln!("BOOL {op}: empty {}", c.said()),
                Err(e) => eprintln!("BOOL {op}: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
            }
        }
        _ => {}
    }
}

#[test]
fn native_interval() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let Some((body, b, t)) = finished::<Interval>() else { return };
    let m = meridian(&b);
    for stage in var("OVOID_STAGE").unwrap().split(',') {
        if stage == "measure" {
            let c = Clock::start();
            let want = volume(&m) * scale().powi(3) * share_of(&t);
            match body.measure(topo::test_support::pinned_resolution::<Interval>(Tol::witness())) {
                Ok(r) => {
                    let (v, p) = (r.enclosure.volume, r.enclosure.volume_pad);
                    let (lo, hi) = (v.lo() - p.hi(), v.hi() + p.hi());
                    eprintln!("MEASURE: V in [{lo:.12}, {hi:.12}], stop {:?}, want {want:.12}: {} {}", r.stop,
                        if lo <= want && want <= hi { "HOLDS" } else { "WRONG" }, c.said());
                }
                Err(e) => eprintln!("MEASURE: REFUSES {} {}", clip(&format!("{e:?}")), c.said()),
            }
        }
        lane::<Interval>(&body, &m, stage);
    }
}

#[test]
fn native_dual() {
    let Some((body, b, _)) = finished::<geom_core::Dual64>() else { return };
    let m = meridian(&b);
    for stage in var("OVOID_STAGE").unwrap().split(',') {
        lane::<geom_core::Dual64>(&body, &m, stage);
    }
}

fn var(k: &str) -> Option<String> {
    std::env::var(k).ok()
}

/// One cell of the grid, imported from STEP.
#[test]
fn cell() {
    let (Some(b), Some(t), Some(s)) = (var("OVOID_BODY"), var("OVOID_TURN"), var("OVOID_STAGE"))
    else {
        return;
    };
    let tol = Tol::witness();
    let text = step(&b, &t);
    if let Some(p) = var("OVOID_DUMP") {
        std::fs::write(p, &text).unwrap();
    }
    let c = Clock::start();
    let body = match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => return eprintln!("IMPORT: no solid"),
        Err(e) => {
            return eprintln!("IMPORT: REFUSES {} {}", clip(&e.render()), c.said());
        }
    };
    eprintln!("IMPORT: ok {}", c.said());
    describe(&body);
    let share = share_of(&t);
    stages(&body, &meridian(&b), share, &s, tol);
}
