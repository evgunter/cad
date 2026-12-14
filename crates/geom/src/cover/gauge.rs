//! **A bound from below on the distance to an ellipse** ([`EllipseGauge`]),
//! and the semi-axes of the ellipse two vectors span ([`semi_axes`]).

use geom_core::{Point3, Real, Vec3};

use super::gram_top;

/// **The semi-axes of the ellipse `cos t·x + sin t·y`**, greatest first:
/// the longest and shortest `|cos t·x + sin t·y|`, the roots of the two
/// eigenvalues of the Gram matrix of `x` and `y`. The greatest is
/// [`gram_top`]'s; the least is `|x × y|` over it, since the
/// eigenvalues' product is the Gram determinant, `|x × y|²` (Lagrange's
/// identity). Zero vectors read `(0, 0)`.
///
/// At `f64` the least carries ulps of `|x|·|y|/|x × y|`, the pair's
/// condition: `1` for a perpendicular pair however thin its ellipse, and
/// large only as the pair nears parallel (`10⁹` at a shear of 3 and a
/// least semi-axis `10⁻⁹` of the greatest reads it `2·10⁻⁷` over). The
/// mean less the discriminant's root cancels on a thin ellipse at any
/// angle (`+2.4·10⁻³` relative at `b/a` `10⁻⁷` on a perpendicular pair,
/// zero at `10⁻⁹`); the determinant read off the Gram matrix
/// (`xx·yy − xy²`) is exact to an ulp on a perpendicular pair, where `xy`
/// is zero, and carries the condition's square on a sheared one (`×59`
/// at the pair above). Every caller in this crate hands a perpendicular
/// pair by construction: a frame's `u_ref` and `v_ref = axis × u_ref`
/// scaled (an arc's semi-axis vectors, an ellipse's), or projected off
/// the frame's own axis (`OffAxis`).
pub(crate) fn semi_axes<T: Real>(x: Vec3<T>, y: Vec3<T>) -> (T, T) {
    let top = gram_top(x.norm_squared(), y.norm_squared(), x.dot(y));
    let low = x.cross(y).norm() / top.max(T::from_f64(f64::MIN_POSITIVE));
    (top, low)
}

/// **A bound from below on the distance to the ellipse
/// `c + A·cos t + B·sin t`**, read through the ellipse's gauge. A point
/// `p` at height `h` off the ellipse's plane, whose foot is
/// `c + s·A + t·B`, has gauge `g = √(s² + t²)`, a norm of the foot's
/// offset that is 1 exactly on the ellipse. With `σ` the least semi-axis
/// ([`semi_axes`]), `g(v) ≤ |v|/σ` for every offset `v` in the plane, so
/// for every point `q` of the ellipse `|1 − g(p)| = |g(q − c) − g(foot − c)|
/// ≤ g(q − foot) ≤ |q − foot|/σ`, and `|p − q|² = h² + |q − foot|²`: the
/// distance from `p` to the ellipse, and so to any arc of it, is at least
/// `√(h² + σ²·(1 − g)²)`. On a circle it is the exact `√(h² + (ρ − r)²)`.
///
/// It is within a factor `σ/σ_max` of the distance everywhere: the
/// ellipse's point `c + (foot − c)/g` stands `|1 − g|·|foot − c|/g ≤
/// σ_max·|1 − g|` from the foot.
///
/// The gauge is read from a point `x`, the centre ([`Self::new`]) or a
/// point of the ellipse ([`Self::through`]): `p − x` gives the foot's
/// offsets `(δs, δt)` from `x`'s coordinates `(s₀, t₀)`, and `1 − g` is
/// `−(k + 2·(s₀·δs + t₀·δt) + δs² + δt²)/(1 + g)` with `k = s₀² + t₀² − 1`,
/// which each constructor holds exactly: `−1` at the centre, `0` on the
/// ellipse. Each reading is at the scale of `p`'s offset from `x`: from
/// a point of the ellipse no term cancels beside it, however far the
/// centre lies, and the ellipse the reading is about passes through `x`
/// exactly.
///
/// At `f64` the reading is computed as if exact, to ulps of `|p − x|`
/// times `A` and `B`'s condition ([`semi_axes`]). At a box scalar every
/// step is enclosed, so the low end is a bound from below for every
/// point, `A`, `B` and `x` in the boxes. Where `A` and `B` are not
/// decided independent (a degenerate ellipse, a segment or a point) it
/// reads zero, which bounds every distance; at a box scalar whose
/// determinant is undecided that zero is hulled with the reading, so its
/// low end is zero. The reading is capped by a distance from above (to
/// `x` from a point of the ellipse, `|p − c| + |A| + |B|` from the
/// centre): a lesser bound from below, which keeps an undecided
/// reading's high end finite where the division would not. Where `|A|·|B|`
/// overflows (past `~10¹⁵⁴`) the determinant is infinite and the reading
/// not a number, as the cover's other Gram readings of such data are.
#[derive(Clone, Copy, Debug)]
pub struct EllipseGauge<T: Real> {
    at: Point3<T>,
    /// `(s₀, t₀)`, the point `at` in the `[A B]` basis about the centre,
    /// and `k = s₀² + t₀² − 1`, held exactly.
    phase: (T, T),
    k: T,
    /// How far past `|p − at|` the ellipse can lie: `|A| + |B|` from the
    /// centre, zero from a point of it.
    reach: T,
    a: Vec3<T>,
    b: Vec3<T>,
    /// `A × B`, and its squared length, the Gram determinant.
    normal: Vec3<T>,
    det: T,
    /// The least semi-axis `σ`.
    sigma: T,
}

impl<T: Real> EllipseGauge<T> {
    /// The gauge of `c + A·cos t + B·sin t`, read from its centre.
    pub(crate) fn new(centre: Point3<T>, a: Vec3<T>, b: Vec3<T>) -> Self {
        let reach = a.norm() + b.norm();
        Self::read_from(centre, (T::zero(), T::zero()), -T::one(), reach, a, b)
    }

    /// The gauge of the ellipse `x + A·(cos t − cos θ) + B·(sin t − sin θ)`,
    /// read from its point `x` at `θ`.
    pub(crate) fn through(x: Point3<T>, theta: T, a: Vec3<T>, b: Vec3<T>) -> Self {
        let (sin, cos) = theta.sin_cos();
        Self::read_from(x, (cos, sin), T::zero(), T::zero(), a, b)
    }

    fn read_from(at: Point3<T>, phase: (T, T), k: T, reach: T, a: Vec3<T>, b: Vec3<T>) -> Self {
        let normal = a.cross(b);
        Self {
            at,
            phase,
            k,
            reach,
            a,
            b,
            normal,
            det: normal.norm_squared(),
            sigma: semi_axes(a, b).1,
        }
    }

    /// The least semi-axis `σ` (`geom_brep::NearRun`'s ellipse piece reads it).
    #[must_use]
    pub fn sigma(&self) -> T {
        self.sigma
    }

    /// **How far `p` stands from the ellipse, from below**,
    /// `√(h² + σ²·(1 − g)²)`. At a box scalar `p` may be a box, and the
    /// reading is below the distance of every point in it: `|1 − g|` is
    /// enclosed, so its low end is zero where the box straddles the
    /// ellipse.
    ///
    /// The foot's offsets `(δs, δt)` from the point read from are
    /// Cramer's rule on the plane, `δs = (w × B)·n / |n|²` and
    /// `δt = (A × w)·n / |n|²`, its height `w·n / |n|`, with `w = p − x`
    /// and `n = A × B`.
    #[must_use]
    pub fn distance_below(&self, p: Point3<T>) -> T {
        // A determinant not decided positive reads zero. The other arm
        // divides by a stand-in kept positive, so at a box scalar the
        // hull of the two keeps its decoration.
        let det = self.det;
        let (w, (ds, dt, h)) = self.step(p);
        let (s0, t0) = self.phase;
        let g = ((s0 + ds).powi(2) + (t0 + dt).powi(2)).sqrt();
        let lift = self.k + (s0 * ds + t0 * dt) * T::from_f64(2.0) + ds.powi(2) + dt.powi(2);
        let across = self.sigma * lift.abs() / (g + T::one());
        det.select_le_zero(T::zero(), (h.powi(2) + across.powi(2)).sqrt())
            .min(w.norm() + self.reach)
    }

    /// The one Cramer step [`Self::distance_below`] and [`Self::coords`]
    /// take: `w = p − x`, and the foot's offsets and the signed height.
    fn step(&self, p: Point3<T>) -> (Vec3<T>, (T, T, T)) {
        let held = self.det.max(T::from_f64(f64::MIN_POSITIVE));
        let (w, n) = (p - self.at, self.normal);
        (
            w,
            (
                w.cross(self.b).dot(n) / held,
                self.a.cross(w).dot(n) / held,
                w.dot(n) / held.sqrt(),
            ),
        )
    }

    /// **`p`'s foot coordinates `(s, t)` on `A` and `B` about the centre,
    /// and its signed height off the plane along `A × B`**, by the same
    /// Cramer step as [`Self::distance_below`]: the point read from's
    /// coordinates plus the foot's offsets. Each is affine in `p`, so
    /// along a segment each runs affinely between its values at the
    /// ends (`geom_brep::NearRun`'s ellipse piece reads that). Where the
    /// determinant is not positive the values are read over a stand-in
    /// and mean nothing; [`Self::sigma`] is then zero.
    #[must_use]
    pub fn coords(&self, p: Point3<T>) -> (T, T, T) {
        let (_, (ds, dt, h)) = self.step(p);
        let (s0, t0) = self.phase;
        (s0 + ds, t0 + dt, h)
    }
}
