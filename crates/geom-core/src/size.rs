//! **A size is a type** (DESIGN `[sizes]`): a length the kernel stores
//! as a size is a [`Size`], finite and strictly positive, with one
//! fallible mint.
//!
//! The mint's predicate is three exact reads of the representation, in
//! this order:
//!
//! - **Not poison** ([`Real::is_poison`]): NaN, or an empty or
//!   ill-formed enclosure.
//! - **Bounded** ([`Real::is_bounded`]): every value the scalar carries
//!   is a finite number. At `Interval` an enclosure with an end at `±∞`
//!   is unbounded even where its width is not poison (`[MAX, ∞]` from
//!   an overflow), which [`crate::is_finite_length`] would wave
//!   through. Finiteness is decided here and nowhere else: the blend
//!   doors' size and the shell's thickness are minted here too.
//! - **Not at or below zero at every point** ([`Real::select_le_zero`]).
//!   At `f64` that is `x > 0`, so both signed zeros refuse. At
//!   `Interval` it is `hi > 0`: an enclosure that straddles zero is a
//!   size, and `[0, 0]` and `[−1, 0]` are not.
//!
//! Neither read is a band decision. Whether a computed size exists is
//! its producer's question, decided before it mints; the mint refuses
//! only what no size is. A refusal is typed, and the mint never panics.
//!
//! This is not [`quantity::Length`], the user-facing length, which
//! `[sizes]` keeps apart.
//!
//! **A refusal tells the value in its role** ([`SizeRole`]): a number the
//! caller gave back exactly as received, a number the kernel derived on
//! the grid. The mint is [`Size::of`]; [`Size::new`] names it at a
//! computed value and [`Size::given`] at a given one.
//!
//! No path builds a `Size` except the mint and the constants it mints.
//! A struct literal does not compile from outside the module:
//!
//! ```compile_fail,E0423
//! let _ = geom_core::Size(1.0_f64);
//! ```
//!
//! nor does a conversion or a default:
//!
//! ```compile_fail,E0277
//! let _: geom_core::Size<f64> = 1.0_f64.into();
//! ```
//!
//! ```compile_fail,E0599
//! let _ = geom_core::Size::<f64>::default();
//! ```

use core::fmt;

use quantity::Notation;

use crate::Real;
use crate::lift::{Lift, TryLift};
use crate::told::{Dimension, Tell, Told};

/// **A finite, strictly positive length**: bounded, and not at or below
/// zero at every point it carries (the module docs). "Strictly
/// positive" is read at every point the scalar carries taken together:
/// an `Interval` enclosure that straddles zero has a point above it, so
/// it is admitted, and only one at or below zero throughout refuses.
/// Minted only by [`Size::of`].
#[derive(Clone, Copy, Debug)]
pub struct Size<T>(T);

impl<T: Real> Size<T> {
    /// **The one mint, at a computed value**: `x`, which the kernel
    /// derived, as a size, or which of the four ways it is not one, its
    /// value told on the grid ([`SizeRole::Computed`]).
    ///
    /// # Errors
    ///
    /// As [`Size::of`].
    pub fn new(x: T) -> Result<Self, SizeRefusal> {
        Self::of(x, SizeRole::Computed)
    }

    /// **The one mint, at a given value**: `x`, the caller's or the
    /// file's own number, as a size, its value told exactly as received
    /// ([`SizeRole::Given`]).
    ///
    /// # Errors
    ///
    /// As [`Size::of`].
    pub fn given(x: T) -> Result<Self, SizeRefusal> {
        Self::of(x, SizeRole::Given)
    }

    /// **The one mint**: `x` as a size, or which of the four ways it is
    /// not one, a refusal telling `x` in `role`.
    ///
    /// # Errors
    ///
    /// [`SizeRefusal::NaN`] where `x` is the scalar's poison;
    /// [`SizeRefusal::Unbounded`] where it carries a value that is not a
    /// finite number; [`SizeRefusal::Negative`] where it is below zero
    /// at every point; [`SizeRefusal::Zero`] where it is at or below
    /// zero at every point and reaches zero.
    pub fn of(x: T, role: SizeRole) -> Result<Self, SizeRefusal> {
        if x.is_poison() {
            return Err(SizeRefusal::NaN);
        }
        let size = || role.tell(x);
        if !x.is_bounded() {
            return Err(SizeRefusal::Unbounded { size: size() });
        }
        if le_zero(x) == Some(true) {
            return Err(if le_zero(T::zero() - x) == Some(false) {
                SizeRefusal::Negative { size: size() }
            } else {
                SizeRefusal::Zero { size: size() }
            });
        }
        Ok(Self(x))
    }

    /// The unit size.
    ///
    /// # Panics
    ///
    /// Never: one is a size at every scalar, which the mint table's
    /// constant row pins. A refusal here is a defect in the mint.
    #[must_use]
    pub fn one() -> Self {
        #[allow(clippy::expect_used)]
        Self::new(T::one()).expect("one is a size at every scalar")
    }

    /// **A fixture's size**: `x`, which a test states, as a size.
    ///
    /// # Panics
    ///
    /// Where `x` is no size: a fixture states one.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[allow(clippy::panic)]
    pub fn fixture(x: T) -> Self {
        match Self::given(x) {
            Ok(size) => size,
            Err(e) => panic!("a fixture's size is no size: {e}"),
        }
    }

    /// The length.
    #[must_use]
    pub fn get(self) -> T {
        self.0
    }

    /// The greater of two sizes ([`Real::max`]), a size as each is.
    #[must_use]
    pub fn greater(self, other: Self) -> Self {
        Self(self.0.max(other.0))
    }

    /// The smaller of two sizes.
    #[must_use]
    pub fn lesser(self, other: Self) -> Self {
        Self(self.0.min(other.0))
    }

    /// **This size at another scalar**, through a sealed lift
    /// ([`Lift`]), minted there by the one mint.
    ///
    /// # Panics
    ///
    /// Where the lifted value is no size: a lift takes a size to a
    /// size, so a refusal is a defect in the lift (or in a test's
    /// stated map).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> Size<U> {
        #[allow(clippy::expect_used)]
        Size::new(lift.of(self.0)).expect("a lift takes a size to a size")
    }

    /// **This size at another scalar, where the lift has an image for
    /// it** ([`TryLift`]): `None` where it has none.
    ///
    /// # Panics
    ///
    /// As [`Size::lifted`].
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<Size<U>> {
        #[allow(clippy::expect_used)]
        lift.try_of(self.0)
            .map(|x| Size::new(x).expect("a lift takes a size to a size"))
    }
}

/// Whether `x` is at or below zero at every point it carries
/// (`Some(true)`) or above it at every point (`Some(false)`); `None`
/// where it straddles zero. Each candidate is read against the poison,
/// so a straddle, which hulls both, reads as neither side decided.
///
/// An exact read, with no band: the one [`Size::new`] and `geom`'s
/// `HalfAngle` mint read their ends by.
pub fn le_zero<T: Real>(x: T) -> Option<bool> {
    let poison = T::from_f64(f64::NAN);
    let le = !x.select_le_zero(T::zero(), poison).is_poison();
    let gt = !x.select_le_zero(poison, T::zero()).is_poison();
    match (le, gt) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}

/// **Whose number a size is**, which is how a refusal tells it
/// ([`Told`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeRole {
    /// The caller's or the file's own number: told exactly as received.
    Given,
    /// A number the kernel derived: told on the grid.
    Computed,
}

impl SizeRole {
    fn tell<T: Real>(self, x: T) -> Told {
        match self {
            Self::Given => Told::given(&x, Dimension::Length),
            Self::Computed => Told::computed(&x, Dimension::Length),
        }
    }
}

/// **Why a value is not a [`Size`]**: which of the four failed, with
/// the value where it reads.
#[derive(Clone, Debug, PartialEq)]
pub enum SizeRefusal {
    /// At or below zero at every point, and reaching zero: `±0` at a
    /// point scalar, an enclosure whose upper end is zero. Told as "not
    /// positive", since such an enclosure may reach zero from below.
    Zero {
        /// The value refused.
        size: Told,
    },
    /// Below zero at every point.
    Negative {
        /// The value refused.
        size: Told,
    },
    /// The scalar's poison: NaN, or an empty or ill-formed enclosure.
    NaN,
    /// Some value it carries is not a finite number.
    Unbounded {
        /// The value refused.
        size: Told,
    },
}

impl SizeRefusal {
    /// **What a size it refused must be instead**, as the adjective a
    /// recourse asks for: `"finite"` for an unbounded value, `"positive"`
    /// for a zero, a negative or NaN.
    #[must_use]
    pub fn wanted(&self) -> &'static str {
        match self {
            Self::Unbounded { .. } => "finite",
            Self::Zero { .. } | Self::Negative { .. } | Self::NaN => "positive",
        }
    }
}

impl Tell for SizeRefusal {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero { size } => write!(f, "size {} is not positive", size.told_in(notation)),
            Self::Negative { size } => write!(f, "size {} is negative", size.told_in(notation)),
            Self::NaN => f.write_str("size is not a number"),
            Self::Unbounded { size } => {
                write!(f, "size {} is not a finite length", size.told_in(notation))
            }
        }
    }
}

impl fmt::Display for SizeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl core::error::Error for SizeRefusal {}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests;
