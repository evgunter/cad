//! Reviewer's line x line battery (P9): `curve_pair::pose::pose` on two line
//! spans whose carriers' origins stand far from the spans, crossing at a sine
//! from 1 down to the band, a gap `k eps` apart; and one-line pairs.
use geom::Curve3;
use geom_brep::curve_pair::{Span, pose::{Pose, pose}};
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
    let mut rng = Rng(0x0dd5_ba11_f00d_cafe);
    let ks = [0.0, 0.3, 3.0, 12.0, 30.0, 100.0, 1e3, 1e5];
    for (place, c) in [("origin", Point3::new(0.3, -0.2, 0.1)), ("mid", Point3::new(700.0, -650.0, 600.0)), ("corner", Point3::new(990.0, -985.0, 970.0))] {
        for sine in [1.0f64, 0.1, 1e-3, 1e-6, 1e-9, 1e-11, 0.0] {
            for _ in 0..4 {
                let u1 = rng.unit();
                let w = rng.unit().cross(u1).normalize();
                let n = u1.cross(w);
                let ang = sine.asin();
                let u2 = (u1 * ang.cos() + w * ang.sin()).normalize();
                for (d1, d2) in [(0.0, 0.0), (1000.0, 0.0), (0.0, 2000.0), (1000.0, -2000.0), (2000.0, 2000.0)] {
                    for k in ks {
                        for along in [0.0, 0.5, 3.0] {
                            // b passes k eps above a's point c (along the common normal n; for a zero sine, along w),
                            // and its span is slid `along` metres down its line (3: the spans do not overlap)
                            let up = if sine == 0.0 { w } else { n };
                            let x2 = c + up * (k * eps);
                            let (o1, o2) = (c - u1 * d1, x2 - u2 * d2);
                            let (la, lb) = (Curve3::line(o1, geom::stated_direction(u1)), Curve3::line(o2, geom::stated_direction(u2)));
                            let (sa, sb) = ((d1 - 1.0, d1 + 1.0), (d2 - 1.0 + along, d2 + 1.0 + along));
                            let got = pose(&Span::new(&la, sa), &Span::new(&lb, sb), band);
                            let v = match got {
                                Ok(Pose::Apart) => "apart".to_string(),
                                Ok(Pose::Parallel) => "parallel".into(),
                                Ok(Pose::Coincident { .. }) => "coincident".into(),
                                Ok(Pose::Concentric) => "concentric".into(),
                                Ok(Pose::Tangent(_)) => "tangent".into(),
                                Ok(Pose::Generic(cs)) => format!("generic{}:{}", cs.len(), cs.iter().map(|c| format!("{},{},{}", hp(c.point), hx(c.ta), hx(c.tb))).collect::<Vec<_>>().join(";")),
                                Err(e) => format!("refused:{}", format!("{e:?}").chars().filter(|c| c.is_alphanumeric() || *c == '_').take(50).collect::<String>()),
                            };
                            let (u1s, u2s) = match (&la, &lb) { (Curve3::Line(a), Curve3::Line(b)) => (a.dir.get(), b.dir.get()), _ => unreachable!() };
                            println!("pair\t{eps:e}\t{place}\t{sine:e}\t{d1}\t{d2}\t{k}\t{along}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{v}", hp(o1), hv(u1s), hp(o2), hv(u2s), hx(sa.0), hx(sa.1), hx(sb.0), hx(sb.1));
                        }
                    }
                }
            }
        }
    }
}
