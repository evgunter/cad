//! Review probes (d8): main's search beside the new one. Not for merge.
use super::*;
use crate::{Curve3, NurbsCurve3};
use core::cell::Cell;
use geom_core::spline::KnotVector;
use geom_core::{DualInterval, Point3, Size, Sym, Vec3};
use std::sync::Arc;
use std::time::Instant;

thread_local! { pub static OLD: Cell<bool> = const { Cell::new(false) }; }

pub use super::d8_old::old_proved;

pub struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn k(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn log(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn sg(&mut self) -> f64 { if self.k(2) == 0 { 1.0 } else { -1.0 } }
}

fn iv(x: f64, w: f64) -> Interval { Interval::from_bounds(x - w, x + w) }
fn p3(p: [f64; 3], w: [f64; 3]) -> Point3<Interval> { Point3::new(iv(p[0], w[0]), iv(p[1], w[1]), iv(p[2], w[2])) }

pub struct Draw { what: String, f: Curve3<f64>, c: Curve3<Interval>, scale: f64, edges: Vec<f64>, mk: Option<Box<dyn Fn(f64) -> Curve3<f64>>>, raw: [f64; 3] }

/// A carrier of `kind`, its numbers boxed by `w` of its scale where `w` is not zero.
fn carrier(r: &mut Rng, kind: usize, w: f64) -> Option<Draw> {
    let scale = if r.k(4) == 0 { r.log(-6.0, 6.0) } else { 1.0 };
    let at = if r.k(4) == 0 { scale * r.log(0.0, 3.0) } else { 0.0 };
    let bw = w * scale;
    Some(match kind {
        0 | 1 | 2 => {
            let a = scale * r.r(0.3, 2.0);
            let b = if kind == 0 { a } else if kind == 1 { a * r.r(0.2, 1.5) } else { a * r.log(-2.5, -0.3) };
            let (sa, sb) = if r.k(2) == 0 { (bw, if kind == 0 { bw } else { 0.0 }) } else { (0.0, 0.0) };
            let cw = if sa == 0.0 { [bw, 0.0, 0.0] } else { [0.0; 3] };
            let z = Vec3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(1.0, 0.0));
            let x = Vec3::new(iv(1.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0));
            if kind == 0 {
                Draw { what: format!("circle {a:e} at {at:e}"), f: Curve3::circle(Point3::new(at, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a), Vec3::unit_x()),
                    c: Curve3::circle(p3([at, 0.0, 0.0], cw), z, Size::fixture(iv(a, sa)), x), scale, edges: vec![], mk: Some(Box::new(move |u| if kind == 0 { Curve3::circle(Point3::new(at + cw[0] * u, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a + sa * u), Vec3::unit_x()) } else { Curve3::ellipse(Point3::new(at + cw[0] * u, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a + sa * u), Size::fixture(b + sb * u), Vec3::unit_x()).unwrap() })), raw: [at, a, b] }
            } else {
                Draw { what: format!("ellipse {a:e} {b:e} at {at:e}"), f: Curve3::ellipse(Point3::new(at, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a), Size::fixture(b), Vec3::unit_x()).ok()?,
                    c: Curve3::ellipse(p3([at, 0.0, 0.0], cw), z, Size::fixture(iv(a, sa)), Size::fixture(iv(b, sb)), x).ok()?, scale, edges: vec![], mk: Some(Box::new(move |u| if kind == 0 { Curve3::circle(Point3::new(at + cw[0] * u, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a + sa * u), Vec3::unit_x()) } else { Curve3::ellipse(Point3::new(at + cw[0] * u, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a + sa * u), Size::fixture(b + sb * u), Vec3::unit_x()).unwrap() })), raw: [at, a, b] }
            }
        }
        3 => {
            let s = crate::curves::on_carrier::d8_spiric();
            Draw { what: "spiric".into(), c: s.fixture_at(geom_core::lift::Embed), f: s, scale: 1.0, edges: vec![], mk: None, raw: [0.0; 3] }
        }
        4 => {
            let n = 7 + r.k(5);
            let mut k = 0.0; let mut ks = vec![];
            for _ in 0..n { ks.push(k); k += r.r(0.2, 1.5); }
            let pts = (0..n).map(|i| { let a = core::f64::consts::TAU * i as f64 / n as f64; let q = r.r(0.5, 1.5); Point3::new(at + scale * q * a.cos(), scale * q * a.sin(), scale * 0.2 * r.r(-1.0, 1.0)) }).collect();
            let p = crate::PeriodicNurbs3::new(3, ks, pts, k).ok()?;
            let f = Curve3::Periodic(Arc::new(p));
            Draw { what: format!("periodic {n}"), c: f.fixture_at(geom_core::lift::Embed), f, scale, edges: vec![0.0, k], mk: None, raw: [0.0; 3] }
        }
        _ => {
            let p = 2 + r.k(4);
            let spans = 1 + r.k(5);
            let t0 = match r.k(5) { 0 => r.log(0.0, 6.0), 1 => -r.r(0.0, 3.0), _ => 0.0 };
            let dt = match r.k(4) { 0 => r.log(-3.0, 0.0), 1 => r.log(0.0, 3.0), _ => 1.0 };
            let mut ks = vec![t0; p + 1]; let mut edges = vec![t0]; let mut t = t0;
            for i in 0..spans {
                t += dt * r.r(0.1, 1.5); edges.push(t);
                let m = if i + 1 == spans { p + 1 } else { match r.k(4) { 0 => p, 1 => p - 1, _ => 1 } };
                for _ in 0..m.max(1) { ks.push(t); }
            }
            let n = ks.len() - p - 1;
            let kv = KnotVector::clamped(ks, p).ok()?;
            let shape = r.k(4);
            let mut y = 0.0;
            let pts: Vec<[f64; 3]> = (0..n).map(|i| match shape {
                0 => [at + scale * r.r(-1.0, 1.0), scale * r.r(-1.0, 1.0), if kind == 6 { scale * r.r(-1.0, 1.0) } else { 0.0 }],
                1 => [at + scale * i as f64, scale * r.r(-1.0, 1.0), 0.0],
                2 => [at + scale * i as f64, scale * 0.01 * r.r(-1.0, 1.0), 0.0],
                _ => { y += r.r(0.0, 1.0); [at + scale * y, scale * (y * 0.5).powi(2), 0.0] }
            }).collect();
            let ws: Vec<f64> = match r.k(3) { 0 => (0..n).map(|_| r.log(-2.0, 2.0)).collect(), 1 => (0..n).map(|_| r.r(0.5, 1.5)).collect(), _ => vec![1.0; n] };
            let which = r.k(n + 1);
            let boxed = pts.iter().enumerate().map(|(i, q)| p3(*q, if which == n || which == i { [bw, 0.0, 0.0] } else { [0.0; 3] })).collect();
            let f = NurbsCurve3::new(kv.clone(), pts.iter().map(|q| Point3::new(q[0], q[1], q[2])).collect(), ws.clone()).ok()?;
            let c = NurbsCurve3::<Interval>::new(geom_core::spline::Knots::from(kv).fixture_at(|x: f64| iv(x, 0.0)), boxed, ws.iter().map(|&x| iv(x, 0.0)).collect()).ok()?;
            Draw { what: format!("spline p{p} spans{spans} shape{shape} t0 {t0:e} dt {dt:e} boxed {which}/{n}"), f: Curve3::Nurbs(Arc::new(f)), c: Curve3::Nurbs(Arc::new(c)), scale, edges, mk: None, raw: [0.0; 3] }
        }
    })
}

pub struct Ask { q: [f64; 3], qw: [f64; 3], t: f64, hold: Option<(f64, f64)>, how: String }

fn ask(r: &mut Rng, d: &Draw, w: f64, beyond: bool) -> Ask {
    let (lo, hi) = if d.edges.is_empty() { (r.sg() * if r.k(6) == 0 { r.log(0.0, 6.0) } else { 0.0 }, 0.0) } else { (d.edges[0], *d.edges.last().unwrap()) };
    let (lo, hi) = if d.edges.is_empty() { (lo, lo + core::f64::consts::TAU) } else { (lo, hi) };
    let foot = match r.k(6) {
        0 if d.edges.len() > 2 => d.edges[1 + r.k(d.edges.len() - 2)],
        1 => if r.k(2) == 0 { lo } else { hi },
        2 if d.edges.len() > 2 => (d.edges[1 + r.k(d.edges.len() - 2)] + r.sg() * (hi - lo) * r.log(-8.0, -1.0)).clamp(lo, hi),
        _ => r.r(lo, hi),
    };
    let (c, d1, d2) = d.f.jet_at(foot);
    let n = d2 - d1 * (d2.dot(d1) / d1.dot(d1));
    let centre = if n.norm() > 0.0 { n * (d1.dot(d1) / n.dot(n)) } else { Vec3::new(0.0, 0.0, 0.0) };
    let (off, how) = match r.k(8) {
        0 => (Vec3::new(0.0, 0.0, 0.0), "on"),
        1 | 2 => (centre * r.r(0.5, 1.4), "centre~"),
        3 | 4 => (centre * (1.0 + r.sg() * r.log(-10.0, -1.0)), "centre"),
        5 => (centre * r.r(-3.0, 0.5), "normal"),
        6 => (centre * 0.0 + Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)) * (d.scale * r.log(-6.0, 1.0)), "generic"),
        _ => (centre * r.log(0.0, 3.0), "past"),
    };
    let q = c + off;
    let span = if d.edges.is_empty() { 1.0 } else { hi - lo };
    let t = foot + match r.k(5) { 0 => 0.0, _ => r.sg() * span * r.log(-14.0, -0.7) };
    let t = if beyond { t } else if d.edges.is_empty() || matches!(d.f, Curve3::Periodic(_)) { t } else { t.clamp(lo, hi) };
    let hold = match r.k(6) {
        0 => Some((t, t + span * r.log(-6.0, 0.0))),
        1 => Some((t - span * r.log(-6.0, 0.0), t)),
        2 => Some((t - span * r.log(-9.0, 0.0), t + span * r.log(-9.0, 0.0))),
        3 if beyond => None,
        _ if d.edges.is_empty() || matches!(d.f, Curve3::Periodic(_)) => None,
        _ if beyond => None,
        3 if d.edges.len() > 2 => { let k = r.k(d.edges.len() - 1); Some((d.edges[k], d.edges[k + 1])) }
        _ => Some((lo, hi)),
    };
    let hold = if beyond || d.edges.is_empty() || matches!(d.f, Curve3::Periodic(_)) { hold } else { hold.map(|(a, b)| (a.max(lo), b.min(hi))) };
    let t = hold.map_or(t, |(a, b)| t.clamp(a, b));
    let qw = if w > 0.0 { let b = w * d.scale; match r.k(3) { 0 => [b, 0.0, 0.0], 1 => [0.0, b, 0.0], _ => [b, b, b] } } else { [0.0; 3] };
    Ask { q: [q.x, q.y, q.z], qw, t, hold, how: how.into() }
}

#[derive(Default, Debug)]
pub struct Tally { n: u64, same: u64, wider: u64, narrower: u64, worst: f64, other: u64, lost: u64, gained: u64, kind: u64, reads: [u64; 2], rates: u64, worst_reads: (f64, u64, u64), nanos: [u128; 2], roots: u64, esc: u64, moved: u64 }

pub fn both<V: Decide<Value = V>>(c: &Curve3<V>, q: Point3<V>, t: f64, hold: Option<(f64, f64)>, tally: &mut Tally) -> [FootSearch; 2] {
    let rates = Cell::new(0u64);
    let mut reads_of = [0u64; 2];
    let mut out = [FootSearch::Unproved { last: 0.0 }; 2];
    let mut escs = [0usize; 2];
    for (i, old) in [(0, true), (1, false)] {
        let n = Cell::new(0u64);
        let at = Instant::now();
        let (found, rec) = detached(|| with_reads(c, |reads| {
            let jet = |s: f64| { n.set(n.get() + 1); (reads.jet)(s) };
            let rh = |a: f64, b: f64| { rates.set(rates.get() + 1); (reads.rates_hi)(a, b) };
            let counted = Reads { jet: &jet, rates_hi: &rh, ..*reads };
            if old { old_proved(&counted, q, t, hold) } else { proved(&counted, q, t, hold) }
        }));
        escs[i] = rec.recorded().escalations.len();
        tally.nanos[i] += at.elapsed().as_nanos();
        reads_of[i] = n.get();
        tally.reads[i] += n.get();
        out[i] = found;
    }
    if escs[0] != escs[1] { tally.esc += 1; }
    tally.rates += rates.get();
    let ratio = reads_of[1] as f64 / reads_of[0].max(1) as f64;
    if reads_of[1] > reads_of[0] + 4 && ratio > tally.worst_reads.0 { tally.worst_reads = (ratio, reads_of[0], reads_of[1]); }
    tally.n += 1;
    out
}

/// What differs: None where the same.
pub fn judge(out: [FootSearch; 2], tally: &mut Tally) -> Option<&'static str> {
    use FootSearch::*;
    if matches!(out[0], Root(_)) { tally.roots += 1; }
    match out {
        [Root(a), Root(b)] => {
            let (x, y) = (a.bracket(), b.bracket());
            if x == y && a.candidate() == b.candidate() { tally.same += 1; return None; }
            if x.0 > y.1 || y.0 > x.1 { tally.other += 1; return Some("OTHER"); }
            let (wa, wb) = (x.1 - x.0, y.1 - y.0);
            if wb > wa { tally.wider += 1; tally.worst = tally.worst.max(wb / wa); return Some(if wb > 4.1 * wa { "WIDER" } else { "wider" }); }
            if wb < wa { tally.narrower += 1; return Some("narrower"); }
            tally.moved += 1; Some("moved")
        }
        [Root(_), _] => { tally.lost += 1; Some("LOST") }
        [_, Root(_)] => { tally.gained += 1; Some("gained") }
        [a, b] if core::mem::discriminant(&a) == core::mem::discriminant(&b) => { tally.same += 1; None }
        _ => { tally.kind += 1; Some("KIND") }
    }
}

fn env(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d) }

fn population(beyond: bool, tag: &str) {
    let n = env("D8_N", 2000);
    let show = env("D8_SHOW", 3);
    for (kind, name) in ["circle", "ellipse", "thin ellipse", "spiric", "periodic", "spline", "space spline"].into_iter().enumerate() {
        if beyond && kind < 5 { continue; }
        for (wname, wide) in [("none", 0), ("point", 1), ("carrier", 2), ("both", 3)] {
            let mut r = Rng(env("D8_SEED", 1) * 1000 + kind as u64 * 10 + wide);
            let mut tally = Tally::default();
            let mut shown = 0;
            for i in 0..n {
                let w = r.log(-12.0, -0.5);
                let (wc, wq) = (if wide & 2 != 0 { w } else { 0.0 }, if wide & 1 != 0 { w } else { 0.0 });
                let Some(d) = carrier(&mut r, kind, wc) else { continue };
                for _ in 0..4 {
                    let a = ask(&mut r, &d, wq, beyond);
                    if !a.t.is_finite() || !a.q[0].is_finite() || !a.q[1].is_finite() { continue; }
                    let out = both(&d.c, p3(a.q, a.qw), a.t, a.hold, &mut tally);
                    if let Some(k) = judge(out, &mut tally) {
                        if k.chars().next().unwrap().is_uppercase() && shown < show {
                            shown += 1;
                            eprintln!("  {k} #{i} {} | {} q {:?} w {:?} t {:?} hold {:?}\n     {:?}\n     {:?}", d.what, a.how, a.q, (wc, wq), a.t, a.hold, out[0], out[1]);
                        }
                    }
                }
            }
            eprintln!("{tag} {name}/{wname}: {tally:?}");
        }
    }
}

#[test]
#[ignore]
fn d8_population() { population(false, "pop"); }

/// Unheld (or held past the domain's end) beside a clamped spline's end.
#[test]
#[ignore]
fn d8_beyond() { population(true, "beyond"); }

fn member(c: &Curve3<Interval>, seed: u64) -> Curve3<f64> {
    let n = Cell::new(seed);
    let pick = |x: Interval| {
        use geom_core::test_support::RawEnds as _;
        n.set(n.get().wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407));
        let (a, b) = (x.lo(), x.hi());
        match (n.get() >> 40) % 3 { 0 => a, 1 => b, _ => 0.5 * (a + b) }
    };
    c.fixture_at(geom_core::lift::Stated(&pick))
}

/// Wherever `one_root` holds, no member's residual slope changes its sign, at the widest width it holds at.
fn truth(beyond: bool) {
    let n = env("D8_N", 2000);
    for (kind, name) in ["circle", "ellipse", "thin ellipse", "spiric", "periodic", "spline", "space spline"].into_iter().enumerate() {
        if beyond && kind < 5 { continue; }
        let mut r = Rng(env("D8_SEED", 1) * 7919 + kind as u64);
        let (mut asked, mut held, mut bad, mut shown) = (0, 0, 0, 0);
        for i in 0..n {
            let w = if r.k(3) == 0 { 0.0 } else { r.log(-9.0, -0.5) };
            let (wc, wq) = [(w, 0.0), (0.0, w), (w, w)][r.k(3)];
            let Some(d) = carrier(&mut r, kind, wc) else { continue };
            for _ in 0..4 {
                let a = ask(&mut r, &d, wq, beyond);
                let q = p3(a.q, a.qw);
                let widest = with_reads(&d.c, |reads| {
                    let jet = (reads.jet)(a.t);
                    (0..BRACKET_TRIES).rev().find(|&w| one_root(reads, q, jet, half_width(a.t, w), a.t))
                });
                asked += 1;
                let Some(widest) = widest else { continue };
                held += 1;
                let half = half_width(a.t, widest);
                let (mut x, mut y) = (a.t - half, a.t + half);
                if !beyond && !d.edges.is_empty() && kind != 4 { x = x.max(d.edges[0]); y = y.min(*d.edges.last().unwrap()); }
                for m in 0..3 {
                    let f = match (&d.mk, kind) { (Some(mk), _) => mk(r.r(-1.0, 1.0)), (_, 5 | 6) => member(&d.c, r.next()), _ => d.f.clone() };
                    let qm = Point3::new(a.q[0] + a.qw[0] * r.r(-1.0, 1.0), a.q[1] + a.qw[1] * r.r(-1.0, 1.0), a.q[2] + a.qw[2] * r.r(-1.0, 1.0));
                    let (mut pos, mut neg) = (0.0f64, 0.0f64);
                    let mut mag = 0.0f64;
                    for k in if env("D8_ENDS", 0) == 1 { 0..=60 } else { 1..=59 } {
                        let s = x + (y - x) * f64::from(k) / 60.0;
                        let jet = f.jet_at(s);
                        let fall = foot_equation(qm, jet).1;
                        mag = mag.max(jet.1.dot(jet.1) + jet.2.norm() * (qm - jet.0).norm());
                        pos = pos.max(fall); neg = neg.min(fall);
                    }
                    if pos > 1e-9 * mag && neg < -1e-9 * mag {
                        bad += 1;
                        if shown < env("D8_SHOW", 3) { shown += 1; eprintln!("  BAD #{i} {} | {} q {:?} {:?} t {:?} width {widest} ({half:e}) falls {neg:e}..{pos:e} ends {x:?} {y:?} knots {:?}", d.what, a.how, a.q, (wc, wq), a.t, d.edges); }
                        break;
                    }
                }
            }
        }
        eprintln!("truth beyond={beyond} {name}: asked {asked} held {held} bad {bad}");
    }
}
#[test]
#[ignore]
fn d8_truth() { truth(false); }
#[test]
#[ignore]
fn d8_truth_beyond() { truth(true); }

/// A short-domain curve `(s, H·Σ c_k (s/H)^k)`, one span over `[0, len]`, as its Bézier net.
fn short(len: f64, h: f64, c: &[f64]) -> Curve3<f64> {
    let p = c.len() - 1;
    let binom = |n: usize, k: usize| (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64);
    let pts = (0..=p).map(|j| {
        let y: f64 = (0..=j).map(|k| binom(j, k) / binom(p, k) * c[k] * h * (len / h).powi(k as i32)).sum();
        Point3::new(len * j as f64 / p as f64, y, 0.0)
    }).collect();
    let mut ks = vec![0.0; p + 1]; ks.extend(vec![len; p + 1]);
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(ks, p).unwrap(), pts, vec![1.0; p + 1]).unwrap()))
}

/// Unheld searches about the end of a short domain, where the net's own extension bends.
#[test]
#[ignore]
fn d8_cluster() {
    let mut r = Rng(env("D8_SEED", 1) * 31);
    let mut tally = Tally::default();
    let mut shown = 0;
    for i in 0..env("D8_N", 100000) {
        let h = r.log(-2.5, -1.0);
        let len = h * r.log(-2.0, 0.0);
        let p = 3 + r.k(4);
        let c: Vec<f64> = (0..=p).map(|k| if k < 2 { 0.0 } else { r.r(-1.0, 1.0) * r.log(-1.0, 1.0) }).collect();
        let f = short(len, h, &c);
        let ci: Curve3<Interval> = f.fixture_at(geom_core::lift::Embed);
        for _ in 0..4 {
            let t = len * r.r(0.0, 1.0) + if r.k(2) == 0 { h * r.r(0.0, 1.0) } else { 0.0 };
            let q = [t + h * r.sg() * r.log(-4.0, 0.0), r.sg() * h * r.log(-1.5, 1.5), 0.0];
            // the iterate as the search leaves it, or the seed itself
            let out = both(&ci, p3(q, [0.0; 3]), t, None, &mut tally);
            if let Some(k) = judge(out, &mut tally) {
                if k.chars().next().unwrap().is_uppercase() && shown < env("D8_SHOW", 4) {
                    shown += 1;
                    eprintln!("  {k} #{i} len {len:?} h {h:?} c {c:?} q {q:?} t {t:?}\n     {:?}\n     {:?}", out[0], out[1]);
                }
            }
        }
    }
    eprintln!("cluster: {tally:?}");
}

/// The doors at `T`, by both searches: what each answers and what it records.
fn doors<T: StoresFoot>(c: &Curve3<T>, q: Point3<T>, t: T, hold: Option<(T, T)>, band: Band) -> [[String; 5]; 2] {
    [true, false].map(|old| {
        OLD.set(old);
        let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
        let say = |f: &dyn Fn() -> String| { let (s, rec) = detached(|| f()); let rec = rec.recorded(); format!("{s} || {:?} || {:?}", rec.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>(), rec.escalations.len()) };
        let out = [
            say(&|| format!("{:?}", c.settle_foot(q, t, hold, band, reach))),
            say(&|| format!("{:?}", c.seek_foot(q, t, hold, band, reach))),
            say(&|| { let f = c.foot(q, t, band); format!("{:?} {:?}", f.seed(), f.on_carrier(band).is_ok()) }),
            say(&|| format!("{:?}", hold.map(|h| { let f = c.foot_within(q, h, t, band); (format!("{:?}", f.seed()), format!("{:?}", f.on_carrier(band))) }))),
            say(&|| format!("{:?}", c.on_carrier(q, t, band))),
        ];
        OLD.set(false);
        out
    })
}

#[test]
#[ignore]
fn d8_doors() {
    let names = ["settle", "seek", "foot", "within", "on"];
    for (kind, name) in ["circle", "ellipse", "thin ellipse", "spiric", "periodic", "spline", "space spline"].into_iter().enumerate() {
        let mut r = Rng(env("D8_SEED", 1) * 104729 + kind as u64);
        let (mut n, mut differ, mut shown, mut ok, mut dual) = (0, [0; 5], 0, [0; 5], [0; 5]);
        for i in 0..env("D8_N", 200) {
            let w = if r.k(3) == 0 { 0.0 } else { r.log(-12.0, -1.0) };
            let (wc, wq) = [(w, 0.0), (0.0, w), (w, w)][r.k(3)];
            let Some(d) = carrier(&mut r, kind, wc) else { continue };
            for _ in 0..2 {
                let a = ask(&mut r, &d, wq, false);
                for zero in [1e-6, 1e-9, 1.37e-12] {
                    let band = Band::new(zero, 10.0 * zero).unwrap();
                    let q = p3(a.q, a.qw);
                    let hold = a.hold.map(|(x, y)| (iv(x, 0.0), iv(y, 0.0)));
                    let [x, y] = doors(&d.c, q, iv(a.t, 0.0), hold, band);
                    n += 1;
                    for k in 0..5 {
                        ok[k] += usize::from(x[k].contains("Ok") || x[k].contains("true"));
                        if x[k] != y[k] { differ[k] += 1; if shown < env("D8_SHOW", 3) { shown += 1; eprintln!("  DOOR {} #{i} {} | {} zero {zero:e}\n    {}\n    {}", names[k], d.what, a.how, x[k], y[k]); } }
                    }
                    if zero == 1e-9 && i % 4 == 0 {
                        let l = |x: Interval| DualInterval::still(x);
                        let cd: Curve3<DualInterval> = d.c.fixture_at(geom_core::lift::Stated(&l));
                        let qd = Point3::new(Dual::new(q.x, iv(1.0, 0.0)), l(q.y), l(q.z));
                        let [x, y] = doors(&cd, qd, l(iv(a.t, 0.0)), hold.map(|(x, y)| (l(x), l(y))), band);
                        for k in 0..5 { if x[k] != y[k] { dual[k] += 1; } }
                    }
                }
            }
        }
        eprintln!("doors {name}: n {n} found {ok:?} differ {differ:?} at DualInterval {dual:?}");
    }
}

/// At `Sym<Interval>`, each search in a session of its own.
#[test]
#[ignore]
fn d8_sym() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, SymBudget};
    type S = Sym<Interval>;
    for (kind, name) in ["circle", "ellipse", "thin ellipse", "spiric", "periodic", "spline", "space spline"].into_iter().enumerate() {
        let mut r = Rng(env("D8_SEED", 1) * 15485863 + kind as u64);
        let mut tally = Tally::default();
        let (mut shown, mut doorsdiff, mut ms, mut worst) = (0, 0, [0u128; 2], (0.0f64, 0u128, 0u128, String::new()));
        for i in 0..env("D8_N", 12) {
            let Some(d) = carrier(&mut r, kind, 0.0) else { continue };
            if kind == 3 { continue; }
            for _ in 0..2 {
                let w = r.log(-12.0, -1.5);
                let a = ask(&mut r, &d, 0.0, false);
                let moves = r.k(3);
                let mut outs = [FootSearch::Unproved { last: 0.0 }; 2];
                let mut said = [String::new(), String::new()];
                let mut took = [0u128; 2];
                for (k, old) in [(0, true), (1, false)] {
                    (outs[k], said[k], took[k]) = with_session(SymBudget { max_terms: 64, max_degree: 8 }, || {
                        let f = S::from_f64;
                        let wide = w * d.scale;
                        let p = S::param_over(ParamSymbol::new(test_utils::symbol_id("d8")), Interval::from_bounds(-wide, wide), -wide, wide);
                        let mut c: Curve3<S> = if kind < 3 {
                            let [at, a, b] = d.raw;
                            let (z, x) = (Vec3::new(f(0.0), f(0.0), f(1.0)), Vec3::new(f(1.0), f(0.0), f(0.0)));
                            let centre = Point3::new(if moves == 1 { f(at) + p } else { f(at) }, f(0.0), f(0.0));
                            let a = if moves == 2 { f(a) + p } else { f(a) };
                            if kind == 0 { Curve3::circle(centre, z, Size::fixture(a), x) } else { Curve3::ellipse(centre, z, Size::fixture(a), Size::fixture(f(b)), x).unwrap() }
                        } else { d.f.fixture_at(geom_core::lift::Embed) };
                        if moves != 0 {
                            c = match c {
                                Curve3::Nurbs(net) => { let n = Cell::new(0); let all = moves == 1; Curve3::Nurbs(Arc::new(net.map_points(|q| { n.set(n.get() + 1); if all || n.get() == 2 { q + Vec3::new(p, f(0.0), f(0.0)) } else { q } }))) }
                                c => c,
                            };
                        }
                        let q = Point3::new(if moves != 2 { f(a.q[0]) + p } else { f(a.q[0]) }, f(a.q[1]), f(a.q[2]));
                        let mut dummy = Tally::default();
                        OLD.set(old);
                        let at = Instant::now();
                        let (out, _) = detached(|| with_reads(&c, |reads| if old { old_proved(reads, q, a.t, a.hold) } else { proved(reads, q, a.t, a.hold) }));
                        let took = at.elapsed().as_micros();
                        let band = Band::new(1e-6, 1e-5).unwrap();
                        let (g, rec) = detached(|| c.settle_foot(q, f(a.t), a.hold.map(|(x, y)| (f(x), f(y))), band, geom_core::tolerance::SESSION_BOX_EXTENT));
                        OLD.set(false);
                        let rec = rec.recorded();
                        let what = match g { Ok(Settled::Admitted { .. }) => "admitted".to_string(), Ok(Settled::End(e)) => format!("{e:?}"), Err(FootUnsettled::Refused(_)) => "refused".into(), Err(e) => format!("{e:?}") };
                        let said = format!("{what} {:?} {}", rec.verdicts.iter().map(|v| (v.predicate, v.sign)).collect::<Vec<_>>(), rec.escalations.len());
                        (out, said, took)
                    }).0;
                }
                tally.n += 1;
                ms[0] += took[0]; ms[1] += took[1];
                let ratio = took[1] as f64 / took[0] as f64;
                if ratio > worst.0 && took[1] > 2000 { worst = (ratio, took[0], took[1], format!("{} | {} moves {moves}", d.what, a.how)); }
                let j = judge(outs, &mut tally);
                if said[0] != said[1] { doorsdiff += 1; }
                if (j.is_some() || said[0] != said[1]) && shown < env("D8_SHOW", 2) { shown += 1; eprintln!("  SYM {j:?} #{i} {} {} w {w:e}\n   {:?}\n   {:?}\n   {}\n   {}", d.what, a.how, outs[0], outs[1], said[0], said[1]); }
            }
        }
        eprintln!("sym {name}: micros {ms:?} worst {worst:?} doors {doorsdiff} {tally:?}");
    }
}

/// What a long spline's bounds cost inside a symbolic session, where nothing is held.
#[test]
#[ignore]
fn d8_sym_long() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, SymBudget};
    type S = Sym<Interval>;
    for p in [3usize, 5] { for spans in [1usize, 4, 16, 64] { for rational in [false, true] { for moves in [0, 1] {
        let n = spans + p;
        let mut ks = vec![0.0; p]; ks.extend((0..=spans).map(|i| i as f64)); ks.extend(vec![spans as f64; p]);
        let pts: Vec<_> = (0..n).map(|i| Point3::new(i as f64, 0.3 * (0.9 * i as f64).sin(), 0.0)).collect();
        let ws = (0..n).map(|i| if rational { [1.0, 1.5, 0.7][i % 3] } else { 1.0 }).collect();
        let f = Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(ks, p).unwrap(), pts, ws).unwrap()));
        let foot = 0.37 * spans as f64;
        let (c0, d1, _) = f.jet_at(foot);
        let q0 = c0 + Vec3::new(-d1.y, d1.x, 0.0) * 0.1;
        let mut line = String::new();
        for w in [0.0, 1e-9, 1e-3] {
            let mut got = vec![];
            for old in [true, false] {
                let (out, took, reads, rates) = with_session(SymBudget { max_terms: 64, max_degree: 8 }, || {
                    let e = S::from_f64;
                    let x = if w == 0.0 { e(0.0) } else { S::param_over(ParamSymbol::new(test_utils::symbol_id("d8l")), Interval::from_bounds(-w, w), -w, w) };
                    let mut c: Curve3<S> = f.fixture_at(geom_core::lift::Embed);
                    if moves == 1 { if let Curve3::Nurbs(net) = &c { c = Curve3::Nurbs(Arc::new(net.map_points(|q| q + Vec3::new(x, e(0.0), e(0.0))))); } }
                    let q = Point3::new(e(q0.x) + x, e(q0.y), e(0.0));
                    let (n, m) = (Cell::new(0), Cell::new(0));
                    let at = Instant::now();
                    let (out, _) = detached(|| with_reads(&c, |reads| {
                        let jet = |s: f64| { n.set(n.get() + 1); (reads.jet)(s) };
                        let rh = |a: f64, b: f64| { m.set(m.get() + 1); (reads.rates_hi)(a, b) };
                        let counted = Reads { jet: &jet, rates_hi: &rh, ..*reads };
                        if old { old_proved(&counted, q, foot + 1e-7, Some((0.0, spans as f64))) } else { proved(&counted, q, foot + 1e-7, Some((0.0, spans as f64))) }
                    }));
                    (out, at.elapsed().as_micros(), n.get(), m.get())
                }).0;
                got.push((matches!(out, FootSearch::Root(_)), took, reads, rates));
            }
            line += &format!(" | w {w:e}: {:?} -> {:?}", got[0], got[1]);
        }
        eprintln!("p{p} spans {spans} rational {rational} moves {moves}{line}");
    } } } }
}

/// One foot on a fresh long spline, and the same foot again, outside a session.
#[test]
#[ignore]
fn d8_long_plain() {
    fn at<V: StoresFoot>(what: &str) {
        for (p, spans) in [(3usize, 4usize), (3, 64), (5, 64), (3, 400)] {
            let n = spans + p;
            let mut line = String::new();
            for old in [true, false] {
                let mut ks = vec![0.0; p]; ks.extend((0..=spans).map(|i| i as f64)); ks.extend(vec![spans as f64; p]);
                let pts: Vec<_> = (0..n).map(|i| Point3::new(i as f64, 0.3 * (0.9 * i as f64).sin(), 0.0)).collect();
                let f = Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(ks, p).unwrap(), pts, vec![1.0; n]).unwrap()));
                let c: Curve3<V> = f.fixture_at(geom_core::lift::Embed);
                let v = |x: f64| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x);
                OLD.set(old);
                let mut took = vec![];
                for k in 0..4 {
                    let foot = (0.37 + 0.1 * k as f64) * spans as f64;
                    let (c0, d1, _) = f.jet_at(foot);
                    let q = c0 + Vec3::new(-d1.y, d1.x, 0.0) * 0.1;
                    let at = Instant::now();
                    let got = c.settle_foot(q.map(v), v(foot + 1e-7), Some((v(0.0), v(spans as f64))), Band::new(1e-6, 1e-5).unwrap(), 1e3);
                    assert!(got.is_ok());
                    took.push(at.elapsed().as_micros());
                }
                OLD.set(false);
                line += &format!(" {} {took:?}", if old { "main" } else { "new" });
            }
            eprintln!("{what} p{p} spans {spans}:{line} us");
        }
    }
    at::<Interval>("Interval");
    at::<DualInterval>("DualInterval");
}

/// `d8_cluster` through the public door, no interval held.
#[test]
#[ignore]
fn d8_cluster_door() {
    let mut r = Rng(env("D8_SEED", 1) * 37);
    let (mut n, mut shown, mut differ, mut inside) = (0, 0, 0, 0);
    for i in 0..env("D8_N", 100000) {
        let h = r.log(-2.5, -1.0);
        let len = h * r.log(-2.0, 0.0);
        let p = 3 + r.k(4);
        let c: Vec<f64> = (0..=p).map(|k| if k < 2 { 0.0 } else { r.r(-1.0, 1.0) * r.log(-1.0, 1.0) }).collect();
        let f = short(len, h, &c);
        let ci: Curve3<Interval> = f.fixture_at(geom_core::lift::Embed);
        for _ in 0..4 {
            let t = len * r.r(0.0, 1.0);
            let q = [t + h * r.sg() * r.log(-4.0, 0.0), r.sg() * h * r.log(-1.5, 1.5), 0.0];
            let band = Band::new(1e-6, 1e-5).unwrap();
            let got = [true, false].map(|old| { OLD.set(old); let g = ci.settle_foot(p3(q, [0.0; 3]), iv(t, 0.0), None, band, 1e3); OLD.set(false); g });
            n += 1;
            let at = |g: &Result<Settled<Interval>, FootUnsettled>| match g { Ok(Settled::Admitted { t, .. }) => mid(*t), _ => f64::NAN };
            let (x, y) = (at(&got[0]), at(&got[1]));
            let same = (x.is_nan() && y.is_nan()) || (x - y).abs() < 1e-6 * (1.0 + x.abs()).min(h);
            if !same { differ += 1; if x >= 0.0 && x <= len { inside += 1; } if shown < env("D8_SHOW", 4) { shown += 1; eprintln!("  #{i} len {len:?} h {h:?} c {c:?} q {q:?} seed {t:?}\n    main {:?}\n    new {:?}", got[0], got[1]); } }
        }
    }
    eprintln!("cluster doors: n {n} differ {differ}, main's inside the domain in {inside}");
}

/// Where the new bracket is wider, every door over bands from far under its reach to far past it.
#[test]
#[ignore]
fn d8_wider() {
    let (mut wider, mut asks, mut differ, mut shown) = (0, 0, [0; 5], 0);
    for (kind, name) in ["circle", "ellipse", "thin ellipse", "spiric", "periodic", "spline", "space spline"].into_iter().enumerate() {
        let mut r = Rng(env("D8_SEED", 1) * 999331 + kind as u64);
        for i in 0..env("D8_N", 2000) {
            let w = if r.k(3) == 0 { 0.0 } else { r.log(-16.0, -4.0) };
            let (wc, wq) = [(w, 0.0), (0.0, w), (w, w)][r.k(3)];
            let Some(d) = carrier(&mut r, kind, wc) else { continue };
            for _ in 0..8 {
                let a = ask(&mut r, &d, wq, false);
                let q = p3(a.q, a.qw);
                let mut tally = Tally::default();
                let out = both(&d.c, q, a.t, a.hold, &mut tally);
                let k = judge(out, &mut tally);
                let [FootSearch::Root(x), FootSearch::Root(y)] = out else { continue };
                if x.bracket() == y.bracket() { continue; }
                wider += 1;
                if shown < 6 { shown += 1; eprintln!("  {k:?} {} | {} gap {:e} w {:?} reach {:e} {:e}", d.what, a.how, (Point3::new(a.q[0], a.q[1], a.q[2]) - d.f.eval(x.candidate())).norm(), (wc, wq), x.reach(), y.reach()); }
                let hold = a.hold.map(|(x, y)| (iv(x, 0.0), iv(y, 0.0)));
                for e in -6..=12 {
                    let zero = x.reach().max(1e-18) * 2f64.powi(e) ;
                    let Ok(band) = Band::new(zero, 10.0 * zero) else { continue };
                    let [x, y] = doors(&d.c, q, iv(a.t, 0.0), hold, band);
                    asks += 1;
                    for k in 0..5 { let (x1, y1) = (kindof(&x[k]), kindof(&y[k])); if x1 != y1 { differ[k] += 1; if differ[k] <= 2 { eprintln!("   DOOR{k} zero {zero:e}\n    {}\n    {}", &x[k], &y[k]); } } }
                }
            }
        }
        eprintln!("after {name}: wider {wider}, door asks {asks}, answers that differ {differ:?}");
    }
}
/// A door's answer without its numbers.
fn kindof(s: &str) -> String { let (a, b) = s.split_once(" || ").unwrap(); format!("{} || {b}", a.chars().filter(|c| c.is_alphabetic()).collect::<String>().replace("NaN", "").replace("inf", "").replace("e", "")) }

/// The doors on a long spline inside a symbolic session: four feet, one after another.
#[test]
#[ignore]
fn d8_sym_long_doors() {
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, SymBudget};
    type S = Sym<Interval>;
    for spans in [4usize, 16, 64] { for w in [0.0, 1e-9, 1e-6, 1e-3] {
        let p = 3; let n = spans + p;
        let mut ks = vec![0.0; p]; ks.extend((0..=spans).map(|i| i as f64)); ks.extend(vec![spans as f64; p]);
        let pts: Vec<_> = (0..n).map(|i| Point3::new(i as f64, 0.3 * (0.9 * i as f64).sin(), 0.0)).collect();
        let f = Curve3::Nurbs(Arc::new(NurbsCurve3::new(KnotVector::clamped(ks, p).unwrap(), pts, vec![1.0; n]).unwrap()));
        let mut line = String::new();
        for old in [true, false] {
            let (settle, on, ok) = with_session(SymBudget { max_terms: 64, max_degree: 8 }, || {
                let e = S::from_f64;
                let x = if w == 0.0 { e(0.0) } else { S::param_over(ParamSymbol::new(test_utils::symbol_id("d8d")), Interval::from_bounds(-w, w), -w, w) };
                let c: Curve3<S> = f.fixture_at(geom_core::lift::Embed);
                let band = Band::new(1e-6, 1e-5).unwrap();
                OLD.set(old);
                let (mut ok, mut settle, mut on) = (0, 0, 0);
                for k in 0..4 {
                    let foot = (0.17 + 0.2 * k as f64) * spans as f64;
                    let c0 = f.eval(foot);
                    let q = Point3::new(e(c0.x) + x, e(c0.y), e(0.0));
                    let at = Instant::now();
                    ok += usize::from(c.settle_foot(q, e(foot + 1e-7), Some((e(0.0), e(spans as f64))), band, 1e3).is_ok());
                    settle += at.elapsed().as_micros();
                    let at = Instant::now();
                    let _ = c.on_carrier(q, e(foot + 1e-7), band);
                    on += at.elapsed().as_micros();
                }
                OLD.set(false);
                (settle, on, ok)
            }).0;
            line += &format!(" {}: settle {settle} us, on_carrier {on} us, {ok}/4;", if old { "main" } else { "new" });
        }
        eprintln!("spans {spans} w {w:e}:{line}");
    } }
}

/// Whole searches (Gauss-Newton first) whose brackets differ, and the doors on each over bands about its reach.
#[test]
#[ignore]
fn d8_hunt() {
    let (mut n, mut wider, mut other, mut ratios, mut asks, mut differ, mut shown) = (0u64, 0, 0, vec![], 0, [0; 5], 0);
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    for kind in [0usize, 1, 2, 4, 5] {
        let mut r = Rng(env("D8_SEED", 1) * 6700417 + kind as u64);
        let draws = env("D8_N", 20000) / if kind > 3 { 20 } else { 1 };
        for i in 0..draws {
            let w = if r.k(3) > 0 { 0.0 } else { r.log(-16.0, -9.0) };
            let (wc, wq) = [(w, 0.0), (0.0, w), (w, w)][r.k(3)];
            let Some(d) = carrier(&mut r, kind, wc) else { continue };
            for _ in 0..8 {
                let a = ask(&mut r, &d, wq, false);
                let q = p3(a.q, a.qw);
                let band = Band::new(1e-9, 1e-8).unwrap();
                let out = [true, false].map(|old| { OLD.set(old); let f = with_reads(&d.c, |rd| search(rd, q, a.t, a.hold, band, reach)); OLD.set(false); f });
                n += 1;
                let (FootSearch::Root(x), FootSearch::Root(y)) = (out[0], out[1]) else { if core::mem::discriminant(&out[0]) != core::mem::discriminant(&out[1]) { other += 1; eprintln!("  PART {} {:?} {:?}", d.what, out[0], out[1]); } continue };
                if x.bracket() == y.bracket() { continue; }
                wider += 1; ratios.push((y.bracket().1 - y.bracket().0) / (x.bracket().1 - x.bracket().0));
                let hold = a.hold.map(|(x, y)| (iv(x, 0.0), iv(y, 0.0)));
                for e in -12..=24 {
                    let zero = x.reach() * 2f64.powf(e as f64 / 4.0);
                    let Ok(band) = Band::new(zero, 10.0 * zero) else { continue };
                    let [s, t] = doors(&d.c, q, iv(a.t, 0.0), hold, band);
                    asks += 1;
                    for k in 0..5 { if kindof(&s[k]) != kindof(&t[k]) { differ[k] += 1; if shown < 6 { shown += 1; eprintln!("   DOOR{k} {} {} gap {:e} reach {:e} {:e} zero {zero:e}\n    main {}\n    new  {}", d.what, a.how, (Point3::new(a.q[0], a.q[1], a.q[2]) - d.f.eval(x.candidate())).norm(), x.reach(), y.reach(), &s[k][..s[k].len().min(500)], &t[k][..t[k].len().min(500)]); } } }
                }
            }
        }
        eprintln!("hunt after {kind}: n {n} wider {wider} part {other} ratios {ratios:?} asks {asks} differ {differ:?}");
    }
}

/// `on_carrier` at bands a run may hold, points of an ellipse within the session's box.
#[test]
#[ignore]
fn d8_bands() {
    let mut r = Rng(env("D8_SEED", 1) * 2750159);
    for zero in [1.37e-12, 2e-12, 4e-12, 1e-11, 1e-10, 1e-9] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let (mut n, mut ok, mut lost, mut got, mut shown) = (0, 0, 0, 0, 0);
        for _ in 0..env("D8_N", 40000) {
            let a = r.log(-1.0, 2.6); let b = a * r.log(-1.0, 0.0); let at = r.r(-500.0, 500.0);
            let z = Vec3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(1.0, 0.0));
            let x = Vec3::new(iv(1.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0));
            let f = Curve3::ellipse(Point3::new(at, 0.0, 0.0), Vec3::unit_z(), Size::fixture(a), Size::fixture(b), Vec3::unit_x()).unwrap();
            let c: Curve3<Interval> = Curve3::ellipse(p3([at, 0.0, 0.0], [0.0; 3]), z, Size::fixture(iv(a, 0.0)), Size::fixture(iv(b, 0.0)), x).unwrap();
            let t = r.r(0.0, 6.28);
            let q = f.eval(t);
            let seed = t + r.sg() * r.log(-12.0, -1.0);
            let [x, y] = [true, false].map(|old| { OLD.set(old); let g = format!("{:?}", c.on_carrier(p3([q.x, q.y, q.z], [0.0; 3]), iv(seed, 0.0), band)); OLD.set(false); g });
            n += 1;
            let (i, j) = (x.starts_with("Ok"), y.starts_with("Ok"));
            ok += i32::from(i); lost += i32::from(i && !j); got += i32::from(j && !i);
            if i != j && shown < 1 { shown += 1; eprintln!("  a {a:?} b {b:?} at {at:?} q {q:?} seed {seed:?}\n    main {}\n    new {}", &x[..x.len().min(400)], &y[..y.len().min(400)]); }
        }
        eprintln!("band {zero:e}: n {n} main on {ok}, lost by new {lost}, gained {got}");
    }
}
