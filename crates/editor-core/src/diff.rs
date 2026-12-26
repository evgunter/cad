//! Structural document diff (spec D7): node-granular adds/removes/
//! changes plus variable and metadata deltas — the primitive PR 6's
//! `SetTolerance` audit and the naming layer's edit diagnosis will
//! consume. Deliberately NO expression-level cleverness yet.

use crate::doc::Doc;
use crate::node::RecipeNodeId;
use crate::var::VarId;

/// One node-level difference (spec D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeChange {
    /// Present in `other`, absent in `self`.
    Added(RecipeNodeId),
    /// Present in `self`, absent in `other`.
    Removed(RecipeNodeId),
    /// Present in both with unequal payloads.
    Changed(RecipeNodeId),
}

/// The structural difference between two documents (spec D7).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DocDiff {
    /// Node-level changes in id order, which is the order the nodes were
    /// inserted in: `self`'s nodes, then the ones `other` added.
    pub nodes: Vec<NodeChange>,
    /// Variables added, removed, or whose definition changed — `self`'s,
    /// then the ones `other` added, each in id order, as [`Self::nodes`]
    /// is ordered — then every defined
    /// variable whose definition reads one of them, directly or through
    /// other definitions, in definition order. A name is not a
    /// definition: a variable whose name alone moved is not here (VR2).
    pub vars: Vec<VarId>,
    /// Whether recorded ε differs (bit comparison; ε edits are PR 6).
    pub epsilon_changed: bool,
    /// Whether the metadata maps differ.
    pub metadata_changed: bool,
    /// Whether the appearance stores differ (attribute values are
    /// float-free, so structural comparison is bit comparison).
    pub appearance_changed: bool,
    /// Nodes whose label was added, removed, or changed, in the order
    /// [`Self::nodes`] uses.
    pub labels: Vec<RecipeNodeId>,
    /// Whether the product slot reads another variable, or one where the
    /// other document delivers none.
    pub product_changed: bool,
    /// Profiles whose drawing holds other values that it read, in id
    /// order. A number drawn elsewhere is among [`Self::vars`].
    pub drawings: Vec<RecipeNodeId>,
}

impl DocDiff {
    /// True when the documents are equal at this diff's granularity.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
            && self.vars.is_empty()
            && !self.epsilon_changed
            && !self.metadata_changed
            && !self.appearance_changed
            && self.labels.is_empty()
            && !self.product_changed
            && self.drawings.is_empty()
    }
}

impl<P: PartialEq + crate::program::ProfilePayload> Doc<P> {
    /// Node-granular structural diff, `self` → `other` (spec D7).
    pub fn diff(&self, other: &Doc<P>) -> DocDiff {
        let mut nodes = Vec::new();
        for (&id, node) in self.nodes.iter() {
            match other.nodes.get(&id) {
                None => nodes.push(NodeChange::Removed(id)),
                // BIT comparison (review non-blocker): diff is the
                // future SetTolerance-audit substrate and must not be
                // bit-blind — a 0.0 → -0.0 payload change is Changed.
                Some(theirs) if !theirs.bit_eq(node) => nodes.push(NodeChange::Changed(id)),
                Some(_) => {}
            }
        }
        for &id in other.nodes.keys() {
            if !self.nodes.contains_key(&id) {
                nodes.push(NodeChange::Added(id));
            }
        }
        let mut vars: Vec<VarId> = self
            .vars
            .keys()
            .filter(|id| {
                let ours = self.vars.get(id);
                !other
                    .vars
                    .get(id)
                    .is_some_and(|theirs| ours.is_some_and(|var| theirs.bit_eq(var)))
            })
            .chain(other.vars.keys().filter(|id| !self.vars.contains_key(id)))
            .copied()
            .collect();
        // Closed over definitions: a defined variable whose definition
        // reads a moved variable, directly or through others, moved
        // with it, so a reader of `h := 2·w` is dirty when `w` moves.
        // Over `other` alone: a definition `self` holds that `other`
        // does not hold bit-equal moved itself, and one it does hold is
        // met here.
        let mut moved: std::collections::BTreeSet<VarId> = vars.iter().copied().collect();
        for id in other.definition_order() {
            if !moved.contains(&id) && other.definition_reads(id).iter().any(|r| moved.contains(r))
            {
                moved.insert(id);
                vars.push(id);
            }
        }
        let label_moved = |id: &RecipeNodeId| self.labels.get(id) != other.labels.get(id);
        let mut labels: Vec<RecipeNodeId> = Vec::new();
        for &id in self.nodes.keys().chain(other.nodes.keys()) {
            if label_moved(&id) && !labels.contains(&id) {
                labels.push(id);
            }
        }
        let drawings: std::collections::BTreeSet<RecipeNodeId> = (self.drawings.keys())
            .chain(other.drawings.keys())
            .filter(
                |&at| match (self.drawings.get(at), other.drawings.get(at)) {
                    (Some(ours), Some(theirs)) => !ours.bit_eq(theirs),
                    _ => true,
                },
            )
            .copied()
            .collect();
        DocDiff {
            nodes,
            vars,
            epsilon_changed: self.epsilon.to_bits() != other.epsilon.to_bits(),
            metadata_changed: self.metadata != other.metadata,
            appearance_changed: self.appearance != other.appearance,
            labels,
            product_changed: self.product != other.product,
            drawings: drawings.into_iter().collect(),
        }
    }
}
