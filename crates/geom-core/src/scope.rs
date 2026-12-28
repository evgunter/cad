//! **The scope a decision is taken in**: the frame stack every
//! classification through the funnel ([`crate::k_stats`]) is recorded
//! on, the role it is recorded in, and the count of decisions each
//! frame has taken. The funnel and the probe recorder are
//! [`crate::k_stats`]'s; what a decision is recorded on, and how a
//! parallel walk's recordings come back, is this module's.
//!
//! **The verdict log is a bracket with a stack.** [`Bracket::open`]
//! pushes an empty frame onto this thread's frame stack; every
//! decision the funnel classifies while that frame is the innermost
//! open one lands in it — a definite sign as a [`Verdict`], an
//! indeterminate outcome as an [`Escalation`] carrying the
//! [`Indeterminate`] the predicate produced — and [`Bracket::finish`]
//! pops the frame and hands both channels back as a [`Recorded`]. The
//! shape is what makes the two hard cases correct by construction
//! rather than by comment:
//!
//! - **Nesting.** An evaluation that evaluates another document inside
//!   one of its own ops (an instantiated part) opens an inner bracket
//!   per inner node, on top of the outer node's frame. Each inner node
//!   pops its own frame into its own value; the outer frame is never
//!   overwritten and receives exactly the outer op's own decisions. The
//!   same holds for a rayon worker that steals another task while
//!   waiting on a join: the stolen task runs to completion inside the
//!   join, so its frames sit strictly above the waiting task's and are
//!   gone before it resumes. **That is now load-bearing rather than
//!   hypothetical** — `topo::props` joins inside an open bracket — and
//!   it carries an OBLIGATION on the stealer, not a guarantee from the
//!   stack: a stolen task that decides WITHOUT opening a frame of its
//!   own writes into whatever frame the waiting task left innermost,
//!   which is the waiting task's. Every unit under a join through this
//!   funnel therefore opens its own frame ([`detached`], or a
//!   [`Bracket`] inside the mapped closure); the nesting argument above
//!   is what makes that safe, and nothing enforces it. A frame is popped by the bracket that
//!   pushed it, and only by it: every frame carries a per-thread unique
//!   id the guard remembers, and a close pops the frame at the guard's
//!   depth only when the ids agree. Brackets closed out of order are
//!   therefore DEFINED, identically in every profile (this workspace
//!   builds every profile with debug assertions on, so an assertion
//!   would be a panic everywhere and untestable anywhere): an outer
//!   bracket closed while an inner one is open takes its own frame and
//!   discards the inner's with it; the inner's guard then finds another
//!   frame — or none — at its depth and pops nothing, returning an
//!   empty [`Recorded`]. What is lost is that guard's own recording;
//!   nothing above or below moves, and a stale guard never returns a
//!   later bracket's decisions.
//! - **Thread confinement, and the two ways to live with it.** A
//!   [`Bracket`] is `!Send` — it carries a `PhantomData<*const ()>` —
//!   so the value that closes a frame cannot leave the thread whose
//!   stack holds it; the compiler refuses the move. The stack itself is
//!   thread-local, so work sent to a worker records on the worker or
//!   nowhere, and idiom-1 parallelism has two shapes over that:
//!   - **the unit opens its own bracket on the worker** and returns the
//!     [`Recorded`] as part of its value, which covers the verdict and
//!     escalation channels and nothing else, or
//!   - **the unit records into a frame of its own and the caller's fold
//!     splices it back** ([`map_detached`] / [`splice`]), which covers
//!     the sample sink too: the shape a walk needs when the CALLER holds
//!     the bracket or the sink — `topo::props`' face walk, whose bracket
//!     is the op's and whose units are faces, and `editor_core`'s node
//!     schedule, whose nodes each open a bracket of their own INSIDE
//!     the detached frame (so the two nest) and whose samples reach the
//!     caller's sink only through the splice.
//!
//!   A map that does neither loses what its workers decided, and the
//!   funnel cannot tell: see
//!   `work/perf/rayon-maps-outside-props-lose-the-funnels-recordings.md`.
//! - **Every path closes the frame.** [`Bracket`] pops in `Drop`, so a
//!   bracket that leaves scope without `finish` — an early `return`, a
//!   `?`, a panic unwinding through the op — still pops its frame, and
//!   the thread's stack is empty again once the guard is gone. An
//!   unbracketed state is unrepresentable: there is no call that
//!   installs a log without producing the guard that removes it.
//!
//! **Why a bracket and not a returned value.** The funnel is reached
//! from every deciding crate — 530 call sites in 82 files across seven
//! crates, in 261 distinct functions of which 104 are public — from
//! ops that carry no collector parameter. Returning verdicts as a value
//! means threading a sink through every one of those signatures and
//! every signature between an op's door and its predicates, and the
//! `Decide` trait itself; the measurement and the decline are recorded
//! in the PR that ratified this shape. The stack and the `!Send` guard
//! buy the same two guarantees a returned value would — a nested
//! evaluation cannot clobber its parent, and a frame cannot be read
//! from another thread — as types, at the cost of one thread-local.
//!
//! **The frame stack is not part of the `probe` lane and must not be
//! gated on it.** The K-telemetry sink is `k_stats`' `SINK`, which *is*
//! feature-gated; the frame stack is written by the same funnel
//! ([`crate::k_stats`]) because that is where decisions pass. Its consumer is production editor-core
//! code — `resolve::vdiff` reads `NodeValue::verdicts` to find the
//! first choice two runs of a node take differently, and
//! `drive::classify` reads a node's escalations
//! to tell a terminal sliver from a refinable indeterminacy without
//! matching on the op's error enum. Putting it behind `probe` would not
//! reduce recording; it would hand both consumers empty logs in every
//! default build and silently stop them attributing anything.
//!
//! Paths that never open a bracket (STL export, step-import, the demos)
//! still pay the `RefCell` borrow and an empty-stack check per
//! decision.
//!
//! **What the escalation channel carries is every escalation the
//! CERTIFICATION doors produce** — [`decide`](crate::k_stats::decide), [`decide_flagged`](crate::k_stats::decide_flagged)
//! and `k_stats`' gate doors. [`unlogged`] and its
//! one-margin case [`check_unlogged`](crate::k_stats::check_unlogged) are the deliberate exception: what
//! they decide reaches neither channel of the caller's frame (their own
//! docs say why), so "every escalation this funnel produces" would be
//! one door too wide. Inside an attempt of the reader door
//! ([`read_in_turn`](crate::k_stats::read_in_turn)) a check's escalation reaches the attempt's frame,
//! which reaches a node only where the attempt answered past it.
//!
//! **The reader door** ([`read_in_turn`](crate::k_stats::read_in_turn)) is the one place code may
//! catch an undecided reading and try another: a reader that tries
//! sufficient readings in turn records its answer once and nothing of
//! its route (ERROR-DESIGN E6). `scripts/gates/reader-door-catches.sh`
//! registers every catch outside it. A site whose escalation a definite outcome of the same
//! op superseded splices that reading with [`splice_superseded`], which
//! carries its verdicts and samples and leaves the escalation out. The
//! tangency certificate (`geom_brep::certify`) does; `topo`'s contact
//! ladder does not yet
//! (`work/contacthold/contact-verify-logs-a-second-order-escalation-its-outcome-overruled.md`).
//!
//! A predicate's own indeterminacy is produced in `k_stats` too. A predicate
//! whose question is only validly posed under a condition on the margin
//! — a lever arm that must be definitely positive, a discriminant that
//! must be definitely nonzero, an aggregate that must be a measurement
//! at all — states that condition by choosing a GATE door
//! ([`decide_positive`](crate::k_stats::decide_positive), [`decide_negative`](crate::k_stats::decide_negative), [`decide_nonzero`](crate::k_stats::decide_nonzero),
//! [`gate_measured`](crate::k_stats::gate_measured)) instead
//! of reading a sign out of [`decide`](crate::k_stats::decide) and rejecting it in private. The
//! rejection is then minted and recorded by `record_escalation`, the
//! one place this channel is minted, so the frame holds it for the same
//! reason it holds the funnel's own. A gated decision the gate rejects
//! records BOTH channels — the classifier's definite verdict, which it
//! really did reach, and the gate's escalation beside it — so gating
//! leaves verdict populations untouched. Two doors mint onto that
//! channel from verdicts the funnel already recorded, and classify
//! nothing themselves: [`gate_rejection`](crate::k_stats::gate_rejection), one rejection for a schedule
//! of verdicts none of which a gate admits, and [`straddle`](crate::k_stats::straddle), two
//! decided bounds on one quantity that straddle the band. Neither
//! reopens the hole the gate doors closed — a site minting an
//! escalation the log never sees. Each records what it returns in the
//! same call, through `record_escalation`, so no caller can hold an
//! escalation from either that the open frame does not; and each takes
//! [`Decided`](crate::predicate::Decided) verdicts and refuses one its margin does not support, so
//! what it records is a reading the funnel classified, not a margin a
//! site made up.
//!
//! **BOTH channels are empty wherever no bracket is open, and that is
//! load-bearing rather than incidental.** The frame stack is this
//! thread's; with nothing on it a decision is recorded nowhere, and the
//! recording is simply dropped — [`splice`] says the same for a
//! detached run. Four shipped sites open a frame at all
//! (`editor_core`'s per-node evaluator and its part-cache shield, and
//! two in `topo::props`), plus the runs detached under a frame of their
//! own, which are the callers of [`detached`] and [`map_detached`]. So a log
//! is a per-bracket SIDE channel and never a second copy of an op's
//! error: every other consumer of a deciding op — the exporters, the
//! importers, `verbs`, `pncad`, the viewer, the demos, any library
//! caller — sees an empty one, and reaches an escalation only through
//! the typed error the op returned. Anything that proposes to read a
//! fact off this log INSTEAD of off an op's error is proposing it for
//! the handful of callers that bracket, and for nobody else.

use core::cell::{Cell, RefCell};
use core::marker::PhantomData;
use core::mem::ManuallyDrop;

use crate::decision::{Names, Predicate};
#[cfg(feature = "test-support")]
use crate::k_stats::Watches;
#[cfg(feature = "probe")]
use crate::k_stats::{MarginSample, SINK};
use crate::predicate::{Indeterminate, Sign};

thread_local! {
    /// The frame stack: one [`Frame`] per open [`Bracket`] on this
    /// thread, innermost last (module docs; NAMING-DESIGN N5:
    /// evaluations record their verdict vectors so the verdict-diff
    /// engine can attribute flips). Empty whenever no bracket is open.
    static FRAMES: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
    /// The id the next opened frame takes: unique per thread for the
    /// life of the thread, so a guard can tell its own frame from any
    /// frame that later occupies its depth.
    static NEXT_FRAME_ID: Cell<u64> = const { Cell::new(0) };
    /// The role the verdicts decided now are recorded in ([`checking`]):
    /// [`Role::Choice`] unless a caller that only checks has said so.
    static ROLE: Cell<Role> = const { Cell::new(Role::Choice) };
    /// How many attempts of [`read_in_turn`](crate::k_stats::read_in_turn) are open on this thread:
    /// inside one, [`check_unlogged`](crate::k_stats::check_unlogged) hands its escalation to the frame
    /// around it, so the attempt's frame holds every undecided reading
    /// taken inside it.
    static ATTEMPTS: Cell<usize> = const { Cell::new(0) };
}

/// **What one frame keeps of the decisions taken under it.** A
/// [`Bracket`] keeps all of them: its reader reads them. An [`unlogged`]
/// scope drops everything it records unread, so its frame keeps nothing;
/// [`unlogged_but_escalations`]'s keeps the escalations it may relog, and
/// [`unlogged_escalations`]'s (the one frame of
/// [`check_unlogged`](crate::k_stats::check_unlogged)) keeps the
/// escalations it may hand on inside an attempt of the reader door.
/// The frame still exists, so a decision under it reaches no frame
/// outside it either, and a [`detached`] run under it still keeps all of
/// its own, since a caller may read its recording; spliced here, it is
/// dropped here. Without this, an unlogged scope around a long walk held
/// every verdict of the walk until the walk ended
/// (`work/embedgate/the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keep {
    /// Verdicts, escalations and marks.
    All,
    /// Escalations alone.
    Escalations,
    /// Nothing.
    Nothing,
}

/// **What a decision does where it is taken**: whether another sign
/// can change what the node builds or names, or can only make it refuse.
/// Every verdict carries one ([`Verdict::role`]), stamped where it is
/// recorded from the scope the caller opened ([`checking`]), so the
/// distinction is stated by the code that uses the outcome and is never
/// read off a predicate's name, its module, or a list kept elsewhere.
///
/// The role is the caller's use of the outcome, not the predicate's:
/// one predicate is a choice where a reader builds from its sign and a
/// check where a validator reads it off a body already built
/// (`geom_brep::WedgeRead::Sign` is both).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Role {
    /// Another sign can change what the node builds or names. The
    /// default: a decision is a choice unless its caller says otherwise.
    #[default]
    Choice,
    /// Another sign can only make the node refuse: a reading taken off a
    /// body already built (the at-rest doors), or an instrument whose
    /// answer is the same from wherever it reads (the side reader's rays).
    Check,
}

/// **Runs `work` with every decision it takes recorded as a
/// [`Role::Check`]**: for a caller whose use of every outcome inside it
/// can only make the node refuse. A check scope is not reopened as a
/// choice by anything inside it, since a decision taken inside a check
/// only feeds that check: this sets the role to `Check` whatever it was,
/// and nothing but a scope's own exit, or a parallel job taking its own
/// spawner's role ([`par_map`]), sets it back. There is no public door
/// that sets a role: a job's role is captured inside [`par_map`] from
/// the thread that maps, never handed in.
///
/// The role is this thread's for the call, [`par_map`] hands it to
/// its workers, and a panic inside `work` restores the outer role on
/// unwind. Only the verdict channel, the marks and the symbolic recorder
/// read it: an escalation is a refusal whatever the role of its reading,
/// and a K sample is counted under its predicate's name alone.
pub fn checking<R>(work: impl FnOnce() -> R) -> R {
    with_role(Role::Check, work)
}

/// `work` with `role` this thread's role exactly, the outer one restored
/// on exit and on unwind. Private: [`checking`] and [`par_map`]'s job
/// wrapper are its only callers, so a choice is set only where a job's
/// spawner was in one.
fn with_role<R>(role: Role, work: impl FnOnce() -> R) -> R {
    struct Restore(Role);
    impl Drop for Restore {
        fn drop(&mut self) {
            ROLE.with(|r| r.set(self.0));
        }
    }
    let _restore = Restore(ROLE.with(Cell::get));
    ROLE.with(|r| r.set(role));
    work()
}

/// `work` with `depth` attempts of [`read_in_turn`](crate::k_stats::read_in_turn) open on this thread,
/// the outer count restored on exit and on unwind: [`par_map`] hands a
/// job its spawner's count, and the door raises it by one per attempt.
pub(crate) fn with_attempts<R>(depth: usize, work: impl FnOnce() -> R) -> R {
    struct Restore(usize);
    impl Drop for Restore {
        fn drop(&mut self) {
            ATTEMPTS.with(|a| a.set(self.0));
        }
    }
    let _restore = Restore(ATTEMPTS.with(Cell::get));
    ATTEMPTS.with(|a| a.set(depth));
    work()
}

/// Whether an attempt of [`read_in_turn`](crate::k_stats::read_in_turn) is open on this thread.
fn in_attempt() -> bool {
    attempt_depth() > 0
}

/// How many attempts of [`read_in_turn`](crate::k_stats::read_in_turn) are open on this thread.
pub(crate) fn attempt_depth() -> usize {
    ATTEMPTS.with(Cell::get)
}

/// **Hands `escalations` to the innermost open frame, inside an attempt
/// only**: [`check_unlogged`](crate::k_stats::check_unlogged)'s reading, which reaches no frame of
/// the caller's outside an attempt of the reader door. A frame that
/// keeps nothing ([`unlogged`]'s) keeps none of them either.
pub(crate) fn hand_on_in_attempt(escalations: Vec<Escalation>) {
    if in_attempt() {
        FRAMES.with(|f| {
            if let Some(top) = f.borrow_mut().last_mut()
                && top.keep != Keep::Nothing
            {
                top.recorded.escalations.extend(escalations);
            }
        });
    }
}

/// **`work` recorded as `role`, for a reader that states its use of an
/// outcome as a value**: a [`checking`] scope for [`Role::Check`], and
/// the caller's own scope unchanged for [`Role::Choice`], so a check
/// stays a check (`geom_brep::edge_wedge_over_as`'s side).
pub fn recorded_as<R>(role: Role, work: impl FnOnce() -> R) -> R {
    match role {
        Role::Check => checking(work),
        Role::Choice => work(),
    }
}

/// **A parallel map over work that records decisions, the one home of
/// a recorded parallel map**: `run` over each item on rayon's workers,
/// the results in the items' order, each job recorded in the role of the
/// thread that maps. A rayon worker blocked inside a check-scoped
/// `collect` steals other work from the pool meanwhile, so the thread a
/// job runs on can be in any role; the job's own decisions are its
/// spawner's, so the job SETS that role, never combines it with the
/// running thread's (`scope_roles::a_stolen_job_runs_in_its_spawners_role`).
///
/// Frames are the caller's to keep, as for any map: a job that records
/// wraps its work in [`detached`] ([`map_detached`]) or opens its own
/// bracket. `scripts/gates/parallel-maps-carry-the-role.sh` refuses a
/// rayon map anywhere else in the workspace's sources.
pub fn par_map<P, R>(items: P, run: impl Fn(P::Item) -> R + Send + Sync) -> Vec<R>
where
    P: rayon::iter::IntoParallelIterator,
    P::Iter: rayon::iter::IndexedParallelIterator,
    R: Send,
{
    use rayon::prelude::*;
    let role = current_role();
    let attempts = attempt_depth();
    #[cfg(feature = "test-support")]
    let watches = Watches::current();
    items
        .into_par_iter()
        .map(|item| {
            #[cfg(feature = "test-support")]
            let _carried = watches.carry();
            with_attempts(attempts, || with_role(role, || run(item)))
        })
        .collect()
}

/// **Records `sign` under `name` as a verdict of this thread's role**,
/// for an answer its caller builds from that is a function of decisions
/// the funnel recorded as checks, so that no verdict states it
/// (`geom_brep`'s within-band reading). Inside a check scope it is a
/// check like the rest. [`read_in_turn`](crate::k_stats::read_in_turn) records its answer the same
/// way: `topo`'s side reader runs its rays and its volume as checks,
/// and the door records which side they read in the caller's role.
///
/// Nothing is classified here and no margin is read, so no escalation
/// and no K sample is recorded: the decisions the answer was read off
/// carry those. The caller owes the argument that the answer is not
/// stated by any verdict it recorded otherwise; a second record of a
/// decided sign would read as two choices.
pub fn answered(name: impl Names, sign: Sign) {
    record_verdict(Verdict {
        predicate: name.predicate(),
        sign,
        role: current_role(),
    });
}

/// **Marks the candidates one pruning query handed on**, in the order
/// it handed them, then the query's end ([`Mark`]): for an enumeration
/// that steers which decisions are taken next and decides nothing
/// itself (`bvh`'s box queries). Two runs whose decisions read alike
/// after queries that handed on different candidates are not on one
/// path, and the marks are what shows it (`editor_core::resolve`'s first
/// turn reads them). Nothing where no frame is open.
pub fn mark_candidates(site: QuerySite, items: impl IntoIterator<Item = usize>) {
    FRAMES.with(|f| {
        if let Some(top) = f
            .borrow_mut()
            .last_mut()
            .filter(|top| top.keep == Keep::All)
        {
            let role = current_role();
            let before = top.recorded.verdicts.len();
            let mark = |item| Mark {
                before,
                site: site.0,
                item,
                role,
            };
            top.recorded.marks.extend(
                items
                    .into_iter()
                    .map(|i| mark(MarkItem::Candidate(u32::try_from(i).unwrap_or(u32::MAX)))),
            );
            top.recorded.marks.push(mark(MarkItem::End));
        }
    });
}

/// **Marks the outcome of one unlogged test that steers what is decided
/// next**, and hands it back: a box test written at its call site (a
/// hull overlap that skips a pair) or an unlogged threshold (the blend
/// reach's `sure`), which decides nothing a verdict states. One [`Mark`]
/// per test, [`MarkItem::Outcome`] holding the test's own answer (what
/// `true` means is the site's, as a predicate's sign is), so two runs
/// whose tests answered differently part there ([`mark_candidates`] for
/// a query that hands on a list). Nothing where no frame is open.
pub fn mark_outcome(site: TestSite, outcome: bool) -> bool {
    FRAMES.with(|f| {
        if let Some(top) = f
            .borrow_mut()
            .last_mut()
            .filter(|top| top.keep == Keep::All)
        {
            let before = top.recorded.verdicts.len();
            top.recorded.marks.push(Mark {
                before,
                site: site.0,
                item: MarkItem::Outcome(outcome),
                role: current_role(),
            });
        }
    });
    outcome
}

/// The role a decision taken now is recorded in ([`checking`]); the
/// symbolic recorder tags its decisions with it
/// (`sym::revalue::Decision::role`).
pub(crate) fn current_role() -> Role {
    ROLE.with(Cell::get)
}

/// Counts one classification on the innermost open frame
/// ([`Frame::decisions`]); nothing where no frame is open.
pub(crate) fn count_decision() {
    add_decisions(1);
}

/// Adds `n` decisions to the innermost open frame's count; nothing where
/// no frame is open.
fn add_decisions(n: u64) {
    if n == 0 {
        return;
    }
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.decisions = top.decisions.saturating_add(n);
        }
    });
}

/// **How many decisions the innermost open frame has counted so far**:
/// every classification through the funnel taken under it, those of the
/// frames nested in it that have closed, and those of the [`detached`]
/// runs spliced into it, or dropped unspliced on this thread ([`Detached`]'s
/// drop). `0` where no frame is open. A walk reads it to price its work
/// in one unit, whatever the frame keeps (`topo`'s clearance walk,
/// `Budgets::max_decisions`).
///
/// **One count is scheduling-dependent.** A rayon job a worker steals
/// while it is blocked in a join inside a frame of its own runs on that
/// worker's stack, so a bracket the job opens and closes there adds its
/// count to the worker's frame, not to the frame of the thread that
/// spawned the job. Which frame a stolen job's bracket charges depends
/// on the schedule. Nothing reads the count on a worker's frame today
/// (`work/embedgate/a-stolen-jobs-bracket-adds-its-decision-count-to-the-worker-frame-it-runs-under.md`).
#[must_use]
pub fn decisions() -> u64 {
    FRAMES.with(|f| f.borrow().last().map_or(0, |top| top.decisions))
}

/// One open bracket's frame: what it has recorded, how many decisions
/// were taken under it, and the id its guard holds.
struct Frame {
    id: u64,
    /// What it keeps ([`Keep`]).
    keep: Keep,
    recorded: Recorded,
    /// **The decisions taken under this frame** ([`decisions`]): every
    /// classification through the funnel while it is the innermost frame,
    /// whatever it keeps, and every nested frame's count as that frame
    /// closes or its [`detached`] recording is spliced here. A count of
    /// work, not a record: it is never replayed ([`relog`]), and it is kept
    /// by a frame that keeps nothing.
    decisions: u64,
}

impl Frame {
    /// Takes `other` onto this frame, as much of it as the frame keeps.
    fn take(&mut self, other: &Recorded) {
        match self.keep {
            Keep::All => self.recorded.extend(other),
            Keep::Escalations => self
                .recorded
                .escalations
                .extend_from_slice(&other.escalations),
            Keep::Nothing => {}
        }
    }
}

/// Pushes one definite decision onto the innermost open frame — the
/// only write to the verdict channel. With no frame open the verdict is
/// recorded nowhere, which is what a decision outside every bracket is;
/// under a frame that keeps less than everything ([`Keep`]: an
/// [`unlogged`] scope's) it is recorded nowhere too.
pub(crate) fn record_verdict(verdict: Verdict) {
    FRAMES.with(|f| {
        if let Some(top) = f
            .borrow_mut()
            .last_mut()
            .filter(|top| top.keep == Keep::All)
        {
            top.recorded.verdicts.push(verdict);
        }
    });
}

/// Pushes one indeterminate outcome onto the innermost open frame and
/// hands it back — **the only place this channel is MINTED**, so an
/// escalation that reaches a caller from inside a bracket is on that
/// bracket's log by construction rather than by each producer
/// remembering to log it. The minters are `k_stats`'s `classify`, for the
/// funnel's own escalation; `mint_rejection` / [`gate_measured`](crate::k_stats::gate_measured), for
/// the requirement a predicate puts on an answer the funnel gave
/// definitely; [`straddle`](crate::k_stats::straddle), for two decided bounds on one quantity
/// that straddle the band; and [`read_in_turn`](crate::k_stats::read_in_turn), for a question no
/// attempt answered.
///
/// It is not the only place the channel is WRITTEN: [`splice`] extends
/// it with a [`detached`] run's escalations, which this function minted
/// on the same thread into that run's own frame. One mint, two writers.
/// ([`splice_superseded`] is not a third: it is the splice that leaves
/// this channel out.)
///
/// With no frame open the escalation is recorded nowhere and only
/// returned — the same posture every other decision has outside a
/// bracket (module docs).
pub(crate) fn record_escalation(source: Indeterminate) -> Indeterminate {
    FRAMES.with(|f| {
        if let Some(top) = f
            .borrow_mut()
            .last_mut()
            .filter(|top| top.keep != Keep::Nothing)
        {
            top.recorded.escalations.push(Escalation { source });
        }
    });
    source
}

/// **Runs `work` under a frame of its own and discards what the frame
/// recorded** — the door for readings that decide nothing a census must
/// see. Every decision `work` takes classifies through the one body, so
/// its K samples reach the installed sink under their own predicate
/// names; its verdicts and escalations reach no frame: the scope's frame
/// keeps nothing ([`Keep::Nothing`]), so they are dropped as they are
/// taken, and the caller's frame receives neither.
///
/// The log is the verdict-diff engine's (the witness's certification
/// verdicts against the leaf's, row for row) and the subdivision
/// driver's (an escalation is its cue to refine). A reading belongs
/// here when logging it would mislead one of them: it would put rows in
/// one lane's vector that the other lane cannot have, or hand the driver
/// a cue that refining cannot answer. Whether an outcome can change what
/// the caller certifies is not the test: F20's cross-check refuses a
/// certificate on a bad sample, and is read here for the vectors'
/// parity.
///
/// `ledger_row` is the obligation [`decide_flagged`](crate::k_stats::decide_flagged) carries: the audit
/// row in `docs/predicate-dimension-audit.md` that argues why the
/// readings are taken outside the log.
pub fn unlogged<R>(ledger_row: &'static str, work: impl FnOnce() -> R) -> R {
    let scope = Bracket::keeping(Keep::Nothing);
    #[cfg(feature = "sym-revalue-testing")]
    let out = crate::sym::revalue::unlogged_as(ledger_row, work);
    #[cfg(not(feature = "sym-revalue-testing"))]
    let out = {
        let _ = ledger_row;
        work()
    };
    drop(scope.finish());
    out
}

/// [`unlogged`] keeping the escalations its frame records, which reach
/// no frame of the caller's: [`check_unlogged`](crate::k_stats::check_unlogged)'s one body, which
/// hands them on inside an attempt of the reader door
/// ([`hand_on_in_attempt`]). Its frame keeps nothing else, as
/// [`unlogged`]'s keeps nothing.
pub(crate) fn unlogged_escalations<R>(
    ledger_row: &'static str,
    work: impl FnOnce() -> R,
) -> (R, Vec<Escalation>) {
    let _ = ledger_row;
    let scope = Bracket::keeping(Keep::Escalations);
    let out = work();
    (out, scope.finish().escalations)
}

/// **Runs `work` with its verdicts and marks held off the log, and its
/// escalations forwarded where its outcome is a refusal** — [`unlogged`]
/// for a reading whose ROUTE is the scalar's but whose undecided outcome
/// is the node's. The verdicts would part the two lanes' vectors (rows
/// one lane has and the other cannot). An escalation is the subdivision
/// driver's cue to refine, or wholly in the band a sliver it names:
/// where `refused` says the outcome is a refusal, the outcome rests on
/// the scope's escalations and they reach this thread's open frame, so
/// the node does not read as one that decided; where it says the work
/// decided, they were superseded by that decision, as
/// [`splice_superseded`] argues, and go with the verdicts. K samples
/// reach the installed sink as under [`unlogged`].
///
/// **The caller owes that argument at its own site**, as
/// [`splice_superseded`]'s caller does: this door cannot tell a
/// superseded escalation from a live one, so a reading that defaults on
/// an escalation and still reports a decided outcome has it dropped
/// here, and the node reads, to the driver, as one that decided.
///
/// `ledger_row` is the audit row in `docs/predicate-dimension-audit.md`
/// that argues why the verdicts are taken outside the log.
pub fn unlogged_but_escalations<R>(
    ledger_row: &'static str,
    work: impl FnOnce() -> R,
    refused: impl FnOnce(&R) -> bool,
) -> R {
    let _ = ledger_row;
    let scope = Bracket::keeping(Keep::Escalations);
    let out = work();
    let recorded = scope.finish();
    if refused(&out) {
        relog(&Recorded {
            verdicts: Vec::new(),
            escalations: recorded.escalations,
            marks: Vec::new(),
        });
    }
    out
}

/// One recorded predicate decision: the funnel's static name, the
/// definite sign it classified to, and what the decision does where it
/// was taken. Scalar-independent by construction (the N4 invariant's
/// currency: same verdicts ⇒ same names at f64 AND Interval);
/// float-free, so verdict vectors compare exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    /// The predicate that decided (the funnel's static name).
    pub predicate: Predicate,
    /// The definite sign it returned.
    pub sign: Sign,
    /// Whether its sign could change what the node builds or only
    /// whether it refuses ([`Role`], stamped from [`checking`]).
    pub role: Role,
}

/// One recorded indeterminate outcome: the funnel's static name and
/// the [`Indeterminate`] the predicate produced, in the frame beside
/// the verdicts and in the same decision order. What a consumer reads
/// to answer "did any predicate here escalate, and on what margin"
/// without matching on whichever op error enum carried the escalation
/// out of the op.
///
/// The predicate's name rides `source.predicate`: the funnel attaches
/// the name it was called with before recording, so on a recorded
/// escalation it is always present ([`Escalation::predicate`] reads
/// it), and a second copy beside it would be a second thing to keep
/// equal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Escalation {
    /// The indeterminate outcome, with the funnel's name attached.
    pub source: Indeterminate,
}

impl Escalation {
    /// The predicate that escalated (the funnel's static name, the same
    /// key [`Verdict::predicate`] carries). `classify` attaches it
    /// before recording, so the fallback is unreachable through the
    /// funnel and exists only because the field is an `Option`.
    #[must_use]
    pub fn predicate(&self) -> Predicate {
        self.source.predicate.unwrap_or(crate::UNNAMED_PREDICATE)
    }
}

/// **One candidate an enumeration examined** ([`mark_candidates`]): a sign-less
/// record of which item a pruning query handed on, so that a reader of
/// the log can tell two runs that examined the same candidates from two
/// whose pruning differed while their decisions read alike. It decides
/// nothing, so it is no [`Verdict`]: it rides beside them, keyed to its
/// place among them ([`Mark::before`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark {
    /// How many verdicts its frame held when it was recorded: it stands
    /// before the verdict at that index.
    pub before: usize,
    /// The query or test that wrote it ([`Site`]).
    pub site: Site,
    /// What it records ([`MarkItem`]).
    pub item: MarkItem,
    /// The role of the decisions the candidate feeds ([`checking`]).
    pub role: Role,
}

/// **Where a mark is written**: one query or one test, at the one call
/// that asks it, so two callers of one door are two sites. `name` is
/// routing, as a predicate's static name is; `words` say what is asked,
/// for a sentence. Built through [`QuerySite`] or [`TestSite`], which
/// set `kind` and are what the two mark doors take, so no mark is
/// written without words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    /// The static name (routing).
    pub name: &'static str,
    /// What the site asks: for a query, a noun phrase naming what it
    /// searches for ("the faces whose boxes overlap the edge's box");
    /// for a test, the clause it answers ("a cell is surely clear of
    /// the band").
    pub words: &'static str,
    /// Which door writes it.
    pub kind: SiteKind,
}

/// The door a [`Site`] writes through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiteKind {
    /// A query that hands on a list ([`mark_candidates`]).
    Query,
    /// A test that answers yes or no ([`mark_outcome`]).
    Test,
}

/// **A query's [`Site`]**, the argument [`mark_candidates`] takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuerySite(Site);

impl QuerySite {
    /// The site `name`, searching for `words` (a noun phrase).
    #[must_use]
    pub const fn new(name: &'static str, words: &'static str) -> Self {
        Self(Site {
            name,
            words,
            kind: SiteKind::Query,
        })
    }

    /// The site.
    #[must_use]
    pub const fn site(self) -> Site {
        self.0
    }
}

/// **A test's [`Site`]**, the argument [`mark_outcome`] takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestSite(Site);

impl TestSite {
    /// The site `name`, answering whether `words` (a clause).
    #[must_use]
    pub const fn new(name: &'static str, words: &'static str) -> Self {
        Self(Site {
            name,
            words,
            kind: SiteKind::Test,
        })
    }

    /// The site.
    #[must_use]
    pub const fn site(self) -> Site {
        self.0
    }
}

/// **What one [`Mark`] records**, by the kind of door that wrote it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkItem {
    /// A candidate a query handed on, by the query's own index
    /// ([`mark_candidates`]).
    Candidate(u32),
    /// The end of one query's candidates ([`mark_candidates`]).
    End,
    /// One unlogged test's answer ([`mark_outcome`]).
    Outcome(bool),
}

/// Everything one [`Bracket`] recorded: both channels of its frame, in
/// decision order, and the candidates its enumerations examined among
/// them. Empty by default, which is also what an empty frame is.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recorded {
    /// The definite decisions, in decision order.
    pub verdicts: Vec<Verdict>,
    /// The indeterminate outcomes, in decision order.
    pub escalations: Vec<Escalation>,
    /// The candidates examined, each placed among the verdicts
    /// ([`Mark::before`]).
    pub marks: Vec<Mark>,
}

impl Recorded {
    /// Appends `other`'s channels after this record's, its marks placed
    /// after this record's verdicts.
    pub fn extend(&mut self, other: &Self) {
        let offset = self.verdicts.len();
        self.marks.extend(other.marks.iter().map(|m| Mark {
            before: m.before + offset,
            ..*m
        }));
        self.verdicts.extend_from_slice(&other.verdicts);
        self.escalations.extend_from_slice(&other.escalations);
    }
}

/// The verdict-log bracket: a guard whose lifetime IS one frame on
/// this thread's stack (module docs). [`Bracket::open`] pushes the
/// frame; [`Bracket::finish`] pops it and returns what it recorded;
/// dropping the guard pops it too, by any path including a panic
/// unwinding through the bracketed code. Frames nest — a bracket
/// opened inside another records into its own frame and leaves the
/// outer one untouched.
///
/// `!Send` by construction (the `*const ()` phantom): a bracket closes
/// the frame on the thread that opened it, and the compiler refuses to
/// move it anywhere else — E0277, `Bracket` cannot be sent between
/// threads safely:
///
/// ```compile_fail,E0277
/// let bracket = geom_core::scope::Bracket::open();
/// std::thread::spawn(move || drop(bracket));
/// ```
///
/// The legal twin, differing in one respect — the same value held on
/// the spawning thread while another thread runs — compiles, which is
/// what makes the block above a pin on the `Send` bound rather than on
/// some other error (stable rustdoc does not verify the error code):
///
/// ```
/// let bracket = geom_core::scope::Bracket::open();
/// std::thread::scope(|s| {
///     s.spawn(|| ());
/// });
/// drop(bracket.finish());
/// ```
#[must_use = "a bracket records only while it is held; bind it, then `finish` it"]
#[derive(Debug)]
pub struct Bracket {
    /// The index of this bracket's frame on the stack.
    depth: usize,
    /// The frame's per-thread unique id — what the close compares, so
    /// a bracket only ever pops its own frame.
    id: u64,
    _confined: PhantomData<*const ()>,
}

impl Bracket {
    /// Opens a fresh, empty frame on this thread's stack. Every
    /// decision classified through the funnel from now until the
    /// bracket is finished or dropped (and outside any inner bracket)
    /// lands in it.
    pub fn open() -> Self {
        Self::keeping(Keep::All)
    }

    /// [`Self::open`] with a frame that keeps `keep` ([`Keep`]).
    fn keeping(keep: Keep) -> Self {
        let id = NEXT_FRAME_ID.with(|n| {
            let id = n.get();
            n.set(id.wrapping_add(1));
            id
        });
        let depth = FRAMES.with(|f| {
            let mut frames = f.borrow_mut();
            frames.push(Frame {
                id,
                keep,
                recorded: Recorded::default(),
                decisions: 0,
            });
            frames.len() - 1
        });
        Self {
            depth,
            id,
            _confined: PhantomData,
        }
    }

    /// Closes the frame and returns everything it recorded. Consumes
    /// the bracket, so a frame is popped exactly once.
    pub fn finish(self) -> Recorded {
        let (recorded, decisions) = self.close();
        add_decisions(decisions);
        recorded
    }

    /// Closes the frame and hands back its record and its count, the
    /// count added nowhere: [`detached`]'s close, whose count travels
    /// with its recording to wherever it is spliced.
    fn close(self) -> (Recorded, u64) {
        // `Drop` would pop the frame a second time; skipping it is the
        // whole reason for the wrapper.
        let this = ManuallyDrop::new(self);
        pop_frame(this.depth, this.id)
    }
}

impl Drop for Bracket {
    /// A dropped bracket's record goes, and its count goes to the frame
    /// it was opened in, as [`Bracket::finish`]'s does.
    fn drop(&mut self) {
        let (_, decisions) = pop_frame(self.depth, self.id);
        add_decisions(decisions);
    }
}

/// Pops the frame a bracket opened at `depth` with id `id`.
///
/// In order — the frame is the innermost one — this is a plain pop.
/// Out of order it is DEFINED, the same in every profile (module
/// docs): the frame at `depth` is this bracket's exactly when its id
/// is `id`, in which case it is returned and every frame above it (an
/// inner bracket still open) is discarded with it; any other frame
/// there, or none, means this bracket's frame is already gone, and
/// nothing is popped — an empty record comes back and the stack is
/// untouched. A stale guard therefore never returns another bracket's
/// decisions, and never removes another bracket's frame.
fn pop_frame(depth: usize, id: u64) -> (Recorded, u64) {
    FRAMES.with(|f| {
        let mut frames = f.borrow_mut();
        if frames.get(depth).is_none_or(|frame| frame.id != id) {
            return (Recorded::default(), 0);
        }
        // An inner frame left open is discarded with this one, its count
        // folded in: the work was done under this frame.
        let inner: u64 = frames[depth + 1..].iter().map(|f| f.decisions).sum();
        frames.truncate(depth + 1);
        frames.pop().map_or((Recorded::default(), 0), |frame| {
            (frame.recorded, frame.decisions.saturating_add(inner))
        })
    })
}

/// **Everything one [`detached`] run recorded**, carried as a value so
/// it can cross a thread — the composing half of the funnel.
///
/// A recording is made on the thread that decides. A walk that runs its
/// units on rayon workers (D9 addendum idiom 1) therefore has its
/// recordings scattered one per worker, in whatever order the schedule
/// ran them; handing each unit's recording back as a value lets the
/// walk's sequential fold [`splice`] them into the caller's frame and
/// sink in ITS order, which is the order a serial walk would have
/// recorded them in.
///
/// The two channels ride together for the reason `classify` writes
/// them together: a consumer cannot take one and miss the other.
///
/// Neither `Clone` nor `Default`, deliberately, and `#[must_use]` on
/// the door that mints one: a recording silently dropped, or spliced
/// twice, is exactly the loss this type exists to close, so the type
/// refuses to make either cheap. A caller that genuinely wants a
/// recording read rather than spliced has [`Detached::recorded`].
#[derive(Debug)]
pub struct Detached {
    recorded: Recorded,
    /// The decisions the run took ([`decisions`]), added to the frame it
    /// is spliced into, or, where it is dropped unspliced, to the frame
    /// innermost on the thread that drops it ([`Drop`]).
    decisions: u64,
    #[cfg(feature = "probe")]
    samples: Vec<MarginSample>,
}

/// **A recording dropped unspliced still charges its work**: its record
/// goes, and its count is added to the innermost frame of the thread
/// that drops it, as a splice would have added it. A walk that stops
/// at its first refusal and drops the rest of its workers' recordings
/// (`topo::props`'s `run?`) is charged for what they decided.
impl Drop for Detached {
    fn drop(&mut self) {
        add_decisions(core::mem::take(&mut self.decisions));
    }
}

impl Detached {
    /// The verdict and escalation channels this run recorded, in
    /// decision order.
    #[must_use]
    pub fn recorded(&self) -> &Recorded {
        &self.recorded
    }

    /// The margin samples this run recorded, in decision order.
    #[cfg(feature = "probe")]
    #[must_use]
    pub fn samples(&self) -> &[MarginSample] {
        &self.samples
    }
}

/// Installs a fresh sample sink for the [`detached`] run and restores
/// the outer one when the guard goes — by any path, a panic unwinding
/// through the run included, so a detached run can never leave another
/// run's sink uninstalled.
#[cfg(feature = "probe")]
struct SinkSwap(Option<Vec<MarginSample>>);

#[cfg(feature = "probe")]
impl SinkSwap {
    fn install() -> Self {
        Self(SINK.with(|s| s.borrow_mut().replace(Vec::new())))
    }

    /// Takes what the run recorded; the outer sink goes back on drop.
    fn finish(self) -> Vec<MarginSample> {
        SINK.with(|s| s.borrow_mut().take()).unwrap_or_default()
    }
}

#[cfg(feature = "probe")]
impl Drop for SinkSwap {
    fn drop(&mut self) {
        SINK.with(|s| *s.borrow_mut() = self.0.take());
    }
}

/// **Runs `work` on THIS thread under a frame and a sink of its own**,
/// and hands back what it recorded beside its value.
///
/// The frame is a [`Bracket`], so everything the bracket contract says
/// holds here: the frame is this thread's innermost while `work` runs,
/// it is popped by every path including a panic, and an inner bracket
/// `work` opens nests inside it. The sink is swapped the same way under
/// `probe` — a run records into its own, and the outer one is back
/// before this call returns.
///
/// Nothing about this call is parallel; it is the half that makes a
/// parallel walk's recordings SURVIVE. The worker a face runs on has no
/// open frame and no installed sink of the caller's, so its decisions
/// would reach neither channel; under a detached frame they reach one
/// this call owns, and [`splice`] puts them where the caller's own
/// decisions went.
#[must_use = "a detached run's recording reaches no channel unless it is spliced"]
pub fn detached<R>(work: impl FnOnce() -> R) -> (R, Detached) {
    let bracket = Bracket::open();
    #[cfg(feature = "probe")]
    let sink = SinkSwap::install();
    let out = work();
    #[cfg(feature = "probe")]
    let samples = sink.finish();
    let (recorded, decisions) = bracket.close();
    (
        out,
        Detached {
            recorded,
            decisions,
            #[cfg(feature = "probe")]
            samples,
        },
    )
}

/// **A trial run whose every per-node record is dropped**: `work` framed
/// by [`detached`] (verdicts, escalations, marks and samples) and by
/// [`crate::sym::trial`] (the symbolic node state, its mints under a
/// scope of their own named by `words`, and the per-decision logs), and
/// all of it dropped on the way out. The one door for a run whose
/// decisions are not the node's: one frame for every record a node
/// carries, so a record added to the node later is framed here, or
/// missed in one place only.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a symbolic trial's run, kept or dropped as the trial decides"
)]
pub fn trial<R>(words: &[u64], work: impl FnOnce() -> R) -> R {
    crate::sym::trial(words, || {
        let (out, recorded) = detached(work);
        // The record is dropped; the work it took is not: its drop adds
        // its count where this thread's decisions go.
        drop(recorded);
        out
    })
}

/// **Appends a detached run's recording to this thread's open frame and
/// installed sink**, in the order the calls are made.
///
/// The composing half: a walk that decided its units on workers splices
/// their recordings back in ITS order — arena order for a face walk —
/// and the verdict log, the escalation log and the sample population
/// are then what a walk that decided the same units one at a time on
/// this thread would have produced, element for element.
///
/// No open frame, or no installed sink, and that channel is dropped —
/// which is what the serial walk does too: a decision taken outside any
/// bracket is recorded nowhere.
pub fn splice(recording: Detached) {
    splice_channels(recording, true);
}

/// **Splices a detached run's verdicts and samples, and not its
/// escalations** — for a reading whose indeterminate outcome a DEFINITE
/// outcome of the same op has superseded, so the escalation no longer
/// decides anything the op returns.
///
/// The escalation channel has two readers. `editor_core::eval`'s memo-hit
/// assert compares two runs of the same code, so it sees this door on
/// both sides. The one that acts on it, the subdivision driver, takes an
/// escalation on a node's log as the reason the node
/// did not decide: its enclosure is the cue to refine or, wholly in the
/// band, a terminal sliver NAMED by that predicate. That reading is
/// wrong for an escalation the op went on to overrule — a refusal
/// renamed by a definite reading, or a reading taken only to name a
/// refusal already made — because refining the box cannot change an
/// outcome the escalation never decided, and the sliver would name a
/// cause the op did not refuse for. What stays is everything the run
/// DECIDED: the verdicts, which the verdict-diff engine reads, and the
/// samples, which are the K stream. Neither moves across this door; only the escalation log does, and
/// it then carries the escalations the op's outcome rests on.
///
/// The caller owes the argument that the outcome is superseded, at its
/// own site: this door cannot tell a superseded escalation from a live
/// one, and an escalation dropped here that the outcome DID rest on
/// would read, to the driver, as a node that decided.
pub fn splice_superseded(recording: Detached) {
    splice_channels(recording, false);
}

/// **Appends a recording's channels to this thread's open frame**, for
/// a pass the caller does not run because it knows what that pass
/// decides: the frame then holds what running it would have recorded,
/// every verdict with the role it was recorded in.
///
/// The caller owes that knowledge at its own site, held by a row that
/// runs the pass and compares the two logs. No margin is measured, so
/// no sample reaches the sink.
///
/// **A value held with its derivation's record** ([`replay_or_derive`])
/// is one such caller: it relogs, in place of the one derivation it
/// stands for, that derivation's record as [`Replayable::here`] states it
/// in this scope. That is not the double splice [`Detached`] guards
/// against, which would move one recording onto a frame twice; a read
/// relogs once, exactly where deriving would have recorded. A derivation
/// that sampled is never replayed, so none stands for samples it leaves
/// out. Its row is geom-brep's `a_read_records_what_a_derivation_records`.
pub fn relog(recorded: &Recorded) {
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.take(recorded);
        }
    });
}

/// **A derivation's record, held with the scope it was taken in**, for a
/// value that stands for that derivation and replays it in its place
/// ([`replay_or_derive`]). What a derivation records is a function of the
/// derivation and of the scope around it, so a record is a derivation's in
/// another scope only where the two scopes record alike
/// ([`Replayable::here`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Replayable {
    recorded: Recorded,
    /// The role its verdicts and marks were stamped in ([`checking`]).
    taken_as: Role,
    /// Whether it was taken inside an attempt of
    /// [`read_in_turn`](crate::k_stats::read_in_turn), where
    /// [`check_unlogged`](crate::k_stats::check_unlogged) hands its
    /// escalation to the frame.
    in_attempt: bool,
    /// Whether the derivation left a sample.
    #[cfg(feature = "probe")]
    sampled: bool,
}

/// `work`, run under its own frame, its record spliced where this
/// thread's decisions go, and handed back with the scope it was taken in
/// for a holder to keep and replay in place of deriving again
/// ([`replay_or_derive`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a derivation's record, spliced and kept for a certificate to replay"
)]
pub fn run_replayable<R>(work: impl FnOnce() -> R) -> (R, Replayable) {
    let taken_as = current_role();
    let (out, recording) = detached(work);
    let record = Replayable {
        recorded: recording.recorded().clone(),
        taken_as,
        in_attempt: in_attempt(),
        #[cfg(feature = "probe")]
        sampled: !recording.samples().is_empty(),
    };
    splice(recording);
    (out, record)
}

impl<R> Got<R> {
    /// The value, held or derived.
    pub fn into_value(self) -> R {
        match self {
            Self::Held(value) | Self::Derived(value, _) => value,
        }
    }
}

impl Replayable {
    /// **This record as the derivation it stands for would record it
    /// here, where that is exact**, and `None` where it is not, so that a
    /// reader derives again. A replay is a derivation in its frame, where
    /// these hold:
    ///
    /// - **The role.** Verbatim in the role it was taken in, and every
    ///   verdict and mark a [`Role::Check`] inside a check scope, which
    ///   records every decision taken in it as a check. `None` in a
    ///   choice scope for a record taken in a check scope, whose own
    ///   checks a choice scope would not record as checks.
    /// - **An attempt.** `None` inside an attempt of
    ///   [`read_in_turn`](crate::k_stats::read_in_turn) for
    ///   a record taken outside one, and the reverse: an unlogged check
    ///   hands its escalation to the frame only inside one.
    /// - **What a replay cannot leave.** `None` for a derivation that
    ///   left a K sample, and while this thread keeps every decision of
    ///   the symbolic lane ([`crate::sym::decisions_listed`]): neither is
    ///   in the record.
    ///
    /// Three things differ and are not asked, since no record holds them:
    ///
    /// - **The symbolic session's counts** count work done
    ///   ([`crate::sym::SymCounts`]), and a replay is work not done.
    /// - **The open mint scope's ordinal.** A derivation that mints an
    ///   unknown ([`crate::sym::MintScope`]) advances it and a replay does
    ///   not, so what is minted after it bears another name. A name says
    ///   only which unknown is which, and no value held today carries one
    ///   out of its derivation.
    /// - **The watches** ([`margin_watch`](crate::k_stats::margin_watch), [`door_watch`](crate::k_stats::door_watch)) see a
    ///   derivation and no replay. They are instruments of test builds
    ///   that answer what was read, and nothing was.
    #[must_use]
    pub fn here(&self) -> Option<Recorded> {
        #[cfg(feature = "probe")]
        if self.sampled {
            return None;
        }
        if self.in_attempt != in_attempt() || crate::sym::decisions_listed() {
            return None;
        }
        match (current_role(), self.taken_as) {
            (now, then) if now == then => Some(self.recorded.clone()),
            (Role::Check, Role::Choice) => {
                let mut checks = self.recorded.clone();
                for v in &mut checks.verdicts {
                    v.role = Role::Check;
                }
                for m in &mut checks.marks {
                    m.role = Role::Check;
                }
                Some(checks)
            }
            _ => None,
        }
    }
}

/// What [`replay_or_derive`] gave.
#[derive(Debug)]
pub enum Got<R> {
    /// The held value, its derivation's record replayed.
    Held(R),
    /// A value derived here, and its record for the caller to keep beside
    /// it.
    Derived(R, Replayable),
}

/// **A value held from its derivation, or derived again where its record
/// is not exact here**: the door for a value kept with its derivation's
/// record.
///
/// *Not yet* the one door: three holders keep a raw [`Recorded`] and
/// [`relog`] it, asking nothing of the scope
/// (`work/boxfinish/three-holders-relog-a-kept-record-without-asking-whether-it-is-exact-here.md`).
///
/// Where nothing is `held`, or its record is not what deriving would
/// record in this scope ([`Replayable::here`]), `derive` runs under its
/// own decision frame ([`run_replayable`]), whose record is spliced where
/// the caller's decisions go and handed back with the value. Otherwise
/// the held value is returned and its derivation's record replayed in the
/// derivation's place ([`relog`]), so the frame holds exactly what
/// deriving it would have left.
///
/// The caller owes that the held value is one `derive` would return: it
/// compares what the derivation reads, or holds the inputs fixed. In every
/// test build (`cfg(test)` here, and `read-pins-testing` for the crates
/// that depend on this one) the door checks it: a held value is derived
/// again in a [`trial`]'s frame, so that a build with the check and one
/// without leave the same records, and the two must `agree` and record the
/// same decisions. A release build carries no such check.
///
/// # Panics
///
/// In a test build, where the value derived again does not agree with the
/// held one, or records other decisions.
#[cfg_attr(
    not(any(test, feature = "read-pins-testing")),
    allow(unused_variables, clippy::needless_pass_by_value)
)]
#[cfg_attr(
    any(test, feature = "read-pins-testing"),
    expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: a re-derivation checked against the held value; its decisions are discarded with its Sym logs"
    )
)]
pub fn replay_or_derive<R>(
    held: Option<(R, &Replayable)>,
    derive: impl FnOnce() -> R,
    agree: impl FnOnce(&R, &R) -> bool,
) -> Got<R> {
    let held = held.and_then(|(held, record)| record.here().map(|here| (held, here)));
    let Some((held, here)) = held else {
        let (derived, record) = run_replayable(derive);
        return Got::Derived(derived, record);
    };
    #[cfg(any(test, feature = "read-pins-testing"))]
    {
        let (again, recording) = crate::sym::trial(&[PIN], || detached(derive));
        let recorded = recording.recorded();
        // By text where not by value: a margin that is no number is not
        // equal to itself.
        assert!(
            *recorded == here || format!("{recorded:?}") == format!("{here:?}"),
            "a held value's record is not what deriving it again records: {} verdicts, {} \
             escalations and {} marks held, {}, {} and {} derived; first verdicts apart: {:?}",
            here.verdicts.len(),
            here.escalations.len(),
            here.marks.len(),
            recorded.verdicts.len(),
            recorded.escalations.len(),
            recorded.marks.len(),
            here.verdicts
                .iter()
                .zip(&recorded.verdicts)
                .find(|(a, b)| a != b)
        );
        assert!(
            agree(&held, &again),
            "a held value differs from the one derived again"
        );
    }
    relog(&here);
    Got::Held(held)
}

/// The mint scope of [`replay_or_derive`]'s check.
#[cfg(any(test, feature = "read-pins-testing"))]
const PIN: u64 = u64::from_be_bytes(*b"read pin");

/// The one body behind [`splice`] and [`splice_superseded`]: they differ
/// only in whether the escalation channel travels.
fn splice_channels(mut recording: Detached, escalations: bool) {
    let mut recorded = core::mem::take(&mut recording.recorded);
    #[cfg(feature = "probe")]
    let samples = core::mem::take(&mut recording.samples);
    // The recording's own drop adds its count to this thread's innermost
    // frame, the frame the channels below are taken onto.
    drop(recording);
    if !escalations {
        recorded.escalations.clear();
    }
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.take(&recorded);
        }
    });
    #[cfg(feature = "probe")]
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut() {
            sink.extend(samples);
        }
    });
}

/// **Idiom 1 over deciding units, one home**: one slot per item in the
/// caller's order, each item run on a rayon worker under a frame and a
/// sink of ITS OWN ([`detached`]), so the caller's sequential fold can
/// [`splice`] what it recorded back in whatever order the serial walk
/// would have recorded it. Results are written positionally and never
/// combined arithmetically, so the schedule cannot reach the bits.
///
/// Only the map is shared. The fold is the caller's, because the order
/// it splices in and what it does on a refusal are properties of the
/// walk, not of the map.
///
/// **A caller owes [`crate::sym::decisions_are_thread_portable`]
/// first**: a frame and a sink compose back, the symbolic session and
/// the shape report do not, so while either is installed the walk has
/// to be the serial one and this map must not be reached. The map
/// asserts it (a `debug_assert!`, and this workspace builds every
/// profile with debug assertions on), so a caller that skipped the test
/// panics here rather than recording a schedule-shaped answer.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: each parallel job's run, handed back for its caller to splice in order"
)]
pub fn map_detached<I: Sync, R: Send>(
    items: &[I],
    run: impl Fn(&I) -> R + Send + Sync,
) -> Vec<(R, Detached)> {
    debug_assert!(
        crate::sym::decisions_are_thread_portable(),
        "map_detached reached with a symbolic session or shape report installed: the caller \
         owes the serial walk here (`sym::decisions_are_thread_portable`)"
    );
    par_map(items, |item| detached(|| run(item)))
}

/// How many brackets are open on this thread — the tests' witness that
/// every path closes its frame.
#[cfg(test)]
fn open_frames() -> usize {
    FRAMES.with(|f| f.borrow().len())
}

/// The innermost frame's verdict, escalation and mark counts — the
/// tests' witness of what a frame keeps.
#[cfg(test)]
fn innermost_sizes() -> (usize, usize, usize) {
    FRAMES.with(|f| {
        f.borrow().last().map_or((0, 0, 0), |top| {
            (
                top.recorded.verdicts.len(),
                top.recorded.escalations.len(),
                top.recorded.marks.len(),
            )
        })
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::k_stats::*;
    #[cfg(feature = "probe")]
    use crate::predicate::Decide;
    use crate::predicate::{Band, Margin, Sign};
    use crate::tolerance::Tol;

    crate::decisions! {
        /// What this file's rows decide.
        enum ScopeAsked {
            Counted,
            EscScopeBand,
            EscScopeOk,
            InnerDetached,
            InnerOwn,
            RouteBefore,
            RouteEscalation,
            RouteVerdict,
            ScopeAfter,
            ScopeBefore,
            ScopeCheck,
            ScopeEscalation,
            ScopeSampleA,
            ScopeSampleB,
            ScopeVerdict,
            UnloggedLong,
            UnloggedWorker,
            VlogA,
            VlogAfter,
            VlogB,
            VlogBase,
            VlogBefore,
            VlogC,
            VlogD,
            VlogDOwn,
            VlogDecided,
            VlogE,
            VlogElsewhere,
            VlogEsc,
            VlogF,
            VlogG,
            VlogH,
            VlogHere,
            VlogI,
            VlogInnerEsc,
            VlogInnerOk,
            VlogJ,
            VlogK,
            VlogL,
            VlogLive,
            VlogM,
            VlogMine,
            VlogN,
            VlogO,
            VlogOnAWorker,
            VlogOuterEsc,
            VlogOuterOk,
            VlogP,
            VlogQ,
            VlogR,
            VlogSlot0,
            VlogSlot1,
            VlogStaleOwn,
            VlogSuperseded,
            VlogTheirs,
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn names(r: &Recorded) -> Vec<Predicate> {
        r.verdicts.iter().map(|v| v.predicate).collect()
    }

    #[test]
    fn verdict_log_records_definite_signs_in_decision_order() {
        let b = band();
        let bracket = Bracket::open();
        assert_eq!(
            decide(ScopeAsked::VlogA, Margin::of(1.0f64), b),
            Ok(Sign::Positive)
        );
        assert_eq!(
            decide(ScopeAsked::VlogB, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        assert_eq!(
            decide(ScopeAsked::VlogC, Margin::of(0.0f64), b),
            Ok(Sign::Zero)
        );
        let log = bracket.finish();
        assert_eq!(
            log.verdicts,
            vec![
                Verdict {
                    predicate: ScopeAsked::VlogA.erased(),
                    sign: Sign::Positive,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: ScopeAsked::VlogB.erased(),
                    sign: Sign::Negative,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: ScopeAsked::VlogC.erased(),
                    sign: Sign::Zero,
                    role: Role::Choice,
                },
            ]
        );
        assert!(log.escalations.is_empty());
    }

    /// An indeterminate outcome is not a verdict; it is an escalation,
    /// recorded in the same frame with the `Indeterminate` the
    /// predicate produced, so a consumer reads it without matching on
    /// whatever error the op wrapped it in. With no bracket open,
    /// nothing records anywhere.
    #[test]
    fn indeterminate_outcomes_are_escalations_and_nothing_records_outside_a_bracket() {
        let b = band();
        assert_eq!(open_frames(), 0);
        // No bracket: decisions record nothing, and the stack stays empty.
        assert_eq!(
            decide(ScopeAsked::VlogD, Margin::of(2.0f64), b),
            Ok(Sign::Positive)
        );
        assert_eq!(open_frames(), 0);
        let bracket = Bracket::open();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let escalated = decide(ScopeAsked::VlogE, Margin::of(mid), b).unwrap_err();
        assert_eq!(
            decide(ScopeAsked::VlogF, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        let log = bracket.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, ScopeAsked::VlogF.erased());
        assert_eq!(
            log.escalations,
            vec![Escalation {
                source: escalated.erased()
            }]
        );
        assert_eq!(log.escalations[0].predicate(), ScopeAsked::VlogE.erased());
        assert_eq!(
            log.escalations[0].source.predicate,
            Some(ScopeAsked::VlogE.erased())
        );
        assert_eq!(open_frames(), 0);
    }

    /// **The unlogged scope reaches neither channel of the caller's
    /// frame**: a verdict and an escalation taken inside it are gone,
    /// the decisions on either side of it are kept in order, and the
    /// scope's own frame is closed on the way out.
    #[test]
    fn an_unlogged_scope_discards_its_verdicts_and_escalations() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let bracket = Bracket::open();
        assert_eq!(
            decide(ScopeAsked::ScopeBefore, Margin::of(1.0f64), b),
            Ok(Sign::Positive)
        );
        let inside = unlogged("F41", || {
            assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
            (
                decide(ScopeAsked::ScopeVerdict, Margin::of(-1.0f64), b),
                decide(ScopeAsked::ScopeEscalation, Margin::of(mid), b).is_err(),
                check_unlogged(ScopeAsked::ScopeCheck, -1.0f64, b, "F41"),
            )
        });
        assert_eq!(
            inside,
            (Ok(Sign::Negative), true, Ok(Sign::Negative)),
            "the scope hands its readings back unchanged"
        );
        assert_eq!(
            decide(ScopeAsked::ScopeAfter, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        let log = bracket.finish();
        let names: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
        assert_eq!(
            names,
            [
                ScopeAsked::ScopeBefore.erased(),
                ScopeAsked::ScopeAfter.erased()
            ]
        );
        assert!(log.escalations.is_empty(), "{:?}", log.escalations);
        assert_eq!(open_frames(), 0);
    }

    /// **The route scope forwards a refusal's escalations and nothing
    /// else**: a verdict taken inside [`unlogged_but_escalations`] is
    /// gone either way, and its escalation reaches the caller's frame
    /// where the scope's outcome is a refusal and not where it decided.
    /// Red where the scope drops a refusal's escalations ([`unlogged`]'s
    /// rule), forwards a decision's, or keeps its verdicts.
    #[test]
    fn a_route_scope_forwards_a_refusals_escalations_and_drops_its_verdicts() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for refused in [true, false] {
            let bracket = Bracket::open();
            assert_eq!(
                decide(ScopeAsked::RouteBefore, Margin::of(1.0f64), b),
                Ok(Sign::Positive)
            );
            let inside = unlogged_but_escalations(
                "F54",
                || {
                    assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
                    (
                        decide(ScopeAsked::RouteVerdict, Margin::of(-1.0f64), b),
                        decide(ScopeAsked::RouteEscalation, Margin::of(mid), b).is_err(),
                    )
                },
                |_| refused,
            );
            assert_eq!(
                inside,
                (Ok(Sign::Negative), true),
                "the scope hands its readings back"
            );
            let log = bracket.finish();
            let names: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
            assert_eq!(
                names,
                [ScopeAsked::RouteBefore.erased()],
                "refused {refused}"
            );
            let escalated: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
            let want: &[Option<Predicate>] = if refused {
                &[Some(ScopeAsked::RouteEscalation.erased())]
            } else {
                &[]
            };
            assert_eq!(escalated, want, "refused {refused}");
            assert_eq!(open_frames(), 0);
        }
    }

    /// The K stream does not move across the scope: its samples reach
    /// the caller's sink under their own predicate names.
    #[cfg(feature = "probe")]
    #[test]
    fn an_unlogged_scope_keeps_every_sample_under_its_name() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        start_recording();
        unlogged("F41", || {
            let _ = decide(ScopeAsked::ScopeSampleA, Margin::of(Probe(1.0)), b);
            let _ = check_unlogged(ScopeAsked::ScopeSampleB, Probe(mid), b, "F41");
        });
        let got: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.predicate, s.margin))
            .collect();
        assert_eq!(
            got,
            [
                (ScopeAsked::ScopeSampleA.erased(), 1.0),
                (ScopeAsked::ScopeSampleB.erased(), mid)
            ]
        );
    }

    /// **The nesting row**: an inner bracket records into its own
    /// frame and leaves the outer one exactly as it was, and the outer
    /// frame receives only the decisions made outside the inner one.
    #[test]
    fn a_nested_bracket_records_its_own_frame_and_leaves_the_outer_untouched() {
        let b = band();
        let outer = Bracket::open();
        decide(ScopeAsked::VlogG, Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        assert_eq!(open_frames(), 2);
        decide(ScopeAsked::VlogH, Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide(ScopeAsked::VlogI, Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        assert_eq!(names(&inner_log), [ScopeAsked::VlogH.erased()]);
        assert_eq!(
            names(&outer_log),
            [ScopeAsked::VlogG.erased(), ScopeAsked::VlogI.erased()]
        );
        assert_eq!(open_frames(), 0);
    }

    /// A bracket dropped without `finish` still pops its frame: what it
    /// recorded is gone, and the frame beneath it is the innermost
    /// again.
    #[test]
    fn a_dropped_bracket_pops_its_frame() {
        let b = band();
        let outer = Bracket::open();
        {
            let _inner = Bracket::open();
            decide(ScopeAsked::VlogJ, Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 2);
        }
        assert_eq!(open_frames(), 1);
        decide(ScopeAsked::VlogK, Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, ScopeAsked::VlogK.erased());
        assert_eq!(open_frames(), 0);
    }

    /// A panic unwinding through a bracketed region pops the frame on
    /// the way out (the guard's `Drop` runs during unwinding), so the
    /// thread's stack is empty again once the panic is caught and the
    /// next bracket starts from a clean stack.
    #[test]
    fn a_panic_unwinding_through_a_bracket_pops_its_frame() {
        let b = band();
        let unwound = std::panic::catch_unwind(|| {
            let _bracket = Bracket::open();
            decide(ScopeAsked::VlogL, Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 1);
            panic!("unwinding through the bracket");
        });
        assert!(unwound.is_err());
        assert_eq!(open_frames(), 0);
        let after = Bracket::open();
        decide(ScopeAsked::VlogM, Margin::of(1.0f64), b).unwrap();
        let log = after.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, ScopeAsked::VlogM.erased());
    }

    /// **Out-of-order closes are defined, in every profile.** The outer
    /// bracket closed first takes its own frame and discards the open
    /// inner one's; the inner guard, closed later on a stack that no
    /// longer holds its frame, pops nothing and returns an empty record
    /// — it never takes the frame beneath.
    #[test]
    fn an_outer_bracket_closed_first_discards_the_inner_frame_and_the_inner_pops_nothing() {
        let b = band();
        let base = Bracket::open();
        decide(ScopeAsked::VlogBase, Margin::of(1.0f64), b).unwrap();
        let outer = Bracket::open();
        decide(ScopeAsked::VlogP, Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        decide(ScopeAsked::VlogQ, Margin::of(1.0f64), b).unwrap();
        let got_outer = outer.finish();
        assert_eq!(
            names(&got_outer),
            [ScopeAsked::VlogP.erased()],
            "the outer returns its own frame only"
        );
        assert_eq!(open_frames(), 1);
        decide(ScopeAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        let got_inner = inner.finish();
        assert_eq!(got_inner, Recorded::default(), "the inner stole a frame");
        assert_eq!(open_frames(), 1);
        assert_eq!(
            names(&base.finish()),
            [
                ScopeAsked::VlogBase.erased(),
                ScopeAsked::VlogAfter.erased()
            ]
        );
        assert_eq!(open_frames(), 0);
    }

    /// The same rule through `Drop`: dropping the outer guard while the
    /// inner is open truncates the inner away, and the inner finishes
    /// empty.
    #[test]
    fn dropping_the_outer_first_truncates_the_inner() {
        let b = band();
        let outer = Bracket::open();
        let inner = Bracket::open();
        decide(ScopeAsked::VlogR, Margin::of(1.0f64), b).unwrap();
        drop(outer);
        assert_eq!(open_frames(), 0);
        assert_eq!(inner.finish(), Recorded::default());
        assert_eq!(open_frames(), 0);
    }

    /// **A stale guard at a reused depth does not steal.** Close the
    /// outer first, then open two fresh brackets so the stale guard's
    /// depth is occupied again: the stale close finds a different frame
    /// id there, returns empty, and the fresh brackets keep their own
    /// decisions. The id, not the depth, is what a close compares.
    #[test]
    fn a_stale_guard_at_a_reused_depth_pops_nothing_and_the_later_bracket_keeps_its_decision() {
        let b = band();
        let a = Bracket::open();
        let stale = Bracket::open();
        decide(ScopeAsked::VlogStaleOwn, Margin::of(1.0f64), b).unwrap();
        let ra = a.finish();
        assert!(ra.verdicts.is_empty(), "the outer recorded nothing itself");
        let c = Bracket::open();
        let d = Bracket::open();
        decide(ScopeAsked::VlogDOwn, Margin::of(1.0f64), b).unwrap();
        assert_eq!(stale.finish(), Recorded::default());
        assert_eq!(open_frames(), 2, "the stale close moved the stack");
        assert_eq!(names(&d.finish()), [ScopeAsked::VlogDOwn.erased()]);
        assert!(names(&c.finish()).is_empty());
        assert_eq!(open_frames(), 0);
    }

    /// Escalations recorded in an inner frame stay there; the outer
    /// frame's escalation channel receives only its own.
    #[test]
    fn inner_escalations_do_not_leak_to_the_outer_frame() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let outer = Bracket::open();
        decide(ScopeAsked::VlogOuterEsc, Margin::of(mid), b).unwrap_err();
        let inner = Bracket::open();
        decide(ScopeAsked::VlogInnerEsc, Margin::of(mid), b).unwrap_err();
        decide(ScopeAsked::VlogInnerOk, Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide(ScopeAsked::VlogOuterOk, Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        let esc = |r: &Recorded| {
            r.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>()
        };
        assert_eq!(esc(&inner_log), [ScopeAsked::VlogInnerEsc.erased()]);
        assert_eq!(names(&inner_log), [ScopeAsked::VlogInnerOk.erased()]);
        assert_eq!(esc(&outer_log), [ScopeAsked::VlogOuterEsc.erased()]);
        assert_eq!(names(&outer_log), [ScopeAsked::VlogOuterOk.erased()]);
    }

    /// The guard cannot cross a thread (the `compile_fail` block on
    /// [`Bracket`]), but WORK can: a decision made on another thread
    /// while this thread holds a bracket lands in no frame at all, the
    /// stack being thread-local. This is the defect [`detached`] and
    /// [`splice`] exist to close — a walk that runs its units on rayon
    /// workers records nothing here unless each unit's recording is
    /// handed back as a value — and the row below is what that loss
    /// looks like with neither door used.
    #[test]
    fn work_on_another_thread_records_nowhere_while_this_thread_holds_a_bracket() {
        let b = band();
        let outer = Bracket::open();
        decide(ScopeAsked::VlogHere, Margin::of(1.0f64), b).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                decide(ScopeAsked::VlogElsewhere, Margin::of(1.0f64), b).unwrap();
            });
        });
        assert_eq!(names(&outer.finish()), [ScopeAsked::VlogHere.erased()]);
    }

    /// An untouched bracket finishes to the default record.
    #[test]
    fn an_untouched_bracket_finishes_default() {
        assert_eq!(Bracket::open().finish(), Recorded::default());
    }

    /// A second bracket opened beside the first is a NESTED one, not a
    /// replacement: the first keeps everything it recorded.
    #[test]
    fn opening_a_second_bracket_does_not_drop_the_first_frame() {
        let b = band();
        let first = Bracket::open();
        decide(ScopeAsked::VlogN, Margin::of(1.0f64), b).unwrap();
        let second = Bracket::open();
        decide(ScopeAsked::VlogO, Margin::of(1.0f64), b).unwrap();
        assert_eq!(second.finish().verdicts.len(), 1);
        let log = first.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, ScopeAsked::VlogN.erased());
    }
    /// **A detached run's recording survives the thread it was taken
    /// on** — the composing door's whole reason. The decision is made
    /// on another thread, where no frame of this one's stack exists;
    /// the recording comes back as a value and [`splice`] puts it in
    /// the caller's frame.
    #[test]
    fn a_detached_run_on_another_thread_splices_into_this_frame() {
        let b = band();
        let outer = Bracket::open();
        decide(ScopeAsked::VlogBefore, Margin::of(1.0f64), b).unwrap();
        let recording = std::thread::scope(|s| {
            s.spawn(|| detached(|| decide(ScopeAsked::VlogOnAWorker, Margin::of(1.0f64), b)).1)
                .join()
                .unwrap()
        });
        assert_eq!(
            names(recording.recorded()),
            [ScopeAsked::VlogOnAWorker.erased()],
            "the detached frame did not capture the worker's decision"
        );
        splice(recording);
        decide(ScopeAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        assert_eq!(
            names(&outer.finish()),
            [
                ScopeAsked::VlogBefore.erased(),
                ScopeAsked::VlogOnAWorker.erased(),
                ScopeAsked::VlogAfter.erased()
            ],
            "the spliced recording did not land in the caller's decision order"
        );
    }

    /// **An unlogged scope holds no log, however long its walk.** A
    /// hundred thousand decisions under [`unlogged`], definite and in
    /// band, with marks and a parallel map of detached runs spliced back,
    /// leave its frame empty all the way through. An outer bracket sees
    /// none of them, as before. Red where the scope's frame keeps what it
    /// drops (the at-rest gate on a near-tangent sliver ran its process
    /// out of memory that way:
    /// `work/embedgate/the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver.md`).
    #[test]
    fn an_unlogged_scope_holds_no_log_however_long_its_walk() {
        let b = band();
        let outer = Bracket::open();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let most = unlogged("F41", || {
            let mut most = (0, 0, 0);
            for i in 0..100_000_u32 {
                let _ = decide(
                    ScopeAsked::UnloggedLong,
                    Margin::of(if i % 7 == 0 { mid } else { 1.0f64 }),
                    b,
                );
                mark_outcome(
                    TestSite::new("unlogged_long_mark", "the test marks every other"),
                    i % 2 == 0,
                );
                if i % 10_000 == 0 {
                    for recording in map_detached(&[0_u32; 8], |_| {
                        decide(ScopeAsked::UnloggedWorker, Margin::of(1.0f64), b)
                    })
                    .into_iter()
                    .map(|(_, r)| r)
                    {
                        splice(recording);
                    }
                }
                let now = innermost_sizes();
                most = (most.0.max(now.0), most.1.max(now.1), most.2.max(now.2));
            }
            most
        });
        assert_eq!(most, (0, 0, 0), "the unlogged frame kept a record");
        assert!(
            outer.finish().verdicts.is_empty(),
            "the outer bracket saw the scope's verdicts"
        );
    }

    /// **Every frame counts the decisions taken under it, whatever it
    /// keeps**, and each count reaches the frame it was opened in once:
    /// a nested bracket's as it closes or is dropped, a detached run's as
    /// it is spliced (not before, so a run detached on this thread is not
    /// counted twice), a trial's though its record is dropped. A relog
    /// replays a record and takes no decision, so it counts none.
    #[test]
    fn a_frame_counts_its_decisions_whatever_it_keeps() {
        let b = band();
        let outer = Bracket::open();
        assert_eq!(decisions(), 0);
        let inside = unlogged("F41", || {
            for _ in 0..10 {
                let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
            }
            decisions()
        });
        assert_eq!(inside, 10, "an unlogged frame counts what it drops");
        assert_eq!(
            decisions(),
            10,
            "its count reaches the frame it was opened in"
        );
        {
            let _dropped = Bracket::open();
            let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
        }
        assert_eq!(decisions(), 11, "a dropped bracket's count arrives too");
        let (_, run) = detached(|| {
            let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
            let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            11,
            "a detached run's count waits for its splice"
        );
        splice(run);
        assert_eq!(decisions(), 13, "and arrives with it, once");
        for (_, run) in map_detached(&[0_u32; 4], |_| {
            decide(ScopeAsked::Counted, Margin::of(1.0f64), b)
        }) {
            splice(run);
        }
        assert_eq!(
            decisions(),
            17,
            "each worker's count arrives with its splice"
        );
        trial(&[1], || {
            let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            18,
            "a trial's record is dropped, its work counted"
        );
        let (_, unspliced) = detached(|| {
            let _ = decide(ScopeAsked::Counted, Margin::of(1.0f64), b);
        });
        assert_eq!(
            decisions(),
            18,
            "an unspliced run's count waits for its drop"
        );
        drop(unspliced);
        assert_eq!(decisions(), 19, "and its drop charges it here");
        let record = outer.finish();
        let again = Bracket::open();
        relog(&record);
        assert_eq!(decisions(), 0, "a relog takes no decision");
        drop(again.finish());
        assert_eq!(decisions(), 0, "no frame open, nothing counted");
    }

    /// **A bracket opened under an unlogged scope still records**, its
    /// detached runs too: a reader inside the scope reads its own log.
    #[test]
    fn a_bracket_inside_an_unlogged_scope_still_records() {
        let b = band();
        let got = unlogged("F41", || {
            let inner = Bracket::open();
            decide(ScopeAsked::InnerOwn, Margin::of(1.0f64), b).unwrap();
            splice(detached(|| decide(ScopeAsked::InnerDetached, Margin::of(1.0f64), b)).1);
            names(&inner.finish())
        });
        assert_eq!(
            got,
            [
                ScopeAsked::InnerOwn.erased(),
                ScopeAsked::InnerDetached.erased()
            ]
        );
    }

    /// **The escalations-only scope keeps its escalations, and no
    /// verdict**: refused, it relogs them to the outer frame.
    #[test]
    fn an_escalations_scope_keeps_escalations_alone() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let outer = Bracket::open();
        unlogged_but_escalations(
            "F41",
            || {
                for _ in 0..1_000 {
                    decide(ScopeAsked::EscScopeOk, Margin::of(1.0f64), b).unwrap();
                }
                let _ = decide(ScopeAsked::EscScopeBand, Margin::of(mid), b);
                let (v, e, m) = innermost_sizes();
                assert_eq!((v, e, m), (0, 1, 0), "the scope kept a verdict or a mark");
            },
            |()| true,
        );
        let got = outer.finish();
        assert!(got.verdicts.is_empty());
        assert_eq!(
            got.escalations.len(),
            1,
            "the refusal's escalation was relogged"
        );
    }

    /// The order is the SPLICER's, not the schedule's: recordings
    /// appended in the order the calls are made, whatever order they
    /// were taken in. This is what makes an arena-order fold over
    /// slots produce a serial walk's log.
    #[test]
    fn splice_appends_in_the_order_the_calls_are_made() {
        let b = band();
        let second = detached(|| decide(ScopeAsked::VlogSlot1, Margin::of(1.0f64), b)).1;
        let first = detached(|| decide(ScopeAsked::VlogSlot0, Margin::of(1.0f64), b)).1;
        let outer = Bracket::open();
        splice(first);
        splice(second);
        assert_eq!(
            names(&outer.finish()),
            [
                ScopeAsked::VlogSlot0.erased(),
                ScopeAsked::VlogSlot1.erased()
            ]
        );
    }

    /// A detached run does not touch the frame it was opened under:
    /// the caller's own decisions before and after are its own, and the
    /// detached ones reach it only through [`splice`].
    #[test]
    fn a_detached_run_leaves_the_open_frame_alone() {
        let b = band();
        let outer = Bracket::open();
        decide(ScopeAsked::VlogMine, Margin::of(1.0f64), b).unwrap();
        let (_, recording) = detached(|| decide(ScopeAsked::VlogTheirs, Margin::of(1.0f64), b));
        let log = outer.finish();
        assert_eq!(names(&log), [ScopeAsked::VlogMine.erased()]);
        assert_eq!(
            names(recording.recorded()),
            [ScopeAsked::VlogTheirs.erased()]
        );
    }

    /// Both channels travel: an indeterminate outcome taken inside a
    /// detached run splices back as an escalation, not as a dropped
    /// decision.
    #[test]
    fn a_detached_escalation_splices_as_an_escalation() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| decide(ScopeAsked::VlogEsc, Margin::of(mid), b));
        let outer = Bracket::open();
        splice(recording);
        let log = outer.finish();
        assert!(log.verdicts.is_empty(), "an escalation recorded a verdict");
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            [ScopeAsked::VlogEsc.erased()]
        );
    }

    /// **A superseded splice carries the verdicts and not the
    /// escalations**, in the caller's decision order: the verdict
    /// populations are what [`splice`] would have produced, and the
    /// escalation log is what it would have produced less this run's.
    #[test]
    fn a_superseded_splice_drops_only_the_escalations() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| {
            let _ = decide(ScopeAsked::VlogSuperseded, Margin::of(mid), b);
            decide(ScopeAsked::VlogDecided, Margin::of(1.0f64), b).unwrap();
        });
        let outer = Bracket::open();
        let _ = decide(ScopeAsked::VlogLive, Margin::of(mid), b);
        splice_superseded(recording);
        decide(ScopeAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(
            names(&log),
            [
                ScopeAsked::VlogDecided.erased(),
                ScopeAsked::VlogAfter.erased()
            ]
        );
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            [ScopeAsked::VlogLive.erased()],
            "the superseded escalation reached the frame, or the live one left it"
        );
    }

    /// The K stream does not move across a superseded splice: its
    /// samples, the escalated one included, reach the caller's sink.
    #[cfg(feature = "probe")]
    #[test]
    fn a_superseded_splice_keeps_every_sample() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| {
            let _ = Probe(mid).sign_within(b);
            let _ = Probe(1.0).sign_within(b);
        });
        start_recording();
        splice_superseded(recording);
        let got: Vec<f64> = take_samples().iter().map(|s| s.margin).collect();
        assert_eq!(got, [mid, 1.0], "a superseded splice lost a sample");
    }

    /// A sample reads its sign alone exactly where it was decided at
    /// `Band::least()`; at the run's linear band its margin has a scale.
    #[cfg(feature = "probe")]
    #[test]
    fn a_sample_decided_at_the_least_band_reads_sign_only() {
        start_recording();
        let _ = Probe(0.5).sign_within(Band::least());
        let _ = Probe(0.5).sign_within(band());
        let got: Vec<bool> = take_samples()
            .iter()
            .map(MarginSample::reads_sign_only)
            .collect();
        assert_eq!(
            got,
            [true, false],
            "the least band and the linear band, in order"
        );
    }

    /// **The sample population does not shrink**: a detached run's
    /// samples reach the caller's sink, and the outer sink is back in
    /// place while the run is going on — a run cannot record into it.
    #[cfg(feature = "probe")]
    #[test]
    fn a_detached_run_splices_its_samples_into_the_callers_sink() {
        let b = band();
        let (_, recording) = detached(|| Probe(1.0).sign_within(b));
        assert_eq!(
            recording.samples().len(),
            1,
            "the detached sink took no sample"
        );
        start_recording();
        let _ = Probe(2.0).sign_within(b);
        splice(recording);
        let _ = Probe(3.0).sign_within(b);
        let got: Vec<f64> = take_samples().iter().map(|s| s.margin).collect();
        assert_eq!(
            got,
            [2.0, 1.0, 3.0],
            "the spliced samples did not land in the caller's order"
        );
    }

    /// A detached run taken with no sink installed on the caller's
    /// thread still records its own samples — which is the worker's
    /// case exactly.
    #[cfg(feature = "probe")]
    #[test]
    fn a_detached_run_records_samples_with_no_outer_sink() {
        let b = band();
        assert!(take_samples().is_empty(), "a sink was left installed");
        let (_, recording) = detached(|| Probe(7.0).sign_within(b));
        assert_eq!(recording.samples().len(), 1);
        assert!(
            take_samples().is_empty(),
            "the detached sink was left installed on the caller"
        );
    }

    crate::decisions! {
        /// What the replay rows' derivations read.
        enum ReplayRow {
            /// A margin.
            Read,
            /// The question an attempt answers.
            Asked,
        }
    }

    /// A derivation that decides, escalates and marks.
    fn derivation() -> u32 {
        let _ = decide(ReplayRow::Read, Margin::of(1.0), band());
        mark_candidates(QuerySite::new("replay_row", "a row's own query"), [3, 5]);
        let _ = decide(ReplayRow::Read, Margin::of(-1.0), band());
        let _ = decide(ReplayRow::Read, Margin::of(f64::NAN), band());
        7
    }

    fn replayed(held: &Replayable, derive: impl FnOnce() -> u32) -> (Got<u32>, Recorded) {
        let bracket = Bracket::open();
        let got = replay_or_derive(Some((7, held)), derive, |a, b| a == b);
        (got, bracket.finish())
    }

    /// **A replay leaves what deriving would**: every verdict, escalation
    /// and mark in its place, stamped as this scope would stamp it. Red
    /// where a channel is not replayed.
    #[test]
    fn a_held_value_replays_every_channel() {
        let bracket = Bracket::open();
        let (_, record) = run_replayable(derivation);
        let first = bracket.finish();
        assert_eq!(first.verdicts.len(), 2, "the premise");
        assert_eq!(first.escalations.len(), 1, "the premise");
        assert_eq!(first.marks.len(), 3, "the premise");
        let text = |r: &Recorded| format!("{r:?}");
        let (got, again) = replayed(&record, derivation);
        assert!(matches!(got, Got::Held(7)));
        assert_eq!(text(&again), text(&first));

        let (got, checked) = checking(|| replayed(&record, derivation));
        assert!(matches!(got, Got::Held(7)));
        let bracket = Bracket::open();
        checking(derivation);
        assert_eq!(text(&checked), text(&bracket.finish()));
    }

    /// **A held value is derived again where a replay is not what deriving
    /// would leave here**: in a choice scope for a record taken in a check
    /// scope, on either side of an attempt, and while the thread keeps
    /// every decision of the symbolic lane.
    #[test]
    fn a_held_value_is_derived_again_where_its_record_is_not_exact() {
        let in_an_attempt = |work: &mut dyn FnMut()| {
            let _ = read_in_turn(ReplayRow::Asked, [()], |()| {
                work();
                Ok::<_, ()>(Ok::<_, Ended<()>>(Sign::Positive))
            });
        };
        let derived = |held: &Replayable| matches!(replayed(held, derivation).0, Got::Derived(..));

        let (_, outside) = run_replayable(derivation);
        assert!(!derived(&outside), "the premise");
        let (_, checked) = checking(|| run_replayable(derivation));
        assert!(derived(&checked));
        assert!(!checking(|| derived(&checked)));

        let mut inside = Replayable::default();
        in_an_attempt(&mut || {
            inside = run_replayable(derivation).1;
            assert!(derived(&outside));
            assert!(!derived(&inside));
        });
        assert!(derived(&inside));

        #[cfg(feature = "sym-revalue-testing")]
        crate::sym::revalue::record(|| assert!(derived(&outside)));
    }

    /// **A derivation that sampled is never replayed**, and one that did
    /// not is, whatever sink is open.
    #[cfg(feature = "probe")]
    #[test]
    fn a_derivation_that_sampled_is_derived_again() {
        start_recording();
        let sampling = || {
            let _ = decide(ReplayRow::Read, Margin::of(Probe(1.0)), band());
            7
        };
        let (_, sampled) = run_replayable(sampling);
        assert!(matches!(replayed(&sampled, sampling).0, Got::Derived(..)));
        assert_eq!(take_samples().len(), 2);
        let (_, silent) = run_replayable(derivation);
        assert!(matches!(replayed(&silent, derivation).0, Got::Held(7)));
    }

    /// **The door's check refuses a held value deriving does not give.**
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn a_held_value_that_differs_is_refused() {
        let (_, record) = run_replayable(derivation);
        let _ = replayed(&record, || derivation() + 1);
    }

    /// **And one whose record deriving does not leave.**
    #[test]
    #[should_panic(expected = "a held value's record is not what deriving it again records")]
    fn a_held_record_that_differs_is_refused() {
        let (_, record) = run_replayable(derivation);
        let _ = replayed(&record, || 7);
    }
}
