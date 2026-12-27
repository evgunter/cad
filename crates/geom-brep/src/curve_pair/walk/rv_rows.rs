//! Review hunts for PR 11931 (endless seam). Never merged. Each row prints a
//! tally and the draws it calls wrong; `RV_SEED`, `RV_SECS` steer it.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code, unused)]

use std::sync::Arc;
use std::time::Instant;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{PairAt, Read, window_over};
use crate::curve_pair::polish;
use crate::curve_pair::{Hit, Meetings, MeetRefusal, Span, meet};

pub(super) struct Rng(u64);
impl Rng {
    pub(super) fn new(s: u64) -> Self { Self(s.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1234_5678_9abc_def1) }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn n(&mut self, k: usize) -> usize { (self.next() % k as u64) as usize }
    fn s(&mut self) -> f64 { if self.n(2) == 0 { 1.0 } else { -1.0 } }
}
fn env(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

type P = [f64; 3];
fn add(a: P, b: P, k: f64) -> P { [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]] }
fn dist(a: P, b: P) -> f64 { let d = add(a, b, -1.0); (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() }
fn pt(c: &Curve3<f64>, t: f64) -> P { let p = c.eval(t); [p.x, p.y, p.z] }

/// Bezier legs joined at full knots, `degree` each, at the given knots.
pub(super) fn legs(degree: usize, knots: &[f64], net: &[P], w: &[f64]) -> Curve3<f64> {
    let mut k = vec![knots[0]; degree + 1];
    for (i, &x) in knots.iter().enumerate().skip(1) {
        let m = if i + 1 == knots.len() { degree + 1 } else { degree };
        k.extend(vec![x; m]);
    }
    let pts = net.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(k, degree).unwrap(), pts, w.to_vec()).unwrap()))
}

/// A curve with its span, whether endless, and its knots.
pub(super) struct C { pub(super) c: Curve3<f64>, pub(super) span: (f64, f64), pub(super) endless: bool, pub(super) knots: Vec<f64> }
impl C {
    pub(super) fn span(&self) -> Span<'_, f64> {
        let s = Span::new(&self.c, self.span);
        if self.endless { s.endless() } else { s }
    }
    /// Samples: even, and closing on every knot from both sides.
    fn samples(&self, even: usize) -> Vec<f64> {
        let (a, b) = self.span;
        let w = b - a;
        let mut v: Vec<f64> = (0..=even).map(|k| a + w * k as f64 / even as f64).collect();
        for &k in self.knots.iter().chain([&a, &b]) {
            v.push(k);
            for j in 0..52 { let d = w * 10f64.powf(-0.25 * j as f64); v.push(k + d); v.push(k - d); }
        }
        v.retain(|&t| t >= a && t <= b);
        v.sort_by(f64::total_cmp); v.dedup(); v
    }
}

fn least(f: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64) -> (f64, f64) {
    const G: f64 = 0.618_033_988_749_894_8;
    let (mut x, mut y) = (b - G * (b - a), a + G * (b - a));
    let (mut fx, mut fy) = (f(x), f(y));
    for _ in 0..70 {
        if fx < fy { b = y; y = x; fy = fx; x = b - G * (b - a); fx = f(x); }
        else { a = x; x = y; fx = fy; y = a + G * (b - a); fy = f(y); }
    }
    if fx < fy { (x, fx) } else { (y, fy) }
}

/// Distance from `q` to `b`'s span, by its samples and a descent.
fn off(b: &C, bs: &[(f64, P)], q: P) -> f64 {
    if let Curve3::Line(_) = b.c {
        let (p0, p1) = (pt(&b.c, b.span.0), pt(&b.c, b.span.1));
        let d = add(p1, p0, -1.0);
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let e = add(q, p0, -1.0);
        let t = ((e[0] * d[0] + e[1] * d[1] + e[2] * d[2]) / l).clamp(0.0, l);
        return dist(q, add(p0, d, t / l));
    }
    let ds: Vec<f64> = bs.iter().map(|(_, p)| dist(*p, q)).collect();
    let mut best = f64::INFINITY;
    let floor = ds.iter().copied().fold(f64::INFINITY, f64::min);
    let n = ds.len();
    for i in 0..n {
        let low = (i == 0 || ds[i - 1] >= ds[i]) && (i + 1 == n || ds[i + 1] >= ds[i]);
        if !low || ds[i] > 3.0 * floor + 0.02 { continue; }
        let f = |t: f64| dist(pt(&b.c, t), q);
        if i > 0 { best = best.min(least(&f, bs[i - 1].0, bs[i].0).1); }
        if i + 1 < n { best = best.min(least(&f, bs[i].0, bs[i + 1].0).1); }
        best = best.min(ds[i]);
    }
    best
}

/// The stretches of `a` within `e` of `b`: each its least distance and where.
/// `None` where one lies too near an edge of the band to say.
#[derive(Debug, Clone)]
pub(super) struct Truth { meets: Vec<f64>, open: usize, unsure: bool }
pub(super) fn truth(a: &C, b: &C, z: f64) -> Truth { truth_at(a, b, z, &[]) }
/// With the places `at` of `a` among its samples, and those between them.
fn truth_at(a: &C, b: &C, z: f64, at: &[f64]) -> Truth {
    let fwd = |c: &C| C { c: c.c.clone(), span: (c.span.0.min(c.span.1), c.span.0.max(c.span.1)), endless: c.endless, knots: c.knots.clone() };
    let (a, b) = (&fwd(a), &fwd(b));
    let e = 10.0 * z;
    let bs: Vec<(f64, P)> = b.samples(if matches!(b.c, Curve3::Line(_)) { 2 } else { 240 }).into_iter().map(|t| (t, pt(&b.c, t))).collect();
    let d = |t: f64| off(b, &bs, pt(&a.c, t));
    let mut ss = a.samples(400);
    for &t in at { let w = a.span.1 - a.span.0; ss.push(t); for j in 0..40 { let h = w * 10f64.powf(-0.3 * j as f64); ss.push(t + h); ss.push(t - h); } }
    ss.retain(|&t| t >= a.span.0 && t <= a.span.1); ss.sort_by(f64::total_cmp); ss.dedup();
    let v: Vec<f64> = ss.iter().map(|&t| d(t)).collect();
    let n = ss.len();
    // Least places, in order.
    let mut mins: Vec<(f64, f64)> = Vec::new();
    for i in 0..n {
        let low = (i == 0 || v[i - 1] >= v[i]) && (i + 1 == n || v[i + 1] >= v[i]);
        if !low { continue; }
        if v[i] > 0.1 + 0.0 * z { continue; }
        let mut c = vec![(ss[i], v[i])];
        if i > 0 { c.push(least(&d, ss[i - 1], ss[i])); }
        if i + 1 < n { c.push(least(&d, ss[i], ss[i + 1])); }
        for x in c { if x.1 <= 1.3 * e { mins.push(x); } }
    }
    mins.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out = Truth { meets: vec![], open: 0, unsure: false };
    let mut groups: Vec<(f64, f64, f64)> = Vec::new(); // (least place, least, last place)
    for &(t, g) in &mins {
        if g > 0.93 * e { if g < 1.07 * e { out.unsure = true; } continue; }
        if let Some(l) = groups.last_mut() {
            // The most between.
            let (p, q) = (l.2, t);
            let mut most = 0f64;
            for k in 0..=200 { most = most.max(d(p + (q - p) * k as f64 / 200.0)); }
            for (s, dd) in ss.iter().zip(&v) { if *s > p && *s < q { most = most.max(*dd); } }
            if most <= 1.1 * e {
                if most > 0.9 * e { out.unsure = true; }
                if g < l.1 { l.0 = t; l.1 = g; }
                l.2 = t;
                continue;
            }
        }
        groups.push((t, g, t));
    }
    // Over the seam of an endless span the first and the last are one.
    if a.endless && groups.len() > 1 {
        let (f, l) = (groups[0], groups[groups.len() - 1]);
        let mut most = 0f64;
        for k in 0..=100 {
            most = most.max(d(a.span.0 + (f.0 - a.span.0) * k as f64 / 100.0)).max(d(l.2 + (a.span.1 - l.2) * k as f64 / 100.0));
        }
        if most <= 1.1 * e {
            if most > 0.9 * e { out.unsure = true; }
            let l = groups.pop().unwrap();
            if l.1 < groups[0].1 { groups[0] = (l.0, l.1, groups[0].2); }
        }
    }
    for (t, g, _) in groups {
        if g < 0.93 * z { out.meets.push(t); } else if g > 1.07 * z { out.open += 1; } else { out.unsure = true; }
    }
    out
}

type Met = Result<Meetings<f64>, MeetRefusal<f64>>;

/// What is wrong with an answer, if anything.
fn judge(a: &C, b: &C, met: &Met, tr: &Truth, z: f64, first: bool) -> Option<String> {
    let points = match met { Ok(m) => &m.points, Err(r) => &r.found };
    for m in points {
        let (oa, ob) = if first { (m.on_a, m.on_b) } else { (m.on_b, m.on_a) };
        let (ta, tb) = (a.span().at(oa), b.span().at(ob));
        let tol = 1e-12;
        let inn = |c: &C, t: f64| matches!(c.c, Curve3::Circle(_) | Curve3::Ellipse(_)) || (t >= c.span.0.min(c.span.1) - tol && t <= c.span.0.max(c.span.1) + tol);
        if !inn(a, ta) || !inn(b, tb) { return Some(format!("OFF SPAN {ta} {tb}")); }
        let g = dist(pt(&a.c, ta), pt(&b.c, tb));
        if g > 2.1 * z { return Some(format!("GAP {g:e} at {ta} {tb}")); }
    }
    let Ok(m) = met else { return None };
    if m.shared.is_some() || tr.unsure { return None; }
    if tr.open > 0 { return Some(format!("ANSWERED OVER A GAP: {} listed, truth {tr:?}", m.points.len())); }
    if m.points.len() != tr.meets.len() { return Some(format!("COUNT {} for {:?}: {:?}", m.points.len(), tr.meets, m.points.iter().map(|m| (m.on_a, m.on_b)).collect::<Vec<_>>())); }
    None
}

/// Legs through `at`, whose tangent leaves it along `phi` one way and `phi + bend` the other.
fn joint(rng: &mut Rng, at: P, phi: f64, bend: f64, plane: bool, z: f64) -> C {
    let degree = 1 + rng.n(3);
    let long = [rng.lg(3e-3, 0.5), rng.lg(3e-3, 0.5)];
    let curl = if degree == 1 { 0.0 } else { [0.0, 0.05, 0.5][rng.n(3)] };
    let dir = |f: f64| [f.cos(), f.sin(), 0.0];
    let mut mk = |rng: &mut Rng, f: f64, l: f64| -> Vec<P> {
        let d = dir(f);
        let nn = [-d[1], d[0], 0.0];
        (1..=degree).map(|k| {
            let x = l * k as f64 / degree as f64 * if k == 1 { rng.r(0.4, 1.4) } else { 1.0 };
            let mut p = add(at, d, x);
            if k > 1 { p = add(p, nn, curl * l * rng.r(-1.0, 1.0)); if !plane { p[2] += curl * l * rng.r(-1.0, 1.0); } }
            p
        }).collect()
    };
    let back = mk(rng, phi + std::f64::consts::PI, long[0]);
    let on = mk(rng, phi + bend, long[1]);
    let mut net: Vec<P> = back.into_iter().rev().collect();
    net.push(at);
    net.extend(on);
    let knots = [0.0, rng.r(0.2, 1.5), 2.0];
    let rational = rng.n(2) == 1;
    let w: Vec<f64> = net.iter().map(|_| if rational { rng.lg(0.2, 5.0) } else { 1.0 }).collect();
    C { c: legs(degree, &knots, &net, &w), span: (0.0, 2.0), endless: false, knots: knots[1..2].to_vec() }
}

/// A closed loop through `at` along `phi` at its seam or at a knot inside, bent by `bend` there.
fn looped(rng: &mut Rng, at: P, phi: f64, bend: f64, size: f64, plane: bool) -> C {
    let inside = rng.n(3) == 0;
    let rational = rng.n(2) == 1;
    let d = |f: f64| [f.cos(), f.sin(), 0.0];
    let (o, i) = (d(phi + bend), d(phi));
    let up = [-phi.sin(), phi.cos(), 0.0];
    let half = if inside { 2 } else { 1 + rng.n(3) };
    // Cubic arcs from `at` round and back, smooth at the other knots.
    let mut stops: Vec<(P, P)> = Vec::new(); // point, tangent
    let turns = std::f64::consts::TAU / (half as f64 + 1.0);
    for k in 1..=half {
        let a = turns * k as f64;
        let r = size * rng.r(0.8, 1.2);
        let mut p = add(add(at, i, r * a.sin()), up, r * (1.0 - a.cos()));
        if !plane { p[2] += size * rng.r(-0.3, 0.3); }
        let mut t = add([i[0] * a.cos(), i[1] * a.cos(), 0.0], up, a.sin());
        if !plane { t[2] += rng.r(-0.3, 0.3); }
        stops.push((p, t));
    }
    let kn = size * turns / 3.0;
    let all: Vec<(P, P, P)> = std::iter::once((at, i, o)).chain(stops.iter().map(|&(p, t)| (p, t, t))).collect();
    let n = all.len();
    let start = if inside { 1 } else { 0 };
    let mut net = vec![all[start].0];
    let mut knots = vec![0.0];
    let mut w = vec![1.0];
    for k in 0..n {
        let (p, _, out) = all[(start + k) % n];
        let (q, into, _) = all[(start + k + 1) % n];
        let (f, g) = (rng.r(0.5, 1.3), rng.r(0.5, 1.3));
        net.push(add(p, out, kn * f));
        net.push(add(q, into, -kn * g));
        net.push(q);
        for _ in 0..3 { w.push(if rational { rng.lg(0.3, 3.0) } else { 1.0 }); }
        let last = *knots.last().unwrap();
        knots.push(last + rng.lg(0.2, 3.0));
    }
    let c = legs(3, &knots, &net, &w);
    let top = *knots.last().unwrap();
    let inner = knots[1..knots.len() - 1].to_vec();
    C { c, span: (0.0, top), endless: true, knots: inner }
}

/// The other curve: passes through `at` along `phi`.
fn other(rng: &mut Rng, at: P, phi: f64, z: f64, kind: usize) -> C {
    let d = [phi.cos(), phi.sin(), 0.0];
    let nn = [-d[1], d[0], 0.0];
    let l = rng.lg(0.02, 1.0);
    match kind {
        0 => {
            let from = add(at, d, -l * rng.r(0.1, 0.9));
            C { c: Curve3::line(Point3::new(from[0], from[1], from[2]), UnitVec3::along(Vec3::new(d[0], d[1], 0.0))), span: (0.0, l), endless: false, knots: vec![] }
        }
        1 | 2 => {
            let r = rng.lg(0.05, 5.0);
            let s = rng.s();
            let c = add(at, nn, r * s);
            let f = -phi.sin() * -s; // direction from the centre to `at`
            let out = [-nn[0] * s, -nn[1] * s];
            let _ = f;
            let a0 = -rng.r(0.05, 0.4);
            let w = 0.5;
            if kind == 1 {
                C { c: Curve3::circle(Point3::new(c[0], c[1], c[2]), Vec3::unit_z(), Size::fixture(r), Vec3::new(out[0], out[1], 0.0)), span: (a0, a0 + w), endless: false, knots: vec![] }
            } else {
                let q = r * rng.r(0.4, 2.0);
                C { c: Curve3::ellipse(Point3::new(c[0], c[1], c[2]), Vec3::unit_z(), Size::fixture(r), Size::fixture(q), Vec3::new(out[0], out[1], 0.0)).unwrap(), span: (a0, a0 + w), endless: false, knots: vec![] }
            }
        }
        3 => { // smooth spline with inner simple knot
            let mut net: Vec<P> = Vec::new();
            for k in 0..5 { let x = (k as f64 - 2.0) * l / 4.0; net.push(add(add(at, d, x), nn, 0.3 * x * x / l * rng.r(-1.0, 1.0))); }
            net[2] = at; 
            let pts = net.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect();
            let w: Vec<f64> = (0..5).map(|_| rng.lg(0.3, 3.0)).collect();
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.8, 1.3, 2.0, 2.0, 2.0], 2).unwrap();
            C { c: Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv, pts, w).unwrap())), span: (0.0, 2.0), endless: false, knots: vec![0.8, 1.3] }
        }
        4 => joint(rng, at, phi, rng_bend(&mut Rng(1)), true, z),
        _ => { let mut b = small_bend(rng); if rng.n(3) == 0 { b = 0.0; } joint(rng, at, phi, b, true, z) }
    }
}
fn rng_bend(_: &mut Rng) -> f64 { 0.0 }
fn small_bend(rng: &mut Rng) -> f64 {
    rng.s() * match rng.n(6) { 0 => 0.0, 1 => rng.lg(1e-9, 1e-3), 2 => rng.lg(1e-3, 0.1), 3 | 4 => rng.r(0.05, 0.6), _ => rng.r(0.6, 2.8) }
}

/// `RV_MODE`: 1 tiny loops, 2 two loops, 3 a loop whose two ends lie apart by up to two zeros, 4 a loop run backwards.
fn draw_loops(rng: &mut Rng, z: f64, mode: usize) -> (C, C, String) {
    let phi = rng.r(0.0, 6.28);
    // `RV_SMOOTH`: no corner on either loop, and polynomial.
    let smooth = env("RV_SMOOTH", 0.0) > 0.0;
    let bend = if rng.n(3) == 0 && !smooth { small_bend(rng) } else { 0.0 };
    let at = [rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), 0.0];
    let size = if mode == 1 { rng.lg(15.0, 3e3) * z } else { rng.lg(1e-2, 1.0) };
    let mut a = looped(rng, at, phi, bend, size, true);
    let lean = rng.s() * rng.lg(1e-2, 1.57);
    let far = [0.0, rng.r(0.0, 1.0) * if mode == 1 { size } else { 30.0 * z }, rng.r(0.0, 3.0) * z, rng.lg(1.0, 1e5) * z][rng.n(4)] * rng.s();
    let g = phi + if rng.n(2) == 0 { 1.5707963 } else { 0.0 };
    let q = add(at, [g.cos(), g.sin(), 0.0], far);
    let kind = rng.n(if smooth { 3 } else { 4 });
    let mut b = if mode == 2 { let s = rng.lg(1e-2, 1.0); let bb = if rng.n(3) == 0 && !smooth { small_bend(rng) } else { 0.0 }; looped(rng, q, phi + lean, bb, s, true) } else { other(rng, q, phi + lean, z, kind) };
    let mut gap = 0.0;
    if mode == 3 || mode == 4 {
        let Curve3::Nurbs(n) = &a.c else { unreachable!() };
        let mut net: Vec<P> = n.control().iter().map(|p| [p.x, p.y, p.z]).collect();
        let mut w: Vec<f64> = n.weights().to_vec();
        let top = a.span.1;
        if mode == 3 {
            gap = rng.lg(0.01, 9.9) * z; let h = rng.r(0.0, 6.28);
            let l = net.len() - 1; net[l] = add(net[l], [h.cos(), h.sin(), 0.0], gap);
        }
        let mut k = vec![0.0]; k.extend(&a.knots); k.push(top);
        if mode == 4 { a.span = (top, 0.0); }
        if mode == 3 { a.c = legs(3, &k, &net, &w); }
    }
    let label = format!("what 9 size {size:e} bend {bend:e} lean {lean:e} far {:e}z kind {kind} plane true endless true mode {mode} gap {:.2}z", far / z, gap / z);
    (a, b, label)
}

pub(super) fn draw(rng: &mut Rng, z: f64) -> (C, C, String) {
    let mode = env("RV_MODE", 0.0) as usize;
    if mode > 0 { return draw_loops(rng, z, mode); }
    let phi = rng.r(0.0, 6.28);
    let bend = small_bend(rng);
    let at = [rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), 0.0];
    let plane = rng.n(4) != 0;
    let what = rng.n(4);
    let mut size = 0.0;
    let one = match what {
        0 | 1 => { size = match rng.n(3) { 0 => rng.lg(1e2, 1e5) * z, _ => rng.lg(1e-2, 1.0) }; looped(rng, at, phi, bend, size, plane) }
        2 => joint(rng, at, phi, bend, plane, z),
        _ => { // polyline of many vertices
            let n = 4 + rng.n(20);
            let mut net = vec![]; let mut f = phi; let k0 = 1 + rng.n(n - 2);
            let l = rng.lg(5.0 * z, 0.1);
            let mut p = [0.0; 3];
            let mut ls = vec![];
            for k in 0..n { net.push(p); let ll = l * rng.lg(0.2, 5.0); ls.push(ll); let mut g = f; if k >= k0 { g += 0.0; } p = add(p, [g.cos(), g.sin(), 0.0], ll); f += if k + 1 == k0 { bend } else if rng.n(2) == 0 { rng.r(-0.3, 0.3) } else { rng.lg(1e-9, 1e-2) }; }
            let shift = net[k0];
            for q in net.iter_mut() { *q = add(add(*q, shift, -1.0), at, 1.0); }
            let mut kn = vec![0.0]; for k in 0..n - 1 { let l = *kn.last().unwrap(); kn.push(l + ls[k] / ls[0] * rng.lg(0.5, 2.0)); }
            let top = *kn.last().unwrap();
            C { c: legs(1, &kn, &net, &vec![1.0; n]), span: (0.0, top), endless: false, knots: kn[1..n - 1].to_vec() }
        }
    };
    let lean = rng.s() * match rng.n(3) { 0 => rng.lg(1e-4, 0.1), 1 => rng.r(0.1, 1.5), _ => rng.r(0.5, 1.57) };
    let far = match rng.n(4) { 0 => 0.0, 1 => rng.lg(0.01, 3.0), 2 => rng.lg(1.0, 60.0), _ => rng.lg(10.0, 1e5) } * z * rng.s();
    // Off the joint, along the first leg and square to the other.
    let g = phi + if rng.n(2) == 0 { 0.0 } else { bend } + if rng.n(2) == 0 { 1.5707963 } else { 0.0 };
    let mut q = add(at, [g.cos(), g.sin(), 0.0], far);
    if !plane { q[2] += z * [0.0, 0.5, 4.0, 30.0][rng.n(4)] * rng.s(); }
    let kind = rng.n(6);
    let two = other(rng, q, phi + lean, z, kind);
    let label = format!("what {what} size {size:e} bend {bend:e} lean {lean:e} far {:e}z kind {kind} plane {plane} endless {}", far / z, one.endless);
    (one, two, label)
}

/// `RV_OUT`: each draw's two outcomes, one a line, to set beside another tree's.
#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_hunt() {
    let (seed, secs) = (env("RV_SEED", 1.0) as u64, env("RV_SECS", 40.0));
    let z = env("RV_Z", 1e-9);
    let n = env("RV_N", 1e9) as u64;
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut out = String::new();
    let ids: Option<Vec<u64>> = std::env::var("RV_IDS").ok().map(|p| std::fs::read_to_string(p).unwrap().split_whitespace().map(|x| x.parse().unwrap()).collect());
    let start = Instant::now();
    let (mut answered, mut refused, mut wrong, mut met, mut unsure, mut slow) = (0, 0, 0, 0, 0, 0.0f64);
    for k in 0..n {
        if start.elapsed().as_secs_f64() > secs { break; }
        let id = match ids.as_ref() { Some(v) => match v.get(k as usize) { Some(&i) => i, None => break }, None => seed * 10_000_000 + k };
        let mut rng = Rng::new(id);
        let (a, b, label) = draw(&mut rng, z);
        let tr = if ids.is_some() || env("RV_TRUTH", 0.0) > 0.0 { truth(&a, &b, z) } else { Truth { meets: vec![], open: 0, unsure: true } };
        if tr.unsure { unsure += 1; }
        for first in [true, false] {
            let t = Instant::now();
            let r = if first { meet(&a.span(), &b.span(), band) } else { meet(&b.span(), &a.span(), band) };
            slow = slow.max(t.elapsed().as_secs_f64());
            match &r { Ok(m) => { answered += 1; if !m.points.is_empty() { met += 1; } } Err(_) => refused += 1 }
            let mut bad = judge(&a, &b, &r, &tr, z, first);
            if let (Some(_), Ok(m)) = (&bad, &r) {
                let at: Vec<f64> = m.points.iter().map(|m| a.span().at(if first { m.on_a } else { m.on_b })).collect();
                bad = judge(&a, &b, &r, &truth_at(&a, &b, z, &at), z, first);
            }
            if let Some(w) = &bad { wrong += 1; println!("WRONG {id} {first} {label}: {w}"); }
            use std::fmt::Write as _;
            let said = match &r { Ok(m) => format!("ok{}", m.points.len()), Err(r) => format!("no {:?}", r.fault).chars().take(150).collect() };
            writeln!(out, "{id} {first} {} | {said} | {label} | truth {} open {} unsure {}", if bad.is_some() { "BAD" } else { "." }, tr.meets.len(), tr.open, tr.unsure).unwrap();
        }
    }
    if let Ok(p) = std::env::var("RV_OUT") { std::fs::write(p, out).unwrap(); }
    println!("z {z:e} seed {seed}: answered {answered} (meeting {met}) refused {refused} wrong {wrong} unsure {unsure} slowest {slow:.2}s");
}

// ---- Bounds: claim 1 and claim 2, on `Read::turns_near` and `polish::bound`.

fn arc_len(c: &C, u: f64, v: f64) -> f64 {
    let (lo, hi) = (u.min(v), u.max(v));
    let mut cuts = vec![lo];
    cuts.extend(c.knots.iter().copied().filter(|&k| k > lo && k < hi));
    cuts.push(hi);
    const X: [f64; 5] = [0.0, 0.538_469_310_105_683_1, -0.538_469_310_105_683_1, 0.906_179_845_938_664, -0.906_179_845_938_664];
    const W: [f64; 5] = [0.568_888_888_888_888_9, 0.478_628_670_499_366_47, 0.478_628_670_499_366_47, 0.236_926_885_056_189_08, 0.236_926_885_056_189_08];
    let mut sum = 0.0;
    for w in cuts.windows(2) {
        for j in 0..2 {
            let (a, b) = (w[0] + (w[1] - w[0]) * j as f64 / 2.0, w[0] + (w[1] - w[0]) * (j + 1) as f64 / 2.0);
            for i in 0..5 {
                sum += W[i] * 0.5 * (b - a) * c.c.deriv(0.5 * (a + b) + 0.5 * (b - a) * X[i]).norm();
            }
        }
    }
    sum
}
/// The parameter `x` metres on from `u`, held to the span.
fn on(c: &C, u: f64, x: f64) -> f64 {
    let end = if x > 0.0 { c.span.1 } else { c.span.0 };
    if arc_len(c, u, end) <= x.abs() { return end; }
    let (mut a, mut b) = (u, end);
    for _ in 0..48 { let m = 0.5 * (a + b); if arc_len(c, u, m) < x.abs() { a = m } else { b = m } }
    0.5 * (a + b)
}
fn signed(c: &C, u: f64, v: f64) -> f64 { arc_len(c, u, v) * (v - u).signum() }

#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_bounds() {
    let (seed, secs) = (env("RV_SEED", 1.0) as u64, env("RV_SECS", 40.0));
    let start = Instant::now();
    let (mut n, mut bounded, mut jumpy, mut windows, mut wjumpy, mut wrong) = (0u64, 0, 0, 0, 0, 0);
    let (mut tight, mut wtight, mut path, mut pairs) = (0f64, 0f64, 0f64, 0u64);
    while start.elapsed().as_secs_f64() < secs {
        let id = seed * 10_000_000 + n;
        n += 1;
        let mut rng = Rng::new(id);
        let phi = rng.r(0.0, 6.28);
        let scale = rng.lg(1e-7, 1e-2);
        let both = rng.n(3) != 0;
        let bends = |rng: &mut Rng| rng.s() * [0.0, rng.r(0.0, 0.25), rng.r(0.0, 0.6), rng.lg(1e-6, 0.1)][rng.n(4)];
        let (ba, bb) = (bends(&mut rng), if both { bends(&mut rng) } else { 0.0 });
        let plane = rng.n(3) != 0;
        let a = joint(&mut rng, [0.0; 3], phi, ba, plane, 0.0);
        let lean = rng.s() * rng.r(0.02, 1.57);
        let g = rng.r(0.0, 6.28);
        let far = [0.0, rng.r(0.0, 1.0)][rng.n(2)] * scale;
        let mut at = [far * g.cos(), far * g.sin(), 0.0];
        if !plane { at[2] = scale * rng.r(-0.3, 0.3); }
        let b = joint(&mut rng, at, phi + lean, bb, plane, 0.0);
        let near = |rng: &mut Rng, c: &C| { let x = [0.0, rng.r(-1.0, 1.0), rng.r(-0.1, 0.1)][rng.n(3)] * scale; on(c, c.knots[0], x) };
        let (s, t) = (near(&mut rng, &a), near(&mut rng, &b));
        let rho = scale * rng.lg(0.2, 5.0);
        let (sa, sb) = (a.span(), b.span());
        let (ra, rb) = (Read::of(&sa), Read::of(&sb));
        let pair = PairAt::of((&ra, s), (&rb, t));
        let turns = pair.turns(rho);
        if !turns.curvature.is_finite() { continue; }
        let gap = |u: f64, v: f64| dist(pt(&a.c, u), pt(&b.c, v));
        let (a0, a1, b0, b1) = (on(&a, s, -rho), on(&a, s, rho), on(&b, t, -rho), on(&b, t, rho));
        let label = format!("{id} bends {ba:.4} {bb:.4} lean {lean:.4} scale {scale:e} rho {rho:e} K {:e} J {:e}", turns.curvature, turns.jump);
        if let Some(r) = pair.beside(turns, rho).ok().flatten() {
            if r < rho * 1.4142 {
                bounded += 1;
                if turns.jump > 0.01 { jumpy += 1; }
                // The least over the box, by a grid and a pattern search from its best three.
                let m = 24;
                let mut g: Vec<(f64, f64, f64)> = Vec::new();
                let mut us: Vec<f64> = (0..=m).map(|k| a0 + (a1 - a0) * k as f64 / m as f64).collect(); us.push(s); if a.knots[0] > a0 && a.knots[0] < a1 { us.push(a.knots[0]); }
                let mut vs: Vec<f64> = (0..=m).map(|k| b0 + (b1 - b0) * k as f64 / m as f64).collect(); vs.push(t); if b.knots[0] > b0 && b.knots[0] < b1 { vs.push(b.knots[0]); }
                for &u in &us { for &v in &vs { g.push((gap(u, v), u, v)); } }
                g.sort_by(|x, y| x.0.total_cmp(&y.0));
                let mut best = g[0];
                for k in [0usize, 7, 60] {
                    let mut c = g[k];
                    let (mut hu, mut hv) = ((a1 - a0) / m as f64, (b1 - b0) / m as f64);
                    while hu > 1e-13 * (1.0 + a1.abs()) {
                        let mut moved = false;
                        for (i, j) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
                            let (u, v) = ((c.1 + i * hu).clamp(a0, a1), (c.2 + j * hv).clamp(b0, b1));
                            let d = gap(u, v);
                            if d < c.0 { c = (d, u, v); moved = true; }
                        }
                        if !moved { hu *= 0.5; hv *= 0.5; }
                    }
                    if c.0 < best.0 { best = c; }
                }
                let x = arc_len(&a, s, best.1).hypot(arc_len(&b, t, best.2));
                if r > 1e-12 { tight = tight.max(x / r); }
                if x > r * (1.0 + 1e-6) + 1e-11 { wrong += 1; println!("BESIDE {label}: x {x:e} r {r:e} least {:e} own {:e}", best.0, gap(s, t)); }
            }
        }
        let e = gap(s, t).max(1e-13) * [1.0, 2.0, 2.01, 5.0][rng.n(4)] + rho * [0.0, 1e-3, 0.03, 0.1][rng.n(4)];
        let Ok(band) = Band::new(e * 0.1, e) else { continue };
        let w = window_over(&pair, rho, band);
        if w.reach.is_finite() {
            windows += 1;
            if turns.jump > 0.01 { wjumpy += 1; }
            let own = gap(s, t);
            let mut inb: Vec<(f64, f64)> = vec![];
            for _ in 0..24 {
                let u = rng.r(a0, a1);
                let u = if rng.n(2) == 0 { u } else { on(&a, s, (w.reach.min(rho)) * rng.r(-1.0, 1.0)) };
                let f = |v: f64| gap(u, v);
                let k = b.knots[0].clamp(b0, b1);
                let (p, q) = (least(&f, b0, k), least(&f, k, b1));
                let c = if p.1 < q.1 { p } else { q };
                if c.1 > e { continue; }
                // Out to the edge of the band, one way.
                let mut v = c.0;
                let to = if rng.n(2) == 0 { b0 } else { b1 };
                if f(to) > e { let (mut i, mut o) = (c.0, to); for _ in 0..40 { let m = 0.5 * (i + o); if f(m) <= e { i = m } else { o = m } } v = i; }
                if rng.n(4) == 0 { v = c.0; }
                if f(v) > e { continue; }
                inb.push((u, v));
            }
            for &(u, v) in &inb {
                pairs += 1;
                let (x, y) = (signed(&a, s, u), signed(&b, t, v));
                let m = x.abs().max(y.abs());
                wtight = wtight.max(m / w.reach);
                if m > w.reach * (1.0 + 1e-6) + 1e-11 { wrong += 1; println!("REACH {label}: m {m:e} reach {:e} e {e:e}", w.reach); }
                if gap(u, v) < w.floor - 1e-13 { wrong += 1; println!("FLOOR {label}: {:e} under {:e}", gap(u, v), w.floor); }
                if own <= e * 0.5 {
                    let mut most = 0f64;
                    for k in 1..12 { let f = k as f64 / 12.0; most = most.max(gap(on(&a, s, x * f), on(&b, t, y * f))); }
                    path = path.max(most / e);
                    if most > e * (1.0 + 1e-6) + 1e-12 { wrong += 1; println!("PATH {label}: {:e} of e", most / e); }
                }
            }
        }
    }
    println!("seed {seed}: draws {n}, beside bounded {bounded} ({jumpy} with a jump past 0.01), tightest {tight:.3}; windows {windows} ({wjumpy}), pairs {pairs}, tightest reach {wtight:.3}, way {path:.4} e; wrong {wrong}");
}

/// **Two corners in the reach leave no bound**, wherever the pair stands between them. Red where the
/// reach is not widened by the way to the knot: the farther corner's jump is then left out.
#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_two() {
    let bent = legs(1, &[0.0, 1.0, 2.0, 3.0], &[[-1.0, 0.0, 0.0], [0.0; 3], [1.0, 0.1, 0.0], [2.0, 0.5, 0.0]], &[1.0; 4]);
    let c = C { c: bent, span: (0.0, 3.0), endless: false, knots: vec![1.0, 2.0] };
    let span = c.span();
    let read = Read::of(&span);
    let mut bad = 0;
    for u in [1.02, 1.1, 1.3, 1.5, 1.7, 1.9, 1.98] {
        for reach in [0.1, 0.3, 0.45, 0.55, 0.7, 0.95, 1.05] {
            let (near, far) = (arc_len(&c, u, 1.0).min(arc_len(&c, u, 2.0)), arc_len(&c, u, 1.0).max(arc_len(&c, u, 2.0)));
            let t = read.turns_near(u, reach);
            if far < reach && t.curvature.is_finite() { bad += 1; println!("TWO u {u} reach {reach}: {t:?}"); }
            let one = [1.0, 2.0].into_iter().filter(|&k| arc_len(&c, u, k) < reach).count() == 1;
            if one && t.curvature.is_finite() && t.jump < 0.05 { bad += 1; println!("ONE u {u} reach {reach}: {t:?}"); }
            let _ = near;
        }
    }
    println!("two corners: bad {bad}");
}

// ---- Boxes: claim 4.

fn legs_at<T: geom::StoresFoot>(degree: usize, knots: &[f64], net: &[[T; 2]]) -> Curve3<T> {
    let mut k = vec![knots[0]; degree + 1];
    for (i, &x) in knots.iter().enumerate().skip(1) { let m = if i + 1 == knots.len() { degree + 1 } else { degree }; k.extend(vec![x; m]); }
    let kv = geom_core::spline::Knots::from(KnotVector::clamped(k, degree).unwrap());
    let pts = net.iter().map(|p| Point3::new(p[0], p[1], T::zero())).collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv.fixture_at(T::from_f64), pts, vec![T::one(); net.len()]).unwrap()))
}

#[derive(Clone, Copy, Debug)]
struct Pose { loopy: bool, degree: usize, bend: f64, lean: f64, off: f64, half: f64, which: usize, swap: bool, z: f64 }

fn rec<T: geom::StoresFoot>(p: Pose, x: T) -> (Option<usize>, std::collections::BTreeSet<String>, std::collections::BTreeSet<String>, String) {
    let k = T::from_f64;
    let zero = T::zero();
    // `x` moves the line, or the end of the second leg (the bend).
    let (off, tilt) = if p.which == 0 { (k(p.off) + x, zero) } else { (k(p.off), x) };
    let (c, s) = (p.bend.cos(), p.bend.sin());
    let (curve, top) = if p.loopy {
        let raw = [[0.0, 0.0], [0.9 * c, 0.9 * s], [1.1, 0.8], [0.1, 0.8], [-0.7, 0.8], [-0.9, 0.0], [0.0, 0.0]];
        let mut net: Vec<[T; 2]> = raw.iter().map(|q| [k(q[0]), k(q[1])]).collect();
        net[1][1] = net[1][1] + tilt;
        (legs_at(3, &[0.0, 0.7, 2.0], &net), 2.0)
    } else {
        let mut net = vec![[k(-0.04), zero]];
        for i in 1..=p.degree { let f = i as f64 / p.degree as f64; net.push([k(-0.04 * (1.0 - f)), zero]); }
        for i in 1..=p.degree { let f = i as f64 / p.degree as f64; net.push([k(0.06 * c * f), k(0.06 * s * f) + tilt * k(f)]); }
        (legs_at(p.degree, &[0.0, 0.7, 2.0], &net), 2.0)
    };
    let way = Vec3::new(k(p.lean.cos()), k(p.lean.sin()), zero);
    let at = Point3::new(off, zero, zero);
    let line = Curve3::line(at - way * k(0.0473), UnitVec3::along(way));
    let line = Span::new(&line, (zero, k(0.1)));
    let round = Span::new(&curve, (zero, k(top)));
    let round = if p.loopy { round.endless() } else { round };
    let bracket = geom_core::k_stats::Bracket::open();
    let band = Band::new(p.z, 10.0 * p.z).unwrap();
    let met = if p.swap { meet(&round, &line, band) } else { meet(&line, &round, band) };
    let log = bracket.finish();
    let fault = met.as_ref().err().map(|r| format!("{:?}", r.fault).chars().take(120).collect::<String>()).unwrap_or_default();
    (met.ok().map(|m| m.points.len()),
     log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect(),
     log.escalations.iter().map(|e| e.predicate().to_string()).collect(), fault)
}

#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_boxes() {
    use geom_core::sym::{ParamSymbol, with_session_retry};
    use geom_core::{Interval, Sym, SymBudget, SymRetry, SymRules};
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    let (seed, secs) = (env("RV_SEED", 1.0) as u64, env("RV_SECS", 40.0));
    let start = Instant::now();
    let (mut n, mut certified, mut opened, mut wrong, mut mixed, mut lost, mut said) = (0u64, 0, 0, 0, 0, 0, 0);
    while start.elapsed().as_secs_f64() < secs {
        let id = seed * 10_000_000 + n;
        n += 1;
        let mut rng = Rng::new(id);
        let z = [1e-9, 1e-9, 1e-6, 1.37e-12][rng.n(4)];
        let lean = [1.0, rng.r(0.05, 1.5)][rng.n(2)];
        // The bend about the bound, where the sine at the second leg is the jump's.
        let mut at = 0.0; { let g = |b: f64| (lean - b).sin() / 2f64.sqrt() - 2.0 * (b / 2.0).sin(); let (mut lo, mut hi) = (0.0, lean); for _ in 0..50 { let m = 0.5 * (lo + hi); if g(m) > 0.0 { lo = m } else { hi = m } } at = lo; }
        let bend = match rng.n(6) { 0 => 0.0, 1 => at * rng.r(0.0, 1.0), 2 => at * (1.0 + rng.s() * rng.lg(1e-9, 1e-2)), 3 => at * rng.r(0.7, 1.2), 4 => rng.lg(1e-9, 1e-2), _ => -at * rng.r(0.0, 1.2) };
        let knife = env("RV_KNIFE", 0.0) > 0.0;
        let bend = if knife { rng.r(0.9, 1.5) * at } else { bend };
        let which = rng.n(3).min(1);
        let half = if knife { rng.lg(1e-3, 1.0) * z } else if which == 0 { rng.lg(1e-9, 1e-2).min(rng.lg(0.01, 3.0) * z) } else { rng.lg(1e-9, 1e-2) * 0.06 };
        let off = [0.0, rng.r(-20.0, 20.0), rng.r(-300.0, 300.0), rng.s() * half / z][if knife { 3 * rng.n(2) } else { rng.n(4) }] * z;
        let p = Pose { loopy: rng.n(3) == 0, degree: 1 + rng.n(3), bend, lean, off, half, which, swap: rng.n(2) == 0, z };
        let read = || {
            let i = Interval::from_bounds(-half, half);
            let x = Sym::param_over(ParamSymbol::new(1), i, -half, half);
            rec::<Sym<Interval>>(p, x)
        };
        let b = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0;
        if n % 50 == 0 { eprintln!("{n}"); }
        let ms: Vec<_> = [-half, -0.4 * half, 0.0, 0.37 * half, half].into_iter().map(|x| rec::<f64>(p, x)).collect();
        if ms.iter().any(|m| m.0 != ms[0].0) { mixed += 1; }
        if b.2.is_empty() { certified += 1; }
        if b.0.is_some() {
            opened += 1;
            for (i, m) in ms.iter().enumerate() {
                let extra: Vec<_> = b.1.difference(&m.1).collect();
                if b.0 != m.0 || !extra.is_empty() {
                    if b.0 != m.0 || b.2.is_empty() { wrong += 1; } else { said += 1; }
                    println!("BOX {id} member {i} {p:?}: box {:?} open {:?} member {:?} {}, extra {extra:?}, member open {:?}", b.0, b.2, m.0, m.3, m.2);
                    break;
                }
            }
        }
        if ms.iter().all(|m| m.0 == Some(1)) && b.0.is_none() { lost += 1; }
    }
    println!("seed {seed}: boxes {n}, none open {certified}, answered {opened}, extra but open {said}, members differ {mixed}, all members one and box refuses {lost}, wrong {wrong}");
}

/// One draw, `RV_ID`, said in full.
#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_one() {
    let (id, z) = (env("RV_ID", 0.0) as u64, env("RV_Z", 1e-9));
    let (a, b, label) = draw(&mut Rng::new(id), z);
    println!("{label}\n{:?} {:?}\n{:?} {:?}\nknots {:?} {:?}", a.c, a.span, b.c, b.span, a.knots, b.knots);
    println!("truth from a {:?}\ntruth from b {:?}", truth(&a, &b, z), truth(&b, &a, z));
    let band = Band::new(z, 10.0 * z).unwrap();
    for r in [meet(&a.span(), &b.span(), band), meet(&b.span(), &a.span(), band)] {
        match r { Ok(m) => println!("OK {:?}", m.points), Err(r) => println!("NO {:?} found {:?}", r.fault, r.found) }
    }
}

/// Fixed poses at a corner, for the two trees to be set side by side.
#[test]
#[ignore = "a review hunt: prints, and asserts nothing"]
fn rv_grid() {
    let z = env("RV_Z", 1e-9);
    let band = Band::new(z, 10.0 * z).unwrap();
    let say = |a: &Span<'_, f64>, b: &Span<'_, f64>| [meet(a, b, band), meet(b, a, band)].map(|r| match r { Ok(m) => format!("ok{}", m.points.len()), Err(_) => "no".to_string() }).join("/");
    let line = |at: P, f: f64, l: f64| Curve3::line(Point3::new(at[0] - l * f.cos(), at[1] - l * f.sin(), at[2]), UnitVec3::along(Vec3::new(f.cos(), f.sin(), 0.0)));
    let bent = |b: f64| legs(1, &[0.0, 0.7, 2.0], &[[-0.04, 0.0, 0.0], [0.0; 3], [0.06 * b.cos(), 0.06 * b.sin(), 0.0]], &[1.0; 3]);
    println!("a line passes h zeros above a corner of an open polyline; rows bend, columns h = 11 15 20 30 50 100 200");
    for lean in [1.0, 1.57] { for b in [0.0, 0.1, 0.2, 0.3, 0.38, 0.41, 0.6] {
        let c = bent(b);
        let v: Vec<String> = [11.0, 15.0, 20.0, 30.0, 50.0, 100.0, 200.0].iter().map(|h| { let l = line([0.0, 0.0, h * z], lean, 0.047); say(&Span::new(&l, (0.0, 0.1)), &Span::new(&c, (0.0, 2.0))) }).collect();
        println!("lean {lean} bend {b}: {}", v.join(" "));
    } }
    println!("a line crosses an open joint at x = off zeros (0 the joint, below it the first leg), lean 1; columns off = -40 -20 -10 -3 -1 -0.1 0 0.1 1 3 10 20 40");
    for b in [0.35, 0.39, 0.42, 0.45, 0.5, 0.58, 0.62] {
        let c = bent(b);
        let v: Vec<String> = [-40.0, -20.0, -10.0, -3.0, -1.0, -0.1, 0.0, 0.1, 1.0, 3.0, 10.0, 20.0, 40.0].iter().map(|x| { let l = line([x * z, 0.0, 0.0], 1.0, 0.0473); say(&Span::new(&l, (0.0, 0.1)), &Span::new(&c, (0.0, 2.0))) }).collect();
        println!("bend {b}: {}", v.join(" "));
    }
    println!("a line through the corner of a closed square, at `lean` to its first side, crossing into it; seam at that corner, then at the next");
    for degree in 1..=3usize { for seam in 0..2usize {
        let q = [[0.0, 0.0], [0.1, 0.0], [0.1, 0.1], [0.0, 0.1]];
        let mut net: Vec<P> = vec![[q[seam][0], q[seam][1], 0.0]];
        for k in 0..4 { let (f, t) = (q[(seam + k) % 4], q[(seam + k + 1) % 4]); for i in 1..=degree { let x = i as f64 / degree as f64; net.push([f[0] + x * (t[0] - f[0]), f[1] + x * (t[1] - f[1]), 0.0]); } }
        let w = vec![1.0; net.len()];
        let c = legs(degree, &[0.0, 1.0, 2.0, 3.0, 4.0], &net, &w);
        let v: Vec<String> = [0.2, 0.5, 0.785, 1.2, 2.0, 2.5].iter().map(|&f| { let l = line([0.0; 3], f, 0.0473); say(&Span::new(&l, (0.0, 0.1)), &Span::new(&c, (0.0, 4.0)).endless()) }).collect();
        println!("degree {degree} seam {seam}: {}", v.join(" "));
    } }
}
