//! Review probe: random tangent pairs, one line each.
#![allow(clippy::all, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead};
use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn of(&mut self, v: &[f64]) -> f64 { v[(self.u() * v.len() as f64) as usize] }
    fn dir(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 { return v * (1.0 / n); }
        }
    }
}
fn env(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }


fn main() {
    let eps = env("P_EPS", 1e-9);
    let band = Band::new(eps, eps * 10.0).unwrap();
    let (n, seed) = (env("P_N", 100.0) as usize, env("P_SEED", 1.0) as u64);
    let interval = env("P_IV", 0.0) > 0.0;
    let wmin = env("P_WMIN", 0.02);
    for i in 0..n {
        let mut r = R(seed.wrapping_mul(1_000_003).wrapping_add(i as u64 * 7919));
        let s = r.of(&[1e-3, 1.0, 1.0, 1e3]);
        let angles = [0.02, 0.1, 0.3, 0.785, 1.2, 1.5];
        let al = r.of(&angles) * r.r(0.95, 1.02);
        let rod = r.u() < 0.5;
        let be = r.of(&angles) * r.r(0.95, 1.02);
        let w = (r.r(wmin.ln(), 1.57f64.ln())).exp() * r.of(&[1., -1.]);
        let nn = r.dir();
        let h = nn.cross(r.dir()).normalize();
        let k = nn.cross(h);
        let x = Point3::origin() + r.dir() * (s * r.r(0.0, 1.0));
        let l1 = s * (r.r(env("P_L", 0.3).ln(), 2f64.ln())).exp() * r.of(&[1., -1.]);
        let l2 = s * (r.r(env("P_L", 0.3).ln(), 2f64.ln())).exp() * r.of(&[1., -1.]);
        let side = r.of(&[1., -1.]);
        let rad = s * r.r(-3.0, 0.3).exp();
        let gap = if r.u() < 0.3 { eps * r.r(-0.9, 0.9) } else { 0.0 };
        let across = h * w.cos() + k * w.sin();
        let on = x + nn * gap;
        let frame = |o: Point3<f64>, a: Vec3<f64>| { let a = a.normalize(); geom::Frame::new(o, a, a.orthonormal_basis().0) };
        let a = Surface::Cone { frame: frame(x - h * l1, h * al.cos() - nn * al.sin()), half_angle: geom::HalfAngle::fixture(al) };
        let b = if rod {
            Surface::Cylinder { frame: frame(on - nn * (side * rad), across), radius: geom::Radius::fixture(rad, Tol::witness()) }
        } else {
            Surface::Cone { frame: frame(on - across * l2, across * be.cos() - nn * (side * be.sin())), half_angle: geom::HalfAngle::fixture(be) }
        };
        let tag = format!("{i} s={s:e} al={al:.3} {} w={w:.4} l1={:.2} l2={:.2} side={side} gap={:.2}", if rod { format!("rod r={:.3}", rad / s) } else { format!("cone be={be:.3}") }, l1 / s, l2 / s, gap / eps);
        for (o, (f, g)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
            let region = ExtentBall::fixture(x, 1.2 * s);
            let line = if interval {
                let lift = |s: &Surface<f64>| s.fixture_at(geom_core::lift::Stated(Interval::from_computed));
                let ball = ExtentBall::fixture(x.map(Interval::from_computed), Interval::from_computed(1.2 * s));
                match geom_brep::pair_section(&lift(f), &lift(g), Some(ball), None::<geom_core::NoLane>, band) {
                    Ok(SectionRead::Built(sec)) => format!("BUILT nodes={} arcs={} {:?}", sec.nodes().len(), sec.counted().unwrap().len(), sec.nodes().iter().map(|n| n.above).collect::<Vec<_>>()),
                    Ok(_) => "ELSEWHERE".into(),
                    Err(e) => short(&format!("{e:?}")),
                }
            } else {
                match geom_brep::pair_section(f, g, Some(region), None::<geom_core::NoLane>, band) {
                    Ok(SectionRead::Built(sec)) => {
                        let mut d = String::new();
                        for n in sec.nodes() {
                            d += &format!(" off={:.1e},{:.1e},{:.1e}", (n.point - x).norm() / s, geom_brep::implicit_residual(&a, n.point), geom_brep::implicit_residual(&b, n.point));
                        }
                        format!("BUILT nodes={} arcs={} {:?} #{d}", sec.nodes().len(), sec.counted().unwrap().len(), sec.nodes().iter().map(|n| n.above).collect::<Vec<_>>())
                    }
                    Ok(_) => "ELSEWHERE".into(),
                    Err(e) => short(&format!("{e:?}")),
                }
            };
            println!("@{tag} o{o} | {line}");
        }
    }
}
fn short(s: &str) -> String {
    let kind: String = s.chars().take_while(|c| c.is_alphanumeric()).collect();
    let mut names = Vec::new();
    for p in s.split('"').skip(1).step_by(2) { names.push(p.to_string()); }
    format!("{kind} {names:?} ~ {}", s.chars().take(260).collect::<String>().replace('\n', " "))
}
