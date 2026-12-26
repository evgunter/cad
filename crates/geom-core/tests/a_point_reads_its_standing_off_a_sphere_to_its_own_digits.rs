//! **A point reads its standing off a sphere to its own digits**
//! ([`Real::sphere_offset`]): `|at − o| − r` from the exact expansion of
//! `|at − o|² − r²` wherever every nonzero input is within `2^±100`, so a
//! centre a radius away leaves no rounding of the radius in it. The
//! references are exact: every `f64` is an integer times `2^-1074`, so
//! the squares compare as integers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Real, Sym, plain_sphere_offset};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};

/// One question: `at`, `o`, `r`.
type Question = ([f64; 3], [f64; 3], f64);

/// `x` as the integer `X` with `x = X · 2^-1074`.
fn big(x: f64) -> BigInt {
    let bits = x.abs().to_bits();
    let exp = i32::try_from(bits >> 52).unwrap();
    let frac = bits & ((1 << 52) - 1);
    let (m, e) = if exp == 0 {
        (frac, 0)
    } else {
        (frac | (1 << 52), exp - 1)
    };
    let n = BigInt::from(m) << usize::try_from(e).unwrap();
    if x < 0.0 { -n } else { n }
}

/// Whether `lo ≤ |at − o| − r ≤ hi`, exactly.
fn holds((at, o, r): Question, lo: f64, hi: f64) -> bool {
    let square = |x: &BigInt| x * x;
    let rho2 = (0..3).fold(BigInt::zero(), |s, i| s + square(&(big(at[i]) - big(o[i]))));
    let (l, h) = (big(lo) + big(r), big(hi) + big(r));
    (!l.is_positive() || square(&l) <= rho2) && !h.is_negative() && rho2 <= square(&h)
}

/// Points on spheres of 50 m, 12.5 km and 200 km to their rounding, one a
/// micrometre inside a sphere far from the world origin, and one exactly
/// on its sphere.
fn questions() -> Vec<Question> {
    let d = [0.48, 0.6, 0.64];
    let on = |o: [f64; 3], r: f64| core::array::from_fn(|i| o[i] + d[i] * r);
    let far = [600.3, -1.2e5, 7.7];
    vec![
        (on([0.1, 0.2, 0.3], 50.0), [0.1, 0.2, 0.3], 50.0),
        (on(far, 12.5e3), far, 12.5e3),
        (on(far, 2e5), far, 2e5),
        (on(far, 2e5 - 1e-6), far, 2e5),
        ([3.0, 4.0, 1.0], [0.0, 0.0, 1.0], 5.0),
    ]
}

fn call<T: Real>((at, o, r): Question, lift: impl Fn(f64) -> T) -> T {
    T::sphere_offset(at.map(&lift), o.map(&lift), lift(r))
}

/// **At `f64` the standing reads to its own digits**, within eight ulps
/// of itself, and an enclosure at stated points holds it within sixteen;
/// widened by `1e-12` of each input it reads the plain enclosure, which
/// holds the stated standing too. The plain formula misses the 200 km
/// point's by more than a tenth of itself.
#[test]
fn a_standing_reads_to_its_own_digits() {
    for q in questions() {
        let got = call::<f64>(q, |x| x);
        let pad = 8.0 * f64::EPSILON * got.abs();
        assert!(holds(q, got - pad, got + pad), "{q:?}: {got:e}");
        let stated = call::<Interval>(q, Interval::from_f64);
        assert!(holds(q, stated.lo(), stated.hi()), "{q:?}: {stated:?}");
        assert!(
            stated.hi() - stated.lo() <= 16.0 * f64::EPSILON * got.abs(),
            "{q:?}: the stated standing reads {:e} wide",
            stated.hi() - stated.lo()
        );
        let widened = call::<Interval>(q, |x| {
            let pad = 1e-12 * (1.0 + x.abs());
            Interval::from_bounds(x - pad, x + pad)
        });
        assert!(holds(q, widened.lo(), widened.hi()), "{q:?}: {widened:?}");
    }
    let (at, o, r) = questions()[2];
    let (got, plain) = (f64::sphere_offset(at, o, r), plain_sphere_offset(at, o, r));
    assert!(
        (plain - got).abs() > 0.1 * got.abs(),
        "the 200 km question must be one the plain formula misses: {plain:e} against {got:e}"
    );
}

/// **Past `2^±100` each scalar reads the plain formula**, bit for bit; a
/// dual reads `f64`'s value and the plain formula's derivative, and a
/// symbolic reading `f64`'s value.
#[test]
fn the_other_scalars_and_the_range_guard_agree() {
    let far = ([2.0, 3.0, -1.0], [2f64.powi(101), 0.0, 0.0], 6.0);
    let (at, o, r) = far;
    assert_eq!(
        call::<f64>(far, |x| x).to_bits(),
        plain_sphere_offset(at, o, r).to_bits()
    );
    let i = Interval::from_f64;
    let (got, plain) = (
        call::<Interval>(far, i),
        plain_sphere_offset(at.map(i), o.map(i), i(r)),
    );
    assert_eq!((got.lo(), got.hi()), (plain.lo(), plain.hi()));
    for q in questions() {
        let want = call::<f64>(q, |x| x);
        let (at, o, r) = q;
        let c = Dual::<f64>::constant;
        let mut at_d = at.map(c);
        at_d[0] = Dual::variable(at[0]);
        let got = Dual::<f64>::sphere_offset(at_d, o.map(c), c(r));
        let plain = plain_sphere_offset(at_d, o.map(c), c(r));
        assert_eq!(got.value.to_bits(), want.to_bits(), "{q:?}: dual value");
        assert_eq!(got.deriv.to_bits(), plain.deriv.to_bits(), "{q:?}: slope");
        let sym = call::<Sym<f64>>(q, Sym::from_f64);
        assert_eq!(sym.value().to_bits(), want.to_bits(), "{q:?}: symbolic");
    }
}

/// **A box about the centre has a standing**: the centre stands a radius
/// inside, whatever the signs in its box. A fillet's corner patch puts the
/// lever of its anchor there, since the least corner of an octant's box is
/// its sphere's centre. Red if a component's square is read as a product of
/// two of its box, whose sum's root has a negative end.
#[test]
fn a_box_about_the_centre_stands_a_radius_inside() {
    let (centre, r, pad) = ([0.7, 0.7, 1.7], 0.3, 1e-15);
    let about = |v: [f64; 3]| v.map(|x| Interval::from_bounds(x - pad, x + pad));
    let got = Interval::sphere_offset(about(centre), about(centre), Interval::from_f64(r));
    assert!(got.is_certified(), "the centre's standing: {got:?}");
    assert!(
        got.lo() <= -r && got.hi() >= -r && got.hi() <= -r + 16.0 * pad,
        "the centre's standing: {got:?}"
    );
}
