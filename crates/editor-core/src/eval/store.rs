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
//! # The key, and why it is the proof
//!
//! [`StoreKey`]: the node's id, its content key, its naming key, and the
//! leaf box's brackets on the node's READ SET, by bits. The read set is
//! [`Doc::free_reads`]'s, transitive through definitions and through
//! every operation the node reads ([`Doc::upstream_of`], the edges the
//! schedule runs on), and the whole box for a clearance, whose verifier
//! reads the `f64` rebuild at the box's midpoint ([`super::wire::Witnessing`]).
//!
//! Inside one drive the document is fixed, so every value a node can
//! read, through a read [`super::wire::seen_reads`] lists or any other
//! the op makes, is a function of the document and those brackets: two
//! leaves with equal brackets on the read set hold equal inputs at the
//! node whatever the op reads
//! (`work/boxfinish/a-nodes-op-and-its-keys-walk-its-reads-separately`
//! asks the narrower question of the content key alone). The brackets
//! are also what a node's decisions read of the box: the symbolic
//! tier's early walk reads the brackets of the parameters a form
//! reaches, every one of which is a free variable the node reads, and
//! the content key hashes no bracket (`geom_core::sym::NodeRecord`).
//! The content and naming keys are the evaluator's memo key; beside the
//! brackets they add, inside one drive, only the member a family's step
//! is (`members::member_key`), which no bracket names.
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

//! # What is not served
//!
//! - A node that instantiates a part: its keys name the part by
//!   reference alone, and the part's run is entered in each replay.
//! - Anything of a nested document, which takes no prior.
//! - Anything under another expression table than the drive's
//!   ([`super::PriorRefusal::Table`]), a deferring session's included:
//!   it is always on a table of its own.
//! - Anything while the shape report records decisions: a served node
//!   pushes no row (`geom_core::sym::reports_decisions`). The drive
//!   installs no store then.
//! - A value that carries a door's census, or a node that reads one
//!   (`Carry::touches_census`): a census runs once, where its first
//!   reader asks for it, and logs and counts in that reader, so it is
//!   built in every leaf with every reader of it.
//! - A failure before the node's keys: there is nothing to look it up
//!   by, and nothing ran that a store would save.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::{ContentKey, NamingKey, NodeResult};
use crate::analysis::ParamBox;
use crate::doc::Doc;
use crate::node::Node;
use crate::{ProfileProgram, RecipeNodeId, VarId};
use geom_core::predicate::Decide;

/// **What each node of a document reads of a box**: the free variables
/// it reads, or the whole box. One per drive, shared by the store and
/// by the drive's count of distinct results, so the two key a result
/// alike.
#[derive(Debug)]
pub(crate) struct ReadSets {
    reads: BTreeMap<RecipeNodeId, BTreeSet<VarId>>,
    whole: BTreeSet<RecipeNodeId>,
}

impl ReadSets {
    /// Every node of `doc`: [`Doc::free_reads`], and the whole box for a
    /// clearance assertion.
    pub(crate) fn of(doc: &Doc<ProfileProgram>) -> Self {
        let reads = doc.free_reads();
        let whole = reads
            .keys()
            .copied()
            .filter(|&id| {
                matches!(
                    doc.node(id),
                    Some(Node::Assertion(claim))
                        if matches!(claim, crate::measure::Claim::Clearance { .. })
                )
            })
            .collect();
        Self { reads, whole }
    }

    /// The read set of `node`.
    pub(crate) fn reads(&self, node: RecipeNodeId) -> Option<&BTreeSet<VarId>> {
        self.reads.get(&node)
    }

    /// **The key a result of `node` is held under** at `box_`.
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
        let brackets = if geom_core::sym::review_mutant("no_brackets") {
            Box::default()
        } else if self.whole.contains(&node) {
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
    /// The box's brackets on the read set, by bits.
    brackets: Box<[(VarId, u64, u64)]>,
}

/// REVIEW PROBE (not for merge): `CAD_PROBE_FORCE_DUP=<seed>` answers
/// about a third of held lookups, chosen by the key and the seed, as
/// duplicates.
fn probe_forced(key: &StoreKey) -> bool {
    use std::hash::{Hash as _, Hasher as _};
    static SEED: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    let Some(seed) = *SEED.get_or_init(|| {
        std::env::var("CAD_PROBE_FORCE_DUP")
            .ok()
            .and_then(|s| s.parse().ok())
    }) else {
        return false;
    };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    seed.hash(&mut h);
    key.hash(&mut h);
    h.finish() % 3 == 0
}

/// One slot of the store.
enum Slot<T: topo::AtRestPolicy + Decide> {
    /// A leaf is computing it.
    Claimed,
    /// The result, with its record.
    Held(Box<NodeResult<T>>),
}

/// **One drive's node results** (module docs).
pub(crate) struct NodeStore<T: topo::AtRestPolicy + Decide> {
    reads: Arc<ReadSets>,
    seat: super::PriorSeat,
    slots: Mutex<HashMap<StoreKey, Slot<T>>>,
}

/// What a lookup found.
pub(crate) enum Taken<'a, T: topo::AtRestPolicy + Decide> {
    /// An earlier leaf's result.
    Held(NodeResult<T>),
    /// Nothing: this leaf computes it, and publishes it through the
    /// claim.
    Claim(Claim<'a, T>),
    /// Another leaf is computing it: this leaf computes it too, uses its
    /// own result, and publishes nothing.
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
/// the slot and wakes the waiters.
pub(crate) struct Claim<'a, T: topo::AtRestPolicy + Decide> {
    store: &'a NodeStore<T>,
    key: Option<StoreKey>,
}

/// What the store came to at the drive's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NodeStoreSize {
    /// Node results held: each computed once.
    pub entries: usize,
    /// Of them, refusals.
    pub refusals: usize,
}

impl<T: topo::AtRestPolicy + Decide> NodeStore<T> {
    /// An empty store for runs at `seat` ([`super::PriorSeat`]), keyed
    /// by `reads`.
    pub(crate) fn new(reads: Arc<ReadSets>, seat: super::PriorSeat) -> Self {
        Self {
            reads,
            seat,
            slots: Mutex::new(HashMap::new()),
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
        let key = self.reads.key(node, content, naming, box_);
        let mut slots = self.slots();
        match slots.get(&key) {
            // REVIEW PROBE (not for merge): a held slot answered as if it
            // had been claimed at this lookup and published by the time
            // the duplicate is checked, which is a schedule a parallel
            // drive can take at any node.
            Some(Slot::Held(_)) if probe_forced(&key) => {
                Taken::Duplicate(Duplicate { store: self, key })
            }
            Some(Slot::Held(result)) => Taken::Held(NodeResult::clone(result)),
            Some(Slot::Claimed) => Taken::Duplicate(Duplicate { store: self, key }),
            None => {
                slots.insert(key.clone(), Slot::Claimed);
                Taken::Claim(Claim {
                    store: self,
                    key: Some(key),
                })
            }
        }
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

impl<T: topo::AtRestPolicy + Decide> Claim<'_, T> {
    /// Publishes the result this leaf computed, with its record.
    pub(crate) fn publish(mut self, result: &NodeResult<T>) {
        let Some(key) = self.key.take() else { return };
        let mut slots = self.store.slots();
        slots.insert(key, Slot::Held(Box::new(result.clone())));
    }
}

impl<T: topo::AtRestPolicy + Decide> Duplicate<'_, T> {
    /// **The duplicate's result is the held one** (module docs), in a
    /// debug build and where the claim holder has published by now: the
    /// kernel-bug check for "the key is the proof", run where the
    /// schedule could have shown a difference. Compared: the keys, the
    /// verdict rows, escalations and marks a value logged (a refusal's
    /// kind as it prints, and its escalations), and the record
    /// (`geom_core::sym::NodeRecord`'s equality); the geometry is the
    /// keys' to vouch for and is not compared.
    pub(crate) fn check(&self, result: &NodeResult<T>) {
        if !cfg!(debug_assertions) {
            return;
        }
        let slots = self.store.slots();
        let Some(Slot::Held(held)) = slots.get(&self.key) else {
            return;
        };
        let same = match (&**held, result) {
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
        // REVIEW PROBE (not for merge): which comparison differs.
        let which = match (&**held, result) {
            (NodeResult::Ok(a), NodeResult::Ok(b)) => format!(
                "keys {} verdicts {} escalations {} marks {} record {}\nheld record {:?}\nown record {:?}",
                (a.content_key, a.naming_key) == (b.content_key, b.naming_key),
                a.verdicts == b.verdicts,
                a.escalations == b.escalations,
                a.marks == b.marks,
                a.sym == b.sym,
                a.sym,
                b.sym
            ),
            (NodeResult::Failed(a), NodeResult::Failed(b)) => format!(
                "keys {} kind {} escalations {} record {}\nheld record {:?}\nown record {:?}",
                a.keys == b.keys,
                format!("{:?}", a.kind) == format!("{:?}", b.kind),
                a.escalations == b.escalations,
                a.sym == b.sym,
                a.sym,
                b.sym
            ),
            _ => "one a value, one a refusal".to_string(),
        };
        debug_assert!(
            same,
            "two leaves computed two results under one key: {:?}\n{which}",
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
                whole: BTreeSet::new(),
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
                let Taken::Claim(claim) = key() else {
                    panic!("the first leaf claims the key")
                };
                let reached = geom_core::k_stats::par_map(vec![false, true], |looks| {
                    looks && matches!(key(), Taken::Duplicate(_))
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
        assert!(matches!(key(), Taken::Claim(_)), "the next leaf claims it");
        assert_eq!(store.size().entries, 0, "and nothing was held");
    }
}
