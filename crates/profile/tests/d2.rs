//! Review probes (review-corners-d2): whole loops through `Profile::validate`, and
//! what the plane reader says of each pair of a loop that validates.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]
#[path = "d2_rows.rs"]
mod d2_rows;

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::io::Write as _;

use geom_brep::curve_pair::{Hit, InOnePlane, SketchSpan, SpanEnd};
use geom_brep::SketchLine;
use geom_core::{Arc2, Band, Ellipse2, Interval, Point2, Tol, UnitVec2};
use profile::{Profile, ProfileError, ProfileLoop, RawLoop, Segment, SketchPlane};
use test_utils::fuzz::Rng;

type P = [f64; 2];
fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d)
}
fn sgn(rng: &mut Rng) -> f64 {
    if rng.unit() < 0.5 { -1.0 } else { 1.0 }
}
fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn rot(t: f64, [x, y]: P) -> P {
    let (s, c) = t.sin_cos();
    [x * c - y * s, x * s + y * c]
}
fn pt([x, y]: P) -> Point2<f64> {
    Point2::new(x, y)
}
/// The segment, its far end and its far way out, from `at` along `dir`, bent left by `k`.
fn bent(at: P, dir: f64, k: f64, long: f64) -> (Segment<f64>, P, f64) {
    if k.abs() < 1e-6 {
        return (Segment::Line, add(at, [dir.cos() * long, dir.sin() * long]), dir);
    }
    let c = [at[0] - dir.sin() / k, at[1] + dir.cos() / k];
    let w = (long * k).clamp(-6.2, 6.2);
    let b = add(c, rot(w, [at[0] - c[0], at[1] - c[1]]));
    (Segment::Arc(Arc2 { centre: pt(c), radius: 1.0 / k.abs(), sweep: w }), b, dir + w)
}
/// An ellipse arc from phase `t0` through `w`, its start at `at` and leaving along `dir`:
/// with its bend at its start and at its end, signed to the left.
fn oval(at: P, dir: f64, (p, q): (f64, f64), t0: f64, w: f64) -> (Segment<f64>, P, f64, [f64; 2]) {
    let g = w.signum();
    let way = |t: f64| [-p * t.sin() * g, q * t.cos() * g];
    let u = way(t0);
    let phi = dir - u[1].atan2(u[0]);
    let o = rot(phi, [p * t0.cos(), q * t0.sin()]);
    let c = [at[0] - o[0], at[1] - o[1]];
    let t1 = t0 + w;
    let b = add(c, rot(phi, [p * t1.cos(), q * t1.sin()]));
    let e = way(t1);
    let bend = |t: f64| g * p * q / (p * t.sin()).hypot(q * t.cos()).powi(3);
    let s = Segment::Ellipse(Ellipse2 { centre: pt(c), principal: UnitVec2::of_angle(phi), semi_u: p, semi_v: q, sweep: w });
    (s, b, phi + e[1].atan2(e[0]), [bend(t0), bend(t1)])
}
fn text(a: P, b: P, s: &Segment<f64>) -> String {
    let h = |v: &[f64]| v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(" ");
    match s {
        Segment::Line => format!("L {}", h(&[a[0], a[1], b[0], b[1]])),
        Segment::Arc(k) => format!("A {}", h(&[a[0], a[1], b[0], b[1], k.centre.x, k.centre.y, k.radius, k.sweep])),
        Segment::Ellipse(k) => {
            let u = k.principal.get();
            format!("E {}", h(&[a[0], a[1], b[0], b[1], k.centre.x, k.centre.y, u.y.atan2(u.x), k.semi_u, k.semi_v, k.sweep]))
        }
    }
}
fn span(a: P, b: P, s: &Segment<f64>) -> Option<SketchSpan<f64>> {
    let (a, b) = (pt(a), pt(b));
    match s {
        Segment::Line => Some(SketchSpan::line(&SketchLine::through(a, b).ok()?, b)),
        Segment::Arc(k) => SketchSpan::arc(a, b, *k).ok(),
        Segment::Ellipse(k) => SketchSpan::ellipse(a, b, *k).ok(),
    }
}
fn validate(lp: &[(P, Segment<f64>)]) -> Result<(), ProfileError> {
    let raw: ProfileLoop<f64> = RawLoop::new(lp.iter().map(|&(p, s)| (pt(p), s)));
    Profile::new(SketchPlane::<f64>::xy(), vec![raw]).validate(Tol::witness()).map(|_| ())
}
fn name(e: &ProfileError) -> String {
    let s = format!("{e:?}");
    let head: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    let smooth = if s.contains("smooth: true") { " smooth" } else { "" };
    let pred = s.find("predicate").map(|i| s[i..].chars().take(70).collect::<String>()).unwrap_or_default();
    format!("{head}{smooth} {pred}")
}
fn dump(out: &mut impl std::io::Write, tag: &str, lp: &[(P, Segment<f64>)], eps: f64, say: &str) {
    let n = lp.len();
    let segs: Vec<String> = (0..n).map(|k| text(lp[k].0, lp[(k + 1) % n].0, &lp[k].1)).collect();
    writeln!(out, "{tag}|{:016x}|{}|{say}", eps.to_bits(), segs.join(";")).unwrap();
}

/// An ellipse arc run smoothly into another segment, closed by lines.
#[test]
#[ignore = "a probe"]
fn d2_smooth() {
    let eps = Tol::witness().eps();
    let mut rng = Rng::from_seed(env("D2_SEED", 1));
    let mut out = std::io::BufWriter::new(std::fs::File::create(env("D2_OUT", "/tmp/d2l.txt".to_owned())).unwrap());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..env("D2_N", 20000usize) {
        let size = rng.log_uniform(0.01, 10.0);
        let asp = rng.log_uniform(1.0, 300.0);
        let axes = if rng.unit() < 0.5 { (size, size / asp) } else { (size / asp, size) };
        let t1 = if rng.unit() < 0.5 { 0.5 * PI * rng.below(4) as f64 } else { rng.range(0.0, TAU) };
        let w = sgn(&mut rng) * rng.range(0.1, 4.0);
        let (e, v, dir, [_, bend]) = oval([0.0; 2], 0.0, axes, t1 - w, w);
        let share = match rng.below(4) {
            0 => 1.0,
            1 => 1.0 + sgn(&mut rng) * rng.log_uniform(1e-12, 0.5),
            2 => -1.0 + sgn(&mut rng) * rng.log_uniform(1e-12, 0.5),
            _ => 0.0,
        };
        let back = if rng.unit() < 0.3 { PI } else { 0.0 };
        let kind = rng.below(3);
        let (x, far, _dir2, what) = if kind == 0 {
            let k = bend * share * if back > 0.0 { -1.0 } else { 1.0 };
            let long = size * rng.log_uniform(0.01, 3.0);
            let (s, b, d) = bent(v, dir + back, k, long);
            (s, b, d, "arc or line")
        } else {
            // Another ellipse arc, sized to bend as asked where it starts.
            let asp = rng.log_uniform(1.0, 300.0);
            let mut ax = if rng.unit() < 0.5 { (size, size / asp) } else { (size / asp, size) };
            let t = if rng.unit() < 0.5 { 0.5 * PI * rng.below(4) as f64 } else { rng.range(0.0, TAU) };
            let here = ax.0 * ax.1 / (ax.0 * t.sin()).hypot(ax.1 * t.cos()).powi(3);
            let want = (bend * if share == 0.0 { 1.0 } else { share }).abs();
            let g = here / want;
            ax = (ax.0 * g, ax.1 * g);
            if ax.0.max(ax.1) > 100.0 || ax.0.min(ax.1) < 1e-5 { continue }
            let way = (bend * share).signum() * if back > 0.0 { -1.0 } else { 1.0 };
            let (s, b, d, _) = oval(v, dir + back, ax, t, way * rng.range(0.1, 4.0));
            (s, b, d, "oval")
        };
        let mut lp = vec![([0.0; 2], e), (v, x), (far, Segment::Line)];
        for _ in 0..rng.below(3) {
            let c = size.max(axes.0.max(axes.1)) * 2.0;
            lp.push(([rng.range(-c, c), rng.range(-c, c)], Segment::Line));
        }
        let got = validate(&lp);
        let say = got.as_ref().map_or_else(name, |()| "ok".to_owned());
        let key = format!("{what}, {} {say}", if back > 0.0 { "fold" } else { "on" });
        *tally.entry(key).or_default() += 1;
        if got.is_ok() {
            dump(&mut out, "OK", &lp, eps, &say);
        } else if say.contains("smooth") {
            dump(&mut out, "SM", &lp, eps, &say);
        }
    }
    println!("{tally:#?}");
}

/// Loops of lines and arcs with a shallow or a returning corner, or a short segment, that
/// validate today through `seg`: whether the plane reader refuses a pair of one.
#[test]
#[ignore = "a probe"]
fn d2_closed() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Rng::from_seed(env("D2_SEED", 1));
    let mut out = std::io::BufWriter::new(std::fs::File::create(env("D2_OUT", "/tmp/d2c.txt".to_owned())).unwrap());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    for _ in 0..env("D2_N", 200000usize) {
        let size = rng.log_uniform(0.01, 10.0);
        // The host from `a` to the corner at the origin, and a leg from there.
        let k1 = if rng.unit() < 0.5 { 0.0 } else { sgn(&mut rng) / size };
        let long = |rng: &mut Rng| match rng.below(5) {
            0 | 1 => eps * rng.log_uniform(11.0, 1e4),
            _ => size * rng.range(0.05, 3.0),
        };
        let l1 = long(&mut rng);
        let (h, a, _) = bent([0.0; 2], 0.0, k1, l1);
        let host = match h {
            Segment::Arc(k) => Segment::Arc(Arc2 { sweep: -k.sweep, ..k }),
            s => s,
        };
        let th = match rng.below(4) {
            0 => sgn(&mut rng) * rng.log_uniform(1e-3, 3.0),
            1 => PI + sgn(&mut rng) * rng.log_uniform(1e-9, 1.0),
            _ => sgn(&mut rng) * eps * rng.log_uniform(1.0, 1e3) / l1,
        };
        let l2 = long(&mut rng);
        let k2 = match rng.below(4) {
            0 => 0.0,
            1 => sgn(&mut rng) / size,
            2 => k1 + sgn(&mut rng) * eps * rng.log_uniform(1.0, 1e3) / l2.powi(2),
            // Round and back to near the host.
            _ => 2.0 * th.sin() / l2.min(l1),
        };
        let (leg, b, _) = bent([0.0; 2], th, k2.clamp(-1e5, 1e5), l2);
        // Closed to `a`: a line or an arc through both, or by a far point.
        let mut lp = vec![(a, host), ([0.0; 2], leg)];
        let through = |b: P, a: P, w: f64| {
            let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
            let l = dx.hypot(dy);
            if w == 0.0 { return Segment::Line }
            let r = l / (2.0 * (w / 2.0).sin()).abs();
            let u = [dx / l, dy / l];
            let up = r * (w / 2.0).cos() * w.signum() * if w.abs() > TAU { -1.0 } else { 1.0 };
            let c = [(a[0] + b[0]) / 2.0 - u[1] * up, (a[1] + b[1]) / 2.0 + u[0] * up];
            Segment::Arc(Arc2 { centre: pt(c), radius: r, sweep: w })
        };
        let w = if rng.unit() < 0.4 { 0.0 } else { sgn(&mut rng) * rng.range(0.05, 6.0) };
        if rng.unit() < 0.6 {
            lp.push((b, through(b, a, w)));
        } else {
            let far = [rng.range(-2.0, 2.0) * size, rng.range(-2.0, 2.0) * size];
            lp.push((b, through(b, far, w)));
            lp.push((far, Segment::Line));
        }
        let got = validate(&lp);
        let say = got.as_ref().map_or_else(name, |()| "ok".to_owned());
        let n = lp.len();
        let key = format!("{n}: {}", say.split(' ').next().unwrap());
        *tally.entry(key).or_default() += 1;
        if got.is_err() { continue }
        // Each pair by the plane reader.
        for i in 0..n {
            for j in i + 1..n {
                let mut ends = Vec::new();
                if (i + 1) % n == j { ends.push((SpanEnd::Stop, SpanEnd::Start)) }
                if (j + 1) % n == i { ends.push((SpanEnd::Start, SpanEnd::Stop)) }
                let one = |k: usize| span(lp[k].0, lp[(k + 1) % n].0, &lp[k].1).unwrap();
                let met = InOnePlane::in_sketch(one(i), one(j)).sharing(&ends, band).meet(band);
                let clear = met.as_ref().is_ok_and(|m| !m.shares_a_run() && m.took_in.is_empty()
                    && m.points.iter().all(|m| matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y)) if ends.contains(&(x, y)))));
                let key = format!("{n}: a pair {}", if clear { "clear" } else if met.is_ok() { "MEETS" } else { "REFUSED" });
                *tally.entry(key).or_default() += 1;
                if met.is_err() {
                    dump(&mut out, "OK", &lp, eps, &format!("{i} {j}"));
                    shown += 1;
                    if shown <= 12 {
                        let why = met.map_or_else(|r| format!("{:?}", r.fault).chars().take(160).collect::<String>(), |m| format!("meets {:?}", m.points.len()));
                        println!("{n} segments, pair {i},{j}: {why}\n  {lp:?}");
                    }
                }
            }
        }
    }
    println!("eps {eps:e} {tally:#?}");
}
/// Reads loops back (`D2_IN`, the tags of `D2_TAG`): each pair of each loop, by the reader.
#[test]
#[ignore = "a probe"]
fn d2_replay() {
    let band = Band::linear(Tol::witness()).unwrap();
    let h = |x: &str| f64::from_bits(u64::from_str_radix(x, 16).unwrap());
    let text = std::fs::read_to_string(env("D2_IN", String::new())).unwrap();
    for (row, l) in text.lines().enumerate().take(env("D2_N", 50usize)) {
        let f: Vec<&str> = l.split('|').collect();
        let lp: Vec<(P, Segment<f64>)> = f[2].split(';').map(|s| {
            let w: Vec<&str> = s.split(' ').collect();
            let x: Vec<f64> = w[1..].iter().map(|x| h(x)).collect();
            let seg = match w[0] {
                "L" => Segment::Line,
                "A" => Segment::Arc(Arc2 { centre: pt([x[4], x[5]]), radius: x[6], sweep: x[7] }),
                _ => Segment::Ellipse(Ellipse2 { centre: pt([x[4], x[5]]), principal: UnitVec2::of_angle(x[6]), semi_u: x[7], semi_v: x[8], sweep: x[9] }),
            };
            ([x[0], x[1]], seg)
        }).collect();
        let n = lp.len();
        println!("{row}: {}", validate(&lp).map_or_else(|e| format!("{e:?}").chars().take(400).collect::<String>(), |()| "ok".to_owned()));
        for i in 0..n {
            for j in i + 1..n {
                let mut ends = Vec::new();
                if (i + 1) % n == j { ends.push((SpanEnd::Stop, SpanEnd::Start)) }
                if (j + 1) % n == i { ends.push((SpanEnd::Start, SpanEnd::Stop)) }
                let one = |k: usize| span(lp[k].0, lp[(k + 1) % n].0, &lp[k].1).unwrap();
                let asked = InOnePlane::in_sketch(one(i), one(j)).sharing(&ends, band);
                let what = |m: Result<_, _>| match m { Ok(m) => { let m: geom_brep::curve_pair::Meetings<f64> = m; format!("{} points, took in {}, stretch {}", m.points.len(), m.took_in.len(), m.shared.is_some()) } Err(r) => { let r: geom_brep::curve_pair::MeetRefusal<f64> = r; format!("{:?}, {} points", r.fault, r.found.len()).chars().take(200).collect() } };
                println!("   {i} {j}: {}", what(asked.meet(band)));
            }
        }
    }
}
/// A smooth joint whose second arc is short: the longest one that is refused, of an
/// ellipse's quarter `size` by `size·q` into the circle of its own end radius, and of a
/// circle's 170 degrees into its own circle (both in the loop, and by the reader).
#[test]
#[ignore = "a probe"]
fn d2_short() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    for size in [0.01, 0.1, 1.0, 10.0] {
        for q in [1.0, 0.9, 0.5, 0.25, 0.1, 0.05, 0.03, 0.02, 0.01, 0.005] {
            for share in [1.0, 1.0 + 1e-9, 0.9999, 0.99, 0.9] {
                let radius = size * q * q * share;
                let mut out = Vec::new();
                for k in 0..90 {
                    let long = eps * 11.0 * 1.12_f64.powi(k);
                    if long > 1.5 * radius { break }
                    let host = if q == 1.0 {
                        let w = -170.0_f64.to_radians();
                        ([-(w.cos()) * -size, -(w.sin()) * size], Segment::Arc(Arc2 { centre: pt([0.0; 2]), radius: size, sweep: w }))
                    } else {
                        ([0.0, size * q], Segment::Ellipse(Ellipse2 { centre: pt([0.0; 2]), principal: UnitVec2::of_angle(0.0), semi_u: size, semi_v: size * q, sweep: -PI / 2.0 }))
                    };
                    let w = -long / radius;
                    let end = [size - radius + radius * w.cos(), radius * w.sin()];
                    let lp = vec![host, ([size, 0.0], Segment::Arc(Arc2 { centre: pt([size - radius, 0.0]), radius, sweep: w })), (end, Segment::Line), ([size * 1.5, -2.0 * size], Segment::Line), ([-2.0 * size, -2.0 * size], Segment::Line)];
                    let one = |k: usize| span(lp[k].0, lp[k + 1].0, &lp[k].1);
                    let (Some(a), Some(b)) = (one(0), one(1)) else { continue };
                    let read = InOnePlane::in_sketch(a, b).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band).meet(band).is_ok();
                    out.push((long / eps, read, validate(&lp).map_or_else(|e| name(&e), |()| "ok".to_owned())));
                }
                let bad = out.iter().rev().find(|x| !x.1 && (env("D2_ALL", 0) == 1 || x.2.contains("Undecided")));
                if let Some(b) = bad {
                    println!("size {size} q {q} share {share} radius {radius:.3e}: refused up to a leg of {:.0} eps ({} of {}): the loop {}", b.0, out.iter().filter(|x| !x.1).count(), out.len(), b.2);
                }
            }
        }
    }
}
/// Two legs very unlike at a joint they run through: an end radius from 40 zeros, a second
/// leg from 11 zeros long and bent from not at all to a million times as much. Closed by
/// lines. Its pair, and the loop.
#[test]
#[ignore = "a probe"]
fn d2_unlike() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let mut rng = Rng::from_seed(env("D2_SEED", 1));
    let mut out = std::io::BufWriter::new(std::fs::File::create(env("D2_OUT", "/tmp/d2u.txt".to_owned())).unwrap());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for _ in 0..env("D2_N", 20000usize) {
        // The first leg ends at a phase where it bends the most, or anywhere.
        let size = rng.log_uniform(1e-3, 10.0);
        let r1 = eps * rng.log_uniform(40.0, 1e7);
        let q = (r1 / size).sqrt().min(1.0) * size;
        if q < 12.0 * eps { continue }
        let t1 = match rng.below(4) { 0 | 1 => PI * rng.below(2) as f64, 2 => PI * rng.below(2) as f64 + sgn(&mut rng) * rng.log_uniform(1e-8, 0.3), _ => rng.range(0.0, TAU) };
        let w = sgn(&mut rng) * if rng.unit() < 0.2 { rng.log_uniform(1e-4, 0.1) } else { rng.range(0.1, 6.0) };
        let (first, v, dir, [_, bend]) = if rng.unit() < 0.2 {
            let long = size * rng.log_uniform(1e-3, 1.0);
            let k = sgn(&mut rng) / r1.max(long / 6.0);
            let (s, b, d) = bent([0.0; 2], 0.0, k, long);
            (s, b, d, [k, k])
        } else {
            oval([0.0; 2], 0.0, (size, q), t1 - w, w)
        };
        let share = match rng.below(5) {
            0 => 0.0,
            1 => 1.0 + sgn(&mut rng) * rng.log_uniform(1e-12, 0.5),
            2 => 1.0,
            _ => sgn(&mut rng) * rng.log_uniform(1e-6, 1e6),
        };
        let k = bend * share;
        if k != 0.0 && k.abs() > 1.0 / (40.0 * eps) { continue }
        let most = if k == 0.0 { size * 3.0 } else { (6.2 / k.abs()).min(size * 3.0) };
        let long = rng.log_uniform(11.0 * eps, most.max(12.0 * eps));
        let turn = match rng.below(3) { 0 => sgn(&mut rng) * eps * rng.log_uniform(1e-3, 30.0) / long, _ => 0.0 };
        let (second, far, ovalled) = if rng.unit() < 0.5 && k.abs() > 1e-2 {
            // An ellipse arc with that bend at its start.
            let a = rng.log_uniform(1.0, 1e3);
            let (p, q) = if rng.unit() < 0.5 { (1.0, 1.0 / a) } else { (1.0 / a, 1.0) };
            let t = if rng.unit() < 0.5 { 0.5 * PI * rng.below(4) as f64 } else { rng.range(0.0, TAU) };
            let here = p * q / (p * t.sin()).hypot(q * t.cos()).powi(3);
            let g = here / k.abs();
            if p.max(q) * g > 100.0 || p.min(q) * g < 12.0 * eps { continue }
            let (s, b, _, _) = oval(v, dir + turn, (p * g, q * g), t, k.signum() * rng.log_uniform(1e-3, 6.0));
            (s, b, true)
        } else if k.abs() > 1e-6 {
            let (s, b, _) = bent(v, dir + turn, k, long);
            (s, b, false)
        } else {
            (Segment::Line, add(v, rot(dir + turn, [long, 0.0])), false)
        };
        if (far[0] - v[0]).hypot(far[1] - v[1]) < 10.5 * eps { continue }
        let mut lp = vec![([0.0; 2], first), (v, second), (far, Segment::Line)];
        // Home by a far point or two, to be clear of what was drawn.
        for _ in 0..rng.below(3) {
            let c = size * 4.0;
            lp.push(([rng.range(-c, c), rng.range(-c, c)], Segment::Line));
        }
        let (Some(a), Some(b)) = (span([0.0; 2], v, &lp[0].1), span(v, far, &lp[1].1)) else { continue };
        let read = InOnePlane::in_sketch(a, b).sharing(&[(SpanEnd::Stop, SpanEnd::Start)], band).meet(band);
        let said = match &read { Ok(m) if m.points.len() == 1 && m.took_in.is_empty() && !m.shares_a_run() => "clear", Ok(_) => "meets", Err(_) => "refused" };
        let got = validate(&lp);
        let say = got.as_ref().map_or_else(name, |()| "ok".to_owned());
        let kind = if ovalled { "oval" } else if k.abs() > 1e-6 { "arc" } else { "line" };
        *tally.entry(format!("into {kind}: the pair {said}")).or_default() += 1;
        *tally.entry(format!("loop: {}", say.split(' ').take(2).collect::<Vec<_>>().join(" "))).or_default() += 1;
        // The pair alone, by the judge of pairs: `N` its answer.
        let h = |x: f64| format!("{:016x}", x.to_bits());
        writeln!(out, "N|{kind}|{}|{}|10|{}|{}|-|{}", h(eps), h(0.0), text([0.0; 2], v, &lp[0].1), text(v, far, &lp[1].1), if said == "clear" { "clear".to_owned() } else { format!("{said} {}", read.as_ref().map_or_else(|r| format!("{:?}", r.fault).chars().take(60).collect::<String>(), |_| String::new())) }).unwrap();
        if got.is_ok() { dump(&mut out, "OK", &lp, eps, &say) } else if say.contains(" smooth") { dump(&mut out, "SM", &lp, eps, &say) }
    }
    println!("eps {eps:e} {tally:#?}");
}
#[allow(unused)]
fn unused(_: Interval) {}
