//! **The typed operations on the session, and what one did**: the
//! crate's shared operation vocabulary.
//!
//! A VOCABULARY. [`SessionOp`] is a value the panels name and the
//! session performs, [`OpOutcome`] is the value it reports; neither
//! names the session, which is what lets a test name the same op a
//! widget does.
//!
//! [`SessionOp::permitted_during_value_gesture`] is the mid-gesture
//! policy as data — one match rather than a rule inferred from every
//! dispatch target.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::path::PathBuf;

use pncad::document::{
    Coord, Doc, DocEdit, DocumentId, Formula, FreeVar, Label, LoopEntry, LoopProgram, Maintenance,
    Mate, MateRef, Operand, ProfileProgram, RecipeNodeId, SlotId, StepId, VarId, VarKind, VarName,
};
use pncad::prelude::StableName;
use pncad::quantity::UnitDef;
use pncad::topo::{OpenFaces, Opening, OpeningMode};

use crate::display::PruneReport;
use crate::layout::LayoutReport;
use crate::props::SlotValue;
use crate::session::author::{PartSelectSpec, PatternRuleSpec};
use crate::session::range::RangeTarget;
use crate::session::refuse::Refusal;
use crate::session::select::{FaceSelection, Hovered, Selection};

/// **Which save door a [`SessionOp::SaveAnyway`] repeats.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveAct {
    /// [`SessionOp::Save`].
    Save,
    /// [`SessionOp::Overwrite`].
    Overwrite,
    /// [`SessionOp::SaveAsNewDocument`].
    NewDocument,
}

/// **The face a new datum is seated on**, by one mate of `kind`: its
/// plane on a flat face, its axis on a turned one.
#[derive(Clone, Debug, PartialEq)]
pub struct DatumSeat {
    /// What the mate reads of both sides.
    pub kind: VarKind,
    /// The face.
    pub face: FaceSelection,
}

/// One typed operation on the session.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionOp {
    /// Move the selection: a pick in the viewport or a click on a
    /// recipe graph box, which an open tool also takes as its pick
    /// (`tools::Tools::feed`).
    Select(Selection),
    /// **Move the selection to what a followed link names**: a mention
    /// in a sentence, a row's pointer at the row carrying its cause, a
    /// badge's named node. The session performs it as
    /// [`SessionOp::Select`]; it is navigation and never a pick, so no
    /// open tool takes it.
    Follow(Selection),
    /// Move the transient hover, or clear it with `None`.
    ///
    /// **Hover is layer-3 state and nothing else**: it never enters
    /// the document, never enters the history, and is not persisted.
    /// It is an operation rather than a field the chrome writes for
    /// the same reason every other move here is one (G1's
    /// operations-are-API rule) — a headless test hovers by naming
    /// this op.
    Hover(Option<Hovered>),
    /// Delete a recipe node **and every node downstream of it**, as
    /// one action and one undo.
    ///
    /// The panel's own door to `DocEdit::DeleteNode`, and the edit the
    /// survival semantics are exercised through: deleting the feature
    /// a selected face belongs to is the first of the three ways a
    /// selection's referent goes away.
    ///
    /// The cost is knowable before the click:
    /// [`super::DocSession::delete_affordance`] carries the same list the
    /// operation deletes. What it removes is the dependent CONE — a delete that
    /// reconnected consumers to the target's input instead (splice) is
    /// open as issue #1324.
    DeleteNode {
        /// The node to delete, with its dependents.
        node: RecipeNodeId,
    },
    /// **Take one mate out of its placement's bundle**, as the
    /// placement editor does: the mate struck out of the placement's
    /// draft (`PlacementEditor::edit_striking`) and the draft applied
    /// (`SessionOp::SetBundle`) — each freedom it frees measured where
    /// the copy stands, a loaded turn carried where the kernel states it
    /// the same rotation about the same line, so the copy stays where it
    /// stood. A value is
    /// refused (`Refusal::ValueNotRemoved`): a freedom is always set, and
    /// its only edit is its number. A constraint the bundle does not hold
    /// is refused as no mate of it.
    RemoveConstraint {
        /// The constraint: its placement and minted id.
        mate: MateRef,
    },
    /// Give `placement`'s copy a space of its own: a `new_space()`
    /// inserted and the placement re-targeted into it by the target edit
    /// ([`SessionOp::SetBundle`] with [`PlaceTarget::NewSpace`]), its
    /// values kept, as one action. The copy leaves the space it was
    /// placed into — the world's, the product's — and is drawn as a
    /// shown space of its own (DI5), which free-move moves and a mate
    /// places again. Where its own constraints read the space it leaves,
    /// the change is held: it refuses [`Refusal::TargetHeld`], and the
    /// chrome opens the placement editor on it with the target set to a
    /// new space.
    IntoOwnSpace {
        /// The placement: a `Place` or an instance.
        placement: RecipeNodeId,
    },
    /// Write a value into a node's slot: the slot reads a literal of
    /// it in the unit it is written in, whatever it read before, so a
    /// number written over an expression replaces the expression. Only a
    /// drag over an expression is refused ([`SessionOp::BeginGesture`]).
    SetSlot {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// The new value.
        value: SlotValue,
    },
    /// **`range?`**: start the certified search of one field — over
    /// which interval around its current value the document is PROVABLY
    /// the same build ([`super::DocSession::range`]).
    ///
    /// It runs on its own seam, off the frame, and its busy state is
    /// not [`super::DocSession::busy`]'s. It changes no document, commits
    /// nothing and enters no history. An edit, a value gesture or
    /// another `range?` stops the run and drops its reading; a request
    /// the kernel's admission refuses is refused here in its words
    /// ([`super::DocSession::range_refusal`]).
    ProveRange {
        /// The field to search.
        target: RangeTarget,
    },
    /// Change how a slot's literal is WRITTEN — its display unit —
    /// leaving the canonical value bit-identical.
    ///
    /// A separate door from [`SessionOp::SetSlot`] because the value
    /// and its notation are independent facts about a literal (D7 keeps
    /// the display unit out of expression identity entirely), and an
    /// operation that moved both could not move either alone.
    ///
    /// There is no "remember no unit" spelling, because there is no
    /// such state: every literal names its notation, and the canonical
    /// one is named by naming it (`m`, `rad`, or the dimensionless
    /// row).
    ///
    /// It is a document edit and enters the history like any other:
    /// the unit is stored in the document and persists, so changing it
    /// is a change to the document, not to the picture.
    ///
    /// Every slot it names moves together: one pick on a vector's row is
    /// one history action, and a refusal at any of them refuses it whole.
    SetSlotUnit {
        /// The node.
        node: RecipeNodeId,
        /// The slots: one, or a vector's written components.
        slots: Vec<SlotId>,
        /// The unit to write it in.
        unit: UnitDef,
    },
    /// Replace a slot's expression from source text, through the
    /// shipped `parse_formula` door. This is the affordance's editing
    /// half: a driven slot refuses a DRAG, never an expression.
    SetSlotExpression {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// The expression source.
        text: String,
    },
    /// **Negate what a slot reads** ([`crate::props::negated_text`]), as one text
    /// entered there: what it reads when this is carried out, so a value
    /// typed before the press that asks for it is the one negated.
    NegateSlot {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
    },
    /// **Accept a typed value's offer** (`DocSession::offered`): the
    /// slot reads the offered variable, by one `SetParam` (or
    /// `SetStructuralParam`) whose formula is the variable alone, so
    /// two slots share one variable from then on. An unnamed variable
    /// has one reader (VR2), so accepting one names it: `name` is
    /// written first, by a `RenameVar`, and the two edits are one
    /// action and one undo step. A variable not on offer at that slot
    /// is refused (`Refusal::NotOffered`), and a name for one that
    /// already has a name (`Refusal::OfferIsNamed`): accepting renames
    /// nothing.
    SetSlotVariable {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// The variable it reads from now on.
        var: VarId,
        /// The name the variable is shared under, for one that has none.
        name: Option<VarName>,
    },
    /// **Decline a typed value's offer**: the slot keeps the variable
    /// its typed value minted, distinct from every variable offered
    /// (D10: "declining the offer is what makes the two distinct").
    /// Changes no document and enters no history.
    DeclineOffer {
        /// The node.
        node: RecipeNodeId,
        /// The slot whose offer is declined.
        slot: SlotId,
    },
    /// Write a value into a document variable.
    SetVariable {
        /// The variable.
        var: VarId,
        /// The new value.
        value: SlotValue,
    },
    /// Change how a document variable's value is WRITTEN — its
    /// display unit — leaving the exact value alone.
    ///
    /// [`SessionOp::SetSlotUnit`]'s counterpart at the other kind of
    /// row, and a separate door from [`SessionOp::SetVariable`] for that
    /// one's reason: a variable's value and its notation are
    /// independent facts about the declaration, and an operation that
    /// moved both could not move either alone.
    ///
    /// There is no "remember no unit" spelling here either: a
    /// continuous declaration always names its notation, and the
    /// canonical one is named by naming it. A `Count` names none and
    /// refuses.
    SetVariableUnit {
        /// The variable.
        var: VarId,
        /// The unit to write it in.
        unit: UnitDef,
    },
    /// Write a document variable from the text a person typed into
    /// its value field — a number and, optionally, the notation to
    /// write it in.
    ///
    /// **The unit-bearing half of the panel's value field**, and the
    /// door that reads `50 mm`. A bare number needs no parse and takes
    /// [`SessionOp::SetVariable`] instead, the way a slot's bare number
    /// takes [`SessionOp::SetSlot`].
    ///
    /// The text is read by `editor_core::parse::parse_formula`, the one
    /// parser of a unit-bearing number this workspace has, and the
    /// value and its notation are committed as ONE action — one user
    /// action is one undo, and a document that took the value without
    /// the notation would be a half-applied edit nobody asked for.
    ///
    /// **Text that parses to anything but a number defines the
    /// variable** (`DocEdit::DefineVar`): `base_r * 2` makes it a
    /// defined variable, keeping its identity, and a number typed over
    /// a defined one makes it free again. Text that does not parse
    /// carries `parse_formula`'s own refusal, which names the token and
    /// its offset; a definition the door refuses (a cycle, a read the
    /// document does not answer) carries the door's.
    SetVariableText {
        /// The variable.
        var: VarId,
        /// What was typed.
        text: String,
    },
    /// Declare a NEW document variable — the panel's create
    /// affordance, committing exactly one `DocEdit::DeclareVar`.
    ///
    /// A taken name is the edit's to refuse
    /// (`EditError::VarNameTaken`, naming the holder), forwarded
    /// through [`Refusal::Edit`]: the declare never replaces, so a
    /// plus-shaped button cannot change a standing variable's kind
    /// under the expressions that read it. Writing a standing
    /// variable is [`SessionOp::SetVariable`]'s door.
    DeclareVar {
        /// The new variable's name.
        name: VarName,
        /// Its declared dimension and exact value.
        value: FreeVar,
    },
    /// **Declare the variable a typed text named, and enter the text**:
    /// what taking the offer of a refused entry's unknown name does, one
    /// action and one undo.
    ///
    /// Where the text at a slot is the name alone and the slot reads a
    /// value of its own, that value is named instead, exactly as the
    /// slot's `name…` door names it, and `value` is not read: the number,
    /// its unit and its tolerance are already the variable's.
    ///
    /// Refused as the declaration or the entry would be by itself, and
    /// where a variable's text reads no variable at all
    /// ([`Refusal::EntryReadsNoVariable`]), as it is then not the entry
    /// this one is declared for. A refusal writes nothing.
    DeclareInto {
        /// The new variable's name.
        name: VarName,
        /// Its declared dimension and exact value.
        value: FreeVar,
        /// The entry whose text reads it.
        entry: NamingEntry,
    },
    /// Rename a document variable, or clear its name — exactly one
    /// `DocEdit::RenameVar`.
    ///
    /// Only the name moves: the variable's id, and so every reader of
    /// it and every row keyed by it, stays. The refusals (an id the
    /// document does not hold, a taken name, the name it already has,
    /// clearing the name of a variable nothing reads) are the edit's,
    /// forwarded through [`Refusal::Edit`].
    RenameVar {
        /// The variable.
        var: VarId,
        /// Its new name, or `None` to clear it.
        name: Option<VarName>,
    },
    /// Delete a document variable — exactly one `DocEdit::DeleteVar`.
    ///
    /// Its readers are left reading an id the document no longer
    /// holds, and fail typed at evaluation. The refusals (an id the
    /// document does not hold, an anonymous variable) are the edit's,
    /// forwarded through [`Refusal::Edit`].
    DeleteVar {
        /// The variable.
        var: VarId,
    },
    /// Start a continuous gesture over a slot.
    BeginGesture {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
    },
    /// Start a continuous gesture over a DOCUMENT VARIABLE.
    ///
    /// The same preview/commit machinery as [`SessionOp::BeginGesture`]
    /// and deliberately a separate door rather than a widened one: the
    /// two targets are addressed differently (a node and a slot; a
    /// name) and collapsing them would put an `Option` in every arm.
    /// A variable is where the expression-driven affordance sends a
    /// user, so it is a dragged widget on a primary path and gets the
    /// gesture rule the ratified preview-vs-commit decision (G1) demands.
    BeginVariableGesture {
        /// The variable.
        var: VarId,
    },
    /// Move the in-flight SLOT gesture. Emits a preview edit against
    /// scratch state; commits nothing.
    ///
    /// **It names the slot it is dragging**, and is refused
    /// [`Refusal::WrongGesture`] when that is not the slot the open
    /// gesture was begun on. The subject of a driving operation is the
    /// field the user has hold of, never whichever gesture happens to
    /// be open: a second drag's [`SessionOp::BeginGesture`] is refused
    /// [`Refusal::GestureInFlight`], and this payload is what refuses
    /// its preview and its commit with it, so a drag that could not
    /// open cannot steer the one that did.
    PreviewGesture {
        /// The node whose slot the gesture is dragging.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// The value under the pointer.
        value: f64,
    },
    /// Release: commit exactly one edit carrying the slot gesture's
    /// last previewed value. Names its slot for
    /// [`SessionOp::PreviewGesture`]'s reason, and refuses the same
    /// way — the commit is the half of the pair that reaches the
    /// document.
    CommitGesture {
        /// The node whose slot the gesture is dragging.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
    },
    /// [`SessionOp::PreviewGesture`] for a DOCUMENT VARIABLE drag —
    /// the gesture [`SessionOp::BeginVariableGesture`] opens.
    ///
    /// A second door rather than one preview naming either target, for
    /// [`SessionOp::BeginVariableGesture`]'s own reason: the two targets
    /// are addressed differently, and an operation that names its
    /// gesture names it the way its begin did — one spelling per
    /// target, so a caller repeats the words it already wrote rather
    /// than translating them into a second vocabulary.
    PreviewVariableGesture {
        /// The variable the gesture is dragging.
        var: VarId,
        /// The value under the pointer.
        value: f64,
    },
    /// Release: commit exactly one edit carrying the variable
    /// gesture's last previewed value.
    CommitVariableGesture {
        /// The variable the gesture is dragging.
        var: VarId,
    },
    /// Abandon whichever value gesture is open, leaving the document
    /// untouched.
    ///
    /// **The one value-gesture operation that names no target, and
    /// deliberately.** It is the chrome's cancel door
    /// ([`super::DocSession::cancel_doors`]), whose subject is the
    /// session's state rather than a field: a drag whose field is no
    /// longer drawn is exactly what it exists to close, so a target it
    /// had to name would be one the caller can no longer read off the
    /// panel.
    ///
    /// The field emits it too, when `egui` aborts the drag on Escape
    /// ([`crate::widgets::drag_gesture_ops`]), and that emitter DOES
    /// know its field — it is the widget the drag was on. It names it
    /// no more than the door does, because the target would have to be
    /// an `Option` for the emitter that cannot have one, and an
    /// operation that names its gesture only sometimes cannot be
    /// refused for naming the wrong one.
    CancelGesture,
    /// Step the cursor toward the root.
    Undo,
    /// Step the cursor along the current branch.
    Redo,
    /// Cancel the evaluation in flight.
    CancelEvaluation,
    /// Stop the `range?` run in flight, keeping what it has proven.
    /// Nothing in flight is nothing to stop.
    StopRange,
    /// Re-read the document's folder, and ask for the current document
    /// to be evaluated again.
    ///
    /// The pair to [`SessionOp::CancelEvaluation`], and the only way
    /// back from a cancel: a canceled run leaves the picture older than
    /// the document with nothing running, and every other route to a
    /// re-submit goes through an edit or an undo, i.e. through changing
    /// the document to get it re-drawn. The memo makes the re-run of an
    /// unchanged document nearly free.
    ///
    /// The re-read is the session's read of its folder
    /// ([`crate::parts::StoreRead`]), which the Add part listing and each
    /// reference's standing are read off: a part saved since the last
    /// read is offered its accept here, while the memo, which is not
    /// gated on the store, keeps drawing the version the reference pins.
    Reevaluate,
    /// **Read the document's folder again** ([`crate::parts::StoreRead`]),
    /// evaluating nothing: the Add part listing and each reference's
    /// standing are read off the new read, so a part saved since the
    /// last one is offered its accept. It reaches every document of the
    /// folder ([`crate::parts::Reach::Folder`]), for the listing: opening
    /// the Add part chooser and its Rescan push it, and the open chooser
    /// pushes it again after a read that reached less.
    ReadFolder,
    /// Replace the session's document with a file's, and restore the
    /// display frames its saved layout holds ([`crate::layout`]); what
    /// of the layout does not restore is the outcome's
    /// [`OpOutcome::layout`], and refuses nothing.
    Open(PathBuf),
    /// **Replace the session's document with a file handed over by a
    /// browser** ([`crate::page`]): [`SessionOp::Open`] with no path
    /// behind it, so no folder's history and no saved layout is read,
    /// the document's parts have no folder to resolve in, and it is
    /// named after the file ([`crate::session::Backing::Named`]) where
    /// that is a name a document may have. What the file holds is
    /// checked exactly as [`SessionOp::Open`]'s is, and refused in the
    /// same words where it is read, before this operation
    /// ([`crate::docio::read_handed`]), the session left as it was.
    OpenHanded(crate::docio::HandedDocument),
    /// Write the committed document at a path, identity kept (DI4):
    /// through the store of the folder the file lands in, as the
    /// document's state (GQ3). Save and Save As… both push this. The committed
    /// display frames are kept beside the file, in its layout
    /// ([`crate::layout`]), never in it; a layout not written is the
    /// outcome's [`OpOutcome::layout`], and the save stands.
    ///
    /// That folder's scan decides the act before anything is written:
    /// a resave, a create at the chosen name, or a refusal. A folder
    /// that already holds this document under another name refuses
    /// `SaveWouldDuplicateId` ([`crate::recourse::offers`] reads the two
    /// ways on out of it), and a folder whose scan refuses gives that
    /// refusal; both arrive as [`Refusal::Workspace`].
    ///
    /// **A save-as MOVES the document seam**: the directory rule
    /// follows the file, so the session rebinds to the folder it saved
    /// into. **Every save carries every version the document pins into
    /// that folder's store**, copied from the session's own folder or
    /// from the parts the landed evaluation holds (each only where its
    /// bytes hash to the pin), so its instances resolve there as they
    /// did; a version none of them holds refuses the save `NotHeld`
    /// before anything is written, offering to save anyway
    /// ([`SessionOp::SaveAnyway`]), and where nothing else held it a
    /// session folder that does not scan refuses it with the scan's
    /// refusal.
    ///
    /// **A save names the head it replaces**: at the session's own file
    /// it replaces the version the session last read there (at open, or
    /// its own last save), and refuses `HeadMoved` when another writer
    /// saved the file since; [`crate::recourse::offers`] reads the three
    /// ways on out of that refusal. At any other path the file is the
    /// one the person chose, and whatever it holds is replaced.
    Save(PathBuf),
    /// **Save over whatever the file holds**: [`SessionOp::Save`] naming
    /// no head, the act a `HeadMoved` refusal offers as its overwrite.
    Overwrite(PathBuf),
    /// **Save as a new document** (DI4): the committed document under
    /// a fresh random id, written at the path through that folder's
    /// store, and the session's whole history re-identified under the
    /// new id as one operation, so no undo returns to the original's
    /// identity. The original's file is untouched, and inbound
    /// `DocRef`s keep naming it. Like [`SessionOp::Save`], the session
    /// is then backed by the path and its resolver follows the folder,
    /// and its layout is written beside the path under the new id.
    SaveAsNewDocument(PathBuf),
    /// **Save anyway**: the save door `act` names, at the path, with
    /// every pinned version no store holds left not held, as it already
    /// was in the document (`pncad::workspace::Missing::Keep`); every
    /// version something holds is carried as a save carries it. The act
    /// a save refused `NotHeld` offers ([`crate::session::AnywayChoice`]),
    /// never a save's default.
    SaveAnyway(SaveAct, PathBuf),
    /// Turn the toggle of the body `node` builds, or of the outline it
    /// draws, on or off (G3): a DISPLAY operation over what the toggle
    /// reads now — off drops what draws it, on draws a body the picture
    /// leaves out; the
    /// document and the recipe graph keep it either way, and nothing is
    /// persisted ([`crate::display::DisplayState::set_body_on`]).
    SetBodyOn {
        /// The node building the body.
        node: RecipeNodeId,
        /// On, or off.
        on: bool,
    },
    /// **Stand the picture before each of `nodes`, or again at the
    /// document's end** (none): a DISPLAY operation as [`SessionOp::SetBodyOn`]
    /// is ([`crate::display::DisplayState::set_before`]). The picture
    /// drawn and picked is then the one the document drew before
    /// them ([`crate::world::Picture::before`]): what they and their
    /// readers took over shown, their own drawings hidden. The re-pick
    /// tool stands it so while it is open on one of a node's reads, so
    /// a pick names what stands upstream of the node
    /// ([`crate::combine::RepickTool`]), and the placement editor before
    /// the groups that hide its copy ([`crate::tools::Tools::standing`]).
    /// Refused for a node the document does not hold.
    ShowBefore {
        /// The nodes; none for the document's end.
        nodes: std::collections::BTreeSet<RecipeNodeId>,
    },
    /// Hide or show a space, every body drawn in it: a DISPLAY operation
    /// as [`SessionOp::SetBodyOn`] is
    /// ([`crate::display::DisplayState::set_space_hidden`]).
    SetSpaceHidden {
        /// The space.
        space: VarId,
        /// Hidden, or shown again.
        hidden: bool,
    },
    /// Open a free-move probe gesture on the picture `node` is drawn in
    /// (G3's fit probe, DI5): the space its body or outline is in, or a
    /// free profile's own. Refused typed for a node in the world, and
    /// while no evaluation that answers the document has landed — a
    /// node with no value has no picture to move
    /// ([`crate::display::free_move_check`]).
    BeginFreeMove {
        /// The node whose drawing the probe is opened on.
        node: RecipeNodeId,
    },
    /// Stream the probe's display frame. Each preview REPLACES the
    /// last; nothing enters the document.
    ///
    /// **It names the node it is probing**, and is refused
    /// [`crate::display::DisplayFault::WrongFreeMove`] when that is
    /// not the node the open probe was begun on — the value
    /// gesture's rule ([`SessionOp::PreviewGesture`]) on the other
    /// drag, where the identity is one node rather than a target.
    ///
    /// **One node is the whole identity because the panel draws one
    /// probe per node**, which is the subject rule and not a coarser one: a
    /// slot has one drag and is named by a slot. The panel draws the
    /// probe as three millimetre boxes; mapped a triple per box they
    /// are three gestures over one probe, and this payload cannot
    /// separate them — both name the same node, so the second
    /// box's preview overwrites the first's frame and its commit lands
    /// it and CLOSES the probe the pointer is still holding. So the
    /// row is mapped once ([`crate::widgets::vec3_row_ops`]).
    ///
    /// **A second DRIVER naming the open probe is accepted, and that is
    /// what a target buys over a token.** The node's one probe is
    /// driven by whoever names it: a batch whose
    /// [`SessionOp::BeginFreeMove`] is refused still previews and still
    /// commits, into the probe its own payload names. That is the
    /// recovery for a probe whose field stopped being drawn — the
    /// selection moved off the node, which
    /// [`SessionOp::permitted_during_free_move`] allows — and a token
    /// minted per begin would refuse it. The value gesture spends its
    /// identity the same way; `crates/viewer/README.md`'s *A driving
    /// operation names its own gesture* carries both rows.
    PreviewFreeMove {
        /// The node being probed.
        node: RecipeNodeId,
        /// The display frame composed over what is drawn in its
        /// picture.
        frame: ProbeFrame,
    },
    /// Land the probe: the last previewed frame becomes its picture's
    /// committed display value. NO history holds it — the plan's undo
    /// note governs document state only. Names its node for
    /// [`SessionOp::PreviewFreeMove`]'s reason.
    CommitFreeMove {
        /// The node being probed.
        node: RecipeNodeId,
    },
    /// Abandon whichever probe is open, restoring the committed
    /// picture. Names no node, for [`SessionOp::CancelGesture`]'s
    /// reason: it is the other cancel door, and the other thing an
    /// Escape on the field emits.
    CancelFreeMove,
    /// **Add one mate to `placement`'s bundle**, as the placement
    /// editor does: the placement's draft loaded, `mate` a row as
    /// written, `values` typed, and the draft applied
    /// (`SessionOp::SetBundle`) — the values derived as the editor
    /// derives them. A mate is a constraint of one placement and reads
    /// its `to` in that placement's target: one whose `to` reads another
    /// space is refused by the door, naming both spaces. One history
    /// state and one undo; a bundle the door refuses records nothing.
    AddMate {
        /// The placement whose copy the mate places.
        placement: RecipeNodeId,
        /// The mate, `on` read off that copy.
        mate: Box<Mate<Formula>>,
        /// The freedoms it leaves that are set, each to its number.
        values: Vec<(Coord<Operand>, Formula)>,
    },
    /// **Place a body**: one placement of `body` into `target`, with
    /// no mate and every slide and spin at zero (`editor_core::stand`),
    /// and what read the body along a path the picture is seen through —
    /// a `⊔` operand, the product — re-pointed to it, in one action. One
    /// history state, one undo. The viewer's Place names the body's own
    /// space ([`SessionOp::place_where_it_stands`]), so the copy stands
    /// where the body is; the placement editor
    /// ([`crate::placement::PlacementEditor`]) then opens on the placement it
    /// made, and every mate is added there. A `body` that is itself a
    /// copy refuses [`Refusal::PlaceOnACopy`]: a copy is edited by its
    /// own placement.
    ///
    /// The placement reads its body through a source (VARIABLES VR4). A
    /// body no source reads gets an anonymous source of its own. A body
    /// one source reads is placed through it, so the placements share it:
    /// a named source as it is, an anonymous one named `name` in the same
    /// step, which a second reader needs (VR2) — without a name the door
    /// refuses `EditError::SharedVarNeedsName`. A body several sources read
    /// refuses [`Refusal::SeveralSources`], naming them: the person places
    /// one of them. A `body` that is a source is placed through it.
    Place {
        /// The body, as a seat reads it, or a source.
        body: Operand,
        /// The space the copy is placed into: a `Space` read.
        target: Operand,
        /// The name an anonymous source takes when this placement makes it
        /// shared; `None` otherwise.
        name: Option<VarName>,
    },
    /// **The placement editor's change**, committed live: `placement`
    /// re-targeted where `target` is not the target it holds (the target
    /// edit), then its bundle written whole (`DocEdit::SetConstraints`),
    /// each constraint the draft loaded under its own id. Refused
    /// [`Refusal::BundleStale`] where the placement no longer holds
    /// `base`, the target and bundle the draft was loaded from, refused
    /// by the door as the bundle's own, and refused
    /// [`Refusal::PlacementFails`] where its copy would not stand
    /// (`DocSession::bundle_door`) — a mate left reading the space a
    /// re-target leaves among them. Another read of the copy a
    /// re-target leaves in the old space is admitted and reported
    /// ([`Maintenance::StrandedSpace`]). One history state, one undo; a
    /// change equal to `base` records nothing.
    SetBundle {
        /// The placement.
        placement: RecipeNodeId,
        /// The target and the bundle the draft was loaded from, as
        /// authored.
        base: PlacementBase,
        /// The space the copy is placed into.
        target: PlaceTarget,
        /// The bundle, as authored, in order.
        constraints: Vec<pncad::document::Constraint<Formula>>,
    },
    /// **A body placed where the placement editor's draft needs it, and
    /// the draft written onto that copy**: one placement of `body` into
    /// `into` by the identity bundle, then `placement`'s target and bundle
    /// as [`Self::SetBundle`] writes them, a mate of it reading `copy`.
    /// Nothing else is written: what reads `body` reads it still, the
    /// product among them. One history state, one undo. `copy` is the id
    /// the document mints for the placement, which the same edits of the
    /// same document mint every time; where it would mint another, the
    /// document has moved, refused [`Refusal::BundleStale`]. Otherwise
    /// refused as [`Self::SetBundle`] is.
    PlaceAndSetBundle {
        /// The body, as a seat reads it.
        body: Operand,
        /// The space it is placed into.
        into: VarId,
        /// The placement this makes of it.
        copy: RecipeNodeId,
        /// The placement the draft is of.
        placement: RecipeNodeId,
        /// The target and the bundle the draft was loaded from, as
        /// authored.
        base: PlacementBase,
        /// The space `placement`'s copy is placed into.
        target: PlaceTarget,
        /// The bundle, as authored, in order.
        constraints: Vec<pncad::document::Constraint<Formula>>,
    },
    /// Replace the session's document with a fresh empty one (GAUTH-1's
    /// creation door zero) — the ONE creation op that is a
    /// session-state replacement rather than an `InsertNode`, because
    /// before it runs there is no document to insert into.
    ///
    /// The id is a fresh random one
    /// ([`pncad::workspace::random_document_id`]), never derived from
    /// the name, so two documents created under one name are two parts
    /// to every store. A blank name refuses [`Refusal::EmptyName`],
    /// and one that is not one file's name [`Refusal::NotAFileName`];
    /// an OS entropy source that refuses answers
    /// [`Refusal::Workspace`] carrying
    /// `WorkspaceError::RandomnessUnavailable`. Either refusal leaves
    /// the session as it was.
    ///
    /// Everything session-scoped is cleared: path, history, selection,
    /// hover, display state and the resolver (a fresh document has no
    /// backing file, so its instantiate nodes refuse with the shipped
    /// no-resolver semantics until it is saved). Refused mid-gesture
    /// by the table ([`SessionOp::permitted_during_value_gesture`]).
    NewDocument {
        /// The name typed at the New form. It decides no identity: the
        /// session keeps it ([`crate::session::Backing::Named`]) as the
        /// document's name until a save gives it a file.
        name: String,
    },
    /// Insert one profile node, drawn on its own plane — New profile's
    /// committed edit, with no loops.
    ///
    /// `loops` is DESCRIPTION order, nothing more: which loop is the
    /// outer boundary and which are holes is decided by the profile
    /// layer's containment forest at replay
    /// (`profile::structure`), never by list position — a list
    /// written holes-first describes the same profile. An empty list
    /// inserts the empty region, a profile with no loops. Every refusal
    /// is the edit door's own ([`Refusal::Edit`]), one rule for
    /// authored and hand-written programs alike (only a non-finite
    /// field refuses earlier, at the literal door); a degenerate loop
    /// or a non-nested pair is a value, admitted and refused at the
    /// profile's evaluation. A profile reads no frame: it stands in no
    /// space, and each construction that reads it lifts it into
    /// coordinates of its own. The picture draws it on its own, under a
    /// display frame of its own, the identity until it is free-moved
    /// (IDENTITY DI5).
    AddProfile {
        /// The loops and blocks, in description order.
        loops: Vec<LoopEntry<Formula>>,
    },
    /// **Insert one path** — New path's committed edit: a `Node::Path`
    /// whose one chain is `chain`, written in the steps a profile's loops
    /// are, and ending open. It reads nothing and is drawn on no frame:
    /// its numbers are read only against each other, and a sweep that
    /// reads it stands it on the sweep's profile. The picture draws it as
    /// it draws a free profile, and the same editor writes its steps
    /// ([`SessionOp::EditSteps`]).
    ///
    /// Whether the steps make a path yet is evaluation's to say, so a
    /// chain with no leg inserts, and is unfinished. A chain that is a
    /// whole loop's program refuses in the edit door's words
    /// ([`Refusal::Edit`]).
    AddPath {
        /// The chain's program.
        chain: LoopProgram<Formula>,
    },
    /// **A datum** (D10 `[placement.datums]`): a bare frame inserted into
    /// `space` at its origin, every value zero, which the placement
    /// editor then places (create, then edit). A plane or an axis is
    /// read off it through a role; which one the editor's first row
    /// reads is the tool's, not the document's.
    ///
    /// With a `seat`, the same step seats it: one press, one undo. A
    /// seat whose mate does not form or solve is left out, and the
    /// placement editor, which opens holding it, says why.
    AddDatum {
        /// The space it is placed into: where the selected body is
        /// drawn, or the world.
        space: VarId,
        /// The face it is seated on, where one is.
        seat: Option<Box<DatumSeat>>,
    },
    /// **An empty profile drawn on a datum's frame** (D10
    /// `[placement.datums]`): the profile-on-a-face form with a datum
    /// latched in place of a face, one `InsertNode` of a profile whose
    /// frame is the datum's, in the datum's space, which the profile
    /// editor fills. A node that is no datum is the insert door's to
    /// refuse, by kind.
    DrawOnDatum {
        /// The datum.
        datum: RecipeNodeId,
    },
    /// **A profile drawn on a face, tracing faces of its body** (D10
    /// `[placement]`; REFERENCES DM1; "Constructing a coincidence"):
    /// `chains` drawn on `face`'s chart at its nearest orientation, no
    /// spin and no slide, reading the traces of `traced`, by place
    /// (`Recording::draw_on_face`, the loops checked by
    /// [`pncad::trace::chain_loops`]). One `InsertNode`, in the face's
    /// body's space; with nothing traced and no chain, an empty profile
    /// the editor fills.
    ///
    /// What is proven: an extrude of a chain that leaves a traced wall's
    /// trace along its tangent (`OnTrace`, then `AlongTrace`), drawn on a
    /// cap of that wall's own extrude, is tangent to the wall by
    /// construction, and the coincidence door proves the union's row.
    ///
    /// An argument of the wrong dimension refuses [`Refusal::Edit`]. A
    /// face that is no plane, or a crossing the piece does not make,
    /// builds, and refuses at evaluation on the profile's badge.
    DrawOnFace {
        /// The face the profile is drawn on.
        face: FaceSelection,
        /// The faces the profile traces, by place.
        traced: Vec<FaceSelection>,
        /// The loops, in any order, in the document's vocabulary.
        chains: Vec<pncad::trace::Chain>,
    },
    /// **Write the profile editor's program over a committed profile's,
    /// or a path's** — the door each of its changes commits through. A
    /// `node` written in no steps ([`crate::sketch::steps_of`]) refuses
    /// [`Refusal::WrongNodeKind`] at the door.
    ///
    /// `loops` is the whole program as the editor holds it, lowered in
    /// the form's notation, and `ids` says which committed step each
    /// of its steps is: per loop, per step, the committed step's
    /// [`StepId`] it keeps, or `None` for a step the editor made. What
    /// reaches the history is ONE `DocEdit::SetProgram` — one action,
    /// one undo — whatever moved: numbers, steps inserted, removed or
    /// reordered, verbs, arc modes, targets, a split circle's count.
    /// Nothing at all reaches it when the program is the committed one
    /// with every step kept in place, so a draft that moved nothing
    /// costs no history entry.
    ///
    /// Every argument of a kept step that did not move is written as
    /// the document holds it, so only what moved takes the editor's
    /// notation. A kept step's argument the program writes anew is
    /// written as the program holds it, over an expression as over a
    /// literal, exactly as [`SessionOp::SetSlot`] writes a slot. The
    /// program itself, and `ids`' shape, are the edit door's to judge,
    /// and refuse in its words ([`Refusal::Edit`]).
    ///
    /// A name on a step the program does not keep, or on a kept step's
    /// piece it stops drawing, is stranded, and the door's report of it
    /// rides [`OpOutcome::maintenance`];
    /// [`crate::session::DocSession::edit_profile_report`] reads the
    /// same rows before the op is performed.
    ///
    /// `base` is the program the editor was loaded from. A document
    /// whose program is no longer that one (compared by value) refuses
    /// [`Refusal::StepsEditStale`]: the editor's program was an edit
    /// of one that is not there any more.
    EditSteps {
        /// The profile or path node.
        node: RecipeNodeId,
        /// The committed program the editor's program was loaded
        /// from, as written ([`crate::sketch::written_program`]).
        base: ProfileProgram<Formula>,
        /// The loops and blocks the editor holds, in description order.
        loops: Vec<LoopEntry<Formula>>,
        /// Per loop, per step: the committed step it keeps, or `None`
        /// for a new one (`DocEdit::SetProgram`'s `ids`).
        ids: Vec<Vec<Option<StepId>>>,
    },
    /// Insert one extrude of an existing profile node — what the
    /// extrude button commits. It lands unplaced, drawn in its own
    /// space. A `profile` that is not a
    /// `Node::Profile` in this document refuses
    /// [`Refusal::WrongNodeKind`] at the door.
    ///
    /// The extrude goes straight along the profile's own `z`, both its
    /// slides the constant `0`. The distance is a signed depth: the door
    /// inserts what it is given, and one that is zero refuses at
    /// evaluation.
    AddExtrude {
        /// The profile node extruded.
        profile: RecipeNodeId,
        /// The extrusion depth (`Length`).
        distance: Formula,
    },
    /// Insert one revolve of an existing profile node about a line in
    /// the profile's coordinates — what the revolve button
    /// commits. It lands unplaced, drawn in its own space, as an
    /// extrude does.
    /// A wrong-kind profile pick refuses [`Refusal::WrongNodeKind`] at
    /// the door.
    AddRevolve {
        /// The profile node revolved.
        profile: RecipeNodeId,
        /// The line it turns about: along a straight piece, or the
        /// profile's x or y axis moved.
        axis: pncad::document::Pose2Def<Formula>,
        /// The sweep angle (`Angle`); the chrome's default is a full
        /// turn.
        angle: Formula,
    },
    /// **Insert one solid tube** — what a New tube button commits: a
    /// `Node::Tube`, a ring torus or an elbow of one, reading no other
    /// node. It lands unplaced, drawn in its own space about its own
    /// `z` axis, as an extrude does, and is selected, so its Properties
    /// slot rows are where its numbers are written (create, then edit).
    ///
    /// The window's KIND is chosen here and nowhere after: no edit
    /// re-writes a `TubeWindow`, so a ring stays a ring and an elbow an
    /// elbow, its two angles slots like the radii. Nothing is checked
    /// at the door: a window that is reversed or reaches a full turn,
    /// and radii outside `R > r > 0`, are the tube's own refusals where
    /// it evaluates, on its badge.
    AddTube {
        /// The spine circle's radius (`Length`).
        major_radius: Formula,
        /// The traversed window: the full ring, or an arc between two
        /// angles (`Angle`).
        window: pncad::document::TubeWindow<Formula>,
        /// The cross-sectional radius (`Length`).
        minor_radius: Formula,
    },
    /// **Insert one hollow tube** — [`SessionOp::AddTube`]'s twin and
    /// what a New hollow tube button commits: a `Node::HollowTube`,
    /// whose `minor_radius` is the OUTER cross-sectional radius and
    /// whose wall is `wall` thick. A separate op for the reason the node
    /// is a separate kind: a solid tube and a hollow one are different
    /// artifacts, and hollowness is spelled by kind, never by an
    /// optional wall. Everything [`SessionOp::AddTube`] says about the
    /// landing, the selection and the window holds here unaltered, and
    /// the wall's verdicts (positive, a bore, a gap the stored radii
    /// keep) are the tube's own at evaluation.
    AddHollowTube {
        /// The spine circle's radius (`Length`).
        major_radius: Formula,
        /// The traversed window: the full ring (a torus shell), or an
        /// arc between two angles (`Angle`).
        window: pncad::document::TubeWindow<Formula>,
        /// The OUTER cross-sectional radius (`Length`).
        minor_radius: Formula,
        /// The wall thickness (`Length`).
        wall: Formula,
    },
    /// **Insert one loft through existing profiles** — the loft tool's
    /// one committed action: a `Node::Loft` skinning `first` and then
    /// each of `then` in skin order, each later section carried to its
    /// station by its moves (slides along and spins about the first
    /// section's own axes), at v degree `v_degree` (a `Count`). The
    /// insert door mints the section ids. It lands unplaced, drawn in
    /// its own space (the first section's coordinates), and is selected,
    /// so its stations' numbers and its degree are edited in its slot
    /// rows (create, then edit).
    ///
    /// A section that is no `Node::Profile` refuses
    /// [`Refusal::WrongNodeKind`] at the door. How many sections there
    /// are, whether the degree suits them and whether their loops
    /// correspond are the loft's own refusals where it evaluates.
    AddLoft {
        /// The first section's profile node.
        first: RecipeNodeId,
        /// Each later section's profile node and its station's moves,
        /// in skin order.
        then: Vec<(RecipeNodeId, Vec<pncad::document::StationMove<Formula>>)>,
        /// Which points of the sections join. The insert door mints the
        /// strut ids.
        matching: pncad::document::LoftMatch<Formula>,
        /// The v-direction interpolation degree (`Count`).
        v_degree: Formula,
    },
    /// **Insert one sweep of a profile along a path** — the sweep tool's
    /// one committed action: a `Node::Sweep` carrying `profile`, rigid,
    /// along `path`. The path starts at the profile's origin, square to
    /// its plane, and its left is the direction `heading` in that plane.
    /// It lands unplaced, drawn in the profile's own frame as an extrude
    /// is, and is selected, so its heading is edited in its slot row
    /// (create, then edit), and its path in the path's own editor.
    ///
    /// A `profile` that is no `Node::Profile`, or a `path` that is no
    /// `Node::Path`, refuses [`Refusal::WrongNodeKind`] at the door. A
    /// path that turns back on itself, and a section that is not wholly
    /// outside a corner's bend, are the sweep's own refusals where it
    /// evaluates (`NodeErrorKind::PathSweep`), on its badge.
    AddSweep {
        /// The profile node carried.
        profile: RecipeNodeId,
        /// The path node it is carried along.
        path: RecipeNodeId,
        /// Which way in the profile's plane the path's left points
        /// (`Angle`).
        heading: Formula,
    },
    /// **Insert one sweep of a section along a screw** — what a click on
    /// the line it climbs about commits: a `Node::Sweep` about the line, a
    /// `Node::Profile` beside it, as a spring's wire, or a `Node::Path`
    /// around it, as a threaded rod's outline. So how the section stands to
    /// its axis is its kind's, and nobody is asked. It lands unplaced,
    /// drawn in the section's own frame, and is selected, so its numbers
    /// are edited in its slot rows (create, then edit).
    ///
    /// A `section` that is neither, or no profile across the axis, refuses
    /// [`Refusal::WrongNodeKind`] at the door. A section that meets its
    /// axis, turns that meet each other and an outline that does not climb
    /// by `climb` are the sweep's own refusals where it evaluates
    /// (`NodeErrorKind::ScrewSweep`), on its badge.
    AddScrew {
        /// The profile or path node carried.
        section: RecipeNodeId,
        /// Its axis.
        about: ScrewAbout,
        /// How far it climbs along the axis a turn (`Length`), its sign the
        /// hand: positive is right-handed.
        climb: Formula,
        /// How many turns it makes, or how long it is.
        extent: pncad::document::ScrewExtent<Formula>,
    },
    /// Insert one boolean of existing bodies — the boolean tool's one
    /// committed action (GAUTH-4).
    ///
    /// **The spec is the node's shape** ([`super::BooleanSpec`]): a
    /// union or an intersect of a list of members, any count, or a
    /// subtraction of exactly two operands whose order is data — `from`
    /// is kept and `tool` removed. Any operand's non-body pick refuses
    /// [`Refusal::WrongNodeKind`] at this layer. A node listed twice is
    /// not refused: a repeated read glues, so it is a document like any
    /// other.
    ///
    /// **The result takes the operands' place where they were seen**
    /// (A10; Ev, PR 6353): the `⊔` operands and the product slot reading
    /// one of its operands, which one [`crate::lists::Plan`] says, read
    /// the boolean instead, and every other operand's `⊔` seats are
    /// dropped, in the same action. That takeover writes no placement: a
    /// combine of copies picked in the viewport reads the copies, which it hides
    /// by reading them; a combine of bodies picked as themselves offers
    /// to re-point the first's placements onto the result
    /// ([`SessionOp::RepointPlacements`]). A repeated operand counts
    /// once.
    ///
    /// **Operands in two spaces are related by a placement** (D10), and
    /// the op carries each one it writes ([`super::Relation`]), in the
    /// one action, into the space where the boolean stands: an operand
    /// nothing places is placed there by the identity bundle, and a copy or a family is moved
    /// there, its values as written. `relates` is what the pressing
    /// control names, so the door writes no other: an operand standing in
    /// another space that no relation carried brings in refuses
    /// [`Refusal::OperandInAnotherSpace`]; one carried that nothing needs
    /// (its operand is in the space already) writes nothing. A relation
    /// lands only where it leaves nothing owed: a moved placement's own
    /// constraint reading the space it leaves refuses
    /// [`Refusal::TargetHeld`], another reader of that space
    /// [`Refusal::SpaceStillRead`], and an operand a free move draws
    /// elsewhere [`Refusal::DrawnElsewhere`].
    /// [`super::DocSession::combine_offer`] answers the relations a spec
    /// needs, their words, and whether they land.
    ///
    /// An operand in no space (its own reads are in two) is read as it
    /// is, and the insert door refuses it.
    AddBoolean {
        /// The operation and its operands.
        spec: super::BooleanSpec,
        /// The placements written to bring its operands into the first
        /// one's space.
        relates: Vec<super::Relation>,
    },
    /// Insert one split of an existing body by a plane — the split
    /// tool's one committed action. A split defines two bodies, its
    /// `above` and `below` outputs, and a half is read by its port
    /// wherever a body seat takes one. What reads the target along a
    /// seen path (a `⊔` operand, the product slot) reads `above ⊔ below`
    /// instead, in the same action; no placement's source is written
    /// (Ev, PR 6353). Where placements read the target, `above ⊔ below`
    /// is written too: the one new body the split makes, as a fillet
    /// makes `fillet(B)`, which offers to re-point those placements onto
    /// it ([`SessionOp::RepointPlacements`]). Picked on a copy, the split
    /// reads that copy, so its halves stand where the copy stood. A `⊔` operand and the product
    /// slot are re-pointed alone, and nothing read through them is
    /// re-seated
    /// (`work/doors/a-takeover-re-points-a-union-operand-but-rebinds-no-mate-through-it.md`).
    ///
    /// The plane is any plane the document reads in the target's space
    /// ([`ToolPlane`]): a picked face's own, read where it was picked,
    /// or a plane read the caller writes. A target seat of the wrong kind refuses
    /// [`Refusal::WrongNodeKind`]; a plane read in another space refuses
    /// at the insert door (`EditError::SpaceMismatch`). Whether the
    /// face is planar, and which side is empty, are the split's own to
    /// say where it evaluates.
    AddSplit {
        /// The body split.
        target: Operand,
        /// The plane it is cut along.
        plane: ToolPlane,
    },
    /// **Mirror an existing body across a plane** — the mirror tool's
    /// one committed action. The plane is any plane the document reads
    /// in the body's space ([`ToolPlane`]), as the split's is: a picked
    /// face's own, read where it was picked — a pick on a copy is read
    /// on that copy, in the copy's space, where the mirrored body
    /// stands — or a plane read the caller writes.
    ///
    /// The body becomes the symmetric part: the image (`Node::Mirror`)
    /// and the union of the body and its image, in the body's space,
    /// what reads the body along a seen path (a `⊔` operand, the
    /// product) taken over by the union. Picked on a copy, the body is
    /// that copy, so the part stands where the copy stands and moves
    /// with the copy's placement; no placement's source is written (Ev,
    /// PR 6353). The made node is the image, the piece the gesture adds.
    ///
    /// A body seat of the wrong kind refuses [`Refusal::WrongNodeKind`];
    /// a plane read in another space — another construction's, or its
    /// image's — refuses at the insert door (`EditError::SpaceMismatch`).
    /// Whether a face is planar is the mirror's own refusal where it
    /// evaluates.
    AddMirror {
        /// The body reflected.
        body: Operand,
        /// The plane it is reflected across.
        plane: ToolPlane,
    },
    /// **A creation once per member of a family** (D10 `[repetition]`):
    /// the offer a seat for one body makes when it is handed a family
    /// and refuses it by kind ([`Refusal::WrongNodeKind`]'s `each`). It
    /// writes `{k in xs: op(xs[k])}`: the creation inside the binder the
    /// family is yielded from, its seat reading the member at the
    /// binder's own indices, and the binder yielding what it makes, so
    /// each member has its own result. No new index is declared: the
    /// binder ranges over the family's own keys. Nothing that reads the
    /// family is taken over. The made node is the creation's.
    ///
    /// A seat that reads no family a binder yields refuses
    /// [`Refusal::WrongNodeKind`], wanting a pattern.
    EachMember(crate::session::author::EachMember),
    /// **Add an assertion** — the assertion tool's one committed action:
    /// a recorded claim between two seats, each a body, a face picked in
    /// the picture, or a read written as given.
    ///
    /// A clearance claim is `clearance(a, b)` within its bounds
    /// (`Node::clearance`). A `Gap` or `Distance` claim is the measure
    /// node over the two seats and a `Node::Assertion` relating its
    /// output to the bound: the vocabulary `[assertions.quiet]` reads,
    /// so a holding `Gap = 0` over a coincidence's two cells quiets it.
    /// Either is one action and one undo. What a measure cannot read is
    /// the insert door's to refuse, in its own words; a bound is written
    /// as typed, and what is wrong with it is the evaluation's to say.
    ///
    /// **Built from values** ([`AssertedSeat`], [`AssertedClaim`]), so
    /// a caller that already holds the claim — a check's finding — can
    /// author it without the tool.
    AddAssertion {
        /// The first seat: a `Gap`'s outer, a `Distance`'s first.
        a: AssertedSeat,
        /// The second seat.
        b: AssertedSeat,
        /// What is claimed between them.
        claim: AssertedClaim,
    },
    /// **Author the assertion a check's finding carries**
    /// ([`pncad::document::Quieting`]): the kernel's own edits for it
    /// (`Quieting::record`), the measure and the assertion holding it to
    /// the claim's bound, as one action and one undo — a check's Commit offer
    /// ([`crate::recourse::Offer::Commit`]).
    ///
    /// **It takes the kernel's value, not seats.** A finding names its
    /// cells keyed by the `⊔` that gathered them, so seats built from
    /// those names would be admitted and then fail to resolve; the
    /// value is the one the quieting rule reads back as the row's cells,
    /// and no other caller can build one.
    AssertQuieting {
        /// The assertion, as the finding carries it.
        quieting: pncad::document::Quieting,
    },
    /// **Write the number a check's finding offers in an assertion that
    /// counts a body and fails** ([`pncad::document::Recount`]):
    /// `solids(x) = 2` to say 3, one edit and one undo, the assertion
    /// the same node with its label kept.
    Recount {
        /// The change, as the finding carries it.
        recount: pncad::document::Recount,
    },
    /// **Assert how many solids a body is** — the assertion tool's
    /// commit for its one-seat measure: `solids(of)`, the measure node
    /// over the seat, and a `Node::Assertion` relating its count to the
    /// bound, one action and one undo. `solids(of) ≥ 1` states that the
    /// body exists, which is how a document says so: ∅, the body of no
    /// solids, is read by every body seat by its algebra and refuses
    /// nowhere (`docs/DESIGN.md` `[topology.conventions]`).
    AssertSolids {
        /// The body counted.
        of: AssertedSeat,
        /// How the count must relate to the bound.
        relation: pncad::document::AssertionRelation,
        /// The bound, a count.
        bound: Formula,
    },
    /// **Assert a claim about a mould** (`docs/DRAFT-DESIGN.md` DR6), the
    /// assertion tool's commit for one: `Node::releases` or
    /// `Node::least_draft` of the body drawn, one edit and one undo. The
    /// pull is square to `pull`, read as a draft's is, and which way along
    /// it is no part of either question. Whether the claim holds is its
    /// verdict, and no refusal here.
    AssertMould {
        /// The body, as it is drawn.
        of: RecipeNodeId,
        /// The plane the pull is square to.
        pull: ToolPlane,
        /// What is claimed.
        claim: MouldClaim,
    },
    /// Insert one pattern of an existing body — the pattern tool's one
    /// committed edit: an index `k = index(count)` and one placement of
    /// the body in its own space whose values read it (D10
    /// `[repetition]`), a family of `count` copies. The family lands
    /// where the body was seen — a copy picked in the viewport is
    /// repeated in its own space — and takes over the `⊔` operands and
    /// the product slot that read it, member 0 standing where the body
    /// stood; it writes no placement's source (Ev, PR 6353). A pick on a
    /// drawn member seats that member.
    ///
    /// The count is an `i64` and lands as the index's exact Count
    /// literal, edited afterwards by redefining the index. Any count is
    /// admitted here: zero is a family of no member, and a count below
    /// zero refuses at evaluation on the family's own badge — the same
    /// division of labour a degenerate profile takes, one rule for
    /// authored and hand-written documents.
    ///
    /// A pattern of a family, a pattern or one whose copies were each cut,
    /// split or mirrored, is a grid, a family of its own keyed by the
    /// repeated one's keys and its own index; the repeated one keeps its
    /// keys, and both read one variable for its count
    /// ([`crate::combine::KeyBinder`]).
    AddPattern {
        /// The body replicated.
        input: Operand,
        /// Copy count.
        count: i64,
        /// The replication rule: its direction or axis one of the
        /// space's axes or picked geometry the pattern reads, refusing
        /// [`Refusal::Frame`] where the pick reads none.
        rule: PatternRuleSpec,
    },
    /// Insert one FUSED pattern of an existing body — the pattern
    /// tool's other committed edit, and the door a boolean's refusal
    /// of a pattern points at.
    ///
    /// [`SessionOp::AddPattern`]'s twin, seat for seat and slot for
    /// slot: the same index and placement, and a `Union` reading the
    /// family whole — ONE body, the union of the prototype at every
    /// placement.
    ///
    /// **The prototype, not a family.** This door's seat wants a BODY,
    /// as the unfused door's does. A user who already authored the
    /// unfused pattern fuses it with a boolean over the family instead.
    ///
    /// **The fused body takes the prototype's place where it was seen**
    /// (A10): the `⊔` operands and the product slot reading the
    /// prototype read it, in the same action; no placement's source is
    /// written (Ev, PR 6353).
    ///
    /// **Whether the copies meet is the union's question, not this
    /// door's**: the door authors what the user asked for and the union
    /// says what it builds.
    AddFusedPattern {
        /// The prototype each member copies.
        input: Operand,
        /// The index's count.
        count: i64,
        /// How each member is placed, with the axis a circular one was
        /// picked with.
        rule: PatternRuleSpec,
    },
    /// Insert one constant-radius fillet on a SET of an existing
    /// body's edges — the blend tool's one committed action, as a
    /// fillet, taking over the `⊔` operands and the product slot that
    /// read the body (A10).
    ///
    /// **A target that is a copy is read on the copy** (Ev, PR 6353): the
    /// fillet reads that placed copy alone, in its space, and writes no
    /// placement's source; a copy carries its body's names as they are,
    /// so each selected name is the body's. A target picked as a body
    /// itself makes a new body, which offers to re-point the body's
    /// placements ([`SessionOp::RepointPlacements`]).
    ///
    /// **The selection is a frozen commitment** (`Node::Fillet`'s
    /// ratified #217 semantics): what is authored here is what the
    /// node keeps, and `Node::fillet` canonicalizes it (sorted,
    /// deduplicated) so two recipes selecting the same edges are
    /// bit-identical.
    ///
    /// **The names are NOT checked against the evaluation here**, and
    /// that is the freeze rule rather than an omission. Whether a name
    /// still resolves through the target's table is evaluation's
    /// question, answered typed on the node's own badge
    /// (`NodeErrorKind::SelectResolve`) — a door that pre-screened it
    /// would be a second authority on the same fact, and would refuse
    /// to author the node whose refusal is the honest thing to show.
    /// What the names say as written — how many, of what kind, in
    /// what order — is the edit door's (`Select::fault`: a set of edges
    /// holds at least one), and the target's KIND is a fact about the
    /// committed document alone, so both refuse here
    /// ([`Refusal::WrongNodeKind`], and the insert's own, forwarded
    /// through [`Refusal::Edit`]).
    AddFillet {
        /// The body whose edges are blended.
        target: RecipeNodeId,
        /// The blend radius (`Length`).
        radius: Formula,
        /// The edges to blend, by stable name.
        selection: Vec<StableName>,
    },
    /// Insert one equal-setback chamfer on a SET of an existing body's
    /// edges — [`SessionOp::AddFillet`]'s twin, and the blend tool's
    /// other committed edit.
    ///
    /// A separate op for the reason `Node::Chamfer` is a separate
    /// variant: the size means a SETBACK along both supports rather
    /// than a rolling ball's radius, it lands in a different slot
    /// (`SlotId::ChamferDistance`), and a recipe whose size changed
    /// meaning on a boolean's value would be a document a reader can
    /// misread. Everything [`SessionOp::AddFillet`] says about the
    /// selection holds here unaltered.
    AddChamfer {
        /// The body whose edges are chamfered.
        target: RecipeNodeId,
        /// The setback along both supports (`Length`).
        distance: Formula,
        /// The edges to chamfer, by stable name.
        selection: Vec<StableName>,
    },
    /// Insert one shell of an existing body: the body hollowed to a wall
    /// of `thickness`, the faces of `open` opened into rims, in the
    /// order given, with the walls ending in its mode (`Node::shell`; a
    /// chart's rim is its first designated face). The shell tool's one
    /// committed edit.
    ///
    /// `open` is `None` for the sealed hollow. As with [`SessionOp::AddFillet`], the target's KIND
    /// refuses here ([`Refusal::WrongNodeKind`]), the names freeze at
    /// the insert (#217), and whether each still resolves, and whether
    /// the body takes the wall, are the node's own refusals at
    /// evaluation. The shell takes over what read the body (A10), as a
    /// blend does.
    AddShell {
        /// The body that is hollowed.
        target: RecipeNodeId,
        /// The wall's thickness (`Length`).
        thickness: Formula,
        /// The faces opened, by stable name, in designation order, and how
        /// the walls end beside them.
        open: Option<Opening<OpenFaces<StableName>>>,
    },
    /// Insert one draft of an existing body's walls
    /// (`docs/DRAFT-DESIGN.md`): each wall of `walls` turned about the line
    /// it meets `neutral` in, to `angle` with the pull. The draft tool's
    /// one committed edit.
    ///
    /// As with [`SessionOp::AddShell`], the target's KIND refuses here
    /// ([`Refusal::WrongNodeKind`]), the names freeze at the insert (#217),
    /// and whether the walls take the draft is the node's own refusal at
    /// evaluation. The draft takes over what read the body (A10).
    AddDraft {
        /// The body whose walls are drafted.
        target: RecipeNodeId,
        /// The walls, by stable name.
        walls: Vec<StableName>,
        /// The neutral plane, which stays fixed.
        neutral: ToolPlane,
        /// Which way along its normal the pull runs.
        pull: PullSense,
        /// The angle each wall makes with the pull afterwards (`Angle`).
        angle: Formula,
    },
    /// Insert one MEMBER of a family as a body of its own: a placement
    /// standing in the family's space whose read is the family indexed
    /// at `select` (`BodyRead::indexed`), drawn as a creation is.
    ///
    /// **`select` is an authoring spec**: an `i64`, where the read
    /// carries a `Count` formula. A member index is authored exact and
    /// edited afterwards through the variable doors. The seat must read
    /// a family, so a node that is none refuses
    /// [`Refusal::WrongNodeKind`] here rather than landing and failing at
    /// evaluation, the rule [`SessionOp::AddFillet`] states for its
    /// target's kind. What is left to evaluation is the index being IN
    /// RANGE, a fact about the family's value:
    /// `NodeErrorKind::MemberOutOfRange`, typed, on the node's own
    /// badge.
    AddPart {
        /// The split or pattern whose value is read.
        of: RecipeNodeId,
        /// Which body of it.
        select: PartSelectSpec,
    },
    /// Commit **exactly one** `DocEdit` inserting an instance of
    /// another document — the assembly-authoring door, and the second
    /// insert door after the placement editor's.
    ///
    /// **The pin is minted HERE, not carried in.** The op names only
    /// which part (`id`); the version it pins is the store's content
    /// at the moment of the commit
    /// (`Workspace::head`), so an authored reference always
    /// starts life resolving. From then on A4's Cargo.lock semantics
    /// hold: the pin moves by its own recorded edit and by nothing
    /// else.
    ///
    /// **The directory is the open file's own** — the same one every
    /// reference resolves against ([`crate::docio::DirResolver`]), so
    /// a session with no backing file refuses
    /// ([`Refusal::NoDocumentDirectory`]) rather than authoring a
    /// reference into a store it has not got.
    ///
    /// **A creation, so its copy is placed** (A10): an instance is a
    /// placement, inserted and placed at the identity by the "place
    /// part" gesture (the identity bundle), with its reference and an empty
    /// interface record (an authored instance crosses no split seam).
    /// Hiding, the free-move probe and the placement editor take it from
    /// there.
    AddInstance {
        /// Which document in the open document's own directory.
        id: DocumentId,
    },
    /// **Accept the updated version of the part `id` names**, at every
    /// instance of it: the edits `pncad::workspace::update_to_store`
    /// answers — one `DocEdit::UpdateReference` per site whose pin
    /// moves — committed as one action, so one undo.
    ///
    /// The pin is minted at the commit from the store's content, as
    /// [`SessionOp::AddInstance`]'s is, so an offer drawn before the
    /// part's file changed again accepts the version on disk now. What
    /// the store or the elaboration refuses — no file for the id, or
    /// every reference already on the version the store holds — is
    /// refused in their own words ([`Refusal::Workspace`]).
    AcceptPartVersion {
        /// Which part, by the identity every reference to it carries.
        id: DocumentId,
    },
    /// **Rename a node**: set its label, or clear it with `None`
    /// (DESIGN.md Band 1, "Node labels") — one `DocEdit::SetLabel`,
    /// one undo. A label is document data beside the node, so this
    /// recomputes nothing. Writing the label the node already has is
    /// no action and costs no undo step.
    SetLabel {
        /// The node renamed.
        node: RecipeNodeId,
        /// Its new label, `None` to clear it.
        label: Option<Label>,
    },
    /// **Write how an assertion bounds what it checks** — the
    /// requirement's bound shape row, one `DocEdit::SetBoundShape`, one
    /// undo. A clearance keeps the ends both shapes hold and gains one
    /// at contact; choosing the shape the claim has is no action.
    SetBoundShape {
        /// The assertion.
        node: RecipeNodeId,
        /// The shape it is to have.
        shape: pncad::document::BoundShape,
    },
    /// **Write which points of a loft's sections join**: one
    /// `DocEdit::SetLoftSections` that keeps every section and station,
    /// and each strut that states its id, one undo. The match the loft has
    /// is no action. Whether it joins every vertex once is the loft's own
    /// refusal where it evaluates.
    SetLoftMatch {
        /// The loft.
        node: RecipeNodeId,
        /// Its match.
        matching: pncad::document::LoftMatch<Formula>,
    },
    /// **Take a profile off the frame it is drawn on**: one
    /// `DocEdit::SetDrawnOn` writing it free, one undo. Every reader of
    /// the profile moves with it, into its own coordinates. A step that
    /// reads a trace is refused by the door, in its own words: a free
    /// profile traces nothing.
    DrawFree {
        /// The profile.
        node: RecipeNodeId,
    },
    /// **Write how an opened shell's walls end beside the faces it
    /// opens**: one `DocEdit::SetShellOpen` that keeps the faces, one
    /// undo. A closed shell has none to write
    /// ([`Refusal::NothingOpened`]).
    SetOpeningMode {
        /// The shell.
        node: RecipeNodeId,
        /// How its walls are to end.
        mode: OpeningMode,
    },
    /// **Re-pick what a live node reads at one operand slot** — the
    /// re-pick tool's one committed action (`crate::combine::RepickTool`):
    /// one `DocEdit::SetParam` with a read, the slot door (DM6,
    /// `crates/editor-core/REFERENCES.md`), so one undo step. The pick is
    /// read as the tool inserting the node reads it ([`Repicked`]): a
    /// split's plane as [`SessionOp::AddSplit`] reads its plane, a
    /// fillet's edges as [`SessionOp::AddFillet`] reads its edges.
    /// A shell's faces are written with the mode picked beside them
    /// (`DocEdit::SetShellOpen`); with none picked it is closed.
    ///
    /// A body seat of the wrong kind refuses [`Refusal::WrongNodeKind`],
    /// as at the insert; the door refuses the rest in its own words: a
    /// read of the wrong kind (`EditError::SlotVarKind`), in another
    /// space (`EditError::SpaceMismatch`), or that would cycle
    /// (`EditError::WouldCycle`).
    Repick {
        /// The node whose read is re-picked.
        node: RecipeNodeId,
        /// The slot.
        slot: pncad::document::OperandSlot,
        /// What it reads from now on.
        pick: Repicked,
    },
    /// **Say what the document makes** (D10 `[operations]`): its
    /// product set to the one body of `bodies`, or to a `⊔` of them in
    /// the order given, inserted in the same action; to nothing where
    /// `bodies` is empty. One action, one undo. The door refuses a read
    /// whose body is not in the world. A body joins the product through
    /// [`SessionOp::AddToProduct`] and leaves it through
    /// [`SessionOp::TakeFromProduct`].
    SetProduct {
        /// The bodies the document makes.
        bodies: Vec<Operand>,
    },
    /// **Add to the product** (D10 `[operations]`): the one door a body
    /// reaches the product through, offered on the body under a viewport
    /// pick, on a selected body's Properties, and as the action of the
    /// product's recourses and the `unused` finding's. A copy in the
    /// world is added to the slot; a placement's copy nothing reads has
    /// its placement re-targeted into the world, a `new_space()` a
    /// gesture made for it and it leaves empty deleted, and is added;
    /// bodies mated together in another space are added together, as one
    /// `⊔` placed once ([`crate::group`]); any other body is placed into
    /// the world by the identity bundle and that copy added. One action,
    /// one undo. A copy the product reads already is refused
    /// ([`super::Refusal::InTheProduct`]), and so is a node the landed
    /// run gave no value ([`super::Refusal::NoValue`]).
    AddToProduct {
        /// The node whose body is added: a pick's drawn node
        /// ([`super::Selection::seat_node`]) or a graph box's.
        node: RecipeNodeId,
        /// The output body a viewport pick hit, for a node with several
        /// outputs (a split's halves); `None` for a graph box.
        body: Option<u32>,
    },
    /// **Bring into the world every body the product reads from outside
    /// it**, each by the branch of the product door it takes
    /// ([`SessionOp::AddToProduct`]), the product reading what is brought
    /// in the body's place: the one act that answers a product that reads
    /// a body outside the world. One action, one undo. It writes nothing
    /// where the product reads no such body.
    ProductIntoWorld,
    /// **Take a body out of the product**: the product stops reading it,
    /// or, where it is a member of a group the product holds, the group's
    /// `⊔` stops listing it and the others stay. One action, one undo. A
    /// body the product does not hold is refused
    /// ([`super::Refusal::NotInTheProduct`]), and so is a member a pick
    /// names a piece of ([`super::Refusal::PieceRead`]).
    TakeFromProduct {
        /// The node whose body is taken out.
        node: RecipeNodeId,
        /// The output body, for a node with several.
        body: Option<u32>,
    },
    /// **Redefine the source `source` as a read of `onto`** (Ev, PR 6353
    /// and PR 6581: `bracket = F`): the explicit step a feature on a body
    /// picked as itself offers, one per source
    /// (`crate::world::repoint_offer`), and what a source's body field
    /// writes. Every placement reading the source copies `onto` from now
    /// on, through the kernel's takeover (`Recording::take_over`): the
    /// `DefineVar` and the `Rebind`s of what reads the copies and of what
    /// selects in the source (each copy's mate `on` sides), in one action
    /// and one undo. No feature gesture does this unasked.
    RepointPlacements {
        /// The source redefined.
        source: VarId,
        /// The body it reads from now on, as a seat reads it.
        onto: Operand,
    },
    /// **A creation, labelled**: the creation's own edits and then a
    /// `DocEdit::SetLabel` on the node it made (`OpOutcome::made`), as
    /// ONE action and one undo. The insert carries no label, because what an insert
    /// carries is what its node's id is minted from; the label is the
    /// last edit of the creation's own run.
    CreateLabelled {
        /// The creation.
        creation: Creation,
        /// The label its node is given.
        label: Label,
    },
}

/// **Which VALUE drag an operation names**: the slot or the document
/// variable a [`SessionOp::BeginGesture`] or
/// [`SessionOp::BeginVariableGesture`] opened a gesture on.
///
/// Two arms and no third, because a value gesture's target has two
/// kinds: the session's gesture target mints one of these and nothing
/// else, so the comparison that decides whether a preview belongs to
/// the open gesture is total over what a drag can be on.
///
/// **It mints its own three driving operations**, which is what holds
/// them to one target: a chrome that names the slot once cannot emit
/// a preview for one field and a commit for another.
///
/// The wider question — which of this crate's gestures an operation
/// names at all — is [`GestureName`], of which this is one half.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueGestureName {
    /// A node's slot.
    Slot {
        /// The node whose slot the gesture drags.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
    },
    /// A document variable.
    Variable(VarId),
}

impl ValueGestureName {
    /// The operation that opens this gesture.
    #[must_use]
    pub fn begin(&self) -> SessionOp {
        match self {
            Self::Slot { node, slot } => SessionOp::BeginGesture {
                node: *node,
                slot: *slot,
            },
            Self::Variable(var) => SessionOp::BeginVariableGesture { var: *var },
        }
    }

    /// The operation that moves it, carrying the value under the
    /// pointer.
    #[must_use]
    pub fn preview(&self, value: f64) -> SessionOp {
        match self {
            Self::Slot { node, slot } => SessionOp::PreviewGesture {
                node: *node,
                slot: *slot,
                value,
            },
            Self::Variable(var) => SessionOp::PreviewVariableGesture { var: *var, value },
        }
    }

    /// The operation that lands it.
    #[must_use]
    pub fn commit(&self) -> SessionOp {
        match self {
            Self::Slot { node, slot } => SessionOp::CommitGesture {
                node: *node,
                slot: *slot,
            },
            Self::Variable(var) => SessionOp::CommitVariableGesture { var: *var },
        }
    }
}

/// **The display frame a probe was written at**: a rigid motion, or
/// why the numbers written state none. A typed field reads `inf` as a
/// number, and the operation carries what was written so that the door
/// answers it ([`crate::display::DisplayFault::FrameNotFinite`]).
#[derive(Clone, Copy, Debug)]
pub struct ProbeFrame(
    Result<pncad::geom_core::RigidMotion<f64>, pncad::geom_core::RigidMotionError>,
);

impl ProbeFrame {
    /// The motion written.
    ///
    /// # Errors
    ///
    /// What the motion's construction refused of the numbers.
    pub fn motion(
        self,
    ) -> Result<pncad::geom_core::RigidMotion<f64>, pncad::geom_core::RigidMotionError> {
        self.0
    }
}

/// Two probes written at one frame are one, bit for bit.
impl PartialEq for ProbeFrame {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Ok(a), Ok(b)) => a.bit_eq(b),
            (Err(a), Err(b)) => a == b,
            _ => false,
        }
    }
}

impl From<pncad::geom_core::RigidMotion<f64>> for ProbeFrame {
    fn from(motion: pncad::geom_core::RigidMotion<f64>) -> Self {
        Self(Ok(motion))
    }
}

impl From<Result<pncad::geom_core::RigidMotion<f64>, pncad::geom_core::RigidMotionError>>
    for ProbeFrame
{
    fn from(
        written: Result<pncad::geom_core::RigidMotion<f64>, pncad::geom_core::RigidMotionError>,
    ) -> Self {
        Self(written)
    }
}

/// **Which free-move probe an operation names**: the node it was
/// opened on, which is the whole identity because the panel draws one
/// probe per node
/// ([`SessionOp::PreviewFreeMove`] carries why).
///
/// A type rather than a bare [`RecipeNodeId`] so that the probe's
/// three driving operations are minted from one value, the way
/// [`ValueGestureName`] mints the value drag's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreeMoveName {
    /// The node being probed.
    pub node: RecipeNodeId,
}

impl FreeMoveName {
    /// The operation that opens this probe.
    #[must_use]
    pub const fn begin(&self) -> SessionOp {
        SessionOp::BeginFreeMove { node: self.node }
    }

    /// The operation that moves it, carrying the whole composed frame
    /// rather than a delta.
    #[must_use]
    pub fn preview(&self, frame: impl Into<ProbeFrame>) -> SessionOp {
        SessionOp::PreviewFreeMove {
            node: self.node,
            frame: frame.into(),
        }
    }

    /// The operation that lands it.
    #[must_use]
    pub const fn commit(&self) -> SessionOp {
        SessionOp::CommitFreeMove { node: self.node }
    }
}

/// **Which gesture an operation names** — one type for every drag in
/// this crate.
///
/// The six driving operations spell their subject three ways, each
/// right for its own door: a node and a slot, a variable id, a
/// probed node. What they are all spellings OF is this. A gesture's name
/// is what a preview and a commit are checked against before they
/// touch anything ([`crate::g1::Slot`]'s two name checks), and
/// [`SessionOp::names_gesture`] is the one place an operation becomes
/// one.
///
/// **The layers below still speak their own subjects.** The session
/// compares a [`ValueGestureName`] and the display state compares a
/// probed node, because each holds only the gesture it can have; this is
/// the name an OPERATION carries, which is the level at which all
/// three are the same kind of fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GestureName {
    /// A slot or document-variable drag.
    Value(ValueGestureName),
    /// A space's free-move probe, by the node it was opened on.
    FreeMove(FreeMoveName),
}

impl GestureName {
    /// The operation that opens this gesture.
    #[must_use]
    pub fn begin(&self) -> SessionOp {
        match self {
            Self::Value(value) => value.begin(),
            Self::FreeMove(probe) => probe.begin(),
        }
    }

    /// The operation that lands it.
    #[must_use]
    pub fn commit(&self) -> SessionOp {
        match self {
            Self::Value(value) => value.commit(),
            Self::FreeMove(probe) => probe.commit(),
        }
    }

    /// The operation that abandons it.
    ///
    /// **It names no gesture and is still the name's to mint**: the
    /// two cancels are one per DRAG rather than one per gesture
    /// ([`SessionOp::CancelGesture`] carries why a cancel names no
    /// target), so which of the two a control emits is decided by
    /// which drag it is driving and by nothing else.
    #[must_use]
    pub const fn cancel(&self) -> SessionOp {
        match self {
            Self::Value(_) => SessionOp::CancelGesture,
            Self::FreeMove(_) => SessionOp::CancelFreeMove,
        }
    }
}

/// **The space a placement's copy is placed into**, as the placement
/// editor's first row (`into: <space>`) and [`SessionOp::SetBundle`]
/// name it.
#[derive(Clone, Debug, PartialEq)]
pub enum PlaceTarget {
    /// A space the document holds, by id: one target however a slot
    /// spells its read.
    Space(VarId),
    /// A `new_space()`, inserted in the same action.
    NewSpace,
}

impl PlaceTarget {
    /// The space a document holds.
    #[must_use]
    pub fn space(space: VarId) -> Self {
        Self::Space(space)
    }
}

/// **What a placement holds, as a draft over it was loaded**: its
/// target and its bundle, as authored — what tells a
/// [`SessionOp::SetBundle`] the document has moved under it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlacementBase {
    /// The target slot's read.
    pub target: Operand,
    /// The bundle, in the order written.
    pub constraints: Vec<pncad::document::Constraint<Formula>>,
}

/// **An entry whose text names a variable the document does not hold**,
/// as [`SessionOp::DeclareInto`] writes it once the variable is there.
#[derive(Clone, Debug, PartialEq)]
pub enum NamingEntry {
    /// A slot's text ([`SessionOp::SetSlotExpression`]).
    Slot {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// What was typed.
        text: String,
    },
    /// A variable's own text ([`SessionOp::SetVariableText`]).
    Variable {
        /// The variable typed over.
        var: VarId,
        /// What was typed.
        text: String,
    },
    /// The placement editor's draft with the text in it
    /// ([`SessionOp::SetBundle`]).
    Bundle {
        /// The placement.
        placement: RecipeNodeId,
        /// What the draft was loaded from.
        base: PlacementBase,
        /// The space the copy is placed into.
        target: PlaceTarget,
        /// The bundle, reading the variable by its name.
        constraints: Vec<pncad::document::Constraint<Formula>>,
    },
}

impl SessionOp {
    /// **The slot a value field's typed entry is aimed at**: a number
    /// ([`Self::SetSlot`]) and text ([`Self::SetSlotExpression`]) are
    /// the two doors of one field, so either is that field's edit.
    /// `None` for every other op.
    #[must_use]
    pub fn field_entry(&self) -> Option<(RecipeNodeId, SlotId)> {
        match self {
            Self::SetSlot { node, slot, .. } | Self::SetSlotExpression { node, slot, .. } => {
                Some((*node, *slot))
            }
            _ => None,
        }
    }

    /// **The variable whose row this enters a value at**, by a number, a
    /// text or a drag's release; `None` for every other op.
    #[must_use]
    pub(crate) fn row_entry(&self) -> Option<VarId> {
        match self {
            Self::SetVariable { var, .. }
            | Self::SetVariableText { var, .. }
            | Self::CommitVariableGesture { var } => Some(*var),
            _ => None,
        }
    }

    /// **The viewer's Place of `body`**: into the space the body is in,
    /// so the copy stands where the body is. `None` for a read in no
    /// space, which names no body to place.
    #[must_use]
    pub fn place_where_it_stands(doc: &Doc<ProfileProgram>, body: Operand) -> Option<Self> {
        let space = doc.operand_space(&body)?;
        Some(Self::Place {
            body,
            target: Operand::Var(space),
            name: None,
        })
    }

    /// **Whether this operation inserts a node** — what
    /// [`Creation::of`] admits. Exhaustive with no wildcard arm, so an
    /// operation added tomorrow says whether it creates.
    #[must_use]
    pub fn creates_a_node(&self) -> bool {
        match self {
            Self::AddProfile { .. }
            | Self::AddPath { .. }
            | Self::AddDatum { .. }
            | Self::DrawOnFace { .. }
            | Self::DrawOnDatum { .. }
            | Self::AddExtrude { .. }
            | Self::AddRevolve { .. }
            | Self::AddTube { .. }
            | Self::AddHollowTube { .. }
            | Self::AddLoft { .. }
            | Self::AddSweep { .. }
            | Self::AddScrew { .. }
            | Self::AddBoolean { .. }
            | Self::AddSplit { .. }
            | Self::AddMirror { .. }
            | Self::EachMember(_)
            | Self::AddAssertion { .. }
            | Self::AssertQuieting { .. }
            | Self::AssertSolids { .. }
            | Self::AssertMould { .. }
            | Self::Place { .. }
            | Self::AddPattern { .. }
            | Self::AddFusedPattern { .. }
            | Self::AddFillet { .. }
            | Self::AddShell { .. }
            | Self::AddDraft { .. }
            | Self::AddChamfer { .. }
            | Self::AddPart { .. }
            | Self::AddInstance { .. } => true,
            // A mate is a constraint in a placement's bundle, no node.
            Self::AddMate { .. }
            | Self::SetBundle { .. }
            // A change of one placement's bundle: the copy it places for it
            // is no node a gesture names or labels.
            | Self::PlaceAndSetBundle { .. }
            | Self::Select(_)
            | Self::Follow(_)
            | Self::Hover(_)
            | Self::DeleteNode { .. }
            | Self::RemoveConstraint { .. }
            | Self::IntoOwnSpace { .. }
            | Self::SetSlot { .. }
            | Self::SetSlotVariable { .. }
            | Self::DeclineOffer { .. }
            | Self::ProveRange { .. }
            | Self::SetSlotUnit { .. }
            | Self::SetSlotExpression { .. }
            | Self::NegateSlot { .. }
            | Self::SetVariable { .. }
            | Self::Recount { .. }
            | Self::SetVariableUnit { .. }
            | Self::SetVariableText { .. }
            | Self::DeclareVar { .. }
            | Self::DeclareInto { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::BeginGesture { .. }
            | Self::BeginVariableGesture { .. }
            | Self::PreviewGesture { .. }
            | Self::CommitGesture { .. }
            | Self::PreviewVariableGesture { .. }
            | Self::CommitVariableGesture { .. }
            | Self::CancelGesture
            | Self::Undo
            | Self::Redo
            | Self::CancelEvaluation
            | Self::StopRange
            | Self::Reevaluate
            | Self::ReadFolder
            | Self::Open(_)
            | Self::OpenHanded(_)
            | Self::Save(_)
            | Self::Overwrite(_)
            | Self::SaveAsNewDocument(_)
            | Self::SaveAnyway(..)
            | Self::SetBodyOn { .. }
            | Self::ShowBefore { .. }
            | Self::SetSpaceHidden { .. }
            | Self::BeginFreeMove { .. }
            | Self::PreviewFreeMove { .. }
            | Self::CommitFreeMove { .. }
            | Self::CancelFreeMove
            | Self::NewDocument { .. }
            | Self::EditSteps { .. }
            | Self::AcceptPartVersion { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetLoftMatch { .. }
            | Self::DrawFree { .. }
            | Self::SetOpeningMode { .. }
            | Self::Repick { .. }
            | Self::SetProduct { .. }
            | Self::AddToProduct { .. }
            | Self::ProductIntoWorld
            | Self::TakeFromProduct { .. }
            | Self::RepointPlacements { .. }
            | Self::CreateLabelled { .. } => false,
        }
    }

    /// **Which gesture this operation drives**, or `None` for an
    /// operation that drives none.
    ///
    /// The one place a [`SessionOp`] becomes a [`GestureName`], and
    /// the answer to *are these three spellings the same kind of
    /// fact*: they are, and this is where the tree says so.
    ///
    /// **The two cancels answer `None`, and that is the rule rather
    /// than an omission**: a cancel names no target
    /// ([`SessionOp::CancelGesture`]), so it drives whichever gesture
    /// is open. [`GestureName::cancel`] is the other direction, which
    /// a name can answer because the DRAG it belongs to is decided.
    #[must_use]
    pub fn names_gesture(&self) -> Option<GestureName> {
        let value = |name| Some(GestureName::Value(name));
        let probe = |node| Some(GestureName::FreeMove(FreeMoveName { node }));
        match self {
            Self::BeginGesture { node, slot }
            | Self::PreviewGesture { node, slot, .. }
            | Self::CommitGesture { node, slot } => value(ValueGestureName::Slot {
                node: *node,
                slot: *slot,
            }),
            Self::BeginVariableGesture { var }
            | Self::PreviewVariableGesture { var, .. }
            | Self::CommitVariableGesture { var } => value(ValueGestureName::Variable(*var)),
            Self::BeginFreeMove { node }
            | Self::PreviewFreeMove { node, .. }
            | Self::CommitFreeMove { node } => probe(*node),
            Self::CancelGesture
            | Self::CancelFreeMove
            | Self::Select(_)
            | Self::Follow(_)
            | Self::Hover(_)
            | Self::DeleteNode { .. }
            | Self::RemoveConstraint { .. }
            | Self::IntoOwnSpace { .. }
            | Self::SetSlot { .. }
            | Self::SetSlotVariable { .. }
            | Self::DeclineOffer { .. }
            | Self::ProveRange { .. }
            | Self::SetSlotUnit { .. }
            | Self::SetSlotExpression { .. }
            | Self::NegateSlot { .. }
            | Self::SetVariable { .. }
            | Self::Recount { .. }
            | Self::SetVariableUnit { .. }
            | Self::SetVariableText { .. }
            | Self::DeclareVar { .. }
            | Self::DeclareInto { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::Undo
            | Self::Redo
            | Self::CancelEvaluation
            | Self::StopRange
            | Self::Reevaluate
            | Self::ReadFolder
            | Self::Open(_)
            | Self::OpenHanded(_)
            | Self::Save(_)
            | Self::Overwrite(_)
            | Self::SaveAsNewDocument(_)
            | Self::SaveAnyway(..)
            | Self::SetBodyOn { .. }
            | Self::ShowBefore { .. }
            | Self::SetSpaceHidden { .. }
            | Self::AddMate { .. }
            | Self::SetBundle { .. }
            | Self::PlaceAndSetBundle { .. }
            | Self::NewDocument { .. }
            | Self::AddProfile { .. }
            | Self::AddPath { .. }
            | Self::AddDatum { .. }
            | Self::DrawOnFace { .. }
            | Self::DrawOnDatum { .. }
            | Self::EditSteps { .. }
            | Self::AddExtrude { .. }
            | Self::AddRevolve { .. }
            | Self::AddTube { .. }
            | Self::AddHollowTube { .. }
            | Self::AddLoft { .. }
            | Self::AddSweep { .. }
            | Self::AddScrew { .. }
            | Self::AddBoolean { .. }
            | Self::AddSplit { .. }
            | Self::AddMirror { .. }
            | Self::EachMember(_)
            | Self::AddAssertion { .. }
            | Self::AssertQuieting { .. }
            | Self::AssertSolids { .. }
            | Self::AssertMould { .. }
            | Self::Place { .. }
            | Self::AddPattern { .. }
            | Self::AddFusedPattern { .. }
            | Self::AddFillet { .. }
            | Self::AddShell { .. }
            | Self::AddDraft { .. }
            | Self::AddChamfer { .. }
            | Self::AddPart { .. }
            | Self::AddInstance { .. }
            | Self::AcceptPartVersion { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetLoftMatch { .. }
            | Self::DrawFree { .. }
            | Self::SetOpeningMode { .. }
            | Self::Repick { .. }
            | Self::SetProduct { .. }
            | Self::AddToProduct { .. }
            | Self::ProductIntoWorld
            | Self::TakeFromProduct { .. }
            | Self::RepointPlacements { .. }
            | Self::CreateLabelled { .. } => None,
        }
    }

    /// Whether this operation is permitted while a **value gesture**
    /// is in flight — a slot or document-variable drag opened by
    /// [`SessionOp::BeginGesture`] or [`SessionOp::BeginVariableGesture`],
    /// the only thing [`Refusal::GestureInFlight`] ever speaks about.
    ///
    /// **It is not a statement about the free-move gesture.** That is
    /// a second, independent drag living on the display state
    /// ([`crate::display::DisplayState::begin_free_move`]), with its own in-flight
    /// refusal and its own table
    /// ([`SessionOp::permitted_during_free_move`], which carries why
    /// the two cannot be one). The two can be open at once, and the
    /// four `*FreeMove` rows below are what permits it. An operation
    /// this returns `true` for is permitted mid-value-gesture and
    /// nothing more.
    ///
    /// # Why the two drags may overlap
    ///
    /// DI5 (`crates/editor-core/IDENTITY.md`) keeps all four
    /// `*FreeMove` rows display-only: releasing a free-move writes
    /// nothing to the document, and the frame stays display state keyed
    /// by the space it was drawn for. So
    /// [`SessionOp::CommitFreeMove`] commits nothing to the history, and
    /// the argument below covers it as it covers the other three.
    ///
    /// The two drags own disjoint state. A value gesture owns a
    /// `Doc` snapshot and writes a scratch `Doc`; the free-move
    /// gesture's previews and its committed frames enter no `Doc`, so
    /// a probe committed or discarded mid-drag cannot reach what a
    /// preview is applied to or what a commit records.
    ///
    /// They meet in three places, and that is where the safety
    /// actually lives — all three ask a display predicate about a
    /// document, and they do not all ask about the SAME document:
    ///
    /// - the operation admits against the COMMITTED document and the
    ///   landing that answers it or the scratch
    ///   ([`crate::display::free_move_check`], via
    ///   [`crate::display::DisplayState::begin_free_move`] and
    ///   [`super::DocSession::space_evaluation`]);
    /// - the view the scene draws
    ///   ([`super::DocSession::display_view`]) resolves against the
    ///   PREVIEWED one; the Properties pane reads the COMMITTED one and
    ///   runs the SAME admission test the operation does
    ///   ([`crate::display::free_move_check`], over the same
    ///   [`super::DocSession::space_evaluation`]) to decide whether to
    ///   DRAW the control the operation then decides whether to
    ///   ACCEPT;
    /// - every committed edit prunes the display state against the new
    ///   document, and again when its evaluation lands — a prune that
    ///   DISCARDS committed frames and kills an in-flight free-move
    ///   whose space stopped being shown,
    ///   reporting the first in [`PruneReport::superseded`] and the
    ///   second in [`PruneReport::killed_gesture`], each with the
    ///   fault that decided it, on [`OpOutcome::withdrawn`].
    ///
    /// **The identity that makes all three the same answer**: a value
    /// gesture's edits are `SetParam` and `SetStructuralParam`, which
    /// replace an expression on a node that already exists, and
    /// `SetVarValue`, which writes a definition in `doc.vars`
    /// and touches no node at all. None of the three mints or removes
    /// one. Every display predicate is a function of the node graph —
    /// which nodes exist, of what kind, with which inputs and which
    /// mate references — and never of a slot's expression or a
    /// variable's value. The free-move admission reads its spaces off
    /// an evaluation (DI5), and those are the graph's too: pinning is
    /// structural, which mates name which copies and which name the
    /// world, so a landing of either document answers both. The one
    /// space answer a value can move is a placement the evaluation
    /// refuses ([`crate::display::AdmissionFault::NoSpace`]): admission
    /// reads it off whichever of the two landed last, and a scratch
    /// landing's prune acts on the graph's answers alone
    /// ([`crate::display::DisplayState::prune_structural`]), so a
    /// committed pin a preview overtook still lands mid-drag and a
    /// previewed refusal discards nothing committed. So the previewed
    /// document and the committed one agree on every display question
    /// the graph decides, at every point of a drag; a refused placement
    /// is said when the committed document lands, whatever refused it.
    /// Break that — let a gesture's edit change the graph — and
    /// committing a slider would take an in-flight probe away under
    /// the pointer holding it, saying nothing. The minting half is
    /// held rather than argued, by an assertion on the applied
    /// record in `DocSession::preview_gesture`; the rest is what
    /// `a_value_gesture_and_a_free_move_probe_do_not_disturb_each_other`
    /// pins, dragging both node-writing doors.
    ///
    /// Whether the overlap was ever DECIDED is a separate question and
    /// the record does not answer it: these four rows were carried
    /// forward from a tree where the `*FreeMove` operations were
    /// merely unguarded. What is established is that it is sound
    /// today, on the mechanism above.
    ///
    /// The whole policy is here, so that the set of operations a drag
    /// refuses can be READ rather than reconstructed from the
    /// dispatch: [`super::DocSession::perform`] consults this
    /// once, before dispatch, and no arm re-guards against the VALUE
    /// gesture with a table of its own. Six arms guard from a
    /// GESTURE's state: the `*FreeMove` quartet delegates to
    /// [`crate::display::DisplayState`], which refuses
    /// [`crate::display::DisplayFault::FreeMoveInFlight`] off its own
    /// state, and the two value-gesture begins delegate to
    /// [`crate::g1::Slot::begin`], which refuses
    /// [`Refusal::GestureInFlight`] off this one. That rule is rule 1
    /// and is held once for both drags, which is why no row here
    /// spells it.
    ///
    /// Four shapes of `true` sit in the table:
    ///
    /// - the ops that DRIVE the gesture ([`SessionOp::PreviewGesture`],
    ///   [`SessionOp::CommitGesture`],
    ///   [`SessionOp::PreviewVariableGesture`],
    ///   [`SessionOp::CommitVariableGesture`],
    ///   [`SessionOp::CancelGesture`]), which a guard would deadlock.
    ///   **Permitted here is not unconditional**: the four that name a
    ///   target are refused [`Refusal::WrongGesture`] from inside their
    ///   own arms when the target is not the open gesture's. That is a
    ///   question about a payload and this table is a function of the
    ///   operation alone, so it is answered where the gesture's state
    ///   is and not by a row here;
    /// - layer-3 moves that touch neither the document nor the history
    ///   ([`SessionOp::Select`], [`SessionOp::Hover`], the free-move
    ///   family, [`SessionOp::SetBodyOn`]) and the evaluation
    ///   controls ([`SessionOp::CancelEvaluation`],
    ///   [`SessionOp::Reevaluate`]);
    /// - [`SessionOp::Save`], which has TWO effects and this row is
    ///   about both. It writes the COMMITTED document, so it ignores a
    ///   preview that is not in it; and on a save-as whose parent
    ///   directory differs it rebinds the resolver and re-evaluates,
    ///   which submits the SHOWN document — mid-gesture, the scratch.
    ///   That second half acts on the preview the first half ignores.
    ///   What makes it safe is the door it goes through:
    ///   `DocSession::request_eval` submits a document and writes no
    ///   history state, so the drag's base and the committed history
    ///   are both untouched and the picture being dragged is the one
    ///   the new directory's references resolve for — the directory
    ///   rule following the file. That is a property of `request_eval`
    ///   and is asserted where it lives, not here. Whether a save
    ///   under an open drag should be permitted at all is a question
    ///   this table only records the current answer to.
    ///
    /// - the two doors that OPEN a value gesture
    ///   ([`SessionOp::BeginGesture`],
    ///   [`SessionOp::BeginVariableGesture`]). They are permitted here
    ///   and refused anyway, one layer down: `DocSession::start`
    ///   hands them to [`crate::g1::Slot::begin`], whose first rule refuses
    ///   [`Refusal::GestureInFlight`] off the very state this check
    ///   reads. A `false` row would be a second spelling of one
    ///   answer and would make the door's own arm unreachable — the
    ///   argument `permitted_during_free_move` makes for
    ///   [`SessionOp::BeginFreeMove`], which is the same rule about
    ///   the other drag.
    ///
    /// Everything else is refused, and all but one of those rows move
    /// the document, the history or the file the drag is previewing
    /// against — stated as "all but one" rather than as a count,
    /// because the count is a property of the enum and goes stale the
    /// day an operation joins it. [`SessionOp::ProveRange`] is the
    /// exception and moves none of them: it READS the shown document,
    /// which
    /// mid-drag is the scratch, so a range taken there would be a
    /// statement about a picture the drag is about to replace and
    /// would outlive it by one keystroke.
    #[must_use]
    pub fn permitted_during_value_gesture(&self) -> bool {
        match self {
            Self::Select(_)
            | Self::Follow(_)
            | Self::Hover(_)
            | Self::PreviewGesture { .. }
            | Self::CommitGesture { .. }
            | Self::PreviewVariableGesture { .. }
            | Self::CommitVariableGesture { .. }
            | Self::CancelGesture
            | Self::CancelEvaluation
            | Self::StopRange
            | Self::Reevaluate
            | Self::ReadFolder
            | Self::Save(_)
            | Self::Overwrite(_)
            | Self::SaveAnyway(SaveAct::Save | SaveAct::Overwrite, _)
            | Self::SetBodyOn { .. }
            | Self::ShowBefore { .. }
            | Self::SetSpaceHidden { .. }
            | Self::BeginGesture { .. }
            | Self::BeginVariableGesture { .. }
            | Self::BeginFreeMove { .. }
            | Self::PreviewFreeMove { .. }
            | Self::CommitFreeMove { .. }
            | Self::CancelFreeMove
            | Self::DeclineOffer { .. } => true,
            Self::DeleteNode { .. }
            | Self::RemoveConstraint { .. }
            | Self::IntoOwnSpace { .. }
            | Self::SetSlot { .. }
            | Self::SetSlotVariable { .. }
            | Self::ProveRange { .. }
            | Self::SetSlotUnit { .. }
            | Self::SetSlotExpression { .. }
            | Self::NegateSlot { .. }
            | Self::SetVariable { .. }
            | Self::Recount { .. }
            | Self::SetVariableUnit { .. }
            | Self::SetVariableText { .. }
            | Self::DeclareVar { .. }
            | Self::DeclareInto { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::Undo
            | Self::Redo
            | Self::Open(_)
            | Self::OpenHanded(_)
            | Self::SaveAsNewDocument(_)
            | Self::SaveAnyway(SaveAct::NewDocument, _)
            | Self::NewDocument { .. }
            | Self::AddMate { .. }
            | Self::SetBundle { .. }
            | Self::PlaceAndSetBundle { .. }
            | Self::AddProfile { .. }
            | Self::AddPath { .. }
            | Self::AddDatum { .. }
            | Self::DrawOnFace { .. }
            | Self::DrawOnDatum { .. }
            | Self::EditSteps { .. }
            | Self::AddExtrude { .. }
            | Self::AddRevolve { .. }
            | Self::AddTube { .. }
            | Self::AddHollowTube { .. }
            | Self::AddLoft { .. }
            | Self::AddSweep { .. }
            | Self::AddScrew { .. }
            | Self::AddBoolean { .. }
            | Self::AddSplit { .. }
            | Self::AddMirror { .. }
            | Self::EachMember(_)
            | Self::AddAssertion { .. }
            | Self::AssertQuieting { .. }
            | Self::AssertSolids { .. }
            | Self::AssertMould { .. }
            | Self::Place { .. }
            | Self::AddPattern { .. }
            | Self::AddFusedPattern { .. }
            | Self::AddFillet { .. }
            | Self::AddShell { .. }
            | Self::AddDraft { .. }
            | Self::AddChamfer { .. }
            | Self::AddPart { .. }
            | Self::AddInstance { .. }
            | Self::AcceptPartVersion { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetLoftMatch { .. }
            | Self::DrawFree { .. }
            | Self::SetOpeningMode { .. }
            | Self::Repick { .. }
            | Self::SetProduct { .. }
            | Self::AddToProduct { .. }
            | Self::ProductIntoWorld
            | Self::TakeFromProduct { .. }
            | Self::RepointPlacements { .. } => false,
            // A labelled creation is its creation, labelled.
            Self::CreateLabelled { creation, .. } => creation.op().permitted_during_value_gesture(),
        }
    }

    /// Whether this operation is permitted while a **free-move
    /// gesture** is in flight — the probe drag
    /// [`SessionOp::BeginFreeMove`] opens on
    /// [`crate::display::DisplayState`], the other of the session's
    /// two independent drags.
    ///
    /// # Why there are two tables and not one
    ///
    /// The two drags refuse DIFFERENT sets, so one predicate could
    /// only answer for both by refusing the union — and the union is
    /// wrong in both directions. A value gesture refuses every
    /// operation that moves the document, because it previews against
    /// a snapshot of it. A free move does not: a commit that lands
    /// under a probe is pruned against the new document and REPORTED
    /// ([`crate::display::PruneReport`]), which is a better answer
    /// than a refusal — the user learns the mate took their placement
    /// instead of being told to finish a drag they can finish for
    /// nothing.
    ///
    /// So this table refuses exactly the doors a prune cannot answer
    /// for: [`SessionOp::Open`] (from a path or handed over,
    /// [`SessionOp::OpenHanded`]) and [`SessionOp::NewDocument`]
    /// **replace** the document rather than moving it, and
    /// `DocSession::clear_for_new_document` then drops the whole
    /// display state — the in-flight drag with it, under the pointer
    /// still holding it. That is the half-acted state the value
    /// gesture's table refuses for, applied to the other drag for the
    /// same reason.
    ///
    /// **And a report is not available here as the alternative**, which
    /// is what settles the fork rather than taste. A withdrawal names
    /// a node or a space and carries a [`crate::display::DisplayFault`] about
    /// a document; at a replacement the only document left to ask is
    /// the incoming one, where a [`pncad::document::RecipeNodeId`]
    /// minted by the outgoing document's counter means something else
    /// or nothing. [`crate::display::DisplayState::clear`] states that
    /// argument in full. A door that can neither report truthfully nor
    /// act without destroying a gesture refuses.
    ///
    /// # What is NOT in this table
    ///
    /// The `*FreeMove` quartet is `true` here, and three of the four
    /// have to be: a begin, a preview, a commit and a cancel are how a
    /// drag is driven and ended, and refusing one would strand the
    /// gesture this refusal exists to protect.
    /// [`SessionOp::BeginFreeMove`] is the exception, and it is `true`
    /// because it is already answered one layer down —
    /// [`crate::display::DisplayState::begin_free_move`] refuses
    /// [`crate::display::DisplayFault::FreeMoveInFlight`] off its own
    /// state, with the same refusal this check raises. A second `false`
    /// row would be a second spelling of one answer. The value table
    /// says the same of its own two begins, so the argument is one
    /// rule about rule 1 rather than one table's exception.
    ///
    /// [`SessionOp::PreviewFreeMove`] and [`SessionOp::CommitFreeMove`]
    /// are `true` here and still refused
    /// [`crate::display::DisplayFault::WrongFreeMove`] when they name
    /// a node that is not the one being probed — the value
    /// gesture's rule, answered the same way and for the same reason:
    /// the question is about a payload against a state, and this table
    /// is a function of the operation alone.
    ///
    /// [`SessionOp::Save`] is `true`, as it is in the value table and
    /// for a narrower reason: a save writes the committed document and
    /// a free-move probe enters no history at all, so there is nothing
    /// of the drag for a save to write or to lose.
    #[must_use]
    pub fn permitted_during_free_move(&self) -> bool {
        match self {
            Self::Open(_) | Self::OpenHanded(_) | Self::NewDocument { .. } => false,
            Self::Select(_)
            | Self::Follow(_)
            | Self::Hover(_)
            | Self::PreviewGesture { .. }
            | Self::CommitGesture { .. }
            | Self::PreviewVariableGesture { .. }
            | Self::CommitVariableGesture { .. }
            | Self::CancelGesture
            | Self::CancelEvaluation
            | Self::StopRange
            | Self::Reevaluate
            | Self::ReadFolder
            | Self::Save(_)
            | Self::Overwrite(_)
            | Self::SaveAsNewDocument(_)
            | Self::SaveAnyway(..)
            | Self::SetBodyOn { .. }
            | Self::ShowBefore { .. }
            | Self::SetSpaceHidden { .. }
            | Self::BeginFreeMove { .. }
            | Self::PreviewFreeMove { .. }
            | Self::CommitFreeMove { .. }
            | Self::CancelFreeMove
            | Self::DeleteNode { .. }
            | Self::RemoveConstraint { .. }
            | Self::IntoOwnSpace { .. }
            | Self::SetSlot { .. }
            | Self::SetSlotVariable { .. }
            | Self::DeclineOffer { .. }
            | Self::ProveRange { .. }
            | Self::SetSlotUnit { .. }
            | Self::SetSlotExpression { .. }
            | Self::NegateSlot { .. }
            | Self::SetVariable { .. }
            | Self::Recount { .. }
            | Self::SetVariableUnit { .. }
            | Self::SetVariableText { .. }
            | Self::DeclareVar { .. }
            | Self::DeclareInto { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::BeginGesture { .. }
            | Self::BeginVariableGesture { .. }
            | Self::Undo
            | Self::Redo
            | Self::AddMate { .. }
            | Self::SetBundle { .. }
            | Self::PlaceAndSetBundle { .. }
            | Self::AddProfile { .. }
            | Self::AddPath { .. }
            | Self::AddDatum { .. }
            | Self::DrawOnFace { .. }
            | Self::DrawOnDatum { .. }
            | Self::EditSteps { .. }
            | Self::AddExtrude { .. }
            | Self::AddRevolve { .. }
            | Self::AddTube { .. }
            | Self::AddHollowTube { .. }
            | Self::AddLoft { .. }
            | Self::AddSweep { .. }
            | Self::AddScrew { .. }
            | Self::AddBoolean { .. }
            | Self::AddSplit { .. }
            | Self::AddMirror { .. }
            | Self::EachMember(_)
            | Self::AddAssertion { .. }
            | Self::AssertQuieting { .. }
            | Self::AssertSolids { .. }
            | Self::AssertMould { .. }
            | Self::Place { .. }
            | Self::AddPattern { .. }
            | Self::AddFusedPattern { .. }
            | Self::AddFillet { .. }
            | Self::AddShell { .. }
            | Self::AddDraft { .. }
            | Self::AddChamfer { .. }
            | Self::AddPart { .. }
            | Self::AddInstance { .. }
            | Self::AcceptPartVersion { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetLoftMatch { .. }
            | Self::DrawFree { .. }
            | Self::SetOpeningMode { .. }
            | Self::Repick { .. }
            | Self::SetProduct { .. }
            | Self::AddToProduct { .. }
            | Self::ProductIntoWorld
            | Self::TakeFromProduct { .. }
            | Self::RepointPlacements { .. } => true,
            Self::CreateLabelled { creation, .. } => creation.op().permitted_during_free_move(),
        }
    }

    /// **Whether this operation is a create gesture, which selects the
    /// node its noun names** (`crates/viewer/README.md`, "A create
    /// gesture commits the node"): the chrome selects
    /// [`OpOutcome::made`] once the op lands, so the node's edit surface
    /// opens on it. Every creation is one ([`Self::creates_a_node`])
    /// but two: the one that answers a finding, and Place, whose edit
    /// surface is the placement editor, open on what it made.
    #[must_use]
    pub fn selects_what_it_makes(&self) -> bool {
        match self {
            Self::CreateLabelled { creation, .. } => creation.op().selects_what_it_makes(),
            // A finding's button (`crate::recourse`): the person is
            // reading the finding, and asked for no node.
            Self::AssertQuieting { .. } => false,
            op => op.creates_a_node(),
        }
    }

    /// **Whether this operation puts another document under the
    /// session**, when it lands: the doors that run
    /// `DocSession::clear_for_new_document`. Everything the viewer
    /// holds about the outgoing document is owed a reset by exactly
    /// these, and a refusal raised before one says nothing about the
    /// ids of the document after it.
    ///
    /// Every operation is listed, so a new one is sorted here by
    /// whoever adds it.
    #[must_use]
    pub fn replaces_the_document(&self) -> bool {
        match self {
            Self::Open(_) | Self::OpenHanded(_) | Self::NewDocument { .. } => true,
            Self::Select(_)
            | Self::Follow(_)
            | Self::Hover(_)
            | Self::PreviewGesture { .. }
            | Self::CommitGesture { .. }
            | Self::PreviewVariableGesture { .. }
            | Self::CommitVariableGesture { .. }
            | Self::CancelGesture
            | Self::CancelEvaluation
            | Self::StopRange
            | Self::Reevaluate
            | Self::ReadFolder
            | Self::Save(_)
            | Self::Overwrite(_)
            | Self::SaveAsNewDocument(_)
            | Self::SaveAnyway(..)
            | Self::SetBodyOn { .. }
            | Self::ShowBefore { .. }
            | Self::SetSpaceHidden { .. }
            | Self::BeginFreeMove { .. }
            | Self::PreviewFreeMove { .. }
            | Self::CommitFreeMove { .. }
            | Self::CancelFreeMove
            | Self::DeleteNode { .. }
            | Self::RemoveConstraint { .. }
            | Self::IntoOwnSpace { .. }
            | Self::SetSlot { .. }
            | Self::SetSlotVariable { .. }
            | Self::DeclineOffer { .. }
            | Self::ProveRange { .. }
            | Self::SetSlotUnit { .. }
            | Self::SetSlotExpression { .. }
            | Self::NegateSlot { .. }
            | Self::SetVariable { .. }
            | Self::Recount { .. }
            | Self::SetVariableUnit { .. }
            | Self::SetVariableText { .. }
            | Self::DeclareVar { .. }
            | Self::DeclareInto { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::BeginGesture { .. }
            | Self::BeginVariableGesture { .. }
            | Self::Undo
            | Self::Redo
            | Self::AddMate { .. }
            | Self::SetBundle { .. }
            | Self::PlaceAndSetBundle { .. }
            | Self::AddProfile { .. }
            | Self::AddPath { .. }
            | Self::AddDatum { .. }
            | Self::DrawOnFace { .. }
            | Self::DrawOnDatum { .. }
            | Self::EditSteps { .. }
            | Self::AddExtrude { .. }
            | Self::AddRevolve { .. }
            | Self::AddTube { .. }
            | Self::AddHollowTube { .. }
            | Self::AddLoft { .. }
            | Self::AddSweep { .. }
            | Self::AddScrew { .. }
            | Self::AddBoolean { .. }
            | Self::AddSplit { .. }
            | Self::AddMirror { .. }
            | Self::EachMember(_)
            | Self::AddAssertion { .. }
            | Self::AssertQuieting { .. }
            | Self::AssertSolids { .. }
            | Self::AssertMould { .. }
            | Self::Place { .. }
            | Self::AddPattern { .. }
            | Self::AddFusedPattern { .. }
            | Self::AddFillet { .. }
            | Self::AddShell { .. }
            | Self::AddDraft { .. }
            | Self::AddChamfer { .. }
            | Self::AddPart { .. }
            | Self::AddInstance { .. }
            | Self::AcceptPartVersion { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetLoftMatch { .. }
            | Self::DrawFree { .. }
            | Self::SetOpeningMode { .. }
            | Self::Repick { .. }
            | Self::SetProduct { .. }
            | Self::AddToProduct { .. }
            | Self::ProductIntoWorld
            | Self::TakeFromProduct { .. }
            | Self::RepointPlacements { .. } => false,
            Self::CreateLabelled { creation, .. } => creation.op().replaces_the_document(),
        }
    }
}

/// **The plane a split cuts along or a mirror reflects across**
/// ([`SessionOp::AddSplit`], [`SessionOp::AddMirror`]), or a draft keeps
/// fixed ([`SessionOp::AddDraft`]).
#[derive(Debug, Clone, PartialEq)]
pub enum ToolPlane {
    /// A face, read as its plane on the body it was picked on
    /// (`crate::placement::plane_of`).
    Face(FaceSelection),
    /// A plane read as written: a `Plane` variable, or a frame's
    /// coordinate plane read through its role.
    Read(pncad::document::pose::RoleRead<Operand>),
}

/// **Which way a pull square to a plane runs**, against the plane's own
/// normal: a face's points out of its body, a frame's along its `z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullSense {
    /// Along the normal.
    AlongTheNormal,
    /// Against it: from a face, into the body it is on.
    AgainstTheNormal,
}

impl PullSense {
    /// **The way a draft's pull runs off the plane picked for it**: into
    /// the body `drafted` off a face `on` it, so that the part narrows
    /// going away from the face, and along the normal of any other plane.
    pub(crate) fn off(
        on: Option<crate::nodes::DrawnBody>,
        drafted: Option<crate::nodes::DrawnBody>,
    ) -> Self {
        if on.is_some() && on == drafted {
            Self::AgainstTheNormal
        } else {
            Self::AlongTheNormal
        }
    }
}

/// **Where a [`ToolPlane`] lies**
/// ([`crate::session::DocSession::plane_taken`]), in its space's
/// coordinates.
#[derive(Debug, Clone, Copy)]
pub struct TakenPlane {
    /// The space it is read in.
    pub space: Option<VarId>,
    /// The point of it nearest that space's origin.
    pub foot: pncad::geom_core::Point3<f64>,
    /// Its unit normal.
    pub normal: pncad::geom_core::Vec3<f64>,
}

/// **What a new screw climbs about** ([`SessionOp::AddScrew`]).
#[derive(Clone, Debug, PartialEq)]
pub enum ScrewAbout {
    /// A line in the section's plane, the section's x or y axis moved.
    Line(pncad::document::Pose2Def<Formula>),
    /// The line square to a profile's plane that crosses it at this x and
    /// y: a bar that twists.
    Across([Formula; 2]),
}

/// **What a re-pick writes into its slot** ([`SessionOp::Repick`]), as
/// the tool that inserts the node holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Repicked {
    /// A body or a profile, as a seat reads it: a family's member at
    /// its indices (`xs[i]`), which the commit writes with the read.
    Read(pncad::document::BodyRead<Formula>),
    /// A plane, read as a split's is ([`ToolPlane`]).
    Plane(ToolPlane),
    /// A draft's pull: the direction square to `plane` that runs `sense`.
    Pull {
        /// The plane it is square to.
        plane: ToolPlane,
        /// Which way along its normal.
        sense: PullSense,
    },
    /// A face, or a body read whole, read as an assertion's seat is
    /// ([`AssertedSeat`]); the face a profile is drawn on is read as its
    /// chart, a face it traces on the body it was picked on.
    Seat(AssertedSeat),
    /// A frame the document defines, read as it is: the datum a profile
    /// is drawn on, by its frame.
    Frame(VarId),
    /// The line a revolve or a screw turns about, whole: along a piece of its
    /// profile, or one of the profile's axes moved.
    Line(pncad::document::Pose2Def<Formula>),
    /// What a shell opens of one body, by name, and how its walls end
    /// there; the body closed, where that is nothing.
    Opening {
        /// The body hollowed.
        target: RecipeNodeId,
        /// The faces opened, and the mode.
        open: Option<Opening<OpenFaces<StableName>>>,
    },
    /// Entities picked on one body, by name: a blend's edges or a draft's
    /// walls, read as their insert reads them.
    Entities {
        /// The node the entities were picked on.
        target: RecipeNodeId,
        /// The entities, by name.
        names: Vec<StableName>,
    },
}

/// **One seat of an assertion** ([`SessionOp::AddAssertion`]).
#[derive(Debug, Clone, PartialEq)]
pub enum AssertedSeat {
    /// A body read, where it is drawn; a clearance reads all of its
    /// faces.
    Body(Operand),
    /// A face, read on the body it was picked on.
    Face(FaceSelection),
    /// **A reference a check's finding carries**, as the kernel minted
    /// it for the measure to read ([`pncad::document::QuietingRef`]): a
    /// selection of one name in the body read plainly, a pose read off
    /// it, or a variable. Only the kernel mints one, so a seat cannot be
    /// built from a finding's raw cell name, which is keyed by the `⊔`
    /// that gathered it and would be admitted and then fail to resolve.
    Minted(pncad::document::QuietingRef),
}

/// **What an assertion claims** ([`SessionOp::AddAssertion`]): the
/// measure over its two seats and how it is bounded.
#[derive(Debug, Clone, PartialEq)]
pub enum AssertedClaim {
    /// `clearance(a, b)` within the bounds, each a length.
    Clearance(pncad::document::ClearanceBounds<Formula>),
    /// The output of the measure `measure` names, over the two seats in
    /// order (a `Gap`'s outer then inner), related to the bound
    /// (`pncad::document::Claim::Value`). A count of solids reads one
    /// seat and is [`SessionOp::AssertSolids`].
    Value {
        /// The measure between the two seats.
        measure: pncad::document::PairMeasure,
        /// How the output must relate to the bound.
        relation: pncad::document::AssertionRelation,
        /// The bound, in the output's dimension.
        bound: Formula,
    },
}

/// **What a claim about a mould claims** ([`SessionOp::AssertMould`]), its
/// faces by the names they were picked by.
#[derive(Debug, Clone, PartialEq)]
pub enum MouldClaim {
    /// That the whole body releases.
    Releases {
        /// A face of it, which says which member where the node is a
        /// pattern.
        on: StableName,
    },
    /// That faces of it have a least draft.
    LeastDraft {
        /// The faces, which freeze at the insert.
        faces: Vec<StableName>,
        /// The angle asked.
        angle: Formula,
    },
}

/// **An operation that creates a node** — the only operation
/// [`SessionOp::CreateLabelled`] labels, so a label can never be handed
/// to an operation that has no node to give it.
#[derive(Clone, Debug, PartialEq)]
pub struct Creation(Box<SessionOp>);

impl Creation {
    /// `op` as a creation, or `op` back when it creates no node.
    ///
    /// # Errors
    ///
    /// The operation itself, when it is not one of the creating
    /// operations.
    pub fn of(op: SessionOp) -> Result<Self, Box<SessionOp>> {
        let op = Box::new(op);
        if op.creates_a_node() {
            Ok(Self(op))
        } else {
            Err(op)
        }
    }

    /// The creating operation.
    #[must_use]
    pub fn op(&self) -> &SessionOp {
        &self.0
    }

    /// The creating operation, unwrapped.
    #[must_use]
    pub fn into_op(self) -> SessionOp {
        *self.0
    }
}

/// What an operation did.
#[derive(Debug, Default)]
pub struct OpOutcome {
    /// The edits that entered the history, in the order they applied
    /// — exactly one for a gesture's whole drag.
    pub committed: Vec<DocEdit<ProfileProgram>>,
    /// The edits evaluated against scratch state and NOT recorded.
    pub previewed: Vec<DocEdit<ProfileProgram>>,
    /// **The ids this operation's inserts MINTED**, in the order the
    /// action applied them — empty for every operation that inserted
    /// nothing.
    ///
    /// The `EditRecord::minted` the edit door already answers with,
    /// carried out to the chrome instead of being dropped at the
    /// session's edge. A form that has just committed a node it will
    /// go on referring to has no other way to learn its id: a
    /// `DocEdit::InsertNode` carries the payload and not the id, and
    /// reading "the last node in document order" would be a guess
    /// about an action nobody promised inserts only one thing.
    pub minted: Vec<RecipeNodeId>,
    /// **The node a creation made**, the one a label or a form is
    /// about — the creating door's own answer, so a placement or a
    /// `new_space()` the same action minted beside it is never taken for
    /// it. `None` for every operation that is no creation.
    pub made: Option<RecipeNodeId>,
    /// **The selection this operation asks for**: the node a create
    /// gesture made ([`SessionOp::selects_what_it_makes`]), or what an
    /// undo or a redo goes back to. The holder performs it
    /// ([`super::DocSession::select_as_asked`]) where nothing it holds
    /// would be lost by it.
    pub selects: Option<Selection>,
    /// Why nothing (or nothing more) happened.
    pub refusal: Option<Refusal>,
    /// What this operation's document transition WITHDREW from the
    /// display state — the prune's own report, carried rather than
    /// copied out field by field.
    ///
    /// **The three kinds and the argument for wording them apart are
    /// [`PruneReport`]'s**, stated once where the prune fills them in.
    /// They were re-declared here for a while, with the same element
    /// types and the same reasons written twice; what that bought was
    /// a second place a fourth kind had to be added, and what it cost
    /// is that neither copy was the place the kind is RENDERED. The
    /// rendering door is [`crate::frame::Withdrawal::all`], which
    /// destructures this report, so a fourth kind now reds at the
    /// sentence that has to word it.
    ///
    /// Empty on every operation that moved no document — a refusal, a
    /// selection, a hover — because there was no transition to prune
    /// against.
    pub withdrawn: PruneReport,
    /// **What the committed edits did that the user did not ask for by
    /// name** — the edit door's `Applied::maintenance`, every row of
    /// every edit the action applied, in the order they applied and
    /// each edit's rows in the door's own order.
    ///
    /// The log keeps the edits alone (replay re-applies them, and each
    /// re-derives its rows), so this is the one place the rows —
    /// a name stranded or rewritten in place, an appearance key
    /// stranded — leave the session. The chrome words them through
    /// [`crate::frame::outcome_notices`].
    ///
    /// **Net over the action, not per edit.** One action can apply
    /// several edits (a cascade delete, a profile on a new frame), and
    /// a row an earlier edit reported can be made moot by a later one — a strand the action went on to repair or whose
    /// carrier it deleted, a name it moved
    /// twice. The rows are netted by the action's
    /// `pncad::document::Recording`, which states which survive,
    /// so this holds what is true of the document the action ended at.
    ///
    /// Empty on every operation that committed nothing, and on a
    /// gesture's previews: a preview enters no history, so nothing it
    /// did has happened yet.
    pub maintenance: Vec<Maintenance>,
    /// **The file a save wrote** ([`Saved`]): `None` for every operation
    /// that is no save, and for one refused.
    pub saved: Option<Saved>,
    /// **What the document's saved layout came to** — the frames an
    /// open could not restore and why, or a layout an open could not
    /// read or a save could not write ([`crate::layout`]). Neither
    /// refuses the open or the save: the document file never depends on
    /// its layout, so the document is opened or saved all the same and
    /// this says what of its layout was not.
    ///
    /// Empty on every operation but [`SessionOp::Open`],
    /// [`SessionOp::Save`], [`SessionOp::Overwrite`],
    /// [`SessionOp::SaveAsNewDocument`] and [`SessionOp::SaveAnyway`].
    pub layout: LayoutReport,
    /// **What of the document's history the folder did not read or
    /// keep** ([`crate::history::HistoryNotice`]): at an open, a
    /// history not read or node files passed over; at an action, a
    /// folder that refused to keep it, said at every action it refuses.
    /// Neither refuses the open or the action: the head depends on
    /// nothing else (GUI-DESIGN GQ3).
    pub history: Option<crate::history::HistoryNotice>,
    /// **A handed-over file's name the document could not take**
    /// ([`SessionOp::OpenHanded`]): it opened untitled.
    pub unnamed: Option<Unnamed>,
}

/// **The file a save wrote**, said as other done things are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The file, as a label names it.
    pub file: String,
    /// Whether it holds the document under an identity of its own, which
    /// is now the document on screen ([`SessionOp::SaveAsNewDocument`]).
    pub as_new: bool,
}

impl core::fmt::Display for Saved {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let as_new = if self.as_new {
            " as a new document"
        } else {
            ""
        };
        write!(f, "saved {}{as_new}", self.file)
    }
}

/// **A file's name that no document may have**, and why, in the words
/// **New…** refuses it in ([`Refusal::new_document_name`]).
#[derive(Debug)]
pub struct Unnamed {
    /// The file's name.
    pub file: String,
    /// What refused it.
    pub refused: Refusal,
}

impl core::fmt::Display for Unnamed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} opened as an untitled document: {}",
            self.file, self.refused
        )
    }
}

/// **Who holds the committed document as it stands**
/// ([`super::DocSession::kept`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// Nobody, and there is nothing to hold: the document the session
    /// began with, as it began.
    Untouched,
    /// The file it was read from or written to.
    File,
    /// Its folder's history: opening its file again, and Undo or Redo
    /// from there, brings it back.
    Folder,
    /// Only a file handed to the browser, which does not say whether
    /// the person has it.
    Handed,
    /// Nobody: it holds changes no file does.
    Nowhere,
}

/// **What a save at the document's own file meets there**
/// ([`super::DocSession::file_stands`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileStands {
    /// The version this session last read or wrote: the save replaces it.
    AsRead,
    /// Another writer's version: the save is refused, with this choice.
    Moved(super::HeadChoice),
    /// No version of the document that can be read.
    Unread,
}

impl OpOutcome {
    pub(super) fn refused(refusal: Refusal) -> Self {
        Self {
            refusal: Some(refusal),
            ..Self::default()
        }
    }

    /// Every withdrawal a prune reported, on the outcome that carries
    /// it to the chrome.
    ///
    /// **Nothing is copied out.** This used to destructure the report
    /// into three fields of the same names, so that a fourth kind was
    /// E0027 at the COPY; the copy is gone and with it the second
    /// declaration, and the exhaustiveness sits at
    /// [`crate::frame::Withdrawal::all`] instead — the call that has
    /// to word the kind, which is where a missed one was actually
    /// reaching the user unworded.
    pub(super) fn from_prune(withdrawn: PruneReport) -> Self {
        Self {
            withdrawn,
            ..Self::default()
        }
    }
}

/// **One cancel door**: a gesture's exit that is NOT the widget the
/// gesture was opened on.
///
/// A gesture's ordinary exit is the release event on the field that
/// opened it ([`crate::widgets::drag_gesture_ops`]'s `drag_stopped`
/// arm), and that exit exists only on a frame the field is drawn.
/// `DocSession::slot_rows` answers nothing for a selection whose
/// standing is not live, so a slot drag whose own preview lands an
/// evaluation its picked face does not survive loses its only door
/// under the pointer still holding it: no release operation is
/// emitted, the gesture stays open with no pointer behind it, and
/// [`Refusal::GestureInFlight`] then answers every operation that
/// moves the document. A cancel door is the remedy it names, and a
/// refusal naming no door would name a remedy with nothing behind it.
///
/// **A door is drawn while its gesture is in flight, and only then**:
/// the toolbar is where a cancel goes, and a cancel with nothing to
/// cancel is chrome a reader at rest has to read past. Whether it is in
/// flight is [`CancelDoor::blocked`], the refusal its own operation
/// gives with no gesture open — the operation's answer, not a second
/// test beside it.
#[derive(Debug)]
pub struct CancelDoor {
    /// What the control is called.
    pub label: &'static str,
    /// The operation a click emits.
    pub op: SessionOp,
    /// `None` while the gesture this door closes is in flight — the
    /// one state the door can act in, and the one state it is drawn
    /// in — and otherwise the refusal [`CancelDoor::op`] answers with.
    pub blocked: Option<Refusal>,
}

impl CancelDoor {
    /// One door, from the gesture's own in-flight state and the
    /// refusal its operation gives when there is no gesture.
    ///
    /// **Both doors are composed here rather than spelled twice.** The
    /// two gestures are held by different values, opened by different
    /// operations and refuse in different vocabularies; that a cancel
    /// is available exactly while its gesture is in flight, and says
    /// the operation's own refusal otherwise, is the part that is not
    /// a difference.
    pub(super) fn of(
        label: &'static str,
        op: SessionOp,
        in_flight: bool,
        refused: Refusal,
    ) -> Self {
        Self {
            label,
            op,
            blocked: (!in_flight).then_some(refused),
        }
    }
}
