//! **Exact dyadic values**, `m · 2^e` over big integers: the exact value
//! of every finite `f64` and `f32`, closed under `+`, `−` and `×`, with
//! its sign, exact scaling by a power of two, and `f64` bounds that hold
//! at every magnitude, subnormals and values past `f64`'s range included.
//!
//! It is the exact arm a predicate falls back to where a cheaper
//! enclosure cannot decide its sign, and the arithmetic an oracle states
//! an exact value in.

use core::cmp::Ordering;

use num_bigint::{BigInt, BigUint, Sign};
use num_integer::Integer;

use crate::pow2;

/// **A finite `f64` as its parts**: `x = (−1)^negative · mantissa ·
/// 2^exponent` exactly, `mantissa < 2^53`; `None` for a NaN or an
/// infinity. A zero of either sign is `mantissa = 0`, `exponent =
/// −1074`, its `negative` the sign bit.
#[must_use]
pub fn decompose(x: f64) -> Option<(bool, u64, i32)> {
    if !x.is_finite() {
        return None;
    }
    let bits = x.to_bits();
    let biased =
        i32::try_from((bits >> 52) & 0x7ff).unwrap_or_else(|_| unreachable!("an eleven-bit field"));
    let fraction = bits & ((1u64 << 52) - 1);
    let (mantissa, exponent) = if biased == 0 {
        (fraction, -1074)
    } else {
        (fraction | (1u64 << 52), biased - 1075)
    };
    Some((bits >> 63 == 1, mantissa, exponent))
}

/// **The binary exponent of `|x|`**: `e` with `2^e ≤ |x| < 2^(e+1)`,
/// subnormals included; `None` for a zero, a NaN or an infinity.
#[must_use]
pub fn exponent(x: f64) -> Option<i32> {
    let (_, mantissa, e) = decompose(x)?;
    let top = 63 - i32::try_from(mantissa.leading_zeros()).ok()?;
    (mantissa != 0).then_some(e + top)
}

/// **An exact dyadic value**, `m · 2^e`. Equality and order are by
/// value.
#[derive(Clone, Debug)]
pub struct Dyadic {
    m: BigInt,
    e: i64,
}

impl Dyadic {
    /// Zero.
    #[must_use]
    pub fn zero() -> Self {
        Self {
            m: BigInt::ZERO,
            e: 0,
        }
    }

    /// The exact value of a finite `x`, a zero of either sign being
    /// [`Self::zero`]; `None` for a NaN or an infinity, which no dyadic is.
    #[must_use]
    pub fn of(x: f64) -> Option<Self> {
        let (negative, mantissa, exponent) = decompose(x)?;
        if mantissa == 0 {
            return Some(Self::zero());
        }
        let m = BigInt::from(mantissa);
        Some(Self {
            m: if negative { -m } else { m },
            e: i64::from(exponent),
        })
    }

    /// The exact value of a finite `x` (an `f32` widens to `f64`
    /// exactly); `None` for a NaN or an infinity.
    #[must_use]
    pub fn of_f32(x: f32) -> Option<Self> {
        Self::of(f64::from(x))
    }

    /// The integer `v`.
    #[must_use]
    pub fn int(v: i64) -> Self {
        Self {
            m: BigInt::from(v),
            e: 0,
        }
    }

    /// `m · 2^e`. The exponent is an unchecked `i64`: a caller that builds
    /// parts by hand owns its range, as [`Self::plus`] shifts by the gap
    /// between two exponents and [`Self::times`] adds them.
    #[must_use]
    pub const fn from_parts(m: BigInt, e: i64) -> Self {
        Self { m, e }
    }

    /// `(m, e)` with the value `m · 2^e`: one such pair, not a normal
    /// form (`m` may be even).
    #[must_use]
    pub const fn parts(&self) -> (&BigInt, i64) {
        (&self.m, self.e)
    }

    /// The sign against zero.
    #[must_use]
    pub fn sign(&self) -> Ordering {
        match self.m.sign() {
            Sign::Minus => Ordering::Less,
            Sign::NoSign => Ordering::Equal,
            Sign::Plus => Ordering::Greater,
        }
    }

    /// Whether the value is zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.m.sign() == Sign::NoSign
    }

    /// `|self|`.
    #[must_use]
    pub fn abs(&self) -> Self {
        if self.m.sign() == Sign::Minus {
            self.negated()
        } else {
            self.clone()
        }
    }

    /// `self · 2^n`, exactly.
    #[must_use]
    pub fn scaled(&self, n: i64) -> Self {
        Self {
            m: self.m.clone(),
            e: self.e + n,
        }
    }

    /// `self + o`, exactly.
    #[must_use]
    pub fn plus(&self, o: &Self) -> Self {
        if self.is_zero() {
            return o.clone();
        }
        if o.is_zero() {
            return self.clone();
        }
        let e = self.e.min(o.e);
        let lift = |v: &Self| {
            &v.m << u64::try_from(v.e - e).unwrap_or_else(|_| unreachable!("e is the least"))
        };
        Self {
            m: lift(self) + lift(o),
            e,
        }
    }

    /// `self − o`, exactly.
    #[must_use]
    pub fn minus(&self, o: &Self) -> Self {
        self.plus(&o.negated())
    }

    /// `self · o`, exactly.
    #[must_use]
    pub fn times(&self, o: &Self) -> Self {
        Self {
            m: &self.m * &o.m,
            e: self.e + o.e,
        }
    }

    /// `−self`.
    #[must_use]
    pub fn negated(&self) -> Self {
        Self {
            m: -&self.m,
            e: self.e,
        }
    }

    /// **`f64` bounds on the value**: `lo ≤ v ≤ hi` at every magnitude,
    /// and as tight as one rounding and one outward step allow. Today, by
    /// the range `|v|` lies in:
    ///
    /// - a double: the value itself, `lo = hi`;
    /// - `f64`'s normal range: one step wide, the floor and the ceiling of
    ///   its top 64 bits on the double grid;
    /// - the subnormal range, `[2⁻¹⁰⁷⁴, 2⁻¹⁰²²)`: at most three steps,
    ///   the scaled value rounded to the nearest subnormal before the step;
    /// - `(2⁻¹⁰⁷⁵, 2⁻¹⁰⁷⁴)`: zero on the near side and at most two steps on
    ///   the value's, for that same rounding;
    /// - `(0, 2⁻¹⁰⁷⁵]`: zero and one step;
    /// - past the range: `f64::MAX` and `∞`.
    #[must_use]
    pub fn bounds(&self) -> (f64, f64) {
        let (sign, a) = self.m.clone().into_parts();
        if sign == Sign::NoSign {
            return (0.0, 0.0);
        }
        signed(sign, magnitude_bounds(&a, false, self.e))
    }

    /// **The end of [`Self::bounds`] away from zero**, with the value's
    /// sign: zero only where the value is, and infinite past the greatest
    /// `f64`.
    #[must_use]
    pub fn away_from_zero(&self) -> f64 {
        let (lo, hi) = self.bounds();
        if lo < 0.0 { lo } else { hi }
    }

    /// **An `f64` at or above `|self|`**: the larger magnitude of
    /// [`Self::bounds`]' ends, as tight as they are.
    #[must_use]
    pub fn magnitude_above(&self) -> f64 {
        self.away_from_zero().abs()
    }

    /// **`f64` bounds on `num / den`** at every magnitude: the integer
    /// quotient carried to at least 64 bits, its remainder making it
    /// inexact; `None` where `den` is not positive.
    #[must_use]
    pub fn ratio_bounds(num: &Self, den: &Self) -> Option<(f64, f64)> {
        let b = den.m.to_biguint().filter(|b| b.bits() > 0)?;
        let (sign, a) = num.m.clone().into_parts();
        if sign == Sign::NoSign {
            return Some((0.0, 0.0));
        }
        let s = (64 + b.bits()).saturating_sub(a.bits()) + 1;
        let (q, r) = (&a << s).div_rem(&b);
        let e = num.e - den.e - bits_as_i64(s);
        Some(signed(sign, magnitude_bounds(&q, r.bits() > 0, e)))
    }
}

fn bits_as_i64(n: u64) -> i64 {
    i64::try_from(n).unwrap_or_else(|_| unreachable!("a big integer's bit count"))
}

impl PartialEq for Dyadic {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for Dyadic {}

impl PartialOrd for Dyadic {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Dyadic {
    fn cmp(&self, o: &Self) -> Ordering {
        self.minus(o).sign()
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
fn scaled_toward(x: f64, n: i64, toward: Toward) -> f64 {
    let to_i32 = |v: i64| i32::try_from(v).unwrap_or_else(|_| unreachable!("inside f64's range"));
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
        return f * pow2(to_i32(t));
    }
    // `f · 2^(t + 1074)` is exact; it is a whole number of the least
    // subnormal step exactly where the subnormal result is.
    let steps = if t >= -1075 {
        f * pow2(to_i32(t + 1074))
    } else {
        0.0
    };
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
/// bits bound it, rounded outward, then scaled by [`scaled_toward`].
fn magnitude_bounds(a: &BigUint, inexact: bool, e: i64) -> (f64, f64) {
    let shift = a.bits().saturating_sub(64);
    let top: BigUint = a >> shift;
    let t = top
        .iter_u64_digits()
        .next()
        .unwrap_or_else(|| unreachable!("a > 0"));
    let dropped = inexact || (&top << shift) != *a;
    let exp = e + bits_as_i64(shift);
    let hi = u128::from(t) + u128::from(dropped);
    (
        scaled_toward(lower(u128::from(t)), exp, Toward::Down),
        scaled_toward(upper(hi), exp, Toward::Up),
    )
}

fn signed(sign: Sign, (lo, hi): (f64, f64)) -> (f64, f64) {
    match sign {
        Sign::Minus => (-hi, -lo),
        _ => (lo, hi),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic, clippy::cast_precision_loss)]

    use super::*;

    fn of(x: f64) -> Dyadic {
        Dyadic::of(x).unwrap()
    }

    fn of_f32(x: f32) -> Dyadic {
        Dyadic::of_f32(x).unwrap()
    }

    fn ratio(num: &Dyadic, den: &Dyadic) -> (f64, f64) {
        Dyadic::ratio_bounds(num, den).unwrap()
    }

    /// **Every class of `f64` decodes to its parts**: zeros of both
    /// signs, the least and greatest subnormal, the least and greatest
    /// normal, powers of two, and all 53 bits set; non-finite values have
    /// none. Red with the subnormal arm given the implicit bit, or its
    /// exponent at −1075.
    #[test]
    fn every_class_of_f64_decodes_to_its_parts() {
        let all_bits = (1u64 << 53) - 1;
        for (x, want) in [
            (0.0, (false, 0, -1074)),
            (-0.0, (true, 0, -1074)),
            (f64::from_bits(1), (false, 1, -1074)),
            (f64::from_bits((1 << 52) - 1), (false, (1 << 52) - 1, -1074)),
            (f64::MIN_POSITIVE, (false, 1 << 52, -1074)),
            (-f64::MIN_POSITIVE, (true, 1 << 52, -1074)),
            (1.0, (false, 1 << 52, -52)),
            (0.5, (false, 1 << 52, -53)),
            (2f64.powi(1023), (false, 1 << 52, 971)),
            (f64::MAX, (false, all_bits, 971)),
            (-3.0, (true, 3 << 51, -51)),
            (1.0 - f64::EPSILON / 2.0, (false, all_bits, -53)),
        ] {
            assert_eq!(decompose(x), Some(want), "{x:e}");
        }
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(decompose(x), None, "{x}");
            assert!(Dyadic::of(x).is_none(), "{x}");
        }
    }

    /// **An `f32` is its widened `f64`'s value**: the least `f32`
    /// subnormal, the least normal, the greatest, and a zero.
    #[test]
    fn an_f32_is_its_value() {
        for (x, m, e) in [
            (f32::from_bits(1), 1, -149),
            (f32::MIN_POSITIVE, 1, -126),
            (f32::MAX, (1i64 << 24) - 1, 104),
            (-0.0_f32, 0, 0),
        ] {
            let got = Dyadic::of_f32(x).unwrap();
            assert_eq!(got, Dyadic::from_parts(BigInt::from(m), e), "{x:e}");
        }
    }

    /// **The ring agrees with integer arithmetic**: on integers scaled by
    /// drawn powers of two, `a + b`, `a − b`, `a · b` and `−a` are the
    /// values `i128` computes at a common scale, and `cmp` is theirs.
    /// Red with `plus`'s lift shifting by the wrong side's exponent.
    #[test]
    fn the_ring_agrees_with_integer_arithmetic() {
        let mut rng = test_utils::fuzz::start("dyadic-ring");
        for _ in 0..test_utils::fuzz::scaled(2000) {
            let draw = |rng: &mut test_utils::fuzz::Rng| {
                let m = i64::try_from(rng.next_u64() >> 43).unwrap() - (1 << 20);
                let e = i64::try_from(rng.below(20)).unwrap() - 10;
                (m, e)
            };
            let ((ma, ea), (mb, eb)) = (draw(&mut rng), draw(&mut rng));
            let (a, b) = (
                Dyadic::from_parts(BigInt::from(ma), ea),
                Dyadic::from_parts(BigInt::from(mb), eb),
            );
            // At the common scale 2^-10 both are integers.
            let at = |m: i64, e: i64| i128::from(m) << (e + 10);
            let (ia, ib) = (at(ma, ea), at(mb, eb));
            let of = |v: i128, e: i64| Dyadic::from_parts(BigInt::from(v), e);
            let why = test_utils::fuzz::replay();
            assert_eq!(
                a.plus(&b),
                of(ia + ib, -10),
                "{ma}·2^{ea} + {mb}·2^{eb}; {why}"
            );
            assert_eq!(
                a.minus(&b),
                of(ia - ib, -10),
                "{ma}·2^{ea} − {mb}·2^{eb}; {why}"
            );
            assert_eq!(
                a.times(&b),
                of(ia * ib, -20),
                "{ma}·2^{ea} · {mb}·2^{eb}; {why}"
            );
            assert_eq!(a.negated(), of(-ia, -10), "−{ma}·2^{ea}; {why}");
            assert_eq!(
                a.cmp(&b),
                ia.cmp(&ib),
                "{ma}·2^{ea} against {mb}·2^{eb}; {why}"
            );
            assert_eq!(a.sign(), ia.cmp(&0), "{ma}·2^{ea}; {why}");
            assert_eq!(a.scaled(3), of(ia, -7), "{ma}·2^{ea} · 8; {why}");
        }
    }

    /// **A cancellation rounding hides is decided exactly**:
    /// `(1 + 2⁻⁵³)·(1 − 2⁻⁵³) − 1` is `−2⁻¹⁰⁶`, which rounds to 0.
    #[test]
    fn a_cancellation_rounding_hides_is_decided_exactly() {
        let h = of(2f64.powi(-53));
        let one = of(1.0);
        let v = one.plus(&h).times(&one.minus(&h)).minus(&one);
        assert_eq!(v, Dyadic::from_parts(BigInt::from(-1), -106));
        assert_eq!(v.sign(), Ordering::Less);
    }

    /// Whether `x`, an `f64` end of a bound, is on its side of `v`.
    fn holds(lo: f64, v: &Dyadic, hi: f64) -> bool {
        let below = lo == f64::NEG_INFINITY || of(lo) <= *v;
        let above = hi == f64::INFINITY || *v <= of(hi);
        below && above
    }

    /// **Bounds enclose the exact value at every magnitude**, from the
    /// least subnormal squared to past `f64`'s range, exactly checked,
    /// and keep each range's width ([`Dyadic::bounds`]): the value itself
    /// where it is a double, one step in the normal range, three in the
    /// subnormal range, two between `2⁻¹⁰⁷⁵` and `2⁻¹⁰⁷⁴` and one below.
    /// Red with `scaled_toward` stepping outward on an exact subnormal, or
    /// not stepping on an inexact one.
    #[test]
    fn bounds_enclose_the_exact_value_at_every_magnitude() {
        let mut rng = test_utils::fuzz::start("dyadic-bounds");
        let mut values = Vec::new();
        for e in (-2200_i64..=1100).step_by(7) {
            for m in [1_i64, 3, 5, (1 << 53) - 1, (1 << 62) + 1, -7] {
                values.push(Dyadic::from_parts(BigInt::from(m), e));
            }
        }
        for _ in 0..test_utils::fuzz::scaled(500) {
            let m = BigInt::from(rng.next_u64()) * BigInt::from(rng.next_u64());
            let e = i64::try_from(rng.below(3400)).unwrap() - 2300;
            values.push(Dyadic::from_parts(m, e));
        }
        let least = of(f64::from_bits(1));
        values.push(least.times(&least));
        values.push(least.times(&least).negated());
        for v in &values {
            let (lo, hi) = v.bounds();
            let why = test_utils::fuzz::replay();
            assert!(holds(lo, v, hi), "{v:?}: [{lo:e}, {hi:e}]; {why}");
            let (m, e) = v.parts();
            if lo.is_finite() && hi.is_finite() && lo != hi {
                let at = |k: i64| Dyadic::from_parts(BigInt::from(1), k);
                let size = v.abs();
                let steps = if size >= at(-1022) {
                    1
                } else if size >= at(-1074) {
                    3
                } else if size > at(-1075) {
                    2
                } else {
                    1
                };
                let reach = (0..steps).fold(lo, |x, _| x.next_up());
                assert!(
                    reach >= hi,
                    "{m}·2^{e}: [{lo:e}, {hi:e}] wider than {steps} steps; {why}"
                );
                if size < at(-1074) {
                    assert!(
                        lo == 0.0 || hi == 0.0,
                        "{m}·2^{e}: [{lo:e}, {hi:e}] has a zero end below the least subnormal; {why}"
                    );
                }
                if let Some(x) = [lo, hi].into_iter().find(|x| of(*x) == *v) {
                    panic!("{m}·2^{e} is the double {x:e}, not a point bound; {why}");
                }
            }
        }
        // Just under the least subnormal, `3·2⁻¹⁰⁷⁶` reads two steps above
        // zero: the scaled value rounds to one step before stepping out.
        let under = Dyadic::from_parts(BigInt::from(3), -1076);
        let two_steps = f64::from_bits(2);
        assert_eq!(under.bounds(), (0.0, two_steps), "3·2⁻¹⁰⁷⁶");
        assert_eq!(under.negated().bounds(), (-two_steps, 0.0), "−3·2⁻¹⁰⁷⁶");
        assert_eq!(
            ratio(&under, &Dyadic::int(1)),
            (0.0, two_steps),
            "3·2⁻¹⁰⁷⁶ / 1"
        );
        // Exact values are point bounds, subnormal and largest included.
        for x in [
            3.0,
            -0.625,
            f64::from_bits(1),
            f64::from_bits(3),
            f64::MAX,
            f64::MIN_POSITIVE,
        ] {
            assert_eq!(of(x).bounds(), (x, x), "{x:e}");
        }
        // `2^127 + 1`: its top 64 bits are `2^63`, a double, so only the
        // bits dropped below them say the value is above it.
        let past = Dyadic::from_parts((BigInt::from(1) << 127) + 1, 0);
        let (lo, hi) = past.bounds();
        assert!(
            holds(lo, &past, hi) && lo < hi,
            "2^127 + 1: [{lo:e}, {hi:e}]"
        );
        // A value below the normal range whose bounds are three steps
        // wide (CAD_FUZZ_SEED=0x88d9de13c806fa22 drew it).
        let wide = Dyadic::from_parts(
            "56650999087015318759145393326080778642".parse().unwrap(),
            -1150,
        );
        let (lo, hi) = wide.bounds();
        assert!(holds(lo, &wide, hi), "[{lo:e}, {hi:e}]");
        assert_eq!(
            lo.next_up().next_up().next_up(),
            hi,
            "three steps: [{lo:e}, {hi:e}]"
        );
        // Under the subnormal range: (0, one step]; past the range, [MAX, ∞).
        let tiny = Dyadic::from_parts(BigInt::from(1), -1100);
        assert_eq!(tiny.bounds(), (0.0, f64::from_bits(1)));
        assert_eq!(tiny.negated().bounds(), (-f64::from_bits(1), 0.0));
        let huge = Dyadic::from_parts(BigInt::from(7), 2000);
        assert_eq!(huge.bounds(), (f64::MAX, f64::INFINITY));
    }

    /// **Ratio bounds enclose the exact quotient**: cross-multiplied
    /// exactly against drawn numerators and denominators across the
    /// magnitudes, a subnormal quotient, and one exact though both parts
    /// are under the range. Red with the remainder not making the
    /// quotient inexact.
    #[test]
    fn ratio_bounds_enclose_the_exact_quotient() {
        let mut rng = test_utils::fuzz::start("dyadic-ratio");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let num = Dyadic::from_parts(
                BigInt::from(rng.next_u64() >> 1) - BigInt::from(1u64 << 62),
                i64::try_from(rng.below(2400)).unwrap() - 1600,
            );
            let den = Dyadic::from_parts(
                BigInt::from(rng.next_u64() >> 1) + BigInt::from(1),
                i64::try_from(rng.below(2400)).unwrap() - 1600,
            );
            let (lo, hi) = ratio(&num, &den);
            let why = test_utils::fuzz::replay();
            let below = lo == f64::NEG_INFINITY || of(lo).times(&den) <= num;
            let above = hi == f64::INFINITY || num <= of(hi).times(&den);
            assert!(below && above, "{num:?} / {den:?}: [{lo:e}, {hi:e}]; {why}");
        }
        let d = |m: i64, e: i64| Dyadic::from_parts(BigInt::from(m), e);
        assert_eq!(ratio(&d(3, -1100), &d(3, 0)), (0.0, f64::from_bits(1)));
        let (lo, hi) = ratio(&d(1, 0), &d(3, 0));
        assert!(
            lo.next_up() == hi && lo <= 1.0 / 3.0 && 1.0 / 3.0 <= hi,
            "[{lo}, {hi}]"
        );
        // This quotient carried to 64 bits is a double and drops no bit,
        // so only its remainder says it is inexact.
        let (num, den) = (
            Dyadic::from_parts(BigInt::from(18_448_995_873_523_240_961_u128), 0),
            d(8193, 0),
        );
        let (lo, hi) = ratio(&num, &den);
        assert!(
            of(lo).times(&den) < num && num < of(hi).times(&den),
            "a quotient whose remainder alone is inexact: [{lo:e}, {hi:e}]"
        );
        let exact = ratio(&d(1, -1120), &d(1, -1100));
        assert_eq!(exact, (2f64.powi(-20), 2f64.powi(-20)));
    }

    /// **The exponent brackets its value**, at the least subnormal, the
    /// subnormal/normal seam and both ends, and a zero or a non-finite
    /// value has none. Red with a subnormal's top bit read as a normal's.
    #[test]
    fn the_exponent_brackets_its_value() {
        for x in [
            f64::from_bits(1),
            f64::from_bits(3),
            f64::MIN_POSITIVE / 2.0,
            f64::MIN_POSITIVE,
            0.75,
            1.0,
            1.0 - f64::EPSILON / 2.0,
            3.0,
            -3.0,
            f64::MAX,
        ] {
            let e = exponent(x).unwrap();
            let (lo, hi) = (
                Dyadic::from_parts(BigInt::from(1), i64::from(e)),
                Dyadic::from_parts(BigInt::from(1), i64::from(e) + 1),
            );
            let v = of(x).abs();
            assert!(lo <= v && v < hi, "{x:e}: exponent {e}");
        }
        for x in [0.0, -0.0, f64::NAN, f64::INFINITY] {
            assert_eq!(exponent(x), None, "{x}");
        }
    }

    /// **A zero has one representation**, whichever sign it was given
    /// and however it was reached. Red with the zero arm removed from
    /// `of`.
    #[test]
    fn a_zero_has_one_representation() {
        let zeros = [of(0.0), of(-0.0), of(1.0).minus(&of(1.0)), Dyadic::zero()];
        for z in &zeros {
            assert_eq!(z.sign(), Ordering::Equal);
            assert_eq!(*z, Dyadic::zero());
        }
        assert_eq!(of(0.0).parts(), Dyadic::zero().parts());
        assert_eq!(of(-0.0).parts(), Dyadic::zero().parts());
        assert_eq!(of_f32(-0.0).parts(), Dyadic::zero().parts());
    }
}
