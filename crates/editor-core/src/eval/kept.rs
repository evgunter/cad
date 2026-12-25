//! **What a document's runs hand on** ([`Kept`]): each node's results by
//! their keys, held past the run that made them, and what of each node is
//! being worked out, whichever run started it.
//!
//! **A result is worked out once, and a node by two steps at most.** A run
//! that asks for a result is handed it where it is held, and waits where it
//! is being worked out. Where it is neither, the run starts it, beside at
//! most one older version of the node ([`AT_ONCE`]). An operation cannot be
//! stopped part-way, so the newest version is not made to wait for an older
//! one that nobody wants; and with no limit, each edit of a drag would
//! leave one more running.
//!
//! **To wait is to step aside, never to block** ([`Asked::Wait`]). The
//! asker leaves a [`Wake`] and gives its thread back, and asks again once it
//! is woken. A step that blocked could be holding the thread that the
//! result needs.
//!
//! **What is held is bounded by size** ([`Kept::holding`]), and trimmed as
//! each run ends. Past the bound what only previews used goes first, then
//! what the oldest committed run used. Two things never go, however large:
//! what the newest run used, and what the last committed run that finished
//! before it used, which is where an undo goes.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How many versions of one node are worked out at once: the newest, and one
/// that it replaced.
const AT_ONCE: usize = 2;

/// **Whether a run is of a state that a person can go back to**: what a
/// store of results keeps longest ([`super::KeptResults`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOf {
    /// One that the history holds.
    Committed,
    /// One on the way to another, as in a drag.
    Preview,
}

/// **What a run that waits leaves behind**: called when the node it waits
/// for has ended, or one of its versions, with no lock of the store held.
pub(crate) trait Wake: Send + Sync {
    /// It is worth asking again.
    fn wake(&self);
}

/// **How to weigh a result**: each thing it holds, by an address that the
/// results sharing it agree on, and its size. What several results share is
/// counted once.
pub(crate) type Weigh<V> = fn(&V) -> Vec<(usize, usize)>;

/// The wake of who waits for nothing.
pub(crate) struct Nobody;

impl Wake for Nobody {
    fn wake(&self) {}
}

struct Version<K, V> {
    key: Arc<K>,
    value: Arc<V>,
    holds: Vec<(usize, usize)>,
    /// The last run that used it.
    used: u64,
    /// The last committed run that did.
    committed: Option<u64>,
}

struct Node<K, V> {
    /// The keys being worked out.
    working: Vec<Arc<K>>,
    held: Vec<Version<K, V>>,
    waiting: Vec<Arc<dyn Wake>>,
}

struct Store<N, K, V> {
    nodes: BTreeMap<N, Node<K, V>>,
    most: usize,
    /// The newest run, counted from one.
    newest: u64,
    /// The last committed run that finished before the newest began, and
    /// the last that finished.
    before: Option<u64>,
    finished: Option<u64>,
}

/// **The results of one document's nodes** (module docs): a handle, whose
/// clones share one store.
pub(crate) struct Kept<N, K, V> {
    store: Arc<Mutex<Store<N, K, V>>>,
    weigh: Weigh<V>,
}

impl<N, K, V> Clone for Kept<N, K, V> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            weigh: self.weigh,
        }
    }
}

/// **One run over the store**, which is trimmed as the run ends.
pub(crate) struct Run<N: Ord + Clone, K: Eq, V> {
    kept: Kept<N, K, V>,
    at: u64,
    state: RunOf,
}

/// What a run is told of a result it asks for.
pub(crate) enum Asked<N: Ord + Clone, K: Eq, V> {
    /// It is held.
    Held(Arc<V>),
    /// The asker works it out.
    Start(Claim<N, K, V>),
    /// The result is being worked out, or as many older versions of the
    /// node as may be: the asker is woken when one ends, and asks again.
    Wait(Working),
}

/// What an asker that waits is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Working {
    /// The very result it asked for.
    OnIt,
    /// Older versions of the node, one of which has to end first.
    OnOthers,
}

/// **A node being worked out.** Dropped with nothing published (a step
/// that stopped or panicked), it leaves its place free, and whoever waits
/// asks again.
pub(crate) struct Claim<N: Ord + Clone, K: Eq, V> {
    kept: Kept<N, K, V>,
    node: N,
    key: Arc<K>,
    at: u64,
    state: RunOf,
}

impl<N: Ord + Clone, K: Eq, V> Kept<N, K, V> {
    /// An empty store that holds `most`, as `weigh` weighs it, besides what
    /// never goes.
    pub(crate) fn holding(most: usize, weigh: Weigh<V>) -> Self {
        Self {
            store: Arc::new(Mutex::new(Store {
                nodes: BTreeMap::new(),
                most,
                newest: 0,
                before: None,
                finished: None,
            })),
            weigh,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Store<N, K, V>> {
        // Each write below is whole before the lock is let go.
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a run, which is from now on the newest.
    pub(crate) fn run(&self, state: RunOf) -> Run<N, K, V> {
        let mut store = self.lock();
        store.newest += 1;
        store.before = store.finished;
        Run {
            kept: self.clone(),
            at: store.newest,
            state,
        }
    }

    /// How much is held.
    pub(crate) fn held(&self) -> usize {
        self.lock().holds().values().map(|&(size, _)| size).sum()
    }
}

impl<N: Ord, K, V> Store<N, K, V> {
    /// What is held, each thing with its size and how many hold it.
    fn holds(&self) -> BTreeMap<usize, (usize, usize)> {
        let mut all: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        for version in self.nodes.values().flat_map(|node| &node.held) {
            for &(at, size) in &version.holds {
                all.entry(at).or_insert((size, 0)).1 += 1;
            }
        }
        all
    }

    /// Drops what goes first until the rest is within the bound, or is what
    /// never goes.
    fn trim(&mut self) {
        let mut all = self.holds();
        let mut size: usize = all.values().map(|&(size, _)| size).sum();
        if size <= self.most {
            return;
        }
        let (newest, before) = (self.newest, self.before);
        // What a preview alone used sorts before what a committed run did.
        let mut going: Vec<(Option<u64>, u64, &[(usize, usize)])> = (self.nodes.values())
            .flat_map(|node| &node.held)
            .filter(|v| !v.stays(newest, before))
            .map(|v| (v.committed, v.used, &*v.holds))
            .collect();
        going.sort_unstable();
        // Whole runs go: what one run used is used together.
        let mut past = None;
        for (committed, used, holds) in going {
            if size <= self.most && past != Some((committed, used)) {
                break;
            }
            for (at, _) in holds {
                if let Some((of, holders)) = all.get_mut(at) {
                    *holders -= 1;
                    if *holders == 0 {
                        size -= *of;
                    }
                }
            }
            past = Some((committed, used));
        }
        let Some(past) = past else { return };
        for node in self.nodes.values_mut() {
            node.held
                .retain(|v| v.stays(newest, before) || (v.committed, v.used) > past);
        }
        self.nodes
            .retain(|_, node| !node.held.is_empty() || !node.working.is_empty());
    }
}

impl<K: Eq, V> Node<K, V> {
    fn empty() -> Self {
        Self {
            working: Vec::new(),
            held: Vec::new(),
            waiting: Vec::new(),
        }
    }

    /// The result under `key` that `serves`, used by the run `at`.
    fn serve(
        &mut self,
        key: &K,
        serves: impl Fn(&V) -> bool,
        (at, state): (u64, RunOf),
    ) -> Option<Arc<V>> {
        let version = (self.held.iter_mut())
            .find(|version| *version.key == *key && serves(&version.value))?;
        version.use_by(at, state);
        Some(Arc::clone(&version.value))
    }
}

impl<K, V> Version<K, V> {
    /// Whether it never goes.
    fn stays(&self, newest: u64, before: Option<u64>) -> bool {
        self.used == newest || (before.is_some() && self.committed >= before)
    }

    fn use_by(&mut self, at: u64, state: RunOf) {
        self.used = self.used.max(at);
        if state == RunOf::Committed {
            self.committed = self.committed.max(Some(at));
        }
    }
}

impl<N: Ord + Clone, K: Eq, V> Run<N, K, V> {
    /// **`node`'s result under `key`**, the step to work it out, or word to
    /// wait, `wake` being called when it is worth asking again.
    ///
    /// `serves` holds a result to what the key leaves out: one it refuses
    /// is none here, and is worked out for this run beside it.
    pub(crate) fn ask(
        &self,
        node: &N,
        key: K,
        serves: impl Fn(&V) -> bool,
        wake: &Arc<dyn Wake>,
    ) -> Asked<N, K, V> {
        let mut store = self.kept.lock();
        let slot = store.nodes.entry(node.clone()).or_insert_with(Node::empty);
        if let Some(value) = slot.serve(&key, serves, (self.at, self.state)) {
            return Asked::Held(value);
        }
        let on_it = slot.working.iter().any(|of| **of == key);
        if on_it || slot.working.len() >= AT_ONCE {
            slot.waiting.push(Arc::clone(wake));
            return Asked::Wait(if on_it {
                Working::OnIt
            } else {
                Working::OnOthers
            });
        }
        let key = Arc::new(key);
        slot.working.push(Arc::clone(&key));
        Asked::Start(Claim {
            kept: self.kept.clone(),
            node: node.clone(),
            key,
            at: self.at,
            state: self.state,
        })
    }
}

impl<N: Ord + Clone, K: Eq, V> Run<N, K, V> {
    /// **`node`'s result under `key`, or `made`, held from now on**: for
    /// what takes no time to make, and so is never waited for.
    pub(crate) fn or_hold(&self, node: &N, key: K, made: impl FnOnce() -> V) -> Arc<V> {
        let mut store = self.kept.lock();
        let slot = store.nodes.entry(node.clone()).or_insert_with(Node::empty);
        if let Some(value) = slot.serve(&key, |_| true, (self.at, self.state)) {
            return value;
        }
        let value = Arc::new(made());
        slot.held.push(Version {
            key: Arc::new(key),
            holds: (self.kept.weigh)(&value),
            value: Arc::clone(&value),
            used: self.at,
            committed: (self.state == RunOf::Committed).then_some(self.at),
        });
        value
    }

    /// The run finished, with nothing left out.
    pub(crate) fn finish(self) {
        let mut store = self.kept.lock();
        if self.state == RunOf::Committed {
            store.finished = store.finished.max(Some(self.at));
        }
        // The run's own drop trims.
    }
}

impl<N: Ord + Clone, K: Eq, V> Drop for Run<N, K, V> {
    fn drop(&mut self) {
        self.kept.lock().trim();
    }
}

impl<N: Ord + Clone, K: Eq, V> Claim<N, K, V> {
    /// Holds `value`, which the step made, and wakes who waits.
    pub(crate) fn publish(self, value: Arc<V>) {
        let holds = (self.kept.weigh)(&value);
        let mut store = self.kept.lock();
        if let Some(slot) = store.nodes.get_mut(&self.node) {
            slot.held.push(Version {
                key: Arc::clone(&self.key),
                value,
                holds,
                used: self.at,
                committed: (self.state == RunOf::Committed).then_some(self.at),
            });
        }
        // The claim's own drop frees its place and wakes who waits.
    }
}

impl<N: Ord + Clone, K: Eq, V> Drop for Claim<N, K, V> {
    fn drop(&mut self) {
        let waiting = {
            let mut store = self.kept.lock();
            let Some(slot) = store.nodes.get_mut(&self.node) else {
                return;
            };
            slot.working.retain(|key| !Arc::ptr_eq(key, &self.key));
            std::mem::take(&mut slot.waiting)
        };
        for wake in waiting {
            wake.wake();
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Counts its calls.
    #[derive(Default)]
    struct Woken(AtomicUsize);

    impl Wake for Woken {
        fn wake(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    type Store = Kept<&'static str, u32, usize>;

    /// A store whose results weigh what they say.
    fn holding(most: usize) -> Store {
        Kept::holding(most, |size| {
            vec![(std::ptr::from_ref(size) as usize, *size)]
        })
    }

    fn nobody() -> Arc<dyn Wake> {
        Arc::new(Woken::default())
    }

    /// `run` is served `node` under `key`, or makes it at `size`; whether
    /// it made it.
    fn makes(
        run: &Run<&'static str, u32, usize>,
        node: &'static str,
        key: u32,
        size: usize,
    ) -> bool {
        match run.ask(&node, key, |_| true, &nobody()) {
            Asked::Held(_) => false,
            Asked::Start(claim) => {
                claim.publish(Arc::new(size));
                true
            }
            Asked::Wait(_) => panic!("nothing else is being worked out"),
        }
    }

    /// **A node being worked out is adopted, and not started again**: the
    /// next run waits, is woken once, and is handed the first one's result.
    #[test]
    fn a_result_being_worked_out_is_taken_when_it_comes() {
        let kept = holding(10);
        let first = kept.run(RunOf::Committed);
        let Asked::Start(claim) = first.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let next = kept.run(RunOf::Committed);
        let woken = Arc::new(Woken::default());
        let wake: Arc<dyn Wake> = Arc::clone(&woken) as _;
        assert!(matches!(
            next.ask(&"cut", 1, |_| true, &wake),
            Asked::Wait(_)
        ));
        assert_eq!(woken.0.load(Ordering::Relaxed), 0);
        claim.publish(Arc::new(3));
        assert_eq!(woken.0.load(Ordering::Relaxed), 1);
        assert!(matches!(next.ask(&"cut", 1, |_| true, &wake), Asked::Held(v) if *v == 3));
    }

    /// **Ten edits to what a slow node reads start it three times**: the
    /// first, the second beside it, and the last once either ends. Red if a
    /// version waits for one older alone, or starts beside two.
    #[test]
    fn ten_versions_of_a_node_start_three() {
        let kept = holding(100);
        let mut claims = Vec::new();
        for key in 0..10 {
            let run = kept.run(RunOf::Preview);
            if let Asked::Start(claim) = run.ask(&"cut", key, |_| true, &nobody()) {
                claims.push((key, claim));
            }
        }
        let started: Vec<u32> = claims.iter().map(|(key, _)| *key).collect();
        assert_eq!(started, [0, 1]);
        let last = kept.run(RunOf::Preview);
        assert!(matches!(
            last.ask(&"cut", 9, |_| true, &nobody()),
            Asked::Wait(_)
        ));
        // The later of the two ends first, and the last starts beside the other.
        claims.pop();
        assert!(makes(&last, "cut", 9, 1));
        assert!(matches!(
            last.ask(&"cut", 0, |_| true, &nobody()),
            Asked::Wait(_)
        ));
    }

    /// A step that ends with nothing frees its node, and wakes who waits.
    #[test]
    fn a_claim_let_go_is_asked_for_again() {
        let kept = holding(10);
        let run = kept.run(RunOf::Committed);
        let claim = run.ask(&"cut", 1, |_| true, &nobody());
        assert!(matches!(claim, Asked::Start(_)));
        let woken = Arc::new(Woken::default());
        let wake: Arc<dyn Wake> = Arc::clone(&woken) as _;
        assert!(matches!(
            run.ask(&"cut", 1, |_| true, &wake),
            Asked::Wait(_)
        ));
        drop(claim);
        assert_eq!(woken.0.load(Ordering::Relaxed), 1);
        assert!(makes(&run, "cut", 1, 1));
        assert_eq!(kept.held(), 1);
    }

    /// A run that makes or is served `cut` under `key` at `size`, and
    /// finishes; whether it made it.
    fn whole(kept: &Store, state: RunOf, key: u32, size: usize) -> bool {
        let run = kept.run(state);
        let made = makes(&run, "cut", key, size);
        run.finish();
        made
    }

    /// **An undo after a long drag finds the state before it**, though each
    /// step of the drag fills the store. Red if that state is not held to.
    #[test]
    fn a_drags_previews_go_before_the_state_it_began_from() {
        let kept = holding(5);
        assert!(whole(&kept, RunOf::Committed, 0, 3));
        for key in 1..50 {
            assert!(whole(&kept, RunOf::Preview, key, 3));
        }
        assert!(whole(&kept, RunOf::Committed, 50, 3));
        assert_eq!(kept.held(), 6);
        assert!(!whole(&kept, RunOf::Committed, 0, 3), "undone");
        assert!(!whole(&kept, RunOf::Committed, 50, 3), "redone");
    }

    /// Of committed states the oldest goes first, previews before any, and
    /// what every run used stays.
    #[test]
    fn the_oldest_committed_state_goes_first() {
        let kept = holding(7);
        for key in 0..5 {
            for (state, key) in [(RunOf::Committed, key), (RunOf::Preview, 100 + key)] {
                let run = kept.run(state);
                makes(&run, "stock", 0, 1);
                assert!(makes(&run, "cut", key, 2));
                run.finish();
            }
        }
        assert_eq!(kept.held(), 7);
        let run = kept.run(RunOf::Committed);
        assert!(!makes(&run, "stock", 0, 1));
        assert!(!makes(&run, "cut", 3, 2), "the fourth of five");
        assert!(makes(&run, "cut", 0, 2), "the first");
    }

    /// **Runs that were cut short do not push out the state before them**:
    /// each began, used little and ended.
    #[test]
    fn a_run_cut_short_is_no_state_to_go_back_to() {
        let kept = holding(1);
        assert!(whole(&kept, RunOf::Committed, 0, 100));
        for _ in 0..5 {
            drop(kept.run(RunOf::Committed));
        }
        assert!(!whole(&kept, RunOf::Committed, 0, 100));
    }

    /// **What the newest run used never goes**, however large, though an
    /// older run ends after it.
    #[test]
    fn what_stands_stays_whatever_it_weighs() {
        let kept = holding(1);
        let older = kept.run(RunOf::Preview);
        assert!(makes(&older, "other", 0, 100));
        let newest = kept.run(RunOf::Preview);
        assert!(makes(&newest, "cut", 0, 100) && makes(&newest, "copy", 0, 100));
        newest.finish();
        assert_eq!(kept.held(), 200, "the older run's alone went");
        drop(older);
        assert_eq!(kept.held(), 200);
    }

    /// What two results share is counted once, and goes with the later of
    /// them.
    #[test]
    fn what_results_share_is_counted_once() {
        let kept: Kept<&str, u32, usize> = Kept::holding(5, |&own| vec![(0, 4), (own, 1)]);
        let run = kept.run(RunOf::Committed);
        for (node, own) in [("body", 1), ("copy", 2), ("copy of it", 3)] {
            run.or_hold(&node, 0, || own);
        }
        run.finish();
        assert_eq!(kept.held(), 7);
        for key in 1..3 {
            let run = kept.run(RunOf::Committed);
            run.or_hold(&"copy", key, || 3 + usize::try_from(key).unwrap());
            run.finish();
        }
        assert_eq!(
            kept.held(),
            6,
            "the body's own part went, and what it shared stays"
        );
    }

    /// A result that does not serve is worked out again beside it, and each
    /// is served where it does.
    #[test]
    fn a_result_that_does_not_serve_is_made_again() {
        let kept = holding(100);
        let run = kept.run(RunOf::Committed);
        assert!(makes(&run, "copy", 0, 1));
        let Asked::Start(claim) = run.ask(&"copy", 0, |&v| v == 2, &nobody()) else {
            panic!("the one held does not serve")
        };
        claim.publish(Arc::new(2));
        for want in [1, 2] {
            let asked = run.ask(&"copy", 0, |&v| v == want, &nobody());
            assert!(matches!(asked, Asked::Held(v) if *v == want));
        }
    }

    /// **Review 10917 B. Committed runs that are cut short hold what they
    /// made outside the bound, for as long as no committed run finishes.**
    /// Each began, made one result and was given up, as the runs of edits
    /// that come faster than a slow document settles are. Their results
    /// read as "the last committed state before the newest", since
    /// `before` moves only when a committed run finishes, so none of them
    /// may go. Red at c684dac135: 600 held under a bound of 1, where what
    /// never goes is the newest run's and the last finished state's.
    #[test]
    fn review_b_runs_cut_short_are_within_the_bound() {
        let kept = holding(1);
        assert!(whole(&kept, RunOf::Committed, 0, 100));
        for key in 1..=5 {
            let run = kept.run(RunOf::Committed);
            assert!(makes(&run, "cut", key, 100));
            drop(run);
        }
        assert!(
            kept.held() <= 200,
            "{} held: the state that finished, the newest run's, and no more",
            kept.held()
        );
    }

    /// **Review 10917 B. An undo finds the state before the last commit,
    /// though a run began and ended between the commit and the undo** (a
    /// gesture that was begun and let go, a part's folder read again).
    /// That run moves `before` onto the state that is shown, and the state
    /// an undo goes to is then the oldest committed one, which goes first.
    /// Red at c684dac135.
    #[test]
    fn review_b_an_undo_after_a_run_that_changed_nothing_runs_nothing() {
        let kept = holding(1);
        assert!(whole(&kept, RunOf::Committed, 0, 100), "the state before");
        assert!(whole(&kept, RunOf::Committed, 1, 100), "the commit");
        assert!(!whole(&kept, RunOf::Committed, 1, 100), "the same again");
        assert!(!whole(&kept, RunOf::Committed, 0, 100), "undone");
    }

    /// **Review 10917 B. An undo finds its state though a run that was
    /// given up ends as the undo's run begins.** The undo's run is the
    /// newest and has asked for nothing yet, so the state it goes to is
    /// neither what the newest used nor the last committed before it.
    /// Red at c684dac135.
    #[test]
    fn review_b_a_run_that_ends_as_an_undo_begins_takes_nothing_from_it() {
        let kept = holding(1);
        assert!(whole(&kept, RunOf::Committed, 0, 100), "the state before");
        let given_up = kept.run(RunOf::Preview);
        assert!(whole(&kept, RunOf::Committed, 1, 100), "the commit");
        let undo = kept.run(RunOf::Committed);
        drop(given_up);
        assert!(!makes(&undo, "cut", 0, 100), "undone");
    }

    /// Review 10917 B, a measurement and no row: what the end of a run
    /// costs under the store's lock, with `nodes` held and `states` of ten
    /// changed nodes each beside them.
    #[test]
    #[ignore = "a measurement: run with --ignored --nocapture"]
    fn review_b_what_the_end_of_a_run_costs() {
        for (nodes, states) in [(10_u32, 8_u32), (400, 8), (3000, 8), (3000, 400)] {
            let kept: Kept<u32, u32, usize> = Kept::holding(usize::MAX, |&own| {
                (0..5).map(|k| (own * 8 + k, 1)).collect()
            });
            let mut own = 0;
            for state in 0..=states {
                let run = kept.run(RunOf::Preview);
                for node in 0..nodes {
                    let key = if node < 10 { state } else { 0 };
                    run.or_hold(&node, key, || {
                        own += 1;
                        own
                    });
                }
                run.finish();
            }
            let started = std::time::Instant::now();
            let rounds = 20;
            for _ in 0..rounds {
                let run = kept.run(RunOf::Preview);
                for node in 0..nodes {
                    run.or_hold(&node, 0, || unreachable!());
                }
                run.finish();
            }
            let each = started.elapsed() / rounds;
            let started = std::time::Instant::now();
            for _ in 0..rounds {
                drop(kept.run(RunOf::Preview));
            }
            let trim = started.elapsed() / rounds;
            println!(
                "{nodes} nodes, {states} states: a run of asks and its end {each:?}, its end alone {trim:?}"
            );
        }
    }
}
