//! Margin-statistics collection for the K-value experiments — a
//! recording wrapper, not telemetry infrastructure (Q1's "ambiguity
//! constant K" residue). One recorder serves every crate's decisions;
//! there is no second one.
//!
//! Every decision the kernel makes goes through one funnel, [`decide`]:
//! it notes the predicate's static name in a thread-local, classifies
//! the margin through [`Decide`] (`sign_within`, or `hull_bound_within`
//! for a margin marked [`HullBound`](crate::HullBound), or
//! `sign_within` asked for a side alone, for a pick off the record),
//! and attaches the name to any indeterminate outcome. Each deciding
//! crate re-exports or wraps this funnel as its single greppable
//! `sign_within` call site (the `geom-brep` funnel pattern), so a
//! [`Probe`]-lane run tags every sample with its real predicate name —
//! `<unnamed>` is unreachable from shipped decide paths.
//!
//! Every classifying door — [`decide`], [`decide_reported`],
//! [`decide_flagged`], [`decide_magnitude`], the
//! gates ([`decide_positive`], [`decide_negative`], [`decide_nonzero`]),
//! the one-sided doors ([`decide_bound`], [`decide_bound_reaching`],
//! [`decide_bound_flagged`]), the band's own ([`decide_past`]), a lower
//! bound's ([`decide_apart`]), and
//! the least-band doors [`prove`] (a proof's inequality, logged) and
//! [`respell`] and [`steer`] (a pick off the record, unlogged) —
//! delegates to one private body, `classify_saying`. The name write and the verdict
//! push therefore happen in exactly one place, so no door can carry one
//! channel and miss the other, and the doors classify identically
//! because they are the same code and not because several bodies are
//! kept level.
//!
//! **A door's signature is its roster entry.** The least-band gate
//! (`scripts/gates/least-band-on-a-door.sh`) and the ledger census
//! (`geom-core/tests/flagged_census.rs`) read the doors off this file's
//! `pub` signatures, so a door takes its band as a parameter whose type
//! names `Band` (or a name this file gives it, by `type` or `use … as`),
//! and its ledger row as one parameter of a text type (`&str`, `String`,
//! or an alias this file gives one) or one whose name holds `row`, never
//! inside a struct argument. Every other `pub` fn
//! here that takes a band or such a parameter is named as a non-door in
//! the reader that would otherwise take it for one.
//!
//! **Two test dials** read the funnel and are compiled only where a
//! test asks for them, with no branch in it otherwise: the staged-ceiling
//! dial (`identity-pass-testing`, `IDENTITY_PASS`) and the margin
//! watch (`margin_watch`, `test-support`), which reads every
//! classified margin equal bit for bit to a value a row names.
//!
//! Cost on the production path: one thread-local `Cell` write per
//! decision, plus — **inside an open [`Bracket`]** — one `Vec` push per
//! outcome, definite or not (see `decide`'s own contract below). That
//! caveat is not hypothetical: `editor_core`'s evaluator brackets
//! **every node evaluation** (NAMING-DESIGN N5, so the verdict-diff
//! engine can attribute flips), and retains the result on the node. So
//! production *does* record, on the one path that asks to.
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
//! gated on it.** The K-telemetry sink is `SINK`, which *is*
//! feature-gated; the frame stack merely shares this funnel because
//! this is where decisions pass. Its consumer is production editor-core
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
//! CERTIFICATION doors produce** — [`decide`], [`decide_flagged`]
//! and the gate doors below. [`unlogged`] and its
//! one-margin case [`check_unlogged`] are the deliberate exception: what
//! they decide reaches neither channel of the caller's frame (their own
//! docs say why), so "every escalation this funnel produces" would be
//! one door too wide. Inside an attempt of the reader door
//! ([`read_in_turn`]) a check's escalation reaches the attempt's frame,
//! which reaches a node only where the attempt answered past it.
//!
//! **The reader door** ([`read_in_turn`]) is the one place code may
//! catch an undecided reading and try another: a reader that tries
//! sufficient readings in turn records its answer once and nothing of
//! its route (ERROR-DESIGN E6). `scripts/gates/reader-door-catches.sh`
//! registers every catch outside it. A one-sided test inside a search is
//! no catch, since what follows holds either way: it is read through
//! [`one_sided`] and leaves nothing. A site whose escalation a definite
//! outcome of the same op superseded splices that reading with
//! [`splice_superseded`], which carries its verdicts and samples and leaves
//! the escalation out. The tangency certificate (`geom_brep::certify`) does;
//! `topo`'s contact ladder does not yet
//! (`work/contacthold/contact-verify-logs-a-second-order-escalation-its-outcome-overruled.md`).
//!
//! A predicate's own indeterminacy is produced here too. A predicate
//! whose question is only validly posed under a condition on the margin
//! — a lever arm that must be definitely positive, a discriminant that
//! must be definitely nonzero, an aggregate that must be a measurement
//! at all — states that condition by choosing a GATE door
//! ([`decide_positive`], [`decide_negative`], [`decide_nonzero`],
//! [`gate_measured`]) instead
//! of reading a sign out of [`decide`] and rejecting it in private. The
//! rejection is then minted and recorded by `record_escalation`, the
//! one place this channel is minted, so the frame holds it for the same
//! reason it holds the funnel's own. A gated decision the gate rejects
//! records BOTH channels — the classifier's definite verdict, which it
//! really did reach, and the gate's escalation beside it — so gating
//! leaves verdict populations untouched. Two doors mint onto that
//! channel from verdicts the funnel already recorded, and classify
//! nothing themselves: [`gate_rejection`], one rejection for a schedule
//! of verdicts none of which a gate admits, and [`straddle`], two
//! decided bounds on one quantity that straddle the band. Neither
//! reopens the hole the gate doors closed — a site minting an
//! escalation the log never sees. Each records what it returns in the
//! same call, through `record_escalation`, so no caller can hold an
//! escalation from either that the open frame does not; and each
//! refuses a verdict its margin does not support. The first takes
//! [`Decided`] verdicts; the second takes a bound built from several
//! readings too, as the [`SettledSign`] its site states.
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
//!
//! Recording happens through the [`Probe`] scalar: a transparent `f64`
//! wrapper whose `Decide` implementation logs `(predicate, margin,
//! band, outcome)` to a thread-local sink before delegating. Running
//! validation at `T = Probe` therefore yields the complete per-predicate
//! margin distribution of the run — the data `docs/K-REPORT.md` pulls —
//! with **zero** instrumentation in the validation code itself and
//! bit-identical decisions to `f64` (delegation is exact). The sink is
//! thread-local and explicitly installed ([`start_recording`] /
//! [`take_samples`]), so tests never race and production never records.
//!
//! **The recorder is pinned to this crate from both directions — and it
//! is the IMPL that is pinned, not the type.** `Probe` records by
//! implementing [`Decide`], and that impl can live nowhere else.
//! *Below* geom-core: `Decide`'s supertrait
//! [`SpanLocate`](crate::spline::SpanLocate) is sealed by a
//! `pub(crate)` module whose impl list is the kernel's scalar set, so a
//! downstream type cannot decide. *Above* it: naming `Decide` at all
//! means depending on geom-core, and geom-core would have to depend
//! back — a dependency cycle, which cargo refuses outright.
//!
//! **The `Probe` type is NOT pinned**, and conflating the two is easy
//! enough to be worth a sentence. Nothing stops the newtype being
//! defined in a crate above this one and re-exported here; its five
//! `core::ops` impls are the only things that would travel with it, and
//! every kernel-trait impl — `Real`, `Bounds`, `CertifiedEnclosure`,
//! `SpanLocate`, `Decide` — stays, because a local trait on a foreign
//! type is legal and the reverse is not. That move relocates a newtype
//! and leaves the recorder exactly where it was.
//!
//! What keeps the scalar out of shipped builds is the `probe` feature,
//! not the crate boundary; geom-core's manifest carries the
//! monomorphization measurement that gate was cut on.

use core::cell::{Cell, RefCell};
use core::marker::PhantomData;
use core::mem::ManuallyDrop;

use crate::decision::{Mint, Names, Predicate};
use crate::predicate::{
    Against, Band, Decide, Decided, DistanceFloor, FloorTerms, Indeterminate, Margin, MarginDiag,
    MarginTerms, OpenSign, SettledSign, Sign, SizedPass, UpperBound,
};
use crate::real::Real;
// Only `Probe`'s impls name this.
#[cfg(feature = "probe")]
use crate::real::Bounds;
#[cfg(feature = "probe")]
use crate::tolerance::Tol;

thread_local! {
    /// The name of the predicate currently being decided (set by the
    /// funnel just before classification; read by [`Probe`]).
    ///
    /// **Deliberately NOT behind the `probe` feature**, even though only
    /// `Probe` reads it. `decide` writes it unconditionally, and the
    /// whole point of the gate is that the funnel's code path is
    /// byte-identical with the feature on and off — a `cfg` here would
    /// make the production decision path differ between build
    /// configurations, which D9 does not permit. The cost is the one
    /// `Cell` write this module has always documented.
    static CURRENT: Cell<Predicate> = const { Cell::new(crate::UNNAMED_PREDICATE) };
    /// The installed sample sink, if any.
    #[cfg(feature = "probe")]
    static SINK: RefCell<Option<Vec<MarginSample>>> = const { RefCell::new(None) };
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
    /// How many attempts of [`read_in_turn`] are open on this thread:
    /// inside one, [`check_unlogged`] hands its escalation to the frame
    /// around it, so the attempt's frame holds every undecided reading
    /// taken inside it.
    static ATTEMPTS: Cell<usize> = const { Cell::new(0) };
    /// Whether the innermost attempt open here kept a reading that did not
    /// settle and left no escalation to say so ([`note_unsettled`]).
    static UNSETTLED: Cell<bool> = const { Cell::new(false) };
    /// Whether a question asked in the innermost attempt open here, or in the
    /// rung of an agreeing ladder ([`unshown_in`]), had an attempt end on no
    /// margin beside the one whose escalation it left.
    static BESIDE_NO_MARGIN: Cell<bool> = const { Cell::new(false) };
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
/// spawner's role ([`Spawner`]), sets it back. There is no public door
/// that sets a role: a job's role is captured from the thread that asks
/// for the job ([`Spawner::here`]), never handed in.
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
/// on exit and on unwind. Private: [`checking`] and [`Spawner::run`] are
/// its only callers, so a choice is set only where a job's spawner was in
/// one.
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

/// Whether an attempt of [`read_in_turn`] is open on this thread.
fn in_attempt() -> bool {
    ATTEMPTS.with(Cell::get) > 0
}

/// `work` with `depth` attempts of [`read_in_turn`] open on this thread,
/// the outer count restored on exit and on unwind: [`Spawner::run`] hands
/// a job its spawner's count, and the door raises it by one per attempt.
/// [`UNSETTLED`] starts clear and is restored with it, so an attempt reads
/// nothing that ran on its thread before it. [`BESIDE_NO_MARGIN`] does the
/// same.
fn with_attempts<R>(depth: usize, work: impl FnOnce() -> R) -> R {
    struct Restore(usize, bool, bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ATTEMPTS.with(|a| a.set(self.0));
            UNSETTLED.with(|u| u.set(self.1));
            BESIDE_NO_MARGIN.with(|b| b.set(self.2));
        }
    }
    let _restore = Restore(
        ATTEMPTS.with(Cell::get),
        UNSETTLED.with(|u| u.replace(false)),
        BESIDE_NO_MARGIN.with(|b| b.replace(false)),
    );
    ATTEMPTS.with(|a| a.set(depth));
    work()
}

/// **Tells the open attempt that a reading it kept did not settle**, on no
/// margin: a smaller box may settle it, so the attempt's question is not
/// final however final the readings beside it are. A ladder says so of its
/// kept rungs where nothing answered, since the refusal it ranks first
/// hides the others.
pub(crate) fn note_unsettled() {
    UNSETTLED.with(|u| u.set(true));
}

/// **`work`, and whether it left something undecided that its record does not
/// show**: a reading that did not settle ([`note_unsettled`]), or a question
/// one of whose attempts ended on no margin beside another's escalation. An
/// agreeing ladder reads it of each rung, since a rung whose record shows only
/// readings in band may hold more. What the thread was told before stays told,
/// and what `work` told is told on.
pub(crate) fn unshown_in<R>(work: impl FnOnce() -> R) -> (R, bool) {
    let before = [&UNSETTLED, &BESIDE_NO_MARGIN].map(|flag| flag.with(|f| f.replace(false)));
    let out = work();
    let mut unshown = false;
    for (flag, before) in [&UNSETTLED, &BESIDE_NO_MARGIN].into_iter().zip(before) {
        flag.with(|f| {
            unshown |= f.get();
            f.set(f.get() || before);
        });
    }
    (out, unshown)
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
/// running thread's (`k_stats_roles::a_stolen_job_runs_in_its_spawners_role`).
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
    let spawner = Spawner::here();
    items
        .into_par_iter()
        .map(|item| spawner.run(|| run(item)))
        .collect()
}

/// **What a job takes from the thread that asked for it, whichever
/// thread runs it**: the role its decisions are recorded in, the
/// attempts of [`read_in_turn`] open around it, and the test watches
/// open there. [`par_map`] takes it for its jobs; a caller that runs
/// recorded work on threads of its own takes it once, before it starts
/// them, and runs that work inside [`Self::run`].
#[derive(Clone)]
pub struct Spawner {
    role: Role,
    attempts: usize,
    #[cfg(feature = "test-support")]
    watches: Watches,
}

impl Spawner {
    /// This thread's.
    #[must_use]
    pub fn here() -> Self {
        Self {
            role: current_role(),
            attempts: ATTEMPTS.with(Cell::get),
            #[cfg(feature = "test-support")]
            watches: Watches::current(),
        }
    }

    /// `work`, as the spawner's: the running thread's own role, attempts
    /// and watches are set aside for the call and restored after it, on
    /// an unwind too.
    pub fn run<R>(&self, work: impl FnOnce() -> R) -> R {
        #[cfg(feature = "test-support")]
        let _carried = self.watches.carry();
        with_attempts(self.attempts, || with_role(self.role, work))
    }
}

/// **Records `sign` under `name` as a verdict of this thread's role**,
/// for an answer its caller builds from that is a function of decisions
/// the funnel recorded as checks, so that no verdict states it
/// (`geom_brep`'s within-band reading). Inside a check scope it is a
/// check like the rest. [`read_in_turn`] records its answer the same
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
        if let Some(top) = f.borrow_mut().last_mut() {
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
                    .map(|i| mark(MarkItem::Candidate(place(i)))),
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
    push_mark(site.0, MarkItem::Outcome(outcome));
    outcome
}

/// The role a decision taken now is recorded in ([`checking`]); the
/// symbolic recorder tags its decisions with it
/// (`sym::revalue::Decision::role`).
pub(crate) fn current_role() -> Role {
    ROLE.with(Cell::get)
}

/// One open bracket's frame: what it has recorded, and the id its guard
/// holds.
struct Frame {
    id: u64,
    recorded: Recorded,
    /// The held readings whose record this frame holds ([`leave_once`]).
    left: std::collections::BTreeMap<HeldReading, LeftOnce>,
    /// How often one of `left` was asked for again.
    again: Rests<usize>,
}

/// A held reading whose record a frame holds ([`leave_once`]).
struct LeftOnce {
    /// How many marks the frame had once it was left.
    marks: usize,
    /// What the reading left undecided.
    rests: Rests<bool>,
}

/// What a stretch of a frame rests on undecided: an escalation, or what
/// [`LeftOpen`] holds beside one (a candidate or a question without an
/// answer). With `usize`, how many asks for a held reading
/// rested on each.
#[derive(Clone, Copy, Default)]
struct Rests<N> {
    escalated: N,
    unread: N,
}

/// Where a stretch of a frame begins ([`Frame::rests_since`]).
struct Since {
    verdicts: usize,
    escalations: usize,
    marks: usize,
    again: Rests<usize>,
}

impl Frame {
    fn here(&self) -> Since {
        Since {
            verdicts: self.recorded.verdicts.len(),
            escalations: self.recorded.escalations.len(),
            marks: self.recorded.marks.len(),
            again: self.again,
        }
    }

    /// What was left undecided since `since`, by what was recorded and by
    /// the held readings asked for again, whose record stands with their
    /// first asker.
    fn rests_since(&self, since: &Since) -> Rests<bool> {
        let Recorded {
            verdicts,
            escalations,
            marks,
        } = &self.recorded;
        let open = LeftOpen::over(
            verdicts.get(since.verdicts..).unwrap_or_default(),
            escalations.get(since.escalations..).unwrap_or_default(),
            marks.get(since.marks..).unwrap_or_default(),
        );
        Rests {
            escalated: open.escalated.is_some() || self.again.escalated != since.again.escalated,
            unread: open.unread.is_some()
                || open.undecided.is_some()
                || open.unanswered
                || self.again.unread != since.again.unread,
        }
    }
}

/// Classifies `margin` against `band`, noting `name` for the recorder
/// and attaching it to any indeterminate outcome — the shared body of
/// every public door below.
///
/// This is the only place either recording channel is written, which
/// is why the doors delegate rather than each carrying a copy: the
/// `CURRENT` write is the recorder's name channel (read by `Probe`),
/// and the frame push is the evaluation-artifact channel (the frame is
/// opened and closed by a [`Bracket`], and read by the verdict-diff
/// engine and the subdivision driver). A door cannot acquire one and
/// miss the other, and an outcome cannot reach one channel of the
/// frame and miss the other: a definite sign is a [`Verdict`], an
/// indeterminate one an [`Escalation`], in one decision order.
fn classify<T: Decide, A: MarginTerms>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    classify_quoting(name, margin, band, |source| source)
}

/// Holds the name before it, and restores it, on an unwind too.
struct Named(Predicate);

impl Drop for Named {
    fn drop(&mut self) {
        CURRENT.with(|c| c.set(self.0));
    }
}

/// **One margin read as itself**: [`classify_as`] over the margin's own
/// decision, which most doors are. [`classify`] is this with the escalation
/// left as classified ([`classify_saying`] says which door reads by which).
fn classify_quoting<T: Decide, A: MarginTerms>(
    name: Predicate,
    margin: Margin<T, A>,
    against: impl Into<Against>,
    quote: impl FnOnce(Indeterminate) -> Indeterminate,
) -> Result<Decided, Indeterminate> {
    classify_as(name, || margin.sign_within(against), quote)
}

/// [`classify_saying`], its verdict the reading's own sign.
fn classify_as(
    name: Predicate,
    read: impl FnOnce() -> Result<SettledSign, OpenSign>,
    quote: impl FnOnce(Indeterminate) -> Indeterminate,
) -> Result<Decided, Indeterminate> {
    classify_saying(name, read, quote, |decided| decided.sign)
}

/// **The one classification body**: every door's name, record and outcome
/// are written here.
///
/// A door comes by one of three ways, each the next with one thing fixed:
///
/// - [`classify_quoting`], for a door that reads one margin and records its
///   sign;
/// - [`classify_as`], for one whose reading is more than a margin's
///   ([`decide_past`], [`decide_measured`]) and whose verdict is still its
///   sign;
/// - this, for one whose verdict is an answer and not the margin's sign
///   ([`classify_bound`]'s claim).
///
/// `read` is the reading. `quote` restates the refusal where a row's quotes
/// another reading of the same decision ([`decide_across`]'s far row, which
/// quotes the bracket's floor): it keeps the predicate, the band and the
/// classifier's verdict on subdivision, and the verdict channel never sees
/// it. `said` is the sign that the record holds for what was decided.
fn classify_saying(
    name: Predicate,
    read: impl FnOnce() -> Result<SettledSign, OpenSign>,
    quote: impl FnOnce(Indeterminate) -> Indeterminate,
    said: impl FnOnce(&Decided) -> Sign,
) -> Result<Decided, Indeterminate> {
    // The name is SCOPED to this classification: it is restored on the
    // way out, so a decision taken outside any named door (a bare
    // `sign_within`, a comparison inside a builder) is recorded under
    // the unnamed default and never charged to whichever predicate
    // happened to classify last. M10-8's shape report was charging each
    // replay's first decisions to the previous replay's last predicate
    // until this was scoped (`AssertionRead::Bound` read 9 decisions for 1).
    let outcome = {
        let _named = Named(CURRENT.with(|c| c.replace(name)));
        read()
            .map(|settled| settled.named(name))
            .map_err(|open| open.named(name))
    };
    // THE STAGED-CEILING DIAL, and it exists only under the test-only
    // `identity-pass-testing` feature ([`IDENTITY_PASS`]): with the
    // feature off there is no branch here at all, which is the whole
    // reason it is a cargo feature rather than a runtime flag.
    #[cfg(feature = "identity-pass-testing")]
    let outcome = match outcome {
        Err(e) if identity_pass(name) => Ok(Decided {
            sign: Sign::Zero,
            margin: e.margin,
            predicate: name,
        }),
        o => o,
    };
    // THE MARGIN WATCH ([`margin_watch`]), under the test-only
    // `test-support` feature: with the feature off there is no branch.
    #[cfg(feature = "test-support")]
    margin_watch::note(
        name,
        match &outcome {
            Ok(decided) => decided.margin,
            Err(source) => source.margin,
        },
    );
    // Both channels of the innermost open bracket: a definite sign as
    // a verdict, an indeterminate outcome as an escalation.
    match outcome {
        Ok(decided) => {
            record_verdict(Verdict {
                predicate: name,
                sign: said(&decided),
                role: current_role(),
            });
            Ok(decided)
        }
        Err(source) => Err(record_escalation(quote(source))),
    }
}

/// **A test-only watch's slot on this thread**: the `WATCH` cell, the
/// open watch read to carry it into a parallel job (`current`), and the
/// guard that sets a job's carried watch and restores the job thread's
/// own on drop (`carried`). Each watch module ([`margin_watch`],
/// [`door_watch`]) expands it over its own `Shared`, and [`Watches`]
/// carries them all into [`par_map`]'s jobs as one value.
#[cfg(feature = "test-support")]
macro_rules! watch_slot {
    () => {
        thread_local! {
            static WATCH: RefCell<Option<Shared>> = const { RefCell::new(None) };
        }

        /// The watch open on this thread, to carry into a parallel job.
        pub(super) fn current() -> Option<Shared> {
            WATCH.with(|w| w.borrow().clone())
        }

        /// A parallel job's carried watch, restored on drop.
        pub(super) struct Carried(Option<Shared>);

        /// Sets `shared` as this thread's watch until the guard drops.
        pub(super) fn carried(shared: Option<Shared>) -> Carried {
            Carried(WATCH.with(|w| w.replace(shared)))
        }

        impl Drop for Carried {
            fn drop(&mut self) {
                let prev = self.0.take();
                WATCH.with(|w| *w.borrow_mut() = prev);
            }
        }
    };
}
#[cfg(feature = "test-support")]
use watch_slot;

/// **Every test-only watch open on the spawning thread**, carried into a
/// parallel job as one value ([`par_map`]).
#[cfg(feature = "test-support")]
#[derive(Clone)]
struct Watches {
    margin: Option<margin_watch::Shared>,
    door: Option<door_watch::Shared>,
}

#[cfg(feature = "test-support")]
impl Watches {
    /// No watch open.
    #[cfg(any(test, feature = "read-pins-testing"))]
    const NONE: Self = Self {
        margin: None,
        door: None,
    };

    /// The watches open on this thread.
    fn current() -> Self {
        Self {
            margin: margin_watch::current(),
            door: door_watch::current(),
        }
    }

    /// Sets them as this thread's until the guards drop.
    fn carry(&self) -> (margin_watch::Carried, door_watch::Carried) {
        (
            margin_watch::carried(self.margin.clone()),
            door_watch::carried(self.door.clone()),
        )
    }
}

/// **Whether this thread is inside the check of a held value**
/// ([`replay_or_derive`]), which a release build does not have. A counter
/// of the kernel's work asks it, and counts nothing there: the check
/// derives again what a release build only reads. For a counter of one
/// thread: a job run on another does not hear of it.
#[cfg(any(test, feature = "test-support", feature = "read-pins-testing"))]
pub mod held_check {
    use std::cell::Cell;

    thread_local! {
        static RUNNING: Cell<bool> = const { Cell::new(false) };
    }

    /// Whether what runs now is run for the check alone.
    #[must_use]
    pub fn running() -> bool {
        RUNNING.with(Cell::get)
    }

    /// Restores on drop, an unwind's too, what stood before [`enter`].
    #[cfg(any(test, feature = "read-pins-testing"))]
    pub(super) struct Restore(bool);

    /// The check begins.
    #[cfg(any(test, feature = "read-pins-testing"))]
    pub(super) fn enter() -> Restore {
        Restore(RUNNING.with(|r| r.replace(true)))
    }

    #[cfg(any(test, feature = "read-pins-testing"))]
    impl Drop for Restore {
        fn drop(&mut self) {
            RUNNING.with(|r| r.set(self.0));
        }
    }
}

/// **THE DOOR WATCH** (`test-support`): which attempt answered each
/// question [`read_in_turn`] answered, for a row that compares a leaf's
/// route with its witness's (the record holds the answer and not the
/// route, so only an instrument can say which attempt it was). Carried
/// into the jobs of a recorded parallel map ([`par_map`]) as the margin
/// watch is. With the feature off there is no watch and no branch.
#[cfg(feature = "test-support")]
pub mod door_watch {
    use crate::decision::Predicate;
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    /// One answered question: its name, and the index of the attempt
    /// that answered it in the question's order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Answered {
        /// The question.
        pub name: Predicate,
        /// The answering attempt's index.
        pub at: usize,
    }

    pub(super) type Shared = Arc<Mutex<Vec<Answered>>>;

    super::watch_slot!();

    /// **A door watch open on this thread**: dropping it closes it.
    #[must_use = "a watch reads nothing once dropped"]
    pub struct Watch(Shared);

    /// Opens a door watch on this thread, replacing any open one.
    pub fn watch() -> Watch {
        let shared = Arc::new(Mutex::new(Vec::new()));
        WATCH.with(|w| *w.borrow_mut() = Some(Arc::clone(&shared)));
        Watch(shared)
    }

    impl Watch {
        /// Closes the watch and hands back what it saw, in answer order
        /// on each thread.
        #[must_use]
        pub fn finish(self) -> Vec<Answered> {
            let seen = self.0.lock().map(|v| v.clone()).unwrap_or_default();
            drop(self);
            seen
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            WATCH.with(|w| *w.borrow_mut() = None);
        }
    }

    pub(super) fn note(name: Predicate, at: usize) {
        WATCH.with(|w| {
            if let Some(shared) = w.borrow().as_ref()
                && let Ok(mut seen) = shared.lock()
            {
                seen.push(Answered { name, at });
            }
        });
    }
}

/// **THE MARGIN WATCH** (`test-support`, beside the staged-ceiling dial
/// `identity-pass-testing`): a row's reading of every margin the funnel
/// classifies whose value is one it names, under whatever predicate
/// classified it, so a row can say that nothing decided a given number
/// without knowing the name it would be decided under (the `[sizes]`
/// claim that no reader of a torus decides its ring's halves again).
///
/// **Its limit**: it matches a classified margin to a watched value BIT
/// FOR BIT (a value's `f64`, or either bound of an enclosure), so a
/// decision of the same fact spelled differently (`R − r` read as
/// `−(r − R)`, or with a term added, `R − r − d`) is not a match and
/// escapes it. A row reading it names the spellings it watches.
///
/// It is the calling thread's, carried into the jobs of a recorded
/// parallel map ([`par_map`]) as their role is. With the feature off
/// there is no watch and no branch in the funnel.
#[cfg(feature = "test-support")]
pub mod margin_watch {
    use crate::MarginDiag;
    use crate::decision::Predicate;
    use std::cell::RefCell;
    use std::sync::{Arc, Mutex};

    /// One watched margin the funnel classified.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Hit {
        /// The predicate that classified it.
        pub predicate: Predicate,
        /// The watched value it read.
        pub margin: f64,
    }

    pub(super) struct Inner {
        values: Vec<u64>,
        hits: Vec<Hit>,
    }

    pub(super) type Shared = Arc<Mutex<Inner>>;

    super::watch_slot!();

    /// **A watch open on this thread**: its hits are read by
    /// [`Watch::finish`], and dropping it closes it.
    #[must_use = "a watch reads nothing once dropped"]
    pub struct Watch(Shared);

    /// Opens a watch for `values` on this thread, replacing any open one.
    pub fn watch(values: &[f64]) -> Watch {
        let shared = Arc::new(Mutex::new(Inner {
            values: values.iter().map(|v| v.to_bits()).collect(),
            hits: Vec::new(),
        }));
        WATCH.with(|w| *w.borrow_mut() = Some(Arc::clone(&shared)));
        Watch(shared)
    }

    impl Watch {
        /// Closes the watch and hands back its hits, in classification
        /// order on each thread.
        #[must_use]
        pub fn finish(self) -> Vec<Hit> {
            let hits = self
                .0
                .lock()
                .map(|inner| inner.hits.clone())
                .unwrap_or_default();
            drop(self);
            hits
        }
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            WATCH.with(|w| *w.borrow_mut() = None);
        }
    }

    /// The funnel's note of one classified margin.
    pub(super) fn note(name: Predicate, margin: MarginDiag) {
        let Some((lo, hi)) = margin.bounds() else {
            return;
        };
        WATCH.with(|w| {
            if let Some(shared) = w.borrow().as_ref()
                && let Ok(mut inner) = shared.lock()
            {
                for x in [lo, hi] {
                    if inner.values.contains(&x.to_bits()) {
                        inner.hits.push(Hit {
                            predicate: name,
                            margin: x,
                        });
                        break;
                    }
                }
            }
        });
    }
}

/// **THE STAGED-CEILING DIAL** (`identity-pass-testing`, a test-only
/// cargo feature — see this crate's manifest for why it is a feature
/// and not a flag): the comma-separated predicate names whose
/// INDETERMINATE answers pass as `Zero`.
///
/// It exists for one measurement and is worth stating plainly because
/// it is the one thing this funnel must never do in a run that decides
/// anything: it lets a document be driven AS IF a named identity
/// residual were discharged, so "what would bound this document next"
/// is a measurement instead of a guess. It walked the two-hole plate
/// from `7.812e2 · ε` to `2.630e8 · ε` — four identity residuals, of
/// which the first three were worth 2× between them and the fourth
/// 1.68·10⁵×, and then a REAL assertion margin
/// (`work/tier/plate-ceiling-is-now-the-scaffold-pushforward`); with the
/// form-level algebra (rule D with A1's `atan2` fold for the chart's
/// phase) all four are discharged and the shipped tier sits AT the
/// walk's end — 0.2368, 0.2630, 0.2631 of the real study at the three
/// ε rows with nothing passed, and passing any residual moves it by
/// nothing (`m10_9_r2_probes_interval::r2_evidence_plate_ceiling_with_identities_passed`).
/// The dial stays: it is how the NEXT document's walk is measured.
///
/// Process-global and empty by default. An evidence row sets it, reads
/// its ceiling, and clears it; it is never set in a gating run, and
/// with the feature off none of this compiles.
#[cfg(feature = "identity-pass-testing")]
static IDENTITY_PASS: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// Sets [`IDENTITY_PASS`] (empty clears it). Test-only.
///
/// `doc(hidden)` for the reason `topo`'s failure-injection doors carry
/// it: the doc job runs `--all-features`, so a rendered page here would
/// advertise, in this crate's public API, the one call that makes the
/// funnel answer `Zero` where it could not decide. It exists for the
/// evidence rows named in [`IDENTITY_PASS`]'s docs and for nothing else.
#[doc(hidden)]
#[cfg(feature = "identity-pass-testing")]
pub fn identity_pass_set(list: &str) {
    // A poisoned lock is recovered rather than re-panicked: this is
    // an evidence dial, and a test that panicked while holding it has
    // already reported its own failure.
    *IDENTITY_PASS
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = list.to_owned();
}

/// Whether the pass list names this predicate. Test-only.
#[cfg(feature = "identity-pass-testing")]
fn identity_pass(name: Predicate) -> bool {
    let list = IDENTITY_PASS
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    !list.is_empty() && list.split(',').any(|n| n.trim() == name.name())
}

/// Pushes one definite decision onto the innermost open frame — the
/// only write to the verdict channel. With no frame open the verdict is
/// recorded nowhere, which is what a decision outside every bracket is.
fn record_verdict(verdict: Verdict) {
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.recorded.verdicts.push(verdict);
        }
    });
}

/// Pushes one indeterminate outcome onto the innermost open frame and
/// hands it back — **the only place this channel is MINTED**, so an
/// escalation that reaches a caller from inside a bracket is on that
/// bracket's log by construction rather than by each producer
/// remembering to log it. The minters are [`classify`], for the
/// funnel's own escalation; `mint_rejection` / [`gate_measured`], for
/// the requirement a predicate puts on an answer the funnel gave
/// definitely; [`straddle`], for two decided bounds on one quantity
/// that straddle the band; and [`read_in_turn`], for a question no
/// attempt answered; and [`InBandSign::escalate`], for a length read
/// within the band whose reader stops on its sign.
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
fn record_escalation(source: Indeterminate) -> Indeterminate {
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.recorded.escalations.push(Escalation { source });
        }
    });
    source
}

/// The gated body: classify through the funnel, then apply the sign
/// requirement the calling predicate's question depends on. A definite
/// verdict the requirement rejects is an [`Indeterminate`] carrying the
/// margin the classifier decided — never a fabricated one: a gate's
/// rejection is a measured sign the question cannot use, not poison —
/// recorded on the same frame and in the same decision order as the
/// escalation `classify` itself would have produced.
///
/// Both outcomes of one gated decision reach the frame: the funnel's
/// definite verdict, because the classifier really did decide, and the
/// gate's escalation beside it. The verdict channel is therefore
/// unchanged by gating, which is what keeps two runs' verdict logs
/// comparable across this seam.
fn classify_gated<T: Decide, A: MarginTerms, R>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
    admits: fn(Sign) -> Option<R>,
) -> Result<R, Indeterminate> {
    classify_gated_reported(name, margin, band, passes, admits).map(|(verdict, _)| verdict)
}

/// [`classify_gated`], keeping the reporting margin a passing verdict
/// was decided on.
fn classify_gated_reported<T: Decide, A: MarginTerms, R>(
    name: Predicate,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
    admits: fn(Sign) -> Option<R>,
) -> Result<(R, MarginDiag), Indeterminate> {
    // `admits` both TESTS the verdict and carries it into the caller's
    // own vocabulary, in one function: a gate that answered `bool` here
    // would leave every caller converting an already-tested sign a
    // second time, with an arm for the answer this door escalated — the
    // shape these doors exist to remove, reproduced one level up.
    let decided = classify(name, margin, band)?;
    match admits(decided.sign) {
        Some(verdict) => Ok((verdict, decided.margin)),
        None => Err(mint_rejection(name, decided, band, passes)),
    }
}

/// **A gate's rejection of a verdict the funnel already reached**, for a
/// site that decides several readings through the funnel and passes on
/// the first one a gate admits — the members of a schedule. Gating each
/// member would log an escalation for every member a later one rescues;
/// the site decides each one through [`decide_reported`] or
/// [`decide_magnitude_reported`] and, where none passes, hands the one
/// its refusal quotes here, so the log holds one escalation for the one
/// refusal. The rejection is the gate doors' own (`mint_rejection`): the
/// decided margin, tagged with the decided sign and the signs `passes`
/// admits ([`MarginDiag::rejected_sign`]).
///
/// # Panics
///
/// Where `decided` is no verdict classification reaches on its margin
/// against `band`, or one `passes` admits: neither is a rejection.
pub fn gate_rejection<N: Names>(
    name: N,
    decided: Decided,
    band: Band,
    passes: SizedPass,
) -> N::Escalation {
    let key = name.predicate();
    let Decided { sign, margin, .. } = decided;
    if !margin.admits_verdict(sign, band) || passes.admits(sign) {
        unreachable!(
            "`{key}` handed the gate a {sign:?} verdict on {margin:e} against the band \
             ({:e}, {:e}) with pass set {passes:?}: a rejection is of a verdict the funnel \
             reached on that margin, and one the gate does not pass",
            band.zero(),
            band.escalate()
        )
    }
    name.escalation(mint_rejection(key, decided, band, passes), Mint(()))
}

/// The one mint of a gate's rejection, and its record on the frame.
fn mint_rejection(
    name: Predicate,
    decided: Decided,
    band: Band,
    passes: SizedPass,
) -> Indeterminate {
    let Decided { sign, margin, .. } = decided;
    record_escalation(Indeterminate {
        margin: margin.rejected_by(sign, passes),
        band,
        predicate: name,
        terminal_sliver: false,
    })
}

/// **The straddle door**: a `lower` and an `upper` bound on ONE quantity,
/// each decided through the funnel (a [`Decided`], or the [`SettledSign`]
/// of one built from several), that straddle the band — the lower
/// decided below the upper's verdict: Zero against Positive, Negative
/// against Zero, or Negative against Positive. No verdict of either
/// bound answers for the quantity, so the pair is an indeterminacy, and
/// its margin is the enclosure the two bounds give: from the lower of
/// their lower ends to the higher of their upper ends. It is recorded on
/// the frame like every other escalation, under `name`, the site's own
/// straddle row, so it is charged to neither bound's predicate.
/// Subdivision may cure it, as it may any straddling enclosure, so it is
/// never a terminal sliver.
///
/// # Panics
///
/// Where either bound is no verdict classification reaches on its margin
/// against `band`, or the lower bound's verdict is not below the
/// upper's: two bounds that agree leave the quantity decided, and a lower
/// bound decided above its upper one is no bound.
pub fn straddle<N: Names>(
    name: N,
    lower: impl Into<SettledSign>,
    upper: impl Into<SettledSign>,
    band: Band,
) -> N::Escalation {
    let (lower, upper): (SettledSign, SettledSign) = (lower.into(), upper.into());
    let key = name.predicate();
    let margin = lower
        .margin
        .hull(upper.margin)
        .filter(|_| {
            lower.sign < upper.sign
                && lower.margin.admits_verdict(lower.sign, band)
                && upper.margin.admits_verdict(upper.sign, band)
        })
        .unwrap_or_else(|| {
            unreachable!(
                "`{key}` handed the straddle door a lower bound {:?} on {:e} and an upper \
                 bound {:?} on {:e} against the band ({:e}, {:e}): a straddle is two decided \
                 bounds, the lower decided below the upper",
                lower.sign,
                lower.margin,
                upper.sign,
                upper.margin,
                band.zero(),
                band.escalate()
            )
        });
    let source = record_escalation(Indeterminate {
        margin,
        band,
        predicate: key,
        terminal_sliver: false,
    });
    name.escalation(source, Mint(()))
}

/// **One reading at both ends of a length known from two sides**, over a box:
/// `below` and `above` settle it there, and it rises or falls with the length, so
/// a member's own lies between the two.
///
/// **A refusal is final only where both ends are in band throughout, on one side
/// of zero**: every member's reading is then in band too. Where one end is
/// decided, or refused in a way that a smaller box may settle, a member whose
/// length is near that end may decide. The refusal handed back says so
/// ([`Reopened`]), and so does its escalation on the record.
///
/// It is the lower end's where that left an escalation, and else the upper's. An
/// end can refuse and leave none, its sign decided and taken back by a slack: with
/// the other end decided, the refusal is an escalation under `name` on that end's
/// margin, which `refuse` makes the caller's own.
///
/// # Errors
///
/// That refusal.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: whether one end's refusal is final rests on the other end's run"
)]
pub fn at_both_ends<N: Names, E: crate::decision::Reopened>(
    name: N,
    (below, above): (
        impl FnOnce() -> Result<Decided, E>,
        impl FnOnce() -> Result<Decided, E>,
    ),
    refuse: impl FnOnce(N::Escalation) -> E,
    band: Band,
) -> Result<(Decided, Decided), E> {
    // The side of zero that a run's readings are all in band on, throughout.
    let throughout = |run: &Detached| {
        let log = run.recorded();
        let side = |left: &Escalation| {
            let (lo, hi) = left.source.margin.ends()?;
            let one_side = lo > 0.0 || hi < 0.0;
            (left.source.terminal_sliver && one_side).then_some(lo > 0.0)
        };
        let first = side(log.escalations.first()?)?;
        let all = log.escalations.iter().all(|left| side(left) == Some(first));
        (all && !log.left_open().on_no_margin()).then_some(first)
    };
    let escalates = |run: &Detached| !run.recorded().escalations.is_empty();
    let (lower, mut under) = detached(below);
    let (upper, mut over) = detached(above);
    let last = throughout(&under).is_some_and(|side| throughout(&over) == Some(side));
    match (lower, upper) {
        (Ok(lower), Ok(upper)) => {
            splice(under);
            splice(over);
            Ok((lower, upper))
        }
        (Err(why), _) if escalates(&under) => {
            // The upper end only said whether this one is final.
            over.recorded = Recorded::default();
            if !last {
                under.a_split_may_decide();
            }
            splice(under);
            splice(over);
            Err(if last { why } else { why.reopened() })
        }
        (_, Err(why)) if escalates(&over) => {
            over.a_split_may_decide();
            splice(under);
            splice(over);
            Err(why.reopened())
        }
        (Err(why), Err(_)) => {
            splice(under);
            Err(why)
        }
        (Ok(decided), Err(_)) | (Err(_), Ok(decided)) => {
            splice(under);
            splice(over);
            let source = record_escalation(Indeterminate {
                margin: decided.margin,
                band,
                predicate: name.predicate(),
                terminal_sliver: false,
            });
            Err(refuse(name.escalation(source, Mint(()))))
        }
    }
}

/// **Runs `work` under a frame of its own and discards what the frame
/// recorded** — the door for readings that decide nothing a census must
/// see. Every decision `work` takes classifies through the one body, so
/// its K samples reach the installed sink under their own predicate
/// names; its verdicts and escalations land in the scope's frame, which
/// is dropped on the way out, so the caller's frame receives neither.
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
/// `ledger_row` is the obligation [`decide_flagged`] carries: the audit
/// row in `docs/predicate-dimension-audit.md` that argues why the
/// readings are taken outside the log.
pub fn unlogged<R>(ledger_row: &'static str, work: impl FnOnce() -> R) -> R {
    unlogged_recording(ledger_row, work).0
}

/// [`unlogged`]'s one body: `work` under a frame of its own, and what
/// that frame recorded, which reaches no frame of the caller's.
fn unlogged_recording<R>(ledger_row: &'static str, work: impl FnOnce() -> R) -> (R, Recorded) {
    let _ = ledger_row;
    #[cfg(feature = "sym-revalue-testing")]
    let _off = off_the_record::Scope::enter(ledger_row);
    let scope = Bracket::open();
    let out = work();
    (out, scope.finish())
}

/// **Whether a decision taken now is a question's step, on no node's
/// record**, and which question's: in an unlogged scope ([`unlogged`],
/// [`unlogged_but_escalations`], [`check_unlogged`]), or inside an attempt
/// of [`read_in_turn_with`], whose answer is recorded and whose steps are
/// not. It is what the symbolic recorder tags its decisions with
/// (`sym::revalue::Decision::off_record`), since it takes every decision
/// and not the log's alone. An unlogged scope's verdicts reach no frame of
/// the caller's, so neither does one of a scope inside it, and the outermost
/// scope or attempt is the question.
///
/// It does not hold of every decision that no record keeps: a run under
/// [`detached`] whose recording the caller drops is unmarked, since the door
/// does not know that it will be
/// (`work/scalar/a-reading-dropped-by-detached-stays-on-the-symbolic-layers-decision-log.md`).
#[cfg(feature = "sym-revalue-testing")]
pub(crate) mod off_the_record {
    use std::cell::Cell;

    use crate::sym::revalue::Question;

    thread_local! {
        static DEPTH: Cell<usize> = const { Cell::new(0) };
        /// The question this thread opened last.
        static ASKED: Cell<Question> = const { Cell::new(Question { number: 0, name: "" }) };
    }

    /// Opens the question `name`, where none is open: an unlogged scope's
    /// ledger row, or what an attempt answers.
    pub(super) fn opens(name: &'static str) {
        if here().is_none() {
            ASKED.with(|a| {
                let number = a.get().number + 1;
                a.set(Question { number, name });
            });
        }
    }

    /// An unlogged scope, open until dropped.
    pub(super) struct Scope(());

    impl Scope {
        pub(super) fn enter(name: &'static str) -> Self {
            opens(name);
            DEPTH.with(|d| d.set(d.get() + 1));
            Self(())
        }
    }

    impl Drop for Scope {
        fn drop(&mut self) {
            DEPTH.with(|d| d.set(d.get() - 1));
        }
    }

    pub(crate) fn here() -> Option<Question> {
        let open = DEPTH.with(Cell::get) > 0 || super::ATTEMPTS.with(Cell::get) > 0;
        open.then(|| ASKED.with(Cell::get))
    }
}

/// **What a search's reading of one candidate came to**, said by the pass
/// that decided it ([`read_candidate`]): never inferred from an empty list
/// of findings, which a candidate answered elsewhere leaves too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "the search says which candidates are clear, and the record names the rest"]
pub enum CandidateRead {
    /// Every reading the answer rests on decided, and the candidate holds
    /// nothing the search asks for.
    Clear,
    /// The search's own question is answered yes of it. Each search asks
    /// something else: that two cells touch, or that no direction parts two
    /// faces, which does not say that they meet.
    Stands,
    /// Not decided: a reading the answer rests on refused, or none is
    /// built. A pass says so itself, so that a refusal never reads as a
    /// pair that stands.
    Unread,
    /// Not decided, and a margin in band says so on the record: what
    /// [`read_candidate`] makes of a candidate its pass left unread, or read
    /// clear, over an escalation. No pass answers it.
    Undecided,
}

impl CandidateRead {
    /// The answer to a question decided yes or no: whether the candidate
    /// `stands`.
    pub const fn of(stands: bool) -> Self {
        if stands { Self::Stands } else { Self::Clear }
    }

    /// Whether the search has its answer: clear, or found.
    #[must_use]
    pub const fn answered(self) -> bool {
        match self {
            Self::Clear | Self::Stands => true,
            Self::Unread | Self::Undecided => false,
        }
    }
}

/// **Opens one query of a search** ([`Mark`], [`MarkItem::Searched`]),
/// before its candidates are read ([`read_candidate`]). It says that the
/// search ran and nothing of what its boxes handed on: which candidates a
/// query hands on depends on the box's width by construction, so the
/// record's list of a search is the candidates its passes did not find
/// clear. Nothing where no frame is open.
pub fn mark_search(site: SearchSite) {
    push_mark(site.0, MarkItem::Searched);
}

/// Pushes one mark of this thread's role on the open frame, if any.
fn push_mark(site: Site, item: MarkItem) {
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.recorded.marks.push(Mark {
                before: top.recorded.verdicts.len(),
                site,
                item,
                role: current_role(),
            });
        }
    });
}

/// **Reads one candidate of a search: does it stand?** The record holds
/// that answer for every candidate of `site`.
///
/// **Clear leaves nothing.** A pruning query passes a candidate by without
/// a word. One it hands on and `work` then decides [`CandidateRead::Clear`]
/// is the same answer, found later: over a parameter box, every member has
/// the candidate clear, whichever step said so, and a search that steers what
/// is built does nothing for it, as for one its boxes pass by. Its verdicts would be rows
/// a wide leaf has and its `f64` witness cannot, and part two records of
/// one build.
///
/// **Any other opens with the candidate's name** ([`MarkItem::Named`]: what
/// its reading came to, with the `site` and `pair`),
/// before everything `work` recorded, and ends with [`MarkItem::Closed`].
/// The name is compared, by the certificate and by the comparison that names
/// a difference: where one record holds it and the other passes the place
/// by, the other run decided the candidate
/// clear, and the search's question has turned between them.
///
/// `pair` is the candidate's place in the lists the search reads, which
/// two runs of one build hold alike, and a search reads its candidates in
/// ascending order of it: that order says which of two names at one place
/// the other run lacks.
///
/// **A pair that stands is asked at every member, or it does not matter
/// that it is not.** Clear is decided for every member of a leaf; that a
/// pair stands says nothing of a member whose boxes pass it by. Where the
/// witness and the leaf both hold its name their records agree, and that
/// member is certified unread. So each search owes one of two things:
///
/// - its yes says that the two cells touch, within the pad that its boxes
///   are widened by, so that the boxes of every member that has it meet; or
/// - what the caller does for a pair that stands comes to the same as for
///   one never asked: it refuses, so that no leaf certifies, or it takes the
///   longer of two roads to one answer.
///
/// A yes about the carriers alone is neither: two faces of one plane may lie
/// anywhere on it.
///
/// The candidate goes whole or stays whole, in order. It stays wherever it
/// stands, and wherever an escalation was recorded, whatever `work`
/// answered: an escalation is the subdivision driver's cue, and what it
/// rests on stays beside it. K samples reach the installed sink as they are
/// taken, so a margin near the band on a clear candidate is a sample like
/// any other.
///
/// A search inside `work` counts too: where it left a candidate of its own
/// unread, the answer rests on that one, and a clear answer over it is
/// unread. **One that stands does not**: `work` says that it reached a yes,
/// and what else it left undecided takes no yes back (a shell that one ray
/// places and another could not). What was left is on the record inside the
/// candidate, by its own name or its escalation, and splits the leaf from
/// there. "Not certainly clear" is no yes, and a search that can say no
/// more answers through [`screen_candidate`].
///
/// A question inside `work` that ended without an answer on no margin
/// ([`unanswered`]) counts as such a candidate does.
///
/// An unread candidate is a question left undecided with no escalation to
/// say so. Handed on by a wide leaf's boxes alone, its name is what says the
/// leaf did not decide it, and the leaf is split (`editor_core::drive`).
///
/// **Whatever a search decides about a candidate it decides inside `work`**,
/// a reading that follows from the answer included, so that no verdict of a
/// search lies between two candidates: there it would be told as a turn of
/// the next.
///
/// `work` returns its answer beside its value. Costs two marks, three
/// lengths read, and a truncation: the open frame records as it always
/// does, and no frame is opened.
///
/// The caller owes that no reading `work` takes is kept for a later
/// candidate to read off (a value computed once and shared logs in whoever
/// asks first), or the later one's record lacks it. A value held through
/// [`replay_or_derive`] is no such reading: it leaves its derivation's
/// record with every asker. Nor is one left through [`leave_once`], which
/// the first asker that the record keeps holds.
///
/// A conclusion about the clear candidate itself may be kept (the pair is
/// apart) for a later step to skip it by. That it is clear holds for every
/// member, so the step it spares is one that could only have found nothing
/// there. Whoever keeps one says at its site what a lane whose query never
/// handed the candidate on does at that later step instead.
pub fn read_candidate<R>(
    site: SearchSite,
    pair: [usize; 2],
    work: impl FnOnce() -> (CandidateRead, R),
) -> R {
    let before = FRAMES
        .with(|f| (f.borrow().last()).map(|top| (top.id, top.recorded.verdicts.len(), top.here())));
    let named = |read| MarkItem::Named(read, pair.map(place));
    // The name says nothing of the reading until the reading is done.
    push_mark(site.0, named(CandidateRead::Stands));
    let (read, out) = work();
    push_mark(site.0, MarkItem::Closed);
    if let Some((id, verdicts, since)) = before {
        FRAMES.with(|f| {
            let mut frames = f.borrow_mut();
            let Some(top) = frames.last_mut().filter(|top| top.id == id) else {
                return;
            };
            let marks = since.marks;
            // A search inside `work` that left a candidate of its own unread
            // left this one's answer resting on it.
            let Rests { escalated, unread } = top.rests_since(&since);
            let kept = &mut top.recorded;
            let read = match read {
                CandidateRead::Stands => return,
                CandidateRead::Clear if !escalated && !unread => {
                    kept.verdicts.truncate(verdicts);
                    kept.marks.truncate(marks);
                    // What a reading left inside the candidate is gone with
                    // it: the candidate's name is a mark, so each was left at
                    // more marks than stood before it.
                    top.left.retain(|_, left| left.marks <= marks);
                    return;
                }
                CandidateRead::Clear | CandidateRead::Unread if !escalated => CandidateRead::Unread,
                _ => CandidateRead::Undecided,
            };
            if let Some(name) = kept.marks.get_mut(marks) {
                name.item = named(read);
            }
        });
    }
    out
}

/// **[`read_candidate`] by a reading that can refuse**: a candidate whose
/// reading refused is unread, and the refusal is the caller's.
///
/// # Errors
///
/// `work`'s.
pub fn try_candidate<R, E>(
    site: SearchSite,
    pair: [usize; 2],
    work: impl FnOnce() -> Result<(CandidateRead, R), E>,
) -> Result<R, E> {
    read_candidate(site, pair, || match work() {
        Ok((read, out)) => (read, Ok(out)),
        Err(refused) => (CandidateRead::Unread, Err(refused)),
    })
}

/// **[`read_candidate`] by a screen that answers clear or not**: `work`
/// says whether the candidate is clear, beside its value. `Some(true)` is
/// clear, `Some(false)` is not with every reading taken, and `None` is not
/// where a reading was refused, or was never built, with no margin to say so.
///
/// "Not certainly apart" holds of the last two alike, and only the first of
/// them is an answer. So a candidate not clear stands where every margin the
/// screen read decided, and is unread at a `None`, and wherever something
/// under it is left undecided: an escalation, or a candidate that a search
/// inside `work` left unread. A caller that has only a `bool` in hand has
/// lost the refusal already, and owes the reading that kept it.
pub fn screen_candidate<R>(
    site: SearchSite,
    pair: [usize; 2],
    work: impl FnOnce() -> (Option<bool>, R),
) -> R {
    read_candidate(site, pair, || {
        let ((clear, out), undecided) = rests_undecided(work);
        let read = match clear {
            Some(true) => CandidateRead::Clear,
            Some(false) if !undecided => CandidateRead::Stands,
            Some(false) | None => CandidateRead::Unread,
        };
        (read, out)
    })
}

/// **A reading held for several askers**, by which a frame knows whether it
/// holds the reading's record ([`leave_once`]). It is in no record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct HeldReading(u64);

impl HeldReading {
    /// One no other holder has.
    #[must_use]
    pub fn mint() -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Self(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
}

/// **Leaves a held reading's record in the open frame once**: `leave`, which
/// records it, runs unless the frame holds the record already.
///
/// A frame's record says what was decided, and a reading asked for again
/// decides nothing new. A record left inside a clear candidate goes with the
/// candidate ([`read_candidate`]), so the next asker leaves it again: which
/// asker holds it is the first that the record keeps, and two runs that keep
/// the same askers hold it at one place. An inner frame does not know what
/// its outer one holds, and is left its own.
///
/// **What the reading left undecided is every asker's.** Its escalation is
/// on the record once, with the first asker, and one that comes later in the
/// frame rests on it as much: a clear answer over it is
/// [`CandidateRead::Undecided`], as the first one's is. (No leaf certifies
/// over a frame that holds an escalation, so the later name costs no
/// certificate; without it, that asker would be dropped as clear.) The first
/// asker is never dropped from under it: a candidate that holds an
/// escalation is not clear, and what is taken back or superseded later is a
/// frame of its own (an attempt's, [`detached`]'s), whose `left` goes with
/// it, so that the next asker outside leaves the reading, its escalation
/// included.
///
/// **A reading asked for in an inner frame and again in its outer one is on
/// the outer record twice**, once where the inner frame was spliced and once
/// at the later ask. A leaf and its witness do that alike: which asks leave
/// it is read off the frames and the asks the record keeps, and a clear
/// candidate, which one of the two may lack, takes back what it left.
///
/// The askers owe one thread and one order, as a frame does: a reading served
/// to a pool's workers is replayed to each ([`replay_or_derive`]).
pub fn leave_once(reading: HeldReading, leave: impl FnOnce()) {
    let since = FRAMES.with(|f| {
        let mut frames = f.borrow_mut();
        let Some(top) = frames.last_mut() else {
            return Some(None);
        };
        let Some(LeftOnce { rests, .. }) = top.left.get(&reading) else {
            return Some(Some(top.here()));
        };
        top.again.escalated += usize::from(rests.escalated);
        top.again.unread += usize::from(rests.unread);
        None
    });
    let Some(since) = since else { return };
    leave();
    FRAMES.with(|f| {
        if let Some((top, since)) = f.borrow_mut().last_mut().zip(since) {
            let left = LeftOnce {
                marks: top.recorded.marks.len(),
                rests: top.rests_since(&since),
            };
            top.left.insert(reading, left);
        }
    });
}

/// An index as a mark holds it.
fn place(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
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
    #[cfg(feature = "sym-revalue-testing")]
    let _off = off_the_record::Scope::enter(ledger_row);
    let scope = Bracket::open();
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

/// **What a run left undecided**, held by [`undecided_in`] for the readings
/// that later rest on what the run made.
#[derive(Clone, Debug)]
pub struct Undecided(Recorded);

impl Undecided {
    /// Records what was left open in the scope open now, all that
    /// [`Recorded::left_open`] reads of the run. Any number of readings may
    /// rest on one run, each in a scope of its own, so each records it.
    pub fn stand(&self) {
        self.0.leaves_open(|read| !read.answered());
    }
}

/// **A run whose value outlives the scope it is read in**: `work`'s value,
/// and what it left undecided where it left anything. The run records as it
/// would by itself. A cache that hands the value to a second reading has it
/// record the rest too ([`Undecided::stand`]): the first reading's scope may
/// have been set aside, and what it left open with it.
pub fn undecided_in<R>(work: impl FnOnce() -> R) -> (R, Option<Undecided>) {
    let scope = Bracket::open();
    let out = work();
    let mut recorded = scope.finish();
    relog(&recorded);
    recorded.keep_open();
    (
        out,
        recorded.left_open().any().then_some(Undecided(recorded)),
    )
}

/// **Whether a run rests on anything undecided**, beside its value: any of what
/// [`LeftOpen`] holds. The run records in the frame open
/// now as it would by itself, so a reading that several runs share is left
/// once ([`leave_once`]), and each run that asks for it rests on what it left
/// undecided, whichever asked first.
///
/// `false` with no frame open: nothing is recorded there, so nothing says what
/// was left.
pub fn rests_undecided<R>(work: impl FnOnce() -> R) -> (R, bool) {
    let since = FRAMES.with(|f| f.borrow().last().map(Frame::here));
    let out = work();
    let undecided = FRAMES.with(|f| {
        let frames = f.borrow();
        (frames.last().zip(since.as_ref())).is_some_and(|(top, since)| {
            let Rests { escalated, unread } = top.rests_since(since);
            escalated || unread
        })
    });
    (out, undecided)
}

/// **A run behind a test that was asked before it**, `test` held off the record
/// ([`Wanting::reading`]). `keeps`, handed the run's value and whether it rests
/// on anything undecided ([`rests_undecided`]), says whether the answer rests on
/// the test as well. Where it does, the test's reading stands ahead of all that
/// the run left undecided, as it was asked. So it does where the run
/// rests on a shared reading that an earlier run left already and adds nothing
/// of its own: the test stands after that reading and where it was asked. A run
/// behind a test inside another keeps the outer order, each test ahead of its
/// own run.
///
/// **What the order gives.** The subdivision driver goes by the first opening
/// alone, which says whether a smaller box may decide. So a test that a split may
/// settle is not hidden behind a sliver of the run's own.
///
/// *Not yet*: the test and the run are two ways to one answer, so what they leave
/// open is final only where both are, as [`read_in_turn`] has it of several
/// attempts. A test that is a sliver stands ahead of a run that a smaller box may
/// settle, and the leaf is refused whole
/// (`work/leafrecord/a-sliver-asked-first-refuses-a-leaf-that-the-reading-behind-it-would-settle.md`).
///
/// The run is read in the frame open now and not in one of its own, which would
/// leave a reading that two such runs share once for each ([`leave_once`]). With
/// no frame open nothing is recorded, as by plain asking.
pub fn read_behind<R>(
    test: Wanting,
    run: impl FnOnce() -> R,
    keeps: impl FnOnce(&R, bool) -> bool,
) -> R {
    let ahead = FRAMES.with(|f| f.borrow().last().map(|top| top.recorded.escalations.len()));
    let (out, undecided) = rests_undecided(run);
    if keeps(&out, undecided)
        && let Some((ahead, source)) = ahead.zip(test.speaks())
    {
        FRAMES.with(|f| {
            if let Some(top) = f.borrow_mut().last_mut() {
                (top.recorded.escalations).insert(ahead, Escalation { source });
            }
        });
    }
    out
}

/// **One check named for the recorder and NOT logged**: [`unlogged`]
/// around a single classification. Its sites are a ruled decision that
/// is not part of what a certificate states, such as `geom_brep`'s
/// pcurve schedule on a `Harmonic` row, which cross-checks check 4's
/// closed form at the driver's point witness and not at the box leaf
/// (C4; ledger row F20), and limb 2's image-miss tell, which names a
/// refusal the certificate has already made (ledger row F21).
///
/// A check's outcome is a reading: inside an attempt of [`read_in_turn`]
/// its escalation is handed to the frame around it (and nothing else of
/// it is), so the door sees an answer built past it. A choice's scope
/// ([`steer`], an [`unlogged`] reader of choices) hands on nothing: no
/// outcome of it is a reading.
pub fn check_unlogged<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, N::Escalation> {
    let key = name.predicate();
    let (read, recorded) =
        unlogged_recording(ledger_row, || classify(key, Margin::of(margin), band));
    if in_attempt() {
        FRAMES.with(|f| {
            if let Some(top) = f.borrow_mut().last_mut() {
                top.recorded.escalations.extend(recorded.escalations);
            }
        });
    }
    read.map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// **Why an attempt of [`read_in_turn`] did not answer**.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttemptEnd {
    /// It met a reading the band did not decide over the run's scalar,
    /// on this margin: a narrower box may decide it.
    Undecided(Indeterminate),
    /// It met a reading that did not settle and carries no margin (an
    /// enclosure straddling zero by its own rounding): a narrower box may
    /// settle it, and there is no margin to record.
    Unsettled,
    /// It read nothing, on no margin: a graze, a limit no tolerance moves, a
    /// face that offers no aim. It does not say that every member of the run's
    /// box reads nothing too: [`crate::ladder::climb_any`] and its kin end
    /// every refusal so, one that the box's width lost among them. So a
    /// question that ends on it says that it went unanswered ([`ask`]).
    Unread,
    /// **A claim that every member of the run's box is refused alike**, on
    /// readings decided over the whole box. The width lost nothing there, so a
    /// question that ends on it leaves nothing on the record ([`ask`]): a
    /// caller that answers another way answers as each member does.
    ///
    /// The reader that ends an attempt so owes the argument, from the type of
    /// its refusal: a refusal that the width may have made is
    /// [`Self::Unsettled`]. A false claim lets a leaf certify over a member that
    /// reads what the box did not. The door takes it only where the attempt
    /// left nothing open; over a reading left open it stands as
    /// [`Self::Unread`].
    Decided,
}

impl From<Indeterminate> for AttemptEnd {
    fn from(source: Indeterminate) -> Self {
        Self::Undecided(source)
    }
}

/// An attempt's ending is where its escalation leaves the family.
impl<D: crate::decision::Decision> From<crate::decision::Escalation<D>> for AttemptEnd {
    fn from(escalation: crate::decision::Escalation<D>) -> Self {
        Self::Undecided(escalation.erased())
    }
}

/// **An attempt of [`read_in_turn`] that ended without answering**: why,
/// and what the reader keeps of it for a refusal's payload
/// ([`Unanswered`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Ended<R> {
    /// Why it did not answer.
    pub ending: AttemptEnd,
    /// What the reader keeps of it, should no attempt answer.
    pub report: R,
}

/// **A question no attempt of [`read_in_turn`] answered**: each
/// attempt's ending beside its report, for a refusal's payload. It is
/// never an answer: a caller that goes on from it by other means is a
/// reader of the door's kind outside it.
#[derive(Debug, Clone, PartialEq)]
pub enum Unanswered<R> {
    /// Some attempt ended on a reading a narrower box may decide. The
    /// escalation is the question's own and is on the open frame.
    Escalated {
        /// The escalation recorded ([`read_in_turn`] says which).
        escalation: Indeterminate,
        /// Each attempt's ending and report, in the question's order.
        attempts: Vec<(AttemptEnd, R)>,
    },
    /// No attempt ended on a margin: each read nothing, or did not
    /// settle on no margin (an enclosure that straddles by its own
    /// rounding). Nothing is recorded. It is no claim that the question
    /// reads nothing at every member: an [`AttemptEnd::Unsettled`]
    /// ending is one a narrower box may settle. The caller refuses in
    /// its own type; a driver reads that refusal as a typed failure of
    /// the node, which it bisects as it bisects any failure it does not
    /// prove definite over the box (`editor_core::drive`'s
    /// `Unsettled::Failed`), so no escalation is needed for the leaf to
    /// be refined. Before this door the side reader's volume ran on the
    /// node's own frame: a volume that straddled left its two decided
    /// end checks there, and where the witness's side came from the
    /// volume too, one of them turned against the witness's and the
    /// drive refused the leaf as a flip (`FlipCrossing`), though a
    /// straddle is no flip. Here those checks leave with the attempt,
    /// nothing turns, and the leaf bisects.
    Unrecorded {
        /// Each attempt's ending and report, in the question's order.
        attempts: Vec<(AttemptEnd, R)>,
    },
}

impl<R> Unanswered<R> {
    /// Each attempt's ending and report, in the question's order.
    #[must_use]
    pub fn into_attempts(self) -> Vec<(AttemptEnd, R)> {
        match self {
            Self::Escalated { attempts, .. } | Self::Unrecorded { attempts } => attempts,
        }
    }
}

/// **THE READER DOOR**: one question read off sufficient readings tried
/// in turn, where the first that answers decides it, and the record
/// holds the answer once and nothing of the route (ERROR-DESIGN E6). It
/// is the one place code may catch an undecided reading and try
/// another.
///
/// Each item of `attempts` is read by `attempt` under a frame of its own
/// that is dropped whatever it ends in, so no verdict or mark of any
/// attempt, abandoned or answering, reaches the frame open around the
/// door, and no escalation of an abandoned one; its K samples reach the
/// sink, which is no record.
///
/// **No leaf certifies on an answer read from a sign not definite over
/// it.** Every undecided reading the funnel classifies inside an attempt
/// is in its frame (`classify` and the gate doors mint into it;
/// [`check_unlogged`] hands its escalation on while an attempt is open).
/// An attempt that answers over a frame holding escalations caught an
/// undecided reading and answered past it: its answer is the reader's,
/// and those escalations are recorded beside it, so the node holds them
/// and the leaf does not certify (the driver reads a node's first
/// escalation as its reason). An attempt that ends over a frame holding
/// one ended undecided on the first: a claim of [`AttemptEnd::Unread`]
/// or [`AttemptEnd::Unsettled`] does not hide the reading. A reading
/// whose escalation a definite reading superseded inside the attempt
/// ([`splice_superseded`], a ladder answering past a kept rung) is not
/// in the frame, and the answer does not rest on it.
///
/// **What is recorded**: the answer, once; of the answering attempt, its
/// escalations and nothing else; of an abandoned attempt, nothing.
///
/// **The recorded answer is all the reader hands its caller.** The
/// answer is a [`Sign`]: the door records it as one verdict under
/// `name`, in the caller's role, and returns that sign and nothing
/// else. A reader whose answer is more than a sign, or that hands back a
/// value beside it, reads through [`read_in_turn_with`]. Where no attempt answers, the reports are for a refusal's
/// payload ([`Unanswered`]).
///
/// **Unanswered**: every attempt was read, serially on this thread,
/// since only an answer stops the turn. Where some attempt ended
/// [`AttemptEnd::Undecided`], ONE escalation is recorded, the question's:
/// named `name`, on the margin of the first such ending in the
/// question's own order, terminal (no subdivision decides it) only
/// where everything the attempts left undecided was, a ladder's kept rungs
/// among it: any of them could have answered. One that did not settle is
/// never terminal, whether an attempt declares it
/// ([`AttemptEnd::Unsettled`]) or a ladder kept it, and nor is a poisoned
/// margin: a smaller box may leave neither. The set of endings is the run's, not the
/// order's, so the escalation is a function of what the run's scalar
/// reads. Otherwise nothing is recorded ([`Unanswered::Unrecorded`]).
///
/// **What an attempt can carry out of the door.** `R`, an ended
/// attempt's report, reaches the caller only inside [`Unanswered`], so
/// only where no attempt answered: it is a refusal's payload, never an
/// input to an answer. `F`, a fault, stops the door: the caller refuses
/// on it. A capture the attempt writes (a `Cell`, a `&mut`) is outside
/// what the door can see, so the door's contract is the caller's to
/// keep there: an attempt hands nothing out through a capture that the
/// caller builds from. The earlier attempts' endings and reports are
/// what a later attempt may read ([`read_in_turn_after`]).
///
/// **Edges.** An empty `attempts` records nothing and answers
/// [`Unanswered::Unrecorded`] with no attempt. `name` is the record's
/// key: a `name` equal to a funnel predicate's would put the door's
/// answer and escalation under that predicate, two questions under one
/// name, so a caller names its question for itself (`topo`'s
/// `side_reader::SideAtInfinityRead::Side`). An attempt may end [`AttemptEnd::Undecided`]
/// on an [`Indeterminate`] the funnel did not mint (built by hand, or
/// carried from another run): the door takes it at its word, as the
/// ending and, where it is the first, as the question's escalation's
/// margin; nothing checks where it came from. A [`check_unlogged`]
/// inside a [`steer`] or [`unlogged`] scope inside an attempt hands its
/// escalation to that scope's bracket, the innermost, which the scope
/// drops: the attempt does not see it, and an answer may stand past it.
/// Such a nesting is a reading taken inside a choice, which the door
/// cannot tell from a choice's own decision
/// (`work/attempts/a-check-unlogged-nested-in-a-choice-scope-inside-an-attempt-is-dropped-with-that-scope.md`).
///
/// An attempt that returns `Err(fault)` stops the door with that fault:
/// a refusal of the question itself (a corrupt input), not a reading.
/// The escalations the faulting attempt met are recorded, since the
/// fault may rest on them; nothing else of any attempt is.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
pub fn read_in_turn<I, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I) -> Result<Result<Sign, Ended<R>>, F>,
) -> Result<Result<Sign, Unanswered<R>>, F> {
    read_in_turn_after(name, attempts, |item, _| attempt(item))
}

/// **The earlier attempts of a [`read_in_turn_after`] question, as a
/// later attempt may read them**: yes-or-no questions, never a value
/// (the door's doc says why, and what the view cannot hold).
#[derive(Clone, Copy)]
pub struct Earlier<'a, R>(&'a [(AttemptEnd, R)]);

impl<R> Earlier<'_, R> {
    /// How many attempts ended before this one.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no attempt ended before this one.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether some earlier attempt's ending and report answer `yes`.
    pub fn any(&self, mut yes: impl FnMut(&AttemptEnd, &R) -> bool) -> bool {
        self.0.iter().any(|(ending, report)| yes(ending, report))
    }
}

/// **[`read_in_turn`], each attempt able to route on how the earlier
/// ones ended**: the one door, for a reader whose later attempt depends
/// on why the earlier ones did not answer (`topo`'s side reader reads
/// the volume only where no ray kept a pair). An attempt is handed
/// [`Earlier`], a view that answers yes-or-no questions about the
/// earlier attempts' endings and reports and hands out no value of
/// either. A later attempt may ROUTE on it (whether to read at all,
/// which way to read), never answer from it: an answer read off an
/// abandoned attempt's report rests on that attempt's readings, which
/// the record does not hold, and condition 1 fails. The view narrows
/// the hand-off to bits; it cannot stop an attempt from turning a bit
/// into its answer, so that is the caller's to keep, as a capture is.
/// The ending's kind alone does not route the side reader: a ray that
/// kept a pair and one set aside on an unordered crossing both end
/// undecided, and only the first skips the volume. Everything else is
/// [`read_in_turn`]'s.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
pub fn read_in_turn_after<I, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I, Earlier<'_, R>) -> Result<Result<Sign, Ended<R>>, F>,
) -> Result<Result<Sign, Unanswered<R>>, F> {
    let read = read_in_turn_with(name, attempts, |item, earlier| {
        Ok(attempt(item, earlier)?.map(Answered::<Sign, ()>::bare))
    })?;
    Ok(read.map(|answered| answered.answer))
}

/// **What an answer of the reader door says on the record**: the verdict
/// under the question's name, and the verdicts beside it that tell which
/// answer it is where a sign alone does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Says {
    /// The question's verdict.
    pub sign: Sign,
    /// The verdicts after it, each under a name of its own.
    pub beside: [Option<(Predicate, Sign)>; 2],
}

/// **An answer the reader door can record whole**
/// ([`read_in_turn_with`]): a choice what the build does next rests on.
///
/// The implementor owes three things the door cannot check:
/// - [`Self::says`] tells any two values apart. A distinction it leaves
///   out is a choice off the record, on which two runs can part unseen. Two
///   values may say one thing only where every reader takes them for one,
///   and the type's doc says so.
/// - Two answers that are a change of the thing read differ by the sign
///   under one name, so the change reads as a turn. Names that come and
///   go between two answers read as a parting.
/// - The type holds nothing that is no choice: a value goes beside it
///   ([`Value`]).
pub trait Answer: Copy + Eq {
    /// What the record says of this answer.
    fn says(self) -> Says;

    /// Whether this answer carries a value beside it. It is a function of
    /// the answer, so a value's absence says nothing the record does not.
    fn carries(self) -> bool {
        false
    }
}

impl Answer for Sign {
    fn says(self) -> Says {
        Says {
            sign: self,
            beside: [None, None],
        }
    }
}

/// A yes or a no: `Positive` yes, `Negative` no.
impl Answer for bool {
    fn says(self) -> Says {
        let sign = if self { Sign::Positive } else { Sign::Negative };
        sign.says()
    }
}

/// **A value, and not a choice**: what a reader may hand back beside its
/// answer off the record, as any computed value is. A decision its caller
/// takes on it is classified and recorded where it is taken.
///
/// It is implemented for the scalars, a margin's diagnostic and tuples of
/// them, and for no `bool` or bare `Option`, so an unrecorded choice does not
/// fit it by accident: a value that may be absent is a type of its own, whose
/// doc says that no choice is taken on its absence unrecorded. An enum is one
/// only where the [`Answer`] it stands beside says which variant it is, and
/// its `impl` says that.
/// What it cannot see is a choice spelled as a number, or
/// which of several values was handed on: a reader whose attempts can
/// hand on different values says which in its [`Answer`].
pub trait Value {}
impl<T: Real> Value for T {}
impl Value for MarginDiag {}
impl Value for ProofSought {}
impl Value for () {}
impl<A: Value, B: Value> Value for (A, B) {}
impl<A: Value, B: Value, C: Value> Value for (A, B, C) {}

/// **An attempt's answer, and the value it carries**
/// ([`read_in_turn_with`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Answered<A, V> {
    /// The answer, recorded whole.
    pub answer: A,
    /// The value beside it, off the record: there exactly where the answer
    /// [carries](Answer::carries) one.
    pub value: Option<V>,
}

impl<A, V> Answered<A, V> {
    /// An answer that carries no value.
    pub const fn bare(answer: A) -> Self {
        Self {
            answer,
            value: None,
        }
    }

    /// An answer and the value it carries.
    pub const fn with(answer: A, value: V) -> Self {
        Self {
            answer,
            value: Some(value),
        }
    }
}

/// **[`read_in_turn_after`] for an answer that is more than a sign**: the
/// one door's body. The answer states its own verdicts ([`Answer::says`])
/// and the record holds exactly those, once, in the caller's role: the
/// question's under `name`, then the ones beside it. The value an attempt
/// computed comes back beside the answer, off the record ([`Value`]).
/// What the answer rests on undecided stands beside it: an escalation, a
/// candidate that a search left unread with none ([`CandidateRead::Unread`]),
/// and a question that ended on no margin ([`unanswered`]). A candidate left
/// on an escalation ([`CandidateRead::Undecided`]) is not named again: the
/// escalation speaks for it, and where the attempt read past that one, what
/// took its place is on the record (`topo`'s
/// `a_witness_on_a_shell_leaves_no_name_of_one_in_band`). A refusal is on the
/// record itself, so what is left open beside it needs no word of its own.
/// Everything else is [`read_in_turn`]'s.
///
/// # Errors
///
/// The fault an attempt stopped the door with.
///
/// # Panics
///
/// Where an answer's value is there and the answer carries none, or the
/// reverse: a value's presence would be a choice off the record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the reader door's own attempts, each run under a frame of its own"
)]
pub fn read_in_turn_with<I, A: Answer, V: Value, R, F>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut attempt: impl FnMut(I, Earlier<'_, R>) -> Result<Result<Answered<A, V>, Ended<R>>, F>,
) -> Result<Result<Answered<A, V>, Unanswered<R>>, F> {
    let name = name.predicate();
    let mut ended: Vec<(AttemptEnd, R)> = Vec::new();
    // Whether every ending so far is terminal: an undecided one on its
    // margin's flag, one declared unsettled never, an unread one that
    // caught nothing always.
    let mut terminal = true;
    // The same, of whether each lies in the band.
    let mut in_band = true;
    // Whether some ending did not settle, for the attempt around this one.
    let mut open = false;
    // Whether some ending left no margin, for an agreeing ladder around it.
    let mut no_margin = false;
    for item in attempts {
        #[cfg(feature = "sym-revalue-testing")]
        off_the_record::opens(name.name());
        let depth = ATTEMPTS.with(Cell::get) + 1;
        let ((read, unsettled, beside), run) = detached(|| {
            with_attempts(depth, || {
                let read = attempt(item, Earlier(&ended));
                (
                    read,
                    UNSETTLED.with(Cell::get),
                    BESIDE_NO_MARGIN.with(Cell::get),
                )
            })
        });
        let Detached {
            recorded,
            #[cfg(feature = "probe")]
            samples,
        } = run;
        #[cfg(feature = "probe")]
        SINK.with(|s| {
            if let Some(sink) = s.borrow_mut().as_mut() {
                sink.extend(samples);
            }
        });
        let read = match read {
            Ok(read) => read,
            Err(fault) => {
                for escalation in recorded.escalations {
                    record_escalation(escalation.source);
                }
                return Err(fault);
            }
        };
        let undecided = recorded.escalations.first().map(|e| e.source);
        // Of everything the attempt left undecided: a reading that a split
        // may decide could have answered.
        let all_final = !unsettled
            && recorded
                .escalations
                .iter()
                .all(|e| e.source.terminal_sliver);
        let all_in_band = !unsettled && recorded.escalations.iter().all(|e| e.source.in_band());
        let (ending, report) = match read {
            Err(Ended { ending, report }) => (ending, report),
            Ok(read) => {
                assert!(
                    read.answer.carries() == read.value.is_some(),
                    "{name}: an answer's value is there exactly where the answer carries one"
                );
                // An answer over a reading that was left open rests on it: it
                // stands on the frame beside the answer, so no leaf certifies
                // on it.
                recorded.leaves_open(|read| read == CandidateRead::Unread);
                let Says { sign, beside } = read.answer.says();
                for (predicate, sign) in
                    core::iter::once((name, sign)).chain(beside.into_iter().flatten())
                {
                    record_verdict(Verdict {
                        predicate,
                        sign,
                        role: current_role(),
                    });
                }
                #[cfg(feature = "test-support")]
                door_watch::note(name, ended.len());
                return Ok(Ok(read));
            }
        };
        let left_open = unsettled || beside || recorded.left_open().any();
        let ending = match ending {
            AttemptEnd::Decided if left_open => AttemptEnd::Unread,
            ending => ending,
        };
        let (last, inside) = match (ending, undecided) {
            (AttemptEnd::Undecided(source), _) | (AttemptEnd::Unread, Some(source)) => {
                (source.terminal_sliver, source.in_band())
            }
            (AttemptEnd::Unsettled, _) => (false, false),
            (AttemptEnd::Unread, None) | (AttemptEnd::Decided, _) => (true, true),
        };
        terminal &= last && all_final;
        in_band &= inside && all_in_band;
        open |= unsettled || matches!(ending, AttemptEnd::Unsettled);
        no_margin |= beside || matches!((ending, undecided), (AttemptEnd::Unread, None));
        // A claim of `Unread` or `Unsettled` does not hide a reading
        // its frame caught: the attempt ended undecided on the first.
        let ending = match (ending, undecided) {
            (AttemptEnd::Undecided(source), _) | (_, Some(source)) => AttemptEnd::Undecided(source),
            (other, None) => other,
        };
        ended.push((ending, report));
    }
    if open {
        note_unsettled();
    }
    if no_margin {
        BESIDE_NO_MARGIN.with(|b| b.set(true));
    }
    let first = ended.iter().find_map(|(ending, _)| match ending {
        AttemptEnd::Undecided(source) => Some(*source),
        AttemptEnd::Unsettled | AttemptEnd::Unread | AttemptEnd::Decided => None,
    });
    Ok(Err(match first {
        Some(first) => Unanswered::Escalated {
            escalation: record_escalation(Indeterminate {
                predicate: name,
                ..match (terminal, in_band) {
                    (true, _) => first,
                    (false, true) => first.a_split_may_decide(),
                    (false, false) => first.beside_unsettled(),
                }
            }),
            attempts: ended,
        },
        None => Unanswered::Unrecorded { attempts: ended },
    }))
}

crate::decisions! {
    /// What the reader door says for itself ([`unanswered`]).
    pub enum DoorRead {
        /// A question ended without an answer, on no margin.
        Unanswered,
    }
}

/// **Records that a question ended without an answer and left no
/// escalation** (a limit, an enclosure with no margin). Without it, of two
/// questions asked under one name the record would not say which was
/// refused.
pub fn unanswered() {
    answered(DoorRead::Unanswered, Sign::Zero);
}

/// **[`read_in_turn_with`] for a question one attempt answers**: the
/// attempt runs `readings` whole, whatever it reads in what order, and the
/// record holds the answer and none of them. Where it does not answer, the
/// reader's own refusal comes back, and the record holds one escalation
/// for it (`ending`'s, or the first the attempt caught) or says that there
/// was none ([`unanswered`]). It holds nothing of a refusal that every member
/// of the box shares ([`AttemptEnd::Decided`]).
///
/// # Errors
///
/// `readings`' refusal.
pub fn ask<A: Answer, V: Value, E>(
    name: impl Names,
    readings: impl FnOnce() -> Result<Answered<A, V>, E>,
    ending: impl Fn(&E) -> AttemptEnd,
) -> Result<Answered<A, V>, E> {
    let ending = |refusal: &E| Ok(ending(refusal));
    ask_in_turn(name, [readings], |readings| readings(), ending)
}

/// **[`ask`], of whether there is a thing, and the thing**: `readings` finds it
/// or finds that there is none. The record holds whether there is one. Which
/// one, and what it says, is on no record, and another may be found at a member
/// of a box: the caller may name a refusal by it, or go on with it where every
/// one found is the same, and decides nothing on it.
///
/// # Errors
///
/// `readings`' refusal.
pub fn ask_found<A, E>(
    name: impl Names,
    readings: impl FnOnce() -> Result<Option<A>, E>,
    ending: impl Fn(&E) -> AttemptEnd,
) -> Result<Option<A>, E> {
    let mut found = None;
    let any = ask(
        name,
        || {
            found = readings()?;
            Ok(Answered::<bool, ()>::bare(found.is_some()))
        },
        ending,
    )?;
    debug_assert_eq!(any.answer, found.is_some());
    Ok(found)
}

/// **[`ask`] for a question of several attempts in turn**
/// ([`read_in_turn_with`]): the first that answers does, past each that
/// refused ahead of it, and none of their readings stays on the record. The
/// attempts have to read one fact, which is the caller's to argue. Where none
/// answers, the last one's refusal is the question's.
///
/// `ending` says how a refusal ended its attempt, or that it is of the whole
/// question ([`crate::ladder::Aborts`]): no later attempt is asked, and that
/// refusal comes back.
///
/// # Errors
///
/// The last attempt's refusal, or the one that aborts.
///
/// # Panics
///
/// With no attempts.
pub fn ask_in_turn<I, A: Answer, V: Value, E>(
    name: impl Names,
    attempts: impl IntoIterator<Item = I>,
    mut read: impl FnMut(I) -> Result<Answered<A, V>, E>,
    ending: impl Fn(&E) -> Result<AttemptEnd, crate::ladder::Aborts>,
) -> Result<Answered<A, V>, E> {
    let read = read_in_turn_with(name, attempts, |attempt, _| match read(attempt) {
        Ok(answered) => Ok(Ok(answered)),
        Err(report) => match ending(&report) {
            Ok(ending) => Ok(Err(Ended { ending, report })),
            Err(crate::ladder::Aborts) => Err(report),
        },
    })?;
    let ended = match read {
        Ok(answered) => return Ok(answered),
        Err(ended) => ended,
    };
    // Where every attempt was refused as each member's is, nothing was lost.
    if let Unanswered::Unrecorded { attempts } = &ended
        && !(attempts.iter()).all(|(ending, _)| *ending == AttemptEnd::Decided)
    {
        unanswered();
    }
    let Some((_, refusal)) = ended.into_attempts().pop() else {
        unreachable!("a question has an attempt")
    };
    Err(refusal)
}

/// **[`ask`] for a question that takes several readings and refuses on one
/// of them**: a pair of edges, two loops. What `readings` leaves undecided is
/// one escalation ([`Wanting`]), and it stands beside an answer as beside a
/// refusal: a reading that the answer goes past is dropped where it is gone
/// past, by the code that can say why ([`one_sided`], [`Wanting::reading`]).
///
/// A refusal is final only where all that was left undecided is, in what the
/// caller is told as on the record: where a narrower box may decide another
/// of the readings, `soften` says so on the refusal's own.
///
/// # Errors
///
/// `readings`' refusal.
pub fn ask_of_several<A: Answer, V: Value, E>(
    name: impl Names,
    readings: impl FnOnce() -> Result<Answered<A, V>, E>,
    ending: impl Fn(&E) -> AttemptEnd,
    soften: impl FnOnce(E) -> E,
) -> Result<Answered<A, V>, E> {
    ask(
        name,
        || {
            let (read, left) = Wanting::reading(
                "the readings are the question's, and what they leave open is kept below",
                readings,
            );
            let open = left.rests().is_some_and(|left| !left.terminal_sliver);
            read.map_err(|refusal| match ending(&refusal) {
                AttemptEnd::Undecided(source) if source.terminal_sliver && open => soften(refusal),
                _ => refusal,
            })
        },
        &ending,
    )
}

/// **[`ask`] for a question whose refusals are its own readings'**: a
/// ladder answering past a kept rung ([`crate::ladder`]), or runs held by
/// hand and superseded as they are read past. The refusal is on the first
/// reading left undecided.
///
/// `readings` is a `Fn`, so it writes nothing it captured: what the caller
/// goes on from comes back in the answer ([`Answer::says`]) or beside it
/// ([`Value`]), where the record or the type states it. A question that
/// uses up what it reads asks through [`ask`], and argues at its site for
/// anything it hands out otherwise.
///
/// # Errors
///
/// `readings`' refusal.
pub fn asked<A: Answer, V: Value, E>(
    name: impl Names,
    readings: impl Fn() -> Result<Answered<A, V>, E>,
) -> Result<Answered<A, V>, E> {
    ask(name, readings, |_| AttemptEnd::Unread)
}

/// [`asked`] for an answer that carries no value.
///
/// # Errors
///
/// `readings`' refusal.
pub fn asked_bare<A: Answer, E>(
    name: impl Names,
    readings: impl Fn() -> Result<A, E>,
) -> Result<A, E> {
    asked(name, || readings().map(Answered::<A, ()>::bare)).map(|answered| answered.answer)
}

/// The one classification funnel of the kernel: notes `name` for the
/// recorder, classifies `margin` against `band`, and names any
/// indeterminate outcome. Every deciding crate routes its predicates
/// through this function (directly or via a thin crate-local wrapper).
/// Outside [`Probe`] a margin's sign is read inside the one private body
/// that these doors delegate to (`classify_saying`), and nowhere else. That
/// is what makes the funnel greppable.
///
/// The margin is a [`Margin<T>`] **by signature** (D4's margin
/// dimensional convention, clause (i)): the caller states its
/// dimensional argument by choosing a construction door at the site,
/// and every recorded margin is therefore a length in the kernel's
/// internal metres. The newtype is `#[repr(transparent)]` and the doors
/// perform exactly the operation they name, so classification and the
/// recorded stream are bit-identical to the pre-convention bare-`T`
/// seam.
///
/// Cost on the production path: exactly one thread-local `Cell` write
/// per decision (plus, inside an open [`Bracket`], one `Vec` push per
/// outcome); the decision itself is `sign_within` verbatim, so
/// outcomes are bit-identical to an unfunneled classification.
///
/// # Errors
///
/// The [`OpenSign`] from [`Decide::sign_within`], named `name`
/// ([`OpenSign::named`]).
pub fn decide<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, N::Escalation> {
    classify(name.predicate(), margin, band)
        .map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// **[`decide_reported`] for a decision on a size the user may intend that
/// passes only `passes`**: the same classification and record, with an
/// undecided reading tagged with the pass set, so its sized ending
/// offers a tighter tolerance only on the side a smaller tolerance
/// decides passing (D4 ¶1 (i)). A margin in band on a refused side
/// shows no size, and offers none.
///
/// # Errors
///
/// [`decide`]'s, its reading tagged with `passes`.
pub fn decide_passing<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
    passes: SizedPass,
) -> Result<Decided, N::Escalation> {
    classify(name.predicate(), margin, band)
        .map_err(|e| name.escalation(e.undecided_passing(passes), Mint(())))
}

/// **What a claim that a length keeps to a bound answers**
/// ([`decide_bound`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The length is no more than the band's zero past its bound.
    Holds,
    /// The length is past its bound by the band's escalation or more.
    Fails,
}

/// **A claim that a length keeps to a bound**, `≤` or `≥`, decided one
/// sided (DESIGN `[verdicts.bound]`). `within` is how far the length
/// stands on the allowed side of its bound (`bound − value` for `≤`,
/// `value − bound` for `≥`), negative past it. The claim
///
/// - holds where no member of `within` is more than `zero` past the
///   bound, however near the bound it stands and however far inside it
///   others reach;
/// - fails where every member is `escalate` or more past it;
/// - is undecided otherwise.
///
/// For a claim whose answer Zero and definitely inside share, and for no
/// other: a question that those two answer differently (whether there is
/// a gap at all) is [`decide`]'s, whose band stands on both sides. `=` is
/// both claims at once, which is [`decide`]'s Zero.
///
/// **How it reads.** Once, by each scalar's one classifier, against the
/// band with its allowed side read as Zero
/// ([`Against`]), and by no comparison of this
/// door's. Where [`decide`] would answer, this answers as its sign says:
/// `Negative` fails, and the other two hold. Where `decide` would not and the
/// claim holds, this answers besides. What stays undecided is `decide`'s own
/// refusal, whose [`Indeterminate::terminal_sliver`] is then a sliver past
/// the bound.
///
/// **What it leaves** is what one decision leaves at every instrument: one
/// verdict or one escalation under `name`, one sample at a probe build,
/// one entry in the symbolic shape report. A sample whose claim holds
/// between `zero` and `escalate` inside the bound is
/// `Definite(Sign::Zero)` at its own margin, above `band_zero`. **It is no
/// evidence about K**: no refusal stood there, and no choice of K moves
/// the answer. `tools/k-lint` flags nothing on it and leaves it out of its
/// tally of how much of ε a zero uses, and `margin_watch` reads it as
/// one hit at that margin.
///
/// **The verdict is the answer**: `Zero` where the claim holds, and
/// `Negative` where it fails. So a box that reaches the bound leaves what its
/// members leave, on whichever side of it they stand.
///
/// It takes a length read at the scalar alone. One read at a solved place is
/// [`decide_bound_reaching`]'s. No other bound's margin is taken, since none
/// is read rightly here: one that says no more than a side of a length
/// (`Margin::at_most`, `Margin::at_least`) shows a claim by one end, and a
/// decision over two ends asks both.
///
/// # Errors
///
/// [`decide`]'s, where some member may be more than `zero` past the bound
/// and some less than `escalate`, or the margin is invalid.
pub fn decide_bound<T: Decide, N: Names>(
    name: N,
    within: Margin<T>,
    band: Band,
) -> Result<Kept, N::Escalation> {
    classify_bound(name.predicate(), within, band).map_err(|e| name.escalation(e, Mint(())))
}

/// **[`decide_bound`] of a length read at a solved place, at every candidate
/// within `reach` of it** ([`Margin::either_way`]): the claim holds, or
/// fails, where it does at all of them. The refusal is final only where every
/// length within the reach of this one is a sliver past the bound. `None` is
/// a place with no other candidate, read as itself.
///
/// # Errors
///
/// [`decide_bound`]'s, over the two ends of the reach.
pub fn decide_bound_reaching<T: Decide, N: Names>(
    name: N,
    within: Margin<T>,
    reach: Option<crate::solved::Reach>,
    band: Band,
) -> Result<Kept, N::Escalation> {
    classify_bound(name.predicate(), within.either_way(reach), band)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_bound`] on the finding lane: for a comparand whose ledger row
/// says that no construction door fits it, as [`decide_flagged`] is
/// [`decide`]'s. It takes the bare length for that reason: a margin is what
/// a construction door makes. The obligation is [`decide_flagged`]'s.
///
/// # Errors
///
/// As [`decide_bound`].
pub fn decide_bound_flagged<T: Decide, N: Names>(
    name: N,
    within: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Kept, N::Escalation> {
    let _ = ledger_row;
    classify_bound(name.predicate(), Margin::of(within), band)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// The one-sided doors' body, over the one classification body.
fn classify_bound<T: Decide, A: MarginTerms>(
    name: Predicate,
    within: Margin<T, A>,
    band: Band,
) -> Result<Kept, Indeterminate> {
    let kept = |decided: &Decided| match decided.sign {
        Sign::Positive | Sign::Zero => Kept::Holds,
        Sign::Negative => Kept::Fails,
    };
    let said = |decided: &Decided| match kept(decided) {
        Kept::Holds => Sign::Zero,
        Kept::Fails => Sign::Negative,
    };
    let read = || within.sign_within(Against::a_claim(band));
    classify_saying(name, read, |source| source, said).map(|decided| kept(&decided))
}

/// **Which side of the band's far edge a length lies on** ([`decide_past`]).
#[derive(Clone, Debug, PartialEq)]
pub enum BandSide {
    /// At the band's escalation or more: definitely there.
    Past,
    /// Short of it, and the length's sign with it, which the reading did
    /// not ask for.
    Within(InBandSign),
}

/// **The sign of a length read within the band** ([`decide_past`]), as
/// [`decide`] reads it and off the record: a zero, or open. The reading
/// that it comes with does not rest on it.
///
/// A reader that stops on an open sign has only [`Self::escalate`] to
/// refuse with: nothing else here hands out the reading, and that puts it
/// on the record.
#[derive(Clone, Debug, PartialEq)]
pub struct InBandSign(Option<Indeterminate>);

impl InBandSign {
    /// Whether the length is a decided zero.
    #[must_use]
    pub const fn is_zero(&self) -> bool {
        self.0.is_none()
    }

    /// **Escalates on the open sign**: its escalation goes on this thread's
    /// open frame and is handed back, for a reader that met the length as
    /// within the band and then cannot answer beside one. `None` for a
    /// zero, which leaves none.
    pub fn escalate(self) -> Option<Indeterminate> {
        self.0.map(record_escalation)
    }
}

/// **Whether a length lies past the band** (DESIGN `[verdicts]`): the
/// question of a reader that does one thing for every length within the
/// band, wherever in it, as a ray does that meets each edge it passes
/// there. The band forbids deciding a sign inside it, and this asks for
/// none:
///
/// - past, where every member is `escalate` or more;
/// - within, where every member is less;
/// - undecided, where the members lie on both sides of `escalate`, which a
///   smaller box may decide, or the length is invalid.
///
/// For a reader that answers differently for a zero and a length in the
/// sliver band, the question is the length's sign, and [`decide`]'s. The
/// length is a magnitude, on [`decide_magnitude`]'s precondition.
///
/// **What it leaves** is one verdict or one escalation under `name`:
/// [`Sign::Positive`] past the band and [`Sign::Zero`] within it. A length
/// within it is classified once more, for the sign it carries
/// ([`InBandSign`]), which leaves nothing on the record and no sample.
///
/// **Its sample is evidence about K**, unlike a claim's
/// ([`decide_bound`]): K·ε is the one threshold it is read against, and
/// another K moves a length near it to the other answer. So a length
/// within the band is a `SampleOutcome::Within`, and past ε
/// `tools/k-lint` counts it with the margins in band, which is what it is,
/// whatever its reader made of it.
///
/// # Errors
///
/// An enclosure across the band's escalation, never terminal, or an
/// invalid length.
///
/// # Panics
///
/// On a definite `Negative`, which the precondition rules out.
pub fn decide_past<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    length: Margin<T, A>,
    band: Band,
) -> Result<BandSide, N::Escalation> {
    past_by(name, band, |against| length.sign_within(against))
}

/// **[`decide_past`] of a length known by a floor and an upper bound**, one
/// decision over the two: [`decide_measured`]'s, asked where the length lies
/// against the band and not whether it is zero.
///
/// - The upper bound `within` the band shows the length within it, and
///   nothing else shows that: a floor short of the band does not say how
///   long the length is.
/// - The `floor` past the band shows the length past it, and nothing else
///   does. It is read only where the upper bound has not answered.
/// - Otherwise it is undecided, over the two ends.
///
/// So over a box a floor read loosely costs nothing where the upper bound
/// answers at every member. The floor is held in `T`, where
/// [`Margin::at_least`] takes an `f64`. A poisoned one shows nothing.
///
/// # Errors
///
/// [`decide_past`]'s, over the two ends.
pub fn decide_past_between<T: Decide, N: Names>(
    name: N,
    floor: T,
    within: Margin<T, UpperBound>,
    band: Band,
) -> Result<BandSide, N::Escalation> {
    past_by(name, band, |against| {
        within.measured_within(|| floor, against)
    })
}

/// The one body of the doors that ask whether a length lies past the band,
/// `read` its reading against what is asked: the side, and where it is
/// within, its sign, off the record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the sign of a length that was read for its side of the band (ledger row F92)"
)]
fn past_by<N: Names>(
    name: N,
    band: Band,
    read: impl Fn(Against) -> Result<SettledSign, OpenSign>,
) -> Result<BandSide, N::Escalation> {
    let predicate = name.predicate();
    let Decided { sign, margin, .. } =
        classify_as(predicate, || read(Against::past(band)), |source| source)
            .map_err(|e| name.escalation(e, Mint(())))?;
    Ok(match sign {
        Sign::Positive => BandSide::Past,
        Sign::Zero => {
            let sign = sealed(|| read(band.into())).dropped_under("F92");
            BandSide::Within(InBandSign(sign.err().map(|open| open.named(predicate))))
        }
        Sign::Negative => unreachable!(
            "`{predicate}` decided a length Negative (margin {margin:e}, band ({:e}, {:e}))",
            band.zero(),
            band.escalate()
        ),
    })
}

/// **What a lower bound on a distance shows** ([`decide_apart`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub enum Apart {
    /// Past the band, at this margin: the two are apart.
    Shown(MarginDiag),
    /// Not past it. It says nothing of the geometry: a lower bound never
    /// shows that things touch or overlap.
    NotShown(ShortFloor),
}

/// **A floor that shows nothing apart** ([`Apart::NotShown`]), kept for a
/// reader whose question is whether the distance is within ε.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShortFloor {
    /// Its escalation where it lies past ε, off the record.
    past_zero: Option<Indeterminate>,
}

impl ShortFloor {
    /// **Escalates on a floor past ε**: its escalation goes on this thread's
    /// open frame and is handed back. `None` where the floor may lie at ε or
    /// under it, which leaves none.
    ///
    /// The distance is then past ε as well, so no nearer upper bound shows it
    /// within: a reader that needs it there refuses on the reading, and not on
    /// a limit of its own. A reader that asks only whether things are apart has
    /// its answer, and does not call this.
    #[must_use]
    pub fn escalate_past_zero(self) -> Option<Indeterminate> {
        self.past_zero.map(record_escalation)
    }
}

/// **Whether two things are shown apart** (DESIGN `[verdicts.apart]`): whether
/// `floor`, a lower bound on their distance less the error its reading may be
/// out by, lies past the run's band.
///
/// - shown, where every member is `escalate` or more;
/// - not shown, where every member is less, zero and negative with them, which
///   is an answer and no refusal;
/// - undecided, where the members lie on both sides of `escalate`, which a
///   smaller box may decide.
///
/// **[`decide_past`] is another question.** A length within the band is
/// decided to be there, and its reader may act on it: a ray within the band of
/// an edge meets the edge. A lower bound within the band leaves the distance
/// anything at all above it. A caller that holds one says so in its type,
/// [`DistanceFloor`], which that door does not take.
///
/// **What it leaves** is one verdict or one escalation under `name`:
/// [`Sign::Positive`] shown and [`Sign::Zero`] not. Its sample where nothing is
/// shown is a `SampleOutcome::NotShown`, on which no rule of `tools/k-lint`
/// speaks.
///
/// # Errors
///
/// An enclosure across the band's escalation, or a floor that is no number.
pub fn decide_apart<T: Decide, A: FloorTerms, N: Names>(
    name: N,
    floor: DistanceFloor<T, A>,
    band: Band,
) -> Result<Apart, N::Escalation> {
    let floor = floor.for_apart();
    let shown = |settled: SettledSign| SettledSign {
        sign: match settled.sign {
            Sign::Positive => Sign::Positive,
            Sign::Zero | Sign::Negative => Sign::Zero,
        },
        ..settled
    };
    let read = || floor.sign_within(Against::apart(band)).map(shown);
    let decided = classify_as(name.predicate(), read, |source| source)
        .map_err(|e| name.escalation(e, Mint(())))?;
    Ok(match decided.sign {
        Sign::Positive => Apart::Shown(decided.margin),
        Sign::Zero | Sign::Negative => {
            let open = OpenSign::of_a_short_floor(decided.margin, A::HELD, band, T::WITNESS);
            Apart::NotShown(ShortFloor {
                past_zero: open.map(|open| open.named(name.predicate())),
            })
        }
    })
}

/// **Whether a distance is zero, held from above and measured below**: the
/// upper bound `within` shows it zero, or the distance `measured` at one
/// place shows a miss, or it is undecided between the two. `measured` is
/// asked only where the bound has not answered, so a decision that passes
/// costs the bound alone, and one decision leaves one record under `name`
/// and one k sample. The re-valuation recorder (`sym::revalue`) keeps each
/// margin compared, so there it is the bound alone or the bound and then
/// the measurement.
/// The sign is `Zero` or `Positive`, on the reading that it rests on.
///
/// # Errors
///
/// [`decide`]'s, over the two ends. A poisoned measurement shows nothing.
pub fn decide_measured<T: Decide, N: Names>(
    name: N,
    within: Margin<T, UpperBound>,
    measured: impl FnOnce() -> T,
    band: Band,
) -> Result<Decided, N::Escalation> {
    decide_measured_against(name, within, measured, band.into())
}

/// [`decide_measured`]'s body, against what its caller asks.
fn decide_measured_against<T: Decide, N: Names>(
    name: N,
    within: Margin<T, UpperBound>,
    measured: impl FnOnce() -> T,
    against: Against,
) -> Result<Decided, N::Escalation> {
    classify_as(
        name.predicate(),
        || within.measured_within(measured, against),
        |source| source,
    )
    .map_err(|e| name.escalation(e, Mint(())))
}

/// **A proof's inequality, read exactly**, and logged under `name`: the
/// sign of `margin` with no band but the least pair of positive `f64`s,
/// so only an enclosure that straddles zero fails to decide. It is for
/// an inequality a generator's argument rests on, such as a basin's
/// sine over its curvature or the order of two parameters, where a
/// refusal is an outcome a narrower box can answer. A gap in metres
/// asked whether it is in band is [`decide`]'s, read against the band;
/// it is `prove`'s only as a bound's own inequality against a fixed
/// level, such as a floor the band left undecided asked whether it
/// clears the band's zero exactly (`gap − zero`: the cell holds no point
/// within the zero band, `geom-brep`'s spline incidence `past_zero`).
/// There is no `Band` parameter, so such a margin cannot be read
/// against the band by mistake. A pick on which nothing handed on rests
/// is neither: it is [`respell`]'s or [`steer`]'s.
///
/// # Errors
///
/// [`decide`]'s, at the least band: an enclosure that holds zero.
pub fn prove<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
) -> Result<Sign, N::Escalation> {
    decide(name, margin, Band::least())
}

/// **Two parameters compared, read exactly** under `name`: [`prove`] of
/// `s − t`. A parameter is no distance the band resolves, so the band
/// plays no part, and only an enclosure that straddles fails to decide.
/// The one home of the question, read by `geom-brep`'s curve pair (its
/// walks' order and same-foot tests) and by `topo`'s join (whether an
/// edge's end lies on its spline's crease).
///
/// The difference is wrapped as [`Margin::of`], whose doc promises
/// metres, though a parameter is not one
/// (`work/onecopy/a-parameter-difference-is-decided-through-the-metres-margin-door.md`).
///
/// # Errors
///
/// [`prove`]'s, where an enclosure of `s − t` holds zero.
pub fn param_order<T: Decide, N: Names>(name: N, s: T, t: T) -> Result<Sign, N::Escalation> {
    prove(name, Margin::of(s - t))
}

/// **What a pick off the record reads** ([`respell`], [`steer`]): the
/// margin's side, or a tie.
///
/// # What a pick off the record has to hold
///
/// A certificate speaks of every member of the box. A pick that the box
/// decides is the same at every member. One that it leaves undecided is
/// not: a member may take the candidate that the box did not, and the
/// record says nothing of it. So:
///
/// **Whatever is handed on (an answer, a place, an order, a name,
/// "none") is true of every member of the box, whichever candidate that
/// member takes; and a conclusion about all the candidates is never drawn
/// from the one kept.**
///
/// That each candidate is sound is not enough. The second half is the
/// case of a nearest candidate: "the nearest is clear, so all are" does
/// not follow where the box could not say which is nearest, and is read
/// off the least of the distances instead. A member whose own run ends at
/// a limit (a budget, a resolution) falsifies nothing; one that comes to
/// a finding the box denies does.
///
/// There are two ways to hold it, and a door for each:
/// - the candidates are one value in two spellings, or one of them holds the
///   other: [`respell`];
/// - the pick steers a search, and what is answered at the end is decided
///   on its own, whichever way the search went: [`steer`].
///
/// A pick that is neither is a decision ([`decide`], [`prove`]), or goes
/// away where one form serves both candidates. The ledger row that a door
/// cites (`docs/predicate-dimension-audit.md`) says which kind its pick
/// is, and why it holds; `geom-core`'s `flagged_census` checks that the
/// row exists and names the door's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The margin is decided positive.
    Positive,
    /// The margin is decided negative.
    Negative,
    /// The margin reads zero, or straddles zero undecided. The two are one
    /// answer, so no proof tells them apart. The door
    /// picks nothing here: the caller names its own tie rule at its site,
    /// and a rule that reads one candidate at a tie whatever the order
    /// is the caller's to argue (a difference of two readings is
    /// antisymmetric bit for bit at `f64`, so its exact zero is the only
    /// order-dependent tie there).
    Tie,
}

/// **A choice between two spellings of one value**: wherever some member
/// of the box could take either, the two are one number, one point or one
/// curve to rounding, so what is built of one is built of the other
/// ([`Pick`], the condition). So is it where one candidate is an enclosure
/// that holds the other: taken where the margin does not decide, it is true
/// of every member that takes either ([`crate::period::Period::beside`]).
///
/// Read on the margin's sign alone, at the least band as [`prove`] reads,
/// and outside the log under `ledger_row`: no outcome is a reading, and
/// one that escalated would hand the driver a cue no box answers. Its K
/// samples still reach the sink under `name`.
///
/// At [`crate::Sym`] the margin is asked for no proof
/// ([`Asks::Pick`](crate::sym::Asks::Pick)): a zero is a [`Pick::Tie`] whether or not it
/// is proven, and so is a margin left undecided.
pub fn respell<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    ledger_row: &'static str,
) -> Pick {
    pick_off_the_record(name, margin, ledger_row, Band::least())
}

/// **A choice that steers a search** (where to halve, where to start,
/// which candidate to read first, which of two a refusal quotes): the
/// candidates differ, and whatever is answered from either side is decided
/// on its own, so it holds at every member whichever way the search went
/// ([`Pick`], the condition).
///
/// Read as [`respell`] is, on the sign alone, outside the log and with no
/// proof asked for.
///
/// A choice made inside a reader that decides several margins against a
/// band it is passed (F31's `Period::near` mark walk and
/// `Azimuth::near`'s cut side) is the compound form: that reader runs
/// inside [`unlogged`] under its row, at [`Band::least`]. The door sees none
/// of its margins, and what the reader does at a zero is the reader's own.
/// One that does the same at a zero and at an undecided margin asks for no
/// proof of it ([`side_of_a_pick`]).
pub fn steer<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    ledger_row: &'static str,
) -> Pick {
    pick_off_the_record(name, margin, ledger_row, Band::least())
}

/// [`steer`] on a band the caller names. Three uses:
///
/// - an order that is read on another band than the least (`geom-brep`'s
///   `chart_singularity` order of two distances, F53, on
///   [`Band::enclosure_sign`]);
/// - which of two true wordings an answer already settled is given in,
///   where one of them claims more, and claims it only past the caller's
///   band (`topo`'s `plane_misses`, F90: a step that takes no crossing is
///   refused either way, and says that there is no trace only where a miss
///   is shown);
/// - which of two readings is taken first, where one stops placing its
///   answer within the caller's band of a degenerate pose (`topo`'s
///   `near_tangent`, F107).
pub fn steer_at<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    ledger_row: &'static str,
    band: Band,
) -> Pick {
    pick_off_the_record(name, margin, ledger_row, band)
}

/// **One margin of a compound pick** ([`steer`]'s doc), for the reader that
/// runs inside [`unlogged`] under its own row and answers alike at a zero and
/// at an undecided margin: asked for no proof, as a [`Pick`]'s is
/// ([`Asks::Pick`](crate::sym::Asks::Pick)). On [`Band::least`], as the
/// picks are.
pub(crate) fn side_of_a_pick<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
) -> Result<Decided, Indeterminate> {
    let against = Against::a_pick(Band::least());
    classify_quoting(name.predicate(), margin, against, |e| e)
}

/// The one classification of a pick off the record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a pick's classification, outside the log on the condition at `Pick`, which its ledger row argues"
)]
fn pick_off_the_record<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    row: &'static str,
    band: Band,
) -> Pick {
    let key = name.predicate();
    match unlogged(row, || {
        classify_quoting(key, margin, Against::a_pick(band), |e| e)
    })
    .map(|d| d.sign)
    {
        Ok(Sign::Positive) => Pick::Positive,
        Ok(Sign::Negative) => Pick::Negative,
        Ok(Sign::Zero) | Err(_) => Pick::Tie,
    }
}

/// **A margin quoted and not decided**: `margin` as `name`'s decision on
/// `band` would have read it, to stand in a report beside a fact.
///
/// **Use it only where something else has already decided that fact**, and
/// name what did at the site. A question that is still open is
/// [`decide_reported`]'s.
///
/// Outside the log under its ledger row, as a pick is ([`Pick`]), though
/// it picks nothing. The reading's sign, or that it did not decide, is not
/// handed out, so nothing can turn on it; an undecided one is quoted like
/// any other. What the margin does carry is whether the symbolic tier
/// proved it zero ([`MarginDiag::marked_proven`]), which only a classification
/// says. Its K samples still reach the sink under `name`.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a reading whose margin alone is handed out, to be quoted (its ledger row), outside the log"
)]
pub fn quote<T: Decide, A: MarginTerms>(
    name: impl Names,
    margin: Margin<T, A>,
    band: Band,
    ledger_row: &'static str,
) -> MarginDiag {
    let key = name.predicate();
    match unlogged(ledger_row, || classify(key, margin, band)) {
        Ok(read) => read.margin,
        Err(undecided) => undecided.margin,
    }
}

/// [`decide`], keeping the reporting margin the classifier decided on
/// ([`Decided`]): for a decision whose refusal quotes it — a sized
/// decision's tolerance offer (D4 ¶1 (i)), and a residual's definite
/// miss, which the import door reads against the file's ε_in.
/// Classification and recording are [`decide`]'s; the margin is a
/// reading of the decision ([`MarginDiag`]), quoted by a refusal or
/// recorded beside a Zero (`topo::Coincidence`), and never decides.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, N::Escalation> {
    classify(name.predicate(), margin, band).map_err(|e| name.escalation(e, Mint(())))
}

/// **A decision whose caller keeps the proof of its zero**: every attempt
/// that might prove it was made, the symbolic tier's at a wider ring among
/// them ([`Asks::KeptProof`](crate::sym::Asks::KeptProof)). Made by the two
/// doors that ask so ([`decide_keeping_proof`],
/// [`decide_measured_keeping_proof`]) and nowhere else, so what keeps or
/// answers otherwise for a proof can take this and be sure that one was
/// sought. Any other decision's [`MarginDiag::marked_proven`] is to be told and
/// recorded: over a narrow box its number may be a zero, and the dearest
/// attempt is then not made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProofSought(Decided);

impl ProofSought {
    /// The decision.
    #[must_use]
    pub const fn decided(self) -> Decided {
        self.0
    }

    /// Whether the margin was proved zero.
    #[must_use]
    pub const fn proven(self) -> bool {
        self.0.margin.marked_proven()
    }
}

/// **[`decide_reported`] for a caller that keeps the proof of a zero**
/// ([`ProofSought`]): the same classification, record and answer.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_keeping_proof<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<ProofSought, N::Escalation> {
    classify_quoting(
        name.predicate(),
        margin,
        Against::keeping_proof(band),
        |source| source,
    )
    .map(ProofSought)
    .map_err(|e| name.escalation(e, Mint(())))
}

/// **[`decide_measured`] for a caller that keeps the proof of a zero**
/// ([`ProofSought`]): the same decision, record and answer.
///
/// # Errors
///
/// As [`decide_measured`].
pub fn decide_measured_keeping_proof<T: Decide, N: Names>(
    name: N,
    within: Margin<T, UpperBound>,
    measured: impl FnOnce() -> T,
    band: Band,
) -> Result<ProofSought, N::Escalation> {
    decide_measured_against(name, within, measured, Against::keeping_proof(band)).map(ProofSought)
}

/// The classify seam's **finding lane** — [`decide`] for a shipped
/// comparand whose ledger row (`docs/predicate-dimension-audit.md`)
/// documents that **no construction door honestly fits**: the margin is
/// not (yet) a length, and wrapping it in a [`Margin`] door would
/// launder the very defect the ledger records. This function does NOT
/// construct a `Margin` — the margin stays bare `T` and never claims
/// the dimension it lacks.
///
/// Classification and recording are otherwise [`decide`]'s, so the K
/// stream is unchanged; the only difference reaching `classify` is that
/// [`decide`] unwraps a `Margin` and this door has none to unwrap.
///
/// `ledger_row` names the audit row that argues the absence (e.g.
/// `"F2"`, `"F13"`). It is an obligation, not telemetry: the value
/// reaches no recorder and no column, and `classify` never sees it.
/// What reads it is `geom-core/tests/flagged_census.rs`, which scans
/// the shipped trees. This lane is the greppable inventory of
/// clause-(i) debt, shrinking as the flagged families get their own
/// units, never a convenience door.
///
/// **Standing rule (the debt lane is tracked as issue #214): no new
/// `decide_flagged` site ships without citing a row that exists in
/// `docs/predicate-dimension-audit.md`.** An assertion in
/// `flagged_census.rs` carries it over `crates/*/src`; a new site under
/// an existing row is not a red, so the row's argument has to cover it. Fixtures
/// and demos are outside the scan and cite a prose reason rather than a
/// row.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_flagged<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Sign, N::Escalation> {
    // Nothing computes with the row at runtime, by design: it is read
    // from the source text by `geom-core/tests/flagged_census.rs`, which
    // is where a citation can be checked against the document it cites.
    let _ = ledger_row;
    classify(name.predicate(), Margin::of(margin), band)
        .map(|d| d.sign)
        .map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_flagged`], keeping the reporting margin the classifier
/// decided on ([`Decided`]) — [`decide_reported`]'s mirror on the
/// finding lane, for a flagged decision whose refusal quotes what it
/// saw. The obligation is [`decide_flagged`]'s, and so is the census:
/// `flagged_census.rs` counts this door's sites with that one's.
///
/// # Errors
///
/// As [`decide`].
pub fn decide_flagged_reported<T: Decide, N: Names>(
    name: N,
    margin: T,
    band: Band,
    ledger_row: &'static str,
) -> Result<Decided, N::Escalation> {
    let _ = ledger_row;
    classify(name.predicate(), Margin::of(margin), band).map_err(|e| name.escalation(e, Mint(())))
}

/// **The collapsed-arm gate**: [`decide`] for a predicate whose
/// question is only validly posed when the margin is DEFINITELY
/// POSITIVE — a lever arm, a metered extent, a subtended length. A
/// `Zero` or `Negative` answer is not a usable verdict for such a
/// caller: nothing is wrong with the classification, the quantity it
/// metered is simply not there, so the caller escalates rather than
/// guessing.
///
/// **That escalation is the funnel's, not the caller's**, which is the
/// whole reason this door exists. A caller that took `decide`'s
/// definite sign and minted an [`Indeterminate`] of its own handed its
/// caller an escalation the frame did not hold — a decision the log
/// could not see — and the log stayed right only for as long as every
/// such site remembered. Here the requirement travels INTO the funnel,
/// so the rejection is minted and recorded where every other escalation
/// is, and a caller never holds a sign it can reject in private.
///
/// The rejection carries the margin the classifier decided, tagged
/// with the decided sign and the signs this gate passes
/// ([`MarginDiag::rejected_sign`]). A decided `Zero` on the positive
/// side is band-decided where the quantity is a size the user may
/// intend (D4 ¶1 (i)), and its refusal offers the tolerance that margin
/// gives ([`Indeterminate::ending`]); a zero on the negative side stays
/// there at every smaller tolerance, and a decided `Negative` is
/// sign-certain, so neither offers one. Every gate below tags its
/// rejection the same way, with its own pass set.
///
/// The frame records both channels of one gated decision: the definite
/// verdict the classifier reached, and the gate's escalation beside it.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite non-positive sign, an [`Indeterminate`]
/// carrying the decided margin under `name`.
pub fn decide_positive<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::Positive, |sign| match sign {
        Sign::Positive => Some(()),
        Sign::Zero | Sign::Negative => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// **The mirrored gate**: [`decide_positive`] for a predicate whose
/// question is only validly posed when the margin is DEFINITELY
/// NEGATIVE — a signed reading whose sign other code interprets, so
/// the margin cannot be negated to reach [`decide_positive`] without
/// flipping what every consumer of the recorded sign reads (a
/// straight corner's `cos θ`, whose sized recourse passes on a
/// negative margin). Same posture, same recording.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite non-negative sign, an [`Indeterminate`]
/// carrying the decided margin under `name`.
pub fn decide_negative<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::Negative, |sign| match sign {
        Sign::Negative => Some(()),
        Sign::Zero | Sign::Positive => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

use crate::predicate::NonzeroSign;

/// **The collapsed-discriminant gate**: [`decide_positive`]'s sibling
/// for a predicate that reads a SIDE off the margin's sign and has no
/// side to read when the margin is definitely zero — two normals whose
/// tangent planes coincide cannot be paired. Same posture, same
/// recording: the gate's rejection is the funnel's escalation, on the
/// frame beside the verdict, carrying the margin decided zero.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin;
/// otherwise, for a definite `Zero`, an [`Indeterminate`] carrying the
/// decided margin under `name`.
pub fn decide_nonzero<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<NonzeroSign, N::Escalation> {
    let key = name.predicate();
    classify_gated(key, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// [`decide_nonzero`], keeping the reporting margin the passing sign was
/// decided on, as [`decide_magnitude_reported`] keeps it: for a verdict a
/// later refusal quotes.
///
/// # Errors
///
/// As [`decide_nonzero`].
pub fn decide_nonzero_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(NonzeroSign, MarginDiag), N::Escalation> {
    let key = name.predicate();
    classify_gated_reported(key, margin, band, SizedPass::NonZero, |sign| match sign {
        Sign::Positive => Some(NonzeroSign::Positive),
        Sign::Negative => Some(NonzeroSign::Negative),
        Sign::Zero => None,
    })
    .map_err(|e| name.escalation(e, Mint(())))
}

/// A definite sign a [`decide_magnitude`] decision can reach. `Negative`
/// is not one of its values: a magnitude has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Magnitude {
    /// The magnitude classified within the zero band.
    Zero,
    /// The magnitude classified definitely positive.
    Positive,
}

/// **The magnitude door**: [`decide`] for a quantity that is
/// nonnegative BY CONSTRUCTION — a norm, a `sqrt`, an `abs`, a sum or
/// product of those, or a `max` taken from zero — so its classified
/// sign is `Zero` or `Positive` and nothing else. Both are verdicts the caller acts on; neither is a rejection.
///
/// **The precondition is the caller's, and it is construction, not
/// mathematics.** A difference that is nonnegative only mathematically
/// (`|a| − |b|` where `|a| ≥ |b|`, a squared distance minus a radius
/// squared) can round negative at `f64` and enclose below zero at
/// `Interval`, so its `Negative` is reachable from input and it belongs
/// at [`decide`] or a gate. A quantity built only from operations
/// whose result is nonnegative at every scalar — `sqrt` of anything
/// (an enclosure's negative part is clamped, which classifies as
/// poison), `abs`, a square, a sum or product of nonnegatives, a `max`
/// with zero (elementwise at `Interval`, so its lower bound is `≥ 0`) —
/// cannot decide `Negative`: at `f64` its value is `≥ 0` or NaN, and at
/// `Interval` its lower bound is `≥ 0`, never `≤ −escalate`.
///
/// What the argument needs is less than that, and an enclosure may use
/// it: deciding `Negative` takes the whole enclosure below
/// `−escalate`, so an UPPER end that is `≥ 0` by construction is enough,
/// however far below zero the lower one reaches. A type whose mint holds
/// a positive value, and at `Interval` an enclosure of one, gives that (a
/// cone's sine and cosine: `geom-brep`'s `aperture`).
///
/// A decided `Negative` is therefore a kernel bug observable in a
/// branch (D9 row 4) and panics, naming the predicate, the band and the
/// margin it saw. The verdict is recorded on the frame before the
/// panic, as every decision's is.
///
/// # Errors
///
/// [`decide`]'s [`Indeterminate`] for an in-band or invalid margin.
///
/// # Panics
///
/// On a definite `Negative`, which the precondition rules out.
pub fn decide_magnitude<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Magnitude, N::Escalation> {
    decide_magnitude_reported(name, margin, band).map(|(magnitude, _)| magnitude)
}

/// [`decide_magnitude`], keeping the reporting margin the classifier
/// decided on, as [`decide_reported`] keeps it: for a Zero a record
/// cites.
///
/// # Errors
///
/// As [`decide_magnitude`].
///
/// # Panics
///
/// As [`decide_magnitude`].
pub fn decide_magnitude_reported<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(Magnitude, MarginDiag), N::Escalation> {
    let key = name.predicate();
    let Decided { sign, margin, .. } =
        classify(key, margin, band).map_err(|e| name.escalation(e, Mint(())))?;
    match sign {
        Sign::Zero => Ok((Magnitude::Zero, margin)),
        Sign::Positive => Ok((Magnitude::Positive, margin)),
        Sign::Negative => unreachable!(
            "`{key}` decided a magnitude Negative (margin {margin:e}, band ({:e}, {:e})): the \
             quantity is nonnegative by construction (a norm, a sqrt, a max from zero), so no \
             finite margin and no sound enclosure of it lies at or below -escalate",
            band.zero(),
            band.escalate()
        ),
    }
}

/// **A two-sided row read across a region**: `datum` the row's signed
/// margin where its pivot reads it, and `swing` a LENGTH, the most a
/// term the caller admitted (a tilt levered at the row's own reach, or
/// a position the row is read beside) moves that reading at a point the
/// verdict serves; each caller derives its own. Across the region the reading stands inside
/// `datum ± swing`, so each verdict is decided on its own side of that
/// bracket, each the point deviation that flips it:
///
/// - `far`, `|datum| + swing`, the farthest a point of the region reads
///   from the flip: Zero ⇒ [`Sign::Zero`] at every point;
/// - otherwise `floor`, the bracket's reading nearest the flip (`datum`
///   shrunk toward zero by `swing`, zero where the bracket holds it): a
///   definite sign holds at every point. A floor decided Zero
///   beside a definite far straddles the band, and escalates through
///   the gate.
///
/// The two terms are never decided one at a time: each just inside the
/// band would sum to nearly twice it. At zero swing it is the plain
/// two-sided reading of `datum`, under two names.
///
/// **What a refusal offers** is what this band's bracket supports, and
/// nothing else. A smaller tolerance decides the row only by deciding
/// its floor past the band, so the far row left in band quotes the
/// floor's size, `|datum| − swing`, where it has one, not its own:
/// tightening below that size over `K` decides the floor, and the far
/// row with it, for a swing that does not grow as the tolerance
/// shrinks. Where the bracket holds zero at this band the floor has no
/// size: the refusal keeps the far reading and offers no tolerance.
/// That is not a statement that none decides. It is one for a swing
/// that is a fixed length, and for a datum of exactly zero. A swing the
/// caller scaled from the band (the join's stand-off, a multiple of ε)
/// shrinks with the tolerance, so a datum that is not zero is decided
/// at some smaller one, which this door cannot name: it is handed a
/// length, not how the length was made.
///
/// # Errors
///
/// The [`Indeterminate`] of the row left undecided, naming it: the far
/// row in its band, quoting the floor, or a floor decided Zero beside a
/// definite far row.
pub fn decide_across<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<Sign, N::Escalation> {
    decide_across_reported(names, datum, swing, band).map(|(sign, _)| sign)
}

/// [`decide_across`] with the margin the `far` row was decided on: the
/// Zero verdict's own margin where the row reads Zero, the margin the
/// floor stood past otherwise.
///
/// # Errors
///
/// As [`decide_across`].
pub fn decide_across_reported<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<(Sign, MarginDiag), N::Escalation> {
    across(names, datum, swing, band).map(|(served, far)| (served.sign, far))
}

/// [`decide_across`] with the margin its sign was decided on: the far
/// row's for a Zero, the floor's for a definite sign, which carries that
/// sign (the far row's is a magnitude). For a reader that agrees two such
/// readings and hands a pair that differs to [`straddle`].
///
/// # Errors
///
/// As [`decide_across`].
pub fn decide_across_served<T: Decide, N: Names>(
    names: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<Decided, N::Escalation> {
    across(names, datum, swing, band).map(|(served, _)| served)
}

/// [`decide_across`]'s one body: the sign with the margin it was decided
/// on, and the far row's margin.
fn across<T: Decide, N: Names>(
    [far, floor]: [N; 2],
    datum: T,
    swing: T,
    band: Band,
) -> Result<(Decided, MarginDiag), N::Escalation> {
    let swing = swing.abs();
    let far_key = far.predicate();
    let decided @ Decided { sign, margin, .. } =
        classify_quoting(far_key, Margin::of(datum.abs() + swing), band, |source| {
            quoting_floor(source, (datum.abs() - swing).max(T::zero()), band)
        })
        .map_err(|e| far.escalation(e, Mint(())))?;
    match sign {
        Sign::Zero => Ok((decided, margin)),
        Sign::Positive => {
            let near = (datum - swing).max(T::zero()) + (datum + swing).min(T::zero());
            let (side, near) = decide_nonzero_reported(floor, Margin::of(near), band)?;
            let sign = match side {
                NonzeroSign::Positive => Sign::Positive,
                NonzeroSign::Negative => Sign::Negative,
            };
            Ok((
                Decided {
                    sign,
                    margin: near,
                    predicate: floor.predicate(),
                },
                margin,
            ))
        }
        Sign::Negative => unreachable!(
            "`{far_key}` decided a far row Negative (margin {margin:e}, band ({:e}, {:e})): a \
             magnitude plus a swing's magnitude is nonnegative by construction",
            band.zero(),
            band.escalate()
        ),
    }
}

/// The far row's escalation `source` as [`decide_across`] words it:
/// quoting the bracket's `floor` (a magnitude, zero where the bracket
/// holds zero) where the floor's reading has a size to offer a
/// tolerance from, and otherwise the far reading itself, marked as
/// offering none. An unreadable far row keeps its own reading.
fn quoting_floor<T: Decide>(source: Indeterminate, floor: T, band: Band) -> Indeterminate {
    if source.margin.is_invalid() {
        return source;
    }
    let floor = match Margin::of(floor).sign_within(band) {
        Ok(SettledSign { margin, .. }) => margin,
        Err(in_band) => in_band.margin,
    };
    let quoted = source.on(floor);
    if quoted.offers_tolerance() {
        quoted
    } else {
        source.undecided_passing(SizedPass::Zero)
    }
}

/// **The measurement gate** — the funnel's door for a value an op is
/// about to REPORT rather than classify, when a poisoned aggregate
/// would otherwise ride out as a number no caller can tell from a
/// measurement.
///
/// It decides nothing and logs no verdict: there is no comparand here
/// and no sign to reach, so `name` lives only in the escalation this
/// gate may produce. What it buys is the same thing the sign gates buy
/// — the op does not mint its own [`Indeterminate`], so the escalation
/// is on the frame's log by construction.
///
/// # Errors
///
/// An [`Indeterminate`] carrying [`MarginKind::Invalid`](crate::MarginKind::Invalid) under `name`
/// when `value` is poison: the same payload the classifier produces for
/// a poisoned margin, because it is the same fact.
pub fn gate_measured<T: Real>(name: impl Names, value: T, band: Band) -> Result<T, Indeterminate> {
    if value.is_poison() {
        return Err(record_escalation(Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: name.predicate(),
            terminal_sliver: false,
        }));
    }
    Ok(value)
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
/// escalation it is the deciding call's ([`Escalation::predicate`] reads
/// it), and a second copy beside it would be a second thing to keep
/// equal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Escalation {
    /// The indeterminate outcome, with the funnel's name attached.
    pub source: Indeterminate,
}

impl Escalation {
    /// The predicate that escalated (the funnel's static name, the same
    /// key [`Verdict::predicate`] carries).
    #[must_use]
    pub fn predicate(&self) -> Predicate {
        self.source.predicate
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
/// for a sentence. Built through [`QuerySite`], [`SearchSite`] or
/// [`TestSite`], which set `kind` and are what the mark doors take, so no
/// mark is written without words.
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
    /// A search that asks of each candidate whether it stands
    /// ([`read_candidate`]).
    Search,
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

/// **A search's [`Site`]**, the argument [`mark_search`] and
/// [`read_candidate`] take. A query under one hands its candidates to
/// [`read_candidate`] and marks no list of its own, so a site has one
/// list: the candidates not found clear ([`MarkItem::Named`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchSite(Site);

impl SearchSite {
    /// The site `name`, searching for `words` (a noun phrase).
    #[must_use]
    pub const fn new(name: &'static str, words: &'static str) -> Self {
        Self(Site {
            name,
            words,
            kind: SiteKind::Search,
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
    /// One query of a search, before its candidates ([`mark_search`]).
    Searched,
    /// A candidate a search read and did not find clear: what its reading
    /// came to, and its place in the lists the search reads. It opens the
    /// candidate's entries ([`read_candidate`]). The one mark the certificate
    /// compares.
    Named(CandidateRead, [u32; 2]),
    /// The end of a named candidate's entries ([`read_candidate`]).
    Closed,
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

impl Mark {
    /// The candidate the mark names, with what its reading came to
    /// ([`MarkItem::Named`]); `None` for a mark that names none.
    #[must_use]
    pub const fn candidate(&self) -> Option<(CandidateRead, [u32; 2])> {
        match self.item {
            MarkItem::Named(read, pair) => Some((read, pair)),
            _ => None,
        }
    }
}

/// **What a record leaves open** ([`Recorded::left_open`]): the three ways
/// that a question ends without an answer. ERROR-DESIGN E6 certifies over
/// none of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use = "a record that leaves something open certifies nothing"]
pub struct LeftOpen {
    /// The first margin that no sign was read of.
    pub escalated: Option<Indeterminate>,
    /// The search of the first candidate left with no answer on no
    /// escalation ([`CandidateRead::Unread`]).
    pub unread: Option<Site>,
    /// The search of the first candidate left on an escalation
    /// ([`CandidateRead::Undecided`]). The escalation may have been
    /// superseded since, and the candidate's name is left.
    pub undecided: Option<Site>,
    /// Whether a question ended without an answer on no margin
    /// ([`unanswered`]).
    pub unanswered: bool,
}

impl LeftOpen {
    /// Whether anything is left open.
    #[must_use]
    pub const fn any(&self) -> bool {
        self.escalated.is_some()
            || self.unread.is_some()
            || self.undecided.is_some()
            || self.unanswered
    }

    /// Whether anything is left open with no escalation to say so. A
    /// candidate left on an escalation is not: that one speaks for it.
    #[must_use]
    pub const fn on_no_margin(&self) -> bool {
        self.unread.is_some() || self.unanswered
    }

    /// What a record leaves open, by its channels, for one that is not held
    /// as a [`Recorded`]: a stretch of a frame, or a node's log.
    pub fn over(verdicts: &[Verdict], escalations: &[Escalation], marks: &[Mark]) -> Self {
        let left = |read| {
            let of = |m: &&Mark| m.candidate().is_some_and(|(came, _)| came == read);
            marks.iter().find(of).map(|m| m.site)
        };
        let unanswered = DoorRead::Unanswered.erased();
        Self {
            escalated: escalations.first().map(|e| e.source),
            unread: left(CandidateRead::Unread),
            undecided: left(CandidateRead::Undecided),
            unanswered: verdicts.iter().any(|v| v.predicate == unanswered),
        }
    }
}

impl Recorded {
    /// **What this record leaves open**: the one reading of it, whoever asks.
    pub fn left_open(&self) -> LeftOpen {
        LeftOpen::over(&self.verdicts, &self.escalations, &self.marks)
    }

    /// **Leaves what this record leaves open in the scope open now**, and
    /// nothing else of it, in the caller's role: each escalation, the name of
    /// each candidate that `named` says to name, and one word for the questions
    /// that ended on no margin.
    fn leaves_open(&self, named: impl Fn(CandidateRead) -> bool) {
        for escalation in &self.escalations {
            record_escalation(escalation.source);
        }
        for mark in &self.marks {
            if mark.candidate().is_some_and(|(read, _)| named(read)) {
                push_mark(mark.site, mark.item);
                push_mark(mark.site, MarkItem::Closed);
            }
        }
        if self.left_open().unanswered {
            unanswered();
        }
    }

    /// Drops all of this record but what [`Self::left_open`] reads.
    fn keep_open(&mut self) {
        let unanswered = DoorRead::Unanswered.erased();
        self.verdicts.retain(|v| v.predicate == unanswered);
        self.marks
            .retain(|m| m.candidate().is_some_and(|(read, _)| !read.answered()));
    }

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

    /// [`Self::extend`], every verdict and mark of `other` stamped `role`
    /// where it is given.
    fn extend_as(&mut self, other: &Self, role: Option<Role>) {
        let (verdicts, marks) = (self.verdicts.len(), self.marks.len());
        self.extend(other);
        let Some(role) = role else { return };
        for v in &mut self.verdicts[verdicts..] {
            v.role = role;
        }
        for m in &mut self.marks[marks..] {
            m.role = role;
        }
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
/// let bracket = geom_core::k_stats::Bracket::open();
/// std::thread::spawn(move || drop(bracket));
/// ```
///
/// The legal twin, differing in one respect — the same value held on
/// the spawning thread while another thread runs — compiles, which is
/// what makes the block above a pin on the `Send` bound rather than on
/// some other error (stable rustdoc does not verify the error code):
///
/// ```
/// let bracket = geom_core::k_stats::Bracket::open();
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
        let id = NEXT_FRAME_ID.with(|n| {
            let id = n.get();
            n.set(id.wrapping_add(1));
            id
        });
        let depth = FRAMES.with(|f| {
            let mut frames = f.borrow_mut();
            frames.push(Frame {
                id,
                recorded: Recorded::default(),
                left: std::collections::BTreeMap::new(),
                again: Rests::default(),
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
        // `Drop` would pop the frame a second time; skipping it is the
        // whole reason for the wrapper.
        let this = ManuallyDrop::new(self);
        pop_frame(this.depth, this.id)
    }
}

impl Drop for Bracket {
    fn drop(&mut self) {
        pop_frame(self.depth, self.id);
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
fn pop_frame(depth: usize, id: u64) -> Recorded {
    FRAMES.with(|f| {
        let mut frames = f.borrow_mut();
        if frames.get(depth).is_none_or(|frame| frame.id != id) {
            return Recorded::default();
        }
        frames.truncate(depth + 1);
        frames.pop().map(|frame| frame.recorded).unwrap_or_default()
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
    #[cfg(feature = "probe")]
    samples: Vec<MarginSample>,
}

impl Detached {
    /// The verdict and escalation channels this run recorded, in
    /// decision order.
    #[must_use]
    pub fn recorded(&self) -> &Recorded {
        &self.recorded
    }

    /// Every escalation of the run as one that a smaller box may decide
    /// ([`Indeterminate::a_split_may_decide`]): the run is one of several
    /// that a question rests on, and another of them may turn.
    pub(crate) fn a_split_may_decide(&mut self) {
        for left in &mut self.recorded.escalations {
            left.source = left.source.a_split_may_decide();
        }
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
    let recorded = bracket.finish();
    (
        out,
        Detached {
            recorded,
            #[cfg(feature = "probe")]
            samples,
        },
    )
}

/// **A run's answer, sealed with its recording** ([`sealed`]): the answer
/// comes out by the way the recording goes, so no caller takes the one and
/// forgets the other. A caller that has to see the answer before it chooses
/// looks at it ([`Self::look`]).
///
/// It does not hold a caller that looks, copies what it saw, and lets the
/// rest go.
#[must_use = "a sealed run's recording reaches no channel, and its answer no caller, until it is spliced or dropped"]
#[derive(Debug)]
pub struct Sealed<R> {
    out: R,
    recording: Detached,
}

/// [`detached`], its answer and its recording sealed together ([`Sealed`]).
/// Where the answer goes on before its recording is settled, [`detached`]
/// hands the two apart.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: the run is sealed with its answer, and leaves by a way that says where its recording goes"
)]
pub fn sealed<R>(work: impl FnOnce() -> R) -> Sealed<R> {
    let (out, recording) = detached(work);
    Sealed { out, recording }
}

impl<R> Sealed<R> {
    /// The answer, before the choice of where its recording goes.
    pub fn look(&self) -> &R {
        &self.out
    }

    /// What the run recorded, before that choice.
    pub fn recorded(&self) -> &Recorded {
        self.recording.recorded()
    }

    /// The answer, its recording [spliced](splice) whole.
    pub fn splice(self) -> R {
        splice(self.recording);
        self.out
    }

    /// The answer, its recording [spliced superseded](splice_superseded):
    /// the caller owes that door's argument.
    pub fn superseded(self) -> R {
        splice_superseded(self.recording);
        self.out
    }

    /// [`Self::splice`] where the answer `rests` on what the run recorded,
    /// and [`Self::superseded`] where it does not.
    pub fn splice_where(self, rests: impl FnOnce(&R) -> bool) -> R {
        if rests(&self.out) {
            self.splice()
        } else {
            self.superseded()
        }
    }

    /// The answer, which rests on none of its recording: verdicts and
    /// escalations go, as a [`step`]'s do, and the K samples reach the sink.
    /// `why` says what the answer rests on.
    pub fn stepped(self, why: &'static str) -> R {
        step(why, || splice(self.recording), |()| true);
        self.out
    }

    /// The answer, its recording dropped, samples and all: the ledger row
    /// argues why nobody has to see it.
    pub fn dropped_under(self, ledger_row: &'static str) -> R {
        let _ = ledger_row;
        self.out
    }
}

/// **A trial run whose every per-node record is dropped**: `work` framed
/// by [`detached`] (verdicts, escalations, marks and samples) and by
/// [`crate::sym::trial`] (the symbolic node state, its mints under a
/// scope of their own named by `words`, and the per-decision logs), and
/// all of it dropped on the way out. The one door for a run whose
/// decisions are not the node's: one frame for every record a node
/// carries, so a record added to the node later is framed here, or
/// missed in one place only. The row argues why nobody has to see it, as
/// [`Sealed::dropped_under`]'s does.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a symbolic trial's run, kept or dropped as the trial decides"
)]
pub fn trial<R>(words: &[u64], ledger_row: &'static str, work: impl FnOnce() -> R) -> R {
    let _ = ledger_row;
    crate::sym::trial(words, || {
        let (out, recorded) = detached(work);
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

/// **[`splice_superseded`], saying why** the outcome does not rest on what
/// `recording` left undecided: the form a step of a question asked through
/// the reader door uses, where the verdicts go with the attempt and an
/// escalation dropped is all that is left to get wrong.
pub fn supersede(recording: Detached, why: &'static str) {
    let _ = why;
    splice_superseded(recording);
}

/// **Runs held off the record until an outcome says whether it rests on what
/// they left open.** One answer for them all: the outcome rests on them
/// ([`Self::stands`]), or it does not ([`Self::passed`]).
///
/// **Dropped with neither said, they stand**: an escalation is never lost in
/// silence, and a leaf that owes nobody an answer about one is refused, which
/// is the safe side. A holder that goes with an early refusal says the same
/// thing, since a refusal rests on what was open.
///
/// Three holders are not this one, and each says why: `ladder`'s `Held` settles
/// each rung's run by itself, [`Wanting`] holds no run, and `geom-brep`'s
/// `carrier_image::Proposed` holds the run beside the image that it placed, and
/// drops it whole where that image's certificate holds.
#[must_use = "runs held open are on no record until they stand or are passed"]
#[derive(Debug, Default)]
pub struct OpenRuns {
    /// The first margin that a reading was held on ([`Self::hold_on`]).
    first: Option<Indeterminate>,
    runs: Vec<Detached>,
}

impl OpenRuns {
    /// What `work` gives, its run held whatever it leaves.
    pub fn hold<R>(&mut self, work: impl FnOnce() -> R) -> R {
        self.hold_where(work, |_| true)
    }

    /// What `work` gives, its run held where it is `open`, and on the record in
    /// its place where it is not.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, home: a run held until the outcome says whether it rests on it"
    )]
    pub fn hold_where<R>(&mut self, work: impl FnOnce() -> R, open: impl FnOnce(&R) -> bool) -> R {
        let (out, run) = detached(work);
        if open(&out) {
            self.runs.push(run);
        } else {
            splice(run);
        }
        out
    }

    /// [`Self::hold_where`], open where `margin` names what it was left open on.
    pub fn hold_on<R>(
        &mut self,
        work: impl FnOnce() -> R,
        margin: impl FnOnce(&R) -> Option<Indeterminate>,
    ) -> R {
        let mut on = None;
        let out = self.hold_where(work, |out| {
            on = margin(out);
            on.is_some()
        });
        self.first = self.first.or(on);
        out
    }

    /// `later`'s runs after these, to be settled with them.
    pub fn append(&mut self, mut later: Self) {
        self.first = self.first.or(later.first);
        self.runs.append(&mut later.runs);
    }

    /// **The outcome does not rest on them**, and `why` says what it rests on.
    ///
    /// *Not yet*: they leave their verdicts and marks on the record, where an
    /// abandoned attempt leaves no step (`docs/ERROR-DESIGN.md` E6). That is
    /// `work/attempts/a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node.md`,
    /// and this is its place for every run held here.
    pub fn passed(mut self, why: &'static str) {
        for run in core::mem::take(&mut self.runs) {
            supersede(run, why);
        }
    }

    /// **The outcome rests on them**: their records go where this is said, in
    /// the order they were read, and the first margin held on is handed back.
    pub fn stands(mut self) -> Option<Indeterminate> {
        self.put_back();
        self.first
    }

    fn put_back(&mut self) {
        for run in core::mem::take(&mut self.runs) {
            splice(run);
        }
    }
}

impl Drop for OpenRuns {
    fn drop(&mut self) {
        self.put_back();
    }
}

/// **A step that leaves nothing where `settled` says the question's answer
/// does not rest on it**, and `why` says what the answer rests on then: its
/// verdicts and its escalations go, since both are route (DESIGN
/// `[verdicts.consumers]`), and its samples reach the sink. Otherwise its
/// whole record stays, in place.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a step's run, kept whole unless its caller says why the answer does not rest on it"
)]
pub fn step<R>(why: &'static str, work: impl FnOnce() -> R, settled: impl FnOnce(&R) -> bool) -> R {
    let _ = why;
    let (out, mut recording) = detached(work);
    if settled(&out) {
        recording.recorded = Recorded::default();
    }
    splice(recording);
    out
}

/// **A one-sided test inside a search, read and not recorded**: is this
/// piece clear, is this part past the band? Shown, it prunes; not shown, the
/// search halves the piece or takes its general reading, and that holds
/// whichever way the test would have gone. So the test is a lane choice
/// (DESIGN `[verdicts.consumers]`) and leaves no verdict and no escalation:
/// a box halves a piece that the nominal value shows clear whole, and
/// neither record may say so. Its K samples reach the sink under `name`.
///
/// **`why` is said once, here**: what holds where the test shows nothing. Of
/// a test that [prunes](OneSided::prunes) it answers one question, **may a
/// member that shows the test end otherwise than the box that does not, or
/// refuse?** That the box's own answer is right is no answer to it. A reason
/// that is a proof says so; one that is not names the draw beside it.
///
/// **Three things the door cannot check, and the caller owes:**
///
/// - **Which of two it is.** Where the longer road finds what the test would
///   have shown, it asks [`OneSided::prunes`]. Where the test shown is an
///   answer, or a stop, of its own, it asks [`OneSided::answers`], which puts a
///   reading that parts the box's members on the record.
/// - **"Not shown" is not "false".** Every question of it answers `None` for
///   an undecided reading, and a site that builds on `None` as if the opposite
///   had been shown is silent here. It is a site for [`decide`].
/// - **A search that stops on a test, and refuses or hands the reading on,
///   rests on it**, and says so with [`OneSided::rests`], which puts the reading
///   on the record. Without it a refusal claims to have met nothing
///   undecided ([`AttemptEnd::Unread`]). A search that refuses after many
///   tests rests on every undecided one that sent it there: a cluster
///   summed, a piece halved until the budget ran out. It keeps them in a
///   [`Wanting`].
pub fn one_sided<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
    why: &'static str,
) -> OneSided {
    let _ = why;
    let frame = Bracket::open();
    let under_a_bound = !margin.holds_its_members();
    let read = decide_reported(name, margin, band).map_err(N::erase);
    OneSided {
        read,
        over_a_box: T::WITNESS == crate::Witness::Exact,
        under_a_bound,
        recorded: frame.finish(),
        left: last_sample(),
    }
}

/// Whether some value that an undecided reading holds would be decided a
/// sign that `by` admits, at the band's edges as [`Decide`] reads them. A
/// poisoned reading holds nothing, and may be any.
fn reaches(open: &Indeterminate, by: SizedPass) -> bool {
    let reach = open.edge_reach();
    (reach.above && by.admits(Sign::Positive))
        || (reach.below && by.admits(Sign::Negative))
        || (open.may_be_zero() && by.admits(Sign::Zero))
}

/// **A one-sided test's reading, off the record** ([`one_sided`]), until
/// [`Self::rests`] puts it there.
#[derive(Debug)]
#[must_use = "a test read and not asked prunes nothing"]
pub struct OneSided {
    read: Result<Decided, Indeterminate>,
    /// Whether the scalar holds every member of a box, or one number.
    over_a_box: bool,
    /// Whether an `f64` bound went into the margin, whose reading over a box
    /// then does not hold what its members read.
    under_a_bound: bool,
    recorded: Recorded,
    left: SampleAt,
}

impl OneSided {
    /// **The sign that shows the test, where the longer road finds the same**:
    /// `None` is "not shown", which may be shown otherwise, and leaves nothing.
    ///
    /// The caller goes one way where the test is shown and another where it is
    /// not. Over a box that straddles the test, some members go the first way
    /// and the box goes the second, and the record does not say so. That is
    /// sound only where
    ///
    /// - the shown way has no answer that the longer road may contradict, and
    /// - the shown way does not stop the search, or refuse, where the longer
    ///   road goes on.
    ///
    /// A piece dropped that its halves would be dropped for too is the case in
    /// point. [`one_sided`]'s `why` says why the two agree. **A reason that is
    /// not a proof has a draw beside it**, boxes whose ends sit where the test
    /// turns against their members (`test_support::members`), and names it. So
    /// does a margin made of what an earlier reading chose (a piece, a window, a
    /// speed): a member may have chosen another, and its margin is not in the
    /// box's. Any other test asks through [`Self::answers`].
    ///
    /// A search that refuses for want of the test still rests on it
    /// ([`Self::rests`], [`Wanting`]).
    #[must_use]
    pub fn prunes(&self, by: SizedPass) -> Option<Sign> {
        self.shows().filter(|&sign| by.admits(sign))
    }

    /// **The sign that shows the test, where that is an answer or a stop of
    /// its own**: a reading that some members of the box show, and the box does
    /// not, goes on the record here, so that the box is split and no leaf
    /// certifies over members that went the other way.
    ///
    /// - What goes there is an undecided reading that holds a value decided a
    ///   sign `by` holds. One that holds none, wholly in the band among them,
    ///   takes every member the longer road, and leaves nothing.
    /// - A reading under an `f64` bound does not hold what its members read,
    ///   whose own bounds are less, so any undecided one goes there.
    /// - A scalar that holds one number leaves nothing: it is its own one
    ///   member.
    ///
    /// **What the caller owes: a margin that holds every member's.** A box
    /// decided a sign that shows nothing may otherwise still hold a member that
    /// shows the test, and leaves nothing, there being no undecided reading to
    /// leave. Two margins do not hold them, and the door sees the first alone:
    ///
    /// - one with an `f64` bound in it. A floor on a distance is read as
    ///   [`Margin::lower_bound`], which is undecided wherever it is not shown
    ///   past, and holds every distance above it;
    /// - one made of what an earlier reading chose, a piece's speed among them
    ///   (`geom::SpeedsBySpan::over`), where a member may choose another. What
    ///   the members may choose goes into the margin, or that earlier reading is
    ///   what is asked here.
    ///
    /// `by` names the signs that answer, and not every sign the site acts on. A
    /// test shown one way that prunes and another that answers is asked twice of
    /// one reading: [`Self::prunes`] by the first, then this by the second. This
    /// one takes the reading, since it is left once.
    #[must_use]
    pub fn answers(self, by: SizedPass) -> Option<Sign> {
        if self.parts(by) {
            relog(&self.recorded);
        }
        self.shows().filter(|&sign| by.admits(sign))
    }

    /// **[`Self::answers`] of a test that a search asks of each piece**: a
    /// reading that it would leave goes into `parted`, and the search leaves one
    /// for them all where it ends ([`Wanting::rests`]). A box may straddle the
    /// test at thousands of pieces, and one says that its members part.
    #[must_use]
    pub fn answers_among(&self, by: SizedPass, parted: &mut Wanting) -> Option<Sign> {
        if self.parts(by) {
            parted.note(self);
        }
        self.shows().filter(|&sign| by.admits(sign))
    }

    /// Whether the reading is undecided over a box that may hold a member which
    /// shows the test.
    fn parts(&self, by: SizedPass) -> bool {
        self.over_a_box
            && self
                .undecided()
                .is_some_and(|open| self.under_a_bound || reaches(&open, by))
    }

    /// The sign the test shows, `None` where it is undecided.
    fn shows(&self) -> Option<Sign> {
        self.read.ok().map(|decided| decided.sign)
    }

    /// The undecided reading, where it is one: still off the record.
    #[must_use]
    pub fn undecided(&self) -> Option<Indeterminate> {
        self.read.err()
    }

    /// **The search's outcome rests on this reading**: it goes on this
    /// thread's open frame, in the role it was read in, and is handed back.
    ///
    /// # Errors
    ///
    /// The escalation, as [`decide_reported`] gives it.
    pub fn rests(self) -> Result<Decided, Indeterminate> {
        relog(&self.recorded);
        self.read
    }
}

/// **What a search went without**: the undecided one-sided tests
/// ([`one_sided`]) that a refusal of it rests on, off the record until
/// [`Self::rests`].
///
/// They leave one escalation, by the reader door's rule for several
/// attempts ([`read_in_turn_with`]): the first that was read speaks, and it
/// is final, or in the band, only where every one of them is, since a
/// narrower box that settles any of them may answer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[must_use = "a refusal that drops what the search went without claims it met nothing undecided"]
pub struct Wanting(Option<Want>);

/// [`Wanting`]'s readings, where there are any.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Want {
    first: Indeterminate,
    terminal: bool,
    in_band: bool,
    /// Whether one is an enclosure that a narrower box may decide: no box
    /// narrows a point.
    may_settle: bool,
    /// Where the first one's K sample is.
    left: SampleAt,
}

impl Wanting {
    /// Adds `read` after those held, where it is undecided.
    pub fn note(&mut self, read: &OneSided) {
        *self = self.then(Self::over(read.undecided().map(|e| (e, read.left))));
    }

    /// **A one-sided test of several readings, off the record**: what `work`
    /// answers, and what it left undecided. Its verdicts are the test's
    /// route, and leave nothing. `why` is [`one_sided`]'s.
    pub fn reading<R>(why: &'static str, work: impl FnOnce() -> R) -> (R, Self) {
        let _ = why;
        let from = next_sample();
        let frame = Bracket::open();
        let out = work();
        let undecided = frame.finish().escalations;
        let left = undecided
            .first()
            .map_or_else(SampleAt::default, |e| sample_of(&e.source, from));
        (
            out,
            Self::over(undecided.into_iter().map(|e| (e.source, left))),
        )
    }

    /// **What a run left undecided, by its record** ([`Sealed::recorded`]): for
    /// a search whose whole run is held apart until its answer is known.
    pub fn left_by(recorded: &Recorded) -> Self {
        Self::over(
            recorded
                .escalations
                .iter()
                .map(|e| (e.source, SampleAt::default())),
        )
    }

    /// These readings, in order.
    fn over(undecided: impl IntoIterator<Item = (Indeterminate, SampleAt)>) -> Self {
        undecided
            .into_iter()
            .fold(Self::default(), |held, (first, left)| {
                held.then(Self(Some(Want {
                    first,
                    terminal: first.terminal_sliver,
                    in_band: first.in_band(),
                    may_settle: !first.terminal_sliver
                        && first.margin.kind() != crate::MarginKind::Value,
                    left,
                })))
            })
    }

    /// These readings, and `later`'s after them.
    pub fn then(self, later: Self) -> Self {
        Self(match (self.0, later.0) {
            (Some(a), Some(b)) => Some(Want {
                first: a.first,
                terminal: a.terminal && b.terminal,
                in_band: a.in_band && b.in_band,
                may_settle: a.may_settle || b.may_settle,
                left: a.left,
            }),
            (a, b) => a.or(b),
        })
    }

    /// Whether a narrower box may decide one of them. Where none may,
    /// every member's search goes the same way.
    #[must_use]
    pub fn may_settle(&self) -> bool {
        self.0.is_some_and(|want| want.may_settle)
    }

    /// **`read` after those held, where it is undecided**: for a walk that
    /// asks [`decide`] at each step, whose readings are on its own record.
    pub fn note_undecided<D>(&mut self, read: &Result<D, Indeterminate>) {
        *self = self.then(Self::over(read.as_ref().err().map(|&e| (e, last_sample()))));
    }

    /// **The search ends unanswered on them, and says so to the K samples
    /// alone**: the first of them is a judged sample again
    /// ([`search_step`]). For a refusal that names no margin, whose record
    /// already holds what the walk decided; any other is [`Self::rests`]'s.
    pub fn rests_in_samples(self) {
        if let Some(want) = self.0 {
            judged(&want.first, want.left);
        }
    }

    /// The first of them, still off the record.
    #[must_use]
    pub fn undecided(&self) -> Option<Indeterminate> {
        self.0.map(|want| want.first)
    }

    /// **The search refuses on them**: their one escalation goes on this
    /// thread's open frame, and is handed back. `None` where every test was
    /// decided. The first of them is a judged K sample ([`search_step`]).
    pub fn rests(self) -> Option<Indeterminate> {
        self.rests_in_samples();
        self.speaks().map(record_escalation)
    }

    /// The one escalation that they leave.
    fn speaks(self) -> Option<Indeterminate> {
        self.0.map(|want| {
            let Want { first, .. } = want;
            let alone = first.terminal_sliver == want.terminal && first.in_band() == want.in_band;
            if alone {
                first
            } else if want.in_band {
                first.a_split_may_decide()
            } else {
                first.beside_unsettled()
            }
        })
    }
}

/// **One step of a search**: what `work` settles, or `None`, on which the
/// search goes on to a half, a part or another ray. Where it is `None`, the
/// K samples it left under `name` are [`SampleOutcome::NotShown`]: they
/// steered the search, and decided nothing.
///
/// **The answer and the choice are one call's**: a site that is handed
/// `None` is handed nothing of what was read. `work` may still write to what
/// it captures, and is to write there only what the search went without
/// ([`Wanting`]). A search that ends unanswered rests on that
/// ([`Wanting::rests`]), and the reading that it rests on is judged again.
/// One that gives up with nothing in the gap says so with
/// [`rests_on_the_last`].
///
/// A margin that is no number stays [`SampleOutcome::Invalid`], one that the
/// symbolic tier decided stays [`SampleOutcome::Symbolic`], and an infinite
/// one stays as it was read.
///
/// It touches the samples alone: no verdict, no escalation, and under a
/// scalar that records no sample, nothing.
pub fn search_step<N: Names, R>(name: N, work: impl FnOnce() -> Option<R>) -> Option<R> {
    #[cfg(feature = "probe")]
    let mark = sink_mark();
    let settled = work();
    #[cfg(feature = "probe")]
    if let (None, Some(mark)) = (&settled, mark) {
        let name = name.predicate();
        SINK.with(|s| {
            let mut sink = s.borrow_mut();
            for sample in sink.iter_mut().flatten().skip(mark) {
                if sample.predicate == name
                    && sample.margin.is_finite()
                    && !matches!(
                        sample.outcome,
                        SampleOutcome::Invalid | SampleOutcome::Symbolic
                    )
                {
                    sample.outcome = SampleOutcome::NotShown;
                    SET_ASIDE.with(|any| any.set(true));
                }
            }
        });
    }
    #[cfg(not(feature = "probe"))]
    let _ = name;
    settled
}

/// Where in the sink a reading left its K sample.
#[cfg(feature = "probe")]
type SampleAt = Option<usize>;
#[cfg(not(feature = "probe"))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct SampleAt {}

/// Where the last K sample is.
#[cfg(feature = "probe")]
fn last_sample() -> SampleAt {
    sink_mark().and_then(|len| len.checked_sub(1))
}
#[cfg(not(feature = "probe"))]
const fn last_sample() -> SampleAt {
    SampleAt {}
}

/// Where the next K sample will be.
#[cfg(feature = "probe")]
fn next_sample() -> SampleAt {
    sink_mark()
}
#[cfg(not(feature = "probe"))]
const fn next_sample() -> SampleAt {
    SampleAt {}
}

#[cfg(feature = "probe")]
thread_local! {
    /// Whether [`search_step`] has set a sample of this thread's aside, ever:
    /// where it has not, there is none to look for.
    static SET_ASIDE: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Whether `sample` is the one that `open` left.
#[cfg(feature = "probe")]
fn is_sample_of(open: &Indeterminate, sample: &MarginSample) -> bool {
    let margin = sample.margin.to_bits();
    sample.predicate == open.predicate
        && (open.margin.bounds())
            .is_some_and(|(a, b)| margin == a.to_bits() || margin == b.to_bits())
}

/// Where the K sample that `open` left is, among those from `from` on.
#[cfg(feature = "probe")]
fn sample_of(open: &Indeterminate, from: SampleAt) -> SampleAt {
    let from = from.filter(|_| SET_ASIDE.with(core::cell::Cell::get))?;
    SINK.with(|s| {
        let sink = s.borrow();
        let at = (sink.as_ref()?.get(from..)?.iter()).position(|x| is_sample_of(open, x))?;
        Some(from + at)
    })
}
#[cfg(not(feature = "probe"))]
const fn sample_of(_: &Indeterminate, at: SampleAt) -> SampleAt {
    at
}

/// **A reading that a search ends on is a judged sample again**, where
/// [`search_step`] set it aside. One that was never set aside is judged
/// already.
///
/// The sample is the one at `left`. A run that was spliced into another sink
/// since ([`splice`]) moved it, and it is then looked for by its name and its
/// margin, from the last sample back.
fn judged(open: &Indeterminate, left: SampleAt) {
    #[cfg(feature = "probe")]
    judge_again(|sink| {
        left.filter(|&at| sink.get(at).is_some_and(|x| is_sample_of(open, x)))
            .or_else(|| {
                sink.iter()
                    .rposition(|x| x.outcome == SampleOutcome::NotShown && is_sample_of(open, x))
            })
    });
    #[cfg(not(feature = "probe"))]
    let _ = (open, left);
}

/// **A search gives up on what its last step read, none of it in the band's
/// gap**: the last sample that [`search_step`] set aside under `name` is
/// judged again, as what it read. Where a reading is in the gap, the search
/// rests on that ([`Wanting::rests`]).
pub fn rests_on_the_last<N: Names>(name: N) {
    #[cfg(feature = "probe")]
    {
        let name = name.predicate();
        judge_again(|sink| {
            sink.iter()
                .rposition(|x| x.outcome == SampleOutcome::NotShown && x.predicate == name)
        });
    }
    #[cfg(not(feature = "probe"))]
    let _ = name;
}

/// The sample that `find` picks is what its margin reads in its band, where
/// it was set aside.
#[cfg(feature = "probe")]
fn judge_again(find: impl FnOnce(&[MarginSample]) -> Option<usize>) {
    if !SET_ASIDE.with(core::cell::Cell::get) {
        return;
    }
    SINK.with(|s| {
        let mut sink = s.borrow_mut();
        let Some(sink) = sink.as_mut() else { return };
        let Some(sample) = find(sink).and_then(|at| sink.get_mut(at)) else {
            return;
        };
        if sample.outcome == SampleOutcome::NotShown {
            sample.outcome = if sample.margin.abs() <= sample.band_zero {
                SampleOutcome::Definite(Sign::Zero)
            } else if sample.margin >= sample.band_escalate {
                SampleOutcome::Definite(Sign::Positive)
            } else if sample.margin <= -sample.band_escalate {
                SampleOutcome::Definite(Sign::Negative)
            } else {
                SampleOutcome::Indeterminate
            };
        }
    });
}

/// **[`one_sided`] for a proof's inequality**, read as [`prove`] reads one: at
/// the least band, with no `Band` parameter.
pub fn prove_one_sided<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    why: &'static str,
) -> OneSided {
    one_sided(name, margin, Band::least(), why)
}

/// **Whether `margin` is proved positive** ([`prove`]), for a question of
/// two ways that is asked one way and then the other: which way two curves
/// run, which side of an arc a point is on. The sign shown is on the record,
/// since the answer is read off it, and an undecided one is not: "not
/// proved" either way is the caller's to say, and `why` says what is asked
/// then. A test that only prunes a search is [`prove_one_sided`].
///
/// A zero and a negative sign are on the record too. A question that is
/// answered the second way has shown its first way negative, and that sign
/// is all that says so: without it both answers leave one record, a positive
/// sign, and a leaf where the answer has turned reads as the witness did.
pub fn proved<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    why: &'static str,
) -> bool {
    shown(name, margin, Band::least(), why) == Some(Sign::Positive)
}

/// **The sign `margin` is shown to have**, on the record where it is, and
/// `None`, leaving nothing, where it is undecided: for a search whose answer
/// is read off the signs shown, and which goes on past one that is not.
/// `why` is [`one_sided`]'s, and what the caller owes is that door's.
pub fn shown<T: Decide, A: MarginTerms, N: Names>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
    why: &'static str,
) -> Option<Sign> {
    let read = one_sided(name, margin, band, why);
    let sign = read.shows()?;
    let _ = read.rests();
    Some(sign)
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
            top.recorded.extend(recorded);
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
    /// Shared, so that a holder behind a lock can hand itself out.
    recorded: std::sync::Arc<Recorded>,
    /// The role its verdicts and marks were stamped in ([`checking`]).
    taken_as: Role,
    /// Whether it was taken inside an attempt of [`read_in_turn`], where
    /// [`check_unlogged`] hands its escalation to the frame.
    in_attempt: bool,
    /// Whether the derivation left a sample.
    #[cfg(feature = "probe")]
    sampled: bool,
    /// What a test build checks a held value against ([`Reference`]).
    #[cfg(any(test, feature = "read-pins-testing"))]
    reference: Option<std::sync::Arc<Reference>>,
}

/// **A second derivation, made where the held one was**, for a test build to
/// compare a later one with ([`replay_or_derive`]).
///
/// The held value itself is not compared: a derivation names what it mints
/// by the scope it runs in ([`crate::sym::MintScope`]), so one made at a later
/// ask names every value with no expression otherwise, and every expression
/// over one. The reference and the later derivation run in one scope that
/// gives its names back ([`crate::sym::trial_anew`]), so they name alike what
/// they derive alike.
#[cfg(any(test, feature = "read-pins-testing"))]
#[derive(Debug, PartialEq)]
struct Reference {
    scope: crate::sym::MintScope,
    /// The value's.
    text: String,
    record: Replayable,
}

/// `work`, run under its own frame, its record spliced where this
/// thread's decisions go, and handed back with the scope it was taken in
/// for a holder to keep and replay in place of deriving again
/// ([`replay_or_derive`]).
pub fn run_replayable<R>(work: impl FnOnce() -> R) -> (R, Replayable) {
    let (out, recording, record) = held_replayable(work);
    splice(recording);
    (out, record)
}

/// `work` run under its own frame, with its recording where nothing has it
/// yet and its record for a holder to keep.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, home: a derivation's record, kept to replay; its run is spliced by the door that enters it, or left off the log of a reader that only builds on it"
)]
fn held_replayable<R>(work: impl FnOnce() -> R) -> (R, Detached, Replayable) {
    let taken_as = current_role();
    let (out, recording) = detached(work);
    let record = Replayable {
        recorded: std::sync::Arc::new(recording.recorded().clone()),
        taken_as,
        in_attempt: in_attempt(),
        #[cfg(feature = "probe")]
        sampled: !recording.samples().is_empty(),
        #[cfg(any(test, feature = "read-pins-testing"))]
        reference: None,
    };
    (out, recording, record)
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
    /// - **An attempt.** `None` inside an attempt of [`read_in_turn`] for
    ///   a record taken outside one, and the reverse: an unlogged check
    ///   hands its escalation to the frame only inside one.
    /// - **What a replay cannot leave.** `None` for a derivation that
    ///   left a K sample, and while this thread keeps every decision of
    ///   the symbolic lane ([`crate::sym::decisions_listed`]): neither is
    ///   in the record.
    ///
    /// Three things differ and are not asked, since this record does not
    /// hold them:
    ///
    /// - **What the derivation left in the symbolic session**: its counts,
    ///   roots and registrations ([`crate::sym::NodeRecord`]). A value kept
    ///   inside the node that derived it leaves them there once
    ///   ([`replay_or_derive`]). A result that several nodes read keeps
    ///   them beside this record, and each reader is given both
    ///   ([`serve_or_derive`]).
    /// - **The open mint scope's ordinal.** A derivation that mints an
    ///   unknown ([`crate::sym::MintScope`]) advances it and a replay does
    ///   not, so what is minted after it bears another name. A name says
    ///   only which unknown is which. A held value can carry one out of its
    ///   derivation (a marched section's witness point does), and it is the
    ///   same unknown for every reader.
    /// - **The watches** ([`margin_watch`], [`door_watch`]) see a derivation,
    ///   and no replay. They are instruments of test builds that answer what
    ///   was read, and nothing was.
    #[must_use]
    pub fn here(&self) -> Option<Recorded> {
        let role = self.role_here()?;
        let mut recorded = Recorded::default();
        recorded.extend_as(&self.recorded, role);
        Some(recorded)
    }

    /// Whether this record is a derivation's here ([`Self::here`]).
    #[must_use]
    pub fn stands_here(&self) -> bool {
        self.role_here().is_some()
    }

    /// The rule of [`Self::here`]: `None` where a replay is not exact, and
    /// otherwise the role that every verdict and mark takes here, or
    /// `None` within where each keeps its own.
    fn role_here(&self) -> Option<Option<Role>> {
        #[cfg(feature = "probe")]
        if self.sampled {
            return None;
        }
        if self.in_attempt != in_attempt() || crate::sym::decisions_listed() {
            return None;
        }
        match (current_role(), self.taken_as) {
            (now, then) if now == then => Some(None),
            (Role::Check, Role::Choice) => Some(Some(Role::Check)),
            _ => None,
        }
    }

    /// **This record, relogged in place of the derivation it stands for,
    /// where that is exact** ([`Self::here`]), and whether it was. It is
    /// copied into the frame that is open and nowhere else, so where none
    /// is open a replay costs nothing.
    fn replay(&self) -> bool {
        let Some(role) = self.role_here() else {
            return false;
        };
        FRAMES.with(|f| {
            if let Some(top) = f.borrow_mut().last_mut() {
                top.recorded.extend_as(&self.recorded, role);
            }
        });
        true
    }
}

/// **What deriving a kept result left**, for each of its readers to hold
/// as if it had derived it ([`serve_or_derive`]).
#[derive(Clone, Debug)]
pub struct Left {
    /// On the log.
    log: Replayable,
    /// In the symbolic session; empty outside one.
    sym: std::sync::Arc<crate::sym::NodeRecord>,
}

/// What a door over a kept value gave ([`serve_or_derive`],
/// [`replay_or_derive`]): `K` is what a holder keeps beside the value.
#[derive(Debug)]
pub enum Got<H, R = H, K = Replayable> {
    /// The held value, its derivation's record entered as the door says.
    Held(H),
    /// A value derived here, and its record for the caller to keep beside
    /// it.
    Derived(R, K),
}

/// The held value with its record replayed, and `derive` unspent; or what
/// `derive` gave.
fn serve<H, R, D: FnOnce() -> R>(
    held: Option<(H, &Replayable)>,
    derive: D,
) -> Result<(H, &Replayable, D), (R, Replayable)> {
    match held.filter(|(_, record)| record.replay()) {
        Some((held, record)) => Ok((held, record, derive)),
        None => Err(run_replayable(derive)),
    }
}

/// **A result kept for several readers, or a derivation where nothing is
/// held or its record is not exact here** ([`Replayable::here`]): the one
/// door from a kept result to what its reader leaves, on the log and in
/// the symbolic session alike. The derivation runs in `mints`, apart from
/// the reader that asked ([`crate::sym::MintScope::kept`]), and every
/// reader rests on what it left, the first as any other.
///
/// What is held can be a guard or a reference to where the result is
/// kept, and `held` is spent only where the result is handed over. A
/// derivation comes back with what it left, for the caller to keep where
/// it is a result to keep: a refusal is one that the caller drops.
///
/// It checks no replay against a derivation. A holder comes here, and not
/// to [`replay_or_derive`], where its result is read by several nodes and
/// is too much to derive again at each read in a test build. It owes a row
/// of its own that holds a replayed record to a derived one, and says at
/// its own type why it is not checked.
pub fn serve_or_derive<H, R>(
    held: Option<(H, &Left)>,
    mints: crate::sym::MintScope,
    derive: impl FnOnce() -> R,
) -> Got<H, R, Left> {
    if let Some((held, left)) = held.filter(|(_, left)| left.log.replay()) {
        crate::sym::rest_on(&left.sym);
        return Got::Held(held);
    }
    let ((derived, sym), log) = run_replayable(|| mints.kept(derive));
    crate::sym::rest_on(&sym);
    Got::Derived(derived, Left { log, sym })
}

/// **[`serve_or_derive`] for a reader that builds on the result and does
/// not take it**: the result's decisions are entered by the readers that
/// take it, so this one enters none of them, held or derived, and holds
/// what it registered in the symbolic session alone
/// ([`crate::sym::reads`]). What is held serves it in any scope, since
/// nothing is replayed.
pub fn read_or_derive<H, R>(
    held: Option<(H, &Left)>,
    mints: crate::sym::MintScope,
    derive: impl FnOnce() -> R,
) -> Got<H, R, Left> {
    if let Some((held, left)) = held {
        crate::sym::reads([&left.sym]);
        return Got::Held(held);
    }
    let ((derived, sym), _, log) = held_replayable(|| mints.kept(derive));
    crate::sym::reads([&sym]);
    Got::Derived(derived, Left { log, sym })
}

/// **A value held from its derivation, or derived again where its record
/// is not exact here**, inside the node that derived it: what it left in
/// the symbolic session is that node's already, and is not left again
/// ([`serve_or_derive`] is the door of a result that several nodes read).
/// Every test build checks it.
///
/// *Not yet* the one door: three holders keep a raw [`Recorded`] and
/// [`relog`] it, asking nothing of the scope
/// (`work/leafrecord/three-holders-relog-a-kept-record-without-asking-whether-it-is-exact-here.md`).
///
/// Where nothing is `held`, or its record is not what deriving would
/// record in this scope ([`Replayable::here`]), `derive` runs under its
/// own decision frame ([`run_replayable`]), whose record is spliced where
/// the caller's decisions go and handed back with the value. Otherwise
/// the held value is returned and its derivation's record replayed in the
/// derivation's place ([`relog`]), so the frame holds exactly what
/// deriving it would have left.
///
/// The caller keeps what is derived where it held nothing, and hands that in
/// at each later ask. A holder that would rather keep a later derivation hands
/// in nothing for it ([`Replayable::stands_here`]).
///
/// The caller owes that the held value is one `derive` would return: it
/// compares what the derivation reads, or holds the inputs fixed. In every
/// test build (`cfg(test)` here, and `read-pins-testing` for the crates
/// that depend on this one) the door checks it, by three derivations:
///
/// - the held one;
/// - in a symbolic session, a [`Reference`] made right after it. That the two
///   are one value is what the check assumes: it looks for what moved since;
/// - another at each ask that the record serves. It must record what the held
///   one did, and give the reference's value and record, name for name.
///   Outside a session nothing is named by a scope, and it must give the held
///   value itself.
///
/// The last two run in a [`trial`]'s frame, so that a build with the check and
/// one without leave the same records. All are compared by text, since a
/// margin that is no number is not equal to itself, and a Zero that a
/// deferring session keeps ([`crate::sym::deferred`]) is there what it defers
/// and not its entry's number, which no two derivations share. A release
/// build carries no such check.
///
/// # Panics
///
/// In a test build, where the value derived again is not the held one's, or
/// records other decisions.
pub fn replay_or_derive<H: core::fmt::Debug, R: core::fmt::Debug>(
    held: Option<(H, &Replayable)>,
    derive: impl Fn() -> R,
) -> Got<H, R> {
    // A holder that hands in a value keeps that one, so what is derived beside
    // it needs no reference.
    #[cfg(any(test, feature = "read-pins-testing"))]
    let scope = held
        .is_none()
        .then(|| crate::sym::MintScope::checking(PIN))
        .flatten();
    match serve(held, &derive) {
        Ok((held, record, _)) => {
            #[cfg(any(test, feature = "read-pins-testing"))]
            check_held(&held, record, &derive);
            #[cfg(not(any(test, feature = "read-pins-testing")))]
            let _ = record;
            Got::Held(held)
        }
        Err((derived, record)) => {
            #[cfg(any(test, feature = "read-pins-testing"))]
            let record = Replayable {
                reference: scope.map(|s| std::sync::Arc::new(Reference::made(s, &derive))),
                ..record
            };
            Got::Derived(derived, record)
        }
    }
}

#[cfg(any(test, feature = "read-pins-testing"))]
impl Reference {
    /// `derive` run in `scope`, its text and record.
    fn made<R: core::fmt::Debug>(scope: crate::sym::MintScope, derive: impl Fn() -> R) -> Self {
        // The check's reading is none of the caller's, so no watch sees it, and
        // no counter of work counts it.
        let _check = held_check::enter();
        #[cfg(feature = "test-support")]
        let _unwatched = Watches::NONE.carry();
        let (text, _, record) = crate::sym::trial_anew(scope, || {
            let (value, recording, record) = held_replayable(derive);
            (text_of(&value), recording, record)
        });
        Self {
            scope,
            text,
            record,
        }
    }
}

/// `value`'s text, a deferred Zero in it written as what it defers.
#[cfg(any(test, feature = "read-pins-testing"))]
fn text_of(value: &impl core::fmt::Debug) -> String {
    crate::sym::deferred::spelling_entries(|| format!("{value:?}"))
}

/// [`replay_or_derive`]'s check of `held`, whose `record` was served.
#[cfg(any(test, feature = "read-pins-testing"))]
fn check_held<R: core::fmt::Debug>(
    held: &impl core::fmt::Debug,
    record: &Replayable,
    derive: impl Fn() -> R,
) {
    let differs = "a held value differs from the one derived again";
    // As a reference's ([`Reference::made`]).
    let _check = held_check::enter();
    #[cfg(feature = "test-support")]
    let _unwatched = Watches::NONE.carry();
    let Some(reference) = &record.reference else {
        let again = crate::sym::trial(&[PIN], || {
            let (value, recording, record) = held_replayable(derive);
            (text_of(&value), recording, record)
        });
        check_recorded(record, &again.2.recorded, text_of);
        assert!(again.0 == text_of(held), "{differs}");
        return;
    };
    let again = Reference::made(reference.scope, derive);
    // What the held one recorded, a deferred Zero as only that.
    let recorded = &again.record.recorded;
    check_recorded(record, recorded, |r| format!("{r:?}"));
    check_recorded(&reference.record, recorded, text_of);
    assert!(again.text == reference.text, "{differs}");
}

/// Whether `record`, as it stands here, is `recorded` by `text`.
#[cfg(any(test, feature = "read-pins-testing"))]
fn check_recorded(record: &Replayable, recorded: &Recorded, text: impl Fn(&Recorded) -> String) {
    let here = record
        .here()
        .unwrap_or_else(|| unreachable!("a record just replayed here is exact here"));
    assert!(
        text(recorded) == text(&here),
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
}

/// **[`replay_or_derive`] for a value held from another derivation than the
/// one that checks it** (a certificate proved on a wider span). In a test build
/// `derive` proves it again at each ask that the record serves, `agree` judges
/// the two, and their records must be the same.
///
/// # Panics
///
/// In a test build, where the two do not agree or record other decisions.
#[cfg_attr(
    not(any(test, feature = "read-pins-testing")),
    allow(unused_variables, clippy::needless_pass_by_value)
)]
pub fn replay_or_prove<R>(
    held: Option<(R, &Replayable)>,
    derive: impl FnOnce() -> R,
    agree: impl FnOnce(&R, &R) -> bool,
) -> Got<R> {
    let (held, record, derive) = match serve(held, derive) {
        Ok(served) => served,
        Err((derived, record)) => return Got::Derived(derived, record),
    };
    #[cfg(any(test, feature = "read-pins-testing"))]
    {
        let _check = held_check::enter();
        let (again, _, proved) = crate::sym::trial(&[PIN], || held_replayable(derive));
        check_recorded(record, &proved.recorded, text_of);
        assert!(
            agree(&held, &again),
            "a held value differs from the one derived again"
        );
    }
    Got::Held(held)
}

/// The mint scope of [`replay_or_derive`]'s check.
#[cfg(any(test, feature = "read-pins-testing"))]
// work-bound: unspendable — no loop: the name of a mint scope
const PIN: u64 = u64::from_be_bytes(*b"read pin");

/// The one body behind [`splice`] and [`splice_superseded`]: they differ
/// only in whether the escalation channel travels.
fn splice_channels(recording: Detached, escalations: bool) {
    let Detached {
        mut recorded,
        #[cfg(feature = "probe")]
        samples,
    } = recording;
    if !escalations {
        recorded.escalations.clear();
    }
    FRAMES.with(|f| {
        if let Some(top) = f.borrow_mut().last_mut() {
            top.recorded.extend(&recorded);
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

/// How a recorded classification came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(feature = "probe")]
pub enum SampleOutcome {
    /// A definite sign.
    Definite(Sign),
    /// **Short of the band's escalation**, asked for nothing else
    /// ([`decide_past`]): a zero, or in the sliver band, where the length
    /// answers and its sign would not. The threshold it was read against is
    /// the escalation, so it is evidence about K.
    Within,
    /// **A lower bound on a distance that is not past the band**
    /// ([`decide_apart`]), wherever short of it, or a step of a search that
    /// settled nothing ([`search_step`]): neither rests on a threshold being
    /// cleared, so neither is evidence about K.
    NotShown,
    /// The margin landed in the ambiguity band.
    Indeterminate,
    /// The margin was poisoned (NaN).
    Invalid,
    /// **The symbolic tier answered** (`crate::sym`, ERROR-DESIGN E12):
    /// the margin's expression is zero wherever the construction takes
    /// the decisions it took, so `Zero` was proven and no enclosure was
    /// consulted. One outcome for every way the tier reaches a zero.
    ///
    /// A separate outcome rather than a `Definite(Sign::Zero)` row, and
    /// the distinction is the whole E12 evidence: this sample's margin
    /// was never CLASSIFIED against the band, so it is never a rule-1
    /// in-band landing and never evidence about K. What it is evidence
    /// about is the ratio of symbolic to numeric decisions, which is
    /// what the tier exists to move.
    Symbolic,
}

#[cfg(feature = "probe")]
impl SampleOutcome {
    /// **Every outcome, once** — the roster a consumer enumerates
    /// instead of writing its own `match`.
    ///
    /// `tests::all_lists_every_variant` matches on each variant to
    /// prove the list is complete, so adding one without listing it
    /// here reds a test rather than leaving a silent hole in whatever
    /// derives from it.
    pub const ALL: [Self; 8] = [
        Self::Definite(Sign::Negative),
        Self::Definite(Sign::Zero),
        Self::Definite(Sign::Positive),
        Self::Within,
        Self::NotShown,
        Self::Indeterminate,
        Self::Invalid,
        Self::Symbolic,
    ];

    /// **The one spelling of this outcome**, and the K sweep's CSV
    /// vocabulary.
    ///
    /// It exists because there were five hand-kept copies of this
    /// `match` — four in Rust test harnesses that write the CSV, one in
    /// `tools/k-lint` that reads it — and when the symbolic outcome arrived
    /// the writers learned it and the reader did not. The reader was
    /// right to refuse a token it did not know; nobody noticed, because
    /// the CI row that would have said so could not fail. A vocabulary
    /// that must agree across a tool boundary gets ONE definition and a
    /// test that pins the boundary
    /// (`k-lint`'s `tests/outcome_vocabulary.rs`).
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Definite(Sign::Negative) => "negative",
            Self::Definite(Sign::Zero) => "zero",
            Self::Definite(Sign::Positive) => "positive",
            Self::Within => "within",
            Self::NotShown => "not_shown",
            Self::Indeterminate => "indeterminate",
            Self::Invalid => "invalid",
            Self::Symbolic => "symbolic",
        }
    }
}

/// One recorded classification: the raw material of a margin
/// distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg(feature = "probe")]
pub struct MarginSample {
    /// The predicate that classified the margin (the funnel's name).
    pub predicate: Predicate,
    /// The classified margin, in the predicate's units (meters for
    /// the geometric predicates; radians·arm-metered margins where a
    /// predicate documents an angular band — see each crate's
    /// predicate inventory).
    pub margin: f64,
    /// The band's coincidence threshold.
    pub band_zero: f64,
    /// The band's escalation threshold (= K·zero).
    pub band_escalate: f64,
    /// The classification outcome.
    pub outcome: SampleOutcome,
}

#[cfg(feature = "probe")]
impl MarginSample {
    /// **Decided on its sign alone**: classified against one of the two
    /// bands that hold a margin against no tolerance, [`Band::least`]
    /// (an exact order, a heuristic's choice) and
    /// [`Band::enclosure_sign`] (a sign that its enclosure certifies),
    /// whose thresholds carry no unit. Such a decision is no coincidence
    /// question against ε, so the margin has no scale a model's size
    /// could set. `[tolerance.margins]` makes a margin a length where it
    /// is classified against ε. A reader that asks how margins scale
    /// with the model reads this sample's outcome and not its magnitude.
    #[must_use]
    pub fn reads_sign_only(&self) -> bool {
        [Band::least(), Band::enclosure_sign()]
            .iter()
            .any(|b| self.band_zero == b.zero() && self.band_escalate == b.escalate())
    }
}

/// Installs a fresh, empty sample sink for the current thread (dropping
/// any samples already recorded).
#[cfg(feature = "probe")]
pub fn start_recording() {
    SINK.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Removes the sink and returns everything recorded since
/// [`start_recording`]. Returns an empty vector if recording was never
/// started on this thread.
#[cfg(feature = "probe")]
pub fn take_samples() -> Vec<MarginSample> {
    SINK.with(|s| s.borrow_mut().take()).unwrap_or_default()
}

/// Records one sample if a sink is installed (called by [`Probe`]).
#[cfg(feature = "probe")]
fn record(margin: f64, band: Band, outcome: SampleOutcome) {
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut() {
            sink.push(MarginSample {
                predicate: CURRENT.with(Cell::get),
                margin,
                band_zero: band.zero(),
                band_escalate: band.escalate(),
                outcome,
            });
        }
    });
}

/// **Re-tags the sample just recorded as `outcome`** —
/// [`SampleOutcome::Symbolic`], the symbolic tier's door into the SAME
/// funnel population (`crate::sym`'s `Decide` impl calls it where the
/// tier overrides the numeric answer).
///
/// A re-tag rather than a second `record`, and that is the whole design:
/// `Sym<T>` asks its base scalar first (its domain refusal is clause 1
/// of the theorem), so at `Probe` the base scalar has ALREADY pushed the
/// sample with the margin it classified. Re-tagging keeps that margin —
/// a real number a reader can compare against the band — and keeps the
/// count exact, where recording a second row would double-count one
/// decision and inventing a margin would fabricate one.
///
/// No sink, or nothing recorded (every scalar but `Probe`): a no-op.
///
/// **The sample is named by INDEX, taken before the base scalar ran**,
/// never by position afterwards. `sink.last_mut()` was the first
/// spelling and it was wrong: at `Sym<Interval>` the base scalar records
/// nothing, so "the last sample" was whatever some earlier `Probe`
/// decision had left there — an unrelated row, and re-labelling an
/// `Indeterminate` one would have erased a rule-1 landing from the
/// population that exists to count them. [`sink_mark`] answers where
/// this decision's own sample WOULD go; re-tagging that index and only
/// when the base scalar actually filled it ties the two together by
/// construction.
#[cfg(feature = "probe")]
pub(crate) fn retag_at(mark: Option<usize>, outcome: SampleOutcome) {
    let Some(at) = mark else { return };
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut()
            // Exactly one sample since the mark, and it is at `at`: the
            // base scalar recorded this decision and nothing else did.
            // Any other length means the base recorded nothing (a
            // non-`Probe` base, so there is no row of ours to re-tag)
            // or more than one, which no single `sign_within` can do —
            // and in either case the honest move is to leave the
            // population alone.
            && sink.len() == at + 1
            && let Some(mine) = sink.get_mut(at)
        {
            mine.outcome = outcome;
        }
    });
}

/// **One decision's reading of several margins, recorded as one sample**:
/// `ask` answers which of the margins it read the answer rests on, and that
/// margin's sample is kept, as the decision came out. Every scalar but
/// [`Probe`] records none. The re-valuation recorder keeps every margin, each
/// with whether this decision was answered.
pub(crate) fn one_sample(
    ask: impl FnOnce() -> (usize, Result<SettledSign, OpenSign>),
) -> Result<SettledSign, OpenSign> {
    #[cfg(feature = "probe")]
    let mark = sink_mark();
    #[cfg(feature = "sym-revalue-testing")]
    let compared = crate::sym::revalue::mark();
    let (rests_on, outcome) = ask();
    #[cfg(feature = "sym-revalue-testing")]
    crate::sym::revalue::settle_as_one(compared, outcome.is_ok());
    #[cfg(feature = "probe")]
    SINK.with(|s| {
        if let Some(mark) = mark
            && let Some(sink) = s.borrow_mut().as_mut()
            && let Some(mut kept) = sink.get(mark + rests_on).copied()
        {
            if let Err(e) = &outcome {
                kept.outcome = SampleOutcome::of_undecided(e);
            }
            sink.truncate(mark);
            sink.push(kept);
        }
    });
    #[cfg(not(feature = "probe"))]
    let _ = rests_on;
    outcome
}

/// The predicate name of the decision in flight — what [`Probe`]
/// records a sample under, read here by `crate::sym`'s shape report.
pub(crate) fn current_predicate() -> Predicate {
    CURRENT.with(Cell::get)
}

/// **Where the next recorded sample will land**, or `None` when no sink
/// is installed — the index [`retag_at`] re-tags.
///
/// Read BEFORE the base scalar decides, so the index names this
/// decision's own row rather than whatever happens to be last later.
#[cfg(feature = "probe")]
pub(crate) fn sink_mark() -> Option<usize> {
    SINK.with(|s| s.borrow().as_ref().map(Vec::len))
}

/// A transparent `f64` wrapper that records every sign classification —
/// the K-experiment recording scalar (module docs).
///
/// `Real` delegates every operation to the `f64` implementation
/// (through `<f64 as Real>`, so libm routing and all f64 semantics are
/// inherited verbatim); `Decide` delegates and records. Decisions are
/// therefore bit-identical to a plain `f64` run by construction.
#[derive(Clone, Copy, Debug)]
#[cfg(feature = "probe")]
pub struct Probe(pub f64);

#[cfg(feature = "probe")]
impl core::ops::Add for Probe {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Sub for Probe {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Mul for Probe {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Div for Probe {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self(self.0 / rhs.0)
    }
}

#[cfg(feature = "probe")]
impl core::ops::Neg for Probe {
    type Output = Self;

    fn neg(self) -> Self {
        Self(-self.0)
    }
}

/// A point, as `f64` is: the K recorder's value is the comparison the
/// construction makes, and no box is read.
#[cfg(feature = "probe")]
impl crate::sym::LaneBox for Probe {
    fn over_a_box(self) -> Option<crate::Interval> {
        None
    }
}

#[cfg(feature = "probe")]
impl Real for Probe {
    /// **Never the same**: the recording scalar's K samples are its
    /// purpose, so no certificate is read by its support here; each is
    /// derived where it is asked, and records its margins.
    fn same_value(self, other: Self) -> bool {
        let _ = (self, other);
        false
    }

    /// `f64`'s verbatim.
    fn same_number(self, other: Self) -> bool {
        self.0.same_number(other.0)
    }

    /// **INEXACT**, `f64`'s verbatim: the recording scalar's value
    /// channel IS an `f64` and every comparison it makes is that
    /// `f64`'s.
    const WITNESS: crate::real::Witness = <f64 as Real>::WITNESS;

    const NAME: &'static str = "telemetry probe";

    type Carries<C: Clone + core::fmt::Debug + Send + Sync + 'static> = C;

    fn certified<D: crate::CertifyHalf<Self>>(
        half: D,
    ) -> Result<Self::Carries<D::Record>, D::Finding> {
        half.run()
    }

    type Admits<C: Clone + core::fmt::Debug + Send + Sync + 'static> = crate::real::Admission<C>;

    fn admitted<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        held: &crate::real::Admission<C>,
    ) -> &C {
        held.value()
    }

    type Expression = crate::real::NoExpression;

    fn expression(self) -> Option<crate::real::NoExpression> {
        None
    }

    /// The probe itself: it records the decisions its value meets.
    type Value = Self;

    fn without_tangent(self) -> Self {
        self
    }

    fn view<F: crate::value_view::OverScalar>(
        x: &F::At<Self>,
    ) -> crate::value_view::ValueView<'_, F::At<Self>> {
        crate::value_view::ValueView::Same(x)
    }

    fn from_f64(x: f64) -> Self {
        Self(x)
    }

    fn from_computed(x: f64) -> Self::Value {
        Self(x)
    }

    fn from_place(x: f64) -> Self {
        Self(x)
    }

    fn from_bound(b: crate::predicate::HeldBound) -> Self {
        Self(b.get())
    }

    fn told_reading(&self) -> crate::told::Reading {
        crate::told::Reading::value(self.0)
    }

    /// The recording scalar's value channel IS an `f64`, so the
    /// registered-identity witness is `f64`'s verbatim
    /// ([`Real::register_equal`]) — inexact ([`Real::WITNESS`] above
    /// is `f64`'s too), so its refusal is `Disputed` and it never
    /// answers `Contradicted`.
    fn register_equal(self, other: Self, tol: Tol) -> crate::sym::SymRegistration {
        self.0.register_equal(other.0, tol)
    }

    fn zero() -> Self {
        Self(<f64 as Real>::zero())
    }

    fn one() -> Self {
        Self(<f64 as Real>::one())
    }

    fn pi() -> Self {
        Self(<f64 as Real>::pi())
    }

    fn tau() -> Self {
        Self(<f64 as Real>::tau())
    }

    fn sqrt(self) -> Self {
        Self(Real::sqrt(self.0))
    }

    fn difference_dot(q: [Self; 3], o: [Self; 3], n: [Self; 3]) -> Self {
        Self(f64::difference_dot(
            q.map(|x| x.0),
            o.map(|x| x.0),
            n.map(|x| x.0),
        ))
    }

    fn nearest_rotation(m: [[Self; 3]; 3]) -> [[Self; 3]; 3] {
        f64::nearest_rotation(m.map(|c| c.map(|x| x.0))).map(|c| c.map(Self))
    }

    fn nearest_unit(v: [Self; 3]) -> [Self; 3] {
        f64::nearest_unit(v.map(|x| x.0)).map(Self)
    }

    fn unit_along(v: [Self; 3]) -> [Self; 3] {
        f64::unit_along(v.map(|x| x.0)).map(Self)
    }

    fn cross_of_units(u: [Self; 3], v: [Self; 3]) -> [Self; 3] {
        f64::cross_of_units(u.map(|x| x.0), v.map(|x| x.0)).map(Self)
    }

    fn axis_foot(
        at: [Self; 3],
        by: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        r: Self,
    ) -> crate::AxisFoot<Self> {
        let f = |p: [Self; 3]| p.map(|x| x.0);
        let foot = f64::axis_foot(f(at), f(by), f(o), f(k), r.0);
        crate::AxisFoot {
            radial: foot.radial.map(Self),
            offset: Self(foot.offset),
        }
    }

    fn cone_foot(
        at: [Self; 3],
        by: [Self; 3],
        apex: [Self; 3],
        k: [Self; 3],
        slope: Self,
    ) -> crate::ConeFoot<Self> {
        let f = |p: [Self; 3]| p.map(|x| x.0);
        let foot = f64::cone_foot(f(at), f(by), f(apex), f(k), slope.0);
        crate::ConeFoot {
            radial: foot.radial.map(Self),
            height: Self(foot.height),
            offset: Self(foot.offset),
        }
    }

    fn slope_sin_cos(self) -> (Self, Self) {
        let (sin, cos) = self.0.slope_sin_cos();
        (Self(sin), Self(cos))
    }

    fn sphere_offset(at: [Self; 3], o: [Self; 3], r: Self) -> Self {
        Self(f64::sphere_offset(at.map(|x| x.0), o.map(|x| x.0), r.0))
    }

    fn tube_stand(
        rho: Self,
        at: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        major: Self,
        minor: Self,
    ) -> Self {
        let f = |p: [Self; 3]| p.map(|x| x.0);
        Self(f64::tube_stand(rho.0, f(at), f(o), f(k), major.0, minor.0))
    }

    fn harmonic_belly(curve: crate::StoredHarmonic<Self>, o: [Self; 3], n: [Self; 3]) -> Self {
        Self(f64::harmonic_belly(
            curve.map(|x| x.0),
            o.map(|x| x.0),
            n.map(|x| x.0),
        ))
    }

    fn quartic_sign_algebra(p: Self, q_hat: Self, s: Self) -> [Self; 2] {
        f64::quartic_sign_algebra(p.0, q_hat.0, s.0).map(Self)
    }

    fn abs(self) -> Self {
        Self(Real::abs(self.0))
    }

    fn is_poison(self) -> bool {
        Real::is_poison(self.0)
    }

    fn is_bounded(self) -> bool {
        Real::is_bounded(self.0)
    }

    fn powi(self, n: i32) -> Self {
        Self(Real::powi(self.0, n))
    }

    fn sin_cos(self) -> (Self, Self) {
        let (s, c) = Real::sin_cos(self.0);
        (Self(s), Self(c))
    }

    fn left_out(self) -> Self {
        Self(Real::left_out(self.0))
    }

    fn less_sin(self) -> Self {
        Self(Real::less_sin(self.0))
    }

    fn tan(self) -> Self {
        Self(Real::tan(self.0))
    }

    fn asin(self) -> Self {
        Self(Real::asin(self.0))
    }

    fn acos(self) -> Self {
        Self(Real::acos(self.0))
    }

    fn atan(self) -> Self {
        Self(Real::atan(self.0))
    }

    fn atan2(self, x: Self) -> Self {
        Self(Real::atan2(self.0, x.0))
    }

    fn direction_angle(self, x: Self) -> Self {
        Self(self.0.direction_angle(x.0))
    }

    fn min(self, other: Self) -> Self {
        Self(Real::min(self.0, other.0))
    }

    fn max(self, other: Self) -> Self {
        Self(Real::max(self.0, other.0))
    }

    fn floor(self) -> Self {
        Self(Real::floor(self.0))
    }

    fn copysign(self, sign: Self) -> Self {
        Self(Real::copysign(self.0, sign.0))
    }

    fn between(lo: Self, hi: Self) -> Self {
        Self(Real::between(lo.0, hi.0))
    }

    fn select_le_zero(self, when_le: Self, when_gt: Self) -> Self {
        Self(Real::select_le_zero(self.0, when_le.0, when_gt.0))
    }
}

/// `Probe` brackets itself exactly, like `f64` (it IS an f64 with a
/// recorder attached; delegation is exact, so the bracket is the
/// value). Needed so `Bounds`-bounded construction sugar (e.g. the
/// profile fillet constructor) runs at the recording scalar.
#[cfg(feature = "probe")]
impl Bounds for Probe {
    fn ends(self) -> Option<crate::Ends> {
        Bounds::ends(self.0)
    }

    fn on_value<H: crate::BracketHalf<Self>>(half: H) -> H::Out {
        half.run()
    }
}

/// `Probe` certifies exactly as `f64` does, and for the same reason: it
/// IS an `f64` with a recorder attached, so its value is its whole
/// domain-violation channel and it refuses on NaN and only on NaN.
/// Delegating rather than restating the test is what keeps the two in
/// step: a `--features probe` build that refused where the `f64` build
/// certifies, or certified where it refuses, is precisely the divergence
/// D9 forbids of this scalar.
#[cfg(feature = "probe")]
impl crate::real::CertifiedEnclosure for Probe {
    fn bracket_read(self) -> crate::Interval {
        crate::real::CertifiedEnclosure::bracket_read(self.0)
    }

    fn certified_bracket(self) -> Option<crate::Ends> {
        crate::real::CertifiedEnclosure::certified_bracket(self.0)
    }

    fn carried<C: Clone + core::fmt::Debug + Send + Sync + 'static>(record: C) -> C {
        record
    }

    fn held<C: Clone + core::fmt::Debug + Send + Sync + 'static>(held: &C) -> &C {
        held
    }

    fn admit<C: Clone + core::fmt::Debug + Send + Sync + 'static>(
        value: C,
        _: crate::real::door::AdmitDoor,
    ) -> crate::real::Admission<C> {
        crate::real::Admission::of(value)
    }
}

/// `Probe` locates spans through its `f64` (module docs of
/// [`crate::spline::locate`]): it IS an `f64` with a recorder, and span
/// selection is structure selection, not a recorded decision — no
/// margin sample is emitted (span choice never drives topology). The
/// one branch it takes, locating nothing at NaN, is a poison test on
/// the value, not a margin compared against a band, so it records
/// nothing either.
#[cfg(feature = "probe")]
impl crate::spline::SpanLocate for Probe {
    fn locate_spans<'a>(
        self,
        knots: &'a crate::spline::KnotVector,
    ) -> Option<crate::spline::SpanSet<'a>> {
        crate::spline::SpanLocate::locate_spans(self.0, knots)
    }

    fn enclosure_hull(self, _other: Self) -> Self {
        // Unreachable through the evaluators (single-span locator, like
        // f64); total anyway — poison, never a fabricated value.
        Self(f64::NAN)
    }

    fn point_value(self) -> Option<f64> {
        crate::spline::SpanLocate::point_value(self.0)
    }

    fn same_in_every_channel(self, other: Self) -> bool {
        crate::spline::SpanLocate::same_in_every_channel(self.0, other.0)
    }

    fn plain_constant(self) -> Option<f64> {
        crate::spline::SpanLocate::plain_constant(self.0)
    }

    fn read_exactly<const N: usize>(exact: [Self; N], _: impl FnOnce() -> [Self; N]) -> [Self; N] {
        exact
    }

    fn moving_as<const N: usize>(
        exact: [Self; N],
        _: &[Self],
        _: impl FnOnce() -> [Self; N],
    ) -> [Self; N] {
        exact
    }

    fn split_projective<A: crate::spline::ProjectiveSplit<Self>>(arm: A) -> A::Out {
        arm.projective()
    }
}

#[cfg(feature = "probe")]
impl Decide for Probe {
    fn reach_over(self) -> crate::solved::Reach {
        self.0.reach_over()
    }

    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        let against = against.into();
        let outcome = self.0.sign_within(against);
        let sample = match &outcome {
            Ok(decided) if against.asks_past() && decided.sign == Sign::Zero => {
                SampleOutcome::Within
            }
            Ok(decided) if against.asks_apart() && decided.sign != Sign::Positive => {
                SampleOutcome::NotShown
            }
            Ok(decided) => SampleOutcome::Definite(decided.sign),
            Err(e) => SampleOutcome::of_undecided(e),
        };
        record(self.0, against.band(), sample);
        outcome
    }

    /// The sample is of the end that is a bound, and not of a side left open.
    fn undecided_between((lo, hi): (f64, f64), against: Against) -> OpenSign {
        let undecided = f64::undecided_between((lo, hi), against);
        let bound = if hi.is_finite() { hi } else { lo };
        let sample = SampleOutcome::of_undecided(&undecided);
        record(bound, against.band(), sample);
        undecided
    }
}

#[cfg(feature = "probe")]
impl SampleOutcome {
    /// The outcome of a decision that ended undecided.
    fn of_undecided(e: &OpenSign) -> Self {
        if e.margin.is_invalid() {
            Self::Invalid
        } else {
            Self::Indeterminate
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::tolerance::Tol;

    crate::decisions! {
        /// What this file's rows decide.
        enum StatsAsked {
            Claim,
            LaneGate,
            LaneStraddle,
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

    fn names(r: &Recorded) -> Vec<crate::decision::Predicate> {
        r.verdicts.iter().map(|v| v.predicate).collect()
    }

    /// How far inside its bound a claim's length stands, in ε:
    /// points, and enclosures between each two of them.
    fn margins() -> Vec<(f64, f64)> {
        let at = [
            -40.0, -10.5, -9.0, -3.0, -1.5, -0.5, 0.0, 0.5, 1.5, 3.0, 9.0, 10.5, 40.0,
        ];
        at.into_iter()
            .flat_map(|lo| at.into_iter().map(move |hi| (lo, hi)))
            .filter(|(lo, hi)| lo <= hi)
            .collect()
    }

    /// **A reading at both ends of a length is final only where every length
    /// between is refused by it.** Each end lies in band throughout, on a side of
    /// zero, or is decided, or is decided and taken back by a slack, which leaves
    /// no escalation of its own.
    ///
    /// Red where the lower end's refusal is handed on without asking the upper's,
    /// and where an end that a slack took back beside a decided one leaves nothing.
    #[test]
    fn a_length_read_at_both_ends_is_final_only_where_both_are_in_band_on_one_side() {
        #[derive(Clone, Copy, Debug)]
        enum Why {
            InBand(crate::decision::Escalation<StatsAsked>),
            Slack,
        }
        impl crate::decision::Reopened for Why {
            fn reopened(self) -> Self {
                match self {
                    Self::InBand(why) => Self::InBand(why.reopened()),
                    Self::Slack => Self::Slack,
                }
            }
        }
        #[derive(Clone, Copy, Debug)]
        enum End {
            At(f64),
            TakenBack(f64),
        }
        use End::{At, TakenBack};
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = band.zero();
        let read = |end: End| {
            let (End::At(at) | End::TakenBack(at)) = end;
            let over = crate::Interval::from_bounds((at - 0.1) * zero, (at + 0.1) * zero);
            let got = decide_reported(StatsAsked::LaneGate, Margin::of(over), band);
            match end {
                At(_) => got.map_err(Why::InBand),
                TakenBack(_) => got.map_err(Why::InBand).and(Err(Why::Slack)),
            }
        };
        // Whether the refusal is final where it is an escalation, and what is
        // left on the record.
        let open = Some(false);
        for (below, above, refusal, left) in [
            (At(5.0), At(6.0), Some(Some(true)), vec![true]),
            (At(-5.0), At(5.0), Some(open), vec![false]),
            (At(5.0), At(20.0), Some(open), vec![false]),
            (At(20.0), At(5.0), Some(open), vec![false]),
            (TakenBack(20.0), At(5.0), Some(open), vec![false]),
            (TakenBack(20.0), At(30.0), Some(open), vec![false]),
            (At(20.0), TakenBack(30.0), Some(open), vec![false]),
            (TakenBack(20.0), TakenBack(30.0), Some(None), vec![]),
            (At(20.0), At(30.0), None, vec![]),
        ] {
            let ends = (|| read(below), || read(above));
            let bracket = Bracket::open();
            let got = at_both_ends(StatsAsked::LaneStraddle, ends, Why::InBand, band);
            let log = bracket.finish();
            let said = got.err().map(|why| match why {
                Why::InBand(why) => Some(why.erased().terminal_sliver),
                Why::Slack => None,
            });
            let finals: Vec<_> = (log.escalations.iter())
                .map(|left| left.source.terminal_sliver)
                .collect();
            assert_eq!((said, finals), (refusal, left), "{below:?}, {above:?}");
        }
    }

    /// **A decision that panics leaves no name behind** on its thread, which
    /// may be one that a pool keeps. Red if the name is put back only where
    /// the decision answers.
    #[test]
    fn a_decision_that_panics_leaves_no_name_behind() {
        struct Panics;
        impl From<Panics> for Against {
            fn from(_: Panics) -> Self {
                panic!("the band is not to be had")
            }
        }
        let before = CURRENT.with(Cell::get);
        let caught = std::panic::catch_unwind(|| {
            classify_quoting(
                StatsAsked::ScopeCheck.predicate(),
                Margin::of(1.0),
                Panics,
                |e| e,
            )
        });
        assert!(caught.is_err());
        assert_eq!(CURRENT.with(Cell::get), before);
    }

    /// **A job reads and leaves nothing of the thread it runs on**, whose
    /// attempts may be another question's: an unsettled reading there is
    /// not the job's, and the job's is not the next one's. Red if
    /// [`Spawner::run`] does not set the flag aside, or does not put it back.
    #[test]
    fn a_job_and_its_thread_keep_their_unsettled_readings_apart() {
        let job = Spawner::here();
        for before in [false, true] {
            UNSETTLED.with(|u| u.set(before));
            let (found, left) = job.run(|| {
                let found = UNSETTLED.with(Cell::get);
                note_unsettled();
                (found, UNSETTLED.with(Cell::get))
            });
            assert_eq!((found, left), (false, true), "the job's own");
            assert_eq!(UNSETTLED.with(Cell::get), before, "the thread's own");
        }
        UNSETTLED.with(|u| u.set(false));
    }

    /// **[`decide_bound`] answers more than [`decide`] and never
    /// otherwise.** Over every enclosure, and at the points at `f64` too:
    /// it holds where the worst end is no more than ε past the bound,
    /// fails where the best is K·ε past, and is undecided between; where
    /// `decide` answers, the two agree; and a claim held both ways is
    /// exactly `decide`'s Zero, which is what `=` is. What it leaves
    /// undecided is `decide`'s own refusal, whole. Red where the claim is
    /// read against both sides, where the sides are swapped, or where a
    /// Zero does not hold.
    #[test]
    fn a_claim_on_a_bound_is_undecided_only_past_it() {
        use crate::interval::Interval;
        let (band, eps) = (band(), Tol::witness().eps());
        let mut settled = 0;
        for (lo, hi) in margins() {
            let within = Interval::from_bounds(lo * eps, hi * eps);
            let (one, two) = (
                decide_bound(StatsAsked::Claim, Margin::of(within), band),
                decide(StatsAsked::Claim, Margin::of(within), band),
            );
            let rule = crate::test_support::claim_on_a_bound((lo * eps, hi * eps), band);
            assert_eq!(one.as_ref().ok(), rule.as_ref(), "[{lo}, {hi}] ε inside");
            match (&one, &two) {
                (Ok(kept), Ok(sign)) => {
                    assert_eq!(*kept == Kept::Fails, *sign == Sign::Negative);
                }
                (Ok(kept), Err(_)) => {
                    assert_eq!(*kept, Kept::Holds, "[{lo}, {hi}]: only a hold is new");
                    settled += 1;
                }
                (Err(one), Err(two)) => assert_eq!(one, two, "[{lo}, {hi}]"),
                (Err(_), Ok(sign)) => panic!("[{lo}, {hi}] was decided {sign:?}"),
            }
            let mirror = decide_bound(StatsAsked::Claim, Margin::of(-within), band);
            assert_eq!(
                (one.as_ref().ok(), mirror.as_ref().ok())
                    == (Some(&Kept::Holds), Some(&Kept::Holds)),
                two == Ok(Sign::Zero),
                "[{lo}, {hi}]: `=` is both claims"
            );
            if lo == hi {
                let at_f64 = decide_bound(StatsAsked::Claim, Margin::of(lo * eps), band);
                assert_eq!(at_f64.ok(), one.ok(), "{lo} at f64");
            }
        }
        assert!(settled > 0, "no undecided margin was settled");
    }

    /// **The reading turns at the band's zero, to the ulp**: a margin that
    /// reaches past its bound by exactly `zero` holds however far inside
    /// it reaches, and one ulp further is undecided.
    #[test]
    fn a_claim_on_a_bound_turns_at_the_bands_zero() {
        use crate::interval::Interval;
        let z = band().zero();
        for hi in [z, 1.0] {
            let read = |lo: f64| {
                decide_bound(
                    StatsAsked::Claim,
                    Margin::of(Interval::from_bounds(lo, hi)),
                    band(),
                )
                .ok()
            };
            assert_eq!(read(-z), Some(Kept::Holds), "to {hi}");
            assert_eq!(read((-z).next_down()), None, "to {hi}");
        }
    }

    /// **A margin that did not evaluate decides no claim**, and one with
    /// no lower end holds none.
    #[test]
    fn a_claim_on_a_poisoned_margin_is_undecided() {
        use crate::interval::Interval;
        let read = |e: Result<Kept, crate::Escalation<StatsAsked>>| {
            e.map_err(|e| e.source().margin.is_invalid())
        };
        assert_eq!(
            read(decide_bound(
                StatsAsked::Claim,
                Margin::of(f64::NAN),
                band()
            )),
            Err(true)
        );
        let undefined = Interval::from_bounds(-2.0, -1.0).sqrt();
        assert_eq!(
            read(decide_bound(
                StatsAsked::Claim,
                Margin::of(undefined),
                band()
            )),
            Err(true)
        );
        let entire = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
        assert_eq!(
            read(decide_bound(StatsAsked::Claim, Margin::of(entire), band())),
            Err(false)
        );
    }

    /// **A claim logs one decision**, under its site's name: its answer,
    /// `Zero` where it holds on whichever side of the bound and `Negative`
    /// where it fails, and an escalation where it is undecided. Red where the
    /// margin's own sign is logged.
    #[test]
    fn a_claim_logs_one_decision() {
        let eps = Tol::witness().eps();
        let log = |within: f64| {
            let bracket = Bracket::open();
            let _ = decide_bound_flagged(StatsAsked::Claim, within * eps, band(), "F16");
            let r = bracket.finish();
            let signs: Vec<_> = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            (signs, r.escalations.len())
        };
        assert_eq!(
            log(40.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Zero)], 0)
        );
        assert_eq!(
            log(3.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Zero)], 0)
        );
        assert_eq!(
            log(0.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Zero)], 0)
        );
        assert_eq!(log(-3.0), (vec![], 1));
        assert_eq!(
            log(-40.0),
            (vec![(StatsAsked::Claim.erased(), Sign::Negative)], 0)
        );
    }

    /// [`SampleOutcome::ALL`] lists every variant, proven by matching on
    /// each one: a variant added without a roster entry stops compiling
    /// here rather than leaving whatever derives from `ALL` silently
    /// short — which is exactly how `tools/k-lint`'s accepted-token list
    /// came to be missing the symbolic tier's token.
    #[cfg(feature = "probe")]
    #[test]
    fn all_lists_every_variant_and_every_token_is_distinct() {
        for o in SampleOutcome::ALL {
            // Exhaustive by construction: a new variant reds here.
            let seen = match o {
                SampleOutcome::Definite(Sign::Negative)
                | SampleOutcome::Definite(Sign::Zero)
                | SampleOutcome::Definite(Sign::Positive)
                | SampleOutcome::Within
                | SampleOutcome::NotShown
                | SampleOutcome::Indeterminate
                | SampleOutcome::Invalid
                | SampleOutcome::Symbolic => true,
            };
            assert!(seen, "{o:?} is listed in ALL");
        }
        let mut tokens: Vec<&str> = SampleOutcome::ALL.iter().map(|o| o.token()).collect();
        let before = tokens.len();
        tokens.sort_unstable();
        tokens.dedup();
        assert_eq!(
            tokens.len(),
            before,
            "two outcomes share a token, so a CSV reader cannot tell them apart: {tokens:?}"
        );
    }

    /// The decision door at the recording scalar delegates to `f64`
    /// exactly — `Probe` IS an `f64` with a recorder attached, and a
    /// door that answered differently under `--features probe` would be
    /// precisely the divergence the delegation exists to prevent. The
    /// door records nothing: it is a value operation, not a predicate.
    #[cfg(feature = "probe")]
    #[test]
    fn select_le_zero_delegates_to_f64_and_records_nothing() {
        let bracket = Bracket::open();
        for d in [-1.0f64, -0.0, 0.0, 1.0, f64::NAN] {
            let got = Real::select_le_zero(Probe(d), Probe(7.0), Probe(9.0));
            let want = <f64 as Real>::select_le_zero(d, 7.0, 9.0);
            assert_eq!(got.0.to_bits(), want.to_bits(), "at d = {d}");
        }
        assert!(
            bracket.finish().verdicts.is_empty(),
            "the door is not a predicate"
        );
    }

    #[test]
    fn verdict_log_records_definite_signs_in_decision_order() {
        let b = band();
        let bracket = Bracket::open();
        assert_eq!(
            decide(StatsAsked::VlogA, Margin::of(1.0f64), b),
            Ok(Sign::Positive)
        );
        assert_eq!(
            decide(StatsAsked::VlogB, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        assert_eq!(
            decide(StatsAsked::VlogC, Margin::of(0.0f64), b),
            Ok(Sign::Zero)
        );
        let log = bracket.finish();
        assert_eq!(
            log.verdicts,
            vec![
                Verdict {
                    predicate: StatsAsked::VlogA.erased(),
                    sign: Sign::Positive,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: StatsAsked::VlogB.erased(),
                    sign: Sign::Negative,
                    role: Role::Choice,
                },
                Verdict {
                    predicate: StatsAsked::VlogC.erased(),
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
            decide(StatsAsked::VlogD, Margin::of(2.0f64), b),
            Ok(Sign::Positive)
        );
        assert_eq!(open_frames(), 0);
        let bracket = Bracket::open();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let escalated = decide(StatsAsked::VlogE, Margin::of(mid), b).unwrap_err();
        assert_eq!(
            decide(StatsAsked::VlogF, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        let log = bracket.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, StatsAsked::VlogF.erased());
        assert_eq!(
            log.escalations,
            vec![Escalation {
                source: escalated.erased()
            }]
        );
        assert_eq!(log.escalations[0].predicate(), StatsAsked::VlogE.erased());
        assert_eq!(
            log.escalations[0].source.predicate,
            StatsAsked::VlogE.erased()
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
            decide(StatsAsked::ScopeBefore, Margin::of(1.0f64), b),
            Ok(Sign::Positive)
        );
        let inside = unlogged("F41", || {
            assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
            (
                decide(StatsAsked::ScopeVerdict, Margin::of(-1.0f64), b),
                decide(StatsAsked::ScopeEscalation, Margin::of(mid), b).is_err(),
                check_unlogged(StatsAsked::ScopeCheck, -1.0f64, b, "F41"),
            )
        });
        assert_eq!(
            inside,
            (Ok(Sign::Negative), true, Ok(Sign::Negative)),
            "the scope hands its readings back unchanged"
        );
        assert_eq!(
            decide(StatsAsked::ScopeAfter, Margin::of(-1.0f64), b),
            Ok(Sign::Negative)
        );
        let log = bracket.finish();
        let names: Vec<_> = log.verdicts.iter().map(|v| v.predicate).collect();
        assert_eq!(
            names,
            [
                StatsAsked::ScopeBefore.erased(),
                StatsAsked::ScopeAfter.erased()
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
                decide(StatsAsked::RouteBefore, Margin::of(1.0f64), b),
                Ok(Sign::Positive)
            );
            let inside = unlogged_but_escalations(
                "F54",
                || {
                    assert_eq!(open_frames(), 2, "the scope runs under a frame of its own");
                    (
                        decide(StatsAsked::RouteVerdict, Margin::of(-1.0f64), b),
                        decide(StatsAsked::RouteEscalation, Margin::of(mid), b).is_err(),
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
                [StatsAsked::RouteBefore.erased()],
                "refused {refused}"
            );
            let escalated: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
            let want: &[Predicate] = if refused {
                &[StatsAsked::RouteEscalation.erased()]
            } else {
                &[]
            };
            assert_eq!(escalated, want, "refused {refused}");
            assert_eq!(open_frames(), 0);
        }
    }

    crate::decisions! {
        /// What the candidate rows decide, inside a candidate and about it.
        enum CandidateRow { Before, First, Second, Third, After, Sample }
    }

    /// **A clear candidate leaves no verdict and no mark, and any other
    /// stays whole and in order** ([`read_candidate`]): one that stands
    /// keeps all three of its readings, and one answered clear over an
    /// escalation keeps that and what stands beside it. Red with the clear
    /// one kept, with a standing one dropped or cut short, and with an
    /// escalation dropped.
    #[test]
    fn a_clear_candidate_leaves_no_record_and_any_other_stays_whole() {
        const SITE: QuerySite = QuerySite::new("candidate_query", "the test's query");
        const SEARCH: SearchSite = SearchSite::new("candidate_search", "the test's search");
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for (read, margin, kept) in [
            (CandidateRead::Clear, 1.0, false),
            (CandidateRead::Stands, 1.0, true),
            (CandidateRead::Unread, 1.0, true),
            (CandidateRead::Clear, mid, true),
        ] {
            let bracket = Bracket::open();
            decide(CandidateRow::Before, Margin::of(1.0f64), b).unwrap();
            mark_search(SEARCH);
            let out = read_candidate(SEARCH, [4, 7], || {
                decide(CandidateRow::First, Margin::of(-1.0f64), b).unwrap();
                mark_candidates(SITE, [3]);
                let undecided = decide(CandidateRow::Second, Margin::of(margin), b).is_err();
                decide(CandidateRow::Third, Margin::of(1.0f64), b).unwrap();
                (read, (open_frames(), undecided))
            });
            decide(CandidateRow::After, Margin::of(1.0f64), b).unwrap();
            let log = bracket.finish();
            assert_eq!(out, (1, margin == mid), "read in the caller's own frame");
            let want: &[crate::Predicate] = match (kept, margin == mid) {
                (false, _) => &[CandidateRow::Before.erased(), CandidateRow::After.erased()],
                (true, false) => &[
                    CandidateRow::Before.erased(),
                    CandidateRow::First.erased(),
                    CandidateRow::Second.erased(),
                    CandidateRow::Third.erased(),
                    CandidateRow::After.erased(),
                ],
                (true, true) => &[
                    CandidateRow::Before.erased(),
                    CandidateRow::First.erased(),
                    CandidateRow::Third.erased(),
                    CandidateRow::After.erased(),
                ],
            };
            assert_eq!(names(&log), want, "{read:?} at {margin}");
            assert_eq!(log.escalations.len(), usize::from(margin == mid));
            // The search's opening stays; the candidate's own marks, its
            // name first, stand where it does.
            let marks: Vec<_> = log.marks.iter().map(|m| (m.before, m.item)).collect();
            let end = log.verdicts.len() - 1;
            let name = match read {
                CandidateRead::Clear => CandidateRead::Undecided,
                read => read,
            };
            let name = MarkItem::Named(name, [4, 7]);
            let standing = [
                (1, MarkItem::Searched),
                (1, name),
                (2, MarkItem::Candidate(3)),
                (2, MarkItem::End),
                (end, MarkItem::Closed),
            ];
            assert_eq!(marks, standing[..if kept { 5 } else { 1 }], "{read:?}");
        }
    }

    /// **A refusal that every member of the box shares leaves nothing, and a
    /// caller goes past it as each member does** ([`AttemptEnd::Decided`]). A
    /// length asked whether it is past the band is refused where it is decided
    /// none, and, over a box wider than it reads, with no margin at all; the
    /// caller takes a refusal for no. With the second called what it is, no box
    /// that is open to nothing differs from a member. Called `Decided` it does,
    /// which is what the claim costs where it is false.
    #[test]
    fn a_refusal_that_every_member_shares_leaves_nothing_open() {
        use crate::test_support::RawEnds as _;
        use crate::test_support::StandIn;
        use crate::test_support::members::{Draw, Off, draws, off};
        #[derive(Clone, Copy, Debug, PartialEq)]
        enum Refused {
            InBand(Indeterminate),
            None,
            TooWide,
        }
        fn past<T: Decide>(p: T, by: &Off, wide: bool, lost: AttemptEnd) -> Option<bool> {
            let (length, b) = (off(p, *by), band());
            let read = || match decide(StandIn::Reading, Margin::of(length), b) {
                Ok(_) if wide => Err(Refused::TooWide),
                Ok(Sign::Positive) => Ok(Answered::<bool, ()>::bare(true)),
                Ok(Sign::Negative) => Ok(Answered::<bool, ()>::bare(false)),
                Ok(Sign::Zero) => Err(Refused::None),
                Err(why) => Err(Refused::InBand(why.erased())),
            };
            let got = ask(StandIn::Another, read, |why| match *why {
                Refused::InBand(why) => AttemptEnd::Undecided(why),
                Refused::None => AttemptEnd::Decided,
                Refused::TooWide => lost,
            });
            match got {
                Ok(got) => Some(got.answer),
                Err(Refused::InBand(_)) => None,
                Err(Refused::None | Refused::TooWide) => Some(false),
            }
        }
        let tol = Tol::witness();
        let run = |lost| {
            draws(
                ("a shared refusal", 0x1127_0009, 4_000),
                tol,
                |draw: &mut Draw| draw.half(tol),
                |draw: &mut Draw| draw.beside(0.0, 0.3, tol),
                |p, by| past(p, by, by.2 != 0.0 && p.hi() > 2.0 * tol.eps(), lost),
                |p, by| past::<f64>(p, by, false, lost),
            )
        };
        run(AttemptEnd::Unsettled).holds_beside("a shared refusal", 500);
        let false_claim = run(AttemptEnd::Decided);
        assert!(false_claim.wrong > 100, "{false_claim:?}");
    }

    /// A refusal called [`AttemptEnd::Decided`] over a reading that the attempt
    /// left open stands as unread, whichever way it is open.
    #[test]
    fn a_shared_refusal_over_a_reading_left_open_is_no_shared_one() {
        use crate::test_support::StandIn;
        const SEARCH: SearchSite = SearchSite::new("inner_search", "the test's inner search");
        let mid = f64::midpoint(band().zero(), band().escalate());
        for way in 0..5 {
            let bracket = Bracket::open();
            let got = ask(
                StandIn::Another,
                || {
                    match way {
                        1 => drop(decide(StandIn::Reading, Margin::of(mid), band())),
                        2 => read_candidate(SEARCH, [0, 1], || (CandidateRead::Unread, ())),
                        3 => unanswered(),
                        4 => note_unsettled(),
                        _ => {}
                    }
                    Err::<Answered<bool, ()>, ()>(())
                },
                |()| AttemptEnd::Decided,
            );
            assert_eq!(got, Err(()));
            let left = bracket.finish().left_open();
            let want = (way == 1, way > 1);
            assert_eq!((left.escalated.is_some(), left.unanswered), want, "{way}");
        }
    }

    /// **A record is open in each of the three ways, alone and together**
    /// ([`Recorded::left_open`]), and a candidate read clear over any one of
    /// them is kept, with no answer ([`read_candidate`]). Red with any way
    /// left out of the reading.
    #[test]
    fn a_record_says_each_way_that_it_is_open() {
        const OUTER: SearchSite = SearchSite::new("outer_search", "the test's outer search");
        const INNER: SearchSite = SearchSite::new("inner_search", "the test's inner search");
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for ways in 0..8u8 {
            let [margin, candidate, question] = [1, 2, 4].map(|way| ways & way != 0);
            let run = || {
                decide(CandidateRow::First, Margin::of(1.0f64), b).unwrap();
                if margin {
                    decide(CandidateRow::Second, Margin::of(mid), b).unwrap_err();
                }
                if candidate {
                    read_candidate(INNER, [0, 1], || (CandidateRead::Unread, ()));
                }
                if question {
                    unanswered();
                }
            };
            let bracket = Bracket::open();
            run();
            let log = bracket.finish();
            let open = log.left_open();
            assert_eq!(open.any(), ways != 0, "{ways}");
            assert_eq!(open.escalated, log.escalations.first().map(|e| e.source));
            assert_eq!(open.unread, candidate.then_some(INNER.0), "{ways}");
            assert_eq!(
                (open.undecided, open.unanswered),
                (None, question),
                "{ways}"
            );

            let bracket = Bracket::open();
            read_candidate(OUTER, [2, 3], || (CandidateRead::Clear, run()));
            let log = bracket.finish();
            let named = log.marks.first().and_then(Mark::candidate);
            let want = match (margin, candidate || question) {
                (true, _) => Some(CandidateRead::Undecided),
                (false, true) => Some(CandidateRead::Unread),
                (false, false) => None,
            };
            assert_eq!(named.map(|(read, _)| read), want, "{ways}");
            assert_eq!(log.left_open().any(), ways != 0, "{ways}");
        }
    }

    /// **A second reading of a kept value leaves open what the first did**
    /// ([`undecided_in`]): an escalation, a candidate left unread, one left on
    /// an escalation since read past, and a question, alone and together.
    #[test]
    fn a_kept_values_second_reading_leaves_open_what_its_first_did() {
        const SEARCH: SearchSite = SearchSite::new("kept_search", "the test's kept search");
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for ways in 0..16u8 {
            let [margin, unread, read_past, question] = [1, 2, 4, 8].map(|way| ways & way != 0);
            let first = Bracket::open();
            let ((), left) = undecided_in(|| {
                decide(CandidateRow::First, Margin::of(1.0f64), b).unwrap();
                if margin {
                    decide(CandidateRow::Second, Margin::of(mid), b).unwrap_err();
                }
                if unread {
                    read_candidate(SEARCH, [0, 1], || (CandidateRead::Unread, ()));
                }
                if read_past {
                    let ((), run) = detached(|| {
                        read_candidate(SEARCH, [0, 2], || {
                            decide(CandidateRow::Second, Margin::of(mid), b).unwrap_err();
                            (CandidateRead::Clear, ())
                        });
                    });
                    splice_superseded(run);
                }
                if question {
                    unanswered();
                }
            });
            let first = first.finish();
            assert_eq!(first.left_open().undecided.is_some(), read_past, "{ways}");
            assert_eq!(left.is_some(), ways != 0, "{ways}");
            let second = Bracket::open();
            if let Some(left) = &left {
                left.stand();
            }
            let second = second.finish();
            assert_eq!(second.left_open(), first.left_open(), "{ways}");
            assert_eq!(second.verdicts.len(), usize::from(question), "{ways}");
        }
    }

    /// A clear candidate's margins are samples like any other: each
    /// reaches the sink under its own name.
    #[cfg(feature = "probe")]
    #[test]
    fn a_clear_candidate_keeps_every_sample() {
        let b = band();
        start_recording();
        let bracket = Bracket::open();
        const SEARCH: SearchSite = SearchSite::new("candidate_search", "the test's search");
        read_candidate(SEARCH, [0, 1], || {
            let _ = decide(CandidateRow::Sample, Margin::of(Probe(1.0)), b);
            (CandidateRead::Clear, ())
        });
        assert!(bracket.finish().verdicts.is_empty(), "its verdict is gone");
        let got: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.predicate, s.margin))
            .collect();
        assert_eq!(got, [(CandidateRow::Sample.erased(), 1.0)]);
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

    /// A value as a holder first takes it: derived, with its record.
    fn first(derive: impl Fn() -> u32) -> (u32, Replayable) {
        match replay_or_derive(None::<((), _)>, derive) {
            Got::Derived(value, record) => (value, record),
            Got::Held(()) => unreachable!("nothing is held"),
        }
    }

    fn replayed(held: &Replayable, derive: impl Fn() -> u32) -> (Got<u32>, Recorded) {
        let bracket = Bracket::open();
        let got = replay_or_derive(Some((7, held)), derive);
        (got, bracket.finish())
    }

    /// **A replay leaves what deriving would**: every verdict, escalation
    /// and mark in its place, stamped as this scope would stamp it. Red
    /// where a channel is not replayed.
    #[test]
    fn a_held_value_replays_every_channel() {
        let bracket = Bracket::open();
        let (_, record) = first(derivation);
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

        let (_, outside) = first(derivation);
        assert!(!derived(&outside), "the premise");
        let (_, checked) = checking(|| first(derivation));
        assert!(derived(&checked));
        assert!(!checking(|| derived(&checked)));

        let mut inside = Replayable::default();
        in_an_attempt(&mut || {
            inside = first(derivation).1;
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
        let (_, sampled) = first(sampling);
        assert!(matches!(replayed(&sampled, sampling).0, Got::Derived(..)));
        assert_eq!(take_samples().len(), 2);
        let (_, silent) = first(derivation);
        assert!(matches!(replayed(&silent, derivation).0, Got::Held(7)));
    }

    /// **The derivation run for the check says so, and no other does.** Red
    /// where the check does not set the mark, and where one that panics
    /// leaves it set.
    #[test]
    fn the_check_of_a_held_value_is_told_apart() {
        let seen = RefCell::new(Vec::new());
        let derive = || {
            seen.borrow_mut().push(held_check::running());
            7
        };
        let (_, record) = run_replayable(derive);
        assert!(matches!(replayed(&record, derive).0, Got::Held(7)));
        derive();
        assert_eq!(*seen.borrow(), [false, true, false]);

        let refused =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| replayed(&record, || 8)));
        assert!(refused.is_err(), "the premise");
        assert!(!held_check::running());
    }

    /// **The door's check refuses a held value deriving does not give.**
    #[test]
    #[should_panic(expected = "a held value differs from the one derived again")]
    fn a_held_value_that_differs_is_refused() {
        let (_, record) = first(derivation);
        let _ = replayed(&record, || derivation() + 1);
    }

    /// **And one whose record deriving does not leave.**
    #[test]
    #[should_panic(expected = "a held value's record is not what deriving it again records")]
    fn a_held_record_that_differs_is_refused() {
        let (_, record) = first(derivation);
        let _ = replayed(&record, || 7);
    }

    /// **A held value replayed inside a candidate goes or stays with it**: a
    /// replay lands on the candidate's own frame, so a clear candidate takes
    /// its verdicts and marks away, and an escalation it brings keeps the
    /// candidate whole, name first. Red where a replay is put past the
    /// candidate's record.
    #[test]
    fn a_replay_inside_a_clear_candidate_goes_with_it() {
        const SEARCH: SearchSite = SearchSite::new("candidate_search", "the test's search");
        let decided = || {
            let _ = decide(ReplayRow::Read, Margin::of(1.0), band());
            mark_candidates(QuerySite::new("replay_row", "a row's own query"), [3]);
            7
        };
        let read = |held: &Replayable, derive: fn() -> u32| {
            let bracket = Bracket::open();
            read_candidate(SEARCH, [0, 1], || {
                let got = replay_or_derive(Some((7, held)), derive);
                assert!(matches!(got, Got::Held(7)));
                (CandidateRead::Clear, ())
            });
            bracket.finish()
        };
        let (_, record) = first(decided);
        assert_eq!(read(&record, decided), Recorded::default());
        let (_, record) = first(derivation);
        let kept = read(&record, derivation);
        assert_eq!((kept.verdicts.len(), kept.escalations.len()), (2, 1));
        let items: Vec<_> = kept.marks.iter().map(|m| m.item).collect();
        assert_eq!(
            items.first(),
            Some(&MarkItem::Named(CandidateRead::Undecided, [0, 1]))
        );
        assert_eq!(items.last(), Some(&MarkItem::Closed));
        assert_eq!(items.len(), 5, "its name, the replay's three and its close");
    }

    /// **Runs held open stand where they are dropped**, and leave what they left
    /// in the order they were read, as where they are said to stand. Passed, they
    /// leave no escalation. Red where a holder dropped unsettled loses its runs.
    #[test]
    fn runs_held_open_stand_where_nothing_is_said_of_them() {
        let mid = 0.5 * (band().zero() + band().escalate());
        let read = |x: f64| decide(ReplayRow::Read, Margin::of(x), band());
        let left = |settle: fn(OpenRuns)| {
            let bracket = Bracket::open();
            let mut open = OpenRuns::default();
            let _ = open.hold_on(|| read(mid), |r| r.as_ref().err().map(|e| *e.source()));
            let _ = open.hold_on(|| read(1.0), |r| r.as_ref().err().map(|e| *e.source()));
            let mut later = OpenRuns::default();
            let _ = later.hold(|| (read(-1.0), read(mid)));
            open.append(later);
            settle(open);
            bracket.finish()
        };
        let signs = |r: &Recorded| r.verdicts.iter().map(|v| v.sign).collect::<Vec<_>>();
        let dropped = left(drop);
        // The one decided on no open margin went on the record at once.
        assert_eq!(signs(&dropped), [Sign::Positive, Sign::Negative]);
        assert_eq!(dropped.escalations.len(), 2);
        assert_eq!(left(|open| assert!(open.stands().is_some())), dropped);
        let passed = left(|open| open.passed("a row says so"));
        assert_eq!(signs(&passed), signs(&dropped));
        assert_eq!(passed.escalations.len(), 0);
        // An early way out of the function that holds them is a drop too.
        let early = left(|open| {
            let refused = || -> Result<(), ()> {
                let _open = open;
                Err(())
            };
            assert!(refused().is_err());
        });
        assert_eq!(early, dropped);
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
            let _ = decide(StatsAsked::ScopeSampleA, Margin::of(Probe(1.0)), b);
            let _ = check_unlogged(StatsAsked::ScopeSampleB, Probe(mid), b, "F41");
        });
        let got: Vec<_> = take_samples()
            .iter()
            .map(|s| (s.predicate, s.margin))
            .collect();
        assert_eq!(
            got,
            [
                (StatsAsked::ScopeSampleA.erased(), 1.0),
                (StatsAsked::ScopeSampleB.erased(), mid)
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
        decide(StatsAsked::VlogG, Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        assert_eq!(open_frames(), 2);
        decide(StatsAsked::VlogH, Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide(StatsAsked::VlogI, Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        assert_eq!(names(&inner_log), [StatsAsked::VlogH.erased()]);
        assert_eq!(
            names(&outer_log),
            [StatsAsked::VlogG.erased(), StatsAsked::VlogI.erased()]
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
            decide(StatsAsked::VlogJ, Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 2);
        }
        assert_eq!(open_frames(), 1);
        decide(StatsAsked::VlogK, Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, StatsAsked::VlogK.erased());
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
            decide(StatsAsked::VlogL, Margin::of(1.0f64), b).unwrap();
            assert_eq!(open_frames(), 1);
            panic!("unwinding through the bracket");
        });
        assert!(unwound.is_err());
        assert_eq!(open_frames(), 0);
        let after = Bracket::open();
        decide(StatsAsked::VlogM, Margin::of(1.0f64), b).unwrap();
        let log = after.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, StatsAsked::VlogM.erased());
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
        decide(StatsAsked::VlogBase, Margin::of(1.0f64), b).unwrap();
        let outer = Bracket::open();
        decide(StatsAsked::VlogP, Margin::of(1.0f64), b).unwrap();
        let inner = Bracket::open();
        decide(StatsAsked::VlogQ, Margin::of(1.0f64), b).unwrap();
        let got_outer = outer.finish();
        assert_eq!(
            names(&got_outer),
            [StatsAsked::VlogP.erased()],
            "the outer returns its own frame only"
        );
        assert_eq!(open_frames(), 1);
        decide(StatsAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        let got_inner = inner.finish();
        assert_eq!(got_inner, Recorded::default(), "the inner stole a frame");
        assert_eq!(open_frames(), 1);
        assert_eq!(
            names(&base.finish()),
            [
                StatsAsked::VlogBase.erased(),
                StatsAsked::VlogAfter.erased()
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
        decide(StatsAsked::VlogR, Margin::of(1.0f64), b).unwrap();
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
        decide(StatsAsked::VlogStaleOwn, Margin::of(1.0f64), b).unwrap();
        let ra = a.finish();
        assert!(ra.verdicts.is_empty(), "the outer recorded nothing itself");
        let c = Bracket::open();
        let d = Bracket::open();
        decide(StatsAsked::VlogDOwn, Margin::of(1.0f64), b).unwrap();
        assert_eq!(stale.finish(), Recorded::default());
        assert_eq!(open_frames(), 2, "the stale close moved the stack");
        assert_eq!(names(&d.finish()), [StatsAsked::VlogDOwn.erased()]);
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
        decide(StatsAsked::VlogOuterEsc, Margin::of(mid), b).unwrap_err();
        let inner = Bracket::open();
        decide(StatsAsked::VlogInnerEsc, Margin::of(mid), b).unwrap_err();
        decide(StatsAsked::VlogInnerOk, Margin::of(1.0f64), b).unwrap();
        let inner_log = inner.finish();
        decide(StatsAsked::VlogOuterOk, Margin::of(-1.0f64), b).unwrap();
        let outer_log = outer.finish();
        let esc = |r: &Recorded| {
            r.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>()
        };
        assert_eq!(esc(&inner_log), [StatsAsked::VlogInnerEsc.erased()]);
        assert_eq!(names(&inner_log), [StatsAsked::VlogInnerOk.erased()]);
        assert_eq!(esc(&outer_log), [StatsAsked::VlogOuterEsc.erased()]);
        assert_eq!(names(&outer_log), [StatsAsked::VlogOuterOk.erased()]);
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
        decide(StatsAsked::VlogHere, Margin::of(1.0f64), b).unwrap();
        std::thread::scope(|s| {
            s.spawn(|| {
                decide(StatsAsked::VlogElsewhere, Margin::of(1.0f64), b).unwrap();
            });
        });
        assert_eq!(names(&outer.finish()), [StatsAsked::VlogHere.erased()]);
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
        decide(StatsAsked::VlogN, Margin::of(1.0f64), b).unwrap();
        let second = Bracket::open();
        decide(StatsAsked::VlogO, Margin::of(1.0f64), b).unwrap();
        assert_eq!(second.finish().verdicts.len(), 1);
        let log = first.finish();
        assert_eq!(log.verdicts.len(), 1);
        assert_eq!(log.verdicts[0].predicate, StatsAsked::VlogN.erased());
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
        decide(StatsAsked::VlogBefore, Margin::of(1.0f64), b).unwrap();
        let recording = std::thread::scope(|s| {
            s.spawn(|| detached(|| decide(StatsAsked::VlogOnAWorker, Margin::of(1.0f64), b)).1)
                .join()
                .unwrap()
        });
        assert_eq!(
            names(recording.recorded()),
            [StatsAsked::VlogOnAWorker.erased()],
            "the detached frame did not capture the worker's decision"
        );
        splice(recording);
        decide(StatsAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        assert_eq!(
            names(&outer.finish()),
            [
                StatsAsked::VlogBefore.erased(),
                StatsAsked::VlogOnAWorker.erased(),
                StatsAsked::VlogAfter.erased()
            ],
            "the spliced recording did not land in the caller's decision order"
        );
    }

    /// The order is the SPLICER's, not the schedule's: recordings
    /// appended in the order the calls are made, whatever order they
    /// were taken in. This is what makes an arena-order fold over
    /// slots produce a serial walk's log.
    #[test]
    fn splice_appends_in_the_order_the_calls_are_made() {
        let b = band();
        let second = detached(|| decide(StatsAsked::VlogSlot1, Margin::of(1.0f64), b)).1;
        let first = detached(|| decide(StatsAsked::VlogSlot0, Margin::of(1.0f64), b)).1;
        let outer = Bracket::open();
        splice(first);
        splice(second);
        assert_eq!(
            names(&outer.finish()),
            [
                StatsAsked::VlogSlot0.erased(),
                StatsAsked::VlogSlot1.erased()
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
        decide(StatsAsked::VlogMine, Margin::of(1.0f64), b).unwrap();
        let (_, recording) = detached(|| decide(StatsAsked::VlogTheirs, Margin::of(1.0f64), b));
        let log = outer.finish();
        assert_eq!(names(&log), [StatsAsked::VlogMine.erased()]);
        assert_eq!(
            names(recording.recorded()),
            [StatsAsked::VlogTheirs.erased()]
        );
    }

    /// Both channels travel: an indeterminate outcome taken inside a
    /// detached run splices back as an escalation, not as a dropped
    /// decision.
    #[test]
    fn a_detached_escalation_splices_as_an_escalation() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        let (_, recording) = detached(|| decide(StatsAsked::VlogEsc, Margin::of(mid), b));
        let outer = Bracket::open();
        splice(recording);
        let log = outer.finish();
        assert!(log.verdicts.is_empty(), "an escalation recorded a verdict");
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            [StatsAsked::VlogEsc.erased()]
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
            let _ = decide(StatsAsked::VlogSuperseded, Margin::of(mid), b);
            decide(StatsAsked::VlogDecided, Margin::of(1.0f64), b).unwrap();
        });
        let outer = Bracket::open();
        let _ = decide(StatsAsked::VlogLive, Margin::of(mid), b);
        splice_superseded(recording);
        decide(StatsAsked::VlogAfter, Margin::of(1.0f64), b).unwrap();
        let log = outer.finish();
        assert_eq!(
            names(&log),
            [
                StatsAsked::VlogDecided.erased(),
                StatsAsked::VlogAfter.erased()
            ]
        );
        assert_eq!(
            log.escalations
                .iter()
                .map(Escalation::predicate)
                .collect::<Vec<_>>(),
            [StatsAsked::VlogLive.erased()],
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
    /// `Band::least()` or `Band::enclosure_sign()`; at the run's linear
    /// band its margin has a scale.
    #[cfg(feature = "probe")]
    #[test]
    fn a_sample_decided_at_a_band_of_no_tolerance_reads_sign_only() {
        start_recording();
        let _ = Probe(0.5).sign_within(Band::least());
        let _ = Probe(0.5).sign_within(Band::enclosure_sign());
        let _ = Probe(0.5).sign_within(band());
        let got: Vec<bool> = take_samples()
            .iter()
            .map(MarginSample::reads_sign_only)
            .collect();
        assert_eq!(
            got,
            [true, true, false],
            "the least band, the enclosure's and the linear one, in order"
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

    /// A verdict and the point margin it was decided on.
    fn read(sign: Sign, m: f64) -> Decided {
        Decided {
            sign,
            margin: MarginDiag::value(m),
            predicate: StatsAsked::LaneGate.erased(),
        }
    }

    /// **Two decided bounds that straddle the band are one escalation on
    /// the frame, carrying their enclosure**: a lower bound within the
    /// zero band below an upper past the escalation band, a lower past it
    /// on the negative side below an upper within it, and the two past it
    /// on opposite sides. Every reading sits at the band's own multiples,
    /// so each ε row places them alike.
    #[test]
    fn a_straddle_logs_the_enclosure_of_its_two_bounds() {
        let band = band();
        let (zero, past) = (0.5 * band.zero(), 3.0 * band.escalate());
        for (lower, upper) in [
            (read(Sign::Zero, zero), read(Sign::Positive, past)),
            (read(Sign::Zero, -zero), read(Sign::Positive, past)),
            (read(Sign::Negative, -past), read(Sign::Zero, zero)),
            (
                read(Sign::Negative, -past),
                read(Sign::Positive, 2.0 * past),
            ),
        ] {
            let bracket = Bracket::open();
            let got = straddle(StatsAsked::LaneStraddle, lower, upper, band).erased();
            let recorded = bracket.finish();
            let label = format!("{lower:?}, {upper:?}");
            let (crate::ErrorTextReading::Value(lo), crate::ErrorTextReading::Value(hi)) = (
                lower.margin.diagnostic_f64_for_error_text(),
                upper.margin.diagnostic_f64_for_error_text(),
            ) else {
                unreachable!("point readings")
            };
            assert_eq!(
                got.margin,
                MarginDiag::enclosure(lo, hi),
                "{label}: the enclosure"
            );
            assert_eq!(got.predicate, StatsAsked::LaneStraddle.erased());
            assert!(!got.terminal_sliver, "{label}: curable");
            assert!(recorded.verdicts.is_empty(), "the door classifies nothing");
            assert_eq!(
                recorded.escalations,
                vec![Escalation { source: got }],
                "{label}: on the frame, once"
            );
        }
    }

    /// Two enclosures hull to the lower of their lower ends and the higher
    /// of their upper ends.
    #[test]
    fn a_straddle_of_two_enclosures_spans_both() {
        let band = band();
        let (z, p) = (band.zero(), band.escalate());
        let got = straddle(
            StatsAsked::LaneStraddle,
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::enclosure(-0.5 * z, 0.25 * z),
                predicate: StatsAsked::LaneGate.erased(),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::enclosure(2.0 * p, 3.0 * p),
                predicate: StatsAsked::LaneGate.erased(),
            },
            band,
        )
        .erased();
        assert_eq!(got.margin, MarginDiag::enclosure(-0.5 * z, 3.0 * p));
    }

    /// **What the straddle door refuses, loudly**: two bounds that agree
    /// (both past the band on one side, or both within the zero band), a
    /// lower bound decided above its upper one, a verdict its margin does
    /// not support (a `Positive` within the band, a `Zero` past it), and a
    /// poisoned bound.
    #[test]
    fn the_straddle_door_refuses_what_is_no_straddle() {
        let band = band();
        let (zero, past) = (0.5 * band.zero(), 3.0 * band.escalate());
        let cases = [
            (read(Sign::Positive, past), read(Sign::Positive, 2.0 * past)),
            (read(Sign::Zero, -zero), read(Sign::Zero, zero)),
            (read(Sign::Positive, past), read(Sign::Zero, zero)),
            (read(Sign::Zero, zero), read(Sign::Positive, zero)),
            (read(Sign::Zero, past), read(Sign::Positive, 2.0 * past)),
            (
                Decided {
                    sign: Sign::Zero,
                    margin: MarginDiag::INVALID,
                    predicate: StatsAsked::LaneGate.erased(),
                },
                read(Sign::Positive, past),
            ),
        ];
        for (lower, upper) in cases {
            let got =
                std::panic::catch_unwind(|| straddle(StatsAsked::LaneStraddle, lower, upper, band));
            let Err(cause) = got else {
                panic!("{lower:?}, {upper:?}: logged as a straddle");
            };
            let said = cause.downcast::<String>().map(|s| *s).unwrap_or_default();
            assert!(said.contains("a straddle is two decided bounds"), "{said}");
        }
    }

    /// **A gate's rejection of a verdict already reached** records one
    /// escalation and no verdict, and carries the decided margin tagged
    /// with the decided sign — the shape [`decide_positive`] mints for
    /// the same verdict.
    #[test]
    fn a_gate_rejection_logs_once_with_the_decided_margin() {
        let band = band();
        let gated = {
            let bracket = Bracket::open();
            let got = decide_positive(StatsAsked::LaneGate, Margin::of(0.25 * band.zero()), band)
                .unwrap_err();
            (got.erased(), bracket.finish())
        };
        let bracket = Bracket::open();
        let got = gate_rejection(
            StatsAsked::LaneGate,
            read(Sign::Zero, 0.25 * band.zero()),
            band,
            SizedPass::Positive,
        )
        .erased();
        let recorded = bracket.finish();
        assert_eq!(got, gated.0, "the gate door's own rejection");
        assert_eq!(got.margin.rejected_sign(), Some(Sign::Zero));
        assert!(
            recorded.verdicts.is_empty(),
            "the verdict was recorded where it was reached"
        );
        assert_eq!(recorded.escalations, vec![Escalation { source: got }]);
        assert_eq!(gated.1.escalations, recorded.escalations);
    }

    /// **What the gate-rejection door refuses, loudly**: a verdict the
    /// pass set admits, and a verdict its margin does not support — a
    /// `Zero` past the band, a `Positive` within it, a `Negative` on a
    /// positive margin, and a poisoned margin.
    #[test]
    fn the_gate_rejection_door_refuses_what_is_no_rejection() {
        let band = band();
        let past = 3.0 * band.escalate();
        let cases = [
            (read(Sign::Positive, past), SizedPass::NonNegative),
            (read(Sign::Zero, past), SizedPass::Positive),
            (read(Sign::Positive, 0.5 * band.zero()), SizedPass::Negative),
            (read(Sign::Negative, past), SizedPass::Positive),
            (
                Decided {
                    sign: Sign::Zero,
                    margin: MarginDiag::INVALID,
                    predicate: StatsAsked::LaneGate.erased(),
                },
                SizedPass::Positive,
            ),
        ];
        for (decided, passes) in cases {
            let got = std::panic::catch_unwind(|| {
                gate_rejection(StatsAsked::LaneGate, decided, band, passes)
            });
            let Err(cause) = got else {
                panic!("{decided:?} under {passes:?}: logged as a rejection");
            };
            let said = cause.downcast::<String>().map(|s| *s).unwrap_or_default();
            assert!(said.contains("a rejection is of a verdict"), "{said}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod ending_rows {
    use super::*;
    use crate::Interval;
    use crate::test_support::StandIn;

    /// What one attempt that caught `caught` and ended undecided on `own`
    /// leaves: whether the question's escalation is final.
    fn last(caught: Option<f64>, wide: bool, own: Interval) -> Vec<bool> {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let bracket = Bracket::open();
        let _ = read_in_turn(StandIn::Reading, [()], |()| {
            if let Some(x) = caught {
                let m = if wide {
                    Interval::from_bounds(-x, x)
                } else {
                    Interval::from_f64(f64::NAN)
                };
                let _ = decide(StandIn::Reading, Margin::of(m), band);
            }
            Ok::<_, core::convert::Infallible>(
                decide(StandIn::Reading, Margin::of(own), band).map_err(|e| Ended {
                    ending: e.erased().into(),
                    report: (),
                }),
            )
        });
        bracket
            .finish()
            .escalations
            .iter()
            .map(|e| e.source.terminal_sliver)
            .collect()
    }

    /// **A reading caught beside a sliver reopens the question**, one a
    /// split may decide and one no split does (a poisoned one) alike.
    #[test]
    fn a_reading_caught_beside_a_sliver_reopens_it() {
        let sliver = Interval::from_bounds(2e-9, 5e-9);
        assert_eq!(last(None, false, sliver), [true]);
        assert_eq!(last(Some(1.0), true, sliver), [false]);
        assert_eq!(last(Some(1.0), false, sliver), [false]);
    }
}
