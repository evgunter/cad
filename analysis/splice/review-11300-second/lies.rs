#![allow(warnings)]
use geom::{Curve3, Frame, Surface};
use geom_brep::curve_face::{Pose, pose};
use geom_brep::curve_pair::Span;
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};
type V = Vec3<f64>;
struct R(u64);
impl R {
    fn f(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    }
}
/// Double-double distance to the surface is not needed: 1e-15 against a zero of 1e-9 down to 1.37e-12.
fn dist(s: usize, r: f64, p: Point3<f64>) -> f64 {
    let rho = p.x.hypot(p.y);
    match s {
        0 => rho - r,
        1 => (rho * rho + p.z * p.z).sqrt() - r,
        2 => {
            if rho + p.z < 0.0 {
                rho.hypot(p.z)
            } else {
                (rho - p.z) * core::f64::consts::FRAC_1_SQRT_2
            }
        }
        3 => (rho - 2.0 * r).hypot(p.z) - 0.7 * r,
        _ => p.z,
    }
}
fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let n: usize = std::env::args()
        .nth(1)
        .and_then(|x| x.parse().ok())
        .unwrap_or(20000);
    let mut g = R(std::env::args()
        .nth(2)
        .and_then(|x| x.parse().ok())
        .unwrap_or(5));
    let dump = std::env::var("DUMP").is_ok();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let fr = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let half = core::f64::consts::FRAC_1_SQRT_2;
    for i in 0..n {
        let kind = g.f(0.0, 5.0) as usize;
        let r = 10f64.powf(g.f(-2.0, 1.5));
        let (u, v, w) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let (s, p, nn): (Surface<f64>, Point3<f64>, V) = match kind {
            0 => (
                Surface::Cylinder {
                    frame: fr,
                    radius: geom::Radius::fixture(r, tol),
                },
                Point3::origin() + u * r + w * 0.4,
                u,
            ),
            1 => (
                Surface::Sphere {
                    frame: fr,
                    radius: geom::Radius::fixture(r, tol),
                },
                Point3::origin() + u * r,
                u,
            ),
            2 => {
                let h = if g.f(0.0, 1.0) < 0.3 {
                    z * 10f64.powf(g.f(-1.0, 4.0))
                } else {
                    r
                };
                (
                    Surface::Cone(geom::Cone::at_apex(
                        fr,
                        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
                    )),
                    Point3::origin() + (u + w) * h,
                    (u - w) * half,
                )
            }
            3 => {
                let t = g.f(0.0, 6.28);
                (
                    Surface::Torus {
                        frame: fr,
                        ring: geom::RingTorus::fixture(2.0 * r, 0.7 * r, tol),
                    },
                    Point3::origin() + u * (2.0 * r + 0.7 * r * t.cos()) + w * (0.7 * r * t.sin()),
                    u * t.cos() + w * t.sin(),
                )
            }
            _ => (Surface::Plane { frame: fr }, Point3::origin() + u * 0.3, w),
        };
        let p = p + nn * (z * g.f(-1.2, 1.2));
        let yaw = g.f(0.0, 3.1);
        let tt = v * yaw.cos() + nn.cross(v) * yaw.sin();
        let slope = if g.f(0.0, 1.0) < 0.3 {
            0.0
        } else {
            10f64.powf(g.f(-7.0, -0.2))
        };
        let dir = (tt * (1.0 - slope * slope).sqrt() + nn * slope).normalize();
        let shape = g.f(0.0, 3.0) as usize;
        let (c, scale, turn) = match shape {
            0 => (Curve3::line(p, UnitVec3::along(dir)), 1.0, 1e9),
            _ => {
                let rho = match g.f(0.0, 3.0) as usize {
                    0 => z.sqrt() * r.sqrt() * 10f64.powf(g.f(-1.0, 1.0)),
                    1 => r,
                    _ => r * 10f64.powf(g.f(-1.0, 1.0)),
                };
                let tilt = g.f(0.0, 6.28);
                let side = dir.cross(nn).normalize();
                let up = side.cross(dir);
                let to = side * tilt.cos() + up * tilt.sin();
                let ax = to.cross(dir);
                if shape == 1 {
                    (
                        Curve3::circle(p + to * rho, ax, geom_core::Size::fixture(rho), -to),
                        1.0 / rho,
                        core::f64::consts::TAU,
                    )
                } else {
                    let q = rho * g.f(0.3, 0.95);
                    match Curve3::ellipse(
                        p + to * q,
                        ax,
                        geom_core::Size::fixture(rho),
                        geom_core::Size::fixture(q),
                        -dir,
                    ) {
                        Ok(c) => (c, 1.0 / rho, core::f64::consts::TAU),
                        Err(_) => continue,
                    }
                }
            }
        };
        let reach =
            (z / slope.max(1e-12)).min((z * r * 2.0).sqrt() * 10f64.powf(g.f(-0.5, 0.7))) * scale;
        let (mut a, mut b) = if turn < 10.0 && g.f(0.0, 1.0) < 0.25 {
            let x = g.f(0.0, 1.0);
            (
                x,
                x + turn
                    * if g.f(0.0, 1.0) < 0.6 {
                        1.0
                    } else {
                        g.f(0.5, 1.0)
                    },
            )
        } else {
            (g.f(-1.0, 0.3) * reach, g.f(0.3, 1.0) * reach)
        };
        if shape == 2 {
            // the ellipse is anchored a quarter off
            let q = core::f64::consts::FRAC_PI_2;
            if (c.eval(q) - p).norm() < 1e-6 * r {
                a += q;
                b += q;
            } else if (c.eval(-q) - p).norm() < 1e-6 * r {
                a -= q;
                b -= q;
            }
        }
        if (b - a) * 1.0 <= 0.0 {
            continue;
        }
        let sup = (0..=2000)
            .map(|k| dist(kind, r, c.eval(a + (b - a) * k as f64 / 2000.0)).abs())
            .fold(0.0, f64::max);
        let got = match pose(&Span::new(&c, (a, b)), &s, band) {
            Ok(Pose::Lies(_)) => "lies",
            Ok(Pose::Apart) => "apart",
            Ok(Pose::Isolated(_)) => "isolated",
            Ok(Pose::Tangent(_)) => "tangent",
            Ok(_) => "through",
            Err(_) => "refused",
        };
        let truth = if sup <= 0.95 * z {
            "ON  "
        } else if sup <= 1.0001 * z {
            "edge"
        } else {
            "OFF "
        };
        *tally
            .entry(format!("surface {kind} curve {shape} {truth} -> {got}"))
            .or_default() += 1;
        if truth == "ON  " && got != "lies" {
            println!(
                "MISSED {i} s{kind} c{shape} r{r} {got} sup/zero {} span {a} {b} p {p:?} c {c:?} {:?}",
                sup / z,
                pose(&Span::new(&c, (a, b)), &s, band)
                    .err()
                    .map(|e| format!("{e:?}").chars().take(400).collect::<String>())
            );
        }
        if dump {
            println!("D {i} s{kind} c{shape} {truth} {got}");
        }
        if truth == "OFF " && got == "lies" {
            let dd = (0..=2000)
                .map(|k| {
                    let p = c.eval(a + (b - a) * k as f64 / 2000.0);
                    (p.x.hypot(p.y) - p.z.abs()).abs() * half
                })
                .fold(0.0, f64::max);
            println!("  double cone {}", dd / z);
            println!(
                "SILENT {i} s{kind} c{shape} r{r} sup/zero {} span {a} {b}",
                sup / z
            );
        }
        // A box about the curve's points: Lies there owes every member.
        if i % 10 == 0 {
            if let Curve3::Line(_) = c {
                let iv = |x: f64| Interval::from_bounds(x, x);
                let pad = z * 10f64.powf(g.f(-3.0, 0.5));
                let bx = Point3::new(
                    Interval::from_bounds(p.x - pad, p.x + pad),
                    Interval::from_bounds(p.y - pad, p.y + pad),
                    Interval::from_bounds(p.z - pad, p.z + pad),
                );
                let ci = Curve3::line(
                    bx,
                    UnitVec3::along(Vec3::new(iv(dir.x), iv(dir.y), iv(dir.z))),
                );
                let f2 = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
                let si = match kind {
                    0 => Surface::Cylinder {
                        frame: f2,
                        radius: geom::Radius::fixture(iv(r), tol),
                    },
                    1 => Surface::Sphere {
                        frame: f2,
                        radius: geom::Radius::fixture(iv(r), tol),
                    },
                    _ => continue,
                };
                if let Ok(Pose::Lies(_)) = pose(&Span::new(&ci, (iv(a), iv(b))), &si, band) {
                    *tally
                        .entry(format!("interval surface {kind} lies"))
                        .or_default() += 1;
                    for m in 0..8 {
                        let q = Point3::new(
                            p.x + pad * if m & 1 > 0 { 1.0 } else { -1.0 },
                            p.y + pad * if m & 2 > 0 { 1.0 } else { -1.0 },
                            p.z + pad * if m & 4 > 0 { 1.0 } else { -1.0 },
                        );
                        let sup = (0..=200)
                            .map(|k| {
                                dist(kind, r, q + dir * (a + (b - a) * k as f64 / 200.0)).abs()
                            })
                            .fold(0.0, f64::max);
                        if sup > 1.0001 * z {
                            println!("SILENT-INTERVAL {i} {}", sup / z);
                        }
                    }
                } else {
                    *tally
                        .entry(format!("interval surface {kind} other"))
                        .or_default() += 1;
                }
            }
        }
    }
    for (k, v) in tally {
        println!("{v:7} {k}");
    }
}
