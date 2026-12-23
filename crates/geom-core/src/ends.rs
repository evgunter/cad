//! **The two ends of a value that certifies.** A value's enclosure is
//! `[lo, hi]`; where the computation behind it left a domain, interval
//! arithmetic clamps and carries on (`sqrt([−1, 4])` is `[0, 2]`), and
//! the ends describe a different expression from the one asked for. So
//! reading ends is a question that can be refused
//! ([`Bounds::ends`](crate::Bounds::ends)), and [`Ends`] is its answer:
//! holding one is holding the proof that the value was asked.

use crate::interval::Interval;

/// **The ends `lo ≤ hi` of a value that certifies**: every real the
/// value stands for lies in `[lo, hi]`, and the computation behind it
/// was defined on its whole input box. Neither end is NaN; an end may be
/// infinite, a sound bound that bounds nothing.
///
/// Only a scalar makes one ([`Bounds::ends`](crate::Bounds::ends),
/// [`CertifiedEnclosure::certified_bracket`](crate::CertifiedEnclosure::certified_bracket)),
/// so a field typed `Ends` says its value was asked when it was stored:
///
/// ```compile_fail,E0451
/// let made = geom_core::Ends { lo: 0.0, hi: 2.0 };
/// ```
///
/// It has no arithmetic. A bound computed from two values goes back
/// through [`Interval`] (`Interval::from(ends)`), which rounds outward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ends {
    lo: f64,
    hi: f64,
}

impl Ends {
    /// The scalars' constructor: `None` for a pair that is no bracket.
    /// Whether the value certifies is the calling scalar's to have asked.
    pub(crate) fn of(lo: f64, hi: f64) -> Option<Self> {
        (lo <= hi).then_some(Self { lo, hi })
    }

    /// The infimum: no value stood for lies below it.
    #[must_use]
    pub const fn lo(self) -> f64 {
        self.lo
    }

    /// The supremum: no value stood for lies above it.
    #[must_use]
    pub const fn hi(self) -> f64 {
        self.hi
    }

    /// Both ends, `(lo, hi)`.
    #[must_use]
    pub const fn pair(self) -> (f64, f64) {
        (self.lo, self.hi)
    }

    /// An upper bound on `hi − lo`: the difference stepped one ulp up,
    /// since it is inexact in general; zero for a point, and `+∞` for an
    /// infinite side.
    #[must_use]
    // Equality of the two stored ends, as in [`Ends::point`].
    #[allow(clippy::float_cmp)]
    pub fn width(self) -> f64 {
        if self.lo == self.hi {
            return 0.0;
        }
        (self.hi - self.lo).next_up()
    }

    /// The magnitude, `max |x|`: no value stood for is larger.
    #[must_use]
    pub fn mag(self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }

    /// The distance from zero, `min |x|`: no value stood for is nearer
    /// zero. Zero where the ends straddle or touch it.
    #[must_use]
    pub fn mig(self) -> f64 {
        if self.lo > 0.0 {
            self.lo
        } else if self.hi < 0.0 {
            -self.hi
        } else {
            0.0
        }
    }

    /// The one number the ends hold, where they are equal.
    #[must_use]
    // Equality of the two stored ends, which are never NaN: a point's are
    // one number, and `−0` and `0` are the one real both stand for.
    #[allow(clippy::float_cmp)]
    pub fn point(self) -> Option<f64> {
        (self.lo == self.hi).then_some(self.lo)
    }
}

/// The ends as an enclosure to compute with, decorated `Def`: what
/// [`Ends`] promises and no more. An infinite point is no interval, and
/// converts to a refusal.
impl From<Ends> for Interval {
    fn from(ends: Ends) -> Self {
        Self::at_most_defined(ends.lo, ends.hi)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::float_cmp)]
mod tests {
    use crate::real::{Bounds, CertifiedEnclosure as _, Real};
    use crate::spline::SpanLocate as _;
    use crate::{Dual64, DualInterval, Interval, Sym};

    /// `sqrt([−1, 4])`: ends `[0, 2]` that do not certify.
    fn clamped() -> Interval {
        Interval::from_bounds(-1.0, 4.0).sqrt()
    }

    fn pair(ends: Option<super::Ends>) -> Option<(f64, f64)> {
        ends.map(super::Ends::pair)
    }

    /// A clamped enclosure refuses its ends at `Interval` and at every
    /// wrapper over it, where the unasked read still answers them.
    #[test]
    fn a_clamped_enclosure_refuses_its_ends_at_every_wrapper() {
        assert_eq!(clamped().structure_bracket(), Some((0.0, 2.0)));
        assert_eq!(pair(clamped().ends()), None);
        assert_eq!(pair(Sym::opaque(clamped()).ends()), None);
        assert_eq!(pair(DualInterval::constant(clamped()).ends()), None);
        let sound = Interval::from_bounds(-1.0, 4.0);
        assert_eq!(pair(sound.ends()), Some((-1.0, 4.0)));
        assert_eq!(pair(Sym::opaque(sound).ends()), Some((-1.0, 4.0)));
        assert_eq!(
            pair(DualInterval::constant(sound).ends()),
            Some((-1.0, 4.0))
        );
    }

    #[test]
    fn a_point_scalar_answers_its_value_and_refuses_nan() {
        assert_eq!(pair(0.5_f64.ends()), Some((0.5, 0.5)));
        assert_eq!(
            pair(f64::INFINITY.ends()),
            Some((f64::INFINITY, f64::INFINITY))
        );
        assert_eq!(pair(f64::NAN.ends()), None);
        assert_eq!(pair(Dual64::new(0.5, f64::NAN).ends()), Some((0.5, 0.5)));
        assert_eq!(pair(Interval::from_f64(f64::NAN).ends()), None);
    }

    /// The certifying scalars answer the two asked reads alike.
    #[test]
    fn the_certified_bracket_is_the_ends() {
        for x in [
            clamped(),
            Interval::from_bounds(-1.0, 4.0),
            Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY),
            Interval::from_f64(f64::NAN),
        ] {
            assert_eq!(pair(x.ends()), x.certified_bracket());
        }
    }

    /// The middle answers on a clamped value, and has none at poison or
    /// where it is not finite.
    #[test]
    fn the_middle_is_any_finite_middle_and_asks_no_certificate() {
        assert_eq!(clamped().middle(), Some(1.0));
        assert_eq!(0.5_f64.middle(), Some(0.5));
        assert_eq!(f64::NAN.middle(), None);
        assert_eq!(f64::INFINITY.middle(), None);
        assert_eq!(
            Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY).middle(),
            None
        );
        assert_eq!(Interval::from_bounds(1.0, f64::INFINITY).middle(), None);
    }

    #[test]
    fn the_measures_read_the_nearest_and_farthest_member() {
        let read = |lo, hi| {
            let e = Interval::from_bounds(lo, hi).ends().unwrap();
            (e.width(), e.mig(), e.mag(), e.point())
        };
        assert_eq!(read(1.0, 3.0), (2.0_f64.next_up(), 1.0, 3.0, None));
        assert_eq!(read(-3.0, -1.0), (2.0_f64.next_up(), 1.0, 3.0, None));
        assert_eq!(read(-3.0, 1.0), (4.0_f64.next_up(), 0.0, 3.0, None));
        assert_eq!(read(2.0, 2.0), (0.0, 2.0, 2.0, Some(2.0)));
    }

    /// Ends go back into arithmetic at `Def`, and an infinite point,
    /// which is no interval, as a refusal.
    #[test]
    fn ends_convert_to_an_enclosure_capped_at_def() {
        let back = Interval::from(Interval::from_bounds(1.0, 2.0).ends().unwrap());
        assert_eq!(pair(back.ends()), Some((1.0, 2.0)));
        assert_eq!(back.decoration(), interval_transcendentals::Decoration::Def);
        assert!(!Interval::from(f64::INFINITY.ends().unwrap()).is_certified());
    }
}
