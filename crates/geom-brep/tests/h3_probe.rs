//! Review probes (H3): random pairs in one plane against the review's own oracle. Not for merge.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code, clippy::disallowed_methods)]
#[path = "h3_common/mod.rs"]
mod h3;
use h3::*;
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, StoresFoot, Surface};
use geom_core::lift::Stated;
use geom_core::{Arc2, Band, Decide, Interval, Point2, Point3, Real, Size, Vec3};

use geom_brep::curve_pair::on_surface::Charted;
use geom_brep::curve_pair::{Hit, InOnePlane, MeetRefusal, MeetingKind, Meetings, SketchSpan, Span, SpanEnd, meet};
use geom_brep::keys::SurfaceKey;
use geom_brep::{SketchLine, SketchSegment};

/// A shape through `x` with its parameter there `at`, going at random.
fn through(r: &mut Rng, kind: u8, x: [f64; 2], aspect: f64) -> (Sh, f64) {
    let size = r.log(0.05, 20.0);
    let q = match kind { 2 => size / r.log(1.0, aspect), _ => size };
    let mut s = Sh { kind, c: [0.0; 2], p: size, q, tilt: r.u(-PI, PI), rev: r.n(2) == 0, t: (0.0, 0.0), whole: false };
    if kind == 2 && r.n(2) == 0 { core::mem::swap(&mut s.p, &mut s.q); }
    let at = if kind == 0 { r.u(-30.0, 30.0) } else { r.u(-4.0 * TAU, 4.0 * TAU) };
    if kind == 0 { s.rev = false; }
    let y = s.at(at);
    s.c = [x[0] - y[0], x[1] - y[1]];
    (s, at)
}
/// span about `at`: lengths before/after, near-end by chance.
fn spanned(r: &mut Rng, s: &mut Sh, at: f64, near: f64) {
    let v = s.d(at); let v = v[0].hypot(v[1]).max(1e-300);
    let max = if s.kind == 0 { 20.0 } else { TAU };
    let len = |r: &mut Rng| if r.n(3) == 0 { r.log(near, 1e-3) / v } else if s.kind == 0 { r.u(0.1, 20.0) } else { r.u(0.05, 4.0) };
    let (a, b) = (len(r), len(r));
    let (a, b) = if a + b > max { (a * max / (a + b) , b * max / (a + b)) } else { (a, b) };
    s.t = (at - a, at + b);
    if s.kind != 0 && r.n(8) == 0 { let t0 = at - r.u(0.0, TAU); s.t = (t0, t0 + TAU); s.whole = r.n(2) == 0; }
}

/// roots of a's span on b by sign change of b's implicit form
fn oracle(a: &Sh, b: &Sh) -> Vec<[f64; 2]> {
    let n = 3000;
    let h = (a.t.1 - a.t.0) / n as f64;
    let f = |t: f64| b.g(a.at(t));
    let mut out = vec![];
    let mut prev = f(a.t.0);
    for i in 1..=n {
        let (t0, t1) = (a.t.0 + h * (i - 1) as f64, a.t.0 + h * i as f64);
        let next = f(t1);
        if (prev < 0.0) != (next < 0.0) {
            let (mut lo, mut hi) = (t0, t1);
            for _ in 0..80 { let m = 0.5 * (lo + hi); if (f(m) < 0.0) == (prev < 0.0) { lo = m } else { hi = m } }
            let x = a.at(lo);
            let p = b.param(x);
            if (p >= b.t.0 && p <= b.t.1) || b.whole { out.push(x); }
        }
        prev = next;
    }
    out
}

fn check(label: &str, pair: [Sh; 2], z: f64, must: &[[f64; 2]], tol: f64, got: &Got, tally: &mut std::collections::BTreeMap<String, usize>, shown: &mut usize) {
    let mut bump = |k: String| *tally.entry(k).or_default() += 1;
    let who = format!("{}{} {:e} {label}", pair[0].kind, pair[1].kind, z);
    let Ok((shared, ms)) = got else { bump(format!("{who} refused")); return };
    bump(format!("{who} decided"));
    if *shared { bump(format!("{who} SHARED")); return; }
    let mut bad: Vec<String> = vec![];
    for x in must {
        if !ms.iter().any(|m| (m.x[0] - x[0]).hypot(m.x[1] - x[1]) <= tol) { bad.push(format!("MISS {x:?}")); }
    }
    let r = 3e-13; // coordinates' rounding on the tilted record
    for m in ms {
        for k in 0..2 {
            let d = pair[k].dist(m.x);
            if d > 2.0 * z + r { bad.push(format!("FALSE off{k} {d:e} {m:?}")); }
            let y = pair[k].at(m.t[k]);
            let e = (y[0] - m.x[0]).hypot(y[1] - m.x[1]);
            if e > 12.0 * z + r { bad.push(format!("PARAM{k} {e:e} {m:?}")); }
            if m.t[k] < pair[k].t.0 - 1e-6 || m.t[k] > pair[k].t.1 + 1e-6 { bad.push(format!("RANGE{k} {m:?}")); }
        }
        if m.z.abs() > r { bad.push(format!("HEIGHT {:e}", m.z)); }
        if let Some(arc) = m.arc { for (s, t) in arc {
            let (x, y) = (pair[0].at(s), pair[1].at(t));
            let e = (y[0] - x[0]).hypot(y[1] - x[1]);
            if e > 25.0 * z + r { bad.push(format!("ARC {e:e} {m:?}")); }
        } }
    }
    for b in bad {
        bump(format!("{who} BAD {}", b.split(' ').next().unwrap()));
        if *shown < 25 { *shown += 1; println!("{who}: {b}\n   {pair:?}\n   got {ms:?}"); }
    }
}

fn env(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

#[test]
fn h3_crossings() {
    let (n, seed) = (env("H3_N", 300), env("H3_SEED", 1));
    let aspect = env("H3_ASPECT", 1000) as f64;
    let mut tally = Default::default();
    let mut shown = 0;
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for ka in 0..3u8 { for kb in 0..3u8 {
            let mut r = Rng(seed * 1000 + (ka * 3 + kb) as u64 + (z.log10() as i64).unsigned_abs() * 77777);
            for _ in 0..n {
                let x = [r.u(-3.0, 3.0), r.u(-3.0, 3.0)];
                let (mut a, ta) = through(&mut r, ka, x, aspect);
                let (mut b, tb) = through(&mut r, kb, x, aspect);
                spanned(&mut r, &mut a, ta, 30.0 * z); spanned(&mut r, &mut b, tb, 30.0 * z);
                let (da, db) = (a.d(ta), b.d(tb));
                let sin = (da[0] * db[1] - da[1] * db[0]).abs() / (da[0].hypot(da[1]) * db[0].hypot(db[1]));
                if sin < 1e-3 { continue; }
                let mut must = vec![x];
                must.extend(oracle(&a, &b));
                let tol = 20.0 * z.sqrt();
                let p = [a, b];
                check("rec f64", p, z, &must, tol, &on_record::<f64>(p, &tilted(), band, false)[0].clone().unwrap(), &mut tally, &mut shown);
                check("flat f64", p, z, &must, tol, &on_record::<f64>(p, &flat(), band, false)[0].clone().unwrap(), &mut tally, &mut shown);
                if let Some(g) = in_sketch::<f64>(p, band) { check("sketch f64", p, z, &must, tol, &g, &mut tally, &mut shown); }
                if r.n(4) == 0 {
                    check("rec Int", p, z, &must, tol, &on_record::<Interval>(p, &tilted(), band, false)[0].clone().unwrap(), &mut tally, &mut shown);
                    if let Some(g) = in_sketch::<Interval>(p, band) { check("sketch Int", p, z, &must, tol, &g, &mut tally, &mut shown); }
                }
            }
        } }
    }
    for (k, v) in &tally { println!("{k}: {v}"); }
}

/// touches: b laid tangent to a at x, moved off along the normal by `off`.
#[test]
fn h3_touches() {
    let (n, seed) = (env("H3_N", 300), env("H3_SEED", 1));
    let aspect = env("H3_ASPECT", 30) as f64;
    let mut tally = Default::default();
    let mut shown = 0;
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for ka in 0..3u8 { for kb in 0..3u8 { if ka + kb == 0 { continue; }
            let mut r = Rng(seed * 1000 + (ka * 3 + kb) as u64 + (z.log10() as i64).unsigned_abs() * 77777);
            for _ in 0..n {
                let x = [r.u(-3.0, 3.0), r.u(-3.0, 3.0)];
                let (mut a, ta) = through(&mut r, ka, x, aspect);
                let (mut b, tb) = through(&mut r, kb, x, aspect);
                // turn b so its tangent is along a's (or against)
                let (da, db) = (a.d(ta), b.d(tb));
                b.tilt += da[1].atan2(da[0]) - db[1].atan2(db[0]) + if r.n(2) == 0 { PI } else { 0.0 };
                b.c = [0.0; 2];
                let l = da[0].hypot(da[1]);
                let off = [0.0, 0.0, 0.5 * z, -0.5 * z][r.n(4) as usize];
                let y = b.at(tb);
                b.c = [x[0] - y[0] - da[1] / l * off, x[1] - y[1] + da[0] / l * off];
                spanned(&mut r, &mut a, ta, 30.0 * z); spanned(&mut r, &mut b, tb, 30.0 * z);
                let mut must = vec![x];
                must.extend(oracle(&a, &b));
                let tol = 100.0 * z.sqrt() * (1.0 + a.p.max(b.p));
                let p = [a, b];
                check("T rec f64", p, z, &must, tol, &on_record::<f64>(p, &tilted(), band, false)[0].clone().unwrap(), &mut tally, &mut shown);
                if let Some(g) = in_sketch::<f64>(p, band) { check("T sketch f64", p, z, &must, tol, &g, &mut tally, &mut shown); }
                if r.n(4) == 0 {
                    check("T rec Int", p, z, &must, tol, &on_record::<Interval>(p, &tilted(), band, false)[0].clone().unwrap(), &mut tally, &mut shown);
                }
            }
        } }
    }
    for (k, v) in &tally { println!("{k}: {v}"); }
}

/// near touches at every offset up to 14 zeros, spans cut near them: the
/// spans' true distance is the oracle, and the two orders must agree.
#[test]
fn h3_near_touches() {
    let (n, seed) = (env("H3_N", 300), env("H3_SEED", 1));
    let aspect = env("H3_ASPECT", 30) as f64;
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut shown = 0;
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for ka in 0..3u8 { for kb in ka..3u8 { if ka + kb == 0 { continue; }
            let mut r = Rng(seed * 1000 + 50 + (ka * 3 + kb) as u64 + (z.log10() as i64).unsigned_abs() * 77777);
            for _ in 0..n {
                let x = [r.u(-3.0, 3.0), r.u(-3.0, 3.0)];
                let (mut a, ta) = through(&mut r, ka, x, aspect);
                let (mut b, tb) = through(&mut r, kb, x, aspect);
                let (da, db) = (a.d(ta), b.d(tb));
                b.tilt += da[1].atan2(da[0]) - db[1].atan2(db[0]) + if r.n(2) == 0 { PI } else { 0.0 };
                b.c = [0.0; 2];
                let l = da[0].hypot(da[1]);
                let off = r.u(-14.0, 14.0) * z;
                let y = b.at(tb);
                b.c = [x[0] - y[0] - da[1] / l * off, x[1] - y[1] + da[0] / l * off];
                spanned(&mut r, &mut a, ta, 30.0 * z); spanned(&mut r, &mut b, tb, 30.0 * z);
                // the spans' distance, on a grid closing on the touch and the ends
                let mut dmin = f64::INFINITY;
                for (s, o, t) in [(&a, &b, ta), (&b, &a, tb)] {
                    let mut ts = vec![s.t.0, s.t.1, t];
                    for i in 0..120 { let h = 3.0 * 10f64.powf(-i as f64 / 10.0); ts.extend([t - h, t + h]); }
                    for i in 0..=100 { ts.push(s.t.0 + (s.t.1 - s.t.0) * i as f64 / 100.0); }
                    for t in ts { if t >= s.t.0 && t <= s.t.1 { let q = s.at(t); let p = o.param(q); 
                        if o.whole || (p >= o.t.0 && p <= o.t.1) { let y = o.at(p); dmin = dmin.min((y[0]-q[0]).hypot(y[1]-q[1])); }
                        dmin = dmin.min(o.dist(q)); } }
                }
                let cross = !oracle(&a, &b).is_empty();
                let mut word = vec![];
                for (o, p) in [("ab", [a, b]), ("ba", [b, a])] {
                    let g = on_record::<f64>(p, &tilted(), band, false)[0].clone().unwrap();
                    let who = format!("N {}{} {z:e} {o}", a.kind, b.kind);
                    *tally.entry(format!("{who} {}", if g.is_ok() { "decided" } else { "refused" })).or_default() += 1;
                    let bad = match &g {
                        Ok((_, ms)) if ms.is_empty() => (cross || dmin <= 0.9 * z).then_some("MISS"),
                        Ok((_, ms)) => ms.iter().any(|m| p[0].dist(m.x).max(p[1].dist(m.x)) > 1.5 * z + 3e-13).then_some("FALSE"),
                        Err(_) => None,
                    };
                    if let Some(w) = bad {
                        *tally.entry(format!("{who} BAD {w}")).or_default() += 1;
                        if shown < 12 { shown += 1; println!("{who} {w} dmin {:.3} z cross {cross}\n  {p:?}\n  {g:?}", dmin / z); }
                    }
                    word.push(match &g { Ok((s, ms)) => { let mut k: Vec<_> = ms.iter().map(|m| { let mut on = m.on; if o == "ba" { on.swap(0, 1) } format!("{on:?}{}", m.kind) }).collect(); k.sort(); format!("{s}{k:?}") } Err(_) => "refused".into() });
                }
                if word[0] != word[1] { *tally.entry(format!("N {}{} {z:e} ORDER {}", a.kind, b.kind, if word.contains(&"refused".to_string()) { "one refuses" } else { "both decide, differ" })).or_default() += 1;
                    if !word.contains(&"refused".to_string()) && shown < 20 { shown += 1; println!("ORDER {word:?} dmin {:.3}\n {a:?}\n {b:?}", dmin / z); } }
            }
        } }
    }
    for (k, v) in &tally { println!("{k}: {v}"); }
}

/// Where the door refuses and `meet` answers, and where both answer apart.
#[test]
fn h3_against_meet() {
    let (n, seed) = (env("H3_N", 100), env("H3_SEED", 1));
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut shown = 0;
    for z in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(z, 10.0 * z).unwrap();
        for ka in 0..3u8 { for kb in ka..3u8 { for touch in [false, true] { if touch && ka + kb == 0 { continue; }
            let mut r = Rng(seed * 1000 + 90 + (ka * 3 + kb) as u64 + (z.log10() as i64).unsigned_abs() * 77777);
            for _ in 0..n {
                let x = [r.u(-3.0, 3.0), r.u(-3.0, 3.0)];
                let (mut a, ta) = through(&mut r, ka, x, 10.0);
                let (mut b, tb) = through(&mut r, kb, x, 10.0);
                if touch { let (da, db) = (a.d(ta), b.d(tb)); b.tilt += da[1].atan2(da[0]) - db[1].atan2(db[0]); b.c = [0.0; 2]; let y = b.at(tb); b.c = [x[0] - y[0], x[1] - y[1]]; }
                spanned(&mut r, &mut a, ta, 0.01); spanned(&mut r, &mut b, tb, 0.01);
                for (l, fr) in [("flat", flat()), ("tilted", tilted())] { for t in ["f64", "Int"] {
                    let g = if t == "f64" { on_record::<f64>([a, b], &fr, band, true) } else { on_record::<Interval>([a, b], &fr, band, true) };
                    let w = g.each_ref().map(|g| match g.as_ref().unwrap() { Ok((s, m)) => { let mut k: Vec<_> = m.iter().map(|m| format!("{:?}{}", m.on, m.kind)).collect(); k.sort(); Some(format!("{s}{k:?}")) } Err(_) => None });
                    let word = match &w { [Some(d), Some(m)] if d == m => "same", [Some(_), Some(_)] => "DIFFER", [Some(_), None] => "door only", [None, Some(_)] => "MEET ONLY", _ => "neither" };
                    *tally.entry(format!("{l} {t} {}{} {} {z:e} {word}", a.kind, b.kind, if touch { "touch" } else { "cross" })).or_default() += 1;
                    if (word == "DIFFER" || word == "MEET ONLY") && shown < 12 { shown += 1; println!("{l} {t} {z:e} {word} {w:?}\n {a:?}\n {b:?}\n {:.700}", format!("{:?}", g[0])); }
                } }
            }
        } } }
    }
    for (k, v) in &tally { println!("{k}: {v}"); }
}
