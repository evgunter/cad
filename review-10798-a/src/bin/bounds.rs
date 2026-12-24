//! Claim 1 and 2: the bounds over a run against dense samples of it.
use geom::carrier_speed::{accel_hi_over, curvature_hi, curvature_hi_over, speed_inf_between, speed_range, speed_sup_between};
use geom::{Curve3, NurbsCurve3, ParamSide};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Dual64, Interval, Point3, Real, SpanLocate};
use std::sync::Arc;
use test_utils::fuzz::Rng;

struct Net { knots: Vec<f64>, p: usize, pts: Vec<[f64; 3]>, w: Vec<f64> }

fn net(r: &mut Rng, wspread: f64) -> Net {
    let p = 1 + r.below(5);
    let breaks = 1 + r.below(7);
    let mut b = vec![match r.below(4) { 0 => 0.0, 1 => r.range(-5.0, 5.0), 2 => -1000.0, _ => -r.unit() }];
    for _ in 0..breaks { let step = if r.below(3) == 0 { r.log_uniform(1e-5, 1e2) } else { r.range(0.1, 1.0) }; b.push(b[b.len() - 1] + step); }
    let mut knots = vec![b[0]; p + 1];
    for &x in &b[1..breaks] { let m = 1 + if r.below(2) == 0 { r.below(p) } else { 0 }; knots.extend(vec![x; m]); }
    knots.extend(vec![b[breaks]; p + 1]);
    // half of them run back on negated knots
    if r.below(3) == 0 { knots = knots.iter().rev().map(|k| -k).collect(); }
    let n = knots.len() - p - 1;
    let scale = r.log_uniform(1e-3, 1e3);
    let kind = r.below(4);
    let mut at = [0.0; 3];
    let pts = (0..n).map(|i| {
        match kind {
            0 => [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)].map(|x| x * scale),
            1 => { // a near-zero control leg now and then
                let s = if r.below(4) == 0 { 1e-9 } else { 1.0 };
                for x in &mut at { *x += s * r.range(-0.3, 1.0); } at.map(|x| x * scale) }
            2 => [i as f64, (i * i) as f64, 0.0],
            _ => { let s = r.log_uniform(1e-3, 1e3); at[0] += s; at[1] += s * r.range(-0.4, 0.4); at }
        }
    }).collect();
    let w = (0..n).map(|_| if wspread == 1.0 { 1.0 } else { r.log_uniform(1.0 / wspread, wspread) }).collect();
    Net { knots, p, pts, w }
}

fn build<T: Real + SpanLocate>(n: &Net, f: impl Fn(f64) -> T, g: impl Fn(f64) -> T) -> Option<Curve3<T>> {
    let k: Knots<f64> = KnotVector::clamped(n.knots.clone(), n.p).ok()?.into();
    let pts = n.pts.iter().map(|q| Point3::new(g(q[0]), g(q[1]), g(q[2]))).collect();
    Some(Curve3::Nurbs(Arc::new(NurbsCurve3::new(k.fixture_at(&f), pts, n.w.iter().map(|&w| f(w)).collect()).ok()?)))
}

fn nudge(x: f64, k: i64) -> f64 { let mut y = x; for _ in 0..k.abs() { y = if k > 0 { y.next_up() } else { y.next_down() } } y }

fn main() {
    let count: usize = std::env::args().nth(1).map_or(20000, |s| s.parse().unwrap());
    let seed: u64 = std::env::args().nth(2).map_or(1, |s| s.parse().unwrap());
    let mut bad = std::collections::BTreeMap::<String, (usize, f64)>::new();
    let mut tight: Vec<[f64; 4]> = vec![];
    let (mut runs, mut finite_k, mut finite_k_main, mut nan_k, mut iv, mut ivk) = (0, 0, 0, 0, 0, 0);
    for case in 0..count {
        let mut r = Rng::from_seed(seed.wrapping_mul(0x9e3779b97f4a7c15) ^ case as u64);
        let spread = [1.0, 2.0, 1e3][r.below(3)];
        let n = net(&mut r, spread);
        let Some(c) = build::<f64>(&n, |x| x, |x| x) else { continue };
        let ci = build::<Interval>(&n, Interval::from_f64, Interval::from_f64).unwrap();
        let cd = build::<Dual64>(&n, |x| Dual64::new(x, 0.0), |x| Dual64::new(x, 1.0)).unwrap();
        let (lo, hi) = (n.knots[0], n.knots[n.knots.len() - 1]);
        let mut b = n.knots.clone(); b.dedup();
        let (whole_inf, _) = speed_range(&c);
        let ka = curvature_hi(&c);
        for _ in 0..6 {
            let end = |r: &mut Rng| match r.below(6) {
                0 => b[r.below(b.len())],
                1 => { let k = b[r.below(b.len())]; let d = r.below(7) as i64 - 3; nudge(k, d) }
                2 => lo - r.unit() * (hi - lo),
                3 => hi + r.unit() * (hi - lo),
                _ => r.range(lo, hi),
            };
            let (a, z) = (end(&mut r), if r.below(12) == 0 { f64::NAN } else { end(&mut r) });
            let z = if z.is_nan() { a } else { z };
            let (l, h) = (a.min(z).max(lo), a.max(z).min(hi));
            runs += 1;
            let (inf, sup) = (speed_inf_between(&c, a, z).get(), speed_sup_between(&c, a, z).get());
            let kap = curvature_hi_over(&c, (a.min(z), a.max(z)));
            let krev = curvature_hi_over(&c, (a.max(z), a.min(z)));
            let acc = accel_hi_over(&c, (a.min(z), a.max(z)));
            let p = Interval::from_f64;
            let (iinf, isup) = (speed_inf_between(&ci, p(a), p(z)).get(), speed_sup_between(&ci, p(a), p(z)).get());
            let ikap = curvature_hi_over(&ci, (p(a.min(z)), p(a.max(z))));
            let (dinf, dkap) = (speed_inf_between(&cd, Dual64::constant(a), Dual64::constant(z)).get(), curvature_hi_over(&cd, (Dual64::constant(a.min(z)), Dual64::constant(a.max(z)))));
            if dinf.value.to_bits() != inf.to_bits() && !(inf.is_nan() && dinf.value.is_nan()) { bad.entry("dual inf".into()).or_default().0 += 1; }
            if dkap.value.to_bits() != kap.to_bits() && !(kap.is_nan() && dkap.value.is_nan()) { bad.entry("dual kappa".into()).or_default().0 += 1; }
            if kap.is_nan() { nan_k += 1 } else if kap.is_finite() { finite_k += 1 }
            if (acc / whole_inf.get().max(0.0).powi(2)).is_finite() { finite_k_main += 1 }
            if !(l <= h) { continue }
            // Samples in interval arithmetic: `lo`/`hi` of speed and curvature
            // there, so a violation counted is one proved of the exact curve.
            let (mut smin, mut smax, mut kmax) = (f64::INFINITY, 0.0f64, 0.0f64);
            let mut see = |d1: geom_core::Vec3<Interval>, d2: Option<geom_core::Vec3<Interval>>| {
                let v = d1.norm(); let Some(e) = v.structure_ends() else { return };
                smin = smin.min(e.hi()); smax = smax.max(e.lo());
                if let Some(d2) = d2 && e.lo() > 0.0 && let Some(k) = (d1.cross(d2).norm() / v.powi(3)).structure_ends() { kmax = kmax.max(k.lo()); }
            };
            let m = 40;
            for i in 0..=m {
                let t = if i == m { h } else { l + (h - l) * i as f64 / m as f64 };
                if t < l || t > h { continue }
                let at = p(t);
                if b.contains(&t) {
                    if l < h && t != h { see(ci.ders1_from(at, ParamSide::Above).1, None); }
                    if l < h && t != l { see(ci.ders1_from(at, ParamSide::Below).1, None); }
                } else { see(ci.deriv(at), Some(ci.deriv2(at))); }
            }
            let mut chk = |name: &str, said: f64, truth: f64, up: bool, tol: f64| { let ex = if up { truth / said - 1.0 } else { said / truth - 1.0 };
                if said.is_finite() && ex > tol { let e = bad.entry(format!("{name} w{spread}")).or_default(); e.0 += 1; e.1 = e.1.max(ex);
                if e.0 <= 2 { eprintln!("{name} case {case} p {} knots {:?} w {:?} run {a:e} {z:e} speed [{smin:e},{smax:e}] kappa {kmax:e} said {inf:e} {sup:e} {kap:e} I {iinf:?} {isup:?} {ikap:?}", n.p, n.knots, n.w); } } };
            // f64: past its rounding, 1e-9; Interval: at all.
            chk("inf", inf, smin, false, 1e-9); chk("sup", sup, smax, true, 1e-9);
            chk("kappa", kap, kmax, true, 1e-9); chk("kappa rev", krev, kmax, true, 1e-9);
            iv += 1;
            if let Some(e) = iinf.structure_ends() { chk("I inf", e.lo(), smin, false, 0.0); }
            if let Some(e) = isup.structure_ends() { chk("I sup", e.hi(), smax, true, 0.0); }
            if let Some(e) = ikap.structure_ends() { if e.hi().is_finite() { ivk += 1; } chk("I kappa", e.hi(), kmax, true, 0.0); }
            // A wide run in parameter: every member of [a - d, a + d] to [z - d, z + d].
            let d = 0.05 * (hi - lo) * r.unit(); let wide = |x: f64| Interval::from_bounds(x - d, x + d);
            let (x, y) = (a.min(z), a.max(z));
            if let Some(e) = curvature_hi_over(&ci, (wide(x), wide(y))).structure_ends() { chk("I wide kappa", e.hi(), kmax, true, 0.0); }
            if let Some(e) = speed_inf_between(&ci, wide(a), wide(z)).get().structure_ends() { chk("I wide inf", e.lo(), smin, false, 0.0); }
            if let Some(e) = speed_sup_between(&ci, wide(a), wide(z)).get().structure_ends() { chk("I wide sup", e.hi(), smax, true, 0.0); }
            if kmax > 0.0 && l < h { tight.push([smin / inf, sup / smax, kap / kmax, ka / kmax]); }
        }
    }
    println!("runs {runs}, finite kappa {finite_k} (run's accel over whole floor: {finite_k_main}), NaN {nan_k}; Interval runs {iv}, finite kappa {ivk}");
    println!("violations {bad:#?}");
    for (j, name) in ["speed least/inf", "sup/greatest", "kappa/true", "whole kappa/true"].iter().enumerate() {
        let mut v: Vec<f64> = tight.iter().map(|t| t[j]).filter(|x| !x.is_nan()).collect(); v.sort_by(f64::total_cmp);
        let q = |f: f64| v[((v.len() - 1) as f64 * f) as usize];
        println!("{name}: n {} p10 {:.3} p50 {:.3} p90 {:.3} max {:.3e}", v.len(), q(0.1), q(0.5), q(0.9), q(1.0));
    }
}
