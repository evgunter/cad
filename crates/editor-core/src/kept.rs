//! **What a document keeps of itself** ([`Kept`]): the answers to the
//! questions asked of its nodes and variables one node at a time (which
//! variables a node defines, which space its body is in, which indices it
//! reaches), each table built in one walk the first time any of them is
//! asked. A reader that asks of every node pays for the walk once.
//!
//! A table is derived from the nodes, the variables and the variables'
//! names alone, so it can be stale only once one of those is written.
//! [`Table`] admits no writer but [`Doc::nodes_mut`], [`Doc::vars_mut`]
//! and [`Doc::var_names_mut`], and each drops every table before it hands
//! the map out.

use std::collections::btree_map::{self, BTreeMap};
use std::sync::OnceLock;

use crate::copies::CopyIndex;
use crate::doc::{Doc, ReadIndex, VarName};
use crate::expr::VarEnv;
use crate::node::{Node, RecipeNodeId};
use crate::repetition::{Binders, Reaches};
use crate::var::{Var, VarId};

/// **A document's nodes, its variables, or their names**: the map they
/// are to every reader, written only through [`Doc::nodes_mut`],
/// [`Doc::vars_mut`] and [`Doc::var_names_mut`].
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

/// The walks of a whole table, in place of the map's own, so that a test
/// can count them ([`walked`]).
impl<K, V> Table<K, V> {
    /// The map itself, for a reader outside the crate to walk.
    pub(crate) fn whole(&self) -> &BTreeMap<K, V> {
        walked(self.0.len());
        &self.0
    }

    pub(crate) fn iter(&self) -> btree_map::Iter<'_, K, V> {
        walked(self.0.len());
        self.0.iter()
    }

    pub(crate) fn keys(&self) -> btree_map::Keys<'_, K, V> {
        walked(self.0.len());
        self.0.keys()
    }

    pub(crate) fn values(&self) -> btree_map::Values<'_, K, V> {
        walked(self.0.len());
        self.0.values()
    }
}

impl<'t, K, V> IntoIterator for &'t Table<K, V> {
    type Item = (&'t K, &'t V);
    type IntoIter = btree_map::Iter<'t, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static WALKED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// A walk of a table of `entries` began: counted for
/// [`crate::test_support::entries_walked`], and nothing otherwise.
#[inline]
fn walked(entries: usize) {
    #[cfg(any(test, feature = "test-support"))]
    WALKED.with(|walked| walked.set(walked.get() + entries));
    #[cfg(not(any(test, feature = "test-support")))]
    let _ = entries;
}

/// The entries every walk on this thread has covered so far.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn entries_walked() -> usize {
    WALKED.with(core::cell::Cell::get)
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
    /// Who reads each node ([`Doc::read_index`]).
    pub(crate) reads: OnceLock<ReadIndex>,
    /// The placements copying each variable ([`Doc::placements_of_var`]).
    pub(crate) copied: OnceLock<BTreeMap<VarId, Vec<RecipeNodeId>>>,
    /// Every variable's value at `f64` ([`Doc::nominal_env`]), which
    /// reads the names: a refusal says a named variable by its name and
    /// an anonymous one by what it is written as.
    pub(crate) env: OnceLock<VarEnv<f64>>,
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

    /// The variables' names, to write: every table kept of the document
    /// goes.
    pub(crate) fn var_names_mut(&mut self) -> &mut BTreeMap<VarId, VarName> {
        self.kept = Kept::default();
        &mut self.var_names.0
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

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use geom_core::Tol;

    use crate::test_support::{entries_walked, len};
    use crate::{
        BodyRead, Dimension, Doc, DocEdit, Formula, FreeVar, Node, Operand, ProfileProgram,
        RecipeNodeId, Var, VarDecl, VarId, VarName,
    };

    fn edited(doc: &Doc<ProfileProgram>, edit: &DocEdit<ProfileProgram>) -> Doc<ProfileProgram> {
        doc.apply(edit, Tol::witness()).expect("applies").doc
    }

    fn insert(
        doc: &Doc<ProfileProgram>,
        node: crate::node::AuthoredNode,
    ) -> (Doc<ProfileProgram>, RecipeNodeId) {
        let doc = edited(
            doc,
            &DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
        );
        let id = *doc.ids().last().expect("inserted");
        (doc, id)
    }

    /// A tube copied `copies` times into the world, a free variable, and
    /// one defined from it.
    fn document(copies: usize) -> Doc<ProfileProgram> {
        let doc = Doc::empty_derived("kept", Tol::witness());
        let (mut doc, tube) = insert(
            &doc,
            Node::Tube {
                major_radius: len(1.0),
                window: crate::node::TubeWindow::Full,
                minor_radius: len(0.25),
            },
        );
        for _ in 0..copies {
            doc = insert(
                &doc,
                Node::place(
                    BodyRead::plain(Operand::Node(tube)),
                    Operand::Var(VarId::WORLD),
                    crate::stand().bundle(),
                ),
            )
            .0;
        }
        let free = VarDecl::Free(FreeVar::continuous(Dimension::Length, 2.0));
        doc = declare(&doc, "free", free);
        let free = doc.var_named("free").expect("declared");
        let read = VarDecl::defined(Formula::var(free, Dimension::Length));
        declare(&doc, "read", read)
    }

    fn declare(doc: &Doc<ProfileProgram>, name: &str, def: VarDecl) -> Doc<ProfileProgram> {
        let name = VarName::new(name.to_owned()).expect("a name");
        edited(doc, &DocEdit::DeclareVar { name, def })
    }

    /// Every question a kept table answers, asked of the whole of `doc`.
    fn answers(doc: &Doc<ProfileProgram>) -> Vec<String> {
        let mut said = vec![format!("{:?}", doc.nominal_env())];
        for id in doc.ids() {
            said.push(format!(
                "{id:?} {:?} {:?} {:?} {:?} {:?}",
                doc.outputs(id),
                doc.node_space(id),
                doc.node_reach(id),
                doc.copy_index().get(id),
                doc.read_index().read_by(id),
            ));
        }
        for id in doc.var_ids() {
            said.push(format!(
                "{id:?} {:?} {:?}",
                doc.var_reach(id),
                doc.placements_of_var(id),
            ));
        }
        said
    }

    /// **A document written in place answers for what it now holds**: by
    /// each of the three doors a table is written through, every answer
    /// is the one a document never asked before gives. Red for a door
    /// that leaves the tables standing.
    #[test]
    fn a_write_renews_every_answer() {
        type Write = fn(&mut Doc<ProfileProgram>);
        let writes: [(&str, Write); 3] = [
            ("nodes", |doc| {
                let last = *doc.ids().last().expect("a node");
                doc.nodes_mut().remove(&last);
            }),
            ("vars", |doc| {
                let free = doc.var_named("free").expect("declared");
                let moved = FreeVar::continuous(Dimension::Length, 3.0);
                let moved = Var::written(crate::var::WrittenDef::Free(moved));
                doc.vars_mut().insert(free, moved);
            }),
            ("names", |doc| {
                let read = doc.var_named("read").expect("declared");
                doc.var_names_mut().remove(&read);
            }),
        ];
        for (table, write) in writes {
            let mut doc = document(3);
            let before = answers(&doc);
            write(&mut doc);
            let now = answers(&doc);
            assert_eq!(now, answers(&doc.clone()), "{table}: a fresh document's");
            assert_ne!(now, before, "{table}: the write moved an answer");
        }
    }

    /// **A question asked of every node walks the document once**, and
    /// asked again walks nothing: the entries walked for each entry held
    /// are a few at six copies and at twenty-four, and none after. Each
    /// question alone, so it is red for whichever of them walks the
    /// document to answer of one node or one variable.
    #[test]
    fn a_question_of_every_node_walks_the_document_once() {
        type Ask = fn(&Doc<ProfileProgram>, RecipeNodeId);
        let of_nodes: [(&str, Ask); 5] = [
            ("outputs", |doc, id| drop(doc.outputs(id))),
            ("node_space", |doc, id| {
                doc.node_space(id);
            }),
            ("node_reach", |doc, id| drop(doc.node_reach(id))),
            ("copy_index", |doc, id| {
                doc.copy_index().get(id);
            }),
            ("read_index", |doc, id| {
                doc.read_index().read_by(id);
            }),
        ];
        type AskVar = fn(&Doc<ProfileProgram>, VarId);
        let of_vars: [(&str, AskVar); 3] = [
            ("var_reach", |doc, id| drop(doc.var_reach(id))),
            ("placements_of_var", |doc, id| {
                drop(doc.placements_of_var(id));
            }),
            ("nominal_env", |doc, _| {
                doc.nominal_env();
            }),
        ];
        for copies in [6, 24] {
            let doc = document(copies);
            let (nodes, vars) = (doc.ids(), doc.var_ids());
            let held = nodes.len() + vars.len();
            let judge = |name: &str, ask: &dyn Fn(&Doc<ProfileProgram>)| {
                let doc = doc.clone();
                let first = entries_walked(|| ask(&doc));
                assert!(
                    first <= 8 * held,
                    "{name}, {copies} copies: {first} entries walked of the {held} held"
                );
                let again = entries_walked(|| ask(&doc));
                assert_eq!(again, 0, "{name}, {copies} copies, asked again");
            };
            for (name, ask) in of_nodes {
                judge(name, &|doc| nodes.iter().for_each(|&id| ask(doc, id)));
            }
            for (name, ask) in of_vars {
                judge(name, &|doc| vars.iter().for_each(|&id| ask(doc, id)));
            }
        }
    }
}
