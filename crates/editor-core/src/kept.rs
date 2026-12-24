//! **What a document keeps of itself** ([`Kept`]): the answers to the
//! questions asked of its nodes and variables one node at a time (which
//! variables a node defines, which space its body is in, which indices it
//! reaches), each table built in one walk the first time any of them is
//! asked. A reader that asks of every node pays for the walk once.
//!
//! What only a reader of the document can word is kept too, for the
//! reader that says how it is read ([`KeptReading`]).
//!
//! A table is derived from the nodes, the variables, the variables'
//! names and the nodes' labels alone, so it can be stale only once one of
//! those is written. [`Table`] is written in place only through
//! [`Doc::nodes_mut`], [`Doc::vars_mut`], [`Doc::var_names_mut`] and
//! [`Doc::labels_mut`], and each drops every table before it hands the
//! map out. A `Table` put whole in place of
//! another drops none: a document is given its maps when it is made, and
//! this crate, which alone could, assigns none after.

use std::any::Any;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use crate::copies::CopyIndex;
use crate::doc::{Doc, ReadIndex, VarName};
use crate::expr::VarEnv;
use crate::label::Label;
use crate::node::{Node, RecipeNodeId};
use crate::repetition::{Binders, KeptMember, Reaches};
use crate::var::{Var, VarId};

/// **A document's nodes, its variables, or the names of either**: the map
/// they are to every reader, written in place only through
/// [`Doc::nodes_mut`], [`Doc::vars_mut`], [`Doc::var_names_mut`] and
/// [`Doc::labels_mut`].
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

#[cfg(any(test, feature = "test-support"))]
std::thread_local! {
    static DERIVED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// One pass over the whole document began: a kept table built, or an
/// environment bound. Counted for [`crate::test_support::derivations`],
/// and nothing otherwise.
#[inline]
pub(crate) fn derived() {
    #[cfg(any(test, feature = "test-support"))]
    DERIVED.with(|derived| derived.set(derived.get() + 1));
}

/// The passes begun on this thread so far.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn derivations() -> usize {
    DERIVED.with(core::cell::Cell::get)
}

/// **What a reader makes of a whole document**, kept with the document
/// ([`Doc::reading`]): an answer in the reader's own words, which this
/// crate cannot derive. It reads the nodes, the variables, their names
/// and the labels; it would go stale over anything else.
pub trait KeptReading<P>: Any + Send + Sync {
    /// The reading of `doc`.
    fn of(doc: &Doc<P>) -> Self;
}

/// A chain's members, or `None` where a count does not evaluate.
type Listed = Option<Vec<KeptMember>>;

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
    /// The members of each chain of indices an operation reaches
    /// ([`Doc::members`]), each chain's listed the first time it is asked
    /// for.
    pub(crate) members: OnceLock<BTreeMap<Vec<VarId>, OnceLock<Listed>>>,
    /// One of each type of reading asked for ([`Doc::reading`]).
    readings: Mutex<Vec<Arc<dyn Any + Send + Sync>>>,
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

    /// The nodes' labels, to write: every table kept of the document goes.
    pub(crate) fn labels_mut(&mut self) -> &mut BTreeMap<RecipeNodeId, Label> {
        self.kept = Kept::default();
        &mut self.labels.0
    }

    /// **This document's `R`**, made the first time it is asked for.
    pub fn reading<R: KeptReading<P>>(&self) -> Arc<R> {
        let readings = || (self.kept.readings.lock()).unwrap_or_else(PoisonError::into_inner);
        let kept = (readings().iter()).find_map(|kept| Arc::clone(kept).downcast().ok());
        kept.unwrap_or_else(|| {
            derived();
            // Made with the lock let go: a reading may ask for another.
            let made = Arc::new(R::of(self));
            readings().push(Arc::clone(&made) as _);
            made
        })
    }

    /// The variables `node` defines, each with its port, in port order.
    pub(crate) fn ports_of(&self, node: RecipeNodeId) -> &[(u8, VarId)] {
        let outputs = self.kept.outputs.get_or_init(|| {
            derived();
            let mut outputs: BTreeMap<RecipeNodeId, Vec<(u8, VarId)>> = BTreeMap::new();
            for (&id, var) in self.vars.iter() {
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

    use crate::test_support::{derivations, len};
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

    /// The labels and the names, as a reader keeps them.
    struct Labelled(String);

    impl super::KeptReading<ProfileProgram> for Labelled {
        fn of(doc: &Doc<ProfileProgram>) -> Self {
            Self(format!("{:?} {:?}", doc.labels(), doc.ids()))
        }
    }

    /// Every question a kept table answers, asked of the whole of `doc`.
    fn answers(doc: &Doc<ProfileProgram>) -> Vec<String> {
        let mut said = vec![format!("{:?}", doc.nominal_env())];
        said.push(doc.reading::<Labelled>().0.clone());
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
    /// each of the four doors a table is written through, every answer
    /// is the one a document never asked before gives. Red for a door
    /// that leaves the tables standing.
    #[test]
    fn a_write_renews_every_answer() {
        type Write = fn(&mut Doc<ProfileProgram>);
        let writes: [(&str, Write); 4] = [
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
            ("labels", |doc| {
                let first = *doc.ids().first().expect("a node");
                let label = crate::Label::new("inlet").expect("a label");
                doc.labels_mut().insert(first, label);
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

    /// **A question asked of every node builds its table once**, and
    /// those it is built from: as many at six copies as at twenty-four,
    /// and none asked again. Each question alone, so it is red for
    /// whichever of them builds a table to answer of one node or one
    /// variable.
    #[test]
    fn a_question_of_every_node_builds_its_tables_once() {
        type Ask = fn(&Doc<ProfileProgram>, RecipeNodeId);
        let of_nodes: [(&str, Ask); 6] = [
            ("outputs", |doc, id| drop(doc.outputs(id))),
            ("node_space", |doc, id| {
                doc.node_space(id);
            }),
            ("node_reach", |doc, id| drop(doc.node_reach(id))),
            ("copy_index", |doc, id| {
                let _ = doc.copy_index().get(id);
            }),
            ("read_index", |doc, id| {
                let _ = doc.read_index().read_by(id);
            }),
            ("reading", |doc, _| drop(doc.reading::<Labelled>())),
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
            let judge = |name: &str, ask: &dyn Fn(&Doc<ProfileProgram>)| {
                let doc = doc.clone();
                let first = derivations(|| ask(&doc));
                assert!(
                    (1..=4).contains(&first),
                    "{name}, {copies} copies: {first} built"
                );
                let again = derivations(|| ask(&doc));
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
