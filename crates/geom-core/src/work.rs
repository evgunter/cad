//! **A counter of allowed work** (DESIGN `[failure]`, "Every
//! traversal is bounded"): what a question that refines may spend, what
//! it has spent, and what it says when that runs out.
//!
//! - [`Cap`] is a question's constant: its name, its unit, and how many
//!   of the unit the question gets.
//! - [`WorkAllowance`] is what a call allows, handed down from the public
//!   door to the question. It multiplies every cap that reads it
//!   ([`WorkAllowance::of`]).
//! - [`Allowed`] is a cap as one question holds it, and [`Counter`] the
//!   same spent round by round.
//! - [`WorkNeed`] is the least factor at which a question that answered
//!   would have, which goes back beside its answer.
//! - [`Search`] and [`Held`] count what a question's work comes to in one
//!   unit, wherever it is done, a kept result as if it had not been kept
//!   (`count.rs`). The caps here do not read that count: each is in its
//!   search's own steps.
//! - [`RanOut`] is the token left when it runs dry. It is a payload and
//!   no standing: when a loop may say that more work might have answered
//!   is [`crate::descent`]'s ("A cap reached").
//!
//! Not every bound on work is here yet: `geom-brep`'s and `topo`'s
//! searches with a budget and no stall rule keep counters of their own
//! ([`crate::bisect::Budget`] among them).
//!
//! **A search's floor and its cap.** Its floor is where what is left is
//! too small for more work to change what it says; its cap is where it may
//! do no more. A search that ends at both says the floor where what stands
//! at it refuses whatever the rest would say, and the cap otherwise: the
//! test is what more work could change.
//!
//! **A cap decides whether there is an answer, never which**, so nothing
//! here can be read for a value, and the allowance enters no key.

use core::num::NonZeroU32;

mod content;
mod count;

pub use content::Content;
#[cfg(any(test, feature = "read-pins-testing"))]
pub(crate) use count::uncounted;
pub use count::{
    Asked, Held, InTurns, OnceHere, OnceShared, Search, fresh_id, questions_in, work_of,
};
pub(crate) use count::{Asker, Cost, Job, tested};

/// **What a call allows its questions to spend**: a whole factor, at
/// least 1, times each question's own constant. 1 is every cap as its
/// question states it ([`WorkAllowance::ONE`], the default).
///
/// Opaque on purpose: a question asks it for its cap
/// ([`WorkAllowance::of`]), and nothing hands out the factor, so what the
/// allowance holds can change without a signature moving. A refusal says
/// the factor it was made at ([`crate::descent::Capped::factor`]), for
/// its reader.
///
/// **It is handed down for as long as the call runs** (`'a`), so what a
/// caller lends it can be a borrow: its stop is to be one
/// (`work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`).
/// An allowance that is stored lends nothing, `WorkAllowance<'static>`.
///
/// It is an argument, never ambient and never part of a tolerance: a
/// refusal that depends on it is part of what a function returns. It
/// does not reach a budget its caller states itself (a measurement's),
/// nor a bound that is part of a construction ([`Allowed::fixed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorkAllowance<'a> {
    factor: NonZeroU32,
    lent: core::marker::PhantomData<&'a ()>,
}

impl WorkAllowance<'_> {
    /// Every cap as its question states it.
    pub const ONE: Self = Self::times(NonZeroU32::MIN);

    /// Every cap times `factor`.
    #[must_use]
    pub const fn times(factor: NonZeroU32) -> Self {
        Self {
            factor,
            lent: core::marker::PhantomData,
        }
    }

    /// **`cap` under this allowance** ([`Allowed::limit`]).
    #[must_use]
    pub const fn of(self, cap: Cap) -> Allowed {
        Allowed {
            cap,
            factor: Some(self.factor),
        }
    }
}

impl Default for WorkAllowance<'_> {
    fn default() -> Self {
        Self::ONE
    }
}

/// **The least work factor at which an answer would have been given**:
/// what a question returns beside its answer, as the allowance came to it
/// as an argument.
///
/// It is a function of the question's input and not of the factor in
/// force: a cap never picks an answer (the module docs), so a question
/// that answers at one factor spends the same at every larger one, and at
/// a smaller one than this it is refused. That refusal is a cap reached
/// ([`crate::descent::Capped`]), or, after a round that had stopped
/// narrowing, the kernel's limit with the cap as its payload.
///
/// Answers taken together need the largest of their needs
/// ([`Self::and`]), so no order of asking moves it. It is of answers
/// alone: a refusal names its own cap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkNeed {
    factor: NonZeroU32,
}

impl WorkNeed {
    /// Every cap as its question states it is enough: an answer that
    /// asked no question the factor reaches needs this too.
    pub const ONE: Self = Self {
        factor: NonZeroU32::MIN,
    };

    /// The factor.
    #[must_use]
    pub const fn factor(self) -> NonZeroU32 {
        self.factor
    }

    /// What this answer and `other` need together: the larger.
    #[must_use]
    pub fn and(self, other: Self) -> Self {
        self.max(other)
    }
}

/// An answer that nothing was asked for needs [`WorkNeed::ONE`].
impl Default for WorkNeed {
    fn default() -> Self {
        Self::ONE
    }
}

/// What several answers need together ([`WorkNeed::and`]).
impl FromIterator<WorkNeed> for WorkNeed {
    fn from_iter<I: IntoIterator<Item = WorkNeed>>(needs: I) -> Self {
        needs.into_iter().fold(Self::ONE, Self::and)
    }
}

/// **A question's bound on its own work**: a constant beside the
/// question, sized for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cap {
    of: &'static Counted,
    size: usize,
}

/// **What a cap counts.** Apart from its size so that a cap is two words,
/// since a refusal carries it by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Counted {
    /// The cap's name: what a script reads to say which was reached.
    pub name: &'static str,
    /// The unit, a plural, as a refusal says it.
    pub unit: &'static str,
}

impl Cap {
    /// `size` of what `of` counts.
    #[must_use]
    pub const fn new(of: &'static Counted, size: usize) -> Self {
        Self { of, size }
    }

    /// Its name: what a script reads to say which cap was reached.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.of.name
    }

    /// What it counts.
    #[must_use]
    pub const fn unit(self) -> &'static str {
        self.of.unit
    }

    /// Its size at a factor of 1.
    #[must_use]
    pub const fn size(self) -> usize {
        self.size
    }
}

/// **A cap as one question holds it**: its constant times the call's
/// factor ([`WorkAllowance::of`]), or as stated, where no factor reaches
/// it ([`Self::fixed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Allowed {
    cap: Cap,
    factor: Option<NonZeroU32>,
}

impl Allowed {
    /// `cap` as stated, whatever the call allows: a budget its caller
    /// states itself, or a bound whose spending picks a construction,
    /// which is part of that construction. Or a question that no call
    /// hands an allowance yet.
    #[must_use]
    pub const fn fixed(cap: Cap) -> Self {
        Self { cap, factor: None }
    }

    /// The most it allows, in the cap's unit. The product saturates at
    /// the counter's own integer, so a factor past it allows all the
    /// work that can be counted and never less than a smaller one.
    #[must_use]
    pub const fn limit(self) -> usize {
        let factor = match self.factor {
            None => 1,
            // A target whose `usize` holds no `u32` saturates here too.
            Some(factor) if factor.get() as u64 > usize::MAX as u64 => usize::MAX,
            #[allow(clippy::cast_possible_truncation)]
            Some(factor) => factor.get() as usize,
        };
        self.cap.size.saturating_mul(factor)
    }

    /// **The need of a question that answered with `spent` of this cap
    /// used** ([`WorkNeed`]): `spent` over the cap's size, rounded up. For
    /// a cap on one round's object `spent` is the largest object built. A
    /// cap that no factor reaches needs none.
    #[must_use]
    pub fn need(self, spent: usize) -> WorkNeed {
        if self.factor.is_none() {
            return WorkNeed::ONE;
        }
        let times = spent.div_ceil(self.cap.size.max(1));
        // Work past `u32::MAX` caps was allowed only by a saturated limit.
        let times = u32::try_from(times).unwrap_or(u32::MAX);
        WorkNeed {
            factor: NonZeroU32::new(times).unwrap_or(NonZeroU32::MIN),
        }
    }

    /// The token of this cap run dry, with `spent` of it used
    /// ([`RanOut::spent`]).
    #[must_use]
    pub const fn ran_out(self, spent: usize) -> RanOut {
        RanOut {
            allowed: self,
            spent,
        }
    }
}

/// **Cumulative work, spent round by round.** A loop that asks
/// [`Self::admits`] before each round never passes the cap. One that
/// charges work it does whatever is left, and asks only before the round
/// it could decline, passes it by what it did between two asks.
#[derive(Clone, Copy, Debug)]
pub struct Counter {
    allowed: Allowed,
    spent: usize,
}

impl Counter {
    /// `allowed`, none of it spent.
    #[must_use]
    pub const fn new(allowed: Allowed) -> Self {
        Self { allowed, spent: 0 }
    }

    /// Whether a round costing `cost` fits in what is left.
    #[must_use]
    pub const fn admits(&self, cost: usize) -> bool {
        self.spent.saturating_add(cost) <= self.allowed.limit()
    }

    /// Spends `cost`.
    pub const fn spend(&mut self, cost: usize) {
        self.spent = self.spent.saturating_add(cost);
    }

    /// What has been spent.
    #[must_use]
    pub const fn spent(&self) -> usize {
        self.spent
    }

    /// The need of a question that answered on this counter
    /// ([`Allowed::need`]). It is exact where every charge was admitted
    /// ([`Self::admits`]), and may be too large for a loop that charges
    /// work it did not ask for.
    #[must_use]
    pub fn need(&self) -> WorkNeed {
        self.allowed.need(self.spent)
    }

    /// The token of this counter run dry.
    #[must_use]
    pub const fn ran_out(&self) -> RanOut {
        self.allowed.ran_out(self.spent)
    }
}

/// **A cap run dry**: which, how much it allowed, how far the loop got
/// under it, and the factor in force.
///
/// A payload, and no advice: whether more work would help is what
/// [`crate::descent::Capped`] adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RanOut {
    allowed: Allowed,
    spent: usize,
}

impl RanOut {
    /// The cap.
    #[must_use]
    pub const fn cap(self) -> Cap {
        self.allowed.cap
    }

    /// What was allowed, the factor applied.
    #[must_use]
    pub const fn allowed(self) -> usize {
        self.allowed.limit()
    }

    /// How far the loop got before the round that did not fit, in the
    /// cap's unit: all rounds together for a cumulative budget
    /// ([`Counter::ran_out`]), and the last object built for a cap on one
    /// round's object ([`Allowed::ran_out`]). Past [`Self::allowed`]
    /// where the loop charges work it cannot decline ([`Counter`]).
    #[must_use]
    pub const fn spent(self) -> usize {
        self.spent
    }

    /// The factor in force, or `None` where no factor reaches the cap.
    #[must_use]
    pub const fn factor(self) -> Option<NonZeroU32> {
        self.allowed.factor
    }
}

/// The stop as a clause, for the refusal that carries it to finish: what
/// was being read, and its ending, are that refusal's.
impl core::fmt::Display for RanOut {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the kernel's bound of {} {} ran out",
            self.allowed(),
            self.cap().unit()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Allowed, Cap, Counted, Counter, WorkNeed};
    use crate::test_support::work_factor as times;
    use core::num::NonZeroU32;

    const CAP: Cap = Cap::new(
        &Counted {
            name: "a_cap",
            unit: "steps",
        },
        10,
    );

    #[test]
    fn the_counter_admits_a_round_that_spends_it_exactly() {
        let mut work = Counter::new(times(2).of(CAP));
        assert!(work.admits(20) && !work.admits(21));
        work.spend(4);
        assert!(work.admits(16) && !work.admits(17));
        let out = work.ran_out();
        assert_eq!((out.allowed(), out.spent()), (20, 4));
        assert_eq!(out.factor(), NonZeroU32::new(2));
    }

    /// Neither the product nor the spending wraps: a factor past the
    /// counter's integer allows all of it, never less than a smaller one.
    #[test]
    fn a_factor_past_the_counters_integer_saturates() {
        let huge = Cap::new(
            &Counted {
                name: "huge",
                unit: "steps",
            },
            usize::MAX / 2,
        );
        assert_eq!(times(3).of(huge).limit(), usize::MAX);
        assert_eq!(times(u32::MAX).of(huge).limit(), usize::MAX);
        let mut work = Counter::new(times(3).of(huge));
        work.spend(usize::MAX);
        work.spend(7);
        assert_eq!(work.spent(), usize::MAX);
    }

    #[test]
    fn a_fixed_cap_reads_no_factor() {
        let fixed = Allowed::fixed(CAP);
        assert_eq!((fixed.limit(), fixed.ran_out(3).factor()), (10, None));
    }

    /// The need is the least factor whose limit holds what was spent,
    /// whatever factor was in force, and none for a cap that no factor
    /// reaches. Mutant: rounded down, 11 of 10 needs 1.
    #[test]
    fn the_need_is_the_least_factor_that_allows_what_was_spent() {
        for (spent, need) in [(0, 1), (1, 1), (10, 1), (11, 2), (20, 2), (21, 3)] {
            for factor in [3, 7] {
                let got = times(factor).of(CAP).need(spent).factor();
                assert_eq!(got.get(), need, "{spent} at {factor}");
                assert!(times(need).of(CAP).limit() >= spent);
                assert!(need == 1 || times(need - 1).of(CAP).limit() < spent);
            }
            assert_eq!(Allowed::fixed(CAP).need(spent), WorkNeed::ONE);
        }
        let most = times(u32::MAX).of(CAP).need(usize::MAX);
        assert_eq!(most.factor().get(), u32::MAX);
        let of = |spent| times(9).of(CAP).need(spent);
        assert_eq!(
            [of(5), of(31), of(12)].into_iter().collect::<WorkNeed>(),
            of(31)
        );
    }
}
