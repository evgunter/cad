//! Review probe: bodies asked of `topo::releases_along`, held to an oracle of
//! its own: the exact heights at which a line crosses the prisms that the part
//! was made of. Run with RV_MODE, RV_SEED, RV_N, CAD_TOLERANCE_EPS.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, clippy::pedantic)]
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use std::collections::BTreeMap;
use std::time::Instant;
use sweep::test_support::{extruded, finished, sketch_at};
use topo::{Body, FinishedBody as _, Release, releases_along};

trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {
    const LANE: &'static str;
}
impl Lane for f64 {
    const LANE: &'static str = "f64";
}
impl Lane for Interval {
    const LANE: &'static str = "interval";
}
type Done<T> = <T as topo::AtRestPolicy>::Finished;
type P2 = [f64; 2];
/// a corner and the bulge of the side that leaves it
type C = Vec<(P2, f64)>;

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
fn eps() -> f64 {
    band().zero()
}

struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn k(&mut self, n: usize) -> usize {
        ((self.n() >> 20) as usize) % n
    }
}

// ---- the plane ----
fn hyp(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn centre(a: P2, b: P2, bulge: f64) -> (P2, f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let up = (1.0 - bulge * bulge) / (4.0 * bulge);
    let o = [(a[0] + b[0]) / 2.0 - d[1] * up, (a[1] + b[1]) / 2.0 + d[0] * up];
    (o, hyp(a, o))
}
fn inside(c: &C, x: P2) -> bool {
    let mut odd = false;
    for k in 0..c.len() {
        let ((a, g), (b, _)) = (c[k], c[(k + 1) % c.len()]);
        if (a[1] > x[1]) != (b[1] > x[1]) && x[0] < a[0] + (x[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
        if g != 0.0 {
            let (o, r) = centre(a, b, g);
            let side = (b[0] - a[0]) * (x[1] - a[1]) - (b[1] - a[1]) * (x[0] - a[0]);
            if hyp(x, o) < r && side * g < 0.0 {
                odd = !odd;
            }
        }
    }
    odd
}
/// Where `x + t d` crosses the outline, every `t`.
fn crossings(c: &C, x: P2, d: P2, out: &mut Vec<f64>) {
    let dd = d[0] * d[0] + d[1] * d[1];
    if dd == 0.0 {
        return;
    }
    for k in 0..c.len() {
        let ((a, g), (b, _)) = (c[k], c[(k + 1) % c.len()]);
        if g == 0.0 {
            let e = [b[0] - a[0], b[1] - a[1]];
            let den = d[0] * e[1] - d[1] * e[0];
            if den != 0.0 {
                out.push(((a[0] - x[0]) * e[1] - (a[1] - x[1]) * e[0]) / den);
            }
        } else {
            let (o, r) = centre(a, b, g);
            let v = [x[0] - o[0], x[1] - o[1]];
            let (p, q) = (v[0] * d[0] + v[1] * d[1], (v[0].hypot(v[1]) - r) * (v[0].hypot(v[1]) + r));
            let disc = p * p - dd * q;
            if disc > 0.0 {
                let s = p + p.signum() * disc.sqrt();
                if s != 0.0 {
                    out.extend([-s / dd, -q / s]);
                }
            }
        }
    }
}
#[derive(Clone, Debug)]
struct Prism {
    outline: C,
    z: (f64, f64),
}
#[derive(Clone, Debug)]
enum S {
    P(Prism),
    With(Box<S>, Box<S>),
    Less(Box<S>, Box<S>),
}
impl S {
    fn holds(&self, x: P2, z: f64) -> bool {
        match self {
            S::P(p) => p.z.0 < z && z < p.z.1 && inside(&p.outline, x),
            S::With(a, b) => a.holds(x, z) || b.holds(x, z),
            S::Less(a, b) => a.holds(x, z) && !b.holds(x, z),
        }
    }
    fn prisms<'a>(&'a self, all: &mut Vec<&'a Prism>) {
        match self {
            S::P(p) => all.push(p),
            S::With(a, b) | S::Less(a, b) => {
                a.prisms(all);
                b.prisms(all);
            }
        }
    }
}
/// The solids, each its own union of prisms; a line's stretches in the whole.
struct Oracle {
    solids: Vec<S>,
    d: P2,
}
impl Oracle {
    /// The heights at which the line `x + z d` starts and leaves the material.
    fn stretches(&self, x: P2) -> Vec<(f64, f64)> {
        let mut ps = vec![];
        for s in &self.solids {
            s.prisms(&mut ps);
        }
        let mut z = vec![];
        for p in &ps {
            z.extend([p.z.0, p.z.1]);
            crossings(&p.outline, x, self.d, &mut z);
        }
        z.retain(|z| z.abs() < 10.0);
        z.sort_by(f64::total_cmp);
        z.dedup_by(|a, b| *a - *b < 1e-12);
        let mut out: Vec<(f64, f64)> = vec![];
        for w in z.windows(2) {
            let m = 0.5 * (w[0] + w[1]);
            let at = [x[0] + m * self.d[0], x[1] + m * self.d[1]];
            if self.solids.iter().any(|s| s.holds(at, m)) {
                match out.last_mut() {
                    Some(last) if last.1 >= w[0] => last.1 = w[1],
                    _ => out.push((w[0], w[1])),
                }
            }
        }
        out
    }
    fn doubled(&self, x: P2) -> bool {
        self.stretches(x).len() > 1
    }
    /// Whether every one of many points of the disc is doubled.
    fn disc(&self, x: P2, r: f64) -> bool {
        let ring = |r: f64, n: usize| {
            (0..n).all(|k| {
                let g = 6.283185307179586 * (k as f64 + 0.37) / n as f64;
                self.doubled([x[0] + r * g.cos(), x[1] + r * g.sin()])
            })
        };
        ring(r, 8) && self.doubled(x) && ring(r, 32) && ring(0.6 * r, 16) && ring(0.25 * r, 8)
    }
    /// The widest disc of doubled lines found, in ε, from below.
    fn widest(&self, rng: &mut R, tries: usize) -> f64 {
        let e = eps();
        let mut ps = vec![];
        for s in &self.solids {
            s.prisms(&mut ps);
        }
        let mut best = 0.0f64;
        for i in 0..tries {
            let p = ps[rng.k(ps.len())];
            let n = p.outline.len();
            let k = rng.k(n);
            let ((a, g), (b, _)) = (p.outline[k], p.outline[(k + 1) % n]);
            let t = match i % 3 {
                0 => 0.0,
                _ => rng.u(),
            };
            let z = if rng.k(2) == 0 { p.z.0 } else { p.z.1 };
            let mut x = if g == 0.0 {
                [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
            } else {
                let (o, r) = centre(a, b, g);
                let f = (a[1] - o[1]).atan2(a[0] - o[0]) + t * 4.0 * g.atan();
                [o[0] + r * f.cos(), o[1] + r * f.sin()]
            };
            x = [x[0] - z * self.d[0], x[1] - z * self.d[1]];
            let w = e * [0.1, 0.3, 0.7, 1.5, 5.0, 60.0, 1e4][rng.k(7)];
            x = [x[0] + rng.r(-w, w), x[1] + rng.r(-w, w)];
            if !self.doubled(x) {
                continue;
            }
            let mut r = (best * 1.01).max(1e-3) * e;
            let mut step = w;
            for _ in 0..25 {
                if self.disc(x, r) {
                    best = r / e;
                    r *= 1.15;
                } else {
                    let y = [x[0] + rng.r(-step, step), x[1] + rng.r(-step, step)];
                    if self.doubled(y) && self.disc(y, r) {
                        x = y;
                    }
                    step *= 0.8;
                }
            }
        }
        best
    }
}

// ---- outlines ----
fn poly(c: &[P2]) -> C {
    c.iter().map(|&x| (x, 0.0)).collect()
}
fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> C {
    poly(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}
fn round(c: &[P2], r: f64, rng: &mut R, share: f64) -> C {
    let n = c.len();
    let mut o = vec![];
    for i in 0..n {
        let (a, x, b) = (c[(i + n - 1) % n], c[i], c[(i + 1) % n]);
        let (u, v) = ([x[0] - a[0], x[1] - a[1]], [b[0] - x[0], b[1] - x[1]]);
        let (lu, lv) = (hyp(a, x), hyp(x, b));
        let t = (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]);
        let cut = r * (t.abs() / 2.0).tan();
        if t.abs() < 0.1 || cut > 0.4 * lu.min(lv) || rng.u() > share {
            o.push((x, 0.0));
        } else {
            o.push(([x[0] - u[0] / lu * cut, x[1] - u[1] / lu * cut], (t / 4.0).tan()));
            o.push(([x[0] + v[0] / lv * cut, x[1] + v[1] / lv * cut], 0.0));
        }
    }
    o
}
fn comb(n: usize) -> C {
    let mut c = vec![[0.8, -0.5], [0.8, -0.2]];
    let p = 1.6 / n as f64;
    for k in (0..n).rev() {
        let x = -0.8 + p * k as f64;
        c.extend([[x + 0.75 * p, -0.2], [x + 0.75 * p, 0.5], [x + 0.25 * p, 0.5], [x + 0.25 * p, -0.2]]);
    }
    c.extend([[-0.8, -0.2], [-0.8, -0.5]]);
    poly(&c)
}
fn gear(sides: usize) -> C {
    let n = sides / 4;
    let c: Vec<P2> = (0..4 * n)
        .map(|k| {
            let g = 6.283185307179586 * (k as f64 + 0.13) / (4 * n) as f64;
            let r = if k % 4 < 2 { 0.7 } else { 0.55 };
            [r * g.cos(), r * g.sin()]
        })
        .collect();
    poly(&c)
}
fn outline(rng: &mut R) -> (&'static str, C) {
    let q = 0.414_213_562_373_095_1;
    let l = [[-0.6, -0.6], [0.6, -0.6], [0.6, 0.0], [0.0, 0.0], [0.0, 0.6], [-0.6, 0.6]];
    let t = [[-0.6, 0.2], [-0.2, 0.2], [-0.2, -0.6], [0.2, -0.6], [0.2, 0.2], [0.6, 0.2], [0.6, 0.6], [-0.6, 0.6]];
    let u = [[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [0.2, 0.5], [0.2, -0.1], [-0.2, -0.1], [-0.2, 0.5], [-0.6, 0.5]];
    let small = [2.0 * eps(), 5.0 * eps(), 12.0 * eps(), 20.0 * eps(), 60.0 * eps(), 300.0 * eps(), 0.01, 0.05][rng.k(8)];
    let (name, c) = match rng.k(11) {
        0 => ("L", poly(&l)),
        1 => ("T", poly(&t)),
        2 => ("U", poly(&u)),
        3 => ("comb", comb(2 + rng.k(4))),
        4 => ("round L", { let share = [0.5, 1.0][rng.k(2)]; round(&l, [0.1, small][rng.k(2)], rng, share) }),
        5 => ("round T", { let share = [0.5, 1.0][rng.k(2)]; round(&t, [0.1, small][rng.k(2)], rng, share) }),
        6 => ("bay", vec![([-0.5, -0.5], 0.0), ([0.5, -0.5], 0.0), ([0.5, 0.5], 0.0), ([0.2, 0.5], -[1.0, q, 2.0][rng.k(3)]), ([-0.2, 0.5], 0.0), ([-0.5, 0.5], 0.0)]),
        7 => ("short step", poly(&[[-0.6, -0.5], [0.6, -0.5], [0.6, 0.5], [0.1, 0.5], [0.1, 0.5 - small], [-0.6, 0.5 - small]])),
        8 => {
            let n = 4 + rng.k(4);
            let c: Vec<P2> = (0..2 * n)
                .map(|k| {
                    let g = 6.283185307179586 * k as f64 / (2 * n) as f64;
                    let r = if k % 2 == 0 { 0.7 } else { 0.35 };
                    [r * g.cos(), r * g.sin()]
                })
                .collect();
            ("star", poly(&c))
        }
        9 => {
            let arm = |r: f64| (0..=8).map(move |k| {
                let t = 0.7 * k as f64;
                let r = r + 0.06 * t;
                [r * t.cos(), r * t.sin()]
            });
            let c: Vec<P2> = arm(0.3).chain(arm(0.12).rev()).collect();
            ("spiral", poly(&c))
        }
        _ => {
            let n = 5 + rng.k(6);
            let c: Vec<P2> = (0..n)
                .map(|k| {
                    let g = 6.283185307179586 * (k as f64 + rng.r(-0.25, 0.25)) / n as f64;
                    let r = rng.r(0.3, 0.75);
                    [r * g.cos(), r * g.sin()]
                })
                .collect();
            let mut c = poly(&c);
            for x in &mut c {
                x.1 = [0.0, 0.0, 0.1, -0.1][rng.k(4)];
            }
            ("drawn", c)
        }
    };
    (name, c)
}
fn moved(c: &C, by: P2, turn: f64, scale: f64) -> C {
    let (s, k) = turn.sin_cos();
    c.iter().map(|&([x, y], t)| ([scale * (x * k - y * s) + by[0], scale * (x * s + y * k) + by[1]], t)).collect()
}

// ---- bodies ----
fn made<T: Lane>(s: &S) -> Option<Done<T>> {
    Some(match s {
        S::P(p) => {
            let c = p.outline.iter().map(|&(x, g)| (Point2::new(T::from_f64(x[0]), T::from_f64(x[1])), T::from_f64(g))).collect();
            let [z, h] = [p.z.0, p.z.1 - p.z.0].map(T::from_f64);
            finished("a prism", extruded(sketch_at(z), vec![bulge_loop(c)], h, tol()), tol())
        }
        S::With(a, b) => {
            let (a, b): (Done<T>, Done<T>) = (made::<T>(a)?, made::<T>(b)?);
            let out = topo::union(&a, &b, tol()).ok()?;
            out.body()?.body.clone()
        }
        S::Less(a, b) => {
            let (a, b): (Done<T>, Done<T>) = (made::<T>(a)?, made::<T>(b)?);
            let out = topo::subtract(&a, &b, tol()).ok()?;
            out.body()?.body.clone()
        }
    })
}
fn prism(outline: C, z0: f64, z1: f64) -> S {
    S::P(Prism { outline, z: (z0, z1) })
}
fn less(a: S, b: S) -> S {
    S::Less(Box::new(a), Box::new(b))
}
fn with(a: S, b: S) -> S {
    S::With(Box::new(a), Box::new(b))
}
fn mid<T: Lane>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

struct Asked {
    said: usize,
    secs: f64,
}
/// 0 proven, 1 refuted, 2 open. A witness is held to the oracle.
fn ask<T: Lane>(body: &Done<T>, pull: UnitVec3<T>, off: bool) -> (Asked, Release<T>) {
    topo::REVIEW_MUTANT.store(if off { 1000 } else { var("RV_MUT", 0.0) as u32 }, std::sync::atomic::Ordering::Relaxed);
    let t = Instant::now();
    let r = releases_along(body, pull, band(), tol());
    let said = match &r {
        Release::Proven => 0,
        Release::Refuted(_) => 1,
        Release::NotDecided { .. } => 2,
    };
    (Asked { said, secs: t.elapsed().as_secs_f64() }, r)
}
fn var(n: &str, d: f64) -> f64 {
    std::env::var(n).ok().and_then(|x| x.parse().ok()).unwrap_or(d)
}

fn many<T: Lane>() {
    let (seed, n) = (var("RV_SEED", 1.0) as u64, var("RV_N", 200.0) as usize);
    let only = var("RV_ONLY", -1.0);
    let e = eps();
    let mut tally = BTreeMap::<String, [usize; 5]>::new();
    let (mut nearest, mut near_all, mut wrong, mut lost) = (0.0f64, vec![], 0, 0);
    let (mut slow, mut slow_off) = (0.0f64, 0.0f64);
    for case in 0..n {
        if only >= 0.0 && only as usize != case {
            continue;
        }
        let mut rng = R(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(seed * 1_000_003 + case as u64 + 1) | 1);
        for _ in 0..5 {
            rng.n();
        }
        let (name, c) = outline(&mut rng);
        let kind = rng.k(11);
        let much = [0.0, 0.1, 0.3, 0.6, 0.9, 1.2, 1.5, 2.0, 3.0, 8.0, 15.0, 40.0, 300.0][rng.k(13)] * e;
        let much = if rng.k(8) == 0 { 0.1 } else { much };
        let much = if var("RV_NEAR", 0.0) > 0.0 { rng.r(0.0, 1.5) * e } else { much };
        let g = rng.r(0.0, 6.283);
        let g = if rng.k(3) == 0 { 0.0 } else { g };
        let by = [much * g.cos(), much * g.sin()];
        let (by, turn, scale) = match rng.k(4) {
            0 | 1 => (by, 0.0, 1.0),
            2 => ([0.0; 2], much, 1.0),
            _ => ([0.0; 2], 0.0, 1.0 + if rng.k(2) == 0 { much } else { -much }),
        };
        let square = || rect(-1.0, 1.0, -1.0, 1.0);
        let mut d = [0.0; 2];
        let what;
        let solids = match kind {
            0 => {
                what = "boss on both sides, leaned";
                d = by;
                vec![with(prism(square(), 0.3, 0.6), prism(c.clone(), -0.1, 1.0))]
            }
            1 => {
                what = "pocket on both sides, leaned";
                d = by;
                vec![less(less(prism(square(), 0.0, 1.0), prism(c.clone(), 0.7, 1.5)), prism(c.clone(), -0.5, 0.3))]
            }
            2 | 3 => {
                what = "post over its hole, moved";
                let q = moved(&c, by, turn, scale);
                vec![less(prism(square(), 0.0, 0.3), prism(c.clone(), -0.5, 0.7)), prism(q, 0.7, 1.0)]
            }
            4 => {
                what = "post under a pocket's plate, moved";
                let q = moved(&c, by, turn, scale);
                vec![less(prism(square(), 0.0, 0.5), prism(c.clone(), -0.5, 0.7)), prism(q, -0.8, -0.3)]
            }
            5 => {
                what = "two posts over one hole";
                // each its own outline from the same hole, one over the other's
                let q = moved(&c, by, turn, scale);
                let k = rng.r(0.0, 6.283);
                let m = [0.0, 0.2, 0.5, 1.0][rng.k(4)] * e;
                let r = moved(&c, [m * k.cos(), m * k.sin()], 0.0, 1.0);
                if rng.k(2) == 0 {
                    vec![
                        less(prism(square(), 0.0, 0.3), prism(c.clone(), -0.5, 0.7)),
                        // two plates with this hole, one post
                        less(prism(rect(-1.2, 1.1, -1.1, 1.3), 0.3 + 0.2, 0.7), prism(moved(&rect(-1.0, 1.0, -1.0, 1.0), [m, 0.0], 0.0, 1.0), 0.0, 1.0)),
                        prism(q, 1.0, 1.2),
                    ]
                } else {
                    let _ = r;
                    // the hole in the shape halved by a line: two posts at two heights
                    let half = |lo: bool| {
                        let s = if lo { rect(-0.9, 0.05 + m, -0.9, 0.9) } else { rect(0.05, 0.9, -0.9, 0.9) };
                        s
                    };
                    vec![
                        less(prism(square(), 0.0, 0.3), prism(rect(-0.9, 0.9, -0.9, 0.9), -0.5, 0.7)),
                        less(prism(half(true), 0.7, 1.0), prism(moved(&c, [0.0; 2], 0.0, 0.8), 0.0, 1.2)),
                        less(prism(moved(&half(false), by, 0.0, 1.0), 1.2, 1.5), prism(moved(&c, [0.0; 2], 0.0, 0.8), 1.0, 1.7)),
                        prism(moved(&c, by, 0.0, 0.8), 1.8, 2.0),
                    ]
                }
            }
            6 => {
                what = "a tube over its ring slot, moved";
                let inner = moved(&c, [0.0; 2], 0.0, 0.5);
                if !inner.iter().all(|x| inside(&c, x.0)) {
                    continue;
                }
                let slot = less(prism(square(), 0.0, 0.3), prism(c.clone(), -0.5, 0.7));
                let tube = less(prism(moved(&c, by, turn, scale), 0.7, 1.0), prism(moved(&inner, by, turn, scale), 0.2, 1.4));
                let core = prism(inner, -0.6, -0.2);
                vec![slot, tube, core]
            }
            8 | 9 => {
                what = "two posts over two holes, apart";
                let h = |c: &C, x: f64| moved(c, [x, 0.0], 0.0, 0.5);
                let far = 0.9 * e * rng.u();
                let k = rng.r(0.0, 6.283);
                let two = moved(&h(&c, 0.5), [far * k.cos(), far * k.sin()], 0.0, 1.0);
                let one = moved(&h(&c, -0.5), by, 0.0, 1.0);
                let z = [0.7, 1.2][rng.k(2)];
                vec![
                    less(less(prism(square(), 0.0, 0.3), prism(h(&c, -0.5), -0.5, 0.7)), prism(h(&c, 0.5), -0.6, 0.8)),
                    prism(one, 0.7, 1.0),
                    prism(two, z, z + 0.3),
                ]
            }
            10 => {
                what = "small round posts over their holes";
                let r = [1.5, 2.2, 3.0, 5.0, 11.0, 30.0][rng.k(6)] * e;
                let disc = |x: f64, r: f64| vec![([x - r, 0.0], 1.0), ([x + r, 0.0], 1.0)];
                let q = [disc(0.0, r + rng.r(-0.9, 0.9) * e), disc(6.0 * r, r + rng.r(-0.9, 0.9) * e)];
                let q = q.map(|q| moved(&q, by, 0.0, 1.0));
                let [q, p] = q;
                vec![
                    less(less(prism(square(), 0.0, 0.3), prism(disc(0.0, r), -0.5, 0.7)), prism(disc(6.0 * r, r), -0.6, 0.8)),
                    prism(q, 0.7, 1.0),
                    prism(p, 0.7, 1.0),
                ]
            }
            _ => {
                what = "post and a pull that leans plainly";
                let t = rng.r(0.0, 0.4);
                d = [t * g.cos(), t * g.sin()];
                vec![with(prism(square(), 0.3, 0.6), prism(c.clone(), -0.1, 1.0))]
            }
        };
        let key = format!("{what}");
        let e5 = tally.entry(key.clone()).or_default();
        let made_ = std::panic::catch_unwind(|| {
            let mut all: Option<Body<T>> = None;
            for s in &solids {
                let b = made::<T>(s)?;
                match &mut all {
                    None => all = Some(b.into_body()),
                    Some(a) => {
                        topo::graft_disjoint(a, &b).ok()?;
                    }
                }
            }
            all.map(|b| finished("the part", b, tol()))
        });
        let Ok(Some(mut body)) = made_ else {
            e5[4] += 1;
            continue;
        };
        let oracle = Oracle { solids, d };
        let v = |x: [f64; 3]| Vec3::new(T::from_f64(x[0]), T::from_f64(x[1]), T::from_f64(x[2]));
        let mut pull = if d == [0.0; 2] { UnitVec3::exact_z() } else { UnitVec3::along(v([d[0], d[1], 1.0])) };
        let turned = rng.k(3) == 0;
        if turned {
            let axis = UnitVec3::along(v([rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)]));
            let m = RigidMotion::rotation(axis, T::from_f64(rng.r(0.0, 6.0))).unwrap();
            let Ok(b) = topo::transform_rigid(&body.clone().into_body(), &m) else {
                e5[4] += 1;
                continue;
            };
            let Ok(b) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finished("turned", b, tol()))) else {
                e5[4] += 1;
                continue;
            };
            body = b;
            pull = m.turn(pull);
        }
        if rng.k(2) == 0 {
            pull = -pull;
        }
        let (was, _) = ask::<T>(&body, pull, true);
        let (now, said) = ask::<T>(&body, pull, false);
        slow = slow.max(now.secs);
        slow_off = slow_off.max(was.secs);
        e5[now.said] += 1;
        let id = format!("case {case} seed {seed} {} eps {e:e} {name}: {what}, by {by:?} turn {turn:e} scale {scale} d {d:?} turned {turned}", T::LANE);
        if now.secs > var("RV_SLOW", 1.0) {
            println!("SLOW {id}: {:.2} s, without the sides {:.3} s, answers {} was {}, {} sides", now.secs, was.secs, now.said, was.said, c.len());
        }
        if was.said != 2 && was.said != now.said {
            lost += 1;
            println!("CHANGED {id}: {} to {}", was.said, now.said);
        }
        if was.said == 2 && now.said == 0 {
            e5[3] += 1;
        }
        match said {
            Release::Proven => {
                let w = oracle.widest(&mut rng, 1500);
                near_all.push((w, was.said == 2));
                nearest = nearest.max(w);
                if w > 1.0 {
                    wrong += 1;
                    println!("WRONG PROOF {id}: a disc of {w} eps");
                }
            }
            Release::Refuted(u) => {
                let (gap, reach) = (mid(u.gap), mid(u.reach));
                let w = oracle.widest(&mut rng, 800);
                if gap <= 9.99 * e || reach <= 9.99 * e || w <= 1.0 {
                    println!("REFUTED, LOOK {id}: gap {gap:e} reach {reach:e}, widest found {w}");
                    wrong += 1;
                }
            }
            Release::NotDecided { .. } => {}
        }
    }
    println!("{} eps {e:e} seed {seed}: wrong {wrong}, changed {lost}, nearest proof {nearest}, slowest {slow:.3} s, without the sides {slow_off:.3} s", T::LANE);
    println!("  columns: proven refuted open | proven by the sides | not built");
    for (k, v) in &tally {
        println!("  {k}: {} {} {} | {} | {}", v[0], v[1], v[2], v[3], v[4]);
    }
    let by_sides: Vec<f64> = near_all.iter().filter(|x| x.1).map(|x| x.0).collect();
    let mut h = [0usize; 6];
    for w in &by_sides {
        h[((w * 5.0) as usize).min(5)] += 1;
    }
    println!("  widest disc in proofs by the sides, by fifths of eps: {h:?}");
    assert_eq!((wrong, lost), (0, 0));
}

#[test]
fn probe_bodies() {
    match std::env::var("RV_LANE").as_deref() {
        Ok("interval") => many::<Interval>(),
        _ => many::<f64>(),
    }
}

/// How long combs, gears and plates of many bosses take, with and without.
#[test]
fn probe_times() {
    let square = |s: f64| rect(-s, s, -s, s);
    let row = |name: String, solids: Vec<S>, d: P2| {
        let mut all: Option<Body<f64>> = None;
        for s in &solids {
            let b = made::<f64>(s).unwrap();
            match &mut all {
                None => all = Some(b.into_body()),
                Some(a) => drop(topo::graft_disjoint(a, &b).unwrap()),
            }
        }
        let body = finished("the part", all.unwrap(), tol());
        let pull = UnitVec3::along(Vec3::new(d[0], d[1], 1.0));
        let (was, _) = ask(&body, pull, true);
        let (now, _) = ask(&body, pull, false);
        let s = ["proven", "refuted", "open"];
        println!("{name}: without {} {:.3} s, with {} {:.3} s", s[was.said], was.secs, s[now.said], now.secs);
    };
    let which = std::env::var("RV_T").unwrap_or_default();
    let max = var("RV_MAX", 800.0) as usize;
    for sides in [50, 200, 800].into_iter().filter(|s| *s <= max) {
        for (name, c) in [("comb", comb(sides / 4)), ("gear", gear(sides))] {
            if which.contains('b') {
                row(format!("{name} of {} boss", c.len()), vec![with(prism(square(1.0), 0.3, 0.6), prism(c.clone(), -0.1, 1.0))], [0.0; 2]);
            }
            if which.contains('p') {
                row(format!("{name} of {} pocket", c.len()), vec![less(less(prism(square(1.0), 0.0, 1.0), prism(c.clone(), 0.7, 1.5)), prism(c.clone(), -0.5, 0.3))], [0.0; 2]);
            }
            for by in [0.05, 3.0] {
                if which.contains('o') {
                    row(format!("{name} of {} over its hole, off by {by} eps", c.len()), vec![less(prism(square(1.0), 0.0, 0.3), prism(c.clone(), -0.5, 0.7)), prism(moved(&c, [by * eps(), 0.0], 0.0, 1.0), 0.7, 1.0)], [0.0; 2]);
                }
                if which.contains('l') {
                    row(format!("{name} of {} boss leaned by {by} eps", c.len()), vec![with(prism(square(1.0), 0.3, 0.6), prism(c.clone(), -0.1, 1.0))], [by * eps(), 0.0]);
                }
            }
        }
    }
    if which.contains('m') {
        // many L posts through one plate
        let l = poly(&[[-0.6, -0.6], [0.6, -0.6], [0.6, 0.0], [0.0, 0.0], [0.0, 0.6], [-0.6, 0.6]]);
        for n in [2, 3, 5, 8, 12] {
            if n * n * 6 > max {
                break;
            }
            let h = n as f64;
            let mut plate = prism(square(h), 0.3, 0.6);
            let mut holed = prism(square(h), 0.3, 0.6);
            for i in 0..n {
                for j in 0..n {
                    let c = moved(&l, [2.0 * i as f64 - h + 1.0, 2.0 * j as f64 - h + 1.0], 0.0, 1.0);
                    plate = with(plate, prism(c.clone(), -0.1, 1.0));
                    holed = less(less(holed, prism(c.clone(), 0.5, 0.9)), prism(c, 0.0, 0.4));
                }
            }
            row(format!("{} L bosses through a plate", n * n), vec![plate], [0.0; 2]);
            row(format!("{} L pockets in both sides", n * n), vec![holed], [0.0; 2]);
        }
    }
}

/// An outline with rounded corners a small part of ε off its hole, beside the
/// same with sharp ones.
#[test]
fn probe_round_off() {
    fn go<T: Lane>() {
        let l = [[-0.6, -0.6], [0.6, -0.6], [0.6, 0.0], [0.0, 0.0], [0.0, 0.6], [-0.6, 0.6]];
        let r = |mut only: Vec<usize>| {
            let mut rng = R(5);
            only.sort();
            let all = round(&l, 0.1, &mut rng, 1.0);
            let _ = only;
            all
        };
        let one = {
            // one rounded corner alone
            let mut c = poly(&l);
            c.splice(1..2, [([0.5, -0.6], 0.414_213_562_373_095_1), ([0.6, -0.5], 0.0)]);
            c
        };
        for (name, c) in [("a sharp L", poly(&l)), ("an L with one round corner", one), ("a round L", r(vec![]))] {
            for by in [0.0, 0.001, 0.003, 0.01, 0.03, 0.1, 0.3] {
                for how in ["post over its hole", "boss leaned"] {
                    let v = by * eps();
                    let (solids, d) = if how == "boss leaned" {
                        (vec![with(prism(rect(-1.0, 1.0, -1.0, 1.0), 0.3, 0.6), prism(c.clone(), -0.1, 1.0))], [v, 0.0])
                    } else {
                        (vec![less(prism(rect(-1.0, 1.0, -1.0, 1.0), 0.0, 0.3), prism(c.clone(), -0.5, 0.7)), prism(moved(&c, [0.8 * v, 0.6 * v], 0.0, 1.0), 0.7, 1.0)], [0.0; 2])
                    };
                    let mut all: Option<Body<T>> = None;
                    for s in &solids {
                        let b = made::<T>(s).unwrap();
                        match &mut all {
                            None => all = Some(b.into_body()),
                            Some(a) => drop(topo::graft_disjoint(a, &b).unwrap()),
                        }
                    }
                    let body = finished("the part", all.unwrap(), tol());
                    let f = T::from_f64;
                    let pull = UnitVec3::along(Vec3::new(f(d[0]), f(d[1]), f(1.0)));
                    let (was, _) = ask::<T>(&body, pull, true);
                    let (now, _) = ask::<T>(&body, pull, false);
                    let w = Oracle { solids, d }.widest(&mut R(9), 1500);
                    let s = ["proven", "refuted", "open"];
                    println!("{} {name}, {how}, off by {by} eps: {} in {:.3} s, without the sides {} in {:.3} s; widest disc found {w:.4} eps", T::LANE, s[now.said], now.secs, s[was.said], was.secs);
                }
            }
        }
    }
    go::<f64>();
    if var("RV_BOTH", 0.0) > 0.0 {
        go::<Interval>();
    }
}

/// A triangle post under a round one that is wider all round, the middles of
/// the triangle's sides on chords of the pieces of the round one's edge.
#[test]
fn probe_on_a_chord() {
    let mut rng = R(0x1234_5678_9ABC_DEF1 + var("RV_SEED", 0.0) as u64);
    let pull = UnitVec3::exact_z();
    let begun = Instant::now();
    let (mut discs, mut hist, mut shown) = (0, [0u32; 4], 0);
    while begun.elapsed().as_secs_f64() < var("RV_SECS", 60.0) && shown < 5 {
        discs += 1;
        let (o, r) = ([rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)], rng.r(0.3, 1.0));
        let disc = prism(vec![([o[0] - r, o[1]], 1.0), ([o[0] + r, o[1]], 1.0)], 0.7, 1.0);
        let round = made::<f64>(&disc).unwrap();
        let (axes, faces) = topo::review_edges(&round, pull, band(), tol());
        // One flat face's edge, and which are read of it.
        let pieces = &faces[0];
        let out = |at: &[P2]| topo::review_holds(&round, pull, band(), tol(), at)[0].iter().map(|x| *x == Some(false)).collect::<Vec<_>>();
        for _ in 0..6 {
            // A corner of the pieces, and the chords from it both ways.
            let k = rng.k(pieces.len());
            let n = pieces.len();
            let ([w, p], [_, q]) = (pieces[k].0, pieces[(k + 1) % n].0);
            if hyp(p, pieces[(k + 1) % n].0[0]) > 1e-9 {
                continue;
            }
            let on = |to: P2, u: f64| [p[0] + u * (to[0] - p[0]), p[1] + u * (to[1] - p[1])];
            // The angle at the corner is 135 degrees; the triangle's own shape
            // is as in the plane, in the two chords' directions.
            let (h, g) = (rng.r(0.1, 0.2), rng.r(0.04, 0.08));
            let u0 = rng.r(h + 0.05, 0.4);
            let mut seek = |to: P2, c: f64| -> Option<P2> {
                let at: Vec<P2> = (0..4000).map(|_| on(to, rng.r(c - 0.01, c + 0.01))).collect();
                out(&at).iter().position(|x| *x).map(|i| at[i])
            };
            let (Some(m1), Some(m2), Some(m3)) = (seek(w, (u0 - g) / 2.0), seek(w, (u0 + g) / 2.0), seek(q, h)) else { continue };
            let mix = |a: P2, b: P2, c: P2| [a[0] + (b[0] - c[0]), a[1] + (b[1] - c[1])];
            let c = [mix(m1, m2, m3), mix(m1, m3, m2), mix(m3, m2, m1)];
            // Out of the frame, whose axes are two of the world's.
            let world = c.map(|x| [x[0] * axes[0][0] + x[1] * axes[1][0], x[0] * axes[0][1] + x[1] * axes[1][1]]);
            let turn = (world[1][0] - world[0][0]) * (world[2][1] - world[0][1]) - (world[1][1] - world[0][1]) * (world[2][0] - world[0][0]);
            let world = if turn > 0.0 { world } else { [world[0], world[2], world[1]] };
            let post = prism(poly(&world), 0.0, 0.3);
            let Ok(Some(low)) = std::panic::catch_unwind(|| made::<f64>(&post)) else { continue };
            let middles: Vec<P2> = topo::review_edges(&low, pull, band(), tol()).1[0].iter().map(|e| e.1).collect();
            let read = out(&middles).iter().filter(|x| **x).count();
            hist[read.min(3)] += 1;
            if read < 3 {
                continue;
            }
            shown += 1;
            let mut all = made::<f64>(&disc).unwrap().into_body();
            topo::graft_disjoint(&mut all, &low).unwrap();
            let body = finished("the part", all, tol());
            let all_in = world.iter().all(|x| hyp(*x, o) < r);
            println!("a triangle {world:?} under a round post of {r:?} about {o:?}, all of it under it {all_in}");
            for pull in [pull, -pull] {
                let (was, _) = ask::<f64>(&body, pull, true);
                let (now, said) = ask::<f64>(&body, pull, false);
                println!("  without the sides {}, with them {}: {}", was.said, now.said, format!("{said:?}").chars().take(200).collect::<String>());
            }
        }
    }
    println!("{discs} discs, triangles by how many middles are misread {hist:?}");
}
