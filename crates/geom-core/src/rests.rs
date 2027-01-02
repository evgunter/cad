//! **What a remainder rests on** ([`Real::left_out`]): every number that
//! moves it, each with the most the remainder moves by for it.

use crate::Real;

/// **Every number that a remainder moves with, each beside a bound on the
/// remainder's rate in it.** A remainder is bounded and not evaluated, so
/// its rate is known only as its caller bounds it: with `x` the numbers and
/// `s` their slopes, `|dR| ≤ Σ s·|dx|`.
///
/// Nothing checks that the list is whole. A number left off it has its part
/// of the rate dropped, silently. So the caller says beside its list why it
/// is whole, a list of none cannot be written, and a number whose slope the
/// caller has not bounded is named too ([`Self::unbounded`]).
///
/// A slope bounds the rate over the whole box that the numbers range over,
/// and where the remainder is zero too. A remainder that is nothing at the
/// numbers' values may grow at once beside them.
#[derive(Clone, Debug)]
pub struct RestsOn<T>(Vec<(Option<T>, T)>);

impl<T: Real> RestsOn<T> {
    /// On each of `xs`, at a rate of at most `|slope|` in it.
    #[must_use]
    pub fn at_most<const N: usize>(slope: T, xs: [T; N]) -> Self {
        const { assert!(N > 0, "a remainder rests on something") };
        Self(xs.map(|x| (Some(slope), x)).into())
    }

    /// On each of `xs`, at a rate that the caller has not bounded: unknown
    /// wherever one of them moves.
    #[must_use]
    pub fn unbounded<const N: usize>(xs: [T; N]) -> Self {
        const { assert!(N > 0, "a remainder rests on something") };
        Self(xs.map(|x| (None, x)).into())
    }

    /// On what `other` names besides.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }

    /// Each slope, `None` where it is not bounded, and its number.
    pub(crate) fn each(&self) -> impl Iterator<Item = (Option<T>, T)> + '_ {
        self.0.iter().copied()
    }

    /// It with every number read by `f`.
    pub(crate) fn map<U>(self, mut f: impl FnMut(T) -> U) -> RestsOn<U> {
        RestsOn(
            self.0
                .into_iter()
                .map(|(slope, x)| (slope.map(&mut f), f(x)))
                .collect(),
        )
    }
}
