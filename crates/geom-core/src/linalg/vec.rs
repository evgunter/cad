//! Vectors of the 2-D/3-D linear (tangent) spaces.
//!
//! See the [module docs](super) for the affine/linear split: these are the
//! tangent-side types — displacements, directions, normals — the things
//! that add, negate, and scale. Locations are [`super::Point2`] /
//! [`super::Point3`].

use core::convert::Infallible;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::real::{Real, is_finite_length, is_underflowed_length, is_zero_length, pow2};
use crate::spline::SpanLocate;

/// A vector of the 2-D linear (tangent) space.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Vec2<T: Real> {
    /// The x component.
    pub x: T,
    /// The y component.
    pub y: T,
}

/// A vector of the 3-D linear (tangent) space.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Vec3<T: Real> {
    /// The x component.
    pub x: T,
    /// The y component.
    pub y: T,
    /// The z component.
    pub z: T,
}

/// The exact power of two [`Vec3::normalize`], [`Vec2::normalize`] and
/// [`Vec3::orthonormal_basis`] scale by before taking the norm, given
/// the vector's largest `|component|` `w` ([`Vec3::norm_witness`]).
///
/// | `w` | scale | scaled `w` |
/// |---|---|---|
/// | `[2⁷⁶⁷, ∞]`, or poison | `2⁻⁶⁰⁰` | `[2¹⁶⁷, 2⁴²⁴)` |
/// | `[2⁵¹¹, 2⁷⁶⁷)` | `2⁻²⁵⁶` | `[2²⁵⁵, 2⁵¹¹)` |
/// | `(2⁻⁵¹¹, 2⁵¹¹)` | none (`None`) | — |
/// | `(2⁻⁷⁶⁷, 2⁻⁵¹¹]` | `2²⁵⁶` | `(2⁻⁵¹¹, 2⁻²⁵⁵]` |
/// | `[0, 2⁻⁷⁶⁷]` | `2⁶⁰⁰` | `[2⁻⁴⁷⁴, 2⁻¹⁶⁷]` |
///
/// The unscaled spelling is kept exactly where `w²` is a normal number
/// and `3w²` is finite, so no bit moves there. Outside it a finite,
/// nonzero `w` scales into `[2¹⁶⁷, 2⁵¹¹)` or `(2⁻⁵¹¹, 2⁻¹⁶⁷]`, where the
/// same holds.
/// Scaling up is exact. Scaling down by `2⁻ˢ` keeps `s ≤ log₂ w`, so a
/// component `c` whose unit-vector entry `c/‖v‖` is a normal number
/// (`c ≥ 2⁻¹⁰²²·w`) scales to at least `2⁻¹⁰²²` and stays exact: the
/// only bits the prescale can drop are of entries that are themselves
/// below the normal range.
///
/// Each cut is a [`Real::is_bounded`] read of the witness or its
/// reciprocal times a power of two, which overflows exactly at the cut
/// (`w·2⁵¹³` at `w ≥ 2⁵¹¹`, `(1/w)·2⁵¹³` at `w ≤ 2⁻⁵¹¹`, `2²⁵⁷` for the
/// outer cuts; `1/0` is `∞`, so the zero vector takes the last arm and
/// poisons through `0/0`). These are reads of the representation, not
/// sign decisions. Every arm computes the same real function, so the
/// read picks a spelling and never a value. At the interval scalar the
/// high cuts read the upper end and the low cuts the lower end, and any
/// arm encloses the truth; one enclosure that spans more than about
/// `2⁵¹⁰` of magnitude fits no arm and comes back wide (`[1e-300, 1]`
/// loses the sign of its lower end, which the unscaled spelling kept).
/// At the dual scalar the tangent is scaled with the value, so in a
/// scaled arm a tangent past `2¹⁰²⁴⁻ˢ` overflows; those arms are where
/// the unscaled value channel was already out of the format.
fn normalizing_scale<T: Real>(w: T) -> Option<f64> {
    let overflows = |x: T, e: i32| !x.scale_pow2(pow2(e)).is_bounded();
    if overflows(w, 513) {
        Some(if overflows(w, 257) {
            pow2(-600)
        } else {
            pow2(-256)
        })
    } else if overflows(T::one() / w, 513) {
        Some(if overflows(T::one() / w, 257) {
            pow2(600)
        } else {
            pow2(256)
        })
    } else {
        None
    }
}

/// **The one prescale**: `v` brought into the squares' range by
/// [`normalizing_scale`]'s exact power of two of its largest
/// `|component|` `witness`, with that power; `v` itself and `None` where
/// it is already in range. Every reading that rescales a vector before
/// its norm reads it here.
fn prescaled<T: Real, V: Prescale<T>>(v: V, witness: T) -> (V, Option<f64>) {
    match normalizing_scale(witness) {
        None => (v, None),
        Some(k) => (v.scale_pow2(k), Some(k)),
    }
}

/// The reads [`prescaled`] and the direction-and-length readings make of
/// a vector, so both dimensions share one body.
trait Prescale<T: Real>: Copy + Div<T, Output = Self> {
    fn witness(self) -> T;
    fn scale_pow2(self, k: f64) -> Self;
    fn length(self) -> T;
}

impl<T: Real> Prescale<T> for Vec2<T> {
    fn witness(self) -> T {
        self.norm_witness()
    }
    fn scale_pow2(self, k: f64) -> Self {
        self.map(|c| c.scale_pow2(k))
    }
    fn length(self) -> T {
        self.norm()
    }
}

impl<T: Real> Prescale<T> for Vec3<T> {
    fn witness(self) -> T {
        self.norm_witness()
    }
    fn scale_pow2(self, k: f64) -> Self {
        self.map(|c| c.scale_pow2(k))
    }
    fn length(self) -> T {
        self.norm()
    }
}

/// **Where a vector's length leaves the format**: the one rule a door
/// that refuses a direction or a length reads, through
/// [`Vec3::checked_direction_and_length`] or
/// [`Vec2::checked_direction_and_length`]. Both are of the vector's
/// PLAIN norm, the one [`Vec3::norm`] spells, read against its largest
/// component ([`Vec3::norm_witness`]). The zero vector is neither: a
/// length of exactly `0` is the door's own degeneracy question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthOutOfFormat {
    /// The plain norm overflowed or is poison ([`is_finite_length`]).
    NonFinite,
    /// The plain norm underflowed to zero for a vector with a nonzero
    /// component ([`is_underflowed_length`]).
    Underflowed,
}

/// `(direction, length)` through the one prescale.
fn direction_and_length<T: Real, V: Prescale<T>>(v: V) -> (V, T) {
    let (scaled, k) = prescaled(v, v.witness());
    let n = scaled.length();
    (scaled / n, unscaled(n, k))
}

/// The prescaled norm `n` scaled back by the power `k` it was read at.
fn unscaled<T: Real>(n: T, k: Option<f64>) -> T {
    k.map_or(n, |k| n.scale_pow2(k.recip()))
}

/// **Why a vector names no direction**: its length leaves the format,
/// or it may be the zero vector. The refusal of
/// [`Vec3::checked_direction`], [`Vec3::checked_nonzero_length`] and
/// their 2-D twins, so a door that needs a direction asks the zero
/// question at the home rather than restating it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoDirection {
    /// The length leaves the format ([`LengthOutOfFormat`]).
    OutOfFormat(LengthOutOfFormat),
    /// The vector may be the zero vector, as a structure decision (C6,
    /// [`crate::structure_nonzero`] read of the length, its one home): at a
    /// point scalar every component is zero ([`is_zero_length`]); at the
    /// interval scalar the length's enclosure holds zero, so some vector
    /// it stands for has no direction, and a direction read from it
    /// would be unbounded.
    Zero,
}

impl From<LengthOutOfFormat> for NoDirection {
    fn from(e: LengthOutOfFormat) -> Self {
        Self::OutOfFormat(e)
    }
}

/// A vector read through the one prescale, past the out-of-format rule.
struct Checked<V, T> {
    scaled: V,
    norm: T,
    power: Option<f64>,
    zero: bool,
}

impl<T: Real, V: Prescale<T>> Checked<V, T> {
    fn direction(&self) -> V {
        self.scaled / self.norm
    }

    fn length(&self) -> T {
        unscaled(self.norm, self.power)
    }

    /// The vector less one that may be zero: the zero vector, or (at the
    /// interval scalar) a length whose enclosure holds zero, the C6
    /// structure decision of [`crate::structure_nonzero`], read on the
    /// prescaled norm, which no range flushes.
    fn nonzero(self) -> Result<Self, NoDirection>
    where
        T: SpanLocate,
    {
        if self.zero || !crate::structure_nonzero(self.norm) {
            Err(NoDirection::Zero)
        } else {
            Ok(self)
        }
    }
}

/// `v` through the one prescale, or the rule's refusal. Inside the
/// range the prescale is the identity, so the norm it reads IS the
/// plain norm and is read once; past it the rule reads the plain norm
/// itself.
fn checked<T: Real, V: Prescale<T>>(v: V) -> Result<Checked<V, T>, LengthOutOfFormat> {
    let witness = v.witness();
    let (scaled, power) = prescaled(v, witness);
    let norm = scaled.length();
    let plain = if power.is_none() { norm } else { v.length() };
    if !is_finite_length(plain) {
        Err(LengthOutOfFormat::NonFinite)
    } else if is_underflowed_length(plain, witness) {
        Err(LengthOutOfFormat::Underflowed)
    } else {
        Ok(Checked {
            scaled,
            norm,
            power,
            zero: is_zero_length(plain, witness),
        })
    }
}

impl<T: SpanLocate> Vec2<T> {
    /// [`checked_direction_and_length`](Self::checked_direction_and_length)
    /// that also refuses a vector that may be the zero vector: the door
    /// for a site that needs a direction, so no caller restates the zero
    /// question. At the interval scalar "may be" is the structure
    /// decision ([`NoDirection::Zero`]): a length whose enclosure holds
    /// zero is refused, never read into an unbounded direction.
    ///
    /// # Errors
    ///
    /// [`NoDirection::OutOfFormat`] as
    /// [`checked_direction_and_length`](Self::checked_direction_and_length),
    /// [`NoDirection::Zero`] for a vector that may be the zero vector.
    pub fn checked_direction(self) -> Result<(Self, T), NoDirection> {
        let c = checked(self)?.nonzero()?;
        Ok((c.direction(), c.length()))
    }

    /// The length half of [`checked_direction`](Self::checked_direction),
    /// for a door that refuses a zero or out-of-format vector and reads
    /// only its length.
    ///
    /// # Errors
    ///
    /// As [`checked_direction`](Self::checked_direction).
    pub fn checked_nonzero_length(self) -> Result<T, NoDirection> {
        Ok(checked(self)?.nonzero()?.length())
    }
}

impl<T: Real> Vec2<T> {
    /// **This vector's length less a locus's radius**
    /// ([`crate::radius_gap`], which says what it claims and where), at
    /// this vector's own [`Self::norm`].
    pub fn radius_gap(self, radius: T) -> T {
        crate::radius_gap(self.norm(), radius)
    }

    /// Builds a vector from its components. A `const fn` (the doctest
    /// at [`super::Point3::new`] reads a constant of each of the four
    /// types).
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// The vector whose components are `[x, y]`, in that order — the
    /// stored array form read as geometry. Destructures; no indexing.
    pub const fn from_array(a: [T; 2]) -> Self {
        let [x, y] = a;
        Self::new(x, y)
    }

    /// The components as `[x, y]` — the inverse of
    /// [`Self::from_array`], bit for bit. Binds every field by pattern,
    /// so a component added to this type is an E0027 here rather than
    /// a value silently left out of the array.
    pub const fn to_array(self) -> [T; 2] {
        let Self { x, y } = self;
        [x, y]
    }

    /// The same vector read at another scalar: `f` applied to each
    /// component, in `x, y` order. A structural map — no arithmetic,
    /// so it is exact whenever `f` is (`Real::from_f64`,
    /// `Dual::constant`).
    ///
    /// Lifting an `f64` vector into a lane is `v.map(T::from_f64)`,
    /// here and on the 3-D type.
    #[must_use]
    pub fn map<U: Real>(self, f: impl Fn(T) -> U) -> Vec2<U> {
        Vec2::new(f(self.x), f(self.y))
    }

    /// The zero vector (the additive identity).
    pub fn zero() -> Self {
        Self::new(T::zero(), T::zero())
    }

    /// The first standard basis vector, (1, 0).
    pub fn unit_x() -> Self {
        Self::new(T::one(), T::zero())
    }

    /// The second standard basis vector, (0, 1).
    pub fn unit_y() -> Self {
        Self::new(T::zero(), T::one())
    }

    /// The dot product, evaluated exactly as `(x·x′) + (y·y′)` — one
    /// product per component, one addition; the association is fixed (D9).
    /// Swapping the arguments commutes each product and leaves the
    /// summation order unchanged, so `a.dot(b)` and `b.dot(a)` are
    /// bit-identical at every scalar whose `Mul` and `Add` are bitwise
    /// commutative — see [`Vec3::dot`] for which scalars that is, and
    /// which one it is not pinned for.
    pub fn dot(self, rhs: Self) -> T {
        self.x * rhs.x + self.y * rhs.y
    }

    /// The perp-dot product `x·y′ − y·x′` (evaluated exactly in that fixed
    /// order) — the scalar 2-D analogue of the cross product: the signed
    /// area of the parallelogram spanned by `self` and `rhs`, positive when
    /// `rhs` lies counterclockwise of `self`. Equivalently: the dot of
    /// `self`'s +90° rotation (−y, x) with `rhs`.
    pub fn perp_dot(self, rhs: Self) -> T {
        self.x * rhs.y - self.y * rhs.x
    }

    /// The squared Euclidean norm: `x² + y²` via the tight square
    /// [`Real::powi`]`(2)` per component, in [`Vec2::dot`]'s fixed
    /// association order.
    ///
    /// Why `powi(2)` and not `self.dot(self)` (M2 PR 4): at `f64` and
    /// the dual value channel the two are bit-identical (`powi(2)` is
    /// one multiplication), but at the interval scalar plain
    /// multiplication of a zero-straddling enclosure by *itself* yields
    /// a spurious negative lower bound (the product does not know its
    /// factors are one variable), and the downstream `sqrt` then
    /// degrades the decoration to the poison channel — so the
    /// `norm`/`distance` of any rounding-width difference would
    /// escalate. The tight square keeps every term's true range
    /// (non-negative), exactly the ratified `pown` rationale.
    pub fn norm_squared(self) -> T {
        self.x.powi(2) + self.y.powi(2)
    }

    /// The Euclidean norm, exactly `self.norm_squared().sqrt()` — no fused
    /// hypot (see `real.rs` on why fused conveniences are excluded).
    pub fn norm(self) -> T {
        self.norm_squared().sqrt()
    }

    /// The **witness** [`is_underflowed_length`]
    /// asks its question against: the largest `|component|`.
    ///
    /// That predicate's contract is that `witness` is the largest
    /// absolute component of the very vector whose norm it is handed,
    /// and **nothing in its signature enforces the pairing** — so the
    /// derivation is spelled here, once, rather than at each door. The
    /// norm brackets this value, `max|cᵢ| ≤ |v| ≤ √2·max|cᵢ|`, whenever
    /// the norm is computed rather than flushed to zero; that bracket is
    /// what makes the predicate's two ratios a decision rather than a
    /// threshold.
    ///
    /// It is [`norm_inf`](Self::norm_inf), named for that question: a
    /// door that wants the Euclidean length wants
    /// [`norm`](Self::norm), and the two are written on adjacent lines
    /// at every call site for that reason.
    pub fn norm_witness(self) -> T {
        self.norm_inf()
    }

    /// The max-abs norm (L∞, Chebyshev length): the largest
    /// `|component|`, folded `max(|x|, |y|)` through [`Real::max`], so
    /// a NaN component poisons the result rather than being dropped.
    ///
    /// **Not** [`interval::norm_sup`](crate::interval::norm_sup), which
    /// is a certified upper bound on the *Euclidean* norm. This value is
    /// up to √2 below the Euclidean length, so it is never a stand-in
    /// for that bound.
    pub fn norm_inf(self) -> T {
        self.x.abs().max(self.y.abs())
    }

    /// The unit vector in this direction: `self / self.norm()`, after an
    /// exact power-of-two prescale where the squares would leave the
    /// format ([`normalizing_scale`]). Wherever the largest component
    /// lies in `(2⁻⁵¹¹, 2⁵¹¹)` no prescale is applied and the body is
    /// exactly `self / self.norm()`, one division per component.
    /// Outside that range the result is this vector's direction, unit
    /// to rounding, at every finite magnitude, and drops no bit of an
    /// entry that is a normal number — `(1e200, 0)` normalizes to `(1, 0)`, not to
    /// the zero vector, and `(1e-170, 0)` to `(1, 0)`, not to `±∞`.
    ///
    /// **Total.** The zero vector yields all-NaN components (0/0), a
    /// poisoned input propagates poison, and an infinite component
    /// meets an infinite norm and yields NaN — per the crate's totality
    /// policy (`real.rs`): poison flows through values, and the
    /// predicate layer / residual certification is where it is caught.
    pub fn normalize(self) -> Self {
        self.direction_and_length().0
    }

    /// This vector scaled by the power of two its normalization reads it
    /// at ([`Vec2::normalize`]'s prescale): exact, the same direction,
    /// and squares that neither overflow nor underflow for any finite
    /// vector. For a formula that reads only a vector's direction.
    pub(crate) fn prescaled(self) -> Self {
        prescaled(self, self.norm_witness()).0
    }

    /// `(direction, length)`: [`normalize`](Self::normalize)'s unit
    /// vector beside this vector's Euclidean length, both read through
    /// the one prescale. Wherever the largest component lies in
    /// `(2⁻⁵¹¹, 2⁵¹¹)` it is exactly `(self / n, n)` with
    /// `n = self.norm()`, bit for bit. Outside that range the length is
    /// the prescaled norm scaled back by the same power of two, so it
    /// is finite wherever the true length is: `(1e200, 0)` has length
    /// `1e200`, not `∞`, and `(1e-170, 0)` has `1e-170`, not `0`. It is
    /// within 2 ulps of the true length there, not exact: where the
    /// largest component lies just above `2⁻⁷⁶⁷` the smaller components'
    /// squares go subnormal after the prescale.
    ///
    /// **Total.** The zero vector yields an all-NaN direction and the
    /// length `0`; an infinite component yields the length `∞`; poison
    /// propagates into both.
    pub fn direction_and_length(self) -> (Self, T) {
        direction_and_length(self)
    }

    /// [`direction_and_length`](Self::direction_and_length), or where
    /// this vector's length leaves the format ([`LengthOutOfFormat`]):
    /// the one door for a site that refuses such a vector, so the norm
    /// the rule reads and the length it returns are one read in range.
    /// The zero vector is `Ok` with an all-NaN direction and the length
    /// `0`, which is the caller's own question.
    ///
    /// # Errors
    ///
    /// [`LengthOutOfFormat::NonFinite`] where the plain norm overflowed
    /// or is poison, [`LengthOutOfFormat::Underflowed`] where it
    /// underflowed to zero.
    pub fn checked_direction_and_length(self) -> Result<(Self, T), LengthOutOfFormat> {
        checked(self).map(|c| (c.direction(), c.length()))
    }

    /// The length half of
    /// [`checked_direction_and_length`](Self::checked_direction_and_length),
    /// for a door that refuses such a vector and reads only its length.
    ///
    /// # Errors
    ///
    /// As [`checked_direction_and_length`](Self::checked_direction_and_length).
    pub fn checked_length(self) -> Result<T, LengthOutOfFormat> {
        checked(self).map(|c| c.length())
    }

    /// The componentwise minimum (bounding-box support). Inherits
    /// [`Real::min`]'s lattice-not-control-flow contract: ties keep
    /// `self`'s component, and **NaN propagates** per component — a
    /// poisoned coordinate poisons the bound rather than being silently
    /// dropped.
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y))
    }

    /// The componentwise maximum. Same contract as [`Vec2::min`]: ties
    /// keep `self`'s component, NaN propagates per component.
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y))
    }
}

impl<T: SpanLocate> Vec3<T> {
    /// [`checked_direction_and_length`](Self::checked_direction_and_length)
    /// that also refuses a vector that may be the zero vector: the door
    /// for a site that needs a direction, so no caller restates the zero
    /// question. At the interval scalar "may be" is the structure
    /// decision ([`NoDirection::Zero`]): a length whose enclosure holds
    /// zero is refused, never read into an unbounded direction.
    ///
    /// # Errors
    ///
    /// [`NoDirection::OutOfFormat`] as
    /// [`checked_direction_and_length`](Self::checked_direction_and_length),
    /// [`NoDirection::Zero`] for a vector that may be the zero vector.
    pub fn checked_direction(self) -> Result<(Self, T), NoDirection> {
        let c = checked(self)?.nonzero()?;
        Ok((c.direction(), c.length()))
    }

    /// The length half of [`checked_direction`](Self::checked_direction),
    /// for a door that refuses a zero or out-of-format vector and reads
    /// only its length.
    ///
    /// # Errors
    ///
    /// As [`checked_direction`](Self::checked_direction).
    pub fn checked_nonzero_length(self) -> Result<T, NoDirection> {
        Ok(checked(self)?.nonzero()?.length())
    }
}

impl<T: Real> Vec3<T> {
    /// **This vector's length less a locus's radius**
    /// ([`crate::radius_gap`], which says what it claims and where), at
    /// this vector's own [`Self::norm`].
    pub fn radius_gap(self, radius: T) -> T {
        crate::radius_gap(self.norm(), radius)
    }

    /// Builds a vector from its components. A `const fn` (the doctest
    /// at [`super::Point3::new`] reads a constant of each of the four
    /// types).
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }

    /// The vector whose components are `[x, y, z]`, in that order —
    /// the stored array form read as geometry. Destructures; no
    /// indexing.
    pub const fn from_array(a: [T; 3]) -> Self {
        let [x, y, z] = a;
        Self::new(x, y, z)
    }

    /// The components as `[x, y, z]` — the inverse of
    /// [`Self::from_array`], bit for bit. Binds every field by pattern,
    /// so a component added to this type is an E0027 here rather than
    /// a value silently left out of the array; the matrix and affine
    /// readouts reach the leaf through this door and inherit that.
    pub const fn to_array(self) -> [T; 3] {
        let Self { x, y, z } = self;
        [x, y, z]
    }

    /// The same vector read at another scalar: `f` applied to each
    /// component, in `x, y, z` order (see [`Vec2::map`]).
    ///
    /// ONE body with [`Self::try_map`]: this is that walk under an `f`
    /// that cannot refuse, so there is a single statement of which
    /// component goes where and the two directions cannot disagree
    /// about it.
    #[must_use]
    pub fn map<U: Real>(self, f: impl Fn(T) -> U) -> Vec3<U> {
        // An `f` that cannot refuse gives the error type `Infallible`,
        // discharged by matching the empty enum.
        self.try_map(|c| Ok::<U, Infallible>(f(c)))
            .unwrap_or_else(|never| match never {})
    }

    /// The same vector read at another scalar where the read may
    /// REFUSE: `f` applied to each component in `x, y, z` order, and
    /// the FIRST refusal returned — no component after it is
    /// consulted. Structural like [`Self::map`], which is this walk
    /// with an `f` that cannot refuse: no arithmetic, so exact
    /// whenever `f` is.
    ///
    /// # Errors
    ///
    /// Whatever `f` refuses with, at the first component it refuses
    /// on.
    pub fn try_map<U: Real, E>(self, f: impl Fn(T) -> Result<U, E>) -> Result<Vec3<U>, E> {
        Ok(Vec3::new(f(self.x)?, f(self.y)?, f(self.z)?))
    }

    /// The zero vector (the additive identity).
    pub fn zero() -> Self {
        Self::new(T::zero(), T::zero(), T::zero())
    }

    /// The first standard basis vector, (1, 0, 0).
    pub fn unit_x() -> Self {
        Self::new(T::one(), T::zero(), T::zero())
    }

    /// The second standard basis vector, (0, 1, 0).
    pub fn unit_y() -> Self {
        Self::new(T::zero(), T::one(), T::zero())
    }

    /// The third standard basis vector, (0, 0, 1).
    pub fn unit_z() -> Self {
        Self::new(T::zero(), T::zero(), T::one())
    }

    /// The dot product, evaluated exactly as `((x·x′) + (y·y′)) + (z·z′)`
    /// — the association is fixed (D9). Swapping the arguments commutes
    /// each componentwise product and permutes nothing in that sum, so
    /// `a.dot(b)` and `b.dot(a)` are bit-identical **at every scalar
    /// whose `Mul` and `Add` are themselves bitwise commutative**.
    ///
    /// Which scalars those are, stated rather than assumed: `f64` (IEEE
    /// `*` and `+` commute at every finite input, ±0 included; NaN
    /// payload propagation is unspecified) and the `f64`-carrier
    /// scalars over it, such as `k_stats::Probe`. The
    /// `dot_symmetry_bit_exact` proptest below pins it there, sampling
    /// `1.0e-3..1.0e3` — so 0, −0, inf and subnormals are covered by
    /// the argument, not by the proptest. It is **not** pinned for
    /// `Interval`, whose `Mul`/`Add` delegate to the enclosure backend:
    /// expected to hold, asserted nowhere in-tree. A caller relying on bit equality at an
    /// enclosure scalar owes that assertion.
    pub fn dot(self, rhs: Self) -> T {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// The cross product, each component evaluated exactly as the fixed
    /// two-product difference
    /// `(y·z′ − z·y′, z·x′ − x·z′, x·y′ − y·x′)`.
    ///
    /// Antisymmetry holds up to the sign of zero: IEEE negation of a
    /// rounded difference is exact (`fl(u − w) = −fl(w − u)` as values),
    /// so `a.cross(b)` and `−b.cross(a)` are value-equal componentwise,
    /// differing at most in zero signs where products cancel exactly.
    pub fn cross(self, rhs: Self) -> Self {
        Self::new(
            self.y * rhs.z - self.z * rhs.y,
            self.z * rhs.x - self.x * rhs.z,
            self.x * rhs.y - self.y * rhs.x,
        )
    }

    /// The squared Euclidean norm: `x² + y² + z²` via the tight square
    /// [`Real::powi`]`(2)` per component, in [`Vec3::dot`]'s fixed
    /// association order. See [`Vec2::norm_squared`] for why the tight
    /// square replaces `self.dot(self)` (bit-identical at `f64` and the
    /// dual value channel; interval-lane decoration honesty — M2 PR 4).
    pub fn norm_squared(self) -> T {
        self.x.powi(2) + self.y.powi(2) + self.z.powi(2)
    }

    /// The Euclidean norm, exactly `self.norm_squared().sqrt()` — no fused
    /// hypot (see `real.rs` on why fused conveniences are excluded).
    pub fn norm(self) -> T {
        self.norm_squared().sqrt()
    }

    /// The **witness** [`is_underflowed_length`]
    /// asks its question against: the largest `|component|`.
    ///
    /// That predicate's contract is that `witness` is the largest
    /// absolute component of the very vector whose norm it is handed,
    /// and **nothing in its signature enforces the pairing** — so the
    /// derivation is spelled here, once, rather than at each door. The
    /// norm brackets this value, `max|cᵢ| ≤ |v| ≤ √3·max|cᵢ|`, whenever
    /// the norm is computed rather than flushed to zero; that bracket is
    /// what makes the predicate's two ratios a decision rather than a
    /// threshold.
    ///
    /// It is [`norm_inf`](Self::norm_inf), named for that question: a
    /// door that wants the Euclidean length wants
    /// [`norm`](Self::norm), and the two are written on adjacent lines
    /// at every call site for that reason.
    pub fn norm_witness(self) -> T {
        self.norm_inf()
    }

    /// The max-abs norm (L∞, Chebyshev length): the largest
    /// `|component|`, folded `max(max(|x|, |y|), |z|)` through
    /// [`Real::max`], so a NaN component poisons the result rather than
    /// being dropped. `(p − q).norm_inf()` is the Chebyshev distance
    /// between two points.
    ///
    /// **Not** [`interval::norm_sup`](crate::interval::norm_sup), which
    /// is a certified upper bound on the *Euclidean* norm. This value is
    /// up to √3 below the Euclidean length, so it is never a stand-in
    /// for that bound.
    pub fn norm_inf(self) -> T {
        self.x.abs().max(self.y.abs()).max(self.z.abs())
    }

    /// The unit vector in this direction: `self / self.norm()`, after an
    /// exact power-of-two prescale where the squares would leave the
    /// format ([`normalizing_scale`]). Wherever the largest component
    /// lies in `(2⁻⁵¹¹, 2⁵¹¹)` no prescale is applied and the body is
    /// exactly `self / self.norm()`, one division per component.
    /// Outside that range the result is this vector's direction, unit
    /// to rounding, at every finite magnitude, and drops no bit of an
    /// entry that is a normal number — an axis `(1e160, 1, 1)` normalizes to
    /// `(1, 1e-160, 1e-160)`, not to the zero vector, and
    /// `(1e-170, 0, 0)` to `(1, 0, 0)`, not to `(±∞, NaN, NaN)`.
    ///
    /// **Total.** The zero vector yields all-NaN components (0/0), a
    /// poisoned input propagates poison, and an infinite component
    /// meets an infinite norm and yields NaN — per the crate's totality
    /// policy (`real.rs`).
    pub fn normalize(self) -> Self {
        self.direction_and_length().0
    }

    /// `(direction, length)`: [`normalize`](Self::normalize)'s unit
    /// vector beside this vector's Euclidean length, both read through
    /// the one prescale. Wherever the largest component lies in
    /// `(2⁻⁵¹¹, 2⁵¹¹)` it is exactly `(self / n, n)` with
    /// `n = self.norm()`, bit for bit. Outside that range the length is
    /// the prescaled norm scaled back by the same power of two, so it
    /// is finite wherever the true length is: `(1e200, 0, 0)` has length
    /// `1e200`, not `∞`, and `(1e-170, 0, 0)` has `1e-170`, not `0`. It
    /// is within 2 ulps of the true length there, not exact: where the
    /// largest component lies just above `2⁻⁷⁶⁷` the smaller components'
    /// squares go subnormal after the prescale.
    ///
    /// **Total.** The zero vector yields an all-NaN direction and the
    /// length `0`; an infinite component yields the length `∞`; poison
    /// propagates into both.
    pub fn direction_and_length(self) -> (Self, T) {
        if std::env::var("BF_MINT").is_ok() {
            let w = |x: T| x.told_reading().ends().is_some_and(|(l, h)| h - l > 1e-6);
            let (d, _) = direction_and_length(self);
            if w(d.x) || w(d.y) || w(d.z) {
                let bt = std::backtrace::Backtrace::force_capture().to_string();
                let f: Vec<&str> = bt.lines().map(str::trim).filter(|l| l.starts_with("at ") && l.contains("crates/") || l.starts_with("at src") || l.starts_with("at ../")).take(14).collect();
                println!("MINT {self:?} -> {d:?} @@ {}", f.join(" "));
            }
        }
        if std::env::var("BF_G").is_ok() {
            let z = [self.x, self.y, self.z].map(crate::real::is_exact_zero);
            let way = |x: T| x.select_le_zero(-T::one(), T::one());
            let o = T::zero();
            match z {
                [false, true, true] if !self.x.told_reading().ends().is_none() => return (Self::new(way(self.x), o, o), self.x.abs()),
                [true, false, true] if !self.y.told_reading().ends().is_none() => return (Self::new(o, way(self.y), o), self.y.abs()),
                [true, true, false] if !self.z.told_reading().ends().is_none() => return (Self::new(o, o, way(self.z)), self.z.abs()),
                _ => {}
            }
        }
        direction_and_length(self)
    }

    /// [`direction_and_length`](Self::direction_and_length), or where
    /// this vector's length leaves the format ([`LengthOutOfFormat`]):
    /// the one door for a site that refuses such a vector, so the norm
    /// the rule reads and the length it returns are one read in range.
    /// The zero vector is `Ok` with an all-NaN direction and the length
    /// `0`, which is the caller's own question.
    ///
    /// # Errors
    ///
    /// [`LengthOutOfFormat::NonFinite`] where the plain norm overflowed
    /// or is poison, [`LengthOutOfFormat::Underflowed`] where it
    /// underflowed to zero.
    pub fn checked_direction_and_length(self) -> Result<(Self, T), LengthOutOfFormat> {
        checked(self).map(|c| (c.direction(), c.length()))
    }

    /// The length half of
    /// [`checked_direction_and_length`](Self::checked_direction_and_length),
    /// for a door that refuses such a vector and reads only its length.
    ///
    /// # Errors
    ///
    /// As [`checked_direction_and_length`](Self::checked_direction_and_length).
    pub fn checked_length(self) -> Result<T, LengthOutOfFormat> {
        checked(self).map(|c| c.length())
    }

    /// The componentwise minimum (bounding-box support). Inherits
    /// [`Real::min`]'s lattice-not-control-flow contract: ties keep
    /// `self`'s component, and **NaN propagates** per component — a
    /// poisoned coordinate poisons the bound rather than being silently
    /// dropped.
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y), self.z.min(rhs.z))
    }

    /// The componentwise maximum. Same contract as [`Vec3::min`]: ties
    /// keep `self`'s component, NaN propagates per component.
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y), self.z.max(rhs.z))
    }

    /// The orthogonal projection of `self` onto the line spanned by
    /// `onto`, evaluated exactly as
    /// `onto * (self.dot(onto) / onto.norm_squared())` — the dot and the
    /// squared norm in their fixed associations, **one** scalar division,
    /// then the componentwise scale, in that order (D9).
    ///
    /// The association is part of the contract (the M2 watchlist's D9
    /// hazard): call sites must use this method — never re-derive
    /// `(v·n/n·n)·n` with their own grouping, which rounds differently.
    /// `onto` need not be unit (the quotient normalizes); for a *known*
    /// unit `onto` the division still happens, deliberately — one code
    /// path, one rounding story.
    ///
    /// **Total.** A zero (or poisoned) `onto` yields all-poison
    /// components through the 0/0 division, per the crate's totality
    /// policy. Components of `onto` beyond ~1e154 overflow
    /// `norm_squared` to ∞, collapsing the coefficient — and hence the
    /// projection — to a silent zero (∞ is not f64 poison); the
    /// symmetric underflow end blows it up instead. Both bands are far
    /// outside the session box (D4 ¶4); unlike [`Vec3::normalize`],
    /// nothing prescales here (`work/frame/
    /// project-and-reject-collapse-past-the-squares-range`).
    pub fn project_onto(self, onto: Self) -> Self {
        onto * (self.dot(onto) / onto.norm_squared())
    }

    /// The orthogonal rejection of `self` from the line spanned by
    /// `onto`: the triple product `(onto × self) × onto / |onto|²`.
    ///
    /// The association is part of the contract, exactly as it is for
    /// [`Vec3::project_onto`] (the M2 watchlist's D9 hazard). Order:
    /// `onto.cross(self)` first, in [`Vec3::cross`]'s own association;
    /// that crossed with `onto`; then **one division per component** by
    /// [`Vec3::norm_squared`]. Call sites must use this method, never
    /// re-derive a rejection with their own grouping.
    ///
    /// **`self` is mentioned once — and `onto` is amplified.** That is
    /// the whole trade, and both halves are load-bearing:
    ///
    /// - **The gain, on `self`.** `self − self.project_onto(onto)` is
    ///   the same vector over the reals but names `self` twice, so at an
    ///   enclosure scalar it charges about `2·width(self)` to the
    ///   components ALONG `onto`, where the rejection does not depend on
    ///   `self` at all and its true width is zero. The triple product
    ///   charges nothing there: rejecting an enclosure of half-width
    ///   1e-9 from `+z` gives a `z` component of width exactly zero
    ///   rather than 4e-9. Per component, over the corpus in
    ///   `geom-core/tests/props1_evidence.rs`, an exact `onto` against a
    ///   `self` carrying width narrows by 0.95× to 4× plus seven
    ///   components that become exactly zero.
    /// - **The cost, on `onto`.** `onto` is named three times here as it
    ///   was three times before, but two of those mentions are now cross
    ///   products rather than one scalar quotient, so a `self`-shaped
    ///   width in `onto` is AMPLIFIED rather than merely repeated. Where
    ///   `onto` itself carries width the shipped rejection is up to
    ///   **34× wider** than the subtractive spelling on that corpus, and
    ///   a randomized sweep with a zero-straddling `onto` component
    ///   reaches 1022×.
    ///
    /// **So `onto` is expected to be an exact or narrow direction**, and
    /// a wide `onto` is the case where the subtractive spelling was the
    /// tighter one. That is the shape every caller in this kernel has —
    /// a stored axis or a unit normal as `onto`, a computed and often
    /// wide vector as `self` — which is why the trade is taken this way
    /// round. At `f64` an exactly parallel pair rejects to exactly the
    /// zero vector.
    ///
    /// # The two rounding claims, measured
    ///
    /// One metric throughout: **ulps of the vector's largest
    /// component**, so a 100 m coordinate and a 1 mm coordinate are held
    /// to the same absolute scale. Measured in
    /// `geom-core/tests/props1_evidence.rs` and, adversarially, in
    /// `props1_review_rows.rs`.
    ///
    /// - **Orthogonal to `onto`**: `|reject · onto|` is at most
    ///   **3.5e-17** of `|self|·|onto|` on that corpus. The cross
    ///   products put the result in the plane through the origin normal
    ///   to `onto` by construction, so this is a property of the
    ///   spelling and not of the inputs.
    /// - **`project + reject` returns `self`** to within **4 ulps** of
    ///   the largest component — 1 ulp on the corpus, 4 over 200 000
    ///   adversarial pairs (near-parallel, near-orthogonal, magnitudes
    ///   from 1e-8 to 1e8). Judged per component instead, the same sweep
    ///   reaches 65536 ulps of a component that is itself near zero,
    ///   which is why the metric is stated. A caller who needs the split
    ///   to re-sum bit-exactly must keep `self` and subtract rather than
    ///   adding the two halves back.
    ///
    /// **Total.** A zero (or poisoned) `onto` yields all-poison
    /// components through the 0/0 division. The overflow and underflow
    /// bands are NOT [`Vec3::project_onto`]'s: that method's numerator
    /// is `self.dot(onto)`, this one's is `(onto × self) × onto`, which
    /// scales as `|onto|²·|self|` and therefore leaves the finite range
    /// sooner from both ends. `onto` near 1e150 with `|self|` near 1e20
    /// overflows the numerator to `±∞` and returns infinities where the
    /// subtractive spelling was exact; `onto` below ~1e-140 pushes the
    /// numerator into the subnormals and then to zero, so a `self`
    /// entirely orthogonal to `onto` rejects to a silent exact zero.
    /// Both bands are far outside the session box (D4 ¶4), nothing
    /// prescales here as [`Vec3::normalize`] does (`work/frame/
    /// project-and-reject-collapse-past-the-squares-range`), and both
    /// are pinned in `props1_review_rows.rs`.
    pub fn reject_from(self, onto: Self) -> Self {
        onto.cross(self).cross(onto) / onto.norm_squared()
    }

    /// An orthonormal basis completing `self` (a **unit** vector) to a
    /// right-handed frame: returns `(b1, b2)` with `(b1, b2, self)`
    /// orthonormal and right-handed (`b1 × b2 = self` up to rounding).
    ///
    /// **The construction.** Cross the normal `n = self` with a world
    /// axis chosen by one comparison on `n`'s own components, and divide
    /// each candidate by its own length:
    ///
    /// ```text
    /// s   = min(‖n‖, max|n_i|)         // the scale the floors are in
    /// v_y = ( n.z, 0, −n.x)            c_y = v_y / max(|v_y|, s/4)
    /// v_z = (−n.y, n.x, 0 )            c_z = v_z / max(|v_z|, s/2)
    /// b1  = select(|n.z| − max(|n.x|, |n.y|)/2, c_z, c_y)  // ties → e_z
    /// b2  = n × b1
    /// ```
    ///
    /// `b1 × b2 = b1 × (n × b1) = n·(b1·b1) − b1·(b1·n) = n` exactly in
    /// ℝ, so the frame is right-handed by construction rather than by a
    /// sign convention, and **no sign is transferred anywhere**:
    /// [`Real::copysign`]'s enclosure arm must hull at any
    /// zero-containing sign, so a construction whose seam runs through
    /// the equator hulls the frame of every vertical wall. The
    /// comparison is an order on the normal's own components against
    /// each other — scale-invariant, unable to overflow, and exact at
    /// every scalar because its one constant, `1/2`, is dyadic (D9). A
    /// vertical wall `n = (c, s, 0)` takes `e_z` and gets
    /// `b1 = (−s, c, 0)`, horizontal in the plane, with `b2 = e_z`, up;
    /// a horizontal cap `n = ±e_z` takes `e_y` and gets `b1 = ±e_x`,
    /// `b2 = e_y`.
    ///
    /// **Conditioning.** On the `e_z` arm
    /// `|n.z| ≤ max(|n.x|, |n.y|)/2 ≤ |v_z|/2`, so
    /// `‖n‖² ≤ 1.25·|v_z|²` and `|v_z| > 0.894‖n‖`; on the `e_y` arm
    /// `max(|n.x|, |n.y|) < 2|n.z|`, so `‖n‖² < 9·n.z² ≤ 9·|v_y|²` and
    /// `|v_y| > ‖n‖/3`. The division is therefore well conditioned at
    /// every direction, unit or not, and in particular at the equator
    /// `n.z = 0` where every vertical wall lives. **The `max` in each
    /// denominator is that floor rounded down to a dyadic**
    /// (`s/2 < 0.894‖n‖` and `s/4 < ‖n‖/3`, since `s ≤ ‖n‖`): wherever
    /// an arm is READ its own length is at or above its floor, so the
    /// `max` is that length and the `f64` value is `v/|v|` exactly.
    /// What the floor changes is the ENCLOSURE over a box where a
    /// candidate's length reaches zero.
    ///
    /// **The scale `s` is `min(‖n‖, max|n_i|)`** — the norm and its own
    /// witness ([`Vec3::norm_witness`]), which bracket each other
    /// within `√3` wherever both are computed. Both are taken of `n`
    /// after [`Vec3::normalize`]'s power-of-two prescale
    /// ([`normalizing_scale`]): none where the largest component lies
    /// in `(2⁻⁵¹¹, 2⁵¹¹)`, so no bit of the frame moves there, and
    /// outside it every square stays in the format and no normal entry
    /// of `b1` loses a bit. `b2` is crossed with the unscaled `n`, so it
    /// carries `‖n‖` as before.
    ///
    /// **Boundedness — unbounded only where the box contains the ZERO
    /// VECTOR** (DL6), or where one enclosure's witness spans more
    /// magnitude than one prescale can bring into the format
    /// ([`normalizing_scale`]'s interval note). A denominator's lower bound is zero only when `s`'s is,
    /// and `s`'s is zero exactly when every component of `n` encloses
    /// zero — a box holding the vector that names no direction — or
    /// when the squared norm flushed to zero. Everywhere else both candidates are bounded, so the
    /// answer is bounded whether the comparison decides or hulls, and a
    /// box that straddles the seam with `n.x` and `n.y` both enclosing
    /// zero — where `|v_z|` reaches zero while the box still holds only
    /// directions — is answered through the floor rather than by a
    /// division by an enclosure of zero. The subdivision driver then
    /// splits a wide frame instead of meeting an unbounded one. Sound,
    /// because at every point where an arm is read its length is at or
    /// above the floor, so the `max` encloses that point's length.
    ///
    /// **The seam, named honestly.** One discontinuity must exist (no
    /// continuous global frame on the sphere — hairy ball). Here it is
    /// the set `|n.z| = max(|n.x|, |n.y|)/2`, which is not a cone: its
    /// elevation runs from `atan(1/(2√2)) ≈ 19.47°` on the diagonal
    /// meridians `|n.x| = |n.y|` to `atan(1/2) ≈ 26.57°` on the
    /// meridians `n.x = 0` and `n.y = 0`. Crossing it turns the frame
    /// about `n` by a quarter turn where the two candidates are
    /// independent — and by a HALF TURN on the meridian `n.x = 0`,
    /// where `c_z = (−n.y, 0, 0)` and `c_y = (n.z, 0, 0)` are both
    /// along `±e_x`, antiparallel. **What is on that set matters more
    /// than that it exists**: no axis direction, no axis-aligned face,
    /// no wall, no cap, and no 30°, 45° or 60° chamfer or corner facet
    /// — a band of elevations between 19.5° and 26.6° that CAD geometry
    /// does not use, and 0 of the 817 planar faces of the three corpora
    /// sit on it. The ratio `1` would put the seam on the 45° class,
    /// which is exactly the chamfer family; an order over all three
    /// components — smallest magnitude wins — would put it through
    /// EVERY axis direction (two components tied at zero). So the pair
    /// is for scratch and input coordinates only, never a frame that is
    /// kept: a minted reference direction is a function of the inputs,
    /// not of the axes (D10 `[placement.frame]`), and a frame across a
    /// direction with no stated reference is a written frame turned
    /// onto it ([`RigidMotion::turned_onto`](super::RigidMotion::turned_onto);
    /// the doors are listed in [`frame`](super::frame)'s module docs).
    ///
    /// **The comparison is a value-level door**, [`Real::select_le_zero`],
    /// applied componentwise to the two candidates — three scalar calls
    /// on the SAME decision, so an undecided enclosure answers with the
    /// hull of the two candidate VECTORS rather than a box over three
    /// independent choices. Its tie-break keys on a value zero rather
    /// than on a zero's sign bit, which is what lets an enclosure decide
    /// it. **Each candidate is divided by its own length before the
    /// selection, not after it**: selecting first would divide the
    /// straddled hull — which can contain the zero vector — by its own
    /// length. At `f64` the two orderings are bit-identical, since
    /// exactly one candidate is read.
    ///
    /// **The unread candidate at an axis direction.** `v_z` is the zero
    /// vector exactly at `n = ±e_z`, `v_y` at `n = ±e_y`; there the
    /// floor carries the division and the candidate is a bounded,
    /// meaningless vector rather than poison. The comparison guarantees
    /// it is never the arm selected, at any magnitude, since each arm's
    /// condition is impossible where its own candidate vanishes.
    ///
    /// **Precondition (conventional, unchecked):** `self` is unit —
    /// same posture as unit-`dir` curve data; tier-3 certification owns
    /// the invariant. A non-unit input is still total and still exact
    /// in what it says: `b1` is unit and orthogonal to `n` whatever
    /// `‖n‖` is, `b2 = n × b1` carries `‖n‖`, and `b1 × b2 = n` — an
    /// ORTHOGONAL pair that is not orthonormal. A poisoned input
    /// propagates poison, and the zero vector — which names no
    /// direction — poisons through `0/0`.
    ///
    /// A caller holding the unit fact as a TYPE calls
    /// [`UnitVec3::orthonormal_basis`](super::UnitVec3::orthonormal_basis)
    /// instead; this bare door remains for the callers that normalize a
    /// carrier direction under the at-rest rule without deciding its
    /// length.
    pub fn orthonormal_basis(self) -> (Self, Self) {
        let zero = T::zero();
        let (n, _) = prescaled(self, self.norm_witness());
        let scale = n.norm().min(n.norm_witness());
        let vy = Self::new(n.z, zero, -n.x);
        let vz = Self::new(-n.y, n.x, zero);
        let cy = vy / vy.norm().max(scale * T::from_f64(0.25));
        let cz = vz / vz.norm().max(scale * T::from_f64(0.5));
        let d = n.z.abs() - n.x.abs().max(n.y.abs()) * T::from_f64(0.5);
        let b1 = Self::select(d, cz, cy);
        (b1, self.cross(b1))
    }

    /// This vector or its negation, whichever agrees with `like`: `self`
    /// scaled by `like · self`'s sign as an exact `±1`
    /// ([`Real::unit_sign`]). The one home of turning a direction —
    /// a cone's axis toward a ruling's nappe, an axis toward a reference —
    /// to agree with another.
    ///
    /// It transfers a sign, so it inherits `copysign`'s contract: an
    /// enclosure of `like · self` that holds a zero turns it by the hull
    /// `[−1, 1]`, and an `f64` zero by its sign bit.
    pub fn turned_toward(self, like: Self) -> Self {
        // copysign-mint: asked — Vec3::turned_toward, the one home of turning a direction to agree
        // with another (topo's cone apex reads its nappe axis and rulings through it)
        self * like.dot(self).unit_sign()
    }

    /// [`Real::select_le_zero`] componentwise on one decision — `when_le`
    /// if `d ≤ 0`, else `when_gt`.
    ///
    /// The SAME `d` steers all three components, which is what makes an
    /// undecided enclosure the hull of the two candidate VECTORS rather
    /// than a box over three independent choices.
    pub fn select(d: T, when_le: Self, when_gt: Self) -> Self {
        Self::new(
            d.select_le_zero(when_le.x, when_gt.x),
            d.select_le_zero(when_le.y, when_gt.y),
            d.select_le_zero(when_le.z, when_gt.z),
        )
    }
}

/// [`Point3`](crate::Point3)'s two exact equalities
/// ([`Point3::equals_exactly`](crate::Point3::equals_exactly),
/// [`Point3::same_bits`](crate::Point3::same_bits)), for a vector.
impl Vec3<f64> {
    /// Every component `==` ([`crate::Point3::equals_exactly`]).
    #[must_use]
    pub fn equals_exactly(self, other: Self) -> bool {
        let (Self { x, y, z }, Self { x: u, y: v, z: w }) = (self, other);
        x == u && y == v && z == w
    }

    /// Every component's bits equal ([`crate::Point3::same_bits`]).
    #[must_use]
    pub fn same_bits(self, other: Self) -> bool {
        let (Self { x, y, z }, Self { x: u, y: v, z: w }) = (self, other);
        x.to_bits() == u.to_bits() && y.to_bits() == v.to_bits() && z.to_bits() == w.to_bits()
    }
}

/// [`Vec3`]'s two exact equalities, in the plane.
impl Vec2<f64> {
    /// Every component `==` ([`crate::Point3::equals_exactly`]).
    #[must_use]
    pub fn equals_exactly(self, other: Self) -> bool {
        let (Self { x, y }, Self { x: u, y: v }) = (self, other);
        x == u && y == v
    }

    /// Every component's bits equal ([`crate::Point3::same_bits`]).
    #[must_use]
    pub fn same_bits(self, other: Self) -> bool {
        let (Self { x, y }, Self { x: u, y: v }) = (self, other);
        x.to_bits() == u.to_bits() && y.to_bits() == v.to_bits()
    }
}

impl<T: Real> Add for Vec2<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Real> Sub for Vec2<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl<T: Real> Neg for Vec2<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

/// Right scalar multiplication `v * s` (left multiplication `s * v` is
/// deliberately absent — see the [module docs](super)).
impl<T: Real> Mul<T> for Vec2<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

/// Componentwise scalar division `v / s` — one division per component,
/// not a reciprocal-then-multiply (one rounding per component, and the
/// natural reading at every planned scalar type). Total: `s` zero or
/// poisoned yields poison components.
impl<T: Real> Div<T> for Vec2<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self {
        Self::new(self.x / rhs, self.y / rhs)
    }
}

impl<T: Real> Add for Vec3<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl<T: Real> Sub for Vec3<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl<T: Real> Neg for Vec3<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// Right scalar multiplication `v * s` (left multiplication `s * v` is
/// deliberately absent — see the [module docs](super)).
impl<T: Real> Mul<T> for Vec3<T> {
    type Output = Self;

    fn mul(self, rhs: T) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

/// Componentwise scalar division `v / s` — one division per component,
/// not a reciprocal-then-multiply (one rounding per component, and the
/// natural reading at every planned scalar type). Total: `s` zero or
/// poisoned yields poison components.
impl<T: Real> Div<T> for Vec3<T> {
    type Output = Self;

    fn div(self, rhs: T) -> Self {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// **At the interval scalar a length whose enclosure holds zero names
    /// no direction** (C6): a vector straddling the origin, in one
    /// dimension or all three, is `Zero` to the direction readers, where
    /// the value channel alone reads a length of zero only for the exact
    /// zero vector; a vector whose length is certainly above zero reads
    /// its direction. A point scalar's answer is the value's.
    #[test]
    fn an_enclosure_that_holds_zero_names_no_direction() {
        use crate::Interval;
        let wide = Interval::from_bounds(-1e-15, 1e-15);
        let iv = Interval::from_f64;
        for v in [
            Vec3::new(wide, iv(0.0), iv(0.0)),
            Vec3::new(wide, wide, wide),
            Vec3::new(Interval::from_bounds(0.0, 1e-9), iv(0.0), iv(0.0)),
        ] {
            assert_eq!(
                v.checked_direction().map(|_| ()),
                Err(NoDirection::Zero),
                "{v:?}"
            );
            assert_eq!(
                v.checked_nonzero_length().map(|_| ()),
                Err(NoDirection::Zero),
                "{v:?}"
            );
            assert_eq!(
                Vec2::new(v.x, v.y).checked_direction().map(|_| ()),
                Err(NoDirection::Zero),
                "{v:?}"
            );
        }
        let clear = Vec3::new(Interval::from_bounds(1e-9, 2e-9), wide, iv(0.0));
        assert!(clear.checked_direction().is_ok(), "a length above zero");
        assert_eq!(
            Vec3::new(1e-100, 0.0, 0.0).checked_direction().map(|_| ()),
            Ok(())
        );
        assert_eq!(
            Vec3::new(0.0, 0.0, 0.0).checked_direction().map(|_| ()),
            Err(NoDirection::Zero)
        );
    }

    /// **The checked readers, both dimensions, at every refusal.** An
    /// overflowed or poisoned plain norm is `NonFinite`, an underflowed
    /// one `Underflowed`; the zero vector passes the length readers with
    /// the length `0` and is `Zero` to the direction readers; an
    /// ordinary vector reads `direction_and_length`'s pair bit for bit.
    #[test]
    fn the_checked_readers_refuse_out_of_format_and_zero_vectors() {
        use LengthOutOfFormat::{NonFinite, Underflowed};
        let out = |e| Err(NoDirection::OutOfFormat(e));
        let v3 = [
            (Vec3::new(1e200, 1e200, 0.0), Err(NonFinite)),
            (Vec3::new(f64::NAN, 1.0, 0.0), Err(NonFinite)),
            (Vec3::new(1e-170, 0.0, 0.0), Err(Underflowed)),
            (Vec3::new(0.0, 0.0, 0.0), Ok(0.0)),
            (Vec3::new(3.0, 4.0, 12.0), Ok(13.0)),
        ];
        for (v, want) in v3 {
            assert_eq!(v.checked_length(), want, "Vec3 length {v:?}");
            let nonzero = match want {
                Ok(0.0) => Err(NoDirection::Zero),
                Ok(n) => Ok(n),
                Err(e) => out(e),
            };
            assert_eq!(v.checked_nonzero_length(), nonzero, "Vec3 nonzero {v:?}");
            let pair = v.checked_direction().map(|(d, n)| (d.to_array(), n));
            let total = v.direction_and_length();
            assert_eq!(
                pair,
                nonzero.map(|_| (total.0.to_array(), total.1)),
                "Vec3 direction {v:?}"
            );
        }
        let v2 = [
            (Vec2::new(1e200, -1e200), Err(NonFinite)),
            (Vec2::new(1.0, f64::NAN), Err(NonFinite)),
            (Vec2::new(0.0, -1e-170), Err(Underflowed)),
            (Vec2::new(0.0, 0.0), Ok(0.0)),
            (Vec2::new(-3.0, 4.0), Ok(5.0)),
        ];
        for (v, want) in v2 {
            assert_eq!(v.checked_length(), want, "Vec2 length {v:?}");
            let nonzero = match want {
                Ok(0.0) => Err(NoDirection::Zero),
                Ok(n) => Ok(n),
                Err(e) => out(e),
            };
            assert_eq!(v.checked_nonzero_length(), nonzero, "Vec2 nonzero {v:?}");
            let pair = v.checked_direction().map(|(d, n)| (d.to_array(), n));
            let total = v.direction_and_length();
            assert_eq!(
                pair,
                nonzero.map(|_| (total.0.to_array(), total.1)),
                "Vec2 direction {v:?}"
            );
        }
    }

    /// **The checked length is the prescaled one.** Past the range but in
    /// the format, the plain norm loses bits to the subnormal squares
    /// (`|(1e-160, 0, 0)|` is `9.99994e-161` plainly) and the checked
    /// readers answer the true length, as `direction_and_length` does.
    #[test]
    fn the_checked_length_past_the_range_is_the_prescaled_length() {
        let v3 = Vec3::new(1e-160, 0.0, 0.0);
        assert_ne!(v3.norm(), 1e-160, "the plain norm loses bits here");
        assert_eq!(v3.checked_length(), Ok(1e-160), "Vec3");
        assert_eq!(v3.checked_nonzero_length(), Ok(1e-160), "Vec3 nonzero");
        let v2 = Vec2::new(0.0, -1e-160);
        assert_ne!(v2.norm(), 1e-160, "the plain norm loses bits here");
        assert_eq!(v2.checked_length(), Ok(1e-160), "Vec2");
        assert_eq!(
            v2.checked_direction().map(|(d, _)| d.to_array()),
            Ok([0.0, -1.0]),
            "Vec2 direction"
        );
    }

    /// A coordinate with magnitude in [1e-3, 1e3] and independent sign.
    ///
    /// The range is session-box-like (D4 ¶4): it caps every product and
    /// sum within ~9 orders of magnitude of 1, so error bounds of the
    /// form `C · f64::EPSILON · magnitude` stay tight and no overflow or
    /// subnormal behavior muddies the analysis. The sign is a separate
    /// flag so `-0.0` can never be generated — bit-exactness assertions
    /// below rely on that.
    fn coord() -> impl Strategy<Value = f64> {
        (1.0e-3..1.0e3f64, any::<bool>()).prop_map(|(m, neg)| if neg { -m } else { m })
    }

    fn vec2() -> impl Strategy<Value = Vec2<f64>> {
        (coord(), coord()).prop_map(|(x, y)| Vec2::new(x, y))
    }

    fn vec3() -> impl Strategy<Value = Vec3<f64>> {
        (coord(), coord(), coord()).prop_map(|(x, y, z)| Vec3::new(x, y, z))
    }

    /// A component anywhere in `±[2⁻⁵¹¹, 2⁵¹¹)`, or zero; the zero
    /// vector and a witness of exactly `2⁻⁵¹¹` are filtered out below.
    fn wide_coord() -> impl Strategy<Value = f64> {
        prop_oneof![
            1 => Just(0.0),
            8 => (1.0..2.0f64, -511..511i32, any::<bool>())
                .prop_map(|(m, e, neg)| if neg { -m * pow2(e) } else { m * pow2(e) }),
        ]
    }

    fn wide_vec3() -> impl Strategy<Value = Vec3<f64>> {
        (wide_coord(), wide_coord(), wide_coord())
            .prop_map(|(x, y, z)| Vec3::new(x, y, z))
            .prop_filter("witness in (2^-511, 2^511)", |v| {
                v.norm_witness() > pow2(-511)
            })
    }

    #[test]
    fn basis_vectors_are_orthonormal_exactly() {
        // Products of exact 0s and 1s and their two-term sums are exact.
        let (ex, ey, ez) = (
            Vec3::<f64>::unit_x(),
            Vec3::<f64>::unit_y(),
            Vec3::<f64>::unit_z(),
        );
        assert_eq!(ex.dot(ex), 1.0);
        assert_eq!(ey.dot(ey), 1.0);
        assert_eq!(ez.dot(ez), 1.0);
        assert_eq!(ex.dot(ey), 0.0);
        assert_eq!(ey.dot(ez), 0.0);
        // The right-handed frame: x × y = z exactly (products of 0/1).
        let c = ex.cross(ey);
        assert_eq!((c.x, c.y, c.z), (0.0, 0.0, 1.0));
        let p = Vec2::<f64>::unit_x().perp_dot(Vec2::unit_y());
        assert_eq!(p, 1.0);
    }

    /// A vector read into a lane is `map` with the scalar's embedding,
    /// and each component lands in its OWN slot, exactly: the point
    /// enclosure of its stored bits at the interval scalar, a constant
    /// carrying the same bits at the dual scalar. The components are
    /// pairwise distinct, so a walk that crossed two slots is caught.
    #[test]
    fn map_lifts_each_component_into_its_own_slot() {
        use crate::{Bounds, Dual64, Interval};
        let v2 = Vec2::new(1.5, -3.0);
        let v3 = Vec3::new(-2.25, 0.1, 7.0);
        let (i2, i3) = (v2.map(Interval::from_f64), v3.map(Interval::from_f64));
        let (d2, d3) = (v2.map(Dual64::from_f64), v3.map(Dual64::from_f64));
        let enclosed = [
            (i2.x, v2.x),
            (i2.y, v2.y),
            (i3.x, v3.x),
            (i3.y, v3.y),
            (i3.z, v3.z),
        ];
        for (got, want) in enclosed {
            let bits = (got.lo().to_bits(), got.hi().to_bits());
            assert_eq!(bits, (want.to_bits(), want.to_bits()), "{want}");
        }
        let constants = [
            (d2.x, v2.x),
            (d2.y, v2.y),
            (d3.x, v3.x),
            (d3.y, v3.y),
            (d3.z, v3.z),
        ];
        for (got, want) in constants {
            assert_eq!(got.value.to_bits(), want.to_bits(), "{want}");
            assert_eq!(got.deriv.to_bits(), 0.0_f64.to_bits(), "{want}");
        }
    }

    #[test]
    fn zero_is_additive_identity_bit_exact() {
        // v + 0: each component is x + (+0.0), which is bit-exact for
        // every x except x == -0.0; the sample avoids -0.0.
        let v = Vec3::new(1.5, -2.25, 3.0e3);
        let w = v + Vec3::zero();
        assert_eq!(w.x.to_bits(), v.x.to_bits());
        assert_eq!(w.y.to_bits(), v.y.to_bits());
        assert_eq!(w.z.to_bits(), v.z.to_bits());
    }

    #[test]
    fn normalize_zero_vector_is_all_nan() {
        // 0 / sqrt(0) = 0/0 = NaN in every component: the documented
        // totality outcome — poison, not a panic and not a silent zero.
        let n = Vec3::<f64>::zero().normalize();
        assert!(n.x.is_nan() && n.y.is_nan() && n.z.is_nan());
        let n2 = Vec2::<f64>::zero().normalize();
        assert!(n2.x.is_nan() && n2.y.is_nan());
    }

    /// The zero vector's pair: an all-NaN direction beside the length
    /// `0`, which is the value a guard on the length reads; an infinite
    /// component's length is `∞`.
    #[test]
    fn direction_and_length_of_zero_and_of_an_infinite_component() {
        let (d, n) = Vec3::<f64>::zero().direction_and_length();
        assert!(d.x.is_nan() && d.y.is_nan() && d.z.is_nan(), "{d:?}");
        assert_eq!(n.to_bits(), 0.0f64.to_bits());
        let (d2, n2) = Vec2::<f64>::zero().direction_and_length();
        assert!(d2.x.is_nan() && d2.y.is_nan(), "{d2:?}");
        assert_eq!(n2.to_bits(), 0.0f64.to_bits());
        let (_, n) = Vec3::new(f64::INFINITY, 1.0, 0.0).direction_and_length();
        assert_eq!(n, f64::INFINITY);
    }

    /// **Mixed magnitudes, every binade.** Out of range the pair is not
    /// exact: where the largest component lies just above `2⁻⁷⁶⁷` the
    /// `2²⁵⁶` prescale lands it just above `2⁻⁵¹¹`, and the smaller
    /// components' squares go subnormal. The two pinned vectors (found by
    /// a 200 000-draw search over that band) are within 2 ulps of their
    /// in-range pair scaled by the same power of two at every binade, and
    /// reach the 2 there. That is a property of these two, not a bound:
    /// the in-range pair rounds too, and some vectors sit 3 ulps from it
    /// (Vec3 bits `10379168357661013866, 10296199369991661344,
    /// 10343357683394100397`). The documented bound is against the true
    /// length.
    #[test]
    fn direction_and_length_are_within_two_ulps_at_every_binade() {
        let ulps = |a: f64, b: f64| a.to_bits().abs_diff(b.to_bits());
        let w3 = Vec3::from_array(
            [
                4_602_961_963_528_005_167,
                4_602_315_575_974_780_686,
                4_601_732_745_548_964_288,
            ]
            .map(f64::from_bits),
        );
        let w2 = Vec2::from_array(
            [4_606_193_237_627_688_703, 4_602_668_359_208_288_026].map(f64::from_bits),
        );
        let worst = |pair: &dyn Fn(f64) -> (Vec<f64>, f64), want: (Vec<f64>, f64)| {
            let mut at_766 = 0;
            for e in -1020..=1020 {
                let k = pow2(e);
                let (d, n) = pair(k);
                let du = d
                    .iter()
                    .zip(&want.0)
                    .map(|(a, b)| ulps(*a, *b))
                    .max()
                    .unwrap_or(0);
                let off = du.max(ulps(n, want.1 * k));
                assert!(off <= 2, "2^{e}: {off} ulps");
                if e == -766 {
                    at_766 = off;
                }
            }
            at_766
        };
        let v3 = |k: f64| {
            let (d, n) = (w3 * k).direction_and_length();
            (d.to_array().to_vec(), n)
        };
        let v2 = |k: f64| {
            let (d, n) = (w2 * k).direction_and_length();
            (d.to_array().to_vec(), n)
        };
        assert_eq!(
            worst(&v3, (w3.normalize().to_array().to_vec(), w3.norm())),
            2,
            "Vec3 at 2^-766"
        );
        assert_eq!(
            worst(&v2, (w2.normalize().to_array().to_vec(), w2.norm())),
            2,
            "Vec2 at 2^-766"
        );
    }

    /// One vector through every binade: the direction is `normalize`'s
    /// bit for bit, and the length is the in-range length times the
    /// same power of two, exactly — finite past the overflow end, where
    /// `norm()` alone is `∞`, and nonzero below the underflow end.
    #[test]
    fn direction_and_length_scale_together_at_every_binade() {
        let base = Vec3::new(1.5, -1.25, 0.75);
        let len = base.norm();
        for e in -1020..=1020 {
            let k = pow2(e);
            let v = base * k;
            let (d, n) = v.direction_and_length();
            assert_eq!(
                d.to_array().map(f64::to_bits),
                v.normalize().to_array().map(f64::to_bits),
                "2^{e}"
            );
            assert_eq!(n.to_bits(), (len * k).to_bits(), "2^{e}: {n:e}");
        }
    }

    /// Each cut sits exactly where `normalizing_scale`'s table puts it,
    /// at `f64` and at a point enclosure: the last witness on either
    /// side of every boundary.
    #[test]
    fn normalizing_scale_cuts_where_its_table_says() {
        use crate::Interval;
        let below = |x: f64| f64::from_bits(x.to_bits() - 1);
        let above = |x: f64| f64::from_bits(x.to_bits() + 1);
        for (w, want) in [
            (f64::INFINITY, Some(pow2(-600))),
            (pow2(767), Some(pow2(-600))),
            (below(pow2(767)), Some(pow2(-256))),
            (pow2(511), Some(pow2(-256))),
            (below(pow2(511)), None),
            (1.0, None),
            (above(pow2(-511)), None),
            (pow2(-511), Some(pow2(256))),
            (above(pow2(-767)), Some(pow2(256))),
            (pow2(-767), Some(pow2(600))),
            (pow2(-1074), Some(pow2(600))),
            (0.0, Some(pow2(600))),
        ] {
            assert_eq!(normalizing_scale(w), want, "f64 witness {w:e}");
            if w.is_finite() {
                let at = normalizing_scale(Interval::from_f64(w));
                assert_eq!(at, want, "point enclosure {w:e}");
            }
        }
        assert_eq!(normalizing_scale(f64::NAN), Some(pow2(-600)));
    }

    /// One vector carried through every binade the format holds it in:
    /// a power of two moves no bit of its direction, so `normalize`
    /// answers the in-range unit vector BITWISE at every scale — past
    /// the overflow end, where the norm alone is `∞` and the answer was
    /// the zero vector, and below the underflow end, where it was `±∞`
    /// or a length off by up to a factor of two in the subnormal band.
    #[test]
    fn normalize_is_one_direction_at_every_binade() {
        let (base3, base2) = (Vec3::new(1.5, -1.25, 0.75), Vec2::new(1.5, -1.25));
        let (want3, want2) = (base3 / base3.norm(), base2 / base2.norm());
        for e in -1072..=1023 {
            let k = pow2(e);
            let got3 = (base3 * k).normalize();
            assert_eq!(
                [got3.x, got3.y, got3.z].map(f64::to_bits),
                [want3.x, want3.y, want3.z].map(f64::to_bits),
                "Vec3 at 2^{e}: {got3:?}"
            );
            let got2 = (base2 * k).normalize();
            assert_eq!(
                [got2.x, got2.y].map(f64::to_bits),
                [want2.x, want2.y].map(f64::to_bits),
                "Vec2 at 2^{e}: {got2:?}"
            );
        }
    }

    /// The axes the overflow and underflow ends were found on, each
    /// against the direction it names.
    #[test]
    fn normalize_names_the_direction_of_an_axis_out_of_the_squares_range() {
        for (v, want) in [
            (Vec3::new(1e160, 1.0, 1.0), Vec3::new(1.0, 1e-160, 1e-160)),
            (
                Vec3::new(1e200, 1e200, 0.0),
                Vec3::new(0.5f64.sqrt(), 0.5f64.sqrt(), 0.0),
            ),
            (
                Vec3::new(-f64::MAX, 0.0, f64::MAX),
                Vec3::new(-(0.5f64.sqrt()), 0.0, 0.5f64.sqrt()),
            ),
            (Vec3::new(1e-170, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
            (Vec3::new(0.0, -pow2(-1074), 0.0), Vec3::new(0.0, -1.0, 0.0)),
            (Vec3::new(3e-160, 0.0, -4e-160), Vec3::new(0.6, 0.0, -0.8)),
        ] {
            let n = v.normalize();
            assert!(
                (n - want).norm() <= 2e-16,
                "{v:?} normalized to {n:?}, want {want:?}"
            );
        }
    }

    /// `orthonormal_basis` takes the same prescale: past either end of
    /// the squares' range `b1` is the in-range frame's, bit for bit, and
    /// `b2 = n × b1` still carries `‖n‖` (checked where `b2` is normal).
    #[test]
    fn orthonormal_basis_is_one_frame_at_every_binade() {
        let base = Vec3::new(0.75, -0.5, 1.0);
        let (want1, want2) = base.orthonormal_basis();
        for e in [-1072, -700, -540, -520, 520, 600, 1022] {
            let k = pow2(e);
            let (b1, b2) = (base * k).orthonormal_basis();
            assert_eq!(
                [b1.x, b1.y, b1.z].map(f64::to_bits),
                [want1.x, want1.y, want1.z].map(f64::to_bits),
                "b1 at 2^{e}: {b1:?}"
            );
            if e > -900 {
                assert!((b2 / k - want2).norm() <= 1e-15, "b2 at 2^{e}: {b2:?}");
            }
        }
    }

    /// What names no direction still poisons: the zero vector of either
    /// sign (above), an infinite component, a NaN one.
    #[test]
    fn normalize_poisons_a_non_finite_component() {
        let n = Vec3::new(f64::INFINITY, 1.0, 1.0).normalize();
        assert!(n.x.is_nan(), "{n:?}");
        let n = Vec3::new(f64::NAN, 1.0, 1.0).normalize();
        assert!(n.x.is_nan() && n.y.is_nan() && n.z.is_nan(), "{n:?}");
        let n = Vec3::new(-0.0f64, -0.0, -0.0).normalize();
        assert!(n.x.is_nan() && n.y.is_nan() && n.z.is_nan(), "{n:?}");
        let n = Vec2::new(f64::NEG_INFINITY, 1.0).normalize();
        assert!(n.x.is_nan(), "{n:?}");
    }

    /// The prescale at the interval scalar: a point enclosure past
    /// either end normalizes to a bounded enclosure of the direction a
    /// few ulps wide, as an in-range one does.
    #[test]
    fn normalize_encloses_the_direction_past_either_end_at_the_interval_scalar() {
        use crate::{Bounds, Interval};
        let base = Vec3::new(1.5, -1.25, 0.75);
        let want = base / base.norm();
        for e in [-1072, -600, -520, -500, 0, 499, 520, 1023] {
            let v = (base * pow2(e)).map(Interval::from_f64);
            let n = v.normalize();
            for (c, w) in [(n.x, want.x), (n.y, want.y), (n.z, want.z)] {
                assert!(c.is_bounded(), "2^{e}: {c:?}");
                assert!(c.lo() <= w && w <= c.hi(), "2^{e}: {c:?} misses {w:e}");
                assert!(c.hi() - c.lo() <= 1e-15, "2^{e}: {c:?} is wide");
            }
            // At 2^1023 the true length is past `f64::MAX`, and `[MAX, ∞]`
            // is its enclosure; below 2^-1020 the scaled-back length is
            // subnormal and padded.
            let (_, len) = v.direction_and_length();
            let want_len = base.norm() * pow2(e);
            assert!(len.lo() > 0.0, "2^{e}: length {len:?}");
            if (-1020..1023).contains(&e) {
                assert!(len.is_bounded(), "2^{e}: length {len:?}");
                assert!(
                    len.lo() <= want_len && want_len <= len.hi(),
                    "2^{e}: {len:?} misses {want_len:e}"
                );
            }
        }
    }

    #[test]
    fn min_max_propagate_nan() {
        // One poisoned coordinate poisons exactly that component of the
        // bound (Real::min/max NaN propagation, not IEEE minNum).
        let v = Vec3::new(f64::NAN, 1.0, 2.0);
        let w = Vec3::new(0.0, f64::NAN, 5.0);
        let lo = v.min(w);
        let hi = v.max(w);
        assert!(lo.x.is_nan() && lo.y.is_nan());
        assert_eq!(lo.z, 2.0);
        assert!(hi.x.is_nan() && hi.y.is_nan());
        assert_eq!(hi.z, 5.0);
    }

    proptest! {
        /// Dot symmetry is bit-exact: each componentwise product commutes
        /// exactly (IEEE multiplication is commutative), and swapping the
        /// arguments does not permute the fixed summation order
        /// ((x·x′ + y·y′) + z·z′ keeps its shape under the swap), so both
        /// sides round identically at every step.
        #[test]
        fn dot_symmetry_bit_exact(a in vec3(), b in vec3()) {
            prop_assert_eq!(a.dot(b).to_bits(), b.dot(a).to_bits());
        }

        /// Same argument in 2-D.
        #[test]
        fn dot2_symmetry_bit_exact(a in vec2(), b in vec2()) {
            prop_assert_eq!(a.dot(b).to_bits(), b.dot(a).to_bits());
        }

        /// Cross antisymmetry as *values* (==), not bits: each component
        /// of `b × a` is fl(u) − fl(w) where `a × b`'s is fl(w) − fl(u),
        /// and IEEE subtraction satisfies fl(u − w) = −fl(w − u) exactly —
        /// except that an exactly cancelling difference gives +0 on both
        /// sides, whose negation is −0. Hence value equality, not
        /// bit equality, is the honest assertion.
        #[test]
        fn cross_antisymmetry(a in vec3(), b in vec3()) {
            let ab = a.cross(b);
            let ba = -b.cross(a);
            prop_assert_eq!(ab.x, ba.x);
            prop_assert_eq!(ab.y, ba.y);
            prop_assert_eq!(ab.z, ba.z);
        }

        /// perp_dot is antisymmetric as values, same argument as
        /// `cross_antisymmetry` (one fixed two-product difference).
        #[test]
        fn perp_dot_antisymmetry(a in vec2(), b in vec2()) {
            prop_assert_eq!(a.perp_dot(b), -b.perp_dot(a));
        }

        /// (a × b) · a = 0 exactly in real arithmetic. Error budget with
        /// m = max |component|: each cross component is ≤ 2m² with
        /// absolute error ≤ ~2·(u·m²) from the two products plus
        /// ≤ u·2m² from the subtraction (u = half an ulp = EPSILON/2),
        /// so ≤ 2·EPSILON·m². The dot contributes |a|·(those errors)
        /// ≤ 3·(2·EPSILON·m²)·m plus its own product/sum roundings on
        /// terms ≤ 2m³, another ≤ ~3·EPSILON·m³ — call it ≤ 12·EPSILON·m³
        /// total. Asserted at 64·EPSILON·m³ for constant-factor slack.
        #[test]
        fn cross_is_orthogonal_to_operands(a in vec3(), b in vec3()) {
            let m = a.norm_inf().max(b.norm_inf());
            let bound = 64.0 * f64::EPSILON * m.powi(3);
            prop_assert!(a.cross(b).dot(a).abs() <= bound);
            prop_assert!(a.cross(b).dot(b).abs() <= bound);
        }

        /// norm_squared is a sum of squares: every term is ≥ 0 (or NaN,
        /// excluded by generation), and adding nonnegatives rounds to a
        /// nonnegative.
        #[test]
        fn norm_squared_nonnegative(a in vec3()) {
            prop_assert!(a.norm_squared() >= 0.0);
        }

        /// |normalize(v)| = 1 to a few ulps: norm_squared carries ≤ ~2
        /// roundings, sqrt ≤ half an ulp, each component division ≤ half
        /// an ulp, and the outer norm the same again — a relative error
        /// budget of ≈ 5·EPSILON ≈ 1.1e-15. Asserted at 1e-14.
        #[test]
        fn normalize_produces_unit_norm(a in vec3()) {
            prop_assert!((a.normalize().norm() - 1.0).abs() <= 1e-14);
        }

        /// Wherever the largest component lies in `(2⁻⁵¹¹, 2⁵¹¹)`,
        /// `direction_and_length` is the unscaled `(v / ‖v‖, ‖v‖)` bit
        /// for bit, over the same draw as `normalize`'s row below.
        #[test]
        fn direction_and_length_is_the_plain_pair_in_range(v in wide_vec3()) {
            let n = v.norm();
            let want = v / n;
            let (got, len) = v.direction_and_length();
            prop_assert_eq!(len.to_bits(), n.to_bits(), "{:?}", v);
            prop_assert_eq!(
                got.to_array().map(f64::to_bits),
                want.to_array().map(f64::to_bits),
                "{:?}", v
            );
        }

        /// Wherever the largest component lies in `(2⁻⁵¹¹, 2⁵¹¹)`,
        /// `normalize` is the unscaled `v / ‖v‖` bit for bit — components
        /// drawn across that whole span of binades, zeros included.
        #[test]
        fn normalize_is_the_plain_division_in_range(v in wide_vec3()) {
            let want = v / v.norm();
            let got = v.normalize();
            prop_assert_eq!(
                [got.x, got.y, got.z].map(f64::to_bits),
                [want.x, want.y, want.z].map(f64::to_bits),
                "{:?}", v
            );
        }

        /// Scaling and adding are componentwise and exact per IEEE op:
        /// (v * s) / s recovers v within 1 ulp per component (two
        /// correctly rounded operations, no cancellation). Bounded, not
        /// bit-exact: v·s rounds.
        #[test]
        fn mul_div_roundtrip(v in vec3(), s in 1.0e-3..1.0e3f64) {
            let r = (v * s) / s;
            prop_assert!((r.x - v.x).abs() <= 2.0 * f64::EPSILON * v.x.abs());
            prop_assert!((r.y - v.y).abs() <= 2.0 * f64::EPSILON * v.y.abs());
            prop_assert!((r.z - v.z).abs() <= 2.0 * f64::EPSILON * v.z.abs());
        }

        /// project + reject decomposes v: the parts re-sum to v (up to
        /// one rounding per component — reject IS v − project, so the
        /// re-sum is a subtract-then-add round trip), the rejection is
        /// orthogonal to the axis, and the projection is parallel to it.
        /// Error budget for reject ⊥ onto with m = max component
        /// magnitude: the projection coefficient v·n/|n|² is
        /// O(1)-conditioned only when |n| is not tiny relative to v, so
        /// both magnitudes share one generator scale; the residual
        /// (v − proj)·n cancels values of order m²·(m²/m²) — a few
        /// roundings of m² each, asserted at 1e3·EPSILON·m² for slack
        /// across the 6-decade generator range.
        #[test]
        fn project_reject_decompose(v in vec3(), n in vec3()) {
            let p = v.project_onto(n);
            let r = v.reject_from(n);
            let m = v.norm_inf().max(n.norm_inf());
            let tol = 1e3 * f64::EPSILON * m.powi(2);
            // Orthogonality of the rejection (the load-bearing claim).
            prop_assert!(r.dot(n).abs() <= tol * (1.0 + v.norm_inf() / n.norm_inf()));
            // Parallelism of the projection: p × n ≈ 0.
            let c = p.cross(n);
            prop_assert!(c.norm_inf() <= tol * (1.0 + v.norm_inf() / n.norm_inf()));
            // Recomposition: p + r = v up to one rounding per component.
            let sum = p + r;
            prop_assert!((sum.x - v.x).abs() <= 4.0 * f64::EPSILON * m);
            prop_assert!((sum.y - v.y).abs() <= 4.0 * f64::EPSILON * m);
            prop_assert!((sum.z - v.z).abs() <= 4.0 * f64::EPSILON * m);
        }

        /// Projecting onto the projection axis is idempotent (within
        /// rounding), and projecting a vector already parallel to the
        /// axis reproduces it.
        #[test]
        fn project_idempotent(v in vec3(), n in vec3()) {
            let p = v.project_onto(n);
            let pp = p.project_onto(n);
            let m = v.norm_inf();
            prop_assert!((pp.x - p.x).abs() <= 1e-12 * m);
            prop_assert!((pp.y - p.y).abs() <= 1e-12 * m);
            prop_assert!((pp.z - p.z).abs() <= 1e-12 * m);
        }

        /// The frame over random unit vectors: orthonormality
        /// residuals within a few ulps and right-handedness
        /// (b1 × b2 = n up to rounding). Error budget: every
        /// intermediate is O(1) (unit input, |a| ≤ 1), each component
        /// carries ≤ 4 roundings, dots of near-unit vectors ≤ ~6
        /// roundings — everything sits within ~10·EPSILON ≈ 2.2e-15;
        /// asserted at 1e-14 (input normalization error adds ~5·EPSILON).
        #[test]
        fn orthonormal_basis_properties(v in vec3()) {
            let n = v.normalize();
            let (b1, b2) = n.orthonormal_basis();
            prop_assert!((b1.norm() - 1.0).abs() <= 1e-14);
            prop_assert!((b2.norm() - 1.0).abs() <= 1e-14);
            prop_assert!(b1.dot(b2).abs() <= 1e-14);
            prop_assert!(b1.dot(n).abs() <= 1e-14);
            prop_assert!(b2.dot(n).abs() <= 1e-14);
            // Right-handedness: b1 × b2 reproduces n componentwise.
            let c = b1.cross(b2);
            prop_assert!((c.x - n.x).abs() <= 1e-14);
            prop_assert!((c.y - n.y).abs() <= 1e-14);
            prop_assert!((c.z - n.z).abs() <= 1e-14);
        }

        /// The value channel of the basis construction at `Dual<f64>` is
        /// bit-identical to the plain-f64 run — the cross-instantiation
        /// contract, exercised through a real linalg consumer (the
        /// construction is a fixed formula over `Real` ops, so this
        /// holds by composition; the test guards the claim against
        /// future edits introducing a scalar-specific path).
        ///
        /// **The VALUE channel only, and the name says so on purpose.**
        /// `f64` has no tangent to be identical to, so this test cannot
        /// reach the derivative channel at all — that is
        /// [`orthonormal_basis_dual_tangent_matches_closed_form`]'s job,
        /// and the two together are what covers the construction. A
        /// fixture built with `Dual::variable` also cannot distinguish
        /// spellings of a square: its tangent is `1.0`, and `y + y` and
        /// `2·y` are equal exactly there.
        #[test]
        fn orthonormal_basis_dual_value_channel_bit_identical(v in vec3()) {
            use crate::dual::Dual;
            let n = v.normalize();
            let (b1, b2) = n.orthonormal_basis();
            let nd = Vec3::new(
                Dual::variable(n.x),
                Dual::variable(n.y),
                Dual::variable(n.z),
            );
            let (d1, d2) = nd.orthonormal_basis();
            for (ours, dual) in [
                (b1.x, d1.x), (b1.y, d1.y), (b1.z, d1.z),
                (b2.x, d2.x), (b2.y, d2.y), (b2.z, d2.z),
            ] {
                prop_assert_eq!(ours.to_bits(), dual.value.to_bits());
            }
        }

        /// The TANGENT channel of the frame, against its closed form —
        /// the channel the value-channel bit row above cannot reach.
        ///
        /// Away from the seam the axis choice is locally constant,
        /// so `b1 = v/‖v‖` for the fixed `v = e_k × n`, which is LINEAR
        /// in `n`; differentiating,
        ///
        /// ```text
        /// v'   = e_k × n'
        /// b1'  = v'/‖v‖ − v·(v·v')/‖v‖³
        /// b2'  = n' × b1 + n × b1'
        /// ```
        ///
        /// Well conditioned everywhere on the sphere: `‖v‖` is above
        /// `‖n‖/3` on both arms of the comparison, which is the whole
        /// reason the comparison is what it is — and above each arm's
        /// dyadic floor, so the denominator's `max` is the length
        /// itself and its tangent is the length's. The row
        /// therefore
        /// needs no near-degenerate exclusion — only the cone itself,
        /// where the derivative does not exist and the program's answer
        /// is one side's (`prop_assume!` below drops a draw within a
        /// whisker of it).
        ///
        /// **What it catches that the value channel cannot**: a wrong
        /// normalization derivative, a dropped `v·(v·v')` term, or a
        /// tangent that followed the unchosen candidate — every one of
        /// which leaves all six `f64` bits identical.
        ///
        /// **The tangents are NOT 1.** `Dual::variable` gives every
        /// input a tangent of `1.0`, at which the product rule and the
        /// power rule agree bit-for-bit; independent random tangents are
        /// what make this a test of the rule.
        #[test]
        fn orthonormal_basis_dual_tangent_matches_closed_form(
            v in vec3(),
            tx in -4.0f64..4.0,
            ty in -4.0f64..4.0,
            tz in -4.0f64..4.0,
        ) {
            use crate::dual::Dual;
            let n = v.normalize();
            prop_assume!(n.x.is_finite() && n.y.is_finite() && n.z.is_finite());
            // Off the seam, where the axis choice is locally constant.
            prop_assume!((n.z.abs() - 0.5 * n.x.abs().max(n.y.abs())).abs() > 1e-6);
            let t = Vec3::new(tx, ty, tz);
            let axis = if n.z.abs() <= 0.5 * n.x.abs().max(n.y.abs()) {
                Vec3::new(0.0, 0.0, 1.0)
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let w = axis.cross(n);
            let wd = axis.cross(t);
            let norm = w.norm();
            let b1 = w / norm;
            let b1d = wd / norm - w * (w.dot(wd) / (norm * norm * norm));
            let b2d = t.cross(b1) + n.cross(b1d);
            let nd = Vec3::new(
                Dual::new(n.x, tx),
                Dual::new(n.y, ty),
                Dual::new(n.z, tz),
            );
            let (d1, d2) = nd.orthonormal_basis();
            for (got, want, which) in [
                (d1.x.deriv, b1d.x, "b1.x"),
                (d1.y.deriv, b1d.y, "b1.y"),
                (d1.z.deriv, b1d.z, "b1.z"),
                (d2.x.deriv, b2d.x, "b2.x"),
                (d2.y.deriv, b2d.y, "b2.y"),
                (d2.z.deriv, b2d.z, "b2.z"),
            ] {
                let scale = want.abs().max(1.0);
                prop_assert!(
                    (got - want).abs() <= 1e-12 * scale,
                    "{} tangent {} vs closed form {} \
                     (n = {:?}, tx = {}, ty = {}, tz = {})",
                    which, got, want, (n.x, n.y, n.z), tx, ty, tz
                );
            }
        }

        /// **The pinned `f64` spelling, swept bitwise**: `b1` is
        /// `normalize(e_z × n)` when `|n.z| ≤ max(|n.x|, |n.y|)/2` and
        /// `normalize(e_y × n)` otherwise, and `b2` is `n × b1`. The
        /// reference below writes that out with a raw `if` — the
        /// spelling the constructor may not use, since a value branch
        /// does not survive an enclosure scalar — so the two
        /// derivations are independent and the row measures the door
        /// rather than restating it.
        ///
        /// The sweep is the drawn direction plus the edge set the
        /// construction meets: the axes and the equator with both
        /// signed zeros in `z` (the bits an enclosure cannot see), the
        /// poles, and the SEAM `|n.z| = max(|n.x|, |n.y|)/2` — the
        /// discontinuity, and the only place a reference and a spelling
        /// can disagree by a rotation about `n` rather than by an ulp.
        /// The seam is sampled at three azimuth classes, because what
        /// the two candidates do to each other depends on the azimuth:
        /// `n.y = 0` (a quarter turn), the meridian `n.x = 0` (a half
        /// turn — the candidates are antiparallel there) and the corner
        /// `|n.x| = |n.y|`.
        ///
        /// Poison is out of scope on purpose (NaN bits are not a
        /// contract — `project_reject_basis_poison` owns that door), so
        /// a case whose reference frame is not finite is skipped.
        #[test]
        fn orthonormal_basis_matches_the_pinned_spelling_bitwise(v in vec3()) {
            /// The comparison, with the branch written out.
            fn reference(n: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
                let axis = if n.z.abs() <= 0.5 * n.x.abs().max(n.y.abs()) {
                    Vec3::new(-n.y, n.x, 0.0)
                } else {
                    Vec3::new(n.z, 0.0, -n.x)
                };
                let b1 = axis.normalize();
                (b1, n.cross(b1))
            }
            let mut cases = vec![v, v.normalize(), Vec3::new(v.x, v.y, 0.0)];
            for z in [0.0f64, -0.0] {
                for (x, y) in [
                    (1.0f64, 0.0f64), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0),
                    (0.6, 0.8), (-0.6, -0.8), (0.0, 0.0),
                ] {
                    cases.push(Vec3::new(x, y, z));
                }
            }
            cases.extend([
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(1e-9, -1e-9, -1.0).normalize(),
                Vec3::new(0.6, 0.8, 1e-12).normalize(),
                Vec3::new(0.6, 0.8, -1e-12).normalize(),
                Vec3::new(f64::MIN_POSITIVE, 1.0, -0.0),
            ]);
            // The seam itself and both sides of it, at several
            // azimuths and both hemispheres. A direction on the seam at
            // azimuth (x, y) — with (x, y) unit in the plane — has
            // `|n.z| = max(|x|, |y|)·r/2` for the horizontal radius r,
            // i.e. `r = 1/√(1 + max(|x|, |y|)²/4)`.
            for d in [0.0f64, 1e-12, -1e-12] {
                for (x, y) in [
                    (1.0f64, 0.0f64),
                    (0.0, 1.0),
                    (0.6, 0.8),
                    (-0.6, 0.8),
                    (core::f64::consts::FRAC_1_SQRT_2, core::f64::consts::FRAC_1_SQRT_2),
                ] {
                    let m = x.abs().max(y.abs());
                    let r = 1.0 / (1.0 + 0.25 * m * m).sqrt();
                    for s in [1.0f64, -1.0] {
                        let z = s * (0.5 * m * r + d);
                        cases.push(Vec3::new(x * r, y * r, z));
                    }
                }
            }
            // The exact rational point of the seam's corner meridian:
            // (2/3, 2/3, 1/3) is unit and `|n.z| = max(|n.x|, |n.y|)/2`
            // with no rounding at all.
            for (sx, sy, sz) in [
                (1.0f64, 1.0f64, 1.0f64),
                (-1.0, 1.0, 1.0),
                (1.0, -1.0, -1.0),
                (0.0, 1.0, 1.0),
                (0.0, 1.0, -1.0),
            ] {
                cases.push(Vec3::new(sx * 2.0 / 3.0, sy * 2.0 / 3.0, sz / 3.0));
                let r = 2.0 / 5.0f64.sqrt();
                cases.push(Vec3::new(sx * r, sy * 0.0, sz * 0.5 * r));
                cases.push(Vec3::new(sx * 0.0, sy * r, sz * 0.5 * r));
            }
            for n in cases {
                let (w1, w2) = reference(n);
                let finite = |a: Vec3<f64>| a.x.is_finite() && a.y.is_finite() && a.z.is_finite();
                if !finite(w1) || !finite(w2) {
                    continue;
                }
                let (g1, g2) = n.orthonormal_basis();
                for (got, want, which) in [
                    (g1.x, w1.x, "b1.x"), (g1.y, w1.y, "b1.y"), (g1.z, w1.z, "b1.z"),
                    (g2.x, w2.x, "b2.x"), (g2.y, w2.y, "b2.y"), (g2.z, w2.z, "b2.z"),
                ] {
                    prop_assert_eq!(
                        got.to_bits(), want.to_bits(),
                        "{} at n = ({:e}, {:e}, {:e}): {:e} vs {:e}",
                        which, n.x, n.y, n.z, got, want
                    );
                }
            }
        }
    }

    /// The conventional frames at the axes, at a vertical wall and at a
    /// horizontal cap, continuity away from the seam, and the seam
    /// itself — the set `|n.z| = max(|n.x|, |n.y|)/2`, at the two
    /// azimuths where it behaves differently.
    #[test]
    fn orthonormal_basis_poles_walls_and_the_seam() {
        // A horizontal cap: `2|n.z| > max(|n.x|, |n.y|)` takes the `e_y` arm, and
        // the frame is the one a draughtsman draws — `x` across, `y` up
        // the page.
        let (b1, b2) = Vec3::<f64>::unit_z().orthonormal_basis();
        assert_eq!((b1.x, b1.y, b1.z), (1.0, 0.0, 0.0));
        assert_eq!((b2.x, b2.y, b2.z), (0.0, 1.0, 0.0));
        let (b1, b2) = (-Vec3::<f64>::unit_z()).orthonormal_basis();
        assert_eq!((b1.x, b1.y, b1.z), (-1.0, 0.0, 0.0));
        assert_eq!((b2.x, b2.y, b2.z), (0.0, 1.0, 0.0));
        // The other four axis directions, each an exact frame.
        for (n, w1, w2) in [
            (Vec3::unit_x(), Vec3::unit_y(), Vec3::<f64>::unit_z()),
            (-Vec3::<f64>::unit_x(), -Vec3::unit_y(), Vec3::unit_z()),
            (Vec3::<f64>::unit_y(), -Vec3::unit_x(), Vec3::unit_z()),
            (-Vec3::<f64>::unit_y(), Vec3::unit_x(), Vec3::unit_z()),
        ] {
            let (b1, b2) = n.orthonormal_basis();
            assert_eq!((b1.x, b1.y, b1.z), (w1.x, w1.y, w1.z), "b1 at {n:?}");
            assert_eq!((b2.x, b2.y, b2.z), (w2.x, w2.y, w2.z), "b2 at {n:?}");
        }
        // A vertical wall — the whole equator, where `|n.z| = 0` takes
        // the `e_z` arm: `b1` is horizontal in the plane and `b2` is
        // up. The old sign-transfer construction put its seam here.
        let wall = Vec3::new(0.6, 0.8, 0.0);
        let (b1, b2) = wall.orthonormal_basis();
        assert_eq!((b1.x, b1.y, b1.z), (-0.8, 0.6, 0.0));
        assert_eq!((b2.x, b2.y, b2.z), (0.0, 0.0, 1.0));
        // Near a pole (the direction the naive `1/(1 + n.z)` spelling
        // cancels on): still orthonormal to a few ulps.
        let n = Vec3::new(1e-9, -1e-9, -1.0).normalize();
        let (b1, b2) = n.orthonormal_basis();
        assert!((b1.norm() - 1.0).abs() <= 1e-14);
        assert!((b2.norm() - 1.0).abs() <= 1e-14);
        assert!(b1.dot(b2).abs() <= 1e-14);
        assert!(b1.dot(n).abs() <= 1e-14);
        assert!(b2.dot(n).abs() <= 1e-14);
        // Continuity across the equator, which is no longer a seam: two
        // normals a picometre either side of `n.z = 0` give frames a
        // picometre apart.
        let above = Vec3::new(0.6, 0.8, 1e-12).normalize();
        let below = Vec3::new(0.6, 0.8, -1e-12).normalize();
        let (a1, _) = above.orthonormal_basis();
        let (c1, _) = below.orthonormal_basis();
        assert!(
            (a1.x - c1.x).abs() <= 1e-11,
            "a1.x = {}, c1.x = {}",
            a1.x,
            c1.x
        );
        assert!((a1.y - c1.y).abs() <= 1e-11);
        assert!((a1.z - c1.z).abs() <= 1e-11);
        // The seam that does exist: `|n.z| = max(|n.x|, |n.y|)/2`, an
        // elevation band between 19.47° and 26.57° carrying no axis
        // direction, no axis-aligned face and no 30/45/60° chamfer.
        // **Where the two candidates are independent it turns the frame
        // a QUARTER TURN about `n`** — `c_z · c_y = −n.y·n.z/(|v_z||v_y|)`,
        // which this fixture's `n.y = 0` makes zero.
        let r = 2.0 / 5.0f64.sqrt(); // (r, 0, r/2) is unit and on the seam
        let on = |d: f64| Vec3::new(r, 0.0, 0.5 * r + d);
        let left = on(-1e-12);
        let right = on(1e-12);
        let (l1, l2) = left.orthonormal_basis();
        let (r1, r2) = right.orthonormal_basis();
        assert!(
            l1.dot(r1).abs() <= 1e-9,
            "the seam's rotation at n.y = 0 is not a quarter turn: {}",
            l1.dot(r1)
        );
        assert!((l1.dot(r2).abs() - 1.0).abs() <= 1e-9);
        // **And on the meridian `n.x = 0` it is a HALF TURN**: both
        // candidates lie along `±e_x` there — `c_z = (−n.y, 0, 0)` and
        // `c_y = (n.z, 0, 0)` — so they are ANTIPARALLEL and the frame
        // flips rather than turning a quarter. The constructor's doc
        // says so; this is the row that would red if it stopped being
        // true.
        let onx = |d: f64| Vec3::new(0.0, r, 0.5 * r + d);
        let (m1, _) = onx(-1e-12).orthonormal_basis();
        let (p1, _) = onx(1e-12).orthonormal_basis();
        assert!(
            (m1.dot(p1) + 1.0).abs() <= 1e-9,
            "the seam's rotation at n.x = 0 is not a half turn: {}",
            m1.dot(p1)
        );
        // The corner meridian, exactly on the seam with no rounding:
        // (2/3, 2/3, 1/3) is unit and ties, so the tie-break takes the
        // `e_z` arm.
        let corner = Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0);
        let (k1, k2) = corner.orthonormal_basis();
        assert!(
            k1.z == 0.0,
            "the tie at the corner of the seam did not take the e_z arm: {k1:?}"
        );
        for (b1, b2, n) in [(l1, l2, left), (r1, r2, right), (k1, k2, corner)] {
            let cross = b1.cross(b2);
            assert!((cross.x - n.x).abs() <= 1e-14);
            assert!((cross.y - n.y).abs() <= 1e-14);
            assert!((cross.z - n.z).abs() <= 1e-14);
            assert!(b1.dot(n).abs() <= 1e-14);
            assert!(b2.dot(n).abs() <= 1e-14);
        }
    }

    /// Poison propagation and the zero-`onto` totality outcome for
    /// project/reject, and poison through the basis construction.
    #[test]
    fn project_reject_basis_poison() {
        let v = Vec3::new(1.0f64, 2.0, 3.0);
        let z = Vec3::<f64>::zero();
        let p = v.project_onto(z);
        assert!(p.x.is_nan() && p.y.is_nan() && p.z.is_nan());
        let r = v.reject_from(z);
        assert!(r.x.is_nan() && r.y.is_nan() && r.z.is_nan());
        let poisoned = Vec3::new(f64::NAN, 0.0, 1.0).orthonormal_basis();
        assert!(poisoned.0.x.is_nan());
        assert!(poisoned.1.x.is_nan());
    }

    /// The basis construction at the interval scalar: instantiates, the
    /// orthonormality residuals enclose 0 for a point-enclosure unit
    /// input (the containment form of the `f64` properties above), and
    /// the two answers the axis order gives an enclosure — decided and
    /// hulled — are both honest.
    #[test]
    fn orthonormal_basis_interval_residuals() {
        use crate::interval::Interval;
        use crate::real::Bounds;

        let contains_zero =
            |e: Interval| -> bool { e.lo() <= 0.0 && 0.0 <= e.hi() && !e.lo().is_nan() };
        // An exactly-unit direction: (1, −2, 2)/3 — the exact integer
        // triple, so |n|² − 1 itself encloses 0 tightly.
        let n = Vec3::new(
            Interval::from_f64(1.0) / Interval::from_f64(3.0),
            Interval::from_f64(-2.0) / Interval::from_f64(3.0),
            Interval::from_f64(2.0) / Interval::from_f64(3.0),
        );
        let (b1, b2) = n.orthonormal_basis();
        assert!(contains_zero(b1.dot(b2)));
        assert!(contains_zero(b1.dot(n)));
        assert!(contains_zero(b2.dot(n)));
        assert!(contains_zero(b1.norm_squared() - Interval::one()));
        assert!(contains_zero(b2.norm_squared() - Interval::one()));
        // A `z`-straddling enclosure at a WALL is not a seam any more:
        // `|n.z|` is nowhere near `max(|n.x|, |n.y|)`, so it DECIDES and
        // the frame comes back exactly horizontal.
        let straddle = Vec3::new(
            Interval::from_f64(0.6),
            Interval::from_f64(0.8),
            Interval::from_bounds(-1e-12, 1e-12),
        );
        let (s1, _) = straddle.orthonormal_basis();
        assert!(
            s1.z.lo() == 0.0 && s1.z.hi() == 0.0,
            "a straddling n.z still widens the frame: [{}, {}]",
            s1.z.lo(),
            s1.z.hi()
        );
        assert!((s1.x.hi() - s1.x.lo()) <= 8.0 * f64::EPSILON);
        // The seam that IS one: an enclosure straddling
        // `|n.z| = max(|n.x|, |n.y|)/2`. The door hulls the two
        // candidate frames — bounded, decorated `Def`, never a
        // manufactured non-real — and the hull contains BOTH of the
        // frames the box's points take.
        let r = 2.0 / 5.0f64.sqrt();
        let half = 0.5 * r;
        let tie = Vec3::new(
            Interval::from_f64(r),
            Interval::from_f64(0.0),
            Interval::from_bounds(half - 1e-6, half + 1e-6),
        );
        let (t1, t2) = tie.orthonormal_basis();
        for (e, which) in [
            (t1.x, "b1.x"),
            (t1.y, "b1.y"),
            (t1.z, "b1.z"),
            (t2.x, "b2.x"),
            (t2.y, "b2.y"),
            (t2.z, "b2.z"),
        ] {
            assert!(
                e.lo().is_finite() && e.hi().is_finite() && e.is_certified(),
                "{which} at the tie is not a usable enclosure: [{}, {}]",
                e.lo(),
                e.hi()
            );
        }
        for z in [half - 1e-6, half + 1e-6] {
            let (f1, _) = Vec3::new(r, 0.0, z).orthonormal_basis();
            for (e, v, which) in [
                (t1.x, f1.x, "b1.x"),
                (t1.y, f1.y, "b1.y"),
                (t1.z, f1.z, "b1.z"),
            ] {
                assert!(
                    e.lo() <= v && v <= e.hi(),
                    "{which}: the f64 frame at n.z = {z} gives {v}, outside [{}, {}]",
                    e.lo(),
                    e.hi()
                );
            }
        }
    }

    /// **Bounded and certified over every enclosure that is not a box
    /// around the zero vector** — `n.z` one-sided, straddling zero,
    /// strictly signed and degenerate, the enclosures a subdivision
    /// driver actually produces at a wall; boxes straddling the seam
    /// `|n.z| = max(|n.x|, |n.y|)/2`, where the answer is the hull of
    /// the two candidates; and a whole meridian, which the comparison
    /// still decides. **`n.x` and `n.y` carry width in every row**: a
    /// box whose horizontal components are POINTS cannot reach the case
    /// this row exists for, where a candidate's own length reaches zero
    /// over the box while the comparison is undecided.
    ///
    /// **The theorem, measured rather than implied**: the answer is
    /// unbounded only where the box contains the ZERO VECTOR, which
    /// names no direction. Each denominator is `max(|v|, k‖n‖)`, so its
    /// lower bound is zero only when `‖n‖`'s is. The three boxes below
    /// are the counterexamples that killed the earlier claim — that an
    /// unbounded answer needed a candidate vanishing IN the box — and
    /// they are bounded here, at the floor.
    ///
    /// The last part is a REGRESSION GUARD with teeth on the one
    /// ordering decision the construction makes: it measures the
    /// select-THEN-divide spelling directly and requires it to be
    /// unbounded at a straddled seam. The hull of two un-normalized
    /// candidates contains the zero vector there, so dividing it by its
    /// own norm enclosure manufactures a non-real from a question that
    /// is real at every point of the box (DL6). Dividing each candidate
    /// by its own floored length FIRST makes the same answer the hull
    /// of two bounded vectors. If someone reorders those two steps,
    /// this reds instead of going quiet.
    #[test]
    fn orthonormal_basis_is_bounded_over_z_enclosures() {
        use crate::interval::Interval;
        use crate::real::Bounds;

        let iv = Interval::from_f64;
        let ivb = Interval::from_bounds;
        // The seam's elevation at the azimuths this row sweeps.
        let seam = 0.5 * 2.0 / 5.0f64.sqrt();
        let stays_bounded = |e: Interval, which: &str, what: &str| {
            assert!(
                e.lo().is_finite() && e.hi().is_finite(),
                "{which} at {what} is unbounded: [{}, {}]",
                e.lo(),
                e.hi()
            );
            assert!(
                e.is_certified(),
                "{which} at {what} cannot decide: [{}, {}]",
                e.lo(),
                e.hi()
            );
        };
        let zs = [
            ("[0,0]", ivb(0.0, 0.0)),
            ("[-1e-9,1e-9]", ivb(-1e-9, 1e-9)),
            ("[0,0.5]", ivb(0.0, 0.5)),
            ("[-0.5,0]", ivb(-0.5, 0.0)),
            ("[0.9,1]", ivb(0.9, 1.0)),
            ("[-1,-0.9]", ivb(-1.0, -0.9)),
            ("[0,1e-30]", ivb(0.0, 1e-30)),
            // Tight, straddling the seam: the hull of two candidates,
            // which must still be bounded and certified.
            ("seam±1e-9", ivb(seam - 1e-9, seam + 1e-9)),
            ("-seam±1e-9", ivb(-seam - 1e-9, -seam + 1e-9)),
        ];
        // Every azimuth class the seam has, and `n.x`/`n.y` with WIDTH
        // — including the widths that straddle zero, where one
        // candidate's length reaches zero over the box.
        for (name, z) in zs {
            for (x, y) in [
                (0.0f64, 1.0f64),
                (1.0, 0.0),
                (0.6, 0.8),
                (
                    core::f64::consts::FRAC_1_SQRT_2,
                    core::f64::consts::FRAC_1_SQRT_2,
                ),
            ] {
                let r = (1.0 - z.hi() * z.hi()).max(0.0).sqrt();
                for w in [0.0f64, 1e-9, 0.25] {
                    let n = Vec3::new(ivb(x * r - w, x * r + w), ivb(y * r - w, y * r + w), z);
                    let (b1, b2) = n.orthonormal_basis();
                    let what = format!("n.z = {name}, (x, y) = ({x}, {y}), width {w}");
                    for (e, which) in [
                        (b1.x, "b1.x"),
                        (b1.y, "b1.y"),
                        (b1.z, "b1.z"),
                        (b2.x, "b2.x"),
                        (b2.y, "b2.y"),
                        (b2.z, "b2.z"),
                    ] {
                        stays_bounded(e, which, &what);
                    }
                }
            }
        }
        // **The three boxes the old theorem got wrong.** None contains
        // the zero vector; each straddles the comparison; each has a
        // candidate whose length reaches zero somewhere in the box, at
        // a different point from where the comparison is undecided.
        // They answered `[-inf, inf] Trv` on every component before the
        // floor.
        for (name, n) in [
            (
                "([-.5,.5],[-.5,.5],[.5,1])",
                Vec3::new(ivb(-0.5, 0.5), ivb(-0.5, 0.5), ivb(0.5, 1.0)),
            ),
            (
                "([-.1,.1],[.5,.6],[-.7,.7])",
                Vec3::new(ivb(-0.1, 0.1), ivb(0.5, 0.6), ivb(-0.7, 0.7)),
            ),
            (
                "([-.01,.01],[.5,.5],[-.55,.55])",
                Vec3::new(ivb(-0.01, 0.01), ivb(0.5, 0.5), ivb(-0.55, 0.55)),
            ),
        ] {
            let (b1, b2) = n.orthonormal_basis();
            for (e, which) in [
                (b1.x, "b1.x"),
                (b1.y, "b1.y"),
                (b1.z, "b1.z"),
                (b2.x, "b2.x"),
                (b2.y, "b2.y"),
                (b2.z, "b2.z"),
            ] {
                stays_bounded(e, which, name);
            }
        }
        // A whole meridian at the azimuth whose `e_y` candidate
        // degenerates: still DECIDED, because `max(|n.x|, |n.y|)/2` is
        // 1/2 there and `|n.z|` reaches it only at the top of the box.
        let (wide, _) = Vec3::new(iv(0.0), iv(1.0), ivb(0.0, 0.5)).orthonormal_basis();
        for (e, want, which) in [(wide.x, -1.0, "b1.x"), (wide.y, 0.0, "b1.y")] {
            assert!(
                e.lo() == want && e.hi() == want,
                "{which} over a whole meridian: [{}, {}] is not the exact {want}",
                e.lo(),
                e.hi()
            );
        }
        // The limit, and it is the whole limit: a box containing the
        // zero vector names no direction, and the answer is unbounded
        // there — a non-real out only where one went in (DL6).
        let (origin, _) =
            Vec3::new(ivb(-1.0, 1.0), ivb(-1.0, 1.0), ivb(-1.0, 1.0)).orthonormal_basis();
        assert!(
            !origin.x.lo().is_finite() || !origin.x.hi().is_finite(),
            "a box containing the zero vector answered boundedly: [{}, {}] — the \
             constructor's boundedness theorem names this box as its one exception",
            origin.x.lo(),
            origin.x.hi()
        );
        // The guard: a straddled seam, where the two un-divided
        // candidates' hull contains the zero vector.
        let n = Vec3::new(
            iv(2.0 / 5.0f64.sqrt()),
            iv(0.0),
            ivb(seam - 1e-9, seam + 1e-9),
        );
        let d = n.z.abs() - n.x.abs().max(n.y.abs()) * Interval::from_f64(0.5);
        let cz = Vec3::new(-n.y, n.x, Interval::zero());
        let cy = Vec3::new(n.z, Interval::zero(), -n.x);
        let hull = Vec3::new(
            d.select_le_zero(cz.x, cy.x),
            d.select_le_zero(cz.y, cy.y),
            d.select_le_zero(cz.z, cy.z),
        );
        let late = hull.normalize();
        assert!(
            !late.x.lo().is_finite() || !late.x.hi().is_finite() || !late.x.is_certified(),
            "select-then-normalize is supposed to fail at a straddled seam; it gave \
             [{}, {}] certified = {} — if this now holds, the guard is stale",
            late.x.lo(),
            late.x.hi(),
            late.x.is_certified()
        );
        // …and the shipped ordering is bounded and certified there.
        let (b1, _) = n.orthonormal_basis();
        stays_bounded(b1.x, "b1.x", "the straddled seam");
    }

    /// **The enclosure property over boxes that straddle the seam**: for
    /// every `f64` normal inside an `Interval` normal, the `f64` frame
    /// lies inside the `Interval` frame. That is the property the hull
    /// at an undecided comparison buys, and this row measures it where
    /// the hull actually happens — boxes drawn around the seam
    /// `|n.z| = max(|n.x|, |n.y|)/2`, at every azimuth, with widths from
    /// a picometre to a quarter.
    ///
    /// Deterministic: a fixed-seed LCG, so the draw is the same on every
    /// machine and every run (D9). The row asserts that the sweep
    /// actually REACHED the undecided case — a seam sweep that decided
    /// every box would pass vacuously — and that no sample escaped its
    /// enclosure.
    #[test]
    fn orthonormal_basis_encloses_the_f64_frame_over_seam_straddling_boxes() {
        use crate::interval::Interval;
        use crate::real::Bounds;

        let mut state: u64 = 0x5f3e_a1c7_0b19_2d4f;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64)
        };
        let mut straddled = 0usize;
        let mut samples = 0usize;
        for _ in 0..2000 {
            // A direction on the seam at a random azimuth, then nudged
            // off it by less than the box's own width.
            let az = next() * core::f64::consts::TAU;
            let (sa, ca) = az.sin_cos();
            let m = ca.abs().max(sa.abs());
            let rr = 1.0 / (1.0 + 0.25 * m * m).sqrt();
            let w = 10f64.powf(-12.0 + 11.6 * next());
            let sign = if next() < 0.5 { -1.0 } else { 1.0 };
            let c = Vec3::new(
                ca * rr + w * (next() - 0.5),
                sa * rr + w * (next() - 0.5),
                sign * (0.5 * m * rr + w * (next() - 0.5)),
            );
            let n = Vec3::new(
                Interval::from_bounds(c.x - w, c.x + w),
                Interval::from_bounds(c.y - w, c.y + w),
                Interval::from_bounds(c.z - w, c.z + w),
            );
            let d = n.z.abs() - n.x.abs().max(n.y.abs()) * Interval::from_f64(0.5);
            if d.lo() <= 0.0 && d.hi() > 0.0 {
                straddled += 1;
            }
            let (e1, e2) = n.orthonormal_basis();
            // Six `f64` points of the box: the centre and the corners
            // the comparison is most likely to split.
            for pick in 0..6usize {
                let at = |e: Interval, k: usize| match k {
                    0 => e.lo(),
                    1 => e.hi(),
                    _ => 0.5 * (e.lo() + e.hi()),
                };
                let p = Vec3::new(
                    at(n.x, pick % 3),
                    at(n.y, (pick / 3) % 3),
                    at(n.z, pick % 2),
                );
                let (f1, f2) = p.orthonormal_basis();
                samples += 1;
                for (e, v, which) in [
                    (e1.x, f1.x, "b1.x"),
                    (e1.y, f1.y, "b1.y"),
                    (e1.z, f1.z, "b1.z"),
                    (e2.x, f2.x, "b2.x"),
                    (e2.y, f2.y, "b2.y"),
                    (e2.z, f2.z, "b2.z"),
                ] {
                    assert!(
                        e.lo() <= v && v <= e.hi(),
                        "{which}: the f64 frame at {p:?} gives {v}, outside \
                         [{}, {}] for the box around {c:?} at width {w:e}",
                        e.lo(),
                        e.hi()
                    );
                }
            }
        }
        assert!(
            straddled >= 200,
            "the seam sweep only reached the undecided comparison {straddled} times \
             in 2000 boxes — the row would pass vacuously"
        );
        assert_eq!(samples, 12000);
    }

    /// **The equator, at the input the sign-transfer construction could
    /// not answer.** A VERTICAL plane's normal has `n.z = 0`, so
    /// `|n.z| = 0 ≤ max(|n.x|, |n.y|)/2` DECIDES: the frame is the
    /// EXACT in-plane horizontal, not a bounded hull of two
    /// hemispheres. The comparison reads a MAGNITUDE and not a sign
    /// bit, so `+0.0` and `−0.0` give the same answer and a point
    /// enclosure of either decides.
    ///
    /// The horizontal cap `n = ±e_z` is the other exact case, at the
    /// far end of the same comparison (`|n.z| = 1 > 0`).
    #[test]
    fn orthonormal_basis_at_a_vertical_plane_and_a_cap_is_exact() {
        use crate::interval::Interval;
        use crate::real::Bounds;

        let iv = |x: f64| Interval::from_f64(x);
        let exact = |e: Interval, want: f64, which: &str, n: (f64, f64, f64)| {
            assert!(
                e.lo() == want && e.hi() == want,
                "{which} at n = {n:?}: [{}, {}] is not the exact {want}",
                e.lo(),
                e.hi()
            );
        };
        for zero in [0.0f64, -0.0] {
            // Axis-aligned vertical walls: exact frames, both signs of
            // the zero, in both directions.
            for (x, y) in [(0.0f64, 1.0f64), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
                let n = Vec3::new(iv(x), iv(y), iv(zero));
                let (b1, b2) = n.orthonormal_basis();
                for (e, want, which) in [
                    (b1.x, -y, "b1.x"),
                    (b1.y, x, "b1.y"),
                    (b1.z, 0.0, "b1.z"),
                    (b2.x, 0.0, "b2.x"),
                    (b2.y, 0.0, "b2.y"),
                    (b2.z, 1.0, "b2.z"),
                ] {
                    exact(e, want, which, (x, y, zero));
                }
            }
            // A wall off the axes: not exact (the normalization rounds),
            // but tight — no hemisphere is hulled in.
            let (b1, _) = Vec3::new(iv(0.6), iv(0.8), iv(zero)).orthonormal_basis();
            for (e, which) in [(b1.x, "b1.x"), (b1.y, "b1.y"), (b1.z, "b1.z")] {
                assert!(
                    e.hi() - e.lo() <= 8.0 * f64::EPSILON,
                    "{which} at a wall is not tight: [{}, {}]",
                    e.lo(),
                    e.hi()
                );
            }
        }
        // The horizontal cap, both poles and both zeros in x and y.
        for zx in [0.0f64, -0.0] {
            for s in [1.0f64, -1.0] {
                let n = Vec3::new(iv(zx), iv(zx), iv(s));
                let (b1, b2) = n.orthonormal_basis();
                for (e, want, which) in [
                    (b1.x, s, "b1.x"),
                    (b1.y, 0.0, "b1.y"),
                    (b1.z, 0.0, "b1.z"),
                    (b2.x, 0.0, "b2.x"),
                    (b2.y, 1.0, "b2.y"),
                    (b2.z, 0.0, "b2.z"),
                ] {
                    exact(e, want, which, (zx, zx, s));
                }
            }
        }
    }

    /// The array doors put each component in its place and give back
    /// the bits they were handed: distinct components catch a swap,
    /// and `-0.0` plus two NaN payloads catch a door that computes
    /// rather than moves.
    #[test]
    fn array_doors_place_each_component_and_round_trip_its_bits() {
        let v = Vec3::from_array([1.0, 2.0, 3.0]);
        assert_eq!((v.x, v.y, v.z), (1.0, 2.0, 3.0), "Vec3::from_array order");
        assert_eq!(
            Vec3::new(4.0, 5.0, 6.0).to_array(),
            [4.0, 5.0, 6.0],
            "Vec3::to_array order"
        );
        let w = Vec2::from_array([7.0, 8.0]);
        assert_eq!((w.x, w.y), (7.0, 8.0), "Vec2::from_array order");
        assert_eq!(
            Vec2::new(9.0, 10.0).to_array(),
            [9.0, 10.0],
            "Vec2::to_array order"
        );

        let odd = [
            -0.0,
            f64::from_bits(0x7ff8_0000_dead_beef),
            f64::from_bits(0xfff4_0000_0000_0001),
        ];
        let bits = |a: [f64; 3]| a.map(f64::to_bits);
        assert_eq!(
            bits(Vec3::from_array(odd).to_array()),
            bits(odd),
            "Vec3 round trip"
        );
        let [a, b, _] = odd;
        assert_eq!(
            Vec2::from_array([a, b]).to_array().map(f64::to_bits),
            [a, b].map(f64::to_bits),
            "Vec2 round trip"
        );
    }

    /// The max-abs norm is the largest `|component|` wherever it sits and
    /// whatever its sign, and a NaN in any position poisons it — the
    /// inherent `f64::max` would drop the NaN, which this row reds.
    #[test]
    fn norm_inf_takes_the_largest_magnitude_from_every_position_and_keeps_nan() {
        for (v, want) in [
            (Vec3::new(-7.0, 3.0, 5.0), 7.0),
            (Vec3::new(3.0, -7.0, 5.0), 7.0),
            (Vec3::new(3.0, 5.0, -7.0), 7.0),
            (Vec3::new(-0.0, 0.0, -0.0), 0.0),
        ] {
            assert_eq!(v.norm_inf(), want, "Vec3::norm_inf of {v:?}");
            assert_eq!(
                v.norm_witness().to_bits(),
                v.norm_inf().to_bits(),
                "witness is the max-abs norm"
            );
        }
        for (v, want) in [(Vec2::new(-7.0, 3.0), 7.0), (Vec2::new(3.0, -7.0), 7.0)] {
            assert_eq!(v.norm_inf(), want, "Vec2::norm_inf of {v:?}");
        }
        for v in [
            Vec3::new(f64::NAN, 1.0, 2.0),
            Vec3::new(1.0, f64::NAN, 2.0),
            Vec3::new(1.0, 2.0, f64::NAN),
        ] {
            assert!(
                v.norm_inf().is_nan(),
                "a NaN component poisons Vec3::norm_inf: {v:?}"
            );
        }
        for v in [Vec2::new(f64::NAN, 1.0), Vec2::new(1.0, f64::NAN)] {
            assert!(
                v.norm_inf().is_nan(),
                "a NaN component poisons Vec2::norm_inf: {v:?}"
            );
        }
    }
}
