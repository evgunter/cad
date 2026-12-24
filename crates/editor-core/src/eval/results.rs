//! **A reader's results**: the results a node is evaluated over, read
//! by node id. The walk's own map is one; a member's results
//! (`members::Overlay`) stand over another reader's results with a few
//! entries replaced, and hold those entries alone: an entry they do not
//! replace is read where it stands.

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_core::Decide;

use super::NodeResult;
use crate::node::RecipeNodeId;

/// A run's results, by node: each shared by the run that made it, what
/// is handed out of it, and the memo of a run after it.
pub(in crate::eval) type Settled<T> = BTreeMap<RecipeNodeId, Arc<NodeResult<T>>>;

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
    Results(&'a Results<'a, T>),
}

impl<'a, T: topo::AtRestPolicy + Decide> Results<'a, T> {
    /// `map` as it stands.
    pub(in crate::eval) fn of(map: &'a Settled<T>) -> Self {
        Self::over_map(map, BTreeMap::new())
    }

    /// `map` with each of `over` standing in for its entry.
    pub(in crate::eval) fn over_map(
        map: &'a Settled<T>,
        over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    ) -> Self {
        Self {
            under: Under::Map(map),
            over,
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
        match self.under {
            Under::Map(map) => map.get(id).map(|result| &**result),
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
