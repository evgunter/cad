//! Review probe, PR 11866: an oracle of its own for what is passed over.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]
use crate::Segment;
use crate::meeting::{Regions, read, span};
use crate::plane_differential::in_session;
use crate::seg::{Closed, Consistency, Seg, build_seg};
use crate::validate::Meeting;
use geom::StoresFoot;
use geom_core::*;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use test_utils::fuzz;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// Held from its start point: a far centre costs nothing.
#[derive(Clone, Copy, Debug)]
struct S {
    a: (f64, f64),
    /// Semi-axes; v == 0 a line of length u.
    u: f64,
    v: f64,
    th: f64,
    e0: f64,
    sweep: f64,
    /// Stored ends moved by this off the carrier.
    off: [(f64, f64); 2],
    circle: bool,
}
impl S {
    fn line(&self) -> bool {
        self.v == 0.0
    }
    fn rel(&self, t: f64) -> (f64, f64) {
        let (s, c) = self.th.sin_cos();
        let (x, y) = if self.line() {
            (self.u * t, 0.0)
        } else {
            // cos(e0+w)-cos(e0) = -2 sin(w/2) sin(e0+w/2)
            let h = 0.5 * self.sweep * t;
            let m = self.e0 + h;
            (-2.0 * self.u * h.sin() * m.sin(), 2.0 * self.v * h.sin() * m.cos())
        };
        (c * x - s * y, s * x + c * y)
    }
    fn at(&self, t: f64) -> (f64, f64) {
        let r = self.rel(t);
        (self.a.0 + r.0, self.a.1 + r.1)
    }
    fn centre(&self) -> (f64, f64) {
        let (s, c) = self.th.sin_cos();
        let (x, y) = (-self.u * self.e0.cos(), -self.v * self.e0.sin());
        (self.a.0 + c * x - s * y, self.a.1 + s * x + c * y)
    }
    fn ends(&self) -> [(f64, f64); 2] {
        let b = self.at(1.0);
        [
            (self.a.0 + self.off[0].0, self.a.1 + self.off[0].1),
            (b.0 + self.off[1].0, b.1 + self.off[1].1),
        ]
    }
    /// Extremes by sampling and golden refinement: x lo hi y lo hi, and where.
    fn extremes(&self) -> [(f64, f64); 4] {
        let n = 3000;
        let f = |k: usize, t: f64| {
            let p = self.at(t);
            [p.0, -p.0, p.1, -p.1][k]
        };
        core::array::from_fn(|k| {
            let (mut bi, mut b) = (0, f64::INFINITY);
            for i in 0..=n {
                let v = f(k, i as f64 / n as f64);
                if v < b {
                    (bi, b) = (i, v);
                }
            }
            let (mut lo, mut hi) = (
                (bi.max(1) - 1) as f64 / n as f64,
                ((bi + 1).min(n)) as f64 / n as f64,
            );
            for _ in 0..80 {
                let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                if f(k, m1) < f(k, m2) { hi = m2 } else { lo = m1 }
            }
            let t = 0.5 * (lo + hi);
            let v = f(k, t);
            let (v, t) = if v < b { (v, t) } else { (b, bi as f64 / n as f64) };
            (if k % 2 == 0 { v } else { -v }, t)
        })
    }
    fn moved(mut self, d: (f64, f64)) -> Self {
        self.a.0 += d.0;
        self.a.1 += d.1;
        self
    }
    fn build<T: Decide>(&self, by: (T, T), how: Consistency) -> Option<Seg<T>> {
        let l = T::from_f64;
        let pt = |(x, y): (f64, f64)| Point2::new(l(x) + by.0, l(y) + by.1);
        let [a, b] = self.ends();
        let seg = if self.line() {
            Segment::Line
        } else if self.circle {
            Segment::Arc(Arc2 { centre: pt(self.centre()), radius: l(self.u), sweep: l(self.sweep) })
        } else {
            let (s, c) = self.th.sin_cos();
            Segment::Ellipse(Ellipse2 {
                centre: pt(self.centre()),
                principal: UnitVec2::chord(Vec2::new(l(c), l(s))).0,
                semi_u: l(self.u),
                semi_v: l(self.v),
                sweep: l(self.sweep),
            })
        };
        build_seg(pt(a), pt(b), seg, how, band()).ok()
    }
}

fn sgn(r: &mut fuzz::Rng) -> f64 {
    if r.unit() < 0.5 { -1.0 } else { 1.0 }
}
fn any(r: &mut fuzz::Rng, kind: usize, far: f64) -> S {
    let eps = Tol::witness().get().eps;
    let where_ = if r.unit() < 0.5 { 2.0 } else { far };
    let a = (r.range(-where_, where_), r.range(-where_, where_));
    let u = r.log_uniform(0.01, 3.0);
    let th = if r.unit() < 0.1 { r.below(4) as f64 * PI / 2.0 } else { r.range(0.0, TAU) };
    let mut off = [(0.0, 0.0); 2];
    if r.unit() < 0.6 {
        for o in &mut off {
            let (t, m) = (r.range(0.0, TAU), 0.95 * eps * r.unit().sqrt());
            *o = (m * t.cos(), m * t.sin());
        }
    }
    match kind {
        0 => S { a, u, v: 0.0, th, e0: 0.0, sweep: 0.0, off, circle: false },
        1 => {
            let sweep = sgn(r) * r.log_uniform(0.05, 6.2);
            S { a, u, v: u, th, e0: r.range(0.0, TAU), sweep, off, circle: true }
        }
        _ => {
            // Slender, turned, nearly whole, short and far-centred ones.
            let slender = if r.unit() < 0.4 { r.log_uniform(1e-3, 0.05) } else { r.log_uniform(0.05, 0.95) };
            let (u, v) = if r.unit() < 0.7 { (u, u * slender) } else { (u * slender, u) };
            let sweep = sgn(r)
                * match r.below(4) {
                    0 => TAU - r.log_uniform(1e-2, 0.5),
                    1 => r.log_uniform(0.05, 1.0),
                    _ => r.range(0.5, 6.2),
                };
            let (u, v, sweep) = if r.unit() < 0.1 {
                let big = r.log_uniform(1e1, 1e4);
                (u * big, v * big, sweep.signum() * r.log_uniform(0.3, 3.0) / big)
            } else {
                (u, v, sweep)
            };
            S { a, u, v, th, e0: r.range(0.0, TAU), sweep, off, circle: false }
        }
    }
}

fn boxed<T: Decide>(s: &Seg<T>) -> [f64; 4] {
    let text = format!("{:?}", span(s).ok().unwrap().region());
    let pick = |k: &str| {
        let i = text.find(k).unwrap() + k.len() + 2;
        let t: String = text[i..].chars().take_while(|c| *c != ',' && *c != ' ' && *c != '}').collect();
        t.parse::<f64>().unwrap()
    };
    [pick("min_x"), pick("max_x"), pick("min_y"), pick("max_y")]
}

/// How far the true extremes and ends reach out of the box, most, in metres; and
/// how far the box reaches past them, most.
fn out(s: &S, b: [f64; 4]) -> (f64, f64) {
    // What the reader reads: the arc moved to pass through its stored start.
    // A circle's is about its stored centre, seamed towards its start; a line runs
    // from one stored end to the other.
    let e = if s.line() {
        let [a, b] = s.ends();
        [a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1)]
    } else if s.circle {
        let (c, a) = (s.centre(), s.ends()[0]);
        let mut m = *s;
        m.th = 0.0;
        m.e0 = (a.1 - c.1).atan2(a.0 - c.0);
        m.a = (c.0 + s.u * m.e0.cos(), c.1 + s.u * m.e0.sin());
        m.extremes().map(|x| x.0)
    } else {
        // Its phase is the foot's of its start, by Newton from the drawn phase.
        let (sn, cs) = s.th.sin_cos();
        let d = (cs * s.off[0].0 + sn * s.off[0].1, -sn * s.off[0].0 + cs * s.off[0].1);
        let mut w = 0.0f64;
        for _ in 0..30 {
            let h = 0.5 * w;
            let r = (-2.0 * s.u * h.sin() * (s.e0 + h).sin() - d.0, 2.0 * s.v * h.sin() * (s.e0 + h).cos() - d.1);
            let e = s.e0 + w;
            let (p1, p2) = ((-s.u * e.sin(), s.v * e.cos()), (-s.u * e.cos(), -s.v * e.sin()));
            w -= (r.0 * p1.0 + r.1 * p1.1) / (p1.0 * p1.0 + p1.1 * p1.1 + r.0 * p2.0 + r.1 * p2.1);
        }
        let mut m = *s;
        m.e0 += w;
        m.moved(s.off[0]).extremes().map(|x| x.0)
    };
    let mut most = [e[0], e[1], e[2], e[3]];
    for (x, y) in s.ends() {
        most = [most[0].min(x), most[1].max(x), most[2].min(y), most[3].max(y)];
    }
    let miss = [b[0] - most[0], most[1] - b[1], b[2] - most[2], most[3] - b[3]];
    (
        miss.iter().copied().fold(f64::MIN, f64::max),
        miss.iter().map(|x| -x).fold(f64::MIN, f64::max),
    )
}

/// How far out arcs are drawn, metres: `REV_FAR`, 1 km without it.
fn far() -> f64 { std::env::var("REV_FAR").ok().and_then(|x| x.parse().ok()).unwrap_or(1000.0) }
fn cover<T: Decide>(name: &str, n: usize) {
    let mut r = fuzz::start(name);
    let eps = Tol::witness().get().eps;
    let (mut worst, mut wide, mut built) = ((f64::MIN, None), (f64::MIN, None), 0);
    let mut inner = 0;
    for i in 0..fuzz::scaled(n) {
        let s = any(&mut r, if i % 8 == 0 { i / 8 % 2 } else { 2 }, far());
        let Some(g) = s.build::<T>((T::zero(), T::zero()), Consistency::Decide) else { continue };
        if !s.line() && !s.circle && Closed::of(&g).is_some() { continue; }
        built += 1;
        if s.extremes().iter().any(|e| e.1 > 1e-3 && e.1 < 1.0 - 1e-3) { inner += 1; }
        let b = boxed(&g);
        assert!(b.iter().all(|x| x.is_finite()), "{s:?} {b:?}");
        let (o, w) = out(&s, b);
        if o > worst.0 { worst = (o, Some(s)); }
        if w > wide.0 { wide = (w, Some(s)); }
    }
    println!("COVER {name}: {built} built, {inner} with an inner extreme, sticks out at most {:e} m = {:e} esc; looser at most {:e} esc\n   {:?}\n   {:?}",
        worst.0, worst.0 / (10.0 * eps), wide.0 / (10.0 * eps), worst.1, wide.1);
    assert!(worst.0 < 1.5 * eps, "{worst:?}");
}
#[test]
fn rev_cover_f64() { cover::<f64>("f64", 40_000) }
#[test]
fn rev_cover_interval() { cover::<Interval>("interval", 8_000) }
#[test]
fn rev_cover_dual() { cover::<Dual<f64>>("dual", 8_000) }
#[test]
fn rev_cover_sym() { in_session(|| cover::<Sym<Interval>>("sym", 300)) }

/// Pairs that meet, or come within the escalation, by construction.
fn meets<T: StoresFoot>(name: &str, n: usize, by: fn(f64) -> T, reads: bool) {
    let mut r = fuzz::start(name);
    let past = band().escalate();
    let (mut asked, mut rounded) = (0, 0);
    for i in 0..fuzz::scaled(n) {
        let (k1, k2) = [(2, 2), (2, 0), (0, 2), (2, 1)][i % 4];
        let one = any(&mut r, k1, 1000.0);
        let two = any(&mut r, k2, 1000.0);
        let on = |s: &S, r: &mut fuzz::Rng| match r.below(4) {
            0 => 0.0,
            1 => 1.0,
            2 => s.extremes()[r.below(4)].1,
            _ => r.unit(),
        };
        // Facing extremes half of the time.
        let (t1, t2) = if r.unit() < 0.5 {
            let k = r.below(4);
            (one.extremes()[k].1, two.extremes()[k ^ 1].1)
        } else {
            (on(&one, &mut r), on(&two, &mut r))
        };
        let (p, q) = (one.at(t1), two.at(t2));
        let f = [0.0, 0.1, 0.5, 0.9, 0.99, 1.0][r.below(6)] * 0.995;
        let dir = if r.unit() < 0.5 { r.below(4) as f64 * PI / 2.0 } else { r.range(0.0, TAU) };
        let d = (f * past * dir.cos(), f * past * dir.sin());
        // Ends off by up to eps stand nearer or farther: read with them on where f counts.
        let (mut one, mut two) = (one, two.moved((p.0 - q.0 + d.0, p.1 - q.1 + d.1)));
        if f > 0.8 { one.off = [(0.0, 0.0); 2]; two.off = [(0.0, 0.0); 2]; }
        let still = (T::zero(), T::zero());
        let (Some(a), Some(b)) = (
            one.build::<T>(still, Consistency::Decide),
            two.build::<T>((by(past), T::zero()), Consistency::Decide),
        ) else { continue };
        if Closed::of(&a).is_some() && Closed::of(&b).is_some() { continue; }
        // The move rounds by the coordinates' own ulp: ask only where the
        // built pair, measured again, is still within the escalation by it.
        let (p, q) = (one.at(t1), two.at(t2));
        let ulps = 16.0 * f64::EPSILON * [p.0, p.1, q.0, q.1, one.a.0, one.a.1, two.a.0, two.a.1].iter().fold(1.0f64, |m, x| m.max(x.abs()));
        if f > 0.8 && (p.0 - q.0).hypot(p.1 - q.1) + ulps > past { rounded += 1; continue; }
        asked += 1;
        let segs = [vec![a], vec![b]];
        let rg = Regions::of(&segs);
        let (x, y) = (rg.part((0, 0), (1, 0), band()), rg.part((1, 0), (0, 0), band()));
        assert!(!x && !y, "PASSED OVER at {f} of the escalation: {one:?}\n{two:?}\n{}", fuzz::replay());
    }
    println!("MEETS {name}: {asked} asked, none passed over; {rounded} left out, closer to the escalation than rounding");
}
#[test]
fn rev_meets_f64() { meets::<f64>("m f64", 60_000, |_| 0.0, false) }
#[test]
fn rev_meets_interval() { meets::<Interval>("m int", 8_000, |_| Interval::zero(), false) }
#[test]
fn rev_meets_interval_thin() { meets::<Interval>("m int thin", 4_000, |p| Interval::from_bounds(-0.01 * p, 0.01 * p), false) }
#[test]
fn rev_meets_interval_wide() { meets::<Interval>("m int wide", 4_000, |p| Interval::from_bounds(-1e3 * p, 30.0 * p), false) }
#[test]
fn rev_meets_dual() { meets::<Dual<f64>>("m dual", 8_000, |_| Dual::new(0.0, 1.0), false) }
#[test]
fn rev_meets_dual_interval() { meets::<Dual<Interval>>("m dual int", 2_000, |_| Dual::new(Interval::zero(), Interval::one()), false) }
#[test]
fn rev_meets_sym() { in_session(|| meets::<Sym<Interval>>("m sym", 200, |_| Sym::zero(), false)) }

/// Every number of an arc a box: its region holds the region of every member.
#[test]
fn rev_wide_boxes_hold_every_member() {
    let mut r = fuzz::start("wide members");
    let (mut read_, mut un, mut worst, mut poison) = (0, 0, f64::MIN, 0);
    let (mut alone, mut own_worst) = (0, f64::MIN);
    for i in 0..fuzz::scaled(6_000) {
        let s = any(&mut r, if i % 8 == 0 { i / 8 % 2 } else { 2 }, 50.0);
        let w = r.log_uniform(1e-12, 0.3);
        let iv = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        // The members first, then the box that holds each.
        let members: Vec<S> = (0..12).map(|k| {
            let mut m = s;
            let j = |r: &mut fuzz::Rng| if k < 4 { sgn(r) } else { r.range(-1.0, 1.0) };
            m.a = (s.a.0 + w * j(&mut r), s.a.1 + w * j(&mut r));
            if !s.line() {
                m.u = s.u * (1.0 + 0.3 * w * j(&mut r));
                m.v = if s.circle { m.u } else { s.v * (1.0 + 0.3 * w * j(&mut r)) };
                m.sweep = (s.sweep.abs() + w * j(&mut r)).clamp(0.03, 6.25) * s.sweep.signum();
            }
            m
        }).collect();
        let hull = |f: &dyn Fn(&S) -> f64| {
            let v: Vec<f64> = members.iter().map(f).collect();
            Interval::from_bounds(v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::MIN, f64::max))
        };
        let pt = |f: &dyn Fn(&S) -> (f64, f64)| Point2::new(hull(&|m| f(m).0), hull(&|m| f(m).1));
        let (sn, cs) = s.th.sin_cos();
        let seg = if s.line() { Segment::Line }
            else if s.circle { Segment::Arc(Arc2 { centre: pt(&|m| m.centre()), radius: hull(&|m| m.u), sweep: hull(&|m| m.sweep) }) }
            else { Segment::Ellipse(Ellipse2 { centre: pt(&|m| m.centre()), principal: UnitVec2::chord(Vec2::new(Interval::from_f64(cs), Interval::from_f64(sn))).0,
                semi_u: hull(&|m| m.u), semi_v: hull(&|m| m.v), sweep: hull(&|m| m.sweep) }) };
        let Ok(g) = build_seg(pt(&|m| m.ends()[0]), pt(&|m| m.ends()[1]), seg, Consistency::ByConstruction, band()) else { un += 1; continue };
        let Ok(sp) = span(&g) else { un += 1; continue };
        let b = boxed(&g);
        if b.iter().any(|x| x.is_nan()) { poison += 1; continue; }
        read_ += 1;
        for m in &members {
            let (o, _) = out(m, b);
            if o > worst { worst = o; }
            // Recorded, not asserted: the oracle's foot of a start off its carrier is
            // exact, and the kernel's is one step (`Ellipse2::phase_at`).
            // The member's own box, read at a point: the enclosure's own claim.
            let Some(own) = m.build::<f64>((0.0, 0.0), Consistency::ByConstruction) else { alone += 1; continue };
            let own = boxed(&own);
            let gap = (b[0] - own[0]).max(own[1] - b[1]).max(b[2] - own[2]).max(own[3] - b[3]);
            own_worst = own_worst.max(gap);
            assert!(gap < 1e-12, "own {gap:e} w {w:e} {m:?} {b:?} {own:?}");
        }
    }
    println!("WIDE: {read_} boxes held each of 12 members, {poison} poison, {un} not built; oracle worst {worst:e}; own box worst {own_worst:e}, {alone} members not built");
}

/// What the reader leaves open or answers of a pair that is passed over.
fn left_open<T: StoresFoot>(name: &str, n: usize, w: f64, by: fn(f64) -> T) {
    let mut r = fuzz::start(name);
    let past = band().escalate();
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    let mut first: BTreeMap<String, String> = BTreeMap::new();
    let (mut passed, mut near) = (0, f64::INFINITY);
    let noise = |x: f64| -> T { T::from_f64(x) };
    for i in 0..fuzz::scaled(n) {
        let (k1, k2) = [(2, 2), (2, 0), (0, 2), (2, 1)][i % 4];
        let one = any(&mut r, k1, 10.0);
        let mut two = any(&mut r, k2, 10.0);
        let (e1, e2) = (one.extremes().map(|x| x.0), two.extremes().map(|x| x.0));
        let gap = past * if r.unit() < 0.5 { r.range(1.3, 4.0) } else { r.log_uniform(3.0, 1e5) } + past * w;
        let k = 2 * r.below(2);
        let beside = if r.unit() < 0.5 { e1[k + 1] + gap - e2[k] } else { e1[k] - gap - e2[k + 1] };
        let o = 2 - k;
        let level = r.range(e1[o], e1[o + 1]) - r.range(e2[o], e2[o + 1]);
        two = two.moved(if k == 0 { (beside, level) } else { (level, beside) });
        let (Some(a), Some(b)) = (one.build::<T>((T::zero(), T::zero()), Consistency::Decide), two.build::<T>((by(past * w), by(past * w)), if w > 0.0 { Consistency::ByConstruction } else { Consistency::Decide })) else { continue };
        if Closed::of(&a).is_some() && Closed::of(&b).is_some() { continue; }
        let what = read(&a, &b, &[], band());
        let rg = Regions::of(&[vec![a], vec![b]]);
        if !rg.part((0, 0), (1, 0), band()) { *said.entry("not passed".into()).or_default() += 1; continue; }
        passed += 1;
        let key = match &what { Ok(m) => format!("{m:?}"), Err(e) => format!("{e:?}").chars().take(260).collect() };
        let key = key.split("margin").next().unwrap().to_string();
        if !matches!(what, Ok(Meeting::Clear)) {
            // The least distance, by sampling.
            let pts = |s: &S| (0..=1500).map(|i| s.at(i as f64 / 1500.0)).collect::<Vec<_>>();
            let (p, q) = (pts(&one), pts(&two));
            let mut d = f64::INFINITY;
            for x in &p { for y in &q { d = d.min((x.0 - y.0).hypot(x.1 - y.1)); } }
            near = near.min(d / past);
            first.entry(key.clone()).or_insert_with(|| format!("{:e} esc apart\n     {one:?}\n     {two:?}\n     {what:?}", d / past));
        }
        *said.entry(key).or_default() += 1;
    }
    println!("OPEN {name}: {passed} passed over; {said:#?}\n nearest of the open {near:e} esc");
    for (k, v) in first { println!("  -- {k}\n     {v}"); }
}
#[test]
fn rev_open_f64() { left_open::<f64>("o f64", 40_000, 0.0, |_| 0.0) }
#[test]
fn rev_open_interval() { left_open::<Interval>("o int", 4_000, 0.0, |_| Interval::zero()) }
#[test]
fn rev_open_interval_1() { left_open::<Interval>("o int 1", 3_000, 1.0, |w| Interval::from_bounds(-w, w)) }
#[test]
fn rev_open_interval_1e4() { left_open::<Interval>("o int 1e4", 3_000, 1e4, |w| Interval::from_bounds(-w, w)) }

/// Poison and infinities.
#[test]
fn rev_poison() {
    use geom_brep::SketchLine;
    use geom_brep::curve_pair::SketchSpan;
    fn line<T: Decide>(a: (T, T), b: (T, T)) -> geom_brep::curve_pair::SpanRegion {
        let (p, q) = (Point2::new(a.0, a.1), Point2::new(b.0, b.1));
        let (d, l) = UnitVec2::chord(q - p);
        SketchSpan::line(&SketchLine::along(p, d, l), q).region()
    }
    let far = line((100.0, 100.0), (101.0, 100.0));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e308] {
        for k in 0..4 {
            let mut v = [0.0, 0.0, 1.0, 0.0];
            v[k] = bad;
            let b = line((v[0], v[1]), (v[2], v[3]));
            println!("POISON {bad} at {k}: {b:?} parts {} {}", b.parts_from(&far, band()), far.parts_from(&b, band()));
        }
    }
    let marked = geom_core::Real::sqrt(Interval::from_bounds(-1.0, 4.0));
    let i = |x: f64| Interval::from_f64(x);
    let b = line((marked, i(0.0)), (i(1.0), i(0.0)));
    println!("MARKED {b:?} parts {}", b.parts_from(&far, band()));
    for (u, v, sw, cx) in [(f64::NAN, 1.0, 1.0, 0.0), (1.0, f64::INFINITY, 1.0, 0.0), (1.0, 0.5, f64::NAN, 0.0), (1.0, 0.5, f64::INFINITY, 0.0), (1.0, 0.5, 1.0, f64::NAN), (1.0, 0.5, 1.0, f64::INFINITY), (1.0, 0.5, 0.0, 0.0), (1.0,0.5,1e300,0.0)] {
        let e = SketchSpan::ellipse(Point2::new(1.0, 0.0), Point2::new(0.5, 0.5), Ellipse2 { centre: Point2::new(cx, 0.0), principal: UnitVec2::exact_x(), semi_u: u, semi_v: v, sweep: sw });
        match e { Ok(e) => { let b = e.region(); println!("ELL {u} {v} {sw} {cx}: {b:?} parts {}", b.parts_from(&far, band())) } Err(w) => println!("ELL {u} {v} {sw} {cx}: no span {w:?}") }
    }
}

/// **An end off its carrier, within the escalation of the other**, where the arc's own
/// box stands past it: only the stored ends keep the pair (red with them left out).
#[test]
fn rev_a_stored_end_keeps_the_pair() {
    let (eps, past) = (Tol::witness().get().eps, band().escalate());
    let arc = S { a: (0.0, 0.0), u: 1.0, v: 0.5, th: 0.0, e0: -2.5, sweep: 2.5, off: [(0.0, 0.0), (0.9 * eps, 0.0)], circle: false };
    let end = arc.at(1.0);
    let line = S { a: (0.0, 0.0), u: 0.2, v: 0.0, th: PI / 2.0, e0: 0.0, sweep: 0.0, off: [(0.0, 0.0); 2], circle: false };
    let m = line.at(0.5);
    let line = line.moved((end.0 + 0.9 * eps + 0.95 * past - m.0, end.1 - m.1));
    let build = |s: &S| s.build::<f64>((0.0, 0.0), Consistency::Decide).unwrap();
    let said = read(&build(&arc), &build(&line), &[], band());
    println!("ENDOFF the reader says {said:?}");
    assert!(!Regions::of(&[vec![build(&arc)], vec![build(&line)]]).part((0, 0), (1, 0), band()));
}
