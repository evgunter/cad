//! Review probe: parts on and near a face's carrier, read by their feet,
//! against a brute-force distance to the face.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, clippy::disallowed_methods)]
use geom::Curve3;
use geom_brep::{NearRun, RunEdge, RunFrom};
use geom_core::{Band, Interval, Point3, RigidMotion, Tol, Vec3};
use std::sync::atomic::Ordering::Relaxed;

use super::rows::on_body;
use super::{PartAt, REVIEW, RUN_CUTS, Read, by_feet, distance_to_trim, lo, past_the_band};
use crate::test_support_fixtures as fixtures;
use crate::{Body, FaceKey};

type P = Point3<f64>;
type V = Vec3<f64>;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { self.r(a.ln(), b.ln()).exp() }
    fn k(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
    fn dir(&mut self) -> V {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}

/// Distance to an arc `c + r(u cos + v sin)`, angle in `[a, b]`.
fn to_arc(p: P, c: P, u: V, v: V, r: f64, (a, b): (f64, f64)) -> f64 {
    let q = p - c;
    let (x, y) = (q.dot(u), q.dot(v));
    let h = q.dot(u.cross(v));
    let tau = core::f64::consts::TAU;
    let t = (y.atan2(x) - a).rem_euclid(tau);
    if t <= b - a { return (x.hypot(y) - r).hypot(h); }
    [a, b].iter().map(|t| (p - (c + u * (r * t.cos()) + v * (r * t.sin()))).norm()).fold(f64::INFINITY, f64::min)
}
fn to_seg(p: P, a: P, b: P) -> f64 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
    (p - (a + d * t)).norm()
}
const X: V = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
const Y: V = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
const Z: V = Vec3 { x: 0.0, y: 0.0, z: 1.0 };
fn within(t: f64, (a, b): (f64, f64)) -> bool { (t - a).rem_euclid(core::f64::consts::TAU) <= b - a }

enum F {
    Torus(f64, f64, (f64, f64), (f64, f64)),
    Cyl(f64, (f64, f64), (f64, f64), bool),
    Cone(f64),
    Ball(f64),
}
impl F {
    fn dist(&self, p: P) -> f64 {
        let o = Point3::new(0.0, 0.0, 0.0);
        let (rho, th) = (p.x.hypot(p.y), p.y.atan2(p.x));
        match *self {
            F::Torus(big, r, us, vs) => {
                let m = (rho - big).hypot(p.z);
                if within(th, us) && within(p.z.atan2(rho - big), vs) { return (m - r).abs(); }
                let mut d = f64::INFINITY;
                for v in [vs.0, vs.1] { d = d.min(to_arc(p, o + Z * (r * v.sin()), X, Y, big + r * v.cos(), us)); }
                for u in [us.0, us.1] { let e = X * u.cos() + Y * u.sin(); d = d.min(to_arc(p, o + e * big, e, Z, r, vs)); }
                d
            }
            F::Cyl(r, us, vs, patch) => {
                if (within(th, us) && p.z >= vs.0 && p.z <= vs.1) == patch { return (rho - r).abs(); }
                let mut d = f64::INFINITY;
                for v in [vs.0, vs.1] { d = d.min(to_arc(p, o + Z * v, X, Y, r, us)); }
                for u in [us.0, us.1] { let e = o + (X * u.cos() + Y * u.sin()) * r; d = d.min(to_seg(p, e + Z * vs.0, e + Z * vs.1)); }
                d
            }
            F::Cone(al) => {
                // the nappe up to z = 1, in the meridian half-plane
                let (s, c) = al.sin_cos();
                let t = (rho * s + p.z * c).clamp(0.0, 1.0 / c);
                (rho - t * s).hypot(p.z - t * c)
            }
            F::Ball(z) => {
                let n = rho.hypot(p.z);
                if p.z / n <= z { return (n - 1.0).abs(); }
                (rho - (1.0 - z * z).sqrt()).hypot(p.z - z)
            }
        }
    }
}

#[derive(Clone)]
enum C {
    Arc(P, V, V, f64, f64),
    Seg(P, V),
    Rat(Vec<P>, Vec<f64>),
}
impl C {
    fn at(&self, t: f64) -> P {
        match self {
            C::Arc(c, u, v, a, b) => *c + *u * (a * t.cos()) + *v * (b * t.sin()),
            C::Seg(p, d) => *p + *d * t,
            C::Rat(q, w) => {
                let b = [(1.0 - t) * (1.0 - t) * w[0], 2.0 * t * (1.0 - t) * w[1], t * t * w[2]];
                let s = b[0] + b[1] + b[2];
                let o = Point3::new(0.0, 0.0, 0.0);
                o + ((q[0] - o) * b[0] + (q[1] - o) * b[1] + (q[2] - o) * b[2]) * (1.0 / s)
            }
        }
    }
    fn part(&self, m: &RigidMotion<f64>, (a, b): (f64, f64)) -> RunEdge<Interval> {
        let curve = match self {
            C::Arc(c, u, v, x, y) => {
                let (c, n, u) = (m.transform_point(*c), m.transform_vec(u.cross(*v)), m.transform_vec(*u));
                if x == y { Curve3::circle(c, n, geom_core::Size::fixture(*x), u) }
                else { Curve3::ellipse(c, n, geom_core::Size::fixture(*x), geom_core::Size::fixture(*y), u).unwrap() }
            }
            C::Seg(p, d) => Curve3::line(m.transform_point(*p), geom_core::UnitVec3::chord(m.transform_vec(*d)).0),
            C::Rat(q, w) => {
                let k = geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
                Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(k, q.iter().map(|p| m.transform_point(*p)).collect(), w.clone()).unwrap()))
            }
        };
        let iv = |x: f64| Interval::from_bounds(x, x);
        RunEdge::new(geom_core::scalar_map::Reads::read_brackets(&curve), (iv(a), iv(b)))
    }
}

fn truth(f: &F, c: &C, (a, b): (f64, f64)) -> f64 {
    let n = 400;
    let d = |t: f64| f.dist(c.at(t));
    let at = |k: usize| a + (b - a) * k as f64 / n as f64;
    let v: Vec<f64> = (0..=n).map(|k| d(at(k))).collect();
    let mut best = v.iter().cloned().fold(f64::INFINITY, f64::min);
    for k in 0..=n {
        let (l, r) = (k.saturating_sub(1), (k + 1).min(n));
        if v[k] <= v[l] && v[k] <= v[r] {
            let (mut x, mut y) = (at(l), at(r));
            for _ in 0..40 {
                let (p, q) = (x + (y - x) * 0.382, x + (y - x) * 0.618);
                if d(p) < d(q) { y = q } else { x = p }
            }
            best = best.min(d(0.5 * (x + y)));
        }
    }
    best
}

fn case(g: &mut R, b: f64) -> Option<(F, Body<f64>, FaceKey, C, (f64, f64), &'static str)> {
    let tau = core::f64::consts::TAU;
    let gap = match g.k(9) { 8 => b * (1.0 + g.lg(1e-7, 1e-2)), 0 => 0.0, 1 => -b * g.lg(0.1, 1e3), 2 | 3 => b * g.r(1.0, 3.0), 4 => b * g.r(0.2, 1.0), _ => b * g.lg(1.05, 1e7) };
    let off = match g.k(6) { 0 => b * g.r(-1.5, 1.5), 1 => 0.1 * b * g.r(-1.2, 1.2), _ => 0.0 };
    let span = |g: &mut R| { let a = g.r(-3.0, 3.0); (a, a + if g.k(3) == 0 { tau } else { g.lg(0.02, 6.2) }) };
    let tol = Tol::witness();
    let o = Point3::new(0.0, 0.0, 0.0);
    let kind = g.k(5);
    let (f, body, face, c, t, n) = match kind {
        0 | 1 => {
            let big = g.lg(2e-5, 5.0);
            let r = if g.k(5) == 0 { b * g.lg(3.0, 100.0) } else { big * if g.k(3) == 0 { g.r(0.9, 0.999) } else { g.lg(0.005, 0.9) } };
            if r < 2.5 * b || big - r < 2.5 * b { return None; }
            let u0 = g.r(-1.0, 1.0);
            let us = (u0, u0 + g.r(0.3, 5.5));
            let v0 = g.r(-3.0, 0.5);
            let vs = (v0, v0 + g.r(0.3, 5.0));
            let (body, face) = crate::boxes::tests::torus_wall(o, Z, X, big, r, us, vs);
            let u = us.1 + gap / (big - r * 0.5).max(r * 0.1);
            let e = X * u.cos() + Y * u.sin();
            let v = vs.1 + gap / r;
            let (c, n) = match g.k(4) {
                0 | 1 => (C::Arc(o + e * big, e, Z, r + off, r + off), "torus tube"),
                2 => (C::Arc(o + Z * ((r + off) * v.sin()), X, Y, big + (r + off) * v.cos(), big + (r + off) * v.cos()), "torus parallel"),
                _ => { let q = (r / big).asin(); let ty = Z.cross(e);
                    (C::Arc(o + ty * r, e * q.cos() + Z * q.sin(), ty, big + off, big + off), "torus villarceau") }
            };
            (F::Torus(big, r, us, vs), body, face, c, span(g), n)
        }
        2 => {
            let r = if g.k(4) == 0 { b * g.lg(8.0, 200.0) } else { g.lg(2e-5, 5.0) };
            let u0 = g.r(-1.0, 1.0);
            let us = (u0, u0 + g.r(0.3, 5.5));
            let h = r.max(1e-5) * g.r(0.3, 3.0);
            let mut body = Body::<f64>::new();
            let face = fixtures::cyl_wall_sheet(&mut body, fixtures::CylFrame::canonical(r), us, (0.0, h), tol);
            let patch = true;
            if g.k(3) != 0 { let a = geom_brep::FaceSense::ALONG; fixtures::set_sheet_sense(&mut body, face, if g.k(2) == 0 { a } else { !a }, tol); }
            let u = us.1 + gap / r;
            let e = X * u.cos() + Y * u.sin();
            let len = h * g.lg(0.1, 4.0);
            let (c, t, n) = match g.k(4) {
                0 => (C::Seg(o + e * (r + off) + Z * (h * g.r(-0.5, 0.5)), Z), (0.0, len), "cyl ruling"),
                1 | 2 => (C::Arc(o + Z * (h + gap), X, Y, r + off, r + off), span(g), "cyl circle"),
                _ => { let q = g.r(0.05, 1.2f64); let d = e * q.cos() + Z * q.sin();
                    (C::Arc(o + Z * (h * g.r(0.0, 1.5)), d, Z.cross(e), (r + off) / q.cos(), r + off), span(g), "cyl ellipse") }
            };
            (F::Cyl(r, us, (0.0, h), patch), body, face, c, t, n)
        }
        3 => {
            let al = g.r(0.1, 1.45f64);
            let (body, face) = fixtures::cone_cap(al, 1.0, tol);
            let u = g.r(0.0, tau);
            let e = X * u.cos() + Y * u.sin();
            let d = e * al.sin() + Z * al.cos();
            let nr = e * al.cos() - Z * al.sin();
            let (c, t, n) = match g.k(4) {
                0 => { let s = 1.0 / al.cos() + gap; (C::Seg(o + d * s + nr * off, d), (0.0, g.lg(0.01, 3.0)), "cone ruling past the rim") }
                1 => { let s = gap; (C::Seg(o - d * s + nr * off, -d), (0.0, g.lg(0.01, 3.0)), "cone other nappe") }
                2 => { let s = 1.0 / al.cos() + gap; let q = o + d * s + nr * off; (C::Arc(o + Z * q.z, X, Y, q.x.hypot(q.y), q.x.hypot(q.y)), span(g), "cone circle") }
                _ => { let s = gap.abs() + b * 0.1; (C::Arc(o - Z * (s * al.cos()), X, Y, s * al.sin(), s * al.sin()), span(g), "cone small circle, other nappe") }
            };
            (F::Cone(al), body, face, c, t, n)
        }
        _ => {
            let z = g.r(-0.9, 0.9f64);
            let (body, face) = fixtures::sphere_cap(z, tol);
            let q = z.acos() - gap;
            let (c, t, n) = match g.k(3) {
                0 => (C::Arc(o + Z * ((1.0 + off) * q.cos()), X, Y, (1.0 + off) * q.sin(), (1.0 + off) * q.sin()), span(g), "ball parallel"),
                1 => { let l = g.lg(0.1, 2.0 * q); (C::Arc(o, Z, X, 1.0 + off, 1.0 + off), (-q + l.min(q * 1.9) * 0.0, q - l * 0.0), "ball over the pole") }
                _ => { let a = g.dir(); let u = a.cross(Vec3::new(0.3, 0.5, 0.8)).normalize(); (C::Arc(o, u, a.cross(u), 1.0 + off, 1.0 + off), span(g), "ball great circle") }
            };
            (F::Ball(z), body, face, c, t, n)
        }
    };
    if let C::Arc(_, _, _, a, bb) = &c { if !(*a > 2e-8 && *bb > 2e-8) { return None; } }
    // now and then as its rational quadratic
    if let C::Arc(p, u, v, a, bb) = &c {
        if g.k(4) == 0 {
            let th = (t.1 - t.0).min(1.8);
            let (m, h) = (t.0 + 0.5 * th, 0.5 * th);
            let q = |x: f64, k: f64| *p + *u * (a * k * x.cos()) + *v * (bb * k * x.sin());
            return Some((f, body, face, C::Rat(vec![q(t.0, 1.0), q(m, 1.0 / h.cos()), q(t.0 + th, 1.0)], vec![1.0, h.cos(), 1.0]), (0.0, 1.0), n));
        }
    }
    Some((f, body, face, c, t, n))
}

#[test]
fn brute() {
    let ev = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (n, seed) = (ev("PROBE_N", 500), ev("PROBE_SEED", 1));
    let muts: Vec<u8> = std::env::var("PROBE_MUTS").unwrap_or("0,1".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let band = Band::linear(Tol::witness()).unwrap();
    let b = band.escalate();
    let mut g = R(0x9E3779B97F4A7C15 ^ seed.wrapping_mul(0xD1342543DE82EF95));
    for _ in 0..10 { g.u(); }
    let turned = RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::new(2.0, 3.0, 6.0).normalize(), 0.9)
        .and_then(|m| m.translated(Vec3::new(30.0, -50.0, 70.0))).unwrap();
    // per kind and mutant: asked, clear, in band, none, wrong clears, wrong refusals, seconds, slowest
    let mut table = std::collections::BTreeMap::<(String, u8), [f64; 8]>::new();
    let (mut lost, mut gained) = (0, 0);
    let t_all = std::time::Instant::now();
    let secs = ev("PROBE_SECS", 45);
    let mut slow: Vec<(f64, String)> = vec![];
    let mut asks = [0.0f64; 5];
    let mut near = 0;
    let mut skipped = 0;
    let mut clock = [0.0f64; 4];
    std::panic::set_hook(Box::new(|_| {}));
    for i in 0..n {
        if t_all.elapsed().as_secs() > secs { break; }
        let t = std::time::Instant::now();
        let made = {
            let g = std::panic::AssertUnwindSafe(&mut g);
            std::panic::catch_unwind(move || { let g = g; case(g.0, b) })
        };
        clock[0] += t.elapsed().as_secs_f64();
        let Ok(Some((mut f, body, face, c, span, what))) = made else { skipped += 1; continue };
        if let F::Cyl(r, us, vs, patch) = &mut f {
            // Which side of the loop the face is, by its middle.
            let u = 0.5 * (us.0 + us.1);
            let mid = Point3::new(*r * u.cos(), *r * u.sin(), 0.5 * vs.1).map(|x| Interval::from_bounds(x, x));
            REVIEW.store(1, Relaxed);
            *patch = on_body(&body, face, None, band, |w, _, regions| matches!(by_feet(&PartAt::Point(mid), w, 1.5 * b, regions, band), Some(Read::InBand(_))));
        }
        let pose = if g.k(2) == 0 { RigidMotion::identity() } else { turned };
        let t = std::time::Instant::now();
        let Ok(moved) = crate::transform_rigid(&body, &pose) else { skipped += 1; continue };
        clock[1] += t.elapsed().as_secs_f64();
        let part = c.part(&pose, span);
        let t = std::time::Instant::now();
        let d = truth(&f, &c, span);
        clock[2] += t.elapsed().as_secs_f64();
        let t_body = std::time::Instant::now();
        let mut answers = vec![];
        on_body(&moved, face, None, band, |w, keyed, regions| {
            let from = RunFrom::Edge(&part);
            let targets = keyed.all_parts();
            let mut all = NearRun::of(from, &targets).unwrap();
            while all.cuts() < RUN_CUTS / 4 && !past_the_band(lo(all.low()), band) && all.step() {}
            let Some(low) = distance_to_trim(from, keyed, all, band) else { return };
            {
                REVIEW.store(0, Relaxed);
                let t = std::time::Instant::now();
                let on = super::on_the_carrier(&PartAt::Edge(&part), w.surface, low, band);
                let s = t.elapsed().as_secs_f64();
                let k = usize::from(on.is_some());
                asks[k] += 1.0;
                asks[2 + k] += s;
                asks[4] = asks[4].max(s);
                slow.push((s, format!("ask {what} on {} trim-band {:.2e} true {:.3} bands", on.is_some(), low - b, d / b)));
            }
            if d > 0.5 * b && d < 3.0 * b { near += 1; }
            for &m in &muts {
                REVIEW.store(m, Relaxed);
                let t = std::time::Instant::now();
                let got = by_feet(&PartAt::Edge(&part), w, low, regions, band);
                let s = t.elapsed().as_secs_f64();
                let k = what.to_string() + if matches!(c, C::Rat(..)) { " (spline)" } else { "" };
                let e = table.entry((k, m)).or_default();
                e[0] += 1.0;
                e[6] += s;
                e[7] = e[7].max(s);
                let slack = 1e-13 + 1e-6 * b;
                match &got {
                    Some(Read::Clear) => { e[1] += 1.0; if d <= b - slack { e[4] += 1.0; println!("WRONG CLEAR seed {seed} case {i} mutant {m} {what} true {:.6} bands", d / b); } }
                    Some(Read::InBand(_)) => { e[2] += 1.0; if d > b + slack { e[5] += 1.0; println!("WRONG REFUSAL seed {seed} case {i} mutant {m} {what} true {:.6} bands", d / b); } }
                    Some(_) => {}
                    None => e[3] += 1.0,
                }
                answers.push((m, matches!(got, Some(Read::Clear)), s));
            }
            REVIEW.store(255, Relaxed);
        });
        clock[3] += t_body.elapsed().as_secs_f64();
        if let [(0, a, x), (1, z, y), ..] = answers[..] {
            slow.push((x, format!("by_feet mutant 0, against {y:.3}s on main, {what} trim clear {a} {z} true {:.3} bands", d / b)));
            if z && !a { lost += 1; println!("LOST seed {seed} case {i} {what} true {:.4} bands", d / b); }
            if a && !z { gained += 1; }
        }
    }
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    for q in slow.iter().take(8) { println!("{:.3}s {}", q.0, q.1); }
    println!("asked alone: off {} in {:.3}s, on {} in {:.3}s, slowest {:.3}s; near the band {near}", asks[0], asks[2], asks[1], asks[3], asks[4]);
    println!("skipped {skipped} fixture {:.1}s pose {:.1}s truth {:.1}s body {:.1}s", clock[0], clock[1], clock[2], clock[3]);
    println!("lost {lost} gained {gained}");
    println!("{:46} m  asked clear inband none wrongC wrongR  secs slowest", "kind");
    for ((k, m), e) in table { println!("{k:46} {m} {:6} {:5} {:6} {:4} {:6} {:6} {:7.3} {:7.4}", e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7]); }
}

/// What the ask costs a part about a band's zero off a torus, by which main
/// read it: the same parts by both readings.
#[test]
fn cost_beside_a_torus() {
    let seed: u64 = std::env::var("PROBE_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let band = Band::linear(Tol::witness()).unwrap();
    let (b, eps) = (band.escalate(), band.zero());
    let mut g = R(0x9E3779B97F4A7C15 ^ seed.wrapping_mul(0xD1342543DE82EF95));
    for _ in 0..10 { g.u(); }
    let o = Point3::new(0.0, 0.0, 0.0);
    let (us, vs) = ((0.3, 1.8), (-1.0, 1.0));
    let t_all = std::time::Instant::now();
    let mut rows = vec![];
    let mut i = 0;
    while t_all.elapsed().as_secs() < 45 {
        i += 1;
        let (big, r) = [(2e-2, 5e-3), (2.0, 0.5), (0.1, 0.02), (2e-3, 5e-4)][g.k(4)];
        let (body, face) = crate::boxes::tests::torus_wall(o, Z, X, big, r, us, vs);
        let gap = b * [20.0, 200.0, 2e3, 2e4][g.k(4)];
        let u = us.1 + gap / big;
        let e = X * u.cos() + Y * u.sin();
        let m = eps * g.r(0.6, 1.4);
        let shift = g.dir() * m;
        let which = g.k(3);
        let (c, what) = match which {
            0 => (C::Arc(o + e * big + shift, e, Z, r, r), "tube"),
            1 => { let v = vs.1 + gap / r; let q = big + r * v.cos(); (C::Arc(o + Z * (r * v.sin()) + shift, X, Y, q, q), "parallel") }
            _ => { let q = (r / big).asin(); let ty = Z.cross(e); (C::Arc(o + ty * r + shift, e * q.cos() + Z * q.sin(), ty, big, big), "villarceau") }
        };
        let a = g.r(-1.0, 1.0);
        let span = (a, a + g.r(0.1, 2.0));
        let part = c.part(&RigidMotion::identity(), span);
        on_body(&body, face, None, band, |w, keyed, regions| {
            let from = RunFrom::Edge(&part);
            let targets = keyed.all_parts();
            let mut all = NearRun::of(from, &targets).unwrap();
            while all.cuts() < RUN_CUTS / 4 && !past_the_band(lo(all.low()), band) && all.step() {}
            let Some(low) = distance_to_trim(from, keyed, all, band) else { return };
            if low <= b { return; }
            let mut s = [0.0; 2];
            let mut clear = [false; 2];
            for m in [1u8, 0] {
                REVIEW.store(m, Relaxed);
                let t = std::time::Instant::now();
                clear[m as usize] = matches!(by_feet(&PartAt::Edge(&part), w, low, regions, band), Some(Read::Clear));
                s[m as usize] = t.elapsed().as_secs_f64();
            }
            rows.push((s[0] - s[1], format!("case {i} {what} R {big} r {r} gap {:.0} bands, {:.2} eps off, span {:.2}: main {:.3}s {}, head {:.3}s {}", gap / b, m / eps, span.1 - span.0, s[1], clear[1], s[0], clear[0]), s));
        });
    }
    REVIEW.store(255, Relaxed);
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for q in rows.iter().take(10) { println!("{:+.3}s {}", q.0, q.1); }
    println!("{} parts: main {:.2}s head {:.2}s; {} cost over 0.5s more", rows.len(), rows.iter().map(|q| q.2[1]).sum::<f64>(), rows.iter().map(|q| q.2[0]).sum::<f64>(), rows.iter().filter(|q| q.0 > 0.5).count());
}
