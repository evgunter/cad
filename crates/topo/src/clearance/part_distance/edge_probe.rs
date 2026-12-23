//! Reviewer probes of the edge stratum (never for main).
#![allow(warnings, clippy::all, clippy::pedantic)]
use super::*;
use geom::Curve3;
use geom_core::{Band, Tol, Vec3, Size};
use std::sync::Arc;

pub(super) fn m() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("EDGE_MUT").ok().and_then(|x| x.parse().ok()).unwrap_or(0))
}

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 }
    fn lg(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(a + (b - a) * self.u()) }
    fn dir(&mut self) -> Vec3<f64> {
        loop { let v = Vec3::new(self.s(), self.s(), self.s()); let n = v.norm(); if n > 0.1 && n < 1.0 { return v / n; } }
    }
}
fn ex(x: f64) -> Interval { Interval::from_bounds(x, x) }
fn lift(c: &Curve3<f64>) -> Curve3<Interval> { c.fixture_at(geom_core::lift::Certified) }
fn mkline(o: Point3<f64>, d: Vec3<f64>) -> Curve3<f64> { Curve3::line(o, geom::stated_direction(d)) }
fn mkcircle(c: Point3<f64>, n: Vec3<f64>, r: Size<f64>, u: Vec3<f64>) -> Curve3<f64> { Curve3::circle(c, n, r, u) }
fn nurbs(p: Vec<Point3<f64>>, w: Vec<f64>, knots: Vec<f64>, d: usize) -> Curve3<f64> {
    let k = geom_core::spline::KnotVector::clamped(knots, d).unwrap();
    Curve3::Nurbs(Arc::new(geom::NurbsCurve3::new(k, p, w).unwrap()))
}

/// The arms this unit removed, from main.
fn old(edge: &Curve3<Interval>, span: (Interval, Interval), s: &Stretch<'_>) -> Option<f64> {
    let (a, b) = inside_span(span)?;
    if let Some(line) = edge.as_line() {
        let inside = |t: Interval| a < lo_signed(t) && hi(t) < b;
        if let Some(ends) = s.straight_ends() {
            let feet = ends.map(|q| line.param_and_offset(q));
            return feet.iter().all(|(t, _)| inside(*t)).then(|| feet.iter().map(|(_, off)| hi(off.norm())).fold(0.0, f64::max));
        }
        let (d, rate) = (line.dir.get(), s.rate()?);
        let square = d.dot(d);
        let t = s.mean(line.param(s.mid), rate.dot(d) / square);
        return inside(t).then(|| { let offset = s.mean((s.mid - line.origin).cross(d), rate.cross(d)); hi(offset.norm() / square.sqrt()) });
    }
    let circle = edge.as_circle()?;
    let (c, n, r) = (circle.frame().origin(), circle.axis_unit().get(), circle.radius());
    let radial = |p: Point3<Interval>| { let x = p - c; x - n * x.dot(n) };
    let out = radial(s.enc);
    let (unit, off_axis) = out.direction_and_length();
    if lo(off_axis) <= 0.0 { return None; }
    let (va, vb) = (radial(edge.eval(Interval::from_f64(a))), radial(edge.eval(Interval::from_f64(b))));
    let turn = |x: geom_core::Vec3<Interval>, y: geom_core::Vec3<Interval>| x.cross(y).dot(n);
    let in_sector = if b - a < 3.2 { lo_signed(turn(va, out)) > 0.0 && lo_signed(turn(out, vb)) > 0.0 } else { hi(turn(vb, out)) < 0.0 || hi(turn(out, va)) < 0.0 };
    if !in_sector { return None; }
    let rate = s.rate()?;
    let h = s.mean((s.mid - c).dot(n), rate.dot(n));
    let k = s.mean(radial(s.mid).norm() - r, unit.dot(rate));
    Some(hi((h.powi(2) + k.powi(2)).sqrt()))
}

/// A curve through `at` leaving along `d` at its parameter 0-ish, by kind.
fn through(r: &mut R, kind: u32, at: Point3<f64>, d: Vec3<f64>, big: f64) -> (Curve3<f64>, f64) {
    let q = { let v = r.dir(); let v = v - d * v.dot(d); v / v.norm() };
    let n = d.cross(q); let n = n / n.norm();
    match kind {
        0 => { let t = big * r.s(); (mkline(at - d * t, d), t) }
        1 => { let rad = r.lg(-2.0, 1.0); (mkcircle(at - q * rad, n, Size::fixture(rad), q), 0.0) }
        2 => { let (a, b) = (r.lg(-2.0, 0.5), r.lg(-2.0, 0.5)); (Curve3::<f64>::ellipse(at - q * a, n, Size::fixture(a), Size::fixture(b), q).unwrap(), 0.0) }
        _ => {
            let l = r.lg(-2.0, 0.5);
            let p = |x: f64, y: f64, z: f64| at + d * (l * x) + q * (l * y) + n * (l * z);
            let (y0, z0, y1, z1) = (r.s(), r.s(), r.s(), r.s());
            let (w1, w2) = (0.5 + r.u(), 0.5 + r.u());
            let pts = vec![p(-1.0, y0, z0), p(-0.4, y1, 0.1), p(-0.0, r.s() * 0.2, 0.0), p(0.5, y0 * 0.3, z1), p(1.0, y1, z0)];
            (nurbs(pts, vec![1.0, w1, 1.0, w2, 1.0], vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0], 3), 0.35 + 0.2 * r.u())
        }
    }
}

/// Distance from `p` to `e` over (a,b), from many starts: at least the true one.
fn dist(e: &Curve3<f64>, p: Point3<f64>, (a, b): (f64, f64), near: f64) -> f64 {
    let mut best = f64::INFINITY;
    let mut starts = vec![near, a, b];
    for k in 0..=24 { starts.push(a + (b - a) * k as f64 / 24.0); }
    for s in starts {
        let mut t = s.clamp(a, b);
        for _ in 0..30 {
            let (q, v) = e.ders1(t);
            best = best.min((q - p).norm());
            let n = (t + (p - q).dot(v) / v.dot(v)).clamp(a, b);
            if n == t || !n.is_finite() { break; }
            t = n;
        }
        best = best.min((e.eval(t) - p).norm());
    }
    best
}

/// Claims 1-3, 5, 7: never under the farthest sample's distance.
#[test]
fn probe_sound() {
    let seed: u64 = std::env::var("PSEED").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let mut r = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let (mut n, mut read, mut worst) = (0u64, 0u64, 0.0f64);
    let mut by = std::collections::BTreeMap::new();
    let start = std::time::Instant::now();
    while start.elapsed().as_secs_f64() < 40.0 {
        n += 1;
        let shift = if r.u() < 0.3 { r.lg(0.0, 4.0) } else { 1.0 };
        let at = Point3::origin() + r.dir() * shift;
        let d = r.dir();
        let (ek, ck) = ((r.u() * 4.0) as u32, (r.u() * 4.0) as u32);
        let big = if r.u() < 0.3 { 1e4 } else { 1.0 };
        let (e, te) = through(&mut r, ek, at, d, big);
        let v = e.deriv(te); let v = v / v.norm();
        let tilt = r.lg(-9.0, 0.0);
        let mut cd = v + r.dir() * tilt; cd = cd / cd.norm(); if r.u() < 0.5 { cd = -cd; }
        let off = r.dir() * r.lg(-12.0, -1.0);
        let (c, tc) = through(&mut r, ck, e.eval(te) + off, cd, big);
        let half = r.lg(-12.0, -0.5) / c.deriv(tc).norm();
        let (mut t0, mut t1) = (tc - half * r.u(), tc + half * r.u());
        if ck == 3 { t0 = t0.max(0.0); t1 = t1.min(1.0); }
        if !(t0 < t1) { continue; }
        let (mut a, mut b) = match ek { 0 => (te - 2.0 * r.u(), te + 2.0 * r.u()), 3 => (0.0, 1.0), _ => if r.u() < 0.3 { (te - 3.0, te - 3.0 + std::f64::consts::TAU) } else { (te - 3.0 * r.u(), te + 3.0 * r.u()) } };
        if r.u() < 0.2 { a = te - half * r.u() * 3.0; b = te + half * r.u() * 3.0; }
        if ek == 3 { a = a.max(0.0); b = b.min(1.0); }
        if !(a < b) { continue; }
        let w = if r.u() < 0.5 { 0.0 } else { (b - a) * 0.6 * r.u() };
        let br = |x: f64| { let k = r.0 as f64 / u64::MAX as f64; Interval::from_bounds(if ek == 3 { (x - w * k).max(0.0) } else { x - w * k }, if ek == 3 { (x + w * (1.0 - k)).min(1.0) } else { x + w * (1.0 - k) }) };
        let span = (br(a), br(b));
        let (le, lc) = (lift(&e), lift(&c));
        let Some(s) = Stretch::of(&lc, (t0, t1)) else { continue };
        // The span the edge has whatever its ends in their brackets.
        let Some(inner) = inside_span(span) else { assert!(farthest_from_edge(&le, span, &s, f64::INFINITY).is_none() || m() != 0); continue };
        let Some(got) = farthest_from_edge(&le, span, &s, f64::INFINITY) else { continue };
        read += 1;
        *by.entry((ek, ck)).or_insert(0) += 1;
        for k in 0..=16 {
            let t = t0 + (t1 - t0) * k as f64 / 16.0;
            let p = c.eval(t);
            let mut truth = dist(&e, p, inner, te);
            let slack = 4e-15 * (shift + big + 1.0);
            if truth > got + slack {
                // A search that did not settle: dense samples, then ternary about the best.
                let (a, b) = inner; let n = 4000;
                let at = |i: i64| a + (b - a) * (i.clamp(0, n) as f64) / n as f64;
                let f = |t: f64| (e.eval(t) - p).norm();
                let mut idx: Vec<i64> = (0..=n).collect(); idx.sort_by(|x, y| f(at(*x)).total_cmp(&f(at(*y))));
                for i in idx.into_iter().take(4) { let (mut l, mut h) = (at(i - 1), at(i + 1)); for _ in 0..120 { let (x, y) = (l + (h - l) / 3.0, h - (h - l) / 3.0); if f(x) < f(y) { h = y } else { l = x } } truth = truth.min(f(l)).min(f(h)); }
            }
            if truth > got + slack {
                println!("UNDER e{ek} c{ck} t{k}: read {got:e} truth {truth:e} piece {:e} inner {inner:?} shift {shift} off", t1 - t0);
                worst = worst.max(truth - got);
            }
        }
    }
    println!("n {n} read {read} worst {worst:e} by {by:?}");
    assert!(worst == 0.0);
}

/// Claim 8: old true, new not, by width of piece; and heads' reach.
#[test]
fn probe_loss() {
    let level = head_level(Band::linear(Tol::witness()).unwrap());
    let mut r = R(77);
    let start = std::time::Instant::now();
    let (mut both, mut lost, mut won, mut n) = (0, 0, 0, 0);
    let (mut reach, mut short, mut longer) = (0, 0, 0);
    let mut worst = (1.0f64, String::new());
    while start.elapsed().as_secs_f64() < 40.0 {
        n += 1;
        let shift = [1.0, 1.0, 100.0, 1e4][(r.u() * 4.0) as usize];
        let at = Point3::origin() + r.dir() * shift;
        let (ek, ck) = ((r.u() * 2.0) as u32, (r.u() * 4.0) as u32);
        let d = r.dir();
        let (e, te) = through(&mut r, ek, at, d, 1.0);
        let v = e.deriv(te); let v = v / v.norm();
        let tilt = r.lg(-8.0, 0.0);
        let mut cd = v + r.dir() * tilt; cd = cd / cd.norm(); if r.u() < 0.5 { cd = -cd; }
        // starts beside the edge, up to 0.9 of the level off, and leaves
        let o = r_off(&mut r, level); let (c, tc) = through(&mut r, ck, e.eval(te) + o, cd, 1.0);
        let (le, lc) = (lift(&e), lift(&c));
        let (a, b) = if ek == 0 { (te - 1.0, te + 1.0) } else if r.u() < 0.5 { (te - 2.5, te + 3.0) } else { (te - 1.0, te + 1.0) };
        let span = (ex(a), ex(b));
        let w = |f: &dyn Fn(&Stretch<'_>) -> Option<f64>, t: (f64, f64)| Stretch::of(&lc, t).and_then(|s| f(&s)).is_some_and(|x| x <= level);
        let new = |s: &Stretch<'_>| farthest_from_edge(&le, span, s, level);
        let was = |s: &Stretch<'_>| old(&le, span, s);
        let len = r.lg(-12.0, -1.0) / c.deriv(tc).norm();
        let t = (tc, (tc + len).min(if ck == 3 { 1.0 } else { f64::INFINITY }));
        match (w(&was, t), w(&new, t)) { (true, true) => both += 1, (true, false) => lost += 1, (false, true) => won += 1, _ => {} }
        // the cutter, both
        let run = |f: &dyn Fn(&Stretch<'_>) -> Option<f64>| {
            let full = (tc, if ck == 3 { 1.0 } else { tc + 0.5 / c.deriv(tc).norm() });
            let (mut st, mut at, mut cuts) = (vec![full], tc, 0);
            while let Some(p) = st.pop() {
                if w(f, p) { at = p.1; continue; }
                let tm = geom::mid_param(p.0, p.1);
                if !(p.0 < tm && tm < p.1) || cuts > 5000 { break; }
                cuts += 1; st.push((tm, p.1)); st.push((p.0, tm));
            }
            (at - tc, cuts)
        };
        if n % 4 == 0 {
            let (o, w) = (run(&was), run(&new));
            reach += 1;
            if w.0 < o.0 * (1.0 - 1e-6) { short += 1; }
            if w.0 > o.0 * (1.0 + 1e-6) { longer += 1; }
            if o.0 > 0.0 && w.0 / o.0 < worst.0 { worst = (w.0 / o.0, format!("e{ek} c{ck} shift {shift} tilt {tilt:e} old {o:?} new {w:?}")); }
        }
    }
    println!("n {n}: both {both} lost {lost} won {won}; heads {reach}: shorter {short} longer {longer}; worst {worst:?}");
}
fn r_off(r: &mut R, level: f64) -> Vec3<f64> { let k = r.u() * 0.9; r.dir() * (k * level) }

fn head(edge: &Curve3<Interval>, span: (f64, f64), c: &Curve3<Interval>, full: (f64, f64)) -> (f64, u32) {
    let level = head_level(Band::linear(Tol::witness()).unwrap());
    let (mut st, mut at, mut cuts) = (vec![full], full.0, 0);
    while let Some(p) = st.pop() {
        let ok = Stretch::of(c, p).and_then(|s| farthest_from_edge(edge, (ex(span.0), ex(span.1)), &s, level)).is_some_and(|x| x <= level);
        if ok { at = p.1; continue; }
        let tm = geom::mid_param(p.0, p.1);
        if !(p.0 < tm && tm < p.1) || cuts > 5000 { break; }
        cuts += 1; st.push((tm, p.1)); st.push((p.0, tm));
    }
    (at, cuts)
}

/// Claim 7: a closed spline with a corner of angle `th` at its seam, a piece along each branch.
#[test]
fn probe_teardrop() {
    for th in [3.0f64, 2.0, 1.5, 1.0, 0.5, 0.1] {
        let (c, s) = ((th / 2.0).cos(), (th / 2.0).sin());
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let e = nurbs(vec![p(0.0, 0.0), p(c, s), p(2.0 * c, 0.0), p(c, -s), p(0.0, 0.0)], vec![1.0; 5], vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3);
        let le = lift(&e);
        for (name, sy) in [("start branch", 1.0), ("end branch", -1.0)] {
            // straight from the seam's vertex along the branch's tangent, from past the vertex's reach
            let l = mkline(p(0.0, 0.0), Vec3::new(c, sy * s, 0.0));
            // The true leave: first where the branch's distance passes the level.
            let level = head_level(Band::linear(Tol::witness()).unwrap());
            let mut h = 1.0e-8;
            while dist(&e, l.eval(h), (0.0, 1.0), if sy > 0.0 { 1e-3 } else { 1.0 - 1e-3 }) <= level { h *= 1.05; }
            let got = head(&le, (0.0, 1.0), &lift(&l), (1.0e-8, 0.5));
            println!("corner {th}: {name}: head to {:e} in {} cuts, leave {h:e}", got.0, got.1);
        }
    }
}

/// A periodic loop, forward and reversed, over its base turn and the next.
#[test]
fn probe_periodic() {
    let pts: Vec<Point3<f64>> = (0..23).map(|i| { let a = std::f64::consts::TAU * i as f64 / 23.0; Point3::new(2.0 * a.cos(), a.sin(), 0.3 * (2.0 * a).sin()) }).collect();
    let f = geom::PeriodicNurbs3::interpolate(&pts).unwrap();
    for (name, net, span) in [("forward", f.clone(), (0.0, 1.0)), ("forward, second turn", f.clone(), (1.0, 2.0)), ("forward from .6", f.clone(), (0.6, 1.6)), ("reversed", f.reversed(), (-1.0, 0.0))] {
        let e = Curve3::Periodic(Arc::new(net));
        let le = lift(&e);
        for x in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let t = span.0 + x;
            let d = e.deriv(t); let d = d / d.norm();
            let l = mkline(e.eval(t), d);
            let level = head_level(Band::linear(Tol::witness()).unwrap());
            let mut h = 1e-9; while dist(&e, l.eval(h), span, t) <= level { h *= 1.02; }
            let got = head(&le, span, &lift(&l), (0.0, 0.5));
            println!("{name} at {t}: head {:e} in {} cuts, leave {h:e}", got.0, got.1);
        }
    }
}

/// Whole circle, whole ellipse, spiric-free: heads from places round the loop, and at the seam.
#[test]
fn probe_closed() {
    let tau = std::f64::consts::TAU;
    let el = Curve3::<f64>::ellipse(Point3::new(0.1, 0.2, 0.3), Vec3::unit_z(), Size::fixture(1.0), Size::fixture(0.05), Vec3::unit_x()).unwrap();
    let ci = mkcircle(Point3::new(0.1, 0.2, 0.3), Vec3::unit_z(), Size::fixture(1.0), Vec3::unit_x());
    let sp = crate::region::fixture_spline_of_conic(&el, (0.0, tau));
    for (name, e, span) in [("ellipse", el, (0.0, tau)), ("circle", ci, (0.0, tau)), ("spline", sp, (0.0, 1.0))] {
        for x in [1e-6, 1e-3, 0.1, 0.25, 0.5, 0.75, 0.9, 0.999, 0.999999] {
            for back in [false, true] {
            let t = span.0 + x * (span.1 - span.0);
            let d = e.deriv(t); let mut d = d / d.norm(); if back { d = -d; }
            let l = mkline(e.eval(t), d);
            let level = head_level(Band::linear(Tol::witness()).unwrap());
            let mut h = 1e-9; while dist(&e, l.eval(h), span, t) <= level { h *= 1.02; }
            let got = head(&lift(&e), span, &lift(&l), (0.0, 0.5));
            if got.0 < 0.9 * h { println!("{name} at {x} back {back}: head {:e} in {} cuts, leave {h:e}", got.0, got.1); }
            }
        }
    }
}

/// Claim 12: the time of one far and one near edge, old and new.
#[test]
fn probe_cost() {
    let level = head_level(Band::linear(Tol::witness()).unwrap());
    let mut r = R(5);
    for (name, ek) in [("line", 0), ("circle", 1), ("ellipse", 2), ("spline 5 cp", 3), ("spline 60 cp", 9)] {
        let mk = |r: &mut R| if ek == 9 {
            let pts = (0..60).map(|i| Point3::new(i as f64 * 0.02, (i as f64 * 0.3).sin() * 0.1, 0.0)).collect::<Vec<_>>();
            let mut k = vec![0.0; 4]; for i in 1..57 { k.push(i as f64 / 57.0); } k.extend([1.0; 4]);
            (nurbs(pts, vec![1.0; 60], k, 3), 0.5)
        } else { let d = r.dir(); through(r, ek, Point3::new(0.1, 0.2, 0.3), d, 1.0) };
        let (e, te) = mk(&mut r);
        let le = lift(&e);
        let span = if ek == 0 { (te - 1.0, te + 1.0) } else if ek >= 3 { (0.0, 1.0) } else { (te - 1.0, te + 1.0) };
        let sp = (ex(span.0), ex(span.1));
        for (where_, off) in [("far", 0.3), ("near", 1e-9)] {
            let d = e.deriv(te); let d = d / d.norm();
            let l = lift(&mkline(e.eval(te) + Vec3::new(0.0, 0.0, off), d));
            let s = Stretch::of(&l, (0.0, 1e-6)).unwrap();
            let time = |f: &dyn Fn() -> Option<f64>| { let mut best = f64::INFINITY; for _ in 0..5 { let t = std::time::Instant::now(); for _ in 0..200 { std::hint::black_box(f()); } best = best.min(t.elapsed().as_secs_f64() / 200.0); } best * 1e6 };
            println!("{name} {where_}: new {:.2} us, old {:.2} us", time(&|| farthest_from_edge(&le, sp, &s, level)), time(&|| old(&le, sp, &s)));
        }
    }
}

/// Claim 12: a sliver's census, its section edge an ellipse and a spline, the heads timed.
#[test]
fn probe_equal_feet() {
    // A straight piece square to a spline edge: both feet one parameter.
    let e = nurbs(vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.5, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)], vec![1.0; 3], vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let l = mkline(Point3::new(0.5, 0.0, 0.0), Vec3::unit_y());
    let x = mkline(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x());
    let s = lift(&l);
    let s = Stretch::of(&s, (1e-9, 5e-9)).unwrap();
    println!("square to a spline: {:?}; to the same line: {:?}", farthest_from_edge(&lift(&e), (ex(0.0), ex(1.0)), &s, 1.1e-8), farthest_from_edge(&lift(&x), (ex(0.0), ex(1.0)), &s, 1.1e-8));
}

/// Pieces only the ½ and the slope's sign hold: under the level read, past it truly.
#[test]
fn probe_directed() {
    let level = head_level(Band::linear(Tol::witness()).unwrap());
    // Two unit arcs bulging apart, through the same two ends: a lens, read past the level at its middle.
    let h = 1.2e-4;
    let up = mkcircle(Point3::new(0.0, -(h as f64).cos(), 0.0), Vec3::unit_z(), Size::fixture(1.0), Vec3::unit_y());
    let dn = mkcircle(Point3::new(0.0, (h as f64).cos(), 0.0), Vec3::unit_z(), Size::fixture(1.0), -Vec3::unit_y());
    let c = lift(&up);
    let s = Stretch::of(&c, (-h, h)).unwrap();
    let got = farthest_from_edge(&lift(&dn), (ex(-1.0), ex(1.0)), &s, level);
    let truth = (0..=20).map(|k| dist(&dn, up.eval(-h + 2.0 * h * k as f64 / 20.0), (-1.0, 1.0), 0.0)).fold(0.0, f64::max);
    println!("LENS read {got:?} truth {truth:e} level {level:e} claims within: {}", got.is_some_and(|x| x <= level));
    let lens_ok = got.is_none_or(|x| x >= truth * (1.0 - 1e-6));
    // A trapezoid of a degree-one spline over a line: up, a short flat about its middle, down.
    let top = 1.0e-3;
    let y = 1.5 * level;
    let tz = nurbs(vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.5 - top, y, 0.0), Point3::new(0.5 + top, y, 0.0), Point3::new(1.0, 0.0, 0.0)], vec![1.0; 4], vec![0.0, 0.0, 0.5 - top, 0.5 + top, 1.0, 1.0], 1);
    let x = mkline(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x());
    let c = lift(&tz);
    let s = Stretch::of(&c, (0.0, 1.0)).unwrap();
    let got = farthest_from_edge(&lift(&x), (ex(-1.0), ex(2.0)), &s, level);
    println!("TRAPEZOID read {got:?} truth {y:e} level {level:e} claims within: {}", got.is_some_and(|x| x <= level));
    let tz_ok = got.is_none_or(|x| x >= y * (1.0 - 1e-6));
    // An edge known to a box: the farthest of the lines it encloses.
    let wide = Curve3::line(Point3::new(ex(0.0), Interval::from_bounds(-4e-9, 4e-9), ex(0.0)), geom_core::UnitVec3::exact_x());
    let l = lift(&mkline(Point3::new(0.0, 5e-9, 0.0), Vec3::unit_x()));
    let s = Stretch::of(&l, (0.2, 0.8)).unwrap();
    let got = farthest_from_edge(&wide, (ex(0.0), ex(1.0)), &s, level);
    println!("WIDE read {got:?} truth 9e-9");
    let wide_ok = got.is_none_or(|x| x >= 9e-9 * (1.0 - 1e-6));
    assert!(lens_ok && tz_ok && wide_ok, "lens {lens_ok} trapezoid {tz_ok} wide {wide_ok}");
}
