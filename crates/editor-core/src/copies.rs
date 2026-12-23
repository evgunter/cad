//! **What each placement copies, as data** ([`Doc::copy_index`]): the
//! body, by the operation defining it and the port, or one piece of it;
//! whether the placement is a pattern; and which of the placements
//! copying the same thing it is. How a reader is told it is the
//! reader's to say: a sentence of this crate names a placement by its
//! label or its kind ([`Doc::spoken`]) and asks nothing here.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::doc::Doc;
use crate::node::RecipeNodeId;
use crate::repetition::Reach;

/// **What a placement copies**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Copied {
    /// The operation defining the body copied.
    pub node: RecipeNodeId,
    /// Which of that operation's outputs it is (a split's halves are
    /// two). `None` for a piece.
    pub port: Option<u8>,
}

impl Copied {
    /// Whether it is one piece of the operation's body (a pick) rather
    /// than the body.
    #[must_use]
    pub fn is_piece(&self) -> bool {
        self.port.is_none()
    }
}

/// **One placement, by what it copies** ([`CopyIndex::get`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CopyOf {
    /// What it copies.
    pub copied: Copied,
    /// Whether it is a pattern: a family of copies its own rule repeats
    /// ([`Doc::repeats_source`]).
    pub pattern: bool,
    /// Its 1-based position, in document order, among the placements
    /// copying the same thing, patterns counted apart from single
    /// copies. It is a position and no name: a placement deleted before
    /// this one moves it, and one added beside a lone copy changes how
    /// that copy reads too. A labelled placement is counted, so
    /// labelling one moves no other.
    pub nth: usize,
    /// How many there are of its kind copying that thing, itself
    /// included.
    pub among: usize,
}

/// **Every placement by what it copies**, over the whole document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CopyIndex(BTreeMap<RecipeNodeId, CopyOf>);

impl CopyIndex {
    /// `placement` by what it copies; `None` for a node that copies
    /// nothing, and for a placement whose source the document does not
    /// hold.
    #[must_use]
    pub fn get(&self, placement: RecipeNodeId) -> Option<&CopyOf> {
        self.0.get(&placement)
    }

    /// One walk of `doc`'s placements.
    fn of<P: crate::program::ProfilePayload>(doc: &Doc<P>) -> Self {
        let mut reach = Reach::new(doc);
        let mut counted: BTreeMap<(Copied, bool), usize> = BTreeMap::new();
        let mut index = BTreeMap::new();
        for placement in doc.copies() {
            let Some((copied, pattern)) = doc
                .copied(placement)
                .and_then(|copied| Some((copied, reach.repeats_source(placement)?)))
            else {
                continue;
            };
            let nth = counted.entry((copied, pattern)).or_default();
            *nth += 1;
            index.insert(
                placement,
                CopyOf {
                    copied,
                    pattern,
                    nth: *nth,
                    among: 0,
                },
            );
        }
        for copy in index.values_mut() {
            copy.among = counted
                .get(&(copy.copied, copy.pattern))
                .copied()
                .unwrap_or(copy.nth);
        }
        Self(index)
    }
}

/// **A document's [`CopyIndex`], built the first time it is asked for**.
/// Derived from the document and no part of it: two documents are equal
/// whatever either has been asked, and a clone starts with none. A
/// placement comes, goes or copies another thing only on a clone
/// ([`Doc::apply`]); the doors writing a document in place
/// ([`crate::edit::source_into`] and its like) only mint variables, which
/// change nothing here.
#[derive(Default)]
pub(crate) struct KeptCopies(OnceLock<CopyIndex>);

impl Clone for KeptCopies {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for KeptCopies {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl core::fmt::Debug for KeptCopies {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("_")
    }
}

impl<P: crate::program::ProfilePayload> Doc<P> {
    /// **Every placement by what it copies** ([`CopyIndex`]): one walk,
    /// taken once per document however often it is asked.
    pub fn copy_index(&self) -> &CopyIndex {
        self.kept_copies.0.get_or_init(|| CopyIndex::of(self))
    }

    /// What `placement` copies.
    fn copied(&self, placement: RecipeNodeId) -> Option<Copied> {
        #[cfg(test)]
        tests::WALKED.with(|walked| walked.set(walked.get() + 1));
        if let Some((node, port)) = self.copied_output(placement) {
            return Some(Copied {
                node,
                port: Some(port),
            });
        }
        Some(Copied {
            node: self.operation_of(self.copied_read(placement)?)?,
            port: None,
        })
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::{Copied, CopyOf};
    use crate::{Doc, DocEdit, ProfileProgram, RecipeNodeId, test_support};
    use geom_core::Tol;

    std::thread_local! {
        /// How many placements this thread has read the source of.
        pub(super) static WALKED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
    }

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

    fn copy(doc: &Doc<ProfileProgram>, body: RecipeNodeId) -> (Doc<ProfileProgram>, RecipeNodeId) {
        insert(
            doc,
            crate::Node::place(
                crate::BodyRead::plain(crate::Operand::Node(body)),
                crate::Operand::Var(crate::VarId::WORLD),
                crate::stand().bundle(),
            ),
        )
    }

    fn tube() -> (Doc<ProfileProgram>, RecipeNodeId) {
        insert(
            &Doc::empty_derived("copied", Tol::witness()),
            crate::Node::Tube {
                major_radius: test_support::len(1.0),
                window: crate::node::TubeWindow::Full,
                minor_radius: test_support::len(0.25),
            },
        )
    }

    /// A placement is indexed by what it copies and by its place among
    /// that body's copies; a copy of a copy copies the copy; a label
    /// moves no number. The kernel's own text stays the kind and the tag.
    #[test]
    fn a_placement_is_indexed_by_what_it_copies() {
        let (doc, tube) = tube();
        let (doc, first) = copy(&doc, tube);
        let (doc, second) = copy(&doc, tube);
        let (doc, nested) = copy(&doc, first);
        let of = |node, nth, among| CopyOf {
            copied: Copied {
                node,
                port: Some(0),
            },
            pattern: false,
            nth,
            among,
        };
        let labelled = DocEdit::SetLabel {
            node: first,
            label: Some(crate::Label::new("inlet").expect("a label")),
        };
        let relabelled = doc.apply(&labelled, Tol::witness()).expect("labels").doc;
        for doc in [&doc, &relabelled] {
            let index = doc.copy_index();
            assert_eq!(index.get(first), Some(&of(tube, 1, 2)));
            assert_eq!(index.get(second), Some(&of(tube, 2, 2)));
            assert_eq!(index.get(nested), Some(&of(first, 1, 1)));
            assert_eq!(index.get(tube), None, "a body copies nothing");
        }
        assert_eq!(
            test_support::node_text(&doc.spoken(first)),
            format!("Place {}", test_utils::refusal::tag(first.0.digest()))
        );
    }

    /// **Each placement's source is read once per document**, however
    /// many placements are asked of and how often, and speaking a node
    /// reads none.
    ///
    /// *Breaks if* the index is built per question, or `Doc::spoken`
    /// asks what a placement copies.
    #[test]
    fn the_index_reads_each_placement_once() {
        let (mut doc, tube) = tube();
        for _ in 0..40 {
            doc = copy(&doc, tube).0;
        }
        let ids = doc.ids();
        WALKED.with(|walked| walked.set(0));
        for &id in &ids {
            core::hint::black_box(doc.spoken(id));
        }
        assert_eq!(WALKED.with(core::cell::Cell::get), 0, "speech reads none");
        for _ in 0..3 {
            for &id in &ids {
                core::hint::black_box(doc.copy_index().get(id));
            }
        }
        assert_eq!(WALKED.with(core::cell::Cell::get), 40);
    }

    /// A changed document answers for itself: the index is not carried
    /// from the document it was made from.
    #[test]
    fn an_edit_starts_a_new_index() {
        let (doc, tube) = tube();
        let (doc, first) = copy(&doc, tube);
        assert_eq!(doc.copy_index().get(first).map(|copy| copy.among), Some(1));
        let (doc, second) = copy(&doc, tube);
        assert_eq!(doc.copy_index().get(first).map(|copy| copy.among), Some(2));
        assert_eq!(doc.copy_index().get(second).map(|copy| copy.nth), Some(2));
    }
}
