//! **A Bernstein form's coefficients, few of them held in place.**
//!
//! A reading of an edge forms many short rows for each piece of it. At `f64`
//! the heap that a `Vec` each took, with a product's general fold, was about
//! a third of a reading. A longer row is a `Vec` still.

use core::ops::{Deref, DerefMut};

/// How many coefficients are held in place: a form of degree seven. No other
/// number was measured.
// work-bound: unspendable — no loop: a longer row is held on the heap, with
// the same coefficients
const IN_PLACE: usize = 8;

/// A row of coefficients, read and written as the slice it is.
#[derive(Clone, Debug)]
pub(super) enum Coefficients<T> {
    /// The first `len` of `at`, one to [`IN_PLACE`]; the rest is filler,
    /// never read.
    Few { len: usize, at: [T; IN_PLACE] },
    /// Longer than [`IN_PLACE`], or empty.
    Many(Vec<T>),
}

impl<T> Deref for Coefficients<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match self {
            Self::Few { len, at } => &at[..*len],
            Self::Many(row) => row,
        }
    }
}

impl<T> DerefMut for Coefficients<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match self {
            Self::Few { len, at } => &mut at[..*len],
            Self::Many(row) => row,
        }
    }
}

impl<T: Copy> FromIterator<T> for Coefficients<T> {
    fn from_iter<I: IntoIterator<Item = T>>(row: I) -> Self {
        let mut row = row.into_iter();
        let Some(first) = row.next() else {
            return Self::Many(Vec::new());
        };
        let (mut len, mut at) = (1, [first; IN_PLACE]);
        for c in row.by_ref() {
            if len == IN_PLACE {
                return Self::Many(at.into_iter().chain([c]).chain(row).collect());
            }
            at[len] = c;
            len += 1;
        }
        Self::Few { len, at }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row reads back as it was given at every length, in place up to
    /// [`IN_PLACE`] and on the heap past it.
    #[test]
    fn a_row_reads_back_at_every_length() {
        for n in 0..=2 * IN_PLACE {
            let row: Vec<usize> = (0..n).map(|i| 10 * i + 3).collect();
            let mut held: Coefficients<usize> = row.iter().copied().collect();
            assert_eq!(*held, *row, "{n} coefficients");
            assert_eq!(
                matches!(held, Coefficients::Few { .. }),
                (1..=IN_PLACE).contains(&n),
                "{n} coefficients"
            );
            if let Some(last) = held.last_mut() {
                *last = 7;
                assert_eq!(held.last(), Some(&7), "{n} coefficients");
                assert_eq!(held.len(), n);
            }
        }
    }
}
