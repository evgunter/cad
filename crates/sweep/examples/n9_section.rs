//! Review probe (n9): the plane × spheroid section over every lean.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{FRAC_PI_2, TAU};
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::intersect::{PlaneSpheroidSection as S, plane_spheroid_section};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let mut s = 77u64;
    let mut unit = || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2.0_f64.powi(53)
    };
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let (mut par, mut asl, mut err, mut bad, mut square, mut notsquare) = (0, 0, 0, 0, 0, 0);
    let mut worst = [0.0f64; 2];
    for k in 0..200_000 {
        let q = 10f64.powf(unit() * 4.0 - 2.0);
        let m = 10f64.powf(unit() * 2.0 - 2.0);
        let (a, c) = if q > 1.0 { (m, m * q) } else { (m / q, m) };
        let mut way = || {
            let z = unit() * 2.0 - 1.0;
            let (si, co) = (unit() * TAU).sin_cos();
            let r = (1.0 - z * z).sqrt();
            Vec3::new(r * co, r * si, z)
        };
        let axis = way();
        let u = axis.cross(way()).normalize();
        let o = Point3::new(0.0, 0.0, 0.0) + way() * 3.0;
        let w = axis.cross(u);
        // k % 4 == 0: square to a rounding, else a lean at any scale
        let lean = if k % 4 == 0 { 1e-16 * unit() } else { 10f64.powf(unit() * 12.0 - 12.0) * FRAC_PI_2 };
        let th = unit() * TAU;
        let n = axis * lean.cos() + (u * th.cos() + w * th.sin()) * lean.sin();
        let h = ((lean.sin() * a).powi(2) + (lean.cos() * c).powi(2)).sqrt();
        let d = (unit() * 2.0 - 1.0) * 0.99 * h;
        let pu = n.cross(u + w * 0.3).normalize();
        let plane = Surface::Plane { frame: Frame::new(o + n * d + pu * (0.3 * a), n, pu) };
        let sph = Surface::Spheroid { frame: Frame::new(o, axis, u), radii: SpheroidRadii::fixture(a, c, Tol::witness()) };
        let (curve, parallel) = match plane_spheroid_section(&plane, &sph, band) {
            Ok(S::Parallel(x)) => (x, true),
            Ok(S::Aslant(x)) => (x, false),
            Ok(x) => { bad += 1; println!("({a:e},{c:e}) lean {lean:e} d/h {}: {x:?}", d / h); continue; }
            Err(e) => { err += 1; if err < 10 { println!("({a:e},{c:e}) lean {lean:e} d/h {}: {e:?}", d / h); } continue; }
        };
        if parallel { par += 1 } else { asl += 1 }
        if k % 4 == 0 { if parallel { square += 1 } else { notsquare += 1 } }
        let kind_right = matches!((&curve, parallel), (Curve3::Circle(_), true) | (Curve3::Ellipse(_), false));
        if !kind_right { bad += 1; println!("kind: {curve:?}"); }
        for i in 0..32 {
            let p = curve.eval(TAU * f64::from(i) / 32.0);
            let e = p - o;
            let z = e.dot(axis);
            let r = (e - axis * z).norm();
            let g = (r / a).powi(2) + (z / c).powi(2) - 1.0;
            let off_s = (g / (2.0 * (r / (a * a)).hypot(z / (c * c)))).abs();
            let off_p = n.dot(e).abs() - d.abs();
            let j = usize::from(!parallel);
            let off = off_s.max(off_p.abs());
            worst[j] = worst[j].max(off / eps);
        }
    }
    println!("eps {eps:e}: parallel {par} aslant {asl} errors {err} bad {bad}; square to a rounding: {square} parallel, {notsquare} aslant; worst off in eps: parallel {:.3e}, aslant {:.3e}", worst[0], worst[1]);
}
