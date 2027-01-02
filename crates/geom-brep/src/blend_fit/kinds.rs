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
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::spline::KnotVector;
use geom_core::spline::compose::patch::PatchSpans;
use geom_core::{Point3, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

use super::certificate::{Spine, chamfer_cell, contraction, foot_reading, spline_through};
use super::rows::{certifies, closed_chamfer};
use super::spine::{Band, Guide};
use super::support::{Support, Track};
use super::{BlendCertError, BlendFitError, BlendLimb, SpineStretch, StretchEnd, fit_to};
use BlendForm::{Ball, Chamfer};
use NormalSide::{Against, Along};

/// A support, by the numbers that a drawing gives. Every direction is
/// unit.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Body {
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
    pub(crate) fn surface(self) -> Surface<f64> {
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
    pub(crate) fn foot(self, x: Point3<f64>) -> (Point3<f64>, Vec3<f64>) {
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

    pub(crate) fn distance(self, x: Point3<f64>) -> f64 {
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
pub(crate) struct Case {
    pub(crate) form: BlendForm,
    pub(crate) bodies: [Body; 2],
    pub(crate) sides: [NormalSide; 2],
    pub(crate) length: f64,
    pub(crate) near: Point3<f64>,
}

/// The band of a [`Case`] by the definition: the spine as a chain of
/// points at the levels, and the feet and the section at each.
pub(crate) struct Oracle {
    case: Case,
    chain: Vec<Point3<f64>>,
}

impl Oracle {
    fn sign(side: NormalSide) -> f64 {
        if side == Along { 1.0 } else { -1.0 }
    }

    /// How far each body stands from its level at `x`.
    fn residuals(case: &Case, x: Point3<f64>) -> [f64; 2] {
        [0, 1].map(|k| {
            let level = if case.form == Ball {
                Self::sign(case.sides[k]) * case.length
            } else {
                0.0
            };
            case.bodies[k].distance(x) - level
        })
    }

    /// `x` moved the shortest way, to first order, to where both bodies
    /// stand at the levels, until it is there.
    fn settle(case: &Case, mut x: Point3<f64>) -> Point3<f64> {
        for _ in 0..30 {
            let [f, g] = Self::residuals(case, x);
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

    pub(crate) fn tangent(case: &Case, x: Point3<f64>) -> Vec3<f64> {
        let [n, m] = case.bodies.map(|b| b.foot(x).1);
        n.cross(m).normalize()
    }

    pub(crate) fn of(case: Case) -> Self {
        let start = Self::settle(&case, case.near);
        let ahead = Self::tangent(&case, start);
        let mut chain = vec![start];
        let (mut x, mut t) = (start, ahead);
        let mut step = 0.01 * case.length;
        while chain.len() < 100_000 {
            let next = Self::settle(&case, x + t * step);
            let turned = Self::tangent(&case, next);
            // The spine can be a loop far smaller than the blend.
            if t.dot(turned) < 0.998 {
                step *= 0.5;
                continue;
            }
            let (before, after) = ((x - start).dot(ahead), (next - start).dot(ahead));
            if before < 0.0 && after >= 0.0 && (next - start).norm() <= 2.0 * step {
                return Self { case, chain };
            }
            chain.push(next);
            if t.dot(turned) > 0.9998 {
                step = (1.3 * step).min(0.3 * case.length);
            }
            (x, t) = (next, turned);
        }
        panic!("the oracle's spine does not close: {case:?}");
    }

    /// The spine's point `t` of the way along the chain.
    pub(crate) fn spine(&self, t: f64) -> Point3<f64> {
        #[allow(clippy::cast_precision_loss)]
        let at = t.rem_euclid(1.0) * self.chain.len() as f64;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let k = (at as usize).min(self.chain.len() - 1);
        #[allow(clippy::cast_precision_loss)]
        let share = at - k as f64;
        let (a, b) = (self.chain[k], self.chain[(k + 1) % self.chain.len()]);
        Self::settle(&self.case, a + (b - a) * share)
    }

    pub(crate) fn feet(&self, t: f64) -> [Point3<f64>; 2] {
        Self::feet_at(&self.case, self.spine(t))
    }

    /// The feet of the section at the spine point `c`.
    fn feet_at(case: &Case, c: Point3<f64>) -> [Point3<f64>; 2] {
        let feet = case.bodies.map(|b| b.foot(c));
        match case.form {
            Ball => feet.map(|(p, _)| p),
            Chamfer => [0, 1].map(|k| {
                let ((_, n), (_, o)) = (feet[k], feet[1 - k]);
                let toward = (o - n * o.dot(n)).normalize() * Self::sign(case.sides[1 - k]);
                let at = |a: f64| c + (toward * a.cos() + n * a.sin()) * case.length;
                let (mut lo, mut hi) = (-1.5, 1.5);
                for _ in 0..70 {
                    let mid = 0.5 * (lo + hi);
                    if case.bodies[k].distance(at(mid)) < 0.0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                at(lo)
            }),
        }
    }

    /// The least that a foot goes along the edge as its spine point goes
    /// on by one: not above zero where neighbouring sections meet, and the
    /// band folds.
    fn least_advance(&self) -> f64 {
        const PLACES: u32 = 4096;
        let step = 1e-3 / f64::from(PLACES);
        (0..PLACES)
            .flat_map(|k| {
                let t = f64::from(k) / f64::from(PLACES);
                let (c, d) = (self.spine(t), self.spine(t + step));
                let along = Self::tangent(&self.case, c);
                let (f, g) = (self.feet(t), self.feet(t + step));
                [0, 1].map(|i| (g[i] - f[i]).dot(along) / (d - c).dot(along))
            })
            .fold(f64::INFINITY, f64::min)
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
    /// and each boundary row from its foot curve. A section of the one is
    /// held against the section of the other whose two feet are nearest its
    /// own, so what is found is at least the distance.
    fn off(&self, fit: &NurbsSurface<f64>, places: u32) -> (f64, [f64; 2]) {
        let ends = |u: f64| [fit.eval(u, 0.0), fit.eval(u, 1.0)];
        let apart =
            |[a, b]: [Point3<f64>; 2], [p, q]: [Point3<f64>; 2]| [a.distance(p), b.distance(q)];
        let most = |[a, b]: [f64; 2]| a.max(b);
        let mut worst = 0.0f64;
        let mut rows = [0.0f64; 2];
        for i in 0..places {
            let at = (f64::from(i) + 0.43) / f64::from(places);
            let (mine, theirs) = (ends(at), self.feet(at));
            let t = least(|t| most(apart(mine, self.feet(t))));
            let u = least(|u| most(apart(ends(u), theirs)));
            let there = apart(mine, self.feet(t));
            for (row, there) in rows.iter_mut().zip(there) {
                *row = row.max(there);
            }
            worst = worst.max(most(there)).max(most(apart(ends(u), theirs)));
            for v in [0.2, 0.5, 0.8] {
                let (p, q) = (fit.eval(at, v), self.at(at, v));
                let there = |w: f64| self.at(t, w).distance(p);
                let back = |w: f64| fit.eval(u, w).distance(q);
                worst = worst.max(there(least(there))).max(back(least(back)));
            }
        }
        (worst, rows)
    }
}

/// Where in `[0, 1]` `f` is least: over a grid, then by ever smaller steps
/// about the best.
pub(crate) fn least(f: impl Fn(f64) -> f64) -> f64 {
    let grid = (0..=512).map(|k| f64::from(k) / 512.0);
    let (mut best, mut at) = grid
        .map(|x| (f(x), x))
        .fold((f64::INFINITY, 0.0), |a, b| if b.0 < a.0 { b } else { a });
    let mut step = 1.0 / 512.0;
    while step > 1e-15 {
        let near = [at - step, at + step].map(|x| (f(x.clamp(0.0, 1.0)), x.clamp(0.0, 1.0)));
        match near.into_iter().find(|(d, _)| *d < best) {
            Some((d, x)) => (best, at) = (d, x),
            None => step *= 0.5,
        }
    }
    at
}

impl Case {
    pub(crate) fn described(&self) -> (BlendDescription<f64>, SpineStretch<f64>) {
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

    pub(crate) fn fitted(
        &self,
        eps: f64,
    ) -> Result<(NurbsSurface<f64>, BlendCertificate), BlendFitError> {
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
pub(crate) fn parts() -> Vec<(&'static str, Case)> {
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

/// **Each part fits at 1e-6 and at the run's ε, and the bound covers the
/// oracle's distance both ways**, and each row's its foot curve's.
/// *Breaks if* a kind's distance, normal or bend is wrong.
#[test]
fn the_parts_fit_and_the_bound_covers_the_oracle() {
    let run = Tol::witness().eps();
    for (name, case) in parts() {
        let oracle = Oracle::of(case);
        for eps in if run == 1e-6 {
            vec![run]
        } else {
            vec![1e-6, run]
        } {
            let what = format!("{name}, {:?}, {eps:e}", case.form);
            let (fit, held) = case.fitted(eps).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert!(held.hull_sup <= eps, "{what}: {held:?}");
            let (worst, rows) = oracle.off(&fit, 8);
            // What the oracle's own numbers are out by, of a tenth of a metre.
            let slack = 1e-15;
            let within = worst <= held.hull_sup + slack
                && (0..2).all(|k| rows[k] <= held.feet_sup[k] + slack);
            assert!(within, "{what}: {worst:e}, {rows:?} against {held:?}");
        }
    }
}

/// A crossing of two bodies, one of them a cone or a ring, about a length
/// of 1: a body, and a smaller one that goes through its surface at up to
/// 45 degrees from the normal.
fn any_case(rng: &mut Rng, wild: bool) -> Case {
    loop {
        let about = |rng: &mut Rng| {
            let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
            Vec3::new(c, s, 0.0)
        };
        let z = Vec3::unit_z();
        let held = |rng: &mut Rng, by: f64| [0.0, by, -by][rng.below(3)];
        // The first body, a point near it, and how sharply it bends there.
        let (body, at, room) = match rng.below(5) {
            0 => (Body::Plane(O, z), O, 4.0),
            1 => (Body::Sphere(O, 1.0), O + about(rng), 1.0),
            2 => (Body::Cylinder(O, z, 1.0), O + about(rng), 1.0),
            3 => {
                let half = rng.range(0.03, 1.3);
                let up = 1.0 / half.tan();
                let by = up * rng.range(0.3, 1.5);
                (
                    Body::Cone(O, z, half, held(rng, by)),
                    O + about(rng) + z * up,
                    1.0,
                )
            }
            _ => {
                let major = rng.log_uniform(1.15, 20.0);
                let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
                let at = O + about(rng) * (major + c) + z * s;
                (Body::Ring(O, z, major, 1.0), at, (major + c).min(1.0))
            }
        };
        let (at, n) = body.foot(at);
        let b = room * rng.range(0.1, if wild { 0.9 } else { 0.4 });
        let lean = n;
        let side = any_square_to(lean);
        let turn = rng.range(0.0, 2.0 * PI);
        let side = side * turn.cos() + lean.cross(side) * turn.sin();
        let tilt = rng.range(0.0, if wild { 0.42 } else { 0.25 } * PI);
        let along = lean * tilt.cos() + side * tilt.sin();
        let out = any_square_to(along);
        let turn = rng.range(0.0, 2.0 * PI);
        let out = out * turn.cos() + along.cross(out) * turn.sin();
        // A cone that spreads as far as it leans may never come out.
        let spread = if wild {
            0.6
        } else {
            0.02 + 0.5 * (0.25 * PI - tilt)
        };
        let other = match rng.below(4) {
            0 => Body::Cylinder(at, along, b),
            1 => Body::Sphere(at + n * (b * rng.range(-0.5, 0.5)), b),
            2 => {
                let half = rng.range(0.02, spread);
                let up = b / half.tan();
                let opens = if rng.unit() < 0.5 { along } else { -along };
                let by = up * rng.range(0.3, 1.5);
                Body::Cone(at - opens * up, opens, half, held(rng, by))
            }
            _ => {
                let major = b * rng.log_uniform(1.3, 12.0);
                Body::Ring(at + out * major, along.cross(out), major, b)
            }
        };
        let general = |b: Body| matches!(b, Body::Cone(..) | Body::Ring(..));
        if !(general(body) || general(other)) {
            continue;
        }
        let near = at + out * -b;
        let swap = usize::from(rng.unit() < 0.5);
        return Case {
            form: [Ball, Chamfer][rng.below(2)],
            bodies: [[body, other], [other, body]][swap],
            sides: [(); 2].map(|()| [Along, Against][rng.below(2)]),
            length: b * rng.range(0.03, if wild { 1.5 } else { 0.2 }),
            near,
        };
    }
}

/// A frame turned any way.
fn any_turn(rng: &mut Rng) -> [Vec3<f64>; 3] {
    let a = Vec3::new(
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
        rng.range(-1.0, 1.0),
    )
    .normalize();
    let b = any_square_to(a);
    let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
    let b = b * c + a.cross(b) * s;
    [a, b, a.cross(b)]
}

/// A crossing put anywhere, at any size: from a tenth of a millimetre to
/// ten metres, and up to ten thousand times its size from the origin. With
/// it a tolerance for it, and what the oracle's own numbers are out by.
fn anywhere(rng: &mut Rng, wild: bool) -> (Case, f64, f64) {
    loop {
        let case = any_case(rng, wild);
        let scale = rng.log_uniform(1e-4, 10.0);
        let to = any_turn(rng)[0] * (scale * rng.log_uniform(1e-2, 1e4));
        let case = case.placed(scale, &any_turn(rng), to);
        // No finer than the coordinates out there hold it.
        let least = 3e-13 * (to.norm() + scale);
        let eps = (case.length * rng.log_uniform(1e-6, 1e-2)).max(least);
        if eps <= 0.02 * case.length {
            return (case, eps, 1e-14 * (to.norm() + scale * 30.0));
        }
    }
}

/// The oracle on a certified fit of an [`anywhere`].
fn holds((case, eps, slack): (Case, f64, f64), fit: &NurbsSurface<f64>, held: &BlendCertificate) {
    let (worst, rows) = Oracle::of(case).off(fit, 4);
    assert!(
        worst <= held.hull_sup + slack && (0..2).all(|k| rows[k] <= held.feet_sup[k] + slack),
        "{case:?} at {eps:e}: {worst:e}, {rows:?} against {held:?}, {}",
        fuzz::replay()
    );
}

/// **Every ordinary crossing with a cone or a ring has its band, and the
/// bound holds of it**: a body through another's surface, up to 0.4 of its
/// radius there and 45 degrees aslant, blended by up to a fifth of its own.
/// One that cannot be read at some place is allowed, where the band folds.
/// *Breaks if* the fit or the certificate turns on where the part is, how
/// large it is, or how a cone is held.
#[test]
fn an_ordinary_crossing_fits_wherever_it_is() {
    let mut rng = fuzz::start("blend-kinds");
    for _ in 0..fuzz::scaled(12) {
        let (case, eps, slack) = anywhere(&mut rng, false);
        match case.fitted(eps) {
            Ok((fit, held)) => holds((case, eps, slack), &fit, &held),
            Err(e) => {
                let advance = Oracle::of(case).least_advance();
                assert!(
                    matches!(
                        e,
                        BlendFitError::Unreadable { .. } | BlendFitError::Folds { .. }
                    ) && advance <= 0.0,
                    "{case:?} at {eps:e}: {e:?}, {advance}, {}",
                    fuzz::replay()
                );
            }
        }
    }
}

/// **What certifies of a wild crossing is right**: nearly as wide as the
/// body it goes through, up to 75 degrees aslant, and blended by up to one
/// and a half times its radius. Many fold or are lost, and refuse, and one
/// that is said to fold does. *Breaks if* the certificate admits a band
/// where a premise of it fails.
#[test]
fn a_wild_crossing_is_refused_or_its_bound_holds() {
    let mut rng = fuzz::start("blend-kinds-wild");
    for _ in 0..fuzz::scaled(12) {
        let (case, eps, slack) = anywhere(&mut rng, true);
        match case.fitted(eps) {
            Ok((fit, held)) => holds((case, eps, slack), &fit, &held),
            Err(BlendFitError::Folds { .. }) => {
                let advance = Oracle::of(case).least_advance();
                assert!(advance <= 0.0, "{case:?}: {advance}, {}", fuzz::replay());
            }
            Err(_) => {}
        }
    }
}

/// Any body that the fit serves, about a length of 1, and a point of it.
fn any_body(rng: &mut Rng) -> (Body, Point3<f64>) {
    let z = Vec3::unit_z();
    let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
    let out = Vec3::new(c, s, 0.0);
    let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
    match rng.below(4) {
        0 => (Body::Sphere(O, 1.0), O + out * c + z * s),
        1 => (Body::Cylinder(O, z, 1.0), O + out),
        2 => {
            let half = rng.range(0.03, 1.4);
            let up = 1.0 / half.tan();
            let held = up * [0.0, 0.7, -0.7][rng.below(3)];
            (Body::Cone(O, z, half, held), O + out + z * up)
        }
        _ => {
            let major = 1.0 + rng.log_uniform(0.02, 20.0);
            (Body::Ring(O, z, major, 1.0), O + out * (major + c) + z * s)
        }
    }
}

/// **A circle that is told to meet a support once on each side does**: the
/// support's distance changes sign once on each half of it. *Breaks if* a
/// radius of a resting ball is taken too long, or the bound past
/// `d²(1/t² + 1/T²) = 4`.
#[test]
fn a_circle_told_to_have_one_foot_each_side_has() {
    let mut rng = fuzz::start("one-foot-each-side");
    for _ in 0..fuzz::scaled(4000) {
        let (body, s) = any_body(&mut rng);
        let support = Support::of(0, &body.surface(), s, 0.0).unwrap();
        let d = rng.log_uniform(0.05, 4.0);
        if !support.has_one_foot_each_side(s, d) {
            continue;
        }
        let n = body.foot(s).1;
        let b = any_square_to(n);
        let turn = rng.range(0.0, 2.0 * PI);
        let side = b * turn.cos() + n.cross(b) * turn.sin();
        for side in [side, -side] {
            let off = |k: u32| {
                let (sin, cos) = (PI * (f64::from(k) / 800.0 - 0.5)).sin_cos();
                body.distance(s + (side * cos + n * sin) * d) > 0.0
            };
            let changes = (0..800).filter(|&k| off(k) != off(k + 1)).count();
            assert_eq!(changes, 1, "{body:?} at {s:?}, {d}");
        }
    }
}

/// **The setback is told to have its feet as far as it has them**, on the
/// supports where that is a number: all the way round a cylinder and a
/// sphere, `2R`; along a flat cone's ruling towards its apex, short of it;
/// from a ring's tube as far as across the tube, and across its hole.
/// *Breaks if* the bound is much too short, which refuses a band that
/// exists, or reaches where a foot is lost.
#[test]
fn a_setback_is_told_its_feet_about_as_far_as_it_has_them() {
    let z = Vec3::unit_z();
    let x = Point3::new(1.0, 0.0, 0.0);
    let flat = 80.0_f64.to_radians();
    let fat = Body::Ring(O, z, 1.1, 1.0);
    for (body, s, told, not) in [
        (Body::Cylinder(O, z, 1.0), x, 1.99, 2.01),
        (Body::Sphere(O, 1.0), x, 1.99, 2.01),
        (Body::Cone(O, z, 1e-3, 0.0), x + z * 1e3, 1.98, 2.01),
        (
            Body::Cone(O, z, flat, 0.0),
            x + z * (1.0 / flat.tan()),
            0.9,
            1.0 / flat.sin(),
        ),
        (
            Body::Ring(O, z, 20.0, 1.0),
            Point3::new(21.0, 0.0, 0.0),
            1.9,
            2.0,
        ),
        // Straight across the hole, 0.2 wide.
        (fat, Point3::new(0.1, 0.0, 0.0), 0.19, 0.2),
        // From the rim that the hole is far from.
        (fat, Point3::new(2.1, 0.0, 0.0), 1.25, 2.0),
        // From the top, whence the far side of the hole is 1.42 away.
        (fat, Point3::new(1.1, 0.0, 1.0), 0.7, 1.45),
    ] {
        let support = Support::of(0, &body.surface(), s, 0.0).unwrap();
        assert!(support.has_one_foot_each_side(s, told), "{body:?}: {told}");
        assert!(!support.has_one_foot_each_side(s, not), "{body:?}: {not}");
    }
}

/// Whether a bound holds of what was found, but for rounding. A bound that
/// is refused claims nothing.
fn covers(most: f64, found: f64) -> bool {
    most.is_nan() || found <= most + 1e-12
}

/// **A sheet's reading along a curve holds however poor the guess at the
/// distance from its axis**: a curve beside a sheet, and the guess made
/// from other points than its own. At samples of every cell that is read,
/// the oracle's distance, normal, bend, and room are within what the
/// reading says. *Breaks if* what the guess is out by is left out of any of
/// them, or a cone is read past its apex.
#[test]
fn a_sheets_reading_holds_with_a_poor_guess() {
    let mut rng = fuzz::start("sheet-reading");
    for _ in 0..fuzz::scaled(1500) {
        let (body, foot) = any_body(&mut rng);
        let level = rng.range(-0.7, 1.2);
        let (_, n) = body.foot(foot);
        let on = foot + n * level;
        if (body.distance(on) - level).abs() > 1e-12 {
            // Past the axis or the centre line, where the sheet has no such
            // point.
            continue;
        }
        let support = Support::of(0, &body.surface(), on, level).unwrap();
        let wide = rng.log_uniform(1e-5, 0.2);
        let poor = rng.log_uniform(1e-6, 0.1);
        let rough = Rough::about(&mut rng, on, (wide, poor));
        let read = rough.read(|track| support.level(track, Interval::point(level)));
        for (su, w) in CELLS.windows(2).enumerate() {
            for k in 0..=4 {
                let share = f64::from(k) / 4.0;
                let x = rough.curve.eval(w[0] + (w[1] - w[0]) * share);
                let (foot, n) = body.foot(x);
                let off = (x - foot).dot(n) - level;
                let what = || format!("{body:?} at {level}, {x:?}, cell {su}: {wide} {poor}");
                let miss = read.miss(su);
                if miss.is_nan() {
                    continue;
                }
                assert!(off.abs() <= miss + 1e-12, "{}: {off} past {miss}", what());
                let row = held_normal(&read.normal, su, share);
                let slack = read.slack(su);
                let long = (row.norm() - 1.0).abs();
                assert!(covers(certified_hi(slack), long), "{}: {long}", what());
                if let Body::Cone(o, axis, ..) | Body::Ring(o, axis, ..) = body {
                    let q = x - o;
                    let from = (q - axis * q.dot(axis)).norm();
                    let least = certified_lo(read.off_axis(su));
                    assert!(
                        least.is_nan() || covers(from, least),
                        "{}: {from}, {least}",
                        what()
                    );
                }
                let v = any_within(&mut rng, 1.0);
                let dot = read.normal[0]
                    .scale(Interval::point(v.x))
                    .add(&read.normal[1].scale(Interval::point(v.y)))
                    .add(&read.normal[2].scale(Interval::point(v.z)));
                let size = Interval::point(0.999_999 * v.norm());
                let most = certified_hi(read.component(su, &dot, size));
                let along = n.dot(v).abs() / v.norm();
                assert!(covers(most, along), "{}: {along} past {most}", what());
                let Some(size) = read.size(su).map(certified_lo).filter(|s| *s > 0.0) else {
                    continue;
                };
                // Where the distance is not smooth: an axis, a centre, or
                // the tube's centre line.
                let least = match body {
                    Body::Plane(..) => f64::INFINITY,
                    Body::Sphere(o, _) => x.distance(o),
                    Body::Cylinder(o, a, _) | Body::Cone(o, a, ..) => {
                        ((x - o) - a * (x - o).dot(a)).norm()
                    }
                    Body::Ring(o, a, _, minor) => {
                        let off = ((x - o) - a * (x - o).dot(a)).norm();
                        off.min(body.distance(x) + minor)
                    }
                };
                assert!(least > size - 1e-12, "{}: {least} within {size}", what());
                // Somewhere else in the room there is.
                let step = any_within(&mut rng, 1.0).normalize()
                    * (size * [0.0, 0.5, 0.999][k as usize % 3]);
                let there = x + step;
                if let Body::Cone(apex, axis, half, _) = body {
                    // A point of the sheet stands this much farther from
                    // the axis than its foot on the nappe.
                    let q = there - apex;
                    let foot = (q - axis * q.dot(axis)).norm() - level * half.cos();
                    assert!(foot > -1e-9, "{}: a foot {foot} from the axis", what());
                }
                let most = certified_hi(read.swing(su, Interval::point(step.norm())));
                let turned = (body.foot(there).1 - row.normalize()).norm();
                assert!(
                    covers(most, turned),
                    "{}: {turned} past {most} by {step:?}",
                    what()
                );
            }
        }
    }
}

/// **A fit moved past ε does not certify beside a cone or a ring**, nor on
/// another side of either body, and one moved well within ε does.
/// *Breaks if* the reading of a kind has the curve on its sheet wherever
/// the fit has gone.
#[test]
fn a_fit_moved_or_on_another_side_does_not_certify_beside_these_kinds() {
    const EPS: f64 = 1e-6;
    for (name, case) in parts() {
        let (fit, _) = case.fitted(EPS / 16.0).unwrap();
        let (d, _) = case.described();
        for way in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()] {
            for (by, certified) in [(EPS / 8.0, true), (1.01 * EPS, false)] {
                let read = certifies(&d, &fit.map_points(|p| p + way * by), EPS);
                assert_eq!(read.is_ok(), certified, "{name} by {by}: {read:?}");
            }
        }
        for flips in [[true, false], [false, true], [true, true]] {
            let mut other = d.clone();
            for (s, flip) in other.supports.iter_mut().zip(flips) {
                if flip {
                    s.side = s.side.flipped();
                }
            }
            let read = certifies(&other, &fit, EPS);
            assert!(read.is_err(), "{name}, {flips:?}: {read:?}");
        }
    }
    // The mug's two edges are one description but for the witness.
    let parts = parts();
    for form in [Ball, Chamfer] {
        let of = |which: &str| {
            let of = |(n, c): &&(&str, Case)| n.ends_with(which) && c.form == form;
            parts.iter().find(of).unwrap().1
        };
        let (fit, _) = of("above").fitted(EPS).unwrap();
        let read = certifies(&of("below").described().0, &fit, EPS);
        let limb = BlendLimb::Branch;
        assert_eq!(read.unwrap_err(), BlendCertError::Unproved { limb });
    }
}

/// **A ball that would rest on a cone past its apex is refused by its
/// size**: one that rolls round inside a bore, on a point that stands up in
/// it. Where the bore is narrow the ball sits on the tip, and no point of
/// the cone is square under it, though the cone's formula goes on there as
/// if one were. *Breaks if* that is not asked.
#[test]
fn a_ball_past_a_cones_apex_is_refused() {
    let z = Vec3::unit_z();
    let r = 1e-3;
    let half = 30.0_f64.to_radians();
    for (bore, stands) in [
        (2.5e-3, true),
        (1.9e-3, true),
        (1.84e-3, false),
        (1.5e-3, false),
    ] {
        for held in [0.0, 0.02, -0.02] {
            let off = bore - r;
            // Down from the tip by what puts the wall `r` off.
            let down = (off * half.cos() - r) / half.sin();
            let case = Case {
                form: Ball,
                bodies: [Body::Cone(O, -z, half, held), Body::Cylinder(O, z, bore)],
                sides: [Along, Against],
                length: r,
                near: Point3::new(off, 0.0, -down),
            };
            let read = case.fitted(1e-7);
            if stands {
                read.unwrap_or_else(|e| panic!("{bore} {held}: {e:?}"));
            } else {
                let e = read.unwrap_err();
                assert!(
                    matches!(e, BlendFitError::PastTheApex { support: 0, .. }),
                    "{bore} {held}: {e:?}"
                );
            }
        }
    }
}

/// **A ball past a cone's apex on a part of its way is refused there**: a
/// bore off the cone's axis, begun at its far side, where the ball rests on
/// the wall. Past the apex on an arc of a tenth of the way, a station of
/// the first round is there. On one far shorter only a later round's is.
/// *Breaks if* that is asked where the spine starts alone, or of the first
/// round's stations alone.
#[test]
fn a_ball_past_a_cones_apex_on_a_short_arc_is_refused_there() {
    let (r, half, bore) = (1e-3, 30.0_f64.to_radians(), 1.95e-3);
    let z = Vec3::unit_z();
    for (eccentric, begun, stands) in [
        (0.08e-3, 0.0, true),
        (0.1e-3, 0.0, false),
        (0.084e-3, PI / 16.0, false),
    ] {
        let out = bore - r;
        let near = |turn: f64| {
            let at = Point3::new(eccentric + out * turn.cos(), out * turn.sin(), 0.0);
            let down = (at.x.hypot(at.y) * half.cos() - r) / half.sin();
            at - z * down
        };
        let case = Case {
            form: Ball,
            bodies: [
                Body::Cone(O, -z, half, 0.02),
                Body::Cylinder(O + Vec3::unit_x() * eccentric, z, bore),
            ],
            sides: [Along, Against],
            length: r,
            near: near(begun),
        };
        let read = case.fitted(1e-7);
        if stands {
            read.unwrap_or_else(|e| panic!("{eccentric}: {e:?}"));
            continue;
        }
        let e = read.unwrap_err();
        let BlendFitError::PastTheApex { support: 0, at, .. } = e else {
            panic!("{eccentric}: {e:?}");
        };
        // The nappe is `r` from the axis at the apex where `|q| cos α = r`.
        let off = at[0].hypot(at[1]) * half.cos();
        assert!(off < r * (1.0 + 1e-6) && at[0] < 0.0, "{eccentric}: {at:?}");
    }
}

/// A curve of three cells, and the points its readings guess from, moved
/// off it by up to `poor`.
struct Rough {
    curve: geom::curves::NurbsCurve3<f64>,
    points: Vec<Point3<f64>>,
    from: Point3<f64>,
}

/// The cells of a [`Rough`].
const CELLS: [f64; 4] = [0.0, 0.3, 0.6, 1.0];

fn cubic() -> KnotVector {
    let [a, b, c, d] = CELLS;
    KnotVector::clamped(vec![a, a, a, a, b, c, d, d, d, d], 3).unwrap()
}

impl Rough {
    fn about(rng: &mut Rng, at: Point3<f64>, (wide, poor): (f64, f64)) -> Self {
        let control: Vec<_> = (0..6).map(|_| at + any_within(rng, wide)).collect();
        let curve = geom::curves::NurbsCurve3::new(cubic(), control, vec![1.0; 6]).unwrap();
        let near = |u: &f64| curve.eval(*u) + any_within(rng, poor);
        let points = cubic().greville_abscissae().map(|u| near(&u)).collect();
        let from = at + any_within(rng, 1.0);
        Self {
            curve,
            points,
            from,
        }
    }

    /// The one point `at`, and guessed from `guess` beside it.
    fn still(at: Point3<f64>, guess: Vec3<f64>) -> Self {
        let curve = geom::curves::NurbsCurve3::new(cubic(), vec![at; 6], vec![1.0; 6]).unwrap();
        Self {
            curve,
            points: vec![at + guess; 6],
            from: O,
        }
    }

    /// The same curve, its places counted from where `other`'s are.
    fn beside(self, other: &Self) -> Self {
        Self {
            from: other.from,
            ..self
        }
    }

    fn read<T>(&self, reading: impl FnOnce(&Track<'_>) -> T) -> T {
        let knots = cubic();
        let channel = |c: usize| {
            let off = |p: &Point3<f64>| {
                Interval::point(p.to_array()[c]) - Interval::point(self.from.to_array()[c])
            };
            let coeffs: Vec<_> = self.curve.control().iter().map(off).collect();
            PatchSpans::along_u(&knots, &coeffs, &[], &[0.0, 1.0])
        };
        reading(&Track {
            channels: [0, 1, 2].map(channel),
            from: self.from,
            points: self.points.clone(),
            through: &|values| {
                let at: Vec<f64> = knots.greville_abscissae().collect();
                spline_through(&knots, &at, values)
            },
        })
    }
}

fn any_within(rng: &mut Rng, by: f64) -> Vec3<f64> {
    Vec3::new(rng.range(-by, by), rng.range(-by, by), rng.range(-by, by))
}

/// A held normal at `share` of the way across cell `su`, by de Casteljau.
fn held_normal(normal: &[PatchSpans; 3], su: usize, share: f64) -> Vec3<f64> {
    let [x, y, z] = [0, 1, 2].map(|c| {
        let coeffs = normal[c].cell_coeffs(su, 0).unwrap();
        let mut b: Vec<f64> = coeffs
            .iter()
            .map(|c| geom_core::interval::middle_of(*c))
            .collect();
        while b.len() > 1 {
            b = b.windows(2).map(|p| p[0] + (p[1] - p[0]) * share).collect();
        }
        b[0]
    });
    Vec3::new(x, y, z)
}

/// **The spine found from a rough curve is as near as it is said to be**,
/// and the supports' normals there as near the ones held: a curve beside
/// the spine of a crossing, read by a poor guess. The spine's point is
/// looked for by the oracle in the plane of the two normals held. *Breaks
/// if* the turn from the curve to the spine, or what the held normals are
/// out by, is left out.
#[test]
fn the_spine_is_as_near_a_rough_curve_as_said() {
    let mut rng = fuzz::start("rough-spine");
    for _ in 0..fuzz::scaled(600) {
        let case = any_case(&mut rng, true);
        let (d, _) = case.described();
        let there = Oracle::residuals(&case, d.witness);
        let (true, Ok(band)) = (there.iter().all(|f| f.abs() < 1e-9), Band::of(&d)) else {
            // So wild a crossing may have no spine.
            continue;
        };
        let wide = case.length * rng.log_uniform(1e-4, 0.1);
        let poor = case.length * rng.log_uniform(1e-4, 0.3);
        let rough = Rough::about(&mut rng, d.witness, (wide, poor));
        let spine = rough.read(|track| Spine::along(&band, track));
        for (su, w) in CELLS.windows(2).enumerate() {
            let Some(cell) = spine.cell(&band, su, Interval::zero()) else {
                continue;
            };
            for share in [0.0, 0.5, 1.0] {
                let c = rough.curve.eval(w[0] + (w[1] - w[0]) * share);
                let held =
                    [0, 1].map(|i| held_normal(&spine.levels[i].normal, su, share).normalize());
                let s = in_the_plane_of(&case, c, held);
                let what = || format!("{case:?}, {wide} {poor}, {}", fuzz::replay());
                let (off, eta) = (c.distance(s), certified_hi(cell.eta));
                assert!(off <= eta + 1e-12, "{}: {off} past {eta}", what());
                for ((body, held), turns) in case.bodies.iter().zip(held).zip(cell.turns) {
                    let turned = (body.foot(s).1 - held).norm();
                    let most = certified_hi(turns);
                    assert!(turned <= most + 1e-12, "{}: {turned}, {most}", what());
                }
            }
        }
    }
}

/// The point where both bodies stand at the levels, `c` moved in the plane
/// of `held`.
fn in_the_plane_of(case: &Case, c: Point3<f64>, held: [Vec3<f64>; 2]) -> Point3<f64> {
    let [a, b] = held;
    let mut x = c;
    for _ in 0..60 {
        let f = Oracle::residuals(case, x);
        let [n, m] = case.bodies.map(|b| b.foot(x).1);
        // x + a·s + b·t, by Cramer's rule.
        let (na, nb, ma, mb) = (n.dot(a), n.dot(b), m.dot(a), m.dot(b));
        let det = na * mb - nb * ma;
        let (s, t) = ((nb * f[1] - mb * f[0]) / det, (ma * f[0] - na * f[1]) / det);
        x = x + a * s + b * t;
    }
    x
}

/// **Each foot of a chamfer is as near its row as its own cell says**:
/// rough curves beside the edge and beside the two feet, of a setback up to
/// nearly twice the support's radius. There the support's normal is nearly
/// in the plane of the arm and the edge, so a foot can be far out and still
/// nearly answer its three equations. Each row is moved the way that they
/// see least. *Breaks if* the three are taken to be square to each other,
/// or a foot is taken on either side.
#[test]
fn each_foot_is_as_near_its_row_as_its_cell_says() {
    let mut rng = fuzz::start("rough-feet");
    let mut read = 0;
    for _ in 0..fuzz::scaled(600) {
        let mut case = any_case(&mut rng, true);
        case.form = Chamfer;
        let small = case.bodies.iter().map(|b| match b {
            Body::Cylinder(_, _, r) | Body::Sphere(_, r) | Body::Ring(.., r) => *r,
            Body::Plane(..) | Body::Cone(..) => f64::INFINITY,
        });
        case.length = rng.range(0.1, 1.9) * small.fold(0.4, f64::min);
        let (d, _) = case.described();
        let there = Oracle::residuals(&case, d.witness);
        let (true, Ok(band)) = (there.iter().all(|f| f.abs() < 1e-9), Band::of(&d)) else {
            // So wild a crossing may have no edge.
            continue;
        };
        let along = Oracle::tangent(&case, d.witness);
        // One in four is drawn to the feet on the other sides.
        let mut drawn = case;
        if rng.below(4) == 0 {
            drawn.sides = case.sides.map(NormalSide::flipped);
        }
        let feet = Oracle::feet_at(&drawn, d.witness);
        // How far the edge's curve wanders, and each row's, how poor the
        // guesses of each are, and how far the rows are moved. One of the
        // five is much the largest, so that what it adds to the bound is not
        // covered by what the others do.
        let largest = rng.below(5);
        let mut sizes = [1e-2, 1e-2, 0.3, 0.3, 1e-2];
        for (k, size) in sizes.iter_mut().enumerate() {
            let share = if k == largest { 1.0 } else { 1e-3 };
            *size *= case.length * share * rng.log_uniform(0.03, 1.0);
        }
        let [astray, wide, poor, poorer, by] = sizes;
        let centre = Rough::about(&mut rng, d.witness, (astray, poor));
        let rows = [0, 1].map(|k| {
            let arm = (feet[k] - d.witness).normalize();
            let n = case.bodies[k].foot(feet[k]).1;
            // With `p` the unit vector along `n`'s part in the plane of the
            // other two, the three products are least along `n − p`.
            let p = (arm * n.dot(arm) + along * n.dot(along)).normalize();
            let least = (n - p).normalize();
            let at = feet[k] + least * (by * [1.0, -1.0][rng.below(2)]);
            Rough::about(&mut rng, at, (wide, poorer)).beside(&centre)
        });
        read += rows_are_as_near_as_said(&band, &case, &centre, &rows);
    }
    assert!(read > 0, "no cell was read");
}

/// **A setback long beside its support's bend fits**: three crossings where
/// the support's normal at a foot leans well along the setback and well
/// along the edge. *Breaks if* the bound on how the foot's three equations
/// lean on each other is taken as a sum, which proves nothing there however
/// fine the fit.
#[test]
fn a_setback_long_beside_the_bend_fits() {
    let p = Point3::new;
    let v = Vec3::new;
    let ring_and_cone = Case {
        form: Chamfer,
        bodies: [
            Body::Ring(
                p(
                    1.210_995_878_317_638_9,
                    -0.190_258_370_953_764_9,
                    0.485_402_131_141_271_84,
                ),
                v(
                    0.283_576_070_055_177_8,
                    -0.955_695_387_321_161_8,
                    -0.078_936_298_020_084_44,
                ),
                0.276_861_350_205_787_45,
                0.186_342_906_859_530_95,
            ),
            Body::Cone(O, Vec3::unit_z(), 1.216_816_396_153_337_6, 0.0),
        ],
        sides: [Against, Against],
        length: 0.137_571_309_531_751_4,
        near: p(
            0.803_581_304_791_412_7,
            -0.295_137_417_594_482,
            0.291_567_318_433_102_7,
        ),
    };
    let cone_and_ring = Case {
        form: Chamfer,
        bodies: [
            Body::Cone(
                O,
                Vec3::unit_z(),
                0.366_674_636_670_326_07,
                2.874_814_447_248_029_5,
            ),
            Body::Ring(
                p(
                    0.755_146_754_295_874_2,
                    -0.564_382_521_226_624_7,
                    2.394_945_263_890_19,
                ),
                v(
                    0.307_862_674_175_777_8,
                    0.906_363_480_623_642,
                    -0.289_354_133_962_409_83,
                ),
                0.231_465_319_574_552_57,
                0.167_316_206_912_278_6,
            ),
        ],
        sides: [Along, Along],
        length: 0.100_008_910_503_704_95,
        near: p(
            0.915_808_266_848_707_6,
            -0.504_037_022_764_557_2,
            2.754_907_768_974_772,
        ),
    };
    let ball_and_hole = Case {
        form: Chamfer,
        bodies: [
            Body::Sphere(O, 1.0),
            Body::Cylinder(
                p(-0.851_196_392_075_716_3, 0.524_847_313_146_674_8, 0.0),
                v(
                    -0.756_063_642_124_982,
                    0.408_148_853_240_209_7,
                    -0.511_646_638_467_809_2,
                ),
                0.249_344_718_161_171_18,
            ),
        ],
        sides: [Against, Along],
        length: 0.461_921_556_997_393_96,
        near: p(
            -0.935_480_671_470_170_9,
            0.297_216_681_934_919_8,
            -0.057_037_219_917_957_245,
        ),
    };
    ring_and_cone.fitted(1.87e-6).unwrap();
    cone_and_ring.fitted(2.6e-6).unwrap();
    ball_and_hole.fitted(1.1e-6).unwrap();
}

/// **A deep fold is named, and a smaller blend advised**: a setback nearly
/// twice the radius of a hole that is cut aslant. *Breaks if* a fit that a
/// fold defeats is refused by its cost, with a looser tolerance advised, or
/// one that does not fold as one that does.
#[test]
fn a_deep_fold_is_refused_as_one() {
    let case = Case {
        form: Chamfer,
        bodies: [
            Body::Plane(O, Vec3::unit_z()),
            Body::Cylinder(
                O,
                Vec3::new(
                    0.475_200_868_094_765_4,
                    0.369_957_558_310_310_9,
                    0.798_320_449_450_629,
                ),
                0.590_596_897_466_998_3,
            ),
        ],
        sides: [Against, Against],
        length: 1.067_061_210_437_572,
        near: Point3::new(
            -0.519_652_827_664_474_5,
            0.118_004_388_138_392_58,
            0.254_638_171_486_608_8,
        ),
    };
    let e = case.fitted(3e-4).unwrap_err();
    assert!(matches!(e, BlendFitError::Folds { .. }), "{e:?}");
    // None of the parts folds, and none is said to.
    let params: Vec<f64> = (0..=64).map(|k| f64::from(k) / 64.0).collect();
    for (name, case) in parts() {
        let (d, stretch) = case.described();
        let band = Band::of(&d).unwrap();
        let guide = Guide::follow(&band, &stretch, 1e-9).unwrap();
        assert_eq!(guide.folds(&band, &params), None, "{name}");
    }
}

/// A chamfer's cells, read of a curve beside its edge and of two beside its
/// feet: at places of each, the row is no further from the oracle's foot
/// than that cell says. How many cells were read.
fn rows_are_as_near_as_said(band: &Band, case: &Case, centre: &Rough, rows: &[Rough; 2]) -> usize {
    let cells: Vec<_> = centre.read(|edge| {
        let spine = Spine::along(band, edge);
        let feet =
            [0, 1].map(|k| rows[k].read(|row| foot_reading(band, k, &spine, &edge.channels, row)));
        let cell = |su| {
            let s = spine.cell(band, su, Interval::zero())?;
            let cell = chamfer_cell(band, &spine, &s, &feet, su).ok()?;
            Some((cell, spine.levels.each_ref().map(|l| l.normal.clone())))
        };
        (0..CELLS.len() - 1).map(cell).collect()
    });
    let read = CELLS.windows(2).zip(&cells).enumerate();
    for (su, (w, cell)) in read {
        let Some((cell, normals)) = cell else {
            continue;
        };
        for share in [0.0, 0.5, 1.0] {
            let u = w[0] + (w[1] - w[0]) * share;
            let held = normals
                .each_ref()
                .map(|n| held_normal(n, su, share).normalize());
            let s = in_the_plane_of(case, centre.curve.eval(u), held);
            let feet = Oracle::feet_at(case, s);
            for k in 0..2 {
                let (off, most) = (rows[k].curve.eval(u).distance(feet[k]), cell.feet[k]);
                assert!(
                    off <= most + 1e-12,
                    "{case:?}, cell {su}, foot {k}: {off} past {most}, {}",
                    fuzz::replay()
                );
            }
        }
    }
    cells.iter().flatten().count()
}

/// **A foot's cell counts what the reading of its edge is out by**, where
/// nothing else is out. *Breaks if* a foot's equations leave out how far
/// the held normals turn the plane that it is sought in, or how far the
/// edge is from its curve.
#[test]
fn a_foot_counts_what_its_edges_reading_is_out_by() {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let read = |bodies, length, edge: Point3<f64>, (off, guess): (Vec3<f64>, _), drawn: Vec3<_>| {
        let case = Case {
            form: Chamfer,
            bodies,
            sides: [Along; 2],
            length,
            near: edge,
        };
        let centre = Rough::still(edge + off, guess);
        let [p, q] = Oracle::feet_at(&case, edge + off);
        let rows = [p, q + drawn].map(|foot| Rough::still(foot, Vec3::zero()));
        let band = Band::of(&case.described().0).unwrap();
        assert_eq!(rows_are_as_near_as_said(&band, &case, &centre, &rows), 3);
    };
    // A ring cut across its tube, at the tube's top, where the edge runs
    // straight out from the ring's axis. By a guess at that distance a
    // six-thousandth out, the ring's normal leans that much along the edge.
    // The foot on the floor is drawn in the plane square to the edge so
    // read, a setback of 1.6 times the tube's radius up.
    let ring = Body::Ring(O, z, 6.0, 1.0);
    let top = Point3::new(6.0, 0.0, 1.0);
    let guessed = (Vec3::zero(), x * 1e-3);
    read([ring, Body::Plane(O, y)], 1.6, top, guessed, x * 1.6e-3);
    // Two floors, whose readings have nothing to be out by, and a curve
    // held beside their edge with its feet drawn from there.
    let floors = [Body::Plane(O, z), Body::Plane(O, y)];
    read(floors, 1.0, O, (z * 1e-3, Vec3::zero()), Vec3::zero());
}

/// The fit of `case`'s band through its sections beside `n` points of a
/// closed curve, asked for no reason to be there.
fn through(case: &Case, n: u32, at: impl Fn(f64) -> Point3<f64>) -> NurbsSurface<f64> {
    let band = Band::of(&case.described().0).unwrap();
    let step = |k: u32| f64::from(k) / f64::from(n);
    let points: Vec<_> = (0..n).map(|k| at(2.0 * PI * step(k))).collect();
    let guide = Guide::Closed(Box::new(
        geom::curves::PeriodicNurbs3::interpolate(&points).unwrap(),
    ));
    let params: Vec<f64> = (0..=n).map(step).collect();
    guide.fit(&band, &params).unwrap().unwrap()
}

/// **No fit certifies of a ball that would rest on a cone past its apex**,
/// whose every section is right by the cone's formula. A bore wide enough
/// for the ball to rest on the wall has one that does. *Breaks if* the
/// certificate looks for the spine past where its feet leave the nappe.
#[test]
fn a_band_past_a_cones_apex_does_not_certify() {
    let (r, half) = (1e-3, 30.0_f64.to_radians());
    for (bore, stands) in [(2.5e-3, true), (1.5e-3, false)] {
        let off = bore - r;
        let up = -(off * half.cos() - r) / half.sin();
        let round = |t: f64| Point3::new(off * t.cos(), off * t.sin(), up);
        let case = Case {
            form: Ball,
            bodies: [
                Body::Cone(O, -Vec3::unit_z(), half, 0.0),
                Body::Cylinder(O, Vec3::unit_z(), bore),
            ],
            sides: [Along, Against],
            length: r,
            near: round(0.0),
        };
        let read = certifies(&case.described().0, &through(&case, 96, round), 1e-7);
        let limb = BlendLimb::Spine;
        let want = if stands {
            None
        } else {
            Some(BlendCertError::Unproved { limb })
        };
        assert_eq!(read.err(), want, "{bore}");
    }
}

/// **A chamfer drawn to a second foot does not certify.** The edge goes
/// round the waist of a fat ring, and the setback is longer than its hole
/// is wide, so in the plane square to the edge the ring has a second foot
/// across the hole. It is on the ring, at the setback and on the side
/// meant. A setback that fits in the hole certifies. *Breaks if* a foot is
/// not shown to be the only one.
#[test]
fn a_chamfer_to_a_second_foot_does_not_certify() {
    let (major, minor) = (1.1, 1.0);
    let waist = major - minor;
    let s = Point3::new(waist, 0.0, 0.0);
    // Up the circle of the tube about `(core, 0)` in the plane of x and z.
    let foot = |core: f64, d: f64| {
        let (mut lo, mut hi) = (0.0, 1.5);
        for _ in 0..60 {
            let a: f64 = 0.5 * (lo + hi);
            let x = core - minor * a.cos() * core.signum();
            if (Point3::new(x, 0.0, minor * a.sin()) - s).norm() < d {
                lo = a;
            } else {
                hi = a;
            }
        }
        (core - minor * lo.cos() * core.signum(), minor * lo.sin())
    };
    for (core, d, certified) in [(major, 0.12, true), (-major, 0.25, false)] {
        let case = Case {
            form: Chamfer,
            bodies: [
                Body::Ring(O, Vec3::unit_z(), major, minor),
                Body::Plane(O, Vec3::unit_z()),
            ],
            sides: [Against, Along],
            length: d,
            near: s,
        };
        let (x, z) = foot(core, d);
        let fit = closed_chamfer(192, |t| {
            let (sin, cos) = t.sin_cos();
            [
                Point3::new(x * cos, x * sin, z),
                Point3::new((waist + d) * cos, (waist + d) * sin, 0.0),
            ]
        });
        let read = certifies(&case.described().0, &fit, 1e-4);
        assert_eq!(read.is_ok(), certified, "{d}: {read:?}");
        if !certified {
            let limb = BlendLimb::Feet;
            assert_eq!(read.unwrap_err(), BlendCertError::Unproved { limb });
        }
    }
}

/// **A derivative that is not shown to be regular contracts nowhere.**
/// *Breaks if* a singular value bounded below by a negative number, which
/// makes every length there negative and so short enough, is read as one.
#[test]
fn no_contraction_is_read_from_a_negative_singular_value() {
    let at = |sigma: f64| {
        contraction(
            Interval::point(sigma),
            Interval::point(1e-6),
            Interval::point(1.0),
            |_| Interval::one(),
        )
    };
    assert!(at(0.5).is_some());
    assert!(at(-0.5).is_none() && at(0.0).is_none());
}
/// **A chamfer in a thin wedge has its edge found from its feet**: a ring
/// whose waist runs along a ball, 8 degrees from it, and one along a cone's
/// wall. The two feet are a seventh of a setback apart there, another curve
/// of the crossing is about as near them as the edge, and the supports'
/// normals at the two can be parallel. *Breaks if* the edge is sought from
/// between the feet, or in a direction read off those normals. The numbers
/// are written out as the sweep above drew them.
#[test]
fn a_chamfer_in_a_thin_wedge_fits() {
    let p = Point3::new;
    let axis = Vec3::new(
        -0.085_666_063_257_910_26,
        -0.957_155_580_387_216_6,
        -0.276_612_582_033_974_9,
    );
    let ring = p(
        289.913_976_623_416,
        -1_611.436_749_981_795_9,
        1_619.179_699_127_124_4,
    );
    let ball = p(
        288.818_676_615_107_8,
        -1_609.628_452_765_762_6,
        1_615.608_220_946_854_8,
    );
    let along_a_ball = Case {
        form: Chamfer,
        bodies: [
            Body::Ring(ring, axis, 2.114_124_635_700_463_3, 1.086_587_881_789_911_7),
            Body::Sphere(ball, 3.204_921_206_534_6),
        ],
        sides: [Along, Against],
        length: 0.211_950_339_150_846_74,
        near: p(
            291.622_935_109_187_84,
            -1_610.827_664_852_563_2,
            1_616.542_837_959_206,
        ),
    };
    let axis = Vec3::new(
        -0.012_900_842_311_201_255,
        0.565_036_720_014_942,
        -0.824_964_892_163_550_1,
    );
    let opens = Vec3::new(
        -0.614_217_801_872_036_3,
        0.761_956_736_096_195_2,
        -0.205_325_166_945_304_42,
    );
    let ring = p(
        2.201_759_280_037_894_7,
        -0.386_476_144_514_764_53,
        -2.013_757_518_926_820_6,
    );
    let apex = p(
        2.202_364_138_522_323_6,
        -0.390_335_726_187_976_74,
        -2.010_712_458_765_812_7,
    );
    let along_a_cone = Case {
        form: Chamfer,
        bodies: [
            Body::Ring(
                ring,
                axis,
                0.637_972_892_038_913_5e-3,
                0.407_018_249_797_167_64e-3,
            ),
            Body::Cone(
                apex,
                opens,
                0.610_863_134_863_334_3,
                0.005_014_709_134_501_732,
            ),
        ],
        sides: [Along, Against],
        length: 7.599_706_951_660_392e-5,
        near: p(
            2.201_831_112_415_073_6,
            -0.385_615_507_707_370_96,
            -2.013_169_173_040_573_4,
        ),
    };
    along_a_ball.fitted(4.7e-6).unwrap();
    along_a_cone.fitted(8e-10).unwrap();
}
