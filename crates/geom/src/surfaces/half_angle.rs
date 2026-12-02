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
        let told =
            |angle: &Told, what: &str| format!("half-angle {} {what}", angle.told_in(notation));
        f.write_str(&match self {
            Self::Zero { angle } => told(angle, "is not positive"),
            Self::Negative { angle } => told(angle, "is negative"),
            Self::Right { angle } => told(angle, "is not below a quarter turn"),
            Self::PastRight { angle } => told(angle, "is past a quarter turn"),
            Self::NaN => "half-angle is not a number".into(),
            Self::Unbounded { angle } => told(angle, "is not a finite angle"),
        })
    }
}

impl fmt::Display for HalfAngleRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl core::error::Error for HalfAngleRefusal {}

/// Whether `x` is at or below zero at every point it carries
/// (`Some(true)`) or above it at every point (`Some(false)`); `None`
/// where it straddles zero.
fn le_zero<T: Real>(x: T) -> Option<bool> {
    let poison = T::from_f64(f64::NAN);
    let le = !x.select_le_zero(T::zero(), poison).is_poison();
    let gt = !x.select_le_zero(poison, T::zero()).is_poison();
    match (le, gt) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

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
