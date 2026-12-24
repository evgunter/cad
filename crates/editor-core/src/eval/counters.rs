//! **What the evaluator built, counted on this thread** ([`EvalCounters`]):
//! a run's steps count on the thread that asked for the run, whichever
//! thread each ran on ([`aside`]).
//!
//! `cfg(debug_assertions)`-gated, as `crate::product::gathers_on_this_thread`
//! is and for the same reason: this workspace's release profile keeps
//! debug assertions, so every build this repo produces carries the
//! counter. A caller reads a DIFFERENCE across the evaluation it asks
//! about; the absolute values mean nothing.

#[cfg(debug_assertions)]
thread_local! {
    static RIGID_MAPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static JUDGEMENTS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static EVALUATIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static NODES_RUN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static RUN_COPIES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static SEATS_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// One body the evaluator mapped by a rigid motion into another frame
/// ([`super::Framed`]'s reads through `relative`).
pub(crate) fn rigid_map() {
    #[cfg(debug_assertions)]
    RIGID_MAPS.with(|n| n.set(n.get().saturating_add(1)));
}

/// `n` pairwise judgements a union or an intersect ran over its
/// members.
pub(crate) fn judgements(n: usize) {
    #[cfg(debug_assertions)]
    JUDGEMENTS.with(|c| c.set(c.get().saturating_add(n as u64)));
    #[cfg(not(debug_assertions))]
    let _ = n;
}

/// One run of [`crate::evaluate`] or [`crate::eval::evaluate_reads`].
pub(crate) fn evaluation() {
    #[cfg(debug_assertions)]
    EVALUATIONS.with(|n| n.set(n.get().saturating_add(1)));
}

/// One node a run evaluated rather than took from its memo.
pub(crate) fn node_run() {
    #[cfg(debug_assertions)]
    NODES_RUN.with(|n| n.set(n.get().saturating_add(1)));
}

/// One run in progress copied, so that whoever took it keeps it as it was
/// ([`super::RunWatch::look`]).
pub(crate) fn run_copy() {
    #[cfg(debug_assertions)]
    RUN_COPIES.with(|n| n.set(n.get().saturating_add(1)));
}

/// One node's operand seats read off a document
/// ([`crate::Doc::operand_reads`]).
pub(crate) fn seats_read() {
    #[cfg(debug_assertions)]
    SEATS_READ.with(|n| n.set(n.get().saturating_add(1)));
}

/// **The evaluator's builds on this thread so far.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EvalCounters {
    /// Bodies mapped by a rigid motion: an operand read into another's
    /// frame. A copy maps none: it shares its source's body.
    pub rigid_maps: u64,
    /// Pairwise judgements of a union's or an intersect's members. A
    /// pair certified apart is not judged.
    pub judgements: u64,
    /// Runs of [`crate::evaluate`], each over a whole document, and of
    /// [`crate::eval::evaluate_reads`], each over what its readers read.
    pub evaluations: u64,
    /// Nodes evaluated rather than taken from a memo, in every
    /// evaluation this thread ran: one of its own, the `f64` rebuild
    /// beside it, and a part's.
    pub nodes_run: u64,
    /// Copies of a run in progress, each as long as the run's list of
    /// results: one for each state that somebody took and kept.
    pub run_copies: u64,
    /// Nodes whose operand seats were read off a document
    /// ([`crate::Doc::operand_reads`]), by a run or by anything else: a run
    /// that asks of each node who reads it, and walks the document for each
    /// answer, shows here.
    pub seats_read: u64,
}

impl EvalCounters {
    /// The counts on this thread now.
    #[cfg(debug_assertions)]
    #[must_use]
    pub fn on_this_thread() -> Self {
        Self {
            rigid_maps: RIGID_MAPS.with(std::cell::Cell::get),
            judgements: JUDGEMENTS.with(std::cell::Cell::get),
            evaluations: EVALUATIONS.with(std::cell::Cell::get),
            nodes_run: NODES_RUN.with(std::cell::Cell::get),
            run_copies: RUN_COPIES.with(std::cell::Cell::get),
            seats_read: SEATS_READ.with(std::cell::Cell::get),
        }
    }

    /// These as this thread's counts.
    #[cfg(debug_assertions)]
    fn set(self) {
        RIGID_MAPS.with(|n| n.set(self.rigid_maps));
        JUDGEMENTS.with(|n| n.set(self.judgements));
        EVALUATIONS.with(|n| n.set(self.evaluations));
        NODES_RUN.with(|n| n.set(self.nodes_run));
        RUN_COPIES.with(|n| n.set(self.run_copies));
        SEATS_READ.with(|n| n.set(self.seats_read));
    }

    /// What `self` counted since `before`.
    #[must_use]
    pub fn since(self, before: Self) -> Self {
        Self {
            rigid_maps: self.rigid_maps - before.rigid_maps,
            judgements: self.judgements - before.judgements,
            evaluations: self.evaluations - before.evaluations,
            nodes_run: self.nodes_run - before.nodes_run,
            run_copies: self.run_copies - before.run_copies,
            seats_read: self.seats_read - before.seats_read,
        }
    }
}

/// `work`, and what it counted, which is taken off this thread's counts:
/// a step whose run is on another thread hands its counts back to it
/// ([`count`]).
pub(crate) fn aside<R>(work: impl FnOnce() -> R) -> (R, EvalCounters) {
    #[cfg(debug_assertions)]
    {
        let before = EvalCounters::on_this_thread();
        let out = work();
        let counted = EvalCounters::on_this_thread().since(before);
        before.set();
        (out, counted)
    }
    #[cfg(not(debug_assertions))]
    (work(), EvalCounters::default())
}

/// `counted`, on this thread's counts.
pub(crate) fn count(counted: EvalCounters) {
    #[cfg(debug_assertions)]
    {
        let now = EvalCounters::on_this_thread();
        EvalCounters {
            rigid_maps: now.rigid_maps.saturating_add(counted.rigid_maps),
            judgements: now.judgements.saturating_add(counted.judgements),
            evaluations: now.evaluations.saturating_add(counted.evaluations),
            nodes_run: now.nodes_run.saturating_add(counted.nodes_run),
            run_copies: now.run_copies.saturating_add(counted.run_copies),
            seats_read: now.seats_read.saturating_add(counted.seats_read),
        }
        .set();
    }
    #[cfg(not(debug_assertions))]
    let _ = counted;
}
