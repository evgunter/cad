//! **A polynomial over a weight's cube, integrated by its own series**:
//! `∫₀¹ G(ξ)/w(ξ)³ dξ` for polynomials `G` and `w` known by their values at
//! equal steps, enclosed to about its rounding.
//!
//! On a panel `ξ = c + r·s`, `s ∈ [−1, 1]`, both polynomials are written in
//! `s`, and `F(s) = G/w³` by its Taylor coefficients `q_k` about `s = 0`
//! (three divisions of series). With `K =` [`ORDER`], which is even, Taylor's
//! theorem gives for each `s` some `η` in the panel with
//!
//! ```text
//! F(s) = Σ_{k<K} q_k·s^k + q_K(η)·s^K
//! ∫_{−1}^{1} F = Σ_{k<K, k even} 2·q_k/(k + 1) + q_K(η′)·2/(K + 1)
//! ```
//!
//! where `q_K(η)` is the `K`-th Taylor coefficient of `F` about `η`, and the
//! second line is the mean value theorem, `s^K` being non-negative and
//! `q_K` continuous. So the remainder is `q_K` enclosed over the whole panel:
//! the same divisions, on the enclosures over every centre `η` of the
//! coefficients of `G` and of `w`. That asks `w` certified positive over the
//! panel, and nothing is estimated from one count of panels against another.
//!
//! `q_K` over a panel falls as `r^K`, so a panel is halved until its
//! remainder is of the integrand's rounding ([`SETTLED`]), within a count
//! ([`PANELS`]). Where the weights of a span lie so far apart that the count
//! does not do, there is no answer, and the caller keeps its own rule.

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_lo};

use crate::props::bracket::pt;

/// The Taylor terms before the remainder's: even, for the mean value step.
// work-bound: unspendable — every term is read, and how many panels a span takes turns on how many
const ORDER: usize = 16;

/// The panels one integral reads at most, the halved ones among them.
// work-bound: construction — a span that it does not settle has no answer here, and the lane takes its own rule
const PANELS: usize = 64;

/// The weight's power under the flux: `f = N/w³`.
// work-bound: unspendable — no search: a formula's exponent
const WEIGHT_POWER: usize = 3;

/// A panel settles where its remainder's width is at most this share of the
/// integrand's magnitude on it.
const SETTLED: f64 = 1.0 / (1u64 << 40) as f64;

/// The widest answer, as a share of the integrand's magnitude: past it the
/// polynomial's own reading from its values has lost too much to rounding.
const LOST: f64 = 1.0 / (1u64 << 30) as f64;

/// **A polynomial by its values at the `d + 1` nodes `j/d` of `[0, 1]`**,
/// held as Newton's divided differences on the integers `0..=d`.
pub(super) struct Sampled(Vec<Interval>);

impl Sampled {
    /// The polynomial of degree below `values.len()` with those values; a
    /// single value is a constant's.
    pub(super) fn through(mut values: Vec<Interval>) -> Self {
        for k in 1..values.len() {
            #[allow(clippy::cast_precision_loss)]
            let step = pt(k as f64);
            for j in (k..values.len()).rev() {
                values[j] = (values[j] - values[j - 1]) / step;
            }
        }
        Self(values)
    }

    /// The coefficients of `s ↦ P(c + r·s)`, by Horner's rule on Newton's
    /// form.
    fn about(&self, c: f64, r: f64) -> Vec<Interval> {
        let Some((last, below)) = self.0.split_last() else {
            return Vec::new();
        };
        #[allow(clippy::cast_precision_loss)]
        let degree = pt(below.len() as f64);
        let (c, r) = (pt(c) * degree, pt(r) * degree);
        let mut out = vec![*last];
        for (k, a) in below.iter().enumerate().rev() {
            #[allow(clippy::cast_precision_loss)]
            let from = c - pt(k as f64);
            let mut next = vec![Interval::zero(); out.len() + 1];
            for (i, o) in out.iter().enumerate() {
                next[i] = next[i] + *o * from;
                next[i + 1] = next[i + 1] + *o * r;
            }
            next[0] = next[0] + *a;
            out = next;
        }
        out
    }
}

/// The first `terms` Taylor coefficients about `η` of the polynomial whose
/// coefficients about `0` are `p`, enclosed over every `η ∈ [−1, 1]`:
/// `Σ_{j ≥ i} C(j, i)·p_j·η^{j−i}`.
fn over_the_panel(p: &[Interval], terms: usize) -> Vec<Interval> {
    let (odd, even) = (
        Interval::from_bounds(-1.0, 1.0),
        Interval::from_bounds(0.0, 1.0),
    );
    (0..terms.min(p.len()))
        .map(|i| {
            let mut choose = 1.0f64;
            let mut sum = p[i];
            for (j, a) in p.iter().enumerate().skip(i + 1) {
                #[allow(clippy::cast_precision_loss)]
                {
                    choose = choose * j as f64 / (j - i) as f64;
                }
                sum = sum + pt(choose) * *a * if (j - i) % 2 == 0 { even } else { odd };
            }
            sum
        })
        .collect()
}

/// The first `terms` coefficients of `g/w³`, `None` where `w`'s first is not
/// certified positive.
fn over_the_cube(g: &[Interval], w: &[Interval], terms: usize) -> Option<Vec<Interval>> {
    let w0 = *w.first()?;
    if !(w0.is_certified() && certified_lo(w0) > 0.0) {
        return None;
    }
    let mut q: Vec<Interval> = (0..terms)
        .map(|k| g.get(k).copied().unwrap_or(Interval::zero()))
        .collect();
    for _ in 0..WEIGHT_POWER {
        for k in 0..terms {
            let mut rest = q[k];
            for (i, wi) in w.iter().enumerate().take(k + 1).skip(1) {
                rest = rest - *wi * q[k - i];
            }
            q[k] = rest / w0;
        }
    }
    Some(q)
}

/// `∫_{−1}^{1} F(s) ds` on one panel (module docs): the terms' sum, the
/// remainder, and a bound on `|F|` over the panel.
fn panel(g: &[Interval], w: &[Interval]) -> Option<(Interval, Interval, f64)> {
    let about = over_the_cube(g, w, ORDER)?;
    let over = over_the_cube(
        &over_the_panel(g, ORDER + 1),
        &over_the_panel(w, ORDER + 1),
        ORDER + 1,
    )?;
    #[allow(clippy::cast_precision_loss)]
    let of_power = |k: usize| pt(2.0) / pt((k + 1) as f64);
    let value = (about.iter().enumerate().step_by(2))
        .fold(Interval::zero(), |sum, (k, q)| sum + *q * of_power(k));
    Some((value, over[ORDER] * of_power(ORDER), over[0].mag()))
}

/// `∫₀¹ G/w³` (module docs), `None` where [`PANELS`] panels do not settle it
/// or the answer is wider than [`LOST`].
pub(super) fn integral(g: &Sampled, w: &Sampled) -> Option<Interval> {
    let mut total = Interval::zero();
    let mut size = 0.0f64;
    let mut open = vec![(0.5f64, 0.5f64)];
    let mut read = 0;
    while let Some((c, r)) = open.pop() {
        if read == PANELS {
            return None;
        }
        read += 1;
        match panel(&g.about(c, r), &w.about(c, r)) {
            Some((value, remainder, most)) if remainder.width() <= SETTLED * most => {
                total = total + pt(r) * (value + remainder);
                size += r * most;
            }
            // `c` and `r` are dyadic, a few bits long: every step is exact.
            _ => open.extend([(c + 0.5 * r, 0.5 * r), (c - 0.5 * r, 0.5 * r)]),
        }
    }
    (total.width() <= LOST * size).then_some(total)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;

    /// `∫₀¹ (g₀ + g₁·ξ)/(1 + a·ξ)³ dξ`, by hand.
    fn exact([g0, g1]: [f64; 2], a: f64) -> f64 {
        let b = 1.0 + a;
        g0 * (1.0 + 0.5 * a) / (b * b) + g1 * 0.5 / (b * b)
    }

    fn line(at0: f64, slope: f64) -> Sampled {
        Sampled::through(vec![pt(at0), pt(at0 + slope)])
    }

    fn misses(x: Interval, value: f64) -> f64 {
        (x.lo() - value).max(value - x.hi())
    }

    /// **A panel's remainder is what makes its answer hold**: over the whole
    /// of `[0, 1]` in one panel, on lines over the cubes of lines whose two
    /// ends are up to four to one apart, the closed form lies in the terms'
    /// sum with the remainder and outside the sum alone. Red without the
    /// remainder, with one read at the panel's middle, and with one a tenth
    /// of the size.
    #[test]
    fn a_panels_remainder_holds_the_closed_form() {
        for (g, a) in [([1.0, 0.0], 3.0), ([0.3, 1.0], -0.7), ([-1.0, 2.5], 2.0)] {
            let whole = |p: &Sampled| p.about(0.5, 0.5);
            let (value, remainder, _) =
                panel(&whole(&line(g[0], g[1])), &whole(&line(1.0, a))).expect("one panel");
            let want = 2.0 * exact(g, a);
            assert!(
                misses(value + remainder, want) <= 1e-15,
                "{g:?} over 1 + {a}·x"
            );
            assert!(
                misses(value, want) > 1e-11,
                "{g:?} over 1 + {a}·x: the remainder is needed here"
            );
        }
    }

    /// **The integral holds the closed form to its rounding**, from equal
    /// weights to ends twenty-six to one apart, and a constant weight reads a
    /// polynomial's own integral.
    #[test]
    fn an_integral_holds_the_closed_form_to_its_rounding() {
        for a in [0.0, 1e-9, 0.4, -0.29, 5.0, -0.9, 25.0] {
            for g in [[1.0, 0.0], [0.2, 0.9], [-1.0, 3.0]] {
                let got = integral(&line(g[0], g[1]), &line(1.0, a)).expect("settles");
                let want = exact(g, a);
                // The closed form's own size, its terms not cancelled.
                let size = exact(g.map(f64::abs), a);
                let at = format!("{g:?} over 1 + {a}·x: {got:?}, {want}");
                assert!(misses(got, want) <= 1e-15 * size, "{at}");
                assert!(got.width() <= 1e-11 * size, "{at}");
            }
        }
        // `x⁷` by its eight values, over a constant weight 2.
        let nodes: Vec<Interval> = (0..=7u32)
            .map(|j| (pt(f64::from(j)) / pt(7.0)).powi(7))
            .collect();
        let got = integral(&Sampled::through(nodes), &Sampled::through(vec![pt(2.0)])).unwrap();
        assert!(
            misses(got, 1.0 / 64.0) <= 0.0 && got.width() < 1e-13,
            "{got:?}"
        );
    }

    /// **What does not settle has no answer**: a weight that reaches zero, or
    /// passes it, inside the span; one whose ends lie past the count of
    /// panels; and values that certify nothing.
    #[test]
    fn a_weight_that_reaches_zero_has_no_answer() {
        let one = || line(1.0, 0.0);
        for (what, w) in [
            ("zero at the end", line(1.0, -1.0)),
            ("through zero", line(1.0, -2.0)),
            ("negative", line(-1.0, 0.0)),
            ("1e-15 at the end", line(1.0, -1.0 + 1e-15)),
            (
                "refused",
                Sampled::through(vec![pt(1.0), Interval::refused()]),
            ),
        ] {
            assert!(integral(&one(), &w).is_none(), "{what}");
        }
        assert!(integral(&Sampled::through(vec![Interval::refused()]), &one()).is_none());
    }

    /// Reviewer's row: **every centre's coefficients lie in the enclosure over
    /// all centres**, on polynomials of degree 2 to 13. Red where a term above
    /// the first is dropped or its binomial is not read.
    #[test]
    fn the_panels_coefficients_hold_every_centres() {
        for d in 2..=13u32 {
            // `P(j/d) = (−1)^j·(1 + j)`, held as its values.
            let p = Sampled::through(
                (0..=d).map(|j| pt(f64::from(1 + j) * if j % 2 == 0 { 1.0 } else { -1.0 })).collect(),
            );
            let over = over_the_panel(&p.about(0.5, 0.25), 17);
            for eta in [-1.0, -0.5, 0.5, 1.0] {
                for (k, (o, q)) in over.iter().zip(p.about(0.5 + 0.25 * eta, 0.25)).enumerate() {
                    assert!(o.lo() <= q.hi() && q.lo() <= o.hi(), "degree {d}, η {eta}, term {k}");
                }
            }
        }
    }

    /// Reviewer's row: the closed form over a weight that is no line,
    /// `∫₀¹ dξ/(1 + a²ξ²)³ = 1/(4(1+a²)²) + 3/(8(1+a²)) + 3·atan(a)/(8a)`, in
    /// one panel, and the terms' sum alone misses it.
    #[test]
    fn a_panels_remainder_holds_a_round_weights_closed_form() {
        for a in [0.5f64, 1.0, 1.5] {
            let b = 1.0 + a * a;
            let want = 2.0 * (0.25 / (b * b) + 0.375 / b + 0.375 * a.atan() / a);
            let w = Sampled::through(vec![pt(1.0), pt(1.0 + 0.25 * a * a), pt(b)]);
            let one = Sampled::through(vec![pt(1.0)]);
            let (value, rest, _) = panel(&one.about(0.5, 0.5), &w.about(0.5, 0.5)).unwrap();
            assert!(misses(value + rest, want) <= 1e-14, "{a}");
        }
    }
}
