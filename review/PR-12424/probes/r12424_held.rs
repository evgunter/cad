//! Review draw: pairs whose own ball holds their section (ball, ring, rod, cone, elliptic rod, plane).
//! Counts, total length, residual; both operand orders. args: first count scale shift near
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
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
    fn v(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.)); if v.norm() < 1. && v.norm() > 0.1 { return v.normalize(); } } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize| a[i].parse::<f64>().unwrap();
    let (first, count, scale, shift) = (g(1) as u64, g(2) as u64, g(3), g(4));
    let band = Band::linear(Tol::witness()).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    for id in first..first + count {
        let mut r = R(id.wrapping_mul(0x7654321) ^ 0xFEDCBA);
        let sh = r.v() * shift;
        let p = |x: Vec3<f64>| Point3::new(0., 0., 0.) + x * scale + sh;
        let fr = |o: Point3<f64>, d: Vec3<f64>| geom::Frame::new(o, d, d.orthonormal_basis().0);
        let t = Tol::witness();
        let ball = id % 2 == 0;
        let first = if ball { Surface::Sphere { frame: fr(p(Vec3::zero()), r.v()), radius: geom::Radius::fixture(scale, t) } }
            else { Surface::Torus { frame: fr(p(Vec3::zero()), r.v()), ring: geom::RingTorus::fixture(scale, r.r(0.1, 0.6) * scale, t) } };
        let kind = (id / 2) % 6;
        let (o, d) = (r.v() * r.r(0.0, 1.3), r.v());
        let second = match kind {
            0 => Surface::Cylinder { frame: fr(p(o), d), radius: geom::Radius::fixture(r.r(0.05, 0.8) * scale, t) },
            1 => Surface::Cone(geom::Cone::at_apex(fr(p(o * 1.5), d), geom::ConeSlope::fixture_half_angle(r.r(0.15, 1.1)))),
            2 => Surface::Torus { frame: fr(p(o), d), ring: geom::RingTorus::fixture(r.r(0.5, 1.2) * scale, r.r(0.08, 0.4) * scale, t) },
            3 => { let m = r.r(0.05, 0.5); Surface::EllipticCylinder { frame: fr(p(o), d), section: geom::SectionAxes::fixture(m * r.r(1.1, 1.8) * scale, m * scale, t) } }
            4 => Surface::Plane { frame: fr(p(o), d) },
            _ => Surface::Sphere { frame: fr(p(o), d), radius: geom::Radius::fixture(r.r(0.1, 0.9) * scale, t) },
        };
        let mut line = format!("{id} {}{}", if ball { "ball" } else { "ring" }, ["cyl", "cone", "torus", "ell", "plane", "ball"][kind as usize]);
        for (x, y) in [(&first, &second), (&second, &first)] {
            let t0 = std::time::Instant::now();
            let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                match geom_brep::pair_section(x, y, Some(ExtentBall::fixture(p(Vec3::zero()), 3. * scale)), None::<geom_core::NoLane>, band) {
                    Err(e) => format!("read: {}", format!("{e:?}").chars().take(200).collect::<String>()),
                    Ok(SectionRead::Built(s)) => match s.carry(Some(SsiLane::marched()), band) {
                        Err(e) => format!("CARRY: {}", format!("{e:?}").chars().take(260).collect::<String>()),
                        Ok(cs) => {
                            let (mut lo, mut op, mut len, mut bad) = (0, 0, 0f64, 0f64);
                            for k in cs.components() {
                                if k.closed() { lo += 1 } else { op += 1 }
                                let (a, b) = k.span();
                                let n = 2000;
                                let ps: Vec<_> = (0..=n).map(|i| k.carrier().eval(a + (b - a) * i as f64 / n as f64)).collect();
                                for w in ps.windows(2) { len += (w[1] - w[0]).norm(); }
                                for q in &ps { for s in [x, y] { bad = bad.max(geom_brep::implicit_residual(s, *q).abs()); } }
                            }
                            format!("ok {lo}l {op}o L{:.5}{}", len / scale, if bad > 3. * band.zero() { format!(" OFFLOCUS{bad:.0e}") } else { String::new() })
                        }
                    },
                    Ok(_) => "elsewhere".into(),
                }
            })).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(200).collect::<String>()));
            line += &format!(" | {out} @{}ms", t0.elapsed().as_millis());
        }
        println!("{line}");
    }
}
