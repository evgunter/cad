//! **Why an operation did not happen**: the session's refusal
//! vocabulary, its ranking ladder, and the sentences the chrome shows
//! beside a refusal.
//!
//! A VOCABULARY. [`Refusal`] is a value, [`Refusal::rank`] orders two
//! of them and the wording composers are pure functions over their
//! arguments; nothing here names the session. [`NodeKindWanted`] and
//! [`admits`] live here because the kind a seat wants is a
//! [`Refusal::WrongNodeKind`] payload and `admits` is its predicate,
//! and [`Step`] for the same reason — it is the
//! [`Refusal::NothingToDo`] payload and [`Refusal::nothing_to_step`]
//! is its predicate, over the history vocabulary the moves live in.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, DimensionError, Doc, DocumentId, EditError, EvalError, FaceLoopKind,
    LoopAtEdgeError, Node, Operand, ParseError, ProfileProgram, RecipeNodeId, Said, Sentence,
    SlotId, SlotKind, Speaker, SpokenNode, SpokenVar, VarId, VarKind, VarName, say,
};
use std::path::{Path, PathBuf};

use pncad::workspace::WorkspaceError;

// The recourse this module's `NoSuchVariable` arm ends on, read from its
// one home beside the error whose door raises the other half of the
// pair. A direct edge on the owning crate rather than a new re-export
// added to `pncad`'s root — the rule `pncad`'s own crate docs state
// for a name the facade does not carry, and the same one this crate's
// `bvh` and `Rgba8` edges cite.
use editor_core::edit::UNKNOWN_VAR_RECOURSE;

use crate::combine;
use crate::display::{AdmissionFault, DisplayFault};
use crate::docio::DocIoError;
use crate::history::History;
use crate::props::{self, Notation, SlotValue};
use crate::session::SessionOp;
use crate::spaces::Stands;

/// The node kind a creation op's seat requires — the payload of
/// [`Refusal::WrongNodeKind`], so the refusal names what was wanted
/// in the vocabulary's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKindWanted {
    /// A `Node::Profile`.
    Profile,
    /// A `Node::Path`.
    Path,
    /// A read of ONE body — the combining seats' kind: a node whose one
    /// output is a body, or a split's half read by its port
    /// ([`admits_read`]).
    Body,
    /// A FAMILY — what an indexed read (`BodyRead::indexed`) indexes: a
    /// node evaluated once per value of the indices it reaches (D10
    /// `[repetition]`).
    Instances,
}

/// **Whether `node` in `doc` is the wanted kind** — the one
/// classification behind every creation seat's gate, a node `doc` does
/// not hold reading as "no", because a seat naming nothing and a seat
/// naming the wrong thing both mean there is nothing of that kind
/// there to consume.
///
/// A free function rather than a `DocSession` method because the
/// question is asked in two places for two purposes: the commit door
/// asks it to REFUSE ([`super::DocSession::require_kind`]), and a tool's
/// seats ask it to ROUTE a pick ([`crate::seats::Seats::pick`]). One
/// answer for both is what keeps a seat from steering a pick the door
/// would then reject.
///
/// **A body is the edit door's own kind check**: the read a node named
/// alone takes ([`Doc::read_of_node`]) is a `Body` variable
/// ([`holds_body`]). A node of several outputs (a split's sides, a
/// revolve's body beside its axis) has no such read. A family by
/// repetition — a pattern, or a placement of one — defines a `Body`
/// variable reaching an index, and the gate admits it. Evaluation then
/// follows D10 `[repetition]`: an operation reading it is evaluated
/// once per member, except `union`, `intersect` and `assemble`, which
/// take the family whole. The answer is about the recipe, not one
/// evaluation of it: what the read evaluates to under the current
/// parameters, an empty boolean or a node's own refusal, is that
/// node's result. `combine_ops::the_body_seat_is_the_operand_doors_body_slot`
/// holds the seat to the edit door, and
/// `::the_body_seats_admissions_evaluate_as_bodies` to evaluation.
pub fn admits(doc: &Doc<ProfileProgram>, node: RecipeNodeId, wanted: NodeKindWanted) -> bool {
    let held = doc.node(node);
    match wanted {
        NodeKindWanted::Body => holds_body(doc, doc.read_of_node(node)),
        NodeKindWanted::Instances => {
            held.is_some()
                && doc
                    .read_of_node(node)
                    .is_some_and(|var| doc.family_through_sources(var))
        }
        NodeKindWanted::Profile | NodeKindWanted::Path => held.and_then(seat_kind) == Some(wanted),
    }
}

/// **Whether `read` in `doc` is the wanted kind**: [`admits`] for a
/// node named alone, and for a port the kind of the variable it names
/// (a split's half is a body), a family being, as [`admits`] reads it,
/// a variable evaluated once per member — the gate every body seat's
/// commit asks of the read it holds.
pub fn admits_read(doc: &Doc<ProfileProgram>, read: &Operand, wanted: NodeKindWanted) -> bool {
    let var = match read {
        Operand::Node(node) => return admits(doc, *node, wanted),
        Operand::Output { node, port } => doc.output(*node, *port),
        Operand::Var(var) => Some(*var),
        Operand::Name(name) => doc.var_named(name.as_str()),
        // A pick reads one piece of a copy, and a source one body.
        Operand::Pick { .. } | Operand::Source(_) => return wanted == NodeKindWanted::Body,
        Operand::Select { .. } | Operand::Pose(_) | Operand::Pose2(_) => return false,
    };
    match wanted {
        NodeKindWanted::Body => holds_body(doc, var),
        // A member is read of a family a binder yields.
        NodeKindWanted::Instances => var.is_some_and(|var| doc.family_through_sources(var)),
        NodeKindWanted::Profile | NodeKindWanted::Path => false,
    }
}

/// **Whether `var` is a live `Body` variable**, by the edit door's own
/// slot check (`SlotKind::admits`) — the one spelling of the body
/// gate's kind test.
///
/// A family a binder yields is no one body (D10 `[repetition]`): the
/// door refuses it at a seat for one, so the gate does too.
fn holds_body(doc: &Doc<ProfileProgram>, var: Option<VarId>) -> bool {
    var.is_some_and(|id| {
        doc.var(id)
            .is_some_and(|var| SlotKind::Is(VarKind::Body).admits(var))
            && !doc.family_through_sources(id)
    })
}

/// **Which seat kind a node is by its kind alone**, or `None` for a
/// node no profile or path seat takes — the one
/// classification [`admits`] reads for every kind but the two read off
/// the variable a node named alone defines ([`NodeKindWanted::Body`],
/// [`NodeKindWanted::Instances`]).
pub(crate) fn seat_kind(node: &Node<ProfileProgram>) -> Option<NodeKindWanted> {
    match node {
        Node::Profile(_) => Some(NodeKindWanted::Profile),
        Node::Path(_) => Some(NodeKindWanted::Path),
        Node::Split { .. }
        | Node::Mirror { .. }
        | Node::Extrude { .. }
        | Node::Revolve { .. }
        | Node::Tube { .. }
        | Node::HollowTube { .. }
        | Node::Loft { .. }
        | Node::Sweep { .. }
        | Node::Fillet { .. }
        | Node::Chamfer { .. }
        | Node::Shell { .. }
        | Node::Draft { .. }
        | Node::Subtract { .. }
        | Node::Union { .. }
        | Node::Intersect { .. }
        | Node::Assemble { .. }
        | Node::InstantiatePart { .. }
        | Node::Place { .. }
        | Node::Datum { .. }
        | Node::World
        | Node::Space
        | Node::Measure { .. }
        | Node::Assertion(_) => None,
    }
}

impl NodeKindWanted {
    /// The kind's name, for sentences.
    pub fn name(self) -> &'static str {
        match self {
            Self::Profile => "a profile",
            Self::Path => "a path",
            Self::Body => "a body",
            Self::Instances => "a pattern",
        }
    }
}

/// Which way a history step goes — the payload of
/// [`Refusal::NothingToDo`], so the refusal names the direction that
/// had nothing rather than hedging over both.
///
/// **It is the direction as a VALUE, which is why a third naming of
/// undo-and-redo earns its place.** [`super::SessionOp::Undo`] and
/// [`super::SessionOp::Redo`] are two operations and
/// [`crate::history::History`]'s `undo`/`redo` are two moves; neither
/// distinction can be passed to anything. This one can, and that is
/// what lets the direction-to-sentence map below and the toolbar's
/// two-row table each be written once instead of twice — which is the
/// whole of what this program asked for here.
///
/// It lives in this module rather than beside the moves for the
/// reason [`NodeKindWanted`] does — it is a `Refusal` payload and
/// [`Refusal::nothing_to_step`] is its predicate — and the stronger
/// reason is the one that answers the obvious alternative: folding
/// `History::can_undo`/`can_redo` into one `can_step(Step)` would
/// replace two predicates that say which way they go, at eleven
/// reading sites that know their direction already, with one that
/// makes every reader carry an argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Toward the root — [`super::SessionOp::Undo`].
    Undo,
    /// Along the current branch — [`super::SessionOp::Redo`].
    Redo,
}

impl Step {
    /// The verb, for a sentence a person reads.
    fn verb(self) -> &'static str {
        match self {
            Self::Undo => "undo",
            Self::Redo => "redo",
        }
    }
}

/// **Why the door refuses a `SetBundle`** (`DocSession::bundle_door`):
/// the refusals its judgement answers, each a [`Refusal`] arm's
/// payload. Kept beside the judgement, and owned again as that arm
/// wherever it is said or an op lands with it.
#[derive(Debug, Clone)]
pub enum BundleRefusal {
    /// [`Refusal::BundleStale`].
    Stale {
        /// The placement, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// [`Refusal::Edit`]: the bundle's edit refused, respoken.
    Edit(Box<EditError>),
    /// [`Refusal::PlacementFails`].
    Fails {
        /// The fault the placement would evaluate to.
        fault: Option<Box<pncad::document::MateFault>>,
    },
    /// [`Refusal::Workspace`]: the document the bundle makes is one the
    /// history does not hold.
    Unsaved(std::sync::Arc<WorkspaceError>),
    /// [`Refusal::Stopped`].
    Stopped(pncad::document::Stopped),
}

impl From<pncad::document::Stopped> for Refusal {
    fn from(stopped: pncad::document::Stopped) -> Self {
        Self::Stopped(stopped)
    }
}

impl From<BundleRefusal> for Refusal {
    fn from(refusal: BundleRefusal) -> Self {
        match refusal {
            BundleRefusal::Stale { node } => Self::BundleStale { node },
            BundleRefusal::Edit(error) => Self::Edit(error),
            BundleRefusal::Fails { fault } => Self::PlacementFails { fault },
            BundleRefusal::Unsaved(error) => Self::Workspace(error),
            BundleRefusal::Stopped(stopped) => Self::Stopped(stopped),
        }
    }
}

/// **Typed text that did not parse** ([`crate::session::parse_text`]):
/// [`Refusal::Parse`] before a door raises it, said in its words, so a
/// field that reports it without the door (`placement::typed_value`) says
/// the door's sentence and holds nothing but a parse refusal.
#[derive(Debug, Clone)]
pub struct ParseRefusal(pub Box<ParseError>);

impl From<ParseRefusal> for Refusal {
    fn from(refusal: ParseRefusal) -> Self {
        Self::Parse(refusal.0)
    }
}

impl core::fmt::Display for ParseRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        parse_said(f, &self.0)
    }
}

/// [`Refusal::Parse`]'s sentence.
fn parse_said(f: &mut core::fmt::Formatter<'_>, error: &ParseError) -> core::fmt::Result {
    write!(f, "the expression did not parse: {error}")
}

/// The toolbar door that abandons a value drag
/// ([`crate::session::DocSession::cancel_doors`]): the exit a drag
/// stranded with no pointer behind it has, which
/// [`Refusal::GestureInFlight`] names.
pub const CANCEL_DRAG: &str = "Cancel drag";

/// **The names Windows keeps for devices**: no file may have one, with
/// or without an extension. The one list the refusal checks and says.
pub const RESERVED_FILE_NAMES: [&str; 30] = [
    "CON", "PRN", "AUX", "NUL", "COM0", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
    "COM8", "COM9", "COM¹", "COM²", "COM³", "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6",
    "LPT7", "LPT8", "LPT9", "LPT¹", "LPT²", "LPT³",
];

/// The most bytes a file's name may hold on the systems a document
/// travels to.
pub const FILE_NAME_BYTES: usize = 255;

/// **Why a name is not one file's name** on every system a document
/// may travel to — what [`Refusal::NotAFileName`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileNameFault {
    /// It holds a `/` or a `\`, which name folders.
    Separator,
    /// It is only dots once the document extension is off (`.`, `..`,
    /// `..pncad`), which name folders.
    Dots,
    /// It starts with a dot, which hides the file on macOS and Linux.
    LeadingDot,
    /// It is one of [`RESERVED_FILE_NAMES`], with or without an
    /// extension.
    Reserved,
    /// It holds a character no Windows file name may hold.
    Character(char),
    /// It ends in a dot, which Windows drops.
    TrailingDot,
    /// The file it names, with the document extension Save As… adds,
    /// is longer than [`FILE_NAME_BYTES`].
    TooLong,
}

impl FileNameFault {
    /// The fault in `name` (already trimmed), if it has one.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        let extension = pncad::workspace::DOC_EXTENSION;
        let stem = name
            .strip_suffix(extension)
            .and_then(|rest| rest.strip_suffix('.'))
            .unwrap_or(name);
        let file_bytes = if stem.len() == name.len() {
            name.len() + 1 + extension.len()
        } else {
            name.len()
        };
        if name.contains(['/', '\\']) {
            return Some(Self::Separator);
        }
        if stem.chars().all(|c| c == '.') {
            return Some(Self::Dots);
        }
        if name.starts_with('.') {
            return Some(Self::LeadingDot);
        }
        if let Some(bad) = name
            .chars()
            .find(|c| c.is_control() || ['<', '>', ':', '"', '|', '?', '*'].contains(c))
        {
            return Some(Self::Character(bad));
        }
        if name.ends_with('.') {
            return Some(Self::TrailingDot);
        }
        if file_bytes > FILE_NAME_BYTES {
            return Some(Self::TooLong);
        }
        let device = name.split('.').next().unwrap_or(name).trim_end();
        RESERVED_FILE_NAMES
            .iter()
            .any(|reserved| reserved.eq_ignore_ascii_case(device))
            .then_some(Self::Reserved)
    }
}

impl core::fmt::Display for FileNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        const LEAD: &str = "a document's name is the name of one file on every system";
        match self {
            Self::Separator => write!(f, "{LEAD}, so it cannot hold a / or a \\"),
            Self::Dots => write!(f, "{LEAD}, so it cannot be only dots, which name folders"),
            Self::LeadingDot => write!(
                f,
                "{LEAD}, so it cannot start with a dot: macOS and Linux hide such a file"
            ),
            Self::Reserved => write!(
                f,
                "{LEAD}, and Windows keeps that one for a device ({})",
                RESERVED_FILE_NAMES.join(", ")
            ),
            Self::Character(c) if c.is_control() => {
                write!(f, "{LEAD}, so it cannot hold a control character")
            }
            Self::Character(c) => write!(f, "{LEAD}, so it cannot hold {c}"),
            Self::TrailingDot => {
                write!(f, "{LEAD}, so it cannot end in a dot, which Windows drops")
            }
            Self::TooLong => write!(
                f,
                "{LEAD}, so with the .{} Save As… adds it can be at most {FILE_NAME_BYTES} bytes",
                pncad::workspace::DOC_EXTENSION
            ),
        }
    }
}

/// **A document's name that is one file's name** on every system it
/// may travel to, trimmed: what New… gave a document
/// ([`crate::session::Backing::Named`]). Its only maker is
/// [`Refusal::new_document_name`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileName(String);

impl FileName {
    /// The name as typed, trimmed.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for FileName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// **What goes on reading a space a placement would move out of**
/// ([`Refusal::SpaceStillRead`]).
#[derive(Debug, Clone, PartialEq)]
pub enum StillReads {
    /// A node whose reads would be in two spaces.
    Node(SpokenNode),
    /// The product, which reads bodies in the world: the body itself, or
    /// `built`, a body made from it.
    Product {
        /// The body the product holds, where it is not the one moved.
        built: Option<SpokenNode>,
    },
}

/// What [`Refusal::NoDocumentDirectory`] says of a session with
/// `folders`: saving first is the way through only where a save lands
/// in a folder.
#[must_use]
pub fn no_document_directory(folders: crate::platform::Folders) -> &'static str {
    match folders {
        crate::platform::Folders::OnDisk => {
            "parts are added from the folder this document is saved in: save it first"
        }
        crate::platform::Folders::None => {
            "a browser tab has no folder to take a part from — save this document, and add the \
             part in the desktop viewer, with both files in one folder"
        }
    }
}

/// **Why a list cannot give up a body that a combine reads**
/// ([`Refusal::ListedInOperand`], [`crate::lists::Why`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listed {
    /// This operand is built from the list, which would be built from
    /// itself.
    Built(Box<SpokenNode>),
    /// The list is a tool that holds the whole body it would cut.
    Cuts,
    /// The list shapes this cut or intersection, which would change without
    /// the operand.
    Shapes(Box<SpokenNode>),
    /// The result would stand in the list, and so shape this cut or
    /// intersection of the operand, which it is made of.
    ShapesItself(Box<SpokenNode>),
    /// `reader` reads the list too, and would lose the body with it.
    ReadBy {
        /// What reads it.
        reader: Box<SpokenNode>,
        /// Whether a press takes the body out of the list first: "Take out
        /// of the product", on a member of a group it shows.
        out: bool,
    },
    /// The product reads the list too.
    ReadByTheProduct,
    /// The list is an operand, and every body in it is picked beside it.
    Emptied,
    /// Every body in the list to be cut is a tool.
    CutAway,
}

/// Why an operation did not happen. Every arm is a value the chrome
/// renders; none is a message this layer composed about someone else's
/// failure.
#[derive(Debug)]
pub enum Refusal {
    /// The slot is driven by an expression, so a drag over it is
    /// refused with the affordance G4 ratifies. A typed number is not refused: it replaces the expression
    /// ([`crate::session::SessionOp::SetSlot`]). The payload is what the
    /// affordance needs: which variables drive it (each navigable and
    /// editable), and what the slot evaluates to today.
    DrivenByExpression {
        /// The node holding the slot.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// The variables the driving expression reads, each as the
        /// document spoke it at the refusal.
        variables: Vec<SpokenVar>,
        /// The slot's dimension ([`props::slot_dimension`]), which
        /// `current` is said at.
        dimension: Dimension,
        /// The slot's current value, when it has one.
        current: Option<SlotValue>,
        /// The working notation the affordance reads `current` in —
        /// the one in force when the edit was refused, since nobody
        /// wrote that value.
        notation: Notation,
    },
    /// The node does not exist, or does not carry that slot.
    NoSuchSlot {
        /// The node named, as the document held it at the refusal.
        node: SpokenNode,
        /// What the node calls the slot ([`Node::slot_label`]).
        called: String,
    },
    /// No document variable with that id.
    ///
    /// A LOOKUP's not-found arm, never a pre-check: the sites that
    /// raise it need the declaration itself — its dimension to open a
    /// gesture, an operand to read — and none
    /// commits an edit, so no door below refuses on their behalf. The
    /// value door does refuse a variable the document does not hold,
    /// and says so in editor-core's words ([`EditError::UnknownVar`],
    /// reached through [`Self::Edit`]).
    ///
    /// **One mistake reaches two sentences, and that is decided rather
    /// than left.** Typing into the value field of a variable the
    /// document no longer holds goes to the edit door; dragging its
    /// row comes here. The two cannot be made one refusal without
    /// putting back the pre-check the door already refuses — so what
    /// is converged is what the
    /// user must DO: this arm renders the same recourse the door
    /// renders — [`editor_core::edit::UNKNOWN_VAR_RECOURSE`], its
    /// one home — over the same fact. What stays apart is
    /// the frame, and it has to: the door's sentence is about an edit
    /// that was refused, and a drag has no edit behind it, so a
    /// gesture that borrowed the door's frame would report a
    /// refusal of something nobody attempted.
    NoSuchVariable(VarId),
    /// An offer was accepted ([`SessionOp::SetSlotVariable`]) of a
    /// variable that is not on offer at that slot: the offer closed —
    /// the slot was retyped, dragged, undone — or never named it. An
    /// offer is made only about a value as it was typed, so the op
    /// refuses rather than join the slot to a variable chosen against a
    /// value it no longer holds.
    ///
    /// [`SessionOp::SetSlotVariable`]: crate::session::SessionOp::SetSlotVariable
    NotOffered(SpokenVar),
    /// [`SessionOp::SetSlotVariable`] carried a name for a variable
    /// that already has one. A name is given to share an unnamed
    /// variable (VR2); a named one is shared by the name it holds, and
    /// accepting its offer renames nothing.
    ///
    /// [`SessionOp::SetSlotVariable`]: crate::session::SessionOp::SetSlotVariable
    OfferIsNamed(SpokenVar),
    /// A variable's field was given a constant expression that does
    /// not evaluate to a value — a non-finite result, or a count past
    /// its range. Constant text typed as a value is folded here, before
    /// any door, so the evaluator's refusal is this door's to forward.
    ConstantRefused {
        /// The variable whose field was typed into.
        var: SpokenVar,
        /// The evaluator's refusal, in its own words.
        source: EvalError,
    },
    /// [`SessionOp::DeclareInto`] was handed a variable's text that reads
    /// no variable, so it is not the entry the new one is declared for.
    ///
    /// [`SessionOp::DeclareInto`]: crate::session::SessionOp::DeclareInto
    EntryReadsNoVariable {
        /// The variable to declare.
        name: VarName,
        /// The text.
        text: String,
    },
    /// The New door was asked for a blank name.
    EmptyName,
    /// The New door was asked for a name that is not one file's name on
    /// every system the document may travel to, so it cannot be offered
    /// as the file it is saved to.
    NotAFileName(FileNameFault),
    /// A creation op named a node that is not the kind its seat
    /// requires — absent, or of another kind. Refusing here keeps
    /// "that is not a profile/axis" a fact stated at the door rather
    /// than a failed node discovered after the edit lands; one arm
    /// for every seat, so the sentence is spelled once (GAUTH-4/5 add
    /// more seats to the same rule).
    WrongNodeKind {
        /// The node named, as the document held it at the refusal.
        node: SpokenNode,
        /// The kind the seat requires.
        wanted: NodeKindWanted,
        /// **What a seat for one body handed a family offers**: the
        /// creation once per member ([`SessionOp::EachMember`]) and its
        /// control's words; `None`
        /// at every other seat, and for anything else handed to one.
        each: Option<Box<crate::session::EachOffer>>,
    },
    /// The step editor's program is of a node written in no steps: neither
    /// a profile nor a path ([`Node::read_as`]).
    NoSteps {
        /// The node named, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// A body seat's read names no output of the document: a selection,
    /// or a variable name nothing defines. A seat reads a node or one of
    /// its outputs.
    NotABodyRead {
        /// The read, as the session op held it.
        read: Box<Operand>,
    },
    /// How a node's walls end beside the faces it opens, asked of one that
    /// opens none.
    NothingOpened {
        /// The node, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// Entities picked on a drawn family are read in no one member of
    /// it: a selection reads one body (REFERENCES DM3), and the picks lie
    /// in two members, or in none the landed evaluation finds.
    PickedMember {
        /// The family, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// A family, one body for each of its members, where one body is
    /// placed.
    SeveralBodies {
        /// The node named, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// The step that clears a body could not be measured — its input's
    /// landed value is not one body with a width
    /// ([`combine::StepClearFault`]).
    StepClear(combine::StepClearFault),
    /// A gesture's frame could not be made: one of its numbers is not
    /// of its dimension or does not evaluate, its direction is none, or
    /// the body it reads the frame off offers no geometry to read
    /// ([`GestureFrameFault`]).
    Frame(Box<GestureFrameFault>),
    /// `apply` refused the edit — the door's own sentence, forwarded.
    ///
    /// **Layer 3 adds a frame and never a second opinion.** Every
    /// condition `apply` refuses is refused there and rendered in
    /// `EditError`'s words; a flat arm restating one would be two
    /// spellings of a rule with one home (`crates/viewer/README.md`).
    ///
    /// Boxed, as `Io` is below: these two payloads are an order of
    /// magnitude larger than every other arm, and a refusal is
    /// returned by value from functions on the ordinary path — so the
    /// unboxed shape made every `Ok` in this module pay for the widest
    /// error nobody was raising.
    Edit(Box<EditError>),
    /// The value was not a usable dimensioned literal.
    Dimension(DimensionError),
    /// The expression text did not parse.
    Parse(Box<ParseError>),
    /// A gesture operation arrived with no gesture in flight.
    NoGesture,
    /// A gesture is in flight, so this operation is not available.
    GestureInFlight,
    /// A gesture operation named a target that is not the open
    /// gesture's — a preview or a commit for a field other than the
    /// one being dragged.
    ///
    /// **Separate from [`Refusal::GestureInFlight`] because it answers
    /// a different question.** That one says a drag is open at all —
    /// either because the operation is unavailable while one is
    /// ([`super::SessionOp::permitted_during_value_gesture`]) or
    /// because it would open a second ([`crate::g1::Slot::begin`]) —
    /// and the driving operations are neither. This one is about this
    /// operation's own payload against this session's own gesture, and
    /// folding the two into one refusal would make the table's answer
    /// unreadable from the outcome.
    ///
    /// It carries no payload and ranks with the bookkeeping refusals
    /// for one reason: it arrives in a batch behind the
    /// `GestureInFlight` that refused the drag's begin, and that is
    /// the sentence with the remedy in it.
    WrongGesture,
    /// A file operation failed.
    Io(Box<DocIoError>),
    /// Undo at the root, or redo at the tip of the current branch.
    ///
    /// **The direction is the payload because the answer is about one
    /// direction and not both.** Undo at the root refuses while a redo
    /// is waiting on the branch the cursor just left, so a sentence
    /// naming both is false of the half that is live — and the two
    /// controls that produce these ops are separate buttons, each of
    /// which shows this refusal's words before the click
    /// ([`Self::nothing_to_step`]).
    NothingToDo {
        /// The direction asked for.
        direction: Step,
    },
    /// A display-state operation refused (a display op on an id the
    /// document does not hold, hide on a non-instance, a free-move on
    /// a copy in the world's space, a gesture out of order) — the
    /// fault's own typed vocabulary, unaltered.
    Display(DisplayFault),
    /// A written-unit change refused — the panel model's own typed
    /// vocabulary, unaltered.
    SlotUnit(props::SlotUnitFault),
    /// A `range?` the kernel's admission refuses, before any geometry
    /// runs (`pncad::analysis::range::admit`) — the refusal's own
    /// vocabulary, unaltered.
    Range(Box<pncad::analysis::RangeRefusal>),
    /// The session has no backing file, so there is no directory for a
    /// part reference to be picked from or to resolve against — the
    /// directory rule's consequence at authoring time. Its recourse
    /// rides the sentence, composed in `Display` like every other arm
    /// here, for the [`crate::platform::Folders`] the session has.
    NoDocumentDirectory(crate::platform::Folders),
    /// The workspace refused — the scan (duplicate id, unreadable
    /// sibling) or the read of the part being referenced — in the
    /// store's own words.
    ///
    /// Behind a pointer for [`Refusal::Edit`]'s reason: its widest arms
    /// carry two paths (a duplicate id names both claimants) or a path
    /// with two pins (a version not held names the one wanted and the
    /// head's). Shared rather than boxed, so a read of the folder can
    /// keep the refusal it met and say it again to each door that asks
    /// (`parts::StoreRead::pin_of`).
    Workspace(std::sync::Arc<WorkspaceError>),
    /// A save refused `NotHeld`: the document pins a version no store
    /// holds. Said as the store's diagnosis, then the three ways out
    /// (`pncad::workspace::SAVE_NOT_HELD_RECOURSE`), the last of which
    /// is offered as a control ([`AnywayChoice`]): the same save door,
    /// `act`, at `path`, saving anyway.
    SaveNotHeld {
        /// The store's refusal.
        error: std::sync::Arc<WorkspaceError>,
        /// The landed evaluation holds a document for the version the
        /// store refused, whose canonical bytes do not hash to its pin,
        /// so it was no source of that version.
        off_pin: bool,
        /// The save door that refused.
        act: crate::session::SaveAct,
        /// Where it saved.
        path: PathBuf,
    },
    /// The open document was asked to instantiate ITSELF.
    ///
    /// Refused at the door rather than left to fail later. A
    /// self-reference pins the file's content as it stands, and what
    /// happens next depends on what that file then does: a save moves
    /// the content and the pin stops holding, while a pin that still
    /// holds sends the evaluation back into the document it started
    /// in, where the descent refuses the cycle by name. Neither
    /// outcome is one anybody asked for. `refactor`'s split door
    /// refuses a self-referencing identity in the same spirit, though
    /// for its own first reason — the produced pair could not both
    /// live in one store — with the evaluation cycle recorded beside
    /// it.
    SelfInstance {
        /// The identity that is both the open document and the part
        /// asked for.
        id: DocumentId,
    },
    /// The part asked for is a document whose product slot reads
    /// nothing, so it has no body to instance: refused before a node
    /// exists, as the Add part chooser greys its row, and onto such a
    /// version by an accept (D10 `[operations]`: nothing stands in for
    /// an empty slot). The act is in that document.
    PartHasNoProduct {
        /// The part's file, by name.
        file: String,
    },
    /// The path editor's program was loaded from one the document no
    /// longer holds (an undo, or an edit from elsewhere, landed in
    /// between): it is an edit of something that is not there any
    /// more, and is not written over what is.
    StepsEditStale {
        /// The profile node, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// A bundle was drafted over one the placement no longer holds (an
    /// undo, a redo, an edit from elsewhere): it is not written over the
    /// one it holds.
    BundleStale {
        /// The placement, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// Place was asked of a copy (a placement or an instance): a copy is
    /// edited by its own placement.
    PlaceOnACopy {
        /// The copy, as the document held it at the refusal.
        copy: SpokenNode,
    },
    /// Place was asked of a body several sources read (VARIABLES VR4):
    /// which of them the new placement shares is the person's to say, so
    /// each is offered as the body to place.
    SeveralSources {
        /// The body, as the document held it at the refusal.
        body: SpokenVar,
        /// The sources reading it, in id order.
        sources: Vec<SpokenVar>,
    },
    /// A door's change of a copy's target ([`super::SessionOp::AddToProduct`]
    /// moving it into the world, [`super::SessionOp::IntoOwnSpace`]) over
    /// a bundle of its own that reads the space it leaves: the change is
    /// held, as the placement editor holds it, and the editor opens on
    /// the copy with `target` set, the rows reading the old space marked
    /// ([`crate::tools::Tools::answered`]).
    TargetHeld {
        /// The copy's placement, as the document held it at the refusal.
        copy: SpokenNode,
        /// The placement, for the editor to open on.
        placement: RecipeNodeId,
        /// The space it would leave.
        space: Box<Stands>,
        /// How many of its constraints read that space.
        reading: usize,
        /// What the button that removes them all reads, in the editor
        /// this opens ([`crate::spaces::remove_readers`]).
        button: Box<str>,
        /// The space it would move into, `None` for a new space.
        into: Option<Box<Stands>>,
        /// The target the editor opens with.
        target: super::PlaceTarget,
    },
    /// A combine was asked of an operand standing in another space than
    /// its first one's, by an op that names no placement bringing it in
    /// ([`super::Relation`]): a relation between two spaces is written
    /// only by a press whose control names it.
    OperandInAnotherSpace {
        /// The operand, as the document held it at the refusal.
        operand: SpokenNode,
        /// The space it stands in.
        space: Box<Stands>,
        /// The space the combine would stand in.
        into: Box<Stands>,
    },
    /// A combine was asked of a body that a list shows, and the list
    /// cannot give it up ([`Listed`]).
    ListedInOperand {
        /// The body, as the document held it at the refusal.
        held: SpokenNode,
        /// The `⊔` that lists it.
        list: Box<SpokenNode>,
        /// Why the list cannot.
        why: Listed,
    },
    /// A combine would move a placement out of a space something else
    /// goes on reading it in ([`super::Relation::Move`]): the reader
    /// would be left with reads in two spaces, so the change is the
    /// placement editor's to make, not a step of a combine.
    SpaceStillRead {
        /// The copy's placement, as the document held it at the refusal.
        copy: SpokenNode,
        /// The placement, for the editor to open on: `None` for a body
        /// nothing places, whose combine cannot take its place where it
        /// is read.
        placement: Option<RecipeNodeId>,
        /// The space it would move into.
        into: Box<Stands>,
        /// What reads the space it would leave.
        reader: StillReads,
    },
    /// A combine would relate two operands that a free move draws apart
    /// from where the document has them, so what it placed would jump
    /// from where it is drawn.
    DrawnElsewhere {
        /// The operand it would place or move.
        operand: SpokenNode,
        /// Its first operand.
        home: SpokenNode,
        /// The operand's own placement, for the editor to open on:
        /// `None` for a body nothing places.
        placement: Option<RecipeNodeId>,
    },
    /// A Place given a name for a source that has one
    /// ([`super::SessionOp::Place`]): the copy shares a named source by
    /// that name, and a rename is the source's own row.
    SourceIsNamed {
        /// The source, as the document held it at the refusal.
        source: SpokenVar,
    },
    /// **A delete that cannot splice** (DM6,
    /// `editor_core::continuation::SpliceFault`): one member of a family
    /// would land where no edit writes one.
    Unspliced {
        /// The reader that would be handed the member, or the deleted
        /// node, as the document held it at the refusal.
        node: SpokenNode,
        /// Which.
        fault: editor_core::continuation::SpliceFault,
    },
    /// A `remove` asked of a value: a freedom is always set,
    /// and its only edit is its number.
    ValueNotRemoved {
        /// The placement, as the document held it at the refusal.
        node: SpokenNode,
    },
    /// The placement editor could not derive a bundle from its draft.
    Draft(Box<crate::placement::PlacementError>),
    /// The placement editor's bundle would place a copy that does not
    /// stand: its placement's fault, or `None` where what it reads does
    /// not evaluate. It is not written, and the editor holds the draft.
    PlacementFails {
        /// The fault the placement would evaluate to.
        fault: Option<Box<pncad::document::MateFault>>,
    },
    /// The evaluation that tries the action stopped before it finished, so
    /// nothing says what the action would leave.
    Stopped(pncad::document::Stopped),
    /// A takeover would re-point a copy a pick reads onto a body that
    /// holds no pieces — a feature's result, a mirror's union, a
    /// combine. A pick is never re-pointed (D10
    /// `[placement.placement]`), so it would name a piece its copy no
    /// longer holds; the takeover refuses rather than strand it.
    StrandedPick {
        /// The copy the takeover would re-point.
        copy: SpokenNode,
        /// The pick reading it.
        pick: SpokenVar,
    },
    /// **Add to the product** was asked of a copy the product reads
    /// already ([`super::SessionOp::AddToProduct`]): adding it again
    /// would write the slot as it stands.
    InTheProduct {
        /// The copy's placement.
        copy: SpokenNode,
    },
    /// **Add to the product** was asked of a family of which features have the
    /// members that the product shows nothing of
    /// ([`crate::group::used_outside_the_product`]).
    UsedUp(Box<crate::group::UsedOutside>),
    /// **Take out of the product** was asked of a body the product does
    /// not hold ([`super::SessionOp::TakeFromProduct`]).
    NotInTheProduct {
        /// The body's node.
        node: SpokenNode,
    },
    /// A member of a group was to be taken out of it, or replaced by what
    /// it has become, while a pick names a piece of the group's copy that
    /// is it: the pick would name a piece the copy no longer holds.
    PieceRead {
        /// The member.
        node: SpokenNode,
        /// The pick.
        pick: SpokenVar,
    },
    /// **Add to the product** was asked of bodies mated together that the
    /// world holds apart ([`crate::group::NoOnePress::Apart`]): no one
    /// placement can take them all.
    GroupApart {
        /// The world's placements, each of a part of them.
        copies: Vec<SpokenNode>,
    },
    /// **Add to the product** was asked of bodies mated together, one of
    /// which the world holds twice, and the click was on neither copy
    /// ([`crate::group::NoOnePress::OfOneMemberTwice`]).
    WhichCopy {
        /// The world's placements of that one.
        copies: Vec<SpokenNode>,
    },
    /// **Add to the product** was asked of bodies mated to one that has
    /// become several, and the click was on none of them
    /// ([`crate::group::NoOnePress::Several`]).
    WhichBody {
        /// The body mated to.
        was: VarId,
        /// What it has become.
        now: Vec<VarId>,
    },
    /// **Add to the product** was asked of bodies mated together, one of
    /// which the world holds as it was before a feature
    /// ([`crate::group::NoOnePress::OfAnEarlierBody`]).
    CopiesAnEarlierBody {
        /// The world's placement.
        copy: SpokenNode,
        /// The member as it is now.
        now: SpokenNode,
    },
    /// **Add to the product** was asked of a body whose press, tried,
    /// leaves it outside the world or listed twice.
    NotBroughtIn {
        /// The body.
        body: VarId,
    },
    /// **Add to the product** was asked of a node the landed run gave
    /// no value ([`super::SessionOp::AddToProduct`]): a node that failed
    /// to evaluate has no body to add.
    NoValue {
        /// The node.
        node: SpokenNode,
    },
    /// A finding's assertion asked of a document that already holds an
    /// assertion saying it ([`super::SessionOp::AssertQuieting`]):
    /// authoring it again would write a second one.
    ClaimHeld {
        /// The assertion that says it.
        assertion: SpokenNode,
    },
    /// A profile took no loop of its face through an edge
    /// ([`super::SessionOp::TakeFaceLoop`]).
    FaceLoop {
        /// The profile.
        profile: SpokenNode,
        /// Why.
        why: FaceLoopRefused,
    },
}

/// **Why a profile takes no loop of its face through an edge**
/// ([`Refusal::FaceLoop`]).
#[derive(Debug, Clone)]
pub enum FaceLoopRefused {
    /// It holds the loop: a second entry of it would be drawn over the
    /// first.
    Held {
        /// The profile's loop that holds it.
        loop_: u32,
        /// Which of the face's loops it is.
        of: FaceLoopKind,
    },
    /// The edge is on no loop of the face the profile is drawn on, or the
    /// profile is drawn on no face.
    NotOnTheFace,
    /// No run has a result for the body the edge was picked on.
    NotWorkedOut,
    /// The face or the edge does not read, or the edge picks out no one
    /// loop.
    Unread(LoopAtEdgeError),
}

impl Refusal {
    /// **This refusal with every node and variable it names spoken
    /// again from `doc`** — a later version of the document it was
    /// raised in, so a label or a name changed since the raise is the
    /// one it says. The rule
    /// and why it is sound are [`SpokenNode::respoken`]'s; it is why a
    /// document an `Open` or a `New` replaced is never `doc` here
    /// (`frame::batch_refusal`).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        let again = |node: SpokenNode| node.respoken(doc);
        match self {
            Self::NoSuchSlot { node, called } => Self::NoSuchSlot {
                node: again(node),
                called,
            },
            Self::WrongNodeKind { node, wanted, each } => Self::WrongNodeKind {
                node: again(node),
                wanted,
                each,
            },
            Self::PickedMember { node } => Self::PickedMember { node: again(node) },
            Self::NothingOpened { node } => Self::NothingOpened { node: again(node) },
            Self::SeveralBodies { node } => Self::SeveralBodies { node: again(node) },
            Self::NoSteps { node } => Self::NoSteps { node: again(node) },
            Self::StepsEditStale { node } => Self::StepsEditStale { node: again(node) },
            Self::BundleStale { node } => Self::BundleStale { node: again(node) },
            Self::PlaceOnACopy { copy } => Self::PlaceOnACopy { copy: again(copy) },
            Self::SeveralSources { body, sources } => Self::SeveralSources {
                body: body.respoken(doc),
                sources: sources.iter().map(|source| source.respoken(doc)).collect(),
            },
            Self::TargetHeld {
                copy,
                placement,
                space,
                reading,
                button: _,
                into,
                target,
            } => Self::TargetHeld {
                copy: again(copy),
                placement,
                button: crate::spaces::remove_readers(doc, reading, space.id()).into(),
                space: Box::new(Stands::at(doc, space.id())),
                reading,
                into: into.map(|into| Box::new(Stands::at(doc, into.id()))),
                target,
            },
            Self::ListedInOperand { held, list, why } => Self::ListedInOperand {
                held: again(held),
                list: Box::new(again(*list)),
                why: match why {
                    Listed::Built(built) => Listed::Built(Box::new(again(*built))),
                    Listed::Shapes(cut) => Listed::Shapes(Box::new(again(*cut))),
                    Listed::ShapesItself(cut) => {
                        Listed::ShapesItself(Box::new(again(*cut)))
                    }
                    Listed::ReadBy { reader, out } => Listed::ReadBy {
                        reader: Box::new(again(*reader)),
                        out,
                    },
                    why @ (Listed::Cuts
                    | Listed::ReadByTheProduct
                    | Listed::Emptied
                    | Listed::CutAway) => why,
                },
            },
            Self::OperandInAnotherSpace {
                operand,
                space,
                into,
            } => Self::OperandInAnotherSpace {
                operand: again(operand),
                space: Box::new(Stands::at(doc, space.id())),
                into: Box::new(Stands::at(doc, into.id())),
            },
            Self::SpaceStillRead {
                copy,
                placement,
                into,
                reader,
            } => Self::SpaceStillRead {
                copy: again(copy),
                placement,
                into: Box::new(Stands::at(doc, into.id())),
                reader: match reader {
                    StillReads::Node(node) => StillReads::Node(again(node)),
                    StillReads::Product { built } => StillReads::Product {
                        built: built.map(again),
                    },
                },
            },
            Self::DrawnElsewhere {
                operand,
                home,
                placement,
            } => Self::DrawnElsewhere {
                operand: again(operand),
                home: again(home),
                placement,
            },
            Self::SourceIsNamed { source } => Self::SourceIsNamed {
                source: source.respoken(doc),
            },
            Self::Unspliced { node, fault } => Self::Unspliced {
                node: again(node),
                fault,
            },
            Self::ValueNotRemoved { node } => Self::ValueNotRemoved { node: again(node) },
            Self::Draft(error) => Self::Draft(Box::new(error.respoken(doc))),
            Self::PlacementFails { fault } => Self::PlacementFails { fault },
            Self::Stopped(stopped) => Self::Stopped(stopped),
            Self::InTheProduct { copy } => Self::InTheProduct { copy: again(copy) },
            Self::UsedUp(used) => Self::UsedUp(used),
            Self::NotInTheProduct { node } => Self::NotInTheProduct { node: again(node) },
            Self::PieceRead { node, pick } => Self::PieceRead {
                node: again(node),
                pick: pick.respoken(doc),
            },
            Self::GroupApart { copies } => Self::GroupApart {
                copies: copies.into_iter().map(again).collect(),
            },
            Self::WhichCopy { copies } => Self::WhichCopy {
                copies: copies.into_iter().map(again).collect(),
            },
            Self::WhichBody { was, now } => Self::WhichBody { was, now },
            Self::CopiesAnEarlierBody { copy, now } => Self::CopiesAnEarlierBody {
                copy: again(copy),
                now: again(now),
            },
            Self::NotBroughtIn { body } => Self::NotBroughtIn { body },
            Self::NoValue { node } => Self::NoValue { node: again(node) },
            Self::ClaimHeld { assertion } => Self::ClaimHeld {
                assertion: again(assertion),
            },
            Self::FaceLoop { profile, why } => Self::FaceLoop {
                profile: again(profile),
                why,
            },
            Self::StrandedPick { copy, pick } => Self::StrandedPick {
                copy: again(copy),
                pick: pick.respoken(doc),
            },
            Self::ConstantRefused { var, source } => Self::ConstantRefused {
                var: var.respoken(doc),
                source,
            },
            Self::NotOffered(var) => Self::NotOffered(var.respoken(doc)),
            Self::OfferIsNamed(var) => Self::OfferIsNamed(var.respoken(doc)),
            Self::Display(fault) => Self::Display(fault.respoken(doc)),
            Self::SlotUnit(fault) => Self::SlotUnit(fault.respoken(doc)),
            Self::Edit(error) => Self::Edit(Box::new(error.respoken(doc))),
            Self::DrivenByExpression {
                node,
                slot,
                variables,
                dimension,
                current,
                notation,
            } => Self::DrivenByExpression {
                node,
                slot,
                variables: variables.iter().map(|var| var.respoken(doc)).collect(),
                dimension,
                current,
                notation,
            },
            Self::StepClear(fault) => Self::StepClear(fault.respoken(doc)),
            unspoken @ (Self::NoSuchVariable(_)
            | Self::NotABodyRead { .. }
            | Self::EntryReadsNoVariable { .. }
            | Self::EmptyName
            | Self::NotAFileName(_)
            | Self::Dimension(_)
            | Self::Frame(_)
            | Self::Parse(_)
            | Self::NoGesture
            | Self::GestureInFlight
            | Self::WrongGesture
            | Self::Io(_)
            | Self::NothingToDo { .. }
            | Self::NoDocumentDirectory(_)
            | Self::Workspace(_)
            | Self::SaveNotHeld { .. }
            | Self::SelfInstance { .. }
            | Self::PartHasNoProduct { .. }
            // Spoken off the document the admission read, which is the
            // shown one; a refusal outlives no edit of it.
            | Self::Range(_)) => unspoken,
        }
    }

    /// **Whether what was refused is the typed text itself**, so that
    /// its field keeps it and says why under it: the one rule for a
    /// slot's field and a variable's row. It is text that did not parse
    /// ([`Self::parse_error`]), that reads as another kind of value than
    /// its field takes, that names no number or none a count is
    /// ([`Self::Dimension`]), or that no definition can be.
    pub fn keeps_text(&self) -> bool {
        use pncad::document::EditError;
        match self {
            Self::Parse(_) | Self::ConstantRefused { .. } | Self::Dimension(_) => true,
            Self::Edit(error) => matches!(
                **error,
                EditError::SlotDimensionMismatch { .. }
                    | EditError::AssertionDimension { .. }
                    | EditError::VarKindFixed { .. }
                    | EditError::VarValueKindMismatch { .. }
                    | EditError::VarUnitMismatch { .. }
                    | EditError::ContinuousVarCannotBeCount { .. }
                    | EditError::NonFiniteVar { .. }
                    | EditError::Index { .. }
                    | EditError::DefinitionCycle { .. }
                    | EditError::DefinitionTooLarge { .. }
                    | EditError::DefinitionUnknownVarName { .. }
                    | EditError::DefinitionUnresolvedVar { .. }
                    | EditError::DefinitionVarKind { .. }
            ),
            _ => false,
        }
    }

    /// **The parse error, when the refusal is the expression door's
    /// parse refusal** — the text an author typed did not parse, so
    /// nothing reached the document and the typed source is still the
    /// author's.
    pub fn parse_error(&self) -> Option<&ParseError> {
        match self {
            Self::Parse(error) => Some(&**error),
            Self::DrivenByExpression { .. }
            | Self::NoSuchSlot { .. }
            | Self::NoSuchVariable(_)
            | Self::ConstantRefused { .. }
            | Self::NotOffered(_)
            | Self::OfferIsNamed(_)
            | Self::EntryReadsNoVariable { .. }
            | Self::EmptyName
            | Self::NotAFileName(_)
            | Self::WrongNodeKind { .. }
            | Self::NoSteps { .. }
            | Self::PickedMember { .. }
            | Self::NothingOpened { .. }
            | Self::SeveralBodies { .. }
            | Self::NotABodyRead { .. }
            | Self::StepClear(_)
            | Self::Frame(_)
            | Self::Edit(_)
            | Self::Dimension(_)
            | Self::NoGesture
            | Self::GestureInFlight
            | Self::WrongGesture
            | Self::Io(_)
            | Self::NothingToDo { .. }
            | Self::Display(_)
            | Self::SlotUnit(_)
            | Self::Range(_)
            | Self::NoDocumentDirectory(_)
            | Self::Workspace(_)
            | Self::SaveNotHeld { .. }
            | Self::SelfInstance { .. }
            | Self::PartHasNoProduct { .. }
            | Self::StepsEditStale { .. }
            | Self::BundleStale { .. }
            | Self::PlaceOnACopy { .. }
            | Self::SeveralSources { .. }
            | Self::ListedInOperand { .. }
            | Self::OperandInAnotherSpace { .. }
            | Self::SpaceStillRead { .. }
            | Self::DrawnElsewhere { .. }
            | Self::TargetHeld { .. }
            | Self::SourceIsNamed { .. }
            | Self::Unspliced { .. }
            | Self::ValueNotRemoved { .. }
            | Self::Draft(_)
            | Self::PlacementFails { .. }
            | Self::Stopped(_)
            | Self::StrandedPick { .. }
            | Self::InTheProduct { .. }
            | Self::UsedUp(_)
            | Self::NotInTheProduct { .. }
            | Self::PieceRead { .. }
            | Self::GroupApart { .. }
            | Self::WhichCopy { .. }
            | Self::WhichBody { .. }
            | Self::CopiesAnEarlierBody { .. }
            | Self::NotBroughtIn { .. }
            | Self::NoValue { .. }
            | Self::ClaimHeld { .. }
            | Self::FaceLoop { .. } => None,
        }
    }

    /// How much this refusal has to say, lower being more.
    ///
    /// **A frame performs a BATCH of operations**, and a batch can hold
    /// more than one refusal: dragging an expression-driven slot queues
    /// `BeginGesture` (refused with G4's ratified affordance) and
    /// `PreviewGesture` (refused `NoGesture`, purely because the first
    /// refusal stopped the gesture from opening). A chrome that keeps
    /// the last refusal shows the second one and buries the decision
    /// the affordance exists to deliver.
    ///
    /// So the ranks are: the affordance first, because it is a ratified
    /// decision (G4) about what the user just tried; then every refusal that
    /// names a real failure; then the bookkeeping ones, which are
    /// consequences of an earlier refusal at least as often as they are
    /// news. [`Refusal::preferred`] applies it.
    pub fn rank(&self) -> u8 {
        match self {
            Self::DrivenByExpression { .. } => 0,
            Self::NoSuchSlot { .. }
            | Self::NoSuchVariable(_)
            | Self::ConstantRefused { .. }
            | Self::NotOffered(_)
            | Self::OfferIsNamed(_)
            | Self::EntryReadsNoVariable { .. }
            | Self::EmptyName
            | Self::NotAFileName(_)
            | Self::WrongNodeKind { .. }
            | Self::NoSteps { .. }
            | Self::PickedMember { .. }
            | Self::NothingOpened { .. }
            | Self::SeveralBodies { .. }
            | Self::NotABodyRead { .. }
            | Self::StepClear(_)
            | Self::Frame(_)
            | Self::Edit(_)
            | Self::Dimension(_)
            | Self::Parse(_)
            | Self::SlotUnit(_)
            | Self::Range(_)
            | Self::NoDocumentDirectory(_)
            | Self::Workspace(_)
            | Self::SaveNotHeld { .. }
            | Self::SelfInstance { .. }
            | Self::PartHasNoProduct { .. }
            | Self::StepsEditStale { .. }
            | Self::BundleStale { .. }
            | Self::PlaceOnACopy { .. }
            | Self::SeveralSources { .. }
            | Self::ListedInOperand { .. }
            | Self::OperandInAnotherSpace { .. }
            | Self::SpaceStillRead { .. }
            | Self::DrawnElsewhere { .. }
            | Self::TargetHeld { .. }
            | Self::SourceIsNamed { .. }
            | Self::Unspliced { .. }
            | Self::ValueNotRemoved { .. }
            | Self::Draft(_)
            | Self::PlacementFails { .. }
            | Self::Stopped(_)
            | Self::StrandedPick { .. }
            | Self::InTheProduct { .. }
            | Self::UsedUp(_)
            | Self::NotInTheProduct { .. }
            | Self::PieceRead { .. }
            | Self::GroupApart { .. }
            | Self::WhichCopy { .. }
            | Self::WhichBody { .. }
            | Self::CopiesAnEarlierBody { .. }
            | Self::NotBroughtIn { .. }
            | Self::NoValue { .. }
            | Self::ClaimHeld { .. }
            | Self::FaceLoop { .. }
            | Self::Io(_) => 1,
            // The ONE arm whose rank is a per-payload decision: the
            // three gesture-order faults rank with their document
            // twins, and the substantive ones rank with the real
            // failures, because "this instance is placed into the
            // world" is a decision about what the user tried; "no
            // evaluation has landed" is not, and ranks with the
            // gesture-order faults. `Edit` and
            // `SlotUnit` forward whole vocabularies at one rank each
            // and that IS a default: every condition either raises is
            // a real failure, so no payload of theirs ranks
            // differently. The admission family is walked arm by arm
            // too, rather than folded into one `Admission(_)`.
            Self::Display(fault) => match fault {
                DisplayFault::NoFreeMove
                | DisplayFault::FreeMoveInFlight
                | DisplayFault::WrongFreeMove => 2,
                DisplayFault::FrameNotFinite { .. }
                | DisplayFault::PastSessionBox { .. }
                | DisplayFault::UnmovablePicture { .. }
                | DisplayFault::NonFinitePlacement
                | DisplayFault::OutlineUnread => 1,
                DisplayFault::Admission(fault) => match fault {
                    AdmissionFault::NotEvaluated { .. } => 2,
                    AdmissionFault::NoSuchNode { .. }
                    | AdmissionFault::DrawsNothing { .. }
                    | AdmissionFault::NotDrawn { .. }
                    | AdmissionFault::NotASpace { .. }
                    | AdmissionFault::InTheWorld { .. }
                    | AdmissionFault::DrawnInSpaces(_)
                    | AdmissionFault::NoSpace { .. }
                    | AdmissionFault::Stranded { .. }
                    | AdmissionFault::DrawnOnAFrame { .. }
                    | AdmissionFault::MovedSpace { .. }
                    | AdmissionFault::NoSuchSpace { .. }
                    | AdmissionFault::NotShown { .. } => 1,
                },
            },
            Self::NoGesture
            | Self::GestureInFlight
            | Self::WrongGesture
            | Self::NothingToDo { .. } => 2,
        }
    }

    /// **Whether this refuses a move or a release for want of a drag**: it
    /// follows a press that was refused, or a drag that was let go of.
    pub(crate) fn is_of_no_drag(&self) -> bool {
        matches!(
            self,
            Self::NoGesture | Self::Display(DisplayFault::NoFreeMove)
        )
    }

    /// The refusal a frame should show, given the one it already has.
    ///
    /// Strictly better wins; ties keep the incumbent, so within one
    /// rank the FIRST refusal of a frame is the one displayed — it is
    /// the one that describes what the user's action ran into, and
    /// everything after it is downstream of that.
    pub fn preferred(shown: Option<Self>, next: Self) -> Option<Self> {
        match shown {
            Some(shown) if shown.rank() <= next.rank() => Some(shown),
            _ => Some(next),
        }
    }

    /// **The self-instance rule and its refusal, in one place**:
    /// `Some` exactly when `id` is the open document `open`.
    ///
    /// Both consumers of the rule call this — the op, which refuses,
    /// and the catalogue, which marks the entry it cannot offer — so
    /// the predicate has one home and the chrome's disabled reason is
    /// the same value the click would have been answered with.
    pub fn self_instance(open: DocumentId, id: DocumentId) -> Option<Self> {
        (open == id).then_some(Self::SelfInstance { id })
    }

    /// **The nothing-to-step answer, ahead of the move**: `Some`
    /// exactly when the history has no state to move to in
    /// `direction`.
    ///
    /// This is the CHROME's door. `DocSession::step` does not call it
    /// and must not: a door reports what its own attempt found, so it
    /// moves and refuses on the `None` the move itself answers with,
    /// which is the only reading that cannot go stale between the ask
    /// and the act. What this composes is the same refusal VALUE, for
    /// the toolbar's Undo and Redo buttons, which have to decide
    /// whether to offer the move BEFORE it is attempted and owe the
    /// reader the sentence the attempt would have given.
    ///
    /// Those two buttons and their keys are all that push
    /// [`super::SessionOp::Undo`] or [`super::SessionOp::Redo`], unless
    /// an open editor takes the undo first
    /// (`ViewerApp::nothing_to_step`). While this is `Some` the button is
    /// disabled and says the sentence in its tooltip, and the key says it
    /// on the status line.
    pub fn nothing_to_step(history: &History, direction: Step) -> Option<Self> {
        let available = match direction {
            Step::Undo => history.can_undo(),
            Step::Redo => history.can_redo(),
        };
        (!available).then_some(Self::NothingToDo { direction })
    }

    /// **The new-document name rule, and its one home**: the name a
    /// [`super::SessionOp::NewDocument`] is built from, or the refusal
    /// a blank one, or one that is not one file's name
    /// ([`FileNameFault`]), is answered with.
    ///
    /// Both consumers call this — `DocSession::new_document`, which
    /// refuses, and the New-document form's Create button, which
    /// disables and shows the words.
    ///
    /// It hands back the trimmed name, which the door keeps as the
    /// document's name until it is saved.
    ///
    /// The name says `new_document` and not `name`: a blank
    /// *variable* name is a different question with a different
    /// answer — no door refuses one at all
    /// (`work/edit/no-door-refuses-a-blank-parameter-name`) — and a
    /// general name here would be an inviting wrong door for it.
    pub fn new_document_name(typed: &str) -> Result<FileName, Self> {
        let name = typed.trim();
        if name.is_empty() {
            Err(Self::EmptyName)
        } else if let Some(fault) = FileNameFault::of(name) {
            Err(Self::NotAFileName(fault))
        } else {
            Ok(FileName(name.to_owned()))
        }
    }

    /// **The fixed-kind rule's answer, ahead of the edit** (VARIABLES
    /// VR3): `Some` exactly when `offered` is not the dimension `var`
    /// was declared with, and then it is the refusal `DocEdit::DefineVar`
    /// answers a definition of that dimension with
    /// ([`EditError::VarKindFixed`]). `None` also where `doc` holds no
    /// `var`, which has no kind to keep.
    ///
    /// No door changes a variable's dimension: the variables list's
    /// dimension picker draws every other dimension disabled, with this
    /// as its reason.
    pub fn kind_fixed(doc: &Doc<ProfileProgram>, var: VarId, offered: Dimension) -> Option<Self> {
        let kind = doc.var(var)?.kind();
        let offered = VarKind::from(offered);
        (kind != offered).then(|| {
            Self::Edit(Box::new(EditError::VarKindFixed {
                var: doc.spoken_var(var),
                kind,
                offered,
            }))
        })
    }

    /// **The affordance sentence, and its one home**, each variable a
    /// mention said by `by`.
    ///
    /// G4 ratifies the behaviour — "Dragging an expression-driven
    /// dimension refuses, with an affordance offering to edit the
    /// expression" — and decides no wording; the sentence is this
    /// layer's. It is composed once and **every surface that shows it
    /// calls this**, through the `Display` of a
    /// [`Refusal::DrivenByExpression`] the surface is holding. Two
    /// independently-built copies is how two surfaces come to say
    /// different things about one refusal.
    ///
    /// The current value is spelled as the slot's field spells it
    /// ([`props::computed_text`], in the working `notation` and
    /// carrying its symbol), so the two never show one number two ways.
    #[must_use]
    pub fn affordance_said(
        variables: &[SpokenVar],
        dimension: Dimension,
        current: Option<SlotValue>,
        notation: Notation,
        by: Speaker<'_>,
    ) -> Sentence {
        let over = if variables.is_empty() {
            Sentence::from("an expression")
        } else {
            let names = variables
                .iter()
                .map(|var| pncad::document::sentence!(by.var(var)));
            pncad::document::sentence!("an expression over ", Sentence::joined(names, ", "))
        };
        match current {
            Some(value) => {
                let currently = props::computed_text(dimension, value.as_f64(), notation);
                pncad::document::sentence!(
                    "driven by ",
                    over,
                    format_args!(
                        " (currently {currently}) — edit the expression, or type a number over it"
                    )
                )
            }
            None => pncad::document::sentence!(
                "driven by ",
                over,
                " — edit the expression, or type a number over it"
            ),
        }
    }

    /// The already-declared sentence, and its one home: the add-
    /// variable form's notice BEFORE the click, which offers the
    /// standing variable's row in place of the Create button. A click
    /// that reaches the door anyway is refused by the declare itself
    /// (`EditError::VarNameTaken`, through [`Refusal::Edit`]); the
    /// notice is an offer the form makes from the document it reads,
    /// with the standing declaration's dimension, which the door's
    /// refusal does not carry.
    ///
    /// The dimension is named through its OWN `Display`, which is the
    /// one home of the dimension-in-prose rule (`Dimension`'s impl in
    /// editor-core): a dimension is a quantity KIND, so a sentence a
    /// person reads says the common noun and never the variant
    /// identifier.
    pub fn exists_wording(name: &VarName, dimension: Dimension) -> String {
        format!(
            "variable {} already exists ({dimension}) — edit it instead?",
            name.as_str()
        )
    }

    /// The not-declared fact, and its one home. The status line
    /// renders it through [`Refusal::NoSuchVariable`], which adds the
    /// recourse; the properties pane shows it bare, as the verdict on a
    /// variable selection that no longer denotes — one composition,
    /// so the pane describing the selection and the refusal answering
    /// a drag on it say the fact in the same words.
    ///
    /// The recourse is the refusal's half alone: it instructs an
    /// attempt, and the pane is describing a selection, not answering
    /// one.
    pub fn undeclared_wording(var: &SpokenVar) -> String {
        // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its spelling with no
        // document (a pane says it through `Refusal::said` by its document); `undeclared_wording`,
        // whose variable is a mention already spoken; and `WorkspaceError`'s labelled sentence,
        // which has no sentence of its own yet
        // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
        crate::nodes::said(&Self::undeclared_said(var, Speaker::TAG))
    }

    /// [`Refusal::undeclared_wording`] as a sentence, the variable a
    /// mention said by `by`.
    #[must_use]
    pub fn undeclared_said(var: &SpokenVar, by: Speaker<'_>) -> Sentence {
        // A named variable is called a variable before its name; an
        // unnamed one's mention says what it is itself.
        let noun = if var.name().is_some() {
            "variable "
        } else {
            ""
        };
        pncad::document::sentence!(noun, by.var(var), " is not in this document")
    }

    /// The create-offer sentence, and its one home — shown over the
    /// add-variable form when an expression refused on this name.
    pub fn offer_wording(name: &VarName) -> String {
        format!("create variable {}?", name.as_str())
    }
}

impl Refusal {
    /// **Its sentence**, each node and variable it names a mention said
    /// by `by`, ended at the door `at` reads it (`recourse::Ended`), or
    /// its payload alone where `at` is `None`. `by` is the document the
    /// refusal was raised in, which a reader links its mentions in
    /// (`frame::refusal_message`); [`Speaker::TAG`] says them in no
    /// document, which is how its `Display` reads.
    #[must_use]
    pub fn said(
        &self,
        by: Speaker<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> Sentence {
        let mut out = Sentence::new();
        self.write(&mut out, by, at);
        out
    }

    /// **Its sentence where a control is withheld over it**, before any
    /// press: [`Self::said`] without the frame of an edit made, since
    /// none was, and for a pick of the wrong kind what to pick in its
    /// place.
    #[must_use]
    pub fn withheld_said(&self, by: Speaker<'_>) -> Sentence {
        let mut out = match self {
            Self::Edit(error) => return pncad::document::sentence!(Said(&**error, by)),
            _ => self.said(by, None),
        };
        if let Self::WrongNodeKind {
            wanted, each: None, ..
        } = self
        {
            out.append(format!("; pick {}", wanted.name()).into());
        }
        out
    }

    /// `edit`'s own words, in this layer's frame: an edit's refusal, or
    /// what a surface leaves of it.
    pub(crate) fn edit_said(edit: &impl pncad::document::Say, by: Speaker<'_>) -> Sentence {
        pncad::document::sentence!("the edit was refused: ", Said(edit, by))
    }

    /// This refusal's text ended at the door `at` reads it
    /// (`recourse::Ended`); its `Display` is the payload alone.
    #[must_use]
    pub fn render(&self, at: impl Into<pncad::geom_brep::recourse::ReadAt>) -> String {
        // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its spelling with no
        // document (a pane says it through `Refusal::said` by its document); `undeclared_wording`,
        // whose variable is a mention already spoken; and `WorkspaceError`'s labelled sentence,
        // which has no sentence of its own yet
        // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
        crate::nodes::said(&self.said(Speaker::TAG, Some(at.into())))
    }

    /// Writes each arm through its payload's OWN words wherever the
    /// payload has them — the same rule a node's status
    /// follow: the layer that raised the failure names it. A payload
    /// that is said (`EditError`, `MateFault`, `RangeRefusal`) is
    /// written as a sentence by `by`, and a staged one (`PersistError`
    /// inside [`DocIoError`], `WorkspaceError`) as its labelled
    /// sentence, so their mentions stay mentions. A payload with words
    /// alone (`DimensionError`, `ParseError`, an OS read error, and the
    /// viewer's own faults, filed to be said) is spelled before the
    /// sentence is written.
    ///
    /// One exception, stated rather than hidden: the affordance arm's
    /// wording is this layer's own sentence, so it is
    /// composed here (and here only — [`Refusal::affordance_said`] is
    /// its single home).
    fn write(
        &self,
        out: &mut Sentence,
        by: Speaker<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) {
        let node = |node: &SpokenNode| by.mention(node);
        let var = |var: &SpokenVar| by.var(var);
        let each = |nodes: &[SpokenNode]| {
            Sentence::joined(
                nodes
                    .iter()
                    .map(|at| pncad::document::sentence!(by.mention(at))),
                " and ",
            )
        };
        let space = |space: &Stands| space.sentence().clone();
        let _ = match self {
            Self::DrivenByExpression {
                dimension,
                variables,
                current,
                notation,
                ..
            } => say!(
                out,
                Self::affordance_said(variables, *dimension, *current, *notation, by)
            ),
            Self::NoSuchSlot { node: held, called } => {
                say!(out, node(held), format_args!(" has no {called} slot"))
            }
            Self::NoSuchVariable(id) => say!(
                out,
                Self::undeclared_said(&SpokenVar::new(*id, None), by),
                format_args!(" — {UNKNOWN_VAR_RECOURSE}")
            ),
            Self::ConstantRefused { var: held, source } => say!(
                out,
                "the value typed for ",
                var(held),
                " does not evaluate: ",
                Said(source, by)
            ),
            Self::NotOffered(held) => say!(
                out,
                var(held),
                " is no longer offered here — type the value again to be offered \
                 the variables equal to it"
            ),
            Self::OfferIsNamed(held) => say!(
                out,
                var(held),
                " already has a name, and the slot shares it by that name — accept \
                 the offer without giving it another"
            ),
            Self::EmptyName => say!(out, "a new document needs a name"),
            Self::NotAFileName(fault) => say!(out, format_args!("{fault}")),
            Self::WrongNodeKind {
                node: held,
                wanted,
                each: None,
            } => say!(
                out,
                node(held),
                format_args!(" is not {} in this document", wanted.name())
            ),
            Self::WrongNodeKind {
                node: held,
                wanted,
                each: Some(_),
            } => say!(
                out,
                node(held),
                format_args!(
                    " is a family, not {}: \"{}\" writes this once per member, in a binder \
                     over the family's keys",
                    wanted.name(),
                    crate::recourse::EACH_MEMBER
                )
            ),
            Self::PickedMember { node: held } => say!(
                out,
                node(held),
                " is a family, and a selection reads one body: pick on one drawn member \
                 of it, once the document has landed"
            ),
            Self::NothingOpened { node: held } => say!(
                out,
                node(held),
                " opens no face, so none of its walls ends beside one: open a face first"
            ),
            Self::SeveralBodies { node: held } => say!(
                out,
                node(held),
                " is several bodies, one for each copy, and this takes one body: unite \
                 them into one body first"
            ),
            Self::NotABodyRead { read } => match &**read {
                Operand::Name(name) => say!(
                    out,
                    format_args!("no variable is named {name} in this document")
                ),
                _ => say!(
                    out,
                    "a selection names cells of a body, not the body: a body seat reads a node \
                     or one of its outputs"
                ),
            },
            // The frame is layer 3's and the sentence is the door's.
            // Nothing is doubled: `EditError`'s arms state the problem
            // and carry no category prefix of their own, so this reads
            // as one sentence rather than as two openings.
            Self::StepClear(fault) => {
                let text = pncad::geom_brep::recourse::read_at(fault, at).to_string();
                say!(out, text)
            }
            Self::Frame(fault) => {
                let text = fault.to_string();
                say!(out, text)
            }
            Self::Edit(error) => say!(out, Self::edit_said(&**error, by)),
            Self::Dimension(error) => {
                let text = error.to_string();
                say!(out, text)
            }
            Self::EntryReadsNoVariable { name, text } => {
                let said = format!(
                    "“{text}” reads no variable, so {name} is not declared for it — type a text \
                     that reads {name}, or declare {name} on its own"
                );
                say!(out, said)
            }
            Self::Parse(error) => {
                let text = core::fmt::from_fn(|f| parse_said(f, error)).to_string();
                say!(out, text)
            }
            Self::NoGesture => say!(out, "no drag is in progress"),
            Self::GestureInFlight => say!(
                out,
                format_args!("a drag is still open: {CANCEL_DRAG}, in the toolbar, abandons it")
            ),
            Self::WrongGesture => say!(out, "that is not the drag in progress"),
            Self::Io(error) => match &**error {
                DocIoError::Persist { said, .. } => say!(out, said),
                DocIoError::Read { .. } => {
                    let text = error.to_string();
                    say!(out, text)
                }
                DocIoError::History(error) => {
                    say!(
                        out,
                        // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its
                        // spelling with no document (a pane says it through `Refusal::said` by its
                        // document); `undeclared_wording`, whose variable is a mention already
                        // spoken; and `WorkspaceError`'s labelled sentence, which has no sentence
                        // of its own yet
                        // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
                        pncad::document::Labelled(&**error, pncad::document::Labels::Kept)
                    )
                }
            },
            Self::NothingToDo { direction } => {
                say!(out, format_args!("nothing to {}", direction.verb()))
            }
            Self::Display(fault) => {
                let text = pncad::geom_brep::recourse::read_at(fault, at).to_string();
                say!(out, text)
            }
            Self::SlotUnit(fault) => {
                let text = fault.to_string();
                say!(out, text)
            }
            Self::Range(refusal) => say!(out, Said(&**refusal, by)),
            Self::NoDocumentDirectory(folders) => {
                let text = no_document_directory(*folders);
                say!(out, text)
            }
            Self::Workspace(error) => say!(
                out,
                // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its spelling with
                // no document (a pane says it through `Refusal::said` by its document);
                // `undeclared_wording`, whose variable is a mention already spoken; and
                // `WorkspaceError`'s labelled sentence, which has no sentence of its own yet
                // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
                pncad::document::Labelled(&**error, pncad::document::Labels::Kept)
            ),
            Self::SaveNotHeld { error, off_pin, .. } => say!(
                out,
                // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its spelling with
                // no document (a pane says it through `Refusal::said` by its document);
                // `undeclared_wording`, whose variable is a mention already spoken; and
                // `WorkspaceError`'s labelled sentence, which has no sentence of its own yet
                // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
                pncad::document::Labelled(&**error, pncad::document::Labels::Stripped),
                if *off_pin {
                    "; the evaluation holds that part, but its document no longer writes as that \
                     version"
                } else {
                    ""
                },
                format_args!(
                    ". {}",
                    pncad::document::Recourse(pncad::workspace::SAVE_NOT_HELD_RECOURSE)
                )
            ),
            Self::PartHasNoProduct { file } => say!(
                out,
                format_args!("{file} has no product: open it and add a body to its product")
            ),
            Self::SelfInstance { id } => say!(
                out,
                format_args!(
                    "document {id} is the open document — a document cannot be an instance of \
                     itself; pick another part"
                )
            ),
            Self::BundleStale { node: held } => say!(
                out,
                "the bundle of ",
                node(held),
                " changed since the editor loaded it; the editor's draft was not written — \
                 the editor now shows the bundle as it is"
            ),
            Self::PlaceOnACopy { copy } => say!(
                out,
                node(copy),
                " is a copy; move it by its own placement in the placement editor, not \
                 by a copy of it"
            ),
            Self::SeveralSources { body, sources } => say!(
                out,
                var(body),
                format_args!(" is placed through {} sources (", sources.len()),
                Sentence::joined(
                    sources
                        .iter()
                        .map(|source| pncad::document::sentence!(var(source))),
                    ", "
                ),
                "); place one of them, and the new copy shares it"
            ),
            Self::TargetHeld {
                copy,
                space: from,
                reading,
                button,
                into,
                ..
            } => say!(
                out,
                node(copy),
                format_args!(
                    " has {reading} {} of its own reading ",
                    if *reading == 1 {
                        "constraint"
                    } else {
                        "constraints"
                    }
                ),
                space(from),
                ", the space this would move it out of; its placement editor opens with the \
                 target set to ",
                into.as_ref()
                    .map_or_else(|| Sentence::from("a new space"), |into| space(into)),
                format_args!(": re-pick the marked rows, or press \"{button}\"")
            ),
            Self::ListedInOperand { held, list, why } => match why {
                Listed::Built(built) => say!(
                    out,
                    node(held),
                    " is in ",
                    node(list),
                    ", where the result would take its place, so it cannot be combined with ",
                    node(built),
                    ", which is built from ",
                    node(list)
                ),
                Listed::Cuts => say!(
                    out,
                    node(list),
                    " holds ",
                    node(held),
                    ", so cutting by it would leave nothing"
                ),
                Listed::Shapes(cut) => say!(
                    out,
                    node(held),
                    ", in ",
                    node(list),
                    ", shapes ",
                    node(cut),
                    ", which would change without it"
                ),
                Listed::ShapesItself(cut) => say!(
                    out,
                    "The result would stand in ",
                    node(list),
                    ", which shapes ",
                    node(cut),
                    ", and so shape ",
                    node(held),
                    ", which it is made of"
                ),
                Listed::ReadBy { reader, out: step } => {
                    let step = if *step {
                        pncad::document::sentence!(
                            ": take ",
                            node(held),
                            " out of the product first"
                        )
                    } else {
                        Sentence::default()
                    };
                    say!(
                        out,
                        node(reader),
                        " reads ",
                        node(list),
                        ", and would lose ",
                        node(held),
                        " with it",
                        step
                    )
                }
                Listed::ReadByTheProduct => say!(
                    out,
                    "The product reads ",
                    node(list),
                    ", and would lose ",
                    node(held),
                    " with it"
                ),
                Listed::CutAway => say!(
                    out,
                    "Cutting every body in ",
                    node(list),
                    " away would leave nothing"
                ),
                Listed::Emptied => say!(
                    out,
                    "Every body in ",
                    node(list),
                    " is picked beside it: pick ",
                    node(list),
                    " alone, or the bodies alone"
                ),
            },
            Self::OperandInAnotherSpace {
                operand,
                space: from,
                into,
            } => say!(
                out,
                node(operand),
                " stands in ",
                space(from),
                ", and this combine is in ",
                space(into),
                "; it is placed or moved there only by a commit that names it"
            ),
            Self::SpaceStillRead {
                copy,
                reader: StillReads::Product { built: None },
                ..
            } => say!(
                out,
                node(copy),
                " is in the product, which holds only bodies in the world"
            ),
            Self::SpaceStillRead {
                copy,
                reader: StillReads::Product { built: Some(built) },
                ..
            } => say!(
                out,
                node(built),
                " is in the product and is made from ",
                node(copy),
                ", and the product holds only bodies in the world"
            ),
            Self::SpaceStillRead {
                copy,
                into,
                reader: StillReads::Node(reader),
                placement: None,
            } => say!(
                out,
                node(reader),
                " reads ",
                node(copy),
                " in the space it stands in, and would read this combine in its place, in ",
                space(into)
            ),
            Self::SpaceStillRead {
                copy,
                into,
                reader: StillReads::Node(reader),
                placement: Some(_),
            } => say!(
                out,
                node(reader),
                " reads ",
                node(copy),
                " in the space it stands in, which moving it into ",
                space(into),
                " would break; move it by its own \"into\" row and re-point what reads it"
            ),
            Self::DrawnElsewhere { operand, home, .. } => say!(
                out,
                "a free move draws ",
                node(operand),
                " and ",
                node(home),
                " apart from where the document has them, so ",
                node(operand),
                " would jump; place it where it should stand, or take the free move back, first"
            ),
            Self::Unspliced { node: held, fault } => match fault {
                editor_core::continuation::SpliceFault::MemberAtSeat { .. } => say!(
                    out,
                    "deleting this would hand ",
                    node(held),
                    " one member of a family at a seat that reads a body or a family whole; \
                     delete or re-point ",
                    node(held),
                    " first"
                ),
                editor_core::continuation::SpliceFault::MemberAtProduct => say!(
                    out,
                    "deleting ",
                    node(held),
                    " would hand the product one member of a family, and the product reads a \
                     whole body: press “",
                    crate::group::TAKE_OUT_OF_THE_PRODUCT,
                    "” first"
                ),
                editor_core::continuation::SpliceFault::MemberOfAMember { .. } => say!(
                    out,
                    "deleting this would hand a reader of one member of ",
                    node(held),
                    " a member of a member, which no read spells; delete that reader first"
                ),
                editor_core::continuation::SpliceFault::ContinuationCycle { .. } => say!(
                    out,
                    "the delete's continuations came back to ",
                    node(held),
                    ", which an acyclic recipe cannot do; nothing was deleted"
                ),
            },
            Self::SourceIsNamed { source } => say!(
                out,
                var(source),
                " is named already, so the copy shares it by that name; place it \
                 without a name, and rename it on its own row"
            ),
            Self::ValueNotRemoved { node: held } => say!(
                out,
                "a value of ",
                node(held),
                " sets a freedom its mates leave, and a freedom is always set; \
                 edit its number instead"
            ),
            Self::Draft(error) => {
                let text = error.to_string();
                say!(out, text)
            }
            Self::PlacementFails { fault: Some(fault) } => say!(
                out,
                "the copy would not stand: ",
                Said(&**fault, by),
                "; the editor's draft was not written"
            ),
            Self::PlacementFails { fault: None } => say!(
                out,
                "what the placement reads does not evaluate; the editor's draft was not written"
            ),
            Self::Stopped(stopped) => {
                say!(out, format_args!("this could not be tried: {stopped}"))
            }
            Self::NoSteps { node: held } => {
                say!(out, node(held), " is neither a profile nor a path")
            }
            Self::StepsEditStale { node: held } => say!(
                out,
                node(held),
                " changed since the editor loaded it; the editor's program was not \
                 written — the editor now shows its steps as they are"
            ),
            Self::StrandedPick { copy, pick } => say!(
                out,
                var(pick),
                " picks a piece of ",
                node(copy),
                ", and what would take ",
                node(copy),
                " over holds no pieces: a pick is never re-pointed, so the takeover would \
                 leave it naming a piece its copy no longer holds"
            ),
            Self::InTheProduct { copy } => say!(out, node(copy), " is in the product already"),
            Self::UsedUp(used) => {
                let listed = |mut said: Vec<Sentence>| match said.pop() {
                    Some(last) if !said.is_empty() => {
                        let rest = Sentence::joined(said, ", ");
                        pncad::document::sentence!(rest, " and ", last)
                    }
                    last => Sentence::joined(last, ""),
                };
                let is = |said: &[Sentence]| if said.len() == 1 { "is" } else { "are" };
                let members = |(var, keys): (VarId, &[Vec<u32>])| match keys {
                    [] => vec![by.body(var, &[])],
                    keys => keys.iter().map(|key| by.body(var, key)).collect(),
                };
                let made: Vec<Sentence> = (used.by.iter())
                    .flat_map(|(var, keys)| members((*var, keys)))
                    .collect();
                let mut said = Vec::new();
                if !made.is_empty() {
                    let of = members((used.family, &used.members));
                    let each = used.members.is_empty();
                    let of = match (each, made.len()) {
                        (true, 1) => {
                            pncad::document::sentence!("each member of ", listed(of), " is")
                        }
                        (true, _) => {
                            pncad::document::sentence!("the members of ", listed(of), " are")
                        }
                        (false, _) => {
                            let is = is(&of);
                            pncad::document::sentence!(listed(of), " ", is)
                        }
                    };
                    // A body that has one that is there too would have it there
                    // twice, so the members are to be added by themselves; and where
                    // one of those would be there twice too, there is no advice.
                    let add = match (used.doubles, made.len()) {
                        _ if used.stands => "",
                        (true, _) if used.members.len() == 1 => ": add that member by itself",
                        (true, _) => ": add those members by themselves",
                        (false, 1) => ": add that instead",
                        (false, _) => ": add those instead",
                    };
                    said.push(pncad::document::sentence!(
                        of,
                        " used by ",
                        listed(made),
                        ", which the product does not have",
                        add
                    ));
                }
                for (tool_of, keys) in &used.cut {
                    let cut = members((used.family, keys));
                    let is = is(&cut);
                    let add = if cut.len() == 1 {
                        "that member by itself"
                    } else {
                        "those members by themselves"
                    };
                    said.push(pncad::document::sentence!(
                        listed(cut),
                        " ",
                        is,
                        " cut away in ",
                        by.body(*tool_of, &[]),
                        ": add ",
                        add
                    ));
                }
                say!(out, Sentence::joined(said, "; "))
            }
            Self::NotInTheProduct { node: held } => {
                say!(out, node(held), " is not in the product")
            }
            Self::PieceRead { node: held, pick } => say!(
                out,
                var(pick),
                " picks ",
                node(held),
                " in the product's copy of it: re-pick or delete what reads that first, then \
                 try again"
            ),
            Self::GroupApart { copies } => say!(
                out,
                "these bodies are mated together, and the world holds ",
                each(copies),
                " apart: delete all but one of those placements, then add them again"
            ),
            Self::WhichCopy { copies } => say!(
                out,
                "these bodies are mated together, and the world holds one of them more than \
                 once, as ",
                each(copies),
                ": click the one they are to join, once it is in the product"
            ),
            Self::WhichBody { was, now } => say!(
                out,
                by.read(*was),
                " is now ",
                Sentence::joined(now.iter().map(|&now| by.read(now)), " and ",),
                ": click the one the bodies mated to it go with"
            ),
            Self::CopiesAnEarlierBody { copy, now } => say!(
                out,
                node(copy),
                " places the body ",
                node(now),
                " was made from: re-point it onto ",
                node(now),
                " in that body's Properties first"
            ),
            Self::NotBroughtIn { body } => say!(
                out,
                "no one press brings ",
                by.read(*body),
                " into the world: place it there with \"Place\", then add that copy"
            ),
            Self::NoValue { node: failed } => {
                say!(
                    out,
                    node(failed),
                    " failed to evaluate, so it has no body to add"
                )
            }
            Self::ClaimHeld { assertion } => {
                say!(out, node(assertion), " says this already")
            }
            Self::FaceLoop { profile, why } => match why {
                FaceLoopRefused::Held { loop_, of } => say!(
                    out,
                    node(profile),
                    format_args!(
                        " holds {} already, as loop {loop_}; nothing was added",
                        match of {
                            FaceLoopKind::Outline => "the outline of its face",
                            FaceLoopKind::Hole => "this hole of its face",
                        }
                    )
                ),
                FaceLoopRefused::NotOnTheFace => say!(
                    out,
                    "this edge is on no loop of the face that ",
                    node(profile),
                    " is drawn on; click an edge of that face"
                ),
                FaceLoopRefused::NotWorkedOut => say!(
                    out,
                    "the body this edge is on has not been worked out, so ",
                    node(profile),
                    " takes no loop of it yet"
                ),
                FaceLoopRefused::Unread(error) => say!(
                    out,
                    node(profile),
                    " takes no loop through this edge: ",
                    Said(error, by)
                ),
            },
        };
    }
}

/// Its payload alone, its mentions said in no document.
impl core::fmt::Display for Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — `Refusal`'s `Display` and `render`, its spelling with no
        // document (a pane says it through `Refusal::said` by its document); `undeclared_wording`,
        // whose variable is a mention already spoken; and `WorkspaceError`'s labelled sentence,
        // which has no sentence of its own yet
        // (`work/ux/a-nested-refusal-without-a-sentence-spells-its-ids.md`)
        f.write_str(&crate::nodes::said(&self.said(Speaker::TAG, None)))
    }
}

impl pncad::geom_brep::recourse::Ended for Refusal {
    fn ended(&self, at: pncad::geom_brep::recourse::ReadAt) -> String {
        self.render(at)
    }
}

impl core::error::Error for Refusal {}

impl From<WorkspaceError> for Refusal {
    fn from(error: WorkspaceError) -> Self {
        Self::Workspace(std::sync::Arc::new(error))
    }
}

/// **The choice a save that would give the document a second file
/// puts in front of the person** (DI4), drawn from
/// `SaveWouldDuplicateId`'s own payload: save over the file that
/// already holds this document, or save at the chosen name as a new
/// document. Dismissing it is the third answer and emits nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveChoice {
    existing: PathBuf,
    requested: PathBuf,
}

impl SaveChoice {
    /// The choice between saving over `existing`, the file that holds
    /// the document already, and saving at `requested` as a new one.
    pub(crate) fn new(existing: PathBuf, requested: PathBuf) -> Self {
        Self {
            existing,
            requested,
        }
    }

    /// The label of the control that saves over the existing file.
    pub fn over_label(&self) -> String {
        format!("Save over {}", file_name(&self.existing))
    }

    /// The label of the control that forks at the chosen name.
    pub fn fork_label(&self) -> String {
        format!("Save {} as a new document", file_name(&self.requested))
    }

    /// Saving over the file that holds this document already.
    pub fn over(&self) -> SessionOp {
        SessionOp::Save(self.existing.clone())
    }

    /// Saving at the chosen name as a new document.
    pub fn fork(&self) -> SessionOp {
        SessionOp::SaveAsNewDocument(self.requested.clone())
    }
}

/// **The choice a save whose file another writer saved since puts in
/// front of the person**, drawn from `HeadMoved`'s own payload: write
/// over what the file holds now, save the session's document as a new
/// document beside it, or reopen the file and drop the session's own
/// edits. Dismissing it is the fourth answer and emits nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadChoice {
    path: PathBuf,
}

impl HeadChoice {
    /// The choice over the file at `path`.
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Where the new document is saved: beside the file, its stem
    /// marked, so the file another writer saved is left as it is. A
    /// file already there holding another document refuses the fork
    /// (`SaveWouldReplaceDocument`), whose recourse is another name.
    fn fork_path(&self) -> PathBuf {
        let stem = self
            .path
            .file_stem()
            .map_or_else(|| "document".into(), |stem| stem.to_string_lossy());
        self.path
            .with_file_name(format!("{stem}-new.{}", pncad::workspace::DOC_EXTENSION))
    }

    /// The label of the control that writes over the file.
    pub fn overwrite_label(&self) -> String {
        format!("Overwrite {}", file_name(&self.path))
    }

    /// The label of the control that saves as a new document.
    pub fn fork_label(&self) -> String {
        format!("Save as a new document, {}", file_name(&self.fork_path()))
    }

    /// The label of the control that reopens the file.
    pub fn reopen_label(&self) -> String {
        format!("Reopen {}", file_name(&self.path))
    }

    /// **What keeps the session's changes**, as a question that says
    /// they would be lost says it: the save that is refused, and the
    /// controls it then offers.
    pub fn keeping(&self) -> String {
        format!(
            "Another writer has saved {} since: Save, then “{}” or “{}”, keeps them.",
            file_name(&self.path),
            self.overwrite_label(),
            self.fork_label(),
        )
    }

    /// Writing over whatever the file holds.
    pub fn overwrite(&self) -> SessionOp {
        SessionOp::Overwrite(self.path.clone())
    }

    /// Saving the session's document as a new document beside it.
    pub fn fork(&self) -> SessionOp {
        SessionOp::SaveAsNewDocument(self.fork_path())
    }

    /// Opening the file as it stands.
    pub fn reopen(&self) -> SessionOp {
        SessionOp::Open(self.path.clone())
    }
}

/// **The save-anyway control a save refused `NotHeld` offers**: the
/// same save door again, leaving the versions no store holds not held,
/// as they already are in the document. An explicit act; dismissing it
/// emits nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnywayChoice {
    act: crate::session::SaveAct,
    path: PathBuf,
}

impl AnywayChoice {
    /// The choice of saving anyway, by door `act`, at `path`.
    pub(crate) fn new(act: crate::session::SaveAct, path: PathBuf) -> Self {
        Self { act, path }
    }

    /// The label of the control.
    pub fn label(&self) -> String {
        format!(
            "Save {} anyway, leaving the missing versions not held",
            file_name(&self.path)
        )
    }

    /// Saving anyway.
    pub fn save_anyway(&self) -> SessionOp {
        SessionOp::SaveAnyway(self.act, self.path.clone())
    }
}

/// A path as a label names it: its file name, both files of a
/// [`SaveChoice`] being in one folder.
pub(crate) fn file_name(path: &Path) -> std::borrow::Cow<'_, str> {
    path.file_name()
        .map_or_else(|| path.to_string_lossy(), |name| name.to_string_lossy())
}

/// **Why a gesture's frame could not be made**: a pattern's picked
/// direction or axis.
#[derive(Debug, Clone)]
pub enum GestureFrameFault {
    /// The geometry picked for a pattern reads no direction where it
    /// stands, or, for a ring, no axis.
    NoHeading {
        /// The field, as the form names it.
        field: &'static str,
    },
}

impl core::fmt::Display for GestureFrameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoHeading { field } => write!(
                f,
                "the {field} picked reads none where it stands: pick a straight edge, a flat \
                 face for its normal or a round edge or face for its axis"
            ),
        }
    }
}

impl core::error::Error for GestureFrameFault {}
