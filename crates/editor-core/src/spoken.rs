//! **How a sentence names a recipe node** (DESIGN.md Band 1, "Node
//! labels"): a person reads a node as its label and its tag,
//! `"base plate" (3fa9c1d2a0b1)`, or as its kind and tag when it has
//! no label, `Extrude 3fa9c1d2a0b1`; spoken from a document that does
//! not hold it, `node 3fa9c1d2a0b1`. A sentence spoken again from a
//! later version of its document ([`SpokenNode::respoken`]) says a
//! node that version does not hold as it first said it.
//!
//! **A sentence is a value** ([`Sentence`], in [`sentence`]): words,
//! and the nodes and variables it names as [`Mention`]s, each with the
//! document its id is spelled in, so a reader can find what it names. A
//! [`Say`] value writes its sentence into one; only a whole sentence
//! becomes text, [`sentence::spell`] is the one spelling of a mention as text,
//! and no sentence becomes text while another is being said
//! ([`display_said`]).
//!
//! What a sentence is made of, one home each:
//!
//! - [`SpokenNode`] — the node as a person reads it, read off the
//!   document that holds it ([`crate::Doc::spoken`]). No label a
//!   sentence says is one its value can outlive: a value the evaluation
//!   memo reuses holds a label only when its memo key fixes that label.
//!   A document's own labels are outside its key, so what it memoizes
//!   keeps bare ids, and the frame that owns the document says them
//!   when the sentence is made. A part's labels are in its pin, which is
//!   in the instance's key, so a fault from inside a part, and a row a
//!   part carries up, hold the part's nodes as the pinned part says
//!   them ([`crate::PartFault::held`], [`crate::checks::at_rest::CarriedAtRestFinding::held`]).
//! - The `Display` of [`RecipeNodeId`] and [`StepId`] — the bare tag,
//!   the words of a node no document at hand holds, and of a stored
//!   reference. The edit, load and save doors all hold a document, so
//!   each speaks.
//! - [`Speaker`] — a sentence written once over the speaker, for a
//!   refusal that holds bare ids (one the evaluation memo reuses, or
//!   one a door raised from an evaluation alone): its `Display` says
//!   each node by tag ([`Speaker::TAG`]), and its `spoken(doc)` says
//!   each as the document of the frame handing it out holds it
//!   ([`Speaker::of`]). A site that holds the document and carries
//!   such a value whole keeps the nodes its words name as
//!   [`HeldNodes`] ([`held_by`]), and says them back with no document
//!   at hand ([`Speaker::held`]). Inside a line that already names a
//!   node ([`Speaker::about`]), that node reads `this <noun>`, so no
//!   sentence names it twice.
//!   A speaker stamps each mention with its document; a value whose ids
//!   are another document's (a part's fault, a route's hop) is said by
//!   that document's speaker, or carries that document.
//! - [`FullId`] — the whole id, for a machine channel (a
//!   binding's `repr`, a goldened report) where two ids must never
//!   print alike.
//!
//! A [`StableName`] is a stored reference with no document behind it,
//! so its own `Display` says its nodes and its profile steps by tag; a
//! sentence made where the document is at hand says it as a
//! [`SpokenName`], each step where the profile pane shows it. Both are
//! [`SiteSpeaker::name`]'s one sentence, in full; a speaker holding the
//! name's table says it at a detail that tells it apart there
//! ([`Speaker::within`]).

use core::fmt;

pub mod sentence;

use sentence::Readers;
pub use sentence::{
    ByTag, Lines, Mention, Mentioned, Put, Run, SaidName, SaidNode, SaidVar, Sentence, ToldText,
};

use std::sync::Arc;

use crate::DocumentId;
use crate::doc::Doc;
use crate::label::Label;
use crate::names::words::Detail;
use crate::names::{NameTable, StableName};
use crate::node::{MintId, Node, RecipeNodeId, SectionId, SlotId, StepId, StrutId};
use crate::program::ProfilePayload;

/// How many hex digits a tag shows (`test_utils::refusal::NODE_TAG_DIGITS`
/// mirrors it, so the refusal-shape oracle does not read a tag as a
/// leaked document id).
const TAG_DIGITS: usize = 12;

/// How far a tag shifts the id's digest: it shows the HIGH
/// [`TAG_DIGITS`] hex digits. A digest is the head of a hash read
/// big-endian (`crate::mint`), so its leading digits are the hash's
/// own, and a tag is the digest's prefix — the rule a `DocRef`'s pin
/// prefix follows. The mint ordinal is not in the tag: ordinals repeat
/// across documents and branches, where the digest tells ids apart.
const TAG_SHIFT: u32 = 64 - 4 * TAG_DIGITS as u32;

fn write_tag(f: &mut dyn fmt::Write, id: MintId) -> fmt::Result {
    write!(
        f,
        "{:0width$x}",
        id.digest() >> TAG_SHIFT,
        width = TAG_DIGITS
    )
}

/// The bare tag: the digest's high 48 bits as 12 lowercase hex digits,
/// the first twelve of its sixteen (`3fa9c1d2a0b1`).
impl fmt::Display for RecipeNodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag(f, self.0)
    }
}

/// The bare tag, spelled as a node's is.
impl fmt::Display for StepId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag(f, self.0)
    }
}

/// The bare tag, spelled as a node's is.
impl fmt::Display for SectionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag(f, self.0)
    }
}

/// The bare tag, spelled as a node's is.
impl fmt::Display for StrutId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag(f, self.0)
    }
}

/// The bare tag, spelled as a node's is.
impl fmt::Display for crate::text::CharId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_tag(f, self.0)
    }
}

/// **A read's tag**: `read` and the variable's digest as a node's tag is
/// spelled (`read 3fa9c1d2a0b1`) — how a name said by tag says the read
/// a carry came through, where no document says what defines it.
pub(crate) struct ReadTag(pub(crate) crate::var::VarId);

impl fmt::Display for ReadTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("read ")?;
        write_tag(f, self.0.0)
    }
}

/// **An id shown whole**: its mint ordinal in decimal, a colon, and
/// its digest as 16 lowercase hex digits, zero-padded
/// (`3:3fa9c1d2a0b1c3d4`). The machine channel's spelling, where a
/// tag's abbreviation could make two ids read alike, and the wire's
/// ([`MintId`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FullId(pub MintId);

impl fmt::Display for FullId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl RecipeNodeId {
    /// The id shown whole ([`FullId`]).
    #[must_use]
    pub fn full(self) -> FullId {
        FullId(self.0)
    }
}

impl StepId {
    /// The id shown whole ([`FullId`]).
    #[must_use]
    pub fn full(self) -> FullId {
        FullId(self.0)
    }
}

impl SectionId {
    /// The id shown whole ([`FullId`]).
    #[must_use]
    pub fn full(self) -> FullId {
        FullId(self.0)
    }
}

impl StrutId {
    /// The id shown whole ([`FullId`]).
    #[must_use]
    pub fn full(self) -> FullId {
        FullId(self.0)
    }
}

/// `#` and the whole id, `#3:3fa9c1d2a0b1c3d4`: the one spelling of a
/// variable with no name, the text [`crate::unparse`] writes for its
/// reader.
impl fmt::Display for crate::var::VarId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.full())
    }
}

impl crate::var::VarId {
    /// The id shown whole ([`FullId`]).
    #[must_use]
    pub fn full(self) -> FullId {
        FullId(self.0)
    }
}

/// **A variable as a person reads it** (VARIABLES-DESIGN VR2): its
/// name (`w`), or `#3:3fa9c1d2a0b1c3d4` when it has none (the
/// [`crate::var::VarId`] spelling, which a formula's reader shares). Built by
/// [`Doc::spoken_var`] from the document that holds the variable;
/// refusals carry it the way they carry a [`SpokenNode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenVar {
    id: crate::var::VarId,
    name: Option<crate::doc::VarName>,
}

impl SpokenVar {
    /// `id`, under `name` when it has one.
    #[must_use]
    pub fn new(id: crate::var::VarId, name: Option<crate::doc::VarName>) -> Self {
        Self { id, name }
    }

    /// The variable this sentence names.
    #[must_use]
    pub fn id(&self) -> crate::var::VarId {
        self.id
    }

    /// Its name, when the document held one.
    #[must_use]
    pub fn name(&self) -> Option<&crate::doc::VarName> {
        self.name.as_ref()
    }

    /// This variable spoken again from `doc`, a later version of the
    /// document it was spoken from: under the name `doc` holds for it
    /// now (none, after a clear), or as it was said when `doc` does not
    /// hold it — a deleted variable, or one a refused declare would
    /// have minted. An id names one variable within a document's
    /// history, as [`SpokenNode::respoken`] says of a node.
    #[must_use]
    pub fn respoken<P>(&self, doc: &Doc<P>) -> Self {
        if doc.var(self.id).is_some() {
            doc.spoken_var(self.id)
        } else {
            self.clone()
        }
    }
}

impl SpokenVar {
    /// The variable as text ([`sentence::spell`]'s, for a variable).
    fn spell(&self, f: &mut dyn fmt::Write) -> fmt::Result {
        match &self.name {
            Some(name) => write!(f, "{name}"),
            None => write!(f, "{}", self.id),
        }
    }
}

/// **A space as a person reads it** (D10 `[placement.spaces]`): `the
/// world`, a named space by its name, a `new_space()` as its node, and a
/// construction's space as `the space of` its construction. Built by
/// [`Doc::spoken_space`] from the document that holds the space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenSpace {
    id: crate::var::VarId,
    name: Option<crate::doc::VarName>,
    /// The node minting it, and whether it is a `new_space()` (said as
    /// itself) rather than a construction (said as its space's owner).
    of: Option<(SpokenNode, bool)>,
}

impl SpokenSpace {
    /// The space this sentence names.
    #[must_use]
    pub fn id(&self) -> crate::var::VarId {
        self.id
    }
}

/// Its node said as the document it was spoken from held it, stamped
/// with the speaker's document.
impl Say for SpokenSpace {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        if self.id == crate::var::VarId::WORLD {
            return f.write_str("the world");
        }
        match (&self.name, &self.of) {
            (Some(name), _) => {
                f.write_str("`")?;
                f.var(by.var(&SpokenVar::new(self.id, Some(name.clone()))))?;
                f.write_str("`")
            }
            (None, Some((node, true))) => f.node(by.mention(node)),
            (None, Some((node, false))) => {
                f.write_str("the space of ")?;
                f.node(by.mention(node))
            }
            (None, None) => {
                f.by_tag(sentence::ByTag::Space(self.id));
                Ok(())
            }
        }
    }
}

impl<P> Doc<P> {
    /// `id`, a space, as a sentence names it ([`SpokenSpace`]).
    pub fn spoken_space(&self, id: crate::var::VarId) -> SpokenSpace {
        let of = self.defined_by(id).map(|(node, _)| {
            (
                self.spoken(node),
                self.node(node).is_some_and(Node::is_new_space),
            )
        });
        SpokenSpace {
            id,
            name: self.var_name(id).cloned(),
            of,
        }
    }
}

/// **A recipe node as a person reads it**: its label and its tag
/// (`"base plate" (3fa9c1d2a0b1)`, with a `"` or `\` in the label
/// escaped by a `\`), its kind and tag when it has no label
/// (`Extrude 3fa9c1d2a0b1`), or `node 3fa9c1d2a0b1` for an id the
/// document it was spoken from did not hold. The kind is not repeated
/// beside a label: the label and the tag already say which node. It
/// has no `Display`: a sentence carries it as a [`Mention`], and
/// [`sentence::spell`] says it.
///
/// Built by [`Doc::spoken`] from the document that holds the node, and
/// spoken again from a later version by [`SpokenNode::respoken`].
/// The tag is always said: labels repeat, and a kept sentence finds
/// its node after a rename by the tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenNode {
    id: RecipeNodeId,
    /// The kind noun, `None` for an id the document does not hold.
    kind: Option<&'static str>,
    /// The node's label, `None` when it has none or is not held. Boxed
    /// so that a spoken node stays 40 bytes on a 64-bit target (the
    /// id's two words, the kind's two words, the box): the edit
    /// refusals hold up to two, and every edit door returns them by
    /// value.
    label: Option<Box<Label>>,
}

// The width the label's box buys, held where clippy measures it: an
// unboxed label makes it 56 bytes, and `PersistError`, which carries an
// `EditError`, crosses clippy's 128-byte large-`Err` line.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(core::mem::size_of::<SpokenNode>() == 40);

impl SpokenNode {
    /// A spoken node with no document behind it, for a fixture that
    /// builds by hand what a document would say.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn forged(
        id: RecipeNodeId,
        kind: Option<&'static str>,
        label: Option<Label>,
    ) -> Self {
        Self {
            id,
            kind,
            label: label.map(Box::new),
        }
    }

    /// A node no document at hand holds: `node <tag>`, what
    /// [`Doc::spoken`] answers for an id its document does not hold.
    #[must_use]
    pub fn absent(id: RecipeNodeId) -> Self {
        Self {
            id,
            kind: None,
            label: None,
        }
    }

    /// The node an insert is minting, before the document holds it:
    /// its kind and tag. An insert carries no label, so it has none.
    pub(crate) fn entering<P, S: crate::Slot>(id: RecipeNodeId, node: &Node<P, S>) -> Self {
        Self {
            id,
            kind: Some(node_kind_noun(node)),
            label: None,
        }
    }

    /// The node this sentence names.
    #[must_use]
    pub fn id(&self) -> RecipeNodeId {
        self.id
    }

    /// The node's kind noun ([`node_kind_noun`]), `None` when the
    /// document it was first spoken from did not hold the node.
    #[must_use]
    pub fn kind(&self) -> Option<&'static str> {
        self.kind
    }

    /// The node's label as the document held it when this was built,
    /// `None` when it had none.
    #[must_use]
    pub fn label(&self) -> Option<&Label> {
        self.label.as_deref()
    }

    /// This node where the sentence knows what it is, mentioned in
    /// `document`: as it was spoken, or `<noun> <tag>` when its
    /// document did not hold it ([`Speaker::node_as`]'s spelling).
    pub fn as_noun(&self, noun: &'static str, document: Option<DocumentId>) -> SaidNode {
        SaidNode::of(noun, Some(self.clone()), document)
    }

    /// **This node spoken again from `doc`, a later version of the
    /// document it was spoken from**: as `doc` holds it now, or as it
    /// was first spoken when either document lacks it. A node `doc`
    /// does not hold — one a refused insert was minting, one a later
    /// edit deleted — keeps what it was; a node the first document did
    /// not hold stays `node <tag>`, since a sentence names a node by
    /// its tag alone only to say that it is not there.
    ///
    /// **Within one document's history an id names one node**, which
    /// is what makes this sound. An id is the head of the document's
    /// mint chain at the insert that minted it ([`crate::mint`]), a
    /// digest of every minting edit before it, so two versions that
    /// part from one value — an undo, then a different insert — mint
    /// different ids from there on (pinned by the viewer's
    /// `node_labels::an_undo_then_a_different_insert_mints_a_different_id`).
    /// An id is not document-scoped, so `doc` is never a version of
    /// another document: that document's chain says nothing about
    /// these ids. Every `respoken` in this tree and the viewer cites
    /// this paragraph.
    #[must_use]
    pub fn respoken<P>(&self, doc: &Doc<P>) -> Self {
        if self.kind.is_some() && doc.node(self.id).is_some() {
            doc.spoken(self.id)
        } else {
            self.clone()
        }
    }
}

impl SpokenNode {
    /// The node as text ([`sentence::spell`]'s, for a node).
    fn spell(&self, f: &mut dyn fmt::Write) -> fmt::Result {
        match (self.kind, &self.label) {
            (Some(_), Some(label)) => {
                f.write_str("\"")?;
                // The quote and the escape are escaped, so a label
                // holding `"` cannot read as the end of the quotation.
                for ch in label.as_str().chars() {
                    if matches!(ch, '"' | '\\') {
                        f.write_str("\\")?;
                    }
                    f.write_char(ch)?;
                }
                write!(f, "\" ({})", self.id)
            }
            (kind, _) => write!(f, "{} {}", kind.unwrap_or("node"), self.id),
        }
    }
}

/// **A stable name as a person reads it**: its words
/// ([`crate::LeafRole`]) with every node and profile step said as the
/// document held them, `the end cap of "base plate" (3fa9c1d2a0b1)` —
/// [`SiteSpeaker::name`]'s sentence, kept.
///
/// Built by [`Doc::spoken_name`] from the document a sentence speaks
/// from, under [`SpokenNode`]'s rule. Boxed, so that a refusal carrying
/// one stays the width of a pointer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpokenName(Box<SpokenNameParts>);

/// [`SpokenName`]'s parts, behind its box: the name, the node that
/// holds it, and every other node and profile step its sentence says.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SpokenNameParts {
    name: StableName,
    minter: SpokenNode,
    held: HeldNodes,
}

impl HoldsNodes for SpokenNameParts {
    fn speak(&self, id: RecipeNodeId) -> SpokenNode {
        if id == self.minter.id() {
            self.minter.clone()
        } else {
            self.held.speak(id)
        }
    }

    fn step(&self, id: StepId) -> Option<StepAt> {
        self.held.step(id)
    }

    fn character(&self, id: crate::CharId) -> Option<(usize, char)> {
        self.held.character(id)
    }

    fn section_at(&self, loft: RecipeNodeId, id: SectionId) -> Option<(usize, usize)> {
        self.held.section_at(loft, id)
    }

    fn strut_at(&self, loft: RecipeNodeId, id: StrutId) -> Option<usize> {
        self.held.strut_at(loft, id)
    }

    fn sole_profile(&self, feature: RecipeNodeId) -> Option<RecipeNodeId> {
        self.held.sole_profile(feature)
    }

    fn carry(&self, id: RecipeNodeId) -> Option<Carry> {
        self.held.carry(id)
    }

    fn pins(&self, instance: RecipeNodeId) -> Option<crate::ident::DocRef> {
        self.held.pins(instance)
    }

    /// A name spoken with no document behind it ([`SpokenName::absent`])
    /// is said by tag.
    fn minted(&self, _: RecipeNodeId) -> bool {
        true
    }

    fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        HoldsNodes::part(&self.held, part)
    }

    fn site_of(&self, var: crate::var::VarId) -> Option<RecipeNodeId> {
        self.held.site_of(var)
    }

    fn output_of(&self, var: crate::var::VarId) -> Option<OutputOf> {
        self.held.output_of(var)
    }

    fn speak_var(&self, id: crate::var::VarId) -> Option<crate::doc::VarName> {
        self.held.speak_var(id)
    }

    fn document(&self) -> Option<DocumentId> {
        self.held.document()
    }
}

impl SpokenName {
    /// A spoken name with no document behind it, for a fixture that
    /// builds by hand what a document would say.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn forged(name: StableName, minter: SpokenNode) -> Self {
        Self::new(name, minter, HeldNodes::default())
    }

    fn new(name: StableName, minter: SpokenNode, held: HeldNodes) -> Self {
        Self(Box::new(SpokenNameParts { name, minter, held }))
    }

    /// A name none of whose nodes a document at hand holds: each said
    /// `node <tag>`, as [`StableName`]'s own `Display` says it.
    #[must_use]
    pub fn absent(name: StableName) -> Self {
        let minter = SpokenNode::absent(name.node);
        Self::new(name, minter, HeldNodes::default())
    }

    /// The name, as the document stores it.
    #[must_use]
    pub fn name(&self) -> &StableName {
        &self.0.name
    }

    /// The node that minted it ([`StableName::node`]), spoken.
    #[must_use]
    pub fn minter(&self) -> &SpokenNode {
        &self.0.minter
    }

    /// **This name with its profile steps said as `doc` draws them**,
    /// its nodes kept as spoken: for a row about the edit that made
    /// `doc`, read with `doc`'s program on screen. A step `doc` still
    /// draws is said where it sits now; one `doc` no longer draws, by
    /// its tag, as [`HeldNodes::respoken`] says it — the row it sat at
    /// may now be another step's, so no sentence mixes the two
    /// programs' rows.
    #[must_use]
    pub fn steps_respoken<P: ProfilePayload>(&self, doc: &Doc<P>) -> Self {
        let held = &self.0.held;
        Self::new(
            self.name().clone(),
            self.minter().clone(),
            HeldNodes {
                facts: held
                    .facts
                    .iter()
                    .filter_map(|fact| match fact {
                        NodeFact::Step(id, _) => Some(NodeFact::Step(*id, doc.step(*id)?)),
                        other => Some(other.clone()),
                    })
                    .collect(),
                ..held.clone()
            },
        )
    }

    /// This name with its nodes and steps spoken again from `doc`, a
    /// later version of the document it was spoken from
    /// ([`HeldNodes::respoken`]).
    #[must_use]
    pub fn respoken<P: ProfilePayload>(&self, doc: &Doc<P>) -> Self {
        Self::new(
            self.name().clone(),
            self.minter().respoken(doc),
            self.0.held.respoken(doc),
        )
    }
}

/// The name as it was spoken, in the document it was spoken from:
/// the speaker is not asked.
impl Say for SpokenName {
    fn say(&self, f: &mut Sentence, _by: Speaker<'_>) -> fmt::Result {
        let by = Speaker {
            doc: Some(&*self.0),
            kept: None,
            subject: None,
            scope: None,
            enclosing: Site::Unread,
        };
        f.name(by.minted().name(self.name()))
    }
}

impl<P: ProfilePayload> Doc<P> {
    /// The name `name` as a sentence speaks it ([`SpokenName`]): every
    /// node and step its words say, read off this document now. It is read
    /// nowhere: what the mint log does not hold is said by its kind.
    #[must_use]
    pub fn spoken_name(&self, name: &StableName) -> SpokenName {
        let recording = Recording {
            doc: self,
            said: core::cell::RefCell::default(),
        };
        let by = Speaker {
            doc: Some(&recording),
            kept: None,
            subject: None,
            scope: None,
            enclosing: Site::Unread,
        };
        // Said only to be heard: the sentence is the one authority on
        // which nodes and steps it says, so what is kept is what it
        // named.
        let _ = Sentence::new().name(by.minted().name(name));
        let mut held = recording.held();
        // The minter is held apart, and a node the document does not
        // hold is said by its tag whether held or not, so it is kept
        // out: such a name says what [`SpokenName::absent`]'s says, and
        // differs from it only in knowing the document it was spoken
        // from.
        held.nodes = held
            .nodes
            .iter()
            .filter(|node| node.id() != name.node && node.kind().is_some())
            .cloned()
            .collect();
        SpokenName::new(name.clone(), self.spoken(name.node), held)
    }
}

impl<P> Doc<P> {
    /// The node `id` as a sentence speaks it ([`SpokenNode`]), read off
    /// this document now.
    #[must_use]
    pub fn spoken(&self, id: RecipeNodeId) -> SpokenNode {
        match self.node(id) {
            Some(node) => SpokenNode {
                id,
                kind: Some(node_kind_noun(node)),
                label: self.label(id).cloned().map(Box::new),
            },
            None => SpokenNode::absent(id),
        }
    }
}

/// **Who says a sentence's nodes**: a refusal's sentence is written
/// once and said two ways. Its own `Display` says each node by its tag
/// ([`Speaker::TAG`], where no document is at hand), and the frame that
/// holds the document the ids are spelled in says each as that
/// document holds it now ([`Speaker::of`]). A value the evaluation
/// memo reuses, or one a door raised from an evaluation alone, keeps
/// its bare ids and is said this way by the frame that hands it out,
/// unless its memo key fixes the labels too ([`Speaker::held`]).
#[derive(Clone, Copy)]
pub struct Speaker<'a> {
    /// The document each node is read off, `None` for the tag.
    doc: Option<&'a dyn HoldsNodes>,
    /// The nodes a node `doc` does not hold is said as
    /// ([`Speaker::or_held`]).
    kept: Option<&'a HeldNodes>,
    /// The node the enclosing sentence is about ([`Speaker::about`]).
    subject: Option<RecipeNodeId>,
    /// The name tables a name is said within ([`Speaker::within`]),
    /// `None` for the full form.
    scope: Option<Scope<'a>>,
    /// Where the sentence this one is nested in reads its names
    /// ([`Speaker::here`]).
    enclosing: Site,
}

/// **The run a [`Speaker`] says names within**, and whether its tables
/// are of the document the speaker speaks for. Inside a part they are
/// not: they are keyed by the ids of the document that adds it, which can
/// be the part's too, and only the run's parts are read off it.
#[derive(Clone, Copy)]
struct Scope<'a> {
    run: &'a dyn NameTables,
    own: bool,
}

/// **A [`Speaker`] of the names read at one place**
/// ([`Speaker::at`], [`Speaker::through`], [`Speaker::here`],
/// [`Speaker::unread`]): the only one that says a name
/// ([`SiteSpeaker::name`]), so whoever says one states where it was read,
/// or that it was read nowhere. The words do not turn on the place: the
/// name itself says which of its levels are a part's (names README, N1).
/// The type goes with
/// `work/refs/a-speaker-is-told-where-a-name-is-read-and-nothing-asks.md`.
#[derive(Clone, Copy)]
pub struct SiteSpeaker<'a> {
    by: Speaker<'a>,
    site: Site,
}

impl<'a> core::ops::Deref for SiteSpeaker<'a> {
    type Target = Speaker<'a>;

    fn deref(&self) -> &Speaker<'a> {
        &self.by
    }
}

/// Where a [`SiteSpeaker`]'s names were read, as its sayer states it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Site {
    /// At this node.
    Node(RecipeNodeId),
    /// Through a variable nothing at hand holds.
    Lost,
    /// Nowhere.
    Unread,
    /// Nowhere yet: a door says it of an edit it judges.
    Minted,
}

/// **The name tables a [`Speaker`] says names within**: a name is said
/// within the tables of the node that minted it, as an evaluation
/// answers them — one per output that carries names (a split's halves
/// two).
pub trait NameTables {
    /// The name tables of `node`'s outputs, empty where there are none.
    fn tables(&self, node: RecipeNodeId) -> Vec<&NameTable>;

    /// **The document of the part `part`**, at any depth, where it is at
    /// hand: what an instance's copy is said in the words of
    /// ([`crate::LeafRole`]).
    fn part(&self, _part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        None
    }
}

impl<T: topo::AtRestPolicy + geom_core::Decide> NameTables for crate::Evaluation<T> {
    fn tables(&self, node: RecipeNodeId) -> Vec<&NameTable> {
        self.named_outputs(node)
            .into_iter()
            .filter_map(|var| self.table(var))
            .collect()
    }

    fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        self.part_read(part)
    }
}

/// The tables of the nodes it evaluated: a node left out has none.
impl<T: topo::AtRestPolicy + geom_core::Decide> NameTables for crate::eval::ReadEvaluation<T> {
    fn tables(&self, node: RecipeNodeId) -> Vec<&NameTable> {
        self.evaluated().tables(node)
    }

    fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        self.evaluated().part(part)
    }
}

/// The parts kept with the nodes, and no table: what a value said from
/// them says a part's entity in the words of ([`held_within`]).
impl NameTables for HeldNodes {
    fn tables(&self, _: RecipeNodeId) -> Vec<&NameTable> {
        Vec::new()
    }

    fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        HoldsNodes::part(self, part)
    }
}

/// **What a mark's names are said by** ([`SiteSpeaker::entered`]).
pub(crate) enum Entered<'a> {
    /// The part, speaking its own ids at the node its product is read at,
    /// and that node where it is the gather of the product's bodies
    /// ([`crate::Node::Assemble`]), which makes and draws nothing of its
    /// own.
    Part(SiteSpeaker<'a>, Option<RecipeNodeId>),
    /// The same speaker: one with no document says every id by its tag,
    /// which claims nobody's.
    ByTag,
    /// Nobody: the part is not at hand.
    NotAtHand,
}

/// A document a [`Speaker`] reads nodes and profile steps off.
trait HoldsNodes {
    fn speak(&self, id: RecipeNodeId) -> SpokenNode;
    /// The document whose ids these are, `None` where none is known.
    fn document(&self) -> Option<DocumentId>;
    /// Where the profile step `id` sits, `None` where no profile held
    /// here draws it.
    fn step(&self, id: StepId) -> Option<StepAt>;
    /// The character that `id` identifies, and its place in its text counted
    /// from 0, `None` where no text held here has it.
    fn character(&self, _id: crate::CharId) -> Option<(usize, char)> {
        None
    }
    /// The one profile `feature` reads, or the one path where it reads no
    /// profile; `None` where it reads neither or several, or is not held
    /// here.
    fn sole_profile(&self, feature: RecipeNodeId) -> Option<RecipeNodeId>;
    /// What the node `id` makes of an entity it carries in
    /// ([`Carry`]), `None` where it carries none, or is not held here.
    fn carry(&self, id: RecipeNodeId) -> Option<Carry>;
    /// The part that the instance `instance` pins, `None` where it is not
    /// held here, or is no instance.
    fn pins(&self, instance: RecipeNodeId) -> Option<crate::ident::DocRef>;
    /// Whether `id` is one of this document's nodes, live or deleted
    /// ([`Doc::has_minted`]).
    fn minted(&self, id: RecipeNodeId) -> bool;
    /// The document of the part `part`, where it was kept with these.
    fn part(&self, _part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        None
    }
    /// The operation a name read through `var` is read at
    /// ([`Doc::read_operation`]), where it is held here.
    fn site_of(&self, var: crate::var::VarId) -> Option<RecipeNodeId>;
    /// The operation and port defining the variable `var`, `None` where
    /// it is no output, or is not held here.
    fn output_of(&self, var: crate::var::VarId) -> Option<OutputOf>;
    /// The name the document holds for the variable `id`, if any.
    fn speak_var(&self, id: crate::var::VarId) -> Option<crate::doc::VarName>;
    /// The name a measure reading the variable `id` as it is gives it
    /// first ([`crate::checks::quieting::tool_name`]), where the
    /// document holds it.
    fn tool_name(&self, _id: crate::var::VarId) -> Option<crate::doc::VarName> {
        None
    }
    /// The body the placement `id` copies, as it can be said, where the
    /// document holds the placement.
    fn placed_body(&self, _id: RecipeNodeId) -> Option<crate::var::VarId> {
        None
    }
    /// The space `id`, spoken: by its name alone where the document is
    /// not at hand.
    fn spoken_space(&self, id: crate::var::VarId) -> SpokenSpace {
        let (name, of) = (self.speak_var(id), None);
        SpokenSpace { id, name, of }
    }
    /// The operation `id` is an output of, and its port's name, where
    /// the document holds it.
    fn output_port(&self, _id: crate::var::VarId) -> Option<(RecipeNodeId, &'static str)> {
        None
    }
    /// The 1-based position of the constraint `mate` names in its
    /// placement's bundle, where the document holds it.
    fn constraint_at(&self, _mate: crate::mate::MateRef) -> Option<usize> {
        None
    }
    /// The 1-based position of the section `id` in the loft `loft`, and
    /// how many sections the loft has, where the document holds it there.
    fn section_at(&self, _loft: RecipeNodeId, _id: SectionId) -> Option<(usize, usize)> {
        None
    }
    /// The 1-based position of the strut `id` in the list of `loft`'s
    /// match, where the document holds it there.
    fn strut_at(&self, _loft: RecipeNodeId, _id: StrutId) -> Option<usize> {
        None
    }
    /// A reader of `id` at `dim` as written ([`Doc::written`]), where
    /// the document holds what `id` holds.
    fn written(
        &self,
        _id: crate::var::VarId,
        _dim: crate::expr::Dimension,
    ) -> Option<crate::Formula> {
        None
    }
    /// Where name `reference` of the selection `var`, read at `node`'s
    /// operand `slot`, sits as a person reads it
    /// ([`Node::selection_slot`]), `None` where the selection there does
    /// not hold `name`.
    fn selection_slot(
        &self,
        _node: RecipeNodeId,
        _slot: crate::OperandSlot,
        _var: crate::var::VarId,
        _reference: usize,
        _name: &StableName,
    ) -> Option<(&'static str, String)> {
        None
    }
    /// What the node `id` calls its slot `slot` ([`Node::slot_label`]),
    /// `None` where it is not held here.
    fn slot_label(&self, _id: RecipeNodeId, _slot: SlotId) -> Option<String> {
        None
    }
}

impl<P: ProfilePayload> HoldsNodes for Doc<P> {
    fn slot_label(&self, id: RecipeNodeId, slot: SlotId) -> Option<String> {
        Some(self.node(id)?.slot_label(slot))
    }
    fn speak(&self, id: RecipeNodeId) -> SpokenNode {
        self.spoken(id)
    }
    fn document(&self) -> Option<DocumentId> {
        Some(self.id())
    }
    fn constraint_at(&self, mate: crate::mate::MateRef) -> Option<usize> {
        self.node(mate.placement)
            .and_then(crate::mate::solve::bundle_of)?
            .iter()
            .position(|c| c.id == mate.id)
            .map(|k| k + 1)
    }

    fn character(&self, id: crate::CharId) -> Option<(usize, char)> {
        self.vars().values().find_map(|held| {
            let text = held.def().text()?;
            let at = text.ids().iter().position(|held| *held == id)?;
            Some((at, text.as_str().chars().nth(at)?))
        })
    }

    fn section_at(&self, loft: RecipeNodeId, id: SectionId) -> Option<(usize, usize)> {
        let ids = self.node(loft)?.loft_section_ids()?;
        ids.iter()
            .position(|&s| s == Some(id))
            .map(|k| (k + 1, ids.len()))
    }

    fn strut_at(&self, loft: RecipeNodeId, id: StrutId) -> Option<usize> {
        let ids = self.node(loft)?.loft_strut_ids()?;
        ids.iter().position(|&s| s == Some(id)).map(|k| k + 1)
    }

    fn written(
        &self,
        id: crate::var::VarId,
        dim: crate::expr::Dimension,
    ) -> Option<crate::Formula> {
        Some(Doc::written(self, &crate::Expr::var(id, dim)))
    }

    fn speak_var(&self, id: crate::var::VarId) -> Option<crate::doc::VarName> {
        self.var_name(id).cloned()
    }

    fn tool_name(&self, id: crate::var::VarId) -> Option<crate::doc::VarName> {
        crate::checks::quieting::tool_name(self, id)
    }

    fn placed_body(&self, id: RecipeNodeId) -> Option<crate::var::VarId> {
        let copied = self.copied_read(id)?;
        // A name or a label is what a person knows the body by; an unnamed
        // source or placement only passes on the body an operation makes.
        if self.var_name(copied).is_some() {
            return Some(copied);
        }
        let body = self.source_root(copied)?;
        let (node, _) = self.defined_by(body)?;
        match self.label(node) {
            Some(_) => Some(body),
            None => self.placed_body(node).or(Some(body)),
        }
    }

    fn spoken_space(&self, id: crate::var::VarId) -> SpokenSpace {
        Self::spoken_space(self, id)
    }

    fn output_port(&self, id: crate::var::VarId) -> Option<(RecipeNodeId, &'static str)> {
        let (node, port) = self.defined_by(id)?;
        let name = self.node(node)?.outputs().get(usize::from(port))?.name;
        Some((node, name))
    }

    fn step(&self, id: StepId) -> Option<StepAt> {
        self.ids().iter().find_map(|node| {
            let (payload, chain) = match self.node(*node)? {
                Node::Profile(payload) => (payload, false),
                Node::Path(payload) => (payload, true),
                _ => return None,
            };
            let written = payload.step_ids()?;
            written.iter().enumerate().find_map(|(loop_, ids)| {
                ids.iter().position(|step| *step == id).map(|row| StepAt {
                    profile: *node,
                    loop_: (!chain).then_some(loop_),
                    row,
                    sole: written.len() == 1,
                    whole_circle: payload
                        .loops()
                        .and_then(|loops| loops.get(loop_))
                        .is_some_and(crate::LoopEntry::draws_a_circle),
                })
            })
        })
    }

    fn sole_profile(&self, feature: RecipeNodeId) -> Option<RecipeNodeId> {
        self.node(feature)?;
        let inputs = self.upstream(feature);
        let sole = |is: fn(&Node<_>) -> bool| {
            let mut held = inputs
                .iter()
                .filter(|input| self.node(**input).is_some_and(is));
            (held.next().copied(), held.next().is_some())
        };
        match sole(|n| matches!(n, Node::Profile(_))) {
            (Some(one), several) => (!several).then_some(one),
            (None, _) => match sole(|n| matches!(n, Node::Path(_))) {
                (Some(one), false) => Some(one),
                _ => None,
            },
        }
    }

    fn carry(&self, id: RecipeNodeId) -> Option<Carry> {
        Some(match self.node(id)? {
            Node::Union { .. } => Carry::Union,
            Node::Intersect { .. } => Carry::Intersect,
            Node::Subtract { .. } => Carry::Subtract,
            _ => return None,
        })
    }

    fn pins(&self, instance: RecipeNodeId) -> Option<crate::ident::DocRef> {
        match self.node(instance)? {
            Node::InstantiatePart { doc_ref, .. } => Some(*doc_ref),
            _ => None,
        }
    }

    fn minted(&self, id: RecipeNodeId) -> bool {
        self.has_minted(id)
    }

    fn site_of(&self, var: crate::var::VarId) -> Option<RecipeNodeId> {
        self.read_operation(var)
    }

    fn output_of(&self, var: crate::var::VarId) -> Option<OutputOf> {
        let (node, port) = self.var(var)?.def().output()?;
        let ports = self.node(node)?.outputs();
        // A construction's space is no part of what it holds: a read of
        // its one other output is said by the node alone, and a read of
        // the space by its port.
        let space = |p: &crate::node::OutputPort| {
            p.kind == crate::node::PortKind::Of(crate::VarKind::Space)
        };
        let at = ports.get(usize::from(port))?;
        let held = ports.iter().filter(|p| !space(p)).count();
        let port = if space(at) {
            (held > 0).then_some(at.name)
        } else {
            (held > 1).then_some(at.name)
        };
        Some(OutputOf { node, port })
    }

    fn selection_slot(
        &self,
        node: RecipeNodeId,
        slot: crate::OperandSlot,
        var: crate::var::VarId,
        reference: usize,
        name: &StableName,
    ) -> Option<(&'static str, String)> {
        (self.selection(var)?.names.get(reference)? == name)
            .then(|| self.node(node)?.selection_slot(slot, reference))
            .flatten()
    }
}

/// **Where a profile step sits, as the profile pane numbers it**: its
/// profile, its loop and its row, both from zero — `loop 0 step 2`, the
/// address the pane's rows and every program refusal read. The step's
/// id is shown on no screen, so a sentence says this wherever a
/// document holds the step, and says the profile wherever the feature
/// does not fix it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepAt {
    profile: RecipeNodeId,
    /// The loop, `None` for a step of a path, which has one chain.
    loop_: Option<usize>,
    row: usize,
    /// The profile is one written loop.
    sole: bool,
    /// Whether the loop is written as a circle
    /// ([`crate::LoopEntry::draws_a_circle`]).
    whole_circle: bool,
}

impl StepAt {
    /// Whether the step's loop is the one its profile is written as.
    pub(crate) fn in_the_sole_loop(self) -> bool {
        self.sole
    }

    /// The profile or path node whose program draws the step.
    pub(crate) fn profile(self) -> RecipeNodeId {
        self.profile
    }

    /// The loop it is a step of, as the profile numbers it, `None` for a
    /// path's.
    pub(crate) fn loop_(self) -> Option<usize> {
        self.loop_
    }

    /// Whether that loop is written as one circle, which no vertex of it
    /// shows, and not as a circle its author split.
    pub(crate) fn whole_circle(self) -> bool {
        self.whole_circle
    }
}

impl fmt::Display for StepAt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.loop_ {
            Some(loop_) => write!(f, "loop {loop_} step {}", self.row),
            None => write!(f, "step {}", self.row),
        }
    }
}

/// **The nodes a refusal names, as the document its ids are numbered in
/// held them** ([`held_by`]): kept beside a refusal value carried whole,
/// so it speaks them ([`Speaker::held`]) with no document at hand.
/// Empty, every node is said by its tag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeldNodes {
    /// The document they were held from, whose ids these are; `None`
    /// where none is known (an empty hold, or one said by tag). Boxed,
    /// so that a refusal carrying a hold stays under clippy's 128-byte
    /// large-`Err` line.
    document: Option<Box<HeldFrom>>,
    nodes: Box<[SpokenNode]>,
    vars: Box<[SpokenVar]>,
    /// What the words read beyond a node's name — where a profile step
    /// sits, a feature's sole profile, what a node makes of what it
    /// carries in, a read's operation: one slice for every kind of
    /// fact rather than one per kind, so a refusal carrying a hold stays
    /// narrow.
    facts: Box<[NodeFact]>,
}

/// The document a hold is from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldFrom {
    document: DocumentId,
    /// The documents of the parts whose names were said, which outlive a
    /// deleted copy here ([`held_within`]).
    parts: Vec<HeldPart>,
}

impl HeldFrom {
    /// A hold from `document` that said no part's name.
    fn of(document: DocumentId) -> Box<Self> {
        Box::new(Self {
            document,
            parts: Vec::new(),
        })
    }
}

/// A part's document as it was said from. A reference pins its content,
/// so two of one reference are one document.
#[derive(Clone)]
struct HeldPart(crate::ident::DocRef, Arc<crate::ProfileDoc>);

impl fmt::Debug for HeldPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl PartialEq for HeldPart {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for HeldPart {}

/// **What a node makes of an entity it carries in** ([`crate::RoleSeg::From`]),
/// as a name's words say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Carry {
    /// Joined into a union.
    Union,
    /// Intersected.
    Intersect,
    /// A tool's, cut in.
    Subtract,
}

/// **The operation and port defining a variable**, the port named where
/// the operation has several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OutputOf {
    node: RecipeNodeId,
    port: Option<&'static str>,
}

/// One thing a sentence's words read off the document beyond a node's
/// name ([`HeldNodes::facts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
enum NodeFact {
    /// A profile step, where the document drew it.
    Step(StepId, StepAt),
    /// A character of a text, by its identity.
    Character(crate::CharId, usize, char),
    /// A feature, with the one profile it read.
    SoleProfile(RecipeNodeId, RecipeNodeId),
    /// A node that carries entities in, with what it makes of them.
    Carry(RecipeNodeId, Carry),
    /// A variable an operation defines, with that operation and port.
    Output(crate::var::VarId, OutputOf),
    /// An instance, with the part it pinned.
    Pins(RecipeNodeId, crate::ident::DocRef),
    /// A variable a name was read through, with the operation it reads.
    Site(crate::var::VarId, RecipeNodeId),
    /// A constraint, with its 1-based position in its bundle.
    Constraint(crate::mate::MateRef, usize),
    /// A loft section, with its loft, its 1-based position there and
    /// the loft's section count.
    Section(RecipeNodeId, SectionId, (usize, usize)),
    /// A strut of a loft's match, with its loft and its 1-based position
    /// in the match's list.
    Strut(RecipeNodeId, StrutId, usize),
    /// A node's slot, with what the node calls it.
    Slot(RecipeNodeId, SlotId, Box<str>),
}

/// What a fact is about beyond its one id ([`NodeFact::key`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FactOf {
    /// The node's slot.
    Slot(SlotId),
}

impl NodeFact {
    /// What the fact is about: one fact is kept per key.
    fn key(&self) -> (u8, MintId, Option<FactOf>) {
        match self {
            Self::Step(id, _) => (0, id.0, None),
            Self::SoleProfile(node, _) => (1, node.0, None),
            Self::Carry(node, _) => (2, node.0, None),
            Self::Output(var, _) => (3, var.0, None),
            Self::Constraint(mate, _) => (4, mate.id.0, None),
            Self::Section(_, id, _) => (5, id.0, None),
            Self::Pins(instance, _) => (6, instance.0, None),
            Self::Site(var, _) => (7, var.0, None),
            Self::Strut(_, id, _) => (9, id.0, None),
            Self::Character(id, ..) => (10, id.0, None),
            Self::Slot(node, slot, _) => (8, node.0, Some(FactOf::Slot(*slot))),
        }
    }

    /// This fact read again from `doc`. A step where `doc` draws it
    /// now, let go where `doc` no longer draws it — then said by its
    /// tag, since the row it sat at may now be another step's. A node's
    /// fact as `doc` holds the node now, or as it was where `doc` does
    /// not hold it; let go where `doc` holds the node and no longer
    /// answers it.
    fn respoken<P: ProfilePayload>(self, doc: &Doc<P>) -> Option<Self> {
        match self {
            Self::Step(id, _) => Some(Self::Step(id, doc.step(id)?)),
            Self::SoleProfile(feature, _) if doc.node(feature).is_some() => {
                Some(Self::SoleProfile(feature, doc.sole_profile(feature)?))
            }
            Self::Carry(node, _) if doc.node(node).is_some() => {
                Some(Self::Carry(node, doc.carry(node)?))
            }
            Self::Output(var, _) if doc.var(var).is_some() => {
                Some(Self::Output(var, doc.output_of(var)?))
            }
            Self::Pins(instance, _) if doc.node(instance).is_some() => {
                Some(Self::Pins(instance, doc.pins(instance)?))
            }
            Self::Site(var, _) if doc.var(var).is_some() => {
                Some(Self::Site(var, doc.site_of(var)?))
            }
            Self::Section(loft, id, _) if doc.node(loft).is_some() => {
                Some(Self::Section(loft, id, doc.section_at(loft, id)?))
            }
            Self::Strut(loft, id, _) if doc.node(loft).is_some() => {
                Some(Self::Strut(loft, id, doc.strut_at(loft, id)?))
            }
            Self::Slot(node, slot, _) if doc.node(node).is_some() => {
                let label = doc.slot_label(node, slot)?.into_boxed_str();
                Some(Self::Slot(node, slot, label))
            }
            held => Some(held),
        }
    }
}

impl HeldNodes {
    /// `nodes`, each as it was spoken from the document `document`
    /// (`None` where none is known, a hold said by tag); of two for one
    /// id, the first.
    #[must_use]
    pub fn of_nodes(
        document: impl Into<Option<DocumentId>>,
        nodes: impl IntoIterator<Item = SpokenNode>,
    ) -> Self {
        let mut held: Vec<SpokenNode> = Vec::new();
        for node in nodes {
            if held.iter().all(|kept| kept.id() != node.id()) {
                held.push(node);
            }
        }
        Self {
            document: document.into().map(HeldFrom::of),
            nodes: held.into_boxed_slice(),
            vars: Box::default(),
            facts: Box::default(),
        }
    }

    /// These with what `said` keeps beyond the nodes, for a hold of
    /// `nodes` whose sentence `said` recorded.
    #[must_use]
    pub fn with_words_of(self, said: Self) -> Self {
        let nodes: Vec<SpokenNode> = said
            .nodes
            .into_iter()
            .filter(|node| self.nodes.iter().all(|held| held.id() != node.id()))
            .collect();
        Self {
            nodes: self.nodes.into_iter().chain(nodes).collect(),
            ..said
        }
    }

    /// The document these were held from, `None` where none is known:
    /// an empty hold, or one said by tag.
    #[must_use]
    pub fn document(&self) -> Option<DocumentId> {
        self.document.as_deref().map(|from| from.document)
    }

    /// Keeps `fact`, once per key.
    fn keep(&mut self, fact: NodeFact) {
        if self.facts.iter().all(|held| held.key() != fact.key()) {
            self.facts = self.facts.iter().cloned().chain([fact]).collect();
        }
    }

    /// The node `id` as it was kept, `node <tag>` when it was not.
    #[must_use]
    pub fn spoken(&self, id: RecipeNodeId) -> SpokenNode {
        self.speak(id)
    }

    /// These nodes spoken again from `doc`, a later version of the
    /// document they were held from ([`SpokenNode::respoken`]), and
    /// each fact read again ([`NodeFact::respoken`]).
    #[must_use]
    pub fn respoken<P: ProfilePayload>(&self, doc: &Doc<P>) -> Self {
        Self {
            document: self.document.clone(),
            nodes: self.nodes.iter().map(|node| node.respoken(doc)).collect(),
            vars: self.vars.iter().map(|var| var.respoken(doc)).collect(),
            facts: self
                .facts
                .iter()
                .filter_map(|fact| fact.clone().respoken(doc))
                .collect(),
        }
    }
}

impl HoldsNodes for HeldNodes {
    fn slot_label(&self, id: RecipeNodeId, slot: SlotId) -> Option<String> {
        self.facts.iter().find_map(|fact| match fact {
            NodeFact::Slot(node, held, label) if *node == id && *held == slot => {
                Some(label.to_string())
            }
            _ => None,
        })
    }

    fn constraint_at(&self, mate: crate::mate::MateRef) -> Option<usize> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Constraint(held, at) if held == mate => Some(at),
            _ => None,
        })
    }

    fn character(&self, id: crate::CharId) -> Option<(usize, char)> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Character(held, at, character) if held == id => Some((at, character)),
            _ => None,
        })
    }

    fn section_at(&self, loft: RecipeNodeId, id: SectionId) -> Option<(usize, usize)> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Section(of, held, at) if of == loft && held == id => Some(at),
            _ => None,
        })
    }

    fn strut_at(&self, loft: RecipeNodeId, id: StrutId) -> Option<usize> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Strut(of, held, at) if of == loft && held == id => Some(at),
            _ => None,
        })
    }

    fn document(&self) -> Option<DocumentId> {
        HeldNodes::document(self)
    }

    fn speak(&self, id: RecipeNodeId) -> SpokenNode {
        self.nodes
            .iter()
            .find(|node| node.id() == id)
            .cloned()
            .unwrap_or_else(|| SpokenNode::absent(id))
    }

    fn speak_var(&self, id: crate::var::VarId) -> Option<crate::doc::VarName> {
        self.vars
            .iter()
            .find(|var| var.id() == id)
            .and_then(|var| var.name().cloned())
    }

    fn step(&self, id: StepId) -> Option<StepAt> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Step(held, at) if held == id => Some(at),
            _ => None,
        })
    }

    fn sole_profile(&self, feature: RecipeNodeId) -> Option<RecipeNodeId> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::SoleProfile(held, profile) if held == feature => Some(profile),
            _ => None,
        })
    }

    fn carry(&self, id: RecipeNodeId) -> Option<Carry> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Carry(held, carry) if held == id => Some(carry),
            _ => None,
        })
    }

    fn pins(&self, instance: RecipeNodeId) -> Option<crate::ident::DocRef> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Pins(held, part) if held == instance => Some(part),
            _ => None,
        })
    }

    fn minted(&self, id: RecipeNodeId) -> bool {
        self.nodes.iter().any(|node| node.id() == id)
    }

    fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
        let held = self
            .document
            .as_ref()?
            .parts
            .iter()
            .find(|held| held.0 == *part)?;
        Some(&held.1)
    }

    fn site_of(&self, var: crate::var::VarId) -> Option<RecipeNodeId> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Site(held, node) if held == var => Some(node),
            _ => None,
        })
    }

    fn output_of(&self, var: crate::var::VarId) -> Option<OutputOf> {
        self.facts.iter().find_map(|fact| match *fact {
            NodeFact::Output(held, of) if held == var => Some(of),
            _ => None,
        })
    }
}

/// A document that keeps each node and step it is asked to speak
/// ([`held_by`]).
struct Recording<'d, P> {
    doc: &'d Doc<P>,
    said: core::cell::RefCell<HeldNodes>,
}

impl<P> Recording<'_, P> {
    fn held(self) -> HeldNodes {
        HeldNodes {
            document: Some(HeldFrom::of(self.doc.id())),
            ..self.said.into_inner()
        }
    }
}

impl<P: ProfilePayload> HoldsNodes for Recording<'_, P> {
    fn slot_label(&self, id: RecipeNodeId, slot: SlotId) -> Option<String> {
        let label = self.doc.slot_label(id, slot)?;
        (self.said.borrow_mut()).keep(NodeFact::Slot(id, slot, label.as_str().into()));
        Some(label)
    }
    fn document(&self) -> Option<DocumentId> {
        Some(self.doc.id())
    }
    fn constraint_at(&self, mate: crate::mate::MateRef) -> Option<usize> {
        let at = self.doc.constraint_at(mate)?;
        self.said.borrow_mut().keep(NodeFact::Constraint(mate, at));
        Some(at)
    }
    fn character(&self, id: crate::CharId) -> Option<(usize, char)> {
        let (at, character) = self.doc.character(id)?;
        (self.said.borrow_mut()).keep(NodeFact::Character(id, at, character));
        Some((at, character))
    }
    fn section_at(&self, loft: RecipeNodeId, id: SectionId) -> Option<(usize, usize)> {
        let at = self.doc.section_at(loft, id)?;
        self.said.borrow_mut().keep(NodeFact::Section(loft, id, at));
        Some(at)
    }
    fn strut_at(&self, loft: RecipeNodeId, id: StrutId) -> Option<usize> {
        let at = self.doc.strut_at(loft, id)?;
        self.said.borrow_mut().keep(NodeFact::Strut(loft, id, at));
        Some(at)
    }
    fn speak(&self, id: RecipeNodeId) -> SpokenNode {
        let node = self.doc.spoken(id);
        let mut said = self.said.borrow_mut();
        if said.nodes.iter().all(|held| held.id() != id) {
            said.nodes = said.nodes.iter().cloned().chain([node.clone()]).collect();
        }
        node
    }

    fn speak_var(&self, id: crate::var::VarId) -> Option<crate::doc::VarName> {
        let var = self.doc.spoken_var(id);
        let mut said = self.said.borrow_mut();
        if said.vars.iter().all(|held| held.id() != id) {
            said.vars = said.vars.iter().cloned().chain([var.clone()]).collect();
        }
        var.name().cloned()
    }

    fn spoken_space(&self, id: crate::var::VarId) -> SpokenSpace {
        let _ = (self.speak_var(id), self.output_port(id));
        self.doc.spoken_space(id)
    }

    fn output_port(&self, id: crate::var::VarId) -> Option<(RecipeNodeId, &'static str)> {
        let (node, port) = self.doc.output_port(id)?;
        let _ = self.speak(node);
        Some((node, port))
    }

    fn step(&self, id: StepId) -> Option<StepAt> {
        let at = self.doc.step(id)?;
        self.said.borrow_mut().keep(NodeFact::Step(id, at));
        // The step's profile is said where the feature does not fix
        // it, so it is kept as a node the words may name.
        let _ = self.speak(at.profile);
        Some(at)
    }

    fn sole_profile(&self, feature: RecipeNodeId) -> Option<RecipeNodeId> {
        let profile = self.doc.sole_profile(feature)?;
        self.said
            .borrow_mut()
            .keep(NodeFact::SoleProfile(feature, profile));
        Some(profile)
    }

    fn carry(&self, id: RecipeNodeId) -> Option<Carry> {
        let carry = self.doc.carry(id)?;
        self.said.borrow_mut().keep(NodeFact::Carry(id, carry));
        Some(carry)
    }

    fn pins(&self, instance: RecipeNodeId) -> Option<crate::ident::DocRef> {
        let part = self.doc.pins(instance)?;
        self.said.borrow_mut().keep(NodeFact::Pins(instance, part));
        let _ = self.speak(instance);
        Some(part)
    }

    fn minted(&self, id: RecipeNodeId) -> bool {
        self.doc.minted(id)
    }

    fn site_of(&self, var: crate::var::VarId) -> Option<RecipeNodeId> {
        let site = self.doc.site_of(var)?;
        self.said.borrow_mut().keep(NodeFact::Site(var, site));
        Some(site)
    }

    fn output_of(&self, var: crate::var::VarId) -> Option<OutputOf> {
        let of = self.doc.output_of(var)?;
        self.said.borrow_mut().keep(NodeFact::Output(var, of));
        let _ = self.speak(of.node);
        Some(of)
    }
}

/// **Every node `value`'s sentence names, as `doc` holds it now**
/// ([`HeldNodes`]). The snapshot is as of now, so the value that keeps
/// it is one no later label of `doc` reaches: a door's refusal, which
/// is never memoized, or a part's fault or carried row, whose pin
/// fixes the part.
#[must_use]
pub fn held_by<T: Say + ?Sized, P: ProfilePayload>(value: &T, doc: &Doc<P>) -> HeldNodes {
    let recording = Recording {
        doc,
        said: core::cell::RefCell::default(),
    };
    let speaker = Speaker {
        doc: Some(&recording),
        kept: None,
        subject: None,
        scope: None,
        enclosing: Site::Unread,
    };
    // The sentence is written only to be heard: the nodes it names are
    // what is kept.
    let _ = sentence::saying(|| value.say(&mut Sentence::new(), speaker));
    recording.held()
}

/// **[`held_by`], with the document of each part whose names `value`'s
/// sentence says**, read off `tables`: a value said from these goes on
/// saying a part's entity in the part's words, whatever became of the copy
/// it was read on.
#[must_use]
pub fn held_within<T: Say + ?Sized, P: ProfilePayload>(
    value: &T,
    doc: &Doc<P>,
    tables: &dyn NameTables,
) -> HeldNodes {
    /// Tables that keep each part they are asked for.
    struct Heard<'t> {
        tables: &'t dyn NameTables,
        parts: core::cell::RefCell<Vec<HeldPart>>,
    }
    impl NameTables for Heard<'_> {
        fn tables(&self, node: RecipeNodeId) -> Vec<&NameTable> {
            self.tables.tables(node)
        }

        fn part(&self, part: &crate::ident::DocRef) -> Option<&Arc<crate::ProfileDoc>> {
            let doc = self.tables.part(part)?;
            let mut heard = self.parts.borrow_mut();
            if heard.iter().all(|held| held.0 != *part) {
                heard.push(HeldPart(*part, Arc::clone(doc)));
            }
            Some(doc)
        }
    }
    let recording = Recording {
        doc,
        said: core::cell::RefCell::default(),
    };
    let heard = Heard {
        tables,
        parts: core::cell::RefCell::default(),
    };
    let speaker = Speaker {
        doc: Some(&recording),
        kept: None,
        subject: None,
        scope: Some(Scope {
            run: &heard,
            own: true,
        }),
        enclosing: Site::Unread,
    };
    let _ = sentence::saying(|| value.say(&mut Sentence::new(), speaker));
    HeldNodes {
        document: Some(Box::new(HeldFrom {
            document: doc.id(),
            parts: heard.parts.into_inner(),
        })),
        ..recording.held()
    }
}

impl<'a> SiteSpeaker<'a> {
    /// **The speaker of a sentence nested in one whose names are read
    /// here**: what a value that says where its own names are read hands
    /// one that does not ([`Speaker::here`]).
    #[must_use]
    pub fn nested(self) -> Speaker<'a> {
        Speaker {
            enclosing: self.site,
            ..self.by
        }
    }

    /// The name `name` in words ([`crate::LeafRole`]): `the end cap of
    /// Extrude e548, cut in at Subtract 1669`, written by
    /// [`Sentence::name`]. The one spelling of a name in a sentence,
    /// article-led; [`StableName`]'s own `Display` is this, said by tag.
    pub fn name<'n>(self, name: &'n StableName) -> SaidName<'n>
    where
        'a: 'n,
    {
        SaidName(name, self)
    }

    /// **Whether a name spelled at `minter` is this speaker's document's**:
    /// it minted the id, or the value was spoken with it
    /// ([`Speaker::or_held`]). With no document each node is said by its
    /// tag, which claims nobody's.
    pub(crate) fn minted(self, minter: RecipeNodeId) -> bool {
        self.by.doc.is_none_or(|doc| doc.minted(minter))
            || self.by.kept.is_some_and(|kept| kept.minted(minter))
    }

    /// **Who says the names under the mark of the instance `instance`**:
    /// the part that it pins, in its own ids, read off the evaluation
    /// ([`NameTables::part`]) or off what was kept.
    pub(crate) fn entered(self, instance: RecipeNodeId) -> Entered<'a> {
        let Speaker {
            scope, kept, doc, ..
        } = self.by;
        let pinned = (doc.and_then(|doc| doc.pins(instance)))
            .or_else(|| kept.and_then(|kept| HoldsNodes::pins(kept, instance)));
        let Some(pinned) = pinned else {
            return match doc.is_none() && kept.is_none() {
                true => Entered::ByTag,
                false => Entered::NotAtHand,
            };
        };
        // A part the run no longer holds is read off what was kept, and so
        // are the parts inside it.
        let in_run = scope.and_then(|scope| scope.run.part(&pinned));
        let from = Speaker {
            scope: scope.filter(|_| in_run.is_some()),
            ..self.by
        };
        let Some(part) = in_run
            .or_else(|| HoldsNodes::part(kept?, &pinned))
            .or_else(|| doc?.part(&pinned))
        else {
            return Entered::NotAtHand;
        };
        let site = part.product().and_then(|read| part.read_operation(read));
        let gather = site.filter(|&at| matches!(part.node(at), Some(crate::Node::Assemble { .. })));
        let by = from.in_part(part);
        let site = site.map_or(Site::Lost, Site::Node);
        Entered::Part(Self { by, site }, gather)
    }

    /// The detail this speaker says `name` at
    /// ([`Speaker::within`]): a part's name is in the table of the
    /// instance it came in through.
    pub(crate) fn detail_of(self, name: &StableName) -> Detail {
        let holder = name.node;
        self.by
            .scope
            .filter(|scope| scope.own)
            .and_then(|scope| {
                scope
                    .run
                    .tables(holder)
                    .into_iter()
                    .find_map(|table| table.detail(name))
                    .cloned()
            })
            .unwrap_or(Detail::Full)
    }
}

impl<'a> Speaker<'a> {
    /// Each node by its tag: `node <tag>`.
    pub const TAG: Speaker<'static> = Speaker {
        doc: None,
        kept: None,
        subject: None,
        scope: None,
        enclosing: Site::Unread,
    };

    /// Each node as `doc` holds it now ([`Doc::spoken`]).
    #[must_use]
    pub fn of<P: ProfilePayload>(doc: &'a Doc<P>) -> Self {
        Self {
            doc: Some(doc),
            kept: None,
            subject: None,
            scope: None,
            enclosing: Site::Unread,
        }
    }

    /// Each node as `nodes` keeps it ([`held_by`]); a node it did not
    /// keep, by its tag.
    #[must_use]
    pub fn held(nodes: &'a HeldNodes) -> Self {
        Self {
            doc: Some(nodes),
            kept: None,
            subject: None,
            scope: None,
            enclosing: Site::Unread,
        }
    }

    /// **This speaker, saying each name within its table**: a name
    /// `tables` holds, in the table of the node that minted it, is said
    /// at the detail that table gives it, so that no two of its names
    /// read alike, each said at its own (found greedily, not the fewest
    /// openings, and worked out once per table); any other name, in
    /// full.
    #[must_use]
    pub fn within(self, tables: &'a dyn NameTables) -> Self {
        Self {
            scope: Some(Scope {
                run: tables,
                own: true,
            }),
            ..self
        }
    }

    /// **The speaker for `part`**, a part of this speaker's document at
    /// any depth, saying `part`'s own ids: a copy that `part` holds is
    /// said in its part's words from what this speaker has at hand.
    pub(crate) fn in_part(self, part: &'a crate::ProfileDoc) -> Self {
        let run = self
            .scope
            .map(|scope| scope.run)
            .or_else(|| self.kept.map(|kept| -> &dyn NameTables { kept }));
        Self {
            scope: run.map(|run| Scope { run, own: false }),
            ..Speaker::of(part)
        }
    }

    /// **This speaker, saying a node its document does not hold as
    /// `kept` says it** — the nodes a value was spoken with when it was
    /// made, from an earlier version of the speaker's document
    /// ([`SpokenNode::respoken`]'s rule, and its soundness paragraph).
    /// A node neither holds is said by its tag.
    #[must_use]
    pub fn or_held(self, kept: &'a HeldNodes) -> Self {
        Self {
            kept: Some(kept),
            ..self
        }
    }

    /// **The slot `slot` of the node `node`, called what its row is**
    /// ([`Node::slot_label`]), where this speaker holds the node; by its
    /// address alone ([`SlotId::label`]), as a profile's, where it does
    /// not.
    pub(crate) fn slot(self, node: RecipeNodeId, slot: SlotId) -> String {
        (self.doc.and_then(|doc| doc.slot_label(node, slot)))
            .or_else(|| self.kept?.slot_label(node, slot))
            .unwrap_or_else(|| slot.label(profile::ReadAs::Loops))
    }

    /// [`Self::slot`] of the node the enclosing sentence is about
    /// ([`Self::about`]).
    pub(crate) fn slot_here(self, slot: SlotId) -> String {
        match self.subject {
            Some(node) => self.slot(node, slot),
            None => slot.label(profile::ReadAs::Loops),
        }
    }

    /// What the node `id` makes of an entity it carries in, in this
    /// speaker's document; `None` by tag or where it holds no such node.
    pub(crate) fn carry(self, id: RecipeNodeId) -> Option<Carry> {
        self.doc?.carry(id)
    }

    /// The name a measure reading `var` as it is gives it first
    /// ([`crate::checks::quieting::tool_name`]); `None` for the tag, or a
    /// variable that needs none.
    pub(crate) fn tool_name(self, var: crate::var::VarId) -> Option<crate::doc::VarName> {
        self.doc?.tool_name(var)
    }

    /// **The read `var`, said**: its name where the document
    /// holds one, else the operation defining it (`Split 1ab2's above`
    /// for one of several outputs), else its id.
    pub fn read(self, var: crate::var::VarId) -> Sentence {
        Sentence::written(|out| {
            let Some(doc) = self.doc else {
                out.by_tag(ByTag::Read(var));
                return Ok(());
            };
            if let Some(name) = doc.speak_var(var) {
                return out.var(self.var(&SpokenVar::new(var, Some(name))));
            }
            match doc.output_of(var) {
                Some(OutputOf { node, port: None }) => out.node(self.node(node)),
                Some(OutputOf {
                    node,
                    port: Some(port),
                }) => {
                    out.node(self.node(node))?;
                    write!(out, "'s {port}")
                }
                None => out.var(self.var(&SpokenVar::new(var, None))),
            }
        })
    }

    /// Whether a reader can tell the body the variable `read` holds by how
    /// [`Self::read`] says it: by its name, its operation's label, or which
    /// of one operation's outputs it is.
    pub(crate) fn tells(self, read: crate::var::VarId) -> bool {
        self.doc.is_some_and(|doc| {
            doc.speak_var(read).is_some()
                || doc.output_of(read).is_some_and(|OutputOf { node, port }| {
                    port.is_some() || doc.speak(node).label().is_some()
                })
        })
    }

    /// **The body the variable `read` holds a copy of**, where a placement
    /// defines it.
    pub(crate) fn copied(self, read: crate::var::VarId) -> Option<crate::var::VarId> {
        let doc = self.doc?;
        doc.placed_body(doc.output_of(read)?.node)
    }

    /// **The body the variable `read` holds, said** as [`Self::read`] says
    /// it, or one member of the family it holds, by its index values:
    /// `Split 1's above`, `member 0 of Subtract 2`. The one name a finding
    /// about a body and the assertion that answers it give that body.
    #[must_use]
    pub fn body(self, read: crate::var::VarId, member: &[u32]) -> Sentence {
        let whole = match self.doc {
            Some(_) => self.read(read),
            None => Sentence::written(|out| {
                out.by_tag(ByTag::Body(read));
                Ok(())
            }),
        };
        if member.is_empty() {
            return whole;
        }
        crate::sentence!(
            format_args!("member {} of ", crate::names::words::member_said(member)),
            whole
        )
    }

    /// **The variable `var` as this speaker's document holds it**: under
    /// its name where it has one, by its id where it has none or the
    /// speaker has no document.
    #[must_use]
    pub fn held_var(self, var: crate::var::VarId) -> SpokenVar {
        SpokenVar::new(var, self.doc.and_then(|doc| doc.speak_var(var)))
    }

    /// **Whether `var` has nothing to be called by** in this speaker's
    /// document: it holds no name for it. `false` for a speaker with no
    /// document, which says every variable by its id.
    pub(crate) fn nameless(self, var: crate::var::VarId) -> bool {
        self.doc.is_some() && self.held_var(var).name().is_none()
    }

    /// **The variable `var`, mentioned as this speaker's document holds
    /// it** ([`Self::held_var`]): its name, else its id (`#<ordinal>:<hex>`,
    /// the text its `Display` writes), which a reader that keeps ids out of
    /// plain view says in words of its own.
    pub fn said_var(self, var: crate::var::VarId) -> SaidVar {
        self.var(&self.held_var(var))
    }

    /// **The variable `var` called by `noun`**: `<noun> <name>` where this
    /// speaker's document names it, else `<noun> <id>` as one
    /// [`ByTag::Var`] run, which a reader says in words of its own (`an
    /// unnamed <noun>`).
    #[must_use]
    pub fn var_as(self, noun: &'static str, var: crate::var::VarId) -> Sentence {
        Sentence::written(|out| {
            let held = self.held_var(var);
            if held.name().is_some() {
                write!(out, "{noun} ")?;
                out.var(self.var(&held))
            } else {
                out.by_tag(ByTag::Var(noun, var));
                Ok(())
            }
        })
    }

    /// **An operand, said**: [`crate::Operand`]'s words, each node it
    /// reads as [`Self::node_as`] says it and each variable as
    /// [`Self::held`] does.
    #[must_use]
    pub fn operand(self, operand: &crate::Operand) -> Sentence {
        use crate::Operand;
        Sentence::written(|out| match operand {
            Operand::Node(node) => out.node(self.node_as(*node, "node")),
            Operand::Output { node, port } => {
                write!(out, "port {port} of ")?;
                out.node(self.node_as(*node, "node"))
            }
            Operand::Var(var) => out.var(self.said_var(*var)),
            Operand::Name(name) => write!(out, "{name}"),
            Operand::Select { body, names } => {
                let member = if body.at.is_empty() {
                    ""
                } else {
                    "a member of "
                };
                write!(out, "the selection of {} names in {member}", names.len())?;
                out.append(self.operand(&body.read));
                Ok(())
            }
            Operand::Text(text) => write!(
                out,
                "the text {}",
                geom_core::prose::Quoted(text.chars.as_str())
            ),
            Operand::Font(_) => out.write_str("a font written here"),
            Operand::Pose2(def) => match &**def {
                crate::Pose2Def::Along { piece } => {
                    write!(out, "the line along a {} of the profile", piece.role)
                }
                crate::Pose2Def::Moved { axis, .. } => {
                    write!(out, "the profile's {} moved", axis.label())
                }
            },
            Operand::Pick { placement, of } => {
                match of.as_slice() {
                    [piece] => {
                        out.write_str("the pick of ")?;
                        out.var(self.said_var(*piece))?;
                    }
                    _ => write!(out, "the pick of a {}-step path", of.len())?,
                }
                out.write_str(" in ")?;
                out.append(self.operand(placement));
                Ok(())
            }
            Operand::Source(body) => {
                let member = if body.at.is_empty() {
                    ""
                } else {
                    "a member of "
                };
                write!(out, "a source of {member}")?;
                out.append(self.operand(&body.read));
                Ok(())
            }
            Operand::Pose(_) => write!(out, "{operand}"),
        })
    }

    /// The document whose ids this speaker says, `None` by tag.
    #[must_use]
    pub fn document(self) -> Option<DocumentId> {
        self.doc
            .and_then(|doc| doc.document())
            .or_else(|| self.kept.and_then(HeldNodes::document))
    }

    /// `node`, as it was spoken, mentioned in this speaker's document.
    pub fn mention(self, node: &SpokenNode) -> SaidNode {
        SaidNode::of("node", Some(node.clone()), self.document())
    }

    /// `var`, as it was spoken, mentioned in this speaker's document.
    pub fn var(self, var: &SpokenVar) -> SaidVar {
        SaidVar(Mention {
            of: Mentioned::Var(var.clone()),
            document: self.document(),
        })
    }

    /// The node `id` as this speaker's document holds it, `noun` said
    /// for its kind (`Subtract 1669` for a Boolean): `this node` when it
    /// is the node the enclosing sentence is about ([`Speaker::about`]),
    /// `node <tag>` where the document does not hold it.
    pub(crate) fn node_as_kind(self, id: RecipeNodeId, noun: &'static str) -> SaidNode {
        let said = (self.subject != Some(id)).then(|| {
            let held = self.spoken(id);
            SpokenNode {
                kind: held.kind.map(|_| noun),
                ..held
            }
        });
        SaidNode::of("node", said, self.document())
    }

    /// `Self::reference` for name `reference` of the selection `var`
    /// the subject reads at `slot`.
    pub(crate) fn selection_reference(
        self,
        slot: crate::OperandSlot,
        var: crate::var::VarId,
        reference: usize,
        name: &StableName,
    ) -> Option<String> {
        let (owner, at) = self
            .doc?
            .selection_slot(self.subject?, slot, var, reference, name)?;
        Some(format!("this {owner}'s {at}"))
    }

    /// The one profile `feature` reads in this speaker's document.
    pub(crate) fn sole_profile(self, feature: RecipeNodeId) -> Option<RecipeNodeId> {
        self.doc?.sole_profile(feature)
    }

    /// **The speaker inside a sentence that has already named `id`**
    /// (`"seat" (3fa9c1d2a0b1) failed: …`): where the inner
    /// sentence names that node by what it is ([`Speaker::node_as`]),
    /// it says `this <noun>` rather than name it a second time. The
    /// names in it are read at that node ([`Self::here`]).
    #[must_use]
    pub fn about(self, id: RecipeNodeId) -> Self {
        Self {
            subject: Some(id),
            enclosing: Site::Node(id),
            ..self
        }
    }

    /// The node `id`, said: `this node` when it is the node the
    /// enclosing sentence is about ([`Speaker::about`]).
    pub fn node(self, id: RecipeNodeId) -> SaidNode {
        SaidNode::of(
            "node",
            (self.subject != Some(id)).then(|| self.spoken(id)),
            self.document(),
        )
    }

    /// The node `id` as this speaker's document holds it, its subject
    /// or not.
    pub(crate) fn spoken(self, id: RecipeNodeId) -> SpokenNode {
        let said = match self.doc {
            None => SpokenNode::absent(id),
            Some(doc) => doc.speak(id),
        };
        match self.kept {
            Some(kept) if said.kind().is_none() => kept.speak(id),
            Some(_) | None => said,
        }
    }

    /// **A formula, its readers said**: `expr` unparsed
    /// with each reader mentioned by the name this speaker's document
    /// holds for it, and `#<ordinal>:<hex>` where it holds none (or the
    /// speaker has no document). A refusal kept by an evaluation memo
    /// holds the formula as an [`crate::Expr`], so a rename — which
    /// recomputes nothing — still reads in the sentence.
    pub fn formula<L: crate::expr::LeafSet>(self, expr: &crate::expr::ExprTree<L>) -> Sentence {
        let mut reads = Vec::new();
        expr.var_reads(&mut reads);
        let names: Vec<(crate::var::VarId, crate::doc::VarName)> = match self.doc {
            None => Vec::new(),
            Some(doc) => reads
                .into_iter()
                .filter_map(|read| doc.speak_var(read.var).map(|name| (read.var, name)))
                .collect(),
        };
        Sentence::written(|out| {
            let mut readers = Readers { out, by: self };
            crate::expr::unparse_into(
                expr,
                &|id| {
                    names
                        .iter()
                        .find(|(held, _)| *held == id)
                        .map(|(_, name)| name)
                },
                &mut readers,
            );
            Ok(())
        })
    }

    /// **An operation's output, said** (D10: an output is
    /// spoken by its operation): its name where it has one, else `the
    /// <port> of <node>`; by its id where the speaker's document does
    /// not hold it.
    pub fn output(self, var: crate::var::VarId) -> Sentence {
        Sentence::written(|out| {
            let Some(doc) = self.doc else {
                return out.var(self.var(&SpokenVar::new(var, None)));
            };
            if let Some(name) = doc.speak_var(var) {
                out.write_str("`")?;
                out.var(self.var(&SpokenVar::new(var, Some(name))))?;
                return out.write_str("`");
            }
            match doc.output_port(var) {
                Some((node, port)) => {
                    write!(out, "the {port} of ")?;
                    out.node(self.node(node))
                }
                None => out.var(self.var(&SpokenVar::new(var, None))),
            }
        })
    }

    /// **A space, said** (D10 `[placement.spaces]`) as the speaker's
    /// document says it ([`SpokenSpace`]).
    pub fn space(self, var: crate::var::VarId) -> Sentence {
        match self.doc {
            Some(doc) => Said(&doc.spoken_space(var), self).sentence(),
            None if var == crate::var::VarId::WORLD => "the world".into(),
            None => Sentence::written(|out| {
                out.by_tag(ByTag::Space(var));
                Ok(())
            }),
        }
    }

    /// **A slot's variable, said as written**: what an anonymous one
    /// holds, its readers said ([`Self::formula`]); a
    /// named one by its name; `#<ordinal>:<hex>` where the speaker's
    /// document does not hold it.
    pub fn slot_var(self, var: crate::var::VarId, dim: crate::expr::Dimension) -> Sentence {
        let written = self
            .doc
            .and_then(|doc| doc.written(var, dim))
            .unwrap_or_else(|| crate::Formula::var(var, dim));
        self.formula(&written)
    }

    /// **This speaker, saying the names read at the node `site`**.
    #[must_use]
    pub fn at(self, site: RecipeNodeId) -> SiteSpeaker<'a> {
        SiteSpeaker {
            by: self,
            site: Site::Node(site),
        }
    }

    /// [`Self::at`] the operation the variable `read` depends on.
    #[must_use]
    pub fn through(self, read: crate::var::VarId) -> SiteSpeaker<'a> {
        let site = self
            .doc
            .and_then(|doc| doc.site_of(read))
            .or_else(|| self.kept.and_then(|kept| kept.site_of(read)));
        SiteSpeaker {
            by: self,
            site: site.map_or(Site::Lost, Site::Node),
        }
    }

    /// **This speaker, saying the names read where the enclosing sentence
    /// says** ([`Self::about`], [`SiteSpeaker::nested`]): what a refusal
    /// that does not carry its node says its names by. [`Self::unread`]
    /// where none says.
    #[must_use]
    pub fn here(self) -> SiteSpeaker<'a> {
        SiteSpeaker {
            by: self,
            site: self.enclosing,
        }
    }

    /// **This speaker, saying names that were read nowhere**, or nowhere
    /// the sentence knows.
    #[must_use]
    pub fn unread(self) -> SiteSpeaker<'a> {
        SiteSpeaker {
            by: self,
            site: Site::Unread,
        }
    }

    /// This speaker, saying a name as an edit door judges it
    /// ([`Site::Minted`]).
    pub(crate) fn minted(self) -> SiteSpeaker<'a> {
        SiteSpeaker {
            by: self,
            site: Site::Minted,
        }
    }

    /// Where the profile step `id` sits in this speaker's document,
    /// `None` by tag or where the document draws no such step.
    pub(crate) fn step(self, id: StepId) -> Option<StepAt> {
        self.doc?.step(id)
    }

    /// The characters that `ids` identify, with their places in the text,
    /// `None` by tag or where a text of this speaker's document lacks one.
    pub(crate) fn characters(self, ids: &[crate::CharId]) -> Option<crate::Letters> {
        let held = (ids.iter())
            .map(|&id| self.doc?.character(id))
            .collect::<Option<Vec<_>>>()?;
        let first = held.iter().map(|&(at, _)| at).min()?;
        let last = held.iter().map(|&(at, _)| at).max()?;
        Some(crate::Letters {
            at: first..last + 1,
            chars: held.iter().map(|&(_, character)| character).collect(),
        })
    }

    /// **A loft section's numeral**: its 1-based position in `loft`
    /// where the document holds it there, its tag where it does not.
    pub(crate) fn section_numeral(self, loft: RecipeNodeId, id: SectionId) -> String {
        match self.doc.and_then(|doc| doc.section_at(loft, id)) {
            Some((at, _)) => at.to_string(),
            None => id.to_string(),
        }
    }

    /// **A loft's strut's numeral**, as [`Self::section_numeral`] is a
    /// section's.
    pub(crate) fn strut_numeral(self, loft: RecipeNodeId, id: StrutId) -> String {
        match self.doc.and_then(|doc| doc.strut_at(loft, id)) {
            Some(at) => at.to_string(),
            None => id.to_string(),
        }
    }

    /// **Whether a wall or seam over `ids` spans the whole of `loft`**,
    /// and so is said without its sections. Where the speaker places
    /// them: `ids` are every section of the loft, in order. By tag (no
    /// document, or one that places none of them): more than two,
    /// since a slab's wall spans two sections and every other wall a
    /// loft mints spans all of them — so only a slab's two are said.
    pub(crate) fn spans_loft(self, loft: RecipeNodeId, ids: &[SectionId]) -> bool {
        let placed: Vec<_> = ids
            .iter()
            .map(|&id| self.doc.and_then(|doc| doc.section_at(loft, id)))
            .collect();
        if placed.iter().all(Option::is_none) {
            return ids.len() > 2;
        }
        placed
            .iter()
            .enumerate()
            .all(|(k, &at)| at == Some((k + 1, ids.len())))
    }

    /// The node `id` where the sentence knows what it is: `<noun>
    /// <tag>` by its tag, or for a node the document does not hold;
    /// as the document holds it otherwise; `this <noun>` when it is
    /// the node the enclosing sentence is about ([`Speaker::about`]).
    pub fn node_as(self, id: RecipeNodeId, noun: &'static str) -> SaidNode {
        let said = (self.subject != Some(id)).then(|| self.spoken(id));
        SaidNode::of(noun, said, self.document())
    }

    /// **A constraint, said**: `constraint <n> of
    /// <placement>`, `n` its 1-based position in the placement's bundle
    /// as the document holds it (the viewer's tree says it so), the
    /// placement as [`Speaker::node`] says it. With no document to read
    /// the bundle off, `n` is the constraint's ordinal (`#<ordinal>`),
    /// never its arena key.
    pub fn mate(self, mate: crate::mate::MateRef) -> Sentence {
        Sentence::written(|out| {
            write!(out, "constraint {} of ", self.constraint_numeral(mate))?;
            out.node(self.node(mate.placement))
        })
    }

    /// **A constraint's numeral alone**, as [`Speaker::mate`] says it:
    /// its 1-based position in its placement's bundle where the document
    /// is at hand, its ordinal (`#<ordinal>`) where it is not.
    #[must_use]
    pub fn constraint_numeral(self, mate: crate::mate::MateRef) -> String {
        match self.doc.and_then(|doc| doc.constraint_at(mate)) {
            Some(at) => at.to_string(),
            None => mate.id.to_string(),
        }
    }
}

/// A value whose sentence a [`Speaker`] says.
pub trait Say {
    /// The sentence, written into `out`, each node said by `by`.
    ///
    /// # Errors
    ///
    /// None from a sentence: the type is the one `write!` returns.
    fn say(&self, out: &mut Sentence, by: Speaker<'_>) -> fmt::Result;
}

impl<T: Say + ?Sized> Say for &T {
    fn say(&self, out: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        (**self).say(out, by)
    }
}

impl<T: Say + ?Sized> Say for Box<T> {
    fn say(&self, out: &mut Sentence, by: Speaker<'_>) -> fmt::Result {
        (**self).say(out, by)
    }
}

/// A value said by a speaker ([`Said::sentence`]).
pub struct Said<'a, T: ?Sized>(pub &'a T, pub Speaker<'a>);

impl<T: Say + ?Sized> Said<'_, T> {
    /// Its sentence.
    #[must_use]
    pub fn sentence(&self) -> Sentence {
        let mut out = Sentence::new();
        let _ = sentence::saying(|| self.0.say(&mut out, self.1));
        out
    }
}

/// **A node alone as text**: a sentence of its one mention, by tag,
/// spelled ([`sentence::spell`]) — for a surface that draws a node outside any
/// sentence (a button, a heading, a test's expected text). Refused
/// inside a sentence being said, like every spelling.
#[must_use]
pub fn node_text(node: &SpokenNode) -> String {
    crate::sentence!(Speaker::TAG.mention(node)).to_string()
}

/// **A variable alone as text**, as [`node_text`] spells a node.
#[must_use]
pub fn var_text(var: &SpokenVar) -> String {
    crate::sentence!(Speaker::TAG.var(var)).to_string()
}

/// **The one `Display` of a [`Say`] value**: its sentence, each node
/// said by `by`, as text — refused inside a sentence being said, like
/// every spelling of a sentence (`Sentence`'s `Display`). A [`Say`]
/// type's `Display` is this one line; a staged refusal's goes through
/// [`crate::sentence::Labelled`] and `NodeError`'s through its failed
/// line, and each ends in `Sentence`'s `Display`, so `{value}` in a
/// `say` body is caught on that road rather than at each type.
///
/// # Errors
///
/// The formatter's.
pub fn display_said<T: Say + ?Sized>(
    value: &T,
    by: Speaker<'_>,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let said = Said(value, by).sentence();
    write!(f, "{said}")
}

/// `value`'s sentence as `doc` speaks its nodes now.
#[must_use]
pub fn spoken_by<T: Say + ?Sized, P: ProfilePayload>(value: &T, doc: &Doc<P>) -> Sentence {
    Said(value, Speaker::of(doc)).sentence()
}

/// `value`'s sentence as `doc` speaks its nodes now, each name it
/// forwards said within the table `tables` holds it in
/// ([`Speaker::within`]): what a frame holding the evaluation says.
#[must_use]
pub fn spoken_within<T: Say + ?Sized, P: ProfilePayload>(
    value: &T,
    doc: &Doc<P>,
    tables: &dyn NameTables,
) -> Sentence {
    Said(value, Speaker::of(doc).within(tables)).sentence()
}

/// **A report renders only from the document it was taken of.** A
/// node id is not document-scoped: another document can hold the same
/// id as a different node, so speaking a report's ids from it would
/// name nodes the report never measured.
///
/// # Panics
///
/// When `doc` is not the document `taken_of` names.
pub(crate) fn assert_taken_of<P>(what: &str, taken_of: crate::DocumentId, doc: &Doc<P>) {
    assert!(
        doc.id() == taken_of,
        "{what} was taken of document {:032x} and is rendered from document {:032x}; its \
         node ids would name another document's nodes",
        taken_of.0,
        doc.id().0
    );
}

/// **The kind noun of a recipe node** — the word a sentence, a feature
/// tree row, a delete confirmation and a kind census all say: a word a
/// person reads, never the variant's Rust spelling.
pub fn node_kind_noun<P, S: crate::Slot>(node: &Node<P, S>) -> &'static str {
    match node {
        Node::Profile(_) => "Profile",
        Node::Path(_) => "Path",
        Node::Extrude { .. } => "Extrude",
        Node::Revolve { .. } => "Revolve",
        Node::Subtract { .. } => "Subtract",
        Node::Place { .. } => "Place",
        Node::Datum { .. } => "Datum",
        Node::World => "World",
        Node::Space => "Space",
        Node::Union { .. } => "Union",
        Node::Intersect { .. } => "Intersect",
        Node::Assemble { .. } => "Assemble",
        Node::Split { .. } => "Split",
        Node::Mirror { .. } => "Mirror",
        Node::Fillet { .. } => "Fillet",
        Node::Chamfer { .. } => "Chamfer",
        Node::Shell { .. } => "Shell",
        Node::Draft { .. } => "Draft",
        Node::Tube { .. } => "Tube",
        Node::HollowTube { .. } => "Hollow tube",
        Node::Loft { .. } => "Loft",
        Node::Sweep { .. } => "Sweep",
        Node::InstantiatePart { .. } => "Instance",
        Node::Measure { .. } => "Measure",
        Node::Assertion(_) => "Assertion",
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;

    use super::{FullId, HeldNodes, Mention, Run, Speaker, SpokenNode, node_kind_noun};
    use crate::doc::Doc;
    use crate::edit::DocEdit;
    use crate::label::Label;
    use crate::node::{RecipeNodeId, StepId};
    use crate::program::ProfileProgram;
    use crate::test_support;

    /// The tag is the id's high twelve hex digits, its prefix; the full
    /// id is all sixteen. Written as numbers whose digits a reader can
    /// check by eye: the low four digits never reach the tag, and an id
    /// below 2^16 tags as zeros.
    #[test]
    fn the_tag_is_the_digests_twelve_high_hex_digits_and_the_full_id_all_of_it() {
        let wide = RecipeNodeId::new(41, 0x3fa9_c1d2_a0b1_0042);
        assert_eq!(
            wide.to_string(),
            "3fa9c1d2a0b1",
            "the tag is the digest's prefix"
        );
        assert_eq!(
            RecipeNodeId::new(42, 0x3fa9_c1d2_a0b1_0042).to_string(),
            "3fa9c1d2a0b1",
            "the ordinal is not in the tag"
        );
        assert_eq!(wide.full().to_string(), "41:3fa9c1d2a0b10042");
        assert_eq!(
            StepId::new(0, 0x0000_0000_00ab_ffff).to_string(),
            "0000000000ab"
        );
        assert_eq!(RecipeNodeId::new(0, 0xffff).to_string(), "000000000000");
        assert_eq!(StepId::new(3, 7).full(), FullId(crate::MintId::new(3, 7)));
        assert_eq!(
            FullId(crate::MintId::new(3, 7)).to_string(),
            "3:0000000000000007"
        );
    }

    /// A node the document holds is spoken by its kind noun and tag;
    /// an id it does not hold, as `node` and the tag.
    #[test]
    fn a_held_node_is_its_kind_and_tag_and_an_absent_one_is_a_node() {
        let tol = Tol::witness();
        let empty: Doc<ProfileProgram> = Doc::empty_derived("spoken", tol);
        let node = crate::node::Node::Tube {
            major_radius: test_support::len(1.0),
            window: crate::node::TubeWindow::Full,
            minor_radius: test_support::len(0.25),
        };
        let kind = node_kind_noun(&node);
        let doc = empty
            .apply(
                &DocEdit::InsertNode {
                    node: Box::new(node),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("the tube inserts")
            .doc;
        let id = *doc.ids().last().expect("the inserted tube");
        assert_eq!(kind, "Tube");
        let spoken = doc.spoken(id);
        assert_eq!((spoken.id(), spoken.kind()), (id, Some("Tube")));
        assert_eq!(
            crate::test_support::node_text(&spoken),
            format!("Tube {}", test_utils::refusal::tag(id.0.digest()))
        );
        let gone = empty.spoken(id);
        assert_eq!(gone.kind(), None);
        assert_eq!(
            crate::test_support::node_text(&gone),
            format!("node {}", test_utils::refusal::tag(id.0.digest()))
        );
    }

    /// A speaker that keeps nodes says a node its document holds as the
    /// document does, and one it does not hold as kept; one neither
    /// holds, by its tag.
    #[test]
    fn a_kept_node_is_said_only_where_the_document_does_not_hold_it() {
        let tol = Tol::witness();
        let empty: Doc<ProfileProgram> = Doc::empty_derived("spoken-kept", tol);
        let doc = empty
            .apply(
                &DocEdit::InsertNode {
                    node: Box::new(crate::node::Node::Tube {
                        major_radius: test_support::len(1.0),
                        window: crate::node::TubeWindow::Full,
                        minor_radius: test_support::len(0.25),
                    }),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("the tube inserts")
            .doc;
        let id = *doc.ids().last().expect("the inserted tube");
        let stranger = RecipeNodeId::new(0, test_utils::refusal::tagged(7));
        let forged = SpokenNode::forged(
            id,
            Some("Tube"),
            Some(Label::new("floor").expect("a label")),
        );
        let kept = HeldNodes::of_nodes(doc.id(), [forged.clone()]);
        let t = test_utils::refusal::tag(id.0.digest());
        let said = |by: Speaker<'_>, id| crate::test_support::text(by.node(id));
        assert_eq!(
            said(Speaker::of(&doc).or_held(&kept), id),
            format!("Tube {t}"),
            "the document holds it, so the document says it"
        );
        assert_eq!(
            said(Speaker::of(&empty).or_held(&kept), id),
            format!("\"floor\" ({t})"),
            "the document does not hold it, so it is said as kept"
        );
        assert_eq!(
            said(Speaker::TAG.or_held(&kept), id),
            crate::test_support::node_text(&forged),
            "with no document, as kept"
        );
        assert_eq!(
            said(Speaker::of(&empty).or_held(&kept), stranger),
            format!("node {}", test_utils::refusal::tag(stranger.0.digest())),
            "neither holds it: its tag"
        );
    }

    /// **A line of a report holds no break**: [`super::Lines::new`]
    /// refuses one, so a report's lines are the lines its text reads.
    #[test]
    #[should_panic(expected = "a line of a report holds a line break")]
    fn a_report_line_that_holds_a_break_is_refused() {
        let _ = super::Lines::new(vec![crate::Sentence::from("one\ntwo")]);
    }

    /// **A report's lines keep their mentions**: a sentence split at its
    /// breaks is a line per break, each mention on the line it was
    /// written on, still stamped with its document; the lines' text is
    /// the sentence's, and written back into a sentence they are it
    /// again.
    #[test]
    fn a_sentences_lines_keep_each_mention_on_its_line_and_its_text() {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("spoken-lines", tol);
        let doc = doc
            .apply(
                &DocEdit::InsertNode {
                    node: Box::new(crate::node::Node::Tube {
                        major_radius: test_support::len(1.0),
                        window: crate::node::TubeWindow::Full,
                        minor_radius: test_support::len(0.25),
                    }),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("the tube inserts")
            .doc;
        let id = *doc.ids().last().expect("the inserted tube");
        let by = Speaker::of(&doc);
        let said = crate::sentence!(
            "head\n\n  ",
            by.node(id),
            " fails\nlast ",
            by.node(id),
            "\n"
        );
        let lines = said.lines();
        let text: Vec<String> = lines.iter().map(ToString::to_string).collect();
        let t = test_utils::refusal::tag(id.0.digest());
        assert_eq!(
            text,
            [
                "head".to_owned(),
                String::new(),
                format!("  Tube {t} fails"),
                format!("last Tube {t}")
            ],
            "one line per break, the empty one kept and none after the last break"
        );
        let on: Vec<usize> = lines.iter().map(|line| line.mentions().count()).collect();
        assert_eq!(
            on,
            [0, 0, 1, 1],
            "each mention on the line it was written on"
        );
        assert!(
            lines
                .iter()
                .flat_map(|line| line.mentions())
                .all(|m| m.document() == Some(doc.id())),
            "still in the speaker's document"
        );
        assert_eq!(
            lines.to_string(),
            said.to_string(),
            "the lines' text is the sentence's"
        );
        assert_eq!(
            crate::sentence!(&lines),
            said,
            "and written back, the sentence itself"
        );
    }

    /// **A sentence keeps each node as a mention, stamped with the
    /// document of the speaker that said it**, and spells it once: a
    /// labelled node by its label (escaped) and tag with no kind beside
    /// it, an unlabelled one by its kind and tag, an id the document
    /// does not hold as `node` and the tag. Said by tag, the mention
    /// carries no document; said from a hold, the hold's.
    #[test]
    fn a_mention_carries_its_node_and_the_speakers_document_and_spells_once() {
        let tol = Tol::witness();
        let empty: Doc<ProfileProgram> = Doc::empty_derived("spoken-mention", tol);
        let tube = |doc: &Doc<ProfileProgram>| {
            doc.apply(
                &DocEdit::InsertNode {
                    node: Box::new(crate::node::Node::Tube {
                        major_radius: test_support::len(1.0),
                        window: crate::node::TubeWindow::Full,
                        minor_radius: test_support::len(0.25),
                    }),
                    fresh: Vec::new(),
                },
                tol,
            )
            .expect("the tube inserts")
            .doc
        };
        let plain = tube(&empty);
        let id = *plain.ids().last().expect("the inserted tube");
        let labelled = plain
            .apply(
                &DocEdit::SetLabel {
                    node: id,
                    label: Some(Label::new(r#"floor "A" \ 2"#).expect("a label")),
                },
                tol,
            )
            .expect("the label applies")
            .doc;
        let t = test_utils::refusal::tag(id.0.digest());
        let said = |by: Speaker<'_>| crate::sentence!("see ", by.node(id), " now");
        let by_doc = said(Speaker::of(&labelled));
        let [Run::Words(lead), Run::Mention(mention), Run::Words(tail)] = by_doc.runs() else {
            panic!("words, one mention, words: {by_doc:?}");
        };
        assert_eq!((lead.as_str(), tail.as_str()), ("see ", " now"));
        assert_eq!(
            mention.node().map(SpokenNode::id),
            Some(id),
            "the mention is the node"
        );
        assert_eq!(
            mention.document(),
            Some(labelled.id()),
            "stamped with the speaker's document"
        );
        assert_eq!(
            by_doc.to_string(),
            format!(r#"see "floor \"A\" \\ 2" ({t}) now"#),
            "a label and its tag, escaped, and no kind beside them"
        );
        assert_eq!(
            said(Speaker::of(&plain)).to_string(),
            format!("see Tube {t} now")
        );
        assert_eq!(
            said(Speaker::of(&empty)).to_string(),
            format!("see node {t} now")
        );
        let by_tag = said(Speaker::TAG);
        assert_eq!(
            (by_tag.to_string(), by_tag.mentions().count()),
            (format!("see node {t} now"), 0),
            "said by tag, the node is words: no document holds it, so no mention"
        );
        let held = HeldNodes::of_nodes(labelled.id(), [labelled.spoken(id)]);
        let by_held = said(Speaker::held(&held));
        assert_eq!(
            (
                by_held.to_string(),
                by_held.mentions().next().and_then(Mention::document)
            ),
            (by_doc.to_string(), Some(labelled.id())),
            "said from a hold, as held and in the hold's document"
        );
    }
}
