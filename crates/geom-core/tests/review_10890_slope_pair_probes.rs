//! **Review probes for PR 10890 (a cone stores its slope)**: what
//! [`Real::slope_sin_cos`] reads past the slopes the unit's own rows try.
//! Two rows are red at the reviewed head (`fa3cb5ad84`), and say so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds;
use geom_core::{Dual, Interval, Real};

/// **A dual's derivative of the pair is the angle's, on a flat cone as on
/// a steep one**: `d sin α/dk = cos³α` and `d cos α/dk = −sin α·cos²α`,
/// to `1e-12` of themselves.
///
/// RED at the reviewed head from `k = 1e4`: the derivative is the plain
/// formulas' chain rule, whose sine differences `√(1 + k²)` against
/// `k²/√(1 + k²)`, so it is about `k²·u` off (`2e-9` of itself at `1e4`,
/// `8e-6` at `1e6`, and exactly zero from `1e8`).
#[test]
fn a_duals_pair_has_the_angles_derivative_on_a_flat_cone() {
    let mut wrong = Vec::new();
    for k in [1e-9, 0.2, 7.5, 1e2, 1e4, 1e6, 1e8, 1e12, 1e15] {
        let (s, c) = k.slope_sin_cos();
        let (ds, dc) = Dual::<f64>::new(k, 1.0).slope_sin_cos();
        assert_eq!((ds.value, dc.value), (s, c), "{k:e}");
        for (name, got, want) in [("sin", ds.deriv, c * c * c), ("cos", dc.deriv, -s * c * c)] {
            if (got - want).abs() > 1e-12 * want.abs() {
                wrong.push(format!(
                    "k = {k:e}: d {name}/dk = {got:e}, the angle's is {want:e}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **An enclosed sine or cosine is no more than one, past the
/// double-double's range too.**
///
/// RED at the reviewed head: past `2^±500` the plain enclosure answers,
/// and its upper end is `1.0000000000000004` or `…07`.
#[test]
fn an_enclosed_pair_is_at_most_one_past_the_range() {
    let mut wrong = Vec::new();
    for k in [1e-200, 1e-152, 1e152, 6e153, 2f64.powi(511).next_down()] {
        let (sin, cos) = Interval::from_f64(k).slope_sin_cos();
        if sin.hi() > 1.0 || cos.hi() > 1.0 {
            wrong.push(format!(
                "k = {k:e}: sin ≤ {:e}, cos ≤ {:e}",
                sin.hi(),
                cos.hi()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
