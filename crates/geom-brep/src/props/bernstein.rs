//! **A polynomial's Taylor coefficients off its Bernstein row**: at a place
//! or over a piece of `[0, 1]`, for the rules that integrate by them
//! ([`super::rational_rim`], [`super::quad`]'s straight rims).
//!
//! Order `k` of `f` is itself a polynomial of where it is taken, `f⁽ᵏ⁾/k!`,
//! of degree `p − k` and Bernstein row `C(p, k)·Δᵏb`. Read there it is a sum
//! of its row by the basis, whose weights are positive and add to one, so its
//! rounding is the row's. A power form's terms cancel instead, and its
//! rounding grows with a power of the degree.

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::spline::pieces::{binomial_at, binomials};

use super::bracket::{mid, pt};

/// A polynomial's Taylor coefficients of order `0..K` as functions of where
/// they are taken: each its Bernstein row on `[0, 1]`.
#[derive(Clone, Debug)]
pub(super) struct TaylorRows<const K: usize> {
    /// Order `k`'s row `c`, each entry times its basis binomial
    /// `C(p − k, i)`; empty past the polynomial's degree, where the
    /// coefficient is zero.
    terms: [Vec<Interval>; K],
    /// Order `k`'s hull, which holds that coefficient everywhere on
    /// `[0, 1]`.
    hulls: [Interval; K],
}

/// Where in `[0, 1]` coefficients are read: a middle, its basis powers up to
/// a degree, and how far the piece reaches from it. The rows read at one
/// place share it.
pub(super) struct Place {
    up: Vec<Interval>,
    down: Vec<Interval>,
    reach: Interval,
}

impl Place {
    /// The piece `s`, for rows of degree `p` and less.
    pub(super) fn of(s: Interval, p: usize) -> Self {
        let at = pt(mid(s));
        Self {
            up: powers(at, p),
            down: powers(Interval::one() - at, p),
            reach: s - at,
        }
    }
}

/// `x⁰ ..= xⁿ`.
fn powers(x: Interval, n: usize) -> Vec<Interval> {
    core::iter::successors(Some(Interval::one()), |&y| Some(y * x))
        .take(n + 1)
        .collect()
}

impl<const K: usize> TaylorRows<K> {
    /// Of the Bernstein row `row`, of degree `p = row.len() − 1`: order `k`
    /// is of row `C(p, k)·Δᵏb`.
    pub(super) fn of(row: &[Interval]) -> Self {
        let p = row.len() - 1;
        let mut difference = row.to_vec();
        let mut hulls = [Interval::zero(); K];
        let terms = core::array::from_fn(|k| {
            if k > p {
                return Vec::new();
            }
            if k > 0 {
                difference = difference.windows(2).map(|w| w[1] - w[0]).collect();
            }
            let scale: Interval = binomial_at(p, k);
            let coefficients = difference.iter().map(|&x| x * scale);
            hulls[k] = coefficients
                .clone()
                .reduce(Interval::hull)
                .unwrap_or_else(Interval::zero);
            coefficients
                .zip(binomials::<Interval>(p - k))
                .map(|(c, n)| c * n)
                .collect()
        });
        Self { terms, hulls }
    }

    /// The polynomial's degree.
    pub(super) fn degree(&self) -> usize {
        self.terms[0].len() - 1
    }

    /// The coefficients over the piece `at`, each enclosed for every place in
    /// it: in its row's hull, and each but the last its value at the middle
    /// plus its slope times the reach, by the mean value theorem, since
    /// `(f⁽ᵏ⁾/k!)′ = (k + 1)·f⁽ᵏ⁺¹⁾/(k + 1)!`.
    pub(super) fn over(&self, at: &Place) -> [Interval; K] {
        let mut out = self.hulls;
        for k in (0..K - 1).rev() {
            let row = &self.terms[k];
            let value = row
                .iter()
                .enumerate()
                .fold(Interval::zero(), |sum, (i, &c)| {
                    sum + c * at.up[i] * at.down[row.len() - 1 - i]
                });
            #[allow(clippy::cast_precision_loss)]
            let slope = out[k + 1] * pt((k + 1) as f64);
            out[k] = out[k].meet_sound(value + slope * at.reach);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    /// `Σ cₖ·xᵏ` of a Bernstein row's own polynomial about `at`, by its exact
    /// coefficients there: the row of `(x + 1)·(x − 2)·…` would hide a
    /// binomial, so the row is `(−1)ʲ·(1 + j)`.
    fn row(p: usize) -> Vec<Interval> {
        #[allow(clippy::cast_precision_loss)]
        (0..=p)
            .map(|j| pt((1 + j) as f64 * if j % 2 == 0 { 1.0 } else { -1.0 }))
            .collect()
    }

    /// **The coefficients over a piece hold those at every place in it**, at
    /// degrees 1 to 26, below and past the orders read, and a place's own are
    /// a rounding wide. Red where a coefficient is read at the piece's middle
    /// alone, and where a slope loses its `k + 1`.
    #[test]
    fn a_pieces_coefficients_hold_every_places() {
        for p in [1, 2, 3, 5, 8, 13, 20, 26] {
            let rows = TaylorRows::<17>::of(&row(p));
            assert_eq!(rows.degree(), p);
            for (lo, hi) in [(0.0, 1.0), (0.25, 0.5), (0.5, 0.5625)] {
                let over = rows.over(&Place::of(Interval::from_bounds(lo, hi), p));
                for i in 0..=8 {
                    let x = lo + (hi - lo) * f64::from(i) / 8.0;
                    let at = rows.over(&Place::of(pt(x), p));
                    for (k, (o, a)) in over.iter().zip(at).enumerate() {
                        assert!(
                            o.lo() <= a.hi() && a.lo() <= o.hi(),
                            "degree {p}, order {k} at {x}: {a:?} outside {o:?}"
                        );
                        // The last order is read over the whole of `[0, 1]`.
                        assert!(
                            k == 16 || a.width() <= 1e-13 * rows.hulls[k].mag().max(1.0),
                            "degree {p}, order {k} at {x}: {a:?}"
                        );
                    }
                }
            }
        }
    }

    /// **A row's coefficients are its polynomial's**: they carry it from one
    /// place to another, at every degree the orders hold whole. Red where a
    /// binomial of the row's differences is dropped, and where one of the
    /// basis is.
    #[test]
    fn a_places_coefficients_carry_the_polynomial_to_another() {
        for p in 1..=16 {
            let rows = TaylorRows::<17>::of(&row(p));
            let from = rows.over(&Place::of(pt(0.375), p));
            for x in [0.0, 0.5, 1.0] {
                let carried = from
                    .iter()
                    .rev()
                    .fold(Interval::zero(), |sum, &c| sum * pt(x - 0.375) + c);
                // The polynomial by de Casteljau's steps, which reads no
                // binomial.
                let mut b = row(p);
                while b.len() > 1 {
                    b = b
                        .windows(2)
                        .map(|w| w[0] * pt(1.0 - x) + w[1] * pt(x))
                        .collect();
                }
                assert!(
                    carried.lo() <= b[0].hi() && b[0].lo() <= carried.hi(),
                    "degree {p} at {x}: {carried:?} and {:?}",
                    b[0]
                );
                assert!(carried.width() <= 1e-9, "degree {p} at {x}: {carried:?}");
            }
        }
    }
}
