//! **A reader's results**: the results a node is evaluated over, read
//! by node id. The walk's own map is one; a member's results
//! (`members::Overlay`) and a projected read's (`wire::with_replaced`)
//! stand over another reader's results with a few entries replaced, and
//! hold those entries alone: an entry they do not replace is read where
//! it stands.

use std::collections::BTreeMap;

use geom_core::Decide;

use super::NodeResult;
use crate::node::RecipeNodeId;

/// **The results a reader reads**, by node id ([`Self::get`]): a map,
/// or another reader's results with some entries replaced.
#[derive(Debug)]
pub(crate) struct Results<'a, T: topo::AtRestPolicy + Decide> {
    under: Under<'a, T>,
    /// The entries standing in for `under`'s.
    over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    sees: Sees,
}

#[derive(Debug)]
enum Under<'a, T: topo::AtRestPolicy + Decide> {
    Map(&'a BTreeMap<RecipeNodeId, NodeResult<T>>),
    Results(&'a Results<'a, T>),
}

/// Which of `under`'s entries a reader sees where `over` holds none.
#[derive(Debug, Clone, Copy)]
enum Sees {
    Every,
    /// Its values and its poisoned entries: a failed entry and a family
    /// read as absent.
    Standing,
}

impl<'a, T: topo::AtRestPolicy + Decide> Results<'a, T> {
    /// `map` as it stands.
    pub(crate) fn of(map: &'a BTreeMap<RecipeNodeId, NodeResult<T>>) -> Self {
        Self::over_map(map, BTreeMap::new())
    }

    /// `map` with each of `over` standing in for its entry.
    pub(crate) fn over_map(
        map: &'a BTreeMap<RecipeNodeId, NodeResult<T>>,
        over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    ) -> Self {
        Self {
            under: Under::Map(map),
            over,
            sees: Sees::Every,
        }
    }

    /// `under` with each of `over` standing in for its entry.
    pub(crate) fn over(
        under: &'a Results<'a, T>,
        over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    ) -> Self {
        Self {
            under: Under::Results(under),
            over,
            sees: Sees::Every,
        }
    }

    /// `under`'s values and poisoned entries, each of `over` standing in
    /// for its entry: a failed entry and a family of `under`'s read as
    /// absent.
    pub(crate) fn standing(
        under: &'a Results<'a, T>,
        over: BTreeMap<RecipeNodeId, NodeResult<T>>,
    ) -> Self {
        Self {
            under: Under::Results(under),
            over,
            sees: Sees::Standing,
        }
    }

    /// The result `id` reads as, if any.
    pub(crate) fn get(&self, id: &RecipeNodeId) -> Option<&NodeResult<T>> {
        if let Some(result) = self.over.get(id) {
            return Some(result);
        }
        let under = match self.under {
            Under::Map(map) => map.get(id),
            Under::Results(results) => results.get(id),
        }?;
        match (self.sees, under) {
            (Sees::Standing, NodeResult::Failed(_) | NodeResult::Members(_)) => None,
            (Sees::Every | Sees::Standing, _) => Some(under),
        }
    }

    /// How many entries this reader holds of its own, standing in for
    /// what it stands over: for the tests of the doors that build one.
    #[cfg(test)]
    pub(crate) fn replaced(&self) -> usize {
        self.over.len()
    }
}
