//! **Transcendental-free trig enclosures** (the rotational lane's module
//! docs, [`super::quad::rotational_cut_face_rounds`]):
//! `(cos, sin)` brackets advanced by exact rotation, each rotation's
//! own trig a quarter-turn count and an alternating series on what is
//! left — the cylinder lane's and the spiric lane's harmonic channels
//! read them.

use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_lo};

use crate::props::bracket::{exact_point, mid, pt, tau_bracket};

/// A cosine or sine's enclosure cut to `[−1, 1]`, where the truth lies.
fn on_circle(x: Interval) -> Interval {
    x.clamped_to(-1.0, 1.0)
}

/// Terms of the series [`series`] sums before enclosing its tail: at
/// `|r| ≤ π/4` the first dropped one, `r²⁰/20!`, is below `4e-21`.
// work-bound: unspendable — every term is summed, and the width of the tail turns on how many
const SERIES_TERMS: u32 = 10;

/// `(cos r, sin r)` over the enclosure `r`, which must lie within
/// `r² ≤ 21·22` (its one caller, [`trig_at`], hands it `|r| < 6`): each
/// function's Taylor series to [`SERIES_TERMS`] terms, plus the next
/// term times `[0, 1]`. There the terms it drops alternate and shrink,
/// so what it drops lies between zero and the first of them, pointwise
/// and so over `r`. Each sum is read in Horner form, `1 − x·(1 − x′·(…))`
/// from the tail out, so every inner step's rounding is scaled down by
/// the factors outside it and only the outermost pays an ulp of `1`: the
/// enclosure is a few ulps wide plus `r`'s own width, where summing the
/// terms one by one would pay an ulp of `1` at each of them.
fn series(r: Interval) -> (Interval, Interval) {
    let r2 = r.sqr();
    let (mut c, mut s) = (
        Interval::from_bounds(0.0, 1.0),
        Interval::from_bounds(0.0, 1.0),
    );
    for n in (0..SERIES_TERMS).rev() {
        let k = f64::from(2 * n + 1);
        c = pt(1.0) - r2 / pt(k * (k + 1.0)) * c;
        s = pt(1.0) - r2 / pt((k + 1.0) * (k + 2.0)) * s;
    }
    (on_circle(c), on_circle(r * s))
}

/// One rotation: `(c, s)` advanced by a step whose `(cos, sin)`
/// enclosures are given. Intersecting with [−1, 1] after every
/// compose keeps the propagated brackets from drifting past the
/// circle (sound: the true values lie in both).
pub(in crate::props) fn rotate(
    c: Interval,
    s: Interval,
    ch: Interval,
    sh: Interval,
) -> (Interval, Interval) {
    (on_circle(c * ch - s * sh), on_circle(s * ch + c * sh))
}

/// The limit a trim edge is integrated from or to, off the bracket `t`
/// of its parameter: the bracket's midpoint. The cylinder lane's
/// `TrimEdgeQ::limits` and [`trig_at_limit`] both read it here, so the
/// trig a caller hands the lane is at the limit the lane integrates
/// from.
pub(super) fn limit(t: Interval) -> f64 {
    mid(t)
}

/// `(cos a, sin a)` at the limit `a` a trim edge's bracket `t` is
/// integrated from or to ([`limit`], as [`TrimEdgeQ::limits`](super::quad::TrimEdgeQ::limits) takes it),
/// by `trig_at` from the exact `(1, 0)` at `a = 0`: transcendental-free,
/// and under `6e-15` wide over a period each way. Refused for a refused
/// bracket.
#[must_use]
pub fn trig_at_limit(t: Interval) -> (Interval, Interval) {
    trig_at((Interval::one(), Interval::zero()), pt(limit(t)))
}

/// `2⁵³` rad: within it the remainder's enclosure stays under `6` wide,
/// well inside the `r² ≤ 21·22` [`series`] holds over; past it an
/// offset is read as the whole circle.
const OFFSET_REACH: f64 = 9_007_199_254_740_992.0;

/// `(cos, sin)` at the offsets that `off` holds from a base enclosure:
/// an `f64`, or the enclosed difference of two. `off` is
/// `k` quarter turns and a remainder `r = off − k·π/2`, `|r| ≲ π/4`,
/// enclosed with `π/2` read from [`tau_bracket`]; the quarter turns
/// are exact (a swap and signs) and [`series`] encloses `r`'s. The
/// width is a few ulps of 1 plus `r`'s: `off`'s own, `|k|` times `π/2`'s
/// bracket and the outward pads of `k·π/2` and of the difference, about
/// `ulp(off)` each. So it grows about linearly in `|off|`, up to
/// [`OFFSET_REACH`]. The composed rotation is applied to the base
/// exactly once.
pub(in crate::props) fn trig_at(base: (Interval, Interval), off: Interval) -> (Interval, Interval) {
    if exact_point(off) == Some(0.0) {
        return base;
    }
    let middle = mid(off);
    if !middle.is_finite() {
        return (Interval::refused(), Interval::refused());
    }
    if off.mag() > OFFSET_REACH {
        let circle = Interval::from_bounds(-1.0, 1.0);
        return rotate(base.0, base.1, circle, circle);
    }
    let k = (middle / core::f64::consts::FRAC_PI_2).round();
    let (c, s) = series(off - pt(k) * (tau_bracket() / pt(4.0)));
    // `k` is a whole number under `2⁵³` in magnitude, so exact as an `i64`.
    #[allow(clippy::cast_possible_truncation)]
    let (c, s) = match (k as i64).rem_euclid(4) {
        0 => (c, s),
        1 => (-s, c),
        2 => (-c, -s),
        _ => (s, -c),
    };
    rotate(base.0, base.1, c, s)
}

/// `(cos, sin)` RANGE enclosures over offsets `[off, off + d]` from a
/// base enclosure, `d ≥ 0`: rotate to `off`, then widen by the
/// interval rotation `cos ∈ [1 − d²/2, 1]`, `sin ∈ [0, d]` (sound for
/// d ≤ π; larger spans fall back to the whole circle).
pub(super) fn trig_over(base: (Interval, Interval), off: f64, d: f64) -> (Interval, Interval) {
    if d.is_nan() || d < 0.0 || !off.is_finite() {
        return (Interval::refused(), Interval::refused());
    }
    if d > 3.0 {
        let full = Interval::from_bounds(-1.0, 1.0);
        return (full, full);
    }
    let at = trig_at(base, pt(off));
    // The `.max`/`.min` below are NOT the refusal-swallowing shape
    // `Interval::clamped_to` exists for: `d` is a finite nonnegative
    // f64 by the guard above, so this certification arithmetic cannot produce
    // a refusal and there is no NaN for `f64::max` to absorb. `base` is the
    // operand that can be refused, and it reaches only `trig_at`/`rotate`,
    // which clamp through `clamped_to`.
    let ch = {
        let lo = certified_lo(pt(1.0) - pt(d).sqr() / pt(2.0)).max(-1.0);
        Interval::from_bounds(lo, 1.0)
    };
    let sh = Interval::from_bounds(0.0, d.min(1.0));
    rotate(at.0, at.1, ch, sh)
}

/// `cos δ` over `|δ| ≤ h`: `[1 − h²/2, 1]`, the whole circle past
/// `h = 1.5`. The `.max` is not the refusal-swallowing shape
/// `Interval::clamped_to` exists for: `h` is a finite f64 by every
/// caller's guard and the operands are `pt` of it with an exact
/// nonzero divisor, so no refusal can arise.
pub(in crate::props) fn spread_cos(h: f64) -> Interval {
    if h <= 1.5 {
        Interval::from_bounds(certified_lo(pt(1.0) - pt(h).sqr() / pt(2.0)).max(-1.0), 1.0)
    } else {
        Interval::from_bounds(-1.0, 1.0)
    }
}

/// `sin δ` over `|δ| ≤ h`: `[−h, h]`, clipped to the unit interval.
pub(in crate::props) fn spread_sin(h: f64) -> Interval {
    let b = h.min(1.0);
    Interval::from_bounds(-b, b)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::props::bracket::mid;

    use geom_core::test_support::RawEnds as _;

    /// Whether the enclosure `enc` can hold what the certified `truth`
    /// holds: the two meet. It flags only an enclosure that misses the
    /// truth by more than the backend's own width, about an ulp.
    fn meets(enc: Interval, truth: Interval) -> bool {
        enc.lo() <= truth.hi() && truth.lo() <= enc.hi()
    }

    /// The truth `(cos, sin)` at `x`, the interval backend's certified
    /// enclosures.
    fn truth(x: f64) -> (Interval, Interval) {
        let (s, c) = geom_core::Real::sin_cos(pt(x));
        (c, s)
    }

    /// Trig propagation soundness: over a dense grid of bases and
    /// offsets, every one a multiple of `2⁻⁵` so that their sums are
    /// exact, the propagated brackets meet the certified `(cos, sin)` at
    /// the sum, and stay under `1e-14` wide; the range form meets the
    /// certified trig along a fan over its span.
    #[test]
    fn trig_propagation_contains_truth_and_stays_tight() {
        for i in 0..40 {
            let t0 = -6.0 + 0.3125 * f64::from(i);
            let base = truth(t0);
            for j in 0..30 {
                let off = -6.0 + 0.40625 * f64::from(j);
                let (c, s) = trig_at(base, pt(off));
                let (tc, ts) = truth(t0 + off);
                assert!(
                    meets(c, tc) && meets(s, ts),
                    "trig_at unsound at t0={t0}, off={off}: cos {tc:?} vs {c:?}, sin {ts:?} vs {s:?}"
                );
                assert!(
                    c.width() < 1e-14 && s.width() < 1e-14,
                    "trig_at at t0={t0}, off={off} is {:e} wide",
                    c.width().max(s.width())
                );
                let d = 0.75;
                let (cr, sr) = trig_over(base, off, d);
                for k in 0..=8 {
                    let t = t0 + off + d * f64::from(k) / 8.0;
                    let (tc, ts) = truth(t);
                    assert!(meets(cr, tc), "trig_over cos unsound at {t}");
                    assert!(meets(sr, ts), "trig_over sin unsound at {t}");
                }
            }
        }
    }

    /// **The trig at a trim edge's limit**, [`trig_at_limit`]: over a
    /// period each way, on a grid of `τ/64` steps and at every odd
    /// multiple of `π/4` and either side of it (where the remainder after
    /// whole quarter turns is widest, `±π/4`), it meets the certified
    /// `(cos, sin)` of the bracket's midpoint and is within the `6e-15`
    /// its docs state.
    #[test]
    fn the_trig_at_a_limit_holds_its_value_at_the_width_its_docs_state() {
        let quarter = core::f64::consts::FRAC_PI_4;
        let mut widest = 0.0_f64;
        for i in -64..=64 {
            let a = core::f64::consts::TAU * f64::from(i) / 64.0;
            let t = Interval::from_bounds(a - 1e-9, a + 1e-9);
            let (c, s) = trig_at_limit(t);
            let m = mid(t);
            let (tc, ts) = truth(m);
            assert!(
                meets(c, tc) && meets(s, ts),
                "trig_at_limit misses the trig at {m}: {c:?}, {s:?}"
            );
            widest = widest.max(c.width().max(s.width()));
        }
        for j in -4..4 {
            for nudge in [-1e-9, 0.0, 1e-9] {
                let a = quarter * f64::from(2 * j + 1) + nudge;
                let (c, s) = trig_at_limit(pt(a));
                let (tc, ts) = truth(a);
                assert!(
                    meets(c, tc) && meets(s, ts),
                    "trig_at_limit misses the trig at the quadrant edge {a}: {c:?}, {s:?}"
                );
                widest = widest.max(c.width().max(s.width()));
            }
        }
        assert!(
            widest < 6e-15,
            "trig_at_limit reads {widest:e} wide over a period"
        );
    }

    /// **Within an eighth turn of zero the trig is a few ulps wide**
    /// (under `3·ulp(1)`): no quarter turn is taken off, so the remainder
    /// is the offset itself, exact, and the series pays little more than
    /// its outermost rounding.
    /// A seam ellipse a hair off its wall's tangent plane reads its
    /// height as `1/ψ` times this width (`5·10⁶` at `ψ = 2·10⁻⁷`), so an
    /// ulp per term summed (19 ulps) is a junction gap past `ε = 1e-9`.
    #[test]
    fn a_small_offsets_trig_is_a_few_ulps_wide() {
        let one = (Interval::one(), Interval::zero());
        let quarter = core::f64::consts::FRAC_PI_4;
        for off in [
            1e-12,
            -1.079_669_141_683_647_6e-3,
            1.852_419_434_655_649e-4,
            0.05,
            -0.3,
            0.7,
            quarter.next_down(),
        ] {
            let (c, s) = trig_at(one, pt(off));
            let (tc, ts) = truth(off);
            assert!(
                meets(c, tc) && meets(s, ts),
                "trig_at misses the trig at {off}: {c:?}, {s:?}"
            );
            assert!(
                c.width() <= 3.0 * f64::EPSILON && s.width() <= 3.0 * f64::EPSILON,
                "trig_at at {off} is cos {:e}, sin {:e} wide",
                c.width(),
                s.width()
            );
        }
    }

    /// **Far offsets**: many quarter turns out, to [`OFFSET_REACH`], the
    /// enclosure still meets the certified trig, and its width grows
    /// about as `|off|·ulp(1)` (under `16·ulp(off)` here); past the reach
    /// it is the whole circle, and a non-finite offset refuses.
    #[test]
    fn far_offsets_meet_the_trig_and_past_the_reach_read_the_whole_circle() {
        let one = (Interval::one(), Interval::zero());
        for off in [1e3, -1e3 - 0.5, 1e6 + 0.25, 1e9, -1e12, 1e15, OFFSET_REACH] {
            let (c, s) = trig_at(one, pt(off));
            let (tc, ts) = truth(off);
            assert!(
                meets(c, tc) && meets(s, ts),
                "trig_at misses the trig at {off}: {c:?}, {s:?}"
            );
            let bound = 16.0 * (off.abs().next_up() - off.abs()).max(f64::EPSILON);
            assert!(
                c.width() < bound && s.width() < bound,
                "trig_at at {off} is {:e} wide, over {bound:e}",
                c.width().max(s.width())
            );
        }
        for off in [OFFSET_REACH.next_up() * 2.0, -1e300] {
            let (c, s) = trig_at(one, pt(off));
            assert!(
                c.lo() <= -1.0 && c.hi() >= 1.0 && s.lo() <= -1.0 && s.hi() >= 1.0,
                "past the reach {off} reads the whole circle: {c:?}, {s:?}"
            );
        }
        for off in [f64::NAN, f64::INFINITY] {
            assert!(
                !trig_at(one, pt(off)).0.is_certified(),
                "a non-finite offset {off} refuses"
            );
        }
    }
}
