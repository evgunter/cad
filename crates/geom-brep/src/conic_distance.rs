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
//! The point is read about the anchor: `q = (C₀ − o) + a·û cos θ +
//! b·v̂ sin θ`, the centre's offset `C₀ − o` read off the point at
//! `θ = 0` as `C(0) − o − a·û`, so each reading is a short chain on
//! lengths of the conic's own size and its distance from the surface,
//! not on where either stands in the world. `q′ = −a·û sin θ +
//! b·v̂ cos θ`, `q″ = −(q − (C₀ − o))` and `q‴ = −q′`. `P = X·X` has `P′ = 2X·X′`, `P″ = 2(X′·X′ + X·X″)` and
//! `P‴ = 2(3X′·X″ + X·X‴)`, and `ρ² = P` gives `ρρ′ = X·X′`,
//! `ρρ″ = X′·X′ + X·X″ − ρ′²`, `ρρ‴ = 3X′·X″ + X·X‴ − 3ρ′ρ″`. On a torus
//! `g² = (ρ − R)² + z²` gives `g′`, `g″`, `g‴` the same way from
//! `y = (ρ − R, z)` and its derivatives. Each is a short chain on the
//! point's offset and its derivatives, divided by `ρ` or `g`.
//!
//! # The step on a torus
//!
//! On a torus the walk steps not `δ` but `F = G(G + 4Rρ)` with
//! `G = δ(δ + 2r) = g² − r²`, so `G + 4Rρ = (ρ + R)² + z² − r²` and `F`
//! is the torus's quartic, a trigonometric polynomial along the conic of
//! degree two on a circle and four on an ellipse. Its jet is the product
//! rule on `G`'s (from `u = δ + r`: `G = u² − r²`, `G′ = 2uu′`,
//! `G″ = 2(u′² + uu″)`, `G‴ = 2(3u′u″ + uu‴)`) and `ρ`'s. Its fourth
//! derivative is bounded everywhere by `Σ k⁴·|Aₖ|` over its harmonics,
//! each amplitude interpolated from sixteen point values of `F` round
//! the turn, exact for a polynomial of degree below eight. `F` shares
//! `δ`'s sign and zero set, and a piece is read clear in metres through
//! the ceiling `|F|/|δ| = |δ + 2r|·Q ≤ (|δ|_hi + 2r)·Q_hi`, `Q =
//! (ρ + R)² + z² − r²` at its most over the piece (`|δ|` moving at most
//! the conic's top speed per radian, `ρ` at most `σ` and `z` at most
//! `Z`). Every value, sign and root the walk reads is `δ`'s, at the
//! point. A sphere's and a wall's walk steps `δ` itself.
//!
//! # A root's pose
//!
//! A root the walk placed is placed where its crossing is decided
//! transversal past what rounding can move: where `R·|δ′|/|C′| − L` is
//! decided positive, `R` the run's rounding reach and `L` the lever the
//! point's reading is formed at, `|C₀ − o|` plus the larger semi-axis
//! (plus the major radius on a torus). A root whose pose is not decided
//! refuses as a tangency, over the narrowest bracket about it whose two
//! ends read `δ` definite and opposite in sign on the carrier and the
//! surface as stored ([`Enclosed`]), half-widths of `ε/2` of arc doubled
//! inside its monotone piece; where none reads so, over the piece.
//!
//! # The fourth derivative over a cell
//!
//! The rates come from the amplitudes of two simple forms along the conic.
//! `X = e + α cos θ + β sin θ` (`e = ⊥(C₀ − o)`, read off the point at
//! `θ = 0` as `⊥(C(0) − o − a·û)`; `α = ⊥(a·û)`,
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
//! Each is also bounded through `ρ = |X|` itself: `X⁽ᵏ⁾` is `±X′` or
//! `∓(X − e)` for `k ≥ 1`, at most `σ`, the root of the larger eigenvalue
//! of the Gram matrix of `α` and `β`, `(|α|² + |β|²)/2 + A₂`; and a
//! length's `k`-th derivative, a symmetric form, is bounded by
//! `1, 1/ρ, (2/√3)/ρ², 3/ρ³` (`k = 1..4`: the largest of its values on
//! one direction, `|∂ₜᵏ|y + t·h||` at angle `φ` to `y`, `sin²φ/ρ`,
//! `3 sin²φ |cos φ|/ρ²`, `3 sin²φ |5 sin²φ − 4|/ρ³`, a symmetric form's
//! norm being its largest value on one direction). So `ρ₁ ≤ σ`,
//! `ρ₂ ≤ σ + σ²/ρ̲`, `ρ₃ ≤ σ + 3σ²/ρ̲ + (2/√3)σ³/ρ̲²` and
//! `ρ₄ ≤ σ + 7σ²/ρ̲ + 6(2/√3)σ³/ρ̲² + 3σ⁴/ρ̲³`, and each rate is the lesser
//! of its two bounds: the amplitudes' is the small one where the conic
//! hugs a surface of revolution (a carrier along a tube), the length's
//! where the conic is large against its distance from the axis.
//!
//! On a sphere or a wall `δ⁗ = ρ⁗`, bounded by `ρ₄`. On a torus
//! `δ = g(w) − r` with `w = (ρ, z)` the conic's image in the half-plane
//! through the axis and `g` the distance from the core point `(R, 0)`,
//! a length, its derivatives bounded as above. With
//! `Wₖ = |(ρₖ, Z)|` bounding `|w⁽ᵏ⁾|` and `g̲` the least `g` over the cell,
//! Faà di Bruno gives
//!
//! `|δ⁗| ≤ W₄ + (4W₁W₃ + 3W₂²)/g̲ + 6·(2/√3)·W₁²W₂/g̲² + 3W₁⁴/g̲³`.
//!
//! `W₁` is also at most the conic's top speed, since the half-plane image
//! moves no faster than the point. The cell's least `ρ` is the larger of
//! `ρ(m) − σ·w` and `√(P(m) − P₁·w)`, and its least `g` is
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

use crate::half_angle::{
    Fourth, Local, ReadPast, RootPose, SubdivisionFrame, SubdivisionRows, Terms,
    certified_subdivision_posed,
};
use crate::roots::RootRefusal;
use geom::Conic;
use geom_core::k_stats::decide;
use geom_core::lift::Certified;
use geom_core::{
    Band, CertifiedBounds, Decide, Interval, Margin, Point3, Sign, UnitVec3, Vec3,
};

/// The row a cell's least distance from the spine (the axis, the centre,
/// the core circle) is decided positive under, so that its fourth
/// derivative is bounded there (module docs).
const OFF_SPINE: &str = "conic_distance_off_spine";

/// `2/√3`, the third derivative's bound on a length (module docs).
const NORM_THIRD: f64 = 1.154_700_538_379_251_6;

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
    /// A bound on `|X⁽ᵏ⁾|`, `k ≥ 1`: the speed of the point's part off
    /// the axis.
    sigma: T,
    /// The centre's offset from the anchor, `C₀ − o`, and the semi-axis
    /// vectors `a·û` and `b·v̂`: the point is read about the anchor as
    /// `C₀ − o + a·û cos θ + b·v̂ sin θ`.
    centre: Vec3<T>,
    semi: (Vec3<T>, Vec3<T>),
}

impl<'a, T: Decide> ConicDistance<'a, T> {
    /// `conic`'s distance from `surface`, with its amplitudes.
    #[must_use]
    pub(crate) fn new(conic: &'a dyn Conic<T>, surface: Surface<T>) -> Self {
        let axis = surface.axis();
        let perp = |x: Vec3<T>| axis.map_or(x, |a| x - a.get() * x.dot(a.get()));
        let (big_a, big_b) = conic.semi_axis_vectors();
        // The centre's offset, read off the conic's point at `θ = 0`,
        // `C₀ + a·û`.
        let centre = conic.point_at(T::zero()) - surface.anchor() - big_a;
        let e = perp(centre);
        let (alpha, beta) = (perp(big_a), perp(big_b));
        let hypot = |x: T, y: T| (x.powi(2) + y.powi(2)).sqrt();
        let (na, nb) = (alpha.norm(), beta.norm());
        let half = T::from_f64(0.5);
        let a1 = T::from_f64(2.0) * hypot(e.dot(alpha), e.dot(beta));
        let a2 = hypot((na - nb) * (na + nb) * half, alpha.dot(beta));
        // `X′`'s and `X″`'s top length: the larger eigenvalue of the Gram
        // matrix of `α` and `β`, `(|α|² + |β|²)/2 + A₂`.
        let sigma = ((na.powi(2) + nb.powi(2)) * half + a2).sqrt();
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
            sigma,
            centre,
            semi: (big_a, big_b),
        }
    }

    /// The point's offset from the anchor and its first two derivatives
    /// at `theta`, read about the anchor (module docs, "The jet at a
    /// point").
    fn offset(&self, theta: T) -> (Vec3<T>, Vec3<T>, Vec3<T>) {
        let (a, b) = self.semi;
        let (sin, cos) = theta.sin_cos();
        let along = a * cos + b * sin;
        (self.centre + along, b * cos - a * sin, -along)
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
        let (x, z) = self.split(self.offset(theta).0);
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
        self.jets(theta).0
    }

    /// `δ`'s jet and `ρ`'s at `theta`.
    fn jets(&self, theta: T) -> ([T; 4], [T; 4]) {
        let three = T::from_f64(3.0);
        let (q0, q1, q2) = self.offset(theta);
        let (x0, z0) = self.split(q0);
        let (x1, z1) = self.split(q1);
        let (x2, z2) = self.split(q2);
        let (x3, z3) = (x1 * (T::zero() - T::one()), T::zero() - z1);
        let rho = x0.norm();
        let rho1 = x0.dot(x1) / rho;
        let rho2 = (x1.dot(x1) + x0.dot(x2) - rho1.powi(2)) / rho;
        let rho3 = (three * x1.dot(x2) + x0.dot(x3) - three * rho1 * rho2) / rho;
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => {
                ([rho - r, rho1, rho2, rho3], [rho, rho1, rho2, rho3])
            }
            Surface::Torus(_, big, r) => {
                let y = rho - big;
                let g = (y.powi(2) + z0.powi(2)).sqrt();
                let g1 = (y * rho1 + z0 * z1) / g;
                let g2 = (rho1.powi(2) + z1.powi(2) + y * rho2 + z0 * z2 - g1.powi(2)) / g;
                let g3 =
                    (three * (rho1 * rho2 + z1 * z2) + y * rho3 + z0 * z3 - three * g1 * g2) / g;
                ([g - r, g1, g2, g3], [rho, rho1, rho2, rho3])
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
        let (x, z) = self.split(self.offset(m).0);
        let p = x.norm_squared();
        let pk = |k: u32| self.a1 + T::integer(1u32 << k) * self.a2;
        let (p1, p2, p3, p4) = (pk(1), pk(2), pk(3), pk(4));
        let rho_lo = (x.norm() - self.sigma * w).max((p - p1 * w).max(T::zero()).sqrt());
        if !positive(rho_lo) {
            return None;
        }
        let (r1, r3, r5, r7) = (rho_lo, rho_lo.powi(3), rho_lo.powi(5), rho_lo.powi(7));
        let (two, three, four) = (T::from_f64(2.0), T::from_f64(3.0), T::from_f64(4.0));
        // Through `P`'s amplitudes, Faà di Bruno on `√P`.
        let rho1 = p1 / (two * r1);
        let rho2 = p2 / (two * r1) + p1.powi(2) / (four * r3);
        let rho3 = p3 / (two * r1)
            + three * p1 * p2 / (four * r3)
            + three * p1.powi(3) / (T::from_f64(8.0) * r5);
        let rho4 = p4 / (two * r1)
            + (four * p1 * p3 + three * p2.powi(2)) / (four * r3)
            + T::from_f64(9.0) * p1.powi(2) * p2 / (four * r5)
            + T::from_f64(15.0) * p1.powi(4) / (T::from_f64(16.0) * r7);
        // Through `X`'s rates, Faà di Bruno on `|X|`.
        let (c3, six) = (T::from_f64(NORM_THIRD), T::from_f64(6.0));
        let sg = self.sigma;
        let norm2 = sg + sg.powi(2) / r1;
        let norm3 = sg + three * sg.powi(2) / r1 + c3 * sg.powi(3) / r1.powi(2);
        let norm4 = sg
            + T::from_f64(7.0) * sg.powi(2) / r1
            + six * c3 * sg.powi(3) / r1.powi(2)
            + three * sg.powi(4) / r3;
        let (rho1, rho2, rho3, rho4) = (
            rho1.min(sg),
            rho2.min(norm2),
            rho3.min(norm3),
            rho4.min(norm4),
        );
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
        Some(
            w4 + (four * w1 * w3 + three * w2.powi(2)) / g_lo
                + six * c3 * w1.powi(2) * w2 / g_lo.powi(2)
                + three * w1.powi(4) / g_lo.powi(3),
        )
    }

    /// **The lever a root's pose is read at**: the centre's distance from
    /// the anchor, the larger semi-axis and, on a torus, its major
    /// radius, the lengths the point read about the anchor is formed from
    /// (module docs, "A root's pose").
    #[must_use]
    fn lever(&self) -> T {
        let tube = match self.surface {
            Surface::Torus(_, big, _) => big,
            Surface::Sphere(..) | Surface::Wall(..) => T::zero(),
        };
        self.centre.norm() + self.conic.speed_hi() + tube
    }

    /// **The torus's step `F = G(G + 4Rρ)`, `G = δ(δ + 2r)`, and its
    /// jet** at `theta` (module docs, "The step on a torus"), by the
    /// product rule on the distance's jet and `ρ`'s; zero off a torus.
    #[must_use]
    pub(crate) fn step_jet(&self, theta: T) -> [T; 4] {
        let Surface::Torus(_, big, r) = self.surface else {
            return [T::zero(); 4];
        };
        let (d, rho) = self.jets(theta);
        let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
        // `G = u² − r²`, `u = δ + r` the distance from the core circle.
        let u = [d[0] + r, d[1], d[2], d[3]];
        let g = [
            (u[0] - r) * (u[0] + r),
            two * u[0] * u[1],
            two * (u[1].powi(2) + u[0] * u[2]),
            two * (three * u[1] * u[2] + u[0] * u[3]),
        ];
        let four_big = T::from_f64(4.0) * big;
        let h: [T; 4] = core::array::from_fn(|k| g[k] + four_big * rho[k]);
        [
            g[0] * h[0],
            g[1] * h[0] + g[0] * h[1],
            g[2] * h[0] + two * g[1] * h[1] + g[0] * h[2],
            g[3] * h[0] + three * (g[2] * h[1] + g[1] * h[2]) + g[0] * h[3],
        ]
    }

    /// `F` at `theta`, read at the point; zero off a torus.
    #[must_use]
    fn step_value(&self, theta: T) -> T {
        let Surface::Torus(_, big, r) = self.surface else {
            return T::zero();
        };
        let (x, z) = self.split(self.offset(theta).0);
        let rho = x.norm();
        let g = ((rho - big).powi(2) + z.powi(2)).sqrt();
        let gg = (g - r) * (g + r);
        gg * (gg + T::from_f64(4.0) * big * rho)
    }

    /// **A bound on `|F⁗|` everywhere**, `Σ k⁴·|Aₖ|` over `F`'s harmonics
    /// up to `degree` (at most seven), each amplitude interpolated from
    /// sixteen point values of `F` round the turn (module docs, "The step
    /// on a torus").
    #[must_use]
    pub(crate) fn step_fourth(&self, degree: u8) -> T {
        let n = 16u32;
        let values: Vec<(T, T)> = (0..n)
            .map(|j| {
                let theta = T::tau() * T::integer(j) / T::integer(n);
                (theta, self.step_value(theta))
            })
            .collect();
        let scale = T::from_f64(2.0) / T::integer(n);
        (1..=u32::from(degree)).fold(T::zero(), |acc, k| {
            let (c, s) = values
                .iter()
                .fold((T::zero(), T::zero()), |(c, s), &(theta, f)| {
                    let (sin, cos) = (T::integer(k) * theta).sin_cos();
                    (c + f * cos, s + f * sin)
                });
            let amplitude = ((c * scale).powi(2) + (s * scale).powi(2)).sqrt();
            acc + T::integer(k.pow(4)) * amplitude
        })
    }

    /// **A ceiling on `|F| / |δ|` over the cell `[m − w, m + w]`**,
    /// `|δ + 2r|·Q` with `Q = (ρ + R)² + z² − r²` each at its most there
    /// (module docs, "The step on a torus"); one off a torus.
    #[must_use]
    pub(crate) fn step_per_metre(&self, m: T, w: T) -> T {
        let Surface::Torus(_, big, r) = self.surface else {
            return T::one();
        };
        let (x, z) = self.split(self.offset(m).0);
        let rho_hi = x.norm() + self.sigma * w;
        let z_hi = z.abs() + self.z1 * w;
        let d_hi = self.value(m).abs() + self.conic.speed_hi() * w;
        let two = T::from_f64(2.0);
        (d_hi + two * r) * ((rho_hi + big).powi(2) + z_hi.powi(2) - r * r)
    }
}

impl<T: geom_core::Real> Surface<T> {
    /// **The distance's surface of a face's**: a sphere's centre and
    /// radius, a cylinder's axis and radius, a torus's axis and radii;
    /// `None` for another kind.
    #[must_use]
    pub(crate) fn of(surface: &geom::Surface<T>) -> Option<Self> {
        let line = |frame: &geom::Frame<T>| geom::Line {
            origin: frame.origin(),
            dir: frame.axis_unit(),
        };
        match *surface {
            geom::Surface::Sphere { frame, radius, .. } => {
                Some(Self::Sphere(frame.origin(), radius.get()))
            }
            geom::Surface::Cylinder { frame, radius, .. } => {
                Some(Self::Wall(line(&frame), radius.get()))
            }
            geom::Surface::Torus { frame, ring, .. } => Some(Self::Torus(
                line(&frame),
                ring.major_radius(),
                ring.minor_radius(),
            )),
            _ => None,
        }
    }
}

/// **`δ` read in outward-rounded arithmetic on the carrier and the
/// surface as stored**: both crossed into `Interval` through their
/// certified enclosures ([`geom_core::lift::Certified`]), so a frame
/// stated at `f64` reads as the enclosure of its polar factor
/// ([`geom::Frame::map_scalar`]), and [`ConicDistance::value`] read
/// there. A parameter whose enclosure has a definite sign has that sign
/// on the curve the carrier names, so two parameters of opposite
/// definite signs bracket a root of `δ` between them.
pub(crate) struct Enclosed {
    carrier: geom::Curve3<Interval>,
    surface: Surface<Interval>,
}

impl Enclosed {
    /// `carrier`'s distance from `surface`, both lifted; `None` where the
    /// carrier is no conic or the surface no torus, sphere or cylinder.
    #[must_use]
    pub(crate) fn new<T: CertifiedBounds>(
        carrier: &geom::Curve3<T>,
        surface: &geom::Surface<T>,
    ) -> Option<Self> {
        let lifted = carrier.map_scalar(Certified);
        lifted.conic()?;
        Some(Self {
            carrier: lifted,
            surface: Surface::of(&surface.map_scalar(Certified))?,
        })
    }

    /// The enclosure of `δ` at `theta`.
    #[must_use]
    pub(crate) fn value(&self, theta: Interval) -> Interval {
        match self.carrier.conic() {
            Some(conic) => ConicDistance::new(conic, self.surface).value(theta),
            None => geom_core::poison(),
        }
    }

    /// `δ`'s sign at `theta` where its enclosure decides one off zero,
    /// else `None`.
    #[must_use]
    pub(crate) fn sign(&self, theta: Interval) -> Option<Sign> {
        match decide(
            STORED_SIGN,
            Margin::sign_of(self.value(theta)),
            Band::enclosure_sign(),
        ) {
            Ok(sign @ (Sign::Positive | Sign::Negative)) => Some(sign),
            Ok(Sign::Zero) | Err(_) => None,
        }
    }
}

/// The row `δ`'s sign is decided under on the carrier and the surface as
/// stored ([`Enclosed::sign`]).
const STORED_SIGN: &str = "conic_distance_stored_sign";

/// The row a root's pose is decided under ([`walk`]).
const NEAR_TANGENT: &str = "conic_distance_near_tangent";

/// The row a bracket's end is decided inside its root's piece under
/// ([`walk`]).
const IN_PIECE: &str = "conic_distance_bracket_in_piece";

/// **The rounding reach a root's pose is decided at**, read through the
/// one `Tolerance` door ([`geom_core::Tolerance::rounding_reach`]) at the
/// band's `ε` and `K`.
#[must_use]
pub(crate) fn rounding_reach<T: geom_core::Real>(band: Band) -> T {
    let reach = geom_core::Tolerance {
        eps: band.zero(),
        k: band.k(),
    }
    .rounding_reach();
    // from_computed: owed(conic-distance-walk-reach-handed-down) — the pose's reach, read at the band
    T::from_computed(reach)
}

/// **What poses each root the walk places** ([`walk`]): the rounding
/// reach the pose is decided at, and `δ`'s sign on the carrier and the
/// surface as stored, where the scalar reads one.
pub(crate) struct Posed<T> {
    /// The rounding reach.
    pub(crate) reach: T,
    /// `δ`'s enclosed sign, or `None` where the scalar has no such read.
    pub(crate) enclosed: Option<crate::within_band::EnclosedSign<T>>,
}

/// **The certified subdivision on a conic's distance from `surface`**
/// over the whole turn, read past what it refuses
/// ([`crate::half_angle::certified_subdivision_posed`]): on a torus the
/// step `F` (module docs, "The step on a torus"), its fourth derivative
/// bounded everywhere by its harmonics and its ceiling per metre per
/// piece; on a sphere or a wall `δ` itself, its fourth derivative
/// bounded per piece; `δ` read for every value and sign; its zero set of
/// `degree`, under `rows`.
///
/// Each root is posed where `posed` is given (module docs, "A root's
/// pose"): it is placed where the margin `R·|δ′|/|C′| − L` is decided
/// positive, `R` the rounding reach and `L` the lever, and otherwise
/// refuses as a tangency over the narrowest bracket about it whose two
/// ends read definite opposite signs as stored (half-widths of `ε/2` of
/// arc, doubled), failing that over its monotone piece.
///
/// # Errors
///
/// What [`crate::half_angle::certified_subdivision_posed`] refuses for
/// the turn as a whole.
pub(crate) fn walk<T: Decide>(
    conic: &dyn Conic<T>,
    surface: Surface<T>,
    (t0, t1): (T, T),
    (degree, rows): (u8, &SubdivisionRows),
    posed: Option<&Posed<T>>,
    band: Band,
) -> Result<ReadPast<T>, RootRefusal> {
    let distance = ConicDistance::new(conic, surface);
    let two = T::from_f64(2.0);
    let positive = |row, x: T| {
        matches!(
            decide(row, Margin::sign_of(x), Band::enclosure_sign()),
            Ok(Sign::Positive)
        )
    };
    let lever = distance.lever();
    let clears = |theta: T| {
        posed.is_some_and(|posed| {
            let speed = distance.offset(theta).1.norm();
            let slope = distance.jet(theta)[1].abs();
            positive(NEAR_TANGENT, posed.reach * slope / speed - lever)
        })
    };
    let half = band.zero_width().at::<T>() / two;
    let bracket = |root: T, (l, r): (T, T)| -> Option<(T, T)> {
        let enclosed = posed?.enclosed.as_ref()?;
        let mut h = half / distance.offset(root).1.norm();
        loop {
            let (a, b) = (root - h, root + h);
            if !(positive(IN_PIECE, a - l) && positive(IN_PIECE, r - b)) {
                return None;
            }
            if let (Some(sa), Some(sb)) = (enclosed(a), enclosed(b))
                && sa != sb
            {
                return Some((a, b));
            }
            h = h * two;
        }
    };
    let pose = RootPose {
        clears: &clears,
        bracket: &bracket,
    };
    let jet = |theta: T| distance.jet(theta);
    let over = |m: T, w: T| distance.fourth(m, w);
    let step_jet = |theta: T| distance.step_jet(theta);
    let per_metre = |m: T, w: T| distance.step_per_metre(m, w);
    let local = match surface {
        Surface::Torus(..) => Local {
            at: &step_jet,
            fourth: Fourth::Everywhere(distance.step_fourth(degree)),
            degree,
            per_metre: Some(&per_metre),
        },
        Surface::Sphere(..) | Surface::Wall(..) => Local {
            at: &jet,
            fourth: Fourth::PerCell {
                over: &over,
                slope_hi: distance.slope_hi(),
            },
            degree,
            per_metre: None,
        },
    };
    certified_subdivision_posed(
        Terms::Local(local),
        &|theta| distance.value(theta),
        &SubdivisionFrame {
            t0,
            t1,
            speed_hi: conic.speed_hi(),
            noise: T::zero(),
            f_per_metre: T::one(),
            f_per_metre_hi: T::one(),
            residual_reach: None,
        },
        rows,
        posed.map(|_| &pose),
        band,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    //! The distance, its jet and its fourth-derivative bound against a
    //! double-double Taylor series of the same function along the conic.

    use super::*;
    use crate::curve_face::conic_oracle::exact::Dd;
    use geom_core::Vec3;

    /// A truncated Taylor series in `t`, five terms, in double-double.
    #[derive(Clone, Copy)]
    struct S([Dd; 5]);

    impl S {
        fn c(x: f64) -> Self {
            let mut s = [Dd::of(0.0); 5];
            s[0] = Dd::of(x);
            Self(s)
        }
        fn add(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| self.0[k].add(o.0[k])))
        }
        fn sub(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| self.0[k].sub(o.0[k])))
        }
        fn mul(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| {
                (0..=k).fold(Dd::of(0.0), |acc, j| acc.add(self.0[j].mul(o.0[k - j])))
            }))
        }
        fn sqrt(self) -> Self {
            let mut s = [Dd::of(0.0); 5];
            s[0] = self.0[0].sqrt();
            let two_s0 = s[0].add(s[0]);
            for k in 1..5 {
                let cross = (1..k).fold(Dd::of(0.0), |acc, j| acc.add(s[j].mul(s[k - j])));
                s[k] = self.0[k].sub(cross).div(two_s0);
            }
            Self(s)
        }
        /// The `k`-th derivative at `t = 0`.
        fn derivative(self, k: usize) -> f64 {
            let fact = [1.0, 1.0, 2.0, 6.0, 24.0][k];
            self.0[k].to_f64() * fact
        }
    }

    type V = [S; 3];

    fn dot(a: V, b: V) -> S {
        a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
    }

    /// The conic's offset from `o` along `θ₀ + t`, as series.
    fn offset(conic: &dyn Conic<f64>, o: Point3<f64>, theta: f64) -> V {
        let (a, b) = conic.semi_axis_vectors();
        let c = conic.point_at(0.0) - o - a;
        let (s, k) = geom_core::Real::sin_cos(theta);
        let even = [1.0, 0.0, -0.5, 0.0, 1.0 / 24.0];
        let odd = [0.0, 1.0, 0.0, -1.0 / 6.0, 0.0];
        let series = |f: [f64; 5]| S(f.map(Dd::of));
        let cos = series(core::array::from_fn(|i| k * even[i] - s * odd[i]));
        let sin = series(core::array::from_fn(|i| s * even[i] + k * odd[i]));
        core::array::from_fn(|i| {
            S::c(c.to_array()[i])
                .add(cos.mul(S::c(a.to_array()[i])))
                .add(sin.mul(S::c(b.to_array()[i])))
        })
    }

    /// `δ` along `θ₀ + t`, as a series.
    fn delta(d: &ConicDistance<'_, f64>, theta: f64) -> S {
        let q = offset(d.conic, d.surface.anchor(), theta);
        let (x, z) = match d.surface.axis() {
            None => (q, S::c(0.0)),
            Some(a) => {
                let a = a.get().to_array().map(S::c);
                let z = dot(q, a);
                (core::array::from_fn(|i| q[i].sub(z.mul(a[i]))), z)
            }
        };
        let rho = dot(x, x).sqrt();
        match d.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => rho.sub(S::c(r)),
            Surface::Torus(_, big, r) => {
                let y = rho.sub(S::c(big));
                y.mul(y).add(z.mul(z)).sqrt().sub(S::c(r))
            }
        }
    }

    fn circle(c: [f64; 3], n: [f64; 3], radius: f64) -> geom::Curve3<f64> {
        let n = Vec3::from_array(n);
        let frame = geom::Frame::new(Point3::from_array(c), n, n.orthonormal_basis().0);
        geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)))
    }

    /// The face surface a row's distance is read against.
    fn face(surface: Surface<f64>) -> geom::Surface<f64> {
        let frame = |o: Point3<f64>, n: Vec3<f64>| geom::Frame::new(o, n, n.orthonormal_basis().0);
        let tol = geom_core::Tol::witness();
        match surface {
            Surface::Sphere(o, r) => geom::Surface::Sphere {
                frame: frame(o, Vec3::new(0.0, 0.0, 1.0)),
                radius: geom::Radius::fixture(r, tol),
            },
            Surface::Wall(l, r) => geom::Surface::Cylinder {
                frame: frame(l.origin, l.dir.get()),
                radius: geom::Radius::fixture(r, tol),
            },
            Surface::Torus(l, big, r) => geom::Surface::Torus {
                frame: frame(l.origin, l.dir.get()),
                ring: geom::RingTorus::fixture(big, r, tol),
            },
        }
    }

    fn torus(big: f64, r: f64) -> Surface<f64> {
        Surface::Torus(
            geom::Line {
                origin: Point3::new(0.1, -0.2, 0.3),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            big,
            r,
        )
    }

    /// The carriers of every kind against tori about `(0.1, −0.2, 0.3)`
    /// (`R = 1` with `r = 0.25` and `0.9`, and the thin `R = 100`,
    /// `r = 0.01`), a unit sphere and walls there.
    fn rows() -> Vec<(&'static str, geom::Curve3<f64>, Surface<f64>)> {
        let o = [0.1, -0.2, 0.3];
        let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
        vec![
            (
                "along the tube, tilted 1e-3",
                circle(at(0.0, 0.0, 0.25 + 1e-6), [1e-3, 0.0, 1.0], 1.0),
                torus(1.0, 0.25),
            ),
            (
                "along the tube, off the axis",
                circle(at(1e-2, 0.0, 0.0), [0.0, 0.0, 1.0], 1.25 + 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "winding round the tube",
                circle(at(1.0, 0.0, 0.0), [0.0, 1.0, 0.0], 0.25 + 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "winding round the tube, tilted",
                circle(at(1.0, 0.0, 0.0), [1e-3, 1.0, 0.0], 0.25 - 1e-7),
                torus(1.0, 0.25),
            ),
            (
                "a Villarceau-like circle",
                circle(
                    at(0.25, 0.0, 0.0),
                    [0.0, -0.968_245_836_551_854_2, 0.25],
                    1.0,
                ),
                torus(1.0, 0.25),
            ),
            (
                "a large circle crossing",
                circle(at(30.0, 0.0, 0.0), [0.3, 0.1, 1.0], 29.0),
                torus(1.0, 0.25),
            ),
            (
                "through the hole, near the axis",
                circle(at(0.0, 0.02, 0.0), [1.0, 0.0, 0.0], 0.5),
                torus(1.0, 0.25),
            ),
            (
                "an ellipse, tilted",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.2, 0.1, 0.05),
                    [0.3, -0.2, 1.0],
                    [1.0, 1.0, 0.0],
                    1.3,
                    0.6,
                ),
                torus(1.0, 0.25),
            ),
            (
                "a thin ring, winding",
                circle(at(100.0, 0.0, 0.0), [0.0, 1.0, 0.0], 0.01 + 1e-7),
                torus(100.0, 0.01),
            ),
            (
                "winding round the tube, its centre off the core",
                circle(at(1.0 + 1e-3, 0.0, 2e-3), [0.05, 1.0, 0.0], 0.25 - 1e-6),
                torus(1.0, 0.25),
            ),
            (
                "a thin ring, winding off the core",
                circle(at(100.0 - 2e-3, 0.0, 1e-3), [0.0, 1.0, 0.02], 0.01),
                torus(100.0, 0.01),
            ),
            (
                "a large circle past the core, in a meridian plane",
                circle(at(1.0, 0.0, 5.02), [0.0, 1.0, 0.0], 5.0),
                torus(1.0, 0.25),
            ),
            (
                "a small circle round the core, off it",
                circle(at(1.06, 0.0, 0.0), [0.0, 1.0, 0.0], 0.1),
                torus(1.0, 0.25),
            ),
            (
                "a small circle round the core, near it",
                circle(at(1.09, 0.0, 0.01), [0.0, 1.0, 0.3], 0.1),
                torus(1.0, 0.25),
            ),
            (
                "a fat ring, winding",
                circle(at(1.0, 0.0, 0.0), [0.0, 1.0, 1e-3], 0.9 - 1e-6),
                torus(1.0, 0.9),
            ),
            (
                "a sphere's small circle, tilted",
                circle(at(0.3, 0.1, 0.8), [0.2, 0.1, 1.0], 0.6),
                Surface::Sphere(Point3::from_array(o), 1.0),
            ),
            (
                "an ellipse through a sphere's centre",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.05, 0.0, 0.0),
                    [0.0, 0.3, 1.0],
                    [1.0, 0.0, 0.0],
                    2.0,
                    0.7,
                ),
                Surface::Sphere(Point3::from_array(o), 1.0),
            ),
            (
                "a circle round a wall, tilted",
                circle(at(0.01, 0.0, 0.0), [0.1, 0.0, 1.0], 2.0),
                Surface::Wall(
                    geom::Line {
                        origin: Point3::from_array(o),
                        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                    },
                    2.0,
                ),
            ),
            (
                "an ellipse across a wall",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.5, -0.3, 0.2),
                    [1.0, 0.2, 0.4],
                    [0.0, 1.0, 0.0],
                    3.0,
                    1.1,
                ),
                Surface::Wall(
                    geom::Line {
                        origin: Point3::from_array(o),
                        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                    },
                    1.5,
                ),
            ),
        ]
    }

    /// The largest `|δ⁗|` sampled over `[m − w, m + w]` over the bound, or
    /// `None` where the cell is read on its value alone.
    fn worst(d: &ConicDistance<'_, f64>, m: f64, w: f64) -> Option<f64> {
        let bound = d.fourth(m, w)?;
        let n = 24;
        let most = (0..=n)
            .map(|i| {
                delta(d, m - w + 2.0 * w * f64::from(i) / f64::from(n))
                    .derivative(4)
                    .abs()
            })
            .fold(0.0, f64::max);
        Some(most / bound)
    }

    /// **The fourth-derivative bound holds over every cell, and the jet is
    /// the function's**: on each carrier kind (along the tube, winding
    /// round it, Villarceau-like, a large circle, near the axis, an
    /// ellipse, thin and fat rings; on a sphere and a wall, circles and
    /// ellipses, one through the centre), cells of half-width `1e-3` to `0.4` at 12
    /// places round the turn. A cell read on its value alone is counted,
    /// never sampled. The jet at each cell's middle agrees with the series
    /// to `1e-6` of its scale.
    #[test]
    fn the_fourth_bound_holds_against_the_series_on_every_kind() {
        let mut report = String::new();
        for (label, carrier, surface) in rows() {
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, surface);
            let (mut most, mut alone, mut read) = (0.0_f64, 0, 0);
            for i in 0..12 {
                let m = f64::from(i) * core::f64::consts::TAU / 12.0 + 0.0123;
                let series = delta(&d, m);
                if d.fourth(m, 0.0).is_some() {
                    let jet = d.jet(m);
                    for (k, &got) in jet.iter().enumerate() {
                        let want = series.derivative(k);
                        let scale = 1.0 + want.abs();
                        assert!(
                            (got - want).abs() <= 1e-6 * scale,
                            "{label} at {m}: δ^({k}) read {got}, the series {want}"
                        );
                    }
                }
                for w in [1e-3, 0.05, 0.4] {
                    match worst(&d, m, w) {
                        Some(ratio) => {
                            read += 1;
                            most = most.max(ratio);
                            assert!(
                                ratio <= 1.0,
                                "{label}: |δ⁗| at {ratio} of its bound over ({m} ± {w})"
                            );
                        }
                        None => alone += 1,
                    }
                }
            }
            let _ = core::fmt::Write::write_fmt(
                &mut report,
                format_args!("{label}: worst {most:.3}, {read} bounded, {alone} on the value\n"),
            );
        }
        eprintln!("{report}");
    }

    /// **The enclosed read has the series' sign wherever `δ` is clear of
    /// zero** ([`Enclosed`]): on every row, at 64 places round the turn,
    /// the enclosure of `δ` on the lifted carrier is certified, and where
    /// the series (read on the stored frame) is at least `1e-9` from zero
    /// the enclosure's sign is definite and the series'. Where the series
    /// changes sign between two places, the enclosures there are definite
    /// and opposite: they bracket the crossing.
    #[test]
    fn the_enclosed_read_brackets_what_the_series_crosses() {
        use geom_core::lift::Lift;
        use geom_core::{Bounds, Interval};
        let sign = |x: Interval| {
            if x.lo() > 0.0 {
                1
            } else if x.hi() < 0.0 {
                -1
            } else {
                0
            }
        };
        let mut brackets = 0;
        for (label, carrier, surface) in rows() {
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, surface);
            let enclosed = Enclosed::new(&carrier, &face(surface)).unwrap();
            let n = 64;
            let reads: Vec<(f64, Interval)> = (0..n)
                .map(|i| {
                    let t = f64::from(i) * core::f64::consts::TAU / f64::from(n) + 0.0123;
                    let got = enclosed.value(geom_core::lift::Certified.of(t));
                    assert!(got.is_certified(), "{label} at {t}: {got:?}");
                    (delta(&d, t).derivative(0), got)
                })
                .collect();
            for &(want, got) in &reads {
                if want.abs() >= 1e-9 {
                    let s = if want > 0.0 { 1 } else { -1 };
                    assert_eq!(sign(got), s, "{label}: series {want}, enclosure {got:?}");
                }
            }
            for k in 0..reads.len() {
                let ((a, ga), (b, gb)) = (reads[k], reads[(k + 1) % reads.len()]);
                if a.abs() >= 1e-9 && b.abs() >= 1e-9 && (a > 0.0) != (b > 0.0) {
                    assert_eq!(sign(ga) * sign(gb), -1, "{label}: {ga:?} to {gb:?}");
                    brackets += 1;
                }
            }
        }
        assert!(brackets > 0, "no row crosses at the places read");
    }

    /// **A root whose pose does not clear refuses over the narrowest
    /// bracket its ends' enclosed signs show, and over its monotone piece
    /// where the scalar reads no enclosed sign** ([`walk`], [`Posed`]):
    /// at a reach of zero no pose clears, so every root on every row
    /// refuses. With the enclosed sign each refusal is a bracket inside
    /// the refusal read without it (the piece), and the series of `δ`
    /// changes sign across it; without, the piece alone, which holds it.
    #[test]
    fn an_uncleared_root_refuses_over_its_bracket_or_else_its_piece() {
        use geom_core::lift::Lift;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let turn = core::f64::consts::TAU;
        let near = |x: f64, to: f64| x + ((to - x) / turn).round() * turn;
        let (mut brackets, mut pieces) = (0, 0);
        for (label, carrier, surface) in rows() {
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, surface);
            let degree = match (&carrier, surface) {
                (geom::Curve3::Ellipse(..), Surface::Torus(..)) => 4,
                _ => 2,
            };
            let enclosed = Enclosed::new(&carrier, &face(surface)).unwrap();
            let with = Posed {
                reach: 0.0,
                enclosed: Some(Box::new(move |t: f64| {
                    enclosed.sign(geom_core::lift::Certified.of(t))
                })),
            };
            let without = Posed {
                reach: 0.0,
                enclosed: None,
            };
            let rows = &crate::rows::ELLIPSE_TORUS;
            let read = |posed: &Posed<f64>| {
                walk(&conic, surface, (-1.0, 1.0), (degree, rows), Some(posed), band)
            };
            let (Ok(a), Ok(b)) = (read(&with), read(&without)) else {
                continue;
            };
            assert!(a.roots.is_empty() && b.roots.is_empty(), "{label}: a root placed at reach zero");
            assert_eq!(a.refused.len(), b.refused.len(), "{label}");
            for (&((alo, ahi), _), &((blo, bhi), _)) in a.refused.iter().zip(&b.refused) {
                let (blo, bhi) = (near(blo, alo), near(bhi, ahi));
                assert!(blo <= alo && ahi <= bhi, "{label}: [{alo}, {ahi}] outside [{blo}, {bhi}]");
                if (alo, ahi) == (blo, bhi) {
                    pieces += 1;
                } else {
                    let (sl, sr) = (delta(&d, alo).derivative(0), delta(&d, ahi).derivative(0));
                    assert!(sl * sr < 0.0, "{label}: no crossing across [{alo}, {ahi}]");
                    brackets += 1;
                }
            }
        }
        assert!(brackets > 0, "no refusal read a bracket");
        eprintln!("{brackets} brackets, {pieces} pieces");
    }

}
