//! **When a lane stops** (module docs of [`super`]): the one home
//! every face lane runs its rounds through ([`Run`]), the budget and
//! the floor share it stops on, the vocabulary a caller drives a lane
//! with ([`RoundWindow`], [`Accept`], [`LaneRun`]), the funnel wrapper
//! the lanes decide through, the face-extent gate an accepted round
//! passes, and the convergence meter a caller reads.

use geom_core::interval::Interval;
use geom_core::interval::certification::Certification;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{Band, Decide, Margin, Sign};

use super::area_blocks::FaceArea;
use crate::props::bracket::{hi_or_refuse, lo_or_refuse};
use crate::props::{PropsCheck, PropsError};

geom_core::decisions! {
    /// What a face's quadrature reads of its enclosures.
    pub enum QuadRead {
        /// The face has an area.
        FaceExtent,
    }
}

/// Pieces per trim edge at round 0, doubling per round: the composite
/// rule of the cylinder lane and of the spiric lane.
// work-bound: unspendable — every piece is read, and where the rounds start from turns on how many
pub(in crate::props) const EDGE_INIT_PIECES: usize = 16;

/// **The work one of the kernel's own questions may spend** (`docs/DESIGN.md`
/// `[tolerance.measure]`: the validity gate, a boolean's decisions, a
/// document's assertions each state a fixed constant per question), in
/// weighted cell evaluations: the unit is a tenth of one cell of the
/// rational lane's composite arm, and each lane weighs its own cells by a
/// fixed factor in that unit, so a unit costs about the same in every
/// lane. A question spends it over every face it measures, refining past
/// its reading (every face's round 0), which runs whatever it costs and is
/// not charged to it, so a large body's question gets the refinement a
/// small one's does. A caller of the public doors states
/// its own budget instead, as a multiple of that reading.
///
/// **Where it sits: calibrated, not derived** (PR body). It is a backstop
/// against a question that would not end, not a bound on a body.
// work-bound: cap — the narrowest round is handed back, and a question that it does not settle ends undecided or refused
pub const KERNEL_QUESTION_WORK: usize = 64_000_000;

/// **The floor's share**, `2⁻¹⁰`: a lane is at its floor once the part
/// of a round's width a later round removes is at most this share of
/// the width. A stop there can cost a convergence only for a face whose
/// target lies within that share above its floor, or within what its
/// rest moves by between rounds (below), about `1·ε` against
/// the band's `K·ε` at the reporting target `1024·ε`, so such a face
/// reads in-band, never certified.
///
/// The stop reads that round alone, and it assumes the rest does not
/// shrink much in a later round: the pads move as the pieces do, by
/// 1–2% on a sliver wall, and the arithmetic grows with the cell count.
/// Nothing asserts that: a lane whose rest did shrink would floor a round
/// early, with a sound but wider bracket.
pub const FLOOR_SHARE: f64 = 1.0 / FLOOR_SHARE_INV;
/// `1 /` [`FLOOR_SHARE`], exact: the floor test is `removable · 1024 ≤ width`.
const FLOOR_SHARE_INV: f64 = 1024.0;

/// **Whether flux enclosure `a` is narrower than `b`** — the one rule
/// a face keeps its narrowest round by, within a lane's call
/// ([`Run`]) and across the windows a caller runs it in.
#[must_use]
pub fn narrower(a: Interval, b: Interval) -> bool {
    a.width() < b.width()
}

/// **The rounds one call of a face lane runs, and the work it may
/// spend on them.**
///
/// The rounds of a lane are INDEPENDENT: each recomputes its composite
/// sum from scratch over twice the previous round's pieces, and nothing
/// carries over but the piece count. So a window is exactly a sub-range
/// of the one schedule, its enclosures are the enclosures that round
/// would have produced inside an uninterrupted run, and a face run as
/// `0..=k` then `k+1..=…` runs every round the uninterrupted run runs,
/// once each; each entry re-derives the face's setup, which the
/// uninterrupted run derives once.
///
/// The window's first round, and the entry work a lane charges with it
/// ([`Run::charge_entry`]), runs whatever it costs: its caller admitted
/// it, having read its cost ([`LaneRun::next_cost`], which carries the
/// entry). A later round runs only if the work of the call through it,
/// its entry included, fits `budget`.
#[derive(Clone, Copy, Debug)]
pub struct RoundWindow {
    /// The first round to run. `0` starts the schedule; a higher value
    /// resumes it.
    pub first: usize,
    /// The last round to run. `usize::MAX` runs until the caller accepts
    /// a round or the lane stops ([`LaneStop`]); a lower value also stops
    /// at that round, unless a ring the round leaves undecided can be
    /// decided by a later one ([`Run::ringed`]).
    pub last: usize,
    /// The most the call spends, its first round and its entry work
    /// included, in [`KERNEL_QUESTION_WORK`]'s unit.
    pub budget: usize,
}

impl RoundWindow {
    /// Every round, until the caller accepts one, the lane stops, or the
    /// next round would pass `budget`.
    #[must_use]
    pub const fn schedule(budget: usize) -> Self {
        Self {
            first: 0,
            last: usize::MAX,
            budget,
        }
    }

    /// Exactly one round of the schedule, with no work past it.
    #[must_use]
    pub const fn at(round: usize) -> Self {
        Self {
            first: round,
            last: round,
            budget: 0,
        }
    }

    /// **A face's first reading**: round 0, and past it only the rounds that a
    /// ring undecided there takes to be decided ([`Run::ringed`]).
    ///
    /// Until its rings are decided a face has no enclosure, and no question
    /// about a surface has an answer without one for each of its faces. So no
    /// budget refuses those rounds: they are spent, and allowed past what a
    /// budget is a multiple of ([`LaneRun::first_cost`]), which they are no part
    /// of, since how
    /// many there are depends on how the surface is cut into faces. The
    /// kernel's own constant bounds them, a face at a time.
    #[must_use]
    pub const fn first_enclosure() -> Self {
        Self::at(0).within(KERNEL_QUESTION_WORK)
    }

    /// The same rounds, spending at most `budget` on them.
    #[must_use]
    pub const fn within(self, budget: usize) -> Self {
        Self { budget, ..self }
    }
}

/// **Why a face lane would stop after a round**, read off that round
/// before its caller is asked about it. The lane knows no target: whether
/// a round's enclosure is enough is the caller's question ([`Accept`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneStop {
    /// The next round fits in the call's budget and can narrow.
    Refinable,
    /// Refinement stopped paying: the part of the width a later round
    /// removes (the rule's remainder) is at most [`FLOOR_SHARE`] of the
    /// width, the rest being the part the rule does not remove (the
    /// honesty pads and the arithmetic). That rest is the round's own: it
    /// moves between rounds as the pieces move, by 1–2% on a sliver wall,
    /// so a later round may be a little narrower or wider. A lane with no
    /// rounds is at its floor.
    Floor,
    /// The next round would take the call past its budget
    /// ([`RoundWindow::budget`]).
    Wall,
}

/// **The caller's question, asked of every round a lane runs**: is this
/// enclosure enough? It is handed the round's enclosure and the lane's
/// own stop for it, and answers `true` to take that round. A taken
/// round ends the call unless the lane's extent gate sends it back to
/// refine ([`Run::ask`]), in which case later rounds are asked again.
/// Its refusal ends the call.
pub type Accept<'a> = dyn FnMut(&FaceCutBounds, LaneStop) -> Result<bool, PropsError> + 'a;

/// **Where one call of a face lane ended.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneEnd {
    /// The caller accepted a round, which the lane would have ended on
    /// for this reason of its own (a later round exists only where it
    /// is [`LaneStop::Refinable`]).
    Accepted(LaneStop),
    /// The window's last round, with rounds remaining (whether the next
    /// fits is the caller's budget's question).
    Window,
    /// The lane's floor ([`LaneStop::Floor`]).
    Floor,
    /// The call's budget ([`LaneStop::Wall`]).
    Wall,
}

/// **One call of a face lane**: its enclosure, the round it is taken at,
/// and why the call ended.
///
/// An accepted call answers with the round accepted. Any other answers
/// with the NARROWEST round, by flux width, the call ran: the rounds are
/// independent sound enclosures, so a later one is no truer than an
/// earlier one, and past the floor a later round can be wider.
#[derive(Clone, Debug)]
pub struct LaneRun {
    /// The enclosure.
    pub bounds: FaceCutBounds,
    /// The round `bounds` is taken at.
    pub round: usize,
    /// How many refinement rounds the lane ran to get here, the window's
    /// first round counted from `0`: `0` for a lane with no rounds.
    pub rounds: usize,
    /// Why the call ended.
    pub end: LaneEnd,
    /// The work the call spent: its rounds, and what it spent on
    /// entering the face.
    pub spent: usize,
    /// The work of the window's first round, with what entering the face
    /// costs: of `spent`, all but the rounds past it.
    pub first_cost: usize,
    /// The work of the round after the last one the call ran, with what
    /// entering the face costs: what a caller resuming the face admits.
    pub next_cost: usize,
    /// The part of the last round's flux width a later round removes
    /// (the rule's remainder): what refining the face further buys.
    pub removable: f64,
    /// The part of the last round's area width a later round removes, on a
    /// lane whose rounds read the area with the flux; nothing on one whose
    /// area is read apart ([`HeldFace`]).
    pub area_removable: f64,
    /// What the lane holds of the face across calls, for a lane whose area
    /// is per-face state (the trimmed lane): what a caller resuming the
    /// face, its numbers unmoved, hands back. `None` for every other lane.
    pub held: Option<HeldFace>,
}

/// **What a lane holds of a face across calls**: its area, which a caller
/// refines apart from the rounds ([`FaceArea`]), and the flux along its
/// straight sides, each then reused by every later call on the face,
/// whatever round it enters at.
///
/// **It is of the face's own numbers**, the control points and the images it
/// was read from ([`FaceArea`]). Where they move its caller says so
/// ([`Self::moved`]), and owes [`Self::entry`] when it next reads the face.
#[derive(Clone, Debug)]
pub struct HeldFace {
    /// The area.
    pub area: FaceArea,
    /// An upper bound on the face's boundary length (m) read with it:
    /// the extent gate's lever.
    pub perimeter: f64,
    /// The flux along the trim's straight chords, where every one of them was
    /// read along itself, once for every round: a call that is handed it
    /// back reads none again.
    pub(super) rims: Option<Interval>,
    /// The work that a call handed none of this spends to read it.
    pub entry: usize,
}

impl HeldFace {
    /// What is held of a face whose stored numbers changed under it.
    #[must_use]
    pub fn moved(self) -> Self {
        Self {
            area: self.area.moved(),
            rims: None,
            ..self
        }
    }
}

impl LaneRun {
    /// The same run with its enclosure mapped (the traversal winding a
    /// caller carries into the flux).
    #[must_use]
    pub fn map_bounds(self, f: impl FnOnce(FaceCutBounds) -> FaceCutBounds) -> Self {
        Self {
            bounds: f(self.bounds),
            ..self
        }
    }
}

/// Certified enclosures of one curved-cut face's contributions.
#[derive(Clone, Copy, Debug)]
pub struct FaceCutBounds {
    /// Enclosure of `∮ p·n dA` (n outward; volume = Σ flux/3).
    pub flux: Interval,
    /// Enclosure of the unsigned face area.
    pub area: Interval,
}

/// **The face-extent gate**, asked of the enclosure a lane answers an
/// accepting caller with: the area must be definitely positive, metered
/// as the face's mean width `area/perimeter` — a length (the
/// closed-form lanes' `FaceRead::Extent` lever, quadrature-shaped).
///
/// One decision over the enclosure's two ends, met with `[0, ∞)` since an
/// area is unsigned, at the lane's scalar. Both ends past the band is a
/// face that measures; both in its zero is [`PropsError::DegenerateFace`];
/// anything else escalates over the ends, which a lane whose later rounds
/// narrow the area refines ([`Run::ask`]). An enclosure wholly below zero
/// bounds no area, and is the kernel's own [`PropsError::Defect`].
///
/// The upper end rounds up. The lower rounds to nearest: that is the
/// number a face that measures records.
pub(in crate::props) fn face_extent<T: Decide>(
    area: Interval,
    perimeter: f64,
    band: Band,
) -> Result<(), PropsError> {
    let (lo, hi) = (lo_or_refuse(area), hi_or_refuse(area));
    if hi < 0.0 {
        return Err(PropsError::Defect {
            what: "a face's area enclosure lies wholly below zero, which no unsigned area does",
        });
    }
    // A refused enclosure is read as it is, so its poison reaches the
    // decision rather than a clamp's zero.
    let least = if lo < 0.0 { 0.0 } else { lo };
    // An area with no upper end is wide, and no refused one.
    let most = if hi == f64::INFINITY {
        hi
    } else {
        hi_or_refuse(Interval::point(hi) / Interval::point(perimeter))
    };
    match geom_core::k_stats::decide(
        QuadRead::FaceExtent,
        Margin::<T>::between(least / perimeter, most),
        band,
    )
    .map_err(|cause| PropsError::Escalated {
        cause: cause.erased(),
        check: PropsCheck::Extent,
    })? {
        Sign::Positive => Ok(()),
        Sign::Zero => Err(PropsError::DegenerateFace),
        Sign::Negative => unreachable!("a width between two ends that are never negative"),
    }
}

/// **A lane's area read finer within one round of a call**, for a lane whose
/// area is no part of its rounds ([`FaceArea`]): handed the work the call has
/// left, the area read finer where it is widest and what that spent, or
/// `None` where nothing more is worth its work or fits. A lane that reads its
/// area again over each round's own pieces has none.
pub(in crate::props) type Narrow<'a> =
    dyn FnMut(usize) -> Result<Option<(Interval, usize)>, PropsError> + 'a;

/// **Every round a face lane has run in this process** — test
/// vocabulary for what a measurement pays, since a resolution records
/// no decision a test could count instead. Process-wide: a reading is
/// one test's only where that test has its process to itself, as
/// nextest runs every test ([`rounds_run_by`]).
#[cfg(any(test, feature = "test-support"))]
static ROUNDS_RUN: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Counts `cells` reads toward [`ROUNDS_RUN`]: a knot-span cell read
/// at a round is one round of that cell, so a one-cell face read at a
/// round counts as the whole-face [`Run`] does.
pub(in crate::props) fn count_cell_rounds(cells: usize) {
    #[cfg(any(test, feature = "test-support"))]
    ROUNDS_RUN.fetch_add(cells, core::sync::atomic::Ordering::Relaxed);
    #[cfg(not(any(test, feature = "test-support")))]
    let _ = cells;
}

std::thread_local! {
    /// The work every [`Run`] on this thread has spent, wrapping
    /// ([`work_spent_by`]).
    static WORK_SPENT: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// **`run`'s answer, and the work its face-lane rounds spent on this
/// thread**, in [`KERNEL_QUESTION_WORK`]'s unit, whether it answered or
/// refused: a refusal carries no [`LaneRun::spent`], and a walk charges
/// its question what a refused call ran. A ringed lane can run past its
/// window's first round before it refuses ([`Run::ringed`]).
pub fn work_spent_by<R>(run: impl FnOnce() -> R) -> (R, usize) {
    let before = WORK_SPENT.with(core::cell::Cell::get);
    let answer = run();
    let after = WORK_SPENT.with(core::cell::Cell::get);
    (answer, after.wrapping_sub(before))
}

/// Counts `work` spent on this thread by a read that is no [`Run`]'s.
pub(in crate::props) fn spend_beside(work: usize) {
    WORK_SPENT.with(|spent| spent.set(spent.get().wrapping_add(work)));
}

/// `run`'s answer, and the face-lane rounds it ran ([`ROUNDS_RUN`]).
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn rounds_run_by<R>(run: impl FnOnce() -> R) -> (R, usize) {
    let before = ROUNDS_RUN.load(core::sync::atomic::Ordering::Relaxed);
    let answer = run();
    let after = ROUNDS_RUN.load(core::sync::atomic::Ordering::Relaxed);
    (answer, after - before)
}

/// **One call's rounds, and the stop every lane reads** — one home for
/// the five lanes, which differ in it only by what a round costs and by
/// how they split a round's width.
///
/// Per round a lane hands [`Run::stop`] its enclosure and the part of its
/// flux width a later round removes (the rule's remainder); everything
/// else in the width is the part no round removes. The stop is
/// [`LaneStop::Floor`] once the removable part is at most
/// [`FLOOR_SHARE`] of the width, [`LaneStop::Wall`] when the next round
/// would take the call's rounds past its budget, and
/// [`LaneStop::Refinable`] otherwise. `cost` states a round's work
/// without running the round (a lane whose work depends on how it cuts its
/// cells reads them at round 0 first, once a call), so the call answers what the round after its last
/// one costs ([`LaneRun::next_cost`]), and a caller resuming the face
/// admits that round against its own budget.
pub(in crate::props) struct Run<'c> {
    window: RoundWindow,
    work: Counter,
    cost: &'c dyn Fn(usize) -> usize,
    /// Work spent once per call beside its rounds ([`Run::charge_entry`]).
    entry: usize,
    /// What the call leaves held of the face ([`Run::hold`]) and what the
    /// next call's entry spends beside it.
    held: Option<(HeldFace, usize)>,
    narrowest: Option<(usize, FaceCutBounds)>,
    removable: f64,
    /// What of the round's area width a later one removes, where the lane has
    /// said ([`Run::area_removable`]).
    area_removable: Option<f64>,
    /// The extent escalation of the last round [`Run::ask`] sent back to
    /// refine, until a later round's gate decides.
    sent_back: Option<PropsError>,
}

impl<'c> Run<'c> {
    /// The call over `window`. `cost(round)` is that round's weighted
    /// cell count.
    pub(in crate::props) fn enter(window: RoundWindow, cost: &'c dyn Fn(usize) -> usize) -> Self {
        Self {
            window,
            work: Counter::new(Allowed::fixed(Cap::new(
                &Counted {
                    name: "quadrature_work",
                    unit: "weighted cell evaluations",
                },
                window.budget,
            ))),
            cost,
            entry: 0,
            held: None,
            narrowest: None,
            removable: 0.0,
            area_removable: None,
            sent_back: None,
        }
    }

    /// Whether the call goes on past `round` when its caller does not
    /// accept it: the lane can refine ([`LaneStop::Refinable`]) and the
    /// window holds a later round. [`Run::exit`]'s ladder ends the call
    /// everywhere else.
    fn goes_on(&self, round: usize, stop: LaneStop) -> bool {
        stop == LaneStop::Refinable && round < self.window.last
    }

    /// **What the call leaves held of the face** ([`HeldFace`]), and
    /// `next_entry`, what a caller resuming the face with it spends on
    /// entering: it replaces the call's own entry in [`LaneRun::next_cost`].
    pub(in crate::props) fn hold(&mut self, held: HeldFace, next_entry: usize) {
        self.held = Some((held, next_entry));
    }

    /// **What of the round's area width a later one removes**, from a lane
    /// whose area can stand wide beside a flux at its floor. One that says
    /// nothing reads both off the same terms, so its area narrows as its flux
    /// does.
    pub(in crate::props) fn area_removable(&mut self, removable: f64) {
        self.area_removable = Some(removable);
    }

    /// The round the call starts at.
    pub(in crate::props) fn first(&self) -> usize {
        self.window.first
    }

    /// **Work the call spends once, beside its rounds**: a pass a lane
    /// runs on entering a face, whose size it knows only once the
    /// entering round's cells are built. It is spent with the rounds,
    /// and it rides in [`LaneRun::next_cost`], since a caller resuming
    /// the face enters it again.
    pub(in crate::props) fn charge_entry(&mut self, work: usize) {
        self.entry = self.entry.saturating_add(work);
        self.spend(work);
    }

    fn spend(&mut self, work: usize) {
        self.work.spend(work);
        spend_beside(work);
    }

    /// **The stop `round` ends on**, its work spent and its enclosure
    /// kept if it is the narrowest so far. `removable` is the part of
    /// `bounds.flux`'s width a later round removes.
    pub(in crate::props) fn stop(
        &mut self,
        round: usize,
        bounds: FaceCutBounds,
        removable: f64,
    ) -> LaneStop {
        #[cfg(any(test, feature = "test-support"))]
        ROUNDS_RUN.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        self.spend((self.cost)(round));
        self.removable = removable;
        let width = bounds.flux.width();
        if self
            .narrowest
            .is_none_or(|(_, held)| narrower(bounds.flux, held.flux))
        {
            self.narrowest = Some((round, bounds));
        }
        if at_floor(removable, width) {
            LaneStop::Floor
        } else if self.work.admits((self.cost)(round + 1)) {
            LaneStop::Refinable
        } else {
            LaneStop::Wall
        }
    }

    /// **One round, asked of the caller**: the round's stop
    /// ([`Run::stop`]), the caller's answer to it, and on an accepted
    /// round the lane's `gate` on the enclosure it answers with. The
    /// stop and the answer are what [`Run::exit`] or [`Run::ringed`]
    /// reads next.
    ///
    /// Where the gate's reading is [`refinable`], what is refined is the area.
    /// A lane whose area is no part of its rounds reads it finer
    /// there and then (`narrow`), and the round is asked again; one that reads
    /// it over each round's pieces refines, where the call goes on past this
    /// round ([`Run::goes_on`]). At any other round, or on any other refusal,
    /// the reading stands: an extent still straddling where nothing narrows it
    /// is its escalation.
    ///
    /// **A round sent back is never an ordinary unaccepted end.** Once a
    /// round's gate is sent back, a later round the caller declines at
    /// which the call would end returns that escalation instead, so the
    /// call cannot end on [`Run::exit`]'s narrowest round (possibly the
    /// round sent back) with its extent undecided, for the caller to take
    /// as a Floor, Window or Wall answer. A later round whose gate decides
    /// clears it.
    ///
    /// The extent stops at the window's last round, where
    /// [`Run::ringed`]'s ring reading refines past it: an undecided
    /// extent is a typed end ([`PropsError::Escalated`]) a caller can
    /// read, while [`LaneRun`] has no end for an enclosure whose rings
    /// are undecided.
    pub(in crate::props) fn ask(
        &mut self,
        round: usize,
        mut bounds: FaceCutBounds,
        removable: f64,
        mut narrow: Option<&mut Narrow<'_>>,
        accept: &mut Accept<'_>,
        gate: impl Fn(Interval) -> Result<(), PropsError>,
    ) -> Result<(LaneStop, bool, FaceCutBounds), PropsError> {
        let mut stop = self.stop(round, bounds, removable);
        loop {
            let reading = if accept(&bounds, stop)? {
                Some(gate(bounds.area))
            } else {
                None
            };
            let straddles = matches!(
                &reading,
                Some(Err(PropsError::Escalated { cause, .. })) if refinable(cause)
            );
            if straddles && let Some(narrow) = narrow.as_deref_mut() {
                let left = self.window.budget.saturating_sub(self.work.spent());
                if let Some((area, work)) = narrow(left)? {
                    self.spend(work);
                    bounds.area = area;
                    if let Some((_, held)) = &mut self.narrowest {
                        held.area = area;
                    }
                    if stop == LaneStop::Refinable && !self.work.admits((self.cost)(round + 1)) {
                        stop = LaneStop::Wall;
                    }
                    continue;
                }
            }
            return match reading {
                None => match self.sent_back.take() {
                    Some(escalation) if !self.goes_on(round, stop) => Err(escalation),
                    sent_back => {
                        self.sent_back = sent_back;
                        Ok((stop, false, bounds))
                    }
                },
                Some(Err(escalation))
                    if straddles && narrow.is_none() && self.goes_on(round, stop) =>
                {
                    self.sent_back = Some(escalation);
                    Ok((stop, false, bounds))
                }
                Some(reading) => {
                    self.sent_back = None;
                    reading.map(|()| (stop, true, bounds))
                }
            };
        }
    }

    /// **The round loop's exit ladder**, asked after the caller read
    /// `round`: the accepted round, the narrowest round where the lane
    /// stopped or the window ends, or `None` to refine.
    pub(in crate::props) fn exit(
        &self,
        round: usize,
        stop: LaneStop,
        accepted: bool,
        bounds: FaceCutBounds,
    ) -> Option<LaneRun> {
        let rounds = round + 1;
        let (spent, next_cost, removable) = (
            self.work.spent(),
            (self.cost)(round + 1)
                .saturating_add(self.held.as_ref().map_or(self.entry, |(_, next)| *next)),
            self.removable,
        );
        let held = self.held.as_ref().map(|(held, _)| held.clone());
        let area_removable = if held.is_some() {
            0.0
        } else {
            self.area_removable.unwrap_or_else(|| {
                let (flux, area) = (bounds.flux.width(), bounds.area.width());
                if flux > 0.0 {
                    area * (removable / flux).min(1.0)
                } else {
                    0.0
                }
            })
        };
        let first_cost = (self.cost)(self.window.first).saturating_add(self.entry);
        if accepted {
            return Some(LaneRun {
                bounds,
                round,
                rounds,
                end: LaneEnd::Accepted(stop),
                spent,
                first_cost,
                next_cost,
                removable,
                area_removable,
                held,
            });
        }
        if self.goes_on(round, stop) {
            return None;
        }
        let end = match stop {
            LaneStop::Floor => LaneEnd::Floor,
            _ if round >= self.window.last => LaneEnd::Window,
            // A `Refinable` stop that does not go on is at the window's
            // last round, read by the arm above.
            LaneStop::Wall | LaneStop::Refinable => LaneEnd::Wall,
        };
        let (at, narrowest) = self.narrowest.unwrap_or((round, bounds));
        Some(LaneRun {
            bounds: narrowest,
            round: at,
            rounds,
            end,
            spent,
            first_cost,
            next_cost,
            removable,
            area_removable,
            held,
        })
    }

    /// **The ringed lanes' ladder** (the cylinder's and the spiric's):
    /// `rings` is the lane's decision that every ring winds against its
    /// face, read off this round's per-loop enclosures. A face's rings
    /// are decided at the round the call ends.
    ///
    /// - **Accepted**: rings decided, the round is the answer. A ring
    ///   reading that is [`refinable`] at a round the lane can refine
    ///   past refines instead — the face's flux needs no later round, but
    ///   the ring's own enclosure narrows. At any other round, or on any
    ///   other refusal, the reading stands.
    /// - **Not accepted**: [`Run::exit`]'s ladder. The enclosure it
    ///   returns encloses the face's flux only if its rings are holes,
    ///   so the rings must be decided before it is returned; a reading
    ///   that is [`refinable`] at a round the lane can refine past
    ///   refines on, past the window's last round if need be, since
    ///   [`LaneRun`] has no end for an enclosure whose rings are
    ///   undecided.
    ///
    /// "Can refine past" is [`LaneStop::Refinable`]: the next round fits
    /// the call's budget. A window with no budget past its first round
    /// ([`RoundWindow::at`]) stands on its ring reading there, so a face is
    /// first read over [`RoundWindow::first_enclosure`].
    ///
    /// **What still refuses**, over that window too: a ring wholly inside the
    /// band, or undecided at the lane's floor, which no round decides; one whose
    /// rounds pass the kernel's constant, as the ring's own escalation
    /// (`work/quad/a-ring-stopped-by-the-kernels-constant-does-not-name-the-cap.md`);
    /// and a ring that reads as a sliver only against a length bounded far too
    /// long
    /// (`work/quad/a-small-loop-far-wider-than-the-band-reads-as-degenerate.md`).
    pub(in crate::props) fn ringed(
        &self,
        round: usize,
        stop: LaneStop,
        accepted: bool,
        bounds: FaceCutBounds,
        rings: impl FnOnce() -> Result<(), PropsError>,
    ) -> Result<Option<LaneRun>, PropsError> {
        let refines = |reading: &Result<(), PropsError>| {
            matches!(reading, Err(PropsError::Escalated { cause, .. })
                if stop == LaneStop::Refinable && refinable(cause))
        };
        if accepted {
            let reading = rings();
            if refines(&reading) {
                return Ok(None);
            }
            return reading.map(|()| self.exit(round, stop, true, bounds));
        }
        let Some(out) = self.exit(round, stop, false, bounds) else {
            return Ok(None);
        };
        let reading = rings();
        if refines(&reading) {
            return Ok(None);
        }
        reading.map(|()| Some(out))
    }
}

/// **Which round each span cell of a face is read at** — the cells in
/// the face's cell order ([`CellsRun::cells`]).
#[derive(Clone, Copy, Debug)]
pub enum CellRounds<'a> {
    /// Every cell at one round: a face's first reading, which reads its
    /// area too ([`CellsRun::area`]).
    Every(usize),
    /// Each cell at its own round, `None` for a cell not read; one slot
    /// per cell. The area is not read: the caller holds the first
    /// reading's, which no round narrows.
    Each(&'a [Option<usize>]),
}

impl CellRounds<'_> {
    /// The round cell `cell` is read at, if it is read.
    #[must_use]
    pub fn of(self, cell: usize) -> Option<usize> {
        match self {
            Self::Every(round) => Some(round),
            Self::Each(rounds) => rounds.get(cell).copied().flatten(),
        }
    }

    /// Whether the reading reads the face's area.
    #[must_use]
    pub fn read_the_area(self) -> bool {
        !matches!(self, Self::Each(_))
    }
}

/// **One span cell of a face, read at one round**: its share of the
/// face's flux, which the face sums with its other cells' and its own
/// rest ([`CellsRun`]).
#[derive(Clone, Copy, Debug)]
pub struct CellRead {
    /// The round it was read at.
    pub round: usize,
    /// Its flux enclosure.
    pub flux: Interval,
    /// The part of its width a later round removes (the rule's
    /// remainder).
    pub removable: f64,
    /// The work of this round.
    pub spent: usize,
    /// The work of its next round.
    pub next_cost: usize,
}

impl CellRead {
    /// **Whether refinement stopped paying on this cell**: the part of
    /// its width a later round removes is at most [`FLOOR_SHARE`] of it
    /// ([`LaneStop::Floor`]'s test, read on the cell).
    #[must_use]
    pub fn at_floor(&self) -> bool {
        at_floor(self.removable, self.flux.width())
    }
}

/// Whether refining stopped paying on a reading `width` wide of which a finer
/// one removes `removable`: at most [`FLOOR_SHARE`] of it. One with no bound
/// yet, of which a finer read removes no less, is not at its floor.
#[must_use]
pub fn at_floor(removable: f64, width: f64) -> bool {
    removable < f64::INFINITY && removable * FLOOR_SHARE_INV <= width
}

/// **A rectangle face read per knot-span cell** — the cells a call read
/// and what the face adds whole. The face's flux is its cells' summed
/// and its `rest`; each cell's enclosure is sound at any round, so the
/// cells of one face may stand at different rounds.
///
/// The cells are the face's knot spans, clipped to its rectangle,
/// u-major: a cell is a function of its span's ends and its round alone,
/// so a patch read whole and the same patch split into one face per span
/// read the same cells (`docs/DESIGN.md` `[topology]`'s C⁰-knot split).
#[derive(Clone, Debug)]
pub struct CellsRun {
    /// One slot per cell: the cells read, `None` for those not asked.
    pub cells: Vec<Option<CellRead>>,
    /// The flux the face adds once, whatever its cells' rounds: the
    /// boundary defect's pad.
    pub rest: Interval,
    /// The face's area, read where every cell is asked at one round
    /// ([`CellRounds::Every`]): a walk refines it apart from the cells.
    pub area: Option<FaceArea>,
    /// The face's boundary length (m), over which its extent gate meters
    /// the area ([`cell_face_extent`]).
    pub perimeter: f64,
}

/// **The extent gate of a rectangle face read through its cells**
/// (`QuadRead::FaceExtent`, [`face_extent`]): its area as it stands,
/// metered over its `perimeter` ([`CellsRun`]). A walk asks it
/// where a resolution is met, as a whole-face caller asks it of the
/// round it accepts; a sign walk does not.
///
/// # Errors
///
/// As [`face_extent`].
pub fn cell_face_extent<T: Decide>(
    area: Interval,
    perimeter: f64,
    band: Band,
) -> Result<(), PropsError> {
    face_extent::<T>(area, perimeter, band)
}

/// **A rectangle lane once set up**: what [`drive_rounds`] and a
/// per-cell caller read it through.
pub(in crate::props) struct CellLane<'l> {
    /// The cells at the rounds asked, and no area.
    pub(in crate::props) read: &'l dyn Fn(CellRounds<'_>) -> Result<CellsRun, PropsError>,
    /// The area: its first reading, or one held with the blocks named read
    /// finer.
    #[allow(clippy::type_complexity)]
    pub(in crate::props) area:
        &'l dyn Fn(Option<(&FaceArea, &[usize])>) -> Result<FaceArea, PropsError>,
    /// The work of the round every cell is read at.
    pub(in crate::props) cost: &'l dyn Fn(usize) -> usize,
    /// The gate an accepted enclosure passes ([`face_extent`]), on its
    /// area.
    pub(in crate::props) gate: &'l dyn Fn(Interval) -> Result<(), PropsError>,
}

/// **A rectangle lane's rounds, every cell at one round**: the
/// [`Run`] a whole-face caller drives, over `window`, asking `accept` of
/// each round's enclosure (its cells summed with the face's rest).
pub(in crate::props) fn drive_rounds(
    lane: &CellLane<'_>,
    window: RoundWindow,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let mut run = Run::enter(window, lane.cost);
    let mut round = run.first();
    let mut area = (lane.area)(None)?;
    run.charge_entry(area.spent());
    loop {
        let read = (lane.read)(CellRounds::Every(round))?;
        let (flux, removable) = read
            .cells
            .iter()
            .flatten()
            .fold((read.rest, 0.0_f64), |(flux, removable), cell| {
                (flux + cell.flux, removable + cell.removable)
            });
        let bounds = FaceCutBounds {
            flux,
            area: area.enclosure(),
        };
        let mut narrow = |left| {
            narrowed(&mut area, left, |held, picks| {
                (lane.area)(Some((held, picks)))
            })
        };
        let (stop, accepted, bounds) = run.ask(
            round,
            bounds,
            removable,
            Some(&mut narrow),
            accept,
            lane.gate,
        )?;
        if let Some(out) = run.exit(round, stop, accepted, bounds) {
            return Ok(out);
        }
        round += 1;
    }
}

/// One step of a whole-face call's area ([`Narrow`]): the blocks
/// [`FaceArea::batch`] picks within `left`, read finer by `refine`.
pub(in crate::props) fn narrowed(
    area: &mut FaceArea,
    left: usize,
    refine: impl FnOnce(&FaceArea, &[usize]) -> Result<FaceArea, PropsError>,
) -> Result<Option<(Interval, usize)>, PropsError> {
    let picks = area.batch(left);
    if picks.is_empty() {
        return Ok(None);
    }
    *area = refine(area, &picks)?;
    Ok(Some((area.enclosure(), area.spent())))
}

/// The mantissa bits a walk ranks a yield to ([`yield_rank`]).
// work-bound: unspendable — no loop: the mantissa bits of a rank
const YIELD_BITS: u32 = 3;

/// **What refining a unit buys for its cost** (`[tolerance.measure]`:
/// a measurement refines where its enclosure is widest): the width its
/// next round removes per unit of work, kept to three bits of its
/// mantissa. A walk refines the units it buys most of first
/// ([`batch_end`]).
///
/// Two readings of one geometry agree only to their arithmetic's
/// rounding (a patch read whole and as its tiles, a face and its mirror
/// image), so a yield ranked at every bit would order them by that
/// rounding. Truncated to three bits, two yields an ulp apart share a
/// rank unless an eighth-of-a-binade edge falls between them: `1.0`
/// ranks `1.0` and its predecessor `0.9375`. Ranks are therefore equal in
/// practice across such readings, not by construction; an edge between
/// two of them splits one rank in two, and each is still taken whole.
#[must_use]
pub fn yield_rank(removable: f64, next_cost: usize) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let y = removable / next_cost.max(1) as f64;
    if y == f64::INFINITY {
        y
    } else if y > 0.0 {
        f64::from_bits(y.to_bits() & !((1u64 << (52 - YIELD_BITS)) - 1))
    } else {
        0.0
    }
}

/// How far under the best yield a batch reaches ([`batch_end`]). A round of
/// the flux takes its yield down by about this or more, its width falling by
/// four and its work doubling at least, so what stands within it of the best
/// is what a walk taking one part at a time would come to before the best
/// part's next round. A cut of an area's block takes its yield down by less,
/// so a batch of blocks reaches somewhat past that.
const BATCH_BAND: f64 = 8.0;

/// **How far a batch runs down units ranked widest first**: over
/// `units`, `(rank, cost)` pairs sorted by [`yield_rank`] most first, the
/// count a step refines and the work it takes, for a question with `left` to
/// spend.
///
/// The batch takes the ranks in order down to [`BATCH_BAND`] under the best,
/// while the next rank's whole cost fits `left`. So the best yield falls by
/// about that a step, and a walk takes a number of steps logarithmic in how
/// far the yields have to fall. A smaller batch would set the lanes up more
/// often for the same rounds, which the work does not count, and a larger one
/// would reach down to parts that the answer may never need.
///
/// **It is read off the units alone**, and never off what was spent to come
/// to them. A rank is the units of one yield, taken whole or not at all, so
/// the batch does not depend on their order or on how the surface is cut into
/// faces either. `(0, 0)` where nothing can refine or the best rank does not
/// fit.
#[must_use]
pub fn batch_end(units: &[(f64, usize)], left: usize) -> (usize, usize) {
    let best = units.first().map_or(0.0, |unit| unit.0);
    let near = units.partition_point(|unit| BATCH_BAND * unit.0 >= best);
    let (mut taken, mut end) = (0usize, 0usize);
    while end < near {
        let rank = units[end].0.to_bits();
        let width = units[end..near]
            .iter()
            .take_while(|(y, _)| y.to_bits() == rank)
            .count();
        let cost = units[end..end + width]
            .iter()
            .fold(0usize, |sum, (_, cost)| sum.saturating_add(*cost));
        if taken.saturating_add(cost) > left {
            break;
        }
        taken += cost;
        end += width;
    }
    (end, taken)
}

/// **Whether a later round can decide a ring reading this round left
/// undecided.** The predicates the ringed lanes' `rings` reach are
/// `FaceRead::AreaSide` (the face's whole) and `FaceRead::RingWinding`
/// (each ring), both the mean width `2·A/P` of a loop through
/// `curved::require_holes_wound_against` at the interval scalar: `A` is
/// this round's sound enclosure of the loop's signed chart area,
/// recomputed over twice the pieces next round, and `P` an upper bound
/// on its length that no round changes. Each round encloses the same
/// true mean width, so a reading is refinable exactly when its
/// enclosure STRADDLES a decision boundary: one lying wholly inside an
/// open sliver band ([`geom_core::Indeterminate::terminal_sliver`]) has
/// its true value there, and every later sound enclosure holds that
/// value, so none decides it; a point or poisoned margin is no
/// enclosure to narrow. Read off the escalation itself, so a predicate
/// reaching here that is not enclosure-shaped refines nothing.
#[must_use]
pub fn refinable(cause: &geom_core::Indeterminate) -> bool {
    cause.margin.kind() == geom_core::MarginKind::Enclosure && !cause.terminal_sliver
}

/// The convergence meter: the **mean boundary displacement** that the flux
/// enclosure's width may amount to, `width(flux)/(3·area)` (module docs) at
/// the least area the enclosure holds. `pub` because its readers are the
/// callers' questions: `topo` compares it with a resolution.
///
/// **Why the least area is the lever.** The true length is
/// `width/(3·area)` at the true area, which is anywhere in the enclosure.
/// A resolution is met where it is met for every area the face may have,
/// and that is at the least one. The middle of a wide enclosure is no area
/// of the face: a cap read as `1806 ± 1800` for `6.35` had a width of 23
/// times its resolution pass for one within it.
///
/// Where the enclosure does not show the area positive, no length bounds
/// the width, and the answer is infinite: no resolution is met, and a later
/// round, whose area is narrower, may meet one. A width of zero is zero at
/// any area. The answer is finite wherever the area is shown positive, and
/// never NaN.
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for a refused enclosure, and
/// [`PropsError::DegenerateFace`] for an area with no positive value in its
/// enclosure (a zero-UV-area trim loop's `[0, 0]`), or one so small that
/// the length overflows.
pub fn mean_boundary_displacement(flux: Interval, area: Interval) -> Result<f64, PropsError> {
    let width = flux.width();
    let (lo, hi) = (certified_lo(area), certified_hi(area));
    if !(width.is_finite() && lo.is_finite() && hi.is_finite()) {
        return Err(PropsError::QuadratureUnsupported {
            what: "a quadrature enclosure with a non-finite width or area (a refused \
                   bracket) — the convergence meter has no honest length to report, \
                   and a refusal carrying a non-finite width would misstate the \
                   enclosure",
        });
    }
    if hi <= 0.0 {
        return Err(PropsError::DegenerateFace);
    }
    if width == 0.0 {
        return Ok(0.0);
    }
    if lo <= 0.0 {
        return Ok(f64::INFINITY);
    }
    let len = width / (3.0 * lo);
    if !len.is_finite() {
        // Finite/finite still overflows on a subnormal lever against a
        // wide flux: the area is zero AT THE FLUX'S SCALE — the same
        // degeneracy the branch above names, reached by rounding.
        return Err(PropsError::DegenerateFace);
    }
    Ok(len)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    use geom_core::test_support::RawEnds as _;

    use super::super::net::PatchRect;
    use super::super::test_target;
    use super::super::trimmed::{OuterRule, PolyChart, Quotient};
    use super::super::{patch, rational, rotational};
    use crate::props::bracket::pt;
    use crate::props::spiric;

    /// A round of flux width `w` about zero over a unit area.
    fn of_width(w: f64) -> FaceCutBounds {
        FaceCutBounds {
            flux: Interval::from_bounds(-0.5 * w, 0.5 * w),
            area: pt(1.0),
        }
    }

    /// **A resolution is met only where it is met for every area the face
    /// may have**: the length is the width over the least area enclosed,
    /// however far up the enclosure reaches; none is met where no area is
    /// shown positive, but at a width of zero; and an enclosure with no
    /// positive area is a degenerate face.
    #[test]
    fn the_convergence_meter_reads_the_least_area() {
        let of = |w: f64, lo: f64, hi: f64| {
            mean_boundary_displacement(of_width(w).flux, Interval::from_bounds(lo, hi))
        };
        let at_truth = of(3e-6, 6.0, 6.0).unwrap();
        assert_eq!(of(3e-6, 6.0, 3606.0).unwrap(), at_truth);
        assert_eq!(of(3e-6, 0.0, 3.0).unwrap(), f64::INFINITY);
        assert_eq!(of(3e-6, -1.0, 3.0).unwrap(), f64::INFINITY);
        assert_eq!(of(0.0, -1.0, 3.0).unwrap(), 0.0);
        for (lo, hi) in [(0.0, 0.0), (-2.0, -1.0)] {
            assert!(matches!(of(3e-6, lo, hi), Err(PropsError::DegenerateFace)));
        }
        assert!(matches!(
            of(f64::INFINITY, 1.0, 2.0),
            Err(PropsError::QuadratureUnsupported { .. })
        ));
    }

    /// **The extent gate refuses a face only for an area in the band**:
    /// an enclosure whose lower bound is not clear of the band but whose
    /// upper bound is above it straddles, and escalates with its bounds
    /// as a refinable reading, at every scalar. An upper bound in the
    /// band is [`PropsError::DegenerateFace`] whatever the lower bound,
    /// since an area is unsigned, and an enclosure wholly below zero is
    /// the kernel's [`PropsError::Defect`].
    #[test]
    fn the_extent_gate_escalates_a_straddle_and_refuses_only_an_area_in_band() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let perimeter = 4.0;
        let in_band = Interval::from_bounds(0.0, 0.5 * band.zero() * perimeter);
        let cases: [(&str, Interval, &str); 7] = [
            ("clear", Interval::from_bounds(0.25, 3.27), "passes"),
            (
                "straddling zero",
                Interval::from_bounds(-4.06, 9.29),
                "straddles",
            ),
            (
                "straddling the band's edge",
                Interval::from_bounds(0.5 * band.zero() * perimeter, 1.0),
                "straddles",
            ),
            ("in band", in_band, "degenerate"),
            (
                "below zero up to the band",
                Interval::from_bounds(-4.06, 0.5 * band.zero() * perimeter),
                "degenerate",
            ),
            (
                "below zero up to zero",
                Interval::from_bounds(-4.06, 0.0),
                "degenerate",
            ),
            (
                "wholly below zero",
                Interval::from_bounds(-4.06, -1.0),
                "a defect",
            ),
        ];
        for (what, area, want) in cases {
            for (scalar, got) in [
                ("f64", face_extent::<f64>(area, perimeter, band)),
                ("interval", face_extent::<Interval>(area, perimeter, band)),
            ] {
                let read = match &got {
                    Ok(()) => "passes",
                    Err(PropsError::Escalated {
                        cause,
                        check: PropsCheck::Extent,
                    }) if refinable(cause) => "straddles",
                    Err(PropsError::DegenerateFace) => "degenerate",
                    Err(PropsError::Defect { .. }) => "a defect",
                    Err(_) => "another refusal",
                };
                assert_eq!(read, want, "{what} at {scalar}: {got:?}");
            }
        }
    }

    /// **A straddling extent refines where something narrows the area, and
    /// stands where nothing can.** Where each round reads the area again, an
    /// accepted round whose gate straddles reads as not accepted while the
    /// lane can refine inside the window, and the escalation is the call's
    /// end at the window's last round. A lane whose area is no part of its
    /// rounds reads it finer there and then, within the call's budget, and
    /// the escalation stands where it cannot. A call that
    /// sent a round back and then ends on a round its caller declines
    /// ends on that escalation, never as an ordinary unaccepted end.
    #[test]
    fn a_straddling_extent_refines_only_what_narrows_the_area() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let cost = |_: usize| 1;
        let straddling = Interval::from_bounds(-4.06, 9.29);
        let of_width = |w: f64| {
            let mut read = of_width(w);
            read.area = straddling;
            read
        };
        let extent = |area| face_extent::<f64>(area, 4.0, band);
        let accept: &mut Accept<'_> = &mut |_, _| Ok(true);
        let mut ask = |window: RoundWindow, narrow: Option<&mut Narrow<'_>>| {
            let mut run = Run::enter(window, &cost);
            run.ask(0, of_width(1.0), 0.5, narrow, accept, extent).map(
                |(stop, accepted, bounds)| {
                    let goes_on = run.exit(0, stop, accepted, bounds).is_none();
                    (stop, accepted, goes_on, bounds.area, run.work.spent())
                },
            )
        };
        let window_end = RoundWindow {
            last: 0,
            ..RoundWindow::schedule(1000)
        };
        let refines = ask(RoundWindow::schedule(1000), None);
        assert!(
            matches!(refines, Ok((LaneStop::Refinable, false, true, ..))),
            "refines: {refines:?}"
        );
        // Four reads of the area, at 10 each, show it positive.
        let reads = || {
            let mut low = -4.06;
            move |left: usize| {
                low += 2.0;
                Ok((left >= 10).then_some((Interval::from_bounds(low, 9.29), 10)))
            }
        };
        let decided = ask(RoundWindow::schedule(1000), Some(&mut reads()));
        assert!(
            matches!(decided, Ok((LaneStop::Refinable, true, false, area, 31)) if area.lo() > 0.0),
            "the area read on: {decided:?}"
        );
        let mut still = |_| Ok(None);
        let (mut short, mut none) = (reads(), reads());
        let at_once = RoundWindow::at(0);
        for (what, window, narrow) in [
            ("the window's last round", window_end, None),
            (
                "an area nothing narrows",
                RoundWindow::schedule(1000),
                Some(&mut still as &mut Narrow<'_>),
            ),
            (
                "a budget the area outruns",
                RoundWindow::schedule(25),
                Some(&mut short),
            ),
            ("no budget", at_once, Some(&mut none)),
        ] {
            let got = ask(window, narrow);
            assert!(
                matches!(
                    got,
                    Err(PropsError::Escalated {
                        check: PropsCheck::Extent,
                        ..
                    })
                ),
                "{what}: {got:?}"
            );
        }
        // Round 0 taken and sent back; round 1, the window's last, declined:
        // the call ends there, on the escalation and not on an unaccepted
        // narrowest round whose extent was never decided.
        let two = RoundWindow {
            last: 1,
            ..RoundWindow::schedule(1000)
        };
        let mut run = Run::enter(two, &cost);
        let takes_first: &mut Accept<'_> = &mut |_, _| Ok(true);
        let first = run.ask(0, of_width(1.0), 0.5, None, takes_first, extent);
        assert!(
            matches!(first, Ok((LaneStop::Refinable, false, _))),
            "{first:?}"
        );
        let declines: &mut Accept<'_> = &mut |_, _| Ok(false);
        let last = run.ask(1, of_width(2.0), 0.5, None, declines, extent);
        assert!(
            matches!(
                last,
                Err(PropsError::Escalated {
                    check: PropsCheck::Extent,
                    ..
                })
            ),
            "a declined last round after one sent back: {last:?}"
        );
    }

    use super::super::test_target::CALIBRATING_FACE_WORK;

    /// The last round [`Run`] admits under `cost` within
    /// [`CALIBRATING_FACE_WORK`], run from round 0 with a width no round's
    /// remainder falls under.
    fn last_admitted(cost: &dyn Fn(usize) -> usize) -> usize {
        let mut run = Run::enter(RoundWindow::schedule(CALIBRATING_FACE_WORK), cost);
        (0..64)
            .find(|&round| run.stop(round, of_width(1.0), 1.0) == LaneStop::Wall)
            .expect("every lane meets the wall")
    }

    /// **The calibrating face's work buys the composite arm round 7**, and
    /// each lane's nominal face the round its own weight buys on it. The
    /// weights are measured per cell on one box; these rounds are what
    /// they buy.
    #[test]
    fn one_budget_buys_each_lane_its_measured_rounds() {
        type Cost<'a> = &'a dyn Fn(usize) -> usize;
        let bare: (&[f64], &[f64]) = (&[], &[]);
        // A rule's cost reads its kind and the bidegree it is handed, not
        // its chart: any net mints one of each.
        let kv = geom_core::spline::KnotVector::unit_segment(core::num::NonZeroUsize::MIN);
        let corners: Vec<_> = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
            .map(|(x, y)| [pt(x), pt(y), pt(1.0)])
            .to_vec();
        let flat = test_target::patch(&kv, &kv, &corners, &[1.0; 4]);
        let tilted = test_target::patch(&kv, &kv, &corners, &[1.0, 1.0, 2.0, 2.0]);
        let poly = PolyChart::of(&flat);
        let unit = Interval::from_bounds(0.0, 1.0);
        let quotient = Quotient::of(&tilted, unit).unwrap();
        let exact = OuterRule::Exact(Vec::new(), &poly);
        let composite = OuterRule::Composite(Box::new(poly.integrand()));
        let rational = OuterRule::Rational(Box::new(quotient.integrand()));
        let unit = PatchRect::new((0.0, 1.0, 0.0, 1.0)).unwrap();
        let rows: [(&str, Cost<'_>, usize); 13] = [
            (
                "rational composite",
                &|r| rational::grid_cost(((0.0, 1.0), (0.0, 1.0)), bare, r),
                7,
            ),
            (
                "integral composite",
                &|r| patch::composite_round_cost(unit, bare, r),
                6,
            ),
            ("cylinder, 4 edges", &|r| rotational::round_cost(4, r), 15),
            ("spiric, 1 edge", &|r| spiric::round_cost(1, 0, r), 13),
            (
                "rational rim, degree 2, 4 spans (the vase's cap)",
                &|r| spiric::round_cost(0, crate::props::taylor::w_rational(2) * 4, r),
                9,
            ),
            (
                "rational rim, degree 7, 1 span",
                &|r| spiric::round_cost(0, crate::props::taylor::w_rational(7), r),
                9,
            ),
            (
                "trimmed bilinear chart, 1 image and 2 iso chords",
                &|r| exact.round_cost((1, 1), 1, 2, r),
                10,
            ),
            (
                "trimmed biquadratic chart, 1 image and 2 iso chords",
                &|r| exact.round_cost((2, 2), 1, 2, r),
                7,
            ),
            (
                "trimmed bicubic composite, 1 image and 3 iso chords",
                &|r| composite.round_cost((3, 3), 1, 3, r),
                6,
            ),
            (
                "trimmed (3, 2) composite, 3 iso chords",
                &|r| composite.round_cost((3, 2), 0, 3, r),
                8,
            ),
            (
                "trimmed (5, 2) composite at the fallback's floor, 3 iso chords",
                &|r| composite.round_cost((5, 2), 0, 3, r),
                5,
            ),
            (
                "trimmed rational (2, 3) chart, 1 image and 3 iso chords (the teapot's spout walls)",
                &|r| rational.round_cost((2, 3), 1, 3, r),
                5,
            ),
            (
                "trimmed rational bilinear chart, 1 image and 2 iso chords",
                &|r| rational.round_cost((1, 1), 1, 2, r),
                9,
            ),
        ];
        for (lane, cost, want) in rows {
            assert_eq!(last_admitted(cost), want, "{lane}");
        }
    }

    /// **A window's first round runs whatever it costs, and a later one
    /// only within its budget**: the caller admitted the first, and the
    /// call answers what the round after its last costs, for the caller
    /// to admit next.
    #[test]
    fn a_windows_budget_admits_its_later_rounds_and_states_the_next() {
        let cost = |r: usize| 10 << (2 * r);
        let mut run = Run::enter(RoundWindow::at(3).within(0), &cost);
        assert_eq!(
            run.stop(3, of_width(1.0), 1.0),
            LaneStop::Wall,
            "round 3 runs past a zero budget, and round 4 does not fit it"
        );
        let out = run.exit(3, LaneStop::Wall, false, of_width(1.0)).unwrap();
        assert_eq!(
            (out.end, out.spent, out.next_cost, out.removable),
            (LaneEnd::Window, cost(3), cost(4), 1.0),
            "the window ended at its last round: {out:?}"
        );
        let budget = cost(1) + cost(2);
        let mut run = Run::enter(RoundWindow::schedule(budget), &cost);
        let stops: Vec<LaneStop> = (0..2).map(|r| run.stop(r, of_width(1.0), 1.0)).collect();
        assert_eq!(
            stops,
            [LaneStop::Refinable, LaneStop::Wall],
            "rounds 0 and 1 fit {budget}; round 2 would pass it after both"
        );
    }

    /// **The floor is a removable share of at most 2⁻¹⁰**: a round
    /// whose remainder is that share of its width or less stops there;
    /// one whose remainder is more refines, half its width included.
    /// **A rank is a truncation, so it has edges**: yields an ulp apart
    /// share a rank away from an eighth-of-a-binade edge, and differ by
    /// an eighth across one.
    #[test]
    fn a_yield_rank_has_hard_edges_at_eighths_of_a_binade() {
        let below = f64::from_bits(1.0f64.to_bits() - 1);
        assert_eq!(yield_rank(1.0, 1), 1.0, "an edge ranks itself");
        assert_eq!(
            yield_rank(below, 1),
            0.9375,
            "its predecessor ranks an eighth below"
        );
        let inside: f64 = 1.0 + 1.0 / 16.0;
        let next = f64::from_bits(inside.to_bits() + 1);
        assert_eq!(
            yield_rank(inside, 1),
            yield_rank(next, 1),
            "an ulp apart away from an edge is one rank"
        );
        assert_eq!(yield_rank(0.0, 1), 0.0, "nothing removable ranks last");
        assert_eq!(yield_rank(f64::NAN, 1), 0.0, "no yield ranks last");
        assert_eq!(
            yield_rank(f64::INFINITY, 9),
            f64::INFINITY,
            "a reading with no bound ranks first"
        );
    }

    /// **A batch takes what stands near the best, whole ranks, within what is
    /// left**, and nothing far under it however much is left: the ranks here
    /// are 16, 16, 4, 2, and one a millionth of the best.
    #[test]
    fn a_batch_reaches_a_fixed_share_under_the_best() {
        let units = [(16.0, 3), (16.0, 3), (4.0, 5), (2.0, 7), (16e-6, 1)];
        for (left, want) in [
            (usize::MAX, (4, 18)),
            (18, (4, 18)),
            (17, (3, 11)),
            (6, (2, 6)),
            (5, (0, 0)),
        ] {
            assert_eq!(batch_end(&units, left), want, "{left} left");
        }
        let unbounded = [(f64::INFINITY, 2), (f64::INFINITY, 2), (16.0, 3)];
        assert_eq!(batch_end(&unbounded, 100), (2, 4), "no bound yet, first");
        assert_eq!(batch_end(&[], 100), (0, 0));
    }

    #[test]
    fn the_floor_is_a_removable_share_of_at_most_one_in_1024() {
        let cost = |_: usize| 1;
        for (removable, want) in [
            (FLOOR_SHARE, LaneStop::Floor),
            (0.0, LaneStop::Floor),
            (FLOOR_SHARE * 1.000_01, LaneStop::Refinable),
            (0.5, LaneStop::Refinable),
            (f64::INFINITY, LaneStop::Refinable),
        ] {
            let mut run = Run::enter(RoundWindow::schedule(usize::MAX), &cost);
            assert_eq!(
                run.stop(0, of_width(1.0), removable),
                want,
                "removable {removable}"
            );
        }
    }

    /// **An unaccepted call answers its narrowest round, never its
    /// last**: past the floor a later round can be wider than an earlier
    /// one, and the rounds are independent sound enclosures. An accepted
    /// round is the answer whatever the earlier ones were.
    #[test]
    fn an_unaccepted_call_answers_its_narrowest_round() {
        let cost = |_: usize| 1;
        let mut run = Run::enter(RoundWindow::schedule(usize::MAX), &cost);
        let widths = [4.0, 1.0, 2.0];
        let removable = [3.0, 0.9, 1e-3];
        let mut out = None;
        for round in 0..3 {
            let stop = run.stop(round, of_width(widths[round]), removable[round]);
            out = run.exit(round, stop, false, of_width(widths[round]));
            if out.is_some() {
                break;
            }
        }
        let out = out.expect("round 2 is at its floor");
        assert_eq!(
            (out.end, out.round, out.rounds),
            (LaneEnd::Floor, 1, 3),
            "{out:?}"
        );
        assert_eq!(out.bounds.flux.hi(), 0.5, "round 1's enclosure: {out:?}");
        let accepted = run.exit(2, LaneStop::Floor, true, of_width(2.0)).unwrap();
        assert_eq!(
            (accepted.end, accepted.round),
            (LaneEnd::Accepted(LaneStop::Floor), 2)
        );
    }
}

#[cfg(test)]
mod extent_in_the_sliver {
    #![allow(clippy::unwrap_used, clippy::panic)]
    use super::{face_extent, refinable};
    use crate::props::PropsError;
    use geom_core::{Band, Interval, Tol};

    /// **An extent wholly in the band's sliver is sent back to no later
    /// round**: every later enclosure of the area holds the one true area,
    /// so none decides it ([`refinable`]'s doc). One that straddles the
    /// band's edge is.
    #[test]
    fn an_extent_wholly_in_the_sliver_is_not_refined() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (zero, escalate) = (band.zero(), band.escalate());
        let mid = 0.5 * (zero + escalate);
        let sent_back =
            |lo: f64, hi: f64| match face_extent::<f64>(Interval::from_bounds(lo, hi), 1.0, band) {
                Err(PropsError::Escalated { cause, .. }) => refinable(&cause),
                other => panic!("[{lo:e}, {hi:e}]: {other:?}"),
            };
        assert!(sent_back(0.5 * zero, mid), "a straddle is refined");
        assert!(!sent_back(mid, 1.1 * mid), "a sliver is not");
    }

    /// **An area with no upper end is decided by its lower one**: past the
    /// band the face measures, and short of it a later round is asked.
    #[test]
    fn an_extent_with_no_upper_end_is_decided_by_its_lower_one() {
        let band = Band::linear(Tol::witness()).unwrap();
        let read =
            |lo: f64| face_extent::<f64>(Interval::from_bounds(lo, f64::INFINITY), 1.0, band);
        assert!(read(1.0).is_ok(), "{:?}", read(1.0));
        let Err(PropsError::Escalated { cause, .. }) = read(0.0) else {
            panic!("{:?}", read(0.0))
        };
        assert!(!cause.margin.is_invalid() && refinable(&cause), "{cause:?}");
    }
}
