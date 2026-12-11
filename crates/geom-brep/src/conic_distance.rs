//! **A conic's distance from a torus, a sphere or a wall**, read at the
//! conic's point, with the rates that bound its fourth derivative over a
//! cell of the conic's parameter: what the certified subdivision walks
//! along a circle or an ellipse against those surfaces
//! ([`crate::half_angle::Local`]).
//!
//! # The function
//!
//! With `q(θ) = C(θ) − o` the conic's offset from the surface's anchor
//! `o`, `X = ⊥q` its part off the axis (`⊥` the identity on a sphere),
//! `ρ = |X|` and `z = q·â` its height along the axis:
//!
//! - torus `(o, â, R, r)`: `δ = hypot(ρ − R, z) − r`, `g = hypot(ρ − R, z)`
//!   the distance from the core circle;
//! - sphere `(o, r)` and wall `(o, â, r)`: `δ = ρ − r`.
//!
//! `δ` is the signed distance from the surface in metres, so a sign, a
//! root's place and a clear margin are read off it directly.
//!
//! # The jet at a point
//!
//! `q`, `q′ = C′`, `q″ = C″` and `q‴ = −C′` are the conic's own readings
//! at `θ`. `P = X·X` has `P′ = 2X·X′`, `P″ = 2(X′·X′ + X·X″)` and
//! `P‴ = 2(3X′·X″ + X·X‴)`, and `ρ² = P` gives `ρρ′ = X·X′`,
//! `ρρ″ = X′·X′ + X·X″ − ρ′²`, `ρρ‴ = 3X′·X″ + X·X‴ − 3ρ′ρ″`. On a torus
//! `g² = (ρ − R)² + z²` gives `g′`, `g″`, `g‴` the same way from
//! `y = (ρ − R, z)` and its derivatives. Each is a short chain on the
//! point's offset and the conic's derivatives, divided by `ρ` or `g`.
//!
//! # The fourth derivative over a cell
//!
//! The rates come from the amplitudes of two simple forms along the conic.
//! `X = e + α cos θ + β sin θ` (`e = ⊥(C₀ − o)`, `α = ⊥(a·û)`,
//! `β = ⊥(b·v̂)`), so `P` is a trigonometric polynomial of degree two with
//! first-harmonic amplitude `A₁ = 2·|(e·α, e·β)|` and second
//! `A₂ = |((|α| − |β|)(|α| + |β|)/2, α·β)|`, and `z` is a first harmonic
//! of amplitude `Z = |(â·a·û, â·b·v̂)|`. So `|P⁽ᵏ⁾| ≤ Pₖ = A₁ + 2ᵏA₂` and
//! `|z⁽ᵏ⁾| ≤ Z` everywhere. Over a cell where `ρ ≥ ρ̲ > 0`, Faà di Bruno
//! on `ρ = P^{1/2}` (its derivatives `½, −¼, ⅜, −15/16` times
//! `ρ^{1−2m}`) bounds
//!
//! - `ρ₁ = P₁/2ρ̲`,
//! - `ρ₂ = P₂/2ρ̲ + P₁²/4ρ̲³`,
//! - `ρ₃ = P₃/2ρ̲ + 3P₁P₂/4ρ̲³ + 3P₁³/8ρ̲⁵`,
//! - `ρ₄ = P₄/2ρ̲ + (4P₁P₃ + 3P₂²)/4ρ̲³ + 9P₁²P₂/4ρ̲⁵ + 15P₁⁴/16ρ̲⁷`.
//!
//! On a sphere or a wall `δ⁗ = ρ⁗`, bounded by `ρ₄`. On a torus
//! `δ = g(w) − r` with `w = (ρ, z)` the conic's image in the half-plane
//! through the axis and `g` the distance from the core point `(R, 0)`,
//! whose `k`-th derivative, a symmetric form, is bounded by
//! `1, 1/g, (2/√3)/g², 3/g³` (`k = 1..4`; the largest of its values on
//! one direction, `|∂ₜᵏ|y + t·h||` at angle `φ` to `y`: `sin²φ/g`,
//! `3 sin²φ |cos φ|/g²`, `3 sin²φ |5 sin²φ − 4|/g³`). With
//! `Wₖ = |(ρₖ, Z)|` bounding `|w⁽ᵏ⁾|` and `g̲` the least `g` over the cell,
//! Faà di Bruno gives
//!
//! `|δ⁗| ≤ W₄ + (4W₁W₃ + 3W₂²)/g̲ + 6·(2/√3)·W₁²W₂/g̲² + 3W₁⁴/g̲³`.
//!
//! `W₁` is also at most the conic's top speed, since the half-plane image
//! moves no faster than the point. The cell's least `ρ` is the larger of
//! `ρ(m) − |C′|·w` and `√(P(m) − P₁·w)`, and its least `g` is
//! `g(m) − W₁·w` (`m` its middle, `w` its half-width).
//!
//! A cell whose least `ρ` (or, on a torus, `g`) is not definitely
//! positive may reach the axis, the sphere's centre or the core circle,
//! where `δ` is not smooth: it has no fourth-derivative bound, and is
//! decided on its value alone, `|δ|` moving at most the conic's top speed
//! per radian (`δ` is 1-Lipschitz in space).
//!
//! `δ`'s zero set along the conic is the surface's implicit's, a
//! trigonometric polynomial of degree two (a quadric, or a circle against
//! a torus) or four (an ellipse against a torus): the degree a door
//! hands the walk with it bounds the roots round the turn.

use geom::Conic;
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Sign, UnitVec3, Vec3};

/// The row a cell's least distance from the spine (the axis, the centre,
/// the core circle) is decided positive under, so that its fourth
/// derivative is bounded there (module docs).
const OFF_SPINE: &str = "conic_distance_off_spine";

/// The surface a [`ConicDistance`] is read against.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Surface<T: geom_core::Real> {
    /// A sphere: its centre and radius.
    Sphere(Point3<T>, T),
    /// A cylinder's wall: its axis and radius.
    Wall(geom::Line<T>, T),
    /// A torus: its axis (through its centre), major and minor radius.
    Torus(geom::Line<T>, T, T),
}

impl<T: geom_core::Real> Surface<T> {
    /// The anchor offsets are read from.
    fn anchor(&self) -> Point3<T> {
        match *self {
            Self::Sphere(o, _) => o,
            Self::Wall(l, _) | Self::Torus(l, _, _) => l.origin,
        }
    }

    /// The axis, where the surface has one.
    fn axis(&self) -> Option<UnitVec3<T>> {
        match *self {
            Self::Sphere(..) => None,
            Self::Wall(l, _) | Self::Torus(l, _, _) => Some(l.dir),
        }
    }
}

/// **A conic's distance from a surface**, its jet at a parameter and its
/// fourth-derivative bound over a cell (module docs).
pub(crate) struct ConicDistance<'a, T: geom_core::Real> {
    conic: &'a dyn Conic<T>,
    surface: Surface<T>,
    /// `P`'s first and second harmonics' amplitudes.
    a1: T,
    a2: T,
    /// `z`'s amplitude (zero off a torus).
    z1: T,
}

impl<'a, T: Decide> ConicDistance<'a, T> {
    /// `conic`'s distance from `surface`, with its amplitudes.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the conic's centre as a datum of the whole conic: the amplitudes of its simple forms about it, never a position"
    )]
    pub(crate) fn new(conic: &'a dyn Conic<T>, surface: Surface<T>) -> Self {
        let axis = surface.axis();
        let perp = |x: Vec3<T>| axis.map_or(x, |a| x - a.get() * x.dot(a.get()));
        let (big_a, big_b) = conic.semi_axis_vectors();
        let e = perp(conic.center() - surface.anchor());
        let (alpha, beta) = (perp(big_a), perp(big_b));
        let hypot = |x: T, y: T| (x.powi(2) + y.powi(2)).sqrt();
        let (na, nb) = (alpha.norm(), beta.norm());
        let half = T::from_f64(0.5);
        let a1 = T::from_f64(2.0) * hypot(e.dot(alpha), e.dot(beta));
        let a2 = hypot((na - nb) * (na + nb) * half, alpha.dot(beta));
        let z1 = match surface {
            Surface::Torus(l, _, _) => hypot(big_a.dot(l.dir.get()), big_b.dot(l.dir.get())),
            _ => T::zero(),
        };
        Self {
            conic,
            surface,
            a1,
            a2,
            z1,
        }
    }

    /// A bound on `|δ′|` everywhere: the conic's top speed.
    #[must_use]
    pub(crate) fn slope_hi(&self) -> T {
        self.conic.speed_hi()
    }

    /// The point's offset split off the axis: `(X, z)`.
    fn split(&self, q: Vec3<T>) -> (Vec3<T>, T) {
        self.surface.axis().map_or((q, T::zero()), |a| {
            let z = q.dot(a.get());
            (q - a.get() * z, z)
        })
    }

    /// `δ` at `theta`.
    #[must_use]
    pub(crate) fn value(&self, theta: T) -> T {
        let (x, z) = self.split(self.conic.point_at(theta) - self.surface.anchor());
        let rho = x.norm();
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => rho - r,
            Surface::Torus(_, big, r) => ((rho - big).powi(2) + z.powi(2)).sqrt() - r,
        }
    }

    /// `δ`, `δ′`, `δ″` and `δ‴` at `theta` (module docs, "The jet at a
    /// point"). Off the spine only: at the axis or the core circle the
    /// derivatives divide by zero.
    #[must_use]
    pub(crate) fn jet(&self, theta: T) -> [T; 4] {
        let three = T::from_f64(3.0);
        let q0 = self.conic.point_at(theta) - self.surface.anchor();
        let q1 = self.conic.derivative_at(theta);
        let q2 = self.conic.second_derivative_at(theta);
        let (x0, z0) = self.split(q0);
        let (x1, z1) = self.split(q1);
        let (x2, z2) = self.split(q2);
        let (x3, z3) = (x1 * (T::zero() - T::one()), T::zero() - z1);
        let rho = x0.norm();
        let rho1 = x0.dot(x1) / rho;
        let rho2 = (x1.dot(x1) + x0.dot(x2) - rho1.powi(2)) / rho;
        let rho3 = (three * x1.dot(x2) + x0.dot(x3) - three * rho1 * rho2) / rho;
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => [rho - r, rho1, rho2, rho3],
            Surface::Torus(_, big, r) => {
                let y = rho - big;
                let g = (y.powi(2) + z0.powi(2)).sqrt();
                let g1 = (y * rho1 + z0 * z1) / g;
                let g2 = (rho1.powi(2) + z1.powi(2) + y * rho2 + z0 * z2 - g1.powi(2)) / g;
                let g3 = (three * (rho1 * rho2 + z1 * z2) + y * rho3 + z0 * z3
                    - three * g1 * g2)
                    / g;
                [g - r, g1, g2, g3]
            }
        }
    }

    /// **A bound on `|δ⁗|` over the cell `[m − w, m + w]`**, or `None`
    /// where the cell may reach the spine and is decided on its value
    /// alone (module docs, "The fourth derivative over a cell").
    #[must_use]
    pub(crate) fn fourth(&self, m: T, w: T) -> Option<T> {
        let positive = |x: T| {
            matches!(
                decide(OFF_SPINE, Margin::sign_of(x), Band::enclosure_sign()),
                Ok(Sign::Positive)
            )
        };
        let hypot = |x: T, y: T| (x.powi(2) + y.powi(2)).sqrt();
        let speed = self.conic.speed_hi();
        let (x, z) = self.split(self.conic.point_at(m) - self.surface.anchor());
        let p = x.norm_squared();
        let pk = |k: i32| self.a1 + T::from_f64(2f64.powi(k)) * self.a2;
        let (p1, p2, p3, p4) = (pk(1), pk(2), pk(3), pk(4));
        let rho_lo = (x.norm() - speed * w).max((p - p1 * w).max(T::zero()).sqrt());
        if !positive(rho_lo) {
            return None;
        }
        let (r1, r3, r5, r7) = (
            rho_lo,
            rho_lo.powi(3),
            rho_lo.powi(5),
            rho_lo.powi(7),
        );
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        let rho1 = (p1 / (two * r1)).min(speed);
        let rho2 = p2 / (two * r1) + p1.powi(2) / (four * r3);
        let rho3 = p3 / (two * r1)
            + three * p1 * p2 / (four * r3)
            + three * p1.powi(3) / (T::from_f64(8.0) * r5);
        let rho4 = p4 / (two * r1)
            + (four * p1 * p3 + three * p2.powi(2)) / (four * r3)
            + T::from_f64(9.0) * p1.powi(2) * p2 / (four * r5)
            + T::from_f64(15.0) * p1.powi(4) / (T::from_f64(16.0) * r7);
        let Surface::Torus(_, big, _) = self.surface else {
            return Some(rho4);
        };
        let w1 = hypot(rho1, self.z1).min(speed);
        let (w2, w3, w4) = (
            hypot(rho2, self.z1),
            hypot(rho3, self.z1),
            hypot(rho4, self.z1),
        );
        let g_lo = hypot(x.norm() - big, z) - w1 * w;
        if !positive(g_lo) {
            return None;
        }
        let c3 = T::from_f64(1.154_700_538_379_251_6);
        Some(
            w4 + (four * w1 * w3 + three * w2.powi(2)) / g_lo
                + T::from_f64(6.0) * c3 * w1.powi(2) * w2 / g_lo.powi(2)
                + three * w1.powi(4) / g_lo.powi(3),
        )
    }
}
