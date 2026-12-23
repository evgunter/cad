//! **What a document keeps of itself** ([`Kept`]): the answers to the
//! questions asked of its nodes and variables one node at a time (which
//! variables a node defines, which space its body is in, which indices it
//! reaches), each table built in one walk the first time any of them is
//! asked. A reader that asks of every node pays for the walk once.
//!
//! A table is derived from the nodes and the variables alone, so it is
//! stale exactly when one of those is written. [`Table`] admits no
//! writer but [`Doc::nodes_mut`] and [`Doc::vars_mut`], and each drops
//! every table before it hands the map out.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::copies::CopyIndex;
use crate::doc::Doc;
use crate::node::{Node, RecipeNodeId};
use crate::repetition::{Binders, Reaches};
use crate::var::{Var, VarId};

/// **A document's nodes, or its variables**: the map they are to every
/// reader, written only through [`Doc::nodes_mut`] and
/// [`Doc::vars_mut`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Table<K, V>(BTreeMap<K, V>);

impl<K, V> From<BTreeMap<K, V>> for Table<K, V> {
    fn from(map: BTreeMap<K, V>) -> Self {
        Self(map)
    }
}

impl<K, V> core::ops::Deref for Table<K, V> {
    type Target = BTreeMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'t, K, V> IntoIterator for &'t Table<K, V> {
    type Item = (&'t K, &'t V);
    type IntoIter = std::collections::btree_map::Iter<'t, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

/// **The tables a document keeps**, each built the first time it is asked
/// for. Derived from the document and no part of it: two documents are
/// equal whatever either has been asked, and a clone starts with none.
#[derive(Default)]
pub(crate) struct Kept {
    /// What each placement copies ([`Doc::copy_index`]).
    pub(crate) copies: OnceLock<CopyIndex>,
    /// The variables each node defines ([`Doc::outputs`]), by port.
    pub(crate) outputs: OnceLock<BTreeMap<RecipeNodeId, Vec<(u8, VarId)>>>,
    /// The binders ([`Doc::binders`]).
    pub(crate) binders: OnceLock<Binders>,
    /// The indices each variable and each operation reaches
    /// ([`Doc::var_reach`], [`Doc::node_reach`]).
    pub(crate) reaches: OnceLock<Reaches>,
    /// The space each node's body is in ([`Doc::node_space`]).
    pub(crate) spaces: OnceLock<BTreeMap<RecipeNodeId, VarId>>,
}

impl Clone for Kept {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Kept {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl core::fmt::Debug for Kept {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("_")
    }
}

impl<P> Doc<P> {
    /// The nodes, to write: every table kept of the document goes.
    pub(crate) fn nodes_mut(&mut self) -> &mut BTreeMap<RecipeNodeId, Node<P>> {
        self.kept = Kept::default();
        &mut self.nodes.0
    }

    /// The variables, to write: every table kept of the document goes.
    pub(crate) fn vars_mut(&mut self) -> &mut BTreeMap<VarId, Var> {
        self.kept = Kept::default();
        &mut self.vars.0
    }

    /// The variables `node` defines, each with its port, in port order.
    pub(crate) fn ports_of(&self, node: RecipeNodeId) -> &[(u8, VarId)] {
        let outputs = self.kept.outputs.get_or_init(|| {
            let mut outputs: BTreeMap<RecipeNodeId, Vec<(u8, VarId)>> = BTreeMap::new();
            for (&id, var) in &self.vars {
                if let Some((node, port)) = var.def().output() {
                    outputs.entry(node).or_default().push((port, id));
                }
            }
            for ports in outputs.values_mut() {
                ports.sort_unstable();
            }
            outputs
        });
        outputs.get(&node).map_or(&[], Vec::as_slice)
    }
}
