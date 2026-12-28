//! **Which variable reads which output** ([`OutputPorts`]).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::VarId;
use crate::node::RecipeNodeId;

/// **The outputs of each node, each with its port, in port order**: the
/// table that a document keeps ([`crate::Doc::outputs`]) and that its
/// evaluation shares.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct NodePorts(BTreeMap<RecipeNodeId, Vec<(u8, VarId)>>);

impl NodePorts {
    /// The table of `ports`, each output variable's node and port.
    pub(crate) fn of(ports: &BTreeMap<VarId, (RecipeNodeId, u8)>) -> Self {
        let mut by_node: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (&var, &(node, port)) in ports {
            by_node.entry(node).or_default().push((port, var));
        }
        for ports in by_node.values_mut() {
            ports.sort_unstable();
        }
        Self(by_node)
    }

    /// The outputs of `node`.
    pub(crate) fn of_node(&self, node: RecipeNodeId) -> &[(u8, VarId)] {
        self.0.get(&node).map_or(&[], Vec::as_slice)
    }
}

/// **Every output variable of an evaluated document and the port that
/// defines it**, read by the variable and by the node: a question of one
/// node reads that node's ports, and not the document's.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct OutputPorts {
    by_var: BTreeMap<VarId, (RecipeNodeId, u8)>,
    by_node: Arc<NodePorts>,
}

impl OutputPorts {
    /// `doc`'s.
    pub(crate) fn of<P: crate::program::ProfilePayload>(doc: &crate::Doc<P>) -> Self {
        Self {
            by_var: doc.output_ports(),
            by_node: Arc::clone(doc.node_ports()),
        }
    }

    /// The ports `by_var`, of no document.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn hand_built(by_var: BTreeMap<VarId, (RecipeNodeId, u8)>) -> Self {
        Self {
            by_node: Arc::new(NodePorts::of(&by_var)),
            by_var,
        }
    }

    /// The node and the port that define `var`.
    pub(crate) fn get(&self, var: &VarId) -> Option<&(RecipeNodeId, u8)> {
        self.by_var.get(var)
    }

    /// The outputs of `node`, each with its port, in port order.
    pub(crate) fn of_node(&self, node: RecipeNodeId) -> &[(u8, VarId)] {
        self.by_node.of_node(node)
    }
}
