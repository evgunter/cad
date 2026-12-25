//! `plane_spline_root` along a travel, on curves (t, 0, h(t)) whose height
//! h is a polynomial with stated roots: what it answers beside the band.
use geom::{NurbsCurve3, Surface};
use geom_core::{Band, KnotVector, Point3, Real, Tol, Vec3};
use std::sync::Arc;
fn plane(z: f64) -> Surface<f64> {
    Surface::Plane { frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()) }
}
fn mul(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut o = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { o[i + j] += x * y; } }
    o
}
fn choose(n: usize, k: usize) -> f64 { (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64) }
fn curve(p: &[f64]) -> Arc<NurbsCurve3<f64>> {
    let n = p.len() - 1;
    let pts = (0..=n).map(|i| {
        let b: f64 = (0..=i).map(|j| choose(i, j) / choose(n, j) * p[j]).sum();
        Point3::new(i as f64 / n as f64, 0.0, b)
    }).collect();
    let mut k = vec![0.0; n + 1]; k.extend(vec![1.0; n + 1]);
    let kv = KnotVector::clamped(k, n).unwrap();
    Arc::new(NurbsCurve3::new(geom_core::spline::Knots::from(kv).fixture_at(Real::from_f64), pts, vec![1.0; n + 1]).unwrap())
}
fn go(tag: &str, p: &[f64], from: f64, d: f64, is_start: bool) {
    let c = curve(p);
    let span = if is_start { (from, 0.99) } else { (0.01, from) };
    let got = topo::probe_travel(&plane(0.0), &plane(d), &c, from, span, is_start, Band::linear(Tol::witness()).unwrap());
    println!("{tag:58} | {}", got.chars().take(260).collect::<String>());
}
fn main() {
    // A: leaves 0.2, back to the old plane at 0.2 + g, dips, up again past 0.7. No root for d = 0.1.
    for g in [1e-1, 1e-2, 1e-3, 3e-4, 1e-4, 5e-5, 1e-5, 1e-6, 1e-7, 5e-8, 1e-8] {
        let p = mul(&mul(&[-0.2, 1.0], &[-0.2 - g, 1.0]), &[-0.7, 1.0]);
        go(&format!("A comes back {g:e} on (want no root)"), &p, 0.2, 0.1, false);
        go(&format!("A' the same, corner the start"), &p, 0.2, 0.1, true);
    }
    // B: touches the old plane from the d side at 0.5 (lifted by e), then up to d.
    for e in [0.0, 1e-10, -1e-10, 1e-9, -1e-9, 3e-9, -3e-9, 1e-8, -1e-8, 3e-8, -3e-8, 1e-6, -1e-6] {
        // h = 4 (t-.2)(t-.5)^2 + e*(t-.2)/.3
        let mut p = mul(&mul(&[-0.2, 1.0], &[-0.5, 1.0]), &[-0.5, 1.0]);
        for x in &mut p { *x *= 4.0; }
        p[0] -= e * 0.2 / 0.3; p[1] += e / 0.3;
        go(&format!("B old plane near-touched, clearance {e:e}, d 0.2"), &p, 0.2, 0.2, true);
    }
    // C: the moved plane touches the hump (max of h between .2 and .5), over by e; next root far.
    {
        let mut p = mul(&mul(&[-0.2, 1.0], &[-0.5, 1.0]), &[-0.5, 1.0]);
        for x in &mut p { *x *= 4.0; }
        let h = |t: f64| 4.0 * (t - 0.2) * (t - 0.5) * (t - 0.5);
        let top = h(0.3);
        for e in [0.0, 1e-10, -1e-10, 1e-9, -1e-9, 3e-9, -3e-9, 1e-8, -1e-8, 3e-8, -3e-8, 1e-7, -1e-7] {
            go(&format!("C moved plane {e:e} over the hump's top t=.3"), &p, 0.2, top + e, true);
        }
    }
    // D: small moves, the stored corner off its place by k eps along; a far root as well.
    let p = mul(&mul(&[-0.2, 1.0], &[-0.6, 1.0]), &[-0.9, 1.0]);
    let slope = 0.4 * 0.7;
    for d in [1e-10, 1e-9, 2e-9, 5e-9, 9e-9, 1.1e-8, 2e-8, 1e-7] {
        for off in [-1e-9, 0.0, 1e-9, 1e-9 / slope, 1e-8 / slope, 3e-8 / slope] {
            go(&format!("D d {d:e} corner off {off:.1e}"), &p, 0.2 + off, d, true);
        }
    }
}
