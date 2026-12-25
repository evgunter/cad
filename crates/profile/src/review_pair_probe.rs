//! Review probes of `validate::judge_pair` (never merged).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, warnings)]

use std::collections::BTreeMap;

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Arc2, Band, Decide, Interval, Point2, Tol};
use test_utils::fuzz::Rng;

use crate::Segment;
use crate::seg::{Consistency, Seg, build_seg};
use crate::validate::{ProfileError, judge_pair};

type V = (f64, f64);

#[derive(Clone, Copy, Debug)]
enum Shape {
    Line { a: V, b: V, va: V, vb: V },
    /// centre, radius, start, sweep, the centre's speed, the radius's.
    Arc { c: V, r: f64, t0: f64, sweep: f64, vc: V, vr: f64 },
}

impl Shape {
    fn at(&self, w: f64) -> V {
        match *self {
            Self::Line { a, b, .. } => (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w),
            Self::Arc { c, r, t0, sweep, .. } => {
                let t = t0 + sweep * w;
                (c.0 + r * t.cos(), c.1 + r * t.sin())
            }
        }
    }
    fn heading(&self, w: f64) -> f64 {
        match *self {
            Self::Line { a, b, .. } => (b.1 - a.1).atan2(b.0 - a.0),
            Self::Arc { t0, sweep, .. } => t0 + sweep * w + std::f64::consts::FRAC_PI_2,
        }
    }
    fn seg<T: Decide>(&self, s: T, band: Band) -> Option<Seg<T>> {
        let p = |a: V, v: V| {
            Point2::new(
                T::from_f64(a.0) + T::from_f64(v.0) * s,
                T::from_f64(a.1) + T::from_f64(v.1) * s,
            )
        };
        match *self {
            Self::Line { a, b, va, vb } => {
                build_seg(p(a, va), p(b, vb), Segment::Line, Consistency::ByConstruction, band).ok()
            }
            Self::Arc { c, r, t0, sweep, vc, vr } => {
                let centre = p(c, vc);
                let radius = T::from_f64(r) + T::from_f64(vr) * s;
                let end = |t: f64| {
                    Point2::new(
                        centre.x + radius * T::from_f64(t.cos()),
                        centre.y + radius * T::from_f64(t.sin()),
                    )
                };
                build_seg(
                    end(t0),
                    end(t0 + sweep),
                    Segment::Arc(Arc2 { centre, radius, sweep: T::from_f64(sweep) }),
                    Consistency::ByConstruction,
                    band,
                )
                .ok()
            }
        }
    }
}

const MOVES: [V; 5] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.6, -0.8), (-0.8, -0.6)];

fn sgn(rng: &mut Rng) -> f64 {
    if rng.below(2) == 0 { 1.0 } else { -1.0 }
}

fn sweep(rng: &mut Rng) -> f64 {
    let tau = std::f64::consts::TAU;
    sgn(rng)
        * match rng.below(4) {
            0 => tau - rng.log_uniform(1e-5, 1.0),
            1 => rng.log_uniform(1e-3, 1.0),
            _ => rng.range(0.1, 6.2),
        }
}

/// A shape of about `size`, and one placed at a feature of it, about an
/// edge of the band off.
fn pair(rng: &mut Rng, eps: f64, size: f64, base: V) -> (Shape, Shape) {
    let mv = |rng: &mut Rng| MOVES[rng.below(5)];
    let dir = |rng: &mut Rng| match rng.below(3) {
        0 => std::f64::consts::FRAC_PI_2 * rng.below(4) as f64,
        _ => rng.range(0.0, 6.3),
    };
    let first = if rng.below(2) == 0 {
        let t = dir(rng);
        let l = size * rng.range(0.3, 1.0);
        let v = mv(rng);
        let vb = if rng.below(2) == 0 { v } else { mv(rng) };
        Shape::Line { a: base, b: (base.0 + l * t.cos(), base.1 + l * t.sin()), va: v, vb }
    } else {
        Shape::Arc {
            c: base, r: size * rng.range(0.2, 1.0), t0: dir(rng), sweep: sweep(rng),
            vc: mv(rng), vr: [0.0, 0.0, 1.0][rng.below(3)],
        }
    };
    let w = [0.0, 1.0, 0.5, rng.range(0.0, 1.0), rng.range(-0.2, 1.2)][rng.below(5)];
    let (q, h) = (first.at(w), first.heading(w));
    let off = |rng: &mut Rng| {
        sgn(rng) * eps * [0.0, 0.5, 0.95, 1.05, 3.0, 9.5, 10.5, 40.0, 1e3][rng.below(9)]
    };
    let (o, along) = (off(rng), off(rng));
    let q = (q.0 - h.sin() * o + h.cos() * along, q.1 + h.cos() * o + h.sin() * along);
    let size2 = if rng.below(3) == 0 { size * rng.log_uniform(1e-3, 1.0) } else { size };
    let second = if rng.below(2) == 0 {
        let t = match rng.below(4) {
            0 => h,
            1 => h + sgn(rng) * rng.log_uniform(1e-9, 0.3),
            2 => dir(rng),
            _ => h + std::f64::consts::FRAC_PI_2,
        };
        let l = size2 * rng.range(0.3, 1.0);
        let k = [0.0, 0.0, 1.0, 0.5, rng.range(0.0, 1.0), -0.3][rng.below(6)];
        let a = (q.0 - t.cos() * l * k, q.1 - t.sin() * l * k);
        let v = mv(rng);
        let vb = if rng.below(2) == 0 { v } else { mv(rng) };
        Shape::Line { a, b: (a.0 + l * t.cos(), a.1 + l * t.sin()), va: v, vb }
    } else {
        let sw = sweep(rng);
        let vc = mv(rng);
        let vr = [0.0, 0.0, 1.0][rng.below(3)];
        match (rng.below(4), first) {
            // Concentric or cocircular, or nearly.
            (0, Shape::Arc { c, r, .. }) => Shape::Arc {
                c: (c.0 + off(rng), c.1 + off(rng)),
                r: (r + off(rng)).abs(), t0: dir(rng), sweep: sw, vc, vr,
            },
            (k, _) => {
                // Through or tangent at q.
                let r = size2 * rng.log_uniform(0.1, 3.0);
                let t = if k == 1 { rng.range(0.0, 6.3) } else { h + sgn(rng) * std::f64::consts::FRAC_PI_2 };
                let c = (q.0 - r * t.cos(), q.1 - r * t.sin());
                let at = [0.0, 1.0, 0.5, rng.range(0.0, 1.0), rng.range(-0.2, 1.2)][rng.below(5)];
                Shape::Arc { c, r, t0: t - sw * at, sweep: sw, vc, vr }
            }
        }
    };
    if rng.below(2) == 0 { (first, second) } else { (second, first) }
}

fn class(r: &Result<(), ProfileError>) -> String {
    match r {
        Ok(()) => "Clear".into(),
        Err(ProfileError::NonSimple { kind, .. }) => format!("{kind:?}"),
        Err(ProfileError::TangentialContact { .. }) => "Tangency".into(),
        Err(_) => "Refused".into(),
    }
}

fn read<T: Decide>(
    loops: &[Vec<Seg<T>>],
    (i, j): ((usize, usize), (usize, usize)),
    band: Band,
) -> (String, Recorded, String) {
    let bracket = Bracket::open();
    let got = judge_pair(loops, i, j, band);
    let rec = bracket.finish();
    (class(&got), rec, format!("{got:?}"))
}

fn env(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// A corner chain of 2..4 corners with one parameter, closed.
#[derive(Clone, Copy, Debug)]
struct Corner { at: V, v: V, turn: f64 }

fn chain<T: Decide>(cs: &[Corner], s: T, band: Band) -> Option<Vec<Seg<T>>> {
    let p = |c: &Corner| Point2::new(
        T::from_f64(c.at.0) + T::from_f64(c.v.0) * s,
        T::from_f64(c.at.1) + T::from_f64(c.v.1) * s,
    );
    let n = cs.len();
    (0..n).map(|i| {
        let (a, b, t) = (p(&cs[i]), p(&cs[(i + 1) % n]), cs[i].turn);
        let kind = if t == 0.0 { Segment::Line } else {
            let off = T::from_f64(0.5 / (t / 2.0).tan());
            let (chord, mid) = (b - a, a.mid(b));
            Segment::Arc(Arc2 {
                centre: Point2::new(mid.x - chord.y * off, mid.y + chord.x * off),
                radius: chord.norm() * T::from_f64(0.5 / (t / 2.0).sin().abs()),
                sweep: T::from_f64(t),
            })
        };
        build_seg(a, b, kind, Consistency::ByConstruction, band).ok()
    }).collect()
}

fn compare(
    what: &str,
    over: impl Fn(Interval) -> Option<Vec<Vec<Seg<Interval>>>>,
    at: impl Fn(f64) -> Option<Vec<Vec<Seg<f64>>>>,
    pairs: &[((usize, usize), (usize, usize))],
    half: f64,
    band: Band,
    rng: &mut Rng,
    tally: &mut BTreeMap<String, (usize, String)>,
    show: &dyn Fn() -> String,
) {
    let Some(b) = over(Interval::from_bounds(-half, half)) else { return };
    for &pq in pairs {
        let (said, rec, _) = read(&b, pq, band);
        let mut note = |k: String, d: &dyn Fn() -> String| {
            let e = tally.entry(k).or_insert_with(|| (0, String::new()));
            e.0 += 1;
            if e.0 <= 2 { e.1 += &format!("\n      {} ±{half:e} {pq:?} {}", show(), d()); }
        };
        if !rec.escalations.is_empty() {
            // Final, and yet a smaller box is answered with nothing open?
            if rec.escalations[0].source.terminal_sliver {
                note(format!("{what} final leaf, answered {said}"), &|| String::new());
                for k in 0..8 {
                    let lo = -half + half * k as f64 / 4.0;
                    let Some(sub) = over(Interval::from_bounds(lo, lo + half / 4.0)) else { continue };
                    let (s2, r2, _) = read(&sub, pq, band);
                    if r2.escalations.is_empty() {
                        note(format!("{what} FINAL({said}) BUT A PART ANSWERS {s2}"),
                            &|| format!("part {k}: {:?}", rec.escalations[0]));
                        break;
                    }
                }
            }
            continue;
        }
        note(format!("{what} box {said}"), &|| String::new());
        for k in 0..25 {
            let s = if k <= 8 { half * (k as f64 - 4.0) / 4.0 } else { rng.range(-half, half) };
            let Some(m) = at(s) else { continue };
            let (own, left, full) = read(&m, pq, band);
            if own != said || left.verdicts != rec.verdicts {
                note(format!("{what} MISMATCH box {said} member {own}"), &|| format!("at {s:e}: {full}"));
                break;
            }
        }
    }
}

#[test]
#[ignore = "a review probe"]
fn box_against_members() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(env("PROBE_SECS", 20.0));
    let mut tally = BTreeMap::new();
    let mut n = 0u64;
    while std::time::Instant::now() < until {
        n += 1;
        let short = rng.below(3) == 0;
        let size = if short { eps * rng.log_uniform(11.0, 300.0) } else { rng.log_uniform(1e-3, 3.0) };
        let half = [eps * 0.3, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(if short { 2 } else { 5 })];
        let tag = if short { "short" } else { "long" };
        if rng.below(3) != 0 {
            let (x, y) = pair(&mut rng, eps, size, (0.3, -0.2));
            let mut r2 = Rng::from_seed(rng.next_u64());
            compare(&format!("{tag} apart"),
                |s| Some(vec![vec![x.seg(s, band)?], vec![y.seg(s, band)?]]),
                |s| Some(vec![vec![x.seg(s, band)?], vec![y.seg(s, band)?]]),
                &[((0, 0), (1, 0))], half, band, &mut r2, &mut tally, &|| format!("{x:?} {y:?}"));
        } else {
            let m = 2 + rng.below(3);
            let mut cs: Vec<Corner> = Vec::new();
            for i in 0..m {
                let mut at = (rng.range(-1.0, 1.0) * size, rng.range(-1.0, 1.0) * size);
                if i >= 2 && rng.below(2) == 0 {
                    let (p, q) = (cs[i - 2].at, cs[i - 1].at);
                    let (d, t) = ((q.0 - p.0, q.1 - p.1), rng.range(-1.0, 2.0));
                    let l = d.0.hypot(d.1);
                    let o = sgn(&mut rng) * eps * [0.0, 0.9, 1.1, 5.0, 11.0][rng.below(5)];
                    at = (p.0 + d.0 * t - d.1 / l * o, p.1 + d.1 * t + d.0 / l * o);
                }
                let turn = if m == 2 && i == 0 || rng.below(2) == 0 { sweep(&mut rng) } else { 0.0 };
                cs.push(Corner { at, v: MOVES[rng.below(5)], turn });
            }
            let pairs: Vec<_> = (0..m).flat_map(|i| (i + 1..m).map(move |j| ((0, i), (0, j)))).collect();
            let mut r2 = Rng::from_seed(rng.next_u64());
            compare(&format!("{tag} loop{m}"),
                |s| Some(vec![chain(&cs, s, band)?]), |s| Some(vec![chain(&cs, s, band)?]),
                &pairs, half, band, &mut r2, &mut tally, &|| format!("{cs:?}"));
        }
    }
    println!("draws {n} eps {eps:e}");
    for (k, (c, e)) in &tally {
        let loud = k.contains("MISMATCH") || k.contains("BUT");
        println!("  {k}: {c}{}", if loud { e.as_str() } else { "" });
    }
}

/// Each `f64` pair's answer, one byte, to `PROBE_OUT`; the pairs named in
/// `PROBE_SHOW` (comma separated) printed with their bits.
#[test]
#[ignore = "a review probe"]
fn dump_f64() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let far = env("PROBE_FAR", 1.0);
    let show: Vec<u64> = std::env::var("PROBE_SHOW").unwrap_or_default()
        .split(',').filter_map(|v| v.parse().ok()).collect();
    let mut out = Vec::new();
    for i in 0..env("PROBE_N", 1e6) as u64 {
        let size = rng.log_uniform(1e-2, far.max(1.0));
        let base = (rng.range(-far, far), rng.range(-far, far));
        let (x, y) = if env("PROBE_BIG", 0.0) > 0.0 { big(&mut rng, eps) } else { pair(&mut rng, eps, size, base) };
        let (Some(p), Some(q)) = (x.seg(0.0, band), y.seg(0.0, band)) else { out.push(b'-'); continue };
        let got = judge_pair(&[vec![p], vec![q]], (0, 0), (1, 0), band);
        let c = class(&got);
        out.push(match c.as_str() { "Clear" => b'C', "Crossing" => b'X', "Touch" => b'T',
            "Tangency" => b'G', "Overlap" => b'O', _ => b'R' });
        if show.contains(&i) {
            println!("SHOW {i} {c}");
            for s in [x, y] {
                let g = s.seg(0.0f64, band).unwrap();
                match &g.kind {
                    crate::seg::SegKind::Arc(k) => println!("ARC {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                        g.a.x, g.a.y, g.b.x, g.b.y, k.arc.centre.x, k.arc.centre.y, k.arc.radius, k.arc.sweep),
                    _ => println!("LINE {:?} {:?} {:?} {:?}", g.a.x, g.a.y, g.b.x, g.b.y),
                }
            }
        }
    }
    if let Ok(p) = std::env::var("PROBE_OUT") { std::fs::write(p, out).unwrap(); }
}

/// Two lines a few bands long, nearly on one line, their overlap drawn about
/// an edge of the band: the box may read it along one, a member the other.
#[test]
#[ignore = "a review probe"]
fn two_short_lines_on_one_line() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(env("PROBE_SECS", 20.0));
    let mut tally = BTreeMap::new();
    while std::time::Instant::now() < until {
        let (l1, l2) = (rng.range(10.02, 14.0), rng.range(10.02, 14.0));
        // The overlap, near an edge.
        let e = [1.0, -1.0, 10.0, 10.0][rng.below(4)] * rng.range(0.95, 1.05);
        let y = |rng: &mut Rng| rng.range(-1.0, 1.0) * eps;
        let a = Shape::Line { a: (0.0, 0.0), b: (l1 * eps, 0.0), va: (0.0, 0.0), vb: (0.0, 0.0) };
        let x = (l1 - e) * eps;
        let mut b = Shape::Line { a: (x, y(&mut rng)), b: (x + l2 * eps, y(&mut rng)), va: MOVES[rng.below(5)], vb: MOVES[rng.below(5)] };
        if rng.below(2) == 0 {
            let Shape::Line { a, b: c, va, vb } = b else { unreachable!() };
            b = Shape::Line { a: c, b: a, va: vb, vb: va };
        }
        let half = eps * rng.log_uniform(1e-3, 0.5);
        let (p, q) = if rng.below(2) == 0 { (a, b) } else { (b, a) };
        let mut r2 = Rng::from_seed(rng.next_u64());
        compare("lines",
            |s| Some(vec![vec![p.seg(s, band)?], vec![q.seg(s, band)?]]),
            |s| Some(vec![vec![p.seg(s, band)?], vec![q.seg(s, band)?]]),
            &[((0, 0), (1, 0))], half, band, &mut r2, &mut tally, &|| format!("{p:?} {q:?}"));
    }
    for (k, (c, e)) in &tally {
        let loud = k.contains("MISMATCH") || k.contains("BUT");
        println!("  {k}: {c}{}", if loud { e.as_str() } else { "" });
    }
}

/// Points in the session box, an arc's radius anywhere to `PROBE_BIG`, the
/// second shape meeting the first about an edge of the band past an end.
fn big(rng: &mut Rng, eps: f64) -> (Shape, Shape) {
    let far = env("PROBE_BIG", 1e6);
    let q = (rng.range(-900.0, 900.0), rng.range(-900.0, 900.0));
    let mut arc = |rng: &mut Rng, t: f64, q: V| {
        let r = rng.log_uniform(1.0, far);
        let sw = sgn(rng) * (rng.log_uniform(1e-2, 400.0) / r).min(6.0);
        let k = [0.0, 1.0, 0.5, rng.range(0.0, 1.0)][rng.below(4)];
        Shape::Arc { c: (q.0 - r * t.cos(), q.1 - r * t.sin()), r, t0: t - sw * k, sweep: sw, vc: (0.0, 0.0), vr: 0.0 }
    };
    let t = rng.range(0.0, 6.3);
    let x = arc(rng, t, q);
    let h = x.heading(0.0);
    let (w, o) = (rng.range(0.0, 1.0), sgn(rng) * eps * rng.log_uniform(0.1, 1e4));
    let p = x.at([0.0, 1.0, w][rng.below(3)]);
    let p = (p.0 + o * h.sin(), p.1 - o * h.cos());
    let turn = [0.0, std::f64::consts::PI, rng.log_uniform(1e-8, 1.0), -rng.log_uniform(1e-8, 1.0)][rng.below(4)];
    let y = if rng.below(2) == 0 {
        arc(rng, t + turn, p)
    } else {
        let (d, l, k) = (h + turn, rng.log_uniform(1e-2, 400.0), [0.0, 1.0, 0.5, rng.range(0.0, 1.0)][rng.below(4)]);
        let a = (p.0 - d.cos() * l * k, p.1 - d.sin() * l * k);
        Shape::Line { a, b: (a.0 + l * d.cos(), a.1 + l * d.sin()), va: (0.0, 0.0), vb: (0.0, 0.0) }
    };
    if rng.below(2) == 0 { (x, y) } else { (y, x) }
}

/// A line cutting a small cap off a near-full arc beside its gap: whether
/// either certificate reads the pair clear, by the radius and the centre.
#[test]
#[ignore = "a review probe"]
fn a_cap_beside_the_gap() {
    use crate::seg::{SegKind, arc_clear_of_carrier, segment_clear_of_circle};
    let band = Band::linear(Tol::witness()).unwrap();
    let ke = band.escalate();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let mut seen: BTreeMap<(i32, bool, bool), usize> = BTreeMap::new();
    let mut shown = 0;
    for _ in 0..env("PROBE_N", 2e6) as u64 {
        let r = rng.log_uniform(1e-2, env("PROBE_BIG", 1e7));
        let at = if rng.below(2) == 0 { 1.0 } else { r };
        let c = (rng.range(-at, at), rng.range(-at, at));
        // The gap's half-angle, from where the near-full gate lets go.
        let gap = (8.0 * ke / r).sqrt() * rng.log_uniform(1.0, 30.0);
        let t0 = rng.range(0.0, 6.3);
        let x = Shape::Arc { c, r, t0: t0 + gap, sweep: std::f64::consts::TAU - 2.0 * gap, vc: (0.0, 0.0), vr: 0.0 };
        // The cap: its sagitta, and its middle this far past the arc's start.
        let sag = ke * rng.log_uniform(4.0, 1e3);
        let half = (2.0 * sag / r).sqrt();
        let mid = t0 + gap + half + rng.log_uniform(0.3, 30.0) * ke / (r * half);
        let (n, h) = ((mid.cos(), mid.sin()), r - sag);
        let l = (r * half * 3.0).min(r);
        let f = (c.0 + n.0 * h, c.1 + n.1 * h);
        let y = Shape::Line { a: (f.0 + n.1 * l, f.1 - n.0 * l), b: (f.0 - n.1 * l, f.1 + n.0 * l), va: (0.0, 0.0), vb: (0.0, 0.0) };
        let (Some(a), Some(b)) = (x.seg(0.0f64, band), y.seg(0.0f64, band)) else { continue };
        let SegKind::Arc(g) = &a.kind else { continue };
        let line = b.chord_line();
        let tc = line.height(g.arc.centre);
        let first = arc_clear_of_carrier(&b, &a, g, line.at(tc), band);
        let second = segment_clear_of_circle(&b, g, tc, band);
        *seen.entry((r.log10().floor() as i32, first, second)).or_default() += 1;
        if first && shown < 6 { shown += 1; println!("SHOW cap sag {sag:e} r {r:e}\nARC {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}\nLINE {:?} {:?} {:?} {:?}",
            a.a.x, a.a.y, a.b.x, a.b.y, g.arc.centre.x, g.arc.centre.y, g.arc.radius, g.arc.sweep, b.a.x, b.a.y, b.b.x, b.b.y); }
    }
    println!("(decade of r, arc_clear_of_carrier, segment_clear_of_circle): count");
    for (k, v) in &seen { println!("  {k:?}: {v}"); }
}

/// Validation's time on sketches of many arcs.
#[test]
#[ignore = "a review probe"]
fn time_of_validation() {
    let band = Band::linear(Tol::witness()).unwrap();
    let n = env("PROBE_N", 100.0) as usize;
    let tau = std::f64::consts::TAU;
    // A gear: an arc and a line a tooth, alternately at two radii.
    let gear: Vec<Shape> = (0..n).flat_map(|i| {
        let (d, t) = (tau / n as f64, tau * i as f64 / n as f64);
        let (r, q) = (10.0, 11.0);
        let p = |r: f64, t: f64| (r * t.cos(), r * t.sin());
        let arc = |r: f64, t0: f64| Shape::Arc { c: (0.0, 0.0), r, t0, sweep: d / 2.0, vc: (0.0, 0.0), vr: 0.0 };
        let line = |a: V, b: V| Shape::Line { a, b, va: (0.0, 0.0), vb: (0.0, 0.0) };
        [arc(r, t), line(p(r, t + d / 2.0), p(q, t + d / 2.0)), arc(q, t + d / 2.0), line(p(q, t + d), p(r, t + d))]
    }).collect();
    // Slots, their holes on a grid: two half turns and two lines each.
    let k = (n as f64).sqrt() as usize;
    let holes: Vec<Shape> = (0..k * k).flat_map(|i| {
        let c = ((i % k) as f64, (i / k) as f64);
        let half = |c: V, t0: f64| Shape::Arc { c, r: 0.2, t0, sweep: tau / 2.0, vc: (0.0, 0.0), vr: 0.0 };
        [half((c.0 + 0.2, c.1), -tau / 4.0), half((c.0, c.1), tau / 4.0)]
    }).collect();
    for (what, shapes) in [("gear", gear), ("half-turn holes", holes)] {
        let segs: Vec<Seg<f64>> = shapes.iter().map(|s| s.seg(0.0, band).unwrap()).collect();
        // Each in a loop of its own: every pair is read in full.
        let loops: Vec<Vec<Seg<f64>>> = segs.into_iter().map(|s| vec![s]).collect();
        let mut best = f64::MAX;
        for _ in 0..5 {
            let bracket = Bracket::open();
            let t = std::time::Instant::now();
            for i in 0..loops.len() { for j in i + 1..loops.len() {
                let _ = std::hint::black_box(judge_pair(&loops, (i, 0), (j, 0), band));
            } }
            best = best.min(t.elapsed().as_secs_f64());
            drop(bracket.finish());
        }
        let m = loops.len();
        println!("{what}: {m} segments, {:.1} ms, {:.0} ns a pair", best * 1e3, best * 1e9 / (m * (m - 1) / 2) as f64);
    }
}

/// Whether the refusal's own source is final where the record's escalation,
/// which rests on the screens too, is not.
#[test]
#[ignore = "a review probe"]
fn a_refusal_called_final_in_its_words_and_not_on_the_record() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let (mut n, mut parted, mut shown) = (0, 0, 0);
    for _ in 0..env("PROBE_N", 3e5) as u64 {
        let (x, y) = pair(&mut rng, eps, 1.0, (0.3, -0.2));
        let half = [3.0 * eps, 100.0 * eps, 1e-3][rng.below(3)];
        let s = Interval::from_bounds(-half, half);
        let (Some(a), Some(b)) = (x.seg(s, band), y.seg(s, band)) else { continue };
        let bracket = Bracket::open();
        let got = judge_pair(&[vec![a], vec![b]], (0, 0), (1, 0), band);
        let rec = bracket.finish();
        let Err(ProfileError::Escalated { source, .. }) = &got else { continue };
        n += 1;
        if source.terminal_sliver && !rec.escalations[0].source.terminal_sliver {
            parted += 1;
            if shown < 1 { shown += 1; println!("{x:?}\n{y:?} half {half:e}\nSAYS {}\nRECORD {}", got.as_ref().unwrap_err(), rec.escalations[0].source); }
        }
    }
    println!("{n} refusals, {parted} whose words are of a final reading and whose record is not");
}

/// A whole table profile: an outline whose top is an arc of a far centre,
/// and a hole whose blunt corner pokes through it.
#[test]
#[ignore = "a review probe"]
fn a_hole_through_a_far_centred_arc() {
    use crate::{Profile, ProfileLoop, SketchPlane};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..env("PROBE_N", 4e5) as u64 {
        let r = rng.log_uniform(1e4, env("PROBE_BIG", 3e6));
        let t = rng.range(0.0, 6.3);
        let q = (rng.range(-500.0, 500.0), rng.range(-500.0, 500.0));
        let c = (q.0 - r * t.cos(), q.1 - r * t.sin());
        let w = rng.range(1.0, 100.0) / r;
        // The body inside the circle, or outside it, where every corner of
        // the hole but the one poking through is clear of the circle.
        let side = if env("PROBE_OUTSIDE", 0.0) > 0.0 { -1.0 } else { 1.0 };
        let on = |a: f64, d: f64| Point2::new(c.0 + (r + side * d) * a.cos(), c.1 + (r + side * d) * a.sin());
        let arc = Segment::Arc(Arc2 { centre: Point2::new(c.0, c.1), radius: r, sweep: 2.0 * w });
        let poke = band.escalate() * rng.log_uniform(1.5, 30.0);
        let (hw, drop) = (w * rng.range(0.1, 0.8), rng.log_uniform(1e-4, 1.0));
        let l = |p| (p, Segment::Line);
        let outline = ProfileLoop::from_chain([(on(t - w, 0.0), arc), l(on(t + w, 0.0)), l(on(t + w, -50.0)), l(on(t - w, -50.0))]);
        let hole = ProfileLoop::from_chain([l(on(t, poke)), l(on(t + hw, -drop)), l(on(t, -20.0)), l(on(t - hw, -drop))]);
        let alone = Profile::new(SketchPlane::xy(), vec![outline.clone()]).validate(tol).is_ok();
        let said = match Profile::new(SketchPlane::xy(), vec![outline, hole]).validate(tol) {
            Ok(_) => "VALIDATES".to_string(),
            Err(e) => class(&Err(e)),
        };
        let key = format!("outline alone {alone}: with the hole {said}");
        let n = tally.entry(key).or_default();
        *n += 1;
        if said == "VALIDATES" && *n <= 3 {
            println!("SHOW {i} r {r:?} c {c:?} t {t:?} poke {poke:e} corner {:?} arc end {:?}", on(t, poke), on(t - w, 0.0));
        }
    }
    println!("{tally:#?}");
}

/// Either order of the two segments: the answer and the record alike, at
/// `f64` and over a box, neighbours in a loop included.
#[test]
#[ignore = "a review probe"]
fn either_order_answers_alike() {
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(env("PROBE_SECS", 20.0));
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    fn both<T: Decide>(tag: &str, l: &[Vec<Seg<T>>], (i, j): ((usize, usize), (usize, usize)), band: Band,
        tally: &mut BTreeMap<String, (usize, String)>, show: &dyn Fn() -> String) {
        tell(tag, read(l, (i, j), band), read(l, (j, i), band), tally, show, ((i, j), (j, i)));
    }
    type Two = ((usize, usize), (usize, usize));
    fn tell(tag: &str, (a, ra, _): (String, Recorded, String), (b, rb, _): (String, Recorded, String),
        tally: &mut BTreeMap<String, (usize, String)>, show: &dyn Fn() -> String, at: (Two, Two)) {
        let clean = ra.escalations.is_empty() && rb.escalations.is_empty();
        let one = ra.escalations.is_empty() != rb.escalations.is_empty();
        let key = if clean && ra.verdicts == rb.verdicts { format!("{tag} alike") }
            else if clean { format!("{tag} PARTED {a} / {b}") }
            else if one && (a == "Clear" || b == "Clear") && (a == "Refused" || b == "Refused") { format!("{tag} clear one way, refused the other") }
            else { format!("{tag} open") };
        let e = tally.entry(key).or_default();
        e.0 += 1;
        if e.0 <= 1 { e.1 = format!("\n    {} {at:?}", show()); }
    }
    while std::time::Instant::now() < until {
        let short = rng.below(3) == 0;
        let size = if short { eps * rng.log_uniform(11.0, 300.0) } else { rng.log_uniform(1e-3, 3.0) };
        let half = [eps * 0.3, 3.0 * eps, 1e-6][rng.below(if short { 2 } else { 3 })];
        let s = Interval::from_bounds(-half, half);
        if rng.below(2) == 0 {
            let (x, y) = pair(&mut rng, eps, size, (0.3, -0.2));
            let show = || format!("{x:?} {y:?} ±{half:e}");
            if let (Some(p), Some(q)) = (x.seg(0.0, band), y.seg(0.0, band)) {
                both::<f64>("f64 apart", &[vec![p], vec![q]], ((0, 0), (1, 0)), band, &mut tally, &show);
            }
            if let (Some(p), Some(q)) = (x.seg(s, band), y.seg(s, band)) {
                both("box apart", &[vec![p], vec![q]], ((0, 0), (1, 0)), band, &mut tally, &show);
            }
        } else {
            let m = 2 + rng.below(3);
            let cs: Vec<Corner> = (0..m).map(|i| Corner {
                at: (rng.range(-1.0, 1.0) * size, rng.range(-1.0, 1.0) * size), v: MOVES[rng.below(5)],
                turn: if m == 2 && i == 0 || rng.below(2) == 0 { sweep(&mut rng) } else { 0.0 } }).collect();
            let show = || format!("{cs:?} ±{half:e}");
            for i in 0..m { for j in i + 1..m {
                // `judge_pair` takes a loop's pair in ascending order, so the other
                // order is the loop stored from corner `j` on.
                let mut turned = cs.clone();
                turned.rotate_left(j);
                let (p, q) = (((0, i), (0, j)), ((0, 0), (0, m + i - j)));
                if let (Some(l), Some(r)) = (chain::<f64>(&cs, 0.0, band), chain::<f64>(&turned, 0.0, band)) { tell("f64 loop", read(&[l], p, band), read(&[r], q, band), &mut tally, &show, (p, q)); }
                if let (Some(l), Some(r)) = (chain(&cs, s, band), chain(&turned, s, band)) { tell("box loop", read(&[l], p, band), read(&[r], q, band), &mut tally, &show, (p, q)); }
            } }
        }
    }
    for (k, (c, e)) in &tally { println!("  {k}: {c}{}", if k.contains("PARTED") { e.as_str() } else { "" }); }
}

/// Circles whose centre and radius move by parameters of their own, whole or
/// of two to four arcs, against each other's arcs and against a shape put a
/// few bands about one of their corners; and a line leaving an arc's end so
/// that it meets the arc's circle again a few bands on.
#[test]
#[ignore = "a review probe"]
fn moving_circles_and_corners() {
    use crate::seg::build_loop_seg;
    let band = Band::linear(Tol::witness()).unwrap();
    let eps = band.zero();
    let tau = std::f64::consts::TAU;
    let mut rng = Rng::from_seed(env("PROBE_SEED", 1.0) as u64);
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(env("PROBE_SECS", 20.0));
    let mut tally: BTreeMap<String, (usize, String)> = BTreeMap::new();
    #[derive(Clone, Debug)]
    struct Ring { c: V, vc: V, r: f64, vr: f64, cuts: Vec<f64>, way: f64 }
    /// The ring at `s` (its centre's) and `t` (its radius's).
    fn ring<T: Decide>(g: &Ring, s: T, t: T, band: Band) -> Option<Vec<Seg<T>>> {
        let tau = std::f64::consts::TAU;
        let centre = Point2::new(T::from_f64(g.c.0) + T::from_f64(g.vc.0) * s, T::from_f64(g.c.1) + T::from_f64(g.vc.1) * s);
        let radius = T::from_f64(g.r) + T::from_f64(g.vr) * t;
        let n = g.cuts.len();
        let at = |a: f64| Point2::new(centre.x + radius * T::from_f64(a.cos()), centre.y + radius * T::from_f64(a.sin()));
        let vs: Vec<Point2<T>> = g.cuts.iter().map(|&a| at(a)).collect();
        let arcs: Vec<Segment<T>> = (0..n).map(|i| {
            let next = if i + 1 == n { g.cuts[0] + g.way * tau } else { g.cuts[i + 1] };
            Segment::Arc(Arc2 { centre, radius, sweep: T::from_f64(next - g.cuts[i]) })
        }).collect();
        (0..n).map(|k| build_loop_seg(&vs, &arcs, k, Consistency::ByConstruction, band).ok().map(|c| c.seg)).collect()
    }
    let near = |rng: &mut Rng| sgn(rng) * eps * [0.0, 0.5, 0.95, 1.05, 3.0, 9.5, 10.5, 25.0, 100.0][rng.below(9)];
    while std::time::Instant::now() < until {
        let size = if rng.below(4) == 0 { eps * rng.log_uniform(20.0, 1e4) } else { rng.log_uniform(1e-2, 3.0) };
        let half = |rng: &mut Rng| (size * 0.1).min([0.3 * eps, 3.0 * eps, 100.0 * eps, 1e-6, 1e-3][rng.below(5)]);
        let (hs, ht) = (half(&mut rng), half(&mut rng));
        let n = 1 + rng.below(4);
        let way = sgn(&mut rng);
        let start = if rng.below(2) == 0 { tau / 4.0 * rng.below(4) as f64 } else { rng.range(0.0, tau) };
        let mut cuts = vec![start];
        for k in 1..n {
            cuts.push(start + way * tau * if rng.below(2) == 0 { k as f64 / n as f64 } else { (k as f64 - rng.range(0.05, 0.95)) / (n - 1) as f64 * 0.98 });
        }
        let g = Ring { c: (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)), vc: MOVES[rng.below(5)], r: size, vr: [0.0, 1.0, -1.0][rng.below(3)], cuts, way };
        // The second: a ring again, or a line and an arc from a corner on.
        let a = g.cuts[rng.below(n)];
        let p = (g.c.0 + g.r * a.cos() + near(&mut rng), g.c.1 + g.r * a.sin() + near(&mut rng));
        let what = rng.below(3);
        let other: Shape = match what {
            0 => {
                // From the corner, meeting the circle again `d` on.
                let d = near(&mut rng).abs().max(0.01 * eps) * rng.log_uniform(1.0, 30.0);
                let h = a + sgn(&mut rng) * (tau / 4.0 + d / (2.0 * g.r));
                let l = size * rng.log_uniform(1e-2, 3.0);
                Shape::Line { a: p, b: (p.0 + l * h.cos(), p.1 + l * h.sin()), va: g.vc, vb: g.vc }
            }
            1 => {
                let r = size * rng.log_uniform(0.2, 5.0);
                let h = a + [0.0, tau / 2.0, rng.range(0.0, tau)][rng.below(3)];
                let sw = sweep(&mut rng);
                Shape::Arc { c: (p.0 - r * h.cos(), p.1 - r * h.sin()), r, t0: h, sweep: sw, vc: g.vc, vr: 0.0 }
            }
            _ => Shape::Arc { c: (g.c.0 + near(&mut rng), g.c.1 + near(&mut rng)), r: (g.r + near(&mut rng)).max(eps), t0: a + near(&mut rng) / g.r, sweep: sweep(&mut rng), vc: g.vc, vr: g.vr },
        };
        let build_box = ring(&g, Interval::from_bounds(-hs, hs), Interval::from_bounds(-ht, ht), band);
        let (Some(x), Some(y)) = (build_box, other.seg(Interval::from_bounds(-hs, hs), band)) else { continue };
        let over = [x, vec![y]];
        let members: Vec<(f64, f64, [Vec<Seg<f64>>; 2])> = (0..18).filter_map(|k| {
            let (s, t) = if k < 9 { (hs * ((k % 3) as f64 - 1.0), ht * ((k / 3) as f64 - 1.0)) } else { (rng.range(-hs, hs), rng.range(-ht, ht)) };
            Some((s, t, [ring(&g, s, t, band)?, vec![other.seg(s, band)?]]))
        }).collect();
        let own = (0..n).flat_map(|i| (i + 1..n).map(move |j| ((0, i), (0, j))));
        for pq in own.chain((0..n).map(|i| ((0, i), (1, 0)))) {
            let tag = if pq.1.0 == 0 { format!("a ring's own, {n} arcs") } else { format!("beside, {}", ["a line", "an arc", "a near ring"][what]) };
            let (said, rec, _) = read(&over, pq, band);
            let mut note = |k: String, d: String| { let e = tally.entry(k).or_default(); e.0 += 1; if e.0 <= 2 { e.1 += &d; } };
            if !rec.escalations.is_empty() { note(format!("{tag}: open"), String::new()); continue; }
            note(format!("{tag}: box {said}"), String::new());
            for (s, t, m) in &members {
                let (one, left, full) = read(m, pq, band);
                if one != said || left.verdicts != rec.verdicts {
                    note(format!("MISMATCH {tag}: box {said}, member {one}"), format!("\n    {g:?} {other:?} ±{hs:e} ±{ht:e} {pq:?} at {s:e} {t:e} {full}"));
                    break;
                }
            }
        }
    }
    for (k, (c, e)) in &tally { println!("  {k}: {c}{}", if k.contains("MISMATCH") { e.as_str() } else { "" }); }
}
