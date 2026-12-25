//! **What a document's runs hand on** ([`Versions`]): each node's results by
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
//! **What stays is a fixed number of states, however runs end and whatever
//! they weigh** ([`Store::trim`]):
//!
//! - **what the newest committed run used that came to its own end, and the
//!   last few before it** ([`BEFORE`] of them), which is where undos go. No
//!   two of them are alike: an undo is a run too, and the state it went to is
//!   not kept twice. A run pushes out the oldest of them as it ends, and not
//!   before;
//! - **of each node one version more**, the one that the newest run used of
//!   those that did, until a run that began after that one has come to its own
//!   end. So the state that a drag shows stays, and what a stopped run finished
//!   is there for the run that follows it, which may not have reached it yet.
//!
//! Nothing else is held past the end of the run that made it. A run that was
//! stopped is no state, whatever it used. What a run has used stays while it
//! goes, which costs nothing: the run holds it too.
//!
//! **A trial is beside the document's runs, and none of them**
//! ([`RunOf::Trial`]). It takes what they made and they take what it made.
//! But it is no state, and its end is none, so it moves nothing of the above;
//! and it has a place of its own among a node's versions, so that no run of the
//! document waits for one. What the last trials used stays ([`TRIED`] of
//! them) until a run that began after them has come to its own end: until
//! then the act can be pressed.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How many versions of one node are worked out at once for the document's
/// runs: the newest, and one that it replaced. A trial's may be one more.
const AT_ONCE: usize = 2;

/// How many committed states are held before the last one's. A state can
/// be the whole document over, where an edit moves everything. So fewer in a
/// browser's page, which has 4 GB of addresses at the most and ends where
/// the browser gives it no more.
const BEFORE: usize = if cfg!(target_family = "wasm") { 1 } else { 2 };

/// How many trials are held beside the states: a window tries several acts on
/// one state, and any of them may be pressed.
const TRIED: usize = if cfg!(target_family = "wasm") { 2 } else { 4 };

/// **Whether a run is of a state that a person can go back to**: what a
/// store of results holds on to ([`super::KeptResults`]).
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

/// The wake of who waits for nothing.
pub(crate) struct Nobody;

impl Wake for Nobody {
    fn wake(&self) {}
}

struct Version<K, V> {
    /// Its number, counted from one.
    id: u64,
    key: Arc<K>,
    value: Arc<V>,
    /// The document's last run that used it, or that waits for it, `None`
    /// where trials alone have.
    used: Option<u64>,
}

/// A version being worked out.
struct AtWork<K> {
    key: Arc<K>,
    /// The document's last run that will use it: the one whose step makes it,
    /// or one that waits for it. `None` where a trial alone will.
    used: Option<u64>,
}

struct Node<K, V> {
    working: Vec<AtWork<K>>,
    held: Vec<Version<K, V>>,
    waiting: Vec<Arc<dyn Wake>>,
}

struct Store<N, K, V> {
    nodes: BTreeMap<N, Node<K, V>>,
    /// How many versions there were.
    made: u64,
    /// How many runs there were, trials too: each has the next number.
    runs: u64,
    /// The document's newest that came to its own end.
    ended: u64,
    /// The versions that each run has used that still goes, and each
    /// committed one that came to its own end and stays.
    going: BTreeMap<u64, BTreeSet<u64>>,
    states: BTreeMap<u64, BTreeSet<u64>>,
    /// The versions that each trial has used that is over and stays.
    tried: BTreeMap<u64, BTreeSet<u64>>,
}

/// **The results of one document's nodes** (module docs): a handle, whose
/// clones share one store.
pub(crate) struct Versions<N, K, V>(Arc<Mutex<Store<N, K, V>>>);

impl<N, K, V> Clone for Versions<N, K, V> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<N, K, V> Default for Versions<N, K, V> {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(Store {
            nodes: BTreeMap::new(),
            made: 0,
            runs: 0,
            ended: 0,
            going: BTreeMap::new(),
            states: BTreeMap::new(),
            tried: BTreeMap::new(),
        })))
    }
}

/// **One run over the store**, which is trimmed as the run ends.
pub(crate) struct Run<N: Ord + Clone, K: Eq, V> {
    versions: Versions<N, K, V>,
    at: u64,
    state: RunOf,
}

/// What a run is told of a result it asks for: `R`, or the claim `C` to work
/// it out.
pub(crate) enum Asked<R, C> {
    /// It is held.
    Held(R),
    /// The asker works it out.
    Start(C),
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
    versions: Versions<N, K, V>,
    node: N,
    key: Arc<K>,
    /// The run whose step it is.
    at: u64,
}

impl<N: Ord + Clone, K: Eq, V> Versions<N, K, V> {
    fn lock(&self) -> MutexGuard<'_, Store<N, K, V>> {
        // Each write below is whole before the lock is let go.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Begins a run, of `state`.
    pub(crate) fn run(&self, state: RunOf) -> Run<N, K, V> {
        let mut store = self.lock();
        store.runs += 1;
        let at = store.runs;
        store.going.insert(at, BTreeSet::new());
        Run {
            versions: self.clone(),
            at,
            state,
        }
    }

    /// How many results are held.
    pub(crate) fn held(&self) -> usize {
        self.lock().nodes.values().map(|node| node.held.len()).sum()
    }
}

impl<N: Ord, K: Eq, V> Store<N, K, V> {
    /// The run `at` used the version `id`.
    fn uses(&mut self, at: u64, id: u64) {
        if let Some(used) = self.going.get_mut(&at) {
            used.insert(id);
        }
    }

    /// The run `at` came to its own end: what it used is a state, where it is
    /// a committed one's, and pushes out what is past the number held.
    fn ends(&mut self, at: u64, state: RunOf) {
        if state == RunOf::Trial {
            return;
        }
        self.ended = self.ended.max(at);
        let used = self.going.remove(&at);
        if let Some(used) = used.filter(|_| state == RunOf::Committed) {
            let alike = |(&at, theirs): (&u64, &BTreeSet<u64>)| (*theirs == used).then_some(at);
            let at = self.states.iter().filter_map(alike).fold(at, u64::max);
            self.states.retain(|_, theirs| *theirs != used);
            self.states.insert(at, used);
        }
        while self.states.len() > BEFORE + 1 {
            self.states.pop_first();
        }
    }

    /// The run `at` is over, come to its own end or not. What a trial used
    /// may be pressed yet.
    fn over(&mut self, at: u64, state: RunOf) {
        let used = self.going.remove(&at);
        if let Some(used) = used.filter(|_| state == RunOf::Trial) {
            self.tried.insert(at, used);
        }
        let ended = self.ended;
        self.tried.retain(|&at, _| at > ended);
        while self.tried.len() > TRIED {
            self.tried.pop_first();
        }
    }

    /// `node`'s result under `key` held or being worked out, for the run
    /// `at`, which is `document` too where it is one of the document's.
    fn look(
        &mut self,
        (at, document): (u64, Option<u64>),
        node: &N,
        key: &K,
        serves: impl Fn(&V) -> bool,
        wake: &Arc<dyn Wake>,
    ) -> Asked<Arc<V>, ()> {
        let Some(slot) = self.nodes.get_mut(node) else {
            return Asked::Start(());
        };
        if let Some((id, value)) = slot.serve(key, serves, document) {
            self.uses(at, id);
            return Asked::Held(value);
        }
        let Some(work) = slot.working.iter_mut().find(|work| *work.key == *key) else {
            return Asked::Start(());
        };
        work.used = work.used.max(document);
        slot.waiting.push(Arc::clone(wake));
        Asked::Wait(Working::OnIt)
    }

    /// Takes out what does not stay (module docs), to be dropped once the
    /// lock is let go.
    fn trim(&mut self) -> Vec<Arc<V>> {
        let Self {
            nodes,
            ended,
            going,
            states,
            tried,
            ..
        } = self;
        let of_a_state = |version: &Version<K, V>| {
            let mut runs = states.values().chain(going.values()).chain(tried.values());
            runs.any(|used| used.contains(&version.id))
        };
        let mut gone = Vec::new();
        for node in nodes.values_mut() {
            let beside = (node.held.iter())
                .filter(|version| version.used >= Some(*ended) && !of_a_state(version))
                .map(|version| (version.used, version.id))
                .max();
            node.held.retain(|version| {
                let stays = of_a_state(version) || beside == Some((version.used, version.id));
                if !stays {
                    gone.push(Arc::clone(&version.value));
                }
                stays
            });
        }
        nodes.retain(|_, node| !node.held.is_empty() || !node.working.is_empty());
        gone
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
            .filter(|work| work.used.is_some())
            .count();
        match state {
            RunOf::Committed | RunOf::Preview => documents < AT_ONCE,
            RunOf::Trial => documents == self.working.len(),
        }
    }

    /// The result under `key` that `serves`, and its number, used by the
    /// document's run `at`, or by a trial.
    fn serve(
        &mut self,
        key: &K,
        serves: impl Fn(&V) -> bool,
        at: Option<u64>,
    ) -> Option<(u64, Arc<V>)> {
        let version = (self.held.iter_mut())
            .find(|version| *version.key == *key && serves(&version.value))?;
        version.used = version.used.max(at);
        Some((version.id, Arc::clone(&version.value)))
    }
}

impl<N: Ord + Clone, K: Eq, V> Run<N, K, V> {
    /// Its number, where it is the document's.
    fn of_document(&self) -> Option<u64> {
        (self.state != RunOf::Trial).then_some(self.at)
    }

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
    ) -> Asked<Arc<V>, Claim<N, K, V>> {
        let mut store = self.versions.lock();
        match store.look((self.at, self.of_document()), node, &key, serves, wake) {
            Asked::Held(value) => return Asked::Held(value),
            Asked::Wait(on) => return Asked::Wait(on),
            Asked::Start(()) => {}
        }
        let slot = store.nodes.entry(node.clone()).or_insert_with(Node::empty);
        if !slot.has_room(self.state) {
            slot.waiting.push(Arc::clone(wake));
            return Asked::Wait(Working::OnOthers);
        }
        let key = Arc::new(key);
        slot.working.push(AtWork {
            key: Arc::clone(&key),
            used: self.of_document(),
        });
        Asked::Start(Claim {
            versions: self.versions.clone(),
            node: node.clone(),
            key,
            at: self.at,
        })
    }

    /// [`Self::ask`], where nothing is started: `Start(())` says that nobody
    /// has it or works it out.
    pub(crate) fn look(
        &self,
        node: &N,
        key: &K,
        serves: impl Fn(&V) -> bool,
        wake: &Arc<dyn Wake>,
    ) -> Asked<Arc<V>, ()> {
        (self.versions.lock()).look((self.at, self.of_document()), node, key, serves, wake)
    }

    /// **`node`'s result under `key` that `serves`, or `made`, held from now
    /// on**: for what takes no time to make, and so is never waited for.
    pub(crate) fn or_hold(
        &self,
        node: &N,
        key: K,
        serves: impl Fn(&V) -> bool,
        made: impl FnOnce() -> V,
    ) -> Arc<V> {
        let mut store = self.versions.lock();
        store.made += 1;
        let id = store.made;
        let slot = store.nodes.entry(node.clone()).or_insert_with(Node::empty);
        let (id, value) = slot
            .serve(&key, serves, self.of_document())
            .unwrap_or_else(|| {
                let value = Arc::new(made());
                slot.held.push(Version {
                    id,
                    key: Arc::new(key),
                    value: Arc::clone(&value),
                    used: self.of_document(),
                });
                (id, value)
            });
        store.uses(self.at, id);
        value
    }

    /// The run came to its own end, and was not stopped.
    pub(crate) fn finish(self) {
        self.versions.lock().ends(self.at, self.state);
        // The run's own drop trims.
    }
}

impl<N: Ord + Clone, K: Eq, V> Drop for Run<N, K, V> {
    fn drop(&mut self) {
        let gone = {
            let mut store = self.versions.lock();
            store.over(self.at, self.state);
            store.trim()
        };
        drop(gone);
    }
}

impl<N: Ord + Clone, K: Eq, V> Claim<N, K, V> {
    /// Holds `value`, which the step made, as used by who waits for it too,
    /// and wakes them.
    pub(crate) fn publish(self, value: Arc<V>) {
        let mut store = self.versions.lock();
        store.made += 1;
        let id = store.made;
        store.uses(self.at, id);
        let slot = store.nodes.get_mut(&self.node);
        let Some((slot, used)) = slot.and_then(|slot| {
            let mut working = slot.working.iter();
            let used = working.find(|work| Arc::ptr_eq(&work.key, &self.key))?.used;
            Some((slot, used))
        }) else {
            unreachable!("a node stays while a version of it is worked out")
        };
        slot.held.push(Version {
            id,
            key: Arc::clone(&self.key),
            value,
            used,
        });
        // The claim's own drop frees its place and wakes who waits.
    }
}

impl<N: Ord + Clone, K: Eq, V> Drop for Claim<N, K, V> {
    fn drop(&mut self) {
        let waiting = {
            let mut store = self.versions.lock();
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

    type Name = &'static str;
    type Results = Versions<Name, u32, u32>;

    fn nobody() -> Arc<dyn Wake> {
        Arc::new(Nobody)
    }

    /// `run` is served `node` under `key`, or makes it; whether it made it.
    fn makes(run: &Run<Name, u32, u32>, node: Name, key: u32) -> bool {
        match run.ask(&node, key, |_| true, &nobody()) {
            Asked::Held(value) => {
                assert_eq!(*value, key);
                false
            }
            Asked::Start(claim) => {
                claim.publish(Arc::new(key));
                true
            }
            Asked::Wait(_) => panic!("nothing else is being worked out"),
        }
    }

    /// A run that makes or is served `cut` under `key`, and comes to its own
    /// end; whether it made it.
    fn whole(kept: &Results, state: RunOf, key: u32) -> bool {
        let run = kept.run(state);
        let made = makes(&run, "cut", key);
        run.finish();
        made
    }

    /// The same, stopped once it has it.
    fn stopped(kept: &Results, state: RunOf, key: u32) -> bool {
        makes(&kept.run(state), "cut", key)
    }

    /// **A node being worked out is adopted, and not started again**: the
    /// next run waits, is woken once, and is handed the first one's result.
    #[test]
    fn a_result_being_worked_out_is_taken_when_it_comes() {
        let kept = Results::default();
        let first = kept.run(RunOf::Committed);
        let Asked::Start(claim) = first.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let next = kept.run(RunOf::Committed);
        let woken = Arc::new(Woken::default());
        let wake: Arc<dyn Wake> = Arc::clone(&woken) as _;
        assert!(matches!(
            next.ask(&"cut", 1, |_| true, &wake),
            Asked::Wait(Working::OnIt)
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
        let kept = Results::default();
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
            Asked::Wait(Working::OnOthers)
        ));
        // The later of the two ends first, and the last starts beside the other.
        claims.pop();
        assert!(makes(&last, "cut", 9));
        assert!(matches!(
            last.ask(&"cut", 0, |_| true, &nobody()),
            Asked::Wait(Working::OnIt)
        ));
    }

    /// A step that ends with nothing frees its node, and wakes who waits.
    #[test]
    fn a_claim_let_go_is_asked_for_again() {
        let kept = Results::default();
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
        assert!(makes(&run, "cut", 1));
        assert_eq!(kept.held(), 1);
    }

    /// **An undo after a long drag finds the state before it, and the undo
    /// after that one the state before**; and so does each redo. Red if a
    /// preview is taken for a state, or an undo for one more of them.
    #[test]
    fn undos_and_redos_after_a_drag_make_nothing() {
        let kept = Results::default();
        let states: Vec<u32> = (0..=u32::try_from(BEFORE).unwrap()).collect();
        for &key in &states[1..] {
            assert!(whole(&kept, RunOf::Committed, key));
        }
        for key in 100..150 {
            assert!(whole(&kept, RunOf::Preview, key));
        }
        assert!(whole(&kept, RunOf::Committed, 0));
        let back = states.iter().rev();
        for &key in back.clone().chain(&states).chain(back) {
            assert!(!whole(&kept, RunOf::Committed, key), "{key}");
        }
        assert_eq!(kept.held(), states.len());
    }

    /// **Of the committed states the oldest goes**, as the newest run ends
    /// and not before: a state is there for a run that goes back to it.
    #[test]
    fn the_oldest_state_goes_as_a_newer_one_ends() {
        let kept = Results::default();
        let last = u32::try_from(BEFORE).unwrap();
        for key in 0..=last {
            assert!(whole(&kept, RunOf::Committed, key));
        }
        let newest = kept.run(RunOf::Committed);
        assert!(makes(&newest, "cut", last + 1));
        assert!(!stopped(&kept, RunOf::Preview, 0), "still there");
        let newest = kept.run(RunOf::Committed);
        assert!(!makes(&newest, "cut", last + 1));
        newest.finish();
        assert_eq!(kept.held(), BEFORE + 1);
        assert!(whole(&kept, RunOf::Preview, 0), "the first went");
    }

    /// **Runs that were stopped are no states, however many and whatever they
    /// made**: the last that came to its end is still there, and beside the
    /// newest's one version more.
    #[test]
    fn a_stopped_run_is_no_state_to_go_back_to() {
        for state in [RunOf::Committed, RunOf::Preview] {
            let kept = Results::default();
            assert!(whole(&kept, RunOf::Committed, 0));
            for key in 1..50 {
                assert!(stopped(&kept, state, key));
                assert!(kept.held() <= 3, "after {key}: {}", kept.held());
            }
            assert!(!whole(&kept, RunOf::Committed, 0), "undone");
        }
    }

    /// **Commits cut short leave one version of a node**, however many come
    /// faster than it is worked out. Red if a stopped run is a state, or if
    /// each keeps what it made until one ends.
    #[test]
    fn commits_cut_short_leave_one_version_more() {
        let kept = Results::default();
        assert!(whole(&kept, RunOf::Committed, 0));
        for key in 1..=5 {
            assert!(stopped(&kept, RunOf::Committed, key));
            assert_eq!(kept.held(), 2, "the state before, and the last");
        }
    }

    /// **A run that changed nothing takes its own state's place**, and a
    /// gesture that is let go takes none: a folder is read again twice, a drag
    /// begins and is given up, and then the undos run nothing. Red if the shown
    /// state again, or a preview, pushes a state out.
    #[test]
    fn a_run_that_changed_nothing_pushes_no_state_out() {
        let kept = Results::default();
        let last = u32::try_from(BEFORE).unwrap();
        for key in 0..=last {
            assert!(whole(&kept, RunOf::Committed, key));
        }
        for again in [RunOf::Committed, RunOf::Committed, RunOf::Preview] {
            assert!(!whole(&kept, again, last), "the same again");
        }
        assert!(whole(&kept, RunOf::Preview, 100), "a drag");
        assert!(!whole(&kept, RunOf::Committed, last), "let go");
        for key in (0..last).rev() {
            assert!(!whole(&kept, RunOf::Committed, key), "undone to {key}");
        }
    }

    /// **A run that ends as an undo begins takes nothing from it**, though the
    /// undo has asked for nothing yet. Red if a state goes as a newer run
    /// begins.
    #[test]
    fn a_run_that_ends_as_an_undo_begins_takes_nothing_from_it() {
        let kept = Results::default();
        assert!(whole(&kept, RunOf::Committed, 0), "the state before");
        let given_up = kept.run(RunOf::Preview);
        assert!(whole(&kept, RunOf::Committed, 1), "the commit");
        let undo = kept.run(RunOf::Committed);
        drop(given_up);
        assert!(!makes(&undo, "cut", 0), "undone");
    }

    /// **A run that comes to its end beside a newer one is a state before
    /// it.**
    #[test]
    fn a_run_that_ends_beside_a_newer_one_is_a_state_before_it() {
        let kept = Results::default();
        let older = kept.run(RunOf::Committed);
        assert!(makes(&older, "cut", 1));
        let newest = kept.run(RunOf::Committed);
        assert!(makes(&newest, "cut", 2));
        older.finish();
        newest.finish();
        assert!(!whole(&kept, RunOf::Committed, 1), "undone");
    }

    /// **What a stopped run finished is there for the runs after it**, until
    /// one of them has come to its end: a run that is itself stopped before
    /// it asks changes nothing. Red if a stopped run's results go with it: a
    /// drag beside a slow operation starts it again at each step.
    #[test]
    fn what_a_stopped_run_finished_is_there_for_the_next() {
        let kept = Results::default();
        assert!(whole(&kept, RunOf::Committed, 0));
        assert!(stopped(&kept, RunOf::Preview, 1));
        drop(kept.run(RunOf::Preview));
        let newest = kept.run(RunOf::Preview);
        assert!(!makes(&newest, "cut", 1));
        drop(newest);
        kept.run(RunOf::Preview).finish();
        assert!(stopped(&kept, RunOf::Preview, 1), "it went with that end");
    }

    /// **What the newest run waits for is there when it asks again**, though
    /// the run that made it ends first, and another version after it. Red if
    /// it is the older run's alone, and so goes for the later version.
    #[test]
    fn a_result_that_is_waited_for_is_kept_for_who_waits() {
        let kept = Results::default();
        let older = kept.run(RunOf::Preview);
        let Asked::Start(claim) = older.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let between = kept.run(RunOf::Preview);
        let newest = kept.run(RunOf::Preview);
        let asked = newest.ask(&"cut", 1, |_| true, &nobody());
        assert!(matches!(asked, Asked::Wait(Working::OnIt)));
        claim.publish(Arc::new(1));
        drop(older);
        assert!(makes(&between, "cut", 2));
        drop(between);
        assert!(!makes(&newest, "cut", 1));
    }

    /// **What a trial made serves the press, and until then moves nothing**:
    /// with several acts tried, any is pressed for nothing, and an undo after
    /// them makes nothing. Red if a trial is a state, or its end one, or if
    /// what it made goes with it.
    #[test]
    fn a_tried_act_is_pressed_for_nothing_and_a_trial_moves_nothing() {
        let shown = u32::try_from(BEFORE).unwrap();
        let tried: Vec<u32> = (100..).take(TRIED).collect();
        for pressed in tried.iter().copied().map(Some).chain([None]) {
            let kept = Results::default();
            for key in 0..=shown {
                assert!(whole(&kept, RunOf::Committed, key));
            }
            assert!(!whole(&kept, RunOf::Trial, shown), "the shown state's");
            for &key in &tried {
                assert!(whole(&kept, RunOf::Trial, key));
            }
            if let Some(key) = pressed {
                assert!(!whole(&kept, RunOf::Committed, key), "pressed");
                assert_eq!(kept.held(), BEFORE + 1, "the others went");
            }
            let undone = pressed.map_or(0, |_| 1)..=shown;
            for key in undone.rev() {
                assert!(!whole(&kept, RunOf::Committed, key), "undone to {key}");
            }
        }
    }

    /// **A press finds its trial, whatever ends meanwhile**: the trial, which
    /// the press gave up, another trial after it, and an older run of the
    /// document. Red if what a trial used goes at the end of any run.
    #[test]
    fn a_press_finds_its_trial_whatever_ends_meanwhile() {
        let kept = Results::default();
        let older = kept.run(RunOf::Preview);
        assert!(makes(&older, "cut", 0));
        assert!(stopped(&kept, RunOf::Trial, 1));
        let another = kept.run(RunOf::Trial);
        let press = kept.run(RunOf::Committed);
        older.finish();
        drop(another);
        assert!(!makes(&press, "cut", 1));
    }

    /// **Trials beside one state are bounded by their number**, and all go
    /// once a run that began after them has ended.
    #[test]
    fn trials_are_bounded_by_their_number() {
        let kept = Results::default();
        assert!(whole(&kept, RunOf::Committed, 0));
        for key in 1..50 {
            assert!(whole(&kept, RunOf::Trial, key));
            assert!(kept.held() <= 1 + TRIED);
        }
        assert!(whole(&kept, RunOf::Preview, 100));
        assert_eq!(kept.held(), 2);
    }

    /// **A trial takes no place that a run of the document needs**: with one
    /// at work on the node, two versions of the document's still start, and a
    /// second trial waits. Red if a trial's counts among the document's.
    #[test]
    fn a_trial_holds_up_no_run_of_the_document() {
        let kept = Results::default();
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
    /// handed what it made. Red if it starts a second.
    #[test]
    fn a_press_waits_for_its_own_trial() {
        let kept = Results::default();
        let trial = kept.run(RunOf::Trial);
        let Asked::Start(claim) = trial.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        let press = kept.run(RunOf::Committed);
        let asked = press.ask(&"cut", 1, |_| true, &nobody());
        assert!(matches!(asked, Asked::Wait(Working::OnIt)));
        claim.publish(Arc::new(1));
        drop(trial);
        assert!(!makes(&press, "cut", 1));
    }

    /// **Trials alike take one place**, as states do: what an act left is
    /// there for its press, though a trial that made nothing new ran as often
    /// as there are places. Red if each run of trials counts, whatever it used.
    #[test]
    fn trials_alike_take_one_place() {
        let kept = Results::default();
        assert!(whole(&kept, RunOf::Committed, 0));
        assert!(whole(&kept, RunOf::Trial, 1), "the act");
        for _ in 0..TRIED {
            assert!(!whole(&kept, RunOf::Trial, 0), "the shown state's");
        }
        assert!(!whole(&kept, RunOf::Committed, 1), "pressed");
    }

    /// **A node is worked out by three steps at most, however often a press
    /// adopts its trial's**: each trial is taken up by a run of the document,
    /// which is given up. Red if a trial's step that a run waits for leaves
    /// the trials' place free.
    #[test]
    fn adopted_trials_do_not_pile_up() {
        let kept = Results::default();
        let mut claims = Vec::new();
        for key in 0..10 {
            let trial = kept.run(RunOf::Trial);
            if let Asked::Start(claim) = trial.ask(&"cut", key, |_| true, &nobody()) {
                claims.push(claim);
            }
            let press = kept.run(RunOf::Committed);
            let _ = press.ask(&"cut", key, |_| true, &nobody());
        }
        assert!(claims.len() <= AT_ONCE + 1, "{} at once", claims.len());
    }

    /// **What a trial waits for is there when it asks again**, as it is for a
    /// run of the document
    /// ([`a_result_that_is_waited_for_is_kept_for_who_waits`]): an older
    /// run's step ends after a newer run has come to its end.
    #[test]
    fn a_result_that_a_trial_waits_for_is_kept_for_it() {
        let kept = Results::default();
        let older = kept.run(RunOf::Preview);
        let Asked::Start(claim) = older.ask(&"cut", 1, |_| true, &nobody()) else {
            panic!("nothing holds it")
        };
        assert!(whole(&kept, RunOf::Committed, 2));
        let trial = kept.run(RunOf::Trial);
        let asked = trial.ask(&"cut", 1, |_| true, &nobody());
        assert!(matches!(asked, Asked::Wait(Working::OnIt)));
        claim.publish(Arc::new(1));
        drop(older);
        assert!(!makes(&trial, "cut", 1));
    }

    /// **The rule holds with trials drawn among the runs**: beside the states,
    /// what goes, and the last trials that no later end took away, one version
    /// more of a node at most, and that one used by a run of the document.
    /// Red if a trial moves what an undo finds, or marks a version as used.
    #[test]
    fn trials_drawn_among_the_runs_hold_no_more_than_the_rule() {
        type Used = BTreeMap<Name, u32>;
        for seed in 1..400u64 {
            let mut drawn = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut draw = |below: u64| {
                drawn ^= drawn << 13;
                drawn ^= drawn >> 7;
                drawn ^= drawn << 17;
                drawn % below
            };
            let kept = Results::default();
            let (mut going, mut begun, mut ended) = (Vec::<Drawn>::new(), 0, 0);
            let mut last: BTreeMap<(Name, u32), u64> = BTreeMap::new();
            let (mut states, mut tried) =
                (BTreeMap::<u64, Used>::new(), BTreeMap::<u64, Used>::new());
            let mut doc = [0; 4];
            for _ in 0..200 {
                if going.is_empty() || draw(4) == 0 {
                    doc[usize::try_from(draw(4)).unwrap()] = u32::try_from(draw(6)).unwrap();
                    let of = [RunOf::Committed, RunOf::Preview, RunOf::Trial];
                    let state = of[usize::try_from(draw(3)).unwrap()];
                    begun += 1;
                    let (used, run) = (Used::new(), kept.run(state));
                    going.push(Drawn {
                        at: begun,
                        state,
                        doc,
                        used,
                        run,
                    });
                }
                let which = usize::try_from(draw(going.len() as u64)).unwrap();
                let one = &mut going[which];
                let next = one.used.len();
                if next < 4 && draw(5) > 0 {
                    let (node, key) = (NODES[next], one.doc[next]);
                    makes(&one.run, node, key);
                    one.used.insert(node, key);
                    if one.state != RunOf::Trial {
                        let used = last.entry((node, key)).or_insert(0);
                        *used = one.at.max(*used);
                    }
                    continue;
                }
                let one = going.swap_remove(which);
                let whole = next == 4 || draw(3) == 0;
                if whole && one.state != RunOf::Trial {
                    ended = ended.max(one.at);
                }
                if whole && one.state == RunOf::Committed {
                    let alike = states.iter().filter(|(_, used)| **used == one.used);
                    let at = alike.map(|(&at, _)| at).fold(one.at, u64::max);
                    states.retain(|_, used| *used != one.used);
                    states.insert(at, one.used.clone());
                    while states.len() > BEFORE + 1 {
                        states.pop_first();
                    }
                }
                if one.state == RunOf::Trial {
                    tried.insert(one.at, one.used.clone());
                }
                tried.retain(|&at, _| at > ended);
                while tried.len() > TRIED {
                    tried.pop_first();
                }
                if whole {
                    one.run.finish();
                } else {
                    drop(one.run);
                }
                let store = kept.lock();
                let stay = || {
                    states
                        .values()
                        .chain(tried.values())
                        .chain(going.iter().map(|one| &one.used))
                };
                for (&name, node) in &store.nodes {
                    let more: Vec<u32> = (node.held.iter().map(|version| *version.key))
                        .filter(|key| stay().all(|used| used.get(name) != Some(key)))
                        .collect();
                    assert!(more.len() <= 1, "seed {seed}: {name} at {more:?} too");
                    for key in more {
                        let used = last.get(&(name, key));
                        assert!(
                            used.is_some_and(|&used| used >= ended),
                            "seed {seed}: {name} {key}"
                        );
                    }
                }
                for (name, key) in stay().flatten() {
                    let held = &store.nodes[name].held;
                    assert!(held.iter().any(|v| *v.key == *key), "seed {seed}: {name}");
                }
            }
        }
    }

    /// A result that does not serve is worked out again beside it, and each
    /// is served where it does.
    #[test]
    fn a_result_that_does_not_serve_is_made_again() {
        let kept = Results::default();
        let run = kept.run(RunOf::Committed);
        assert_eq!(*run.or_hold(&"copy", 0, |_| true, || 1), 1);
        assert_eq!(*run.or_hold(&"copy", 0, |_| true, || 2), 1);
        let Asked::Start(claim) = run.ask(&"copy", 0, |&v| v == 2, &nobody()) else {
            panic!("the one held does not serve")
        };
        claim.publish(Arc::new(2));
        for want in [1, 2] {
            let asked = run.ask(&"copy", 0, |&v| v == want, &nobody());
            assert!(matches!(asked, Asked::Held(v) if *v == want));
        }
    }

    const NODES: [Name; 4] = ["stock", "tool", "cut", "copy"];

    /// One drawn run: what it used, by node.
    struct Drawn {
        at: u64,
        state: RunOf,
        doc: [u32; 4],
        used: BTreeMap<Name, u32>,
        run: Run<Name, u32, u32>,
    }

    /// **Never more is held than the rule says** (module docs), over drawn
    /// sequences of runs that overlap: committed ones and previews, that
    /// come to their end, or are stopped or halted part-way. The rule is
    /// worked out here from what each run was served.
    #[test]
    fn no_more_is_held_than_the_states_and_one_version_more() {
        for seed in 1..60u64 {
            let mut drawn = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut draw = |below: u64| {
                drawn ^= drawn << 13;
                drawn ^= drawn >> 7;
                drawn ^= drawn << 17;
                drawn % below
            };
            let kept = Results::default();
            let (mut going, mut newest, mut ended) = (Vec::<Drawn>::new(), 0, 0);
            let mut newest_used = BTreeMap::new();
            // The last that used each version, and the states in order.
            let mut last: BTreeMap<(Name, u32), u64> = BTreeMap::new();
            let mut states: BTreeMap<u64, BTreeMap<Name, u32>> = BTreeMap::new();
            let mut doc = [0; 4];
            for _ in 0..200 {
                if going.is_empty() || draw(4) == 0 {
                    let edited = usize::try_from(draw(4)).unwrap();
                    doc[edited] = u32::try_from(draw(6)).unwrap();
                    let state = [RunOf::Committed, RunOf::Preview][usize::from(draw(2) == 0)];
                    (newest, newest_used) = (newest + 1, BTreeMap::new());
                    going.push(Drawn {
                        at: newest,
                        state,
                        doc,
                        used: BTreeMap::new(),
                        run: kept.run(state),
                    });
                }
                let which = usize::try_from(draw(going.len() as u64)).unwrap();
                let one = &mut going[which];
                let next = one.used.len();
                if next < 4 && draw(5) > 0 {
                    let (node, key) = (NODES[next], one.doc[next]);
                    makes(&one.run, node, key);
                    one.used.insert(node, key);
                    let used = last.entry((node, key)).or_insert(0);
                    *used = one.at.max(*used);
                    if one.at == newest {
                        newest_used = one.used.clone();
                    }
                    continue;
                }
                let one = going.swap_remove(which);
                if next == 4 || draw(3) == 0 {
                    ended = one.at.max(ended);
                    if one.state == RunOf::Committed {
                        let alike = states.iter().filter(|(_, used)| **used == one.used);
                        let at = alike.map(|(&at, _)| at).fold(one.at, u64::max);
                        states.retain(|_, used| *used != one.used);
                        states.insert(at, one.used.clone());
                    }
                    while states.len() > BEFORE + 1 {
                        states.pop_first();
                    }
                    one.run.finish();
                } else {
                    drop(one.run);
                }
                let store = kept.lock();
                for (&name, node) in &store.nodes {
                    let more: Vec<u32> = (node.held.iter().map(|version| *version.key))
                        .filter(|key| states.values().all(|used| used.get(name) != Some(key)))
                        .filter(|key| going.iter().all(|one| one.used.get(name) != Some(key)))
                        .collect();
                    assert!(more.len() <= 1, "seed {seed}: {name} at {more:?} too");
                    assert!(more.iter().all(|&key| last[&(name, key)] >= ended));
                }
                for used in states.values().chain([&newest_used]) {
                    for (name, key) in used {
                        let held = &store.nodes[name].held;
                        assert!(held.iter().any(|v| *v.key == *key), "seed {seed}: {name}");
                    }
                }
            }
        }
    }
}
