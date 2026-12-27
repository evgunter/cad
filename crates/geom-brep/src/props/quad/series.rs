//! **A polynomial over a weight's cube, integrated by its own series**:
//! `∫₀¹ G(ξ)/w(ξ)³ dξ` for polynomials `G` and `w` given by their Bernstein
//! rows.
//!
//! The rule is the curved rims' ([`crate::props::taylor`]) at a higher order.
//! On a panel about `x`, `F = G/w³` has the Taylor coefficients `q_k` there
//! (jets, their product and their reciprocal), and with `K − 1` = 16, which
//! is even, Taylor's theorem and the mean value theorem give
//!
//! ```text
//! ∫ F = Σ_{k<16} q_k(x)·∫(ξ − x)ᵏ + q_16(η)·∫(ξ − x)¹⁶
//! ```
//!
//! for some `η` in the panel. So the remainder is `q_16` enclosed over the
//! whole panel: the same jets, on the enclosures over every place in it of
//! the coefficients of `G` and of `w` ([`TaylorRows::over`]). It bounds the
//! whole integrand, the weight included, and nothing is estimated from one
//! count of panels against another. `w` lies between its row's least and
//! greatest coefficient, so it is certified positive where they are.
//!
//! `q_16` over a panel falls as its length to the sixteenth, so a panel is
//! halved until its remainder is of the integrand's rounding ([`SETTLED`]),
//! within a count ([`PANELS`]). Where the weights of a span lie so far apart
//! that the count does not do, there is no answer, and the caller keeps its
//! own rule.
//!
//! **What is left is the rounding of the rows**, which are sums of positive
//! weights at every step but the differences. The order `k` of a degree `d`
//! is read off a difference whose rounding is `2ᵏ·C(d, k)` of the row's, by
//! the `k`-th power of the panel's half-length `r`: some `(1 + 2r)^d` of the
//! row's rounding in all. So the panels start at a power of two no less than
//! the degree, which holds that under `e`.

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_lo, max_bound};

use crate::props::bernstein::{Place, TaylorRows};
use crate::props::bracket::pt;
use crate::props::taylor::{Jet, moments, on_a_piece};

/// The Taylor coefficients carried, the remainder's last.
// work-bound: unspendable — no loop: the coefficients of a jet, and how many panels a span takes turns on how many
const CARRIED: usize = 17;

/// The panels one integral reads at most, the halved ones among them.
// work-bound: construction — a span that it does not settle has no answer here, and the lane takes its own rule
const PANELS: usize = 128;

/// Weight of one panel: the two jets it reads take some 60 µs in release at
/// any degree, in the unit where ten are 9.1 µs.
// work-bound: unspendable — no loop: what a panel is charged
pub(super) const W_PANEL: usize = 66;

/// The panels are settled where their remainders' widths come to at most this
/// share of the integrand's magnitude ([`size`]).
pub(super) const SETTLED: f64 = 1.0 / (1u64 << 46) as f64;

/// The jet of `G/w³` over the piece `s` of `[0, 1]`, `None` where `w` is not
/// certified positive there.
fn quotient(g: &TaylorRows<CARRIED>, w: &TaylorRows<CARRIED>, s: Interval) -> Option<Jet<CARRIED>> {
    let at = Place::of(s, g.degree().max(w.degree()));
    let (g, w) = (Jet(g.over(&at)), Jet(w.over(&at)));
    (w.0[0].is_certified() && certified_lo(w.0[0]) > 0.0).then(|| {
        let v = w.recip();
        g.mul(v.sqr().mul(v))
    })
}

/// `∫ G/w³` over the panel of `[0, 1]` about `c`, `r` to each side: the
/// terms' sum and the remainder.
fn panel(
    g: &TaylorRows<CARRIED>,
    w: &TaylorRows<CARRIED>,
    (c, r): (f64, f64),
) -> Option<(Interval, Interval)> {
    let at = quotient(g, w, pt(c))?;
    let over = quotient(g, w, Interval::from_bounds(c - r, c + r))?;
    Some(on_a_piece(&at, &over, &moments(pt(r), pt(-r))))
}

/// The integrand's magnitude: its greatest at a few places. It only says how
/// far the panels are cut, and bounds nothing.
fn size(g: &TaylorRows<CARRIED>, w: &TaylorRows<CARRIED>) -> f64 {
    let at = |k: i32| {
        let place = Place::of(pt(f64::from(k) / 8.0), g.degree().max(w.degree()));
        (g.over(&place)[0] / w.over(&place)[0].powi(3)).mag()
    };
    (0..=8).map(at).fold(0.0, max_bound)
}

/// The panels an integral of a `G` of `degree` starts from (module docs).
pub(super) fn least_panels(degree: usize) -> usize {
    degree.next_power_of_two()
}

/// `∫₀¹ G/w³` from the Bernstein rows of `G` and `w` (module docs), `None`
/// where [`PANELS`] panels do not settle it. The panels it reads are counted
/// in `read`, answered or not. Over a weight of one coefficient it is the
/// mean of `G`'s row over the cube.
pub(super) fn integral(g: &[Interval], w: &[Interval], read: &mut usize) -> Option<Interval> {
    if let [w] = w {
        let sum = g.iter().fold(Interval::zero(), |sum, &c| sum + c);
        #[allow(clippy::cast_precision_loss)]
        let mean = sum / pt(g.len() as f64) / w.powi(3);
        return mean.is_certified().then_some(mean);
    }
    let (g, w) = (TaylorRows::of(g), TaylorRows::of(w));
    // Dyadic, a few bits long: every step on `c` and `r` is exact.
    let start = least_panels(g.degree());
    #[allow(clippy::cast_precision_loss)]
    let r = 0.5 / start as f64;
    #[allow(clippy::cast_precision_loss)]
    let mut open: Vec<(f64, f64)> = (0..start)
        .rev()
        .map(|k| ((2 * k + 1) as f64 * r, r))
        .collect();
    let settled = SETTLED * size(&g, &w);
    let mut total = Interval::zero();
    let mut left = PANELS;
    while let Some((c, r)) = open.pop() {
        if left == 0 {
            return None;
        }
        left -= 1;
        *read += 1;
        match panel(&g, &w, (c, r)) {
            // The panel's share, by its length.
            Some((value, remainder)) if remainder.width() <= settled * 2.0 * r => {
                total = total + value + remainder;
            }
            _ => open.extend([(c + 0.5 * r, 0.5 * r), (c - 0.5 * r, 0.5 * r)]),
        }
    }
    total.is_certified().then_some(total)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    fn row<const N: usize>(c: [f64; N]) -> Vec<Interval> {
        c.map(pt).to_vec()
    }

    fn misses(x: Interval, value: f64) -> f64 {
        (x.lo() - value).max(value - x.hi()).max(0.0)
    }

    /// The whole of `[0, 1]` as one panel.
    fn whole(g: &[Interval], w: &[Interval]) -> (Interval, Interval) {
        let (g, w) = (TaylorRows::of(g), TaylorRows::of(w));
        panel(&g, &w, (0.5, 0.5)).unwrap()
    }

    /// **A panel's remainder is the whole of what its terms miss**:
    /// `∫₀¹ (ξ − ½)¹⁶ dξ = 2⁻¹⁶/17`, to which no term adds, over a weight of
    /// one, in one panel. Red where it is cut to any share.
    #[test]
    fn a_panels_remainder_is_what_the_terms_miss() {
        // `(ξ − ½)¹⁶` is `Σ C(16, i)·(½ξ)ⁱ·(−½(1 − ξ))¹⁶⁻ⁱ`.
        let g: Vec<Interval> = (0..17)
            .map(|i| pt(if i % 2 == 0 { 1.0 } else { -1.0 } / 65536.0))
            .collect();
        let want = 1.0 / (65536.0 * 17.0);
        let (value, rest) = whole(&g, &row([1.0, 1.0]));
        assert!(misses(value + rest, want) <= 1e-21, "{value:?} {rest:?}");
        assert!(misses(value, 0.0) == 0.0 && value.width() <= 1e-9 * want);
        assert!(misses(value + rest * pt(0.99), want) > 1e-3 * want);
    }

    /// The closed form over a weight that is a line, in one panel:
    /// `∫₀¹ dξ/(1 + aξ)³ = (1 + a/2)/(1 + a)²`. Red where the remainder is
    /// dropped.
    #[test]
    fn a_panels_remainder_holds_the_closed_form() {
        for a in [0.5, 1.0, 3.0] {
            let want = (1.0 + 0.5 * a) / ((1.0 + a) * (1.0 + a));
            let (value, rest) = whole(&row([1.0]), &row([1.0, 1.0 + a]));
            assert!(misses(value + rest, want) <= 2e-16, "{a}");
            assert!(misses(value, want) > 1e-12, "{a}: {value:?} and {want}");
        }
    }

    /// `∫₀¹ (g₀ + g₁ξ + g₂ξ²)/(1 + a²ξ²)³ dξ`: with `b = 1 + a²`,
    /// `1/(4b²) + 3/(8b) + 3·atan(a)/(8a)` of `g₀`, `(1 − 1/b²)/(4a²)` of
    /// `g₁`, and of `g₂` `∫ dξ/(1 + a²ξ²)²` less the first of these, over `a²`.
    fn round([g0, g1, g2]: [f64; 3], a: f64) -> f64 {
        let b = 1.0 + a * a;
        let third = 0.25 / (b * b) + 0.375 / b + 0.375 * a.atan() / a;
        let second = 0.5 / b + 0.5 * a.atan() / a;
        g0 * third + g1 * (1.0 - 1.0 / (b * b)) / (4.0 * a * a) + g2 * (second - third) / (a * a)
    }

    /// **The answer holds the closed form over a weight that is no line**, as
    /// every arc's is, to about its rounding: `G` of degree 0 to 2, raised to
    /// degree 13, over `1 + a²ξ²`, at weights up to a thousand to one. Red
    /// where a binomial is read as one, where `w`'s coefficients are taken at
    /// the panel's middle alone, and where the cube is read as a square.
    #[test]
    fn an_integral_over_a_round_weight_holds_the_closed_form() {
        for a in [0.5f64, 1.0, 3.0, 10.0, 31.0] {
            let w = row([1.0, 1.0, 1.0 + a * a]);
            for g in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [2.0, -1.0, 3.0]] {
                let low = [g[0], g[0] + 0.5 * g[1], g[0] + g[1] + g[2]].map(pt);
                let ones = vec![Interval::one(); 12];
                let raised = geom_core::spline::derivative::row_product(&low, &ones).unwrap();
                for held in [&low[..], &raised[..]] {
                    let got = integral(held, &w, &mut 0).unwrap_or_else(|| panic!("{a} {g:?}"));
                    let want = round(g, a);
                    let size = g.map(f64::abs).iter().sum::<f64>();
                    assert!(
                        misses(got, want) <= 4e-16 * size,
                        "{a} {g:?}: {got:?} {want}"
                    );
                    assert!(got.width() <= 1e-12 * size, "{a} {g:?}: {got:?}");
                }
            }
        }
    }

    /// **An integral carries its panels' remainders**: over the line
    /// `1 + 15ξ/64` one panel's is just small enough to settle, some five times
    /// as wide as its terms' rounding, and the terms alone miss the closed form.
    /// Red where a panel is added without its remainder.
    #[test]
    fn an_integral_carries_what_its_panels_leave() {
        // Exact but for the division: `1 + a` and its square are short.
        let a = 15.0 / 64.0;
        let want = (1.0 + 0.5 * a) / ((1.0 + a) * (1.0 + a));
        let (g, w) = (row([1.0]), row([1.0, 1.0 + a]));
        let mut read = 0;
        let got = integral(&g, &w, &mut read).unwrap();
        let (terms, rest) = whole(&g, &w);
        assert_eq!(read, 1, "FIXTURE: one panel settles");
        assert!(
            rest.width() > 4.0 * terms.width() && misses(terms, want) > 0.0,
            "FIXTURE: {terms:?} and {rest:?}"
        );
        assert!(
            got.width() >= rest.width() && misses(got, want) == 0.0,
            "{got:?} of {terms:?} and {rest:?}, {want}"
        );
    }

    /// **The quotient's coefficients over a panel hold those at every place
    /// in it**, `G` and `w` both turning there. Red where either's are taken
    /// at the panel's middle alone.
    #[test]
    fn a_quotients_coefficients_over_a_panel_hold_every_places() {
        let g = TaylorRows::of(&row([1.0, -2.0, 3.0, 0.5]));
        let w = TaylorRows::of(&row([1.0, 1.4, 0.8]));
        for (lo, hi) in [(0.0, 1.0), (0.25, 0.5), (0.875, 1.0)] {
            let over = quotient(&g, &w, Interval::from_bounds(lo, hi)).unwrap();
            for i in 0..=8 {
                let x = lo + (hi - lo) * f64::from(i) / 8.0;
                let at = quotient(&g, &w, pt(x)).unwrap();
                for (k, (o, a)) in over.0.iter().zip(at.0).enumerate() {
                    assert!(
                        o.lo() <= a.hi() && a.lo() <= o.hi(),
                        "order {k} at {x}: {a:?} outside {o:?}"
                    );
                }
            }
        }
    }

    /// **A row's rounding is not multiplied by its degree's binomials**: rows
    /// of degree 2 to 26, each coefficient a rounding wide, over a weight that
    /// hardly moves, whose remainder asks no cut at the lower degrees. The
    /// answer is a few of those roundings wide. Red where the panels start at
    /// one: some `2^d` of them.
    #[test]
    fn a_rounded_row_is_read_to_a_few_of_its_roundings() {
        let wide = |x: f64| Interval::from_bounds(x.next_down(), x.next_up());
        for d in [2, 5, 8, 11, 14, 20, 26] {
            let g: Vec<Interval> = (0..=d).map(|k| wide(1.5 + 1e-3 * f64::from(k))).collect();
            let got = integral(&g, &row([1.0, 1.0 + 1e-9]), &mut 0).unwrap();
            assert!(got.width() <= 4e-14, "degree {d}: {:e} wide", got.width());
        }
    }

    /// Over a weight that stands still the integral is the row's mean, a few
    /// roundings wide at any degree.
    #[test]
    fn an_integral_over_one_weight_is_the_rows_mean() {
        for p in [0usize, 4, 13, 26] {
            #[allow(clippy::cast_precision_loss)]
            let g: Vec<Interval> = (0..=p).map(|k| pt(k as f64)).collect();
            #[allow(clippy::cast_precision_loss)]
            let want = 0.5 * p as f64 / 8.0;
            let got = integral(&g, &row([2.0]), &mut 0).unwrap();
            assert!(
                misses(got, want) == 0.0 && got.width() <= 1e-14,
                "{p}: {got:?}"
            );
        }
    }

    /// A weight that reaches zero, and rows that do not certify, have no
    /// answer.
    #[test]
    fn a_weight_that_reaches_zero_has_no_answer() {
        assert!(integral(&row([1.0]), &row([1.0, 0.0]), &mut 0).is_none());
        assert!(integral(&row([1.0]), &row([1.0, -1.0]), &mut 0).is_none());
        assert!(integral(&[Interval::refused()], &row([1.0]), &mut 0).is_none());
        assert!(integral(&[Interval::refused()], &row([1.0, 2.0]), &mut 0).is_none());
    }
}
