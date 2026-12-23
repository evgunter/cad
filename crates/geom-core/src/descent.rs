//! **The stop rule of a certify-and-refine loop.** A loop that refines
//! until a certified bound clears its target stops, short of that, on
//! one of two questions: is refinement still paying, and is the work
//! bounded? Four loops answer both here, each keeping its own body, its
//! own units and its own action on an idle round: `geom-brep`'s offset
//! fit (`offset_fit`), its limb 2's hull subdivision
//! (`ssi::certify::subdivide`) and its limb 3's cover of a carrier at a
//! rung (`ssi::certify`, its bound the widest box still to halve, the
//! one whose stall is a backstop no row reaches), and `topo`'s
//! clearance engine's bracket of two faces that share nothing
//! (`topo::clearance`'s `least_distance`, its bound the bracket's
//! width). The bracket's round halves one cell of a pair on one axis,
//! not the whole object, so its two idle rounds are weaker evidence
//! that refinement has stopped paying than the other loops' are. The
//! quadrature lanes in `geom-brep`'s `props::quad` take the cumulative
//! budget ([`Counter`]) as their budget stop. None of those lanes takes
//! the stall today: each splits a round's width into the part a later
//! round removes and the part none does, so refinement stopping paying
//! is a reading of the round itself (`props::quad::Run`'s floor). The
//! stall stays the backstop the measure door's R2 names, for a lane
//! that cannot split the two. Not every such loop reads this home:
//! `geom-brep`'s `ssi::refine::refine_by_certificate` compares each
//! round with the previous one and is bounded by the march's step wall.
//! Nor does `topo::clearance`'s reading of a part's distance to a face
//! beside what two faces share (`part_distance::STALL_CUTS`): it keeps
//! a bracket of two ends, not one bound, and its round cuts one pair of
//! a frontier, so a round that moves neither end is the common case
//! while pairs tied at the least low are worked through. Its stall
//! counts cuts whose halves do not rise off their pair's low (by a
//! share of it, where it is below zero), at a patience measured in cuts
//! rather than this module's [`PATIENCE`].
//!
//! - **Paying** is measured against the LOWEST certified bound any
//!   round reached ([`Descent`]): a round that does not lower it is
//!   idle, and the loop stalls on its [`PATIENCE`]th idle round in a
//!   row. Before any round's bound is finite no round is idle, since a
//!   bound falling from `+∞` is converging.
//! - **Work** has two bounds, each in the loop's own units: a cap on
//!   the object one round builds (a grid's sample count, a composite's
//!   cuts), and a cumulative budget on all rounds together
//!   ([`Counter`]), which bounds the wait where the cap bounds only the
//!   size.
//! - **Precedence** ([`Descent::stop`]): where a stall and a wall both
//!   end one round, the stall speaks. It is the finding about the
//!   request; a wall says only that the loop ran out before learning
//!   more. Every stop of the three loops in `geom-brep` goes through it.
//!   The clearance bracket's stall does, and so does its pair budget
//!   where a round refuses a split for it; a round that would not fit
//!   the budget at all is not started, by the walk the bracket shares
//!   with `topo::clearance`'s `min_separation`, and stops it as a wall.
//! - **Whether more work might have answered** ([`Descent::capped`]) is
//!   said only where the last round still lowered the bound. A wall
//!   after an idle round is neither finding: the loop has not stalled
//!   yet, and nothing shows that it was still being paid. DESIGN
//!   `[failure]` reads that as the kernel's limit, and so the loop's
//!   refusal carries the token alone.

#[cfg(doc)]
use crate::work::Counter;
use crate::work::{Cap, RanOut, WorkAllowance};
use core::num::NonZeroU32;

/// How many idle rounds in a row stop a loop: it stops on the second,
/// so one is let pass.
///
/// One is let pass because a single round that does not lower the
/// lowest bound says nothing. Near the arithmetic's floor every round
/// rebuilds its object afresh and the rounding moves the bound either
/// way, and a refinement whose prediction was wrong for one round (the
/// offset fit's direction rule) is corrected by the round after it,
/// which is each loop's own idle-1 action. Two in a row is the
/// evidence that refinement has stopped paying: stopping on one would
/// refuse loops that are still converging, and waiting for more pays a
/// whole round each time for what the lowest bound already reports.
pub const PATIENCE: usize = 2;

/// The lowest certified bound a loop's rounds reached, what was
/// reached on it, and how many rounds in a row have not lowered it.
/// It exists from the first round on, so it always has a lowest bound.
#[derive(Debug)]
pub struct Descent<T> {
    lowest: (f64, T),
    idle: usize,
}

impl<T> Descent<T> {
    /// The tracker after a round that reported `bound` on `at`, from
    /// `before`, the tracker after the round before it (`None` before
    /// the first round).
    ///
    /// A round lowers the lowest bound when it is strictly smaller than
    /// a finite lowest bound, or finite where the lowest is not; it is
    /// idle when it does not lower a finite lowest bound, so an equal
    /// bound, a NaN or `+∞` is idle and the older `at` is kept (the
    /// first round to reach the minimum). While the lowest bound is not
    /// finite no round is idle, and a round that is not finite either
    /// keeps the older `at`.
    pub fn after(before: Option<Self>, bound: f64, at: T) -> Self {
        let Some(mut d) = before else {
            return Self {
                lowest: (bound, at),
                idle: 0,
            };
        };
        let low = d.lowest.0;
        if low.is_finite() {
            if bound < low {
                d.lowest = (bound, at);
                d.idle = 0;
            } else {
                d.idle += 1;
            }
        } else if bound.is_finite() {
            d.lowest = (bound, at);
        }
        d
    }

    /// How many rounds in a row, the last included, have not lowered
    /// the lowest finite bound.
    pub fn idle(&self) -> usize {
        self.idle
    }

    /// The stop the last round ends on, if any. `exhausted` is the
    /// loop's own evidence that refinement cannot go on (nothing left
    /// to refine, or nothing to steer by), which stops it as the stall
    /// does; `wall` is a work bound the next round would pass. A stall
    /// speaks over a wall.
    pub fn stop<W>(&self, exhausted: bool, wall: Option<W>) -> Option<Stop<W>> {
        if exhausted || self.idle >= PATIENCE {
            Some(Stop::Stall)
        } else {
            wall.map(Stop::Wall)
        }
    }

    /// **The standing of a loop that `out` stopped after this round**:
    /// a cap reached, where the round lowered the lowest bound, so that
    /// refining still narrowed the question when the work ran out.
    /// `None` where it did not, and where no factor reaches the cap,
    /// since no allowance would then answer.
    #[must_use]
    pub fn capped(&self, out: RanOut) -> Option<Capped> {
        if self.idle == 0 && self.lowest.0.is_finite() {
            Capped::of(out)
        } else {
            None
        }
    }

    /// **The standing of a loop whose first round `out` does not
    /// admit**: a cap reached. The allowed work is all that stopped it,
    /// since a loop that has run no round cannot have stopped narrowing.
    /// `None` where something was spent, or no factor reaches the cap.
    #[must_use]
    pub fn not_begun(out: RanOut) -> Option<Capped> {
        if out.spent() == 0 {
            Capped::of(out)
        } else {
            None
        }
    }

    /// The lowest bound reached and what it was first reached on: the
    /// first round's where no round's bound was finite.
    pub fn lowest(&self) -> (f64, &T) {
        (self.lowest.0, &self.lowest.1)
    }

    /// [`Self::lowest`], by value.
    pub fn into_lowest(self) -> (f64, T) {
        self.lowest
    }
}

/// **A cap reached** (DESIGN `[failure]`): the allowed work ran out
/// while refining still narrowed the question, so a larger allowance may
/// answer it. The payload of [`crate::ladder::Refusal::Capped`].
///
/// **What the types hold:** it is made only through a [`Descent`]
/// ([`Descent::capped`], [`Descent::not_begun`]), out of a token whose
/// cap the call's factor reaches, and never written as a literal (below).
///
/// **What stays a rule for whoever writes a loop:** the `Descent` is the
/// loop's own, fed every round's bound, with its stall asked first
/// ([`Descent::stop`]). No type stops a loop from making a `Descent` of
/// one round on the spot. A loop with neither a floor nor a stall rule
/// cannot tell a cap from a stall, so it carries its [`RanOut`] and does
/// not come here.
///
/// ```compile_fail,E0451
/// use geom_core::work::{Cap, Counted, WorkAllowance};
/// let allowed = WorkAllowance::ONE;
/// let out = allowed.of(Cap::new(&Counted { name: "walk", unit: "pieces" }, 8)).ran_out(8);
/// let claimed = geom_core::descent::Capped { cap: out.cap(), factor: allowed.factor(), spent: 8 };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capped {
    cap: Cap,
    factor: NonZeroU32,
    spent: usize,
}

impl Capped {
    /// `out`, where the call's factor reaches its cap.
    fn of(out: RanOut) -> Option<Self> {
        out.factor().map(|factor| Self {
            cap: out.cap(),
            factor,
            spent: out.spent(),
        })
    }

    /// What ran out.
    #[must_use]
    pub const fn ran_out(self) -> RanOut {
        WorkAllowance::times(self.factor)
            .of(self.cap)
            .ran_out(self.spent)
    }

    /// The factor in force when it ran out.
    #[must_use]
    pub const fn factor(self) -> NonZeroU32 {
        self.factor
    }

    /// **The lever**: allowing more work, by the name every door gives
    /// the factor and past the value that did not do. A fragment, for
    /// `Recourse: ` before it and the decision's own lever after.
    #[must_use]
    pub fn lever(self) -> impl core::fmt::Display {
        core::fmt::from_fn(move |f| {
            write!(
                f,
                "allow more work, with a work factor above {}",
                self.factor()
            )
        })
    }
}

/// Why a loop stopped short of its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop<W> {
    /// Refinement stopped paying: [`PATIENCE`] idle rounds in a row,
    /// or the loop's own exhaustion ([`Descent::stop`]).
    Stall,
    /// A work bound, the loop's own `W` naming which.
    Wall(W),
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::{Descent, PATIENCE, Stop};
    use crate::work::{Allowed, Cap, Counted, WorkAllowance};
    use core::num::NonZeroU32;

    fn run(bounds: &[f64]) -> (Vec<usize>, Descent<usize>) {
        let mut d = None;
        let mut idles = Vec::new();
        for (i, &b) in bounds.iter().enumerate() {
            let next = Descent::after(d, b, i);
            idles.push(next.idle());
            d = Some(next);
        }
        (idles, d.unwrap_or_else(|| panic!("no round")))
    }

    #[test]
    fn no_round_is_idle_before_a_bound_is_finite() {
        let inf = f64::INFINITY;
        assert_eq!(run(&[inf, inf, f64::NAN, inf]).0, [0, 0, 0, 0]);
        assert_eq!(run(&[inf, inf, f64::NAN]).1.lowest(), (inf, &0));
        assert_eq!(run(&[inf, inf, 1e-3, inf, inf]).0, [0, 0, 0, 1, 2]);
        assert_eq!(run(&[f64::NAN, 1e-3]).1.lowest(), (1e-3, &1));
    }

    #[test]
    fn idle_is_counted_against_the_lowest_bound_not_the_last() {
        // A rise, then a recovery that stays above the lowest: the
        // previous-round reading calls the recovery progress.
        assert_eq!(run(&[1e-3, 2e-3, 1.5e-3]).0, [0, 1, 2]);
        assert_eq!(run(&[1e-3, 2e-3, 0.9e-3, 0.9e-3]).0, [0, 1, 0, 1]);
    }

    #[test]
    fn an_equal_or_nan_bound_is_idle_and_keeps_the_first_round_to_reach_the_lowest() {
        let (idles, d) = run(&[1e-3, 1e-3, f64::NAN]);
        assert_eq!(idles, [0, 1, 2]);
        assert_eq!(
            d.stop::<()>(false, None),
            Some(Stop::Stall),
            "PATIENCE = {PATIENCE}"
        );
        assert_eq!(d.into_lowest(), (1e-3, 0));
    }

    #[test]
    fn a_stall_speaks_over_a_wall_on_one_round() {
        let (_, idle_once) = run(&[1.0, 1.0]);
        assert_eq!(idle_once.stop::<char>(false, None), None);
        assert_eq!(idle_once.stop(false, Some('w')), Some(Stop::Wall('w')));
        assert_eq!(idle_once.stop(true, Some('w')), Some(Stop::Stall));
        let (_, stalled) = run(&[1.0, 1.0, 1.0]);
        assert_eq!(stalled.stop(false, Some('w')), Some(Stop::Stall));
    }

    /// A cap is claimed only after a round that lowered the bound, or
    /// before any round, and never for a cap no factor reaches.
    #[test]
    fn a_cap_is_claimed_only_while_the_bound_still_falls() {
        const CAP: Cap = Cap::new(
            &Counted {
                name: "a_cap",
                unit: "steps",
            },
            8,
        );
        let out = WorkAllowance::ONE.of(CAP).ran_out(6);
        let claims = |bounds: &[f64]| run(bounds).1.capped(out).is_some();
        assert!(claims(&[1.0]) && claims(&[1.0, 0.5]));
        assert!(!claims(&[1.0, 1.0]), "an idle round");
        assert!(!claims(&[f64::INFINITY]), "no bound to have lowered");
        let fixed = Allowed::fixed(CAP);
        assert_eq!(run(&[1.0, 0.5]).1.capped(fixed.ran_out(6)), None);
        let unspent = WorkAllowance::ONE.of(CAP).ran_out(0);
        assert!(Descent::<()>::not_begun(unspent).is_some());
        assert_eq!(Descent::<()>::not_begun(out), None, "work was spent");
        assert_eq!(Descent::<()>::not_begun(fixed.ran_out(0)), None);
        // The lever asks for more than the factor in force, whatever it is.
        let at_4 = WorkAllowance::times(NonZeroU32::new(4).unwrap_or(NonZeroU32::MIN));
        let lever = run(&[1.0]).1.capped(at_4.of(CAP).ran_out(30));
        assert_eq!(
            lever.map(|c| c.lever().to_string()).as_deref(),
            Some("allow more work, with a work factor above 4")
        );
    }
}
