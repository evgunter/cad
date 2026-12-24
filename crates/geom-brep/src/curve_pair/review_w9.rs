//! Review probes (not for merge).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::print_stdout, warnings)]
use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;
use std::sync::Arc;

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Interval, Point3, Real, Vec3};

use super::meet_rows::{circle, flat_ellipse, line};
use super::{Hit, MeetingKind, Span, meet, walk};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn sg(&mut self) -> f64 { if self.u() < 0.5 { -1.0 } else { 1.0 } }
}
fn band(eps: f64) -> Band { Band::new(eps, 10.0 * eps).unwrap() }

/// A planar signed gap to the second carrier.
#[derive(Clone, Debug)]
enum To { Line(f64, f64, f64, f64), Circle(f64, f64, f64), Ellipse(f64, f64, f64, f64, f64) }
impl To {
    fn d(&self, p: Point3<f64>) -> f64 {
        match *self {
            To::Line(x, y, c, s) => -(p.x - x) * s + (p.y - y) * c,
            To::Circle(x, y, r) => ((p.x - x).powi(2) + (p.y - y).powi(2)).sqrt() - r,
            To::Ellipse(x, y, phi, a, b) => {
                let (dx, dy) = (p.x - x, p.y - y);
                let (u, v) = (dx * phi.cos() + dy * phi.sin(), -dx * phi.sin() + dy * phi.cos());
                let f = (u / a).powi(2) + (v / b).powi(2) - 1.0;
                let g = 2.0 * ((u / (a * a)).powi(2) + (v / (b * b)).powi(2)).sqrt();
                f / g
            }
        }
    }
}
/// Truth about the in-band stretch through `t0`: `Some(true)` it crosses, `Some(false)` it comes
/// out on the side it went in, `None` where an end of `[lo,hi]` is reached in band.
fn truth(at: &dyn Fn(f64) -> f64, t0: f64, step: f64, e: f64, (lo, hi): (f64, f64)) -> Option<bool> {
    let go = |dir: f64| {
        let mut h = step;
        let mut t = t0;
        loop {
            t += dir * h;
            h *= 1.03;
            if t < lo || t > hi || (t - t0).abs() > 7.0 { return None; }
            let d = at(t);
            if d.abs() > e { return Some(d > 0.0); }
        }
    };
    Some(go(1.0)? != go(-1.0)?)
}

/// Claim 1: random splines against a line or a circle near tangency, `crosses` read at pairs
/// all over the in-band stretch.
#[test]
fn w9_crosses_never_on_a_touch_a() { crosses_never(0x9E3779B97F4A7C15) }
#[test]
fn w9_crosses_never_on_a_touch_b() { crosses_never(0x1234567) }
#[test]
fn w9_crosses_never_on_a_touch_c() { crosses_never(0xABCDEF0123) }
fn crosses_never(seed: u64) {
    let mut g = Rng(seed);
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    for case in 0..5000 {
        let eps = [1e-3, 1e-4, 1e-6, 1e-9][(g.u() * 4.0) as usize];
        let e = 10.0 * eps;
        let deg = 2 + (g.u() * 3.0) as usize;
        let inner = (g.u() * 4.0) as usize;
        let mut kn = vec![0.0; deg + 1];
        let mut xs: Vec<f64> = (0..inner).map(|_| g.r(0.05, 0.95)).collect();
        xs.sort_by(f64::total_cmp);
        // sometimes a crease: a knot of full multiplicity
        if inner > 0 && g.u() < 0.2 { let k = xs[0]; for _ in 1..deg { xs.insert(0, k); } }
        kn.extend(&xs);
        kn.extend(vec![1.0; deg + 1]);
        let nc = kn.len() - deg - 1;
        let amp = g.lg(1e-3, 1.0);
        let mono = g.u() < 0.7;
        let pts: Vec<_> = (0..nc)
            .map(|i| {
                let x = if mono { i as f64 / (nc - 1) as f64 + g.r(-0.1, 0.1) } else { g.r(0.0, 1.0) };
                Point3::new(x, amp * g.r(-1.0, 1.0), 0.0)
            })
            .collect();
        let rational = g.u() < 0.3;
        let w: Vec<f64> = (0..nc).map(|_| if rational { g.lg(0.2, 5.0) } else { 1.0 }).collect();
        let Ok(kv) = KnotVector::clamped(kn, deg) else { continue };
        let Ok(net) = geom::NurbsCurve3::new(kv, pts, w) else { continue };
        let c = Curve3::Nurbs(Arc::new(net));
        let u0 = g.r(0.05, 0.95);
        let (p, d) = c.ders1(u0);
        if d.norm() < 1e-6 { continue }
        let tilt = if g.u() < 0.5 { 0.0 } else { g.sg() * g.lg(1e-6, 0.5) };
        let ang = d.y.atan2(d.x) + tilt;
        let off = g.r(-1.0, 1.0) * e;
        let (cs, sn) = (ang.cos(), ang.sin());
        let foot = (p.x - sn * off, p.y + cs * off);
        let (other, to, par): (Curve3<f64>, To, Box<dyn Fn(Point3<f64>) -> f64>) = if g.u() < 0.6 {
            (line([foot.0, foot.1, 0.0], [cs, sn, 0.0]), To::Line(foot.0, foot.1, cs, sn),
             Box::new(move |q: Point3<f64>| (q.x - foot.0) * cs + (q.y - foot.1) * sn))
        } else {
            let r = g.lg(1e-2, 10.0).max(20.0 * e);
            let s = g.sg();
            let (cx, cy) = (foot.0 - sn * r * s, foot.1 + cs * r * s);
            (circle([cx, cy, 0.0], UP, r), To::Circle(cx, cy, r),
             Box::new(move |q: Point3<f64>| (q.y - cy).atan2(q.x - cx)))
        };
        let (sa, sb) = (Span::new(&c, (0.0, 1.0)), Span::new(&other, (-20.0, 20.0)));
        let sb = if matches!(to, To::Circle(..)) { Span::new(&other, (-PI, PI)) } else { sb };
        // circle's own parameter origin need not be +x
        let base = other.eval(0.0);
        let dir = other.deriv(0.0);
        let shift = if let To::Circle(cx, cy, _) = to { (base.y - cy).atan2(base.x - cx) } else { 0.0 };
        let turn = if let To::Circle(cx, cy, _) = to { ((base.x - cx) * dir.y - (base.y - cy) * dir.x).signum() } else { 1.0 };
        let gap = |u: f64| to.d(c.eval(u));
        for _ in 0..6 {
            // a point somewhere in the band's stretch about u0
            let mut u = u0 + g.sg() * g.lg(1e-9, 0.3);
            if !(0.0..=1.0).contains(&u) || gap(u).abs() > e { u = u0; }
            if gap(u).abs() > e { continue }
            let q = c.eval(u);
            let t = turn * (par(q) - shift);
            if (other.eval(t) - q).norm() > 1.01 * e { *n.entry("bad foot".into()).or_default() += 1; continue; }
            let says = walk::crosses(&sa, &sb, (u, t), band(eps));
            let says2 = walk::crosses(&sb, &sa, (t, u), band(eps));
            if says != says2 { *n.entry("order differs".into()).or_default() += 1; }
            let tr = truth(&gap, u, 1e-3 * eps.sqrt(), e, (0.0, 1.0));
            *n.entry(format!("{says} vs {tr:?}")).or_default() += 1;
            if says && tr == Some(false) {
                bad += 1;
                if bad < 6 { println!("COUNTER case {case} eps {eps:e} u {u} t {t} {to:?} {c:?}"); }
            }
        }
    }
    println!("{n:#?}");
    assert_eq!(bad, 0);
}

fn conic(g: &mut Rng, eps: f64, tiny: bool) -> (Curve3<f64>, To, f64) {
    // an ellipse or a circle about the origin; returns its tightest radius
    let a = if tiny { g.lg(6.0 * eps, 200.0 * eps) } else { g.lg(1e-2, 10.0) };
    if g.u() < 0.5 {
        (circle([0.0; 3], UP, a), To::Circle(0.0, 0.0, a), a)
    } else {
        let b = a * g.lg(0.05, 0.98);
        (flat_ellipse([0.0, 0.0], [1.0, 0.0], a, b), To::Ellipse(0.0, 0.0, 0.0, a, b), b * b / a)
    }
}

/// Second read: conic pairs and lines near tangency, either way round, on any turn: each kind
/// against the truth of its in-band stretch, each touch's sides and its ends.
fn second(seed: u64) {
    let mut g = Rng(seed);
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    let down = [0.0, 0.0, -1.0];
    for _ in 0..25000 {
        let eps = [1e-4, 1e-6, 1e-9][(g.u() * 3.0) as usize];
        let e = 10.0 * eps;
        let ax = |g: &mut Rng| if g.u() < 0.5 { UP } else { down };
        let conic_at = |g: &mut Rng, c: Point3<f64>, a: f64, b: f64, phi: f64| -> Curve3<f64> {
            let z = Vec3::from_array(ax(g));
            if a == b { circle([c.x, c.y, 0.0], [0.0, 0.0, z.z], a) } else {
                Curve3::ellipse(c, z, geom_core::Size::fixture(a), geom_core::Size::fixture(b), Vec3::new(phi.cos(), phi.sin(), 0.0)).unwrap()
            }
        };
        let size = |g: &mut Rng| if g.u() < 0.45 { g.lg(1.02 * eps, 200.0 * eps) } else { g.lg(1e-2, 10.0) };
        let a = size(&mut g);
        let b = if g.u() < 0.5 { a } else { a * g.lg(0.05, 0.98) };
        let o = Point3::new(0.0, 0.0, 0.0);
        let ca = conic_at(&mut g, o, a, b, 0.0);
        let ta = if a == b { To::Circle(0.0, 0.0, a) } else { To::Ellipse(0.0, 0.0, 0.0, a, b) };
        let th = if g.u() < 0.3 { [0.0, PI / 2.0, PI][(g.u() * 3.0) as usize] } else { g.r(0.0, TAU) };
        let (p, d) = ca.ders1(th);
        let speed = d.norm();
        let d = d.normalize();
        let grad = { let (x, y) = (p.x / (a * a), p.y / (b * b)); let l = (x * x + y * y).sqrt(); Vec3::new(x / l, y / l, 0.0) };
        let ka = a * b / (speed * speed * speed);
        let exact = g.u() < 0.5;
        let depth = if exact { g.r(-0.95, 0.95) * eps } else { g.sg() * g.lg(0.01 * eps, 1e4 * eps) };
        let at = p - grad * depth;
        let what = (g.u() * 3.0) as usize;
        // `kb` signed along `-grad`: positive bends as `a` does
        let (cb, tb, sb, name, kb) = match what {
            0 => { let s = g.sg(); (line([at.x, at.y, 0.0], [s * d.x, s * d.y, 0.0]), To::Line(at.x, at.y, d.x, d.y), (-30.0, 30.0), "line", 0.0) }
            _ => {
                let r = size(&mut g);
                let r2 = if what == 1 { r } else { r * g.lg(0.05, 0.98) };
                let s = g.sg();
                let along = g.u() < 0.5;
                let (axis, reach, k) = if along { (d, r2, r2 / (r * r)) } else { (grad, r, r / (r2 * r2)) };
                let c = at + grad * (reach * s);
                let phi = axis.y.atan2(axis.x);
                let cb = conic_at(&mut g, c, r, r2, phi);
                let to = if what == 1 { To::Circle(c.x, c.y, r) } else { To::Ellipse(c.x, c.y, phi, r, r2) };
                let from = g.r(-9.0, 9.0);
                (cb, to, (from, from + TAU), if s > 0.0 { "conic out" } else { "conic in" }, -s * k)
            }
        };
        // the second runs on a's inner side iff it bends more, inward; the first on b's inner side likewise
        let second_inside = kb > ka;
        let first_in_second = name == "conic in" && ka > kb;
        if (kb - ka).abs() < 0.02 * ka { continue; }
        let from = g.r(-9.0, 9.0);
        let sa = (from, from + TAU);
        for swap in [false, true] {
            let (x, y) = (Span::new(&ca, sa), Span::new(&cb, sb));
            let got = if swap { meet(&y, &x, band(eps)) } else { meet(&x, &y, band(eps)) };
            let key = format!("{}/{name}", if a == b { "circle" } else { "ellipse" });
            let Ok(got) = got else { *n.entry(format!("{key}: refused")).or_default() += 1; continue };
            if got.points.is_empty() { *n.entry(format!("{key}: none")).or_default() += 1; }
            for m in &got.points {
                let m = if swap { m.clone().swapped() } else { m.clone() };
                let (Hit::On { t: s, .. }, Hit::On { t: u, .. }) = (m.on_a, m.on_b) else { *n.entry(format!("{key}: end")).or_default() += 1; continue };
                let gap = |v: f64| tb.d(ca.eval(v));
                let tr = truth(&gap, s, 1e-3 * (eps / a.max(eps)).min(1e-3), e, (-40.0, 40.0));
                let mut tag = format!("{} vs {tr:?}", format!("{:?}", m.kind).split([' ', '{']).next().unwrap());
                if let MeetingKind::Touch { parting: q } = m.kind {
                    let up = q.normal.z;
                    if (up.abs() - 1.0).abs() > 1e-9 { tag += " BAD NORMAL"; }
                    // left of a curve about the touch's normal, as a vector
                    let left = |c: &Curve3<f64>, t: f64| q.normal.cross(c.ders1(t).1.normalize());
                    let side = |c: &Curve3<f64>, t: f64, inward: Vec3<f64>| if left(c, t).dot(inward) > 0.0 { super::Flank::Left } else { super::Flank::Right };
                    // decided by curvature at the touch, where the construction is a true touch
                    let near = (ca.eval(s) - p).norm() < 2.0 * (2.0 * 12.0 * eps / (ka - kb).abs()).sqrt() + 30.0 * eps;
                    if exact && near {
                        let ia = if second_inside { q.of_first == side(&ca, s, -grad) } else { q.of_first == side(&ca, s, grad) };
                        // the first lies, off the touch, on the side of the second opposite to where the second lies of it
                        let ib = if second_inside { q.of_second == side(&cb, u, grad) } else { q.of_second == side(&cb, u, -grad) };
                        if !ia { tag += " WRONG FIRST SIDE"; }
                        if !ib { tag += " WRONG SECOND SIDE"; }
                        let _ = first_in_second;
                        tag += " sides checked";
                    }
                    let [(s0, u0), (s1, u1)] = q.ends;
                    if !(s0 <= s && s <= s1) { tag += " END ORDER A"; }
                    if s1 - s0 > TAU + 1e-9 { tag += " MORE THAN A TURN"; }
                    if !((u0 <= u && u <= u1) || (u1 <= u && u <= u0)) { tag += " END ORDER B"; }
                    let ds = |c: &Curve3<f64>, v: f64| c.ders1(v).1;
                    if (ds(&ca, s).dot(ds(&cb, u)) > 0.0) != (u0 <= u1) { tag += " B RUNS WRONG"; }
                    let gaps = [(s0, u0), (s1, u1)].map(|(x, y)| (ca.eval(x) - cb.eval(y)).norm() / eps);
                    if gaps.iter().any(|&g| g <= 10.0) {
                        let most = (0..2000).map(|i| gap(i as f64 * TAU / 2000.0).abs()).fold(0.0, f64::max) / eps;
                        tag += if most > 25.0 { " END IN BAND" } else { " never parts" };
                    }
                    if got.points.len() > 1 {
                        let others = got.points.iter().filter(|o| {
                            let on = if swap { o.on_b } else { o.on_a };
                            matches!(on, Hit::On { t, .. } if t != s && q.inside_first_by(t, ca.period()) > 0.0)
                        }).count();
                        if others > 0 { tag += " OTHER BETWEEN"; }
                    }
                }
                let bad = ["Crossing vs Some(false)", "Touch vs Some(true)", "WRONG", "BAD", "ORDER", "MORE", "END IN", "OTHER"].iter().any(|w| tag.contains(w)) || tag.contains("Undecided vs Some(true)");
                let c = shown.entry(tag.clone()).or_default();
                *c += 1;
                if bad && *c <= 2 { println!("ODD [{key}: {tag}] eps {eps:e} depth {:.3}eps swap {swap} a {ta:?} b {tb:?} th {th} points {}", depth / eps, got.points.len()); }
                *n.entry(format!("{key}: {tag}")).or_default() += 1;
            }
        }
    }
    println!("{n:#?}");
}
#[test]
fn w9_second_a() { second(0xD1B54A32D192ED03) }
#[test]
fn w9_second_b() { second(0x5DEECE66D) }

/// Claim 7: splines of ordinary shape crossed by lines at ordinary angles: how often a clean
/// crossing reads Undecided.
#[test]
fn w9_undecided_rate_on_splines() {
    let mut g = Rng(0xA0761D6478BD642F);
    for eps in [1e-6, 1e-9] {
        for shape in ["gentle", "wavy", "U", "C 270", "closed-ish loop", "cubic through a circle, 8 spans", "crease away"] {
            let mut n: BTreeMap<String, usize> = BTreeMap::new();
            for _ in 0..400 {
                let (deg, kn, pts): (usize, Vec<f64>, Vec<(f64, f64)>) = match shape {
                    "gentle" => (3, vec![0., 0., 0., 0., 1., 1., 1., 1.], vec![(0., 0.), (0.33, g.r(0.05, 0.3)), (0.66, g.r(0.05, 0.3)), (1., 0.)]),
                    "wavy" => (3, vec![0., 0., 0., 0., 0.33, 0.66, 1., 1., 1., 1.], (0..6).map(|i| (i as f64 * 0.2, g.r(-0.3, 0.3))).collect()),
                    "U" => (3, vec![0., 0., 0., 0., 0.5, 1., 1., 1., 1.], vec![(-0.5, 1.), (-0.5, 0.), (0., -0.4), (0.5, 0.), (0.5, 1.)]),
                    "C 270" | "closed-ish loop" | "cubic through a circle, 8 spans" => {
                        let (arc, spans) = match shape { "C 270" => (1.5 * PI, 6), "closed-ish loop" => (TAU, 6), _ => (TAU, 8) };
                        let m = spans + 3;
                        let mut k = vec![0.0; 4];
                        k.extend((1..spans).map(|i| i as f64 / spans as f64));
                        k.extend(vec![1.0; 4]);
                        // Greville angles
                        let pts = (0..m).map(|i| { let gr = (k[i + 1] + k[i + 2] + k[i + 3]) / 3.0; let a = arc * gr; (1.03 * a.cos(), 1.03 * a.sin()) }).collect();
                        (3, k, pts)
                    }
                    _ => (2, vec![0., 0., 0., 0.8, 0.8, 1., 1., 1.], vec![(0., 0.), (0.4, 0.3), (0.8, 0.), (1.0, 0.4), (1.2, 0.0)]),
                };
                let net = geom::NurbsCurve3::new(KnotVector::clamped(kn, deg).unwrap(), pts.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(), vec![1.0; pts.len()]).unwrap();
                let c = Curve3::Nurbs(Arc::new(net));
                let u = g.r(0.1, 0.7);
                let (p, d) = c.ders1(u);
                let off = g.r(0.15, PI / 2.0) * g.sg();
                let ang = d.y.atan2(d.x) + off;
                let l = line([p.x, p.y, 0.0], [ang.cos(), ang.sin(), 0.0]);
                match meet(&Span::new(&c, (0.0, 1.0)), &Span::new(&l, (-0.05, 0.05)), band(eps)) {
                    Err(e) => *n.entry(format!("refused {:?}", e.fault).chars().take(60).collect()).or_default() += 1,
                    Ok(m) => for m in &m.points { *n.entry(format!("{:?}", m.kind)).or_default() += 1; },
                }
            }
            println!("eps {eps:e} {shape}: {n:?}");
        }
    }
}

/// Claim 12: `f64` and `Interval` (points) agree wherever both decide.
#[test]
fn w9_interval_agrees() {
    let mut g = Rng(0x2545F4914F6CDD1D);
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let lift = geom_core::lift::Stated(Interval::from_f64);
    let name = |k: &str| { let side = |w: &str| k.split(w).nth(1).map_or(String::new(), |r| r.chars().take(5).collect()); format!("{} {} {}", k.split([' ', '{']).next().unwrap(), side("of_first: "), side("of_second: ")) };
    for _ in 0..1500 {
        let eps = [1e-6, 1e-9][(g.u() * 2.0) as usize];
        let (ra, rb) = (g.lg(0.05, 5.0), g.lg(0.05, 5.0));
        let depth = if g.u() < 0.6 { g.r(-1.0, 1.0) * eps } else { g.sg() * g.lg(eps, 1e5 * eps) };
        let th = g.r(0.0, TAU);
        let s = g.sg();
        let dist = if s > 0.0 { ra + rb - depth } else { (ra - rb).abs() + depth };
        let a = circle([0.0; 3], UP, ra);
        let (b, sb) = match (g.u() * 3.0) as usize {
            0 => (circle([dist * th.cos(), dist * th.sin(), 0.0], UP, rb), (0.0, TAU)),
            1 => (line([(ra - depth) * th.cos(), (ra - depth) * th.sin(), 0.0], [-th.sin(), th.cos(), 0.0]), (-9.0, 9.0)),
            _ => { let h = ra + rb * 0.5 - depth; (flat_ellipse([h * th.cos(), h * th.sin()], [-th.sin(), th.cos()], rb, rb * 0.5), (0.0, TAU)) }
        };
        let sp = (0.0, TAU);
        let f = meet(&Span::new(&a, sp), &Span::new(&b, sb), band(eps));
        let iv = |(x, y): (f64, f64)| (Interval::from_f64(x), Interval::from_f64(y));
        let (ia, ib) = (a.fixture_at(lift), b.fixture_at(lift));
        let i = meet(&Span::new(&ia, iv(sp)), &Span::new(&ib, iv(sb)), band(eps));
        let fk = f.map(|m| { let mut v: Vec<_> = m.points.iter().map(|m| name(&format!("{:?}", m.kind))).collect(); v.sort(); v });
        let ik = i.map(|m| { let mut v: Vec<_> = m.points.iter().map(|m| name(&format!("{:?}", m.kind))).collect(); v.sort(); v });
        let tag = match (&fk, &ik) {
            (Ok(x), Ok(y)) if x == y => format!("agree {x:?}"),
            (Ok(x), Ok(y)) => format!("DISAGREE f64 {x:?} interval {y:?}"),
            (x, y) => format!("f64 ok {} interval ok {}", x.is_ok(), y.is_ok()),
        };
        *n.entry(tag).or_default() += 1;
    }
    println!("{n:#?}");
}

/// Claim 4: a touch's own parameter against its arc's: the same copy of the turn?
#[test]
fn w9_arc_turn() {
    let c = circle([0.0; 3], UP, 1.0);
    for th in [0.5, 2.0, 4.0, 6.0] {
        let (p, d) = c.ders1(th);
        let l = line([p.x, p.y, 0.0], [d.x, d.y, 0.0]);
        let m = meet(&Span::new(&c, (0.0, TAU)), &Span::new(&l, (-1.0, 1.0)), band(1e-9)).unwrap();
        println!("touch at {th}: {:?} {:?}", m.points[0].on_a, m.points[0].kind);
    }
}

/// Claim 2, 3: two crossings within the band's zero of one point, on a thin ellipse near its
/// vertex: how many meetings, of what kind.
#[test]
fn w9_two_crossings_as_one() {
    for (b, tip) in [(3e-6, 11.0), (2e-6, 30.0), (1e-5, 11.0), (1e-4, 11.0), (1e-2, 11.0)] {
        let e = flat_ellipse([0.0, 0.0], [1.0, 0.0], 1.0, b);
        let l = line([1.0 - tip * 1e-9, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let r = meet(&Span::new(&e, (-PI, PI)), &Span::new(&l, (-1.0, 1.0)), band(1e-9));
        println!("b {b:e} tip {tip}eps: {:?}", r.map(|m| m.points.iter().map(|m| (format!("{:?}", m.kind), m.point.y)).collect::<Vec<_>>()).map_err(|e| e.fault));
    }
}
