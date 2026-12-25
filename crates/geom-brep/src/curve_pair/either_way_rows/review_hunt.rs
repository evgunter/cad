//! Review probe, never merged: conics through one or two common points of
//! their planes' line, by either way, against an oracle of dense feet.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]

use super::*;
use std::time::Instant;

/// What the member `d` leaves open at its ends, before the question, and
/// whether all it leaves open in the whole is that and the refusal's own.
fn carve_out(pair: &Pair, d: f64, member: &Left) -> String {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let [a, b] = pair.arcs;
    let (ca, cb) = (a.at(pair.way, d), b.at(still, 0.0));
    let (a, b) = (Span::new(&ca, a.span), Span::new(&cb, b.span));
    let bracket = geom_core::k_stats::Bracket::open();
    let _ = ends_read((&a, &b), band());
    let ends = bracket.finish().escalations.len();
    if ends == 0 {
        return "ENDS DECIDED".into();
    }
    let own = &member.open[ends.min(member.open.len())..];
    let (_, why) = said(pair, d, By::Meet);
    let row = why.split("predicate: Some(").nth(1).map_or(why.as_str(), |r| r.split(')').next().unwrap()).to_string();
    let far = pair.arcs[0].a.max(pair.arcs[1].a);
    format!("ends open, then the question's own {:?} on {row}, radius {}", rows(&own.to_vec()), if far > 600.0 { "past 600" } else { "SHORT" })
}

const Z: f64 = 1e-9;
const E: f64 = 1e-8;

fn env(name: &str, or: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(or)
}

fn eval(a: &Arc, t: f64) -> Vec3<f64> {
    let v = a.n.cross(a.u);
    a.c + a.u * (a.a * t.cos()) + v * (a.b.unwrap_or(a.a) * t.sin())
}

fn param(a: &Arc, p: Vec3<f64>) -> f64 {
    let v = a.n.cross(a.u);
    let w = p - a.c;
    (w.dot(v) / a.b.unwrap_or(a.a)).atan2(w.dot(a.u) / a.a)
}

/// Distance from `p` to the span, and the parameter: sampled, then narrowed.
fn dist(a: &Arc, p: Vec3<f64>) -> (f64, f64) {
    let (lo, hi) = a.span;
    let n = 24;
    let g = |t: f64| (eval(a, t) - p).norm();
    let mut best = (f64::MAX, lo);
    let mut seeds: Vec<f64> = (0..=n)
        .map(|k| lo + (hi - lo) * k as f64 / n as f64)
        .collect();
    let at = param(a, p);
    for k in -1..=1 {
        let t = at + TAU * k as f64;
        if t > lo && t < hi {
            seeds.push(t);
        }
    }
    seeds.sort_by(f64::total_cmp);
    let vals: Vec<f64> = seeds.iter().map(|&t| g(t)).collect();
    for i in 0..seeds.len() {
        let (l, r) = (i.max(1) - 1, (i + 1).min(seeds.len() - 1));
        if vals[i] > vals[l] || vals[i] > vals[r] {
            continue;
        }
        let (mut x, mut y) = (seeds[l], seeds[r]);
        for _ in 0..80 {
            let (m1, m2) = (x + (y - x) * 0.382, x + (y - x) * 0.618);
            if g(m1) <= g(m2) { y = m2 } else { x = m1 }
        }
        for t in [x, y, seeds[i]] {
            if g(t) < best.0 {
                best = (g(t), t);
            }
        }
    }
    best
}

/// A conic in the plane of normal `n` through `q ± d·h`, bulging to one side.
fn through(
    rng: &mut fuzz::Rng,
    q: Vec3<f64>,
    d: Vec3<f64>,
    n: Vec3<f64>,
    h: f64,
    r: f64,
    thin: bool,
) -> Arc {
    let out = n.cross(d) * [1.0, -1.0][rng.below(2)];
    let mut arc = if rng.below(3) != 0 {
        let c = q - out * (r * r - h * h).sqrt();
        let phi = rng.range(-PI, PI);
        let u = [out, d, out * phi.cos() + n.cross(out) * phi.sin()][rng.below(3)];
        Arc {
            c,
            n,
            u,
            a: r,
            b: None,
            span: (0.0, 1.0),
        }
    } else {
        let ratio = if thin {
            rng.log_uniform(1e-4, 0.3)
        } else {
            rng.range(0.2, 0.999)
        };
        // The major axis out or along, or turned anyhow through one point.
        match rng.below(3) {
            0 => {
                let b = r * ratio;
                let h = h.min(0.9 * b);
                Arc {
                    c: q - out * (r * (1.0 - (h / b).powi(2)).sqrt()),
                    n,
                    u: out,
                    a: r,
                    b: Some(b),
                    span: (0.0, 1.0),
                }
            }
            1 => {
                let b = r * ratio;
                Arc {
                    c: q - out * (b * (1.0 - (h / r).powi(2)).sqrt()),
                    n,
                    u: d,
                    a: r,
                    b: Some(b),
                    span: (0.0, 1.0),
                }
            }
            _ => {
                let (phi, t) = (rng.range(-PI, PI), rng.range(-PI, PI));
                let u = out * phi.cos() + n.cross(out) * phi.sin();
                let b = r * ratio;
                let c = q + d * h - u * (r * t.cos()) - n.cross(u) * (b * t.sin());
                Arc {
                    c,
                    n,
                    u,
                    a: r,
                    b: Some(b),
                    span: (0.0, 1.0),
                }
            }
        }
    };
    let (p, m) = (param(&arc, q + d * h), param(&arc, q - d * h));
    let k = [-TAU, 0.0, 0.0, TAU][rng.below(4)];
    let s = [rng.range(0.05, 3.0), rng.log_uniform(1e-4, 3.0)][rng.below(2)];
    arc.span = match rng.below(7) {
        0 => (p, p + s),
        1 => (p - s, p),
        2 => (p.min(m), p.max(m) + 1e-12f64.max(0.0)),
        3 => (-PI + k, PI + k),
        4 => (p, p + TAU),
        5 => (m, m + s),
        _ => (p - s, p + rng.range(0.05, 3.0)),
    };
    if arc.span.1 - arc.span.0 < 1e-7 || arc.span.1 - arc.span.0 > TAU {
        arc.span = (p - s, p + 1.0);
    }
    arc
}

pub(super) fn hard(rng: &mut fuzz::Rng) -> Pair {
    let q = unit(rng) * rng.log_uniform(0.01, 10.0);
    let na = unit(rng);
    let d = na.orthonormal_basis().0;
    let tilt = [
        PI / 2.0,
        rng.log_uniform(1e-7, 1.0),
        rng.range(0.05, PI - 0.05),
    ][rng.below(3)];
    let nb = na * tilt.cos() + d.cross(na) * tilt.sin();
    let ra = rng.log_uniform(1e-3, 10.0);
    let rb = [
        ra,
        ra,
        ra * rng.range(0.999, 1.001),
        rng.log_uniform(1e-3, 1e2),
    ][rng.below(4)];
    let least = ra.min(rb);
    // The chord: its height over the other's plane by the band, or anyhow.
    let h = match rng.below(4) {
        0 | 1 => (2.0 * least * rng.log_uniform(0.05 * Z, 50.0 * E) / tilt.sin()).sqrt(),
        2 => rng.log_uniform(1e-9, 1.0) * least,
        _ => rng.range(0.0, 1.0) * least,
    }
    .min(0.95 * least);
    let thin = rng.below(3) == 0;
    let mut a = through(rng, q, d, na, h, ra, thin);
    let b = through(rng, q, d, nb, h, rb, thin);
    let gap = [
        0.0,
        0.0,
        rng.range(0.0, 1.2) * Z,
        rng.range(0.0, 2.0) * E,
        rng.log_uniform(1e-8, 1e-3),
    ][rng.below(5)];
    let off = [na, nb, d, na.cross(d), unit(rng)][rng.below(5)];
    a.c = a.c + off * gap;
    let arcs = if rng.below(2) == 0 { [a, b] } else { [b, a] };
    Pair {
        arcs,
        way: [off, unit(rng)][rng.below(2)],
    }
}

type Said = Option<(bool, Vec<(Vec3<f64>, u8, u8, u8)>)>;

fn said(pair: &Pair, by: f64, how: By) -> (Said, String) {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let [a, b] = pair.arcs;
    let (ca, cb) = (a.at(pair.way, by), b.at(still, 0.0));
    let (a, b) = (Span::new(&ca, a.span), Span::new(&cb, b.span));
    let met = match how {
        By::Meet => meet(&a, &b, band()),
        By::OtherFirst => {
            let (arm, found, ends) = ends_read((&a, &b), band());
            by_either_way(arm, (&a, &b), [true, false], (&found, &ends), band())
        }
        By::Alone { other } => {
            read_alone((&a, &b), &Way::new(other), band())
        }
    };
    let hit = |h: &Hit<f64>| match h {
        Hit::On { .. } => 0,
        Hit::End(SpanEnd::Start) => 1,
        Hit::End(SpanEnd::Stop) => 2,
    };
    match met {
        Ok(m) => (
            Some((
                m.shared.is_some(),
                m.points
                    .iter()
                    .map(|m| {
                        let k = match m.kind {
                            MeetingKind::Crossing => 0,
                            MeetingKind::Touch { .. } => 1,
                            MeetingKind::AtEnd => 2,
                            MeetingKind::Along => 3,
                            MeetingKind::Undecided => 4,
                        };
                        (
                            m.point - Point3::new(0.0, 0.0, 0.0),
                            hit(&m.on_a),
                            hit(&m.on_b),
                            k,
                        )
                    })
                    .collect(),
            )),
            String::new(),
        ),
        Err(e) => (None, format!("{:?}", e.fault)),
    }
}

/// What is wrong with an answer, by dense feet.
fn oracle(pair: &Pair, by: f64, ans: &Said) -> Option<String> {
    let Some((false, pts)) = ans else { return None };
    let [mut a, b] = pair.arcs;
    a.c = a.c + pair.way * by;
    let slack = 1e-12;
    for (p, ..) in pts {
        let (da, db) = (dist(&a, *p).0, dist(&b, *p).0);
        if da > Z * 1.01 + slack || db > Z * 1.01 + slack {
            return Some(format!("no meeting: {da:e} {db:e}"));
        }
    }
    // Places where a's span could be on b's: where it cuts b's plane, its
    // height's extremes, and both spans' ends.
    let v = a.n.cross(a.u);
    let (c0, cp, sp) = (
        (a.c - b.c).dot(b.n),
        a.u.dot(b.n) * a.a,
        v.dot(b.n) * a.b.unwrap_or(a.a),
    );
    let (amp, phi) = (cp.hypot(sp), sp.atan2(cp));
    let mut ts = vec![a.span.0, a.span.1, phi, phi + PI];
    let x = -c0 / amp;
    if x.abs() <= 1.0 {
        ts.extend([phi + x.acos(), phi - x.acos()]);
    }
    for t in [b.span.0, b.span.1] {
        ts.push(param(&a, eval(&b, t)));
    }
    for t in ts {
        for k in -2..=2 {
            let t = t + TAU * k as f64;
            if t < a.span.0 - 1e-15 || t > a.span.1 + 1e-15 {
                continue;
            }
            let q = eval(&a, t);
            if dist(&b, q).0 > 0.5 * Z {
                continue;
            }
            // Met, or run to a meeting within the escalation.
            let ok = pts.iter().any(|(p, ..)| {
                if (*p - q).norm() < E {
                    return true;
                }
                let s0 = dist(&a, *p).1;
                [0.0, TAU, -TAU].iter().any(|w| {
                    let s = s0 + w;
                    if s < a.span.0 - 1e-9 || s > a.span.1 + 1e-9 {
                        return false;
                    }
                    (1..60).all(|i| {
                        let t = t + (s - t) * i as f64 / 60.0;
                        dist(&b, eval(&a, t)).0 < E
                    })
                })
            });
            if !ok {
                return Some(format!("a missing meeting at {t}: {:e}", dist(&b, q).0));
            }
        }
    }
    None
}

fn pick(rng: &mut fuzz::Rng) -> Pair {
    if rng.below(8) == 0 {
        drawn(rng)
    } else {
        hard(rng)
    }
}

fn tell(wrong: &BTreeMap<String, Vec<String>>, show: usize) {
    for (k, v) in wrong {
        println!("== {k}: {}", v.len());
        for one in v.iter().take(show) {
            println!("   {one}");
        }
    }
}

/// Claims 1 and 4 at `f64`.
#[test]
#[ignore = "review probe"]
fn hunt_points() {
    let mut rng = fuzz::start("hunt_points");
    let (t0, secs) = (Instant::now(), env("SECS", 40.0));
    let mut wrong: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    while t0.elapsed().as_secs_f64() < secs {
        let pair = pick(&mut rng);
        let (one, w1) = said(&pair, 0.0, By::Alone { other: false });
        let (two, w2) = said(&pair, 0.0, By::Alone { other: true });
        *count
            .entry(format!("{} {}", one.is_some(), two.is_some()))
            .or_default() += 1;
        let (now, _) = said(&pair, 0.0, By::Meet);
        for (name, ans) in [("pick", &one), ("other", &two), ("meet", &now)] {
            if let Some(why) = oracle(&pair, 0.0, ans) {
                let turned = one.is_none() && now.is_some();
                let kind = why
                    .split(':')
                    .next()
                    .unwrap()
                    .split(" at")
                    .next()
                    .unwrap()
                    .to_string();
                wrong
                    .entry(format!("oracle {name} {kind} turned={turned}"))
                    .or_default()
                    .push(format!("{why} {pair:?} {ans:?}"));
            }
        }
        if one.is_none() && now.is_some() {
            *count
                .entry(format!("turned {}", w1.split(['(', ' ']).next().unwrap()))
                .or_default() += 1;
        }
        let _ = w2;
        if let (Some(x), Some(y)) = (&one, &two) {
            let sig = |s: &(bool, Vec<(Vec3<f64>, u8, u8, u8)>)| {
                (s.0, s.1.iter().map(|m| (m.1, m.2, m.3)).collect::<Vec<_>>())
            };
            *count
                .entry(format!(
                    "both: {} meetings, kinds {:?}",
                    x.1.len(),
                    x.1.iter().map(|m| m.3).collect::<Vec<_>>()
                ))
                .or_default() += 1;
            if sig(x) != sig(y) {
                wrong
                    .entry("ways differ".to_string())
                    .or_default()
                    .push(format!("{pair:?} {x:?} {y:?}"));
            } else if x.1.iter().zip(&y.1).any(|(m, n)| (m.0 - n.0).norm() > E) {
                wrong
                    .entry("ways apart".to_string())
                    .or_default()
                    .push(format!("{pair:?} {x:?} {y:?}"));
            }
        }
    }
    println!("{count:?}");
    tell(&wrong, 3);
}

/// Claims 2 and 3 over boxes.
#[test]
#[ignore = "review probe"]
fn hunt_boxes() {
    let mut rng = fuzz::start("hunt_boxes");
    let (t0, secs) = (Instant::now(), env("SECS", 45.0));
    let mut wrong: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    while t0.elapsed().as_secs_f64() < secs {
        let pair = pick(&mut rng);
        let least = pair
            .arcs
            .iter()
            .map(|a| a.b.unwrap_or(a.a))
            .fold(f64::MAX, f64::min);
        let w = (rng.log_uniform(1e-5, 1e2) * E).min(0.05 * least);
        let over = Interval::from_bounds(-w, w);
        let left = pair.read(over, By::Meet);
        let bump =
            |count: &mut BTreeMap<String, usize>, k: String| *count.entry(k).or_default() += 1;
        if left.answer.is_none() || !left.open.is_empty() {
            bump(
                &mut count,
                format!("answer={} closed=false", left.answer.is_some()),
            );
            continue;
        }
        let bare = pair.read(over, By::Alone { other: false });
        // Main reads the pick alone, its whole record kept.
        let was = if bare.answer.is_none() {
            "refused"
        } else if bare.open.is_empty() {
            "closed"
        } else {
            "open"
        };
        bump(&mut count, format!("closed, main {was}"));
        for d in [
            -w,
            w,
            0.0,
            rng.range(-w, w),
            rng.range(-w, w),
            rng.range(-w, w),
        ] {
            let member = pair.read::<f64>(d, By::Meet);
            let kind = if member.answer.is_none() {
                "refuses".to_string()
            } else if !member.open.is_empty() {
                format!("open {:?}", rows(&member.open))
            } else if (member.answer, &member.verdicts) != (left.answer, &left.verdicts) {
                "differs".to_string()
            } else {
                let (ans, _) = said(&pair, d, By::Meet);
                match oracle(&pair, d, &ans) {
                    None => continue,
                    Some(_) => "oracle".to_string(),
                }
            };
            wrong
                .entry(format!("natural, main {was}: {kind}"))
                .or_default()
                .push(format!(
                    "{pair:?} by {w:e} at {d:e}: box {left:?} member {member:?}"
                ));
            break;
        }
    }
    println!("{count:?}");
    tell(&wrong, 2);
}

/// Poses replayed from the file `POSES`: 26 numbers and the box's width a
/// line, then members' places.
#[test]
#[ignore = "review probe"]
fn replay() {
    let Ok(text) = std::fs::read_to_string(std::env::var("POSES").unwrap_or_default()) else {
        return;
    };
    for line in text.lines() {
        let x: Vec<f64> = line
            .split_whitespace()
            .map(|w| w.parse().unwrap())
            .collect();
        let v = |i: usize| Vec3::new(x[i], x[i + 1], x[i + 2]);
        let arc = |i: usize| Arc {
            c: v(i),
            n: v(i + 3),
            u: v(i + 6),
            a: x[i + 9],
            b: (x[i + 10] != 0.0).then_some(x[i + 10]),
            span: (x[i + 11], x[i + 12]),
        };
        let pair = Pair {
            arcs: [arc(0), arc(13)],
            way: v(26),
        };
        let w = x[29];
        let ways = [
            By::Meet,
            By::OtherFirst,
            By::Alone { other: false },
            By::Alone { other: true },
        ];
        println!("#### {pair:?} by {w:e}");
        for how in ways {
            let l = pair.over(w, how);
            let i = pair.read(Interval::from_bounds(-w, w), how);
            println!(
                "box {how:?}: sym {:?} open {:?}; interval {:?} open {:?}",
                l.answer,
                rows(&l.open),
                i.answer,
                rows(&i.open)
            );
        }
        for &d in &x[30..] {
            for how in ways {
                let l = pair.read::<f64>(d, how);
                let (ans, why) = said(&pair, d, how);
                println!(
                    "member {d:e} {how:?}: {:?} open {:?} {why} oracle {:?}",
                    l.answer,
                    rows(&l.open),
                    oracle(&pair, d, &ans)
                );
                if std::env::var("LOUD").is_ok() {
                    println!("    {:?}", l.verdicts);
                }
            }
        }
    }
}

/// Boxes about pairs nearly in one plane, whole or long arcs, which cross
/// twice; every member read is counted, the middle apart.
#[test]
#[ignore = "review probe"]
fn hunt_level() {
    let mut rng = fuzz::start("hunt_level");
    let (t0, secs) = (Instant::now(), env("SECS", 45.0));
    let mut wrong: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    while t0.elapsed().as_secs_f64() < secs {
        let q = unit(&mut rng) * rng.log_uniform(0.01, 10.0);
        let na = unit(&mut rng);
        let d = na.orthonormal_basis().0;
        let tilt = rng.log_uniform(env("TLO", 1e-8), env("THI", 1e-4));
        let nb = na * tilt.cos() + d.cross(na) * tilt.sin();
        let ra = rng.log_uniform(1e-2, 10.0);
        let rb = [ra, rng.log_uniform(1e-2, 10.0)][rng.below(2)];
        let h = [rng.range(0.0, 0.99), rng.log_uniform(1e-4, 0.9)][rng.below(2)] * ra.min(rb);
        let mut a = through(&mut rng, q, d, na, h, ra, false);
        let b = through(&mut rng, q, d, nb, h, rb, false);
        let off = [na, d, na.cross(d), unit(&mut rng)][rng.below(4)];
        a.c = a.c + off * ([0.0, rng.range(0.0, 1.0) * Z][rng.below(2)]);
        let pair = Pair {
            arcs: if rng.below(2) == 0 { [a, b] } else { [b, a] },
            way: [off, unit(&mut rng)][rng.below(2)],
        };
        let w = rng.log_uniform(1e-14, 1e-8);
        let over = Interval::from_bounds(-w, w);
        let left = pair.read(over, By::Meet);
        if left.answer.is_none() || !left.open.is_empty() {
            *count
                .entry(format!("answer={} closed=false", left.answer.is_some()))
                .or_default() += 1;
            continue;
        }
        let bare = pair.read(over, By::Alone { other: false });
        let was = if bare.answer.is_none() {
            "refused"
        } else if bare.open.is_empty() {
            "closed"
        } else {
            "open"
        };
        *count.entry(format!("closed, main {was}")).or_default() += 1;
        for (at, d) in [
            ("middle", 0.0),
            ("end", -w),
            ("end", w),
            ("in", rng.range(-w, w)),
            ("in", rng.range(-w, w)),
        ] {
            let member = pair.read::<f64>(d, By::Meet);
            let kind = if member.answer.is_none() {
                "refuses"
            } else if !member.open.is_empty() {
                "open"
            } else if (member.answer, &member.verdicts) != (left.answer, &left.verdicts) {
                "differs"
            } else {
                continue;
            };
            let alone = pair.read::<f64>(d, By::Alone { other: false });
            let was_m = if alone.answer.is_none() {
                "refused"
            } else if alone.open.is_empty() {
                "closed"
            } else {
                "open"
            };
            wrong
                .entry(format!(
                    "main box {was}, {at} member {kind} {:?} (main's member {was_m})",
                    rows(&member.open)
                ))
                .or_default()
                .push(format!(
                    "tilt {tilt:e} {pair:?} by {w:e} at {d:e}: {:?} main's open {:?}",
                    left.answer,
                    rows(&bare.open)
                ));
        }
    }
    println!("{count:?}");
    tell(&wrong, 3);
}

/// Members that refuse by both ways, first; then the box about each: does it
/// close, and does main's reading of it (the pick alone)?
#[test]
#[ignore = "review probe"]
fn hunt_refusing() {
    let mut rng = fuzz::start("hunt_refusing");
    let (t0, secs) = (Instant::now(), env("SECS", 45.0));
    let level = env("LEVEL", 0.0) > 0.0;
    let mut wrong: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    while t0.elapsed().as_secs_f64() < secs {
        let pair = if level {
            let q = unit(&mut rng) * rng.log_uniform(0.01, 10.0);
            let na = unit(&mut rng);
            let d = na.orthonormal_basis().0;
            let tilt = rng.log_uniform(env("TLO", 1e-8), env("THI", 1e-4));
            let nb = na * tilt.cos() + d.cross(na) * tilt.sin();
            let ra = rng.log_uniform(1e-1, 10.0);
            let h = rng.range(0.0, 0.99) * ra;
            let a = through(&mut rng, q, d, na, h, ra, false);
            let b = through(&mut rng, q, d, nb, h, ra, false);
            Pair {
                arcs: [a, b],
                way: unit(&mut rng),
            }
        } else {
            pick(&mut rng)
        };
        let (ans, why) = said(&pair, 0.0, By::Meet);
        *count.entry("members".into()).or_default() += 1;
        if ans.is_some() {
            continue;
        }
        let row = why
            .split("predicate: Some(")
            .nth(1)
            .map_or(why.as_str(), |r| r.split(')').next().unwrap())
            .to_string();
        let w = rng.log_uniform(1e-13, 1e-11);
        let boxed = pair.read(Interval::from_bounds(-w, w), By::Meet);
        *count.entry("refusing members".into()).or_default() += 1;
        if boxed.answer.is_none() || !boxed.open.is_empty() {
            continue;
        }
        let bare = pair.read(Interval::from_bounds(-w, w), By::Alone { other: false });
        let was = if bare.answer.is_none() {
            "refused"
        } else if bare.open.is_empty() {
            "closed"
        } else {
            "open"
        };
        let sym = pair.over(w, By::Meet);
        let symbare = pair.over(w, By::Alone { other: false });
        let st = |l: &Left| {
            if l.answer.is_none() {
                "refused"
            } else if l.open.is_empty() {
                "closed"
            } else {
                "open"
            }
        };
        let row = format!("{row} ({})", carve_out(&pair, 0.0, &pair.read::<f64>(0.0, By::Meet)));
        // A member beside it that answers, for a witness.
        let answers = (0..20)
            .filter(|_| {
                pair.read::<f64>(rng.range(-w, w), By::Meet)
                    .answer
                    .is_some()
            })
            .count();
        wrong
            .entry(format!(
                "on {row}: box closed; main's {was}; at Sym {} and main's {}",
                st(&sym),
                st(&symbare)
            ))
            .or_default()
            .push(format!(
                "{answers}/20 answer {pair:?} by {w:e} at {:e}: main's open {:?}",
                0.0,
                rows(&bare.open)
            ));
    }
    println!("{count:?}");
    tell(&wrong, 4);
}

/// **A closed box holds no member that refuses.** Two circles nearly in one
/// plane that cross twice: the box answers with nothing open, the pick's way
/// alone leaves the window's readings open, and the member at the middle
/// refuses by both ways on `MeetRead::Window`. Red on the reviewed head.
#[test]
#[ignore = "review probe: red at 30805170926"]
fn a_closed_box_holds_no_member_that_refuses() {
    let arcs = [
        Arc {
            c: Vec3::new(1.51005766023029, -0.10632119649189603, 3.315492880836738),
            n: Vec3::new(0.874427048674593, 0.27205215200422894, -0.40170258044492174),
            u: Vec3::new(-0.297074698028431, 0.9548542421706658, 0.0),
            a: 3.417086288844676,
            b: None,
            span: (-1.3536853284144332, 4.929499978765153),
        },
        Arc {
            c: Vec3::new(-1.04977150280115, -0.9027369039898331, -2.79611096936256),
            n: Vec3::new(0.8744266544042049, 0.2720520293386416, -0.4017035217672307),
            u: Vec3::new(0.48485821953599795, -0.5191213125848968, 0.703864738261916),
            a: 3.417086288844676,
            b: None,
            span: (-0.9112505040606298, 5.371934803118957),
        },
    ];
    let pair = Pair {
        arcs,
        way: Vec3::new(-0.297074698028431, 0.9548542421706658, 0.0),
    };
    let w = 1e-12;
    let (left, alone) = (
        pair.over(w, By::Meet),
        pair.over(w, By::Alone { other: false }),
    );
    assert!(
        !alone.open.is_empty(),
        "the pick's way alone keeps the box open"
    );
    let closed = left.answer.is_some() && left.open.is_empty();
    let member = pair.read::<f64>(0.0, By::Meet);
    assert!(
        !closed || member.answer.is_some(),
        "box {left:?}, member {member:?}"
    );
}
