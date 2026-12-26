//! Second-reading draws of the ellipse pairs: each loop is printed with the
//! kernel's answers, and `review/judge.py` judges it at 200 bits.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, dead_code)]
use super::review_10614::*;
use core::f64::consts::{PI, TAU};
use geom_core::Interval;
use profile::{ProfileLoop, RawLoop};
use std::io::Write;

/// A segment with its own stored start, up to eps off its carrier.
pub type R = (V, S);

fn raw(s: &[R]) -> ProfileLoop<f64> { RawLoop::new(s.iter().map(|x| (p(x.0), x.1.seg()))) }
/// The same loop stated from its next vertex.
fn turned_round(s: &[R]) -> Vec<R> { let mut v = s.to_vec(); v.rotate_left(1); v }
/// The same loop walked the other way.
fn reversed(s: &[R]) -> Vec<R> {
    let n = s.len();
    (0..n).rev().map(|i| {
        let (a, b) = (s[i].0, s[(i + 1) % n].0);
        (b, match s[i].1 {
            S::Line(..) => S::Line(b, a),
            S::Arc(c, r, t, w) => S::Arc(c, r, t + w, -w),
            S::Ell(c, g, x, y, t, w) => S::Ell(c, g, x, y, t + w, -w),
        })
    }).collect()
}
fn head(s: &str) -> String { s.replace(' ', "").replace("Some(", "").chars().take(60).collect() }
fn put(out: &mut impl Write, tag: &str, s: &[R]) {
    let l = raw(s);
    let (f, i) = both(&l);
    let t = short(&validate::<f64>(&[raw(&turned_round(s))]));
    write!(out, "{tag}|{}|{}|{}|", head(&f), head(&i), head(&t)).unwrap();
    for (v, x) in s {
        match *x {
            S::Line(..) => write!(out, "L {:e} {:e};", v.0, v.1),
            S::Arc(c, r, _, w) => write!(out, "C {:e} {:e} {:e} {:e} {r:e} {w:e};", v.0, v.1, c.0, c.1),
            S::Ell(c, g, a, b, _, w) => { let d = geom_core::UnitVec2::<f64>::of_angle(g).get(); write!(out, "E {:e} {:e} {:e} {:e} {:e} {:e} {a:e} {b:e} {w:e};", v.0, v.1, c.0, c.1, d.x, d.y) }
        }.unwrap();
    }
    writeln!(out).unwrap();
}
fn out(name: &str) -> std::io::BufWriter<std::fs::File> {
    std::io::BufWriter::new(std::fs::File::create(format!("{}/{name}_{:e}.txt", std::env::var("OUT").unwrap(), eps())).unwrap())
}
fn count(d: usize) -> usize { std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(d) }

/// Unit tangent along the walk, and curvature, of `s` at `u`.
fn frame(s: S, u: f64) -> (V, f64) {
    match s {
        S::Line(a, b) => (unit(sub(b, a)), 0.),
        S::Arc(c, r, _, w) => (mul(left(unit(sub(s.at(u), c))), w.signum()), 1. / r),
        S::Ell(_, g, a, b, t, w) => {
            let (y, x) = (t + w * u).sin_cos();
            let d = (-a * y, b * x);
            (mul(rot(unit(d), g), w.signum()), a * b / len(d).powi(3))
        }
    }
}
/// A leg from `q` along `dir`, bending to its left by curvature `k` (either sign).
fn leg(rng: &mut Rng, kind: usize, q: V, dir: V, k: f64, long: f64) -> Option<S> {
    if kind == 0 { return Some(S::Line(q, add(q, mul(dir, long)))); }
    if k.abs() < 1e-3 { return None; }
    let sg = k.signum();
    if kind == 1 {
        let r = 1. / k.abs();
        let c = add(q, mul(left(dir), sg * r));
        let w = sub(q, c);
        let sw = long / r;
        return (sw < 5.).then(|| S::Arc(c, r, w.1.atan2(w.0), sg * sw));
    }
    let r = if rng.u() < 0.5 { rng.e(1.01, 30.) } else { 1. / rng.e(1.01, 30.) };
    let t = rng.r(0., TAU);
    let (y, x) = t.sin_cos();
    let h = (y * y + r * r * x * x).sqrt();
    let a = r / (k.abs() * h.powi(3));
    let b = r * a;
    let d = mul((-a * y, b * x), sg);
    let g = dir.1.atan2(dir.0) - d.1.atan2(d.0);
    let sw = long / len(d);
    if sw > 5. || a > 1e3 || b > 1e3 { return None; }
    Some(S::Ell(sub(q, rot((a * x, b * y), g)), g, a, b, t, sg * sw))
}
fn meets(a: S, b: S, skip: f64) -> bool {
    // polylines, away from their common point
    let n = 160;
    let pt = |s: S| (0..=n).map(|k| s.at(k as f64 / n as f64)).collect::<Vec<V>>();
    let (x, y) = (pt(a), pt(b));
    let side = |a: V, b: V, c: V| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    for i in 0..n { for j in 0..n {
        let (a0, a1, b0, b1) = (x[i], x[i + 1], y[j], y[j + 1]);
        if side(a0, a1, b0) * side(a0, a1, b1) < 0. && side(b0, b1, a0) * side(b0, b1, a1) < 0. && len(sub(a0, b0)) > skip { return true; }
    } }
    false
}

/// An ellipse arc and a leg from its end, back over it or not, at an angle
/// that is mostly shallow, the stored corner up to 0.95 eps off each.
#[test]
fn r20_corner_draws() {
    let e = eps();
    let mut rng = Rng(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0xC0FFEE77));
    let mut f = out(if std::env::var("HOST").is_ok() { "r20c" } else { "r20" });
    let mut done = 0;
    let n = count(20000);
    while done < n {
        let size = rng.e(0.02, 5.);
        let ratio = if rng.u() < 0.5 { rng.e(1.01, 30.) } else { 1. / rng.e(1.01, 30.) };
        let host = S::Ell((rng.r(-2., 2.), rng.r(-2., 2.)), rng.r(-PI, PI), size, size * ratio, rng.r(0., TAU), rng.e(0.1, 3.) * if rng.u() < 0.5 { 1. } else { -1. });
        let host = match host { S::Ell(c, g, a, _, t, w) if std::env::var("HOST").is_ok() => S::Arc(c, a, t + g, w), h => h };
        let (t, k) = frame(host, 1.);
        let turn_in = match host { S::Ell(_, _, _, _, _, w) | S::Arc(_, _, _, w) => w.signum(), _ => 1. };
        let q0 = host.at(1.);
        let out_n = mul(left(t), -turn_in);
        let offs = rng.u();
        let o1 = if offs < 0.25 { 0. } else { rng.r(-0.95, 0.95) };
        let o2 = if offs < 0.5 { 0. } else { rng.r(-0.95, 0.95) };
        let q = add(q0, mul(out_n, o1 * e));
        // back along the arc, turned out (positive) or in
        let th = rng.e(0.03 * e.sqrt(), 1.) * if rng.u() < 0.5 { 1. } else { -1. };
        let back = mul(t, -1.);
        let dir = add(mul(back, f64::cos(th)), mul(out_n, f64::sin(th)));
        let kind = (rng.u() * 3.) as usize;
        // the host's bend, as seen going back: away from `out_n`
        let bend_left = if dot(left(back), out_n) > 0. { -k } else { k };
        let kl = bend_left * match (rng.u() * 4.) as usize { 0 => 1. + rng.e(1e-6, 0.3), 1 => 1. - rng.e(1e-6, 0.3), 2 => rng.e(0.1, 10.), _ => -rng.e(0.1, 10.) };
        let long = rng.e(1e-3, 1.) * size.max(size * ratio).min(3.);
        let Some(b) = leg(&mut rng, kind, q, unit(dir), kl, long) else { continue };
        // the leg's own carrier moved off the corner
        let nudge = mul(out_n, o2 * e);
        let b = match b { S::Line(..) => b, S::Arc(c, r, t, w) => S::Arc(add(c, nudge), r, t, w), S::Ell(c, g, x, y, t, w) => S::Ell(add(c, nudge), g, x, y, t, w) };
        let (end, start) = (b.at(1.), host.at(0.));
        let far = add(q0, mul(out_n, 40.));
        let mut v: Vec<R> = vec![(start, host), (q, b)];
        let direct = S::Line(end, start);
        if !meets(direct, host, 0.02 * long) && !meets(direct, b, 0.02 * long) { v.push((end, direct)); }
        else {
            let (x, y) = (S::Line(end, far), S::Line(far, start));
            if meets(x, host, 0.02 * long) || meets(x, b, 0.02 * long) || meets(y, host, 0.02 * long) || meets(y, b, 0.02 * long) { continue; }
            v.push((end, x)); v.push((far, y));
        }
        if rng.u() < 0.5 { v = reversed(&v); }
        put(&mut f, &format!("{} {:.1e}", ["L", "C", "E"][kind], th), &v);
        done += 1;
    }
}

/// Loops of ellipse arcs, circle arcs and lines at random corners, each
/// carrier moved up to half an eps.
#[test]
fn r22_loops() {
    let e = eps();
    let mut rng = Rng(0x5EED_1234_77);
    let mut f = out("r22");
    for _ in 0..count(4000) {
        let v = random_loop(&mut rng);
        let k = rng.e(1e-3, 10.);
        let v: Vec<R> = v.iter().map(|s| {
            let s = moved(*s, k, (0., 0.));
            let n = mul(rot((1., 0.), rng.r(0., TAU)), rng.r(0., 0.45) * e);
            let start = s.at(0.);
            (start, match s { S::Line(..) => s, S::Arc(c, r, t, w) => S::Arc(add(c, n), r, t, w), S::Ell(c, g, x, y, t, w) => S::Ell(add(c, n), g, x, y, t, w) })
        }).collect();
        put(&mut f, &format!("loop {k:.1e}"), &v);
    }
}

fn ell(c: V, g: f64, a: f64, b: f64, from: f64, to: f64) -> S { S::Ell(c, g, a, b, from, to - from) }
fn arc3(a: V, c: V, w: f64) -> S { let d = sub(a, c); S::Arc(c, len(d), d.1.atan2(d.0), w) }
fn ln(a: V, b: V) -> S { S::Line(a, b) }
/// The phase at which an ellipse a by b has its tangent along `dir` turned `t`.
fn phase_of_tangent(a: f64, b: f64, t: f64) -> f64 { let (y, x) = t.sin_cos(); (-x / a).atan2(y / b) }

/// Shapes that a person would draw, about a metre in size.
fn drawn() -> Vec<(String, Vec<S>)> {
    let q = PI / 2.;
    let mut o: Vec<(String, Vec<S>)> = vec![];
    for r in [0.9, 0.5, 0.1, 0.01, 1e-3] {
        let n = |s: &str| format!("{s} 1:{r}");
        let h = ell((0., 0.), 0., 1., r, 0., PI);
        o.push((n("half, chord"), vec![h, ln((-1., 0.), (1., 0.))]));
        o.push((n("half end-on, chord"), vec![ell((0., 0.), 0., 1., r, -q, q), ln((0., r), (0., -r))]));
        o.push((n("quarter, two radii"), vec![ell((0., 0.), 0., 1., r, 0., q), ln((0., r), (0., 0.)), ln((0., 0.), (1., 0.))]));
        o.push((n("dome on a box"), vec![h, ln((-1., 0.), (-1., -0.5)), ln((-1., -0.5), (1., -0.5)), ln((1., -0.5), (1., 0.))]));
        o.push((n("slot"), vec![ln((-0.5, -r), (0.5, -r)), ell((0.5, 0.), 0., 0.7, r, -q, q), ln((0.5, r), (-0.5, r)), ell((-0.5, 0.), 0., 0.7, r, q, 3. * q)]));
        o.push((n("two halves"), vec![h, ell((0., 0.), 0., 1., r, PI, TAU)]));
        o.push((n("halves of two"), vec![h, ell((0., 0.), 0., 1., r * 0.6, PI, TAU)]));
        o.push((n("half on a half circle"), vec![h, S::Arc((0., 0.), 1., PI, PI)]));
        o.push((n("bump on a rail"), vec![h, ln((-1., 0.), (-2., 0.)), ln((-2., 0.), (-2., -1.)), ln((-2., -1.), (2., -1.)), ln((2., -1.), (2., 0.)), ln((2., 0.), (1., 0.))]));
        o.push((n("dent in a rail"), vec![ell((0., 0.), 0., 1., r, PI, 0.).clone(), ln((1., 0.), (2., 0.)), ln((2., 0.), (2., -2.)), ln((2., -2.), (-2., -2.)), ln((-2., -2.), (-2., 0.)), ln((-2., 0.), (-1., 0.))].into_iter().enumerate().map(|(k, s)| if k == 0 { ell((0., 0.), 0., 1., -r * -1., PI, TAU) } else { s }).collect()));
        o.push((n("moon"), vec![h, ell((0., 0.), 0., 1., r * 0.6, PI, 0.)]));
        o.push((n("washer half"), vec![h, ln((-1., 0.), (-0.8, 0.)), ell((0., 0.), 0., 0.8, 0.8 * r, PI, 0.), ln((0.8, 0.), (1., 0.))]));
        // a drop: smooth lines from a tip
        let t = 0.3 + r.min(0.5);
        let ph = phase_of_tangent(1., r, PI - (t * r).atan());
        let e = ell((0., 0.), 0., 1., r, -ph.abs(), ph.abs());
        let (a, b) = (e.at(0.), e.at(1.));
        let (d, _) = frame(e, 1.);
        let tip = add(b, mul(d, -b.1 / d.1));
        if tip.0 < a.0 { o.push((n("drop"), vec![e, ln(b, tip), ln(tip, a)])); } else { let e2 = ell((0., 0.), 0., 1., r, ph.abs(), TAU - ph.abs()); let (a, b) = (e2.at(0.), e2.at(1.)); let (d, _) = frame(e2, 1.); let tip = add(b, mul(d, -b.1 / d.1)); o.push((n("drop"), vec![e2, ln(b, tip), ln(tip, a)])); }
        for deg in [1., 2., 5., 15.] {
            // a line that leaves the end of a quarter at a small angle from smooth
            let e = ell((0., 0.), 0., 1., r, 0., q);
            let th = -(deg as f64).to_radians();
            for s in [1., -1.] {
                let z = add(e.at(1.), rot((-1., 0.), s * th));
                o.push((n(&format!("{} deg off smooth", s * deg)), vec![e, ln(e.at(1.), z), ln(z, (z.0, -1.)), ln((z.0, -1.), (1., -1.)), ln((1., -1.), (1., 0.))]));
            }
        }
        // a shallow piece about each vertex, and its chord
        for (w, c) in [("flat", q), ("sharp", 0.)] { for half in [0.1, 0.5, 1.2] {
            let e = ell((0., 0.), 0., 1., r, c - half, c + half);
            o.push((n(&format!("cap {w} {half}")), vec![e, ln(e.at(1.), e.at(0.))]));
        } }
        // smooth onto a circle of the ellipse's own end radius
        let rr = r * r;
        o.push((n("onto its end circle"), vec![ell((0., 0.), 0., 1., r, 0., q), ln((0., r), (0., -2.)), ln((0., -2.), (1. - rr, -rr)), arc3((1. - rr, -rr), (1. - rr, 0.), q)]));
    }
    o
}

/// The shapes at sizes, places and turns that a person uses; each corner as
/// computed, and typed to the last decimal that the tolerance holds.
#[test]
fn r21_drawn() {
    let e = eps();
    let mut f = out("r21");
    for (name, v) in drawn() {
        for k in [1e-2, 1., 10.] { for at in [(0., 0.), (12.3, -4.5)] { for g in [0., 0.4] { for typed in [false, true] {
            let turn = |s: S| match s { S::Line(a, b) => S::Line(rot(a, g), rot(b, g)), S::Arc(c, r, t, w) => S::Arc(rot(c, g), r, t + g, w), S::Ell(c, h, a, b, t, w) => S::Ell(rot(c, g), h + g, a, b, t, w) };
            let w: Vec<R> = v.iter().map(|s| { let s = moved(turn(*s), k, at); let a = s.at(0.); let step = 10f64.powf(e.log10().round()); let rd = |x: f64| (x / step).round() * step; (if typed { (rd(a.0), rd(a.1)) } else { a }, s) }).collect();
            put(&mut f, &format!("{name}, size {k}, at {at:?}, turn {g}, {}", if typed { "typed" } else { "computed" }), &w);
        } } } }
    }
}

/// Smooth joints whose curvatures agree, or nearly: an ellipse arc into a
/// circle's, and into another ellipse's.
#[test]
fn r24_even_joints() {
    let mut f = out("r24");
    let q = PI / 2.;
    for k in [1e-2, 1., 10.] { for r in [0.9, 0.5, 0.1] { for at in [0., 0.7] { for ff in [0.5, 0.9, 0.99, 0.999, 0.99999, 1., 1.00001, 1.001, 1.01, 1.1, 2.] { for e2 in [false, true] {
        let e = ell((0., 0.), 0., 1., r, at, q);
        let (t, kap) = frame(e, 0.);
        let (z, n) = (e.at(0.), left(t));
        let rr = ff / kap;
        // the arc that arrives at the ellipse's start, about a radian of it
        let c = add(z, mul(n, rr));
        let arc = if !e2 { let d = sub(z, c); S::Arc(c, rr, d.1.atan2(d.0) - 0.8, 0.8) } else {
            // from the end of its long axis, of semis 2 rr and sqrt 2 rr
            let (a, b) = (2. * rr, 2f64.sqrt() * rr);
            S::Ell(add(z, mul(n, a)), (-n.1).atan2(-n.0), a, b, -0.6, 0.6)
        };
        let s = arc.at(0.);
        let top = e.at(1.);
        let o = (top.0 - 3., top.1);
        let v = vec![arc, e, ln(top, o), ln(o, (o.0, s.1 - 0.1)), ln((o.0, s.1 - 0.1), (s.0 , s.1 - 0.1)), ln((s.0, s.1 - 0.1), s)];
        let v: Vec<R> = v.iter().map(|x| moved(*x, k, (0., 0.))).map(|x| (x.at(0.), x)).collect();
        put(&mut f, &format!("size {k}, 1:{r}, phase {at}, {} of the curvature's radius {ff}", if e2 { "ellipse" } else { "circle" }), &v);
    } } } } }
}

/// A shallow cap closed by its chord, its corners typed: a circle's and an ellipse's.
#[test]
fn r25_typed_caps() {
    let e = eps();
    let mut f = out("r25");
    let mut rng = Rng(0xABCD_0123_4567);
    let step = 10f64.powf(e.log10().round());
    let rd = |x: f64| (x / step).round() * step;
    for (name, r) in [("circle", 1.), ("1:0.5", 0.5), ("1:0.1", 0.1), ("1:0.01", 0.01)] { for ang in [0.3, 0.1, 0.03, 0.01, 0.003, 0.001] { for _ in 0..200 {
        // the chord meets the arc at `ang`, about the flat side
        let half = ang / r;
        if half > 1.5 { continue; }
        let c = (rd(rng.r(-1., 1.)), rd(rng.r(-1., 1.)));
        let g = rng.r(0., TAU);
        let (s, w) = (PI / 2. - half, 2. * half);
        let h = if r == 1. { S::Arc(c, 1., s + g, w) } else { S::Ell(c, g, 1., r, s, w) };
        let ty = |v: V| (rd(v.0), rd(v.1));
        let (a, b) = (ty(h.at(0.)), ty(h.at(1.)));
        put(&mut f, &format!("{name}, chord at {ang}"), &[(a, h), (b, S::Line(b, a))]);
    } } }
}

/// The loops of the file `IN`, one a line as `put` writes them, answered.
#[test]
fn r27_from_file() {
    let Ok(path) = std::env::var("IN") else { return };
    let mut f = out("r27");
    for l in std::fs::read_to_string(path).unwrap().lines() {
        let (tag, data) = l.split_once('|').unwrap();
        let s: Vec<(char, Vec<f64>)> = data.split(';').filter(|t| !t.trim().is_empty()).map(|t| {
            let mut w = t.split_whitespace();
            (w.next().unwrap().chars().next().unwrap(), w.map(|x| x.parse().unwrap()).collect())
        }).collect();
        let n = s.len();
        let v: Vec<R> = (0..n).map(|i| {
            let (k, x) = &s[i];
            let a = (x[0], x[1]);
            let b = (s[(i + 1) % n].1[0], s[(i + 1) % n].1[1]);
            (a, match k {
                'L' => S::Line(a, b),
                'C' => S::Arc((x[2], x[3]), x[4], 0., x[5]),
                _ => S::Ell((x[2], x[3]), x[5].atan2(x[4]), x[6], x[7], 0., x[8]),
            })
        }).collect();
        if std::env::var("WORDS").is_ok() { println!("{tag}: {:?}", validate::<f64>(&[raw(&v)]).map(|_| ()).map_err(|e| e.to_string())); }
        put(&mut f, tag, &v);
    }
}
