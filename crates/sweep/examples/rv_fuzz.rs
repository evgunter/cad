//! fuzz of the chart departure against a height oracle
#![allow(missing_docs, clippy::all, clippy::pedantic)]
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::curve_face::carrier_distance::{Leaves, WallRead, chart_departure, probe_steps};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self, a: f64) -> f64 {
        (2.0 * self.n() - 1.0) * a
    }
    fn lg(&mut self, lo: f64, hi: f64) -> f64 {
        let v = (lo.ln() + (hi.ln() - lo.ln()) * self.n()).exp();
        if self.n() < 0.5 { v } else { -v }
    }
}
type Po = Vec<f64>;
fn mul(a: &Po, b: &Po) -> Po {
    let mut c = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    c
}
fn add(a: &Po, b: &Po) -> Po {
    let n = a.len().max(b.len());
    (0..n)
        .map(|i| a.get(i).unwrap_or(&0.0) + b.get(i).unwrap_or(&0.0))
        .collect()
}
fn sc(a: &Po, k: f64) -> Po {
    a.iter().map(|x| x * k).collect()
}
fn pw(a: &Po, n: usize) -> Po {
    (0..n).fold(vec![1.0], |p, _| mul(&p, a))
}
fn ev(a: &Po, t: f64) -> f64 {
    a.iter().rev().fold(0.0, |s, c| s * t + c)
}
fn bin(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64)
}
fn bern(a: &Po, n: usize) -> Po {
    (0..=n)
        .map(|i| {
            (0..=i.min(a.len() - 1))
                .map(|j| a[j] * bin(i, j) / bin(n, j))
                .sum()
        })
        .collect()
}
fn main() {
    let n: usize = std::env::var("N").map_or(20000, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("SEED").map_or(1, |s| s.parse().unwrap());
    let band = Band::linear(Tol::witness()).unwrap();
    let (z, k) = (band.zero(), band.k());
    println!("eps {z:e} K {k}");
    let mut r = R(0x9E3779B97F4A7C15 ^ (seed * 7919));
    let mut tally = std::collections::BTreeMap::<String, (usize, f64, usize)>::new();
    let mut worst = (0usize, 0.0f64);
    let mut bad = 0;
    for it in 0..n {
        let lin = r.n() < 0.6;
        let fd = if lin { 4 } else { 3 };
        let g = [1e-2, 0.3, 1.0, 5.0][(r.n() * 4.0) as usize];
        // f = sum c[i][j] x^i y^j, i+j<=3
        let mut c = [[0.0; 4]; 4];
        for i in 0..4 {
            for j in 0..4 - i {
                c[i][j] = if i + j >= fd { 0.0 } else { 1.0 }
                    * r.s(if i + j == 0 {
                        0.0
                    } else if i + j == 1 {
                        0.5
                    } else {
                        g
                    });
            }
        }
        // x(u)=a u + (1-a) u^2 in [0,1]; low speed at u=0 when a small
        let ax = if lin {
            1.0
        } else if r.n() < 0.2 {
            1e-3
        } else {
            0.3 + 0.7 * r.n()
        };
        let ay = if lin { 1.0 } else { 0.3 + 0.7 * r.n() };
        let (xu, yv): (Po, Po) = (vec![0.0, ax, 1.0 - ax], vec![0.0, ay, 1.0 - ay]);
        let d = if lin { 3 } else { 4 };
        let mut m = vec![vec![0.0; 7]; 7];
        for i in 0..4 {
            for j in 0..4 - i {
                let (p, q) = (pw(&xu, i), pw(&yv, j));
                for (a, pa) in p.iter().enumerate() {
                    for (b, qb) in q.iter().enumerate() {
                        m[a][b] += c[i][j] * pa * qb;
                    }
                }
            }
        }
        // to Bernstein both ways
        let rows: Vec<Po> = m[..=d]
            .iter()
            .map(|row| bern(&row[..=d].to_vec(), d))
            .collect(); // [a][jb]
        let mut zc = vec![vec![0.0; d + 1]; d + 1];
        for j in 0..=d {
            let col: Po = rows.iter().map(|q| q[j]).collect();
            let b = bern(&col, d);
            for i in 0..=d {
                zc[i][j] = b[i];
            }
        }
        let (bx, by) = (bern(&xu, d), bern(&yv, d));
        let ctl: Vec<_> = (0..=d)
            .flat_map(|i| (0..=d).map(move |j| (i, j)))
            .map(|(i, j)| Point3::new(bx[i], by[j], zc[i][j]))
            .collect();
        let kn = |d: usize| {
            KnotVector::clamped([vec![0.0; d + 1], vec![1.0; d + 1]].concat(), d).unwrap()
        };
        let s = Surface::Nurbs(Arc::new(
            NurbsSurface::new(kn(d), kn(d), ctl, vec![1.0; (d + 1) * (d + 1)]).unwrap(),
        ));
        let f = |x: f64, y: f64| {
            (0..4)
                .flat_map(|i| (0..4 - i).map(move |j| (i, j)))
                .map(|(i, j)| c[i][j] * x.powi(i as i32) * y.powi(j as i32))
                .sum::<f64>()
        };
        for _ in 0..12 {
            // edge
            let border = r.n() < 0.15;
            let (x0, y0) = (if border { 0.0 } else { r.n() }, r.n());
            let th = r.n() * std::f64::consts::TAU;
            let len = [0.02, 0.2, 0.7][(r.n() * 3.0) as usize];
            let bend = if r.n() < 0.5 { 0.0 } else { r.s(len) };
            let px: Po = vec![x0, len * th.cos(), -bend * th.sin()];
            let py: Po = vec![y0, len * th.sin(), bend * th.cos()];
            let mut fz: Po = vec![0.0];
            for i in 0..4 {
                for j in 0..4 - i {
                    fz = add(&fz, &sc(&mul(&pw(&px, i), &pw(&py, j)), c[i][j]));
                }
            }
            let kind = (r.n() * 6.0) as usize;
            let off = r.s(0.9 * z);
            let am = len * r.lg(z * 0.1, 0.3);
            let (a, b) = (r.lg(1e-4, 1.0).abs(), r.lg(1e-3, 1.0).abs());
            let h: Po = match kind {
                0 => vec![off],                                // lies
                1 => vec![off, am],                            // leaves first order
                2 => vec![off, 0.0, am],                       // second order
                3 => vec![off, -am * a, am],                   // comes back at a
                4 => vec![off, am * a * b, -am * (a + b), am], // twice
                _ => vec![off, 0.0, -am * a, am],              // tangent then comes back
            };
            let zt = add(&fz, &h);
            let dz = 6;
            let (qx, qy, qz) = (bern(&px, dz), bern(&py, dz), bern(&zt, dz));
            let mut cp: Vec<_> = (0..=dz).map(|i| Point3::new(qx[i], qy[i], qz[i])).collect();
            let back = r.n() < 0.5;
            if back {
                cp.reverse();
            }
            let e = Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(kn(6), cp, vec![1.0; dz + 1]).unwrap(),
            ));
            let grad = |x: f64, y: f64| {
                let e = 1e-6;
                (
                    (f(x + e, y) - f(x - e, y)) / (2.0 * e),
                    (f(x, y + e) - f(x, y - e)) / (2.0 * e),
                )
            };
            let (gx, gy) = grad(x0, y0);
            let up = Vec3::new(-gx, -gy, 1.0).normalize();
            let flip = r.n() < 0.5;
            let out = if flip { -up } else { up };
            probe_steps().store(0, Relaxed);
            let t0 = std::time::Instant::now();
            let got = chart_departure(
                WallRead::Kind,
                &Span::new(&e, (0.0, 1.0)),
                if back { SpanEnd::Stop } else { SpanEnd::Start },
                &s,
                out,
                band,
            );
            let us = t0.elapsed().as_secs_f64() * 1e6;
            let st = probe_steps().load(Relaxed);
            if us > worst.1 {
                worst.1 = us;
            }
            if st > worst.0 {
                worst.0 = st;
            }
            // oracle
            let mut first = 0.0;
            let mut most: f64 = 0.0;
            let mut inside = true;
            let mut tx = 1.0;
            let mut left = 2.0;
            for i in 0..=4000 {
                let t = (i as f64 / 4000.0).powi(3);
                let (x, y) = (ev(&px, t), ev(&py, t));
                if !(-1e-12..=1.0 + 1e-12).contains(&x) || !(-1e-12..=1.0 + 1e-12).contains(&y) {
                    if inside {
                        left = t;
                    }
                    inside = false;
                }
                let (gx, gy) = grad(x, y);
                let dist = ev(&h, t) / (1.0 + gx * gx + gy * gy).sqrt();
                most = most.max(dist.abs());
                if first == 0.0 && dist.abs() > 1.15 * k * z {
                    first = dist.signum();
                    tx = t;
                }
            }
            let want = if first == 0.0 {
                None
            } else if (first > 0.0) != flip {
                Some(Leaves::Above)
            } else {
                Some(Leaves::Below)
            };
            let ok = match got {
                None => true,
                Some(Leaves::On) => most <= 1.1 * z,
                Some(side) => most > 0.95 * k * z && (want == Some(side) || want.is_none()),
            };
            let past = left < tx;
            let key = format!(
                "kind{kind} {}{:?} want {}",
                if past { "PAST " } else { "" },
                got,
                match want {
                    None if most <= z => "on",
                    None => "band",
                    _ => "side",
                }
            );
            let t = tally.entry(key).or_insert((0, 0.0, 0));
            t.0 += 1;
            t.1 += us;
            t.2 = t.2.max(st);
            if !ok {
                bad += 1;
                if bad < 25 {
                    println!(
                        "BAD{} it {it} kind {kind} got {got:?} want {want:?} most {most:e} left {left:.3} tx {tx:.4} g {g} ax {ax:.3} len {len} bend {bend:.3} am {am:e} a {a:e} b {b:e} back {back} off {off:e} x0 {x0} y0 {y0} steps {st} c {c:?}",
                        if past { "(past border)" } else { "" }
                    );
                }
            }
        }
    }
    for (k, (n, us, st)) in tally {
        println!("{n:7} {k:45} mean {:.0} us, most steps {st}", us / n as f64);
    }
    println!("bad {bad}; worst steps {} worst us {:.0}", worst.0, worst.1);
}
