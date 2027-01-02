//! Review probes of the subdivision's two changes (not for merge).
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::expect_used,
    clippy::print_stdout,
    missing_docs
)]

use core::f64::consts::{PI, TAU};
use core::sync::atomic::Ordering::Relaxed;

use geom::{Curve3, StoresFoot, Surface};
use geom_brep::ScalarLanes;
use geom_brep::curve_pair::{Hit, InOnePlane, MeetRefusal, Meetings, SketchSpan, Span, SpanEnd};
use geom_brep::half_angle::x3;
use geom_core::k_stats::{self, Bracket, Recorded, x3 as log};
use geom_core::sym::with_session_rules;
use geom_core::{
    Arc2, Band, Ellipse2, Interval, ParamSymbol, Point2, Point3, Real, Size, Sym, SymBudget,
    SymRules, Tol, UnitVec2, Vec3,
};
use geom_core::test_support::RawEnds;
use test_utils::fuzz::Rng;

type Boxed = Sym<Interval>;

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(or)
}
fn rng(salt: u64) -> Rng {
    Rng::from_seed(env("X3_SEED", 1.0) as u64 * 1_000_003 + salt)
}
fn mode(closed: bool, twice: bool) {
    x3::CLOSED.store(closed, Relaxed);
    x3::TWICE.store(twice, Relaxed);
}
fn in_session<R>(run: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), run).0
}

/// Two conics in the plane: centres, semi-axes (the second's equal is a circle), tilts.
#[derive(Clone, Copy, Debug)]
struct Pair {
    /// cx, cy, a, b of the first; then of the second.
    n: [f64; 8],
    tilt: [f64; 2],
    /// Start and sweep of each.
    arc: [(f64, f64); 2],
    /// Half width of each number.
    wide: [f64; 8],
}
fn dir<T: Real>(t: f64) -> UnitVec2<T> {
    let (s, c) = t.sin_cos();
    UnitVec2::normalized(geom_core::Vec2::new(T::from_f64(c), T::from_f64(s)))
}
fn at<T: Real>(n: &[T], tilt: f64, t: f64) -> Point2<T> {
    let (s, c) = t.sin_cos();
    let (ts, tc) = tilt.sin_cos();
    let k = T::from_f64;
    let (u, v) = (n[2] * k(c), n[3] * k(s));
    Point2::new(n[0] + u * k(tc) - v * k(ts), n[1] + u * k(ts) + v * k(tc))
}
fn span<T: StoresFoot>(
    n: &[T],
    circle: bool,
    tilt: f64,
    (t0, sweep): (f64, f64),
) -> Option<SketchSpan<T>> {
    let (a, b) = (at(n, tilt, t0), at(n, tilt, t0 + sweep));
    let centre = Point2::new(n[0], n[1]);
    let sweep = T::from_f64(sweep);
    if circle {
        SketchSpan::arc(
            a,
            b,
            Arc2 {
                centre,
                radius: n[2],
                sweep,
            },
        )
        .ok()
    } else {
        SketchSpan::ellipse(
            a,
            b,
            Ellipse2 {
                centre,
                principal: dir(tilt),
                semi_u: n[2],
                semi_v: n[3],
                sweep,
            },
        )
        .ok()
    }
}
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;
fn meet<T: StoresFoot>(p: &Pair, n: [T; 8], band: Band) -> Option<Met<T>> {
    let circle = p.n[6] == p.n[7];
    let a = span(&n[..4], false, p.tilt[0], p.arc[0])?;
    let b = if circle {
        let n = [n[4], n[5], n[6], n[6]];
        span(&n, true, p.tilt[1], p.arc[1])?
    } else {
        span(&n[4..], false, p.tilt[1], p.arc[1])?
    };
    Some(InOnePlane::in_sketch(a, b).meet(band))
}
fn boxes(p: &Pair) -> [Interval; 8] {
    core::array::from_fn(|i| Interval::from_bounds(p.n[i] - p.wide[i], p.n[i] + p.wide[i]))
}
fn syms(p: &Pair) -> [Boxed; 8] {
    core::array::from_fn(|i| {
        let (lo, hi) = (p.n[i] - p.wide[i], p.n[i] + p.wide[i]);
        if p.wide[i] == 0.0 {
            Boxed::from_f64(p.n[i])
        } else {
            Sym::param_over(
                ParamSymbol::new(i as u64 + 1),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        }
    })
}

/// The member's level along the first, and its crossings by dense sampling and bisection.
fn level(p: &Pair, n: &[f64; 8], t: f64) -> f64 {
    let q = at(&n[..4], p.tilt[0], t);
    let (s, c) = p.tilt[1].sin_cos();
    let (b7, x, y) = (
        if p.n[6] == p.n[7] { n[6] } else { n[7] },
        q.x - n[4],
        q.y - n[5],
    );
    let (u, v) = ((x * c + y * s) / n[6], (y * c - x * s) / b7);
    u * u + v * v - 1.0
}
fn crossings(p: &Pair, n: &[f64; 8]) -> Vec<(f64, f64)> {
    let f = |t| level(p, n, t);
    let (t0, sweep) = p.arc[0];
    let m = 4000;
    let mut out = Vec::new();
    let mut before = (t0, f(t0));
    for i in 1..=m {
        let t = t0 + sweep * f64::from(i) / f64::from(m);
        let here = (t, f(t));
        if before.1 * here.1 < 0.0 {
            let (mut l, mut r) = (before.0, t);
            for _ in 0..80 {
                let c = 0.5 * (l + r);
                if f(c) * before.1 > 0.0 { l = c } else { r = c }
            }
            // On the second's arc?
            let q = at(&n[..4], p.tilt[0], l);
            let (s, c) = p.tilt[1].sin_cos();
            let (x, y) = (q.x - n[4], q.y - n[5]);
            let b7 = if p.n[6] == p.n[7] { n[6] } else { n[7] };
            let on = ((y * c - x * s) / b7).atan2((x * c + y * s) / n[6]);
            let (u0, by) = p.arc[1];
            let gone = ((on - u0) * by.signum()).rem_euclid(TAU);
            if gone > 1e-3
                && gone < by.abs() - 1e-3
                && (l - t0).abs() > 1e-3
                && (l - t0).abs() < sweep.abs() - 1e-3
            {
                let h = 1e-6;
                out.push((l, (f(l + h) - f(l - h)) / (2.0 * h)));
            }
        }
        before = here;
    }
    out
}

fn draw(r: &mut Rng, eps: f64) -> Pair {
    let size = match r.below(6) {
        0 => r.log_uniform(1e-6, 1e-3),
        1 => r.log_uniform(1.0, 200.0),
        _ => r.range(0.3, 2.0),
    };
    let slender = if r.below(3) == 0 {
        r.log_uniform(1e-3, 0.3)
    } else {
        r.range(0.3, 1.0)
    };
    let (a, b) = (size, size * slender);
    let tilt = [r.range(0.0, PI), r.range(0.0, PI)];
    let other = if r.below(4) == 0 {
        size * r.log_uniform(1e-3, 1.0)
    } else {
        size * r.range(0.3, 1.5)
    };
    let circle = r.below(2) == 0;
    let bb = if circle {
        other
    } else {
        other * r.range(0.2, 0.95)
    };
    // The second passes through or beside a point of the first, by a depth from the scale to rounding.
    let t = r.range(0.0, TAU);
    let q = at(&[0.0, 0.0, a, b], tilt[0], t);
    let (ts, tc) = tilt[0].sin_cos();
    let (nx, ny) = (b * t.cos(), a * t.sin());
    let l = nx.hypot(ny);
    let (nx, ny) = ((nx * tc - ny * ts) / l, (nx * ts + ny * tc) / l);
    let touch = r.below(2) == 0;
    let depth = if touch {
        [
            0.0,
            r.log_uniform(1e-3 * eps, 1e3 * eps),
            r.log_uniform(eps, 0.1 * other),
        ][r.below(3)]
            * if r.below(3) == 0 { -1.0 } else { 1.0 }
    } else {
        0.0
    };
    // The second's own point that faces there.
    let out = if r.below(2) == 0 { 1.0 } else { -1.0 };
    let phi = if touch {
        let (s, c) = tilt[1].sin_cos();
        let (u, v) = (-(nx * c + ny * s) * out, -(ny * c - nx * s) * out);
        (bb * v).atan2(other * u)
    } else {
        r.range(0.0, TAU)
    };
    let w = at(&[0.0, 0.0, other, bb], tilt[1], phi);
    let c2 = (q.x - w.x - nx * out * depth, q.y - w.y - ny * out * depth);
    let least = b.min(bb);
    let w = [
        0.0,
        3.0 * eps,
        30.0 * eps,
        1e-6 * size,
        1e-3 * size,
        0.05 * size,
    ][r.below(6)]
    .min(least / 4.0);
    let mut wide = [0.0; 8];
    if r.below(2) == 0 {
        wide[r.below(8)] = w;
    } else {
        for v in &mut wide {
            if r.below(2) == 0 {
                *v = w * r.range(0.1, 1.0);
            }
        }
    }
    if circle {
        wide[7] = wide[6];
    }
    // Spans: about the meeting, ended at it, or with it at the seam of the walk's turn.
    let sweep = r.range(0.5, 5.5) * if r.below(2) == 0 { 1.0 } else { -1.0 };
    let from = match r.below(4) {
        0 => t,
        1 => t + PI - sweep / 2.0,
        2 => t + PI - sweep / 2.0 + r.range(-0.2, 0.2),
        _ => t - sweep * r.range(0.1, 0.9),
    };
    let by = r.range(0.5, 5.5);
    Pair {
        n: [0.0, 0.0, a, b, c2.0, c2.1, other, bb],
        tilt,
        arc: [(from, sweep), (phi - by * r.range(0.1, 0.9), by)],
        wide,
    }
}

/// One reading: its text, its record and every decision of it.
struct Run {
    said: String,
    record: Recorded,
    reads: Vec<log::Read>,
    secs: f64,
}
fn run(said: impl FnOnce() -> String) -> Run {
    log::start();
    let bracket = Bracket::open();
    let t = std::time::Instant::now();
    let said = said();
    let secs = t.elapsed().as_secs_f64();
    Run {
        said,
        record: bracket.finish(),
        reads: log::take(),
        secs,
    }
}
/// A bisection's own.
fn own(r: &log::Read) -> bool {
    let n = format!("{:?}", r.name);
    [
        "BisectedSide",
        "TurnSlope",
        "SignChangeOrder",
        "SignChangeNear",
    ]
    .iter()
    .any(|k| n.contains(k))
}
fn kind<T: Real>(met: &Met<T>) -> String {
    let hit = |h: &Hit<T>| match h {
        Hit::On { .. } => "on".to_string(),
        Hit::End(e) => format!("{e:?}"),
    };
    let list = |v: &[geom_brep::curve_pair::Meeting<T>]| {
        v.iter()
            .map(|m| {
                format!(
                    "{}/{}/{}",
                    hit(&m.on_a),
                    hit(&m.on_b),
                    format!("{:?}", m.kind)
                        .split(['(', '{', ' '])
                        .next()
                        .unwrap()
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    match met {
        Ok(m) => format!("Ok {} open {}", list(&m.points), m.undecided.is_some()),
        Err(e) => {
            let d = format!("{:?}", e.fault);
            format!(
                "Err {} [{}]",
                d.split(['{', '(']).next().unwrap(),
                list(&e.found)
            )
        }
    }
}

#[derive(Default, Debug)]
struct Tally {
    runs: usize,
    ok: usize,
    some: usize,
    moved: usize,
    kinds: usize,
    reads: usize,
    not_one_for_one: usize,
    signs: usize,
    secs: [f64; 2],
}
/// The two ways' readings, decision by decision.
fn compare(
    what: &str,
    old: &(String, Run),
    new: &(String, Run),
    t: &mut Tally,
    top: &mut std::collections::BTreeMap<String, (f64, String)>,
) {
    t.runs += 1;
    t.ok += usize::from(old.0.starts_with("Ok"));
    t.some += usize::from(old.0.contains("on/on"));
    t.secs[0] += old.1.secs;
    t.secs[1] += new.1.secs;
    if old.1.said != new.1.said {
        t.moved += 1;
    }
    if old.0 != new.0
        || old.1.record.verdicts != new.1.record.verdicts
        || old.1.record.escalations.len() != new.1.record.escalations.len()
    {
        t.kinds += 1;
        println!("KIND {what}\n   old {}\n   new {}", old.0, new.0);
    }
    let (a, b): (Vec<_>, Vec<_>) = (
        old.1.reads.iter().filter(|r| !own(r)).collect(),
        new.1.reads.iter().filter(|r| !own(r)).collect(),
    );
    t.reads += a.len();
    if a.len() != b.len() || a.iter().zip(&b).any(|(a, b)| a.name != b.name) {
        t.not_one_for_one += 1;
        println!("SEQ {what}: {} against {} decisions", a.len(), b.len());
    }
    for (a, b) in a.iter().zip(&b) {
        if a.name != b.name {
            break;
        }
        if a.sign != b.sign {
            t.signs += 1;
            println!(
                "SIGN {:?} {:?} {:?} -> {:?} {:?}: {what}",
                a.name, a.ends, a.sign, b.ends, b.sign
            );
        }
        let by = (a.ends.0 - b.ends.0).abs().max((a.ends.1 - b.ends.1).abs());
        if by > 0.0 {
            let e = top
                .entry(format!("{:?}", a.name))
                .or_insert((0.0, String::new()));
            if by > e.0 {
                *e = (by, format!("{:?} -> {:?}", a.ends, b.ends));
            }
        }
    }
}

fn eps() -> f64 {
    env("X3_EPS", 1e-9)
}
fn band() -> Band {
    Band::new(eps(), 10.0 * eps()).unwrap()
}

/// Claims 1, 3 and 4 over pairs of conics in one plane.
#[test]
fn pairs_both_ways() {
    let draws = env("X3_DRAWS", 300.0) as usize;
    let sym = env("X3_SYM", 0.0) > 0.0;
    let mut r = rng(7);
    let mut t = Tally::default();
    let mut once = Tally::default();
    let mut top = std::collections::BTreeMap::new();
    let mut nothing = std::collections::BTreeMap::new();
    let only = env("X3_ONLY", -1.0);
    let (mut asked, mut inside, mut lost, mut apart) =
        ([0usize; 2], [0usize; 2], [0usize; 2], [0usize; 2]);
    let mut worst = [0.0_f64; 2];
    for k in 0..draws {
        let p = draw(&mut r, eps());
        if only >= 0.0 && k != only as usize {
            continue;
        }
        let what = format!("#{k} {p:?}");
        let mut runs = Vec::new();
        for (closed, twice) in [(true, true), (true, false), (false, false)] {
            mode(closed, twice);
            let mut class = String::new();
            // A meeting inside both: its parameter on the first and how far a member's lies.
            let mut places: Vec<(f64, f64, String)> = Vec::new();
            let mut answered = false;
            let got = run(|| {
                let mut text = |met: Option<Met<Interval>>| {
                    let Some(met) = met else {
                        class = "none".into();
                        return String::new();
                    };
                    class = kind(&met);
                    if let Ok(m) = &met {
                        answered = m.undecided.is_none();
                        for m in &m.points {
                            if let Hit::On { t, members, .. } = &m.on_a {
                                places.push((
                                    t.lo(),
                                    t.hi(),
                                    format!("{members:?} {:?}", m.kind)
                                        .chars()
                                        .take(60)
                                        .collect(),
                                ));
                            } else {
                                places.push((f64::NEG_INFINITY, f64::INFINITY, "end".into()));
                            }
                        }
                        if m.shares_a_run() {
                            answered = false;
                        }
                    }
                    format!("{met:?}")
                };
                if sym {
                    in_session(|| {
                        let met = meet(&p, syms(&p), band());
                        // Its numbers, as the interval lane holds them.
                        let Some(met) = met else {
                            class = "none".into();
                            return String::new();
                        };
                        class = kind(&met);
                        if let Ok(m) = &met {
                            answered = m.undecided.is_none() && !m.shares_a_run();
                            for m in &m.points {
                                if let Hit::On { t, members, .. } = &m.on_a {
                                    let e = geom_core::Bounds::ends(*t);
                                    let (lo, hi) =
                                        e.map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi()));
                                    places.push((
                                        lo,
                                        hi,
                                        format!("{members:?} {:?}", m.kind)
                                            .chars()
                                            .take(60)
                                            .collect(),
                                    ));
                                } else {
                                    places.push((f64::NEG_INFINITY, f64::INFINITY, "end".into()));
                                }
                            }
                        }
                        // No node's number in the text: two sessions name them apart.
                        format!("{class} {places:?}")
                    })
                } else {
                    text(meet(&p, boxes(&p), band()))
                }
            });
            if answered && closed == twice {
                let way = usize::from(!closed);
                let mut m = rng(k as u64);
                for c in 0..12 {
                    let n: [f64; 8] = core::array::from_fn(|i| {
                        p.n[i]
                            + p.wide[i]
                                * match c {
                                    0 => 0.0,
                                    1 => 1.0,
                                    2 => -1.0,
                                    c if c < 7 => {
                                        if m.below(2) == 0 {
                                            1.0
                                        } else {
                                            -1.0
                                        }
                                    }
                                    _ => m.range(-1.0, 1.0),
                                }
                    });
                    for (at, _) in crossings(&p, &n) {
                        asked[way] += 1;
                        let on = (at - p.arc[0].0) * p.arc[0].1.signum();
                        if places.is_empty() {
                            apart[way] += 1;
                            println!("APART closed {closed}: a member crosses at {on}: {what}");
                            continue;
                        }
                        let off = places
                            .iter()
                            .map(|q| (q.0 - on).max(on - q.1).max(0.0))
                            .fold(f64::INFINITY, f64::min);
                        if off == 0.0 {
                            inside[way] += 1
                        } else {
                            // Everything between lies within the zero of the second?
                            let q = places
                                .iter()
                                .min_by(|a, b| (a.0 - on).abs().total_cmp(&(b.0 - on).abs()))
                                .unwrap();
                            let ground = off_second(&p, &n, at_xy(&p, &n, q.0));
                            if ground > 1.01 * eps() {
                                lost[way] += 1;
                                println!(
                                    "LOST closed {closed}: member at {on}, place {q:?}, {ground:e} off the second: {what}"
                                );
                            }
                            worst[way] = worst[way].max(off);
                        }
                    }
                }
            }
            runs.push((class, got));
        }
        if runs[0].0 == "none" {
            continue;
        }
        // One walk against two: everything the same.
        if runs[0].1.said != runs[1].1.said || runs[0].1.record != runs[1].1.record {
            println!(
                "WALK {what}\n   twice {}\n   once  {}\n   said {} | {}",
                runs[0].0,
                runs[1].0,
                runs[0].1.said.chars().take(160).collect::<String>(),
                runs[1].1.said.chars().take(160).collect::<String>(),
            );
            once.kinds += 1;
        }
        once.secs[0] += runs[0].1.secs;
        once.secs[1] += runs[1].1.secs;
        once.runs += 1;
        let _ = &mut nothing;
        let _: &std::collections::BTreeMap<String, String> = &nothing;
        let (two, three) = runs.split_at(2);
        compare(&what, &two[1], &three[0], &mut t, &mut top);
    }
    println!("walk {once:?}\nnear {t:?}");
    println!(
        "member crossings asked {asked:?} (closed, near), enclosed {inside:?}, farthest outside {worst:?}, lost {lost:?}, apart {apart:?}"
    );
    for (name, (by, ends)) in top {
        println!("  {name}: {by:e} on {ends}");
    }
}
fn at_xy(p: &Pair, n: &[f64; 8], on: f64) -> (f64, f64) {
    let t = p.arc[0].0 + on * p.arc[0].1.signum();
    let q = at(&n[..4], p.tilt[0], t);
    (q.x - n[4], q.y - n[5])
}

/// How far a point is off the second conic: by Newton's foot from a dense start.
fn off_second(p: &Pair, n: &[f64; 8], (x, y): (f64, f64)) -> f64 {
    let (s, c) = p.tilt[1].sin_cos();
    let b = if p.n[6] == p.n[7] { n[6] } else { n[7] };
    let (u, v) = (x * c + y * s, y * c - x * s);
    let d = |t: f64| (n[6] * t.cos() - u).hypot(b * t.sin() - v);
    let m = 20000;
    let best = (0..m)
        .map(|i| TAU * f64::from(i) / f64::from(m))
        .min_by(|a, b| d(*a).total_cmp(&d(*b)))
        .unwrap();
    let (mut l, mut r) = (best - TAU / f64::from(m), best + TAU / f64::from(m));
    for _ in 0..100 {
        let (a, b) = (l + (r - l) / 3.0, r - (r - l) / 3.0);
        if d(a) < d(b) { r = b } else { l = a }
    }
    d(0.5 * (l + r))
}

/// A conic beside a face: centre, semi-axes, the face's own size and its small one.
#[derive(Clone, Copy, Debug)]
struct Beside {
    n: [f64; 7],
    axis: Vec3<f64>,
    u: Vec3<f64>,
    face: usize,
    span: (f64, f64),
    wide: [f64; 7],
}
fn up<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn beside<T: StoresFoot + ScalarLanes>(p: &Beside, n: [T; 7]) -> (Curve3<T>, Surface<T>) {
    let c = Point3::new(n[0], n[1], n[2]);
    let curve = if p.n[3] == p.n[4] {
        Curve3::circle(c, up(p.axis), Size::fixture(n[3]), up(p.u))
    } else {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, up(p.axis), up(p.u)),
            Size::fixture(n[3]),
            Size::fixture(n[4]),
        ))
    };
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let tol = Tol::witness();
    let face = match p.face {
        0 => Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(n[5], tol),
        },
        1 => Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(n[5], tol),
        },
        _ => Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(n[5], n[6], tol),
        },
    };
    (curve, face)
}
fn draw_beside(r: &mut Rng, eps: f64) -> Beside {
    let mut unit = || loop {
        let v = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    };
    let (axis, u, way) = (unit(), unit(), unit());
    let face = r.below(3);
    let big = if r.below(4) == 0 {
        r.log_uniform(1e-2, 1e2)
    } else {
        r.range(0.5, 2.0)
    };
    let small = big * r.range(0.1, 0.8);
    // A point of the face, and the conic through it or beside it.
    let t = r.range(0.0, TAU);
    let on = match face {
        0 => way * big,
        1 => Vec3::new(big * t.cos(), big * t.sin(), r.range(-1.0, 1.0)),
        _ => {
            let v = r.range(0.0, TAU);
            let rho = big + small * v.cos();
            Vec3::new(rho * t.cos(), rho * t.sin(), small * v.sin())
        }
    };
    let a = big * r.range(0.1, 1.5);
    let b = if r.below(2) == 0 {
        a
    } else {
        a * r.range(0.1, 0.95)
    };
    let th = r.range(0.0, TAU);
    let e = geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), axis, u),
        Size::fixture(a),
        Size::fixture(b),
    );
    let q = Curve3::Ellipse(e).eval(th) - Point3::origin();
    let c = on - q;
    let w = [0.0, 0.3 * eps, 3.0 * eps, 1e-6, 1e-3, 1e-2][r.below(6)].min(b.min(small) / 4.0);
    let mut wide = [0.0; 7];
    if r.below(2) == 0 {
        wide[r.below(7)] = w
    } else {
        for v in &mut wide {
            if r.below(2) == 0 {
                *v = w * r.range(0.1, 1.0)
            }
        }
    }
    if a == b {
        wide[4] = wide[3]
    }
    let span = if r.below(3) == 0 {
        (th, th + r.range(0.3, 6.0))
    } else {
        let s = r.range(0.3, 6.0);
        let f = th - s * r.range(0.1, 0.9);
        (f, f + s)
    };
    Beside {
        n: [c.x, c.y, c.z, a, b, big, small],
        axis,
        u,
        face,
        span,
        wide,
    }
}
fn cross_run<T: StoresFoot + ScalarLanes>(p: &Beside, n: [T; 7], text: bool) -> (String, Run) {
    let mut class = String::new();
    let got = run(|| {
        let (curve, face) = beside(p, n);
        let span = Span::new(&curve, (T::from_f64(p.span.0), T::from_f64(p.span.1)));
        let met = geom_brep::curve_face::cross(&span, &face, band());
        class = match &met {
            Ok(m) => format!("Ok {} ", m.meetings.len()),
            Err(e) => format!(
                "Err {} windows, {} found: {:?}",
                e.windows.len(),
                e.found.len(),
                format!("{:?}", e.leading().why)
                    .split(['{', '('])
                    .next()
                    .unwrap()
            ),
        };
        if text {
            format!("{met:?}")
        } else {
            class.clone()
        }
    });
    (class, got)
}
/// What a reading decided, without its numbers: each meeting's standing on the span.
fn shape<T: StoresFoot + ScalarLanes>(p: &Beside, n: [T; 7]) -> Option<Vec<String>> {
    let (curve, face) = beside(p, n);
    let span = Span::new(&curve, (T::from_f64(p.span.0), T::from_f64(p.span.1)));
    let met = geom_brep::curve_face::cross(&span, &face, band()).ok()?;
    let word = |s: String| s.split(['{', '(']).next().unwrap().trim().to_string();
    let end = |m: &geom_brep::curve_face::Meeting<T>| match m.on_span.end() {
        Some(at) => format!("{}:{at:?}", word(format!("{:?}", m.on_span))),
        None => word(format!("{:?}", m.on_span)),
    };
    Some(met.meetings.iter().map(end).collect())
}
/// Claim 1 where a conic meets a face: an answer over a box is each member's.
#[test]
fn faces_answer_for_their_members() {
    let draws = env("X3_DRAWS", 300.0) as usize;
    let (mut r, mut own) = (rng(77), rng(501));
    let (mut answered, mut asked, mut members, mut refused) = ([0; 2], 0, 0, 0);
    let mut false_at = [0; 2];
    for k in 0..draws {
        let p = draw_beside(&mut r, eps());
        let boxed = || core::array::from_fn(|i| {
            Interval::from_bounds(p.n[i] - p.wide[i], p.n[i] + p.wide[i])
        });
        let got = [true, false].map(|closed| {
            mode(closed, true);
            shape(&p, boxed())
        });
        if got.iter().all(Option::is_none) {
            continue;
        }
        asked += 1;
        if got[0] != got[1] {
            println!("SHAPE #{k} {:?} -> {:?}", got[0], got[1]);
        }
        mode(true, true);
        for _ in 0..12 {
            let n = core::array::from_fn(|i| {
                let s = [-1.0, 1.0, own.range(-1.0, 1.0)][own.below(3) as usize];
                p.n[i] + s * p.wide[i]
            });
            members += 1;
            let Some(one) = shape(&p, n) else {
                refused += 1;
                continue;
            };
            for (i, g) in got.iter().enumerate() {
                if g.as_ref().is_some_and(|g| *g != one) {
                    false_at[i] += 1;
                    println!("FALSE{i} #{k} {g:?} at {n:?} {one:?} {p:?}");
                }
            }
        }
        for (i, g) in got.iter().enumerate() {
            answered[i] += usize::from(g.is_some());
        }
    }
    println!("members {asked} boxes, answered {answered:?} (closed, near), {members} members, {refused} refused, false {false_at:?}");
}
/// Claim 3 where a conic meets a face: the walks that `placed_between` serves there.
#[test]
fn faces_both_ways() {
    let draws = env("X3_DRAWS", 300.0) as usize;
    let sym = env("X3_SYM", 0.0) > 0.0;
    let only = env("X3_ONLY", -1.0);
    let mut r = rng(77);
    let (mut t, mut top) = (Tally::default(), std::collections::BTreeMap::new());
    for k in 0..draws {
        let p = draw_beside(&mut r, eps());
        if only >= 0.0 && k != only as usize {
            continue;
        }
        let mut way = |closed| {
            mode(closed, true);
            if sym {
                in_session(|| {
                    cross_run(
                        &p,
                        core::array::from_fn(|i| {
                            let (lo, hi) = (p.n[i] - p.wide[i], p.n[i] + p.wide[i]);
                            if p.wide[i] == 0.0 {
                                return Boxed::from_f64(p.n[i]);
                            }
                            Sym::param_over(
                                ParamSymbol::new(i as u64 + 1),
                                Interval::from_bounds(lo, hi),
                                lo,
                                hi,
                            )
                        }),
                        false,
                    )
                })
            } else {
                cross_run(
                    &p,
                    core::array::from_fn(|i| {
                        Interval::from_bounds(p.n[i] - p.wide[i], p.n[i] + p.wide[i])
                    }),
                    true,
                )
            }
        };
        let (old, new) = (way(true), way(false));
        compare(&format!("#{k} {p:?}"), &old, &new, &mut t, &mut top);
    }
    println!("faces {t:?}");
    for (name, (by, ends)) in top {
        println!("  {name}: {by:e} on {ends}");
    }
}
/// Claim 6: nothing moves at a scalar whose every sign is decided.
#[test]
fn points_do_not_move() {
    use geom_core::Dual;
    let draws = env("X3_DRAWS", 300.0) as usize;
    let mut r = rng(99);
    let (mut same, mut asked, mut walked) = (0, 0, 0);
    for k in 0..draws {
        let (p, q) = (draw(&mut r, eps()), draw_beside(&mut r, eps()));
        let mut all = Vec::new();
        for (closed, twice) in [(true, true), (false, false)] {
            mode(closed, twice);
            let a = run(|| format!("{:?}", meet(&p, p.n, band())));
            let b = run(|| format!("{:?}", meet(&p, p.n.map(|v| Dual::new(v, 0.5)), band())));
            let (_, c) = cross_run(&q, q.n, true);
            let (_, d) = cross_run(&q, q.n.map(|v| Dual::new(v, 0.5)), true);
            all.push([a, b, c, d]);
        }
        let near = |r: &Run| {
            r.reads
                .iter()
                .filter(|r| format!("{:?}", r.name).contains("SignChangeNear"))
                .count()
        };
        for (i, (a, b)) in all[0].iter().zip(&all[1]).enumerate() {
            asked += near(b);
            walked += usize::from(b.reads.iter().any(own));
            // The one walk may leave out decisions; the answer and the record may not move.
            if a.said == b.said && a.record == b.record {
                same += 1
            } else {
                println!(
                    "MOVED #{k}.{i} {p:?} {q:?}\n  {}\n  {}",
                    &a.said[..a.said.len().min(600)],
                    &b.said[..b.said.len().min(600)]
                )
            }
        }
    }
    println!(
        "points: {same} of {} the same, {walked} bisected, near asked {asked}",
        4 * draws
    );
}

/// Claim 4: a turn with a piece refused on the arc, and past it a stretch where the jet says
/// nothing, so that the walk read to its end spends its pieces.
#[test]
fn a_walk_read_past_a_refusal_on_the_arc_spends_its_pieces() {
    use geom_brep::half_angle::{
        Fourth, Local, LocalJet, SubdivisionFrame, Terms, certified_subdivision_touching,
    };
    use geom_core::Rounded;
    let (eps, a) = (1e-9, 0.3);
    let mut said = Vec::new();
    for twice in [true, false] {
        mode(true, twice);
        let asked = core::cell::Cell::new(0usize);
        let jet = |t: f64| {
            asked.set(asked.get() + 1);
            let (s, c) = (t - a).sin_cos();
            let mut terms = [1.0 - c, s, c, -s].map(Rounded::exact);
            terms[0].error = if t > 2.0 { 10.0 } else { 2e-8 };
            terms[1].error = if t > 2.0 { 10.0 } else { 0.0 };
            terms
        };
        let got = run(|| {
            let found = certified_subdivision_touching(
                Terms::Local(Local {
                    at: LocalJet::Charged(&jet),
                    fourth: Fourth::Everywhere {
                        bound: 1.0,
                        per_metre: None,
                    },
                    degree: 1,
                }),
                &|t: f64| 1.0 - (t - a).cos(),
                &SubdivisionFrame {
                    t0: -0.5,
                    t1: 0.5,
                    speed_hi: 1.0,
                    f_per_metre: 1.0,
                    f_per_metre_hi: 1.0,
                    residual_reach: None,
                },
                &geom_brep::rows::COPLANAR,
                &geom_brep::rows::COPLANAR_TOUCH,
                Band::new(eps, 10.0 * eps).unwrap(),
            );
            format!("{:?}", found.map(|t| (t.whole, t.touches.len())))
        });
        println!(
            "twice {twice}: {} on {} jets, {} escalations",
            got.said,
            asked.get(),
            got.record.escalations.len()
        );
        said.push((got.said, got.record));
    }
    println!("the same: {}", said[0] == said[1]);
}

/// A function with one sign change on a stretch, and its members' root.
#[derive(Clone, Copy, Debug)]
struct Change {
    /// What it is: a steep slope, a near double root, a flat cubic, a level's sine.
    kind: usize,
    root: f64,
    gap: f64,
    scale: f64,
    ends: (f64, f64),
    wide: f64,
}
fn change<T: Real>(c: &Change, by: T, t: T) -> T {
    let k = T::from_f64;
    let x = t - (k(c.root) + by);
    let s = k(c.scale);
    match c.kind {
        0 => s * x,
        1 => s * x * (x + k(c.gap)),
        2 => s * (x * x * x + k(c.gap * c.gap) * x),
        _ => s * x.sin(),
    }
}
/// Claims 2 and 7: each bracket against the closed one, and each member's root in both.
#[test]
fn brackets_hold_the_closed_ones() {
    let draws = env("X3_DRAWS", 4000.0) as usize;
    let mut r = rng(5);
    for share in [0.0, 1.0 / 16.0, 0.25, 0.5, 1.0 / 1024.0] {
        x3::SHARE.store(f64::to_bits(share), Relaxed);
        let share = if share == 0.0 { 1.0 / 64.0 } else { share };
        for sym in [false, true] {
            let (mut n, mut open, mut bad, mut worst) = (0, 0, 0, 0.0_f64);
            let mut asked = [0usize; 2];
            let (mut placed, mut hulls, mut decided) = ([0; 2], 0, 0);
            let (mut flips, mut lost) = (0, 0);
            for _ in 0..if sym { draws / 10 } else { draws } {
                let kind = r.below(4);
                let size = r.log_uniform(1e-7, 1.0);
                let root = [0.0, r.range(-4.0, 4.0), r.range(-size, size), TAU][r.below(4)];
                let gap = size * r.log_uniform(1e-8, 1.0);
                let wide = [0.0, 1e-17, size * r.log_uniform(1e-12, 0.02)][r.below(3)];
                // The left end is past the near double's other root and its turn.
                let left = match kind {
                    1 => (gap * 0.499).min(size),
                    _ => size,
                };
                let short = [1.0, 1e-3][r.below(2)];
                let mut ends = (
                    root - left * r.range(0.1, 1.0) * short,
                    root + size * r.range(0.1, 1.0),
                );
                if r.below(2) == 0 {
                    ends = (
                        root - left * r.range(0.1, 1.0),
                        root + size * r.range(0.1, 1.0) * short,
                    )
                }
                let c = Change {
                    kind,
                    root,
                    gap,
                    scale: r.log_uniform(1e-3, 1e3),
                    ends,
                    wide,
                };
                if c.ends.0 + 2.0 * wide >= root || c.ends.1 - 2.0 * wide <= root {
                    continue;
                }
                let members: Vec<f64> = (0..=8)
                    .map(|i| root + wide * (f64::from(i) / 4.0 - 1.0))
                    .collect();
                let band = band();
                let mut of = [(0.0, 0.0); 2];
                let mut place = [(0.0, 0.0); 2];
                let mut told = [false; 2];
                let mut skip = false;
                for (i, closed) in [true, false].into_iter().enumerate() {
                    mode(closed, false);
                    if sym {
                        in_session(|| {
                            let by = if wide == 0.0 {
                                Boxed::zero()
                            } else {
                                Sym::param_over(
                                    ParamSymbol::new(1),
                                    Interval::from_bounds(-wide, wide),
                                    -wide,
                                    wide,
                                )
                            };
                            let f = |t: Boxed| change(&c, by, t);
                            let k = Boxed::from_f64;
                            let ends = |t: Boxed| {
                                geom_core::Bounds::ends(t)
                                    .map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi()))
                            };
                            if geom_core::k_stats::param_order(
                                geom_brep::EdgePairPose::CoplanarSubSide,
                                Boxed::zero(),
                                f(k(c.ends.0)),
                            ) != Ok(geom_core::Sign::Positive)
                            {
                                skip = true;
                                return;
                            }
                            log::start();
                            let (a, b) = x3::bracket(&f, (k(c.ends.0), k(c.ends.1)));
                            asked[i] += log::take()
                                .iter()
                                .filter(|r| format!("{:?}", r.name).contains("BisectedSide"))
                                .count();
                            of[i] = (ends(a).0, ends(b).1);
                            if let Ok((root, _)) = x3::placed(
                                &f,
                                (k(c.ends.0), geom_core::Sign::Negative, k(c.ends.1)),
                                k(c.root),
                                band,
                            ) {
                                placed[i] += 1;
                                told[i] = true;
                                place[i] = ends(root);
                            }
                        });
                    } else {
                        let by = Interval::from_bounds(-wide, wide);
                        let f = |t: Interval| change(&c, by, t);
                        let k = Interval::from_f64;
                        if f(k(c.ends.0)).hi() >= 0.0 {
                            skip = true
                        }
                        if skip {
                            break;
                        }
                        log::start();
                        let (a, b) = x3::bracket(&f, (k(c.ends.0), k(c.ends.1)));
                        asked[i] += log::take()
                            .iter()
                            .filter(|r| format!("{:?}", r.name).contains("BisectedSide"))
                            .count();
                        of[i] = (a.lo(), b.hi());
                        if let Ok((root, _)) = x3::placed(
                            &f,
                            (k(c.ends.0), geom_core::Sign::Negative, k(c.ends.1)),
                            k(c.root),
                            band,
                        ) {
                            placed[i] += 1;
                            told[i] = true;
                            place[i] = (root.lo(), root.hi());
                        }
                    }
                    if skip {
                        break;
                    }
                }
                if skip {
                    continue;
                }
                n += 1;
                let ([old, new], w) = (of, of[0].1 - of[0].0);
                let ulps = 4.0 * f64::EPSILON * (old.0.abs().max(old.1.abs()));
                if new != old {
                    open += 1
                }
                let ratio = (new.1 - new.0) / w;
                if w > 1e3 * ulps {
                    worst = worst.max(ratio)
                }
                let holds = new.0 <= old.0 && old.1 <= new.1;
                // The member's roots are at `root + wide·k` to a rounding.
                let roots = members
                    .iter()
                    .all(|m| new.0 <= m + ulps && m - ulps <= new.1);
                if !holds || !roots || (w > 1e3 * ulps && ratio > 1.0 + 1.1 * share / (1.0 - share))
                {
                    bad += 1;
                    println!(
                        "BAD sym {sym} {c:?}: {old:?} {new:?} holds {holds} roots {roots} ratio {ratio}"
                    );
                }
                if told[0] != told[1] {
                    flips += 1;
                    if told[1] {
                        println!("PLACED only near {c:?}")
                    }
                }
                if told[1] && w > 1e3 * ulps {
                    if place[1] == new {
                        hulls += 1
                    } else {
                        decided += 1;
                        println!("DECIDED {c:?} {place:?} of {of:?}")
                    }
                    if !members
                        .iter()
                        .all(|m| place[1].0 <= m + ulps && m - ulps <= place[1].1)
                    {
                        lost += 1
                    }
                }
            }
            println!(
                "share 1/{}: sym {sym}: {n} brackets, {open} moved, {bad} bad, widest {worst:.5}, readings {asked:?}; placed {placed:?}, {flips} placed one way alone; of wide ones {hulls} hold both ends, {decided} are one, {lost} miss a member's",
                1.0 / share
            );
        }
    }
    x3::SHARE.store(0, Relaxed);
}
