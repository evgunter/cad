//! Points of the 2-D/3-D affine spaces.
//!
//! See the [module docs](super) for the affine/linear split: these are the
//! location types. The algebra is the torsor structure and nothing more —
//! `Point − Point = Vec`, `Point ± Vec = Point`, affine combinations
//! ([`Point2::lerp`] / [`Point3::lerp`]). `Point + Point` and `Point * s`
//! do not typecheck, which is the type system enforcing "locations have no
//! linear structure" for us.

use core::ops::{Add, Sub};

use crate::linalg::{Vec2, Vec3};
use crate::real::Real;

/// A point of the 2-D affine space. There is no `From<Vec2<T>>` door;
/// the ruling and its reason are written once, at [`Point3`].
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Point2<T: Real> {
    /// The x coordinate (relative to [`Point2::origin`]).
    pub x: T,
    /// The y coordinate (relative to [`Point2::origin`]).
    pub y: T,
}

/// A point of the 3-D affine space.
///
/// There is no `From<Vec3<T>>` (nor `From<Vec2<T>>` for [`Point2`]): a
/// point is not a vector, and a conversion door would let a displacement
/// be read as a position at every `.into()`, so the location a
/// displacement `v` names from the chart's base point is spelled
/// `Point3::origin() + v`.
#[derive(Clone, Copy, Debug, crate::MapScalar)]
pub struct Point3<T: Real> {
    /// The x coordinate (relative to [`Point3::origin`]).
    pub x: T,
    /// The y coordinate (relative to [`Point3::origin`]).
    pub y: T,
    /// The z coordinate (relative to [`Point3::origin`]).
    pub z: T,
}

impl<T: Real> Point2<T> {
    /// Builds a point from its coordinates. A `const fn` (the doctest
    /// at [`Point3::new`] reads a constant of each of the four types).
    pub const fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    /// The point whose coordinates are `[x, y]`, in that order — the
    /// stored array form read as geometry. Destructures; no indexing.
    pub const fn from_array(a: [T; 2]) -> Self {
        let [x, y] = a;
        Self::new(x, y)
    }

    /// The coordinates as `[x, y]` — the inverse of
    /// [`Self::from_array`], bit for bit, every field bound by pattern
    /// (see [`Vec2::to_array`]).
    pub const fn to_array(self) -> [T; 2] {
        let Self { x, y } = self;
        [x, y]
    }

    /// The same point read at another scalar: `f` applied to each
    /// coordinate, in `x, y` order. A structural map — no arithmetic,
    /// so it is exact whenever `f` is (`Real::from_f64`,
    /// `Dual::constant`).
    ///
    /// Lifting an `f64` point into a lane is `p.map(T::from_f64)`,
    /// here and on the 3-D type.
    #[must_use]
    pub fn map<U: Real>(self, f: impl Fn(T) -> U) -> Point2<U> {
        Point2::new(f(self.x), f(self.y))
    }

    /// The coordinate origin — the base point of the chart that
    /// identifies the affine space with its coordinate tuples. Nothing
    /// geometric is special about it; it is the reference point the
    /// coordinate fields are relative to.
    pub fn origin() -> Self {
        Self::new(T::zero(), T::zero())
    }

    /// The affine combination `(1 − t)·self + t·other`, computed exactly
    /// as `self + (other − self) * t`.
    ///
    /// That formula choice (one difference, one scale, one add — not the
    /// two-products form) is deliberate: at `t = 0` the result is `self`
    /// bit-exactly (adding the zero vector; up to the sign of a zero
    /// coordinate), and at `t = 1` it is `other` up to one rounding of
    /// the difference-and-add round trip — the endpoint behavior curve
    /// evaluation wants. This is the one affine combination consumers
    /// need for M2 curve evaluation (parameter-line and chord points);
    /// `t` outside [0, 1] extrapolates on the same line, no clamping.
    ///
    /// **Its cost at an enclosure scalar**, so the choice is on the
    /// record where it is made: `self` is named twice — once in the
    /// difference, once in the sum — and the two mentions do not
    /// cancel, so the result is exact at `t = 0` and carries
    /// `2·width(self)` at `t = 1`, where the answer is `other` and
    /// `self` should not appear at all. The two-products form
    /// `self·(1 − t) + other·t` is exact at BOTH endpoints and pays for
    /// it by treating `t` and `1 − t` as independent whenever `t`
    /// itself carries width, which is the common case for a subdivision
    /// driver. The trade is decided in favour of the endpoint behaviour
    /// above; it is not an oversight. At `t = ½` it is [`Self::mid`]'s
    /// arithmetic, and that is the door for a middle.
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }

    /// The middle of the segment to `other`: [`crate::bracket_mid`] of
    /// each coordinate's pair, so a box's centre from its two corners is
    /// the same read.
    #[must_use]
    pub fn mid(self, other: Self) -> Self {
        Self::new(
            crate::bracket_mid((self.x, other.x)),
            crate::bracket_mid((self.y, other.y)),
        )
    }

    /// The componentwise minimum — the lower bounding-box corner of two
    /// points. Inherits [`Real::min`]'s lattice-not-control-flow
    /// contract: ties keep `self`'s coordinate, and **NaN propagates**
    /// per component (a poisoned coordinate poisons the corner).
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y))
    }

    /// The componentwise maximum — the upper bounding-box corner. Same
    /// contract as [`Point2::min`].
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y))
    }

    /// The squared distance to `other`: `(other − self).norm_squared()`
    /// (difference first, then the fixed-association dot — see
    /// [`Vec2::dot`]).
    pub fn distance_squared(self, other: Self) -> T {
        (other - self).norm_squared()
    }

    /// The distance to `other`: `(other − self).norm()`.
    pub fn distance(self, other: Self) -> T {
        (other - self).norm()
    }
}

impl<T: Real> Point3<T> {
    /// Builds a point from its coordinates.
    ///
    /// A `const fn` — the body is a struct literal and calls nothing on
    /// `T` — so a scene constant is spelled through this door rather
    /// than as a field literal. The same holds for every struct-literal
    /// constructor in this module — [`Point2::new`], [`Vec2::new`],
    /// [`Vec3::new`], [`Mat3::from_cols`], [`Affine3::from_parts`] —
    /// and for none of the others: `zero`, `origin`, `unit_*`,
    /// `identity` call `T::zero()`/`T::one()`, and a trait call in a
    /// `const fn` is not stable. This one example reads a constant of
    /// each of the six:
    ///
    /// ```
    /// use geom_core::{Affine3, Mat3, Point2, Point3, Vec2, Vec3};
    /// const P: Point3<f64> = Point3::new(1.0, 2.0, 3.0);
    /// const Q: Point2<f64> = Point2::new(4.0, 5.0);
    /// const D: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
    /// const E: Vec2<f64> = Vec2::new(1.0, 0.0);
    /// const U: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
    /// const V: Vec3<f64> = Vec3::new(0.0, 1.0, 0.0);
    /// const PLACE: Affine3<f64> =
    ///     Affine3::from_parts(Mat3::from_cols(U, V, D), Vec3::new(1.0, 2.0, 3.0));
    /// assert_eq!((P.x, P.y, P.z), (1.0, 2.0, 3.0));
    /// assert_eq!((Q.x, Q.y), (4.0, 5.0));
    /// assert_eq!((D.x, D.y, D.z), (0.0, 0.0, 1.0));
    /// assert_eq!((E.x, E.y), (1.0, 0.0));
    /// assert_eq!((PLACE.linear.c2.z, PLACE.translation.y), (1.0, 2.0));
    /// ```
    ///
    /// [`Mat3::from_cols`]: crate::Mat3::from_cols
    /// [`Affine3::from_parts`]: crate::Affine3::from_parts
    pub const fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }

    /// The point whose coordinates are `[x, y, z]`, in that order — the
    /// stored array form read as geometry. Destructures; no indexing.
    pub const fn from_array(a: [T; 3]) -> Self {
        let [x, y, z] = a;
        Self::new(x, y, z)
    }

    /// The coordinates as `[x, y, z]` — the inverse of
    /// [`Self::from_array`], bit for bit, every field bound by pattern
    /// (see [`Vec3::to_array`]).
    pub const fn to_array(self) -> [T; 3] {
        let Self { x, y, z } = self;
        [x, y, z]
    }

    /// The same point read at another scalar: `f` applied to each
    /// coordinate, in `x, y, z` order (see [`Point2::map`]).
    #[must_use]
    pub fn map<U: Real>(self, f: impl Fn(T) -> U) -> Point3<U> {
        Point3::new(f(self.x), f(self.y), f(self.z))
    }

    /// The coordinate origin — the base point of the chart that
    /// identifies the affine space with its coordinate tuples. Nothing
    /// geometric is special about it; it is the reference point the
    /// coordinate fields are relative to.
    pub fn origin() -> Self {
        Self::new(T::zero(), T::zero(), T::zero())
    }

    /// The affine combination `(1 − t)·self + t·other`, computed exactly
    /// as `self + (other − self) * t`.
    ///
    /// That formula choice (one difference, one scale, one add — not the
    /// two-products form) is deliberate: at `t = 0` the result is `self`
    /// bit-exactly (adding the zero vector; up to the sign of a zero
    /// coordinate), and at `t = 1` it is `other` up to one rounding of
    /// the difference-and-add round trip — the endpoint behavior curve
    /// evaluation wants. This is the one affine combination consumers
    /// need for M2 curve evaluation (parameter-line and chord points);
    /// `t` outside [0, 1] extrapolates on the same line, no clamping.
    ///
    /// **Its cost at an enclosure scalar**, so the choice is on the
    /// record where it is made: `self` is named twice — once in the
    /// difference, once in the sum — and the two mentions do not
    /// cancel, so the result is exact at `t = 0` and carries
    /// `2·width(self)` at `t = 1`, where the answer is `other` and
    /// `self` should not appear at all. The two-products form
    /// `self·(1 − t) + other·t` is exact at BOTH endpoints and pays for
    /// it by treating `t` and `1 − t` as independent whenever `t`
    /// itself carries width, which is the common case for a subdivision
    /// driver. The trade is decided in favour of the endpoint behaviour
    /// above; it is not an oversight. At `t = ½` it is [`Self::mid`]'s
    /// arithmetic, and that is the door for a middle.
    pub fn lerp(self, other: Self, t: T) -> Self {
        self + (other - self) * t
    }

    /// The middle of the segment to `other`: [`crate::bracket_mid`] of
    /// each coordinate's pair, so a box's centre from its two corners is
    /// the same read.
    #[must_use]
    pub fn mid(self, other: Self) -> Self {
        Self::new(
            crate::bracket_mid((self.x, other.x)),
            crate::bracket_mid((self.y, other.y)),
            crate::bracket_mid((self.z, other.z)),
        )
    }

    /// The componentwise minimum — the lower bounding-box corner of two
    /// points. Inherits [`Real::min`]'s lattice-not-control-flow
    /// contract: ties keep `self`'s coordinate, and **NaN propagates**
    /// per component (a poisoned coordinate poisons the corner).
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y), self.z.min(rhs.z))
    }

    /// The componentwise maximum — the upper bounding-box corner. Same
    /// contract as [`Point3::min`].
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y), self.z.max(rhs.z))
    }

    /// The squared distance to `other`: `(other − self).norm_squared()`
    /// (difference first, then the fixed-association dot — see
    /// [`Vec3::dot`]).
    pub fn distance_squared(self, other: Self) -> T {
        (other - self).norm_squared()
    }

    /// The distance to `other`: `(other − self).norm()`.
    pub fn distance(self, other: Self) -> T {
        (other - self).norm()
    }
}

/// **Exact equality of two points, the two questions it can be.** The
/// linear types carry no `PartialEq`: a coincidence the kernel decides is
/// a margin's (D10), and these are the two exact readings a caller may
/// still mean. Use [`Point3::equals_exactly`] for "is the difference
/// zero": the same value, `+0.0` one with `-0.0`, a NaN equal to nothing,
/// as a degenerate chord or a record's structural equality asks. Use
/// [`Point3::same_bits`] for "is this the same representation": a key
/// that must be a function of the bits (a dedupe handle) or a
/// reproducibility check, `-0.0` apart from `0.0` and a NaN equal to
/// itself. Neither is [`crate::bit_identity`], the channel through which
/// generic code asks whether two scalars of any `Real` are one
/// description: these read `f64` coordinates, which need no punning. Each
/// binds its type's fields by pattern, so a field added to the type is an
/// E0027 here rather than a coordinate the equality skips.
impl Point3<f64> {
    /// Every coordinate `==` (the type's docs): `+0.0` equals `-0.0`,
    /// and a NaN equals nothing. [`Self::same_bits`] is the
    /// representation question.
    #[must_use]
    pub fn equals_exactly(self, other: Self) -> bool {
        let (Self { x, y, z }, Self { x: u, y: v, z: w }) = (self, other);
        x == u && y == v && z == w
    }

    /// Every coordinate's bits equal (the type's docs): `-0.0` apart from
    /// `0.0`, and a NaN equal to the same NaN. [`Self::equals_exactly`] is
    /// the value question.
    #[must_use]
    pub fn same_bits(self, other: Self) -> bool {
        let (Self { x, y, z }, Self { x: u, y: v, z: w }) = (self, other);
        x.to_bits() == u.to_bits() && y.to_bits() == v.to_bits() && z.to_bits() == w.to_bits()
    }
}

/// [`Point3`]'s two exact equalities ([`Point3::equals_exactly`],
/// [`Point3::same_bits`]), in the plane.
impl Point2<f64> {
    /// Every coordinate `==` ([`Point3::equals_exactly`]).
    #[must_use]
    pub fn equals_exactly(self, other: Self) -> bool {
        let (Self { x, y }, Self { x: u, y: v }) = (self, other);
        x == u && y == v
    }

    /// Every coordinate's bits equal ([`Point3::same_bits`]).
    #[must_use]
    pub fn same_bits(self, other: Self) -> bool {
        let (Self { x, y }, Self { x: u, y: v }) = (self, other);
        x.to_bits() == u.to_bits() && y.to_bits() == v.to_bits()
    }
}

/// `Point − Point = Vec`: the displacement from `rhs` to `self` — the
/// defining map of the torsor structure.
impl<T: Real> Sub for Point2<T> {
    type Output = Vec2<T>;

    fn sub(self, rhs: Self) -> Vec2<T> {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// `Point + Vec = Point`: translation of a location by a displacement
/// (the torsor action; the vector goes on the right).
impl<T: Real> Add<Vec2<T>> for Point2<T> {
    type Output = Self;

    fn add(self, rhs: Vec2<T>) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

/// `Point − Vec = Point`: translation by the negated displacement,
/// componentwise subtraction (not `self + (−rhs)`; same value, one
/// rounding either way, but the direct form is the documented one).
impl<T: Real> Sub<Vec2<T>> for Point2<T> {
    type Output = Self;

    fn sub(self, rhs: Vec2<T>) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

/// `Point − Point = Vec`: the displacement from `rhs` to `self` — the
/// defining map of the torsor structure.
impl<T: Real> Sub for Point3<T> {
    type Output = Vec3<T>;

    fn sub(self, rhs: Self) -> Vec3<T> {
        Vec3::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

/// `Point + Vec = Point`: translation of a location by a displacement
/// (the torsor action; the vector goes on the right).
impl<T: Real> Add<Vec3<T>> for Point3<T> {
    type Output = Self;

    fn add(self, rhs: Vec3<T>) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

/// `Point − Vec = Point`: translation by the negated displacement,
/// componentwise subtraction (not `self + (−rhs)`; same value, one
/// rounding either way, but the direct form is the documented one).
impl<T: Real> Sub<Vec3<T>> for Point3<T> {
    type Output = Self;

    fn sub(self, rhs: Vec3<T>) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// **The two exact equalities part at a signed zero, a NaN and an
    /// underflowing difference**: `+0.0` and `-0.0` are one value and two
    /// representations; a NaN is no value and one representation; two
    /// points `1e-170` apart are two of each, where the norm of their
    /// difference underflows to zero. Red where either reader is the
    /// other, or reads the difference's norm.
    #[test]
    fn the_two_exact_equalities_part_at_a_signed_zero_a_nan_and_an_underflow() {
        // Each coordinate in turn: the origin with that one coordinate
        // set to `x`.
        let at = |k: usize, x: f64| {
            let mut c = [0.0; 3];
            c[k] = x;
            Point3::from_array(c)
        };
        let base = Point3::new(0.0, 0.0, 0.0);
        for k in 0..3 {
            let signed = at(k, -0.0);
            assert!(
                base.equals_exactly(signed) && !base.same_bits(signed),
                "coordinate {k}: ±0"
            );
            let nan = at(k, f64::NAN);
            assert!(
                !nan.equals_exactly(nan) && nan.same_bits(nan),
                "coordinate {k}: NaN"
            );
            let near = at(k, 1e-170);
            assert!(
                (near - base).norm() == 0.0,
                "coordinate {k}: the norm underflows"
            );
            assert!(
                !near.equals_exactly(base) && !near.same_bits(base),
                "coordinate {k}: 1e-170 apart"
            );
            let u = Vec3::from_array(signed.to_array());
            assert!(
                u.equals_exactly(Vec3::new(0.0, 0.0, 0.0))
                    && !u.same_bits(Vec3::new(0.0, 0.0, 0.0)),
                "Vec3 coordinate {k}: ±0"
            );
        }
        for k in 0..2 {
            let (mut c, mut d) = ([3.0; 2], [3.0; 2]);
            (c[k], d[k]) = (-0.0, 0.0);
            let (a, b) = (Point2::from_array(c), Point2::from_array(d));
            assert!(
                a.equals_exactly(b) && !a.same_bits(b),
                "Point2 coordinate {k}: ±0"
            );
            c[k] = f64::NAN;
            let u = Vec2::from_array(c);
            assert!(
                !u.equals_exactly(u) && u.same_bits(u),
                "Vec2 coordinate {k}: NaN"
            );
        }
    }

    /// Coordinate strategy — see `vec.rs::tests::coord` for the range
    /// rationale (session-box-like magnitudes, no −0.0).
    fn coord() -> impl Strategy<Value = f64> {
        (1.0e-3..1.0e3f64, any::<bool>()).prop_map(|(m, neg)| if neg { -m } else { m })
    }

    fn point3() -> impl Strategy<Value = Point3<f64>> {
        (coord(), coord(), coord()).prop_map(|(x, y, z)| Point3::new(x, y, z))
    }

    /// A generic consumer written against `Real` alone: the circumradius
    /// of a triangle, R = (|AB|·|BC|·|CA|) / (2·|AB × BC|) — in 2-D the
    /// cross magnitude is |perp_dot|. Exercises Point−Point, dot/norm,
    /// perp_dot, abs, and scalar arithmetic through the trait, proving
    /// the module is usable with no bound beyond `Real`.
    fn circumradius<T: Real>(a: Point2<T>, b: Point2<T>, c: Point2<T>) -> T {
        let ab = b - a;
        let bc = c - b;
        let ca = a - c;
        let twice_area = ab.perp_dot(bc).abs();
        (ab.norm() * bc.norm() * ca.norm()) / (T::from_f64(2.0) * twice_area)
    }

    #[test]
    fn generic_consumer_circumradius_at_f64() {
        // Right triangle with legs 3 and 4: hypotenuse 5, circumradius
        // 5/2 (the hypotenuse is a diameter). All arithmetic on these
        // inputs is exact: integer coordinates, exact squares and sums
        // (9+16=25), exact sqrt(25), product 60, division 60/24.
        let r = circumradius(
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(3.0, 4.0),
        );
        assert_eq!(r, 2.5);
    }

    #[test]
    fn point_vec_roundtrip_bit_exact_on_dyadic_samples() {
        // (p + v) − v == p is NOT a floating-point identity in general
        // (p + v rounds). It IS exact when every intermediate is exactly
        // representable; dyadic coordinates with few significand bits
        // and like exponents guarantee that, so the round trip must be
        // bit-exact on these samples.
        let p = Point3::new(1.5, -2.25, 1024.0);
        let v = Vec3::new(0.25, 4.5, -512.0);
        let q = (p + v) - v;
        assert_eq!(q.x.to_bits(), p.x.to_bits());
        assert_eq!(q.y.to_bits(), p.y.to_bits());
        assert_eq!(q.z.to_bits(), p.z.to_bits());
        let r = (p - v) + v;
        assert_eq!(r.x.to_bits(), p.x.to_bits());
        assert_eq!(r.y.to_bits(), p.y.to_bits());
        assert_eq!(r.z.to_bits(), p.z.to_bits());
    }

    /// A point read into a lane is `map` with the scalar's embedding,
    /// and each coordinate lands in its OWN slot, exactly: the point
    /// enclosure of its stored bits at the interval scalar, a constant
    /// carrying the same bits at the dual scalar. The coordinates are
    /// pairwise distinct, so a walk that crossed two slots is caught.
    #[test]
    fn map_lifts_each_coordinate_into_its_own_slot() {
        use crate::test_support::RawEnds as _;
        use crate::{Bounds, Dual64, Interval};
        let p2 = Point2::new(1.5, -3.0);
        let p3 = Point3::new(-2.25, 0.1, 7.0);
        let (i2, i3) = (p2.map(Interval::from_f64), p3.map(Interval::from_f64));
        let (d2, d3) = (p2.map(Dual64::from_f64), p3.map(Dual64::from_f64));
        let enclosed = [
            (i2.x, p2.x),
            (i2.y, p2.y),
            (i3.x, p3.x),
            (i3.y, p3.y),
            (i3.z, p3.z),
        ];
        for (got, want) in enclosed {
            let bits = (got.lo().to_bits(), got.hi().to_bits());
            assert_eq!(bits, (want.to_bits(), want.to_bits()), "{want}");
        }
        let constants = [
            (d2.x, p2.x),
            (d2.y, p2.y),
            (d3.x, p3.x),
            (d3.y, p3.y),
            (d3.z, p3.z),
        ];
        for (got, want) in constants {
            assert_eq!(got.value.to_bits(), want.to_bits(), "{want}");
            assert_eq!(got.deriv.to_bits(), 0.0_f64.to_bits(), "{want}");
        }
    }

    #[test]
    fn distance_three_four_five() {
        // Exact arithmetic throughout (integer coordinates, 9+16=25).
        let a = Point2::new(1.0, 2.0);
        let b = Point2::new(4.0, 6.0);
        assert_eq!(a.distance_squared(b), 25.0);
        assert_eq!(a.distance(b), 5.0);
        assert_eq!(b.distance(a), 5.0);
    }

    #[test]
    fn min_max_propagate_nan() {
        let a = Point2::new(f64::NAN, 1.0);
        let b = Point2::new(0.0, 2.0);
        let lo = a.min(b);
        let hi = a.max(b);
        assert!(lo.x.is_nan());
        assert_eq!(lo.y, 1.0);
        assert!(hi.x.is_nan());
        assert_eq!(hi.y, 2.0);
    }

    proptest! {
        /// lerp at t = 0 reproduces `self` bit-exactly: (other − self)·0
        /// is a signed zero in each component, and x + (±0.0) == x
        /// bitwise for every x except x == −0.0 (excluded by generation).
        #[test]
        fn lerp_at_zero_is_bit_exact(a in point3(), b in point3()) {
            let l = a.lerp(b, 0.0);
            prop_assert_eq!(l.x.to_bits(), a.x.to_bits());
            prop_assert_eq!(l.y.to_bits(), a.y.to_bits());
            prop_assert_eq!(l.z.to_bits(), a.z.to_bits());
        }

        /// lerp at t = 1 reproduces `other` to within the difference-and-
        /// add round trip: fl(b − a) errs ≤ u·|b − a| ≤ u·2e3 ≈ 2.2e-13
        /// (u = EPSILON/2, coordinates ≤ 1e3), the ·1.0 is exact, and the
        /// final add rounds once more at ≤ u·1e3 ≈ 1.1e-13 — a ~3.3e-13
        /// budget per coordinate. Asserted at 5e-12 for slack. This is
        /// the documented "near-exact at t = 1" endpoint behavior.
        #[test]
        fn lerp_at_one_is_near_exact(a in point3(), b in point3()) {
            let l = a.lerp(b, 1.0);
            prop_assert!((l.x - b.x).abs() <= 5e-12);
            prop_assert!((l.y - b.y).abs() <= 5e-12);
            prop_assert!((l.z - b.z).abs() <= 5e-12);
        }

        /// The torsor axiom (a + (b − a)) = b, in floating point only up
        /// to one rounding each in difference and add — the same budget
        /// as `lerp_at_one_is_near_exact` (lerp at t = 1 *is* this
        /// expression with an exact ·1.0 in the middle).
        #[test]
        fn difference_then_translate_recovers_target(a in point3(), b in point3()) {
            let r = a + (b - a);
            prop_assert!((r.x - b.x).abs() <= 5e-12);
            prop_assert!((r.y - b.y).abs() <= 5e-12);
            prop_assert!((r.z - b.z).abs() <= 5e-12);
        }

        /// min/max corners bound both points componentwise, and agree
        /// with the scalar lattice (selection: each corner coordinate is
        /// one of the inputs' coordinates).
        #[test]
        fn min_max_are_bbox_corners(a in point3(), b in point3()) {
            let lo = a.min(b);
            let hi = a.max(b);
            prop_assert!(lo.x <= a.x && lo.x <= b.x && (lo.x == a.x || lo.x == b.x));
            prop_assert!(lo.y <= a.y && lo.y <= b.y && (lo.y == a.y || lo.y == b.y));
            prop_assert!(lo.z <= a.z && lo.z <= b.z && (lo.z == a.z || lo.z == b.z));
            prop_assert!(hi.x >= a.x && hi.x >= b.x && (hi.x == a.x || hi.x == b.x));
            prop_assert!(hi.y >= a.y && hi.y >= b.y && (hi.y == a.y || hi.y == b.y));
            prop_assert!(hi.z >= a.z && hi.z >= b.z && (hi.z == a.z || hi.z == b.z));
        }

        /// distance is symmetric as a value: (b − a) and (a − b) are
        /// exact negations componentwise (IEEE: fl(x − y) = −fl(y − x)
        /// as values), squares kill the signs, and the summation order
        /// is unchanged — so even the bits agree here; asserted as
        /// values for robustness.
        #[test]
        fn distance_symmetric(a in point3(), b in point3()) {
            prop_assert_eq!(a.distance(b), b.distance(a));
            prop_assert_eq!(a.distance_squared(b), b.distance_squared(a));
        }
    }

    /// The point array doors place each coordinate and round-trip its
    /// bits (`-0.0` and a NaN payload included).
    #[test]
    fn array_doors_place_each_coordinate_and_round_trip_its_bits() {
        let p = Point3::from_array([1.0, 2.0, 3.0]);
        assert_eq!((p.x, p.y, p.z), (1.0, 2.0, 3.0), "Point3::from_array order");
        assert_eq!(
            Point3::new(4.0, 5.0, 6.0).to_array(),
            [4.0, 5.0, 6.0],
            "Point3::to_array order"
        );
        let q = Point2::from_array([7.0, 8.0]);
        assert_eq!((q.x, q.y), (7.0, 8.0), "Point2::from_array order");
        assert_eq!(
            Point2::new(9.0, 10.0).to_array(),
            [9.0, 10.0],
            "Point2::to_array order"
        );

        let odd = [-0.0, f64::from_bits(0x7ff8_0000_dead_beef), 5.0];
        assert_eq!(
            Point3::from_array(odd).to_array().map(f64::to_bits),
            odd.map(f64::to_bits),
            "Point3 round trip"
        );
        let [a, b, _] = odd;
        assert_eq!(
            Point2::from_array([a, b]).to_array().map(f64::to_bits),
            [a, b].map(f64::to_bits),
            "Point2 round trip"
        );
    }
}
