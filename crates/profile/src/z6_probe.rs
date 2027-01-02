//! Review probe (z6) for PR 11943: joints over a box, judged by an oracle of the
//! reviewer's own. Not part of the PR. Dials by environment:
//!
//! - `Z6_DRAWS` how many joints to draw (default 200);
//! - `Z6_MODE` `linearc` (default), `circles`, `ell`, `all`;
//! - `Z6_SEED` a seed (default 1);
//! - `Z6_OFFSET` where the vertex stands, in metres from the origin on both axes
//!   (default 0.3 and -0.2);
//! - `Z6_ORDER` `1` to read each pair both ways round.

#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]

use core::f64::consts::{PI, TAU};

use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Decide, Ellipse2, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules,
    Tol, UnitVec2,
};
use test_utils::fuzz::Rng;

use crate::Segment;
use crate::meeting::read;
use crate::seg::{Consistency, Seg, SharedEnds, build_seg};
use crate::validate::Meeting;

type Lane = Sym<Interval>;
type V2 = (f64, f64);

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn in_session<R>(run: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), run).0
}

fn param(name: &str, c: f64, h: f64) -> Lane {
    if h == 0.0 {
        return Lane::from_f64(c);
    }
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
        c - h,
        c + h,
    )
}

fn env<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok().and_then(|raw| raw.trim().parse().ok())
}

fn add(p: V2, q: V2) -> V2 {
    (p.0 + q.0, p.1 + q.1)
}
fn sub(p: V2, q: V2) -> V2 {
    (p.0 - q.0, p.1 - q.1)
}
fn mul(p: V2, k: f64) -> V2 {
    (p.0 * k, p.1 * k)
}
fn norm(p: V2) -> f64 {
    p.0.hypot(p.1)
}
fn rot(p: V2, angle: f64) -> V2 {
    let (s, c) = angle.sin_cos();
    (c * p.0 - s * p.1, s * p.0 + c * p.1)
}
fn unit(angle: f64) -> V2 {
    (angle.cos(), angle.sin())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Kind {
    Line,
    Circ,
    Ell,
}

/// One leg of a joint, stated from the vertex.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LegSpec {
    pub kind: Kind,
    /// A line's way out of the vertex.
    pub dir: f64,
    /// `semi_v / semi_u`.
    pub ratio: f64,
    /// The principal direction's angle.
    pub psi: f64,
    /// The phase at the vertex.
    pub e0: f64,
    /// Which way the phase goes away from the vertex.
    pub sigma: f64,
    /// How much phase the leg sweeps.
    pub omega: f64,
    /// The stored start's miss along the carrier's normal, in zeros.
    pub rho: f64,
    /// The landing's miss, in zeros.
    pub land: V2,
    /// Whether the stored leg ends at the vertex.
    pub stops: bool,
    /// Whether `semi_v` is a size of its own.
    pub own_b: bool,
}

impl LegSpec {
    /// The carrier's outward normal at the phase `e`, a unit.
    fn normal(&self, e: f64) -> V2 {
        let n = (self.ratio * e.cos(), e.sin());
        rot(mul(n, 1.0 / norm(n)), self.psi)
    }

    /// The way out of the vertex, a unit.
    pub fn away(&self) -> V2 {
        match self.kind {
            Kind::Line => unit(self.dir),
            Kind::Circ | Kind::Ell => {
                let t = (-self.sigma * self.e0.sin(), self.sigma * self.ratio * self.e0.cos());
                rot(mul(t, 1.0 / norm(t)), self.psi)
            }
        }
    }

    /// The signed curvature at the vertex, to the left of the way out, of a leg of size
    /// `size`.
    pub fn bend(&self, size: f64) -> f64 {
        match self.kind {
            Kind::Line => 0.0,
            Kind::Circ | Kind::Ell => {
                let (s, c) = self.e0.sin_cos();
                self.sigma * self.ratio / (size * (s * s + self.ratio * self.ratio * c * c).powf(1.5))
            }
        }
    }

    /// (the vertex less the carrier's own end there, the stored far end less the
    /// carrier's own far end), in metres.
    fn misses(&self, zero: f64) -> (V2, V2) {
        let e1 = self.e0 + self.sigma * self.omega;
        let (n0, n1) = (self.normal(self.e0), self.normal(e1));
        let land = mul(self.land, zero);
        let rho = self.rho * zero;
        match (self.kind, self.stops) {
            (Kind::Line, _) => ((0.0, 0.0), (0.0, 0.0)),
            // It starts at the vertex, off its carrier by `rho` along the normal, and
            // the far end is where that lands, and `land` more.
            (Kind::Circ, false) => (mul(n0, rho), add(mul(n1, rho), land)),
            (Kind::Ell, false) => (mul(n0, rho), add(mul(n0, rho), land)),
            // It starts at the far end, off by `rho`, and the vertex is where that lands
            // and `land` more.
            (Kind::Circ, true) => (add(mul(n0, rho), land), mul(n1, rho)),
            (Kind::Ell, true) => (add(mul(n1, rho), land), mul(n1, rho)),
        }
    }
}

pub(crate) struct Stored<T: Real> {
    pub a: Point2<T>,
    pub b: Point2<T>,
    pub seg: Segment<T>,
}

/// The stored segment of `leg` at the vertex `v`, of size `size` (and `size_b`).
pub(crate) fn stored<T: Real>(leg: &LegSpec, v: Point2<T>, size: T, size_b: T, zero: f64) -> Stored<T> {
    let k = T::from_f64;
    let plus = |p: Point2<T>, (x, y): V2| Point2::new(p.x + k(x), p.y + k(y));
    if leg.kind == Kind::Line {
        let d = unit(leg.dir);
        // A line that is `own_b` ends `size_b` to its left of where it points.
        let far = if leg.own_b {
            Point2::new(
                v.x + size * k(d.0) - size_b * k(d.1),
                v.y + size * k(d.1) + size_b * k(d.0),
            )
        } else {
            Point2::new(v.x + size * k(d.0), v.y + size * k(d.1))
        };
        let (a, b) = if leg.stops { (far, v) } else { (v, far) };
        return Stored {
            a,
            b,
            seg: Segment::Line,
        };
    }
    let (semi_u, semi_v) = (
        size,
        if leg.kind == Kind::Circ {
            size
        } else if leg.own_b {
            size_b
        } else {
            size * k(leg.ratio)
        },
    );
    let (vertex_miss, far_miss) = leg.misses(zero);
    let p0 = plus(v, mul(vertex_miss, -1.0));
    let e1 = leg.e0 + leg.sigma * leg.omega;
    let (sp, cp) = leg.psi.sin_cos();
    let turned = |x: T, y: T| (x * k(cp) - y * k(sp), x * k(sp) + y * k(cp));
    let (cx, cy) = turned(semi_u * k(leg.e0.cos()), semi_v * k(leg.e0.sin()));
    let centre = Point2::new(p0.x - cx, p0.y - cy);
    let (dx, dy) = turned(
        semi_u * k(e1.cos() - leg.e0.cos()),
        semi_v * k(e1.sin() - leg.e0.sin()),
    );
    let q = Point2::new(p0.x + dx, p0.y + dy);
    let far = plus(q, far_miss);
    let sweep = k(if leg.stops {
        -leg.sigma * leg.omega
    } else {
        leg.sigma * leg.omega
    });
    let seg = if leg.kind == Kind::Circ {
        Segment::Arc(Arc2 {
            centre,
            radius: semi_u,
            sweep,
        })
    } else {
        Segment::Ellipse(Ellipse2 {
            centre,
            principal: if leg.psi == 0.0 {
                UnitVec2::exact_x()
            } else {
                UnitVec2::of_angle(k(leg.psi))
            },
            semi_u,
            semi_v,
            sweep,
        })
    };
    let (a, b) = if leg.stops { (far, v) } else { (v, far) };
    Stored { a, b, seg }
}

// ---------------------------------------------------------------------------------
// The oracle: the two legs as the curves that are run, at one member, in `f64`.
// ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub(crate) enum Curve {
    Line {
        /// From the vertex end.
        from: V2,
        to: V2,
    },
    Conic {
        c: V2,
        psi: f64,
        a: f64,
        b: f64,
        /// The phase at the vertex end.
        ph: f64,
        /// The signed phase swept away from the vertex.
        sw: f64,
    },
}

impl Curve {
    /// The curve that the stored segment runs, from its end at the vertex.
    pub fn of(s: &Stored<f64>, stops: bool) -> Self {
        let pt = |p: Point2<f64>| (p.x, p.y);
        match s.seg {
            Segment::Line => {
                let (from, to) = if stops { (s.b, s.a) } else { (s.a, s.b) };
                Self::Line {
                    from: pt(from),
                    to: pt(to),
                }
            }
            Segment::Arc(arc) => {
                // The circle of the stored centre and radius, from the stored start's
                // radial, through the stored sweep.
                let w = sub(pt(s.a), pt(arc.centre));
                let start = w.1.atan2(w.0);
                let (ph, sw) = if stops {
                    (start + arc.sweep, -arc.sweep)
                } else {
                    (start, arc.sweep)
                };
                Self::Conic {
                    c: pt(arc.centre),
                    psi: 0.0,
                    a: arc.radius,
                    b: arc.radius,
                    ph,
                    sw,
                }
            }
            Segment::Ellipse(e) => {
                // The stored ellipse moved to pass through its start vertex at that
                // vertex's foot's phase (`Ellipse2::point_from`).
                let phase = e.phase_at(s.a).get();
                let start = phase.y.atan2(phase.x);
                let p = e.principal.get();
                let psi = p.y.atan2(p.x);
                let on = rot((e.semi_u * start.cos(), e.semi_v * start.sin()), psi);
                let c = sub(pt(s.a), on);
                let (ph, sw) = if stops {
                    (start + e.sweep, -e.sweep)
                } else {
                    (start, e.sweep)
                };
                Self::Conic {
                    c,
                    psi,
                    a: e.semi_u,
                    b: e.semi_v,
                    ph,
                    sw,
                }
            }
        }
    }

    /// The point at the share `u` of the leg from the vertex.
    pub fn at(&self, u: f64) -> V2 {
        match *self {
            Self::Line { from, to } => add(from, mul(sub(to, from), u)),
            Self::Conic {
                c,
                psi,
                a,
                b,
                ph,
                sw,
            } => {
                // From the vertex end, so that no radius cancels.
                let half = u * sw / 2.0;
                let chord = 2.0 * half.sin();
                let mid = ph + half;
                let from = add(c, rot((a * ph.cos(), b * ph.sin()), psi));
                add(from, rot((-a * chord * mid.sin(), b * chord * mid.cos()), psi))
            }
        }
    }

    pub fn length(&self) -> f64 {
        match *self {
            Self::Line { from, to } => norm(sub(to, from)),
            Self::Conic { a, b, sw, .. } => a.max(b) * sw.abs(),
        }
    }

    /// (how far `p` is from the leg, its signed offset from the carrier, whether it is
    /// beside the leg).
    pub fn off(&self, p: V2) -> (f64, f64, bool) {
        let ends = norm(sub(p, self.at(0.0))).min(norm(sub(p, self.at(1.0))));
        match *self {
            Self::Line { from, to } => {
                let d = sub(to, from);
                let len = norm(d);
                let w = sub(p, from);
                let along = (w.0 * d.0 + w.1 * d.1) / len;
                let side = (d.0 * w.1 - d.1 * w.0) / len;
                let beside = along >= 0.0 && along <= len;
                (if beside { side.abs() } else { ends }, side, beside)
            }
            Self::Conic {
                c,
                psi,
                a,
                b,
                ph,
                sw,
            } => {
                // Stated from the vertex end's own point, so that the level does not
                // cancel against the radius.
                let u = (ph.cos(), ph.sin());
                let from = add(c, rot((a * u.0, b * u.1), psi));
                let q = rot(sub(p, from), -psi);
                let w = (q.0 / a, q.1 / b);
                // |u + w|² − 1 = |w|² + 2 u·w
                let level = w.0 * w.0 + w.1 * w.1 + 2.0 * (u.0 * w.0 + u.1 * w.1);
                let x = (u.0 + w.0, u.1 + w.1);
                let n = norm(x);
                // n − 1 = level / (n + 1); the gradient of n is (x/a, y/b)/n.
                let rise = level / (n + 1.0);
                let steep = (x.0 / a).hypot(x.1 / b) / n;
                let signed = rise / steep;
                let turned = (u.0 * w.1 - u.1 * w.0).atan2(1.0 + u.0 * w.0 + u.1 * w.1);
                let gone = (turned * sw.signum()).rem_euclid(TAU);
                // A whole turn less a hair is beside too, coming back to the vertex.
                let beside = gone <= sw.abs() || gone > TAU - 1e-12;
                (if beside { signed.abs() } else { ends }, signed, beside)
            }
        }
    }
}

/// What the walk of one leg along the other found.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Found {
    /// The two left each other's band and then crossed or came within the zero: how
    /// far from the vertex, in zeros (0 where it did not happen).
    pub strict: f64,
    /// The least that the two came to each other after leaving the band, in zeros.
    pub back: f64,
    /// Where that was, from the vertex, in zeros.
    pub back_at: f64,
    /// The deepest lobe, short of the band, that closes in a crossing past 13 zeros
    /// from the vertex, in zeros.
    pub lobe: f64,
    /// Where that crossing is, in zeros.
    pub lobe_at: f64,
    /// Any crossing past 13 zeros from the vertex.
    pub crosses: bool,
    /// The farthest crossing, in zeros from the vertex, before which the two never
    /// part by more than a zero.
    pub shallow: f64,
}

impl Found {
    fn merge(&mut self, o: Found) {
        if o.strict > self.strict {
            self.strict = o.strict;
        }
        if o.back < self.back {
            self.back = o.back;
            self.back_at = o.back_at;
        }
        if o.lobe > self.lobe {
            self.lobe = o.lobe;
            self.lobe_at = o.lobe_at;
        }
        self.crosses |= o.crosses;
        self.shallow = self.shallow.max(o.shallow);
    }
    pub fn none() -> Self {
        Self {
            back: f64::INFINITY,
            ..Self::default()
        }
    }
}

/// Walks `one` out from the vertex `v` against `two`.
pub(crate) fn walk(one: &Curve, two: &Curve, v: V2, zero: f64) -> Found {
    let esc = 10.0 * zero;
    let near = 13.0 * zero;
    let len = one.length();
    let mut found = Found::none();
    let first = (0.01 * zero / len).min(0.5);
    // One part in a hundred a step, and never more than a five-hundredth of the leg.
    let mut us = Vec::new();
    let mut u = first;
    while u < 1.0 {
        us.push(u);
        u += (u * 0.01).min(0.002);
    }
    us.push(1.0);
    let read = |u: f64| {
        let p = one.at(u);
        let (d, signed, beside) = two.off(p);
        (d, signed, beside, norm(sub(p, v)))
    };
    let pts: Vec<_> = us.iter().map(|&u| read(u)).collect();
    let mut deepest = 0.0_f64;
    let mut left = false;
    let mut event = |found: &mut Found, value: f64, at: f64, crossing: bool, deepest: f64, left: bool| {
        if at <= near {
            return;
        }
        if crossing {
            found.crosses = true;
        }
        if left {
            if value < found.back {
                found.back = value / zero;
                found.back_at = at / zero;
            }
            if value < zero {
                found.strict = found.strict.max(at / zero);
            }
        } else if crossing {
            if deepest / zero > found.lobe {
                found.lobe = deepest / zero;
                found.lobe_at = at / zero;
            }
            if deepest <= zero {
                found.shallow = found.shallow.max(at / zero);
            }
        }
    };
    for i in 0..pts.len() {
        let (d, signed, beside, at) = pts[i];
        if i > 0 {
            let (_, was, was_beside, was_at) = pts[i - 1];
            if beside && was_beside && was * signed < 0.0 {
                event(&mut found, 0.0, was_at, true, deepest, left);
            }
            // The signed offset turns back toward zero between the two beside it: a
            // touch or a pair of crossings, found by the least of its size there.
            if i + 1 < pts.len() {
                let (_, next, next_beside, _) = pts[i + 1];
                if beside
                    && was_beside
                    && next_beside
                    && signed.abs() <= was.abs()
                    && signed.abs() <= next.abs()
                    && was * signed > 0.0
                    && next * signed > 0.0
                {
                    let (mut lo, mut hi) = (us[i - 1], us[i + 1]);
                    let g = 0.618_033_988_749_894_9;
                    let size = |u: f64| read(u).1 * signed.signum();
                    for _ in 0..60 {
                        let (m1, m2) = (hi - g * (hi - lo), lo + g * (hi - lo));
                        if size(m1) < size(m2) {
                            hi = m2;
                        } else {
                            lo = m1;
                        }
                    }
                    let least = read(0.5 * (lo + hi));
                    let value = (least.1 * signed.signum()).max(0.0);
                    event(&mut found, value, least.3, value == 0.0, deepest, left);
                }
            }
        }
        // The far end, and any place not beside the other, by its distance.
        if i + 1 == pts.len() || !beside {
            event(&mut found, d, at, false, deepest, left);
        }
        deepest = deepest.max(d);
        if d > esc {
            left = true;
        }
    }
    found
}

/// Both walks of the two legs at one member.
pub(crate) fn judge(s1: &Stored<f64>, s2: &Stored<f64>, stops: [bool; 2], v: V2, zero: f64) -> Found {
    let (one, two) = (Curve::of(s1, stops[0]), Curve::of(s2, stops[1]));
    let mut found = walk(&one, &two, v, zero);
    found.merge(walk(&two, &one, v, zero));
    found
}

// ---------------------------------------------------------------------------------
// The draws.
// ---------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub(crate) struct Draw {
    pub legs: [LegSpec; 2],
    pub sizes: [f64; 2],
    pub sizes_b: [f64; 2],
    /// Half widths: the vertex's, the two sizes', the two second sizes'.
    pub wide: [f64; 5],
    pub kind: usize,
}

fn any_conic(rng: &mut Rng, kind: Kind, zero: f64) -> (LegSpec, f64) {
    let ratio = match kind {
        Kind::Ell if rng.below(2) == 0 => rng.log_uniform(0.02, 50.0),
        Kind::Ell => rng.range(0.3, 1.7),
        _ => 1.0,
    };
    let miss = |rng: &mut Rng| [0.0, 0.5, 0.97, -0.5, -0.97][rng.below(5)];
    let land = {
        let off = [0.0, 0.5, 0.97][rng.below(3)];
        mul(unit(rng.range(0.0, TAU)), off)
    };
    let size = if rng.below(3) == 0 {
        rng.log_uniform(12.0, 3_000.0) * zero
    } else {
        rng.range(0.2, 2.0)
    };
    let leg = LegSpec {
        kind,
        dir: 0.0,
        ratio,
        psi: if kind == Kind::Ell && rng.below(3) != 0 {
            rng.range(0.0, TAU)
        } else {
            0.0
        },
        e0: rng.range(0.0, TAU),
        sigma: if rng.below(2) == 0 { 1.0 } else { -1.0 },
        omega: if rng.below(4) == 0 {
            rng.range(3.0, 6.0)
        } else {
            rng.range(0.2, 3.0)
        },
        rho: miss(rng),
        land,
        stops: rng.below(2) == 0,
        own_b: kind == Kind::Ell && rng.below(3) == 0,
    };
    (leg, size)
}

/// Turns the conic `leg` so that it leaves the vertex along the angle `way`.
fn leave_along(leg: &mut LegSpec, way: f64) {
    match leg.kind {
        Kind::Line => leg.dir = way,
        Kind::Circ => {
            let d = unit(way);
            leg.psi = 0.0;
            leg.e0 = (-leg.sigma * d.0).atan2(leg.sigma * d.1);
        }
        Kind::Ell => {
            leg.psi = 0.0;
            let own = leg.away();
            leg.psi = way - own.1.atan2(own.0);
        }
    }
}

pub(crate) fn draw(rng: &mut Rng, mode: &str, zero: f64) -> Draw {
    let pick = |rng: &mut Rng, first: bool| -> Kind {
        match mode {
            "linearc" => {
                if first {
                    Kind::Circ
                } else {
                    Kind::Line
                }
            }
            "lineell" => {
                if first {
                    Kind::Ell
                } else {
                    Kind::Line
                }
            }
            "circles" => Kind::Circ,
            "ell" => {
                if first {
                    Kind::Ell
                } else if rng.below(2) == 0 {
                    Kind::Circ
                } else {
                    Kind::Ell
                }
            }
            _ => [Kind::Line, Kind::Circ, Kind::Ell][rng.below(3)],
        }
    };
    let kind = rng.below(5);
    let (mut one, size) = match pick(rng, true) {
        Kind::Line => {
            let mut leg = any_conic(rng, Kind::Circ, zero).0;
            leg.kind = Kind::Line;
            leg.dir = rng.range(0.0, TAU);
            (leg, rng.range(0.5, 3.0))
        }
        k => any_conic(rng, k, zero),
    };
    let (mut two, long) = match pick(rng, false) {
        Kind::Line => {
            let mut leg = any_conic(rng, Kind::Circ, zero).0;
            leg.kind = Kind::Line;
            let long = if rng.below(4) == 0 {
                rng.log_uniform(15.0, 1e4) * zero
            } else {
                rng.range(0.5, 3.0)
            };
            (leg, long)
        }
        k => any_conic(rng, k, zero),
    };
    if one.kind == Kind::Line && two.kind == Kind::Line {
        two.kind = Kind::Circ;
    }
    two.stops = !one.stops;
    let (k1, k2) = (one.bend(size), -two.bend(long));
    let turn = match kind {
        // Folded back, all but along the first: the second crossing from a zero to a
        // third of the size out.
        0 => {
            let x = rng.log_uniform(zero, size.min(long) / 3.0);
            // In the first's frame the second bends as its own bend mirrored or not;
            // either sign is drawn, so the crossing is there for about half.
            x * (k1.abs() + k2.abs()).max(1e-3) / 2.0 * if rng.below(2) == 0 { 1.0 } else { -1.0 }
        }
        // Smooth, or all but.
        1 => {
            PI + if rng.below(3) == 0 {
                0.0
            } else {
                rng.log_uniform(1e-13, 1e-3) * if rng.below(2) == 0 { 1.0 } else { -1.0 }
            }
        }
        // Sharp.
        2 => rng.log_uniform(1e-4, 0.5) * if rng.below(2) == 0 { 1.0 } else { -1.0 },
        // Any.
        _ => rng.range(-PI, PI),
    };
    let out = one.away();
    leave_along(&mut two, out.1.atan2(out.0) + turn);
    let widths = |rng: &mut Rng, most: f64| {
        [0.0, 0.5 * zero, 3.0 * zero, 30.0 * zero, 1e-3, 0.01, 0.1][rng.below(7)].min(most / 4.0)
    };
    let narrow_ell = mode == "ell";
    let mut wide = [
        [0.0, 3.0 * zero, 1e-3, 0.1][rng.below(4)],
        widths(rng, size),
        widths(rng, long),
        0.0,
        0.0,
    ];
    let mut sizes_b = [size * one.ratio, long * two.ratio];
    one.own_b &= one.kind == Kind::Ell;
    two.own_b &= two.kind == Kind::Ell;
    if two.kind == Kind::Line && rng.below(2) == 0 {
        // The line's far end to a side, by a box that may hold both sides.
        two.own_b = true;
        sizes_b[1] = [0.0, 1.0, -1.0][rng.below(3)] * rng.log_uniform(1e-8, 1e-3) * long;
        wide[4] = [0.0, 3.0 * zero, 1e-6, 1e-4, 1e-2][rng.below(5)] * long;
    }
    if one.kind == Kind::Line {
        sizes_b[0] = 0.0;
    }
    if one.own_b {
        wide[3] = widths(rng, sizes_b[0]);
    }
    if two.own_b && two.kind == Kind::Ell {
        wide[4] = widths(rng, sizes_b[1]);
    }
    if narrow_ell {
        // The filed slow row: an ellipse arc beside an arc over a narrow box, or of a
        // small size. Keep to boxes of a millimetre and more, or none, on sizes of a
        // fifth of a metre and more.
        for w in &mut wide {
            if *w != 0.0 && *w < 1e-3 {
                *w = [0.0, 1e-3, 0.01, 0.1][rng.below(4)];
            }
        }
    }
    Draw {
        legs: [one, two],
        sizes: [size, long],
        sizes_b,
        wide,
        kind,
    }
}

fn built<T: Decide>(s: &Stored<T>, band: Band) -> Option<(Seg<T>, bool)> {
    if let Ok(seg) = build_seg(s.a, s.b, s.seg, Consistency::Decide, band) {
        return Some((seg, true));
    }
    build_seg(s.a, s.b, s.seg, Consistency::ByConstruction, band)
        .ok()
        .map(|seg| (seg, false))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Clear,
    Meets,
    Refused,
    NoSegment,
}

fn answer<T: geom::StoresFoot>(
    s1: &Seg<T>,
    s2: &Seg<T>,
    stops: [bool; 2],
    swapped: bool,
    band: Band,
) -> Answer {
    // The first stops at the vertex and the second starts there: end to start.
    let ends = match (stops[0], stops[1]) {
        (true, false) => Some(SharedEnds::EndToStart),
        (false, true) => Some(SharedEnds::StartToEnd),
        _ => None,
    };
    let Some(ends) = ends else {
        return Answer::NoSegment;
    };
    let met = if swapped {
        let ends = match ends {
            SharedEnds::EndToStart => SharedEnds::StartToEnd,
            SharedEnds::StartToEnd => SharedEnds::EndToStart,
        };
        read(s2, s1, &[ends], band)
    } else {
        read(s1, s2, &[ends], band)
    };
    match met {
        Ok(Meeting::Clear) => Answer::Clear,
        Ok(_) => Answer::Meets,
        Err(_) => Answer::Refused,
    }
}

/// The reader's answer over the box of `draw`, the vertex at `at`, and whether both
/// segments' checks were decided over it.
pub(crate) fn boxed(draw: &Draw, at: V2, swapped: bool, band: Band) -> (Answer, bool) {
    let zero = band.zero();
    in_session(|| {
        let v = Point2::new(param("x", at.0, draw.wide[0]), param("y", at.1, draw.wide[0]));
        let names = [["s1", "b1"], ["s2", "b2"]];
        let mut segs = Vec::new();
        let mut decided = true;
        for i in 0..2 {
            let s = stored::<Lane>(
                &draw.legs[i],
                v,
                param(names[i][0], draw.sizes[i], draw.wide[1 + i]),
                param(names[i][1], draw.sizes_b[i], draw.wide[3 + i]),
                zero,
            );
            let Some((seg, by_checks)) = built(&s, band) else {
                return (Answer::NoSegment, false);
            };
            decided &= by_checks;
            segs.push(seg);
        }
        let stops = [draw.legs[0].stops, draw.legs[1].stops];
        (answer(&segs[0], &segs[1], stops, swapped, band), decided)
    })
}

/// [`boxed`] of the same two segments each stored the other way round, where its own
/// checks pass it over the box: `None` where they do not.
pub(crate) fn boxed_reversed(draw: &Draw, at: V2, band: Band) -> Option<Answer> {
    let zero = band.zero();
    in_session(|| {
        let v = Point2::new(param("x", at.0, draw.wide[0]), param("y", at.1, draw.wide[0]));
        let names = [["s1", "b1"], ["s2", "b2"]];
        let mut segs = Vec::new();
        for i in 0..2 {
            let s = stored::<Lane>(
                &draw.legs[i],
                v,
                param(names[i][0], draw.sizes[i], draw.wide[1 + i]),
                param(names[i][1], draw.sizes_b[i], draw.wide[3 + i]),
                zero,
            );
            let seg = match s.seg {
                Segment::Line => Segment::Line,
                Segment::Arc(arc) => Segment::Arc(Arc2 {
                    sweep: -arc.sweep,
                    ..arc
                }),
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                    sweep: -e.sweep,
                    ..e
                }),
            };
            segs.push(build_seg(s.b, s.a, seg, Consistency::Decide, band).ok()?);
        }
        let stops = [!draw.legs[0].stops, !draw.legs[1].stops];
        Some(answer(&segs[0], &segs[1], stops, false, band))
    })
}

/// One member's stored segments, the vertex at the origin, or `None` where a check
/// refuses one at `f64`; and the reader's answer there.
pub(crate) fn member(draw: &Draw, share: [f64; 4], band: Band) -> Option<([Stored<f64>; 2], Answer, [Option<[u8; 2]>; 2])> {
    let zero = band.zero();
    let v = Point2::new(0.0, 0.0);
    let s = |i: usize| {
        stored::<f64>(
            &draw.legs[i],
            v,
            draw.sizes[i] + share[i] * draw.wide[1 + i],
            draw.sizes_b[i] + share[2 + i] * draw.wide[3 + i],
            zero,
        )
    };
    let (s1, s2) = (s(0), s(1));
    let b1 = build_seg(s1.a, s1.b, s1.seg, Consistency::Decide, band).ok()?;
    let b2 = build_seg(s2.a, s2.b, s2.seg, Consistency::Decide, band).ok()?;
    let stops = [draw.legs[0].stops, draw.legs[1].stops];
    let landed = [b1.landed.map(|l| l.zeros()), b2.landed.map(|l| l.zeros())];
    let ans = answer(&b1, &b2, stops, false, band);
    Some(([s1, s2], ans, landed))
}

/// The members of a draw's box that are judged: its middle, its corners, and six more.
fn shares(draw: &Draw, rng: &mut Rng) -> Vec<[f64; 4]> {
    let mut all = vec![[0.0; 4]];
    let moving: Vec<usize> = (0..4).filter(|&i| draw.wide[1 + i] != 0.0).collect();
    if moving.is_empty() {
        return all;
    }
    for bits in 0..(1u32 << moving.len()) {
        let mut share = [0.0; 4];
        for (n, &i) in moving.iter().enumerate() {
            share[i] = if bits >> n & 1 == 1 { 1.0 } else { -1.0 };
        }
        all.push(share);
    }
    for _ in 0..6 {
        let mut share = [0.0; 4];
        for &i in &moving {
            share[i] = rng.range(-1.0, 1.0);
        }
        all.push(share);
    }
    all
}

#[derive(Default, Debug)]
struct Tally {
    drawn: usize,
    no_segment: usize,
    member_refused: usize,
    checks_decided_over_box: usize,
    cleared: usize,
    cleared_wide: usize,
    met: usize,
    refused: usize,
    crossing_drawn: usize,
    strict: usize,
    back_in_band: usize,
    lobes: [usize; 5],
    member_meets: usize,
    member_refuses_when_clear: usize,
    /// Cleared over a box wider than the escalation, with a member that crosses past
    /// 13 zeros from the vertex inside a lobe within the zero.
    cleared_wide_crossing_in_the_zero: usize,
    cleared_point_crossing_in_the_zero: usize,
    farthest_crossing_in_the_zero: f64,
    order_differs: usize,
    order_read: usize,
    reversed_differs: usize,
    reversed_read: usize,
    slowest: f64,
    by_kind_cleared: [usize; 5],
    by_kind_drawn: [usize; 5],
}

/// The fuzz itself.
#[test]
fn z6_a_joint_cleared_over_a_box_is_clear_at_its_members() {
    let band = band();
    let zero = band.zero();
    let draws: usize = env("Z6_DRAWS").unwrap_or(200);
    let mode: String = env("Z6_MODE").unwrap_or_else(|| "linearc".to_string());
    let seed: u64 = env("Z6_SEED").unwrap_or(1);
    let offset: Option<f64> = env("Z6_OFFSET");
    let order = env::<u32>("Z6_ORDER") == Some(1);
    let at = offset.map_or((0.3, -0.2), |o| (o + 0.3, -o - 0.2));
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x7a36);
    let mut tally = Tally::default();
    for n in 0..draws {
        let d = draw(&mut rng, &mode, zero);
        tally.drawn += 1;
        tally.by_kind_drawn[d.kind] += 1;
        let stops = [d.legs[0].stops, d.legs[1].stops];
        if stops[0] == stops[1] {
            // Two that both start or both stop at the vertex are no pair of a loop.
            tally.drawn -= 1;
            tally.by_kind_drawn[d.kind] -= 1;
            continue;
        }
        // The members first: a draw whose checks refuse a member is no sketch.
        let members: Vec<_> = shares(&d, &mut rng)
            .into_iter()
            .map(|share| (share, member(&d, share, band)))
            .collect();
        if members.iter().any(|(_, m)| m.is_none()) {
            tally.member_refused += 1;
            continue;
        }
        let began = std::time::Instant::now();
        let (ans, decided) = boxed(&d, at, false, band);
        let took = began.elapsed().as_secs_f64();
        tally.slowest = tally.slowest.max(took);
        if took > 20.0 {
            eprintln!("z6 slow: {took:.1} s, draw {n}: {d:?}");
        }
        let mut either = ans;
        if order && ans != Answer::NoSegment {
            let (other, _) = boxed(&d, at, true, band);
            tally.order_read += 1;
            if (other == Answer::Clear) != (ans == Answer::Clear) {
                tally.order_differs += 1;
                if tally.order_differs <= 3 {
                    eprintln!("z6 order: {ans:?} and swapped {other:?}, draw {n}: {d:?}");
                }
            }
            if other == Answer::Clear {
                either = Answer::Clear;
            }
            if let Some(back) = boxed_reversed(&d, at, band) {
                tally.reversed_read += 1;
                if (back == Answer::Clear) != (ans == Answer::Clear) {
                    tally.reversed_differs += 1;
                    if tally.reversed_differs <= 3 {
                        eprintln!("z6 reversed: {ans:?} and reversed {back:?}, draw {n}: {d:?}");
                    }
                }
                if back == Answer::Clear {
                    either = Answer::Clear;
                }
            }
        }
        // A clear either way round is judged.
        let ans = either;
        tally.checks_decided_over_box += usize::from(decided);
        let mut found = Found::none();
        let mut worst_share = [0.0; 4];
        let mut member_answers = Vec::new();
        for (share, m) in &members {
            let (stored, member_ans, _) = m.as_ref().unwrap();
            let here = judge(&stored[0], &stored[1], stops, (0.0, 0.0), zero);
            if here.strict > found.strict || here.back < found.back || here.lobe > found.lobe {
                worst_share = *share;
            }
            found.merge(here);
            member_answers.push(*member_ans);
        }
        tally.crossing_drawn += usize::from(found.crosses);
        match ans {
            Answer::NoSegment => tally.no_segment += 1,
            Answer::Meets => tally.met += 1,
            Answer::Refused => tally.refused += 1,
            Answer::Clear => {
                tally.cleared += 1;
                tally.by_kind_cleared[d.kind] += 1;
                let widest = d.wide.iter().copied().fold(0.0, f64::max);
                tally.cleared_wide += usize::from(widest > band.escalate());
                if found.shallow > 0.0 {
                    if widest > band.escalate() {
                        tally.cleared_wide_crossing_in_the_zero += 1;
                        if tally.cleared_wide_crossing_in_the_zero <= 5 {
                            eprintln!("z6 IN-ZERO: cleared over a wide box, and a member crosses {:.1} zeros from the vertex inside a lobe within the zero, draw {n} seed {seed} mode {mode}: {d:?}", found.shallow);
                        }
                    } else {
                        tally.cleared_point_crossing_in_the_zero += 1;
                    }
                    tally.farthest_crossing_in_the_zero = tally.farthest_crossing_in_the_zero.max(found.shallow);
                }
                if member_answers.contains(&Answer::Meets) {
                    tally.member_meets += 1;
                    eprintln!("z6 MEMBER MEETS: cleared over the box, and a member's own read meets, draw {n} seed {seed} mode {mode}: {d:?}");
                }
                if member_answers.contains(&Answer::Refused) {
                    tally.member_refuses_when_clear += 1;
                }
                if found.strict > 0.0 {
                    tally.strict += 1;
                    eprintln!(
                        "z6 STRICT: cleared, and at the member {worst_share:?} the two leave the band and meet {:.1} zeros from the vertex, draw {n} seed {seed} mode {mode}: {d:?} {found:?}",
                        found.strict
                    );
                } else if found.back < 9.0 {
                    tally.back_in_band += 1;
                    eprintln!(
                        "z6 BACK: cleared, and at the member {worst_share:?} the two leave the band and come back to {:.2} zeros, {:.1} zeros from the vertex, draw {n} seed {seed} mode {mode}: {d:?}",
                        found.back, found.back_at
                    );
                }
                if found.lobe > 1.0 {
                    let bucket = (found.lobe.floor() as usize).min(5) - 1;
                    tally.lobes[bucket] += 1;
                    if found.lobe > env::<f64>("Z6_LOBE").unwrap_or(1.0) {
                        eprintln!(
                            "z6 LOBE: cleared, and a lobe {:.2} zeros deep closes {:.1} zeros from the vertex, member {worst_share:?}, draw {n} seed {seed} mode {mode}: {d:?}",
                            found.lobe, found.lobe_at
                        );
                    }
                }
            }
        }
    }
    eprintln!("z6 tally (mode {mode}, seed {seed}, zero {zero:e}, at {at:?}): {tally:#?}");
    assert_eq!(tally.strict, 0, "a cleared joint meets past the band at a member");
}

/// The oracle goes red: a line that crosses an arc a millimetre out, and one that
/// comes back to touch it.
#[test]
fn z6_the_oracle_sees_a_crossing_and_a_touch() {
    let zero = 1e-9;
    // A unit circle's arc from (1, 0) going up, and a line from (1, 0) to the point of
    // the circle at 0.5 rad and on past it.
    let arc = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(1.0_f64.cos(), 1.0_f64.sin()),
        seg: Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: 1.0,
        }),
    };
    let through = (0.5_f64.cos(), 0.5_f64.sin());
    let line = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(1.0 + 2.0 * (through.0 - 1.0), 2.0 * through.1),
        seg: Segment::Line,
    };
    let found = judge(&arc, &line, [false, false], (1.0, 0.0), zero);
    assert!(found.strict > 1e6 && found.crosses, "{found:?}");
    // A line that stops on the arc: its far end touches.
    let stop = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(through.0, through.1),
        seg: Segment::Line,
    };
    let found = judge(&arc, &stop, [false, false], (1.0, 0.0), zero);
    assert!(found.strict > 1e6, "{found:?}");
    // An ellipse arc that comes back to touch a circle's arc from outside, without
    // crossing: the circle about the origin, the ellipse of semi-axes 2 and 1 about
    // (3, 0) run from its left end (1, 0) the whole way round less a little.
    let ell = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(3.0 + 2.0 * (PI + 6.0_f64).cos(), (PI + 6.0_f64).sin()),
        seg: Segment::Ellipse(Ellipse2 {
            centre: Point2::new(3.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep: 6.0,
        }),
    };
    let whole = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(3.0_f64.cos(), 3.0_f64.sin()),
        seg: Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: 3.0,
        }),
    };
    let found = judge(&whole, &ell, [false, false], (1.0, 0.0), zero);
    // They share only (1, 0): nothing past the band.
    assert!(found.strict == 0.0 && found.back > 1e6, "{found:?}");
    // A line clear of the arc by five zeros a way out: back in the band.
    let near = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(1.0 + 5e-9, 2.0),
        seg: Segment::Line,
    };
    let far_arc = Stored::<f64> {
        a: Point2::new(1.0, 0.0),
        b: Point2::new(1.0, 2.0),
        seg: Segment::Arc(Arc2 {
            centre: Point2::new(1.0, 1.0),
            radius: 1.0,
            sweep: -PI,
        }),
    };
    let found = judge(&far_arc, &near, [false, false], (1.0, 0.0), zero);
    assert!(found.strict > 0.0 || found.back < 9.0, "{found:?}");
}

// ---------------------------------------------------------------------------------
// The dump: one population's answers, written out, to compare the base with the head.
// ---------------------------------------------------------------------------------

fn name<T: geom::StoresFoot>(s1: &Seg<T>, s2: &Seg<T>, stops: [bool; 2], band: Band) -> String {
    let ends = if stops[0] {
        SharedEnds::EndToStart
    } else {
        SharedEnds::StartToEnd
    };
    match read(s1, s2, &[ends], band) {
        Ok(m) => format!("{m:?}"),
        Err(e) => {
            let all = format!("{e:?}");
            let cut = all.find(|c: char| !c.is_alphanumeric()).unwrap_or(all.len());
            format!("Err:{}", &all[..cut])
        }
    }
}

fn pair_at<T: geom::StoresFoot>(d: &Draw, v: Point2<T>, sizes: [T; 2], sizes_b: [T; 2], band: Band) -> String {
    let zero = band.zero();
    let mut segs = Vec::new();
    for i in 0..2 {
        let s = stored::<T>(&d.legs[i], v, sizes[i], sizes_b[i], zero);
        match built(&s, band) {
            Some((seg, _)) => segs.push(seg),
            None => return "NoSegment".to_string(),
        }
    }
    name(&segs[0], &segs[1], [d.legs[0].stops, d.legs[1].stops], band)
}

/// Writes each draw's answers at `f64`, at `Interval` and `Sym<Interval>` with no box,
/// and at both over the box, to the file `Z6_DUMP`.
#[test]
fn z6_dump_the_answers() {
    use std::io::Write;
    let Some(path) = env::<String>("Z6_DUMP") else {
        return;
    };
    let band = band();
    let zero = band.zero();
    let draws: usize = env("Z6_DRAWS").unwrap_or(200);
    let mode: String = env("Z6_MODE").unwrap_or_else(|| "linearc".to_string());
    let seed: u64 = env("Z6_SEED").unwrap_or(1);
    let boxes = env::<u32>("Z6_BOXES") != Some(0);
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x7a36);
    let mut out = std::fs::File::create(path).unwrap();
    let at = (0.3, -0.2);
    for n in 0..draws {
        let d = draw(&mut rng, &mode, zero);
        let point = pair_at::<f64>(&d, Point2::new(at.0, at.1), d.sizes, d.sizes_b, band);
        let iv = |c: f64, h: f64| Interval::from_bounds(c - h, c + h);
        let interval = |wide: [f64; 5]| {
            pair_at::<Interval>(
                &d,
                Point2::new(iv(at.0, wide[0]), iv(at.1, wide[0])),
                [iv(d.sizes[0], wide[1]), iv(d.sizes[1], wide[2])],
                [iv(d.sizes_b[0], wide[3]), iv(d.sizes_b[1], wide[4])],
                band,
            )
        };
        let lane = |wide: [f64; 5]| {
            in_session(|| {
                pair_at::<Lane>(
                    &d,
                    Point2::new(param("x", at.0, wide[0]), param("y", at.1, wide[0])),
                    [param("s1", d.sizes[0], wide[1]), param("s2", d.sizes[1], wide[2])],
                    [param("b1", d.sizes_b[0], wide[3]), param("b2", d.sizes_b[1], wide[4])],
                    band,
                )
            })
        };
        let none = [0.0; 5];
        let (iv0, lane0) = (interval(none), lane(none));
        // A dual whose tangent is the first size's.
        let dual = {
            use geom_core::Dual;
            let k = |x: f64| Dual::<f64>::new(x, 0.0);
            pair_at::<Dual<f64>>(
                &d,
                Point2::new(k(at.0), k(at.1)),
                [Dual::new(d.sizes[0], 1.0), k(d.sizes[1])],
                [Dual::new(d.sizes_b[0], if d.legs[0].own_b { 0.0 } else { d.legs[0].ratio }), k(d.sizes_b[1])],
                band,
            )
        };
        let (ivb, laneb) = if boxes {
            (interval(d.wide), lane(d.wide))
        } else {
            (String::new(), String::new())
        };
        writeln!(out, "{n} f64={point} dual={dual} iv0={iv0} sym0={lane0} ivbox={ivb} symbox={laneb}").unwrap();
    }
}

// ---------------------------------------------------------------------------------
// Outlines: what `seg` validates over a box against what the plane reader clears.
// ---------------------------------------------------------------------------------

type Path<T> = Vec<(Point2<T>, Segment<T>)>;

const OUTLINES: [&str; 15] = [
    "half ellipse on a line",
    "lens of two half ellipses",
    "slot of half ellipses",
    "rounded rectangle",
    "slot",
    "D",
    "bullet",
    "plate with a bump",
    "plate with a notch",
    "quarter pie",
    "quarter ring",
    "lens of two quarters",
    "ogee",
    "rectangle",
    "L",
];

/// An outline of the sizes `p` (a length, a second length, a radius), its arcs' ends
/// along the axes from their centres.
fn outline_z6<T: Real>(name: &str, p: [T; 3]) -> Path<T> {
    let k = T::from_f64;
    let z = k(0.0);
    let at = Point2::new;
    let q = core::f64::consts::FRAC_PI_2;
    let arc = |centre, radius, sweep: f64| {
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep: k(sweep),
        })
    };
    let ell = |centre, semi_u, semi_v, sweep: f64| {
        Segment::Ellipse(Ellipse2 {
            centre,
            principal: UnitVec2::exact_x(),
            semi_u,
            semi_v,
            sweep: k(sweep),
        })
    };
    let (w, h, r) = (p[0], p[1], p[2]);
    match name {
        "rectangle" => vec![
            (at(z, z), Segment::Line),
            (at(w, z), Segment::Line),
            (at(w, h), Segment::Line),
            (at(z, h), Segment::Line),
        ],
        "L" => vec![
            (at(z, z), Segment::Line),
            (at(w, z), Segment::Line),
            (at(w, r), Segment::Line),
            (at(r, r), Segment::Line),
            (at(r, h), Segment::Line),
            (at(z, h), Segment::Line),
        ],
        "rounded rectangle" => vec![
            (at(r, z), Segment::Line),
            (at(w - r, z), arc(at(w - r, r), r, q)),
            (at(w, r), Segment::Line),
            (at(w, h - r), arc(at(w - r, h - r), r, q)),
            (at(w - r, h), Segment::Line),
            (at(r, h), arc(at(r, h - r), r, q)),
            (at(z, h - r), Segment::Line),
            (at(z, r), arc(at(r, r), r, q)),
        ],
        "slot" => vec![
            (at(z, -r), Segment::Line),
            (at(w, -r), arc(at(w, z), r, PI)),
            (at(w, r), Segment::Line),
            (at(z, r), arc(at(z, z), r, PI)),
        ],
        "D" => vec![
            (at(w - r, z), Segment::Line),
            (at(w + r, z), arc(at(w, z), r, PI)),
        ],
        "bullet" => vec![
            (at(z, -r), Segment::Line),
            (at(w, -r), arc(at(w, z), r, PI)),
            (at(w, r), Segment::Line),
            (at(z, r), Segment::Line),
        ],
        "plate with a bump" => vec![
            (at(z, z), Segment::Line),
            (at(w + w, z), Segment::Line),
            (at(w + w, h), Segment::Line),
            (at(w + r, h), arc(at(w, h), r, PI)),
            (at(w - r, h), Segment::Line),
            (at(z, h), Segment::Line),
        ],
        "plate with a notch" => vec![
            (at(z, z), Segment::Line),
            (at(w + w, z), Segment::Line),
            (at(w + w, h + r), Segment::Line),
            (at(w + r, h + r), arc(at(w, h + r), r, -PI)),
            (at(w - r, h + r), Segment::Line),
            (at(z, h + r), Segment::Line),
        ],
        "quarter pie" => vec![
            (at(w, h), Segment::Line),
            (at(w + r, h), arc(at(w, h), r, q)),
            (at(w, h + r), Segment::Line),
        ],
        "quarter ring" => vec![
            (at(w + r, h), Segment::Line),
            (at(w + r + r, h), arc(at(w, h), r + r, q)),
            (at(w, h + r + r), Segment::Line),
            (at(w, h + r), arc(at(w, h), r, -q)),
        ],
        "lens of two quarters" => vec![
            (at(w + r, h), arc(at(w, h), r, q)),
            (at(w, h + r), arc(at(w + r, h + r), r, q)),
        ],
        // Two quarters that bend opposite ways, joined smoothly, closed by lines.
        "ogee" => vec![
            (at(z, z), arc(at(z, r), r, q)),
            (at(r, r), arc(at(r + r, r), r, -q)),
            (at(r + r, r + r), Segment::Line),
            (at(r + r, r + r + h), Segment::Line),
            (at(z, r + r + h), Segment::Line),
        ],
        "half ellipse on a line" => vec![
            (at(z - w, z), Segment::Line),
            (at(w, z), ell(at(z, z), w, h, PI)),
        ],
        "lens of two half ellipses" => vec![
            (at(z - w, z), ell(at(z, z), w, h, PI)),
            (at(w, z), ell(at(z, z), w, r, PI)),
        ],
        "slot of half ellipses" => vec![
            (at(z, z - h), Segment::Line),
            (at(w, z - h), ell(at(w, z), r, h, PI)),
            (at(w, h), Segment::Line),
            (at(z, h), ell(at(z, z), r, h, PI)),
        ],
        _ => panic!("no outline {name}"),
    }
}

fn turned_z6<T: Real>(path: Path<T>, turn: f64, by: (f64, f64)) -> Path<T> {
    let k = T::from_f64;
    let (c, s) = (k(turn.cos()), k(turn.sin()));
    let about = |q: Point2<T>| {
        if turn == 0.0 {
            Point2::new(q.x + k(by.0), q.y + k(by.1))
        } else {
            Point2::new(q.x * c - q.y * s + k(by.0), q.x * s + q.y * c + k(by.1))
        }
    };
    path.into_iter()
        .map(|(q, segment)| {
            let segment = match segment {
                Segment::Arc(a) => Segment::Arc(Arc2 {
                    centre: about(a.centre),
                    ..a
                }),
                Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                    centre: about(e.centre),
                    principal: if turn == 0.0 {
                        e.principal
                    } else {
                        UnitVec2::of_angle(k(turn))
                    },
                    ..e
                }),
                other => other,
            };
            (about(q), segment)
        })
        .collect()
}

/// How many pairs of `path` the reader does not clear, or `None` where a segment is none.
fn uncleared_z6<T: geom::StoresFoot>(path: &Path<T>, band: Band) -> Option<Vec<String>> {
    let n = path.len();
    let mut segs = Vec::new();
    for i in 0..n {
        let ((a, segment), (b, _)) = (path[i], path[(i + 1) % n]);
        segs.push(built(&Stored { a, b, seg: segment }, band)?.0);
    }
    let mut left = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let mut ends = Vec::new();
            if j == i + 1 {
                ends.push(SharedEnds::EndToStart);
            }
            if (j + 1) % n == i {
                ends.push(SharedEnds::StartToEnd);
            }
            match read(&segs[i], &segs[j], &ends, band) {
                Ok(Meeting::Clear) => {}
                other => {
                    let all = format!("{other:?}");
                    left.push(format!("{i}-{j}: {}", &all[..all.len().min(60)]));
                }
            }
        }
    }
    Some(left)
}

fn profile_of<T: Real>(path: &Path<T>) -> crate::Profile<T> {
    crate::Profile::new(
        crate::SketchPlane::xy(),
        vec![crate::ProfileLoop {
            vertices: path.iter().map(|(p, _)| *p).collect(),
            segments: path.iter().map(|(_, s)| *s).collect(),
        }],
    )
}

/// Each outline, drawn `Z6_DRAWS` times at sizes of its own, over each width: whether
/// `Profile::validate_guided` validates it at `Sym<Interval>` (lines and arcs of circles
/// go to `seg`), and whether the plane reader clears every pair.
#[test]
fn z6_outlines_that_seg_validates_and_the_reader_clears() {
    let tol = Tol::witness();
    let band = band();
    let draws: usize = env("Z6_DRAWS").unwrap_or(10);
    let seed: u64 = env("Z6_SEED").unwrap_or(1);
    let mut rng = Rng::from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x0071);
    let mut lost_kinds = std::collections::BTreeMap::<String, usize>::new();
    let only: Option<String> = env("Z6_OUTLINES");
    for name in OUTLINES {
        match &only {
            Some(only) if !name.contains(only.as_str()) => continue,
            None if name.contains("ellipse") => continue,
            _ => {}
        }
        for (turn, by) in [(0.0, (0.0, 0.0)), (0.0, (3.7, -1.9)), (0.4, (0.0, 0.0))] {
            for wide in [0.0, 1e-3, 0.01, 0.03, 0.1] {
                // [both, seg alone, the reader alone, neither], and the f64 nominal's.
                if only.is_some() && (wide == 0.03 || by != (0.0, 0.0)) {
                    continue;
                }
                let began = std::time::Instant::now();
                let mut counts = [0usize; 4];
                let mut nominal_refused = 0;
                let mut sample = String::new();
                for _ in 0..draws {
                    let sizes = [rng.range(1.2, 2.4), rng.range(1.0, 1.8), rng.range(0.25, 0.45)];
                    let nominal = turned_z6(outline_z6::<f64>(name, sizes), turn, by);
                    let Ok((_, structure)) = profile_of(&nominal).validate_recording(tol) else {
                        nominal_refused += 1;
                        continue;
                    };
                    let (seg, reader) = in_session(|| {
                        let p = [
                            param("w", sizes[0], wide),
                            param("h", sizes[1], wide),
                            param("r", sizes[2], wide / 4.0),
                        ];
                        let path = turned_z6(outline_z6::<Lane>(name, p), turn, by);
                        let seg = profile_of(&path).validate_guided(tol, &structure);
                        let reader = uncleared_z6(&path, band);
                        (seg.map(|_| ()).map_err(|e| format!("{e:?}")), reader)
                    });
                    let cleared = reader.as_ref().is_some_and(Vec::is_empty);
                    let which = match (seg.is_ok(), cleared) {
                        (true, true) => 0,
                        (true, false) => 1,
                        (false, true) => 2,
                        (false, false) => 3,
                    };
                    counts[which] += 1;
                    if which == 1 && sample.is_empty() {
                        sample = format!("{sizes:?}: {reader:?}");
                    }
                    if which >= 2 && sample.is_empty() {
                        let why = seg.as_ref().err().cloned().unwrap_or_default();
                        sample = format!("seg refuses: {}", &why[..why.len().min(300)]);
                    }
                    if which == 1 {
                        *lost_kinds.entry(format!("{name}, turned {turn}, moved {by:?}, ±{wide}")).or_default() += 1;
                    }
                }
                eprintln!(
                    "z6 outline {name:24} turn {turn} by {by:?} ±{wide:<5}: both {} seg-alone {} reader-alone {} neither {} (f64 refused {nominal_refused}) in {:.0} s {sample}",
                    counts[0], counts[1], counts[2], counts[3], began.elapsed().as_secs_f64()
                );
            }
        }
    }
    eprintln!("z6 outlines lost: {lost_kinds:#?}");
}
