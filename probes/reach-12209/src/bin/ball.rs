//! `ball SEED N`: the whole-section ball against every ruling's meeting, over
//! random pairs of extreme pose; and `None` against a pair known bounded.
use core::f64::consts::TAU;
use geom::{Cone, ConeSlope, Frame, Radius, Surface};
use geom_brep::{ExtentBall, Reach, pair_section::whole_section_ball};
use geom_core::{Band, Point3, Tol, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.of(a.ln(), b.ln()).exp()
    }
}
#[derive(Clone, Debug)]
struct W {
    at: Point3<f64>,
    axis: Vec3<f64>,
    r: f64,
    half: f64,
}
impl W {
    fn surface(&self) -> Surface<f64> {
        let side = if self.axis.x.abs() < 0.5 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let u = (side - self.axis * side.dot(self.axis)).normalize();
        let frame = Frame::new(self.at, self.axis, u);
        if self.half == 0.0 {
            Surface::Cylinder {
                frame,
                radius: Radius::fixture(self.r, Tol::witness()),
            }
        } else {
            Surface::Cone(Cone::at_apex(
                frame,
                ConeSlope::fixture_half_angle(self.half),
            ))
        }
    }
    fn ruling(&self, phi: f64) -> (Point3<f64>, Vec3<f64>) {
        let side = if self.axis.x.abs() < 0.5 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let u = (side - self.axis * side.dot(self.axis)).normalize();
        let v = self.axis.cross(u);
        let o = u * phi.cos() + v * phi.sin();
        if self.half == 0.0 {
            (self.at + o * self.r, self.axis)
        } else {
            (self.at, self.axis * self.half.cos() + o * self.half.sin())
        }
    }
    /// The quadratic of the form along `p + s d`.
    fn along(&self, p: Point3<f64>, d: Vec3<f64>) -> [f64; 3] {
        let w = p - self.at;
        let (wa, da) = (w.dot(self.axis), d.dot(self.axis));
        let k = if self.half == 0.0 {
            0.0
        } else {
            self.half.tan().powi(2)
        };
        let (wp, dp) = (w - self.axis * wa, d - self.axis * da);
        [
            dp.dot(dp) - k * da * da,
            2.0 * (wp.dot(dp) - k * wa * da),
            wp.dot(wp) - k * wa * wa - self.r * self.r,
        ]
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, n): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let band = Band::linear(Tol::witness()).unwrap();
    let (mut none_bounded, mut held, mut out, mut unbounded_some, mut none_ok) = (0, 0, 0, 0, 0);
    let mut worst: f64 = 0.0;
    let mut loose: f64 = 0.0;
    for i in 0..n {
        let mut g = Rng(seed + i * 104_729);
        let dir = |g: &mut Rng, z: Vec3<f64>, b: f64| {
            let f = g.of(0.0, TAU);
            let s = if z.x.abs() < 0.5 {
                Vec3::unit_x()
            } else {
                Vec3::unit_y()
            };
            let u = (s - z * s.dot(z)).normalize();
            (z * b.cos() + (u * f.cos() + z.cross(u) * f.sin()) * b.sin()).normalize()
        };
        let any = Vec3::new(g.of(-1.0, 1.0), g.of(-1.0, 1.0), g.of(-1.0, 1.0)).normalize();
        let beta = if g.next() < 0.5 {
            g.log(1e-3, 1.5)
        } else {
            g.of(0.0, 3.14)
        };
        let ax2 = dir(&mut g, any, beta);
        let wall = |g: &mut Rng, axis| {
            let r = if g.next() < 0.3 {
                g.log(1e-4, 1e3)
            } else {
                g.log(1e-3, 1e-1)
            };
            let cone = g.next() < 0.6;
            let half = if g.next() < 0.5 {
                g.log(1e-3, 0.5)
            } else {
                g.of(0.01, 1.55)
            };
            (
                W {
                    at: Point3::origin(),
                    axis,
                    r: if cone { 0.0 } else { r },
                    half: if cone { half } else { 0.0 },
                },
                r,
            )
        };
        let (mut p, r1) = wall(&mut g, any);
        let (mut q, r2) = wall(&mut g, ax2);
        let far = g.log(1e-6, 3.0) * r1.max(r2).min(1.0);
        let push = |g: &mut Rng| Vec3::new(g.of(-1.0, 1.0), g.of(-1.0, 1.0), g.of(-1.0, 1.0)) * far;
        p.at = p.at + push(&mut g);
        q.at = q.at + push(&mut g);
        if g.next() < 0.1 && p.r > 0.0 && q.r > 0.0 {
            q.r = p.r
        }
        if g.next() < 0.1 {
            q.at = p.at
        }
        if g.next() < 0.5 {
            std::mem::swap(&mut p, &mut q)
        }
        // Bounded: the least angle between the rulings, by my own search.
        let b = p.axis.dot(q.axis).abs().min(1.0).acos();
        let least = (b - p.half - q.half).max((p.half - q.half).abs() - b);
        let region = Reach::Ball(ExtentBall::fixture(p.at, g.log(1e-3, 1e-1)));
        let got = whole_section_ball(&p.surface(), &q.surface(), &region, band);
        let Some(ball) = got else {
            if least > 1e-4 {
                none_bounded += 1;
                if none_bounded < 6 {
                    println!("NONE though least={least:.3e} {p:?} {q:?}")
                }
            } else {
                none_ok += 1
            }
            continue;
        };
        if least <= 0.0 {
            unbounded_some += 1;
            println!("SOME though least={least:.3e} {p:?} {q:?}");
            continue;
        }
        let mut most = 0.0f64;
        for (x, y) in [(&p, &q), (&q, &p)] {
            for k in 0..2000 {
                let (o, d) = x.ruling(TAU * f64::from(k) / 2000.0);
                let [a2, a1, a0] = y.along(o, d);
                let disc = a1 * a1 - 4.0 * a2 * a0;
                if disc < 0.0 {
                    continue;
                }
                let s0 = -0.5 * (a1 + a1.signum() * disc.sqrt());
                for s in [s0 / a2, a0 / s0] {
                    if s.is_finite() {
                        most = most.max((o + d * s).distance(ball.center()));
                    }
                }
            }
        }
        if most == 0.0 {
            continue;
        }
        let r = most / ball.radius();
        worst = worst.max(r);
        loose = loose.max(1.0 / r);
        if r > 1.0 {
            out += 1;
            println!("OUT {r:.4} least={least:.3e} {p:?} {q:?}")
        } else {
            held += 1
        }
    }
    println!(
        "held {held} out {out} worst {worst:.6} loosest {loose:.1} none-though-bounded {none_bounded} none {none_ok} some-though-unbounded {unbounded_some}"
    );
}
