//! **What stands in each space, and which of the spaces a reader would
//! say alike it is** ([`Doc::space_index`]). How a node is said is the
//! reader's to say, so the reader hands its words in, and the document
//! keeps the answer with them.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::doc::Doc;
use crate::node::{Node, RecipeNodeId};
use crate::var::VarId;

/// How a reader names a node of a document ([`Doc::space_index`]).
pub(crate) type NodeWords<P> = fn(&Doc<P>, RecipeNodeId) -> String;

/// **One space, by what stands in it** ([`SpaceIndex::get`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceOf {
    /// What stands in it: a construction's own space its construction, a
    /// `new_space()` the first body placed into it, in document order.
    /// `None` for one that is empty.
    pub node: Option<RecipeNodeId>,
    /// Whether it has neither a name nor a label, so is said by
    /// [`Self::node`].
    pub unnamed: bool,
    /// Its 1-based position, in document order, among the unnamed spaces
    /// whose nodes read alike. `None` for one that reads like no other,
    /// and for one that is not unnamed.
    pub nth: Option<usize>,
}

/// **Every space but the world, by what stands in it**, over the whole
/// document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpaceIndex(BTreeMap<VarId, SpaceOf>);

impl SpaceIndex {
    /// `space` by what stands in it; `None` for the world, and for a
    /// variable that is no space an operation defines.
    #[must_use]
    pub fn get(&self, space: VarId) -> Option<&SpaceOf> {
        self.0.get(&space)
    }

    /// Two walks of `doc`'s nodes.
    fn of<P: crate::program::ProfilePayload>(doc: &Doc<P>, said: NodeWords<P>) -> Self {
        crate::kept::derived();
        let mut first = BTreeMap::new();
        for copy in doc.copies() {
            if let Some(space) = doc.node_space(copy) {
                first.entry(space).or_insert(copy);
            }
        }
        let mut index = BTreeMap::new();
        let mut alike: BTreeMap<Option<String>, Vec<VarId>> = BTreeMap::new();
        for id in doc.ids() {
            let (space, node, labelled) = if doc.node(id).is_some_and(Node::is_new_space) {
                let Some(&space) = doc.outputs(id).first() else {
                    continue;
                };
                let node = first.get(&space).copied();
                (space, node, doc.label(id).is_some())
            } else {
                match doc.node_space(id) {
                    Some(own) if doc.operation_of(own) == Some(id) => (own, Some(id), false),
                    _ => continue,
                }
            };
            let unnamed = !labelled && doc.var_name(space).is_none();
            if unnamed {
                let read = node.map(|node| said(doc, node));
                alike.entry(read).or_default().push(space);
            }
            let nth = None;
            index.insert(space, SpaceOf { node, unnamed, nth });
        }
        for alike in alike.into_values().filter(|alike| alike.len() > 1) {
            for (at, space) in alike.into_iter().enumerate() {
                index
                    .entry(space)
                    .and_modify(|space| space.nth = Some(at + 1));
            }
        }
        Self(index)
    }
}

impl<P: crate::program::ProfilePayload> Doc<P> {
    /// **Every space by what stands in it** ([`SpaceIndex`]), those that
    /// read alike numbered as `said` names nodes. Made once per document
    /// for the first reader to ask. A second reader's is made again at
    /// every question, so a second reader needs a slot of its own.
    ///
    /// The answer is kept under `said`'s address, so `said` reads nothing
    /// but the document, never asks for a space's name (that asks here),
    /// and is neither generic nor `#[inline]`, which may have several
    /// addresses.
    pub fn space_index(&self, said: fn(&Self, RecipeNodeId) -> String) -> Arc<SpaceIndex> {
        match self.kept.space_index.get() {
            Some((by, kept)) if core::ptr::fn_addr_eq(*by, said) => Arc::clone(kept),
            _ => {
                let made = Arc::new(SpaceIndex::of(self, said));
                // Refused where another reader's is kept, which stays.
                let _ = self.kept.space_index.set((said, Arc::clone(&made)));
                made
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use geom_core::Tol;

    use crate::test_support::{derivations, len};
    use crate::{
        BodyRead, Doc, DocEdit, Label, Node, Operand, ProfileProgram, RecipeNodeId, VarId,
    };

    fn insert(
        doc: &Doc<ProfileProgram>,
        node: crate::node::AuthoredNode,
    ) -> (Doc<ProfileProgram>, RecipeNodeId) {
        let edit = DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        };
        let doc = doc.apply(&edit, Tol::witness()).expect("inserts").doc;
        let id = *doc.ids().last().expect("inserted");
        (doc, id)
    }

    /// A tube, and as many spaces as `placed`, each with a copy of the
    /// tube in it where its entry says so.
    fn document(placed: &[bool]) -> (Doc<ProfileProgram>, VarId, Vec<VarId>) {
        let tube = Node::Tube {
            major_radius: len(1.0),
            window: crate::node::TubeWindow::Full,
            minor_radius: len(0.25),
        };
        let (mut doc, tube) = insert(&Doc::empty_derived("spaces", Tol::witness()), tube);
        let mut spaces = Vec::new();
        for &placed in placed {
            let (next, space) = insert(&doc, Node::Space);
            let space = next.outputs(space)[0];
            doc = next;
            if placed {
                let read = BodyRead::plain(Operand::Node(tube));
                let bundle = crate::stand().bundle();
                doc = insert(&doc, Node::place(read, Operand::Var(space), bundle)).0;
            }
            spaces.push(space);
        }
        let own = doc.node_space(tube).expect("a construction's own");
        (doc, own, spaces)
    }

    fn by_kind(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> String {
        doc.spoken(id).kind().expect("live").to_owned()
    }

    fn by_id(_: &Doc<ProfileProgram>, id: RecipeNodeId) -> String {
        format!("{id:?}")
    }

    /// Spaces are numbered among those whose nodes the reader says alike,
    /// the empty ones among themselves; a labelled one is counted by
    /// none.
    #[test]
    fn the_spaces_a_reader_says_alike_are_numbered() {
        let (doc, own, spaces) = document(&[true, false, true, false, true]);
        let nths = |doc: &Doc<ProfileProgram>| {
            let index = doc.space_index(by_kind);
            let nth = |space| index.get(space).map(|of| (of.unnamed, of.nth));
            assert_eq!(
                nth(own),
                Some((true, None)),
                "the tube's reads like no other"
            );
            assert_eq!(nth(VarId::WORLD), None, "the world is none of them");
            spaces
                .iter()
                .map(|&space| nth(space).expect("a space").1)
                .collect::<Vec<_>>()
        };
        assert_eq!(nths(&doc), [Some(1), Some(1), Some(2), Some(2), Some(3)]);
        let node = doc.operation_of(spaces[0]).expect("a `new_space()`");
        let label = Label::new("bay").expect("a label");
        let label = DocEdit::SetLabel {
            node,
            label: Some(label),
        };
        let doc = doc.apply(&label, Tol::witness()).expect("labels").doc;
        assert_eq!(nths(&doc), [None, Some(1), Some(1), Some(2), Some(2)]);
        let labelled = *doc.space_index(by_kind).get(spaces[0]).expect("a space");
        assert!(!labelled.unnamed && labelled.node.is_some());
    }

    /// **A reader with other words is not given the first reader's
    /// numbers**, and the first keeps its own.
    #[test]
    fn each_reader_is_answered_in_its_own_words() {
        let (doc, _, spaces) = document(&[true, true]);
        let second =
            |doc: &Doc<ProfileProgram>, said| doc.space_index(said).get(spaces[1]).map(|of| of.nth);
        assert_eq!(second(&doc, by_kind), Some(Some(2)));
        assert_eq!(second(&doc, by_id), Some(None), "two ids read apart");
        assert_eq!(
            derivations(|| {
                assert_eq!(second(&doc, by_kind), Some(Some(2)));
            }),
            0,
            "the first reader's is kept"
        );
    }
}
