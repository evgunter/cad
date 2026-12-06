//! **One drive's node results** (E6's leaf protocol: "a node whose
//! inputs a leaf leaves unchanged is served from an earlier replay of
//! the drive: result or refusal, and record, whole").
//!
//! A drive replays one document over many boxes. A node's result (its
//! value or its refusal, with the record it left in the symbolic
//! session) is a function of its inputs, so a leaf that reaches a node
//! under a key an earlier leaf holds is served that leaf's result
//! through the evaluator's prior door ([`super::Prior::Store`]) and
//! does not run the op.
//!
//! # The key
//!
//! [`StoreKey`]: the evaluator's memo key (the node's id, its content
//! key, its naming key) and the leaf box's brackets on the node's READ
//! SET, by bits. The read set is [`Doc::free_reads`]'s, transitive
//! through definitions and through every operation the node reads
//! ([`Doc::upstream_of`], the edges the schedule runs on); for a node
//! that reads the `f64` rebuild at the box's midpoint
//! ([`super::reads_the_rebuild`]: a clearance's verifier) it is the
//! whole box, since the rebuild's point is the box's and no lane key
//! hashes it.
//!
//! **Why the content key is not enough.** It hashes each input as the
//! node's reads see it, so two leaves that agree on it hold equal
//! inputs on every read [`super::wire::seen_reads`] lists (that the op
//! reads nothing past that list is
//! `work/boxfinish/a-nodes-op-and-its-keys-walk-its-reads-separately`,
//! an open row the store rests on as the evaluator's memo does). But a
//! result is its record too, and a record is built over the records of
//! its inputs (`geom_core::sym::NodeRecord`'s `over`), whose counts move
//! with the box. A node that reads its inputs as numbers alone (a value
//! assertion reading a measured web) keys alike over boxes that differ
//! on a variable it reads through them, and is built over different
//! records there: R2's bracket's assertion keys alike over nine of the
//! boxes it was evaluated over, and its record differs across them. The
//! brackets on the read set fix every value reached through
//! `upstream_of`, the records with them, so equal keys are equal
//! results whole.
//!
//! The key is built here and nowhere else: a lookup is handed the leaf's
//! box and finds the brackets itself.
//!
//! # One publisher per key
//!
//! A slot is absent, claimed by the leaf computing it, or held. A leaf
//! that finds a slot absent claims it, computes, and publishes; one
//! that finds it held is served. **One that finds it claimed does not
//! wait**: it computes the node itself, uses its own result, and
//! publishes nothing, so no result is ever chosen between two writers.
//! The duplicate's result equals the held one because the key is the
//! proof, which is what the store-off dial rests on in full, every leaf
//! computing its own; a debug build compares the two where the entry
//! is held by the time the duplicate finishes ([`Duplicate::check`]).
//! A claim dropped unpublished (a canceled run, an unwinding one) empties
//! its slot, and a later leaf claims it.
//!
//! **Why no leaf waits.** A leaf of a parallel drive is a rayon task,
//! and a claim holder whose op nests a parallel map steals tasks while
//! it waits for its own: a leaf that waited on the holder's claim could
//! be stolen onto the holder's stack, under the claim it is waiting
//! for, and neither would return. With no wait there is no such edge,
//! whatever pool the leaves run on and whatever the op nests.
//!
//! A result is held behind an `Arc`, so the lock covers a pointer copy;
//! the copy a leaf owns is made after the lock is released.
//!
//! # What is not served
//!
//! - A node that instantiates a part: its keys name the part by
//!   reference alone, and the part's run is entered in each replay.
//! - Anything of a nested document, which takes no prior.
//! - Anything under another expression table than the drive's
//!   ([`super::PriorRefusal::Table`]), a deferring session's included:
//!   it is always on a table of its own.
//! - Any leaf replayed while the shape report records decisions: a
//!   served node pushes no row (`geom_core::sym::reports_decisions`).
//! - A door's census and its readers ([`bars_the_store`]).
//! - A failure before the node's keys: there is nothing to look it up
//!   by, and nothing ran that a store would save.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{ContentKey, NamingKey, NodeResult};
use crate::analysis::ParamBox;
use crate::doc::Doc;
use crate::{ProfileProgram, RecipeNodeId, VarId};
use geom_core::predicate::Decide;

/// **Whether the store may hold or serve a result reached through
/// `carries`** (what a node's inputs carry, a family's as its members',
/// or what its own value carries): not where any carries
/// a door's census or pieces (`Carry::touches_census`). A census runs
/// once, where its first reader asks for it, and logs and counts in
/// that reader (`product::Census`), so a door served to one leaf with
/// its census run by another's reader would hand this leaf's reader a
/// verdict it did not decide
/// (`work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first`).
/// So the door and every reader of it are built in every leaf, as with
/// no store.
pub(crate) fn bars_the_store<'a, T: topo::AtRestPolicy + Decide + 'a>(
    mut carries: impl Iterator<Item = &'a super::Carry<T>>,
) -> bool {
    carries.any(super::Carry::touches_census)
}

/// **What a drive reads of each node of its document**: the free
/// variables it reads (the split's currency, [`Doc::free_reads`]), and
/// the nodes that read the box's midpoint rebuild. One per drive.
#[derive(Debug)]
pub(crate) struct ReadSets {
    reads: BTreeMap<RecipeNodeId, BTreeSet<VarId>>,
    rebuild: BTreeSet<RecipeNodeId>,
}

impl ReadSets {
    /// Every node of `doc`.
    pub(crate) fn of(doc: &Doc<ProfileProgram>) -> Self {
        let reads = doc.free_reads();
        let rebuild = reads
            .keys()
            .copied()
            .filter(|&id| doc.node(id).is_some_and(super::reads_the_rebuild))
            .collect();
        Self { reads, rebuild }
    }

    /// The free variables `node` reads.
    pub(crate) fn reads(&self, node: RecipeNodeId) -> Option<&BTreeSet<VarId>> {
        self.reads.get(&node)
    }

    /// **The key a result of `node` is held under** at `box_` (module
    /// docs).
    pub(crate) fn key(
        &self,
        node: RecipeNodeId,
        content: ContentKey,
        naming: NamingKey,
        box_: &ParamBox,
    ) -> StoreKey {
        let span = |var: VarId| {
            box_.get(var).map(|axis| {
                let (lo, hi) = axis.span();
                (var, lo.to_bits(), hi.to_bits())
            })
        };
        let brackets = if self.rebuild.contains(&node) {
            box_.order().iter().filter_map(|&var| span(var)).collect()
        } else {
            self.reads
                .get(&node)
                .into_iter()
                .flatten()
                .filter_map(|&var| span(var))
                .collect()
        };
        StoreKey {
            node,
            content,
            naming,
            brackets,
        }
    }
}

/// **The key of one node result in a drive** (module docs): built by
/// [`ReadSets::key`] alone.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct StoreKey {
    node: RecipeNodeId,
    content: ContentKey,
    naming: NamingKey,
    /// The box's brackets on the read set by bits; the whole box for a
    /// node that reads the rebuild.
    brackets: Box<[(VarId, u64, u64)]>,
}

/// One slot of the store.
enum Slot<T: topo::AtRestPolicy + Decide> {
    /// A leaf is computing it.
    Claimed,
    /// The result, with its record.
    Held(Arc<NodeResult<T>>),
}

/// PROBE (probe-4): the key the last store lookup (or barred node) made.
pub(crate) static P4_KEY: Mutex<BTreeMap<u64, String>> = Mutex::new(BTreeMap::new());

pub(crate) fn p4_note_key(key: &StoreKey) {
    let brackets: Vec<String> = key
        .brackets
        .iter()
        .map(|(v, lo, hi)| {
            format!(
                "{v:?}:{:.6e}:{:.6e}",
                f64::from_bits(*lo),
                f64::from_bits(*hi)
            )
        })
        .collect();
    let depth = geom_core::p4::DEPTH
        .load(std::sync::atomic::Ordering::Relaxed)
        .saturating_sub(1);
    P4_KEY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(
            depth,
            format!(
                "{:?}\t{:?}\t{:?}\t{}",
                key.node,
                key.content,
                key.naming,
                brackets.join(",")
            ),
        );
}

struct P4Take(Option<std::time::Instant>);
impl Drop for P4Take {
    fn drop(&mut self) {
        if let Some(t) = self.0 {
            geom_core::p4::TAKE_NS.fetch_add(
                t.elapsed().as_nanos() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
            geom_core::p4::TAKES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> NodeStore<T> {
    /// PROBE (probe-4): note the key a barred node would have had.
    pub(crate) fn p4_note(
        &self,
        node: RecipeNodeId,
        content: ContentKey,
        naming: NamingKey,
        box_: &ParamBox,
    ) {
        if geom_core::p4::on() {
            p4_note_key(&self.reads.key(node, content, naming, box_));
        }
    }
}

/// **One drive's node results** (module docs).
pub(crate) struct NodeStore<T: topo::AtRestPolicy + Decide> {
    reads: Arc<ReadSets>,
    seat: super::PriorSeat,
    slots: Mutex<HashMap<StoreKey, Slot<T>>>,
    /// Test support: which held entries are answered as duplicates.
    #[cfg(any(test, feature = "test-support"))]
    forcing: Forcing,
}

/// **Test support: which held entries a lookup answers as duplicates**,
/// as though another leaf had claimed each at this lookup and published
/// by the time this leaf's own result is checked: a schedule a parallel
/// drive can take at any node.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Forcing {
    /// None: the schedule's own.
    None,
    /// Every one: a leaf computes every node itself and is served none.
    Every,
    /// About a third, chosen by key and the seed: a leaf both computes
    /// nodes itself and is served others, so a node it computes is built
    /// over records served from other leaves, and a node it is served
    /// was built over records it computed.
    Some(u64),
}

/// What a lookup found.
pub(crate) enum Taken<'a, T: topo::AtRestPolicy + Decide> {
    /// An earlier leaf's result.
    Held(NodeResult<T>),
    /// This leaf computes it ([`Pending`]).
    Pending(Pending<'a, T>),
}

/// **A result this leaf computes**: for the store, or beside it.
pub(crate) enum Pending<'a, T: topo::AtRestPolicy + Decide> {
    /// Nothing held: published through the claim.
    Claim(Claim<'a, T>),
    /// Another leaf is computing it: this leaf uses its own result and
    /// publishes nothing.
    Duplicate(Duplicate<'a, T>),
}

/// **A result this leaf computes while another leaf holds its claim**
/// (module docs): never published, and in a debug build compared with
/// the held result where there is one by the time it is done.
pub(crate) struct Duplicate<'a, T: topo::AtRestPolicy + Decide> {
    store: &'a NodeStore<T>,
    key: StoreKey,
}

/// **A slot this leaf is computing.** Dropped unpublished, it empties
/// the slot, and a later leaf claims it.
pub(crate) struct Claim<'a, T: topo::AtRestPolicy + Decide> {
    store: &'a NodeStore<T>,
    key: Option<StoreKey>,
}

/// What a drive's node store came to at its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NodeStoreSize {
    /// Node results held, one per key: its publisher's.
    pub entries: usize,
    /// Of them, refusals.
    pub refusals: usize,
    /// Leaves replayed without the store because the shape report was
    /// recording decisions when they ran.
    pub unserved_leaves: usize,
}

impl<T: topo::AtRestPolicy + Decide> NodeStore<T> {
    /// An empty store for runs at `seat` ([`super::PriorSeat`]), keyed
    /// by `reads`.
    pub(crate) fn new(reads: Arc<ReadSets>, seat: super::PriorSeat) -> Self {
        Self {
            reads,
            seat,
            slots: Mutex::new(HashMap::new()),
            #[cfg(any(test, feature = "test-support"))]
            forcing: Forcing::None,
        }
    }

    /// **Test support: held entries answered as duplicates** ([`Forcing`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn force_duplicates(&mut self, forcing: Forcing) {
        self.forcing = forcing;
    }

    /// Whether the held entry under `key` is answered as a duplicate.
    fn forced(&self, key: &StoreKey) -> bool {
        #[cfg(any(test, feature = "test-support"))]
        return match self.forcing {
            Forcing::None => false,
            Forcing::Every => true,
            Forcing::Some(seed) => {
                use std::hash::{Hash as _, Hasher as _};
                // A fixed hasher, so a key is chosen alike in every run.
                let mut hasher = std::hash::DefaultHasher::new();
                seed.hash(&mut hasher);
                key.hash(&mut hasher);
                hasher.finish().is_multiple_of(3)
            }
        };
        #[cfg(not(any(test, feature = "test-support")))]
        {
            let _ = key;
            false
        }
    }

    /// What a run handed this store compares itself to.
    pub(crate) fn seat(&self) -> &super::PriorSeat {
        &self.seat
    }

    fn slots(&self) -> MutexGuard<'_, HashMap<StoreKey, Slot<T>>> {
        // A poisoned lock is a leaf that panicked holding it; every
        // write is one whole slot, so what is left is fewer entries,
        // never a wrong one.
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// **The result held under `node`'s keys at `box_`**, a claim to
    /// compute it, or, where another leaf holds the claim, a duplicate.
    pub(crate) fn take(
        &self,
        node: RecipeNodeId,
        content: ContentKey,
        naming: NamingKey,
        box_: &ParamBox,
    ) -> Taken<'_, T> {
        let p4_t = geom_core::p4::on().then(std::time::Instant::now);
        let key = self.reads.key(node, content, naming, box_);
        if p4_t.is_some() {
            p4_note_key(&key);
        }
        let _p4 = P4Take(p4_t);
        let held = {
            let mut slots = self.slots();
            match slots.get(&key) {
                Some(Slot::Held(_)) if self.forced(&key) => {
                    return Taken::Pending(Pending::Duplicate(Duplicate { store: self, key }));
                }
                Some(Slot::Held(result)) => Arc::clone(result),
                Some(Slot::Claimed) => {
                    return Taken::Pending(Pending::Duplicate(Duplicate { store: self, key }));
                }
                None => {
                    slots.insert(key.clone(), Slot::Claimed);
                    return Taken::Pending(Pending::Claim(Claim {
                        store: self,
                        key: Some(key),
                    }));
                }
            }
        };
        Taken::Held(NodeResult::clone(&held))
    }

    /// What the store holds now.
    pub(crate) fn size(&self) -> NodeStoreSize {
        let slots = self.slots();
        let mut size = NodeStoreSize::default();
        for slot in slots.values() {
            if let Slot::Held(result) = slot {
                size.entries += 1;
                size.refusals += usize::from(matches!(**result, NodeResult::Failed(_)));
            }
        }
        size
    }
}

impl<T: topo::AtRestPolicy + Decide> Pending<'_, T> {
    /// **Hands the result this leaf computed to the store**: published
    /// under a claim, compared under a duplicate; neither where the
    /// result carries a door's census ([`bars_the_store`]).
    pub(crate) fn settle(self, result: &NodeResult<T>) {
        let p4_t = geom_core::p4::on().then(std::time::Instant::now);
        self.p4_settle(result);
        if let Some(t) = p4_t {
            geom_core::p4::SETTLE_NS.fetch_add(
                t.elapsed().as_nanos() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
    }

    /// PROBE (probe-4): which kind of pending this is.
    pub(crate) fn p4_kind(&self) -> &'static str {
        match self {
            Self::Claim(_) => "built-claim",
            Self::Duplicate(_) => "built-duplicate",
        }
    }

    fn p4_settle(self, result: &NodeResult<T>) {
        let barred = match result {
            NodeResult::Ok(v) => bars_the_store(core::iter::once(&v.carry)),
            NodeResult::Failed(_) => false,
            // A family is built in each leaf from its members, each an
            // entry of its own, and is never an entry whole.
            NodeResult::Members(_) | NodeResult::Poisoned { .. } => true,
        };
        match self {
            Self::Claim(claim) if !barred => claim.publish(result),
            Self::Duplicate(duplicate) if !barred => duplicate.check(result),
            Self::Claim(_) | Self::Duplicate(_) => {}
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> Claim<'_, T> {
    /// Publishes the result this leaf computed, with its record.
    fn publish(mut self, result: &NodeResult<T>) {
        let Some(key) = self.key.take() else { return };
        let held = Arc::new(result.clone());
        self.store.slots().insert(key, Slot::Held(held));
    }
}

impl<T: topo::AtRestPolicy + Decide> Duplicate<'_, T> {
    /// **The duplicate's result is the held one** (module docs), in a
    /// debug build and where the claim holder has published by now: the
    /// kernel-bug check for "the key is the proof", run where the
    /// schedule could have shown a difference. Compared: the keys, the
    /// verdict rows, escalations and marks a value logged, a refusal's
    /// kind and escalations, and the record (`geom_core::sym::NodeRecord`'s
    /// equality, by content). A refusal's kind is compared as it prints:
    /// `NodeErrorKind` carries the kernel's error types unaltered, and
    /// none of them is `PartialEq`. The geometry is the keys' to vouch
    /// for and is not compared.
    fn check(&self, result: &NodeResult<T>) {
        if !cfg!(debug_assertions) {
            return;
        }
        let held = match self.store.slots().get(&self.key) {
            Some(Slot::Held(held)) => Arc::clone(held),
            Some(Slot::Claimed) | None => return,
        };
        let same = match (&*held, result) {
            (NodeResult::Ok(a), NodeResult::Ok(b)) => {
                (a.content_key, a.naming_key) == (b.content_key, b.naming_key)
                    && a.verdicts == b.verdicts
                    && a.escalations == b.escalations
                    && a.marks == b.marks
                    && a.sym == b.sym
            }
            (NodeResult::Failed(a), NodeResult::Failed(b)) => {
                a.keys == b.keys
                    && format!("{:?}", a.kind) == format!("{:?}", b.kind)
                    && a.escalations == b.escalations
                    && a.sym == b.sym
            }
            _ => false,
        };
        debug_assert!(
            same,
            "two leaves computed two results under one key: {:?}",
            self.key
        );
    }
}

impl<T: topo::AtRestPolicy + Decide> Drop for Claim<'_, T> {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            self.store.slots().remove(&key);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn store() -> NodeStore<f64> {
        NodeStore::new(
            Arc::new(ReadSets {
                reads: BTreeMap::new(),
                rebuild: BTreeSet::new(),
            }),
            super::super::PriorSeat {
                document: crate::ident::DocumentId::derive("node-store-schedule"),
                twist: None,
                symbols: false,
                boolean_sweep: topo::SweepStrategy::Realized,
                table: None,
            },
        )
    }

    /// **A claim holder that nests a parallel map while another leaf
    /// reaches its key finishes.** On a one-thread pool the holder's
    /// map runs its second item itself, which is the case a stealing
    /// holder meets on any pool: a leaf that reaches the held key there
    /// is on the holder's own stack, under the claim. It computes a
    /// duplicate and returns, so the holder publishes. Bounded, so a
    /// regression is a red row and not a stuck suite.
    ///
    /// Mutant: a lookup that waits for a claimed slot to be published
    /// never returns here.
    #[test]
    fn a_holder_that_nests_a_parallel_map_finishes_while_another_leaf_reaches_its_key() {
        let (done, finished) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let store = store();
            let node = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
            let box_ = ParamBox::from_axes(BTreeMap::new());
            let key = || store.take(node, ContentKey(1), NamingKey(2), &box_);
            let pool = rayon::ThreadPoolBuilder::new()
                .num_threads(1)
                .build()
                .expect("a one-thread pool");
            let (holder, other) = pool.install(|| {
                let Taken::Pending(Pending::Claim(claim)) = key() else {
                    panic!("the first leaf claims the key")
                };
                let reached = geom_core::k_stats::par_map(vec![false, true], |looks| {
                    looks && matches!(key(), Taken::Pending(Pending::Duplicate(_)))
                });
                let other = reached[1];
                claim.publish(&NodeResult::Poisoned {
                    through: RecipeNodeId::new(0, test_utils::refusal::tagged(2)),
                });
                (true, other)
            });
            let served = matches!(key(), Taken::Held(_));
            let _ = done.send((holder, other, served));
        });
        let (holder, other, served) = finished
            .recv_timeout(std::time::Duration::from_secs(20))
            .expect("the holder finished: no leaf waited on its claim");
        assert!(holder, "the holder published");
        assert!(other, "the other leaf computed a duplicate");
        assert!(served, "a later leaf is served the published result");
    }

    /// **A claim dropped unpublished leaves no entry and no stuck
    /// claim**: a canceled or unwinding holder empties its slot, and the
    /// next leaf claims it.
    #[test]
    fn a_claim_dropped_unpublished_is_claimed_again() {
        let store = store();
        let node = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
        let box_ = ParamBox::from_axes(BTreeMap::new());
        let key = || store.take(node, ContentKey(1), NamingKey(2), &box_);
        let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _claim = key();
            panic!("the holder's own failure");
        }));
        assert!(unwound.is_err());
        assert!(
            matches!(key(), Taken::Pending(Pending::Claim(_))),
            "the next leaf claims it"
        );
        assert_eq!(store.size().entries, 0, "and nothing was held");
    }
}
