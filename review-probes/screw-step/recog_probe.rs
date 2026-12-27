//! Review probe: which walls are promoted, one line each, for two trees.
#![allow(clippy::all, clippy::pedantic, warnings)]
use super::*;
use geom_core::spline::KnotVector;
use std::f64::consts::{PI, TAU};

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    fn f(&mut self) -> f64 { (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn n(&mut self, n: usize) -> usize { (self.u() % n as u64) as usize }
}

/// An arc about zero from `a0` over `sweep` in `n` conic spans, whose shoulder
/// weights are unevenly spread by `skew` (a projective reparametrisation).
fn arc(a0: f64, sweep: f64, n: usize, skew: f64) -> (Vec<([f64; 2], f64)>, Vec<f64>) {
    let h = sweep / n as f64 / 2.0;
    let mut pts = vec![];
    for i in 0..=2 * n {
        let a = a0 + i as f64 * h;
        // each span reparametrised: weights (1, c·s, s²)
        if i % 2 == 0 { pts.push(([a.cos(), a.sin()], skew.powi(i as i32))); }
        else { pts.push(([a.cos() / h.cos(), a.sin() / h.cos()], h.cos() * skew.powi(i as i32))); }
    }
    let mut k = vec![0.0; 3];
    for i in 1..n { k.extend([i as f64; 2]); }
    k.extend([n as f64; 3]);
    (pts, k)
}

#[test]
fn rv_recognize() {
    let runs: usize = std::env::var("RV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(1500);
    for run in 0..runs {
        let mut r = Rng(31_000_003 + run as u64);
        let eps = [1e-9, 1e-6, 1.37e-12][r.n(3)];
        let file = crate::interpret::FileBand::test(eps);
        let scale = 10f64.powf(r.r(-3.0, 1.0));
        let kind = r.n(4);
        let a0 = r.r(-7.0, 7.0);
        let over = ([0.0, 0.3, -0.3, 0.9, 3.0, 30.0, 1e4, -30.0][r.n(8)] * eps).clamp(-0.5 * scale, 0.5 * scale);
        let (whole, sweep) = match r.n(4) { 0 => (0, r.r(0.2, 6.2)), 1 => (1, TAU), 2 => (2, TAU + over / scale), _ => (3, r.r(TAU + 0.1, 5.0 * PI)) };
        let n = ((sweep / 2.5).ceil() as usize).max(1) + r.n(4);
        let skew = if r.n(3) == 0 { 10f64.powf(r.r(-0.4, 0.4) / n as f64) } else { 1.0 };
        let (round, kr) = arc(a0, sweep, n, skew);
        // the generator: a line (cylinder, cone) or an arc (ball, torus), (radius, height)
        let (gen_, kg, dg): (Vec<([f64; 2], f64)>, Vec<f64>, usize) = match kind {
            0 => (vec![([1.0, 0.0], 1.0), ([1.0, r.r(0.2, 3.0)], 1.0)], vec![0.0, 0.0, 1.0, 1.0], 1),
            1 => (vec![([1.0, 0.0], 1.0), ([r.r(0.0, 0.8) * (r.n(4) != 0) as u8 as f64, r.r(0.5, 2.0)], 1.0)], vec![0.0, 0.0, 1.0, 1.0], 1),
            2 => { let whole = r.n(2) == 0; let (a, b) = if whole { (-PI / 2.0, PI / 2.0) } else { let a = r.r(-1.5, 0.5); (a, a + r.r(0.4, 1.0)) };
                let (g, k) = arc(a, b - a, 2, 1.0); (g.into_iter().map(|([x, y], w)| ([x, y], w)).collect(), k, 2) }
            _ => { let m = r.r(1.3, 4.0); let tw = r.n(3); let s = match tw { 0 => TAU, 1 => TAU + over / scale, _ => r.r(0.5, 6.0) }; let (g, k) = arc(r.r(-4.0, 4.0), s, 4, 1.0); (g.into_iter().map(|([x, y], w)| ([m + x, y], w)).collect(), k, 2) }
        };
        let (d0, d1) = (r.r(0.0, TAU), r.r(-1.0, 1.0));
        let posed = r.n(2) == 0;
        let shift = if posed { [r.r(-5.0, 5.0), r.r(-5.0, 5.0), r.r(-5.0, 5.0)] } else { [0.0; 3] };
        let turn = |p: [f64; 3]| { if !posed { return p; } let (s, c) = d0.sin_cos(); let q = [c * p[0] - s * p[1], s * p[0] + c * p[1], p[2]]; let (s, c) = d1.sin_cos(); [q[0], c * q[1] - s * q[2], s * q[1] + c * q[2]] };
        let (mut pts, mut ws) = (vec![], vec![]);
        for ([c, s], w) in &round { for ([rad, h], wg) in &gen_ {
            let p = turn([scale * rad * c, scale * rad * s, scale * h]);
            pts.push(Point3::new(p[0] + shift[0], p[1] + shift[1], p[2] + shift[2])); ws.push(w * wg);
        } }
        let net = NurbsSurface::new(KnotVector::clamped(kr, 2).unwrap(), KnotVector::clamped(kg, dg).unwrap(), pts, ws).unwrap();
        for (way, net) in [("u", net.clone()), ("v", net.transposed())] {
            let t = std::time::Instant::now();
            let got = match recognize(&net, file) { Recognition::Promoted { kind, .. } => format!("{kind:?}"), Recognition::StaysNurbs => "nurbs".into(), Recognition::IllConditioned { kind, .. } => format!("ill {kind:?}") };
            println!("RECOG {run} {way} want {} {got} | round {} over {:.1} eps {eps} scale {scale:.2e} n {n} skew {skew:.2} posed {posed}", ["Cylinder", "Cone", "Sphere", "Torus"][kind], ["part", "whole", "whole+-", "more"][whole], over / eps);
            let _ = t;
        }
    }
}
