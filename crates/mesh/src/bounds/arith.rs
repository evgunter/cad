//! **Exact signs of polynomials in a file's coordinates.** Every
//! predicate the read decides is a polynomial in the narrowed
//! coordinates and in small integer constants, written once over
//! [`Ring`] and evaluated twice: first over [`Iv`], an interval that
//! encloses the real value (`interval_transcendentals`' own), and where
//! that interval holds zero, over
//! [`Dy`], the exact value as a big integer times a power of two. The
//! sign is therefore the real polynomial's, whichever evaluation decided
//! it.

use core::cmp::Ordering;

use interval_transcendentals::DInterval;
use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;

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

/// **A real value enclosed**: `interval_transcendentals`' interval,
/// which pads each inexact bound one step outward and keeps an exact
/// result a point, so an exact zero decides without the exact arm.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Iv(DInterval);

impl Iv {
    /// The sign the enclosure decides: `None` where it holds zero and is
    /// not the point zero, or is no interval (an overflow's NaI).
    pub(crate) fn sign(self) -> Option<Ordering> {
        let (lo, hi) = (self.0.lo(), self.0.hi());
        if lo > 0.0 {
            Some(Ordering::Greater)
        } else if hi < 0.0 {
            Some(Ordering::Less)
        } else if lo == 0.0 && hi == 0.0 {
            Some(Ordering::Equal)
        } else {
            None
        }
    }

    /// An enclosure of an exact value ([`bounds_of`]).
    pub(crate) fn enclosing(v: &Dy) -> Self {
        let (lo, hi) = bounds_of(v);
        Self(DInterval::from_bounds(lo, hi))
    }

    #[cfg(test)]
    fn bounds(self) -> (f64, f64) {
        (self.0.lo(), self.0.hi())
    }
}

impl Ring for Iv {
    fn coord(v: f64) -> Self {
        Self(DInterval::point(v))
    }

    #[allow(clippy::cast_precision_loss)]
    fn int(v: i64) -> Self {
        // The read's constants are small: exactly representable.
        Self(DInterval::point(v as f64))
    }

    fn held(h: &Held) -> Self {
        h.iv
    }

    fn add(&self, o: &Self) -> Self {
        Self(self.0 + o.0)
    }

    fn sub(&self, o: &Self) -> Self {
        Self(self.0 - o.0)
    }

    fn mul(&self, o: &Self) -> Self {
        Self(self.0 * o.0)
    }

    fn neg(&self) -> Self {
        Self(-self.0)
    }
}

/// `2^k` for `k` in f64's range, subnormal powers included.
fn pow2(k: i64) -> f64 {
    #[allow(clippy::cast_sign_loss)]
    if k >= -1022 {
        f64::from_bits(((k + 1023) as u64) << 52)
    } else {
        f64::from_bits(1u64 << (k + 1074))
    }
}

/// Which way a bound may round.
#[derive(Clone, Copy)]
enum Toward {
    Down,
    Up,
}

/// `x · 2ⁿ` rounded no further than `toward` allows, for `x ≥ 1` finite:
/// exact where the result is a double, one rounding then a step outward
/// where it is not (under the normal range), and `f64::MAX` or `+∞` past
/// the range.
fn scaled(x: f64, n: i64, toward: Toward) -> f64 {
    let bits = x.to_bits();
    let k = i64::try_from((bits >> 52) & 0x7ff).unwrap_or_else(|_| unreachable!("11 bits")) - 1023;
    let f = f64::from_bits((bits & ((1u64 << 52) - 1)) | (1023u64 << 52));
    let t = k + n;
    if t > 1023 {
        return match toward {
            Toward::Down => f64::MAX,
            Toward::Up => f64::INFINITY,
        };
    }
    if t >= -1022 {
        return f * pow2(t);
    }
    // `f · 2^(t + 1074)` is exact; it is a whole number of the least
    // subnormal step exactly where the subnormal result is.
    let steps = if t >= -1075 { f * pow2(t + 1074) } else { 0.0 };
    let r = steps * pow2(-1074);
    if steps == steps.trunc() && steps != 0.0 {
        return r;
    }
    match toward {
        Toward::Down => r.next_down().max(0.0),
        Toward::Up => r.next_up(),
    }
}

/// `v ≤ r` for the least f64 `r` the conversion of `v` can be trusted to
/// bound, and its mirror: one step out where the conversion rounded.
fn lower(v: u128) -> f64 {
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let f = v as f64;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    if f as u128 > v { f.next_down() } else { f }
}

fn upper(v: u128) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let f = v as f64;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    if (f as u128) < v { f.next_up() } else { f }
}

/// **f64 bounds on `a · 2^e`**, `a > 0` an integer known to within one
/// below (`inexact`: the true value lies in `(a, a + 1)`): its top 64
/// bits bound it, rounded outward, then scaled by [`scaled`].
fn magnitude_bounds(a: &BigUint, inexact: bool, e: i64) -> (f64, f64) {
    let shift = a.bits().saturating_sub(64);
    let top: BigUint = a >> shift;
    let t = top
        .iter_u64_digits()
        .next()
        .unwrap_or_else(|| unreachable!("a > 0"));
    let dropped = inexact || (&top << shift) != *a;
    let exp = e + i64::try_from(shift).unwrap_or_else(|_| unreachable!("a big integer's bits"));
    let hi = u128::from(t) + u128::from(dropped);
    (
        scaled(lower(u128::from(t)), exp, Toward::Down),
        scaled(upper(hi), exp, Toward::Up),
    )
}

/// **f64 bounds on an exact value**, at every magnitude: `lo ≤ v ≤ hi`.
pub(crate) fn bounds_of(v: &Dy) -> (f64, f64) {
    let (sign, a) = v.m.clone().into_parts();
    if sign == Sign::NoSign {
        return (0.0, 0.0);
    }
    signed(sign, magnitude_bounds(&a, false, v.e))
}

/// **f64 bounds on `num / den`**, `den > 0`, at every magnitude: the
/// integer quotient carried to at least 64 bits, its remainder making
/// it inexact.
pub(crate) fn ratio_bounds(num: &Held, den: &Held) -> (f64, f64) {
    let (sign, a) = num.exact.m.clone().into_parts();
    if sign == Sign::NoSign {
        return (0.0, 0.0);
    }
    let Some(b) = den.exact.m.to_biguint().filter(|b| b.bits() > 0) else {
        unreachable!("a built point's denominator is positive")
    };
    let s = (64 + b.bits()).saturating_sub(a.bits()) + 1;
    let scaled_a: BigUint = &a << s;
    let (q, r) = scaled_a.div_rem(&b);
    let e = num.exact.e
        - den.exact.e
        - i64::try_from(s).unwrap_or_else(|_| unreachable!("a big integer's bits"));
    signed(sign, magnitude_bounds(&q, r.bits() > 0, e))
}

fn signed(sign: Sign, (lo, hi): (f64, f64)) -> (f64, f64) {
    match sign {
        Sign::Minus => (-hi, -lo),
        _ => (lo, hi),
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
        let exp = i64::try_from((bits >> 52) & 0x7ff).unwrap_or_else(|_| unreachable!("11 bits"));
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
        let (lo, hi) = g::<Iv>().bounds();
        assert!(lo + hi < 0.0, "and its middle is below it");
        assert_eq!(sign!(g()), Ordering::Greater, "the exact value is 2⁻¹⁰⁶");
    }

    /// **Bounds on an exact value hold at every magnitude**, f64's
    /// subnormals and its overflow included, and are tight where the value
    /// is a double: `m · 2^e` against its own f64 where it has one, the
    /// subnormal step where it is under the normal range.
    #[test]
    fn bounds_hold_at_every_magnitude() {
        let dy = |m: i64, e: i64| Dy {
            m: BigInt::from(m),
            e,
        };
        for (m, e, exact) in [
            (3_i64, 0_i64, Some(3.0)),
            (-5, -3, Some(-0.625)),
            (1, -1074, Some(pow2(-1074))),
            (3, -1074, Some(3.0 * pow2(-1074))),
            (1, -1100, None),
            (-7, -1080, None),
            (7, 2000, None),
            ((1 << 62) + 1, -1100, None),
        ] {
            let v = dy(m, e);
            let (lo, hi) = bounds_of(&v);
            match exact {
                Some(x) => assert_eq!((lo, hi), (x, x), "{m}·2^{e} is a double"),
                None => assert!(
                    lo <= hi && lo.signum() * hi.signum() >= 0.0,
                    "{m}·2^{e}: [{lo}, {hi}]"
                ),
            }
            let iv = Iv::enclosing(&v);
            assert_eq!(iv.sign().unwrap_or(v.sign()), v.sign(), "{m}·2^{e}");
        }
        // Under the subnormal range: (0, one step], on the value's side.
        assert_eq!(bounds_of(&dy(1, -1100)), (0.0, pow2(-1074)));
        assert_eq!(bounds_of(&dy(-1, -1100)), (-pow2(-1074), 0.0));
        // Past the range: [MAX, ∞).
        assert_eq!(bounds_of(&dy(7, 2000)), (f64::MAX, f64::INFINITY));
        // A quotient whose value is subnormal: 3·2⁻¹¹⁰⁰ / 3 = 2⁻¹¹⁰⁰.
        let num = Held::new(dy(3, -1100));
        let den = Held::new(dy(3, 0));
        assert_eq!(ratio_bounds(&num, &den), (0.0, pow2(-1074)));
        // 1/3, bracketed by its two neighbours in f64.
        let (lo, hi) = ratio_bounds(&Held::new(dy(1, 0)), &Held::new(dy(3, 0)));
        assert!(
            lo < hi && lo.next_up() == hi && lo <= 1.0 / 3.0 && 1.0 / 3.0 <= hi,
            "[{lo}, {hi}]"
        );
        // 2⁻¹¹²⁰ / 2⁻¹¹⁰⁰ = 2⁻²⁰ exactly, though both are under the range.
        let r = ratio_bounds(&Held::new(dy(1, -1120)), &Held::new(dy(1, -1100)));
        assert_eq!(r, (pow2(-20), pow2(-20)));
    }
}
