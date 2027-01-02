//! Review probe: what the plane reader answers of drawn joints over boxes, judged at
//! members by an oracle of its own. Run by hand: every row is ignored.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all, dead_code)]

use std::time::Instant;

use geom_core::{Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, Tol, UnitVec2};
use test_utils::fuzz::Rng;

use crate::Segment;
use crate::meeting::read;
use crate::plane_differential::in_session;
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::Meeting;

type S = Sym<Interval>;
type P = (f64, f64);

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A leg from the vertex, by constants; which params it reads is by place: `p[2 + 2·k]`
/// its size and `p[3 + 2·k]` its second number.
#[derive(Clone, Copy, Debug)]
enum Leg {
    /// Away along the angle, `size` long.
    Line { ang: f64 },
    /// To a point of its own, `to` plus its second param across.
    LineTo { to: P },
    /// An ellipse or circle arc. `free`: the second semi-axis is its own param, else
    /// `ratio` times the first. `n1`, `n2` the start's miss and the landing's, in zeros.
    Arc { ratio: f64, circle: bool, lean: f64, at: f64, sweep: f64, n1: P, n2: P, free: bool },
    /// A circle's arc over the chord `chord` from the vertex, of radius `size`.
    Chord { chord: P, ccw: bool },
}

type Def<T> = (Point2<T>, Point2<T>, Segment<T>);

fn k<T: Real>(x: f64) -> T {
    T::from_f64(x)
}

fn def<T: Decide>(leg: Leg, stops: bool, v: Point2<T>, size: T, second: T, zero: f64) -> Def<T> {
    let plus = |p: Point2<T>, (x, y): P| Point2::new(p.x + k(x), p.y + k(y));
    let order = |o: Point2<T>, s: Segment<T>| if stops { (o, v, s) } else { (v, o, s) };
    match leg {
        Leg::Line { ang } => order(
            Point2::new(v.x + size * k(ang.cos()), v.y + size * k(ang.sin())),
            Segment::Line,
        ),
        Leg::LineTo { to } => {
            let long = to.0.hypot(to.1);
            let q = Point2::new(
                k::<T>(to.0) - second * k(to.1 / long),
                k::<T>(to.1) + second * k(to.0 / long),
            );
            order(q, Segment::Line)
        }
        Leg::Arc { ratio, circle, lean, at, sweep, n1, n2, free } => {
            let semi_v = if circle { size } else if free { second } else { size * k(ratio) };
            let (cl, sl) = (lean.cos(), lean.sin());
            // The offset from the centre at a phase.
            let place = |e: f64| {
                let (x, y) = (size * k(e.cos()), semi_v * k(e.sin()));
                (x * k(cl) - y * k(sl), x * k(sl) + y * k(cl))
            };
            // Stored start and end phases.
            let (from, to) = if stops { (at + sweep, at) } else { (at, at + sweep) };
            let run = to - from;
            let sc = |p: P| (p.0 * zero, p.1 * zero);
            let (n1, n2) = (sc(n1), sc(n2));
            // The start's miss as the landing carries it.
            let carried = if circle {
                (n1.0 * run.cos() - n1.1 * run.sin(), n1.0 * run.sin() + n1.1 * run.cos())
            } else {
                n1
            };
            let miss = if stops { (carried.0 + n2.0, carried.1 + n2.1) } else { n1 };
            let here = place(at);
            let centre = Point2::new(v.x - here.0 - k(miss.0), v.y - here.1 - k(miss.1));
            let far = place(at + sweep);
            let on = Point2::new(centre.x + far.0, centre.y + far.1);
            let other = if stops { plus(on, n1) } else { plus(on, (carried.0 + n2.0, carried.1 + n2.1)) };
            let seg = if circle {
                Segment::Arc(Arc2 { centre, radius: size, sweep: k(run) })
            } else {
                Segment::Ellipse(Ellipse2 {
                    centre,
                    principal: if lean == 0.0 { UnitVec2::exact_x() } else { UnitVec2::of_angle(k(lean)) },
                    semi_u: size,
                    semi_v,
                    sweep: k(run),
                })
            };
            order(other, seg)
        }
        Leg::Chord { chord, ccw } => {
            let half = chord.0.hypot(chord.1) / 2.0;
            let n = (-chord.1 / (2.0 * half), chord.0 / (2.0 * half));
            let tall = (size * size - k::<T>(half * half)).sqrt();
            let s = if ccw { 1.0 } else { -1.0 };
            let mid = plus(v, (chord.0 / 2.0, chord.1 / 2.0));
            let centre = Point2::new(mid.x + tall * k(s * n.0), mid.y + tall * k(s * n.1));
            let sweep = k::<T>(2.0 * s) * k::<T>(half).atan2(tall);
            let sweep = if stops { T::zero() - sweep } else { sweep };
            order(plus(v, chord), Segment::Arc(Arc2 { centre, radius: size, sweep }))
        }
    }
}

fn built<T: Decide>((a, b, s): Def<T>, band: Band) -> Option<Seg<T>> {
    match build_seg(a, b, s, Consistency::Decide, band) {
        Ok(seg) => Some(seg),
        Err(_) if T::WITNESS == geom_core::Witness::Exact => {
            build_seg(a, b, s, Consistency::ByConstruction, band).ok()
        }
        Err(_) => None,
    }
}

// ---- the oracle, at a member, in numbers ----

/// A run curve: the point at the share `t` from the vertex, and a point's signed way off
/// its carrier with its share.
struct Run {
    d: Def<f64>,
    stops: bool,
    /// As built (through its start vertex) or as stored.
    moved: bool,
}

fn xy(p: Point2<f64>) -> P {
    (p.x, p.y)
}

impl Run {
    fn ell(&self) -> Option<(P, P, f64, f64, f64, f64)> {
        // centre, principal, u, v, phase of the start, sweep
        let (a, _, s) = &self.d;
        match s {
            Segment::Line => None,
            Segment::Arc(arc) => {
                let c = xy(arc.centre);
                let w = (a.x - c.0, a.y - c.1);
                let r = if self.moved { w.0.hypot(w.1) } else { arc.radius };
                Some((c, (1.0, 0.0), r, r, w.1.atan2(w.0), arc.sweep))
            }
            Segment::Ellipse(e) => {
                let c = xy(e.centre);
                let u = e.principal.get();
                let u = (u.x, u.y);
                let ph = e.phase_at(*a).get();
                let ph = ph.y.atan2(ph.x);
                let on = (e.semi_u * ph.cos(), e.semi_v * ph.sin());
                let on = (c.0 + on.0 * u.0 - on.1 * u.1, c.1 + on.0 * u.1 + on.1 * u.0);
                let c = if self.moved { (c.0 + a.x - on.0, c.1 + a.y - on.1) } else { c };
                Some((c, u, e.semi_u, e.semi_v, ph, e.sweep))
            }
        }
    }
    fn at(&self, t: f64) -> P {
        let t = if self.stops { 1.0 - t } else { t };
        let (a, b, _) = &self.d;
        match self.ell() {
            None => (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t),
            Some((c, u, su, sv, ph, sw)) => {
                let e = ph + sw * t;
                let (x, y) = (su * e.cos(), sv * e.sin());
                (c.0 + x * u.0 - y * u.1, c.1 + x * u.1 + y * u.0)
            }
        }
    }
    /// Signed way off the carrier (to first order in it), and whether beside the run.
    fn off(&self, q: P) -> (f64, bool) {
        let (a, b, _) = &self.d;
        match self.ell() {
            None => {
                let d = (b.x - a.x, b.y - a.y);
                let l = d.0.hypot(d.1);
                let w = (q.0 - a.x, q.1 - a.y);
                let t = (w.0 * d.0 + w.1 * d.1) / (l * l);
                ((d.0 * w.1 - d.1 * w.0) / l, (-1e-15..=1.0 + 1e-15).contains(&t))
            }
            Some((c, u, su, sv, ph, sw)) => {
                let w = (q.0 - c.0, q.1 - c.1);
                let (x, y) = ((w.0 * u.0 + w.1 * u.1) / su, (-w.0 * u.1 + w.1 * u.0) / sv);
                let n = x.hypot(y);
                let grad = (x / su).hypot(y / sv) / n;
                // The foot's phase, and not the ray's.
                let mut e = y.atan2(x);
                let (qx, qy) = (x * su, y * sv);
                for _ in 0..12 {
                    let (px, py, dx, dy) = (su * e.cos(), sv * e.sin(), -su * e.sin(), sv * e.cos());
                    let g = (px - qx) * dx + (py - qy) * dy;
                    let h = dx * dx + dy * dy - (px - qx) * px - (py - qy) * py;
                    if h <= 0.0 { break; }
                    e -= (g / h).clamp(-0.3, 0.3);
                }
                let turned = ((e - ph) * sw.signum()).rem_euclid(std::f64::consts::TAU);
                let over = std::f64::consts::TAU - 1e-14;
                ((n - 1.0) / grad, turned <= sw.abs() + 1e-14 || turned > over)
            }
        }
    }
}

/// What a walk of `a` against `b` finds past the vertex `v`.
#[derive(Clone, Copy, Debug, Default)]
struct Found {
    /// The crossing past 10 ε with the deepest lobe before it: its distance, the lobe.
    cross: (f64, f64),
    /// The least way off after having been past the escalation, and where.
    back: Option<(f64, f64)>,
}

fn walk(a: &Run, b: &Run, v: P, zero: f64) -> Found {
    let mut found = Found::default();
    let mut ts: Vec<f64> = (0..=1600).map(|i| 10f64.powf(13.0 * (i as f64 / 1600.0 - 1.0))).collect();
    ts.extend((1..800).map(|i| i as f64 / 800.0));
    ts.sort_by(f64::total_cmp);
    let look = |t: f64| {
        let q = a.at(t);
        let (g, beside) = b.off(q);
        (g, beside, (q.0 - v.0).hypot(q.1 - v.1))
    };
    let mut last = (0.0, look(0.0));
    let mut deep: f64 = last.1.0.abs();
    let mut out = false;
    for t in ts {
        let here = look(t);
        let (tl, l) = last;
        if l.1 && here.1 && l.0 * here.0 < 0.0 {
            let (mut lo, mut hi) = (tl, t);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if look(m).0 * l.0 > 0.0 { lo = m } else { hi = m }
            }
            let far = look(hi).2;
            if far > 10.0 * zero * (1.0 + 1e-3) && deep > found.cross.1 {
                found.cross = (far, deep);
            }
        }
        // Off a span's side is past it, unless its end is near: read by the other walk.
        let gap = if here.1 { here.0.abs() } else { f64::INFINITY };
        if here.1 {
            deep = deep.max(gap);
            if out && found.back.is_none_or(|(g, _)| gap < g) {
                found.back = Some((gap, here.2));
            }
        }
        out |= gap > 12.0 * zero && here.2 > 12.0 * zero;
        last = (t, here);
    }
    found
}

/// The worst of a member: the deepest lobe that a crossing past the escalation closes, by
/// whichever of the two truths says less, and the least way back.
fn judged([a, b]: [Def<f64>; 2], [sa, sb]: [bool; 2], v: P, zero: f64) -> (P, f64) {
    let mut worst: (P, f64) = ((0.0, f64::INFINITY), 0.0);
    for moved in [false, true] {
        let (ra, rb) = (Run { d: a, stops: sa, moved }, Run { d: b, stops: sb, moved });
        let (f, g) = (walk(&ra, &rb, v, zero), walk(&rb, &ra, v, zero));
        let c = if f.cross.1 > g.cross.1 { f.cross } else { g.cross };
        let back = [f.back, g.back].into_iter().flatten().map(|b| b.0).fold(f64::INFINITY, f64::min);
        if c.1 < worst.0.1 {
            worst.0 = c;
        }
        worst.1 = worst.1.max(back);
    }
    worst
}

// ---- the drawing ----

#[derive(Clone, Debug)]
struct Draw {
    legs: [Leg; 2],
    /// `vx, vy, size, second, size, second`: middles and half widths.
    p: [(f64, f64); 6],
    first_stops: bool,
    kind: &'static str,
}

fn dirs(leg: Leg, size: f64, second: f64) -> P {
    // The unit out of the vertex.
    let v = Point2::new(0.0, 0.0);
    let d = Run { d: def::<f64>(leg, false, v, size, second, 0.0), stops: false, moved: false };
    let (p, q) = (d.at(0.0), d.at(1e-6));
    let l = (q.0 - p.0).hypot(q.1 - p.1);
    ((q.0 - p.0) / l, (q.1 - p.1) / l)
}

fn arc(rng: &mut Rng, eps: f64, ell: bool) -> (Leg, f64, f64) {
    let miss = |rng: &mut Rng| {
        let off = [0.0, 0.0, 0.5, 0.97][rng.below(4)];
        let t = rng.range(0.0, 6.28);
        (off * t.cos(), off * t.sin())
    };
    let size = match rng.below(4) {
        0 => rng.log_uniform(20.0, 1e4) * eps,
        _ => rng.log_uniform(0.05, 3.0),
    };
    let ratio = if rng.below(2) == 0 { rng.range(0.3, 1.7) } else { rng.log_uniform(0.03, 30.0) };
    let ratio = if (size * ratio) < 20.0 * eps { rng.range(1.0, 2.0) } else { ratio };
    let sweep = if rng.below(4) == 0 { rng.log_uniform(0.05, 1.0) } else { rng.range(0.4, 5.5) };
    let leg = Leg::Arc {
        ratio,
        circle: !ell,
        lean: if ell && rng.below(2) == 0 { rng.range(-1.5, 1.5) } else { 0.0 },
        at: if rng.below(4) == 0 { rng.below(4) as f64 * 1.5707963267948966 } else { rng.range(0.0, 6.28) },
        sweep: sweep * if rng.below(2) == 0 { 1.0 } else { -1.0 },
        n1: miss(rng),
        n2: miss(rng),
        free: rng.below(2) == 0,
    };
    (leg, size, size * ratio)
}

/// `leg` turned so that it leaves the vertex at `turn` from `d`, for a circle or a line.
fn aim(leg: Leg, d: P, turn: f64) -> Leg {
    let a = d.1.atan2(d.0) + turn;
    match leg {
        Leg::Line { .. } => Leg::Line { ang: a },
        Leg::Arc { ratio, circle, lean, sweep, n1, n2, free, .. } => {
            // Out along s·(−sin E, ratio·cos E) in the leaning frame.
            let s = sweep.signum();
            let w = a - lean;
            let r = if circle { 1.0 } else { ratio };
            let at = (-w.cos() * s).atan2(w.sin() * s / r);
            Leg::Arc { ratio, circle, lean, at, sweep, n1, n2, free }
        }
        other => other,
    }
}

fn width(rng: &mut Rng, eps: f64, most: f64, wide: bool) -> f64 {
    let w = if wide { [0.0, 1e-3, 0.01, 0.03, 0.1, 0.2][rng.below(6)] } else { [0.0, 0.3 * eps, 3.0 * eps, 30.0 * eps, 1e4 * eps, 1e-3, 0.01][rng.below(7)] };
    w.min(most)
}

fn drawn(rng: &mut Rng, eps: f64, which: usize, wide: bool) -> Draw {
    // 0 a line and a circle's arc, 1 a line and an ellipse's, 2 two circles', 3 an ellipse's
    // and another arc, 4 members that turn: a line to a point of its own, or a chord's arc.
    let mut second_leg = |rng: &mut Rng, ell: bool| arc(rng, eps, ell);
    let (first, s1, t1) = if which == 4 {
        let c = (rng.range(0.3, 1.5), rng.range(-1.0, 1.0));
        let half = c.0.hypot(c.1) / 2.0;
        (Leg::Chord { chord: c, ccw: rng.below(2) == 0 }, half * rng.range(1.15, 4.0), 0.0)
    } else {
        second_leg(rng, which == 1 || which == 3)
    };
    let d = dirs(first, s1, t1);
    let (other, s2, t2) = match which {
        2 => second_leg(rng, false),
        3 => { let e = rng.below(2) == 0; second_leg(rng, e) }
        _ => (Leg::Line { ang: 0.0 }, rng.log_uniform(0.2, 3.0), 0.0),
    };
    let kind = ["back", "shallow", "sharp", "any", "smooth"][rng.below(5)];
    let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    let flip = if rng.below(2) == 0 { 0.0 } else { std::f64::consts::PI };
    let turn = match kind {
        // A second crossing at about `x` of the vertex: half its curvature's turn.
        "back" => {
            let x = rng.log_uniform(2.0 * eps, s1 / 2.0);
            let r = Run { d: def::<f64>(first, false, Point2::new(0.0, 0.0), s1, t1, 0.0), stops: false, moved: false };
            // Aim at the arc's own point at that way along.
            let mut t = (x / s1).min(0.5);
            for _ in 0..30 {
                let q = r.at(t);
                let p = r.at(0.0);
                t *= x / (q.0 - p.0).hypot(q.1 - p.1);
                t = t.min(0.9);
            }
            let (p, q) = (r.at(0.0), r.at(t));
            (q.1 - p.1).atan2(q.0 - p.0) - d.1.atan2(d.0)
        }
        "shallow" => sign * rng.log_uniform(1e-6, 0.05) + flip,
        "sharp" => sign * rng.log_uniform(0.05, 1.2),
        "smooth" => flip,
        _ => rng.range(-3.14, 3.14),
    };
    let mut other = aim(other, d, turn);
    let mut p = [(0.0, 0.0), (0.0, 0.0), (s1, 0.0), (t1, 0.0), (s2, 0.0), (t2, 0.0)];
    if which == 4 && rng.below(2) == 0 {
        if let Leg::Line { ang } = other {
            other = Leg::LineTo { to: (s2 * ang.cos(), s2 * ang.sin()) };
        }
    }
    for (i, q) in p.iter_mut().enumerate() {
        let most = match i {
            0 | 1 => 0.2,
            3 if which == 4 => 0.0,
            2 if which == 4 => (s1 - {
                if let Leg::Chord { chord, .. } = first { chord.0.hypot(chord.1) / 2.0 } else { 0.0 }
            }) * 0.8,
            5 if matches!(other, Leg::LineTo { .. }) => 0.2,
            _ => q.0 / 4.0,
        };
        if rng.below(3) != 0 {
            q.1 = width(rng, eps, most, wide);
        }
    }
    Draw { legs: [first, other], p, first_stops: rng.below(2) == 0, kind }
}

/// How a draw is stated.
#[derive(Clone, Copy, Debug, Default)]
struct Way {
    swapped: bool,
    /// Each leg run the other way.
    back: bool,
    off: P,
    /// Mirrored in the first axis.
    mirrored: bool,
    /// Turned a quarter, which is exact.
    quarter: bool,
}

fn stated<T: Decide>(d: Def<T>, way: Way) -> Def<T> {
    let (a, b, s) = d;
    let pt = |p: Point2<T>| {
        let p = if way.mirrored { Point2::new(p.x, T::zero() - p.y) } else { p };
        let p = if way.quarter { Point2::new(T::zero() - p.y, p.x) } else { p };
        if way.off == (0.0, 0.0) { p } else { Point2::new(p.x + k(way.off.0), p.y + k(way.off.1)) }
    };
    let flip = way.mirrored;
    let s = match s {
        Segment::Line => Segment::Line,
        Segment::Arc(c) => Segment::Arc(Arc2 {
            centre: pt(c.centre),
            sweep: if flip { T::zero() - c.sweep } else { c.sweep },
            ..c
        }),
        Segment::Ellipse(e) => {
            let u = e.principal;
            let u = if flip {
                // A mirrored frame: the direction mirrored.
                let g = u.get();
                UnitVec2::normalized(geom_core::Vec2::new(g.x, T::zero() - g.y))
            } else {
                u
            };
            Segment::Ellipse(Ellipse2 {
                centre: pt(e.centre),
                principal: if way.quarter { u.quarter_turn() } else { u },
                sweep: if flip { T::zero() - e.sweep } else { e.sweep },
                ..e
            })
        }
    };
    (pt(a), pt(b), s)
}

fn ask<T: geom::StoresFoot>(d: &Draw, p: &[T; 6], way: Way, band: Band) -> Option<Result<Meeting, String>> {
    let v = Point2::new(p[0], p[1]);
    let zero = band.zero();
    let stops = [d.first_stops, !d.first_stops].map(|s| s != way.back);
    let one = built(stated(def(d.legs[0], stops[0], v, p[2], p[3], zero), way), band)?;
    let two = built(stated(def(d.legs[1], stops[1], v, p[4], p[5], zero), way), band)?;
    let first_ends = if stops[0] { SharedEnds::EndToStart } else { SharedEnds::StartToEnd };
    let second_ends = if stops[0] { SharedEnds::StartToEnd } else { SharedEnds::EndToStart };
    let r = if way.swapped { read(&two, &one, &[second_ends], band) } else { read(&one, &two, &[first_ends], band) };
    Some(r.map_err(|e| {
        let s = format!("{e:?}");
        let name: String = s.split(|c: char| c == ' ' || c == '{').next().unwrap_or("").into();
        name
    }))
}

fn show(r: &Option<Result<Meeting, String>>) -> String {
    match r {
        None => "unbuilt".into(),
        Some(Ok(m)) => format!("{m:?}"),
        Some(Err(e)) => format!("!{}", e.split('(').next().unwrap()),
    }
}

fn sym(d: &Draw) -> [S; 6] {
    let mut i = 0;
    d.p.map(|(c, h)| {
        i += 1;
        if h == 0.0 { return S::from_f64(c); }
        Sym::param_over(ParamSymbol::new(9000 + i), Interval::from_bounds(c - h, c + h), c - h, c + h)
    })
}

fn boxed(d: &Draw) -> [Interval; 6] {
    d.p.map(|(c, h)| Interval::from_bounds(c - h, c + h))
}

fn rng_of(seed: u64, i: usize) -> Rng {
    Rng::from_seed(seed.wrapping_mul(0x9E37_79B9).wrapping_add(i as u64 * 7919 + 13))
}

/// The main row. `W3_KIND`, `W3_SEED`, `W3_N`, `W3_LANE` (0 `Sym`, 1 `Interval`), `W3_WIDE`,
/// `W3_SECS` the most seconds for the whole.
#[test]
#[ignore = "a review's probe"]
fn w3_boxes() {
    let band = band();
    let eps = band.zero();
    let (kind, seed, n) = (env("W3_KIND", 0.0) as usize, env("W3_SEED", 1.0) as u64, env("W3_N", 100.0) as usize);
    let (lane, wide, secs) = (env("W3_LANE", 0.0), env("W3_WIDE", 1.0) != 0.0, env("W3_SECS", 1e9));
    let start = Instant::now();
    let (mut drew, mut clear, mut wide_clear, mut hard, mut faults, mut deepest) = (0, 0, 0, 0, 0, 0.0f64);
    let mut by: std::collections::BTreeMap<String, [usize; 3]> = Default::default();
    let mut answers: std::collections::BTreeMap<String, usize> = Default::default();
    let mut slow = 0.0f64;
    let mut refused = 0;
    for i in 0..n {
        if start.elapsed().as_secs_f64() > secs { break; }
        let mut rng = rng_of(seed, i);
        let d = drawn(&mut rng, eps, kind, wide);
        let way = Way { off: if rng.below(4) == 0 { (1000.0, -700.0) } else { (0.0, 0.0) }, swapped: rng.below(2) == 0, ..Way::default() };
        let t = Instant::now();
        let got = if lane == 0.0 { in_session(|| ask(&d, &sym(&d), way, band)) } else { ask(&d, &boxed(&d), way, band) };
        slow = slow.max(t.elapsed().as_secs_f64());
        *answers.entry(show(&got)).or_default() += 1;
        if got.is_none() { continue; }
        drew += 1;
        let c = matches!(got, Some(Ok(Meeting::Clear)));
        let is_wide = d.p.iter().any(|p| p.1 > 10.0 * eps);
        clear += usize::from(c);
        wide_clear += usize::from(c && is_wide);
        let row = by.entry(d.kind.into()).or_default();
        row[0] += 1;
        row[1] += usize::from(c && is_wide);
        // Members: the middle, corners, random ones.
        let mut any_hard = false;
        for m in 0..24 {
            let p: [f64; 6] = core::array::from_fn(|j| {
                let (c, h) = d.p[j];
                c + h * match m { 0 => 0.0, 1..=12 => if rng.below(2) == 0 { -1.0 } else { 1.0 }, _ => rng.range(-1.0, 1.0) }
            });
            let v = Point2::new(p[0], p[1]);
            let stops = [d.first_stops, !d.first_stops];
            let defs = [
                def::<f64>(d.legs[0], stops[0], v, p[2], p[3], eps),
                def::<f64>(d.legs[1], stops[1], v, p[4], p[5], eps),
            ];
            if defs.iter().any(|&(a, b, s)| build_seg(a, b, s, Consistency::Decide, band).is_err()) { refused += 1; if m == 0 { break } else { continue } }
            let ((far, lobe), back) = judged(defs, stops, (p[0], p[1]), eps);
            let hard_here = lobe > 1.01 * eps || back < 10.0 * eps;
            any_hard |= hard_here;
            if c {
                deepest = deepest.max(lobe / eps);
                if hard_here {
                    faults += 1;
                    println!("FAULT i {i} m {m} far {:.2}e lobe {:.3}e back {:.3}e {way:?} member {p:?} {d:?}", far / eps, lobe / eps, back / eps);
                    break;
                }
            }
        }
        hard += usize::from(any_hard);
        by.get_mut(d.kind).unwrap()[2] += usize::from(any_hard);
    }
    println!("W3 kind {kind} seed {seed} eps {eps:e} lane {lane} wide {wide}: drew {drew}, clear {clear}, over a box past the escalation {wide_clear}, hard at a member {hard}, FAULTS {faults}, members refused by their checks {refused}, deepest lobe excused {deepest:.3} zeros, {by:?}, {answers:?}, {:.0} s, slowest {slow:.1} s", start.elapsed().as_secs_f64());
}

/// One line an answer, to set beside another tree's: at `f64`, `Interval` and `Sym` at
/// no width.
#[test]
#[ignore = "a review's probe"]
fn w3_lines() {
    let band = band();
    let (seed, n) = (env("W3_SEED", 1.0) as u64, env("W3_N", 100.0) as usize);
    let boxes = env("W3_BOX", 0.0) != 0.0;
    for kind in 0..5 {
        if env("W3_KIND", -1.0) >= 0.0 && kind != env("W3_KIND", -1.0) as usize { continue; }
        for i in 0..n {
            let mut rng = rng_of(seed, i);
            let d = drawn(&mut rng, band.zero(), kind, true);
            let mid = d.p.map(|p| p.0);
            let way = Way::default();
            let f = show(&ask(&d, &mid, way, band));
            let point = Draw { p: d.p.map(|p| (p.0, 0.0)), ..d.clone() };
            let l = show(&ask(&d, &boxed(&point), way, band));
            let s = if i % 5 == 0 { in_session(|| show(&ask(&point, &sym(&point), way, band))) } else { "-".into() };
            let b = if boxes { in_session(|| show(&ask(&d, &sym(&d), way, band))) } else { "-".into() };
            let du = show(&ask(&d, &mid.map(geom_core::Dual::<f64>::from_f64), way, band));
            println!("LINE {kind} {i} {} f64 {f} dual {du} interval {l} sym {s} box {b}", d.kind);
        }
    }
}

/// The same pair stated otherwise.
#[test]
#[ignore = "a review's probe"]
fn w3_ways() {
    let band = band();
    let (seed, n, secs) = (env("W3_SEED", 1.0) as u64, env("W3_N", 100.0) as usize, env("W3_SECS", 1e9));
    let ways = [
        ("swapped", Way { swapped: true, ..Way::default() }),
        ("run back", Way { back: true, ..Way::default() }),
        ("mirrored", Way { mirrored: true, ..Way::default() }),
        ("quarter", Way { quarter: true, ..Way::default() }),
        ("moved", Way { off: (3.0, -2.0), ..Way::default() }),
        ("far", Way { off: (1000.0, 500.0), ..Way::default() }),
    ];
    let start = Instant::now();
    for kind in 0..5 {
        if env("W3_KIND", -1.0) >= 0.0 && kind != env("W3_KIND", -1.0) as usize { continue; }
        let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
        let mut clears = 0;
        for i in 0..n {
            if start.elapsed().as_secs_f64() > secs { break; }
            let mut rng = rng_of(seed, i);
            let mut d = drawn(&mut rng, band.zero(), kind, true);
            for leg in &mut d.legs {
                if let Leg::Arc { n1, n2, .. } = leg { (*n1, *n2) = ((0.0, 0.0), (0.0, 0.0)); }
            }
            let lane = |way| if env("W3_LANE", 0.0) == 2.0 { show(&ask(&d, &d.p.map(|p| p.0), way, band)) } else { in_session(|| show(&ask(&d, &sym(&d), way, band))) };
            let first = lane(Way::default());
            clears += usize::from(first == "Clear");
            for (name, way) in ways {
                let got = lane(way);
                if got != first {
                    let key = format!("{name}: {first} -> {got}");
                    let c = tally.entry(key.clone()).or_default();
                    *c += 1;
                    if *c <= 2 { println!("  WAY {kind} {i} {key} {d:?}"); }
                }
            }
        }
        println!("WAYS kind {kind} n {n} clear {clears}: {tally:?}");
    }
}

// ---- outlines ----

type Outline<T> = Vec<(Point2<T>, Segment<T>)>;

const OUTLINES: [&str; 24] = [
    "rectangle", "L", "acute triangle", "rounded rectangle", "slot", "D", "major segment", "minor segment",
    "lens", "crescent", "teardrop", "keyhole", "plate with a notch", "one rounded corner", "pie", "ring sector",
    "wave", "rounded triangle", "cusped (deltoid)", "plate with a shallow bump", "chamfer", "ice cream", "yin", "arch",
];

fn outline<T: Decide>(name: &str, o: Point2<T>, l: T, r: T) -> Outline<T> {
    use std::f64::consts::{FRAC_PI_2, PI};
    let z = T::zero();
    let at = |x: T, y: T| Point2::new(o.x + x, o.y + y);
    let arc = |cx: T, cy: T, radius: T, sweep: T| Segment::Arc(Arc2 { centre: at(cx, cy), radius, sweep });
    let line = || Segment::Line;
    // The arc over the chord from `a` to `b` (offsets) with its centre `h` to the left.
    let c = |x: f64| k::<T>(x);
    let polar = |cx: T, cy: T, rad: T, t: f64| at(cx + rad * c(t.cos()), cy + rad * c(t.sin()));
    match name {
        "rectangle" => vec![(at(z, z), line()), (at(l, z), line()), (at(l, r), line()), (at(z, r), line())],
        "L" => vec![(at(z, z), line()), (at(l + l, z), line()), (at(l + l, r), line()), (at(r, r), line()), (at(r, l), line()), (at(z, l), line())],
        "acute triangle" => vec![(at(z, z), line()), (at(l + l, z), line()), (at(l + l, l * c(0.4)), line())],
        "rounded rectangle" => {
            let (w, h, q) = (l + l, l + r, r * c(0.4));
            vec![
                (at(q, z), line()), (at(w - q, z), arc(w - q, q, q, c(FRAC_PI_2))),
                (at(w, q), line()), (at(w, h - q), arc(w - q, h - q, q, c(FRAC_PI_2))),
                (at(w - q, h), line()), (at(q, h), arc(q, h - q, q, c(FRAC_PI_2))),
                (at(z, h - q), line()), (at(z, q), arc(q, q, q, c(FRAC_PI_2))),
            ]
        }
        "slot" => vec![(at(z, -r), line()), (at(l, -r), arc(l, z, r, c(PI))), (at(l, r), line()), (at(z, r), arc(z, z, r, c(PI)))],
        "D" => vec![(at(l - r, z), line()), (at(l + r, z), arc(l, z, r, c(PI)))],
        "major segment" => vec![(polar(z, z, r, PI + 0.6), line()), (polar(z, z, r, -0.6), arc(z, z, r, c(PI + 1.2)))],
        "minor segment" => vec![(polar(z, z, l, 0.4), arc(z, z, l, c(PI - 0.8))), (polar(z, z, l, PI - 0.4), line())],
        "lens" => {
            let t = 1.0f64;
            vec![
                (polar(z, z, l, -FRAC_PI_2 - t / 2.0), arc(z, z, l, c(t))),
                (polar(z, z, l, -FRAC_PI_2 + t / 2.0), arc(z, -(l * c(2.0 * (t / 2.0).cos())), l, c(t))),
            ]
        }
        "crescent" => {
            // The unit half disc's rim, and back over a flatter arc.
            let s = 1.6f64;
            let sweep = 2.0 * (1.0 / s).asin();
            vec![
                (at(l, z), arc(z, z, l, c(PI))),
                (at(-l, z), arc(z, -(l * c((s * s - 1.0f64).sqrt())), l * c(s), c(-sweep))),
            ]
        }
        "teardrop" => {
            let t = 0.5f64;
            let rad = l * c(t.sin());
            vec![
                (at(z, z), line()),
                (polar(l, z, rad, -FRAC_PI_2 - t), arc(l, z, rad, c(PI + 2.0 * t))),
                (polar(l, z, rad, FRAC_PI_2 + t), line()),
            ]
        }
        "keyhole" => {
            let t = 0.35f64;
            vec![
                (at(-(r * c(t.sin())), -l), line()), (at(r * c(t.sin()), -l), line()),
                (at(r * c(t.sin()), -(r * c(t.cos()))), arc(z, z, r, c(2.0 * PI - 2.0 * t))),
                (at(-(r * c(t.sin())), -(r * c(t.cos()))), line()),
            ]
        }
        "plate with a notch" => {
            let w = l + l;
            vec![(at(z, z), line()), (at(w, z), line()), (at(w, l), line()), (at(l + r, l), arc(l, l, r, c(-PI))), (at(l - r, l), line()), (at(z, l), line())]
        }
        "one rounded corner" => vec![(at(z, z), line()), (at(l + l, z), line()), (at(l + l, l), arc(l + l - r, l, r, c(FRAC_PI_2))), (at(l + l - r, l + r), line()), (at(z, l + r), line())],
        "pie" => vec![(at(z, z), line()), (at(l, z), arc(z, z, l, c(1.1))), (polar(z, z, l, 1.1), line())],
        "ring sector" => vec![(at(r, z), line()), (at(l, z), arc(z, z, l, c(0.9))), (polar(z, z, l, 0.9), line()), (polar(z, z, r, 0.9), arc(z, z, r, c(-0.9)))],
        "wave" => {
            // Two quarter arcs, smooth between, over a base.
            let two = l + r;
            vec![
                (at(z, z), line()), (at(two, z), line()),
                (at(two, l + r), arc(two, l, r, c(FRAC_PI_2))),
                (at(l, l), arc(z, l, l, c(-FRAC_PI_2))),
            ]
        }
        "rounded triangle" => {
            let t = 2.0 * PI / 3.0;
            let mut v = Vec::new();
            for i in 0..3 {
                let a = t * i as f64;
                let (cx, cy) = (l * c(a.cos()), l * c(a.sin()));
                v.push((polar(cx, cy, r, a - t / 2.0), arc(cx, cy, r, c(t))));
                v.push((polar(cx, cy, r, a + t / 2.0), line()));
            }
            v
        }
        "cusped (deltoid)" => {
            // Three arcs, each tangent to the next at a cusp: circles that touch.
            let q = l;
            let h = q * c(3f64.sqrt());
            vec![
                (at(z, z), arc(-q, z, q, c(PI / 3.0))),
                (at(-(q * c(0.5)), h * c(0.5)), arc(z, h, q, c(PI / 3.0))),
                (at(q * c(0.5), h * c(0.5)), arc(q, z, q, c(PI / 3.0))),
            ]
        }
        "plate with a shallow bump" => {
            let t = 0.12f64;
            let half = r * c(t.sin());
            vec![(at(z, z), line()), (at(l + l, z), line()), (at(l + l, l), line()), (at(l + half, l), arc(l, l - r * c(t.cos()), r, c(2.0 * t))), (at(l - half, l), line()), (at(z, l), line())]
        }
        "chamfer" => vec![(at(z, z), line()), (at(l + l, z), line()), (at(l + l, l - r * c(0.1)), line()), (at(l + l - r * c(0.1), l), line()), (at(z, l), line())],
        "ice cream" => vec![(at(z, -l), line()), (at(r, z), arc(z, z, r, c(PI))), (at(-r, z), line())],
        "yin" => vec![(at(l, z), arc(z, z, l, c(PI))), (at(-l, z), arc(-(l * c(0.5)), z, l * c(0.5), c(-PI))), (at(z, z), arc(l * c(0.5), z, l * c(0.5), c(PI)))],
        "arch" => vec![(at(-l, z), line()), (at(-r, z), arc(z, z, r, c(-PI))), (at(r, z), line()), (at(l, z), arc(z, z, l, c(PI)))],
        _ => panic!("{name}"),
    }
}

fn turned_by<T: Decide>(path: Outline<T>, t: f64) -> Outline<T> {
    if t == 0.0 { return path; }
    let (cs, sn) = (k::<T>(t.cos()), k::<T>(t.sin()));
    let about = |q: Point2<T>| Point2::new(q.x * cs - q.y * sn, q.x * sn + q.y * cs);
    path.into_iter().map(|(q, s)| (about(q), match s {
        Segment::Arc(a) => Segment::Arc(Arc2 { centre: about(a.centre), ..a }),
        other => other,
    })).collect()
}

/// Each pair of each outline by `seg`, and by the plane reader. `W3_TURN` in radians.
#[test]
#[ignore = "a review's probe"]
fn w3_outlines() {
    let band = band();
    let (seed, n) = (env("W3_SEED", 1.0) as u64, env("W3_N", 6.0) as usize);
    let only = env("W3_ONLY", -1.0);
    for (which, name) in OUTLINES.into_iter().enumerate() {
        if only >= 0.0 && which != only as usize { continue; }
        for turn in [0.0, 0.4] {
            for wide in [0.0, 1e-3, 0.01, 0.03, 0.1] {
                let mut rng = rng_of(seed, which);
                let (mut by_seg, mut by_reader, mut lost, mut won, mut unbuilt) = (0, 0, 0, 0, 0);
                let mut eg = String::new();
                for _ in 0..n {
                    let big = env("W3_BIG", 1.0);
                    let (l, r) = (big * rng.range(1.0, 2.0), big * rng.range(0.25, 0.9));
                    let (hl, hr) = (wide, if rng.below(2) == 0 { wide } else { wide * 0.5 });
                    let place = rng.below(2) == 0;
                    let run = in_session(|| {
                        let q = |i: u64, c: f64, h: f64| if h == 0.0 { S::from_f64(c) } else {
                            Sym::param_over(ParamSymbol::new(9100 + i), Interval::from_bounds(c - h, c + h), c - h, c + h)
                        };
                        let hp = if place { wide } else { 0.0 };
                        let o = Point2::new(q(1, 0.2, hp), q(2, -0.3, hp));
                        let path = turned_by(outline(name, o, q(3, l, hl.min(0.12 * big)), q(4, r, hr.min(0.12 * big))), turn);
                        let m = path.len();
                        let mut segs = Vec::new();
                        for i in 0..m {
                            let ((a, s), (b, _)) = (path[i], path[(i + 1) % m]);
                            match build_seg(a, b, s, Consistency::ByConstruction, band) {
                                Ok(s) => segs.push(s),
                                Err(_) => return None,
                            }
                        }
                        let (mut seg_ok, mut read_ok, mut why) = (true, true, String::new());
                        for i in 0..m {
                            for j in i + 1..m {
                                let mut ends = Vec::new();
                                if j == i + 1 { ends.push(SharedEnds::EndToStart); }
                                if (j + 1) % m == i { ends.push(SharedEnds::StartToEnd); }
                                let one = crate::validate::meeting((&segs[i], &segs[j]), &ends, band);
                                let two = read(&segs[i], &segs[j], &ends, band);
                                let (c1, c2) = (matches!(one, Ok(Meeting::Clear)), matches!(two, Ok(Meeting::Clear)));
                                seg_ok &= c1;
                                read_ok &= c2;
                                if c1 && !c2 {
                                    let two = format!("{two:?}");
                                    why = format!("pair {i} {j} seg clear, reader {}", &two[..two.len().min(160)]);
                                }
                            }
                        }
                        Some((seg_ok, read_ok, why))
                    });
                    match run {
                        None => unbuilt += 1,
                        Some((s, r2, why)) => {
                            by_seg += usize::from(s);
                            by_reader += usize::from(r2);
                            lost += usize::from(s && !r2);
                            won += usize::from(!s && r2);
                            if s && !r2 && eg.is_empty() { eg = format!(" e.g. l {l} r {r} hr {hr} place {place}: {why}"); }
                        }
                    }
                }
                println!("OUT {name} turn {turn} wide {wide}: n {n} unbuilt {unbuilt} seg {by_seg} reader {by_reader} LOST {lost} won {won}{eg}");
            }
        }
    }
}

// ---- the census's door: two parts of one spline that share the cut between them ----

use geom::{Curve3, NurbsCurve3};
use geom_brep::curve_pair::{Span, SpanEnd, apart_past_ends, parts_that_run_on};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Point3, Vec3};

fn spline<T: geom::StoresFoot>(d: usize, control: Vec<Point3<T>>) -> Curve3<T> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    let knots = Knots::from(KnotVector::clamped(knots, d).unwrap()).fixture_at(T::from_f64);
    let weights = control.iter().map(|_| T::one()).collect();
    Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
}

fn self_parts<T: geom::StoresFoot>(p: &[[f64; 2]], v: [T; 2], size: T, joined: bool) -> String {
    let band = band();
    let control: Vec<Point3<T>> = p.iter().map(|q| Point3::new(v[0] + size * k(q[0]), v[1] + size * k(q[1]), T::zero())).collect();
    let c = spline(3, control);
    let whole = Span::new(&c, (T::zero(), T::one()));
    let parts = match parts_that_run_on(&whole, band) { Ok(p) => p, Err(e) => return format!("no parts {e:?}") };
    let mut out = format!("{} parts:", parts.len());
    for w in parts.windows(2) {
        let (mut a, mut b) = (Span::new(&c, w[0]), Span::new(&c, w[1]));
        if joined {
            let at = c.eval(w[0].1);
            a = a.joined(SpanEnd::Stop, at, band);
            b = b.joined(SpanEnd::Start, at, band);
        }
        out += &format!(" {}", apart_past_ends(&a, &b, &[(SpanEnd::Stop, SpanEnd::Start)], Some(Vec3::unit_z()), band));
    }
    out
}

/// The parts of a spline that bends round, each against the next, sharing the cut
/// (`topo`'s `loop_crossing`, `Read::parts`), over a box of its place.
#[test]
#[ignore = "a review's probe"]
fn w3_cut_parts() {
    let hook: [&[[f64; 2]]; 3] = [
        &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        &[[0.0, 0.0], [1.5, 0.0], [1.5, 1.0], [0.5, 1.0], [-0.5, 1.4], [-0.2, 2.2]],
        &[[0.0, 0.0], [1.0, -0.2], [1.4, 0.8], [0.4, 1.4], [-0.6, 0.8], [-0.3, 0.3]],
    ];
    for (i, p) in hook.into_iter().enumerate() {
        println!("CUT {i} f64: {}", self_parts::<f64>(p, [0.3, 0.2], 1.0, false));
        for w in [0.0, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-4, 1e-2] {
            let b = |c: f64| Interval::from_bounds(c - w, c + w);
            println!("CUT {i} interval {w:e}: {} | joined {}", self_parts(p, [b(0.3), b(0.2)], Interval::from_f64(1.0), false), self_parts(p, [b(0.3), b(0.2)], Interval::from_f64(1.0), true));
            let s = |i: u32, c: f64| if w == 0.0 { S::from_f64(c) } else { Sym::param_over(ParamSymbol::new(9200 + u64::from(i)), b(c), c - w, c + w) };
            println!("CUT {i} sym {w:e}: {}", in_session(|| self_parts(p, [s(1, 0.3), s(2, 0.2)], s(3, 1.0), false)));
        }
    }
}

/// Two legs at a corner, each a line, an arc or an ellipse's in space and on boxes, as the
/// census has them: named at their vertices, and not.
#[test]
#[ignore = "a review's probe"]
fn w3_census() {
    let band = band();
    let zero = band.zero();
    let (seed, n) = (env("W3_SEED", 1.0) as u64, env("W3_N", 200.0) as usize);
    let mut tally = [0usize; 4];
    for i in 0..n {
        let mut rng = rng_of(seed, i);
        let kind = rng.below(4);
        let mut d = drawn(&mut rng, zero, kind, true);
        for leg in &mut d.legs {
            // A body's ends are each within one zero.
            if let Leg::Arc { n1, n2, .. } = leg { *n2 = (0.0, 0.0); let _ = n1; }
        }
        let w = [0.0, 1e-9, 1e-6, 1e-3][rng.below(4)];
        let tilt = rng.range(-1.0, 1.0);
        let run = |boxed: bool, plane: bool| -> Option<bool> {
            let b = |c: f64| if boxed { Interval::from_bounds(c - w, c + w) } else { Interval::from_f64(c) };
            let v2 = Point2::new(b(0.2), b(-0.1));
            let stops = [d.first_stops, !d.first_stops];
            let mk = |j: usize| -> Option<(Curve3<Interval>, (Interval, Interval), Point3<Interval>, Point3<Interval>)> {
                let (a, bb, s) = def::<Interval>(d.legs[j], stops[j], v2, Interval::from_f64(d.p[2 + 2 * j].0), Interval::from_f64(d.p[3 + 2 * j].0), zero);
                let l = |p: Point2<Interval>| Point3::new(p.x, p.y, p.x * Interval::from_f64(tilt * 0.0));
                Some(match s {
                    Segment::Line => {
                        let along = l(bb) - l(a);
                        let long = along.norm();
                        (Curve3::line(l(a), geom_core::UnitVec3::along(along / long)), (Interval::zero(), long), l(a), l(bb))
                    }
                    Segment::Arc(c) => {
                        let e = Ellipse2 { centre: c.centre, principal: UnitVec2::exact_x(), semi_u: c.radius, semi_v: c.radius, sweep: c.sweep };
                        placed(a, e, l(a), l(bb))?
                    }
                    Segment::Ellipse(e) => placed(a, e, l(a), l(bb))?,
                })
            };
            let (one, two) = (mk(0)?, mk(1)?);
            let sp = |x: &'_ (Curve3<Interval>, (Interval, Interval), Point3<Interval>, Point3<Interval>)| (x.1, x.2, x.3);
            let ((p1, a1, b1), (p2, a2, b2)) = (sp(&one), sp(&two));
            let s1 = Span::new(&one.0, p1).joined(SpanEnd::Start, a1, band).joined(SpanEnd::Stop, b1, band);
            let s2 = Span::new(&two.0, p2).joined(SpanEnd::Start, a2, band).joined(SpanEnd::Stop, b2, band);
            let ends = if stops[0] { (SpanEnd::Stop, SpanEnd::Start) } else { (SpanEnd::Start, SpanEnd::Stop) };
            Some(apart_past_ends(&s1, &s2, &[ends], plane.then(Vec3::unit_z), band))
        };
        let got = [run(false, true), run(true, true), run(true, false)];
        tally[usize::from(got[0] == Some(true)) + 2 * usize::from(got[1] == Some(true))] += 1;
        println!("CENSUS {i} kind {kind} {} w {w:e} {got:?}", d.kind);
    }
    println!("CENSUS tally {tally:?}");
}

type Placed = (Curve3<Interval>, (Interval, Interval), Point3<Interval>, Point3<Interval>);

fn placed(a: Point2<Interval>, e: Ellipse2<Interval>, p: Point3<Interval>, q: Point3<Interval>) -> Option<Placed> {
    let turn = if { use geom_core::test_support::RawEnds as _; e.sweep.hi() } < 0.0 { geom_core::ArcSweep::Cw } else { geom_core::ArcSweep::Ccw };
    let (c, stop) = geom_brep::placed_ellipse(a, e, turn, e.phase_at(a), geom_core::Affine3::identity()).ok()?;
    Some((c, (Interval::zero(), stop), p, q))
}

// ---- the stated figures ----

/// How far a segment's own start and stop are from its vertices, in zeros, as the plane
/// reader's span has them.
fn own_ends(d: Def<f64>, zero: f64) -> [f64; 2] {
    let (a, b) = (d.0, d.1);
    let run = Run { moved: matches!(d.2, Segment::Ellipse(_)), d, stops: false };
    let far = |p: P, q: Point2<f64>| (p.0 - q.x).hypot(p.1 - q.y) / zero;
    [far(run.at(0.0), a), far(run.at(1.0), b)]
}

/// The farthest that an arc's own ends stand where its checks pass: `W3_N` drawn.
#[test]
#[ignore = "a review's probe"]
fn w3_figures() {
    let band = band();
    let zero = band.zero();
    let n = env("W3_N", 100_000.0) as usize;
    let mut rng = rng_of(env("W3_SEED", 1.0) as u64, 0);
    let mut most: std::collections::BTreeMap<&str, ([f64; 2], usize, usize)> = Default::default();
    let mut note = |name: &'static str, ends: Option<[f64; 2]>| {
        let row = most.entry(name).or_default();
        row.1 += 1;
        if let Some(e) = ends {
            row.2 += 1;
            row.0 = [row.0[0].max(e[0]), row.0[1].max(e[1])];
        }
    };
    for _ in 0..n {
        let miss = |rng: &mut Rng, most: f64| {
            let (o, t) = (rng.range(0.6, most), rng.range(0.0, 6.28));
            (o * t.cos(), o * t.sin())
        };
        for (name, ell) in [("table circle", false), ("table ellipse", true)] {
            let (leg, s, t) = arc(&mut rng, zero, ell);
            let (n1, n2) = (miss(&mut rng, 1.3), miss(&mut rng, 1.3));
            let Leg::Arc { ratio, circle, lean, at, sweep, free, .. } = leg else { continue };
            let leg = Leg::Arc { ratio, circle, lean, at, sweep, n1, n2, free };
            let stops = rng.below(2) == 0;
            let d = def::<f64>(leg, stops, Point2::new(0.0, 0.0), s, t, zero);
            note(name, build_seg(d.0, d.1, d.2, Consistency::Decide, band).ok().filter(|s| !matches!(s.kind, crate::seg::SegKind::Line)).map(|_| own_ends(d, zero)));
            // Built the other way round by its own checks.
            let back = (d.1, d.0, match d.2 {
                Segment::Arc(a) => Segment::Arc(Arc2 { sweep: -a.sweep, ..a }),
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 { sweep: -e.sweep, ..e }),
                l => l,
            });
            let both = build_seg(d.0, d.1, d.2, Consistency::Decide, band).is_ok_and(|s| !matches!(s.kind, crate::seg::SegKind::Line));
            let other = build_seg(back.0, back.1, back.2, Consistency::Decide, band);
            if both { note(if ell { "ellipse, whose reverse is asked" } else { "circle, whose reverse is asked" }, other.ok().map(|_| own_ends(back, zero))); }
        }
        // Nearly round.
        let r = rng.log_uniform(0.01, 3.0);
        let g = rng.range(-0.55, 0.55) * zero;
        let leg = Leg::Arc { ratio: 0.0, circle: false, lean: rng.range(-1.0, 1.0), at: rng.range(0.0, 6.28), sweep: rng.range(-5.0, 5.0), n1: miss(&mut rng, 1.1), n2: miss(&mut rng, 1.1), free: true };
        let d = def::<f64>(leg, false, Point2::new(0.0, 0.0), r, r + g, zero);
        if let Ok(seg) = build_seg(d.0, d.1, d.2, Consistency::Decide, band) {
            let round = crate::round_leg::circle_for(&seg, &[], band).ok().flatten();
            note("round", round.map(|r| { let arc = w3_arc(&r); own_ends((d.0, d.1, Segment::Arc(arc)), zero) }));
            note("round, run back", round.map(|r| { let arc = w3_arc(&r); own_ends((d.1, d.0, Segment::Arc(Arc2 { sweep: -arc.sweep, ..arc })), zero) }));
        }
    }
    println!("FIG eps {zero:e} n {n}: name -> [most start, most stop], drawn, passed: {most:#?}");
}

type I = Interval;

/// The same of what the constructions decide, at `Interval`.
#[test]
#[ignore = "a review's probe"]
fn w3_built_figures() {
    use crate::{ArcSweep, Center, ConstructedSegment, Start, start, path::Stretched};
    let zero = band().zero();
    let tol = Tol::witness();
    let l = |x: f64| I::from_f64(x);
    let pt = |x: f64, y: f64| Point2::new(l(x), l(y));
    let mut rng = rng_of(env("W3_SEED", 1.0) as u64, 1);
    let mut most: std::collections::BTreeMap<String, [f64; 2]> = Default::default();
    let mut look = |name: &str, lp: crate::ConstructedLoop<I>| {
        let mid = |x: I| geom_core::interval::middle_of(x);
        let v: Vec<_> = lp.vertices().iter().map(|p| Point2::new(mid(p.x), mid(p.y))).collect();
        for (i, s) in lp.segments().iter().enumerate() {
            let s = match s {
                ConstructedSegment::Line { .. } => continue,
                ConstructedSegment::Arc { arc, .. } => Segment::Arc(Arc2 { centre: Point2::new(mid(arc.centre.x), mid(arc.centre.y)), radius: mid(arc.radius), sweep: mid(arc.sweep) }),
                ConstructedSegment::Ellipse { ellipse: e } => {
                    let u = e.principal.get();
                    Segment::Ellipse(Ellipse2 { centre: Point2::new(mid(e.centre.x), mid(e.centre.y)), principal: UnitVec2::normalized(geom_core::Vec2::new(mid(u.x), mid(u.y))), semi_u: mid(e.semi_u), semi_v: mid(e.semi_v), sweep: mid(e.sweep) })
                }
            };
            let (a, b) = (v[i], v[(i + 1) % v.len()]);
            let back = match s {
                Segment::Arc(a) => Segment::Arc(Arc2 { sweep: -a.sweep, ..a }),
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 { sweep: -e.sweep, ..e }),
                l => l,
            };
            for (way, d) in [("", (a, b, s)), (" run back", (b, a, back))] {
                let e = own_ends(d, zero);
                if e[1] > 1.05 || e[0] > 1.0 { println!("BIG {name} {i}{way} {e:?} {d:?} stored {:?}", lp.segments()[i]); }
                let row = most.entry(format!("{name} {i}{way}")).or_default();
                *row = [row[0].max(e[0]), row[1].max(e[1])];
            }
        }
    };
    let (mut built, mut tried) = (0, 0);
    for _ in 0..env("W3_N", 2000.0) as usize {
        let off = rng.range(-0.999, 0.999) * zero;
        tried += 5;
        let t = rng.range(0.4, 5.5);
        let r = 1.5 + off;
        if let Ok(p) = start(pt(1.5, 0.0)).arc_to(Center { c: pt(0.0, 0.0), winding: ArcSweep::Ccw, p: pt(r * t.cos(), r * t.sin()) }, tol).and_then(|p| p.line_to(pt(0.1, 0.05), tol)).and_then(|p| p.line_to(Start, tol)) {
            built += 1;
            look("center", p.loop_);
        }
        let (su, sv) = (rng.log_uniform(0.05, 20.0), 1.0);
        let t0 = rng.range(0.0, 6.28);
        let (e0, e1) = (t0, t0 + t);
        let g = (e1.cos() / su, e1.sin() / sv);
        let gl = g.0.hypot(g.1);
        let q = pt(su * e1.cos() + off * g.0 / gl, sv * e1.sin() + off * g.1 / gl);
        let spec = Stretched { c: pt(0.0, 0.0), along: geom_core::Vec2::new(l(1.0), l(0.0)), factor: l(su), winding: ArcSweep::Ccw, p: q };
        if let Ok(p) = start(pt(su * e0.cos(), sv * e0.sin())).ellipse_to(spec, tol).and_then(|p| p.line_to(pt(0.01, 0.003), tol)).and_then(|p| p.line_to(Start, tol)) {
            built += 1;
            look("ellipse", p.loop_);
        }
        let half = l(off);
        if let Ok(p) = start(Point2::new(l(0.5) + half, l(-0.5))).toward(l(0.0), l(1.0), tol).and_then(|p| p.fillet_arc(l(0.25), Center { c: pt(0.0, 0.0), winding: ArcSweep::Cw, p: pt(0.0, -1.0) }, tol)).and_then(|p| p.line_to(Start, tol)) {
            built += 1;
            look("fillet on touching offsets", p.loop_);
        }
        if let Ok(p) = start(pt(0.5, -0.5)).toward(l(0.0), l(1.0), tol).and_then(|p| p.line(l(0.5) + l(0.375).sqrt() + half, tol)).and_then(|p| p.tangent().fillet_arc(l(0.125), Center { c: pt(0.0, 0.0), winding: ArcSweep::Cw, p: pt(0.0, -1.0) }, tol)).and_then(|p| p.line_to(Start, tol)) {
            built += 1;
            look("fillet springing at an end", p.loop_);
        }
    }
    println!("BUILT eps {zero:e} built {built} of {tried}: {most:#?}");
}

fn w3_arc(r: &crate::round_leg::Round<f64>) -> Arc2<f64> { r.arc }

/// Whole outlines through `validate`, `validate_recording` and `validate_guided`: one line a
/// draw, to set beside another tree's. Ellipse arcs a little off round among them.
#[test]
#[ignore = "a review's probe"]
fn w3_validates() {
    use crate::{Profile, ProfileLoop, SketchPlane};
    let tol = Tol::witness();
    let zero = band().zero();
    let n = env("W3_N", 4.0) as usize;
    fn made<T: Decide>(name: &str, l: T, r: T, off_round: f64, turn: f64, back: bool) -> Profile<T> {
        let mut path = turned_by(outline(name, Point2::new(k::<T>(0.2), k(-0.3)), l, r), turn);
        if off_round != 0.0 {
            for (_, s) in &mut path {
                if let Segment::Arc(a) = *s {
                    *s = Segment::Ellipse(Ellipse2 { centre: a.centre, principal: UnitVec2::exact_x(), semi_u: a.radius, semi_v: a.radius + k(off_round), sweep: a.sweep });
                }
            }
        }
        if back {
            let m = path.len();
            path = (0..m).map(|i| {
                let (v, s) = (path[(m - i) % m].0, path[m - 1 - i].1);
                (v, match s {
                    Segment::Arc(a) => Segment::Arc(Arc2 { sweep: T::zero() - a.sweep, ..a }),
                    Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 { sweep: T::zero() - e.sweep, ..e }),
                    l => l,
                })
            }).collect();
        }
        let (vertices, segments) = path.into_iter().unzip();
        Profile::new(SketchPlane::xy(), vec![ProfileLoop { vertices, segments }])
    }
    let said = |s: String| s.split(|c: char| !(c.is_alphanumeric() || c == '_')).take(5).collect::<Vec<_>>().join(".");
    for (which, name) in OUTLINES.into_iter().enumerate() {
        let mut rng = rng_of(env("W3_SEED", 1.0) as u64, which);
        for _ in 0..n {
            let (l, r) = (rng.range(1.0, 2.0), rng.range(0.25, 0.9));
            let turn = [0.0, 0.4][rng.below(2)];
            let back = rng.below(2) == 0;
            for round in [0.0, 0.2, 0.9, 5.0, 100.0] {
                let near = made(name, l, r, round * zero, turn, back).validate_recording(tol);
                let f = near.as_ref().map_or_else(|e| said(format!("{e:?}")), |_| "ok".into());
                let d = made(name, geom_core::Dual::<f64>::from_f64(l), k(r), round * zero, turn, back).validate(tol).map_or_else(|e| said(format!("{e:?}")), |_| "ok".into());
                let mut out = format!("VAL {name} l {l:.4} r {r:.4} turn {turn} back {back} round {round} f64 {f} dual {d}");
                if let Ok((_, record)) = &near {
                    for wide in [0.0, 1e-3, 0.01] {
                        let got = in_session(|| {
                            let q = |i: u64, c: f64| if wide == 0.0 { S::from_f64(c) } else { Sym::param_over(ParamSymbol::new(9300 + i), Interval::from_bounds(c - wide, c + wide), c - wide, c + wide) };
                            made(name, q(1, l), q(2, r), round * zero, turn, back).validate_guided(tol, record).map_or_else(|e| said(format!("{e:?}")), |_| "ok".into())
                        });
                        out += &format!(" sym {wide}: {got}");
                    }
                }
                println!("{out}");
            }
        }
    }
}

/// Sketches with an ellipse arc (read by this reader today) through `validate_guided`, by a
/// record of the nominal's and of another size's.
#[test]
#[ignore = "a review's probe"]
fn w3_live() {
    use crate::{Profile, ProfileLoop, SketchPlane};
    use std::f64::consts::{FRAC_PI_2, PI};
    let tol = Tol::witness();
    let n = env("W3_N", 24.0) as usize;
    fn made<T: Decide>(name: &str, l: T, r: T, tall: T, turn: f64) -> Profile<T> {
        let z = T::zero();
        let at = |x: T, y: T| Point2::new(x + k(0.1), y - k(0.2));
        let e = |cx: T, cy: T, u: T, v: T, sweep: f64| Segment::Ellipse(Ellipse2 { centre: at(cx, cy), principal: if turn == 0.0 { UnitVec2::exact_x() } else { UnitVec2::of_angle(k(turn)) }, semi_u: u, semi_v: v, sweep: k(sweep) });
        let c = |x: f64| k::<T>(x);
        let path = match name {
            "half ellipse on a line" => vec![(at(l - r, z), Segment::Line), (at(l + r, z), e(l, z, r, tall, PI))],
            "arched door" => vec![(at(-r, -l), Segment::Line), (at(r, -l), Segment::Line), (at(r, z), e(z, z, r, tall, PI)), (at(-r, z), Segment::Line)],
            "ellipse corner" => vec![(at(z, z), Segment::Line), (at(l + r, z), Segment::Line), (at(l + r, l), e(l, l, r, tall, FRAC_PI_2)), (at(l, l + tall), Segment::Line), (at(z, l + tall), Segment::Line)],
            "two half ellipses" => vec![(at(r, z), e(z, z, r, tall, PI)), (at(-r, z), e(z, z, r, l, PI))],
            "slender" => vec![(at(l - r, z), Segment::Line), (at(l + r, z), e(l, z, r, tall * c(0.05), PI))],
            "ellipse and an arc" => vec![(at(r, z), e(z, z, r, tall, PI)), (at(-r, z), Segment::Arc(Arc2 { centre: at(z, z), radius: r, sweep: c(PI) }))],
            _ => vec![(at(r, z), e(z, z, r, tall, PI)), (at(-r, z), Segment::Arc(Arc2 { centre: at(z, r * c(0.75)), radius: r * c(1.25), sweep: c(2.0 * 0.8f64.asin()) }))],
        };
        let path = if turn == 0.0 { path } else { turned_by(path.into_iter().map(|(q, s)| (q, s)).collect(), turn).into_iter().map(|(q, s)| (q, match s {
            Segment::Ellipse(e) => { let (cs, sn) = (k::<T>(turn.cos()), k::<T>(turn.sin())); let q = e.centre; Segment::Ellipse(Ellipse2 { centre: Point2::new(q.x * cs - q.y * sn, q.x * sn + q.y * cs), ..e }) }
            s => s,
        })).collect() };
        let (vertices, segments) = path.into_iter().unzip();
        Profile::new(SketchPlane::xy(), vec![ProfileLoop { vertices, segments }])
    }
    for name in ["half ellipse on a line", "arched door", "ellipse corner", "two half ellipses", "slender", "ellipse and an arc", "lens"] {
        for turn in [0.0, 0.4] {
            let mut rng = rng_of(env("W3_SEED", 11.0) as u64, 1);
            let mut ok = [[0usize; 4]; 2];
            let (mut point, mut moved_answers) = (0, 0);
            let start = Instant::now();
            for _ in 0..n {
                if start.elapsed().as_secs_f64() > env("W3_SECS", 60.0) { break; }
                let (l, r, t) = (rng.range(1.0, 1.6), rng.range(0.4, 0.9), rng.range(0.3, 1.2));
                let Ok((_, rec)) = made(name, l, r, t, turn).validate_recording(tol) else { continue };
                let Ok((_, other)) = made(name, l + 0.05, r - 0.03, t + 0.04, turn).validate_recording(tol) else { continue };
                point += 1;
                for (w, wide) in [0.0, 1e-3, 1e-2, 1e-1].into_iter().enumerate() {
                    let run = |record: &crate::CanonicalStructure| in_session(|| {
                        let q = |i: u64, c: f64| if wide == 0.0 { S::from_f64(c) } else { Sym::param_over(ParamSymbol::new(9400 + i), Interval::from_bounds(c - wide, c + wide), c - wide, c + wide) };
                        made(name, q(1, l), if env("W3_BOXR", 1.0) > 0.0 { q(2, r) } else { S::from_f64(r) }, q(3, t), turn).validate_guided(tol, record).is_ok()
                    });
                    let (a, b) = (run(&rec), run(&other));
                    ok[0][w] += usize::from(a);
                    ok[1][w] += usize::from(b);
                    moved_answers += usize::from(a != b);
                }
            }
            println!("LIVE {name} turn {turn}: {point} valid at the nominal; of them at ±0, 1e-3, 1e-2, 1e-1 {:?}, by another size's record {:?}, answers that differ by the record {moved_answers}", ok[0], ok[1]);
        }
    }
}

/// The axis that `direction_of` takes, near where the other component changes sign.
#[test]
#[ignore = "a review's probe"]
fn w3_axis() {
    use geom_core::spline::SpanLocate as _;
    for (c, h) in [(1.0, 0.1), (-1.0, 0.1), (1e-3, 0.9e-3), (1e-9, 0.9e-9), (1e-12, 0.5e-12), (0.0, 1e-3), (1e-3, 1e-3), (1e-3, 2e-3), (-1e-12, 0.5e-12)] {
        in_session(|| {
            let x: S = Sym::param_over(ParamSymbol::new(9500), Interval::from_bounds(c - h, c + h), c - h, c + h);
            let p: S = Sym::param_over(ParamSymbol::new(9501), Interval::from_bounds(-0.5, 0.5), -0.5, 0.5);
            let zero = (p + x) - p - x;
            for (way, w) in [("x", geom_core::Vec2::new(x, zero)), ("y", geom_core::Vec2::new(zero, x))] {
                let (d, long) = crate::seg::direction_of(w);
                let d = d.get();
                println!("AXIS {way} {c:e} +- {h:e}: d ({:?}, {:?}) long {:?}", d.x.structure_ends(), d.y.structure_ends(), long.structure_ends());
            }
        });
    }
}

/// Why an ellipse outline is refused over a box, by which sizes are boxed.
#[test]
#[ignore = "a review's probe"]
fn w3_why() {
    use crate::{Profile, ProfileLoop, SketchPlane};
    use std::f64::consts::PI;
    let tol = Tol::witness();
    // `l` and `r` along the floor, `tall` the other semi-axis, `deep` the walls' depth.
    fn made<T: Decide>(name: &str, l: T, r: T, tall: T, deep: T) -> Profile<T> {
        let z = T::zero();
        let e = |u: T| Segment::Ellipse(Ellipse2 { centre: Point2::new(l, z), principal: UnitVec2::exact_x(), semi_u: u, semi_v: tall, sweep: k(PI) });
        let path = match name {
            "on a line" => vec![(Point2::new(l - r, z), Segment::Line), (Point2::new(l + r, z), e(r))],
            "on walls" => vec![(Point2::new(l - r, z - deep), Segment::Line), (Point2::new(l + r, z - deep), Segment::Line), (Point2::new(l + r, z), e(r)), (Point2::new(l - r, z), Segment::Line)],
            _ => vec![(Point2::new(l - r - k(0.3), z - deep), Segment::Line), (Point2::new(l + r + k(0.3), z - deep), Segment::Line), (Point2::new(l + r, z), e(r)), (Point2::new(l - r, z), Segment::Line)],
        };
        let (vertices, segments) = path.into_iter().unzip();
        Profile::new(SketchPlane::xy(), vec![ProfileLoop { vertices, segments }])
    }
    let c = [1.3, 0.7, 0.45, 0.9];
    for name in ["on a line", "on walls", "on slanted walls"] {
        let (_, rec) = made(name, c[0], c[1], c[2], c[3]).validate_recording(tol).unwrap();
        for boxed in [[0, 0, 0, 1], [0, 0, 1, 0], [0, 1, 0, 0], [1, 0, 0, 0], [0, 1, 1, 0], [1, 1, 1, 1]] {
            for wide in [1e-3, 1e-2, 1e-1] {
                in_session(|| {
                    let q = |i: usize| if boxed[i] == 0 { S::from_f64(c[i]) } else { Sym::param_over(ParamSymbol::new(9600 + i as u64), Interval::from_bounds(c[i] - wide, c[i] + wide), c[i] - wide, c[i] + wide) };
                    let got = made(name, q(0), q(1), q(2), q(3)).validate_guided(tol, &rec);
                    let said = match got { Ok(_) => "VALID".to_string(), Err(e) => format!("{e:?}").chars().take(330).collect() };
                    println!("WHY {name} boxed [l,r,tall,deep]={boxed:?} {wide:e}: {said}");
                });
            }
        }
    }
}

/// Half an ellipse on a line, and on walls, built by the path's own doors and read through
/// `ConstructedProfile::validate_guided`, by which sizes are boxed; and the same as a table.
#[test]
#[ignore = "a review's probe"]
fn w3_doors() {
    use crate::{ArcSweep, ConstructedLoop, ConstructedProfile, Start, SketchPlane, path::Stretched, start};
    let tol = Tol::witness();
    fn made<T: Decide + geom::StoresFoot>(name: &str, l: T, r: T, tall: T, deep: T, tol: Tol) -> Result<ConstructedLoop<T>, String> {
        let z = T::zero();
        let p = |x, y| Point2::new(x, y);
        let spec = Stretched { c: p(l, z), along: geom_core::Vec2::new(T::one(), z), factor: r / tall, winding: ArcSweep::Ccw, p: p(l - r, z) };
        let s = |e: crate::PathError<T>| format!("{e:?}").chars().take(160).collect::<String>();
        let path = start(p(l + r, z)).ellipse_to(spec, tol).map_err(s)?;
        Ok(match name {
            "on a line" => path.line_to(Start, tol).map_err(s)?,
            "on walls" => path.line_to(p(l - r, z - deep), tol).map_err(s)?.line_to(p(l + r, z - deep), tol).map_err(s)?.line_to(Start, tol).map_err(s)?,
            _ => path.line_to(p(l - r - k(0.3), z - deep), tol).map_err(s)?.line_to(p(l + r + k(0.3), z - deep), tol).map_err(s)?.line_to(Start, tol).map_err(s)?,
        }.loop_)
    }
    let n = env("W3_N", 12.0) as usize;
    for name in ["on a line", "on walls", "on slanted walls"] {
        for boxed in [[0, 0, 0, 1], [0, 0, 1, 0], [0, 1, 0, 0], [1, 0, 0, 0], [0, 1, 1, 0], [1, 1, 0, 0], [1, 0, 1, 0], [1, 1, 1, 1]] {
            let mut rng = rng_of(env("W3_SEED", 11.0) as u64, 1);
            let (mut ok, mut of) = ([0; 3], 0);
            let mut why = std::collections::BTreeMap::<String, usize>::new();
            for _ in 0..n {
                let c = [rng.range(1.0, 1.6), rng.range(0.4, 0.9), rng.range(0.3, 1.2), rng.range(0.5, 1.0)];
                let Ok(at) = made(name, c[0], c[1], c[2], c[3], tol) else { continue };
                let Ok((_, rec)) = ConstructedProfile::new(SketchPlane::xy(), vec![at]).validate_recording(tol) else { continue };
                of += 1;
                for (w, wide) in [1e-3, 1e-2, 1e-1].into_iter().enumerate() {
                    in_session(|| {
                        let q = |i: usize| if boxed[i] == 0 { S::from_f64(c[i]) } else { Sym::param_over(ParamSymbol::new(9700 + i as u64), Interval::from_bounds(c[i] - wide, c[i] + wide), c[i] - wide, c[i] + wide) };
                        match made(name, q(0), q(1), q(2), q(3), tol) {
                            Err(e) => *why.entry(format!("built: {}", &e[..e.len().min(70)])).or_default() += 1,
                            Ok(lp) => match ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate_guided(tol, &rec) {
                                Ok(_) => ok[w] += 1,
                                Err(e) => *why.entry(format!("read: {}", format!("{e:?}").chars().take(110).collect::<String>())).or_default() += 1,
                            },
                        }
                    });
                }
            }
            println!("DOOR {name} boxed [l,r,tall,deep]={boxed:?}: of {of} valid at the nominal, at 1e-3, 1e-2, 1e-1 {ok:?} {why:?}");
        }
    }
}
