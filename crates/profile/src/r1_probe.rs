//! Review probes of the order of a corner's two readings (R1). Driven by the environment.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr, missing_docs, dead_code)]

use core::f64::consts::{PI, TAU};
use std::collections::BTreeMap;
use std::time::Instant;

use geom_brep::curve_pair::{InOnePlane, SpanEnd, plane::r1};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules,
    Tol, UnitVec2,
};
use test_utils::fuzz::{self, Rng};

use crate::Segment;
use crate::meeting::{read, span};
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::Meeting;

pub(crate) type V2 = (f64, f64);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or)
}

/// A scalar with named parameters known to `c ± h`.
pub(crate) trait Lane: geom::StoresFoot {
    fn param(name: &str, c: f64, h: f64) -> Self;
    fn run<R>(f: impl FnOnce() -> R) -> R {
        f()
    }
}
impl Lane for f64 {
    fn param(_: &str, c: f64, _: f64) -> f64 {
        c
    }
}
impl Lane for Interval {
    fn param(_: &str, c: f64, h: f64) -> Self {
        Self::from_bounds(c - h, c + h)
    }
}
impl Lane for Sym<Interval> {
    fn param(name: &str, c: f64, h: f64) -> Self {
        if h == 0.0 {
            return Self::from_f64(c);
        }
        Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id(name)),
            Interval::from_bounds(c - h, c + h),
            c - h,
            c + h,
        )
    }
    fn run<R>(f: impl FnOnce() -> R) -> R {
        let budget = SymBudget { max_terms: 4096, max_degree: 128 };
        with_session_rules(budget, SymRules::shipped(), f).0
    }
}

/// The numbers of one leg. `v` are `[size, ratio, turn]`, each with its half width `h`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Leg {
    /// Along `turn`, of length `size`.
    Line,
    /// A circle where `round`. At phase `at` at the vertex, sweeping `sweep` away.
    Arc { round: bool, at: f64, sweep: f64, near: V2, far: V2 },
    /// Through both ends of the chord; the bulge's side, and whether the long way round.
    Chord { round: bool, side: f64, long: bool },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Joint {
    pub legs: [Leg; 2],
    /// Of each leg, size, ratio and turn.
    pub v: [[f64; 3]; 2],
    /// The vertex, and the chord.
    pub at: [f64; 3],
    /// How wide each is known: place, size, ratio, turn.
    pub wide: [f64; 4],
    /// Whether the first stops at the vertex.
    pub stops: bool,
}

/// Where each parameter stands in its box, -1 to 1: x, y, chord, and three a leg.
pub(crate) type Member = [f64; 9];

struct Nums<T: Real> {
    at: [T; 3],
    v: [[T; 3]; 2],
}

fn nums<T: Lane>(j: &Joint, m: Option<&Member>) -> Nums<T> {
    let [p, s, r, t] = j.wide;
    let get = |i: usize, c: f64, h: f64| match m {
        Some(m) => T::from_f64(c + m[i] * h),
        None => T::param(["x", "y", "chord", "ua", "ra", "ta", "ub", "rb", "tb"][i], c, h),
    };
    Nums {
        at: [get(0, j.at[0], p), get(1, j.at[1], p), get(2, j.at[2], s)],
        v: [0, 1].map(|k| {
            let [a, b, c] = j.v[k];
            [get(3 + 3 * k, a, s), get(4 + 3 * k, b, r), get(5 + 3 * k, c, t)]
        }),
    }
}

/// The leg as a segment at the scalar.
fn seg<T: Lane>(j: &Joint, n: &Nums<T>, k: usize, by: Consistency, band: Band) -> Option<Seg<T>> {
    let f = T::from_f64;
    let v = Point2::new(n.at[0], n.at[1]);
    let [u, ratio, turn] = n.v[k];
    let stops = j.stops == (k == 0);
    let zero = band.zero();
    let (other, segment) = match j.legs[k] {
        Leg::Line => {
            let d = UnitVec2::of_angle(turn).get();
            (Point2::new(v.x + u * d.x, v.y + u * d.y), Segment::Line)
        }
        Leg::Arc { round, at, sweep, near, far } => {
            let (w, principal) = if round { (u, UnitVec2::exact_x()) } else { (u * ratio, UnitVec2::of_angle(turn)) };
            let d = principal.get();
            let on = |phase: f64| {
                let (x, y) = (u * f(phase.cos()), w * f(phase.sin()));
                (d.x * x - d.y * y, d.y * x + d.x * y)
            };
            let (x, y) = on(at);
            let c = Point2::new(v.x - x + f(near.0 * zero), v.y - y + f(near.1 * zero));
            let (x, y) = on(at + sweep);
            let other = Point2::new(c.x + x + f(far.0 * zero), c.y + y + f(far.1 * zero));
            let sweep = f(if stops { -sweep } else { sweep });
            (
                other,
                if round {
                    Segment::Arc(Arc2 { centre: c, radius: u, sweep })
                } else {
                    Segment::Ellipse(Ellipse2 { centre: c, principal, semi_u: u, semi_v: w, sweep })
                },
            )
        }
        Leg::Chord { round, side, long } => {
            // `j.at[2]` is the half chord, along x from the vertex.
            let c = n.at[2];
            let q = Point2::new(v.x + c + c, v.y);
            let (w, principal) = if round { (u, UnitVec2::exact_x()) } else { (u * ratio, UnitVec2::of_angle(turn)) };
            let d = principal.get();
            // The half chord in the axes' own shares.
            let (a, b) = (d.x * c / u, T::zero() - d.y * c / w);
            let s2 = a * a + b * b;
            let root = (T::one() - s2).sqrt();
            let s = s2.sqrt();
            // From the middle to the centre, in the same shares; the far side from the bulge.
            let way = f(if long { side } else { -side });
            let (cx, cy) = (T::zero() - b / s * root * way, a / s * root * way);
            let (x, y) = (cx * u, cy * w);
            let centre = Point2::new(v.x + c + d.x * x - d.y * y, v.y + d.y * x + d.x * y);
            let half = s.asin();
            let whole = half + half;
            let whole = if long { f(TAU) - whole } else { whole };
            // From the vertex to the right with the bulge above is clockwise.
            let away = if side > 0.0 { T::zero() - whole } else { whole };
            let sweep = if stops { T::zero() - away } else { away };
            (
                q,
                if round {
                    Segment::Arc(Arc2 { centre, radius: u, sweep })
                } else {
                    Segment::Ellipse(Ellipse2 { centre, principal, semi_u: u, semi_v: w, sweep })
                },
            )
        }
    };
    let (a, b) = if stops { (other, v) } else { (v, other) };
    build_seg(a, b, segment, by, band).ok()
}

fn ends(j: &Joint, swapped: bool) -> Vec<SharedEnds> {
    let two = matches!(j.legs[0], Leg::Chord { .. }) || matches!(j.legs[1], Leg::Chord { .. });
    let all = [SharedEnds::EndToStart, SharedEnds::StartToEnd];
    if two {
        all.to_vec()
    } else {
        vec![all[usize::from(j.stops == swapped)]]
    }
}

/// An arc at doubles, from the stored segment: `c`, axes, phase of its start, sweep.
pub(crate) enum Curve {
    Line { a: V2, d: V2, l: f64 },
    Arc { c: V2, p: V2, u: f64, w: f64, from: f64, sweep: f64, a: V2, b: V2 },
}

impl Curve {
    fn of(a: Point2<f64>, b: Point2<f64>, s: &Segment<f64>, run: bool) -> Self {
        let (a, b) = ((a.x, a.y), (b.x, b.y));
        let arc = |c: V2, p: V2, u: f64, w: f64, sweep| {
            let d = (a.0 - c.0, a.1 - c.1);
            let (x, y) = (d.0 * p.0 + d.1 * p.1, d.1 * p.0 - d.0 * p.1);
            Self::Arc { c, p, u, w, from: (y / w).atan2(x / u), sweep, a, b }
        };
        match s {
            Segment::Line => {
                let d = (b.0 - a.0, b.1 - a.1);
                let l = d.0.hypot(d.1);
                Self::Line { a, d: (d.0 / l, d.1 / l), l }
            }
            Segment::Arc(e) => arc((e.centre.x, e.centre.y), (1.0, 0.0), e.radius, e.radius, e.sweep),
            Segment::Ellipse(e) => {
                let p = e.principal.get();
                let mut own = arc((e.centre.x, e.centre.y), (p.x, p.y), e.semi_u, e.semi_v, e.sweep);
                if run {
                    // As it is run: moved to pass through its start vertex.
                    let q = own.at(0.0, false);
                    if let Self::Arc { c, .. } = &mut own { c.0 += a.0 - q.0; c.1 += a.1 - q.1; }
                }
                own
            }
        }
    }
    /// At the share `t`, from the one end or the other.
    fn at(&self, t: f64, back: bool) -> V2 {
        let t = if back { 1.0 - t } else { t };
        match *self {
            Self::Line { a, d, l } => (a.0 + d.0 * l * t, a.1 + d.1 * l * t),
            Self::Arc { c, p, u, w, from, sweep, .. } => {
                let (s, k) = (from + sweep * t).sin_cos();
                let (x, y) = (u * k, w * s);
                (c.0 + p.0 * x - p.1 * y, c.1 + p.1 * x + p.0 * y)
            }
        }
    }
    /// The distance of `q`, with a side where its foot is on the span, and `NAN` for none.
    fn off(&self, q: V2) -> (f64, f64) {
        match *self {
            Self::Line { a, d, l } => {
                let e = (q.0 - a.0, q.1 - a.1);
                let (x, y) = (e.0 * d.0 + e.1 * d.1, e.1 * d.0 - e.0 * d.1);
                if (0.0..=l).contains(&x) { (y.abs(), y) } else { ((x - x.clamp(0.0, l)).hypot(y), f64::NAN) }
            }
            Self::Arc { c, p, u, w, from, sweep, a, b } => {
                let e = (q.0 - c.0, q.1 - c.1);
                let (x, y) = (e.0 * p.0 + e.1 * p.1, e.1 * p.0 - e.0 * p.1);
                // The foot by Newton from the anomaly, good near the curve.
                let mut t = (y / w).atan2(x / u);
                for _ in 0..30 {
                    let (s, k) = t.sin_cos();
                    let (dx, dy) = (x - u * k, y - w * s);
                    let (gx, gy) = (-u * s, w * k);
                    let f = dx * gx + dy * gy;
                    let df = -(gx * gx + gy * gy) + dx * (-u * k) + dy * (-w * s);
                    let step = if df < 0.0 { f / df } else { -f / (gx * gx + gy * gy) };
                    let step = step.clamp(-0.3, 0.3);
                    t -= step;
                    if step.abs() < 1e-17 { break; }
                }
                let (s, k) = t.sin_cos();
                let n = (k / u, s / w);
                let (dx, dy) = (x - u * k, y - w * s);
                let side = (dx * n.0 + dy * n.1).signum();
                let gone = ((t - from) * sweep.signum()).rem_euclid(TAU);
                let ends = (q.0 - a.0).hypot(q.1 - a.1).min((q.0 - b.0).hypot(q.1 - b.1));
                if gone <= sweep.abs() { let d = dx.hypot(dy); (d.min(ends), side * d) } else { (ends, f64::NAN) }
            }
        }
    }
}

/// **How far from every shared vertex the two meet again, past a lobe deeper than `most`**:
/// where the one changes sides of the other, or comes within `near` of it. Zero for nowhere.
fn again(a: &Curve, b: &Curve, backs: &[bool], verts: &[V2], most: f64, near: f64) -> f64 {
    let away = |q: V2| verts.iter().map(|v| (q.0 - v.0).hypot(q.1 - v.1)).fold(f64::INFINITY, f64::min);
    let mut far = 0.0_f64;
    for &back in backs {
        let top = if backs.len() > 1 { 0.5 } else { 1.0 };
        const N: i32 = 700;
        let share = |i: i32| {
            // A log run to a fiftieth, and then even.
            if i < 300 { top * 10f64.powf(-12.0 + 10.3 * f64::from(i) / 300.0) } else { top * (0.02 + 0.98 * f64::from(i - 300) / f64::from(N - 300)) }
        };
        let look = |t: f64| { let q = b.at(t, back); let (d, s) = a.off(q); (d, s, away(q), t) };
        let mut deep = 0.0_f64;
        let mut row: Vec<(f64, f64, f64, f64)> = Vec::new();
        for i in 0..=N {
            let h = look(share(i).min(1.0));
            let n = row.len();
            if let Some(&l) = row.last() {
                if l.1 * h.1 < 0.0 && deep > most && h.0.min(l.0) < (h.3 - l.3).abs() * 50.0 {
                    // Bisect to the crossing.
                    let (mut x, mut y) = (l, h);
                    for _ in 0..60 { let m = look((x.3 + y.3) / 2.0); if m.1 * x.1 < 0.0 { y = m } else { x = m } }
                    if y.0 < near.max(most) { far = far.max(y.2); }
                }
                if n >= 2 && row[n - 2].0 >= l.0 && l.0 <= h.0 && deep > most {
                    let (mut x, mut y) = (row[n - 2].3, h.3);
                    for _ in 0..60 {
                        let (p, q) = (x + (y - x) / 3.0, y - (y - x) / 3.0);
                        if look(p).0 < look(q).0 { y = q } else { x = p }
                    }
                    let m = look((x + y) / 2.0);
                    if m.0 < near { far = far.max(m.2); }
                }
            }
            deep = deep.max(h.0.min(h.2));
            row.push(h);
        }
        // The far end.
        if backs.len() == 1 { let h = look(1.0); if h.0 < near && deep > most { far = far.max(h.2); } }
    }
    far
}

fn raw(s: &Seg<f64>) -> Segment<f64> {
    use crate::seg::SegKind;
    match &s.kind { SegKind::Line => Segment::Line, SegKind::Arc(g) => Segment::Arc(g.arc), SegKind::Ellipse(g) => Segment::Ellipse(g.ellipse) }
}

/// Whether the member's two legs meet again past the escalation, by both readings of who is walked.
pub(crate) fn meets_again(j: &Joint, one: &Seg<f64>, two: &Seg<f64>, band: Band) -> f64 {
    // A meeting that the curves as stored have and as run have not is made by what the ends are
    // off by: the nearer of the two's is told.
    [false, true].map(|run| again_as(j, one, two, run, band)).into_iter().fold(f64::INFINITY, f64::min)
}

fn again_as(j: &Joint, one: &Seg<f64>, two: &Seg<f64>, run: bool, band: Band) -> f64 {
    let (a, b) = (Curve::of(one.a, one.b, &raw(one), run), Curve::of(two.a, two.b, &raw(two), run));
    let es = ends(j, false);
    let mut verts = Vec::new();
    let (mut ba, mut bb) = (Vec::new(), Vec::new());
    for e in &es {
        match e {
            SharedEnds::EndToStart => { verts.push((one.b.x, one.b.y)); ba.push(true); bb.push(false); }
            SharedEnds::StartToEnd => { verts.push((one.a.x, one.a.y)); ba.push(false); bb.push(true); }
        }
    }
    let size = 4.0 + j.at[0].abs() + j.v[0][0] + j.v[1][0];
    let most = 2.5 * band.zero() + 40.0 * f64::EPSILON * size;
    let near = 0.9 * band.zero();
    again(&a, &b, &bb, &verts, most, near).max(again(&b, &a, &ba, &verts, most, near))
}

/// A joint drawn. `force` a kind: 0 smooth, 1 nearly smooth, 2 sharp, 3 folded back, 4 any,
/// 5 two arcs on a chord, 6 an arc and its chord, 7 an ellipse and its near twin, 8 a small circle stored as an ellipse
/// beside its circle.
pub(crate) fn drawn(rng: &mut Rng, kind: usize, widths: &[f64], band: Band) -> Joint {
    let zero = band.zero();
    let sign = |rng: &mut Rng| if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let pick = |rng: &mut Rng| widths[rng.below(widths.len())];
    let w = pick(rng);
    let mut wide = [0.0; 4];
    let mask = 1 + rng.below(15);
    for (i, h) in wide.iter_mut().enumerate() { if mask >> i & 1 == 1 { *h = w; } }
    let size = |rng: &mut Rng| match rng.below(5) { 0 => rng.log_uniform(30.0, 3e4) * zero, 1 => rng.range(5.0, 60.0), _ => rng.range(0.3, 2.0) };
    let ratio = |rng: &mut Rng| match rng.below(5) { 0 => rng.log_uniform(0.01, 0.3), 1 => 1.0 + sign(rng) * rng.log_uniform(1e-12, 0.1), _ => rng.range(0.3, 1.7) };
    let miss = |rng: &mut Rng| { let o = [0.0, 0.0, 0.5, 0.95][rng.below(4)]; let (s, c) = rng.range(0.0, TAU).sin_cos(); (o * c, o * s) };
    let at = [rng.range(-2.0, 2.0), rng.range(-2.0, 2.0), rng.range(0.1, 1.0)];
    let stops = rng.below(2) == 0;
    if (5..=8).contains(&kind) && !(kind >= 7 && rng.below(2) == 0) {
        let c = at[2];
        let one = |rng: &mut Rng, round: bool| {
            let u = if rng.below(4) == 0 { c } else { c * rng.range(1.02, 2.5) };
            let r = if round { 1.0 } else { rng.range(0.4, 1.6) };
            // The chord has to fit: along x for a slender one.
            let t = if r * u < c || rng.below(3) == 0 { 0.0 } else { rng.range(0.0, PI) };
            (Leg::Chord { round, side: sign(rng), long: rng.below(4) == 0 }, [u, r, t])
        };
        let (a, va) = one(rng, false);
        let round = rng.below(3) == 0;
        let (mut b, mut vb) = if kind == 6 { (Leg::Line, [2.0 * c, 1.0, 0.0]) } else { one(rng, round) };
        if kind == 7 {
            let by = |rng: &mut Rng| sign(rng) * [0.0, rng.log_uniform(0.1, 1e4) * zero, rng.log_uniform(1e-6, 0.05)][rng.below(3)];
            vb = [va[0] * (1.0 + by(rng)), va[1] * (1.0 + by(rng)), va[2] + by(rng)];
            let Leg::Chord { side, long, .. } = a else { unreachable!() };
            b = if rng.below(2) == 0 { Leg::Chord { round: false, side: -side, long: !long } } else { Leg::Chord { round: false, side, long } };
        }
        if kind == 8 { vb = [va[0], 1.0, 0.0]; b = match b { Leg::Chord { side, long, .. } => Leg::Chord { round: true, side, long }, l => l }; }
        let va = if kind == 8 { [va[0], 1.0, va[2]] } else { va };
        // A chord's line is as long as its box.
        if kind == 6 { wide[1] = 0.0; wide[3] = 0.0; }
        return Joint { legs: [a, b], v: [va, vb], at, wide, stops };
    }
    let arc = |rng: &mut Rng, round: bool| {
        let (u, r, t) = (size(rng), if round { 1.0 } else { ratio(rng) }, if rng.below(2) == 0 || round { 0.0 } else { rng.range(0.0, PI) });
        let leg = Leg::Arc { round, at: rng.range(0.0, TAU), sweep: sign(rng) * [rng.range(0.3, 3.0), rng.range(3.0, 6.0)][usize::from(rng.below(4) == 0)], near: miss(rng), far: miss(rng) };
        (leg, [u, r, t])
    };
    let (a, va) = arc(rng, false);
    let Leg::Arc { at: p, sweep, .. } = a else { unreachable!() };
    // Its way out.
    let (s, c) = p.sin_cos();
    let out = (-s * sweep.signum(), va[1] * c * sweep.signum());
    let bend = va[1] / out.0.hypot(out.1).powi(3) / va[0] * sweep.signum();
    let out = out.1.atan2(out.0) + va[2];
    let turn = match kind {
        0 => PI,
        1 => PI + rng.log_uniform(zero, 0.1) * sign(rng),
        2 => rng.log_uniform(1e-4, 0.5) * sign(rng),
        3 => rng.log_uniform(zero, va[0] / 3.0) * bend / 2.0 * if rng.below(4) == 0 { -1.0 } else { 1.0 },
        _ => rng.range(-PI, PI),
    };
    let d = out + turn;
    let (b, vb) = if kind >= 7 {
        // The other way on from the vertex on a near twin, or along it.
        let by = |rng: &mut Rng| sign(rng) * [0.0, rng.log_uniform(0.1, 1e4) * zero, rng.log_uniform(1e-6, 0.05)][rng.below(3)];
        let on = if rng.below(2) == 0 { -sweep.signum() } else { sweep.signum() };
        let v = [va[0] * (1.0 + by(rng)), va[1] * (1.0 + by(rng)), va[2] + by(rng)];
        (Leg::Arc { round: false, at: p, sweep: on * rng.range(0.3, 3.0), near: miss(rng), far: miss(rng) }, v)
    } else if rng.below(2) == 0 {
        (Leg::Line, [size(rng), 1.0, d])
    } else {
        let round = rng.below(2) == 0;
        let (mut b, vb) = arc(rng, round);
        if let Leg::Arc { at, sweep, .. } = &mut b {
            let (s, c) = (d - vb[2]).sin_cos();
            *at = (-c * sweep.signum()).atan2(s * sweep.signum() / vb[1]);
        }
        (b, vb)
    };
    let least = (va[0] * va[1].min(1.0)).min(vb[0] * if matches!(b, Leg::Line) { 1.0 } else { vb[1].min(1.0) });
    for h in &mut wide[1..3] { *h = h.min(least / 4.0); }
    wide[2] = wide[2].min(va[1].min(vb[1]) / 4.0);
    Joint { legs: [a, b], v: [va, vb], at, wide, stops }
}

pub(crate) fn members(rng: &mut Rng, n: usize) -> Vec<Member> {
    (0..n).map(|i| core::array::from_fn(|_| if i == 0 { 0.0 } else if i < 2 * n / 3 { [1.0, -1.0][rng.below(2)] } else { rng.range(-1.0, 1.0) })).collect()
}

/// The pair over the box, by the mode: the profile's answer, its record, what the order did, and how long.
fn over<T: Lane>(j: &Joint, by: Consistency, mode: u8, swapped: bool, band: Band) -> Option<(Result<Meeting, String>, Recorded, u8, f64)> {
    T::run(|| {
        let n = nums::<T>(j, None);
        let (a, b) = (seg(j, &n, 0, by, band)?, seg(j, &n, 1, by, band)?);
        r1::set(mode);
        if let Ok(p) = std::env::var("R1_CUR") { let _ = std::fs::write(p, format!("mode {mode} swapped {swapped} {j:?}")); }
        let from = Instant::now();
        let bracket = Bracket::open();
        let got = if swapped { read(&b, &a, &ends(j, true), band) } else { read(&a, &b, &ends(j, false), band) };
        let rec = bracket.finish();
        r1::set(0);
        Some((got.map_err(|e| format!("{e:?}").chars().take(110).collect()), rec, r1::told(), from.elapsed().as_secs_f64()))
    })
}

fn whole<T: Lane>(j: &Joint, by: Consistency, mode: u8, swapped: bool, band: Band) -> Option<(Result<(String, usize, usize), String>, Recorded)> {
    T::run(|| {
        let n = nums::<T>(j, None);
        let (a, b) = (seg(j, &n, 0, by, band)?, seg(j, &n, 1, by, band)?);
        let (a, b) = if swapped { (b, a) } else { (a, b) };
        let vs: Vec<_> = ends(j, swapped).iter().map(|e| match e { SharedEnds::EndToStart => (SpanEnd::Stop, SpanEnd::Start), SharedEnds::StartToEnd => (SpanEnd::Start, SpanEnd::Stop) }).collect();
        r1::set(mode);
        let bracket = Bracket::open();
        let met = InOnePlane::in_sketch(span(&a).ok()?, span(&b).ok()?).sharing(&vs, band).meet(band);
        let rec = bracket.finish();
        r1::set(0);
        Some((met.map(|m| (format!("{m:?}"), m.took_in.len(), m.points.len())).map_err(|e| format!("{:?}", e.fault)), rec))
    })
}

fn kinds() -> Vec<usize> {
    std::env::var("R1_KINDS").map_or((0..9).collect(), |s| s.split(',').map(|x| x.parse().unwrap()).collect())
}

fn sound<T: Lane>() {
    let band = band();
    let e = band.escalate();
    let mut rng = fuzz::start("r1-sound");
    let n = env("R1_N", 2000.0) as usize;
    let widths = [0.0, 3.0 * band.zero(), 1e-6, 1e-4, 1e-3, 1e-2, 1e-1];
    let (mut tally, mut wrong, mut apart) = (BTreeMap::<(usize, String), [usize; 5]>::new(), 0, 0);
    let ks = kinds();
    let from = Instant::now();
    for i in 0..n {
        if from.elapsed().as_secs_f64() > env("R1_SECS", 1e9) { eprintln!("stopped at {i}"); break; }
        let kind = ks[i % ks.len()];
        let j = drawn(&mut rng, kind, &widths, band);
        let ms = members(&mut rng, 12);
        let w = j.wide.iter().copied().fold(0.0, f64::max);
        let row = tally.entry((kind, format!("{:>7.0e}", widths.iter().rev().find(|x| **x <= w * 1.0000001).unwrap()))).or_default();
        row[0] += 1;
        let swapped = rng.below(2) == 0;
        let Some((got, rec, told, took)) = over::<T>(&j, Consistency::ByConstruction, env("R1_AS", 2.0) as u8, swapped, band) else { continue };
        row[1] += 1;
        if took > 2.0 { eprintln!("slow {took:.1} s, told {told}: {j:?}"); }
        let clear = matches!(got, Ok(Meeting::Clear));
        row[2] += usize::from(told > 0);
        row[3] += usize::from(clear);
        if clear && !rec.escalations.is_empty() { eprintln!("clear and open: {j:?}: {:?}", rec.escalations); }
        let mut met = false;
        for m in &ms {
            let n = nums::<f64>(&j, Some(m));
            let (Some(a), Some(b)) = (seg(&j, &n, 0, Consistency::Decide, band), seg(&j, &n, 1, Consistency::Decide, band)) else { continue };
            let far = meets_again(&j, &a, &b, band);
            if far > e * 1.01 { met = true; }
            if clear && far > e * 1.01 {
                wrong += 1;
                eprintln!("WRONG {}: cleared, and meets {far:e} away at {m:?}: kind {kind} {j:?}", T::NAME);
            }
            if clear {
                let own = read(&a, &b, &ends(&j, false), band);
                if !matches!(own, Ok(Meeting::Clear)) { apart += 1; eprintln!("MEMBER {}: {own:?} at {m:?}, kind {kind} {j:?}", T::NAME); break; }
            }
        }
        row[4] += usize::from(met);
    }
    eprintln!("{} eps {:e}: wrong {wrong}, member otherwise {apart}. [drawn, built, asked first, cleared, meets again]", T::NAME, band.zero());
    for (k, v) in tally { eprintln!("  {k:?} {v:?}"); }
}

#[test]
fn r1_sound_interval() { sound::<Interval>(); }
#[test]
fn r1_sound_sym() { sound::<Sym<Interval>>(); }

fn short(r: &Result<Meeting, String>) -> String {
    match r { Ok(m) => format!("{m:?}"), Err(e) => e.chars().take(46).collect() }
}

/// The order on and off, whole.
fn alike<T: Lane>() {
    let band = band();
    let mut rng = fuzz::start("r1-alike");
    let n = env("R1_N", 300.0) as usize;
    let widths = [0.0, 3.0 * band.zero(), 1e-4, 1e-3, 1e-2, 1e-1];
    let ks = kinds();
    let from = Instant::now();
    let mut tally = BTreeMap::<String, usize>::new();
    let (mut on, mut off) = ([0.0; 3], [0.0; 3]);
    let mut worst = (0.0, String::new());
    let mut tick = 30.0;
    for i in 0..n {
        if from.elapsed().as_secs_f64() > env("R1_SECS", 1e9) { eprintln!("stopped at {i}"); break; }
        if from.elapsed().as_secs_f64() > tick {
            tick += 30.0;
            eprintln!("TICK {i}: on {on:?} off {off:?}");
            for (k, v) in &tally { eprintln!("T {v:>6}  {k}"); }
        }
        let kind = ks[i % ks.len()];
        let j = drawn(&mut rng, kind, &widths, band);
        let by = Consistency::ByConstruction;
        let Some((a, ra, told, ta)) = over::<T>(&j, by, 0, false, band) else { continue };
        let Some((b, _, _, tb)) = over::<T>(&j, by, 1, false, band) else { continue };
        let Some((c, rc, tc, _)) = over::<T>(&j, by, 0, true, band) else { continue };
        if ta.max(tb) > 5.0 { eprintln!("LONG on {ta:.1} s, off {tb:.1} s, told {told}, {} | {}: kind {kind} {j:?}", short(&a), short(&b)); }
        on[usize::from(told)] += ta;
        off[usize::from(told)] += tb;
        if ta - tb > worst.0 { worst = (ta - tb, format!("{ta:.2} s for {tb:.2}, told {told}, kind {kind} {j:?}")); }
        *tally.entry(format!("told {told}: on {} | off {}", short(&a), short(&b))).or_default() += 1;
        if told != tc || short(&a) != short(&c) { *tally.entry(format!("ORDER told {told}/{tc}: {} | swapped {}", short(&a), short(&c))).or_default() += 1; }
        if told == 2 && tc == 2 && ra.verdicts.len() != rc.verdicts.len() { *tally.entry("ORDER record".into()).or_default() += 1; }
        if told == 2 {
            let (Some((x, rx)), Some((y, ry))) = (whole::<T>(&j, by, 0, false, band), whole::<T>(&j, by, 1, false, band)) else { continue };
            match (&x, &y) {
                (Ok(x), Ok(y)) if x == y => {
                    *tally.entry("WHOLE same".into()).or_default() += 1;
                    if rx.verdicts != ry.verdicts { *tally.entry("WHOLE same, verdicts differ".into()).or_default() += 1; }
                    if rx.escalations.len() != ry.escalations.len() { *tally.entry(format!("WHOLE same, open {} for {}", rx.escalations.len(), ry.escalations.len())).or_default() += 1; }
                }
                (Ok(x), Ok(y)) => { *tally.entry(format!("WHOLE differ: took_in {} for {}, points {} for {}", x.1, y.1, x.2, y.2)).or_default() += 1; eprintln!("DIFFER {j:?}\n  {x:?}\n  {y:?}"); }
                (Ok(_), Err(f)) => { *tally.entry(format!("WHOLE on, off refuses {}", f.chars().take(40).collect::<String>())).or_default() += 1; }
                (Err(f), _) => { eprintln!("REFUSED {f} {j:?}"); }
            }
            if !matches!(b, Ok(Meeting::Clear)) && b.is_ok() { eprintln!("ANSWER MOVED {a:?} for {b:?} {j:?}"); }
        }
    }
    eprintln!("{}: time on {on:?}, off {off:?} by told; worst {worst:?}", T::NAME);
    for (k, v) in tally { eprintln!("  {v:>6}  {k}"); }
}

#[test]
fn r1_alike_interval() { alike::<Interval>(); }
#[test]
fn r1_alike_sym() { alike::<Sym<Interval>>(); }

/// A drawn loop: its corners, and of each side how it bulges (`0` a line) and whether it is
/// a circle's half, each with how far it is known.
#[derive(Clone, Debug)]
struct Loop {
    corners: Vec<V2>,
    bulge: Vec<(f64, bool)>,
    wide: [f64; 2],
}

fn stated<T: Lane>(l: &Loop, m: Option<(f64, f64, f64)>) -> crate::ProfileLoop<T> {
    let f = T::from_f64;
    let get = |name: &str, c: f64, h: f64, at: fn((f64, f64, f64)) -> f64| m.map_or_else(|| T::param(name, c, h), |m| f(c + at(m) * h));
    let tall = get("tall", 1.0, l.wide[0], |m| m.0);
    let (x, y) = (get("x", 0.0, l.wide[1], |m| m.1), get("y", 0.0, l.wide[1], |m| m.2));
    let n = l.corners.len();
    // The first corner moves, and every bulge is scaled.
    let at = |i: usize| { let (a, b) = l.corners[i % n]; if i % n == 0 { Point2::new(f(a) + x, f(b) + y) } else { Point2::new(f(a), f(b)) } };
    crate::RawLoop::new((0..n).map(|i| {
        let (a, b) = (at(i), at(i + 1));
        let (high, round) = l.bulge[i];
        let sweep = f(PI * high.signum());
        let half = (b - a) * f(0.5);
        let centre = a + half;
        let s = if high == 0.0 { Segment::Line } else if round {
            Segment::Arc(Arc2 { centre, radius: half.norm(), sweep })
        } else {
            Segment::Ellipse(Ellipse2 { centre, principal: UnitVec2::normalized(b - a), semi_u: half.norm(), semi_v: tall * f(high.abs()), sweep })
        };
        (a, s)
    }))
}

/// A guided validation over a box of a loop, by the record of its member at `f64`: the order on
/// and off, its log against the member's.
fn guided<T: Lane>() {
    use crate::{validate::PINNED_UNDER_GUIDANCE, Profile, SketchPlane};
    let band = band();
    let mut rng = fuzz::start("r1-guided");
    let n = env("R1_N", 300.0) as usize;
    let from = Instant::now();
    let mut tally = BTreeMap::<String, usize>::new();
    for i in 0..n {
        if from.elapsed().as_secs_f64() > env("R1_SECS", 1e9) { eprintln!("stopped at {i}"); break; }
        let k = 2 + rng.below(3);
        let turn = rng.range(0.0, TAU);
        let corners: Vec<V2> = (0..k).map(|i| { let (s, c) = (turn + TAU * (i as f64 + rng.range(-0.25, 0.25)) / k as f64).sin_cos(); let r = rng.range(0.7, 2.0); (r * c, r * s) }).collect();
        let mut bulge: Vec<(f64, bool)> = (0..k).map(|_| match rng.below(3) { 0 => (0.0, false), 1 => (if rng.below(4) == 0 { -1.0 } else { 1.0 } * rng.range(0.1, 1.2), false), _ => (1.0, rng.below(3) == 0) }).collect();
        if k == 2 { bulge[0] = (rng.range(0.1, 1.5), false); }
        if !bulge.iter().any(|b| b.0 != 0.0 && !b.1) { bulge[0] = (0.4, false); }
        let ws = [0.0, 3.0 * band.zero(), 1e-4, 1e-3, 1e-2, 1e-1];
        let l = Loop { corners, bulge, wide: [ws[rng.below(6)], ws[rng.below(6)]] };
        let m = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        for m in [(0.0, 0.0, 0.0), m] {
            let tol = Tol::witness();
            let own = Profile::new(SketchPlane::<f64>::xy(), vec![stated::<f64>(&l, Some(m))]);
            let b = Bracket::open();
            let rec = own.validate_recording(tol);
            let log = b.finish();
            let Ok((_, structure)) = rec else {
                // No member that is refused may be held by a box that is not.
                for mode in [0, 1] {
                    r1::set(mode);
                    let ok = T::run(|| { let b = Bracket::open(); let r = Profile::new(SketchPlane::<T>::xy(), vec![stated::<T>(&l, None)]).validate(tol).is_ok(); (r, b.finish().escalations.len()) });
                    r1::set(0);
                    *tally.entry(format!("member refused; box stands {ok:?}, order {mode}")).or_default() += 1;
                    if ok == (true, 0) { eprintln!("UNSOUND order {mode}: {l:?} at {m:?}: {rec:?}"); }
                }
                continue;
            };
            let want: Vec<_> = log.verdicts.iter().filter(|v| !PINNED_UNDER_GUIDANCE.contains(&v.predicate)).copied().collect();
            let out: Vec<_> = [0u8, 1].into_iter().map(|mode| {
                r1::set(mode);
                let got = T::run(|| {
                    let b = Bracket::open();
                    let r = Profile::new(SketchPlane::<T>::xy(), vec![stated::<T>(&l, None)]).validate_guided(tol, &structure);
                    let log = b.finish();
                    let same = log.verdicts.iter().copied().collect::<Vec<_>>() == want;
                    (r.map(|_| ()).map_err(|e| format!("{e:?}").chars().take(40).collect::<String>()), log.escalations.len(), same)
                });
                r1::set(0);
                got
            }).collect();
            *tally.entry(format!("on {:?} | off {:?}", out[0], out[1])).or_default() += 1;
            if out[0] != out[1] { eprintln!("GUIDED on {:?} off {:?}: {l:?} at {m:?}", out[0], out[1]); }
        }
    }
    eprintln!("{} guided: [result, open, log as the member's]", T::NAME);
    for (k, v) in tally { eprintln!("  {v:>6}  {k}"); }
}
#[test]
fn r1_guided_interval() { guided::<Interval>(); }
#[test]
fn r1_guided_sym() { guided::<Sym<Interval>>(); }

/// A pair that the spans answer over a box, against each member's own answer by the carriers:
/// the record of `InOnePlane::meet`, which holds the whole answer, and not the profile's reading of it.
fn member<T: Lane>() {
    let band = band();
    let mut rng = fuzz::start("r1-member");
    let widths = [0.0, 3.0 * band.zero(), 1e-4, 1e-3, 1e-2, 1e-1];
    let (ks, from) = (kinds(), Instant::now());
    let mut tally = BTreeMap::<String, usize>::new();
    let mut i = 0;
    while from.elapsed().as_secs_f64() < env("R1_SECS", 60.0) {
        i += 1;
        let j = drawn(&mut rng, ks[i % ks.len()], &widths, band);
        let ms = members(&mut rng, 9);
        let Some((Ok(x), rx)) = whole::<T>(&j, Consistency::ByConstruction, 2, false, band) else { continue };
        *tally.entry("boxes".into()).or_default() += 1;
        for m in &ms {
            let n = nums::<f64>(&j, Some(m));
            let (Some(a), Some(b)) = (seg(&j, &n, 0, Consistency::Decide, band), seg(&j, &n, 1, Consistency::Decide, band)) else { continue };
            let vs: Vec<_> = ends(&j, false).iter().map(|e| match e { SharedEnds::EndToStart => (SpanEnd::Stop, SpanEnd::Start), SharedEnds::StartToEnd => (SpanEnd::Start, SpanEnd::Stop) }).collect();
            let bracket = Bracket::open();
            let met = InOnePlane::in_sketch(span(&a).unwrap(), span(&b).unwrap()).sharing(&vs, band).meet(band);
            let rec = bracket.finish();
            let what = match &met {
                Ok(m) if rec.verdicts == rx.verdicts => format!("member answers alike, took_in {}", m.took_in.len()),
                Ok(m) => format!("member ANSWERS OTHERWISE: took_in {} for {}, points {} for {}", m.took_in.len(), x.1, m.points.len(), x.2),
                Err(e) => format!("member REFUSES {:?}", e.fault).chars().take(60).collect(),
            };
            if what.contains("OTHERWISE") || what.contains("REFUSES") { eprintln!("{what}: box open {} at {m:?} {j:?}", rx.escalations.len()); }
            *tally.entry(what).or_default() += 1;
        }
    }
    for (k, v) in tally { eprintln!("  {v:>6}  {k}"); }
}
#[test]
fn r1_member_interval() { member::<Interval>(); }
#[test]
fn r1_member_sym() { member::<Sym<Interval>>(); }

/// What each order costs over a box of a millimetre or more, a pair at a time: two ends shared, or
/// one, at the symbolic scalar.
#[test]
fn r1_cost_sym() {
    type T = Sym<Interval>;
    let band = band();
    let mut rng = fuzz::start("r1-cost");
    let (ks, from) = (kinds(), Instant::now());
    let mut i = 0;
    while from.elapsed().as_secs_f64() < env("R1_SECS", 120.0) {
        i += 1;
        let kind = ks[i % ks.len()];
        let mut j = drawn(&mut rng, kind, &[1e-3, 1e-2], band);
        // Of the sizes that a sketch has.
        if j.v.iter().any(|v| !(0.05..5.0).contains(&v[0]) || v[1] < 0.2) { continue }
        if rng.below(2) == 0 { j.wide = [0.0, j.wide.iter().copied().fold(0.0, f64::max), 0.0, 0.0]; }
        let by = Consistency::ByConstruction;
        let Some((a, _, told, on)) = over::<T>(&j, by, 0, false, band) else { continue };
        let Some((b, _, _, off)) = over::<T>(&j, by, 1, false, band) else { continue };
        let Some((_, _, _, alone)) = over::<T>(&j, by, 2, false, band) else { continue };
        eprintln!("COST {kind} {told} {on:.5} {off:.5} {alone:.5} {} | {} | {j:?}", short(&a).replace(' ', ""), short(&b).replace(' ', ""));
    }
}
