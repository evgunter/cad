//! **Exact dyadics for the rows** (`geom_core::exact::Dyadic`), and the
//! sine and cosine of an `f64` to `2^-380` in fixed point, so a row can
//! read the exact point a conic's stored numbers state at a parameter.

#![allow(clippy::unwrap_used)]

use num_bigint::BigInt;

/// The fixed point the exact sine and cosine are summed in.
const FRAC: usize = 400;

pub(crate) use geom_core::exact::Dyadic as Dy;

/// The exact value of a row's finite `x`.
pub(crate) fn of(x: f64) -> Dy {
    Dy::of(x).unwrap()
}

/// `(sin x, cos x)` to within `2^-380`, `|x| ≤ 8`.
pub(crate) fn sin_cos(x: f64) -> (Dy, Dy) {
    assert!(x.abs() <= 8.0);
    let xd = of(x);
    let (xm, xe) = xd.parts();
    // `x` in fixed point at `2^-FRAC`, exactly (its bits sit above
    // `2^-FRAC` for every `|x| ≥ 2^-347`; a smaller one is held at zero).
    let shift = i64::try_from(FRAC).unwrap() + xe;
    let fx: BigInt = match usize::try_from(shift) {
        Ok(up) => xm << up,
        Err(_) => BigInt::from(0),
    };
    let mut term: BigInt = BigInt::from(1) << FRAC;
    let (mut sin, mut cos) = (BigInt::from(0), BigInt::from(0));
    for n in 0..160_u32 {
        match n % 4 {
            0 => cos += &term,
            1 => sin += &term,
            2 => cos -= &term,
            _ => sin -= &term,
        }
        term = (&term * &fx) >> FRAC;
        term /= BigInt::from(n + 1);
    }
    let fixed = |m: BigInt| Dy::from_parts(m, -i64::try_from(FRAC).unwrap());
    (fixed(sin), fixed(cos))
}
