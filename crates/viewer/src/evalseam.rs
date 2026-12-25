//! The seams a landing is built across — where a document
//! becomes a result DAG, where the display budget prices that result
//! to choose the δ it is drawn at, where the DAG becomes the pick
//! index the viewport draws and picks against, where the landing's
//! product is gathered and checked ([`CheckService`]), where that checks
//! report gets the coincidence door's answer at rest
//! ([`DoorService`]), and where its clearance requirements get the
//! certifying scalar's ([`CertifyService`]) — and, beside the landing,
//! where an act a control offers is tried before it is pressed
//! ([`TrialService`]) and where a `range?` run steps ([`RangeService`]). **The one place in this crate that OWNS
//! a thread**: `app` spawns every worker because it decides which
//! implementation this build runs, and every join
//! handle, channel and hand-off between them is here. The options a
//! session's evaluation runs under are spelled here too ([`options`]),
//! for the seam's runs and for the ones a session takes beside the
//! picture.
//!
//! # Why a seam at all
//!
//! Evaluation is the only unbounded computation the interaction layer
//! provokes, and the layer above it must never assume how it runs. The
//! GUI plan carries that as a standing constraint for the web lane:
//! natively a background thread, on wasm a Worker or an inline slice,
//! with no source change above this boundary. So the vocabulary here
//! is submit / poll over a [`Generation`] — plus cancel, for the seams
//! whose work can be stopped — and
//! [`InlineEvaluator`] — which runs the whole evaluation inside
//! `poll` — satisfies it exactly as well as [`ThreadEvaluator`] does.
//! Rows in this crate's suite drive both, and the application drives
//! the threaded one; nothing else changes.
//!
//! A `poll` of the evaluation hands up the run as far as it has got
//! ([`EvalSeen`]), and at its end whole. The threaded one is seen on its
//! way; the inline one ends inside the `poll` that began it, so nothing
//! above may count on seeing a run before its end.
//!
//! # An edit during a run: the next begins at once
//!
//! A submit gives up the run in flight and begins the new document's
//! beside it. An operation cannot be stopped part-way and may take minutes,
//! so the run given up finishes those it is in, and the new one waits for
//! none of them but what it needs itself. **What an operation makes belongs
//! to what it read, and not to the run that began it**: both runs are over
//! the document's kept results ([`EvalRequest::kept`]), so what the first
//! finishes the second takes, and nothing starts twice
//! (`pncad::document::evaluate_kept`).
//!
//! Only the newest run is anyone's to wait for ([`EvalService::busy`]). One
//! given up is handed out once, at its end, where it made something: a
//! picture of what was asked a moment ago, under its own document. A
//! cancel with no submit leaves the last good evaluation on screen and the
//! session still owing an answer, which `DocSession::running` distinguishes
//! from "an answer is coming", so the chrome can say which. The
//! cancelation is the shipped `CancelToken` and nothing else.
//!
//! # Every other seam holds one job
//!
//! A submit while a request waits REPLACES it, so a slider drag that
//! outruns a worker produces at most one job per completed one. An INLINE
//! seam, the evaluator's included, is a single `Option`: `Option::replace`
//! is latest-wins, `busy` is the slot, and there is no worker to be ahead
//! of. A THREADED one is that same `Option`, lying where the worker takes
//! from it the moment it is free; that is a machine, written once (the
//! `Coalescing` handle in the native module below), where the whole
//! invariant, `busy` included, is stated. **The window's side puts a
//! request and never starts one**: a request it started would start at a
//! frame, and in a drag that frame's own move replaces it, at every frame
//! after the first that slips.
//!
//! # Staleness is decided here, by generation
//!
//! Results carry the generation of the request that produced them.
//! [`EvalService::poll`] can hand back a result for a document two
//! edits old; the session that owns the seam compares generations and
//! drops it. That rule is a pure function of two integers, which is
//! why it is testable without a thread in sight.
//!
//! # The index seam, and the two ways it is WEAKER than this one
//!
//! [`IndexService`] carries the second half of the same journey: a
//! landed evaluation plus a δ becomes a [`crate::pickindex::PickIndex`],
//! which is the tessellation the viewport draws AND the structure
//! every pick is answered from. It is the same vocabulary —
//! submit / poll over a [`Generation`] — and its two implementations
//! stand in the same relation, [`InlineIndexer`] for the browser and
//! the tests and [`ThreadIndexer`] for the application.
//!
//! **It has no `cancel`, and that is a promise this seam makes and
//! that one does not.** A cancelation here could only be the shipped
//! `CancelToken`, which is checked between nodes and a family's
//! members; the step an index build is made of — `mesh::tessellate`
//! and the triangle BVH — has neither to be checked between and takes
//! no token at all. So the
//! policy is **restart without cancel**: a submit while a build is in
//! flight lets that build run to completion. Its answer is the picture
//! of an earlier run, which may still be drawn and answers no pick
//! ([`crate::pickcache::PickCache::take_arrived`]). At worst the cost
//! is one wasted build, and on a document
//! whose index takes 13 s a δ change made during it costs about 27 s
//! before the picture is right. The trait therefore offers no cancel
//! door rather than one that would quietly do nothing.
//!
//! **It is a SECOND worker, not a second payload on the first one.**
//! One worker would put an uninterruptible multi-second index build in
//! front of the next evaluation, so an edit made during it would wait
//! for it — which is exactly the cancel-and-restart promise the
//! evaluation seam makes above. A seam cannot keep that promise behind
//! a queue it does not control, so the two runs are concurrent and the
//! superseded one is told by its key rather than stopped.
//!
//! **Its key is the picture** ([`PictureKey`]: generation, δ and the
//! bodies the author shows), because δ and the shows are inputs to the
//! index and not to the evaluation: an index answered for the
//! generation on screen at a δ nobody asked for any more, or drawing a
//! show turned off since, is as wrong as one answered for the wrong
//! document, and only the whole key separates them.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::sync::Arc;

use pncad::analysis::{
    CertifiedRange, ClearanceAnswer, ClearanceMemo, RangeBudget, RangeField, RangeRefusal,
    RangeSearch, RangeSeed, clearances_at_nominal, range,
};
use pncad::document::{
    CancelToken, ChecksConfig, ChecksError, ChecksReport, Doc, DoorFindings, DoorJob, EvalOptions,
    Evaluation, KeptResults, PartResolver, ProductError, ProfileProgram, RunOf, RunWatch, Stop,
    Subject, Underway, coincide, evaluate_kept, product_recorded, run_checks_at_rest_on,
};
use pncad::geom_core::Tol;
use pncad::select::PickMemo;
use pncad::topo::AtRestBody;

use crate::generation::{Generation, Landed, Moment};
use crate::pickindex::{LastDrawn, PickIndex, PickIndexError, PictureKey};
use crate::recourse::{Answered, Question};
use crate::scene::{DisplayTolerance, FittedDelta, SceneError, fit_delta, product_of_evaluation};

/// What the seam was asked to evaluate.
#[derive(Clone, Debug)]
pub struct EvalRequest {
    /// The document version this request is for.
    pub generation: Generation,
    /// The document itself, shared with the session that shows it: nothing
    /// edits it in place, and an edit makes another.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The ε the run decides at.
    pub tol: Tol,
    /// The document seam this run resolves `InstantiatePart` nodes
    /// through — the session's workspace over the opened file's own
    /// directory, or [`crate::docio::NoFile`] for a document with no
    /// backing file, whose refusal renders as its nodes' status badges. `None`
    /// refuses every instantiate node with the kernel's no-resolver
    /// semantics. Shared by `Arc` so the worker holds a handle, not a
    /// copy of the store.
    pub resolver: Option<Arc<dyn PartResolver>>,
    /// **The results of the document's earlier runs**, which this one is
    /// served from and adds to, with whether the document is a state to go
    /// back to. The caller holds it, since what it evaluates of the
    /// document beside the seam (a takeover reads the result's table before
    /// it writes its rebinds) is a run over the same results.
    pub kept: (KeptResults<f64>, RunOf),
}

/// **What a poll says of a run**: the one submitted last, or one that a
/// submit stopped.
#[derive(Clone, Debug)]
pub struct EvalSeen {
    /// The generation the request carried.
    pub generation: Generation,
    /// The request's own document, which the run is of.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The run.
    pub word: Word,
}

/// **A state of a run, or its last word.** The seam says which, since it
/// knows when the run has returned. The state cannot: one seen on the way
/// can say already that the run halts, while an operation that had started
/// goes on.
#[derive(Clone, Debug)]
pub enum Word {
    /// The run as far as it has got. More is to come.
    OnTheWay(Underway<f64>),
    /// The run as it ended or stopped. Nothing more comes of it.
    Last(Ran),
}

/// **A run the seam made**: every node with its result, or how far it has
/// got, or got before a cancel or the member budget stopped it
/// ([`Underway::halted`]). The result DAG is shared rather than cloned:
/// the panels, the scene and the memo all read the same value.
pub type Ran = Result<Arc<Evaluation<f64>>, Underway<f64>>;

impl EvalSeen {
    /// The last word of the run asked for as `generation`, of `doc`.
    pub fn last(generation: Generation, doc: Arc<Doc<ProfileProgram>>, ran: Ran) -> Self {
        Self {
            generation,
            doc,
            word: Word::Last(ran),
        }
    }

    /// Whether nothing more comes of the run.
    pub fn is_last(&self) -> bool {
        matches!(self.word, Word::Last(_))
    }

    /// The run as it ended or stopped, `None` of one that goes on.
    pub fn ended(self) -> Option<Ran> {
        match self.word {
            Word::Last(ran) => Some(ran),
            Word::OnTheWay(_) => None,
        }
    }
}

/// **Where a session's documents are evaluated.**
pub trait EvalService {
    /// Ask for `request`, in place of what was asked before it. A run in
    /// flight begins nothing more: it finishes the operations it is in, and
    /// places each body that they make, where `request` is of the same
    /// document.
    fn submit(&mut self, request: EvalRequest);

    /// Cancel whatever is in flight. A cancelation is not a failure:
    /// the run returns as far as it got, and the session shows the last
    /// landed result.
    fn cancel(&mut self);

    /// **The newest state of the run submitted last**, if the caller has
    /// not taken it. Never blocks. A run is seen each time that a node of
    /// it starts or settles, and only the newest state is kept for the
    /// next poll, so a caller that polls once a frame lands at most once
    /// a frame however many nodes settle in it. A run's last word
    /// ([`EvalSeen::is_last`]) is always handed out, and nothing of the run
    /// or of an earlier one comes after it.
    ///
    /// Before it, the last word of an earlier run may come where the newest
    /// has no state to hand out: what a run that a submit replaced finished,
    /// of its own document.
    fn poll(&mut self) -> Option<EvalSeen>;

    /// **The last word of an earlier run, beside a state of the newest one
    /// that was just taken**: taken together, the newest says which nodes it
    /// has and the earlier one fills in the others, in one landing's work.
    /// What nobody takes here comes by [`Self::poll`].
    fn beside(&mut self) -> Option<EvalSeen> {
        None
    }

    /// Whether the last word of the run submitted last is still to be
    /// taken.
    fn busy(&self) -> bool;
}

/// **The options every evaluation this crate asks for runs under**:
/// the kernel's defaults, resolving through `resolver`, on as many threads
/// as the machine has.
pub(crate) fn options(resolver: &Option<Arc<dyn PartResolver>>) -> EvalOptions {
    EvalOptions {
        resolver: resolver.clone(),
        parallel: true,
        ..EvalOptions::default()
    }
}

/// Runs `request` over its document's kept results, `watch` being where it
/// is looked at while it goes on: the seam's one call into the evaluator.
/// What the results are good for is the evaluator's to say
/// ([`evaluate_kept`]), and one of another document serves nothing.
pub(crate) fn run_once(
    request: &EvalRequest,
    cancel: &CancelToken,
    watch: &RunWatch<'_, f64>,
) -> Ran {
    let (kept, of) = &request.kept;
    evaluate_kept(
        &request.doc,
        (kept, *of),
        cancel,
        &options(&request.resolver),
        watch,
        request.tol,
    )
    .map(Arc::new)
}

/// The seam with no thread behind it: `submit` records the request and
/// `poll` runs it.
///
/// This is the wasm shape and the test shape, and it is a complete
/// implementation rather than a stub — which is the point of the
/// boundary. What it cannot do is keep the frame responsive during a
/// long evaluation; what it proves is that nothing above the seam
/// depends on being able to. A run ends inside the `poll` that began it,
/// so this one is only ever seen at its last word.
#[derive(Debug, Default)]
pub struct InlineEvaluator {
    pending: Option<EvalRequest>,
    cancel: CancelToken,
}

impl InlineEvaluator {
    /// A seam that has evaluated nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl EvalService for InlineEvaluator {
    fn submit(&mut self, request: EvalRequest) {
        // The whole machine is the `Option` (module docs, the
        // coalescing section): nothing has started, so the newer
        // request replaces the older one. The token is fresh because
        // the run this cancel would have stopped is the one being
        // replaced.
        self.cancel = CancelToken::new();
        self.pending = Some(request);
    }

    fn cancel(&mut self) {
        self.cancel.cancel();
    }

    fn poll(&mut self) -> Option<EvalSeen> {
        let request = self.pending.take()?;
        let ran = run_once(&request, &self.cancel, &RunWatch::new());
        Some(EvalSeen::last(request.generation, request.doc, ran))
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

// --- the index seam -------------------------------------------------

/// What the index seam was asked to build.
///
/// Everything [`crate::pickindex::PickIndex::build`] reads, as owned values,
/// so the worker holds its own copy of the document and a handle on the
/// evaluation while the interaction layer keeps editing.
#[derive(Clone, Debug)]
pub struct IndexRequest {
    /// The picture to build — the generation of the evaluation this
    /// index describes and the chordal tolerance its copies are
    /// tessellated at, as one value ([`PictureKey`]). The δ half is
    /// the half the evaluation knows nothing about.
    pub key: PictureKey,
    /// The document whose world placements are walked, shared: nothing edits
    /// a landed copy.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The run those placements' payloads are read from. Shared rather than
    /// copied: the panels, the scene and this build read one value.
    pub evaluation: Arc<Evaluation<f64>>,
    /// The ε the tessellation decides at.
    pub tol: Tol,
    /// What is drawn of a node that `evaluation` has no result for yet;
    /// nothing, of a whole run.
    pub last: LastDrawn,
    /// Where such a node may be drawn as the newest index built drew it,
    /// that index not of `last` yet: the first run whose picture may be. A
    /// drag asks for the picture of its next step before the one of this is
    /// drawn.
    pub since: Option<Generation>,
}

/// **What an index worker keeps from one picture to the next.**
#[derive(Debug, Default)]
struct IndexState {
    memo: PickMemo,
    /// What the last index built draws, and the run it is of.
    built: Option<(Generation, LastDrawn)>,
}

/// A finished index build, carrying **the whole key it was built for**.
///
/// The refusal arm carries no index to read a generation off, and the
/// success arm's δ is one a caller would have to reach through the
/// index to see. A result that cannot state its own key can only be
/// matched against the request by trusting the order it arrived in,
/// which is the assumption a coalescing seam exists to break.
#[derive(Debug)]
pub struct IndexDone {
    /// The picture the request asked for.
    pub key: PictureKey,
    /// What the seam's memo did for this answer.
    pub memo: MemoReport,
    /// The index, or the refusal that stopped it — a failed or
    /// poisoned placement is an ordinary editing state and its refusal is
    /// the answer, not an absence.
    pub index: Result<PickIndex, PickIndexError>,
}

/// What the seam's memo did for one answer, and what it holds after
/// it: the counts of the picture just closed. Carried on
/// [`IndexDone`] so a consumer of either implementation reads the
/// reuse the same way; the threaded seam's memo is otherwise
/// unreachable from the thread that asked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemoReport {
    /// (node, body) picks held after the build.
    pub nodes: usize,
    /// (node, body) picks answered without a build.
    pub node_hits: usize,
    /// (node, body) picks built (through the patch memo).
    pub node_misses: usize,
    /// Face patches held after the build.
    pub faces: usize,
    /// Faces answered from the memo.
    pub face_hits: usize,
    /// Faces run through their lane.
    pub face_misses: usize,
    /// The patch memo's heap footprint, approximately.
    pub bytes: usize,
    /// Per-patch pick tables held after the build.
    pub tables: usize,
    /// Patches whose whole pick table was served from the memo.
    pub table_hits: usize,
    /// Patches whose pick table was built.
    pub table_misses: usize,
}

impl MemoReport {
    /// The memo's counts, read after a picture closed.
    pub fn of(memo: &PickMemo) -> Self {
        let patches = memo.patches();
        Self {
            nodes: memo.len(),
            node_hits: memo.node_hits(),
            node_misses: memo.node_misses(),
            faces: patches.len(),
            face_hits: patches.hits(),
            face_misses: patches.misses(),
            bytes: patches.bytes(),
            tables: memo.table_len(),
            table_hits: memo.table_hits(),
            table_misses: memo.table_misses(),
        }
    }
}

/// The index seam's vocabulary — [`EvalService`]'s shape, minus the
/// door it cannot honestly offer.
///
/// **There is no `cancel`.** The module docs carry the argument: the
/// step behind this seam is uninterruptible, so a cancel could only
/// set a token nothing reads. The policy is restart without cancel,
/// and a submit while a build is in flight is how it is spelled.
pub trait IndexService {
    /// Ask for `request`. A build already in flight runs to completion
    /// and its answer, which carries its own key, may still be handed up;
    /// a request only WAITING is replaced, and no answer for it will come.
    fn submit(&mut self, request: IndexRequest);

    /// Take a finished build, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<IndexDone>;

    /// Whether a build is in flight or waiting.
    fn busy(&self) -> bool;

    /// Whether an index of `run` may still come: one is being built,
    /// waits, or is built and not taken yet. **The seam's to say**, since
    /// it alone knows which requests one answer answers.
    fn builds(&self, run: Generation) -> bool;
}

/// **What takes an index before the build it is on the way to is done**
/// ([`PickIndex::build_in_steps`]).
pub trait IndexSteps {
    /// Take `index`, of what there is of the picture so far.
    fn hand_out(&self, index: PickIndex);

    /// Whether the picture being built is not wanted any more.
    fn given_up(&self) -> bool;
}

/// Run one index build over the seam's memo, stamping the answer with
/// the request's own key.
///
/// The seam's one call into [`crate::pickindex::PickIndex::build_with`],
/// shared by both implementations, so the generation the index is
/// built under and the generation the answer is filed under are read
/// from one place and cannot disagree — and so both implementations
/// reuse across pictures by the same rule.
///
/// **The memo is the seam's.** An index is still discarded whole and
/// rebuilt whole above this seam (`crate::pickindex`'s staleness
/// rule); what survives between builds is HERE, where the previous
/// picture already lived: the previous generation's `NodePick`s by
/// (node, body) under the evaluation's content keys, and the per-face
/// patch memo under them (`PickMemo`'s docs). A build answers a reused
/// placement's pick without touching it and a recomputed placement's unchanged
/// faces without meshing them; the answer is byte-identical to a build
/// with no memo, and the rows in `tests/index_memo.rs` are the proof.
///
/// `steps` is handed each index on the way to the one asked for, and says
/// whether that one is wanted still; `None` where nobody can take one
/// before the build is done.
fn build_index(
    request: &IndexRequest,
    state: &mut IndexState,
    steps: Option<&dyn IndexSteps>,
) -> IndexDone {
    let IndexState { memo, built } = state;
    let last = match (request.since, &*built) {
        (Some(since), Some((run, built))) if since <= *run => request.last.under(built),
        _ => request.last.clone(),
    };
    let index = PickIndex::build_in_steps(
        (&request.doc, &request.evaluation),
        request.key.clone(),
        request.tol,
        memo,
        &last,
        steps,
    );
    if let Ok(index) = &index {
        *built = Some((index.generation(), LastDrawn::by(index)));
    }
    IndexDone {
        key: request.key.clone(),
        memo: MemoReport::of(memo),
        index,
    }
}

/// The index seam with no thread behind it: `submit` records the
/// request and `poll` builds it.
///
/// The wasm shape and the test shape, and a complete implementation
/// rather than a stub — the same standing [`InlineEvaluator`] has, for
/// the same reason. What it cannot do is keep the frame responsive
/// while a document is indexed; what it proves is that nothing above
/// the seam depends on being able to.
#[derive(Debug, Default)]
pub struct InlineIndexer {
    pending: Option<IndexRequest>,
    /// What the previous picture left behind ([`build_index`]).
    state: IndexState,
}

impl InlineIndexer {
    /// A seam that has built nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// The memo the next build primes from — what the previous
    /// picture left behind, and the counts of the build that left it.
    pub fn memo(&self) -> &PickMemo {
        &self.state.memo
    }
}

impl IndexService for InlineIndexer {
    fn submit(&mut self, request: IndexRequest) {
        self.pending = Some(request);
    }

    fn poll(&mut self) -> Option<IndexDone> {
        let request = self.pending.take()?;
        Some(build_index(&request, &mut self.state, None))
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }

    fn builds(&self, run: Generation) -> bool {
        (self.pending.as_ref()).is_some_and(|request| request.key.generation() == run)
    }
}

// --- the display budget's fit -----------------------------------------

/// **What a fit is of**: a landing, and the δ someone wants to see it at.
///
/// It is said once, in the request, and the answer carries it back, so
/// that whoever matches an answer to a question compares all of it. A run
/// lands part by part, and the price of one part is no answer for the next;
/// and a user who typed a δ while a fit ran has asked for that number
/// verbatim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitKey {
    /// The landing that is priced.
    pub landing: Landed,
    /// The δ that was asked for: what the ladder prices, and may coarsen.
    pub requested: DisplayTolerance,
}

/// What the display budget was asked to price.
#[derive(Clone, Debug)]
pub struct FitRequest {
    /// What it is of.
    pub of: FitKey,
    /// What to probe.
    pub subject: FitSubject,
    /// The ε the probe tessellations run at.
    pub tol: Tol,
}

/// The body a fit probes, in the two shapes a landing leaves it.
///
/// Read off the landing by the SUBMITTER, where that landing is
/// (`crate::app::ViewerApp::sync_scene`), so this seam names no
/// session.
#[derive(Clone, Debug)]
pub enum FitSubject {
    /// The landing's own body, shared rather than copied: the check
    /// seam's gather produced it, once ([`ProductRead::body`]).
    Landed(Arc<AtRestBody<f64>>),
    /// A pair whose product nobody holds, which a landing's is while its
    /// check runs. There is no body to share,
    /// so the fit gathers one — **here, on the worker**: a gather is
    /// unbounded per-document work, and the frame is no place for it.
    Ungathered {
        /// The document, shared: this is the landing's own copy, which
        /// nothing edits.
        doc: Arc<Doc<ProfileProgram>>,
        /// The run it gathers, shared.
        evaluation: Arc<Evaluation<f64>>,
    },
    /// A run as far as it has got, which has no product yet: the bodies its
    /// picture draws are priced together.
    PartWay {
        /// The document, shared.
        doc: Arc<Doc<ProfileProgram>>,
        /// What the run has got to, shared.
        evaluation: Arc<Evaluation<f64>>,
        /// The bodies the author's toggles show.
        shown: crate::world::Shown,
        /// What is drawn of a node that the run has no result for yet.
        last: LastDrawn,
    },
}

/// A finished fit.
///
/// Not `Clone`, and neither is [`IndexDone`]: an answer carries what a
/// request does not — here a [`SceneError`] on the refusing arm, there
/// a built index — and one answer has exactly one reader.
#[derive(Debug)]
pub struct FitDone {
    /// What it is of, the request's own.
    pub of: FitKey,
    /// The budget's answer, or why it had none.
    pub fit: Result<FittedDelta, SceneError>,
}

/// The fit seam's vocabulary — [`IndexService`]'s shape, and for the
/// same reason it has that shape rather than [`EvalService`]'s: the
/// step behind it is a ladder of `pncad::mesh::tessellate` calls, none
/// of which reads a token, so the policy is restart without cancel.
pub trait FitService {
    /// Ask for `request`. A fit already in flight runs to completion
    /// and its answer is dropped; a request only WAITING is replaced.
    fn submit(&mut self, request: FitRequest);

    /// Take a finished fit, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<FitDone>;

    /// Whether a fit is in flight or waiting.
    fn busy(&self) -> bool;
}

/// Run one fit, stamping the answer with the request's own key.
///
/// The seam's one call into [`crate::scene::fit_delta`], shared by
/// both implementations for [`build_index`]'s reason: the key the
/// answer is filed under is read from the request that produced it,
/// in one place, so the two cannot disagree.
fn run_fit(request: &FitRequest) -> FitDone {
    let fit = match &request.subject {
        FitSubject::Landed(body) => fit_delta(body, request.of.requested, request.tol),
        FitSubject::Ungathered { doc, evaluation } => {
            product_of_evaluation(doc, evaluation, request.tol)
                .and_then(|body| fit_delta(&body, request.of.requested, request.tol))
        }
        FitSubject::PartWay {
            doc,
            evaluation,
            shown,
            last,
        } => {
            let bodies = crate::pickindex::bodies_to_draw(doc, evaluation, shown, last);
            crate::scene::fit_bodies(&bodies, request.of.requested, request.tol)
        }
    };
    FitDone {
        of: request.of,
        fit,
    }
}

/// The fit seam with no thread behind it: `submit` records the request
/// and `poll` runs it — [`InlineIndexer`]'s standing, for
/// [`InlineEvaluator`]'s reason.
#[derive(Debug, Default)]
pub struct InlineFitter {
    pending: Option<FitRequest>,
}

impl InlineFitter {
    /// A seam that has fitted nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl FitService for InlineFitter {
    fn submit(&mut self, request: FitRequest) {
        self.pending = Some(request);
    }

    fn poll(&mut self) -> Option<FitDone> {
        let request = self.pending.take()?;
        Some(run_fit(&request))
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

/// **What the check seam was asked**: a landing's product, gathered, and
/// the checks at rest over it.
///
/// **Keyed by generation alone**, as [`DoorRequest`] is: the answer is
/// about the landing.
#[derive(Clone, Debug)]
pub struct CheckRequest {
    /// The landing.
    pub generation: Generation,
    /// Its document, shared: nothing edits a landed copy.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// Its run, shared.
    pub evaluation: Arc<Evaluation<f64>>,
    /// The ε the checks decide at.
    pub tol: Tol,
    /// The coincidence door's answers from the landings before: the rows
    /// it answers are settled with the report, and the door is asked the
    /// rest.
    pub kept: coincide::KeptProofs,
}

/// A finished check job.
#[derive(Debug)]
pub struct CheckDone {
    /// The generation the request carried.
    pub generation: Generation,
    /// What was read; `None` where the job was stopped first.
    pub read: Option<ProductRead>,
}

/// **A landing's product and what the checks at rest found of it.**
///
/// One gather feeds every reader: the product's own verdict reads its
/// refusal, the checks borrow it, the at-rest badge reads their report,
/// and the body is kept for the display fit.
#[derive(Debug)]
pub struct ProductRead {
    /// **The product's body**, in the world's coordinates
    /// ([`crate::scene::product_in_world`]), or why the document has
    /// none.
    pub body: Result<Arc<AtRestBody<f64>>, ProductError>,
    /// The checks at rest over it, and the coincidence door's job where a
    /// row asks for one, or the registry's own refusal; `None` where the
    /// product gives the registry no subject.
    pub checks: Option<Result<(ChecksReport, Option<DoorJob>), ChecksError>>,
}

/// **The configuration a landing is checked under**: the default, always.
pub(crate) fn checks_config() -> ChecksConfig {
    ChecksConfig::default()
}

/// Gathers and checks `request`'s landing; `None` where `cancel` was
/// raised. The token is looked at before the gather, between it and the
/// checks, and after them: neither can be stopped part-way, and what
/// either decided of a body is kept with the body, so the next landing's
/// job does not decide it again.
fn run_check(request: &CheckRequest, cancel: &CancelToken) -> CheckDone {
    CheckDone {
        generation: request.generation,
        read: read_product(request, cancel),
    }
}

/// [`run_check`]'s answer.
fn read_product(request: &CheckRequest, cancel: &CancelToken) -> Option<ProductRead> {
    let (doc, evaluation, tol) = (&*request.doc, &*request.evaluation, request.tol);
    let go_on = || (!cancel.is_canceled()).then_some(());
    go_on()?;
    // It REPORTS: a document with findings still draws, and a product
    // whose copies interpenetrate renders a picture that looks almost
    // right, which the finding alone says it is not.
    let check = |subject: Subject<'_, f64>| {
        // standing-read: admitted — the registry's refusal is kept beside the report, and
        // drawn as its own words
        let (mut report, door) =
            run_checks_at_rest_on(doc, evaluation, subject, &checks_config(), tol)?;
        // What the door has said of a row that reads the same is said
        // again with the report, so an edit beside every row leaves none
        // pending.
        let door = door.and_then(|mut door| {
            let whole = door.settle_kept(doc, &Stop::default(), &request.kept, &mut report);
            (!whole).then_some(door)
        });
        Ok((report, door))
    };
    // standing-read: admitted — the landing keeps the typed refusal (`product_fault`), and
    // `frame::badge_site` sends a placement's refusal to its node's row, so no surface draws
    // its standing
    let read = match product_recorded(doc, evaluation, tol) {
        Ok(product) => {
            go_on()?;
            let checks = check(Subject::Product(&product));
            ProductRead {
                // Composed by the scene's door, never kept in the
                // gather's computing frame.
                body: crate::scene::product_in_world(product, tol).map(Arc::new),
                checks: Some(checks),
            }
        }
        Err(fault) => {
            // A refusal that reads as an absence is the one the registry
            // still runs over, on the subject that says so. Every other
            // refusal leaves the report absent, which is "not checked".
            let checks = fault
                .kind()
                .means_no_body()
                .then(|| check(Subject::EmptyProduct));
            ProductRead {
                body: Err(fault),
                checks,
            }
        }
    };
    go_on()?;
    Some(read)
}

/// **The check seam's vocabulary**: [`DoorService`]'s, without a cancel.
/// A landing is drawn at once and its checks follow it, so the job of a
/// landing goes on while the next document is evaluated, and it is the
/// next LANDING that stops it. While landings come faster than their
/// checks, as in a drag beside an overlap, none is finished, and the last
/// landing's is.
pub trait CheckService {
    /// Ask for `request`. Cancels a job in flight and replaces any
    /// waiting one.
    fn submit(&mut self, request: CheckRequest);

    /// Take a finished job, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<CheckDone>;

    /// Whether a job is in flight or waiting.
    fn busy(&self) -> bool;
}

/// The check seam with no thread behind it: `submit` records the request
/// and `poll` runs it — [`InlineEvaluator`]'s standing. A session polls it
/// in the pump that lands, so there a landing is never seen unchecked.
#[derive(Debug, Default)]
pub struct InlineChecker {
    pending: Option<CheckRequest>,
}

impl InlineChecker {
    /// A seam that has checked nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CheckService for InlineChecker {
    fn submit(&mut self, request: CheckRequest) {
        self.pending = Some(request);
    }

    fn poll(&mut self) -> Option<CheckDone> {
        let request = self.pending.take()?;
        Some(run_check(&request, &CancelToken::new()))
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

/// **What the door seam was asked to prove**: the coincidence door a
/// landing split off its checks report to run at rest
/// (`pncad::document::run_checks_at_rest_on`).
///
/// **Keyed by generation alone**, as [`FitRequest`] is: the door is a
/// question about the landing and has no input of its own.
#[derive(Clone, Debug)]
pub struct DoorRequest {
    /// The landing whose report pends on this door.
    pub generation: Generation,
    /// The landing's document, which the rows are named in: shared,
    /// since nothing edits a landed copy.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The door's rows.
    pub job: DoorJob,
    /// The door's answers from the landings before, which this one's are
    /// put beside: of an edit's rows, those it reads anew are proved, and
    /// no others.
    pub kept: coincide::KeptProofs,
}

/// A finished door job.
#[derive(Debug)]
pub struct DoorDone {
    /// The generation the request carried.
    pub generation: Generation,
    /// The findings to settle into that landing's report, or the
    /// cancelation that stopped the door before it decided every row.
    pub findings: Result<DoorFindings, coincide::Canceled>,
}

/// **The door seam's vocabulary** — [`EvalService`]'s shape, cancel
/// included, because the door's replay reads a token between nodes
/// and a family's members, and between the margins it discharges. The door costs seconds on a
/// filleted document, which is why it is a seam at all: a landing
/// draws at once, its checks report reads the door *pending*, and the
/// next edit cancels the job.
pub trait DoorService {
    /// Ask for `request`. Cancels a job in flight and replaces any
    /// waiting one.
    fn submit(&mut self, request: DoorRequest);

    /// Cancel whatever is in flight: the next edit's request makes the
    /// landing it answers stale.
    fn cancel(&mut self);

    /// Take a finished job, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<DoorDone>;

    /// Whether a job is in flight or waiting.
    fn busy(&self) -> bool;
}

/// The door seam with no thread behind it: `submit` records the
/// request and `poll` runs it — [`InlineEvaluator`]'s standing.
#[derive(Debug, Default)]
pub struct InlineProver {
    pending: Option<DoorRequest>,
}

impl InlineProver {
    /// A seam that has proved nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl DoorService for InlineProver {
    fn submit(&mut self, request: DoorRequest) {
        self.pending = Some(request);
    }

    fn cancel(&mut self) {
        self.pending = None;
    }

    fn poll(&mut self) -> Option<DoorDone> {
        let request = self.pending.take()?;
        Some(DoorDone {
            generation: request.generation,
            // The inline seam holds no token: its cancel drops the
            // pending request before it runs.
            findings: request.job.run(
                &request.doc,
                &pncad::document::Stop::default(),
                &request.kept,
            ),
        })
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

/// **What the certify seam was asked**: a landing whose `f64` run
/// holds a clearance requirement, answered at the certifying scalar
/// (`pncad::analysis::clearances_at_nominal`) — the third state every
/// clearance reads at `f64` is decided there.
///
/// **Keyed by generation alone**, as [`DoorRequest`] is: the answers
/// are a question about the landing.
#[derive(Clone, Debug)]
pub struct CertifyRequest {
    /// The landing whose clearance rows pend on this answer.
    pub generation: Generation,
    /// The landing's document, shared.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The parts as the landing's run read them
    /// ([`Evaluation::parts_as_read`]).
    pub resolver: Option<Arc<dyn PartResolver>>,
    /// The ε the run decides at.
    pub tol: Tol,
}

/// A finished certify job.
#[derive(Debug)]
pub struct CertifyDone {
    /// The generation the request carried.
    pub generation: Generation,
    /// One answer per clearance assertion, in document order, or how
    /// the run stopped before it answered: canceled, or out of its
    /// member budget.
    pub answers: Result<Vec<ClearanceAnswer>, pncad::document::Stopped>,
}

/// The certify job: what the landing's clearance assertions read, at the
/// certifying scalar. `memo` is the last job that finished, which this
/// one starts from: an edit to nothing the assertions read evaluates no
/// node again, and a canceled job leaves nothing to start from.
fn run_certify(
    memo: &mut ClearanceMemo,
    request: CertifyRequest,
    cancel: &CancelToken,
) -> CertifyDone {
    let CertifyRequest {
        generation,
        doc,
        resolver,
        tol,
    } = request;
    CertifyDone {
        generation,
        answers: clearances_at_nominal(
            &doc,
            memo,
            resolver,
            &pncad::document::Stop::canceled_by(cancel),
            tol,
        ),
    }
}

/// **The certify seam's vocabulary** — [`DoorService`]'s, cancel
/// included: the run reads a token between nodes, so the next edit
/// stops it. Its own seam, because a certified sweep costs what the
/// coincidence door costs and answers a different row.
///
/// Implementations own the memo ([`ClearanceMemo`]), as
/// [`EvalService`]'s do.
pub trait CertifyService {
    /// Ask for `request`. Cancels a job in flight and replaces any
    /// waiting one.
    fn submit(&mut self, request: CertifyRequest);

    /// Cancel whatever is in flight: the next edit's request makes the
    /// landing it answers stale.
    fn cancel(&mut self);

    /// Take a finished job, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<CertifyDone>;

    /// Drop the memo: the document states no clearance, so nothing is
    /// left to start from.
    fn forget(&mut self);

    /// Whether a job is in flight or waiting.
    fn busy(&self) -> bool;
}

/// The certify seam with no thread behind it: `submit` records the
/// request and `poll` runs it — [`InlineProver`]'s standing.
#[derive(Debug, Default)]
pub struct InlineCertifier {
    pending: Option<CertifyRequest>,
    memo: ClearanceMemo,
}

impl InlineCertifier {
    /// A seam that has certified nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl CertifyService for InlineCertifier {
    fn submit(&mut self, request: CertifyRequest) {
        self.pending = Some(request);
    }

    fn cancel(&mut self) {
        self.pending = None;
    }

    fn poll(&mut self) -> Option<CertifyDone> {
        let request = self.pending.take()?;
        Some(run_certify(&mut self.memo, request, &CancelToken::new()))
    }

    fn forget(&mut self) {
        self.memo = ClearanceMemo::new();
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

/// **What an act is tried on**: a landed document with everything an act
/// reads of it, shared by every job of one landing.
pub trait Trial: Send + Sync + core::fmt::Debug {
    /// `question`, answered on a scratch copy. An answer reached after
    /// `cancel` is of a run cut short, and is not one.
    fn answer(&self, question: Question, cancel: &CancelToken) -> Answered;
}

/// Acts to try, and the landing they are asked of.
#[derive(Debug)]
pub struct TrialRequest {
    /// The document and the run they are asked of.
    pub moment: Moment,
    /// Those, held.
    pub on: Arc<dyn Trial>,
    /// What is asked, answered in order.
    pub questions: Vec<Question>,
}

/// What a trial job answered.
#[derive(Debug)]
pub struct TrialDone {
    /// [`TrialRequest::moment`].
    pub moment: Moment,
    /// Each question's answer; short of the request where the job was
    /// cancelled.
    pub answers: Vec<Answered>,
}

/// The trial job, as both seams run it.
fn run_trial(request: TrialRequest, cancel: &CancelToken) -> TrialDone {
    let mut answers = Vec::new();
    for question in request.questions {
        let answered = request.on.answer(question, cancel);
        if cancel.is_canceled() {
            break;
        }
        answers.push(answered);
    }
    TrialDone {
        moment: request.moment,
        answers,
    }
}

/// **The trial seam**: acts a control offers, tried on a scratch copy of
/// the landed document at rest, so that no control asks on the thread that
/// draws it.
///
/// Its own contract is [`DoorService`]'s.
pub trait TrialService: Send {
    /// Run `request`, canceling whatever run is in flight.
    fn submit(&mut self, request: TrialRequest);

    /// Raise the current run's cancel token: its remaining answers are
    /// not wanted.
    fn cancel(&mut self);

    /// Take a finished run, if one is ready. Never blocks.
    fn poll(&mut self) -> Option<TrialDone>;

    /// Whether a run is outstanding.
    fn busy(&self) -> bool;
}

/// The synchronous trial seam: a job runs inside
/// [`TrialService::poll`].
#[derive(Debug, Default)]
pub struct InlineTrier {
    pending: Option<TrialRequest>,
}

impl InlineTrier {
    /// An idle seam.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TrialService for InlineTrier {
    fn submit(&mut self, request: TrialRequest) {
        self.pending = Some(request);
    }

    fn cancel(&mut self) {
        self.pending = None;
    }

    fn poll(&mut self) -> Option<TrialDone> {
        Some(run_trial(self.pending.take()?, &CancelToken::new()))
    }

    fn busy(&self) -> bool {
        self.pending.is_some()
    }
}

/// **Which `range?` run a report answers**: minted by the session per
/// run, so a report of a run the session has since replaced is told
/// from the one it is waiting on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RangeRun(pub u64);

/// **What the range seam was asked**: one field's certified range,
/// searched outward from its current value (`pncad::analysis`'s
/// [`RangeSearch`]).
#[derive(Clone, Debug)]
pub struct RangeRequest {
    /// The run this request is.
    pub run: RangeRun,
    /// The document the search is taken on, shared.
    pub doc: Arc<Doc<ProfileProgram>>,
    /// The field.
    pub field: RangeField,
    /// How far the search looks.
    pub seed: RangeSeed,
    /// The resolver the session's runs resolve through.
    pub resolver: Option<Arc<dyn PartResolver>>,
    /// The ε the search decides at.
    pub tol: Tol,
}

/// **Where a `range?` run stands**, with what it has proven.
///
/// Not the kernel's [`range::Step`], which says what ONE step did: this
/// is what the run is, which adds the two states before any step — the
/// witness being built, and a request that never started — and the one
/// stop that came before the witness was built. Each state carries
/// exactly the answer it has, so there is no answer beside a state that
/// could disagree with it.
#[derive(Clone, Debug)]
pub enum RangeState {
    /// The witness is being built: nothing has been replayed. The seam
    /// never reports this; the session holds it until the first report.
    Starting,
    /// Still stepping; a later report supersedes this one.
    Proving(CertifiedRange),
    /// Stopped by [`RangeService::stop`] or by a later submit, with
    /// what it had proven.
    Stopped(CertifiedRange),
    /// Stopped while its witness was being built: nothing was replayed,
    /// so nothing is proven, and there is no answer to say it of.
    StoppedUnstarted,
    /// The answer can no longer move ([`range::Step::Finished`]).
    Finished(CertifiedRange),
    /// The request was refused, or its witness does not build.
    Refused(RangeRefusal),
}

impl RangeState {
    /// The answer, where the run has one.
    pub fn answer(&self) -> Option<&CertifiedRange> {
        match self {
            Self::Proving(answer) | Self::Stopped(answer) | Self::Finished(answer) => Some(answer),
            Self::Starting | Self::StoppedUnstarted | Self::Refused(_) => None,
        }
    }

    /// Whether more reports follow.
    pub fn proving(&self) -> bool {
        match self {
            Self::Starting | Self::Proving(_) => true,
            Self::Stopped(_) | Self::StoppedUnstarted | Self::Finished(_) | Self::Refused(_) => {
                false
            }
        }
    }
}

/// **A range run's answer so far**, tagged with the run it answers.
#[derive(Clone, Debug)]
pub struct RangeReport {
    /// The run this answers.
    pub run: RangeRun,
    /// Where it stands.
    pub state: RangeState,
}

/// **The search's budget**: the depth a curved field needs, and no cap
/// on replays — the run's stop is the budget, not a count
/// ([`RangeBudget::for_seed`]).
fn range_budget(request: &RangeRequest) -> RangeBudget {
    RangeBudget::for_seed(request.seed, request.tol, usize::MAX)
}

/// The search for `request`, its witness built under `stop`, and the
/// report it starts at; or the run's last report, where it could not
/// start: stopped where `stop` was canceled, refused otherwise.
fn start_range(
    request: &RangeRequest,
    stop: &Stop,
) -> Result<(RangeSearch, RangeReport), Box<RangeReport>> {
    match RangeSearch::new(
        &request.doc,
        &request.field,
        request.seed,
        &range_budget(request),
        request.resolver.clone(),
        stop,
        request.tol,
    ) {
        Ok(search) => {
            let first = RangeReport {
                run: request.run,
                state: RangeState::Proving(search.answer()),
            };
            Ok((search, first))
        }
        Err(refusal) => Err(Box::new(RangeReport {
            run: request.run,
            state: if stop.cancel.is_canceled() {
                RangeState::StoppedUnstarted
            } else {
                RangeState::Refused(refusal)
            },
        })),
    }
}

/// One step of `search`, and the report it leaves.
fn step_range(run: RangeRun, search: &mut RangeSearch, stop: &Stop) -> RangeReport {
    let step = search.step(stop);
    let answer = search.answer();
    RangeReport {
        run,
        state: match step {
            range::Step::Advanced => RangeState::Proving(answer),
            range::Step::Finished => RangeState::Finished(answer),
            range::Step::Stopped(_) => RangeState::Stopped(answer),
        },
    }
}

/// **The range seam's vocabulary.** Unlike every seam above it, one
/// job answers MORE than once: the search is stepped, its answer can be
/// read after every step, and the panel shows each as "proven so far".
/// So [`RangeService::poll`] hands back the newest report, and a run's
/// last report is the one that is not [`RangeState::proving`].
///
/// **A poll answers only the run submitted last.** A submit stops the
/// run in flight, and nothing that run reports afterwards reaches a
/// poll; [`RangeService::stop`] ends the run and its last report keeps
/// what it proved.
pub trait RangeService {
    /// Ask for `request`. Stops a run in flight and replaces any
    /// waiting one.
    fn submit(&mut self, request: RangeRequest);

    /// Stop the run in flight. Its next report is its last, with what
    /// it had proven. Nothing in flight is nothing to stop.
    fn stop(&mut self);

    /// The newest report of the run submitted last, if there is one the
    /// caller has not taken. Never blocks.
    fn poll(&mut self) -> Option<RangeReport>;

    /// Whether a run is in flight or waiting.
    fn busy(&self) -> bool;
}

/// The range seam with no thread behind it: `poll` builds the witness,
/// then takes ONE step per call — the standing of [`InlineCertifier`],
/// sliced, so that a caller pumping a frame at a time sees the answer
/// grow and can stop it between steps. A submit drops the run in hand,
/// so no older run can report.
#[derive(Debug, Default)]
pub struct InlineRanger {
    pending: Option<RangeRequest>,
    running: Option<(RangeRun, RangeSearch)>,
    stop: CancelToken,
}

impl InlineRanger {
    /// A seam that has searched nothing.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RangeService for InlineRanger {
    fn submit(&mut self, request: RangeRequest) {
        self.stop = CancelToken::new();
        self.running = None;
        self.pending = Some(request);
    }

    fn stop(&mut self) {
        self.stop.cancel();
    }

    fn poll(&mut self) -> Option<RangeReport> {
        let stop = Stop::canceled_by(&self.stop);
        if let Some(request) = self.pending.take() {
            return Some(match start_range(&request, &stop) {
                Ok((search, first)) => {
                    self.running = Some((request.run, search));
                    first
                }
                Err(last) => *last,
            });
        }
        let (run, search) = self.running.as_mut()?;
        let report = step_range(*run, search, &stop);
        if !report.state.proving() {
            self.running = None;
        }
        Some(report)
    }

    fn busy(&self) -> bool {
        self.pending.is_some() || self.running.is_some()
    }
}

/// **The seam's traffic is `Send`, checked here rather than assumed.**
///
/// The threaded implementation would fail to compile without it, but
/// it is absent from the wasm build entirely — so on the target where
/// a Worker-backed sibling is the whole point, nothing would catch an
/// `Rc` growing into a mesh, a BVH or a name table. This costs one
/// monomorphisation and holds on every target.
const _: fn() = || {
    fn assert_send<T: Send>() {}
    assert_send::<EvalRequest>();
    assert_send::<EvalSeen>();
    assert_send::<IndexRequest>();
    assert_send::<IndexDone>();
    assert_send::<FitRequest>();
    assert_send::<FitDone>();
    assert_send::<CheckRequest>();
    assert_send::<CheckDone>();
    assert_send::<DoorRequest>();
    assert_send::<DoorDone>();
    assert_send::<CertifyRequest>();
    assert_send::<CertifyDone>();
    assert_send::<TrialRequest>();
    assert_send::<TrialDone>();
    assert_send::<RangeRequest>();
    assert_send::<RangeReport>();
    // The memo moves onto the worker thread with the loop that owns it.
    assert_send::<PickMemo>();
};

#[cfg(not(target_family = "wasm"))]
pub use threaded::{
    SpawnError, ThreadCertifier, ThreadChecker, ThreadEvaluator, ThreadFitter, ThreadIndexer,
    ThreadProver, ThreadRanger, ThreadTrier, Wake, Worker,
};

/// The thread that frees what is retired, and the way to it.
#[cfg(not(target_family = "wasm"))]
type Frees = (
    std::sync::mpsc::Sender<Box<dyn Send>>,
    Option<std::thread::JoinHandle<()>>,
);

/// **Lets go of what the window is done with on a thread of its own**: an
/// index or a run of a document of many bodies takes milliseconds to free,
/// and a drag replaces one of each at every landing.
///
/// In the browser, which has no threads, it is freed where it stands.
/// Dropping it waits for the thread, as [`ThreadEvaluator`] does for its.
#[derive(Debug, Default)]
pub struct Retired {
    /// The thread that frees, from the first that there is something for,
    /// and what it is told by.
    #[cfg(not(target_family = "wasm"))]
    frees: Option<Frees>,
}

#[cfg(not(target_family = "wasm"))]
impl Drop for Retired {
    fn drop(&mut self) {
        if let Some((frees, Some(thread))) = self.frees.take() {
            drop(frees);
            drop(thread.join());
        }
    }
}

impl Retired {
    /// Lets go of `done`.
    #[cfg(not(target_family = "wasm"))]
    pub fn let_go(&mut self, done: impl Send + 'static) {
        let (frees, _) = self.frees.get_or_insert_with(|| {
            let (frees, retired) = std::sync::mpsc::channel::<Box<dyn Send>>();
            // With no thread to be had, a send fails and frees here.
            let thread = std::thread::Builder::new()
                .name("viewer-frees".to_owned())
                .spawn(move || retired.into_iter().for_each(drop));
            (frees, thread.ok())
        });
        drop(frees.send(Box::new(done)));
    }

    /// Lets go of `done`.
    #[cfg(target_family = "wasm")]
    pub fn let_go(&mut self, done: impl Send + 'static) {
        drop(done);
    }
}

/// The native seam: one worker thread, a request channel, a result
/// channel.
///
/// Behind `cfg(not(target_family = "wasm"))` because `thread::spawn`
/// is what it is built on and the browser has no such thing — the
/// module is absent there and [`InlineEvaluator`] is what the wasm
/// build uses until a Worker-backed sibling lands beside this one.
#[cfg(not(target_family = "wasm"))]
mod threaded {
    use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
    use std::thread::JoinHandle;

    use pncad::document::CancelToken;

    use crate::generation::Generation;
    use crate::pickindex::{PickIndex, PictureKey};

    use super::{
        CertifyDone, CertifyRequest, CertifyService, CheckDone, CheckRequest, CheckService,
        ClearanceMemo, DoorDone, DoorRequest, DoorService, EvalRequest, EvalSeen, EvalService,
        FitDone, FitRequest, FitService, IndexDone, IndexRequest, IndexService, IndexSteps, Ran,
        RangeReport, RangeRequest, RangeService, TrialDone, TrialRequest, TrialService, Word,
        build_index, run_certify, run_check, run_fit, run_once, run_trial, start_range, step_range,
    };
    use pncad::document::{Doc, ProfileProgram, RunWatch};

    /// Which of this module's workers a refusal is about (D4 ¶3:
    /// a closed enum, because the set is this file's own and a reader
    /// asking which values occur should be able to see them).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Worker {
        /// The evaluation worker ([`ThreadEvaluator`]).
        Evaluation,
        /// The index worker ([`ThreadIndexer`]).
        Index,
        /// The display budget's fit worker ([`ThreadFitter`]).
        Fit,
        /// The gather-and-check worker ([`ThreadChecker`]).
        Check,
        /// The coincidence door's worker ([`ThreadProver`]).
        Door,
        /// The clearance certify worker ([`ThreadCertifier`]).
        Certify,
        /// The act trial worker ([`ThreadTrier`]).
        Trial,
        /// The certified range worker ([`ThreadRanger`]).
        Range,
    }

    impl Worker {
        /// **A worker thread crashed, so this process ends here** (Ev,
        /// in-chat, 2026-09-17: *"isn't a worker dying an infra thing
        /// that should show up as a panic?"*, then *"panic on crash is
        /// good"*).
        ///
        /// # Why a panic and not a typed fact
        ///
        /// A crash is not a state the application can be IN. Nothing
        /// respawns a worker, so a seam that loses one accepts every
        /// later submit and answers none, for the life of the window —
        /// and every consumer above the seam reads that as an idle
        /// seam, because the reset that stops the indicator lying
        /// clears the very fields a consumer would have to read to
        /// tell the two apart. Describing that state in the chrome
        /// means carrying a vocabulary for a condition no document and
        /// no gesture can cause; ending the process says the same
        /// thing once, at the moment it becomes true, and cannot be
        /// missed.
        ///
        /// **This does not touch D9.** The workspace's no-panic family
        /// is scoped to INPUT — *"the kernel never panics on any
        /// INPUT — every input-reachable failure is a typed error"*
        /// (the root `Cargo.toml`'s `[workspace.lints.clippy]`) — and a
        /// worker thread dying is reachable from no input at all: no
        /// document, no gesture and no parameter can stop one. It is
        /// the same class that clause hands to `unreachable!`, a bug
        /// the code can observe in a branch, and it takes a `panic!`
        /// rather than `unreachable!` because it IS reachable and
        /// saying otherwise would be false.
        ///
        /// # The message is the whole of what a user sees
        ///
        /// So it names the seam, says whose fault it is, and offers no
        /// recourse: the process is already going down, and advice a
        /// reader cannot act on before the window closes would be
        /// decoration on a crash.
        #[expect(
            clippy::panic,
            reason = "a crashed worker is not input-reachable: D9's family is scoped \
                      to input, and this is the bug-observed-in-a-branch class"
        )]
        fn crashed(self) -> ! {
            panic!(
                "the {} worker thread crashed. This is a bug in the viewer: no \
                 document and nothing a reader can do stops a worker, and nothing \
                 starts another one, so the seam is dead and every answer it owes \
                 is lost. Stopping here rather than going on with a picture that \
                 silently never changes again.",
                self
            );
        }
    }

    impl core::fmt::Display for Worker {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str(match self {
                Self::Evaluation => "evaluation",
                Self::Index => "index",
                Self::Fit => "display fit",
                Self::Check => "check",
                Self::Door => "coincidence door",
                Self::Certify => "clearance certify",
                Self::Trial => "act trial",
                Self::Range => "certified range",
            })
        }
    }

    /// Why a worker could not be started.
    ///
    /// The worker is NAMED, because this crate spawns one per seam and
    /// a startup refusal that did not say which would send its reader
    /// to the wrong third of this module.
    #[derive(Debug)]
    pub enum SpawnError {
        /// The OS refused the thread.
        Thread {
            /// Which worker.
            worker: Worker,
            /// What the OS said.
            error: std::io::Error,
        },
    }

    impl core::fmt::Display for SpawnError {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match self {
                Self::Thread { worker, error } => {
                    write!(
                        f,
                        "the {worker} worker could not be started: the OS refused \
                         the thread: {error}"
                    )
                }
            }
        }
    }

    impl core::error::Error for SpawnError {}

    /// What a worker carries, what it answers with, and **the one rule
    /// that differs between the seams**.
    ///
    /// Everything else about carrying a job is [`Coalescing`]'s and is
    /// written once there; this trait is where a seam says the part
    /// that is its own.
    trait Job: Send + 'static {
        /// What the worker sends back for one job.
        type Done: Send + 'static;

        /// Whether `self`, the newest job when the worker finished
        /// `done`, asks for something `done` does not already answer.
        ///
        /// `false` answers it with `done`. **This is the only place a
        /// seam's notion of "the same picture" is written**, so a seam
        /// that keys on a pair and a seam that keys on a generation
        /// differ here and nowhere else.
        fn supersedes(&self, done: &Self::Done) -> bool;

        /// Whether an answer that a newer job supersedes is handed up all
        /// the same, for a caller that has a use for it.
        const SUPERSEDED_IS_HANDED_UP: bool = false;
    }

    /// What a worker does each time an answer is there to be taken:
    /// nothing, or wake the window that will take it.
    pub type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;

    /// A wake that wakes nobody, for a seam whose caller looks every
    /// frame or on a timer of its own.
    fn nobody() -> Wake {
        std::sync::Arc::new(|| {})
    }

    /// **The coalescing machine, written once.** Every threaded seam in
    /// this module is one of these plus whatever else that seam owns.
    ///
    /// The invariant, in one place rather than once per seam, because
    /// a hand-maintained copy of it per seam is one more thing that can
    /// silently disagree:
    ///
    /// - **the worker takes the newest job the moment it is free**: a
    ///   submit puts its job where the worker takes from ([`Newest`]) and
    ///   nothing on the window's side ever starts one. A job started by
    ///   the window would start at a frame, and in a drag that frame's own
    ///   move supersedes it, at every frame;
    /// - **latest wins**: a submit REPLACES the job not yet taken, so at
    ///   most one job runs and at most one more is to be taken;
    /// - **the window knows two numbers**: the job it asked last and the
    ///   last one answered. `busy()` is whether they differ, and nothing
    ///   else computes it. An answer to any but the last asked is
    ///   superseded, and dies in [`Coalescing::poll`] or is handed up
    ///   where the seam says so;
    /// - **a worker ends in exactly one of two ways, and they are not
    ///   the same event**: [`Coalescing::close`] took its bell, which is
    ///   an orderly shutdown and forgets the work quietly, so that `busy`
    ///   stops claiming an answer that is not coming
    ///   ([`Coalescing::forget_worker`]); or the worker CRASHED under a
    ///   job, which is a bug in this process and ends it
    ///   ([`Worker::crashed`]). Both are noticed at the same two
    ///   places — a ring that fails and a `Disconnected` receive — and
    ///   telling them apart is a read of `bell`, which `close` is the
    ///   only thing that takes.
    ///
    /// What is NOT here is what each seam does differently: whether a
    /// newer job supersedes the answer in hand
    /// ([`Job::supersedes`]), whether there is a token to cancel with,
    /// and whether `Drop` may wait for the worker
    /// ([`Coalescing::close_and_join`] against [`Coalescing::close`]).
    #[derive(Debug)]
    struct Coalescing<J: Job> {
        /// Which seam this is. Carried so a crash names the worker it
        /// was, rather than being labelled by whichever consumer
        /// happened to be the one that noticed.
        worker: Worker,
        newest: Newest<J>,
        /// Rung once for each job put in `newest`.
        bell: Option<Sender<()>>,
        /// Each answer with the number of the job it answers.
        from_worker: Receiver<(u64, J::Done)>,
        /// The number of the job asked last.
        asked: u64,
        /// The number of the last job answered.
        answered: u64,
        handle: Option<JoinHandle<()>>,
    }

    /// **Where the newest job lies until the worker takes it**, with its
    /// number. The lock is held to put one there or to take it, and never
    /// across a job.
    #[derive(Debug)]
    struct Newest<J>(std::sync::Arc<std::sync::Mutex<Option<(u64, J)>>>);

    impl<J> Newest<J> {
        fn held(&self) -> std::sync::MutexGuard<'_, Option<(u64, J)>> {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        }
    }

    impl<J: Job> Coalescing<J> {
        /// Spawn the worker and return the handle on it.
        ///
        /// `answer` is the seam's own work, run on the worker thread
        /// over `state` — the previous run, completed or not, an evaluation
        /// worker primes its memo from, the [`PickMemo`] an index
        /// worker keeps between builds, `()` for a seam with nothing to
        /// carry. **That state lives on the worker thread for the
        /// thread's life, which is the seam's**, so nothing above the
        /// seam holds it in order to hand it back.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread. Loud
        /// rather than degraded on purpose: a seam whose worker never
        /// started accepts every submit and answers none, so the
        /// application would sit behind an indicator forever with no
        /// failure anywhere to read.
        fn spawn<S: Send + 'static>(
            worker: Worker,
            thread_name: &str,
            mut state: S,
            wake: Wake,
            mut answer: impl FnMut(&mut S, J) -> J::Done + Send + 'static,
        ) -> Result<Self, SpawnError> {
            let (bell, rung) = channel::<()>();
            let (results, from_worker) = channel::<(u64, J::Done)>();
            let newest = Newest(std::sync::Arc::new(std::sync::Mutex::new(None::<(u64, J)>)));
            let jobs = Newest(std::sync::Arc::clone(&newest.0));
            let handle = std::thread::Builder::new()
                .name(thread_name.to_owned())
                .spawn(move || {
                    // The worker loop, once for every seam: at each
                    // ring, the newest job, and then whichever is newest
                    // by then, until none is there; and stop when either
                    // end closes. A failed `send` means the handle is
                    // gone, so there is nobody left to answer.
                    while rung.recv().is_ok() {
                        let mut taken = jobs.held().take();
                        while let Some((mut number, job)) = taken {
                            let done = answer(&mut state, job);
                            taken = jobs.held().take();
                            if let Some((next, _)) =
                                taken.take_if(|(_, next)| !next.supersedes(&done))
                            {
                                number = next;
                            }
                            if results.send((number, done)).is_err() {
                                return;
                            }
                            wake();
                        }
                    }
                })
                .map_err(|error| SpawnError::Thread { worker, error })?;
            Ok(Self {
                worker,
                newest,
                bell: Some(bell),
                from_worker,
                asked: 0,
                answered: 0,
                handle: Some(handle),
            })
        }

        /// Puts `job` where the worker takes it the moment it is free, in
        /// place of the one there, which is answered: it was not taken, and
        /// never will be.
        ///
        /// **The two ways there is no worker are different events**, and
        /// this is one of the two places the difference is read. A bell
        /// still in hand that will not ring means the receiving end went
        /// down with the thread holding it, which is a crash; a bell that
        /// is gone means [`Coalescing::close`] took it, which is shutdown.
        fn submit(&mut self, job: J) -> Option<J> {
            let Some(bell) = self.bell.as_ref() else {
                self.forget_worker();
                return None;
            };
            self.asked += 1;
            let replaced = self.newest.held().replace((self.asked, job));
            if bell.send(()).is_err() {
                self.worker.crashed();
            }
            replaced.map(|(_, job)| job)
        }

        /// The worker ended in the ORDERLY way: [`Coalescing::close`]
        /// took the request channel and the thread's `recv` returned.
        /// Nothing more will ever be answered, so nothing may go on
        /// reporting busy.
        ///
        /// **Only shutdown reaches here now.** This used to answer
        /// both endings in the same three lines, which is what made a
        /// crashed seam read as a quiet one everywhere above it; the
        /// crash goes to [`Worker::crashed`] instead. `close` is
        /// called from `Drop` and from nowhere else, so on a running
        /// application there is no path to this function at all — the
        /// rows that reach it close the channel by hand.
        fn forget_worker(&mut self) {
            self.answered = self.asked;
        }

        /// Take a finished answer, if one is ready. Never blocks.
        ///
        /// An answer to any but the job asked last dies HERE rather than
        /// travelling up to be discarded by key, except where the seam
        /// hands it up ([`Job::SUPERSEDED_IS_HANDED_UP`]).
        fn poll(&mut self) -> Option<J::Done> {
            loop {
                match self.from_worker.try_recv() {
                    Ok((number, done)) => {
                        self.answered = number;
                        if number == self.asked || J::SUPERSEDED_IS_HANDED_UP {
                            return Some(done);
                        }
                    }
                    Err(TryRecvError::Empty) => return None,
                    // The worker is gone. Which way it went is the same
                    // read `submit` makes, for the same reason: a bell
                    // still in hand means the thread that held the other
                    // end died under a job.
                    Err(TryRecvError::Disconnected) => {
                        if self.bell.is_some() {
                            self.worker.crashed();
                        }
                        self.forget_worker();
                        return None;
                    }
                }
            }
        }

        /// Whether the job asked last is still to be answered.
        fn busy(&self) -> bool {
            self.answered < self.asked
        }

        /// Take the bell, so the worker's `recv` returns and the thread
        /// ends after whatever it is running, and drop the job that will
        /// now never be taken. **The worker is not waited for**: the
        /// handle is dropped with `self`, so the thread finishes and dies
        /// on its own.
        fn close(&mut self) {
            self.bell = None;
            self.newest.held().take();
        }

        /// [`Coalescing::close`], and then WAIT for the worker.
        ///
        /// Only a seam whose job can be stopped may do this, because
        /// nothing else bounds the join.
        fn close_and_join(&mut self) {
            self.close();
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    impl Job for IndexRequest {
        type Done = IndexDone;

        /// **Superseded is decided by KEY, not by position.** A newer
        /// request for the picture `done` already IS is what a δ moved
        /// away and back produces, and rebuilding it would cost a
        /// second full build of an answer in hand — the one wasted
        /// build this seam accepts, paid twice for nothing.
        ///
        /// The key is a [`crate::pickindex::PictureKey`] and the
        /// comparison is over the whole of it, so this impl and
        /// [`FitRequest`]'s below cannot be read as two spellings of
        /// one rule: they compare different values, and only one of
        /// them is a picture.
        fn supersedes(&self, done: &IndexDone) -> bool {
            self.key != done.key
        }

        /// The window draws it where it is newer than the picture it has
        /// ([`crate::pickcache::PickCache::take_arrived`]).
        const SUPERSEDED_IS_HANDED_UP: bool = true;
    }

    impl Job for FitRequest {
        type Done = FitDone;

        /// By key, for [`IndexRequest`]'s reason: a newer request for
        /// the answer already in hand would cost a second ladder for a
        /// number nobody's view of the world has moved off.
        ///
        /// **The key is not a [`crate::pickindex::PictureKey`] and
        /// must not become one.** It is spelled much alike and sits
        /// one impl from one that is, but `requested` is the δ somebody
        /// ASKED for — this seam's question, not its answer — where a
        /// picture's δ is what an index was built at. A fit for a δ the
        /// ladder will coarsen and a picture at that δ are different
        /// things.
        fn supersedes(&self, done: &FitDone) -> bool {
            self.of != done.of
        }
    }

    /// **A background-thread evaluation seam: each run on a thread of its
    /// own**, begun the moment it is asked for.
    ///
    /// A submit gives up the runs before it, each of which finishes the operations it
    /// is in and begins no other ([`pncad::document::evaluate_kept`]). An operation cannot be
    /// stopped part-way and may take minutes, so the next run does not wait
    /// for that: it settles everything else beside it, and takes what it
    /// makes. So one thread for all of them would not do, and few runs are
    /// there at once, since one that only waits ends at its cancel.
    ///
    /// **Of a drag's runs, two go on**: the oldest that has not ended, and the
    /// newest beside it. Where the moves come faster than a run's first
    /// operations take, each run given up would be given up before its last
    /// one, which is mostly what the picture shows, and a drag would draw
    /// nothing. So a preview that another preview replaces is given up only
    /// where an older one still goes on, and that one once the newest has
    /// ended. Any other request gives up all before it: nobody waits for those.
    ///
    /// Each run is watched at a place of its own ([`RunWatch`]), and the
    /// handle looks at the newest one's, so a run is copied once for each poll
    /// that saw it and never for each node of it.
    ///
    /// Dropping it waits for the runs: a detached thread holding a `Doc`
    /// past the session's life is the shape that makes shutdown
    /// nondeterministic.
    #[derive(Debug, Default)]
    pub struct ThreadEvaluator {
        /// The run submitted last, until its last word is taken.
        newest: Option<Going>,
        /// The runs replaced, oldest first, until their threads end: all given
        /// up but the one that a drag lets go on.
        replaced: Vec<Going>,
        /// A run that the system started no thread for, tried again at each
        /// poll.
        unstarted: Option<EvalRequest>,
        /// Where what nobody takes goes.
        retired: super::Retired,
    }

    /// A run on its thread.
    #[derive(Debug)]
    struct Going {
        generation: Generation,
        doc: std::sync::Arc<Doc<ProfileProgram>>,
        /// Whether it is of a drag's move, and nobody has given it up.
        previews: bool,
        cancel: CancelToken,
        /// Where it is watched, by its thread and the handle.
        watch: std::sync::Arc<RunWatch<'static, f64>>,
        thread: JoinHandle<Ran>,
    }

    impl Going {
        fn begin(request: EvalRequest) -> std::io::Result<Self> {
            let (cancel, watch) = (CancelToken::new(), std::sync::Arc::default());
            let (generation, doc) = (request.generation, std::sync::Arc::clone(&request.doc));
            let previews = matches!(request.kept.1, super::RunOf::Preview);
            let (stop, at) = (cancel.clone(), std::sync::Arc::clone(&watch));
            let thread = std::thread::Builder::new()
                .name("viewer-eval".to_owned())
                .spawn(move || {
                    // The panes read it of the document shown and of the one
                    // that lands, which are this one: worked out here, it is
                    // there for both.
                    if !stop.is_canceled() {
                        let _ = request.doc.copy_index();
                    }
                    run_once(&request, &stop, &at)
                })?;
            Ok(Self {
                generation,
                doc,
                previews,
                cancel,
                watch,
                thread,
            })
        }

        fn give_up(&mut self) {
            self.previews = false;
            self.cancel.give_up();
        }

        fn ended(&self) -> bool {
            self.thread.is_finished()
        }

        /// Its last word, waited for. A panic there is this process's
        /// ([`Worker::crashed`]).
        fn last(self) -> EvalSeen {
            match self.thread.join() {
                Ok(ran) => EvalSeen::last(self.generation, self.doc, ran),
                Err(_) => Worker::Evaluation.crashed(),
            }
        }

        /// It on its way, where it went a step since the last look.
        fn on_the_way(&self) -> Option<EvalSeen> {
            Some(EvalSeen {
                generation: self.generation,
                doc: std::sync::Arc::clone(&self.doc),
                word: Word::OnTheWay(self.watch.look()?),
            })
        }
    }

    impl ThreadEvaluator {
        /// A seam that has evaluated nothing.
        #[must_use]
        pub fn new() -> Self {
            Self::default()
        }

        fn begin(&mut self, request: EvalRequest) {
            match Going::begin(request.clone()) {
                Ok(going) => self.newest = Some(going),
                Err(_) => self.unstarted = Some(request),
            }
        }

        /// The last word of a run replaced that ended with something to
        /// show for it.
        fn replaced(&mut self) -> Option<EvalSeen> {
            while let Some(at) = self.replaced.iter().position(Going::ended) {
                let seen = self.replaced.remove(at).last();
                let worked = match &seen.word {
                    Word::Last(Err(run)) | Word::OnTheWay(run) => run.recomputed() > 0,
                    Word::Last(Ok(_)) => true,
                };
                if worked {
                    return Some(seen);
                }
                self.retired.let_go(seen);
            }
            None
        }
    }

    impl EvalService for ThreadEvaluator {
        fn submit(&mut self, request: EvalRequest) {
            self.replaced.extend(self.newest.take());
            let previews = matches!(request.kept.1, super::RunOf::Preview);
            let mut one_goes_on = false;
            for run in &mut self.replaced {
                if run.doc.id() != request.doc.id() {
                    run.cancel.cancel();
                } else if previews && run.previews && !run.ended() && !one_goes_on {
                    one_goes_on = true;
                } else {
                    run.give_up();
                }
            }
            self.unstarted = None;
            self.begin(request);
        }

        fn cancel(&mut self) {
            for run in self.newest.iter().chain(&self.replaced) {
                run.cancel.cancel();
            }
        }

        fn poll(&mut self) -> Option<EvalSeen> {
            if let Some(request) = self.unstarted.take() {
                self.begin(request);
            }
            if let Some(newest) = self.newest.take_if(|run| run.ended()) {
                self.replaced.iter_mut().for_each(Going::give_up);
                return Some(newest.last());
            }
            if self.newest.is_none() {
                while let Some(seen) = self.replaced() {
                    self.retired.let_go(seen);
                }
                return None;
            }
            (self.newest.as_ref())
                .and_then(Going::on_the_way)
                .or_else(|| self.replaced())
        }

        fn beside(&mut self) -> Option<EvalSeen> {
            self.newest.as_ref()?;
            self.replaced()
        }

        fn busy(&self) -> bool {
            self.newest.is_some() || self.unstarted.is_some()
        }
    }

    impl Drop for ThreadEvaluator {
        fn drop(&mut self) {
            let runs: Vec<Going> = (self.replaced.drain(..))
                .chain(self.newest.take())
                .collect();
            runs.iter().for_each(|run| run.cancel.cancel());
            for run in runs {
                let _ = run.thread.join();
            }
        }
    }

    /// A background-thread index seam.
    ///
    /// [`Coalescing`]'s machine with no token at all: at most one build
    /// runs, a submit meanwhile replaces the request not yet taken, and
    /// [`IndexService::poll`] hands up an answer that a newer request
    /// has superseded as well, by its own key.
    ///
    /// **Its own thread, not the evaluator's.** Sharing one worker
    /// would put an uninterruptible index build in front of the next
    /// evaluation, and the evaluation seam promises an edit made
    /// during a run cancels that run and starts the new document at
    /// once. It cannot keep that promise from behind a queue, so the
    /// two runs are concurrent: an index for a generation the session
    /// has moved past finishes into a `poll` that hands it up by its key.
    #[derive(Debug)]
    pub struct ThreadIndexer {
        inner: Coalescing<IndexRequest>,
        /// The run of each job asked and not replaced, by its number. An
        /// answer answers every job up to its own number.
        asked: Vec<(u64, Generation)>,
        /// The newest index on the way to one asked for.
        on_the_way: Latest<IndexDone>,
        /// The picture asked for last.
        wanted: Latest<PictureKey>,
    }

    /// What the worker hands out of one build, and when it gives it up.
    struct Steps {
        building: PictureKey,
        on_the_way: Latest<IndexDone>,
        wanted: Latest<PictureKey>,
    }

    impl IndexSteps for Steps {
        fn hand_out(&self, index: PickIndex) {
            self.on_the_way.write(IndexDone {
                key: index.key(),
                memo: super::MemoReport::default(),
                index: Ok(index),
            });
        }

        /// **Only a later state of the same run gives a build up**: a run
        /// has so many states and no more, so the last is built. A drag has
        /// a new run at every step, and would never be drawn.
        fn given_up(&self) -> bool {
            self.wanted
                .read(|wanted| *wanted != self.building && wanted.same_run(&self.building))
                .unwrap_or(false)
        }
    }

    impl ThreadIndexer {
        /// Spawn the worker.
        ///
        /// The memo lives on the worker thread for the thread's life,
        /// which is the seam's: it is what the previous picture left
        /// behind, and nothing above the seam sees it
        /// ([`build_index`]).
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread; the
        /// picture would otherwise sit behind an indexing indicator
        /// forever with no failure anywhere to read.
        pub fn spawn() -> Result<Self, SpawnError> {
            let on_the_way = Latest::<IndexDone>::default();
            let wanted = Latest::<PictureKey>::default();
            let (out, newest) = (on_the_way.clone(), wanted.clone());
            let inner = Coalescing::spawn(
                Worker::Index,
                "viewer-index",
                super::IndexState::default(),
                nobody(),
                move |state, request: IndexRequest| {
                    let steps = Steps {
                        building: request.key.clone(),
                        on_the_way: out.clone(),
                        wanted: newest.clone(),
                    };
                    let done = build_index(&request, state, Some(&steps));
                    // The index asked for is newer than any on the way to it.
                    out.take();
                    done
                },
            )?;
            Ok(Self {
                inner,
                asked: Vec::new(),
                on_the_way,
                wanted,
            })
        }
    }

    impl IndexService for ThreadIndexer {
        fn submit(&mut self, request: IndexRequest) {
            // Restart WITHOUT cancel: the build the worker holds has no
            // token to stop it, so it runs to completion and `poll`
            // hands its answer up. Latest wins for the one that has
            // not started — that one costs nothing to drop.
            let run = request.key.generation();
            self.wanted.write(request.key.clone());
            if self.inner.submit(request).is_some() {
                // The one replaced is the one asked last.
                self.asked.pop();
            }
            self.asked.push((self.inner.asked, run));
        }

        fn poll(&mut self) -> Option<IndexDone> {
            let done = self.inner.poll();
            let answered = self.inner.answered;
            self.asked.retain(|&(number, _)| number > answered);
            done.or_else(|| self.on_the_way.take())
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }

        fn builds(&self, run: Generation) -> bool {
            self.asked.iter().any(|&(_, of)| of == run)
        }
    }

    impl Drop for ThreadIndexer {
        /// Close the request channel so the worker's `recv` returns
        /// and the thread ends after whatever it is building — and
        /// **do not wait for it** ([`Coalescing::close`]).
        ///
        /// [`ThreadEvaluator`] joins, and can: it cancels first, and
        /// an evaluation checks the token between nodes and a family's
        /// members, so the join is bounded by the operations that its runs
        /// are in, each one that nothing can stop. Nothing bounds a join here. A
        /// window whose close button did nothing for the thirteen
        /// seconds an index build takes would be paying for shutdown
        /// determinism with the one thing this whole seam exists to
        /// buy, so the worker is left to finish and die on its own.
        /// What it holds while it does is a document copy and a handle
        /// on a run nobody is looking at any more.
        fn drop(&mut self) {
            self.inner.close();
        }
    }

    /// A background-thread fit seam.
    ///
    /// [`ThreadIndexer`]'s shape exactly, over a shorter job: the
    /// ladder of probe tessellations the display budget prices a
    /// document with. [`Coalescing`]'s machine, no token, superseded by
    /// key.
    ///
    /// **Its own thread, not the indexer's.** The two are sequential
    /// for one document — the fit picks the δ the index is built at —
    /// but they are not sequential across documents: a δ typed into
    /// the View pane submits an index build for the picture on screen,
    /// and a fit for a document that arrived meanwhile must not sit
    /// behind it. That is the argument the index worker's own docs
    /// make about the evaluator, one step further along: an
    /// uninterruptible job in front of another job's queue weakens
    /// whatever promise was made above it.
    #[derive(Debug)]
    pub struct ThreadFitter {
        inner: Coalescing<FitRequest>,
    }

    impl ThreadFitter {
        /// Spawn the worker.
        ///
        /// Nothing survives between jobs here, so the worker's state is
        /// `()`. The index worker keeps a memo because a picture's
        /// faces recur; a fit reads a body it is handed and answers a
        /// number, so there is no state a second fit could reuse.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread. The
        /// index build waits on this seam's answer, so every document
        /// would otherwise open to a picture that never arrives, with
        /// no failure anywhere to read.
        pub fn spawn() -> Result<Self, SpawnError> {
            let inner =
                Coalescing::spawn(Worker::Fit, "viewer-fit", (), nobody(), |(), request| {
                    run_fit(&request)
                })?;
            Ok(Self { inner })
        }
    }

    impl FitService for ThreadFitter {
        fn submit(&mut self, request: FitRequest) {
            // Restart WITHOUT cancel: the ladder the worker is on has
            // no token to stop it, so it runs to completion and `poll`
            // throws its answer away.
            self.inner.submit(request);
        }

        fn poll(&mut self) -> Option<FitDone> {
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    impl Drop for ThreadFitter {
        /// [`ThreadIndexer`]'s `Drop`, for its reason: the job has no
        /// token, so nothing bounds a join and a close button that did
        /// nothing until the ladder finished would be paying for
        /// shutdown determinism with what the seam exists to buy.
        fn drop(&mut self) {
            self.inner.close();
        }
    }

    /// **A request plus the token that stops it.**
    ///
    /// **The token travels with the job, and is minted by the
    /// submitter.** The alternative — one long-lived token the worker
    /// clears between runs — loses a cancel raised while the queue is
    /// draining: the clear would wipe a cancelation aimed at the job
    /// it was clearing for. A per-job token has no such window,
    /// because the only thing a cancel can name is a job that already
    /// exists.
    #[derive(Debug)]
    struct Tokened<R, D> {
        request: R,
        cancel: CancelToken,
        done: core::marker::PhantomData<fn() -> D>,
    }

    impl<R, D> Job for Tokened<R, D>
    where
        R: core::fmt::Debug + Send + 'static,
        D: Send + 'static,
    {
        type Done = D;

        /// **Always**, where the two seams with no token compare keys:
        /// the submit that put `self` there canceled the job `done`
        /// answers, so what is in hand is at best a canceled prefix of
        /// something the caller has already moved past.
        fn supersedes(&self, _done: &D) -> bool {
            true
        }
    }

    /// **What dropping a seam does with the job its worker holds**, which
    /// it cancels either way.
    #[derive(Clone, Copy, Debug)]
    enum OnDrop {
        /// Waits for it: the job looks at its token often enough to bound
        /// the wait by one node, one family's member or one margin.
        Join,
        /// Leaves it to finish and die on its own: a part of the job that
        /// looks at no token is not bounded, and a window whose close
        /// button did nothing meanwhile would be paying for shutdown
        /// determinism with what the seam is for.
        Leave,
    }

    /// **The threaded handle of a seam whose job reads a token**: one
    /// [`Coalescing`] over [`Tokened`] jobs and the token of the newest,
    /// which a submit cancels before it replaces it. Every such seam is
    /// one of these over its own request and answer, so its submit,
    /// cancel and shutdown are written once, and what differs is
    /// [`OnDrop`].
    #[derive(Debug)]
    struct Cancelling<R, D>
    where
        R: core::fmt::Debug + Send + 'static,
        D: Send + 'static,
    {
        inner: Coalescing<Tokened<R, D>>,
        /// The token of the most recently submitted job.
        cancel: CancelToken,
        on_drop: OnDrop,
    }

    impl<R, D> Cancelling<R, D>
    where
        R: core::fmt::Debug + Send + 'static,
        D: Send + 'static,
    {
        /// Spawn the worker, whose `run` answers one request over the
        /// state it keeps between them, and calls `wake` after each.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread.
        fn spawn<S: Send + 'static>(
            worker: Worker,
            thread_name: &str,
            state: S,
            on_drop: OnDrop,
            wake: Wake,
            run: fn(&mut S, R, &CancelToken) -> D,
        ) -> Result<Self, SpawnError> {
            let inner = Coalescing::spawn(
                worker,
                thread_name,
                state,
                wake,
                move |state, job: Tokened<R, D>| run(state, job.request, &job.cancel),
            )?;
            Ok(Self {
                inner,
                cancel: CancelToken::new(),
                on_drop,
            })
        }

        /// Cancel the job in flight, and hand `request` on.
        fn submit(&mut self, request: R) {
            self.cancel.cancel();
            let cancel = CancelToken::new();
            self.cancel = cancel.clone();
            self.inner.submit(Tokened {
                request,
                cancel,
                done: core::marker::PhantomData,
            });
        }

        fn cancel(&mut self) {
            self.cancel.cancel();
        }

        fn poll(&mut self) -> Option<D> {
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    impl<R, D> Drop for Cancelling<R, D>
    where
        R: core::fmt::Debug + Send + 'static,
        D: Send + 'static,
    {
        fn drop(&mut self) {
            self.cancel.cancel();
            match self.on_drop {
                OnDrop::Join => self.inner.close_and_join(),
                OnDrop::Leave => self.inner.close(),
            }
        }
    }

    /// A background-thread check seam: [`Cancelling`] over a landing's
    /// product, gathered and checked.
    ///
    /// **Its own thread.** On the evaluator's, the checks of one landing
    /// would sit in front of the next run, and where each takes longer
    /// than the next edit no run would ever land.
    ///
    /// **Not waited for when it is dropped**: the token is looked at
    /// between the gather and the checks, and neither half is bounded.
    #[derive(Debug)]
    pub struct ThreadChecker {
        inner: Cancelling<CheckRequest, CheckDone>,
    }

    impl ThreadChecker {
        /// Spawn the worker, which keeps nothing between jobs, and calls
        /// `wake` when a landing's checks are in: a window at rest draws
        /// no frame that would look.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread: every
        /// landing's checks would otherwise read pending forever.
        pub fn spawn(wake: Wake) -> Result<Self, SpawnError> {
            Ok(Self {
                inner: Cancelling::spawn(
                    Worker::Check,
                    "viewer-check",
                    (),
                    OnDrop::Leave,
                    wake,
                    |(), request, cancel| run_check(&request, cancel),
                )?,
            })
        }
    }

    impl CheckService for ThreadChecker {
        fn submit(&mut self, request: CheckRequest) {
            self.inner.submit(request);
        }

        fn poll(&mut self) -> Option<CheckDone> {
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// A background-thread door seam: [`Cancelling`] over the
    /// coincidence door's job.
    ///
    /// **Its own thread.** On the evaluator's, a door job would sit in
    /// front of the next evaluation until its token was seen; on its
    /// own, a landing's door runs beside the index and the fit that
    /// draw the same landing.
    #[derive(Debug)]
    pub struct ThreadProver {
        inner: Cancelling<DoorRequest, DoorDone>,
    }

    impl ThreadProver {
        /// Spawn the worker. Nothing survives between jobs.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread: every
        /// landing's door would otherwise read pending forever.
        pub fn spawn() -> Result<Self, SpawnError> {
            Ok(Self {
                inner: Cancelling::spawn(
                    Worker::Door,
                    "viewer-door",
                    (),
                    OnDrop::Join,
                    nobody(),
                    |(), request: DoorRequest, cancel| DoorDone {
                        generation: request.generation,
                        findings: request.job.run(
                            &request.doc,
                            &pncad::document::Stop::canceled_by(cancel),
                            &request.kept,
                        ),
                    },
                )?,
            })
        }
    }

    impl DoorService for ThreadProver {
        fn submit(&mut self, request: DoorRequest) {
            self.inner.submit(request);
        }

        fn cancel(&mut self) {
            self.inner.cancel();
        }

        fn poll(&mut self) -> Option<DoorDone> {
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// A background-thread trial seam: [`Cancelling`] over the acts a
    /// landing's controls offer. Its own thread, so trying one holds up
    /// neither the next evaluation nor the checks of this one.
    #[derive(Debug)]
    pub struct ThreadTrier {
        inner: Cancelling<TrialRequest, TrialDone>,
    }

    impl ThreadTrier {
        /// Spawn the worker. Nothing survives between jobs.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread: every
        /// offered act would otherwise read as being checked forever.
        pub fn spawn() -> Result<Self, SpawnError> {
            Ok(Self {
                inner: Cancelling::spawn(
                    Worker::Trial,
                    "viewer-trial",
                    (),
                    OnDrop::Join,
                    nobody(),
                    |(), request, cancel| run_trial(request, cancel),
                )?,
            })
        }
    }

    impl TrialService for ThreadTrier {
        fn submit(&mut self, request: TrialRequest) {
            self.inner.submit(request);
        }

        fn cancel(&mut self) {
            self.inner.cancel();
        }

        fn poll(&mut self) -> Option<TrialDone> {
            self.inner.poll()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// A background-thread certify seam: [`Cancelling`] over a
    /// landing's clearance requirements at the certifying scalar. Its
    /// own thread, so a certified sweep runs beside the index, the fit
    /// and the coincidence door that answer the same landing.
    #[derive(Debug)]
    pub struct ThreadCertifier {
        /// A request, or `None` to drop the worker's memo.
        inner: Cancelling<Option<CertifyRequest>, Option<CertifyDone>>,
        /// Whether the worker was asked anything since its memo was
        /// last dropped.
        asked: bool,
    }

    impl ThreadCertifier {
        /// Spawn the worker, which keeps the last finished job's run for
        /// the next ([`run_certify`]).
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread: every
        /// clearance row would otherwise read certifying forever.
        pub fn spawn() -> Result<Self, SpawnError> {
            Ok(Self {
                inner: Cancelling::spawn(
                    Worker::Certify,
                    "viewer-certify",
                    ClearanceMemo::new(),
                    OnDrop::Join,
                    nobody(),
                    |memo, request: Option<CertifyRequest>, cancel| {
                        if request.is_none() {
                            *memo = ClearanceMemo::new();
                        }
                        request.map(|request| run_certify(memo, request, cancel))
                    },
                )?,
                asked: false,
            })
        }
    }

    impl CertifyService for ThreadCertifier {
        fn submit(&mut self, request: CertifyRequest) {
            self.asked = true;
            self.inner.submit(Some(request));
        }

        fn cancel(&mut self) {
            self.inner.cancel();
        }

        fn poll(&mut self) -> Option<CertifyDone> {
            self.inner.poll().flatten()
        }

        fn forget(&mut self) {
            if core::mem::take(&mut self.asked) {
                self.inner.submit(None);
            }
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// **The newest state of one run**, written by its worker as the run
    /// goes on and taken by the seam's `poll`: a cell rather than a
    /// channel, because only the newest is ever read. One cell per run,
    /// made at its submit, so a run's states can only ever reach its own
    /// cell.
    #[derive(Debug)]
    struct Latest<T>(std::sync::Arc<std::sync::Mutex<Option<T>>>);

    impl<T> Default for Latest<T> {
        fn default() -> Self {
            Self(std::sync::Arc::default())
        }
    }

    impl<T> Clone for Latest<T> {
        fn clone(&self) -> Self {
            Self(std::sync::Arc::clone(&self.0))
        }
    }

    impl<T> Latest<T> {
        fn held(&self) -> std::sync::MutexGuard<'_, Option<T>> {
            self.0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
        }

        fn write(&self, state: T) {
            *self.held() = Some(state);
        }

        fn take(&self) -> Option<T> {
            self.held().take()
        }

        fn read<R>(&self, read: impl FnOnce(&T) -> R) -> Option<R> {
            self.held().as_ref().map(read)
        }
    }

    /// A range job: the request, and its run's cell.
    #[derive(Debug)]
    struct RangeJob {
        request: RangeRequest,
        latest: Latest<RangeReport>,
    }

    /// The range job: build the witness and report it, step the search
    /// until it finishes or its token is canceled, writing every step's
    /// report to the run's cell, and answer with the last.
    fn run_range((): &mut (), job: RangeJob, cancel: &CancelToken) -> RangeReport {
        let write = |report: RangeReport| job.latest.write(report);
        let stop = pncad::document::Stop::canceled_by(cancel);
        let mut search = match start_range(&job.request, &stop) {
            Ok((search, first)) => {
                write(first);
                search
            }
            Err(last) => return *last,
        };
        let run = job.request.run;
        loop {
            let report = step_range(run, &mut search, &stop);
            if !report.state.proving() {
                return report;
            }
            write(report);
        }
    }

    /// A background-thread range seam: [`Cancelling`] over one field's
    /// certified search, whose every step is written to its run's cell
    /// ([`RangeService`]'s docs say why a run answers more than once).
    /// Its own thread, so a search that runs for minutes sits in front
    /// of no evaluation, index or check.
    ///
    /// **Only the run submitted last is heard.** The handle reads only
    /// that run's cell, and drops a last report of any other run, which
    /// [`Coalescing`] hands back when the earlier run had already ended
    /// before the submit.
    #[derive(Debug)]
    pub struct ThreadRanger {
        inner: Cancelling<RangeJob, RangeReport>,
        /// The run submitted last, and its cell.
        current: Option<(super::RangeRun, Latest<RangeReport>)>,
    }

    impl ThreadRanger {
        /// Spawn the worker. Nothing survives between runs.
        ///
        /// # Errors
        ///
        /// [`SpawnError::Thread`] if the OS refuses the thread: every
        /// `range?` would otherwise read proving forever.
        pub fn spawn() -> Result<Self, SpawnError> {
            Ok(Self {
                inner: Cancelling::spawn(
                    Worker::Range,
                    "viewer-range",
                    (),
                    OnDrop::Join,
                    nobody(),
                    run_range,
                )?,
                current: None,
            })
        }
    }

    impl RangeService for ThreadRanger {
        fn submit(&mut self, request: RangeRequest) {
            let latest = Latest::default();
            self.current = Some((request.run, latest.clone()));
            self.inner.submit(RangeJob { request, latest });
        }

        fn stop(&mut self) {
            self.inner.cancel();
        }

        /// The run's last report first: the worker wrote every step's
        /// report to the cell before it sent its last, so a step's
        /// report still in the cell is older and is dropped with it.
        fn poll(&mut self) -> Option<RangeReport> {
            let (run, latest) = self.current.as_ref()?;
            let run = *run;
            while let Some(last) = self.inner.poll() {
                if last.run == run {
                    latest.take();
                    return Some(last);
                }
            }
            latest.take()
        }

        fn busy(&self) -> bool {
            self.inner.busy()
        }
    }

    /// **The crash announcement, on the machine that makes it.**
    ///
    /// # Why these rows are here and not against a public door
    ///
    /// The shipped handles cannot be crashed from outside, by
    /// construction: a worker only dies by panicking inside its own
    /// job, the job is `build_index`, `run_fit`, `run_once`, a door
    /// job's `run`, and the
    /// closure that calls it is private to this module with no door to
    /// inject a failure through. So a row driven through
    /// [`ThreadIndexer`] would have to make the KERNEL panic on an
    /// input, which is the thing D9 says cannot happen.
    ///
    /// What these drive instead is [`Coalescing`] itself — not a
    /// hand-written mirror of it, but the very type every handle
    /// delegate every `submit`, `poll` and `busy` to, carrying both of
    /// the arms under test. **What that does not prove** is the last
    /// inch: that a panic inside one of those private closures is
    /// the only way to arrive, which is argued from the worker loop's
    /// three exits rather than executed.
    ///
    /// Each row's worker prints one `thread '…' panicked` line to
    /// stderr before the row's own panic. That line is the subject, not
    /// a failure.
    #[cfg(test)]
    mod tests {
        // Panicking is a test's failure mechanism (workspace lint
        // note), and here it is also the subject twice over: the worker
        // dies by panicking and the machine answers by panicking.
        #![allow(clippy::expect_used)]
        #![allow(clippy::panic)]

        use super::{
            Cancelling, Coalescing, IndexRequest, IndexService, Job, OnDrop, ThreadIndexer, Worker,
            nobody,
        };
        use crate::generation::Generation;
        use crate::pickindex::PictureKey;
        use pncad::document::CancelToken;

        /// **What is retired is freed on another thread**, all of it by the
        /// time that [`super::super::Retired`] is dropped.
        ///
        /// *Red if* the window's thread frees it, or nobody does.
        #[test]
        fn what_is_retired_is_freed_away_from_the_thread_that_lets_it_go() {
            struct Tells(std::sync::mpsc::Sender<std::thread::ThreadId>);
            impl Drop for Tells {
                fn drop(&mut self) {
                    let _ = self.0.send(std::thread::current().id());
                }
            }
            let (tells, told) = std::sync::mpsc::channel();
            let mut retired = super::super::Retired::default();
            for _ in 0..3 {
                retired.let_go(Tells(tells.clone()));
            }
            drop(retired);
            drop(tells);
            let by: Vec<_> = told.try_iter().collect();
            assert_eq!(by.len(), 3);
            assert!(by.iter().all(|&at| at != std::thread::current().id()));
        }

        /// A job with nothing in it: these rows are about the machine's
        /// bookkeeping, and a payload would be scenery.
        struct Nothing;

        impl Job for Nothing {
            type Done = ();

            /// Never superseded — the arms under test are the ones
            /// where no answer comes at all.
            fn supersedes(&self, (): &()) -> bool {
                false
            }
        }

        /// A seam whose worker dies under the first job it is handed.
        fn dying(worker: Worker) -> Coalescing<Nothing> {
            Coalescing::spawn(worker, "viewer-test-crash", (), nobody(), |(), Nothing| {
                panic!("the worker dies under the job it was handed")
            })
            .expect("the worker starts")
        }

        /// Wait for the crash to have actually happened.
        ///
        /// Taking the handle is a WAIT and not a construction: it does
        /// not put the seam in the state under test, it only removes
        /// the race from observing it. The state itself — a dead
        /// worker, a request channel still in hand, and a `poll` on the
        /// next frame — is what the application reaches on its own.
        fn await_crash(seam: &mut Coalescing<Nothing>) {
            let handle = seam.handle.take().expect("the worker was spawned");
            assert!(
                handle.join().is_err(),
                "the row needs the worker to have actually panicked"
            );
        }

        /// **The reachable arm**: the frame after a worker died under
        /// its job polls for an answer and finds the channel gone.
        ///
        /// This is the sequence an application really takes — submit on
        /// one frame, poll on a later one — and the panic names the
        /// seam it was.
        #[test]
        #[should_panic(expected = "the index worker thread crashed")]
        fn a_worker_that_crashed_takes_the_process_down_at_the_next_poll() {
            let mut seam = dying(Worker::Index);
            seam.submit(Nothing);
            assert!(seam.busy(), "the job is with the worker");
            await_crash(&mut seam);
            let _ = seam.poll();
        }

        /// **The other arm**: the frame after a worker died under its job
        /// submits before it polls, and the bell will not ring. Both arms
        /// are the same event, so both say it.
        #[test]
        #[should_panic(expected = "the display fit worker thread crashed")]
        fn a_worker_that_crashed_takes_the_process_down_at_the_next_submit() {
            let mut seam = dying(Worker::Fit);
            seam.submit(Nothing);
            await_crash(&mut seam);
            seam.submit(Nothing);
        }

        /// What a job held by the row does: says that it began, and waits
        /// to be let go or stopped.
        struct Held {
            began: std::sync::mpsc::Sender<u32>,
            goes: std::sync::mpsc::Receiver<()>,
        }

        /// A seam that answers each job with whether it was stopped.
        type Stopped = Cancelling<u32, (u32, bool)>;

        /// A seam like the evaluator's whose jobs the row holds.
        fn held() -> (
            Stopped,
            std::sync::mpsc::Receiver<u32>,
            std::sync::mpsc::Sender<()>,
        ) {
            let (began, begins) = std::sync::mpsc::channel();
            let (go, goes) = std::sync::mpsc::channel();
            let seam = Cancelling::spawn(
                Worker::Evaluation,
                "viewer-test-held",
                Held { began, goes },
                OnDrop::Join,
                nobody(),
                |held: &mut Held, job, cancel: &CancelToken| {
                    let _ = held.began.send(job);
                    let _ = held.goes.recv();
                    (job, cancel.is_canceled())
                },
            )
            .expect("the worker starts");
            (seam, begins, go)
        }

        /// The next answer. One that never comes is a failure and not a hang.
        fn answer_of<D>(mut poll: impl FnMut() -> Option<D>) -> D {
            let begun = std::time::Instant::now();
            loop {
                if let Some(done) = poll() {
                    return done;
                }
                assert!(begun.elapsed().as_secs() < 60, "an answer comes");
                std::thread::yield_now();
            }
        }

        /// **A job put while another runs begins when that one ends, with
        /// no call on the window's side between** (the slip that stopped a
        /// drag from drawing: PR 10425). Begun by the window's next look
        /// instead, it would be stopped by the move of that same frame, and
        /// so would every one after it.
        ///
        /// Every frame here slips: its move comes while the job of the move
        /// before it runs. Each is drawn all the same.
        #[test]
        fn a_job_put_while_another_runs_begins_with_nobody_looking() {
            let (mut seam, begins, go) = held();
            let next = || {
                begins
                    .recv_timeout(std::time::Duration::from_secs(60))
                    .expect("the job put last begins, with nobody looking")
            };
            seam.submit(0);
            assert_eq!(next(), 0);
            for frame in 1..12 {
                seam.submit(frame);
                go.send(()).expect("the worker waits");
                assert_eq!(next(), frame);
                assert!(seam.poll().is_none(), "the one stopped is not handed up");
                assert!(seam.busy(), "and the newest is still to come");
            }
            go.send(()).expect("the worker waits");
            let done = answer_of(|| seam.poll());
            assert_eq!(done, (11, false), "the newest, run whole");
            assert!(!seam.busy());
        }

        /// **Only the newest of the jobs put while one runs is run.**
        #[test]
        fn a_job_replaced_before_the_worker_took_it_never_begins() {
            let (mut seam, begins, go) = held();
            for job in 0..5 {
                seam.submit(job);
                if job == 0 {
                    assert_eq!(begins.recv().expect("the first begins"), 0);
                }
            }
            for _ in 0..2 {
                go.send(()).expect("the worker waits");
            }
            let done = answer_of(|| seam.poll());
            assert_eq!(done, (4, false));
            assert_eq!(begins.try_iter().collect::<Vec<_>>(), [4]);
        }

        /// **The index seam's two rules, over a build the row holds**: an
        /// answer overtaken by another picture's request is handed up all
        /// the same, and one that the newest request asks for again answers
        /// it, with no second build. An index of a run is expected only until
        /// then.
        #[test]
        fn an_index_overtaken_is_handed_up_and_one_asked_for_again_is_kept() {
            let plate = crate::test_support::plate_index_request(pncad::tolerance::witness());
            let first = plate.key.generation();
            let index_of = |run: Generation, scale: f64| {
                let delta = plate.key.delta().scaled(scale).expect("a δ");
                IndexRequest {
                    key: PictureKey::of(run, delta, crate::world::Shown::none()),
                    ..plate.clone()
                }
            };
            let (began, begins) = std::sync::mpsc::channel();
            let (go, goes) = std::sync::mpsc::channel();
            let inner = Coalescing::<IndexRequest>::spawn(
                Worker::Index,
                "viewer-test-index",
                super::super::IndexState::default(),
                nobody(),
                move |state, request| {
                    let _ = began.send(request.key.clone());
                    let _ = goes.recv();
                    super::build_index(&request, state, None)
                },
            )
            .expect("the worker starts");
            let mut seam = ThreadIndexer {
                inner,
                asked: Vec::new(),
                on_the_way: crate::evalseam::threaded::Latest::default(),
                wanted: crate::evalseam::threaded::Latest::default(),
            };
            let answers = |seam: &mut ThreadIndexer| {
                let mut keys = Vec::new();
                while seam.busy() {
                    keys.push(answer_of(|| seam.poll()).key);
                }
                keys
            };

            // Overtaken by a later run's, of which only the newest is built.
            let [one, two, three] =
                [first, first.next(), first.next().next()].map(|run| index_of(run, 1.0));
            let (old, new) = (one.key.clone(), three.key.clone());
            seam.submit(one);
            assert_eq!(begins.recv().expect("it begins"), old);
            let replaced = first.next();
            seam.submit(two);
            assert!(seam.builds(first) && seam.builds(replaced));
            seam.submit(three);
            assert!(seam.builds(first) && !seam.builds(replaced));
            assert!(seam.builds(new.generation()));
            for _ in 0..2 {
                go.send(()).expect("the worker waits");
            }
            assert_eq!(answers(&mut seam), [old, new.clone()]);
            assert!(!seam.builds(first) && !seam.builds(new.generation()));
            assert_eq!(begins.try_iter().collect::<Vec<_>>(), [new]);

            // δ moved away and back while its build runs.
            let run = first.next().next().next();
            let wanted = index_of(run, 1.0).key;
            seam.submit(index_of(run, 1.0));
            assert_eq!(begins.recv().expect("it begins"), wanted);
            seam.submit(index_of(run, 2.0));
            seam.submit(index_of(run, 1.0));
            go.send(()).expect("the worker waits");
            assert_eq!(answers(&mut seam), [wanted], "one answer for one picture");
            assert_eq!(begins.try_iter().count(), 0, "and one build");
            assert!(!seam.builds(run), "no other answer for it will come");
        }

        /// **Shutdown is not a crash**, which is the whole point of
        /// discriminating: `close` takes the request channel, and a
        /// machine that has been closed forgets its work quietly.
        #[test]
        fn a_closed_channel_is_forgotten_rather_than_announced() {
            let mut seam = Coalescing::<Nothing>::spawn(
                Worker::Evaluation,
                "viewer-test-close",
                (),
                nobody(),
                |(), Nothing| {},
            )
            .expect("the worker starts");
            seam.close();
            seam.submit(Nothing);
            assert!(
                !seam.busy(),
                "an orderly shutdown drops the job that will never be sent"
            );
        }
    }
}
