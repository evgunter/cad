//! Review probes for the ellipse pairs, claim by claim. Each prints what the
//! door says beside an outside judge that is neither reader.
#![allow(clippy::all, clippy::unwrap_used, clippy::panic, dead_code)]

use core::f64::consts::{FRAC_PI_2};

use geom::StoresFoot;
use geom_core::{Arc2, Ellipse2, Interval, Point2, Tol, UnitVec2};
use profile::{
    Profile, ProfileError, ProfileLoop, RawLoop, Segment, SketchPlane,
};

type P2 = Point2<f64>;
pub fn p(x: f64, y: f64) -> P2 {
    Point2::new(x, y)
}

/// A curve of the judge: its point at s in [0,1], and a signed distance to
/// first order from its carrier, with whether a foot is on the extent.
#[derive(Clone, Copy, Debug)]
pub enum C {
    L(P2, P2),
    /// centre, principal angle, u, v, from phase, sweep
    E((f64, f64), f64, f64, f64, f64, f64),
    /// centre, radius, from angle, sweep
    A((f64, f64), f64, f64, f64),
}
impl C {
    pub fn at(&self, s: f64) -> P2 {
        match *self {
            C::L(a, b) => p(a.x + s * (b.x - a.x), a.y + s * (b.y - a.y)),
            C::E(c, th, u, v, f, w) => {
                let t = f + s * w;
                let (x, y) = (u * t.cos(), v * t.sin());
                p(c.0 + x * th.cos() - y * th.sin(), c.1 + x * th.sin() + y * th.cos())
            }
            C::A(c, r, f, w) => {
                let t = f + s * w;
                p(c.0 + r * t.cos(), c.1 + r * t.sin())
            }
        }
    }
    /// Signed offset from the carrier, first order.
    pub fn off(&self, q: P2) -> f64 {
        match *self {
            C::L(a, b) => {
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                (dx * (q.y - a.y) - dy * (q.x - a.x)) / dx.hypot(dy)
            }
            C::E(c, th, u, v, _, _) => {
                let (dx, dy) = (q.x - c.0, q.y - c.1);
                let (x, y) = (dx * th.cos() + dy * th.sin(), -dx * th.sin() + dy * th.cos());
                let g = (x / u).hypot(y / v);
                // (g-1)/|grad g|
                let gr = (x / (u * u)).hypot(y / (v * v)) / g;
                (g - 1.0) / gr
            }
            C::A(c, r, _, _) => (q.x - c.0).hypot(q.y - c.1) - r,
        }
    }
    /// The place of the point nearest `q`, by a dense search then a refine.
    pub fn dist(&self, q: P2) -> (f64, f64) {
        let d = |s: f64| {
            let r = self.at(s);
            (r.x - q.x).hypot(r.y - q.y)
        };
        let n = 400;
        let mut best = (f64::MAX, 0.0);
        for k in 0..=n {
            let s = k as f64 / n as f64;
            if d(s) < best.0 {
                best = (d(s), s);
            }
        }
        let (mut lo, mut hi) = ((best.1 - 1.0 / n as f64).max(0.0), (best.1 + 1.0 / n as f64).min(1.0));
        for _ in 0..70 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
        }
        let s = 0.5 * (lo + hi);
        [(best.0, best.1), (d(s), s), (d(0.0), 0.0), (d(1.0), 1.0)]
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    }
}

/// The crossings of `a` through `b`'s carrier that land on `b`: the place on
/// `a`, the point, and how far `a` gets from `b` on each side before the
/// next crossing or its end.
pub fn crossings(a: &C, b: &C) -> Vec<(f64, P2, f64, f64)> {
    // geometric refinement toward both ends, plus a uniform grid
    let mut ss: Vec<f64> = (0..=4000).map(|k| k as f64 / 4000.0).collect();
    for k in 0..600 {
        let t = 0.9f64.powi(k) * 0.5;
        ss.push(t);
        ss.push(1.0 - t);
    }
    ss.sort_by(f64::total_cmp);
    ss.dedup();
    let f = |s: f64| b.off(a.at(s));
    let mut roots = vec![];
    let tiny = 1e-15;
    let mut last: Option<(f64, f64)> = None;
    for &s in &ss {
        let v = f(s);
        if v.abs() < tiny {
            continue;
        }
        if let Some((s0, v0)) = last {
            if v0 * v < 0.0 {
                let (mut lo, mut hi) = (s0, s);
                for _ in 0..80 {
                    let m = 0.5 * (lo + hi);
                    if f(m) * v0 > 0.0 { lo = m } else { hi = m }
                }
                let r = 0.5 * (lo + hi);
                if b.dist(a.at(r)).0 < 1e-11 {
                    roots.push(r);
                }
            }
        }
        last = Some((s, v));
    }
    let deep = |lo: f64, hi: f64| {
        (1..200)
            .map(|k| b.dist(a.at(lo + (hi - lo) * k as f64 / 200.0)).0)
            .fold(0.0, f64::max)
    };
    roots
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            let lo = if i == 0 { 0.0 } else { roots[i - 1] };
            let hi = roots.get(i + 1).copied().unwrap_or(1.0);
            (r, a.at(r), deep(lo, r), deep(r, hi))
        })
        .collect()
}

pub fn loop_of(cs: &[C]) -> Vec<C> {
    cs.to_vec()
}

/// The loop at `T`, its vertices the curves' own starts.
pub fn stated<T: StoresFoot>(cs: &[C]) -> ProfileLoop<T> {
    let f = T::from_f64;
    let pt = |q: P2| Point2::new(f(q.x), f(q.y));
    RawLoop::new(cs.iter().map(|c| {
        let seg = match *c {
            C::L(..) => Segment::Line,
            C::E(c, th, u, v, _, w) => Segment::Ellipse(Ellipse2 {
                centre: Point2::new(f(c.0), f(c.1)),
                principal: if th == 0.0 { UnitVec2::exact_x() } else { UnitVec2::of_angle(f(th)) },
                semi_u: f(u),
                semi_v: f(v),
                sweep: f(w),
            }),
            C::A(c, r, _, w) => Segment::Arc(Arc2 { centre: Point2::new(f(c.0), f(c.1)), radius: f(r), sweep: f(w) }),
        };
        (pt(c.at(0.0)), seg)
    }))
}

pub fn door<T: StoresFoot>(loops: &[Vec<C>]) -> Result<(), ProfileError> {
    Profile::new(SketchPlane::<T>::xy(), loops.iter().map(|l| stated(l)).collect())
        .validate(Tol::witness())
        .map(|_| ())
}

pub fn short(r: &Result<(), ProfileError>) -> String {
    match r {
        Ok(()) => "OK".into(),
        Err(e) => {
            let s = format!("{e:?}");
            s.chars().take(420).collect()
        }
    }
}

fn eps() -> f64 {
    Tol::witness().eps()
}

/// Every pair of a loop's segments, by the judge: the worst crossing off a
/// shared vertex, by the lesser of its two depths and by the greater.
fn judge(cs: &[C]) -> Vec<String> {
    let n = cs.len();
    let mut out = vec![];
    for i in 0..n {
        for j in i + 1..n {
            for (s, q, d0, d1) in crossings(&cs[i], &cs[j]) {
                let shared = [cs[i].at(0.0), cs[i].at(1.0)]
                    .into_iter()
                    .filter(|v| [cs[j].at(0.0), cs[j].at(1.0)].iter().any(|w| (v.x - w.x).hypot(v.y - w.y) < 1e-12))
                    .map(|v| (v.x - q.x).hypot(v.y - q.y))
                    .fold(f64::MAX, f64::min);
                if shared > 1e-9 {
                    out.push(format!("X{i}{j} s={s:.4} at {shared:.2e} from joint, depths {:.2e}ε / {:.2e}ε", d0 / eps(), d1 / eps()));
                }
            }
        }
    }
    out
}

/// Claim 2: a cusp whose two curves cross again a little way from the joint.
#[test]
fn e2_cusps_that_cross_again() {
    let e = eps();
    let mut table: Vec<(String, Vec<C>)> = vec![];
    // A line folded back over a chord of the ellipse whose sagitta is under ε.
    for (u, v) in [(2.0, 1.0), (1.0, 2.0), (1.0, 1.0)] {
        for phi in [FRAC_PI_2, 0.0, 0.7] {
            for sag in [0.1, 0.5, 0.9, 3.0, 15.0, 100.0] {
                let host = |f: f64, w: f64| if u == v { C::A((0.0, 0.0), u, f, w) } else { C::E((0.0, 0.0), 0.0, u, v, f, w) };
                // speed at phi and curvature radius
                let sp = (u * phi.sin()).hypot(v * phi.cos());
                let rho = sp.powi(3) / (u * v);
                let chord = (8.0 * rho * sag * e).sqrt();
                let t = chord / sp;
                let arc = host(phi - 0.8, 0.8);
                let vtx = arc.at(1.0);
                let q = host(phi - t, 0.0).at(0.0);
                let len = 0.8 * rho.min(1.0);
                let k = len / (q.x - vtx.x).hypot(q.y - vtx.y);
                let w = p(vtx.x + (q.x - vtx.x) * k, vtx.y + (q.y - vtx.y) * k);
                let a = arc.at(0.0);
                table.push((format!("line back over ({u},{v}) at {phi:.2}, sagitta {sag}ε"), vec![arc, C::L(vtx, w), C::L(w, a)]));
            }
        }
    }
    for (name, cs) in &table {
        let lp = [loop_of(cs)];
        println!("{name}\n   f64 {}\n   int {}", short(&door::<f64>(&lp)), short(&door::<Interval>(&lp)));
        for j in judge(cs) {
            println!("      judge: {j}");
        }
    }
}

/// `head` closed by the first of three ways home that adds no crossing of
/// its own, by the judge.
fn closed(head: Vec<C>) -> Option<Vec<C>> {
    let w = head.last().unwrap().at(1.0);
    let a = head[0].at(0.0);
    let far = |q: P2| {
        let r = q.x.hypot(q.y).max(1e-9);
        p(q.x * 3.0 / r, q.y * 3.0 / r)
    };
    let ways = [vec![a], vec![p(0.0, 0.0), a], vec![far(w), far(a), a]];
    'way: for way in ways {
        let mut cs = head.clone();
        let mut at = w;
        for q in way {
            cs.push(C::L(at, q));
            at = q;
        }
        let k = head.len();
        for i in 0..cs.len() {
            for j in (i + 1).max(k)..cs.len() {
                for (_, q, _, _) in crossings(&cs[i], &cs[j]) {
                    let on_joint = [cs[j].at(0.0), cs[j].at(1.0)].iter().any(|v| (v.x - q.x).hypot(v.y - q.y) < 1e-9);
                    if !on_joint {
                        continue 'way;
                    }
                }
            }
        }
        return Some(cs);
    }
    None
}

/// The furthest-reaching crossing of a loop's first two segments off their
/// joint: its distance from the joint, and both depths in ε.
fn worst(cs: &[C]) -> Option<(f64, f64, f64)> {
    let v = cs[0].at(1.0);
    crossings(&cs[1], &cs[0])
        .into_iter()
        .map(|(_, q, d0, d1)| ((v.x - q.x).hypot(v.y - q.y), d0 / eps(), d1 / eps()))
        .filter(|&(far, ..)| far > 1e-9)
        .max_by(|a, b| a.2.total_cmp(&b.2))
}

fn row(name: &str, cs: Option<Vec<C>>) -> bool {
    let Some(cs) = cs else {
        println!("{name}: no way home");
        return false;
    };
    let lp = [loop_of(&cs)];
    let (f, i) = (door::<f64>(&lp), door::<Interval>(&lp));
    let w = worst(&cs);
    let through = w.is_some_and(|w| w.2 > 10.0) && (f.is_ok() || i.is_ok());
    let kind = |r: &Result<(), ProfileError>| short(r).chars().take(16).collect::<String>();
    println!(
        "{}{name}: f64 {} / int {}; {}",
        if through { "THROUGH " } else { "" },
        kind(&f),
        kind(&i),
        w.map_or("no crossing".into(), |w| format!("crosses {:.2e} m from the joint, {:.1e}ε before it, {:.1e}ε past", w.0, w.1, w.2))
    );
    through
}

/// Claim 2, curve on curve.
#[test]
fn e2_curves_that_cross_again() {
    let e = eps();
    let mut n = 0;
    println!("eps {e:e}");
    for (d, back) in [(20.0 * e, 1.6), (34.0 * e, 1.2), (100.0 * e, 0.8), (1000.0 * e, 0.8), (1e-3, 0.8), (0.1, 0.8), (1.0, 0.8)] {
        for g in [0.1, 0.5, 0.9] {
            if d < 11.0 * e { continue; }
            // circle on the ellipse's centre
            let s0 = (g * e / d).sqrt();
            // point of the ellipse (1, 1+d) at anomaly t0
            let t0 = s0.asin();
            let one = C::E((0.0, 0.0), 0.0, 1.0, 1.0 + d, t0 - 2.0, 2.0);
            let v = one.at(1.0);
            let r = v.x.hypot(v.y);
            let two = C::A((0.0, 0.0), r, v.y.atan2(v.x), -back);
            n += usize::from(row(&format!("ellipse then circle, axes {d:.1e} apart, {g}ε"), closed(vec![one, two])));
            // the other way: circle first, ellipse back
            let one = C::A((0.0, 0.0), r, v.y.atan2(v.x) - 2.0, 2.0);
            let two = C::E((0.0, 0.0), 0.0, 1.0, 1.0 + d, t0, -back);
            n += usize::from(row(&format!("circle then ellipse, axes {d:.1e} apart, {g}ε"), closed(vec![one, two])));
            // ellipse on ellipse
            if d > 25.0 * e {
                let u2 = 1.0 + 15.0 * e;
                let one = C::E((0.0, 0.0), 0.0, 1.0, 1.0 + d, t0 - 2.0, 2.0);
                let v = one.at(1.0);
                // the second: semi_v 1 + d/2, its semi_u so that it passes v
                let v2 = 1.0 + d / 2.0;
                let u2b = v.x / (1.0 - (v.y / v2).powi(2)).sqrt();
                let _ = u2;
                let two = C::E((0.0, 0.0), 0.0, u2b, v2, (v.y / v2).asin(), -back);
                n += usize::from(row(&format!("ellipse then ellipse, axes {d:.1e} apart, {g}ε"), closed(vec![one, two])));
            }
        }
    }
    // The circle that touches the ellipse at v and crosses it at q, near the osculating one.
    for (u, vv) in [(2.0, 1.0), (1.0, 2.0)] {
        for phi in [0.4, 0.8, 2.3] {
            for t in [1e-4, 3e-4, 1e-3, 2e-3, 5e-3, 1e-2] {
                let one = C::E((0.0, 0.0), 0.0, u, vv, phi - 1.0, 1.0);
                let v = one.at(1.0);
                let q = C::E((0.0, 0.0), 0.0, u, vv, phi - t, 0.0).at(0.0);
                let (tx, ty) = (-u * phi.sin(), vv * phi.cos());
                let sp = f64::hypot(tx, ty);
                let (nx, ny) = (-ty / sp, tx / sp); // inward for ccw
                let (dx, dy) = (q.x - v.x, q.y - v.y);
                let r = (dx * dx + dy * dy) / (2.0 * (dx * nx + dy * ny));
                let c = (v.x + r * nx, v.y + r * ny);
                let two = C::A(c, r, (v.y - c.1).atan2(v.x - c.0), -0.6);
                n += usize::from(row(&format!("({u},{vv}) at {phi}, circle that touches it and crosses at {t}"), closed(vec![one, two])));
            }
        }
    }
    println!("THROUGH: {n}");
}

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn of<T: Copy>(&mut self, x: &[T]) -> T {
        x[(self.u() * x.len() as f64) as usize % x.len()]
    }
}

/// The outside judge of a whole profile.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Truth {
    /// Two segments cross, each more than `deep` ε from the other on both sides.
    Bad,
    /// Two that share no vertex come within 0.9 ε of each other.
    Meet,
    /// No two come within `deep` ε but at a shared vertex.
    Clear,
    Gray,
}
/// The least distance of `one`'s points from `two`.
fn least(one: &C, two: &C) -> f64 {
    let n = 100;
    let d = |s: f64| two.dist(one.at(s)).0;
    let ds: Vec<f64> = (0..=n).map(|k| d(k as f64 / n as f64)).collect();
    let mut best = ds.iter().copied().fold(f64::MAX, f64::min);
    let reach = (0..n).map(|k| { let (p, q) = (one.at(k as f64 / n as f64), one.at((k + 1) as f64 / n as f64)); (p.x - q.x).hypot(p.y - q.y) }).fold(0.0, f64::max);
    for k in 0..=n {
        if ds[k] < 1.5 * reach && (k == 0 || ds[k] <= ds[k - 1]) && (k == n || ds[k] <= ds[k + 1]) {
            let (mut lo, mut hi) = ((k as f64 - 1.0).max(0.0) / n as f64, (k as f64 + 1.0).min(n as f64) / n as f64);
            for _ in 0..70 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if d(m1) < d(m2) { hi = m2 } else { lo = m1 }
            }
            best = best.min(d(0.5 * (lo + hi)));
        }
    }
    best
}
fn truth(loops: &[Vec<C>], deep: f64) -> Truth {
    let all: Vec<(usize, usize, C)> = loops.iter().enumerate().flat_map(|(l, cs)| cs.iter().enumerate().map(move |(i, c)| (l, i, *c))).collect();
    let mut clear = true;
    let mut meet = false;
    for x in 0..all.len() {
        for y in x + 1..all.len() {
            let (a, b) = (all[x].2, all[y].2);
            let n = loops[all[x].0].len();
            let (i, j) = (all[x].1, all[y].1);
            let mut shared = vec![];
            if all[x].0 == all[y].0 {
                if j == i + 1 { shared.push(a.at(1.0)); }
                if i == 0 && j == n - 1 { shared.push(a.at(0.0)); }
            }
            let near = |q: P2| shared.iter().map(|v| (v.x - q.x).hypot(v.y - q.y)).fold(f64::MAX, f64::min);
            let both = [crossings(&a, &b), crossings(&b, &a)];
            if both.iter().flatten().any(|&(_, _, d0, d1)| d0.min(d1) > deep * eps()) && both.iter().flatten().any(|&(_, q, _, _)| near(q) > 1e-9) {
                return Truth::Bad;
            }
            if both.iter().flatten().any(|&(_, q, _, _)| near(q) > 1e-9) {
                clear = false;
            }
            if shared.is_empty() {
                let least = [(a, b), (b, a)].map(|(one, two)| least(&one, &two)).into_iter().fold(f64::MAX, f64::min);
                if least < 0.9 * eps() { meet = true; }
            }
            for (one, two) in [(a, b), (b, a)] {
                for k in 0..=100 {
                    let q = one.at(k as f64 / 100.0);
                    let (d, _) = two.dist(q);
                    // past the joint a pair has to open at no less than a 50th of the way
                    if d < (deep * eps()).max(0.0) && near(q) > 50.0 * deep * eps() { clear = false; }
                    if near(q) < 0.1 && d < near(q) / 50.0 { clear = false; }
                }
            }
        }
    }
    if meet { Truth::Meet } else if clear { Truth::Clear } else { Truth::Gray }
}

fn says(r: &Result<(), ProfileError>) -> &'static str {
    match r {
        Ok(()) => "ok",
        Err(ProfileError::EllipseContainmentUnbuilt { .. }) => "clear",
        Err(ProfileError::MeetingUndecided { .. }) => "undecided",
        Err(ProfileError::MeetingUnread { .. }) => "unread",
        Err(ProfileError::NonSimple { kind, .. }) => match kind {
            profile::ContactKind::Crossing => "crossing",
            profile::ContactKind::Overlap => "overlap",
            profile::ContactKind::Touch => "touch",
        },
        Err(ProfileError::TangentialContact { .. }) => "tangency",
        Err(ProfileError::Escalated { .. }) => "escalated",
        Err(_) => "other",
    }
}

fn tally(name: &str, t: Truth, got: &Result<(), ProfileError>, loops: &[Vec<C>], count: &mut std::collections::BTreeMap<String, usize>) {
    let s = says(got);
    *count.entry(format!("{t:?} {s}")).or_default() += 1;
    let wrong = match t {
        Truth::Bad | Truth::Meet => matches!(s, "ok" | "clear"),
        Truth::Clear => matches!(s, "crossing" | "overlap" | "touch" | "tangency"),
        Truth::Gray => false,
    };
    if t == Truth::Gray && s == "ok" {
        println!("GRAY-OK {name}: {loops:?}");
    }
    if t == Truth::Clear && !matches!(s, "ok" | "clear") && !wrong {
        println!("CLEAR-REFUSED {name} {}: {loops:?}", short(got));
    }
    if wrong {
        println!("WRONG {name}: {t:?} said {s}: {loops:?}");
    }
}

fn effort(n: usize) -> usize {
    std::env::var("E2_N").ok().and_then(|s| s.parse().ok()).unwrap_or(n)
}
fn seed() -> u64 {
    std::env::var("E2_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// Claims 1 and 3: random loops of lines, arcs and ellipse arcs.
#[test]
fn e2_random_loops() {
    let mut g = Rng(seed());
    let mut count = Default::default();
    for _ in 0..effort(1500) {
        let size = g.of(&[1.0, 1.0, 1e-3 / 2.0, 50.0]);
        let off = g.of(&[0.0, 0.0, 0.0, 1000.0]);
        let mut at = p(off, off);
        let start = at;
        let n = 1 + (g.u() * 4.0) as usize;
        let mut cs: Vec<C> = vec![];
        let has = (g.u() * n as f64) as usize;
        for k in 0..n {
            let kind = if k == has { 2 } else { (g.u() * 3.0) as usize };
            let c = match kind {
                0 => C::L(at, p(at.x + size * g.r(-2.0, 2.0), at.y + size * g.r(-2.0, 2.0))),
                1 => {
                    let (r, f, w) = (size * g.r(0.2, 2.0), g.r(0.0, 6.28), g.r(0.3, 4.0) * g.of(&[1.0, -1.0]));
                    C::A((at.x - r * f.cos(), at.y - r * f.sin()), r, f, w)
                }
                _ => {
                    let (u, v, th) = (size * g.r(0.2, 2.0), size * g.r(0.2, 2.0), g.of(&[0.0, g.0 as f64 % 3.0]));
                    let (f, w) = (g.of(&[0.0, FRAC_PI_2, 1.0, 2.5]), g.r(0.3, 5.5) * g.of(&[1.0, -1.0]));
                    let c = C::E((0.0, 0.0), th, u, v, f, w);
                    let q = c.at(0.0);
                    C::E((at.x - q.x, at.y - q.y), th, u, v, f, w)
                }
            };
            at = c.at(1.0);
            cs.push(c);
        }
        cs.push(C::L(at, start));
        let lp = [cs];
        let t = truth(&lp, 30.0);
        tally("f64", t, &door::<f64>(&lp), &lp, &mut count);
        if g.u() < 0.3 {
            let mut c2 = Default::default();
            tally("Interval", t, &door::<Interval>(&lp), &lp, &mut c2);
            for (k, v) in c2 { *count.entry(format!("  int {k}")).or_default() += v; }
        }
    }
    println!("{count:#?}");
}

/// Claim 1: two loops brought together at a chosen place, by a chosen gap.
#[test]
fn e2_placed_meetings() {
    let mut g = Rng(seed());
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for _ in 0..effort(1500) {
        let scale = g.of(&[1.0, 1.0, 0.01, 50.0]);
        let (u, v) = (scale * g.of(&[2.0, 1.0, 5.0, 1.01]), scale * g.of(&[1.0, 2.0, 0.2]));
        if f64::abs(u - v) < 20.0 * eps() { continue; }
        let w = g.of(&[1.0, 2.0, 3.0, 5.0]);
        let f = g.r(0.0, 6.28);
        // the place on the ellipse: an end, beside one, the middle, the sharp or flat end
        let s = g.of(&[0.0, 1.0, 1e-6, 1.0 - 1e-6, 0.5, g.0 as f64 % 97.0 / 97.0]);
        let f = if g.u() < 0.4 { g.of(&[0.0, FRAC_PI_2, 2.0 * FRAC_PI_2]) - s * w } else { f };
        let a = C::E((0.0, 0.0), 0.0, u, v, f, w);
        let t = f + s * w;
        let q = a.at(s);
        let (tx, ty) = (-u * t.sin(), v * t.cos());
        let l = f64::hypot(tx, ty);
        let (tx, ty) = (tx / l, ty / l);
        let (nx, ny) = (ty, -tx); // outward for ccw
        let gap = eps() * g.of(&[0.0, 0.5, -0.5, 5.5, -5.5, 20.0, -20.0, 200.0, -200.0, 1e5, -1e5]);
        let hit = p(q.x + nx * gap, q.y + ny * gap);
        // B's place and its direction there
        let sb = g.of(&[0.0, 1.0, 0.5, 0.5, 0.3]);
        let turn = g.of(&[0.0, 0.0, 1e-4, 0.3, 1.5, -0.3]);
        let (dx, dy) = (tx * f64::cos(turn) - ty * f64::sin(turn), tx * f64::sin(turn) + ty * f64::cos(turn));
        let len = scale * g.of(&[0.3, 1.0, 3.0]);
        let b = match (g.u() * 3.0) as usize {
            0 => C::L(p(hit.x - sb * len * dx, hit.y - sb * len * dy), p(hit.x + (1.0 - sb) * len * dx, hit.y + (1.0 - sb) * len * dy)),
            1 => {
                let r = len * g.of(&[0.5, 1.0]);
                // tangent at hit is ±(dx,dy); the centre outward
                let c = (hit.x + r * nx * f64::cos(turn) + r * tx * -f64::sin(turn), hit.y + r * ny * f64::cos(turn) + r * ty * -f64::sin(turn));
                let r = (hit.x - c.0).hypot(hit.y - c.1);
                let w = g.of(&[1.0, 2.5, -2.0]);
                C::A(c, r, (hit.y - c.1).atan2(hit.x - c.0) - sb * w, w)
            }
            _ => {
                let (uu, vv) = (len * 1.0, len * g.of(&[0.4, 0.7]));
                let w = g.of(&[1.0, 2.5, -2.0]);
                let phase = g.of(&[0.0, FRAC_PI_2, 1.0]);
                // turned so that its outward normal at `phase` is -n turned
                let (gx, gy) = (phase.cos() / uu, phase.sin() / vv);
                let want = (-ny).atan2(-nx) + turn;
                let th = want - gy.atan2(gx);
                let c = C::E((0.0, 0.0), th, uu, vv, phase, 0.0).at(0.0);
                C::E((hit.x - c.x, hit.y - c.y), th, uu, vv, phase - sb * w, w)
            }
        };
        let (a0, a1, b0, b1) = (a.at(0.0), a.at(1.0), b.at(0.0), b.at(1.0));
        let far = p(hit.x + nx * 40.0 * scale, hit.y + ny * 40.0 * scale);
        let lp = [vec![a, C::L(a1, p(0.0, 0.0)), C::L(p(0.0, 0.0), a0)], vec![b, C::L(b1, far), C::L(far, b0)]];
        let t = truth(&lp, 30.0);
        let got = door::<f64>(&lp);
        tally("f64", t, &got, &lp, &mut count);
        if g.u() < 0.3 {
            let mut c2 = Default::default();
            tally("Interval", t, &door::<Interval>(&lp), &lp, &mut c2);
            for (k, v) in c2 { *count.entry(format!("  int {k}")).or_default() += v; }
        }
    }
    println!("{count:#?}");
}

/// Claim 2, a population: an ellipse arc (or a circle's, on `seg`) and a leg
/// that folds back at the joint and crosses it again, the hollow between
/// them under ε, either way round and from either start.
#[test]
fn e2_fold_population() {
    let mut g = Rng(seed());
    let e = eps();
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    let mut far: std::collections::BTreeMap<String, (f64, String)> = Default::default();
    for _ in 0..effort(2000) {
        let size = g.of(&[0.01, 1.0, 100.0]);
        let round = g.u() < 0.2;
        let (u, v) = (size * g.r(0.4, 2.0), size * g.r(0.4, 2.0));
        let (u, v) = if round { (u, u) } else { (u, v) };
        let phi = g.of(&[0.0, FRAC_PI_2, 2.0 * FRAC_PI_2, g.0 as f64 % 6.0]);
        let sag = g.r(0.05, 0.95) * e;
        let host = |f: f64, w: f64| if round { C::A((0.0, 0.0), u, f, w) } else { C::E((0.0, 0.0), 0.0, u, v, f, w) };
        let sp = (u * phi.sin()).hypot(v * phi.cos());
        let rho = sp.powi(3) / (u * v);
        let t = (8.0 * rho * sag).sqrt() / sp;
        if t > 0.2 { continue; }
        let arc = host(phi - 0.7, 0.7);
        let vtx = arc.at(1.0);
        let q = host(phi - t, 0.0).at(0.0);
        let chord = (q.x - vtx.x).hypot(q.y - vtx.y);
        let len = 0.5 * rho.min(size);
        let (dx, dy) = ((q.x - vtx.x) / chord, (q.y - vtx.y) / chord);
        let line = C::L(vtx, p(vtx.x + dx * len, vtx.y + dy * len));
        // or an arc through both that is flatter than the ellipse there
        let kind = g.of(&["line", "circle", "ellipse"]);
        let k = 2.0 + 3.0 * g.u();
        let other = match kind {
            "line" => line,
            _ => {
                // a circle of radius k·rho through vtx and q, on the ellipse's side
                let r = k * rho;
                let h = (r * r - chord * chord / 4.0).sqrt();
                let m = p((vtx.x + q.x) / 2.0, (vtx.y + q.y) / 2.0);
                // inward of a ccw arc walked backwards is to the right of (dx,dy)
                let c = (m.x + dy * h, m.y - dx * h);
                let c = if (c.0).hypot(c.1) < (m.x - dy * h).hypot(m.y + dx * h) { c } else { (m.x - dy * h, m.y + dx * h) };
                let a0 = (vtx.y - c.1).atan2(vtx.x - c.0);
                if kind == "circle" || round {
                    C::A(c, r, a0, -len / r)
                } else {
                    // the ellipse of semi-axes (r, 1.3 r) turned so its minor end faces the pair
                    let (uu, vv) = (r, 1.3 * r);
                    let _ = (uu, vv);
                    // through vtx with q on it: turn an ellipse whose phase 0 region passes both
                    let th = a0 - 0.5 * chord / r;
                    let half = (chord / (2.0 * vv)).asin();
                    let l = C::E((0.0, 0.0), th, uu, vv, half, 0.0).at(0.0);
                    C::E((vtx.x - l.x, vtx.y - l.y), th, uu, vv, half, -len / vv)
                }
            }
        };
        let end = other.at(1.0);
        let mut cs = vec![arc, other, C::L(end, arc.at(0.0))];
        if g.u() < 0.5 {
            // the other way round
            cs = vec![
                C::L(arc.at(0.0), end),
                match other { C::L(a, b) => C::L(b, a), C::A(c, r, f, w) => C::A(c, r, f + w, -w), C::E(c, th, u, v, f, w) => C::E(c, th, u, v, f + w, -w) },
                match arc { C::A(c, r, f, w) => C::A(c, r, f + w, -w), C::E(c, th, u, v, f, w) => C::E(c, th, u, v, f + w, -w), l => l },
            ];
        }
        let roll = (g.u() * 3.0) as usize;
        cs.rotate_left(roll);
        // the judge: the worst crossing of the two curves
        let w = crossings(&other, &arc).into_iter()
            .map(|(_, x, d0, d1)| ((vtx.x - x.x).hypot(vtx.y - x.y), d0.max(d1) / e, d0.min(d1) / e))
            .filter(|w| w.0 > 0.1 * chord).max_by(|a, b| a.1.total_cmp(&b.1));
        let Some(w) = w else { *count.entry("no crossing drawn".into()).or_default() += 1; continue };
        if w.1 < 100.0 { continue; }
        let lp = [cs];
        for (lane, got) in [("f64", door::<f64>(&lp)), ("int", door::<Interval>(&lp))] {
            let key = format!("{} {lane}: {}", if round { "ON SEG  circle × " } else { "ellipse × " }.to_string() + kind, says(&got));
            if got.is_ok() {
                let f = far.entry(key.clone()).or_default();
                if w.0 > f.0 { *f = (w.0, format!("crosses {:.2e} m out, {:.1e}ε past, hollow {:.2}ε: {lp:?}", w.0, w.1, w.2)); }
            }
            *count.entry(key).or_default() += 1;
        }
    }
    println!("{count:#?}");
    for (k, (_, s)) in far { println!("FURTHEST {k}: {s}"); }
}
