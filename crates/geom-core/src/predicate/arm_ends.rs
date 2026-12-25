//! **An arm read over a box, by its two ends** (the crate README, "Levers
//! and extents", DL5.2): [`ArmEnds`], and the margins a decision reads at
//! both.

use super::{
    Against, Allowance, Decide, Decided, Indeterminate, Lever, Margin, MarginDiag, MarginTerms,
    Sign, Term, sealed,
};
use crate::real::Real;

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

impl From<Lever<f64>> for ArmEnds {
    /// One number for every member.
    fn from(arm: Lever<f64>) -> Self {
        Self::new(arm, arm)
    }
}

/// **The two ends of the bound in a margin**
/// ([`Margin::levered_between`], [`Margin::less_between`]).
#[derive(Debug, Clone, Copy)]
pub struct BoundEnds {
    lo: f64,
    hi: f64,
    /// What each end does to the reading.
    term: fn(f64) -> Term,
}

impl MarginTerms for BoundEnds {}

impl sealed::Sealed for BoundEnds {
    /// The sign on which both ends agree. The margin runs one way in the
    /// bound, so its two ends hold every member's. Where they do not agree
    /// the decision is undecided over the hull of the two.
    ///
    /// **A refusal is final only where no split of the box can change it.**
    /// A split narrows the ends as well as the reading, so that is where
    /// every member's margin lies in one sliver: each end's refusal is
    /// final, and both are on one side of zero. Equal ends are one number,
    /// which no split moves, so a refusal there is final where the
    /// reading's own is at that number. (An [`Allowance`] knows one end of
    /// its bound, and a smaller box may have a smaller one.)
    fn sign_of<T: Decide>(self, reading: T, against: Against) -> Result<Decided, Indeterminate> {
        let Self { lo, hi, term } = self;
        let at = |bound: f64| Allowance(term(bound)).apply(reading).sign_within(against);
        // One number, or ends that bound nothing.
        let ordered = lo <= hi;
        if !ordered || lo.to_bits() == hi.to_bits() {
            return at(if ordered { hi } else { f64::NAN });
        }
        let ends = [lo, hi].map(at);
        if let [Ok(a), Ok(b)] = &ends
            && a.sign == b.sign
        {
            // What the agreed sign rests on: a `Zero` on the farther of the
            // two from zero, proven where both are, and a definite sign on
            // the nearer.
            let farther = a.margin.worst(b.margin);
            return Ok(match a.sign {
                Sign::Zero => Decided {
                    sign: Sign::Zero,
                    margin: farther,
                },
                Sign::Positive | Sign::Negative if farther == a.margin => *b,
                Sign::Positive | Sign::Negative => *a,
            });
        }
        let margin = |end: &Result<Decided, Indeterminate>| match end {
            Ok(d) => d.margin,
            Err(e) => e.margin,
        };
        let hull = margin(&ends[0])
            .hull(margin(&ends[1]))
            .unwrap_or(MarginDiag::INVALID);
        let in_one_sliver = ends
            .iter()
            .all(|end| matches!(end, Err(e) if e.terminal_sliver))
            && !hull.holds_zero();
        Err(Indeterminate {
            margin: hull,
            band: against.band(),
            predicate: None,
            terminal_sliver: in_one_sliver,
        })
    }
}

impl<T: Real> Margin<T> {
    /// Door: [`Margin::levered_at`] at **an arm read over a box**:
    /// `x · arm`, decided where the least and the longest arm give one
    /// sign.
    pub fn levered_between(x: T, arm: ArmEnds) -> Margin<T, BoundEnds> {
        Margin {
            reading: x,
            terms: BoundEnds {
                lo: arm.least.0,
                hi: arm.longest.0,
                term: Term::Scale,
            },
        }
    }

    /// **This margin less a quantity between two `f64` bounds**: decided
    /// where the reading less either bound gives one sign.
    pub fn less_between(self, lo: f64, hi: f64) -> Margin<T, BoundEnds> {
        Margin {
            reading: self.reading,
            terms: BoundEnds {
                lo,
                hi,
                term: Term::Less,
            },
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
        assert_eq!(parted.margin, MarginDiag::enclosure(5e-10, 1e-9 * 100.0));
        let less = |x: f64| read(Margin::of(x).less_between(1.0, 2.0));
        assert_eq!(less(5.0).unwrap().margin, MarginDiag::value(3.0));
        assert_eq!(less(0.0).unwrap().margin, MarginDiag::value(-1.0));
        assert_eq!(
            less(1.5).unwrap_err().margin,
            MarginDiag::enclosure(-0.5, 0.5)
        );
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
