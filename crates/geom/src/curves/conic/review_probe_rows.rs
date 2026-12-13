#![allow(clippy::all, clippy::pedantic)]
use super::*;
use crate::curves::conic::{Conic, Ellipse};
use crate::{Curve3, Frame};
use geom_core::Size;
use std::collections::BTreeMap;

fn frames() -> Vec<(Vec3<f64>, Vec3<f64>)> {
    vec![
        (Vec3::new(2.0, 2.0, 1.0) / 3.0, Vec3::new(1.0, -2.0, 2.0) / 3.0),
        (
            Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528),
            Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582),
        ),
        (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        (Vec3::new(0.3, -0.71, 0.2).normalize(), Vec3::new(0.1, 0.4, 0.9)),
    ]
}

/// (label, conic, anchor θ where the stored point is or 0.3 for centre)
pub fn carriers(a: f64) -> Vec<(String, Curve3<f64>, f64)> {
    let mut out = vec![];
    let s = Point3::new(1.3, -0.7, 0.4);
    for (fi, (n, u)) in frames().into_iter().enumerate().filter(|(i, _)| std::env::var("PROBE_ALL_FRAMES").is_ok() || *i % 2 == 1) {
        let fr = Frame::new(s, n, u);
        out.push((format!("circle f{fi}"), Curve3::circle(s, n, Size::fixture(a), u), 0.3));
        out.push((
            format!("cellipse f{fi}"),
            Curve3::Ellipse(Ellipse::new(fr, Size::fixture(a), Size::fixture(0.3 * a))),
            0.3,
        ));
        let e = Ellipse::anchored(s, n, u, Size::fixture(a), Size::fixture(0.3 * a));
        let [e0, e1, e2, e3] = e.restatements();
        let q1 = e.quarter_turned_where(1.0);
        let q2 = q1.reversed();
        for (k, ee) in [e0, e1, e2, e3, q1, q2].into_iter().enumerate() {
            let phase = match ee.held {
                Held::Arc { phase } => phase,
                Held::Centre => unreachable!(),
            };
            let th0 = phase.1.atan2(phase.0);
            out.push((format!("arc f{fi} r{k} ph({},{})", phase.0, phase.1), Curve3::Ellipse(ee), th0));
        }
    }
    out
}

#[derive(Default, Debug, Clone, Copy)]
struct Worst {
    ratio: f64,
    n: usize,
    fails: usize,
}

fn note(m: &mut BTreeMap<String, Worst>, key: String, ratio: f64) {
    let w = m.entry(key).or_default();
    w.n += 1;
    if ratio > 1.0 {
        w.fails += 1;
    }
    if ratio > w.ratio || ratio.is_nan() {
        w.ratio = ratio;
    }
}

fn polys(k: &dyn Conic<f64>, a: f64, th0: f64) -> Vec<(String, ConicPoly<f64>, Box<dyn Fn(f64) -> J>)> {
    let p = k.position();
    let base = k.point_at(th0);
    let sc = a.min(1.0);
    let o_near = base + Vec3::new(0.31, -0.22, 0.17) * sc;
    let o_far = base + Vec3::new(-0.6, 0.45, 0.2) * a;
    let wall = Vec3::new(0.2, 0.9, -0.4).normalize();
    let n = Vec3::new(0.3, 0.1, 1.0).normalize();
    let mut v: Vec<(String, ConicPoly<f64>, Box<dyn Fn(f64) -> J>)> = vec![];
    for (on, o) in [("near", o_near), ("far", o_far)] {
        let pp = p;
        v.push((format!("sq-{on}"), p.squared_distance(o, None), Box::new(move |t| exact_sq(&pp, o, None, t))));
        let ww = geom_core::UnitVec3::squared(wall);
        let wv = ww.get();
        v.push((
            format!("wall-{on}"),
            p.squared_distance(o, Some(ww)),
            Box::new(move |t| exact_sq(&pp, o, Some(wv), t)),
        ));
        v.push((format!("height-{on}"), p.height(o, n), Box::new(move |t| exact_height(&pp, o, n, t))));
        let sq = p.squared_distance(o, None);
        let h = p.height(o, n);
        v.push((
            format!("sq^2-{on}"),
            sq.square(),
            Box::new(move |t| {
                let e = exact_sq(&pp, o, None, t);
                jmul(&e, &e)
            }),
        ));
        // A cone-like form h²·k − |q|²·m (k, m inexact-ish constants).
        let kk = 0.36_f64;
        let cone = h.square().times(geom_core::Rounded::exact(kk)).difference(&sq);
        v.push((
            format!("cone-{on}"),
            cone,
            Box::new(move |t| {
                let e = exact_sq(&pp, o, None, t);
                let hh = exact_height(&pp, o, n, t);
                jsub(&jscale(&jmul(&hh, &hh), &D::f(kk)), &e)
            }),
        ));
        v.push((
            format!("sq*h-{on}"),
            sq.product(&h),
            Box::new(move |t| jmul(&exact_sq(&pp, o, None, t), &exact_height(&pp, o, n, t))),
        ));
    }
    v
}

fn thetas(th0: f64) -> Vec<f64> {
    let mut t = vec![];
    for d in [0.0, 1e-12, -3e-9, 1e-6, -2e-4, 1e-2, -0.3, 1.0, -2.0, 3.0] {
        t.push(th0 + d);
    }
    for i in 0..32 {
        t.push(-3.1 + f64::from(i) * 0.2);
    }
    t
}

/// **Claim 2 (jet).** |value − exact| ≤ error for F..F‴, f64.
#[test]
fn probe_jet_bounds() {
    let mut m = BTreeMap::new();
    for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
        for (label, c, th0) in carriers(a) {
            let k = c.conic().unwrap();
            let kind = label.split(' ').next().unwrap().to_string();
            for (pl, f, ex) in polys(&k, a, th0) {
                for t in thetas(th0) {
                    let j = f.jet_at(t);
                    let e = ex(t);
                    for n in 0..4 {
                        let diff = D::f(j[n].value).sub(&e[n]).abs_f64();
                        let r = if diff == 0.0 { 0.0 } else { diff / j[n].error };
                        note(&mut m, format!("{kind:8} {pl:10} a={a:e} d{n}"), r);
                        if r > 1.0 && m.get(&format!("{kind:8} {pl:10} a={a:e} d{n}")).unwrap().fails <= 1 {
                            println!("FAIL {label} {pl} a={a:e} d{n} θ={t:e}: diff {diff:e} err {:e} val {:e}", j[n].error, j[n].value);
                        }
                    }
                }
            }
        }
    }
    for (k, w) in &m {
        if w.ratio > 0.25 {
            println!("{k}: worst {:.3} fails {}/{}", w.ratio, w.fails, w.n);
        }
    }
    let fails: usize = m.values().map(|w| w.fails).sum();
    println!("total fails {fails}");
}

fn samples(t0: f64, t1: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| t0 + (t1 - t0) * i as f64 / n as f64).collect()
}

/// **Claim 2 (range, derivative_over) and the whole-turn readings.**
#[test]
fn probe_ranges() {
    let mut m = BTreeMap::new();
    for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
        for (label, c, th0) in carriers(a) {
            let k = c.conic().unwrap();
            let kind = label.split(' ').next().unwrap().to_string();
            for (pl, f, ex) in polys(&k, a, th0) {
                for w in [1e-6, 1e-3, 0.1, 1.0, 3.0] {
                    for off in [0.0, 0.7 * w, 1.3] {
                        let (t0, t1) = (th0 + off - w, th0 + off + w);
                        let (lo, hi) = f.range_over((t0, t1));
                        let bd: Vec<f64> = (1..=4).map(|n| f.derivative_over(n, (t0, t1))).collect();
                        for t in samples(t0, t1, 24) {
                            let e = ex(t);
                            let x = e[0].to_f64();
                            // ratio: how far past the range, over the range's width
                            let past = (lo - x).max(x - hi);
                            let r = if past > 0.0 { 1.0 + past / (hi - lo).max(f64::MIN_POSITIVE) } else { 0.0 };
                            note(&mut m, format!("{kind:8} {pl:10} a={a:e} range"), r);
                            if r > 1.0 {
                                println!("RANGE {label} {pl} a={a:e} w={w:e} off {off}: exact {x:e} outside [{lo:e},{hi:e}]");
                            }
                            for n in 1..=4 {
                                let r = e[n].abs_f64() / bd[n - 1];
                                note(&mut m, format!("{kind:8} {pl:10} a={a:e} dover{n}"), r);
                                if r > 1.0 {
                                    println!("DOVER {label} {pl} a={a:e} w={w:e} n={n}: |F^n| {:e} > {:e}", e[n].abs_f64(), bd[n - 1]);
                                }
                            }
                        }
                    }
                }
                // whole turn
                let (lo, hi) = f.range_over_turn();
                let db: Vec<f64> = (0..=4).map(|n| f.derivative_bound(n)).collect();
                let mut ts = samples(-std::f64::consts::PI, std::f64::consts::PI, 256);
                ts.extend(thetas(th0));
                for t in ts {
                    let e = ex(t);
                    let x = e[0].to_f64();
                    if x < lo || x > hi {
                        note(&mut m, format!("{kind:8} {pl:10} a={a:e} turn"), 2.0);
                        println!("TURN {label} {pl} a={a:e}: exact {x:e} outside [{lo:e},{hi:e}]");
                    } else {
                        note(&mut m, format!("{kind:8} {pl:10} a={a:e} turn"), 0.0);
                    }
                    for n in 0..=4 {
                        let r = e[n].abs_f64() / db[n];
                        note(&mut m, format!("{kind:8} {pl:10} a={a:e} dbound{n}"), r);
                        if r > 1.0 {
                            println!("DBOUND {label} {pl} a={a:e} n={n} θ={t}: {:e} > {:e}", e[n].abs_f64(), db[n]);
                        }
                    }
                }
            }
        }
    }
    for (k, w) in &m {
        if w.ratio > 0.9 {
            println!("{k}: worst {:.3} fails {}/{}", w.ratio, w.fails, w.n);
        }
    }
    let fails: usize = m.values().map(|w| w.fails).sum();
    println!("total fails {fails}");
}

/// **Claim 12: split_second's remainder and the zero lane's extremes.**
/// F (degree two, a sphere form `|P − o|² − r²`) against its first degree
/// as the zero lane reads it: the exact F's min and max over the turn lie
/// within `extremes_rounded ± (error + rest)`, and pointwise
/// `|F − F1| ≤ rest + F1's coefficient bounds`.
#[test]
fn probe_split_second() {
    let mut worst_point = 0.0f64;
    let mut worst_ext = 0.0f64;
    let mut worst_tight = f64::INFINITY;
    for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
        for (label, c, th0) in carriers(a) {
            let k = c.conic().unwrap();
            for (pl, f, ex) in polys(&k, a, th0) {
                if f.degree() != 2 {
                    continue;
                }
                let r2 = 0.49 * a.min(1.0).powi(2);
                let f = f.plus(geom_core::Rounded::exact(-r2));
                let (first, amp, rest) = f.split_second();
                let (ks, ss) = super::super::turn_sups(f.held);
                let ferr = first.c[0][0].error + first.c[1][0].error * ks + first.c[0][1].error * ss;
                let (lo, hi) = first.extremes_rounded();
                let lane = lo.error.max(hi.error) + rest;
                let mut mn = f64::INFINITY;
                let mut mx = f64::NEG_INFINITY;
                let mut maxrem = 0.0f64;
                for t in samples(-std::f64::consts::PI, std::f64::consts::PI, 2048)
                    .into_iter()
                    .chain(thetas(th0))
                {
                    let e = ex(t)[0].sub(&D::f(r2));
                    let f1 = exact_of_values(&first, t)[0].clone();
                    let rem = e.sub(&f1).abs_f64();
                    maxrem = maxrem.max(rem);
                    let r = rem / (rest + ferr);
                    if r > worst_point {
                        worst_point = r;
                    }
                    if r > 1.0 {
                        println!("REM {label} {pl} a={a:e} θ={t}: {rem:e} > rest {rest:e} + {ferr:e}");
                    }
                    let x = e.to_f64();
                    mn = mn.min(x);
                    mx = mx.max(x);
                }
                let _ = amp;
                if rest > 0.0 && maxrem > 0.0 {
                    worst_tight = worst_tight.min(maxrem / rest);
                }
                // the sampled min/max can only be above/below the true; check the side sampling can falsify
                let r_lo = (lo.value - lane - mn).max(0.0);
                let r_hi = (mx - (hi.value + lane)).max(0.0);
                // the side sampling cannot falsify (true min below sampled), at least not falsified
                if r_lo > 0.0 || r_hi > 0.0 {
                    println!("EXT {label} {pl} a={a:e}: lo {:e}±{lane:e} vs sampled min {mn:e}; hi {:e} vs max {mx:e}", lo.value, hi.value);
                    worst_ext = worst_ext.max(1.0);
                }
                // the other side: sampled min must not be below lo − lane by construction above; also
                // sampled min ≤ lo + lane (true min ≤ sampled min) is necessary
                if mn > lo.value + lane * 1.0 + 1e-300 && (mn - lo.value) > 1e-3 * (lane + mn.abs()) {
                    // only a hint: the sampled min sits above the stated lo's band
                    println!("EXT-HI? {label} {pl} a={a:e}: sampled min {mn:e} above lo {:e} + lane {lane:e}", lo.value);
                }
            }
        }
    }
    println!("pointwise remainder worst ratio {worst_point:.3}; extremes falsified {worst_ext}; least maxrem/rest {worst_tight:.3e}");
}

/// **Claim 1: Position::point_at against the evaluators**, bits.
#[test]
fn probe_point_bits() {
    let mut mism = BTreeMap::<String, (usize, usize)>::new();
    for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
        for (label, c, th0) in carriers(a) {
            let k = c.conic().unwrap();
            let kind = label.split(' ').next().unwrap().to_string();
            for t in thetas(th0) {
                let (p, q) = (k.position().point_at(t), k.point_at(t));
                let same = p.x.to_bits() == q.x.to_bits() && p.y.to_bits() == q.y.to_bits() && p.z.to_bits() == q.z.to_bits();
                let e = mism.entry(kind.clone()).or_default();
                e.1 += 1;
                if !same {
                    e.0 += 1;
                }
            }
        }
    }
    println!("point bit mismatches (mismatch, total) per kind: {mism:?}");
}

/// **Claim 10/11: Position::height on an admitted skewed frame**, exact
/// oracle of the stated point, leans 0..32u, centre- and arc-held,
/// a 1..1e9.
#[test]
fn probe_height_skew() {
    let u = f64::EPSILON / 2.0;
    let mut worst = 0.0f64;
    let mut tight = Vec::new();
    for lean in [0.0, 4.0, 8.0, 16.0, 20.0, 24.0, 28.0, 32.0, 40.0, 64.0] {
        for (seam, axis) in [
            (Vec3::new(1.0, 0.0, lean * u), Vec3::unit_z()),
            (Vec3::new(1.0, lean * u, 0.0), Vec3::new(lean * u, 0.0, 1.0)),
            (Vec3::new(2.0 / 3.0, -1.0 / 3.0 + lean * u, 2.0 / 3.0), Vec3::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0 + lean * u)),
        ] {
            let Some(frame) = Frame::admitted(Point3::new(3.0, -2.0, 1.0), axis, seam) else {
                println!("lean {lean}u not admitted ({seam:?}, {axis:?})");
                continue;
            };
            for a in [1.0, 1e3, 1e6, 1e9] {
                let conics: Vec<(String, Box<dyn Conic<f64>>)> = vec![
                    ("circle".into(), Box::new(crate::curves::conic::Circle::new(frame, Size::fixture(a)))),
                    ("cell".into(), Box::new(Ellipse::new(frame, Size::fixture(a), Size::fixture(0.3 * a)))),
                    ("arc".into(), Box::new(Ellipse::anchored_on(frame, Size::fixture(a), Size::fixture(0.3 * a)))),
                ];
                for (lab, k) in conics {
                    let p = k.position();
                    for n in [Vec3::unit_z(), Vec3::new(0.3, 0.1, 1.0).normalize(), Vec3::new(1.0, 0.2, 0.01).normalize()] {
                        let o = Point3::new(1.0, 1.0, -0.5);
                        let h = p.height(o, n);
                        let mut wr = 0.0f64;
                        for i in 0..40 {
                            let t = -3.1 + f64::from(i) * 0.155;
                            let got = h.value_at(t);
                            let e = exact_height(&p, o, n, t)[0].clone();
                            let d = D::f(got.value).sub(&e).abs_f64();
                            let r = d / got.error;
                            wr = wr.max(r);
                        }
                        if wr > 1.0 {
                            println!("SKEW-FAIL lean {lean}u {lab} a={a:e} n={n:?}: ratio {wr:.3}");
                        }
                        worst = worst.max(wr);
                        if lean == 0.0 || lean == 28.0 {
                            tight.push((lean, lab.clone(), a, wr));
                        }
                    }
                }
            }
        }
    }
    println!("worst ratio {worst:.3}");
    for t in tight.iter().filter(|t| t.2 == 1e6) {
        println!("  lean {}u {} a={:e}: used {:.3} of the bound", t.0, t.1, t.2, t.3);
    }
}

/// **Claim 10: the height's bound in units of u·a, at a point.**
#[test]
fn probe_height_bound_scale() {
    let u = f64::EPSILON / 2.0;
    for a in [1e2, 1e4, 1e6] {
        for (label, c, th0) in carriers(a).into_iter().filter(|x| x.0.contains("f1")) {
            let k = c.conic().unwrap();
            let p = k.position();
            let n = Vec3::new(0.3, 0.1, 1.0).normalize();
            let o = k.point_at(th0) + Vec3::new(0.1, 0.2, 0.3);
            let h = p.height(o, n);
            let mut mx = 0.0f64;
            let mut used = 0.0f64;
            for i in 0..32 {
                let t = th0 + (f64::from(i) - 16.0) * 0.01;
                let j = h.value_at(t);
                mx = mx.max(j.error);
                let e = exact_height(&p, o, n, t)[0].clone();
                used = used.max(D::f(j.value).sub(&e).abs_f64());
            }
            println!("{label:28} a={a:e}: bound {:.1} u·a, actual err {:.2} u·a", mx / (u * a), used / (u * a));
        }
    }
}

/// **Claim 2 at Interval**: the exact value (the f64 scalar's sines) lies
/// in `value ± error` read at `Interval`; a miss of an ulp's share is the
/// sines' (an Interval sine encloses the true one), reported apart.
#[test]
fn probe_jet_bounds_interval() {
    use geom_core::{Bounds, Interval};
    let mut worst = 0.0f64;
    let mut n = 0usize;
    for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
        for (label, c, th0) in carriers(a) {
            let k = c.conic().unwrap();
            let ci = c.map_scalar(geom_core::lift::Embed);
            let ki = ci.conic().unwrap();
            let p = k.position();
            let pi = ki.position();
            let base = k.point_at(th0);
            let o = base + Vec3::new(0.31, -0.22, 0.17) * a.min(1.0);
            let oi = Point3::new(Interval::from_f64(o.x), Interval::from_f64(o.y), Interval::from_f64(o.z));
            let nn = Vec3::new(0.3, 0.1, 1.0).normalize();
            let ni = Vec3::new(Interval::from_f64(nn.x), Interval::from_f64(nn.y), Interval::from_f64(nn.z));
            let polys: Vec<(&str, ConicPoly<Interval>, Box<dyn Fn(f64) -> J>)> = vec![
                ("sq", pi.squared_distance(oi, None), Box::new(move |t| exact_sq(&p, o, None, t))),
                ("height", pi.height(oi, ni), Box::new(move |t| exact_height(&p, o, nn, t))),
                ("sq^2", pi.squared_distance(oi, None).square(), Box::new(move |t| { let e = exact_sq(&p, o, None, t); jmul(&e, &e) })),
            ];
            for (pl, f, ex) in polys {
                for t in thetas(th0) {
                    let j = f.jet_at(Interval::from_f64(t));
                    let e = ex(t);
                    for d in 0..4 {
                        let x = e[d].to_f64();
                        let (lo, hi) = (j[d].value.lo() - j[d].error.hi(), j[d].value.hi() + j[d].error.hi());
                        let half = 0.5 * (hi - lo);
                        let past = (lo - x).max(x - hi).max(0.0);
                        let r = if half > 0.0 { past / half } else if past > 0.0 { f64::INFINITY } else { 0.0 };
                        n += 1;
                        if r > worst { worst = r; }
                        if past > 0.0 {
                            println!("IVMISS {label} {pl} a={a:e} d{d} θ={t:e}: exact {x:e} past [{lo:e},{hi:e}] by {past:e}");
                        }
                    }
                }
            }
        }
    }
    println!("interval: {n} readings, worst excess/halfwidth {worst:e}");
}
