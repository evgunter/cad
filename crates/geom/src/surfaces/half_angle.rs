//! **A cone's half-angle, as its surface holds it** (DESIGN `[sizes]`):
//! a finite angle strictly inside `(0, π/2)`, with one fallible mint
//! and no band.
//!
//! The mint's predicate is four exact reads of the representation, in
//! this order:
//!
//! - **Not poison** ([`Real::is_poison`]): NaN, or an empty or
//!   ill-formed enclosure.
//! - **Bounded** ([`Real::is_bounded`]): every value the scalar carries
//!   is a finite number.
//! - **Not at or below zero at every point** ([`Real::select_le_zero`]).
//!   At `f64` that is `α > 0`, so both signed zeros refuse. At
//!   `Interval` it is `hi > 0`: an enclosure that straddles zero is a
//!   half-angle, and `[0, 0]` and `[−1, 0]` are not.
//! - **Not at or above π/2 at every point**, the same read of
//!   `π/2 − α`. π/2 is read as [`RIGHT`], the `f64` nearest it, at every
//!   scalar. At `f64` that is `α < RIGHT`. At `Interval` it is
//!   `lo < RIGHT`: an enclosure that straddles `RIGHT` is a half-angle,
//!   and `[RIGHT, RIGHT]` and `[RIGHT, 2]` are not. `RIGHT` lies below
//!   π/2, so a point the mint admits is strictly inside the range, and
//!   the two scalars refuse the same points: a lift of a half-angle is
//!   one.
//!
//!   So `[RIGHT, next_up(RIGHT)]` refuses too, though true π/2 lies
//!   inside it and so do points of the true range: neither `f64` it
//!   holds is a half-angle at `f64`. Admitting it (reading the end at
//!   the scalar's own π) would let an enclosure be a half-angle that
//!   holds no point the `f64` mint admits, and a re-read of it at a
//!   point would refuse what the enclosure held.
//!
//! None of the four is a band decision. Whether a cone is distinguished
//! from a line or from a plane *at a tolerance* is a reader's question,
//! decided where a reader needs it (the section arms' aperture rows);
//! the mint refuses only what no half-angle is. A refusal is typed, and
//! the mint never panics.
//!
//! No path builds a `HalfAngle` except the mint:
//!
//! ```compile_fail,E0423
//! let _ = geom::HalfAngle(0.5_f64);
//! ```
//!
//! ```compile_fail,E0277
//! let _: geom::HalfAngle<f64> = 0.5_f64.into();
//! ```

use core::fmt;

use geom_core::lift::{Lift, TryLift};
use geom_core::size::le_zero;
use geom_core::told::{Dimension, Tell, Told};
use geom_core::{Notation, Real, SizeRole};

/// π/2 as the mint reads it: the `f64` nearest it, which lies below it.
pub const RIGHT: f64 = core::f64::consts::FRAC_PI_2;

/// **A finite angle strictly inside `(0, π/2)`** (the module docs),
/// radians. The field is private; [`HalfAngle::of`] mints it.
#[derive(Clone, Copy)]
pub struct HalfAngle<T>(T);

/// A half-angle renders as its number, so a reading of a surface by its
/// `Debug` (a digest, a memo key, a refusal's payload) is the one a
/// bare scalar gives.
impl<T: fmt::Debug> fmt::Debug for HalfAngle<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// **Why a value is not a [`HalfAngle`]**: which read failed, with the
/// value where it reads.
#[derive(Clone, Debug, PartialEq)]
pub enum HalfAngleRefusal {
    /// At or below zero at every point, and reaching zero: the cone is
    /// a line.
    Zero {
        /// The value refused.
        angle: Told,
    },
    /// Below zero at every point.
    Negative {
        /// The value refused.
        angle: Told,
    },
    /// At or above [`RIGHT`] at every point, and reaching it: the cone
    /// is a plane.
    Right {
        /// The value refused.
        angle: Told,
    },
    /// Above [`RIGHT`] at every point.
    PastRight {
        /// The value refused.
        angle: Told,
    },
    /// The scalar's poison: NaN, or an empty or ill-formed enclosure.
    NaN,
    /// Some value it carries is not a finite number.
    Unbounded {
        /// The value refused.
        angle: Told,
    },
}

impl Tell for HalfAngleRefusal {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero { angle } => {
                write!(f, "half-angle {} is not positive", angle.told_in(notation))
            }
            Self::Negative { angle } => {
                write!(f, "half-angle {} is negative", angle.told_in(notation))
            }
            Self::Right { angle } => write!(
                f,
                "half-angle {} is not below a quarter turn",
                angle.told_in(notation)
            ),
            Self::PastRight { angle } => write!(
                f,
                "half-angle {} is past a quarter turn",
                angle.told_in(notation)
            ),
            Self::NaN => f.write_str("half-angle is not a number"),
            Self::Unbounded { angle } => write!(
                f,
                "half-angle {} is not a finite angle",
                angle.told_in(notation)
            ),
        }
    }
}

impl fmt::Display for HalfAngleRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl core::error::Error for HalfAngleRefusal {}

impl<T: Real> HalfAngle<T> {
    /// **The one mint, at a computed value**: `angle`, which the kernel
    /// derived, told on the grid ([`SizeRole::Computed`]).
    ///
    /// # Errors
    ///
    /// As [`HalfAngle::of`].
    pub fn new(angle: T) -> Result<Self, HalfAngleRefusal> {
        Self::of(angle, SizeRole::Computed)
    }

    /// **The one mint, at a given value**: `angle`, the caller's or the
    /// file's own number, told exactly as received
    /// ([`SizeRole::Given`]).
    ///
    /// # Errors
    ///
    /// As [`HalfAngle::of`].
    pub fn given(angle: T) -> Result<Self, HalfAngleRefusal> {
        Self::of(angle, SizeRole::Given)
    }

    /// **The one mint**: `angle` as a half-angle, or which read it
    /// fails (the module docs), a refusal telling `angle` in `role`.
    ///
    /// # Errors
    ///
    /// [`HalfAngleRefusal::NaN`] where `angle` is the scalar's poison;
    /// [`HalfAngleRefusal::Unbounded`] where it carries a value that is
    /// not a finite number; [`HalfAngleRefusal::Negative`] or
    /// [`HalfAngleRefusal::Zero`] where it is at or below zero at every
    /// point; [`HalfAngleRefusal::PastRight`] or
    /// [`HalfAngleRefusal::Right`] where it is at or above [`RIGHT`] at
    /// every point.
    pub fn of(angle: T, role: SizeRole) -> Result<Self, HalfAngleRefusal> {
        if angle.is_poison() {
            return Err(HalfAngleRefusal::NaN);
        }
        let told = || match role {
            SizeRole::Given => Told::given(&angle, Dimension::Angle),
            SizeRole::Computed => Told::computed(&angle, Dimension::Angle),
        };
        if !angle.is_bounded() {
            return Err(HalfAngleRefusal::Unbounded { angle: told() });
        }
        if le_zero(angle) == Some(true) {
            return Err(if le_zero(T::zero() - angle) == Some(false) {
                HalfAngleRefusal::Negative { angle: told() }
            } else {
                HalfAngleRefusal::Zero { angle: told() }
            });
        }
        let complement = T::from_f64(RIGHT) - angle;
        if le_zero(complement) == Some(true) {
            return Err(if le_zero(T::zero() - complement) == Some(false) {
                HalfAngleRefusal::PastRight { angle: told() }
            } else {
                HalfAngleRefusal::Right { angle: told() }
            });
        }
        Ok(Self(angle))
    }

    /// **A fixture's half-angle**, minted by the one mint.
    ///
    /// # Panics
    ///
    /// Where `angle` is no half-angle.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(angle: T) -> Self {
        match Self::given(angle) {
            Ok(held) => held,
            Err(e) => panic!("a fixture's half-angle is none: {e}"),
        }
    }

    /// **A fixture's half-angle at any scalar**: [`HalfAngle::fixture`]
    /// at `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`HalfAngle::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(angle: f64) -> Self {
        HalfAngle::<f64>::fixture(angle).lifted(&geom_core::lift::Embed)
    }

    /// The half-angle, in radians.
    #[must_use]
    pub fn get(self) -> T {
        self.0
    }

    /// `(sin α, cos α)`.
    #[must_use]
    pub fn sin_cos(self) -> (T, T) {
        self.0.sin_cos()
    }

    /// `sin α`.
    #[must_use]
    pub fn sin(self) -> T {
        self.0.sin()
    }

    /// `cos α`.
    #[must_use]
    pub fn cos(self) -> T {
        self.0.cos()
    }

    /// `tan α`.
    #[must_use]
    pub fn tan(self) -> T {
        self.0.tan()
    }

    /// **This half-angle at another scalar**, through a sealed lift
    /// ([`Lift`]), minted there by the one mint.
    ///
    /// # Panics
    ///
    /// Where the lifted value is no half-angle: a lift carries the same
    /// number, and the mint reads both ends the same at every scalar,
    /// so a refusal is a defect in the lift (or in a test's stated
    /// map).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> HalfAngle<U> {
        #[allow(clippy::expect_used)]
        HalfAngle::new(lift.of(self.0)).expect("a lift takes a half-angle to a half-angle")
    }

    /// **This half-angle at another scalar, where the lift has an image
    /// for it** ([`TryLift`]): `None` where it has none.
    ///
    /// # Panics
    ///
    /// As [`HalfAngle::lifted`].
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<HalfAngle<U>> {
        #[allow(clippy::expect_used)]
        lift.try_of(self.0)
            .map(|x| HalfAngle::new(x).expect("a lift takes a half-angle to a half-angle"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{HalfAngle, HalfAngleRefusal as R, RIGHT};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{Certified, CertifiedPoint, Embed, Stated, StatedTry};
    use geom_core::{Bounds, Dual64, Interval, Real, SizeRole};
    use geom_core::test_support::RawEnds as _;

    fn below(x: f64) -> f64 {
        f64::from_bits(x.to_bits() - 1)
    }

    fn above(x: f64) -> f64 {
        f64::from_bits(x.to_bits() + 1)
    }

    /// Which refusal, without its payload.
    fn class(got: Result<HalfAngle<impl Real>, R>) -> &'static str {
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
    /// ulp inside either end is held bit for bit, and what is outside
    /// the range, NaN and `±∞` refuse, each as what it is.
    ///
    /// Mutants: the upper read against π in place of [`RIGHT`] (a
    /// quarter turn and `2.0` mint); the lower read admitting zero
    /// (`±0` mint); either end read with a tolerance (the ulp-inside
    /// rows refuse).
    #[test]
    fn the_mint_refuses_what_no_half_angle_is() {
        let read = |x: f64| class(HalfAngle::given(x));
        assert_eq!(read(0.0), "zero");
        assert_eq!(read(-0.0), "zero");
        assert_eq!(read(-f64::from_bits(1)), "negative");
        assert_eq!(read(-1.0), "negative");
        assert_eq!(read(RIGHT), "right");
        assert_eq!(read(above(RIGHT)), "past right");
        assert_eq!(read(2.0), "past right");
        assert_eq!(read(core::f64::consts::PI), "past right");
        assert_eq!(read(f64::MAX), "past right");
        assert_eq!(read(f64::NAN), "nan");
        assert_eq!(read(f64::INFINITY), "unbounded");
        assert_eq!(read(f64::NEG_INFINITY), "unbounded");
        for held in [
            f64::from_bits(1),
            f64::MIN_POSITIVE,
            core::f64::consts::FRAC_PI_6,
            below(RIGHT),
        ] {
            let angle = HalfAngle::given(held).expect("inside the range");
            assert_eq!(angle.get().to_bits(), held.to_bits(), "{held:e}");
        }
    }

    /// **The mint's table at `Interval`**: an enclosure is admitted
    /// where it is not wholly outside the range. One that straddles an
    /// end is a half-angle; one that only touches an end from outside,
    /// or lies beyond it, is not; one reaching `∞` is unbounded.
    ///
    /// Mutant: an end read at the enclosure's far side (`lo > 0`, or
    /// `hi < RIGHT`) refuses the straddles.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let iv = Interval::from_bounds;
        let read = |lo: f64, hi: f64| class(HalfAngle::new(iv(lo, hi)));
        assert_eq!(read(0.25, 0.75), "held");
        assert_eq!(read(-1.0, 0.25), "held", "a straddle of zero");
        assert_eq!(read(1.0, 2.0), "held", "a straddle of a quarter turn");
        assert_eq!(read(-1.0, 4.0), "held", "a straddle of both ends");
        assert_eq!(read(0.0, f64::from_bits(1)), "held");
        assert_eq!(read(below(RIGHT), RIGHT), "held");
        assert_eq!(read(0.0, 0.0), "zero");
        assert_eq!(read(-1.0, 0.0), "zero", "reaching zero from below");
        assert_eq!(read(-2.0, -1.0), "negative");
        assert_eq!(read(RIGHT, RIGHT), "right");
        assert_eq!(
            read(RIGHT, above(RIGHT)),
            "right",
            "true π/2 lies inside, but every f64 point refuses"
        );
        assert_eq!(
            read(RIGHT, 2.0),
            "right",
            "reaching a quarter turn from above"
        );
        assert_eq!(read(above(RIGHT), 2.0), "past right");
        assert_eq!(read(0.5, f64::INFINITY), "unbounded");
        assert_eq!(class(HalfAngle::new(Interval::from_f64(f64::NAN))), "nan");
        let held = HalfAngle::new(iv(0.25, 0.75)).unwrap();
        assert_eq!((held.get().lo(), held.get().hi()), (0.25, 0.75));
    }

    /// **The two scalars refuse the same points**: every `f64` the table
    /// names reads the same at `f64`, embedded at `Interval`, and as a
    /// constant jet, so a lift of a half-angle is one.
    #[test]
    fn a_point_reads_the_same_at_every_scalar() {
        for x in [
            -1.0,
            -0.0,
            0.0,
            f64::from_bits(1),
            0.5,
            below(RIGHT),
            RIGHT,
            above(RIGHT),
            2.0,
        ] {
            let at_f64 = class(HalfAngle::new(x));
            assert_eq!(
                class(HalfAngle::new(Interval::from_f64(x))),
                at_f64,
                "{x:e}"
            );
            assert_eq!(class(HalfAngle::new(Dual64::constant(x))), at_f64, "{x:e}");
        }
    }

    /// **A refusal tells the angle in its role, and the mint decides
    /// nothing on a band**: a given angle exactly as received, a
    /// computed one on the grid, and no verdict logged either way.
    #[test]
    fn a_refusal_tells_its_angle_and_the_mint_logs_no_decision() {
        let log = Bracket::open();
        let given = HalfAngle::of(2.0_f64, SizeRole::Given);
        let computed = HalfAngle::of(2.0_f64, SizeRole::Computed);
        let held = HalfAngle::new(0.5_f64);
        let recorded = log.finish();
        assert!(held.is_ok());
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "the mint is no band decision: {recorded:?}"
        );
        let (Err(R::PastRight { angle: g }), Err(R::PastRight { angle: c })) = (given, computed)
        else {
            panic!("two radians is past a quarter turn");
        };
        assert_eq!(g.as_given(), Some(2.0));
        assert_eq!(c.as_given(), None);
        assert_eq!(
            R::PastRight { angle: g }.to_string(),
            "half-angle 2 rad is past a quarter turn"
        );
        assert_eq!(
            HalfAngle::given(0.0_f64).unwrap_err().to_string(),
            "half-angle 0 rad is not positive"
        );
    }

    /// **A half-angle renders as its number**: a cone's `Debug` holds
    /// `half_angle: 0.5` and names no wrapper, at `f64` and at
    /// `Interval` alike, so no digest, memo key or payload that reads a
    /// surface by its `Debug` moves.
    #[test]
    fn a_half_angle_renders_as_its_number() {
        let cone = crate::Surface::Cone {
            frame: crate::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            half_angle: HalfAngle::fixture(0.5),
        };
        let text = format!("{cone:?}");
        assert!(text.contains("half_angle: 0.5 }"), "{text}");
        assert!(!text.contains("HalfAngle("), "{text}");
        let wide = HalfAngle::fixture(Interval::from_bounds(0.25, 0.75));
        assert_eq!(
            format!("{wide:?}"),
            format!("{:?}", Interval::from_bounds(0.25, 0.75))
        );
    }

    /// **A sealed lift carries the half-angle**: the same number at the
    /// other scalar, and a cone's lift keeps it. A fallible lift
    /// answers where the value has one point.
    ///
    /// Mutant: `HalfAngle::lifted` minting another number than the
    /// lift's image moves the angle.
    #[test]
    fn a_lift_carries_the_half_angle() {
        let a = HalfAngle::fixture(below(RIGHT));
        let at_interval: HalfAngle<Interval> = a.lifted(&Embed);
        let at_dual: HalfAngle<Dual64> = a.lifted(&Stated(Dual64::constant));
        let certified: HalfAngle<Interval> = a.lifted(&Certified);
        let x = below(RIGHT);
        assert_eq!((at_interval.get().lo(), at_interval.get().hi()), (x, x));
        assert_eq!((at_dual.get().value, at_dual.get().deriv), (x, 0.0));
        assert_eq!((certified.get().lo(), certified.get().hi()), (x, x));
        assert_eq!(
            at_interval.try_lifted(&CertifiedPoint).map(HalfAngle::get),
            Some(x)
        );
        let wide = HalfAngle::new(Interval::from_bounds(0.25, 0.75)).unwrap();
        assert!(
            wide.try_lifted(&CertifiedPoint).is_none(),
            "a widened half-angle has no one point"
        );
        let cone = crate::Surface::Cone {
            frame: crate::Frame::new(
                geom_core::Point3::new(1.0, 2.0, 3.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            half_angle: a,
        };
        let lifted: crate::Surface<Interval> = cone.fixture_at(Embed);
        let crate::Surface::Cone { half_angle, .. } = lifted else {
            panic!("a cone lifts to a cone");
        };
        assert_eq!(half_angle.get().lo().to_bits(), x.to_bits());
    }

    /// **A lift mints its image**: a stated map that lands a half-angle
    /// on a value no half-angle is fails loud at the lift, rather than
    /// holding the value unminted. A sealed lift never does that
    /// (`a_point_reads_the_same_at_every_scalar`); a test's stated map
    /// can, which is what reaches the mint here.
    ///
    /// Mutant: `HalfAngle::lifted` wrapping the lift's image without the
    /// mint holds `RIGHT` as a half-angle, and nothing panics.
    #[test]
    #[should_panic(expected = "a lift takes a half-angle to a half-angle")]
    fn a_lift_onto_no_half_angle_fails_at_the_mint() {
        let _ = HalfAngle::fixture(0.5).lifted(&Stated(|_: f64| RIGHT));
    }

    /// **A fallible lift mints its image too**: `try_lifted` re-reads
    /// what the lift answers by the mint, so a stated map that answers
    /// `RIGHT` fails loud there. The sealed `CertifiedPoint` cannot land
    /// off the range (it answers only on a point the half-angle held),
    /// which is why the row states its own map.
    ///
    /// Mutant: `try_lifted` wrapping the image without the mint holds
    /// `RIGHT` as a half-angle, and nothing panics.
    #[test]
    #[should_panic(expected = "a lift takes a half-angle to a half-angle")]
    fn a_fallible_lift_onto_no_half_angle_fails_at_the_mint() {
        let _ = HalfAngle::fixture(0.5).try_lifted(&StatedTry(|_: f64| Some(RIGHT)));
    }

    /// **A given angle is told as given, a computed one on the grid**,
    /// through the two named doors (not `of` with a role): `given` hands
    /// its refusal's number back exactly, `new` does not.
    ///
    /// Mutant: `given` minting in the computed role tells no number back.
    #[test]
    fn the_given_door_tells_its_number_as_given() {
        let x = 2.000_000_000_000_000_4_f64;
        let Err(R::PastRight { angle }) = HalfAngle::given(x) else {
            panic!("{x} is past a quarter turn");
        };
        assert_eq!(angle.as_given().map(f64::to_bits), Some(x.to_bits()));
        let Err(R::PastRight { angle }) = HalfAngle::new(x) else {
            panic!("{x} is past a quarter turn");
        };
        assert_eq!(angle.as_given(), None);
    }
}
