//! **A unit direction of a plane**, the sketch plane's witness: what a
//! profile records as a line's director or an arc's radial, and what a
//! frame is turned onto ([`RigidMotion::spun_onto`](super::RigidMotion::spun_onto)).
//!
//! # The makers, and only these
//!
//! Each is true at every scalar it admits, at every input. Read per
//! scalar:
//!
//! - at `f64` the value is the unit to rounding, and where an input
//!   leaves the format or names no direction (a zero, an infinite or a
//!   poisoned component) the result is NaN in both components, never a
//!   vector that is no unit or a unit that points elsewhere;
//! - at `Interval` the box encloses, for every value its inputs enclose,
//!   the unit those inputs make; where the inputs' box holds a zero or
//!   has an infinite end the result is unbounded (`[−∞, ∞]` in a
//!   component), an enclosure that decides nothing, and a poisoned input
//!   gives a poisoned box;
//! - at `Dual` the value channel is the `f64` result, the tangent the
//!   formula's derivative;
//! - at `Sym` the form is the formula itself, which is one over the
//!   reals wherever its inputs are defined, and its value channel reads
//!   as its scalar's does.
//!
//! - [`UnitVec2::exact_x`], [`UnitVec2::exact_y`] and their sensed
//!   spellings ([`UnitVec2::exact_x_sensed`]): the axes, as literals.
//! - [`UnitVec2::of_angle`]: `(cos θ, sin θ)`, one `sin_cos`.
//! - [`UnitVec2::of_slope`]: `(1, k)/√(1 + k²)`.
//! - [`UnitVec2::normalized`] and [`UnitVec2::chord`]: `v/‖v‖`, which
//!   decides nothing: whether `v` has a length is the question of the
//!   gate that owns it.
//! - `-u`, [`UnitVec2::sensed`], [`UnitVec2::quarter_turn`],
//!   [`UnitVec2::turned_by`] and [`UnitVec2::reflected_across`]: a
//!   unit's image under a rotation or a reflection, each an isometry
//!   over the reals.
//! - One crate-private maker per closed-form identity, each called only
//!   beside the formula that proves it: [`crate::Arc2::from_chord_radials`],
//!   [`crate::Arc2::radial_from`] and [`crate::Ellipse2::phase_from`].
//!
//! No maker takes two numbers on trust, and none accepts a vector
//! within a band of unit.
//!
//! # Crossing scalars
//!
//! Three reads, and no closure: a crossing is the witness's own, so no
//! caller can hand it a map that is no lift.
//!
//! - **Up from `f64`** ([`UnitVec2::lifted`]), to the targets
//!   [`PlaneUnitTarget`] admits, each with its sentence: to `f64` the
//!   direction itself; to `Interval` the enclosure of `v/|v|`, the unit
//!   nearest the stored one ([`Real::enclose_unit`]), which holds a unit
//!   though the stored numbers are one only to rounding; to `Dual<T>`
//!   the crossing to `T` as a constant jet, its tangent zero: a unit in
//!   value as `T`'s crossing is (at `Dual<f64>` to rounding, at
//!   `Dual<Interval>` an enclosure), and not as a form (its
//!   `x² + y² − 1` reads numeric there: the rounded numbers' gram, not
//!   the zero form).
//!   No other target compiles: a symbolic lane (`Sym<f64>`,
//!   `Sym<Interval>`) has no read of an `f64` direction, and a lift
//!   there mints the direction again from the lifted points.
//! - **Through a stored record's map**
//!   ([`MapScalar`](crate::scalar_map::MapScalar), whose walks are
//!   sealed): the branch a space direction's map takes
//!   ([`crate::UnitVec3`]'s), at `z = 0`. Between two scalars of one
//!   witness kind (a value channel, an enclosure's brackets) the
//!   numbers are carried; from `f64` to `Interval` (the inclusion,
//!   [`crate::scalar_map::Included`]) the box is `lifted`'s, end for
//!   end. No walk reaches a dual from `f64`, so the two crossings meet
//!   only at targets where they agree.
//! - **Down to `f64`** ([`UnitVec2::value_channel`]): each component's
//!   point, NaN where it has none.
//!
//! A closure is no crossing:
//!
//! ```compile_fail,E0599
//! use geom_core::UnitVec2;
//! let _ = UnitVec2::<f64>::exact_x().map_scalar(|x: f64| 2.0 * x);
//! ```
//!
//! and a lane over an enclosure is no target:
//!
//! ```compile_fail,E0277
//! use geom_core::{Interval, Sym, UnitVec2};
//! let _ = UnitVec2::<f64>::exact_x().lifted::<Sym<Interval>>();
//! ```

use core::ops::Neg;

use crate::arc::ArcSweep;
use crate::dual::Dual;
use crate::interval::Interval;
use crate::linalg::Vec2;
use crate::real::{Real, is_finite_length};
use crate::spline::SpanLocate;

/// **A plane direction that cannot be unnormalized**: the makers the
/// [module docs](self) list are its only spellings. No `PartialEq`:
/// comparison is the predicate layer's.
///
/// The field is not reachable from outside this module:
///
/// ```compile_fail,E0423
/// use geom_core::{UnitVec2, Vec2};
/// let u: UnitVec2<f64> = UnitVec2(Vec2::new(3.0, 4.0));
/// ```
///
/// and a bare [`Vec2`] is not a witness, so a door that takes one
/// cannot be handed a vector nobody made unit:
///
/// ```compile_fail,E0308
/// use geom_core::{RigidMotion, Vec2};
/// let _ = RigidMotion::<f64>::identity().spun_onto(Vec2::new(5.0, 0.0));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnitVec2<T: Real>(Vec2<T>);

/// `v`, or poison in both components where either is not a finite
/// number ([`is_finite_length`], read through the value channel): a
/// maker's input that leaves the format names no direction, and half a
/// direction is none. It tests finiteness only: a zero input names no
/// direction because every maker's arithmetic turns it into `0/0`,
/// which is not finite, before it reaches here.
fn whole<T: Real>(v: Vec2<T>) -> Vec2<T> {
    if is_finite_length(v.x) && is_finite_length(v.y) {
        v
    } else {
        Vec2::new(crate::poison(), crate::poison())
    }
}

impl<T: Real> UnitVec2<T> {
    /// The direction, unit.
    #[must_use]
    pub fn get(self) -> Vec2<T> {
        self.0
    }

    /// The exact `x̂`: `(1, 0)` as literals at every scalar.
    #[must_use]
    pub fn exact_x() -> Self {
        Self(Vec2::new(T::one(), T::zero()))
    }

    /// The exact `ŷ`: `(0, 1)` as literals at every scalar.
    #[must_use]
    pub fn exact_y() -> Self {
        Self(Vec2::new(T::zero(), T::one()))
    }

    /// The exact `±x̂`, `sense`'s literal ±1 beside a literal `+0`:
    /// `(1, 0)` counterclockwise, `(−1, 0)` clockwise. Its zero is not
    /// negated, as `-exact_x()`'s is.
    #[must_use]
    pub fn exact_x_sensed(sense: ArcSweep) -> Self {
        Self(Vec2::new(sense.sign(), T::zero()))
    }

    /// The exact `±ŷ`; see [`UnitVec2::exact_x_sensed`].
    #[must_use]
    pub fn exact_y_sensed(sense: ArcSweep) -> Self {
        Self(Vec2::new(T::zero(), sense.sign()))
    }

    /// **The direction at angle `theta`**: `(cos θ, sin θ)` from one
    /// `sin_cos`. At `f64` each is `θ`'s rounded sine and cosine; at
    /// `Interval` each encloses its function over `θ`'s box, so the box
    /// holds the unit at every angle the box holds. A non-finite `θ` is
    /// poison in both.
    #[must_use]
    pub fn of_angle(theta: T) -> Self {
        let (s, c) = theta.sin_cos();
        Self(whole(Vec2::new(c, s)))
    }

    /// **The direction of slope `k`**, `(1, k)/√(1 + k²)`: the cosine and
    /// sine of the angle whose tangent is `k`, by [`Real::slope_sin_cos`].
    #[must_use]
    pub fn of_slope(k: T) -> Self {
        let (s, c) = k.slope_sin_cos();
        Self::by_identity(Vec2::new(c, s))
    }

    /// **`v` over its own length** ([`Vec2::normalize`]'s prescaled
    /// division, so no finite `v` overflows or underflows its squares),
    /// deciding nothing: a unit over the reals wherever `v` is not zero;
    /// poison in both components where it is zero or not finite. At
    /// `Interval` the box encloses `w/‖w‖` for every `w` in `v`'s box
    /// that is not zero, and is unbounded where that box holds zero; the
    /// gate that owns `v`'s length is what keeps a zero out.
    #[must_use]
    pub fn normalized(v: Vec2<T>) -> Self {
        Self::chord(v).0
    }

    /// [`UnitVec2::normalized`] beside `v`'s length, read through the
    /// one prescale ([`Vec2::direction_and_length`]).
    #[must_use]
    pub fn chord(v: Vec2<T>) -> (Self, T) {
        let (d, length) = v.direction_and_length();
        (Self(whole(d)), length)
    }

    /// **The quarter turn counterclockwise**: `(−y, x)`, a swap and a
    /// negation, exact at every scalar.
    #[must_use]
    pub fn quarter_turn(self) -> Self {
        Self(Vec2::new(-self.0.y, self.0.x))
    }

    /// **This direction as `sense` signs it**: itself counterclockwise,
    /// negated clockwise. Exact at every scalar.
    #[must_use]
    pub fn sensed(self, sense: ArcSweep) -> Self {
        match sense {
            ArcSweep::Ccw => self,
            ArcSweep::Cw => -self,
        }
    }

    /// **This direction turned by the unit `by`**, the complex product
    /// `(x·c − y·s, x·s + y·c)` with `by = (c, s)`: a rotation of a
    /// unit, a unit over the reals for every value of both; at `Interval`
    /// the box encloses each such product.
    #[must_use]
    pub fn turned_by(self, by: Self) -> Self {
        let (v, Vec2 { x: c, y: s }) = (self.0, by.0);
        Self(Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c))
    }

    /// **This direction reflected across the line along `d`**:
    /// `2(u·d)d/(d·d) − u`. A reflection keeps length and reads only
    /// `d`'s direction, so the image is a unit over the reals for every
    /// `d` that is not zero, with no root taken (a chord along an axis
    /// reflects exactly); `d` is read at its normalization's power-of-two
    /// prescale, exact, so no finite `d` overflows or underflows its
    /// squares. A zero or non-finite `d` is poison in both components.
    /// At `Interval` the box encloses each image.
    #[must_use]
    pub fn reflected_across(self, d: Vec2<T>) -> Self {
        let (u, d) = (self.0, d.prescaled());
        Self(whole(
            d * (T::from_f64(2.0) * u.dot(d) / d.norm_squared()) - u,
        ))
    }

    /// **A unit by a closed-form identity**, for the formula beside its
    /// one caller to prove: unit over the reals at every value of the
    /// formula's inputs, and poison in both components where the
    /// formula's value is not finite. Not a check, and private to this
    /// crate, so a caller holding two numbers it believes are a unit has
    /// a maker to name instead.
    pub(crate) fn by_identity(v: Vec2<T>) -> Self {
        Self(whole(v))
    }

    /// **This direction's value channel at `f64`**: each component's
    /// point ([`SpanLocate::value_channel`]), NaN where it has none (an
    /// enclosure wider than a point, or poison), which every reader
    /// refuses. The point of a unit is that unit to rounding.
    #[must_use]
    pub fn value_channel(self) -> UnitVec2<f64>
    where
        T: SpanLocate,
    {
        UnitVec2(Vec2::new(
            self.0.x.value_channel(),
            self.0.y.value_channel(),
        ))
    }
}

mod sealed {
    /// The token only this crate can name, so only this crate can
    /// implement [`super::PlaneUnitTarget`].
    #[derive(Clone, Copy, Debug)]
    pub struct Token;
}

/// **A scalar an `f64` plane direction crosses into**, each with its
/// sentence ([module docs](self), "Crossing scalars"). Sealed: its one
/// method takes a token no other crate can name, so the implementations
/// below are the list.
pub trait PlaneUnitTarget: Real {
    /// The stored `f64` unit `v` at this scalar, as the module docs say
    /// for this target.
    #[doc(hidden)]
    fn unit_from_f64(v: Vec2<f64>, _: sealed::Token) -> Vec2<Self>;
}

/// The direction itself.
impl PlaneUnitTarget for f64 {
    fn unit_from_f64(v: Vec2<f64>, _: sealed::Token) -> Vec2<Self> {
        v
    }
}

/// The enclosure of `v/|v|` ([`Real::enclose_unit`]).
impl PlaneUnitTarget for Interval {
    fn unit_from_f64(v: Vec2<f64>, _: sealed::Token) -> Vec2<Self> {
        // from_f64: concrete — the direction's f64 components, exactly
        let at = |x: f64| Interval::from_f64(x);
        let [x, y, _] = Interval::enclose_unit([at(v.x), at(v.y), Interval::zero()])
            .unwrap_or([Interval::from_f64(f64::NAN); 3]);
        Vec2::new(x, y)
    }
}

/// The crossing to `T` as a constant jet: its tangent zero.
impl<T, D> PlaneUnitTarget for Dual<T, D>
where
    T: PlaneUnitTarget + crate::dual::KinkJacobian,
    D: crate::dual::Tangent<T>,
{
    fn unit_from_f64(v: Vec2<f64>, token: sealed::Token) -> Vec2<Self> {
        let Vec2 { x, y } = T::unit_from_f64(v, token);
        Vec2::new(Dual::still(x), Dual::still(y))
    }
}

impl UnitVec2<f64> {
    /// **This direction at the scalar `U`**, as the module docs say for
    /// each admitted target ("Crossing scalars").
    #[must_use]
    pub fn lifted<U: PlaneUnitTarget>(self) -> UnitVec2<U> {
        UnitVec2(U::unit_from_f64(self.0, sealed::Token))
    }
}

/// A plane direction in a stored record crosses as the module docs
/// say ("Crossing scalars", through a stored record's map): the
/// witness-kind branch a space direction's map takes, at `z = 0`.
impl<T: Real> crate::scalar_map::MapScalar<T> for UnitVec2<T> {
    type At<U: Real> = UnitVec2<U>;
    fn walked<W: crate::lift::Walk<T>>(&self, walk: &W) -> UnitVec2<W::To> {
        let c = [walk.of(self.0.x), walk.of(self.0.y), W::To::zero()];
        let [x, y, _] = super::unit_vec::walked_unit::<T, W::To>(c);
        UnitVec2(Vec2::new(x, y))
    }
}

/// Negation is exact at every scalar.
impl<T: Real> Neg for UnitVec2<T> {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::test_support::RawEnds as _;
    use crate::test_support::{box_holds_a_unit, unit_gram_sign};

    fn holds_a_unit(v: Vec2<Interval>) -> bool {
        box_holds_a_unit(v.x, v.y)
    }

    /// The widest component of a box.
    fn width(v: Vec2<Interval>) -> f64 {
        (v.x.hi() - v.x.lo()).max(v.y.hi() - v.y.lo())
    }

    fn bits(v: Vec2<f64>) -> [u64; 2] {
        [v.x.to_bits(), v.y.to_bits()]
    }

    /// Directions whose `f64` numbers are each a unit only to rounding.
    fn rounded() -> Vec<UnitVec2<f64>> {
        let v = UnitVec2::normalized(Vec2::new(3.0, 1.0));
        let w = UnitVec2::of_angle(0.7);
        assert!(
            unit_gram_sign(v.get().x, v.get().y) != 0.0
                && unit_gram_sign(w.get().x, w.get().y) != 0.0,
            "the fixtures are units only to rounding"
        );
        vec![v, w]
    }

    /// **Each maker points where its name says, at written-down values**:
    /// the axes, their sensed spellings, the quarter turn, a sense, a
    /// negation, a turn, a reflection, an angle and a quotient, each
    /// against the vector it is, bit for bit where the arithmetic is
    /// exact and to an ulp where it rounds.
    #[test]
    fn each_maker_points_where_its_name_says() {
        let x = UnitVec2::<f64>::exact_x();
        let y = UnitVec2::<f64>::exact_y();
        let exact: [(&str, UnitVec2<f64>, [f64; 2]); 10] = [
            ("exact_x", x, [1.0, 0.0]),
            ("exact_y", y, [0.0, 1.0]),
            (
                "exact_x_sensed cw",
                UnitVec2::exact_x_sensed(ArcSweep::Cw),
                [-1.0, 0.0],
            ),
            (
                "exact_y_sensed cw",
                UnitVec2::exact_y_sensed(ArcSweep::Cw),
                [0.0, -1.0],
            ),
            ("quarter_turn of x", x.quarter_turn(), [-0.0, 1.0]),
            ("quarter_turn of y", y.quarter_turn(), [-1.0, 0.0]),
            ("sensed cw", y.sensed(ArcSweep::Cw), [-0.0, -1.0]),
            ("sensed ccw", y.sensed(ArcSweep::Ccw), [0.0, 1.0]),
            ("negation", -x, [-1.0, -0.0]),
            (
                "normalized 3-4-5",
                UnitVec2::normalized(Vec2::new(3.0, 4.0)),
                [0.6, 0.8],
            ),
        ];
        for (what, got, want) in exact {
            assert_eq!(bits(got.get()), bits(Vec2::new(want[0], want[1])), "{what}");
        }
        let near = |what: &str, got: UnitVec2<f64>, want: [f64; 2]| {
            let g = got.get();
            assert!(
                (g.x - want[0]).abs() <= 2.0 * f64::EPSILON
                    && (g.y - want[1]).abs() <= 2.0 * f64::EPSILON,
                "{what}: {g:?} against {want:?}"
            );
        };
        near("x turned by y", x.turned_by(y), [0.0, 1.0]);
        near("y turned by y", y.turned_by(y), [-1.0, 0.0]);
        near(
            "x reflected across y",
            x.reflected_across(y.get()),
            [-1.0, 0.0],
        );
        assert_eq!(
            bits(x.reflected_across(Vec2::new(1.0, 1.0)).get()),
            bits(Vec2::new(0.0, 1.0)),
            "x across the diagonal is y, exactly"
        );
        let quarter = core::f64::consts::FRAC_PI_2;
        near("of_angle(π/2)", UnitVec2::of_angle(quarter), [0.0, 1.0]);
        near(
            "of_angle(π)",
            UnitVec2::of_angle(2.0 * quarter),
            [-1.0, 0.0],
        );
    }

    /// **Each maker holds a unit over a box, and no wider than its
    /// inputs make it**: every maker run at `Interval` on point boxes of
    /// rounded inputs and on boxes `±1e-6` wide, checked to hold a unit
    /// with exact arithmetic and bounded at about twice the width it was
    /// measured at (point boxes: 0 for the axes, 4.4e-16 to 3.6e-15 for
    /// the rest; `±1e-6` boxes: 1.39e-6 for a quotient, 1.53e-6 for an
    /// angle and its turns, 3.43e-6 for a product, 1.02e-5 for a
    /// reflection). A degraded enclosure holds a unit as easily as a
    /// sharp one, so the width is what pins its sharpness.
    #[test]
    fn every_maker_holds_a_unit_over_a_box_and_no_wider() {
        let iv = |x: f64| Interval::from_bounds(x, x);
        let wide = |x: f64| Interval::from_bounds(x - 1e-6, x + 1e-6);
        for (lift, at) in [(iv as fn(f64) -> Interval, 0), (wide, 1)] {
            let u = UnitVec2::<Interval>::of_angle(lift(0.7));
            let d = Vec2::new(lift(3.0), lift(1.0));
            // Each maker, and its bound on a point box and on a wide one.
            let cases: [(&str, UnitVec2<Interval>, [f64; 2]); 10] = [
                ("exact_x", UnitVec2::exact_x(), [0.0, 0.0]),
                ("exact_y", UnitVec2::exact_y(), [0.0, 0.0]),
                (
                    "exact_x_sensed",
                    UnitVec2::exact_x_sensed(ArcSweep::Cw),
                    [0.0, 0.0],
                ),
                ("of_angle", u, [1.8e-15, 3.1e-6]),
                ("normalized", UnitVec2::normalized(d), [9e-16, 2.8e-6]),
                ("chord", UnitVec2::chord(d).0, [9e-16, 2.8e-6]),
                ("quarter_turn", u.quarter_turn(), [1.8e-15, 3.1e-6]),
                ("sensed", u.sensed(ArcSweep::Cw), [1.8e-15, 3.1e-6]),
                (
                    "turned_by",
                    u.turned_by(UnitVec2::normalized(d)),
                    [4.3e-15, 6.9e-6],
                ),
                ("reflected_across", u.reflected_across(d), [7.2e-15, 2.1e-5]),
            ];
            for (what, w, bounds) in cases {
                let bound = bounds[at];
                assert!(holds_a_unit(w.get()), "{what}: {:?}", w.get());
                assert!(
                    width(w.get()) <= bound,
                    "{what}: {:?} wider than {bound:e}",
                    w.get()
                );
            }
        }
    }

    /// **A maker's input that names no direction is poison in both
    /// components**, never a non-unit or a unit pointing elsewhere; and
    /// one at the format's far edges, which names a direction, gives it.
    #[test]
    fn a_maker_at_the_formats_edges_is_a_unit_or_poison_whole() {
        let poison = |what: &str, u: UnitVec2<f64>| {
            assert!(
                u.get().x.is_nan() && u.get().y.is_nan(),
                "{what}: {:?}",
                u.get()
            );
        };
        poison(
            "normalized (inf, 1)",
            UnitVec2::normalized(Vec2::new(f64::INFINITY, 1.0)),
        );
        poison(
            "normalized (nan, 1)",
            UnitVec2::normalized(Vec2::new(f64::NAN, 1.0)),
        );
        poison(
            "normalized (0, 0)",
            UnitVec2::normalized(Vec2::new(0.0, 0.0)),
        );
        poison("of_angle(inf)", UnitVec2::of_angle(f64::INFINITY));
        let x = UnitVec2::<f64>::exact_x();
        poison(
            "reflected across (0, 0)",
            x.reflected_across(Vec2::new(0.0, 0.0)),
        );
        poison(
            "reflected across (inf, 1)",
            x.reflected_across(Vec2::new(f64::INFINITY, 1.0)),
        );
        for (what, v) in [("far", 1e160), ("near", 1e-170)] {
            let d = UnitVec2::normalized(Vec2::new(v, v));
            assert!(
                (d.get().x - core::f64::consts::FRAC_1_SQRT_2).abs() <= f64::EPSILON,
                "{what}: the diagonal at {v:e} is a unit: {:?}",
                d.get()
            );
            let r = x.reflected_across(Vec2::new(v, v)).get();
            assert!(
                r.x.abs() <= 4.0 * f64::EPSILON && (r.y - 1.0).abs() <= 4.0 * f64::EPSILON,
                "{what}: +x across the diagonal at {v:e} is +y: {r:?}"
            );
        }
    }

    /// **The crossings say what they are**: within `f64` the bits; up to
    /// `Interval` a sharp enclosure that holds the unit the rounded
    /// numbers stand for; up to `Dual<f64>` the numbers with no tangent;
    /// down to `f64` the point.
    #[test]
    fn each_crossing_is_its_sentence() {
        for v in rounded() {
            let same: UnitVec2<f64> = v.lifted();
            assert_eq!(bits(same.get()), bits(v.get()), "to f64");
            let up: UnitVec2<Interval> = v.lifted();
            assert!(holds_a_unit(up.get()), "to Interval: {:?}", up.get());
            assert!(
                width(up.get()) <= 4.0 * f64::EPSILON,
                "to Interval, sharp: {:?}",
                up.get()
            );
            let jet: UnitVec2<Dual<f64>> = v.lifted();
            assert_eq!(
                (
                    jet.get().x.value.to_bits(),
                    jet.get().x.deriv,
                    jet.get().y.deriv
                ),
                (v.get().x.to_bits(), 0.0, 0.0),
                "to Dual<f64>: the numbers, constant"
            );
            // At four slots too: every slot zero, the value the one
            // slot's, whichever slot a constant tangent could be read in.
            let jets: UnitVec2<crate::Dual64x4> = v.lifted();
            for (c, one) in [(jets.get().x, jet.get().x), (jets.get().y, jet.get().y)] {
                assert_eq!(
                    c.value.to_bits(),
                    one.value.to_bits(),
                    "to four slots: value"
                );
                for i in 0..5 {
                    let slot = c.slot(crate::TangentSlot(i));
                    assert_eq!(slot, (i < 4).then_some(0.0), "to four slots: slot {i}");
                }
            }
            let down = up.value_channel();
            assert!(
                down.get().x.is_nan(),
                "a box wider than a point has no point"
            );
            let point =
                UnitVec2::by_identity(Vec2::new(Interval::from_f64(0.6), Interval::from_f64(0.8)));
            assert_eq!(
                bits(point.value_channel().get()),
                bits(Vec2::new(0.6, 0.8)),
                "down"
            );
        }
    }
}
