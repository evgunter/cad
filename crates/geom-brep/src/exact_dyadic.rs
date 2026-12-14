//! **Exact dyadics for the rows**: `m·2^e` in big integers, and the
//! sine and cosine of an `f64` to `2^-380` in fixed point, so a row can
//! read the exact point a conic's stored numbers state at a parameter.

#![allow(clippy::unwrap_used)]

use num_bigint::BigInt;

/// The fixed point the exact sine and cosine are summed in.
const FRAC: usize = 400;

/// An exact dyadic `m·2^e`.
#[derive(Clone)]
pub(crate) struct Dy {
    pub(crate) m: BigInt,
    pub(crate) e: i64,
}

impl Dy {
    pub(crate) fn of(x: f64) -> Self {
        let bits = x.to_bits();
        let sign: i64 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp = i64::try_from((bits >> 52) & 0x7ff).unwrap();
        let frac = i64::try_from(bits & ((1 << 52) - 1)).unwrap();
        let (m, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1 << 52), exp - 1075)
        };
        Self {
            m: BigInt::from(sign * m),
            e,
        }
    }

    pub(crate) fn zero() -> Self {
        Self {
            m: BigInt::from(0),
            e: 0,
        }
    }

    pub(crate) fn add(&self, o: &Self) -> Self {
        let e = self.e.min(o.e);
        let at = |d: &Self| &d.m << usize::try_from(d.e - e).unwrap();
        Self {
            m: at(self) + at(o),
            e,
        }
    }

    pub(crate) fn sub(&self, o: &Self) -> Self {
        self.add(&Self { m: -&o.m, e: o.e })
    }

    pub(crate) fn mul(&self, o: &Self) -> Self {
        Self {
            m: &self.m * &o.m,
            e: self.e + o.e,
        }
    }

    /// This dyadic's nearest `f64` within a few ulps, its top 64 bits
    /// read.
    pub(crate) fn to_f64(&self) -> f64 {
        let bits = i64::try_from(self.m.bits()).unwrap();
        let shift = (bits - 64).max(0);
        let (sign, digits) = (&self.m >> usize::try_from(shift).unwrap()).to_u64_digits();
        let v = digits.first().copied().unwrap_or(0) as f64;
        let v = if sign == num_bigint::Sign::Minus {
            -v
        } else {
            v
        };
        v * 2f64.powi(i32::try_from(shift + self.e).unwrap().max(-1070))
    }

    /// Whether this is at most `o`.
    pub(crate) fn le(&self, o: &Self) -> bool {
        o.sub(self).m >= BigInt::from(0)
    }
}

/// `a × b`, exactly: what a frame's `v_ref` (`axis × u_ref`, formed on
/// each read) is at `Interval`, which encloses the exact cross product of
/// the stored axis and `u_ref` where the `f64` read rounds it.
pub(crate) fn cross(a: &[Dy; 3], b: &[Dy; 3]) -> [Dy; 3] {
    [
        a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
        a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
        a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
    ]
}

/// `(sin x, cos x)` to within `2^-380`, `|x| ≤ 8`.
pub(crate) fn sin_cos(x: f64) -> (Dy, Dy) {
    assert!(x.abs() <= 8.0);
    let xd = Dy::of(x);
    // `x` in fixed point at `2^-FRAC`, exactly (its bits sit above
    // `2^-FRAC` for every `|x| ≥ 2^-347`; a smaller one is held at zero).
    let shift = i64::try_from(FRAC).unwrap() + xd.e;
    let fx: BigInt = match usize::try_from(shift) {
        Ok(up) => &xd.m << up,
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
    let fixed = |m: BigInt| Dy {
        m,
        e: -i64::try_from(FRAC).unwrap(),
    };
    (fixed(sin), fixed(cos))
}
