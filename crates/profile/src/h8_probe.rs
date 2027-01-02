//! H8 review probes: a population and an oracle of their own for a corner with an
//! ellipse arc, read over a box by its spans first (`geom_brep::curve_pair::plane`).
//! Driven by the environment: `H8_DRAWS`, `H8_SEED`, `H8_KIND`, `H8_OLD`, `H8_ORDER`.
//!
//! `H8_ORDER`: 0 as built; 1 the carriers first; 2 no scalar condition; 3 no ellipse
//! condition; 4 no shared-end condition; 5 no one-curve condition; 6 asked unless shown one;
//! 7 the spans one way only; 8 their run left on the record; 9 no points told; 10 the spans
//! asked twice; 11 always apart; 12 the spans alone; 13 the halves of a pair that shares both
//! ends not read across; 14 the rest of a leg not read; 15 `Joined` always true; 16 as 6, with
//! what it left open dropped.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;
use std::time::Instant;

use geom::{Curve3, StoresFoot};
use geom_brep::curve_pair::plane::h8;
use geom_brep::curve_pair::{InOnePlane, Meetings};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules,
    Tol, UnitVec2,
};
use test_utils::fuzz::Rng;

use crate::Segment;
use crate::meeting::{read, span, vertex};
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::Meeting;

type V2 = (f64, f64);

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|x| x.parse().ok()).unwrap_or(or)
}

fn in_session<R>(run: impl FnOnce() -> R) -> R {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    with_session_rules(budget, SymRules::shipped(), run).0
}

/// A scalar that a box of parameters is stated at.
trait Box1: StoresFoot + Decide {
    fn par(k: usize, c: f64, h: f64) -> Self;
    const WHO: &'static str;
}
impl Box1 for Interval {
    fn par(_: usize, c: f64, h: f64) -> Self {
        if h == 0.0 { Interval::from_f64(c) } else { Interval::from_bounds(c - h, c + h) }
    }
    const WHO: &'static str = "Interval";
}
impl Box1 for geom_core::DualInterval {
    fn par(k: usize, c: f64, h: f64) -> Self {
        // Every parameter moves, each at a rate of its own.
        geom_core::Dual::new(<Interval as Box1>::par(k, c, h), Interval::from_f64(0.3 + 0.1 * k as f64))
    }
    const WHO: &'static str = "DualInterval";
}
impl Box1 for Sym<Interval> {
    fn par(k: usize, c: f64, h: f64) -> Self {
        if h == 0.0 {
            return Self::from_f64(c);
        }
        let name = format!("h8p{k}");
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(&name)),
            Interval::from_bounds(c - h, c + h),
            c - h,
            c + h,
        )
    }
    const WHO: &'static str = "Sym";
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum K { Line, Circle, Ellipse }

/// The parameters, each with its half width: 0 vx, 1 vy, 2 u1, 3 r1, 4 t1, 5 u2, 6 r2, 7 t2.
/// `tie`: leg 2's turn is stated from leg 1's.
#[derive(Clone, Debug)]
struct Draw {
    what: &'static str,
    kinds: [K; 2],
    c: [f64; 8],
    h: [f64; 8],
    /// Phase at the vertex, signed sweep the way it is run.
    ph: [f64; 2],
    sw: [f64; 2],
    near: [V2; 2],
    far: [V2; 2],
    both: bool,
    tie: bool,
    tie_size: bool,
}

fn rot<T: Real>(t: (T, T), x: T, y: T) -> (T, T) {
    (x * t.0 - y * t.1, x * t.1 + y * t.0)
}

fn on<T: Real>(u: T, r: T, ph: f64) -> (T, T) {
    let k = T::from_f64;
    (u * k(ph.cos()), u * r * k(ph.sin()))
}

impl Draw {
    /// Its two segments at `p`.
    fn segs<T: Decide>(&self, p: [T; 8], by: Consistency, band: Band) -> Option<[Seg<T>; 2]> {
        let k = T::from_f64;
        let z = band.zero();
        let v = (p[0], p[1]);
        let plus = |a: (T, T), b: (T, T)| (a.0 + b.0, a.1 + b.1);
        let minus = |a: (T, T), b: (T, T)| (a.0 - b.0, a.1 - b.1);
        let off = |o: V2| (k(o.0 * z), k(o.1 * z));
        let pt = |a: (T, T)| Point2::new(a.0, a.1);
        let t2 = if self.tie { p[4] + p[7] } else { p[7] };
        let u2 = if self.tie_size { p[2] * p[5] } else { p[5] };
        let turn = |t: T| { let (s, c) = t.sin_cos(); (c, s) };
        let (d1, d2) = (turn(p[4]), turn(t2));
        let seg = |kind: K, centre: (T, T), u: T, r: T, t: T, sw: f64| match kind {
            K::Line => Segment::Line,
            K::Circle => Segment::Arc(Arc2 { centre: pt(centre), radius: u, sweep: k(sw) }),
            K::Ellipse => Segment::Ellipse(Ellipse2 {
                centre: pt(centre),
                principal: UnitVec2::of_angle(t),
                semi_u: u,
                semi_v: u * r,
                sweep: k(sw),
            }),
        };
        let r_of = |kind, r: T| if kind == K::Ellipse { r } else { T::one() };
        let (r1, r2) = (r_of(self.kinds[0], p[3]), r_of(self.kinds[1], p[6]));
        // Leg 1, from `a1` to `b1`.
        let stride = |kind: K, u: T, r: T, d: (T, T), s: f64, e: f64| {
            if kind == K::Line {
                return rot(d, u, T::zero());
            }
            let (x, y) = minus(on(u, r, e), on(u, r, s));
            rot(d, x, y)
        };
        if self.both {
            // v is leg 1's start and leg 2's stop.
            let (s, e) = (self.ph[0], self.ph[0] + self.sw[0]);
            let (a1, run) = (v, stride(self.kinds[0], p[2], r1, d1, s, e));
            let w = if self.kinds[0] == K::Line { plus(a1, run) } else { plus(plus(a1, run), off(self.far[0])) };
            let (x, y) = on(p[2], r1, s);
            let c1 = plus(minus(a1, rot(d1, x, y)), off(self.near[0]));
            let one = build_seg(pt(a1), pt(w), seg(self.kinds[0], c1, p[2], r1, p[4], self.sw[0]), by, band).ok()?;
            // Leg 2 from w to v, of half turn `beta` over the chord, the preimage's length.
            let goal = plus(v, off(self.far[1]));
            let q = minus(goal, w);
            let back = (d2.0, T::zero() - d2.1);
            let (qx, qy) = rot(back, q.0, q.1);
            let qy = qy / r2;
            let beta = self.sw[1] / 2.0;
            let long = (qx * qx + qy * qy).sqrt();
            let rad = long / k(2.0 * beta.sin().abs());
            // The centre from the chord's middle: to the left of it for a turn under half.
            let cot = k(beta.cos() / beta.sin() / 2.0);
            let (mx, my) = (T::zero() - qy * cot, qx * cot);
            let half = k(0.5);
            let (cx, cy) = (qx * half + mx, qy * half + my);
            let (cx, cy) = rot(d2, cx, cy * r2);
            let c2 = plus(plus(w, (cx, cy)), off(self.near[1]));
            let two = build_seg(pt(w), pt(v), seg(self.kinds[1], c2, rad, r2, t2, self.sw[1]), by, band).ok()?;
            return Some([one, two]);
        }
        // Leg 1 runs into the vertex, and leg 2 out of it.
        let (s, e) = (self.ph[0] - self.sw[0], self.ph[0]);
        let run = stride(self.kinds[0], p[2], r1, d1, s, e);
        let a1 = if self.kinds[0] == K::Line { minus(v, run) } else { minus(minus(v, off(self.far[0])), run) };
        let (x, y) = on(p[2], r1, s);
        let c1 = plus(minus(a1, rot(d1, x, y)), off(self.near[0]));
        let one = build_seg(pt(a1), pt(v), seg(self.kinds[0], c1, p[2], r1, p[4], self.sw[0]), by, band).ok()?;
        let (s, e) = (self.ph[1], self.ph[1] + self.sw[1]);
        let run = stride(self.kinds[1], u2, r2, d2, s, e);
        let b2 = if self.kinds[1] == K::Line { plus(v, run) } else { plus(plus(v, run), off(self.far[1])) };
        let (x, y) = on(u2, r2, s);
        let c2 = plus(minus(v, rot(d2, x, y)), off(self.near[1]));
        let two = build_seg(pt(v), pt(b2), seg(self.kinds[1], c2, u2, r2, t2, self.sw[1]), by, band).ok()?;
        Some([one, two])
    }

    fn at(&self, x: [f64; 8]) -> [f64; 8] {
        core::array::from_fn(|i| self.c[i] + x[i] * self.h[i])
    }

    fn boxed<T: Box1>(&self) -> [T; 8] {
        core::array::from_fn(|i| T::par(i, self.c[i], self.h[i]))
    }

    fn ends(&self) -> &'static [SharedEnds] {
        if self.both { &[SharedEnds::EndToStart, SharedEnds::StartToEnd] } else { &[SharedEnds::EndToStart] }
    }
}

fn back(ends: &[SharedEnds]) -> Vec<SharedEnds> {
    // Named the other way round.
    (ends.iter()).map(|e| match e { SharedEnds::EndToStart => SharedEnds::StartToEnd, _ => SharedEnds::EndToStart }).collect()
}

fn disc(rng: &mut Rng) -> V2 {
    let off = [0.0, 0.0, 0.5, 0.95][rng.below(4)];
    let t = rng.range(0.0, TAU);
    (off * t.cos(), off * t.sin())
}

fn sign(rng: &mut Rng) -> f64 { if rng.below(2) == 0 { 1.0 } else { -1.0 } }

fn draw(rng: &mut Rng, z: f64, only: u64) -> Draw {
    let both = match only { 1 => false, 2 => true, _ => rng.below(2) == 0 };
    let mut kinds = [K::Ellipse, [K::Line, K::Circle, K::Ellipse, K::Ellipse][rng.below(4)]];
    if only == 3 { kinds[1] = K::Line; }
    if only == 4 { kinds[1] = K::Ellipse; }
    let any_ratio = |rng: &mut Rng| match rng.below(5) {
        0 => rng.log_uniform(0.02, 1.0),
        1 => 1.0 + sign(rng) * rng.log_uniform(1e-10, 1e-2),
        2 => rng.log_uniform(1.0, 20.0),
        _ => rng.range(0.4, 1.7),
    };
    let size = |rng: &mut Rng| match rng.below(6) {
        0 => rng.log_uniform(30.0, 3e4) * z,
        1 => rng.log_uniform(3.0, 300.0),
        _ => rng.range(0.3, 2.0),
    };
    let (u1, r1, t1) = (size(rng), any_ratio(rng), rng.range(-PI, PI));
    let phase = |rng: &mut Rng| if rng.below(4) == 0 { [0.0, 0.5, 1.0, 1.5][rng.below(4)] * PI } else { rng.range(0.0, TAU) };
    let sweep = |rng: &mut Rng| sign(rng) * match rng.below(5) { 0 => PI, 1 => rng.range(PI, 5.5), 2 => rng.log_uniform(1e-3, 0.3), _ => rng.range(0.2, 3.0) };
    let (p1, s1) = (phase(rng), sweep(rng));
    // How wide.
    let wide = match rng.below(7) { 0 => 0.0, 1 => 3.0 * z, 2 => 1e-6, 3 => 1e-4, 4 => 1e-3, 5 => 1e-2, _ => 0.1 };
    let mut h = [0.0; 8];
    let mut moved = |rng: &mut Rng, size: f64| if rng.below(2) == 0 { wide * size.min(1.0) } else { 0.0 };
    h[0] = moved(rng, 1.0);
    h[1] = moved(rng, 1.0);
    h[2] = moved(rng, u1 / 3.0);
    h[3] = moved(rng, r1 / 3.0);
    h[4] = moved(rng, 1.0);
    let (near, far) = ([disc(rng), disc(rng)], [disc(rng), disc(rng)]);
    let tie = rng.below(2) == 0;
    // Direction in the ellipse's own axes of the run at a phase.
    let along = |r: f64, ph: f64, sw: f64| (r * ph.cos() * sw.signum()).atan2(-ph.sin() * sw.signum());
    if both {
        // Leg 2 over the same chord: the near twin's rest, a sliver or any.
        let what = if only == 4 { "rest of a near twin" } else { ["rest of a near twin", "sliver", "any lens"][rng.below(3)] };
        let tiny = |rng: &mut Rng| if only == 4 { sign(rng) * rng.log_uniform(0.1, 30.0) * z / u1.max(u1 * r1) * f64::from(rng.below(3) as u32) / 2.0 } else if rng.below(4) == 0 { 0.0 } else { sign(rng) * rng.log_uniform(1e-13, 1e-1) };
        let (r2, t2, s2) = match what {
            "any lens" => (any_ratio(rng), rng.range(-PI, PI), sweep(rng)),
            "sliver" => {
                // Back beside leg 1, as deep but for a part.
                (r1 * (1.0 + tiny(rng)), t1 + tiny(rng), -s1 * (1.0 + tiny(rng)))
            }
            _ => (r1 * (1.0 + tiny(rng)), t1 + tiny(rng), (TAU - s1.abs()) * s1.signum() * (1.0 + 0.1 * tiny(rng))),
        };
        h[6] = moved(rng, r2 / 3.0);
        h[7] = moved(rng, 1.0);
        let t2 = if tie { t2 - t1 } else { t2 };
        let s2 = if s2.abs() > 6.0 { 6.0 * s2.signum() } else { s2 };
        return Draw { what, kinds, c: [0.3, -0.2, u1, r1, t1, 1.0, r2, t2], h, ph: [p1, 0.0], sw: [s1, s2], near, far, both, tie, tie_size: false };
    }
    let what = if only == 4 { "near twin" } else { ["smooth", "folded back", "sharp", "any", "near twin"][rng.below(5)] };
    let (mut u2, mut r2, mut p2, mut s2) = (size(rng), any_ratio(rng), phase(rng), sweep(rng));
    let tie_size = what == "near twin";
    if what == "near twin" {
        kinds[1] = K::Ellipse;
        let tiny = |rng: &mut Rng| if only == 4 { sign(rng) * rng.log_uniform(0.1, 30.0) * z / u1.max(u1 * r1) * f64::from(rng.below(3) as u32) / 2.0 } else if rng.below(3) == 0 { 0.0 } else { sign(rng) * rng.log_uniform(1e-13, 1e-2) };
        u2 = 1.0 + tiny(rng);
        r2 = r1 * (1.0 + tiny(rng));
        p2 = p1;
        s2 = if rng.below(3) == 0 { -s1 * rng.range(0.1, 1.0) } else { s1.signum() * (TAU - s1.abs()) * rng.range(0.2, 0.95) };
    }
    // The run of leg 1 into the vertex, turned by.
    let into = t1 + along(r1, p1, s1);
    let turned = match what {
        "near twin" if only == 4 => sign(rng) * rng.log_uniform(0.01, 30.0) * z / u1.max(u1 * r1) * f64::from(rng.below(2) as u32),
        "smooth" | "near twin" => if rng.below(4) == 0 { 0.0 } else { sign(rng) * rng.log_uniform(1e-12, 1e-3) },
        "folded back" => PI + if rng.below(4) == 0 { 0.0 } else { sign(rng) * rng.log_uniform(1e-10, 1e-1) },
        "sharp" => (if rng.below(2) == 0 { PI } else { 0.0 }) + sign(rng) * rng.log_uniform(1e-3, 0.5),
        _ => rng.range(-PI, PI),
    };
    let r_own = match kinds[1] { K::Line => 1.0, K::Circle => 1.0, K::Ellipse => r2 };
    let t2 = match kinds[1] {
        K::Line => into + turned,
        _ if what == "near twin" && s2.signum() != s1.signum() => t1 + turned,
        _ => into + turned - along(r_own, p2, s2),
    };
    h[5] = moved(rng, u2 / 3.0);
    h[6] = moved(rng, r2 / 3.0);
    h[7] = moved(rng, 1.0);
    let t2 = if tie { t2 - t1 } else { t2 };
    Draw { what, kinds, c: [0.3, -0.2, u1, r1, t1, u2, r2, t2], h, ph: [p1, p2], sw: [s1, s2], near, far, both, tie, tie_size }
}

/// A span at `f64` as it is run, and how far a point is off it.
struct Run { c: Curve3<f64>, t: (f64, f64), at: V2, e: [V2; 2], line: bool }

impl Run {
    fn of(s: &Seg<f64>) -> Option<Self> {
        let s = span(s).ok()?;
        let c = s.carrier().clone();
        let t = s.params();
        let line = c.as_line().is_some();
        let xy = |p: geom_core::Point3<f64>| (p.x, p.y);
        if line {
            let d = c.deriv(0.0);
            return Some(Self { at: xy(c.eval(0.0)), e: [(d.x, d.y), (0.0, 0.0)], c, t, line });
        }
        let (p, d, a) = (c.eval(0.0), c.deriv(0.0), c.deriv2(0.0));
        Some(Self { at: (p.x + a.x, p.y + a.y), e: [(-a.x, -a.y), (d.x, d.y)], c, t, line })
    }
    fn point(&self, t: f64) -> V2 { let p = self.c.eval(t); (p.x, p.y) }
    /// The signed distance of `q` off the carrier to first order, and the distance to the run.
    fn off(&self, q: V2) -> (f64, bool, f64) {
        let w = (q.0 - self.at.0, q.1 - self.at.1);
        if self.line {
            let d = self.e[0];
            let s = w.0 * d.0 + w.1 * d.1;
            let side = d.0 * w.1 - d.1 * w.0;
            let beside = s >= self.t.0 && s <= self.t.1;
            return (side, beside, if beside { side.abs() } else { self.to_ends(q) });
        }
        let [p, r] = self.e;
        let det = p.0 * r.1 - p.1 * r.0;
        let a = (w.0 * r.1 - w.1 * r.0) / det;
        let b = (p.0 * w.1 - p.1 * w.0) / det;
        let f = a * a + b * b - 1.0;
        let ga = (r.1 / det, -r.0 / det);
        let gb = (-p.1 / det, p.0 / det);
        let g = (2.0 * (a * ga.0 + b * gb.0), 2.0 * (a * ga.1 + b * gb.1));
        let side = f / g.0.hypot(g.1);
        let t = b.atan2(a).rem_euclid(TAU);
        let beside = t >= self.t.0 && t <= self.t.1;
        (side, beside, if beside { side.abs() } else { side.abs().max(self.to_ends(q)) })
    }
    fn to_ends(&self, q: V2) -> f64 {
        [self.t.0, self.t.1].into_iter().map(|t| { let p = self.point(t); (p.0 - q.0).hypot(p.1 - q.1) }).fold(f64::INFINITY, f64::min)
    }
}

/// What is wrong between two that are told clear: the farthest place from every shared
/// vertex where they cross past a lobe deeper than `most`, or where they come back into the
/// zero after having stood past the escalation.
fn wrong(a: &Run, b: &Run, shared: &[V2], most: f64, band: Band) -> Option<(&'static str, f64, f64)> {
    let (z, e) = (band.zero(), band.escalate());
    let from = |q: V2| shared.iter().map(|v| (v.0 - q.0).hypot(v.1 - q.1)).fold(f64::INFINITY, f64::min);
    let long = a.t.1 - a.t.0;
    let mut ts: Vec<f64> = Vec::new();
    for k in 0..=500 {
        let s = 10f64.powf(-13.0 + 13.0 * f64::from(k) / 500.0) * 0.5;
        ts.push(a.t.0 + long * s);
        ts.push(a.t.1 - long * s);
    }
    for k in 0..=800 { ts.push(a.t.0 + long * f64::from(k) / 800.0); }
    ts.sort_by(f64::total_cmp);
    let see = |t: f64| { let q = a.point(t); let (s, on, d) = b.off(q); (t, s, on, d, from(q)) };
    let all: Vec<_> = ts.into_iter().map(see).collect();
    let mut worst: Option<(&'static str, f64, f64)> = None;
    let mut tell = |what, far: f64, by: f64| if worst.is_none_or(|w| far > w.1) { worst = Some((what, far, by)) };
    for w in all.windows(2) {
        let (p, q) = (w[0], w[1]);
        if p.2 && q.2 && p.1 * q.1 < 0.0 && p.1.abs().min(q.1.abs()) < 1e-2 {
            let (mut lo, mut hi) = (p, q);
            for _ in 0..60 {
                let m = see(0.5 * (lo.0 + hi.0));
                if m.1 * lo.1 > 0.0 { lo = m } else { hi = m }
            }
            if lo.1.abs() > 1e-6 { continue; }
            if hi.4 > e {
                // The lobe between there and the nearest shared vertex, on this leg.
                let v = [a.t.0, a.t.1].into_iter().filter(|t| from(a.point(*t)) < 3.0 * z + 1e-12)
                    .min_by(|x, y| (x - hi.0).abs().total_cmp(&(y - hi.0).abs()));
                let deep = v.map_or(f64::INFINITY, |v| {
                    (1..200).map(|k| see(hi.0 + (v - hi.0) * f64::from(k) / 200.0).1.abs()).fold(0.0, f64::max)
                });
                if deep > most { tell("crosses", hi.4, deep); }
            }
        }
    }
    // A stretch in the zero that runs to no shared end, past the escalation on both sides of it.
    let is_shared = |t: f64| from(a.point(t)) < 3.0 * z + 1e-12;
    let mut out = !is_shared(a.t.0);
    let mut pending: Option<(f64, f64)> = None;
    for s in &all {
        if s.3 > 1.5 * e {
            if let (Some(p), true) = (pending, out) { tell("comes back", p.0, p.1); }
            out = true;
            pending = None;
        } else if s.3 < 0.5 * z && out {
            pending = Some((s.4, s.3));
        }
    }
    if let (Some(p), false) = (pending, is_shared(a.t.1)) { tell("comes back", p.0, p.1); }
    worst
}

fn judge(s: &[Seg<f64>; 2], both: bool, band: Band) -> Option<(&'static str, f64, f64)> {
    let (a, b) = (Run::of(&s[0])?, Run::of(&s[1])?);
    let v2 = |p: Point2<f64>| (p.x, p.y);
    let mut shared = vec![v2(s[1].a)];
    if both { shared.push(v2(s[0].a)); }
    let size = s.iter().map(|s| (s.a.x.abs() + s.a.y.abs()).max(s.b.x.abs() + s.b.y.abs())).fold(1.0, f64::max)
        + [&a, &b].iter().map(|r| r.at.0.abs() + r.at.1.abs()).fold(0.0, f64::max);
    let most = 1.05 * band.zero() + 1e-14 * size;
    wrong(&a, &b, &shared, most, band).or_else(|| wrong(&b, &a, &shared, most, band))
}

fn whole<T: StoresFoot>(s: &[Seg<T>; 2], ends: &[SharedEnds], band: Band) -> Result<Meetings<T>, geom_brep::curve_pair::MeetRefusal<T>> {
    let v: Vec<_> = ends.iter().map(vertex).collect();
    InOnePlane::in_sketch(span(&s[0]).ok().unwrap(), span(&s[1]).ok().unwrap()).sharing(&v, band).meet(band)
}

fn names<E>(m: &Result<Meeting, E>) -> String { match m { Ok(m) => format!("{m:?}"), Err(_) => "open".into() } }

fn members(rng: &mut Rng) -> Vec<[f64; 8]> {
    let mut all = vec![[0.0; 8]];
    for _ in 0..14 { all.push(core::array::from_fn(|_| sign(rng))); }
    for _ in 0..8 { all.push(core::array::from_fn(|_| rng.range(-1.0, 1.0))); }
    all
}

fn run<T: Box1>(d: &Draw, more: &[[f64; 8]], band: Band, tally: &mut BTreeMap<String, usize>, old: bool) {
    let mut add = |k: String| *tally.entry(format!("{} {k}", T::WHO)).or_default() += 1;
    let f: Vec<_> = more.iter().map(|x| d.segs::<f64>(d.at(*x), Consistency::Decide, band)).collect();
    if f.iter().any(Option::is_none) { return add("- a member is no segment".into()); }
    let Some(s) = d.segs::<T>(d.boxed(), Consistency::ByConstruction, band) else { return add("- no segment over the box".into()) };
    let wide = if d.h.iter().any(|h| *h > band.escalate()) { "wide" } else if d.h.iter().any(|h| *h > 0.0) { "narrow" } else { "none" };
    let of = format!("{:?}-{:?} {} {wide}", d.kinds[0], d.kinds[1], d.what);
    let now = Instant::now();
    let bracket = Bracket::open();
    let met = read(&s[0], &s[1], d.ends(), band);
    let took = now.elapsed().as_secs_f64();
    let rec = bracket.finish();
    if took > 5.0 { eprintln!("SLOW {} {took:.1} s {} {d:?}", T::WHO, names(&met)); }
    let clear = matches!(met, Ok(Meeting::Clear));
    add(format!("{of}: {}", names(&met)));
    if clear && !rec.escalations.is_empty() { eprintln!("OPEN ON A CLEAR PAIR {} {d:?}", T::WHO); add("! open on a clear pair".into()); }
    // The other way named.
    let b = back(d.ends());
    let other = read(&s[1], &s[0], &b, band);
    if names(&other) != names(&met) { add(format!("! the order named: {} / {} ({of})", names(&met), names(&other))); }
    let mut bad = false;
    if clear || matches!(other, Ok(Meeting::Clear)) {
        for (x, m) in more.iter().zip(&f) {
            let m = m.as_ref().unwrap();
            if let (false, Some(w)) = (bad, judge(m, d.both, band)) { eprintln!("CLEARED AND WRONG {} {w:?} at {x:?}: {d:?}", T::WHO); bad = true; }
            let by = read(&m[0], &m[1], d.ends(), band);
            if !matches!(by, Ok(Meeting::Clear)) {
                add(format!("! clear over a box, and a member reads {}", names(&by)));
                if by.is_ok() { eprintln!("MEMBER {} reads {by:?} at {x:?}: {d:?}", T::WHO); }
            }
        }
        if bad { add("!! cleared and wrong".into()); }
    } else {
        // How many are crossed in truth.
        if f.iter().any(|m| judge(m.as_ref().unwrap(), d.both, band).is_some()) { add("(not cleared, some member crosses)".into()); }
    }
    // Whether the two are said to be of one curve, by the box and by its members.
    if d.what.contains("twin") {
        let bracket = Bracket::open();
        let by = h8::ANSWERED.load(core::sync::atomic::Ordering::Relaxed);
        let over = whole(&s, d.ends(), band);
        let by = if h8::ANSWERED.load(core::sync::atomic::Ordering::Relaxed) > by { "by the spans" } else { "by the carriers" };
        // What is left open of the one-curve question, and not of the spans' legs.
        let open = bracket.finish().escalations.iter().filter(|e| format!("{e:?}").contains("OneCurve")).count();
        if let Ok(over) = &over {
            let one = |a: &geom_brep::curve_pair::AsOne<'_, T>| matches!(a, geom_brep::curve_pair::AsOne::One { .. });
            let said = one(&over.as_one());
            let of: Vec<_> = f.iter().filter_map(|m| whole(m.as_ref().unwrap(), d.ends(), band).ok())
                .map(|m| matches!(m.as_one(), geom_brep::curve_pair::AsOne::One { .. })).collect();
            let parted = of.iter().any(|o| *o) && of.iter().any(|o| !*o);
            add(format!("~ one curve, {by}: box {said}, members {}, the question {} open", if parted { "differ" } else if of.iter().all(|o| *o) { "all one" } else { "all two" }, if open > 0 { "left" } else { "nothing" }));
            if open == 0 && of.iter().any(|o| *o != said) { eprintln!("ONE CURVE: box {said} leaves nothing open, a member says otherwise {}: {d:?}", T::WHO); }
        }
    }
    if old {
        let new = whole(&s, d.ends(), band);
        h8::set(1);
        let now = Instant::now();
        let was = whole(&s, d.ends(), band);
        let was_read = read(&s[0], &s[1], d.ends(), band);
        let took_old = now.elapsed().as_secs_f64() / 2.0;
        h8::set(0);
        let say = |m: &Result<Meetings<T>, _>| m.as_ref().map(|m| format!("{m:?}")).ok();
        let (n, w) = (say(&new), say(&was));
        let how = match (&n, &w) { (None, None) => "both open", (Some(a), Some(b)) if a == b => "the same answer", (Some(_), Some(_)) => "ANOTHER ANSWER", (Some(_), None) => "answered now, open before", _ => "OPEN NOW, answered before" };
        add(format!("= {how}"));
        if how.starts_with(char::is_uppercase) { eprintln!("{how} {}: {d:?}\n  now {n:?}\n  was {w:?}", T::WHO); }
        if names(&was_read) != names(&met) { add(format!("= read: was {}, now {}", names(&was_read), names(&met))); }
        if took > 2.0 * took_old && took > 0.02 { eprintln!("DEARER {} {took:.3} s for {took_old:.3}: {} {d:?}", T::WHO, names(&met)); add("= dearer by two".into()); }
        if let (Ok(m), Ok(n)) = (&was, &new) { if !m.took_in.is_empty() { add(format!("= the carriers took in {}, now {}", m.took_in.len(), n.took_in.len())); } }
    }
}

#[test]
fn h8_population() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (draws, seed, only, old) = (env("H8_DRAWS", 200), env("H8_SEED", 1), env("H8_KIND", 0), env("H8_OLD", 0) == 1);
    let lane = env("H8_LANE", 0);
    let mut tally = BTreeMap::new();
    let limit = env("H8_SECS", 1_000_000) as f64;
    let now = Instant::now();
    let mut done = 0;
    for k in env("H8_FROM", 0)..env("H8_FROM", 0) + draws {
        if now.elapsed().as_secs_f64() > limit { break; }
        done += 1;
        let mut rng = Rng::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(k));
        let d = draw(&mut rng, band.zero(), only);
        let more = members(&mut rng);
        if env("H8_SAY", 0) == 1 { eprintln!("{k}: {d:?}"); }
        if lane == 3 { run::<geom_core::DualInterval>(&d, &more, band, &mut tally, old); continue; }
        if lane != 2 { run::<Interval>(&d, &more, band, &mut tally, old); }
        if lane != 1 { in_session(|| run::<Sym<Interval>>(&d, &more, band, &mut tally, old)); }
    }
    for (k, n) in &tally { eprintln!("{n:6}  {k}"); }
    eprintln!("{done} draws from seed {seed}, band {:e}, {:.0} s; asked {:?}, answered {:?}", band.zero(), now.elapsed().as_secs_f64(), h8::ASKED, h8::ANSWERED);
}

/// What one reading of a corner costs by the two orders, at `Sym`: the whole of each, and
/// the dearest.
#[test]
fn h8_cost() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (draws, seed, only) = (env("H8_DRAWS", 200), env("H8_SEED", 1), env("H8_KIND", 0));
    let limit = env("H8_SECS", 1_000_000) as f64;
    let now = Instant::now();
    let mut sums: BTreeMap<String, [f64; 5]> = BTreeMap::new();
    for k in env("H8_FROM", 0)..env("H8_FROM", 0) + draws {
        if now.elapsed().as_secs_f64() > limit { break; }
        let mut rng = Rng::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(k));
        let d = draw(&mut rng, band.zero(), only);
        if d.segs::<f64>(d.c, Consistency::Decide, band).is_none() { continue; }
        if env("H8_SAY", 0) == 1 { eprintln!("{k}: {d:?}"); }
        let one = |mode: usize| {
            h8::set(mode);
            in_session(|| {
                let s = d.segs::<Sym<Interval>>(d.boxed(), Consistency::ByConstruction, band)?;
                let (was, by) = (Instant::now(), h8::ANSWERED.load(core::sync::atomic::Ordering::Relaxed));
                let met = read(&s[0], &s[1], d.ends(), band);
                let by = h8::ANSWERED.load(core::sync::atomic::Ordering::Relaxed) > by;
                Some((was.elapsed().as_secs_f64(), names(&met), by))
            })
        };
        let (Some(new), Some(old)) = (one(0), one(1)) else { continue };
        h8::set(0);
        let of = format!("{:?}-{:?} {} {}", d.kinds[0], d.kinds[1], if d.both { "both ends" } else { "one end" }, if new.2 { "by the spans" } else { "not by the spans" });
        for of in [of, "ALL".into()] {
            let e = sums.entry(of).or_default();
            e[0] += 1.0; e[1] += new.0; e[2] += old.0; e[3] = e[3].max(new.0 - old.0); e[4] = e[4].max(old.0 - new.0);
        }
        if new.1 != old.1 { eprintln!("{k}: NOW {} WAS {} {d:?}", new.1, old.1); }
        if new.0 > 0.5 && new.0 > 1.5 * old.0 { eprintln!("{k}: DEARER {:.2} s for {:.2} s, {} {d:?}", new.0, old.0, new.1); }
    }
    eprintln!("pairs, now s, was s, most lost s, most saved s, by kind (seed {seed}, band {:e})", band.zero());
    for (k, e) in &sums { eprintln!("{:6} {:9.3} {:9.3} {:9.3} {:9.3}  {k}", e[0], e[1], e[2], e[3], e[4]); }
}
