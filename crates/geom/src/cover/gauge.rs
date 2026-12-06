//! **A bound from below on the distance to an ellipse** ([`EllipseGauge`]),
//! and the semi-axes of the ellipse two vectors span ([`semi_axes`]).

use geom_core::{Point3, Real, Vec3};

use super::gram_top;

/// REVIEW PROBE ONLY: the mutant the env var `REVIEW_MUTANT` names, read once.
pub(crate) fn review_mutant() -> &'static str {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("REVIEW_MUTANT").unwrap_or_default())
}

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
/// determinant read off the Gram matrix (`xx·yy − xy²`) and the mean
/// less the discriminant's root carry its square, and cancel on a thin
/// ellipse at any angle. Every caller in this crate hands a perpendicular
/// pair by construction: a frame's `u_ref` and `v_ref = axis × u_ref`
/// scaled (an arc's semi-axis vectors, an ellipse's), or projected off
/// the frame's own axis (`OffAxis`).
pub(crate) fn semi_axes<T: Real>(x: Vec3<T>, y: Vec3<T>) -> (T, T) {
    let top = gram_top(x.norm_squared(), y.norm_squared(), x.dot(y));
    let low = x.cross(y).norm() / top.max(T::from_f64(f64::MIN_POSITIVE));
    let (xx, yy, xy) = (x.norm_squared(), y.norm_squared(), x.dot(y));
    let low = match review_mutant() {
        "gram_low" => {
            let half = T::from_f64(0.5);
            ((xx + yy) * half - (((xx - yy) * half).powi(2) + xy.powi(2)).sqrt())
                .max(T::zero())
                .sqrt()
        }
        _ => low,
    };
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
pub(crate) struct EllipseGauge<T: Real> {
    at: Point3<T>,
    /// `(s₀, t₀)`, the point `at` in the `[A B]` basis about the centre,
    /// and `k = s₀² + t₀² − 1`, held exactly.
    phase: (T, T),
    k: T,
    /// How far past `|p − at|` the ellipse can lie: `|A| + |B|` from the
    /// centre, zero from a point of it.
    reach: T,
    review_arc: bool,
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
        Self {
            reach: a.norm() + b.norm(),
            ..Self::read_from(centre, (T::zero(), T::zero()), -T::one(), a, b)
        }
    }

    /// The gauge of the ellipse `x + A·(cos t − cos θ) + B·(sin t − sin θ)`,
    /// read from its point `x` at `θ`.
    pub(crate) fn through(x: Point3<T>, theta: T, a: Vec3<T>, b: Vec3<T>) -> Self {
        let (sin, cos) = theta.sin_cos();
        match review_mutant() {
            "neg_phase" => Self::read_from(x, (-cos, -sin), T::zero(), a, b),
            "swap_phase" => Self::read_from(x, (sin, cos), T::zero(), a, b),
            "k_phase" => Self::read_from(x, (cos, sin), cos.powi(2) + sin.powi(2) - T::one(), a, b),
            // the cap taken as from the centre (|p − c| with no reach) though the base is a point of the arc
            "cap_centre" => Self {
                review_arc: true,
                ..Self::read_from(x, (cos, sin), T::zero(), a, b)
            },
            _ => Self::read_from(x, (cos, sin), T::zero(), a, b),
        }
    }

    fn read_from(at: Point3<T>, phase: (T, T), k: T, a: Vec3<T>, b: Vec3<T>) -> Self {
        let normal = a.cross(b);
        Self {
            at,
            phase,
            k,
            reach: T::zero(),
            review_arc: false,
            a,
            b,
            normal,
            det: normal.norm_squared(),
            sigma: if review_mutant() == "sigma_max" { semi_axes(a, b).0 } else { semi_axes(a, b).1 },
        }
    }

    /// The least semi-axis `σ`, read by rows only.
    #[cfg(test)]
    pub(crate) fn sigma(&self) -> T {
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
    pub(crate) fn distance_below(&self, p: Point3<T>) -> T {
        // A determinant not decided positive reads zero. The other arm
        // divides by a stand-in kept positive, so at a box scalar the
        // hull of the two keeps its decoration.
        let det = self.det;
        let held = if review_mutant() == "no_standin" { det } else { det.max(T::from_f64(f64::MIN_POSITIVE)) };
        let (w, n) = (p - self.at, self.normal);
        let (ds, dt, h) = (
            w.cross(self.b).dot(n) / held,
            self.a.cross(w).dot(n) / held,
            w.dot(n) / held.sqrt(),
        );
        let (s0, t0) = self.phase;
        let g = ((s0 + ds).powi(2) + (t0 + dt).powi(2)).sqrt();
        let lift = self.k + (s0 * ds + t0 * dt) * T::from_f64(2.0) + ds.powi(2) + dt.powi(2);
        let across = match review_mutant() {
            "plain" => self.sigma * (T::zero() - lift) / (g + T::one()),
            "plain_h0" => self.sigma * (T::zero() - lift) / (g + T::one()) + h * T::zero(),
            _ => self.sigma * lift.abs() / (g + T::one()),
        };
        let read = det.select_le_zero(T::zero(), (h.powi(2) + across.powi(2)).sqrt());
        let read = match review_mutant() {
            "over_tiny" => (read - T::from_f64(1e-8)).select_le_zero(read * T::from_f64(1.1), read),
            "over_1pct" => read * T::from_f64(1.01),
            "over_1pct_small" => (read - T::from_f64(1e-5)).select_le_zero(read * T::from_f64(1.01), read),
            _ => read,
        };
        match review_mutant() {
            "no_cap" => read,
            // the cap from the centre's distance where the base is a point of the ellipse
            "cap_centre" if self.review_arc => {
                let c = self.at - self.a * self.phase.0 - self.b * self.phase.1;
                read.min((p - c).norm())
            }
            _ => read.min(w.norm() + self.reach),
        }
    }
}
