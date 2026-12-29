//! **The ladder**: one question read off several readings in order,
//! where the first reading that answers decides it.
//!
//! The rule, stated once: **any definite reading answers; one the band
//! does not decide is kept, and refuses only where no later reading
//! answers** (but for the two ladders below that read every rung). A ladder that returned on its first undecided reading would
//! escalate where a reading it had not yet read already answers, and the
//! refusal would name a tolerance that cannot change the answer.
//!
//! - [`climb`] is that rule over any reader: each rung
//!   [answers](Rung::Answers), [passes](Rung::Passes) the question on, or
//!   is kept ([`Rung::InBand`], [`Rung::Blocked`]). Which decision answers
//!   is the reader's: "decided apart" for an identity, "decided within"
//!   for a search over candidates. A banded reading becomes a rung
//!   through [`Rung::asked`], which keeps the reading's own escalation, or
//!   [`Rung::decide`], its erasure. Every margin is read in one place, so
//!   no ladder reads a non-finite margin as a definite answer.
//! - [`read_identity`] is the **identity ladder**, the ladder over banded
//!   data each required `Zero` for two descriptions to be one, so any
//!   datum decided apart answers. [`data_beneath_sum`] reads its data,
//!   every one decided `Zero`, beside a sum of them that did not decide
//!   `Zero`: the two straddle the band where the sum decides past it.
//! - [`climb_agreeing`] is the **agreeing ladder**: it reads every rung
//!   rather than stopping at the first answer, and hands back
//!   [`Disagree`] where two decided answers differ. Its caller says what
//!   a disagreement means.
//! - [`climb_differing`] is the **differing ladder**: two decided answers
//!   that differ are its answer, past any kept rung; the agreement stands
//!   only where every rung decided.
//! - [`Evidence`] is **the one ranking of what a ladder kept** when nothing
//!   answered: a cap reached, then a limit no tolerance moves, ahead of an
//!   in-band reading.
//! - [`Refusal`] is **a refusal's standing**, stated by its own type: a
//!   type that never refuses the whole query returns `Refusal`, a rung by
//!   itself ([`Refusal::rung`]) and kept by itself ([`Evidence::keep`]);
//!   one that can returns `Result<Refusal, Aborts>`, and its caller names
//!   the answer an abort stops the ladder with ([`rung_or_abort`]). The
//!   return type is the type's claim about whether it can abort.
//!
//! **A ladder that answers past a kept rung is a question of the reader
//! door** (ERROR-DESIGN E6): a box keeps a rung that its member decides, so
//! rungs left on the record would part two runs that answer alike.
//! [`climb_any`] and [`climb_every`] ask whether any item holds, or every
//! one, and record that answer alone; [`climb_any_found`] hands back what the
//! item that held says beside it, for a refusal to name. A ladder whose caller makes more of
//! it (which side, a count the rungs kept beside it) is climbed inside
//! [`crate::k_stats::asked`], under an answer that says it whole. *Not yet*
//! every such ladder
//! (`work/attempts/a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node.md`).
//!
//! **Inside a question, a climb's splicing decides which escalations the
//! answer rests on**, through one private discipline (`Held`) that every
//! climb shares: each rung's run is held until the outcome is known, and
//! spliced in rung order. The caller declares what an answer may do with
//! the kept readings ahead of it ([`Answering`]). Where every answering
//! rung gives one answer, a kept rung's escalation goes
//! ([`crate::k_stats::splice_superseded`]); where which rung answers
//! chooses the answer, it stays, since a kept rung ahead may truly have
//! answered first. An agreeing ladder's answer and a differing ladder's
//! difference supersede as `Any` does; a disagreement of the first, an
//! abort, and an outcome that is no answer keep every escalation.
//!
//! **Two ladders hold the rule less far.** An answer of [`climb_agreeing`] rests
//! on every rung agreeing, so over a box it goes past a kept rung only where no
//! member could decide that rung. An agreement of [`climb_differing`] goes past
//! none.

use crate::decision::{Decision, Escalation, Names};
use crate::descent::Capped;
use crate::k_stats::{
    Answered, AttemptEnd, CandidateRead, Detached, Magnitude, SearchSite, ask,
    decide_magnitude_reported, decide_reported, detached, note_unsettled, read_candidate, splice,
    splice_superseded, unshown_in,
};
use crate::predicate::{Decided, Indeterminate, SettledSign};
use crate::{Band, Decide, Margin, MarginDiag, Sign, one_member};

/// What one rung of a ladder read ([`climb`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Rung<A, E> {
    /// The reading answers the question: the ladder stops here.
    Answers(A),
    /// The reading refuses the whole question (a corrupt input, a
    /// reading of the question rather than of this rung): the ladder
    /// stops here with `A`, and the refusal rests on every reading kept
    /// ahead of it whatever the caller declared ([`Answering`]): a kept
    /// rung a tighter tolerance decides may have answered before this one
    /// was read.
    Aborts(A),
    /// The reading decided, and its decision leaves the question to the
    /// later rungs.
    Passes,
    /// **The reading did not decide, on a margin**, of one of three
    /// kinds: a margin in the band, which a tighter tolerance would
    /// decide; an enclosure reaching past the band's edge, which a
    /// narrower box would; or a reading over a reach longer than the band
    /// (a straddle of a crossing whose reach is a float step on a coarse
    /// edge), which only a looser band or a finer parametrization moves.
    /// Kept. The one home of the three; every in-band class points here.
    InBand(E),
    /// The reading met a limit no tolerance moves: kept, and ranked ahead
    /// of an in-band one ([`Evidence`]).
    Blocked(E),
    /// The reading did not settle, on no margin and in a way the band
    /// moves (a coarser one may settle it): kept, and ranked after every
    /// other kept reading, so a margin in band, which says how far the
    /// question is from deciding, is the refusal ahead of it.
    Unsettled(E),
    /// The reading reached a cap ([`Refusal::Capped`]): kept, and ranked ahead of every other
    /// kept reading ([`Evidence`]).
    Capped(E),
}

/// A reading a band did not decide, as what it is ([`Rung::InBand`],
/// [`Rung::Blocked`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kept<E> {
    /// A margin in band, of [`Rung::InBand`]'s three kinds.
    InBand(E),
    /// A limit no tolerance moves.
    Blocked(E),
}

impl Kept<Indeterminate> {
    /// `cause` kept as what it is: a limit where its margin cannot be
    /// read (poisoned), in band otherwise.
    ///
    /// A limit is what no *tolerance* moves, which ranks the refusal. It is
    /// not what no smaller *box* moves: a box's poison can be its width's (a
    /// division by an enclosure that holds zero), so a drive may split on
    /// one ([`crate::k_stats::read_in_turn`], what is terminal).
    #[must_use]
    pub fn of(cause: Indeterminate) -> Self {
        if cause.margin.is_invalid() {
            Self::Blocked(cause)
        } else {
            Self::InBand(cause)
        }
    }
}

/// [`Kept::of`] for a door's typed escalation, kept as the family's own.
fn kept_as<N: Names>(cause: N::Escalation) -> Kept<N::Escalation> {
    Kept::of(N::erase(cause)).map(|_| cause)
}

/// **What a refusal a ladder's reader met is to the ladder**: the one
/// classification of a refusal the ladder keeps, stated by the
/// refusal's own type beside its variants (a `refusal()` method on it),
/// so no reader spells a second table of which variant is a limit.
///
/// A refusal's standing has one of two types, and the type says which
/// a refusal can do:
///
/// - one that never refuses the whole query returns `Refusal`, and is a
///   rung by [`Refusal::rung`] alone: no answer is needed, so none can
///   be supplied;
/// - one with a variant that does (an invalid input, a kernel fault,
///   two readings that contradict) returns
///   `Result<Refusal, Aborts>`, and its caller names the answer the
///   ladder stops with ([`rung_or_abort`]).
///
/// **A standing reads DESIGN `[failure.taxonomy]`'s rows.** Row 1 is
/// read here in two parts, 1(a) and 1(b). That split is this code's
/// reading of row 1's own bullets, not a sub-row of DESIGN's:
///
/// > *Row 1 absorbs the terminal indeterminates*, but the axis is
/// > curable-vs-terminal, not bug-vs-invalid
///
/// > A site whose firing a correct kernel can reach is not a defect but a
/// > precision limit the model controls (row 1, a lever and
/// > `KERNEL_LIMIT_RECOURSE`)
///
/// - **1(a)**, the terminal half: an invalid input no lever cures,
///   including a request whose result the kernel's model never
///   represents (manifold only, bounded). It aborts.
/// - **1(b)**, the curable half: a precision limit the model controls,
///   which a lever or a tolerance cures. It is ranked by its margin where
///   it carries one, kept in band where a tighter tolerance may decide
///   it, and a limit otherwise.
///
/// Row 2 (valid input, unbuilt) is a limit, row 6 (still open when its
/// allowed work ran out) is a cap reached, and row 4 (a kernel fault)
/// aborts. Row 3's poison flows through values: where it reaches a
/// decision, that refusal is 1(b) where input causes it and row 4 where
/// none can. A payload that mixes classes aborts until it is split.
///
/// [`Kept`] is not a standing: it is what a margin's reading leaves
/// ([`decided`]), which is never unsettled and never aborts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    /// Ranked by its margin ([`Kept::of`]).
    Margin(Indeterminate),
    /// In band, with no margin carried: a tighter tolerance may decide it.
    InBand,
    /// A limit no tolerance moves.
    Limit,
    /// Band-dependent with no margin ([`Rung::Unsettled`]).
    Unsettled,
    /// **A cap was reached** ([`crate::descent`], "A cap reached"): the
    /// one standing a caller may answer by raising its
    /// [`crate::WorkAllowance`] and asking again.
    Capped(Capped),
}

/// **The ending a rendering of a standing composes**
/// ([`Refusal::recourse`]): which recourse, kept as a value until it is
/// rendered, since a margin's sizes its own words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    /// The tolerance this margin sizes, then moving the geometry
    /// ([`Indeterminate::ending`]).
    Sized(Indeterminate),
    /// Moving the geometry ([`crate::MOVE_RECOURSE`]).
    Move,
    /// A kernel approximation limit's lever
    /// ([`crate::KERNEL_LIMIT_RECOURSE`]).
    KernelLimit,
    /// No way through yet ([`crate::NOT_YET_ENDING`]).
    NotYet,
    /// Allowing more work ([`Capped::lever`]).
    MoreWork(Capped),
}

impl Ending {
    /// **The standing whose ending this is**, the inverse of
    /// [`Refusal::recourse`]: a reader that renders a payload's ending
    /// stands it by the same value, so the two cannot part.
    #[must_use]
    pub const fn standing(self) -> Refusal {
        match self {
            Self::Sized(diag) => Refusal::Margin(diag),
            Self::Move => Refusal::InBand,
            Self::KernelLimit => Refusal::Unsettled,
            Self::NotYet => Refusal::Limit,
            Self::MoreWork(capped) => Refusal::Capped(capped),
        }
    }

    /// The ending's words.
    #[must_use]
    pub fn render(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Sized(diag) => diag.ending(crate::COINCIDENCE_RECOURSE).into(),
            Self::Move => crate::MOVE_RECOURSE.into(),
            Self::KernelLimit => crate::KERNEL_LIMIT_RECOURSE.into(),
            Self::NotYet => crate::NOT_YET_ENDING.into(),
            Self::MoreWork(capped) => format!("Recourse: {}", capped.lever()).into(),
        }
    }
}

/// What a kept refusal is ranked as ([`Refusal::kind`]).
enum Kind {
    InBand,
    Blocked,
    Unsettled,
    Capped,
}

/// A refusal of the whole query ([`Refusal`]'s docs): the ladder stops
/// on it ([`Rung::Aborts`]) with the answer its caller names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aborts;

impl Refusal {
    /// **The recourse a rendering of this standing ends with** (D4 ¶1
    /// (i), DESIGN `[failure.taxonomy]` as this type's docs read it):
    /// - a reading ranked by its margin offers the tolerance that margin
    ///   sizes, then moving the geometry ([`Ending::Sized`]);
    /// - one in band with no margin, moving the geometry
    ///   ([`Ending::Move`]);
    /// - one a coarser band or a budget may settle, the kernel limit's
    ///   lever ([`Ending::KernelLimit`]);
    /// - a valid input the kernel does not read yet (row 2), no way
    ///   through yet ([`Ending::NotYet`]);
    /// - a cap reached (row 6), allowing more work
    ///   ([`Ending::MoreWork`]).
    ///
    /// An abort has no ending here: its caller names its answer.
    #[must_use]
    pub const fn recourse(self) -> Ending {
        match self {
            Self::Margin(diag) => Ending::Sized(diag),
            Self::InBand => Ending::Move,
            Self::Unsettled => Ending::KernelLimit,
            Self::Limit => Ending::NotYet,
            Self::Capped(capped) => Ending::MoreWork(capped),
        }
    }

    /// **A crease reading's standing**, stated once for every reader of
    /// one (a spline chart's normal at a point within the band of a line
    /// its normal is not continuous across, or of a pole): a reading in
    /// band, the point's distance or the turn of the normal across the line
    /// over the reach, is ranked by its margin, and a decided one (the point
    /// on a line the normal turns across, or on a pole) is a limit no
    /// tolerance moves, the pose not read (`[failure.taxonomy]` row 2).
    /// The reading is `geom_brep::dihedral_side::CreaseReading`, spelled
    /// out here, whose crate this one does not see.
    #[must_use]
    pub const fn of_crease(reading: Result<crate::MarginDiag, crate::Indeterminate>) -> Self {
        match reading {
            Err(diag) => Self::Margin(diag),
            Ok(_) => Self::Limit,
        }
    }

    /// **A reading within the band of a cone's apex**, stated once for
    /// every reader of one: in band. It carries no reading to tell a point
    /// at the apex from one in band of the axis, and a tighter tolerance
    /// may part the latter from it (row 1(b) above).
    #[must_use]
    pub const fn of_apex() -> Self {
        Self::InBand
    }

    /// The rung a reading refused with `e` stands as: kept by its kind.
    pub fn rung<A, E>(self, e: E) -> Rung<A, E> {
        match self.kind() {
            Kind::InBand => Rung::InBand(e),
            Kind::Blocked => Rung::Blocked(e),
            Kind::Unsettled => Rung::Unsettled(e),
            Kind::Capped => Rung::Capped(e),
        }
    }

    /// The one table of a refusal's kind.
    fn kind(self) -> Kind {
        match self {
            Self::Margin(cause) => match Kept::of(cause) {
                Kept::InBand(_) => Kind::InBand,
                Kept::Blocked(_) => Kind::Blocked,
            },
            Self::InBand => Kind::InBand,
            Self::Limit => Kind::Blocked,
            Self::Unsettled => Kind::Unsettled,
            Self::Capped(_) => Kind::Capped,
        }
    }
}

/// **The rung a reading refused with `e` stands as**, for a refusal that
/// may abort: kept by its kind ([`Refusal::rung`]), or, where it
/// refuses the whole query, stopping the ladder with `abort(e)`. The one
/// home of the rule. Its standing is read already, so the reading kept
/// may be another value than the one the standing was read off (a
/// refusal wrapped in its caller's answer, say). Where the two are one
/// value, [`Rung::refused`] says it, reading the standing off `e`.
pub fn rung_or_abort<A, E>(
    standing: Result<Refusal, Aborts>,
    e: E,
    abort: impl FnOnce(E) -> A,
) -> Rung<A, E> {
    match standing {
        Ok(refusal) => refusal.rung(e),
        Err(Aborts) => Rung::Aborts(abort(e)),
    }
}

impl<E> Kept<E> {
    /// The same kept kind over `f`'s reading: a reader whose refusal
    /// carries more than the cause it was ranked by.
    pub fn map<F>(self, f: impl FnOnce(E) -> F) -> Kept<F> {
        match self {
            Self::InBand(e) => Kept::InBand(f(e)),
            Self::Blocked(e) => Kept::Blocked(f(e)),
        }
    }
}

impl<A, E> From<Kept<E>> for Rung<A, E> {
    fn from(kept: Kept<E>) -> Self {
        match kept {
            Kept::InBand(e) => Self::InBand(e),
            Kept::Blocked(e) => Self::Blocked(e),
        }
    }
}

/// **One banded reading**, as every ladder reads its margin:
/// `margin` decided on `band` under `name`, or what the band left it
/// ([`Kept::of`]). A margin that is not finite reads no sign: it is
/// decided as its residual `x − x`, which is poison, so ±∞ is kept as a
/// limit rather than read as a maximally definite answer.
///
/// # Errors
///
/// The reading, kept.
pub fn decided<T: Decide, N: Names>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<Decided, Kept<Indeterminate>> {
    decided_as(name, margin, band).map_err(|kept| kept.map(N::erase))
}

/// [`decided`], what the band left kept as `name`'s own escalation.
fn decided_as<T: Decide, N: Names>(
    name: N,
    margin: Margin<T>,
    band: Band,
) -> Result<Decided, Kept<N::Escalation>> {
    decide_reported(name, readable(margin), band).map_err(kept_as::<N>)
}

/// The non-finite rule ([`decided`]): `margin` where it is finite, else
/// its residual.
fn readable<T: Decide>(margin: Margin<T>) -> Margin<T> {
    if crate::is_finite_length(margin.value()) {
        margin
    } else {
        Margin::of(margin.value() - margin.value())
    }
}

impl<A, D: Decision> Rung<A, Escalation<D>> {
    /// [`Rung::of_reading`] for a reading that carries its family's
    /// escalation, which the rung keeps.
    #[must_use]
    pub fn of_asked(reading: Result<Option<A>, Escalation<D>>) -> Self {
        Self::of_option(reading, |cause| kept_as::<D>(cause).into())
    }
}

impl<A> Rung<A, Indeterminate> {
    /// **One banded reading as a rung** ([`decided`]): answering where
    /// `answer` returns one and passing where it returns `None`; kept
    /// where the band decides nothing.
    pub fn decide<T: Decide>(
        name: impl Names,
        margin: Margin<T>,
        band: Band,
        answer: impl FnOnce(Decided) -> Option<A>,
    ) -> Self {
        Rung::asked(name, margin, band, answer)
            .map_kept(|cause| crate::decision::erased_as(name, cause))
    }

    /// [`Self::decide`] for a quantity nonnegative by construction (a
    /// norm, a fraction of one): its reading is a [`Magnitude`], and a
    /// definite `Negative` panics in the one place
    /// ([`decide_magnitude_reported`]) that states the precondition.
    pub fn decide_magnitude<T: Decide, N: Names>(
        name: N,
        margin: Margin<T>,
        band: Band,
        answer: impl FnOnce(Magnitude, MarginDiag) -> Option<A>,
    ) -> Self {
        match decide_magnitude_reported(name, readable(margin), band).map_err(N::erase) {
            Ok((magnitude, at)) => answer(magnitude, at).map_or(Self::Passes, Self::Answers),
            Err(cause) => Self::kept(cause),
        }
    }

    /// A reading that answers `Some`, says nothing (`None`: the zero
    /// band, passed to the later rungs), or did not decide (kept): an
    /// [`Indeterminate`] stands by its margin and never aborts, so the
    /// answer is `a` itself, with no refusal beside it.
    #[must_use]
    pub fn of_reading(reading: Result<Option<A>, Indeterminate>) -> Self {
        Self::of_option(reading, Self::kept)
    }

    /// A reading the band did not decide, kept as what it is
    /// ([`Kept::of`]).
    #[must_use]
    pub fn kept(cause: Indeterminate) -> Self {
        Kept::of(cause).into()
    }
}

impl<A, E> Rung<A, E> {
    /// [`Rung::decide`], keeping what the band did not decide as `name`'s
    /// own escalation, so the ladder's refusal still says which decision
    /// it was.
    pub fn asked<T: Decide, N: Names<Escalation = E>>(
        name: N,
        margin: Margin<T>,
        band: Band,
        answer: impl FnOnce(Decided) -> Option<A>,
    ) -> Self {
        match decided_as(name, margin, band) {
            Ok(decided) => answer(decided).map_or(Self::Passes, Self::Answers),
            Err(kept) => kept.into(),
        }
    }

    /// **A reading of an `Option` as its rung**, the one door for it:
    /// `Some(a)` answers `a`, `None` passes, and a refusal stands as
    /// `refused` says. [`Self::of_reading`] and [`Rung::answers`] read
    /// through it; they differ only in what a refusal can do, so each
    /// names that and nothing else.
    pub fn of_option<R>(reading: Result<Option<A>, R>, refused: impl FnOnce(R) -> Self) -> Self {
        match reading {
            Ok(Some(a)) => Self::Answers(a),
            Ok(None) => Self::Passes,
            Err(e) => refused(e),
        }
    }

    /// The rung with its kept reading mapped by `f`, for a reader whose
    /// refusal carries more than the reading's own cause (the entity it
    /// was read at). An answer and a pass are unchanged.
    pub fn map_kept<F>(self, f: impl FnOnce(E) -> F) -> Rung<A, F> {
        match self {
            Self::Answers(a) => Rung::Answers(a),
            Self::Aborts(a) => Rung::Aborts(a),
            Self::Passes => Rung::Passes,
            Self::InBand(e) => Rung::InBand(f(e)),
            Self::Blocked(e) => Rung::Blocked(f(e)),
            Self::Unsettled(e) => Rung::Unsettled(f(e)),
            Self::Capped(e) => Rung::Capped(f(e)),
        }
    }
}

impl<A, E> Rung<Result<A, E>, E> {
    /// **A reading of whether one rung holds** as its rung: holding
    /// answers `Ok(yes)`, not holding passes, and a refusal stands by
    /// `standing` ([`Self::answers`]). The one home of the reader that
    /// answers a `bool` over a refusal with a standing.
    pub fn holds(
        reading: Result<bool, E>,
        yes: A,
        standing: impl FnOnce(&E) -> Result<Refusal, Aborts>,
    ) -> Self {
        Self::answers(reading.map(|held| held.then_some(yes)), standing)
    }

    /// **A reading that answers `Some(a)`** as its rung: `Some` answers
    /// `Ok(a)`, `None` passes, and a refusal stands by `standing`
    /// ([`Self::refused`]): [`Self::holds`] where the answer is read
    /// rather than fixed.
    pub fn answers(
        reading: Result<Option<A>, E>,
        standing: impl FnOnce(&E) -> Result<Refusal, Aborts>,
    ) -> Self {
        Self::of_option(reading.map(|a| a.map(Ok)), |e| {
            Self::refused(e, standing, Err)
        })
    }
}

impl<A, E> Rung<A, E> {
    /// **The rung a reading refused with `e` stands as**, its standing
    /// read off `e` itself: kept by its kind, or, where it refuses the
    /// whole query, stopping the ladder with `abort(e)`
    /// ([`rung_or_abort`], the rule's one home, which this reads). The
    /// shape for a rung whose kept reading and whose standing are one
    /// value; a caller that keeps another value than the one its
    /// standing is read off calls [`rung_or_abort`] itself. `abort` is
    /// `Err` for a ladder answering `Result`, the identity for one whose
    /// abort is the refusal itself.
    pub fn refused(
        e: E,
        standing: impl FnOnce(&E) -> Result<Refusal, Aborts>,
        abort: impl FnOnce(E) -> A,
    ) -> Self {
        rung_or_abort(standing(&e), e, abort)
    }
}

/// **What an answer may do with the kept readings ahead of it**, which
/// the caller of [`climb`] declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answering {
    /// Any answering rung gives the one answer, so which rung answers
    /// does not matter: an identity's "apart", a side every off-plane
    /// point reads alike. A kept reading ahead of the answer could only
    /// have given the same answer, so its run is spliced superseded.
    ///
    /// The answer may carry which rung gave it (its witness), but only as
    /// a diagnostic: a name a refusal or a record shows, never a value a
    /// later decision reads. A payload that decides anything downstream
    /// makes the ladder [`Self::First`].
    Any,
    /// Which rung answers chooses the answer: the first candidate within,
    /// the first member that projects. A kept reading ahead of the answer
    /// may truly have answered first, so the answer rests on it and its
    /// run is spliced live.
    ///
    /// **When a "which" answer is given past a kept rung, and when it is
    /// not** (the one statement of the rule; PR 6553's `place_off`
    /// ruling). A consumer that reads WHICH rung answered asks one of two
    /// questions, and a site tells them apart by asking: *can two rungs
    /// both answer, by the door's premise, within the band?* (Not "in
    /// exact arithmetic": two answers a band apart are two answers.)
    ///
    /// - **At most one can** (the answer is unique by the door's premise:
    ///   `rim_wedge::shared_rim`'s one shared rim, where two would be no
    ///   rim contact the door claims to see). A later rung decided to
    ///   answer shows the kept rung ahead was not one, so the ladder gives
    ///   it here, under `First`, its kept runs live.
    /// - **Several can, and the consumer reads the first in order** (the
    ///   cell holding a point, `CarrierLoop::place_off`'s edge; the cut
    ///   that rotates a pairing, `splitting::join::conic_pairs`; the end
    ///   whose spread is read next, `boolean::reduce`'s line-cone apex end;
    ///   the surface carrying an iso, `edge_join::joinable`). A
    ///   kept rung ahead may be the answer itself, so no later rung
    ///   answers past it: the site refuses at its first kept rung, which
    ///   is the plain `?`, not a climb.
    First,
    /// **[`Self::First`], but that the answer does not rest on a rung ahead of
    /// it that no member of the box could answer by** ([`Self::first_over`]).
    /// Every member is left undecided there on the same readings, so each goes
    /// on to the same later rungs, whatever that one would have answered. Its
    /// run is spliced superseded, and every other one live.
    ///
    /// The rung's whole run says so, by [`climb_agreeing`]'s rule, and not the
    /// reading that its refusal names: beside one in band throughout, another
    /// that only straddles the band may be decided at a member, which then
    /// answers there. A rung that passed over something it left open is judged
    /// alike.
    FirstOver {
        /// Whether the rungs are read at a point, a box of one member.
        one_member: bool,
    },
}

impl Answering {
    /// [`Self::FirstOver`], for rungs read at the scalar `T`.
    #[must_use]
    pub fn first_over<T: Decide>() -> Self {
        Self::FirstOver {
            one_member: one_member::<T>(),
        }
    }
}

/// What a ladder read ([`climb`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Climb<A, E> {
    /// A rung answered: its index among the rungs, and its answer.
    Answered {
        /// The answering rung's index. Under [`Answering::Any`] it is a
        /// diagnostic only: which rung answered rests on rung order, so no
        /// caller branches on it.
        at: usize,
        /// Its answer.
        answer: A,
    },
    /// Every rung passed.
    Passed,
    /// No rung answered and at least one was kept: the one it refuses on
    /// ([`Evidence`]'s ranking).
    Undecided(E),
}

impl<A, E> Climb<A, E> {
    /// The ladder's outcome as one reading ([`Rung::of_reading`]'s
    /// inverse): the answer, `None` where every rung passed, and the
    /// ranked kept reading where none answered.
    ///
    /// # Errors
    ///
    /// That kept reading.
    pub fn into_reading(self) -> Result<Option<A>, E> {
        match self {
            Self::Answered { answer, .. } => Ok(Some(answer)),
            Self::Passed => Ok(None),
            Self::Undecided(e) => Err(e),
        }
    }
}

/// Reads `rungs` in order through `read` under the ladder's rule (module
/// docs), recording as a serial read of the same rungs would, in rung
/// order.
///
/// Each kept reading's run is held until the ladder's outcome is known:
/// spliced whole where no later rung answers (the escalation is what the
/// outcome rests on); where one does, spliced superseded under
/// [`Answering::Any`] and whole under [`Answering::First`], or after a
/// [`Rung::Aborts`]; under [`Answering::FirstOver`] each by its own.
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb<I, A, E>(
    answering: Answering,
    rungs: impl IntoIterator<Item = I>,
    read: impl FnMut(I) -> Rung<A, E>,
) -> Climb<A, E> {
    match climb_evidence(answering, rungs, read) {
        Ok((at, answer)) => Climb::Answered { at, answer },
        Err(kept) => kept.refusal().map_or(Climb::Passed, Climb::Undecided),
    }
}

/// [`climb`], keeping everything the rungs kept where none answered: the
/// [`Evidence`] whole, for a caller that ranks two ladders' evidence
/// together ([`Evidence::then`]). Empty evidence is every rung passed.
///
/// # Errors
///
/// That evidence, where no rung answered or aborted.
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_evidence<I, A, E>(
    answering: Answering,
    rungs: impl IntoIterator<Item = I>,
    read: impl FnMut(I) -> Rung<A, E>,
) -> Result<(usize, A), Evidence<E>> {
    climb_from(std::panic::Location::caller(), answering, rungs, read)
}

/// [`climb_evidence`]'s body, for the ladder `caller` climbs: where the
/// first-refusal mutant asks whether it fires.
#[cfg_attr(not(any_first_mutant), allow(unused_variables))]
fn climb_from<I, A, E>(
    caller: &'static std::panic::Location<'static>,
    answering: Answering,
    rungs: impl IntoIterator<Item = I>,
    mut read: impl FnMut(I) -> Rung<A, E>,
) -> Result<(usize, A), Evidence<E>> {
    let mut held = Held::default();
    let mut rungs = rungs.into_iter();
    let mut at = 0;
    while let Some(taken) = held.read_next(&mut rungs, &mut read) {
        let Some((answer, aborts)) = taken else {
            // The first-refusal mutant (`scripts/any-first-mutant.sh`): an
            // `Any` ladder refuses at its first kept rung, so a pin that
            // stays green under it does not reach the answer past one.
            #[cfg(any_first_mutant)]
            if mutant_fires(caller) && answering == Answering::Any && !held.kept.is_empty() {
                return Err(held.splice_all(false));
            }
            at += 1;
            continue;
        };
        match answering {
            _ if aborts => held.splice_all(false),
            Answering::Any => held.splice_all(true),
            Answering::First => held.splice_all(false),
            Answering::FirstOver { one_member } => held.splice_where(|run| run.goes(one_member)),
        };
        return Ok((at, answer));
    }
    Err(held.splice_all(false))
}

/// [`climb_any`]'s and [`climb_every`]'s question, whose items are used up
/// as they are read.
fn yes_or_no<E>(name: impl Names, readings: impl FnOnce() -> Result<bool, E>) -> Result<bool, E> {
    ask(
        name,
        || readings().map(Answered::<bool, ()>::bare),
        |_| AttemptEnd::Unread,
    )
    .map(|answered| answered.answer)
}

/// **Whether any of `items` holds**, asked as one question of the reader
/// door: an item that holds answers yes, past any item kept undecided
/// ahead of it ([`Answering::Any`]), and all of them read as not holding
/// answers no. The record holds that answer under `name`
/// ([`crate::k_stats::asked`]) and no item's reading.
///
/// The caller goes on from yes or no alone: what an item's reading wrote
/// elsewhere, or which item held, is on no record, so it may name a
/// refusal and decide nothing.
///
/// # Errors
///
/// No item holds and one was kept: the refusal [`Evidence`] ranks first,
/// by the `standing` its type states. Or an item whose standing aborts.
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_any<I, E>(
    name: impl Names,
    items: impl IntoIterator<Item = I>,
    mut holds: impl FnMut(I) -> Result<bool, E>,
    standing: impl Fn(&E) -> Result<Refusal, Aborts>,
) -> Result<bool, E> {
    let holds = |item| holds(item).map(|held| held.then_some(()));
    climb_any_found(name, items, holds, standing).map(|found| found.is_some())
}

/// **[`climb_any`], and what the item that held says of itself**: `finds`
/// reads an item as `Some` where it holds. The record holds whether one does,
/// as there. Which one, and what it says, is on no record, and another item may
/// answer at a member of a box: the caller may name a refusal by it, and
/// decides nothing on it.
///
/// # Errors
///
/// As [`climb_any`].
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_any_found<I, A, E>(
    name: impl Names,
    items: impl IntoIterator<Item = I>,
    mut finds: impl FnMut(I) -> Result<Option<A>, E>,
    standing: impl Fn(&E) -> Result<Refusal, Aborts>,
) -> Result<Option<A>, E> {
    let caller = std::panic::Location::caller();
    let mut found = None;
    let any = yes_or_no(name, || {
        let climbed = climb_from(caller, Answering::Any, items, |item| match finds(item) {
            Ok(Some(what)) => Rung::Answers(Ok(what)),
            Ok(None) => Rung::Passes,
            Err(e) => Rung::refused(e, &standing, Err),
        });
        match climbed {
            Ok((_, held)) => {
                found = Some(held?);
                Ok(true)
            }
            Err(kept) => kept.refusal().map_or(Ok(false), Err),
        }
    })?;
    debug_assert_eq!(any, found.is_some());
    Ok(found)
}

/// **Whether every one of `items` holds**: [`climb_any`]'s dual. An item
/// that does not hold answers no, past any item kept undecided ahead of
/// it, and all of them holding answers yes.
///
/// # Errors
///
/// As [`climb_any`]: every item decided holds, and one was kept.
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_every<I, E>(
    name: impl Names,
    items: impl IntoIterator<Item = I>,
    mut holds: impl FnMut(I) -> Result<bool, E>,
    standing: impl Fn(&E) -> Result<Refusal, Aborts>,
) -> Result<bool, E> {
    let caller = std::panic::Location::caller();
    yes_or_no(name, || {
        let climbed = climb_from(caller, Answering::Any, items, |item| {
            Rung::holds(holds(item).map(|held| !held), (), &standing)
        });
        match climbed {
            Ok((_, fails)) => fails.map(|()| false),
            Err(kept) => kept.refusal().map_or(Ok(true), Err),
        }
    })
}

/// **The next rung, read**: the iterator's step and the reading under one
/// [`detached`], so whatever the iterator itself records (a lazily mapped
/// reading) is held with the rung's own run, and spliced as the rung's
/// outcome says. The one way every entry point reads a rung. The run of an
/// exhausted iterator's last step is spliced at once.
///
/// All of the iterator's own recording up to a yielded item is attributed
/// to that item's rung: a `.filter` that decides before a climb, say, has
/// the readings of every item it skips held with the next rung it yields,
/// and spliced (superseded or live) as that rung is.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the ladder's rung, held until the climb knows whether it answers or is kept"
)]
fn next_rung<I, A, E>(
    rungs: &mut impl Iterator<Item = I>,
    read: &mut impl FnMut(I) -> Rung<A, E>,
) -> Option<(Rung<A, E>, Detached)> {
    let (got, log) = detached(|| rungs.next().map(&mut *read));
    match got {
        Some(got) => Some((got, log)),
        None => {
            splice(log);
            None
        }
    }
}

/// **Where the first-refusal mutant fires** (`scripts/any-first-mutant.sh`):
/// at a climb whose caller lies in a range that the running test's own entry
/// of the plan lists, the test named by its thread (libtest names it after the
/// test), so a pin is run against its own site's ladders alone. A climb on
/// another thread does not fire, which reads as a pin that does not pin: loud,
/// not silent.
///
/// The plan (`<pin>=<file>:<lo>-<hi>,…;…`) is a file whose path is compiled in
/// (`AFM_PLAN_FILE`) and whose text is read once a process, so one build serves
/// both of the script's runs: with an empty plan nothing fires, and that is its
/// control. A plan that cannot be read fires nowhere either, so the mutant's run
/// finds every pin green and fails; a panic would read as the red it looks for.
/// The cfg without the variable does not compile.
#[cfg(any_first_mutant)]
fn mutant_fires(caller: &std::panic::Location<'_>) -> bool {
    static PLAN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let plan =
        PLAN.get_or_init(|| std::fs::read_to_string(env!("AFM_PLAN_FILE")).unwrap_or_default());
    let thread = std::thread::current();
    let Some(test) = thread.name().and_then(|name| name.rsplit("::").next()) else {
        return false;
    };
    let within = |range: &str| {
        let Some((file, lines)) = range.rsplit_once(':') else {
            return false;
        };
        let Some((lo, hi)) = lines.split_once('-') else {
            return false;
        };
        let (Ok(lo), Ok(hi)) = (lo.parse::<u32>(), hi.parse::<u32>()) else {
            return false;
        };
        caller.file() == file && (lo..=hi).contains(&caller.line())
    };
    plan.split(';')
        .filter_map(|entry| entry.split_once('='))
        .filter(|&(pin, _)| pin == test)
        .any(|(_, ranges)| ranges.split(',').any(within))
}

/// **The runs a ladder has read, held in rung order** until its outcome
/// is known, and what its kept rungs kept ([`Evidence`]): the one
/// recording discipline of [`climb_evidence`], [`climb_agreeing`] and
/// [`climb_differing`]. It is no [`crate::k_stats::OpenRuns`], which has one
/// answer for all its runs: here each rung's run is settled by itself, a decided
/// one held only to keep its place.
struct Held<E> {
    kept: Evidence<E>,
    /// Each run read since the first kept one.
    runs: Vec<Run>,
    /// The place of the rung read last, one past it where none was.
    next: usize,
}

/// One rung's run, held.
struct Run {
    /// The rung's place in the ladder.
    at: usize,
    log: Detached,
    left: Left,
}

/// What a held rung left of the question.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Left {
    /// Nothing: it answered, or passed on decided readings.
    Decided,
    /// It passed over readings that it left undecided; `shown` where its record
    /// shows all of them.
    PassedOver {
        /// Whether the record shows them all.
        shown: bool,
    },
    /// It was kept in band ([`Rung::InBand`]), and its record shows all that
    /// it left undecided.
    InBand,
    /// It was kept on anything else, or beside it: a limit, a cap, a reading
    /// that did not settle.
    Limit,
}

impl Run {
    /// Whether an agreeing ladder may answer past this rung
    /// ([`climb_agreeing`]). At a point it may, whatever the rung was kept on:
    /// no other member could decide it otherwise.
    fn passed(&self, one_member: bool) -> bool {
        match self.left {
            Left::Decided | Left::PassedOver { .. } => true,
            Left::InBand | Left::Limit if one_member => true,
            Left::InBand => self.open_throughout(),
            Left::Limit => false,
        }
    }

    /// Whether the answer of a later rung leaves nothing of this one, where
    /// which rung answers chooses the answer ([`Answering::FirstOver`]).
    fn goes(&self, one_member: bool) -> bool {
        match self.left {
            Left::Decided => false,
            Left::PassedOver { .. } | Left::InBand | Left::Limit if one_member => true,
            Left::PassedOver { shown: true } | Left::InBand => self.open_throughout(),
            Left::PassedOver { shown: false } | Left::Limit => false,
        }
    }

    /// Whether every reading that the rung left undecided is so at every member
    /// of the box: each a terminal sliver, and none open on no margin.
    fn open_throughout(&self) -> bool {
        let log = self.log.recorded();
        let open = log.left_open();
        (open.escalated.is_some() && !open.on_no_margin())
            && (log.escalations.iter()).all(|left| left.source.terminal_sliver)
    }
}

impl<E> Default for Held<E> {
    fn default() -> Self {
        Self {
            kept: Evidence::default(),
            runs: Vec::new(),
            next: 0,
        }
    }
}

impl<E> Held<E> {
    /// Reads the next rung and [takes](Self::take) it, `None` past the last. A
    /// rung that left something its record does not show is kept as a limit.
    fn read_next<I, A>(
        &mut self,
        rungs: &mut impl Iterator<Item = I>,
        read: &mut impl FnMut(I) -> Rung<A, E>,
    ) -> Option<Option<(A, bool)>> {
        let at = self.next;
        let (got, unshown) = unshown_in(|| next_rung(rungs, read));
        let (got, log) = got?;
        let taken = self.take(got, log);
        if let Some(run) = self.runs.last_mut()
            && unshown
            && run.at == at
        {
            run.left = match run.left {
                Left::InBand => Left::Limit,
                Left::PassedOver { .. } => Left::PassedOver { shown: false },
                left => left,
            };
        }
        Some(taken)
    }

    /// Takes one rung's reading and its run: a passing or kept rung is
    /// held (a pass on decided readings ahead of every kept one spliced at
    /// once), an answer or an abort is held live and handed back, with whether
    /// it aborts.
    fn take<A>(&mut self, got: Rung<A, E>, log: Detached) -> Option<(A, bool)> {
        let at = self.next;
        self.next += 1;
        let (left, answer) = match got {
            Rung::Answers(answer) => (Left::Decided, Some((answer, false))),
            Rung::Aborts(answer) => (Left::Decided, Some((answer, true))),
            Rung::Passes if log.recorded().left_open().any() => {
                (Left::PassedOver { shown: true }, None)
            }
            Rung::Passes if self.runs.is_empty() => {
                splice(log);
                return None;
            }
            Rung::Passes => (Left::Decided, None),
            Rung::InBand(e) => {
                self.kept.in_band(e);
                (Left::InBand, None)
            }
            Rung::Blocked(e) => {
                self.kept.blocked(e);
                (Left::Limit, None)
            }
            Rung::Unsettled(e) => {
                self.kept.unsettled(e);
                (Left::Limit, None)
            }
            Rung::Capped(e) => {
                self.kept.capped(e);
                (Left::Limit, None)
            }
        };
        self.runs.push(Run { at, log, left });
        answer
    }

    /// Splices every held run in rung order, a kept one superseded where
    /// `supersede` (the answer does not rest on it), and hands back what
    /// was kept.
    fn splice_all(self, supersede: bool) -> Evidence<E> {
        self.splice_where(|run| {
            supersede && !matches!(run.left, Left::Decided | Left::PassedOver { .. })
        })
    }

    /// Splices every held run in rung order, each superseded where it `goes`,
    /// and hands back what was kept.
    fn splice_where(self, goes: impl Fn(&Run) -> bool) -> Evidence<E> {
        let stays = |run: &Run| run.left == Left::Limit && !goes(run);
        if self.kept.unsettled.is_some() && self.runs.iter().any(stays) {
            note_unsettled();
        }
        for run in self.runs {
            if goes(&run) {
                splice_superseded(run.log);
            } else {
                splice(run.log);
            }
        }
        self.kept
    }

    /// Closes an agreeing ladder that no disagreement and no abort ended,
    /// `answered` where some rung answered: the evidence it is undecided on,
    /// or `None` where it answers past every kept rung.
    fn agreed<T: Decide>(self, answered: bool) -> Option<Evidence<E>> {
        let at_a_point = one_member::<T>();
        // Misses a rung that only straddles over a box, the one that a point
        // `T` would wrongly answer past: `climb_agreeing` says why.
        debug_assert!(
            !at_a_point
                || (self
                    .runs
                    .iter()
                    .filter(|run| !matches!(run.left, Left::PassedOver { .. }))
                    .flat_map(|run| &run.log.recorded().escalations))
                .all(|left| !(left.source.terminal_sliver && left.source.margin.over_a_box())),
            "a point ladder's rung left a reading in band throughout a box (climb_agreeing says \
             what T owes)"
        );
        let open = !self.runs.iter().all(|run| run.passed(at_a_point));
        if answered && !open {
            self.splice_all(true);
            return None;
        }
        if self.kept.unsettled.is_some() {
            note_unsettled();
        }
        for mut run in self.runs {
            if matches!(run.left, Left::Decided | Left::PassedOver { .. }) {
                splice(run.log);
                continue;
            }
            if open && !at_a_point {
                run.log.a_split_may_decide();
            }
            // A rung left open with nothing to say so is named, at a point
            // too: a drive splits a leaf that holds the name.
            if run.log.recorded().escalations.is_empty() {
                read_candidate(AGREEING_RUNGS, [run.at, 0], || {
                    splice(run.log);
                    (CandidateRead::Unread, ())
                });
            } else {
                splice(run.log);
            }
        }
        Some(self.kept)
    }
}

/// The search an agreeing ladder is ([`climb_agreeing`]): its candidates are
/// its rungs, by their place, and one it leaves open on no margin is unread.
/// It opens with no mark of its own, so that a ladder with no such rung leaves
/// its readings alone.
const AGREEING_RUNGS: SearchSite = SearchSite::new(
    "agreeing_rungs",
    "the readings whose answers are checked against each other",
);

/// Two decided answers of one agreeing ladder that differ
/// ([`climb_agreeing`]): the first, and the one that disagreed with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Disagree<A> {
    /// The first answer read.
    pub first: A,
    /// The later answer that differs from it.
    pub other: A,
}

/// **The ladder that reads every rung and checks its answers agree**:
/// [`Answering::Any`]'s premise, every answering rung gives one answer,
/// read rather than assumed: `agree` says whether two answers are one.
/// Every rung is read (an abort still stops it). Where every decided
/// answer agrees, that answer. A rung kept beside it is spliced superseded:
/// the agreement was checked among the decided rungs only, and the kept
/// rung's own answer is unread, so the record says the answer does not rest
/// on it, not that it agreed. Where none answers, the kept readings ranked
/// ([`Evidence`]) or [`Climb::Passed`].
///
/// **A kept rung is answered past only where every member of the box leaves
/// it undecided too.** A member may otherwise decide it against the rest,
/// which is that member's [`Disagree`], and a leaf that answered would certify
/// past it. Over an enclosing scalar `T` the rung's own record shows it, where
/// the rung was kept in band and all it left undecided are terminal slivers
/// ([`Indeterminate::terminal_sliver`]), with nothing left open on no margin
/// beside them ([`LeftOpen::on_no_margin`](crate::k_stats::LeftOpen::on_no_margin)).
///
/// **At a point there are no other members, and any decided rung answers past
/// every kept one**, whatever it was kept on. A reading that is no number is no
/// exception: a rung's run holds each reading that its own search met and went
/// past, and one of those says nothing of the rungs that decided.
///
/// `T` is the scalar that the rungs read at, and **a point `T` over boxes
/// answers past what it must not**. A debug assertion refuses a point `T` whose
/// rung left a reading in band throughout a box, and **that misses the case
/// that would do harm**: such a rung is passed by a box's own rule too, and the
/// one that must not be, whose readings only straddle the band, is not caught.
/// A point run leaves those as well: two bounds of one number that disagree
/// ([`crate::k_stats::straddle`]) give an enclosure and no box, as a ring's
/// paths across a round wall do, and that door knows no scalar to tell the two
/// apart by. *Not yet*: it is told one
/// (`work/attempts/a-point-ladder-over-boxes-is-not-caught-where-a-rung-only-straddles.md`).
/// A reader that decides over boxes of its own in a point run would meet the
/// assertion, though to answer past it is right there: `geom_brep`'s
/// spline-face search and `within_band`'s floor do, and no agreeing ladder is
/// known to read them.
///
/// **Otherwise the ladder is undecided, and a split may decide it**: every run
/// is live, and none of its readings is final, since the driver refuses a
/// leaf outright at a reading that no smaller box decides
/// (`editor_core::drive`). A rung open on no margin is named on the record as
/// a search's candidate left unread ([`CandidateRead::Unread`]), and the
/// driver splits a leaf that holds the name, whatever its witness holds. So a
/// caller that goes on to another ladder certifies over no member that decides
/// this one otherwise.
///
/// # Errors
///
/// [`Disagree`] where two decided answers differ, with every run read
/// spliced live. What a disagreement means is the caller's: a fault where
/// the answers are readings of one fact (`seam_germ_side`, `tangent_lump`,
/// which map it to `ClassificationInvariant`), or a valid answer of its
/// own where two answers differing is the answer (a mixed departure).
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_agreeing<T: Decide, I, A, E>(
    rungs: impl IntoIterator<Item = I>,
    mut read: impl FnMut(I) -> Rung<A, E>,
    agree: impl Fn(&A, &A) -> bool,
) -> Result<Climb<A, E>, Disagree<A>> {
    #[cfg(any_first_mutant)]
    let caller = std::panic::Location::caller();
    let mut held = Held::default();
    let mut first: Option<(usize, A)> = None;
    let mut rungs = rungs.into_iter();
    let mut next = 0;
    while let Some(taken) = held.read_next(&mut rungs, &mut read) {
        let at = next;
        next += 1;
        let Some((answer, aborts)) = taken else {
            // The first-refusal mutant (`climb_evidence`'s).
            #[cfg(any_first_mutant)]
            if mutant_fires(caller) && !held.kept.is_empty() {
                return Ok(held
                    .splice_all(false)
                    .refusal()
                    .map_or(Climb::Passed, Climb::Undecided));
            }
            continue;
        };
        if aborts {
            held.splice_all(false);
            return Ok(Climb::Answered { at, answer });
        }
        match first {
            None => first = Some((at, answer)),
            Some((_, ref seen)) if agree(seen, &answer) => {}
            Some((_, seen)) => {
                held.splice_all(false);
                return Err(Disagree {
                    first: seen,
                    other: answer,
                });
            }
        }
    }
    let open = held.agreed::<T>(first.is_some());
    Ok(match (first, open.and_then(Evidence::refusal)) {
        (_, Some(open)) => Climb::Undecided(open),
        (Some((at, answer)), None) => Climb::Answered { at, answer },
        (None, None) => Climb::Passed,
    })
}

/// What a differing ladder read ([`climb_differing`]).
#[derive(Clone, Debug, PartialEq)]
pub enum Differing<A, E> {
    /// Two decided answers differ, which is the answer: the first answer
    /// read that the later one differs from, and that later one.
    Differ(Disagree<A>),
    /// Every rung decided and no two answers differ: each answer, in rung
    /// order (a passing rung gives none).
    Agreed(Vec<A>),
    /// A rung refused the whole question, with the answer it stopped on.
    Aborted(A),
    /// No two decided answers differ and at least one rung was kept: the
    /// one it refuses on ([`Evidence`]'s ranking).
    Undecided(E),
}

/// **The ladder where two decided answers that differ are the answer**:
/// a mixed reading (a face's bounds on both sides of a plane, rides of
/// both signs over one point) is a theorem of any two rungs, whatever the
/// others read, so the first decided pair that differs answers, past
/// every rung kept ahead of it or between. Only where none differ does
/// the agreement stand, and it needs every rung: an answer is
/// [`Differing::Agreed`] only where no rung was kept.
///
/// `differ` says whether two answers differ. It need not be an
/// equivalence's complement (a side `On` differs from neither `In` nor
/// `Out`), so each answer is read against every earlier one, and the
/// pair it gives is the earliest later answer with the earliest earlier
/// one it differs from.
///
/// [`climb_agreeing`] reads the same rungs where a disagreement is the
/// caller's to judge (a fault, or an answer it maps itself) and the
/// decided agreement answers past a kept rung, over a box only one that no
/// member decides; here the disagreement is the answer and the agreement does
/// not answer past one.
///
/// Recording: a difference supersedes every kept rung's run (the answer
/// rests on the two decided rungs alone); an agreement has none kept; an
/// abort and an undecided outcome keep every run live. Every run is
/// spliced in rung order.
#[cfg_attr(any_first_mutant, track_caller)]
pub fn climb_differing<I, A, E>(
    rungs: impl IntoIterator<Item = I>,
    mut read: impl FnMut(I) -> Rung<A, E>,
    differ: impl Fn(&A, &A) -> bool,
) -> Differing<A, E> {
    let mut held = Held::default();
    let mut answers: Vec<A> = Vec::new();
    #[cfg(any_first_mutant)]
    let caller = std::panic::Location::caller();
    let mut rungs = rungs.into_iter();
    while let Some((got, log)) = next_rung(&mut rungs, &mut read) {
        let Some((answer, aborts)) = held.take(got, log) else {
            // The first-refusal mutant (`climb_evidence`'s).
            #[cfg(any_first_mutant)]
            if mutant_fires(caller) && !held.kept.is_empty() {
                return held
                    .splice_all(false)
                    .refusal()
                    .map_or(Differing::Agreed(answers), Differing::Undecided);
            }
            continue;
        };
        if aborts {
            held.splice_all(false);
            return Differing::Aborted(answer);
        }
        if let Some(i) = answers.iter().position(|seen| differ(seen, &answer)) {
            held.splice_all(true);
            return Differing::Differ(Disagree {
                first: answers.swap_remove(i),
                other: answer,
            });
        }
        answers.push(answer);
    }
    held.splice_all(false)
        .refusal()
        .map_or(Differing::Agreed(answers), Differing::Undecided)
}

/// What an identity ladder's data answer ([`read_identity`]): a
/// [`Climb`] in the identity's own terms, which carry what `Climb` does
/// not — the answering datum's sign, and the data's joint margin where
/// the identity holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IdentityLadder<E> {
    /// A datum decided past the band: the identity does not hold. `at` is
    /// its index in the data, `decided` its reading.
    Apart {
        /// The answering datum's index.
        at: usize,
        /// Its reading: the sign (never [`Sign::Zero`]) and the margin
        /// it was decided on.
        decided: Decided,
    },
    /// Every datum decided `Zero`: the identity holds. Its margin is the
    /// first datum's reading, proven only where every datum's is
    /// ([`MarginDiag::jointly`]); not the largest of them (`None` for no
    /// data).
    Zero(Option<MarginDiag>),
    /// No datum decided past the band and one did not decide: the first
    /// that cannot be read (its margin poisoned), else the first in band.
    /// It carries its datum's own escalation.
    Undecided(E),
}

impl<E> IdentityLadder<E> {
    /// The identity as a yes-or-no reading: `true` where every datum
    /// decided `Zero`, `false` where one decided apart.
    ///
    /// # Errors
    ///
    /// The kept reading, where none decided apart and one did not decide.
    pub fn holds(self) -> Result<bool, E> {
        match self {
            Self::Apart { .. } => Ok(false),
            Self::Zero(_) => Ok(true),
            Self::Undecided(cause) => Err(cause),
        }
    }
}

/// **Whether two descriptions are one**, read off `data` that are each
/// zero exactly where the two agree, every datum decided on `band` under
/// its own name: the ladder ([`climb`], [`Answering::Any`]: every datum
/// decided apart says the same "not one") whose answer is a datum decided
/// apart.
///
/// **A datum's name is a decision**: one variant of the family its door
/// declares.
pub fn read_identity<T: Decide, N: Names>(
    data: impl IntoIterator<Item = (N, Margin<T>)>,
    band: Band,
) -> IdentityLadder<N::Escalation> {
    let mut joint: Option<MarginDiag> = None;
    let climbed = climb(Answering::Any, data, |(name, margin)| {
        Rung::asked(name, margin, band, |decided| match decided.sign {
            Sign::Positive | Sign::Negative => Some(decided),
            Sign::Zero => {
                joint = Some(joint.map_or(decided.margin, |first| first.jointly(decided.margin)));
                None
            }
        })
    });
    match climbed {
        Climb::Answered {
            at,
            answer: decided,
        } => IdentityLadder::Apart { at, decided },
        Climb::Passed => IdentityLadder::Zero(joint),
        Climb::Undecided(cause) => IdentityLadder::Undecided(cause),
    }
}

/// **An identity's data beneath a sum that did not decide `Zero`.**
/// Every datum decided `Zero`, and each bounds from below how far the two
/// descriptions stand apart somewhere on the whole carriers, their
/// separation; `upper`, the reading of a sum of the data's magnitudes,
/// bounds the displacement from above. Past the band it straddles the
/// band with the data, under the site's `straddle` row
/// ([`crate::k_stats::straddle`]); short of deciding, it is its own
/// reading. `data` is the data's `Zero` as [`IdentityLadder::Zero`] keeps
/// it, the first datum's reading, so the straddle's low end is that
/// datum's reading and not the largest of them.
///
/// A datum bounds the carriers' separation, not the displacement over a
/// part of them: two spheres tangent inside each other stand within the
/// band near the tangency while their centre datum reads the whole
/// offset. So over a consumed extent the low end is the carriers', and
/// the straddle says only that neither bound answers for the extent.
///
/// # Panics
///
/// Where `upper` decided `Zero`, the caller's one carrier, or
/// `Negative`, which a sum of magnitudes never reads
/// ([`crate::k_stats::straddle`]'s panic).
pub fn data_beneath_sum<N: Names>(
    straddle: N,
    data: MarginDiag,
    upper: Result<Decided, Indeterminate>,
    band: Band,
) -> Indeterminate {
    match upper {
        Ok(upper) => N::erase(crate::k_stats::straddle(
            straddle,
            SettledSign {
                sign: Sign::Zero,
                margin: data,
            },
            upper,
            band,
        )),
        Err(diag) => diag,
    }
}

/// **The one ranking of what a run of readings kept** when none of them
/// answered — a ladder's rungs ([`climb`]), and any other run of readings
/// that keeps refusals while it looks for one that decides:
///
/// 1. the first reading whose allowed work ran out ([`Rung::Capped`]):
///    the question is still open there, and allowing more work is the one
///    recourse that changes nothing in the model or the tolerance;
/// 2. else the first blocked reading — a limit no tolerance moves, true of
///    every reading it stopped whatever the band, and its own recourse is
///    the one that frees those readings;
/// 3. else the first in-band reading — a margin a tighter tolerance would
///    decide, carried with its value. It is not ranked first because the
///    reading it stopped went no further: a tighter tolerance may decide
///    it and still leave it to meet the limit;
/// 4. else the first unsettled reading ([`Rung::Unsettled`]): it carries
///    no margin, and the band moves it;
/// 5. else neither, and the caller says what that means.
#[derive(Debug)]
pub struct Evidence<E> {
    capped: Option<E>,
    blocked: Option<E>,
    in_band: Option<E>,
    unsettled: Option<E>,
}

/// [`Evidence`]'s verdict.
#[derive(Debug)]
pub enum Ranked<E> {
    /// The first cap reached.
    Capped(E),
    /// No cap reached; the first limit met.
    Blocked(E),
    /// No cap and no limit; the first in-band reading.
    InBand(E),
    /// Neither a limit nor a margin in band; the first unsettled reading.
    Unsettled(E),
    /// Neither was kept.
    Neither,
}

impl<E> Default for Evidence<E> {
    fn default() -> Self {
        Self {
            capped: None,
            blocked: None,
            in_band: None,
            unsettled: None,
        }
    }
}

impl<E> Evidence<E> {
    /// Keeps `e` as a reading whose allowed work ran out
    /// ([`Rung::Capped`]), if it is the first.
    pub fn capped(&mut self, e: E) {
        self.capped.get_or_insert(e);
    }

    /// Keeps `e` as a limit met, if it is the first.
    pub fn blocked(&mut self, e: E) {
        self.blocked.get_or_insert(e);
    }

    /// Keeps `e` as an in-band reading, if it is the first.
    pub fn in_band(&mut self, e: E) {
        self.in_band.get_or_insert(e);
    }

    /// Keeps `e` as the kind `refusal` keeps it as (its rung,
    /// [`Refusal::rung`]), if it is the first of its kind: for a run of
    /// readings outside a climb, which no reading of answers (the cuts a
    /// later search reads its candidates off).
    pub fn keep(&mut self, refusal: Refusal, e: E) {
        match refusal.kind() {
            Kind::InBand => self.in_band(e),
            Kind::Blocked => self.blocked(e),
            Kind::Unsettled => self.unsettled(e),
            Kind::Capped => self.capped(e),
        }
    }

    /// Keeps `e` as what `standing` says it is ([`Self::keep`]), for a
    /// refusal that may abort ([`rung_or_abort`]'s twin outside a climb).
    ///
    /// # Errors
    ///
    /// `e`, where it refuses the whole query: the run stops on it.
    pub fn keep_or_abort(&mut self, standing: Result<Refusal, Aborts>, e: E) -> Result<(), E> {
        match standing {
            Ok(refusal) => {
                self.keep(refusal, e);
                Ok(())
            }
            Err(Aborts) => Err(e),
        }
    }

    /// Keeps `e` as an unsettled reading ([`Rung::Unsettled`]), if it is
    /// the first.
    pub fn unsettled(&mut self, e: E) {
        self.unsettled.get_or_insert(e);
    }

    /// `self`'s readings first, then `later`'s: the evidence of two runs
    /// read in that order.
    #[must_use]
    pub fn then(self, later: Self) -> Self {
        Self {
            capped: self.capped.or(later.capped),
            blocked: self.blocked.or(later.blocked),
            in_band: self.in_band.or(later.in_band),
            unsettled: self.unsettled.or(later.unsettled),
        }
    }

    /// Whether nothing was kept: [`Self::ranked`] reads
    /// [`Ranked::Neither`].
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.capped.is_none()
            && self.blocked.is_none()
            && self.in_band.is_none()
            && self.unsettled.is_none()
    }

    /// Whether a limit or a reached cap was kept: [`Self::ranked`] reads
    /// [`Ranked::Blocked`] or [`Ranked::Capped`], the two a tolerance
    /// does not move.
    #[must_use]
    pub const fn met_a_limit_or_cap(&self) -> bool {
        self.capped.is_some() || self.blocked.is_some()
    }

    /// The refusal the ranking names, of whatever kind; `None` where
    /// nothing was kept. For a caller that refuses alike on every kind.
    #[must_use]
    pub fn refusal(self) -> Option<E> {
        match self.ranked() {
            Ranked::Capped(e) | Ranked::Blocked(e) | Ranked::InBand(e) | Ranked::Unsettled(e) => {
                Some(e)
            }
            Ranked::Neither => None,
        }
    }

    /// **The evidence as one rung** of an outer ladder, for a ladder
    /// read inside one reading: the ranked kept reading as what it was
    /// kept as, and a pass where nothing was kept.
    #[must_use]
    pub fn into_rung<A>(self) -> Rung<A, E> {
        match self.ranked() {
            Ranked::Capped(e) => Rung::Capped(e),
            Ranked::Blocked(e) => Rung::Blocked(e),
            Ranked::InBand(e) => Rung::InBand(e),
            Ranked::Unsettled(e) => Rung::Unsettled(e),
            Ranked::Neither => Rung::Passes,
        }
    }

    /// The one ranking (the type's docs).
    #[must_use]
    pub fn ranked(self) -> Ranked<E> {
        match (self.capped, self.blocked, self.in_band, self.unsettled) {
            (Some(e), _, _, _) => Ranked::Capped(e),
            (None, Some(e), _, _) => Ranked::Blocked(e),
            (None, None, Some(e), _) => Ranked::InBand(e),
            (None, None, None, Some(e)) => Ranked::Unsettled(e),
            (None, None, None, None) => Ranked::Neither,
        }
    }
}

/// **What an argmin's caller has proved its minimum free of**
/// ([`argmin_decided`]): which undecided pairs among the candidates left
/// in contention cannot change what the caller does with the minimum, so
/// that the first of them in candidate order may stand for it. The
/// levels nest: `Band` covers what `Ties` does.
///
/// Every declaration above [`FreeOf::Nothing`] carries its proof at the
/// call.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FreeOf {
    /// Nothing: any two candidates left in contention refuse.
    Nothing,
    /// Exact ties: candidates decided equally near may stand for each
    /// other.
    Ties,
    /// Ties and in-band readings: candidates no reading parts may stand
    /// for each other.
    Band,
}

/// **A comparison [`argmin_decided`] could not decide**, as the caller's
/// comparison states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Undecided<E> {
    /// In band: a tighter tolerance may decide it. The argmin keeps it,
    /// and [`FreeOf::Band`] covers it.
    InBand(E),
    /// Any other undecided reading (a poisoned margin, an enclosure
    /// straddling the band's edge): the argmin stops on it at once.
    Aborts(E),
}

/// **What a minimum not picked leaves once no reading is carried**
/// ([`Unpicked::carried`]): exact ties, or a cycle.
#[derive(Clone, Debug, PartialEq)]
pub enum Uncarried<C> {
    /// Candidates decided equally near, none in band of another: every
    /// one of them, in candidate order.
    Tied(Vec<C>),
    /// The comparison ranks in a cycle ([`Unpicked::Cyclic`]).
    Cyclic,
}

impl<C, E> Unpicked<C, E> {
    /// **The reading a minimum not picked carries**: the first in-band
    /// reading among the candidates in contention, or the abort, as the
    /// caller's comparison stated it. Neither, the exact ties or the
    /// cycle ([`Uncarried`]). The one spelling of that sub-arm, for a
    /// caller whose tie answers otherwise (a `None`, a verdict of its
    /// own).
    ///
    /// # Errors
    ///
    /// [`Uncarried`] where no reading is carried.
    pub fn carried(self) -> Result<E, Uncarried<C>> {
        match self {
            Self::Contested {
                in_band: Some(e), ..
            }
            | Self::Aborted(e) => Ok(e),
            Self::Contested {
                members,
                in_band: None,
            } => Err(Uncarried::Tied(members)),
            Self::Cyclic => Err(Uncarried::Cyclic),
        }
    }

    /// **The one refusal a caller makes of a minimum not picked**, where
    /// its tie is a refusal of the same kind as its readings': the
    /// reading carried ([`Self::carried`]); an exact tie `tied`, the
    /// caller's own cause; a cycle `cyclic`, the caller's fault. A caller
    /// whose tie answers otherwise reads [`Self::carried`].
    pub fn refusal(self, tied: impl FnOnce() -> E, cyclic: impl FnOnce() -> E) -> E {
        match self.carried() {
            Ok(e) => e,
            Err(Uncarried::Tied(_)) => tied(),
            Err(Uncarried::Cyclic) => cyclic(),
        }
    }
}

impl Undecided<Indeterminate> {
    /// **The one classifier of an undecided reading for
    /// [`argmin_decided`]**: in band ([`in_band`]) is kept, and a later
    /// candidate may close it; any other (a poisoned margin, an enclosure
    /// straddling the band's edge) stops the argmin. Every caller whose
    /// comparison reads a margin classifies through here, so a poison is
    /// never superseded away.
    #[must_use]
    pub fn of(diag: Indeterminate) -> Self {
        if in_band(&diag) {
            Self::InBand(diag)
        } else {
            Self::Aborts(diag)
        }
    }
}

impl<E> Undecided<E> {
    /// The same classification over another payload.
    #[must_use]
    pub fn map<F>(self, f: impl FnOnce(E) -> F) -> Undecided<F> {
        match self {
            Self::InBand(e) => Undecided::InBand(f(e)),
            Self::Aborts(e) => Undecided::Aborts(f(e)),
        }
    }
}

/// **Whether an undecided reading lies inside the band**: a point
/// margin, or an enclosure wholly inside one sliver band
/// ([`Indeterminate::in_band`]). An enclosure straddling the band's edge,
/// or a poisoned margin, is not.
#[must_use]
pub fn in_band(diag: &Indeterminate) -> bool {
    diag.in_band()
}

/// **Why [`argmin_decided`] picked no minimum.**
#[derive(Clone, Debug, PartialEq)]
pub enum Unpicked<C, E> {
    /// Several candidates are left in contention, and what the caller is
    /// free of does not cover them: every one of them, in candidate
    /// order, and the first in-band reading among them, if any. With
    /// none, they are exact ties the caller refuses as its own.
    Contested {
        /// The candidates no candidate is decided nearer than.
        members: Vec<C>,
        /// The first in-band reading between two of them.
        in_band: Option<E>,
    },
    /// A comparison stopped the argmin ([`Undecided::Aborts`]).
    Aborted(E),
    /// Every candidate is decided farther than some other: the
    /// comparison ranks in a cycle, which no distance does. A kernel
    /// fault in the caller's `cmp` (row 4), never a minimum of none.
    ///
    /// **The contract**: a caller whose `cmp` is one scalar's difference,
    /// or a lexicographic order of such, proves at its site that it ranks
    /// in no cycle, and reads this arm as `unreachable!` with that proof.
    /// That is the one way every caller reads it.
    Cyclic,
}

/// **The nearest of `candidates` by decided comparisons.** `cmp(a, b)`
/// is the sign of `a`'s distance less `b`'s: `Negative` where `a` is
/// decided nearer, `Zero` for a decided tie, or an [`Undecided`] reading.
///
/// **The set rule.** A candidate drops out only where some candidate is
/// decided nearer than it, read directly between the two. Every pair is
/// compared, so what is left in contention is the same in every order of
/// the candidates. Each pair left in contention is a tie or undecided.
///
/// **The ending.** One candidate left is the minimum. Several are, where
/// `free_of` covers every pair between them ([`FreeOf`]): then the first
/// in candidate order stands for them. Otherwise they are
/// [`Unpicked::Contested`].
///
/// **How it differs from [`climb`] under [`Answering::First`]**: a
/// ladder wants the first rung that answers, so a kept rung ahead of it
/// may be that answer, and it refuses there. An argmin wants the minimum,
/// so a later candidate can close the question: one decided nearer than
/// both of an undecided pair puts neither of them in contention.
///
/// **What it presupposes**: `cmp` is antisymmetric (`cmp(a, b)` is
/// `cmp(b, a)` negated, and undecided where it is) and ranks in no
/// cycle, as a sign of one distance less another does. Order-freedom
/// rests on the first; a cycle, where every candidate drops out, aborts
/// ([`Unpicked::Cyclic`]).
///
/// **Recording**, in pair order, as a serial read of the same pairs
/// would: a decided reading live; an undecided one superseded where the
/// minimum does not rest on it (a candidate of the pair dropped out, or
/// `free_of` covers it at the ending), and live otherwise. An abort
/// splices every run read so far live.
///
/// # Errors
///
/// [`Unpicked`].
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: each pair's comparison, held until the argmin knows whether it is the answer or an in-band reading kept beside it"
)]
pub fn argmin_decided<C, E>(
    candidates: impl IntoIterator<Item = C>,
    mut cmp: impl FnMut(&C, &C) -> Result<Sign, Undecided<E>>,
    free_of: FreeOf,
) -> Result<Option<C>, Unpicked<C, E>> {
    /// A pair's reading, held with its run until the ending.
    enum Read<E> {
        Decided,
        InBand(E),
    }
    let candidates: Vec<C> = candidates.into_iter().collect();
    let n = candidates.len();
    let mut out = vec![false; n];
    let mut reads: Vec<((usize, usize), Read<E>, Detached)> = Vec::new();
    // Every pair, a retired candidate's included: comparing only against
    // the ones still in contention is not free of order. With `a` and `b`
    // in band of each other and `c` decided farther than `a` but nearer
    // than `b`, the order `a, b, c` retires `b` against `c` and leaves `a`;
    // the order `c, a, b` retires `c` against `a` and then meets `b` only
    // against `a`, in band, leaving both.
    for i in 0..n {
        for j in i + 1..n {
            let (got, log) = detached(|| cmp(&candidates[i], &candidates[j]));
            match got {
                Ok(sign) => {
                    match sign {
                        Sign::Negative => out[j] = true,
                        Sign::Positive => out[i] = true,
                        Sign::Zero => {}
                    }
                    reads.push(((i, j), Read::Decided, log));
                }
                Err(Undecided::InBand(e)) => reads.push(((i, j), Read::InBand(e), log)),
                Err(Undecided::Aborts(e)) => {
                    for (_, _, run) in reads {
                        splice(run);
                    }
                    splice(log);
                    return Err(Unpicked::Aborted(e));
                }
            }
        }
    }
    let live = |(i, j): (usize, usize)| !out[i] && !out[j];
    let tied = reads
        .iter()
        .filter(|&&(pair, ..)| live(pair))
        .all(|(_, read, _)| matches!(read, Read::Decided));
    let covered = match free_of {
        FreeOf::Nothing => false,
        FreeOf::Ties => tied,
        FreeOf::Band => true,
    };
    let mut in_band = None;
    for (pair, read, run) in reads {
        match read {
            Read::Decided => splice(run),
            Read::InBand(e) if live(pair) && !covered => {
                splice(run);
                in_band.get_or_insert(e);
            }
            Read::InBand(_) => splice_superseded(run),
        }
    }
    let mut members: Vec<C> = candidates
        .into_iter()
        .zip(out)
        .filter_map(|(c, out)| (!out).then_some(c))
        .collect();
    if n > 0 && members.is_empty() {
        return Err(Unpicked::Cyclic);
    }
    if members.len() <= 1 || covered {
        return Ok((!members.is_empty()).then(|| members.swap_remove(0)));
    }
    Err(Unpicked::Contested { members, in_band })
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use crate::decision::Predicate;
    use crate::k_stats::Bracket;
    use crate::predicate::{Band, Indeterminate};
    use crate::{Margin, MarginDiag, Sign};

    use super::{Answering, Climb, Evidence, IdentityLadder, Ranked, Rung, climb, read_identity};

    crate::decisions! {
        /// What this file's rows decide.
        enum LadderAsked {
            A,
            Apart,
            ArgminRow,
            B,
            C,
            D,
            T,
            Within,
            LazyA,
            LazyB,
            LazyC,
            Question,
        }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).expect("a valid band")
    }

    /// Runs `f` under a bracket: its outcome, and the names its run
    /// recorded as verdicts and as escalations.
    fn recorded<R>(f: impl FnOnce() -> R) -> (R, Vec<Predicate>, Vec<Predicate>) {
        let bracket = Bracket::open();
        let got = f();
        let recorded = bracket.finish();
        (
            got,
            recorded.verdicts.iter().map(|v| v.predicate).collect(),
            recorded
                .escalations
                .iter()
                .map(crate::k_stats::Escalation::predicate)
                .collect(),
        )
    }

    /// The identity ladder over `data`, recorded.
    fn read(
        data: &[(LadderAsked, f64)],
    ) -> (
        IdentityLadder<crate::Escalation<LadderAsked>>,
        Vec<Predicate>,
        Vec<Predicate>,
    ) {
        recorded(|| read_identity(data.iter().map(|&(n, m)| (n, Margin::of(m))), band()))
    }

    /// **`Evidence::refusal` names the ranked refusal**, whatever its
    /// kind: a limit ahead of an in-band reading read before it, in band
    /// ahead of unsettled, and none where nothing was kept.
    #[test]
    fn evidence_refusal_is_the_ranked_one_of_any_kind() {
        use super::Refusal;
        let mut e = Evidence::default();
        e.unsettled("unsettled");
        e.keep(Refusal::InBand, "in band");
        e.keep(Refusal::Limit, "limit");
        assert_eq!(
            e.refusal(),
            Some("limit"),
            "a limit outranks what came before it"
        );
        let mut e = Evidence::default();
        e.unsettled("unsettled");
        e.keep(Refusal::InBand, "in band");
        assert_eq!(e.refusal(), Some("in band"), "in band outranks unsettled");
        let mut e = Evidence::default();
        e.unsettled("unsettled");
        assert_eq!(e.refusal(), Some("unsettled"), "unsettled is a refusal");
        assert_eq!(Evidence::<&str>::default().refusal(), None, "nothing kept");
    }

    /// **Each standing is kept as its kind** ([`super::Refusal::rung`]):
    /// a poisoned margin as a limit and a finite one in band; and a
    /// standing that aborts stops the ladder with the answer its caller
    /// names.
    #[test]
    fn each_standing_is_kept_as_its_kind() {
        use super::{Aborts, Refusal, rung_or_abort};
        let cause = |margin| Indeterminate {
            margin,
            band: band(),
            predicate: LadderAsked::T.erased(),
            terminal_sliver: false,
        };
        let standings = [
            (Refusal::Margin(cause(MarginDiag::value(5e-9))), "in band"),
            (Refusal::Margin(cause(MarginDiag::INVALID)), "blocked"),
            (Refusal::InBand, "in band"),
            (Refusal::Limit, "blocked"),
            (Refusal::Unsettled, "unsettled"),
        ];
        for (refusal, kind) in standings {
            let as_rung = match refusal.rung::<(), _>(()) {
                Rung::InBand(_) => "in band",
                Rung::Blocked(_) => "blocked",
                Rung::Unsettled(_) => "unsettled",
                other => panic!("{refusal:?} is kept, not {other:?}"),
            };
            assert_eq!(as_rung, kind, "{refusal:?} as a rung");
            assert_eq!(
                rung_or_abort::<Result<(), &str>, _>(Ok(refusal), kind, Err),
                refusal.rung(kind),
                "{refusal:?} that does not abort is its rung"
            );
        }
        assert_eq!(
            rung_or_abort::<Result<(), &str>, _>(Err(Aborts), "corrupt", Err),
            Rung::Aborts(Err("corrupt")),
            "an abort stops the ladder with its caller's answer"
        );
    }

    /// **A refused reading stands as its own standing says**, whatever
    /// the ladder's abort map: kept by its kind, or stopping the ladder
    /// with the map of the refusal itself, `Err` for a ladder answering
    /// `Result` and the identity for one whose abort is the refusal.
    #[test]
    fn a_refused_reading_stands_by_its_own_standing() {
        use super::{Aborts, Refusal};
        let standing = |e: &&str| match *e {
            "corrupt" => Err(Aborts),
            "limit" => Ok(Refusal::Limit),
            _ => Ok(Refusal::InBand),
        };
        assert_eq!(
            Rung::<Result<(), &str>, &str>::refused("corrupt", standing, Err),
            Rung::Aborts(Err("corrupt")),
            "an abort under Err stops with Err(refusal)"
        );
        assert_eq!(
            Rung::<&str, &str>::refused("corrupt", standing, core::convert::identity),
            Rung::Aborts("corrupt"),
            "an abort under the identity stops with the refusal"
        );
        assert_eq!(
            Rung::<&str, &str>::refused("limit", standing, core::convert::identity),
            Rung::Blocked("limit"),
            "a limit is kept under the identity"
        );
        assert_eq!(
            Rung::<Result<(), &str>, &str>::refused("limit", standing, Err),
            Rung::Blocked("limit"),
            "a limit is kept under Err"
        );
        assert_eq!(
            Rung::<Result<(), &str>, &str>::refused("near", standing, Err),
            Rung::InBand("near"),
            "an in-band refusal is kept in band"
        );
    }

    /// **A kept limit does not stop a ladder no reading answers**: a
    /// later reading that refuses the whole query is its outcome; with
    /// none, the limit is, ranked ahead of an in-band reading kept before
    /// it.
    #[test]
    fn a_later_abort_outranks_a_kept_limit() {
        use super::climb_evidence;
        let rungs = |later: Rung<&'static str, &'static str>| {
            [Rung::InBand("near"), Rung::Blocked("limit"), later]
        };
        assert_eq!(
            climb_evidence(Answering::First, rungs(Rung::Aborts("corrupt")), |r| r).ok(),
            Some((2, "corrupt")),
            "the later abort is the outcome"
        );
        let kept = climb_evidence(Answering::First, rungs(Rung::Passes), |r| r)
            .expect_err("no reading answers or aborts");
        assert!(!kept.is_empty(), "the kept readings are evidence");
        assert_eq!(
            kept.refusal(),
            Some("limit"),
            "the limit ranks ahead of in band"
        );
    }

    /// **Evidence as one rung** keeps its ranked reading as what it was
    /// kept as, and passes where nothing was kept; only empty evidence
    /// is empty.
    #[test]
    fn evidence_is_one_rung_of_its_ranked_kind() {
        let mut e = Evidence::default();
        assert!(e.is_empty(), "nothing kept");
        assert_eq!(Evidence::<&str>::default().into_rung::<()>(), Rung::Passes);
        e.unsettled("unsettled");
        assert!(!e.is_empty(), "an unsettled reading kept");
        e.in_band("in band");
        let mut in_band = Evidence::default();
        in_band.unsettled("unsettled");
        in_band.in_band("in band");
        assert_eq!(in_band.into_rung::<()>(), Rung::InBand("in band"));
        e.blocked("limit");
        let mut capped = Evidence::default();
        capped.blocked("limit");
        capped.capped("capped");
        assert_eq!(
            capped.into_rung::<()>(),
            Rung::Capped("capped"),
            "a cap stays a cap through a nested ladder"
        );
        assert_eq!(e.into_rung::<()>(), Rung::Blocked("limit"));
        let mut unsettled = Evidence::default();
        unsettled.unsettled("unsettled");
        assert_eq!(unsettled.into_rung::<()>(), Rung::Unsettled("unsettled"));
    }

    /// **Over a box an agreeing ladder answers past a rung that every member
    /// leaves undecided, and past no other, and at a point past any**
    /// ([`super::climb_agreeing`]): beside one reading on the line, a second in
    /// band throughout, one in band at some members and past it at others, one
    /// kept on no margin, and one that is no number.
    #[test]
    fn an_agreeing_ladder_answers_past_a_rung_in_band_throughout() {
        use super::climb_agreeing;
        use crate::{Decide, Interval};
        type Read = Result<Climb<crate::Sign, crate::Escalation<LadderAsked>>, ()>;
        fn read<T: Decide>(second: T) -> (Read, usize) {
            let (got, _, left) = recorded(|| {
                climb_agreeing::<T, _, _, _>(
                    [(LadderAsked::A, T::zero()), (LadderAsked::B, second)],
                    |(name, at)| Rung::asked(name, crate::Margin::of(at), band(), |d| Some(d.sign)),
                    |a, b| a == b,
                )
                .map_err(|_| ())
            });
            (got, left.len())
        }
        let boxed = |lo, hi| read(Interval::from_bounds(lo, hi));
        let answered = |read: &(Read, usize)| matches!(read.0, Ok(Climb::Answered { .. }));
        for past in [read(5e-9), boxed(4e-9, 6e-9)] {
            assert!(answered(&past) && past.1 == 0, "{past:?}");
        }
        let split = boxed(5e-9, 2e-8);
        assert!(matches!(split, (Ok(Climb::Undecided(_)), 1)), "{split:?}");
        assert!(read(2e-8).0.is_err(), "a member of it disagrees");
        // Kept on no margin: passed at a point, open over a box.
        fn limit<T: Decide>() -> Climb<u8, &'static str> {
            let rungs = [Rung::Blocked("limit"), Rung::Answers(1)];
            climb_agreeing::<T, _, _, _>(rungs, |rung| rung, |a, b| a == b).expect("one answer")
        }
        let (at_a_point, said, _) = recorded(limit::<f64>);
        assert!(matches!(at_a_point, Climb::Answered { answer: 1, .. }) && said.is_empty());
        assert_eq!(limit::<Interval>(), Climb::Undecided("limit"));
        let none = read(f64::NAN);
        assert!(answered(&none) && none.1 == 0, "no number: {none:?}");
    }

    /// **An agreeing ladder reads every rung**: answers that agree give
    /// that answer, with the kept readings beside them superseded on the
    /// record; two that differ disagree; an abort stops it; and with no
    /// answer, the kept readings rank as any ladder's do.
    #[test]
    fn an_agreeing_ladder_reads_every_rung_and_checks_its_answers() {
        use super::{Disagree, climb_agreeing};
        let rung = |r: Rung<&'static str, &'static str>| r;
        assert_eq!(
            climb_agreeing::<f64, _, _, _>(
                [
                    Rung::InBand("kept"),
                    Rung::Answers("in"),
                    Rung::Passes,
                    Rung::Answers("in")
                ],
                rung,
                PartialEq::eq
            ),
            Ok(Climb::Answered {
                at: 1,
                answer: "in"
            }),
            "answers that agree give that answer"
        );
        assert_eq!(
            climb_agreeing::<f64, _, _, _>(
                [
                    Rung::Answers("in"),
                    Rung::InBand("kept"),
                    Rung::Answers("out")
                ],
                rung,
                PartialEq::eq
            ),
            Err(Disagree {
                first: "in",
                other: "out"
            }),
            "two answers that differ disagree"
        );
        assert_eq!(
            climb_agreeing::<f64, _, _, _>(
                [
                    Rung::Answers("in"),
                    Rung::Aborts("corrupt"),
                    Rung::Answers("out")
                ],
                rung,
                PartialEq::eq
            ),
            Ok(Climb::Answered {
                at: 1,
                answer: "corrupt"
            }),
            "an abort stops the reading"
        );
        assert_eq!(
            climb_agreeing::<f64, _, _, _>(
                [
                    Rung::InBand("in band"),
                    Rung::Blocked("limit"),
                    Rung::Passes
                ],
                rung,
                PartialEq::eq
            ),
            Ok(Climb::Undecided("limit")),
            "with no answer, the kept readings rank"
        );
        let (got, verdicts, escalations) = recorded(|| {
            climb_agreeing::<f64, _, _, _>(
                [
                    (LadderAsked::A, 5e-9),
                    (LadderAsked::B, 0.0),
                    (LadderAsked::C, 0.0),
                ],
                |(name, m): (LadderAsked, f64)| {
                    Rung::<bool, crate::predicate::Indeterminate>::decide(
                        name,
                        Margin::of(m),
                        band(),
                        |d| (d.sign == Sign::Zero).then_some(true),
                    )
                },
                PartialEq::eq,
            )
        });
        assert!(
            matches!(got, Ok(Climb::Answered { answer: true, .. })),
            "{got:?}"
        );
        assert!(
            escalations.is_empty()
                && verdicts.contains(&LadderAsked::B.erased())
                && verdicts.contains(&LadderAsked::C.erased()),
            "the kept reading is superseded, every answer's verdict stands: \
             {verdicts:?} {escalations:?}"
        );
    }

    /// **An iterator's own reading is held with its rung**
    /// ([`super::next_rung`]): a climb over a lazily mapped iterator, whose
    /// first item records an escalation as it is produced and whose second
    /// answers, supersedes the first's escalation as a climb whose reader
    /// records it does. Pulling the item outside the rung's `detached`
    /// spliced the iterator's run live.
    #[test]
    fn a_lazily_read_rung_is_superseded_like_one_its_reader_reads() {
        let decide_now = |(name, m): (LadderAsked, f64)| {
            Rung::<bool, crate::predicate::Indeterminate>::decide(
                name,
                Margin::of(m),
                band(),
                |d| (d.sign != Sign::Zero).then_some(true),
            )
        };
        let (got, verdicts, escalations) = recorded(|| {
            climb(
                Answering::Any,
                [(LadderAsked::LazyA, 5e-9), (LadderAsked::LazyB, 1.0)]
                    .into_iter()
                    .map(decide_now),
                |rung| rung,
            )
        });
        assert!(
            matches!(
                got,
                Climb::Answered {
                    at: 1,
                    answer: true
                }
            ),
            "{got:?}"
        );
        assert!(
            escalations.is_empty() && verdicts.contains(&LadderAsked::LazyB.erased()),
            "the lazily read kept rung is superseded: {verdicts:?} {escalations:?}"
        );
        let (_, _, escalations) = recorded(|| {
            climb(
                Answering::Any,
                [(LadderAsked::LazyA, 5e-9), (LadderAsked::LazyC, 5e-9)]
                    .into_iter()
                    .map(decide_now),
                |rung| rung,
            )
        });
        assert_eq!(
            escalations,
            [LadderAsked::LazyA.erased(), LadderAsked::LazyC.erased()],
            "undecided: both stand, in order"
        );
    }

    /// **A ladder asked as one question records its answer and no rung**
    /// ([`super::climb_any`], [`super::climb_every`]): a box that keeps the
    /// first item and answers on the second leaves the record of its
    /// member, which answers on the first. Refused, the one escalation is
    /// the question's, and it is final only where every item kept is: a
    /// split may decide either.
    #[test]
    fn a_ladder_asked_as_one_question_records_its_answer_and_no_rung() {
        use super::{Refusal, climb_any, climb_every};
        use crate::Interval;
        let over = Interval::from_bounds;
        let run = |every: bool, items: [Interval; 2]| {
            let bracket = Bracket::open();
            let holds = |m: Interval| {
                crate::k_stats::decide(LadderAsked::A, Margin::of(m), band())
                    .map(|s| s == Sign::Positive)
                    .map_err(crate::Escalation::erased)
            };
            let standing = |e: &Indeterminate| Ok(Refusal::Margin(*e));
            let got = if every {
                climb_every(LadderAsked::Question, items, holds, standing)
            } else {
                climb_any(LadderAsked::Question, items, holds, standing)
            };
            let log = bracket.finish();
            let said: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            let left: Vec<_> = log
                .escalations
                .iter()
                .map(|e| (e.predicate(), e.source.terminal_sliver))
                .collect();
            (got.ok(), said, left)
        };
        let (yes, no) = (over(1.0, 2.0), over(-2.0, -1.0));
        let (straddles_up, straddles_down) = (over(0.0, 1.0), over(-1.0, 0.0));
        let question = LadderAsked::Question.erased();
        for (every, member, boxed, sign) in [
            (false, [yes, yes], [straddles_up, yes], Sign::Positive),
            (true, [no, no], [straddles_down, no], Sign::Negative),
        ] {
            let answer = Some(sign == Sign::Positive);
            let want = (answer, vec![(question, sign)], vec![]);
            assert_eq!(run(every, member), want, "every {every}: the member");
            assert_eq!(run(every, boxed), want, "every {every}: the box");
        }
        // No item answers: the other outcome, recorded alike.
        assert_eq!(
            run(false, [no, no]),
            (Some(false), vec![(question, Sign::Negative)], vec![])
        );
        assert_eq!(
            run(true, [yes, yes]),
            (Some(true), vec![(question, Sign::Positive)], vec![])
        );
        let sliver = over(2e-9, 5e-9);
        for (items, last) in [
            ([sliver, sliver], true),
            ([sliver, straddles_up], false),
            ([straddles_up, sliver], false),
        ] {
            assert_eq!(
                run(false, items),
                (None, vec![], vec![(question, last)]),
                "{items:?}"
            );
        }
    }

    /// **Where which rung answers chooses the answer, one ahead of it goes only
    /// where every reading it left open is in band throughout the box**
    /// ([`Answering::FirstOver`]), whichever of them its refusal names, and
    /// where nothing beside them is open on no margin. A rung that passed over
    /// such a reading goes alike. At a point every one goes, and where none
    /// answers every one stays.
    ///
    /// Red where the rung is judged by its first reading, or by its last, or
    /// where a name left beside the reading is not looked at.
    #[test]
    fn a_rung_goes_past_which_every_member_goes() {
        use crate::Interval;
        use crate::k_stats::{CandidateRead, SearchSite, read_candidate};
        const LOST: SearchSite = SearchSite::new("ladder_row_lost", "a rung lost on no margin");
        let read = |m: Interval| {
            crate::k_stats::decide(LadderAsked::A, Margin::of(m), band())
                .map_err(crate::Escalation::erased)
        };
        // How many readings a rung over `margins`, and one that answers after
        // it, leave open; the first is kept on its first refusal, or passes.
        let left = |margins: &[Interval], lost: bool, passes: bool, answers: bool, how| {
            let bracket = Bracket::open();
            let got = climb(how, [false, true], |last| {
                if last {
                    return if answers {
                        Rung::Answers(1)
                    } else {
                        Rung::Passes
                    };
                }
                let open: Vec<_> = margins.iter().filter_map(|&m| read(m).err()).collect();
                if lost {
                    read_candidate(LOST, [0, 0], || (CandidateRead::Unread, ()));
                }
                if passes {
                    Rung::Passes
                } else {
                    Rung::InBand(open[0])
                }
            });
            let answered = matches!(got, Climb::Answered { answer: 1, .. });
            assert_eq!(answered, answers);
            bracket.finish().escalations.len()
        };
        let throughout = Interval::from_bounds(2e-9, 5e-9);
        let straddles = Interval::from_bounds(5e-9, 1.0);
        let over = Answering::first_over::<Interval>();
        let point = Answering::first_over::<f64>();
        for passes in [false, true] {
            for (margins, lost, stays) in [
                (vec![throughout], false, 0),
                (vec![throughout, throughout], false, 0),
                (vec![throughout, straddles], false, 2),
                (vec![straddles, throughout], false, 2),
                (vec![throughout], true, 1),
            ] {
                let left = |answers, how| left(&margins, lost, passes, answers, how);
                let what = format!("{margins:?}, lost {lost}, passes {passes}");
                assert_eq!(left(true, over), stays, "{what}");
                assert_eq!(left(true, point), 0, "at a point: {what}");
                assert_eq!(left(true, Answering::First), margins.len(), "{what}");
                assert_eq!(left(false, over), margins.len(), "none answers: {what}");
            }
        }
    }

    /// Asks `items` as one question under `Question`, each a margin or a
    /// refusal of the given standing with no margin, and hands back the
    /// answer with whether each escalation left is final.
    fn asked_over(items: &[Result<crate::Interval, super::Refusal>]) -> (Option<bool>, Vec<bool>) {
        let bracket = Bracket::open();
        let got = super::climb_any(
            LadderAsked::Question,
            items.iter().copied(),
            |item| {
                let margin = item?;
                crate::k_stats::decide(LadderAsked::A, Margin::of(margin), band())
                    .map(|s| s == Sign::Positive)
                    .map_err(|e| super::Refusal::Margin(e.erased()))
            },
            |standing| Ok(*standing),
        );
        let log = bracket.finish();
        let left = log.escalations.iter().map(|e| e.source.terminal_sliver);
        (got.ok(), left.collect())
    }

    /// **A question is final only where every reading it left undecided
    /// is**, one with no margin among them: an item that did not settle
    /// (its standing `Unsettled`) beside one final in the band leaves the
    /// question to a split, which may settle it. A limit does not.
    #[test]
    fn an_item_that_did_not_settle_keeps_the_question_from_being_final() {
        let sliver = Ok(crate::Interval::from_bounds(2e-9, 5e-9));
        assert_eq!(
            asked_over(&[sliver, Err(super::Refusal::Limit)]),
            (None, vec![true])
        );
        for items in [
            [sliver, Err(super::Refusal::Unsettled)],
            [Err(super::Refusal::Unsettled), sliver],
        ] {
            assert_eq!(asked_over(&items), (None, vec![false]), "{items:?}");
        }
    }

    /// **A poisoned margin beside a final one leaves the question to a
    /// split**, though the ladder ranks it a limit ([`super::Kept::of`]).
    #[test]
    fn a_poisoned_margin_beside_a_final_one_is_not_final() {
        let sliver = crate::Interval::from_bounds(2e-9, 5e-9);
        let zero = crate::Interval::from_bounds(0.0, 0.0);
        assert_eq!(
            asked_over(&[Ok(sliver), Ok(zero / zero)]),
            (None, vec![false])
        );
        assert_eq!(asked_over(&[Ok(sliver)]), (None, vec![true]));
    }

    /// **A record says which of two questions had no answer**: the first
    /// refused on no margin and the second answered is not the record of the
    /// first answered and the second refused, though both ask under one
    /// name.
    #[test]
    fn a_record_says_which_of_two_questions_had_no_answer() {
        let yes = [Ok(crate::Interval::from_bounds(1.0, 2.0))];
        let limit = [Err(super::Refusal::Limit)];
        let run = |first: &[_], second: &[_]| recorded(|| (asked_out(first), asked_out(second)));
        let (question, none) = (
            LadderAsked::Question.erased(),
            crate::k_stats::DoorRead::Unanswered.erased(),
        );
        assert_eq!(
            run(&limit, &yes),
            ((None, Some(true)), vec![none, question], vec![])
        );
        assert_eq!(
            run(&yes, &limit),
            ((Some(true), None), vec![question, none], vec![])
        );
    }

    fn asked_out(items: &[Result<crate::Interval, super::Refusal>]) -> Option<bool> {
        super::climb_any(
            LadderAsked::Question,
            items.iter().copied(),
            |item| {
                let margin = item?;
                crate::k_stats::decide(LadderAsked::A, Margin::of(margin), band())
                    .map(|s| s == Sign::Positive)
                    .map_err(|e| super::Refusal::Margin(e.erased()))
            },
            |standing| Ok(*standing),
        )
        .ok()
    }

    /// **A differing ladder answers on two decided answers that differ**,
    /// past a rung kept ahead of them; the agreement stands only where
    /// every rung decided; otherwise the kept readings rank. `On` differs
    /// from nothing, so the pair is read against every earlier answer.
    #[test]
    fn a_differing_ladder_answers_on_two_decided_answers_that_differ() {
        use super::{Differing, Disagree, climb_differing};
        let rung = |r: Rung<&'static str, &'static str>| r;
        let differ = |a: &&str, b: &&str| *a != "on" && *b != "on" && a != b;
        assert_eq!(
            climb_differing(
                [
                    Rung::InBand("kept"),
                    Rung::Answers("in"),
                    Rung::Answers("on"),
                    Rung::Answers("out"),
                    Rung::Aborts("never read")
                ],
                rung,
                differ
            ),
            Differing::Differ(Disagree {
                first: "in",
                other: "out"
            }),
            "two decided answers that differ answer past a kept rung, \
             and nothing after them is read"
        );
        assert_eq!(
            climb_differing(
                [
                    Rung::Answers("in"),
                    Rung::Passes,
                    Rung::Answers("on"),
                    Rung::Answers("in")
                ],
                rung,
                differ
            ),
            Differing::Agreed(vec!["in", "on", "in"]),
            "every rung decided and none differ: the agreement, each answer"
        );
        assert_eq!(
            climb_differing(
                [
                    Rung::Answers("in"),
                    Rung::InBand("in band"),
                    Rung::Blocked("limit"),
                    Rung::Answers("in")
                ],
                rung,
                differ
            ),
            Differing::Undecided("limit"),
            "an agreement with a rung kept does not answer: the kept rank"
        );
        assert_eq!(
            climb_differing(
                [
                    Rung::InBand("kept"),
                    Rung::Aborts("corrupt"),
                    Rung::Answers("out")
                ],
                rung,
                differ
            ),
            Differing::Aborted("corrupt"),
            "an abort stops the reading"
        );
        assert_eq!(
            climb_differing(Vec::<Rung<&str, &str>>::new(), rung, differ),
            Differing::Agreed(vec![]),
            "no rungs: the empty agreement"
        );
        let (got, verdicts, escalations) = recorded(|| {
            climb_differing(
                [
                    (LadderAsked::A, 5e-9),
                    (LadderAsked::B, 1.0),
                    (LadderAsked::C, -1.0),
                ],
                |(name, m): (LadderAsked, f64)| {
                    Rung::<Sign, crate::predicate::Indeterminate>::decide(
                        name,
                        Margin::of(m),
                        band(),
                        |d| Some(d.sign),
                    )
                },
                |a: &Sign, b: &Sign| a != b,
            )
        });
        assert!(matches!(got, Differing::Differ(_)), "{got:?}");
        assert!(
            escalations.is_empty()
                && verdicts.contains(&LadderAsked::B.erased())
                && verdicts.contains(&LadderAsked::C.erased()),
            "the kept reading is superseded, both answers' verdicts stand: \
             {verdicts:?} {escalations:?}"
        );
        let (got, _, escalations) = recorded(|| {
            climb_differing(
                [(LadderAsked::A, 5e-9), (LadderAsked::B, 1.0)],
                |(name, m): (LadderAsked, f64)| {
                    Rung::<Sign, crate::predicate::Indeterminate>::decide(
                        name,
                        Margin::of(m),
                        band(),
                        |d| Some(d.sign),
                    )
                },
                |a: &Sign, b: &Sign| a != b,
            )
        });
        assert!(matches!(got, Differing::Undecided(_)), "{got:?}");
        assert_eq!(
            escalations,
            [LadderAsked::A.erased()],
            "undecided rests on the kept reading"
        );
    }

    /// **A later definite datum answers past an earlier in-band one**,
    /// and the kept reading's escalation leaves the log, since the
    /// answer does not rest on it.
    #[test]
    fn a_later_definite_datum_answers_past_an_in_band_one() {
        let (got, verdicts, escalations) = read(&[
            (LadderAsked::A, 0.0),
            (LadderAsked::B, 5e-9),
            (LadderAsked::C, 0.0),
            (LadderAsked::D, 1.0),
        ]);
        let IdentityLadder::Apart { at: 3, decided } = got else {
            panic!("the last datum answers: {got:?}")
        };
        assert_eq!(decided.sign, Sign::Positive);
        assert_eq!(
            decided.margin,
            crate::MarginDiag::value(1.0),
            "the answer keeps the margin it was decided on"
        );
        assert_eq!(
            verdicts,
            [
                LadderAsked::A.erased(),
                LadderAsked::C.erased(),
                LadderAsked::D.erased()
            ],
            "every decided reading, in data order"
        );
        assert!(
            escalations.is_empty(),
            "the superseded escalation: {escalations:?}"
        );
    }

    /// **An in-band datum no later datum decides refuses on it**, its
    /// escalation recorded: no definite datum answers, so the in-band
    /// one is what the outcome rests on.
    #[test]
    fn an_in_band_datum_refuses_where_no_later_one_decides() {
        let (got, verdicts, escalations) = read(&[
            (LadderAsked::A, 0.0),
            (LadderAsked::B, 5e-9),
            (LadderAsked::C, 0.0),
        ]);
        let IdentityLadder::Undecided(cause) = got else {
            panic!("undecided: {got:?}")
        };
        assert_eq!(cause.decision(), LadderAsked::B);
        assert_eq!(verdicts, [LadderAsked::A.erased(), LadderAsked::C.erased()]);
        assert_eq!(escalations, [LadderAsked::B.erased()]);
    }

    /// **The first definite datum answers, and nothing after it is
    /// read**; all Zero is the identity, its margins joined.
    #[test]
    fn the_first_definite_datum_answers_and_all_zero_holds() {
        let (got, verdicts, _) = read(&[
            (LadderAsked::A, -1.0),
            (LadderAsked::B, 5e-9),
            (LadderAsked::C, 1.0),
        ]);
        let IdentityLadder::Apart { at: 0, decided } = got else {
            panic!("the first datum answers: {got:?}")
        };
        assert_eq!(decided.sign, Sign::Negative);
        assert_eq!(decided.margin, crate::MarginDiag::value(-1.0));
        assert_eq!(
            verdicts,
            [LadderAsked::A.erased()],
            "nothing past the answer is read"
        );
        let (got, _, _) = read(&[(LadderAsked::A, 0.0), (LadderAsked::B, 5e-10)]);
        assert!(matches!(got, IdentityLadder::Zero(Some(_))), "{got:?}");
        let (got, _, _) = read(&[]);
        assert_eq!(got, IdentityLadder::Zero(None));
    }

    /// **An unreadable datum is the refusal's cause ahead of an in-band
    /// one**, whichever was read first: a poisoned margin is a limit no
    /// tolerance moves. An infinite datum is unreadable too, not apart.
    #[test]
    fn an_unreadable_datum_refuses_ahead_of_an_in_band_one() {
        for poison in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let (got, _, _) = read(&[
                (LadderAsked::A, 5e-9),
                (LadderAsked::B, poison),
                (LadderAsked::C, 0.0),
            ]);
            let IdentityLadder::Undecided(cause) = got else {
                panic!("{poison}: undecided: {got:?}")
            };
            assert_eq!(cause.decision(), LadderAsked::B, "{poison}");
            assert!(cause.source().margin.is_invalid(), "{poison}: {cause:?}");
        }
    }

    /// A search for the first candidate within, under `answering`,
    /// recorded.
    fn search(
        answering: Answering,
        margins: &[f64],
    ) -> (Climb<f64, Indeterminate>, Vec<Predicate>, Vec<Predicate>) {
        recorded(|| {
            climb(answering, margins.iter().copied(), |m| {
                Rung::decide(LadderAsked::Within, Margin::of(m), band(), |d| {
                    (d.sign == Sign::Zero).then_some(m)
                })
            })
        })
    }

    /// **A search's answer rests on the kept candidates ahead of it**: a
    /// later candidate within answers past an earlier in-band one, whose
    /// escalation stays live, since that candidate may truly be within
    /// and would have been the answer. Where every answer is alike the
    /// same escalation is superseded. Where none answers, an unreadable
    /// candidate refuses ahead of an earlier in-band one, and every
    /// candidate decided apart passes.
    #[test]
    fn a_search_keeps_the_escalations_ahead_of_its_answer_live() {
        let (got, verdicts, escalations) = search(Answering::First, &[1.0, 5e-9, 0.0]);
        assert_eq!(got, Climb::Answered { at: 2, answer: 0.0 });
        assert_eq!(
            verdicts,
            [LadderAsked::Within.erased(), LadderAsked::Within.erased()]
        );
        assert_eq!(
            escalations,
            [LadderAsked::Within.erased()],
            "the answer rests on it"
        );
        let (_, _, escalations) = search(Answering::Any, &[1.0, 5e-9, 0.0]);
        assert!(escalations.is_empty(), "alike answers supersede it");
        let (got, _, escalations) = search(Answering::First, &[5e-9, 1.0, f64::NAN]);
        let Climb::Undecided(cause) = got else {
            panic!("undecided: {got:?}")
        };
        assert!(cause.margin.is_invalid(), "the unreadable one: {cause:?}");
        assert_eq!(escalations.len(), 2, "both kept runs recorded");
        assert_eq!(search(Answering::First, &[1.0, -1.0]).0, Climb::Passed);
    }

    /// **An abort keeps every kept reading ahead of it live, under either
    /// declaration**, and returns its own answer: the refusal rests on
    /// the kept rungs, any of which a tighter tolerance may decide first.
    #[test]
    fn an_abort_keeps_the_readings_ahead_of_it_live() {
        for answering in [Answering::Any, Answering::First] {
            let (got, verdicts, escalations) = recorded(|| {
                climb(answering, [5e-9, 1.0, f64::NAN], |m| {
                    if m.is_nan() {
                        return Rung::Aborts(Err("corrupt"));
                    }
                    Rung::decide(LadderAsked::Within, Margin::of(m), band(), |d| {
                        (d.sign == Sign::Zero).then_some(Ok(m))
                    })
                })
            });
            assert_eq!(
                got,
                Climb::Answered {
                    at: 2,
                    answer: Err("corrupt")
                },
                "{answering:?}: the abort's error"
            );
            assert_eq!(
                verdicts,
                [LadderAsked::Within.erased()],
                "{answering:?}: the decided rung"
            );
            assert_eq!(
                escalations,
                [LadderAsked::Within.erased()],
                "{answering:?}: the kept rung ahead stays live"
            );
        }
    }

    /// **A non-finite margin is a limit at every rung, never an answer**:
    /// a search that answers on a definite sign does not answer on ±∞.
    #[test]
    fn a_non_finite_margin_never_answers() {
        for poison in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let got = climb(Answering::First, [poison], |m| {
                Rung::decide(LadderAsked::Apart, Margin::of(m), band(), |d| {
                    (d.sign != Sign::Zero).then_some(d.sign)
                })
            });
            let Climb::Undecided(cause) = got else {
                panic!("{poison}: {got:?}")
            };
            assert!(cause.margin.is_invalid(), "{poison}: {cause:?}");
        }
    }

    /// **The probe sample stream reads the rungs in rung order**, across
    /// the verdict and escalation channels: a kept datum's sample comes
    /// before the `Zero` samples read after it, as a serial read records
    /// them, not after them where its run was held.
    #[cfg(feature = "probe")]
    #[test]
    fn the_sample_stream_interleaves_in_rung_order() {
        use crate::k_stats::{self, Probe};
        k_stats::start_recording();
        let data = [
            (LadderAsked::A, 0.0),
            (LadderAsked::B, 5e-9),
            (LadderAsked::C, 0.0),
            (LadderAsked::D, 0.0),
        ];
        let got = read_identity(data.iter().map(|&(n, m)| (n, Margin::of(Probe(m)))), band());
        let names: Vec<crate::decision::Predicate> = k_stats::take_samples()
            .iter()
            .map(|s| s.predicate)
            .collect();
        assert!(matches!(got, IdentityLadder::Undecided(_)), "{got:?}");
        assert_eq!(
            names,
            [
                LadderAsked::A.erased(),
                LadderAsked::B.erased(),
                LadderAsked::C.erased(),
                LadderAsked::D.erased()
            ],
            "rung order across channels"
        );
    }

    /// [`Evidence`] over two runs read in order: the first run's of each
    /// kind wins, and a limit ranks ahead of an in-band reading whichever
    /// run kept it.
    #[test]
    fn evidence_ranks_a_limit_first_and_keeps_run_order() {
        let rank = |e: Evidence<u8>| match e.ranked() {
            Ranked::Blocked(e) => (1, e),
            Ranked::InBand(e) => (2, e),
            Ranked::Unsettled(e) => (4, e),
            Ranked::Capped(e) => (5, e),
            Ranked::Neither => (3, 0),
        };
        let mut a = Evidence::default();
        a.in_band(1);
        let mut b = Evidence::default();
        b.blocked(2);
        b.in_band(3);
        assert_eq!(rank(a.then(b)), (1, 2));
        let (mut a, mut b) = (Evidence::default(), Evidence::default());
        a.in_band(1);
        b.in_band(3);
        assert_eq!(rank(a.then(b)), (2, 1));
        assert_eq!(rank(Evidence::<u8>::default()), (3, 0));
        // Within one run the first of each kind is kept, never the last.
        let mut e = Evidence::default();
        e.in_band(1);
        e.in_band(2);
        assert_eq!(rank(e), (2, 1), "the first in-band reading");
        let mut e = Evidence::default();
        e.blocked(3);
        e.in_band(1);
        e.blocked(4);
        assert_eq!(rank(e), (1, 3), "the first limit");
    }

    /// **A cap reached ranks first**, ahead of a limit, an in-band
    /// reading and an unsettled one, whatever order they were met in,
    /// through each of the three doors that keep it, and ends on allowing
    /// more work.
    #[test]
    fn a_cap_reached_ranks_first_and_ends_on_more_work() {
        use super::{Ending, Refusal};
        use crate::work::{Cap, Counted};
        let cap = Cap::new(
            &Counted {
                name: "a_cap",
                unit: "steps",
            },
            8,
        );
        let capped = crate::test_support::sample_capped_for_a_refusals_text(cap, 1, 8);
        let standing = Refusal::Capped(capped);

        let mut e = Evidence::default();
        e.keep(Refusal::Unsettled, "unsettled");
        e.keep(Refusal::Limit, "limit");
        e.keep(Refusal::InBand, "in band");
        assert!(e.met_a_limit_or_cap());
        let mut later = Evidence::default();
        later.keep(standing, "capped");
        assert!(later.met_a_limit_or_cap() && !later.is_empty());
        assert_eq!(e.then(later).refusal(), Some("capped"));

        // The ladder's own keeping, ahead of the limit it met first.
        let rungs = [
            Refusal::Limit.rung("limit"),
            standing.rung("capped").map_kept(|e| e),
            Refusal::InBand.rung("in band"),
        ];
        let read = climb::<_, (), _>(Answering::Any, rungs, |r| r);
        assert!(matches!(read, Climb::Undecided("capped")), "{read:?}");

        assert_eq!(standing.recourse(), Ending::MoreWork(capped));
        assert_eq!(standing.recourse().standing(), standing);
        assert_eq!(
            standing.recourse().render(),
            "Recourse: allow more work, with a work factor above 1"
        );
    }

    /// A decided comparison over named candidates, read off `table`'s
    /// unordered pairs (`(a, b, sign of a less b)`), in band where a pair
    /// is missing; `poison` aborts.
    fn table_cmp<'a>(
        table: &'a [(&'a str, &'a str, Sign)],
        poison: Option<(&'a str, &'a str)>,
    ) -> impl FnMut(&&'a str, &&'a str) -> Result<Sign, super::Undecided<String>> + 'a {
        use super::Undecided;
        move |a: &&str, b: &&str| {
            let (a, b) = (*a, *b);
            if poison.is_some_and(|(x, y)| (x, y) == (a, b) || (x, y) == (b, a)) {
                return Err(Undecided::Aborts(format!("poison {a}{b}")));
            }
            for &(x, y, sign) in table {
                if (x, y) == (a, b) {
                    return Ok(sign);
                }
                if (x, y) == (b, a) {
                    return Ok(match sign {
                        Sign::Negative => Sign::Positive,
                        Sign::Positive => Sign::Negative,
                        Sign::Zero => Sign::Zero,
                    });
                }
            }
            Err(Undecided::InBand(format!("{a}{b}")))
        }
    }

    /// **A decided argmin's result is the same in every order of its
    /// candidates**: `a` and `b` read in band of each other, and `c` is
    /// decided farther than `a` and nearer than `b`. Every order leaves
    /// `a` alone, which is the minimum. Red where a candidate is compared
    /// only against the ones still in contention, which in the order
    /// `c, a, b` leaves `a` and `b` contested.
    #[test]
    fn a_decided_argmin_is_free_of_its_candidates_order() {
        use super::{FreeOf, argmin_decided};
        let table = [("c", "a", Sign::Positive), ("c", "b", Sign::Negative)];
        for order in [
            ["a", "b", "c"],
            ["a", "c", "b"],
            ["b", "a", "c"],
            ["b", "c", "a"],
            ["c", "a", "b"],
            ["c", "b", "a"],
        ] {
            assert_eq!(
                argmin_decided(order, table_cmp(&table, None), FreeOf::Nothing),
                Ok(Some("a")),
                "{order:?}"
            );
        }
    }

    /// **A decided argmin records an in-band reading live only where it
    /// refuses on it.** Candidates at `0` and `5e-9` read in band of
    /// each other (the band's zero is `1e-9`, its escalation `1e-8`).
    /// Joined by one at `-1`, decided nearer than both, the minimum is
    /// that one, and the in-band reading is superseded: no live
    /// escalation is recorded. Alone, the two are contested and the
    /// reading is live. Red where the in-band run is spliced live
    /// whatever the outcome, which the subdivision driver would read as
    /// the reason a node did not decide.
    #[test]
    fn a_decided_argmin_records_an_in_band_reading_live_only_where_it_refuses() {
        use super::{FreeOf, Undecided, Unpicked, argmin_decided};
        let cmp = |a: &f64, b: &f64| {
            crate::k_stats::decide_reported(LadderAsked::ArgminRow, Margin::of(*a - *b), band())
                .map(|d| d.sign)
                .map_err(Undecided::InBand)
        };
        let (got, verdicts, escalations) =
            recorded(|| argmin_decided([0.0, 5e-9, -1.0], cmp, FreeOf::Nothing));
        assert_eq!(got, Ok(Some(-1.0)), "the nearer candidate closes the pair");
        assert!(
            escalations.is_empty(),
            "no live escalation: {escalations:?}"
        );
        assert_eq!(
            verdicts.len(),
            2,
            "the two decided readings are live: {verdicts:?}"
        );
        let (got, _, escalations) = recorded(|| argmin_decided([0.0, 5e-9], cmp, FreeOf::Nothing));
        assert!(
            matches!(got, Err(Unpicked::Contested { ref members, in_band: Some(_) }) if members.len() == 2),
            "the pair alone is contested: {got:?}"
        );
        assert_eq!(
            escalations,
            vec![LadderAsked::ArgminRow.erased()],
            "the refusal's reading is live"
        );
    }

    /// **What a decided argmin is free of decides what is left in
    /// contention**: `a` and `b` tied, `c` in band of `a` and decided
    /// farther than `b`. Under `Nothing` the tie is contested with no
    /// in-band reading; under `Ties` it stands, the first in order. Adding
    /// `d`, in band of the tied pair and decided nearer than `c`, leaves a
    /// tie and an in-band pair: `Ties` leaves it contested with the
    /// in-band reading, and `Band` covers it. A poisoned pair stops the
    /// argmin whatever it is free of, and no candidates are no minimum.
    #[test]
    fn a_decided_argmin_ends_by_what_it_is_free_of() {
        use super::{FreeOf, Unpicked, argmin_decided};
        let ties = [("a", "b", Sign::Zero), ("b", "c", Sign::Negative)];
        assert_eq!(
            argmin_decided(["a", "b", "c"], table_cmp(&ties, None), FreeOf::Nothing),
            Err(Unpicked::Contested {
                members: vec!["a", "b"],
                in_band: None,
            }),
            "an exact tie, contested"
        );
        assert_eq!(
            argmin_decided(["a", "b", "c"], table_cmp(&ties, None), FreeOf::Ties),
            Ok(Some("a")),
            "an exact tie, covered"
        );
        let banded = [
            ("a", "b", Sign::Zero),
            ("b", "c", Sign::Negative),
            ("d", "c", Sign::Negative),
        ];
        let four = ["a", "b", "c", "d"];
        assert_eq!(
            argmin_decided(four, table_cmp(&banded, None), FreeOf::Ties),
            Err(Unpicked::Contested {
                members: vec!["a", "b", "d"],
                in_band: Some("ad".to_owned()),
            }),
            "a tie and an in-band pair are past Ties"
        );
        assert_eq!(
            argmin_decided(four, table_cmp(&banded, None), FreeOf::Band),
            Ok(Some("a")),
            "Band covers them"
        );
        assert_eq!(
            argmin_decided(four, table_cmp(&banded, Some(("c", "d"))), FreeOf::Band),
            Err(Unpicked::Aborted("poison cd".to_owned())),
            "a poisoned pair stops the argmin"
        );
        assert_eq!(
            argmin_decided(
                Vec::<&str>::new(),
                table_cmp(&banded, None),
                FreeOf::Nothing
            ),
            Ok(None),
            "no candidate"
        );
        let cycle = [
            ("a", "b", Sign::Negative),
            ("b", "c", Sign::Negative),
            ("c", "a", Sign::Negative),
        ];
        assert_eq!(
            argmin_decided(["a", "b", "c"], table_cmp(&cycle, None), FreeOf::Band),
            Err(Unpicked::Cyclic),
            "a cyclic comparison aborts, not a minimum of none"
        );
    }

    /// **An in-band reading `free_of` covers is superseded**: two
    /// candidates in band of each other under [`super::FreeOf::Band`] pick
    /// the first, and the reading is recorded superseded, since the
    /// minimum does not rest on it. Red where the coverage branch splices
    /// a live pair's run live whatever `free_of` covers (`&& !covered`
    /// dropped), which the subdivision driver would read as the reason a
    /// node did not decide.
    #[test]
    fn an_in_band_reading_band_covers_is_recorded_superseded() {
        use super::{FreeOf, Undecided, argmin_decided};
        let cmp = |a: &f64, b: &f64| {
            crate::k_stats::decide_reported(LadderAsked::ArgminRow, Margin::of(*a - *b), band())
                .map(|d| d.sign)
                .map_err(Undecided::InBand)
        };
        let (got, _, escalations) = recorded(|| argmin_decided([0.0, 5e-9], cmp, FreeOf::Band));
        assert_eq!(got, Ok(Some(0.0)), "Band covers the pair: the first stands");
        assert!(
            escalations.is_empty(),
            "the covered reading is superseded: {escalations:?}"
        );
    }

    /// **An undecided reading reaches the band's edge on the side its end
    /// stands at or past** ([`Indeterminate::edge_reach`]). A point in the
    /// sliver band, an enclosure inside it, and one straddling zero inside
    /// both edges reach neither; an enclosure ending on the edge, one past
    /// it on one side, a box past both, and a poisoned reading reach what
    /// they touch. The straddle of zero is where inside parts from
    /// [`super::in_band`]. Red if the verdict reads the subdivision
    /// question, reads the edge as inside, or reads one side for both.
    #[test]
    fn an_undecided_reading_reaches_the_edge_its_end_stands_at() {
        use crate::{Decide, EdgeReach, Interval};
        let band = band();
        let undecided = |x: Interval| {
            x.sign_within(band)
                .expect_err("undecided")
                .named(crate::test_support::StandIn::Reading.erased())
        };
        let (e, mid) = (band.escalate(), 0.5 * (band.zero() + band.escalate()));
        let reach = |below, above| EdgeReach { below, above };
        let cases = [
            (
                "a point in the sliver band",
                5e-9_f64
                    .sign_within(band)
                    .expect_err("in the sliver band")
                    .named(crate::test_support::StandIn::Reading.erased()),
                reach(false, false),
                true,
            ),
            (
                "an enclosure inside the sliver band",
                undecided(Interval::from_bounds(2e-9, mid)),
                reach(false, false),
                true,
            ),
            (
                "an enclosure straddling zero inside both edges",
                undecided(Interval::from_bounds(-mid, mid)),
                reach(false, false),
                false,
            ),
            (
                "an enclosure ending on the upper edge",
                undecided(Interval::from_bounds(-mid, e)),
                reach(false, true),
                false,
            ),
            (
                "an enclosure past the lower edge alone",
                undecided(Interval::from_bounds(-3.0 * e, 0.5 * e)),
                reach(true, false),
                false,
            ),
            (
                "a box past both edges",
                undecided(Interval::from_bounds(-1e-3, 1e-3)),
                reach(true, true),
                false,
            ),
            (
                "a poisoned reading",
                f64::NAN
                    .sign_within(band)
                    .expect_err("poison")
                    .named(crate::test_support::StandIn::Reading.erased()),
                reach(true, true),
                false,
            ),
        ];
        for (label, diag, edges, subdivision) in cases {
            assert_eq!(diag.edge_reach(), edges, "{label}: the edges reached");
            assert_eq!(
                super::in_band(&diag),
                subdivision,
                "{label}: in band for subdivision"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod question_rows {
    use super::{Aborts, Answering, Climb, Refusal, Rung, climb, climb_any, climb_every};
    use crate::test_support::StandIn;

    /// What an item reads: whether it holds, or a refusal of a standing.
    type Read = Result<bool, (usize, &'static str)>;

    fn standing(e: &(usize, &'static str)) -> Result<Refusal, Aborts> {
        match e.1 {
            "in band" => Ok(Refusal::InBand),
            "limit" => Ok(Refusal::Limit),
            "unsettled" => Ok(Refusal::Unsettled),
            _ => Err(Aborts),
        }
    }

    /// **Over every run of up to five items, the two ladders give the
    /// outcome and the refusal of the climbs they stand for**, and read
    /// as many items: which refusal is told by where it was read.
    #[test]
    fn the_questions_answer_as_the_climbs_they_replaced() {
        let kinds = [
            Ok(true),
            Ok(false),
            Err("in band"),
            Err("limit"),
            Err("unsettled"),
            Err("abort"),
        ];
        for n in 0..=5_u32 {
            for run in 0..6_usize.pow(n) {
                let items: Vec<Read> = (0..n)
                    .map(|k| kinds[run / 6_usize.pow(k) % 6].map_err(|e| (k as usize, e)))
                    .collect();
                for every in [false, true] {
                    let (mut old_read, mut new_read) = (0, 0);
                    let climbed = climb(Answering::Any, items.iter().copied(), |item| {
                        old_read += 1;
                        Rung::holds(item.map(|held| held != every), (), standing)
                    });
                    let old = match climbed {
                        Climb::Answered { answer, .. } => answer.map(|()| !every),
                        Climb::Passed => Ok(every),
                        Climb::Undecided(e) => Err(e),
                    };
                    let reading = |item: Read| {
                        new_read += 1;
                        item
                    };
                    let items = items.iter().copied();
                    let new = if every {
                        climb_every(StandIn::Reading, items, reading, standing)
                    } else {
                        climb_any(StandIn::Reading, items, reading, standing)
                    };
                    assert_eq!(
                        (new, new_read),
                        (old, old_read),
                        "run {run} of {n}, every {every}"
                    );
                }
            }
        }
    }
}

/// **What an agreeing ladder answers past, and what an open one leaves for
/// the driver to split on** ([`climb_agreeing`]).
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod agreeing_rows {
    use super::{Climb, Rung, climb_agreeing};
    use crate::k_stats::{Bracket, CandidateRead, Mark, MarkItem};
    use crate::{Band, Decide, Interval, Margin, Sign};

    /// Whether a search left a candidate unread, on no margin.
    fn unread(marks: &[Mark]) -> bool {
        let unread = |m: &Mark| matches!(m.item, MarkItem::Named(CandidateRead::Unread, _));
        marks.iter().any(unread)
    }

    crate::decisions! {
        /// What these rows decide.
        enum Asked { A, B }
    }

    fn band() -> Band {
        Band::new(1e-9, 1e-8).expect("a valid band")
    }

    /// The ladder's answer, and whether its record is clear: no escalation,
    /// and no candidate left unread.
    fn said(
        rungs: impl FnOnce() -> Result<Climb<Sign, &'static str>, ()>,
    ) -> (Result<Option<Sign>, ()>, bool) {
        let bracket = Bracket::open();
        let got = rungs();
        let log = bracket.finish();
        let clear = log.escalations.is_empty() && !unread(&log.marks);
        let got = got.map(|climb| match climb {
            Climb::Answered { answer, .. } => Some(answer),
            _ => None,
        });
        (got, clear)
    }

    /// **A margin less a bound that shrinks with the box** (`Allowance`'s
    /// own example): in band over the box, so its rung is passed, and decided
    /// against the other rung at a member, whose own bound is less.
    #[test]
    fn a_rung_in_band_under_a_bound_is_not_passed_where_a_member_decides_it() {
        fn read<T: Decide>(at: T, slack: f64) -> (Result<Option<Sign>, ()>, bool) {
            said(|| {
                climb_agreeing::<T, _, _, _>(
                    [Asked::A, Asked::B],
                    |name| {
                        let read = match name {
                            Asked::A => {
                                crate::k_stats::decide(name, Margin::of(T::from_f64(-1.0)), band())
                            }
                            Asked::B => {
                                crate::k_stats::decide(name, Margin::of(at).less(slack), band())
                            }
                        };
                        match read {
                            Ok(sign) => Rung::Answers(sign),
                            Err(_) => Rung::InBand("in band"),
                        }
                    },
                    |a, b| a == b,
                )
                .map_err(|_| ())
            })
        }
        // 13.1 nm less a bound as wide as the box: 4 nm over it, none at a member.
        let member = read(1.31e-8, 0.0);
        assert_eq!(member.0, Err(()), "a member's two rungs differ");
        let over = read(Interval::from_bounds(1.309e-8, 1.311e-8), 4e-9);
        assert!(
            over.0 != Ok(Some(Sign::Negative)) || !over.1,
            "the box answered past the rung its member decides: {over:?}"
        );
    }

    /// **A limit beside a reading in band**: the rung is kept on the limit,
    /// which shows nothing of the members, and the record's one escalation is
    /// in band at each.
    #[test]
    fn a_rung_kept_on_a_limit_beside_a_reading_in_band_is_not_passed() {
        let over = said(|| {
            climb_agreeing::<Interval, _, _, _>(
                [Asked::A, Asked::B],
                |name| match name {
                    Asked::A => Rung::Answers(Sign::Negative),
                    Asked::B => {
                        let at = Interval::from_bounds(4e-9, 6e-9);
                        let _ = crate::k_stats::decide(name, Margin::of(at), band());
                        Rung::Blocked("limit")
                    }
                },
                |a, b| a == b,
            )
            .map_err(|_| ())
        });
        assert!(over.0 != Ok(Some(Sign::Negative)) || !over.1, "{over:?}");
    }

    /// **A sliver beside something open on no margin**: a candidate left unread
    /// or a question that ended on none may be decided at a member, against the
    /// rung that answered. With neither, the rung is in band at every member
    /// and is passed.
    #[test]
    fn a_rung_in_band_beside_something_open_on_no_margin_is_not_passed() {
        const SEARCH: crate::k_stats::SearchSite =
            crate::k_stats::SearchSite::new("a_rungs_search", "the test's search in a rung");
        let over = |beside: fn()| {
            said(|| {
                climb_agreeing::<Interval, _, _, _>(
                    [Asked::A, Asked::B],
                    |name| match name {
                        Asked::A => Rung::Answers(Sign::Negative),
                        Asked::B => {
                            let at = Interval::from_bounds(4e-9, 6e-9);
                            let _ = crate::k_stats::decide(name, Margin::of(at), band());
                            beside();
                            Rung::InBand("in band")
                        }
                    },
                    |a, b| a == b,
                )
                .map_err(|_| ())
            })
            .0
        };
        assert_eq!(over(|| {}), Ok(Some(Sign::Negative)));
        assert_eq!(over(crate::k_stats::unanswered), Ok(None));
        let unread =
            || crate::k_stats::read_candidate(SEARCH, [0, 1], || (CandidateRead::Unread, ()));
        assert_eq!(over(unread), Ok(None));
    }

    /// **No rung answers and one is kept on no margin**: the caller may go on
    /// to another reading (`stands::ladder_agreeing` does), so the record owes
    /// the same word as where another rung answered.
    #[test]
    fn a_ladder_undecided_on_no_margin_alone_says_so() {
        let over = said(|| {
            climb_agreeing::<Interval, _, _, _>(
                [Rung::Passes, Rung::Blocked("limit")],
                |rung| rung,
                |a: &Sign, b| a == b,
            )
            .map_err(|_| ())
        });
        assert_eq!(over.0, Ok(None));
        assert!(!over.1, "nothing on the record says a rung was left open");
    }

    /// **An undecided ladder over a box is split, and not refused**: the
    /// driver refuses a leaf outright where its first escalation is one that no
    /// smaller box decides (`editor_core::drive`, `log_read`), and where its
    /// record differs with no escalation at all (`RefusalReason::Parted`).
    /// A rung in band throughout, one across the band's edge and one decided:
    /// at the narrower box every rung is in band throughout or agrees.
    #[test]
    fn an_open_ladder_leaves_a_record_the_driver_splits() {
        fn left(third: Interval) -> (Option<bool>, bool) {
            let bracket = Bracket::open();
            let at = [
                Interval::from_bounds(4e-9, 6e-9),
                Interval::from_bounds(3e-8, 4e-8),
                third,
            ];
            let got = climb_agreeing::<Interval, _, _, _>(
                at,
                |at| Rung::asked(Asked::A, Margin::of(at), band(), |d| Some(d.sign)),
                |a, b| a == b,
            );
            let log = bracket.finish();
            let first = log.escalations.first().map(|e| e.source.terminal_sliver);
            (
                first,
                matches!(
                    got,
                    Ok(Climb::Answered {
                        answer: Sign::Positive,
                        ..
                    })
                ),
            )
        }
        assert_eq!(left(Interval::from_bounds(1.1e-8, 1.2e-8)), (None, true));
        assert_eq!(left(Interval::from_bounds(8e-9, 9e-9)), (None, true));
        let (first, answered) = left(Interval::from_bounds(8e-9, 1.2e-8));
        assert!(!answered);
        assert_eq!(
            first,
            Some(false),
            "a split decides it: not a terminal sliver"
        );
    }

    /// **A rung left open by two bounds of one number is passed at a point**:
    /// they stand on two sides of the band and bracket no box, so the debug
    /// assertion that catches a point `T` over enclosures lets them be. Red, as
    /// a panic, where the assertion takes any enclosure for a box.
    #[test]
    fn a_rung_open_between_two_bounds_of_a_number_is_passed_at_a_point() {
        fn over<T: Decide>() -> Result<Climb<Sign, &'static str>, ()> {
            climb_agreeing::<T, _, _, _>(
                [Asked::A, Asked::B],
                |name| match name {
                    Asked::A => {
                        let bound = |m: f64| Margin::of(T::from_f64(m)).sign_within(band());
                        let (lower, upper) = (bound(1e-11), bound(4e-7));
                        let (Ok(lower), Ok(upper)) = (lower, upper) else {
                            panic!("each bound is decided")
                        };
                        crate::k_stats::straddle(name, lower, upper, band());
                        Rung::InBand("between the two")
                    }
                    Asked::B => Rung::Answers(Sign::Positive),
                },
                |a, b| a == b,
            )
            .map_err(|_| ())
        }
        let (point, clear) = said(over::<f64>);
        assert_eq!((point, clear), (Ok(Some(Sign::Positive)), true));
        let (boxed, clear) = said(over::<Interval>);
        assert_eq!((boxed, clear), (Ok(None), false), "over a box it is open");
    }

    /// **At a point a decided rung answers past a kept one whose search met a
    /// reading that is no number**, and went past it to what it was kept on; and
    /// past one kept on such a reading. Over a box both stay open. Red where a
    /// poisoned margin among a kept rung's readings keeps the others from
    /// answering, as it kept two crossing rods from building.
    #[test]
    fn a_poisoned_reading_in_a_kept_rung_keeps_no_other_from_answering_at_a_point() {
        fn over<T: Decide>(kept_on: f64) -> Result<Climb<Sign, &'static str>, ()> {
            climb_agreeing::<T, _, _, _>(
                [Asked::A, Asked::B],
                |name| match name {
                    Asked::A => {
                        for met in [f64::NAN, kept_on] {
                            let read =
                                crate::k_stats::decide(name, Margin::of(T::from_f64(met)), band());
                            assert!(read.is_err(), "{met}");
                        }
                        Rung::InBand("kept")
                    }
                    Asked::B => Rung::Answers(Sign::Positive),
                },
                |a, b| a == b,
            )
            .map_err(|_| ())
        }
        let in_band = f64::midpoint(band().zero(), band().escalate());
        for kept_on in [in_band, f64::NAN] {
            let (point, clear) = said(|| over::<f64>(kept_on));
            assert_eq!(
                (point, clear),
                (Ok(Some(Sign::Positive)), true),
                "{kept_on}"
            );
            let (boxed, clear) = said(|| over::<Interval>(kept_on));
            assert_eq!((boxed, clear), (Ok(None), false), "{kept_on}, over a box");
        }
    }

    /// **A ladder told that it reads at a point, over enclosures, is caught**
    /// where a rung is in band throughout its box.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "in band throughout a box")]
    fn a_point_ladder_over_enclosures_is_caught() {
        let at = [
            Interval::from_bounds(4e-9, 6e-9),
            Interval::from_bounds(3e-8, 4e-8),
        ];
        let _ = climb_agreeing::<f64, _, _, _>(
            at,
            |at| Rung::asked(Asked::A, Margin::of(at), band(), |d| Some(d.sign)),
            |a, b| a == b,
        );
    }

    /// The same of a rung kept on no margin: a record with a word more than
    /// the witness's and no escalation is refused as parted, never split, so
    /// the rung is named as a candidate left unread.
    #[test]
    fn a_ladder_open_on_no_margin_leaves_a_record_the_driver_splits() {
        let bracket = Bracket::open();
        let _ = climb_agreeing::<Interval, _, _, _>(
            [Rung::Blocked("limit"), Rung::Answers(1)],
            |rung| rung,
            |a, b| a == b,
        );
        let log = bracket.finish();
        assert!(unread(&log.marks), "nothing for the driver to split on");
    }

    /// The verdicts and marks of `rungs`' ladder at `T`.
    fn record<T: Decide>(
        rungs: impl IntoIterator<Item = Rung<Sign, &'static str>>,
    ) -> (Vec<crate::k_stats::Verdict>, Vec<Mark>) {
        let bracket = Bracket::open();
        let _ = climb_agreeing::<T, _, _, _>(rungs, |rung| rung, |a, b| a == b);
        let log = bracket.finish();
        (log.verdicts, log.marks)
    }

    /// **A box and its witness that stand on one limit leave one record**, so
    /// that a leaf whose every member stands on it still certifies; and the name
    /// says which rung it is, so that two that stand on different rungs part.
    #[test]
    fn a_rung_open_on_no_margin_is_named_by_its_place_at_a_point_too() {
        let second = || [Rung::Passes, Rung::Blocked("limit")];
        let first = [Rung::Blocked("limit"), Rung::Passes];
        let point = record::<f64>(second());
        assert!(unread(&point.1), "{point:?}");
        assert_eq!(point, record::<Interval>(second()));
        assert_ne!(point, record::<Interval>(first));
    }

    /// **A question asked around a ladder that did not settle** beside a rung in
    /// band leaves no reading in the band: a narrower box may settle the other.
    #[test]
    fn a_question_around_a_ladder_that_did_not_settle_is_not_in_band() {
        let bracket = Bracket::open();
        let asked = crate::k_stats::asked(Asked::B, || {
            let at = Interval::from_bounds(4e-9, 6e-9);
            let climbed = climb_agreeing::<Interval, _, _, _>(
                [Some(at), None],
                |rung| match rung {
                    Some(at) => Rung::asked(Asked::A, Margin::of(at), band(), |d| Some(d.sign))
                        .map_kept(|_| "in band"),
                    None => Rung::Unsettled("unsettled"),
                },
                |a, b| a == b,
            );
            match climbed {
                Ok(Climb::Undecided(why)) => Err(why),
                other => Ok(crate::k_stats::Answered::<bool, ()>::bare(other.is_ok())),
            }
        });
        assert!(asked.is_err());
        let left = bracket.finish().escalations;
        let [left] = left.as_slice() else {
            panic!("one question, one escalation: {left:?}")
        };
        assert!(
            !left.source.in_band() && !left.source.terminal_sliver,
            "{left:?}"
        );
    }

    /// **At a point nothing turns on a box**: a reading held between two ends
    /// (`Margin::at_most`, `Margin::upper_bound`) is an enclosure at `f64`
    /// too, and its rung is passed there as any other in band.
    #[test]
    fn a_two_ended_reading_is_passed_at_a_point() {
        let read = said(|| {
            climb_agreeing::<f64, _, _, _>(
                [Asked::A, Asked::B],
                |name| match name {
                    Asked::A => Rung::Answers(Sign::Negative),
                    Asked::B => {
                        let left =
                            crate::k_stats::decide(name, Margin::<f64>::at_most(5e-9), band());
                        assert!(left.is_err());
                        Rung::InBand("between two ends")
                    }
                },
                |a, b| a == b,
            )
            .map_err(|_| ())
        });
        assert_eq!(read, (Ok(Some(Sign::Negative)), true));
    }
}
