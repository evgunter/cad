//! Reviewer probe: parallel walls, marched pairs and cones counted against counts of its own.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
use geom::Surface;
use geom_brep::{ClassCarrier, ComponentShape, ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
    fn pick(&mut self, v: &[f64]) -> f64 {
        v[(self.next() * v.len() as f64) as usize]
    }
}
fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
#[derive(Clone, Copy, Debug)]
struct W {
    o: Point3<f64>,
    a: Vec3<f64>,
    u: Vec3<f64>,
    s: [f64; 2],
    round: bool,
}
impl W {
    fn v(&self) -> Vec3<f64> {
        self.a.cross(self.u)
    }
    fn surf(&self) -> Surface<f64> {
        let frame = geom::Frame::new(self.o, self.a, self.u);
        if self.round {
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(self.s[0], Tol::witness()),
            }
        } else {
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(self.s[0], self.s[1], Tol::witness()),
            }
        }
    }
    fn at(&self, t: f64) -> Point3<f64> {
        self.o + self.u * (self.s[0] * t.cos()) + self.v() * (self.s[1] * t.sin())
    }
    fn form(&self, p: Point3<f64>) -> f64 {
        let q = p - self.o;
        (q.dot(self.u) / self.s[0]).powi(2) + (q.dot(self.v()) / self.s[1]).powi(2) - 1.0
    }
    /// first order distance
    fn off(&self, p: Point3<f64>) -> f64 {
        let q = p - self.o;
        let (x, y) = (q.dot(self.u), q.dot(self.v()));
        self.form(p) / (2.0 * (x / self.s[0].powi(2)).hypot(y / self.s[1].powi(2)))
    }
}
/// Sign changes of g round the turn, its extrema refined first: (crossings, least |extremum|).
fn turn(g: &dyn Fn(f64) -> f64, n: usize) -> (usize, f64) {
    let h = TAU / n as f64;
    let v: Vec<f64> = (0..n).map(|k| g(0.0371 + h * k as f64)).collect();
    let mut seq = vec![];
    let mut least = f64::MAX;
    for k in 0..n {
        let (p, c, q) = (v[(k + n - 1) % n], v[k], v[(k + 1) % n]);
        if (c - p) * (q - c) <= 0.0 {
            let s = if c >= p { 1.0 } else { -1.0 };
            let (mut lo, mut hi) = (0.0371 + h * (k as f64 - 1.0), 0.0371 + h * (k as f64 + 1.0));
            for _ in 0..80 {
                let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if s * g(a) < s * g(b) { lo = a } else { hi = b }
            }
            let e = g(0.5 * (lo + hi));
            let e = if s * e > s * c { e } else { c };
            least = least.min(e.abs());
            seq.push(e);
        }
    }
    let m = seq.len();
    (
        (0..m)
            .filter(|&i| (seq[i] < 0.0) != (seq[(i + 1) % m] < 0.0))
            .count(),
        least,
    )
}
#[test]
fn abreast() {
    let eps = Tol::witness().eps();
    let (n, seed): (usize, u64) = (env("RB_N", 4000), env("RB_SEED", 1));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut worst: Vec<(f64, String)> = vec![];
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let a = g.unit();
        let u0 = a.cross(g.unit()).normalize();
        let ratio = |g: &mut Rng| g.pick(&[1.0, 1.0 + 1e-6, 1.001, 1.3, 2.0, 5.0, 30.0, 100.0]);
        let q1 = ratio(&mut g);
        let sz = g.r(0.3, 1.0);
        let phi = g.r(0.0, TAU);
        let ax = |t: f64| u0 * t.cos() + a.cross(u0) * t.sin();
        let mut w1 = W {
            o: Point3::origin() + g.unit() * g.r(0.0, 2.0),
            a,
            u: ax(phi),
            s: [sz, sz / q1],
            round: false,
        };
        if g.next() < 0.5 {
            w1.s.swap(0, 1)
        }
        let gap = g.pick(&[0.0, 1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1e3, 1e4, 1e5])
            * eps
            * if g.next() < 0.5 { 1.0 } else { -1.0 };
        let kind = (g.next() * 6.0) as u32;
        let mut w2 = w1;
        let what;
        match kind {
            0 | 1 => {
                // tangent at a point from outside / inside, by gap along the normal
                let q2 = ratio(&mut g);
                let r2 = sz * g.pick(&[0.05, 0.3, 0.9, 1.0, 1.2, 4.0]);
                w2 = W {
                    o: w1.o,
                    a,
                    u: ax(g.r(0.0, TAU)),
                    s: [r2, r2 / q2],
                    round: g.next() < 0.3,
                };
                if w2.round {
                    w2.s[1] = w2.s[0]
                }
                let (t1, _) = (g.pick(&[0.0, PI / 2.0, 0.4, 2.0, 1.5]), 0);
                let p = w1.at(t1);
                let nrm = (w1.u * (t1.cos() / w1.s[0]) + w1.v() * (t1.sin() / w1.s[1])).normalize();
                let side = if kind == 0 { -1.0 } else { 1.0 };
                let d = nrm * side;
                let (x, y) = (d.dot(w2.u) * w2.s[0], d.dot(w2.v()) * w2.s[1]);
                let t2 = y.atan2(x);
                let rel = w2.at(t2) - w2.o;
                w2.o = p - rel + nrm * gap;
                what = format!("touch {}", if kind == 0 { "out" } else { "in" });
            }
            2 => {
                // nearly the same section, moved, turned or scaled a little
                let k = g.pick(&[3.0, 30.0, 300.0, 3e3, 1e5]) * eps;
                match (g.next() * 4.0) as u32 {
                    0 => w2.o = w1.o + ax(g.r(0.0, TAU)) * k,
                    1 => {
                        let t = k / (sz * (1.0 - 1.0 / q1).max(1e-3));
                        w2.u = w1.u * t.cos() + w1.v() * t.sin()
                    }
                    2 => w2.s = [w1.s[0] + k * g.r(-1.0, 1.0), w1.s[1] + k * g.r(-1.0, 1.0)],
                    _ => {
                        w2.o = w1.o + ax(g.r(0.0, TAU)) * k;
                        w2.s[0] += k * g.r(-1.0, 1.0);
                        let t = k * g.r(-1.0, 1.0);
                        w2.u = w1.u * t.cos() + w1.v() * t.sin()
                    }
                }
                what = format!("near {k:e}");
            }
            3 => {
                let t = g.pick(&[0.01, 0.3, PI / 2.0, 1.0]);
                w2.u = w1.u * t.cos() + w1.v() * t.sin();
                w2.o = w1.o + ax(g.r(0.0, TAU)) * g.pick(&[0.0, 1e-7, 1e-3]);
                what = "turned".into();
            }
            _ => {
                let q2 = ratio(&mut g);
                let r2 = sz * g.r(0.1, 2.0);
                w2 = W {
                    o: w1.o + ax(g.r(0.0, TAU)) * g.r(0.0, 2.0) * sz,
                    a,
                    u: ax(g.r(0.0, TAU)),
                    s: [r2, r2 / q2],
                    round: g.next() < 0.3,
                };
                if w2.round {
                    w2.s[1] = w2.s[0]
                }
                what = "any".into();
            }
        }
        if w1.s.iter().chain(&w2.s).any(|s| *s < 1e-3) {
            continue;
        }
        w2.o = w2.o + a * g.r(-1.0, 1.0);
        if g.next() < 0.5 {
            w2.a = -w2.a;
        }
        // a tilt inside the band's zero over the region
        let tilt = if env("RB_TILT", 0) == 1 {
            g.pick(&[0.0, 0.1, 0.5]) * eps / 6.0
        } else {
            0.0
        };
        if tilt > 0.0 {
            w2.a = (w2.a + w2.u * tilt).normalize();
            w2.u = (w2.u - w2.a * w2.a.dot(w2.u)).normalize();
        }
        if g.next() < 0.5 {
            std::mem::swap(&mut w1, &mut w2);
        }
        // own count, on the common plane, metres to first order
        let f12 = |t: f64| w2.off(w1.at(t));
        let f21 = |t: f64| w1.off(w2.at(t));
        let (n1, m1) = turn(&f12, 20_000);
        let (n2, m2) = turn(&f21, 20_000);
        let near = m1.min(m2);
        let (sa, sb) = (w1.surf(), w2.surf());
        let ball = ExtentBall::fixture(Point3::origin(), 6.0);
        let got = catch_unwind(AssertUnwindSafe(|| {
            geom_brep::pair_section(&sa, &sb, Some(ball), None::<geom_core::NoLane>, band())
        }));
        let key = match got {
            Err(_) => {
                println!("PANIC {i} {what} {w1:?} {w2:?}");
                "PANIC".into()
            }
            Ok(Ok(SectionRead::Built(s))) => {
                let c = s.counted().unwrap();
                let k = c
                    .iter()
                    .filter(|c| c.shape != ComponentShape::Point)
                    .count();
                let pts = c.len() - k;
                for r in c.iter() {
                    if let ClassCarrier::Span { curve, span } = &r.carrier {
                        for t in [span.0, 0.5 * (span.0 + span.1), span.1] {
                            let p = curve.eval(t);
                            let o = w1.off(p).abs().max(w2.off(p).abs());
                            if o > eps {
                                println!("OFF {i} {what} {o:e}");
                            }
                        }
                    }
                }
                if n1 != n2 {
                    println!("own {i} {n1} {n2} near {near:e} {what} kernel {k}");
                }
                if k != n1 && k != n2 {
                    println!(
                        "WRONG {i} {what} kernel {k}+{pts} own {n1}/{n2} near {near:e} {w1:?} {w2:?}"
                    );
                    format!("WRONG {k} for {n1}")
                } else if near < eps && k == n1 && !(w1.round && w2.round) {
                    println!("COUNTED UNDER EPS {i} {what} {k} near {near:e} tilt {tilt:e}");
                    "counted under eps".into()
                } else {
                    format!("ok {k}")
                }
            }
            Ok(Ok(_)) => "elsewhere".into(),
            Ok(Err(e)) => {
                let e = format!("{e:?}").chars().take(28).collect::<String>();
                worst.push((
                    near / eps,
                    format!("{i} {what} n {n1} {e} q {:?} {:?}", w1.s, w2.s),
                ));
                format!("refused {e}")
            }
        };
        *tally.entry(key).or_default() += 1;
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for w in worst.iter().take(12) {
        println!("refused at near/eps {:.3e}: {}", w.0, w.1);
    }
}
/// Rulings of the wall on a sphere: own loop count.
fn sphere_loops(w: &W, c: Point3<f64>, r: f64) -> (usize, f64) {
    let f = |t: f64| {
        let q = w.at(t) - c;
        (q - w.a * q.dot(w.a)).norm() - r
    };
    let (n, m) = turn(&f, 20_000);
    if n == 0 {
        (if f(0.0) < 0.0 { 2 } else { 0 }, m)
    } else {
        (n / 2, m)
    }
}
fn uf(p: &mut Vec<u32>, mut x: u32) -> u32 {
    while p[x as usize] != x {
        p[x as usize] = p[p[x as usize] as usize];
        x = p[x as usize];
    }
    x
}
/// Zero-contour components of f on an n x m periodic grid.
fn torus_loops(f: &dyn Fn(f64, f64) -> f64, n: usize, m: usize) -> usize {
    let v: Vec<bool> = (0..n * m)
        .map(|k| {
            f(
                TAU * (k / m) as f64 / n as f64 + 0.01,
                TAU * (k % m) as f64 / m as f64 + 0.013,
            ) < 0.0
        })
        .collect();
    // edges: horizontal (i,j)-(i,j+1) id 2k, vertical id 2k+1
    let id = |i: usize, j: usize| (i % n) * m + j % m;
    let mut p: Vec<u32> = (0..(2 * n * m) as u32).collect();
    let mut on = vec![false; 2 * n * m];
    for i in 0..n {
        for j in 0..m {
            let c = [
                v[id(i, j)],
                v[id(i, j + 1)],
                v[id(i + 1, j + 1)],
                v[id(i + 1, j)],
            ];
            let e = [
                2 * id(i, j),
                2 * id(i, j + 1) + 1,
                2 * id(i + 1, j),
                2 * id(i, j) + 1,
            ];
            let cut: Vec<usize> = (0..4)
                .filter(|&k| c[k] != c[(k + 1) % 4])
                .map(|k| e[k])
                .collect();
            for &x in &cut {
                on[x] = true;
            }
            let join = |p: &mut Vec<u32>, a: usize, b: usize| {
                let (x, y) = (uf(p, a as u32), uf(p, b as u32));
                p[x as usize] = y;
            };
            if cut.len() == 2 {
                join(&mut p, cut[0], cut[1])
            }
            if cut.len() == 4 {
                let mid = {
                    let (x, y) = (
                        TAU * (i as f64 + 0.5) / n as f64 + 0.01,
                        TAU * (j as f64 + 0.5) / m as f64 + 0.013,
                    );
                    f(x, y) < 0.0
                };
                if mid == c[0] {
                    join(&mut p, e[0], e[1]);
                    join(&mut p, e[2], e[3])
                } else {
                    join(&mut p, e[3], e[0]);
                    join(&mut p, e[1], e[2])
                }
            }
        }
    }
    (0..2 * n * m)
        .filter(|&k| on[k] && uf(&mut p, k as u32) == k as u32)
        .count()
}
fn ellipse_wall(g: &mut Rng, qs: &[f64]) -> W {
    let a = g.unit();
    let u = a.cross(g.unit()).normalize();
    let q = g.pick(qs);
    let s = g.r(0.4, 1.0);
    let mut w = W {
        o: Point3::origin() + g.unit() * g.r(0.0, 1.0),
        a,
        u,
        s: [s, s / q],
        round: env("RB_ROUND", 0) == 1,
    };
    if w.round {
        w.s[1] = w.s[0]
    }
    if g.next() < 0.5 {
        w.s.swap(0, 1)
    }
    w
}
fn carried_check(
    s: &geom_brep::PairSection<f64>,
    on: &dyn Fn(Point3<f64>) -> f64,
) -> Result<(usize, usize, f64), String> {
    let c = s
        .carry(Some(SsiLane::marched()), band())
        .map_err(|e| format!("{e:?}"))?;
    let mut worst: f64 = 0.0;
    let mut arcs = 0;
    for c in c.components() {
        if c.shape != ComponentShape::Loop {
            arcs += 1;
        }
        let (a, b) = c.span();
        for k in 0..=400 {
            let p = c.carrier().eval(a + (b - a) * k as f64 / 400.0);
            worst = worst.max(on(p) - c.pad);
        }
    }
    Ok((c.components().len(), arcs, worst))
}
#[test]
fn marched() {
    let (n, seed): (usize, u64) = (env("RB_N", 100), env("RB_SEED", 1));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919 + 5);
        if env("RB_ONLY", -1i64) >= 0 && env("RB_ONLY", -1i64) != i as i64 {
            continue;
        }
        let w = ellipse_wall(&mut g, &[1.05, 1.5, 3.0, 8.0, 20.0]);
        let near = |g: &mut Rng, far: f64| {
            let t = g.r(0.0, TAU);
            let p = w.at(t);
            w.o + (p - w.o) * g.pick(&[0.0, 0.5, 1.0, 1.0 + far, 0.2])
                + w.a * g.r(-0.5, 0.5)
                + g.unit() * g.r(0.0, 0.1)
        };
        let big = w.s[0].max(w.s[1]);
        let small = w.s[0].min(w.s[1]);
        let t0 = std::time::Instant::now();
        let ring = g.next() < env("RB_RING", 0.5);
        let (partner, own, margin, what, on): (
            Surface<f64>,
            usize,
            f64,
            String,
            Box<dyn Fn(Point3<f64>) -> f64>,
        ) = if !ring {
            let r = g.pick(&[
                0.3 * small,
                0.99 * small,
                1.05 * small,
                1.5 * small,
                0.5 * big,
                0.98 * big,
                1.05 * big,
                1.6 * big,
            ]);
            let c = near(&mut g, r);
            let (k, m) = sphere_loops(&w, c, r);
            (
                Surface::Sphere {
                    frame: geom::Frame::new(c, Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(r, Tol::witness()),
                },
                k,
                m,
                format!("ball r {r:.3}"),
                Box::new(move |p| ((p - c).norm() - r).abs()),
            )
        } else {
            let mj = big * g.pick(&[0.4, 0.7, 1.0, 1.3, 2.0]);
            let mn = mj * g.pick(&[0.1, 0.3, 0.6, 0.9]);
            let c = near(&mut g, mj);
            let ax = if g.next() < 0.3 {
                (w.a + g.unit() * 0.2).normalize()
            } else {
                g.unit()
            };
            let x = ax.cross(g.unit()).normalize();
            let y = ax.cross(x);
            let pt = move |u: f64, v: f64| {
                c + (x * u.cos() + y * u.sin()) * (mj + mn * v.cos()) + ax * (mn * v.sin())
            };
            let f = |u: f64, v: f64| w.form(pt(u, v));
            let k = torus_loops(&f, 900, 700);
            let k2 = torus_loops(&f, env("RB_G", 1600), env("RB_G", 1601) * 3 / 4 + 1);
            if env("RB_ONLY", -1i64) >= 0 {
                let g: usize = env("RB_G", 1600);
                let mut l: Vec<(f64, f64, f64)> = vec![];
                let val =
                    |i: usize, j: usize| f(TAU * i as f64 / g as f64, TAU * j as f64 / g as f64);
                for i in 0..g {
                    for j in 0..g {
                        let c = val(i, j);
                        let mut lo = 0;
                        let mut n = 0;
                        for (a, b) in [(1, 0), (g - 1, 0), (0, 1), (0, g - 1)] {
                            let _ = n;
                            n += 1;
                            if val((i + a) % g, (j + b) % g) < c {
                                lo += 1
                            }
                        }
                        if (lo == 0 || lo == 4 || (lo == 2 && c.abs() < 1e-4)) && c.abs() < 1e-3 {
                            l.push((c.abs(), i as f64 / g as f64, j as f64 / g as f64))
                        }
                    }
                }
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                println!("critical values {:?}", &l[..l.len().min(8)]);
            }
            (
                Surface::Torus {
                    frame: geom::Frame::new(c, ax, x),
                    ring: geom::RingTorus::fixture(mj, mn, Tol::witness()),
                },
                k2,
                if k == k2 { 1.0 } else { 0.0 },
                format!("ring {mj:.3} {mn:.3}"),
                Box::new(move |p| {
                    let q = p - c;
                    let z = q.dot(ax);
                    let r = (q - ax * z).norm();
                    ((r - mj).hypot(z) - mn).abs()
                }),
            )
        };
        let ws = w.surf();
        let swap = g.next() < 0.5;
        let (a, b) = if swap {
            (&partner, &ws)
        } else {
            (&ws, &partner)
        };
        let got = catch_unwind(AssertUnwindSafe(|| {
            match geom_brep::pair_section(a, b, None, None::<geom_core::NoLane>, band()) {
                Ok(SectionRead::Built(s)) => carried_check(&s, &|p| w.off(p).abs().max(on(p))),
                o => Err(format!("{:?}", o.err())),
            }
        }));
        let secs = t0.elapsed().as_secs_f64();
        let key = match got {
            Err(_) => {
                println!("PANIC {i} {what} {w:?}");
                "PANIC".into()
            }
            Ok(Ok((k, arcs, worst))) => {
                if worst > 1e-9 {
                    println!("OFF {i} {what} {worst:e}")
                }
                if k != own || arcs > 0 {
                    println!("WRONG {i} {what} kernel {k} own {own} margin {margin:e} {w:?}");
                    "WRONG".into()
                } else {
                    format!("ok {} {k}", if ring { "ring" } else { "ball" })
                }
            }
            Ok(Err(e)) => {
                let e: String = e.chars().take(150).collect();
                println!(
                    "refused {i} {what} q {:.2} own {own} margin {margin:e} {secs:.0}s {e}",
                    big / small
                );
                format!("refused {}", e.chars().take(40).collect::<String>())
            }
        };
        if secs > 60.0 {
            println!("slow {i} {secs:.0}s {what}")
        }
        *tally.entry(key).or_default() += 1;
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
}
#[test]
fn cones() {
    let eps = Tol::witness().eps();
    let (n, seed, carry): (usize, u64, usize) =
        (env("RB_N", 2000), env("RB_SEED", 1), env("RB_CARRY", 0));
    let only: i64 = env("RB_ONLY", -1);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        if only >= 0 && only != i as i64 {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919 + 11);
        let w = ellipse_wall(&mut g, &[1.0 + 1e-6, 1.05, 1.5, 3.0, 8.0, 40.0]);
        let big = w.s[0].max(w.s[1]);
        let half = g.pick(&[0.02, 0.1, 0.4, 0.8, 1.2, 1.5]);
        // aim at a point of the section
        let aim = w.o + (w.at(g.r(0.0, TAU)) - w.o) * g.r(0.0, 1.1);
        let ax = match (g.next() * 5.0) as u32 {
            0 => w.a,
            1 => (w.a + g.unit() * 0.1).normalize(),
            2 => w.a.cross(g.unit()).normalize(),
            _ => g.unit(),
        };
        let mut place = (g.next() * 5.0) as u32;
        if env::<u32>("RB_HARD", 0) == 1 {
            place = 5 + i as u32 % 5;
        }
        let side = if place >= 5 {
            ax0_side(w.a, &mut g)
        } else {
            w.a
        };
        let ax = match place {
            7 => w.a * half.cos() + side * half.sin(),
            8 => w.a * (half + 1e-7).cos() + side * (half + 1e-7).sin(),
            _ => ax,
        };
        let apex = match place {
            0 => aim,
            1 => w.o + (aim - w.o) * 0.3,
            2 => aim - ax * 40.0 * big,
            5 => {
                let e = ax.cross(g.unit()).normalize();
                aim - (ax * half.cos() + e * half.sin()) * (g.pick(&[1e3, 1e4, 1e5]) * big)
            }
            6 => w.o + w.a * (g.r(-1.0, 1.0) * big),
            7 | 8 => {
                aim - (w.a * half.cos() + side * half.sin()) * 0.0 - side * (g.r(0.0, 2.0) * big)
            }
            9 => w.o + w.a * (g.r(1.0, 5.0) * big) + (aim - w.o) * 1e-3,
            3 => w.at(1.0) + (w.at(1.0) - w.o) * g.pick(&[1e-6, 1e-4, 1e-2, -1e-4]),
            _ => aim - ax * g.r(0.5, 3.0) * big,
        };
        let x = ax.cross(g.unit()).normalize();
        let y = ax.cross(x);
        let centre = aim + g.unit() * g.r(0.0, 0.5) * big;
        let rad = big * g.r(2.0, 6.0);
        let ball = ExtentBall::fixture(centre, rad);
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(apex, ax, x),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        // own: roots on each ruling
        let uv = |q: Vec3<f64>| (q.dot(w.u) / w.s[0], q.dot(w.v()) / w.s[1]);
        let dir = |phi: f64| ax * half.cos() + (x * phi.cos() + y * phi.sin()) * half.sin();
        let (px, py) = uv(apex - w.o);
        let disc = |phi: f64| {
            let (dx, dy) = uv(dir(phi));
            1.0 - (px * dy - py * dx).powi(2) / (dx * dx + dy * dy)
        };
        // a far apex: the turn stretched about the ruling aimed at
        let (phi0, kap) = if place == 5 {
            let q = aim - apex;
            (
                q.dot(y).atan2(q.dot(x)),
                (4.0 * big / (q.norm() * half.sin())).min(1.0),
            )
        } else {
            (0.0, 1.0)
        };
        let map = |s: f64| {
            if kap == 1.0 {
                s
            } else {
                let t = (s - PI).rem_euclid(TAU) - PI;
                phi0 + 2.0 * (kap * (0.5 * t).tan()).atan()
            }
        };
        let disc0 = disc;
        let disc = |s: f64| disc0(map(s));
        let root = |s0: f64, s: f64| {
            let phi = map(s0);
            let d = dir(phi);
            let (dx, dy) = uv(d);
            let a = dx * dx + dy * dy;
            let b = px * dx + py * dy;
            let q = (a - (px * dy - py * dx).powi(2)).max(0.0).sqrt();
            apex + d * ((-b + s * q) / a)
        };
        let m = 20_000usize;
        let h = TAU / m as f64;
        let v: Vec<f64> = (0..m).map(|k| disc(h * (k as f64 + 0.3))).collect();
        let (cross, margin) = turn(&disc, m);
        let mut loops: Vec<Vec<Point3<f64>>> = vec![];
        if v.iter().all(|x| *x > 0.0) {
            for s in [1.0, -1.0] {
                loops.push((0..m).map(|k| root(h * (k as f64 + 0.3), s)).collect());
            }
        } else {
            for k in 0..m {
                if v[k] > 0.0 && v[(k + m - 1) % m] <= 0.0 {
                    let mut len = 1;
                    while v[(k + len) % m] > 0.0 {
                        len += 1
                    }
                    let end = |mut i: f64, mut j: f64| {
                        for _ in 0..60 {
                            let c = 0.5 * (i + j);
                            if disc(c) > 0.0 { i = c } else { j = c }
                        }
                        i
                    };
                    let (t0, t1) = (
                        end(h * (k as f64 + 0.3), h * (k as f64 - 0.7)),
                        end(h * ((k + len) as f64 - 0.7), h * ((k + len) as f64 + 0.3)),
                    );
                    let pt = |j: usize| {
                        0.5 * (t0 + t1) - 0.5 * (t1 - t0) * (PI * j as f64 / m as f64).cos()
                    };
                    let mut l: Vec<_> = (0..=m).map(|j| root(pt(j), 1.0)).collect();
                    l.extend((1..m).rev().map(|j| root(pt(j), -1.0)));
                    loops.push(l);
                }
            }
        }
        let _ = cross;
        let (mut whole, mut arcs, mut graze) = (0, 0, f64::MAX);
        for l in &loops {
            let d: Vec<f64> = l.iter().map(|p| (*p - centre).norm() - rad).collect();
            let k = d.len();
            let c = (0..k)
                .filter(|&j| (d[j] < 0.0) != (d[(j + 1) % k] < 0.0))
                .count();
            if c == 0 {
                if d[0] < 0.0 {
                    whole += 1
                }
            } else {
                arcs += c / 2
            }
            for j in 0..k {
                let (p, q) = (d[(j + k - 1) % k], d[(j + 1) % k]);
                if (d[j] - p) * (q - d[j]) <= 0.0 {
                    graze = graze.min(d[j].abs())
                }
            }
        }
        let what = format!(
            "half {half} place {place} q {:.3} loops {} margin {margin:.2e} graze {graze:.2e}",
            big / w.s[0].min(w.s[1]),
            loops.len()
        );
        let ws = w.surf();
        let (a, b) = if g.next() < 0.5 {
            (&cone, &ws)
        } else {
            (&ws, &cone)
        };
        let t0 = std::time::Instant::now();
        let got = catch_unwind(AssertUnwindSafe(|| {
            match geom_brep::pair_section(a, b, Some(ball), None::<geom_core::NoLane>, band()) {
                Ok(SectionRead::Built(s)) => {
                    let c = s.counted().map(|c| {
                        (
                            c.iter().filter(|c| c.shape == ComponentShape::Loop).count(),
                            c.iter()
                                .filter(|c| matches!(c.shape, ComponentShape::Open { .. }))
                                .count(),
                            c.iter()
                                .filter(|c| c.shape == ComponentShape::Point)
                                .count(),
                        )
                    });
                    let r = if i < carry || only >= 0 {
                        Some(carried_check(&s, &|p| {
                            let q = p - apex;
                            let z = q.dot(ax);
                            let r = (q - ax * z).norm();
                            w.off(p)
                                .abs()
                                .max((r * half.cos() - z.abs() * half.sin()).abs())
                        }))
                    } else {
                        None
                    };
                    Ok((c, s.nodes().len(), r))
                }
                Ok(_) => Err("elsewhere".into()),
                Err(e) => Err(format!("{e:?}")),
            }
        }));
        let secs = t0.elapsed().as_secs_f64();
        let key: String = match got {
            Err(_) => {
                println!("PANIC {i} {what}");
                "PANIC".into()
            }
            Ok(Err(e)) => {
                let e: String = e.chars().take(env("RB_WIDE", 170)).collect();
                if margin > 1e4 * eps && graze > 1e4 * eps && place != 3 {
                    println!("refused {i} {what}: {e}")
                }
                format!("refused {}", e.chars().take(30).collect::<String>())
            }
            Ok(Ok((None, ..))) => "not counted".into(),
            Ok(Ok((Some((l, ar, p)), nodes, r))) => {
                if let Some(Err(e)) = &r {
                    println!(
                        "CARRY {i} {what} {secs:.0}s: {}",
                        e.chars().take(200).collect::<String>()
                    )
                }
                if let Some(Ok((k, _, off))) = &r {
                    if *k != l + ar || *off > 1e-9 {
                        println!("CARRIED {i} {what} {k} of {l}+{ar} off {off:e}")
                    }
                }
                if (l, ar) != (whole, arcs) || p + nodes > 0 {
                    println!(
                        "DIFF {i} {what}: kernel {l} loops {ar} arcs {p} points {nodes} nodes, own {whole} {arcs}"
                    );
                    if margin.min(graze) > 1e-3 {
                        "DIFF".into()
                    } else {
                        "diff near".into()
                    }
                } else {
                    format!(
                        "ok {l} {ar}{}",
                        match r {
                            Some(Ok(_)) => " carried",
                            Some(Err(_)) => " carry refused",
                            None => "",
                        }
                    )
                }
            }
        };
        *tally.entry(key).or_default() += 1;
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
}

fn ax0_side(a: Vec3<f64>, g: &mut Rng) -> Vec3<f64> {
    a.cross(g.unit()).normalize()
}
/// Every extremum of g round the turn: (value, angle), in order.
fn extrema(g: &dyn Fn(f64) -> f64, n: usize, dense: Option<f64>) -> Vec<(f64, f64)> {
    let mut at: Vec<f64> = (0..n).map(|k| 0.0371 + TAU * k as f64 / n as f64).collect();
    if let Some(t) = dense {
        for k in -400..=400 {
            let s = (k as f64) / 400.0;
            at.push((t + 0.3 * s.powi(3) * 1.0 + 1e-9 - 0.0371).rem_euclid(TAU) + 0.0371);
        }
    }
    at.sort_by(|a, b| a.total_cmp(b));
    at.dedup();
    let n = at.len();
    let v: Vec<f64> = at.iter().map(|&t| g(t)).collect();
    let mut out = vec![];
    for k in 0..n {
        let (p, c, q) = (v[(k + n - 1) % n], v[k], v[(k + 1) % n]);
        if (c - p) * (q - c) < 0.0 || (c != p && c == q) {
            let s = if c >= p { 1.0 } else { -1.0 };
            let mut lo = at[(k + n - 1) % n];
            if lo > at[k] {
                lo -= TAU
            }
            let mut hi = at[(k + 1) % n];
            if hi < at[k] {
                hi += TAU
            }
            for _ in 0..80 {
                let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if s * g(a) < s * g(b) { lo = a } else { hi = b }
            }
            let m = 0.5 * (lo + hi);
            let e = g(m);
            if s * e > s * c {
                out.push((e, m))
            } else {
                out.push((c, at[k]))
            }
        }
    }
    out
}
/// Tangent and crossing rulings against own extrema.
#[test]
fn touching() {
    let eps = Tol::witness().eps();
    let (n, seed): (usize, u64) = (env("RB_N", 4000), env("RB_SEED", 1));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut far: f64 = 0.0;
    let mut worst: Vec<(f64, String)> = vec![];
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        if env("RB_ONLY", -1i64) >= 0 && env("RB_ONLY", -1i64) != i as i64 {
            continue;
        }
        let a = g.unit();
        let u0 = a.cross(g.unit()).normalize();
        let ax = |t: f64| u0 * t.cos() + a.cross(u0) * t.sin();
        let ratio =
            |g: &mut Rng| g.pick(&[1.0, 1.0 + 1e-9, 1.0 + 1e-6, 1.001, 1.3, 2.0, 5.0, 30.0]);
        let (q1, sz) = (ratio(&mut g), g.r(0.3, 1.0));
        let mut w1 = W {
            o: Point3::origin() + g.unit() * g.r(0.0, 2.0),
            a,
            u: ax(g.r(0.0, TAU)),
            s: [sz, sz / q1],
            round: q1 == 1.0 && g.next() < 0.5,
        };
        if g.next() < 0.5 {
            w1.s.swap(0, 1)
        }
        let t1 = g.pick(&[0.0, PI / 2.0, PI, 0.4, 2.0, 1.5, 1.57, 1e-4]);
        let gap = g.pick(&[
            0.0, 0.0, 0.3, 0.9, 2.0, 5.0, 9.99, 10.001, 10.01, 10.1, 11.0, 30.0, 100.0, 1e3,
        ]) * eps
            * if g.next() < 0.5 { 1.0 } else { -1.0 };
        let bend = |w: &W, t: f64| {
            w.s[0] * w.s[1] / ((w.s[0] * t.sin()).powi(2) + (w.s[1] * t.cos()).powi(2)).powf(1.5)
        };
        let p = w1.at(t1);
        let nrm = (w1.u * (t1.cos() / w1.s[0]) + w1.v() * (t1.sin() / w1.s[1])).normalize();
        let outside = g.next() < 0.35;
        let k = g.pick(&[
            0.2,
            0.7,
            0.9,
            0.99,
            0.999,
            1.0 - 1e-5,
            1.0 - 1e-8,
            1.0,
            1.0 + 1e-8,
            1.0 + 1e-5,
            1.001,
            1.01,
            1.1,
            1.5,
            4.0,
        ]);
        let twice = g.next() < 0.1 && !outside;
        let q2 = ratio(&mut g);
        let t2 = if g.next() < 0.5 {
            g.pick(&[0.0, PI / 2.0])
        } else {
            g.r(0.0, TAU)
        };
        let mut w2 = W {
            o: w1.o,
            a,
            u: ax(0.0),
            s: [1.0, 1.0 / q2],
            round: q2 == 1.0 && g.next() < 0.7,
        };
        let mut what;
        if twice {
            // about it, both ends
            let r = w1.s[(g.next() * 2.0) as usize];
            w2 = W {
                s: [r + gap, r + gap],
                round: true,
                ..w2
            };
            what = "twice".to_string();
        } else {
            let scale = bend(&w2, t2) / (k * bend(&w1, t1));
            w2.s = [w2.s[0] * scale, w2.s[1] * scale];
            // turn it so that its normal at t2 is the first's, or against it
            let want = if outside { -nrm } else { nrm };
            let (nx, ny) = (t2.cos() / w2.s[0], t2.sin() / w2.s[1]);
            let l = nx.hypot(ny);
            let (nx, ny) = (nx / l, ny / l);
            // u nx + (a x u) ny = want => u = want nx - (a x want) ny
            w2.u = (want * nx - a.cross(want) * ny).normalize();
            let rel = w2.at(t2) - w2.o;
            w2.o = p - rel + nrm * gap;
            what = format!("{} k {k}", if outside { "out" } else { "in" });
        }
        if w1.s.iter().chain(&w2.s).any(|s| *s < 2e-3 || *s > 60.0) {
            continue;
        }
        w2.o = w2.o + a * g.r(-1.0, 1.0);
        if g.next() < 0.5 {
            w2.a = -w2.a;
        }
        let tilt = if env("RB_TILT", 0) == 1 {
            g.pick(&[0.0, 0.1, 0.5]) * eps / 6.0
        } else {
            0.0
        };
        if tilt > 0.0 {
            w2.a = (w2.a + w2.u * tilt).normalize();
            w2.u = (w2.u - w2.a * w2.a.dot(w2.u)).normalize();
        }
        let gate = w1.round && w2.round;
        if g.next() < 0.5 {
            std::mem::swap(&mut w1, &mut w2);
        }
        what = format!(
            "{what} gap {:.3} t1 {t1:.3} q {:?} {:?}",
            gap / eps,
            w1.s,
            w2.s
        );
        if gate {
            continue;
        }
        // read along the lesser wall, on the common plane
        let (one, two) = if w1.s[0].max(w1.s[1]) <= w2.s[0].max(w2.s[1]) {
            (w1, w2)
        } else {
            (w2, w1)
        };
        let dense = {
            let q = p - one.o;
            let (x, y) = (q.dot(one.u) / one.s[0], q.dot(one.v()) / one.s[1]);
            y.atan2(x)
        };
        let ex = extrema(&|t| two.off(one.at(t)), 4000, Some(dense));
        let slack = 0.02 * eps + 1e-15 * 60.0 + 6.0 * tilt;
        let on: Vec<_> = ex.iter().filter(|e| e.0.abs() < eps + slack).collect();
        // a run of extrema on the wall with none off it between is one touch, its reach told
        let flag: Vec<bool> = ex.iter().map(|e| e.0.abs() < eps + slack).collect();
        let ne = ex.len();
        let mut runs = 0;
        let mut reach = 0.0f64;
        for j in 0..ne {
            if flag[j] && !flag[(j + ne - 1) % ne] {
                runs += 1;
                let mut m = j;
                while flag[(m + 1) % ne] && (m + 1) % ne != j {
                    m += 1;
                }
                reach =
                    reach.max((ex[m % ne].1 - ex[j].1).rem_euclid(TAU) * one.s[0].max(one.s[1]));
            }
        }
        let mid = ex
            .iter()
            .filter(|e| e.0.abs() >= eps + slack && e.0.abs() < 10.0 * eps - slack)
            .count();
        let off: Vec<_> = ex.iter().filter(|e| e.0.abs() >= eps + slack).collect();
        let cross = (0..off.len())
            .filter(|&j| off[j].0 * off[(j + 1) % off.len()].0 < 0.0)
            .count();
        let got = catch_unwind(AssertUnwindSafe(|| {
            geom_brep::pair_section(
                &w1.surf(),
                &w2.surf(),
                Some(ExtentBall::fixture(Point3::origin(), 130.0f64.min(6.0))),
                None::<geom_core::NoLane>,
                band(),
            )
        }));
        let class = if mid > 0 {
            "gap"
        } else if reach > 1e-3 * eps.sqrt() + 1e-7 {
            "wide"
        } else if runs == 2 {
            "on2"
        } else if runs == 1 {
            "on1"
        } else if runs > 2 {
            "on3"
        } else {
            "clear"
        };
        let key = match got {
            Err(_) => {
                println!("PANIC {i} {what}");
                "PANIC".to_string()
            }
            Ok(Ok(SectionRead::Built(s))) => {
                let c = s.counted().unwrap();
                let tan = c
                    .iter()
                    .filter(|c| {
                        matches!(
                            c.carrier,
                            ClassCarrier::Unminted(geom_brep::NoCarrier::Tangent)
                        )
                    })
                    .count();
                let k = c.len() - tan;
                let geom_brep::PairPose::CylinderCylinder(pose) = s.pose() else {
                    continue;
                };
                let mut out = 0.0f64;
                for &p in pose.touching() {
                    let d = w1.off(p).abs().max(w2.off(p).abs());
                    if d > 1.1 * eps + slack {
                        println!("OFF {i} {what} by {:.3e} eps", d / eps);
                    }
                    let near = on
                        .iter()
                        .map(|e| {
                            let v = one.at(e.1) - p;
                            (v - one.a * v.dot(one.a)).norm()
                        })
                        .fold(f64::MAX, f64::min);
                    out = out.max(near);
                }
                if class != "wide" && tan > 0 && out < f64::MAX {
                    far = far.max(out);
                    worst.push((out, format!("{i} {what}")));
                }
                if pose.touching().len() != tan {
                    println!("LIST {i} {} {tan}", pose.touching().len());
                }
                if tan != runs || k != cross {
                    println!(
                        "WRONG {i} {class} {what}: kernel {tan} touch {k} cross, own {} and {cross}; reach {reach:.2e} extrema/eps {:?}",
                        runs,
                        ex.iter()
                            .map(|e| format!("{:.3e}@{:.4}", e.0 / eps, e.1))
                            .collect::<Vec<_>>()
                    );
                    format!("{class} WRONG")
                } else {
                    format!("{class} ok {tan} {k}")
                }
            }
            Ok(Ok(_)) => "elsewhere".into(),
            Ok(Err(e)) => {
                let e = format!("{e:?}").chars().take(12).collect::<String>();
                if class == "on1" || class == "on2" || class == "clear" {
                    println!(
                        "REF {i} {class} {what} {e} reach {reach:.1e} least {:.2e}",
                        ex.iter().map(|e| e.0.abs() / eps).fold(f64::MAX, f64::min)
                    );
                }
                format!("{class} refused {e}")
            }
        };
        *tally.entry(key).or_default() += 1;
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for w in worst.iter().take(6) {
        println!("place off {:.3e}: {}", w.0, w.1);
    }
}
