//! **Which variable reads which output** ([`OutputPorts`]).

use std::collections::BTreeMap;

use crate::VarId;
use crate::node::RecipeNodeId;

/// **Every output variable of an evaluated document and the port that
/// defines it**, read by the variable and by the node: a question of one
/// node reads that node's ports, and not the document's.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct OutputPorts {
    by_var: BTreeMap<VarId, (RecipeNodeId, u8)>,
    /// Each node's outputs, in port order.
    by_node: BTreeMap<RecipeNodeId, Vec<(u8, VarId)>>,
}

impl OutputPorts {
    /// The node and the port that define `var`.
    pub(crate) fn get(&self, var: &VarId) -> Option<&(RecipeNodeId, u8)> {
        self.by_var.get(var)
    }

    /// The outputs of `node`, each with its port, in port order.
    pub(crate) fn of_node(&self, node: RecipeNodeId) -> &[(u8, VarId)] {
        self.by_node.get(&node).map_or(&[], Vec::as_slice)
    }
}

impl FromIterator<(VarId, (RecipeNodeId, u8))> for OutputPorts {
    fn from_iter<I: IntoIterator<Item = (VarId, (RecipeNodeId, u8))>>(ports: I) -> Self {
        let by_var: BTreeMap<_, _> = ports.into_iter().collect();
        let mut by_node: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (&var, &(node, port)) in &by_var {
            by_node.entry(node).or_default().push((port, var));
        }
        for ports in by_node.values_mut() {
            ports.sort_unstable();
        }
        Self { by_var, by_node }
    }
}
