//! Reviewer's probes of `parted_by_sides`. They print, and most assert nothing.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use geom::{Curve3, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, Point3, Real, Sym, SymBudget, SymRules, UnitVec2,
    UnitVec3, Vec3,
};
use std::collections::BTreeMap;
use test_utils::fuzz::Rng;

use super::pose::parted_by_sides;
use super::span::OwnEnd;
use super::{Hit, InOnePlane, MeetRefusal, Meetings, SketchSpan, Span, SpanEnd};
use crate::SketchLine;

type Lane = Sym<Interval>;
type P = [f64; 2];
type Shared = Vec<(SpanEnd, SpanEnd)>;
const EPS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];
use SpanEnd::{Start, Stop};

fn sess<R>(run: impl FnOnce() -> R) -> R {
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    with_session_rules(budget, SymRules::shipped(), run).0
}
fn par(n: u64, c: f64, h: f64) -> Lane {
    if h == 0.0 {
        return Lane::from_f64(c);
    }
    Sym::param_over(ParamSymbol::new(n as _), Interval::from_bounds(c - h, c + h), c - h, c + h)
}
fn sk<T: Decide>(a: [T; 2], b: [T; 2]) -> SketchSpan<T> {
    let (a, b) = (Point2::new(a[0], a[1]), Point2::new(b[0], b[1]));
    let (d, l) = UnitVec2::chord(b - a);
    SketchSpan::line(&SketchLine::along(a, d, l), b).landing_within([0, 0])
}
fn crv<T: Decide>(a: [T; 2], b: [T; 2]) -> (Curve3<T>, T, [Point3<T>; 2]) {
    let [p, q] = [a, b].map(|p| Point3::new(p[0], p[1], T::zero()));
    let (d, l) = UnitVec3::chord(q - p);
    (Curve3::line(p, d), l, [p, q])
}
/// What the new road says by itself.
fn sides<T: Decide>(l: [[[T; 2]; 2]; 2], sh: &[(SpanEnd, SpanEnd)], band: Band) -> bool {
    let (ca, la, [a0, a1]) = crv(l[0][0], l[0][1]);
    let (cb, lb, [b0, b1]) = crv(l[1][0], l[1][1]);
    let mk = |c, l, p, q| {
        Span::new(c, (T::zero(), l))
            .named(Start, p, OwnEnd::Within(0))
            .named(Stop, q, OwnEnd::Within(0))
    };
    parted_by_sides([&mk(&ca, la, a0, a1), &mk(&cb, lb, b0, b1)], sh, Vec3::unit_z(), band)
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
enum Said { Clear, Run, Meets, Refuses }
fn said<T: Decide>(r: &Result<Meetings<T>, MeetRefusal<T>>, sh: &[(SpanEnd, SpanEnd)]) -> Said {
    match r {
        Err(_) => Said::Refuses,
        Ok(m) if m.shares_a_run() => Said::Run,
        Ok(m) => {
            let v = m.took_in.is_empty() && m.beside.is_empty() && m.points.iter().all(|m| {
                matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y)) if sh.contains(&(x, y)))
            });
            if v { Said::Clear } else { Said::Meets }
        }
    }
}
fn both<T: StoresFoot>(l: [[[T; 2]; 2]; 2], sh: &[(SpanEnd, SpanEnd)], band: Band)
-> [Result<Meetings<T>, MeetRefusal<T>>; 2] {
    let p = InOnePlane::in_sketch(sk(l[0][0], l[0][1]), sk(l[1][0], l[1][1])).sharing(sh, band);
    [p.meet(band), p.meet_by_carriers(band)]
}
fn to_seg(p: P, [a, b]: [P; 2]) -> f64 {
    let (d, w) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
    let t = ((w[0] * d[0] + w[1] * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    // From the nearer end, so the rounding is small where the vertex is shared.
    (w[0] - t * d[0]).hypot(w[1] - t * d[1])
}
fn cr(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn len([a, b]: [P; 2]) -> f64 { (b[0] - a[0]).hypot(b[1] - a[1]) }
/// The number of `[topology.census]`: least distance, or of two that share one vertex the
/// shorter's largest distance from the other (at its far end).
fn census([a, b]: [[P; 2]; 2], sh: &[(SpanEnd, SpanEnd)]) -> Option<f64> {
    match sh {
        [] => {
            let x = cr(a[0], a[1], b[0]) * cr(a[0], a[1], b[1]) < 0.0
                && cr(b[0], b[1], a[0]) * cr(b[0], b[1], a[1]) < 0.0;
            Some(if x { 0.0 } else {
                to_seg(a[0], b).min(to_seg(a[1], b)).min(to_seg(b[0], a)).min(to_seg(b[1], a))
            })
        }
        [(x, y)] => {
            let far = |s: [P; 2], e| if e == Start { s[1] } else { s[0] };
            Some(if len(a) <= len(b) { to_seg(far(a, *x), b) } else { to_seg(far(b, *y), a) })
        }
        _ => None,
    }
}

/// A corner folded back: a host of 1 m, a leg of `long` whose far end stands `off` zeros
/// off the host's line. At the host's far end they are `off/long` apart.
#[test]
fn k4_fold_table() {
    for z in EPS {
        let band = Band::new(z, 10.0 * z).unwrap();
        for (long, off) in [(2.0, 15.0), (12.0, 10.5), (20.0, 15.0), (100.0, 50.0), (1e3, 11.0), (1e3, 500.0)] {
            let l = [[[-1.0, 0.0], [0.0, 0.0]], [[0.0, 0.0], [-long, off * z]]];
            let sh = [(Stop, Start)];
            let [n, c] = both(l, &sh, band);
            let li = l.map(|s| s.map(|p| p.map(Interval::from_f64)));
            let [ni, ci] = both(li, &sh, band);
            let w = 1e-3 * z;
            let (bn, bc) = sess(|| {
                let v = [par(1, 0.0, 0.01), par(2, 0.0, 0.01)];
                let k = Lane::from_f64;
                let lb = [[[v[0] - k(1.0), v[1]], v], [v, [v[0] - k(long), v[1] + par(3, off * z, w)]]];
                let [n, c] = both(lb, &sh, band);
                (said(&n, &sh), said(&c, &sh))
            });
            println!("eps {z:e} leg {long} m, {off} zeros off; apart {:.3} zeros at the host's far end: f64 sides {} meet {:?} carriers {:?} | Interval {:?} {:?} | box {bn:?} {bc:?}",
                census(l, &sh).unwrap() / z, sides(l, &sh, band), said(&n, &sh), said(&c, &sh), said(&ni, &sh), said(&ci, &sh));
        }
    }
}

fn place(l: [[P; 2]; 2], turn: f64, at: P) -> [[P; 2]; 2] {
    let (s, c) = turn.sin_cos();
    l.map(|s2| s2.map(|p| [at[0] + p[0] * c - p[1] * s, at[1] + p[0] * s + p[1] * c]))
}
/// A pair in metres of `size`, before a turn.
fn draw(r: &mut Rng, k: usize, z: f64, size: f64) -> ([[P; 2]; 2], Shared, &'static str) {
    let p = |r: &mut Rng| [r.range(-1.0, 1.0) * size, r.range(-1.0, 1.0) * size];
    let small = |r: &mut Rng| r.log_uniform(0.05, 1e3) * z * [1.0, -1.0][r.below(2)];
    let long = size * r.log_uniform(1e-3, 1.0).max(40.0 * z / size);
    let turn_ends = |mut l: [[P; 2]; 2], mut y: SpanEnd, mut x: SpanEnd, r: &mut Rng| {
        if r.below(2) == 0 { l[0].swap(0, 1); x = if x == Start { Stop } else { Start }; }
        if r.below(2) == 0 { l[1].swap(0, 1); y = if y == Start { Stop } else { Start }; }
        (l, vec![(x, y)])
    };
    match k % 7 {
        0 => ([[p(r), p(r)], [p(r), p(r)]], vec![], "any, none shared"),
        1 => {
            // side by side, any overlap
            let (o1, o2, s) = (small(r), small(r), r.range(-1.5, 1.5) * size);
            ([[[0.0, 0.0], [size, 0.0]], [[s, o1], [s + long, o2]]], vec![], "side by side")
        }
        2 => {
            let (o, x) = (small(r), r.range(-0.1, 1.1) * size);
            let q = p(r);
            ([[[0.0, 0.0], [size, 0.0]], [[x, o], [x + q[0], o + q[1]]]], vec![], "an end beside")
        }
        3 => {
            let v = p(r);
            let (l, s) = turn_ends([[p(r), v], [v, p(r)]], Start, Stop, r);
            (l, s, "any corner")
        }
        4 | 5 => {
            // folded back, either the longer
            let o = small(r);
            let (x, y) = if k % 2 == 0 { (size, long) } else { (long, size) };
            let (l, s) = turn_ends([[[-x, 0.0], [0.0, 0.0]], [[0.0, 0.0], [-y, o]]], Start, Stop, r);
            (l, s, "folded back")
        }
        _ => {
            let o = small(r);
            let (l, s) = turn_ends([[[-size, 0.0], [0.0, 0.0]], [[0.0, 0.0], [long, o]]], Start, Stop, r);
            (l, s, "straight on")
        }
    }
}
fn sizes(r: &mut Rng, z: f64) -> f64 { [60.0 * z, 1e4 * z, 1e-3, 1.0, 1e3][r.below(5)].max(60.0 * z) }

/// The shape of an answer, for a comparison in the two orders.
fn shape<T: Decide>(r: &Result<Meetings<T>, MeetRefusal<T>>, swap: bool) -> String {
    match r {
        Err(_) => "refuses".into(),
        Ok(m) => {
            let mut p: Vec<String> = m.points.iter().map(|m| {
                let (x, y) = if swap { (m.on_b, m.on_a) } else { (m.on_a, m.on_b) };
                let e = |h: Hit<T>| match h { Hit::End(e) => format!("{e:?}"), _ => "on".into() };
                let k = format!("{:?}", m.kind);
                format!("{} {} {}", e(x), e(y), k.split(['{', '(']).next().unwrap())
            }).collect();
            p.sort();
            format!("{:?} {p:?} {} {} {:?}", m.shared, m.beside.len(), m.took_in.len(), m.undecided)
        }
    }
}

#[test]
fn k4_points_population() {
    let n: usize = std::env::var("K4_N").ok().map_or(20_000, |n| n.parse().unwrap());
    for z in EPS {
        let band = Band::new(z, 10.0 * z).unwrap();
        let mut r = Rng::from_seed(0x4b34);
        let mut t: BTreeMap<(&str, String), usize> = BTreeMap::new();
        let mut first: BTreeMap<(&str, String), String> = BTreeMap::new();
        for k in 0..n {
            let size = sizes(&mut r, z);
            let (l, sh, what) = draw(&mut r, k, z, size);
            let l = if k % 2 == 0 { l } else { place(l, r.range(0.0, 6.3), [r.range(-1.0, 1.0) * size, r.range(-1.0, 1.0) * size]) };
            if len(l[0]) < 12.0 * z || len(l[1]) < 12.0 * z { continue; }
            let back: Shared = sh.iter().map(|&(x, y)| (y, x)).collect();
            let (s, s2) = (sides(l, &sh, band), sides([l[1], l[0]], &back, band));
            let num = census(l, &sh).unwrap() / z;
            let slack = 1e-9 + 1e-15 * size / z;
            let class = if num >= 10.0 * (1.0 - slack) { "number definite" } else if num > 1.0 { "NUMBER IN THE SLIVER BAND" } else { "NUMBER ZERO" };
            let [new, old] = both(l, &sh, band);
            let [new2, _] = both([l[1], l[0]], &back, band);
            let mut add = |key: String| {
                first.entry((what, key.clone())).or_insert_with(|| format!("{l:?} {sh:?} number {num}"));
                *t.entry((what, key)).or_default() += 1;
            };
            if s != s2 { add("ORDER: the sides differ".into()); }
            if shape(&new, false) != shape(&new2, true) {
                add(format!("order differs, sides {s}: {:?} {:?}", said(&new, &sh), said(&new2, &back)));
            }
            if s { add(format!("sides clear, {class}, carriers {:?}", said(&old, &sh))); }
            if s && said(&old, &sh) == Said::Clear && format!("{new:?}") != format!("{old:?}") { add("SIDES AND CARRIERS CLEAR, MEETINGS DIFFER".into()); }
            if !s && format!("{new:?}") != format!("{old:?}") { add(format!("sides not; spans answer {:?} for {:?}", said(&new, &sh), said(&old, &sh))); }
            if !s && num >= 10.0 * (1.0 + slack) && said(&new, &sh) != Said::Clear { add(format!("definite and not cleared: {:?}", said(&new, &sh))); }
            add("drawn".into());
        }
        println!("== eps {z:e}");
        for (k, v) in &t { println!("{:18} {:70} {v}   e.g. {}", k.0, k.1, if k.1 == "drawn" { "" } else { &first[k] }); }
    }
}

/// Boxes: every coordinate of every vertex by itself, or a vertex's alone, or a leg turned by
/// an angle that is a box up to a whole half turn, or whose length is one that reaches nought.
fn boxed<T: StoresFoot>(name: &str, par: &dyn Fn(u64, f64, f64) -> T, in_s: &dyn Fn(&mut dyn FnMut())) {
    let n: usize = std::env::var("K4_B").ok().map_or(3_000, |n| n.parse().unwrap());
    for z in EPS {
        let band = Band::new(z, 10.0 * z).unwrap();
        let mut r = Rng::from_seed(0x4b35);
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        let mut first: BTreeMap<String, String> = BTreeMap::new();
        for k in 0..n {
            let size = sizes(&mut r, z);
            let (l, sh, what) = draw(&mut r, k, z, size);
            let l = if r.below(2) == 0 { l } else { place(l, r.range(0.0, 6.3), [0.3 * size, -0.2 * size]) };
            let wide = [0.0, 0.3 * z, 3.0 * z, 1e-4 * size, 1e-2 * size, 0.1 * size, 0.5 * size, 2.0 * size][r.below(8)];
            let mode = r.below(4);
            // Widths by vertex: [a0, a1, b0, b1].
            let w: [f64; 4] = match mode {
                0 => [wide; 4],
                1 => { let mut w = [0.0; 4]; w[r.below(4)] = wide; w }
                _ => [0.0; 4],
            };
            // Modes 2, 3: the second leg is its first point, and the way `ang ± dw` of `m ± dm`.
            let (q0, q1) = (l[1][0], l[1][1]);
            let (ang, m) = ((q1[1] - q0[1]).atan2(q1[0] - q0[0]), len(l[1]));
            let dw = [0.01, 0.3, 1.0, 1.7, 3.2][r.below(5)];
            let dm = if mode == 3 { m * [0.1, 0.9, 1.0, 1.5][r.below(4)] } else { 0.0 };
            let dw = if mode == 3 { 0.0 } else { dw };
            // A shared end is one vertex: one pair of symbols.
            let same = |x: usize, y: usize| sh.iter().any(|&(a, b)| (a == Stop) as usize == x && (b == Stop) as usize == y);
            let mut got = (false, Said::Refuses, Said::Refuses);
            in_s(&mut || {
                let v = |i: usize, p: P, w: f64| [par(10 + 2 * i as u64, p[0], w), par(11 + 2 * i as u64, p[1], w)];
                let a = [v(0, l[0][0], w[0]), v(1, l[0][1], w[1])];
                let mut b = [v(2, q0, w[2]), v(3, q1, w[3])];
                if mode >= 2 {
                    let (th, m) = (par(30, ang, dw), par(31, m, dm));
                    b[1] = [b[0][0] + m * th.cos(), b[0][1] + m * th.sin()];
                }
                for x in 0..2 { for y in 0..2 { if same(x, y) && (mode < 2 || y == 0) { b[y] = a[x]; } } }
                if mode >= 2 {
                    let (th, m) = (par(30, ang, dw), par(31, m, dm));
                    b[1] = [b[0][0] + m * th.cos(), b[0][1] + m * th.sin()];
                }
                let l = [a, b];
                got.0 = sides(l, &sh, band);
                if got.0 {
                    let [n, c] = both(l, &sh, band);
                    got.1 = said(&n, &sh);
                    got.2 = said(&c, &sh);
                }
            });
            if mode >= 2 && !sh.is_empty() && sh[0].1 == Stop { continue; }
            *t.entry(format!("{what}: drawn")).or_default() += 1;
            if !got.0 { continue; }
            let mut worst = (f64::INFINITY, l);
            for _ in 0..60 {
                let mut u = |w: f64| w * [-1.0, -1.0, 0.0, 1.0, 1.0, r.range(-1.0, 1.0)][r.below(6)];
                let mut mv = |p: P, w: f64| [p[0] + u(w), p[1] + u(w)];
                let a = [mv(l[0][0], w[0]), mv(l[0][1], w[1])];
                let mut b = [mv(q0, w[2]), mv(q1, w[3])];
                for x in 0..2 { for y in 0..2 { if same(x, y) { b[y] = a[x]; } } }
                if mode >= 2 {
                    let (th, m) = (ang + u(dw), m + u(dm));
                    b[1] = [b[0][0] + m * th.cos(), b[0][1] + m * th.sin()];
                }
                if len(a) == 0.0 || len(b) == 0.0 { worst = (-1.0, [a, b]); continue; }
                let num = census([a, b], &sh).unwrap();
                if num < worst.0 { worst = (num, [a, b]); }
            }
            let (num, at) = (worst.0 / z, worst.1);
            let slack = 1e-9 + 4e-15 * (size + 2.0 * wide) / z;
            let class = if num < 0.0 { "A LEG OF NO LENGTH" } else if num >= 10.0 * (1.0 - slack) { "every member's number definite" } else if num > 1.0 { "A MEMBER IN THE SLIVER BAND" } else { "A MEMBER'S NUMBER ZERO" };
            let key = format!("{what}: sides clear, {class}, meet {:?}, carriers {:?}", got.1, got.2);
            first.entry(key.clone()).or_insert_with(|| format!("mode {mode} {l:?} {sh:?} wide {wide:e} ang {dw} m {dm:e}; member {at:?} number {num}"));
            *t.entry(key).or_default() += 1;
        }
        println!("== {name}, eps {z:e}");
        for (k, v) in &t { println!("{k:120} {v}   {}", first.get(k).map_or("", |s| s)); }
    }
}
#[test]
fn k4_boxes_sym() { boxed::<Lane>("Sym<Interval>", &par, &|f| sess(|| f())); }
#[test]
fn k4_boxes_interval() { boxed::<Interval>("Interval", &|_, c, h| Interval::from_bounds(c - h, c + h), &|f| f()); }

/// Two that share no end, each line's own carrier off the end its holder names, as
/// `SketchSpan::line` admits when nothing is said of it.
#[test]
fn k4_named_off_its_carrier() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    let skew = |a: P, b: P, own: P| {
        let (a, b, own) = (Point2::new(a[0], a[1]), Point2::new(b[0], b[1]), Point2::new(own[0], own[1]));
        let (d, l) = UnitVec2::chord(own - a);
        SketchSpan::line(&SketchLine::along(a, d, l), b)
    };
    for (gap, off) in [(10.5, 9.0), (10.5, 6.0), (10.5, 1.0), (18.0, 9.5), (30.0, 9.5)] {
        let a = skew([-1.0, 0.0], [1.0, 0.0], [1.0, off * z]);
        let b = skew([-1.0, gap * z], [1.0, gap * z], [1.0, (gap - off) * z]);
        let p = InOnePlane::in_sketch(a, b);
        println!("named ends {gap} zeros apart, each carrier {off} off its stop: meet {:?}, carriers {:?}", said(&p.meet(band), &[]), said(&p.meet_by_carriers(band), &[]));
    }
}

/// One vertex, held as two copies `d` zeros apart, each line said to end at its own.
#[test]
fn k4_two_copies_of_a_vertex() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    for d in [0.5, 0.9, 5.0, 9.9] {
        let a = sk([-1.0, 0.0], [0.0, 0.0]);
        let b = sk([0.0, d * z], [-1.0, -40.0 * z]);
        let p = InOnePlane::in_sketch(a, b).sharing(&[(Stop, Start)], band);
        let (n, c) = (p.meet(band), p.meet_by_carriers(band));
        println!("copies {d} zeros apart, crossing {} m down the leg: meet {:?}, carriers {:?}", d / (d + 40.0), said(&n, &[(Stop, Start)]), said(&c, &[(Stop, Start)]));
    }
}

/// What a reading leaves on the record, by the new road and by the carriers' alone.
#[test]
fn k4_record() {
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    fn rec<T: StoresFoot>(l: [[[T; 2]; 2]; 2], sh: &[(SpanEnd, SpanEnd)], band: Band) -> [(Said, Vec<String>, Vec<String>); 2] {
        let p = InOnePlane::in_sketch(sk(l[0][0], l[0][1]), sk(l[1][0], l[1][1])).sharing(sh, band);
        let one = |f: &dyn Fn() -> Result<Meetings<T>, MeetRefusal<T>>| {
            let b = Bracket::open();
            let m = f();
            let log = b.finish();
            (said(&m, sh), log.verdicts.iter().map(|v| format!("{:?} {:?}", v.predicate, v.sign)).collect(), log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect())
        };
        [one(&|| p.meet(band)), one(&|| p.meet_by_carriers(band))]
    }
    let mut r = Rng::from_seed(0x4b36);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let n: usize = std::env::var("K4_R").ok().map_or(4_000, |n| n.parse().unwrap());
    for k in 0..n {
        let size = [1e-3, 1.0][r.below(2)];
        let (l, sh, _) = draw(&mut r, k, z, size);
        let s = sides(l, &sh, band);
        let [n, c] = rec(l, &sh, band);
        *t.entry(format!("f64 sides {s} {:?}/{:?}: verdicts alike {}, open alike {}, open by the new road {}", n.0, c.0, n.1 == c.1, n.2 == c.2, n.2.len())).or_default() += 1;
        if k % 4 == 0 {
            let w = [3.0 * z, 1e-4 * size, 0.05 * size][r.below(3)];
            sess(|| {
                let v = |i: u64, p: P| [par(10 + 2 * i, p[0], w), par(11 + 2 * i, p[1], w)];
                let a = [v(0, l[0][0]), v(1, l[0][1])];
                let mut b = [v(2, l[1][0]), v(3, l[1][1])];
                for &(x, y) in &sh { b[(y == Stop) as usize] = a[(x == Stop) as usize]; }
                let s = sides([a, b], &sh, band);
                let [nb, cb] = rec([a, b], &sh, band);
                *t.entry(format!("box sides {s} {:?}/{:?}: verdicts alike {}, open alike {}, open by the new road {}, verdicts as the member's {}", nb.0, cb.0, nb.1 == cb.1, nb.2 == cb.2, !nb.2.is_empty(), nb.1 == n.1)).or_default() += 1;
            });
        }
    }
    for (k, v) in &t { println!("{k}  {v}"); }
}

/// The cost: a star of nine lines, every pair, the least of 20.
#[test]
fn k4_cost() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    fn star<T: StoresFoot>(name: &str, par: &dyn Fn(u64, f64) -> T, band: Band) {
        let p: Vec<[T; 2]> = (0..9u64).map(|i| {
            let t = i as f64 * std::f64::consts::TAU / 9.0 + 0.2;
            let r = if i % 2 == 0 { 1.0 } else { 0.5 };
            [par(2 * i + 10, r * t.cos()), par(2 * i + 11, r * t.sin())]
        }).collect();
        let s: Vec<_> = (0..9).map(|i| sk(p[i], p[(i + 1) % 9])).collect();
        let mut best = [f64::INFINITY; 2];
        let mut by = 0;
        for _ in 0..20 {
            for new in [0, 1] {
                let t = std::time::Instant::now();
                by = 0;
                for i in 0..9 { for j in i + 1..9 {
                    let sh: Shared = if j == i + 1 { vec![(Stop, Start)] } else if (j + 1) % 9 == i { vec![(Start, Stop)] } else { vec![] };
                    let q = InOnePlane::in_sketch(s[i].clone(), s[j].clone()).sharing(&sh, band);
                    let m = if new == 0 { q.meet(band) } else { q.meet_by_carriers(band) };
                    by += usize::from(said(&m, &sh) == Said::Clear);
                }}
                best[new] = best[new].min(t.elapsed().as_secs_f64() * 1e6);
            }
        }
        println!("{name}: now {:.0} us, before {:.0} us, {:.1} times; clear {by} of 36", best[0], best[1], best[1] / best[0]);
    }
    star::<f64>("f64", &|_, c| c, band);
    star::<Interval>("Interval", &|_, c| Interval::from_f64(c), band);
    sess(|| star::<Lane>("Sym at a point", &|_, c| Lane::from_f64(c), band));
    sess(|| star::<Lane>("Sym over 1e-3", &|n, c| par(n, c, 1e-3), band));
}
