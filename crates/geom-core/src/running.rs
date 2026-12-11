//! **Running error bounds** — a value carried with a first-order bound
//! on its accumulated rounding, for the meters that charge an
//! evaluation chain's own error rather than a fixed count of ulps of a
//! term bound.
//!
//! Each correctly rounded operation adds `u·|result|`, `u` the unit
//! roundoff ([`UNIT_ROUNDOFF`]), and carries its operands' bounds
//! through its partial derivatives; second-order terms (`u²` of the
//! same magnitudes) are dropped. A product of exact zeros, or a
//! subtraction that lands on an exact zero, therefore charges nothing,
//! which is what lets an axis-aligned chain report the zero error it
//! has. Each operation evaluates its value as the plain expression
//! does, so a shadowed value is bit-identical to the plain one.
//!
//! Several values' bounds are read as one by [`summed_bound`],
//! [`widest_bound`] and [`weighted_bound`]; each hands back the bound as
//! a bare scalar, which its caller then combines.
//!
//! It is a rounding ESTIMATE in the `f64` lane's sense, not an
//! enclosure: at `Interval` a [`Rounded`]'s value is already an enclosure
//! of the chain and its bound rides along as a second one.

use core::ops::{Add, Mul, Neg, Sub};

use crate::{Band, Decide, Real, Sign, Vec3};

/// The unit roundoff of `f64`, `u = 2⁻⁵³`: half an ulp of `1`, the
/// relative error bound of one correctly rounded operation.
pub const UNIT_ROUNDOFF: f64 = f64::EPSILON * 0.5;

/// How many half-ulps of a term bound a short evaluation chain is
/// charged ([`rounding_charge`]): a chain from the inputs — a
/// difference, a squared norm, a product, a sum of a few terms — whose
/// every rounding is half an ulp of a quantity the term bound dominates;
/// sixteen is that chain's count with room. A ROUNDING estimate, the `f64` lane's contract, not an
/// enclosure: the `Interval` lane carries its own.
pub const SHORT_CHAIN_ULPS: f64 = 16.0;

/// How many units of roundoff each component of a computed unit
/// direction, or of a point placed at a scale, carries
/// ([`direction_rounding`]): its evaluation and normalization, a few
/// correctly rounded operations each. A ROUNDING estimate, as
/// [`SHORT_CHAIN_ULPS`] is; its guard measures it against exact
/// arithmetic (`the_direction_charge_holds_a_normalized_directions_rounding`).
pub const DIRECTION_UNITS: f64 = 4.0;

/// **The rounding a computed direction or point carries at `scale`**:
/// [`DIRECTION_UNITS`] units of roundoff of it. A unit direction's
/// component is charged it at `scale = 1`; a point placed at a reach is
/// charged it at that reach. The one home of the charge.
#[must_use]
pub fn direction_rounding<T: Real>(scale: T) -> T {
    T::from_f64(DIRECTION_UNITS * UNIT_ROUNDOFF) * scale
}

/// The rounding charged against a term bound `terms`:
/// [`SHORT_CHAIN_ULPS`] half-ulps of it.
#[must_use]
pub fn rounding_charge<T: Real>(terms: T) -> T {
    T::from_f64(SHORT_CHAIN_ULPS * f64::EPSILON * 0.5) * terms
}

/// **A distance computed from coordinates no larger than `scale`, moved
/// toward zero by its rounding**: a short chain's charge
/// ([`rounding_charge`]) at that scale, and the distance read as
/// [`Rounded::toward_zero`] reads it. A distance that is zero to
/// rounding reads zero, and one decided past the band on it is the
/// exact distance's. For a reading whose chain stands far from the
/// origin: a point's nearest distance to a region holding it, which its
/// coordinates' rounding moves by about `u` of the point's own size.
#[must_use]
pub fn distance_toward_zero<T: Real>(distance: T, scale: T) -> T {
    Rounded::exact(distance)
        .with_charge(rounding_charge(scale))
        .toward_zero()
}

/// A value and a first-order bound on its accumulated rounding (module
/// docs).
#[derive(Debug, Clone, Copy)]
pub struct Rounded<T> {
    /// The value, bit-identical to the plain expression's.
    pub value: T,
    /// A first-order bound on `|value − exact|`, `exact` the same
    /// expression in real arithmetic on the same inputs.
    pub error: T,
}

impl<T: Real> Rounded<T> {
    /// An input taken as exact.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            error: T::zero(),
        }
    }

    fn charged(value: T, error: T) -> Self {
        Self {
            value,
            error: error + T::from_f64(UNIT_ROUNDOFF) * value.abs(),
        }
    }

    /// `self / d` for an EXACT divisor `d`.
    #[must_use]
    pub fn div_exact(self, d: T) -> Self {
        Self::charged(self.value / d, self.error / d.abs())
    }

    /// `self / d`: the quotient's share of each operand's bound, over
    /// the room `d` keeps from zero ([`Divisor`]).
    #[must_use]
    pub fn quotient(self, d: Divisor<T>) -> Self {
        let Divisor { d, room } = d;
        let value = self.value / d.value;
        Self {
            value,
            error: (self.error + value.abs() * d.error) / room
                + T::from_f64(UNIT_ROUNDOFF) * value.abs(),
        }
    }

    /// `self²`, as `self.value.powi(2)` (the tight square).
    #[must_use]
    pub fn square(self) -> Self {
        Self::charged(
            self.value.powi(2),
            T::from_f64(2.0) * self.value.abs() * self.error,
        )
    }

    /// `|self|`, as `self.value.abs()`: exact, and `|·|` is 1-Lipschitz,
    /// so the bound is unchanged.
    #[must_use]
    pub fn abs(self) -> Self {
        Self {
            value: self.value.abs(),
            error: self.error,
        }
    }

    /// `2·self`, as `2 * self.value`: exact where it does not overflow,
    /// so twice the bound and nothing charged.
    #[must_use]
    pub fn doubled(self) -> Self {
        let two = T::lit(crate::lit!(2.0));
        Self {
            value: two * self.value,
            error: two * self.error,
        }
    }

    /// `√(a² + b²)`, as `(a.powi(2) + b.powi(2)).sqrt()`. The norm is
    /// 1-Lipschitz in each argument, and its own evaluation (two
    /// squares, a sum of non-negatives, a square root) is off by at most
    /// `2u` of the result — a bound with no division, so it holds at
    /// the origin.
    #[must_use]
    pub fn hypot(self, o: Self) -> Self {
        let value = (self.value.powi(2) + o.value.powi(2)).sqrt();
        Self {
            value,
            error: self.error + o.error + T::from_f64(2.0 * UNIT_ROUNDOFF) * value,
        }
    }

    /// `√self`, as `self.value.sqrt()`. Two bounds hold on the operand's
    /// share, `δ/(2√x)` (first order) and `√δ` (`|√a − √b| ≤ √|a − b|`,
    /// which holds at the origin), and the smaller is taken; the root's
    /// own rounding adds `u` of the result.
    #[must_use]
    pub fn sqrt(self) -> Self {
        let value = self.value.sqrt();
        let share = (self.error / (T::from_f64(2.0) * value)).min(self.error.sqrt());
        Self::charged(value, share)
    }

    /// `when_le` where `decision ≤ 0`, else `when_gt`: [`Real::select_le_zero`]
    /// on the value and the bound alike.
    #[must_use]
    pub fn select_le_zero(decision: T, when_le: Self, when_gt: Self) -> Self {
        Self {
            value: decision.select_le_zero(when_le.value, when_gt.value),
            error: decision.select_le_zero(when_le.error, when_gt.error),
        }
    }

    /// An upper bound on `|exact|`: the magnitude plus the bound.
    #[must_use]
    pub fn magnitude(self) -> T {
        self.value.abs() + self.error
    }

    /// A lower bound on `|exact|`: the magnitude less the bound, at
    /// least zero.
    #[must_use]
    pub fn room(self) -> T {
        (self.value.abs() - self.error).max(T::zero())
    }

    /// The lower end of the enclosure `value ± error`, signed. At `f64`
    /// it is a first-order estimate of a lower bound on the exact value,
    /// as the bound is, and its own subtraction rounds to nearest; at
    /// `Interval` it is an enclosure of one.
    #[must_use]
    pub fn lower_end(self) -> T {
        self.value - self.error
    }

    /// The upper end of the enclosure `value ± error`, signed, read as
    /// [`Rounded::lower_end`] is at each scalar.
    #[must_use]
    pub fn upper_end(self) -> T {
        self.value + self.error
    }

    /// This value with `charge` added to its bound: a further bound on
    /// its distance from what the caller reads it as, beside its own
    /// rounding. A charge is a size, so its magnitude is what is added:
    /// a bound only ever grows here.
    #[must_use]
    pub fn with_charge(self, charge: T) -> Self {
        Self {
            value: self.value,
            error: self.error + charge.abs(),
        }
    }

    /// The value moved toward zero by its bound, and no further: the
    /// [`Rounded::room`] with the value's sign, zero where the bound
    /// holds zero. A sign decided on it is the exact value's.
    #[must_use]
    pub fn toward_zero(self) -> T {
        let room = self.room();
        self.value.select_le_zero(T::zero() - room, room)
    }
}

impl<T: Decide> Rounded<T> {
    /// This value as a divisor, where its [`Rounded::room`] is positive:
    /// the enclosure `value ± error` lies wholly off zero, read as an
    /// enclosure's sign is ([`Band::enclosure_sign`]). `None` where it
    /// does not, since there the exact value may be zero and a quotient
    /// by it bounds nothing.
    ///
    /// A `None` picks the caller's answer, so the read is a logged
    /// decision under the caller's `name` ([`crate::k_stats::decide`]).
    /// An undecided room is recorded in the verdict log and read as
    /// `None`: the caller still picks its answer, and nothing refuses.
    #[must_use]
    pub fn divisor(self, name: &'static str) -> Option<Divisor<T>> {
        let room = self.room();
        let clear =
            crate::k_stats::decide(name, crate::Margin::sign_of(room), Band::enclosure_sign())
                .is_ok_and(|sign| sign == Sign::Positive);
        clear.then_some(Divisor { d: self, room })
    }
}

/// A [`Rounded`] value whose magnitude is past its own bound by `room`,
/// so its exact value is not zero: the one argument
/// [`Rounded::quotient`] divides by. Built only by
/// [`Rounded::divisor`].
#[derive(Debug, Clone, Copy)]
pub struct Divisor<T> {
    d: Rounded<T>,
    room: T,
}

impl<T: Real> Add for Rounded<T> {
    type Output = Self;

    fn add(self, o: Self) -> Self {
        Self::charged(self.value + o.value, self.error + o.error)
    }
}

impl<T: Real> Sub for Rounded<T> {
    type Output = Self;

    fn sub(self, o: Self) -> Self {
        Self::charged(self.value - o.value, self.error + o.error)
    }
}

impl<T: Real> Neg for Rounded<T> {
    type Output = Self;

    /// The plain `−value`, exact (a zero's sign flips with it, as the
    /// plain negation's does): the bound is unchanged.
    fn neg(self) -> Self {
        Self {
            value: -self.value,
            error: self.error,
        }
    }
}

impl<T: Real> Mul for Rounded<T> {
    type Output = Self;

    fn mul(self, o: Self) -> Self {
        Self::charged(
            self.value * o.value,
            self.value.abs() * o.error + o.value.abs() * self.error,
        )
    }
}

/// The components of an exact vector.
pub fn exact_vec<T: Real>(v: Vec3<T>) -> [Rounded<T>; 3] {
    [v.x, v.y, v.z].map(Rounded::exact)
}

/// [`Vec3::dot`]'s order, with its running bound.
pub fn dot<T: Real>(a: [Rounded<T>; 3], b: [Rounded<T>; 3]) -> Rounded<T> {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// [`Vec3::cross`]'s order, with its running bound.
pub fn cross<T: Real>(a: [Rounded<T>; 3], b: [Rounded<T>; 3]) -> [Rounded<T>; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// **One bound for several values at once, summed**: `Σ errorᵢ`. It
/// bounds `Σ |valueᵢ − exactᵢ|`, so how far their sum moves with their
/// errors, and a vector's distance from its exact counterpart in any
/// norm up to the sum of its components' magnitudes (the Euclidean
/// among them). The sum is not formed here, so its own rounding is not
/// in it. Each bound is read as stored: a negative one (which no door of
/// this module stores) subtracts.
#[must_use]
pub fn summed_bound<T: Real>(values: impl IntoIterator<Item = Rounded<T>>) -> T {
    values.into_iter().fold(T::zero(), |sum, r| sum + r.error)
}

/// **One bound for several values at once, the widest**: the largest of
/// their bounds, so each value lies within it of its exact counterpart.
/// A NaN bound reads NaN ([`Real::max`]); no values read zero.
#[must_use]
pub fn widest_bound<T: Real>(values: impl IntoIterator<Item = Rounded<T>>) -> T {
    values
        .into_iter()
        .fold(T::zero(), |widest, r| widest.max(r.error))
}

/// **What the operands' bounds move a weighted sum by**, `Σ kᵢ·xᵢ` for
/// weights `kᵢ` taken as exact: `Σ |kᵢ|·errorᵢ`, the first-order share
/// of the operands' errors. The sum itself is not formed, so no rounding
/// of its own is charged: this bounds how far its exact value at the
/// computed operands lies from its exact value at the exact ones.
#[must_use]
pub fn weighted_bound<T: Real, const N: usize>(terms: [(T, Rounded<T>); N]) -> T {
    terms
        .into_iter()
        .fold(T::zero(), |sum, (k, r)| sum + k.abs() * r.error)
}

/// `|v|² − 1` for an EXACT vector `v`, pivoted on its largest component
/// `m` as `(m − 1)(m + 1) + (the other two squares)`: a unit axis
/// vector then evaluates with no charge at all, where `Σvᵢ² − 1` would
/// charge three roundings of `1`.
pub fn unit_defect<T: Real>(v: Vec3<T>) -> Rounded<T> {
    let one = Rounded::exact(T::one());
    let [x, y, z] = exact_vec(v);
    let pivoted = |m: Rounded<T>, a: Rounded<T>, b: Rounded<T>| {
        (m - one) * (m + one) + (a.square() + b.square())
    };
    let (ax, ay, az) = (v.x.abs(), v.y.abs(), v.z.abs());
    let on_xy = Rounded::select_le_zero(ax - ay, pivoted(y, x, z), pivoted(x, y, z));
    Rounded::select_le_zero(ax.max(ay) - az, pivoted(z, x, y), on_xy)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **[`DIRECTION_UNITS`]'s guard.** A unit direction computed by
    /// `Vec3::normalize` from exact inputs is off the true one by at most
    /// `DIRECTION_UNITS·u` in each component: its norm (three squares, two
    /// sums, a root) and its division round a few times each. Read
    /// exactly, `c² · Σ vⱼ² − vᵢ²` for each computed component `c` is the
    /// error times `(c + t)·Σ vⱼ²`, `t` the true component, so the error is
    /// that expansion over `2|c|·Σ vⱼ²` to first order. Over directions of
    /// every octant and scale, the worst stays under the charge, and is
    /// more than one `u`: the charge is neither short nor vacuous.
    #[test]
    fn the_direction_charge_holds_a_normalized_directions_rounding() {
        use crate::exact::Expansion;
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[allow(clippy::cast_precision_loss)]
            let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
            2.0 * x - 1.0
        };
        let mut worst = 0.0f64;
        for k in 0..20_000 {
            let scale = [1e-3, 1.0, 1e3][k % 3];
            let v = Vec3::new(next() * scale, next() * scale, next() * scale);
            if v.norm() < 1e-2 * scale {
                continue;
            }
            let c = v.normalize();
            let sum = [v.x, v.y, v.z].iter().fold(0.0, |s, &x| s + x * x);
            for (ci, vi) in [(c.x, v.x), (c.y, v.y), (c.z, v.z)] {
                if ci.abs() < 1e-3 {
                    continue;
                }
                let mut e = Expansion::default();
                let square = Expansion::product(ci, ci);
                for vj in [v.x, v.y, v.z] {
                    e.add_expansion(&square.scaled(vj).scaled(vj));
                }
                e.add_expansion(&Expansion::product(vi, vi).negated());
                let residual: f64 = e.components().iter().sum();
                worst = worst.max(residual.abs() / (2.0 * ci.abs() * sum) / UNIT_ROUNDOFF);
            }
        }
        assert!(
            worst <= DIRECTION_UNITS,
            "a normalized component off by {worst} u, past the charge's {DIRECTION_UNITS}"
        );
        assert!(
            worst > 1.0,
            "the worst is {worst} u: the charge would be vacuous"
        );
    }

    /// **A divisor within its own rounding of zero divides nothing.** The
    /// vertex-section sine at a torus saddle reads `2e-16 ± 8.9e-16`:
    /// its exact value may be zero, so it is no divisor, and neither is
    /// an exact zero or a value exactly at its bound. Clear of its
    /// bound, the quotient's bound covers both operands' over the room
    /// left: `(1 ± 0) / (2 ± 1)` is `0.5` within `0.5 / 1` and a rounding.
    #[test]
    fn a_divisor_must_clear_its_own_bound() {
        let at = |value: f64, error: f64| Rounded { value, error };
        for (d, label) in [
            (at(2e-16, 8.881_784_197_001_252e-16), "inside its bound"),
            (at(0.0, 8.881_784_197_001_252e-16), "zero with a bound"),
            (at(0.0, 0.0), "an exact zero"),
            (at(-0.25, 0.25), "exactly at its bound"),
        ] {
            assert!(
                d.divisor("running_test_divisor").is_none(),
                "{label}: {d:?} is no divisor"
            );
        }
        let q = at(1.0, 0.0).quotient(at(2.0, 1.0).divisor("running_test_divisor").unwrap());
        assert_eq!(q.value, 0.5, "the value is the plain quotient's");
        assert!(
            (q.error - (0.5 + 0.5 * UNIT_ROUNDOFF)).abs() <= f64::EPSILON,
            "the bound is the operands' share over the room: {q:?}"
        );
        assert!(
            at(-3.0, 1.0).divisor("running_test_divisor").is_some(),
            "a negative divisor clear of its bound"
        );
    }

    /// **The enclosure's ends hold the exact value, on its two sides.**
    /// `0.1 + 0.2` rounds up past the exact sum of its stored operands
    /// (read exactly as an expansion): the lower end lies below the
    /// exact sum and the upper end above it, both strictly, and so do
    /// the negation's ends about the negated sum. A charge widens both
    /// ends by itself, and leaves the value.
    #[test]
    fn the_enclosure_ends_hold_the_exact_value() {
        use crate::exact::Expansion;
        let r = Rounded::exact(0.1_f64) + Rounded::exact(0.2);
        let mut sum = Expansion::default();
        sum.add_expansion(&Expansion::product(0.1, 1.0));
        sum.add_expansion(&Expansion::product(0.2, 1.0));
        let exact = |x: f64| {
            let mut d = sum.clone();
            d.add_expansion(&Expansion::product(x, 1.0).negated());
            d.components().iter().sum::<f64>()
        };
        assert!(exact(r.value) < 0.0, "the fixture rounds up: {r:?}");
        assert!(
            exact(r.lower_end()) > 0.0,
            "the lower end {} is below the exact sum",
            r.lower_end()
        );
        assert!(
            exact(r.upper_end()) < 0.0,
            "the upper end {} is above the exact sum",
            r.upper_end()
        );
        let n = -r;
        assert_eq!(n.error, r.error, "negation is exact");
        assert!(
            n.lower_end() < -r.value && -r.value < n.upper_end() && n.upper_end() == -r.lower_end(),
            "the negation's ends are the ends negated: {n:?}"
        );
        let w = r.with_charge(0.25);
        assert_eq!(w.value, r.value, "a charge leaves the value");
        assert_eq!(
            (w.lower_end(), w.upper_end()),
            (r.value - (r.error + 0.25), r.value + (r.error + 0.25)),
            "a charge widens both ends by itself"
        );
        assert_eq!(
            r.with_charge(-0.25).error,
            w.error,
            "a negative charge widens as its size does, never shrinks"
        );
    }

    /// **An axis-aligned chain reports no error; a rounded one reports
    /// at least its rounding.** The unit defect of `ẑ` is exactly zero
    /// with a zero bound. For `(0.6, 0.8, 0)`, whose squares round, the
    /// bound covers the gap between the `f64` value and the exact
    /// defect `0.6² + 0.8² − 1` of the stored (rounded) components,
    /// evaluated here in exact dyadic arithmetic on the bits.
    #[test]
    fn the_bound_is_zero_on_exact_chains_and_covers_rounded_ones() {
        let z = unit_defect(Vec3::new(0.0, 0.0, 1.0));
        assert_eq!((z.value, z.error), (0.0, 0.0), "ẑ's defect is exact");
        let neg = unit_defect(Vec3::new(0.0, -1.0, 0.0));
        assert_eq!((neg.value, neg.error), (0.0, 0.0), "−ŷ's defect is exact");
        let (a, b) = (0.6_f64, 0.8_f64);
        let d = unit_defect(Vec3::new(a, b, 0.0));
        // Exact: a = ma·2^ea, b likewise; a² + b² − 1 over 2^(2·min e).
        let exact = |x: f64| {
            let bits = x.to_bits();
            let e = i64::try_from((bits >> 52) & 0x7ff).unwrap() - 1075;
            let m = i128::from((bits & ((1 << 52) - 1)) | (1 << 52));
            (m, e)
        };
        let ((ma, ea), (mb, eb)) = (exact(a), exact(b));
        assert_eq!(ea, eb, "the fixture's components share an exponent");
        let scale = -2 * ea; // the squares are m²·2^(2e); 1 is 2^scale·2^(2e)
        let num = ma * ma + mb * mb - (1_i128 << scale);
        let exact_defect = num as f64 * 2f64.powi(i32::try_from(2 * ea).unwrap());
        assert!(
            (d.value - exact_defect).abs() <= d.error && d.error > 0.0,
            "(0.6, 0.8): f64 defect {} ± {} against the exact {exact_defect}",
            d.value,
            d.error
        );
    }

    /// `0.1 + 0.2 − 0.3` computed, beside its exact value on the stored
    /// operands: a value of `5.6e-17` whose exact counterpart is half of
    /// it, so its bound is most of what it carries.
    fn cancelled() -> (Rounded<f64>, crate::exact::Expansion) {
        use crate::exact::Expansion;
        let got = Rounded::exact(0.1) + Rounded::exact(0.2) - Rounded::exact(0.3);
        let mut exact = Expansion::product(0.1, 1.0);
        exact.add_expansion(&Expansion::product(0.2, 1.0));
        exact.add_expansion(&Expansion::product(0.3, 1.0).negated());
        (got, exact)
    }

    /// `|got − exact|`, read exactly.
    fn gap(got: f64, exact: &crate::exact::Expansion) -> f64 {
        let mut d = exact.clone();
        d.add(-got);
        d.components().iter().sum::<f64>().abs()
    }

    /// **A doubled value carries its bound doubled, and an absolute value
    /// keeps its bound.** The cancelled sum doubled is twice its value and
    /// twice its bound, to the bit, and its drift from the exact sum
    /// doubled stays inside that bound, which the drift alone passes. `|x|`
    /// is `x`'s magnitude with `x`'s bound.
    #[test]
    fn a_doubled_value_carries_its_bound_doubled() {
        let (x, exact) = cancelled();
        let doubled = x.doubled();
        assert_eq!(
            (doubled.value, doubled.error),
            (2.0 * x.value, 2.0 * x.error),
            "a doubling is exact: twice the value, twice the bound, nothing charged"
        );
        assert!(
            gap(doubled.value, &exact.scaled(2.0)) > x.error
                && gap(doubled.value, &exact.scaled(2.0)) <= doubled.error,
            "the doubled drift passes the undoubled bound and stays inside its own: {doubled:?}"
        );
        let negative = (-x).abs();
        assert_eq!(
            (negative.value, negative.error),
            (x.value, x.error),
            "|−x| is x's magnitude, with x's bound"
        );
    }

    /// **The bounds several values share.** Over `0.25`, `1` and `0.5`:
    /// summed, `1.75`, which holds three drifts of one sign where the
    /// greatest alone would not; the widest, `1`, which each lies
    /// within; a NaN bound reads NaN; no values read zero.
    #[test]
    fn several_bounds_read_as_one() {
        let at = |value: f64, error: f64| Rounded { value, error };
        let three = [at(1.0, 0.25), at(-2.0, 1.0), at(0.0, 0.5)];
        assert_eq!(summed_bound(three), 1.75, "summed");
        assert_eq!(widest_bound(three), 1.0, "the widest");
        assert_eq!(
            widest_bound([at(0.0, 2.0), at(0.0, 1.0)]),
            2.0,
            "the widest first"
        );
        assert!(
            widest_bound([at(0.0, f64::NAN), at(0.0, 1.0)]).is_nan()
                && widest_bound([at(0.0, 1.0), at(0.0, f64::NAN)]).is_nan(),
            "a NaN bound reads NaN wherever it stands"
        );
        assert_eq!(
            (summed_bound::<f64>([]), widest_bound::<f64>([])),
            (0.0, 0.0),
            "no values, no bound"
        );
    }

    /// **A weighted sum's share of its operands' bounds.** At weights
    /// `0.75` and `−0.25` on bounds `0.5` and `2`: `0.875`, each weight's
    /// magnitude. Against exact arithmetic, `0.75·x − 0.25·y` over two
    /// cancelled sums lies within it of the same at their exact values.
    #[test]
    fn a_weighted_sum_moves_by_its_weighted_bounds() {
        let at = |value: f64, error: f64| Rounded { value, error };
        assert_eq!(
            weighted_bound([(0.75, at(1.0, 0.5)), (-0.25, at(1.0, 2.0))]),
            0.875,
            "each weight's magnitude times its bound"
        );
        let (x, ex) = cancelled();
        let y = x * Rounded::exact(-3.0);
        let mut exact = ex.scaled(0.75);
        exact.add_expansion(&ex.scaled(-3.0).scaled(-0.25));
        let mut formed = crate::exact::Expansion::product(x.value, 0.75);
        formed.add_expansion(&crate::exact::Expansion::product(y.value, -0.25));
        let moved: f64 = {
            let mut d = formed;
            d.add_expansion(&exact.negated());
            d.components().iter().sum::<f64>().abs()
        };
        let bound = weighted_bound([(0.75, x), (-0.25, y)]);
        assert!(
            moved > 0.0 && moved <= bound,
            "the operands' drift moves the sum by {moved}, past {bound}"
        );
    }

    /// **A negation is the plain one, to the bit.** `−(+0)` is `−0` and
    /// `−(−0)` is `+0`, as the plain `-x` reads them, so a shadowed value
    /// stays bit-identical through it; the bound is unchanged.
    #[test]
    fn a_negation_is_the_plain_negation_to_the_bit() {
        for x in [0.0f64, -0.0, 0.3, -2.5] {
            let got = -Rounded {
                value: x,
                error: 0.25,
            };
            assert_eq!(
                (got.value.to_bits(), got.error),
                ((-x).to_bits(), 0.25),
                "−{x:?} reads {:?}",
                got.value
            );
        }
    }
}
