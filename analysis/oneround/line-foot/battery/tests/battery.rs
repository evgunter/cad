//! **The line-foot battery**: bodies and lines the suites do not hold,
//! read through the public doors on whichever tree this crate sits in,
//! one TSV row per reading on stdout. `tally.py` beside it compares two
//! trees' rows.
//!
//! - `door`: a line against a cylinder, a sphere, a cone and a torus
//!   (`geom_brep::curve_face::cross`), tangent at a point `P` moved `h`
//!   inward along the normal (`h > 0` crosses twice, `h < 0` misses,
//!   exactly), stated `D` along itself from its foot, the quadric at the
//!   origin or near the session box's edge.
//! - `contain`: a point `δ` off a wall of a body built through the
//!   public doors (`topo::point_in_solid`), and the shallow-ray family: a
//!   point whose first schedule ray (`+x`) grazes a wall `g` inside it,
//!   `L` before the graze; truth by the analytic distance.
//!
//! The run's ε is `CAD_TOLERANCE_EPS`, one process per ε.
//!
//! Columns: family, kind, eps, place, a, b, truth (signed length; the
//! verdict is judged against it outside `Kε`), verdict.

use core::f64::consts::{PI, TAU};
use geom::Curve3;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};

/// A tiny xorshift, seeded per family: the rows are a fixture.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                return v * (1.0 / n);
            }
        }
    }
}

fn frame(c: Point3<f64>, axis: Vec3<f64>, m: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(c, axis, m)
}

/// The door family's surface, its tangent point, outward normal there,
/// a direction in the tangent plane, and the scale a span is read over.
fn door_pose(
    kind: &str,
    rng: &mut Rng,
    c: Point3<f64>,
    tol: Tol,
) -> (geom::Surface<f64>, Point3<f64>, Vec3<f64>, Vec3<f64>, f64) {
    let axis = rng.unit();
    let m = rng.unit().cross(axis).normalize();
    let e = axis.cross(m);
    match kind {
        "cylinder" => {
            let r = 1.0;
            let beta = rng.range(0.2, PI / 2.0);
            let d = axis * beta.cos() + e * beta.sin();
            (
                geom::Surface::Cylinder {
                    frame: frame(c, axis, m),
                    radius: geom::Radius::fixture(r, tol),
                },
                c + m * r,
                m,
                d,
                r,
            )
        }
        "sphere" => {
            let r = 1.0;
            let beta = rng.range(0.0, TAU);
            let d = axis * beta.cos() + e * beta.sin();
            (
                geom::Surface::Sphere {
                    frame: frame(c, axis, m),
                    radius: geom::Radius::fixture(r, tol),
                },
                c + m * r,
                m,
                d,
                r,
            )
        }
        "cone" => {
            let alpha: f64 = [0.3, 0.785, 1.2][(rng.next() * 3.0) as usize % 3];
            let s = 1.0;
            let g = axis * alpha.cos() + m * alpha.sin();
            let nu = axis * (-alpha.sin()) + m * alpha.cos();
            let beta = rng.range(-1.0, 1.0);
            let d = e * beta.cos() + g * beta.sin();
            (
                geom::Surface::Cone(geom::Cone::at_apex(
                    frame(c, axis, m),
                    geom::ConeSlope::fixture_half_angle(alpha),
                )),
                c + g * s,
                nu,
                d,
                s / 4.0,
            )
        }
        _ => {
            let (big, small) = (1.0, 0.3);
            let beta = rng.range(0.0, TAU);
            let d = axis * beta.cos() + e * beta.sin();
            (
                geom::Surface::Torus {
                    frame: frame(c, axis, m),
                    ring: geom::RingTorus::fixture(big, small, tol),
                },
                c + m * (big + small),
                m,
                d,
                small / 2.0,
            )
        }
    }
}

fn first_word(s: &str) -> String {
    s.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .find(|w| !w.is_empty())
        .unwrap_or("")
        .to_owned()
}

fn door(out: &mut Vec<String>) {
    {
        let tol = Tol::witness();
        let eps = tol.eps();
        let band = Band::linear(tol).unwrap();
        for kind in ["cylinder", "sphere", "cone", "torus"] {
            let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ kind.len() as u64);
            for (place, c) in [
                ("origin", Point3::new(0.3, -0.2, 0.1)),
                ("edge", Point3::new(700.0, -650.0, 600.0)),
            ] {
                for _ in 0..12 {
                    let (surface, p, nu, d, scale) = door_pose(kind, &mut rng, c, tol);
                    for big in [1.0, 30.0, 300.0, 1000.0, 2500.0] {
                        for k in [
                            -100.0, -20.0, -10.0, -3.0, -1.0, -0.3, 0.3, 1.0, 3.0, 10.0, 20.0,
                            100.0, 1e4,
                        ] {
                            let h = k * eps;
                            let foot = p - nu * h;
                            let q = foot - d * big;
                            let line = Curve3::line(q, geom::stated_direction(d));
                            let span = (big - scale, big + scale);
                            let got = geom_brep::curve_face::cross(
                                &geom_brep::curve_pair::Span::new(&line, span),
                                &surface,
                                band,
                            );
                            let verdict = match got {
                                Ok(c) => format!("meet{}", c.meetings.len()),
                                Err(r) => format!(
                                    "refused:{}",
                                    r.windows
                                        .first()
                                        .map(|w| first_word(&format!("{:?}", w.why)))
                                        .unwrap_or_default()
                                ),
                            };
                            out.push(format!(
                                "door\t{kind}\t{eps:e}\t{place}\t{big}\t{k}\t{h:e}\t{verdict}"
                            ));
                        }
                    }
                }
            }
        }
    }
}

/// A body of `kind` in its own frame, and its signed distance and the
/// wall points the families probe.
fn body(kind: &str, tol: Tol) -> topo::Body<f64> {
    match kind {
        "cylinder" => sweep::test_support::extruded(
            profile::SketchPlane::<f64>::xy(),
            vec![profile::RawLoop::new([(
                Point2::new(1.0, 0.0),
                profile::Segment::Arc(geom_core::Arc2 {
                    centre: Point2::new(0.0, 0.0),
                    radius: 1.0,
                    sweep: TAU,
                }),
            )])],
            2.0,
            tol,
        ),
        "sphere" => sweep::test_support::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol),
        "cone" => sweep::test_support::revolved_about_y(
            sweep::test_support::corners(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.5)]),
            sweep::Revolution::Full,
            tol,
        ),
        _ => sweep::test_support::revolved_about_y(
            sweep::test_support::arc_polygon(2, 0.3, Point2::new(1.0, 0.0)),
            sweep::Revolution::Full,
            tol,
        ),
    }
}

/// The signed distance of `x` (the body's own frame) from `kind`'s
/// curved wall, negative inside; the families keep clear of the caps.
fn signed(kind: &str, x: Point3<f64>) -> f64 {
    match kind {
        "cylinder" => (x.x * x.x + x.y * x.y).sqrt() - 1.0,
        "sphere" => (x - Point3::new(0.0, 0.0, 0.0)).norm() - 1.0,
        "cone" => {
            let rho = (x.x * x.x + x.z * x.z).sqrt();
            (1.5 * rho + x.y - 1.5) / (1.5f64 * 1.5 + 1.0).sqrt()
        }
        _ => {
            let rho = (x.x * x.x + x.z * x.z).sqrt();
            ((rho - 1.0).powi(2) + x.y * x.y).sqrt() - 0.3
        }
    }
}

/// A point of `kind`'s wall clear of its caps, and the outward normal.
fn wall_point(kind: &str, rng: &mut Rng) -> (Point3<f64>, Vec3<f64>) {
    let th = rng.range(0.0, TAU);
    match kind {
        "cylinder" => {
            let n = Vec3::new(th.cos(), th.sin(), 0.0);
            (Point3::new(n.x, n.y, rng.range(0.4, 1.6)), n)
        }
        "sphere" => {
            let n = rng.unit();
            (Point3::new(n.x, n.y, n.z), n)
        }
        "cone" => {
            let y = rng.range(0.3, 1.1);
            let rho = (1.5 - y) / 1.5;
            let (s, c) = th.sin_cos();
            let n = Vec3::new(1.5 * c, 1.0, 1.5 * s) * (1.0 / (1.5f64 * 1.5 + 1.0).sqrt());
            (Point3::new(rho * c, y, rho * s), n)
        }
        _ => {
            let ph = rng.range(0.0, TAU);
            let (s, c) = th.sin_cos();
            let n = Vec3::new(ph.cos() * c, ph.sin(), ph.cos() * s);
            let rho = 1.0 + 0.3 * ph.cos();
            (Point3::new(rho * c, 0.3 * ph.sin(), rho * s), n)
        }
    }
}

/// A wall point whose outward normal is square to `+x`, so the first
/// schedule ray grazes the wall there, and the wall's radius of
/// curvature along `x` there.
fn graze_point(kind: &str, rng: &mut Rng) -> (Point3<f64>, Vec3<f64>) {
    match kind {
        "cylinder" => (
            Point3::new(0.0, 1.0, rng.range(0.4, 1.6)),
            Vec3::new(0.0, 1.0, 0.0),
        ),
        "sphere" => {
            let a = rng.range(-1.0, 1.0);
            let n = Vec3::new(0.0, a.cos(), a.sin());
            (Point3::new(0.0, n.y, n.z), n)
        }
        "cone" => {
            let y = rng.range(0.3, 1.1);
            let n = Vec3::new(0.0, 1.0, 1.5) * (1.0 / (1.5f64 * 1.5 + 1.0).sqrt());
            (Point3::new(0.0, y, (1.5 - y) / 1.5), n)
        }
        _ => {
            let ph = rng.range(-1.2, 1.2);
            let n = Vec3::new(0.0, ph.sin(), ph.cos());
            (Point3::new(0.0, 0.3 * ph.sin(), 1.0 + 0.3 * ph.cos()), n)
        }
    }
}

fn contain(out: &mut Vec<String>) {
    {
        let tol = Tol::witness();
        let eps = tol.eps();
        let band = Band::linear(tol).unwrap();
        for kind in ["cylinder", "sphere", "cone", "torus"] {
            let own = body(kind, tol);
            for (place, at) in [
                ("origin", Vec3::new(0.0, 0.0, 0.0)),
                ("edge", Vec3::new(600.0, -550.0, 500.0)),
            ] {
                let moved = topo::transform_rigid(
                    &own,
                    &geom_core::test_support::rigid(&Affine3::translation(at), tol),
                )
                .unwrap();
                let read = |x: Point3<f64>| {
                    let q = x + at;
                    match topo::point_in_solid(&moved, q, band, tol) {
                        Ok(s) => format!("{s:?}"),
                        Err(e) => format!("refused:{}", first_word(&format!("{e:?}"))),
                    }
                };
                let mut rng = Rng(0x2545_f491_4f6c_dd1d ^ kind.len() as u64);
                for _ in 0..8 {
                    let (p, n) = wall_point(kind, &mut rng);
                    for k in [
                        -1e5, -100.0, -30.0, -10.0, -3.0, -1.0, 1.0, 3.0, 10.0, 30.0, 100.0, 1e5,
                    ] {
                        let x = p + n * (k * eps);
                        let truth = signed(kind, x);
                        out.push(format!(
                            "contain\t{kind}\t{eps:e}\t{place}\twall\t{k}\t{truth:e}\t{}",
                            read(x)
                        ));
                    }
                }
                for _ in 0..8 {
                    let (p, n) = graze_point(kind, &mut rng);
                    for g in [3.0, 10.0, 30.0, 100.0, 1e3, 1e4] {
                        for l in [1e-4, 1e-2, 0.2] {
                            let x = p - n * (g * eps) - Vec3::new(l, 0.0, 0.0);
                            let truth = signed(kind, x);
                            out.push(format!(
                                "contain\t{kind}\t{eps:e}\t{place}\tshallow\t{g}:{l}\t{truth:e}\t{}",
                                read(x)
                            ));
                        }
                    }
                }
            }
        }
    }
}

fn main() {
    let mut out = Vec::new();
    let which = std::env::args().nth(1).unwrap_or_default();
    if which != "contain" {
        door(&mut out);
    }
    if which != "door" {
        contain(&mut out);
    }
    for line in out {
        println!("{line}");
    }
}
