//! **A run in progress, or one that stopped, as a value** ([`Underway`]):
//! each node settled, or owed, with why ([`Owed`]).
//!
//! An [`Evaluation`] is a run in which every node has its result, so a
//! reader of one never asks whether the run got that far. What is not
//! there yet is asked of this type alone, and a door that reads some
//! nodes takes the [`ReadEvaluation`] this type hands out once those have
//! settled ([`Underway::reads`]).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use geom_core::Decide;

use crate::say;

use super::parts::Carried;
use super::results::Settled;
use super::{
    AppearanceResolution, Epoch, Evaluation, NodeResult, NodeStanding, PriorRefusal, PriorSeat,
    ReadEvaluation, RunLane, Stand, Stopped, WrittenLoops, stand_in,
};
use crate::node::RecipeNodeId;

/// **A run that has not finished**: one still going, as its caller is
/// shown it ([`super::evaluate_seen`]), or one that stopped short
/// ([`Self::halted`]). It does not change once handed out, and cloning it
/// copies nothing ([`RunWatch`] says what a run pays for one that is kept).
///
/// Handed on as a prior, it serves what it settled, and a stopped one
/// what the runs before it left, each at its own keys.
#[derive(Clone, Debug)]
pub struct Underway<T: topo::AtRestPolicy + Decide>(Arc<Progress<T>>);

/// **Why a node has no result in a run that has not finished.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Owed {
    /// Its operation runs now, or the part it instantiates is being
    /// built.
    Running,
    /// Something it reads, directly or through others, is owed.
    Waiting {
        /// The nearest such node that waits for nothing itself, one
        /// that runs before one that is only queued.
        on: RecipeNodeId,
    },
    /// Everything it reads is settled, and it has not started.
    Queued,
    /// The run stopped before it, and will not get to it. The run says
    /// why ([`Underway::halted`]).
    Stopped,
}

/// **How far a run has come, counted in nodes** ([`Underway::how_far`]).
///
/// - A node is one whatever its work: a family is one however many members
///   it has, and an instance is one however large its part. So it is no
///   share of the work, and says nothing of the time left.
/// - A node is settled once it has its result: worked out, taken from an
///   earlier run ([`Underway::reused`] says how many), refused, or without
///   one because something it reads was refused.
/// - Within a run `settled` never falls and `of` stays. They are equal once
///   the run has settled everything, and a run that stops short
///   ([`Underway::halted`]) leaves them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HowFar {
    /// The nodes that have settled.
    pub settled: usize,
    /// The nodes that the run was asked for: of a whole document every one
    /// but its spaces, which hold nothing to evaluate.
    pub of: usize,
}

/// **Why a run stopped short.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Halted {
    /// The caller's token was canceled.
    Canceled,
    /// The run's member budget ([`super::EvalOptions::member_budget`])
    /// ran out at admission: `at` and every node after it in the
    /// document's order are not run. Running out is the run's, not a
    /// fault of `at`; the recourse is a larger budget or a smaller count.
    Exhausted {
        /// The family whose listing crossed the budget.
        at: RecipeNodeId,
        /// The listing steps the families before `at` were charged.
        held: u64,
        /// The budget the run was given.
        budget: u64,
    },
}

impl<T: topo::AtRestPolicy + Decide> From<Underway<T>> for Stopped {
    /// How a run that stopped did.
    fn from(run: Underway<T>) -> Self {
        run.halted().unwrap_or(Halted::Canceled).into()
    }
}

impl From<Halted> for Stopped {
    fn from(halted: Halted) -> Self {
        match halted {
            Halted::Canceled => Self::Canceled,
            Halted::Exhausted { budget, .. } => Self::Exhausted { budget },
        }
    }
}

/// **Why nothing stands for a node in a run that has not finished**
/// ([`Underway::stand`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NotStanding {
    /// It has no result here, and why.
    Owed {
        /// The node.
        node: RecipeNodeId,
        /// Why it is owed.
        owed: Owed,
    },
    /// It settled without a value, or is not in the document.
    Settled(NodeStanding),
}

impl NotStanding {
    /// The node.
    #[must_use]
    pub fn node(self) -> RecipeNodeId {
        match self {
            Self::Owed { node, .. } => node,
            Self::Settled(standing) => standing.node(),
        }
    }

    /// This, with `doc`'s nodes spoken in their labels.
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl crate::spoken::Say for NotStanding {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        use crate::sentence::{RAISE_THE_MEMBER_BUDGET, Recourse};
        let (node, owed) = match *self {
            Self::Owed { node, owed } => (node, owed),
            Self::Settled(standing) => return standing.say(f, by),
        };
        match owed {
            Owed::Running => say!(
                f,
                by.node(node),
                " has no result yet: it is being evaluated"
            ),
            Owed::Waiting { on } => say!(
                f,
                by.node(node),
                " has no result yet: it waits for ",
                by.node(on)
            ),
            Owed::Queued => say!(f, by.node(node), " has no result yet: it is next to run"),
            Owed::Stopped => say!(
                f,
                by.node(node),
                format_args!(
                    " has no result in this evaluation: the run stopped before it reached \
                     the node, canceled or out of its member budget. {}",
                    Recourse(format_args!(
                        "re-evaluate the document to completion; where it ran out, \
                         {RAISE_THE_MEMBER_BUDGET}"
                    ))
                )
            ),
        }
    }
}

/// Each node by its tag.
impl core::fmt::Display for NotStanding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// What a run is of, fixed before its first node.
#[derive(Debug)]
pub(super) struct Of<T: topo::AtRestPolicy + Decide> {
    pub(super) epoch: Epoch,
    pub(super) document: crate::ident::DocumentId,
    pub(super) tolerance: geom_core::Tolerance,
    pub(super) lane: RunLane,
    pub(super) boolean_sweep: topo::SweepStrategy,
    pub(super) allowance: geom_core::WorkAllowance,
    pub(super) prior_refused: Option<PriorRefusal>,
    /// The document's nodes, in its order.
    pub(super) order: Vec<RecipeNodeId>,
    /// What each node the run is asked for reads, itself in the document.
    pub(super) upstream: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
    /// The nodes that nothing in the document reads.
    pub(super) unread: BTreeSet<RecipeNodeId>,
    /// Where the member budget ran out, and the nodes it leaves unrun.
    pub(super) exhausted: Option<(Halted, BTreeSet<RecipeNodeId>)>,
    pub(super) env: crate::expr::VarEnv<T>,
    pub(super) reads: Arc<super::OutputPorts>,
    pub(super) sourced: Arc<BTreeMap<crate::VarId, (RecipeNodeId, u8)>>,
    pub(super) spaces: Arc<BTreeMap<RecipeNodeId, crate::VarId>>,
    pub(super) sym_table: Option<u64>,
    pub(super) rebuild: Option<Arc<Ran<f64>>>,
    pub(super) resolver: Option<std::panic::AssertUnwindSafe<Arc<dyn crate::part::PartResolver>>>,
}

/// A run at its end: every node with its result, or how far it got.
pub(crate) type Ran<T> = Result<Evaluation<T>, Underway<T>>;

/// The symbolic record of each document a part's build evaluated.
pub(super) type Built = Vec<(crate::DocRef, Arc<geom_core::sym::NodeRecord>)>;

#[derive(Debug)]
struct Progress<T: topo::AtRestPolicy + Decide> {
    of: Arc<Of<T>>,
    nodes: Settled<T>,
    written: BTreeMap<RecipeNodeId, Arc<WrittenLoops>>,
    /// The nodes that run, each by its turn: how many had started before it.
    running: BTreeMap<RecipeNodeId, usize>,
    started: usize,
    halted: Option<Halted>,
    recomputed: usize,
    reused: usize,
    /// By the place of the part in the run's steps.
    built: BTreeMap<usize, Built>,
    parts: Arc<Carried<T>>,
    unreached: Option<Arc<Unreached<T>>>,
}

impl<T: topo::AtRestPolicy + Decide> Clone for Progress<T> {
    fn clone(&self) -> Self {
        super::counters::run_copy();
        Self {
            of: Arc::clone(&self.of),
            nodes: self.nodes.clone(),
            written: self.written.clone(),
            running: self.running.clone(),
            started: self.started,
            halted: self.halted,
            recomputed: self.recomputed,
            reused: self.reused,
            built: self.built.clone(),
            parts: Arc::clone(&self.parts),
            unreached: self.unreached.clone(),
        }
    }
}

/// **Where a run is looked at while it goes on**
/// ([`super::evaluate_seen`]), from any thread.
///
/// The run is kept here, and steps on in place. A state that somebody took
/// and still holds is copied at the run's next step, so what a run pays for
/// being watched grows with the looks taken, and a step after which nobody
/// looked costs nothing.
pub struct RunWatch<'a, T: topo::AtRestPolicy + Decide> {
    at: Mutex<Watched<T>>,
    told: Option<Told<'a, T>>,
}

/// What is told of every step of a run.
type Told<'a, T> = &'a (dyn Fn(&Underway<T>) + Sync);

struct Watched<T: topo::AtRestPolicy + Decide> {
    /// The run, from its start to its end.
    run: Option<Underway<T>>,
    /// Whether it went a step since the last look.
    stepped: bool,
}

impl<T: topo::AtRestPolicy + Decide> Default for RunWatch<'_, T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: topo::AtRestPolicy + Decide> core::fmt::Debug for RunWatch<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { at: _, told } = self;
        f.debug_struct("RunWatch")
            .field("told", &told.is_some())
            .finish_non_exhaustive()
    }
}

impl<'a, T: topo::AtRestPolicy + Decide> RunWatch<'a, T> {
    /// A watch of one run, to be looked at.
    #[must_use]
    pub fn new() -> Self {
        Self {
            at: Mutex::new(Watched {
                run: None,
                stepped: false,
            }),
            told: None,
        }
    }

    /// **A watch that tells of every step**: `told` is shown the run each
    /// time a node starts or settles, one call at a time, from whichever
    /// thread it happened on and in the pool that the node ran in, so
    /// parallel work of its own runs there; and once more where the run
    /// stops short. The run goes no further while `told` holds it. `told` may
    /// stop the run ([`super::CancelToken`]), but only from the thread it is called
    /// on; a look taken inside it never returns.
    #[must_use]
    pub fn telling(told: &'a (dyn Fn(&Underway<T>) + Sync)) -> Self {
        Self {
            told: Some(told),
            ..Self::new()
        }
    }

    fn held(&self) -> MutexGuard<'_, Watched<T>> {
        self.at.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// **The run as far as it has got**, where it went a step since the
    /// last look; `None` too before its first step and once it has ended,
    /// when the evaluation's caller has it.
    pub fn look(&self) -> Option<Underway<T>> {
        let mut at = self.held();
        let run = at.run.clone()?;
        core::mem::take(&mut at.stepped).then_some(run)
    }

    /// **A run to be watched here**, from before its first step until the
    /// answer goes, whatever ends it: nothing is seen of a run before it,
    /// nor of one that is over.
    pub(super) fn watching(&self) -> Watching<'_, 'a, T> {
        self.held().run = None;
        Watching(self)
    }

    /// `run` is about to start.
    pub(super) fn starts(&self, run: Underway<T>) {
        *self.held() = Watched {
            run: Some(run),
            stepped: false,
        };
    }

    /// The run goes the step `change` makes.
    pub(super) fn steps(&self, change: impl FnOnce(&mut Underway<T>)) {
        let mut at = self.held();
        let at = &mut *at;
        let Some(run) = &mut at.run else {
            unreachable!("a run steps between its start and its end")
        };
        change(run);
        at.stepped = true;
        if let Some(told) = self.told {
            told(run);
        }
    }

    /// The run at its last step, which nobody sees here any more.
    pub(super) fn ends(&self) -> Underway<T> {
        (self.held().run.take()).unwrap_or_else(|| unreachable!("a run ends once, after its start"))
    }
}

/// One evaluation's hold on its watch ([`RunWatch::watching`]).
pub(super) struct Watching<'w, 'a, T: topo::AtRestPolicy + Decide>(&'w RunWatch<'a, T>);

impl<T: topo::AtRestPolicy + Decide> Drop for Watching<'_, '_, T> {
    fn drop(&mut self) {
        self.0.held().run = None;
    }
}

impl<T: topo::AtRestPolicy + Decide> Underway<T> {
    /// **Why `id` has no result here**, `None` where it has one. `None`
    /// too for an id the document lacks, which no run owes, and for a node
    /// that the run was not asked for ([`Self::stand`] tells the three
    /// apart).
    #[must_use]
    pub fn owed(&self, id: RecipeNodeId) -> Option<Owed> {
        let run = &*self.0;
        if run.nodes.contains_key(&id) || !self.asked(id) {
            return None;
        }
        Some(self.owed_in_schedule(id))
    }

    fn owed_in_schedule(&self, id: RecipeNodeId) -> Owed {
        let run = &*self.0;
        if run.running.contains_key(&id) {
            return Owed::Running;
        }
        let past_budget = (run.of.exhausted.as_ref()).is_some_and(|(_, past)| past.contains(&id));
        if run.halted.is_some() || past_budget {
            return Owed::Stopped;
        }
        let owed_reads = |id: RecipeNodeId| {
            (run.of.upstream.get(&id).into_iter().flatten().copied())
                .filter(|read| !run.nodes.contains_key(read))
        };
        // The nearest first, so breadth first.
        let mut queued = None;
        let mut seen = BTreeSet::new();
        let mut next: VecDeque<RecipeNodeId> = owed_reads(id).collect();
        while let Some(read) = next.pop_front() {
            if !seen.insert(read) {
                continue;
            }
            if run.running.contains_key(&read) {
                return Owed::Waiting { on: read };
            }
            let before = next.len();
            next.extend(owed_reads(read));
            if next.len() == before {
                queued.get_or_insert(read);
            }
        }
        queued.map_or(Owed::Queued, |on| Owed::Waiting { on })
    }

    /// **How far the run has come**, in nodes settled of those it was asked
    /// for.
    ///
    /// ```
    /// # use editor_core::{CancelToken, EvalOptions, ProfileDoc, RunWatch, evaluate_seen};
    /// # fn evaluate(doc: &ProfileDoc, tol: geom_core::Tol) {
    /// let (watch, cancel) = (RunWatch::<f64>::new(), CancelToken::new());
    /// std::thread::scope(|threads| {
    ///     threads.spawn(|| evaluate_seen(doc, None, &cancel, &EvalOptions::default(), &watch, tol));
    ///     // `None` where the run went no step since the last look.
    ///     if let Some(run) = watch.look() {
    ///         let far = run.how_far();
    ///         println!("{} of {}, in {:?}", far.settled, far.of, run.running());
    ///     }
    /// });
    /// # }
    /// ```
    #[must_use]
    pub fn how_far(&self) -> HowFar {
        let run = &*self.0;
        let asked = run.of.upstream.keys();
        HowFar {
            settled: (asked.clone().filter(|id| run.nodes.contains_key(id))).count(),
            of: asked.len(),
        }
    }

    /// **The nodes that run now** ([`Owed::Running`]), the one that started
    /// first ahead: several where nodes run at once, or where several
    /// instantiate the part being built, and none between one node and the
    /// next.
    #[must_use]
    pub fn running(&self) -> Vec<RecipeNodeId> {
        let mut running: Vec<_> = self.0.running.iter().collect();
        running.sort_unstable_by_key(|&(_, turn)| turn);
        running.into_iter().map(|(&id, _)| id).collect()
    }

    /// The first node that is owed, in the document's order, and why.
    ///
    /// # Panics
    ///
    /// Never: a run that owes nothing is an [`Evaluation`].
    #[must_use]
    pub fn first_owed(&self) -> (RecipeNodeId, Owed) {
        (self.order().iter())
            .filter(|id| self.0.of.upstream.contains_key(id))
            .find_map(|&id| Some((id, self.owed(id)?)))
            .unwrap_or_else(|| unreachable!("a run that owes nothing is an evaluation"))
    }

    /// Whether the run was asked for `id`; `false` for an id the document
    /// lacks.
    fn asked(&self, id: RecipeNodeId) -> bool {
        let of = &self.0.of;
        of.upstream.contains_key(&id)
    }

    /// **What stands for the node** ([`Evaluation::stand`]), or why
    /// nothing does yet.
    ///
    /// # Errors
    ///
    /// [`NotStanding`]: the node is owed, or it settled without a value,
    /// or a run of some readers alone ([`super::evaluate_reads`]) was not
    /// asked for it.
    pub fn stand(&self, id: RecipeNodeId) -> Result<Stand<'_, T>, NotStanding> {
        if let Some(owed) = self.owed(id) {
            return Err(NotStanding::Owed { node: id, owed });
        }
        stand_in(self.0.nodes.get(&id).map(|r| &**r), id, || {
            if self.0.of.order.contains(&id) {
                NodeStanding::NotAsked { node: id }
            } else {
                NodeStanding::NotInDocument { node: id }
            }
        })
        .map_err(NotStanding::Settled)
    }

    /// **`readers` and what they read, as an evaluation of those alone**,
    /// once they have all settled: what a door that reads some nodes
    /// takes.
    ///
    /// # Errors
    ///
    /// The first reader that is owed, and why.
    pub fn reads(
        &self,
        readers: &[RecipeNodeId],
    ) -> Result<ReadEvaluation<T>, (RecipeNodeId, Owed)> {
        if let Some(owed) = (readers.iter()).find_map(|&id| Some((id, self.owed(id)?))) {
            return Err(owed);
        }
        let run = &*self.0;
        let mut nodes = Settled::new();
        let mut next = readers.to_vec();
        while let Some(id) = next.pop() {
            if let Some(result) = run.nodes.get(&id)
                && nodes.insert(id, Arc::clone(result)).is_none()
            {
                next.extend(run.of.upstream.get(&id).into_iter().flatten());
            }
        }
        let written = (run.written.iter())
            .filter(|(id, _)| nodes.contains_key(id))
            .map(|(&id, loops)| (id, Arc::clone(loops)))
            .collect();
        Ok(ReadEvaluation(run.evaluation(nodes, written), None))
    }

    /// **The nodes that settled, as an evaluation of a document that
    /// holds no others**: for a gesture that asks where a copy stands and
    /// refuses where it stands nowhere. No reader outside the crate is
    /// handed one, since nothing in it says that the document held more.
    pub(crate) fn settled_alone(&self) -> Evaluation<T> {
        let run = &*self.0;
        let mut whole = run.evaluation(run.nodes.clone(), run.written.clone());
        whole.order.retain(|id| run.nodes.contains_key(id));
        whole
    }

    /// **Every node that has settled, and what stands for it**, as a run
    /// that was asked for those alone ([`Self::reads`]): what speaks a
    /// refusal about one, or reads a name it carries.
    #[must_use]
    pub fn reads_settled(&self) -> ReadEvaluation<T> {
        let run = &*self.0;
        ReadEvaluation(run.evaluation(run.nodes.clone(), run.written.clone()), None)
    }

    /// The operation and the port the run read `var` at
    /// ([`Evaluation::read_port`]).
    pub(crate) fn read_port(&self, var: crate::VarId) -> Option<(RecipeNodeId, u8)> {
        let of = &*self.0.of;
        (of.reads.get(&var))
            .or_else(|| of.sourced.get(&var))
            .copied()
    }

    /// **Why the run stopped**, `None` while it goes on.
    #[must_use]
    pub fn halted(&self) -> Option<Halted> {
        self.0.halted
    }

    /// The token the run carries ([`super::EvalOptions::epoch`]).
    #[must_use]
    pub fn epoch(&self) -> Epoch {
        self.0.of.epoch
    }

    /// The document the run is of.
    #[must_use]
    pub fn document(&self) -> crate::ident::DocumentId {
        self.0.of.document
    }

    /// The document's nodes, in the order [`Evaluation::order`] gives.
    #[must_use]
    pub fn order(&self) -> &[RecipeNodeId] {
        &self.0.of.order
    }

    /// The prior this run was handed and took nothing from
    /// ([`Evaluation::prior_refused`]).
    #[must_use]
    pub fn prior_refused(&self) -> Option<PriorRefusal> {
        self.0.of.prior_refused
    }

    /// How many nodes ran their op so far ([`Evaluation::recomputed`]).
    #[must_use]
    pub fn recomputed(&self) -> usize {
        self.0.recomputed
    }

    /// How many nodes were served from the prior so far
    /// ([`Evaluation::reused`]).
    #[must_use]
    pub fn reused(&self) -> usize {
        self.0.reused
    }

    /// How many referenced documents the run evaluated
    /// ([`Evaluation::part_evaluations`]).
    #[must_use]
    pub fn part_evaluations(&self) -> usize {
        self.0.built.values().map(Vec::len).sum()
    }

    /// The least work factor at which every answer it holds so far would
    /// have been given ([`Evaluation::work_need`]).
    #[must_use]
    pub fn work_need(&self) -> geom_core::WorkNeed {
        super::need_of(&self.0.nodes)
    }

    /// **What stands for each node that settled**, by id
    /// ([`Evaluation::stands`]).
    pub fn stands(
        &self,
    ) -> impl Iterator<Item = (RecipeNodeId, Result<Stand<'_, T>, NodeStanding>)> + '_ {
        super::stands_of(&self.0.nodes)
    }

    /// The results settled so far.
    pub(super) fn settled(&self) -> &Settled<T> {
        &self.0.nodes
    }

    /// A run about to start: `nodes` settled before its first step, and
    /// the charges of its parts known.
    pub(super) fn start(of: Of<T>, nodes: Settled<T>, parts: Carried<T>) -> Self {
        Self(Arc::new(Progress {
            of: Arc::new(of),
            nodes,
            written: BTreeMap::new(),
            running: BTreeMap::new(),
            started: 0,
            halted: None,
            recomputed: 0,
            reused: 0,
            built: BTreeMap::new(),
            parts: Arc::new(parts),
            unreached: None,
        }))
    }

    fn progress(&mut self) -> &mut Progress<T> {
        Arc::make_mut(&mut self.0)
    }

    pub(super) fn runs(&mut self, ids: impl IntoIterator<Item = RecipeNodeId>) {
        self.progress().starts(ids);
    }

    /// `ids`' part is built, by the step at `place`: `row` where the next
    /// run may take it.
    pub(super) fn entered(
        &mut self,
        ids: &[RecipeNodeId],
        place: usize,
        built: Built,
        row: Option<super::parts::Row<T>>,
    ) {
        let run = self.progress();
        for id in ids {
            run.running.remove(id);
        }
        run.built.insert(place, built);
        if let Some(row) = row {
            Arc::make_mut(&mut run.parts).carry(row);
        }
    }

    /// `id` settles as `result`, served from the memo or run.
    pub(super) fn settles(
        &mut self,
        id: RecipeNodeId,
        result: Arc<NodeResult<T>>,
        served: bool,
        written: Option<Arc<WrittenLoops>>,
    ) {
        let run = self.progress();
        run.running.remove(&id);
        if !matches!(*result, NodeResult::Poisoned { .. }) {
            *(if served {
                &mut run.reused
            } else {
                &mut run.recomputed
            }) += 1;
        }
        run.written.extend(written.map(|loops| (id, loops)));
        run.nodes.insert(id, result);
    }

    /// `ids` wait for a step of another run: one that makes what they are
    /// owed, so that they are being worked out, or else one that has to end
    /// before they start.
    pub(super) fn waits(&mut self, ids: &[RecipeNodeId], on: super::kept::Working) {
        let run = self.progress();
        match on {
            super::kept::Working::OnIt => run.starts(ids.iter().copied()),
            super::kept::Working::OnOthers => {
                for id in ids {
                    run.running.remove(id);
                }
            }
        }
    }

    /// `id` was stopped inside its step.
    pub(super) fn abandons(&mut self, id: RecipeNodeId) {
        self.progress().running.remove(&id);
    }

    pub(super) fn halts(&mut self, why: Halted) {
        self.progress().halted.get_or_insert(why);
    }

    /// The run at its end: whole, its appearance told by `appearance`, or
    /// stopped, over what `prior` left. A run stopped once nothing was
    /// owed any more is whole. One over its budget never is: that is said of
    /// the document, and so not by what a memo happened to hold.
    pub(super) fn ends(
        mut self,
        prior: Option<Left<'_, T>>,
        appearance: impl FnOnce(&[RecipeNodeId], &Settled<T>) -> AppearanceResolution,
    ) -> Ran<T> {
        if self.0.halted.is_none()
            && let Some((why, _)) = self.0.of.exhausted
        {
            self.halts(why);
        }
        let run = &*self.0;
        let owes = (run.of.upstream.keys()).any(|id| !run.nodes.contains_key(id));
        if run.halted.is_some() && (owes || run.of.exhausted.is_some()) {
            let run = self.progress();
            // What waited for a step of another run waits no more.
            run.running.clear();
            run.unreached = prior
                .and_then(|prior| prior.unreached_by(&run.nodes, &run.parts))
                .map(Arc::new);
            return Err(self);
        }
        let run = self.progress();
        let (nodes, written) = (
            std::mem::take(&mut run.nodes),
            std::mem::take(&mut run.written),
        );
        let appearance = appearance(&run.of.order, &nodes);
        let mut ev = run.evaluation(nodes, written);
        ev.appearance = appearance;
        Ok(ev)
    }
}

impl<T: topo::AtRestPolicy + Decide> Progress<T> {
    /// `ids` run from here on; one that runs already keeps its turn.
    fn starts(&mut self, ids: impl IntoIterator<Item = RecipeNodeId>) {
        for id in ids {
            self.running.entry(id).or_insert(self.started);
            self.started += 1;
        }
    }

    /// An evaluation of `nodes`, which hold all they read; no appearance
    /// resolved.
    fn evaluation(
        &self,
        nodes: Settled<T>,
        written: BTreeMap<RecipeNodeId, Arc<WrittenLoops>>,
    ) -> Evaluation<T> {
        let of = &*self.of;
        let parts_sym: Built = self.built.values().flatten().cloned().collect();
        let unfinished = (nodes.iter())
            .filter(|(id, _)| of.unread.contains(id))
            .filter(|(_, result)| match (result.value(), result.error()) {
                (Some(value), _) => value.payload.is_empty_outline(),
                (None, refused) => refused.is_some_and(|e| e.kind.is_unfinished()),
            })
            .map(|(&id, _)| id)
            .collect();
        Evaluation {
            epoch: of.epoch,
            document: of.document,
            pin: None,
            tolerance: of.tolerance,
            lane: of.lane.clone(),
            boolean_sweep: of.boolean_sweep,
            allowance: of.allowance,
            whole_refusal: false,
            prior_refused: of.prior_refused,
            order: of.order.clone(),
            nodes,
            written,
            unfinished,
            recomputed: self.recomputed,
            reused: self.reused,
            part_evaluations: parts_sym.len(),
            appearance: AppearanceResolution::default(),
            env: of.env.clone(),
            reads: Arc::clone(&of.reads),
            sourced: Arc::clone(&of.sourced),
            spaces: Arc::clone(&of.spaces),
            parts_sym,
            sym_table: of.sym_table,
            parts: Arc::clone(&self.parts),
            rebuild: of.rebuild.clone(),
            resolver: (of.resolver.as_ref())
                .map(|held| std::panic::AssertUnwindSafe(Arc::clone(held))),
        }
    }
}

/// **The rest of a stopped run's memo**: what the runs before it left
/// that it did not reach, and the part rows of them all. A run the next
/// edit stops answers for some nodes alone, and the next run may read a
/// node as the stopped one did (the edit was elsewhere), or as the last
/// completed one did (the edit was undone), so both are offered and the
/// node's own keys choose.
///
/// It is the memo's alone: no reader of the run sees it, whose nodes are
/// the ones it reached.
///
/// **It holds the results of nodes deleted since**, until a run
/// completes: undoing the deletion before then finds them. So it is
/// bounded by the distinct nodes of the documents run since the last
/// completed one, and not by how many runs stopped, each node holding
/// its newest result and the completed run's.
#[derive(Debug)]
pub(super) struct Unreached<T: topo::AtRestPolicy + Decide> {
    /// The newest result of each node the run did not reach, of the runs
    /// that stopped since one completed.
    stopped: Settled<T>,
    /// The results of the last run that completed, or, where none has, of
    /// the first run.
    completed: Arc<Settled<T>>,
    parts: Carried<T>,
}

/// **An earlier run a run may take results from**: a finished one
/// ([`Evaluation`]), one that has not finished ([`Underway`]), or one of
/// some readers alone ([`ReadEvaluation`]).
pub trait PriorRun<T: topo::AtRestPolicy + Decide>: sealed::Leaves<T> {}

impl<T: topo::AtRestPolicy + Decide> PriorRun<T> for Evaluation<T> {}
impl<T: topo::AtRestPolicy + Decide> PriorRun<T> for Underway<T> {}
impl<T: topo::AtRestPolicy + Decide> PriorRun<T> for ReadEvaluation<T> {}

pub(super) mod sealed {
    use geom_core::Decide;

    /// What a run leaves for the next ([`super::Left`]).
    pub trait Leaves<T: topo::AtRestPolicy + Decide> {
        /// What this one leaves.
        #[doc(hidden)]
        fn left(&self) -> super::Left<'_, T>;
    }
}

/// What `run` leaves for the next.
pub(super) fn left<T: topo::AtRestPolicy + Decide>(run: &dyn PriorRun<T>) -> Left<'_, T> {
    run.left()
}

/// **What a run leaves for the next run's memo.**
pub struct Left<'a, T: topo::AtRestPolicy + Decide> {
    pub(super) seat: PriorSeat,
    nodes: &'a Settled<T>,
    parts: &'a Carried<T>,
    unreached: Option<&'a Unreached<T>>,
    pub(super) rebuild: Option<&'a Ran<f64>>,
}

impl<T: topo::AtRestPolicy + Decide> sealed::Leaves<T> for Evaluation<T> {
    fn left(&self) -> Left<'_, T> {
        Left {
            seat: PriorSeat {
                document: self.document,
                #[cfg(any(test, feature = "test-support"))]
                twist: self.lane.twist,
                symbols: self.lane.symbols,
                boolean_sweep: self.boolean_sweep,
                refused_at: None,
                table: self.sym_table,
            },
            nodes: &self.nodes,
            parts: &self.parts,
            unreached: None,
            rebuild: self.rebuild.as_deref(),
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> sealed::Leaves<T> for ReadEvaluation<T> {
    fn left(&self) -> Left<'_, T> {
        Left {
            unreached: self.1.as_deref(),
            ..self.0.left()
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> sealed::Leaves<T> for Underway<T> {
    fn left(&self) -> Left<'_, T> {
        let run = &*self.0;
        Left {
            seat: PriorSeat {
                document: run.of.document,
                #[cfg(any(test, feature = "test-support"))]
                twist: run.of.lane.twist,
                symbols: run.of.lane.symbols,
                boolean_sweep: run.of.boolean_sweep,
                refused_at: None,
                table: run.of.sym_table,
            },
            nodes: &run.nodes,
            parts: &run.parts,
            unreached: run.unreached.as_deref(),
            rebuild: run.of.rebuild.as_deref(),
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> Clone for Left<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: topo::AtRestPolicy + Decide> Copy for Left<'_, T> {}

impl<'a, T: topo::AtRestPolicy + Decide> Left<'a, T> {
    /// **The node's results as the next run's memo holds them**, newest
    /// first: the run's own, and where it stopped short, those of the
    /// runs before it ([`Unreached`]). Each is served at its own keys.
    pub(super) fn remembered(self, id: RecipeNodeId) -> impl Iterator<Item = &'a NodeResult<T>> {
        let before = self.unreached;
        (self.nodes.get(&id))
            .or_else(|| before?.stopped.get(&id))
            .into_iter()
            .chain(before.and_then(|before| before.completed.get(&id)))
            .map(|result| &**result)
    }

    /// The part rows its remembered results were built over.
    pub(super) fn parts(self) -> &'a Carried<T> {
        self.unreached
            .map_or(self.parts, |unreached| &unreached.parts)
    }

    /// **What a run that stopped at `nodes` leaves of this, its prior**:
    /// `None` where the two hold different builds of one part, since an
    /// instance's keys name its part by reference alone and a row could
    /// then answer for a value built over the other.
    pub(super) fn unreached_by(
        self,
        nodes: &Settled<T>,
        parts: &Carried<T>,
    ) -> Option<Unreached<T>> {
        let parts = parts.beside(self.parts())?;
        let Some(before) = self.unreached else {
            return Some(Unreached {
                stopped: Settled::new(),
                completed: Arc::new(self.nodes.clone()),
                parts,
            });
        };
        Some(Unreached {
            stopped: (before.stopped.iter().chain(self.nodes))
                .filter(|(id, _)| !nodes.contains_key(id))
                .map(|(&id, result)| (id, Arc::clone(result)))
                .collect(),
            completed: Arc::clone(&before.completed),
            parts,
        })
    }
}
