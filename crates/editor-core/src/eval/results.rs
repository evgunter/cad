//! **A reader's results**: the results a node is evaluated over, read
//! by node id. A running evaluation's are the places its nodes settle in
//! ([`Slots`]), read by one node and only at what that node reads; a
//! finished one's are its map. A member's results (`members::Overlay`)
//! stand over another reader's results with a few entries replaced, and
//! hold those entries alone: an entry they do not replace is read where
//! it stands.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use geom_core::Decide;

use super::NodeResult;
use crate::node::RecipeNodeId;

/// A run's results, by node: each shared by the run in progress, the
/// evaluation it becomes, and the memo of a run after it.
pub(in crate::eval) type Settled<T> = BTreeMap<RecipeNodeId, Arc<NodeResult<T>>>;

/// **The places a run's nodes settle in**: one for each node the run
/// schedules, filled once, by the step that evaluates the node, and read
/// without a lock by the nodes that read it.
pub(in crate::eval) struct Slots<T: topo::AtRestPolicy + Decide> {
    slots: BTreeMap<RecipeNodeId, Slot<T>>,
}

impl<T: topo::AtRestPolicy + Decide> core::fmt::Debug for Slots<T> {
    /// The nodes, and which have settled.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_map()
            .entries((self.slots.iter()).map(|(id, slot)| (id, slot.result.get().is_some())))
            .finish()
    }
}

struct Slot<T: topo::AtRestPolicy + Decide> {
    result: OnceLock<Arc<NodeResult<T>>>,
    /// What the node reads, itself scheduled ([`crate::Doc::upstream_of`]).
    reads: Vec<RecipeNodeId>,
}

impl<T: topo::AtRestPolicy + Decide> Slots<T> {
    /// A place for each node, with what it reads.
    pub(in crate::eval) fn new(
        nodes: impl IntoIterator<Item = (RecipeNodeId, Vec<RecipeNodeId>)>,
    ) -> Self {
        let slot = |reads| Slot {
            result: OnceLock::new(),
            reads,
        };
        Self {
            slots: (nodes.into_iter())
                .map(|(id, reads)| (id, slot(reads)))
                .collect(),
        }
    }

    /// `id` settles as `result`.
    pub(in crate::eval) fn settle(&self, id: RecipeNodeId, result: Arc<NodeResult<T>>) {
        let slot = self.slots.get(&id).map(|slot| slot.result.set(result));
        assert!(
            matches!(slot, Some(Ok(()))),
            "a scheduled node settles once: {id:?}"
        );
    }

    /// Everything `reader` reads, directly or through others.
    pub(in crate::eval) fn beneath(
        &self,
        reader: RecipeNodeId,
    ) -> std::collections::BTreeSet<RecipeNodeId> {
        let mut seen = std::collections::BTreeSet::new();
        let mut next = self.reads(reader).to_vec();
        while let Some(id) = next.pop() {
            if seen.insert(id) {
                next.extend(self.reads(id));
            }
        }
        seen
    }

    fn reads(&self, id: RecipeNodeId) -> &[RecipeNodeId] {
        self.slots.get(&id).map_or(&[], |slot| &slot.reads)
    }

    /// `id`'s result, as `reader` reads it: `None` for a node the run
    /// does not schedule.
    ///
    /// # Panics
    ///
    /// Where `reader` does not read `id`, directly or through others:
    /// whether `id` had settled would then be the schedule's to say.
    fn read(&self, reader: RecipeNodeId, id: RecipeNodeId) -> Option<&NodeResult<T>> {
        let slot = self.slots.get(&id)?;
        assert!(
            self.reads(reader).contains(&id) || self.beneath(reader).contains(&id),
            "{reader:?} reads the result of {id:?}, which is not upstream of it"
        );
        let result = slot.result.get();
        assert!(
            result.is_some(),
            "{reader:?} runs before {id:?}, which it reads"
        );
        result.map(|result| &**result)
    }
}

/// **The results a reader reads**, by node id ([`Self::get`]): a map,
/// or another reader's results with some entries replaced.
#[derive(Debug)]
pub(crate) struct Results<'a, T: topo::AtRestPolicy + Decide> {
    under: Under<'a, T>,
    /// The entries standing in for `under`'s.
    over: BTreeMap<RecipeNodeId, NodeResult<T>>,
}

#[derive(Debug)]
enum Under<'a, T: topo::AtRestPolicy + Decide> {
    Map(&'a Settled<T>),
    Slots(&'a Slots<T>, RecipeNodeId),
    Results(&'a Results<'a, T>),
}

impl<'a, T: topo::AtRestPolicy + Decide> Results<'a, T> {
    /// `map` as it stands.
    pub(in crate::eval) fn of(map: &'a Settled<T>) -> Self {
        Self {
            under: Under::Map(map),
            over: BTreeMap::new(),
        }
    }

    /// `slots`, as the node `reader` of the running evaluation reads
    /// them.
    pub(in crate::eval) fn read_by(slots: &'a Slots<T>, reader: RecipeNodeId) -> Self {
        Self {
            under: Under::Slots(slots, reader),
            over: BTreeMap::new(),
        }
    }

    /// `under` with each of `over` standing in for its entry.
    pub(in crate::eval) fn over(
        under: &'a Results<'a, T>,
        over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    ) -> Self {
        Self {
            under: Under::Results(under),
            over,
        }
    }

    /// The result `id` reads as, if any.
    pub(in crate::eval) fn get(&self, id: &RecipeNodeId) -> Option<&NodeResult<T>> {
        if let Some(result) = self.over.get(id) {
            return Some(result);
        }
        match &self.under {
            Under::Map(map) => map.get(id).map(|result| &**result),
            Under::Slots(slots, reader) => slots.read(*reader, *id),
            Under::Results(results) => results.get(id),
        }
    }

    /// How many entries this reader holds of its own, standing in for
    /// what it stands over: for the tests of the doors that build one.
    #[cfg(test)]
    pub(crate) fn replaced(&self) -> usize {
        self.over.len()
    }
}
