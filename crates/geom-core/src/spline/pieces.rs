//! **A span's Bernstein row**, at any scalar: read off its B-spline
//! coefficients by the blossom ([`span_row`]), with the exact binomial
//! table the Bernstein products read ([`binomial`]). A span's pieces
//! are cut from the products of these rows by de Casteljau halving
//! (`super::derivative`), not from the row here.

use core::ops::{Add, Mul, Sub};

use crate::real::Real;

/// The largest `n` whose every binomial [`binomial`] forms is an exact
/// `f64`: `C(56, 28) < 2⁵³`, and `C(57, 25)` is the first that is not
/// representable. The binomial tables' exactness caps read it
/// (`super::compose`'s rows, `super::derivative`'s degree ceiling).
pub const BINOMIAL_EXACT_MAX: usize = 56;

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

/// The row `C(n, 0) ..= C(n, n)`, every entry exact; `None` past
/// [`BINOMIAL_EXACT_MAX`].
pub(super) fn binomial_row(n: usize) -> Option<&'static [f64]> {
    BINOMIALS.get(n)?.get(..=n)
}

/// `C(n, k)` as an `f64`, formed in integers: exact for every
/// `n ≤` [`BINOMIAL_EXACT_MAX`], and past it the exact integer rounded
/// once up to `n = 125`, the last row whose steps all fit a `u128`; no
/// larger `n` is meant. `0` for `k > n`.
#[must_use]
pub fn binomial(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    if let Some(row) = binomial_row(n) {
        return row[k];
    }
    let k = k.min(n - k);
    let exact = (0..k).fold(1_u128, |acc, j| acc * (n - j) as u128 / (j + 1) as u128);
    #[allow(clippy::cast_precision_loss)]
    let exact = exact as f64;
    exact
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
mod tests {
    use super::{BINOMIAL_EXACT_MAX, binomial, binomial_row};

    /// `binomial` is Pascal's triangle in integers, bit for bit, on both
    /// sides of the table's last row; the rows it is read as are exact
    /// integers to the row their docs state, and the next one is not.
    #[test]
    fn binomial_is_pascal_in_the_table_and_past_it() {
        let mut row: Vec<u128> = vec![1];
        for n in 0..=100 {
            #[allow(clippy::cast_precision_loss)]
            let want: Vec<u64> = row.iter().map(|&c| (c as f64).to_bits()).collect();
            let got: Vec<u64> = (0..=n).map(|k| binomial(n, k).to_bits()).collect();
            assert_eq!(got, want, "row {n}");
            assert_eq!(binomial(n, n + 1), 0.0, "past the end of row {n}");
            let held = binomial_row(n).map(|r| r.iter().map(|c| c.to_bits()).collect());
            assert_eq!(held, (n <= BINOMIAL_EXACT_MAX).then_some(want), "held {n}");
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            #[allow(clippy::cast_sign_loss)]
            let exact = row.iter().all(|&c| c as f64 as u128 == c);
            if n <= BINOMIAL_EXACT_MAX + 1 {
                assert_eq!(exact, n <= BINOMIAL_EXACT_MAX, "row {n} is exact");
            }
            row = std::iter::once(1)
                .chain(row.windows(2).map(|w| w[0] + w[1]))
                .chain(std::iter::once(1))
                .collect();
        }
    }
}
