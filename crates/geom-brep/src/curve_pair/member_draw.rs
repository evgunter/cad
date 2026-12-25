//! **A box's answer against its members'**: every kind of pair, any one quantity
//! boxed, half the boxes set beside a turn of the answer. Scratch, for a change
//! to `curve_pair`; not for main as it stands. Two tests, both ignored, run from
//! this crate with `--release`, `RUST_MIN_STACK=134217728` and `--nocapture`:
//!
//! - `members`: `KA` 0 line, 1 circle, 2 ellipse, 3 a copy of the other; `KB` 0
//!   line, 1 circle, 2 ellipse, 3 spline; `AG_SEED`, `AG_SECS`. `AG_IV=1` boxes
//!   plain intervals and not symbols: an ellipse or a spline takes seconds a box
//!   over symbols, and a spline can outgrow memory. `THIN=1` keeps a crossing and
//!   sets the box short of where the answer turns. `EDGE=1` reads
//!   `curve_face::read` over two edges. **A line with `SILENT` and `DIFFERS` or
//!   `PARTED` is a fault.**
//! - `wild_members`: at `f64`, each search's output drawn at random, `WILD` 1 the
//!   polished pairs, 2 the feet, 3 both. **A line `OTHER MEETINGS` is a fault.**
#![allow(warnings)]
use core::f64::consts::{PI, TAU};
use geom::*;
use crate::curve_pair::*;
use geom_core::k_stats::Bracket;
use geom_core::lift::Stated;
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::*;
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;
const E: f64 = 1e-9;
type BX = Sym<Interval>;
pub fn over<R>(c: f64, h: f64, f: impl FnOnce(BX) -> R) -> R {
    let b = SymBudget { max_terms: 4096, max_degree: 128 };
    let (lo, hi) = (c - h, c + h);
    with_session_rules(b, SymRules::shipped(), || f(Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi))).0
}
fn sg(r: &mut Rng) -> f64 { if r.below(2) == 0 { 1.0 } else { -1.0 } }
/// A curve, built at any scalar.
#[derive(Clone, Debug)]
pub enum Spec {
    Line,
    Conic { o: Point3<f64>, u: Vec3<f64>, p: f64, q: f64 },
    Net { ks: Vec<f64>, pts: Vec<Point3<f64>>, ws: Vec<f64> },
}
impl Spec {
    /// The same curve moved, a conic scaled about its centre too.
    pub fn moved<T: StoresFoot>(&self, scale: T, by: Vec3<T>) -> Curve3<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let p3 = |p: Point3<f64>| Point3::new(k(p.x), k(p.y), k(p.z)) + by;
        let up = Vec3::new(k(0.), k(0.), k(1.));
        match self {
            Spec::Line => Curve3::line(p3(Point3::new(0., 0., 0.)), UnitVec3::squared(v(Vec3::new(1., 0., 0.)))),
            Spec::Conic { o, u, p, q } if p == q => Curve3::circle(p3(*o), up, Size::fixture(k(*p) * scale), v(*u)),
            Spec::Conic { o, u, p, q } => Curve3::Ellipse(Ellipse::new(Frame::new(p3(*o), up, v(*u)), Size::fixture(k(*p) * scale), Size::fixture(k(*q) * scale))),
            Spec::Net { .. } => { let Curve3::Nurbs(n) = self.at::<T>() else { unreachable!() }; Curve3::Nurbs(std::sync::Arc::new(n.map_points(|p| p + by))) }
        }
    }
    pub fn at<T: StoresFoot>(&self) -> Curve3<T> {
        let k = T::from_f64;
        let v = |v: Vec3<f64>| Vec3::new(k(v.x), k(v.y), k(v.z));
        let p3 = |p: Point3<f64>| Point3::new(k(p.x), k(p.y), k(p.z));
        let up = Vec3::new(k(0.), k(0.), k(1.));
        match self {
            Spec::Line => Curve3::line(p3(Point3::new(0., 0., 0.)), UnitVec3::squared(v(Vec3::new(1., 0., 0.)))),
            Spec::Conic { o, u, p, q } if p == q => Curve3::circle(p3(*o), up, Size::fixture(k(*p)), v(*u)),
            Spec::Conic { o, u, p, q } => Curve3::ellipse(p3(*o), up, Size::fixture(k(*p)), Size::fixture(k(*q)), v(*u)).unwrap(),
            Spec::Net { ks, pts, ws } => Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(
                Knots::from(KnotVector::clamped(ks.clone(), 3).unwrap()), pts.clone(), ws.clone()).unwrap().fixture_at(k))),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Pose {
    /// 0 line, 1 circle, 2 ellipse
    pub ka: usize,
    pub ratio: f64,
    pub other: Spec,
    pub name: String,
    /// radius, turn, off, lift, slant, a0, a1, b0, b1
    pub at: [f64; 9],
}
/// The other curve through the origin along x, bending to +y; its parameter there and its speed.
fn other(r: &mut Rng, kind: usize) -> (Spec, f64, f64, f64, String) {
    let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
    let size = r.log_uniform(0.05, 3.0);
    match kind {
        0 => (Spec::Line, 0.0, 1.0, 0.0, "line".into()),
        1 => (Spec::Conic { o: Point3::new(0., size, 0.), u: v(0., -1., 0.), p: size, q: size }, 0.0, size, 1.0 / size, "circle".into()),
        2 => {
            // the point at anomaly t of an ellipse, turned so that its tangent is x
            let (p, q) = (size, size * r.log_uniform(0.05, 0.95));
            let t = [0.0, PI / 2.0, r.range(0.0, TAU)][r.below(3)];
            let (s, c) = t.sin_cos();
            let (dx, dy) = (-p * s, q * c);
            let sp = dx.hypot(dy);
            let (dx, dy) = (dx / sp, dy / sp);
            // u such that dx*u + dy*w = x with w = z×u
            let u = v(dx, -dy, 0.0);
            let w = v(dy, dx, 0.0);
            let o = Point3::new(0., 0., 0.) - (u * (p * c) + w * (q * s));
            (Spec::Conic { o, u, p, q }, t, sp, p * q / sp.powi(3), "ellipse".into())
        }
        _ => {
            // a cubic through the origin at 1/2, two spans, an interior knot elsewhere, perhaps out of plane
            let k = r.range(-1.5, 1.5) / size;
            let twist = if r.below(2) == 0 { 0.0 } else { r.range(-1.0, 1.0) };
            let rational = r.below(2) == 0;
            let mut pts: Vec<Point3<f64>> = (0..5).map(|i| { let x = (i as f64 - 2.0) * size * 0.5; Point3::new(x, 0.5 * k * x * x + r.range(-0.1, 0.1) * size, twist * x * x * x / (size * size) ) }).collect();
            let ws: Vec<f64> = (0..5).map(|_| if rational { r.range(0.6, 1.6) } else { 1.0 }).collect();
            let kn = r.range(0.3, 0.7);
            let ks = vec![0., 0., 0., 0., kn, 1., 1., 1., 1.];
            let mk = |pts: Vec<Point3<f64>>| Spec::Net { ks: ks.clone(), pts, ws: ws.clone() };
            let c = mk(pts.clone()).at::<f64>();
            let t = r.range(0.25, 0.75);
            let p = c.eval(t);
            // turn the net so that the tangent there is x
            let d = c.deriv(t); let sp = d.norm(); let e1 = d * (1.0 / sp);
            let h = v(0., 0., 1.); let e2 = h.cross(e1); let e2 = e2 * (1.0 / e2.norm()); let e3 = e1.cross(e2);
            let net = pts.iter().map(|&q| { let w = q - p; Point3::new(w.dot(e1), w.dot(e2), w.dot(e3)) }).collect();
            (mk(net), t, sp, k.abs(), "spline".into())
        }
    }
}
pub fn draw(r: &mut Rng, kb: usize, ka: usize) -> Pose {
    let (o, tb, sb, bend, name) = other(r, kb);
    let ra = r.log_uniform(0.05, 3.0);
    let ratio = if ka == 2 { r.log_uniform(0.05, 0.95) } else { 1.0 };
    let turn = match r.below(5) { 0 => 0.0, 1 => sg(r) * r.log_uniform(1e-7, 1e-4), 2 => sg(r) * r.log_uniform(1e-4, 1e-2), _ => r.range(-3.0, 3.0) };
    let off = match r.below(5) { 0 | 1 => 0.0, 2 => r.range(-15.0, 15.0) * E, 3 => sg(r) * r.log_uniform(1.0, 1e5) * E, _ => r.range(-1.0, 1.0) * E };
    let lift = match r.below(4) { 0 => r.range(-1.2, 1.2) * E, 1 => r.range(-15.0, 15.0) * E, _ => 0.0 };
    let slant = match r.below(5) { 0 => sg(r) * r.log_uniform(1e-9, 1e-5), 1 => r.range(-1.5, 1.5), _ => 0.0 };
    let sine = (turn.sin().abs()).max(slant.sin().abs()).max(1e-6);
    // the other root of a near tangency, in metres from the first
    let mut rel = bend.max(1.0 / ra);
    let root = if off != 0.0 { (2.0 * off.abs() / rel).sqrt() } else { 2.0 * turn.sin().abs() / rel };
    let near = |r: &mut Rng| match r.below(6) { 0 => 0.0, 1 => r.range(-1.2, 1.2) * E / sine, 2 => r.range(-15.0, 15.0) * E, 3 => sg(r) * root + r.range(-15.0, 15.0) * E, 4 => sg(r) * r.log_uniform(1.0, 1e5) * E, _ => r.range(-1.2, 1.2) * E };
    let pick = |r: &mut Rng, s: f64, sp: f64, most: f64| if r.below(2) == 0 { s * r.range(0.05, most) } else { near(r) / sp };
    let mut two = |r: &mut Rng, sp: f64, most: f64| { let (mut x, mut y) = (pick(r, -1.0, sp, most), pick(r, 1.0, sp, most)); if x > y { std::mem::swap(&mut x, &mut y) } if y - x < 20.0 * E / sp && r.below(4) > 0 { y = x + 0.05 } if y <= x { y = x + 1e-3 } (x, y) };
    if ka == 3 {
        let small = |r: &mut Rng| match r.below(4) { 0 => 0.0, 1 => r.range(-12.0, 12.0) * E, _ => r.range(-1.5, 1.5) * E };
        let most = match kb { 0 => 1.0, 3 => 0.24, _ => 3.1 };
        let spot = |r: &mut Rng| tb + r.range(-most, most);
        let mut arc = |r: &mut Rng| { let (x, y) = (spot(r), spot(r)); if x < y { (x, y + 1e-6) } else { (y, x + 1e-6) } };
        let a = arc(r); let mut b = arc(r);
        match r.below(5) { 0 => { let l = b.1 - b.0; b.0 = a.1 + near(r) / sb; b.1 = b.0 + l.min(if kb == 3 { (0.98 - b.0).max(0.01) } else { l }); } 1 => b.0 = a.0 + near(r) / sb, 2 => b = a, _ => {} }
        if b.1 <= b.0 { b.1 = b.0 + 1e-3 }
        let scale = if kb == 1 || kb == 2 { 1.0 + small(r) } else { 1.0 };
        return Pose { ka, ratio, other: o, name, at: [scale, 0.0, small(r), small(r), 0.0, a.0, a.1, b.0, b.1] };
    }
    let a = two(r, if ka == 0 { 1.0 } else { ra }, if ka == 0 { 1.0 } else { 3.0 });
    let b = two(r, sb, match kb { 0 => 1.0, 3 => 0.24, _ => 3.0 });
    Pose { ka, ratio, other: o, name, at: [ra, turn, off, lift, slant, a.0, a.1, tb + b.0, tb + b.1] }
}
pub struct Got { pub census: Option<(bool, bool)>, pub answer: Result<String, String>, pub open: usize, pub record: Vec<(String, Sign)>, pub opens: Vec<String> }
fn spans<T: StoresFoot, R>(p: T, which: usize, pose: &Pose, f: impl FnOnce(&Span<'_, T>, &Span<'_, T>) -> R) -> R {
    let k = T::from_f64;
    let q = |i: usize| if i == which { p } else { k(pose.at[i]) };
    let z = k(0.0);
    let (s, c) = (q(1).sin(), q(1).cos());
    let (ss, cs) = (q(4).sin(), q(4).cos());
    let at = Point3::new(z, q(2), q(3));
    let mine = if pose.ka == 3 {
        pose.other.moved(q(0), Vec3::new(z, q(2), q(3)))
    } else if pose.ka == 0 {
        Curve3::line(at, UnitVec3::squared(Vec3::new(c * cs, s * cs, ss)))
    } else {
        let d = Vec3::new(c, s, z);
        let side = Vec3::new(z - s, c, z);
        let m = Vec3::new(z, z, k(1.0)) * cs + side * ss;
        let n = d.cross(m);
        let r = q(0);
        if pose.ka == 1 { Curve3::circle(at - n * r, m, Size::fixture(r), n) } else { Curve3::Ellipse(Ellipse::new(Frame::new(at - n * r, m, n), Size::fixture(r), Size::fixture(r * k(pose.ratio)))) }
    };
    let theirs = pose.other.at::<T>();
    f(&Span::new(&mine, (q(5), q(6))), &Span::new(&theirs, (q(7), q(8))))
}
/// The whole answer, spelled here and not by the kernel's record.
pub fn spell<T: Real>(m: &Meetings<T>) -> String {
    let at = |h: &Hit<T>| match h { Hit::On { .. } => "o", Hit::End(SpanEnd::Start) => "S", Hit::End(SpanEnd::Stop) => "T" };
    let kind = |k: &MeetingKind<T>| match k { MeetingKind::Crossing => "x".into(), MeetingKind::Touch { parting } => format!("t{:?}{:?}", parting.of_first, parting.of_second), MeetingKind::AtEnd => "e".into(), MeetingKind::Along => "r".into(), MeetingKind::Undecided => "?".into() };
    let list = |l: &[Meeting<T>]| { let mut v: Vec<String> = l.iter().map(|m| format!("{}{}{}", at(&m.on_a), at(&m.on_b), kind(&m.kind))).collect(); v.sort(); v.join(",") };
    format!("{:?} [{}] beside [{}] run {} undecided {}", m.shared, list(&m.points), list(&m.beside), m.shares_a_run(), m.undecided.is_some())
}
pub fn read<T: StoresFoot>(p: T, which: usize, pose: &Pose, swap: bool) -> Got {
    spans(p, which, pose, |a, b| {
        let band = Band::new(E, 10.0 * E).unwrap();
        if std::env::var("EDGE").is_ok() {
            // the second curve as two edges of a boundary, cut inside its span
            let (t0, t1) = b.params();
            let m = t0 + (t1 - t0) * T::from_f64(if pose.at[2] > 0.0 { 0.5 } else { 0.37 });
            let (one, two) = (Span::new(b.carrier(), (t0, m)), Span::new(b.carrier(), (m, t1)));
            let edges = [(b.carrier().eval(t0), one), (b.carrier().eval(m), two)];
            let lone = [b.carrier().eval(t1)];
            let br = Bracket::open();
            let met = crate::curve_face::read(a, &edges, &lone, band);
            let log = br.finish();
            let at = |h: &Hit<T>| match h { Hit::On { .. } => "o".to_string(), Hit::End(e) => format!("{e:?}") };
            let answer = met.map(|r| { let mut v: Vec<String> = r.meetings.iter().map(|m| format!("{} {}", at(&m.on_span), match &m.on_boundary { crate::curve_face::OnBoundary::Vertex(i) => format!("v{i}"), crate::curve_face::OnBoundary::Lone(i) => format!("l{i}"), crate::curve_face::OnBoundary::Edge(i, h) => format!("e{i}{}", at(h)) })).collect(); v.sort(); format!("{v:?} shared {:?}", r.shared) }).map_err(|e| format!("{e:?}").chars().take(12).collect());
            return Got { census: None, answer, open: log.escalations.len(), record: log.verdicts.iter().map(|v| (v.predicate.to_string(), v.sign)).collect(), opens: log.escalations.iter().map(|e| e.predicate().to_string()).collect() };
        }
        let br = Bracket::open();
        let met = if swap { meet(b, a, band) } else { meet(a, b, band) };
        let log = br.finish();
        let why = |e: &MeetRefusal<T>| { let f = format!("{:?}", e.fault); f.chars().take_while(|c| c.is_alphanumeric()).collect::<String>() };
        Got { census: met.as_ref().ok().map(|m| (m.points.iter().chain(&*m.beside).any(|p| matches!((&p.on_a, &p.on_b), (Hit::On { .. }, Hit::On { .. }))), m.shares_a_run())), answer: met.as_ref().map(spell).map_err(why), open: log.escalations.len(), record: log.verdicts.iter().map(|v| (v.predicate.to_string(), v.sign)).collect(), opens: log.escalations.iter().map(|e| e.predicate().to_string()).collect() }
    })
}
pub fn width(r: &mut Rng, which: usize, at: &[f64; 9]) -> f64 {
    let wide = |r: &mut Rng| match r.below(3) { 0 => r.log_uniform(1e-12, 1e-8), 1 => r.log_uniform(1e-9, 1e-6), _ => r.log_uniform(1e-7, 1e-3) };
    match which { 0 => wide(r) * at[0], 1 | 4 => if r.below(3) == 0 && at[which] != 0.0 { at[which].abs() * r.range(0.01, 1.0) } else { wide(r) }, _ => wide(r) }
}
fn add0(t: &mut BTreeMap<String, usize>, k: String) { *t.entry(k).or_default() += 1; }
#[test]
#[ignore = "an instrument"]
fn members() {
    let g = |k: &str, d: u64| std::env::var(k).ok().map_or(d, |s| s.parse().unwrap());
    let (n, seed, kb, ka) = (g("AG_N", 1000), g("AG_SEED", 1), g("KB", 9) as usize, g("KA", 9) as usize);
    let mut t = BTreeMap::<String, usize>::new();
    let mut r = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9).wrapping_add(kb as u64 * 10 + ka as u64));
    let r = &mut r;
    let mut shown = 0; let mut opens = 0;
    let began = std::time::Instant::now(); let secs = g("AG_SECS", 1200);
    for i in 0..n {
        if began.elapsed().as_secs() > secs { println!("stopped at draw {i}"); break }
        let (kb, ka) = (if kb > 3 { r.below(4) } else { kb }, if ka > 3 { r.below(4) } else { ka });
        let mut pose = draw(r, kb, ka);
        let thin = std::env::var("THIN").is_ok();
        if thin { pose.at[3] = 0.0; pose.at[4] = 0.0; if r.below(2) == 0 { pose.at[1] = r.range(-3.0, 3.0); } }
        let which = if ka == 3 { [0, 2, 3, 5, 6, 7, 8][if kb == 0 || kb == 3 { 1 + r.below(6) } else { r.below(7) }] } else if ka == 0 { 1 + r.below(8) } else { r.below(9) };
        let mut h = width(r, which, &pose.at);
        let swap = r.below(2) == 0;
        let c = pose.at[which];
        let mut past = false;
        let mut frac = 0.0f64;
        if r.below(4) > 0 {
            // set the box's edge at the nearest turn of the answer, short of it or past it
            let f = |x: f64| read(x, which, &pose, swap).answer;
            let at = f(c);
            if thin && !at.as_ref().is_ok_and(|a| a.contains('x')) { continue }
            let side = sg(r);
            let (mut lo, mut hi) = (0.0, f64::NAN);
            let mut step = 1e-11 * (1.0 + c.abs());
            while step < 0.02 { let there = f(c + side * step); if there != at { hi = step; break } lo = step; step *= 2.0; }
            if hi.is_nan() { continue }
            for _ in 0..30 { let m = 0.5 * (lo + hi); if f(c + side * m) == at { lo = m } else { hi = m } }
            let mut d = [1e-3, 0.03, 0.3, 1.0][r.below(4)];
            past = r.below(2) == 0;
            if thin { past = false; d = [0.03, 0.3, 0.5, 0.7][r.below(4)]; let there = f(c + side * hi * 1.0001); let far = f(c + side * hi * 3.0); add0(&mut t, format!("turn to {}", match (&there, &far) { (Ok(_), _) => "another answer", (_, Ok(b)) if at.as_ref() != Ok(b) => "another answer past a refusal", _ => "a refusal" })); }
            h = if past { hi * (1.0 + d) } else { lo * (1.0 - d.min(0.9)) };
            if h <= 0.0 { continue }
            frac = h / hi;
        }
        let kind = format!("{}-{}", ["line", "circle", "ellipse", "copy"][ka], pose.name);
        let iv = |x: f64| Interval::from_f64(x);
        let bx = if std::env::var("AG_IV").is_ok() { read(Interval::from_bounds(c - h, c + h), which, &pose, swap) } else { over(c, h, |p| read(p, which, &pose, swap)) };
        let mut add = |k: String| *t.entry(k).or_default() += 1;
        if past { add(format!("{kind} box over a turn: {}", match (&bx.answer, bx.open) { (Err(_), _) => "refuses", (Ok(_), 0) => "SILENT", _ => "answers with open" })); }
        let Ok(said) = &bx.answer else { add(format!("{kind} box refuses")); continue };
        if bx.open > 0 { add(format!("{kind} box answers with open")); } else { add(format!("{kind} box answers silent")); }
        if thin { add(format!("{kind} edge at {:.1} of the way to a turn: {}", (frac * 10.0).round() / 10.0, if bx.open == 0 { "silent" } else { "open" })); }
        let f = |x: f64| read(x, which, &pose, swap);
        let mid = f(c);
        if bx.open == 0 && mid.answer.is_ok() && mid.record != bx.record { add(format!("{kind} SILENT PARTED")); if mid.answer == bx.answer { println!("RECORD {i} same answer, two records") } else { println!("PARTED {i} {kind} which {which} h {h:e} swap {swap}: box {said} mid {:?} {:?}", mid.answer, pose.at) } }
        // near a turn: just outside the box the answer is another
        let mut near = false;
        for d in [1e-3, 1e-2, 0.1, 0.3, 1.0] { for s in [-1.0, 1.0] { near |= f(c + s * h * (1.0 + d)).answer.as_ref() != Ok(said); } }
        if near && bx.open == 0 { add(format!("{kind} silent, a turn within a width")); }
        let mut xs: Vec<f64> = (0..=16).map(|j| c - h + 2.0 * h * j as f64 / 16.0).collect();
        xs.extend((0..6).map(|_| c + h * r.range(-1.0, 1.0)));
        for e in [1e-3, 1e-6] { xs.push(c - h * (1.0 - e)); xs.push(c + h * (1.0 - e)); }
        for x in xs {
            if x < c - h || x > c + h { continue }
            let m = f(x);
            let sil = if bx.open == 0 { "SILENT" } else { "open" };
            match &m.answer {
                Err(_) => add(format!("{kind} {sil} box, member refuses")),
                Ok(a) if a == said => add(format!("{kind} {sil} box, member agrees")),
                Ok(a) => { add(format!("{kind} {sil} box, MEMBER DIFFERS")); if m.census != bx.census { add(format!("{kind} {sil} box, MEMBER DIFFERS on whether the interiors meet")); if bx.open > 0 && opens < 3 { opens += 1; println!("CENSUS {i} {kind} which {which} c {c:e} h {h:e} x {x:e} swap {swap}: box {said} member {a} open {:?} at {:?} other {:?}", { let mut o = bx.opens.clone(); o.sort(); o.dedup(); o }, pose.at, if kb == 3 { "spline".into() } else { format!("{:?}", pose.other) }); } } if bx.open == 0 && shown < 12 { shown += 1; println!("DIFFERS {i} {kind} which {which} c {c:e} h {h:e} x {x:e} swap {swap}: box {said} member {a} ratio {} at {:?} other {:?}", pose.ratio, pose.at, if kb == 3 { "spline".into() } else { format!("{:?}", pose.other) }); } }
            }
        }
    }
    for (k, v) in t { println!("{v:8} {k}"); }
}

#[test]
#[ignore = "an instrument"]
fn wild_members() {
    let g = |k: &str, d: u64| std::env::var(k).ok().map_or(d, |s| s.parse().unwrap());
    let (n, seed, kind, secs) = (g("AG_N", 100_000), g("AG_SEED", 1), g("WILD", 3), g("AG_SECS", 100));
    let mut r = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9));
    let r = &mut r;
    let began = std::time::Instant::now();
    let mut t = BTreeMap::<String, usize>::new();
    for i in 0..n {
        if began.elapsed().as_secs() > secs { break }
        let (kb, ka) = (r.below(4), r.below(4));
        let mut pose = draw(r, kb, ka);
        if r.below(2) == 0 && ka != 3 { pose.at[3] = 0.0; pose.at[4] = 0.0; }
        let (swap, which) = (r.below(2) == 0, 2);
        let own = read(pose.at[which], which, &pose, swap);
        let Ok(said) = &own.answer else { continue };
        if own.open > 0 { continue }
        let pair = format!("{}-{}", ["line", "circle", "ellipse", "copy"][ka], pose.name);
        for d in 0..4_u64 {
            let sd = (i * 16 + d + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let run = || read(pose.at[which], which, &pose, swap);
            let polished = || if kind & 1 != 0 { crate::curve_pair::polish::wild::during(sd, run) } else { run() };
            let got = if kind & 2 != 0 { geom::curves::on_carrier::wild_feet::during(sd, polished) } else { polished() };
            let what = match (&got.answer, got.open) {
                (Err(_), _) => "refuses",
                (Ok(_), 1..) => "open",
                (Ok(a), 0) if a == said => "same",
                (Ok(a), _) => { println!("W {i} {d} {pair} swap {swap}: {a} against {said} at {:?} other {:?} ratio {}", pose.at, pose.other, pose.ratio); "OTHER MEETINGS" }
            };
            *t.entry(format!("{pair} {what}")).or_default() += 1;
        }
    }
    for (k, v) in t { println!("{v:8} {k}"); }
}
