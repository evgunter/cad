//! **A unit direction of a plane**, the sketch plane's witness: what a
//! profile records as a line's director or an arc's radial, and what a
//! frame is turned onto ([`RigidMotion::spun_onto`](super::RigidMotion::spun_onto)).
//!
//! # The makers, and only these
//!
//! Each is true at every scalar it admits. Read per scalar: at `f64` the
//! value is the unit to rounding; at `Interval` the box encloses, for
//! every value its inputs enclose, the unit those inputs make; at `Dual`
//! the value channel is the `f64` unit and the tangent is the formula's
//! derivative; at `Sym` the form is the formula itself, which is one
//! over the reals wherever its inputs are defined.
//!
//! - [`UnitVec2::exact_x`], [`UnitVec2::exact_y`] and their sensed
//!   spellings ([`UnitVec2::exact_x_sensed`]): the axes, as literals.
//! - [`UnitVec2::of_angle`]: `(cos θ, sin θ)`, one `sin_cos`.
//! - [`UnitVec2::normalized`] and [`UnitVec2::chord`]: `v/‖v‖`, which
//!   decides nothing: whether `v` has a length is the question of the
//!   gate that owns it, and a zero `v` is poison.
//! - [`UnitVec2::new`]: a vector a user typed, its length decided under
//!   the caller's band, then divided.
//! - `-u` ([`UnitVec2::reversed`]), [`UnitVec2::sensed`], [`UnitVec2::quarter_turn`],
//!   [`UnitVec2::turned_by`] and [`UnitVec2::reflected_across`]: a
//!   unit's image under a rotation or a reflection, each an isometry
//!   over the reals.
//! - One crate-private maker per closed-form identity, each called only
//!   beside the formula that proves it: [`crate::Arc2::from_chord_radials`]
//!   and [`crate::Arc2::radial_from`].
//!
//! No maker takes two numbers on trust, and none accepts a vector
//! within a band of unit.
//!
//! # Crossing scalars
//!
//! The witness's own reads, as [`UnitVec3`](super::UnitVec3)'s: within
//! one [`Witness`](crate::Witness) kind it is carried
//! ([`UnitVec2::map_scalar`]); from `f64` to `Interval` it is the
//! enclosure of `v/|v|`; down to `f64` it is the point value
//! ([`UnitVec2::value_channel`]). Into `Dual` or `Sym` there is no read:
//! a lift there mints the direction again from the lifted points.

use core::ops::Neg;

use crate::arc::ArcSweep;
use crate::linalg::{UnitVec3Error, Vec2, Vec3, decide_unit_direction};
use crate::predicate::{Band, Decide};
use crate::real::Real;
use crate::spline::SpanLocate;

/// **A plane direction that cannot be unnormalized**: the makers the
/// [module docs](self) list are its only spellings. No `PartialEq`:
/// comparison is the predicate layer's.
///
/// The field is not reachable from outside this module:
///
/// ```compile_fail
/// use geom_core::{UnitVec2, Vec2};
/// let u: UnitVec2<f64> = UnitVec2(Vec2::new(3.0, 4.0));
/// ```
///
/// and a bare [`Vec2`] is not a witness, so a door that takes one
/// cannot be handed a vector nobody made unit:
///
/// ```compile_fail
/// use geom_core::{RigidMotion, Vec2};
/// let _ = RigidMotion::<f64>::identity().spun_onto(Vec2::new(5.0, 0.0));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnitVec2<T: Real>(Vec2<T>);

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
    /// holds the unit at every angle the box holds.
    #[must_use]
    pub fn of_angle(theta: T) -> Self {
        let (s, c) = theta.sin_cos();
        Self(Vec2::new(c, s))
    }

    /// **`v` over its own length** ([`Vec2::normalize`]'s prescaled
    /// division), deciding nothing: a unit over the reals wherever `v` is
    /// not zero, poison where it is. At `Interval` the box encloses
    /// `w/‖w‖` for every `w` in `v`'s box that is not zero, and is
    /// unbounded where that box holds zero; the gate that owns `v`'s
    /// length is what keeps a zero out.
    #[must_use]
    pub fn normalized(v: Vec2<T>) -> Self {
        Self(v.normalize())
    }

    /// [`UnitVec2::normalized`] beside `v`'s length, read through the
    /// one prescale ([`Vec2::direction_and_length`]).
    #[must_use]
    pub fn chord(v: Vec2<T>) -> (Self, T) {
        let (d, length) = v.direction_and_length();
        (Self(d), length)
    }

    /// **The opposite direction**: `-self`, exact at every scalar.
    #[must_use]
    pub fn reversed(self) -> Self {
        -self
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
    /// `d` that is not zero, with no root taken; a zero `d` is poison.
    #[must_use]
    pub fn reflected_across(self, d: Vec2<T>) -> Self {
        let u = self.0;
        Self(d * (T::from_f64(2.0) * u.dot(d) / d.norm_squared()) - u)
    }

    /// **A unit by a closed-form identity**, for the formula beside its
    /// one caller to prove: unit over the reals at every value of the
    /// formula's inputs. Not a check, and private to this crate, so a
    /// caller holding two numbers it believes are a unit has a maker to
    /// name instead.
    pub(crate) fn by_identity(v: Vec2<T>) -> Self {
        Self(v)
    }

    /// **This direction at another scalar**, `f` a lift that keeps each
    /// component's point: carried as it is between two scalars of one
    /// [`Witness`](crate::Witness) kind, and from `f64` to `Interval`
    /// the unit nearest the stored one, `v/|v|`, enclosed
    /// ([`Real::enclose_unit`]). Into any other target there is no read:
    /// it fails a debug assertion, and a release build answers the
    /// direction poisoned.
    #[must_use]
    pub fn map_scalar<U: Real>(self, f: impl Fn(T) -> U) -> UnitVec2<U> {
        let v = self.0.map(f);
        if T::WITNESS == U::WITNESS {
            return UnitVec2(v);
        }
        if let Some([x, y, _]) = U::enclose_unit([v.x, v.y, U::zero()]) {
            UnitVec2(Vec2::new(x, y))
        } else {
            debug_assert!(
                false,
                "no read carries a direction into a lane: the target is not a plain enclosure"
            );
            UnitVec2(Vec2::new(crate::poison(), crate::poison()))
        }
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

impl<T: Decide> UnitVec2<T> {
    /// **The deciding maker**, for a vector a user typed: its length a
    /// finite number, not underflowed out of the format, and decided
    /// positive under `band` at the funnel `site`
    /// ([`decide_unit_direction`](super::decide_unit_direction)'s three
    /// questions in its order), then `v` over that length.
    ///
    /// # Errors
    ///
    /// [`UnitVec3Error::NonFiniteLength`], [`UnitVec3Error::UnderflowedLength`],
    /// [`UnitVec3Error::Degenerate`] or [`UnitVec3Error::Escalated`], as
    /// for a 3-D direction.
    pub fn new(v: Vec2<T>, site: &'static str, band: Band) -> Result<Self, UnitVec3Error> {
        // The plane's vector as a space vector in its plane: the same
        // length, so the 3-D decision is this one's.
        let lifted = Vec3::new(v.x, v.y, T::zero());
        let d = decide_unit_direction(lifted, site, band)?;
        Ok(Self(Vec2::new(d.x, d.y)))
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
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::Interval;
    use crate::exact::Expansion;

    /// The exact sign of `x² + y² − 1`.
    fn gram_sign(v: Vec2<f64>) -> f64 {
        let mut e = Expansion::product(v.x, v.x);
        e.add_expansion(&Expansion::product(v.y, v.y));
        e.add(-1.0);
        e.compressed().estimate()
    }

    /// Whether an interval box holds a point at distance one.
    fn holds_a_unit(v: Vec2<Interval>) -> bool {
        use crate::Bounds;
        let near = |i: Interval| {
            if i.lo() <= 0.0 && 0.0 <= i.hi() {
                0.0
            } else {
                i.lo().abs().min(i.hi().abs())
            }
        };
        let far = |i: Interval| i.lo().abs().max(i.hi().abs());
        gram_sign(Vec2::new(near(v.x), near(v.y))) <= 0.0
            && gram_sign(Vec2::new(far(v.x), far(v.y))) >= 0.0
    }

    /// Directions whose `f64` numbers are each a unit only to rounding.
    fn rounded() -> Vec<UnitVec2<f64>> {
        let v = UnitVec2::normalized(Vec2::new(3.0, 1.0));
        let w = UnitVec2::of_angle(0.7);
        assert!(
            gram_sign(v.get()) != 0.0 && gram_sign(w.get()) != 0.0,
            "the fixtures are units only to rounding"
        );
        vec![v, w]
    }

    /// **Each maker's value is a unit at `f64` to rounding, and over a
    /// box it holds a unit**: every maker run at `Interval` on point
    /// boxes of rounded inputs, and on a box around them.
    #[test]
    fn every_maker_holds_a_unit_over_a_box() {
        let iv = |x: f64| Interval::from_bounds(x, x);
        let wide = |x: f64| Interval::from_bounds(x - 1e-6, x + 1e-6);
        for lift in [iv, wide] {
            let u = UnitVec2::<Interval>::of_angle(lift(0.7));
            let d = Vec2::new(lift(3.0), lift(1.0));
            let cases: [(&str, UnitVec2<Interval>); 11] = [
                ("exact_x", UnitVec2::exact_x()),
                ("exact_y", UnitVec2::exact_y()),
                ("exact_x_sensed", UnitVec2::exact_x_sensed(ArcSweep::Cw)),
                ("exact_y_sensed", UnitVec2::exact_y_sensed(ArcSweep::Cw)),
                ("of_angle", u),
                ("normalized", UnitVec2::normalized(d)),
                ("chord", UnitVec2::chord(d).0),
                ("quarter_turn", u.quarter_turn()),
                ("sensed", u.sensed(ArcSweep::Cw)),
                ("turned_by", u.turned_by(UnitVec2::normalized(d))),
                ("reflected_across", u.reflected_across(d)),
            ];
            for (what, w) in cases {
                assert!(holds_a_unit(w.get()), "{what}: {:?}", w.get());
            }
        }
        for v in rounded() {
            let lifted = v.map_scalar(Interval::from_f64);
            assert!(
                holds_a_unit(lifted.get()),
                "f64 to Interval is the enclosure of v/|v|: {:?}",
                lifted.get()
            );
        }
    }

    /// **The crossing within a kind carries the bits, and down to `f64`
    /// reads the point.**
    #[test]
    fn a_crossing_within_a_kind_carries_and_down_reads_the_point() {
        for v in rounded() {
            let same = v.map_scalar(|x| x);
            assert_eq!(same.get().x.to_bits(), v.get().x.to_bits());
            assert_eq!(same.get().y.to_bits(), v.get().y.to_bits());
            let point = Vec2::new(Interval::from_f64(v.get().x), Interval::from_f64(v.get().y));
            let down = UnitVec2::by_identity(point).value_channel();
            assert_eq!(down.get().x.to_bits(), v.get().x.to_bits());
        }
    }

    /// **The deciding maker refuses a zero and divides a length.**
    #[test]
    fn the_deciding_maker_refuses_a_zero_and_divides_a_length() {
        let band = Band::new(1e-9, 1e-6).expect("a band");
        let u = UnitVec2::new(Vec2::new(3.0, 4.0), "test_unit_vec2", band).expect("decided");
        assert_eq!((u.get().x, u.get().y), (0.6, 0.8));
        assert!(matches!(
            UnitVec2::new(Vec2::new(0.0, 0.0), "test_unit_vec2", band),
            Err(UnitVec3Error::Degenerate)
        ));
        assert!(matches!(
            UnitVec2::new(Vec2::new(1e-10, 0.0), "test_unit_vec2", band),
            Err(UnitVec3Error::Degenerate | UnitVec3Error::Escalated(_))
        ));
    }
}
