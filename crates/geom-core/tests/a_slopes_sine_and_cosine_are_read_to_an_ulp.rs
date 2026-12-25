//! **A slope's sine and cosine are read to an ulp of themselves**
//! ([`Real::slope_sin_cos`]). `sin = k/√(1 + k²)` and
//! `cos = 1/√(1 + k²)` are read off a double-double, so at `f64` each is
//! beside the real number, and at `Interval` each is enclosed by the
//! `f64`s beside it at a point and by its values at the ends over a box. The
//! reference is exact: `s ≤ sin` where `s²·(1 + k²) ≤ k²`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cmp::Ordering;

use crate::a_point_reads_its_foot_on_an_axis_to_its_own_digits::big;
use geom_core::test_support::RawEnds;
use geom_core::{Dual, Interval, Real, Sym};
use num_bigint::BigInt;

/// How `(s, c)` stand to the sine and cosine at `k > 0`, exactly, every
/// number an integer in units of `2^-1074`.
fn against(k: f64, (s, c): (f64, f64)) -> (Ordering, Ordering) {
    let unit: BigInt = BigInt::from(1) << 1074;
    let (k, s, c) = (big(k), big(s), big(c));
    let square = &unit * &unit + &k * &k;
    let to = |x: &BigInt, over: &BigInt| (x * x * &square).cmp(&(over * over * &unit * &unit));
    (to(&s, &k), to(&c, &unit))
}

/// Slopes over the double-double's range, needle to nearly flat.
fn slopes() -> Vec<f64> {
    let mut rng = test_utils::fuzz::start("slope-sin-cos");
    (0..test_utils::fuzz::scaled(600))
        .map(|i| {
            let reach = if i % 2 == 0 { 3.0 } else { 499.0 };
            2f64.powf(rng.range(-reach, reach))
        })
        .chain([1.0, 0.75, 1e-9, 1e9, 2f64.powi(-500), 2f64.powi(500)])
        .collect()
}

/// **The `f64` pair is beside the exact one, and the enclosure at a point
/// holds it between the `f64`s beside that one.** Mutants: the
/// double-double's tail dropped from the enclosure, or the pair read by
/// the plain formulas.
#[test]
fn a_stated_slope_reads_its_pair_to_an_ulp() {
    for k in slopes() {
        let (s, c) = k.slope_sin_cos();
        let (below, above) = ((s.next_down(), c.next_down()), (s.next_up(), c.next_up()));
        assert_eq!(against(k, below), (Ordering::Less, Ordering::Less), "{k:e}");
        assert_eq!(
            against(k, above),
            (Ordering::Greater, Ordering::Greater),
            "{k:e}"
        );
        let (sin, cos) = Interval::from_f64(k).slope_sin_cos();
        let (low, high) = (
            against(k, (sin.lo(), cos.lo())),
            against(k, (sin.hi(), cos.hi())),
        );
        assert!(low.0.is_le() && low.1.is_le(), "{k:e}: {sin:?} {cos:?}");
        assert!(high.0.is_ge() && high.1.is_ge(), "{k:e}: {sin:?} {cos:?}");
        for (x, read) in [(sin, s), (cos, c)] {
            assert!(
                read.next_down() <= x.lo()
                    && x.lo() <= read
                    && read <= x.hi()
                    && x.hi() <= read.next_up(),
                "{k:e}: {x:?} about {read:e}"
            );
        }
        assert!(sin.is_certified() && cos.is_certified(), "{k:e}");
    }
}

/// **A box's pair is read at its ends, and at zero where it holds it**,
/// so the box spends nothing the slope does not. Mutants: the ends of the
/// cosine taken in the sine's order; a box about zero whose cosine stops
/// short of one.
#[test]
fn a_box_of_slopes_reads_its_pair_at_its_ends() {
    let at = |k: f64| Interval::from_f64(k).slope_sin_cos();
    for (lo, hi) in [(0.5, 2.0), (1e-9, 1e9), (0.25, 0.25f64.next_up())] {
        let (sin, cos) = Interval::from_bounds(lo, hi).slope_sin_cos();
        assert_eq!((sin.lo(), sin.hi()), (at(lo).0.lo(), at(hi).0.hi()));
        assert_eq!((cos.lo(), cos.hi()), (at(hi).1.lo(), at(lo).1.hi()));
        let (s, c) = Interval::from_bounds(-hi, -lo).slope_sin_cos();
        assert_eq!((s.lo(), s.hi()), (-sin.hi(), -sin.lo()), "an odd sine");
        assert_eq!((c.lo(), c.hi()), (cos.lo(), cos.hi()), "an even cosine");
    }
    let (sin, cos) = Interval::from_bounds(-0.5, 2.0).slope_sin_cos();
    assert_eq!((sin.lo(), sin.hi()), (at(-0.5).0.lo(), at(2.0).0.hi()));
    assert_eq!((cos.lo(), cos.hi()), (at(2.0).1.lo(), 1.0));
}

/// **Past the double-double's range the pair is still within an ulp**, at
/// every number, and no enclosed sine or cosine is past one: a box that
/// runs out of the range reads its ends as any other. A slope that is no
/// number has no pair. Mutants: the plain formulas there, whose square
/// overflows from `2^512` and whose enclosure passes one.
#[test]
fn a_slope_past_the_range_reads_its_pair_to_an_ulp() {
    let far = [
        f64::from_bits(1),
        1e-200,
        1e-152,
        1e152,
        2f64.powi(511),
        2f64.powi(1000),
    ];
    for k in far {
        let (s, c) = k.slope_sin_cos();
        let (sin, cos) = Interval::from_f64(k).slope_sin_cos();
        let low = against(k, (sin.lo(), cos.lo()));
        let high = against(k, (sin.hi(), cos.hi()));
        assert!(low.0.is_le() && low.1.is_le(), "{k:e}: {sin:?} {cos:?}");
        assert!(high.0.is_ge() && high.1.is_ge(), "{k:e}: {sin:?} {cos:?}");
        for (x, read) in [(sin, s), (cos, c)] {
            assert!(x.hi() <= 1.0, "{k:e}: {x:?}");
            assert!(
                read.next_down() <= x.lo() && x.lo() <= read && read <= x.hi(),
                "{k:e}: {x:?} about {read:e}"
            );
        }
    }
    let (sin, cos) = Interval::from_bounds(0.5, f64::MAX).slope_sin_cos();
    let half = Interval::from_f64(0.5).slope_sin_cos();
    assert_eq!((sin.lo(), sin.hi()), (half.0.lo(), 1.0));
    assert_eq!(cos.hi(), half.1.hi());
    assert!(cos.lo() > 0.0 && cos.lo() < 1e-300, "{cos:?}");
    assert!(f64::NAN.slope_sin_cos().0.is_nan());
    let (sin, cos) = Interval::from_f64(f64::NAN).slope_sin_cos();
    assert!(sin.is_poison() && cos.is_poison());
}

/// **The other scalars carry the pair**: a dual's value is `f64`'s and its
/// derivative the angle's, `cos³` and `−sin·cos²`, to `1e-15` of itself
/// from a needle to a flat cone; a recorded value is `f64`'s. Mutant: the
/// plain formulas' chain rule, whose sine is `k²·u` off and zero from
/// `1e8`.
#[test]
fn the_other_scalars_carry_the_pair() {
    for k in [1e-9, 0.2, 1.0, 7.5, 1e2, 1e4, 1e6, 1e8, 1e12, 1e15] {
        let (s, c) = k.slope_sin_cos();
        let (ds, dc) = Dual::<f64>::new(k, 1.0).slope_sin_cos();
        assert_eq!((ds.value, dc.value), (s, c), "{k:e}");
        for (got, want) in [(ds.deriv, c * c * c), (dc.deriv, -s * c * c)] {
            assert!(
                (got - want).abs() <= 1e-15 * want.abs(),
                "{k:e}: {got:e} against {want:e}"
            );
        }
        let (rs, rc) = Sym::<f64>::from_f64(k).slope_sin_cos();
        assert_eq!((rs.value(), rc.value()), (s, c), "{k:e}");
    }
}
