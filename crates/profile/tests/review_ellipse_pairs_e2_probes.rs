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

/// What the reader itself says of a fold: its meetings, whole.
#[test]
fn e2_what_the_reader_says() {
    use geom_brep::SketchLine;
    use geom_brep::curve_pair::{InOnePlane, SketchSpan};
    use geom_core::Band;
    let band = Band::linear(Tol::witness()).unwrap();
    let (u, v) = (2.0, 1.0);
    let phi = 0.7f64;
    let e = Ellipse2 { centre: p(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: u, semi_v: v, sweep: 0.8 };
    let on = |t: f64| p(u * t.cos(), v * t.sin());
    let sp = (u * phi.sin()).hypot(v * phi.cos());
    let rho = sp.powi(3) / (u * v);
    for k in [0.5, 50.0] {
        let t = (8.0 * rho * k * eps()).sqrt() / sp;
        let (a, vtx, q) = (on(phi - 0.8), on(phi), on(phi - t));
        let l = 0.8 / (q.x - vtx.x).hypot(q.y - vtx.y);
        let w = p(vtx.x + l * (q.x - vtx.x), vtx.y + l * (q.y - vtx.y));
        let (d, len) = UnitVec2::chord(w - vtx);
        let line = SketchSpan::line(&SketchLine::along(vtx, d, len), w);
        let arc = SketchSpan::ellipse(a, vtx, e).unwrap();
        let met = InOnePlane::in_sketch(arc, line).meet(band);
        println!("hollow {k}ε, crossing {:.2e} m out: {}", (q.x - vtx.x).hypot(q.y - vtx.y), format!("{met:?}").chars().take(900).collect::<String>());
    }
}

/// Claim 3, 6, 7, 8: named sound shapes, either way round, at sizes, places.
#[test]
fn e2_named_shapes() {
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    let pi = 2.0 * FRAC_PI_2;
    let turn = |cs: &[C]| -> Vec<C> {
        cs.iter().rev().map(|c| match *c {
            C::L(a, b) => C::L(b, a),
            C::A(c, r, f, w) => C::A(c, r, f + w, -w),
            C::E(c, th, u, v, f, w) => C::E(c, th, u, v, f + w, -w),
        }).collect()
    };
    let mv = |cs: &[C], k: f64, off: (f64, f64), th0: f64| -> Vec<C> {
        let (s, c) = th0.sin_cos();
        let q = |x: f64, y: f64| (off.0 + k * (x * c - y * s), off.1 + k * (x * s + y * c));
        cs.iter().map(|x| match *x {
            C::L(a, b) => { let (a, b) = (q(a.x, a.y), q(b.x, b.y)); C::L(p(a.0, a.1), p(b.0, b.1)) }
            C::A(c, r, f, w) => C::A(q(c.0, c.1), r * k, f + th0, w),
            C::E(c, th, u, v, f, w) => C::E(q(c.0, c.1), th + th0, u * k, v * k, f, w),
        }).collect()
    };
    let l = |a: (f64, f64), b: (f64, f64)| C::L(p(a.0, a.1), p(b.0, b.1));
    // meridian as the PR's
    let meridian = |[globe, top, mouth, lip, drop]: [f64; 5], neck: Option<(f64, f64)>, factor: f64| {
        let rt = f64::sqrt(globe * globe - top * top);
        let rm = f64::sqrt(globe * globe - mouth * mouth);
        let sh = neck.map_or(0.0, |(r, d): (f64, f64)| (rt - r) / d.to_radians().tan());
        let c = sh + factor * top;
        let brim = c + factor * mouth;
        let f0 = (-top).atan2(rt);
        let w = mouth.atan2(rm) - f0;
        let e = C::E((0.0, c), 0.0, globe, factor * globe, f0, w);
        let mut v = vec![];
        let base = e.at(0.0);
        match neck {
            Some((r, _)) => { v.push(l((0.0, 0.0), (r, 0.0))); v.push(C::L(p(r, 0.0), base)); }
            None => v.push(C::L(p(0.0, 0.0), base)),
        }
        v.push(e);
        v.push(C::L(e.at(1.0), p(lip, brim + drop)));
        v.push(l((lip, brim + drop), (0.0, brim + drop)));
        v.push(l((0.0, brim + drop), (0.0, 0.0)));
        v
    };
    let shapes: Vec<(&str, Vec<C>)> = vec![
        ("bud", meridian([0.125, 0.113, 0.095, 0.014, 0.22], None, 1.6)),
        ("lantern", meridian([0.44, 0.40, 0.36, 0.09, 0.16], Some((0.052, 70.0)), 1.6)),
        ("slot, elliptic ends", vec![l((-1.0, -0.5), (1.0, -0.5)), C::E((1.0, 0.0), 0.0, 0.9, 0.5, -pi / 2.0, pi), l((1.0, 0.5), (-1.0, 0.5)), C::E((-1.0, 0.0), 0.0, 0.9, 0.5, pi / 2.0, pi)]),
        ("vessel, 2:1 heads", vec![l((0.0, -1.5), (0.0, 1.5)), C::E((0.0, 1.0), 0.0, 1.0, 0.5, pi / 2.0, -pi / 2.0), l((1.0, 1.0), (1.0, -1.0)), C::E((0.0, -1.0), 0.0, 1.0, 0.5, 0.0, -pi / 2.0)]),
        ("half and chord", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.0, pi), l((-2.0, 0.0), (2.0, 0.0))]),
        ("two halves", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.0, pi), C::E((0.0, 0.0), 0.0, 2.0, 1.0, pi, pi)]),
        ("two halves off the axes", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.4, pi), C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.4 + pi, pi)]),
        ("ovoid of two ellipses", vec![C::E((0.0, 0.0), 0.0, 1.0, 1.5, 0.0, pi), C::E((0.0, 0.0), 0.0, 1.0, 0.8, pi, pi)]),
        ("half ellipse on half circle", vec![C::E((0.0, 0.0), 0.0, 1.0, 1.5, 0.0, pi), C::A((0.0, 0.0), 1.0, pi, pi)]),
        ("quarter, square corner", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.0, pi / 2.0), l((0.0, 1.0), (0.0, 0.0)), l((0.0, 0.0), (2.0, 0.0))]),
        ("slender 20:1 half", vec![C::E((0.0, 0.0), 0.0, 2.0, 0.1, 0.0, pi), l((-2.0, 0.0), (2.0, 0.0))]),
        ("sharp end cap", vec![C::E((0.0, 0.0), 0.0, 2.0, 0.1, -0.4, 0.8), C::L(C::E((0.0, 0.0), 0.0, 2.0, 0.1, 0.4, 0.0).at(0.0), C::E((0.0, 0.0), 0.0, 2.0, 0.1, -0.4, 0.0).at(0.0))]),
        ("nearly whole", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.3, 4.0 * pi / 2.0 - 0.01), C::L(C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.29, 0.0).at(0.0), C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.3, 0.0).at(0.0))]),
        ("whole", vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.3, 2.0 * pi)]),
    ];
    let lanes = std::env::var("E2_INT").is_ok();
    for (name, cs) in &shapes {
        for (size, k) in [("1mm", 1e-3), ("1m", 1.0), ("100m", 100.0)] {
            for (place, off) in [("origin", (0.0, 0.0)), ("1km", (1000.0, -700.0))] {
                for th in [0.0, 0.37] {
                    let one = mv(cs, k, off, th);
                    for (way, cs) in [("ccw", one.clone()), ("cw", turn(&one))] {
                        // the vertices as stored: each segment's start; carriers' own starts
                        let lp = [cs];
                        let mut lanes_got = vec![("f64", door::<f64>(&lp))];
                        if lanes { lanes_got.push(("int", door::<Interval>(&lp))); }
                        for (lane, got) in lanes_got {
                            let s = says(&got);
                            *count.entry(format!("{lane} {size} {place}: {s}")).or_default() += 1;
                            if s != "ok" {
                                println!("REFUSED {name} {size} {place} turned {th} {way} {lane}: {}", short(&got).chars().take(330).collect::<String>());
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{count:#?}");
}

/// Claim 2: a leg folded back along the arc for a while, its far end within
/// a band or so of the arc, then away: the overlap that is read as a point.
/// And loops of two segments whose arcs cross near one of their vertices.
#[test]
fn e2_folded_legs_and_two_segment_loops() {
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    let e = eps();
    for (u, v) in [(2.0, 1.0), (1.0, 2.0), (50.0, 30.0)] {
        for phi in [0.0, FRAC_PI_2, 0.7, 2.5] {
            for hollow in [0.1, 0.5, 0.9] {
                for m in [0.3, 0.5, 0.9, 1.0, 1.05, 1.2, 1.5, 2.0, 3.0, 5.0] {
                    let on = |t: f64| p(u * f64::cos(t), v * f64::sin(t));
                    let sp = (u * f64::sin(phi)).hypot(v * f64::cos(phi));
                    let rho = sp.powi(3) / (u * v);
                    let t = (8.0 * rho * hollow * e).sqrt() / sp;
                    let arc = C::E((0.0, 0.0), 0.0, u, v, phi - 0.7, 0.7);
                    let (a, vtx, q) = (arc.at(0.0), arc.at(1.0), on(phi - t));
                    let c = p(vtx.x + m * (q.x - vtx.x), vtx.y + m * (q.y - vtx.y));
                    for (way, via) in [("in", p(0.0, 0.0)), ("out", p(3.0 * on(phi - 0.3).x, 3.0 * on(phi - 0.3).y))] {
                        let four = vec![arc, C::L(vtx, c), C::L(c, via), C::L(via, a)];
                        let three = vec![arc, C::L(vtx, c), C::L(c, a)];
                        for (n, lp) in [("four", four), ("three", three)] {
                            let off = arc.dist(c).0 / e;
                            let got = door::<f64>(&[lp.clone()]);
                            let gi = door::<Interval>(&[lp.clone()]);
                            // a loop whose third leg meets the arc, or whose second crosses it
                            let bad = crossings(&lp[2], &arc).iter().any(|x| (x.1.x - a.x).hypot(x.1.y - a.y) > 1e-9) || m > 1.0;
                            *count.entry(format!("{n} {way} far end {}: f64 {} int {}", if off < 1.0 { "within ε" } else if off < 10.0 { "in the gap" } else { "clear" }, says(&got), says(&gi))).or_default() += 1;
                            if (got.is_ok() || gi.is_ok()) && bad {
                                println!("OK-BAD {n} {way} ({u},{v}) {phi} hollow {hollow} m {m} far end {off:.2}ε off");
                            }
                        }
                    }
                }
            }
        }
    }
    // two arcs between two vertices, one an ellipse's, crossing near one
    for (u, v) in [(2.0, 1.0), (1.0, 2.0)] {
        for phi in [0.0, 0.7, FRAC_PI_2] {
            for hollow in [0.1, 0.5, 0.9] {
                let on = |t: f64| p(u * f64::cos(t), v * f64::sin(t));
                let sp = (u * f64::sin(phi)).hypot(v * f64::cos(phi));
                let rho = sp.powi(3) / (u * v);
                let t = (12.0 * rho * hollow * e).sqrt() / sp;
                // the circle through vtx, q and the arc's start
                let (a, b, c) = (on(phi - 2.0), on(phi), on(phi - t));
                let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
                let s = |q: P2| q.x * q.x + q.y * q.y;
                let o = ((s(a) * (b.y - c.y) + s(b) * (c.y - a.y) + s(c) * (a.y - b.y)) / d, (s(a) * (c.x - b.x) + s(b) * (a.x - c.x) + s(c) * (b.x - a.x)) / d);
                let r = (b.x - o.0).hypot(b.y - o.1);
                let (f0, f1) = ((b.y - o.1).atan2(b.x - o.0), (a.y - o.1).atan2(a.x - o.0));
                let mut w = f1 - f0;
                while w > 0.0 { w -= 4.0 * FRAC_PI_2; }
                let arc = C::E((0.0, 0.0), 0.0, u, v, phi - 2.0, 2.0);
                let back = C::A(o, r, f0, w);
                let lp = vec![arc, back];
                let (got, gi) = (door::<f64>(&[lp.clone()]), door::<Interval>(&[lp.clone()]));
                println!("two arcs ({u},{v}) {phi:.2} hollow {hollow}: {} / {}; {:?}", says(&got), says(&gi), worst(&lp));
            }
        }
    }
    println!("{count:#?}");
}

fn valid<T: StoresFoot>(cs: &[C]) -> Result<profile::ValidatedProfile<T>, ProfileError> {
    Profile::new(SketchPlane::<T>::xy(), vec![stated(cs)]).validate(Tol::witness())
}

/// Claim 8: what a joint into an ellipse arc is found to be, smooth or a
/// cusp, onto a line, a circle and an ellipse, beside the same on a circle.
#[test]
fn e2_joints() {
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for (u, v) in [(2.0, 1.0), (1.0, 2.0), (1.0, 0.05), (1.0, 1.0)] {
        for phi in [0.0, FRAC_PI_2, 0.7, 2.5, 0.02] {
            for (kind, back) in [("smooth", 1.0), ("cusp", -1.0)] {
                for off in [0.0, 1e-15, 1e-10, 1e-8, 1e-6, 1e-3] {
                    for next in ["line", "circle in", "circle out", "ellipse in"] {
                        let host = |f: f64, w: f64| if u == v { C::A((0.0, 0.0), u, f, w) } else { C::E((0.0, 0.0), 0.0, u, v, f, w) };
                        let arc = host(phi - 0.7, 0.7);
                        let vtx = arc.at(1.0);
                        let (tx, ty) = (-u * f64::sin(phi), v * f64::cos(phi));
                        let sp = f64::hypot(tx, ty);
                        let rho = sp.powi(3) / (u * v);
                        // travel after the joint, turned outward by `off` (right of a ccw heading)
                        let out = if back > 0.0 { -off } else { off };
                        let h = ty.atan2(tx) + if back > 0.0 { 0.0 } else { 2.0 * FRAC_PI_2 } + out;
                        let (hx, hy) = (h.cos(), h.sin());
                        // the ellipse's inside is left of ccw travel, right of cw
                        let (ix, iy) = (-hy * back, hx * back);
                        let len = 0.4 * rho.min(0.5);
                        let two = match next {
                            "line" => C::L(vtx, p(vtx.x + len * hx, vtx.y + len * hy)),
                            "circle in" => {
                                // tighter than the ellipse: inside it
                                if off != 0.0 { continue; }
                                let r = 0.4 * rho;
                                let c = (vtx.x + r * ix, vtx.y + r * iy);
                                C::A(c, r, (vtx.y - c.1).atan2(vtx.x - c.0), back * 1.0)
                            }
                            "circle out" => {
                                let r = 0.8 * rho;
                                let c = (vtx.x - r * ix, vtx.y - r * iy);
                                C::A(c, r, (vtx.y - c.1).atan2(vtx.x - c.0), -back * 0.5)
                            }
                            _ => {
                                if off != 0.0 { continue; }
                                // semi-axes (r, 1.5 r) at its flat... its phase-0 curvature radius is vv²/uu
                                let (uu, vv) = (0.3 * rho, 0.3 * rho * 1.2);
                                let c = (vtx.x + uu * ix, vtx.y + uu * iy);
                                C::E(c, (vtx.y - c.1).atan2(vtx.x - c.0), uu, vv, 0.0, back * 0.8)
                            }
                        };
                        let Some(cs) = closed(vec![arc, two]) else { *count.entry("no way home".into()).or_default() += 1; continue };
                        // stored vertices: the second's own start may round off vtx, so keep vtx
                        let t = truth(&[cs.clone()], 30.0);
                        let who = if u == v { "ON SEG" } else { "ellipse" };
                        let said = match valid::<f64>(&cs) {
                            Ok(vp) => {
                                let l = &vp.loops()[0];
                                let k = l.vertices().iter().position(|q| (q.x - vtx.x).hypot(q.y - vtx.y) < 1e-12).unwrap();
                                format!("ok, tangent {}, cusp {}", l.tangent_joints().contains(&k), l.cusp_joints().contains(&k))
                            }
                            Err(e) => says(&Err(e)).to_string(),
                        };
                        *count.entry(format!("{kind} {next} off {off:e} {who}: {said}")).or_default() += 1;
                        if t == Truth::Clear && !said.starts_with("ok") { println!("CLEAR-REFUSED {kind} {next} ({u},{v}) {phi} {off}: {said}"); }
                    }
                }
            }
        }
    }
    println!("{count:#?}");
}

/// Claim 7: an arc a sliver short of a turn, at each place, closed by a
/// line, by two, and by two that cut through it.
#[test]
fn e2_nearly_whole() {
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    let tau = 4.0 * FRAC_PI_2;
    for (u, v) in [(2.0, 1.0), (1.0, 0.05), (1.0, 100.0)] {
        for f in [0.0, 1e-4, 0.3, FRAC_PI_2, 2.0] {
            for k in [2.0, 11.0, 15.0, 100.0, 1e4, 1e6] {
                let gap = k * eps();
                let sp = (u * f64::sin(f)).hypot(v * f64::cos(f));
                for s in [1.0, -1.0] {
                    let arc = C::E((0.0, 0.0), 0.0, u, v, f, s * (tau - gap / sp));
                    let (a, b) = (arc.at(0.0), arc.at(1.0));
                    let out = p(a.x * 2.0 + 0.01, a.y * 2.0);
                    // through: from the far side of the start, across the arc
                    let past = C::E((0.0, 0.0), 0.0, u, v, f + s * 0.3, 0.0).at(0.0);
                    let past = p(past.x * 1.3, past.y * 1.3);
                    for (name, cs) in [
                        ("line", vec![arc, C::L(b, a)]),
                        ("by the centre", vec![arc, C::L(b, p(0.0, 0.0)), C::L(p(0.0, 0.0), a)]),
                        ("from outside", vec![arc, C::L(b, out), C::L(out, a)]),
                        ("out past the start then through", vec![arc, C::L(b, past), C::L(past, p(0.0, 0.0)), C::L(p(0.0, 0.0), a)]),
                    ] {
                        let lp = [cs];
                        let (g, i) = (door::<f64>(&lp), door::<Interval>(&lp));
                        *count.entry(format!("{name} gap {k}ε: {} / {}", says(&g), says(&i))).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("{count:#?}");
}

/// Claim 6: a joint whose vertex is a box, of each width.
#[test]
fn e2_boxed_vertices() {
    fn go(width: f64, what: &str) -> [Result<(), ProfileError>; 3] {
        let b = |x: f64| Interval::from_bounds(x, x + width);
        let i = Interval::from_f64;
        let pi = 2.0 * FRAC_PI_2;
        let e = |c: Point2<Interval>, u: Interval, v: Interval, w: f64| Segment::Ellipse(Ellipse2 { centre: c, principal: UnitVec2::exact_x(), semi_u: u, semi_v: v, sweep: i(w) });
        let q = |x: Interval, y: Interval| Point2::new(x, y);
        // three closings: a chord, a corner, and a smooth pair of lines
        let (l, r, c, u, v) = match what {
            // all of it slides along y
            "slide" => (q(i(-2.0), b(0.0)), q(i(2.0), b(0.0)), q(i(0.0), b(0.0)), i(2.0), i(1.0)),
            // the height alone
            "height" => (q(i(-2.0), i(0.0)), q(i(2.0), i(0.0)), q(i(0.0), i(0.0)), i(2.0), b(1.0)),
            // the width alone, its vertices with it
            _ => (q(-b(2.0), i(0.0)), q(b(2.0), i(0.0)), q(i(0.0), i(0.0)), b(2.0), i(1.0)),
        };
        let run = |rest: Vec<(Point2<Interval>, Segment<Interval>)>| {
            let mut lp = vec![(r, e(c, u, v, pi))];
            lp.extend(rest);
            Profile::new(SketchPlane::<Interval>::xy(), vec![RawLoop::new(lp)]).validate(Tol::witness()).map(|_| ())
        };
        [
            run(vec![(l, Segment::Line)]),
            run(vec![(l, Segment::Line), (q(i(0.0), i(-2.0)), Segment::Line)]),
            run(vec![(l, Segment::Line), (q(i(-2.0), i(-2.0)), Segment::Line), (q(i(2.0), i(-2.0)), Segment::Line)]),
        ]
    }
    use geom_core::Real as _;
    for what in ["slide", "height", "width"] {
        for w in [0.0, 1e-13, 1e-11, 1e-10, 1e-9, 3e-9, 1e-8, 1e-6, 1e-3, 0.1] {
            let g = go(w, what);
            println!("{what} {w:e}: chord {} | corner {} | smooth {}", short(&g[0]).chars().take(130).collect::<String>(), says(&g[1]), says(&g[2]));
        }
    }
}

/// The table that `an_arc_round_a_sharp_end_is_no_line` held at the base,
/// its third vertex at `(-2, 0)`.
#[test]
fn e2_the_sharp_end_row_as_it_was() {
    for h in [f64::sqrt(1000.0 * eps()), 0.05] {
        for (u, v) in [(2.0, 0.01), (2.0, 0.1), (2.0, 1.0), (1.0, 1e-3)] {
            for back in [(-2.0, 0.0), (0.0, -2.0), (-20.0, 0.0)] {
                let arc = C::E((0.0, 0.0), 0.0, u, v, -h, 2.0 * h);
                let c = p(back.0, back.1);
                let cs = vec![arc, C::L(arc.at(1.0), c), C::L(c, arc.at(0.0))];
                let got = door::<f64>(&[cs.clone()]);
                let t = truth(&[cs.clone()], 30.0);
                if !got.is_ok() { println!("h {h} ({u},{v}) back {back:?}: judge {t:?}, said {}", short(&got).chars().take(300).collect::<String>()); }
            }
        }
    }
}

/// Claim 12: one ellipse stored four ways (by either axis, either end of
/// it), and the loop run backwards, answer alike.
#[test]
fn e2_the_same_ellipse_stored_otherwise() {
    let mut g = Rng(seed());
    let mut count: std::collections::BTreeMap<String, usize> = Default::default();
    for _ in 0..effort(3000) {
        let (u, v) = (g.r(0.3, 2.0), g.r(0.3, 2.0));
        let (f, w) = (g.of(&[0.0, 0.7, FRAC_PI_2, 3.0]), g.r(0.5, 5.0));
        let q = FRAC_PI_2;
        let ways = [(0.0, u, v, f), (q, v, u, f - q), (2.0 * q, u, v, f - 2.0 * q), (-q, v, u, f + q)];
        // the other: a line through or by the arc, near it by a few ε or not at all
        let s = g.of(&[0.0, 1.0, 0.5, 0.2]);
        let t = f + s * w;
        let at = p(u * t.cos(), v * t.sin());
        let (nx, ny) = (t.cos() / u, t.sin() / v);
        let n = f64::hypot(nx, ny);
        let gap = eps() * g.of(&[-1e4, -100.0, 0.0, 5.0, 100.0, 1e6]);
        let hit = p(at.x + nx / n * gap, at.y + ny / n * gap);
        let turn = g.of(&[0.0, 0.0, 0.4, 1.2]);
        let (dx, dy) = ((-ny * f64::cos(turn) + nx * f64::sin(turn)) / n, (nx * f64::cos(turn) + ny * f64::sin(turn)) / n);
        let far = p(at.x + 30.0 * nx / n, at.y + 30.0 * ny / n);
        let (b0, b1) = (p(hit.x - dx, hit.y - dy), p(hit.x + dx * 1.3, hit.y + dy * 1.3));
        let said: Vec<String> = ways.iter().map(|&(th, uu, vv, f)| {
            let a = C::E((0.0, 0.0), th, uu, vv, f, w);
            let o = p(0.0, 0.0);
            let lp = [vec![a, C::L(a.at(1.0), o), C::L(o, a.at(0.0))], vec![C::L(b0, b1), C::L(b1, far), C::L(far, b0)]];
            let r = C::E((0.0, 0.0), th, uu, vv, f + w, -w);
            let back = [vec![r, C::L(r.at(1.0), o), C::L(o, r.at(0.0))], vec![C::L(b0, b1), C::L(b1, far), C::L(far, b0)]];
            format!("{} {}", says(&door::<f64>(&lp)), says(&door::<f64>(&back)))
        }).collect();
        let first = said[0].split(' ').next().unwrap().to_string();
        let same = said.iter().all(|s| s.split(' ').all(|k| k == first));
        *count.entry(if same { format!("alike: {first}") } else { format!("NOT ALIKE {said:?}") }).or_default() += 1;
    }
    println!("{count:#?}");
}

/// Claim 13: drawings for the mutants that stay green: a loop pinched at two
/// vertices that are not neighbours', and a pair whose kind is undecided.
#[test]
fn e2_drawings_for_green_mutants() {
    // two lobes that meet at one point: an ellipse arc ends where a later leg starts
    let lobe = C::E((1.0, 0.0), 0.0, 1.0, 0.5, 2.0 * FRAC_PI_2, 3.0 * FRAC_PI_2);
    let o = lobe.at(0.0);
    let up = lobe.at(1.0);
    let cs = vec![
        lobe,
        C::L(up, o),
        C::L(o, p(-1.0, 1.0)),
        C::L(p(-1.0, 1.0), p(-1.0, -1.0)),
        C::L(p(-1.0, -1.0), o),
    ];
    println!("pinch, arc's start at a later joint: {}", short(&door::<f64>(&[cs])));
    let arc = C::E((1.0, 0.0), 0.0, 1.0, 0.5, FRAC_PI_2, FRAC_PI_2);
    let cs = vec![
        arc, // ends at o
        C::L(arc.at(1.0), p(-1.0, 1.0)),
        C::L(p(-1.0, 1.0), p(-1.0, -1.0)),
        C::L(p(-1.0, -1.0), arc.at(1.0)),
        C::L(arc.at(1.0), p(1.0, -1.0)), // starts at o
        C::L(p(1.0, -1.0), arc.at(0.0)),
    ];
    println!("pinch, arc's stop at a later start: {}", short(&door::<f64>(&[cs])));
    for hollow in [12.0, 20.0, 50.0, 200.0] {
        let (u, v, phi) = (2.0f64, 1.0f64, 0.7f64);
        let sp = (u * phi.sin()).hypot(v * phi.cos());
        let rho = sp.powi(3) / (u * v);
        let t = (8.0 * rho * hollow * eps()).sqrt() / sp;
        let arc = C::E((0.0, 0.0), 0.0, u, v, phi - 0.8, 0.8);
        let (a, vtx, q) = (arc.at(0.0), arc.at(1.0), C::E((0.0, 0.0), 0.0, u, v, phi - t, 0.0).at(0.0));
        let l = 0.8 / (q.x - vtx.x).hypot(q.y - vtx.y);
        let w = p(vtx.x + l * (q.x - vtx.x), vtx.y + l * (q.y - vtx.y));
        let got = door::<f64>(&[vec![arc, C::L(vtx, w), C::L(w, a)]]);
        println!("fold, hollow {hollow}ε: {}\n    says: {}", short(&got), got.err().map_or(String::new(), |e| e.to_string()));
    }
    let far = vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.0, 4.0 * FRAC_PI_2)];
    let half = vec![C::E((9.0, 0.0), 0.0, 2.0, 1.0, 0.0, 2.0 * FRAC_PI_2), C::L(C::E((9.0, 0.0), 0.0, 2.0, 1.0, 2.0 * FRAC_PI_2, 0.0).at(0.0), p(11.0, 0.0))];
    println!("two loops: {}", door::<f64>(&[half.clone(), far]).unwrap_err());
    println!("the half alone: {}", short(&door::<f64>(&[half])));
    let tri = vec![C::L(p(-5.0, 1.0 + 5.5 * eps()), p(5.0, 1.0 + 5.5 * eps())), C::L(p(5.0, 1.0 + 5.5 * eps()), p(0.0, 9.0)), C::L(p(0.0, 9.0), p(-5.0, 1.0 + 5.5 * eps()))];
    println!("in band: {}", door::<f64>(&[tri, vec![C::E((0.0, 0.0), 0.0, 2.0, 1.0, 0.0, 4.0 * FRAC_PI_2)]]).unwrap_err());
}

/// Claim 6: the same slide and width on a circle's half, for comparison.
#[test]
fn e2_boxed_vertices_on_a_circle() {
    use geom_core::Real as _;
    let i = Interval::from_f64;
    for w in [1e-10, 1e-9, 3e-9, 1e-8, 1e-6, 1e-3, 0.1] {
        let b = Interval::from_bounds(0.0, w);
        let go = |c: Point2<Interval>, r: Interval, l: Point2<Interval>, a: Point2<Interval>| {
            let arc = Segment::Arc(Arc2 { centre: c, radius: r, sweep: i(2.0 * FRAC_PI_2) });
            Profile::new(SketchPlane::<Interval>::xy(), vec![RawLoop::new([(a, arc), (l, Segment::Line)])]).validate(Tol::witness()).map(|_| ())
        };
        let slide = go(Point2::new(i(0.0), b), i(1.0), Point2::new(i(-1.0), b), Point2::new(i(1.0), b));
        let r = Interval::from_bounds(1.0, 1.0 + w);
        let width = go(Point2::new(i(0.0), i(0.0)), r, Point2::new(-r, i(0.0)), Point2::new(r, i(0.0)));
        println!("circle {w:e}: slide {} | width {}", short(&slide).chars().take(110).collect::<String>(), short(&width).chars().take(110).collect::<String>());
    }
}

/// Claim 11: one validation's cost, and a drive's worth of them.
#[test]
fn e2_costs() {
    use geom_core::sym::{self, Sym, SymBudget};
    let bud = |round: bool| -> Vec<C> {
        let (globe, top, mouth, lip, drop) = (0.125f64, 0.113f64, 0.095f64, 0.014, 0.22);
        let k = if round { 1.0 } else { 1.6 };
        let (rt, rm) = ((globe * globe - top * top).sqrt(), (globe * globe - mouth * mouth).sqrt());
        let f0 = (-top).atan2(rt);
        let w = mouth.atan2(rm) - f0;
        let c = (0.0, k * top);
        let e = if round { C::A(c, globe, f0, w) } else { C::E(c, 0.0, globe, k * globe, f0, w) };
        let brim = e.at(1.0);
        vec![C::L(p(0.0, 0.0), e.at(0.0)), e, C::L(brim, p(lip, brim.y + drop)), C::L(p(lip, brim.y + drop), p(0.0, brim.y + drop)), C::L(p(0.0, brim.y + drop), p(0.0, 0.0))]
    };
    let budget = || SymBudget { max_terms: 512, max_degree: 16 };
    for round in [true, false] {
        let lp = [bud(round)];
        let time = |n: u32, f: &dyn Fn() -> Result<(), ProfileError>| {
            let t = std::time::Instant::now();
            for _ in 0..n { f().unwrap(); }
            t.elapsed().as_secs_f64() * 1e3 / n as f64
        };
        println!(
            "round {round}: f64 {:.3} ms, Interval {:.3} ms, Sym<Interval> {:.1} ms",
            time(20, &|| door::<f64>(&lp)),
            time(20, &|| door::<Interval>(&lp)),
            time(3, &|| sym::with_session(budget(), || door::<Sym<Interval>>(&lp)).0),
        );
        // the second of two in one session
        let (a, b) = sym::with_session(budget(), || (time(1, &|| door::<Sym<Interval>>(&lp)), time(1, &|| door::<Sym<Interval>>(&lp)))).0;
        println!("   in one session: first {a:.1} ms, second {b:.1} ms");
    }
}
