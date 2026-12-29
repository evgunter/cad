//! **One power of two on every weight**, exactly.
//!
//! A rational curve or surface is invariant under multiplying all its
//! weights by one constant. A power of two multiplies an `f64` exactly
//! unless the product overflows or leaves bits below the subnormal
//! range, so a net rescaled by one, when every weight survives the
//! round trip, describes the same geometry bit for bit. What the
//! rescale buys is range: an enclosure that forms powers of the
//! weights underflows or overflows on a net whose weights all sit near
//! one end of the `f64` range, and refuses a sound description.

use crate::Bounds as _;
use crate::interval::Interval;

/// `w · 2^k`, applied as two halves so that a `k` past the exponent
/// range — a subnormal carried to one, say — still scales. Exact
/// wherever the result neither overflows nor falls below the normal
/// range.
pub fn pow2_scaled(w: f64, k: i32) -> f64 {
    w * crate::pow2(k / 2) * crate::pow2(k - k / 2)
}

/// The weights scaled by the one power of two `2^k` that carries the
/// largest into `[1, 2)`, with `k` — or `None` when there is nothing to
/// do (`k = 0`) or when the scaling would drop a bit of some weight
/// (a spread wider than the `f64` range carried down past the
/// subnormal floor). `None` therefore means "read the weights as
/// described". Every weight is expected positive and finite (the
/// curve and surface doors' own condition); a net with any other
/// weight is `None`.
pub fn unit_scale_exact(weights: &[f64]) -> Option<(i32, Vec<f64>)> {
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if weights.iter().any(|w| !(*w > 0.0) || !w.is_finite()) {
        return None;
    }
    // No weight, and so a zero largest, has no exponent.
    let top = weights.iter().copied().fold(0.0, f64::max);
    let k = -crate::exact::exponent(top)?;
    if k == 0 {
        return None;
    }
    let scaled: Vec<f64> = weights.iter().map(|&w| pow2_scaled(w, k)).collect();
    scaled
        .iter()
        .zip(weights)
        .all(|(&s, &w)| pow2_scaled(s, -k) == w)
        .then_some((k, scaled))
}

/// Weights held as enclosures, at unit scale where every end of every one
/// scales exactly ([`unit_scale_exact`] over the ends), and as they are
/// otherwise. Either way they are one curve's or surface's weights, for
/// every member: one power of two divides out of each.
#[must_use]
pub fn unit_scaled(weights: &[Interval]) -> Vec<Interval> {
    let ends: Option<Vec<[f64; 2]>> = weights
        .iter()
        .map(|w| w.ends().map(|e| [e.lo(), e.hi()]))
        .collect();
    let Some((_, scaled)) = ends.and_then(|e| unit_scale_exact(e.as_flattened())) else {
        return weights.to_vec();
    };
    scaled
        .as_chunks()
        .0
        .iter()
        .map(|&[lo, hi]| Interval::from_bounds(lo, hi))
        .collect()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{pow2_scaled, unit_scale_exact};

    /// Weights below one are carried up into `[1, 2)` by one power of
    /// two, whatever their spread: scaling up never drops a bit.
    #[test]
    fn a_net_below_one_is_carried_up_by_one_power_of_two() {
        let tiny = f64::from_bits(1);
        let ws = [tiny, 1.0e-300, tiny, 3.0e-301];
        let (k, scaled) = unit_scale_exact(&ws).expect("scaling up is exact");
        let top = scaled.iter().copied().fold(0.0, f64::max);
        assert!(
            (1.0..2.0).contains(&top),
            "the largest weight landed at {top:e}"
        );
        for (s, w) in scaled.iter().zip(ws) {
            assert_eq!(*s, pow2_scaled(w, k), "{w:e} was not scaled by 2^{k}");
            assert_eq!(
                pow2_scaled(*s, -k),
                w,
                "{w:e} did not survive the round trip"
            );
        }
    }

    /// A spread wider than the range cannot be carried down without
    /// dropping its smallest weight, so it is read as described; a net
    /// already in `[1, 2)` has nothing to do; and a net of weights all
    /// one power of two becomes all ones.
    #[test]
    fn the_rescale_is_taken_only_where_it_is_exact_and_does_something() {
        let tiny = f64::from_bits(1);
        assert_eq!(unit_scale_exact(&[tiny, 4.0, tiny]), None, "a lossy spread");
        assert_eq!(unit_scale_exact(&[tiny, 1.0e2]), None, "a lossy spread");
        assert_eq!(
            unit_scale_exact(&[1.0, 1.5, 0.7]),
            None,
            "already in [1, 2)"
        );
        assert_eq!(unit_scale_exact(&[0.0, 1.0]), None, "a zero weight");
        assert_eq!(
            unit_scale_exact(&[2.0, 2.0]),
            Some((-1, vec![1.0, 1.0])),
            "a uniform power of two"
        );
    }

    /// Weights held as enclosures scale by one power of two, both ends of
    /// each, and stay as they are where that would drop a bit of an end.
    #[test]
    fn enclosed_weights_scale_by_both_ends_or_not_at_all() {
        use crate::Bounds as _;
        let ends = |w: &[super::Interval]| -> Vec<(f64, f64)> {
            w.iter()
                .map(|w| w.ends().expect("certified").pair())
                .collect()
        };
        let at = |w: f64| super::Interval::from_bounds(w, w);
        let scaled = super::unit_scaled(&[0.25, 0.125].map(at));
        assert_eq!(ends(&scaled), [(1.0, 1.0), (0.5, 0.5)]);
        let wide = [at(0.25), super::Interval::from_bounds(0.1, 0.2)];
        assert_eq!(ends(&super::unit_scaled(&wide)), [(1.0, 1.0), (0.4, 0.8)]);
        let tiny = f64::from_bits(1);
        let lossy = [at(4.0), super::Interval::from_bounds(tiny, 1.0)];
        assert_eq!(ends(&super::unit_scaled(&lossy)), ends(&lossy));
    }
}
