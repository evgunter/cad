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
/// identity). Neither cancels, on a near circle or a thin ellipse, at
/// any angle between `x` and `y`: the determinant read off the Gram
/// matrix (`xx·yy − xy²`), and the mean less the discriminant's root,
/// both do, and read the least past the true one at `f64`. Zero vectors
/// read `(0, 0)`.
pub fn semi_axes<T: Real>(x: Vec3<T>, y: Vec3<T>) -> (T, T) {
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
        "gram_det" => ((xx * yy - xy.powi(2)).max(T::zero())).sqrt()
            / top.max(T::from_f64(f64::MIN_POSITIVE)),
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
/// The gauge is read from a point `x = c + A·s₀ + B·t₀` of the plane,
/// the centre (`(0, 0)`) or a point of the ellipse (`(cos θ, sin θ)`):
/// `p − x` gives the foot's offsets `(δs, δt)` from `(s₀, t₀)`, and
/// `1 − g` is `−(k + 2·(s₀·δs + t₀·δt) + δs² + δt²)/(1 + g)`, `k` the
/// constant `s₀² + t₀² − 1`: `−1` from the centre, and `0` from a point of
/// the ellipse, held exactly rather than read off a rounded `(cos θ,
/// sin θ)`, whose rounding `σ` would scale. Each reading is at the scale
/// of `p`'s offset from `x`: from a point of the ellipse no term cancels
/// beside it, however far the centre lies, and the ellipse the reading
/// is about passes through `x` exactly.
///
/// At `f64` the reading is computed as if exact; at a box scalar every
/// step is enclosed, so the low end is a bound from below for every
/// point, `A`, `B` and `x` in the boxes. Where `A` and `B` are not
/// decided independent (a degenerate ellipse, a segment or a point) it
/// reads zero, which bounds every distance.
#[derive(Clone, Copy, Debug)]
pub struct EllipseGauge<T: Real> {
    at: Point3<T>,
    /// `(s₀, t₀)`, the point `at` in the `[A B]` basis about the centre,
    /// and `k = s₀² + t₀² − 1`.
    phase: (T, T),
    k: T,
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
    pub fn new(centre: Point3<T>, a: Vec3<T>, b: Vec3<T>) -> Self {
        Self {
            phase: (T::zero(), T::zero()),
            k: -T::one(),
            ..Self::through(centre, (T::one(), T::zero()), a, b)
        }
    }

    /// The gauge of the ellipse `x + A·(cos t − cos θ) + B·(sin t − sin θ)`
    /// through its point `x` at `θ`, `phase` its `(cos θ, sin θ)`, read
    /// from `x`.
    pub fn through(x: Point3<T>, phase: (T, T), a: Vec3<T>, b: Vec3<T>) -> Self {
        let normal = a.cross(b);
        Self {
            at: x,
            phase,
            k: if review_mutant() == "k_phase" {
                phase.0.powi(2) + phase.1.powi(2) - T::one()
            } else {
                T::zero()
            },
            a,
            b,
            normal,
            det: normal.norm_squared(),
            sigma: if review_mutant() == "sigma_max" {
                semi_axes(a, b).0
            } else {
                semi_axes(a, b).1
            },
        }
    }

    /// The least semi-axis `σ`.
    pub fn sigma(&self) -> T {
        self.sigma
    }

    /// `p`'s foot offsets `(δs, δt)` on `A` and `B` from the point the
    /// gauge is read from, and its signed height off the plane along
    /// `A × B`: Cramer's rule on the plane, `δs = (w × B)·n / |n|²` and
    /// `δt = (A × w)·n / |n|²` with `w = p − x` and `n = A × B`.
    fn offsets(&self, p: Point3<T>, det: T) -> (T, T, T) {
        let w = p - self.at;
        let n = self.normal;
        (
            w.cross(self.b).dot(n) / det,
            self.a.cross(w).dot(n) / det,
            w.dot(n) / det.sqrt(),
        )
    }

    /// **`p`'s foot coordinates `(s, t)` on `A` and `B`, and its signed
    /// height off the ellipse's plane** along `A × B`. Each is affine in
    /// `p`. Not a number where `A` and `B` are dependent.
    pub fn coords(&self, p: Point3<T>) -> (T, T, T) {
        let (ds, dt, h) = self.offsets(p, self.det);
        (self.phase.0 + ds, self.phase.1 + dt, h)
    }

    /// **How far `p` stands from the ellipse, from below**,
    /// `√(h² + σ²·(1 − g)²)`. At a box scalar `p` may be a box, and the
    /// reading is below the distance of every point in it: `|1 − g|` is
    /// enclosed, so its low end is zero where the box straddles the
    /// ellipse.
    pub fn distance_below(&self, p: Point3<T>) -> T {
        // A determinant not decided positive reads zero; the other arm
        // reads a stand-in that keeps it a number.
        let det = self.det;
        let stand_in = if matches!(review_mutant(), "no_standin" | "no_guard") {
            det
        } else {
            det.max(T::from_f64(f64::MIN_POSITIVE))
        };
        let (ds, dt, h) = self.offsets(p, stand_in);
        let (s0, t0) = self.phase;
        let g = ((s0 + ds).powi(2) + (t0 + dt).powi(2)).sqrt();
        let lift = self.k + (s0 * ds + t0 * dt) * T::from_f64(2.0) + ds.powi(2) + dt.powi(2);
        let across = match review_mutant() {
            "plain" => self.sigma * (T::zero() - lift) / (g + T::one()),
            "clamp" => self.sigma * (T::zero() - lift).max(T::zero()) / (g + T::one()),
            _ => self.sigma * lift.abs() / (g + T::one()),
        };
        if review_mutant() == "no_guard" {
            return (h.powi(2) + across.powi(2)).sqrt();
        }
        det.select_le_zero(T::zero(), (h.powi(2) + across.powi(2)).sqrt())
    }
}
