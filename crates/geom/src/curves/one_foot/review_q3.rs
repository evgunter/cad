//! Review probe: the bracket search before PR 11952 beside the one after, over
//! populations drawn here. Not for merge.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use super::*;
use crate::Curve3;
use geom_core::Interval;
use geom_core::lift::Stated;

use super::before_q3::proved_before;

/// `search`'s own walk to its last iterate, verbatim.
fn iterate<V: Decide<Value = V>>(reads: &Reads<'_, V>, q: Point3<V>, seed: f64, hold: Option<(f64, f64)>) -> f64 {
    let clamp = |t: f64| hold.map_or(t, |(lo, hi)| t.clamp(lo, hi));
    let read = |t: f64| {
        let (c, d1, _) = (reads.jet)(t);
        let off = q - c;
        (mid(d1.dot(off)), mid(d1.dot(d1)), mid(off.norm()))
    };
    let mut t = clamp(seed);
    let (mut g, mut speed2, mut gap) = read(t);
    for _ in 0..SEARCH_STEPS {
        let mut step = g / speed2;
        let mut taken = None;
        for _ in 0..STEP_HALVINGS {
            let next = clamp(t + step);
            if !next.is_finite() || next == t {
                break;
            }
            let (g1, s1, gap1) = read(next);
            if gap1.partial_cmp(&gap).is_some_and(|o| o.is_le()) {
                taken = Some((next, g1, s1, gap1));
                break;
            }
            step *= 0.5;
        }
        let Some(next) = taken else { break };
        (t, g, speed2, gap) = next;
    }
    t
}

pub(super) struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn s(&mut self) -> f64 { 2.0 * self.u() - 1.0 }
    pub fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    pub fn log(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(a + (b - a) * self.u()) }
}

fn spline(r: &mut Rng) -> (String, Curve3<f64>) {
    let p = if tame() { 2 + r.n(3) } else { 2 + r.n(7) };
    let spans = 1 + r.n(6);
    let n = p + spans;
    let (base, scale) = match if tame() { 3 * r.n(2) } else { r.n(4) } { 0 => (0.0, 1.0), 1 => (0.0, 1e6), 2 => (1e6, 1.0), _ => (0.0, spans as f64) };
    let mut knots = vec![base; p + 1];
    for i in 1..spans { knots.push(base + scale * i as f64 / spans as f64); }
    knots.extend(vec![base + scale; p + 1]);
    let kind = r.n(4);
    let tight = r.log(if tame() { -1.5 } else { -4.0 }, 0.0);
    let pts: Vec<_> = (0..n).map(|i| {
        let x = i as f64;
        match kind {
            // a random net
            0 => Point3::new(r.s(), r.s(), 0.3 * r.s()),
            // a near-cusp: the middle doubles back
            1 => Point3::new(if i % 2 == 0 { 0.0 } else { 1.0 }, tight * x, 0.0),
            // a gentle graph with a tight bend
            2 => Point3::new(x, if i == n / 2 { 1.0 / tight.max(0.05) } else { 0.0 }, 0.0),
            // a wavy one
            _ => Point3::new(x, tight * (3.0 * x).sin(), 0.0),
        }
    }).collect();
    let rational = r.n(2) == 1;
    let w: Vec<_> = (0..n).map(|_| if rational { if tame() { r.log(-0.5, 0.5) } else { r.log(-1.5, 1.5) } } else { 1.0 }).collect();
    let c = crate::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(knots, p).unwrap(), pts, w).unwrap();
    (format!("spline p={p} spans={spans} base={base} scale={scale} kind={kind} tight={tight:e} rat={rational}"), Curve3::Nurbs(std::sync::Arc::new(c)))
}

fn carrier(r: &mut Rng) -> (String, Curve3<f64>) {
    use geom_core::Size;
    let o = Point3::new(r.s(), r.s(), 0.0);
    match r.n(8) {
        0 => ("line".into(), Curve3::Line(crate::Line { origin: o, dir: crate::stated_direction(Vec3::unit_x()) })),
        1 => { let a = r.log(-3.0, 3.0); (format!("circle {a:e}"), Curve3::circle(o, Vec3::unit_z(), Size::fixture(a), Vec3::unit_x())) }
        2 | 3 => {
            let a = r.log(-2.0, 2.0);
            let b = a * r.log(if tame() { -1.0 } else { -4.0 }, 0.0);
            (format!("ellipse {a:e} {b:e}"), Curve3::ellipse(o, Vec3::unit_z(), Size::fixture(a), Size::fixture(b), Vec3::unit_x()).unwrap())
        }
        _ => spline(r),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Diff { Same, SameNone, Wider, Narrower, OtherPlace, RootLost, RootToFarthest, RootFound, OtherNone }

pub(super) fn diff(new: &FootSearch, old: &FootSearch) -> Diff {
    use FootSearch::*;
    if new == old || matches!((new, old), (Root(n), Root(o)) if n.bracket == o.bracket && n.candidate == o.candidate && n.reach == o.reach) { return if matches!(new, Root(_)) { Diff::Same } else { Diff::SameNone } }
    match (new, old) {
        (Root(n), Root(o)) => {
            let ((a, b), (c, d)) = (n.bracket, o.bracket);
            // the new candidate outside the old bracket, or no overlap
            if b < c || d < a || n.candidate < c || n.candidate > d { Diff::OtherPlace }
            else if b - a > d - c { Diff::Wider } else { Diff::Narrower }
        }
        (Farthest { .. }, Root(_)) => Diff::RootToFarthest,
        (_, Root(_)) => Diff::RootLost,
        (Root(_), _) => Diff::RootFound,
        _ => Diff::OtherNone,
    }
}

/// Both searches from `t`: what each found, how many places each read.
pub(super) fn both<V: Decide<Value = V>>(c: &Curve3<V>, q: Point3<V>, t: f64, hold: Option<(f64, f64)>)
    -> (FootSearch, usize, FootSearch, usize) {
    with_reads(c, |reads| {
        let k = core::cell::Cell::new(0);
        let jet = |s: f64| { k.set(k.get() + 1); (reads.jet)(s) };
        let counted = Reads { jet: &jet, ..*reads };
        let new = proved(&counted, q, t, hold);
        let kn = k.replace(0);
        let old = proved_before(&counted, q, t, hold);
        (new, kn, old, k.get())
    })
}

/// Q3_TAME: shapes and points a person would draw.
fn tame() -> bool { env("Q3_TAME", 0) == 1 }

fn env(name: &str, or: u64) -> u64 { std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(or) }

#[test]
#[ignore = "review probe"]
fn q3_population_interval() {
    let show = env("Q3_SHOW", 4) as usize;
    let (n, seed) = (env("Q3_N", 20000), env("Q3_SEED", 1));
    let mut tally = std::collections::BTreeMap::<Diff, usize>::new();
    let mut by = std::collections::BTreeMap::<(Diff, String), usize>::new();
    let (mut rn, mut ro, mut worst) = (0usize, 0usize, (0i64, String::new()));
    let mut callers = std::collections::BTreeMap::<(Diff, usize, String), usize>::new();
    let mut shown = std::collections::BTreeMap::<Diff, usize>::new();
    for i in 0..n {
        let mut r = Rng(0x9E3779B97F4A7C15u64.wrapping_mul(i + 1).wrapping_add(seed.wrapping_mul(0xD1342543DE82EF95)) | 1);
        let (what, c) = carrier(&mut r);
        let (lo, hi) = match c.kind() { crate::CurveKind::Nurbs => c.domain(), _ => { let k = if tame() { 0.0 } else { [0.0, 0.0, 0.0, 1.0, 1000.0][r.n(5)] }; (std::f64::consts::TAU * k, std::f64::consts::TAU * (k + 1.0)) } };
        let t0 = match r.n(8) { 0 => lo, 1 => hi, 2 => (lo + hi) / 2.0, _ => lo + (hi - lo) * r.u() };
        let (p, d1, d2) = c.jet_at(t0);
        let s2 = d1.dot(d1);
        // the curvature vector and the centre of curvature
        let k = (d2 - d1 * (d2.dot(d1) / s2)) * (1.0 / s2);
        let k2 = k.dot(k);
        let near = r.n(6);
        let f = match r.n(6) { 0 => 1.0, 1 => 1.0 - r.log(-12.0, -1.0), 2 => 1.0 + r.log(-12.0, -1.0), 3 => 0.0, 4 => r.u(), _ => -r.log(-3.0, 2.0) };
        let q = if near == 0 || !(k2 > 1e-20) { let s = r.log(-6.0, 3.0); Point3::new(p.x + s * r.s(), p.y + s * r.s(), p.z + s * r.s()) }
                else { p + k * (f / k2) };
        if tame() && (q.x.abs() > 100.0 || q.y.abs() > 100.0) { continue; }
        let seedt = t0 + if r.n(3) == 0 { 0.0 } else { (hi - lo) * r.s() * r.log(-9.0, -0.5) };
        let hold = match r.n(5) {
            0 => Some((lo, hi)), 1 => Some((t0, hi.max(t0))), 2 => Some((lo.min(t0), t0)),
            3 => { let w = (hi - lo) * r.log(-9.0, -0.3); Some((t0 - w * r.u(), t0 + w * r.u())) } _ => None };
        let boxes = r.n(4);
        let (wq, wc) = (if boxes & 1 == 1 { r.log(-15.0, 0.0) } else { 0.0 }, if boxes & 2 == 2 { r.log(-15.0, -1.0) } else { 0.0 });
        let axes = [r.n(2), r.n(2), r.n(2)];
        let wide = |x: f64, w: f64| if w == 0.0 { Interval::from_f64(x) } else { Interval::from_bounds(x - w, x + w) };
        // the curve's box: every number of a spline; a conic's sizes and place
        // are boxed where they stay sizes
        let is_spline = matches!(c.kind(), crate::CurveKind::Nurbs);
        let lift = |x: f64| wide(x, if is_spline { wc } else if x.abs() > 2.0 * wc { x.abs().min(1.0) * wc * 0.1 } else { 0.0 });
        let Ok(ci) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if wc == 0.0 { c.fixture_at::<Interval>(geom_core::lift::Embed) } else { c.fixture_at(Stated(&lift)) })) else { continue };
        let qi = Point3::new(wide(q.x, wq * axes[0] as f64), wide(q.y, wq * axes[1] as f64), wide(q.z, wq * axes[2] as f64));
        let t = with_reads(&ci, |reads| iterate(reads, qi, seedt, hold));
        if !t.is_finite() { continue; }
        let (new, kn, old, ko) = both(&ci, qi, t, hold);
        let d = diff(&new, &old);
        rn += kn; ro += ko;
        if kn as i64 - ko as i64 > worst.0 { worst = (kn as i64 - ko as i64, format!("{what} q={q:?} t={t} hold={hold:?} wq={wq:e} wc={wc:e}: {kn} for {ko}")); }
        *tally.entry(d).or_default() += 1;
        *by.entry((d, format!("{} hold={}", what.split(' ').next().unwrap(), hold.is_some()))).or_default() += 1;
        if !matches!(d, Diff::Same | Diff::SameNone) {
            // what a caller gets of each, through the admission, at three ε
            let jet = |t: Interval| { let (c, d1) = ci.ders1(t); (c, d1, ci.deriv2(t)) };
            let door = |f: &FootSearch| [1e-6, 1e-9, 1.37e-12].map(|z| {
                let b = Band::new(z, 10.0 * z).unwrap();
                match f { FootSearch::Root(r) => match Interval::store_foot(r, qi, &jet, &jet, b) { Ok((_, reach)) => if r.reach < z { "ok" } else { let _ = reach; "ok, reach past zero" }, Err(_) => "refused" }, FootSearch::End(_) => "end", _ => "none" }
            });
            let doors = (door(&new), door(&old));
            for k in 0..3 { *callers.entry((d, k, format!("{} for {}", doors.0[k], doors.1[k]))).or_default() += 1; }
            let s = shown.entry(d).or_default();
            *s += 1;
            if *s <= show {
                println!("{d:?} i={i} {what} q={q:?} f={f} near={near} t0={t0} t={t:?} hold={hold:?} wq={wq:e} {axes:?} wc={wc:e}\n   new {new:?}\n   old {old:?}\n   doors {doors:?}");
            }
        }
    }
    for ((d, k, w), n) in &callers { println!("  door {d:?} eps{k}: {w}: {n}"); }
    println!("tally {tally:?}\nreads new {rn} old {ro}\nworst {worst:?}");
    for ((d, w), k) in by { if !matches!(d, Diff::Same | Diff::SameNone) { println!("  {d:?} {w}: {k}"); } }
}

/// The same two searches at `Sym<Interval>`: one symbol moving the point, the
/// carrier, or both.
#[test]
#[ignore = "review probe"]
fn q3_population_sym() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Size, Sym, SymBudget};
    type S = Sym<Interval>;
    let show = env("Q3_SHOW", 4) as usize;
    let (n, seed) = (env("Q3_N", 300), env("Q3_SEED", 1));
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let mut tally = std::collections::BTreeMap::<Diff, usize>::new();
    let (mut rn, mut ro, mut worst) = (0usize, 0usize, (0i64, String::new()));
    let (mut tn, mut to) = (0.0, 0.0);
    let mut esc = 0;
    for i in 0..n {
        let mut r = Rng(0x9E3779B97F4A7C15u64.wrapping_mul(i + 1).wrapping_add(seed.wrapping_mul(0xD1342543DE82EF95)) | 1);
        let w = r.log(-12.0, -0.7);
        let out = with_session(budget, || {
            let s = S::param_over(ParamSymbol::new(0x5133), Interval::from_bounds(-w, w), -w, w);
            let f = S::from_f64;
            let mode = 1 + r.n(3);
            let (cs, qs) = (if mode & 1 == 1 { s } else { f(0.0) }, if mode & 2 == 2 { s } else { f(0.0) });
            let o = Point3::new(f(0.0), f(0.0), f(0.0));
            let (z, x) = (Vec3::new(f(0.0), f(0.0), f(1.0)), Vec3::new(f(1.0), f(0.0), f(0.0)));
            let kind = r.n(4);
            let (what, c0, c): (String, Curve3<f64>, Curve3<S>) = match kind {
                0 => { let a = 1.0 + r.u(); (format!("circle {a}"), Curve3::circle(Point3::origin(), Vec3::unit_z(), Size::fixture(a), Vec3::unit_x()),
                    Curve3::circle(o, z, Size::fixture(f(a) + cs), x)) }
                1 | 2 => { let (a, b) = (1.0 + r.u(), r.log(-0.6, 0.3));
                    let (ds, dc) = if r.n(2) == 0 { (cs, f(0.0)) } else { (f(0.0), cs) };
                    (format!("ellipse {a} {b}"), Curve3::ellipse(Point3::origin(), Vec3::unit_z(), Size::fixture(a), Size::fixture(b), Vec3::unit_x()).unwrap(),
                     Curve3::ellipse(Point3::new(f(0.0), dc, f(0.0)), z, Size::fixture(f(a)), Size::fixture(f(b) + ds), x).unwrap()) }
                _ => { let (wh, c0) = spline(&mut r); let c: Curve3<S> = c0.fixture_at(geom_core::lift::Embed);
                    let Curve3::Nurbs(net) = c else { unreachable!() };
                    let slide = Vec3::new(cs, f(0.0), f(0.0));
                    (wh, c0, Curve3::Nurbs(std::sync::Arc::new(net.map_points(|p| p + slide)))) }
            };
            let (lo, hi) = if kind == 3 { c0.domain() } else { (0.0, std::f64::consts::TAU) };
            let t0 = match r.n(6) { 0 => lo, 1 => hi, 2 => (lo + hi) / 2.0, _ => lo + (hi - lo) * r.u() };
            let (p, d1, d2) = c0.jet_at(t0);
            let k = (d2 - d1 * (d2.dot(d1) / d1.dot(d1))) * (1.0 / d1.dot(d1));
            let k2 = k.dot(k);
            let fr = match r.n(5) { 0 => 1.0, 1 => 1.0 - r.log(-9.0, -1.0), 2 => 0.0, 3 => r.u(), _ => -r.log(-3.0, 1.0) };
            let q0 = if k2 > 1e-12 { p + k * (fr / k2) } else { Point3::new(p.x, p.y + fr, p.z) };
            let q = Point3::new(f(q0.x) + if r.n(2) == 0 { qs } else { f(0.0) }, f(q0.y) + if r.n(2) == 0 { qs } else { f(0.0) }, f(q0.z));
            let hold = match r.n(4) { 0 => Some((lo, hi)), 1 => Some((t0, hi.max(t0))), 2 => Some((lo.min(t0), t0)), _ => None };
            let seedt = t0 + if r.n(3) == 0 { 0.0 } else { (hi - lo) * r.s() * r.log(-9.0, -0.5) };
            let t = with_reads(&c, |reads| iterate(reads, q, seedt, hold));
            if !t.is_finite() { return None; }
            let k = core::cell::Cell::new(0);
            with_reads(&c, |reads| {
                let jet = |s: f64| { k.set(k.get() + 1); (reads.jet)(s) };
                let counted = Reads { jet: &jet, ..*reads };
                let t0 = std::time::Instant::now();
                let (new, ln) = detached(|| proved(&counted, q, t, hold));
                let (kn, tn) = (k.replace(0), t0.elapsed().as_secs_f64());
                let t0 = std::time::Instant::now();
                let (old, lo) = detached(|| proved_before(&counted, q, t, hold));
                Some((new, kn, tn, old, k.get(), t0.elapsed().as_secs_f64(), ln.recorded().escalations.len(), lo.recorded().escalations.len(),
                    format!("i={i} {what} mode={mode} w={w:e} q={q0:?} t={t} hold={hold:?} f={fr}")))
            })
        }).0;
        let Some((new, kn, a, old, ko, b, en, eo, what)) = out else { continue };
        let d = diff(&new, &old);
        rn += kn; ro += ko; tn += a; to += b;
        if en != eo { esc += 1; println!("escalations {en} for {eo}: {what} new {new:?} old {old:?}"); }
        if kn as i64 - ko as i64 > worst.0 { worst = (kn as i64 - ko as i64, format!("{what}: {kn} for {ko}, {a} s for {b} s")); }
        *tally.entry(d).or_default() += 1;
        if !matches!(d, Diff::Same | Diff::SameNone) {
            let c = tally[&d];
            if c <= show { println!("{d:?} {what}\n   new {new:?}\n   old {old:?}"); }
        }
    }
    println!("tally {tally:?}\nreads new {rn} old {ro}; seconds new {tn:.2} old {to:.2}\nlogs whose live escalations differ: {esc}\nworst {worst:?}");
}

/// What `first_widening` does with a residual or a slope that is none, zero or
/// infinite, and about places near and far.
#[test]
fn q3_first_widening_at_the_odd_numbers() {
    let i = |a: f64, b: f64| Interval::from_bounds(a, b);
    let p = Interval::from_f64;
    let inf = f64::INFINITY;
    for t in [0.0, 1.0, -3.0, 1e6, 1e15, 1e300, f64::MAX] {
        let row: Vec<_> = [
            (p(0.0), p(1.0)), (p(0.0), p(0.0)), (p(1.0), p(0.0)), (p(f64::NAN), p(1.0)), (p(1.0), p(f64::NAN)),
            (i(-inf, inf), p(1.0)), (p(1.0), i(-inf, inf)), (i(-1e-9, 1e-9), i(-1.0, 1.0)), (i(-1e-9, 1e-9), p(-1.0)),
            (i(-1e-9, 3e-9), p(1.0)), (p(5e-324), p(1e308)), (p(1e308), p(5e-324)),
        ].map(|x| first_widening(x, t)).to_vec();
        println!("t={t:e} {row:?} least {:e} most {:e}", half_width(t, 0), half_width(t, BRACKET_TRIES - 1));
    }
}

/// The scalars that take the changed route, and what a search at them leaves
/// in the K sink.
#[cfg(feature = "probe")]
#[test]
fn q3_the_k_stream() {
    use geom_core::{Probe, Witness};
    assert!(matches!(<Probe as Real>::WITNESS, Witness::Inexact));
    assert!(matches!(<Interval as Real>::WITNESS, Witness::Exact));
    fn samples<V: Decide<Value = V>>() -> usize {
        let mut r = Rng(77);
        let mut n = 0;
        for _ in 0..200 {
            let (_, c) = carrier(&mut r);
            let c: Curve3<V> = c.fixture_at(geom_core::lift::Embed);
            let v = |x: f64| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x);
            let q = Point3::new(v(r.s()), v(r.s()), v(r.s()));
            let band = Band::new(1e-9, 1e-8).unwrap();
            geom_core::k_stats::start_recording();
            let _ = with_reads(&c, |reads| search(reads, q, 0.4, None, band, 1e3));
            n += geom_core::k_stats::take_samples().len();
        }
        n
    }
    println!("samples: probe {} interval {}", samples::<Probe>(), samples::<Interval>());
}
