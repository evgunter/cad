//! **Exact signs of polynomials in a file's coordinates.** Every
//! predicate the read decides is a polynomial in the narrowed
//! coordinates and in small integer constants, written once over
//! [`Ring`] and evaluated twice: first over [`Iv`], an interval that
//! encloses the real value, and where that interval holds zero, over
//! [`Dy`], the exact value as a big integer times a power of two. The
//! sign is therefore the real polynomial's, whichever evaluation decided
//! it.

use core::cmp::Ordering;

use geom_core::exact::{two_product, two_sum};
use num_bigint::{BigInt, Sign};

/// A commutative ring a predicate is evaluated in.
pub(crate) trait Ring: Clone {
    /// A coordinate of the file, exactly.
    fn coord(v: f64) -> Self;
    /// A small integer constant, exactly.
    fn int(v: i64) -> Self;
    /// A value held exactly and enclosed ([`Held`]).
    fn held(h: &Held) -> Self;
    fn add(&self, o: &Self) -> Self;
    fn sub(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    fn neg(&self) -> Self;
}

/// **A real value enclosed**: `lo ≤ value ≤ hi`, kept by widening each
/// rounded result one step outward, and kept a single point while every
/// operation on points is exact (so an exact zero decides).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Iv {
    lo: f64,
    hi: f64,
}

const WHOLE: Iv = Iv {
    lo: f64::NEG_INFINITY,
    hi: f64::INFINITY,
};

/// Below this a product's residual may not be representable, so a zero
/// residual no longer proves the product exact.
const EXACT_PRODUCT_FLOOR: f64 = 1e-280;

impl Iv {
    const fn point(v: f64) -> Self {
        Self { lo: v, hi: v }
    }

    const fn is_point(self) -> bool {
        self.lo == self.hi
    }

    fn widened(lo: f64, hi: f64) -> Self {
        if lo.is_nan() || hi.is_nan() {
            WHOLE
        } else {
            Self {
                lo: lo.next_down(),
                hi: hi.next_up(),
            }
        }
    }

    /// The sign the enclosure decides: `None` where it holds zero and is
    /// not the point zero.
    pub(crate) fn sign(self) -> Option<Ordering> {
        if self.lo > 0.0 {
            Some(Ordering::Greater)
        } else if self.hi < 0.0 {
            Some(Ordering::Less)
        } else if self.lo == 0.0 && self.hi == 0.0 {
            Some(Ordering::Equal)
        } else {
            None
        }
    }

    /// The midpoint, for reporting where a failure is.
    pub(crate) fn estimate(self) -> f64 {
        if self.lo.is_finite() && self.hi.is_finite() {
            geom_core::mid_param(self.lo, self.hi)
        } else if self.lo.is_finite() {
            self.lo
        } else {
            self.hi
        }
    }

    /// An enclosure of an exact value.
    pub(crate) fn enclosing(v: &Dy) -> Self {
        let (sign, magnitude) = v.m.clone().into_parts();
        if sign == Sign::NoSign {
            return Self::point(0.0);
        }
        let bits = magnitude.bits();
        let shift = bits.saturating_sub(60);
        let top = magnitude >> shift;
        let head = top.iter_u64_digits().next().unwrap_or(0);
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_wrap)]
        let approx = ldexp(head as f64, v.e + shift as i64);
        // `head` holds 60 bits truncated, and its conversion and the
        // scaling round: together far inside 2⁻⁴⁰ relative.
        let slack = 1e-12;
        let (lo, hi) = if approx > 1e300 || !approx.is_finite() {
            (1e300, f64::INFINITY)
        } else if approx < 1e-290 {
            (0.0, 1e-289)
        } else {
            (approx * (1.0 - slack), approx * (1.0 + slack))
        };
        match sign {
            Sign::Minus => Self { lo: -hi, hi: -lo },
            _ => Self { lo, hi },
        }
    }
}

/// `x · 2ⁿ`, by exact powers of two.
fn ldexp(mut x: f64, mut n: i64) -> f64 {
    let pow2 = |k: i64| -> f64 {
        #[allow(clippy::cast_sign_loss)]
        f64::from_bits(((k + 1023) as u64) << 52)
    };
    while n > 1000 {
        x *= pow2(1000);
        n -= 1000;
    }
    while n < -1000 {
        x *= pow2(-1000);
        n += 1000;
    }
    x * pow2(n)
}

impl Ring for Iv {
    fn coord(v: f64) -> Self {
        Self::point(v)
    }

    #[allow(clippy::cast_precision_loss)]
    fn int(v: i64) -> Self {
        Self::point(v as f64)
    }

    fn held(h: &Held) -> Self {
        h.iv
    }

    fn add(&self, o: &Self) -> Self {
        if self.is_point() && o.is_point() {
            let (s, e) = two_sum(self.lo, o.lo);
            if s.is_finite() && e == 0.0 {
                return Self::point(s);
            }
        }
        Self::widened(self.lo + o.lo, self.hi + o.hi)
    }

    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }

    fn mul(&self, o: &Self) -> Self {
        if self.is_point() && o.is_point() {
            let (a, b) = (self.lo, o.lo);
            if a == 0.0 || b == 0.0 {
                return Self::point(0.0);
            }
            let (p, e) = two_product(a, b);
            if p.is_finite() && e == 0.0 && p.abs() >= EXACT_PRODUCT_FLOOR {
                return Self::point(p);
            }
        }
        let products = [
            self.lo * o.lo,
            self.lo * o.hi,
            self.hi * o.lo,
            self.hi * o.hi,
        ];
        if products.iter().any(|p| p.is_nan()) {
            return WHOLE;
        }
        let lo = products.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = products.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self::widened(lo, hi)
    }

    fn neg(&self) -> Self {
        Self {
            lo: -self.hi,
            hi: -self.lo,
        }
    }
}

/// **An exact dyadic value**, `m · 2^e`.
#[derive(Clone, Debug)]
pub(crate) struct Dy {
    m: BigInt,
    e: i64,
}

impl Dy {
    pub(crate) fn sign(&self) -> Ordering {
        match self.m.sign() {
            Sign::Minus => Ordering::Less,
            Sign::NoSign => Ordering::Equal,
            Sign::Plus => Ordering::Greater,
        }
    }
}

impl Ring for Dy {
    /// `v` must be finite (the read refuses a coordinate that is not).
    fn coord(v: f64) -> Self {
        let bits = v.to_bits();
        let exp = i64::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
        let frac = bits & ((1u64 << 52) - 1);
        let (m, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1u64 << 52), exp - 1075)
        };
        let m = BigInt::from(m);
        Self {
            m: if bits >> 63 == 1 { -m } else { m },
            e,
        }
    }

    fn int(v: i64) -> Self {
        Self {
            m: BigInt::from(v),
            e: 0,
        }
    }

    fn held(h: &Held) -> Self {
        h.exact.clone()
    }

    fn add(&self, o: &Self) -> Self {
        if self.m.sign() == Sign::NoSign {
            return o.clone();
        }
        if o.m.sign() == Sign::NoSign {
            return self.clone();
        }
        let e = self.e.min(o.e);
        #[allow(clippy::cast_sign_loss)]
        let lift = |v: &Self| &v.m << ((v.e - e) as u64);
        Self {
            m: lift(self) + lift(o),
            e,
        }
    }

    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }

    fn mul(&self, o: &Self) -> Self {
        Self {
            m: &self.m * &o.m,
            e: self.e + o.e,
        }
    }

    fn neg(&self) -> Self {
        Self {
            m: -&self.m,
            e: self.e,
        }
    }
}

/// **A constructed value, held exactly and enclosed**: what a point the
/// read builds (on a line, in a triangle) is made of, so a predicate on
/// it is filtered as one on a file's coordinates is.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    exact: Dy,
    iv: Iv,
}

impl Held {
    pub(crate) fn new(exact: Dy) -> Self {
        let iv = Iv::enclosing(&exact);
        Self { exact, iv }
    }

    pub(crate) fn estimate(&self) -> f64 {
        self.iv.estimate()
    }
}

/// The sign of a predicate: its enclosure's where that decides, its
/// exact value's otherwise.
pub(crate) fn decide(iv: Iv, exact: impl FnOnce() -> Dy) -> Ordering {
    iv.sign().unwrap_or_else(|| exact().sign())
}

/// `sign!(f(args…))`: [`decide`] on `f` over [`Iv`] and then [`Dy`].
macro_rules! sign {
    ($f:ident ( $($a:expr),* $(,)? )) => {
        $crate::bounds::arith::decide(
            $f::<$crate::bounds::arith::Iv>($($a),*),
            || $f::<$crate::bounds::arith::Dy>($($a),*),
        )
    };
}
pub(crate) use sign;

/// A vector of ring values.
pub(crate) type V<R> = [R; 3];

pub(crate) fn pt<R: Ring>(p: &[f64; 3]) -> V<R> {
    [R::coord(p[0]), R::coord(p[1]), R::coord(p[2])]
}

pub(crate) fn ints<R: Ring>(v: &[i64; 3]) -> V<R> {
    [R::int(v[0]), R::int(v[1]), R::int(v[2])]
}

pub(crate) fn sub<R: Ring>(a: &V<R>, b: &V<R>) -> V<R> {
    [a[0].sub(&b[0]), a[1].sub(&b[1]), a[2].sub(&b[2])]
}

pub(crate) fn scale<R: Ring>(a: &V<R>, s: &R) -> V<R> {
    [a[0].mul(s), a[1].mul(s), a[2].mul(s)]
}

pub(crate) fn negv<R: Ring>(a: &V<R>) -> V<R> {
    [a[0].neg(), a[1].neg(), a[2].neg()]
}

pub(crate) fn dot<R: Ring>(a: &V<R>, b: &V<R>) -> R {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}

pub(crate) fn cross<R: Ring>(a: &V<R>, b: &V<R>) -> V<R> {
    [
        a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
        a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
        a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
    ]
}

/// `a · (b × c)`.
pub(crate) fn det<R: Ring>(a: &V<R>, b: &V<R>, c: &V<R>) -> R {
    dot(a, &cross(b, c))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The enclosure and the exact value agree in sign wherever the
    /// enclosure decides, across a cancellation the rounded value gets
    /// wrong: `(1 + 2⁻⁵³)·(1 − 2⁻⁵³) − 1` is `−2⁻¹⁰⁶`, and rounds to 0.
    #[test]
    fn a_cancellation_rounding_hides_is_decided_exactly() {
        fn f<R: Ring>() -> R {
            let half_ulp = 2f64.powi(-53);
            let a = R::coord(1.0).add(&R::coord(half_ulp));
            let b = R::coord(1.0).sub(&R::coord(half_ulp));
            a.mul(&b).sub(&R::coord(1.0))
        }
        assert_eq!(f::<Iv>().sign(), None, "the enclosure holds zero");
        assert_eq!(
            f::<Dy>().sign(),
            Ordering::Less,
            "the exact value is −2⁻¹⁰⁶"
        );
        assert_eq!(sign!(f()), Ordering::Less);
        // `(1 + h)² − 1 − 2h` is `h² > 0`, and its enclosure's middle is
        // below zero: a sign read off the rounded value is the wrong one.
        fn g<R: Ring>() -> R {
            let h = R::coord(2f64.powi(-53));
            let a = R::coord(1.0).add(&h);
            a.mul(&a).sub(&R::coord(1.0)).sub(&h).sub(&h)
        }
        assert_eq!(g::<Iv>().sign(), None, "the enclosure holds zero");
        assert!(g::<Iv>().estimate() < 0.0, "and its middle is below it");
        assert_eq!(sign!(g()), Ordering::Greater, "the exact value is 2⁻¹⁰⁶");
    }

    /// An enclosure of an exact value contains it, for values far
    /// outside f64's normal range as well as inside it.
    #[test]
    fn an_enclosure_contains_its_value() {
        for (m, e, at) in [
            (3_i64, 0_i64, 3.0),
            (-5, -3, -0.625),
            (1, -1100, 0.0),
            (7, 2000, f64::INFINITY),
        ] {
            let v = Dy {
                m: BigInt::from(m),
                e,
            };
            let iv = Iv::enclosing(&v);
            assert!(
                iv.lo <= at && at <= iv.hi || at.is_infinite() && iv.hi.is_infinite(),
                "{m}·2^{e}: {iv:?}"
            );
            assert_eq!(iv.sign().unwrap_or(v.sign()), v.sign(), "{m}·2^{e}");
        }
    }
}
