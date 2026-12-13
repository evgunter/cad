//! Reviewer probe support (not part of the PR): exact dyadics.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use num_bigint::BigInt;

const FRAC: usize = 400;

/// An exact dyadic `m·2^e`.
#[derive(Clone, Debug)]
pub(crate) struct Dy {
    pub(crate) m: BigInt,
    pub(crate) e: i64,
}

impl Dy {
    pub(crate) fn of(x: f64) -> Self {
        assert!(x.is_finite(), "dyadic of {x}");
        let bits = x.to_bits();
        let sign: i64 = if bits >> 63 == 1 { -1 } else { 1 };
        let exp = ((bits >> 52) & 0x7ff) as i64;
        let frac = (bits & ((1 << 52) - 1)) as i64;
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
    pub(crate) fn int(n: i64) -> Self {
        Self {
            m: BigInt::from(n),
            e: 0,
        }
    }
    pub(crate) fn add(&self, o: &Self) -> Self {
        let e = self.e.min(o.e);
        Self {
            m: (&self.m << (self.e - e) as usize) + (&o.m << (o.e - e) as usize),
            e,
        }
    }
    pub(crate) fn neg(&self) -> Self {
        Self {
            m: -&self.m,
            e: self.e,
        }
    }
    pub(crate) fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }
    pub(crate) fn mul(&self, o: &Self) -> Self {
        Self {
            m: &self.m * &o.m,
            e: self.e + o.e,
        }
    }
    pub(crate) fn to_f64(&self) -> f64 {
        let bits = self.m.bits() as i64;
        let shift = (bits - 64).max(0);
        let (sign, digits) = (&self.m >> shift as usize).to_u64_digits();
        let v = digits.first().copied().unwrap_or(0) as f64;
        let v = if sign == num_bigint::Sign::Minus { -v } else { v };
        v * 2f64.powi(i32::try_from(shift + self.e).unwrap().max(-1070))
    }
}

/// `(sin x, cos x)` to within `2^-380`, `|x| ≤ 8`.
pub(crate) fn sin_cos(x: f64) -> (Dy, Dy) {
    assert!(x.abs() <= 8.0);
    let xd = Dy::of(x);
    // x in fixed point at 2^-FRAC, exactly.
    let fx: BigInt = &xd.m << (FRAC as i64 + xd.e) as usize;
    let one: BigInt = BigInt::from(1) << FRAC;
    let (mut sin, mut cos) = (BigInt::from(0), BigInt::from(0));
    let mut term = one.clone();
    for n in 0..160u32 {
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
        e: -(FRAC as i64),
    };
    (fixed(sin), fixed(cos))
}

