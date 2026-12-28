//! **Two conics compared through the conic** ([`super::Conic::same_content_by`],
//! [`super::Conic::restates`], [`super::Conic::same_locus`], [`super::Conic::same_plane`]):
//! the same stored content, the same locus in either sense, and one
//! plane, each exactly; and beside them the one banded number,
//! [`super::Conic::pairing_gap`], a bound on how far a point of either lies from
//! the other, stated for a band to decide. Each is read from the
//! statements the two conics store ([`Statement`]), and none hands a
//! reader a centre or a frame.
//!
//! **The exact readings hold at a quarter-turn vertex phase.** The
//! restatements and the exact constant below are exact where an
//! anchor's stored phase `(cos θ₀, sin θ₀)` is one of `(±1, 0)` and
//! `(0, ±1)`, so `a·cos θ₀` and `b·sin θ₀` round nothing. A cylinder's
//! tilted section is held at a general phase; there the exact locus
//! refuses (reads no answer, so two statements read two), and
//! [`super::Conic::pairing_gap`] reads the offsets as rounded, inside its
//! charge.
//!
//! **The same locus, exactly.** A conic is the curve its stored numbers
//! state ([module docs](super), "Where a conic is held"): the image of
//! the unit circle `x = (cos θ, sin θ)` under `P(x) = c + L·x`,
//! `L = [a·û, b·(n̂ × û)]` with the stored seam `û`, axis `n̂` and
//! semi-axes `(a, b)`, `n̂ × û` the real cross product, and `c` the
//! stored centre, or for an ellipse held on its arc the stored anchor
//! less `L·(cos θ₀, sin θ₀)`. Two maps of the unit circle have one image
//! exactly where their constants are one and `L₁ = L₂·Q` for an
//! orthogonal `Q` (the polar factor of `L₂⁺·L₁`), that is where
//! `L₁·L₁ᵀ = L₂·L₂ᵀ`; `Q` a reflection is the other sense. So two
//! statements state one locus in either sense exactly where `c` and the
//! symmetric `L·Lᵀ = a²·ûûᵀ + b²·v̂v̂ᵀ` are one in ℝ, which this module
//! decides in exact arithmetic ([`Expansion`]) on the stored numbers.
//! A statement rounded from another (a seam turned a quarter turn, whose
//! `n̂ × û` is not the old `−û`; a centre derived from an anchor) states another curve and reads two
//! wherever its rounding moved a bit of `c` or `L·Lᵀ`; it reads one only
//! where the rounding happened to be exact.

use geom_core::exact::Expansion;
use geom_core::spline::SpanLocate;
use geom_core::{Point3, Real, Size, Vec3};

use crate::frame::Frame;

/// **A conic's statement as it stores it**: its placement (the stored
/// point, which is its centre or a point of its arc, and the stored
/// rigid frame there), an arc anchor's phase, and its semi-axes in
/// stored order. Opaque: it is read only by the comparisons of this
/// module, so no reader takes a position from it.
#[derive(Clone, Copy)]
pub struct Statement<T: Real> {
    /// The stored placement.
    pub(super) at: Frame<T>,
    /// `(cos θ₀, sin θ₀)` of an anchor held on the arc; `None` at the
    /// centre.
    pub(super) phase: Option<(T, T)>,
    /// `(semi_u, semi_v)`: a circle's radius twice.
    pub(super) semi: (Size<T>, Size<T>),
    /// Whether the statement is a circle's: the kind is part of what a
    /// conic stores, and no part of its locus.
    pub(super) circle: bool,
}

/// Opaque: no reader takes the placement from a printed statement either.
impl<T: Real> core::fmt::Debug for Statement<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Statement").finish_non_exhaustive()
    }
}

impl<T: Real> Statement<T> {
    /// **The four statements the stored numbers reach by exact
    /// negation**: itself; its seam a half turn on (`u`, `v` and an
    /// anchor's phase negated, `θ ↦ θ + π`); run back (`v`, `w` and an
    /// anchor's `sin θ₀` negated, `θ ↦ −θ`); both. Each rounds nothing and
    /// keeps the point set as an identity of the evaluator in the stored
    /// numbers, at every scalar and through every lift of the frame (the
    /// polar factor of `M·D` is `M`'s times `D`). The one home of the
    /// restatements: [`crate::Ellipse::restatements`] reads them. Exact
    /// for an anchor at a quarter-turn vertex (module docs).
    pub(super) fn restatements(&self) -> [Self; 4] {
        let half = Self {
            at: self.at.half_turned().with_origin(self.at.origin()),
            phase: self.phase.map(|(c0, s0)| (-c0, -s0)),
            ..*self
        };
        let back = |s: &Self| Self {
            at: s.at.reversed(),
            phase: s.phase.map(|(c0, s0)| (c0, -s0)),
            ..*s
        };
        [*self, half, back(self), back(&half)]
    }

    /// **The same stored content, each value read by `same`**: one
    /// kind, one placement (the stored point, its axis and seam), held at
    /// one point and phase, one pair of semi-axes. The stored `v` is not
    /// read: it is `axis × u_ref` to the frame's rounding, and the
    /// evaluator crosses it.
    pub(super) fn same_content_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let vec = |v: Vec3<T>, w: Vec3<T>| same(v.x, w.x) && same(v.y, w.y) && same(v.z, w.z);
        let point = |p: Point3<T>, q: Point3<T>| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z);
        self.circle == other.circle
            && point(self.at.origin(), other.at.origin())
            && vec(self.at.axis(), other.at.axis())
            && vec(self.at.u_ref(), other.at.u_ref())
            && match (self.phase, other.phase) {
                (None, None) => true,
                (Some(p), Some(q)) => same(p.0, q.0) && same(p.1, q.1),
                (None, Some(_)) | (Some(_), None) => false,
            }
            && same(self.semi.0.get(), other.semi.0.get())
            && same(self.semi.1.get(), other.semi.1.get())
    }

    /// [`Self::same_content_by`] with the stored `v` beside, each value
    /// one plain constant: every number the conic stores, so every
    /// reading of the two at any scalar, a lift's included, is one.
    fn same_whole(&self, other: &Self) -> bool
    where
        T: SpanLocate,
    {
        let same = |a: T, b: T| matches!((a.plain_constant(), b.plain_constant()), (Some(x), Some(y)) if x == y);
        let v = |s: &Self| s.at.motion().linear().c1;
        let (p, q) = (v(self), v(other));
        self.same_content_by(other, same) && same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z)
    }

    /// Whether `other` is one of this statement's exact restatements
    /// ([`super::Conic::restates`]).
    pub(super) fn restated_as(&self, other: &Self) -> bool
    where
        T: SpanLocate,
    {
        self.restatements().iter().any(|r| r.same_whole(other))
    }

    /// Whether the two state one locus, each value read by `same`
    /// ([`super::Conic::same_locus_by`]). A circle is stored at its centre,
    /// with no anchor on its arc.
    pub(super) fn same_locus_by(&self, other: &Self, same: &dyn Fn(T, T) -> bool) -> bool {
        if !(self.circle && other.circle) {
            let mut stated = self.restatements().into_iter();
            return stated.any(|s| s.same_content_by(other, same));
        }
        let vec = |v: Vec3<T>, w: Vec3<T>| same(v.x, w.x) && same(v.y, w.y) && same(v.z, w.z);
        let (axis, others) = (self.at.axis(), other.at.axis());
        let (p, q) = (self.at.origin(), other.at.origin());
        (same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z))
            && (vec(axis, others) || vec(-axis, others))
            && same(self.semi.0.get(), other.semi.0.get())
    }

    /// **The weights of the semi-axis vectors in the offset from the
    /// stored point to the conic's constant**: `c = stored − wᵤ·û − wᵥ·v̂`
    /// with `(wᵤ, wᵥ) = (a·cos θ₀, b·sin θ₀)` for an anchor on the arc,
    /// `None` at the centre. The one expression of the constant, read by
    /// [`Self::constant_offset`] in the scalar and by [`Self::exact`] in
    /// exact arithmetic: each product rounds nothing for an anchor at a
    /// quarter-turn vertex (module docs).
    pub(super) fn weights(&self) -> Option<(T, T)> {
        let (c0, s0) = self.phase?;
        Some((self.semi.0.get() * c0, self.semi.1.get() * s0))
    }

    /// **The locus this statement states, in exact arithmetic**: the
    /// constant `c` and the six entries of `L·Lᵀ` (module docs), each an
    /// [`Expansion`] of the stored numbers. `None` where a stored number
    /// is no plain `f64` constant (an enclosure wider than a point, a
    /// symbol), is not finite, or is a nonzero factor of a product
    /// outside `[2⁻⁹⁰, 2⁹⁰]` in magnitude: within that range the deepest
    /// product (`b²·v̂ᵢ·v̂ⱼ`, six factors, each `v̂ᵢ` a difference of two
    /// products) has every partial product and residual above `2⁻⁹⁰⁰`
    /// and below `2⁵⁴⁰`, so no product underflows or overflows and every
    /// expansion is the real value.
    fn exact(&self) -> Option<Locus>
    where
        T: SpanLocate,
    {
        let x = |t: T| t.plain_constant().filter(|v| v.is_finite());
        let factor = |t: T| {
            let v = x(t)?;
            let m = v.abs();
            (v == 0.0 || (m >= 2f64.powi(-90) && m <= 2f64.powi(90))).then_some(v)
        };
        let vec = |v: Vec3<T>| Some([factor(v.x)?, factor(v.y)?, factor(v.z)?]);
        let o = self.at.origin();
        let origin = [x(o.x)?, x(o.y)?, x(o.z)?];
        let (u, n) = (vec(self.at.u_ref())?, vec(self.at.axis())?);
        let (a, b) = (factor(self.semi.0.get())?, factor(self.semi.1.get())?);
        // The weights are exact only at a quarter-turn vertex (module
        // docs): a phase anywhere else refuses here, never reads inexact.
        let vertex = |(c0, s0): (T, T)| {
            let (c0, s0) = (x(c0)?, x(s0)?);
            let unit = |v: f64| v == 0.0 || v.abs() == 1.0;
            (unit(c0) && unit(s0) && (c0 == 0.0) != (s0 == 0.0)).then_some(())
        };
        if let Some(phase) = self.phase {
            vertex(phase)?;
        }
        let (wu, wv) = match self.weights() {
            None => (0.0, 0.0),
            Some((wu, wv)) => (factor(wu)?, factor(wv)?),
        };
        // `v̂ = n̂ × û` in ℝ.
        let cross = |i: usize, j: usize| {
            let mut e = Expansion::product(n[i], u[j]);
            e.add_expansion(&Expansion::product(n[j], u[i]).negated());
            e.compressed()
        };
        let v = [cross(1, 2), cross(2, 0), cross(0, 1)];
        // `c = stored − wᵤ·û − wᵥ·v̂` ([`Self::weights`]).
        let centre = core::array::from_fn(|i| {
            let mut e = Expansion::default();
            e.add(origin[i]);
            e.add_expansion(&Expansion::product(wu, u[i]).negated());
            e.add_expansion(&v[i].scaled(wv).negated());
            e.compressed()
        });
        let (aa, bb) = (Expansion::product(a, a), Expansion::product(b, b));
        let shape = core::array::from_fn(|k| {
            let (i, j) = PAIRS[k];
            let mut e = aa.times(&Expansion::product(u[i], u[j]));
            e.add_expansion(&bb.times(&v[i].times(&v[j]).compressed()));
            e.compressed()
        });
        let locus = Locus { centre, shape };
        locus.is_finite().then_some(locus)
    }

    /// **Whether `other` lies in this statement's plane, exactly**
    /// ([`super::Conic::same_plane`]): the two stored axes one or opposed, and
    /// `other`'s stored point at height zero over this one's plane,
    /// `(s₂ − s₁)·n̂₁ = 0` in ℝ ([`Expansion::difference_dot`]). `None`
    /// where a number either reads is no plain finite `f64` constant, and
    /// where a product of the height, a stored coordinate times an axis
    /// component, both nonzero, lies outside `[2⁻⁹⁶⁰, 2⁹⁶⁰]` in magnitude:
    /// inside it every product and its residual are exact (no residual
    /// falls below the least normal), and the sums of exact parts are
    /// exact at any magnitude.
    pub(super) fn same_plane(&self, other: &Self) -> Option<bool>
    where
        T: SpanLocate,
    {
        let x = |t: T| t.plain_constant().filter(|v| v.is_finite());
        let vec = |v: Vec3<T>| Some([x(v.x)?, x(v.y)?, x(v.z)?]);
        let point = |p: Point3<T>| Some([x(p.x)?, x(p.y)?, x(p.z)?]);
        let (n, m) = (vec(self.at.axis())?, vec(other.at.axis())?);
        let (p, q) = (point(self.at.origin())?, point(other.at.origin())?);
        let in_range = |c: f64, k: f64| {
            let product = (c * k).abs();
            c == 0.0 || k == 0.0 || (product >= 2f64.powi(-960) && product <= 2f64.powi(960))
        };
        if !(0..3).all(|i| in_range(p[i], n[i]) && in_range(q[i], n[i])) {
            return None;
        }
        let parallel = n == m || n.map(|c| -c) == m;
        let height = Expansion::difference_dot(q, p, n);
        Some(parallel && height.is_finite() && height.compressed().components().is_empty())
    }

    /// **Whether this statement and `other` state one locus, in either
    /// sense, exactly** ([`super::Conic::same_locus`]). A restatement is read
    /// first and needs no arithmetic, so it reads one at any magnitude,
    /// past the range [`Self::exact`] decides over.
    pub(super) fn same_locus(&self, other: &Self) -> Option<bool>
    where
        T: SpanLocate,
    {
        if self.restated_as(other) {
            return Some(true);
        }
        Some(self.exact()?.is(&other.exact()?))
    }
}

impl<T: Real> Statement<T> {
    /// The semi-axis vectors `a·û` and `b·v̂`, `v̂` crossed as the
    /// evaluator crosses it: the same bits as `û·a` and `v̂·b` read off the
    /// conic's [`super::Conic::plane_basis`].
    pub(super) fn axes(&self) -> (Vec3<T>, Vec3<T>) {
        (
            self.at.u_ref() * self.semi.0.get(),
            self.at.v_ref() * self.semi.1.get(),
        )
    }

    /// **The offset of the conic's constant from its stored point**:
    /// `c − stored`, `−a·cos θ₀·û − b·sin θ₀·v̂` for an anchor on the arc,
    /// `None` at the centre, where it is nothing.
    fn constant_offset(&self) -> Option<Vec3<T>> {
        let (wu, wv) = self.weights()?;
        let (u, v) = (self.at.u_ref(), self.at.v_ref());
        Some(Vec3::zero() - (u * wu + v * wv))
    }

    /// **`|c₁ − c₂| + ‖L₁ − L₂·Q‖`** ([`super::Conic::pairing_gap`]), uncharged:
    /// the constants' difference formed from the two stored points'
    /// difference and each offset to its constant, so two stored points
    /// read as stored and no constant is rounded alone.
    ///
    /// **Two round statements are read by their loci, not their seams**
    /// ([`Self::round_gap`]): a circle's locus, or an ellipse's of equal
    /// semi-axes, is its constant, axis and radius, and its seam only its
    /// parameterization, so no `Q` between two seams is read.
    pub(super) fn gap(&self, other: &Self) -> T {
        let between = self.at.origin() - other.at.origin();
        let offsets = match (self.constant_offset(), other.constant_offset()) {
            (None, None) => None,
            (Some(e), None) => Some(e),
            (None, Some(f)) => Some(Vec3::zero() - f),
            (Some(e), Some(f)) => Some(e - f),
        };
        let constants = offsets.map_or(between, |o| between + o).norm();
        if self.round() && other.round() {
            return constants + self.round_gap(other);
        }
        constants + frame_gap(self, other).max(frame_gap(other, self))
    }

    /// **Whether the statement is a circle as a point set**: its two
    /// stored semi-axes one value. Its locus is then its constant, its axis
    /// and its radius, whatever its kind, placement or seam.
    ///
    /// A circle's kind answers for it, at every scalar: it stores one
    /// radius. An ellipse's two semi-axes are compared through
    /// [`Real::same_value`], which a symbolic or recording scalar answers
    /// `false` for any two values, one and itself included, so there an
    /// ellipse of equal semi-axes is read as any ellipse is
    /// (`work/curve/an-ellipse-of-equal-semi-axes-is-round-at-f64-and-not-at-the-symbolic-scalar.md`).
    fn round(&self) -> bool {
        self.circle || self.semi.0.get().same_value(self.semi.1.get())
    }

    /// **Two round statements' `‖L₁ − L₂·Q‖` from their loci alone**:
    /// `√((r₁ − r₂)² + r₁·r₂·t²)`, `t = min(|n̂₁ − n̂₂|, |n̂₁ + n̂₂|)` the
    /// chord between the two normals, either sense. It is the norm for the
    /// pairing that matches a line `d̂` both planes hold: with
    /// `L₁ = r₁·[d̂, ê₁]` and `L₂·Q = r₂·[d̂, ê₂]`, the difference's columns
    /// `(r₁ − r₂)·d̂` and `r₁·ê₁ − r₂·ê₂` are square, so its norm is the
    /// larger column, `|r₁·ê₁ − r₂·ê₂|² = (r₁ − r₂)² + r₁·r₂·t²`. No seam
    /// is read: a `Q` between two seams at a generic turn rounds its
    /// cosine and sine, about `5e-16·r`. The plain sum
    /// `|r₁ − r₂| + max(r₁, r₂)·t` was rejected: it reads past the `Q`
    /// arm's quadrature (`a_circle_reads_as_an_equal_ellipse_does` went
    /// red). Every term is the same in either order, to the bit.
    fn round_gap(&self, other: &Self) -> T {
        // A size enclosure may reach below zero; `r₁·r₂` under the root
        // must not.
        let (r1, r2) = (self.semi.0.get().abs(), other.semi.0.get().abs());
        let (n1, n2) = (self.at.axis(), other.at.axis());
        let t = (n1 - n2).norm().min((n1 + n2).norm());
        ((r1 - r2).powi(2) + r1 * r2 * t.powi(2)).sqrt()
    }
}

/// `‖L_e − L_f·Q‖`, the operator norm, for the `Q` that turns `f`'s
/// frame the way up `e`'s is (the sign of `(a·b·n̂)_e · (a·b·n̂)_f`) and
/// then by the rotation that best matches the two, which maximizes
/// `tr(Qᵀ·L_fᵀ·L_e)`. The square is the larger eigenvalue of a Gram
/// matrix, never negative, so its enclosure is clamped at zero: two
/// coincident conics' `d1` and `d2` enclose zero, and their self-dots
/// read as interval products reach below it.
fn frame_gap<T: Real>(e: &Statement<T>, f: &Statement<T>) -> T {
    let ((e1, e2), (f1, f2)) = (e.axes(), f.axes());
    let up = e1.cross(e2).dot(f1.cross(f2));
    let f2 = f2 * (up / up.abs());
    let (x, y) = (f1.dot(e1) + f2.dot(e2), f2.dot(e1) - f1.dot(e2));
    let h = (x.powi(2) + y.powi(2)).sqrt();
    let (cos, sin) = (x / h, y / h);
    let d1 = e1 - (f1 * cos + f2 * sin);
    let d2 = e2 - (f2 * cos - f1 * sin);
    let half = T::from_f64(0.5);
    let (mid, off) = (
        (d1.dot(d1) + d2.dot(d2)) * half,
        (d1.dot(d1) - d2.dot(d2)) * half,
    );
    (mid + (off.powi(2) + d1.dot(d2).powi(2)).sqrt())
        .max(T::from_f64(0.0))
        .sqrt()
}

/// The six entries of a symmetric 3×3, upper triangle by rows.
const PAIRS: [(usize, usize); 6] = [(0, 0), (0, 1), (0, 2), (1, 1), (1, 2), (2, 2)];

/// A statement's locus in exact arithmetic: `c` and `L·Lᵀ`'s upper
/// triangle (module docs).
struct Locus {
    centre: [Expansion; 3],
    shape: [Expansion; 6],
}

impl Locus {
    fn is_finite(&self) -> bool {
        self.centre
            .iter()
            .chain(&self.shape)
            .all(Expansion::is_finite)
    }

    /// Every entry one real number: their difference exactly zero.
    fn is(&self, other: &Self) -> bool {
        let zero = |a: &Expansion, b: &Expansion| {
            let mut d = a.clone();
            d.add_expansion(&b.negated());
            d.compressed().components().is_empty()
        };
        self.centre
            .iter()
            .zip(&other.centre)
            .all(|(a, b)| zero(a, b))
            && self.shape.iter().zip(&other.shape).all(|(a, b)| zero(a, b))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom_core::scalar_map::Included as _;
    use geom_core::{Interval, Point3, Real, Size, Vec3};

    use crate::curves::conic::{Circle, Conic, Ellipse};
    use crate::frame::Frame;

    fn size(x: f64) -> Size<f64> {
        Size::fixture(x)
    }

    /// **Two half circles of one rim are one curve over a box on their
    /// radius**: one centre, one axis and one radius, their seams half a
    /// turn apart. The bound cancels to zero whatever the radius's box, and
    /// is no wider than a rounding. Red where a circle is read as an
    /// ellipse at a scalar whose [`Real::same_value`] answers `false`: that
    /// reading divides, and is `3.3e-6` wide at `± 1e-4`.
    #[test]
    fn one_rims_two_halves_are_one_curve_over_a_box_on_its_radius() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Band, Decide, ParamSymbol, Sign, Sym, SymBudget, Tol};
        type Boxed = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let band = Band::linear(Tol::witness()).unwrap();
        for half in [1e-4, 1e-3, 0.1] {
            let (lo, hi) = (0.5 - half, 0.5 + half);
            geom_core::sym::with_session(budget, || {
                let r = Boxed::param_over(
                    ParamSymbol::new(test_utils::symbol_id("one_rims_radius")),
                    Interval::from_bounds(lo, hi),
                    lo,
                    hi,
                );
                let f = Boxed::from_f64;
                let side = |x: f64| {
                    let frame = Frame::new(
                        Point3::new(f(0.2), f(-0.1), f(0.4)),
                        Vec3::new(f(0.0), f(0.0), f(1.0)),
                        Vec3::new(f(x), f(0.0), f(0.0)),
                    );
                    Circle::new(frame, Size::fixture(r))
                };
                let gap = side(1.0).pairing_gap(&side(-1.0));
                let read = gap.sign_within(band);
                assert_eq!(
                    read.map(|d| d.sign),
                    Ok(Sign::Zero),
                    "± {half:e}: [{:e}, {:e}]",
                    gap.lo(),
                    gap.hi()
                );
            });
        }
    }

    /// A tilted frame whose stored numbers are no rigid basis to the bit.
    fn tilted(at: Point3<f64>) -> Frame<f64> {
        Frame::new(at, Vec3::new(0.3, -0.4, 0.86), Vec3::new(0.7, 0.2, 0.1))
    }

    /// **An ellipse is one locus with each of its exact restatements,
    /// and with nothing a bit away.** Its four restatements, held at its
    /// centre and on its arc, read one by both doors; a semi-axis or the
    /// stored point an ulp off reads two.
    #[test]
    fn an_ellipse_is_one_locus_with_its_restatements_only() {
        let at = Point3::new(1e3, -2e3, 5e2);
        for e in [
            Ellipse::new(tilted(at), size(3.0), size(2.0)),
            Ellipse::anchored_on(tilted(at), size(3.0), size(2.0)),
        ] {
            for r in e.restatements() {
                assert!(e.restates(&r), "{e:?} restates {r:?}");
                assert_eq!(e.same_locus(&r), Some(true), "{e:?} against {r:?}");
                assert_eq!(r.same_locus(&e), Some(true), "{r:?} against {e:?}");
            }
            let off = Ellipse::new(tilted(at), size(3.0_f64.next_up()), size(2.0));
            let moved = Ellipse::new(
                tilted(Point3::new(1e3, -2e3, 5e2_f64.next_up())),
                size(3.0),
                size(2.0),
            );
            for other in [off, moved] {
                assert!(!e.restates(&other));
                assert_eq!(e.same_locus(&other), Some(false), "{e:?} against {other:?}");
            }
        }
    }

    /// **By a caller's equality a circle is one locus wherever its seam lies,
    /// and an ellipse only with its restatements**: a circle's seam turned by
    /// one radian or its axis run back reads one, its centre or radius an ulp
    /// off two; an ellipse turned so reads two.
    #[test]
    fn a_circles_seam_is_no_part_of_its_locus() {
        let same = |x: f64, y: f64| x == y;
        let (z, u) = (Vec3::unit_z(), Vec3::new(0.6, 0.8, 0.0));
        let circle = |x: f64, axis, u, r| {
            Circle::new(Frame::new(Point3::new(x, 0.0, 0.0), axis, u), size(r))
        };
        let own = circle(3.0, z, Vec3::unit_x(), 2.0);
        assert!(own.same_locus_by(&circle(3.0, z, u, 2.0), &same));
        assert!(own.same_locus_by(&circle(3.0, -z, u, 2.0), &same));
        let up = f64::next_up;
        for other in [
            circle(up(3.0), z, u, 2.0),
            circle(3.0, z, u, up(2.0)),
            circle(3.0, Vec3::unit_y(), Vec3::unit_x(), 2.0),
        ] {
            assert!(!own.same_locus_by(&other, &same), "{other:?}");
        }
        let oval = |u| Ellipse::new(Frame::new(Point3::origin(), z, u), size(2.0), size(1.0));
        let long = oval(Vec3::unit_x());
        assert!(!long.same_locus_by(&oval(u), &same));
        for r in long.restatements() {
            assert!(long.same_locus_by(&r, &same), "{r:?}");
        }
    }

    /// **An ellipse held at its centre and the same one held on its arc
    /// are one locus where the centre the anchor states is the stored
    /// one in ℝ, and two an ulp away.** Axis-aligned, every product is
    /// exact: the anchor `(5, 0, 0)` less `2·x̂` is `(3, 0, 0)`.
    #[test]
    fn a_centre_held_and_an_arc_held_ellipse_are_one_where_their_centres_are() {
        let frame = |x: f64| Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let held = Ellipse::anchored_on(frame(5.0), size(2.0), size(1.0));
        let centred = Ellipse::new(frame(3.0), size(2.0), size(1.0));
        assert!(!held.restates(&centred), "different stored data");
        assert_eq!(held.same_locus(&centred), Some(true));
        assert_eq!(centred.same_locus(&held), Some(true));
        let off = Ellipse::new(frame(3.0_f64.next_up()), size(2.0), size(1.0));
        assert_eq!(held.same_locus(&off), Some(false));
        // Tilted, the derived centre rounds: the centre-held ellipse at
        // it states another curve.
        let held = Ellipse::anchored_on(tilted(Point3::new(1e6, 0.0, 0.0)), size(1e6), size(4e5));
        let centred = Ellipse::new(Conic::frame(&held), size(1e6), size(4e5));
        assert_eq!(
            held.same_locus(&centred),
            Some(false),
            "a rounded centre: {centred:?}"
        );
    }

    /// **A quarter turn is one locus only where it rounded nothing.**
    /// Axis-aligned, the turned seam and swapped semi-axes state the same
    /// ellipse exactly; tilted, `axis × u_ref` rounds and states another.
    #[test]
    fn a_quarter_turn_is_one_locus_only_where_it_rounded_nothing() {
        let square = Ellipse::new(
            Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
            size(3.0),
            size(2.0),
        );
        assert_eq!(
            square.same_locus(&square.quarter_turned_where(1.0)),
            Some(true)
        );
        let tilt = Ellipse::new(tilted(Point3::new(1.0, 2.0, 3.0)), size(3.0), size(2.0));
        let turned = tilt.quarter_turned_where(1.0);
        assert!(!tilt.restates(&turned));
        assert_eq!(tilt.same_locus(&turned), Some(false), "{turned:?}");
    }

    /// **Two circles are one locus by their plane, centre and radius
    /// where their frames are rigid**, whatever their seams; a circle and
    /// the ellipse of its radius twice on its frame are one locus and not
    /// one content.
    #[test]
    fn circles_are_one_locus_whatever_their_seams_where_rigid() {
        let c = |u: Vec3<f64>, r: f64| {
            Circle::new(
                Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), u),
                size(r),
            )
        };
        let (a, b) = (c(Vec3::unit_x(), 2.0), c(Vec3::unit_y(), 2.0));
        assert!(!a.restates(&b));
        assert_eq!(a.same_locus(&b), Some(true));
        assert_eq!(a.same_locus(&c(Vec3::unit_y(), 2.5)), Some(false));
        let e = Ellipse::new(Conic::frame(&a), size(2.0), size(2.0));
        assert_eq!(a.same_locus(&e), Some(true));
        assert!(
            !a.same_content_by(&e, &|x, y| x == y),
            "a circle stores no ellipse"
        );
    }

    /// **A factor past the range the exact arithmetic is exact over
    /// decides no locus, and one on its edge does** (reviewer row, PR
    /// 9157): an axis-aligned ellipse against its exact quarter turn, one
    /// point set in ℝ at every size. With its smaller semi-axis at `2⁻⁹⁰`
    /// or its larger at `2⁹⁰` the door reads one; a factor of two past
    /// either edge it reads `None`. A statement against itself is one by
    /// restatement at any size. Red if the range check is dropped (the
    /// review's mutant M8, which every other row here passes).
    #[test]
    fn a_factor_past_the_exact_range_decides_no_locus() {
        let f = Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
        for (a, b, decided) in [
            (2f64.powi(-89), 2f64.powi(-90), true),
            (2f64.powi(-90), 2f64.powi(-91), false),
            (2f64.powi(90), 2f64.powi(89), true),
            (2f64.powi(91), 2f64.powi(90), false),
        ] {
            let e = Ellipse::new(f, size(a), size(b));
            let turned = e.quarter_turned_where(1.0);
            assert!(!e.restates(&turned));
            assert_eq!(
                e.same_locus(&turned),
                decided.then_some(true),
                "semi-axes {a:e}, {b:e}"
            );
            assert_eq!(turned.same_locus(&e), decided.then_some(true));
            assert_eq!(e.same_locus(&e), Some(true), "itself, by restatement");
        }
    }

    /// **Two conics are in one plane only where their stored axes are
    /// one or opposed as numbers** (reviewer row, PR 9157 at `37f48b3fe`;
    /// [`Conic::same_plane`]): two circles about one point, the second's
    /// axis leaned `1e-8`, are two planes though the second's stored
    /// point is at height zero over the first's. Red if the axes are not
    /// compared (the review's mutant My, which every injective row
    /// passes: its "an axis a rounding off" case lifts to a bracket and
    /// reads `None` either way).
    #[test]
    fn two_planes_about_one_point_are_two() {
        let o = Point3::new(1.0, 2.0, 3.0);
        let c = |n: Vec3<f64>| Circle::new(Frame::new(o, n, Vec3::unit_y()), size(1.0));
        let (flat, leaned) = (c(Vec3::unit_z()), c(Vec3::new(1e-8, 0.0, 1.0)));
        assert_eq!(flat.same_plane(&flat), Some(true));
        assert_eq!(flat.same_plane(&leaned), Some(false));
        assert_eq!(leaned.same_plane(&flat), Some(false));
    }

    /// **A stored point off the plane by less than the least `f64` is
    /// off the plane** (reviewer row, PR 9157 at `37f48b3fe`): the
    /// height `(s₂ − s₁)·n̂₁` is `5e-324·0.3` in ℝ, no zero, and its
    /// product underflows to zero with a zero residual
    /// ([`geom_core::exact::two_product`]'s precondition): the door
    /// reads `None`, the product past its range. Red where `same_plane`
    /// reads the height with no range check.
    #[test]
    fn a_height_that_underflows_is_not_read_as_zero() {
        let f = |x: f64| {
            Frame::new(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(0.3, 0.0, 0.953_939_201_416_945_7),
                Vec3::unit_y(),
            )
        };
        let (a, b) = (
            Circle::new(f(0.0), size(1.0)),
            Circle::new(f(5e-324), size(1.0)),
        );
        assert_ne!(a.same_plane(&b), Some(true));
    }

    /// **One circle under two seams off the grid is one locus exactly,
    /// and its pairing gap is not zero** (reviewer row, PR 9157 at
    /// `25c48fa6`). A seam `(x, y, 0)` about the axis `ẑ` and the seam
    /// `(y, x, 0)` have one `x² + y²` in ℝ, so the two circles state one
    /// `c` and one `L·Lᵀ = r²·(x² + y²)·diag(1, 1, 0)`: the exact door
    /// reads one, and neither restates the other. The gap's rotation
    /// `Q` is then a turn by a generic angle, its cosine and sine round,
    /// and a gap read through that `Q` reads about `2.6e-16·r`, so a band
    /// reading the bare gap would escalate on such a pair from
    /// `r ≈ ε/2.6e-16`. Red where a circle's gap reads a `Q` between
    /// seams; its gap reads the two circles' loci alone.
    #[test]
    fn one_circle_under_two_seams_off_the_grid_reads_a_gap_of_zero() {
        let o = Point3::new(1.0, 2.0, 3.0);
        let mut exact = 0;
        for (x, y) in [
            (0.6, 0.8),
            (0.37, -0.91),
            (0.123, 0.456),
            (0.9, 0.2),
            (0.31, 0.77),
        ] {
            let f = Frame::new(o, Vec3::unit_z(), Vec3::new(x, y, 0.0));
            let u = f.u_ref();
            let g = Frame::new(o, Vec3::unit_z(), Vec3::new(u.y, u.x, 0.0));
            let (a, b) = (Circle::new(f, size(1e7)), Circle::new(g, size(1e7)));
            if a.same_locus(&b) == Some(true) && !a.restates(&b) {
                exact += 1;
                assert_eq!(
                    (a.pairing_gap(&b), b.pairing_gap(&a)),
                    (0.0, 0.0),
                    "seam ({x}, {y}): one locus exactly, off the grid"
                );
            }
        }
        assert!(exact >= 1, "no seam here swaps exactly");
    }

    /// **Two statements of one locus read a pairing gap of exactly zero**
    /// ([`Conic::pairing_gap`], both orders), so a same-circle reading
    /// that decides the bare gap (`ring_path`'s `misses_in_plane`) needs
    /// no exact door before it. The partners are every kind an exact pair
    /// of a circle can take: its half turn, run back, its exact quarter
    /// turn, the ellipse of its radius twice held at its centre (on its
    /// frame and a quarter turned) and held on its arc, about a near and a
    /// far centre, in an axis-aligned and a tilted frame, radius `1` to
    /// `1e12`. Every one the door reads one is asserted. Two circles' gap
    /// reads no seam at all ([`Statement::round_gap`]), so two seams of
    /// one circle read zero however they turn (the row above). Against
    /// an ellipse, exactness needs one `|û|²` and one `L·Lᵀ`, which the
    /// partners here reach by exact permutations and negations, where the
    /// gap's rotation rounds nothing. Red if the gap stops reading zero on
    /// one locus, which would make the reading at a large radius escalate
    /// on a circle against itself.
    #[test]
    fn one_locus_reads_a_pairing_gap_of_exactly_zero() {
        let mut pairs = 0;
        for r in [1.0, 1e6, 1e9, 1e12] {
            for c in [Point3::new(1.0, 2.0, 3.0), Point3::new(-1e6, 3e5, 7.0)] {
                for (n, u) in [
                    (Vec3::unit_z(), Vec3::unit_x()),
                    (Vec3::new(0.3, -0.4, 0.86), Vec3::new(0.7, 0.2, 0.1)),
                ] {
                    let f = Frame::new(c, n, u);
                    let circle = Circle::new(f, size(r));
                    let partners: [&dyn Conic<f64>; 6] = [
                        &Circle::new(f.half_turned(), size(r)),
                        &Circle::new(f.reversed(), size(r)),
                        &Circle::new(f.quarter_turned(), size(r)),
                        &Ellipse::new(f, size(r), size(r)),
                        &Ellipse::new(f.quarter_turned(), size(r), size(r)),
                        &Ellipse::anchored_on(f.with_origin(c + f.u_ref() * r), size(r), size(r)),
                    ];
                    for p in partners {
                        if circle.same_locus(p) == Some(true) {
                            pairs += 1;
                            let gaps = (circle.pairing_gap(p), p.pairing_gap(&circle));
                            assert_eq!(gaps, (0.0, 0.0), "r = {r:e}, {c:?}, {n:?}: {p:?}");
                        }
                    }
                }
            }
        }
        assert!(pairs >= 40, "the sweep met {pairs} exact pairs");
    }

    /// **Two circles whose stored normals are a rounding apart read the
    /// tilt between them**: one centre, one radius, the two normals one
    /// direction squared from two lengths of it, which round apart. Their gap is `r·|n̂₁ − n̂₂|`, the true tilt of the two
    /// stored loci (about `1e-16·r`), so a band reading it at a large
    /// enough radius reads two: at `r = 1e8` it passes `1e-8`, the
    /// escalation edge at `ε = 1e-9`. Red where the gap stops reading the
    /// normals (a reading from the centres and the radii alone reads 0).
    #[test]
    fn a_circle_and_its_re_squared_normal_twin_read_the_tilt() {
        let o = Point3::new(1.0, 2.0, 3.0);
        // The same direction stored twice, squared from two lengths of
        // it: the two stored axes a rounding apart.
        let twin = (1..40).find_map(|k: i32| {
            let n = Vec3::new(0.3, -0.4, 0.86 + f64::from(k) * 1e-3);
            let n1 = Frame::new(o, n, Vec3::unit_x()).axis();
            let n2 = Frame::new(o, n * 3.0, Vec3::unit_x()).axis();
            (!n1.equals_exactly(n2)).then_some((n1, n2))
        });
        assert!(
            twin.is_some(),
            "no direction here squares to two stored axes"
        );
        let Some((n1, n2)) = twin else { return };
        let t = (n1 - n2).norm();
        for r in [1.0, 1e8] {
            let c = |n: Vec3<f64>| Circle::new(Frame::new(o, n, Vec3::unit_x()), size(r));
            let (a, b) = (c(n1), c(n2));
            let gap = a.pairing_gap(&b);
            assert_eq!(gap.to_bits(), b.pairing_gap(&a).to_bits(), "order");
            assert!(
                (gap / (r * t) - 1.0).abs() < 1e-9,
                "r = {r:e}: the gap {gap:e} is the tilt {:e}",
                r * t
            );
        }
        let far = Circle::new(Frame::new(o, n1, Vec3::unit_x()), size(1e8))
            .pairing_gap(&Circle::new(Frame::new(o, n2, Vec3::unit_x()), size(1e8)));
        assert!(
            far > 1e-8,
            "at r = 1e8 the tilt passes the escalation edge: {far:e}"
        );
    }

    /// **An enclosure wider than a point decides nothing**: the same
    /// ellipse with a semi-axis widened reads `None` against itself
    /// unwidened, and its point lift reads as its `f64` does.
    #[test]
    fn a_wide_enclosure_decides_no_locus() {
        let f = Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
        let point = |e: &Ellipse<f64>| {
            e.fixture_at(
                |f: &Frame<f64>| f.included::<geom_core::Interval>(),
                &geom_core::lift::Embed,
            )
        };
        let held = point(&Ellipse::anchored_on(f, size(2.0), size(1.0)));
        let centred = point(&Ellipse::new(
            f.with_origin(Point3::new(-1.0, 2.0, 3.0)),
            size(2.0),
            size(1.0),
        ));
        assert_eq!(held.same_locus(&centred), Some(true));
        let wide = Ellipse::new(
            f.included::<geom_core::Interval>().with_origin(Point3::new(
                Interval::from_f64(-1.0),
                Interval::from_f64(2.0),
                Interval::from_f64(3.0),
            )),
            Size::fixture(Interval::from_bounds(2.0, 2.0_f64.next_up())),
            Size::fixture(Interval::from_f64(1.0)),
        );
        assert_eq!(held.same_locus(&wide), None);
    }
}
