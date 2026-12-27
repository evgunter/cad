#[cfg(test)]
mod rv_az {
    use super::*;
    use geom_core::{Dual, Interval, Real};
    fn mix(h: &mut u64, b: u64) { *h = (*h ^ b).wrapping_mul(0x100_0000_01b3).rotate_left(17); }
    #[test]
    fn rv_digest() {
        let ulp = f64::EPSILON;
        let mut v = vec![0.0, -0.0, 1.0, -1.0, 1e-9, -1e-9, 5e-9, 2e-8, -2e-8, 1e-160, -1e-160, 5e-324, 1e155, -1e155, f64::MAX, f64::NAN, f64::INFINITY, 1.0 + ulp];
        for w in [1.0f64, 1.0 - core::f64::consts::PI] { for k in -3..=3 { let a = w + f64::from(k) * 1e-9; v.extend([a.sin(), a.cos(), -a.sin(), -a.cos()]); } }
        for k in 0..60 { v.push((f64::from(k) * 0.731).sin() * 10f64.powi(k % 7 - 3)); }
        let (mut f, mut i, mut d) = (1u64, 1u64, 1u64);
        for band in [Band::least(), Band::new(1e-9, 1e-8).unwrap()] {
            for &y in &v { for &x in &v { for w in [Window::Angle, Window::Latitude, Window::Sheet] {
                mix(&mut f, Azimuth::of(y, x).principal_in(w, band).to_bits());
                mix(&mut f, Azimuth::of(y, x).near(0.7).to_bits());
                for r in [0.0, 1e-10, 1e-3, 0.4] {
                    if y.is_finite() && x.is_finite() && y.abs() < 1e200 && x.abs() < 1e200 {
                        let iv = |a: f64| Interval::from_bounds(a - r, a + r);
                        for o in [Azimuth::of(iv(y), iv(x)).principal_in(w, band), Azimuth::of(iv(y), iv(x)).near(Interval::from_f64(0.7))] {
                            for b in format!("{o:?}").bytes() { mix(&mut i, u64::from(b)); }
                        }
                    }
                }
                let o = Azimuth::of(Dual { value: y, deriv: 0.3 }, Dual { value: x, deriv: -1.7 }).principal_in(w, band);
                mix(&mut d, o.value.to_bits()); mix(&mut d, o.deriv.to_bits());
            } } }
        }
        println!("DIGEST f64 {f:x} interval {i:x} dual {d:x} over {} directions", v.len() * v.len());
    }
}
