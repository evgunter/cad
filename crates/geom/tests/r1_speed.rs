//! Review probe: stretch speed and curvature bounds against dense sampling.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::num::NonZeroUsize;
use geom::carrier_speed::{curvature_hi_over, speed_between, speed_range};
use geom::{Curve3, NurbsCurve3};
use geom_core::{Interval, Point3, Real, spline::Knots, test_support::RawEnds};
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lg(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
}
#[test]
fn sweep() {
    let mut g = R(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E3779B97F4A7C15));
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
    let (mut bad_lo, mut bad_hi, mut bad_k, mut wider, mut runs, mut iv_bad, mut looser) = (0, 0, 0, 0, 0, 0, 0);
    let mut tight = 0f64; let mut wr = [(0, 0f64, 0, 0); 3];
    for case in 0..n {
        let p = 1 + g.n(4);
        let inner = g.n(6);
        let k0 = if g.u() < 0.3 { -g.lg(-3., 3.) } else { g.r(-1., 1.) };
        let mut at = k0;
        let nz = |k: usize| NonZeroUsize::new(k).unwrap();
        let mut runs_k = vec![(at, nz(p + 1))];
        for _ in 0..inner { at += g.lg(-2., 2.); runs_k.push((at, nz(1 + g.n(p)))); }
        at += g.lg(-2., 2.);
        runs_k.push((at, nz(p + 1)));
        let count: usize = runs_k.iter().map(|r| r.1.get()).sum::<usize>() - p - 1;
        let size = g.lg(-3., 2.);
        let ctl: Vec<Point3<f64>> = (0..count).map(|_| Point3::new(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.))).map(|q| Point3::new(q.x * size, q.y * size, q.z * size)).collect();
        let w: Vec<f64> = match case % 3 { 0 => vec![1.; count], 1 => (0..count).map(|_| g.lg(-0.5, 0.5)).collect(), _ => (0..count).map(|_| g.lg(-4., 4.)).collect() };
        let Ok(k) = Knots::new(runs_k.clone(), p) else { continue };
        let Ok(nc) = NurbsCurve3::new(k, ctl, w) else { continue };
        let ivc = Curve3::Nurbs(std::sync::Arc::new(nc.fixture_at(Interval::from_f64)));
        let cv = Curve3::Nurbs(std::sync::Arc::new(nc));
        let knots: Vec<f64> = runs_k.iter().map(|r| r.0).collect();
        let (lo, hi) = (knots[0], at);
        let whole = speed_range(&cv);
        for _ in 0..6 {
            let pick = |g: &mut R| match g.n(4) { 0 => knots[g.n(knots.len())], 1 => { let i = g.n(knots.len()); (knots[i] + if g.u() < 0.5 { 1. } else { -1. } * (hi - lo) * g.lg(-16., -8.)).clamp(lo, hi) }, 2 => lo - (hi - lo) * g.u(), _ => g.r(lo, hi) };
            let (a, b) = (pick(&mut g), pick(&mut g));
            let (inf, sup) = speed_between(&cv, a, b);
            let kap = curvature_hi_over(&cv, (a.min(b), a.max(b)));
            let (iinf, isup) = speed_between(&ivc, Interval::from_f64(a), Interval::from_f64(b));
            let ikap = curvature_hi_over(&ivc, (Interval::from_f64(a.min(b)), Interval::from_f64(a.max(b))));
            let (x, y) = (a.min(b).max(lo), a.max(b).min(hi));
            if x > y { continue; }
            runs += 1;
            if inf.get() < whole.0.get() * (1. - 1e-12) || sup.get() > whole.1.get() * (1. + 1e-12) { wider += 1; let r = sup.get() / whole.1.get(); let l = inf.get() / whole.0.get(); let e = &mut wr[case % 3]; e.0 += 1; e.1 = e.1.max(r); if l < 1. - 1e-12 { e.2 += 1; } if r > 1.05 && e.3 < 2 { e.3 += 1; println!("WIDER weights-class {} p{p} sup {:e} whole sup {:e} ratio {r} knots {runs_k:?} run ({a},{b})", case % 3, sup.get(), whole.1.get()); } }
            let (mut mn, mut mx) = (f64::INFINITY, 0f64);
            for i in 0..=200 {
                let t = x + (y - x) * (i as f64 + 0.5) / 201.; if t <= x || t >= y { continue; } let ie = match &ivc { Curve3::Nurbs(n) => n.ders(Interval::from_f64(t)), _ => unreachable!() }; let isp = ie.1.norm();
                let (_, d1, d2) = match &cv { Curve3::Nurbs(n) => n.ders(t), _ => unreachable!() };
                let sp = d1.norm(); mn = mn.min(sp); mx = mx.max(sp);
                let ka = d1.cross(d2).norm() / sp.powi(3);
                // roundoff of the sampled value itself
                let tolr = 1e-9;
                if sp < inf.get() * (1. - tolr) - 1e-11 * whole.1.get() { bad_lo += 1; if bad_lo < 5 { println!("LOW case {case} p{p} t {t} run ({a},{b}) sp {sp:e} inf {:e} knots {runs_k:?}", inf.get()); } }
                if sp > sup.get() * (1. + tolr) { if isp.hi() > sup.get() && isp.lo() <= sup.get() { continue; } bad_hi += 1; if bad_hi < 5 { println!("HIGH case {case} p{p} t {t} run ({a},{b}) sp {sp:e} sup {:e} knots {runs_k:?}", sup.get()); } }
                if ka.is_finite() && ka > kap * (1. + 1e-6) && sp > 1e-6 * whole.1.get() { bad_k += 1; if bad_k < 5 { println!("KAPPA case {case} p{p} t {t} run ({a},{b}) k {ka:e} hi {kap:e} inf {:e} sup {:e} sp {sp:e} knots {runs_k:?}", inf.get(), sup.get()); } }
                if isp.hi() < iinf.get().lo() || isp.lo() > isup.get().hi() || (ka.is_finite() && ka > ikap.hi() * (1. + 1e-6) && sp > 1e-6 * whole.1.get()) { iv_bad += 1; if iv_bad < 6 { println!("IV case {case} p{p} t {t} run ({a},{b}) isp {isp:?} in {iinf:?} {isup:?} ka {ka:e} hi {:e} knots {runs_k:?}", ikap.hi()); } }
            }
            if x < y { tight = tight.max(sup.get() / mx.max(1e-300)); if sup.get() > 1e3 * mx { looser += 1; } }
        }
    }
    println!("wider by weight class (count, worst sup ratio, inf below whole): {wr:?}"); println!("runs {runs} low {bad_lo} high {bad_hi} kappa {bad_k} interval {iv_bad} wider-than-whole {wider}; loosest sup ratio {tight:e}, over 1e3: {looser}");
    assert!(bad_lo + bad_hi + bad_k + iv_bad + wider == 0);
}
