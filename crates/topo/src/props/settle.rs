//! **The measurement door's predicate** (`docs/DESIGN.md`
//! `[tolerance.measure]`): what a caller asks of a volume's enclosure,
//! as closed data, and how one round's enclosure answers it.
//!
//! A deciding predicate ([`Settle::Sign`], [`Settle::AtMost`],
//! [`Settle::AtLeast`], [`Settle::Contains`]) is a named funnel decision:
//! it settles when the enclosure decides it, refines while a narrower one
//! could, and is recorded at every round it is asked.
//! [`Settle::Resolution`] is a sizing: it decides nothing, is compared
//! rather than decided, and is not recorded.
//!
//! **A claim on the volume** ([`Claim`]) is asked of every body that a
//! move of this one's boundary points by less than ε would make, not of
//! this one alone. It holds where none of them has its volume past the
//! bound by more than the claim's own tolerance, and fails where all of
//! them do. [`super::boundary_change`] bounds what such a move changes;
//! the enclosure widened by that is read for its sign alone, as
//! [`Settle::Sign`]'s is, so no band and no area enters the comparison.

use geom_core::interval::Interval;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Real, Sign};
use quantity::Length;

use super::{MassProperties, MassPropsError, ShellRole};

/// **What a measurement is asked**, at the door
/// ([`super::measure_to`]). There is no default: every caller states
/// one.
#[derive(Clone, Copy, Debug)]
pub enum Settle<T: Real> {
    /// The volume's sign, as the role it gives a closed surface:
    /// positive is [`ShellRole::Outer`], negative [`ShellRole::Void`].
    Sign {
        /// The funnel predicate the decision is recorded under.
        name: geom_core::Predicate,
    },
    /// The volume at most a bound, within a tolerance the claim states:
    /// no body that a move of the boundary's points by less than ε would
    /// make has a volume past `bound + tolerance` (module docs). Where
    /// some would and some would not, the model does not determine the
    /// answer ([`MassPropsError::Undetermined`]).
    AtMost {
        /// The bound, a volume of the body's scalar.
        bound: T,
        /// How far past the bound a volume may be and still be claimed: a
        /// volume of the body's scalar, as the bound is, zero or more.
        /// What is far enough to matter is the claim's author's to say,
        /// so there is no default.
        tolerance: T,
        /// The funnel predicate the decision is recorded under.
        name: geom_core::Predicate,
    },
    /// The volume at least a bound, within a tolerance the claim states:
    /// the mirror of [`Settle::AtMost`].
    AtLeast {
        /// The bound, a volume of the body's scalar.
        bound: T,
        /// As [`Settle::AtMost`]'s.
        tolerance: T,
        /// The funnel predicate the decision is recorded under.
        name: geom_core::Predicate,
    },
    /// The volume within `[lo, hi]`: both ends of the claim at once, a
    /// [`Settle::AtLeast`] of `lo` and a [`Settle::AtMost`] of `hi` under
    /// `name`. Its ends are its room, so it states no tolerance beside
    /// them.
    Contains {
        /// The least volume claimed.
        lo: T,
        /// The greatest volume claimed.
        hi: T,
        /// The funnel predicate the decisions are recorded under.
        name: geom_core::Predicate,
    },
    /// The mean boundary displacement the enclosure may span over the
    /// measured surface as a whole: the measurement refines until the
    /// sum of its faces' flux widths over three times their summed area
    /// is at most this length. Never finer than ε, which is the most the
    /// model defines a measure to.
    Resolution(Length),
}

impl<T: Real> Settle<T> {
    /// **The question this predicate is asked as**, spending at most
    /// `budget` to resolve it.
    #[must_use]
    pub const fn within(self, budget: Budget) -> Question<T> {
        Question {
            settle: self,
            budget,
        }
    }
}

/// **What a measurement may spend** (`[tolerance.measure]`): a multiple
/// of the work of reading the measured surface once, that reading
/// included, in one unit for every lane. There is no default: a caller
/// states it with its predicate ([`Settle::within`]). The kernel's own
/// questions state a fixed constant instead, for what they spend refining
/// past that reading. No budget refuses the reading.
///
/// The reading is every measured face's round 0 and, of a spline face, the
/// first reading of its area beside it, which no question is asked without:
/// counted in weighted cell evaluations
/// (`geom_brep::props::quad::KERNEL_QUESTION_WORK`'s unit), so it depends on the
/// geometry and not on how the surface is cut into faces. The
/// rounds that a ring undecided there takes besides are no part of the unit
/// (`geom_brep::props::quad::RoundWindow::first_enclosure`): they are allowed
/// past the multiple, as the work that no budget refuses. At a
/// door that reads the surface ([`crate::mass_properties`]) a budget of one
/// reading reads it and refines nothing. A continuation
/// ([`crate::SignCertificate::measure`], [`crate::AtRestBody::measure`]) is a
/// new question on a surface already read, whose rounds already run cost it
/// nothing, so the same budget buys one reading's worth of refinement past
/// where the faces stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget(Spendable);

/// The two forms a budget takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spendable {
    /// A multiple of the reading: the public doors' form.
    Readings(f64),
    /// A fixed amount of work past the reading: the kernel's own
    /// questions' constant.
    Work(usize),
}

impl Budget {
    /// `readings` times the work of reading the measured surface once.
    /// The door refuses one that is not finite or is less than one
    /// reading ([`super::MassPropsError::Budget`]).
    #[must_use]
    pub const fn readings(readings: f64) -> Self {
        Self(Spendable::Readings(readings))
    }

    /// **The fixed constant the kernel's own questions state**
    /// (the validity gate's signs, a boolean's decisions):
    /// `geom_brep::props::quad::KERNEL_QUESTION_WORK`.
    pub(crate) const KERNEL: Self = Self(Spendable::Work(
        geom_brep::props::quad::KERNEL_QUESTION_WORK,
    ));

    /// A fixed amount of `work` past the reading: the kernel's form, for
    /// the rows that measure as the kernel's own questions do.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub const fn work(work: usize) -> Self {
        Self(Spendable::Work(work))
    }

    /// **The budget, or the refusal every door raises before it reads
    /// anything** ([`super::MassPropsError::Budget`]): a door that does
    /// other work before it measures (a validity gate) asks this first.
    ///
    /// # Errors
    ///
    /// [`super::MassPropsError::Budget`] where the budget is under one
    /// reading or not finite.
    pub fn checked(self) -> Result<Self, super::MassPropsError> {
        self.of_reading(0)
            .map(|_| self)
            .map_err(|readings| super::MassPropsError::Budget { readings })
    }

    /// **The work this budget allows a question that reads the surface
    /// itself**, that reading, which cost `reading`, included: the
    /// multiple of it, or the fixed work past it. The multiple the door
    /// refuses is the error.
    pub(crate) fn with_reading(self, reading: usize) -> Result<usize, f64> {
        let work = self.of_reading(reading)?;
        Ok(match self.0 {
            Spendable::Work(_) => work.saturating_add(reading),
            Spendable::Readings(_) => work,
        })
    }

    /// **The work this budget allows a question on a surface already
    /// read**, whose reading cost `reading`, or the multiple the door
    /// refuses.
    pub(crate) fn of_reading(self, reading: usize) -> Result<usize, f64> {
        match self.0 {
            Spendable::Work(work) => Ok(work),
            Spendable::Readings(k) if k.is_finite() && k >= 1.0 => {
                #[allow(
                    clippy::cast_precision_loss,
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss
                )]
                let work = (k * reading as f64).ceil().min(usize::MAX as f64) as usize;
                Ok(work.max(reading))
            }
            Spendable::Readings(k) => Err(k),
        }
    }
}

/// **A measurement's question**: its predicate and the budget its caller
/// states with it ([`Settle::within`]).
#[derive(Clone, Copy, Debug)]
pub struct Question<T: Real> {
    /// What is asked.
    pub settle: Settle<T>,
    /// What answering it may spend.
    pub budget: Budget,
}

/// **Which side of a bound a relation claims** (`≤`, `≥`): the reading
/// [`Settle::AtMost`] and [`Settle::AtLeast`] share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RelOp {
    /// At most the bound.
    Le,
    /// At least the bound.
    Ge,
}

/// **What a deciding predicate decided.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettleVerdict {
    /// [`Settle::Sign`]'s: the role the sign gives.
    Sign(ShellRole),
    /// [`Settle::AtMost`]'s, [`Settle::AtLeast`]'s and
    /// [`Settle::Contains`]'s: whether the claim holds.
    Holds(bool),
}

/// **Why a measurement stopped** (`[tolerance.measure]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A deciding predicate settled.
    Settled(SettleVerdict),
    /// The measured surface met the resolution.
    Met,
    /// Refinement stopped paying on every face the question could
    /// refine.
    Floor,
    /// The question's budget ran out with a face it could refine.
    Wall,
    /// The enclosure is no wider than the reading of its sign resolves
    /// ([`Settle::Sign`]'s alone), so no narrower one decides it. A claim
    /// on the volume that no narrower enclosure could decide is
    /// [`MassPropsError::Undetermined`], not a stop.
    Band,
}

impl Stop {
    /// **The stop as its word**: its variant's name in snake case, the
    /// one spelling every surface that names a stop reads (Python's
    /// `MassMeasurement.stop`, which the binding census holds to this
    /// list and to the variants' order).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Settled(_) => "settled",
            Self::Met => "met",
            Self::Floor => "floor",
            Self::Wall => "wall",
            Self::Band => "band",
        }
    }
}

/// **What a measurement reached** (`[tolerance.measure]`): the
/// narrowest enclosure each face reached, summed, and why the
/// measurement stopped. A number is a [`Settle::Resolution`]'s
/// enclosure, read with its stop: [`Stop::Met`] is the resolution
/// reached, and [`Stop::Floor`] or [`Stop::Wall`] the bracket where it
/// went unmet, at the width the enclosure states.
#[derive(Clone, Copy, Debug)]
pub struct MassMeasurement<T: Real> {
    /// The volume and area it reached: the closed forms' sum beside the
    /// quadrature's enclosure, and the numbers to report
    /// ([`MassProperties`]).
    pub enclosure: MassProperties<T>,
    /// Why the measurement stopped.
    pub stop: Stop,
}

impl<T: Real> MassMeasurement<T> {
    /// **The enclosure as a number**: where the measurement met its
    /// resolution ([`Stop::Met`]), the enclosure the measured surface met
    /// it at; otherwise the stop it reached instead. A reader taking
    /// [`MassProperties::volume`] as THE volume reads it through this, so
    /// a bracket that stopped short is never read as a number met.
    /// Python's `MassMeasurement.met()` is this.
    ///
    /// # Errors
    ///
    /// [`Unmet`], carrying the stop, where the stop is anything but
    /// [`Stop::Met`].
    pub fn met(&self) -> Result<MassProperties<T>, Unmet> {
        match self.stop {
            Stop::Met => Ok(self.enclosure),
            stop => Err(Unmet { stop }),
        }
    }

    /// **What a deciding predicate decided**: the verdict
    /// [`Stop::Settled`] carries, and `None` on every other stop.
    /// Python's `MassMeasurement.verdict` is this.
    #[must_use]
    pub fn verdict(&self) -> Option<SettleVerdict> {
        match self.stop {
            Stop::Settled(verdict) => Some(verdict),
            _ => None,
        }
    }
}

/// **A number asked of a measurement that did not meet its
/// resolution** ([`MassMeasurement::met`]): the stop it reached instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unmet {
    /// The stop the measurement reached instead of [`Stop::Met`].
    pub stop: Stop,
}

impl core::fmt::Display for Unmet {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the measurement did not meet its resolution: it stopped at `{}`, so its \
             enclosure is a bracket and not a number met. Recourse: read the bracket, or \
             ask for a coarser resolution",
            self.stop.word()
        )
    }
}

impl std::error::Error for Unmet {}

/// **One round's answer to a claim** over a volume enclosure.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Step {
    /// The claim is decided.
    Settled(bool),
    /// Undecided on this enclosure, and what a narrower one could still
    /// decide.
    Open(Open),
    /// A margin was poisoned: no enclosure decides it.
    Poisoned(Indeterminate),
}

/// **What a narrower enclosure could still decide** of a claim this one
/// leaves open. Where neither, no refinement helps: the model does not
/// determine the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Open {
    /// Some volume in the enclosure would make the claim hold.
    pub(crate) may_hold: bool,
    /// Some volume in the enclosure would make the claim fail.
    pub(crate) may_fail: bool,
}

impl Open {
    /// Some narrower enclosure could decide the claim.
    pub(crate) const fn could(self) -> bool {
        self.may_hold || self.may_fail
    }
}

/// **One end of a volume as a claim reads it**: a reading at the scalar,
/// which keeps its expression, and how far past it the end lies, a bound,
/// which joins the margin's allowance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClaimEnd<U> {
    at: U,
    past: f64,
}

impl<U> ClaimEnd<U> {
    /// The end `past` beyond `at`: `NaN` for a refused enclosure's.
    pub(crate) const fn new(at: U, past: f64) -> Self {
        Self { at, past }
    }
}

/// **A volume enclosure as a claim reads it**: its ends, and what a move
/// of the boundary's points by less than ε changes the volume by
/// ([`super::boundary_change`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClaimReading<U> {
    /// The enclosure's lower end.
    pub(crate) lo: ClaimEnd<U>,
    /// Its upper end.
    pub(crate) hi: ClaimEnd<U>,
    /// What a move changes, from above, as this round measures the area.
    pub(crate) change: f64,
    /// The least that a later round could put [`Self::change`] at: the
    /// same bound at the area's lower end.
    pub(crate) least_change: f64,
}

impl<U> ClaimReading<U> {
    /// The same reading with its two ends read by `read`.
    pub(crate) fn read_by<V>(self, read: impl Fn(U) -> V) -> ClaimReading<V> {
        ClaimReading {
            lo: ClaimEnd::new(read(self.lo.at), self.lo.past),
            hi: ClaimEnd::new(read(self.hi.at), self.hi.past),
            change: self.change,
            least_change: self.least_change,
        }
    }
}

impl ClaimReading<Interval> {
    /// The volume's two ends, each added outward, for a report.
    pub(crate) fn volume(&self) -> (f64, f64) {
        use geom_core::interval::{certified_hi, certified_lo};
        // from_f64: concrete — an f64 bound, as its point
        let end = |end: ClaimEnd<Interval>| end.at + Interval::from_f64(end.past);
        (certified_lo(end(self.lo)), certified_hi(end(self.hi)))
    }
}

/// **A claim on a volume**, as [`Settle::AtMost`], [`Settle::AtLeast`]
/// and [`Settle::Contains`] state it: the one thing a round's enclosure
/// is held against ([`Self::step`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Claim<U> {
    kind: ClaimKind<U>,
    name: geom_core::Predicate,
}

/// What a [`Claim`] claims.
#[derive(Clone, Copy, Debug)]
enum ClaimKind<U> {
    /// `V` against one bound, within a tolerance.
    Relation { op: RelOp, bound: U, tolerance: U },
    /// `lo ≤ V ≤ hi`.
    Range { lo: U, hi: U },
}

/// `margin`'s sign, recorded under `name`, against no tolerance.
fn claim_sign<U: Decide, A: geom_core::MarginTerms>(
    name: geom_core::Predicate,
    margin: Margin<U, A>,
) -> Result<geom_core::Decided, Indeterminate> {
    geom_core::k_stats::decide_reported(geom_core::Handed(name), margin, Band::enclosure_sign())
}

impl<U: Real> Claim<U> {
    /// The claim `settle` makes, or `None` where it asks a sign or a
    /// resolution, which are no claims on a volume.
    pub(crate) fn of(settle: Settle<U>) -> Option<Self> {
        let (kind, name) = match settle {
            Settle::AtMost {
                bound,
                tolerance,
                name,
            } => (
                ClaimKind::Relation {
                    op: RelOp::Le,
                    bound,
                    tolerance,
                },
                name,
            ),
            Settle::AtLeast {
                bound,
                tolerance,
                name,
            } => (
                ClaimKind::Relation {
                    op: RelOp::Ge,
                    bound,
                    tolerance,
                },
                name,
            ),
            Settle::Contains { lo, hi, name } => (ClaimKind::Range { lo, hi }, name),
            Settle::Sign { .. } | Settle::Resolution(_) => return None,
        };
        Some(Self { kind, name })
    }

    /// The same claim with every number of it read by `read`.
    pub(crate) fn read_by<V>(self, read: impl Fn(U) -> V) -> Claim<V> {
        let kind = match self.kind {
            ClaimKind::Relation {
                op,
                bound,
                tolerance,
            } => ClaimKind::Relation {
                op,
                bound: read(bound),
                tolerance: read(tolerance),
            },
            ClaimKind::Range { lo, hi } => ClaimKind::Range {
                lo: read(lo),
                hi: read(hi),
            },
        };
        Claim {
            kind,
            name: self.name,
        }
    }
}

impl<U: Decide> Claim<U> {
    /// **The claim is one a volume could answer**, asked before any
    /// volume is read: its tolerance is no less than zero, and its
    /// greatest volume no less than its least. Each is one number read for
    /// its sign, so a body with no area asks it as any other does.
    ///
    /// # Errors
    ///
    /// [`MassPropsError::NegativeTolerance`] for a tolerance not certainly
    /// zero or more, [`MassPropsError::EmptyContains`] for ends in the
    /// wrong order, and [`MassPropsError::Poisoned`] for a number that is
    /// not one.
    pub(crate) fn checked(self) -> Result<Self, MassPropsError> {
        match self.kind {
            ClaimKind::Relation { tolerance, .. } => {
                let refused =
                    |tolerance: MarginDiag| Err(MassPropsError::NegativeTolerance { tolerance });
                match claim_sign(self.name, Margin::sign_of(tolerance)) {
                    Ok(read) if read.sign == Sign::Negative => refused(read.margin),
                    Ok(_) => Ok(self),
                    Err(cause) if cause.margin.is_invalid() => {
                        Err(MassPropsError::Poisoned { cause })
                    }
                    Err(cause) => refused(cause.margin),
                }
            }
            ClaimKind::Range { lo, hi } => match claim_sign(self.name, Margin::sign_of(hi - lo)) {
                Ok(read) if read.sign == Sign::Negative => Err(MassPropsError::EmptyContains),
                Err(cause) if cause.margin.is_invalid() => Err(MassPropsError::Poisoned { cause }),
                _ => Ok(self),
            },
        }
    }

    /// **The claim read off one round's enclosure** ([`relation_step`]).
    /// A containment holds where both its ends hold and fails where either
    /// fails; a narrower enclosure could still make it hold only where one
    /// volume clears both ends by what a move changes.
    pub(crate) fn step(self, read: ClaimReading<U>) -> Step {
        let zero = U::zero();
        let (lo, hi) = match self.kind {
            ClaimKind::Relation {
                op,
                bound,
                tolerance,
            } => return relation_step(read, op, bound, tolerance, self.name),
            ClaimKind::Range { lo, hi } => (lo, hi),
        };
        let at_least = relation_step(read, RelOp::Ge, lo, zero, self.name);
        let at_most = relation_step(read, RelOp::Le, hi, zero, self.name);
        let opens = |step: &Step| match *step {
            Step::Settled(holds) => Open {
                may_hold: holds,
                may_fail: !holds,
            },
            Step::Open(open) => open,
            Step::Poisoned(_) => Open {
                may_hold: false,
                may_fail: false,
            },
        };
        match (&at_least, &at_most) {
            (Step::Poisoned(cause), _) | (_, Step::Poisoned(cause)) => Step::Poisoned(*cause),
            (Step::Settled(false), _) | (_, Step::Settled(false)) => Step::Settled(false),
            (Step::Settled(true), Step::Settled(true)) => Step::Settled(true),
            _ => {
                let (low, high) = (opens(&at_least), opens(&at_most));
                // Room for one volume to clear both ends at once.
                let both = 2.0 * read.least_change;
                let room = !probe_reads(
                    self.name,
                    Margin::sign_of(hi - lo).less(both),
                    &[Sign::Negative],
                );
                Step::Open(Open {
                    may_hold: low.may_hold && high.may_hold && room,
                    may_fail: low.may_fail || high.may_fail,
                })
            }
        }
    }
}

/// Whether `read` decided `sign`.
fn reads(read: &Result<geom_core::Decided, Indeterminate>, sign: Sign) -> bool {
    read.as_ref().is_ok_and(|read| read.sign == sign)
}

/// Whether `margin` is decided as one of `signs`, asked as a probe that
/// steers the walk or finds what a refusal is told
/// ([`Claim::holds_at`]), and is no question of the body: off the log, under
/// ledger row F63 (`docs/predicate-dimension-audit.md`).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F63): whether a narrower enclosure could decide a claim, which settles no claim"
)]
fn probe_reads<U: Decide, A: geom_core::MarginTerms>(
    name: geom_core::Predicate,
    margin: Margin<U, A>,
    signs: &[Sign],
) -> bool {
    let read = geom_core::k_stats::unlogged("F63", || claim_sign(name, margin));
    signs.iter().any(|sign| reads(&read, *sign))
}

/// **The margin a relation is read on**: how far the volume's `end` is on
/// the claim's side of what it may reach, less `less`. The end's bound and
/// `less` are one allowance, their sum rounded by `round` to the side its
/// reader needs.
fn room<U: Decide>(
    op: RelOp,
    (bound, tolerance): (U, U),
    end: ClaimEnd<U>,
    less: f64,
    round: fn(f64, f64) -> f64,
) -> (U, f64) {
    let (measure, past) = match op {
        RelOp::Le => ((bound + tolerance) - end.at, end.past),
        RelOp::Ge => (end.at - (bound - tolerance), -end.past),
    };
    (measure, round(less, past))
}

/// **A relation read off a volume enclosure**, `δ` what a move changes:
/// `V ≤ b` within `τ` holds where `V_hi + δ ≤ b + τ` and fails where
/// `V_lo − δ > b + τ` (`≥` the mirror), each a volume read for its sign
/// alone under `name`. The end that can make the claim hold is read
/// first and the other only where it does not.
///
/// Left open, a narrower enclosure could still hold it only where the
/// volume's most favourable end does with the least `δ` a later round can
/// reach, and could still fail it only where its least favourable one
/// does. A sign that an enclosure leaves unread counts as could. Those
/// two steer the walk and are off the log ([`probe_reads`]).
fn relation_step<U: Decide>(
    read: ClaimReading<U>,
    op: RelOp,
    bound: U,
    tolerance: U,
    name: geom_core::Predicate,
) -> Step {
    let room = |end: ClaimEnd<U>, less: f64, round: fn(f64, f64) -> f64| {
        let (measure, less) = room(op, (bound, tolerance), end, less, round);
        Margin::sign_of(measure).less(less)
    };
    // A margin shown on the claim's side is charged from above, and one
    // shown off it from below.
    let above = geom_core::interval::add_up;
    let below = |a: f64, b: f64| -geom_core::interval::add_up(-a, -b);
    let (worst, best) = match op {
        RelOp::Le => (read.hi, read.lo),
        RelOp::Ge => (read.lo, read.hi),
    };
    let poisoned = |d: &Result<geom_core::Decided, Indeterminate>| match d {
        Err(cause) if cause.margin.is_invalid() => Some(*cause),
        _ => None,
    };
    let holds = claim_sign(name, room(worst, read.change, above));
    if let Some(cause) = poisoned(&holds) {
        return Step::Poisoned(cause);
    }
    if reads(&holds, Sign::Positive) || reads(&holds, Sign::Zero) {
        return Step::Settled(true);
    }
    let fails = claim_sign(name, room(best, -read.change, below));
    if let Some(cause) = poisoned(&fails) {
        return Step::Poisoned(cause);
    }
    if reads(&fails, Sign::Negative) {
        return Step::Settled(false);
    }
    let least = read.least_change;
    Step::Open(Open {
        may_hold: !probe_reads(name, room(best, least, below), &[Sign::Negative]),
        may_fail: !probe_reads(
            name,
            room(worst, -least, above),
            &[Sign::Positive, Sign::Zero],
        ),
    })
}

/// **What an undetermined claim would hold at**
/// ([`MassPropsError::Undetermined`]), rounded so that the claim restated
/// with it holds on the enclosure it was read from.
///
/// Two allowances stand between it and the least there is, and they add.
/// It is within an eighth of the change ([`MassPropsError::Undetermined`]'s
/// `change`) of the least at that change, or within the volume's bracket
/// where the budget ended first. The change is itself a bound from above,
/// `ε` times the area and a little: a part in thousands on analytic faces
/// at ordinary sizes, up to some 15% on a spline face, and far more on one
/// whose neighbouring weights are ten times apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HoldsAt {
    /// The least tolerance [`Settle::AtMost`] or [`Settle::AtLeast`] would
    /// hold with (m³).
    Tolerance(f64),
    /// The narrowest range, holding the one claimed, that
    /// [`Settle::Contains`] would hold with (m³).
    Range {
        /// The least volume of it.
        lo: f64,
        /// The greatest volume of it.
        hi: f64,
    },
}

impl Claim<Interval> {
    /// What the claim would hold at, read off the enclosure and change it
    /// was left open at.
    ///
    /// The number is offered to be typed back, so it is widened until the
    /// margin that [`relation_step`] would read with it ([`room`]) decides
    /// that the claim holds.
    pub(crate) fn holds_at(self, read: ClaimReading<Interval>) -> HoldsAt {
        use geom_core::interval::{add_up, certified_hi, certified_lo};
        // from_f64: concrete — an f64 bound, as its point
        let at = Interval::from_f64;
        let zero = Interval::zero();
        // The least `t` at or past `from`, going up, that `op` holds with.
        let widened = |from: f64, op: RelOp, terms: &dyn Fn(Interval) -> (Interval, Interval)| {
            let end = match op {
                RelOp::Le => read.hi,
                RelOp::Ge => read.lo,
            };
            let mut t = at(from);
            // By what it is short, and after that by twice the rounding left.
            for by in [1.0, 2.0, 2.0, 2.0, 2.0] {
                let (measure, less) = room(op, terms(t), end, read.change, add_up);
                let margin = Margin::sign_of(measure).less(less);
                if probe_reads(self.name, margin, &[Sign::Positive, Sign::Zero]) {
                    break;
                }
                let room = measure - at(less);
                let short = certified_lo(room);
                // A margin that only touches zero is short by its rounding.
                t = at(certified_hi(if short < 0.0 {
                    t - at(short) * at(by)
                } else {
                    t + at(certified_hi(room))
                }));
            }
            certified_hi(t)
        };
        match self.kind {
            ClaimKind::Relation { op, bound, .. } => {
                HoldsAt::Tolerance(widened(0.0, op, &|t| (bound, t)))
            }
            // Each end moved out from the one claimed.
            ClaimKind::Range {
                lo: least,
                hi: most,
            } => HoldsAt::Range {
                lo: -widened(-certified_lo(least), RelOp::Ge, &|t| (-t, zero)),
                hi: widened(certified_hi(most), RelOp::Le, &|t| (t, zero)),
            },
        }
    }

    /// **How far the volume stands from every place the claim turns at**,
    /// from below (m³): the change a move may make and leave the claim as
    /// stated decided, whichever way. `None` where the enclosure reaches
    /// one, where no smaller ε is known to decide it.
    pub(crate) fn clearance(self, (lo, hi): (f64, f64)) -> Option<f64> {
        use geom_core::interval::certified_lo;
        // from_f64: concrete — an f64 bound, as its point
        let at = Interval::from_f64;
        // From `[lo, hi]` to one threshold, on whichever side it is clear.
        let to = |threshold: Interval| {
            let (above, below) = (
                certified_lo(at(lo) - threshold),
                certified_lo(threshold - at(hi)),
            );
            above.max(below)
        };
        let clear = match self.kind {
            ClaimKind::Relation {
                op,
                bound,
                tolerance,
            } => to(match op {
                RelOp::Le => bound + tolerance,
                RelOp::Ge => bound - tolerance,
            }),
            ClaimKind::Range {
                lo: least,
                hi: most,
            } => to(least).min(to(most)),
        };
        (clear > 0.0).then_some(clear)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_core::Real;
    use geom_core::interval::Interval;

    use super::{Claim, ClaimEnd, ClaimReading, HoldsAt, Open, Settle, Step};

    /// The enclosure `[lo, hi]` of a body whose volume a move changes by
    /// at most `change` at this round and by `least` at the finest.
    fn e(lo: f64, hi: f64, (change, least): (f64, f64)) -> ClaimReading<f64> {
        ClaimReading {
            lo: ClaimEnd::new(lo, 0.0),
            hi: ClaimEnd::new(hi, 0.0),
            change,
            least_change: least,
        }
    }

    fn at_most(bound: f64, tolerance: f64) -> Claim<f64> {
        Claim::of(Settle::AtMost {
            bound,
            tolerance,
            name: geom_core::test_support::StandIn::Reading.erased(),
        })
        .unwrap()
    }

    fn at_least(bound: f64, tolerance: f64) -> Claim<f64> {
        Claim::of(Settle::AtLeast {
            bound,
            tolerance,
            name: geom_core::test_support::StandIn::Reading.erased(),
        })
        .unwrap()
    }

    fn contains(lo: f64, hi: f64) -> Claim<f64> {
        Claim::of(Settle::Contains {
            lo,
            hi,
            name: geom_core::test_support::StandIn::Reading.erased(),
        })
        .unwrap()
    }

    const fn open(may_hold: bool, may_fail: bool) -> Step {
        Step::Open(Open { may_hold, may_fail })
    }

    /// `reading` read against `claim` at `f64` and lifted to `Interval`,
    /// which answer alike off exact numbers.
    fn step(claim: Claim<f64>, reading: ClaimReading<f64>) -> Step {
        let at = Interval::from_f64;
        let plain = claim.step(reading);
        let lifted = claim.read_by(at).step(reading.read_by(at));
        assert_eq!(plain, lifted, "f64 and Interval");
        let held = claim.step(half_beside(reading));
        assert_eq!(plain, held, "the end as a bound past a closed sum");
        plain
    }

    /// `reading`'s ends held as a quadrature's beside half the volume.
    fn half_beside(reading: ClaimReading<f64>) -> ClaimReading<f64> {
        let beside = |end: ClaimEnd<f64>| ClaimEnd::new(0.5, end.at - 0.5);
        ClaimReading {
            lo: beside(reading.lo),
            hi: beside(reading.hi),
            ..reading
        }
    }

    /// **A relation holds where every moved body does, fails where every
    /// one does, and says which a narrower enclosure could still
    /// decide**, `≤ 1` within `1/4` and its mirror, a move changing the
    /// volume by `1/8`. The numbers are dyadic, so each case is exact, the
    /// equalities among them.
    #[test]
    fn a_relation_reads_the_widened_enclosure_against_its_tolerance() {
        let d = (0.125, 0.125);
        for (what, lo, hi, want) in [
            ("wholly within", 0.5, 0.625, Step::Settled(true)),
            ("just within", 1.0, 1.125, Step::Settled(true)),
            ("at the limit itself", 1.25, 1.25, open(false, false)),
            ("the last undetermined", 1.375, 1.375, open(false, false)),
            ("just past", 1.5, 1.625, Step::Settled(false)),
            ("could still hold", 1.0, 1.25, open(true, false)),
            ("could still fail", 1.25, 1.5, open(false, true)),
            ("could do either", 1.0, 1.5, open(true, true)),
        ] {
            assert_eq!(step(at_most(1.0, 0.25), e(lo, hi, d)), want, "{what}: ≤");
            // The mirror image about zero.
            assert_eq!(
                step(at_least(-1.0, 0.25), e(-hi, -lo, d)),
                want,
                "{what}: ≥"
            );
        }
    }

    /// **The area narrows too**: a claim open at this round's change and
    /// decided at the least one is refined and not given up, since a later
    /// round may measure the area more finely.
    #[test]
    fn a_change_that_may_yet_narrow_keeps_a_claim_open() {
        let claim = at_most(1.0, 0.0);
        assert_eq!(
            step(claim, e(0.75, 0.75, (0.5, 0.125))),
            open(true, false),
            "holds at the least change"
        );
        assert_eq!(
            step(claim, e(0.75, 0.75, (0.5, 0.5))),
            open(false, false),
            "no later round changes it"
        );
    }

    /// **A containment holds where both ends hold and fails where either
    /// fails**, and is given up where no one volume clears both its ends.
    #[test]
    fn a_containment_reads_both_ends() {
        let d = (0.125, 0.125);
        let read = |lo, hi| step(contains(1.0, 2.0), e(lo, hi, d));
        assert_eq!(read(1.25, 1.75), Step::Settled(true), "inside");
        assert_eq!(read(2.25, 2.5), Step::Settled(false), "above");
        assert_eq!(read(0.25, 0.5), Step::Settled(false), "below");
        assert_eq!(read(0.5, 1.5), open(true, true), "over the low end");
        assert_eq!(read(0.5, 2.5), open(true, true), "over both");
        assert_eq!(read(1.0, 1.0), open(false, false), "on the low end");
        // Each end alone could hold, and no volume clears both.
        assert_eq!(
            step(contains(1.0, 1.125), e(0.9375, 1.1875, d)),
            open(false, false),
            "a range narrower than a move"
        );
    }

    /// **What steers the walk is no question of the body**: a round that
    /// leaves a claim open logs the two readings that could have settled
    /// it, for each bound it has, and none of what says whether to refine
    /// again (ledger row F63).
    #[test]
    fn what_steers_the_walk_leaves_nothing_on_the_log() {
        let d = (0.125, 0.125);
        for (claim, read, asked) in [
            (at_most(1.0, 0.0), e(0.5, 1.5, d), 2),
            (contains(1.0, 2.0), e(0.5, 2.5, d), 4),
        ] {
            let log = geom_core::k_stats::Bracket::open();
            assert_eq!(claim.step(read), open(true, true));
            let logged = log.finish();
            assert_eq!(
                logged.verdicts.len() + logged.escalations.len(),
                asked,
                "{logged:?}"
            );
        }
    }

    /// **A poisoned enclosure decides nothing**: no narrower one would.
    #[test]
    fn a_poisoned_enclosure_is_no_answer() {
        let nan = f64::NAN;
        for claim in [at_most(1.0, 0.0), contains(0.0, 1.0)] {
            assert!(matches!(
                claim.step(e(nan, nan, (0.0, 0.0))),
                Step::Poisoned(_)
            ));
        }
    }

    /// **What a claim would hold at, it holds at**: typed back, the
    /// tolerance or the range decides the claim on the reading it was told
    /// off, whole or a quadrature beside a closed sum, and the tolerance 1%
    /// short of it does not. The numbers are of no common grid, so each
    /// sum rounds.
    #[test]
    fn a_claim_holds_at_what_it_is_told_it_would() {
        let at = Interval::from_f64;
        let step =
            |claim: Claim<f64>, read: ClaimReading<f64>| claim.read_by(at).step(read.read_by(at));
        for i in 0..2_000 {
            let x = 0.1 + f64::from(i) * 1.7e-3;
            let whole = e(x + 1e-9, x + 3e-9, (7e-9, 7e-9));
            for read in [whole, half_beside(whole)] {
                let told = |claim: Claim<f64>| claim.read_by(at).holds_at(read.read_by(at));
                for again in [at_most as fn(f64, f64) -> Claim<f64>, at_least] {
                    let HoldsAt::Tolerance(t) = told(again(x, 0.0)) else {
                        panic!("a relation is told a tolerance")
                    };
                    assert_eq!(step(again(x, t), read), Step::Settled(true), "{x}: {t:e}");
                    assert_ne!(step(again(x, 0.99 * t), read), Step::Settled(true));
                }
                let HoldsAt::Range { lo, hi } = told(contains(x, x)) else {
                    panic!("a containment is told a range")
                };
                assert_eq!(step(contains(lo, hi), read), Step::Settled(true), "{x}");
            }
        }
    }

    /// **A budget under one reading, or not finite, is refused before
    /// anything is read**, by the check a door with work before its
    /// measurement (a validity gate) asks first.
    #[test]
    fn a_budget_under_one_reading_is_refused_unread() {
        for k in [0.5, 0.999_999, 0.0, -1.0, f64::NAN, f64::INFINITY] {
            let refused = super::Budget::readings(k).checked();
            assert!(
                matches!(refused, Err(super::super::MassPropsError::Budget { readings }) if readings.to_bits() == k.to_bits()),
                "{k}: {refused:?}"
            );
        }
        for k in [1.0, 4.0, 65536.0] {
            assert!(super::Budget::readings(k).checked().is_ok(), "{k}");
        }
    }
}
