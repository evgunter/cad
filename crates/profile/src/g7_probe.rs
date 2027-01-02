//! Review probe: joints, pairs and lenses over boxes, judged by an oracle of its own.
#![allow(clippy::all, clippy::disallowed_methods, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, dead_code)]

use core::f64::consts::{PI, TAU};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol, UnitVec2};
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;

use crate::Segment;
use crate::meeting::read;
use crate::seg::{Consistency, PairRefusal, Seg, SharedEnds, build_seg};
use crate::validate::{Meeting, meeting};

type Lane = Sym<Interval>;
type V2 = (f64, f64);

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn env(name: &str, or: f64) -> f64 { std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or) }
fn in_session<R>(run: impl FnOnce() -> R) -> R {
    with_session_rules(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), run).0
}
trait Boxed: Decide + geom::StoresFoot { fn known(name: &str, c: f64, h: f64) -> Self; }
impl Boxed for Interval { fn known(_: &str, c: f64, h: f64) -> Self { if h == 0.0 { Interval::from_f64(c) } else { Interval::from_bounds(c - h, c + h) } } }
impl Boxed for Lane {
    fn known(name: &str, c: f64, h: f64) -> Self {
        if h == 0.0 { return Lane::from_f64(c); }
        Sym::param_over(ParamSymbol::new(test_utils::symbol_id(name)), Interval::from_bounds(c - h, c + h), c - h, c + h)
    }
}
fn add(p: V2, q: V2) -> V2 { (p.0 + q.0, p.1 + q.1) }
fn sub(p: V2, q: V2) -> V2 { (p.0 - q.0, p.1 - q.1) }
fn mul(p: V2, k: f64) -> V2 { (p.0 * k, p.1 * k) }
fn rot(p: V2, (c, s): V2) -> V2 { (p.0 * c - p.1 * s, p.0 * s + p.1 * c) }
fn unit(a: f64) -> V2 { (a.cos(), a.sin()) }

/// A leg from the vertex. `near`: the vertex less the carrier's point, zeros; `far`: the far stored end less the carrier's point.
#[derive(Clone, Copy, Debug)]
enum Leg {
    Line { d: V2 },
    Arc { ratio: f64, tilt: f64, at: f64, sweep: f64, near: V2, far: V2 },
}
impl Leg {
    fn seg<T: Decide>(self, v: Point2<T>, size: T, stops: bool, by: Consistency, band: Band) -> Option<Seg<T>> {
        let k = T::from_f64;
        let z = band.zero();
        let (other, segment) = match self {
            Leg::Line { d } => (Point2::new(v.x + size * k(d.0), v.y + size * k(d.1)), Segment::Line),
            Leg::Arc { ratio, tilt, at, sweep, near, far } => {
                let t = unit(tilt);
                let on = |phase: f64| { let (x, y) = unit(phase); rot((x, y * ratio), t) };
                let (p, q) = (on(at), on(at + sweep));
                let c = Point2::new(v.x - size * k(p.0) - k(near.0 * z), v.y - size * k(p.1) - k(near.1 * z));
                let o = Point2::new(c.x + size * k(q.0) + k(far.0 * z), c.y + size * k(q.1) + k(far.1 * z));
                let sweep = k(if stops { -sweep } else { sweep });
                let s = if ratio == 1.0 { Segment::Arc(Arc2 { centre: c, radius: size, sweep }) } else {
                    Segment::Ellipse(Ellipse2 { centre: c, principal: if tilt == 0.0 { UnitVec2::exact_x() } else { UnitVec2::of_angle(k(tilt)) }, semi_u: size, semi_v: size * k(ratio), sweep })
                };
                (o, s)
            }
        };
        let (a, b) = if stops { (other, v) } else { (v, other) };
        build_seg(a, b, segment, by, band).ok()
    }
    /// The carrier's own end from the vertex: as stored, or as anchored at its stored start.
    fn from(self, stops: bool, anchored: bool, z: f64) -> V2 {
        match self {
            Leg::Line { .. } => (0.0, 0.0),
            Leg::Arc { near, far, .. } => {
                let own = mul(near, -z);
                if !anchored { own } else if stops { add(own, mul(far, z)) } else { (0.0, 0.0) }
            }
        }
    }
    fn point(self, t: f64, size: f64, from: V2) -> V2 {
        match self {
            Leg::Line { d } => mul(d, t * size),
            Leg::Arc { ratio, tilt, at, sweep, .. } => {
                let h = t * sweep / 2.0;
                let (c, s) = unit(at + h);
                let chord = 2.0 * h.sin() * size;
                add(from, rot((-chord * s, chord * ratio * c), unit(tilt)))
            }
        }
    }
    /// Signed offset of `q` (from the vertex) off the carrier, and whether beside the leg (slack in param `e`).
    fn off(self, q: V2, size: f64, from: V2, slack: f64) -> (f64, bool) {
        match self {
            Leg::Line { d } => {
                let w = sub(q, from);
                let along = w.0 * d.0 + w.1 * d.1;
                (d.0 * w.1 - d.1 * w.0, along > slack && along < size - slack)
            }
            Leg::Arc { ratio, tilt, at, sweep, .. } => {
                let (c, s) = unit(tilt);
                let w = rot(sub(q, from), (c, -s));
                let w = (w.0 / size, w.1 / (size * ratio));
                let u = unit(at);
                let p = add(u, w);
                let climb = 2.0 * (p.0 / size).hypot(p.1 / (size * ratio));
                let f = w.0 * w.0 + w.1 * w.1 + 2.0 * (u.0 * w.0 + u.1 * w.1);
                let turned = (u.0 * w.1 - u.1 * w.0).atan2(1.0 + u.0 * w.0 + u.1 * w.1);
                let gone = (turned * sweep.signum()).rem_euclid(TAU);
                let e = slack / (size * ratio.min(1.0));
                (f / climb, gone > e && gone < sweep.abs() - e)
            }
        }
    }
}

/// The farthest crossing of two legs past a lobe deeper than `deep`, metres from the vertex.
fn farthest(a: Leg, b: Leg, sizes: [f64; 2], from: [V2; 2], deep: f64, slack: f64) -> f64 {
    // B walked, A implicit: steps of 3% from 1e-12 and 400 even ones.
    let mut ts: Vec<f64> = vec![0.0];
    let mut t = 1e-12; while t < 1.0 { ts.push(t); t *= 1.03; }
    ts.extend((1..=400).map(|k| f64::from(k) / 400.0));
    ts.sort_by(f64::total_cmp);
    let f = |t: f64| { let q = b.point(t, sizes[1], from[1]); let (o, beside) = a.off(q, sizes[0], from[0], slack); (o, beside, q.0.hypot(q.1)) };
    // Extremum between three samples by golden section, so a lobe inside a step is seen.
    let vals: Vec<_> = ts.iter().map(|&t| f(t)).collect();
    let mut all: Vec<(f64, (f64, bool, f64))> = ts.iter().copied().zip(vals.iter().copied()).collect();
    for k in 1..ts.len() - 1 {
        let (x, y, z) = (vals[k - 1].0, vals[k].0, vals[k + 1].0);
        if (y.abs() <= x.abs() && y.abs() <= z.abs()) && x * y > 0.0 && y * z > 0.0 {
            let (mut l, mut r) = (ts[k - 1], ts[k + 1]);
            for _ in 0..60 { let (m, n) = (l + (r - l) * 0.382, l + (r - l) * 0.618); if f(m).0 * y.signum() < f(n).0 * y.signum() { r = n } else { l = m } }
            let m = 0.5 * (l + r); all.push((m, f(m)));
        }
    }
    all.sort_by(|p, q| p.0.total_cmp(&q.0));
    let (mut most, mut far) = (all[0].1.0.abs(), 0.0f64);
    for w in all.windows(2) {
        let (p, q) = (w[0].1, w[1].1);
        if p.0 * q.0 < 0.0 && p.1 && q.1 && most > deep { far = far.max(p.2); }
        most = most.max(q.0.abs());
    }
    far
}

fn kind_of(m: &Result<Meeting, PairRefusal>) -> &'static str {
    match m { Ok(Meeting::Clear) => "clear", Ok(Meeting::Crossing) => "crossing", Ok(Meeting::Touch) => "touch", Ok(Meeting::Tangency) => "tangency", Ok(Meeting::Overlap) => "overlap", Err(PairRefusal::Unread(_)) => "unread", Err(_) => "undecided" }
}

fn draw_arc(rng: &mut Rng, z: f64, ellipse: bool) -> (Leg, f64) {
    let miss = |rng: &mut Rng, most: f64| { let u = rng.unit(); let m = [0.0, 0.5, 0.97, u][rng.below(4)] * most; let a = rng.range(0.0, TAU); mul(unit(a), m) };
    let ratio = if ellipse { [rng.range(0.3, 1.7), rng.log_uniform(0.05, 1.0)][rng.below(2)] } else { 1.0 };
    let size = match rng.below(6) { 0 => rng.log_uniform(20.0, 3e4) * z, 1 => rng.log_uniform(1e-3, 30.0), _ => rng.range(0.3, 2.0) };
    let sweep = [rng.range(0.1, 3.1), rng.range(0.1, 6.0)][rng.below(2)] * [1.0, -1.0][rng.below(2)];
    let tilt = if ellipse { [0.0, rng.range(0.0, PI)][rng.below(2)] } else { 0.0 };
    // The vertex off the carrier by up to two zeros (a stop's), the checks choose.
    let most = [0.97, 1.95][rng.below(2)];
    let near = miss(rng, most);
    let far = miss(rng, 0.97);
    (Leg::Arc { ratio, tilt, at: rng.range(0.0, TAU), sweep, near, far }, size)
}

fn box_of(rng: &mut Rng, z: f64, least: f64) -> f64 {
    match rng.below(9) { 0 => 0.0, 1 => rng.log_uniform(0.1, 30.0) * z, 2 => 1e-3, 3 => 0.01, 4 | 5 => 0.1, 6 => rng.log_uniform(z, 0.1), _ => rng.log_uniform(1e-6, 0.1) }.min(least * 0.3)
}

/// G7_KIND: 0 line/circle, 1 circle/circle, 2 line/ellipse, 3 conic/ellipse.
#[test]
#[ignore = "probe"]
fn joints() {
    let (n, kind, seed) = (env("G7_N", 300.0) as usize, env("G7_KIND", 0.0) as usize, env("G7_SEED", 1.0) as u64);
    let interval = env("G7_INTERVAL", 0.0) != 0.0;
    let orders = env("G7_ORDERS", 1.0) != 0.0;
    let smooth_only = env("G7_SMOOTH", 0.0) != 0.0;
    let band = band();
    let (z, esc) = (band.zero(), band.escalate());
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ kind as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let start = std::time::Instant::now();
    let mut drawn = 0;
    while drawn < n {
        if start.elapsed().as_secs_f64() > env("G7_SECS", 1e9) { break; }
        let third = rng.below(3) != 0; let (arc, size) = draw_arc(&mut rng, z, kind == 2 || (kind == 3 && third));
        let Leg::Arc { ratio, tilt, at, sweep, .. } = arc else { unreachable!() };
        let sg = sweep.signum();
        let way = { let (c, s) = unit(at); rot((-s * sg, ratio * c * sg), unit(tilt)) };
        let speed = way.0.hypot(way.1);
        let bend = ratio / speed.powi(3) / size * sg;
        let other_arc = kind == 1 || kind == 3;
        let (mut other, long) = if other_arc { draw_arc(&mut rng, z, kind == 3) } else { (Leg::Line { d: (0.0, 0.0) }, match rng.below(5) { 0 => rng.log_uniform(15.0, 3e4) * z, 1 => rng.log_uniform(1e-3, 30.0), _ => rng.range(0.3, 3.0) }) };
        let pose = if smooth_only { 0 } else { rng.below(3) };
        let back = [0.0, PI][rng.below(2)];
        let turn = match pose {
            0 => { let x = [0.0, rng.log_uniform(z, size), rng.log_uniform(z * 0.01, 300.0 * z), (2.0 * z * rng.unit() * size).sqrt()][rng.below(4)]; x * bend / 2.0 * [1.0, 1.0, -1.0][rng.below(3)] + back }
            1 => rng.log_uniform(1e-6, 0.5) * [1.0, -1.0][rng.below(2)] + [0.0, 0.0, PI][rng.below(3)],
            _ => rng.range(-PI, PI),
        };
        let exact = env("G7_EXACT", 0.0) != 0.0;
        let turn = if exact { 0.0 } else { turn };
        let none = (0.0, 0.0);
        let clean = |l: Leg| match l { Leg::Arc { ratio, tilt, at, sweep, .. } if exact => Leg::Arc { ratio, tilt, at, sweep, near: none, far: none }, l => l };
        let arc = clean(arc);
        other = clean(other);
        let dir = way.1.atan2(way.0) + turn;
        let d = unit(dir);
        match &mut other {
            Leg::Line { d: e } => *e = d,
            Leg::Arc { ratio, tilt, at, sweep, .. } => { let e = rot(d, unit(-*tilt)); let sg = sweep.signum(); *at = (-e.0 * sg).atan2(e.1 * sg / *ratio); }
        }
        let wide = [box_of(&mut rng, z, size), box_of(&mut rng, z, long), [0.0, 1e-3, 0.1][rng.below(3)]];
        let stops = rng.below(2) == 0;
        let far_out = if rng.below(6) == 0 && z >= 1e-9 { 1200.0 } else { 0.0 };
        let vc = (0.3 + far_out, -0.2 - far_out);
        // A table's: its members' checks decide.
        let mut members: Vec<[f64; 4]> = vec![[0.0; 4], [1.0, 1.0, 1.0, 1.0], [1.0, -1.0, 1.0, -1.0], [-1.0, 1.0, -1.0, 1.0], [-1.0, -1.0, -1.0, -1.0]];
        for _ in 0..7 { members.push([(); 4].map(|()| rng.range(-1.0, 1.0))); }
        let at_member = |m: &[f64; 4], swapped: bool| -> Option<Result<Meeting, PairRefusal>> {
            let v = Point2::new(vc.0 + m[2] * wide[2], vc.1 + m[3] * wide[2]);
            let a = arc.seg(v, size + m[0] * wide[0], stops, Consistency::Decide, band)?;
            let b = other.seg(v, long + m[1] * wide[1], !stops, Consistency::Decide, band)?;
            Some(read_way(&a, &b, stops, swapped, band))
        };
        let Some(read0) = members.iter().map(|m| at_member(m, false)).collect::<Option<Vec<_>>>() else { *tally.entry("drawn and refused by a check".into()).or_default() += 1; continue; };
        drawn += 1;
        fn over<T: Boxed>(legs: [Leg; 2], sizes: [f64; 2], wide: [f64; 3], vc: V2, stops: bool, swapped: bool, band: Band) -> Option<(&'static str, usize, bool)> {
            let v = Point2::new(T::known("x", vc.0, wide[2]), T::known("y", vc.1, wide[2]));
            let s = [T::known("size", sizes[0], wide[0]), T::known("long", sizes[1], wide[1])];
            for by in [Consistency::Decide, Consistency::ByConstruction] {
                let (Some(a), Some(b)) = (legs[0].seg(v, s[0], stops, by, band), legs[1].seg(v, s[1], !stops, by, band)) else { continue };
                let bracket = Bracket::open();
                let met = read_way(&a, &b, stops, swapped, band);
                let rec = bracket.finish(); let open = rec.escalations.len() + usize::from(rec.left_open().any());
                return Some((kind_of(&met), open, by == Consistency::Decide));
            }
            None
        }
        let ask = |swapped: bool| if interval { over::<Interval>([arc, other], [size, long], wide, vc, stops, swapped, band) } else { in_session(|| over::<Lane>([arc, other], [size, long], wide, vc, stops, swapped, band)) };
        let Some((got, open, decided)) = ask(false) else { *tally.entry("box: no segment".into()).or_default() += 1; continue; };
        let is_wide = wide[0].max(wide[1]) > esc;
        *tally.entry(format!("pose {pose} box {} {got}{}", if is_wide { "wide" } else { "thin" }, if decided { "" } else { " (constructed)" })).or_default() += 1;
        let label = || format!("seed {seed} {arc:?} size {size:e} other {other:?} long {long:e} wide {wide:?} stops {stops} far_out {far_out} decided {decided} pose {pose}");
        if got == "clear" && open > 0 { *tally.entry("CLEAR, LEFT OPEN".into()).or_default() += 1; }
        if got == "clear" && open > 0 { println!("OPEN ON CLEAR {open}: {}", label()); }
        let mut orders_got = vec![(false, got)];
        if orders {
            if let Some((g, _, _)) = ask(true) {
                if g != got { *tally.entry(format!("ORDER {got} / {g} kind {kind}")).or_default() += 1; if (g == "clear" || got == "clear") && ![g, got].iter().all(|x| ["clear", "undecided", "unread"].contains(x)) { println!("ORDER CONTRADICTS {got}/{g}: {}", label()); } }
                orders_got.push((true, g));
            }
        }
        let mut real = false;
        for (k, m) in members.iter().enumerate() {
            let sizes = [size + m[0] * wide[0], long + m[1] * wide[1]];
            let round = 1e-15 * (far_out + 3.0 + size + long);
            let past = [false, true].map(|anch| {
                let from = [arc.from(stops, anch, z), other.from(!stops, anch, z)];
                let far = farthest(arc, other, sizes, from, z * 1.01 + round, 0.0);
                far.max(farthest(other, arc, [sizes[1], sizes[0]], [from[1], from[0]], z * 1.01 + round, 0.0))
            });
            let fault = past[0].min(past[1]) > esc * 1.01;
            let maybe = past[0].max(past[1]) > esc * 1.01;
            real |= fault;
            for &(swapped, g) in &orders_got {
                if g != "clear" { continue; }
                if fault { println!("FALSE CLEAR swapped {swapped} at {m:?}: {past:?}: {}", label()); *tally.entry("FALSE CLEAR".into()).or_default() += 1; }
                else if maybe {
                    let lobe = [false, true].map(|anch| { let from = [arc.from(stops, anch, z), other.from(!stops, anch, z)]; (100..400).rev().map(|k| f64::from(k) / 100.0).find(|d| farthest(arc, other, sizes, from, z * d, 0.0) > esc) });
                    if env("G7_SHOW", 0.0) != 0.0 { println!("ONE MODEL [stored, anchored] past {past:?} deepest in zeros {lobe:?} circles {}: {}", kind < 2, label()); }
                    *tally.entry("clear, crossing by one model only".into()).or_default() += 1; }
                let r = if swapped { kind_of(&at_member(m, true).unwrap()) } else { kind_of(&read0[k]) };
                if r != "clear" { *tally.entry(format!("clear box, member {r}")).or_default() += 1; println!("MEMBER {r} swapped {swapped} at {m:?} past {past:?}: {}", label()); }
            }
        }
        if real { *tally.entry(format!("real crossing at a member, {}", if is_wide { "wide" } else { "thin" })).or_default() += 1; }
    }
    println!("TALLY kind {kind} seed {seed} eps {z:e} interval {interval} drawn {drawn} in {:.0} s", start.elapsed().as_secs_f64());
    for (k, v) in tally { println!("  {v:6}  {k}"); }
}

fn read_way<T: Decide + geom::StoresFoot>(a: &Seg<T>, b: &Seg<T>, stops: bool, swapped: bool, band: Band) -> Result<Meeting, PairRefusal> {
    // `a` stops at the vertex where `stops`, and `b` starts there.
    if swapped { read(b, a, &[if stops { SharedEnds::StartToEnd } else { SharedEnds::EndToStart }], band) }
    else { read(a, b, &[if stops { SharedEnds::EndToStart } else { SharedEnds::StartToEnd }], band) }
}

/// A corner at the arc's stop, `h` zeros outside it, with a line tangent to the arc at the box's middle.
#[test]
#[ignore = "probe"]
fn touches() {
    let band = band();
    let (z, esc) = (band.zero(), band.escalate());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut rng = Rng::from_seed(env("G7_SEED", 1.0) as u64);
    for _ in 0..env("G7_N", 300.0) as usize {
        let ratio = [1.0, 0.5, rng.range(0.3, 1.6)][rng.below(3)];
        let size = rng.range(0.4, 2.0);
        let at = rng.range(0.0, TAU);
        let h = rng.range(0.05, 0.7);
        let sweep = rng.range(0.5, 2.5) * [1.0, -1.0][rng.below(2)];
        // In the ellipse's own circle.
        let n = { let (c, s) = unit(at); let g = (c * ratio, s); let l = g.0.hypot(g.1); (g.0 / l, g.1 / l) };
        let near = mul(n, h);
        let u = unit(at);
        let w = (near.0 * z / size, near.1 * z / (size * ratio));
        let out = { let f = w.0 * w.0 + w.1 * w.1 + 2.0 * (u.0 * w.0 + u.1 * w.1); f }; // |p|^2 - 1
        let p = add(u, w);
        let r = p.0.hypot(p.1);
        // From p, toward the contact: the tangent's length is sqrt(out); angle at p between -p and the tangent: sin = 1/r.
        let side = [1.0, -1.0][rng.below(2)];
        let (sin, cos) = (1.0 / r, out.sqrt() / r);
        let inward = (-p.0 / r, -p.1 / r);
        let t = rot(inward, (cos, side * sin));
        let d = (t.0, t.1 * ratio);
        let l = d.0.hypot(d.1);
        let d = (d.0 / l, d.1 / l);
        // The arc goes the same way out of the vertex as the line, or the other.
        let arc = Leg::Arc { ratio, tilt: 0.0, at, sweep, near, far: (0.0, 0.0) };
        let other = Leg::Line { d };
        let long = rng.range(0.5, 1.5);
        let wide = [0.0, 1e-7, 1e-4, 1e-2][rng.below(4)];
        let met = in_session(|| {
            let v = Point2::new(Lane::from_f64(0.3), Lane::from_f64(-0.2));
            let (a, b) = (arc.seg(v, Lane::known("size", size, wide), true, Consistency::Decide, band).or_else(|| arc.seg(v, Lane::known("size", size, wide), true, Consistency::ByConstruction, band))?, other.seg(v, Lane::known("long", long, 0.0), false, Consistency::Decide, band)?);
            let bracket = Bracket::open();
            let met = read_way(&a, &b, true, false, band);
            let rec = bracket.finish();
            Some((kind_of(&met), rec.escalations.len()))
        });
        let Some((got, open)) = met else { *tally.entry("none".into()).or_default() += 1; continue };
        if env("G7_GAP", 0.0) != 0.0 {
            let from = arc.from(true, false, z);
            let f = |x: f64| arc.off(mul(d, x), size, from, 0.0);
            let best = (1..4000).map(|k| 1e-7 * 1.005f64.powi(k)).filter(|x| f(*x).1).map(|x| (f(x).0 / z, x)).min_by(|p, q| p.0.total_cmp(&q.0));
            println!("GAP h {h:.3} sweep {sweep:.2} least gap in zeros {best:?}; got {got} {wide:e}");
        }
        let mut members = BTreeMap::<&'static str, usize>::new();
        let mut which = vec![];
        for k in 0..60 {
            // the middle, by the last digits, and the box's ends.
            let s = match k { 0 => size, 1 => size - wide, 2 => size + wide, k => size + wide * rng.range(-1.0, 1.0) * 10f64.powi(-(k % 12)) };
            let v = Point2::new(0.3, -0.2);
            if let (Some(a), Some(b)) = (arc.seg(v, s, true, Consistency::Decide, band), other.seg(v, long, false, Consistency::Decide, band)) {
                let m = kind_of(&read_way(&a, &b, true, false, band));
                *members.entry(m).or_default() += 1;
                if m != "clear" { which.push((m, s)); }
            }
        }
        let kinds: Vec<_> = members.keys().copied().collect();
        let line = format!("ratio {} wide {wide:e}: box {got}, open {open}; members {kinds:?}", if ratio == 1.0 { "1" } else { "ellipse" });
        *tally.entry(line).or_default() += 1;
        if got == "clear" && !which.is_empty() { println!("BOX CLEAR, MEMBER NOT: {arc:?} size {size:e} {other:?} long {long} wide {wide:e} open {open}: {:?}", &which[..1]); }
    }
    let _ = esc;
    for (k, v) in tally { println!("  {v:6}  {k}"); }
}

/// Members that `f64` reads other than clear, and no real crossing: then boxes about each.
#[test]
#[ignore = "probe"]
fn about_members() {
    let band = band();
    let z = band.zero();
    let mut rng = Rng::from_seed(env("G7_SEED", 1.0) as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut asked, start) = (0, std::time::Instant::now());
    let secs = env("G7_SECS", 60.0);
    while start.elapsed().as_secs_f64() < secs {
        let kind = rng.below(3);
        let (arc, size) = draw_arc(&mut rng, z, kind == 1);
        let Leg::Arc { ratio, tilt, at, sweep, near, .. } = arc else { unreachable!() };
        let sg = sweep.signum();
        let way = { let (c, s) = unit(at); rot((-s * sg, ratio * c * sg), unit(tilt)) };
        let bend = ratio / way.0.hypot(way.1).powi(3) / size * sg;
        let h = near.0.hypot(near.1);
        let back = [0.0, PI][rng.below(2)];
        let u = rng.unit();
        let x = [(2.0 * h * z * size).sqrt() * 2.0 * u, rng.log_uniform(0.01 * z, size)][rng.below(2)];
        let turn = x * bend / 2.0 * [1.0, -1.0][rng.below(2)] + back + [0.0, rng.range(-0.3, 0.3)][rng.below(2)] * f64::from(u8::from(rng.below(3) == 0));
        let d = unit(way.1.atan2(way.0) + turn);
        let (mut other, long) = if kind == 2 { draw_arc(&mut rng, z, false) } else { (Leg::Line { d }, rng.range(0.3, 3.0)) };
        if let Leg::Arc { ratio, tilt, at, sweep, .. } = &mut other { let e = rot(d, unit(-*tilt)); let sg = sweep.signum(); *at = (-e.0 * sg).atan2(e.1 * sg / *ratio); }
        let stops = rng.below(2) == 0;
        let v = Point2::new(0.3, -0.2);
        let m = |s: f64, l: f64| Some(kind_of(&read_way(&arc.seg(v, s, stops, Consistency::Decide, band)?, &other.seg(v, l, !stops, Consistency::Decide, band)?, stops, false, band)));
        let Some(got) = m(size, long) else { continue };
        *tally.entry(format!("f64 {got}")).or_default() += 1;
        if got == "clear" || (got == "crossing" && rng.below(20) != 0) { continue; }
        let from = [false, true].map(|an| [arc.from(stops, an, z), other.from(!stops, an, z)]);
        let past = from.map(|f| farthest(arc, other, [size, long], f, z * 1.01 + 1e-15, 0.0));
        let real = past[0].min(past[1]) > band.escalate();
        for wide in [1e-15, 1e-12, 3.0 * z, 1e-6, 1e-3, 0.05] {
            let wide = wide.min(size.min(long) / 4.0);
            asked += 1;
            let boxed = in_session(|| {
                let v = Point2::new(Lane::from_f64(0.3), Lane::from_f64(-0.2));
                let s = [Lane::known("size", size, wide), Lane::known("long", long, wide)];
                for by in [Consistency::Decide, Consistency::ByConstruction] {
                    let (Some(a), Some(b)) = (arc.seg(v, s[0], stops, by, band), other.seg(v, s[1], !stops, by, band)) else { continue };
                    let bracket = Bracket::open();
                    let met = kind_of(&read_way(&a, &b, stops, false, band));
                    return Some((met, bracket.finish().escalations.len()));
                }
                None
            });
            let Some((b, open)) = boxed else { continue };
            *tally.entry(format!("about f64 {got} (real crossing {real}), kind {kind}: box {b}")).or_default() += 1;
            if b == "clear" { println!("BOX CLEAR ±{wide:e} open {open}, member f64 {got}, real {real} {past:?}: {arc:?} {size:e} {other:?} {long:e} stops {stops}"); }
        }
    }
    println!("TALLY about eps {z:e} asked {asked}");
    for (k, v) in tally { println!("  {v:6}  {k}"); }
}

/// Two segments that share no end, or both (a lens), over a box.
#[test]
#[ignore = "probe"]
fn pairs() {
    let band = band();
    let (z, esc) = (band.zero(), band.escalate());
    let seed = env("G7_SEED", 1.0) as u64;
    let ellipses = env("G7_ELL", 0.0) != 0.0;
    let mut rng = Rng::from_seed(seed ^ 0xabcdef);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let start = std::time::Instant::now();
    let mut n = 0;
    while n < env("G7_N", 300.0) as usize && start.elapsed().as_secs_f64() < env("G7_SECS", 1e9) {
        // Each: centre/start, angle, size, ratio, sweep.
        let lens = rng.below(4) == 0;
        #[derive(Clone, Copy, Debug)]
        struct S { c: V2, at: f64, size: f64, ratio: f64, sweep: f64, tilt: f64, line: bool }
        let mut one = |rng: &mut Rng| { let line = rng.below(3) == 0; let round = !ellipses || rng.below(2) == 0; let t = rng.range(0.0, PI); S { c: (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)), at: rng.range(0.0, TAU), size: rng.range(0.2, 2.0), ratio: if round { 1.0 } else { rng.range(0.3, 1.0) }, sweep: rng.range(0.2, 5.5) * [1.0, -1.0][rng.below(2)], tilt: if round { 0.0 } else { t }, line } };
        let (mut a, mut b) = (one(&mut rng), one(&mut rng));
        if lens { a.line = false; b.line = false; }
        // Near misses: put a point of b at a hair from a point of a, tangent or crossing.
        let hair = [0.0, rng.log_uniform(z, 0.1), -rng.log_uniform(z, 0.1)][rng.below(3)];
        let wide = [box_of(&mut rng, z, 0.2), box_of(&mut rng, z, 0.2), [0.0, 1e-3, 0.1][rng.below(3)]];
        let pt = |s: &S, t: f64, size: f64| -> V2 { if s.line { add(s.c, mul(unit(s.at), t * size)) } else { let (x, y) = unit(s.at + t * s.sweep); add(s.c, rot((x * size, y * size * s.ratio), unit(s.tilt))) } };
        let tan = |s: &S, t: f64| -> V2 { if s.line { unit(s.at) } else { let (c, q) = unit(s.at + t * s.sweep); let v = rot((-q, c * s.ratio), unit(s.tilt)); let l = v.0.hypot(v.1); mul(v, 1.0 / l) } };
        if !lens && hair != 0.0 { let (ta, tb) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0)); let (p, q) = (pt(&a, ta, a.size), pt(&b, tb, b.size)); let t = tan(&a, ta); let nrm = (-t.1, t.0);
            if !b.line && b.ratio == 1.0 && rng.below(2) == 0 { let o = if rng.below(2) == 0 { nrm } else { mul(nrm, -1.0) }; // tangent: centre along the normal
                b.at = (-o.1).atan2(-o.0) - tb * b.sweep; b.c = add(add(p, mul(nrm, hair)), mul(o, b.size)); }
            else { b.c = add(b.c, sub(add(p, mul(nrm, hair)), q)); } }
        // A lens: both through (-h, 0) and (h, 0).
        let (t1, t2) = (rng.range(0.1, 3.0), rng.range(-3.0, 3.0));
        fn lens_seg<T: Decide>(h: T, half: f64, ratio: f64, back: bool, v: (T, T), band: Band) -> Option<Seg<T>> {
            let k = T::from_f64;
            let r = h * k(1.0 / half.abs().sin());
            let cy = h * k(half.abs().cos() / half.abs().sin() * ratio);
            let up = half.signum();
            let (p, q) = (Point2::new(v.0 - h, v.1), Point2::new(v.0 + h, v.1));
            let c = Point2::new(v.0, v.1 - cy * k(up));
            let sw = k(-2.0 * half);
            let (from, to, sweep) = if back { (q, p, -sw) } else { (p, q, sw) };
            let s = if ratio == 1.0 { Segment::Arc(Arc2 { centre: c, radius: r, sweep }) } else { Segment::Ellipse(Ellipse2 { centre: c, principal: UnitVec2::exact_x(), semi_u: r, semi_v: r * k(ratio), sweep }) };
            build_seg(from, to, s, Consistency::Decide, band).or_else(|_| build_seg(from, to, s, Consistency::ByConstruction, band)).ok()
        }
        fn seg_of<T: Decide>(s: S, size: T, v: (T, T), band: Band) -> Option<Seg<T>> {
            let k = T::from_f64;
            let c = Point2::new(k(s.c.0) + v.0, k(s.c.1) + v.1);
            if s.line { let d = unit(s.at); return build_seg(c, Point2::new(c.x + size * k(d.0), c.y + size * k(d.1)), Segment::Line, Consistency::Decide, band).ok(); }
            let on = |t: f64| { let (x, y) = unit(s.at + t * s.sweep); let r = rot((x, y * s.ratio), unit(s.tilt)); Point2::new(c.x + size * k(r.0), c.y + size * k(r.1)) };
            let g = if s.ratio == 1.0 { Segment::Arc(Arc2 { centre: c, radius: size, sweep: k(s.sweep) }) } else { Segment::Ellipse(Ellipse2 { centre: c, principal: UnitVec2::of_angle(k(s.tilt)), semi_u: size, semi_v: size * k(s.ratio), sweep: k(s.sweep) }) };
            build_seg(on(0.0), on(1.0), g, Consistency::Decide, band).or_else(|_| build_seg(on(0.0), on(1.0), g, Consistency::ByConstruction, band)).ok()
        }
        let (r1, r2) = if ellipses { (rng.range(0.4, 1.5), 1.0) } else { (1.0, 1.0) };
        let ends: &[SharedEnds] = if lens { &[SharedEnds::EndToStart, SharedEnds::StartToEnd] } else { &[] };
        let boxed = |swapped: bool| in_session(|| {
            let v = (Lane::known("x", 0.0, wide[2]), Lane::known("y", 0.0, wide[2]));
            let (s, t) = if lens { let h = Lane::known("size", a.size, wide[0]); (lens_seg(h, t1, r1, false, v, band)?, lens_seg(h, t2, r2, true, v, band)?) } else { (seg_of(a, Lane::known("size", a.size, wide[0]), v, band)?, seg_of(b, Lane::known("long", b.size, wide[1]), (Lane::from_f64(0.0), Lane::from_f64(0.0)), band)?) };
            let bracket = Bracket::open();
            let met = if swapped { read(&t, &s, ends, band) } else { read(&s, &t, ends, band) };
            let rec = bracket.finish();
            Some((kind_of(&met), rec.left_open().any()))
        });
        let (Some((g, open)), Some((h, _))) = (boxed(false), boxed(true)) else { *tally.entry("none".into()).or_default() += 1; continue };
        n += 1;
        *tally.entry(format!("{} {g}", if lens { "lens" } else { "pair" })).or_default() += 1;
        if g != h { *tally.entry(format!("ORDER {g}/{h}")).or_default() += 1; }
        if g == "clear" && open { *tally.entry("CLEAR, LEFT OPEN".into()).or_default() += 1; }
        let label = || format!("seed {seed} lens {lens} ({t1}, {t2}) ratios {r1} {r2} {a:?} {b:?} hair {hair:e} wide {wide:?}");
        // Truth at members: signed walk of b against a's carrier, crossing with both inside.
        let mut real = false;
        for k in 0..10 {
            let m = match k { 0 => [0.0; 4], 1 => [1.0; 4], 2 => [-1.0; 4], 3 => [1.0, -1.0, 1.0, -1.0], _ => [(); 4].map(|()| rng.range(-1.0, 1.0)) };
            let crosses = if lens {
                // By symmetry of the chord: walked as f(x) = y1 - y2 over arcs, by the implicit form, away from the ends.
                let h0 = a.size + m[0] * wide[0];
                let q = |half: f64, ratio: f64, t: f64| { let r = h0 / half.abs().sin(); let cy = -half.signum() * h0 * half.abs().cos() / half.abs().sin() * ratio; let ph = PI / 2.0 * half.signum() + half * (1.0 - 2.0 * t); (r * ph.cos(), cy + r * ratio * ph.sin(), cy, r) };
                let f = |t: f64| { let p = q(t2, r2, t); let (_, _, cy, r) = q(t1, r1, 0.0); let (u, w) = (p.0 / r, (p.1 - cy) / (r * r1)); let inside = (p.1 * t1.signum()) > 0.0; (u * u + w * w - 1.0, inside, p) };
                let (mut c, mut last) = (false, f(1e-4));
                for i in 1..=4000 { let t = 1e-4 + (1.0 - 2e-4) * f64::from(i) / 4000.0; let now = f(t); if last.0 * now.0 < 0.0 && last.1 && now.1 && last.0.abs().max(now.0.abs()) > 1e-13 && (h0 - now.2.0.abs()).hypot(now.2.1) > 1e-5 { c = true; } last = now; }
                c
            } else {
                let (sa, sb) = (a.size + m[0] * wide[0], b.size + m[1] * wide[1]);
                let v = (m[2] * wide[2], m[3] * wide[2]);
                let off = |t: f64| { let p = sub(sub(pt(&b, t, sb), a.c), v); if a.line { let d = unit(a.at); (d.0 * p.1 - d.1 * p.0, { let x = d.0 * p.0 + d.1 * p.1; x > 1e-9 && x < sa - 1e-9 }) } else { let w = rot(p, unit(-a.tilt)); let (x, y) = (w.0 / sa, w.1 / (sa * a.ratio)); let g = ((y.atan2(x) - a.at) * a.sweep.signum()).rem_euclid(TAU); (x * x + y * y - 1.0, g > 1e-9 && g < a.sweep.abs() - 1e-9) } };
                let vals: Vec<_> = (0..=3000).map(|i| off(f64::from(i) / 3000.0)).collect();
                vals.windows(2).any(|w| w[0].0 * w[1].0 < 0.0 && w[0].1 && w[1].1)
            };
            real |= crosses;
            if crosses && (g == "clear" || h == "clear") { println!("FALSE CLEAR at {m:?} got {g}/{h}: {}", label()); *tally.entry("FALSE CLEAR".into()).or_default() += 1; }
        }
        if real { *tally.entry("real crossing at a member".into()).or_default() += 1; }
    }
    println!("TALLY pairs seed {seed} ell {ellipses} eps {z:e} drawn {n} in {:.0} s (esc {esc:e})", start.elapsed().as_secs_f64());
    for (k, v) in tally { println!("  {v:6}  {k}"); }
}
