//! Review probes of the ellipse pairs. They print; the report reads them.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Arc2, Ellipse2, Interval, Point2, Real, Tol, UnitVec2, Vec2};
use geom::StoresFoot;
use profile::{Profile, ProfileError, ProfileLoop, RawLoop, Segment, SketchPlane};

pub type V = (f64, f64);
pub fn p(v: V) -> Point2<f64> { Point2::new(v.0, v.1) }
pub fn add(a: V, b: V) -> V { (a.0 + b.0, a.1 + b.1) }
pub fn sub(a: V, b: V) -> V { (a.0 - b.0, a.1 - b.1) }
pub fn mul(a: V, k: f64) -> V { (a.0 * k, a.1 * k) }
pub fn dot(a: V, b: V) -> f64 { a.0 * b.0 + a.1 * b.1 }
pub fn left(a: V) -> V { (-a.1, a.0) }
pub fn len(a: V) -> f64 { a.0.hypot(a.1) }
pub fn unit(a: V) -> V { mul(a, 1.0 / len(a)) }
pub fn rot(a: V, t: f64) -> V { let (s, c) = t.sin_cos(); (c * a.0 - s * a.1, s * a.0 + c * a.1) }

/// A segment drawn from its own numbers; its ends are evaluated here.
#[derive(Clone, Copy, Debug)]
pub enum S {
    Line(V, V),
    /// centre, radius, start angle, sweep
    Arc(V, f64, f64, f64),
    /// centre, principal angle, a, b, start phase, sweep
    Ell(V, f64, f64, f64, f64, f64),
}
impl S {
    pub fn at(self, u: f64) -> V {
        match self {
            S::Line(a, b) => add(a, mul(sub(b, a), u)),
            S::Arc(c, r, t, s) => { let (y, x) = (t + s * u).sin_cos(); add(c, (r * x, r * y)) }
            S::Ell(c, g, a, b, t, s) => { let (y, x) = (t + s * u).sin_cos(); add(c, rot((a * x, b * y), g)) }
        }
    }
    /// Signed first-order distance of `q` from the carrier.
    pub fn off(self, q: V) -> f64 {
        match self {
            S::Line(a, b) => { let d = unit(sub(b, a)); dot(left(d), sub(q, a)) }
            S::Arc(c, r, _, _) => len(sub(q, c)) - r,
            S::Ell(c, g, a, b, _, _) => {
                let w = rot(sub(q, c), -g);
                let f = (w.0 / a).powi(2) + (w.1 / b).powi(2) - 1.0;
                f / (2.0 * (w.0 / a / a).hypot(w.1 / b / b))
            }
        }
    }
    pub fn seg(self) -> Segment<f64> {
        match self {
            S::Line(..) => Segment::Line,
            S::Arc(c, r, _, s) => Segment::Arc(Arc2 { centre: p(c), radius: r, sweep: s }),
            S::Ell(c, g, a, b, _, s) => Segment::Ellipse(Ellipse2 {
                centre: p(c), principal: UnitVec2::of_angle(g), semi_u: a, semi_v: b, sweep: s }),
        }
    }
}
/// The loop, each vertex the start of its segment.
pub fn lp(s: &[S]) -> ProfileLoop<f64> { RawLoop::new(s.iter().map(|x| (p(x.at(0.0)), x.seg()))) }

pub fn stated<T: StoresFoot>(l: &ProfileLoop<f64>) -> ProfileLoop<T> {
    let f = T::from_f64;
    let pt = |q: Point2<f64>| Point2::new(f(q.x), f(q.y));
    RawLoop::new(l.vertices().iter().zip(l.segments()).map(|(&v, s)| {
        let segment = match *s {
            Segment::Line => Segment::Line,
            Segment::Arc(a) => Segment::Arc(Arc2 { centre: pt(a.centre), radius: f(a.radius), sweep: f(a.sweep) }),
            Segment::Ellipse(e) => {
                let d = e.principal.get();
                Segment::Ellipse(Ellipse2 { centre: pt(e.centre), principal: UnitVec2::normalized(Vec2::new(f(d.x), f(d.y))),
                    semi_u: f(e.semi_u), semi_v: f(e.semi_v), sweep: f(e.sweep) })
            }
        };
        (pt(v), segment)
    }))
}
pub fn validate<T: StoresFoot>(ls: &[ProfileLoop<f64>]) -> Result<(), ProfileError> {
    Profile::new(SketchPlane::<T>::xy(), ls.iter().map(stated).collect()).validate(Tol::witness()).map(|_| ())
}
pub fn short(r: &Result<(), ProfileError>) -> String {
    match r {
        Ok(()) => "VALID".into(),
        Err(ProfileError::NonSimple { kind, first, second }) => format!("{kind:?}({},{})", first.segment_index, second.segment_index),
        Err(ProfileError::MeetingUndecided { first, second, source }) => format!("Undecided({},{}):{:?}", first.segment_index, second.segment_index, source.predicate),
        Err(ProfileError::Escalated { source, .. }) => format!("Escalated:{:?}", source.predicate),
        Err(e) => { let s = format!("{e:?}"); s[..s.len().min(110)].to_string() }
    }
}
pub fn both(l: &ProfileLoop<f64>) -> (String, String) {
    (short(&validate::<f64>(core::slice::from_ref(l))), short(&validate::<Interval>(core::slice::from_ref(l))))
}
pub fn eps() -> f64 { Tol::witness().eps() }

/// `b`'s signed offsets from `a`'s carrier, walked from `b`'s start: the
/// extreme on each side before and after the last sign change, in eps, and
/// the distance from the start at which it changes.
pub fn walk(a: S, b: S) -> String {
    let n = 200_000;
    let start = b.at(0.0);
    let mut runs: Vec<(f64, f64)> = vec![]; // (extreme, distance of its beginning)
    for k in 1..=n {
        // geometric spacing near the start
        let u = (k as f64 / n as f64).powi(3);
        let q = b.at(u);
        let d = a.off(q) / eps();
        if d.abs() < 0.02 { continue; }
        match runs.last_mut() {
            Some((x, _)) if x.signum() == d.signum() => if d.abs() > x.abs() { *x = d },
            _ => runs.push((d, len(sub(q, start)))),
        }
    }
    runs.iter().map(|(x, s)| format!("{x:+.2}e@{s:.2e}")).collect::<Vec<_>>().join(" ")
}

#[derive(Clone, Copy, Debug)]
pub enum K { L, C, E }

/// The host arc into a joint and `b` folded back along it, crossing it at
/// distance about `s` from the joint after a lens `deep` eps thick.
/// `dk` = b's curvature less the host's (negative: b leaves to the outside).
pub fn fold(host: S, kind: K, dk: f64, deep: f64, reach: f64) -> Option<(Vec<S>, S, S)> {
    let e = eps();
    let q = host.at(1.0);
    let h = 1e-6;
    // tangent & curvature from the formulas
    let (t, kap) = match host {
        S::Arc(c, r, _, s) => (mul(left(unit(sub(q, c))), s.signum()), 1.0 / r),
        S::Ell(_, g, a, b, t0, s) => {
            let (y, x) = (t0 + s).sin_cos();
            let d = (-a * y, b * x);
            (mul(rot(unit(d), g), s.signum()), a * b / len(d).powi(3))
        }
        S::Line(..) => return None,
    };
    let _ = h;
    let n = left(t); // host is ccw: inward
    let dk = if let K::L = kind { -kap } else { dk };
    let kb = kap + dk;
    let s = (8.0 * deep * e / dk.abs()).sqrt();
    let phi = -dk * s / 2.0;
    let dir = add(mul(t, -phi.cos()), mul(n, phi.sin()));
    let b = match kind {
        K::L => S::Line(q, add(q, mul(dir, reach))),
        K::C => {
            // clockwise about a centre on the right of `dir`
            let r = 1.0 / kb;
            let c = sub(q, mul(left(dir), r));
            let w = sub(q, c);
            S::Arc(c, r, w.1.atan2(w.0), -reach / r)
        }
        K::E => {
            let bb = 0.6 / kb;
            let aa = (bb / kb).sqrt();
            // clockwise from the top of an ellipse whose principal is dir
            let c = sub(q, mul(left(dir), bb));
            S::Ell(c, dir.1.atan2(dir.0), aa, bb, FRAC_PI_2, -reach / aa)
        }
    };
    let end = b.at(1.0);
    let a0 = host.at(0.0);
    let mut v = vec![host, b];
    if host.off(end) < 0.0 {
        v.push(S::Line(end, a0));
    } else {
        // outside: out, round and back
        let far = add(q, mul(n, -3.0));
        let far2 = add(a0, mul(unit(sub(a0, (0.0, 0.0))), 3.0));
        v.extend([S::Line(end, far), S::Line(far, far2), S::Line(far2, a0)]);
    }
    Some((v, host, b))
}

#[test]
fn r1_folded_back_and_crossing() {
    let e = eps();
    let ell = |t0: f64| S::Ell((0.0, 0.0), 0.0, 2.0, 1.0, t0, 1.2);
    let circ = S::Arc((0.0, 0.0), 1.5, 0.3, 1.2);
    for (name, host) in [("blunt", ell(FRAC_PI_2 - 1.2)), ("mid", ell(-0.4)), ("sharp", ell(-1.2)), ("CIRCLE", circ)] {
        for kind in [K::L, K::C, K::E] {
            for dk in [0.3, 1e-2, -1e-2, 1e-4, 100.0 * e] {
                if matches!(kind, K::L) && dk != 0.3 { continue; }
                for deep in [0.3, 0.9, 3.0, 8.0, 15.0, 60.0] {
                    let Some((v, a, b)) = fold(host, kind, dk, deep, 0.5) else { continue };
                    let l = lp(&v);
                    let (f, i) = both(&l);
                    println!("{name} {kind:?} dk={dk:.0e} deep={deep}: f64 {f} | Ival {i} || {}", walk(a, b));
                }
            }
        }
    }
}

/// A fold of three arcs with no width: `a` out, and two arcs of circles
/// back over it.
#[test]
fn r2_doubled_with_no_width() {
    let e = eps();
    for size in [0.05, 0.01, 1e-3] {
        for (name, a) in [
            ("ellipse", S::Ell((0.0, 0.0), 0.0, 2.0, 1.0, 0.8, size)),
            ("circle", S::Arc((0.0, 0.0), 1.5, 0.8, size)),
        ] {
            for split in [0.5, 0.3] {
                for lift in [0.0, 0.5, -0.5] {
                // three-point circles through a's points, back from its end
                let circ = |x: V, m: V, y: V| {
                    let (d1, d2) = (sub(m, x), sub(y, x));
                    let det = 2.0 * (d1.0 * d2.1 - d1.1 * d2.0);
                    let (l1, l2) = (dot(d1, d1), dot(d2, d2));
                    let c = add(x, ((l1 * d2.1 - l2 * d1.1) / det, (d1.0 * l2 - d2.0 * l1) / det));
                    let (wx, wy) = (sub(x, c), sub(y, c));
                    let t = wx.1.atan2(wx.0);
                    let s = (wx.0 * wy.1 - wx.1 * wy.0).atan2(dot(wx, wy));
                    S::Arc(c, len(wx), t, s)
                };
                let up = |q: V| add(q, mul(unit(q), lift * e));
                let b = circ(a.at(1.0), up(a.at(0.5 + split / 2.0)), up(a.at(split)));
                let c = circ(up(a.at(split)), up(a.at(split / 2.0)), a.at(0.0));
                let l = lp(&[a, b, c]);
                let sag = |s: S| len(sub(s.at(0.5), mul(add(s.at(0.0), s.at(1.0)), 0.5))) / e;
                let (f, i) = both(&l);
                println!("{name} size {size} split {split} lift {lift}: f64 {f} | Ival {i} || sagittas {:.1e} {:.1e} {:.1e} b:{} c:{}", sag(a), sag(b), sag(c), walk(a, b), walk(a, c));
                }
            }
        }
    }
}

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    pub fn e(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
}
/// Sign runs of `b` off `a`, as (extreme in eps, distance at which it begins).
pub fn runs(a: S, b: S, floor: f64) -> Vec<(f64, f64)> {
    let n = 4000;
    let start = b.at(0.0);
    let mut runs: Vec<(f64, f64)> = vec![];
    for k in 1..=n {
        let q = b.at((k as f64 / n as f64).powi(4));
        let d = a.off(q) / eps();
        if d.abs() < floor { continue; }
        match runs.last_mut() {
            Some((x, _)) if x.signum() == d.signum() => if d.abs() > x.abs() { *x = d },
            _ => runs.push((d, len(sub(q, start)))),
        }
    }
    runs
}

/// Drawn at random: folds whose second leg crosses the first past a lens.
#[test]
fn r3_random_folds() {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut worst = std::collections::BTreeMap::<String, (f64, String)>::new();
    for _ in 0..3000 {
        let (x, y) = (1.0, rng.e(0.2, 5.0));
        let host = S::Ell((rng.r(-1., 1.), rng.r(-1., 1.)), rng.r(0., TAU), x, y, rng.r(0., TAU), rng.r(0.3, 1.5));
        let kind = [K::L, K::C, K::E][(rng.u() * 3.0) as usize];
        let dk = rng.e(1e-4, 1.0) * if rng.u() < 0.5 { 1.0 } else { -1.0 };
        let deep = rng.e(0.05, 30.0);
        let Some((mut v, a, b)) = fold(host, kind, dk, deep, rng.e(0.02, 0.4)) else { continue };
        let w = runs(a, b, 0.03);
        // one change of side only, its far side well clear
        if w.len() != 2 || w[1].0.abs() < 100.0 { continue; }
        // only loops whose other pairs are clear by construction: b ends inside
        if v.len() != 3 { let _ = &mut v; }
        let l = lp(&v);
        let r = short(&validate::<f64>(core::slice::from_ref(&l)));
        let r = r.split(['(', ' ']).next().unwrap().to_string();
        let bin = if w[0].0.abs() < 1.0 { "lens<1e" } else if w[0].0.abs() < 10.0 { "lens 1..10e" } else { "lens>10e" };
        *tally.entry(format!("{kind:?} {bin} {r}")).or_default() += 1;
        if r == "VALID" {
            let i = short(&validate::<Interval>(core::slice::from_ref(&l)));
            let k = format!("{kind:?}");
            let s = w[1].1;
            if worst.get(&k).is_none_or(|x| s > x.0) { worst.insert(k, (s, format!("Ival {i} runs {w:?} {v:?}"))); }
        }
    }
    for (k, n) in tally { println!("R3 {k}: {n}"); }
    for (k, w) in worst { println!("R3W {k}: crossing {:.3e} m from the joint: {}", w.0, w.1); }
}

fn circ3(x: V, m: V, y: V) -> S {
    let (d1, d2) = (sub(m, x), sub(y, x));
    let det = 2.0 * (d1.0 * d2.1 - d1.1 * d2.0);
    let (l1, l2) = (dot(d1, d1), dot(d2, d2));
    let c = add(x, ((l1 * d2.1 - l2 * d1.1) / det, (d1.0 * l2 - d2.0 * l1) / det));
    let (wx, wy) = (sub(x, c), sub(y, c));
    S::Arc(c, len(wx), wx.1.atan2(wx.0), (wx.0 * wy.1 - wx.1 * wy.0).atan2(dot(wx, wy)))
}

/// Doubled loops drawn at random, none thicker than an eps anywhere.
#[test]
fn r4_random_doubled() {
    let e = eps();
    let mut rng = Rng(88172645463325252);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..3000 {
        let size = rng.e(1.0, 300.0) * e.sqrt();
        let a = S::Ell((0.0, 0.0), 0.0, 1.0, rng.e(0.3, 3.0), rng.r(0.0, TAU), size);
        let split = rng.r(0.05, 0.95);
        let n = |q: V| { let h = 1e-4; unit(sub(q, a.at(0.5))); let _ = h; let w = a.off(q); let _ = w; unit(q) };
        let mut up = |u: f64| { let q = a.at(u); add(q, mul(n(q), rng.r(-0.9, 0.9) * e)) };
        let m = up(split);
        let b = circ3(a.at(1.0), up((1.0 + split) / 2.0), m);
        let c = circ3(m, up(split / 2.0), a.at(0.0));
        let thick = |s: S| (0..=400).map(|k| a.off(s.at(k as f64 / 400.0)).abs() / e).fold(0.0, f64::max);
        let t = thick(b).max(thick(c));
        if !(t < 1.0) { *tally.entry("skipped: thicker".into()).or_default() += 1; continue; }
        let l = lp(&[a, b, c]);
        let r = short(&validate::<f64>(core::slice::from_ref(&l)));
        if r == "VALID" { println!("R4 VALID thick {t:.2} size {size:.2e} {:?} {b:?} {c:?}", a); }
        *tally.entry(r.split([' ', '(']).next().unwrap().to_string()).or_default() += 1;
    }
    println!("R4 {tally:?}");
}

/// The arc of an ellipse of semi-axes ratio `y`, phases `t`..`t+s`, taken by
/// a similarity to run from `p0` to `p1`.
fn ell_between(p0: V, p1: V, y: f64, t: f64, s: f64) -> S {
    let l = S::Ell((0., 0.), 0., 1., y, t, s);
    let (q0, q1) = (l.at(0.), l.at(1.));
    let (d, w) = (sub(q1, q0), sub(p1, p0));
    let k = len(w) / len(d);
    let g = w.1.atan2(w.0) - d.1.atan2(d.0);
    S::Ell(sub(p0, rot(mul(q0, k), g)), g, k, k * y, t, s)
}
fn poly(s: S, n: usize) -> Vec<V> { (0..=n).map(|k| s.at(k as f64 / n as f64)).collect() }
fn segd(a: V, b: V, q: V) -> f64 { let w = sub(b, a); let l = dot(w, w); let t = if l > 0. { (dot(sub(q, a), w) / l).clamp(0., 1.) } else { 0. }; len(sub(q, add(a, mul(w, t)))) }
/// Whether the loop's polylines cross (away from a shared vertex), and the
/// least distance of pairs that are not neighbours.
fn oracle(v: &[S], n: usize) -> (bool, f64) {
    let ps: Vec<_> = v.iter().map(|s| poly(*s, n)).collect();
    let m = v.len();
    let (mut cross, mut least) = (false, f64::MAX);
    for i in 0..m { for j in i + 1..m {
        let next = j == i + 1; let wrap = i == 0 && j == m - 1;
        for (x, a) in ps[i].windows(2).enumerate() { for (y, b) in ps[j].windows(2).enumerate() {
            if next && x == n - 1 && y == 0 || wrap && x == 0 && y == n - 1 { continue; }
            let o = |p: V, q: V, r: V| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
            if o(a[0], a[1], b[0]) * o(a[0], a[1], b[1]) < 0. && o(b[0], b[1], a[0]) * o(b[0], b[1], a[1]) < 0. { cross = true; }
            if !next && !wrap { least = least.min(segd(a[0], a[1], b[0])).min(segd(b[0], b[1], a[0])); }
        } }
    } }
    (cross, least)
}
fn moved(s: S, k: f64, at: V) -> S {
    let m = |q: V| add(mul(q, k), at);
    match s { S::Line(a, b) => S::Line(m(a), m(b)), S::Arc(c, r, t, w) => S::Arc(m(c), r * k, t, w), S::Ell(c, g, a, b, t, w) => S::Ell(m(c), g, a * k, b * k, t, w) }
}
fn random_loop(rng: &mut Rng) -> Vec<S> {
    let m = 2 + (rng.u() * 4.0) as usize;
    // round about the origin, so that a good share is simple
    let base = rng.r(0., TAU);
    let q: Vec<V> = (0..m).map(|k| { let t = base + TAU * (k as f64 + rng.r(-0.3, 0.3)) / m as f64; mul((t.cos(), t.sin()), rng.r(0.5, 1.5)) }).collect();
    let mut any = false;
    (0..m).map(|k| {
        let (a, b) = (q[k], q[(k + 1) % m]);
        let c = rng.u();
        if c < 0.55 || (k == m - 1 && !any) {
            any = true;
            let top = if rng.u() < 0.2 { 6.0 } else { 3.0 };
            let s = rng.r(0.3, top) * if rng.u() < 0.8 { 1. } else { -1. };
            ell_between(a, b, rng.e(0.1, 10.0), rng.r(0., TAU), s)
        } else if c < 0.75 && m > 2 { S::Line(a, b) } else {
            let s = rng.r(0.3, 3.0) * if rng.u() < 0.8 { 1. } else { -1. };
            let l = S::Arc((0., 0.), 1., 0., s);
            let (d, w) = (sub(l.at(1.), l.at(0.)), sub(b, a));
            let r = len(w) / len(d);
            let g = w.1.atan2(w.0) - d.1.atan2(d.0);
            S::Arc(sub(a, rot((r, 0.), g)), r, g, s)
        }
    }).collect()
}
#[test]
fn r5_random_loops() {
    let seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x1234567);
    let mut rng = Rng(seed);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    for _ in 0..std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(1200) {
        let v = random_loop(&mut rng);
        let (cross, least) = oracle(&v, 60);
        let truth = if cross { "crosses" } else if least > 0.02 { "simple" } else { "near" };
        for (place, k, at) in [("unit", 1.0, (0., 0.)), ("1mm", 1e-3, (0., 0.)), ("100m", 100.0, (0., 0.)), ("1km off", 1.0, (1000.0, -700.0))] {
            let w: Vec<S> = v.iter().map(|s| moved(*s, k, at)).collect();
            let l = lp(&w);
            for (lane, r) in [("f64", short(&validate::<f64>(core::slice::from_ref(&l)))), ("Ival", short(&validate::<Interval>(core::slice::from_ref(&l))))] {
                let h = r.split(['(', ' ']).next().unwrap().to_string();
                let odd = (truth == "crosses" && h == "VALID") || (truth == "simple" && h != "VALID");
                if odd && shown < 60 { shown += 1; let (c, d) = oracle(&w, 400); println!("R5 ODD {truth} {place} {lane}: {r} fine:({c},{d:.2e}) {w:?}"); }
                *tally.entry(format!("{place:8}{lane:5}{truth:8} {h}")).or_default() += 1;
            }
        }
    }
    for (k, n) in tally { println!("R5 {k}: {n}"); }
}

/// The same doubled loops with every arc a circle's: `seg`'s answer.
#[test]
fn r4c_doubled_controls_and_scale() {
    let e = eps();
    // the smallest statement: thickness under an eps, all on circles
    let mut rng = Rng(88172645463325252);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..6000 {
        let size = rng.e(8.0, 30.0) * e.sqrt();
        for ell in [true, false] {
            let seed = rng.0;
            let a = if ell { S::Ell((0.0, 0.0), 0.0, 1.0, rng.e(0.3, 3.0), rng.r(0.0, TAU), size) } else { S::Arc((0.0, 0.0), rng.e(0.3, 3.0), rng.r(0.0, TAU), size) };
            let split = rng.r(0.05, 0.95);
            let mut up = |u: f64| { let q = a.at(u); add(q, mul(unit(q), rng.r(-0.9, 0.9) * e)) };
            let m = up(split);
            let b = circ3(a.at(1.0), up((1.0 + split) / 2.0), m);
            let c = circ3(m, up(split / 2.0), a.at(0.0));
            let thick = |s: S| (0..=400).map(|k| a.off(s.at(k as f64 / 400.0)).abs() / e).fold(0.0, f64::max);
            let t = thick(b).max(thick(c));
            if ell { rng.0 = seed; }
            if !(t < 1.0) { continue; }
            let l = lp(&[a, b, c]);
            let (r, i) = both(&l);
            *tally.entry(format!("ellipse {ell}: f64 {}", r.split([' ', '(']).next().unwrap())).or_default() += 1;
            *tally.entry(format!("ellipse {ell}: Ival {}", i.split([' ', '(']).next().unwrap())).or_default() += 1;
            if r == "VALID" { println!("R4C VALID/{i} thick {t:.2} long {:.2e}m {:?}", len(sub(a.at(0.), a.at(1.))), [a, b, c]); }
        }
    }
    println!("R4C {tally:#?}");
}

fn back(s: S) -> S { match s { S::Line(a, b) => S::Line(b, a), S::Arc(c, r, t, w) => S::Arc(c, r, t + w, -w), S::Ell(c, g, a, b, t, w) => S::Ell(c, g, a, b, t + w, -w) } }
fn turned(s: S, h: f64) -> S { match s { S::Line(a, b) => S::Line(rot(a, h), rot(b, h)), S::Arc(c, r, t, w) => S::Arc(rot(c, h), r, t + h, w), S::Ell(c, g, a, b, t, w) => S::Ell(rot(c, h), g + h, a, b, t, w) } }
fn swap_axes(s: S) -> S { match s { S::Ell(c, g, a, b, t, w) => S::Ell(c, g + FRAC_PI_2, b, a, t - FRAC_PI_2, w), o => o } }

/// The named sound shapes of claim 3, about a metre in size.
fn shapes() -> Vec<(&'static str, Vec<S>)> {
    let (h, q) = (PI, FRAC_PI_2);
    let mut out = vec![];
    let mer = |[globe, top, mouth, lip, drop]: [f64; 5], neck: Option<(f64, f64)>, f: f64| {
        let rt = (globe * globe - top * top).sqrt(); let rm = (globe * globe - mouth * mouth).sqrt();
        let sh = neck.map_or(0.0, |(r, d): (f64, f64)| (rt - r) / d.to_radians().tan());
        let c = sh + f * top; let brim = c + f * mouth;
        let t0 = (-top).atan2(rt); let sw = mouth.atan2(rm) - t0;
        let belly = S::Ell((0., c), 0., globe, f * globe, t0, sw);
        let mut v = vec![];
        if let Some((r, _)) = neck { v.push(S::Line((0., 0.), (r, 0.))); v.push(S::Line((r, 0.), belly.at(0.))); } else { v.push(S::Line((0., 0.), belly.at(0.))); }
        v.push(belly); v.push(S::Line(belly.at(1.), (lip, brim + drop))); v.push(S::Line((lip, brim + drop), (0., brim + drop))); v.push(S::Line((0., brim + drop), (0., 0.)));
        v
    };
    out.push(("bud", mer([0.125, 0.113, 0.095, 0.014, 0.22], None, 1.6)));
    out.push(("lantern", mer([0.44, 0.40, 0.36, 0.09, 0.16], Some((0.052, 70.0)), 1.6)));
    // smooth slot: elliptic ends tangent to the sides
    out.push(("slot", vec![S::Line((-1., -0.5), (1., -0.5)), S::Ell((1., 0.), 0., 0.8, 0.5, -q, h), S::Line((1., 0.5), (-1., 0.5)), S::Ell((-1., 0.), 0., 0.8, 0.5, q, h)]));
    // vessel meridian: 2:1 heads, smooth into the wall, right-angled on the axis
    out.push(("vessel", vec![S::Ell((0., 0.), 0., 1., 0.5, -q, q), S::Line((1., 0.), (1., 2.)), S::Ell((0., 2.), 0., 1., 0.5, 0., q), S::Line((0., 2.5), (0., -0.5))]));
    out.push(("half+chord", vec![S::Ell((0., 0.), 0., 1., 0.5, 0., h), S::Line((-1., 0.), (1., 0.))]));
    out.push(("sharp half+chord", vec![S::Ell((0., 0.), 0., 1., 0.05, -q, h), S::Line((0., 0.05), (0., -0.05))]));
    out.push(("halves", vec![S::Ell((0., 0.), 0., 1., 0.5, 0.4, h), S::Ell((0., 0.), 0., 1., 0.5, 0.4 + h, h)]));
    out.push(("thirds", (0..3).map(|k| S::Ell((0., 0.), 0., 1., 0.5, 0.4 + k as f64 * TAU / 3., TAU / 3.)).collect()));
    out.push(("circle half + ellipse half", vec![S::Arc((0., 0.), 1., 0., h), S::Ell((0., 0.), 0., 1., 0.5, h, h)]));
    out.push(("egg: two half ellipses", vec![S::Ell((0., 0.), 0., 0.6, 1.2, 0., h), S::Ell((0., 0.), 0., 0.6, 0.7, h, h)]));
    out.push(("oval of a thin band", vec![S::Ell((0., 0.), 0., 1., 0.6, 0., h), S::Line((-1., 0.), (-0.9, 0.)), S::Ell((0., 0.), 0., 0.9, 0.5, h, -h), S::Line((0.9, 0.), (1., 0.))]));
    out.push(("crescent on circle", vec![S::Ell((0., 0.), 0., 1., 0.6, 0., h), S::Arc((0., -1.), 2f64.sqrt(), 0.75 * PI, -h / 2.)]));
    out.push(("near full arc", { let e = S::Ell((0., 0.), 0., 1., 0.5, 0.2, TAU - 1e-3); vec![e, S::Line(e.at(1.), e.at(0.))] }));
    out.push(("whole", vec![S::Ell((0., 0.), 0., 1., 0.5, 0.2, TAU)]));
    out
}
#[test]
fn r6_sound_shapes() {
    let mut bad = 0; let mut n = 0;
    let mut tally = std::collections::BTreeMap::<String, Vec<String>>::new();
    for (name, v) in shapes() {
        for size in [1e-3, 1e-2, 1.0, 100.0] { for at in [(0., 0.), (700., -720.)] { for turn in [0.0, 0.7] {
            for form in 0..3 {
                let mut w: Vec<S> = v.iter().map(|s| moved(turned(*s, turn), size, at)).collect();
                if form == 1 { w = w.iter().rev().map(|s| back(*s)).collect(); }
                if form == 2 { w = w.iter().map(|s| swap_axes(*s)).collect(); }
                let (f, i) = both(&lp(&w));
                for (lane, r) in [("f64", f), ("Ival", i)] {
                    n += 1;
                    if r != "VALID" { bad += 1; tally.entry(format!("{name} | {lane} size {size:.0e} {} turn {turn} | {r}", if at.0 == 0. { "origin" } else { "1km" })).or_default().push(["fwd", "rev", "swap"][form].into()); }
                }
            }
        } } }
    }
    println!("R6 eps {:e}: {bad} of {n} refused", eps());
    for (k, w) in tally { println!("R6 {k} {w:?}"); }
}
/// At what turn a joint of two sound arcs is refused, by size: an ellipse
/// arc's against a circle's in the same place.
#[test]
fn r7_joint_angles() {
    for size in [1e-3, 1e-2, 1.0] {
        for turn in [0.5_f64, 0.1, 0.03, 0.01, 3e-3, 1e-3, 3e-4, 1e-4] {
            let mut row = vec![];
            for ell in [true, false] { for kind in [K::L, K::C] {
                // the leg folded back over the host by `turn`: a sharp tip.
                let host = if ell { S::Ell((0., 0.), 0., 1.2, 0.8, 0.3, 1.0) } else { S::Arc((0., 0.), 1.0, 0.3, 1.0) };
                let e1 = host.at(1.0); let e0 = host.at(0.9999); let t = unit(sub(e0, e1));
                let n = mul(e1, -1. / len(e1)); let n = unit(sub(n, mul(t, dot(n, t))));
                let dir = add(mul(t, turn.cos()), mul(n, turn.sin()));
                let b = match kind { K::L => S::Line(e1, add(e1, mul(dir, -0.0 + 0.3 * turn))), _ => { let c = add(e1, mul(n, 0.5)); let r = len(sub(e1, c)); let w = sub(e1, c); let _ = dir; S::Arc(c, r, w.1.atan2(w.0), if dot(left(w), t) > 0. { 0.4 } else { -0.4 }) } };
                let v: Vec<S> = [host, b, S::Line(b.at(1.0), host.at(0.0))].iter().map(|s| moved(*s, size, (0., 0.))).collect();
                row.push(both(&lp(&v)).0);
            } }
            println!("R7 size {size:.0e} turn {turn:.0e}: ell-L {} | ell-C {} | circ-L {} | circ-C {}", row[0], row[1], row[2], row[3]);
        }
    }
}

/// Claim 1, targeted: a segment that is no neighbour passes through an
/// ellipse arc (blunt, middle, sharp) at `s` from the arc's end, by `past`.
#[test]
fn r8_known_faults() {
    let e = eps();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut rng = Rng(0xABCDEF12345);
    let mut valid = 0;
    for _ in 0..4000 {
        let y = rng.e(0.05, 20.0);
        let (t0, sw) = (rng.r(0., TAU), rng.r(0.4, 2.8));
        let a = S::Ell((0., 0.), rng.r(0., TAU), 1., y, t0, sw);
        // the place, by parameter: anywhere, or some eps from an end, or at the tip
        let u = match (rng.u() * 4.) as usize {
            0 => rng.r(0., 1.),
            1 => rng.e(1e-1, 1e6) * e,
            2 => 1. - rng.e(1e-1, 1e6) * e,
            _ => { let tip = ((t0 / FRAC_PI_2).ceil() * FRAC_PI_2 - t0) / sw; tip.min(1.) }
        };
        let q = a.at(u);
        let ends = len(sub(q, a.at(0.))).min(len(sub(q, a.at(1.)))) / e;
        let (d0, d1) = (a.at((u - 1e-5).max(0.)), a.at((u + 1e-5).min(1.)));
        let t = unit(sub(d1, d0));
        let n = left(t);
        // the other loop: a triangle or an ellipse or a circle poking its
        // corner or its flank `past` eps through
        let past = rng.e(0.1, 1e7);
        let shape = (rng.u() * 4.) as usize;
        let side = if rng.u() < 0.5 { 1. } else { -1. };
        let small = 0.01 * y.min(1.);
        let nn = mul(n, side);
        let other = match shape {
            // corner poking
            0 => { let c = add(q, mul(nn, past * e)); vec![S::Line(c, add(c, add(mul(nn, -small), mul(t, small)))), S::Line(add(c, add(mul(nn, -small), mul(t, small))), add(c, add(mul(nn, -small), mul(t, -small)))), S::Line(add(c, add(mul(nn, -small), mul(t, -small))), c)] }
            1 => { let r = small; vec![S::Arc(add(q, mul(nn, past * e - r)), r, 1., TAU)] }
            2 => { let r = small; vec![S::Ell(add(q, mul(nn, past * e - 0.5 * r)), t.1.atan2(t.0), r, 0.5 * r, 1., TAU)] }
            // straight across
            _ => { let (x, z) = (add(q, mul(nn, small)), add(q, mul(nn, -small))); let w = add(z, mul(t, small)); vec![S::Line(x, z), S::Line(z, w), S::Line(w, x)] }
        };
        // host closed by a chord
        let host = vec![a, S::Line(a.at(1.), a.at(0.))];
        let r = short(&validate::<f64>(&[lp(&host), lp(&other)]));
        let i = short(&validate::<Interval>(&[lp(&host), lp(&other)]));
        // truth: does the other hold points either side of `a`, by over 0.1 eps, within a?
        let clear = r.starts_with("VALID") || r.starts_with("EllipseContainment");
        let ci = i.starts_with("VALID") || i.starts_with("EllipseContainment");
        let h = r.split(['(', ' ']).next().unwrap().to_string();
        let b = if past < 1. { "<1e" } else if past < 10. { "1..10e" } else if past < 100. { "10..100e" } else { ">100e" };
        let en = if ends < 10. { "end" } else { "in" };
        let b = if shape == 3 { "across" } else { b };
        *tally.entry(format!("{} {en} past {b}: {h}", ["corner", "circle", "ellipse", "line"][shape])).or_default() += 1;
        if (clear || ci) && (shape == 3 || (past > 1. && past * e < 0.3 * small)) && ends > 2. { valid += 1; if valid < 12 { println!("R8 CLEAR past {past:.2} ends {ends:.2} f64 {r} Ival {i} {host:?} {other:?}"); } }
    }
    for (k, n) in tally { println!("R8 {k}: {n}"); }
}

/// A shape held clear of an ellipse arc by `gap`: no verdict may say that
/// they meet.
#[test]
fn r9_no_false_verdict() {
    let e = eps();
    let mut rng = Rng(0x55AA55AA1234);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..3000 {
        let y = rng.e(0.05, 20.0);
        let a = S::Ell((0., 0.), rng.r(0., TAU), 1., y, rng.r(0., TAU), rng.r(0.4, 2.8));
        let u = match (rng.u() * 3.) as usize { 0 => rng.r(0., 1.), 1 => rng.e(1e-1, 1e6) * e, _ => 1. - rng.e(1e-1, 1e6) * e };
        let q = a.at(u);
        let t = unit(sub(a.at(u + 1e-5), a.at(u - 1e-5)));
        let out = if dot(left(t), q) > 0. { left(t) } else { mul(left(t), -1.) };
        let gap = rng.e(1.5, 1e5);
        let small = 0.01 * y.min(1.);
        let shape = (rng.u() * 3.) as usize;
        let c = add(q, mul(out, gap * e));
        let other = match shape {
            0 => { let (f, g) = (add(c, add(mul(out, small), mul(t, small))), add(c, add(mul(out, small), mul(t, -small)))); vec![S::Line(c, f), S::Line(f, g), S::Line(g, c)] }
            1 => vec![S::Arc(add(c, mul(out, small)), small, 1., TAU)],
            _ => vec![S::Ell(add(c, mul(out, 0.5 * small)), t.1.atan2(t.0), small, 0.5 * small, 1., TAU)],
        };
        let host = vec![a, S::Line(a.at(1.), a.at(0.))];
        // the outer side may still meet the chord by an end; skip those near one
        for (lane, r) in [("f64", short(&validate::<f64>(&[lp(&host), lp(&other)]))), ("Ival", short(&validate::<Interval>(&[lp(&host), lp(&other)])))] {
            let h = r.split(['(', ' ']).next().unwrap().to_string();
            if ["Crossing", "Touch", "Overlap", "TangentialContact"].contains(&h.as_str()) { println!("R9 FALSE gap {gap:.2} {lane} {r} {host:?} {other:?}"); }
            let b = if gap < 10. { "1.5..10" } else if gap < 30. { "10..30" } else if gap < 1000. { "30..1000" } else { ">1000" };
            *tally.entry(format!("{} {lane} gap {b}: {h}", ["corner", "circle", "ellipse"][shape])).or_default() += 1;
        }
    }
    for (k, n) in tally { println!("R9 {k}: {n}"); }
}

/// What is left on the log, how joints read, and the words.
#[test]
fn r10_logs_joints_words() {
    use geom_core::k_stats::Bracket;
    for (name, v) in shapes() {
        for lane in ["f64", "Ival"] {
            let l = lp(&v);
            let b = Bracket::open();
            let r = if lane == "f64" { validate::<f64>(&[l.clone()]) } else { validate::<Interval>(&[l.clone()]) };
            let rec = b.finish();
            println!("R10 log {name} {lane}: {} verdicts {} escalations {:?}", short(&r), rec.verdicts.len(), rec.escalations.iter().map(|e| e.predicate()).collect::<std::collections::BTreeSet<_>>());
        }
        let vp = Profile::new(SketchPlane::<f64>::xy(), vec![lp(&v)]).validate(Tol::witness()).unwrap();
        let j = &vp.loops()[0];
        println!("R10 joints {name}: tangent {:?} cusps {:?} decided {:?}", j.tangent_joints(), j.cusp_joints(), j.decided_joints().iter().map(|d| (d.joint, d.carriers, d.reverses)).collect::<Vec<_>>());
    }
    // refusals and what is on the log
    let host = S::Ell((0., 0.), 0., 2., 1., 0.3, TAU);
    let e = eps();
    let tri = |h: f64| vec![S::Line((-5., h), (5., h)), S::Line((5., h), (0., h + 9.)), S::Line((0., h + 9.), (-5., h))];
    for (what, h) in [("clearance", 1. + 5.5 * e), ("shallow", 1. - 12. * e), ("shallow", 1. - 50. * e)] {
        let ls = [lp(&[host]), lp(&tri(h))];
        for lane in ["f64", "Ival"] {
        let b = Bracket::open();
        let r = if lane == "f64" { validate::<f64>(&ls) } else { validate::<Interval>(&ls) };
        let rec = b.finish();
        println!("R10 refusal {what} {lane}: {} | log {} | {}", short(&r), rec.escalations.len(), r.unwrap_err());
        }
    }
    let c = S::Ell((0., 1.5 - 20. * e), 0., 1., 0.5, 0.3, TAU);
    println!("R10 refusal ell/ell: {}", validate::<f64>(&[lp(&[host]), lp(&[c])]).unwrap_err());
}

/// Boxed: a half oval shifted, stretched and scaled over a box.
#[test]
fn r11_boxes() {
    let f = Interval::from_f64;
    for w in [0., 1e-9, 1e-6, 1e-3, 1e-1] {
        let iv = |c: f64| if w == 0. { f(c) } else { Interval::from_bounds(c - w, c + w) };
        for (what, dx, dy, k, h) in [("shift x", iv(0.), f(0.), f(1.), f(1.)), ("shift both", iv(0.), iv(0.), f(1.), f(1.)), ("scale", f(0.), f(0.), iv(1.), f(1.)), ("height", f(0.), f(0.), f(1.), iv(1.))] {
            for close in ["chord", "corner", "ellipse"] {
                let pt = |x: f64, y: f64| Point2::new(f(x) * k + dx, f(y) * k + dy);
                let e = |b: Interval, s: f64| Segment::Ellipse(Ellipse2 { centre: pt(0., 0.), principal: UnitVec2::exact_x(), semi_u: f(2.) * k, semi_v: b * k, sweep: f(s) });
                let mut l = vec![(pt(2., 0.), e(h, PI))];
                match close { "chord" => l.push((pt(-2., 0.), Segment::Line)), "corner" => { l.push((pt(-2., 0.), Segment::Line)); l.push((pt(0., -1.), Segment::Line)); } _ => l.push((pt(-2., 0.), e(f(0.7), PI))) }
                let r = Profile::new(SketchPlane::<Interval>::xy(), vec![RawLoop::new(l)]).validate(Tol::witness()).map(|_| ());
                println!("R11 {what} ±{w:.0e} {close}: {}", short(&r));
            }
        }
    }
}

/// Lines and circle arcs only, at random and near the band: the whole answer
/// and log, for the base to be held to.
#[test]
fn r12_lines_and_arcs() {
    use geom_core::k_stats::Bracket;
    let e = eps();
    let mut rng = Rng(0x7777_1234_5678);
    let mut out = String::new();
    let mut say = |l: &[ProfileLoop<f64>]| {
        for lane in 0..2 {
            let b = Bracket::open();
            let r = if lane == 0 { validate::<f64>(l) } else { validate::<Interval>(l) };
            let rec = b.finish();
            let v: Vec<String> = rec.verdicts.iter().map(|v| format!("{:?}", v)).collect();
            let x: Vec<String> = rec.escalations.iter().map(|v| format!("{:?}", v)).collect();
            out.push_str(&format!("R12 {r:?} {v:?} {x:?}\n"));
        }
    };
    for k in 0..1500 {
        // random simple-ish loops with no ellipse
        let m = 2 + (rng.u() * 4.0) as usize;
        let base = rng.r(0., TAU);
        let mut q: Vec<V> = (0..m).map(|k| { let t = base + TAU * (k as f64 + rng.r(-0.3, 0.3)) / m as f64; mul((t.cos(), t.sin()), rng.r(0.3, 1.5)) }).collect();
        if k % 3 == 0 && m > 3 { let n = add(mul(add(q[0], q[1]), 0.5), mul(unit(q[0]), rng.e(0.1, 100.) * e)); q[3] = n; }
        let v: Vec<S> = (0..m).map(|k| { let (a, b) = (q[k], q[(k + 1) % m]);
            if m > 2 && rng.u() < 0.5 { S::Line(a, b) } else { let s = rng.r(0.3, 5.0) * if rng.u() < 0.8 { 1. } else { -1. };
                let l = S::Arc((0., 0.), 1., 0., s); let (d, w) = (sub(l.at(1.), l.at(0.)), sub(b, a)); let r = len(w) / len(d); let g = w.1.atan2(w.0) - d.1.atan2(d.0); S::Arc(sub(a, rot((r, 0.), g)), r, g, s) } }).collect();
        say(&[lp(&v)]);
    }
    for _ in 0..400 {
        // folds and doubled loops on circles, and two loops near a touch
        let host = S::Arc((0., 0.), 1.5, rng.r(0., TAU), 1.2);
        let dk = rng.e(1e-7, 1.0) * if rng.u() < 0.5 { 1. } else { -1. };
        let kind = if rng.u() < 0.5 { K::L } else { K::C };
        if let Some((v, _, _)) = fold(host, kind, dk, rng.e(0.05, 30.), rng.e(0.02, 0.4)) { say(&[lp(&v)]); }
        let r = rng.r(0.2, 0.8); let t = rng.r(0., TAU); let d = 1.5 + r + rng.r(-30., 30.) * e;
        say(&[lp(&[S::Arc((0., 0.), 1.5, 0.2, TAU)]), lp(&[S::Arc((d * t.cos(), d * t.sin()), r, 0.1, TAU)])]);
    }
    std::fs::write(std::env::var("R12_OUT").unwrap_or("/dev/null".into()), out).unwrap();
}

/// Claim 11: one validation's cost, the least of several runs.
#[test]
fn r13_costs() {
    use geom_core::{Sym, SymBudget, sym};
    let shapes = shapes();
    for name in ["bud", "lantern", "halves", "half+chord", "slot"] {
        let Some((_, v)) = shapes.iter().find(|(n, _)| *n == name) else { continue };
        let l = lp(v);
        let one = core::slice::from_ref(&l);
        let least = |n: usize, f: &dyn Fn()| (0..n).map(|_| { let t = std::time::Instant::now(); f(); t.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min);
        let a = least(20, &|| { let _ = validate::<f64>(one); });
        let b = least(20, &|| { let _ = validate::<Interval>(one); });
        let budget = SymBudget { max_terms: 512, max_degree: 16 };
        let c = least(4, &|| { sym::with_session(budget, || { let _ = validate::<Sym<Interval>>(one); }); });
        // one session, as a drive's leaves do not share: ten in a row
        let t = std::time::Instant::now();
        sym::with_session(budget, || for _ in 0..10 { let _ = validate::<Sym<Interval>>(one); });
        println!("R13 {name}: f64 {a:.3} ms, Interval {b:.3} ms, Sym<Interval> {c:.1} ms, ten in one session {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    }
}

/// Claim 8: a cusp, and a joint a hair off a cusp, into and out of an
/// ellipse arc, against the same drawing on a circle's.
#[test]
fn r14_cusps() {
    for (name, host) in [("ellipse", S::Ell((0., 0.), 0.4, 2., 1., 0.5, 1.2)), ("circle", S::Arc((0., 0.), 1.5, 0.5, 1.2))] {
        let (s, z) = (host.at(0.), host.at(1.));
        let t = match host { S::Ell(_, g, a, b, t0, w) => unit(rot((-a * (t0 + w).sin(), b * (t0 + w).cos()), g)), _ => left(unit(z)) };
        for off in [0.0, -1e-10, -1e-8, -1e-6, -1e-4, 1e-10, 1e-8, 1e-6, 1e-4] {
            // back along the tangent, turned `off` into the arc
            let d = rot(mul(t, -1.), -off);
            let far = add(z, mul(d, 0.5));
            let l = lp(&[host, S::Line(z, far), S::Line(far, mul(s, 1.8)), S::Line(mul(s, 1.8), s)]);
            let one = core::slice::from_ref(&l);
            let vp = Profile::new(SketchPlane::<f64>::xy(), vec![l.clone()]).validate(Tol::witness());
            let j = vp.as_ref().ok().map(|v| { let q = &v.loops()[0]; (format!("{:?}", q.tangent_joints()), q.decided_joints().iter().map(|d| (d.joint, d.reverses, d.carriers)).collect::<Vec<_>>()) });
            if let Err(e) = &vp { println!("R14 {name} says: {e} | {e:?}"); }
            println!("R14 {name} off {off:.0e}: f64 {} | Ival {} | {j:?}", short(&validate::<f64>(one)), short(&validate::<Interval>(one)));
        }
    }
}
