//! Review probe: what a walk of two long splines costs where it does not settle.
#![allow(clippy::all, clippy::pedantic, warnings)]
use crate::curve_pair::Span;
use geom::Curve3;
use geom_core::{Band, Interval, Point3, Tol};
use geom_core::spline::KnotVector;

fn spline(p: usize, mult: usize, pts: Vec<Point3<f64>>) -> (Curve3<f64>, f64) {
    let n = pts.len();
    // inner knots each `mult` times
    let inner = n - p - 1;
    let mut k = vec![0.0; p + 1];
    let mut t = 0.0;
    let mut left = inner;
    while left > 0 { t += 1.0; let m = mult.min(left); k.extend(std::iter::repeat_n(t, m)); left -= m; }
    t += 1.0;
    k.extend(std::iter::repeat_n(t, p + 1));
    let kv = KnotVector::clamped(k, p).unwrap();
    (Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(kv, pts, vec![1.0; n]).unwrap())), t)
}

fn run(what: &str, a: &(Curve3<f64>, f64), b: &(Curve3<f64>, f64), sa: (f64, f64), sb: (f64, f64)) {
    let band = Band::linear(Tol::witness()).unwrap();
    let t = std::time::Instant::now();
    let r = super::meet(&Span::new(&a.0, sa), &Span::new(&b.0, sb), band);
    let s = match &r { Ok(m) => format!("ok {} points shared {}", m.points.len(), m.shared.is_some()), Err(e) => format!("{:?} found {}", e.fault, e.found.len()) };
    println!("WALK {what}: {:.3} s, {}", t.elapsed().as_secs_f64(), &s[..s.len().min(200)]);
}

#[test]
fn rv_walks() {
    let eps = Tol::witness().eps();
    let ns: Vec<usize> = std::env::var("RV_NS").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![20, 200, 1000]);
    let only = std::env::var("RV_ONLY").unwrap_or_default();
    for &n in &ns {
        let wave = |off: f64, amp: f64, ph: f64, k: usize| -> Vec<Point3<f64>> {
            (0..k).map(|i| { let x = i as f64 / (k - 1) as f64; let a = x * k as f64 * 0.7 + ph; Point3::new(x, amp * a.sin(), off + amp * a.cos()) }).collect() };
        let coil = |rise: f64, r: f64, k: usize| -> Vec<Point3<f64>> {
            (0..k).map(|i| { let a = i as f64 / 20.0 * std::f64::consts::TAU; Point3::new(r * a.cos(), r * a.sin(), rise + 0.04 * a) }).collect() };
        for (off, name) in [(3.0 * eps, "3 eps"), (12.0 * eps, "12 eps"), (100.0 * eps, "100 eps"), (1e4 * eps, "1e4 eps")] {
            for (p, m) in [(2, 1), (3, 1), (2, 2), (1, 1)] {
                let tag = format!("n {n} p {p} mult {m} apart {name}");
                if !only.is_empty() && !tag.contains(&only) { continue; }
                let (a, b) = (spline(p, m, wave(0.0, 1e-3, 0.0, n)), spline(p, m, wave(off, 1e-3, 0.0, n)));
                run(&format!("waves {tag}"), &a, &b, (0.0, a.1), (0.0, b.1));
                let (a, b) = (spline(p, m, coil(0.0, 1.0, n)), spline(p, m, coil(off, 1.0, n + 7)));
                run(&format!("coils {tag}"), &a, &b, (0.0, a.1), (0.0, b.1));
                // a short span of two long carriers
                run(&format!("coils, one span {tag}"), &a, &b, (0.0, 1.0), (0.0, 1.0));
            }
        }
        // zigzags that cross everywhere
        if only.is_empty() {
            let zig = |s: f64| (0..n).map(|i| Point3::new(i as f64 / n as f64, s * if i % 2 == 0 { 1e-2 } else { -1e-2 }, 0.0)).collect::<Vec<_>>();
            for p in [1, 2] {
                let (a, b) = (spline(p, 1, zig(1.0)), spline(p, 1, zig(-1.0)));
                run(&format!("zigzags n {n} p {p}"), &a, &b, (0.0, a.1), (0.0, b.1));
                let star = |k: usize, ph: f64| (0..n).map(|i| { let a = i as f64 * 2.4 + ph; Point3::new(a.cos(), a.sin(), 0.0) }).collect::<Vec<_>>();
                let (a, b) = (spline(p, 1, star(n, 0.0)), spline(p, 1, star(n, 0.3)));
                run(&format!("stars n {n} p {p}"), &a, &b, (0.0, a.1), (0.0, b.1));
            }
        }
    }
}
