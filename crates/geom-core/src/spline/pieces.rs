//! **A span's Bernstein row**, at any scalar: read off its B-spline
//! coefficients by the blossom ([`span_row`], the one body of the plain
//! recurrence), with the binomials the
//! Bernstein products read ([`binomial_at`], [`binomial_pairs`]). A span's
//! pieces are cut from the products of these rows by de Casteljau
//! halving (`super::derivative`), not from the row here.

use core::ops::{Add, Mul};

use std::sync::OnceLock;

use crate::exact::Expansion;
use crate::real::Real;
use crate::spline::SpanLocate;

/// The largest `n` whose every binomial is an exact `f64`:
/// `C(56, 28) < 2⁵³`, and `C(57, 25)` is the first that is not
/// representable. It names a representation and no limit: a row past it
/// is held as exact sums of `f64`s ([`BinomialRow`]).
// work-bound: unspendable — no loop: past it the same row is held as exact sums
pub const BINOMIAL_EXACT_MAX: usize = 56;

/// The largest `n` whose every binomial is below the greatest `f64`:
/// `C(1029, 514) ≈ 1.4·10³⁰⁸`. No scalar here holds the middle of a row
/// past it, so such a row is poison and refuses what reads it.
// work-bound: unspendable — no loop: the last degree whose row an `f64` holds
const BINOMIAL_FINITE_MAX: usize = 1029;

/// Pascal's triangle through [`BINOMIAL_EXACT_MAX`], summed in integers,
/// so every entry is the exact binomial: `C(n, k)` at `[n][k]`, `0` for
/// `k > n`.
static BINOMIALS: [[f64; BINOMIAL_EXACT_MAX + 1]; BINOMIAL_EXACT_MAX + 1] = {
    // work-bound: unspendable — no loop: the size of a table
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
// work-bound: unspendable — no loop: the size of an integer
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
    /// itself at [`crate::Sym`] while its form holds one (to about 256
    /// bits, past which a decision on it stays undecided), the rounded
    /// integer at `f64`. Never a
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

/// **Every product `C(m, i)·C(n, k)` at `T`**, row-major in `i` over
/// `n + 1` columns: the weights of a product of two Bernstein rows, each
/// formed at `T` from the exact integers, so an enclosure of its integer
/// at an enclosure scalar. Two binomials multiplied at `f64` round past
/// row 56, and the rounded number standing as a point is no enclosure.
#[must_use]
pub fn binomial_pairs<T: Real>(m: usize, n: usize) -> Vec<T> {
    let (a, b): (Vec<T>, Vec<T>) = (binomials(m), binomials(n));
    a.iter()
        .flat_map(|x| b.iter().map(move |y| *x * *y))
        .collect()
}

/// The row `C(n, 0) ..= C(n, n)` at `T`, each as [`binomial_at`] reads it.
#[must_use]
pub fn binomials<T: Real>(n: usize) -> Vec<T> {
    let row = BinomialRow::of(n);
    (0..=n).map(|k| row.at(k)).collect()
}

/// `C(n, k)` rounded to an `f64`, `0` for `k > n`: [`binomial_at`] at
/// `f64`, so exact for every `n ≤ 56`, and NaN past `n = 1029`. For a
/// reader of `f64` numbers alone: standing as a point it encloses nothing
/// past row 56, and a certified reader takes [`binomial_at`].
#[must_use]
pub fn binomial_rounded(n: usize, k: usize) -> f64 {
    binomial_at(n, k)
}

/// **The span's Bernstein row** of degree `n = active.len() − 1` on
/// `[u0, u1]`: with `f` the blossom of the piece whose `n + 1` active
/// coefficients are `active`, entry `k` is `f(u0^{n−k}, u1^k)`. `knots` are
/// the held knots and `τ_j = knots[first + j]`, the piece's span being
/// `[τ_n, τ_{n+1}]`: for a degree-`p` spline on span `s`, `first` is
/// `s − p`; for its derivative, whose knots are the spline's shifted by
/// one, it is `s − p + 1`.
///
/// Every step is `x·(1 − α) + y·α`, `α ∈ [0, 1]`, which reads each operand
/// once: an enclosure's width grows by a rounding per step and not by a
/// factor (a step `x + (y − x)·α` reads `x` twice, and widens it about
/// threefold), and where `α` is 0 or 1, as at every step on a whole Bézier
/// span, a coefficient passes through to the bit. Two equal coefficients
/// are the price: their combination is a rounding from them, where a zero
/// difference would keep it exact. A channel that may be one constant, a
/// weight above all, is read by [`channel_row`].
///
/// The work is the degree's square, two triangles of steps:
/// - de Boor's at `u0`, whose last entry of level `n − k` is
///   `c_k = f(u0^{n−k}, τ_{n+1}, …, τ_{n+k})`, the piece's coefficients
///   on `u0` repeated `n` times;
/// - the raising of `u1` in them: `f(u0^{n−k}, u1^s, τ_{n+1}, …, τ_{n+k−s})`
///   is `f`, affine in each argument, at `u1` between `u0` and
///   `τ_{n+1+k−s}`, so `α = (u1 − u0)/(τ_{n+1+k−s} − u0)` of the way from
///   entry `k − 1` to entry `k` of the step before. Entry `k` after `k`
///   steps is the row's.
///
/// The second divides by `τ_{n+1} − u0`, so `u0` lies below the span's
/// upper knot, and `u1` is not below `u0`. A window anywhere in the span's
/// closure is [`super::SpanLocate::restrict_windows`]'s.
///
/// `None` on a knot index past the vector.
pub fn span_row<T: Real, V: Copy + Add<Output = V> + Mul<T, Output = V>>(
    active: &[V],
    knots: &[T],
    first: usize,
    ends: (T, T),
) -> Option<Vec<V>> {
    row_over(active.to_vec(), |j| knots.get(first + j).copied(), ends)
}

/// [`span_row`] over the knots `knot(j) = τ_j`, `1 ≤ j ≤ 2n`.
fn row_over<T: Real, V: Copy + Add<Output = V> + Mul<T, Output = V>>(
    mut d: Vec<V>,
    knot: impl Fn(usize) -> Option<T>,
    (u0, u1): (T, T),
) -> Option<Vec<V>> {
    let n = d.len().checked_sub(1)?;
    let step = |x: V, y: V, alpha: T| x * (T::one() - alpha) + y * alpha;
    let mut row = vec![d[n]; n + 1];
    for r in 1..=n {
        for j in (r..=n).rev() {
            let (lo, hi) = (knot(j)?, knot(j + n + 1 - r)?);
            d[j] = step(d[j - 1], d[j], (u0 - lo) / (hi - lo));
        }
        row[n - r] = d[n];
    }
    for s in 1..=n {
        for k in (s..=n).rev() {
            row[k] = step(row[k - 1], row[k], (u1 - u0) / (knot(n + 1 + k - s)? - u0));
        }
    }
    Some(row)
}

/// **The one plain constant a channel is over a span**, where every active
/// coefficient is it to the bit and it is finite ([`SpanLocate::plain_constant`]): the basis
/// sums to one, so the channel is that constant over the whole span, and so
/// is every row of it, exactly and at every scalar. A value that moves or
/// carries a symbol is none.
pub(super) fn one_constant<T: SpanLocate>(active: impl IntoIterator<Item = T>) -> Option<T> {
    let mut active = active.into_iter();
    let first = active.next()?;
    let bits = (first.plain_constant())
        .filter(|v| v.is_finite())?
        .to_bits();
    active
        .all(|x| x.plain_constant().is_some_and(|v| v.to_bits() == bits))
        .then_some(first)
}

/// **[`span_row`] of one scalar channel, a constant handed on and not
/// stepped** ([`one_constant`]). So a polynomial curve's weights stay its one
/// weight, and their derivative is zero, where the steps would leave each a
/// rounding from it.
///
/// `None` as [`span_row`]'s.
pub fn channel_row<T: SpanLocate>(
    active: &[T],
    knots: &[T],
    first: usize,
    ends: (T, T),
) -> Option<Vec<T>> {
    match one_constant(active.iter().copied()) {
        Some(c) => Some(vec![c; active.len()]),
        None => span_row(active, knots, first, ends),
    }
}

/// **[`channel_row`] of each of the `N` channels** of the control points
/// `active`, as control points.
///
/// `None` as [`span_row`]'s, and for no control points.
pub fn channel_rows<T: SpanLocate, const N: usize>(
    active: &[[T; N]],
    knots: &[T],
    first: usize,
    ends: (T, T),
) -> Option<Vec<[T; N]>> {
    let mut out = active.to_vec();
    for c in 0..N {
        let channel: Vec<T> = active.iter().map(|q| q[c]).collect();
        for (q, x) in out
            .iter_mut()
            .zip(channel_row(&channel, knots, first, ends)?)
        {
            q[c] = x;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// **[`span_row`] over a window anywhere in the span's closure**, its ends
/// in either order: `span` and `ends` are the span's knots and the window's
/// ends as `f64`s, which choose the form, and `held_ends` the ends in the
/// scalar.
///
/// A window given backwards is the row of the window forwards, reversed. A
/// window nearer the span's upper knot than its lower one is read in the
/// mirror `t ↦ −t`, which reverses the coefficients, the knots and the row
/// and rounds nothing: [`span_row`] divides by the distance from the
/// window's start to the upper knot, which is zero for a window at that
/// knot, and the mirror divides by the distance from the lower knot to the
/// window's end. The larger of the two is never less than half the span.
pub(super) fn window_row<T: Real, V: Copy + Add<Output = V> + Mul<T, Output = V>>(
    active: &[V],
    knots: &[T],
    first: usize,
    span: (f64, f64),
    ends: (f64, f64),
    (u0, u1): (T, T),
) -> Option<Vec<V>> {
    if ends.0 > ends.1 {
        let ends = (ends.1, ends.0);
        let mut row = window_row(active, knots, first, span, ends, (u1, u0))?;
        row.reverse();
        return Some(row);
    }
    if ends.1 - span.0 <= span.1 - ends.0 {
        return span_row(active, knots, first, (u0, u1));
    }
    // `−τ_{2n+1−j}`, for `j` from 1 to `2n`.
    let top = first + 2 * active.len() - 1;
    let mirrored = |j: usize| knots.get(top - j).map(|k| -*k);
    let active = active.iter().rev().copied().collect();
    let mut row = row_over(active, mirrored, (-u1, -u0))?;
    row.reverse();
    Some(row)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{
        BINOMIAL_EXACT_MAX, BINOMIAL_FINITE_MAX, binomial_at, binomial_pairs, binomial_rounded,
        binomial_row,
    };
    use crate::dual::Dual64;
    use crate::interval::Interval;
    use crate::interval::certification::Certification as _;
    use crate::spline::compose::exact_q::Q;
    use crate::test_support::RawEnds as _;

    /// `binomial_rounded` is Pascal's triangle in integers, bit for bit, on both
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
            let got: Vec<u64> = (0..=n).map(|k| binomial_rounded(n, k).to_bits()).collect();
            assert_eq!(got, want, "row {n}");
            assert_eq!(binomial_rounded(n, n + 1), 0.0, "past the end of row {n}");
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

    /// A span between uneven, simple and repeated knots, at every span and
    /// over windows whole, inside, a point, and at each knot.
    fn windows(n: usize, mut read: impl FnMut(&[f64], &[f64], usize, (f64, f64))) {
        let mut knots = vec![0.0; n + 1];
        knots.extend([0.5, 1.25, 1.25, 1.5, 3.0]);
        knots.extend(vec![4.0; n + 1]);
        #[allow(clippy::cast_precision_loss)]
        let coeffs: Vec<f64> = (0..n + 6)
            .map(|i| ((i * i * 7 + 3 * i) % 11) as f64 - 5.0)
            .collect();
        for s in n..n + 6 {
            let (a, b) = (knots[s], knots[s + 1]);
            if a >= b {
                continue;
            }
            let at = |f: f64| a + f * (b - a);
            for (x, y) in [
                (0.0, 1.0),
                (0.25, 0.75),
                (0.0, 0.0),
                (0.5, 0.5),
                (1.0, 1.0),
                (0.75, 1.0),
                (1.0 - 1.0 / 1024.0, 1.0),
                (0.0, 1.0 / 1024.0),
            ] {
                read(&coeffs[s - n..=s], &knots, s, (at(x), at(y)));
            }
        }
    }

    /// **A window's row is the blossom's, wherever the window lies**: against
    /// de Boor's recurrence in exact rationals, at `f64` to rounding, and at
    /// `Interval` enclosing it. Given backwards it is the same row reversed,
    /// to the bit. Red where a window at the upper knot is read without the
    /// mirror (it divides by zero there).
    #[test]
    fn a_windows_row_is_its_blossoms_wherever_it_lies() {
        let q = Q::from_f64;
        let blossom = |active: &[f64], knots: &[f64], first: usize, args: &[f64]| {
            let n = active.len() - 1;
            let mut d: Vec<Q> = active.iter().copied().map(q).collect();
            for r in 1..=n {
                for j in (r..=n).rev() {
                    let (lo, hi) = (q(knots[first + j]), q(knots[first + j + n + 1 - r]));
                    let alpha = q(args[r - 1]).sub(&lo).div(&hi.sub(&lo));
                    let rise = d[j].sub(&d[j - 1]).mul(&alpha);
                    d[j] = d[j - 1].add(&rise);
                }
            }
            d[n].clone()
        };
        let point = Interval::point;
        for n in [1, 2, 3, 5, 8] {
            windows(n, |active, knots, s, ends| {
                let span = (knots[s], knots[s + 1]);
                let want: Vec<Q> = (0..=n)
                    .map(|k| {
                        let args: Vec<f64> = (0..n)
                            .map(|r| if r < n - k { ends.0 } else { ends.1 })
                            .collect();
                        blossom(active, knots, s - n, &args)
                    })
                    .collect();
                let what = format!("degree {n} span {s} over {ends:?}");
                let row = super::window_row(active, knots, s - n, span, ends, ends).unwrap();
                for (g, w) in row.iter().zip(&want) {
                    let off = q(*g).sub(w).to_f64_report().abs();
                    assert!(off < 1e-13, "{what}: {g} is {off:e} off");
                }
                let back = (ends.1, ends.0);
                let mut turned = super::window_row(active, knots, s - n, span, back, back).unwrap();
                turned.reverse();
                assert_eq!(row, turned, "{what}, backwards");

                let (lifted, held): (Vec<_>, Vec<_>) = (
                    active.iter().copied().map(point).collect(),
                    knots.iter().copied().map(point).collect(),
                );
                for (ends, turn) in [(ends, false), (back, true)] {
                    let at = (point(ends.0), point(ends.1));
                    let mut row = super::window_row(&lifted, &held, s - n, span, ends, at).unwrap();
                    if turn {
                        row.reverse();
                    }
                    for (g, w) in row.iter().zip(&want) {
                        assert!(
                            g.is_certified()
                                && w.cmp_f64(g.lo()).is_ge()
                                && w.cmp_f64(g.hi()).is_le(),
                            "{what}: {g:?}"
                        );
                        assert!(g.hi() - g.lo() < 1e-12, "{what}: {g:?}");
                    }
                }
            });
        }
    }

    /// **The row carries its inputs' tangents**, wherever the window lies and
    /// whichever way it is given: against central differences of the `f64`
    /// row, the coefficients, the knots and the window's ends all moving. An
    /// end on a knot moves with it.
    #[test]
    fn a_windows_row_carries_every_inputs_tangent() {
        let moved = |x: f64, h: f64| x + h * (0.7 * x * x - 0.4 * x + 0.3);
        let coeff = |i: usize, c: f64, h: f64| {
            #[allow(clippy::cast_precision_loss)]
            let by = 1.3 - 0.6 * i as f64;
            c + h * by
        };
        for n in [1, 2, 3, 5] {
            windows(n, |active, knots, s, ends| {
                for ends in [ends, (ends.1, ends.0)] {
                    let at = |h: f64| {
                        let row: Vec<f64> = active
                            .iter()
                            .enumerate()
                            .map(|(i, &c)| coeff(i, c, h))
                            .collect();
                        let knots: Vec<f64> = knots.iter().map(|&k| moved(k, h)).collect();
                        let ends = (moved(ends.0, h), moved(ends.1, h));
                        let span = (knots[s], knots[s + 1]);
                        super::window_row(&row, &knots, s - n, span, ends, ends).unwrap()
                    };
                    let dual = |x: f64| Dual64::new(x, moved(x, 1.0) - x);
                    let row: Vec<Dual64> = (active.iter().enumerate())
                        .map(|(i, &c)| Dual64::new(c, coeff(i, c, 1.0) - c))
                        .collect();
                    let held: Vec<Dual64> = knots.iter().copied().map(dual).collect();
                    let span = (knots[s], knots[s + 1]);
                    let held_ends = (dual(ends.0), dual(ends.1));
                    let got = super::window_row(&row, &held, s - n, span, ends, held_ends).unwrap();
                    let h = 1e-5;
                    let (up, down) = (at(h), at(-h));
                    for (k, g) in got.iter().enumerate() {
                        let want = (up[k] - down[k]) / (2.0 * h);
                        assert!(
                            (g.deriv - want).abs() < 1e-6 * (1.0 + want.abs()),
                            "degree {n} span {s} over {ends:?}, entry {k}: {} against {want}",
                            g.deriv
                        );
                    }
                }
            });
        }
    }

    /// **A row's enclosure does not widen with the degree.** On a Bézier
    /// span it is the coefficients themselves; on a span between uneven
    /// knots it is wider by a rounding a step, at degrees where a step by
    /// differences would leave nothing: `3⁴⁰` ulps pass the value.
    #[test]
    fn a_high_degree_row_is_as_tight_as_its_coefficients() {
        let point = |x: f64| Interval::from_bounds(x, x);
        for n in [12, 28, 40, 100] {
            #[allow(clippy::cast_precision_loss)]
            let active: Vec<Interval> = (0..=n).map(|i| point(0.1 + (i % 3) as f64)).collect();
            let bezier: Vec<Interval> = [vec![point(0.0); n + 1], vec![point(1.0); n + 1]].concat();
            let ends = (point(0.0), point(1.0));
            let row = super::span_row(&active, &bezier, 0, ends).unwrap();
            for (x, a) in row.iter().zip(&active) {
                assert!(x.lo() <= a.lo() && a.hi() <= x.hi(), "{n}: {x:?} {a:?}");
                assert!(x.hi() - x.lo() < 1e-12, "{n}: {x:?}");
            }
            // One interior knot on each side of the span read.
            let mut knots = vec![point(0.0); n + 1];
            knots.extend([point(0.3), point(1.7)]);
            knots.extend(vec![point(2.9); n + 1]);
            let ends = (point(0.3), point(1.7));
            let row = super::span_row(&active, &knots, 1, ends).unwrap();
            for x in &row {
                assert!(x.hi() - x.lo() < 1e-11, "{n}: {x:?}");
            }
        }
    }

    /// **A product of two binomials encloses its integer**
    /// ([`binomial_pairs`]): against `i128` products, at degree pairs whose
    /// products an `f64` holds and does not. Red where the two are
    /// multiplied at `f64` and the rounded product stands as a point.
    #[test]
    fn a_pair_of_binomials_encloses_its_integer() {
        let choose = |n: u128, k: u128| (0..k).fold(1_u128, |c, j| c * (n - j) / (j + 1));
        for (m, n) in [(5, 7), (28, 28), (30, 29), (57, 3), (40, 41)] {
            let pairs = binomial_pairs::<Interval>(m, n);
            assert_eq!(pairs.len(), (m + 1) * (n + 1));
            for (at, x) in pairs.iter().enumerate() {
                let (i, k) = (at / (n + 1), at % (n + 1));
                let exact = choose(m as u128, i as u128) * choose(n as u128, k as u128);
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let (lo, hi) = (x.lo() as u128, x.hi() as u128);
                assert!(
                    lo <= exact && exact <= hi,
                    "C({m}, {i})·C({n}, {k}) = {exact} is not in {x:?}"
                );
            }
        }
    }

    /// **Every row to the last an `f64` can hold is finite, and the next
    /// is poison**: `C(1029, 514)` is within the range, `C(1030, 515)`
    /// past it. A degree past the range refuses, and never panics or
    /// wraps.
    #[test]
    fn the_last_finite_row_is_served_and_the_next_is_poison() {
        let n = BINOMIAL_FINITE_MAX;
        let middle = binomial_rounded(n, n / 2);
        assert!(
            middle.is_finite() && middle * 2.0 == f64::INFINITY,
            "{middle}"
        );
        let x = binomial_at::<Interval>(n, n / 2);
        assert!(
            x.lo() <= middle && middle <= x.hi() && x.hi().is_finite(),
            "{x:?}"
        );
        assert!(binomial_rounded(n + 1, 3).is_nan());
        assert!(!binomial_at::<Interval>(n + 1, 3).is_certified());
        assert_eq!(
            binomial_rounded(usize::MAX, usize::MAX - 1).to_bits(),
            f64::NAN.to_bits()
        );
    }
}
