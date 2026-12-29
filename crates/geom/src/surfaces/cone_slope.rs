//! **A cone's opening, as its surface holds it** (DESIGN `[sizes]`): its
//! slope `k = tan α`, the generator's run off the axis per unit of rise
//! along it, with one fallible mint and no band.
//!
//! The slope and not the half-angle `α`, because a producer has the
//! ratio (a wall's `|Δr|/|Δz|`) and every reader wants one: `cos α` is
//! `1/√(1 + k²)` and `sin α` is `k/√(1 + k²)`, so no reader of a cone takes a
//! sine, and the cone's form `ρ² − k²h²` is a polynomial in what is
//! stored. An angle comes in by [`ConeSlope::from_half_angle`], and goes
//! out by [`ConeSlope::half_angle`].
//!
//! The mint's predicate is four exact reads of the representation, in
//! this order:
//!
//! - **Not poison** ([`Real::is_poison`]): NaN, or an empty or
//!   ill-formed enclosure.
//! - **Bounded** ([`Real::is_bounded`]): every value the scalar carries
//!   is a finite number.
//! - **Not at or below zero at every point** ([`Real::select_le_zero`]):
//!   `k = 0` is a line. At `f64` the read is `k > 0`, so both signed
//!   zeros refuse. At `Interval` it is `hi > 0`: an enclosure that
//!   straddles zero is a slope, and `[0, 0]` and `[−1, 0]` are not.
//! - **Not at or above [`FLAT`] at every point**, the same read of
//!   `FLAT − k`: a cone there is as wide as a plane. No finite slope is a
//!   plane's exactly, since its reciprocal is positive however wide the
//!   cone. What runs out is the angle: `FLAT` lies between the slope of
//!   the widest half-angle an `f64` states short of a right one, about
//!   `3.5e15`, and the slopes whose half-angle rounds to a right one,
//!   from about `5.8e15`. So the cones held are the ones that an angle
//!   states, a file's included, and each goes out as an angle that comes
//!   back in ([`ConeSlope::half_angle`]). Nothing a reader forms of a
//!   slope is near the ends of the finite numbers: `k⁴` is under
//!   `2^208`.
//!
//! The two ends are read against exact numbers, so the scalars refuse
//! the same points, and a lift of a slope is one. An enclosure is held
//! where some point of it is a slope, so its own ends may lie past the
//! range, and what is read off it is wide there and never false.
//!
//! None of the four is a band decision. Whether a cone is distinguished
//! from a line or from a plane *at a tolerance* is a reader's question,
//! decided where a reader needs it (`geom-brep`'s `aperture`); the mint
//! refuses only what no slope is. A refusal is typed, and the mint never
//! panics.
//!
//! No path builds a `ConeSlope` except the mint:
//!
//! ```compile_fail,E0423
//! let _ = geom::ConeSlope(0.5_f64);
//! ```
//!
//! ```compile_fail,E0277
//! let _: geom::ConeSlope<f64> = 0.5_f64.into();
//! ```

use core::fmt;

use geom_core::lift::{Lift, TryLift};
use geom_core::running::Rounded;
use geom_core::size::le_zero;
use geom_core::told::{Dimension, Tell, Told};
use geom_core::{Notation, Point3, Real, SizeRole};

/// The slope that is as wide as a plane to the mint, `2^52`: every
/// half-angle under [`RIGHT`] has a slope below it, and every slope below
/// it a half-angle under [`RIGHT`].
pub const FLAT: f64 = geom_core::pow2(52);

/// π/2 as [`ConeSlope::from_half_angle`] reads it: the `f64` nearest it,
/// which lies below it.
pub const RIGHT: f64 = core::f64::consts::FRAC_PI_2;

/// **A cone's slope `k = tan α`**, positive and short of a plane's (the
/// module docs): the generator's radius per unit of height
/// from the apex. The field is private; [`ConeSlope::of`] mints it.
#[derive(Clone, Copy)]
pub struct ConeSlope<T>(T);

/// A slope renders as its number, so a reading of a surface by its
/// `Debug` (a digest, a memo key, a refusal's payload) is the one a
/// bare scalar gives.
impl<T: fmt::Debug> fmt::Debug for ConeSlope<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// **Why a value is not a [`ConeSlope`]**: which read failed, with the
/// value where it reads.
#[derive(Clone, Debug, PartialEq)]
pub enum ConeSlopeRefusal {
    /// At or below zero at every point, and reaching zero: the cone is
    /// a line.
    Zero {
        /// The value refused.
        slope: Told,
    },
    /// Below zero at every point.
    Negative {
        /// The value refused.
        slope: Told,
    },
    /// At or above [`FLAT`] at every point: the cone is a plane.
    Flat {
        /// The value refused.
        slope: Told,
    },
    /// The scalar's poison: NaN, or an empty or ill-formed enclosure.
    NaN,
    /// Some value it carries is not a finite number.
    Unbounded {
        /// The value refused.
        slope: Told,
    },
}

impl Tell for ConeSlopeRefusal {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (slope, why) = match self {
            Self::Zero { slope } => (slope, "is not positive"),
            Self::Negative { slope } => (slope, "is negative"),
            Self::Flat { slope } => (slope, "is as wide as a plane's"),
            Self::NaN => return f.write_str("slope is not a number"),
            Self::Unbounded { slope } => (slope, "is not a finite number"),
        };
        write!(f, "slope {} {why}", slope.told_in(notation))
    }
}

impl fmt::Display for ConeSlopeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl core::error::Error for ConeSlopeRefusal {}

/// **Why an angle is no cone's half-angle**
/// ([`ConeSlope::from_half_angle`]): which read failed, with the angle
/// where it reads, exactly as it was given.
#[derive(Clone, Debug, PartialEq)]
pub enum HalfAngleRefusal {
    /// At or below zero at every point, and reaching zero: the cone is
    /// a line.
    Zero {
        /// The angle refused.
        angle: Told,
    },
    /// Below zero at every point.
    Negative {
        /// The angle refused.
        angle: Told,
    },
    /// At or above [`RIGHT`] at every point, and reaching it: the cone
    /// is a plane. An enclosure that reaches past a right angle is told
    /// so too, since no slope bounds it.
    Right {
        /// The angle refused.
        angle: Told,
    },
    /// Above [`RIGHT`] at every point.
    PastRight {
        /// The angle refused.
        angle: Told,
    },
    /// The scalar's poison: NaN, or an empty or ill-formed enclosure.
    NaN,
    /// Some value it carries is not a finite number.
    Unbounded {
        /// The angle refused.
        angle: Told,
    },
}

impl Tell for HalfAngleRefusal {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (angle, why) = match self {
            Self::Zero { angle } => (angle, "is not positive"),
            Self::Negative { angle } => (angle, "is negative"),
            Self::Right { angle } => (angle, "is not below a quarter turn"),
            Self::PastRight { angle } => (angle, "is past a quarter turn"),
            Self::NaN => return f.write_str("half-angle is not a number"),
            Self::Unbounded { angle } => (angle, "is not a finite angle"),
        };
        write!(f, "half-angle {} {why}", angle.told_in(notation))
    }
}

impl fmt::Display for HalfAngleRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl core::error::Error for HalfAngleRefusal {}

/// How `x` stands to the open range above zero, by one exact read of it
/// and one of its negation: inside, at the end, or past it.
fn at_the_end<T: Real>(x: T) -> Option<End> {
    if le_zero(x) != Some(true) {
        return None;
    }
    Some(if le_zero(T::zero() - x) == Some(false) {
        End::Past
    } else {
        End::Reached
    })
}

/// Which side of an end of its range a refused value lies on
/// ([`at_the_end`]).
enum End {
    /// It reaches the end.
    Reached,
    /// It is past the end at every point.
    Past,
}

impl<T: Real> ConeSlope<T> {
    /// **The one mint, at a computed value**: `slope`, which the kernel
    /// derived, told on the grid ([`SizeRole::Computed`]).
    ///
    /// # Errors
    ///
    /// As [`ConeSlope::of`].
    pub fn new(slope: T) -> Result<Self, ConeSlopeRefusal> {
        Self::of(slope, SizeRole::Computed)
    }

    /// **The one mint, at a given value**: `slope`, the caller's own
    /// number, told exactly as received ([`SizeRole::Given`]).
    ///
    /// # Errors
    ///
    /// As [`ConeSlope::of`].
    pub fn given(slope: T) -> Result<Self, ConeSlopeRefusal> {
        Self::of(slope, SizeRole::Given)
    }

    /// **The one mint**: `slope` as a cone's, or which read it fails
    /// (the module docs), a refusal telling it in `role`.
    ///
    /// # Errors
    ///
    /// [`ConeSlopeRefusal::NaN`] where `slope` is the scalar's poison;
    /// [`ConeSlopeRefusal::Unbounded`] where it carries a value that is
    /// not a finite number; [`ConeSlopeRefusal::Negative`] or
    /// [`ConeSlopeRefusal::Zero`] where it is at or below zero at every
    /// point; [`ConeSlopeRefusal::Flat`] where it is at or above
    /// [`FLAT`] at every point.
    pub fn of(slope: T, role: SizeRole) -> Result<Self, ConeSlopeRefusal> {
        if slope.is_poison() {
            return Err(ConeSlopeRefusal::NaN);
        }
        let told = || match role {
            SizeRole::Given => Told::given(&slope, Dimension::Dimensionless),
            SizeRole::Computed => Told::computed(&slope, Dimension::Dimensionless),
        };
        if !slope.is_bounded() {
            return Err(ConeSlopeRefusal::Unbounded { slope: told() });
        }
        match at_the_end(slope) {
            Some(End::Reached) => return Err(ConeSlopeRefusal::Zero { slope: told() }),
            Some(End::Past) => return Err(ConeSlopeRefusal::Negative { slope: told() }),
            None => {}
        }
        if at_the_end(T::from_f64(FLAT) - slope).is_some() {
            return Err(ConeSlopeRefusal::Flat { slope: told() });
        }
        Ok(Self(slope))
    }

    /// **The one way in for an angle**: the slope of the cone whose
    /// half-angle between axis and generator is `angle`, the caller's or
    /// the file's own number, in radians. `angle` is read as the slope
    /// is, against zero and [`RIGHT`], before its tangent is taken: at a
    /// right angle the tangent of the nearest `f64` is a finite number.
    ///
    /// # Errors
    ///
    /// [`HalfAngleRefusal`], telling `angle` exactly as received.
    pub fn from_half_angle(angle: T) -> Result<Self, HalfAngleRefusal> {
        if angle.is_poison() {
            return Err(HalfAngleRefusal::NaN);
        }
        let told = || Told::given(&angle, Dimension::Angle);
        if !angle.is_bounded() {
            return Err(HalfAngleRefusal::Unbounded { angle: told() });
        }
        match at_the_end(angle) {
            Some(End::Reached) => return Err(HalfAngleRefusal::Zero { angle: told() }),
            Some(End::Past) => return Err(HalfAngleRefusal::Negative { angle: told() }),
            None => {}
        }
        match at_the_end(T::from_f64(RIGHT) - angle) {
            Some(End::Reached) => return Err(HalfAngleRefusal::Right { angle: told() }),
            Some(End::Past) => return Err(HalfAngleRefusal::PastRight { angle: told() }),
            None => {}
        }
        // A point inside the range has a tangent the mint holds. An
        // enclosure's tangent has no end where it reaches a right angle,
        // on either side. What lies below zero is no cone's, so it is cut
        // off, and what still has no end reaches the right angle above.
        Self::new(angle.tan())
            .or_else(|_| Self::new(angle.max(T::zero()).tan()))
            .map_err(|_| HalfAngleRefusal::Right { angle: told() })
    }

    /// **A fixture's slope**, minted by the one mint.
    ///
    /// # Panics
    ///
    /// Where `slope` is no cone's.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(slope: T) -> Self {
        match Self::given(slope) {
            Ok(held) => held,
            Err(e) => panic!("a fixture's slope is none: {e}"),
        }
    }

    /// **The slope of a fixture that states its half-angle**
    /// ([`ConeSlope::from_half_angle`]).
    ///
    /// # Panics
    ///
    /// Where `angle` is no half-angle.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture_half_angle(angle: T) -> Self {
        match Self::from_half_angle(angle) {
            Ok(held) => held,
            Err(e) => panic!("a fixture's half-angle is none: {e}"),
        }
    }

    /// **[`ConeSlope::fixture_half_angle`] at any scalar**: read at
    /// `f64`, and embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`ConeSlope::fixture_half_angle`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_half_angle_at(angle: f64) -> Self {
        ConeSlope::<f64>::fixture_half_angle(angle).lifted(&geom_core::lift::Embed)
    }

    /// The slope `k = tan α`.
    #[must_use]
    pub fn get(self) -> T {
        self.0
    }

    /// **The one way out for an angle**: the half-angle `α`, in radians,
    /// for a file or a person that wants one. A cone whose angle was
    /// given gives it back to within a rounding or two, and not bit for
    /// bit. No geometry reads it.
    #[must_use]
    pub fn half_angle(self) -> T {
        self.0.atan()
    }

    /// `(sin α, cos α)` ([`Real::slope_sin_cos`]).
    #[must_use]
    pub fn sin_cos(self) -> (T, T) {
        self.0.slope_sin_cos()
    }

    /// **`(cos α, sin α)` as the unit pair it is**: the generator's
    /// direction in its meridian plane, the axis first.
    #[must_use]
    pub fn heading(self) -> geom_core::UnitVec2<T> {
        geom_core::UnitVec2::of_slope(self.0)
    }

    /// `sin α = k/√(1 + k²)`.
    #[must_use]
    pub fn sin(self) -> T {
        self.sin_cos().0
    }

    /// `cos α = 1/√(1 + k²)`.
    #[must_use]
    pub fn cos(self) -> T {
        self.sin_cos().1
    }

    /// `(sin²α, cos²α)`: the pair squared, so a reader that holds
    /// [`ConeSlope::sin_cos`] and squares it has the same bits.
    #[must_use]
    pub fn squares(self) -> (T, T) {
        let (sin, cos) = self.sin_cos();
        (sin.powi(2), cos.powi(2))
    }

    /// [`ConeSlope::sin_cos`], each with a bound on its rounding: an ulp of
    /// itself ([`Real::slope_sin_cos`]), `2u`.
    #[must_use]
    pub fn running_sin_cos(self) -> (Rounded<T>, Rounded<T>) {
        let (sin, cos) = self.sin_cos();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let ulp = |x: T| x * T::from_f64(2.0 * geom_core::UNIT_ROUNDOFF);
        (
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            Rounded::exact(sin).with_charge(ulp(sin.abs())),
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            Rounded::exact(cos).with_charge(ulp(cos)),
        )
    }

    /// `sin(α − β)` against the cone of half-angle `β`:
    /// `(k − l)·cos α·cos β`, so near slopes read to their difference's
    /// own digits, and its sign is the difference's.
    #[must_use]
    pub fn sine_from(self, other: Self) -> T {
        (self.0 - other.0) * (self.cos() * other.cos())
    }

    /// `cos²α − cos²β` against the cone of half-angle `β`:
    /// `(l − k)(l + k)·cos²α·cos²β`, off the slopes' difference, so
    /// nothing of unit size cancels.
    #[must_use]
    pub fn cosine_squares_less(self, other: Self) -> T {
        (other.0 - self.0) * (other.0 + self.0) * (self.squares().1 * other.squares().1)
    }

    /// `cos α − cos β` against the cone of half-angle `β`, off the
    /// squares' difference ([`ConeSlope::cosine_squares_less`]).
    #[must_use]
    pub fn cosine_less(self, other: Self) -> T {
        self.cosine_squares_less(other) / (self.cos() + other.cos())
    }

    /// **How far a point stands from the cone of this slope, signed**:
    /// positive outside the cone and negative inside, where the axis runs.
    /// The point is `rho` off the axis, at a height where the cone's signed
    /// radius is `radius` ([`super::Cone::radius_at`]). The one statement of
    /// that distance; [`super::Cone::signed_distance`] reads it at a point.
    ///
    /// The cone is one half of the double cone, so in the point's meridian
    /// half-plane it is a ray from the apex, the ruling. The foot on the
    /// ruling's line stands `s = z·cos α + ρ·sin α` along it from the apex,
    /// `z` the point's height above the apex, and the point is
    /// `e = ρ·cos α − z·sin α` off that line. Where `s ≥ 0` the foot is on the
    /// ruling, and the distance is `e`. Where `s < 0` the nearest point is the
    /// apex, `√(ρ² + z²) = √(e² + s²)` away, and the point is outside. It is
    /// the distance itself either way, so it proves a point on the cone and
    /// off it alike.
    ///
    /// `e` is taken as `(ρ − radius)·cos α`, the difference before the
    /// cosine, so beside the cone its rounding is the distance's own and not
    /// `ρ`'s. The height above the apex is formed only to ask which case it
    /// is, and for a point behind the apex.
    #[must_use]
    pub fn signed_distance(self, rho: T, radius: T) -> T {
        let above = radius / self.0;
        (T::zero() - self.along_ruling(rho, radius).abs()).select_le_zero(
            (rho - radius) * self.cos(),
            (rho.powi(2) + above.powi(2)).sqrt(),
        )
    }

    /// [`Self::signed_distance`] at `p`, for a reader that holds a cone as
    /// its axis **from its apex** and its slope.
    #[must_use]
    pub fn signed_distance_about(self, axis: crate::Line<T>, p: Point3<T>) -> T {
        let q = p - axis.origin;
        let h = q.dot(axis.dir.get());
        self.signed_distance((q - axis.dir.get() * h).norm(), h * self.0)
    }

    /// `s`, how far along the ruling from the apex a point's foot on the
    /// ruling's line stands, the point named as [`Self::signed_distance`]
    /// has it. Where it is negative the point is behind the apex, which is
    /// then the cone's nearest point to it.
    #[must_use]
    pub fn along_ruling(self, rho: T, radius: T) -> T {
        (radius / self.0 + rho * self.0) * self.cos()
    }

    /// **Where the point `at + by` stands to the cone of this slope at
    /// `apex` along `k`** ([`Real::cone_foot`], which takes the slope as a
    /// bare number since `geom-core` has no surface to name).
    #[must_use]
    pub fn foot(
        self,
        (at, by): ([T; 3], [T; 3]),
        apex: [T; 3],
        k: [T; 3],
    ) -> geom_core::ConeFoot<T> {
        T::cone_foot(at, by, apex, k, self.0)
    }

    /// **This slope at another scalar**, through a sealed lift
    /// ([`Lift`]), minted there by the one mint.
    ///
    /// # Panics
    ///
    /// Where the lifted value is no slope: a lift carries the same
    /// number, and the mint reads both ends the same at every scalar,
    /// so a refusal is a defect in the lift (or in a test's stated
    /// map).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> ConeSlope<U> {
        #[allow(clippy::expect_used)]
        ConeSlope::new(lift.of(self.0)).expect("a lift takes a slope to a slope")
    }

    /// **This slope at another scalar, where the lift has an image for
    /// it** ([`TryLift`]): `None` where it has none.
    ///
    /// # Panics
    ///
    /// As [`ConeSlope::lifted`].
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<ConeSlope<U>> {
        #[allow(clippy::expect_used)]
        lift.try_of(self.0)
            .map(|x| ConeSlope::new(x).expect("a lift takes a slope to a slope"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cone_slope_rows {
    use super::{ConeSlope, ConeSlopeRefusal as S, FLAT, HalfAngleRefusal as R, RIGHT};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{Certified, CertifiedPoint, Embed, Stated, StatedTry};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual64, Interval, Real, SizeRole};

    fn below(x: f64) -> f64 {
        f64::from_bits(x.to_bits() - 1)
    }

    fn above(x: f64) -> f64 {
        f64::from_bits(x.to_bits() + 1)
    }

    fn width(x: Interval) -> f64 {
        x.hi() - x.lo()
    }

    /// Which refusal of a slope, without its payload.
    fn class(got: Result<ConeSlope<impl Real>, S>) -> &'static str {
        match got {
            Ok(_) => "held",
            Err(S::Zero { .. }) => "zero",
            Err(S::Negative { .. }) => "negative",
            Err(S::Flat { .. }) => "flat",
            Err(S::NaN) => "nan",
            Err(S::Unbounded { .. }) => "unbounded",
        }
    }

    /// Which refusal of an angle, without its payload.
    fn angle_class(got: Result<ConeSlope<impl Real>, R>) -> &'static str {
        match got {
            Ok(_) => "held",
            Err(R::Zero { .. }) => "zero",
            Err(R::Negative { .. }) => "negative",
            Err(R::Right { .. }) => "right",
            Err(R::PastRight { .. }) => "past right",
            Err(R::NaN) => "nan",
            Err(R::Unbounded { .. }) => "unbounded",
        }
    }

    /// **The mint's table at `f64`**: each end refuses as itself, one
    /// ulp inside either end is held bit for bit with a positive sine
    /// and cosine, and what is outside the range, NaN and `±∞` refuse,
    /// each as what it is.
    ///
    /// Mutants: the upper read dropped or taken past [`FLAT`] (the row
    /// at it mints, and its cosine reads zero); the lower read admitting
    /// zero (`±0` mint); either end read with a tolerance.
    #[test]
    fn the_mint_refuses_what_no_slope_is() {
        let read = |x: f64| class(ConeSlope::given(x));
        assert_eq!(read(0.0), "zero");
        assert_eq!(read(-0.0), "zero");
        assert_eq!(read(-f64::from_bits(1)), "negative");
        assert_eq!(read(-1.0), "negative");
        assert_eq!(read(FLAT), "flat");
        assert_eq!(read(f64::MAX), "flat");
        assert_eq!(read(f64::NAN), "nan");
        assert_eq!(read(f64::INFINITY), "unbounded");
        assert_eq!(read(f64::NEG_INFINITY), "unbounded");
        for held in [f64::from_bits(1), f64::MIN_POSITIVE, 1.0, 1e15, below(FLAT)] {
            let slope = ConeSlope::given(held).expect("inside the range");
            assert_eq!(slope.get().to_bits(), held.to_bits(), "{held:e}");
            let (sin, cos) = slope.sin_cos();
            assert!(
                sin > 0.0 && sin <= 1.0 && cos > 0.0 && cos <= 1.0,
                "{held:e}: {sin:e}, {cos:e}"
            );
        }
    }

    /// **The mint's table at `Interval`**: an enclosure is admitted
    /// where it is not wholly outside the range. One that straddles an
    /// end is a slope; one that only touches an end from outside, or
    /// lies beyond it, is not; one reaching `∞` is unbounded.
    ///
    /// Mutant: an end read at the enclosure's far side (`lo > 0`, or
    /// `hi < FLAT`) refuses the straddles.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let read = |lo: f64, hi: f64| class(ConeSlope::new(Interval::from_bounds(lo, hi)));
        assert_eq!(read(0.25, 0.75), "held");
        assert_eq!(read(-1.0, 0.25), "held", "a straddle of zero");
        assert_eq!(read(1.0, f64::MAX), "held", "a straddle of a plane's");
        assert_eq!(read(0.0, f64::from_bits(1)), "held");
        assert_eq!(read(below(FLAT), FLAT), "held");
        assert_eq!(read(0.0, 0.0), "zero");
        assert_eq!(read(-1.0, 0.0), "zero", "reaching zero from below");
        assert_eq!(read(-2.0, -1.0), "negative");
        assert_eq!(read(FLAT, f64::MAX), "flat");
        assert_eq!(read(0.5, f64::INFINITY), "unbounded");
        assert_eq!(class(ConeSlope::new(Interval::from_f64(f64::NAN))), "nan");
        let held = ConeSlope::new(Interval::from_bounds(0.25, 0.75)).unwrap();
        assert_eq!((held.get().lo(), held.get().hi()), (0.25, 0.75));
    }

    /// **The scalars refuse the same points**, stated as a slope and as
    /// an angle: every `f64` the tables name reads the same at `f64`,
    /// embedded at `Interval`, and as a constant jet, so a lift of a
    /// slope is one.
    #[test]
    fn a_point_reads_the_same_at_every_scalar() {
        let tiny = f64::from_bits(1);
        for x in [
            -1.0,
            -0.0,
            0.0,
            tiny,
            0.5,
            1e15,
            below(FLAT),
            FLAT,
            f64::MAX,
        ] {
            let at_f64 = class(ConeSlope::new(x));
            assert_eq!(
                class(ConeSlope::new(Interval::from_f64(x))),
                at_f64,
                "{x:e}"
            );
            assert_eq!(class(ConeSlope::new(Dual64::constant(x))), at_f64, "{x:e}");
        }
        let (inside, past) = (below(RIGHT), above(RIGHT));
        for x in [-1.0, -0.0, 0.0, tiny, 0.5, inside, RIGHT, past, 2.0] {
            let at_f64 = angle_class(ConeSlope::from_half_angle(x));
            let at_iv = ConeSlope::from_half_angle(Interval::from_f64(x));
            let at_dual = ConeSlope::from_half_angle(Dual64::constant(x));
            assert_eq!(angle_class(at_iv), at_f64, "{x:e}");
            assert_eq!(angle_class(at_dual), at_f64, "{x:e}");
        }
    }

    /// **The angle door's table**: an angle strictly inside `(0, RIGHT)`
    /// is the slope of its tangent, and any other refuses as what it is.
    /// An enclosure that reaches a right angle has no bounded slope, however
    /// little of it does.
    ///
    /// Mutant: the upper read dropped mints a right angle at the slope
    /// `1.6e16` of its nearest `f64`, and `2.0` as a negative slope.
    #[test]
    fn the_angle_door_refuses_what_no_half_angle_is() {
        let read = |x: f64| angle_class(ConeSlope::from_half_angle(x));
        assert_eq!(read(0.0), "zero");
        assert_eq!(read(-1.0), "negative");
        assert_eq!(read(RIGHT), "right");
        assert_eq!(read(above(RIGHT)), "past right");
        assert_eq!(read(core::f64::consts::PI), "past right");
        assert_eq!(read(f64::NAN), "nan");
        assert_eq!(read(f64::INFINITY), "unbounded");
        for held in [f64::from_bits(1), 0.5, below(RIGHT)] {
            let slope = ConeSlope::from_half_angle(held).expect("inside the range");
            assert_eq!(slope.get().to_bits(), held.tan().to_bits(), "{held:e}");
        }
        let wide = |lo, hi| angle_class(ConeSlope::from_half_angle(Interval::from_bounds(lo, hi)));
        assert_eq!(wide(0.25, 0.75), "held");
        assert_eq!(wide(-1.0, 0.25), "held", "a straddle of zero");
        assert_eq!(
            wide(-2.0, 0.5),
            "held",
            "a straddle from past a right angle"
        );
        assert_eq!(wide(-2.0, 2.0), "right");
        assert_eq!(wide(below(RIGHT), RIGHT), "right");
        assert_eq!(wide(1.0, 2.0), "right", "a straddle of a quarter turn");
        assert_eq!(wide(RIGHT, 2.0), "right");
        assert_eq!(wide(above(RIGHT), 2.0), "past right");
    }

    /// **A needle's cosine is the exact one's nearest `f64`**, so a
    /// height read down a wall whose apex is millions of metres off lands
    /// where the wall's rounding puts it. Below `k = 1e-5` the exact
    /// cosine is `1 − k²/2` to a tenth of a rounding.
    ///
    /// Mutant: the pair read as the reciprocal of a rounded root, which stands a
    /// rounding off at some.
    #[test]
    fn a_needles_cosine_is_the_exact_ones_nearest() {
        for i in 1..=2000 {
            let k = f64::from(i) * 5e-9;
            assert_eq!(ConeSlope::fixture(k).cos(), 1.0 - 0.5 * k * k, "k = {k:e}");
        }
    }

    /// **An angle comes back to within four of its own ulps**, from a
    /// needle to one ulp short of a right angle, and one that has made
    /// the trip makes it again to the same bound of where it began.
    ///
    /// Mutant: a door that reads or answers in degrees, or takes the
    /// half-angle's sine for its tangent.
    #[test]
    fn an_angle_goes_in_and_comes_out() {
        let sweep = (1..1570).map(|i| f64::from(i) * 1e-3);
        for angle in sweep.chain([1e-300, 1e-9, below(RIGHT)]) {
            let trip = |x: f64| ConeSlope::from_half_angle(x).unwrap().half_angle();
            let (once, twice) = (trip(angle), trip(trip(angle)));
            for back in [once, twice] {
                assert!(
                    (back - angle).abs() <= 4.0 * f64::EPSILON * angle,
                    "{angle:e} came back as {back:e}"
                );
            }
        }
    }

    /// **Every slope held goes out as an angle that comes back in**: the
    /// mint ends short of the slopes whose half-angle rounds to a right
    /// one, and past the widest angle's. Mutants: an end at `2^53`, whose
    /// slopes go out as a right angle; at `2^51`, which refuses the
    /// widest angle's.
    #[test]
    fn every_slope_held_goes_out_as_an_angle_that_comes_back() {
        let wide = (0..=2000).map(|i| below(FLAT) * (1.0 - f64::from(i) * 4e-4));
        let ends = [f64::from_bits(1), f64::MIN_POSITIVE, 1.0, 1e9];
        for k in wide.filter(|k| *k > 0.0).chain(ends) {
            let angle = ConeSlope::fixture(k).half_angle();
            assert!(angle < RIGHT, "{k:e} goes out as {angle:e}");
            assert!(ConeSlope::from_half_angle(angle).is_ok(), "{k:e}");
        }
        assert!(below(RIGHT).tan() < FLAT);
    }

    /// Two openings as their slopes compare, `tan α = 3/4` against
    /// `tan β = 1/2`: `sin(α − β) = 2/(5√5)`, `cos²α − cos²β = 16/25 − 4/5`,
    /// `cos α − cos β = 4/5 − 2/√5`, and `(sin²α, cos²α) = (9/25, 16/25)`.
    ///
    /// Mutants: `sine_from` with its difference turned about; `squares`
    /// answering `k·cos²α` for `sin²α`.
    #[test]
    fn two_openings_compare_as_their_closed_forms_say() {
        let (a, b) = (ConeSlope::fixture(0.75_f64), ConeSlope::fixture(0.5_f64));
        let near = |what: &str, got: f64, want: f64| {
            let off = (got - want).abs();
            assert!(
                off <= 4.0 * f64::EPSILON * want.abs(),
                "{what}: {got:e} against {want:e}"
            );
        };
        let sine = 0.4 / 5.0_f64.sqrt();
        near("sin(α − β)", a.sine_from(b), sine);
        near("sin(β − α)", b.sine_from(a), -sine);
        near("cos²α − cos²β", a.cosine_squares_less(b), -0.16);
        near("cos²β − cos²α", b.cosine_squares_less(a), 0.16);
        near(
            "cos α − cos β",
            a.cosine_less(b),
            0.8 - 2.0 / 5.0_f64.sqrt(),
        );
        let (ss, cc) = a.squares();
        near("sin²α", ss, 0.36);
        near("cos²α", cc, 0.64);
    }

    /// **Two openings a rounding apart differ by a number, needles and
    /// flat cones alike**: the difference keeps its own digits to the
    /// ends of the range, where the difference of the two readings is
    /// zero. At `k` and `l = k(1 + 2⁻⁵⁰)`, on a flat cone
    /// `cos²α − cos²β ≈ 2⁻⁴⁹/k²` and on a needle `≈ 2⁻⁴⁹·k²`.
    #[test]
    fn openings_a_rounding_apart_still_differ() {
        for (k, square) in [(4e15_f64, 1.0 / 1.6e31), (1e-9, 1e-18)] {
            let (a, b) = (
                ConeSlope::fixture(k),
                ConeSlope::fixture(k * (1.0 + 4.0 * f64::EPSILON)),
            );
            let want = 8.0 * f64::EPSILON * square;
            let got = a.cosine_squares_less(b);
            assert!(
                (got / want - 1.0).abs() < 0.2,
                "{k:e}: {got:e} against {want:e}"
            );
            let less = a.cosine_less(b) * (a.cos() + b.cos());
            assert!((less / got - 1.0).abs() < 1e-14, "{k:e}: {less:e}");
        }
    }

    /// **The running pair's charges cover its rounding**: `cos²·(1 + k²)`
    /// is one for the real cosine alone, and `sin²·(1 + k²)` is `k²` for
    /// the real sine, so the charge spans the exact comparison both ways.
    /// Mutant: a charge of nothing.
    #[test]
    fn the_running_pair_charges_its_rounding() {
        use geom_core::exact::Expansion;
        // The sign of `x²(1 + k²) − over²`, exactly.
        let past = |x: f64, over: f64, k: f64| {
            let square = Expansion::product(x, x);
            let mut sum = square.times(&Expansion::product(k, k));
            sum.add_expansion(&square);
            sum.add_expansion(&Expansion::product(over, over).negated());
            sum.compressed().estimate()
        };
        let mut rounded = 0;
        for i in 1..200 {
            let k = f64::from(i) * 0.037;
            let (sin, cos) = ConeSlope::fixture(k).running_sin_cos();
            for (x, over) in [(sin, k), (cos, 1.0)] {
                let (lo, hi) = (x.value - x.error, x.value + x.error);
                assert!(past(lo, over, k) < 0.0 && past(hi, over, k) > 0.0, "{k}");
                rounded += u32::from(past(x.value, over, k) != 0.0);
            }
        }
        assert!(rounded > 200, "the pair rounds at {rounded}");
    }

    /// **A stated slope's sine and cosine enclose to a few ulps of
    /// themselves**, on a needle and on a nearly flat cone alike: the
    /// flat cone's cosine keeps its own digits, where read through the
    /// angle it is as wide as it is high.
    ///
    /// Mutant: `cos` read as the cosine of [`ConeSlope::half_angle`].
    #[test]
    fn a_stated_slopes_sine_and_cosine_enclose_to_their_own_digits() {
        for k in [1e-300, 1e-9, 0.4, 1.0, 1e9, 4e15] {
            let (sin, cos) = ConeSlope::fixture(Interval::from_f64(k)).sin_cos();
            for (name, x) in [("sin", sin), ("cos", cos)] {
                assert!(x.lo() > 0.0, "{k:e}: {name} {x:?}");
                assert!(
                    width(x) <= 8.0 * f64::EPSILON * x.lo(),
                    "{k:e}: {name} is {:e} wide at {:e}",
                    width(x),
                    x.lo()
                );
            }
            // `sin² + cos² = 1` and `sin = k·cos`, enclosed.
            let one = sin.powi(2) + cos.powi(2);
            assert!(one.lo() <= 1.0 && 1.0 <= one.hi(), "{k:e}: {one:?}");
        }
        let near = Interval::from_f64(4e15).atan().cos();
        assert!(width(near) > near.lo(), "the angle's own cosine: {near:?}");
    }

    /// **A refusal tells the slope in its role, an angle as it was
    /// given, and neither mint decides on a band**: no verdict is logged.
    #[test]
    fn a_refusal_tells_its_number_and_the_mint_logs_no_decision() {
        let log = Bracket::open();
        let given = ConeSlope::of(-2.0_f64, SizeRole::Given);
        let computed = ConeSlope::of(-2.0_f64, SizeRole::Computed);
        let held = ConeSlope::new(0.5_f64);
        let x = 2.000_000_000_000_000_4_f64;
        let angle = ConeSlope::from_half_angle(x);
        let recorded = log.finish();
        assert!(held.is_ok());
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "the mint is no band decision: {recorded:?}"
        );
        let (Err(S::Negative { slope: g }), Err(S::Negative { slope: c })) = (given, computed)
        else {
            panic!("minus two is negative");
        };
        assert_eq!((g.as_given(), c.as_given()), (Some(-2.0), None));
        assert_eq!(S::Negative { slope: g }.to_string(), "slope -2 is negative");
        let Err(R::PastRight { angle }) = angle else {
            panic!("{x} is past a quarter turn");
        };
        assert_eq!(angle.as_given().map(f64::to_bits), Some(x.to_bits()));
        assert_eq!(
            ConeSlope::from_half_angle(2.0_f64).unwrap_err().to_string(),
            "half-angle 2 rad is past a quarter turn"
        );
        assert_eq!(
            ConeSlope::given(f64::MAX).unwrap_err().to_string(),
            "slope 1.7976931348623157e308 is as wide as a plane's"
        );
    }

    /// **The two named doors tell their number in their own role**:
    /// `given` hands its refusal's number back, `new` does not.
    ///
    /// Mutant: `given` minting in the computed role.
    #[test]
    fn the_given_door_tells_its_number_as_given() {
        let Err(S::Negative { slope }) = ConeSlope::given(-0.1_f64) else {
            panic!("a tenth below zero is negative");
        };
        assert_eq!(slope.as_given(), Some(-0.1));
        let Err(S::Negative { slope }) = ConeSlope::new(-0.1_f64) else {
            panic!("a tenth below zero is negative");
        };
        assert_eq!(slope.as_given(), None);
    }

    /// **A slope renders as its number**: a cone's `Debug` holds
    /// `slope: 0.5` and names no wrapper, at `f64` and at `Interval`
    /// alike.
    #[test]
    fn a_slope_renders_as_its_number() {
        let cone = crate::Surface::Cone(crate::Cone::at_apex(
            crate::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ConeSlope::fixture(0.5),
        ));
        let text = format!("{cone:?}");
        assert!(text.contains("slope: 0.5 }"), "{text}");
        assert!(!text.contains("ConeSlope("), "{text}");
        let wide = ConeSlope::fixture(Interval::from_bounds(0.25, 0.75));
        assert_eq!(
            format!("{wide:?}"),
            format!("{:?}", Interval::from_bounds(0.25, 0.75))
        );
    }

    /// **A sealed lift carries the slope**: the same number at the other
    /// scalar, and a cone's lift keeps it. A fallible lift answers where
    /// the value has one point.
    ///
    /// Mutant: `ConeSlope::lifted` minting another number than the
    /// lift's image moves the slope.
    #[test]
    fn a_lift_carries_the_slope() {
        let x = below(FLAT);
        let a = ConeSlope::fixture(x);
        let at_interval: ConeSlope<Interval> = a.lifted(&Embed);
        let at_dual: ConeSlope<Dual64> = a.lifted(&Stated(Dual64::constant));
        let certified: ConeSlope<Interval> = a.lifted(&Certified);
        assert_eq!((at_interval.get().lo(), at_interval.get().hi()), (x, x));
        assert_eq!((at_dual.get().value, at_dual.get().deriv), (x, 0.0));
        assert_eq!((certified.get().lo(), certified.get().hi()), (x, x));
        assert_eq!(
            at_interval.try_lifted(&CertifiedPoint).map(ConeSlope::get),
            Some(x)
        );
        let wide = ConeSlope::new(Interval::from_bounds(0.25, 0.75)).unwrap();
        assert!(
            wide.try_lifted(&CertifiedPoint).is_none(),
            "a widened slope has no one point"
        );
        let cone = crate::Surface::Cone(crate::Cone::at_apex(
            crate::Frame::new(
                geom_core::Point3::new(1.0, 2.0, 3.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            a,
        ));
        let lifted: crate::Surface<Interval> = cone.fixture_at(Embed);
        let crate::Surface::Cone(cone) = lifted else {
            panic!("a cone lifts to a cone");
        };
        let slope = cone.slope();
        assert_eq!(slope.get().lo().to_bits(), x.to_bits());
    }

    /// **A lift mints its image**: a stated map that lands a slope on a
    /// value no slope is fails loud at the lift, rather than holding the
    /// value unminted. A sealed lift never does that
    /// (`a_point_reads_the_same_at_every_scalar`); a test's stated map
    /// can, which is what reaches the mint here.
    ///
    /// Mutant: `ConeSlope::lifted` wrapping the lift's image without the
    /// mint holds zero as a slope, and nothing panics.
    #[test]
    #[should_panic(expected = "a lift takes a slope to a slope")]
    fn a_lift_onto_no_slope_fails_at_the_mint() {
        let _ = ConeSlope::fixture(0.5).lifted(&Stated(|_: f64| 0.0_f64));
    }

    /// **A fallible lift mints its image too**: the sealed
    /// `CertifiedPoint` cannot land off the range (it answers only on a
    /// point the slope held), which is why the row states its own map.
    ///
    /// Mutant: `try_lifted` wrapping the image without the mint.
    #[test]
    #[should_panic(expected = "a lift takes a slope to a slope")]
    fn a_fallible_lift_onto_no_slope_fails_at_the_mint() {
        let _ = ConeSlope::fixture(0.5).try_lifted(&StatedTry(|_: f64| Some(0.0_f64)));
    }
}
