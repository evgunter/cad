//! Reviewer's cone battery: `line_cone_roots` (same signature on base and
//! head) for narrow and wide cones, at the origin and far from it, the
//! line stated at its foot or far along itself. Judged by oracle_cone.py.
use geom_brep::curve_face::line_quadric::{ConeRoots, line_cone_roots};
use geom_core::{Band, Point3, Tol, Vec3};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn range(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    fn unit(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.range(-1.0, 1.0), self.range(-1.0, 1.0), self.range(-1.0, 1.0)); let n = v.norm(); if n > 0.2 && n < 1.0 { return v * (1.0 / n); } } }
}
fn hx(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn hv(v: Vec3<f64>) -> String { format!("{},{},{}", hx(v.x), hx(v.y), hx(v.z)) }
fn hp(v: Point3<f64>) -> String { format!("{},{},{}", hx(v.x), hx(v.y), hx(v.z)) }
fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let seed: u64 = std::env::var("RV_SEED").ok().and_then(|s| u64::from_str_radix(&s, 16).ok()).unwrap_or(0x7c0e_55aa_1234_9bd3);
    let reps: usize = std::env::var("RV_REPS").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    let ks = [-1e6, -1e4, -100.0, -30.0, -12.0, -3.0, 3.0, 12.0, 30.0, 100.0, 1e3, 1e4, 1e6];
    let mut rng = Rng(seed);
    // `place` is where the RUN is (the tangent point), not the apex.
    for (place, c) in [("origin", Point3::new(0.3, -0.2, 0.1)), ("mid", Point3::new(700.0, -650.0, 600.0)), ("corner", Point3::new(990.0, -985.0, 970.0))] {
        for alpha in [1e-7f64, 1e-5, 1e-3, 0.05, 0.3, 0.785, 1.2] {
            for rho in [1e-2f64, 1.0] {
                for _ in 0..reps {
                    let axis = rng.unit();
                    let m = rng.unit().cross(axis).normalize();
                    let e = axis.cross(m);
                    let g = axis * alpha.cos() + m * alpha.sin();
                    let nu = axis * (-alpha.sin()) + m * alpha.cos();
                    let s = rho / alpha.sin();
                    // the tangent point is `c`; the apex stands `s` back along the generator
                    let apex = c - g * s;
                    let beta = rng.range(-1.0, 1.0);
                    let d = (e * beta.cos() + g * beta.sin()).normalize();
                    let dir = geom::stated_direction(d);
                    let adir = geom::stated_direction(axis);
                    for big in [0.0, 1.0, 1000.0, 2000.0] {
                        for k in ks {
                            let h = k * eps;
                            let foot = c - nu * h;
                            let q = foot - d * big;
                            let line = geom::Line { origin: q, dir };
                            let cone = geom::Line { origin: apex, dir: adir };
                            let half = 0.25 * rho;
                            let (t0, t1) = (big - half, big + half);
                            let got = line_cone_roots(line, (cone, alpha), (t0, t1), band);
                            let v = match got {
                                Err(_) => "escalated".to_string(),
                                Ok(Err(u)) => format!("unsettled:{}", format!("{u:?}").chars().take(40).collect::<String>()),
                                Ok(Ok(ConeRoots::Miss)) => "miss".into(),
                                Ok(Ok(ConeRoots::Apex(_))) => "apex".into(),
                                Ok(Ok(ConeRoots::Two(ts))) => format!("two:{},{}", hx(ts[0].0), hx(ts[1].0)),
                            };
                            println!("cone\t{eps:e}\t{place}\t{alpha:e}\t{rho:e}\t{big}\t{k}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{v}", hp(q), hv(dir.get()), hp(apex), hv(adir.get()), hx(alpha), hx(t0), hx(t1));
                        }
                    }
                }
            }
        }
    }
}
