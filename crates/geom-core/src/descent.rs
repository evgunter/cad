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
//! - **Work** has two bounds, each in the loop's own units: one on
//!   the object one round builds (a grid's sample count, a composite's
//!   cuts), and a cumulative budget on all rounds together
//!   ([`Counter`]), which bounds the wait where the first bounds only the
//!   size.
//! - **Precedence** ([`Descent::stop`]): where a stall and a wall both
//!   end one round, the stall speaks. It is the finding about the
//!   request; a wall says only that the loop ran out before learning
//!   more. Every stop of the three loops in `geom-brep` goes through it.
//!   The clearance bracket's stall does, and so does its pair budget
//!   where a round refuses a split for it; a round that would not fit
//!   the budget at all is not started, by the walk the bracket shares
//!   with `topo::clearance`'s `min_separation`, and stops it as a wall.
//! - **A cap reached** ([`Descent::ended`], [`Capped`]) is a wall after
//!   a round that still narrowed the question: more work might have
//!   answered it (DESIGN `[failure]`). A round's progress is a [`Reach`]:
//!   the share of the question that has no bound yet, and then the
//!   bound. After a round that got no further than one before it, a wall
//!   shows neither that refining still paid nor, short of the stall, that
//!   it had stopped. DESIGN reads that as the kernel's limit, so the
//!   loop's refusal carries the token ([`RanOut`]) and claims no cap.
//!   **What that costs:** some of those questions a larger allowance
//!   does answer, and their refusal does not say so. The stall reads
//!   finite bounds and never the share.
//!
//! This is the one telling of what a reached cap claims. The ladder's
//! standing ([`crate::ladder::Refusal::Capped`]) and each loop's refusals
//! link here.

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
// work-bound: floor — idle rounds in a row are the evidence that more rounds lower the bound no further
pub const PATIENCE: usize = 2;

/// **How far one round got**: the share of the question that has no
/// bound yet, or, once every part of it has one, the bound. A bound is
/// further than any share, a smaller share further than a larger one,
/// and a smaller bound further than a larger one.
///
/// Both are compared as plain numbers, so a fall by one rounding counts,
/// and so does the little that a share moves where a round cuts its parts
/// along other lines with nothing newly bounded. That can call a stopped
/// loop capped one round too often, at the cost of one retry.
///
/// It is made by [`Reach::open`] and from a bound (`From<f64>`), and
/// holds a number that compares either way: anything else is
/// [`Reach::NOTHING`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach(Got);

/// What a [`Reach`] holds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Got {
    /// The share of the question that has no bound, in `(0, 1]`.
    Open(f64),
    /// The certified bound of the whole, finite.
    Bounded(f64),
}

impl Reach {
    /// Nothing of the question has a bound.
    pub const NOTHING: Self = Self(Got::Open(1.0));

    /// Part of the question has no bound: that part's `share` of the
    /// whole, below 1 where some part has one. A share outside `(0, 1)`,
    /// a NaN among them, is [`Self::NOTHING`].
    ///
    /// **A rule for whoever writes a loop:** the share is of the question
    /// itself, by a measure that cutting it finer leaves unmoved, such as
    /// a chart's area. A count of cells is none. Where one mark cuts a
    /// column and another a row, a cell on both is cut in four and the
    /// cells that asked for the marks in two: two open cells of four
    /// become four of nine, with nothing newly bounded.
    #[must_use]
    pub fn open(share: f64) -> Self {
        if share > 0.0 && share < 1.0 {
            Self(Got::Open(share))
        } else {
            Self::NOTHING
        }
    }

    /// Whether this is further than `other`.
    fn past(self, other: Self) -> bool {
        match (self.0, other.0) {
            (Got::Bounded(_), Got::Open(_)) => true,
            (Got::Open(_), Got::Bounded(_)) => false,
            (Got::Bounded(new), Got::Bounded(old)) | (Got::Open(new), Got::Open(old)) => new < old,
        }
    }

    /// The bound, where every part has one.
    fn bound(self) -> Option<f64> {
        match self.0 {
            Got::Bounded(bound) => Some(bound),
            Got::Open(_) => None,
        }
    }
}

/// Every part has a bound, and this is the certified bound of the whole:
/// what a loop whose measure is finite from its first round hands. One
/// that is not finite bounds nothing ([`Reach::NOTHING`]).
impl From<f64> for Reach {
    fn from(bound: f64) -> Self {
        if bound.is_finite() {
            Self(Got::Bounded(bound))
        } else {
            Self::NOTHING
        }
    }
}

/// The furthest a loop's rounds got ([`Reach`]), what the lowest
/// certified bound was reached on, and how many rounds in a row have not
/// lowered it. It exists from the first round on.
#[derive(Debug)]
pub struct Descent<T> {
    furthest: Reach,
    at: T,
    idle: usize,
    narrowed: bool,
}

impl<T> Descent<T> {
    /// The tracker after a round that got to `reach` on `at`, from
    /// `before`, the tracker after the round before it (`None` before
    /// the first round, which is measured against [`Reach::NOTHING`]).
    ///
    /// A round lowers the lowest bound when it is strictly smaller than
    /// a finite lowest bound, or finite where the lowest is not; it is
    /// idle when it does not lower a finite lowest bound, so an equal
    /// bound, a NaN or `+∞` is idle and the older `at` is kept (the
    /// first round to reach the minimum). While the lowest bound is not
    /// finite no round is idle, whatever its share, and a round that is
    /// not finite either keeps the older `at`.
    pub fn after(before: Option<Self>, reach: impl Into<Reach>, at: T) -> Self {
        let reach = reach.into();
        let Some(mut d) = before else {
            return Self {
                furthest: reach,
                at,
                idle: 0,
                narrowed: reach.past(Reach::NOTHING),
            };
        };
        d.narrowed = reach.past(d.furthest);
        let had_a_bound = d.furthest.bound().is_some();
        if d.narrowed {
            d.furthest = reach;
            d.idle = 0;
            if reach.bound().is_some() {
                d.at = at;
            }
        } else if had_a_bound {
            d.idle += 1;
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

    /// **How a loop whose walls are allowed work ended on its last round**,
    /// if it did: [`Self::stop`], with the wall read for its standing (the
    /// module docs, "A cap reached"). `out` is the allowed work the next
    /// round would pass. It is work spent and no more where the last round
    /// went no further than the furthest before it, or where no factor
    /// reaches the cap.
    #[must_use]
    pub fn ended(&self, exhausted: bool, out: Option<RanOut>) -> Option<Ended> {
        Some(match self.stop(exhausted, out)? {
            Stop::Stall => Ended::Stalled,
            Stop::Wall(out) => match Capped::of(out) {
                Some(capped) if self.narrowed => Ended::Capped(capped),
                _ => Ended::Spent(out),
            },
        })
    }

    /// The lowest bound reached and what it was first reached on: `+∞`
    /// and the first round's where no round's bound was finite.
    pub fn lowest(&self) -> (f64, &T) {
        (self.furthest.bound().unwrap_or(f64::INFINITY), &self.at)
    }

    /// [`Self::lowest`], by value.
    pub fn into_lowest(self) -> (f64, T) {
        (self.lowest().0, self.at)
    }
}

/// **A cap reached** (the module docs say what that claims): the payload
/// of [`crate::ladder::Refusal::Capped`].
///
/// **What the types hold:** a loop gets one out of its [`Descent`], which
/// asks for the stall first ([`Descent::ended`]), or before its first
/// round ([`Capped::not_begun`]), from a token whose cap the call's factor
/// reaches. It is never written as a literal (below).
///
/// **What stays a rule for whoever writes a loop:** the `Descent` is the
/// loop's own, fed every round. No type stops a loop from making one of a
/// single round on the spot. A loop with neither a floor nor a stall rule
/// cannot tell a cap from a stall, so it carries its [`RanOut`] and does
/// not come here.
///
/// ```compile_fail,E0451
/// use geom_core::work::{Cap, Counted, WorkAllowance};
/// let allowed = WorkAllowance::ONE;
/// let out = allowed.of(Cap::new(&Counted { name: "walk", unit: "pieces" }, 8)).ran_out(8);
/// let claimed = geom_core::descent::Capped { cap: out.cap(), factor: core::num::NonZeroU32::MIN, spent: 8 };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Capped {
    cap: Cap,
    factor: NonZeroU32,
    spent: usize,
}

impl Capped {
    /// **The standing of a loop whose first round `out` does not
    /// admit**: a cap reached. The allowed work is all that stopped it,
    /// since a loop that has run no round cannot have stopped narrowing.
    /// `None` where something was spent, or no factor reaches the cap.
    #[must_use]
    pub fn not_begun(out: RanOut) -> Option<Self> {
        if out.spent() == 0 {
            Self::of(out)
        } else {
            None
        }
    }

    /// `out`, where the call's factor reaches its cap.
    pub(crate) fn of(out: RanOut) -> Option<Self> {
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

/// **How a loop whose walls are allowed work ended short of its target**
/// ([`Descent::ended`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Refinement stopped paying ([`Stop::Stall`]).
    Stalled,
    /// The allowed work ran out while the last round still narrowed the
    /// question.
    Capped(Capped),
    /// It ran out after a round that did not, or at a cap that no factor
    /// reaches.
    Spent(RanOut),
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
    use super::{Capped, Descent, Ended, PATIENCE, Reach, Stop};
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

    /// A cap is claimed only after a round that went further than any
    /// before it, or before any round, and never for a cap no factor
    /// reaches.
    #[test]
    fn a_cap_is_claimed_only_while_the_question_still_narrows() {
        const CAP: Cap = Cap::new(
            &Counted {
                name: "a_cap",
                unit: "steps",
            },
            8,
        );
        let out = WorkAllowance::ONE.of(CAP).ran_out(6);
        let ended = |rounds: &[Reach], out| {
            let mut d = None;
            for &r in rounds {
                d = Some(Descent::after(d, r, ()));
            }
            d.and_then(|d| d.ended(false, Some(out)))
        };
        let claims = |rounds: &[Reach]| match ended(rounds, out) {
            Some(Ended::Capped(capped)) => {
                assert_eq!(capped.ran_out(), out);
                true
            }
            Some(Ended::Spent(spent)) => {
                assert_eq!(spent, out);
                false
            }
            other => panic!("{other:?}"),
        };
        let (open, to) = (Reach::open, |bound: f64| Reach::from(bound));
        assert!(claims(&[to(1.0)]) && claims(&[to(1.0), to(0.5)]));
        assert!(!claims(&[to(1.0), to(1.0)]), "an idle round");
        assert!(!claims(&[f64::INFINITY.into()]), "nothing has a bound");
        assert!(!claims(&[open(1.0), open(1.0)]), "and still nothing");
        assert!(claims(&[open(1.0), open(0.625)]), "a part got one");
        assert!(!claims(&[open(0.5), open(0.5)]), "no further part did");
        assert!(!claims(&[open(0.5), open(0.7)]), "one lost its own");
        assert!(
            !claims(&[open(0.5), open(0.7), open(0.6)]),
            "won back, short of the furthest"
        );
        assert!(claims(&[open(0.1), to(1e9)]), "a bound is past any share");
        assert!(!claims(&[to(1.0), open(0.1)]), "and is not won by one");
        assert!(!claims(&[open(1.0), open(f64::NAN)]));
        assert_eq!(
            ended(&[to(1.0), to(1.0), to(1.0)], out),
            Some(Ended::Stalled),
            "the stall is asked first"
        );
        let fixed = Allowed::fixed(CAP);
        assert_eq!(
            ended(&[to(1.0), to(0.5)], fixed.ran_out(6)),
            Some(Ended::Spent(fixed.ran_out(6)))
        );
        let unspent = WorkAllowance::ONE.of(CAP).ran_out(0);
        assert!(Capped::not_begun(unspent).is_some());
        assert_eq!(Capped::not_begun(out), None, "work was spent");
        assert_eq!(Capped::not_begun(fixed.ran_out(0)), None);
        // The lever asks for more than the factor in force, whatever it is.
        let at_4 = WorkAllowance::times(NonZeroU32::new(4).unwrap_or(NonZeroU32::MIN));
        let Some(Ended::Capped(capped)) = ended(&[to(1.0)], at_4.of(CAP).ran_out(30)) else {
            panic!("a cap reached");
        };
        assert_eq!(
            capped.lever().to_string(),
            "allow more work, with a work factor above 4"
        );
    }

    /// **A first round that measured nothing stands in no later one's
    /// way**: a NaN, of a bound or of a share, and an infinite bound are a
    /// round that bounded nothing, so the round after one still narrows.
    #[test]
    fn no_reach_holds_a_number_that_does_not_compare() {
        for nothing in [
            Reach::from(f64::NAN),
            Reach::from(f64::INFINITY),
            Reach::from(f64::NEG_INFINITY),
            Reach::open(f64::NAN),
            Reach::open(0.0),
            Reach::open(1.5),
        ] {
            assert_eq!(nothing, Reach::NOTHING);
            let d = Descent::after(Some(Descent::after(None, nothing, 0)), 1e-3, 1);
            assert_eq!((d.idle(), d.narrowed, d.lowest()), (0, true, (1e-3, &1)));
        }
    }

    /// **The share decides no stall**: a loop with no finite bound yet is
    /// never idle, however long its share stands still, and a share after
    /// a finite bound is an idle round.
    #[test]
    fn a_share_that_stands_still_is_no_idle_round() {
        let mut d = Descent::after(None, Reach::NOTHING, 0);
        for i in 1..6 {
            d = Descent::after(Some(d), Reach::open(0.5), i);
            assert_eq!(d.idle(), 0);
            assert_eq!(d.stop::<()>(false, None), None);
        }
        assert_eq!(d.lowest(), (f64::INFINITY, &0));
        d = Descent::after(Some(d), 1e-3, 6);
        d = Descent::after(Some(d), Reach::open(0.1), 7);
        assert_eq!((d.idle(), d.lowest()), (1, (1e-3, &6)));
    }
}
