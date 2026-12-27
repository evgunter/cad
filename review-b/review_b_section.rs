//! Reviewer probe: crossing cylinders counted, cut and carried against a count of its own.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
use geom::Surface;
use geom_brep::{ComponentShape, ExtentBall, PairPose, SectionError, SectionRead, SsiLane};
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
/// Own wall: origin, axis, long, across, semis.
#[derive(Clone, Copy, Debug)]
struct W {
    o: Point3<f64>,
    a: Vec3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    s: [f64; 2],
    round: bool,
}
impl W {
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
        self.o + self.u * (self.s[0] * t.cos()) + self.v * (self.s[1] * t.sin())
    }
    fn form(&self, p: Point3<f64>) -> f64 {
        let q = p - self.o;
        (q.dot(self.u) / self.s[0]).powi(2) + (q.dot(self.v) / self.s[1]).powi(2) - 1.0
    }
    /// distance to first order, near the wall
    fn off(&self, p: Point3<f64>) -> f64 {
        let q = p - self.o;
        let (x, y) = (q.dot(self.u), q.dot(self.v));
        self.form(p) / (2.0 * (x / self.s[0].powi(2)).hypot(y / self.s[1].powi(2)))
    }
    fn half(&self, n: Vec3<f64>) -> f64 {
        (0..3600)
            .map(|k| (self.at(TAU * k as f64 / 3600.0) - self.o).dot(n))
            .fold(0.0, f64::max)
            .max((self.s[0] * n.dot(self.u)).hypot(self.s[1] * n.dot(self.v)))
    }
    /// roots of the ruling at t on `o`: disc and the two points
    fn cut(&self, t: f64, o: &W) -> (f64, [Point3<f64>; 2]) {
        let q = self.at(t) - o.o;
        let (x, y) = (q.dot(o.u) / o.s[0], q.dot(o.v) / o.s[1]);
        let (dx, dy) = (self.a.dot(o.u) / o.s[0], self.a.dot(o.v) / o.s[1]);
        let a = dx * dx + dy * dy;
        let b = x * dx + y * dy;
        // disc = a - (x dy - y dx)^2
        let c = x * dy - y * dx;
        let d = a - c * c;
        let r = d.max(0.0).sqrt();
        (
            d / a,
            [-1.0, 1.0].map(|s| self.at(t) + self.a * ((-b + s * r) / a)),
        )
    }
    /// loops as polylines
    fn loops(&self, o: &W, n: usize) -> Vec<Vec<Point3<f64>>> {
        let d: Vec<bool> = (0..n)
            .map(|k| self.cut(TAU * k as f64 / n as f64, o).0 > 0.0)
            .collect();
        if d.iter().all(|x| *x) {
            return (0..2)
                .map(|s| {
                    (0..n)
                        .map(|k| self.cut(TAU * k as f64 / n as f64, o).1[s])
                        .collect()
                })
                .collect();
        }
        let mut out = vec![];
        for k in 0..n {
            if d[k] && !d[(k + n - 1) % n] {
                let mut len = 1;
                while d[(k + len) % n] {
                    len += 1;
                }
                let end = |mut i: f64, mut j: f64| {
                    for _ in 0..60 {
                        let m = 0.5 * (i + j);
                        if self.cut(m, o).0 > 0.0 { i = m } else { j = m }
                    }
                    i
                };
                let h = TAU / n as f64;
                let (t0, t1) = (
                    end(k as f64 * h, (k as f64 - 1.0) * h),
                    end((k + len - 1) as f64 * h, (k + len) as f64 * h),
                );
                let m = n / 2;
                let pt = |j: usize| {
                    let x = PI * j as f64 / m as f64;
                    0.5 * (t0 + t1) - 0.5 * (t1 - t0) * x.cos()
                };
                let mut l: Vec<_> = (0..=m).map(|j| self.cut(pt(j), o).1[0]).collect();
                l.extend((1..m).rev().map(|j| self.cut(pt(j), o).1[1]));
                out.push(l);
            }
        }
        out
    }
}
struct Pose {
    w: [W; 2],
    e: f64,
    h: [f64; 2],
    th: f64,
    what: String,
}
fn pose(g: &mut Rng, eps: f64) -> Pose {
    let mild = env("RB_MILD", 0) == 1;
    let a1 = g.unit();
    let n = a1.cross(g.unit()).normalize();
    let th = if g.next() < 0.3 {
        if mild {
            0.6
        } else {
            g.pick(&[1e-2, 3e-2, 0.1, PI - 0.02, 1e-3, 1e-4, 1e-6])
        }
    } else {
        if mild {
            g.r(0.4, PI - 0.4)
        } else {
            g.r(0.1, PI - 0.1)
        }
    };
    let b1 = n.cross(a1);
    let a2 = a1 * th.cos() + b1 * th.sin();
    let mut k = 0;
    let mut desc = String::new();
    let mut wall = |a: Vec3<f64>, half: Option<f64>, g: &mut Rng| {
        let ratio = if mild {
            g.pick(&[1.0, 1.4, 2.0, 5.0])
        } else {
            g.pick(&[1.0, 1.0 + 1e-6, 1.01, 1.4, 3.0, 10.0, 100.0])
        };
        let phi = g.pick(&[0.0, PI / 2.0, g.0 as f64 % 3.0, 0.3, 1.2, 1.55, 2.4]);
        let round = k == 1 && g.next() < 0.45;
        k += 1;
        let v0 = a.cross(n);
        let u = n * phi.cos() + v0 * phi.sin();
        let v = a.cross(u);
        let mut s = if round {
            [1.0, 1.0]
        } else {
            [1.0, 1.0 / ratio]
        };
        if g.next() < 0.3 && !round {
            s.swap(0, 1);
        }
        let h = (s[0] * n.dot(u)).hypot(s[1] * n.dot(v));
        let f = half.map_or(g.r(0.2, 1.0) / h.max(0.05), |x| x / h);
        desc += &format!(
            " [{} ratio {ratio} phi {phi:.3} s {:?}]",
            if round { "round" } else { "oval" },
            s.map(|x| x * f)
        );
        W {
            o: Point3::origin(),
            a,
            u,
            v,
            s: s.map(|x| x * f),
            round,
        }
    };
    let mut w1 = wall(a1, None, g);
    let h1 = (w1.s[0] * n.dot(w1.u)).hypot(w1.s[1] * n.dot(w1.v));
    let rel = if mild {
        g.pick(&[0.15, 0.4, 0.8, 1.0, 1.3, 3.0])
    } else {
        g.pick(&[
            0.1,
            0.4,
            0.9,
            1.0 - 1e-3,
            1.0 + 1e-3,
            1.0 - 1e-5,
            1.0,
            1.3,
            3.0,
            10.0,
        ])
    };
    let mut w2 = wall(a2, Some(h1 * rel), g);
    drop(wall);
    let h2 = h1 * rel;
    let (d, m) = ((h1 - h2).abs(), h1 + h2);
    let t = g.pick(if mild {
        &[1e-1, 3e-2]
    } else {
        &[1e-1, 1e-2, 1e-3, 1e-4]
    }) * h1.min(h2);
    let e: f64 = match (g.next() * 9.0) as u32 {
        0 => 0.0,
        1 => 3.0 * eps,
        2 => 100.0 * eps,
        3 => d - t,
        4 => d + t,
        5 => m - t,
        6 => m + t,
        7 => {
            if g.next() < 0.5 {
                m
            } else {
                d
            }
        }
        _ => g.r(d, m),
    };
    let e = e.max(0.0) * if g.next() < 0.5 { 1.0 } else { -1.0 };
    let o = Point3::origin() + g.unit() * g.r(0.0, 3.0);
    let (x, y) = (g.r(-2.0, 2.0), g.r(-2.0, 2.0));
    w1.o = o + a1 * x;
    w2.o = o + n * e + a2 * y;
    let what = format!(
        "th {th:.4} rel {rel} e {e:e} (nest {:e}, reach {:e}){desc}",
        e.abs() - d,
        e.abs() - m
    );
    let mut w = [w1, w2];
    let mut h = [h1, h2];
    if g.next() < 0.5 {
        w.swap(0, 1);
        h.swap(0, 1);
    }
    Pose {
        w,
        e: e.abs(),
        h,
        th,
        what,
    }
}
fn seg(p: Point3<f64>, l: &[Point3<f64>]) -> f64 {
    let n = l.len();
    (0..n)
        .map(|i| {
            let (a, b) = (l[i], l[(i + 1) % n]);
            let d = b - a;
            let t = ((p - a).dot(d) / d.norm_squared().max(1e-300)).clamp(0.0, 1.0);
            (p - a - d * t).norm()
        })
        .fold(f64::MAX, f64::min)
}
#[test]
fn sections() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let (n, seed, carry): (usize, u64, usize) =
        (env("RB_N", 2000), env("RB_SEED", 1), env("RB_CARRY", 0));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut wrong = 0;
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let p = pose(&mut g, eps);
        let [a, b] = p.w;
        let (sa, sb) = (a.surf(), b.surf());
        let foot = a.o + a.a * 0.0;
        let size = 4.0 * (p.w.iter().map(|w| w.s[0].max(w.s[1])).sum::<f64>() + p.e)
            / p.th.sin().abs()
            + 20.0;
        let all = ExtentBall::fixture(foot, size);
        let hs = [p.h[0], p.h[1]];
        let (d, m) = ((hs[0] - hs[1]).abs(), hs[0] + hs[1]);
        let clear = 30.0 * eps;
        let expect = if (p.e - m).abs() <= clear {
            None
        } else if p.e > m {
            Some(0)
        } else if (p.e - d).abs() <= clear {
            None
        } else if p.e > d {
            Some(1)
        } else {
            Some(2)
        };
        let mut say = |k: String| *tally.entry(k).or_default() += 1;
        let got = catch_unwind(AssertUnwindSafe(|| {
            geom_brep::pair_section(&sa, &sb, Some(all), None::<geom_core::NoLane>, band)
        }));
        let got = match got {
            Ok(g) => g,
            Err(_) => {
                wrong += 1;
                println!("PANIC {i}: {}", p.what);
                say("panic".into());
                continue;
            }
        };
        let kind = match expect {
            None => "near",
            Some(0) => "clear",
            Some(1) => "one",
            _ => "two",
        };
        let section = match got {
            Ok(SectionRead::Built(s)) => s,
            Ok(_) => {
                say(format!("{kind}: elsewhere"));
                wrong += 1;
                continue;
            }
            Err(e) => {
                let w = match &e {
                    SectionError::RoutesToGeneralRung { .. } => "unread".to_string(),
                    SectionError::Escalated(_) => "escalated".into(),
                    e => format!("{e:?}").chars().take(60).collect(),
                };
                if expect.is_some() {
                    println!("REFUSED {i} {kind} {w}: {} {e:?}", p.what);
                }
                say(format!("{kind}: refused {w}"));
                continue;
            }
        };
        let listed = section.counted().map(|c| c.to_vec());
        let Some(listed) = listed else {
            say(format!("{kind}: uncounted"));
            println!("UNCOUNTED {i}: {}", p.what);
            wrong += 1;
            continue;
        };
        let pinched = matches!(section.pose(), PairPose::CylinderCylinder(q) if q.pinched());
        if expect.is_none() {
            say(format!(
                "near: {} pinched {pinched} tangent {}",
                listed.len(),
                section.tangency().is_some()
            ));
            if let PairPose::CylinderCylinder(q) = section.pose() {
                for x in q.nodes() {
                    for w in &p.w {
                        if w.off(x).abs() > 40.0 * eps + 1e-12 * size {
                            wrong += 1;
                            println!("NODE OFF {i}: {} off {:e}", p.what, w.off(x));
                        }
                    }
                }
            }
            continue;
        }
        if listed.len() != expect.unwrap() {
            wrong += 1;
            println!(
                "COUNT {i}: got {} want {:?}: {}",
                listed.len(),
                expect,
                p.what
            );
            say("WRONG".into());
            continue;
        }
        // own count, where its sampling sees the margin
        let marg = (p.e - d).abs().min((p.e - m).abs());
        if marg > 1e-6 * hs[0].min(hs[1]) {
            let (thin, fat) = if hs[0] < hs[1] { (a, b) } else { (b, a) };
            let own = thin.loops(&fat, 1 << 13);
            if own.len() != expect.unwrap() {
                println!("OWN COUNT {i}: {} for {expect:?}: {}", own.len(), p.what);
                say("own differs".into());
            }
            for c in &listed {
                assert_eq!(c.shape, ComponentShape::Loop);
                let want = if listed.len() == 1 {
                    [false, false]
                } else {
                    [hs[0] < hs[1], hs[1] < hs[0]]
                };
                if c.winds != want {
                    wrong += 1;
                    println!("WINDS {i}: {:?} {}", c.winds, p.what);
                }
                let x = c.witness.unwrap();
                let off = a.off(x).abs().max(b.off(x).abs());
                if off > eps + 1e-13 * size {
                    wrong += 1;
                    println!("WITNESS {i}: {off:e} {}", p.what);
                }
            }
            // a region
            if !own.is_empty() && own.len() == expect.unwrap() {
                for _ in 0..3 {
                    let l = &own[(g.next() * own.len() as f64) as usize];
                    let at = l[(g.next() * l.len() as f64) as usize];
                    let r = g.pick(&[0.05, 0.3, 1.0, 3.0]) * hs[0].min(hs[1]);
                    let c = at + g.unit() * (r * g.r(0.0, 1.2));
                    let mut arcs = 0;
                    let mut close = f64::MAX;
                    for l in &own {
                        let f: Vec<f64> = l.iter().map(|q| (*q - c).norm() - r).collect();
                        let k = f.len();
                        let ch = (0..k)
                            .filter(|&j| f[j] <= 0.0 && f[(j + 1) % k] > 0.0)
                            .count();
                        arcs += if ch == 0 && f[0] <= 0.0 { 1 } else { ch };
                        for j in 0..k {
                            let (x, y, z) = (f[(j + k - 1) % k], f[j], f[(j + 1) % k]);
                            if (y - x) * (z - y) <= 0.0 {
                                close = close.min(y.abs() - (y - x).abs().max((z - y).abs()));
                            }
                        }
                    }
                    let got = geom_brep::pair_section(
                        &sa,
                        &sb,
                        Some(ExtentBall::fixture(c, r)),
                        None::<geom_core::NoLane>,
                        band,
                    );
                    match got {
                        Ok(SectionRead::Built(s)) => match s.counted() {
                            Some(q) => {
                                if q.len() != arcs {
                                    if close > 1e-3 * r {
                                        wrong += 1;
                                        println!(
                                            "ARCS {i}: got {} want {arcs}, close {close:e} r {r} : {}",
                                            q.len(),
                                            p.what
                                        );
                                        say("region WRONG".into())
                                    } else {
                                        say("region near-touch differs".into())
                                    }
                                } else {
                                    say(format!("region ok"))
                                }
                            }
                            None => say("region uncounted".into()),
                        },
                        Ok(_) => say("region elsewhere".into()),
                        Err(e) => say(format!(
                            "region refused {}",
                            format!("{e:?}").chars().take(90).collect::<String>()
                        )),
                    }
                }
            }
            if carry > 0 && i % carry == 0 && !own.is_empty() {
                let t = std::time::Instant::now();
                let r = catch_unwind(AssertUnwindSafe(|| {
                    section.carry(Some(SsiLane::marched()), band)
                }));
                let secs = t.elapsed().as_secs_f64();
                match r {
                    Err(_) => {
                        wrong += 1;
                        say("carry panic".into());
                        println!("CARRY PANIC {i}: {}", p.what)
                    }
                    Ok(Err(e)) => {
                        let e = format!("{e:?}");
                        say(format!(
                            "carry refused {}",
                            e.chars().take(110).collect::<String>()
                        ));
                        println!(
                            "CARRY REFUSED {i} {secs:.1}s: {} {}",
                            p.what,
                            e.chars().take(300).collect::<String>()
                        )
                    }
                    Ok(Ok(c)) => {
                        let mut bad = c.components().len() != own.len();
                        let lines: Vec<Vec<Point3<f64>>> = c
                            .components()
                            .iter()
                            .map(|c| {
                                let (f, t) = c.span();
                                (0..2000)
                                    .map(|k| {
                                        let q = c.carrier().eval(f + (t - f) * k as f64 / 2000.0);
                                        let o = a.off(q).abs().max(b.off(q).abs());
                                        if o > c.pad * (1.0 + 1e-3) + 1e-13 * size {
                                            bad = true;
                                            if k % 100 == 0 {
                                                println!("OFF {o:e} pad {:e}", c.pad);
                                            }
                                        }
                                        q
                                    })
                                    .collect()
                            })
                            .collect();
                        let len: f64 = own
                            .iter()
                            .map(|l| {
                                (0..l.len())
                                    .map(|j| (l[j] - l[(j + 1) % l.len()]).norm())
                                    .sum::<f64>()
                            })
                            .fold(0.0, f64::max);
                        for l in &own {
                            let mut worst = 0.0f64;
                            for q in l.iter().step_by(97) {
                                worst = worst
                                    .max(lines.iter().map(|x| seg(*q, x)).fold(f64::MAX, f64::min));
                            }
                            if worst > 2e-3 * len {
                                bad = true;
                                println!("MISSED {worst:e} of {len}");
                            }
                        }
                        if bad {
                            wrong += 1;
                            println!(
                                "CARRY WRONG {i}: {} got {} own {}",
                                p.what,
                                c.components().len(),
                                own.len()
                            );
                        }
                        say(format!("carried {}", own.len()));
                        if secs > 60.0 {
                            println!("SLOW {secs:.0}s {i}: {}", p.what);
                        }
                    }
                }
            }
        }
        say(format!("{kind}: ok"));
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
    println!("wrong {wrong}");
}

/// A wall of equal semi-axes against the round one it is.
#[test]
fn twins() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (n, seed): (usize, u64) = (env("RB_N", 3000), env("RB_SEED", 1));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let mut p = pose(&mut g, Tol::witness().eps());
        for (w, h) in p.w.iter_mut().zip(p.h) {
            w.s = [h, h];
            w.round = true;
        }
        let all = ExtentBall::fixture(
            p.w[0].o,
            4.0 * (p.h[0] + p.h[1] + p.e) / p.th.sin().abs() + 20.0,
        );
        let read = |w: &[W; 2]| match geom_brep::pair_section(
            &w[0].surf(),
            &w[1].surf(),
            Some(all),
            None::<geom_core::NoLane>,
            band,
        ) {
            Ok(SectionRead::Built(s)) => (
                format!(
                    "{:?}",
                    s.counted().map(|c| c
                        .iter()
                        .map(|c| (format!("{:?}", c.shape), c.winds))
                        .collect::<Vec<_>>())
                ),
                s.counted()
                    .map(|c| c.iter().filter_map(|c| c.witness).collect::<Vec<_>>())
                    .unwrap_or_default(),
            ),
            Ok(_) => ("elsewhere".into(), vec![]),
            Err(SectionError::Escalated(_)) => ("escalated".into(), vec![]),
            Err(e) => (format!("{e:?}").chars().take(30).collect(), vec![]),
        };
        let round = read(&p.w);
        for which in 1..4 {
            let mut w = p.w;
            if which & 1 == 1 {
                w[0].round = false
            }
            if which & 2 == 2 {
                w[1].round = false
            }
            let oval = read(&w);
            let far = round
                .1
                .iter()
                .zip(&oval.1)
                .map(|(a, b)| (*a - *b).norm())
                .fold(0.0, f64::max);
            let size = 1e-12 * (p.h[0] + p.h[1] + 5.0) / p.th.sin();
            let k = if round.0 == oval.0 && far <= size.max(1e-11) {
                format!("same {}", &round.0[..round.0.len().min(20)])
            } else {
                format!("DIFFER {} | {}", round.0, oval.0)
            };
            if k.starts_with("DIFFER") && !k.contains("RoutesToGeneral") {
                println!("{i} {which} far {far:e} {}", p.what);
            }
            *tally.entry(k).or_default() += 1;
        }
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}");
    }
}
/// The march's coverage assertion over crossings near a pinch, the frames' origins far up the axes: round and elliptic.
#[test]
fn cover() {
    let band = Band::linear(Tol::witness()).unwrap();
    for far in [3.0, 10.0, 30.0, 100.0] {
        for th in [0.7, 1.5] {
            for ratio in [1.0, 1.5, 3.0, 8.0] {
                for near in [0.02, 0.1, 0.3] {
                    let mut line = format!("far {far} th {th} ratio {ratio} e-nest {near}:");
                    for (which, r1) in [
                        ("round", 1.0),
                        ("oval-short", ratio),
                        ("oval-long", 1.0 / ratio),
                    ] {
                        if ratio == 1.0 && which != "round" {
                            continue;
                        }
                        let n = Vec3::new(0.0, 0.0, 1.0);
                        let a1 = Vec3::new(1.0, 0.0, 0.0);
                        let a2 = Vec3::new(f64::cos(th), f64::sin(th), 0.0);
                        let w1 = W {
                            o: Point3::origin() - a1 * far,
                            a: a1,
                            u: n,
                            v: a1.cross(n),
                            s: [1.0, r1],
                            round: which == "round",
                        };
                        let w2 = W {
                            o: Point3::origin() + n * (1.5 + near) - a2 * far,
                            a: a2,
                            u: n,
                            v: a2.cross(n),
                            s: [2.5, 2.5],
                            round: true,
                        };
                        let got = catch_unwind(AssertUnwindSafe(|| {
                            let s = match geom_brep::pair_section(
                                &w1.surf(),
                                &w2.surf(),
                                Some(ExtentBall::fixture(Point3::origin(), 40.0)),
                                None::<geom_core::NoLane>,
                                band,
                            ) {
                                Ok(SectionRead::Built(s)) => s,
                                _ => return "no section".to_string(),
                            };
                            match s.carry(Some(SsiLane::marched()), band) {
                                Ok(c) => format!("ok {}", c.components().len()),
                                Err(e) => format!(
                                    "refused {}",
                                    format!("{e:?}").chars().take(60).collect::<String>()
                                ),
                            }
                        }));
                        line += &format!("  {which} {}", got.unwrap_or("PANIC".into()));
                    }
                    println!("{line}");
                }
            }
        }
    }
}
/// How often the march's coverage assertion fires, by the post's ratio.
#[test]
fn panics() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (n, seed, q): (usize, u64, f64) = (env("RB_N", 60), env("RB_SEED", 1), env("RB_Q", 8.0));
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let th = g.r(0.6, PI - 0.6);
        let n3 = Vec3::new(0.0, 0.0, 1.0);
        let a1 = Vec3::new(1.0, 0.0, 0.0);
        let a2 = Vec3::new(th.cos(), th.sin(), 0.0);
        let phi = g.pick(&[0.0, PI / 2.0, 0.4, 1.0, 2.2]);
        let v0 = a1.cross(n3);
        let u = n3 * phi.cos() + v0 * phi.sin();
        let s = [1.0, 1.0 / q];
        let h = (s[0] * n3.dot(u)).hypot(s[1] * n3.dot(a1.cross(u)));
        let r = h * g.pick(&[0.15, 0.4, 0.8, 1.3, 2.5]);
        let e = (h - r).abs()
            + g.pick(&[0.02, 0.1, 0.5, 1.0])
                * h.min(r)
                * if g.next() < 0.5 && r < h { -1.0 } else { 1.0 };
        let far = 1.2 * (1.0 + r) / th.sin();
        let w1 = W {
            o: Point3::origin() - a1 * far,
            a: a1,
            u,
            v: a1.cross(u),
            s,
            round: q == 1.0,
        };
        let w2 = W {
            o: Point3::origin() + n3 * e - a2 * far,
            a: a2,
            u: n3,
            v: a2.cross(n3),
            s: [r, r],
            round: true,
        };
        let q2 = env("RB_Q2", 1.0);
        let w2 = if q2 == 1.0 {
            w2
        } else {
            let p = g.pick(&[0.0, PI / 2.0, 0.4, 1.0, 2.2]);
            let b0 = a2.cross(n3);
            let u = n3 * p.cos() + b0 * p.sin();
            let v = a2.cross(u);
            let k = r / n3.dot(u).hypot(n3.dot(v) / q2);
            W {
                u,
                v,
                s: [k, k / q2],
                round: false,
                ..w2
            }
        };
        let (x, y) = if g.next() < 0.5 { (w1, w2) } else { (w2, w1) };
        let t = std::time::Instant::now();
        let got = catch_unwind(AssertUnwindSafe(|| {
            let s = match geom_brep::pair_section(
                &x.surf(),
                &y.surf(),
                Some(ExtentBall::fixture(Point3::origin(), 3.0 * far)),
                None::<geom_core::NoLane>,
                band,
            ) {
                Ok(SectionRead::Built(s)) => s,
                _ => return "no section".to_string(),
            };
            match s.carry(Some(SsiLane::marched()), band) {
                Ok(_) => "ok".into(),
                Err(e) => format!(
                    "refused {}",
                    format!("{e:?}").chars().take(70).collect::<String>()
                ),
            }
        }))
        .unwrap_or("PANIC".into());
        if got == "PANIC" {
            println!(
                "PANIC {i} th {th:.2} phi {phi:.2} h {h:.3} r {r:.4} e {e:.4} far {far:.1} ruled {} {:.0}s",
                if x.round { "round" } else { "oval" },
                t.elapsed().as_secs_f64()
            );
        }
        *tally.entry(got).or_default() += 1;
    }
    println!("ratio {q}: {tally:?}");
}
/// A thin drill along the flat of a wide wall, the wall ruled by the coverage; and the round post as wide.
#[test]
fn thin() {
    let band = Band::linear(Tol::witness()).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    for q in [2.0, 3.0, 5.0, 8.0] {
        for rel in [0.15, 0.3] {
            for th in [0.7, 1.5, 2.5] {
                for up in [0.0, 0.87] {
                    for far in [1.0, 2.0, 5.0] {
                        let mut line = format!("q {q} r/h {rel} th {th} up {up} far {far}:");
                        for round in [false, true] {
                            let (h, r) = (if round { 1.0 } else { 1.0 / q }, rel / q);
                            let n = Vec3::new(0.0, 0.0, 1.0);
                            let a1 = Vec3::new(1.0, 0.0, 0.0);
                            let a2 = Vec3::new(f64::cos(th), f64::sin(th), 0.0);
                            let w1 = W {
                                o: Point3::origin() - a1 * far,
                                a: a1,
                                u: n,
                                v: a1.cross(n),
                                s: [h, 1.0],
                                round,
                            };
                            let e = if up == 0.0 {
                                0.0
                            } else {
                                h - r + 0.02 * h.min(1.0 / q)
                            };
                            let w2 = W {
                                o: Point3::origin() + n * e - a2 * far,
                                a: a2,
                                u: n,
                                v: a2.cross(n),
                                s: [r, r],
                                round: true,
                            };
                            let t = std::time::Instant::now();
                            let got = catch_unwind(AssertUnwindSafe(|| {
                                let s = match geom_brep::pair_section(
                                    &w1.surf(),
                                    &w2.surf(),
                                    Some(ExtentBall::fixture(Point3::origin(), 8.0)),
                                    None::<geom_core::NoLane>,
                                    band,
                                ) {
                                    Ok(SectionRead::Built(s)) => s,
                                    _ => return "no section".to_string(),
                                };
                                match s.carry(Some(SsiLane::marched()), band) {
                                    Ok(c) => format!("ok {}", c.components().len()),
                                    Err(e) => format!(
                                        "refused {}",
                                        format!("{e:?}").chars().take(60).collect::<String>()
                                    ),
                                }
                            }));
                            line += &format!(
                                "  {} {} {:.0}s",
                                if round { "round" } else { "oval" },
                                got.unwrap_or("PANIC".into()),
                                t.elapsed().as_secs_f64()
                            );
                        }
                        println!("{line}");
                    }
                }
            }
        }
    }
}
