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
//!
//! **A trial is beside the document's runs, and none of them**
//! ([`RunOf::Trial`]). It takes what they made and they take what it made.
//! But it is never the newest, so it moves nothing that never goes; and it
//! has a place of its own among a node's versions, so that no run of the
//! document waits for one. What it alone made goes after the previews until
//! a run that began after it has ended, so that a press finds it, and before
//! anything else from then on.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How many versions of one node are worked out at once for the document's
/// runs: the newest, and one that it replaced. A trial's may be one more.
const AT_ONCE: usize = 2;

/// **Whether a run is of a state that a person can go back to**: what a
/// store of results keeps longest ([`super::KeptResults`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOf {
    /// One that the history holds.
    Committed,
    /// One on the way to another, as in a drag.
    Preview,
    /// None of the document's yet: an act tried before it is pressed.
    Trial,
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

/// What a result holds, as [`Weigh`] says it.
type Holds = [(usize, usize)];

/// The wake of who waits for nothing.
pub(crate) struct Nobody;

impl Wake for Nobody {
    fn wake(&self) {}
}

struct Version<K, V> {
    key: Arc<K>,
    value: Arc<V>,
    holds: Vec<(usize, usize)>,
    uses: Uses,
}

/// Which runs used a result.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Uses {
    /// The document's last run that did, `None` where trials alone have.
    last: Option<u64>,
    /// The last committed one.
    committed: Option<u64>,
    /// The last trial that did.
    trial: Option<Trial>,
}

/// A trial: the newest run there was as it began, and its own number.
type Trial = (u64, u64);

/// A result being worked out, by its key, and who will use it: the run
/// whose step makes it, and those that wait for it.
struct AtWork<K> {
    key: Arc<K>,
    uses: Uses,
}

struct Node<K, V> {
    working: Vec<AtWork<K>>,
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
    /// The last run of the document that ended, finished or not.
    ended: u64,
    /// How many trials there were.
    trials: u64,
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
    state: RunOf,
    /// What it alone used.
    uses: Uses,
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
                ended: 0,
                trials: 0,
            })),
            weigh,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Store<N, K, V>> {
        // Each write below is whole before the lock is let go.
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a run, which is from now on the newest, but for a trial, which
    /// is beside that one.
    pub(crate) fn run(&self, state: RunOf) -> Run<N, K, V> {
        let mut store = self.lock();
        if state == RunOf::Trial {
            store.trials += 1;
        } else {
            store.newest += 1;
            store.before = store.finished;
        }
        let uses = Uses {
            last: (state != RunOf::Trial).then_some(store.newest),
            committed: (state == RunOf::Committed).then_some(store.newest),
            trial: (state == RunOf::Trial).then_some((store.newest, store.trials)),
        };
        Run {
            kept: self.clone(),
            state,
            uses,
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
        let (newest, before, ended) = (self.newest, self.before, self.ended);
        let mut going: Vec<(Goes, &Holds)> = (self.nodes.values())
            .flat_map(|node| &node.held)
            .filter(|v| !v.uses.stay(newest, before))
            .map(|v| (v.uses.go(ended), &*v.holds))
            .collect();
        going.sort_unstable();
        // Whole runs go: what one run used is used together.
        let mut past = None;
        for (goes, holds) in going {
            if size <= self.most && past != Some(goes) {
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
            past = Some(goes);
        }
        let Some(past) = past else { return };
        for node in self.nodes.values_mut() {
            node.held
                .retain(|v| v.uses.stay(newest, before) || v.uses.go(ended) > past);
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

    /// Whether a run of `state` may start one more version beside those being
    /// worked out. What a run of the document waits for counts as its own,
    /// whoever began it.
    fn has_room(&self, state: RunOf) -> bool {
        let documents = (self.working.iter())
            .filter(|work| work.uses.last.is_some())
            .count();
        match state {
            RunOf::Committed | RunOf::Preview => documents < AT_ONCE,
            RunOf::Trial => documents == self.working.len() && documents <= AT_ONCE,
        }
    }

    /// The result under `key` that `serves`, used by `run`.
    fn serve(&mut self, key: &K, serves: impl Fn(&V) -> bool, run: Uses) -> Option<Arc<V>> {
        let version = (self.held.iter_mut())
            .find(|version| *version.key == *key && serves(&version.value))?;
        version.uses.by(run);
        Some(Arc::clone(&version.value))
    }
}

/// When a result goes, the least first, and with the run it is written with.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Goes {
    /// What trials alone used, where a run that began after them has ended:
    /// the act was not pressed, or was, and this is what the press left.
    TrialGoneBy(Trial),
    /// What previews used, at the last that did.
    Preview(u64),
    /// What trials alone used, that the next run may yet ask for.
    Trial(Trial),
    /// What a committed run used, at the last one, and the last run at all.
    Committed(u64, u64),
}

impl Uses {
    fn by(&mut self, run: Self) {
        self.last = self.last.max(run.last);
        self.committed = self.committed.max(run.committed);
        self.trial = self.trial.max(run.trial);
    }

    /// Whether what they used never goes.
    fn stay(self, newest: u64, before: Option<u64>) -> bool {
        self.last == Some(newest) || (before.is_some() && self.committed >= before)
    }

    fn go(self, ended: u64) -> Goes {
        match (self.committed, self.last, self.trial) {
            (Some(committed), last, _) => Goes::Committed(committed, last.unwrap_or(committed)),
            (None, Some(last), _) => Goes::Preview(last),
            (None, None, Some(trial)) if trial.0 >= ended => Goes::Trial(trial),
            (None, None, Some(trial)) => Goes::TrialGoneBy(trial),
            (None, None, None) => unreachable!("some run made it"),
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
        if let Some(value) = slot.serve(&key, serves, self.uses) {
            return Asked::Held(value);
        }
        if let Some(work) = slot.working.iter_mut().find(|work| *work.key == key) {
            work.uses.by(self.uses);
            slot.waiting.push(Arc::clone(wake));
            return Asked::Wait(Working::OnIt);
        }
        if !slot.has_room(self.state) {
            slot.waiting.push(Arc::clone(wake));
            return Asked::Wait(Working::OnOthers);
        }
        let key = Arc::new(key);
        slot.working.push(AtWork {
            key: Arc::clone(&key),
            uses: self.uses,
        });
        Asked::Start(Claim {
            kept: self.kept.clone(),
            node: node.clone(),
            key,
        })
    }
}

impl<N: Ord + Clone, K: Eq, V> Run<N, K, V> {
    /// **`node`'s result under `key`, or `made`, held from now on**: for
    /// what takes no time to make, and so is never waited for.
    pub(crate) fn or_hold(&self, node: &N, key: K, made: impl FnOnce() -> V) -> Arc<V> {
        let mut store = self.kept.lock();
        let slot = store.nodes.entry(node.clone()).or_insert_with(Node::empty);
        if let Some(value) = slot.serve(&key, |_| true, self.uses) {
            return value;
        }
        let value = Arc::new(made());
        slot.held.push(Version {
            key: Arc::new(key),
            holds: (self.kept.weigh)(&value),
            value: Arc::clone(&value),
            uses: self.uses,
        });
        value
    }

    /// The run finished, with nothing left out.
    pub(crate) fn finish(self) {
        let mut store = self.kept.lock();
        if self.state == RunOf::Committed {
            store.finished = store.finished.max(self.uses.last);
        }
        // The run's own drop trims.
    }
}

impl<N: Ord + Clone, K: Eq, V> Drop for Run<N, K, V> {
    fn drop(&mut self) {
        let mut store = self.kept.lock();
        store.ended = store.ended.max(self.uses.last.unwrap_or(0));
        store.trim();
    }
}

impl<N: Ord + Clone, K: Eq, V> Claim<N, K, V> {
    /// Holds `value`, which the step made, as used by who waits for it too,
    /// and wakes them.
    pub(crate) fn publish(self, value: Arc<V>) {
        let holds = (self.kept.weigh)(&value);
        let mut store = self.kept.lock();
        if let Some(slot) = store.nodes.get_mut(&self.node)
            && let Some(work) = (slot.working.iter()).find(|work| Arc::ptr_eq(&work.key, &self.key))
        {
            slot.held.push(Version {
                key: Arc::clone(&self.key),
                value,
                holds,
                uses: work.uses,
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
            slot.working
                .retain(|work| !Arc::ptr_eq(&work.key, &self.key));
            std::mem::take(&mut slot.waiting)
        };
        for wake in waiting {
            wake.wake();
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod kept_tests {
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

    /// **What the newest run waits for is there when it asks again**, though
    /// the run that made it ends first, and the store is past its bound.
    /// Red if the result is the older run's alone: it goes as that run ends,
    /// and the newest makes it again.
    #[test]
    fn a_result_that_is_waited_for_is_kept_for_who_waits() {
        let kept = holding(1);
        let older = kept.run(RunOf::Preview);
        let Asked::Start(claim) = older.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let newest = kept.run(RunOf::Preview);
        let asked = newest.ask(&"cut", 1, |_| true, &nobody());
        assert!(matches!(asked, Asked::Wait(Working::OnIt)));
        claim.publish(Arc::new(100));
        drop(older);
        assert!(!makes(&newest, "cut", 1, 100));
    }

    /// **What a trial made serves the press, and until then moves nothing
    /// that never goes**: a full store keeps the trial's beside the state
    /// shown, the state before, and none of the drag's previews. The press
    /// makes nothing again, and an undo after a trial makes nothing. Red if a
    /// trial is the newest run, or if what it made goes as it ends.
    #[test]
    fn what_a_trial_made_serves_the_press() {
        for pressed in [true, false] {
            let kept = holding(9);
            assert!(whole(&kept, RunOf::Committed, 0, 3));
            for key in 1..10 {
                assert!(whole(&kept, RunOf::Preview, key, 3));
            }
            assert!(whole(&kept, RunOf::Committed, 10, 3));
            assert!(whole(&kept, RunOf::Trial, 11, 3), "nothing made it yet");
            assert!(!whole(&kept, RunOf::Trial, 10, 3), "the shown state's");
            if pressed {
                assert!(!whole(&kept, RunOf::Committed, 11, 3), "pressed");
                assert!(!whole(&kept, RunOf::Committed, 10, 3), "undone");
            } else {
                assert!(!whole(&kept, RunOf::Committed, 0, 3), "undone");
            }
        }
    }

    /// **A trial moves neither what is shown nor the state before it**, in a
    /// store with room for neither: after a commit, and in the midst of a
    /// drag. Red if a trial is the newest run, or a state to go back to.
    #[test]
    fn a_trial_moves_nothing_that_never_goes() {
        for shown in [RunOf::Committed, RunOf::Preview] {
            let kept = holding(1);
            assert!(whole(&kept, RunOf::Committed, 0, 3));
            assert!(whole(&kept, shown, 1, 3));
            for key in 10..13 {
                assert!(whole(&kept, RunOf::Trial, key, 3));
                assert_eq!(kept.held(), 6, "the two states, and no trial's");
            }
            if shown == RunOf::Preview {
                assert!(whole(&kept, RunOf::Preview, 2, 3), "the drag goes on");
            }
            assert!(!whole(&kept, RunOf::Committed, 0, 3), "undone");
        }
    }

    /// **What a trial made is there until the press has ended**, though
    /// another trial, which the press gave up, ends as the press begins and
    /// the store is full. Red if a trial's results go first as soon as a run
    /// begins after it.
    #[test]
    fn a_press_finds_its_trial_whatever_ends_meanwhile() {
        let kept = holding(9);
        for key in 0..5 {
            assert!(whole(&kept, RunOf::Preview, key, 3));
        }
        assert!(whole(&kept, RunOf::Trial, 11, 3));
        let given_up = kept.run(RunOf::Trial);
        assert!(makes(&given_up, "cut", 12, 3));
        let press = kept.run(RunOf::Committed);
        drop(given_up);
        assert!(!makes(&press, "cut", 11, 3));
        press.finish();
        assert!(!whole(&kept, RunOf::Committed, 11, 3));
    }

    /// **What an act not pressed left goes first**, once a run has begun
    /// after the trial, though a preview be older. Within the bound it stays.
    #[test]
    fn what_a_trial_left_goes_first() {
        let kept = holding(9);
        assert!(whole(&kept, RunOf::Preview, 0, 3));
        assert!(whole(&kept, RunOf::Trial, 1, 3));
        assert!(whole(&kept, RunOf::Preview, 2, 3));
        assert_eq!(kept.held(), 9);
        assert!(whole(&kept, RunOf::Preview, 3, 3));
        assert!(!whole(&kept, RunOf::Trial, 0, 3), "the older preview's");
        assert!(whole(&kept, RunOf::Trial, 1, 3), "the trial's went");
    }

    /// **Trials beside one state stay within the bound**, the one tried
    /// first going first and alone.
    #[test]
    fn a_trials_results_are_bounded() {
        let kept = holding(9);
        assert!(whole(&kept, RunOf::Committed, 0, 3));
        for key in 1..5 {
            assert!(whole(&kept, RunOf::Trial, key, 3));
            assert!(kept.held() <= 9);
        }
        for key in [0, 3, 4] {
            assert!(!whole(&kept, RunOf::Trial, key, 3), "{key}");
        }
        assert!(whole(&kept, RunOf::Trial, 1, 3));
    }

    /// **A trial takes no place that a run of the document needs**: with one
    /// at work on the node, two versions of the document's still start, and a
    /// second trial waits. Red if a trial's counts among the document's.
    #[test]
    fn a_trial_holds_up_no_run_of_the_document() {
        let kept = holding(100);
        let trial = kept.run(RunOf::Trial);
        let mut claims = vec![trial.ask(&"cut", 0, |_| true, &nobody())];
        for key in 1..3 {
            let run = kept.run(RunOf::Preview);
            claims.push(run.ask(&"cut", key, |_| true, &nobody()));
        }
        assert!(claims.iter().all(|asked| matches!(asked, Asked::Start(_))));
        for (state, key) in [(RunOf::Trial, 3), (RunOf::Preview, 3)] {
            let asked = kept.run(state).ask(&"cut", key, |_| true, &nobody());
            assert!(matches!(asked, Asked::Wait(Working::OnOthers)));
        }
    }

    /// **A press while its own trial is at work waits for that one**, and is
    /// handed what it made, past the bound too. Red if it starts a second.
    #[test]
    fn a_press_waits_for_its_own_trial() {
        let kept = holding(1);
        let trial = kept.run(RunOf::Trial);
        let Asked::Start(claim) = trial.ask(&"cut", 0, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let press = kept.run(RunOf::Committed);
        let asked = press.ask(&"cut", 0, |_| true, &nobody());
        assert!(matches!(asked, Asked::Wait(Working::OnIt)));
        claim.publish(Arc::new(100));
        drop(trial);
        assert!(!makes(&press, "cut", 0, 100));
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
}
