//! **The ellipse a plane cuts from a cylinder it meets off square**, up
//! to where along the axis the plane stands ([`TiltedSection`]).
//!
//! Its centre is where the plane meets the axis, `r/|c|` of major
//! semi-axis from its ends at a tilt of cosine `c`, so on a plane nearly
//! along the axis it runs off to infinity while the part in use stays
//! put. So the ellipse is placed by a point of its arc
//! ([`geom::Ellipse::anchored_at`]) and by nothing else: this type is
//! what every mint of such a section holds, and it has no door that
//! takes a centre.

use geom::Curve3;
use geom_core::{Decide, Point3, Real, Size, UnitVec3, Vec3};

use super::{SectionError, section_size, tilted_section_major};

/// **A cylinder's tilted section, not yet placed**: its plane's unit
/// normal `n`, its principal directions and its two sizes. It is placed
/// by a point of its arc: one it is known to pass through
/// ([`Self::through`], [`Self::through_minor`]), or the one level with
/// where the section is read ([`Self::level_with`]).
///
/// With `û` the major direction and `v̂ = n × û` the minor, the point at
/// eccentric anomaly `θ` stands off the axis along
/// `ŵ·cos θ + v̂·sin θ`, `ŵ = sign(c)·v̂ × a` the major direction seen
/// along the axis. So a point's direction off the axis is its anomaly.
#[derive(Clone, Copy, Debug)]
pub struct TiltedSection<T: Real> {
    /// The plane's unit normal.
    n: UnitVec3<T>,
    /// The cylinder's unit axis.
    a: UnitVec3<T>,
    /// `a·n`, the tilt's cosine, off zero.
    c: T,
    /// `û`.
    u: Vec3<T>,
    /// `v̂`.
    v: Vec3<T>,
    /// `ŵ`.
    w: Vec3<T>,
    /// The major semi-axis, `r/|c|`.
    major: Size<T>,
    /// The minor semi-axis, the cylinder's radius witness `r`.
    minor: Size<T>,
}

impl<T: Real> TiltedSection<T> {
    /// The section of the cylinder of radius `r` about the axis `a` by a
    /// plane of normal `n`, decided neither square to the axis nor along
    /// it.
    ///
    /// # Errors
    ///
    /// [`SectionError::Size`] where the major semi-axis is no size.
    pub fn new(n: UnitVec3<T>, a: UnitVec3<T>, r: Size<T>) -> Result<Self, SectionError> {
        Self::at_tilt(n, a, a.get().dot(n.get()), r)
    }

    /// [`Self::new`] at a tilt whose cosine `c = a·n` the caller holds
    /// better than that product reads it: a cosine of `φ` read off two
    /// unit vectors rounds by `u/φ` of itself, and the major semi-axis
    /// with it.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub(crate) fn at_tilt(
        n: UnitVec3<T>,
        a: UnitVec3<T>,
        c: T,
        r: Size<T>,
    ) -> Result<Self, SectionError> {
        let u = tilted_section_major(n.get(), a.get().cross(n.get()));
        let v = n.get().cross(u);
        Ok(Self {
            n,
            a,
            c,
            u,
            v,
            // copysign-mint: owed — the cone section's in-plane direction turned by the sign of c, the
            // normal's axial component; the nominal census not re-asked since it arrived;
            // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
            w: v.cross(a.get()) * c.unit_sign(),
            // `c` is decided off zero and `|c| ≤ 1`, so `r/|c| ≥ r`: a
            // size wherever it is bounded.
            major: section_size(r.get() / c.abs(), "tilted ellipse's major semi-axis")?,
            minor: r,
        })
    }

    /// The major and the minor semi-axis.
    #[must_use]
    pub fn semi_sizes(&self) -> (Size<T>, Size<T>) {
        (self.major, self.minor)
    }

    /// The major semi-axis' unit direction, the tilt's trace in the plane.
    #[must_use]
    pub fn major_dir(&self) -> Vec3<T> {
        self.u
    }

    /// The plane's unit normal, which the ellipse winds about.
    #[must_use]
    pub fn normal(&self) -> Vec3<T> {
        self.n.get()
    }
}

impl<T: Decide> TiltedSection<T> {
    /// **The section held at `at`, a point it passes through** that stands
    /// off the axis along `out`, square to it: `out`'s components along
    /// `ŵ` and `v̂` are the point's anomaly. Its parameter is zero there.
    ///
    /// # Errors
    ///
    /// [`SectionError::Carrier`] where the ellipse has no frame.
    pub fn through(&self, at: Point3<T>, out: UnitVec3<T>) -> Result<Curve3<T>, SectionError> {
        debug_assert!(
            geom_core::RigidMotion::square_to_rounding(self.a, out.get()),
            "a point of the wall stands off its axis square to it"
        );
        let out = out.get();
        self.held_at(at, (out.dot(self.w), out.dot(self.v)))
    }

    /// **The section held at `at`, its minor vertex along `v̂`**: the
    /// anomaly `π/2`, whose pair is exact.
    ///
    /// # Errors
    ///
    /// [`SectionError::Carrier`] where the ellipse has no frame.
    pub(crate) fn through_minor(&self, at: Point3<T>) -> Result<Curve3<T>, SectionError> {
        self.held_at(at, (T::zero(), T::one()))
    }

    /// **The section held at its point on the ruling level with the pivot
    /// `f`**, a point of the axis `height` over the plane, held off its
    /// major vertices; with that point's anomaly as `(cos θ₀, sin θ₀)`.
    ///
    /// Level with `f`, the section's anomaly has
    /// `cos θ = ξ = −height / (r·(ŵ·n))`, read at the pivot's scale:
    /// `ŵ·n` is the tilt's sine, which vanishes only on a plane square to
    /// the axis. `cos θ₀` is
    /// `ξ` held to `±(1 − |c|/2)`, so `sin θ₀ ≥ √(|c|/2)` and no root of a
    /// difference with one widens its enclosure; of the two points,
    /// `sin θ₀ ≥ 0`. Where `ξ` is held the anchor steps along its ruling
    /// to the plane by `r·(ŵ·n)·(ξ − cos θ₀)/c`, which does divide by the
    /// tilt (exactly zero unheld, at most `r/2` where the plane meets the
    /// wall level with the pivot, and as far as the section stands from
    /// it otherwise; at `Interval` it carries `ξ`'s width `1/|c|` times
    /// along the axis,
    /// `work/curve/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md`).
    /// The anchor stands on the wall and the plane to the rounding of
    /// `f`, `r` and `height`, and its pair is its anomaly on the frame
    /// minted from `û` by construction.
    ///
    /// # Errors
    ///
    /// [`SectionError::Carrier`] where the ellipse has no frame.
    pub(crate) fn level_with(
        &self,
        f: Point3<T>,
        height: T,
    ) -> Result<(Curve3<T>, (T, T)), SectionError> {
        let (c, r) = (self.c, self.minor.get());
        let wn = self.w.dot(self.n.get());
        let one = T::one();
        let xi = T::zero() - height / (r * wn);
        let held = one - c.abs() * T::from_f64(0.5);
        // `cos θ₀`: `ξ` itself unheld, the hold's own value held (exact, so
        // an enclosure of `ξ` does not reach it twice); `ξ − cos θ₀` is zero,
        // exactly, where `ξ` is not held.
        // copysign-mint: owed — the held cos θ₀ takes ξ's sign; the nominal census not re-asked since
        // it arrived;
        // work/green/main-red-the-copysign-census-since-sectcones-pair-section-cones-and-ruling.md
        let c0 = (xi.abs() - held).select_le_zero(xi, xi.unit_sign() * held);
        let excess = xi - c0;
        let s0 = ((one - c0) * (one + c0)).max(T::zero()).sqrt();
        let rho = self.w * c0 + self.v * s0;
        let s = r * wn * excess / c;
        let section = self.held_at(f + rho * r + self.a.get() * s, (c0, s0))?;
        Ok((section, (c0, s0)))
    }

    /// The section held at `at`, its anomaly's `(cos, sin)` `phase`.
    fn held_at(&self, at: Point3<T>, phase: (T, T)) -> Result<Curve3<T>, SectionError> {
        Ok(Curve3::ellipse_anchored_at(
            at,
            self.n.get(),
            self.u,
            (self.major, self.minor),
            phase,
        )?)
    }
}
