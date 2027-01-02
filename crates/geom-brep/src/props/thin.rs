//! **A value read thin**: an `f64` and an enclosure of what it leaves
//! ([`Thin`]), so that a small difference of large terms is enclosed at
//! its own size and not at the terms'.
//!
//! An [`Interval`] sum rounds outward at each term's size, so
//! `c + a·cos t` near zero is enclosed to an ulp of `a`. Here each sum's
//! and product's leading part is an `f64` and its rounding is carried
//! exactly ([`two_sum`], [`two_product`]) into the enclosure beside it,
//! whose own outward steps are an ulp of that rounding. The value is
//! rounded once, where it is read ([`Thin::enclosed`]).
//!
//! It is exact arithmetic on what the operands hold: a coefficient that
//! comes in as an enclosure keeps its width ([`Thin::of`]).

use core::ops::{Add, Mul, Neg, Sub};

use geom_core::exact::{two_product, two_sum};
use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;

use super::bracket::{mid, pt};

/// The least product whose rounding [`two_product`] hands back exactly,
/// with room: a smaller one's may fall below the normal range.
const EXACT_PRODUCT: f64 = 1e-280;

/// The real `head + r` for some `r` in `rest`. A refused `rest` refuses
/// the value.
#[derive(Clone, Copy, Debug)]
pub(super) struct Thin {
    head: f64,
    rest: Interval,
}

impl Thin {
    /// What `x` encloses, about its midpoint. Enclosed again it is `x`'s
    /// own width, to an ulp.
    pub(super) fn of(x: Interval) -> Self {
        let head = mid(x);
        if !head.is_finite() {
            return Self { head: 0.0, rest: x };
        }
        Self {
            head,
            rest: x - pt(head),
        }
    }

    /// The `f64` `x`, exactly.
    pub(super) fn exact(x: f64) -> Self {
        Self {
            head: x,
            rest: pt(0.0),
        }
        .or_refused()
    }

    /// The value's enclosure, rounded here and nowhere before.
    pub(super) fn enclosed(self) -> Interval {
        pt(self.head) + self.rest
    }

    /// Itself, or refused where the head overflowed.
    fn or_refused(self) -> Self {
        if self.head.is_finite() {
            self
        } else {
            Self {
                head: 0.0,
                rest: Interval::refused(),
            }
        }
    }

    /// `a·b + rest`, the product's rounding carried exactly where it is
    /// one and enclosed where it may fall below the normal range.
    fn product(a: f64, b: f64, rest: Interval) -> Self {
        let (head, left) = two_product(a, b);
        if head.abs() < EXACT_PRODUCT {
            return Self {
                head: 0.0,
                rest: rest + pt(a) * pt(b),
            };
        }
        Self {
            head,
            rest: rest + pt(left),
        }
        .or_refused()
    }

    /// `self²`.
    fn square(self) -> Self {
        let cross = pt(2.0) * pt(self.head) * self.rest + self.rest.sqr();
        Self::product(self.head, self.head, cross)
    }

    /// `1/n` for a whole number `n`, `1 ≤ n < 2⁵³`: the quotient's `f64`
    /// and its exact residual `1 − head·n` over `n`.
    fn share_of(n: f64) -> Self {
        let head = 1.0 / n;
        let (p, e) = two_product(head, n);
        Self {
            head,
            rest: (pt(1.0) - pt(p) - pt(e)) / pt(n),
        }
    }

    /// A quarter turn: the `f64` nearest `π/2`, and what it leaves, which
    /// lies between `6.123233995736765e-17` and its successor
    /// (`π/2 = 1.5707963267948966192313216916397514420985846996…`).
    fn quarter_turn() -> Self {
        const LEFT: f64 = 6.123_233_995_736_766e-17;
        Self {
            head: core::f64::consts::FRAC_PI_2,
            rest: Interval::hull(pt(LEFT.next_down()), pt(LEFT)),
        }
    }

    /// `m` whole turns, `m` a whole number under `2⁵¹` in magnitude.
    pub(super) fn turns(m: f64) -> Self {
        Self::exact(4.0 * m) * Self::quarter_turn()
    }

    /// **`(cos t, sin t)` at the `f64` `t`**, each to about `4e-21`: `t`
    /// less its nearest whole number of quarter turns, which are exact (a
    /// swap and signs), by each function's Taylor series to
    /// [`SERIES_TERMS`] terms in Horner form, plus the next term times
    /// `[0, 1]`, which holds all it drops, since past `|r| ≤ π/4` the
    /// terms alternate and shrink. `None` past the reach where the whole
    /// number of quarter turns is exact.
    pub(super) fn cos_sin(t: f64) -> Option<(Self, Self)> {
        if t.is_nan() || t.abs() > QUARTERS_REACH {
            return None;
        }
        let k = (t / core::f64::consts::FRAC_PI_2).round();
        let r = Self::exact(t) - Self::exact(k) * Self::quarter_turn();
        let r2 = r.square();
        let dropped = Self {
            head: 0.0,
            rest: Interval::from_bounds(0.0, 1.0),
        };
        let one = Self::exact(1.0);
        let (mut c, mut s) = (dropped, dropped);
        for n in (0..SERIES_TERMS).rev() {
            let at = f64::from(2 * n + 1);
            c = one - r2 * Self::share_of(at * (at + 1.0)) * c;
            s = one - r2 * Self::share_of((at + 1.0) * (at + 2.0)) * s;
        }
        let s = r * s;
        // `k` is a whole number far under `2⁵³`, so exact as an `i64`.
        #[allow(clippy::cast_possible_truncation)]
        Some(match (k as i64).rem_euclid(4) {
            0 => (c, s),
            1 => (-s, c),
            2 => (-c, -s),
            _ => (s, -c),
        })
    }
}

/// Terms of each series [`Thin::cos_sin`] sums before enclosing its tail:
/// at `|r| ≤ π/4` the first dropped one, `r²⁰/20!`, is below `4e-21`.
// work-bound: unspendable — every term is summed, and the width of the tail turns on how many
const SERIES_TERMS: u32 = 10;

/// The largest parameter [`Thin::cos_sin`] reads, `2³⁰`.
const QUARTERS_REACH: f64 = 1_073_741_824.0;

impl Add for Thin {
    type Output = Self;

    fn add(self, o: Self) -> Self {
        let (head, left) = two_sum(self.head, o.head);
        Self {
            head,
            rest: self.rest + o.rest + pt(left),
        }
        .or_refused()
    }
}

impl Neg for Thin {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            head: -self.head,
            rest: -self.rest,
        }
    }
}

impl Sub for Thin {
    type Output = Self;

    fn sub(self, o: Self) -> Self {
        self + -o
    }
}

impl Mul for Thin {
    type Output = Self;

    fn mul(self, o: Self) -> Self {
        let cross = pt(self.head) * o.rest + pt(o.head) * self.rest + self.rest * o.rest;
        Self::product(self.head, o.head, cross)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::exact::decompose;
    use geom_core::test_support::RawEnds as _;
    use num_bigint::BigInt;

    /// The binary digits after the point the reference is read to.
    const DIGITS: i32 = 420;

    /// `x` in units of `2^-DIGITS`, exactly for every `x` whose lowest
    /// digit is above that, rounded toward zero otherwise.
    fn fixed(x: f64) -> BigInt {
        let (negative, mantissa, exponent) = decompose(x).expect("a finite number");
        let shift = exponent + DIGITS;
        let m = BigInt::from(mantissa);
        let m = if shift >= 0 {
            m << shift.unsigned_abs()
        } else {
            m >> shift.unsigned_abs()
        };
        if negative { -m } else { m }
    }

    /// `(cos t, sin t)` in units of `2^-DIGITS` by their Taylor series at
    /// `t` itself, in whole numbers: no reduction, no `π`, and each term
    /// short by under a unit.
    fn series_at(t: f64) -> (BigInt, BigInt) {
        let x = fixed(t);
        let (mut c, mut s) = (BigInt::from(0), BigInt::from(0));
        let mut term = BigInt::from(1) << DIGITS.unsigned_abs();
        let mut k = 0u32;
        while term != BigInt::from(0) {
            match k % 4 {
                0 => c += &term,
                1 => s += &term,
                2 => c -= &term,
                _ => s -= &term,
            }
            k += 1;
            term = ((term * &x) >> DIGITS.unsigned_abs()) / k;
        }
        (c, s)
    }

    /// Whether `x`'s enclosure holds the real `want` units of
    /// `2^-DIGITS`, to the reference's own error, `2^-300`.
    fn holds(x: Thin, want: &BigInt) -> bool {
        let slack = BigInt::from(1) << (DIGITS - 300).unsigned_abs();
        let rest = want - fixed(x.head);
        fixed(x.rest.lo()) - &slack <= rest && rest <= fixed(x.rest.hi()) + slack
    }

    /// **The cosine and sine are enclosed, to `4e-21`**, against their
    /// series summed in whole numbers: over fifteen turns either way, at
    /// zero, and at the `f64`s nearest whole quarter turns, where one of
    /// them is the quarter turn's own rounding and is enclosed to `1e-29`.
    #[test]
    fn the_cosine_and_sine_are_enclosed_thin() {
        let quarter = core::f64::consts::FRAC_PI_2;
        let spread = (0..400).map(|i| (f64::from(i) * 0.618_033_988_749_894_9).fract() * 190.0);
        let near = (0..=60).map(|k| f64::from(k) * quarter);
        for (t, at_quarter) in spread
            .map(|t| (t - 95.0, false))
            .chain(near.flat_map(|t| [(t, true), (-t, true)]))
        {
            let (c, s) = Thin::cos_sin(t).unwrap();
            let (want_c, want_s) = series_at(t);
            for (what, x, want) in [("cos", c, &want_c), ("sin", s, &want_s)] {
                assert!(holds(x, want), "{what} {t}: {x:?}");
                let width = x.rest.hi() - x.rest.lo();
                let most = if at_quarter { 1e-29 } else { 4e-21 };
                assert!(width <= most, "{what} {t} is {width:e} wide");
            }
        }
        assert!(Thin::cos_sin(f64::NAN).is_none() && Thin::cos_sin(1e300).is_none());
    }

    /// **A small difference of large terms is enclosed at its own
    /// size**: `a·cos t − (a·cos t rounded)`, a rounding at the terms'
    /// size, to `1e-15` of itself where the terms are `1e6`, and holding
    /// the exact difference.
    #[test]
    fn a_small_difference_of_large_terms_is_enclosed_at_its_own_size() {
        for (a, t) in [(3333.3, 0.7), (1e6, 1.1), (1e6, -2.3)] {
            let (c, _) = Thin::cos_sin(t).unwrap();
            let level = a * t.cos();
            let apart = Thin::exact(a) * c - Thin::exact(level);
            let (want_c, _) = series_at(t);
            let want = ((fixed(a) * want_c) >> DIGITS.unsigned_abs()) - fixed(level);
            assert!(holds(apart, &want), "a {a} t {t}: {apart:?}");
            let x = apart.enclosed();
            assert!(
                x.hi() - x.lo() <= 1e-14 && x.hi().abs() <= 1e-9,
                "a {a} t {t}: {x:?}"
            );
        }
    }

    /// An enclosure read thin keeps its width and its place, and a value
    /// with no enclosure stays refused through a sum and a product.
    #[test]
    fn an_enclosure_read_thin_is_itself_and_a_refusal_stays_refused() {
        let x = Interval::from_bounds(2.0, 2.5);
        let back = Thin::of(x).enclosed();
        assert!(back.lo() <= 2.0 && 2.5 <= back.hi() && back.hi() - back.lo() <= 0.5 + 1e-15);
        let refused = Thin::of(Interval::refused());
        for y in [
            refused + Thin::exact(1.0),
            Thin::exact(0.0) * refused,
            Thin::exact(f64::INFINITY),
            Thin::exact(f64::MAX) * Thin::exact(2.0),
        ] {
            assert!(!y.enclosed().is_certified(), "{y:?}");
        }
    }
}
