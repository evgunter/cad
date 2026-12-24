//! **A span's Bernstein row**, at any scalar: read off its B-spline
//! coefficients by the blossom ([`span_row`]), with the binomials the
//! Bernstein products read ([`binomial`], [`binomial_at`]). A span's
//! pieces are cut from the products of these rows by de Casteljau
//! halving (`super::derivative`), not from the row here.

use core::ops::{Add, Mul, Sub};

use std::sync::OnceLock;

use crate::exact::Expansion;
use crate::real::Real;

/// The largest `n` whose every binomial is an exact `f64`:
/// `C(56, 28) < 2⁵³`, and `C(57, 25)` is the first that is not
/// representable. It names a representation and no limit: a row past it
/// is held as exact sums of `f64`s ([`BinomialRow`]).
pub(super) const BINOMIAL_EXACT_MAX: usize = 56;

/// The largest `n` whose every binomial is below the greatest `f64`:
/// `C(1029, 514) ≈ 1.4·10³⁰⁸`. No scalar here holds the middle of a row
/// past it, so such a row is poison and refuses what reads it.
const BINOMIAL_FINITE_MAX: usize = 1029;

/// Pascal's triangle through [`BINOMIAL_EXACT_MAX`], summed in integers,
/// so every entry is the exact binomial: `C(n, k)` at `[n][k]`, `0` for
/// `k > n`.
static BINOMIALS: [[f64; BINOMIAL_EXACT_MAX + 1]; BINOMIAL_EXACT_MAX + 1] = {
    const N: usize = BINOMIAL_EXACT_MAX + 1;
    let mut exact = [[0_u64; N]; N];
    let mut table = [[0.0; N]; N];
    let mut n = 0;
    while n < N {
        let mut k = 0;
        while k <= n {
            exact[n][k] = if k == 0 {
                1
            } else {
                exact[n - 1][k - 1] + exact[n - 1][k]
            };
            #[allow(clippy::cast_precision_loss)]
            let entry = exact[n][k] as f64;
            table[n][k] = entry;
            k += 1;
        }
        n += 1;
    }
    table
};

/// The 64-bit words that hold every binomial of row
/// [`BINOMIAL_FINITE_MAX`], least significant first.
const WORDS: usize = 17;

/// Row `n` for `BINOMIAL_EXACT_MAX < n ≤ BINOMIAL_FINITE_MAX`, every
/// entry the exact integer as an unevaluated sum of `f64`s: Pascal's
/// recurrence in integers, each word then split into halves an `f64`
/// holds. Kept for the life of the process, one row per degree asked
/// for.
fn summed_row(n: usize) -> &'static [Expansion] {
    static ROWS: [OnceLock<Vec<Expansion>>; BINOMIAL_FINITE_MAX + 1] =
        [const { OnceLock::new() }; BINOMIAL_FINITE_MAX + 1];
    ROWS[n].get_or_init(|| {
        let mut one = [0_u64; WORDS];
        one[0] = 1;
        let mut row = vec![one];
        for _ in 0..n {
            // In place from the end, so each step reads the row above.
            row.push(one);
            for k in (1..row.len() - 1).rev() {
                let (above, here) = row.split_at_mut(k);
                let mut carry = false;
                for (x, y) in here[0].iter_mut().zip(&above[k - 1]) {
                    let (sum, over) = x.overflowing_add(*y);
                    let (sum, more) = sum.overflowing_add(u64::from(carry));
                    (*x, carry) = (sum, over | more);
                }
            }
        }
        row.iter().map(held).collect()
    })
}

/// The integer of `words`, exactly.
fn held(words: &[u64; WORDS]) -> Expansion {
    let mut sum = Expansion::default();
    let mut scale = 1.0;
    // A word past the value is zero and is not scaled: its scale is past
    // the range.
    let used = words.iter().rposition(|w| *w != 0).map_or(0, |top| top + 1);
    for word in &words[..used] {
        for half in [word & 0xffff_ffff, word >> 32] {
            #[allow(clippy::cast_precision_loss)]
            let part = half as f64;
            if half != 0 {
                sum.add(part * scale);
            }
            scale *= 4_294_967_296.0;
        }
    }
    sum.compressed()
}

/// **The row `C(n, 0) ..= C(n, n)`, every entry held exactly**: as one
/// `f64` through [`BINOMIAL_EXACT_MAX`], as a sum of them past it.
#[derive(Clone, Copy)]
pub(super) enum BinomialRow {
    /// Every entry one exact `f64`.
    Exact(&'static [f64]),
    /// Every entry an exact sum of `f64`s.
    Summed(&'static [Expansion]),
    /// Past [`BINOMIAL_FINITE_MAX`]: no entry is held.
    Past,
}

impl BinomialRow {
    /// Row `n`.
    pub(super) fn of(n: usize) -> Self {
        if let Some(row) = binomial_row(n) {
            Self::Exact(row)
        } else if n <= BINOMIAL_FINITE_MAX {
            Self::Summed(summed_row(n))
        } else {
            Self::Past
        }
    }

    /// **Entry `k` at `T`, `k ≤ n`**: the exact integer where an `f64`
    /// holds it. Where none does, the exact parts are summed at `T`: an
    /// enclosure of the integer at an enclosure scalar, the integer
    /// itself at [`crate::Sym`], the rounded integer at `f64`. Never a
    /// rounded number standing as a point.
    pub(super) fn at<T: Real>(self, k: usize) -> T {
        // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a count held as f64:
        //   an exact binomial integer, or one part of its exact sum
        let part = |c: f64| T::from_f64(c);
        match self {
            Self::Exact(row) => part(row[k]),
            Self::Summed(row) => {
                let parts = row[k].components().iter().map(|&c| part(c));
                // A binomial is at least one, so there is a part.
                parts.reduce(|a, b| a + b).unwrap_or_else(T::zero)
            }
            Self::Past => part(f64::NAN),
        }
    }
}

/// The row `C(n, 0) ..= C(n, n)`, every entry one exact `f64`; `None`
/// past [`BINOMIAL_EXACT_MAX`], where [`BinomialRow`] holds it.
pub(super) fn binomial_row(n: usize) -> Option<&'static [f64]> {
    BINOMIALS.get(n)?.get(..=n)
}

/// **`C(n, k)` at `T`**, `0` for `k > n`: what a certified reader of a
/// binomial takes. Exact where an `f64` holds the integer, an enclosure
/// of it at an enclosure scalar where none does, and poison past row
/// 1029, whose middle no `f64` reaches.
#[must_use]
pub fn binomial_at<T: Real>(n: usize, k: usize) -> T {
    if k > n {
        return T::zero();
    }
    BinomialRow::of(n).at(k)
}

/// `C(n, k)` as an `f64`, `0` for `k > n`: [`binomial_at`] at `f64`, so
/// exact for every `n ≤ 56`, the integer rounded past that, and NaN past
/// `n = 1029`. A rounded binomial is no point enclosure: a certified
/// reader takes [`binomial_at`].
#[must_use]
pub fn binomial(n: usize, k: usize) -> f64 {
    binomial_at(n, k)
}

/// The blossom of one span's polynomial piece at the arguments
/// `arg(1), …, arg(n)`: de Boor's recurrence on the span's `n + 1`
/// active coefficients `active`, argument `arg(r)` at level `r`, every
/// step a two-point combination at the ratio
/// `(arg − τ_j)/(τ_{j+n+1−r} − τ_j)` formed at `T` over the held knots
/// `τ_j = knots[first + j]`. For a degree-`p` spline on span `s`,
/// `first` is `s − p`; for its derivative, whose knots are the
/// spline's shifted by one, it is `s − p + 1`. The recurrence
/// [`super::CoeffWindow::blossom`] runs on a certification row, at any
/// scalar and on a vector or a scalar row. `None` on a knot index past
/// the vector.
pub fn blossom<T: Real, V: Copy + Add<Output = V> + Sub<Output = V> + Mul<T, Output = V>>(
    active: &[V],
    knots: &[T],
    first: usize,
    arg: impl Fn(usize) -> T,
) -> Option<V> {
    let n = active.len().checked_sub(1)?;
    let mut d = active.to_vec();
    for r in 1..=n {
        let t = arg(r);
        for jj in (r..=n).rev() {
            let j = first + jj;
            let (lo, hi) = (*knots.get(j)?, *knots.get(j + n + 1 - r)?);
            let ratio = (t - lo) / (hi - lo);
            d[jj] = d[jj - 1] + (d[jj] - d[jj - 1]) * ratio;
        }
    }
    d.last().copied()
}

/// The span's Bernstein row of degree `active.len() − 1` on
/// `[u0, u1]`: entry `k` is the [`blossom`] at `(u0^{n−k}, u1^k)`.
pub fn span_row<T: Real, V: Copy + Add<Output = V> + Sub<Output = V> + Mul<T, Output = V>>(
    active: &[V],
    knots: &[T],
    first: usize,
    (u0, u1): (T, T),
) -> Option<Vec<V>> {
    let n = active.len().checked_sub(1)?;
    (0..=n)
        .map(|k| blossom(active, knots, first, |r| if r <= n - k { u0 } else { u1 }))
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{BINOMIAL_EXACT_MAX, BINOMIAL_FINITE_MAX, binomial, binomial_at, binomial_row};
    use crate::interval::Interval;
    use crate::test_support::RawEnds as _;

    /// `binomial` is Pascal's triangle in integers, bit for bit, on both
    /// sides of the table's last row and to the last row a `u128` holds;
    /// the rows the table holds are exact integers, and the next one is
    /// not. **At `Interval` every entry encloses its integer**, a point
    /// where an `f64` holds it: red where a rounded binomial enters as a
    /// point.
    #[test]
    fn binomial_is_pascal_in_the_table_and_past_it() {
        let mut row: Vec<u128> = vec![1];
        for n in 0..=130 {
            #[allow(clippy::cast_precision_loss)]
            let want: Vec<u64> = row.iter().map(|&c| (c as f64).to_bits()).collect();
            let got: Vec<u64> = (0..=n).map(|k| binomial(n, k).to_bits()).collect();
            assert_eq!(got, want, "row {n}");
            assert_eq!(binomial(n, n + 1), 0.0, "past the end of row {n}");
            let held = binomial_row(n).map(|r| r.iter().map(|c| c.to_bits()).collect());
            assert_eq!(held, (n <= BINOMIAL_EXACT_MAX).then_some(want), "held {n}");
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            #[allow(clippy::cast_sign_loss)]
            let holds = |c: u128| c as f64 as u128 == c;
            if n <= BINOMIAL_EXACT_MAX + 1 {
                let exact = row.iter().all(|&c| holds(c));
                assert_eq!(exact, n <= BINOMIAL_EXACT_MAX, "row {n} is exact");
            }
            for (k, &c) in row.iter().enumerate() {
                let x = binomial_at::<Interval>(n, k);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let (lo, hi) = (x.lo() as u128, x.hi() as u128);
                assert!(lo <= c && c <= hi, "C({n}, {k}) = {c} is not in {x:?}");
                assert!(x.hi() <= x.lo().next_up().next_up().next_up(), "{x:?}");
                assert!(
                    !holds(c) || lo == hi,
                    "C({n}, {k}) = {c} is no point: {x:?}"
                );
            }
            row = std::iter::once(1)
                .chain(row.windows(2).map(|w| w[0] + w[1]))
                .chain(std::iter::once(1))
                .collect();
        }
    }

    /// **Every row to the last an `f64` can hold is finite, and the next
    /// is poison**: `C(1029, 514)` is within the range, `C(1030, 515)`
    /// past it. A degree past the range refuses, and never panics or
    /// wraps.
    #[test]
    fn the_last_finite_row_is_served_and_the_next_is_poison() {
        let n = BINOMIAL_FINITE_MAX;
        let middle = binomial(n, n / 2);
        assert!(
            middle.is_finite() && middle * 2.0 == f64::INFINITY,
            "{middle}"
        );
        let x = binomial_at::<Interval>(n, n / 2);
        assert!(
            x.lo() <= middle && middle <= x.hi() && x.hi().is_finite(),
            "{x:?}"
        );
        assert!(binomial(n + 1, 3).is_nan());
        assert!(!binomial_at::<Interval>(n + 1, 3).is_certified());
        assert_eq!(
            binomial(usize::MAX, usize::MAX - 1).to_bits(),
            f64::NAN.to_bits()
        );
    }
}
