//! Review probes (review-corners-d2): a population of corners, pairs and
//! two-vertex loops of lines, arcs and ellipse arcs, each read by the carriers
//! alone and by the reader; what is newly answered, and a share of what is
//! refused, goes to a file for a judge that is not in this crate.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::Instant;

use geom::StoresFoot;
use geom_core::{Arc2, Band, Ellipse2, Interval, Point2, Dual, Point3, Real, Sym, SymBudget, SymRules, UnitVec2, Vec2, Vec3};
use test_utils::fuzz::Rng;

use geom_brep::curve_pair::{Hit, InOnePlane, MeetRefusal, Meetings, SketchSpan, SpanEnd};
use geom_brep::SketchLine;

type P = [f64; 2];

#[derive(Clone, Copy, Debug)]
pub(super) enum S {
    L { a: P, b: P },
    A { a: P, b: P, c: P, r: f64, w: f64 },
    E { a: P, b: P, c: P, phi: f64, p: f64, q: f64, w: f64 },
}

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}

fn rot(t: f64, [x, y]: P) -> P {
    let (s, c) = t.sin_cos();
    [x * c - y * s, x * s + y * c]
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

impl S {
    fn ends(self) -> [P; 2] {
        match self {
            S::L { a, b } | S::A { a, b, .. } | S::E { a, b, .. } => [a, b],
        }
    }
    fn back(self) -> S {
        match self {
            S::L { a, b } => S::L { a: b, b: a },
            S::A { a, b, c, r, w } => S::A { a: b, b: a, c, r, w: -w },
            S::E { a, b, c, phi, p, q, w } => S::E { a: b, b: a, c, phi, p, q, w: -w },
        }
    }
    fn map(self, f: impl Fn(P) -> P, turn: f64, scale: f64) -> S {
        match self {
            S::L { a, b } => S::L { a: f(a), b: f(b) },
            S::A { a, b, c, r, w } => S::A { a: f(a), b: f(b), c: f(c), r: r * scale, w },
            S::E { a, b, c, phi, p, q, w } => {
                S::E { a: f(a), b: f(b), c: f(c), phi: phi + turn, p: p * scale, q: q * scale, w }
            }
        }
    }
    fn mirrored(self) -> S {
        let f = |[x, y]: P| [x, -y];
        match self {
            S::L { a, b } => S::L { a: f(a), b: f(b) },
            S::A { a, b, c, r, w } => S::A { a: f(a), b: f(b), c: f(c), r, w: -w },
            S::E { a, b, c, phi, p, q, w } => {
                S::E { a: f(a), b: f(b), c: f(c), phi: -phi, p, q, w: -w }
            }
        }
    }
    /// The span, each input through `f`; the start or the end taken as `ends` has it.
    fn span<T: StoresFoot>(self, f: &dyn Fn(f64) -> T, e: [Point2<T>; 2]) -> Option<SketchSpan<T>> {
        let pt = |[x, y]: P| Point2::new(f(x), f(y));
        let [a, b] = e;
        match self {
            S::L { .. } => Some(SketchSpan::line(&SketchLine::through(a, b).ok()?, b)),
            S::A { c, r, w, .. } => {
                SketchSpan::arc(a, b, Arc2 { centre: pt(c), radius: f(r), sweep: T::from_f64(w) }).ok()
            }
            S::E { c, phi, p, q, w, .. } => {
                let d = Vec2::new(T::from_f64(phi.cos()), T::from_f64(phi.sin()));
                let e = Ellipse2 {
                    centre: pt(c),
                    principal: UnitVec2::normalized(d),
                    semi_u: f(p),
                    semi_v: f(q),
                    sweep: T::from_f64(w),
                };
                SketchSpan::ellipse(a, b, e).ok()
            }
        }
    }
    fn text(self) -> String {
        let h = |v: &[f64]| v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(" ");
        match self {
            S::L { a, b } => format!("L {}", h(&[a[0], a[1], b[0], b[1]])),
            S::A { a, b, c, r, w } => format!("A {}", h(&[a[0], a[1], b[0], b[1], c[0], c[1], r, w])),
            S::E { a, b, c, phi, p, q, w } => {
                format!("E {}", h(&[a[0], a[1], b[0], b[1], c[0], c[1], phi, p, q, w]))
            }
        }
    }
}

fn sgn(rng: &mut Rng) -> f64 {
    if rng.unit() < 0.5 { -1.0 } else { 1.0 }
}

/// A leg out of the origin along `dir`, bending left by `k`, `long` metres, its carrier
/// `off` off the origin along its normal.
fn arc_or_line(dir: f64, k: f64, long: f64, off: f64) -> S {
    let u = [dir.cos(), dir.sin()];
    let n = [-u[1], u[0]];
    if k.abs() < 1e-4 {
        return S::L { a: [0.0; 2], b: [u[0] * long, u[1] * long] };
    }
    let r = 1.0 / k.abs();
    let c = [n[0] / k + n[0] * off, n[1] / k + n[1] * off];
    let w = (long * k).clamp(-TAU + 1e-9, TAU - 1e-9);
    // The far end, from the start that the carrier has.
    let s = [-c[0], -c[1]];
    let l = s[0].hypot(s[1]);
    let s = [s[0] / l * r, s[1] / l * r];
    let b = add(c, rot(w, s));
    S::A { a: [0.0; 2], b, c, r, w }
}

fn ellipse(rng: &mut Rng, dir: f64, off: f64, size: f64, k: Option<f64>) -> S {
    let asp = if rng.unit() < 0.5 { rng.log_uniform(1.0, 10.0) } else { rng.log_uniform(1.0, 3e4) };
    let (mut p, mut q) = (size, size / asp);
    if rng.unit() < 0.5 {
        core::mem::swap(&mut p, &mut q);
    }
    let t0 = match rng.below(3) {
        0 => rng.range(0.0, TAU),
        1 => PI * 0.5 * rng.below(4) as f64,
        _ => PI * 0.5 * rng.below(4) as f64 + sgn(rng) * rng.log_uniform(1e-8, 0.3),
    };
    let mut w = sgn(rng) * match rng.below(4) {
        0 => rng.log_uniform(1e-4, 1.0),
        1 => rng.range(0.5, 5.0),
        2 => TAU - rng.log_uniform(1e-9, 1.0),
        _ => rng.range(0.5, 2.0),
    };
    let (s, c) = t0.sin_cos();
    let sp = (p * s).hypot(q * c);
    if let Some(k) = k {
        // Scaled to bend as `k` does where it starts, and turned its way.
        let bend = p * q / sp.powi(3);
        let g = (bend / k.abs().max(1e-3)).clamp(1e-6, 1e6);
        p *= g;
        q *= g;
        if p.max(q) > 1e3 || p.min(q) < 1e-6 {
            p /= g;
            q /= g;
        }
        w = w.abs() * k.signum();
    }
    let g = w.signum();
    let along = [-p * s * g, q * c * g];
    let phi = dir - along[1].atan2(along[0]);
    let n = [-dir.sin(), dir.cos()];
    let at = rot(phi, [p * c, q * s]);
    let ce = [-at[0] + n[0] * off, -at[1] + n[1] * off];
    let t1 = t0 + w;
    let b = add(ce, rot(phi, [p * t1.cos(), q * t1.sin()]));
    S::E { a: [0.0; 2], b, c: ce, phi, p, q, w }
}

pub(super) struct Case {
    pub pair: [S; 2],
    pub ends: Vec<(SpanEnd, SpanEnd)>,
    pub label: &'static str,
}

/// One pair: `kind` 0 a corner, 1 apart, 2 two vertices.
pub(super) fn draw(rng: &mut Rng, eps: f64) -> Case {
    let kind = rng.below(4).saturating_sub(1);
    let size = rng.log_uniform(0.01, 10.0);
    let long = |rng: &mut Rng| match rng.below(6) {
        0 => eps * rng.log_uniform(15.0, 1e4),
        1 | 2 => size * rng.log_uniform(1e-3, 1.0),
        _ => size * rng.range(0.2, 5.0),
    };
    let off = |rng: &mut Rng| if rng.unit() < 0.6 { 0.0 } else { sgn(rng) * rng.log_uniform(1e-3, 0.95) * eps };
    let k1 = if rng.unit() < 0.35 { 0.0 } else { sgn(rng) / size };
    let l1 = long(rng);
    let o1 = off(rng);
    let ell1 = rng.unit() < 0.3;
    let host = if ell1 {
        ellipse(rng, 0.0, o1, size, if k1 == 0.0 { None } else { Some(k1) })
    } else {
        arc_or_line(0.0, k1, l1, o1)
    };
    let on = rng.unit() < 0.5; // runs on, else folds back
    let th = match rng.below(6) {
        0 => 0.0,
        1 => sgn(rng) * rng.range(0.0, PI),
        2 => sgn(rng) * rng.log_uniform(1e-2 * eps, 1e2 * eps.sqrt()),
        _ => sgn(rng) * rng.log_uniform(0.1 * eps, 0.5),
    };
    let dir = if on { PI + th } else { th };
    // The bend of the host as the second leg would have it, were it the same curve.
    let base = if on { -k1 } else { k1 };
    let l2 = long(rng);
    let dk = match rng.below(6) {
        0 => 0.0,
        1 => sgn(rng) * eps * rng.log_uniform(0.1, 100.0) / l2.min(size).powi(2),
        2 => 2.0 * th / (l2 * rng.range(0.3, 1.2)),
        3 => sgn(rng) * rng.log_uniform(1e-3, 3.0) / size,
        4 => base * sgn(rng) * rng.log_uniform(1e-10, 1.0),
        _ => sgn(rng) * eps * rng.log_uniform(0.1, 1e3) / (size * size),
    };
    let k2 = base + dk;
    let o2 = off(rng);
    let mut leg = if rng.unit() < if ell1 { 0.6 } else { 0.25 } {
        let bend = (rng.unit() < 0.6 && k2 != 0.0).then_some(k2);
        ellipse(rng, dir, o2, size, bend)
    } else {
        let whole = rng.unit() < 0.2 && k2 != 0.0;
        let l = if whole { (TAU - rng.log_uniform(3.0 * eps, 2.0)) / k2.abs() } else { l2 };
        arc_or_line(dir, k2, l, o2)
    };
    let mut ends = vec![(SpanEnd::Stop, SpanEnd::Start)];
    let mut host = host.back();
    let mut label = if on { "on" } else { "fold" };
    if kind == 1 {
        ends.clear();
        label = "apart";
        let d = sgn(rng) * eps * rng.log_uniform(0.5, 60.0);
        let e = if rng.unit() < 0.5 {
            sgn(rng) * eps * rng.log_uniform(0.5, 60.0)
        } else {
            sgn(rng) * size * rng.log_uniform(1e-3, 3.0)
        };
        let by = [e, d];
        leg = leg.map(|p| add(p, by), 0.0, 1.0);
    } else if kind == 2 {
        label = "two";
        // Turned and sized so that the leg ends at the host's start.
        let [w, _] = host.ends();
        let [_, b] = leg.ends();
        let (g, t) = (w[0].hypot(w[1]) / b[0].hypot(b[1]), w[1].atan2(w[0]) - b[1].atan2(b[0]));
        if g.is_finite() && g > 1e-6 && g < 1e6 {
            leg = leg.map(|p| rot(t, [p[0] * g, p[1] * g]), t, g);
            match &mut leg {
                S::L { b, .. } | S::A { b, .. } | S::E { b, .. } => *b = w,
            }
            ends.push((SpanEnd::Start, SpanEnd::Stop));
        }
    }
    // Placed.
    let far = match rng.below(4) {
        0 | 1 => 0.0,
        2 => 10.0,
        _ => 1000.0,
    };
    let (t, at) = (rng.range(0.0, TAU), [far * rng.range(-1.0, 1.0), far * rng.range(-1.0, 1.0)]);
    let v = |p: P| add(rot(t, p), at);
    host = host.map(v, t, 1.0);
    leg = leg.map(v, t, 1.0);
    // Run the other way, half of the time.
    let mut pair = [host, leg];
    for k in 0..2 {
        if rng.unit() < 0.5 {
            pair[k] = pair[k].back();
            let turned = |e| if e == SpanEnd::Start { SpanEnd::Stop } else { SpanEnd::Start };
            for pair in &mut ends {
                if k == 0 { pair.0 = turned(pair.0) } else { pair.1 = turned(pair.1) }
            }
        }
    }
    Case { pair, ends, label }
}

/// What an answer says: "clear", "meets", or the reading that refused.
pub(super) fn class<T: StoresFoot>(m: &Result<Meetings<T>, MeetRefusal<T>>, ends: &[(SpanEnd, SpanEnd)]) -> String {
    match m {
        Ok(m) => {
            let at = |m: &geom_brep::curve_pair::Meeting<T>| matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y)) if ends.contains(&(x, y)));
            let clear = m.shared.is_none()
                && m.undecided.is_none()
                && m.took_in.is_empty()
                && m.beside.is_empty()
                && m.points.iter().all(at);
            if clear {
                assert_eq!(m.points.len(), ends.len(), "a clear answer names each vertex once");
                "clear".to_owned()
            } else {
                "meets".to_owned()
            }
        }
        Err(r) => {
            let s = format!("{:?}", r.fault);
            let name = s.find("predicate").map_or(&s[..], |i| &s[i..]);
            format!("refused {}", name.chars().take(90).collect::<String>())
        }
    }
}

pub(super) fn build<T: StoresFoot>(c: &Case, f: &dyn Fn(f64) -> T, band: Band) -> Option<InOnePlane<'static, T>> {
    let pt = |[x, y]: P| Point2::new(f(x), f(y));
    let [a, b] = c.pair.map(|s| s.ends().map(pt));
    // One vertex is one point.
    let b = {
        let mut b = b;
        for &(x, y) in &c.ends {
            b[usize::from(y == SpanEnd::Stop)] = a[usize::from(x == SpanEnd::Stop)];
        }
        b
    };
    let (sa, sb) = (c.pair[0].span(f, a)?, c.pair[1].span(f, b)?);
    Some(InOnePlane::in_sketch(sa, sb).sharing(&c.ends, band))
}

fn swapped(c: &Case) -> Case {
    Case {
        pair: [c.pair[1], c.pair[0]],
        ends: c.ends.iter().map(|&(x, y)| (y, x)).collect(),
        label: c.label,
    }
}

fn read<T: StoresFoot>(c: &Case, f: &dyn Fn(f64) -> T, band: Band) -> Option<(String, String, f64, f64)> {
    let pair = build(c, f, band)?;
    let t = Instant::now();
    let base = pair.meet_by_carriers(band);
    let t0 = t.elapsed().as_secs_f64();
    let t = Instant::now();
    let met = pair.meet(band);
    let t1 = t.elapsed().as_secs_f64();
    Some((class(&base, &c.ends), class(&met, &c.ends), t0, t1))
}

fn line(c: &Case, tag: &str, eps: f64, half: f64, old: &str, new: &str) -> String {
    let e: Vec<String> = c.ends.iter().map(|&(x, y)| format!("{}{}", u8::from(x == SpanEnd::Stop), u8::from(y == SpanEnd::Stop))).collect();
    let mut s = String::new();
    let _ = write!(s, "{tag}|{}|{:016x}|{:016x}|{}|{}|{}|{old}|{new}", c.label, eps.to_bits(), half.to_bits(), e.join(","), c.pair[0].text(), c.pair[1].text());
    s
}

#[test]
#[ignore = "a probe"]
fn d2_dump() {
    let eps: f64 = env("D2_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (seed, n): (u64, usize) = (env("D2_SEED", 1), env("D2_N", 20000));
    let boxed: usize = env("D2_BOX", 0);
    let mut out = std::io::BufWriter::new(std::fs::File::create(env("D2_OUT", "/tmp/d2.txt".to_owned())).unwrap());
    let mut rng = Rng::from_seed(seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut slow = (0.0, 0.0, String::new());
    for _ in 0..n {
        let c = draw(&mut rng, eps);
        let half = match boxed {
            0 => 0.0,
            1 => 1e-3 * eps,
            2 => 0.0, // 2 ulp
            3 => rng.log_uniform(1e-3, 1.0) * eps,
            _ => -1.0,
        };
        let f = move |x: f64| -> Interval {
            let h = if boxed == 2 { 2.0 * f64::EPSILON * x.abs() } else { half.max(0.0) };
            Interval::from_bounds(x - h, x + h)
        };
        let got = if boxed == 0 { read::<f64>(&c, &|x| x, band) } else { read::<Interval>(&c, &f, band) };
        let Some((old, new, t0, t1)) = got else {
            *tally.entry(format!("{} unbuilt", c.label)).or_default() += 1;
            continue;
        };
        if t1 - t0 > slow.0 {
            slow = (t1 - t0, t0, line(&c, "S", eps, half, &old, &new));
        }
        let short = |s: &str| if s.starts_with("refused") { "refused".to_owned() } else { s.to_owned() };
        *tally.entry(format!("{} {}>{}", c.label, short(&old), short(&new))).or_default() += 1;
        if short(&old) != short(&new) {
            writeln!(out, "{}", line(&c, "N", eps, half, &old, &new)).unwrap();
        } else if new.starts_with("refused") {
            writeln!(out, "{}", line(&c, "R", eps, half, &old, &new)).unwrap();
        } else if new == "clear" && rng.unit() < 0.05 {
            writeln!(out, "{}", line(&c, "C", eps, half, &old, &new)).unwrap();
        }
        if new != "clear" && old == "clear" {
            println!("LOST {}", line(&c, "L", eps, half, &old, &new));
        }
    }
    println!("eps {eps:e} box {boxed} seed {seed}: {tally:#?}\nslowest by {:.1} ms (carriers {:.1} ms): {}", slow.0 * 1e3, slow.1 * 1e3, slow.2);
}

/// The same answer in the other order, mirrored, each leg run back, turned, moved.
#[test]
#[ignore = "a probe"]
fn d2_symmetry() {
    let eps: f64 = env("D2_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (seed, n): (u64, usize) = (env("D2_SEED", 1), env("D2_N", 20000));
    let mut rng = Rng::from_seed(seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..n {
        let c = draw(&mut rng, eps);
        let Some(first) = read::<f64>(&c, &|x| x, band) else { continue };
        if !first.0.starts_with("refused") {
            continue;
        }
        *tally.entry("refused by the carriers".into()).or_default() += 1;
        let turned = |e| if e == SpanEnd::Start { SpanEnd::Stop } else { SpanEnd::Start };
        let t = rng.range(0.0, TAU);
        let v = [rng.range(-2.0, 2.0), rng.range(-2.0, 2.0)];
        let o = c.pair[0].ends()[0];
        let moved = |s: S| s.map(|p| add(rot(t, sub(p, o)), v), t, 1.0);
        let ways = [
            ("swapped", swapped(&c)),
            ("mirrored", Case { pair: c.pair.map(S::mirrored), ends: c.ends.clone(), label: c.label }),
            ("a back", Case { pair: [c.pair[0].back(), c.pair[1]], ends: c.ends.iter().map(|&(x, y)| (turned(x), y)).collect(), label: c.label }),
            ("b back", Case { pair: [c.pair[0], c.pair[1].back()], ends: c.ends.iter().map(|&(x, y)| (x, turned(y))).collect(), label: c.label }),
            ("moved", Case { pair: c.pair.map(moved), ends: c.ends.clone(), label: c.label }),
        ];
        for (how, other) in ways {
            let Some(got) = read::<f64>(&other, &|x| x, band) else { continue };
            // A change that the carriers' reading makes is not this PR's.
            let same = (got.1 == "clear") == (first.1 == "clear");
            let base_same = got.0.starts_with("refused");
            let key = format!("{how}: {}", if same { "same" } else if base_same { "DIFFERS by the spans" } else { "differs by the carriers" });
            *tally.entry(key.clone()).or_default() += 1;
            if !same && base_same {
                let k = shown.entry(how.to_owned()).or_default();
                *k += 1;
                if *k <= 4 {
                    println!("{how}: {} -> {} {}", first.1, got.1, line(&c, "D", eps, 0.0, &first.0, &first.1));
                }
            }
        }
    }
    println!("eps {eps:e} {tally:#?}");
}

/// The census's door in a known plane and in none: as main has it, as shipped, and with no
/// certificate (`D2_SET` 29); and whether the two edges' ends hold one, box and all.
#[allow(clippy::type_complexity)]
fn census<T: StoresFoot>(c: &Case, f: &dyn Fn(f64) -> T, band: Band) -> Option<([bool; 6], bool, f64)> {
    let pair = build(c, f, band)?;
    let [a, b] = pair.d2_spans(band).ok()?;
    let up = Some(Vec3::unit_z());
    let run = |main: bool, set: u32| {
        geom_brep::D2_MAIN.with(|k| k.set(main));
        geom_brep::D2_SET.with(|k| k.set(set));
        let out = [up, None].map(|p| geom_brep::curve_pair::apart_past_ends(&a, &b, &c.ends, p, band));
        geom_brep::D2_MAIN.with(|k| k.set(false));
        geom_brep::D2_SET.with(|k| k.set(0));
        out
    };
    let ([p, q], [r, s], [t, u]) = (run(true, 0), run(false, 0), run(false, 29));
    // The certificate's own reading: each end within the zero of its stored point.
    let mut worst = 0.0f64;
    for (e, s) in [(0, &a), (1, &b)] {
        let (t0, t1) = s.params();
        for (t, k) in [(t0, 0), (t1, 1)] {
            let [x, y] = c.pair[e].ends()[k];
            let v = if e == 1 && c.ends.iter().any(|&(_, y)| usize::from(y == SpanEnd::Stop) == k) {
                let x = c.ends.iter().find(|&&(_, y)| usize::from(y == SpanEnd::Stop) == k).unwrap().0;
                c.pair[0].ends()[usize::from(x == SpanEnd::Stop)]
            } else { [x, y] };
            let v = geom_core::Point3::new(f(v[0]), f(v[1]), T::zero());
            let off = (s.carrier().eval(t) - v).norm();
            worst = worst.max(off.structure_ends().map_or(f64::INFINITY, |e| e.hi()));
        }
    }
    Some(([p, q, r, s, t, u], worst <= band.zero(), worst / band.zero()))
}

fn say(x: bool) -> &'static str { if x { "clear" } else { "refused" } }

#[test]
#[ignore = "a probe"]
fn d2_census() {
    let eps: f64 = env("D2_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (seed, n): (u64, usize) = (env("D2_SEED", 1), env("D2_N", 20000));
    let boxed: usize = env("D2_BOX", 0);
    let wide: f64 = env("D2_HALF", 1e-3);
    let mut out = std::io::BufWriter::new(std::fs::File::create(env("D2_OUT", "/tmp/d2w.txt".to_owned())).unwrap());
    let mut rng = Rng::from_seed(seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..n {
        let c = draw(&mut rng, eps);
        if c.label == "apart" {
            continue;
        }
        let half = wide * eps;
        let got = if boxed == 0 {
            census::<f64>(&c, &|x| x, band)
        } else {
            census::<Interval>(&c, &|x| Interval::from_bounds(x - half, x + half), band)
        };
        let Some((g, held, _)) = got else { continue };
        let half = if boxed == 0 { 0.0 } else { half };
        for (k, what) in ["in a plane", "no plane"].into_iter().enumerate() {
            let (was, is, bare) = (g[k], g[k + 2], g[k + 4]);
            *tally.entry(format!("{what}, certificates {held}: main {} > now {}, by the carriers {}", say(was), say(is), say(bare))).or_default() += 1;
            let tag = ["Q", "U"][k];
            if was != is { writeln!(out, "{}", line(&c, tag, eps, half, say(was), say(is))).unwrap(); }
            if is != bare { writeln!(out, "{}", line(&c, &format!("{tag}C{}", u8::from(held)), eps, half, say(bare), say(is))).unwrap(); }
        }
    }
    println!("eps {eps:e} box {boxed} {tally:#?}");
}

/// The census's door on lines read back, as they were boxed.
#[test]
#[ignore = "a probe"]
fn d2_census_back() {
    let text = std::fs::read_to_string(env("D2_IN", String::new())).unwrap();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (row, l) in text.lines().enumerate() {
        let (c, eps, half) = parse(l);
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let got = if half == 0.0 { census::<f64>(&c, &|x| x, band) } else { census::<Interval>(&c, &|x| Interval::from_bounds(x - half, x + half), band) };
        let Some((g, held, worst)) = got else { println!("{row}: unbuilt"); continue };
        for (k, what) in ["in a plane", "no plane"].into_iter().enumerate() {
            *tally.entry(format!("{what}, certificates {held}: main {} > now {}, by the carriers {}", say(g[k]), say(g[k + 2]), say(g[k + 4]))).or_default() += 1;
        }
        println!("{row} {}: ends within {worst:.3} zeros, {g:?}", &l[..6]);
    }
    println!("{tally:#?}");
}

fn parse(l: &str) -> (Case, f64, f64) {
    let h = |x: &str| f64::from_bits(u64::from_str_radix(x, 16).unwrap());
    let f: Vec<&str> = l.trim().split('|').collect();
    let s = |t: &str| {
        let w: Vec<&str> = t.split(' ').collect();
        let x: Vec<f64> = w[1..].iter().map(|x| h(x)).collect();
        let (a, b) = ([x[0], x[1]], [x[2], x[3]]);
        match w[0] {
            "L" => S::L { a, b },
            "A" => S::A { a, b, c: [x[4], x[5]], r: x[6], w: x[7] },
            _ => S::E { a, b, c: [x[4], x[5]], phi: x[6], p: x[7], q: x[8], w: x[9] },
        }
    };
    let e = |c: &str| if c == "1" { SpanEnd::Stop } else { SpanEnd::Start };
    let ends = f[4].split(',').filter(|x| !x.is_empty()).map(|x| (e(&x[..1]), e(&x[1..]))).collect();
    (Case { pair: [s(f[5]), s(f[6])], ends, label: "replay" }, h(f[2]), h(f[3]))
}

/// The answers at the other scalars: `Dual<f64>` as `f64`, `Dual<Interval>` and
/// `Sym<Interval>` as `Interval`; and a dual corner's point moves as its vertex does.
#[test]
#[ignore = "a probe"]
fn d2_scalars() {
    let eps: f64 = env("D2_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (seed, n): (u64, usize) = (env("D2_SEED", 1), env("D2_N", 2000));
    let every: usize = env("D2_SYM", 10);
    let mut rng = Rng::from_seed(seed);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    let half = env("D2_HALF", 1e-3) * eps;
    let i = move |x: f64| Interval::from_bounds(x - half, x + half);
    for k in 0..n {
        let c = draw(&mut rng, eps);
        let Some(f) = read::<f64>(&c, &|x| x, band) else { continue };
        let Some(b) = read::<Interval>(&c, &i, band) else { continue };
        let df = read::<Dual<f64>>(&c, &|x| Dual::new(x, 1.0), band);
        let db = read::<Dual<Interval>>(&c, &move |x| Dual::new(i(x), Interval::from_f64(1.0)), band);
        let sym = (k % every == 0).then(|| {
            let budget = SymBudget { max_terms: 512, max_degree: 16 };
            geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                let nth = core::cell::Cell::new(1);
                read::<Sym<Interval>>(&c, &|x| {
                    nth.set(nth.get() + 1);
                    let over = i(x);
                    Sym::param_over(geom_core::ParamSymbol::new(nth.get()), over, x - half, x + half)
                }, band)
            }).0
        }).flatten();
        let short = |s: &str| s.split(' ').next().unwrap().to_owned();
        for (what, one, two) in [("Dual<f64>", Some(&f), df.as_ref()), ("Dual<Interval>", Some(&b), db.as_ref()), ("Sym<Interval>", Some(&b), sym.as_ref())] {
            let (Some(one), Some(two)) = (one, two) else { continue };
            let spans = short(&one.0) != short(&one.1);
            let key = format!("{what}: {} > {}{}", short(&one.1), short(&two.1), if spans { ", new" } else { "" });
            *tally.entry(key).or_default() += 1;
            if short(&one.1) != short(&two.1) {
                shown += 1;
                if shown < 8 {
                    println!("{what}: {} / {} -> {} / {} {}", one.0, one.1, two.0, two.1, line(&c, "D", eps, half, &one.1, &two.1));
                }
            }
        }
        // The tangent of a corner newly answered.
        if short(&f.0) == "refused" && f.1 == "clear" {
            let m = build::<Dual<f64>>(&c, &|x| Dual::new(x, 1.0), band).unwrap().meet(band).unwrap();
            for p in &m.points {
                let ok = p.point.x.deriv == 1.0 && p.point.y.deriv == 1.0;
                *tally.entry(format!("a corner's tangent {ok}")).or_default() += 1;
            }
        }
    }
    println!("eps {eps:e} half {half:e} {tally:#?}");
}

/// The most readings a refused pair costs: long arcs side by side just past the
/// escalation, alone, from one corner, and between two.
#[test]
#[ignore = "a probe"]
fn d2_slow() {
    use std::sync::atomic::Ordering::Relaxed;
    let eps: f64 = env("D2_EPS", 1e-9);
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut rng = Rng::from_seed(env("D2_SEED", 1));
    let mut worst: BTreeMap<&str, (usize, usize, f64, f64, String)> = BTreeMap::new();
    let mut met_cap = 0usize;
    let mut asked = 0usize;
    for _ in 0..env("D2_N", 4000usize) {
        let r = rng.log_uniform(0.1, 100.0);
        let e = 10.0 * eps;
        let gap = e * (1.0 + rng.log_uniform(1e-6, 1.0));
        let w = rng.range(0.5, 6.2);
        let circle = |c: P, r: f64, t: f64, w: f64| {
            let at = |t: f64| [c[0] + r * t.cos(), c[1] + r * t.sin()];
            S::A { a: at(t), b: at(t + w), c, r, w }
        };
        let which = rng.below(4);
        let (label, pair, ends) = match which {
            // Side by side, nearly about one centre.
            0 => {
                let c = [e * rng.range(-0.5, 0.5), e * rng.range(-0.5, 0.5)];
                ("side by side", [circle([0.0; 2], r, 0.0, w), circle(c, r + gap + c[0].hypot(c[1]), rng.range(-0.1, 0.1), w)], vec![])
            }
            1 => {
                let q = rng.log_uniform(0.01, 0.999);
                let el = |p: f64, q: f64, t: f64| {
                    let at = |t: f64| [p * t.cos(), q * t.sin()];
                    S::E { a: at(t), b: at(t + w), c: [0.0; 2], phi: 0.0, p, q, w }
                };
                ("two ellipses", [el(r, r * q, 0.0), el(r + gap * 1.001, r * q + gap * 1.001, 0.05)], vec![])
            }
            // A leg leaves the corner, turns short, and runs back beside its host.
            2 => {
                let lean = rng.log_uniform(1.0, 1e4) * e / r;
                let host = circle([0.0; 2], r, -w, w);
                // About a centre moved so that they part by `gap` and more all along.
                let c = [-lean * r, 0.0];
                let leg = circle(c, r + lean * r, 0.0, -w.min(5.0));
                ("folded back", [host, leg], vec![(SpanEnd::Stop, SpanEnd::Start)])
            }
            _ => {
                // Two arcs on one chord, one a hair more bent.
                let half: f64 = rng.range(0.3, 2.8);
                let chord = 2.0 * r * half.sin();
                let turn = half + rng.log_uniform(3.0, 3e4) * e / r;
                let q = chord / (2.0 * turn.sin());
                let one = circle([0.0, -r * half.cos()], r, PI / 2.0 + half, -2.0 * half);
                let two = circle([0.0, -q * turn.cos()], q, PI / 2.0 - turn, 2.0 * turn);
                ("a lens", [one, two], vec![(SpanEnd::Stop, SpanEnd::Start), (SpanEnd::Start, SpanEnd::Stop)])
            }
        };
        let c = Case { pair, ends, label };
        let [v, s] = &geom_brep::D2_VISITS;
        v.store(0, Relaxed);
        s.store(0, Relaxed);
        let Some((old, new, t0, t1)) = read::<f64>(&c, &|x| x, band) else { continue };
        let (v, s) = (v.load(Relaxed), s.load(Relaxed));
        asked += usize::from(s > 0);
        met_cap += usize::from(v >= 4096 && new != "clear");
        let at = worst.entry(label).or_default();
        if v > at.0 {
            *at = (v, s, t1, t0, format!("{old} > {new} {}", line(&c, "S", eps, 0.0, &old, &new)));
        }
    }
    println!("eps {eps:e}: {asked} asked, {met_cap} at the cap");
    for (k, (v, s, t1, t0, l)) in worst {
        println!("{k}: {v} readings in {s} searches, {:.1} ms and {:.1} ms by the carriers: {l}", t1 * 1e3, t0 * 1e3);
    }
}

/// Reads pairs back (`D2_IN`): what each answers, the readings that it took, and what the
/// carriers had found.
#[test]
#[ignore = "a probe"]
fn d2_pairs() {
    let h = |x: &str| f64::from_bits(u64::from_str_radix(x, 16).unwrap());
    let text = std::fs::read_to_string(env("D2_IN", String::new())).unwrap();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (row, l) in text.lines().enumerate().take(env("D2_N", 60usize)) {
        let f: Vec<&str> = l.trim().split('|').collect();
        let eps = h(f[2]);
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let s = |t: &str| {
            let w: Vec<&str> = t.split(' ').collect();
            let x: Vec<f64> = w[1..].iter().map(|x| h(x)).collect();
            let (a, b) = ([x[0], x[1]], [x[2], x[3]]);
            match w[0] {
                "L" => S::L { a, b },
                "A" => S::A { a, b, c: [x[4], x[5]], r: x[6], w: x[7] },
                _ => S::E { a, b, c: [x[4], x[5]], phi: x[6], p: x[7], q: x[8], w: x[9] },
            }
        };
        let e = |c: &str| if c == "1" { SpanEnd::Stop } else { SpanEnd::Start };
        let ends = f[4].split(',').filter(|x| !x.is_empty()).map(|x| (e(&x[..1]), e(&x[1..]))).collect();
        let c = Case { pair: [s(f[5]), s(f[6])], ends, label: "replay" };
        for v in &geom_brep::D2_VISITS { v.store(0, std::sync::atomic::Ordering::Relaxed); }
        let Some(pair) = build(&c, &|x: f64| x, band) else { println!("{row}: unbuilt"); continue };
        let said = match pair.meet(band) {
            Ok(m) => format!("{} {}", class(&Ok(m.clone()), &c.ends), m.points.len()),
            Err(r) => format!("{:?}; found {:?}; beside {}; unplaced {}; shared {:?}", r.fault, r.found.iter().map(|m| (m.on_a, m.on_b)).collect::<Vec<_>>(), r.beside.len(), r.unplaced, r.shared).chars().take(420).collect(),
        };
        let v: Vec<_> = geom_brep::D2_VISITS.iter().map(|v| v.load(std::sync::atomic::Ordering::Relaxed)).collect();
        println!("{row} {}: visits {v:?}, spans {:?}, {said}", f[1], pair.d2_parted(band));
        *tally.entry(format!("{} {}", f[7], &said[..said.len().min(5)])).or_default() += 1;
    }
    println!("{tally:#?}");
}
