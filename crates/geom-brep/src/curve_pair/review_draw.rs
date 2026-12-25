//! The review's draw of PR 10859: a differential between two trees, printed.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session_rules;
use geom_core::{Band, Interval, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3};
use test_utils::fuzz::Rng;

use super::{Span, meet};

type Boxed = Sym<Interval>;

pub(super) fn over_a_box<R>(lo: f64, hi: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    with_session_rules(budget, SymRules::shipped(), || {
        let p = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), p, lo, hi))
    })
    .0
}

#[derive(Clone, Debug)]
pub(super) struct PoseAt {
    pub at: [f64; 11],
    pub base: [f64; 4],
    pub speed: f64,
    pub rot: f64,
    pub centre: [f64; 2],
    pub round: bool,
    pub zero: f64,
}

pub(super) type Out = (Option<usize>, Vec<(String, Sign)>, Vec<String>, u64);

fn hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

pub(super) fn spans<T: StoresFoot>(p: T, which: usize, s: &PoseAt) -> (Curve3<T>, (T, T), Curve3<T>, (T, T)) {
    let k = T::from_f64;
    let v: [T; 11] = core::array::from_fn(|i| if i == which { p } else { k(s.at[i]) });
    let [a, asp, th, turn, tilt, off, start, stop, from, to, q] = v;
    let b = a * asp;
    let (sr, cr) = s.rot.sin_cos();
    let z = T::zero();
    let u_ref = Vec3::new(k(cr), k(sr), z);
    let frame = |n: Vec3<T>, o: Point3<T>, u: Vec3<T>| Frame::new(o, n, u);
    let c = Point3::new(k(s.centre[0]), k(s.centre[1]), z);
    let up = Vec3::new(z, z, T::one());
    let arc = if s.at[1] == 1.0 && which != 1 {
        Curve3::Circle(Circle::new(frame(up, c, u_ref), Size::fixture(a)))
    } else {
        Curve3::Ellipse(Ellipse::new(frame(up, c, u_ref), Size::fixture(a), Size::fixture(b)))
    };
    let (st, ct) = (th.sin(), th.cos());
    let (tx, ty) = (T::zero() - a * st, b * ct);
    let len = (tx * tx + ty * ty).sqrt();
    let (tx, ty) = (tx / len, ty / len);
    let (nx, ny) = (ty, T::zero() - tx);
    let world = |x: T, y: T| Vec3::new(x * k(cr) - y * k(sr), x * k(sr) + y * k(cr), z);
    let j = c + world(a * ct + off * nx, b * st + off * ny);
    let (su, cu) = (turn.sin(), turn.cos());
    let (sl, cl) = (tilt.sin(), tilt.cos());
    let flat = world(cu * tx - su * nx, cu * ty - su * ny);
    let d = flat * cl + up * sl;
    let b0 = s.base;
    let sp = k(s.speed);
    let on_arc = (th + k(b0[0]) + start / sp, th + k(b0[1]) + stop / sp);
    let on_run = (from + k(b0[2]), to + k(b0[3]));
    if s.round {
        let inward = world(T::zero() - su * tx - cu * nx, T::zero() - su * ty - cu * ny);
        // circle through j running along `d` there, its centre `q` inward
        let centre = j + inward * q;
        let u = inward * (T::zero() - T::one());
        let axis = u.cross(d);
        let runner = Curve3::Circle(Circle::new(frame(axis, centre, u), Size::fixture(q)));
        (arc, on_arc, runner, (on_run.0 / q, on_run.1 / q))
    } else {
        (arc, on_arc, Curve3::line(j, UnitVec3::squared(d)), on_run)
    }
}

pub(super) fn read<T: StoresFoot + core::fmt::Debug>(p: T, which: usize, s: &PoseAt) -> [Out; 2] {
    let (arc, sa, runner, sb) = spans(p, which, s);
    let band = Band::new(s.zero, 10.0 * s.zero).unwrap();
    let a = Span::new(&arc, sa);
    let b = Span::new(&runner, sb);
    [(&a, &b), (&b, &a)].map(|(a, b)| {
        let bracket = Bracket::open();
        let met = meet(a, b, band);
        let log: Recorded = bracket.finish();
        let h = hash(&match &met {
            Ok(m) => format!("{m:?}"),
            Err(e) => format!("E{:?}", e.found),
        });
        (
            met.ok().map(|m| m.points.len()),
            log.verdicts.iter().map(|v| (v.predicate.name().to_string(), v.sign)).collect(),
            log.escalations.iter().map(|e| e.predicate().name().to_string()).collect(),
            h,
        )
    })
}

/// What a drive about the nominal does: certified mass, parted, flipped, leaves, open names at the cap.
#[derive(Debug, Default)]
pub(super) struct Drive {
    pub leaves: usize,
    pub certified: f64,
    pub parted: f64,
    pub flipped: f64,
    pub open: f64,
    pub first: String,
    pub last: String,
    pub part: String,
}

pub(super) fn diff(x: &[(String, Sign)], y: &[(String, Sign)]) -> String {
    let mut out = vec![];
    for (n, s) in x { if !y.contains(&(n.clone(), *s)) { out.push(format!("+{n}:{s:?}")); } }
    for (n, s) in y { if !x.contains(&(n.clone(), *s)) { out.push(format!("-{n}:{s:?}")); } }
    if out.is_empty() {
        let c = |z: &[(String, Sign)]| { let mut m = std::collections::BTreeMap::new(); for (n, _) in z { *m.entry(n.clone()).or_insert(0i32) += 1; } m };
        let (cx, cy) = (c(x), c(y));
        for (n, k) in &cx { let o = cy.get(n).copied().unwrap_or(0); if o != *k { out.push(format!("#{n}:{k}/{o}")); } }
        if out.is_empty() { out.push("order".into()); }
    }
    out.dedup();
    out.truncate(6);
    out.join(",")
}

pub(super) fn drive(s: &PoseAt, which: usize, half: f64, order: usize, own: &Out, cap: usize) -> Drive {
    let c = s.at[which];
    let mut todo = vec![(c - half, c + half)];
    let whole = 2.0 * half;
    let mut out = Drive::default();
    while let Some((lo, hi)) = todo.pop() {
        out.leaves += 1;
        let got = over_a_box(lo, hi, |p| read(p, which, s))[order].clone();
        let w = (hi - lo) / whole;
        if !got.2.is_empty() || got.0.is_none() {
            let why = if got.2.is_empty() { "typed".to_string() } else { got.2.join("|") };
            if out.leaves == 1 { out.first = why.clone(); }
            let mid = 0.5 * (lo + hi);
            if out.leaves < cap && mid > lo && mid < hi && !got.2.is_empty() {
                // the half without the nominal first, so the nominal's is followed to the end
                let (l, r) = ((lo, mid), (mid, hi));
                if (c - mid).abs() <= 0.0 { todo.push(l); todo.push(r); }
                else if c < mid { todo.push(l); todo.push(r); } else { todo.push(r); todo.push(l); }
            } else {
                out.open += w;
                out.last = why;
            }
            continue;
        }
        if (&got.0, &got.1) == (&own.0, &own.1) {
            out.certified += w;
        } else {
            let flip = got.0 != own.0;
            if flip { out.flipped += w } else { out.parted += w }
            if out.part.is_empty() { out.part = format!("{}{}", if flip { "FLIP " } else { "" }, diff(&got.1, &own.1)); }
        }
    }
    out
}

/// Two meetings about the extreme of a thin ellipse a line leans over, where no
/// bound holds the way out at its tips.
pub(super) fn draw_extreme(r: &mut Rng, z: f64) -> Option<(PoseAt, usize, f64)> {
    let ten = |r: &mut Rng, lo: f64, hi: f64| 10f64.powf(r.range(lo, hi));
    let sgn = |r: &mut Rng| [-1.0, 1.0][r.below(2)];
    let a = ten(r, -1.5, 0.0);
    let asp = (ten(r, -1.2, 0.3) * (z * 30.0 / a).sqrt()).min(0.3);
    let th = [FRAC_PI_2, 3.0 * FRAC_PI_2][r.below(2)];
    let tilt = sgn(r) * ten(r, -0.4, 1.3) * z / a;
    let turn = match r.below(5) { 0 | 1 | 2 => 0.0, 3 => ten(r, -17.0, -9.0), _ => ten(r, -9.0, -6.0) };
    let off = match r.below(3) { 0 => r.range(-0.9, 0.9) * z, _ => 0.0 };
    // how far from the extreme a meeting is, the line within the zero there
    let reach = 1.2 * (2.0 * z * a / asp).sqrt();
    let d = |r: &mut Rng| match r.below(4) {
        0 => 0.0,
        1 => sgn(r) * a * ten(r, -17.0, -12.0),
        2 => sgn(r) * a * ten(r, -12.0, -5.0),
        _ => sgn(r) * reach * ten(r, -2.0, 0.0),
    };
    let long = |r: &mut Rng| a * ten(r, -2.0, 0.0);
    let (mut start, mut stop) = (d(r), d(r));
    match r.below(3) { 0 => start = -long(r), 1 => stop = long(r), _ => {} }
    let (mut from, mut to) = (d(r), d(r));
    match r.below(3) { 0 => from = -long(r), 1 => to = long(r), _ => {} }
    if stop < start { core::mem::swap(&mut start, &mut stop); }
    if to < from { core::mem::swap(&mut from, &mut to); }
    if stop - start < 5.0 * z || to - from < 5.0 * z { return None; }
    let at = [a, asp, th, turn, tilt, off, start, stop, from, to, 1.0];
    let which = [3, 4, 5, 6, 7, 8, 9, 0, 1][r.below(9)];
    let half = match which {
        0 | 1 => at[which] * ten(r, -12.0, -4.0),
        3 => ten(r, -16.0, -6.0),
        4 => ten(r, -4.0, -0.3) * tilt.abs(),
        5 => ten(r, -3.0, -0.3) * z,
        _ => ten(r, -17.0, -4.0) * a,
    };
    let (rot, centre) = match r.below(4) {
        0 => (0.0, [0.0, 0.0]),
        1 => (r.range(0.0, TAU), [0.0, 0.0]),
        2 => (r.range(0.0, TAU), [r.range(-3.0, 3.0), r.range(-3.0, 3.0)]),
        _ => (r.range(0.0, TAU), [r.range(-100.0, 100.0), r.range(-100.0, 100.0)]),
    };
    Some((PoseAt { at, base: [0.0; 4], speed: a, rot, centre, round: false, zero: z }, which, half))
}

pub(super) fn draw(r: &mut Rng, zero: f64) -> Option<(PoseAt, usize, f64)> {
    if env("RFAM", 0.0) == 1.0 { return draw_extreme(r, zero); }
    let z = zero;
    let ten = |r: &mut Rng, lo: f64, hi: f64| 10f64.powf(r.range(lo, hi));
    let sgn = |r: &mut Rng| [-1.0, 1.0][r.below(2)];
    let round = r.below(3) == 0;
    let a = ten(r, -1.5, 0.7);
    let asp = if round || r.below(2) == 0 { 1.0 } else { match r.below(3) { 0 => ten(r, -0.8, 0.5), 1 => ten(r, -2.5, -0.8), _ => ten(r, -4.5, -2.5) } };
    let b = a * asp;
    let th = match r.below(5) { 0 => 0.0, 1 => FRAC_PI_2, 2 => PI, _ => r.range(0.0, TAU) };
    let speed = ((a * th.sin()).powi(2) + (b * th.cos()).powi(2)).sqrt();
    // local radius of curvature
    let rho = speed.powi(3) / (a * b);
    let turn = match r.below(5) {
        0 => ten(r, -6.0, -3.0),
        1 => ten(r, -3.0, -0.7),
        2 => (2.0 * ten(r, -0.7, 1.5) * z / rho).sqrt().min(1.0),
        3 => 0.0,
        _ => r.range(0.0, FRAC_PI_2),
    };
    let tilt = match r.below(6) {
        0 | 1 | 2 => 0.0,
        3 => sgn(r) * ten(r, -1.0, 1.0) * z / a,
        4 => sgn(r) * ten(r, -8.0, -1.0),
        _ => r.range(0.0, FRAC_PI_2),
    };
    let tilt = if round && r.below(2) == 0 { 0.0 } else { tilt };
    let off = match r.below(5) { 0 => r.range(-0.95, 0.95) * z, 1 => sgn(r) * ten(r, 0.0, 1.3) * z, _ => 0.0 };
    let q = if round { a * ten(r, -0.7, 0.7) * sgn(r).max(0.2) } else { 1.0 };
    // the other crossing in the plane, by the scaled quadratic (a line), or by the circles' mirror
    let (tx, ty) = (-a * th.sin() / speed, b * th.cos() / speed);
    let (nx, ny) = (ty, -tx);
    let d = [turn.cos() * tx - turn.sin() * nx, turn.cos() * ty - turn.sin() * ny];
    let j = [a * th.cos(), b * th.sin()];
    let (t2, dth) = if round {
        // mirror of j across the centres' line; centre of runner:
        let inward = [-turn.sin() * tx - turn.cos() * nx, -turn.sin() * ty - turn.cos() * ny];
        let c = [j[0] + inward[0] * q, j[1] + inward[1] * q];
        let l = c[0].hypot(c[1]);
        if l < 1e-6 { return None; }
        let e = [c[0] / l, c[1] / l];
        let m = j[0] * e[0] + j[1] * e[1];
        let j2 = [2.0 * m * e[0] - j[0], 2.0 * m * e[1] - j[1]];
        let v = [j2[0] - c[0], j2[1] - c[1]];
        let x = -(v[0] * inward[0] + v[1] * inward[1]);
        let y = v[0] * d[0] + v[1] * d[1];
        (y.atan2(x) * q, (j2[1]).atan2(j2[0]) - th)
    } else {
        let t2 = -2.0 * (j[0] * d[0] / (a * a) + j[1] * d[1] / (b * b)) / ((d[0] / a).powi(2) + (d[1] / b).powi(2));
        ((t2) / tilt.cos().max(1e-3), ((j[1] + t2 * d[1]) / b).atan2((j[0] + t2 * d[0]) / a) - th)
    };
    let wrap = |x: f64| x - TAU * (x / TAU).round();
    let dth = wrap(dth);
    let near = |r: &mut Rng| match r.below(6) {
        0 | 1 => 0.0,
        2 => r.range(-0.9, 0.9) * z / turn.sin().abs().max(1e-3),
        3 => r.range(-30.0, 30.0) * z,
        4 => sgn(r) * ten(r, 0.0, 4.5) * z,
        _ => r.range(-0.9, 0.9) * z,
    };
    let mut base = [0.0; 4];
    let pick = |r: &mut Rng| match r.below(5) { 0 | 1 => 0.0, 2 | 3 => dth, _ => r.range(-PI, PI) };
    base[0] = pick(r);
    base[1] = pick(r);
    let (start, stop) = (near(r), near(r));
    let sp = speed.max(1e-3 * a.min(b));
    let (mut s0, mut s1) = (base[0] + start / sp, base[1] + stop / sp);
    while s1 <= s0 + z / sp { s1 += TAU; base[1] += TAU; }
    while s1 > s0 + TAU { s1 -= TAU; base[1] -= TAU; }
    let _ = (&mut s0, &mut s1);
    if s1 - s0 < 3.0 * z / sp { return None; }
    let big = a.max(b);
    let far = |r: &mut Rng| big * ten(r, -3.0, 0.4) * sgn(r);
    let pick = |r: &mut Rng| match r.below(6) { 0 | 1 => 0.0, 2 | 3 => t2, _ => far(r) };
    base[2] = pick(r);
    base[3] = pick(r);
    let (mut from, mut to) = (near(r), near(r));
    if base[2] + from > base[3] + to { base.swap(2, 3); core::mem::swap(&mut from, &mut to); }
    if base[3] + to - base[2] - from < 3.0 * z { return None; }
    if round && base[3] + to - base[2] - from > TAU * q { return None; }
    let at = [a, asp, th, turn, tilt, off, start, stop, from, to, q];
    let which = r.below(if round { 11 } else { 10 });
    if which == 1 && asp == 1.0 { return None; }
    let half = match which {
        0 | 1 | 10 => ten(r, -12.0, -3.0) * at[which],
        2 => ten(r, -11.0, -3.0),
        3 => if turn > 0.0 { ten(r, -5.0, 0.0) * 0.99 * turn } else { ten(r, -10.0, -3.0) },
        4 => if tilt != 0.0 { ten(r, -5.0, 0.0) * 0.99 * tilt.abs() } else { ten(r, -11.0, -4.0) },
        5 => ten(r, -2.0, 2.5) * z,
        _ => ten(r, -2.0, 4.0) * z,
    };
    let (rot, centre) = match r.below(3) {
        0 => (0.0, [0.0, 0.0]),
        1 => (r.range(0.0, TAU), [r.range(-3.0, 3.0), r.range(-3.0, 3.0)]),
        _ => (r.range(0.0, TAU), [r.range(-100.0, 100.0), r.range(-100.0, 100.0)]),
    };
    Some((PoseAt { at, base, speed: sp, rot, centre, round, zero }, which, half))
}

/// Least and most stretches a right count can be, by samples of the distance along the arc.
pub(super) fn oracle(s: &PoseAt) -> (usize, usize) {
    // In local coordinates, with no far centre.
    let [a, asp, th, turn, tilt, off, start, stop, from, to, q] = s.at;
    let b = a * asp;
    let l = ((a * th.sin()).powi(2) + (b * th.cos()).powi(2)).sqrt();
    let (tx, ty) = (-a * th.sin() / l, b * th.cos() / l);
    let (nx, ny) = (ty, -tx);
    let j = [a * th.cos() + off * nx, b * th.sin() + off * ny, 0.0];
    let d = [
        tilt.cos() * (turn.cos() * tx - turn.sin() * nx),
        tilt.cos() * (turn.cos() * ty - turn.sin() * ny),
        tilt.sin(),
    ];
    let inward = [-turn.sin() * tx - turn.cos() * nx, -turn.sin() * ty - turn.cos() * ny, 0.0];
    let (s0, s1) = (s.base[0] + start / s.speed, s.base[1] + stop / s.speed);
    let (r0, r1) = (s.base[2] + from, s.base[3] + to);
    let dist = |x: f64| {
        // C(th + x) - C(th), with no cancellation.
        let h = 0.5 * x;
        let m = th + h;
        let p = [-2.0 * a * h.sin() * m.sin() - off * nx, 2.0 * b * h.sin() * m.cos() - off * ny, 0.0];
        if s.round {
            let w = [p[0] - q * inward[0], p[1] - q * inward[1], 0.0];
            let x = -(w[0] * inward[0] + w[1] * inward[1]);
            let y = w[0] * d[0] + w[1] * d[1];
            let ax = [-inward[1] * d[2], inward[0] * d[2], -inward[0] * d[1] + inward[1] * d[0]];
            let hh = w[0] * ax[0] + w[1] * ax[1];
            let phi = y.atan2(x);
            let mid = 0.5 * (r0 + r1) / q;
            let hw = 0.5 * (r1 - r0) / q;
            let rel = phi - mid - TAU * ((phi - mid) / TAU).round();
            if rel.abs() <= hw {
                let ex = p[0] * p[0] + p[1] * p[1] - 2.0 * q * (p[0] * inward[0] + p[1] * inward[1]);
                let rr = x.hypot(y);
                // rr² + hh² = q² + ex
                return ((ex - hh * hh) / (rr + q)).hypot(hh);
            }
            let e = (mid + hw * rel.signum());
            let o = [q * 2.0 * (0.5 * e).sin().powi(2), q * e.sin()];
            let g = [p[0] - o[0] * inward[0] - o[1] * d[0], p[1] - o[0] * inward[1] - o[1] * d[1], -o[1] * d[2]];
            return (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
        }
        let t = (p[0] * d[0] + p[1] * d[1]).max(r0).min(r1);
        let g = [p[0] - t * d[0], p[1] - t * d[1], -t * d[2]];
        (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt()
    };
    let _ = j;
    let mut xs: Vec<f64> = (0..=4000).map(|i| s0 + (s1 - s0) * i as f64 / 4000.0).collect();
    let mut centres = vec![s0, s1, 0.0, TAU, -TAU];
    // coarse minima, then clusters about them
    let coarse: Vec<f64> = xs.iter().map(|&x| dist(x)).collect();
    for i in 0..xs.len() {
        let lo = i == 0 || coarse[i - 1] >= coarse[i];
        let hi = i + 1 == xs.len() || coarse[i + 1] >= coarse[i];
        if lo && hi {
            let (mut p, mut q) = (xs[i.saturating_sub(1)], xs[(i + 1).min(xs.len() - 1)]);
            for _ in 0..90 { let (m, n) = (p + (q - p) * 0.4, p + (q - p) * 0.6); if dist(m) <= dist(n) { q = n } else { p = m } }
            centres.push(0.5 * (p + q));
        }
    }
    for c in centres {
        for i in 0..400 {
            let w = 10f64.powf(-13.0 + 13.0 * i as f64 / 400.0);
            for x in [c - w, c, c + w] { if x >= s0 && x <= s1 { xs.push(x); } }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    // Two dips in one coarse cell: each least of the clustered samples again.
    let near: Vec<f64> = xs.iter().map(|&x| dist(x)).collect();
    let mut more = Vec::new();
    for i in 1..xs.len().saturating_sub(1) {
        if near[i - 1] < near[i] || near[i + 1] < near[i] || near[i] > 1e6 * s.zero { continue; }
        let (mut p, mut q) = (xs[i - 1], xs[i + 1]);
        for _ in 0..90 { let (m, n) = (p + (q - p) * 0.4, p + (q - p) * 0.6); if dist(m) <= dist(n) { q = n } else { p = m } }
        more.push(0.5 * (p + q));
    }
    xs.extend(more);
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let g: Vec<f64> = xs.iter().map(|&x| dist(x)).collect();
    let count = |level: f64, zero: f64| {
        let (mut n, mut inside, mut hit) = (0, false, false);
        for &v in &g {
            if v <= level { inside = true; if v <= zero { hit = true; } }
            else { if inside && hit { n += 1; } inside = false; hit = false; }
        }
        if inside && hit { n += 1; }
        // The gap between the arc's own ends, at their speed and not at `th`'s.
        let e = (s1 - s0 - TAU).abs();
        let at = th + s1;
        let whole = e * (a * at.sin()).hypot(b * at.cos()) < 5.0 * s.zero;
        (n, whole && g[0] <= level && g[g.len() - 1] <= level)
    };
    let e = 10.0 * s.zero;
    let (lo, wl) = count(1.05 * e, 0.95 * s.zero);
    let (hi, _) = count(0.95 * e, 1.05 * s.zero);
    (if wl && lo > 1 { lo - 1 } else { lo }, hi)
}

fn env(name: &str, or: f64) -> f64 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or) }

/// `f64` answers, hashed, and against the oracle.
#[test]
#[ignore = "a review's instrument"]
fn review_members() {
    let (seed, n, zero) = (env("RSEED", 1.0) as u64, env("RN", 1000.0) as usize, env("RZ", 1e-9));
    let mut r = Rng::from_seed(seed);
    for i in 0..n {
        let Some((s, which, _)) = draw(&mut r, zero) else { continue };
        let got = read(s.at[which], which, &s);
        let (lo, hi) = oracle(&s);
        for (o, g) in got.iter().enumerate() {
            let all = g.1.iter().filter(|v| v.0.ends_with("all_found") ).map(|v| v.1).collect::<Vec<_>>();
            let bad = g.0.is_some_and(|m| m < lo || m > hi);
            println!("M {i} {o} {:?} {:016x} esc={} all={all:?} true={lo}..{hi}{}", g.0, g.3, g.2.len(), if bad { " WRONG" } else { "" });
            if bad { println!("   {s:?}"); }
        }
    }
}

#[test]
#[ignore = "a review's instrument"]
fn review_boxes() {
    let (seed, n, zero) = (env("RSEED", 1.0) as u64, env("RN", 1000.0) as usize, env("RZ", 1e-9));
    let cap = env("RCAP", 60.0) as usize;
    let mut r = Rng::from_seed(seed);
    let only = env("RONLY", -1.0);
    let list: Option<Vec<usize>> = std::env::var("RLIST").ok().map(|l| l.split(',').filter_map(|x| x.parse().ok()).collect());
    for i in 0..n {
        let Some((s, which, half)) = draw(&mut r, zero) else { continue };
        if only >= 0.0 && only != i as f64 { continue; }
        if list.as_ref().is_some_and(|l| !l.contains(&i)) { continue; }
        let own = read(s.at[which], which, &s);
        for (o, own) in own.iter().enumerate() {
            if own.0.is_none() || !own.2.is_empty() { continue; }
            let d = drive(&s, which, half, o, own, cap);
            println!("B {i} {o} w{which} n={:?} leaves={} cert={:.3} part={:.3} flip={:.3} open={:.3} first=[{}] last=[{}] part=[{}]",
                own.0, d.leaves, d.certified, d.parted, d.flipped, d.open, d.first, d.last, d.part);
            if only >= 0.0 { println!("   {s:?} half {half:e}\n own {:?}", own.1); }
        }
    }
}

/// A meeting that stands at an extreme for every member, and one that slides past it.
#[test]
#[ignore = "a review's instrument"]
fn review_rows() {
    let cap = env("RCAP", 200.0) as usize;
    let z = 1e-9;
    let a = 0.1;
    let places: [(f64, [f64; 2]); 4] = [(0.0, [0.0, 0.0]), (0.7, [0.0, 0.0]), (0.7, [3.0, -2.0]), (2.1, [100.0, 70.0])];
    // label, start, stop, from, to, which, turn
    let rows = [
        ("arc end at the extreme, the line's end moves", 0.0, 0.05, -0.02, 4e-5, 9, 0.0),
        ("line end at the extreme, its other end moves", -0.05, 0.05, 0.0, 4e-5, 9, 0.0),
        ("arc end slides across the extreme", 0.0, 0.05, -0.02, 4e-5, 6, 0.0),
        ("line end slides across the extreme", -0.05, 0.05, 0.0, 4e-5, 8, 0.0),
        ("the line turns, the extreme sliding past the arc's end", 0.0, 0.05, -0.02, 4e-5, 3, 0.0),
        ("the lean moves", 0.0, 0.05, -0.02, 4e-5, 4, 0.0),
    ];
    for (rot, centre) in places {
        for &(label, start, stop, from, to, which, turn) in &rows {
            let at = [a, 1e-4, FRAC_PI_2, turn, 1.5 * z / a, 0.0, start, stop, from, to, 1.0];
            let s = PoseAt { at, base: [0.0; 4], speed: a, rot, centre, round: false, zero: z };
            let own = read(at[which], which, &s);
            for half in [1e-13, 1e-11, 1e-9] {
                let half = if which == 4 { half * 1e2 } else { half };
                for (o, own) in own.iter().enumerate() {
                    if own.0.is_none() || !own.2.is_empty() { println!("R {label} at {rot} {centre:?} {o}: member {:?} {:?}", own.0, own.2); continue; }
                    let d = drive(&s, which, half, o, own, cap);
                    let q: Vec<_> = own.1.iter().filter(|v| v.0.ends_with("AllFound") || v.0.ends_with("RootSide")).map(|v| v.1).collect();
                    println!("R {label} at {rot} {centre:?} ±{half:e} {o}: n={:?} q={q:?} leaves={} cert={:.3} part={:.3} flip={:.3} open={:.2e} last=[{}] part=[{}]", own.0, d.leaves, d.certified, d.parted, d.flipped, d.open, d.last, d.part);
                }
            }
        }
    }
}

fn spelled<T: Real>(m: &super::Meetings<T>) -> String {
    let at = |h: &super::Hit<T>| match h { super::Hit::On { .. } => "o", super::Hit::End(super::SpanEnd::Start) => "S", super::Hit::End(super::SpanEnd::Stop) => "T" };
    let list = |l: &[super::Meeting<T>]| { let mut v: Vec<String> = l.iter().map(|m| format!("{}{}{}", at(&m.on_a), at(&m.on_b), match &m.kind { super::MeetingKind::Crossing => "x".into(), super::MeetingKind::Touch { parting } => format!("t{:?}{:?}", parting.of_first, parting.of_second), super::MeetingKind::AtEnd => "e".into(), super::MeetingKind::Along => "r".into(), super::MeetingKind::Undecided => "?".to_string() })).collect(); v.sort(); v.join(",") };
    format!("{:?} [{}] [{}] {}", m.shared, list(&m.points), list(&m.beside), m.undecided.is_some())
}
pub(super) fn whole<T: StoresFoot + core::fmt::Debug>(p: T, which: usize, s: &PoseAt, order: usize, route: bool) -> (Result<String, String>, Vec<String>, Vec<String>) {
    let (arc, sa, runner, sb) = spans(p, which, s);
    let band = Band::new(s.zero, 10.0 * s.zero).unwrap();
    let (a, b) = (Span::new(&arc, sa), Span::new(&runner, sb));
    let (a, b) = if order == 0 { (&a, &b) } else { (&b, &a) };
    let bracket = Bracket::open();
    let met = if route { super::meet_by_route(a, b, band) } else { meet(a, b, band) };
    let log = bracket.finish();
    (met.as_ref().map(spelled).map_err(|e| format!("{:?}", e.fault).chars().take(60).collect()), log.verdicts.iter().map(|v| format!("{} {:?}", v.predicate.name(), v.sign)).collect(), log.escalations.iter().map(|e| e.predicate().name().to_string()).collect())
}
/// The listed draws: answers over the box and at members, and the routes' first difference.
#[test]
#[ignore = "a review's instrument"]
fn listed() {
    let (seed, zero) = (env("RSEED", 1.0) as u64, env("RZ", 1e-9));
    let list: Vec<usize> = std::env::var("RLIST").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
    let mut r = Rng::from_seed(seed);
    for i in 0..=*list.iter().max().unwrap() {
        let Some((s, which, half)) = draw(&mut r, zero) else { continue };
        if !list.contains(&i) { continue }
        let c = s.at[which];
        println!("L {i} which {which} half {half:e} round {} at {:?}", s.round, s.at);
        for o in 0..2 {
            let bx = over_a_box(c - half, c + half, |p| whole(p, which, &s, o, true));
            let mut mem = std::collections::BTreeMap::<String, usize>::new();
            for j in 0..=40 { let m = whole(c - half + 2.0 * half * j as f64 / 40.0, which, &s, o, true); *mem.entry(format!("{:?} open {}", m.0, m.2.len())).or_default() += 1; }
            let mid = whole(c, which, &s, o, true);
            let k = bx.1.iter().zip(&mid.1).take_while(|(a, b)| a == b).count();
            println!("L   order {o} box {:?} open {:?}\nL     members {mem:?}\nL     routes part at {k}: box {:?}\nL     mid {:?}", bx.0, bx.2, &bx.1[k.min(bx.1.len())..(k + 8).min(bx.1.len())], &mid.1[k.min(mid.1.len())..(k + 8).min(mid.1.len())]);
        }
    }
}
