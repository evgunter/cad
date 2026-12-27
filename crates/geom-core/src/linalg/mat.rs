//! Linear maps of the 3-D tangent space.
//!
//! See the [module docs](super) for the affine/linear split: a matrix here
//! is a linear endomorphism of the tangent space — it acts on [`Vec3`],
//! never directly on points (affine maps, which also move points, are
//! [`super::Affine3`]).
//!
//! Storage is column-major through *named column fields* (`c0`, `c1`,
//! `c2`), each a vector — the columns are the images of the standard basis
//! vectors, which is also why matrix-vector application reads as a linear
//! combination of columns. No array storage and no indexing, per the
//! module-level policy (D9: no panic paths).

use core::convert::Infallible;
use core::ops::Mul;

use crate::linalg::{Angle, UnitVec3, Vec3};
use crate::real::Real;

/// A linear map of the 3-D tangent space, stored as three named columns.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Mat3<T: Real> {
    /// The first column — the image of the basis vector (1, 0, 0).
    pub c0: Vec3<T>,
    /// The second column — the image of the basis vector (0, 1, 0).
    pub c1: Vec3<T>,
    /// The third column — the image of the basis vector (0, 0, 1).
    pub c2: Vec3<T>,
}

impl<T: Real> Mat3<T> {
    /// Builds a matrix from its columns (the images of the basis
    /// vectors). A `const fn` (the doctest at [`Point3::new`] reads a
    /// constant placement built through it).
    ///
    /// [`Point3::new`]: crate::Point3::new
    pub const fn from_cols(c0: Vec3<T>, c1: Vec3<T>, c2: Vec3<T>) -> Self {
        Self { c0, c1, c2 }
    }

    /// The matrix whose COLUMNS are the three inner arrays, in order —
    /// the column-major stored form read as geometry, each column
    /// through [`Vec3::from_array`].
    pub const fn from_cols_array(cols: [[T; 3]; 3]) -> Self {
        let [c0, c1, c2] = cols;
        Self::from_cols(
            Vec3::from_array(c0),
            Vec3::from_array(c1),
            Vec3::from_array(c2),
        )
    }

    /// The columns `[c0, c1, c2]`. Binds every field by pattern, so a
    /// field added to this type is an E0027 here rather than a column
    /// silently left out of a reader that walks these.
    pub const fn cols(self) -> [Vec3<T>; 3] {
        let Self { c0, c1, c2 } = self;
        [c0, c1, c2]
    }

    /// The column-major stored form — [`Self::cols`], each through
    /// [`Vec3::to_array`]; the inverse of [`Self::from_cols_array`],
    /// bit for bit.
    pub const fn to_cols_array(self) -> [[T; 3]; 3] {
        let [c0, c1, c2] = self.cols();
        [c0.to_array(), c1.to_array(), c2.to_array()]
    }

    /// The identity map.
    pub fn identity() -> Self {
        Self::from_cols(Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z())
    }

    /// The same matrix read at another scalar: `f` applied to every
    /// entry, column by column ([`Vec3::map`]). A structural map — no
    /// arithmetic, so exact whenever `f` is.
    ///
    /// ONE body with [`Self::try_map`]: this is that walk under an `f`
    /// that cannot refuse, so the column order `c0, c1, c2` is stated
    /// once and a transposition cannot appear in one direction only.
    #[must_use]
    pub fn map<U: Real>(self, f: impl Fn(T) -> U) -> Mat3<U> {
        // An `f` that cannot refuse gives the error type `Infallible`,
        // discharged by matching the empty enum.
        self.try_map(|e| Ok::<U, Infallible>(f(e)))
            .unwrap_or_else(|never| match never {})
    }

    /// The same matrix read at another scalar where the read may
    /// REFUSE: `f` applied to every entry, column by column
    /// ([`Vec3::try_map`]), and the FIRST refusal returned — no entry
    /// after it is consulted. Structural like [`Self::map`]: no
    /// arithmetic, so exact whenever `f` is.
    ///
    /// # Errors
    ///
    /// Whatever `f` refuses with, at the first entry it refuses on.
    pub fn try_map<U: Real, E>(self, f: impl Fn(T) -> Result<U, E>) -> Result<Mat3<U>, E> {
        Ok(Mat3::from_cols(
            self.c0.try_map(&f)?,
            self.c1.try_map(&f)?,
            self.c2.try_map(&f)?,
        ))
    }

    /// The transpose. Pure field shuffling — no arithmetic, so
    /// bit-exact, and an exact involution.
    pub fn transpose(self) -> Self {
        Self::from_cols(
            Vec3::new(self.c0.x, self.c1.x, self.c2.x),
            Vec3::new(self.c0.y, self.c1.y, self.c2.y),
            Vec3::new(self.c0.z, self.c1.z, self.c2.z),
        )
    }

    /// The determinant, evaluated exactly as the scalar triple product
    /// `c0 · (c1 × c2)`: the cross first (its own fixed associations, see
    /// [`Vec3::cross`]), then the fixed-association dot ([`Vec3::dot`]).
    /// D9: this evaluation order is part of the contract.
    pub fn determinant(self) -> T {
        self.c0.dot(self.c1.cross(self.c2))
    }

    /// The rotation by `angle` radians about `axis` (right-hand rule),
    /// via the Rodrigues form `R = cosθ·I + sinθ·[n]× + (1 − cosθ)·n nᵀ`
    /// for the *normalized* axis `n`.
    ///
    /// **The axis is normalized internally** ([`Vec3::normalize`]).
    /// Total: a zero (or poisoned) axis therefore yields a matrix that
    /// is poison in every entry — deliberately, per the crate's
    /// totality policy. The alternative of trusting the caller to
    /// pre-normalize was rejected: a silently unnormalized axis
    /// *scales* everything it rotates, a far worse bug than visible
    /// poison. **What poison looks like is scalar-dependent**: all-NaN
    /// at `f64`, but the ENTIRE interval `[−∞, ∞]` at `Interval`, which
    /// is not NaN and does not test as NaN. The enclosure contract
    /// holds there — `[−∞, ∞]` encloses everything — and what fails is
    /// certification, so a caller detecting the degenerate axis must
    /// ask about certification rather than about NaN.
    ///
    /// Evaluation order (fixed, D9), with `(s, c) = angle.sin_cos()` and
    /// `t = 1 − c`: each off-diagonal entry is `((t·nᵢ)·nⱼ) ± (s·nₖ)` and
    /// each diagonal entry is `1 − (t·((nⱼ²) + (nₖ²)))`, `j` and `k` the
    /// other two in cyclic order, exactly as parenthesized. Over a unit axis
    /// that is the `t·nᵢ² + c` of the Rodrigues form (`nᵢ² + nⱼ² + nₖ² = 1`,
    /// which the normalization makes an identity of the components as
    /// expressions too), and it names the cosine and each component once. So a
    /// coordinate along the axis is kept whole at every angle, where
    /// `(1 − c) + c` encloses it as wide as twice the cosine over a box of
    /// angles. The off-diagonals name `c` and `s` once each already.
    /// The squares are the tight square (`powi(2)`): at `Interval` a plain
    /// product treats its two factors as independent, so an axis component whose
    /// enclosure straddles zero gives the diagonal a spurious sign excursion.
    /// Orthogonality and unit determinant hold to rounding, not exactly.
    ///
    /// **At an exact angle an entry across the axis is as wide as the backend's
    /// cosine**, `4.44e-16` at `θ = 0` and at a full period. The half angle,
    /// `t = 2·sin²(θ/2)`, narrows that entry and widens the sine's, and in the
    /// Rodrigues form it encloses `R·p` wider than this at a `RevolvedPoint`'s
    /// first and last sample (`2.22e-15` at best against `1.55e-15`).
    /// [`Self::identity_minus_rotation_about`] does take it: its entries
    /// vanish with the angle, so the floor would be the entry's whole value,
    /// where here the entry's value is near one. The instrument is
    /// `crates/geom-core/tests/cert3_evidence.rs`'s `#[ignore]`d
    /// `start_sample_residue_decomposition`.
    pub fn rotation_about(axis: Vec3<T>, angle: T) -> Self {
        Self::rodrigues(axis.normalize(), angle)
    }

    /// [`Self::rotation_about`] about an axis already held as a
    /// [`UnitVec3`] witness, which is not normalized a second time:
    /// the same Rodrigues entries in the same evaluation order, over
    /// the witness's own components. The rotation mints of
    /// [`RigidMotion`](super::RigidMotion) are this matrix.
    pub fn rotation_about_unit(axis: UnitVec3<T>, angle: T) -> Self {
        Self::rodrigues(axis.get(), angle)
    }

    /// [`Self::rotation_about_unit`] by an [`Angle`], whose sine and
    /// cosine are its written form's where it has one.
    pub fn rotation_about_unit_by(axis: UnitVec3<T>, angle: Angle<T>) -> Self {
        Self::rodrigues_by(axis.get(), angle)
    }

    /// The Rodrigues entries over `n` as given: the one body of both
    /// rotation constructors, which differ only in whether they
    /// normalize the axis first.
    pub(in crate::linalg) fn rodrigues(n: Vec3<T>, angle: T) -> Self {
        Self::rodrigues_by(n, Angle::radians(angle))
    }

    /// [`Self::rodrigues`] by an [`Angle`]'s sine and cosine.
    pub(in crate::linalg) fn rodrigues_by(n: Vec3<T>, angle: Angle<T>) -> Self {
        let (s, c) = angle.sin_cos();
        let t = T::one() - c;
        let (x, y, z) = (n.x, n.y, n.z);
        let [xx, yy, zz] = [x, y, z].map(|component| component.powi(2));
        Self::from_cols(
            Vec3::new(
                T::one() - t * (yy + zz),
                t * x * y + s * z,
                t * x * z - s * y,
            ),
            Vec3::new(
                t * x * y - s * z,
                T::one() - t * (zz + xx),
                t * y * z + s * x,
            ),
            Vec3::new(
                t * x * z + s * y,
                t * y * z - s * x,
                T::one() - t * (xx + yy),
            ),
        )
    }

    /// `I − R` for the rotation `R = rotation_about(axis, angle)` — the
    /// operator that carries an anchor displacement to the translation
    /// of the rotation anchored there (`Affine3::rotation_about_axis`).
    ///
    /// **Assembled so the vanishing factor multiplies**, which is the
    /// whole point of the method existing: `I − R` is `−s·[n]× − t·[n]×²`
    /// with `s = sin θ` and `t = 1 − cos θ`, so every entry already
    /// carries a factor that vanishes with the angle — but only if it is
    /// *built* that way. Spelled `Mat3::identity() − rotation_about(…)`
    /// the diagonal would come out as `1 − (t·nᵢ² + c)`, two near-unit
    /// quantities differenced, and its ulp-of-1 cancellation error would
    /// swamp the entry's own magnitude (`≈ θ²/2`) for every angle below
    /// `θ ≈ 1e-8`. Here instead:
    ///
    /// - **The factors come from the half angle**: `t = 2·sin²(θ/2)` and
    ///   `s = 2·sin(θ/2)·cos(θ/2)`, one `sin_cos` of `θ/2`. Both are
    ///   exact identities for the full-angle forms, and both make
    ///   `sin(θ/2)` a syntactic factor of every entry — so the operator
    ///   vanishes with the angle *by construction* rather than by
    ///   cancellation. The full-angle `1 − cos θ` cannot: its enclosure
    ///   at the exact point `θ = 0` is `[0, 4.44e-16]` (the interval
    ///   `cos` rounds outward from 1), a floor that has nothing to do
    ///   with the angle — and that here would BE the entry's whole
    ///   value, which is why the half angle is load-bearing in this
    ///   operator and buys a sixth at best in [`Self::rotation_about`],
    ///   where `+ c` swamps the same floor (the width-floor paragraph
    ///   there). This form's is `[0, 2.5e-323]`.
    /// - `t` uses the **tight square** `powi(2)`: `sin(θ/2)`'s enclosure
    ///   straddles zero near `θ = 0`, and `hs·hs` would return a
    ///   straddling product where the square is one-sided.
    /// - The diagonal is `t·(nⱼ² + nₖ²)` — the two *other* squared
    ///   components, which is `t·(1 − nᵢ²)` for a normalized axis, but
    ///   without the cancellation: near a coordinate axis `nᵢ` rounds to
    ///   1 and `1 − nᵢ²` collapses to exactly zero, while the sum of
    ///   squares stays tight. They agree over the reals through
    ///   `|n| = 1`, exactly so on the coordinate axes.
    /// - The off-diagonals are the entries of `R` negated, term for term
    ///   in the same order — the same expressions, evaluated on the
    ///   half-angle `s` and `t`.
    ///
    /// The `f64` zero-angle case is therefore exactly the zero matrix.
    /// The `Interval` one is not *bitwise* zero — `sin`'s enclosure at
    /// the exact point 0 is `[−2e-323, 2e-323]` rather than `[0, 0]`, a
    /// backend property no spelling here can undo — but it is zero to
    /// within subnormal dust. That dust **multiplies** its operand
    /// rather than being added to it, which is the property that
    /// matters: the residue is proportional to the operand's scale (a
    /// metre-scale anchor pays ~2.6e-322) instead of to the operand's
    /// *width*, which is what the subtract-and-re-add spelling charged.
    /// Proportional, not independent — the residue does grow with a
    /// large enough operand, and at `|q| ≈ 1e6` it is ~1.7e-316.
    ///
    /// Same totality contract as [`Mat3::rotation_about`]: the axis is
    /// normalized internally, so a zero or poisoned axis yields an
    /// operator that is poison in every entry, at every angle including
    /// zero. **What poison looks like is scalar-dependent.** At `f64` it
    /// is NaN throughout (`0·NaN` is NaN). At `Interval` it is the
    /// ENTIRE interval `[−∞, ∞]`, which is not NaN and does not test as
    /// NaN — the enclosure contract still HOLDS (`[−∞, ∞]` encloses
    /// everything), and what fails is certification: no entry comes back
    /// a certified finite enclosure. A caller meaning to detect the
    /// degenerate axis must ask that question, not `is_nan`.
    /// Evaluation order fixed as written (D9).
    pub fn identity_minus_rotation_about(axis: Vec3<T>, angle: T) -> Self {
        Self::identity_minus_rodrigues(axis.normalize(), angle)
    }

    /// [`Self::identity_minus_rotation_about`] over an axis already
    /// unit, as [`Self::rotation_about_unit`] is to [`Self::rotation_about`].
    pub(in crate::linalg) fn identity_minus_rodrigues(n: Vec3<T>, angle: T) -> Self {
        Self::identity_minus_rodrigues_by(n, Angle::radians(angle))
    }

    /// [`Self::identity_minus_rodrigues`] by an [`Angle`]'s
    /// ([`Angle::sin_versine`]).
    pub(in crate::linalg) fn identity_minus_rodrigues_by(n: Vec3<T>, angle: Angle<T>) -> Self {
        let (s, t) = angle.sin_versine();
        let (x, y, z) = (n.x, n.y, n.z);
        Self::from_cols(
            Vec3::new(
                t * (y.powi(2) + z.powi(2)),
                -(t * x * y + s * z),
                -(t * x * z - s * y),
            ),
            Vec3::new(
                -(t * x * y - s * z),
                t * (x.powi(2) + z.powi(2)),
                -(t * y * z + s * x),
            ),
            Vec3::new(
                -(t * x * z + s * y),
                -(t * y * z - s * x),
                t * (x.powi(2) + y.powi(2)),
            ),
        )
    }

    /// The inverse via the adjugate: the rows of `M⁻¹` are
    /// `(c1 × c2)/det`, `(c2 × c0)/det`, `(c0 × c1)/det`, with `det`
    /// computed as `c0 · (c1 × c2)` — bit-identical to
    /// [`Mat3::determinant`], reusing the already-computed cross — one
    /// reciprocal `1/det`, and one multiply per entry (fixed order, D9).
    ///
    /// **Total.** A singular map divides by a zero determinant: entries
    /// become non-finite (±∞, or NaN where a zero adjugate entry meets
    /// the infinite reciprocal) and flow onward as poison per the crate's
    /// totality policy. A *near*-singular map returns finite entries
    /// magnified by 1/det — deciding whether a map is invertible enough
    /// is a predicate-layer question (determinant sign and margin), not
    /// this method's.
    pub fn inverse(self) -> Self {
        // Rows of the adjugate-over-det inverse.
        let r0 = self.c1.cross(self.c2);
        let r1 = self.c2.cross(self.c0);
        let r2 = self.c0.cross(self.c1);
        // Bit-identical to determinant(): same cross, same dot.
        let inv_det = T::one() / self.c0.dot(r0);
        Self::from_cols(
            Vec3::new(r0.x, r1.x, r2.x) * inv_det,
            Vec3::new(r0.y, r1.y, r2.y) * inv_det,
            Vec3::new(r0.z, r1.z, r2.z) * inv_det,
        )
    }
}

/// Matrix-vector application `m * v`: the linear combination of columns
/// `((c0·v.x + c1·v.y) + c2·v.z)`, evaluated exactly in that fixed order
/// componentwise (each output component is `((c0ᵢ·x + c1ᵢ·y) + c2ᵢ·z)`),
/// D9.
impl<T: Real> Mul<Vec3<T>> for Mat3<T> {
    type Output = Vec3<T>;

    fn mul(self, rhs: Vec3<T>) -> Vec3<T> {
        self.c0 * rhs.x + self.c1 * rhs.y + self.c2 * rhs.z
    }
}

/// Matrix composition `a * b` — apply `b` first, then `a` (standard
/// function-composition order: `(a * b) * v = a * (b * v)` in exact
/// arithmetic). Column `j` of the product is `a * (column j of b)`, the
/// fixed matrix-vector order above; in floating point the two sides of
/// the composition law differ by reassociation rounding.
impl<T: Real> Mul for Mat3<T> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::from_cols(self * rhs.c0, self * rhs.c1, self * rhs.c2)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Coordinate strategy — see `vec.rs::tests::coord` for the range
    /// rationale (session-box-like magnitudes, no −0.0).
    fn coord() -> impl Strategy<Value = f64> {
        (1.0e-3..1.0e3f64, any::<bool>()).prop_map(|(m, neg)| if neg { -m } else { m })
    }

    fn vec3() -> impl Strategy<Value = Vec3<f64>> {
        (coord(), coord(), coord()).prop_map(|(x, y, z)| Vec3::new(x, y, z))
    }

    /// Angles in ±10 rad: several full turns, well inside libm's
    /// high-accuracy argument-reduction range.
    fn angle() -> impl Strategy<Value = f64> {
        -10.0..10.0f64
    }

    fn assert_vec3_bits_eq(a: Vec3<f64>, b: Vec3<f64>) {
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits());
        assert_eq!(a.z.to_bits(), b.z.to_bits());
    }

    /// Entrywise |a − b| ≤ bound, with the matrices as (col, row) grids.
    fn assert_mat3_entrywise_close(a: Mat3<f64>, b: Mat3<f64>, bound: f64) {
        for (ca, cb) in [(a.c0, b.c0), (a.c1, b.c1), (a.c2, b.c2)] {
            assert!(
                (ca.x - cb.x).abs() <= bound,
                "entry off by {}",
                (ca.x - cb.x).abs()
            );
            assert!(
                (ca.y - cb.y).abs() <= bound,
                "entry off by {}",
                (ca.y - cb.y).abs()
            );
            assert!(
                (ca.z - cb.z).abs() <= bound,
                "entry off by {}",
                (ca.z - cb.z).abs()
            );
        }
    }

    #[test]
    fn identity_applies_as_identity_bit_exact() {
        // I·v componentwise is ((1·x + 0·y) + 0·z) etc.: 1·x is exact,
        // the 0·_ products are signed zeros, and adding a signed zero to
        // a nonzero (or +0) value is bit-exact. Only −0.0 components
        // could differ (−0 + +0 = +0); samples avoid −0.0.
        for v in [
            Vec3::new(1.5, -2.25, 3.0e3),
            Vec3::new(-1.0e-3, 7.0, -0.125),
            Vec3::new(0.0, -3.5, 1.0e6),
        ] {
            assert_vec3_bits_eq(Mat3::identity() * v, v);
        }
    }

    /// `Mul<Vec3>` and `Mul` against hand-computed literals. Every
    /// entry and product here is exact except row 0's sum, whose
    /// summands `1`, `2^53` and `−2^53` make the fixed association
    /// `(1 + 2^53) − 2^53 = 0` (the inner sum ties to even) while any
    /// grouping that adds the two large terms first gives `1`. So a
    /// regrouped or reordered sum, a permuted column, a transpose or a
    /// swapped operand each moves at least one literal.
    #[test]
    fn products_are_pinned_to_hand_computed_literals() {
        let two52 = 4_503_599_627_370_496.0; // 2^52
        let two51 = 2_251_799_813_685_248.0; // 2^51
        let a = Mat3::from_cols(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(two52, 5.0, -7.0),
            Vec3::new(-two51, 11.0, 13.0),
        );
        // (1·1 + 2^52·2) + (−2^51)·4 = 0;  2 + 10 + 44;  3 − 14 + 52.
        let v = Vec3::new(1.0, 2.0, 4.0);
        assert_vec3_bits_eq(a * v, Vec3::new(0.0, 56.0, 41.0));

        let b = Mat3::from_cols(v, Vec3::new(0.0, 1.0, 0.0), Vec3::new(3.0, 0.0, 1.0));
        let ab = a * b;
        assert_vec3_bits_eq(ab.c0, Vec3::new(0.0, 56.0, 41.0));
        assert_vec3_bits_eq(ab.c1, Vec3::new(two52, 5.0, -7.0));
        // 3 − 2^51 is exact: the spacing at 2^51 is 0.5.
        assert_vec3_bits_eq(ab.c2, Vec3::new(-2_251_799_813_685_245.0, 17.0, 22.0));
    }

    #[test]
    fn determinant_of_identity_is_one() {
        // All products are of exact 0s and 1s: det(I) is exactly 1.
        assert_eq!(Mat3::<f64>::identity().determinant(), 1.0);
    }

    #[test]
    fn inverse_of_zero_matrix_is_all_nan() {
        // det = 0 and every adjugate entry is a signed zero, so each
        // entry is (±0)·(1/0 = ±∞) = NaN: the documented poison outcome
        // for a singular map.
        let z3 = Mat3::from_cols(Vec3::<f64>::zero(), Vec3::zero(), Vec3::zero()).inverse();
        for c in [z3.c0, z3.c1, z3.c2] {
            assert!(c.x.is_nan() && c.y.is_nan() && c.z.is_nan());
        }
    }

    #[test]
    fn rotation_about_zero_axis_is_all_nan() {
        // Documented contract: `rotation_about` normalizes internally, so
        // a zero axis poisons the whole matrix (normalize(0) is all-NaN
        // and every Rodrigues entry consumes an axis component) — visible
        // poison instead of a silently wrong rotation.
        let r = Mat3::rotation_about(Vec3::new(0.0f64, 0.0, 0.0), 1.0);
        for c in [r.c0, r.c1, r.c2] {
            assert!(c.x.is_nan() && c.y.is_nan() && c.z.is_nan());
        }
    }

    /// An axis whose squares leave the format names a direction like
    /// any other, and `rotation_about` turns about it: the matrix is the
    /// rotation about the in-range axis it is parallel to, never the
    /// scaling `cos θ · I` a zero axis would build.
    #[test]
    fn rotation_about_an_axis_out_of_the_squares_range_is_a_rotation() {
        for (ax, along) in [
            ([1.0e160f64, 1.0, 1.0], [1.0, 0.0, 0.0]),
            ([1.0e200, 1.0e200, 0.0], [1.0, 1.0, 0.0]),
            ([-1.0e300, 0.0, 2.0e300], [-1.0, 0.0, 2.0]),
            ([1.0e-170, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ([1.0e-160, 1.0e-160, 1.0e-160], [1.0, 1.0, 1.0]),
        ] {
            for angle in [1.0e-8f64, 1.0, 3.0] {
                let got = Mat3::rotation_about(Vec3::from_array(ax), angle);
                let want = Mat3::rotation_about(Vec3::from_array(along), angle);
                for (g, w) in [(got.c0, want.c0), (got.c1, want.c1), (got.c2, want.c2)] {
                    assert!(
                        (g - w).norm() <= 1.0e-15,
                        "axis {ax:?}, angle {angle}: column {g:?}, want {w:?}"
                    );
                }
            }
        }
    }

    /// The diagonal is `1 − t·(nⱼ² + nₖ²)`, **bit-exactly and not
    /// `(t·nᵢ²) + c`** — the form that the doc comment states, at an input that
    /// can tell the two apart.
    ///
    /// **DO NOT DELETE THIS AS REDUNDANT.** Every committed artifact — every
    /// golden, render, STEP export and k-lint row — rotates about an axis whose
    /// components are `0` or `±1`, where the two agree wherever `1 − c` is
    /// exact (any turn of up to 60°, a half turn). So a change of the form can
    /// move `f64` output for real callers with an **oblique** axis while the
    /// committed corpus stays green.
    /// The tree's one other oblique-axis bit-exact rotation row
    /// (`editor-core/tests/asm2a_instantiate.rs`) cannot help: its oracle
    /// re-spells the caller's own expression and so moves with the code.
    ///
    /// **The angles are swept, not hand-picked.** Whether a given θ
    /// separates the two spellings depends on libm's `sin_cos` to the
    /// last ulp, so a hardcoded pair is a fixture that can silently
    /// stop discriminating under a libm bump. The sweep asserts
    /// instead that *some* angle in it discriminates each of the three
    /// diagonals, which fails loudly if that ever stops being true.
    #[test]
    fn rotation_diagonal_names_the_cosine_once() {
        // The RAW axis goes in: `rotation_about` normalizes internally,
        // so handing it a pre-normalized vector normalizes twice and the
        // expectation below would be modelling a different axis. (This
        // test caught exactly that mistake being made in it.)
        let axis = Vec3::new(1.0f64, 2.0, 3.0);
        let n = axis.normalize();
        let mut discriminating = [false; 3];
        for k in 1..=64u32 {
            let theta = f64::from(k) * 0.05;
            let r = Mat3::rotation_about(axis, theta);
            // `Real::sin_cos`, NOT std's inherent `f64::sin_cos`. The
            // kernel routes transcendentals through the pure-Rust `libm`
            // crate BECAUSE the platform libm differs in the last ulp
            // (D9; `real.rs`'s `libm_vs_std_divergence_census` measures
            // it at ~3% of samples, max 1 ulp). At this precision that
            // difference is the whole test, so std's method is the wrong
            // oracle here — as this test demonstrated by rejecting it.
            let (_, c) = <f64 as Real>::sin_cos(theta);
            let t = 1.0 - c;
            let got = [r.c0.x, r.c1.y, r.c2.z];
            let squares = [n.x, n.y, n.z].map(|ni| <f64 as Real>::powi(ni, 2));
            for i in 0..3 {
                let want = 1.0 - t * (squares[(i + 1) % 3] + squares[(i + 2) % 3]);
                assert_eq!(
                    got[i].to_bits(),
                    want.to_bits(),
                    "diagonal {i} at theta={theta}: {} vs documented 1-t*(rest) {}",
                    got[i],
                    want
                );
                if want.to_bits() != (t * squares[i] + c).to_bits() {
                    discriminating[i] = true;
                }
            }
        }
        assert_eq!(
            discriminating, [true; 3],
            "no angle in the sweep separates (t*n^2)+c from 1-t*(rest) for \
             every diagonal — this test no longer guards the form"
        );
    }

    /// **A turn is orthogonal and fixes its axis as an expression**, over a box
    /// of angles and an axis that is numbers or has a boxed component: each entry
    /// of `R·Rᵀ − I` and of `R·n − n` is proved zero. The diagonal states the
    /// axis's own square by the other two, so it rests on their sum being 1 as an
    /// expression. Red where the axis is not normalized.
    #[test]
    fn a_turn_is_orthogonal_and_fixes_its_axis_as_an_expression() {
        use crate::sym::{ParamSymbol, SymBudget, with_session};
        use crate::{Expression as _, Interval, Sym, UnitVec3};
        type S = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let over = |id, lo: f64, hi: f64| {
            S::param_over(ParamSymbol::new(id), Interval::from_bounds(lo, hi), lo, hi)
        };
        for axis in [
            [0.3, -0.7, 0.2],
            [1.0, 2.0, -3.0],
            [0.6, 0.0, 0.8],
            [0.0, 0.0, 1.0],
        ] {
            for boxed in [false, true] {
                let ((), _) = with_session(budget, || {
                    let mut v = Vec3::from_array(axis.map(S::from_f64));
                    if boxed {
                        v.x = over(2, axis[0], axis[0] + 0.01);
                    }
                    let n = UnitVec3::along(v).get();
                    let turn = Mat3::rodrigues(n, over(1, 0.4, 0.7));
                    let (square, one) = (turn * turn.transpose(), Mat3::<S>::identity());
                    let left = [
                        square.c0 - one.c0,
                        square.c1 - one.c1,
                        square.c2 - one.c2,
                        turn * n - n,
                    ];
                    for x in left.iter().flat_map(|d| [d.x, d.y, d.z]) {
                        let zero = x.expression().and_then(|x| x.proves_zero());
                        assert!(zero.is_some(), "{axis:?}, boxed {boxed}: {x:?}");
                    }
                });
            }
        }
    }

    /// **A turn keeps what stands on its axis, whole, over a box of angles**,
    /// and encloses no entry wider than the cosine: the diagonal names the
    /// cosine once. Red where it is `(1 − c)·nᵢ² + c`: over a third of a radian
    /// the axis's own entry is a tenth wide.
    #[test]
    fn a_turn_over_a_box_keeps_its_axis_whole() {
        use crate::Interval;
        use crate::test_support::RawEnds as _;
        let k = Interval::from_f64;
        let angle = Interval::from_bounds(0.1, 0.4);
        let width = |x: Interval| x.hi() - x.lo();
        let cosine = width(angle.sin_cos().1);
        for at in 0..3 {
            let axis = [0, 1, 2].map(|i| k(if i == at { 1.0 } else { 0.0 }));
            let turn = Mat3::rotation_about(Vec3::from_array(axis), angle);
            let diagonal = [turn.c0.x, turn.c1.y, turn.c2.z].map(width);
            assert!(diagonal[at] < 1e-15, "its own entry: {diagonal:?}");
            assert!(
                diagonal.iter().all(|w| *w <= cosine * (1.0 + 1e-12)),
                "{diagonal:?}"
            );
        }
        let oblique = Vec3::new(k(1.0), k(2.0), k(3.0));
        let turn = Mat3::rotation_about(oblique, angle);
        for (entry, share) in [(turn.c0.x, 13.0), (turn.c1.y, 10.0), (turn.c2.z, 5.0)] {
            assert!(
                width(entry) <= cosine * share / 14.0 * (1.0 + 1e-12),
                "{entry:?}"
            );
        }
    }

    /// The **off-diagonals** of [`Mat3::rotation_about`] are
    /// `((t·nᵢ)·nⱼ) ± (s·nₖ)` and **not** `(t·(nᵢ·nⱼ)) ± (s·nₖ)` — the
    /// association the doc comment states, at an input that can tell
    /// the two apart. The sibling above pins the diagonal; with this
    /// row the whole Rodrigues form has a value pin rather than half
    /// of one.
    ///
    /// **DO NOT DELETE THIS AS REDUNDANT**, for the reason the
    /// diagonal row states at length: every committed artifact rotates
    /// about an axis whose components are `0` or `±1`, where
    /// `(t·0)·0`, `t·(0·0)`, `(t·1)·1` and `t·(1·1)` all agree, so
    /// re-associating here would move `f64` output for every
    /// **oblique**-axis caller while the entire corpus stayed
    /// byte-identical and green.
    ///
    /// The tree's one oblique-axis bit-exact rotation row outside this
    /// module (`editor-core/tests/asm2a_instantiate.rs`) cannot cover
    /// it: that oracle re-spells its own caller's expression and so
    /// moves with the code. This row is what covers that gap for the
    /// oblique-axis case.
    ///
    /// **What this does NOT pin, said because the oracle shares it
    /// with the subject:** [`Vec3::normalize`]. Both sides normalize
    /// the raw axis, so a change inside normalization moves both — a
    /// `vec.rs` row's job, not this one's. What is pinned here is the
    /// Rodrigues arithmetic downstream of `n`.
    ///
    /// **The angles are swept, not hand-picked**, exactly as above:
    /// the sweep asserts that *some* angle separates the two
    /// spellings for each of the six entries, which fails loudly if a
    /// libm bump ever leaves an entry unable to discriminate.
    #[test]
    fn rotation_off_diagonals_scale_by_t_before_the_second_component() {
        // The RAW axis goes in — `rotation_about` normalizes
        // internally, as the diagonal row's comment explains.
        let axis = Vec3::new(1.0f64, 2.0, 3.0);
        let n = axis.normalize();
        let (nx, ny, nz) = (n.x, n.y, n.z);
        let mut discriminating = [false; 6];
        for k in 1..=64u32 {
            let theta = f64::from(k) * 0.05;
            let r = Mat3::rotation_about(axis, theta);
            // `Real::sin_cos`, NOT std's inherent method: the kernel
            // routes transcendentals through `libm` and the two differ
            // in the last ulp, which at this precision is the whole
            // test (D9; see the diagonal row).
            let (s, c) = <f64 as Real>::sin_cos(theta);
            let t = 1.0 - c;
            // Column-major, in the order `from_cols` writes them:
            // (entry, documented spelling, the association it is not).
            let entries = [
                (r.c0.y, (t * nx) * ny + s * nz, t * (nx * ny) + s * nz),
                (r.c0.z, (t * nx) * nz - s * ny, t * (nx * nz) - s * ny),
                (r.c1.x, (t * nx) * ny - s * nz, t * (nx * ny) - s * nz),
                (r.c1.z, (t * ny) * nz + s * nx, t * (ny * nz) + s * nx),
                (r.c2.x, (t * nx) * nz + s * ny, t * (nx * nz) + s * ny),
                (r.c2.y, (t * ny) * nz - s * nx, t * (ny * nz) - s * nx),
            ];
            for (idx, (got, want, alt)) in entries.into_iter().enumerate() {
                assert_eq!(
                    got.to_bits(),
                    want.to_bits(),
                    "off-diagonal {idx} at theta={theta}: {got} vs \
                     documented ((t*ni)*nj)+-(s*nk) {want}"
                );
                if want.to_bits() != alt.to_bits() {
                    discriminating[idx] = true;
                }
            }
        }
        assert_eq!(
            discriminating, [true; 6],
            "no angle in the sweep separates ((t*ni)*nj) from (t*(ni*nj)) \
             for every off-diagonal — this test no longer guards the \
             association"
        );
    }

    // ---- `identity_minus_rotation_about`, pinned in its own right ----
    //
    // The operator is a HAND-MIRRORED ladder: its nine entries repeat
    // `rotation_about`'s nine, negated, on half-angle factors. Nothing
    // derives one from the other, so the two can drift apart term by
    // term with every existing row still green. The three rows below
    // mirror `rotation_about`'s three (poison, diagonal association,
    // off-diagonal association) and the fourth couples the two ladders.

    /// The operator's poison contract, at every angle **including
    /// zero** — the case that is easy to get wrong, because at
    /// `angle = 0` the half-angle factors are themselves ~0 and a
    /// spelling that reached the zero matrix by short-circuiting would
    /// hand back a certified answer for a degenerate axis.
    ///
    /// Sibling of [`rotation_about_zero_axis_is_all_nan`]. It asserts
    /// `is_nan` because at `f64` that is what poison is; this row does
    /// not, because the operator is generic and **poison does not look
    /// the same at every scalar**. At `Interval` a zero axis normalizes
    /// to `[−∞, ∞]` per component and the entries come back entire, not
    /// NaN — the enclosure contract HOLDS there (`[−∞, ∞]` does enclose
    /// the answer); what must not happen is a *certified finite*
    /// entry. That is the claim, at both scalars, in the vocabulary
    /// each one has.
    #[test]
    fn identity_minus_rotation_poisons_on_a_degenerate_axis() {
        for &angle in &[0.0f64, 1.0e-30, 1.0, core::f64::consts::TAU, -2.0] {
            let m = Mat3::identity_minus_rotation_about(Vec3::new(0.0f64, 0.0, 0.0), angle);
            for c in [m.c0, m.c1, m.c2] {
                for e in [c.x, c.y, c.z] {
                    assert!(
                        e.is_nan(),
                        "angle {angle}: a zero axis gave the f64 operator the \
                         finite entry {e} instead of poison"
                    );
                }
            }
        }
    }

    /// The operator's **diagonal** is `t·(nⱼ² + nₖ²)` with the tight
    /// squares taken before the `t` scale — bit-exactly, and not
    /// `t·(nⱼ·nⱼ + nₖ·nₖ)` or `(t·nⱼ)·nⱼ + (t·nₖ)·nₖ`.
    ///
    /// Sibling of [`rotation_diagonal_takes_the_square_before_the_scale`]
    /// and it exists for the same reason: `t` is arbitrary, so the
    /// spellings differ by a rounding on an oblique axis and agree on
    /// every coordinate axis the corpus actually uses. Angles are
    /// **swept, not hand-picked**, and the sweep asserts that some angle
    /// separates each spelling — so a libm bump that stopped the
    /// fixture discriminating reds the row instead of hollowing it.
    ///
    /// `Real::sin_cos` on the HALF angle is the oracle, not std's
    /// inherent method and not the full angle: the operator's `t` is
    /// `2·sin²(θ/2)`, which is a different f64 number from `1 − cos θ`.
    #[test]
    fn operator_diagonal_takes_the_square_before_the_scale() {
        // The RAW axis: the operator normalizes internally, so a
        // pre-normalized vector would normalize twice and model a
        // different axis.
        let axis = Vec3::new(1.0f64, 2.0, 3.0);
        let n = axis.normalize();
        let (nx, ny, nz) = (n.x, n.y, n.z);
        let mut discriminating = [false; 3];
        for k in 1..=64u32 {
            let theta = f64::from(k) * 0.05;
            let m = Mat3::identity_minus_rotation_about(axis, theta);
            let (hs, _) = <f64 as Real>::sin_cos(theta * 0.5);
            let t = 2.0 * <f64 as Real>::powi(hs, 2);
            let got = [m.c0.x, m.c1.y, m.c2.z];
            let pairs = [(ny, nz), (nx, nz), (nx, ny)];
            for (i, (a, b)) in pairs.into_iter().enumerate() {
                let want = t * (<f64 as Real>::powi(a, 2) + <f64 as Real>::powi(b, 2));
                assert_eq!(
                    got[i].to_bits(),
                    want.to_bits(),
                    "diagonal {i} at theta={theta}: {} vs documented t*(nj^2+nk^2) {}",
                    got[i],
                    want
                );
                if want.to_bits() != ((t * a) * a + (t * b) * b).to_bits() {
                    discriminating[i] = true;
                }
            }
        }
        assert_eq!(
            discriminating, [true; 3],
            "no angle in the sweep separates t*(nj^2+nk^2) from its \
             distributed spelling — this row no longer guards the association"
        );
    }

    /// The operator's **off-diagonals** are `−(((t·nᵢ)·nⱼ) ± (s·nₖ))`:
    /// `rotation_about`'s entry, in `rotation_about`'s association, as
    /// a WHOLE negation — so the `s·nₖ` term's sign flips with the
    /// rest. Bit-exactly, and **not** `−(t·(nᵢ·nⱼ)) ∓ (s·nₖ)`.
    ///
    /// Sibling of
    /// [`rotation_off_diagonals_scale_by_t_before_the_second_component`],
    /// and the discriminator is the same one: `(t·nᵢ)·nⱼ` against
    /// `t·(nᵢ·nⱼ)`, which differ by a rounding on an oblique axis. The
    /// negation itself is **not** a discriminator and is not claimed as
    /// one — f64 negation is exact, so `−(a + b)` and `(−a) − b` are
    /// the same bits always. What the negation needs pinning for is its
    /// *sign pattern*, and that the `assert_eq` against the documented
    /// spelling gives directly: a flipped `s` term is a different value,
    /// not a different rounding.
    ///
    /// Same fixture rationale as the sibling: every committed artifact
    /// rotates about an axis whose components are `0` or `±1`, where
    /// all the spellings coincide, so an oblique axis is the only thing
    /// that can tell them apart.
    #[test]
    fn operator_off_diagonals_negate_the_whole_entry() {
        let axis = Vec3::new(1.0f64, 2.0, 3.0);
        let n = axis.normalize();
        let (nx, ny, nz) = (n.x, n.y, n.z);
        let mut discriminating = [false; 6];
        for k in 1..=64u32 {
            let theta = f64::from(k) * 0.05;
            let m = Mat3::identity_minus_rotation_about(axis, theta);
            let (hs, hc) = <f64 as Real>::sin_cos(theta * 0.5);
            let s = 2.0 * hs * hc;
            let t = 2.0 * <f64 as Real>::powi(hs, 2);
            // Column-major, in the order `from_cols` writes them:
            // (entry, documented spelling, the re-associated alternative
            // `t·(nᵢ·nⱼ)` — the one that actually differs in bits).
            let entries = [
                (m.c0.y, -((t * nx) * ny + s * nz), -(t * (nx * ny) + s * nz)),
                (m.c0.z, -((t * nx) * nz - s * ny), -(t * (nx * nz) - s * ny)),
                (m.c1.x, -((t * nx) * ny - s * nz), -(t * (nx * ny) - s * nz)),
                (m.c1.z, -((t * ny) * nz + s * nx), -(t * (ny * nz) + s * nx)),
                (m.c2.x, -((t * nx) * nz + s * ny), -(t * (nx * nz) + s * ny)),
                (m.c2.y, -((t * ny) * nz - s * nx), -(t * (ny * nz) - s * nx)),
            ];
            for (idx, (got, want, alt)) in entries.into_iter().enumerate() {
                assert_eq!(
                    got.to_bits(),
                    want.to_bits(),
                    "off-diagonal {idx} at theta={theta}: {got} vs documented {want}"
                );
                if want.to_bits() != alt.to_bits() {
                    discriminating[idx] = true;
                }
            }
        }
        assert_eq!(
            discriminating, [true; 6],
            "no angle in the sweep separates ((t*ni)*nj) from (t*(ni*nj)) \
             for every off-diagonal — this row no longer guards the association"
        );
    }

    /// **The association pin.** `identity_minus_rotation_about` and
    /// `rotation_about` are two hand-written ladders that must stay the
    /// same map; nothing in the code couples them. This row is that
    /// coupling: at `f64`, over axes × angles, the operator agrees with
    /// `I − rotation_about` to a few ulps.
    ///
    /// It is deliberately NOT bit-exact. The two are different
    /// arithmetic by design — half-angle factors against `1 − cos θ`,
    /// which is the entire point of the operator existing — so they
    /// differ by rounding and must. What the row forbids is a
    /// *structural* slip: a transposed index, a dropped negation, a
    /// term on the wrong side. Every such slip is O(1) here, four
    /// orders over the bound, while the legitimate difference is ~4
    /// ulps of the entry.
    ///
    /// The bound is measured, not guessed: the worst disagreement over
    /// this sweep is 4.44e-16, and `1e-15` is a little over 2× that.
    /// The oracle is exact: `Mat3::identity()` entries are `0.0`/`1.0`
    /// and the subtraction of a value ≤ 2 from them is exact, so the
    /// reference carries no error of its own.
    ///
    /// The last four axes square out of the format (`norm²` overflows,
    /// flushes to zero, or lands subnormal): the two ladders are one map
    /// only through `|n| = 1`, so they are the rows that hold
    /// `normalize` to it.
    #[test]
    fn the_operator_and_rotation_about_stay_the_same_map() {
        let mut worst = 0.0f64;
        for ax in [
            [0.0f64, 0.0, 1.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, -2.0, 2.0],
            [-3.0, 1.0, 0.5],
            [0.1, 0.2, -0.97],
            [1.0, 2.0, 3.0],
            [1.0, 1.0e-9, 0.0],
            [1.0e160, 1.0, 1.0],
            [1.0e200, 1.0e200, 0.0],
            [1.0e-170, 0.0, 0.0],
            [1.0e-160, 1.0e-160, 1.0e-160],
        ] {
            let axis = Vec3::from_array(ax);
            for k in -40..=40i32 {
                let angle = f64::from(k) * 0.17;
                let r = Mat3::rotation_about(axis, angle);
                let d = Mat3::identity_minus_rotation_about(axis, angle);
                let id = Mat3::<f64>::identity();
                let cols = [
                    (d.c0, r.c0, id.c0),
                    (d.c1, r.c1, id.c1),
                    (d.c2, r.c2, id.c2),
                ];
                for (col, (dc, rc, ic)) in cols.into_iter().enumerate() {
                    let rows = [(dc.x, rc.x, ic.x), (dc.y, rc.y, ic.y), (dc.z, rc.z, ic.z)];
                    for (row, (dv, rv, iv)) in rows.into_iter().enumerate() {
                        let err = (dv - (iv - rv)).abs();
                        worst = worst.max(err);
                        assert!(
                            err <= 1.0e-15,
                            "col {col} row {row}, axis {ax:?}, angle {angle}: the \
                             operator says {dv} and I - rotation_about says {}, \
                             off by {err:e} — the two hand-written ladders have \
                             drifted apart",
                            iv - rv
                        );
                    }
                }
            }
        }
        println!("worst |operator - (I - rotation_about)| = {worst:e}");
    }

    proptest! {
        /// transpose ∘ transpose is the identity *bit-exactly*: transpose
        /// is pure field shuffling, no arithmetic anywhere.
        #[test]
        fn transpose_is_an_exact_involution(a in vec3(), b in vec3(), c in vec3()) {
            let m = Mat3::from_cols(a, b, c);
            let tt = m.transpose().transpose();
            assert_vec3_bits_eq(tt.c0, m.c0);
            assert_vec3_bits_eq(tt.c1, m.c1);
            assert_vec3_bits_eq(tt.c2, m.c2);
        }

        /// R·Rᵀ ≈ I for Rodrigues rotations. Error budget: the normalized
        /// axis components are within ~3 ulps relative (norm_squared: 2
        /// roundings; sqrt: 1; division: 1), sin/cos within ~1 ulp, so
        /// each R entry (≤ 3 products + 1 add on values ≤ 2) is within
        /// ~10·EPSILON ≈ 2.2e-15 absolute; an R·Rᵀ entry (3 products + 2
        /// adds of entries ≤ 1) then sits within ~3·2·(2.2e-15) + 5·EPSILON
        /// ≈ 1.4e-14. Asserted at 2e-13 (order-of-magnitude slack for the
        /// unmodeled constants). det, a triple product of near-unit
        /// columns, gets the same budget and the same asserted bound.
        #[test]
        fn rotation3_orthogonal_and_special(axis in vec3(), theta in angle()) {
            let r = Mat3::rotation_about(axis, theta);
            let p = r * r.transpose();
            assert_mat3_entrywise_close(p, Mat3::identity(), 2e-13);
            prop_assert!((r.determinant() - 1.0).abs() <= 2e-13);
        }

        /// Rodrigues about the z axis reproduces the standard 2-D
        /// rotation block — columns `(cos, sin)` and `(−sin, cos)` —
        /// embedded in the x-y plane. With n = (0, 0, 1) exactly
        /// (normalization of a unit basis vector is exact: 1/1), every
        /// `t·nᵢ·nⱼ` term is a signed zero or `t`, so the 2×2 block
        /// entries reduce to ±s and c exactly, the off-block entries to
        /// signed zeros, and the corner to (1 − c) + c — the one entry
        /// with real rounding, within ~1.5 ulp of 1 (fl(1 − c) errs
        /// ≤ EPSILON for c ≤ ½ and is exact for c ≥ ½ by Sterbenz; the
        /// re-add rounds once at ≤ EPSILON/2). Everything is therefore
        /// within 5e-16 of the embedded 2-D rotation entrywise.
        #[test]
        fn rodrigues_z_axis_matches_embedded_planar_rotation(theta in angle()) {
            let r3 = Mat3::<f64>::rotation_about(Vec3::unit_z(), theta);
            let (s, c) = theta.sin_cos();
            let embedded = Mat3::from_cols(
                Vec3::new(c, s, 0.0),
                Vec3::new(-s, c, 0.0),
                Vec3::unit_z(),
            );
            assert_mat3_entrywise_close(r3, embedded, 5e-16);
        }

        /// The rotation axis is (approximately) fixed by the rotation.
        /// R's entries err ≤ ~10·EPSILON absolute (see the orthogonality
        /// budget) against the exact rotation fixing the *exact*
        /// normalized axis; applying R to the axis (components ≤ m) adds
        /// matrix-vector roundings of order EPSILON·m. Budget ≈
        /// 3·10·EPSILON·m + 4·EPSILON·m ≈ 8e-15·m; asserted at 1e-12·m
        /// (two orders of slack — the normalization error of the axis
        /// enters both sides and mostly cancels, but is not modeled).
        #[test]
        fn rotation_fixes_its_axis(axis in vec3(), theta in angle()) {
            let r = Mat3::rotation_about(axis, theta);
            let ra = r * axis;
            let m = axis.norm_inf();
            prop_assert!((ra.x - axis.x).abs() <= 1e-12 * m);
            prop_assert!((ra.y - axis.y).abs() <= 1e-12 * m);
            prop_assert!((ra.z - axis.z).abs() <= 1e-12 * m);
        }

        /// Rotations compose associatively with application only up to
        /// reassociation rounding: (a·b)·v regroups the sum
        /// Σⱼ aᵢⱼ (Σₖ bⱼₖ vₖ) — same terms, different association — so
        /// bounded, never bit-exact, is the honest assertion. For unit
        /// rows/columns and |v| ≤ m the regrouped sums differ by
        /// ≤ ~10·EPSILON·m ≈ 2.2e-15·m; asserted at 1e-12·m.
        #[test]
        fn mat_mul_composes_with_application(
            ax1 in vec3(), th1 in angle(),
            ax2 in vec3(), th2 in angle(),
            v in vec3(),
        ) {
            let a = Mat3::rotation_about(ax1, th1);
            let b = Mat3::rotation_about(ax2, th2);
            let lhs = (a * b) * v;
            let rhs = a * (b * v);
            let m = v.norm_inf();
            prop_assert!((lhs.x - rhs.x).abs() <= 1e-12 * m);
            prop_assert!((lhs.y - rhs.y).abs() <= 1e-12 * m);
            prop_assert!((lhs.z - rhs.z).abs() <= 1e-12 * m);
        }

        /// Well-conditioned inverse: for a rotation, inverse ≈ transpose.
        /// The adjugate of a near-orthonormal matrix is its transpose up
        /// to entry errors of order EPSILON, and det ≈ 1 within ~2e-13
        /// (budget above), so entries agree within ~1e-13; asserted at
        /// 1e-12.
        #[test]
        fn rotation_inverse_is_transpose_within_bound(axis in vec3(), theta in angle()) {
            let r = Mat3::rotation_about(axis, theta);
            assert_mat3_entrywise_close(r.inverse(), r.transpose(), 1e-12);
        }
    }

    /// The stored form is COLUMN-major: each inner array is a column.
    /// A row-major reading would put `4.0` at `c0.y` rather than
    /// `c1.x`, and a column swap in `cols` would misplace `c1`.
    #[test]
    fn cols_array_doors_are_column_major_and_round_trip() {
        let stored = [[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]];
        let m = Mat3::from_cols_array(stored);
        assert_eq!(
            (m.c0.x, m.c0.y, m.c1.x, m.c2.z),
            (1.0, 2.0, 4.0, 9.0),
            "from_cols_array reads columns"
        );
        let [c0, c1, c2] = m.cols();
        assert!(
            [c0, c1, c2]
                .iter()
                .zip(stored)
                .all(|(c, s)| c.equals_exactly(Vec3::from_array(s))),
            "cols order"
        );
        assert_eq!(
            m.to_cols_array(),
            stored,
            "to_cols_array inverts from_cols_array"
        );
        // Applying the matrix to e₂ reads the second column — the
        // stored layout agrees with the map's own meaning.
        assert_eq!(
            (m * Vec3::unit_y()).to_array(),
            stored[1],
            "second column is the image of e₂"
        );
    }
}
