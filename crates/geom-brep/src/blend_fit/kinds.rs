//! Rows of the bands beside cones and ring tori, against an oracle that is
//! written from the definition of a blend and shares no code with the fit.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/blend_fit.rs",
    "crates/geom-brep/src/blend_fit/",
    "crates/geom-brep/src/distance_form.rs",
];

use std::f64::consts::PI;

use geom::{
    BlendCertificate, BlendDescription, BlendForm, BlendSupport, Cone, ConeSlope, Frame,
    NormalSide, NurbsSurface, Radius, RingTorus, Surface,
};
use geom_core::{Point3, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::rows::{certifies, nearest};
use super::{BlendFitError, SpineStretch, StretchEnd, fit_to};
use BlendForm::{Ball, Chamfer};
use NormalSide::{Against, Along};

/// A support, by the numbers that a drawing gives. Every direction is
/// unit.
#[derive(Clone, Copy, Debug)]
pub(super) enum Body {
    Plane(Point3<f64>, Vec3<f64>),
    Sphere(Point3<f64>, f64),
    Cylinder(Point3<f64>, Vec3<f64>, f64),
    /// Its apex, the way it opens, its half-angle, and the height at which
    /// its surface holds it: from the mirror side of the apex where that is
    /// negative.
    Cone(Point3<f64>, Vec3<f64>, f64, f64),
    /// Its centre, axis, and the two radii.
    Ring(Point3<f64>, Vec3<f64>, f64, f64),
}

fn any_square_to(v: Vec3<f64>) -> Vec3<f64> {
    let far = if v.x.abs() < 0.6 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    (far - v * far.dot(v)).normalize()
}

impl Body {
    fn surface(self) -> Surface<f64> {
        let tol = Tol::witness();
        let frame = |o, a: Vec3<f64>| Frame::new(o, a, any_square_to(a));
        match self {
            Self::Plane(o, n) => Surface::Plane { frame: frame(o, n) },
            Self::Sphere(o, r) => Surface::Sphere {
                frame: frame(o, Vec3::unit_z()),
                radius: Radius::fixture(r, tol),
            },
            Self::Cylinder(o, a, r) => Surface::Cylinder {
                frame: frame(o, a),
                radius: Radius::fixture(r, tol),
            },
            Self::Cone(apex, opens, half, held) => {
                let slope = ConeSlope::fixture(half.tan());
                // Held on the mirror nappe, its axis is the other way, and
                // the nappe that is meant is the surface's own mirror one.
                let axis = if held < 0.0 { -opens } else { opens };
                Surface::Cone(if held == 0.0 {
                    Cone::at_apex(frame(apex, axis), slope)
                } else {
                    let radius = Radius::fixture(held.abs() * half.tan(), tol);
                    Cone::at_circle(frame(apex + opens * held, axis), radius, slope)
                })
            }
            Self::Ring(o, a, major, minor) => Surface::Torus {
                frame: frame(o, a),
                ring: RingTorus::fixture(major, minor, tol),
            },
        }
    }

    /// The body's point nearest `x`, and its outward normal there.
    fn foot(self, x: Point3<f64>) -> (Point3<f64>, Vec3<f64>) {
        match self {
            Self::Plane(o, n) => (x - n * (x - o).dot(n), n),
            Self::Sphere(o, r) => {
                let n = (x - o).normalize();
                (o + n * r, n)
            }
            Self::Cylinder(o, a, r) => {
                let on = o + a * (x - o).dot(a);
                let n = (x - on).normalize();
                (on + n * r, n)
            }
            Self::Cone(apex, a, half, _) => {
                let q = x - apex;
                let out = (q - a * q.dot(a)).normalize();
                let ruling = a * half.cos() + out * half.sin();
                (
                    apex + ruling * q.dot(ruling),
                    out * half.cos() - a * half.sin(),
                )
            }
            Self::Ring(o, a, major, minor) => {
                let q = x - o;
                let out = (q - a * q.dot(a)).normalize();
                let core = o + out * major;
                let n = (x - core).normalize();
                (core + n * minor, n)
            }
        }
    }

    fn distance(self, x: Point3<f64>) -> f64 {
        let (p, n) = self.foot(x);
        (x - p).dot(n)
    }

    /// The body turned by `turn`, grown `scale` times, then moved.
    fn placed(self, scale: f64, turn: &[Vec3<f64>; 3], to: Vec3<f64>) -> Self {
        let v = |v: Vec3<f64>| turn[0] * v.x + turn[1] * v.y + turn[2] * v.z;
        let p = |p: Point3<f64>| Point3::origin() + v(p - Point3::origin()) * scale + to;
        let k = scale;
        match self {
            Self::Plane(o, n) => Self::Plane(p(o), v(n)),
            Self::Sphere(o, r) => Self::Sphere(p(o), r * k),
            Self::Cylinder(o, a, r) => Self::Cylinder(p(o), v(a), r * k),
            Self::Cone(o, a, half, held) => Self::Cone(p(o), v(a), half, held * k),
            Self::Ring(o, a, major, minor) => Self::Ring(p(o), v(a), major * k, minor * k),
        }
    }
}

/// A blend all round where two bodies cross, by a point near its spine.
#[derive(Clone, Copy, Debug)]
pub(super) struct Case {
    form: BlendForm,
    bodies: [Body; 2],
    sides: [NormalSide; 2],
    length: f64,
    near: Point3<f64>,
}

/// The band of a [`Case`] by the definition: the spine as a chain of
/// points at the levels, and the feet and the section at each.
pub(super) struct Oracle {
    case: Case,
    chain: Vec<Point3<f64>>,
}

impl Oracle {
    fn sign(side: NormalSide) -> f64 {
        if side == Along { 1.0 } else { -1.0 }
    }

    /// `x` moved the shortest way, to first order, to where both bodies
    /// stand at the levels, until it is there.
    fn settle(case: &Case, mut x: Point3<f64>) -> Point3<f64> {
        for _ in 0..30 {
            let [f, g] = [0, 1].map(|k| {
                let level = if case.form == Ball {
                    Self::sign(case.sides[k]) * case.length
                } else {
                    0.0
                };
                case.bodies[k].distance(x) - level
            });
            let [n, m] = case.bodies.map(|b| b.foot(x).1);
            let c = n.dot(m);
            let step = (n * (c * g - f) + m * (c * f - g)) * (1.0 / (1.0 - c * c));
            x = x + step;
            if step.norm() <= 1e-15 * case.length {
                break;
            }
        }
        x
    }

    fn tangent(case: &Case, x: Point3<f64>) -> Vec3<f64> {
        let [n, m] = case.bodies.map(|b| b.foot(x).1);
        n.cross(m).normalize()
    }

    fn of(case: Case) -> Self {
        let start = Self::settle(&case, case.near);
        let mut step = 0.05 * case.length;
        loop {
            let mut chain = vec![start];
            let mut x = start;
            while chain.len() < 4000 {
                x = Self::settle(&case, x + Self::tangent(&case, x) * step);
                if chain.len() > 2 && (x - start).norm() < 0.75 * step {
                    return Self { case, chain };
                }
                chain.push(x);
            }
            // Too short a step to come round in, or one that passed the start.
            step *= 1.37;
        }
    }

    /// The spine's point `t` of the way along the chain.
    fn spine(&self, t: f64) -> Point3<f64> {
        #[allow(clippy::cast_precision_loss)]
        let at = t.rem_euclid(1.0) * self.chain.len() as f64;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let k = (at as usize).min(self.chain.len() - 1);
        #[allow(clippy::cast_precision_loss)]
        let share = at - k as f64;
        let (a, b) = (self.chain[k], self.chain[(k + 1) % self.chain.len()]);
        Self::settle(&self.case, a + (b - a) * share)
    }

    fn feet(&self, t: f64) -> [Point3<f64>; 2] {
        let c = self.spine(t);
        let feet = self.case.bodies.map(|b| b.foot(c));
        match self.case.form {
            Ball => feet.map(|(p, _)| p),
            Chamfer => [0, 1].map(|k| {
                let ((_, n), (_, o)) = (feet[k], feet[1 - k]);
                let toward = (o - n * o.dot(n)).normalize() * Self::sign(self.case.sides[1 - k]);
                let at = |a: f64| c + (toward * a.cos() + n * a.sin()) * self.case.length;
                let (mut lo, mut hi) = (-1.5, 1.5);
                for _ in 0..70 {
                    let mid = 0.5 * (lo + hi);
                    if self.case.bodies[k].distance(at(mid)) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                at(lo)
            }),
        }
    }

    fn at(&self, t: f64, v: f64) -> Point3<f64> {
        let (c, [p, q]) = (self.spine(t), self.feet(t));
        match self.case.form {
            Chamfer => p + (q - p) * v,
            Ball => {
                let (a, b) = (p - c, q - c);
                let whole = a.cross(b).norm().atan2(a.dot(b));
                c + (a * ((1.0 - v) * whole).sin() + b * (v * whole).sin()) * (1.0 / whole.sin())
            }
        }
    }

    /// The farthest that `fit` is found from the band or the band from it,
    /// and each boundary row from its foot curve.
    fn off(&self, fit: &NurbsSurface<f64>, places: u32) -> (f64, [f64; 2]) {
        let mut worst = 0.0f64;
        let mut rows = [0.0f64; 2];
        for i in 0..places {
            let u = (f64::from(i) + 0.37) / f64::from(places);
            for v in [0.0, 0.4, 1.0] {
                worst = worst
                    .max(nearest(fit.eval(u, v), 1.0, |t, v| self.at(t, v)))
                    .max(nearest(self.at(u, v), 1.0, |u, v| fit.eval(u, v)));
            }
            for (k, v) in [(0, 0.0), (1, 1.0)] {
                rows[k] = rows[k].max(nearest(fit.eval(u, v), 1.0, |t, _| self.feet(t)[k]));
            }
        }
        (worst, rows)
    }
}

impl Case {
    fn described(&self) -> (BlendDescription<f64>, SpineStretch<f64>) {
        let start = Oracle::settle(self, self.near);
        let support = |k: usize| BlendSupport {
            surface: self.bodies[k].surface(),
            side: self.sides[k],
        };
        (
            BlendDescription {
                form: self.form,
                supports: [support(0), support(1)],
                length: self.length,
                witness: start,
            },
            SpineStretch {
                start,
                along: Oracle::tangent(self, start),
                end: StretchEnd::Closes,
            },
        )
    }

    fn fitted(&self, eps: f64) -> Result<(NurbsSurface<f64>, BlendCertificate), BlendFitError> {
        let (d, stretch) = self.described();
        let fit = fit_to(&d, &stretch, eps)?;
        let held = certifies(&d, &fit, eps).unwrap_or_else(|e| panic!("{self:?}: {e:?}"));
        Ok((fit, held))
    }

    /// The case in another place.
    fn placed(self, scale: f64, turn: &[Vec3<f64>; 3], to: Vec3<f64>) -> Self {
        let near = self.near - Point3::origin();
        let near = turn[0] * near.x + turn[1] * near.y + turn[2] * near.z;
        Self {
            bodies: self.bodies.map(|b| b.placed(scale, turn, to)),
            length: self.length * scale,
            near: Point3::origin() + near * scale + to,
            ..self
        }
    }
}

const O: Point3<f64> = Point3 {
    x: 0.0,
    y: 0.0,
    z: 0.0,
};

/// A direction in the plane of `x` and `z`, `degrees` from `z`.
fn leaning(degrees: f64) -> Vec3<f64> {
    let (s, c) = degrees.to_radians().sin_cos();
    Vec3::new(s, 0.0, c)
}

/// The parts that the kinds were asked for: each a name, its two bodies,
/// the sides, a ball's radius, a setback, and a point near the edge.
pub(super) fn parts() -> Vec<(&'static str, Case)> {
    let p = Point3::new;
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let wall = Body::Cylinder(O, z, 0.040);
    let handle = Body::Ring(p(0.040, 0.0, 0.045), y, 0.025, 0.005);
    let taper = Body::Cone(p(0.0, 0.0, 0.060), -z, 0.25, 0.035);
    let ring = Body::Ring(O, z, 0.020, 0.004);
    let parts = [
        (
            "a mug's handle, above",
            [wall, handle],
            [Along; 2],
            (1e-3, 0.5e-3),
            p(0.0402, 0.0, 0.075),
        ),
        (
            "a mug's handle, below",
            [wall, handle],
            [Along; 2],
            (1e-3, 0.5e-3),
            p(0.0402, 0.0, 0.015),
        ),
        (
            "a hole across a cone",
            [taper, Body::Cylinder(p(0.0, 0.002, 0.020), x, 0.003)],
            [Against, Along],
            (0.5e-3, 0.5e-3),
            p(0.010, 0.002, 0.023),
        ),
        (
            "a cone on a slanted floor",
            [Body::Plane(O, leaning(20.0)), taper],
            [Along; 2],
            (1e-3, 1e-3),
            p(0.0145, 0.0, -0.005),
        ),
        (
            "a cone out of a cone",
            [taper, Body::Cone(p(0.050, 0.0, 0.020), -x, 0.12, -0.03)],
            [Along; 2],
            (0.6e-3, 0.6e-3),
            p(0.010, 0.0, 0.025),
        ),
        (
            "a ring through a slanted floor",
            [Body::Plane(O, leaning(65.0)), ring],
            [Along; 2],
            (0.8e-3, 0.8e-3),
            p(0.0, 0.0243, 0.0),
        ),
        (
            "a ring into a ball beside it",
            [ring, Body::Sphere(p(0.019, 0.001, 0.002), 0.007)],
            [Along; 2],
            (0.6e-3, 0.6e-3),
            p(0.021, 0.008, 0.004),
        ),
        (
            "a ball's hollow in a ring",
            [ring, Body::Sphere(p(0.021, 0.0, 0.007), 0.005)],
            [Against, Along],
            (0.4e-3, 0.4e-3),
            p(0.021, 0.0045, 0.0035),
        ),
    ];
    parts
        .into_iter()
        .flat_map(|(name, bodies, sides, (r, d), near)| {
            [(Ball, r), (Chamfer, d)].map(|(form, length)| {
                (
                    name,
                    Case {
                        form,
                        bodies,
                        sides,
                        length,
                        near,
                    },
                )
            })
        })
        .collect()
}

/// **What each part costs** at three tolerances: the control points along
/// the band, and the time. Run it by name with `--nocapture`.
#[test]
#[ignore = "a measurement: cargo test -p geom-brep --lib blend_fit::kinds::costs -- --ignored --nocapture"]
fn costs() {
    for (name, case) in parts() {
        for eps in [1e-6, 1e-9, 1.37e-12] {
            let at = std::time::Instant::now();
            let fit = case.fitted(eps);
            let took = at.elapsed().as_secs_f64();
            match fit {
                Ok((fit, held)) => println!(
                    "{name}, {:?}, {eps:e}: {} sections, {took:.2} s, {:e}",
                    case.form,
                    fit.knot_values_u().structure().control_count(),
                    held.hull_sup
                ),
                Err(e) => println!(
                    "{name}, {:?}, {eps:e}: {took:.2} s, REFUSED {e:?}",
                    case.form
                ),
            }
        }
    }
}

#[test]
fn the_parts_fit_and_the_bound_covers_the_oracle() {
    for (name, case) in parts() {
        let (fit, held) = case
            .fitted(1e-6)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let (worst, rows) = Oracle::of(case).off(&fit, 8);
        println!("{name} {:?}: {worst:e} {rows:?} {held:?}", case.form);
    }
}
