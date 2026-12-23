#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::{ClassCarrier, ExtentBall, SectionError, SectionRead};
use geom_core::{Point3, Vec3};
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn pick(&mut self, v: &[f64]) -> f64 { v[(self.u() * v.len() as f64) as usize] }
}
#[test]
fn r_apex_differential() {
    let mut g = R(7);
    let zero = band().zero();
    let esc = band().escalate();
    let n = 400_000;
    let (mut worst_off, mut worst_miss) = (0.0f64, (0.0f64, String::new()));
    let mut misses = 0;
    for i in 0..n {
        let m = g.pick(&[1e-3, 1.0, 1e3]);
        let th = g.r(0.0, 3.1); let ph = g.r(0.0, 6.2);
        let a = Vec3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos()).normalize();
        let seed = if a.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() };
        let e1 = (seed - a * seed.dot(a)).normalize();
        let e2 = a.cross(e1);
        let apex = Point3::new(g.r(-1.0, 1.0) * m, g.r(-1.0, 1.0) * m, g.r(-1.0, 1.0) * m);
        let alpha = g.pick(&[0.01, 0.1, 0.4, 0.7853981633974483, 1.2, 1.5]);
        let rr = g.r(0.05, 1.0) * m;
        let station = rr / alpha.tan();
        let along = g.pick(&[0.0, 1.0, -1.0]) * station + g.r(-1.0, 1.0) * rr;
        let across = g.pick(&[0.0, 1.0, 1.0, 20.0]) * rr * g.r(0.0, 2.0);
        let az = g.r(0.0, 6.28);
        let c = apex + a * along + (e1 * az.cos() + e2 * az.sin()) * across;
        let mut rad = rr * g.pick(&[0.1, 0.5, 1.5, 4.0]) * g.r(0.5, 1.5);
        // Sometimes: the window's end placed about a station.
        if g.u() < 0.3 {
            let s = g.pick(&[station, -station]);
            let e = (along - s).abs() + g.pick(&[-30.0, -5.0, -0.5, 0.0, 0.5, 5.0, 12.0, 30.0]) * zero;
            if e > 0.0 { rad = e; }
        }
        let extent = (c - apex).norm() + rad;
        let off = g.pick(&[0.0, 0.0, 0.3, 0.8, 3.0]) * zero;
        let tilt = g.pick(&[0.0, 0.0, 0.3, 0.7, 3.0]) * zero / extent;
        let taz = g.r(0.0, 6.28);
        let b = (a + (e1 * taz.cos() + e2 * taz.sin()) * tilt).normalize();
        let b = if g.u() < 0.5 { b } else { -b };
        let o = apex + e1 * off + b * (g.r(-3.0, 3.0) * rr);
        let cone = Surface::Cone { frame: geom::Frame::new(apex, a, e1), half_angle: geom::HalfAngle::fixture(alpha) };
        let bs = if b.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() };
        let wall = Surface::Cylinder { frame: geom::Frame::new(o, b, bs - b * bs.dot(b)), radius: geom::Radius::fixture(rr, geom_core::Tol::witness()) };
        let region = ExtentBall::fixture(c, rad);
        let read = geom_brep::pair_section(&cone, &wall, Some(region), None::<geom_core::NoLane>, band());
        let mut st: Vec<f64> = vec![];
        let mut closed = true;
        let label = match &read {
            Ok(SectionRead::Built(s)) => {
                let geom_brep::Components::Counted(list) = s.components() else { panic!() };
                for k in list {
                    if let ClassCarrier::Closed(whole @ Curve3::Circle(q)) = &k.carrier {
                        let q0 = q.frame().origin();
                        st.push((q0 - apex).dot(a));
                        for t in 0..32 {
                            let p = whole.eval(t as f64 * 0.2);
                            let w = p - o;
                            worst_off = worst_off.max(((w - b * w.dot(b)).norm() - rr).abs() / zero);
                        }
                    } else { closed = false; }
                }
                format!("built {} {:?}", if closed { "closed" } else { "swept" }, st.iter().map(|s| if *s > 0.0 { '+' } else { '-' }).collect::<String>())
            }
            Ok(_) => "elsewhere".into(),
            Err(SectionError::Escalated(d)) => format!("esc {:?}", d.predicate),
            Err(e) => format!("err {}", format!("{e:?}").chars().take(24).collect::<String>()),
        };
        println!("ROW {i} m={m:e} off={:.1} tilt={:.1} {label}", off / zero, tilt * extent / zero);
        // Points on both surfaces deep in the region, on a nappe not listed.
        if matches!(read, Ok(SectionRead::Built(_))) && closed && (off + tilt * extent) < 2.0 * zero {
            for side in [1.0, -1.0] {
                if st.iter().any(|s| s * side > 0.0) { continue; }
                for k in 0..64 {
                    let t = k as f64 * 0.0982;
                    let u = a * side + (e1 * t.cos() + e2 * t.sin()) * alpha.tan();
                    let mut s = station;
                    for _ in 0..6 {
                        let f = |s: f64| { let w = apex + u * s - o; (w - b * w.dot(b)).norm() - rr };
                        s -= f(s) / alpha.tan();
                    }
                    let p = apex + u * s;
                    let depth = rad - (p - c).norm();
                    if depth > esc {
                        misses += 1;
                        if depth / zero > worst_miss.0 {
                            worst_miss = (depth / zero, format!("i={i} m={m:e} alpha={alpha} off={} tilt={} side={side}", off / zero, tilt * extent / zero));
                        }
                        break;
                    }
                }
            }
        }
    }
    println!("SUM worst_off={worst_off} zeros; misses={misses} worst={worst_miss:?}");
}
