//! Review probe: the search before the change beside the one after it.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code, unused)]
use super::*;
use crate::Curve3;
use core::cell::Cell;
use geom_core::SpanLocate as _;
use geom_core::{Interval, Size, UnitVec3};

use super::p7_old::{old_proved, MODE};

/// `search`'s own loop, to its last iterate.
pub(super) fn iterate<V: Decide<Value = V>>(reads: &Reads<'_, V>, q: Point3<V>, seed: f64, hold: Option<(f64, f64)>) -> f64 {
    let jet = reads.jet;
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let read = |t: f64| { let (c, d1, _) = jet(t); let off = q - c; (mid(d1.dot(off)), mid(d1.dot(d1)), mid(off.norm())) };
    let mut t = clamp(seed);
    let (mut g, mut speed2, mut gap) = read(t);
    for _ in 0..SEARCH_STEPS {
        let mut step = g / speed2;
        let mut taken = None;
        for _ in 0..STEP_HALVINGS {
            let next = clamp(t + step);
            if !next.is_finite() || next == t { break; }
            let (g1, s1, gap1) = read(next);
            if gap1.partial_cmp(&gap).is_some_and(|o| o.is_le()) { taken = Some((next, g1, s1, gap1)); break; }
            step *= 0.5;
        }
        let Some(next) = taken else { break };
        (t, g, speed2, gap) = next;
    }
    t
}

pub(super) struct Both { pub t: f64, pub old: FootSearch, pub new: FootSearch, pub ro: usize, pub rn: usize, pub vo: usize, pub vn: usize, pub eo: usize, pub en: usize, pub first: usize, pub gaps: (f64, f64) }

pub(super) fn both<V: Decide<Value = V>>(c: &Curve3<V>, q: Point3<V>, seed: f64, hold: Option<(f64, f64)>) -> Both {
    with_reads(c, |reads| {
        let n = Cell::new(0usize);
        let jet = |s: f64| { n.set(n.get() + 1); (reads.jet)(s) };
        let r = Reads { jet: &jet, ..*reads };
        let t = iterate(&r, q, seed, hold);
        n.set(0);
        let (old, lo) = detached(|| old_proved(&r, q, t, hold));
        let ro = n.replace(0);
        let (new, ln) = detached(|| proved_new(&r, q, t, hold));
        let rn = n.replace(0);
        let first = first_widening(foot_equation(q, (r.jet)(t)), t);
        let gap = |f: &FootSearch| match f { FootSearch::Root(x) => mid((q - (r.jet)(x.candidate()).0).norm()), _ => f64::NAN };
        let gaps = (gap(&old), gap(&new));
        Both { gaps, t, old, new, ro, rn, vo: lo.recorded().verdicts.len(), vn: ln.recorded().verdicts.len(),
            eo: lo.recorded().escalations.len(), en: ln.recorded().escalations.len(), first }
    })
}

#[derive(Default, Debug)]
pub(super) struct Tally { n: usize, root: usize, same: usize, refuse_now: usize, root_now: usize, other_kind: usize, wider: usize, narrower: usize, other_foot: usize, tries_old: usize, tries_new: usize, more_work: usize, worst: isize, unproved: usize, end: usize, farthest: usize, esc_differs: usize }

impl Tally {
    pub(super) fn add(&mut self, b: &Both, what: &dyn Fn() -> String, shown: &mut usize) {
        self.n += 1;
        self.tries_old += b.ro; self.tries_new += b.rn;
        let extra = b.rn as isize - b.ro as isize;
        if extra > 0 { self.more_work += 1; }
        if extra > self.worst { self.worst = extra; }
        if b.eo != b.en { self.esc_differs += 1; }
        match b.old { FootSearch::Root(_) => self.root += 1, FootSearch::End(_) => self.end += 1, FootSearch::Unproved{..} => self.unproved += 1, FootSearch::Farthest{..} => self.farthest += 1 }
        if format!("{:?}", b.old) == format!("{:?}", b.new) { self.same += 1; return; }
        let class = match (b.old, b.new) {
            (FootSearch::Root(o), FootSearch::Root(n)) => {
                let ((a, z), (c, d)) = (o.bracket(), n.bracket());
                if z < c || d < a { self.other_foot += 1; "OTHER FOOT" }
                else if d - c > z - a { self.wider += 1; "wider" }
                else { self.narrower += 1; "narrower" }
            }
            (FootSearch::Root(_), _) => { self.refuse_now += 1; "REFUSES" }
            (_, FootSearch::Root(_)) => { self.root_now += 1; "finds" }
            _ => { self.other_kind += 1; "kind" }
        };
        if *shown > 0 { *shown -= 1; println!("  {class}: {} gaps={:?} t={:e} first={}\n     old {:?}\n     new {:?}", what(), b.gaps, b.t, b.first, b.old, b.new); }
    }
}

type Rng = test_utils::fuzz::Rng;
fn u(r: &mut Rng, a: f64, b: f64) -> f64 { r.range(a, b) }
fn logu(r: &mut Rng, a: f64, b: f64) -> f64 { 10f64.powf(u(r, a, b)) }
fn pick(r: &mut Rng, n: usize) -> usize { (u(r, 0.0, n as f64) as usize).min(n - 1) }

pub(super) fn nurbs(points: Vec<Point3<f64>>, w: Vec<f64>, p: usize, span: f64) -> Curve3<f64> {
    let n = points.len();
    let mut k = vec![0.0; p];
    k.extend((0..=n - p).map(|i| i as f64 * span));
    k.extend(vec![(n - p) as f64 * span; p]);
    Curve3::Nurbs(std::sync::Arc::new(crate::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(k, p).unwrap(), points, w).unwrap()))
}

fn carrier(r: &mut Rng, kind: usize) -> Curve3<f64> {
    let o = Point3::new(u(r, -3.0, 3.0), u(r, -3.0, 3.0), 0.0);
    match kind {
        0 => Curve3::Line(crate::Line { origin: o, dir: crate::stated_direction(Vec3::unit_x()) }),
        1 => Curve3::circle(o, Vec3::unit_z(), Size::fixture(logu(r, -3.0, 3.0)), Vec3::unit_x()),
        2 => { let a = logu(r, -2.0, 2.0); let b = a * logu(r, -4.0, 0.0);
            Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(a), Size::fixture(b), Vec3::unit_x()).unwrap() }
        3 => { // high degree, short
            let p = 3 + pick(r, 7); let n = p + 1 + pick(r, 6);
            let pts = (0..n).map(|i| Point3::new(i as f64 * 0.5 + u(r, -0.4, 0.4), u(r, -1.0, 1.0), u(r, -0.2, 0.2))).collect();
            let w = (0..n).map(|_| logu(r, -0.5, 0.5)).collect(); let s = logu(r, -1.0, 1.0); nurbs(pts, w, p, s) }
        4 => { // near a cusp
            let e = logu(r, -6.0, -0.5);
            let pts = vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0 + e, 1.0, 0.0), Point3::new(-e, 1.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
            let s = logu(r, -1.0, 2.0); nurbs(pts, vec![1.0; 4], 3, s) }
        _ => { // many spans, a long wave, or tight bends
            let n = 20 + pick(r, 60); let amp = logu(r, -1.0, 0.7); let per = u(r, 2.0, 9.0);
            let pts = (0..n).map(|i| Point3::new(i as f64 * 0.3, amp * (core::f64::consts::TAU * i as f64 / per).sin(), 0.0)).collect();
            nurbs(pts, vec![1.0; n], 3, 1.0) }
    }
}
pub(super) const KINDS: [&str; 6] = ["line", "circle", "ellipse", "nurbs deg3-9", "near cusp", "many spans"];

fn place(r: &mut Rng, c: &Curve3<f64>) -> f64 {
    let (lo, hi) = match c { Curve3::Line(_) => (-5.0, 5.0), Curve3::Circle(_) | Curve3::Ellipse(_) => (0.0, core::f64::consts::TAU), _ => c.domain() };
    u(r, lo, hi)
}

/// A point by its place kind, its stated foot `s`.
fn point(r: &mut Rng, c: &Curve3<f64>, s: f64, how: usize) -> Point3<f64> {
    let (p, d1, d2) = c.jet_at(s);
    let tan = d1 * (1.0 / d1.norm());
    let bend = d2 - tan * d2.dot(tan);
    let k = bend.norm() / d1.dot(d1);
    let nrm = if bend.norm() > 1e-12 { bend * (1.0 / bend.norm()) } else { Vec3::unit_z().cross(tan) };
    match how {
        0 => p,
        1 => p + nrm * u(r, -0.5, 0.5),
        2 if k > 1e-9 => p + nrm * ((1.0 / k) * (1.0 - logu(r, -13.0, -0.5))),
        3 if k > 1e-9 => p + nrm * ((1.0 / k) * (1.0 + logu(r, -13.0, -0.5))),
        4 => p + nrm * logu(r, 1.0, 5.0),
        5 if k > 1e-9 => p + nrm * (1.0 / k),
        _ => p + Vec3::new(u(r, -1.0, 1.0), u(r, -1.0, 1.0), u(r, -1.0, 1.0)),
    }
}
pub(super) const HOW: [&str; 7] = ["on", "near", "inside centre", "past centre", "far", "at centre", "generic"];

fn moved(c: &Curve3<f64>, h: f64) -> Option<Curve3<Interval>> {
    let b = |x: f64| Interval::from_bounds(x - h, x + h);
    let e = Interval::from_f64;
    let base: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    Some(match base {
        Curve3::Nurbs(n) => Curve3::Nurbs(std::sync::Arc::new(n.map_points(|p| p + Vec3::new(b(0.0), b(0.0), e(0.0))))),
        Curve3::Line(l) => Curve3::Line(crate::Line { origin: l.origin + Vec3::new(b(0.0), b(0.0), e(0.0)), dir: l.dir }),
        _ => return None,
    })
}

#[test]
fn p7_population() {
    let per: usize = std::env::var("P7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(300);
    let mut shown: usize = std::env::var("P7_SHOW").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let mut all = Tally::default();
    for kind in 0..6 {
        for how in 0..7 {
            if std::env::var("P7_ONLY").is_ok_and(|o| o != format!("{kind}{how}")) { continue; }
            let mut tally = Tally::default();
            let mut r = Rng::from_seed(0x7000 + (kind * 10 + how) as u64);
            for _ in 0..per {
                let c = carrier(&mut r, kind);
                let s = place(&mut r, &c);
                let q = point(&mut r, &c, s, how);
                if !(q.x.is_finite() && q.y.is_finite()) { continue; }
                let (hq, hc) = match pick(&mut r, 4) { 0 => (0.0, 0.0), 1 => (logu(&mut r, -14.0, -1.0), 0.0), 2 => (0.0, logu(&mut r, -14.0, -1.0)), _ => (logu(&mut r, -14.0, -1.0), logu(&mut r, -14.0, -1.0)) };
                let b = |x: f64| Interval::from_bounds(x - hq, x + hq);
                let qi = Point3::new(b(q.x), b(q.y), Interval::from_f64(q.z));
                let ci = if hc > 0.0 { moved(&c, hc) } else { None }.unwrap_or_else(|| c.fixture_at(geom_core::lift::Embed));
                let dom = match &c { Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) => (s - 3.0, s + 3.0), _ => c.domain() };
                let hold = match pick(&mut r, 6) {
                    0 => None, 1 => Some(dom),
                    2 => Some((s, dom.1)), 3 => Some((dom.0, s)),
                    4 => Some((s - logu(&mut r, -13.0, -1.0), dom.1)),
                    _ => Some((dom.0, s + logu(&mut r, -13.0, -1.0))),
                };
                let hold = match (&c, hold) { (Curve3::Nurbs(_), None) => Some(dom), (_, Some((a, z))) => Some((a.max(dom.0), z.min(dom.1))), (_, h) => h };
                let seed = s + if pick(&mut r, 2) == 0 { logu(&mut r, -8.0, -1.0) } else { 0.0 };
                let got = both(&ci, qi, seed, hold);
                let what = || format!("{} / {} s={s:e} q={q:?} hq={hq:e} hc={hc:e} hold={hold:?} seed={seed:?}{}", KINDS[kind], HOW[how], if kind == 4 { format!(" {c:?}") } else { String::new() });
                tally.add(&got, &what, &mut shown);
                let mut none = 0; all.add(&got, &what, &mut none);
            }
            println!("{:12} {:13} {tally:?}", KINDS[kind], HOW[how]);
        }
    }
    println!("ALL {all:?}");
}

/// A wave whose parameter starts at `from`: `n` unit spans, `per` of them a wave.
pub(super) fn wave(from: f64, n: usize, amp: f64, per: f64) -> Curve3<f64> {
    let pts: Vec<_> = (0..n).map(|i| Point3::new(i as f64 * 0.3, amp * (core::f64::consts::TAU * i as f64 / per).sin(), 0.0)).collect();
    let mut k = vec![from; 3];
    k.extend((0..=n - 3).map(|i| from + i as f64));
    k.extend(vec![from + (n - 3) as f64; 3]);
    Curve3::Nurbs(std::sync::Arc::new(crate::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(k, 3).unwrap(), pts, vec![1.0; n]).unwrap()))
}

/// Long waves, the point about a centre of curvature or anywhere near.
#[test]
fn p7_waves() {
    let per: usize = std::env::var("P7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(300);
    let mut shown: usize = std::env::var("P7_SHOW").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    for from in [0.0, 100.0, 1000.0] {
        for how in [1, 2, 3, 5] {
            let mut tally = Tally::default();
            let mut r = Rng::from_seed(0x9000 + (from as u64) + how as u64);
            for _ in 0..per {
                let (n, amp, w) = (12 + pick(&mut r, 90), logu(&mut r, -1.5, 0.3), u(&mut r, 3.0, 9.0));
                let c = wave(from, n, amp, w);
                let s = place(&mut r, &c);
                let q = point(&mut r, &c, s, how);
                let hq = if pick(&mut r, 3) == 0 { 0.0 } else { logu(&mut r, -12.0, -2.0) };
                let b = |x: f64| Interval::from_bounds(x - hq, x + hq);
                let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
                let seed = s + if pick(&mut r, 2) == 0 { logu(&mut r, -6.0, -0.3) } else { 0.0 };
                let got = both(&ci, Point3::new(b(q.x), b(q.y), Interval::from_f64(0.0)), seed, Some(c.domain()));
                let what = || format!("wave({from:?}, {n}, {amp:?}, {w:?}) {} s={s:?} seed={seed:?} q=({:?}, {:?}) hq={hq:?}", HOW[how], q.x, q.y);
                tally.add(&got, &what, &mut shown);
            }
            println!("wave from {from} {:13} {tally:?}", HOW[how]);
        }
    }
}

/// A cubic through a zigzag, with a knot of multiplicity `m` at every vertex:
/// 3 is a corner, 2 a crease, and `r` the bend's size at 1.
pub(super) fn zigzag(from: f64, bends: usize, rise: f64, m: usize, r: f64) -> Curve3<f64> {
    let vertex = |i: usize| Point3::new(i as f64, if i % 2 == 1 { rise } else { 0.0 }, 0.0);
    let mut pts = vec![vertex(0)];
    let mut k = vec![from; 3];
    k.push(from);
    let lerp = |a: Point3<f64>, b: Point3<f64>, x: f64| a + (b - a) * x;
    for i in 0..bends {
        let (a, b) = (vertex(i), vertex(i + 1));
        let near = if m == 3 { 1.0 / 3.0 } else { r };
        pts.push(lerp(a, b, near));
        pts.push(lerp(a, b, 1.0 - near));
        if m == 3 || i + 1 == bends { pts.push(b); }
        k.extend(vec![from + (i + 1) as f64; if i + 1 == bends { 4 } else { m }]);
    }
    Curve3::Nurbs(std::sync::Arc::new(crate::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(k, 3).unwrap(), pts.clone(), vec![1.0; pts.len()]).unwrap()))
}

/// The point outside a corner or a tight bend: its foot is the bend.
#[test]
fn p7_corners() {
    let per: usize = std::env::var("P7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(200);
    let mut shown: usize = std::env::var("P7_SHOW").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    for (m, size) in [(3, 0.0), (2, 0.3), (2, 1e-2), (2, 1e-4)] {
        for bends in [2, 10, 60, 200] {
            let mut tally = Tally::default();
            let mut r = Rng::from_seed(0xa000 + bends as u64 + m as u64);
            for _ in 0..per {
                let rise = u(&mut r, 0.2, 2.0);
                let c = zigzag(0.0, bends, rise, m, size);
                let at = 1 + pick(&mut r, bends - 1);
                let p = c.eval(at as f64);
                let up = if at % 2 == 1 { 1.0 } else { -1.0 };
                let q = Point3::new(p.x + u(&mut r, -0.05, 0.05), p.y + up * logu(&mut r, -3.0, 0.5), 0.0);
                let hq = if pick(&mut r, 2) == 0 { 0.0 } else { logu(&mut r, -12.0, -3.0) };
                let b = |x: f64| Interval::from_bounds(x - hq, x + hq);
                let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
                let seed = at as f64 + match pick(&mut r, 3) { 0 => 0.0, 1 => logu(&mut r, -6.0, -0.5), _ => -logu(&mut r, -6.0, -0.5) };
                let got = both(&ci, Point3::new(b(q.x), b(q.y), Interval::from_f64(0.0)), seed, Some(c.domain()));
                let what = || format!("zigzag(0.0, {bends}, {rise:?}, {m}, {size:?}) seed={seed:?} q=({:?}, {:?}) hq={hq:?} reads {} -> {}", q.x, q.y, got.ro, got.rn);
                tally.add(&got, &what, &mut shown);
            }
            println!("mult {m} size {size:e} bends {bends:3} {tally:?}");
        }
    }
}

/// Both searches at a symbolic scalar, the point and the carrier moving.
#[test]
fn p7_symbolic() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Real, Sym, SymBudget};
    type Boxed = Sym<Interval>;
    let per: usize = std::env::var("P7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(20);
    let mut shown: usize = std::env::var("P7_SHOW").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    let budget = SymBudget { max_terms: 256, max_degree: 16 };
    let (mut t_old, mut t_new) = (0.0, 0.0);
    for kind in 0..6 {
        let mut tally = Tally::default();
        let mut r = Rng::from_seed(0xb000 + kind as u64);
        for _ in 0..per {
            let how = pick(&mut r, 7);
            let c = if kind == 5 { zigzag(0.0, 10, 1.0, 3, 0.0) } else { carrier(&mut r, kind) };
            let s = place(&mut r, &c);
            let q = point(&mut r, &c, s, how);
            let half = logu(&mut r, -12.0, -1.0);
            let way = pick(&mut r, 3);
            let hold = match pick(&mut r, 3) { 0 => Some((s - 2.0, s)), 1 => Some((s, s + 2.0)), _ => None };
            let hold = match &c { Curve3::Nurbs(_) => { let d = c.domain(); Some(hold.map_or(d, |(a, b)| (a.max(d.0), b.min(d.1)))) } _ => hold };
            let mut got = Vec::new();
            for old in [true, false] {
                let clock = std::time::Instant::now();
                let out = with_session(budget, || {
                    let x = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("p7")), Interval::from_bounds(0.5 - half, 0.5 + half), 0.5 - half, 0.5 + half) - Boxed::from_f64(0.5);
                    let f = Boxed::from_f64;
                    let by = Vec3::new(x, x * x, f(0.0));
                    let zero = Vec3::new(f(0.0), f(0.0), f(0.0));
                    let at = |p: Point3<f64>| Point3::new(f(p.x), f(p.y), f(p.z)) + if way == 0 { zero } else { by };
                    let (ex, ez) = (Vec3::new(f(1.0), f(0.0), f(0.0)), Vec3::new(f(0.0), f(0.0), f(1.0)));
                    let grow = if way == 2 { x } else { f(0.0) };
                    let sized = |r: f64| Size::new(f(r) + f(r) * grow).unwrap();
                    let ci: Curve3<Boxed> = match &c {
                        Curve3::Nurbs(_) => { let Curve3::Nurbs(n) = c.fixture_at::<Boxed>(geom_core::lift::Embed) else { unreachable!() };
                            Curve3::Nurbs(std::sync::Arc::new(n.map_points(|p| p + if way == 0 { zero } else { by }))) }
                        Curve3::Line(l) => Curve3::Line(crate::Line { origin: at(l.origin), dir: geom_core::UnitVec3::exact_x() }),
                        Curve3::Circle(k) => { let o = c.eval(0.0); let p = c.eval(core::f64::consts::PI); Curve3::circle(at(o + (p - o) * 0.5), ez, sized((p - o).norm() * 0.5), ex) }
                        _ => { let o = c.eval(0.0); let p = c.eval(core::f64::consts::PI); let m = o + (p - o) * 0.5; let b = (c.eval(core::f64::consts::FRAC_PI_2) - m).norm();
                            Curve3::ellipse(at(m), ez, sized((p - o).norm() * 0.5), sized(b), ex).unwrap() }
                    };
                    let mut qs = Point3::new(f(q.x), f(q.y), f(q.z));
                    if way != 1 { qs = qs + by; }
                    with_reads(&ci, |reads| {
                        let t = iterate(reads, qs, s, hold);
                        let (found, log) = detached(|| if old { old_proved(reads, qs, t, hold) } else { proved_new(reads, qs, t, hold) });
                        (t, found, log.recorded().verdicts.len(), log.recorded().escalations.len())
                    })
                }).0;
                let took = clock.elapsed().as_secs_f64();
                if old { t_old += took } else { t_new += took }
                got.push(out);
            }
            let (o, n) = (got[0], got[1]);
            let b = Both { t: o.0, old: o.1, new: n.1, ro: 0, rn: 0, vo: o.2, vn: n.2, eo: o.3, en: n.3, first: 0, gaps: (f64::NAN, f64::NAN) };
            tally.add(&b, &|| format!("sym {} {} s={s:e} q={q:?} half={half:e} way={way} hold={hold:?}", KINDS[kind], HOW[how]), &mut shown);
        }
        println!("sym {:12} {tally:?}", KINDS[kind]);
    }
    println!("old {t_old:.1} s, new {t_new:.1} s");
}

/// What the callers of the search make of a difference: the foot as the
/// answer, as a place, held, and the point on the carrier, by either search.
#[test]
fn p7_callers() {
    let per: usize = std::env::var("P7_N").ok().and_then(|x| x.parse().ok()).unwrap_or(200);
    let mut shown: usize = std::env::var("P7_SHOW").ok().and_then(|x| x.parse().ok()).unwrap_or(12);
    for eps in [1e-6, 1e-9, 1.37e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let mut differ = [0usize; 5];
        let mut wrong = 0;
        let mut logs = 0;
        let mut r = Rng::from_seed(0xc000);
        let (mut drawn, mut n) = (0usize, 0usize);
        while n < per && drawn < 400 * per {
            drawn += 1;
            let kind = 1 + pick(&mut r, 4);
            let how = [2, 3, 5][pick(&mut r, 3)];
            let (c, s) = match kind {
                0 => { let b = [60, 200][pick(&mut r, 2)]; let c = zigzag(0.0, b, u(&mut r, 0.2, 2.0), 3, 0.0); let s = (1 + pick(&mut r, b - 1)) as f64; (c, s) }
                1 => { let c = carrier(&mut r, 4); let s = place(&mut r, &c); (c, s) }
                2 => { let c = carrier(&mut r, 2); let s = place(&mut r, &c); (c, s) }
                3 => { let c = wave([100.0, 1000.0][pick(&mut r, 2)], 12 + pick(&mut r, 90), logu(&mut r, -1.5, 0.3), u(&mut r, 3.0, 9.0)); let s = place(&mut r, &c); (c, s) }
                _ => { let c = carrier(&mut r, 5); let s = place(&mut r, &c); (c, s) }
            };
            let q = if kind == 0 { let p = c.eval(s); let up = if s as usize % 2 == 1 { 1.0 } else { -1.0 }; Point3::new(p.x, p.y + up * logu(&mut r, -3.0, 0.7), 0.0) } else { point(&mut r, &c, s, how) };
            let hq = if pick(&mut r, 2) == 0 { 0.0 } else { logu(&mut r, -13.0, -4.0) };
            let b = |x: f64| Interval::from_bounds(x - hq, x + hq);
            let qi = Point3::new(b(q.x), b(q.y), Interval::from_f64(q.z));
            let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
            let near = Interval::from_f64(s + if pick(&mut r, 2) == 0 { 0.0 } else { logu(&mut r, -8.0, -1.0) });
            let dom = if matches!(c, Curve3::Nurbs(_)) { Some(ci.domain()) } else { None };
            let part = { let e = Interval::from_f64; let (l, h) = if matches!(c, Curve3::Nurbs(_)) { c.domain() } else { (s - 2.0, s + 2.0) }; (e(l.max(s - 0.7)), e(h.min(s + 0.9))) };
            let pre = both(&ci, qi, near.middle().unwrap(), if matches!(c, Curve3::Nurbs(_)) { Some(c.domain()) } else { None });
            if format!("{:?}", pre.old) == format!("{:?}", pre.new) || !matches!(pre.old, FootSearch::Root(_)) { continue; }
            n += 1;
            let mut got = Vec::new();
            for m in [1u8, 0] {
                MODE.with(|x| x.set(m));
                let run = |w: &dyn Fn() -> String| { let (s, l) = detached(w); let l = l.recorded(); (s, format!("{:?} | {:?}", l.verdicts, l.escalations)) };
                got.push([
                    run(&|| format!("{:?}", ci.settle_foot(qi, near, dom, band, geom_core::tolerance::SESSION_BOX_EXTENT))),
                    run(&|| format!("{:?}", ci.seek_foot(qi, near, dom, band, geom_core::tolerance::SESSION_BOX_EXTENT))),
                    run(&|| { let f = ci.foot(qi, near, band); format!("{:?} {:?}", f.seed(), f.gap()) }),
                    run(&|| { let f = ci.foot_within(qi, part, near, band); format!("{:?} {:?}", f.seed(), f.gap()) }),
                    run(&|| format!("{:?}", ci.on_carrier(qi, near, band))),
                ]);
            }
            MODE.with(|x| x.set(0));
            for k in 0..5 {
                let ((a, la), (z, lz)) = (&got[0][k], &got[1][k]);
                if a != z {
                    differ[k] += 1;
                    let turned = (a.starts_with("Ok") && z.starts_with("Ok")) || k == 2 || k == 3;
                    if k == 4 && a.starts_with("Ok") && z.starts_with("Ok") { wrong += 1; }
                    if shown > 0 { shown -= 1; println!("  {} eps={eps:e} kind={kind} s={s:?} near={near:?} q={q:?} hq={hq:?}{}
     old {a:.330}
     new {z:.330}", ["settle", "seek", "foot", "within", "on"][k], if turned { " BOTH" } else { "" }); }
                } else if la != lz { logs += 1; if shown > 0 { shown -= 1; println!("  LOG {k} old {la:.300}
     new {lz:.300}"); } }
            }
        }
        println!("eps {eps:e}: of {n} where the searches differ, in {drawn} drawn: settle {} seek {} foot {} foot_within {} on_carrier {}; on both answered and apart {wrong}; same answer, another log {logs}", differ[0], differ[1], differ[2], differ[3], differ[4]);
    }
}

/// At the inexact scalars nothing here runs.
#[test]
fn p7_f64_and_duals_do_not_run_it() {
    use geom_core::{Dual64, lift::Lift};
    let c = zigzag(0.0, 10, 1.0, 3, 0.0);
    fn at<V: StoresFoot + Decide>(c: &Curve3<f64>) -> usize {
        let v = |x: f64| <geom_core::lift::Embed as Lift<f64, V>>::of(&geom_core::lift::Embed, x);
        let cv: Curve3<V> = c.fixture_at(geom_core::lift::Embed);
        let before = super::p7_old::CALLS.with(Cell::get);
        let _ = cv.settle_foot(Point3::new(v(1.0), v(1.5), v(0.0)), v(1.01), None, Band::new(1e-9, 1e-8).unwrap(), 1e3);
        super::p7_old::CALLS.with(Cell::get) - before
    }
    println!("f64 {} Dual64 {} Interval {}", at::<f64>(&c), at::<Dual64>(&c), at::<Interval>(&c));
    #[cfg(feature = "probe")]
    println!("Probe {}", at::<geom_core::k_stats::Probe>(&c));
}

/// One corner of a long zigzag, the point a box of no width outside it.
#[test]
fn p7_pinned_corner() {
    let c = zigzag(0.0, 60, 1.875, 3, 0.0);
    let q = Point3::new(45.0, 3.875, 0.0);
    let band = Band::new(1e-9, 1e-8).unwrap();
    let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
    let e = Interval::from_f64;
    let qi = Point3::new(e(q.x), e(q.y), e(q.z));
    println!("f64 {:?}", c.settle_foot(q, 45.0, Some(c.domain()), band, 1e3));
    for m in [1u8, 0] {
        MODE.with(|x| x.set(m));
        println!("Interval {} {:?}", ["new", "old"][m as usize], ci.settle_foot(qi, e(45.0), Some(ci.domain()), band, 1e3));
    }
    for (bends, at) in [(60, 45.0), (10, 5.0)] {
        let c = zigzag(0.0, bends, 1.875, 3, 0.0);
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let b = both(&ci, Point3::new(e(at), e(2.875), e(0.0)), at, Some(c.domain()));
        println!("bends {bends}: old {:?} new {:?} reads {} -> {}", b.old, b.new, b.ro, b.rn);
    }
}

/// Smooth carriers, a box of no width, by both searches and at `f64`.
#[test]
fn p7_pinned_smooth() {
    let e = Interval::from_f64;
    let w = 0.10421207796803905;
    let x = 0.0032276071656778;
    let cusp = nurbs(vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0 + x, 1.0, 0.0), Point3::new(-x, 1.0, 0.0), Point3::new(1.0, 0.0, 0.0)], vec![1.0; 4], 3, w);
    let w2 = wave(1000.0, 64, 1.1486814195116033, 5.860631286853649);
    let w1 = wave(100.0, 90, 1.0381189762611707, 3.83691446132509);
    let band = Band::new(1e-9, 1e-8).unwrap();
    for (what, c, q, seed, hq) in [
        ("cusp", cusp, (-0.2418702652818167, 0.912919850893769), 0.0307192456092423, 0.0),
        ("wave from 1000", w2, (1.1766298867125333, 0.2323313343703698), 1000.3680849412297, 2.799491622604208e-9),
        ("wave from 100", w1, (20.344460263730646, -0.5136319659643522), 167.2664494803089, 0.0005948343796350081),
    ] {
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let b = |v: f64| Interval::from_bounds(v - hq, v + hq);
        let qi = Point3::new(b(q.0), b(q.1), e(0.0));
        let qf = Point3::new(q.0, q.1, 0.0);
        println!("{what} f64 settle {:?}", c.settle_foot(qf, seed, Some(c.domain()), band, 1e3));
        for m in [1u8, 0] {
            MODE.with(|x| x.set(m));
            let f = ci.foot(qi, e(seed), band);
            println!("{what} {}: settle {:?}\n    seek {:?}\n    foot seed {:?} gap {:?} {:?}", ["new", "old"][m as usize],
                ci.settle_foot(qi, e(seed), Some(ci.domain()), band, 1e3), ci.seek_foot(qi, e(seed), Some(ci.domain()), band, 1e3), f.seed(), f.gap(), f);
        }
    }
}

/// Of the smooth cases where the searches part, what `f64` answers.
#[test]
fn p7_lanes() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let mut r = Rng::from_seed(0xd000);
    let (mut n, mut drawn) = (0, 0);
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let word = |f: &Result<Settled<f64>, FootUnsettled>, o: f64| match f { Ok(Settled::Admitted { t, .. }) => if (t - o).abs() < 1e-6 { "the old one's" } else { "another" }, Ok(_) => "an end", Err(_) => "none" };
    while n < 60 && drawn < 40000 {
        drawn += 1;
        let kind = [2, 3, 4, 5][pick(&mut r, 4)];
        let c = carrier(&mut r, kind);
        let s = place(&mut r, &c);
        let how = [2, 3, 5][pick(&mut r, 3)];
        let q = point(&mut r, &c, s, how);
        let e = Interval::from_f64;
        let ci: Curve3<Interval> = c.fixture_at(geom_core::lift::Embed);
        let qi = Point3::new(e(q.x), e(q.y), e(q.z));
        let near = s + if pick(&mut r, 2) == 0 { 0.0 } else { logu(&mut r, -8.0, -1.0) };
        let hold = if matches!(c, Curve3::Nurbs(_)) { Some(c.domain()) } else { None };
        let run = |m: u8| { MODE.with(|x| x.set(m)); detached(|| ci.settle_foot(qi, e(near), hold.map(|(a, b)| (e(a), e(b))), band, 1e3)) };
        let ((old, lo), (new, ln)) = (run(1), run(0));
        let (Ok(Settled::Admitted { t: to, .. }), false) = (old, format!("{old:?}") == format!("{new:?}")) else { continue };
        n += 1;
        let to = mid(to);
        let is = match new { Ok(Settled::Admitted { t, .. }) => if (mid(t) - to).abs() < 1e-6 { "the old one's, looser" } else { "another" }, Ok(_) => "an end", Err(_) => "none" };
        let same_log = format!("{:?}", lo.recorded()) == format!("{:?}", ln.recorded());
        let at = c.settle_foot(q, near, hold, band, 1e3);
        *count.entry(format!("{}: new finds {is}, f64 finds {}, the two logs are {}", KINDS[kind], word(&at, to), if same_log { "one" } else { "two" })).or_default() += 1;
    }
    println!("{n} of {drawn} drawn, no box");
    for (k, v) in count { println!("  {v:3} {k}"); }
}
