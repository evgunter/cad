#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod review_probe {
    use super::span_height;
    use geom::Curve3;
    use geom_core::{Point3, UnitVec3, Vec3};

    fn dense(span: &Curve3<f64>, (t0, t1): (f64, f64), carrier: &Curve3<f64>) -> f64 {
        (0..=20000)
            .map(|i| carrier.clearance(span.eval(t0 + (t1 - t0) * f64::from(i) / 20000.0)).unwrap())
            .fold(0.0, f64::max)
    }

    #[test]
    fn closed_forms() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let e = Curve3::ellipse(Point3::origin(), n, geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0), Vec3::new(1.0, 0.0, 0.0)).unwrap();
        for a in [1e-4_f64, 1e-2, 0.3, 1.0] {
            // minor-axis end: points (2cos t, sin t)
            let (p0, p1) = (e.eval(std::f64::consts::FRAC_PI_2 - a), e.eval(std::f64::consts::FRAC_PI_2 + a));
            let line = Curve3::line(p0, UnitVec3::stated((p1 - p0).normalize()).unwrap());
            let truth = 1.0 - a.cos();
            for ts in [(std::f64::consts::FRAC_PI_2 - a, std::f64::consts::FRAC_PI_2 + a),
                       (std::f64::consts::FRAC_PI_2 + a, std::f64::consts::FRAC_PI_2 - a)] {
                let h = span_height(&e, ts, &line).unwrap();
                println!("minor a {a:e} {ts:?}: [{:e},{:e}] truth {truth:e} pts {:?} {:?}", h.lower.value(), h.upper.value(), p0, p1);
                assert!(h.lower.value() <= truth * (1.0 + 1e-9) + 1e-16 && h.upper.value() >= truth);
            }
            let (q0, q1) = (e.eval(-a), e.eval(a));
            let line = Curve3::line(q0, UnitVec3::stated((q1 - q0).normalize()).unwrap());
            let truth = 2.0 * (1.0 - a.cos());
            let h = span_height(&e, (-a, a), &line).unwrap();
            println!("major a {a:e}: [{:e},{:e}] truth {truth:e}", h.lower.value(), h.upper.value());
            assert!(h.lower.value() <= truth * (1.0 + 1e-9) + 1e-16 && h.upper.value() >= truth);
        }
    }

    /// Random spans of circles, ellipses and lines off random line and
    /// circle carriers placed near their ends: the bounds bracket a dense
    /// sample's greatest distance.
    #[test]
    fn fuzz_brackets() {
        let mut s: u64 = 0x1234_5678_9abc_def1;
        let mut r = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 };
        let mut worst: f64 = f64::INFINITY;
        let mut checked = 0;
        for _ in 0..40000 {
            let tilt = Vec3::new(r() - 0.5, r() - 0.5, 1.0).normalize();
            let u = tilt.cross(Vec3::new(1.0, 0.3, 0.1)).normalize();
            let c0 = Point3::new(r() * 4.0 - 2.0, r() * 4.0 - 2.0, r() * 4.0 - 2.0);
            let kind = (r() * 3.0) as u32;
            let rad = 0.05 + 3.0 * r();
            let span = match kind {
                0 => Curve3::circle(c0, tilt, geom_core::Size::fixture(rad), u),
                1 => Curve3::ellipse(c0, tilt, geom_core::Size::fixture(rad),
                    geom_core::Size::fixture(rad * (0.1 + 0.9 * r())), u).unwrap(),
                _ => Curve3::line(c0, UnitVec3::stated(u).unwrap()),
            };
            let t0 = r() * 6.0 - 3.0;
            let sweep = if kind == 2 { (r() - 0.5) * 8.0 } else { (r() - 0.5) * 2.0 * 6.2 };
            let t1 = t0 + sweep;
            let (e0, e1) = (span.eval(t0), span.eval(t1));
            let delta = if r() < 0.5 { 0.0 } else { r().powi(3) * 0.3 };
            let jit = |p: Point3<f64>, r: &mut dyn FnMut() -> f64| p + Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5).normalize() * (delta * r());
            let (f0, f1) = (jit(e0, &mut r), jit(e1, &mut r));
            if (f1 - f0).norm() < 1e-6 { continue; }
            let carrier = if r() < 0.5 {
                Curve3::line(f0, UnitVec3::stated((f1 - f0).normalize()).unwrap())
            } else {
                // a circle through f0 and f1, radius >= half chord
                let half = (f1 - f0).norm() / 2.0;
                let big = half * (1.0 + 5.0 * r());
                let mid = Point3::new((f0.x + f1.x) / 2.0, (f0.y + f1.y) / 2.0, (f0.z + f1.z) / 2.0);
                let ax = (f1 - f0).normalize();
                let side = ax.cross(Vec3::new(r() - 0.5, r() - 0.5, r() - 0.5)).normalize();
                let off = (big * big - half * half).sqrt() * if r() < 0.5 { 1.0 } else { -1.0 };
                let centre = mid + side * off;
                let normal = ax.cross(side).normalize();
                Curve3::circle(centre, normal, geom_core::Size::fixture(big), f0 - centre)
            };
            let Some(h) = span_height(&span, (t0, t1), &carrier) else { continue };
            let truth = dense(&span, (t0, t1), &carrier);
            checked += 1;
            let (lo, hi) = (h.lower.value(), h.upper.value());
            if lo > truth * (1.0 + 1e-9) + 1e-12 || hi < truth * (1.0 - 1e-9) - 1e-12 {
                panic!("kind {kind} sweep {sweep} delta {delta}: [{lo:e}, {hi:e}] truth {truth:e}");
            }
            worst = worst.min(hi / truth.max(1e-300));
        }
        println!("checked {checked}, tightest upper/truth {worst}");
    }
}
