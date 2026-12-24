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

/// Whether a run is of a state that a person can go back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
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

/// How to weigh a result: what it holds, in the store's units.
pub(crate) type Weigh<V> = fn(&V) -> usize;

struct Version<K, V> {
    key: Arc<K>,
    value: Arc<V>,
    size: usize,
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
    state: State,
}

/// What a run is told of a result it asks for.
pub(crate) enum Asked<N: Ord + Clone, K: Eq, V> {
    /// It is held.
    Held(Arc<V>),
    /// The asker works it out.
    Start(Claim<N, K, V>),
    /// The result is being worked out, or as many older versions of the
    /// node as may be: the asker is woken when one ends, and asks again.
    Wait,
}

/// **A node being worked out.** Dropped with nothing published (a step
/// that stopped or panicked), it leaves its place free, and whoever waits
/// asks again.
pub(crate) struct Claim<N: Ord + Clone, K: Eq, V> {
    kept: Kept<N, K, V>,
    node: N,
    key: Arc<K>,
    at: u64,
    state: State,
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
    pub(crate) fn run(&self, state: State) -> Run<N, K, V> {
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
        self.lock().size()
    }
}

impl<N: Ord, K, V> Store<N, K, V> {
    fn size(&self) -> usize {
        (self.nodes.values())
            .flat_map(|node| &node.held)
            .map(|version| version.size)
            .sum()
    }

    /// Drops what goes first until the rest is within the bound, or is what
    /// never goes.
    fn trim(&mut self) {
        let mut size = self.size();
        if size <= self.most {
            return;
        }
        let (newest, before) = (self.newest, self.before);
        // What a preview alone used sorts before what a committed run did.
        let mut going: Vec<(Option<u64>, u64, usize)> = Vec::new();
        for node in self.nodes.values() {
            going.extend(
                (node.held.iter())
                    .filter(|v| !v.stays(newest, before))
                    .map(|v| (v.committed, v.used, v.size)),
            );
        }
        going.sort_unstable();
        // Whole runs go: what one run used is used together.
        let mut past = None;
        for (committed, used, held) in going {
            if size <= self.most && past != Some((committed, used)) {
                break;
            }
            size -= held;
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

impl<K, V> Version<K, V> {
    /// Whether it never goes.
    fn stays(&self, newest: u64, before: Option<u64>) -> bool {
        self.used == newest || (before.is_some() && self.committed >= before)
    }

    fn use_by(&mut self, at: u64, state: State) {
        self.used = self.used.max(at);
        if state == State::Committed {
            self.committed = self.committed.max(Some(at));
        }
    }
}

impl<N: Ord + Clone, K: Eq, V> Run<N, K, V> {
    /// **`node`'s result under `key`**, the step to work it out, or word to
    /// wait, `wake` being called when it is worth asking again.
    pub(crate) fn ask(&self, node: &N, key: K, wake: &Arc<dyn Wake>) -> Asked<N, K, V> {
        let mut store = self.kept.lock();
        let slot = store.nodes.entry(node.clone()).or_insert_with(|| Node {
            working: Vec::new(),
            held: Vec::new(),
            waiting: Vec::new(),
        });
        if let Some(version) = slot.held.iter_mut().find(|version| *version.key == key) {
            version.use_by(self.at, self.state);
            return Asked::Held(Arc::clone(&version.value));
        }
        if slot.working.len() >= AT_ONCE || slot.working.iter().any(|of| **of == key) {
            slot.waiting.push(Arc::clone(wake));
            return Asked::Wait;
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
    /// The run finished, with nothing left out.
    pub(crate) fn finish(self) {
        let mut store = self.kept.lock();
        if self.state == State::Committed {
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
        let size = (self.kept.weigh)(&value);
        let mut store = self.kept.lock();
        if let Some(slot) = store.nodes.get_mut(&self.node) {
            slot.held.push(Version {
                key: Arc::clone(&self.key),
                value,
                size,
                used: self.at,
                committed: (self.state == State::Committed).then_some(self.at),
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
        Kept::holding(most, |&size| size)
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
        match run.ask(&node, key, &nobody()) {
            Asked::Held(_) => false,
            Asked::Start(claim) => {
                claim.publish(Arc::new(size));
                true
            }
            Asked::Wait => panic!("nothing else is being worked out"),
        }
    }

    /// **A node being worked out is adopted, and not started again**: the
    /// next run waits, is woken once, and is handed the first one's result.
    #[test]
    fn a_result_being_worked_out_is_taken_when_it_comes() {
        let kept = holding(10);
        let first = kept.run(State::Committed);
        let Asked::Start(claim) = first.ask(&"cut", 1, &nobody()) else {
            panic!("nothing holds it")
        };
        let next = kept.run(State::Committed);
        let woken = Arc::new(Woken::default());
        let wake: Arc<dyn Wake> = Arc::clone(&woken) as _;
        assert!(matches!(next.ask(&"cut", 1, &wake), Asked::Wait));
        assert_eq!(woken.0.load(Ordering::Relaxed), 0);
        claim.publish(Arc::new(3));
        assert_eq!(woken.0.load(Ordering::Relaxed), 1);
        assert!(matches!(next.ask(&"cut", 1, &wake), Asked::Held(v) if *v == 3));
    }

    /// **Ten edits to what a slow node reads start it three times**: the
    /// first, the second beside it, and the last once either ends. Red if a
    /// version waits for one older alone, or starts beside two.
    #[test]
    fn ten_versions_of_a_node_start_three() {
        let kept = holding(100);
        let mut claims = Vec::new();
        for key in 0..10 {
            let run = kept.run(State::Preview);
            if let Asked::Start(claim) = run.ask(&"cut", key, &nobody()) {
                claims.push((key, claim));
            }
        }
        let started: Vec<u32> = claims.iter().map(|(key, _)| *key).collect();
        assert_eq!(started, [0, 1]);
        let last = kept.run(State::Preview);
        assert!(matches!(last.ask(&"cut", 9, &nobody()), Asked::Wait));
        // The later of the two ends first, and the last starts beside the other.
        claims.pop();
        assert!(makes(&last, "cut", 9, 1));
        assert!(matches!(last.ask(&"cut", 0, &nobody()), Asked::Wait));
    }

    /// A step that ends with nothing frees its node, and wakes who waits.
    #[test]
    fn a_claim_let_go_is_asked_for_again() {
        let kept = holding(10);
        let run = kept.run(State::Committed);
        let claim = run.ask(&"cut", 1, &nobody());
        assert!(matches!(claim, Asked::Start(_)));
        let woken = Arc::new(Woken::default());
        let wake: Arc<dyn Wake> = Arc::clone(&woken) as _;
        assert!(matches!(run.ask(&"cut", 1, &wake), Asked::Wait));
        drop(claim);
        assert_eq!(woken.0.load(Ordering::Relaxed), 1);
        assert!(makes(&run, "cut", 1, 1));
        assert_eq!(kept.held(), 1);
    }

    /// A run that makes or is served `cut` under `key` at `size`, and
    /// finishes; whether it made it.
    fn whole(kept: &Store, state: State, key: u32, size: usize) -> bool {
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
        assert!(whole(&kept, State::Committed, 0, 3));
        for key in 1..50 {
            assert!(whole(&kept, State::Preview, key, 3));
        }
        assert!(whole(&kept, State::Committed, 50, 3));
        assert_eq!(kept.held(), 6);
        assert!(!whole(&kept, State::Committed, 0, 3), "undone");
        assert!(!whole(&kept, State::Committed, 50, 3), "redone");
    }

    /// Of committed states the oldest goes first, previews before any, and
    /// what every run used stays.
    #[test]
    fn the_oldest_committed_state_goes_first() {
        let kept = holding(7);
        for key in 0..5 {
            for (state, key) in [(State::Committed, key), (State::Preview, 100 + key)] {
                let run = kept.run(state);
                makes(&run, "stock", 0, 1);
                assert!(makes(&run, "cut", key, 2));
                run.finish();
            }
        }
        assert_eq!(kept.held(), 7);
        let run = kept.run(State::Committed);
        assert!(!makes(&run, "stock", 0, 1));
        assert!(!makes(&run, "cut", 3, 2), "the fourth of five");
        assert!(makes(&run, "cut", 0, 2), "the first");
    }

    /// **Runs that were cut short do not push out the state before them**:
    /// each began, used little and ended.
    #[test]
    fn a_run_cut_short_is_no_state_to_go_back_to() {
        let kept = holding(1);
        assert!(whole(&kept, State::Committed, 0, 100));
        for _ in 0..5 {
            drop(kept.run(State::Committed));
        }
        assert!(!whole(&kept, State::Committed, 0, 100));
    }

    /// **What the newest run used never goes**, however large, though an
    /// older run ends after it.
    #[test]
    fn what_stands_stays_whatever_it_weighs() {
        let kept = holding(1);
        let older = kept.run(State::Preview);
        assert!(makes(&older, "other", 0, 100));
        let newest = kept.run(State::Preview);
        assert!(makes(&newest, "cut", 0, 100) && makes(&newest, "copy", 0, 100));
        newest.finish();
        assert_eq!(kept.held(), 200, "the older run's alone went");
        drop(older);
        assert_eq!(kept.held(), 200);
    }
}
