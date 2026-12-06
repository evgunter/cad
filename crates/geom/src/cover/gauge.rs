//! **A bound from below on the distance to an ellipse** ([`EllipseGauge`]),
//! and the semi-axes of the ellipse two vectors span ([`semi_axes`]).

use geom_core::{Point3, Real, Vec3};

use super::gram_top;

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
/// At `f64` the reading is computed as if exact; at a box scalar every
/// step is enclosed, so the low end is a bound from below for every
/// point, `A`, `B` and `c` in the boxes. Where `A` and `B` are not
/// decided independent (a degenerate ellipse, a segment or a point) it
/// reads zero, which bounds every distance.
#[derive(Clone, Copy, Debug)]
pub struct EllipseGauge<T: Real> {
    centre: Point3<T>,
    a: Vec3<T>,
    b: Vec3<T>,
    /// `A × B`, and its squared length, the Gram determinant.
    normal: Vec3<T>,
    det: T,
    /// The least semi-axis `σ`.
    sigma: T,
}

impl<T: Real> EllipseGauge<T> {
    /// The gauge of `c + A·cos t + B·sin t`.
    pub fn new(centre: Point3<T>, a: Vec3<T>, b: Vec3<T>) -> Self {
        let normal = a.cross(b);
        Self {
            centre,
            a,
            b,
            normal,
            det: normal.norm_squared(),
            sigma: semi_axes(a, b).1,
        }
    }

    /// The least semi-axis `σ`.
    pub fn sigma(&self) -> T {
        self.sigma
    }

    /// **`p`'s foot coordinates `(s, t)` on `A` and `B`, and its signed
    /// height off the ellipse's plane** along `A × B`: Cramer's rule on
    /// the plane, `s = ((p − c) × B)·n / |n|²` and
    /// `t = (A × (p − c))·n / |n|²` with `n = A × B`. Each is affine in
    /// `p`. Not a number where `A` and `B` are dependent.
    pub fn coords(&self, p: Point3<T>) -> (T, T, T) {
        let w = p - self.centre;
        let n = self.normal;
        let s = w.cross(self.b).dot(n) / self.det;
        let t = self.a.cross(w).dot(n) / self.det;
        (s, t, w.dot(n) / self.det.sqrt())
    }

    /// **How far `p` stands from the ellipse, from below**,
    /// `√(h² + σ²·(1 − g)²)`. At a box scalar `p` may be a box, and the
    /// reading is below the distance of every point in it: `|1 − g|` is
    /// enclosed, so its low end is zero where the box straddles the
    /// ellipse.
    pub fn distance_below(&self, p: Point3<T>) -> T {
        let zero = T::zero();
        // A determinant not decided positive reads zero; the other arm
        // reads a stand-in that keeps it a number.
        let det = self.det;
        let held = Self {
            det: det.max(T::from_f64(f64::MIN_POSITIVE)),
            ..*self
        };
        let (s, t, h) = held.coords(p);
        let g = (s.powi(2) + t.powi(2)).sqrt();
        let across = self.sigma * (T::one() - g).abs();
        det.select_le_zero(zero, (h.powi(2) + across.powi(2)).sqrt())
    }
}
