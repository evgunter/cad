//! **What each space is called, what stands in it, and what tells it from
//! the others that read alike** ([`Doc::space_index`]). How a body is said
//! is the reader's to say, so the reader hands its words in, and the
//! document keeps the answer with them.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::doc::Doc;
use crate::node::{Node, RecipeNodeId};
use crate::spoken::{Said, Speaker};
use crate::var::VarId;

/// How a reader says a space by what stands in it ([`Doc::space_index`]):
/// the body, or `None` for an empty one, and its number among those that
/// read alike.
pub(crate) type SpaceWords<P> = fn(&Doc<P>, Option<RecipeNodeId>, Option<usize>) -> String;

/// **One space, by what it is called and what stands in it**
/// ([`SpaceIndex::get`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceOf {
    /// What a person called it: a `new_space()` its label, and any space
    /// with no label its variable's name.
    pub own: Option<String>,
    /// What stands in it: a construction's own space its construction, a
    /// `new_space()` the first body placed into it, in document order.
    /// `None` for one that is empty.
    pub node: Option<RecipeNodeId>,
    /// Whether it is said by [`Self::node`]: it has no [`Self::own`], or
    /// another space reads as that does, capitals aside.
    pub told: bool,
    /// Its 1-based position, in document order, among the spaces that
    /// read as it does, [`Self::node`] included. `None` for one that
    /// reads like no other, and for one that is not [`Self::told`].
    pub nth: Option<usize>,
}

/// **Every space but the world, by what it is called and what stands in
/// it**, over the whole document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpaceIndex(BTreeMap<VarId, SpaceOf>);

impl SpaceIndex {
    /// `space`; `None` for the world, and for a variable that is no
    /// space an operation defines.
    #[must_use]
    pub fn get(&self, space: VarId) -> Option<&SpaceOf> {
        self.0.get(&space)
    }

    /// Two walks of `doc`'s nodes.
    fn of<P: crate::program::ProfilePayload>(doc: &Doc<P>, said: SpaceWords<P>) -> Self {
        crate::kept::derived();
        let mut first = BTreeMap::new();
        for copy in doc.copies() {
            if let Some(space) = doc.node_space(copy) {
                first.entry(space).or_insert(copy);
            }
        }
        let mut spaces: Vec<(VarId, SpaceOf)> = Vec::new();
        for id in doc.ids() {
            let (space, node, label) = if doc.node(id).is_some_and(Node::is_new_space) {
                let Some(&space) = doc.outputs(id).first() else {
                    continue;
                };
                (space, first.get(&space).copied(), doc.label(id))
            } else {
                match doc.node_space(id) {
                    Some(own) if doc.operation_of(own) == Some(id) => (own, Some(id), None),
                    _ => continue,
                }
            };
            let own = label
                .map(|label| label.as_str().to_owned())
                .or_else(|| doc.var_name(space).map(ToString::to_string));
            let told = own.is_none();
            let nth = None;
            let of = SpaceOf {
                own,
                node,
                told,
                nth,
            };
            spaces.push((space, of));
        }
        number(doc, said, spaces.iter_mut().filter(|(_, of)| of.told));

        let world = Said(&doc.spoken_space(VarId::WORLD), Speaker::TAG).sentence();
        let mut read: BTreeMap<String, usize> = BTreeMap::from([(world.to_string(), 1)]);
        let reads = |of: &SpaceOf| {
            let own = of.own.clone();
            own.unwrap_or_else(|| said(doc, of.node, of.nth))
                .to_lowercase()
        };
        for (_, of) in &spaces {
            *read.entry(reads(of)).or_default() += 1;
        }
        let shared = |of: &SpaceOf| of.own.is_some() && read.get(&reads(of)) > Some(&1);
        for (_, of) in &mut spaces {
            of.told |= shared(of);
        }
        let shared = spaces
            .iter_mut()
            .filter(|(_, of)| of.own.is_some() && of.told);
        number(doc, said, shared);
        Self(spaces.into_iter().collect())
    }
}

/// Numbers those of `spaces` that read alike, in their order.
fn number<'s, P>(
    doc: &Doc<P>,
    said: SpaceWords<P>,
    spaces: impl Iterator<Item = &'s mut (VarId, SpaceOf)>,
) {
    let mut alike: BTreeMap<_, Vec<&mut SpaceOf>> = BTreeMap::new();
    for (_, of) in spaces {
        let own = of.own.as_ref().map(|own| own.to_lowercase());
        let read = (own, said(doc, of.node, None));
        alike.entry(read).or_default().push(of);
    }
    for alike in alike.into_values().filter(|alike| alike.len() > 1) {
        for (at, of) in alike.into_iter().enumerate() {
            of.nth = Some(at + 1);
        }
    }
}

impl<P: crate::program::ProfilePayload> Doc<P> {
    /// **Every space by what it is called and what stands in it**
    /// ([`SpaceIndex`]), those that read alike told apart, `said` saying
    /// one by what stands in it. Made once per document for the first
    /// reader to ask. A second reader's is made again at every question,
    /// so a second reader needs a slot of its own.
    ///
    /// The answer is kept under `said`'s address, so `said` reads nothing
    /// but the document, never asks for a space's name (that asks here),
    /// and is neither generic nor `#[inline]`, which may have several
    /// addresses.
    pub fn space_index(
        &self,
        said: fn(&Self, Option<RecipeNodeId>, Option<usize>) -> String,
    ) -> Arc<SpaceIndex> {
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

    fn by_kind(doc: &Doc<ProfileProgram>, id: Option<RecipeNodeId>, nth: Option<usize>) -> String {
        let kind = id.map(|id| doc.spoken(id).kind().expect("live").to_owned());
        format!("{kind:?} {nth:?}")
    }

    fn by_id(_: &Doc<ProfileProgram>, id: Option<RecipeNodeId>, nth: Option<usize>) -> String {
        format!("{id:?} {nth:?}")
    }

    /// `space`'s node labelled `label`.
    fn labelled(doc: &Doc<ProfileProgram>, space: VarId, label: &str) -> Doc<ProfileProgram> {
        let label = DocEdit::SetLabel {
            node: doc.operation_of(space).expect("a `new_space()`"),
            label: Some(Label::new(label).expect("a label")),
        };
        doc.apply(&label, Tol::witness()).expect("labels").doc
    }

    /// Spaces are numbered among those whose nodes the reader says alike,
    /// the empty ones among themselves; a labelled one is counted by
    /// none.
    #[test]
    fn the_spaces_a_reader_says_alike_are_numbered() {
        let (doc, own, spaces) = document(&[true, false, true, false, true]);
        let nths = |doc: &Doc<ProfileProgram>| {
            let index = doc.space_index(by_kind);
            let nth = |space| index.get(space).map(|of| (of.told, of.nth));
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
        let doc = labelled(&doc, spaces[0], "bay");
        assert_eq!(nths(&doc), [None, Some(1), Some(1), Some(2), Some(2)]);
        let index = doc.space_index(by_kind);
        let bay = index.get(spaces[0]).expect("a space");
        assert_eq!(bay.own.as_deref(), Some("bay"));
        assert!(!bay.told && bay.node.is_some());
    }

    /// **A space whose own name another reads as is told further**,
    /// whatever the other's is: a label, a variable's name, what the
    /// reader says of an unnamed one, or the world.
    #[test]
    fn a_name_another_space_reads_as_is_told_further() {
        let (doc, own, spaces) = document(&[true, true, false, true, true]);
        let doc = labelled(&doc, spaces[0], "dock");
        let named = DocEdit::RenameVar {
            var: spaces[1].into(),
            name: Some(crate::VarName::new("dock").expect("a name")),
        };
        let doc = doc.apply(&named, Tol::witness()).expect("names").doc;
        let tube = doc.space_index(by_kind);
        let tube = tube.get(own).expect("a space");
        let doc = labelled(&doc, spaces[2], &by_kind(&doc, tube.node, tube.nth));
        let doc = labelled(&doc, spaces[3], "The world");
        let doc = labelled(&doc, spaces[4], "bay");
        let index = doc.space_index(by_kind);
        let of = |space| index.get(space).map(|of| (of.told, of.nth));
        assert_eq!(of(spaces[0]), Some((true, Some(1))), "a label");
        assert_eq!(of(spaces[1]), Some((true, Some(2))), "a variable's name");
        assert_eq!(of(spaces[2]), Some((true, None)), "the tube's own");
        assert_eq!(of(spaces[3]), Some((true, None)), "the world");
        assert_eq!(of(spaces[4]), Some((false, None)), "read by no other");
        assert_eq!(of(own), Some((true, None)));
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
