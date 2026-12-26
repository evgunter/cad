//! Review probe C: polylines of any representation against an exact truth.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, dead_code)]
use super::{Span, meet};
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
use std::sync::Arc;
use test_utils::fuzz::Rng;

type P = [f64; 2];
fn var(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }
pub(super) fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn at(s: (P, P), u: f64) -> P { [s.0[0] + (s.1[0] - s.0[0]) * u, s.0[1] + (s.1[1] - s.0[1]) * u] }
fn dist(a: P, b: P) -> f64 { sub(a, b)[0].hypot(sub(a, b)[1]) }
fn foot(s: (P, P), q: P) -> f64 { let d = sub(s.1, s.0); let n = dot(d, d); if n == 0.0 { 0.0 } else { (dot(sub(q, s.0), d) / n).clamp(0.0, 1.0) } }
fn dps(q: P, s: (P, P)) -> f64 { dist(q, at(s, foot(s, q))) }
/// Least distance of two segments, and the parameter on the first.
fn dss(a: (P, P), b: (P, P)) -> (f64, f64) {
    let (da, db, w) = (sub(a.1, a.0), sub(b.1, b.0), sub(b.0, a.0));
    let c = da[0] * db[1] - da[1] * db[0];
    if c != 0.0 {
        let (u, v) = ((w[0] * db[1] - w[1] * db[0]) / c, (w[0] * da[1] - w[1] * da[0]) / c);
        if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) { let d = dist(at(a, u), at(b, v)); if d < 1e-13 { return (d, u); } }
    }
    [(dps(a.0, b), 0.0), (dps(a.1, b), 1.0), (dps(b.0, a), foot(a, b.0)), (dps(b.1, a), foot(a, b.1))]
        .into_iter().min_by(|x, y| x.0.total_cmp(&y.0)).unwrap()
}
/// The part of `a` within `f` of `b`: convex, so an interval.
fn part(a: (P, P), b: (P, P), f: f64) -> Option<(f64, f64)> {
    let (d, u) = dss(a, b);
    if d > f { return None; }
    let end = |far: f64| { if dps(at(a, far), b) <= f { return far; } let (mut l, mut h) = (u, far); for _ in 0..60 { let m = 0.5 * (l + h); if dps(at(a, m), b) <= f { l = m } else { h = m } } l };
    Some((end(0.0), end(1.0)))
}
#[derive(Clone, Copy, Debug)]
struct Cell { i: usize, j: usize, on: (P, P), least: f64, u: f64 }
/// The components of the pairs within `f`, cells of two segments joined over a
/// shared vertex.
fn comps(a: &[P], b: &[P], f: f64) -> Vec<Vec<Cell>> {
    let (n, m) = (a.len() - 1, b.len() - 1);
    let sa = |i: usize| (a[i], a[i + 1]); let sb = |j: usize| (b[j], b[j + 1]);
    let id = |i: usize, j: usize| i * m + j;
    let mut up: Vec<usize> = (0..n * m).collect();
    fn root(up: &mut Vec<usize>, mut x: usize) -> usize { while up[x] != x { up[x] = up[up[x]]; x = up[x]; } x }
    for i in 0..n { for j in 0..m {
        if i + 1 < n && dps(a[i + 1], sb(j)) <= f { let (x, y) = (root(&mut up, id(i, j)), root(&mut up, id(i + 1, j))); up[x] = y; }
        if j + 1 < m && dps(b[j + 1], sa(i)) <= f { let (x, y) = (root(&mut up, id(i, j)), root(&mut up, id(i, j + 1))); up[x] = y; }
    } }
    let mut out = std::collections::BTreeMap::<usize, Vec<Cell>>::new();
    for i in 0..n { for j in 0..m { if let Some((l, h)) = part(sa(i), sb(j), f) {
        let r = root(&mut up, id(i, j)); let (least, u) = dss(sa(i), sb(j));
        out.entry(r).or_default().push(Cell { i, j, on: (at(sa(i), l), at(sa(i), h)), least, u });
    } } }
    out.into_values().collect()
}
fn least(c: &[Cell]) -> f64 { c.iter().map(|c| c.least).fold(f64::INFINITY, f64::min) }
fn to(c: &[Cell], q: P) -> f64 { c.iter().map(|c| dps(q, c.on)).fold(f64::INFINITY, f64::min) }

#[derive(Clone, Debug)]
pub(super) struct Side { pub v: Vec<P>, pub deg: usize, pub t: Vec<f64>, pub w: bool, pub line: bool, pub seed: u64 }
impl Side {
    pub(super) fn curve(&self) -> (Curve3<f64>, (f64, f64)) {
        let p3 = |q: P| Point3::new(q[0], q[1], 0.0);
        if self.line {
            let l = dist(self.v[0], self.v[1]);
            let d = sub(self.v[1], self.v[0]);
            return (Curve3::line(p3(self.v[0]), UnitVec3::squared(Vec3::new(d[0], d[1], 0.0))), (0.0, l));
        }
        let mut r = Rng::from_seed(self.seed);
        let d = self.deg;
        let (mut net, mut k) = (vec![self.v[0]], vec![self.t[0]; d + 1]);
        for i in 0..self.v.len() - 1 {
            for s in 1..=d { net.push(if s == d { self.v[i + 1] } else { at((self.v[i], self.v[i + 1]), s as f64 / d as f64) }); }
            k.extend(core::iter::repeat_n(self.t[i + 1], d));
        }
        k.push(*self.t.last().unwrap());
        let w = net.iter().map(|_| if self.w { r.log_uniform(0.3, 3.0) } else { 1.0 }).collect();
        let c = NurbsCurve3::new(KnotVector::clamped(k, d).unwrap(), net.into_iter().map(p3).collect(), w).unwrap();
        (Curve3::Nurbs(Arc::new(c)), (self.t[0], *self.t.last().unwrap()))
    }
}
fn side(r: &mut Rng, v: Vec<P>) -> Side {
    let line = v.len() == 2 && r.below(2) == 0;
    let mut t = vec![0.0];
    let how = r.below(3);
    for i in 0..v.len() - 1 {
        let l = dist(v[i], v[i + 1]);
        let dt = match how { 0 => 1.0, 1 => l.max(1e-7) * r.log_uniform(0.03, 30.0), _ => r.log_uniform(1e-6, 1.0) };
        t.push(t[i] + dt);
    }
    Side { v, deg: 1 + r.below(3), t, w: r.below(3) == 0, line, seed: r.below(1 << 30) as u64 }
}
fn sg(r: &mut Rng) -> f64 { if r.below(2) == 0 { 1.0 } else { -1.0 } }
pub(super) fn draw(r: &mut Rng, fam: usize, z: f64) -> (Side, Side) {
    let dir = |a: f64| [a.cos(), a.sin()];
    let add = |a: P, d: P, l: f64| [a[0] + d[0] * l, a[1] + d[1] * l];
    let near = |r: &mut Rng, k: f64| if r.below(3) == 0 { 0.0 } else { sg(r) * r.log_uniform(0.05, k) * z };
    let (a, b) = match fam {
        // small legs about a shared place, then out
        0 => {
            let walk = |r: &mut Rng, most: usize| {
                let mut v = vec![[near(r, 40.0), near(r, 40.0)]];
                let base = r.range(-3.2, 3.2);
                let slim = r.log_uniform(1e-3, 3.0);
                for _ in 0..r.below(most + 1) { let l = r.log_uniform(0.3, 200.0) * z; let d = base + slim * r.range(-1.0, 1.0) + if r.below(2) == 0 { 0.0 } else { core::f64::consts::PI }; v.push(add(*v.last().unwrap(), dir(d), l)); }
                let d = r.range(-3.2, 3.2); let l = r.log_uniform(1e-3, 1.0); v.push(add(*v.last().unwrap(), dir(d), l));
                if r.below(2) == 0 { let d = r.range(-3.2, 3.2); v.insert(0, add(v[0], dir(d), 0.7)); }
                v
            };
            (walk(r, 2), walk(r, 5))
        }
        // corners of any turn, slight ones too, on or by each other
        1 => {
            let bent = |r: &mut Rng, base: f64| {
                let o = [near(r, 40.0), near(r, 40.0)];
                let turn = sg(r) * r.log_uniform(1e-12, 3.0);
                let (l, m) = (r.log_uniform(1e-4, 1.0), r.log_uniform(1e-4, 1.0));
                let mut v = vec![add(o, dir(base), -l), o, add(o, dir(base + turn), m)];
                if r.below(3) == 0 { let c = r.log_uniform(0.05, 60.0) * z; let q = add(o, dir(base + r.range(-1.0, 1.0) * turn), c); v[2] = add(q, dir(base + turn), m); v.insert(2, q); }
                v
            };
            let base = r.range(-3.2, 3.2);
            let lean = if r.below(2) == 0 { r.range(-3.0, 3.0) } else { sg(r) * r.log_uniform(1e-8, 1.0) };
            let a = if r.below(2) == 0 { bent(r, base + lean) } else { let o = [near(r, 40.0), near(r, 40.0)]; let k = if r.below(2) == 0 { 0.0 } else { 0.4 }; vec![add(o, dir(base + lean), -k), add(o, dir(base + lean), 0.6)] };
            (a, bent(r, base))
        }
        // a hilly polyline beside a straight one: stretches of any height
        2 => {
            let n = 2 + r.below(5);
            let scale = r.log_uniform(3.0 * z, 1e-3);
            let hill = |r: &mut Rng| match r.below(5) { 0 | 1 => 0.0, 2 => sg(r) * r.log_uniform(0.1, 9.0) * z, 3 => sg(r) * r.log_uniform(5.0, 60.0) * z, _ => sg(r) * r.log_uniform(5.0 * z, scale.max(6.0 * z)) };
            let mut x = 0.0; let mut b = vec![[0.0, if r.below(2) == 0 { 0.0 } else { hill(r) }]];
            for _ in 0..n { x += scale * r.log_uniform(0.1, 10.0) * if r.below(6) == 0 { -0.5 } else { 1.0 }; b.push([x, hill(r)]); }
            if r.below(2) == 0 { b.push([x + 0.5, sg(r) * r.log_uniform(1e-3, 0.5)]); }
            let far = b.iter().map(|q| q[0]).fold(0.0, f64::max);
            let a0 = if r.below(2) == 0 { 0.0 } else { -r.log_uniform(z, 1.0) };
            let a1 = if r.below(3) == 0 { x.max(a0 + 30.0 * z) } else { far * 1.3 + r.log_uniform(z, 1.0) };
            let mut a = vec![[a0, 0.0], [a1, 0.0]];
            if r.below(3) == 0 { a.insert(1, [a0 + (a1 - a0) * r.range(0.01, 0.99), 0.0]); }
            (a, b)
        }
        // a zigzag of long legs whose corners pass a line by, touch it or cross it
        4 => {
            let n = 2 + r.below(4);
            let mut x = 0.0; let mut b: Vec<P> = vec![];
            let small = r.log_uniform(1e-6, 1.0);
            let mut up = sg(r);
            for _ in 0..=n {
                let h = match r.below(5) { 0 => { up = -up; up * small * r.range(0.1, 1.0) } 1 => up * r.range(1.3, 8.4) * z, 2 => up * r.range(12.0, 60.0) * z, _ => up * small * r.range(0.1, 1.0) };
                b.push([x, h]); x += small * r.log_uniform(0.05, 3.0);
            }
            (vec![[-small * r.range(0.01, 1.0), 0.0], [x + small * r.range(0.0, 1.0), 0.0]], b)
        }
        // a fold with a crossing on a short fast leg, two found places
        _ => {
            let e = 10.0 * z;
            let mut b = vec![[0.0, 0.0]];
            for _ in 0..1 + r.below(2) {
                b.push([r.range(-6.0, 12.0) * e, r.range(1.0, 9.0) * e * sg(r)]);
                let x = r.range(-10.0, 15.0) * e; let h = r.range(0.05, 1.2) * e * sg(r);
                b.push([x, h]); b.push([x + r.range(-0.3, 0.3) * e, -h * r.range(0.3, 1.5)]);
            }
            let q = *b.last().unwrap(); let run = r.log_uniform(1e-6, 1e-1);
            b.push([q[0] + run * sg(r), q[1] + q[1].signum() * run * r.log_uniform(1e-3, 5.0)]);
            let a = vec![[if r.below(2) == 0 { 0.0 } else { -r.log_uniform(z, 1e-2) }, 0.0], [r.log_uniform(1e-5, 1e-1), 0.0]];
            (a, b)
        }
    };
    let (mut a, mut b) = (a, b);
    if r.below(2) == 0 { a.reverse(); }
    if r.below(2) == 0 { b.reverse(); }
    a.dedup(); b.dedup();
    let g = r.range(-3.2, 3.2); let o = if r.below(2) == 0 { [0.0, 0.0] } else { [r.range(-1.0, 1.0), r.range(-1.0, 1.0)] };
    let turn = |v: Vec<P>| v.into_iter().map(|q| [o[0] + q[0] * g.cos() - q[1] * g.sin(), o[1] + q[0] * g.sin() + q[1] * g.cos()]).collect::<Vec<_>>();
    let (a, b) = if r.below(3) == 0 { (a, b) } else { (turn(a), turn(b)) };
    (side(r, a), side(r, b))
}
fn judge(a: &[P], b: &[P], got: &[P], z: f64) -> Vec<String> {
    let mut out = vec![];
    let wide = comps(a, b, 10.01 * z);
    for c in &wide {
        let l = least(c);
        let d = got.iter().map(|q| to(c, *q)).fold(f64::INFINITY, f64::min);
        if l <= 0.9 * z && d > 11.0 * z { out.push(format!("LOST {:.1} zeros from any", d / z)); }
        if l > 1.2 * z && l < 8.5 * z && d > 11.0 * z { out.push(format!("NEAR gap {:.2} at {:.1}", l / z, d / z)); }
    }
    let tight = comps(a, b, 1.5 * z);
    let real: Vec<_> = tight.iter().filter(|c| least(c) <= 0.9 * z).collect();
    for c in &real {
        let d = got.iter().map(|q| to(c, *q)).fold(f64::INFINITY, f64::min);
        if d > 12.0 * z && !out.iter().any(|o| o.starts_with("LOST")) { out.push(format!("SWALLOWED {:.1} zeros from any", d / z)); }
    }
    for q in got {
        if tight.iter().map(|c| to(c, *q)).fold(f64::INFINITY, f64::min) > 2.5 * z { out.push("PHANTOM".into()); }
    }
    for (i, p) in got.iter().enumerate() { for q in &got[..i] {
        if dist(*p, *q) < 9.9 * z || real.iter().any(|c| to(c, *p) < 1.0 * z && to(c, *q) < 1.0 * z) { out.push(format!("DOUBLED {:.2}", dist(*p, *q) / z)); }
    } }
    out
}
#[test]
#[ignore]
fn poly_sweep() {
    use std::io::Write;
    let (seed, from, n) = (var("PC_SEED", 1), var("PC_FROM", 0), var("PC_N", 1000));
    let fams = std::env::var("PC_FAM").ok().map_or(vec![0, 1, 2, 3], |f| vec![f.parse().unwrap()]);
    let z = band().zero();
    let mut f = std::env::var("PC_OUT").ok().map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    for fam in fams {
        let mut count = std::collections::BTreeMap::<String, usize>::new();
        let mut shown = 0; let mut secs = 0.0; let mut worst = (0.0, 0);
        for i in from..from + n {
            let mut r = Rng::from_seed(seed.wrapping_mul(1_000_033).wrapping_add(i * 7 + fam as u64));
            let (a, b) = draw(&mut r, fam, z);
            let ((ca, sa), (cb, sb)) = (a.curve(), b.curve());
            let (pa, pb) = (Span::new(&ca, sa), Span::new(&cb, sb));
            for flip in [false, true] {
                let t0 = std::time::Instant::now();
                let got = if flip { meet(&pb, &pa, band()) } else { meet(&pa, &pb, band()) };
                let s = t0.elapsed().as_secs_f64(); secs += s; if s > worst.0 { worst = (s, i); }
                let pl = |v: &[super::Meeting<f64>]| v.iter().map(|m| [m.point.x, m.point.y]).collect::<Vec<P>>();
                let (say, pts, why) = match &got {
                    Ok(m) if m.shares_a_run() => ("run", pl(&m.points), String::new()),
                    Ok(m) => ("ok", pl(&m.points), String::new()),
                    Err(e) => ("refused", pl(&e.found), format!("{:?}", e.fault).replace(char::is_whitespace, "").chars().take(110).collect()),
                };
                *count.entry(say.into()).or_default() += 1;
                if say == "ok" { *count.entry(format!("ok with {}", pts.len().min(3))).or_default() += 1; }
                let bad = if say == "ok" { judge(&a.v, &b.v, &pts, z) } else { vec![] };
                for x in &bad { *count.entry(format!("BAD {}", x.split(' ').next().unwrap())).or_default() += 1; }
                if !bad.is_empty() && shown < var("PC_SHOW", 3) { shown += 1; println!("fam {fam} i {i} flip {flip}: {bad:?} got {pts:?}\n  a {a:?}\n  b {b:?}"); }
                if let Some(f) = &mut f { writeln!(f, "{fam} {i} {flip} {say} {} {} {}", pts.len(), bad.iter().map(|b| b.split(' ').next().unwrap()).collect::<Vec<_>>().join(","), why).unwrap(); }
            }
        }
        println!("== fam {fam} z {z:e}: {count:?} {secs:.1}s worst {worst:?}");
    }
}
