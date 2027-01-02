//! **How fast a curvature across a circle can change along it**: the
//! circle arm of [`super::tangent_span_bounds`]. The argument is
//! `crates/geom-brep/README.md`, "How far `κ_rel` drifts along a circle";
//! the names here are its names.

use geom::Surface;
use geom_core::{Point3, Real, UnitVec3, Vec3};

/// A circle's frame and radius, and what the tangency's witness is
/// certified to: within `eps` of each surface over `window` of the
/// circle's parameter.
#[derive(Clone, Copy, Debug)]
pub(super) struct CircleRun<T: Real> {
    pub(super) center: Point3<T>,
    pub(super) axis: UnitVec3<T>,
    pub(super) u: Vec3<T>,
    pub(super) radius: T,
    pub(super) window: T,
    pub(super) eps: T,
}

/// A surface of revolution's principal curvatures near the circle, as
/// suprema: `phi` along its profile, `theta` round its parallels.
#[derive(Clone, Copy, Debug)]
struct Bends<T: Real> {
    /// `|κ_φ|`.
    phi: T,
    /// The larger of `|κ_φ|` and `|κ_θ|`.
    most: T,
    /// `|κ_φ − κ_θ|`.
    spread: T,
    /// `|κ_φ′|` along the circle.
    phi_rate: T,
    /// `|κ_θ′|` along the circle.
    theta_rate: T,
}

/// `√(p² + q²)`.
fn hypot<T: Real>(p: T, q: T) -> T {
    (p.powi(2) + q.powi(2)).sqrt()
}

impl<T: Real> CircleRun<T> {
    /// The amplitude of `x·e(t)`, `e(t) = û·cos t + v̂·sin t`.
    fn amplitude(&self, x: Vec3<T>) -> T {
        hypot(x.dot(self.u), x.dot(self.axis.get().cross(self.u)))
    }

    /// **`sup |dκ/dt|`** of the normal curvature `κ` of `s` across the
    /// circle, or `None` for a kind with no principal curvatures in closed
    /// form. Unbounded, or poison, where a floor reaches zero (the circle
    /// may meet the surface's axis, a cone's apex or a torus's spine, or
    /// is too short for the witness to show it along the surface), which
    /// no tube clears.
    pub(super) fn curvature_rate(&self, s: &Surface<T>) -> Option<T> {
        let c = self.radius;
        match *s {
            Surface::Plane { .. } => Some(T::zero()),
            // Every direction bends alike, `κ = 1/|w|`.
            Surface::Sphere { frame, radius, .. } => {
                let w0 = self.center - frame.origin();
                let turn = c * self.amplitude(w0);
                let least = (w0.norm_squared() + c.powi(2) - T::integer(2) * turn)
                    .max(T::zero())
                    .sqrt()
                    .max(radius.get() - self.eps);
                Some(turn / least.powi(3))
            }
            Surface::Cylinder { frame, radius, .. } => {
                let run = Revolved::of(self, frame.origin(), frame.axis_unit());
                let rho = run.rho_floor.max(radius.get() - self.eps);
                Some(run.rate(self, rho, |radial, _| Bends {
                    phi: T::zero(),
                    most: T::one() / rho,
                    spread: T::one() / rho,
                    phi_rate: T::zero(),
                    theta_rate: radial / rho.powi(2),
                }))
            }
            Surface::Cone(cone) => {
                let run = Revolved::of(self, cone.held_point(), cone.axis_unit());
                let (_, cos) = cone.slope().sin_cos();
                // Within ε of the cone and this far from its axis, the
                // circle stays on one nappe.
                let rho = (run.rho_floor - self.eps / cos).max(T::zero());
                Some(run.rate(self, rho, |radial, _| Bends {
                    phi: T::zero(),
                    most: cos / rho,
                    spread: cos / rho,
                    phi_rate: T::zero(),
                    theta_rate: cos * radial / rho.powi(2),
                }))
            }
            Surface::Torus { frame, ring, .. } => {
                let run = Revolved::of(self, frame.origin(), frame.axis_unit());
                let (big, small) = (ring.major_radius(), ring.minor_radius());
                let rho = run.rho_floor.max(big - small - self.eps);
                let tube = (small - self.eps).max(T::zero());
                Some(run.rate(self, rho, |_, meridian| Bends {
                    phi: T::one() / tube,
                    most: (T::one() / tube).max(T::one() / rho),
                    spread: big / (tube * rho),
                    phi_rate: meridian / tube.powi(2),
                    theta_rate: meridian * (big / tube).max(T::one()) / rho.powi(2),
                }))
            }
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }
}

/// **The circle seen from a surface's axis**, each entry a bound over the
/// whole circle.
#[derive(Clone, Copy, Debug)]
struct Revolved<T: Real> {
    /// `|z′|` and `|z″|`, `z` the height along the axis.
    height: T,
    /// `|ρρ′|`, `ρ` the distance from the axis.
    radial: T,
    /// `|(ρρ′)′|`.
    radial_rate: T,
    /// `|ρΘ|`, `Θ` the speed round the axis.
    swirl: T,
    /// `|(ρΘ)′|`.
    swirl_rate: T,
    /// `ρ` from below.
    rho_floor: T,
}

impl<T: Real> Revolved<T> {
    fn of(run: &CircleRun<T>, origin: Point3<T>, axis: UnitVec3<T>) -> Self {
        let (c, two) = (run.radius, T::integer(2));
        let a = axis.get();
        let w0 = run.center - origin;
        let across = w0 - a * w0.dot(a);
        let height = c * run.amplitude(a);
        let offset = c * run.amplitude(across);
        let swirl_rate = c * run.amplitude(a.cross(w0));
        // `|û⊥|² + |v̂⊥|² = 2 − |(a·û, a·v̂)|²`, so the constant term of ρ²
        // is `|w₀⊥|² + c² − height²/2`.
        let rho2 = across.norm_squared() + c.powi(2) - height.powi(2) - two * offset;
        Self {
            height,
            radial: offset + height.powi(2) / two,
            radial_rate: offset + height.powi(2),
            swirl: swirl_rate + c.powi(2) * a.dot(run.axis.get()).abs(),
            swirl_rate,
            rho_floor: rho2.max(T::zero()).sqrt(),
        }
    }

    /// `sup |κ′|` at a distance of at least `rho` from the axis, the
    /// surface's bends handed `|ρ′|` and the speed `|(ρ′, z′)|` in the
    /// meridian plane.
    fn rate(&self, run: &CircleRun<T>, rho: T, bends: impl FnOnce(T, T) -> Bends<T>) -> T {
        let (c, one, two) = (run.radius, T::one(), T::integer(2));
        let radial = (self.radial / rho).min(c);
        let meridian = hypot(radial, self.height).min(c);
        let swirl = (self.swirl / rho).min(c);
        let bends = bends(radial, meridian);

        // The speed off the surface, |s′|, from |s| ≤ ε over the window
        // and |s″| ≤ c²·max|κ| + c.
        let bow = (run.eps * (c.powi(2) * bends.most + c)).sqrt();
        let off = (T::integer(4) * run.eps / run.window).max(bow) + bow;
        let along2 = (c.powi(2) - off.powi(2)).max(T::zero());

        let radial_accel = (self.radial_rate + radial.powi(2)) / rho;
        let meridian_accel = hypot(radial_accel, self.height) + bends.phi * meridian.powi(2) / two;
        let swirl_accel = (self.swirl_rate + swirl * radial) / rho;
        let turn = (swirl_accel * meridian + swirl * meridian_accel) / along2;
        bends.phi_rate * (swirl.powi(2) / along2).min(one)
            + bends.theta_rate * (meridian.powi(2) / along2).min(one)
            + bends.spread * (two * swirl * meridian / along2).min(one) * turn
    }
}
