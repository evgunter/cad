//! **Arithmetic over a bound** (the crate README, DL5.2): [`Held`], the
//! number a decision reads where a bound meets more than one reading.

use super::{
    Against, Decide, HeldBound, HullBound, Lever, Margin, MarginTerms, OpenSign, SettledSign, Sign,
    UpperBound, sealed, seen,
};
use crate::k_stats::one_sample;
use crate::real::Real;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// **The arithmetic a bound may take part in**: what a formula over
/// lengths and their bounds computes with, and none of [`Real`]'s doors
/// from an `f64`. Every [`Real`] has it, and so has a [`Held`], so one
/// body serves a formula whether or not a bound is among its operands.
///
/// Each operation is [`Real`]'s own: at a `Real` this trait names it, and
/// at a `Held` it is the value scalar's.
pub trait Arithmetic:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// [`Real::integer`]: the constant a formula over either writes.
    #[must_use]
    fn integer<N: crate::Integer>(n: N) -> Self;
    /// [`Real::min`].
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// [`Real::max`].
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// [`Real::abs`].
    #[must_use]
    fn abs(self) -> Self;
    /// [`Real::powi`].
    #[must_use]
    fn powi(self, n: i32) -> Self;
    /// [`Real::sqrt`].
    #[must_use]
    fn sqrt(self) -> Self;
}

impl<T: Real> Arithmetic for T {
    fn integer<N: crate::Integer>(n: N) -> Self {
        Real::integer(n)
    }

    fn min(self, other: Self) -> Self {
        Real::min(self, other)
    }

    fn max(self, other: Self) -> Self {
        Real::max(self, other)
    }

    fn abs(self) -> Self {
        Real::abs(self)
    }

    fn powi(self, n: i32) -> Self {
        Real::powi(self, n)
    }

    fn sqrt(self) -> Self {
        Real::sqrt(self)
    }
}

/// **A number that only a decision reads, computed from readings at `T`
/// and from `f64` bounds.** What is computed from a bound is a bound, so
/// it never becomes a `T`: a `Held` leaves as a margin ([`Margin::held`],
/// [`Margin::held_levered`]) or as the ends it certifies
/// ([`Held::ends`]), and in no other way.
///
/// It is for a bound that meets **more than one** reading before the
/// decision. One bound and one reading is a margin's
/// [`Allowance`](super::Allowance) ([`Margin::less`],
/// [`Margin::levered_at`]), or, where the bound is a reach, a margin that
/// also knows when its refusal is final ([`Margin::less_reach`]).
///
/// **It computes on the value channel** (`T::Value`): a reading enters
/// without its tangent, and a bound has none. There it rounds as that
/// scalar does, outward at an enclosure and to nearest at a point one, so
/// at `f64` a `Held` built from upper bounds can stand a rounding below
/// what they bound. A bound that must be certified after arithmetic is
/// computed at [`crate::Interval`].
///
/// **It records whether a bound went in**, and every operation on two of
/// them keeps that of either. With none, a refusal is final by the
/// ordinary rule ([`OpenSign::terminal_sliver`]). With one it never
/// is: a bound read off an enclosure shrinks with the box, and a `Held`
/// does not know its margin's shape, which is how an allowance tells the
/// refusals that stay.
///
/// # What does not compile
///
/// Its number is no scalar, at any `T`, nor where `T` is its own value
/// scalar:
///
/// ```compile_fail,E0308
/// use geom_core::Held;
/// let _: f64 = Held::<f64>::bound(1.0);
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::{Held, Interval};
/// let _: Interval = Held::<Interval>::bound(1.0);
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::{Held, Real};
/// fn out<T: Real>(x: Held<T>) -> T::Value { x }
/// ```
///
/// ```compile_fail,E0616
/// use geom_core::Held;
/// let _ = Held::<f64>::bound(1.0).value;
/// ```
///
/// Nor is it an operand of one, or an argument of a margin's door for one:
///
/// ```compile_fail,E0277
/// use geom_core::Held;
/// let _ = 2.0_f64 + Held::<f64>::bound(1.0);
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::{Held, Margin};
/// let _ = Margin::of(Held::<f64>::bound(1.0));
/// ```
///
/// Its margin gives no number back, and neither does its lever:
///
/// ```compile_fail,E0599
/// use geom_core::{Held, Margin};
/// let _ = Margin::held(Held::<f64>::bound(1.0)).value();
/// ```
///
/// ```compile_fail,E0308
/// use geom_core::{Held, Lever};
/// let arm: Lever<Held<f64>> = Lever::<f64>::session_box().held_bound();
/// let _: f64 = arm.length();
/// ```
///
/// And none is made by hand:
///
/// ```compile_fail,E0451
/// use geom_core::Held;
/// let _ = Held::<f64> { value: 1.0, bounded: false };
/// ```
///
/// ```compile_fail,E0423
/// let _ = geom_core::HeldTerms(false);
/// ```
///
/// Their twins, which compile:
///
/// ```
/// use geom_core::{Held, Lever, Margin};
/// let x = Held::read(3.0_f64) - Held::bound(1.0);
/// let arm: Lever<Held<f64>> = Lever::<f64>::session_box().held_bound();
/// let _: Held<f64> = arm.length();
/// let _ = Margin::held(x);
/// let _ = Margin::held_levered(x, arm);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Held<T: Real> {
    value: T::Value,
    bounded: bool,
}

impl<T: Real> Held<T> {
    /// **A bound**, at its number ([`Real::from_bound`]): one number for
    /// the whole box, over which nothing is proved. The caller owes what
    /// an [`Allowance`](super::Allowance)'s owes: that it holds at every
    /// member of the box, in the direction that decides.
    #[must_use]
    pub fn bound(x: f64) -> Self {
        Self {
            value: T::Value::from_bound(HeldBound(x)),
            bounded: true,
        }
    }

    /// **A number read at `T`**, or a constant there, without its tangent.
    #[must_use]
    pub fn read(x: T) -> Self {
        Self {
            value: x.without_tangent(),
            bounded: false,
        }
    }

    /// **A bound formed at `T`**, from the box's own geometry (a carrier's
    /// curvature bound over a run): [`Self::read`]'s number, marked as the
    /// bound it is. Over a box it may be read wider than at any member, as
    /// a run's window takes in more of a spline there, so a smaller box may
    /// tighten it.
    #[must_use]
    pub fn bound_read(x: T) -> Self {
        Self {
            bounded: true,
            ..Self::read(x)
        }
    }

    /// **Whether a bound went in**, for a caller whose reading of it turns on
    /// that: what a bound does not show is no answer, where the same number
    /// read is one.
    #[must_use]
    pub fn is_bound(self) -> bool {
        self.bounded
    }

    /// The operation `op` on two of them, a bound where either is.
    fn with(self, other: Self, op: impl FnOnce(T::Value, T::Value) -> T::Value) -> Self {
        Self {
            value: op(self.value, other.value),
            bounded: self.bounded || other.bounded,
        }
    }

    /// The operation `op` on one, a bound where it is.
    fn map(self, op: impl FnOnce(T::Value) -> T::Value) -> Self {
        Self {
            value: op(self.value),
            ..self
        }
    }
}

impl<T: crate::CertifiedEnclosure> Held<T> {
    /// **The ends of what it certifies**, read through the read door
    /// ([`CertifiedEnclosure::door_bracket`](crate::CertifiedEnclosure::door_bracket))
    /// where the scalar has one and by its certified bracket elsewhere:
    /// the `f64`s that a record keeps of a bound it computed. `None` where
    /// it certifies nothing.
    #[must_use]
    pub fn ends(self) -> Option<crate::Ends> {
        match self.value.door_bracket() {
            Some((lo, hi)) => crate::Ends::of(lo, hi),
            None => self.value.certified_bracket(),
        }
    }
}

impl<T: Real> Add for Held<T> {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.with(other, |a, b| a + b)
    }
}

impl<T: Real> Sub for Held<T> {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.with(other, |a, b| a - b)
    }
}

impl<T: Real> Mul for Held<T> {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        self.with(other, |a, b| a * b)
    }
}

impl<T: Real> Div for Held<T> {
    type Output = Self;
    fn div(self, other: Self) -> Self {
        self.with(other, |a, b| a / b)
    }
}

impl<T: Real> Neg for Held<T> {
    type Output = Self;
    fn neg(self) -> Self {
        self.map(|a| -a)
    }
}

impl<T: Real> Arithmetic for Held<T> {
    fn integer<N: crate::Integer>(n: N) -> Self {
        Self::read(Real::integer(n))
    }

    fn min(self, other: Self) -> Self {
        self.with(other, Real::min)
    }

    fn max(self, other: Self) -> Self {
        self.with(other, Real::max)
    }

    fn abs(self) -> Self {
        self.map(Real::abs)
    }

    fn powi(self, n: i32) -> Self {
        self.map(|a| Real::powi(a, n))
    }

    fn sqrt(self) -> Self {
        self.map(Real::sqrt)
    }
}

/// **What a margin made from a [`Held`] knows of it**: whether a bound
/// went in, so that its refusal is final only by the ordinary rule and
/// only where none did.
#[derive(Debug, Clone, Copy)]
pub struct HeldTerms(bool);

impl HeldTerms {
    /// The verdict of a margin with these terms, its refusal final no more
    /// where a bound went in.
    fn settle(self, read: Result<SettledSign, OpenSign>) -> Result<SettledSign, OpenSign> {
        read.map_err(|e| if self.0 { e.a_split_may_decide() } else { e })
    }
}

impl sealed::Sealed for HeldTerms {
    fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
        self.settle(sealed::Sealed::sign_of((), reading, against))
    }

    fn holds_members(self) -> bool {
        !self.0
    }
}

impl MarginTerms for HeldTerms {}

/// [`HeldTerms`] of a margin that is a bound over a stretch besides
/// ([`Margin::hull_bound`]).
#[derive(Debug, Clone, Copy)]
pub struct HeldHullBound(HeldTerms, HullBound);

impl sealed::Sealed for HeldHullBound {
    fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
        self.0.settle(self.1.sign_of(reading, against))
    }

    fn holds_members(self) -> bool {
        self.0.holds_members()
    }
}

impl MarginTerms for HeldHullBound {}

/// The terms of a margin whose bounds all pull it down
/// ([`Margin::lower_bound`]): [`HeldTerms`], or [`HeldHullBound`] where it
/// is an end of a hull besides.
#[derive(Debug, Clone, Copy)]
pub struct HeldLowerBound<A = HeldTerms>(A);

impl HeldTerms {
    /// `read`, the reading of a margin with these terms, as what a lower
    /// bound says: `Positive`, or undecided over ends that reach up without
    /// end. Where no bound went in it is the number, and keeps every answer.
    fn floor_read<T: Decide>(
        self,
        read: impl FnOnce() -> Result<SettledSign, OpenSign>,
        against: Against,
    ) -> Result<SettledSign, OpenSign> {
        let Self(bounded) = self;
        one_sample(|| {
            let read = read();
            let positive = matches!(read, Ok(d) if d.sign == Sign::Positive);
            if positive || !bounded {
                return (0, read);
            }
            let ends = seen(&read).open_above();
            (0, Err(OpenSign::over_ends(ends, against, T::WITNESS)))
        })
    }
}

impl sealed::Sealed for HeldLowerBound {
    fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
        self.0
            .floor_read::<T>(|| self.0.sign_of(reading, against), against)
    }
}

impl sealed::Sealed for HeldLowerBound<HeldHullBound> {
    fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<SettledSign, OpenSign> {
        self.0
            .0
            .floor_read::<T>(|| self.0.sign_of(reading, against), against)
    }
}

impl MarginTerms for HeldLowerBound {}

impl MarginTerms for HeldLowerBound<HeldHullBound> {}

impl<T: Real> Margin<T, HeldHullBound> {
    /// [`Margin::lower_bound`] of an end of a hull: its reading is asked
    /// what [`Margin::hull_bound`] asks, and answers what a lower bound does.
    pub fn lower_bound(self) -> Margin<T, HeldLowerBound<HeldHullBound>> {
        Margin {
            reading: self.reading,
            terms: HeldLowerBound(self.terms),
        }
    }
}

impl<T: Real> Margin<T> {
    /// Door: [`Margin::of`] a [`Held`] length.
    pub fn held(x: Held<T>) -> Margin<T::Value, HeldTerms> {
        Margin {
            reading: x.value,
            terms: HeldTerms(x.bounded),
        }
    }

    /// Door: [`Margin::levered`] over [`Held`] numbers, `x · arm`.
    pub fn held_levered(x: Held<T>, arm: Lever<Held<T>>) -> Margin<T::Value, HeldTerms> {
        Margin::held(x * arm.0)
    }
}

impl<T: Real> Margin<T, HeldTerms> {
    /// [`Margin::hull_bound`] of a margin made from [`Held`] numbers, on
    /// the same terms.
    pub fn hull_bound(self) -> Margin<T, HeldHullBound> {
        Margin {
            reading: self.reading,
            terms: HeldHullBound(self.terms, HullBound(())),
        }
    }

    /// **This margin, whose reading is an upper bound on a magnitude**:
    /// [`Margin::at_most`] of a bound that was computed. A `Zero` that the
    /// scalar proves of the reading is kept, and a reading past the band
    /// is undecided between zero and it, and never final. Where the
    /// distance can also be measured at one place, the two are decided
    /// together ([`crate::k_stats::decide_measured`]).
    ///
    /// [`Margin::at_most`] takes the `f64` that a bound ends at, which is
    /// read before the decision: a magnitude that is zero by identity would
    /// lose its proof there, and be decided on its bracket, which can stand
    /// far wider than the band. A bound still held is decided through this
    /// door, and kept as an `f64` after.
    pub fn upper_bound(self) -> Margin<T, UpperBound> {
        Margin {
            reading: self.reading,
            terms: UpperBound(()),
        }
    }

    /// **This margin, whose reading every bound in it pulls down**: the
    /// mirror of [`Margin::upper_bound`], and [`Margin::at_least`] of a
    /// bound that was computed. It decides `Positive`, or is undecided over
    /// ends that reach up without end, and never final: a floor that is not
    /// positive shows nothing of the number above it. Where no bound went
    /// in, the reading is the number and keeps every answer.
    ///
    /// The caller owes the direction: an upper bound is subtracted or
    /// divided by, and a lower one added, or multiplied by what is not
    /// negative.
    pub fn lower_bound(self) -> Margin<T, HeldLowerBound> {
        Margin {
            reading: self.reading,
            terms: HeldLowerBound(self.terms),
        }
    }
}
