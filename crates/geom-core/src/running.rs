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
//! It is a rounding ESTIMATE in the `f64` lane's sense, not an
//! enclosure: at `Interval` a [`Rounded`]'s value is already an enclosure
//! of the chain and its bound rides along as a second one. A [`Tracked`]
//! value carries the same arithmetic for a value at any scalar, on an
//! `f64` shadow of its value channel, and charges nothing at an
//! enclosure.

use core::ops::{Add, Mul, Neg, Sub};

use crate::spline::SpanLocate;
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

    /// `k·self` for a constant factor `k`, as `T::lit(k) * self.value`:
    /// the bound scaled by `|k|`, and the product's own rounding,
    /// `u·|k·value|`, charged unless `k` is a normal power of two, whose
    /// product is exact where it is normal (as [`Rounded::step`]'s).
    #[must_use]
    pub fn scaled(self, k: crate::Lit) -> Self {
        let factor = T::lit(k);
        let value = factor * self.value;
        let error = factor.abs() * self.error;
        if power_of_two(k.get()) {
            Self { value, error }
        } else {
            Self::charged(value, error)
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

    /// Exact: the bound is unchanged.
    fn neg(self) -> Self {
        Self {
            value: T::zero() - self.value,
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

impl Rounded<f64> {
    /// **One blend `self + (y − self)·t`**, as
    /// [`SpanLocate::homogeneous_step`] evaluates it at `f64`: the
    /// difference, its product by `t` and the sum, each rounded, no fused
    /// multiply-add. The step is affine in its operands, so its first-order
    /// share of their bounds is `|1 − t|·e_self + |t|·e_y + |y − self|·e_t`,
    /// and its own roundings add `u·|y − self|·|t|` (the difference's,
    /// through the product), `u·|(y − self)·t|` (the product's, none where
    /// `t` is a normal power of two and the product does not underflow,
    /// since that product is exact) and `u·|result|` (the sum's). Sharper
    /// than the same step through [`Sub`], [`Mul`] and [`Add`], which
    /// charge `self`'s bound twice (`1 + |t|`, not `1 − t`).
    ///
    /// The bound is first order, as the module's: the products of two
    /// bounds, `e_t·(e_self + e_y)` and `u·|y − self|·e_t`, are dropped.
    /// They show where every first-order share vanishes: at `t = 1`
    /// carrying a bound, from an operand `0 ± e` to an exact `0`, the
    /// bound reads zero against an error of `e·e_t`.
    #[must_use]
    pub fn step(self, y: Self, t: Self) -> Self {
        let d = y.value - self.value;
        let p = d * t.value;
        let value = self.value + p;
        let product = if power_of_two(t.value) { 0.0 } else { p.abs() };
        Self {
            value,
            error: (1.0 - t.value).abs() * self.error
                + t.value.abs() * y.error
                + d.abs() * t.error
                + UNIT_ROUNDOFF * (d.abs() * t.value.abs() + product + value.abs()),
        }
    }

    /// **A ratio of two differences of exact values**, `(a − b)/(c − d)`,
    /// formed by the caller in `f64` as one quotient of two differences:
    /// three roundings of it, `3u·|t|`, the first-order bound of those
    /// three operations. It takes the caller's word for how `t` was
    /// formed: a ratio formed otherwise (a reciprocal of one, a ratio of
    /// rounded operands) owes more, and a fraction that is exact by
    /// construction (a halving's `½`) is [`Rounded::exact`].
    #[must_use]
    pub fn ratio(t: f64) -> Self {
        Self {
            value: t,
            error: 3.0 * UNIT_ROUNDOFF * t.abs(),
        }
    }

    /// **The ends of `value ± error`, rounded outward**: the enclosure
    /// `value + [−error, error]` in [`crate::Interval`]'s own arithmetic,
    /// the home of directed rounding, so the pair holds every value within
    /// the bound of the value, where [`Rounded::lower_end`] and
    /// [`Rounded::upper_end`] each round to nearest.
    #[must_use]
    pub fn outward_ends(self) -> (f64, f64) {
        use crate::Bounds;
        let e = self.error.abs();
        let r = crate::Interval::from_bounds(self.value, self.value)
            + crate::Interval::from_bounds(-e, e);
        (r.lo(), r.hi())
    }
}

/// Whether `x` is a normal power of two, so a product by it is exact
/// where the product is normal (an underflow is not charged here, as
/// nowhere in this module).
fn power_of_two(x: f64) -> bool {
    x.is_normal() && x.to_bits() & ((1 << 52) - 1) == 0
}

/// **A homogeneous point out of homogeneous form**, the weight its last
/// channel: each coordinate `h_c / w` with its bound,
/// `(e_c + |h_c / w|·e_w)/(|w| − e_w) + u·|h_c / w|` ([`Rounded::quotient`]),
/// and the weight's channel the exact `1`. `None` where the weight's
/// bound reaches it ([`Rounded::divisor`], under `name`): there the exact
/// weight may be zero and no bound holds. The guard is on the weight's
/// magnitude: a negative weight clear of its bound reads a point, and a
/// reader that needs the weight's sign (a convex hull) asks it itself.
#[must_use]
pub fn dehomogenized<const N: usize>(
    h: [Rounded<f64>; N],
    name: &'static str,
) -> Option<[Rounded<f64>; N]> {
    let w = h.last()?.divisor(name)?;
    Some(core::array::from_fn(|c| {
        if c + 1 == N {
            Rounded::exact(1.0)
        } else {
            h[c].quotient(w)
        }
    }))
}

/// **A value at any scalar beside its shadow**: the value at `T`, and a
/// [`Rounded<f64>`] holding its value channel's middle and that channel's
/// rounding. Every door is the shadow's [`Rounded`] door beside the
/// value's own operation, so the arithmetic is `Rounded`'s alone. The
/// bound is a size, so it is an `f64` at every scalar, and it means one
/// thing at each:
///
/// - at `f64` (and the `Probe` that records it), a first-order bound on
///   `|value − exact|`, a [`Rounded<f64>`]'s;
/// - at `Interval`, zero: the value is an enclosure that holds the exact
///   value already, and its arithmetic charges nothing here;
/// - at `Dual`, the value channel's bound at the value's own witness (its
///   `f64`'s, or zero over `Interval`); the tangent is not charged;
/// - at `Sym`, its value channel's, at its base's witness: a `Sym<f64>`
///   evaluates as the `f64` it wraps, a `Sym<Interval>` as the enclosure.
///
/// The shadow is charged only where the scalar's comparison is a
/// measurement ([`Witness::Inexact`](crate::Witness::Inexact)), so at an
/// enclosure its bound is zero by construction: the fields are private,
/// and the one constructor sets the shadow's value to the value channel's
/// middle and its bound to zero where the scalar does not measure. At a
/// measuring scalar the shadow door's own `f64` value is that channel's.
#[derive(Debug, Clone, Copy)]
pub struct Tracked<T> {
    value: T,
    shadow: Rounded<f64>,
}

impl<T: SpanLocate> Tracked<T> {
    /// Whether this scalar's arithmetic rounds uncharged, so its shadow
    /// carries a bound.
    fn tracks() -> bool {
        T::WITNESS == crate::Witness::Inexact
    }

    /// The middle of a value channel's bracket; NaN for the poison.
    fn middle(value: T) -> f64 {
        value
            .structure_bracket()
            .map_or(f64::NAN, crate::bracket_mid)
    }

    /// The one constructor: `value` beside the shadow `door` charges, read
    /// only where the scalar measures.
    fn of(value: T, door: impl FnOnce() -> Rounded<f64>) -> Self {
        let error = if Self::tracks() { door().error } else { 0.0 };
        Self {
            value,
            shadow: Rounded {
                value: Self::middle(value),
                error,
            },
        }
    }

    /// An input taken as exact.
    pub fn exact(value: T) -> Self {
        Self::of(value, || Rounded::exact(Self::middle(value)))
    }

    /// A ratio of two differences of exact values formed at `T` by the
    /// caller, its shadow [`Rounded::ratio`] (which says what it charges
    /// and what it assumes).
    pub fn ratio(value: T) -> Self {
        Self::of(value, || Rounded::ratio(Self::middle(value)))
    }

    /// **A value the caller placed at `T` from an `f64` it formed**,
    /// beside what that `f64` owes: `rounding.value` is the `f64` the
    /// caller's place step entered as `value`, and `rounding`'s bound
    /// becomes the shadow's where the scalar measures. The caller vouches
    /// for the bound, as it does at [`Rounded::exact`] (a fraction exact by
    /// construction) and [`Rounded::ratio`] (one quotient of two
    /// differences of exact values); the pairing it does not vouch for is
    /// checked: `value`'s bracket must hold `rounding.value`, or this
    /// panics, so a bound is never paired with another number. Public
    /// because the two cell walks that place a fraction are in two crates
    /// (`geom_brep`'s spline incidence and `topo`'s spline trim).
    pub fn placed(value: T, rounding: Rounded<f64>) -> Self {
        let held = value
            .structure_bracket()
            .is_some_and(|(lo, hi)| lo <= rounding.value && rounding.value <= hi);
        assert!(
            held,
            "Tracked::placed: the value placed is not the f64 its rounding is for ({rounding:?})"
        );
        Self::of(value, || rounding)
    }

    /// The value.
    pub fn value(self) -> T {
        self.value
    }

    /// The bound on the value channel's rounding (type docs); zero at an
    /// enclosure.
    pub fn rounding(self) -> f64 {
        self.shadow.error
    }

    /// **[`box_drift`] of points at `T`**, read on their shadows: zero at
    /// an enclosure, where nothing is charged.
    pub fn box_drift<const N: usize>(points: impl IntoIterator<Item = [Self; N]>) -> [f64; N] {
        box_drift(points.into_iter().map(|p| p.map(|c| c.shadow)))
    }

    /// **[`Rounded::step`] at `T`**: the value by
    /// [`SpanLocate::homogeneous_step`], the shadow by the `f64` step.
    #[must_use]
    pub fn step(self, y: Self, t: Self) -> Self {
        Self::of(T::homogeneous_step(self.value, y.value, t.value), || {
            self.shadow.step(y.shadow, t.shadow)
        })
    }

    /// **A homogeneous point out of homogeneous form** at `T`: each
    /// coordinate's value `h_c / w` at `T`, its shadow [`dehomogenized`]'s,
    /// and the weight's channel the exact `1`. `None` where the weight's
    /// bound reaches it; at an enclosure, where nothing is charged, never.
    #[must_use]
    pub fn dehomogenized<const N: usize>(h: [Self; N], name: &'static str) -> Option<[Self; N]> {
        let w = h.last()?.value;
        let shadows = if Self::tracks() {
            Some(dehomogenized(h.map(|c| c.shadow), name)?)
        } else {
            None
        };
        Some(core::array::from_fn(|c| {
            let value = if c + 1 == N { T::one() } else { h[c].value / w };
            Self::of(value, || shadows.map_or(Rounded::exact(0.0), |s| s[c]))
        }))
    }

    /// **This value read in `f64`**: its value channel's middle, with a
    /// bound on its distance from every member of the value's bracket: its
    /// rounding, and the larger of the middle's reaches to the two ends,
    /// each a difference charged its own rounding (a whole ulp at an
    /// enclosure one ulp wide, whose middle rounds onto an end; nothing at
    /// `f64`). First order, as the module's bounds are. The poison reads
    /// NaN.
    #[must_use]
    pub fn at_middle(self) -> Rounded<f64> {
        let Some((lo, hi)) = self.value.structure_bracket() else {
            return Rounded {
                value: f64::NAN,
                error: f64::NAN,
            };
        };
        let mid = crate::bracket_mid((lo, hi));
        let reach = |end: f64| (Rounded::exact(end) - Rounded::exact(mid)).magnitude();
        Rounded {
            value: mid,
            error: self.shadow.error + reach(hi).max(reach(lo)),
        }
    }
}

impl<T: SpanLocate> Sub for Tracked<T> {
    type Output = Self;

    fn sub(self, o: Self) -> Self {
        Self::of(self.value - o.value, || self.shadow - o.shadow)
    }
}

impl<T: SpanLocate> Mul for Tracked<T> {
    type Output = Self;

    fn mul(self, o: Self) -> Self {
        Self::of(self.value * o.value, || self.shadow * o.shadow)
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
/// bounds `Σ |valueᵢ − exactᵢ|`, so the error of their sum, and a
/// vector's distance from its exact counterpart in any norm up to the
/// sum of its components' magnitudes (the Euclidean among them).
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

/// **How far the box of several computed points can lie from the exact
/// points' box**, per channel: the widest bound among the points'
/// coordinates in it ([`widest_bound`]), so each side of the box moves
/// by at most its channel's. A NaN bound reads NaN in its channel.
#[must_use]
pub fn box_drift<T: Real, const N: usize>(
    points: impl IntoIterator<Item = [Rounded<T>; N]>,
) -> [T; N] {
    points.into_iter().fold([T::zero(); N], |widest, p| {
        core::array::from_fn(|c| widest[c].max(p[c].error))
    })
}

/// **A bound on a vector's Euclidean length from bounds on its
/// components**, `√(Σ bᵢ²)`: a point moved by at most `bᵢ` along each
/// axis moves by at most this. Of a [`box_drift`], how far the box can
/// move as a set.
#[must_use]
pub fn euclidean<T: Real, const N: usize>(bounds: [T; N]) -> T {
    bounds
        .into_iter()
        .fold(T::zero(), |sum, b| sum + b.powi(2))
        .sqrt()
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

    /// A value with its exact counterpart, an expansion, for the rows
    /// that judge a bound against exact arithmetic.
    #[derive(Clone)]
    struct Judged {
        got: Rounded<f64>,
        exact: crate::exact::Expansion,
    }

    impl Judged {
        fn exact(x: f64) -> Self {
            Self {
                got: Rounded::exact(x),
                exact: crate::exact::Expansion::product(x, 1.0),
            }
        }

        /// `self + (y − self)·t` for an exact `t`, both ways.
        fn step(&self, y: &Self, t: f64) -> Self {
            let mut exact = self.exact.clone();
            exact.add_expansion(&y.exact.scaled(t));
            exact.add_expansion(&self.exact.scaled(t).negated());
            Self {
                got: self.got.step(y.got, Rounded::exact(t)),
                exact,
            }
        }

        /// `|got − exact|` over the bound.
        fn ratio(&self) -> f64 {
            let mut gap = self.exact.clone();
            gap.add(-self.got.value);
            let gap: f64 = gap.components().iter().sum();
            gap.abs() / self.got.error
        }

        /// The exact value, to `f64`.
        fn value(&self) -> f64 {
            self.exact.components().iter().sum()
        }
    }

    /// A seeded uniform draw on `[-1, 1)`.
    fn draws(mut seed: u64) -> impl FnMut() -> f64 {
        move || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            #[allow(clippy::cast_precision_loss)]
            let x = (seed >> 11) as f64 / (1u64 << 53) as f64;
            2.0 * x - 1.0
        }
    }

    /// **[`Rounded::step`]'s bound holds the step's drift**, against the
    /// same steps in exact arithmetic: de Casteljau rows of four to six
    /// points, halved up to twenty levels and cut at a fraction that is
    /// no power of two, at `1e-3` to `1e6` of the origin, with rows whose
    /// points all but cancel (`x (1 + 1e-12·r)`), so the bound carried
    /// is the inputs' rounding as well as each step's own. No value drifts
    /// past its bound.
    #[test]
    fn a_steps_bound_holds_its_drift_against_exact_arithmetic() {
        let mut next = draws(0x5eed_57e9);
        let mut worst = 0.0f64;
        for case in 0..600 {
            let scale = [1e-3, 1.0, 1e3, 1e6][case % 4];
            let far = if case % 3 == 0 { 1e6 } else { 0.0 };
            let n = 4 + case % 3;
            let base = next() * scale + far;
            let mut row: Vec<Judged> = (0..n)
                .map(|_| {
                    let x = if case % 5 == 0 {
                        base * (1.0 + 1e-12 * next())
                    } else {
                        next() * scale + far
                    };
                    // An input that carries its own rounding: a product.
                    let a = Judged::exact(x);
                    let b = Judged::exact(1.0 + next() * 0.5);
                    let mut exact = crate::exact::Expansion::default();
                    for &c in a.exact.components() {
                        exact.add_expansion(&b.exact.scaled(c));
                    }
                    Judged {
                        got: a.got * b.got,
                        exact,
                    }
                })
                .collect();
            let fraction = 0.5 + 0.4 * next();
            for level in 0..20 {
                let t = if level == 7 { fraction } else { 0.5 };
                row = row.windows(2).map(|w| w[0].step(&w[1], t)).collect();
                if row.len() == 1 {
                    let first = row[0].clone();
                    row = vec![first.clone(), first.step(&first, 0.5), first];
                }
                for (k, j) in row.iter().enumerate() {
                    let r = j.ratio();
                    assert!(
                        r <= 1.0,
                        "case {case} level {level} point {k}: {:?} drifts {r} of its bound from {}",
                        j.got,
                        j.value()
                    );
                    worst = worst.max(r);
                }
            }
        }
        assert!(worst > 0.0, "no step rounded at all");
    }

    /// **A step's bound is not loose by half**: over steps of operands
    /// in `[-1, 1)` by fractions in `[0.05, 0.95)`, whose difference,
    /// product and sum all round, some step drifts more than half its
    /// bound from the exact step on the stored operands, so a bound
    /// halved no longer holds it.
    #[test]
    fn a_steps_bound_comes_within_half_of_its_drift() {
        let mut next = draws(0x5eed_57ea);
        let mut worst = 0.0f64;
        for _ in 0..4000 {
            let (x, y, t) = (next(), next(), 0.05 + 0.9 * next().abs());
            let s = Judged::exact(x).step(&Judged::exact(y), t);
            worst = worst.max(s.ratio());
        }
        assert!(
            (0.5..=1.0).contains(&worst),
            "the worst step drifts {worst} of its bound, outside (½, 1]"
        );
    }

    /// **Each of a step's own roundings is owed**, at a fixture where it
    /// decides: `x + (y − x)·t` with `x` all but cancelling the product,
    /// so the sum rounds by almost nothing while the difference and the
    /// product each round near their worst; the drift from the exact step
    /// is past the bound less its product's term (and past it less its
    /// difference's), and within the whole bound.
    #[test]
    fn a_steps_product_and_difference_roundings_are_each_owed() {
        let (x, y, t) = (
            -1.042_363_492_101_883_8,
            0.968_262_008_516_658_2,
            0.518_244_490_440_225_8,
        );
        let s = Judged::exact(x).step(&Judged::exact(y), t);
        let mut gap = s.exact.clone();
        gap.add(-s.got.value);
        let drift = gap.components().iter().sum::<f64>().abs();
        let d = y - x;
        let (product, difference) = (UNIT_ROUNDOFF * (d * t).abs(), UNIT_ROUNDOFF * d.abs() * t);
        assert!(
            drift <= s.got.error,
            "the step drifts {drift:e} past its bound {:?}",
            s.got
        );
        assert!(
            drift > s.got.error - product && drift > s.got.error - difference,
            "the fixture no longer stresses the terms: drift {drift:e}, bound {:?}",
            s.got
        );
    }

    /// **A ratio's own rounding is owed**: `t = (u − lo)/(hi − lo)` from
    /// exact knots, whose two differences and quotient round together by
    /// more than two units of it, and a step by it whose sum cancels. The
    /// drift from the step by the true ratio (`|v·(hi − lo) − x·(hi − lo)
    /// − (y − x)·(u − lo)|` over `hi − lo`, read exactly) is past the bound
    /// less `t`'s share `|y − x|·3u·t`, and within the whole bound
    /// ([`Tracked::ratio`]).
    #[test]
    fn a_ratios_own_rounding_is_owed() {
        use crate::exact::Expansion;
        let (x, y) = (-1.010_251_997_330_188, 0.999_333_217_241_132_9);
        let (u, lo, hi) = (
            0.959_954_238_683_149,
            0.551_813_048_816_387_2,
            1.360_711_498_187_997_3,
        );
        let t = (u - lo) / (hi - lo);
        let v = Tracked::exact(x).step(Tracked::exact(y), Tracked::ratio(t));
        let mut n = Expansion::default();
        for (a, b) in [
            (v.value(), hi),
            (-v.value(), lo),
            (-x, hi),
            (x, lo),
            (-y, u),
            (y, lo),
            (x, u),
            (-x, lo),
        ] {
            n.add_expansion(&Expansion::product(a, b));
        }
        let drift = n.components().iter().sum::<f64>().abs() / (hi - lo);
        let share = (y - x).abs() * 3.0 * UNIT_ROUNDOFF * t;
        assert!(
            drift <= v.rounding(),
            "the step drifts {drift:e} past its bound {v:?}"
        );
        assert!(
            drift > v.rounding() - share,
            "the fixture no longer stresses t's rounding: drift {drift:e}, bound {v:?}"
        );
    }

    /// **A step by a ratio that rounds to a power of two holds its
    /// drift**: `t = (u − lo)/(hi − lo)` for the knots `1`, `−2⁻⁵³` and
    /// `2 − 2⁻⁵²`, whose differences round to `1` and `2`, is the exact
    /// `0.5`, so the product by it is exact, while the true ratio is
    /// `1.5u` of it away. Steps by [`Tracked::ratio`] of it, judged
    /// against the true ratio in exact arithmetic (`|v·(hi − lo) −
    /// x·(hi − lo) − (y − x)·(u − lo)|` over `hi − lo`), hold their drift,
    /// and one whose sum cancels (`0.75 → −0.75`) drifts past the bound
    /// less `t`'s share: the product charges nothing, and `t`'s rounding
    /// is still owed.
    #[test]
    fn a_step_by_a_ratio_rounded_to_a_power_of_two_holds_its_drift() {
        use crate::exact::Expansion;
        let (u, lo, hi) = (1.0, -(2f64.powi(-53)), 2.0 - 2f64.powi(-52));
        let t = (u - lo) / (hi - lo);
        assert_eq!(t, 0.5, "the fixture's ratio rounds to the half");
        let drift = |x: f64, y: f64| {
            let v = Tracked::exact(x).step(Tracked::exact(y), Tracked::ratio(t));
            let mut n = Expansion::default();
            for (a, b) in [
                (v.value(), hi),
                (-v.value(), lo),
                (-x, hi),
                (x, lo),
                (-y, u),
                (y, lo),
                (x, u),
                (-x, lo),
            ] {
                n.add_expansion(&Expansion::product(a, b));
            }
            (n.components().iter().sum::<f64>().abs() / (hi - lo), v)
        };
        let mut next = draws(0x5eed_7a71);
        for _ in 0..2000 {
            let (x, y) = (next() * 1e6, next() * 1e6);
            for (x, y) in [(x, y), (x, -x)] {
                let (d, v) = drift(x, y);
                assert!(d <= v.rounding(), "{x} → {y}: drifts {d:e} past {v:?}");
            }
        }
        let (d, v) = drift(0.75, -0.75);
        let share = 1.5 * 3.0 * UNIT_ROUNDOFF * t;
        assert!(
            d <= v.rounding() && d > v.rounding() - share,
            "0.75 → −0.75 drifts {d:e} against {v:?}: t's share {share:e} no longer decides"
        );
    }

    /// **`at_middle` is off every member of its bracket by at most its
    /// bound** ([`Tracked::at_middle`]): enclosures one and three ulps
    /// wide, whose middles round (to even) onto a grid point off the true
    /// middle, so an end lies a whole ulp, or two, from the middle read.
    /// Each end, a member, lies within the bound, read exactly.
    /// **`placed` pairs a bound only with the number it is for**: an
    /// `Interval` holding the rounding's value is placed, and one that
    /// does not hold it panics rather than carry another number's bound.
    #[test]
    fn placed_refuses_a_bound_for_another_number() {
        use crate::{Bounds, Interval};
        let r = Rounded::ratio(0.3);
        let t = Tracked::placed(Interval::from_bounds(0.25, 0.375), r);
        assert_eq!((t.value().lo(), t.value().hi()), (0.25, 0.375));
        let wrong =
            std::panic::catch_unwind(|| Tracked::placed(Interval::from_bounds(0.5, 0.625), r));
        assert!(
            wrong.is_err(),
            "a bound was placed beside a number it is not for"
        );
        let f = Tracked::placed(0.3_f64, r);
        assert_eq!((f.value(), f.rounding()), (0.3, r.error));
        assert!(std::panic::catch_unwind(|| Tracked::placed(0.31_f64, r)).is_err());
    }

    #[test]
    fn at_middle_holds_every_member_of_its_bracket() {
        use crate::Interval;
        use crate::exact::Expansion;
        for (lo, hi) in [
            (1.0, 1.0 + f64::EPSILON),
            (1.0, 1.0 + 3.0 * f64::EPSILON),
            (1e3, 1e3 + 3.0 * (1e3f64.next_up() - 1e3)),
        ] {
            let r = Tracked::exact(Interval::from_bounds(lo, hi)).at_middle();
            for member in [lo, hi] {
                let mut gap = Expansion::product(member, 1.0);
                gap.add(-r.value);
                let gap: f64 = gap.components().iter().sum::<f64>().abs();
                assert!(
                    gap <= r.error,
                    "[{lo}, {hi}] reads {r:?}; its member {member} is {gap:e} off"
                );
            }
        }
    }

    /// **A step's bound is first order** ([`Rounded::step`]'s doc): `x = 0
    /// ± 1e-6`, `y = 0` exact, `t = 1 ± 3u` (a ratio that rounded onto the
    /// power of two `1`, [`Rounded::ratio`]'s charge). Every first-order
    /// share vanishes, so the bound reads zero, while `x' + (y − x')·t'` at
    /// `x' = 1e-6`, `t' = 1 + 3u` is `−3u·1e-6`: the product of two bounds
    /// the module drops. A second-order term added to the step turns this
    /// row red, and its doc with it.
    #[test]
    fn a_steps_bound_reads_zero_where_every_first_order_share_vanishes() {
        let x = Rounded::exact(0.0).with_charge(1e-6);
        let s = x.step(Rounded::exact(0.0), Rounded::ratio(1.0));
        assert_eq!(s.error, 0.0, "the first-order bound vanishes");
        assert!(
            3.0 * UNIT_ROUNDOFF * 1e-6 > s.error,
            "the error it does not charge is second order"
        );
    }

    /// **An underflow is charged nowhere** ([`Rounded::step`]'s doc): a
    /// product by the normal power of two `½` that lands in the
    /// subnormals, `y = 2⁻¹⁰²² + 2⁻¹⁰⁷⁴`, is not exact, and the bound
    /// reads zero.
    #[test]
    fn a_power_of_two_step_into_the_subnormals_is_not_charged() {
        let y = f64::MIN_POSITIVE + f64::from_bits(1);
        let s = Rounded::exact(0.0).step(Rounded::exact(y), Rounded::exact(0.5));
        // A product by ½ is exact exactly where doubling it back returns `y`.
        assert_ne!(s.value * 2.0, y, "the product rounded");
        assert_eq!(s.error, 0.0, "and the bound reads zero");
    }

    /// **A point out of homogeneous form holds its drift**
    /// ([`dehomogenized`]): homogeneous points whose coordinates are of
    /// `1e-3` to `1e6`, some all but cancelling, and whose weight is a
    /// product less a value it all but cancels against, so its rounding
    /// runs from none to most of it, each against `H_c / W` read exactly
    /// (`|h_c·W − H_c·w|` over `|w·W|`). Every quotient with a bound holds
    /// its drift; one whose weight's bound reaches the weight has none.
    #[test]
    fn a_dehomogenized_points_bound_holds_its_drift() {
        use crate::exact::Expansion;
        let mut next = draws(0x05ee_dd40);
        let (mut worst, mut refused) = (0.0f64, 0usize);
        for case in 0..4000 {
            let scale = [1e-3, 1.0, 1e3, 1e6][case % 4];
            // The weight: `a·b − c`, `c` near `a·b` by a share that runs
            // from one to `1e-17` of it, past its own rounding.
            let (a, b) = (1.0 + next().abs(), 1.0 + next().abs());
            let share = 10f64.powf(-17.0 * next().abs());
            let c = a * b * (1.0 - share);
            let w = Rounded::exact(a) * Rounded::exact(b) - Rounded::exact(c);
            let mut wx = Expansion::product(a, b);
            wx.add(-c);
            // The coordinates: products by the weight's factors, so each
            // carries a rounding of its own.
            let coordinate = |x: f64| {
                let h = Rounded::exact(x) * Rounded::exact(a);
                (h, Expansion::product(x, a))
            };
            let base = next() * scale;
            let xs = [next() * scale, base, base * (1.0 + 1e-13 * next())];
            let hs = xs.map(coordinate);
            let Some(p) = dehomogenized([hs[0].0, hs[1].0, hs[2].0, w], "running_test_divisor")
            else {
                refused += 1;
                assert!(
                    w.room() <= 0.0,
                    "case {case}: a weight {w:?} clear of its bound read no point"
                );
                continue;
            };
            assert_eq!(p[3].value, 1.0, "the weight's channel is the exact one");
            let wv: f64 = wx.components().iter().sum();
            for (k, (h, hx)) in hs.iter().enumerate() {
                let mut n = wx.scaled(h.value);
                n.add_expansion(&hx.scaled(w.value).negated());
                let n: f64 = n.components().iter().sum();
                let drift = n.abs() / (w.value * wv).abs();
                let r = drift / p[k].error;
                assert!(
                    r <= 1.0,
                    "case {case} coordinate {k}: {:?} over {w:?} drifts {r} of its bound",
                    h
                );
                worst = worst.max(r);
            }
        }
        assert!(
            refused > 0 && worst > 0.0,
            "{refused} refused, worst {worst}"
        );
    }

    /// **A weight whose bound reaches it gives no point**: the weight
    /// `2⁻⁵⁰ ± 2⁻⁴⁹` (a cancellation that left less than its rounding),
    /// and one exactly at its bound, read out of homogeneous form, have no
    /// bound at all; the same weight clear of its bound has one, and it
    /// covers the weight's share over the room left.
    #[test]
    fn a_weight_whose_bound_reaches_it_gives_no_point() {
        let at = |value: f64, error: f64| Rounded { value, error };
        let h = at(1.0, 0.0);
        for (w, label) in [
            (at(2f64.powi(-50), 2f64.powi(-49)), "inside its bound"),
            (at(0.25, 0.25), "exactly at its bound"),
            (at(-0.25, 0.5), "negative, inside its bound"),
        ] {
            assert!(
                dehomogenized([h, w], "running_test_divisor").is_none(),
                "{label}: {w:?} gave a point"
            );
        }
        let p = dehomogenized([h, at(0.5, 0.25)], "running_test_divisor").unwrap();
        assert_eq!(p[0].value, 2.0, "the value is the plain quotient's");
        assert!(
            (p[0].error - (2.0 * 0.25 / 0.25 + 2.0 * UNIT_ROUNDOFF)).abs() <= f64::EPSILON,
            "the bound is the weight's share over the room: {:?}",
            p[0]
        );
    }

    /// **A tracked value charges at a measuring scalar and nowhere
    /// else**: the same chain (a difference, a product, a step, a point
    /// out of homogeneous form) at `f64` carries the [`Rounded<f64>`]
    /// bound of its value, bit for bit; at `Interval` it carries none, and
    /// its value is the enclosure's own arithmetic.
    #[test]
    fn a_tracked_value_charges_where_the_scalar_measures() {
        use crate::{Bounds, Interval};
        fn chain<T: SpanLocate>(x: T, y: T, t: T) -> [Tracked<T>; 2] {
            let (x, y) = (Tracked::exact(x), Tracked::exact(y));
            let w = (y - x) * y;
            let h = x.step(w, Tracked::ratio(t));
            let [p, _] = Tracked::dehomogenized([h, w], "running_test_divisor").unwrap();
            [p, w]
        }
        let (x, y, t) = (0.1, 0.7, 0.3);
        let [p, w] = chain(x, y, t);
        let rw = (Rounded::exact(y) - Rounded::exact(x)) * Rounded::exact(y);
        let rh = Rounded::exact(x).step(rw, Rounded::ratio(t));
        let rp = dehomogenized([rh, rw], "running_test_divisor").unwrap()[0];
        assert_eq!(
            (w.value().to_bits(), w.rounding().to_bits()),
            (rw.value.to_bits(), rw.error.to_bits()),
            "the weight is the Rounded chain's"
        );
        assert_eq!(
            (p.value().to_bits(), p.rounding().to_bits()),
            (rp.value.to_bits(), rp.error.to_bits()),
            "the point is the Rounded chain's"
        );
        assert!(p.rounding() > 0.0, "the chain rounds");
        let [pi, wi] = chain(
            Interval::from_f64(x),
            Interval::from_f64(y),
            Interval::from_f64(t),
        );
        assert_eq!(
            (pi.rounding(), wi.rounding()),
            (0.0, 0.0),
            "an enclosure charges nothing"
        );
        assert!(
            Bounds::lo(pi.value()) <= p.value()
                && p.value() <= Bounds::hi(pi.value())
                && pi.at_middle().error > 0.0,
            "the enclosure holds the f64 value, and reads at its middle off by its half-width"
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

    /// **A scaled value is within its bound of the exact one scaled, and
    /// an absolute value keeps its bound.** The cancelled sum's drift
    /// times `3` (a factor whose product rounds) and `−3` stays inside
    /// the scaled bound, which the drift alone would pass if only the
    /// value were scaled; `3·0.1` from an exact `0.1` drifts by its
    /// product's rounding, which is charged; `2·x` is exact and charges
    /// nothing. `|x|` is `x`'s magnitude with `x`'s bound.
    #[test]
    fn a_scaled_value_carries_its_bound_scaled() {
        let (x, exact) = cancelled();
        assert!(gap(x.value, &exact) > 0.0, "the fixture drifts: {x:?}");
        for k in [crate::lit!(3.0), crate::lit!(-3.0), crate::lit!(1e6 + 1.0)] {
            let got = x.scaled(k);
            let k = k.get();
            assert_eq!(got.value, k * x.value, "the value is the plain product");
            assert!(
                gap(got.value, &exact.scaled(k)) <= got.error,
                "{k}·x = {got:?} misses the exact product by more than its bound"
            );
        }
        let tenth = Rounded::exact(0.1).scaled(crate::lit!(3.0));
        assert!(
            gap(tenth.value, &crate::exact::Expansion::product(0.1, 3.0)) <= tenth.error
                && tenth.error > 0.0,
            "3·0.1 rounds, and is charged: {tenth:?}"
        );
        let doubled = x.scaled(crate::lit!(2.0));
        assert_eq!(
            (doubled.value, doubled.error),
            (2.0 * x.value, 2.0 * x.error),
            "a doubling is exact: twice the value, twice the bound, nothing charged"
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
        let y = x.scaled(crate::lit!(-3.0));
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

    /// **A box of points drifts by its widest bound per channel, and as a
    /// set by their Euclidean length.** Points bounded `(1, 2)` and
    /// `(3, 0.5)`: the box's sides move by `(3, 2)`; a NaN in one
    /// channel leaves the other read. `(3, 4)` reads `5`. At `f64` a
    /// tracked point's drift is its `Rounded` shadow's; at an enclosure,
    /// zero.
    #[test]
    fn a_box_drifts_by_its_widest_bound_per_channel() {
        let at = |value: f64, error: f64| Rounded { value, error };
        let points = [[at(0.0, 1.0), at(5.0, 2.0)], [at(1.0, 3.0), at(-1.0, 0.5)]];
        assert_eq!(box_drift(points), [3.0, 2.0], "each channel's widest");
        let [u, v] = box_drift([
            [at(0.0, f64::NAN), at(0.0, 1.0)],
            [at(0.0, 2.0), at(0.0, 3.0)],
        ]);
        assert!(
            u.is_nan() && v == 3.0,
            "a NaN reads in its own channel: ({u}, {v})"
        );
        assert_eq!(euclidean([3.0, 4.0]), 5.0, "the Euclidean length");
        assert!(euclidean([f64::NAN, 0.0]).is_nan(), "a NaN bound reads NaN");
        let tracked = |x: f64| Tracked::exact(x) * Tracked::exact(3.0);
        let shadow = |x: f64| Rounded::exact(x) * Rounded::exact(3.0);
        assert_eq!(
            Tracked::box_drift([[tracked(0.1), tracked(0.7)], [tracked(0.2), tracked(1.0)]]),
            box_drift([[shadow(0.1), shadow(0.7)], [shadow(0.2), shadow(1.0)]]),
            "at f64 a tracked box drifts as its shadows' box"
        );
        assert!(
            box_drift([[shadow(0.1)], [shadow(0.2)]])[0] > 0.0,
            "the fixture's products round"
        );
        let enclosed = Tracked::exact(crate::Interval::from_f64(0.1))
            * Tracked::exact(crate::Interval::from_f64(3.0));
        assert_eq!(
            Tracked::box_drift([[enclosed]]),
            [0.0],
            "an enclosure drifts by nothing"
        );
    }

    // ---- review probes (oneround/rounded-fields-review); each asserts
    // the SOUND property, so a red row is the finding. ----

    /// `scaled` by a power of two charges nothing: where the product
    /// underflows it rounds, and the bound stays zero.
    #[test]
    fn review_probe_scaled_by_a_power_of_two_is_uncharged_where_it_underflows() {
        let x = Rounded::exact(f64::from_bits(3)); // 3·2⁻¹⁰⁷⁴
        let got = x.scaled(crate::lit!(0.5));
        // exact: 1.5·2⁻¹⁰⁷⁴; computed: a whole multiple of 2⁻¹⁰⁷⁴.
        let exact_twice = 3.0 * f64::from_bits(1); // 2·exact, representable
        let drift_twice = (2.0 * got.value - exact_twice).abs();
        assert!(
            drift_twice <= 2.0 * got.error,
            "0.5·(3·2⁻¹⁰⁷⁴) = {:e} drifts by {:e} past its bound {:e}",
            got.value,
            drift_twice / 2.0,
            got.error
        );
    }

    /// `scaled` by a power of two that overflows keeps a finite bound on
    /// an infinite value.
    #[test]
    fn review_probe_scaled_overflow_keeps_a_finite_bound() {
        let x = Rounded { value: 1e300, error: 1e-10 };
        let got = x.scaled(crate::lit!(1.2676506002282294e30)); // 2¹⁰⁰
        assert!(
            got.value.is_finite() || !got.error.is_finite(),
            "an overflowed value {:e} carries the finite bound {:e}",
            got.value,
            got.error
        );
    }

    /// `euclidean` of bounds whose squares underflow reads zero.
    #[test]
    fn review_probe_euclidean_of_small_bounds_is_not_zero() {
        let got = euclidean([1e-170, 1e-170, 0.0]);
        assert!(got >= 1e-170, "√(Σb²) of two 1e-170 bounds reads {got:e}");
    }

    /// `Neg` is documented exact with the value "bit-identical to the
    /// plain expression's" (module docs): the plain `-x` of `+0` is `-0`.
    #[test]
    fn review_probe_neg_is_bit_identical_to_the_plain_negation() {
        let got = -Rounded::exact(0.0f64);
        assert_eq!(got.value.to_bits(), (-0.0f64).to_bits(), "−(+0) reads {:?}", got.value);
    }

    /// A door that returns the bare bound is a reader of the field: one
    /// value through `widest_bound` or `summed_bound` is `.error`.
    #[test]
    fn review_probe_the_bound_doors_read_the_field_of_one_value() {
        let x = Rounded { value: 1.0, error: 0.125 };
        assert_eq!((widest_bound([x]), summed_bound([x]), box_drift([[x]])[0]), (0.125, 0.125, 0.125));
    }

    /// `summed_bound` and `widest_bound` of a NEGATIVE stored bound (the
    /// field is public; `with_charge` takes magnitudes for this reason).
    #[test]
    fn review_probe_a_negative_stored_bound_shrinks_a_sum() {
        let at = |value: f64, error: f64| Rounded { value, error };
        let got = summed_bound([at(0.0, 1.0), at(0.0, -1.0)]);
        assert!(got >= 1.0, "a sum of bounds 1 and −1 reads {got}");
    }

    /// The bound of a coordinate at infinity out of homogeneous form is
    /// NaN (`|h/w|·e_w = ∞·0`), not infinite: the `±∞` rungs of
    /// `the_finiteness_ladder_decides_check_1s_verdict` are where a cut
    /// used to drop it.
    #[test]
    fn review_probe_an_infinite_coordinate_dehomogenizes_to_a_nan_bound() {
        let h = [Rounded::exact(f64::NEG_INFINITY), Rounded::exact(2.0), Rounded::exact(1.0)];
        let p = dehomogenized(h, "review_probe").unwrap();
        assert!(p[0].value == f64::NEG_INFINITY && p[0].error.is_nan(), "{:?}", p[0]);
        assert!(p[1].error.is_finite(), "{:?}", p[1]);
        assert!(f64::max(0.0, p[0].error) == 0.0, "f64::max drops it");
    }
}
