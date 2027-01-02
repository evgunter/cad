//! **A conic's distance from a torus, a sphere or a wall, round or
//! elliptic**, read at the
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
//! - sphere `(o, r)` and wall `(o, â, r)`: `δ = ρ − r`;
//! - spheroid: the sphere's, of the conic's image ([`geom::ToSphere`]).
//!
//! `δ` is the signed distance from the surface in metres, so a sign, a
//! root's place and a clear margin are read off it directly.
//!
//! # The jet at a point
//!
//! The point and its derivatives are the conic's own reads
//! (`point_at`, `derivative_at`, `second_derivative_at`, the one door a
//! stored conic's point is read through): `q = C(θ) − o`, `q′ = C′(θ)`,
//! `q″ = C″(θ)` and `q‴ = −q′`. `P = X·X` has `P′ = 2X·X′`, `P″ = 2(X′·X′ + X·X″)` and
//! `P‴ = 2(3X′·X″ + X·X‴)`, and `ρ² = P` gives `ρρ′ = X·X′`,
//! `ρρ″ = X′·X′ + X·X″ − ρ′²`, `ρρ‴ = 3X′·X″ + X·X‴ − 3ρ′ρ″`. On a torus
//! `g² = (ρ − R)² + z²` gives `g′`, `g″`, `g‴` the same way from
//! `y = (ρ − R, z)` and its derivatives. Each is a short chain on the
//! point's offset and its derivatives, divided by `ρ` or `g` (the spine,
//! below).
//!
//! # The step on a torus
//!
//! On a torus the walk steps not `δ` but `F = G(G + 4Rρ)` with
//! `G = δ(δ + 2r) = g² − r²`, so `G + 4Rρ = (ρ + R)² + z² − r²` and `F`
//! is the torus's quartic, a trigonometric polynomial along the conic of
//! degree two on a circle and four on an ellipse. Its value is read from
//! `δ`, `G = δ(δ + 2r)`; its jet from `F = A² − 4R²P`,
//! `A = P + z² + R² − r²`, by the product rule on the jets of `P` and
//! `z` (above), with `A` itself read as `G + 2Rρ`: it divides by
//! nothing. Its fourth
//! derivative is bounded everywhere by `Σ k⁴·|Aₖ|` over its harmonics,
//! each amplitude interpolated from sixteen point values of `F` round
//! the turn, exact for a polynomial of degree below eight, the sum read
//! at `f64`: its rounding moves the clear margin at the walk's widest
//! cell by at most 2.79e-2 of the admission floor on every pose measured,
//! an ellipse against a nearly closed ring included
//! (`the_sixteen_value_sum_fits_under_the_admission_floor`).
//! `F` shares
//! `δ`'s sign and zero set, and a piece is read clear in metres through
//! the ceiling `|F|/|δ| = |δ + 2r|·Q ≤ (|δ|_hi + 2r)·Q_hi`, `Q =
//! (ρ + R)² + z² − r²` at its most over the piece (`|δ|` moving at most
//! the conic's top speed per radian, `ρ` at most `σ` and `z` at most
//! `Z`). A sphere's and a wall's walk steps `δ` itself. The cuts' signs
//! and a root's bisection read the surface's residual at the conic's
//! point, which shares `δ`'s sign and zero set and is what the store
//! reads a bisected bracket's ends with again ([`walk`]).
//!
//! # The step on an elliptic wall
//!
//! An elliptic wall's distance has no closed form, and its form along the
//! conic has: with `X = (q·û/a, q·v̂/b)` the offset in the section's unit
//! coordinates, `F = X·X − 1` is a trigonometric polynomial of degree two,
//! zero on the wall alone. The walk steps `F`, whose jet is `P`'s of the
//! round wall in those coordinates and whose fourth derivative is at most
//! `P₄` everywhere, so it has no spine. **A piece is read clear in metres**
//! through a ceiling on `|F|/|δ|`: with `|g|` the slope of `F/2` there and
//! `m` the shorter semi-axis, `|F| ≤ 2|g||δ| + |δ|²/m²`
//! ([`crate::implicit::elliptic_reach`]), so `|δ|` is at least
//! `|F|/(|g| + √(|g|² + |F|/m²))`, each of the two at its most over the
//! piece. The cuts' signs and a root's bisection read the wall's residual,
//! in metres, as they do on every other surface.
//!
//! # A root's admission
//!
//! A root is admitted by the walk alone: a sign change of the stepped
//! function on a piece the subdivision decided monotone, bisected there
//! (`crates/geom-core/README.md` DL5.2: at `f64` a search proves which
//! root a number stands for, not how near it lies). No pose, lever,
//! window or slack is read at the root, and nothing tests the crossing's
//! steepness.
//!
//! # The session box
//!
//! The walk assumes the conic lies in the session box
//! ([`geom_core::tolerance::SESSION_BOX_EXTENT`], DESIGN D4 ¶4): its
//! admission floor is read at the box's scale (`32·u·D`), and inside the
//! box one `f64` step of a root's parameter is under `ε` of arc. The box
//! is checked where geometry enters, in topo (`points_in_session_box`,
//! `validate`), not at these doors, which answer a conic past it too:
//! there a root can stand past `ε`, one ulp of its parameter alone being
//! more than `ε` of arc, and such answers are not held to the settled
//! standard.
//!
//! # The fourth derivative over a cell
//!
//! The rates come from the amplitudes of two simple forms along the conic.
//! `X = e + α cos θ + β sin θ` (`e = ⊥(C₀ − o)`; `α`, `β` the off-axis
//! parts of the conic's semi-diameters at parameter zero and a quarter
//! turn on, its `semi_diameters`), so `P` is a trigonometric polynomial of degree two with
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
//! # Round the whole turn
//!
//! `P` is its mean `P₀ = |e|² + (|α|² + |β|²)/2` to within `A₁ + A₂`, so on a
//! sphere or a wall `ρ` is `√P₀` to within `(A₁ + A₂)/(√P₀ + ρ̲)` for any `ρ̲`
//! that `ρ` is never under: `|√P − √P₀| = |P − P₀|/(√P + √P₀)`.
//! Both ends of `δ` are then read from lengths ([`ConicDistance::round_the_turn`]).
//! They show a conic clear of the surface whole, and one that lies on it whole,
//! where the walk would cut a turn to pieces.
//!
//! `ρ̲` is `√(P₀ − A₁ − A₂)` where that is at least half of `√P₀`, and zero
//! otherwise. Beside a surface far smaller than the conic it is a small length,
//! left of a difference of two large squares whose rounding can be the larger.
//! Both are bounds, and the first gives the true ends where either harmonic is
//! zero, as on a circle about a wall's axis or against a sphere.
//!
//! # The spine
//!
//! The spine is where what the walk reads divides by zero:
//!
//! - **a sphere or a wall** steps `δ`, which is not smooth at the axis or
//!   the centre: a cell whose least `ρ` (above) is not decided positive
//!   has no fourth-derivative bound, and `|δ|` moves at most the conic's
//!   top speed per radian (`δ` is 1-Lipschitz in space), so such a cell
//!   is decided on its value alone;
//! - **a torus** has no spine: it steps `F`, a polynomial in the point,
//!   bounded everywhere by its harmonics, and reads it and its jet
//!   without dividing — `F = G(G + 4Rρ)` from the distance, and its
//!   derivatives from `F = A² − 4R²P` with `A = P + z² + R² − r²`, by the
//!   product rule on the jets of `P = X·X` and `z`, `A` itself read as
//!   `(G + (G + 4Rρ))/2` — so a cell at the axis or the core circle is
//!   read like any other.
//!
//! `δ`'s zero set along the conic is the surface's implicit's, a
//! trigonometric polynomial of degree two (a quadric, or a circle against
//! a torus) or four (an ellipse against a torus): the degree a door
//! hands the walk with it bounds the roots round the turn.

use crate::half_angle::{
    Fourth, Local, LocalJet, PerPiece, ReadPast, SubdivisionFrame, SubdivisionRows, Terms,
    certified_subdivision_past,
};
use crate::roots::RootRefusal;
use geom::Conic;
use geom_core::k_stats::{prove, step};
use geom_core::{Band, Decide, Margin, Point3, Sign, UnitVec3, Vec3};

mod turned;
pub use turned::TurnedRead;
pub(crate) use turned::{Turned, turned};

geom_core::decisions! {
    /// What a conic's distance from a surface is bounded by.
    pub enum ConicDistanceRead {
        /// A cell keeps off the surface's spine: its axis, its centre
        /// or its core circle.
        OffSpine,
    }
}

/// `√(x² + y²)`.
fn hypot<T: geom_core::Real>(x: T, y: T) -> T {
    (x.powi(2) + y.powi(2)).sqrt()
}

/// Whether a cell's least distance from the spine is decided positive
/// (`ConicDistanceRead::OffSpine`), which leaves nothing. It picks which of two
/// bounds the cell is read by: the fourth derivative's, which holds wherever
/// this is shown, or the conic's top speed, which holds on every cell. Each is a
/// bound on the same distance, so either settles the cell truly or cuts it, and
/// the walk answers alike by both
/// (`conic_quadric::distance_rows::either_bound_of_a_cell_answers_truly`).
fn off_spine<T: Decide>(least: T) -> bool {
    !by_speed::forced()
        && step(
            "it picks which of two bounds the cell is read by, and the answer rests on the \
             cell's reading",
            || {
                let read = prove(ConicDistanceRead::OffSpine, Margin::sign_of(least));
                matches!(read, Ok(Sign::Positive))
            },
            |_| true,
        )
}

/// **The row's door to the bound by speed** ([`off_spine`]): every cell of a walk
/// read by it, as if each might reach the spine.
pub(crate) mod by_speed {
    #[cfg(test)]
    std::thread_local! {
        static FORCED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    }

    /// Whether it is forced on this thread: never outside a test.
    #[cfg(not(test))]
    pub(super) const fn forced() -> bool {
        false
    }

    /// Whether it is forced on this thread.
    #[cfg(test)]
    pub(super) fn forced() -> bool {
        FORCED.with(core::cell::Cell::get)
    }

    /// `body` with it forced.
    #[cfg(test)]
    pub(crate) fn forcing<R>(body: impl FnOnce() -> R) -> R {
        FORCED.with(|f| f.set(true));
        let out = body();
        FORCED.with(|f| f.set(false));
        out
    }
}

/// `2/√3`, the third derivative's bound on a length (module docs).
const NORM_THIRD: f64 = 1.154_700_538_379_251_6;

/// The surface a [`ConicDistance`] is read against.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Surface<T: geom_core::Real> {
    /// A sphere: its centre and radius.
    Sphere(Point3<T>, T),
    /// A spheroid, read on the sphere that it maps to, about its centre:
    /// the conic's offset and its derivatives are mapped, at the conic's own
    /// parameter, and `δ` is the image's distance from the sphere. It shares
    /// the zero set and the sign of the point's distance from the spheroid,
    /// and is at most as long, so a clear margin of it is one there.
    Spheroid(geom::ToSphere<T>),
    /// A cylinder's wall: its axis and radius.
    Wall(geom::Line<T>, T),
    /// A torus: its axis (through its centre), major and minor radius.
    Torus(geom::Line<T>, T, T),
    /// An elliptic cylinder's wall: its frame and semi-axes.
    Oval(geom::Frame<T>, geom::SectionAxes<T>),
}

/// **What the walk steps in place of the distance** (module docs): a form
/// that is a polynomial along the conic.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Step<T> {
    /// A torus's quartic, of these major and minor radii.
    Quartic(T, T),
    /// An elliptic wall's form, of this shorter semi-axis.
    Oval(T),
}

impl<T: geom_core::Real> Surface<T> {
    /// The anchor offsets are read from.
    fn anchor(&self) -> Point3<T> {
        match *self {
            Self::Sphere(o, _) => o,
            Self::Spheroid(onto) => onto.centre(),
            Self::Wall(l, _) | Self::Torus(l, _, _) => l.origin,
            Self::Oval(frame, _) => frame.origin(),
        }
    }

    /// **What the walk steps in place of the distance** ([`Step`]): `None`
    /// on a sphere or a round wall, whose walk steps `δ`.
    pub(crate) fn step(&self) -> Option<Step<T>> {
        match *self {
            Self::Torus(_, big, r) => Some(Step::Quartic(big, r)),
            Self::Oval(_, section) => Some(Step::Oval(section.least())),
            Self::Sphere(..) | Self::Spheroid(_) | Self::Wall(..) => None,
        }
    }

    /// A vector as the distance reads it.
    fn mapped(&self, v: Vec3<T>) -> Vec3<T> {
        match self {
            Self::Spheroid(onto) => onto.vector(v),
            Self::Sphere(..) | Self::Wall(..) | Self::Oval(..) | Self::Torus(..) => v,
        }
    }

    /// The part of a vector ([`Self::mapped`]) off the axis: itself on a sphere
    /// and a spheroid, and on an
    /// elliptic wall its section's unit coordinates (module docs, "The step
    /// on an elliptic wall").
    fn off_axis(&self, x: Vec3<T>) -> Vec3<T> {
        match *self {
            Self::Sphere(..) | Self::Spheroid(_) => x,
            Self::Wall(l, _) | Self::Torus(l, _, _) => x - l.dir.get() * x.dot(l.dir.get()),
            Self::Oval(frame, section) => {
                let (s, t) = section.unit_of(&frame, x);
                Vec3::new(s, t, T::zero())
            }
        }
    }

    /// The axis, where the surface has one.
    fn axis(&self) -> Option<UnitVec3<T>> {
        match *self {
            Self::Sphere(..) | Self::Spheroid(_) | Self::Oval(..) => None,
            Self::Wall(l, _) | Self::Torus(l, _, _) => Some(l.dir),
        }
    }
}

/// **A conic's distance from a surface**, its jet at a parameter and its
/// fourth-derivative bound over a cell (module docs).
pub(crate) struct ConicDistance<'a, T: geom_core::Real> {
    conic: &'a dyn Conic<T>,
    surface: Surface<T>,
    /// `P`'s mean round the turn.
    mean: T,
    /// `P`'s first and second harmonics' amplitudes.
    a1: T,
    a2: T,
    /// `z`'s amplitude (zero off a torus).
    z1: T,
    /// A bound on `|X⁽ᵏ⁾|`, `k ≥ 1`: the speed of the point's part off
    /// the axis.
    sigma: T,
}

impl<'a, T: Decide> ConicDistance<'a, T> {
    /// `conic`'s distance from `surface`, with its amplitudes.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "the centre's offset from the surface's anchor, which the harmonics are stated about: no point of the conic gives it better"
    )]
    pub(crate) fn new(conic: &'a dyn Conic<T>, surface: Surface<T>) -> Self {
        let perp = |x: Vec3<T>| surface.off_axis(surface.mapped(x));
        // The conjugate semi-diameters at the parameter's zero and a quarter
        // turn on: the conic is `C₀ + cos θ·first + sin θ·second`.
        let (big_a, big_b) = conic.semi_diameters();
        // The centre's offset. A conic held on its arc derives its centre, and
        // that rounds at the semi-axes' own scale, as the point at `θ = 0` less
        // `first` does. Where the centre is stored, that point's two roundings
        // at the coordinates' scale would be more than an enclosure can spare.
        let e = perp(conic.center() - surface.anchor());
        let (alpha, beta) = (perp(big_a), perp(big_b));
        // Whole, as against a sphere, they are square to each other and as
        // long as the semi-axes, which the conic stores.
        let (na, nb, lean) = if let Surface::Sphere(..) = surface {
            let (a, b) = conic.semi_axes();
            (a.abs(), b.abs(), T::zero())
        } else {
            (alpha.norm(), beta.norm(), alpha.dot(beta))
        };
        let half = T::from_f64(0.5);
        let a1 = T::from_f64(2.0) * hypot(e.dot(alpha), e.dot(beta));
        let a2 = hypot((na - nb) * (na + nb) * half, lean);
        // `X′`'s and `X″`'s top length: the larger eigenvalue of the Gram
        // matrix of `α` and `β`, `(|α|² + |β|²)/2 + A₂`.
        let mean_square = (na.powi(2) + nb.powi(2)) * half;
        let sigma = (mean_square + a2).sqrt();
        let z1 = match surface {
            Surface::Torus(l, _, _) => hypot(big_a.dot(l.dir.get()), big_b.dot(l.dir.get())),
            _ => T::zero(),
        };
        Self {
            conic,
            surface,
            mean: e.norm_squared() + mean_square,
            a1,
            a2,
            z1,
            sigma,
        }
    }

    /// **The least and the greatest that `δ` can be round the turn**, on a
    /// sphere or a round wall (module docs, "Round the whole turn").
    pub(crate) fn round_the_turn(&self) -> Option<(T, T)> {
        let (Surface::Sphere(_, r) | Surface::Wall(_, r)) = self.surface else {
            return None;
        };
        let swing = self.a1 + self.a2;
        let middle = self.mean.sqrt();
        // The least `P`, where the difference keeps its digits.
        let low = self.mean - swing;
        let lost = self.mean * T::from_f64(0.25) - low;
        let least = lost.select_le_zero(low.max(T::zero()).sqrt(), T::zero());
        let spread = swing / (middle + least);
        Some((middle - spread - r, middle + spread - r))
    }

    /// The point's offset from the anchor and its first two derivatives
    /// at `theta`: the conic's own readings (module docs, "The jet at a
    /// point").
    fn offset(&self, theta: T) -> (Vec3<T>, Vec3<T>, Vec3<T>) {
        (
            self.surface
                .mapped(self.conic.point_at(theta) - self.surface.anchor()),
            self.surface.mapped(self.conic.derivative_at(theta)),
            self.surface.mapped(self.conic.second_derivative_at(theta)),
        )
    }

    /// A bound on `|δ′|` everywhere: the conic's top speed.
    #[must_use]
    pub(crate) fn slope_hi(&self) -> T {
        self.conic.speed_hi()
    }

    /// The point's offset split off the axis: `(X, z)`.
    fn split(&self, q: Vec3<T>) -> (Vec3<T>, T) {
        self.surface
            .axis()
            .map_or((self.surface.off_axis(q), T::zero()), |a| {
                let z = q.dot(a.get());
                (q - a.get() * z, z)
            })
    }

    /// `δ` at `theta`.
    #[must_use]
    pub(crate) fn value(&self, theta: T) -> T {
        let (x, z) = self.split(self.offset(theta).0);
        self.delta_of(x.norm(), z)
    }

    /// `δ` at a distance `rho` from the axis (from the centre, on a
    /// sphere) and a height `z` along it: the one spelling of the
    /// distance (module docs, "The function"). On an elliptic wall it is a
    /// distance in the section's unit coordinates, which no reading in
    /// metres takes.
    fn delta_of(&self, rho: T, z: T) -> T {
        match self.surface {
            Surface::Sphere(_, r) | Surface::Wall(_, r) => rho - r,
            Surface::Spheroid(onto) => rho - onto.radius(),
            Surface::Torus(_, big, r) => hypot(rho - big, z) - r,
            Surface::Oval(..) => rho - T::one(),
        }
    }

    /// `δ`, `δ′`, `δ″` and `δ‴` at `theta` (module docs, "The jet at a
    /// point"). Off the spine only: at the axis or the core circle the
    /// derivatives divide by zero. Production reads it on a sphere or a
    /// wall; its torus arm is the subject of
    /// `the_fourth_bound_holds_against_the_series_on_every_kind`, which
    /// checks [`Self::fourth`]'s torus arm against it.
    #[must_use]
    pub(crate) fn jet(&self, theta: T) -> [T; 4] {
        let three = T::from_f64(3.0);
        let (rho, z) = self.rho_z(theta);
        let d0 = self.delta_of(rho[0], z[0]);
        match self.surface {
            Surface::Sphere(..) | Surface::Spheroid(_) | Surface::Wall(..) | Surface::Oval(..) => {
                [d0, rho[1], rho[2], rho[3]]
            }
            Surface::Torus(_, big, r) => {
                let (y, g) = (rho[0] - big, d0 + r);
                let g1 = (y * rho[1] + z[0] * z[1]) / g;
                let g2 =
                    (rho[1].powi(2) + z[1].powi(2) + y * rho[2] + z[0] * z[2] - g1.powi(2)) / g;
                let g3 = (three * (rho[1] * rho[2] + z[1] * z[2]) + y * rho[3] + z[0] * z[3]
                    - three * g1 * g2)
                    / g;
                [d0, g1, g2, g3]
            }
        }
    }

    /// `ρ`'s jet and `z`'s at `theta`: the point's distance from the axis
    /// (from the centre, on a sphere) and its height along it. `ρ`'s
    /// derivatives divide by `ρ`.
    fn rho_z(&self, theta: T) -> ([T; 4], [T; 4]) {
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
        ([rho, rho1, rho2, rho3], [z0, z1, z2, z3])
    }

    /// **A bound on `|δ⁗|` over the cell `[m − w, m + w]`**, or `None`
    /// where the cell may reach the spine and is decided on its value
    /// alone (module docs, "The fourth derivative over a cell").
    #[must_use]
    pub(crate) fn fourth(&self, m: T, w: T) -> Option<T> {
        let positive = off_spine;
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

    /// **The torus's step `F = G(G + 4Rρ)`, `G = δ(δ + 2r)`, and its
    /// jet** at `theta` (module docs, "The step on a torus"): `F` from the
    /// distance ([`Self::step_factors`]), its derivatives from
    /// `F = (P + z² + R² − r²)² − 4R²P` by the product rule on the jets of
    /// `P = X·X` and `z`, which divide by nothing. An elliptic wall's is
    /// `P − 1` (module docs, "The step on an elliptic wall"), and a sphere's
    /// or a round wall's, which nothing steps, zero. The torus's is
    /// not `geom_core::canonical_form`'s form: the value is the product of
    /// two factors read off the distance, which does not cancel near the
    /// tube as the expanded form does.
    #[must_use]
    pub(crate) fn step_jet(&self, theta: T) -> [T; 4] {
        let (two, three) = (T::from_f64(2.0), T::from_f64(3.0));
        // The jet of `u·v` from theirs (Leibniz, to the third order).
        let product = |u: [T; 4], v: [T; 4]| {
            [
                u[0] * v[0],
                u[1] * v[0] + u[0] * v[1],
                u[2] * v[0] + two * u[1] * v[1] + u[0] * v[2],
                u[3] * v[0] + three * (u[2] * v[1] + u[1] * v[2]) + u[0] * v[3],
            ]
        };
        let (q0, q1, q2) = self.offset(theta);
        let (x0, z0) = self.split(q0);
        let (x1, z1) = self.split(q1);
        let (x2, z2) = self.split(q2);
        let (x3, z3) = (x1 * (T::zero() - T::one()), T::zero() - z1);
        let dot_jet = |a: [Vec3<T>; 4]| {
            [
                a[0].dot(a[0]),
                two * a[0].dot(a[1]),
                two * (a[1].dot(a[1]) + a[0].dot(a[2])),
                two * (three * a[1].dot(a[2]) + a[0].dot(a[3])),
            ]
        };
        let p = dot_jet([x0, x1, x2, x3]);
        let big = match self.surface {
            Surface::Torus(_, big, _) => big,
            Surface::Oval(..) => return [p[0] - T::one(), p[1], p[2], p[3]],
            Surface::Sphere(..) | Surface::Spheroid(_) | Surface::Wall(..) => {
                return [T::zero(); 4];
            }
        };
        let zz = product([z0, z1, z2, z3], [z0, z1, z2, z3]);
        // `A = P + z² + R² − r²`; the constant drops from `A`'s derivatives,
        // and `A`'s value is read through `F`'s own, below.
        let a: [T; 4] = core::array::from_fn(|k| p[k] + zz[k]);
        let (g0, h0) = self.step_factors(x0.norm(), z0);
        let a0 = (g0 + h0) * T::from_f64(0.5);
        let aa = product([a0, a[1], a[2], a[3]], [a0, a[1], a[2], a[3]]);
        let four_rr = T::from_f64(4.0) * big.powi(2);
        [
            g0 * h0,
            aa[1] - four_rr * p[1],
            aa[2] - four_rr * p[2],
            aa[3] - four_rr * p[3],
        ]
    }

    /// `F`'s two factors at a distance `rho` from the axis and a height
    /// `z`: `G = δ(δ + 2r)` and `G + 4Rρ`, from the one spelling of the
    /// distance ([`Self::delta_of`]); zero off a torus.
    fn step_factors(&self, rho: T, z: T) -> (T, T) {
        let Surface::Torus(_, big, r) = self.surface else {
            return (T::zero(), T::zero());
        };
        let d = self.delta_of(rho, z);
        let g = d * (d + T::from_f64(2.0) * r);
        (g, g + T::from_f64(4.0) * big * rho)
    }

    /// `F` at `theta`, read at the point ([`Self::step_factors`]): the
    /// one spelling of the step's value, which `step_jet(θ)[0]` is too.
    fn step_value(&self, theta: T) -> T {
        let (x, z) = self.split(self.offset(theta).0);
        let (g, h) = self.step_factors(x.norm(), z);
        g * h
    }

    /// **`F`'s harmonics' amplitudes `|A₁|..|A_degree|`**, each
    /// interpolated from `F` at `4·MAX_DEGREE` (sixteen) angles round the
    /// turn, exact for a trigonometric polynomial of degree below
    /// `2·MAX_DEGREE`, twice the most a door hands the walk (module docs,
    /// "The step on a torus").
    fn step_amplitudes(&self, degree: u8) -> Vec<T> {
        let n = 4 * crate::half_angle::MAX_DEGREE as u32;
        let values: Vec<(T, T)> = (0..n)
            .map(|j| {
                let theta = T::tau() * T::integer(j) / T::integer(n);
                (theta, self.step_value(theta))
            })
            .collect();
        let scale = T::from_f64(2.0) / T::integer(n);
        (1..=u32::from(degree))
            .map(|k| {
                let (c, s) = values
                    .iter()
                    .fold((T::zero(), T::zero()), |(c, s), &(theta, f)| {
                        let (sin, cos) = (T::integer(k) * theta).sin_cos();
                        (c + f * cos, s + f * sin)
                    });
                hypot(c * scale, s * scale)
            })
            .collect()
    }

    /// **A bound on `|F⁗|` everywhere**, `Σ k⁴·|Aₖ|` over `F`'s harmonics
    /// up to `degree`: `P`'s two on an elliptic wall, and on a torus
    /// [`Self::step_amplitudes`].
    #[must_use]
    pub(crate) fn step_fourth(&self, degree: u8) -> T {
        if let Surface::Oval(..) = self.surface {
            return self.a1 + T::integer(16) * self.a2;
        }
        self.step_amplitudes(degree)
            .into_iter()
            .zip(1u32..)
            .fold(T::zero(), |acc, (amplitude, k)| {
                acc + T::integer(k.pow(4)) * amplitude
            })
    }

    /// **A ceiling on `|F| / |δ|` over the cell `[m − w, m + w]`** of the
    /// form `step` steps ([`Surface::step`]).
    #[must_use]
    pub(crate) fn step_per_metre(&self, step: Step<T>, m: T, w: T) -> T {
        match step {
            Step::Quartic(big, r) => self.quartic_per_metre((big, r), m, w),
            Step::Oval(least) => self.oval_per_metre(least, m, w),
        }
    }

    /// The elliptic wall's ceiling, `|g| + √(|g|² + |F|/m²)` (module docs,
    /// "The step on an elliptic wall"), `least` the shorter semi-axis `m`.
    /// `|g|` is the length of `X` over the semi-axes, so it moves by at most
    /// `σ/m` a radian and `F` by `P₁`.
    fn oval_per_metre(&self, least: T, m: T, w: T) -> T {
        let Surface::Oval(_, section) = self.surface else {
            return T::zero();
        };
        let (x, _) = self.split(self.offset(m).0);
        let slope = hypot(x.x / section.semi_u(), x.y / section.semi_v()) + self.sigma / least * w;
        let two = T::from_f64(2.0);
        let form = (x.norm_squared() - T::one()).abs() + (self.a1 + two * self.a2) * w;
        slope + (slope.powi(2) + form / least.powi(2)).sqrt()
    }

    /// The torus's ceiling, `|δ + 2r|·Q` with `Q = (ρ + R)² + z² − r²` each
    /// at its most there (module docs, "The step on a torus"), of major and
    /// minor radius `(big, r)`.
    fn quartic_per_metre(&self, (big, r): (T, T), m: T, w: T) -> T {
        let (x, z) = self.split(self.offset(m).0);
        let rho_hi = x.norm() + self.sigma * w;
        let z_hi = z.abs() + self.z1 * w;
        let d_hi = self.value(m).abs() + self.conic.speed_hi() * w;
        let two = T::from_f64(2.0);
        (d_hi + two * r) * ((rho_hi + big).powi(2) + z_hi.powi(2) - r.powi(2))
    }
}

impl<T: geom_core::Real> Surface<T> {
    /// **The distance's surface of a face's**: a sphere's centre and
    /// radius, a cylinder's axis and radius, a torus's axis and radii, an
    /// elliptic cylinder's frame and semi-axes;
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
            geom::Surface::Spheroid { frame, radii } => {
                Some(Self::Spheroid(geom::ToSphere::of(frame, radii)))
            }
            geom::Surface::Cylinder { frame, radius, .. } => {
                Some(Self::Wall(line(&frame), radius.get()))
            }
            geom::Surface::EllipticCylinder { frame, section } => Some(Self::Oval(frame, section)),
            geom::Surface::Torus { frame, ring, .. } => Some(Self::Torus(
                line(&frame),
                ring.major_radius(),
                ring.minor_radius(),
            )),
            _ => None,
        }
    }
}

/// **The certified subdivision on a conic's distance from `surface`**
/// over the whole turn, read past what it refuses
/// ([`crate::half_angle::certified_subdivision_past`]): on a torus the
/// step `F` (module docs, "The step on a torus"), its fourth derivative
/// bounded everywhere by its harmonics and its ceiling per metre per
/// piece, and on an elliptic wall its own `F` alike; on a sphere or a round
/// wall `δ` itself, its fourth derivative
/// bounded per piece; its zero set of `degree`, under `rows`. The cuts'
/// signs and a root's bisection read `residual`, the surface's residual
/// at the conic's point (`crate::implicit_residual`), which shares `δ`'s
/// sign and zero set: the store reads a bisected bracket's two ends again
/// with that residual, so the walk bisects on it. A root is admitted on
/// its monotone piece alone (module docs, "A root's admission"): no slack
/// meter, no test of its steepness.
///
/// # Errors
///
/// What [`crate::half_angle::certified_subdivision_past`] refuses for
/// the turn as a whole.
pub(crate) fn walk<N: geom_core::decision::Names, T: Decide>(
    conic: &dyn Conic<T>,
    surface: Surface<T>,
    residual: &dyn Fn(T) -> T,
    (t0, t1): (T, T),
    (degree, rows): (u8, &SubdivisionRows<N>),
    band: Band,
) -> Result<ReadPast<T>, RootRefusal> {
    let distance = ConicDistance::new(conic, surface);
    // The jets as read: the walk claims nothing about their rounding
    // (module docs, "A root's admission").
    let jet = |theta: T| distance.jet(theta);
    let over = |m: T, w: T| distance.fourth(m, w);
    let step_jet = |theta: T| distance.step_jet(theta);
    let step = surface.step();
    let per_metre = |m: T, w: T| step.map_or(T::one(), |step| distance.step_per_metre(step, m, w));
    // `F` and its jet divide by nothing (module docs, "The spine"): its
    // bound holds everywhere.
    let local = match step {
        Some(_) => Local {
            at: LocalJet::Read(&step_jet),
            fourth: Fourth::Everywhere {
                bound: distance.step_fourth(degree),
                per_metre: Some(&per_metre),
            },
            degree,
        },
        None => Local {
            at: LocalJet::Read(&jet),
            fourth: Fourth::PerPiece(PerPiece {
                over: &over,
                slope_hi: distance.slope_hi(),
            }),
            degree,
        },
    };
    certified_subdivision_past(
        Terms::Local(local),
        &residual,
        &SubdivisionFrame {
            t0,
            t1,
            speed_hi: conic.speed_hi(),
            f_per_metre: T::one(),
            f_per_metre_hi: T::one(),
            residual_reach: None,
        },
        rows,
        None,
        band,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    //! The distance, its jet and its fourth-derivative bound against a
    //! double-double Taylor series of the same function along the conic.

    use super::*;
    use crate::curve_face::conic_oracle::exact::root;
    use geom_core::Vec3;
    use geom_core::exact::Dd;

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
            Self(core::array::from_fn(|k| self.0[k] + o.0[k]))
        }
        fn sub(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| self.0[k] - o.0[k]))
        }
        fn mul(self, o: Self) -> Self {
            Self(core::array::from_fn(|k| {
                (0..=k).fold(Dd::of(0.0), |acc, j| acc + self.0[j] * o.0[k - j])
            }))
        }
        fn sqrt(self) -> Self {
            let mut s = [Dd::of(0.0); 5];
            s[0] = root(self.0[0]);
            let two_s0 = s[0] + s[0];
            for k in 1..5 {
                let cross = (1..k).fold(Dd::of(0.0), |acc, j| acc + s[j] * s[k - j]);
                s[k] = (self.0[k] - cross) / two_s0;
            }
            Self(s)
        }
        /// The `k`-th derivative at `t = 0`.
        fn derivative(self, k: usize) -> f64 {
            let fact = [1.0, 1.0, 2.0, 6.0, 24.0][k];
            self.0[k].hi() * fact
        }
    }

    type V = [S; 3];

    fn dot(a: V, b: V) -> S {
        a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
    }

    /// The conic's offset from `o` along `θ₀ + t`, as series.
    fn offset(conic: &dyn Conic<f64>, o: Point3<f64>, theta: f64) -> V {
        let (a, b) = conic.semi_diameters();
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
        let q = match d.surface {
            Surface::Spheroid(onto) => {
                let rows = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()]
                    .map(|e| onto.vector(e).to_array().map(S::c));
                core::array::from_fn(|i| dot(q, [rows[0][i], rows[1][i], rows[2][i]]))
            }
            _ => q,
        };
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
            Surface::Spheroid(onto) => rho.sub(S::c(onto.radius())),
            Surface::Torus(_, big, r) => {
                let y = rho.sub(S::c(big));
                y.mul(y).add(z.mul(z)).sqrt().sub(S::c(r))
            }
            Surface::Oval(..) => panic!(
                "an elliptic wall has no closed distance; its step's rows are the conic's own"
            ),
        }
    }

    fn circle(c: [f64; 3], n: [f64; 3], radius: f64) -> geom::Curve3<f64> {
        let n = Vec3::from_array(n);
        let frame = geom::Frame::new(Point3::from_array(c), n, n.orthonormal_basis().0);
        geom::Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(radius)))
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

    /// The spheroid of these radii about the rows' centre.
    fn spheroid(a: f64, c: f64) -> Surface<f64> {
        Surface::Spheroid(geom::ToSphere::of(
            geom::Frame::new(Point3::new(0.1, -0.2, 0.3), Vec3::unit_z(), Vec3::unit_x()),
            geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
        ))
    }

    /// The carriers of every kind against tori about `(0.1, −0.2, 0.3)`
    /// (`R = 1` with `r = 0.25` and `0.9`, and the thin `R = 100`,
    /// `r = 0.01`), a unit sphere, walls and spheroids there.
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
            (
                "an ellipse across a long spheroid",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.3, -0.2, 1.0),
                    [0.3, 0.2, 1.0],
                    [1.0, 1.0, 0.0],
                    1.2,
                    0.5,
                ),
                spheroid(1.0, 2.5),
            ),
            (
                "an ellipse across a flat spheroid",
                crate::curve_face::conic_oracle::ellipse(
                    at(0.4, 0.1, 0.1),
                    [1.0, 0.2, 0.1],
                    [0.0, 1.0, 0.0],
                    2.0,
                    0.8,
                ),
                spheroid(1.5, 0.3),
            ),
            (
                "a circle through a thin spheroid",
                circle(at(0.0, 0.0, 0.4), [0.7, 0.0, 1.0], 0.1),
                spheroid(0.02, 1.0),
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

    /// **The sixteen-value sum at `f64` fits under the admission floor**
    /// (module docs, "The step on a torus"): on the poses where it reads
    /// worst over every battery measured, the `f64` sum `step_fourth`
    /// against the true one (`exact::Truth::step_fourth`). The poses: the
    /// nearly closed rings with an ellipse of small high harmonics, a
    /// Villarceau circle a micrometre inside a thin torus, and three that a
    /// review's 672 poses found worst in this row's own measure (a nearly
    /// round ellipse of semi-axes 100 m grazing the outer equator of
    /// R 1 / r 0.25 and of R 0.05 / r 0.01, and an arc-held ellipse
    /// against R 0.05 / r 0.01 at (800, −600, 450)). Each reads within a
    /// thousandth of the true sum, and the shift that error makes in the
    /// clear margin at the first cut's pieces (half-width `π/16`, the
    /// widest the walk reads; the remainder `ΔM₄·w⁴/24` over the least
    /// ceiling `|F|/|δ|` there) is under a tenth of the admission floor
    /// `32·u·D`. The worst measured is 2.79e-2 of it, the arc-held
    /// ellipse. On the batteries no clear, monotone or bisection verdict
    /// changes with the true sum in its place.
    #[test]
    fn the_sixteen_value_sum_fits_under_the_admission_floor() {
        use crate::curve_face::conic_oracle::exact::truth;
        let geom_torus = |o: [f64; 3], big: f64, r: f64| geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::from_array(o),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        };
        let villarceau = |o: [f64; 3], big: f64, r: f64, radius: f64| {
            let th = (r / big).asin();
            circle([o[0], o[1] + r, o[2]], [th.sin(), 0.0, th.cos()], radius)
        };
        let wind_ellipse = |big: f64, r: f64, eta: f64| {
            crate::curve_face::conic_oracle::ellipse(
                [big, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 0.0, 0.0],
                r * (1.0 + eta),
                r,
            )
        };
        let far = [-150.0, 80.0, 40.0];
        let graze = |big: f64, r: f64| {
            crate::curve_face::conic_oracle::ellipse(
                [big + r + 100.0 - 1e-6, 0.0, 0.0],
                [0.0, 1.0, 0.02],
                [1.0, 0.0, 0.0],
                100.0,
                100.0 * (1.0 + 1e-9),
            )
        };
        let bits = |b: [u64; 3]| {
            Point3::new(
                f64::from_bits(b[0]),
                f64::from_bits(b[1]),
                f64::from_bits(b[2]),
            )
        };
        let anchored = geom::Curve3::ellipse_anchored(
            bits([
                4_650_248_345_147_604_426,
                13_871_860_199_470_809_102,
                4_646_624_175_109_705_642,
            ]),
            bits([
                4_581_536_298_489_673_955,
                13_821_876_371_343_468_768,
                13_830_222_341_553_510_117,
            ]) - Point3::origin(),
            bits([
                4_606_815_435_570_152_021,
                13_821_840_352_845_979_393,
                4_591_472_567_092_575_740,
            ]) - Point3::origin(),
            (
                geom_core::Size::fixture(f64::from_bits(4_609_215_563_938_931_619)),
                geom_core::Size::fixture(f64::from_bits(4_597_514_404_550_459_300)),
            ),
        )
        .unwrap();
        let poses = [
            (
                "a nearly round ellipse grazing R 1 / r 0.25 from outside",
                graze(1.0, 0.25),
                geom_torus([0.0; 3], 1.0, 0.25),
                4,
            ),
            (
                "a nearly round ellipse grazing R 0.05 / r 0.01 from outside",
                graze(0.05, 0.01),
                geom_torus([0.0; 3], 0.05, 0.01),
                4,
            ),
            (
                "an arc-held ellipse against R 0.05 / r 0.01 at (800, -600, 450)",
                anchored,
                geom_torus([800.0, -600.0, 450.0], 0.05, 0.01),
                4,
            ),
            (
                "a Villarceau circle a micrometre inside a thin torus",
                villarceau([0.0; 3], 100.0, 0.01, 100.0),
                geom_torus([0.0; 3], 100.0, 0.010_001),
                2,
            ),
            (
                "a Villarceau circle of a nearly closed ring, far out",
                villarceau(far, 100.0, 99.9, 100.0 - 1e-7),
                geom_torus(far, 100.0, 99.9),
                2,
            ),
            (
                "a nearly round ellipse winding the ring R 10 / r 9.9999",
                wind_ellipse(10.0, 9.9999 - 1e-6, 1e-6),
                geom_torus([0.0; 3], 10.0, 9.9999),
                4,
            ),
            (
                "a nearly round ellipse winding the ring R 100 / r 99.9",
                wind_ellipse(100.0, 99.9 - 1e-5, 1e-6),
                geom_torus([0.0; 3], 100.0, 99.9),
                4,
            ),
        ];
        let u = f64::EPSILON / 2.0;
        let floor = 32.0 * u * 2.0 * 3f64.sqrt() * 1000.0;
        let w = core::f64::consts::PI / f64::from(crate::half_angle::SUBDIVISION_START);
        for (label, carrier, surface, degree) in poses {
            let conic = carrier.conic().unwrap();
            let d = ConicDistance::new(&conic, Surface::of(&surface).unwrap());
            let read = d.step_fourth(degree);
            let exact = truth(&carrier, &surface).step_fourth(degree);
            let error = (read - exact).abs();
            assert!(
                error <= 1e-3 * exact,
                "{label}: the f64 sum {read:e} against the true {exact:e}"
            );
            let step = d.surface.step().unwrap();
            let ceiling = (0..16)
                .map(|j| d.step_per_metre(step, w * f64::from(2 * j + 1), w))
                .fold(f64::INFINITY, f64::min);
            let shift = error * w.powi(4) / 24.0 / ceiling;
            assert!(
                shift <= 1e-1 * floor,
                "{label}: the clear margin moves {shift:e} m, {} of the floor",
                shift / floor
            );
        }
    }
}
