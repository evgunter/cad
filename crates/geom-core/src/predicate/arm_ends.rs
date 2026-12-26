//! **An arm read over a box, by its two ends** (the crate README, "Levers
//! and extents", DL5.2): [`ArmEnds`], and [`SupSpeedEnds`] for a parameter's
//! metres, each with the margin a decision reads at both.

use super::{EndTerm, Lever, Margin, SupSpeed, TwoEnds};
use crate::real::Real;
use crate::spline::SpanLocate;

/// **A lever arm over a box**: the least arm of any member, and the
/// longest. A bound answers only on the side that it bounds, so a definite
/// sign is claimed at the least arm and a `Zero` at the longest
/// ([`Margin::levered_between`]). An arm that is one number for the run has
/// equal ends: no split of the box moves it.
#[derive(Debug, Clone, Copy)]
pub struct ArmEnds {
    least: Lever<f64>,
    longest: Lever<f64>,
}

impl ArmEnds {
    /// The arm between `least` and `longest`. Ends the wrong way round
    /// bound nothing, and every margin levered at them is poison.
    #[must_use]
    pub fn new(least: Lever<f64>, longest: Lever<f64>) -> Self {
        Self { least, longest }
    }

    /// The least arm of any member.
    #[must_use]
    pub fn least(self) -> Lever<f64> {
        self.least
    }

    /// The longest arm of any member.
    #[must_use]
    pub fn longest(self) -> Lever<f64> {
        self.longest
    }

    /// The arm's magnitude ([`Lever::magnitude`]) at every member.
    #[must_use]
    pub(crate) fn magnitude(self) -> Self {
        let (least, longest) = (self.least.magnitude(), self.longest.magnitude());
        if self.least.0 >= 0.0 {
            Self::new(least, longest)
        } else if self.longest.0 <= 0.0 {
            Self::new(longest, least)
        } else {
            Self::new(Lever(0.0), least.max(longest))
        }
    }
}

/// **A sup speed over a box**, by its two ends: the least and the greatest
/// that the bound is at a member. Neither the bound's tangent nor its
/// expression goes with them, since a bound certifies and does not flow
/// (DL5.2). At a point the two are the bound itself.
///
/// - What is metered for an envelope takes the greatest
///   ([`SupSpeedEnds::greatest`]).
/// - A decision reads both ([`Margin::metered_sup_between`]): the greatest
///   alone shows what is in the band for every member, and nothing past it.
///
/// Both ends are NaN where the speed certifies none, and an infinite one
/// makes no number beside a span of zero, so either refuses.
#[derive(Debug, Clone, Copy)]
pub struct SupSpeedEnds {
    least: SupSpeed<f64>,
    greatest: SupSpeed<f64>,
}

impl SupSpeedEnds {
    /// `rate`'s ends over the box it is computed on.
    pub fn of<T: SpanLocate>(rate: SupSpeed<T>) -> Self {
        let (least, greatest) = rate
            .get()
            .structure_ends()
            .map_or((f64::NAN, f64::NAN), crate::Ends::pair);
        Self {
            least: SupSpeed::new(least),
            greatest: SupSpeed::new(greatest),
        }
    }

    /// The bound for every member of the box.
    #[must_use]
    pub fn greatest(self) -> SupSpeed<f64> {
        self.greatest
    }
}

impl From<SupSpeed<f64>> for SupSpeedEnds {
    /// One number for every member.
    fn from(rate: SupSpeed<f64>) -> Self {
        Self {
            least: rate,
            greatest: rate,
        }
    }
}

impl<T: Real> Margin<T> {
    /// Door: [`Margin::metered_sup`] at **a sup speed read over a box**:
    /// `span · rate`, decided where the least and the greatest speed give
    /// one sign. A `Zero` holds of the metres themselves. A definite sign
    /// says only that every member's bound is past the band, as it does at
    /// [`Margin::metered_sup`].
    pub fn metered_sup_between(span: T, rate: SupSpeedEnds) -> Margin<T, TwoEnds> {
        Margin {
            reading: span,
            terms: TwoEnds(EndTerm::Scale {
                lo: rate.least.0,
                hi: rate.greatest.0,
            }),
        }
    }

    /// Door: [`Margin::levered_at`] at **an arm read over a box**:
    /// `x · arm`, decided where the least and the longest arm give one
    /// sign.
    pub fn levered_between(x: T, arm: ArmEnds) -> Margin<T, TwoEnds> {
        Margin {
            reading: x,
            terms: TwoEnds(EndTerm::Scale {
                lo: arm.least.0,
                hi: arm.longest.0,
            }),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::interval::Interval;
    use crate::k_stats;
    use crate::predicate::Band;
    use crate::predicate::{Decide, Decided, Indeterminate, MarginDiag, MarginTerms, Sign};
    use crate::test_support::fixture_lever;

    crate::decisions! {
        /// What this file's rows decide.
        enum EndsAsked {
            ArmEndsRows,
        }
    }

    fn read<T: Decide, A: MarginTerms>(m: Margin<T, A>) -> Result<Decided, Indeterminate> {
        let band = Band::new(1e-9, 1e-8).unwrap();
        k_stats::decide_reported(EndsAsked::ArmEndsRows, m, band).map_err(|e| e.erased())
    }

    fn between(lo: f64, hi: f64) -> ArmEnds {
        ArmEnds::new(fixture_lever(lo), fixture_lever(hi))
    }

    /// Two ends as a point scalar's refusal holds them.
    fn at_a_point(lo: f64, hi: f64) -> MarginDiag {
        MarginDiag::enclosure(lo, hi).ends_held_at(crate::Witness::Inexact)
    }

    /// **Two ends answer the sign that both show**: a definite one is read
    /// at the end nearer zero, a `Zero` at the farther, and ends that part
    /// are undecided over both, whichever door formed the margin.
    #[test]
    fn two_ends_answer_the_sign_on_which_they_agree() {
        for (x, sign, rests_on) in [
            (1.0, Sign::Positive, 2.0),
            (-1.0, Sign::Negative, -2.0),
            (1e-10, Sign::Zero, 4e-10),
        ] {
            let got = read(Margin::levered_between(x, between(2.0, 4.0))).unwrap();
            assert_eq!((got.sign, got.margin), (sign, MarginDiag::value(rests_on)));
        }
        let parted = read(Margin::levered_between(1e-9, between(0.5, 100.0))).unwrap_err();
        assert_eq!(parted.margin, at_a_point(5e-10, 1e-9 * 100.0));
        let less = |x: f64| read(Margin::of(x).less_between(1.0, 2.0));
        assert_eq!(less(5.0).unwrap().margin, MarginDiag::value(3.0));
        assert_eq!(less(0.0).unwrap().margin, MarginDiag::value(-1.0));
        assert_eq!(less(1.5).unwrap_err().margin, at_a_point(-0.5, 0.5));
    }

    /// **Equal ends are the one number's own margin**, its refusals with
    /// it, and those final: every member has that number, so a split moves
    /// the reading alone. At an allowance, which cannot say that its bound
    /// is every member's, the same scaled margin stays open. Ends the wrong
    /// way round or poisoned decide nothing.
    #[test]
    fn equal_ends_are_one_number_and_disordered_ends_are_none() {
        for x in [1.0, 1e-10, 5e-9, -5e-9] {
            let arm = fixture_lever(1.0);
            let x = Interval::from_f64(x);
            let at_one = |x: Interval| read(Margin::of(x));
            assert_eq!(read(Margin::levered_between(x, arm.into())), at_one(x));
            assert_eq!(read(Margin::of(x).less_between(0.0, 0.0)), at_one(x));
        }
        let sliver = Interval::from_f64(5e-9);
        let refused = |m| read(m).unwrap_err().terminal_sliver;
        assert!(refused(Margin::levered_between(
            sliver,
            fixture_lever(1.0).into()
        )));
        assert!(
            !read(Margin::levered_at(sliver, fixture_lever(1.0)))
                .unwrap_err()
                .terminal_sliver
        );
        let straddling = Interval::from_bounds(5e-9, 5e-8);
        assert!(!refused(Margin::levered_between(
            straddling,
            fixture_lever(1.0).into()
        )));
        for (lo, hi) in [(2.0, 1.0), (f64::NAN, 1.0), (1.0, f64::NAN)] {
            let got = read(Margin::levered_between(1.0, between(lo, hi))).unwrap_err();
            assert_eq!(got.margin, MarginDiag::INVALID);
        }
    }

    /// **A gap metered at a box's sup speed is decided by its members**:
    /// zero where the greatest speed keeps it in the band, definite where
    /// the least takes it past, and open between. The ends are the box's at
    /// `Interval` and the value's at a dual, and a speed that is no number
    /// has none.
    #[test]
    fn a_gap_at_a_boxs_sup_speed_is_decided_where_its_members_agree() {
        use crate::{Dual64, SupSpeed};
        fn over<T: crate::spline::SpanLocate>(rate: T) -> SupSpeedEnds {
            SupSpeedEnds::of(SupSpeed::new(rate))
        }
        let boxed = over(Interval::from_bounds(1.0, 100.0));
        assert_eq!(boxed.greatest().get(), 100.0);
        for x in [Interval::from_f64, |x: f64| Interval::from_bounds(x, x)] {
            let at = |gap: f64| read(Margin::metered_sup_between(x(gap), boxed));
            assert_eq!(at(1e-12).unwrap().sign, Sign::Zero);
            assert_eq!(at(-1e-7).unwrap().sign, Sign::Negative);
            let parted = at(5e-10).unwrap_err();
            assert!(!parted.terminal_sliver, "a member closes and one does not");
        }
        // The same gap at each member's own speed.
        let member = |rate: f64| read(Margin::metered_sup_between(5e-10, over(rate)));
        assert_eq!(member(1.0).unwrap().sign, Sign::Zero);
        assert_eq!(member(100.0).unwrap().sign, Sign::Positive);
        assert_eq!(over(Dual64::new(2.0, 7.0)).greatest().get(), 2.0);
        for rate in [f64::NAN, f64::INFINITY] {
            let refused = read(Margin::metered_sup_between(0.0, over(rate))).unwrap_err();
            assert!(refused.margin.is_invalid(), "{rate}");
        }
        let unbounded = over(Interval::from_bounds(1.0, f64::INFINITY));
        assert!(read(Margin::metered_sup_between(Interval::zero(), unbounded)).is_err());
    }

    /// **A refusal over two ends is final only where every member's margin
    /// is in one sliver**: not where the ends part, and not where they lie
    /// in the two slivers either side of zero.
    #[test]
    fn a_refusal_over_two_ends_is_final_in_one_sliver_alone() {
        let x = |at: f64| Interval::from_f64(at);
        let refused = |m| read(m).unwrap_err().terminal_sliver;
        assert!(refused(Margin::levered_between(x(2e-9), between(1.0, 2.0))));
        assert!(!refused(Margin::levered_between(
            x(2e-9),
            between(1.0, 50.0)
        )));
        assert!(!refused(Margin::of(x(0.0)).less_between(-5e-9, 5e-9)));
    }
}
