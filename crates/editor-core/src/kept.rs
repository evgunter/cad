//! **What a document keeps of itself** ([`Kept`]): the answers to the
//! questions asked of its nodes and variables one node at a time (which
//! variables a node defines, which space its body is in, which indices it
//! reaches), each table built in one walk the first time any of them is
//! asked. A reader that asks of every node pays for the walk once.
//!
//! A table is derived from the nodes, the variables, the variables'
//! names and the nodes' labels alone, so it can be stale only once one of
//! those is written. [`Table`] is written in place only through
//! [`Doc::nodes_mut`], [`Doc::vars_mut`], [`Doc::var_names_mut`] and
//! [`Doc::labels_mut`], and each drops every table before it hands the
//! map out. A `Table` put whole in place of
//! another drops none: a document is given its maps when it is made, and
//! this crate, which alone could, assigns none after.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use crate::copies::CopyIndex;
use crate::doc::{Doc, ReadIndex, VarName};
use crate::expr::VarEnv;
use crate::label::Label;
use crate::node::{Node, RecipeNodeId, SlotId};
use crate::repetition::{Binders, KeptMember, Reaches};
use crate::space_index::{SpaceIndex, SpaceWords};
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

/// One pass over the whole document began: a kept table built, its
/// definitions ordered, or an environment bound. Counted for [`crate::test_support::derivations`],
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

/// A chain's members, or `None` where a count does not evaluate.
type Listed = Option<Vec<KeptMember>>;

/// **The tables a document keeps**, each built the first time it is asked
/// for. Derived from the document and no part of it: two documents are
/// equal whatever either has been asked, and a clone starts with none.
pub(crate) struct Kept<P> {
    /// What each placement copies ([`Doc::copy_index`]).
    pub(crate) copies: OnceLock<CopyIndex>,
    /// The variables each node defines ([`Doc::outputs`]), by port.
    pub(crate) outputs: OnceLock<BTreeMap<RecipeNodeId, Vec<(u8, VarId)>>>,
    /// The binders ([`Doc::binders`]).
    pub(crate) binders: OnceLock<Binders>,
    /// The indices each variable and each operation reaches
    /// ([`Doc::var_reach`], [`Doc::node_reach`]).
    pub(crate) reaches: OnceLock<Reaches>,
    /// The definitions reaching each index, each with its place in the
    /// definition order ([`Doc::definitions_reaching`]).
    pub(crate) reaching: OnceLock<BTreeMap<VarId, Vec<(usize, VarId)>>>,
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
    /// The first slot that reads each variable ([`Doc::first_reader`]).
    pub(crate) first_readers: OnceLock<BTreeMap<VarId, (RecipeNodeId, SlotId)>>,
    /// What stands in each space, and the words the first reader to ask
    /// says one in ([`Doc::space_index`]).
    pub(crate) space_index: OnceLock<(SpaceWords<P>, Arc<SpaceIndex>)>,
}

impl<P> Default for Kept<P> {
    fn default() -> Self {
        Self {
            copies: OnceLock::new(),
            outputs: OnceLock::new(),
            binders: OnceLock::new(),
            reaches: OnceLock::new(),
            reaching: OnceLock::new(),
            spaces: OnceLock::new(),
            reads: OnceLock::new(),
            copied: OnceLock::new(),
            env: OnceLock::new(),
            members: OnceLock::new(),
            first_readers: OnceLock::new(),
            space_index: OnceLock::new(),
        }
    }
}

impl<P> Clone for Kept<P> {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl<P> PartialEq for Kept<P> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<P> core::fmt::Debug for Kept<P> {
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

    /// Two empty spaces, a tube copied `copies` times into the world, a
    /// free variable, and one defined from it.
    fn document(copies: usize) -> Doc<ProfileProgram> {
        let doc = Doc::empty_derived("kept", Tol::witness());
        let doc = insert(&insert(&doc, Node::Space).0, Node::Space).0;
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

    /// What stands in a space by its label, or its kind, and its number.
    fn called(doc: &Doc<ProfileProgram>, of: &crate::SpaceOf) -> String {
        let spoken = of.node.map(|id| doc.spoken(id));
        let label = |spoken: &crate::SpokenNode| {
            let label = spoken.label().map(|label| label.as_str());
            label.or(spoken.kind()).expect("a live node").to_owned()
        };
        format!("{:?} {:?} {:?}", of.own, spoken.as_ref().map(label), of.nth)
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
                "{id:?} {:?} {:?} {:?} {:?}",
                doc.var_reach(id),
                doc.placements_of_var(id),
                doc.first_reader(id),
                doc.space_index(called).get(id),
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
                let space = *doc.ids().first().expect("a node");
                let label = crate::Label::new("inlet").expect("a label");
                doc.labels_mut().insert(space, label);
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

    /// **A member's environment holds of its own what it binds**, and
    /// shares the rest with the member before it: two members are compared
    /// by the index and the one variable defined from it, off each, at
    /// eight other variables as at sixteen. Red for a member that binds a
    /// definition its index does not reach, and for one that copies the
    /// environment whole.
    #[test]
    fn a_member_binds_what_its_index_reaches() {
        for others in [8, 16] {
            let mut doc = document(1);
            let index = VarDecl::Index {
                count: Formula::count(3),
                after: None,
            };
            doc = declare(&doc, "k", index);
            let k = doc.var_named("k").expect("declared");
            let read = Formula::var(k, Dimension::Count);
            doc = declare(&doc, "over", VarDecl::defined(read));
            for i in 0..others {
                let read = Formula::var(doc.var_named("free").expect("free"), Dimension::Length);
                doc = declare(&doc, &format!("other{i}"), VarDecl::defined(read));
            }
            let chain = [k];
            let members: Vec<_> = doc
                .member_envs::<f64>(&chain)
                .map(|member| member.expect("binds").env)
                .collect();
            for pair in members.windows(2) {
                let asked = core::cell::Cell::new(0);
                let ask = || {
                    asked.set(asked.get() + 1);
                    true
                };
                let [a, b] = pair else {
                    unreachable!("a window of two")
                };
                a.bindings.same_by(&b.bindings, |_, _| ask());
                a.refused.same_by(&b.refused, |_, _| ask());
                a.written.same_by(&b.written, |(), ()| ask());
                a.turns.same_by(&b.turns, |_, _| ask());
                assert_eq!(asked.get(), 4, "{others} others");
            }
            assert_eq!(members.len(), 3);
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
        let of_nodes: [(&str, Ask); 5] = [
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
        ];
        type AskVar = fn(&Doc<ProfileProgram>, VarId);
        let of_vars: [(&str, AskVar); 5] = [
            ("var_reach", |doc, id| drop(doc.var_reach(id))),
            ("placements_of_var", |doc, id| {
                drop(doc.placements_of_var(id));
            }),
            ("nominal_env", |doc, _| {
                doc.nominal_env();
            }),
            ("first_reader", |doc, id| {
                doc.first_reader(id);
            }),
            ("space_index", |doc, id| {
                let _ = doc.space_index(called).get(id);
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
