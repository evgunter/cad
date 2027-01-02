//! The DocEdit vocabulary v1 and the pure `apply` (spec D2 + D6).
//!
//! `apply` returns a NEW document value; the input is untouched.
//! Undo/redo is keeping prior values — no edit destroys history at
//! this layer (spec D2). No edit records a frame (A11 (2)), so replay
//! is the edits alone ([`apply_replayed`]): pure over the log (spec
//! D7), and never a solve.

use std::collections::BTreeSet;

use crate::appearance::{Attr, AttrKind};
use crate::distribution::{Distribution, DistributionFault};
use crate::doc::Reader;
use crate::doc::{
    DisplayUnitRefusal, DistributionRefusal, Doc, ExpansionFault, FreeValue, FreeVar, NameCarrier,
    VarName, VarReadFault,
};
use crate::expr::Unlowered;
use crate::expr::{Dimension, DimensionError, Expr, ExprPath};
use crate::formula::{Formula, FreshFault, LowerFault, NameFault, SlotRoot};
use crate::meta::{MetaValue, MetaVersionError};
use crate::names::EntityKind;
use crate::node::{
    AssertionBoundFault, Node, RecipeNodeId, SlotDimension, SlotDimensionFault, SlotId, StableName,
    StepId,
};
use crate::say;
use crate::sentence;
use crate::spoken::{Said, SaidNode, Say, Sentence, Speaker, SpokenName, SpokenNode, SpokenVar};
use crate::var::{Computed, FreshEntry, Var, VarDecl, VarDef, VarId, VarKind, VarRef, WrittenDef};
use geom_core::Tol;

/// **What [`DocEdit::SetParam`] writes into a slot**: a formula at a
/// scalar slot, a read at an operand ([`SlotId::kind`] says which a
/// slot takes). A read at a scalar slot is the formula of that one
/// variable.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SlotValue {
    /// An expression, lowered to the variable the slot reads.
    Formula(Formula),
    /// A read of a variable as written, with its role or its indices.
    Read(crate::SeatRead),
}

impl From<Formula> for SlotValue {
    fn from(formula: Formula) -> Self {
        Self::Formula(formula)
    }
}

impl<R: Into<crate::SeatRead>> From<R> for SlotValue {
    fn from(read: R) -> Self {
        Self::Read(read.into())
    }
}

/// The recorded edit vocabulary (spec D6): a closed set of intents over
/// a document value, every arm plain data, applied by the pure
/// [`apply`] (spec D2), which answers a new document and leaves its
/// input untouched. The set has three shapes. Structural edits over
/// nodes, their slots and the bundles that pin placements
/// (`InsertNode`, `DeleteNode`, `SetMembers`, `SetProgram`,
/// `SetParam`, `SetStructuralParam`, `SetExpression`,
/// `AddConstraint`, `RemoveConstraint`, `UpdateReference`). The
/// variable family: `DeclareVar`, which mints a variable, `DefineVar`,
/// which replaces its definition, the carry-forward doors, each
/// moving ONE field of a free variable and keeping the rest
/// (`SetVarValue`, `SetVarUnit`, `SetVarDistribution`), `RenameVar`,
/// which gives or clears its name and moves no reader, and
/// `DeleteVar`, which removes it and leaves its readers unresolved
/// (VR7); [`CarryForwardDoor`] names each door after the declare in a
/// refusal. The explicit repairs
/// and the document's
/// presentation state: `Rebind`, the ONLY name repair — the
/// automatic-rebinding policy menu is empty by ratified decision
/// (NAMING-DESIGN N5); `SetTolerance`, the recorded ε; and the appearance
/// and metadata pairs (`SetAppearance`/`ClearAppearance`,
/// `SetAppearanceMeta`/`ClearAppearanceMeta`, spec D7), and `SetLabel`, a
/// node's label. Each arm's own doc states what it does and what it
/// refuses; every refusal is a typed [`EditError`].
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(
    serialize = "P::Authored: serde::Serialize",
    deserialize = "P::Authored: serde::Deserialize<'de>"
))]
pub enum DocEdit<P: crate::program::ProfilePayload> {
    /// Insert a node; the new [`RecipeNodeId`] is minted from the
    /// document's mint chain ([`crate::mint::Mint`]) and returned in the
    /// [`EditRecord`]. Input refs must resolve to EXISTING nodes —
    /// which is also why insertion can never create a cycle.
    InsertNode {
        /// The node payload (data only, spec D3), boxed: a whole node,
        /// a mate's two frames included, is many times every other
        /// arm, and a history is a `Vec` of edits.
        node: Box<Node<P::Authored, Formula>>,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// Delete a node, and the variables it defines as outputs with it;
    /// the id is never reused afterwards (D3). Nothing is refused (D10:
    /// deleting a variable leaves its readers unresolved, typed, never
    /// re-pointed): the record reports what the delete stranded. Each
    /// live operand still reading one of the node's outputs rides it as
    /// a [`Maintenance::StrandedRead`]; each surviving payload name the
    /// node minted (DM7) as a [`Maintenance::Strand`]; and each
    /// appearance key whose name the node minted, or whose body read it
    /// defined, as a [`Maintenance::StrandedAppearance`].
    DeleteNode {
        /// The node to delete.
        id: RecipeNodeId,
    },
    /// **Replace a node's whole LIST input** (DM4) — a union's, an
    /// intersect's or an assemble's `Bodies` argument, a subtract's
    /// tools, or a loft's section reads re-pointed
    /// in place: the slot door
    /// ([`DocEdit::SetParam`] with a [`SlotValue::Read`]) on a list. The
    /// new list is stated in full, so nothing is inferred about which of
    /// the old entries survived, moved or was meant.
    ///
    /// Every check the insert door makes of a node's reads is made
    /// here, of the REWRITTEN node, through the same functions: each
    /// entry's lowering at its seat's kind ([`EditError::UnresolvedInput`],
    /// [`EditError::SlotVarKind`]; a family spelled beside a body is read
    /// whole there, its members joining the list, D10 `[repetition]`),
    /// acyclicity ([`EditError::WouldCycle`]), and one space
    /// over every entry ([`EditError::SpaceMismatch`], D10
    /// `[placement.spaces]`). A loft's sections are spelled, so a family
    /// there refuses [`EditError::LoftSectionsSpelled`], and each keeps
    /// its station, so a different count refuses
    /// [`EditError::LoftSectionCount`]: [`DocEdit::SetLoftSections`]
    /// adds, drops or reorders them. A node with no list input refuses
    /// [`EditError::SetMembersOnNonList`].
    SetMembers {
        /// The node whose list is replaced.
        node: RecipeNodeId,
        /// The whole new argument, in order (D9: the order is data),
        /// each read lowered as [`DocEdit::SetParam`]'s read is, and
        /// each index of an indexed member as a slot's formula.
        members: crate::Bodies<Formula>,
    },
    /// **Write a loft's sections whole, each with its station, and the
    /// match they join by**: the edit that adds, drops or reorders a
    /// loft's sections, since a section after the first stands where its
    /// station puts it and [`DocEdit::SetMembers`] has none to give one,
    /// and the edit that rewrites the match, since a strut ends once on
    /// every section and so is written with them. Both are stated in
    /// full, as [`Node::Loft`] holds them; the degree is kept.
    ///
    /// The rewritten loft is lowered by the insert door's own
    /// lowering (`lower_authored`) and written under the checks every
    /// door that writes a node makes (`check_written_node`), so this
    /// edit admits a loft exactly where `InsertNode` would: a read that
    /// is not a profile refuses [`EditError::SlotVarKind`], a station
    /// move of the wrong dimension [`EditError::SlotDimensionMismatch`],
    /// and a shape no evaluation can loft [`EditError::LoftShape`]. A
    /// node that is not a loft refuses
    /// [`EditError::SetLoftSectionsOnNonLoft`].
    ///
    /// **Which sections are the old ones** is stated on each section,
    /// as `SetProgram`'s `ids` states its steps: `first_id` and each
    /// [`crate::LoftSection::id`] is the [`crate::SectionId`] of the old
    /// section it KEEPS, or `None` for a section it adds, which the door
    /// mints. A loft's walls, seams and rings are named by their
    /// sections' ids (`names/README.md`, N1), so a kept section's names
    /// keep their spelling wherever it moves. A kept id must be a
    /// section of the loft and stand for one section
    /// ([`EditError::SectionIdsRefused`]). The struts of `matching` state
    /// the same by [`crate::LoftStrut::id`], held to the same rule
    /// ([`EditError::StrutIdsRefused`]).
    SetLoftSections {
        /// The loft.
        node: RecipeNodeId,
        /// The first section's profile.
        first: crate::Operand,
        /// The id of the old section the first section keeps, or `None`
        /// for a new one.
        first_id: Option<crate::SectionId>,
        /// The sections after the first, in skin order, each with its
        /// station and the id it keeps.
        then: Vec<crate::LoftSection<crate::Operand, Formula>>,
        /// Which points of the sections join, each strut with the id it
        /// keeps.
        matching: crate::LoftMatch<Formula>,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// **Replace a live profile node's PROGRAM whole** — its loops,
    /// their verbs, order and count, arc modes, sides, windings,
    /// target forms, a split circle's `n` — validated once, as one
    /// edit (V2, `crates/profile/README.md`: structure changes only by
    /// this edit). The plane is NOT carried and does not move: it is
    /// the profile's one DAG input (`Node::Profile(p) =>
    /// p.plane_input()`), and DM6 rules that no edit rewires a live
    /// node's inputs — the only rewiring edit is
    /// [`DocEdit::SetMembers`] over a list, and this is not that.
    ///
    /// The new program is stated in full, [`DocEdit::SetMembers`]'s
    /// shape, and so is which of its steps are the old ones: `ids`
    /// gives each new step the [`StepId`] of the old step it KEEPS, or
    /// `None` for a step it adds, which the door mints from the
    /// document's mint chain (`names/README.md`, "N1, the profile
    /// pieces"). The door is told, never guesses. A kept id must be a
    /// step of the program the node holds and stand for one step
    /// ([`EditError::StepIdsRefused`]).
    ///
    /// Every check [`DocEdit::InsertNode`] makes of a profile is made
    /// here, of the REWRITTEN node, through the same functions: the
    /// slot walk (`check_node_slots` — dimensions and document
    /// parameter references over every argument of every loop), then
    /// resolve + replay + validate under the current parameter
    /// environment ([`EditError::ProfileProgramRefused`]). Before any
    /// of that the ids' shape is checked, so a program is never
    /// replayed for an edit that could not have been honoured.
    ///
    /// **The names.** A name on a profile piece spells the piece's
    /// step id and role, so a kept step's names keep denoting its
    /// pieces wherever the new program draws them: nothing is
    /// rewritten. A step the new program does not keep takes its id
    /// with it — the id is never minted again — so every name on it
    /// keeps its spelling, resolves `Vanished`, and is reported
    /// [`Maintenance::Strand`] / [`Maintenance::StrandedAppearance`]
    /// exactly as a delete reports it (DM7: the subject is the edit
    /// that removes a name's referent, of which the delete is one).
    /// So is a name on a kept step's piece that the new program does
    /// not draw under the current parameters and the old one did, or
    /// could not be replayed to say — a fillet inserted or moved before
    /// a leg takes the leg's segment (`names/README.md`, "Undrawn pieces
    /// vanish rather than alias").
    ///
    /// A program byte-identical to the current one, keeping every
    /// step, is legal and reports nothing.
    ///
    /// **The plane cannot be carried**, which is the whole of DM6's
    /// claim here, pinned where a claim about types belongs — the
    /// variant has no such field, so an edit that tried to move it
    /// does not compile:
    ///
    /// ```compile_fail,E0560
    /// let _: editor_core::DocEdit<editor_core::ProfileProgram> =
    ///     editor_core::DocEdit::SetProgram {
    ///         node: editor_core::RecipeNodeId::new(0, 1),
    ///         plane: editor_core::RecipeNodeId::new(0, 0),
    ///         loops: Vec::new(),
    ///         ids: Vec::new(),
    ///     };
    /// ```
    SetProgram {
        /// The profile node whose program is replaced.
        node: RecipeNodeId,
        /// The whole new program, its loops in any order, every loop
        /// stated in full.
        loops: Vec<crate::program::LoopEntry<Formula>>,
        /// Per new loop, per step in program order: the id of the old
        /// step it keeps, or `None` for a new step.
        ids: Vec<Vec<Option<StepId>>>,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// **Write a live profile's frame whole** ([`crate::DrawnOn`]): the
    /// frame it is drawn on and the faces it traces, or `None` for a free
    /// profile. The one door that puts a free profile on a frame, or
    /// takes a profile off its frame; a frame alone is re-pointed by
    /// [`DocEdit::SetParam`] at [`crate::OperandSlot::Frame`], which
    /// keeps the traced faces.
    ///
    /// Each read is lowered at its seat's kind, a `Frame` and `Face`
    /// selections, and the rewritten node passes every check the insert
    /// door makes of a node ([`check_written_node`]): a step that reads
    /// a trace the new `on` does not hold, with the profile drawn on no
    /// frame or past the faces it traces, is refused there
    /// ([`EditError::ProfileProgramRefused`] with its
    /// [`crate::ProgramRefusal::Trace`]), as an insert refuses it. A frame
    /// that reads the profile, through its reads or through a space it
    /// reads by name, is refused [`EditError::WouldCycle`]. A move is not a
    /// re-point of any reader: every reader of the profile is built in
    /// its new space. The write reports the payload names it strands, as
    /// an operand write does.
    SetDrawnOn {
        /// The profile node.
        node: RecipeNodeId,
        /// The frame and the traced faces, or `None` for a free profile.
        on: Option<crate::DrawnOn<crate::Operand>>,
    },
    /// **Write what a live shell opens, whole** ([`crate::ShellOpen`]):
    /// the faces with the mode its walls end in beside them, or the body
    /// of a closed shell. The one door that changes the mode, and the one
    /// that opens a closed shell or closes an opened one; the faces alone
    /// are re-pointed by [`DocEdit::SetParam`] at
    /// [`crate::OperandSlot::Open`], which keeps the mode. An edit that
    /// changes the mode alone reads the selection the shell holds.
    ///
    /// The rewritten node passes every check the insert door makes of a
    /// node ([`check_written_node`]). A mode that is not built is no fault
    /// of the document, and evaluation refuses it by name
    /// ([`topo::ShellError::ModeNotBuilt`]). The write reports the payload
    /// names it strands, as an operand write does.
    SetShellOpen {
        /// The shell node.
        node: RecipeNodeId,
        /// The faces and their mode, or the body of a closed shell.
        open: crate::ShellOpen<Formula>,
        /// The edit's fresh table (VR6), as [`DocEdit::SetLoftSections`]'s:
        /// the variables the indices of a closed shell's member read read.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// **The slot door**: replace a CONTINUOUS slot's value
    /// (Length/Angle/Scalar slots; spec D3's continuous parameters) or
    /// write an operand (DM6, "no edit infers a re-point").
    ///
    /// At a scalar slot the value is a formula, its dimension re-checked
    /// (a read there is the formula of one variable). At an operand
    /// ([`SlotId::Operand`]) it is a read as an insert writes one there
    /// ([`crate::SeatRead`]), which replaces the read held whole, its role
    /// and its indices included; a splice stays one, less the members it
    /// leaves out already ([`crate::Spell`]). It is lowered to a variable of the
    /// slot's kind ([`SlotId::kind`]; [`EditError::SlotVarKind`]
    /// otherwise) that is live, and the rewritten node passes the checks
    /// the insert door makes of a node's reads: DM5's distinctness and
    /// acyclicity over reads. A placer's operand keeps the shape its
    /// output was minted with. An operand write reports, and never
    /// refuses, the payload names it strands ([`Maintenance::Strand`]);
    /// [`DocEdit::Rebind`] repairs them. [`DocEdit::SetMembers`] is this
    /// door on a list.
    SetParam {
        /// The node owning the slot.
        node: RecipeNodeId,
        /// The named slot (spec D5: never an index).
        slot: SlotId,
        /// What the slot is to hold.
        value: SlotValue,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// Replace a STRUCTURAL (Count-typed) slot's expression — a
    /// DISTINCT arm from [`DocEdit::SetParam`] so the structural/
    /// continuous divide is unlosable in the edit stream (spec D3,
    /// DESIGN.md "stated, not emergent").
    SetStructuralParam {
        /// The node owning the slot.
        node: RecipeNodeId,
        /// The named structural slot.
        slot: SlotId,
        /// The replacement Count expression.
        expr: Formula,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// Replace the expression SUBTREE at an [`ExprPath`] (empty path =
    /// the whole slot), re-running dimension checks on rebuilt
    /// ancestors (spec D6).
    SetExpression {
        /// The subtree address.
        path: ExprPath,
        /// The replacement subtree.
        expr: Formula,
    },
    /// **Declare a variable** (VARIABLES-DESIGN VR1/VR2): mint its id
    /// from the document's mint chain and hold `name` beside it.
    /// Structural when the kind is `Count`.
    ///
    /// Refuses a name the document already holds
    /// ([`EditError::VarNameTaken`], naming the holder), and a
    /// definition no door may write (the checks every door that writes
    /// a definition runs: [`EditError::NonFiniteVar`],
    /// [`EditError::InvalidDistribution`],
    /// [`EditError::ContinuousVarCannotBeCount`],
    /// [`EditError::VarUnitMismatch`]).
    DeclareVar {
        /// The name, unique within the document.
        name: VarName,
        /// The definition; its kind is the variable's, for good.
        def: VarDecl,
    },
    /// **Replace a variable's definition**, keeping its identity, its
    /// name and its kind (VR3: a new kind is a new variable).
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]), a definition of another kind
    /// ([`EditError::VarKindFixed`]), and the definition checks
    /// [`Self::DeclareVar`] runs.
    DefineVar {
        /// The variable.
        var: VarRef,
        /// The new definition.
        def: VarDecl,
        /// The edit's fresh table (VR6): the variables it mints for its
        /// formulas to read as [`Formula::fresh`], entry by entry and
        /// before anything else it mints. An entry's definition may
        /// read the entries before it, and an entry two readers share
        /// carries a name (VR2).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// Write a NEW VALUE into a free variable, keeping its definition:
    /// its kind, its notation and its optional distribution ride
    /// through untouched ([`FreeVar::with_value`]).
    ///
    /// The value-editing door, so a caller holding only a number — a
    /// panel, a gesture, a binding — has nothing to omit: assembling a
    /// whole [`FreeVar`] for [`Self::DefineVar`] from `(dim, value)`
    /// would delete any annotation the variable carried.
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]) and a value of the other kind (a
    /// count for a continuous variable or the reverse,
    /// [`EditError::VarValueKindMismatch`]).
    SetVarValue {
        /// The variable.
        var: VarRef,
        /// The replacement value.
        value: FreeValue,
    },
    /// Write a new NOTATION onto a free variable, keeping its value
    /// and its optional distribution ([`FreeVar::with_display_unit`]).
    /// A notation change is not a redefinition — the argument, in
    /// full, is [`FreeVar::with_display_unit`]'s rustdoc.
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]), a `Count`
    /// ([`EditError::VarCountHasNoUnit`] — a count is an integer
    /// and names no notation) and a unit that does not measure the
    /// variable's kind ([`EditError::VarUnitMismatch`]).
    SetVarUnit {
        /// The variable, which must not be a `Count`.
        var: VarRef,
        /// The notation to write, which must MEASURE the kind.
        unit: crate::expr::UnitSym,
    },
    /// Write an E1/E2 ANNOTATION onto a free variable, keeping its
    /// value and its notation ([`FreeVar::with_distribution`]).
    ///
    /// **`None` CLEARS the annotation**, through this same door; the
    /// argument is [`FreeVar::with_distribution`]'s rustdoc.
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]), a `Count`
    /// ([`EditError::VarCountHasNoDistribution`]) and a
    /// distribution that breaks an E2 invariant
    /// ([`EditError::NonFiniteVar`],
    /// [`EditError::InvalidDistribution`] — the invariants the
    /// save/load validator refuses a document for).
    SetVarDistribution {
        /// The variable, which must not be a `Count`.
        var: VarRef,
        /// The annotation to write, or `None` to clear it.
        distribution: Option<Distribution>,
    },
    /// **Name, rename or unname a variable** (VR2): writes the name
    /// beside the variable and nothing else. Not structural, no
    /// `DocDiff` entry, nothing recomputes: a reader holds the id.
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]), a name another variable holds
    /// ([`EditError::VarNameTaken`]), the name the variable already has
    /// ([`EditError::VarNameUnchanged`]), and clearing the name of a
    /// variable nothing reads ([`EditError::AnonymousVarUnread`]) or
    /// more than one reader reads ([`EditError::SharedVarNeedsName`]), or
    /// of a table of threads or a thread's size
    /// ([`EditError::ThreadsUnnamed`]).
    RenameVar {
        /// The variable.
        var: VarRef,
        /// The new name, `None` to clear it.
        name: Option<VarName>,
    },
    /// **Delete a named variable** (VR7): it leaves the table and its
    /// name with it. Its readers are untouched, unresolved and typed:
    /// evaluation refuses at each, and the mint log keeps the id, so a
    /// later declare never mints it again. Structural when something
    /// read it.
    ///
    /// Refuses a variable the document does not hold
    /// ([`EditError::UnknownVar`]) and an anonymous one, which goes with
    /// its reader ([`EditError::DeleteAnonymousVar`]).
    DeleteVar {
        /// The variable.
        var: VarRef,
    },
    /// The explicit name repair (N5, spec D3), addressed by body and
    /// name (D10): rewrite every selection whose body read reads the
    /// variable `body` that names `from` EXACTLY to name `to`; with no
    /// body, every site no selection holds (an instance's crossings,
    /// appearance keys). `body` is the address of the variable holding
    /// the body, not the name's scope: a selection of one member of a
    /// family (`xs[i]`) reads the family's variable, so a repair at
    /// `xs` reaches every member's selections that name `from`.
    /// One-shot recorded intent — no alias table persists, nothing
    /// follows automatically afterwards (the ratified EMPTY policy
    /// menu). Validation is the name-carrying edits' carve-out: node
    /// existence NOW (`to`'s node must be live; `from`'s node must at
    /// least have once existed — a never-minted id is a typo);
    /// name-level resolution stays an evaluation-time concern.
    Rebind {
        /// The variable whose selections are repaired, or `None` for
        /// the sites no selection holds.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        body: Option<VarId>,
        /// The name being repaired (may be stranded — its node may be
        /// deleted; that is the `NodeGone` repair case).
        from: StableName,
        /// The selection it now denotes (selections ARE stable names,
        /// G1).
        to: StableName,
    },
    /// **Say that a number was only drawn** (DESIGN `[sketches.drawn]`):
    /// a free variable becomes a number sketched in `profile`, loose,
    /// drawn at the value it has. It carries no distribution: its
    /// uncertainty is that of what fixes it.
    ///
    /// It enters the profile's drawing beside the numbers drawn there
    /// already, which stand where they were drawn. Each value that the
    /// profile reads is written with it, whole, as it stands now
    /// ([`Doc::read_by_profile`]). A step of the profile has to read it.
    Sketch {
        /// The variable, by id or name.
        var: VarRef,
        /// The profile it is drawn in.
        profile: RecipeNodeId,
    },
    /// **Hold a sketched number where it was drawn, or let it go**
    /// (DESIGN `[sketches.fixed]`). Setting what stands is no fault.
    SetHeld {
        /// The number, by id or name.
        var: VarRef,
        /// Whether it is held.
        held: bool,
    },
    /// **Write a profile's drawing** (W1, W4): each number it lists moves
    /// where it says, and its values replace the ones held, whole. It is
    /// a drag, and it is the person asking for the drawing to be taken
    /// again ([`Doc::redrawn`]).
    ///
    /// The drawing is data of the edit, never read off the document at
    /// apply, so a drag says where it began from. Its values are those
    /// that the profile reads today, each of them and no other
    /// ([`Doc::read_by_profile`]).
    Redraw {
        /// The profile.
        profile: RecipeNodeId,
        /// What its drawing holds after.
        drawing: crate::Drawing,
    },
    /// **Write the drawing that a profile had in another document** (W1):
    /// each number of it, a free variable here, becomes one sketched in
    /// `profile`, and its values are written whole. What a split or an
    /// inline records for a profile that it carries; a person's act is a
    /// [`Self::Sketch`] or a [`Self::Redraw`].
    ///
    /// The drawing is as the last act left it, and a later edit of the
    /// steps may have changed what the profile reads, so this asks only
    /// for what a document may hold.
    CarryDrawing {
        /// The profile.
        profile: RecipeNodeId,
        /// Its drawing.
        drawing: crate::Drawing,
        /// The numbers of the drawing that are held.
        held: std::collections::BTreeSet<VarId>,
    },
    /// Attach (or replace) one appearance attribute on a face or body
    /// stable name (M4 PR 7; [`crate::appearance`] module docs).
    /// Validation is the name-carrying edits' carve-out: the name's
    /// NODE must be live at edit time (a never-existed id is a typo,
    /// refused at the best-diagnostics door); name-LEVEL resolution
    /// happens at evaluation, where a non-resolving name surfaces as
    /// a typed [`crate::appearance::AppearanceLoss`] — never a silent
    /// drop. A later `DeleteNode` MAY strand the attachment (N5
    /// dangling semantics), and reports it where it
    /// happens as a [`Maintenance::StrandedAppearance`] (DM7).
    SetAppearance {
        /// The body read the name is read in (NAMES N1: a name tells
        /// apart only what its variable holds; D10, addressed by body
        /// and name).
        body: VarId,
        /// The face or body name attributed.
        name: StableName,
        /// The attribute (occupies its [`AttrKind`] slot; one per
        /// kind per name).
        attr: Attr,
    },
    /// Remove one attribute kind from a name. Deliberately does NOT
    /// require the node to be live: clearing is the repair path for
    /// attributes stranded on retired/deleted names.
    ClearAppearance {
        /// The body read the name is read in.
        body: VarId,
        /// The attributed name.
        name: StableName,
        /// The attribute kind removed.
        kind: AttrKind,
    },
    /// The recorded-ε edit (M4 PR 6 spec D4, H4's landing). Applying
    /// records the new ε in the document — a pure value edit, and a
    /// STRUCTURAL one (ε parameterizes every content key: the full
    /// cone recomputes). The audit semantics — persist-grade replay
    /// at the new ε plus a report of where each predicate's sign
    /// counts moved — necessarily SPAN processes: one process hosts one ε
    /// (`geom_core::Tolerance` commits once), so the replay happens
    /// in a fresh process (save → load) and the two runs' serialized
    /// verdict summaries diff through
    /// [`crate::resolve::diff_summaries`]. In the editing
    /// process, [`crate::eval::evaluate`] refuses a document whose
    /// recorded ε disagrees with the committed process ε — loudly,
    /// per node — so a SetTolerance result is never silently
    /// evaluated at the old ε.
    SetTolerance {
        /// The new modeling tolerance, admissible per
        /// [`geom_core::tolerance::eps_admissible`].
        eps: f64,
    },
    /// Attach (or replace) one BLACK-BOX metadata value on a face or
    /// body name's appearance record (M4 PR 6 spec D7). Validation
    /// mirrors `SetAppearance` (kind + node-liveness carve-out), plus
    /// the two metadata doors: the D7 producer convention (a map
    /// carrying an integer `"v"` field — structural enforcement only,
    /// the kernel never reads the version's meaning) and the D2 float
    /// policy (NaN/inf refused at the edit door).
    SetAppearanceMeta {
        /// The body read the name is read in.
        body: VarId,
        /// The face or body name attributed.
        name: StableName,
        /// The metadata key (a producer-owned namespace).
        key: String,
        /// The value tree (stored, round-tripped, never interpreted).
        value: MetaValue,
    },
    /// Remove one metadata key from a name's appearance record. Like
    /// `ClearAppearance`, does NOT require the node to be live
    /// (clearing is the stranded-record repair path) and refuses
    /// loudly when the key is not set.
    ClearAppearanceMeta {
        /// The body read the name is read in.
        body: VarId,
        /// The attributed name.
        name: StableName,
        /// The metadata key removed.
        key: String,
    },
    /// **Add a mate to a placement** (D10, FORK-S3M): `mate`, lowered
    /// as an insert lowers its node, joins the bundle of `placement` (a
    /// `Place` or an instance) under an id minted with it, which the
    /// record returns, and the bundle is written whole again: each
    /// value whose freedom the mates now leave is kept (the first of
    /// each freedom; a chain's turns while no direction is fixed), the
    /// rest go, and the constant `0` is written on each freedom left
    /// unnamed ([`crate::Placed::of`]'s rule). So a mate added to a
    /// copy placed by the identity bundle pins it: the mate tool's one
    /// edit. A constraint is addressed by its placement and that id,
    /// never by its position.
    ///
    /// Refuses a node that is no placement
    /// ([`EditError::ConstraintOnNonPlacement`]), a mate the solve
    /// refuses on its own datum ([`EditError::MateRefused`]: a side on
    /// neither the copy nor outside it, two kinds, the class), a target
    /// outside the placement's target space
    /// ([`EditError::SpaceMismatch`]), and a mate that fixes an equation
    /// the bundle's other mates already fix
    /// ([`crate::MateFault::Overconstrained`]).
    AddConstraint {
        /// The placement.
        placement: RecipeNodeId,
        /// The mate, as authored.
        mate: Box<crate::mate::Mate<Formula>>,
        /// The edit's fresh table (VR6), as [`DocEdit::InsertNode`]'s.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// **Write a placement's bundle whole** (D10 `[placement.placement]`):
    /// `constraints` replace the bundle the placement holds, each id
    /// minted in order ([`crate::node::ConstraintId::placeholder`]), as
    /// [`DocEdit::place`] writes one, the bundle admitted once it is all
    /// in. A rewrite keeps the id of every constraint it writes again.
    ///
    /// Refuses what [`DocEdit::AddConstraint`] refuses of each mate, and
    /// a bundle that does not pin its copy ([`crate::MateFault::Unpinned`])
    /// or fixes an equation twice ([`crate::MateFault::Overconstrained`]).
    SetConstraints {
        /// The placement.
        placement: RecipeNodeId,
        /// The bundle, as authored, in order.
        constraints: Vec<crate::mate::Constraint<Formula>>,
        /// The edit's fresh table (VR6), as [`DocEdit::InsertNode`]'s.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fresh: Vec<FreshEntry>,
    },
    /// **Remove a constraint from a placement**: the bundle written
    /// whole again without it, by [`DocEdit::AddConstraint`]'s rule: a
    /// mate taken away frees what it fixed, and a value taken away
    /// leaves its freedom, so each value the mates left keep is kept,
    /// and the constant `0` is written on each freedom left unnamed. A
    /// value removed is its freedom set back to `0`.
    ///
    /// Refuses a node that is no placement
    /// ([`EditError::ConstraintOnNonPlacement`]), and an id the bundle
    /// does not hold ([`EditError::UnknownConstraint`]).
    RemoveConstraint {
        /// The placement.
        placement: RecipeNodeId,
        /// The constraint's id.
        constraint: crate::node::ConstraintId,
    },
    /// **Remove several constraints from a placement as one write**, as
    /// [`DocEdit::RemoveConstraint`] removes one.
    ///
    /// Refuses what [`DocEdit::RemoveConstraint`] refuses of each.
    RemoveConstraints {
        /// The placement.
        placement: RecipeNodeId,
        /// The constraints' ids.
        constraints: Vec<crate::node::ConstraintId>,
    },
    /// Move ONE instance's pin to a new version of the same document
    /// (A13's per-reference primitive; ASM-UPD D-1). The id does not
    /// move — A4 keeps identity and version distinct, and this edit
    /// touches only the version half.
    ///
    /// **The A13 clause-4 contract, verbatim**: *Update triggers
    /// ordinary re-evaluation; once R2-b lands, a pin move on an
    /// instance with crossing declarations additionally triggers mate
    /// re-verification (A4's "does it actually fit" gate — the edit's
    /// contract, stated once). Disk-moved-pin-held staleness is AQ5's
    /// capture question, out of this decision.* No R2-b machinery
    /// exists here; the clause is stated so the later unit extends a
    /// contract rather than inventing one.
    ///
    /// **The new pin is RECIPE DATA, not a resolution.** `apply` does
    /// not reach across the document seam — it has no resolver and no
    /// store — so a pin naming content that does not exist is accepted
    /// here and refused at EVALUATION, through the seam vocabulary
    /// that already names both pins ([`crate::ResolveFault::NotHeld`]
    /// / [`crate::ResolveFault::Unresolved`]). Checking at the edit
    /// door would make the edit's meaning depend on which store was
    /// mounted when it was recorded, which is exactly what a recorded,
    /// replayable log must not carry.
    UpdateReference {
        /// The instantiate node whose pin moves.
        node: RecipeNodeId,
        /// The version this reference now names. Undo is keeping the
        /// prior document, which still carries the prior pin.
        new_pin: crate::ident::ContentPin,
    },
    /// **Set or clear a node's label** (DESIGN.md Band 1, "Node
    /// labels"): `Some` replaces whatever label the node had, `None`
    /// clears it. The label is document data beside the node, so this
    /// edit moves no content key and recomputes nothing; it does move
    /// the content pin, as a recolour does.
    ///
    /// Refuses a node that is not live ([`EditError::UnknownNode`]),
    /// and an edit that would leave the label as it is
    /// ([`EditError::LabelUnchanged`]).
    ///
    /// A labelled creation is an [`DocEdit::InsertNode`] and then this
    /// edit, committed together: the insert carries no label, because
    /// what it carries is what the node's id is minted from.
    SetLabel {
        /// The node to label.
        node: RecipeNodeId,
        /// The new label, `None` to clear it.
        label: Option<crate::Label>,
    },
    /// **Write how an assertion bounds what it checks**
    /// ([`crate::BoundShape`]). A value claim takes the shape's relation
    /// and keeps its bound. A clearance is rewritten in the shape,
    /// keeping each end both shapes hold
    /// ([`crate::ClearanceBounds::reshaped`]): an end it gains is written
    /// at contact, the constant `0`, and an end it drops goes with its
    /// formula. Each named variable a dropped end read is reported
    /// ([`Maintenance::BoundDropped`]); an anonymous one goes with its
    /// reader (VR7).
    ///
    /// Refuses a node that is not live ([`EditError::UnknownNode`]), one
    /// that is no assertion, and a band over a value
    /// ([`EditError::BoundShape`]).
    SetBoundShape {
        /// The assertion.
        node: RecipeNodeId,
        /// The shape it is to have.
        shape: crate::BoundShape,
    },
    /// **Set or clear the product** (D10 `[operations]`): `Some` makes
    /// the body `product` reads the document's one product, `None`
    /// empties it. The read is a `Body` in the world; anything else
    /// refuses ([`EditError::ProductRead`]).
    SetProduct {
        /// The body read, `None` for an empty product.
        product: Option<crate::Operand>,
    },
    /// **Write what a binder yields** (D10 `[repetition]`), whole and in
    /// order: each yield a family to every reader, one member per value
    /// of the binder's indices. `binder` is its first index.
    ///
    /// Refuses a binder that is no binder's first index, a yield that
    /// is an index, is listed twice or is another binder's
    /// ([`EditError::Yields`]); and, as every edit does, one that leaves
    /// a reader reading a family at a seat for one body
    /// ([`EditError::SlotVarKind`]).
    SetYields {
        /// The binder, by its first index.
        binder: VarRef,
        /// What it yields.
        yields: Vec<VarRef>,
    },
}

impl<P: crate::program::ProfilePayload> DocEdit<P> {
    /// **The edit giving the binder `binder` also the yields `more`**,
    /// after what it yields in `doc` ([`DocEdit::SetYields`]): the one
    /// spelling of "this binder yields one more", a yield it already
    /// writes kept once.
    #[must_use]
    pub fn yielding_more<Q: crate::program::ProfilePayload>(
        doc: &Doc<Q>,
        binder: VarId,
        more: &[VarId],
    ) -> Self {
        let mut yields: Vec<VarId> = doc.yields(binder).to_vec();
        for &var in more {
            if !yields.contains(&var) {
                yields.push(var);
            }
        }
        Self::SetYields {
            binder: binder.into(),
            yields: yields.into_iter().map(VarRef::from).collect(),
        }
    }

    /// **The edit removing the constraint `at`**
    /// ([`DocEdit::RemoveConstraint`]), which writes the bundle whole
    /// again without it. Empty where `at` names no constraint `doc`
    /// holds. The one spelling every façade's "remove" applies.
    #[must_use]
    pub fn removing(doc: &Doc<P>, at: crate::mate::MateRef) -> Vec<Self> {
        let held = doc
            .node(at.placement)
            .and_then(crate::mate::solve::bundle_of)
            .is_some_and(|bundle| bundle.iter().any(|c| c.id == at.id));
        if !held {
            return Vec::new();
        }
        vec![Self::RemoveConstraint {
            placement: at.placement,
            constraint: at.id,
        }]
    }

    /// **One copy of `source`, placed into `target` by `constraints`**
    /// (D10): the insert of a [`Node::Place`] holding the whole bundle,
    /// each constraint's id minted by the insert in bundle order and a
    /// value naming a mate of it by the mate's id as written
    /// ([`crate::node::ConstraintId::placeholder`]). Python's
    /// `Doc.place` is the same edit.
    pub fn place(
        source: impl Into<crate::BodyRead<Formula>>,
        target: impl Into<crate::Operand>,
        constraints: Vec<crate::mate::Constraint<Formula>>,
    ) -> Self {
        Self::InsertNode {
            node: Box::new(Node::place(source, target, constraints)),
            fresh: Vec::new(),
        }
    }

    /// **Whether this edit writes a constraint** — what the per-
    /// constraint admission decides on: its `on`, its poses' kinds.
    /// Four edits do, and each asks the admission of what it wrote: the
    /// insert of a placement holding constraints, an `AddConstraint`, a
    /// `SetConstraints`, and a re-point at one of a mate's poses
    /// ([`crate::OperandSlot::Side`]). A slot edit at a value's number
    /// moves a number, never a kind, and a `Rebind` moves a
    /// name; what either strands is the fold's at evaluation.
    ///
    /// **Exhaustive, with no wildcard arm**: an arm added without an
    /// answer here stops the crate compiling rather than writing a
    /// datum past the admission.
    #[cfg(test)]
    pub(crate) fn writes_a_mates_datum(&self) -> bool {
        match self {
            Self::InsertNode { node, .. } => {
                crate::mate::solve::bundle_of(&**node).is_some_and(|bundle| !bundle.is_empty())
            }
            Self::AddConstraint { .. } | Self::SetConstraints { .. } => true,
            Self::SetParam { slot, .. } => {
                matches!(
                    slot,
                    SlotId::Operand(
                        crate::OperandSlot::Side { .. }
                            | crate::OperandSlot::Along { .. }
                            | crate::OperandSlot::About { .. }
                    )
                )
            }
            Self::SetExpression { .. } => false,
            // A reshaping rewrites no name and never touches a datum;
            // a side whose piece it stops drawing is N5's, the solve's
            // at evaluation.
            Self::SetProgram { .. } => false,
            Self::DeleteNode { .. }
            | Self::SetMembers { .. }
            | Self::SetLoftSections { .. }
            | Self::SetDrawnOn { .. }
            | Self::SetShellOpen { .. }
            | Self::Rebind { .. }
            | Self::RemoveConstraint { .. }
            | Self::RemoveConstraints { .. }
            | Self::SetStructuralParam { .. }
            | Self::DeclareVar { .. }
            | Self::DefineVar { .. }
            | Self::SetVarValue { .. }
            | Self::SetVarUnit { .. }
            | Self::SetVarDistribution { .. }
            | Self::RenameVar { .. }
            | Self::DeleteVar { .. }
            | Self::Sketch { .. }
            | Self::SetHeld { .. }
            | Self::Redraw { .. }
            | Self::CarryDrawing { .. }
            | Self::SetAppearance { .. }
            | Self::ClearAppearance { .. }
            | Self::SetTolerance { .. }
            | Self::SetAppearanceMeta { .. }
            | Self::ClearAppearanceMeta { .. }
            | Self::SetLabel { .. }
            | Self::SetBoundShape { .. }
            | Self::SetProduct { .. }
            | Self::SetYields { .. }
            | Self::UpdateReference { .. } => false,
        }
    }
}

/// **Where an expression an edit carries sits**, as the refusal of a
/// read in it names the address: a slot, or the node's payload (the
/// expression no slot addresses).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExprSite {
    /// A slot expression.
    Slot(SlotId),
    /// A payload expression.
    Payload,
}

/// **A name the lowering left, as the door refuses it** at its
/// address: a name no variable holds is an unknown name; a name a
/// variable holds at another kind is that variable's kind fault, in the
/// words [`check_reads`] gives a stored reader of it.
fn name_refusal<P>(doc: &Doc<P>, node: SpokenNode, site: ExprSite, fault: NameFault) -> EditError {
    let NameFault { name, read, why } = fault;
    match (site, why) {
        (ExprSite::Slot(slot), Unlowered::Unheld) => {
            EditError::SlotUnknownVarName { name, node, slot }
        }
        (ExprSite::Payload, Unlowered::Unheld) => EditError::PayloadUnknownVarName { name, node },
        (site, Unlowered::Kind { var, declared }) => read_refusal(
            doc,
            node,
            site,
            VarReadFault::Kind {
                var,
                declared,
                referenced: read,
            },
        ),
    }
}

/// **A formula that does not lower, as this door refuses it**, at its
/// address: a name in [`name_refusal`]'s words, a fresh-table read in
/// its own.
fn lower_refusal<P>(
    doc: &Doc<P>,
    node: SpokenNode,
    site: ExprSite,
    fault: LowerFault,
) -> EditError {
    match fault {
        LowerFault::Name(fault) => name_refusal(doc, node, site, fault),
        LowerFault::Fresh(fault) => fresh_refusal(fault),
        LowerFault::Quantity { dim } => quantity_unminted(dim),
    }
}

/// D2 addendum row 4: the door mints a variable for every written
/// quantity before it lowers the formula holding it.
fn quantity_unminted(dim: Dimension) -> EditError {
    unreachable!("the door lowered a written {dim} it minted no variable for")
}

/// **The variables minted for `formula`'s written quantities**, one
/// anonymous free variable each, in pre-order (VR6): what
/// [`Formula::lower_with`] reads them as.
///
/// **Where they fall in the mint order is the one place two doors
/// differ, and for one reason: an id is minted from what the door
/// knows when it mints it.** An anonymous variable's id hashes what it
/// holds ([`crate::mint::Held`]), and a definition holds its
/// quantities' readers, so a slot's definition and a fresh entry's mint
/// their quantities first and the variable they define after them. A
/// declared variable's id hashes its kind alone, which the refusals of
/// a declare speak before its definition lowers
/// ([`crate::Doc::spoken_declare`]), so `DeclareVar` mints the declared
/// id first and its definition's quantities after it.
fn mint_quantities<P>(new: &mut Doc<P>, formula: &Formula) -> Result<Vec<VarId>, EditError> {
    formula
        .quantities()
        .into_iter()
        .map(|free| mint_anonymous(new, WrittenDef::Free(free)))
        .collect()
}

/// **A fresh-table read that does not resolve**, as this door refuses it.
fn fresh_refusal(FreshFault { index, read, held }: FreshFault) -> EditError {
    match held {
        None => EditError::FreshUnheld {
            index,
            referenced: read,
        },
        Some(held) => EditError::FreshKind {
            index,
            held,
            referenced: read,
        },
    }
}

/// **Why one slot formula did not lower**, as the walk that lowers it
/// answers ([`Lowering::slot`]). The address is not the walk's to know:
/// [`lower_value`] finds it.
#[derive(Debug)]
enum SlotFault {
    /// A name or a fresh read that does not lower.
    Lower(LowerFault),
    /// A lowered read the document cannot answer.
    Read(VarReadFault),
    /// The mint's own refusal, which names a variable, not an address.
    Mint(EditError),
}

impl SlotFault {
    /// This fault refused at `site`.
    fn at<P>(self, doc: &Doc<P>, node: SpokenNode, site: ExprSite) -> EditError {
        match self {
            Self::Lower(fault) => lower_refusal(doc, node, site, fault),
            Self::Read(fault) => read_refusal(doc, node, site, fault),
            Self::Mint(refusal) => refusal,
        }
    }
}

/// **The door's lowering of one edit** (VARIABLES-DESIGN VR4, VR6):
/// the edit's fresh table, minted first, entry by entry, then every
/// formula it writes at a slot lowered to the one variable the slot
/// stores ([`Lowering::slot`]).
struct Lowering {
    /// The variables the fresh table minted, by entry, with each one's
    /// kind.
    fresh: Vec<(VarId, VarKind)>,
    /// Whether the edit minted a defined variable, whose expansion the
    /// bound is asked of when the lowering closes.
    defined: core::cell::Cell<bool>,
    /// The deleted variables that a formula may read ([`deleted_reads`]).
    kept: BTreeSet<VarId>,
}

impl Lowering {
    /// The lowering of an edit with no fresh table.
    fn none() -> Self {
        Self {
            fresh: Vec::new(),
            defined: core::cell::Cell::new(false),
            kept: BTreeSet::new(),
        }
    }

    /// This lowering, of an edit that writes `node` whole.
    fn rewriting<P: crate::program::ProfilePayload>(self, doc: &Doc<P>, node: &Node<P>) -> Self {
        Self {
            kept: deleted_reads(doc, node),
            ..self
        }
    }

    /// Mints the edit's fresh table into `new`: each entry a variable
    /// under the entry's name, or none, its definition lowered in the
    /// document's names and the entries before it.
    fn start<P: crate::program::ProfilePayload>(
        new: &mut Doc<P>,
        fresh: &[FreshEntry],
    ) -> Result<Self, EditError> {
        let mut minted = Self::none();
        for FreshEntry { name, decl } in fresh {
            let entry = || SpokenVar::new(new.mint.would_declare(decl.kind()), name.clone());
            let def = match decl {
                VarDecl::Free(free) => WrittenDef::Free(free.clone()),
                VarDecl::Source(_) | VarDecl::Text(_) | VarDecl::Font(_) => {
                    return Err(EditError::FreshUnreadable {
                        var: entry(),
                        kind: decl.kind(),
                    });
                }
                VarDecl::Threads(_) | VarDecl::Size { .. } if name.is_none() => {
                    return Err(EditError::ThreadsUnnamed { var: entry() });
                }
                VarDecl::Defined(_)
                | VarDecl::Index { .. }
                | VarDecl::Threads(_)
                | VarDecl::Size { .. } => {
                    // A definition that does not lower draws no id (the
                    // anonymous draw reads what it holds), so a refusal
                    // of it speaks the entry by its kind's draw.
                    let spoken = SpokenVar::new(new.mint.would_declare(decl.kind()), None);
                    lower_decl(new, &minted, &spoken, decl)?
                }
            };
            let computed = VarDef::from(def.clone()).computed();
            minted.defined.set(
                minted.defined.get()
                    | matches!(computed, Some(Computed::ByFormula | Computed::ByCount)),
            );
            if let Some(name) = name
                && let Some(holder) = new.var_named(name.as_str())
            {
                return Err(EditError::VarNameTaken {
                    name: name.clone(),
                    holder: new.spoken_var(holder),
                });
            }
            let var = mint_anonymous(new, def)?;
            if let Some(name) = name {
                new.var_names_mut().insert(var, name.clone());
            }
            minted.fresh.push((var, decl.kind()));
        }
        Ok(minted)
    }

    /// A definition's formula lowered in `new`'s names and this edit's
    /// fresh table, each written quantity minted as an anonymous free
    /// variable first, a name that does not lower refusing in the words
    /// a faulty read of `var`'s definition takes.
    fn lower_definition<P>(
        &self,
        new: &mut Doc<P>,
        var: &SpokenVar,
        formula: &Formula,
    ) -> Result<Expr, EditError> {
        let refuse = |new: &Doc<P>, fault| match fault {
            LowerFault::Fresh(fault) => fresh_refusal(fault),
            LowerFault::Name(fault) => definition_name_refusal(new, var, fault),
            LowerFault::Quantity { dim } => quantity_unminted(dim),
        };
        if let Some(fault) = formula.unresolved(&|name| new.lowering_scope(name), &self.fresh) {
            return Err(refuse(new, fault));
        }
        let minted = mint_quantities(new, formula)?;
        formula
            .lower_with(&|name| new.lowering_scope(name), &self.fresh, &minted)
            .map_err(|fault| refuse(new, fault))
    }

    /// **Why a slot formula would not lower**, asked of nothing but the
    /// formula and the document: a name or a fresh read that does not
    /// lower, or a lowered read the document cannot answer. `None`
    /// where it lowers and every read holds. What [`lower_value`] asks
    /// of each addressed formula to find the one a walk refused.
    fn fault<P>(&self, doc: &Doc<P>, formula: &Formula) -> Option<SlotFault> {
        if let Some(fault) = formula.unresolved(&|name| doc.lowering_scope(name), &self.fresh) {
            return Some(SlotFault::Lower(fault));
        }
        doc.var_read_faults_of(formula.lowered_reads(&|name| doc.lowering_scope(name), &self.fresh))
            .into_iter()
            .find(|fault| !matches!(fault, VarReadFault::Dead { var } if self.kept.contains(var)))
            .map(SlotFault::Read)
    }

    /// **The variable a slot formula lowers to** (spec §1's slot-root
    /// table): a lone variable, by id, name or fresh entry, is itself;
    /// a lone written value mints an anonymous free variable holding
    /// it; anything else mints an anonymous variable defined by the
    /// formula, lowered. A formula that does not lower, or reads what
    /// the document cannot answer, is refused before anything is
    /// minted for it.
    fn slot<P>(&self, new: &mut Doc<P>, formula: &Formula) -> Result<VarId, SlotFault> {
        let root = formula.slot_root();
        match root {
            SlotRoot::Value(free) => {
                return mint_anonymous(new, WrittenDef::Free(free)).map_err(SlotFault::Mint);
            }
            SlotRoot::Zero(dim) => {
                return mint_anonymous(new, WrittenDef::Defined(Expr::zero(dim)))
                    .map_err(SlotFault::Mint);
            }
            _ => {}
        }
        // Every fault is asked before anything is minted for the
        // formula's quantities: a formula that does not lower, or reads
        // what the document cannot answer, mints nothing.
        if let Some(fault) = self.fault(new, formula) {
            return Err(fault);
        }
        let minted = mint_quantities(new, formula).map_err(SlotFault::Mint)?;
        let expr = formula
            .lower_with(&|name| new.lowering_scope(name), &self.fresh, &minted)
            .map_err(SlotFault::Lower)?;
        match (root, expr.as_var()) {
            (SlotRoot::Value(_) | SlotRoot::Zero(_), _) => {
                unreachable!("a value and a zero are minted above")
            }
            (SlotRoot::Formula, _) => {
                self.defined.set(true);
                mint_anonymous(new, WrittenDef::Defined(expr)).map_err(SlotFault::Mint)
            }
            // A lone variable leaf, by id, name or fresh entry, lowers
            // to a lone reader: the variable itself.
            (SlotRoot::Var(_) | SlotRoot::Name(..) | SlotRoot::Fresh(..), Some(var)) => Ok(var),
            (SlotRoot::Var(_) | SlotRoot::Name(..) | SlotRoot::Fresh(..), None) => {
                self.defined.set(true);
                mint_anonymous(new, WrittenDef::Defined(expr)).map_err(SlotFault::Mint)
            }
        }
    }

    /// **The edit's lowering, closed**, once what it wrote stands in
    /// `new`: every fresh entry is read ([`EditError::FreshUnread`]),
    /// and no definition it minted outgrows the expansion bound. The
    /// answer is the variables the fresh table minted, entry by entry.
    fn finish<P: crate::program::ProfilePayload>(
        self,
        new: &Doc<P>,
    ) -> Result<Vec<VarId>, EditError> {
        if !self.fresh.is_empty() {
            let readers = new.reader_counts();
            if let Some(index) = self
                .fresh
                .iter()
                .position(|(var, _)| readers.get(var).copied().unwrap_or(0) == 0)
            {
                return Err(EditError::FreshUnread { index });
            }
        }
        // Nothing reads a variable minted here but this edit's own
        // formulas, so only a definition it minted can be the one that
        // outgrows the bound.
        if self.defined.get() {
            expansion_refusal(new)?;
        }
        Ok(self.fresh.into_iter().map(|(var, _)| var).collect())
    }
}

/// **An anonymous variable minted into `new`** (VR6): the id drawn
/// from the mint chain by its kind and what it holds
/// ([`crate::mint::Mint`]'s anonymous draw), the definition checked as a
/// declare's is.
fn mint_anonymous<P>(new: &mut Doc<P>, def: WrittenDef) -> Result<VarId, EditError> {
    check_var_def(
        &SpokenVar::new(new.mint.would_declare_anonymous(&def), None),
        &def,
    )?;
    let id = new.mint.declare_anonymous(&def);
    new.vars_mut().insert(id, Var::written(def));
    Ok(id)
}

/// **An authored value lowered in one walk**: `walk` maps every formula
/// the value holds to the variable its slot stores
/// ([`Lowering::slot`]), and its answer is the stored value. Where a
/// formula does not lower, the fault the refusal names is the first of
/// `rows` — the value's addressed formulas, in table order — that does
/// not ([`Lowering::fault`]), with its address; `None` for the address
/// where no row holds a fault, a formula the walk maps and the table
/// does not address ([`Node::own_exprs`]' edge), and the walk's own fault is
/// handed back for the caller to refuse typed. A refusal of the mint's
/// names a variable, not an address, and is the refusal as it stands.
fn lower_value<P, K: Copy, U>(
    new: &mut Doc<P>,
    lowering: &Lowering,
    rows: &[(K, &Formula)],
    walk: impl FnOnce(&mut dyn FnMut(&Formula) -> Result<VarId, SlotFault>) -> Result<U, SlotFault>,
) -> Result<U, WalkFault<K>> {
    match walk(&mut |formula| lowering.slot(new, formula)) {
        Ok(value) => Ok(value),
        Err(SlotFault::Mint(refusal)) => Err(WalkFault::Refused(refusal)),
        Err(fault) => Err(rows
            .iter()
            .find_map(|&(key, formula)| Some((key, lowering.fault(new, formula)?)))
            .map_or(WalkFault::Unaddressed(fault), |(key, fault)| {
                WalkFault::At(key, fault)
            })),
    }
}

/// **Why [`lower_value`] did not lower a value**, with the address
/// where it has one.
enum WalkFault<K> {
    /// The first addressed formula that does not lower, and why.
    At(K, SlotFault),
    /// A fault in a formula no row addresses.
    Unaddressed(SlotFault),
    /// The mint's refusal, as it stands.
    Refused(EditError),
}

impl<K> WalkFault<K> {
    /// This refusal, an addressed fault refused at `site(key)` and an
    /// unaddressed one by `unaddressed`.
    fn refuse<P>(
        self,
        doc: &Doc<P>,
        node: impl FnOnce() -> SpokenNode,
        site: impl FnOnce(K) -> ExprSite,
        unaddressed: impl FnOnce(SlotFault) -> EditError,
    ) -> EditError {
        match self {
            Self::At(key, fault) => fault.at(doc, node(), site(key)),
            Self::Unaddressed(fault) => unaddressed(fault),
            Self::Refused(refusal) => refusal,
        }
    }
}

/// **An authored node as the door writes it**: every slot, every payload
/// expression and every other formula field lowered to the variable it
/// stores in one walk ([`lower_value`]), a fault refusing at its
/// address, slots before payload in their table order. `spoken` speaks
/// the node a refusal names.
fn lower_node<P: crate::program::ProfilePayload>(
    new: &mut Doc<P>,
    lowering: &Lowering,
    node: &Node<P::Authored, Formula>,
    spoken: impl Fn() -> SpokenNode,
) -> Result<Node<P>, EditError> {
    let node = &zero_at_its_slots(node);
    let rows: Vec<(ExprSite, &Formula)> = node
        .own_rows()
        .into_iter()
        .map(|(slot, formula)| (ExprSite::Slot(slot), formula))
        .chain(
            crate::node::payload_expr(node)
                .into_iter()
                .map(|formula| (ExprSite::Payload, formula)),
        )
        .collect();
    // The operands first, each against the document as it stands: the
    // slot lowering below mints only anonymous scalars, which no
    // operand reads.
    let mut reads = lower_reads(new, lowering, node, None, &spoken)?.into_iter();
    lower_value(new, lowering, &rows, |f| {
        node.try_map_slots(|p, g, r| P::lower(p, g, r), &mut |e| f(e), &mut |_, _| {
            Ok(reads
                .next()
                .unwrap_or_else(|| unreachable!("one read per operand, walked in one order")))
        })
    })
    .map_err(|unlowered| {
        unlowered.refuse(
            new,
            &spoken,
            |site| site,
            |fault| fault.at(new, spoken(), ExprSite::Payload),
        )
    })
}

/// **`node` with each lone `0` at a slot read at that slot's
/// dimension** (VR6): the constant zero takes the dimension of the slot
/// it stands in, whatever dimension it was written at.
fn zero_at_its_slots<P: Clone + crate::program::SlotPayload<Formula>>(
    node: &Node<P, Formula>,
) -> Node<P, Formula> {
    let mut node = node.clone();
    for (slot, formula) in node.own_rows_mut() {
        zero_at(slot.dimension(), formula);
    }
    // A value claim's bound stands at its value's dimension.
    if let Node::Assertion(crate::Claim::Value { value, bound, .. }) = &mut node {
        zero_at(Some(value.dim()), bound);
    }
    node
}

/// **Whether `slot` admits `formula`** — D6's slot rule, refused as
/// the edit door refuses it: a formula whose dimension is not the one
/// the slot's address fixes, a lone `0` excepted (VR6). At a
/// [`SlotId::Bound`] the address fixes none, so every formula passes
/// here, and what the bound takes is asked of the document
/// ([`Doc::slot_dimension`]). Every door that
/// writes one formula at one slot asks this; a caller holding a formula
/// it has not written yet (a GUI's draft) asks it ahead of the write,
/// in the door's own words.
///
/// # Errors
///
/// [`EditError::SlotDimensionMismatch`].
pub fn slot_admits(
    slot: SlotId,
    read: profile::ReadAs,
    formula: &Formula,
) -> Result<(), EditError> {
    match slot.dimension_fault(read, formula) {
        Some(SlotDimensionFault {
            slot,
            read,
            expected,
            found,
        }) => Err(EditError::SlotDimensionMismatch {
            slot,
            read,
            expected,
            found,
        }),
        None => Ok(()),
    }
}

/// A lone `0` at a slot, read at the slot's dimension (VR6).
fn zero_at(slot: Option<Dimension>, formula: &mut Formula) {
    if let Some(dim) = slot
        && formula.is_zero()
    {
        *formula = Formula::zero(dim);
    }
}

/// **Every operand of an authored node as the door writes it**, in the
/// walk order of [`Node::try_map_slots`] ([`lower_operand`] each). A
/// placer re-pointed in place keeps its output's kind: `fixed` is that
/// kind, which its operand must have.
fn lower_reads<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    lowering: &Lowering,
    node: &Node<P::Authored, Formula>,
    fixed: Option<VarKind>,
    spoken: &impl Fn() -> SpokenNode,
) -> Result<Vec<VarId>, EditError> {
    let mut reads = Vec::new();
    node.try_map_slots(
        |p, g, r| P::lower(p, g, r),
        &mut |_| Ok::<_, EditError>(VarId::new(0, 0)),
        &mut |slot, read| {
            let expected = match (slot, fixed) {
                (crate::OperandSlot::Input, Some(kind)) => crate::SlotKind::Is(kind),
                _ => node.seat_kind(slot),
            };
            let read = (read, node.seat_role(slot));
            let var = lower_seat(doc, lowering, spoken, slot, read, expected)?;
            reads.push(var);
            Ok(var)
        },
    )?;
    Ok(reads)
}

/// **The read of one operand seat as the doors write it**, a node's
/// insert and the slot door alike ([`lower_operand`]): `read`, through
/// `role`, lowered to a variable of the kind that offers the role, or read
/// plainly of a kind `plain` admits. A line's
/// numbers read the edit's fresh table, as a slot's do. A read through a
/// role reads the kind the role yields, refused where the seat takes no
/// such kind.
fn lower_seat<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    lowering: &Lowering,
    spoken: &impl Fn() -> SpokenNode,
    slot: crate::OperandSlot,
    (read, role): (&crate::Operand, Option<crate::pose::PoseRole>),
    plain: crate::SlotKind,
) -> Result<VarId, EditError> {
    let expected = role.map_or(plain, |role| crate::SlotKind::Is(role.of()));
    let var = match read {
        crate::Operand::Pose2(def) if slot == crate::OperandSlot::AxisLine => {
            mint_pose2(doc, lowering, spoken, def)?
        }
        _ => lower_operand(doc, spoken, SlotId::Operand(slot), read, expected)?,
    };
    match role {
        Some(role) if crate::pose::role_kind(role.of(), role, slot.kind()).is_none() => {
            Err(EditError::SlotVarKind {
                var: Box::new(doc.spoken_var(var)),
                node: spoken(),
                slot: SlotId::Operand(slot),
                found: role.kind(),
                expected: slot.kind(),
            })
        }
        _ => Ok(var),
    }
}

/// **A read written at a slot that holds a number**: the variable it
/// lowers to. A number has no part, so a read through a role or of a
/// member is refused by the kind that part is.
fn lower_number<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    read: &crate::SeatRead,
) -> Result<VarId, EditError> {
    let (read, role, at) = read.parts();
    let (of, found) = match role {
        None if at.is_empty() => return lower_operand(doc, spoken, slot, read, slot.kind()),
        None => (VarKind::Bodies, VarKind::Body),
        Some(role) => (role.of(), role.kind()),
    };
    let var = lower_operand(doc, spoken, slot, read, crate::SlotKind::Is(of))?;
    Err(EditError::SlotVarKind {
        var: Box::new(doc.spoken_var(var)),
        node: spoken(),
        slot,
        found,
        expected: slot.kind(),
    })
}

/// **One operand as the door writes it** (DM6): the variable `read`
/// lowers to — a node named alone is its one output (spec Q5), a port
/// spelled out is that port's, a variable by id or name is itself —
/// refused unless it is live and of a kind the seat admits
/// (`expected`). A node with several outputs (a revolve's body and
/// axis, a split's two halves) refuses the sugar
/// ([`EditError::AmbiguousOutput`], naming its ports): the read spells
/// its port.
fn lower_operand<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    read: &crate::Operand,
    expected: crate::SlotKind,
) -> Result<VarId, EditError> {
    lower_read(doc, spoken, slot, read, expected, Reader::of(expected))
}

/// **A mate's side minted in `doc` with no bundle to hold it**, as the
/// door writing the mate at `seat` mints it: what a reader of two mates no
/// placement holds yet evaluates ([`crate::mate::finer_mate`]). `None`
/// where the door would refuse the read.
pub(crate) fn mint_side<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    seat: crate::OperandSlot,
    side: &crate::pose::RoleRead<crate::Operand>,
) -> Option<crate::pose::RoleRead<VarId>> {
    // Whoever reads this drops the refusal, so the node it would name is
    // no placement's.
    let spoken = || SpokenNode::absent(RecipeNodeId::WORLD);
    let read = (&side.read, side.role);
    let read = lower_seat(doc, &Lowering::none(), &spoken, seat, read, seat.kind()).ok()?;
    Some(crate::pose::RoleRead {
        read,
        role: side.role,
    })
}

/// [`lower_operand`] read as `reader` reads: the seat's own reader,
/// or, for a selection's body, [`Reader::Observes`].
fn lower_read<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    read: &crate::Operand,
    expected: crate::SlotKind,
    reader: Reader,
) -> Result<VarId, EditError> {
    let unresolved = || EditError::OperandUnresolved {
        node: spoken(),
        slot,
        read: Box::new(read.clone()),
    };
    let var = match read {
        crate::Operand::Node(id) => {
            if doc.node(*id).is_none() {
                return Err(EditError::UnresolvedInput {
                    input: SpokenNode::absent(*id),
                });
            }
            let space_seat = expected == crate::SlotKind::Is(crate::VarKind::Space);
            let outputs = doc.seat_outputs(*id, space_seat);
            match outputs.as_slice() {
                [] => {
                    return Err(EditError::DefinesNothing {
                        input: doc.spoken(*id),
                        slot,
                    });
                }
                [one] => *one,
                _ => {
                    return Err(EditError::AmbiguousOutput {
                        input: doc.spoken(*id),
                        slot,
                        ports: doc
                            .signature(*id)
                            .unwrap_or_default()
                            .into_iter()
                            .map(|(name, _)| name)
                            .collect(),
                    });
                }
            }
        }
        crate::Operand::Output { node: id, port } => {
            if doc.node(*id).is_none() {
                return Err(EditError::UnresolvedInput {
                    input: SpokenNode::absent(*id),
                });
            }
            doc.output(*id, *port).ok_or_else(unresolved)?
        }
        crate::Operand::Var(var) => *var,
        crate::Operand::Name(name) => doc.var_named(name.as_str()).ok_or_else(unresolved)?,
        // Minted at the singleton of its names' kind where the seat
        // admits several, and then read like any variable: a measure's
        // primitive that does not admit that kind refuses here.
        crate::Operand::Select { body, names } => {
            mint_selection(doc, spoken, slot, body, names, expected)?
        }
        crate::Operand::Pose(def) => mint_pose(doc, spoken, slot, def)?,
        crate::Operand::Pose2(def) => mint_pose2(doc, &Lowering::none(), spoken, def)?,
        crate::Operand::Pick { placement, of } => mint_pick(doc, spoken, slot, placement, of)?,
        crate::Operand::Source(body) => mint_source(doc, spoken, slot, body, expected)?,
    };
    // A selection read here is read in a body this seat admits, whoever
    // authored it: a selection of a pattern's copies, authored at a mate
    // side, is no reader's but a side's (`persist::check` holds the
    // stored document to the same rule). And it is in its kind's stored
    // form, however it was minted: a selection read by id is held to
    // `Select::fault` as one authored here is.
    // A selection a pose read here reaches, named or written in place,
    // is read at this seat too: a mate side's plane is its face's.
    if let Some(fault) = seat_selections(doc, var).into_iter().find_map(|leaf| {
        let select = doc.selection(leaf)?;
        selection_body_fault(doc, slot, &select.body)
    }) {
        return Err(EditError::SelectionShape {
            node: spoken(),
            slot,
            fault,
        });
    }
    if let Some(select) = doc.selection(var) {
        if let Some(fault) = doc
            .var(var)
            .and_then(|held| crate::var::Select::fault(held.kind(), &select.names))
        {
            return Err(EditError::SelectionShape {
                node: spoken(),
                slot,
                fault,
            });
        }
        let body = &select.body;
        let expected = match body.is_indexed() {
            true => crate::SlotKind::Is(VarKind::Bodies),
            false => selection_body_kind(slot),
        };
        check_read(
            doc,
            spoken,
            slot,
            body.read,
            expected,
            Reader::Observes,
            unresolved,
        )?;
    }
    check_read(doc, spoken, slot, var, expected, reader, unresolved)
}

/// **A line of a profile defined at an axis seat, minted**
/// ([`crate::Pose2Def`]): each number lowered as the slot of its address
/// lowers a formula ([`SlotId::AxisLine`]), and one anonymous variable
/// minted for the seat to read. Whether the line is one the node may
/// turn about is the written node's to answer ([`check_written_node`]).
fn mint_pose2<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    lowering: &Lowering,
    spoken: &impl Fn() -> SpokenNode,
    def: &crate::Pose2Def<Formula>,
) -> Result<VarId, EditError> {
    let stored = def.try_map(&mut |at, formula| {
        let slot = SlotId::AxisLine(at);
        let mut formula = formula.clone();
        zero_at(Some(at.dimension()), &mut formula);
        slot_admits(slot, profile::ReadAs::default(), &formula)?;
        let var = lowering
            .slot(doc, &formula)
            .map_err(|fault| fault.at(doc, spoken(), ExprSite::Slot(slot)))?;
        let reader = Expr::var(var, at.dimension());
        check_reads(doc, &spoken(), ExprSite::Slot(slot), &reader)?;
        Ok::<_, EditError>(var)
    })?;
    mint_anonymous(doc, WrittenDef::Pose2(stored))
}

/// **A pose defined at a seat, minted** (D10): each read lowered at the
/// kinds it admits, as an operand of the seat (a selection authored in
/// it minted there), a read through a role at the kind that offers the
/// role, each formula to the scalar its slot stores at the slot's
/// dimension, and one anonymous pose variable minted for the seat to
/// read, of the definition's kind (a move's, a flip's or a carried
/// pose's is its read's). A flip of a flip is the pose it flips,
/// normalised here rather than minted; a role whose projection the read
/// does not admit refuses ([`EditError::PoseShape`]). A pose defined at
/// two seats is two variables; a seat shares one by reading it by id or
/// name.
fn mint_pose<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    def: &crate::pose::PoseDef<crate::Operand, Formula>,
) -> Result<VarId, EditError> {
    use crate::pose::{PoseDef, PoseFault, RoleRead};
    let shape = |fault| EditError::PoseShape {
        node: spoken(),
        slot,
        fault,
    };
    // A flip of a flip is the pose it flips: an involution the door
    // normalises to one side (FORK-S3M), so the twice-flipped read is
    // lowered where the inner flip's read would have been, at what a
    // flip admits — a point, which has no sense, still refuses.
    if let PoseDef::Flip {
        pose:
            RoleRead {
                read: crate::Operand::Pose(inner),
                role: None,
            },
    } = def
        && let PoseDef::Flip {
            pose: RoleRead {
                read: twice,
                role: None,
            },
        } = inner.as_ref()
    {
        let sensed = crate::SlotKind::Pose(crate::pose::PoseAdmits::Sensed);
        return lower_operand(doc, spoken, slot, twice, sensed);
    }
    let reads: Vec<_> = def
        .reads()
        .into_iter()
        .map(|(which, _, role, admits)| (which, role, admits))
        .collect();
    let mut at = reads.iter();
    // Two passes, the reads then the formulas, each holding the document
    // alone: the reads mint first, as a node's operands do.
    let read: PoseDef<VarId, Formula> = def.try_map(
        &mut |_, read| {
            let &(which, role, admits) = at
                .next()
                .unwrap_or_else(|| unreachable!("one admitted kind per read, in one order"));
            let Some(role) = role else {
                return lower_operand(doc, spoken, slot, read, admits);
            };
            let var = lower_operand(doc, spoken, slot, read, crate::SlotKind::Is(role.of()))?;
            if crate::pose::role_kind(role.of(), role, admits).is_none() {
                return Err(shape(PoseFault::Role {
                    read: which,
                    role,
                    found: role.of(),
                    expected: admits,
                }));
            }
            Ok(var)
        },
        &mut |_, formula| Ok::<_, EditError>(formula.clone()),
    )?;
    let stored: PoseDef = read.try_map(&mut |_, &var| Ok(var), &mut |pose_slot, formula| {
        let zero;
        let formula = if formula.is_zero() {
            zero = Formula::zero(pose_slot.dimension());
            &zero
        } else {
            formula
        };
        let var = Lowering::none()
            .slot(doc, formula)
            .map_err(|fault| fault.at(doc, spoken(), ExprSite::Slot(slot)))?;
        let found = doc.var(var).map_or(VarKind::Scalar, Var::kind);
        let expected = VarKind::from(pose_slot.dimension());
        if found != expected {
            return Err(EditError::SlotVarKind {
                var: Box::new(doc.spoken_var(var)),
                node: spoken(),
                slot,
                found,
                expected: crate::SlotKind::Is(expected),
            });
        }
        Ok(var)
    })?;
    // A flip of a flip defined elsewhere, read plainly, is its read: the
    // same normalisation over a variable.
    if let PoseDef::Flip {
        pose: RoleRead {
            read: pose,
            role: None,
        },
    } = &stored
        && let Some(VarDef::Pose(PoseDef::Flip {
            pose: RoleRead {
                read: twice,
                role: None,
            },
        })) = doc.var(*pose).map(Var::def)
    {
        return Ok(*twice);
    }
    // One whose inner flip reads through a role is that pose read
    // through the role, which only a read can say: refused, not stored.
    if let PoseDef::Flip {
        pose: RoleRead {
            read: pose,
            role: None,
        },
    } = &stored
        && let Some(VarDef::Pose(PoseDef::Flip {
            pose: RoleRead { role: Some(_), .. },
        })) = doc.var(*pose).map(Var::def)
    {
        return Err(shape(PoseFault::DoubleFlip));
    }
    // A copy carries the pose: what it reads as the copy is a
    // placement's output.
    if let PoseDef::Carried { copy, .. } = &stored
        && !matches!(
            doc.operation_of(*copy).and_then(|at| doc.node(at)),
            Some(node) if node.makes_a_copy()
        )
    {
        return Err(shape(PoseFault::NotACopy { var: *copy }));
    }
    let Some(kind) = stored.kind_over(|&read| doc.var(read).map(Var::kind)) else {
        // A lowered read is live, so only a cut's pair makes no kind.
        let PoseDef::Cut { pose, by } = &stored else {
            unreachable!("every definition but a cut has a kind over live reads")
        };
        let of = |read: &RoleRead<VarId>| {
            crate::mate::side_kind(doc, *read)
                .unwrap_or_else(|| unreachable!("a lowered read is live"))
        };
        return Err(shape(PoseFault::NoCut {
            pose: of(pose),
            by: of(by),
        }));
    };
    mint_anonymous(doc, WrittenDef::Pose(kind, stored))
}

/// **What a selection authored at `slot` may be read in**: a `Body`, or
/// at a mate side a `Bodies` too — a pattern's copies, the name's
/// `Instance(i)` saying which one, as the member walk reads it.
pub(crate) fn selection_body_kind(slot: SlotId) -> crate::SlotKind {
    match slot {
        SlotId::Operand(crate::OperandSlot::Side { .. }) => crate::SlotKind::Placeable,
        _ => crate::SlotKind::Is(VarKind::Body),
    }
}

/// **What is wrong with a selection's body read at `slot`**, beyond its
/// kind: a member read by other than its family's rank of indices
/// ([`crate::node::InputFault::IndexRank`]), or at a mate side an
/// index that is no written count ([`crate::var::SelectionFault::SideIndex`]).
/// The edit door asks it of every selection a seat reads, and the load
/// door of every selection it holds.
pub(crate) fn selection_body_fault<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    slot: SlotId,
    body: &crate::BodyRead<VarId>,
) -> Option<crate::var::SelectionFault> {
    // A body whose operation is gone is a strand (VR7), asked no rank.
    if !body.is_indexed() || doc.unresolved_read(body.read).is_some() {
        return None;
    }
    // Only an operand seat reads a selection or a pose: every other slot
    // holds a scalar, a count or a profile expression, whose kind no
    // selection or pose has, and `check_read` refuses the read there by
    // kind. So no rank goes unchecked here.
    let seat = match slot {
        SlotId::Operand(seat) | SlotId::Index { seat, .. } => seat,
        _ => return None,
    };
    // A family's rank is its binder's (D10 `[repetition]`).
    let rank = doc
        .yielding(doc.through_sources(body.read).read)
        .map_or(0, |binder| doc.binder_indices(binder).len());
    if body.at.len() != rank {
        return Some(crate::var::SelectionFault::Input(Box::new(
            crate::node::InputFault::IndexRank {
                seat,
                found: body.at.len(),
                rank,
            },
        )));
    }
    if !matches!(seat, crate::OperandSlot::Side { .. }) {
        return None;
    }
    body.at
        .iter()
        .position(|&index| written_count(doc, index).is_none())
        .map(|k| crate::var::SelectionFault::SideIndex { k })
}

/// **The count `index` holds where it is written in the document**: a
/// free count, its value a number the document holds, or a count
/// literal lowered anonymously. `None` for any other variable, whose
/// value is an evaluation's.
pub(crate) fn written_count<P>(doc: &Doc<P>, index: VarId) -> Option<i64> {
    match doc.var(index).map(Var::def)? {
        VarDef::Free(crate::doc::FreeVar::Count { value }) => Some(*value),
        VarDef::Defined(expr) if doc.var_name(index).is_none() => expr.as_integer(),
        _ => None,
    }
}

/// **The count an authored index holds where it is written in the
/// document**, by [`written_count`]'s rule: a count literal, or a read
/// of a variable, by id or by name, holding its count in the document.
/// `None` for an expression, or a count no `u32` holds.
pub(crate) fn written_index<P>(doc: &Doc<P>, index: &Formula) -> Option<u32> {
    let value = match index.kind() {
        crate::expr::ExprKind::Integer(value) => *value,
        crate::expr::ExprKind::Var(var) => written_count(doc, *var)?,
        crate::expr::ExprKind::Leaf(crate::expr::AuthoredLeaf::Name(name)) => {
            written_count(doc, doc.var_named(name.as_str())?)?
        }
        _ => return None,
    };
    u32::try_from(value).ok()
}

/// **The index values a stored member read writes**
/// ([`written_count`] each), one per index, outermost first; `None`
/// where an index is no written count or no `u32` holds it.
pub(crate) fn written_member<P>(doc: &Doc<P>, body: &crate::BodyRead<VarId>) -> Option<Vec<u32>> {
    written_key(doc, &body.at)
}

/// The index values the stored key `at` writes ([`written_member`]).
pub(crate) fn written_key<P>(doc: &Doc<P>, at: &[VarId]) -> Option<Vec<u32>> {
    at.iter()
        .map(|&index| u32::try_from(written_count(doc, index)?).ok())
        .collect()
}

/// **A selection authored at a seat, minted** (D10): the body read
/// lowered as a `Body` operand, or a member's as a family's with each
/// index lowered as a `Count` slot of the selection, the names checked
/// live and in the stored form of the seat's selection kind, and one
/// anonymous selection variable minted for the seat to read. A
/// selection authored at two seats is two variables. A member read is
/// stored as written: `xs[k]` reads one member, and `xs` the family.
fn mint_selection<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    body: &crate::BodyRead<Formula>,
    names: &[StableName],
    expected: crate::SlotKind,
) -> Result<VarId, EditError> {
    // The selection's body read observes, and may name a world copy:
    // every seat reading the selection is then asked whether it may
    // read that copy (`Doc::read_fault`).
    let read = lower_read(
        doc,
        spoken,
        slot,
        &body.read,
        match body.is_indexed() {
            true => crate::SlotKind::Is(VarKind::Bodies),
            false => selection_body_kind(slot),
        },
        Reader::Observes,
    )?;
    let mut at = Vec::with_capacity(body.at.len());
    for (k, formula) in body.rows() {
        let index = match slot {
            SlotId::Operand(seat) => SlotId::Index { seat, k },
            other => other,
        };
        at.push(lower_index(
            doc,
            &Lowering::none(),
            &spoken(),
            index,
            formula,
        )?);
    }
    let body = crate::BodyRead { read, at };
    let shape = |fault| EditError::SelectionShape {
        node: spoken(),
        slot,
        fault,
    };
    // A whole body named at a measure or clearance seat is a read of that
    // body: the name must be the body read's, its operation's or upstream
    // of it.
    if let ([name], crate::SlotKind::Measured(_) | crate::SlotKind::Cleared) = (names, expected)
        && name.kind == EntityKind::Body
    {
        if !doc.nodes.contains_key(&name.node) {
            return Err(EditError::DeclareNamesMissingNode {
                name: doc.spoken_name(name),
            });
        }
        let on_body = !body.is_indexed()
            && doc.read_operation(body.read).is_some_and(|at| {
                at == name.node || crate::doc::strict_ancestors(doc, at).contains(&name.node)
            });
        if !on_body {
            return Err(shape(crate::var::SelectionFault::OtherBody));
        }
        return Ok(body.read);
    }
    let entity = selection_entity(expected, names);
    let kind = expected
        .selection_kind(entity)
        .ok_or_else(|| shape(crate::var::SelectionFault::Seat { entity }))?;
    if let Some(fault) = crate::var::Select::fault(kind, names) {
        return Err(match fault {
            crate::var::SelectionFault::Kind {
                at,
                found,
                expected,
            } => EditError::SelectionNameKind {
                node: spoken(),
                slot,
                at,
                name: doc.spoken_name(&names[at]),
                found,
                expected,
            },
            fault => shape(fault),
        });
    }
    for name in names {
        check_written_name(doc, doc, name, |name| EditError::DeclareNamesMissingNode {
            name,
        })?;
    }
    mint_anonymous(
        doc,
        WrittenDef::Select(
            kind,
            crate::var::Select {
                body,
                names: names.to_vec(),
            },
        ),
    )
}

/// **A pick authored at a seat, minted** (D10 `[placement.placement]`):
/// the copy read lowered as a `Body` and held to be a placement's or an
/// instance's output, the path walked through the source's placements
/// and `⊔` operands ([`pick_fault`]), and one anonymous pick variable
/// minted for the seat to read. An instance's path is in its part, which
/// the door does not hold: its pieces are the evaluation's to answer.
fn mint_pick<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    placement: &crate::Operand,
    of: &[VarId],
) -> Result<VarId, EditError> {
    let copy = lower_read(
        doc,
        spoken,
        slot,
        placement,
        crate::SlotKind::Is(VarKind::Body),
        Reader::Observes,
    )?;
    let refused = |at| EditError::PickPath {
        node: spoken(),
        slot,
        at,
    };
    if let Some(at) = pick_fault(doc, copy, of) {
        return Err(refused(at));
    }
    mint_anonymous(
        doc,
        WrittenDef::Pick(crate::var::Pick {
            placement: copy,
            of: of.to_vec(),
        }),
    )
}

/// **A source authored at a seat** (VARIABLES VR4): the one rule a
/// placement's read goes through. Its body read is lowered as the seat
/// (`expected`) reads a body — one member of a family where it is indexed,
/// each index a `Count` written at the seat. A plain read of a source is
/// that source, shared: the seat reads it, and VR2 asks for its name where
/// it is anonymous and read already. Any other read mints one anonymous
/// source for the seat to read. A member read is stored as written.
fn mint_source<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    body: &crate::BodyRead<Formula>,
    expected: crate::SlotKind,
) -> Result<VarId, EditError> {
    let read = lower_read(
        doc,
        spoken,
        slot,
        &body.read,
        match body.is_indexed() {
            true => crate::SlotKind::Is(VarKind::Bodies),
            false => expected,
        },
        Reader::of(expected),
    )?;
    if !body.is_indexed() && doc.source(read).is_some() {
        return Ok(read);
    }
    let mut at = Vec::with_capacity(body.at.len());
    for (k, formula) in body.rows() {
        let index = match slot {
            SlotId::Operand(seat) => SlotId::Index { seat, k },
            other => other,
        };
        at.push(lower_index(
            doc,
            &Lowering::none(),
            &spoken(),
            index,
            formula,
        )?);
    }
    mint_anonymous(doc, WrittenDef::Source(crate::BodyRead { read, at }))
}

/// **A declared source's body read as the door writes it** (VR4): a
/// node, a port, or a variable by id or name, held to be a body (a
/// member read's to be a family of them), each index of a member read
/// a `Count` lowered in the document's names and the edit's fresh
/// table — a lone variable as itself, any other formula an anonymous
/// definition the source alone reads.
fn lower_source_decl<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    lowering: &Lowering,
    var: &SpokenVar,
    body: &crate::BodyRead<Formula>,
) -> Result<WrittenDef, EditError> {
    let refused = |fault| EditError::SourceRead {
        var: var.clone(),
        fault,
    };
    let unresolved = || {
        refused(SourceFault::Unresolved {
            read: Box::new(body.read.clone()),
        })
    };
    let read = match &body.read {
        crate::Operand::Node(id) => match doc.seat_outputs(*id, false).as_slice() {
            [one] => *one,
            _ => return Err(unresolved()),
        },
        crate::Operand::Output { node, port } => doc.output(*node, *port).ok_or_else(unresolved)?,
        crate::Operand::Var(read) => *read,
        crate::Operand::Name(name) => doc.var_named(name.as_str()).ok_or_else(unresolved)?,
        crate::Operand::Select { .. }
        | crate::Operand::Pose(_)
        | crate::Operand::Pose2(_)
        | crate::Operand::Pick { .. }
        | crate::Operand::Source(_) => return Err(refused(SourceFault::WrittenInPlace)),
    };
    let Some(held) = doc.var(read) else {
        return Err(unresolved());
    };
    let expected = crate::SlotKind::Is(match body.is_indexed() {
        true => VarKind::Bodies,
        false => VarKind::Body,
    });
    // A source reading a family whole is that family to its readers,
    // each of which reads it whole or by member (D10 `[repetition]`).
    let family = !body.is_indexed() && doc.family_through_sources(read);
    if !family
        && let Some(crate::doc::ReadFault::Kind { found }) =
            doc.read_fault(read, held, expected, Reader::Constructs)
    {
        return Err(refused(SourceFault::Kind { found }));
    }
    if let Some(rank) = doc.member_rank_fault(read, body.at.len()) {
        return Err(refused(SourceFault::IndexRank {
            found: body.at.len(),
            rank,
        }));
    }
    let mut at = Vec::with_capacity(body.at.len());
    for (k, formula) in body.rows() {
        let expr = lowering.lower_definition(doc, var, formula)?;
        if expr.dim() != Dimension::Count {
            return Err(refused(SourceFault::IndexNotCount {
                k,
                found: expr.dim(),
            }));
        }
        at.push(match expr.as_var() {
            Some(index) => index,
            None => mint_anonymous(doc, WrittenDef::Defined(expr))?,
        });
    }
    Ok(WrittenDef::Source(crate::BodyRead { read, at }))
}

/// **Why `of` names no piece of the copy `copy`**, or `None`: `Some(None)`
/// where `copy` is no placement's or instance's output or `of` is empty,
/// `Some(Some(k))` where step `k` names no one operand of the `⊔` the walk
/// reaches before it: none, or one the `⊔` reads twice, which two pieces
/// answer to. The walk goes through each placement to its source, and
/// through a pick to the piece it reads, so a pick of a pick walks only
/// the piece the inner pick kept. A walk entering an instance is in its
/// part, which the door does not hold (`DocEdit::UpdateReference`: no
/// edit door reads across the seam), so it stops there and the
/// evaluation answers ([`crate::NodeErrorKind::NoSuchPiece`]).
pub(crate) fn pick_fault<P>(doc: &Doc<P>, copy: VarId, of: &[VarId]) -> Option<Option<usize>> {
    let copied = matches!(
        doc.operation_of(copy).and_then(|at| doc.node(at)),
        Some(node) if node.makes_a_copy()
    );
    if !copied || of.is_empty() {
        return Some(None);
    }
    // A pick of a pick walks the inner pick's path first, then `of`
    // ([`Doc::pick_path`]); a step is counted in `of`.
    let (at, mut path) = doc.pick_path(copy).unwrap_or((copy, Vec::new()));
    let inner = path.len();
    path.extend_from_slice(of);
    let fault = own_steps(doc, at, &path).err()?;
    Some(Some(fault.saturating_sub(inner)))
}

/// **How many steps of `path`, from the body `at` on, are `doc`'s own**
/// ([`walk_path`]).
pub(crate) fn own_steps<P>(doc: &Doc<P>, at: VarId, path: &[VarId]) -> Result<usize, usize> {
    walk_path(doc, at, path).map(|walk| walk.lists.len())
}

/// Whose ids each step of a path is in ([`walk_path`]).
pub(crate) struct PathWalk {
    /// The `⊔` of the document that each of its own steps names a piece of.
    pub(crate) lists: Vec<RecipeNodeId>,
    /// The instance that the next step is in the part of, and the whole path
    /// from that part's product, to the end; `None` where every step is the
    /// document's own.
    pub(crate) part: Option<(RecipeNodeId, Vec<VarId>)>,
}

/// **The walk of `path` from the body `at` on**: each of `doc`'s own steps
/// names a piece of a `⊔` of `doc`, and the first that does not steps into an
/// instance's part, whose ids it and every later one are in. The step that
/// names no one operand of the `⊔` reached, where one does not
/// ([`pick_fault`] says how the walk goes).
pub(crate) fn walk_path<P>(doc: &Doc<P>, mut at: VarId, path: &[VarId]) -> Result<PathWalk, usize> {
    // What a read denotes once its placements and picks are walked: the
    // body it copies, or a body inside an instance's part, by its path there.
    // A pick's path can enter a part at any of its steps, so its last says
    // which by all of them.
    enum Copied {
        Body(VarId),
        Part(RecipeNodeId, Vec<VarId>),
    }
    let reach = |mut var: VarId| loop {
        if let Some(pick) = doc.pick(var) {
            if let Ok(PathWalk {
                part: Some((instance, inner)),
                ..
            }) = walk_path(doc, pick.placement, &pick.of)
            {
                return Copied::Part(instance, inner);
            }
            var = *pick.of.last().unwrap_or(&pick.placement);
            continue;
        }
        match doc.operation_of(var).map(|at| (at, doc.node(at))) {
            Some((_, Some(Node::Place { source, .. }))) => {
                var = doc.through_sources(source.read).read;
            }
            Some((instance, Some(Node::InstantiatePart { .. }))) => {
                return Copied::Part(instance, Vec::new());
            }
            _ => return Copied::Body(var),
        }
    };
    let mut lists = Vec::new();
    for (k, &step) in path.iter().enumerate() {
        let var = match reach(at) {
            Copied::Part(instance, mut inner) => {
                inner.extend_from_slice(&path[k..]);
                return Ok(PathWalk {
                    lists,
                    part: Some((instance, inner)),
                });
            }
            Copied::Body(var) => var,
        };
        let Some(list) = doc.operation_of(var) else {
            return Err(k);
        };
        let Some(Node::Assemble { members }) = doc.node(list) else {
            return Err(k);
        };
        let reads = members.seated();
        if reads.iter().filter(|(_, read)| read.read == step).count() != 1 {
            return Err(k);
        }
        lists.push(list);
        at = step;
    }
    Ok(PathWalk { lists, part: None })
}

/// **The entity kind a selection of `names` at a seat of `expected`
/// is minted for**, which [`crate::var::Select::fault`] then holds
/// every name to: at a seat of one selection kind ([`crate::SlotKind::Is`])
/// that kind's, whatever the names say, so the first name of another
/// kind is the one reported; at a seat admitting several (a measure's
/// reference) its first name's, the seat answering for that kind.
fn selection_entity(expected: crate::SlotKind, names: &[StableName]) -> EntityKind {
    match (expected, names.first()) {
        (crate::SlotKind::Is(kind), _) if let Some((entity, _)) = kind.selection() => entity,
        (_, Some(name)) => name.kind,
        (_, None) => EntityKind::Face,
    }
}

/// [`lower_operand`]'s checks of the variable an operand resolved to:
/// live, and then [`Doc::read_fault`] — the load door's rule too —
/// rendered in this module's vocabulary.
#[allow(clippy::too_many_arguments)] // the read and its seat, whole: one caller
fn check_read<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    spoken: &impl Fn() -> SpokenNode,
    slot: SlotId,
    var: VarId,
    expected: crate::SlotKind,
    reader: Reader,
    unresolved: impl Fn() -> EditError,
) -> Result<VarId, EditError> {
    let Some(held) = doc.var(var) else {
        return Err(unresolved());
    };
    match doc.read_fault(var, held, expected, reader) {
        None => Ok(var),
        Some(crate::doc::ReadFault::Kind { found }) => Err(EditError::SlotVarKind {
            var: Box::new(doc.spoken_var(var)),
            node: spoken(),
            slot,
            found,
            expected,
        }),
    }
}

/// **One formula lowered into `doc` as a slot's**, outside any edit:
/// the variable the door would store for it, minted into `doc` where
/// the door would mint one. The test support's stored forms are built
/// through it, so a row that places a node by hand holds what the door
/// writes.
///
/// # Errors
///
/// A formula that does not lower, or reads what `doc` cannot answer.
#[doc(hidden)]
pub fn lower_slot_into<P>(doc: &mut Doc<P>, formula: &Formula) -> Result<VarId, EditError> {
    Lowering::none().slot(doc, formula).map_err(|fault| {
        fault.at(
            doc,
            SpokenNode::absent(RecipeNodeId::new(0, 0)),
            ExprSite::Payload,
        )
    })
}

/// **A selection minted into `doc` as given**, outside any edit: of the
/// kind a selection of `names` at `slot` is minted at, reading `body`,
/// with no door around it. The test support's shape rows build their
/// selections through it.
///
/// # Panics
///
/// If `slot` reads no selection of the names' entity kind.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[track_caller]
#[allow(clippy::expect_used)]
pub fn selection_into<P>(
    doc: &mut Doc<P>,
    slot: crate::OperandSlot,
    body: impl Into<crate::BodyRead<VarId>>,
    names: &[StableName],
) -> VarId {
    let entity = selection_entity(slot.kind(), names);
    let kind = slot
        .kind()
        .selection_kind(entity)
        .expect("a seat that reads a selection of these names");
    let def = WrittenDef::Select(
        kind,
        crate::var::Select {
            body: body.into(),
            names: names.to_vec(),
        },
    );
    let id = doc.mint.declare_anonymous(&def);
    doc.vars_mut().insert(id, Var::written(def));
    id
}

/// **A source minted into `doc` as given**, outside any edit: a read of
/// `body`, with no door around it.
#[cfg(any(test, feature = "test-support"))]
pub fn source_into<P>(doc: &mut Doc<P>, body: crate::BodyRead<VarId>) -> VarId {
    let def = WrittenDef::Source(body);
    let id = doc.mint.declare_anonymous(&def);
    doc.vars_mut().insert(id, Var::written(def));
    id
}

/// **A pick minted into `doc` as given**, outside any edit: the piece
/// `of` names of the copy `placement` reads, with no door around it.
#[cfg(any(test, feature = "test-support"))]
pub fn pick_into<P>(doc: &mut Doc<P>, placement: VarId, of: &[VarId]) -> VarId {
    let def = WrittenDef::Pick(crate::var::Pick {
        placement,
        of: of.to_vec(),
    });
    let id = doc.mint.declare_anonymous(&def);
    doc.vars_mut().insert(id, Var::written(def));
    id
}

/// **A line of a profile minted into `doc` as given**, outside any edit,
/// with no door around it.
#[cfg(any(test, feature = "test-support"))]
pub fn line_into<P>(doc: &mut Doc<P>, line: crate::Pose2Def) -> VarId {
    let def = WrittenDef::Pose2(line);
    let id = doc.mint.declare_anonymous(&def);
    doc.vars_mut().insert(id, Var::written(def));
    id
}

/// **A pose definition minted into `doc` as given**, outside any edit:
/// of the definition's kind ([`crate::pose::PoseDef::kind_over`]), reading what it
/// reads, with no door around it. The test support's rows build their
/// poses through it.
///
/// # Panics
///
/// If a read is not live, or a cut's two make no pose.
#[doc(hidden)]
#[track_caller]
#[allow(clippy::expect_used)]
pub fn pose_into<P>(doc: &mut Doc<P>, def: crate::pose::PoseDef) -> VarId {
    let kind = def
        .kind_over(|&read| doc.var(read).map(Var::kind))
        .expect("a pose definition reads live poses, and a cut a pair that makes one");
    let def = WrittenDef::Pose(kind, def);
    let id = doc.mint.declare_anonymous(&def);
    doc.vars_mut().insert(id, Var::written(def));
    id
}

/// **One authored node lowered into `doc`**, outside any edit: what the
/// insert door would store for it — its operands each lowered at its
/// seat ([`lower_operand`]), its slots each through
/// [`lower_slot_into`] — minting into `doc` where the door would mint.
/// The test support's stored nodes are built through it.
///
/// # Errors
///
/// An operand or a formula that does not lower in `doc`.
#[doc(hidden)]
pub fn lower_node_into<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    node: &Node<P::Authored, Formula>,
) -> Result<Node<P>, EditError> {
    let spoken = || SpokenNode::absent(RecipeNodeId::new(0, 0));
    let mut reads = lower_reads(doc, &Lowering::none(), node, None, &spoken)?.into_iter();
    node.try_map_slots(
        |p, g, r| P::lower(p, g, r),
        &mut |f| lower_slot_into(doc, f),
        &mut |_, _| {
            Ok(reads
                .next()
                .unwrap_or_else(|| unreachable!("one read per operand, walked in one order")))
        },
    )
}

/// **A name a definition reads that does not lower**, as the doors
/// refuse it of `var`'s definition.
fn definition_name_refusal<P>(
    doc: &Doc<P>,
    var: &SpokenVar,
    NameFault {
        name,
        read: as_kind,
        why,
    }: NameFault,
) -> EditError {
    match why {
        Unlowered::Unheld => EditError::DefinitionUnknownVarName {
            var: var.clone(),
            name,
        },
        Unlowered::Kind {
            var: read,
            declared,
        } => EditError::DefinitionVarKind {
            var: var.clone(),
            read: doc.spoken_var(read),
            declared,
            referenced: as_kind,
        },
    }
}

/// **Why a source is refused as declared** ([`EditError::SourceRead`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum SourceFault {
    /// Its read names no variable the document holds.
    Unresolved {
        /// The read.
        read: Box<crate::Operand>,
    },
    /// Its read is written in place (a selection, a pose, a pick or a
    /// source), which only a seat authors: a definition reads a variable
    /// by id or name, or a node or its port.
    WrittenInPlace,
    /// Its read is of a kind no source reads: a source reads one body, or
    /// a member of a family of them.
    Kind {
        /// The read's kind.
        found: VarKind,
    },
    /// A member read at `found` indices of a family of `rank` (VR4: a
    /// member is read at its family's rank).
    IndexRank {
        /// The indices written.
        found: usize,
        /// The family's rank.
        rank: usize,
    },
    /// Index `k` of a member read is no `Count`.
    IndexNotCount {
        /// The index's position.
        k: usize,
        /// Its dimension.
        found: Dimension,
    },
}

/// **Why a binder's yields are refused** ([`EditError::Yields`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YieldsFault {
    /// The variable named is no binder's first index.
    NotABinder,
    /// A yield is an index, which its binder mints rather than yields.
    Index {
        /// The yield.
        var: Box<SpokenVar>,
    },
    /// A yield is written twice.
    Twice {
        /// The yield.
        var: Box<SpokenVar>,
    },
    /// A yield is another binder's.
    Elsewhere {
        /// The yield.
        var: Box<SpokenVar>,
        /// The binder yielding it.
        binder: Box<SpokenVar>,
    },
    /// The yields are empty: a binder yields what repeats in it, and one
    /// that yields nothing is refused (an assertion inside is its own
    /// yield, and needs none written).
    Nothing,
    /// A yield reads none of the binder's indices, so it repeats nothing.
    Outside {
        /// The yield.
        var: Box<SpokenVar>,
    },
}

/// **Why an index is refused as declared** ([`EditError::Index`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexFault {
    /// Its count is of another dimension.
    CountNotCount {
        /// The count's dimension.
        found: Dimension,
    },
    /// What it is declared after is no index of the document.
    AfterNoIndex,
    /// The index it is declared after already has an index after it:
    /// a binder's indices are one sequence, outermost first.
    AfterTaken {
        /// The index already after it.
        taken: Box<SpokenVar>,
    },
}

/// **A declared definition as the door writes it**: a free one as
/// handed, a defined one lowered in the document's names and the
/// edit's fresh table, a name that does not lower refusing in the words
/// [`check_definition`] gives a faulty read of `var`'s definition; an
/// index its count lowered so, and what it is within an index of the
/// document.
fn lower_decl<P: crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    lowering: &Lowering,
    var: &SpokenVar,
    decl: &VarDecl,
) -> Result<WrittenDef, EditError> {
    match decl {
        VarDecl::Free(free) => Ok(WrittenDef::Free(free.clone())),
        VarDecl::Defined(formula) => lowering
            .lower_definition(doc, var, formula)
            .map(WrittenDef::Defined),
        VarDecl::Index { count, after } => {
            let refused = |fault| EditError::Index {
                var: var.clone(),
                fault,
            };
            if count.dim() != Dimension::Count {
                return Err(refused(IndexFault::CountNotCount { found: count.dim() }));
            }
            let seat = match after {
                // A redefined binder keeps what it yields.
                None => crate::IndexSeat::Binder {
                    yields: doc
                        .var(var.id())
                        .and_then(|held| held.def().index())
                        .and_then(|index| match &index.seat {
                            crate::IndexSeat::Binder { yields } => Some(yields.clone()),
                            crate::IndexSeat::After(_) => None,
                        })
                        .unwrap_or_default(),
                },
                Some(after) => {
                    let before = lowering
                        .lower_definition(doc, var, after)?
                        .as_var()
                        .filter(|&at| {
                            at != var.id() && doc.var(at).is_some_and(|v| v.def().index().is_some())
                        })
                        .ok_or_else(|| refused(IndexFault::AfterNoIndex))?;
                    if let Some(taken) = doc.index_after(before).filter(|&taken| taken != var.id())
                    {
                        return Err(refused(IndexFault::AfterTaken {
                            taken: Box::new(doc.spoken_var(taken)),
                        }));
                    }
                    crate::IndexSeat::After(before)
                }
            };
            let count = lowering.lower_definition(doc, var, count)?;
            Ok(WrittenDef::Index(crate::Index { count, seat }))
        }
        VarDecl::Source(body) => lower_source_decl(doc, lowering, var, body),
        VarDecl::Threads(table) => Ok(WrittenDef::Threads(table.clone())),
        VarDecl::Size { table, size } => {
            let table = match (doc.resolve_var(table), table) {
                (Some(table), _) => table,
                (None, VarRef::Name(name)) => {
                    return Err(EditError::DefinitionUnknownVarName {
                        var: var.clone(),
                        name: name.clone(),
                    });
                }
                (None, VarRef::Id(table)) => {
                    return Err(EditError::DefinitionUnresolvedVar {
                        var: var.clone(),
                        read: doc.spoken_var(*table),
                    });
                }
            };
            let size = size.try_map(|length| lowering.lower_definition(doc, var, length))?;
            crate::SizeDef::new(table, size)
                .map(WrittenDef::Size)
                .map_err(EditError::Dimension)
        }
        VarDecl::Text(text) => {
            let held = doc.var(var.id()).and_then(|held| held.def().text());
            let kept = text.kept(held).map_err(|fault| EditError::TextIdsRefused {
                var: var.clone(),
                fault,
            })?;
            let ids = doc.mint.write_text(var.id(), &text.chars, &kept);
            Ok(WrittenDef::Text(crate::Text::new(text.chars.clone(), ids)))
        }
        VarDecl::Font(font) => Ok(WrittenDef::Font(font.clone())),
    }
}

/// **A `SetProgram`'s loops as the door writes them**, each lowered in
/// one walk ([`lower_value`]); the first that does not lower refuses
/// at the profile's address of its first argument, in program order,
/// that does not. An argument no row addresses refuses at the
/// profile's payload.
fn lower_loops<P>(
    new: &mut Doc<P>,
    lowering: &Lowering,
    node: SpokenNode,
    loops: &[crate::LoopEntry<Formula>],
) -> Result<Vec<crate::LoopEntry>, EditError> {
    let mut lowered = Vec::with_capacity(loops.len());
    for (li, lp) in loops.iter().enumerate() {
        let mut lp = lp.clone();
        for ((step, arg), formula) in lp.rows_mut() {
            let loop_ = crate::program::program_index(li);
            zero_at(SlotId::Profile { loop_, step, arg }.dimension(), formula);
        }
        let lp = &lp;
        let rows: Vec<(SlotId, &Formula)> = lp
            .rows()
            .into_iter()
            .map(|((step, arg), formula)| {
                let loop_ = crate::program::program_index(li);
                (SlotId::Profile { loop_, step, arg }, formula)
            })
            .collect();
        let lp = lower_value(new, lowering, &rows, |f| lp.try_map_slots(&mut |e| f(e))).map_err(
            |unlowered| {
                unlowered.refuse(
                    new,
                    || node.clone(),
                    ExprSite::Slot,
                    |fault| fault.at(new, node.clone(), ExprSite::Payload),
                )
            },
        )?;
        lowered.push(lp);
    }
    Ok(lowered)
}

/// **The reads of one expression an edit writes**, against the
/// document's table, in this door's vocabulary: every leaf must read a
/// live variable at its kind. The rule is `Doc::var_read_faults`, which
/// the load door reads too.
fn check_reads<P>(
    doc: &Doc<P>,
    node: &SpokenNode,
    site: ExprSite,
    expr: &Expr,
) -> Result<(), EditError> {
    let Some(fault) = doc.var_read_faults(expr).into_iter().next() else {
        return Ok(());
    };
    Err(read_refusal(doc, node.clone(), site, fault))
}

/// **A faulty read as this door refuses it**, at its address: the one
/// vocabulary [`check_reads`] and the lowering's kind faults
/// ([`name_refusal`]) share.
fn read_refusal<P>(
    doc: &Doc<P>,
    node: SpokenNode,
    site: ExprSite,
    fault: VarReadFault,
) -> EditError {
    match (site, fault) {
        (ExprSite::Slot(slot), VarReadFault::Unminted { var } | VarReadFault::Dead { var }) => {
            EditError::SlotUnresolvedVar {
                var: doc.spoken_var(var),
                node,
                slot,
            }
        }
        (ExprSite::Payload, VarReadFault::Unminted { var } | VarReadFault::Dead { var }) => {
            EditError::PayloadUnresolvedVar {
                var: doc.spoken_var(var),
                node,
            }
        }
        (
            ExprSite::Slot(slot),
            VarReadFault::Kind {
                var,
                declared,
                referenced,
            },
        ) => EditError::SlotVarKind {
            var: Box::new(doc.spoken_var(var)),
            node,
            slot,
            found: declared,
            expected: crate::SlotKind::Is(referenced),
        },
        (
            ExprSite::Payload,
            VarReadFault::Kind {
                var,
                declared,
                referenced,
            },
        ) => EditError::PayloadVarKind {
            var: doc.spoken_var(var),
            node,
            declared,
            referenced,
        },
    }
}

/// Which door an edit of a STANDING variable came through: the three
/// carry-forward edits, which write one field of a definition and carry
/// the rest untouched; [`DocEdit::DefineVar`], which replaces the
/// definition whole and carries only the variable's identity, name and
/// kind; and [`DocEdit::RenameVar`] and [`DocEdit::DeleteVar`], which
/// touch no definition. The type keeps its carry-forward name for the
/// three it was minted for.
///
/// It exists so a refusal every such door shares can name the one the
/// caller actually used ([`EditError::UnknownVar`]). A door over a
/// further field adds an arm here and the compile names every sentence
/// that has to learn the word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryForwardDoor {
    /// [`DocEdit::DefineVar`] — the whole definition replaced, keeping
    /// the identity, the name and the kind. Not a carry-forward: nothing
    /// of the old definition survives it.
    Definition,
    /// [`DocEdit::SetVarValue`] — the number.
    Value,
    /// [`DocEdit::SetVarUnit`] — the notation.
    Notation,
    /// [`DocEdit::SetVarDistribution`] — the E1/E2 annotation.
    Annotation,
    /// [`DocEdit::RenameVar`] — the name, which is not the definition.
    Rename,
    /// [`DocEdit::DeleteVar`] — the variable itself.
    Delete,
    /// [`DocEdit::SetYields`] — what a binder yields.
    Yields,
    /// [`DocEdit::Sketch`] — that a number was only drawn.
    Sketch,
    /// [`DocEdit::SetHeld`] — whether a sketched number is held.
    Hold,
}

// The door as it appears inside a refusal's sentence, in the user's
// vocabulary rather than the enum's: "a value edit", not "Value".
impl core::fmt::Display for CarryForwardDoor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Definition => "a definition edit",
            Self::Value => "a value edit",
            Self::Notation => "a notation edit",
            Self::Annotation => "an annotation edit",
            Self::Rename => "a rename",
            Self::Delete => "a delete",
            Self::Yields => "a binder's yields",
            Self::Sketch => "a sketch",
            Self::Hold => "a hold",
        })
    }
}

/// **The one recourse for a variable the document does not hold**,
/// and the only home of its wording: a deleted one, or an address that
/// names none.
///
/// One mistake reaches two doors. Typing into the value field of a
/// variable the document no longer holds reaches a carry-forward edit,
/// which refuses [`EditError::UnknownVar`]; dragging that variable's
/// row is a lookup with no edit behind it, and the viewer refuses
/// `Refusal::NoSuchVariable` (`crates/viewer/src/session/refuse.rs`, the
/// second reader of this const and the only one outside this crate).
/// The two are converged on the RECOURSE and not on the sentence,
/// because a drag has no refused edit to report and a sentence that
/// borrowed the door's frame would report a refusal of something
/// nobody attempted. What is converged is what the user must DO, so
/// it is written once here and rendered twice. It is not "declare it":
/// a declare mints a new variable, which nothing addressed by the old
/// id reads.
pub const UNKNOWN_VAR_RECOURSE: &str = "pick a variable the document holds";

/// **The most expression nodes a variable's expansion may hold**: a
/// coincidence token writes a defined variable's definition expanded
/// through every definition it reads, so a diamond of definitions would
/// grow it exponentially without a bound. The doors that write a
/// definition refuse past it ([`EditError::DefinitionTooLarge`]).
pub const DEFINITION_NODE_BOUND: usize = 4096;

/// **The sentence of a definition cycle**, rendered once for the edit
/// door ([`EditError::DefinitionCycle`]) and the load walk
/// ([`crate::persist::SnapshotError::DefinitionCycle`]): one fact at
/// two doors.
pub(crate) struct DefinitionCycleSentence<'a> {
    pub(crate) var: &'a SpokenVar,
    pub(crate) through: &'a [SpokenVar],
}

impl crate::Say for DefinitionCycleSentence<'_> {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        let var = self.var;
        say!(
            f,
            sentence!("the definition of ", by.var(var), " reads "),
            by.var(var),
            " back, through "
        )?;
        for (i, held) in self.through.iter().enumerate() {
            if i > 0 {
                f.write_str(", then ")?;
            }
            say!(f, by.var(held))?;
        }
        say!(f, ", then ", by.var(var))
    }
}

/// **The sentence of an expansion past [`DEFINITION_NODE_BOUND`]**,
/// rendered once for both doors, as [`DefinitionCycleSentence`].
pub(crate) struct DefinitionTooLargeSentence<'a> {
    pub(crate) var: &'a SpokenVar,
    pub(crate) nodes: usize,
}

impl crate::Say for DefinitionTooLargeSentence<'_> {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            by.var(self.var),
            format_args!(
                " expands, through the definitions it reads, to {} expression nodes, past the \
             bound of {DEFINITION_NODE_BOUND}",
                self.nodes
            )
        )
    }
}

/// **The sentence of a definition reading a variable at another
/// kind**, rendered once for both doors, as [`DefinitionCycleSentence`].
pub(crate) struct DefinitionVarKindSentence<'a> {
    pub(crate) var: &'a SpokenVar,
    pub(crate) read: &'a SpokenVar,
    pub(crate) declared: VarKind,
    pub(crate) referenced: VarKind,
}

impl crate::Say for DefinitionVarKindSentence<'_> {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            by.var(self.read),
            sentence!(
                format_args!(
                    " is declared {} but the definition of ",
                    self.declared.described()
                ),
                by.var(self.var),
                format_args!(" reads it as {}", self.referenced)
            )
        )
    }
}

/// **Why a loft's shape refuses** ([`EditError::LoftShape`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoftFault {
    /// Fewer than two sections.
    TooFewSections {
        /// The sections written.
        have: usize,
    },
    /// A section after the first with no station: it stands in the
    /// first section's plane.
    EmptyStation {
        /// The section, in skin order (the first is `0`).
        section: usize,
    },
    /// A strut of the match has other than one end for each section.
    StrutEnds {
        /// The strut's place in the match's list.
        strut: usize,
        /// The ends written.
        ends: usize,
        /// The sections.
        sections: usize,
    },
    /// A strut ends on a piece of another profile than the one its
    /// section reads, or of a step the document never minted.
    StrutPiece {
        /// The strut's place in the match's list.
        strut: usize,
        /// The section, in skin order.
        section: usize,
    },
    /// A strut ends on a piece that its section's profile does not draw.
    /// Only the edit that writes the end is refused: an edit of the
    /// profile can leave a loft so, which it reports
    /// ([`Maintenance::StrandedStrut`]), so a file may hold one.
    StrutUndrawn {
        /// The strut's place in the match's list.
        strut: usize,
        /// The section, in skin order.
        section: usize,
        /// The piece.
        piece: crate::DrawnPiece,
    },
}

impl LoftFault {
    /// The problem, said of `node`: the one sentence both doors that
    /// refuse a loft's shape forward ([`EditError::LoftShape`],
    /// [`crate::SnapshotError::LoftShape`]).
    pub(crate) fn problem(&self, f: &mut Sentence, node: SaidNode) -> core::fmt::Result {
        match self {
            Self::TooFewSections { have } => say!(
                f,
                node,
                format_args!(
                    " is a loft through {have} section, and a loft passes through two or more"
                )
            ),
            Self::EmptyStation { section } => say!(
                f,
                format_args!("section {} of ", geom_core::ordinal(*section)),
                node,
                " has no station, so it stands in the first \
                 section's plane"
            ),
            Self::StrutEnds {
                strut,
                ends,
                sections,
            } => say!(
                f,
                format_args!("strut {} of ", geom_core::ordinal(*strut)),
                node,
                format_args!(
                    " has {ends} {} for {sections} sections",
                    if *ends == 1 { "end" } else { "ends" }
                )
            ),
            Self::StrutUndrawn {
                strut,
                section,
                piece,
            } => say!(
                f,
                format_args!(
                    "on section {}, strut {} of ",
                    geom_core::ordinal(*section),
                    geom_core::ordinal(*strut)
                ),
                node,
                format_args!(
                    " ends at {}, which that section's profile does not draw",
                    crate::names::words::role_np(piece.role)
                )
            ),
            Self::StrutPiece { strut, section } => say!(
                f,
                format_args!(
                    "on section {}, strut {} of ",
                    geom_core::ordinal(*section),
                    geom_core::ordinal(*strut)
                ),
                node,
                " ends at a piece that is not of that section's profile"
            ),
        }
    }

    /// The edit that writes the loft whole.
    fn recourse(&self) -> &'static str {
        match self {
            Self::TooFewSections { .. } => "write a second section with its station",
            Self::EmptyStation { .. } => {
                "write the moves that carry the first section's plane to its own"
            }
            Self::StrutEnds { .. } => "end the strut once on each section, in section order",
            Self::StrutPiece { .. } => {
                "write the sections and the match together, each strut's end on a piece of the \
                 profile its section reads"
            }
            Self::StrutUndrawn { .. } => "end the strut on a piece that the profile draws",
        }
    }
}
/// Typed, specific edit refusal (spec D6: no stringly errors).
///
/// **The variable-read naming convention is stated here and nowhere
/// else.** `Doc::var_read_faults` answers what is wrong with an
/// expression's variable leaves, and the edit door refuses THREE facts
/// about a leaf it writes — a name no variable holds, a kind the
/// variable does not have, a variable the document does not hold — at
/// TWO addresses: a slot expression and a payload expression (an
/// assertion's value, which no slot addresses). Those six meanings are named as the
/// product `{Slot,Payload}` x `{UnknownVarName,VarKind,UnresolvedVar}`:
/// the ADDRESS leads, the FACT trails. The load door's kind facts
/// ([`crate::SnapshotError::SlotVarKind`],
/// [`crate::SnapshotError::PayloadVarKind`]) carry the SAME names,
/// because the address is what the walk iterates and the fact is what
/// the rule answers. The guard is
/// `display_contract::the_two_doors_spell_the_var_read_refusals_the_same_way_and_each_reports_its_address`,
/// which measures both halves: the names per door, and that each arm's
/// address word is the address its sentence reports.
///
/// **Its SCOPE is a variable READ, and there are two families.** Those
/// arms name facts about a read AT an address, which is why the address
/// can lead. This enum's other variable refusals are about the
/// variable's DEFINITION or NAME — [`EditError::VarUnitMismatch`],
/// [`EditError::VarValueKindMismatch`],
/// [`EditError::VarCountHasNoUnit`],
/// [`EditError::VarCountHasNoDistribution`],
/// [`EditError::ContinuousVarCannotBeCount`],
/// [`EditError::VarKindFixed`], [`EditError::UnknownVar`],
/// [`EditError::VarNameTaken`], [`EditError::VarNameUnchanged`],
/// [`EditError::AnonymousVarUnread`], [`EditError::SharedVarNeedsName`],
/// [`EditError::ThreadsUnnamed`]
/// and [`EditError::DeleteAnonymousVar`] — and those have no address: the
/// variable IS the subject, so each is named by its FACT alone.
/// ([`EditError::UnknownVar`]'s `door` says which edit was refused —
/// which edit, not where a read sits.)
///
/// [`crate::expr::EvalError::VarKindMismatch`] and
/// [`crate::expr::EvalError::UnresolvedVar`] are the facts raised at
/// EVALUATION instead of at a door, and keep their own names because
/// the split lands elsewhere there: the arm carries the fact and the
/// WRAPPER carries the address — [`crate::eval::NodeErrorKind::Expr`]
/// names a node and a slot, [`crate::eval::NodeErrorKind::PayloadExpr`]
/// names a node and a payload, and both forward the refusal unaltered.
///
/// **Which family a new arm joins is decided by what it refuses**, a
/// reference or a declaration — never by the words already in its
/// name. A sweep by SHAPE misses half of the declaration family:
/// [`EditError::VarCountHasNoUnit`] and its siblings carry no
/// `Mismatch` in them, so sweep by SUBJECT (`FreeVar`, `Var`) too.
///
/// Every other mention of the convention in this tree cites this
/// paragraph instead of re-wording it.
#[derive(Debug, Clone, PartialEq)]
pub enum EditError {
    /// A binder's yields refused as written ([`DocEdit::SetYields`]).
    Yields {
        /// The binder, by its first index.
        binder: SpokenVar,
        /// Why.
        fault: YieldsFault,
    },
    /// The edit targets a node id that is not live.
    UnknownNode {
        /// The missing id.
        id: SpokenNode,
    },
    /// An edit that CREATES or MODIFIES a profile or path program wrote
    /// one no edit can be on the way to
    /// ([`crate::program::ProfilePayload::door_fault`],
    /// [`crate::program::ProfilePayload::path_fault`]), or, for a `SetProgram`
    /// whose names spell a kept step's piece, a program whose pieces
    /// cannot be named ([`crate::program::ProfilePayload::partition`]).
    /// Neither its values nor the order of its steps is judged
    /// (`[recipe.doors]`): a program either refuses is admitted, and
    /// refused typed at evaluation.
    ProfileProgramRefused {
        /// The profile node (for `InsertNode`, the id being minted).
        node: SpokenNode,
        /// The typed refusal, behind a pointer: it is this enum's
        /// widest payload, and every edit door returns the enum BY
        /// VALUE, so held inline it sets the width of every `Result`
        /// in the edit vocabulary and of the persist and replay
        /// refusals that wrap one.
        refusal: Box<crate::program::ProgramRefusal>,
    },
    /// An operand an edit writes names a node that is not live (spec
    /// D3: `apply` rejects unresolvable refs).
    UnresolvedInput {
        /// The dangling upstream reference.
        input: SpokenNode,
    },
    /// A read an edit writes into a slot names a variable the document
    /// does not hold — a deleted one, an id it never minted, a name nothing
    /// holds — or a port the node's signature lacks (DM6: the read is
    /// live).
    OperandUnresolved {
        /// The reading node.
        node: SpokenNode,
        /// The slot.
        slot: SlotId,
        /// What it reads, as written, boxed: an operand is the widest
        /// payload a refusal carries.
        read: Box<crate::Operand>,
    },
    /// A placement inserted over a source whose own body is gone: the
    /// source is live, and what it reads down its definitions
    /// ([`Doc::unresolved_read`]) is not, so the copy would have no kind.
    /// A delete leaves such a source to its readers (VR7). A node whose
    /// outputs' kinds are its own (a union) is accepted over one, and
    /// evaluation refuses it.
    SourceBodyGone {
        /// The reading node.
        node: SpokenNode,
        /// The slot.
        slot: SlotId,
        /// The source it reads.
        source: Box<SpokenVar>,
    },
    /// A read names a node by itself, and the node defines several
    /// outputs (a revolve's body and axis, a split's two halves): the
    /// node-alone sugar is its one output only (spec Q5), so the read
    /// names its port ([`crate::Operand::Output`]).
    AmbiguousOutput {
        /// The node named.
        input: SpokenNode,
        /// The slot.
        slot: SlotId,
        /// The node's ports, by name, in port order.
        ports: Vec<&'static str>,
    },
    /// A read names a node that defines nothing to read: an
    /// assertion or the world.
    DefinesNothing {
        /// The node named.
        input: SpokenNode,
        /// The slot.
        slot: SlotId,
    },
    /// The recipe graph would contain a cycle (defensive: insertion
    /// referencing only pre-existing nodes cannot cycle, but the
    /// invariant is CHECKED, not assumed — spec D3).
    WouldCycle {
        /// A node on the detected cycle.
        at: SpokenNode,
    },
    /// **The edit would leave a node reading itself through a space it
    /// reads by name** (`Doc::reader_cycle`): a datum, or a copy, placed
    /// into the space of a node built from what reads it — a profile
    /// drawn on a datum whose target is its own extrude's space. The
    /// schedule would not see it; a delete and the graph would.
    ReadsItsReader {
        /// The node placed into the space: one on the loop whose space
        /// read closes it, the edit's own where it is one
        /// (`Doc::read_loop`).
        at: SpokenNode,
    },
    /// A selection this edit authors at `slot` is not one the
    /// document can store ([`crate::var::SelectionFault`]): names of an
    /// entity kind the seat reads no selection of, a singleton not
    /// naming one entity, or a set out of its stored order (edges sorted and
    /// deduplicated, faces each once). The construction doors
    /// ([`Node::fillet`], [`Node::chamfer`], [`Node::shell`],
    /// [`Node::draft`]) write the stored order; a selection that arrives without it is refused
    /// rather than repaired, because a repair would move the content key
    /// behind the caller's back.
    SelectionShape {
        /// The node whose seat the selection is authored at.
        node: SpokenNode,
        /// The seat.
        slot: SlotId,
        /// Why.
        fault: crate::var::SelectionFault,
    },
    /// A pick this edit authors at `slot` names no piece of its copy
    /// (D10 `[placement.placement]`): its read is no placement's or
    /// instance's copy, its path is empty, or step `at` of the path
    /// names no one operand of the `⊔` the walk reaches through the
    /// placements and picks before it: none, or one the `⊔` reads twice.
    /// A path through any other operator refuses here.
    PickPath {
        /// The node whose seat the pick is authored at.
        node: SpokenNode,
        /// The seat.
        slot: SlotId,
        /// The step that names no piece, `None` where the read is no
        /// copy or the path is empty.
        at: Option<usize>,
    },
    /// A name this edit authors into a selection at `slot` denotes
    /// another entity kind than the seat reads (a face among a blend's
    /// edges, an edge as a shell's open face): what a name denotes is
    /// its own kind ([`crate::var::SelectionFault::Kind`]), so this is
    /// refused here rather than discovered when the selection resolves.
    /// Its own arm, not a [`Self::SelectionShape`], because the
    /// sentence speaks the offending name, which a stored selection's
    /// form fault does not carry.
    SelectionNameKind {
        /// The node whose seat the selection is authored at.
        node: SpokenNode,
        /// The seat.
        slot: SlotId,
        /// The name's position in the selection.
        at: usize,
        /// The name, spoken.
        name: SpokenName,
        /// The entity kind the name denotes.
        found: EntityKind,
        /// The entity kind the seat reads.
        expected: EntityKind,
    },
    /// A pose this edit defines at `slot` ([`crate::Operand::Pose`]) is
    /// not one the document can store ([`crate::pose::PoseFault`]): a
    /// read through a role its pose does not offer, or whose kind the
    /// read does not admit, or a flip of a flip read through a role. (A
    /// flip of a plainly read flip is the pose it flips, which the door
    /// normalises rather than refuses.) A
    /// read of a kind the definition does not admit is the read's own
    /// [`EditError::SlotVarKind`].
    PoseShape {
        /// The node whose seat the pose is defined at.
        node: SpokenNode,
        /// The seat.
        slot: SlotId,
        /// Why.
        fault: crate::pose::PoseFault,
    },
    /// The line a node this edit writes would turn about is not one of
    /// its own section ([`crate::LineFault`]): the edit writes the
    /// revolve or the screw, or the program of the section it turns.
    AxisLine {
        /// The revolve or the screw.
        node: SpokenNode,
        /// How it turns about the line.
        reader: crate::LineReader,
        /// Why.
        fault: crate::LineFault,
    },
    /// The node this edit writes carries an indexed read, or leaves out
    /// a member, that its family cannot take
    /// ([`crate::node::InputFault`]).
    IndexedRead {
        /// The node whose read it is.
        node: SpokenNode,
        /// What is wrong with the read.
        fault: crate::node::InputFault,
    },
    /// `SetMembers` aimed at a node that has no list input — a
    /// subtract's operands are named slots,
    /// and replacing "the list" of a node that has none is not a
    /// smaller version of this edit, it is a different sentence.
    SetMembersOnNonList {
        /// The node that carries no list.
        node: SpokenNode,
    },
    /// `SetMembers` handed a loft a family read: a loft's sections are
    /// spelled, one read each.
    LoftSectionsSpelled {
        /// The loft.
        node: SpokenNode,
    },
    /// `SetMembers` handed a loft a different number of sections: each
    /// section after the first holds its station, which a re-pointed
    /// read keeps and a new one has none of.
    LoftSectionCount {
        /// The loft.
        node: SpokenNode,
        /// The sections it has.
        sections: usize,
        /// The sections handed.
        given: usize,
    },
    /// `SetLoftSections` aimed at a node that is not a loft.
    SetLoftSectionsOnNonLoft {
        /// The node.
        node: SpokenNode,
    },
    /// A loft written in a shape no evaluation can loft.
    LoftShape {
        /// The loft.
        node: SpokenNode,
        /// What is wrong with it.
        fault: LoftFault,
    },
    /// `SetProgram` aimed at a node that holds no profile or path program: a
    /// node of another kind, or a `Node::Profile` over a payload that
    /// carries no program ([`crate::program::ProfilePayload::loops`] answers
    /// `None` — the `Doc<P>` test payloads). Replacing "the program"
    /// of a node that has none is a different sentence, not a smaller
    /// version of this edit.
    SetProgramOnNonProfile {
        /// The node that holds no program.
        node: SpokenNode,
    },
    /// `SetDrawnOn` aimed at a node that is no profile: a node of another
    /// kind, a path (drawn on no frame), or a `Node::Profile` over a
    /// payload that carries no frame (the `Doc<P>` test payloads).
    SetDrawnOnNonProfile {
        /// The node that is no profile.
        node: SpokenNode,
    },
    /// `SetShellOpen` aimed at a node that is no shell.
    SetShellOpenOnNonShell {
        /// The node that is no shell.
        node: SpokenNode,
    },
    /// A program's step ids were refused (`names/README.md`, "N1, the
    /// profile pieces"): an `InsertNode` program carrying ids of its
    /// own, or a `SetProgram` whose ids do not have the new program's
    /// shape, keep a step the node does not hold, or keep one twice.
    /// Checked before the program is replayed.
    StepIdsRefused {
        /// The profile node.
        node: SpokenNode,
        /// What is wrong with the ids.
        fault: crate::program::StepIdFault,
    },
    /// A loft's section ids were refused (`names/README.md`, N1): an
    /// `InsertNode` loft carrying ids of its own, or a
    /// `SetLoftSections` keeping a section the loft does not hold, or
    /// keeping one twice.
    SectionIdsRefused {
        /// The loft.
        node: SpokenNode,
        /// What is wrong with the ids.
        fault: crate::node::SectionIdFault,
    },
    /// The ids of the struts of a loft's match were refused, as
    /// [`EditError::SectionIdsRefused`] refuses its sections'.
    StrutIdsRefused {
        /// The loft.
        node: SpokenNode,
        /// What is wrong with the ids.
        fault: crate::node::StrutIdFault,
    },
    /// The node does not carry the named slot.
    UnknownSlot {
        /// The node.
        id: SpokenNode,
        /// The slot it lacks.
        slot: SlotId,
    },
    /// The expression's dimension does not match the slot's required
    /// dimension (checks re-run on every touched expression, spec D6),
    /// or the slot is an operand, which holds a read and no expression.
    SlotDimensionMismatch {
        /// The slot.
        slot: SlotId,
        /// What its node's steps are read as, which it is said by.
        read: profile::ReadAs,
        /// What the slot takes: its dimension's kind, or an operand's
        /// kind, which no expression has.
        expected: crate::SlotKind,
        /// The offered expression's dimension.
        found: Dimension,
    },
    /// `SetParam` aimed at a STRUCTURAL slot — structural edits go
    /// through the distinct `SetStructuralParam` arm (spec D3).
    StructuralSlotNeedsStructuralEdit {
        /// The structural slot.
        slot: SlotId,
        /// What its node's steps are read as, which it is said by.
        read: profile::ReadAs,
    },
    /// `SetStructuralParam` aimed at a continuous slot.
    NotStructuralSlot {
        /// The continuous slot.
        slot: SlotId,
        /// What its node's steps are read as, which it is said by.
        read: profile::ReadAs,
    },
    /// A SLOT expression the edit writes reads a name the document
    /// does not hold. First of the six variable-read arms at this door,
    /// which sit together and are named under the convention this
    /// enum's own doc states.
    SlotUnknownVarName {
        /// The name.
        name: VarName,
        /// The reading node.
        node: SpokenNode,
        /// The reading slot.
        slot: SlotId,
    },
    /// A slot the edit writes reads a variable of a kind it does not
    /// admit: an expression reads one at another dimension than its kind
    /// (by a name, or by a reader whose cached kind disagrees with the
    /// table), or an operand reads one its field does not take (DM6:
    /// the read is of the slot's kind) — a placer's operand re-pointed
    /// at the other shape among them, whose output's kind was fixed at
    /// minting.
    SlotVarKind {
        /// The variable, boxed so the refusal stays a small `Err`.
        var: Box<SpokenVar>,
        /// The reading node.
        node: SpokenNode,
        /// The reading slot.
        slot: SlotId,
        /// The kind of the variable read.
        found: VarKind,
        /// What the read there takes: at an operand, the slot's kind;
        /// at an expression, the kind of the dimension its leaf reads
        /// the variable at — the slot's own at the formula's root, and
        /// the leaf's inside a function (`sin(w)` at a length slot
        /// reads `w` as an angle).
        expected: crate::SlotKind,
    },
    /// A SLOT expression the edit writes reads a variable the document
    /// does not hold: a deleted one, or an id it never minted.
    SlotUnresolvedVar {
        /// The variable read.
        var: SpokenVar,
        /// The reading node.
        node: SpokenNode,
        /// The reading slot.
        slot: SlotId,
    },
    /// A PAYLOAD expression — an assertion's value, which no slot
    /// addresses — reads a
    /// name the document does not hold. The address is the NODE rather
    /// than a slot, so the arm says so instead of borrowing a slot name
    /// from a node that has one.
    PayloadUnknownVarName {
        /// The name.
        name: VarName,
        /// The reading node.
        node: SpokenNode,
    },
    /// A PAYLOAD expression reads a variable at another dimension than
    /// its kind.
    PayloadVarKind {
        /// The variable.
        var: SpokenVar,
        /// The reading node.
        node: SpokenNode,
        /// The dimension the variable's kind reads at.
        declared: VarKind,
        /// The kind the expression reads it as.
        referenced: VarKind,
    },
    /// A PAYLOAD expression reads a variable the document does not
    /// hold.
    PayloadUnresolvedVar {
        /// The variable read.
        var: SpokenVar,
        /// The reading node.
        node: SpokenNode,
    },
    /// A [`Node::Assertion`]'s bound is dimensioned differently from
    /// the value it bounds — refused at the edit door, so a document
    /// never carries a comparison of metres with radians.
    AssertionDimension {
        /// The assertion.
        node: SpokenNode,
        /// The value's dimension.
        measured: Dimension,
        /// The bound's.
        bound: Dimension,
    },
    /// **A construction's slot reads an observed variable** (D10): a
    /// measure's output, or a definition reading one, directly or
    /// through another definition. Only an assertion reads one; a
    /// construction reads what was written.
    ConstructionReadsObserved {
        /// The reading node.
        node: SpokenNode,
        /// The slot that reads it.
        slot: SlotId,
        /// The variable the slot reads.
        var: Box<SpokenVar>,
    },
    /// A `Continuous` free variable defined with `Dimension::Count` —
    /// a count is [`FreeVar::Count`] (an exact integer).
    ContinuousVarCannotBeCount {
        /// The variable.
        var: SpokenVar,
    },
    /// An edit of a standing variable — [`DocEdit::DefineVar`],
    /// [`DocEdit::SetVarValue`], [`DocEdit::SetVarUnit`] or
    /// [`DocEdit::SetVarDistribution`] — addressed a variable this
    /// document does not hold. Declaring one is
    /// [`DocEdit::DeclareVar`]'s job.
    ///
    /// ONE arm for all of them because the FAULT is one — the missing
    /// variable — and so is the recourse. What differs is which edit
    /// the user submitted, and that rides along in `door` so the
    /// sentence can say it.
    UnknownVar {
        /// The address the edit carried.
        var: VarRef,
        /// Which edit was refused.
        door: CarryForwardDoor,
    },
    /// A [`DocEdit::DeclareVar`] or a [`DocEdit::RenameVar`] offered a
    /// name the document already holds (VR2: a name is unique).
    VarNameTaken {
        /// The name.
        name: VarName,
        /// The variable holding it.
        holder: SpokenVar,
    },
    /// A [`DocEdit::RenameVar`] offered the name the variable already
    /// has, or cleared a name it does not have ([`Self::LabelUnchanged`]'s
    /// twin).
    VarNameUnchanged {
        /// The variable.
        var: SpokenVar,
    },
    /// A [`DocEdit::RenameVar`] cleared the name of a variable nothing
    /// reads: an anonymous variable is read by something (VR7), and
    /// this one would be neither named nor read.
    AnonymousVarUnread {
        /// The variable.
        var: SpokenVar,
    },
    /// A table of threads or a thread's size would stand with no name.
    /// A formula writes one by its name alone, so each keeps one.
    ThreadsUnnamed {
        /// The variable.
        var: SpokenVar,
    },
    /// An edit would leave a variable with no name and more than one
    /// reader: it gave an unnamed variable a second reader, or cleared
    /// the name of one two readers share (VR2, VR7). An unnamed variable
    /// has exactly one reader, a slot or a definition; sharing one is
    /// naming it.
    SharedVarNeedsName {
        /// The variable to name.
        var: SpokenVar,
    },
    /// A [`DocEdit::DeleteVar`] named an anonymous variable, whose
    /// lifecycle is its reader's: it goes with it (VR7).
    DeleteAnonymousVar {
        /// The variable.
        var: SpokenVar,
    },
    /// A formula the edit writes reads an entry of the edit's fresh
    /// table that the table does not hold.
    FreshUnheld {
        /// The index read.
        index: u16,
        /// The kind the formula reads it as.
        referenced: VarKind,
    },
    /// A formula the edit writes reads an entry of the edit's fresh
    /// table at another dimension than the entry's kind.
    FreshKind {
        /// The index read.
        index: u16,
        /// The entry's kind.
        held: VarKind,
        /// The kind the formula reads it as.
        referenced: VarKind,
    },
    /// An entry of the edit's fresh table of a kind that no formula reads
    /// (a source, a text, a font), which is declared under a name or
    /// written at its slot.
    FreshUnreadable {
        /// The entry, by the id its declaration would have minted.
        var: SpokenVar,
        /// Its kind.
        kind: VarKind,
    },
    /// The identities stated for a text's characters were refused.
    TextIdsRefused {
        /// The text's variable.
        var: SpokenVar,
        /// What is wrong with them.
        fault: crate::TextIdFault,
    },
    /// An entry of the edit's fresh table that nothing the edit writes
    /// reads: the variable it would mint has no reader (VR7).
    FreshUnread {
        /// The entry's index.
        index: usize,
    },
    /// A [`DocEdit::DefineVar`] offered a definition of another kind
    /// than the variable's. A kind is fixed at minting (VR3): a new
    /// kind is a new variable.
    VarKindFixed {
        /// The variable.
        var: SpokenVar,
        /// Its kind.
        kind: VarKind,
        /// The kind the definition holds.
        offered: VarKind,
    },
    /// **A reader of the indices of two binders** (D10 `[repetition]`):
    /// no binder holds it, so it would repeat over both unwritten.
    TwoBinders {
        /// The reader.
        node: SpokenNode,
        /// One index.
        a: Box<SpokenVar>,
        /// The other.
        b: Box<SpokenVar>,
    },
    /// **An index refused as declared** (D10 `[repetition]`): its count
    /// is no `Count`, or what it is declared within is no index.
    Index {
        /// The index.
        var: SpokenVar,
        /// What is wrong with it.
        fault: IndexFault,
    },
    /// **A source refused as declared** (VARIABLES VR4): what it reads
    /// is no body the document holds, or is spelled where only a seat
    /// spells it.
    SourceRead {
        /// The source.
        var: SpokenVar,
        /// What is wrong with it.
        fault: SourceFault,
    },
    /// **A placement reads its body directly** (D10
    /// `[placement.placement]`, VARIABLES VR4): a placement's source slot
    /// reads a source, a `Body` variable defined as a read of the body,
    /// never the body itself.
    PlacementReadsNoSource {
        /// The placement.
        node: SpokenNode,
        /// What its source slot reads.
        read: SpokenVar,
    },
    /// A carry-forward door ([`DocEdit::SetVarValue`],
    /// [`DocEdit::SetVarUnit`], [`DocEdit::SetVarDistribution`]) named
    /// a defined variable. A defined variable holds no value, notation
    /// or distribution of its own: they are its inputs' (VR3).
    NotAFreeVar {
        /// The variable.
        var: SpokenVar,
        /// Its kind: a table of threads, or a size, is no number, and no
        /// definition of it is free.
        kind: VarKind,
        /// Which edit was refused.
        door: CarryForwardDoor,
    },
    /// A door that writes a free variable named a sketched number, whose
    /// value is the drawing's.
    VarIsSketched {
        /// The number.
        var: SpokenVar,
        /// The profile it is sketched in.
        profile: SpokenNode,
        /// Which edit was refused.
        door: CarryForwardDoor,
    },
    /// [`DocEdit::Sketch`] named a count: a `Length`, an `Angle` or a
    /// `Scalar` is drawn, and how many there are is not.
    CountSketched {
        /// The count.
        var: SpokenVar,
    },
    /// [`DocEdit::SetHeld`] named a variable that is not sketched.
    NotSketched {
        /// The variable.
        var: SpokenVar,
    },
    /// An edit of a profile's drawing ([`DocEdit::Sketch`],
    /// [`DocEdit::Redraw`]) would write one that no document may hold.
    Drawing {
        /// What is wrong.
        fault: Box<crate::DrawingFault>,
    },
    /// A door that writes or deletes a variable's definition named an
    /// operation's output ([`VarDef::Output`]). Its operation defines
    /// it, and it lives exactly as long as that node; only a rename
    /// reaches it.
    VarIsAnOutput {
        /// The variable.
        var: SpokenVar,
        /// The operation defining it.
        node: SpokenNode,
        /// Which edit was refused.
        door: CarryForwardDoor,
    },
    /// A definition ([`DocEdit::DeclareVar`], [`DocEdit::DefineVar`])
    /// reads, directly or through other definitions, the variable it
    /// defines (VR3).
    DefinitionCycle {
        /// The variable defined.
        var: SpokenVar,
        /// The cycle, from `var` on: each variable's definition reads
        /// the next, and the last one's reads `var`.
        through: Vec<SpokenVar>,
    },
    /// A definition whose expansion through the definitions it reads
    /// would exceed [`DEFINITION_NODE_BOUND`] expression nodes: a
    /// coincidence token writes that expansion, so a diamond of
    /// definitions would grow it exponentially.
    DefinitionTooLarge {
        /// The variable whose expansion is too large.
        var: SpokenVar,
        /// Its expansion's node count, saturating at one past the
        /// bound.
        nodes: usize,
    },
    /// A definition reads a name the document does not hold at the
    /// kind it is read at.
    DefinitionUnknownVarName {
        /// The variable defined.
        var: SpokenVar,
        /// The name read.
        name: VarName,
    },
    /// A definition reads a variable this document does not hold.
    DefinitionUnresolvedVar {
        /// The variable defined.
        var: SpokenVar,
        /// The variable read.
        read: SpokenVar,
    },
    /// A definition reads a variable at a kind other than its own.
    DefinitionVarKind {
        /// The variable defined.
        var: SpokenVar,
        /// The variable read.
        read: SpokenVar,
        /// The read variable's dimension.
        declared: VarKind,
        /// The kind the definition reads it as.
        referenced: VarKind,
    },
    /// A notation edit ([`DocEdit::SetVarUnit`]) named a `Count`
    /// variable. A count is an exact integer, not a quantity: it names
    /// no notation and carries no field to write one into.
    ///
    /// Distinct from [`Self::VarValueKindMismatch`], which is a
    /// value offered at the wrong kind. There is no notation for a
    /// count under ANY definition.
    VarCountHasNoUnit {
        /// The count variable.
        var: SpokenVar,
    },
    /// An annotation edit ([`DocEdit::SetVarDistribution`]) named a
    /// `Count` variable, which takes no distribution and carries no
    /// field to write one into — the argument is
    /// [`FreeVar::with_distribution`]'s rustdoc (E11.3).
    ///
    /// Raised for a CLEARING edit too: a caller aiming an annotation
    /// edit at a count has the wrong variable, and answering `Ok`
    /// because the field happened to be absent would hide that.
    VarCountHasNoDistribution {
        /// The count variable.
        var: SpokenVar,
    },
    /// A unit that does not MEASURE the variable's kind — millimetres
    /// for an angle, degrees for a length — offered by a notation edit
    /// ([`DocEdit::SetVarUnit`]) or carried by a definition
    /// ([`DocEdit::DeclareVar`], [`DocEdit::DefineVar`], whose payload
    /// is `pub` and can pair any unit with any dimension).
    ///
    /// The same pairing the shared save/load validator refuses a
    /// document for (`PersistError::DisplayUnit`) and the authoring
    /// doors ([`FreeVar::written_length`], [`FreeVar::written_angle`])
    /// make unreachable by construction. Its sentence is
    /// `PersistError::DisplayUnit`'s shape with one word of difference:
    /// "the display unit offered", because here it is an argument that
    /// never reached a document.
    VarUnitMismatch {
        /// The variable.
        var: SpokenVar,
        /// The dimension the offered unit measures.
        unit: Dimension,
        /// The dimension the variable holds.
        declared: Dimension,
    },
    /// A value edit offered a value of the wrong kind — a count for a
    /// continuous variable or a continuous value for a count. A kind is
    /// fixed at minting (VR3).
    VarValueKindMismatch {
        /// The variable.
        var: SpokenVar,
        /// The dimension the variable holds (`Count` for a count).
        declared: Dimension,
        /// The value the edit offered.
        offered: FreeValue,
    },
    /// A `SetExpression` path runs off the expression tree (spec D5).
    PathOffTree {
        /// The node whose slot the path addresses.
        node: SpokenNode,
        /// The slot.
        slot: SlotId,
        /// The AST-child indices that run off the tree
        /// ([`ExprPath::path`]); with `node` and `slot`, the whole
        /// address.
        path: Vec<u8>,
    },
    /// Replacing the subtree broke an ancestor's dimension check.
    Dimension(DimensionError),
    /// A name-referencing payload — a mate's heads or a selection —
    /// names a node that does not exist at edit time (spec D3
    /// carve-out, ruled): a never-existed id is a TYPO, refused at the
    /// best-diagnostics door. (A later `DeleteNode` stranding a name is
    /// ALLOWED — N5 dangling semantics.)
    DeclareNamesMissingNode {
        /// The name whose node is not live.
        name: SpokenName,
    },
    /// A name written into the document spells a profile step the
    /// document never minted — one its mint log does not hold. The
    /// node half's rule ([`EditError::DeclareNamesMissingNode`]) for
    /// the half of a name that is a step id: a never-minted id is a
    /// typo, or a name carried from another branch of the document. (A
    /// step a `SetProgram` dropped was minted, so a name on it is
    /// ALLOWED — it strands, DM7.)
    NameStepNeverMinted {
        /// The name.
        name: SpokenName,
        /// The step it spells.
        step: StepId,
    },
    /// A reference's READ SITE — the operand a mate is authored
    /// against ([`Node::payload_read_sites`]) — names a node that does
    /// not exist at edit time. The name half's rule, applied to the
    /// half that is a node id rather than a name: a never-existed id
    /// is a TYPO. (A later `DeleteNode` stranding an operand is
    /// ALLOWED — N5 dangling semantics — and the solve refuses typed.)
    ReadSiteMissingNode {
        /// The operand that is not live.
        at: SpokenNode,
    },
    /// A non-finite (NaN/inf) float on a continuous doc param — its
    /// value or one of its distribution's offsets — refused at the
    /// edit door (ruled door 1 of the non-finite policy; F3's
    /// persist-time refusal then has nothing to catch).
    NonFiniteVar {
        /// The variable.
        var: SpokenVar,
        /// WHICH of its floats it is. The predicate identifies the
        /// field to answer at all, and this door carries it for the
        /// reason the load door's site does: a sentence naming `sigma`
        /// beats one naming only the parameter.
        field: crate::doc::DocParamField,
    },
    /// A doc param's distribution breaks an E2 invariant other than
    /// finiteness: `sigma > 0`, or bounds containing the nominal.
    /// The SAME check the persistence doors run, so a document that
    /// would refuse to load cannot be authored.
    InvalidDistribution {
        /// The variable.
        var: SpokenVar,
        /// The invariant that failed.
        fault: DistributionFault,
    },
    /// A `Rebind` whose target name's node is not live (the selection
    /// must denote something the recipe still has — best-diagnostics
    /// door, mirrors the Declare carve-out).
    RebindTargetMissingNode {
        /// The target name whose node is gone.
        name: SpokenName,
    },
    /// A `Rebind` whose SOURCE name's node was never minted by this
    /// document (ids are never reused, so an id the mint log does not
    /// hold is a typo or a foreign name — refused;
    /// a deleted-but-once-lived node is ALLOWED, that is the
    /// `NodeGone` repair case).
    RebindUnknownName {
        /// The foreign source name.
        name: SpokenName,
    },
    /// A `Rebind` across entity kinds (a face reference cannot come
    /// to denote an edge — the reference's kind is part of its type).
    RebindKindMismatch {
        /// The source name's kind.
        from: EntityKind,
        /// The target name's kind.
        to: EntityKind,
    },
    /// A `Rebind` from a name to itself — a recorded no-op is noise,
    /// refused loudly.
    RebindIdentity {
        /// The name.
        name: SpokenName,
    },
    /// A `Rebind` whose source name no document site references:
    /// there is nothing to repair (GUI selection state is not
    /// document state — repairing a selection is re-selecting).
    RebindNoReferences {
        /// The unreferenced source name.
        name: SpokenName,
    },
    /// A takeover ([`crate::take_over`](fn@crate::take_over)) given the same copy twice:
    /// re-pointed once, it no longer copies the body the second would
    /// read its names from, so the second's answer would be empty —
    /// refused.
    TakeOverRepeatsCopy {
        /// The copy given twice.
        node: SpokenNode,
    },
    /// A takeover was handed a variable that is no source
    /// ([`crate::Recording::take_over`] redefines the sources placements
    /// read, VARIABLES VR4).
    TakeOverNotASource {
        /// The variable.
        var: SpokenVar,
    },
    /// A takeover named `copy`, whose source `source` another copy,
    /// `other`, reads too and was not named: redefining the source would
    /// re-point that copy unasked.
    TakeOverSharedSource {
        /// The copy named.
        copy: SpokenNode,
        /// Its source (boxed, with `other`, to keep `EditError` small).
        source: Box<SpokenVar>,
        /// A copy reading the same source, not named.
        other: Box<SpokenNode>,
    },
    /// Redefining the source `source` would write a document the load
    /// refuses (`reader`, the load's own whole-document check): a reader
    /// of it — a further source, a selection in it, a pick of its copy —
    /// left holding what no document holds.
    SourceReaderRefused {
        /// The source redefined.
        source: SpokenVar,
        /// The load's own refusal of the document as redefined.
        reader: Box<crate::PersistError>,
    },
    /// Name-level edit-time validation (M4 PR 4, the PR 3 R6 banked
    /// obligation, via [`crate::resolve::apply_with_names`]): the
    /// name's minting node HAS an Ok value in the supplied
    /// evaluation, yet no table carries the name — recording the
    /// reference would strand it immediately. The forward-reference
    /// carve-out stands: names whose nodes are unevaluated (or
    /// failed/poisoned) in the supplied evaluation are not checkable
    /// and pass through to evaluation-time resolution.
    NameUnresolvedInEvaluation {
        /// The name no table carries.
        name: SpokenName,
    },
    /// The supplied evaluation is of ANOTHER document (DI3, A2a).
    ///
    /// Raised by [`crate::resolve::apply_with_names`], whose docs say
    /// why that door checks; this arm is the edit vocabulary's word
    /// for the answer, as `ProductError`, `MateFault` and
    /// `ChecksError` each carry their own over the one predicate
    /// [`crate::ident::mispaired`].
    EvaluationOfAnotherDocument {
        /// The document the edit is being applied to.
        expected: crate::ident::DocumentId,
        /// The document the supplied evaluation is of.
        found: crate::ident::DocumentId,
    },
    /// A count of a body the checks offered, a new assertion
    /// ([`crate::Quieting::record`]) or a new number in one
    /// ([`crate::Recount::edit`]), after an assertion that counts the body
    /// was written or changed: one body has one count, and what was
    /// written since is not the offer's to write over or beside.
    CountOutdated {
        /// The assertion written or changed since.
        assertion: SpokenNode,
    },
    /// A `Rebind` whose appearance-key rewrite would land two
    /// attributes of the same kind on the target name (`from`'s
    /// attribute set collides with one already attached to `to`).
    /// Which value survives would be an auto-pick — refused loudly;
    /// the repair is an explicit `ClearAppearance` on either side
    /// first (fail-loud charter, the `ClearAppearance` loud-no-op
    /// precedent).
    RebindAppearanceCollision {
        /// The target name that already carries the kind.
        name: SpokenName,
        /// The colliding attribute kind.
        kind: AttrKind,
    },
    /// A `SetAppearance` on an edge or vertex name — v1 appearance is
    /// per-face/per-body (M4-PLAN item 7); edge/vertex attributes are
    /// a future additive extension, refused typed until ratified.
    AppearanceWrongKind {
        /// The refused name.
        name: SpokenName,
    },
    /// A `SetAppearance` naming a node that is not live at edit time
    /// (the Declare-parallel carve-out: a never-existed id is a typo;
    /// see [`DocEdit::SetAppearance`]).
    AppearanceNamesMissingNode {
        /// The name whose node is not live.
        name: SpokenName,
    },
    /// A `SetAppearance` or `SetAppearanceMeta` reading its name in a
    /// body that no live operation defines as an output holding a body
    /// (a deleted operation's read, or a datum's): an appearance
    /// entry is addressed by body and name (D10; NAMES N1, the scope),
    /// so the body is a read whose table can hold the name. Node
    /// existence now, name-level resolution at evaluation, as for the
    /// name's own node.
    AppearanceBodyNotARead {
        /// The attributed name.
        name: SpokenName,
        /// The variable the edit read it in.
        body: crate::spoken::SpokenVar,
    },
    /// A `ClearAppearance` for an attribute that is not set — loud
    /// no-ops per the fail-loud charter.
    AppearanceNotSet {
        /// The name.
        name: SpokenName,
        /// The kind that was not set on it.
        kind: AttrKind,
    },
    /// A `SetTolerance` whose ε is not admissible: not finite, or below
    /// `geom_core::tolerance::EPS_MIN`.
    InvalidTolerance {
        /// The refused value.
        value: f64,
        /// The run's K, which the value was asked at.
        k: f64,
    },
    /// A `SetAppearanceMeta` value violating the D7 producer
    /// convention (a map carrying an integer `"v"` version field).
    MetaUnversioned {
        /// The name.
        name: SpokenName,
        /// The metadata key.
        key: String,
        /// The typed shape refusal.
        error: MetaVersionError,
    },
    /// A `SetAppearanceMeta` value carrying a non-finite float (D2:
    /// refused at the edit door, never stored).
    MetaNonFinite {
        /// The name.
        name: SpokenName,
        /// The metadata key.
        key: String,
        /// Path of the offending float within the value tree.
        path: String,
    },
    /// A `ClearAppearanceMeta` for a key that is not set — loud
    /// no-ops per the fail-loud charter.
    MetaNotSet {
        /// The name.
        name: SpokenName,
        /// The key that was not set on it.
        key: String,
    },
    /// A `Rebind` whose appearance-record move would land two
    /// metadata values under one key on the target name (the D7 twin
    /// of [`EditError::RebindAppearanceCollision`]). Which value
    /// survives would be an auto-pick — refused loudly; the repair is
    /// an explicit `ClearAppearanceMeta` on either side first.
    RebindMetadataCollision {
        /// The target name that already carries the key.
        name: SpokenName,
        /// The colliding metadata key.
        key: String,
    },
    /// **The world is every document's** (D10): no edit deletes it, and
    /// none writes a second.
    WorldIsUndeletable {
        /// The world.
        node: SpokenNode,
    },
    /// **A product read that is no body in the world** (D10
    /// `[operations]`): `SetProduct`'s read resolves to no variable, to
    /// a variable that is no `Body`, or to a body in another space; or
    /// an edit would move the body the slot reads out of the world.
    ProductRead {
        /// The read as written, boxed: an operand is the widest payload
        /// a refusal carries.
        read: Box<crate::Operand>,
        /// Why it is no product.
        fault: ProductReadFault,
    },
    /// **A node whose reads lie in two spaces** (D10
    /// `[placement.spaces]`): an operator's operands, a measure's two
    /// sites, a placement's shapes, or a mate's `to` outside its
    /// placement's target. Decided from the recipe, before any
    /// evaluation ([`crate::Doc::space_fault`]); only a placement
    /// relates two spaces.
    SpaceMismatch {
        /// The node the edit would write.
        node: SpokenNode,
        /// One space it reads.
        a: Box<crate::spoken::SpokenSpace>,
        /// Another.
        b: Box<crate::spoken::SpokenSpace>,
    },
    /// A constraint edit aimed at a node that is no placement (D10:
    /// only a `Place` and an instance hold a bundle).
    ConstraintOnNonPlacement {
        /// The offending target.
        node: SpokenNode,
    },
    /// A constraint id the placement's bundle does not hold.
    UnknownConstraint {
        /// The placement.
        node: SpokenNode,
        /// The id.
        constraint: crate::node::ConstraintId,
    },
    /// **A placement frame's ROTATION AXIS has no definite
    /// direction** — the [`crate::AxisRefusal`]
    /// [`crate::rotate_then_translate`] raises where the axis
    /// is decided, carried into this vocabulary unaltered so an
    /// author building a frame and setting it speaks ONE error type
    /// from the constructor through the door.
    ///
    /// Its own arm rather than a non-finite frame's: that one's
    /// subject is the frame's coordinates, and a reader
    /// told their frame is not finite goes looking at the frame,
    /// which is exactly the mistaken subject this arm exists to stop
    /// reporting. The cause is the axis, in the evaluation layer's
    /// own words, with the role word naming the vector.
    PlacementAxis {
        /// The direction door's refusal, unaltered.
        error: crate::eval::NodeRefusal,
    },
    /// The mate solve refuses this mate on its OWN datum — a fact
    /// about the mate alone, which the solve records against it
    /// whenever it reads the datum: its head does not resolve to a
    /// member, it names one member twice, a frame has no definite
    /// direction, the coset table has no row for it. The same admission the
    /// solve makes (`ASSEMBLY.md` A11 rule 1), asked at the insert
    /// door, so the insert is refused; the recourse is the fault's
    /// own. A mate on a pair the fold never reads — two members over
    /// one instance — is refused on the datum alone all the same.
    /// Two verdicts on the bundle arrive here too, both decided at the
    /// door from the bundle the placement already holds: the held
    /// bundle already pins the copy (`Overconstrained`), and the
    /// bundle leaves a freedom unwritten (`Unpinned`).
    /// What is NOT this: any other verdict about a PAIR —
    /// contradicting ANOTHER mate, an escalation on a fold — which
    /// needs the whole bundle folded and stays the solve's; and a STATE a mate
    /// comes to hold after insert (a head a rebind or a shrunk pattern
    /// strands, a `Part` re-pointed, a doctored or older snapshot),
    /// which the doors do not re-decide and the solve refuses at
    /// evaluation.
    MateRefused {
        /// The mate being inserted.
        node: SpokenNode,
        /// The solve's own fault, unaltered.
        fault: Box<crate::mate::MateFault>,
        /// The nodes the fault names, as the document the mate stands
        /// in held them at the refusal ([`crate::spoken::held_by`]).
        held: crate::spoken::HeldNodes,
    },
    /// A pin update aimed at a node that does not instantiate a part
    /// (A13; ASM-UPD D-1: only a cross-document reference HAS a
    /// version).
    UpdateOnNonInstance {
        /// The offending target.
        node: SpokenNode,
    },
    /// A pin update whose new pin is the one the reference already
    /// names. The edit would record a step that changes nothing —
    /// refused rather than written, so a log's presence of an update
    /// always means a version actually moved (ASM-UPD D-1's fail-loud
    /// rule).
    PinUnchanged {
        /// The reference that already names this pin.
        node: SpokenNode,
        /// The pin both sides carry.
        pin: crate::ident::ContentPin,
    },
    /// A `SetLabel` that would leave the node's label as it is: the
    /// same text again, or a clear of a node with none. Refused rather
    /// than recorded, so a log's label edit always moved a label.
    LabelUnchanged {
        /// The node, with the label it already has
        /// ([`SpokenNode::label`], `None` for none).
        node: SpokenNode,
    },
    /// A [`DocEdit::SetBoundShape`] its node cannot take.
    BoundShape {
        /// The node.
        node: SpokenNode,
        /// Why it cannot.
        fault: BoundShapeFault,
    },
    /// A gesture writing a mate that fixes a direction, its orientation
    /// unwritten, on a copy whose seat reads no orientation
    /// ([`crate::mate::seat::Seat::orient`] `None`: the copy stands
    /// nowhere, or the bundle or a pose of its mates does not read
    /// there): the gesture has no orientation to write
    /// ([`Recording::constrain`], [`Recording::place_mated`]).
    SeatUnread {
        /// The placement.
        node: SpokenNode,
    },
}

/// **Why a node cannot take a bound shape** ([`EditError::BoundShape`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundShapeFault {
    /// The node is no assertion, so it bounds nothing.
    NotAnAssertion,
    /// A band, over a value: only a clearance's bounds have two ends.
    BandOverValue,
    /// The claim has no choice of bound: that a body releases has none, and
    /// a least draft is a least.
    OneShape,
    /// The shape the claim already has. Refused rather than recorded,
    /// so a log's shape edit always moved a shape
    /// ([`EditError::LabelUnchanged`]'s twin).
    Unchanged {
        /// The shape it has.
        shape: crate::BoundShape,
    },
}

/// **The pairing predicate's finding, in this door's vocabulary.**
///
/// A2a's rule is one predicate (`ident::mispaired`) and one arm per
/// error type over it. The projection lives HERE, at the type that
/// owns the arm, so a door that runs the predicate writes `?` or
/// `m.into()` and no site re-spells which field goes where.
impl From<crate::ident::Mispaired> for EditError {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::EvaluationOfAnotherDocument {
            expected: m.expected,
            found: m.found,
        }
    }
}

// LIB-DOORS F6 (reopened on review): the human-readable rendering the
// bindings' exception messages consume. The comment-style rule
// applies — each arm states the PROBLEM (and where it is) and then the
// RECOURSE, not the enum's guts; stable names, kinds and dimensions render through their
// own prose spellings (`StableName`'s `Display`, the `noun`
// renderings, `Dimension`'s `Display`), never `Debug`. A name is
// parenthesized apposition when the sentence's subject is a role word
// ("the rebind target ({name})") and inline when the name itself is
// the subject ("{name} does not resolve"); new arms copy whichever
// their sentence shape calls for. The typed variant remains the
// machine contract.
//
// **No category prefix, and parameter names render bare.** These
// sentences are read verbatim by a person: the viewer's status line
// composes them under its own frame ("the edit was refused: …") and
// the bindings raise them as an exception message whose class already
// says which door refused. An `edit: ` opening was therefore a second
// spelling of the caller's own frame, and a `{:?}` name arrived
// double-quoted inside prose that quotes nothing else — a dump in the
// middle of a sentence. Both are gone: the frame belongs to whoever
// received the refusal, and a name is written unquoted.
//
// **The category prefix makes `EditError` the exception in this crate,
// not the rule, and that exception is deliberate.** Its neighbours
// still open with a category of their own — `persist:`, `split:`,
// `inline:`, `parse:`, `product:` — and are outside the amendment that
// changed this one, so a reader comparing the two should not read that
// paragraph as describing the crate.
//
// **The bare name, by contrast, IS the crate's rule.** A parameter
// name renders through `VarName`'s `Display` at every door that
// frames it in a sentence of its own; the one door that quotes is
// `ParseError::UnknownParam`, which echoes the bytes an author typed
// and says so at the site. The SLOT id renders through `SlotId::label`
// for the same reason a name does: a variant identifier dropped into a
// sentence is the `Debug` dump's fingerprint, and the slot vocabulary
// has one prose spelling of its own, so a message reads "slot axis slide x"
// rather than "slot AxisLine(SlideX)".
/// The AXIS's refusal, in the authoring vocabulary — what makes
/// `rotate_then_translate`'s refusal compose with
/// `apply(.., DocEdit::AddConstraint { .. })?` in one function.
///
/// It converts from [`crate::AxisRefusal`] and from nothing else. A
/// blanket `From<NodeErrorKind>` would make every node refusal in the
/// crate convert into this arm through a bare `?`, which is a
/// catch-all in the authoring vocabulary — the shape this arm was
/// added to close.
impl From<crate::AxisRefusal> for EditError {
    fn from(error: crate::AxisRefusal) -> Self {
        Self::PlacementAxis {
            error: error.carried(),
        }
    }
}

// The recourse phrases more than one arm states, each written once.
// `HELD_NODE`'s literal, for the `concat!` that composes it.
macro_rules! held_node {
    () => {
        "a node the document holds"
    };
}
/// The node a refusal's recourse points at instead of the one it names.
const HELD_NODE: &str = held_node!();
/// The recourse of a name whose node is not live.
const NAME_A_HELD_ENTITY: &str = concat!("name an entity of ", held_node!());
/// The recourse of a name no variable holds: declaring it gives the
/// name a variable, and the leaf lowers to it.
const DECLARE_THE_NAME: &str = "declare it first";
/// What an unknown name can read instead.
const OR_A_DECLARED_PARAM: &str = ", or read a declared variable";
/// The recourse of a reader of a variable the document does not hold.
const READ_A_HELD_VAR: &str = "read a variable the document holds";
/// The recourse of a rebind that would land two values on one name.
const CLEAR_ONE_FIRST: &str = "clear one of the two first";

/// Whether a rendering of an [`EditError`] ends with the recourse
/// ([`EditError`]'s `Display`) or stops at the problem
/// ([`EditError::problem`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tail {
    Recourse,
    ProblemOnly,
}

impl Tail {
    /// Ends the sentence with `recourse`, labelled, or with nothing.
    fn recourse(self, f: &mut Sentence, recourse: impl crate::Put) -> core::fmt::Result {
        match self {
            Self::Recourse => say!(f, ". ", crate::sentence::Recourse(sentence!(recourse))),
            Self::ProblemOnly => Ok(()),
        }
    }

    /// Ends the sentence with a dead end's whole ending, or with
    /// nothing.
    fn ending(self, f: &mut Sentence, ending: &str) -> core::fmt::Result {
        match self {
            Self::Recourse => write!(f, ". {ending}"),
            Self::ProblemOnly => Ok(()),
        }
    }
}

impl EditError {}

/// [`EditError::StepIdsRefused`]'s recourse, by the fault. `InsertNode`
/// raises `Preminted`, `SetProgram` the shape and keep arms;
/// `NotMinted` is the load door's, which an edit door
/// spells [`EditError::NameStepNeverMinted`].
fn step_ids_recourse(
    f: &mut Sentence,
    tail: Tail,
    fault: &crate::program::StepIdFault,
) -> core::fmt::Result {
    use crate::program::StepIdFault as F;
    match fault {
        F::Preminted => tail.recourse(f, format_args!("clear the program's step ids first")),
        F::LoopCount { .. } => tail.recourse(
            f,
            format_args!("give one list of kept ids per loop of the new program"),
        ),
        F::Shape { loop_, .. } => tail.recourse(
            f,
            format_args!(
                "give loop {loop_} one entry per authored step, with no id for a step it adds"
            ),
        ),
        F::NotThisProfiles { .. } => tail.recourse(
            f,
            format_args!("keep only ids of this node's own steps, and give a new step none"),
        ),
        F::Repeated { .. } => tail.recourse(
            f,
            format_args!("keep the id on one of the two steps, and give the other none"),
        ),
        F::NotMinted { .. } => tail.ending(f, geom_core::KERNEL_DEFECT_ENDING),
    }
}

/// [`EditError::SectionIdsRefused`]'s recourse, by the fault.
/// `InsertNode` raises `Preminted`, `SetLoftSections` the keep arms.
fn section_ids_recourse(
    f: &mut Sentence,
    tail: Tail,
    fault: &crate::node::SectionIdFault,
) -> core::fmt::Result {
    use crate::node::SectionIdFault as F;
    match fault {
        F::Preminted => tail.recourse(f, format_args!("clear the loft's section ids first")),
        F::NotThisLofts { .. } => tail.recourse(
            f,
            format_args!("keep only ids of this loft's own sections, and give a new section none"),
        ),
        F::Repeated { .. } => tail.recourse(
            f,
            format_args!("keep the id on one of the two sections, and give the other none"),
        ),
    }
}

/// [`EditError::StrutIdsRefused`]'s recourse, by the fault, as
/// [`section_ids_recourse`].
fn strut_ids_recourse(
    f: &mut Sentence,
    tail: Tail,
    fault: &crate::node::StrutIdFault,
) -> core::fmt::Result {
    use crate::node::StrutIdFault as F;
    match fault {
        F::Preminted => tail.recourse(f, format_args!("clear the struts' ids first")),
        F::NotThisLofts { .. } => tail.recourse(
            f,
            format_args!("keep only ids of this loft's own struts, and give a new strut none"),
        ),
        F::Repeated { .. } => tail.recourse(
            f,
            format_args!("keep the id on one of the two struts, and give the other none"),
        ),
    }
}

/// [`EditError::problem`]'s rendering.
struct Problem<'a>(&'a EditError);

impl Say for Problem<'_> {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> core::fmt::Result {
        self.0.render(f, by, Tail::ProblemOnly)
    }
}

/// Each node as it was spoken when the door refused, mentioned in the
/// speaker's document.
impl Say for EditError {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> core::fmt::Result {
        self.render(f, by, Tail::Recourse)
    }
}

/// Its sentence, each node said by tag ([`Speaker::TAG`]).
impl core::fmt::Display for EditError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, Speaker::TAG, f)
    }
}

impl EditError {
    /// The refusal without its recourse: what a door renders when it
    /// forwards an edit the user did not author, and so states a
    /// recourse of its own (`SplitError::PartEdit`, `InlineError::Edit`
    /// and the other doors that replay or derive edits). An arm that
    /// forwards another layer's sentence (`ProfileProgramRefused`,
    /// `MateRefused`) forwards it whole here too:
    /// the forwarded layer owns that text.
    pub fn problem(&self) -> impl Say + '_ {
        Problem(self)
    }

    /// **This refusal with every node it names spoken again from
    /// `doc`, a later version of the document it was raised in**
    /// ([`SpokenNode::respoken`], whose rule and soundness argument
    /// this follows), and each variable it names
    /// ([`crate::spoken::SpokenVar::respoken`]), so a label or a name
    /// changed since the door refused is the one it says.
    ///
    /// **`doc` must be a version of the document whose door raised
    /// this refusal.** The refusal carries no [`crate::DocumentId`] to
    /// check that by, so the caller answers for it — and a refusal a
    /// split or an inline forwards (`SplitError::PartEdit`,
    /// `InlineError::Edit`) was spelled in another document than the
    /// one the caller holds.
    ///
    /// **An arm whose sentence is about the state the door saw stays
    /// as raised**: [`EditError::LabelUnchanged`] (about the label the
    /// node held, which said with a later one would claim a label the
    /// refused edit never offered), [`EditError::VarNameUnchanged`]
    /// (the same, of a variable's name), and the arms
    /// that say a node is not live — said from a version that holds it
    /// again, `X "plate" is not live` would contradict itself.
    #[must_use]
    pub fn respoken<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> Self {
        let mut again = self.clone();
        match &mut again {
            Self::UnknownSlot { id, slot: _ } => {
                *id = id.respoken(doc);
            }
            Self::PlacementReadsNoSource { node, read } => {
                *node = node.respoken(doc);
                *read = read.respoken(doc);
            }
            Self::TakeOverNotASource { var } => {
                *var = var.respoken(doc);
            }
            Self::SourceReaderRefused { source, .. } => {
                *source = source.respoken(doc);
            }
            Self::TakeOverSharedSource {
                copy,
                source,
                other,
            } => {
                *copy = copy.respoken(doc);
                **source = source.respoken(doc);
                **other = other.respoken(doc);
            }
            Self::TwoBinders { node, a, b } => {
                *node = node.respoken(doc);
                **a = a.respoken(doc);
                **b = b.respoken(doc);
            }
            Self::Yields { binder, fault } => {
                *binder = binder.respoken(doc);
                match fault {
                    YieldsFault::NotABinder | YieldsFault::Nothing => {}
                    YieldsFault::Index { var }
                    | YieldsFault::Twice { var }
                    | YieldsFault::Outside { var } => **var = var.respoken(doc),
                    YieldsFault::Elsewhere { var, binder } => {
                        **var = var.respoken(doc);
                        **binder = binder.respoken(doc);
                    }
                }
            }
            Self::ProfileProgramRefused { node, refusal: _ }
            | Self::SelectionShape {
                node,
                slot: _,
                fault: _,
            }
            | Self::PickPath {
                node,
                slot: _,
                at: _,
            }
            | Self::PoseShape {
                node,
                slot: _,
                fault: _,
            }
            | Self::AxisLine { node, .. }
            | Self::IndexedRead { node, fault: _ }
            | Self::SetMembersOnNonList { node }
            | Self::SetLoftSectionsOnNonLoft { node }
            | Self::LoftShape { node, fault: _ }
            | Self::LoftSectionsSpelled { node }
            | Self::LoftSectionCount {
                node,
                sections: _,
                given: _,
            }
            | Self::SetProgramOnNonProfile { node }
            | Self::SetDrawnOnNonProfile { node }
            | Self::SetShellOpenOnNonShell { node }
            | Self::StepIdsRefused { node, fault: _ }
            | Self::SectionIdsRefused { node, fault: _ }
            | Self::StrutIdsRefused { node, fault: _ }
            | Self::SlotUnknownVarName {
                node,
                name: _,
                slot: _,
            }
            | Self::PayloadUnknownVarName { node, name: _ }
            | Self::PathOffTree {
                node,
                slot: _,
                path: _,
            }
            | Self::TakeOverRepeatsCopy { node }
            | Self::WorldIsUndeletable { node }
            | Self::SpaceMismatch { node, a: _, b: _ }
            | Self::ConstraintOnNonPlacement { node }
            | Self::UnknownConstraint {
                node,
                constraint: _,
            }
            | Self::UpdateOnNonInstance { node }
            | Self::PinUnchanged { node, pin: _ }
            | Self::BoundShape { node, fault: _ }
            | Self::SeatUnread { node } => {
                *node = node.respoken(doc);
            }
            Self::SlotVarKind {
                node,
                var,
                slot: _,
                found: _,
                expected: _,
            } => {
                *node = node.respoken(doc);
                **var = var.respoken(doc);
            }
            Self::VarIsSketched {
                var,
                profile: node,
                door: _,
            }
            | Self::VarIsAnOutput { var, node, door: _ } => {
                *node = node.respoken(doc);
                *var = var.respoken(doc);
            }
            Self::SlotUnresolvedVar { node, var, slot: _ }
            | Self::PayloadVarKind {
                node,
                var,
                declared: _,
                referenced: _,
            }
            | Self::PayloadUnresolvedVar { node, var } => {
                *node = node.respoken(doc);
                *var = var.respoken(doc);
            }
            Self::ContinuousVarCannotBeCount { var }
            | Self::VarNameTaken {
                name: _,
                holder: var,
            }
            | Self::AnonymousVarUnread { var }
            | Self::SharedVarNeedsName { var }
            | Self::ThreadsUnnamed { var }
            | Self::DeleteAnonymousVar { var }
            | Self::VarKindFixed {
                var,
                kind: _,
                offered: _,
            }
            | Self::Index { var, fault: _ }
            | Self::SourceRead { var, fault: _ }
            | Self::FreshUnreadable { var, kind: _ }
            | Self::TextIdsRefused { var, fault: _ }
            | Self::VarCountHasNoUnit { var }
            | Self::VarCountHasNoDistribution { var }
            | Self::VarUnitMismatch {
                var,
                unit: _,
                declared: _,
            }
            | Self::VarValueKindMismatch {
                var,
                declared: _,
                offered: _,
            }
            | Self::NonFiniteVar { var, field: _ }
            | Self::InvalidDistribution { var, fault: _ }
            | Self::NotAFreeVar {
                var,
                kind: _,
                door: _,
            }
            | Self::CountSketched { var }
            | Self::NotSketched { var }
            | Self::DefinitionTooLarge { var, nodes: _ }
            | Self::DefinitionUnknownVarName { var, name: _ } => {
                *var = var.respoken(doc);
            }
            Self::Drawing { fault } => fault.respeak(doc),
            Self::DefinitionUnresolvedVar { var, read }
            | Self::DefinitionVarKind {
                var,
                read,
                declared: _,
                referenced: _,
            } => {
                *var = var.respoken(doc);
                *read = read.respoken(doc);
            }
            Self::DefinitionCycle { var, through } => {
                *var = var.respoken(doc);
                for held in through.iter_mut() {
                    *held = held.respoken(doc);
                }
            }
            Self::WouldCycle { at } | Self::ReadsItsReader { at } => {
                *at = at.respoken(doc);
            }
            Self::OperandUnresolved {
                node,
                slot: _,
                read: _,
            } => *node = node.respoken(doc),
            Self::SourceBodyGone {
                node,
                slot: _,
                source,
            } => {
                *node = node.respoken(doc);
                **source = source.respoken(doc);
            }
            Self::AmbiguousOutput {
                input,
                slot: _,
                ports: _,
            }
            | Self::DefinesNothing { input, slot: _ } => {
                *input = input.respoken(doc);
            }
            Self::AssertionDimension {
                node,
                measured: _,
                bound: _,
            } => {
                *node = node.respoken(doc);
            }
            Self::ConstructionReadsObserved { node, slot: _, var } => {
                *node = node.respoken(doc);
                **var = var.respoken(doc);
            }
            Self::NameStepNeverMinted { name, step: _ }
            | Self::RebindUnknownName { name }
            | Self::RebindIdentity { name }
            | Self::RebindNoReferences { name }
            | Self::NameUnresolvedInEvaluation { name }
            | Self::RebindAppearanceCollision { name, kind: _ }
            | Self::AppearanceWrongKind { name }
            | Self::AppearanceNotSet { name, kind: _ }
            | Self::MetaUnversioned {
                name,
                key: _,
                error: _,
            }
            | Self::MetaNonFinite {
                name,
                key: _,
                path: _,
            }
            | Self::MetaNotSet { name, key: _ }
            | Self::RebindMetadataCollision { name, key: _ } => {
                *name = name.respoken(doc);
            }
            Self::SelectionNameKind {
                node,
                slot: _,
                at: _,
                name,
                found: _,
                expected: _,
            } => {
                *node = node.respoken(doc);
                *name = name.respoken(doc);
            }
            Self::MateRefused {
                node,
                held,
                fault: _,
            } => {
                *node = node.respoken(doc);
                *held = held.respoken(doc);
            }
            Self::LabelUnchanged { node: _ }
            | Self::VarNameUnchanged { var: _ }
            | Self::UnknownNode { id: _ }
            | Self::UnresolvedInput { input: _ }
            | Self::ReadSiteMissingNode { at: _ }
            | Self::DeclareNamesMissingNode { name: _ }
            | Self::RebindTargetMissingNode { name: _ }
            | Self::AppearanceNamesMissingNode { name: _ }
            | Self::AppearanceBodyNotARead { name: _, body: _ }
            | Self::SlotDimensionMismatch {
                slot: _,
                read: _,
                expected: _,
                found: _,
            }
            | Self::StructuralSlotNeedsStructuralEdit { slot: _, read: _ }
            | Self::NotStructuralSlot { slot: _, read: _ }
            | Self::UnknownVar { var: _, door: _ }
            | Self::FreshUnheld {
                index: _,
                referenced: _,
            }
            | Self::FreshKind {
                index: _,
                held: _,
                referenced: _,
            }
            | Self::FreshUnread { index: _ }
            | Self::ProductRead { read: _, fault: _ }
            | Self::Dimension(_)
            | Self::RebindKindMismatch { from: _, to: _ }
            | Self::CountOutdated { assertion: _ }
            | Self::EvaluationOfAnotherDocument {
                expected: _,
                found: _,
            }
            | Self::InvalidTolerance { value: _, k: _ }
            | Self::PlacementAxis { error: _ } => {}
        }
        again
    }

    #[allow(clippy::too_many_lines)] // one arm per variant, each short
    fn render(&self, f: &mut Sentence, by: Speaker<'_>, tail: Tail) -> core::fmt::Result {
        match self {
            Self::UnknownNode { id } => {
                say!(f, by.mention(id), " is not live")?;
                tail.recourse(f, format_args!("aim the edit at {HELD_NODE}"))
            }
            Self::ProfileProgramRefused { node, refusal } => {
                say!(
                    f,
                    by.mention(node),
                    "'s sketch refused: ",
                    Said(&**refusal, by)
                )
            }
            Self::UnresolvedInput { input } => {
                say!(f, "the input ", by.mention(input), " is not a live node")?;
                tail.recourse(f, format_args!("take the input from {HELD_NODE}"))
            }
            // A re-point closes a loop (a list's members, a profile's
            // frame, any operand): an insert's inputs are already live, so
            // none of them can be built from it.
            Self::WouldCycle { at } => {
                say!(
                    f,
                    by.mention(at),
                    " would be built from itself: what it is to read is already built from it"
                )?;
                tail.recourse(
                    f,
                    format_args!("read nodes that are not built from the node being edited"),
                )
            }
            Self::ReadsItsReader { at } => {
                say!(
                    f,
                    by.mention(at),
                    " would be placed into the space of a node built from what reads it, so \
                     the recipe would read itself (a frame read off a datum placed into the \
                     space of what is drawn on it)"
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "place it into a space that is not built from what reads it, or draw \
                         what reads it on another frame"
                    ),
                )
            }
            Self::LoftSectionsSpelled { node } => {
                say!(
                    f,
                    by.mention(node),
                    " is a loft, whose sections are spelled one read each"
                )?;
                tail.recourse(f, format_args!("list the sections the loft passes through"))
            }
            Self::LoftSectionCount {
                node,
                sections,
                given,
            } => {
                say!(
                    f,
                    by.mention(node),
                    format_args!(
                        " is a loft of {sections} sections, each after the first at its own \
                     station, and {given} were handed"
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "re-point the {sections} sections, or write them whole with their \
                         stations through SetLoftSections"
                    ),
                )
            }
            Self::SetLoftSectionsOnNonLoft { node } => {
                say!(
                    f,
                    by.mention(node),
                    " is not a loft, so it has no sections to write"
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "aim SetLoftSections at a loft; a union's or an intersect's members \
                         are written by SetMembers, and any other read by SetParam"
                    ),
                )
            }
            Self::LoftShape { node, fault } => {
                fault.problem(f, by.mention(node))?;
                tail.recourse(f, format_args!("{}", fault.recourse()))
            }
            Self::SetMembersOnNonList { node } => {
                say!(
                    f,
                    by.mention(node),
                    " carries no list input, so it has no members to set"
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "set the members of a node that takes a list, or insert a new node \
                         over the inputs you want"
                    ),
                )
            }
            // A document's profile or path node always holds a program;
            // the node named is of another kind.
            Self::SetProgramOnNonProfile { node } => {
                say!(
                    f,
                    by.mention(node),
                    " holds no profile or path program, so it has no program to set"
                )?;
                tail.recourse(f, format_args!("aim the edit at a profile or path node"))
            }
            Self::SetDrawnOnNonProfile { node } => {
                say!(
                    f,
                    by.mention(node),
                    " is no profile, so it is drawn on nothing"
                )?;
                tail.recourse(f, format_args!("aim the edit at a profile node"))
            }
            Self::SetShellOpenOnNonShell { node } => {
                say!(f, by.mention(node), " is no shell, so it opens no faces")?;
                tail.recourse(f, format_args!("aim the edit at a shell node"))
            }
            // The fault owns its sentence, shared with the load door;
            // the door adds which node's program the ids were about,
            // and the recourse, since only it knows which edit wrote
            // them.
            Self::StepIdsRefused { node, fault } => {
                say!(
                    f,
                    by.mention(node),
                    "'s program cannot take the step ids given: ",
                    Said(fault, by)
                )?;
                step_ids_recourse(f, tail, fault)
            }
            Self::SectionIdsRefused { node, fault } => {
                say!(
                    f,
                    by.mention(node),
                    " cannot take the section ids given: ",
                    Said(fault, by)
                )?;
                section_ids_recourse(f, tail, fault)
            }
            Self::StrutIdsRefused { node, fault } => {
                say!(
                    f,
                    by.mention(node),
                    " cannot take the strut ids given: ",
                    Said(fault, by)
                )?;
                strut_ids_recourse(f, tail, fault)
            }
            Self::IndexedRead { node, fault } => {
                let (refused, recourse) = fault.refused_and_recourse();
                say!(f, by.mention(node), format_args!(" {refused}: {fault}"))?;
                tail.recourse(f, format_args!("{recourse}"))
            }
            Self::PoseShape { slot, fault, .. } => {
                // A seat, which is no step's argument.
                let seat_said = slot.label(profile::ReadAs::default());
                say!(
                    f,
                    format_args!("the pose defined at {seat_said} is not one a document stores: "),
                    Said(fault, by)
                )?;
                let kinds = "read a frame through its axes, origin or planes, a plane through its \
                             normal, or an axis through its direction, where the read admits \
                             that kind; slide along a direction or an axis, and spin about an \
                             axis";
                tail.recourse(f, format_args!("{}", fault.own_recourse().unwrap_or(kinds)))
            }
            Self::AxisLine {
                node,
                reader,
                fault,
            } => {
                say!(
                    f,
                    by.mention(node),
                    " cannot turn about this line: ",
                    Said(fault, by)
                )?;
                tail.recourse(f, format_args!("{}", fault.recourse(*reader)))
            }
            Self::SelectionNameKind {
                node,
                slot,
                at,
                name,
                found,
                expected,
            } => {
                let seat_said = by.slot(node.id(), *slot);
                match slot {
                    SlotId::Operand(seat) => match seat.selection_entry(*at) {
                        Some(entry) => say!(
                            f,
                            by.mention(node),
                            format_args!("'s {entry} names "),
                            Said(&name, by)
                        )?,
                        None => say!(
                            f,
                            format_args!("name {at} of "),
                            by.mention(node),
                            format_args!("'s {seat_said} is "),
                            Said(&name, by)
                        )?,
                    },
                    _ => say!(
                        f,
                        format_args!("name {at} of "),
                        by.mention(node),
                        format_args!("'s {seat_said} is "),
                        Said(&name, by)
                    )?,
                }
                write!(
                    f,
                    ", which is {} {}, not {} {}",
                    found.article(),
                    found.noun(),
                    expected.article(),
                    expected.noun()
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "name {} {} of the body the selection reads",
                        expected.article(),
                        expected.noun()
                    ),
                )
            }
            Self::PickPath { node, slot, at } => {
                let seat_said = by.slot(node.id(), *slot);
                say!(
                    f,
                    PicksNoPiece {
                        read: sentence!(by.mention(node), format_args!("'s {seat_said}")),
                        picks: slot.agree("picks", "pick"),
                        at: *at,
                    }
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "pick a piece of a copy by the operands of the assembles inside its \
                         source, through its placements"
                    ),
                )
            }
            Self::SelectionShape { node, slot, fault } => {
                let seat_said = by.slot(node.id(), *slot);
                say!(
                    f,
                    by.mention(node),
                    format_args!(
                        "'s {seat_said} {} not a selection a document stores: {fault}",
                        slot.agree("is", "are")
                    )
                )?;
                match fault.count_bound() {
                    Some((entity, holds)) => tail.recourse(
                        f,
                        format_args!("name {holds} {} of the body it reads", entity.noun()),
                    ),
                    None => tail.recourse(
                        f,
                        format_args!(
                            "author the names in the stored order (an edge set sorted, a face \
                             set naming each face once), as the fillet, chamfer, shell and \
                             draft builders do"
                        ),
                    ),
                }
            }
            Self::OperandUnresolved { node, slot, read } => {
                let seat_said = by.slot(node.id(), *slot);
                say!(
                    f,
                    by.mention(node),
                    format_args!("'s {seat_said} {} ", slot.agree("reads", "read")),
                    by.operand(read),
                    ", which is not a variable of this document"
                )?;
                tail.recourse(
                    f,
                    format_args!("read an output of {HELD_NODE}, by its node or its port"),
                )
            }
            Self::SourceBodyGone { node, slot, source } => {
                let seat_said = by.slot(node.id(), *slot);
                say!(
                    f,
                    by.mention(node),
                    format_args!("'s {seat_said} {} ", slot.agree("reads", "read")),
                    by.var(source),
                    ", a source whose body is no longer in this document"
                )?;
                tail.recourse(
                    f,
                    "define the source as a read of a body the document holds, or read such a \
                     body there",
                )
            }
            Self::AmbiguousOutput { input, slot, ports } => {
                // A seat, which is no step's argument.
                let seat_said = slot.label(profile::ReadAs::default());
                say!(
                    f,
                    by.mention(input),
                    format_args!(
                        " defines {} outputs ({}), so naming it alone does not say which its \
                     {seat_said} {}",
                        ports.len(),
                        ports.join(", "),
                        slot.agree("reads", "read")
                    )
                )?;
                let numbered: Vec<String> = (0..)
                    .zip(ports.iter())
                    .map(|(at, port): (usize, _)| format!("{at} for its {port}"))
                    .collect();
                tail.recourse(
                    f,
                    format_args!(
                        "read one output, by the node and a port: {}",
                        numbered.join(", ")
                    ),
                )
            }
            Self::DefinesNothing { input, slot } => {
                // A seat, which is no step's argument.
                let seat_said = slot.label(profile::ReadAs::default());
                say!(
                    f,
                    by.mention(input),
                    format_args!(
                        " defines nothing {}{seat_said} could read",
                        slot.agree("a ", "")
                    )
                )?;
                tail.recourse(f, format_args!("read an operation that defines a value"))
            }
            Self::UnknownSlot { id, slot } => {
                say!(
                    f,
                    by.mention(id),
                    format_args!(" has no slot {}", by.slot(id.id(), *slot))
                )?;
                tail.recourse(f, format_args!("edit a slot this node has"))
            }
            // The rule's own clause, forwarded rather than restated:
            // this door's subject IS the slot, so the problem is the
            // clause and nothing more.
            Self::SlotDimensionMismatch {
                slot,
                read,
                expected,
                found,
            } => {
                write!(
                    f,
                    "{}",
                    SlotDimensionFault {
                        slot: *slot,
                        read: *read,
                        expected: *expected,
                        found: *found
                    }
                )?;
                match expected {
                    crate::SlotKind::Is(kind) => tail.recourse(
                        f,
                        format_args!(
                            "write it from {kind} literals and parameters declared {kind}"
                        ),
                    ),
                    other => tail.recourse(f, format_args!("write it as {other}")),
                }
            }
            Self::StructuralSlotNeedsStructuralEdit { slot, read } => {
                write!(
                    f,
                    "slot {} holds a whole number, so a continuous edit cannot set it",
                    slot.label(*read)
                )?;
                tail.recourse(f, format_args!("set it with a structural edit"))
            }
            Self::NotStructuralSlot { slot, read } => {
                match slot {
                    // A bound may be a count, and still shapes nothing.
                    SlotId::Bound => {
                        f.write_str("a bound shapes nothing, so a structural edit cannot set it")
                    }
                    _ => write!(
                        f,
                        "slot {} is continuous, not a whole number",
                        slot.label(*read)
                    ),
                }?;
                tail.recourse(f, format_args!("set it with a continuous edit"))
            }
            Self::PayloadUnknownVarName { name, node } => {
                say!(
                    f,
                    format_args!("no variable is named {name} (read by "),
                    by.mention(node),
                    "'s payload expression)"
                )?;
                tail.recourse(f, format_args!("{DECLARE_THE_NAME}{OR_A_DECLARED_PARAM}"))
            }
            Self::PayloadVarKind {
                var,
                node,
                declared,
                referenced,
            } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(" is declared {} but ", declared.described()),
                    by.mention(node),
                    format_args!(
                        "'s payload expression reads it as \
                     {referenced}"
                    )
                )?;
                tail.recourse(f, format_args!("{}", ParamDimensionRecourse(*referenced)))
            }
            Self::PayloadUnresolvedVar { var, node } => {
                say!(
                    f,
                    by.var(var),
                    " is not a variable of this document (read by ",
                    by.mention(node),
                    "'s payload \
                     expression)"
                )?;
                tail.recourse(f, format_args!("{READ_A_HELD_VAR}"))
            }
            Self::AssertionDimension {
                node,
                measured,
                bound,
            } => {
                say!(
                    f,
                    by.mention(node),
                    format_args!(
                        " bounds {} {measured} with {} {bound}",
                        measured.article(),
                        bound.article()
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!("bound it with {} {measured}", measured.article()),
                )
            }
            Self::ConstructionReadsObserved { node, slot, var } => {
                say!(
                    f,
                    by.mention(node),
                    format_args!("'s slot {} reads ", by.slot(node.id(), *slot)),
                    by.var(var),
                    ", a measured value — only an assertion reads a \
                     measured value; a construction reads what was written"
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "write the value the slot reads, and check it against the measure with an \
                         assertion"
                    ),
                )
            }
            Self::SlotUnknownVarName { name, node, slot } => {
                say!(
                    f,
                    format_args!("no variable is named {name} (read by "),
                    by.mention(node),
                    format_args!(", slot {})", by.slot(node.id(), *slot))
                )?;
                tail.recourse(f, format_args!("{DECLARE_THE_NAME}{OR_A_DECLARED_PARAM}"))
            }
            Self::SlotVarKind {
                var,
                node,
                slot,
                found,
                expected,
            } => match expected {
                crate::SlotKind::Is(kind) if let Some(referenced) = kind.dimension() => {
                    say!(
                        f,
                        by.var(var),
                        format_args!(" is declared {} but ", found.described()),
                        by.mention(node),
                        format_args!(
                            " (slot {}) reads it as {referenced}",
                            by.slot(node.id(), *slot)
                        )
                    )?;
                    tail.recourse(f, format_args!("{}", ParamDimensionRecourse(*kind)))
                }
                _ => {
                    say!(
                        f,
                        by.mention(node),
                        format_args!(
                            "'s {} {} ",
                            by.slot(node.id(), *slot),
                            slot.agree("reads", "read")
                        ),
                        by.var(var),
                        format_args!(
                            ", which is {} {found}, where it takes {expected}",
                            crate::sentence::article(&found.to_string())
                        )
                    )?;
                    match (found, slot) {
                        // A yield in a spelled list (a boolean's members, a
                        // subtract's tools) is spliced in whole.
                        (
                            VarKind::Bodies,
                            SlotId::Operand(
                                crate::OperandSlot::Member(_) | crate::OperandSlot::Cut(_),
                            ),
                        ) => tail.recourse(
                            f,
                            sentence!(
                                "list the members of ",
                                by.var(var),
                                ", all of them or all but some"
                            ),
                        ),
                        // A family at a seat for one: write the binder,
                        // one node per member, in the seat's own words.
                        (VarKind::Bodies, _) => {
                            let op = node
                                .kind()
                                .map_or_else(|| "op".to_owned(), str::to_lowercase);
                            let held = var.name().map(crate::doc::VarName::as_str);
                            let k = ["k", "i", "j", "m", "n"]
                                .into_iter()
                                .find(|k| held != Some(*k))
                                .unwrap_or("k");
                            tail.recourse(
                                f,
                                sentence!(
                                    format_args!("write a binder, `{{{k} in "),
                                    by.var(var),
                                    format_args!(": {op}("),
                                    by.var(var),
                                    format_args!("[{k}])}}`"),
                                ),
                            )
                        }
                        // One body spliced in, `…a`, where a splice takes a
                        // family: it is one member, written alone.
                        (
                            VarKind::Body,
                            SlotId::Operand(
                                crate::OperandSlot::Member(_) | crate::OperandSlot::Cut(_),
                            ),
                        ) if matches!(expected, crate::SlotKind::Is(VarKind::Bodies)) => tail
                            .recourse(
                                f,
                                sentence!("write it as one member, `[", by.var(var), "]`"),
                            ),
                        _ => tail.recourse(f, format_args!("read {expected} there")),
                    }
                }
            },
            Self::SlotUnresolvedVar { var, node, slot } => {
                say!(
                    f,
                    by.var(var),
                    " is not a variable of this document (read by ",
                    by.mention(node),
                    format_args!(", slot {})", by.slot(node.id(), *slot))
                )?;
                tail.recourse(f, format_args!("{READ_A_HELD_VAR}"))
            }
            Self::ContinuousVarCannotBeCount { var } => {
                say!(
                    f,
                    by.var(var),
                    " is continuous, and a continuous variable cannot be a count"
                )?;
                tail.recourse(
                    f,
                    format_args!("define it as a count, or give it a quantity's dimension"),
                )
            }
            // The recourse is `UNKNOWN_VAR_RECOURSE`, which the
            // viewer's `Refusal::NoSuchVariable` renders too; the const's
            // own doc says why the two doors converge there.
            Self::UnknownVar { var, door } => {
                write!(
                    f,
                    "{var} is not a variable of this document, so {door} has nothing to \
                     act on"
                )?;
                tail.recourse(f, format_args!("{UNKNOWN_VAR_RECOURSE}"))
            }
            Self::VarIsAnOutput { var, node, door } => {
                say!(
                    f,
                    by.var(var),
                    " is an output of ",
                    by.mention(node),
                    format_args!(", which defines it, so {door} cannot reach it")
                )?;
                tail.recourse(f, sentence!("edit or delete ", by.mention(node)))
            }
            Self::NotAFreeVar {
                var,
                kind: kind @ (VarKind::ThreadTable | VarKind::ThreadSize),
                door,
            } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is {}, so {door} has no value, notation or distribution of its own \
                         to write",
                        kind.described()
                    )
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        "redefine ",
                        by.var(var),
                        format_args!(
                            " as another {}",
                            match kind {
                                VarKind::ThreadTable => "table",
                                _ => "thread of its table, or as a diameter and a pitch",
                            }
                        )
                    ),
                )
            }
            Self::NotAFreeVar { var, kind: _, door } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is defined by an expression, so {door} has no value, notation or \
                     distribution of its own to write"
                    )
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        "edit a free variable its definition reads, or redefine ",
                        by.var(var),
                        " as a \
                         free variable"
                    ),
                )
            }
            Self::VarIsSketched { var, profile, door } => {
                say!(
                    f,
                    by.var(var),
                    " is sketched in ",
                    by.mention(profile),
                    format_args!(", whose drawing holds its value, so {door} cannot reach it")
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        "redraw it, or redefine ",
                        by.var(var),
                        " as a free variable"
                    ),
                )
            }
            Self::CountSketched { var } => {
                say!(
                    f,
                    by.var(var),
                    " is a count, and only a length, an angle or a scalar is sketched"
                )?;
                tail.recourse(f, "leave it a free variable")
            }
            Self::NotSketched { var } => {
                say!(
                    f,
                    by.var(var),
                    " is not sketched, so there is no drawn number to hold or let go"
                )?;
                tail.recourse(f, "sketch it in its profile first")
            }
            Self::Drawing { fault } => {
                say!(f, Said(&**fault, by))?;
                tail.recourse(f, fault.recourse())
            }
            Self::DefinitionCycle { var, through } => {
                say!(f, Said(&DefinitionCycleSentence { var, through }, by))?;
                tail.recourse(
                    f,
                    sentence!(
                        "define ",
                        by.var(var),
                        " without reading any variable on that cycle"
                    ),
                )
            }
            Self::DefinitionTooLarge { var, nodes } => {
                say!(
                    f,
                    Said(&DefinitionTooLargeSentence { var, nodes: *nodes }, by)
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        "define ",
                        by.var(var),
                        " over fewer nested definitions, or make one of them free"
                    ),
                )
            }
            Self::DefinitionUnknownVarName { var, name } => {
                say!(
                    f,
                    format_args!("no variable is named {name} (read by the definition of "),
                    by.var(var),
                    ")"
                )?;
                tail.recourse(f, format_args!("{DECLARE_THE_NAME}{OR_A_DECLARED_PARAM}"))
            }
            Self::DefinitionUnresolvedVar { var, read } => {
                say!(
                    f,
                    by.var(read),
                    sentence!(
                        " is not a variable of this document (read by the definition of \
                     ",
                        by.var(var),
                        ")"
                    )
                )?;
                tail.recourse(f, format_args!("{READ_A_HELD_VAR}"))
            }
            Self::DefinitionVarKind {
                var,
                read,
                declared,
                referenced,
            } => {
                say!(
                    f,
                    Said(
                        &DefinitionVarKindSentence {
                            var,
                            read,
                            declared: *declared,
                            referenced: *referenced,
                        },
                        by
                    )
                )?;
                tail.recourse(f, format_args!("{}", ParamDimensionRecourse(*referenced)))
            }
            Self::VarNameTaken { name, holder } => {
                write!(f, "the name {name} is held by another variable")?;
                f.by_tag(crate::ByTag::Aside(holder.id()));
                f.write_str(", and a name is unique within a document")?;
                tail.recourse(
                    f,
                    format_args!("choose a name the document does not hold, or edit {name}"),
                )
            }
            Self::VarNameUnchanged { var } => {
                match var.name() {
                    Some(name) => say!(
                        f,
                        "the variable",
                        crate::ByTag::Aside(var.id()),
                        format_args!(" is already named {name}")
                    )?,
                    None => say!(f, by.var(var), " already has no name")?,
                }
                tail.recourse(f, format_args!("offer a different name"))
            }
            Self::AnonymousVarUnread { var } => {
                say!(
                    f,
                    "nothing reads ",
                    by.var(var),
                    ", and a variable with no name is one something reads"
                )?;
                tail.recourse(
                    f,
                    format_args!("read it from a slot before clearing its name, or delete it"),
                )
            }
            Self::ThreadsUnnamed { var } => {
                say!(
                    f,
                    by.var(var),
                    " is a table of threads or a thread's size, which a formula writes by its \
                     name, so it keeps one"
                )?;
                tail.recourse(f, format_args!("give it another name"))
            }
            Self::SharedVarNeedsName { var } => {
                say!(
                    f,
                    "this edit leaves ",
                    by.var(var),
                    " with no name and more than one reader, and a \
                     variable with no name has exactly one"
                )?;
                tail.recourse(
                    f,
                    format_args!("name it, and its readers share it by that name"),
                )
            }
            Self::DeleteAnonymousVar { var } => {
                say!(
                    f,
                    by.var(var),
                    " has no name, and a variable with no name goes with the one \
                     expression reading it"
                )?;
                tail.recourse(
                    f,
                    format_args!("replace the expressions that read it, or name it first"),
                )
            }
            Self::FreshUnheld { index, referenced } => {
                write!(
                    f,
                    "a formula reads entry {index} of the edit's fresh table as {} {referenced}, \
                     and the table holds no entry {index}",
                    crate::sentence::article(&referenced.to_string())
                )?;
                tail.recourse(
                    f,
                    format_args!("add the entry to the table, or read an entry it holds"),
                )
            }
            Self::FreshKind {
                index,
                held,
                referenced,
            } => {
                write!(
                    f,
                    "a formula reads entry {index} of the edit's fresh table as {} {referenced}, \
                     and the entry is {} {held}",
                    crate::sentence::article(&referenced.to_string()),
                    crate::sentence::article(&held.to_string())
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "read the entry as {} {held}",
                        crate::sentence::article(&held.to_string())
                    ),
                )
            }
            Self::FreshUnread { index } => {
                write!(
                    f,
                    "entry {index} of the edit's fresh table is read by nothing the edit \
                     writes, and a variable with no name goes when nothing reads it"
                )?;
                tail.recourse(f, format_args!("read the entry, or drop it from the table"))
            }
            Self::TwoBinders { node, a, b } => {
                say!(
                    f,
                    by.mention(node),
                    " reads the indices ",
                    by.var(a),
                    " and ",
                    by.var(b),
                    ", which are of two binders, and a reader repeats inside one binder"
                )?;
                tail.recourse(
                    f,
                    format_args!("bind both indices in one binder, or read what one binder yields"),
                )
            }
            Self::Yields { binder, fault } => match fault {
                YieldsFault::NotABinder => {
                    say!(
                        f,
                        by.var(binder),
                        " is no binder's first index, and a binder's yields are written on \
                         its first index"
                    )?;
                    tail.recourse(
                        f,
                        format_args!("write the yields on the binder's first index"),
                    )
                }
                YieldsFault::Index { var } => {
                    say!(
                        f,
                        by.var(binder),
                        " would yield ",
                        by.var(var),
                        ", which is an index: a binder mints its indices and yields what \
                         reads them"
                    )?;
                    tail.recourse(
                        f,
                        sentence!(
                            "yield a variable that reads ",
                            by.var(var),
                            ", not ",
                            by.var(var)
                        ),
                    )
                }
                YieldsFault::Twice { var } => {
                    say!(f, by.var(binder), " would yield ", by.var(var), " twice")?;
                    tail.recourse(f, sentence!("name ", by.var(var), " once"))
                }
                YieldsFault::Elsewhere { var, binder: other } => {
                    say!(
                        f,
                        by.var(binder),
                        " would yield ",
                        by.var(var),
                        ", which ",
                        by.var(other),
                        " already yields"
                    )?;
                    tail.recourse(
                        f,
                        sentence!(
                            "drop ",
                            by.var(var),
                            " from ",
                            by.var(binder),
                            "'s yields; ",
                            by.var(other),
                            " yields it"
                        ),
                    )
                }
                YieldsFault::Nothing => {
                    say!(
                        f,
                        by.var(binder),
                        " would yield nothing, and a binder yields what repeats in it"
                    )?;
                    tail.recourse(
                        f,
                        sentence!("name what ", by.var(binder), "'s binder yields"),
                    )
                }
                YieldsFault::Outside { var } => {
                    say!(
                        f,
                        by.var(binder),
                        " would yield ",
                        by.var(var),
                        ", which reads none of the binder's indices"
                    )?;
                    tail.recourse(
                        f,
                        sentence!(
                            "yield a variable that reads the binder's index, or read ",
                            by.var(var),
                            " outside the binder"
                        ),
                    )
                }
            },
            Self::Index { var, fault } => {
                match fault {
                    IndexFault::CountNotCount { found } => say!(
                        f,
                        by.var(var),
                        format_args!(
                            " is an index, and its count is {} {found}: an index ranges over \
                         a whole number of values",
                            found.article()
                        )
                    )?,
                    IndexFault::AfterNoIndex => say!(
                        f,
                        by.var(var),
                        " is declared after a variable that is no other index, and a \
                         binder's further index comes after one of its indices"
                    )?,
                    IndexFault::AfterTaken { taken } => say!(
                        f,
                        by.var(var),
                        " is declared after an index that ",
                        by.var(taken),
                        " already comes after, and a binder's indices are one sequence"
                    )?,
                }
                tail.recourse(
                    f,
                    format_args!(
                        "give it a count expression, and declare it as a new binder's index, \
                         or after the last index of a binder"
                    ),
                )
            }
            Self::FreshUnreadable { var, kind } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is a {kind} in an edit's fresh table, and a fresh entry is a scalar \
                         a formula reads"
                    )
                )?;
                tail.recourse(f, format_args!("declare it as a variable of its own first"))
            }
            Self::TextIdsRefused { var, fault } => {
                say!(f, by.var(var), format_args!(" is not written: {fault}"))?;
                tail.recourse(
                    f,
                    format_args!(
                        "give each character the identity that it has in the text now, or none \
                         for a new one, or give no identities, which keeps those of the \
                         beginning and the end that the two strings share"
                    ),
                )
            }
            Self::SourceRead { var, fault } => {
                match fault {
                    SourceFault::Unresolved { read } => say!(
                        f,
                        by.var(var),
                        " is a source reading ",
                        by.operand(read),
                        ", which the document does not hold"
                    )?,
                    SourceFault::WrittenInPlace => say!(
                        f,
                        by.var(var),
                        " is a source whose read is written in place, which only a seat \
                         writes"
                    )?,
                    SourceFault::Kind { found } => say!(
                        f,
                        by.var(var),
                        format_args!(
                            " is a source reading {} {found}, and a source reads one body",
                            crate::sentence::article(&found.to_string())
                        )
                    )?,
                    SourceFault::IndexRank { found, rank } => say!(
                        f,
                        by.var(var),
                        format_args!(
                            " is a source reading a member by {found} {}, where its \
                         family has {rank}, and a member is read at its family's rank",
                            if *found == 1 { "index" } else { "indices" }
                        )
                    )?,
                    SourceFault::IndexNotCount { k, found } => say!(
                        f,
                        by.var(var),
                        format_args!(
                            " is a source reading a member at index {} that is {} {found}, \
                         and an index is a count",
                            k + 1,
                            found.article()
                        )
                    )?,
                }
                tail.recourse(
                    f,
                    format_args!("define it as a read of a body, by its node, port or variable"),
                )
            }
            Self::PlacementReadsNoSource { node, read } => {
                say!(
                    f,
                    by.mention(node),
                    " reads ",
                    by.var(read),
                    " as its source directly, and a placement reads its body \
                     through a source"
                )?;
                tail.recourse(
                    f,
                    format_args!("read a source of it, or write one in place at the source slot"),
                )
            }
            Self::VarKindFixed { var, kind, offered } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is of kind {kind} and the definition offered is of kind {offered}, \
                     and a variable's kind is fixed when it is declared"
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "offer a definition of kind {kind}, or declare a new variable of kind \
                         {offered}"
                    ),
                )
            }
            Self::VarCountHasNoUnit { var } => {
                say!(
                    f,
                    by.var(var),
                    " is a count, and a count is an integer rather than a \
                     quantity, so it has no display unit to change"
                )?;
                tail.recourse(
                    f,
                    format_args!("{COUNT_HAS_NO_FIELD}, which carries a unit"),
                )
            }
            Self::VarCountHasNoDistribution { var } => {
                say!(
                    f,
                    by.var(var),
                    " is a count, and a count is a structural parameter that \
                     is fixed under any error analysis, so it has no distribution to change"
                )?;
                tail.recourse(
                    f,
                    format_args!("{COUNT_HAS_NO_FIELD}, which carries a distribution"),
                )
            }
            Self::VarUnitMismatch {
                var,
                unit,
                declared,
            } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is declared {declared} but the display unit offered \
                     measures {unit}"
                    )
                )?;
                tail.recourse(f, format_args!("offer a unit that measures {declared}"))
            }
            Self::VarValueKindMismatch {
                var,
                declared,
                offered,
            } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        " is declared {declared} but the value edit offered a \
                     {offered}, and a variable's kind is fixed when it is declared"
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!(
                        "offer a value of the declared kind, or declare a new variable of the \
                         other"
                    ),
                )
            }
            Self::PathOffTree { node, slot, path } => {
                let steps: Vec<String> = path.iter().map(u8::to_string).collect();
                say!(
                    f,
                    format_args!("the expression path [{}] in ", steps.join(", ")),
                    by.mention(node),
                    format_args!("'s {} slot runs off the tree", by.slot(node.id(), *slot))
                )?;
                tail.recourse(
                    f,
                    format_args!("address a subexpression the slot's expression holds"),
                )
            }
            Self::Dimension(e) => {
                write!(f, "{e}")?;
                tail.recourse(
                    f,
                    format_args!("splice in an expression whose dimension fits its place"),
                )
            }
            Self::NameStepNeverMinted { name, step } => {
                say!(
                    f,
                    Said(&name, by),
                    " spells ",
                    crate::ByTag::Step(*step),
                    ", which this document never minted (its mint log does not hold it)"
                )?;
                tail.recourse(
                    f,
                    format_args!("name a piece of a step this document minted"),
                )
            }
            Self::DeclareNamesMissingNode { name } => {
                say!(
                    f,
                    "the declaration names ",
                    Said(&name, by),
                    ", which refers to a node that is not live"
                )?;
                tail.recourse(f, format_args!("{NAME_A_HELD_ENTITY}"))
            }
            Self::ReadSiteMissingNode { at } => {
                say!(
                    f,
                    "the reference is read at ",
                    by.mention(at),
                    ", which is not live"
                )?;
                tail.recourse(f, format_args!("read it at {HELD_NODE}"))
            }
            Self::NonFiniteVar { var, field } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(
                        "'s {field} is not finite — the value and every \
                     distribution offset must be a number"
                    )
                )?;
                tail.recourse(f, format_args!("give each of them a finite value"))
            }
            // A non-finite offset never arrives here: the edit door
            // routes it to `NonFiniteVar` (`distribution_fault_error`).
            Self::InvalidDistribution { var, fault } => {
                say!(
                    f,
                    by.var(var),
                    format_args!(" has an invalid distribution: {fault}")
                )?;
                match fault {
                    DistributionFault::NonFinite { .. } => {
                        tail.ending(f, geom_core::KERNEL_DEFECT_ENDING)
                    }
                    DistributionFault::SigmaNotPositive { .. } => {
                        tail.recourse(f, format_args!("give it a sigma above zero"))
                    }
                    DistributionFault::NominalOutsideSupport { .. } => tail.recourse(
                        f,
                        format_args!(
                            "give lo and hi as offsets from the value, lo at or below zero and \
                             hi at or above it"
                        ),
                    ),
                }
            }
            Self::RebindTargetMissingNode { name } => {
                say!(
                    f,
                    "the rebind target (",
                    Said(&name, by),
                    ") refers to a node that is not live"
                )?;
                tail.recourse(f, format_args!("rebind to a name of {HELD_NODE}"))
            }
            Self::RebindUnknownName { name } => {
                say!(
                    f,
                    "the rebind source (",
                    Said(&name, by),
                    ") was never minted by this document"
                )?;
                tail.recourse(f, format_args!("rebind a name this document minted"))
            }
            Self::RebindKindMismatch { from, to } => {
                write!(
                    f,
                    "a rebind cannot cross entity kinds ({} to {})",
                    from.noun(),
                    to.noun(),
                )?;
                tail.recourse(f, format_args!("rebind it to another {} name", from.noun()))
            }
            Self::RebindIdentity { name } => {
                say!(
                    f,
                    "rebinding ",
                    Said(&name, by),
                    " to itself would change nothing"
                )?;
                tail.recourse(f, format_args!("rebind it to a different name"))
            }
            Self::RebindNoReferences { name } => {
                say!(
                    f,
                    "no document site references ",
                    Said(&name, by),
                    ", so there is nothing to repair"
                )?;
                tail.recourse(f, format_args!("rebind a name the document references"))
            }
            Self::TakeOverRepeatsCopy { node } => {
                say!(f, by.mention(node), " is given twice to the takeover")?;
                tail.recourse(f, format_args!("give each copy once"))
            }
            Self::TakeOverNotASource { var } => {
                say!(
                    f,
                    by.var(var),
                    " is no source, and a takeover redefines the sources placements read"
                )?;
                tail.recourse(f, format_args!("hand it the source a placement reads"))
            }
            Self::TakeOverSharedSource {
                copy,
                source,
                other,
            } => {
                say!(
                    f,
                    by.mention(copy),
                    " reads its body through ",
                    by.var(source),
                    sentence!(
                        sentence!(
                            ", which ",
                            by.mention(other),
                            " reads too, so \
                     redefining it would re-point "
                        ),
                        by.mention(other),
                        " unasked"
                    )
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        sentence!("name every copy reading ", by.var(source), ", or redefine "),
                        by.var(source),
                        " itself"
                    ),
                )
            }
            Self::SourceReaderRefused { source, reader } => {
                say!(
                    f,
                    "redefining ",
                    by.var(source),
                    sentence!(
                        " so would leave what reads it holding what no \
                     document holds: ",
                        Said(&reader, by)
                    )
                )?;
                tail.recourse(
                    f,
                    sentence!(
                        "redefine ",
                        by.var(source),
                        " as a read of what its readers read, or change \
                         the readers first"
                    ),
                )
            }
            Self::NameUnresolvedInEvaluation { name } => {
                say!(
                    f,
                    Said(&name, by),
                    " does not resolve in the supplied evaluation — recording the \
                     reference would strand it"
                )?;
                tail.recourse(f, format_args!("name an entity the evaluation holds"))
            }
            Self::EvaluationOfAnotherDocument { expected, found } => {
                write!(
                    f,
                    "the supplied evaluation is of document {found}, not of document \
                     {expected} — its names would be checked against another document's \
                     tables"
                )?;
                tail.recourse(
                    f,
                    format_args!("evaluate this document and supply that evaluation"),
                )
            }
            Self::CountOutdated { assertion } => {
                say!(
                    f,
                    by.mention(assertion),
                    " counts this body, and was written or changed since the checks ran"
                )?;
                tail.recourse(f, format_args!("run the checks again"))
            }
            Self::RebindAppearanceCollision { name, kind } => {
                say!(
                    f,
                    format_args!("the rebind would land two {} attributes on ", kind.noun()),
                    Said(&name, by)
                )?;
                tail.recourse(f, format_args!("{CLEAR_ONE_FIRST}"))
            }
            Self::AppearanceWrongKind { name } => {
                say!(
                    f,
                    "appearance attaches to faces and bodies only (refused for ",
                    Said(&name, by),
                    ")"
                )?;
                tail.recourse(f, format_args!("set it on a face or a body"))
            }
            Self::AppearanceNamesMissingNode { name } => {
                say!(
                    f,
                    "the appearance target (",
                    Said(&name, by),
                    ") refers to a node that is not live"
                )?;
                tail.recourse(f, format_args!("{NAME_A_HELD_ENTITY}"))
            }
            Self::AppearanceBodyNotARead { name, body } => {
                say!(
                    f,
                    "the appearance target (",
                    Said(&name, by),
                    ") is read in ",
                    by.var(body),
                    ", which no live operation \
                     defines as an output"
                )?;
                tail.recourse(
                    f,
                    format_args!("read it in the output of the operation that holds the body"),
                )
            }
            Self::AppearanceNotSet { name, kind } => {
                say!(
                    f,
                    format_args!("no {} attribute is set on ", kind.noun()),
                    Said(&name, by)
                )?;
                tail.recourse(f, format_args!("clear only an attribute the name carries"))
            }
            Self::InvalidTolerance { value, k } => {
                use geom_core::tolerance::{EpsFloor, eps_min};
                let floor = EpsFloor { k: *k };
                write!(f, "tolerance {value:e} is not admissible: {floor}")?;
                tail.recourse(
                    f,
                    format_args!(
                        "keep the tolerance the document records, or offer a length in metres of \
                         at least {:.2e}",
                        eps_min(floor.k)
                    ),
                )
            }
            Self::MetaUnversioned { name, key, error } => {
                say!(
                    f,
                    format_args!("metadata {key:?} on "),
                    Said(&name, by),
                    format_args!(
                        " does not carry an integer \"v\" version \
                     field: {error}"
                    )
                )?;
                tail.recourse(f, format_args!("store a map with an integer \"v\" entry"))
            }
            Self::MetaNonFinite { name, key, path } => {
                say!(
                    f,
                    format_args!("metadata {key:?} on "),
                    Said(&name, by),
                    format_args!(" carries a non-finite float at {path}")
                )?;
                tail.recourse(f, format_args!("store a finite number there"))
            }
            Self::MetaNotSet { name, key } => {
                say!(
                    f,
                    format_args!("no metadata {key:?} is set on "),
                    Said(&name, by)
                )?;
                tail.recourse(f, format_args!("clear only a key the name carries"))
            }
            Self::RebindMetadataCollision { name, key } => {
                say!(
                    f,
                    format_args!("the rebind would land two values under metadata {key:?} on "),
                    Said(&name, by)
                )?;
                tail.recourse(f, format_args!("{CLEAR_ONE_FIRST}"))
            }
            Self::WorldIsUndeletable { node } => {
                say!(
                    f,
                    by.mention(node),
                    " is the world, which every document holds from its creation"
                )?;
                tail.recourse(
                    f,
                    format_args!("relate copies to the world; it is not deleted or written"),
                )
            }
            Self::ProductRead { read, fault } => {
                say!(f, by.operand(read), " is no product: ", Said(&fault, by))?;
                tail.recourse(f, format_args!("set the product to a body in the world"))
            }
            Self::SpaceMismatch { node, a, b } => {
                say!(
                    f,
                    by.mention(node),
                    " would read ",
                    Said(&a, by),
                    sentence!(
                        " and ",
                        Said(&b, by),
                        format_args!(
                            ", and {}",
                            crate::sentence::ONLY_A_PLACEMENT_RELATES_TWO_SPACES
                        )
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!("{}", crate::sentence::place_into_one_space("read only")),
                )
            }
            Self::ConstraintOnNonPlacement { node } => {
                say!(
                    f,
                    by.mention(node),
                    " is no placement, so it holds no constraint"
                )?;
                tail.recourse(
                    f,
                    format_args!("aim the edit at a placement or an instance"),
                )
            }
            Self::UnknownConstraint { node, constraint } => {
                say!(
                    f,
                    by.mention(node),
                    format_args!(" holds no constraint {constraint}")
                )?;
                tail.recourse(f, format_args!("name a constraint the placement holds"))
            }
            Self::PlacementAxis { error } => {
                say!(
                    f,
                    "the placement frame's rotation axis is unusable: ",
                    Said(&error, by)
                )?;
                tail.recourse(
                    f,
                    format_args!("give the rotation axis a direction of nonzero length"),
                )
            }
            Self::MateRefused { node, fault, held } => {
                let said = crate::spoken::Said(
                    &**fault,
                    crate::spoken::Speaker::held(held).about(node.id()),
                );
                if matches!(
                    **fault,
                    crate::mate::MateFault::Overconstrained { .. }
                        | crate::mate::MateFault::Unpinned { .. }
                ) {
                    say!(
                        f,
                        "the constraint is refused at ",
                        by.mention(node),
                        "'s door: ",
                        said
                    )
                } else {
                    say!(
                        f,
                        by.mention(node),
                        " is refused by the solve on its own datum: ",
                        said
                    )
                }
            }
            Self::UpdateOnNonInstance { node } => {
                say!(
                    f,
                    by.mention(node),
                    " does not instantiate a part, so it has no pinned version to update"
                )?;
                tail.recourse(
                    f,
                    format_args!("aim the update at a node that instantiates a part"),
                )
            }
            Self::PinUnchanged { node, pin } => {
                say!(
                    f,
                    by.mention(node),
                    format_args!(
                        " already pins {pin}, so this update would record no version move"
                    )
                )?;
                tail.recourse(
                    f,
                    format_args!("offer a version other than the one it pins"),
                )
            }
            Self::LabelUnchanged { node } => {
                match node.label() {
                    Some(_) => say!(f, by.mention(node), " already has that label")?,
                    None => say!(f, by.mention(node), " has no label to clear")?,
                }
                tail.recourse(f, format_args!("offer a label other than the one it has"))
            }
            Self::BoundShape {
                node,
                fault: BoundShapeFault::NotAnAssertion,
            } => {
                say!(
                    f,
                    by.mention(node),
                    " is no assertion, so it bounds nothing"
                )?;
                tail.recourse(f, format_args!("aim the bound's shape at an assertion"))
            }
            Self::BoundShape {
                node,
                fault: BoundShapeFault::BandOverValue,
            } => {
                say!(
                    f,
                    by.mention(node),
                    " bounds one value, and only a clearance's bounds make a band"
                )?;
                tail.recourse(f, format_args!("bound it at least, at most or exactly"))
            }
            Self::BoundShape {
                node,
                fault: BoundShapeFault::OneShape,
            } => {
                say!(
                    f,
                    by.mention(node),
                    " claims a release or a least draft, which has no choice of bound"
                )?;
                tail.recourse(
                    f,
                    format_args!("aim the bound's shape at a claim about a value or a clearance"),
                )
            }
            Self::BoundShape {
                node,
                fault: BoundShapeFault::Unchanged { shape },
            } => {
                say!(f, by.mention(node), "'s bound is already ", shape.words())?;
                tail.recourse(f, format_args!("choose a shape it does not have"))
            }
            Self::SeatUnread { node } => {
                say!(
                    f,
                    by.mention(node),
                    "'s copy reads no seat on its mates where it stands, so the gesture has no \
                     orientation to write"
                )?;
                tail.recourse(f, format_args!("write the mate's orientation"))
            }
        }
    }
}

impl core::error::Error for EditError {}

/// The way through a count's unit or distribution: a kind is fixed,
/// so the quantity is a new variable.
const COUNT_HAS_NO_FIELD: &str = "declare a continuous variable in its place";

/// The recourse of a variable reference whose dimension disagrees with
/// the variable's kind. The kind is fixed (VR3), so the reference is
/// the side that can move.
struct ParamDimensionRecourse(VarKind);

impl core::fmt::Display for ParamDimensionRecourse {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let referenced = self.0;
        write!(f, "reference a variable declared {referenced}")
    }
}

/// What an accepted edit did (spec D6: structural edits are FLAGGED
/// in the returned record; the record also returns the minted id —
/// without it a caller could never reference an inserted node).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRecord {
    /// The id an `InsertNode` minted, `None` otherwise.
    pub minted: Option<RecipeNodeId>,
    /// The constraint ids an edit minted: an `AddConstraint`'s one, or
    /// an `InsertNode`'s for each constraint its placement holds, in
    /// bundle order; empty otherwise.
    pub minted_constraints: Vec<crate::node::ConstraintId>,
    /// The variable a `DeclareVar` minted, `None` otherwise.
    pub minted_var: Option<VarId>,
    /// The variables the edit's fresh table minted, entry by entry
    /// ([`DocEdit::InsertNode`]'s `fresh`); empty for an edit with none.
    pub fresh: Vec<VarId>,
    /// The variables an `InsertNode`'s node defines, one per port of
    /// its signature in port order ([`crate::Node::outputs`]); empty
    /// for any other edit.
    pub outputs: Vec<VarId>,
    /// Whether the edit was STRUCTURAL (spec D3/D6): it can change
    /// the result's combinatorial shape — insert/delete, a
    /// Count-slot expression edit, an edit of a Count variable, or an edit
    /// of recipe payload no slot carries (a member list, a profile
    /// program, among others; the edit's own arm in `apply` says which).
    /// Continuous edits (`SetParam`, continuous-slot `SetExpression`,
    /// an edit of a continuous variable) leave recipe structure fixed.
    pub structural: bool,
}

/// One act of **automatic maintenance** an accepted edit performed:
/// bookkeeping the edit forced, or a consequence it left behind, that
/// the caller never asked for by name.
///
/// Every act rides the accepted edit rather than being a second edit
/// of its own — the A10 root-list precedent, verbatim: maintenance is
/// deterministic from the edit, so a replay reproduces it and undo
/// (keeping the prior document value) restores it exactly. What the
/// record adds is VISIBILITY, at the door where the consequence
/// happened rather than at the next evaluation.
#[derive(Debug, Clone, PartialEq)]
pub enum Maintenance {
    /// **A payload name this edit stranded** (DM7): `node` survives
    /// and carries `name`, whose referent the edit removed — the node
    /// that minted it ([`DocEdit::DeleteNode`]), or the profile step
    /// it named a piece of ([`DocEdit::SetProgram`], for a name on a
    /// step the reshaping did not keep, or on a kept step's piece it
    /// stopped drawing).
    ///
    /// Either way the name still says exactly what it always said.
    /// After a delete what is gone is the node that minted it, so
    /// evaluation answers [`crate::resolve::ResolveError::NodeGone`] —
    /// rung 1 of the N5 ladder. After a reshaping what is gone is the
    /// piece: a dropped step's id is never minted again, and a kept
    /// step's piece reported here is one the new program does not
    /// draw, so evaluation answers
    /// [`crate::resolve::ResolveError::Vanished`], rung 3. Either way
    /// the name resolves to nothing and [`DocEdit::Rebind`] is the
    /// repair, from the spelling this row carries. A name is not a
    /// DAG edge (the D3 carve-out), so both edits are legal: this row
    /// is what the door owes instead of a refusal.
    ///
    /// The deleted minting node is `name.node` and is not repeated as
    /// a field of its own: a second copy is a disagreement waiting to
    /// happen.
    Strand {
        /// The surviving node whose payload carries the name.
        node: SpokenNode,
        /// The name it carries: its minting node is the one a delete
        /// removed, or its locator names a step a reshaping dropped or
        /// a kept step's piece it stopped drawing.
        name: SpokenName,
        /// Which of those the edit took.
        took: Took,
    },
    /// **A selection's name this edit stranded** (DM7): the selection
    /// `var` survives and names `name`, whose referent the edit removed,
    /// as [`Self::Strand`] says of a payload name. Every reader of the
    /// selection refuses at evaluation with the selection's N5
    /// refusal, and [`DocEdit::Rebind`] is the repair.
    StrandedSelection {
        /// The surviving selection that names it.
        var: SpokenVar,
        /// The nodes that read it, in document order: an unnamed
        /// selection has one, and is spoken by it (VR2).
        readers: Vec<SpokenNode>,
        /// The name.
        name: SpokenName,
        /// What the edit took.
        took: Took,
    },
    /// **An appearance attachment this edit stranded** (DM7): the
    /// document's appearance store holds an attribute under `name`,
    /// whose referent the edit removed — the minting node, or the
    /// profile segment.
    ///
    /// The second carrier, and it carries no node: an attachment is
    /// keyed by a [`StableName`] in the store rather than held in a
    /// node's payload, so there is no surviving carrier to name and
    /// this is an arm of its own rather than a [`Self::Strand`] with
    /// a sentinel. Everything else is the payload strand's:
    /// [`DocEdit::SetAppearance`] gives the key N5's dangling
    /// semantics, evaluation answers
    /// [`crate::appearance::AppearanceLoss`], and [`DocEdit::Rebind`]
    /// is the repair — [`DocEdit::ClearAppearance`] is the other one,
    /// and deliberately does not require a live node.
    ///
    /// The attachment itself is untouched: DM7 reports, it never
    /// repairs.
    StrandedAppearance {
        /// The body read the key reads its name in (NAMES N1): a delete
        /// of the operation defining it strands the key too.
        body: SpokenVar,
        /// The key the store holds the attachment under: its `node` is
        /// the id a delete removed, or its locator names a step a
        /// reshaping dropped or a kept step's piece it stopped drawing.
        name: SpokenName,
        /// Which of those the edit took.
        took: Took,
    },
    /// **A revolve or a screw this edit left without its axis**: `node` turns about
    /// the line along `piece`, and the edit dropped the piece's step or
    /// deleted the profile holding it. The line is never pointed at
    /// another piece: evaluation refuses `node` as
    /// [`crate::NodeErrorKind::AxisPiece`] until an edit names its axis
    /// again.
    StrandedAxis {
        /// The surviving revolve or screw.
        node: SpokenNode,
        /// The profile that held the piece's step, spoken from the
        /// document the edit entered.
        of: SpokenNode,
        /// The piece.
        piece: crate::DrawnPiece,
    },
    /// **A loft this edit left with a strut that ends nowhere on one of
    /// its sections**: `node`'s match ends the strut at `piece`, and the
    /// edit dropped the piece's step, deleted the profile holding it, or
    /// kept the step and left it drawing no such piece. The end is never pointed at another piece: evaluation refuses
    /// `node` as [`crate::NodeErrorKind::LoftStrut`] until an edit writes
    /// the match again ([`DocEdit::SetLoftSections`]).
    StrandedStrut {
        /// The surviving loft.
        node: SpokenNode,
        /// The strut's place in the match's list.
        strut: usize,
        /// The section it ends on, in skin order.
        section: usize,
        /// The profile that drew the piece, spoken from the document the
        /// edit entered.
        of: SpokenNode,
        /// The piece.
        piece: crate::DrawnPiece,
    },
    /// **An operand this edit stranded** (D10; DM7 generalised from
    /// names to reads): `node` survives and its `slot` reads `var`, an
    /// output of the operation the edit deleted. The read keeps its id
    /// and is never re-pointed: evaluation refuses `node` as
    /// [`crate::NodeErrorKind::UnresolvedRead`] until an edit names a
    /// new read for the slot ([`DocEdit::SetParam`],
    /// [`DocEdit::SetMembers`]) or deletes `node`.
    StrandedRead {
        /// The surviving reader.
        node: SpokenNode,
        /// The operand that reads the removed output.
        slot: crate::OperandSlot,
        /// The output it reads, spoken from the document the edit
        /// entered.
        var: SpokenVar,
    },
    /// **A node this edit left reading two spaces** (D10
    /// `[placement.spaces]`): `node` survives, and the edit — a
    /// re-target of a placement, or a re-point that moved a body into
    /// another space — left its reads in two. It is admitted, as
    /// deleting a variable is, and never re-pointed: evaluation refuses
    /// `node` as [`crate::NodeErrorKind::SpaceMismatch`] until an edit
    /// puts its reads back in one space.
    StrandedSpace {
        /// The surviving reader.
        node: SpokenNode,
        /// One space it reads.
        a: crate::spoken::SpokenSpace,
        /// Another.
        b: crate::spoken::SpokenSpace,
    },
    /// **The product's body this edit moved out of the world** (D10
    /// `[operations]`): the slot reads `read`, which a re-target of its
    /// copy put in `space`. It is admitted, as a re-target leaving reads
    /// in two spaces is, and the gather refuses the slot
    /// ([`crate::ProductError::ProductOutsideWorld`]) until an edit puts
    /// the body back in the world or the slot reads another.
    ProductOutsideWorld {
        /// The body the slot reads.
        read: SpokenVar,
        /// The space it is in now.
        space: crate::spoken::SpokenSpace,
    },
    /// **A value this edit dropped from a bundle written whole**
    /// ([`DocEdit::AddConstraint`], [`DocEdit::RemoveConstraint`]): its
    /// freedom is one the bundle's new mates fix, or a turn the chain
    /// already makes. `by` keeps its id and, if named, its value; the
    /// copy no longer reads it there.
    ValueDropped {
        /// The placement whose bundle held it.
        placement: SpokenNode,
        /// The freedom it set.
        coord: crate::mate::Coord,
        /// The variable it read, spoken from the document the edit
        /// entered.
        by: SpokenVar,
    },
    /// **A value a gesture measured again** ([`Recording::constrain`]):
    /// a number the bundle held, read through a chart the gesture
    /// changed, written instead the number its freedom reads where the
    /// copy stands seated ([`crate::mate::seat::Seat::read`]). `by`
    /// keeps its id and, if named, its value; the copy no longer reads
    /// it there.
    ValueRemeasured {
        /// The placement whose bundle held it.
        placement: SpokenNode,
        /// The freedom it set.
        coord: crate::mate::Coord,
        /// The variable it read, spoken from the document the edit
        /// entered.
        by: SpokenVar,
    },
    /// **An anonymous variable this edit removed** (VR7): the edit
    /// detached the one expression reading it, and a variable with no
    /// name goes with its reader. The mint log keeps its id, so it is
    /// never minted again.
    AnonymousVarRemoved {
        /// The variable, spoken from the document the edit entered.
        var: SpokenVar,
        /// The tolerance it carried, which went with it: an analysis
        /// axis the document no longer has (VR8). `None` for one that
        /// carried none, whose retirement loses nothing a reader of
        /// the document is shown ([`Maintenance::is_silent_retirement`]).
        distribution: Option<Distribution>,
    },
    /// **A sketched number this edit removed with its profile**: it is
    /// drawn in that profile and in nothing else. One with a name, or
    /// that something else still reads: whatever reads it is left
    /// unresolved. One with neither goes with its reader
    /// ([`Self::AnonymousVarRemoved`]).
    SketchedNumberRemoved {
        /// The number, spoken from the document the edit entered.
        var: SpokenVar,
        /// The profile it was sketched in, spoken from the document the
        /// edit entered.
        profile: SpokenNode,
    },
    /// **The tolerance that this edit took from a variable that stands**:
    /// sketching a number ([`DocEdit::Sketch`]) drops the one it carried,
    /// since only a free variable has one (VR3). An analysis axis that the
    /// document no longer has (VR8).
    ToleranceDropped {
        /// The variable, spoken from the document the edit entered.
        var: SpokenVar,
        /// The tolerance it carried.
        distribution: Distribution,
    },
    /// **A yield this edit removed from its binder** (D10
    /// `[repetition]`): the edit removed the variable (its node was
    /// deleted, or the variable itself), or a refactoring carried it
    /// where it reads none of its binder's indices (its reads of them
    /// stayed behind), so the binder yields it no more. Its readers
    /// outside the binder say so where they read it.
    YieldRemoved {
        /// The binder, by its first index, spoken from the document the
        /// edit entered.
        binder: SpokenVar,
        /// The yield that went, spoken from the document the edit
        /// entered.
        var: SpokenVar,
    },
    /// **An end of a clearance's band that read named variables, which
    /// this edit dropped** ([`DocEdit::SetBoundShape`]): the shape it
    /// wrote holds no such end, so the end's formula went. Each variable
    /// keeps its id and value; the assertion no longer reads it there.
    BoundDropped {
        /// The assertion, spoken from the document the edit entered.
        assertion: SpokenNode,
        /// The end that went.
        end: crate::BoundEnd,
        /// The named variables its formula read, spoken from the
        /// document the edit entered, in id order.
        reads: Vec<SpokenVar>,
    },
}

impl Maintenance {
    /// **The name this row reports stranded, with what holds it**, or
    /// `None` for a row about anything else: the one answer to which
    /// rows are a name the document keeps whose referent an edit took
    /// (DM7), one variant of [`NameCarrier`] per arm that is.
    ///
    /// Two rows of one action can answer the same carrier and name — a
    /// re-point that takes the minting node out of reach and a delete
    /// of that node each report it — so a caller counting the names an
    /// action stranded counts the distinct answers.
    pub fn stranded_name(&self) -> Option<NameCarrier<'_>> {
        match self {
            Self::Strand { node, name, .. } => Some(NameCarrier::Payload {
                node: node.id(),
                name: name.name(),
            }),
            Self::StrandedSelection { var, name, .. } => Some(NameCarrier::Select {
                var: var.id(),
                name: name.name(),
            }),
            Self::StrandedAppearance { body, name, .. } => Some(NameCarrier::Store {
                body: body.id(),
                name: name.name(),
            }),
            Self::StrandedRead { .. }
            | Self::StrandedAxis { .. }
            | Self::StrandedStrut { .. }
            | Self::StrandedSpace { .. }
            | Self::ProductOutsideWorld { .. }
            | Self::ValueDropped { .. }
            | Self::ValueRemeasured { .. }
            | Self::AnonymousVarRemoved { .. }
            | Self::SketchedNumberRemoved { .. }
            | Self::ToleranceDropped { .. }
            | Self::YieldRemoved { .. }
            | Self::BoundDropped { .. } => None,
        }
    }

    /// **A retirement nothing a reader of the document is shown went
    /// with**: an anonymous variable that carried no tolerance. Its
    /// removal is what rewriting or deleting the slot it was written at
    /// means — a typed value retires one on almost every edit — so a
    /// surface that tells the person what an edit cost leaves it out.
    /// One that carried a tolerance is not silent: the analysis axis it
    /// was went with it.
    pub fn is_silent_retirement(&self) -> bool {
        matches!(
            self,
            Self::AnonymousVarRemoved {
                distribution: None,
                ..
            }
        )
    }

    /// **The [`Self::ValueDropped`] rows among `rows`, said once per
    /// placement**: one sentence naming the placement, each freedom a
    /// dropped value was written on, in the order the rows came, and
    /// each named variable a dropped value read. It says what the rows
    /// establish and no cause: a value goes when the bundle written
    /// whole keeps no place for it, whether a new mate fixed its freedom,
    /// a turn chain was written in another form, or a mate was removed.
    /// Nor does it say a named variable is read no more, since a kept
    /// value of the same bundle may still read it. A variable with no
    /// name is not said: its id means nothing to a reader, and it goes
    /// with its reader ([`Self::AnonymousVarRemoved`]). The rows themselves are
    /// unchanged; this is the wording for a surface that tells a person
    /// what one edit cost, where one line per freedom says one thing
    /// several times.
    pub fn values_dropped(rows: &[Self]) -> impl Iterator<Item = impl Say + '_> {
        let mut said: Vec<ValuesDropped<'_>> = Vec::new();
        for row in rows {
            if let Self::ValueDropped {
                placement,
                coord,
                by,
            } = row
            {
                match said.iter_mut().find(|s| s.placement == placement) {
                    Some(s) => s.freedoms.push((*coord, by)),
                    None => said.push(ValuesDropped {
                        placement,
                        freedoms: vec![(*coord, by)],
                    }),
                }
            }
        }
        said.into_iter()
    }
}

/// [`Maintenance::values_dropped`]'s sentence for one placement.
struct ValuesDropped<'a> {
    placement: &'a SpokenNode,
    freedoms: Vec<(crate::mate::Coord, &'a SpokenVar)>,
}

impl crate::Say for ValuesDropped<'_> {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        fn joined<T: core::fmt::Display>(
            f: &mut crate::Sentence,
            items: &[T],
        ) -> core::fmt::Result {
            for (i, item) in items.iter().enumerate() {
                match i {
                    0 => {}
                    i if i + 1 == items.len() => f.write_str(" and ")?,
                    _ => f.write_str(", ")?,
                }
                write!(f, "{item}")?;
            }
            Ok(())
        }
        let Self {
            placement,
            freedoms,
        } = self;
        // A turn chain can drop two links about one axis: each freedom
        // is said once.
        let mut coords: Vec<&str> = Vec::new();
        for (coord, _) in freedoms {
            if !coords.contains(&coord.name()) {
                coords.push(coord.name());
            }
        }
        let mut named: Vec<&crate::doc::VarName> = Vec::new();
        for name in freedoms.iter().filter_map(|(_, by)| by.name()) {
            if !named.contains(&name) {
                named.push(name);
            }
        }
        let values = match coords.len() {
            1 => "value",
            _ => "values",
        };
        say!(
            f,
            by.mention(placement),
            format_args!("'s placement was written again without the {values} on its ")
        )?;
        joined(f, &coords)?;
        if !named.is_empty() {
            f.write_str(", which read ")?;
            joined(f, &named)?;
        }
        Ok(())
    }
}

/// **What an edit took from a name it stranded** ([`Maintenance::Strand`],
/// [`Maintenance::StrandedAppearance`]), said in the row: the node that
/// minted it (a delete), a profile step it names (a reshaping that
/// dropped the step), or a piece, a run or a corner of kept steps a
/// reshaping stopped drawing. Ordered as a reshaping ranks what it
/// took from one name: a piece over its run, a run over its corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Took {
    /// The node that minted the name was deleted.
    Node,
    /// A profile step the name names was dropped.
    Step,
    /// A step the name names was kept and no longer draws its piece.
    Piece,
    /// The pieces the name names were kept and drawn, and the run of
    /// them it names was joined into a longer one or broken.
    Run,
    /// The pieces the name names were kept and drawn, and the corner it
    /// names became a station inside a run.
    Corner,
    /// The step the name names was kept, and another step opens its loop.
    Region,
    /// A read was re-pointed, and the node that minted the name is no
    /// longer upstream of the node that carries it.
    Reach,
    /// The operation defining the body read an appearance key reads
    /// its name in was deleted (NAMES N1: the key is the read's).
    Body,
}

impl Took {
    /// **What the edit took from `name`, as a strand row says it**: a
    /// delete says the node it deleted, the name's minter — the name's
    /// words say the node that made its leaf, which a carry through a
    /// Boolean's or a fillet's output is not — and a reshaping says
    /// what it dropped.
    #[must_use]
    pub fn said<'a>(&'a self, name: &'a SpokenName) -> impl crate::Say + 'a {
        struct Said<'a>(&'a Took, &'a SpokenName);
        impl crate::Say for Said<'_> {
            fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
                match self.0 {
                    Took::Node => {
                        say!(
                            f,
                            "deleted ",
                            by.mention(self.1.minter()),
                            ", which minted the name"
                        )
                    }
                    Took::Step => f.write_str("dropped a profile step it names"),
                    Took::Piece => {
                        f.write_str("kept a step it names but no longer draws that piece")
                    }
                    Took::Run => {
                        f.write_str("kept the pieces it names but joined or broke their run")
                    }
                    Took::Corner => f.write_str(
                        "kept the pieces it names but continued one into the other at the \
                         corner it names",
                    ),
                    Took::Region => {
                        f.write_str("kept the step it names but opened its loop with another")
                    }
                    Took::Reach => say!(
                        f,
                        "re-pointed a read past ",
                        by.mention(self.1.minter()),
                        ", which minted the name"
                    ),
                    Took::Body => {
                        f.write_str("deleted the operation defining the body it is read in")
                    }
                }
            }
        }
        Said(self, name)
    }
}

impl crate::Say for Maintenance {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            // The sentence names what was taken as the name's
            // REFERENT ([`Took`]): "the end cap of node 7, which this
            // edit deleted" would read as though the name were deleted,
            // and the name is exactly what survives.
            Self::Strand { node, name, took } => say!(
                f,
                by.mention(node),
                " carries a name for ",
                Said(&name, by),
                sentence!(
                    "; this edit ",
                    Said(&took.said(name), by),
                    ", so the name resolves to nothing \
                 until it is rebound"
                )
            ),
            Self::StrandedAxis { node, of, piece } => say!(
                f,
                by.mention(node),
                format_args!(
                    "'s axis runs along {}, which this edit took from ",
                    crate::names::words::role_np(piece.role)
                ),
                by.mention(of),
                ", so ",
                by.mention(node),
                " refuses until its axis is another line"
            ),
            Self::StrandedStrut {
                node,
                strut,
                section,
                of,
                piece,
            } => say!(
                f,
                by.mention(node),
                format_args!(
                    "'s strut {} ends on section {} at {}, which this edit took from ",
                    geom_core::ordinal(*strut),
                    geom_core::ordinal(*section),
                    crate::names::words::role_np(piece.role)
                ),
                by.mention(of),
                ", so ",
                by.mention(node),
                " refuses until its match is written again"
            ),
            Self::StrandedRead { node, slot, var } => say!(
                f,
                sentence!(
                    by.mention(node),
                    format_args!("'s {slot} {} ", slot.agree("reads", "read"))
                ),
                by.var(var),
                ", which this edit deleted with its operation, so \
                 ",
                by.mention(node),
                format_args!(
                    " refuses until the {slot} {} a live value",
                    slot.agree("reads", "read")
                )
            ),
            Self::StrandedSelection {
                var,
                readers,
                name,
                took,
            } => match (var.name(), readers.as_slice()) {
                (None, [reader]) => say!(
                    f,
                    sentence!(by.mention(reader), " selects "),
                    Said(&name, by),
                    sentence!("; this edit ", Said(&took.said(name), by), ", so "),
                    by.mention(reader),
                    " refuses until the name \
                     is rebound"
                ),
                _ => say!(
                    f,
                    sentence!(by.var(var), " selects "),
                    Said(&name, by),
                    sentence!(
                        "; this edit ",
                        Said(&took.said(name), by),
                        ", so every reader of "
                    ),
                    by.var(var),
                    " refuses until \
                     the name is rebound"
                ),
            },
            // The same sentence with the store where the carrying
            // node was: what a reader has to know is that the paint
            // is still there and what took its referent. A store holds
            // a thing UNDER a key, and the key is a name for the
            // entity `SpokenName`'s Display says.
            Self::StrandedAppearance { body, name, took } => say!(
                f,
                "the appearance store holds an attachment under a name for ",
                Said(&name, by),
                " read in ",
                by.var(body),
                sentence!(
                    "; this \
                 edit ",
                    Said(&took.said(name), by),
                    ", so the name resolves to nothing until it is rebound, re-attached in a \
                 live body or cleared"
                )
            ),
            Self::StrandedSpace { node, a, b } => say!(
                f,
                sentence!(by.mention(node), " reads "),
                Said(&a, by),
                sentence!(
                    " and ",
                    Said(&b, by),
                    ", which this edit left in two spaces, so "
                ),
                by.mention(node),
                " \
                 refuses until its reads are in one space"
            ),
            Self::ProductOutsideWorld { read, space } => say!(
                f,
                "the product reads ",
                by.var(read),
                ", which this edit moved into ",
                Said(&space, by),
                ", so the product \
                 refuses until it reads a body in the world"
            ),
            Self::ValueDropped {
                placement,
                coord,
                by: read,
            } => say!(
                f,
                by.mention(placement),
                format_args!("'s {} read ", coord.name()),
                by.var(read),
                "; the bundle written whole does not leave that \
                 freedom, so this edit dropped the value"
            ),
            Self::ValueRemeasured {
                placement,
                coord,
                by: read,
            } => say!(
                f,
                by.mention(placement),
                format_args!("'s {} read ", coord.name()),
                by.var(read),
                "; the gesture changed the chart it is read through, so it measured the \
                 freedom again where the copy stands"
            ),
            Self::AnonymousVarRemoved { var, distribution } => {
                say!(
                    f,
                    "the edit left nothing reading ",
                    by.var(var),
                    ", which had no name, so it went with \
                     its reader"
                )?;
                if distribution.is_some() {
                    f.write_str(", and the tolerance it carried went with it")?;
                }
                Ok(())
            }
            Self::SketchedNumberRemoved { var, profile } => say!(
                f,
                by.var(var),
                " was sketched in ",
                by.mention(profile),
                ", and this edit deleted it with that profile"
            ),
            Self::ToleranceDropped { var, .. } => say!(
                f,
                by.var(var),
                " is a drawn number now, so the tolerance it carried is gone"
            ),
            Self::YieldRemoved { binder, var } => say!(
                f,
                by.var(binder),
                "'s binder yields ",
                by.var(var),
                " no more: the edit removed it, or carried it where it reads none of the \
                 binder's indices"
            ),
            Self::BoundDropped {
                assertion,
                end,
                reads,
            } => {
                say!(
                    f,
                    by.mention(assertion),
                    format_args!("'s {} bound read ", end.label())
                )?;
                for (i, var) in reads.iter().enumerate() {
                    match i {
                        0 => {}
                        i if i + 1 == reads.len() => f.write_str(" and ")?,
                        _ => f.write_str(", ")?,
                    }
                    say!(f, by.var(var))?;
                }
                f.write_str("; the shape written holds no such end, so this edit dropped the bound")
            }
        }
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for Maintenance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// **DM7's report**: every reference the document still holds whose
/// minting node the `DeleteNode` just removed — one row per stranded
/// name, by carrier.
///
/// The walk is [`Doc::name_carriers`], the document's one enumeration
/// of which of its fields hold a `StableName`, so the clause's two
/// arms are two arms of ONE pass rather than two functions a third
/// carrier would have to be remembered into: a payload name becomes a
/// [`Maintenance::Strand`] naming the node that carries it, a store
/// key becomes a [`Maintenance::StrandedAppearance`], which names no
/// node because the store holds the attachment itself.
///
/// `doc` is the document AFTER the removal, so the payloads walked
/// are exactly the survivors and a name that left with its own
/// carrier is not reported: nothing is stranded when nothing is left
/// to carry it. The appearance store is not pruned by the delete —
/// that is what makes a key STRANDED rather than gone — so the store
/// half reads the same keys either way; it reads `doc` so that the
/// one pass cannot disagree with itself about which nodes are gone.
/// The rows speak their nodes from `before`, the document the door was
/// handed, which still holds the deleted minting node.
///
/// Row order is the enumeration's, which is the order
/// [`Applied::maintenance`] contracts for: payload strands in
/// document order and within one node in [`Node::payload_names`]'
/// order (meaning, for the ordered payloads — a shell's rim, a
/// measure's arguments), then store keys in the store's own
/// `BTreeMap` order, which is `StableName`'s. Nothing is sorted here.
///
/// [`Node::payload_read_sites`] — none of today's payloads has one —
/// are NOT here. A read site is a node id rather than a name: no N5 ladder
/// resolves it and `Rebind` cannot repair it, so a delete that strands
/// one is the evaluation's to refuse, not this door's to report.
///
/// **Cost.** One pass over the document's name carriers per accepted
/// delete, so a cascade of `n` nodes pays `n` passes. That is the
/// price of reporting at the door rather than once at the end, and it
/// is what makes the rows TRUE of the document each step produced;
/// `cascade_delete_order` is a walk of the same shape already, and a
/// caller who wants one number for the whole cascade computes it from
/// the doomed set instead of from these rows. Under the vocabulary as
/// it stands there are no transients to cancel: a payload name points
/// at a producer UPSTREAM of its carrier and a cascade deletes
/// dependents first, so a doomed carrier is always gone before the
/// node it names (`dm7_delete_strands`'s
/// `a_carrier_deleted_with_the_node_it_names_reports_nothing`
/// measures it).
fn stranded_references<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    deleted: RecipeNodeId,
) -> Vec<Maintenance> {
    let goes = selections_going(doc);
    doc.name_carriers()
        .filter(|&carrier| {
            names_node(before, carrier, deleted) || body_went(before, carrier, deleted)
        })
        .filter(|carrier| !matches!(carrier, NameCarrier::Select { var, .. } if goes.contains(var)))
        .map(|carrier| match carrier {
            NameCarrier::Payload { node, name } => Maintenance::Strand {
                node: before.spoken(node),
                name: before.spoken_name(name),
                took: Took::Node,
            },
            NameCarrier::Select { var, name } => Maintenance::StrandedSelection {
                var: before.spoken_var(var),
                readers: selection_readers(before, doc, var),
                name: before.spoken_name(name),
                took: Took::Node,
            },
            NameCarrier::Store { body, name } => Maintenance::StrandedAppearance {
                body: before.spoken_var(body),
                name: before.spoken_name(name),
                took: if names_node(before, carrier, deleted) {
                    Took::Node
                } else {
                    Took::Body
                },
            },
        })
        .collect()
}

/// Whether `carrier`'s name was minted by the node `node` of `doc`: not
/// where the body it is read in is gone, since the delete that took the
/// body reported it.
fn names_node<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    carrier: NameCarrier<'_>,
    node: RecipeNodeId,
) -> bool {
    let name = carrier.name();
    let bodiless = matches!(carrier, NameCarrier::Store { body, .. }
        if doc.read_operation(body).is_none());
    name.node == node && !bodiless
}

/// Whether `carrier` is an appearance key or a selection whose body
/// read the delete of `deleted` took: the operation defining it, in
/// `before`. A name is read in a body, and goes with that body whichever
/// node minted it: a placement's copy keeps its source's names.
fn body_went<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    carrier: NameCarrier<'_>,
    deleted: RecipeNodeId,
) -> bool {
    let body = match carrier {
        NameCarrier::Store { body, .. } => body,
        NameCarrier::Select { var, .. } => match before.selection(var) {
            Some(select) => select.body.read,
            None => return false,
        },
        NameCarrier::Payload { .. } => return false,
    };
    before.operation_of(body) == Some(deleted)
}

/// **A `SetLoftSections`' kept section ids, checked** before anything
/// is lowered, by the rule every door holds minted ids to
/// ([`crate::mint::admit_ids`]): every kept id a section of the loft
/// (`old`), and kept once.
fn check_section_ids(
    node: &SpokenNode,
    old: &[Option<crate::SectionId>],
    kept: impl IntoIterator<Item = crate::SectionId>,
) -> Result<(), EditError> {
    use crate::mint::IdFault;
    use crate::node::SectionIdFault;
    crate::mint::admit_ids(
        kept,
        |section| old.contains(&Some(section)),
        &mut std::collections::BTreeSet::new(),
    )
    .map_err(|fault| EditError::SectionIdsRefused {
        node: node.clone(),
        fault: match fault {
            IdFault::Unknown(section) => SectionIdFault::NotThisLofts { section },
            IdFault::Repeated(section) => SectionIdFault::Repeated { section },
        },
    })
}

/// **The strut ids a `SetLoftSections`' match keeps, checked** as
/// [`check_section_ids`] checks its sections'.
fn check_strut_ids(
    node: &SpokenNode,
    old: &[Option<crate::StrutId>],
    matching: &crate::LoftMatch<Formula>,
) -> Result<(), EditError> {
    use crate::mint::IdFault;
    use crate::node::StrutIdFault;
    crate::mint::admit_ids(
        matching.struts().iter().filter_map(|strut| strut.id),
        |strut| old.contains(&Some(strut)),
        &mut std::collections::BTreeSet::new(),
    )
    .map_err(|fault| EditError::StrutIdsRefused {
        node: node.clone(),
        fault: match fault {
            IdFault::Unknown(strut) => StrutIdFault::NotThisLofts { strut },
            IdFault::Repeated(strut) => StrutIdFault::Repeated { strut },
        },
    })
}

/// **A `SetProgram`'s step ids, checked and minted** — before the
/// program is replayed (`names/README.md`, "N1, the profile pieces"):
/// one list per new loop and one entry per authored step; every kept
/// id a step of the program the node holds, and kept once. Each `None`
/// is minted from the document's mint chain, in loop then step order.
/// Returns the new program's ids and the old steps it does not keep.
fn settle_step_ids(
    node: &SpokenNode,
    old: &[Vec<StepId>],
    new: &[crate::program::LoopEntry],
    ids: &[Vec<Option<StepId>>],
    mint: &mut crate::mint::Mint,
) -> Result<(Vec<Vec<StepId>>, std::collections::BTreeSet<StepId>), EditError> {
    use crate::program::{StepIdFault, program_index};
    let refuse = |fault| EditError::StepIdsRefused {
        node: node.clone(),
        fault,
    };
    if ids.len() != new.len() {
        return Err(refuse(StepIdFault::LoopCount {
            loops: new.len(),
            given: ids.len(),
        }));
    }
    let held: std::collections::BTreeSet<StepId> = old.iter().flatten().copied().collect();
    let mut kept = std::collections::BTreeSet::new();
    for (i, (lp, given)) in new.iter().zip(ids).enumerate() {
        if given.len() != lp.authored_steps() {
            return Err(refuse(StepIdFault::Shape {
                loop_: program_index(i),
                authored: lp.authored_steps(),
                given: given.len(),
            }));
        }
        crate::mint::admit_ids(
            given.iter().flatten().copied(),
            |step| held.contains(&step),
            &mut kept,
        )
        .map_err(|fault| {
            refuse(match fault {
                crate::mint::IdFault::Unknown(step) => StepIdFault::NotThisProfiles { step },
                crate::mint::IdFault::Repeated(step) => StepIdFault::Repeated { step },
            })
        })?;
    }
    let dropped = held.difference(&kept).copied().collect();
    let minted = mint.set_program(node.id(), new, ids);
    Ok((minted, dropped))
}

/// **What a `SetProgram` changed of the partition its node's program
/// draws** (REFERENCES.md DM7): the steps it kept, and the partition
/// the old and the new program's structure each draw at generic
/// values ([`crate::program::ProfilePayload::partition`]), read off each program
/// alone. No value is read, so the same values written by any door
/// report the same.
struct Reshaped {
    kept: std::collections::BTreeSet<StepId>,
    before: crate::program::ProfilePartition,
    after: crate::program::ProfilePartition,
}

impl Reshaped {
    /// **What the reshaping took from `name`**, judged whole: each
    /// referent it spells on kept steps ([`Doc::spells`])
    /// that the old partition holds and the new one does not. A piece
    /// the new structure stops drawing, which another piece took by
    /// construction (N1, "Undrawn pieces vanish rather than alias") or
    /// a `circle_split` count dropped, is [`Took::Piece`]; a run it
    /// joined or broke with every piece still drawn, [`Took::Run`]; a
    /// corner it made a station inside a run, [`Took::Corner`]; a step
    /// that opened its loop and no longer does, [`Took::Region`]. `None`
    /// where it took nothing: what the name denotes is still drawn,
    /// or never was in the old partition.
    fn took(&self, spelled: &crate::names::SpelledIds) -> Option<Took> {
        spelled
            .referents
            .iter()
            .filter(|r| r.steps().iter().all(|s| self.kept.contains(s)))
            .filter(|r| self.before.denotes(r) && !self.after.denotes(r))
            .map(|r| {
                if r.pieces().iter().any(|p| {
                    !self
                        .after
                        .denotes(&crate::names::Referent::Piece(p.clone()))
                }) {
                    Took::Piece
                } else if matches!(r, crate::names::Referent::Wall(_)) {
                    Took::Run
                } else if matches!(r, crate::names::Referent::Region(_)) {
                    Took::Region
                } else {
                    Took::Corner
                }
            })
            .min()
    }
}

/// **The partitions a `SetProgram` from `old` to `new` compares**
/// ([`Reshaped`]), `None` where no name in `doc` spells a piece of a
/// step it keeps ([`Doc::spells`]), so nothing kept can be
/// taken.
fn reshaped<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
    old: &P,
    new: &P,
    dropped: &std::collections::BTreeSet<StepId>,
) -> Result<Option<Reshaped>, EditError> {
    let Some(ids) = old.step_ids() else {
        return Ok(None);
    };
    let kept: std::collections::BTreeSet<StepId> = ids
        .iter()
        .flatten()
        .filter(|s| !dropped.contains(s))
        .copied()
        .collect();
    let named = doc
        .name_carriers()
        .any(|carrier| !doc.spells(carrier.name()).steps().is_disjoint(&kept));
    if !named {
        return Ok(None);
    }
    let refused = |refusal| EditError::ProfileProgramRefused {
        node: doc.spoken(node),
        refusal: Box::new(refusal),
    };
    Ok(Some(Reshaped {
        kept,
        before: old.partition().map_err(refused)?,
        after: new.partition().map_err(refused)?,
    }))
}

/// **The names a `SetProgram` stranded**: every carried name that
/// spells a piece of a step the reshaping dropped
/// ([`Doc::spells`]), or denotes a piece, a run or a
/// corner of kept steps it took ([`Reshaped::took`]) —
/// [`Maintenance::Strand`] on its carrying node,
/// [`Maintenance::StrandedAppearance`] on a store key, in that order.
/// Nothing is rewritten: the name keeps its spelling and resolves
/// `Vanished`. A step id is unique across the document, so which of its
/// nodes minted the name does not enter; a part's step may have the same
/// id, and is not asked about. The rows speak their nodes from
/// `before`, a kept step where `doc` draws it and a dropped one where
/// it sat in `before` ([`crate::SpokenName::steps_respoken`]).
fn stranded_steps<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    dropped: &std::collections::BTreeSet<StepId>,
    reshaped: Option<&Reshaped>,
) -> Vec<Maintenance> {
    if dropped.is_empty() && reshaped.is_none() {
        return Vec::new();
    }
    let mut strands = Vec::new();
    let mut keys = Vec::new();
    let goes = selections_going(doc);
    for carrier in doc.name_carriers() {
        if matches!(carrier, NameCarrier::Select { var, .. } if goes.contains(&var)) {
            continue;
        }
        let spelled = before.spells(carrier.name());
        let took = if !spelled.steps().is_disjoint(dropped) {
            Took::Step
        } else if let Some(took) = reshaped.and_then(|r| r.took(&spelled)) {
            took
        } else {
            continue;
        };
        match carrier {
            NameCarrier::Payload { node, name } => strands.push(Maintenance::Strand {
                node: before.spoken(node),
                name: before.spoken_name(name).steps_respoken(doc),
                took,
            }),
            NameCarrier::Select { var, name } => strands.push(Maintenance::StrandedSelection {
                var: before.spoken_var(var),
                readers: selection_readers(before, doc, var),
                name: before.spoken_name(name).steps_respoken(doc),
                took,
            }),
            NameCarrier::Store { body, name } => {
                keys.push(Maintenance::StrandedAppearance {
                    body: before.spoken_var(body),
                    name: before.spoken_name(name).steps_respoken(doc),
                    took,
                });
            }
        }
    }
    strands.extend(keys);
    strands
}

/// **One appearance record moved onto the key `to`**, attribute by
/// attribute and metadata entry by entry, refusing where `to` already
/// carries the same kind or key: which value survives would be an
/// auto-pick. The store half of [`DocEdit::Rebind`]'s name rewrite,
/// speaking its refusal from `before`, the document the door was handed.
fn move_appearance_record<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    store: &mut crate::appearance::AppearanceMap,
    moved: crate::appearance::AppearanceRecord,
    onto: &crate::appearance::AppearanceKey,
) -> Result<(), EditError> {
    let to = &onto.name;
    let dst = store.entry(onto.clone()).or_default();
    for (kind, attr) in moved.attrs {
        if dst.attrs.contains_key(&kind) {
            return Err(EditError::RebindAppearanceCollision {
                name: before.spoken_name(to),
                kind,
            });
        }
        dst.attrs.insert(kind, attr);
    }
    // The D7 metadata rides the record through the same move, under
    // the same no-auto-pick collision rule.
    for (key, value) in moved.metadata {
        if dst.metadata.contains_key(&key) {
            return Err(EditError::RebindMetadataCollision {
                name: before.spoken_name(to),
                key,
            });
        }
        dst.metadata.insert(key, value);
    }
    Ok(())
}

/// An accepted edit: the NEW document (the input untouched, spec D2)
/// plus the [`EditRecord`].
#[derive(Debug, Clone, PartialEq)]
pub struct Applied<P> {
    /// The new document value.
    pub doc: Doc<P>,
    /// What the edit did.
    pub record: EditRecord,
    /// **What the edit did that the caller did not ask for**: the
    /// references it stranded (DM7) — the payload names, then the
    /// appearance keys — and the anonymous variables it removed (VR7).
    /// See [`Maintenance`].
    ///
    /// **The order is a CONTRACT, not an accident of the
    /// implementation, and a consumer may rely on it**: every
    /// [`Maintenance::Strand`] first, in the document's node order
    /// and within one node in the payload's own order; then every
    /// [`Maintenance::StrandedAppearance`], in the appearance store's
    /// key order. The strands are read at the door, out of the
    /// document the edit had just produced. A delete and a
    /// `SetProgram` report strands; a bundle written whole
    /// (`AddConstraint`, `RemoveConstraint(s)`) reports each value it
    /// dropped ([`Maintenance::ValueDropped`]); a `SetBoundShape`
    /// reports each end it dropped that read a named variable
    /// ([`Maintenance::BoundDropped`]); no other edit reports anything
    /// but the anonymous variables it retired.
    ///
    /// The paragraph above is the contract — it is stated here in
    /// full because a consumer outside this crate cannot read
    /// `Carrier::ALL`, which is `pub(crate)`. In-crate the order has
    /// one home all the same: one roster, `Carrier::ALL`, drives the
    /// walk both doors read (`Doc::name_carriers`) — filtered on the
    /// deleted node for a delete, on the dropped steps and the
    /// undrawn kept pieces for a program edit — so the strands' order
    /// is that roster's, and a reader who wants to see why reads it
    /// there.
    ///
    /// Each boundary is held by the row whose fixture actually
    /// produces the pair of kinds it separates:
    /// `dm7_delete_strands::an_appearance_strand_follows_the_payload_strands_of_the_same_delete`
    /// for payload strand before appearance strand.
    /// What a consumer may NOT do is read position 0 as a kind: a
    /// delete that strands no payload name puts an appearance strand
    /// there, so an arm is found by matching, never by
    /// index.
    ///
    /// Every row is a function of the document and the edit alone, so
    /// replaying the edit reproduces it.
    pub maintenance: Vec<Maintenance>,
}

/// **An action's maintenance, net of what the action itself made
/// moot** — the rows several accepted edits reported, folded into what
/// is true of the document the action ENDS at.
///
/// [`Applied::maintenance`] is a function of one `(document, edit)`
/// pair and answers what that edit did. An action — a cascade delete
/// ([`cascade_delete_order`]'s sequence), a parameter's value and its
/// notation written together — is several edits, and a row one of them
/// reported can be about nothing the action leaves behind: a cascade's
/// early delete strands a name on a carrier a later one deletes. This
/// is the one
/// spelling of which rows survive, so every caller that holds a
/// sequence (the viewer's session, the pre-click count a chrome states
/// before a cascade) answers the same.
///
/// Fed one accepted edit at a time with [`Self::push`], in the order
/// they applied; closed with [`Self::finish`] against the document the
/// last one produced.
///
/// # What survives
///
/// - A [`Maintenance::Strand`] survives when its carrier is live at the
///   end AND still holds the stranded name: a carrier a later edit
///   deleted, or whose name a later edit rewrote (a [`DocEdit::Rebind`]
///   repairs exactly this), strands nothing.
/// - A [`Maintenance::StrandedAppearance`] survives when the store
///   still holds its key.
/// - A strand of what a reshaping took from kept steps
///   ([`Took::Piece`], [`Took::Run`], [`Took::Corner`],
///   [`Took::Region`]) survives only
///   where the start document's structure draws what the name denotes
///   and the end document's does not: a later reshaping that draws it
///   again takes the strand back, and a name that denoted something
///   only between two edits of the action strands nothing.
/// - A [`Maintenance::StrandedAxis`] survives when its node is live
///   at the end, still turns about the piece, and no profile draws it.
/// - A [`Maintenance::StrandedStrut`] survives when its loft is live at
///   the end, its match still ends a strut on that section at the piece,
///   and no profile draws it.
/// - A [`Maintenance::StrandedRead`] survives when its reader is live at
///   the end and its operand still reads the removed output: a later
///   edit that deleted the reader or re-pointed the operand took it
///   back.
///
/// Surviving rows keep the order the edits reported them in, each
/// edit's rows in [`Applied::maintenance`]'s own order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MaintenanceNet {
    rows: Vec<Maintenance>,
}

impl MaintenanceNet {
    /// No edit yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Fold in one accepted edit's rows, in the order it reported
    /// them. [`Applied`] carries the rows with the document they were
    /// read out of, so the rows are a door's by construction.
    pub fn push<P>(&mut self, edit: &Applied<P>) {
        self.rows.extend(edit.maintenance.iter().cloned());
    }

    /// Fold in a row the action reports itself, beside its edits' own.
    pub(crate) fn report(&mut self, row: Maintenance) {
        self.rows.push(row);
    }

    /// The rows that survive, against `start` — the document the first
    /// pushed edit was applied to — and `end`, the one the last
    /// produced.
    pub fn finish<P: crate::program::ProfilePayload>(
        self,
        start: &Doc<P>,
        end: &Doc<P>,
    ) -> Vec<Maintenance> {
        self.rows
            .into_iter()
            .filter(|row| match row {
                row if redrawn(start, end, row) => false,
                Maintenance::Strand { node, name, .. } => end
                    .node(node.id())
                    .is_some_and(|carrier| carrier.payload_names().contains(&name.name())),
                Maintenance::StrandedSelection { var, name, .. } => end
                    .selection(var.id())
                    .is_some_and(|select| select.names.contains(name.name())),
                Maintenance::StrandedAppearance { body, name, .. } => {
                    end.appearance_of(body.id(), name.name()).is_some()
                }
                Maintenance::StrandedAxis { node, piece, .. } => {
                    end.profile_drawing(piece).is_none()
                        && end
                            .node(node.id())
                            .and_then(|reader| end.axis_line(reader))
                            .is_some_and(|(_, line)| line.piece() == Some(piece))
                }
                Maintenance::StrandedStrut {
                    node,
                    section,
                    piece,
                    ..
                } => {
                    end.profile_drawing(piece).is_none()
                        && end
                            .node(node.id())
                            .and_then(Node::loft_match)
                            .is_some_and(|matching| {
                                matching.struts().iter().any(|strut| {
                                    strut.ends.get(*section).is_some_and(|e| e.piece() == piece)
                                })
                            })
                }
                Maintenance::StrandedRead { node, slot, var } => {
                    end.node(node.id()).is_some_and(|reader| {
                        reader.operand_rows().into_iter().any(|(at, read)| {
                            at == *slot
                                && end.selection(read).map_or(read, |s| s.body.read) == var.id()
                        })
                    })
                }
                Maintenance::StrandedSpace { node, .. } => end.space_fault(node.id()).is_some(),
                Maintenance::ProductOutsideWorld { read, .. } => {
                    end.product() == Some(read.id()) && product_fault(end, read.id()).is_some()
                }
                Maintenance::ValueDropped { .. }
                | Maintenance::ValueRemeasured { .. }
                | Maintenance::AnonymousVarRemoved { .. }
                | Maintenance::SketchedNumberRemoved { .. }
                | Maintenance::ToleranceDropped { .. }
                | Maintenance::YieldRemoved { .. }
                | Maintenance::BoundDropped { .. } => true,
            })
            .collect()
    }
}

/// **Whether `row` reports a reshaping that took nothing over an
/// action**: the name denotes what `end`'s structure draws, or what
/// `start`'s did not.
fn redrawn<P: crate::program::ProfilePayload>(
    start: &Doc<P>,
    end: &Doc<P>,
    row: &Maintenance,
) -> bool {
    let (
        Maintenance::Strand { took, .. }
        | Maintenance::StrandedSelection { took, .. }
        | Maintenance::StrandedAppearance { took, .. },
        Some(carrier),
    ) = (row, row.stranded_name())
    else {
        return false;
    };
    let draws = |doc: &Doc<P>| drawn(doc, &doc.spells(carrier.name()));
    matches!(took, Took::Piece | Took::Run | Took::Corner | Took::Region)
        && (draws(end) || !draws(start))
}

/// **Whether `doc`'s structure draws everything a name denotes of a
/// profile of its** ([`Doc::spells`]): each referent's steps are
/// held by a profile of `doc` whose partition holds it
/// ([`crate::program::ProfilePayload::partition`]). No value is read, so a value
/// that leaves a piece undrawn neither keeps a strand nor takes one
/// back.
fn drawn<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    spelled: &crate::names::SpelledIds,
) -> bool {
    let referents = &spelled.referents;
    !referents.is_empty()
        && referents.iter().all(|referent| {
            doc.nodes.values().any(|node| {
                let Node::Profile(program) = node else {
                    return false;
                };
                let holds = |step: &StepId| {
                    program
                        .step_ids()
                        .is_some_and(|ids| ids.iter().flatten().any(|id| id == step))
                };
                referent.steps().iter().all(holds)
                    && program
                        .partition()
                        .is_ok_and(|partition| partition.denotes(referent))
            })
        })
}

/// **An action of several edits, under way.** Each edit is applied to
/// the document the one before it produced, starting from a document
/// the recording borrows, and its [`Applied`] is taken up whole: the
/// edit joins the list, the id it minted joins the minted list, and
/// its maintenance is folded into a [`MaintenanceNet`].
/// [`Self::finish`] answers the action as a [`Recorded`].
///
/// **A refusal ends the action.** A refused edit records nothing, every
/// edit after it is refused with that same refusal and applies nothing,
/// and [`Self::finish`] answers it in place of the action. So an action
/// is all or nothing whether or not its caller stops at the refusal: a
/// caller that goes on past one cannot finish with the edits around it.
/// A caller asking whether an edit would land asks [`apply`] against
/// [`Self::doc`], which records nothing.
///
/// Nothing is written anywhere until a caller takes the [`Recorded`]
/// up, so undo is the caller keeping the document it started from.
pub struct Recording<'a, P: crate::program::ProfilePayload> {
    start: &'a Doc<P>,
    produced: Option<Doc<P>>,
    refused: Option<EditError>,
    edits: Vec<DocEdit<P>>,
    minted: Vec<Option<RecipeNodeId>>,
    maintenance: MaintenanceNet,
    tol: Tol,
    /// An evaluation of the start's nodes, whose results a gesture's own
    /// evaluations are served ([`Self::served_from`]).
    served: Option<&'a crate::Evaluation<f64>>,
}

impl<'a, P: Clone + crate::program::ProfilePayload> Recording<'a, P> {
    /// An action starting from `doc`, each edit applied at `tol`
    /// ([`apply`]).
    pub fn start(doc: &'a Doc<P>, tol: Tol) -> Self {
        Self {
            start: doc,
            produced: None,
            refused: None,
            edits: Vec::new(),
            minted: Vec::new(),
            maintenance: MaintenanceNet::new(),
            tol,
            served: None,
        }
    }

    /// The action, each evaluation a gesture of it runs served what `ev`,
    /// an evaluation of the document it starts from, already holds
    /// ([`crate::evaluate`]'s prior). It decides nothing: a gesture reads
    /// the same with none.
    pub(crate) fn served_from(self, ev: &'a crate::Evaluation<f64>) -> Self {
        Self {
            served: Some(ev),
            ..self
        }
    }

    /// The document so far: the last edit's, or the start before any.
    pub fn doc(&self) -> &Doc<P> {
        self.produced.as_ref().unwrap_or(self.start)
    }

    /// The tolerance each edit applies at.
    pub(crate) fn tol(&self) -> Tol {
        self.tol
    }

    /// What each edit so far minted, in the order the edits applied: an
    /// `InsertNode`'s new id, `None` for every other edit.
    pub fn minted(&self) -> &[Option<RecipeNodeId>] {
        &self.minted
    }

    /// Whether the action has recorded no edit yet.
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty()
    }

    /// Apply `edit` to the document so far and record it. Returns the
    /// id it minted, if any.
    ///
    /// # Errors
    ///
    /// The edit's own refusal ([`apply`]'s), which ends the action; or,
    /// once an earlier edit has ended it, that edit's refusal. Nothing
    /// is recorded on that arm.
    pub fn apply(&mut self, edit: DocEdit<P>) -> Result<Option<RecipeNodeId>, EditError> {
        self.apply_recorded(edit).map(|record| record.minted)
    }

    /// [`Self::apply`], answering the edit's whole record: what it
    /// minted, its fresh table's variables among it.
    ///
    /// # Errors
    ///
    /// As [`Self::apply`]'s.
    pub fn apply_recorded(&mut self, edit: DocEdit<P>) -> Result<EditRecord, EditError> {
        self.open()?;
        let applied = apply_spaced(self.doc(), &edit, None, self.tol).map_err(|e| self.end(e))?;
        let record = applied.record.clone();
        self.take(edit, applied);
        Ok(record)
    }

    /// Insert `node` and record the insert — [`Self::apply`] of its
    /// [`DocEdit::InsertNode`] — answering the id it minted.
    ///
    /// # Errors
    ///
    /// As [`Self::apply`]'s.
    pub fn insert(&mut self, node: Node<P::Authored, Formula>) -> Result<RecipeNodeId, EditError> {
        self.open()?;
        let (applied, id) = apply_insert(self.doc(), &node).map_err(|e| self.end(e))?;
        self.take(
            DocEdit::InsertNode {
                node: Box::new(node),
                fresh: Vec::new(),
            },
            applied,
        );
        Ok(id)
    }

    /// **Measures, inserted** ([`fn@measure`]): one [`Node::Measure`]
    /// per primitive, in order; returns the measures and their outputs.
    /// Arithmetic over the outputs is an ordinary formula over them.
    ///
    /// # Errors
    ///
    /// The insert door's refusals.
    pub fn measure<R: Clone + Into<crate::Operand>>(
        &mut self,
        primitives: &[crate::measure::MeasurePrimitive<R>],
    ) -> Result<Measured, EditError> {
        let mut measured = Measured {
            measures: Vec::with_capacity(primitives.len()),
            outputs: Vec::with_capacity(primitives.len()),
        };
        for primitive in primitives {
            let id = self.insert(Node::measure(primitive))?;
            let Some(output) = self.doc().output(id, 0) else {
                unreachable!("an inserted measure defines its value")
            };
            measured.measures.push(id);
            measured.outputs.push(output);
        }
        Ok(measured)
    }

    /// Declare a variable and record the declare — [`Self::apply`] of
    /// its [`DocEdit::DeclareVar`] — answering the id it minted.
    ///
    /// # Errors
    ///
    /// As [`Self::apply`]'s.
    pub fn declare(&mut self, name: VarName, def: VarDecl) -> Result<VarId, EditError> {
        self.open()?;
        let edit = DocEdit::DeclareVar { name, def };
        let applied = apply(self.doc(), &edit, self.tol).map_err(|e| self.end(e))?;
        let Some(id) = applied.record.minted_var else {
            unreachable!("an accepted declare mints a variable")
        };
        self.take(edit, applied);
        Ok(id)
    }

    /// The refusal that ended the action, if one has.
    fn open(&self) -> Result<(), EditError> {
        self.refused.clone().map_or(Ok(()), Err)
    }

    /// `refusal`, which ends the action.
    pub(crate) fn end(&mut self, refusal: EditError) -> EditError {
        self.refused = Some(refusal.clone());
        refusal
    }

    /// **A row the action reports itself** (a refactoring's carry that
    /// keeps no yield for a variable it carried, say), kept with its
    /// edits' rows.
    pub(crate) fn report(&mut self, row: Maintenance) {
        self.maintenance.report(row);
    }

    fn take(&mut self, edit: DocEdit<P>, applied: Applied<P>) -> Option<RecipeNodeId> {
        self.maintenance.push(&applied);
        self.edits.push(edit);
        self.minted.push(applied.record.minted);
        self.produced = Some(applied.doc);
        applied.record.minted
    }

    /// The action, its maintenance netted against the document its
    /// last edit produced.
    ///
    /// # Errors
    ///
    /// The refusal that ended the action, if an edit was refused.
    pub fn finish(self) -> Result<Recorded<P>, EditError> {
        self.open()?;
        let doc = self.produced.unwrap_or_else(|| self.start.clone());
        // D10 `[placement.spaces]`, held once for the whole action: a
        // node one of its edits re-pointed may pass through two spaces
        // between edits (a split or an inline re-points a node's reads
        // one at a time) but not end there. A node a re-target or a
        // delete left in two spaces is reported, as [`apply`] reports it.
        // Each document is walked only when the one after it could
        // refuse: an action that re-points nothing walks neither.
        let repointed: std::collections::BTreeSet<RecipeNodeId> =
            self.edits.iter().filter_map(repointed).collect();
        let faults: Vec<_> = if repointed.is_empty() {
            Vec::new()
        } else {
            doc.space_faults()
                .into_iter()
                .filter(|(id, _, _)| repointed.contains(id))
                .collect()
        };
        let before: std::collections::BTreeSet<RecipeNodeId> = if faults.is_empty() {
            std::collections::BTreeSet::new()
        } else {
            self.start
                .space_faults()
                .into_iter()
                .map(|(id, _, _)| id)
                .collect()
        };
        if let Some((node, a, b)) = faults.into_iter().find(|(id, _, _)| !before.contains(id)) {
            return Err(EditError::SpaceMismatch {
                node: doc.spoken(node),
                a: Box::new(doc.spoken_space(a)),
                b: Box::new(doc.spoken_space(b)),
            });
        }
        // A variable that the action minted was never the document's: what
        // it took from one is no maintenance of the action's.
        let mut maintenance = self.maintenance.finish(self.start, &doc);
        maintenance.retain(|row| match row {
            Maintenance::AnonymousVarRemoved { var, .. }
            | Maintenance::SketchedNumberRemoved { var, .. }
            | Maintenance::ToleranceDropped { var, .. } => self.start.var(var.id()).is_some(),
            _ => true,
        });
        Ok(Recorded {
            maintenance,
            doc,
            edits: self.edits,
            minted: self.minted,
        })
    }
}

/// **An action of several edits, applied** ([`Recording::finish`]): the
/// document it produced and the record of how. Undo is the caller
/// keeping the document the recording started from.
#[derive(Debug, Clone, PartialEq)]
pub struct Recorded<P: crate::program::ProfilePayload> {
    /// The document the last edit produced; the start's, unchanged,
    /// when the action recorded no edit.
    pub doc: Doc<P>,
    /// The edits that produce `doc` from the start, in the order they
    /// applied.
    pub edits: Vec<DocEdit<P>>,
    /// The maintenance `edits` reported, net of what a later edit in
    /// the list took back ([`MaintenanceNet`]) and of the removal of a
    /// variable an earlier edit in the list minted, in edit order.
    pub maintenance: Vec<Maintenance>,
    /// What each edit minted, in the order the edits applied.
    pub minted: Vec<Option<RecipeNodeId>>,
}

/// A name written into the document spells only steps the document
/// minted ([`EditError::NameStepNeverMinted`]) — the edit door's half
/// of the load door's `SnapshotError::NameStepNotMinted`, so a
/// document this door accepts is one the load door reads back. `doc`
/// is the document being written, `before` the one the door was handed.
///
/// What stands under an instance's mark is its part's, whose steps are the
/// part's to answer for ([`Doc::spells`]). Every level around it is this
/// document's, and is held to its log.
fn check_name_steps<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    name: &StableName,
) -> Result<(), EditError> {
    match doc
        .spells(name)
        .steps()
        .into_iter()
        .find(|&step| !doc.mint.has_step(step))
    {
        None => Ok(()),
        Some(step) => Err(EditError::NameStepNeverMinted {
            name: before.spoken_name(name),
            step,
        }),
    }
}

/// **An appearance edit's body read, checked** — a variable a live
/// operation of `doc` defines as an output holding a body
/// ([`EditError::AppearanceBodyNotARead`]).
/// `doc` is the document being written, `before` the one the door was
/// handed.
fn check_appearance_body<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    body: VarId,
    name: &StableName,
) -> Result<(), EditError> {
    if doc.holds_body(body) {
        Ok(())
    } else {
        Err(EditError::AppearanceBodyNotARead {
            name: before.spoken_name(name),
            body: before.spoken_var(body),
        })
    }
}

/// **The node an edit writes, as its refusal speaks it**: as `doc`
/// holds it, or, for the node an insert is minting and `doc` does not
/// hold yet, by its kind and tag ([`SpokenNode::entering`]).
///
/// **Which document an edit refusal speaks from.** A node the door was
/// handed is spoken from that document, as it stood before the edit
/// (`doc` in [`door`] and the writers it hands the working copy to,
/// `before` in their helpers), never from the working copy the edit is
/// writing. A node the edit is minting is spoken by
/// [`SpokenNode::entering`]. An id neither holds is
/// [`SpokenNode::absent`].
fn written<P>(doc: &Doc<P>, id: RecipeNodeId, node: &Node<P>) -> SpokenNode {
    if doc.node(id).is_some() {
        doc.spoken(id)
    } else {
        SpokenNode::entering(id, node)
    }
}

/// **A node an edit's result names, as its refusal speaks it**: from
/// `before` when it holds the node, else by its kind as `after` mints
/// it ([`written`]), else [`SpokenNode::absent`]: a refusal speaks the
/// node as the author handed it.
fn spoken_before_else_after<P>(before: &Doc<P>, after: &Doc<P>, id: RecipeNodeId) -> SpokenNode {
    match after.node(id) {
        Some(node) => written(before, id, node),
        None => before.spoken(id),
    }
}

/// A broken E2 invariant as the edit door reports it, in ONE place.
///
/// The split is by CLASS, not by door: a non-finite offset is a
/// non-finite float on a document parameter and joins the ruled
/// non-finite policy's own refusal (door 1), the rest are distribution
/// shape faults. Every door that writes a definition and the
/// annotation door reach it, so a caller comparing their refusals reads
/// one answer rather than two spellings of it.
fn distribution_fault_error(var: &SpokenVar, fault: DistributionFault) -> EditError {
    match fault {
        DistributionFault::NonFinite { field } => EditError::NonFiniteVar {
            var: var.clone(),
            field: crate::doc::DocParamField::Offset(field),
        },
        DistributionFault::SigmaNotPositive { .. }
        | DistributionFault::NominalOutsideSupport { .. } => EditError::InvalidDistribution {
            var: var.clone(),
            fault,
        },
    }
}

/// **The checks every door that writes a definition runs**, so no two
/// of them can come to disagree about what a legal variable is:
/// [`DocEdit::DeclareVar`], [`DocEdit::DefineVar`] and the three
/// carry-forward doors, through [`write_free`].
///
/// **The NAME is not checked here, because it cannot be wrong**: a
/// [`VarName`] is admissible by construction, and the load door refuses
/// one at the token (`VarName`'s `Deserialize` is the same
/// constructor).
///
/// **The check order is the LOAD door's** (`persist::check`'s
/// `validate_document`): floats first, then the distribution's shape,
/// then the notation. A variable broken in two ways at once therefore
/// gets the same VERDICT whichever door refuses it, and names the same
/// one of its two faults.
///
/// For one definition the two doors reach that verdict by different
/// rules, and say so in different words: a CONTINUOUS variable of kind
/// `Count` is refused here as
/// [`EditError::ContinuousVarCannotBeCount`], and at the load door by
/// the notation walk one step earlier (`PersistError::DisplayUnit`),
/// because no unit in the table measures a count. Both refuse the same
/// definitions; only this door can name the structural/continuous
/// divide as the reason.
fn check_var_def(var: &SpokenVar, def: &WrittenDef) -> Result<(), EditError> {
    // A definition holds no float; what it reads is
    // `check_definition`'s.
    let WrittenDef::Free(value) = def else {
        return Ok(());
    };
    // Ruled door 1 (non-finite policy): recipe data never carries
    // NaN/inf — the nominal and the distribution offsets alike, by the
    // ONE predicate the load door's float walk asks
    // (`FreeVar::first_non_finite`), which is also what decides WHICH
    // float this refusal names.
    if let Some(field) = value.first_non_finite() {
        return Err(EditError::NonFiniteVar {
            var: var.clone(),
            field,
        });
    }
    // The REST of E2's invariants, from the ONE shared check the
    // persistence doors also run.
    if let Some(d) = value.distribution()
        && let Err(fault) = d.check()
    {
        return Err(distribution_fault_error(var, fault));
    }
    // The structural/continuous divide (`FreeVar::is_continuous_count`).
    if value.is_continuous_count() {
        return Err(EditError::ContinuousVarCannotBeCount { var: var.clone() });
    }
    // The unit/dimension pairing, at EVERY door that writes a
    // definition: a `FreeVar` is a `pub` payload, so a caller can state
    // a mismatched pair, and an in-memory document must never hold a
    // variable no file could carry. `measures()` is the same predicate
    // the notation door and the validator ask.
    if let FreeVar::Continuous {
        dim, display_unit, ..
    } = *value
    {
        let measured = display_unit.measures();
        if measured != dim {
            return Err(EditError::VarUnitMismatch {
                var: var.clone(),
                unit: measured,
                declared: dim,
            });
        }
    }
    Ok(())
}

/// Whether a definition of `kind` is structure: a count is how many values
/// there are, a source what body its placements copy, and a text and a font
/// what letters there are and what outlines they have.
fn is_structural(kind: VarKind) -> bool {
    matches!(
        kind,
        VarKind::Count | VarKind::Body | VarKind::Text | VarKind::Font
    )
}

/// Write `value` as the definition of the standing variable `id`: the
/// shared tail of the carry-forward doors. The kind cannot move here —
/// each door carries the variable's own kind forward — so no reader is
/// re-checked.
fn write_free<P>(
    new: &mut Doc<P>,
    id: VarId,
    var: &SpokenVar,
    value: FreeVar,
) -> Result<EditRecord, EditError> {
    let def = WrittenDef::Free(value);
    check_var_def(var, &def)?;
    let structural = def.kind() == VarKind::Count;
    new.vars_mut().insert(id, Var::written(def));
    Ok(EditRecord {
        minted: None,
        minted_constraints: Vec::new(),
        minted_var: None,
        structural,
        fresh: Vec::new(),
        outputs: Vec::new(),
    })
}

impl EditError {
    /// **[`EditError::VarIsAnOutput`] for `var` at `door`**, where `var`
    /// is an operation's output in `doc`, and `None` otherwise: the one
    /// spelling of the refusal, which every door that writes or deletes
    /// a variable asks, and a client opening such an edit asks first.
    #[must_use]
    pub fn output_refusal<P>(doc: &Doc<P>, var: VarId, door: CarryForwardDoor) -> Option<Self> {
        let (node, _) = doc.var(var)?.def().output()?;
        Some(Self::VarIsAnOutput {
            var: doc.spoken_var(var),
            node: doc.spoken(node),
            door,
        })
    }
}

/// [`EditError::output_refusal`], as a door's early return.
fn refuse_output<P>(doc: &Doc<P>, id: VarId, door: CarryForwardDoor) -> Result<(), EditError> {
    EditError::output_refusal(doc, id, door).map_or(Ok(()), Err)
}

/// [`EditError::Drawing`], as a door's early return.
fn refuse_drawing(fault: Option<crate::DrawingFault>) -> Result<(), EditError> {
    match fault {
        None => Ok(()),
        Some(fault) => Err(EditError::Drawing {
            fault: Box::new(fault),
        }),
    }
}

/// The refusal of `var` as a number of `profile`'s drawing, which is not
/// sketched there.
fn not_drawn_here<P>(doc: &Doc<P>, profile: RecipeNodeId, var: VarId) -> EditError {
    EditError::Drawing {
        fault: Box::new(crate::DrawingFault::NotDrawnHere {
            profile: doc.spoken(profile),
            var: doc.spoken_var(var),
        }),
    }
}

/// **A free variable of `new` written as a number sketched in
/// `profile`**, at `at`: where it is drawn and whether it is held there,
/// or, for `None`, loose at the value it has. Answers the variable, where
/// it was drawn, and the report of the tolerance it lost.
fn sketch_number<P>(
    new: &mut Doc<P>,
    var: &VarRef,
    profile: RecipeNodeId,
    at: Option<(f64, bool)>,
) -> Result<(VarId, f64, Option<Maintenance>), EditError> {
    let (id, var, declared) = standing_var(new, var, CarryForwardDoor::Sketch)?;
    let FreeVar::Continuous {
        value,
        display_unit: unit,
        distribution,
        dim: _,
    } = declared
    else {
        return Err(EditError::CountSketched { var });
    };
    let (drawn, held) = at.unwrap_or((value, false));
    let written = WrittenDef::Sketched(crate::Sketched {
        profile,
        drawn,
        unit,
        held,
    });
    new.vars_mut().insert(id, Var::written(written));
    let tolerance =
        distribution.map(|distribution| Maintenance::ToleranceDropped { var, distribution });
    Ok((id, drawn, tolerance))
}

/// Writes `values` as those that `profile` read when it was drawn.
fn write_values<P>(
    new: &mut Doc<P>,
    profile: RecipeNodeId,
    values: std::collections::BTreeMap<VarId, FreeValue>,
) {
    (new.drawings).insert(profile, crate::drawing::DrawnWith(values));
}

/// [`DocEdit::Sketch`] on `new`, a copy of `doc`; answers the report of
/// the tolerance that the number lost.
fn sketch<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    var: &VarRef,
    profile: RecipeNodeId,
) -> Result<Option<Maintenance>, EditError> {
    let (id, value, tolerance) = sketch_number(new, var, profile, None)?;
    refuse_drawing(new.drawn_number_fault(profile, id, value))?;
    refuse_drawing(
        (!new.read_by_a_step(profile, id)).then(|| crate::DrawingFault::NoStepReads {
            profile: doc.spoken(profile),
            var: doc.spoken_var(id),
        }),
    )?;
    let values = new.read_by_profile(profile);
    write_values(new, profile, values);
    Ok(tolerance)
}

/// [`DocEdit::SetHeld`] on `new`, a copy of `doc`; answers whether it
/// changed the hold.
fn set_held<P>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    var: &VarRef,
    held: bool,
) -> Result<bool, EditError> {
    let Some(id) = doc.resolve_var(var) else {
        return Err(EditError::UnknownVar {
            var: var.clone(),
            door: CarryForwardDoor::Hold,
        });
    };
    let Some(number) = doc.sketched(id) else {
        return Err(EditError::NotSketched {
            var: doc.spoken_var(id),
        });
    };
    let written = WrittenDef::Sketched(crate::Sketched { held, ..*number });
    new.vars_mut().insert(id, Var::written(written));
    Ok(number.held != held)
}

/// [`DocEdit::Redraw`] on `new`, a copy of `doc`.
fn redraw<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    profile: RecipeNodeId,
    drawing: &crate::Drawing,
) -> Result<(), EditError> {
    let crate::Drawing { numbers, values } = drawing;
    for (&var, &drawn) in numbers {
        refuse_drawing(doc.drawn_number_fault(profile, var, drawn))?;
        let Some(number) = doc.sketched(var).filter(|it| it.profile == profile) else {
            return Err(not_drawn_here(doc, profile, var));
        };
        let written = WrittenDef::Sketched(crate::Sketched { drawn, ..*number });
        new.vars_mut().insert(var, Var::written(written));
    }
    refuse_drawing(doc.drawn_values_fault(profile, values))?;
    refuse_drawing(doc.values_read_fault(profile, values))?;
    write_values(new, profile, values.clone());
    Ok(())
}

/// [`DocEdit::CarryDrawing`] on `new`, a copy of `doc`; answers the
/// report of each tolerance that a number lost.
fn carry_drawing<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    profile: RecipeNodeId,
    drawing: &crate::Drawing,
    held: &std::collections::BTreeSet<VarId>,
) -> Result<Vec<Maintenance>, EditError> {
    let crate::Drawing { numbers, values } = drawing;
    let mut reported = Vec::new();
    for (&var, &drawn) in numbers {
        refuse_drawing(doc.drawn_number_fault(profile, var, drawn))?;
        let at = Some((drawn, held.contains(&var)));
        reported.extend(sketch_number(new, &var.into(), profile, at)?.2);
    }
    if let Some(&var) = held.iter().find(|var| !numbers.contains_key(var)) {
        return Err(not_drawn_here(doc, profile, var));
    }
    refuse_drawing(new.drawn_values_fault(profile, values))?;
    write_values(new, profile, values.clone());
    Ok(reported)
}

/// **A number sketched in `profile` made ordinary** by a
/// [`DocEdit::DefineVar`] that `new` already has: an act on the drawing,
/// which writes the values beside its numbers, this one now among them
/// where it was drawn.
fn made_ordinary<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    var: VarId,
    profile: RecipeNodeId,
) {
    let values = new.values_as_drawn(doc, var, profile);
    write_values(new, profile, values);
}

/// The record of an edit that minted nothing.
fn unminted(structural: bool) -> EditRecord {
    EditRecord {
        minted: None,
        minted_constraints: Vec::new(),
        minted_var: None,
        structural,
        fresh: Vec::new(),
        outputs: Vec::new(),
    }
}

/// The live FREE variable an edit of a standing variable addresses, or
/// that door's refusal: a variable the document does not hold, an
/// output, a sketched number, or a defined one, which holds no value,
/// notation or distribution of its own.
fn standing_var<P>(
    doc: &Doc<P>,
    var: &VarRef,
    door: CarryForwardDoor,
) -> Result<(VarId, SpokenVar, FreeVar), EditError> {
    let Some((id, def)) = doc
        .resolve_var(var)
        .and_then(|id| Some((id, doc.var(id)?.def())))
    else {
        return Err(EditError::UnknownVar {
            var: var.clone(),
            door,
        });
    };
    match def {
        VarDef::Free(free) => Ok((id, doc.spoken_var(id), free.clone())),
        VarDef::Output { .. } => Err(EditError::output_refusal(doc, id, door)
            .unwrap_or_else(|| unreachable!("an output's refusal is the output's"))),
        VarDef::Sketched(it) => Err(EditError::VarIsSketched {
            var: doc.spoken_var(id),
            profile: doc.spoken(it.profile),
            door,
        }),
        VarDef::Defined(_)
        | VarDef::Select(_)
        | VarDef::Pose(_)
        | VarDef::Pose2(_)
        | VarDef::Pick(_)
        | VarDef::Source(_)
        | VarDef::Threads(_)
        | VarDef::Size(_)
        | VarDef::Index(_)
        | VarDef::Text(_)
        | VarDef::Font(_) => Err(EditError::NotAFreeVar {
            var: doc.spoken_var(id),
            kind: doc.var(id).map_or(VarKind::Length, Var::kind),
            door,
        }),
    }
}

/// **The checks a written definition answers to**, against the
/// document it was written into: every variable it reads is one the
/// document holds, at its kind; it does not read itself back (VR3);
/// and no variable's expansion outgrows [`DEFINITION_NODE_BOUND`].
/// A free definition reads nothing and passes.
fn check_definition<P: Clone + crate::program::ProfilePayload>(
    new: &Doc<P>,
    id: VarId,
    tol: Tol,
) -> Result<(), EditError> {
    // A source joins the recipe graph: what reads it reads its body, so
    // a definition reading downstream of its own placements is a cycle
    // through nodes (`bracket = F`, `F = fillet(C)`, `C = place(bracket)`)
    // as well as one through definitions.
    if new.source(id).is_some() {
        expansion_refusal(new)?;
        check_acyclic(new, None)?;
        return check_source_readers(new, id, tol);
    }
    // An index is defined by its count, and by the index it comes after,
    // and a size by its written lengths: each can close a cycle.
    let Some(def) = new.var(id).map(Var::def) else {
        return Ok(());
    };
    let table = def
        .size()
        .and_then(|size| new.read_as(size.table(), VarKind::ThreadTable));
    let fault = table.or_else(|| {
        def.exprs()
            .into_iter()
            .find_map(|expr| new.var_read_faults(expr).into_iter().next())
    });
    if let Some(fault) = fault {
        let var = new.spoken_var(id);
        return Err(match fault {
            VarReadFault::Unminted { var: read } | VarReadFault::Dead { var: read } => {
                EditError::DefinitionUnresolvedVar {
                    var,
                    read: new.spoken_var(read),
                }
            }
            VarReadFault::Kind {
                var: read,
                declared,
                referenced,
            } => EditError::DefinitionVarKind {
                var,
                read: new.spoken_var(read),
                declared,
                referenced,
            },
        });
    }
    if def.exprs().is_empty() {
        return Ok(());
    }
    // A redefinition can close a cycle or grow every expansion that
    // reads it, so the whole document is asked, by the search the load
    // walk asks too.
    expansion_refusal(new)
}

/// **Every reader of the source `id` still admits what it reads**
/// (VARIABLES VR4): a redefinition changes the body behind each reader,
/// so the document it writes is asked again what the load asks of it.
///
/// - Each node seat reading `id`, directly or down further sources, or
///   through a selection or pose reaching it, first in this door's own
///   words: the load's read predicate ([`Doc::read_fault`]) and the
///   node's input rules ([`check_node_inputs`]).
/// - Then the **load's own whole-document check**
///   (`persist::check::validate_document`, the function `load` and
///   `save` run) of the document as redefined, less the anonymous
///   variables that only the definition replaced read, which go with the
///   edit (VR7), its first fault refused
///   as [`EditError::SourceReaderRefused`]. A source's readers are of
///   every kind a document holds (a placement, a further source, a
///   selection, a pose, a pick, a delete's hand-over), and a list of
///   them here would miss the next kind as each review round found; the
///   load's check reads every one, so the door writes nothing the load
///   refuses, by construction. A payload no load reads (a test's own
///   profile type, [`crate::program::ProfilePayload::evaluable`]) has no load
///   check to ask.
pub(crate) fn check_source_readers<P: Clone + crate::program::ProfilePayload>(
    new: &Doc<P>,
    id: VarId,
    tol: Tol,
) -> Result<(), EditError> {
    let reaches = |read: VarId| new.source_steps(read).iter().any(|&(at, _)| at == id);
    for (&node_id, node) in new.nodes.iter() {
        let mut reads = false;
        for (seat, var) in node.operand_rows() {
            let selects = seat_selections(new, var).into_iter().any(|selection| {
                new.selection(selection)
                    .is_some_and(|select| reaches(select.body.read))
            });
            if !reaches(var) && !selects {
                continue;
            }
            reads = true;
            let Some(held) = new.var(var) else {
                continue;
            };
            let expected = node.seat_kind(seat);
            if let Some(crate::doc::ReadFault::Kind { found }) =
                new.read_fault(var, held, expected, Reader::of(expected))
            {
                return Err(EditError::SlotVarKind {
                    var: Box::new(new.spoken_var(var)),
                    node: new.spoken(node_id),
                    slot: SlotId::Operand(seat),
                    found,
                    expected,
                });
            }
        }
        if reads {
            check_node_inputs(new, node_id, node)?;
        }
    }
    let mut kept = std::borrow::Cow::Borrowed(new);
    for var in new.unread_anonymous_vars() {
        kept.to_mut().vars_mut().remove(&var);
    }
    if let Some(doc) = P::evaluable(&kept)
        && let Err(reader) = crate::persist::check::validate_document(doc, tol)
    {
        return Err(EditError::SourceReaderRefused {
            source: new.spoken_var(id),
            reader: Box::new(reader),
        });
    }
    Ok(())
}

/// **The expansion search's answer as this door refuses it**: a
/// definition cycle, or an expansion past the bound
/// ([`DEFINITION_NODE_BOUND`]).
fn expansion_refusal<P>(new: &Doc<P>) -> Result<(), EditError> {
    match new.expansion_fault() {
        None => Ok(()),
        Some(ExpansionFault::Cycle { var, through }) => Err(EditError::DefinitionCycle {
            var: new.spoken_var(var),
            through: through.into_iter().map(|v| new.spoken_var(v)).collect(),
        }),
        Some(ExpansionFault::TooLarge { var, nodes }) => Err(EditError::DefinitionTooLarge {
            var: new.spoken_var(var),
            nodes,
        }),
    }
}

/// **The deleted variables that `node` reads as it is written**, by
/// itself or in a formula. An edit that writes the node whole may read
/// them, wherever in it: what it is refused for is a deleted variable
/// that the node did not read already. Evaluation says which argument
/// each of these leaves without a value.
fn deleted_reads<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: &Node<P>,
) -> BTreeSet<VarId> {
    let written = node.written(doc);
    let reads = written.own_exprs().into_iter().flat_map(|formula| {
        doc.var_read_faults_of(formula.lowered_reads(&|name| doc.lowering_scope(name), &[]))
    });
    reads
        .filter_map(|fault| match fault {
            VarReadFault::Dead { var } => Some(var),
            VarReadFault::Unminted { .. } | VarReadFault::Kind { .. } => None,
        })
        .collect()
}

/// Validate every slot of a node payload against slot dimensions and
/// the variable table, keyed as `id` for error reporting.
/// A read of one of `kept` is not refused ([`deleted_reads`]).
fn check_node_slots<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    before: &Doc<P>,
    id: RecipeNodeId,
    node: &Node<P>,
    kept: &BTreeSet<VarId>,
) -> Result<(), EditError> {
    // The variable each slot reads, against the table, at the
    // dimension its address fixes (VR4): a variable of another kind is
    // the read's kind fault. The formulas' own dimensions are the
    // lowering's question, asked before it.
    for (slot, var, dim) in node.slot_reads(doc) {
        if kept.contains(&var) {
            continue;
        }
        let reader = Expr::var(var, dim);
        check_reads(
            doc,
            &written(before, id, node),
            ExprSite::Slot(slot),
            &reader,
        )?;
    }
    // The variable the expression no slot addresses reads (E3/E10).
    if let Some((var, dim)) = node.payload_read(doc) {
        let reader = Expr::var(var, dim);
        check_reads(doc, &written(before, id, node), ExprSite::Payload, &reader)?;
    }
    // An assertion's bound against the dimension of its value (E10):
    // `Node::assertion_bound_fault`, the one home the load door reads it
    // from too.
    if let Some(AssertionBoundFault { measured, bound }) = node.assertion_bound_fault(doc) {
        return Err(EditError::AssertionDimension {
            node: written(before, id, node),
            measured,
            bound,
        });
    }
    Ok(())
}

/// DM5 at an EDIT door: [`Node::input_fault`] rendered in this
/// module's vocabulary. The rule itself lives on the node, where the
/// load door reads it too; this is the door's name for its answer, and
/// there is no second copy of the question.
///
/// Liveness is the caller's, and is checked before this, so a list of
/// dangling ids reports the dangling id rather than a count.
fn check_node_inputs<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    id: RecipeNodeId,
    node: &Node<P>,
) -> Result<(), EditError> {
    let Some(fault) = node.input_fault(doc) else {
        return Ok(());
    };
    Err(EditError::IndexedRead {
        node: written(doc, id, node),
        fault,
    })
}

/// **Every member that a list of `new` leaves out, asked of its family
/// again** ([`Node::input_fault`]), on every arm: an index nested under
/// another changes how many indices key the family, and a key's index set
/// at its slot, or its variable's number written, can make two keys one.
/// No door that writes a list sees either.
///
/// A key written for a family of one rank is refused once the family has
/// another, though it is short enough to be a row's of the new one
/// ([`crate::Spell`]): what was member 0 is not row 0.
///
/// *Not yet*: a member that is read is not asked again
/// (work/refs/a-rank-change-leaves-readers-unsaveable.md).
fn check_left_out<P: crate::program::ProfilePayload>(
    old: &Doc<P>,
    new: &Doc<P>,
) -> Result<(), EditError> {
    for (&id, node) in new.nodes.iter() {
        let mut keyed = false;
        for (seat, read) in node.body_reads() {
            let Some(less) = node.family_read(seat) else {
                continue;
            };
            let row = read.at.len();
            if row == 0 && less.is_empty() {
                continue;
            }
            keyed = true;
            let ranks = (old.member_rank(read.read), new.member_rank(read.read));
            let (Some(was), Some(rank)) = ranks else {
                continue;
            };
            if old.var(read.read).is_none() || was == rank {
                continue;
            }
            let fault = if row > 0 {
                crate::node::InputFault::IndexRank {
                    seat,
                    found: row,
                    rank,
                }
            } else {
                // Every key was written for the old rank: the first is said.
                crate::node::InputFault::LeftOutRank {
                    seat,
                    key: 0,
                    found: less.first().map_or(0, Vec::len),
                    rank,
                }
            };
            return Err(EditError::IndexedRead {
                node: written(new, id, node),
                fault,
            });
        }
        if keyed {
            check_node_inputs(new, id, node)?;
        }
    }
    Ok(())
}

/// **An appearance key's name, checked as this document's**: its node
/// live and its steps minted.
fn check_appearance_name<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
    name: &StableName,
) -> Result<(), EditError> {
    check_written_name(doc, new, name, |name| {
        EditError::AppearanceNamesMissingNode { name }
    })
}

/// **A name an edit writes into `new`**: it is headed at a live node
/// (`missing`) and spells only steps this document minted
/// ([`check_name_steps`]). Spoken from `doc`, the document the door was
/// handed.
fn check_written_name<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
    name: &StableName,
    missing: impl FnOnce(SpokenName) -> EditError,
) -> Result<(), EditError> {
    if !new.nodes.contains_key(&name.node) {
        return Err(missing(doc.spoken_name(name)));
    }
    check_name_steps(doc, new, name)
}

/// Spec D3 carve-out (ruled): a payload's name refs must point at LIVE
/// nodes at edit time — a never-existed id is a typo. They are not DAG
/// edges: later deletes may strand them (N5), so the edits that WRITE a
/// payload are the only doors that check, and they check every payload
/// name — [`Node::payload_names`] is the list. The same holds for the
/// node a reference is READ AT where that node is not also an input
/// ([`Node::payload_read_sites`]): a never-existed id is a typo; a later
/// delete stranding it is the evaluation's to refuse.
///
/// `doc` is the document the door was handed, `new` the one being
/// written.
fn check_payload_refs<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
    node: &Node<P>,
) -> Result<(), EditError> {
    for name in node.payload_names() {
        check_written_name(doc, new, name, |name| EditError::DeclareNamesMissingNode {
            name,
        })?;
    }
    for at in node.payload_read_sites() {
        if !new.nodes.contains_key(&at) {
            return Err(EditError::ReadSiteMissingNode {
                at: SpokenNode::absent(at),
            });
        }
    }
    Ok(())
}

/// **A loft's shape as written**: fewer than two sections
/// ([`LoftFault::TooFewSections`]), a section after the first with no
/// station ([`LoftFault::EmptyStation`]), a strut without one end a
/// section ([`LoftFault::StrutEnds`]), or one that ends on a piece of
/// another profile than its section's ([`LoftFault::StrutPiece`]). A
/// piece whose step a reshaping dropped, or that its step does not draw,
/// is evaluation's ([`crate::StrutFault::NotDrawn`]), and the edit that
/// writes the second is refused ([`undrawn_strut`]). No value moves
/// it, so the load door asks it of a snapshot
/// (`SnapshotError::LoftShape`) as the edit doors ask it of what they
/// write; a station or degree a value makes degenerate is evaluation's
/// (`LoftError::DegenerateStacking`, the count's range). `None` for any
/// other node.
pub(crate) fn loft_structure_fault<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: &Node<P>,
) -> Option<LoftFault> {
    let Node::Loft {
        first,
        then,
        matching,
        ..
    } = node
    else {
        return None;
    };
    if then.is_empty() {
        return Some(LoftFault::TooFewSections { have: 1 });
    }
    if let Some(k) = then.iter().position(|s| s.station.is_empty()) {
        return Some(LoftFault::EmptyStation { section: k + 1 });
    }
    let sections: Vec<VarId> = core::iter::once(*first)
        .chain(then.iter().map(|section| section.profile))
        .collect();
    let astray = |read: VarId, piece: &crate::DrawnPiece| match doc.profile_of_step(piece.step) {
        Some(of) => doc.operation_of(read).is_some_and(|at| at != of),
        None => !doc.mint.has_step(piece.step),
    };
    matching.struts().iter().enumerate().find_map(|(strut, s)| {
        if s.ends.len() != sections.len() {
            return Some(LoftFault::StrutEnds {
                strut,
                ends: s.ends.len(),
                sections: sections.len(),
            });
        }
        s.ends
            .iter()
            .zip(&sections)
            .position(|(end, &read)| astray(read, end.piece()))
            .map(|section| LoftFault::StrutPiece { strut, section })
    })
}

/// What of a node a door writes ([`check_written_node`]).
#[derive(Clone, Copy)]
enum Writes {
    /// The whole node (`InsertNode`): its payload is asked too.
    Node,
    /// Its reads only (the slot door at an operand): the payload it
    /// leaves as it was is not asked again. A payload name a moved
    /// read takes out of reach is reported, never refused
    /// ([`Maintenance::Strand`] with [`Took::Reach`],
    /// [`stranded_by_repoint`]), and one an earlier delete stranded
    /// does not block the re-point that repairs its reader.
    Reads,
}

/// **The checks every door that writes a node asks of it as it will
/// stand** (DM6): `node` is `id`'s content after the edit, its reads
/// lowered, judged against `new` before it is written there. One
/// function, called by `InsertNode` of the node it mints and by the
/// doors that rewrite a node's reads ([`DocEdit::SetParam`] at an
/// operand, [`DocEdit::SetMembers`], [`DocEdit::SetLoftSections`],
/// [`DocEdit::SetDrawnOn`], [`DocEdit::SetShellOpen`]), so no door admits a node another refuses:
///
/// - its payload's names and read sites live ([`check_payload_refs`]),
///   where the door writes the payload (`writes`);
/// - DM5 and the list floor ([`check_node_inputs`]), and no entry of a
///   list that names one member as a row, or nothing
///   ([`Node::written_splice_fault`]);
/// - a loft's sections ([`loft_structure_fault`]) and the pieces its
///   struts end on ([`undrawn_strut`]);
/// - the world, which no edit writes;
/// - the variable every slot and payload expression reads, a measure's
///   reference indices, and an assertion's bound against the dimension
///   of the measure it reads ([`check_node_slots`]);
/// - what no edit can be on the way to in a profile's or a path's
///   program ([`crate::program::ProfilePayload::door_fault`],
///   [`crate::program::ProfilePayload::path_fault`]; a profile's blocks
///   in the document are asked once the edit is written, on every arm,
///   `Doc::block_fault`).
///
/// Nothing here reads a value (`[recipe.doors]`): what a value moves
/// is evaluation's to judge. Acyclicity is the document's, asked once
/// the node is written.
fn check_written_node<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
    id: RecipeNodeId,
    node: &Node<P>,
    writes: Writes,
) -> Result<(), EditError> {
    let spoken = || written(doc, id, node);
    if let Writes::Node = writes {
        check_payload_refs(doc, new, node)?;
    }
    // Asked of the written document: a read this edit minted (a source
    // or a selection written in place) is held there.
    check_node_inputs(new, id, node)?;
    if let Some(fault) = node.written_splice_fault(new, doc.nodes.get(&id)) {
        return Err(EditError::IndexedRead {
            node: spoken(),
            fault,
        });
    }
    if let Some(fault) =
        loft_structure_fault(new, node).or_else(|| undrawn_strut(new, node, doc.nodes.get(&id)))
    {
        return Err(EditError::LoftShape {
            node: spoken(),
            fault,
        });
    }
    // The world is every document's from its creation: no edit writes
    // one.
    if matches!(node, Node::World) {
        return Err(EditError::WorldIsUndeletable { node: spoken() });
    }
    // A re-point writes the node's slots again as they stood.
    let kept = match (writes, doc.nodes.get(&id)) {
        (Writes::Reads, Some(held)) => deleted_reads(doc, held),
        _ => BTreeSet::new(),
    };
    check_node_slots(new, doc, id, node, &kept)?;
    if let Some((_, line)) = new.axis_line(node)
        && let Some(reader) = node.line_reader()
        && let Some(fault) = new
            .line_shape_fault(line)
            .or_else(|| new.line_fault(id, node))
    {
        return Err(EditError::AxisLine {
            node: spoken(),
            reader,
            fault,
        });
    }
    if let Node::Place { source, .. } = node
        && new.source(source.read).is_none()
    {
        return Err(EditError::PlacementReadsNoSource {
            node: spoken(),
            read: new.spoken_var(source.read),
        });
    }
    // D10 `[placement.spaces]`: a node written whole reads one space,
    // decided from the recipe. A re-point is held to the same rule at
    // the door ([`door`]), where a re-target is told apart.
    if let Writes::Node = writes
        && let Some((a, b)) = new.space_fault_of(node)
    {
        return Err(EditError::SpaceMismatch {
            node: spoken(),
            a: Box::new(new.spoken_space(a)),
            b: Box::new(new.spoken_space(b)),
        });
    }
    let program = match node {
        Node::Profile(p) => Some(p.door_fault()),
        Node::Path(p) => Some(p.path_fault()),
        _ => None,
    };
    if let Some(program) = program {
        program.map_err(|refusal| EditError::ProfileProgramRefused {
            node: spoken(),
            refusal: Box::new(refusal),
        })?;
    }
    Ok(())
}

/// **[`DocEdit::SetParam`] at an operand** (DM6): `read` lowered as an
/// insert lowers it ([`lower_seat`]) and written over the node's read,
/// under every check the insert door makes of a node ([`write_reads`]).
/// The read held is replaced whole, its role and its indices with it. A
/// role at a seat that reads no pose is refused by the kind it yields,
/// and an index at one that reads no body as a slot the node does not
/// have.
fn set_operand<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    reported: &mut Vec<Maintenance>,
    node: RecipeNodeId,
    slot: crate::OperandSlot,
    read: &crate::SeatRead,
    fresh: &[FreshEntry],
) -> Result<EditRecord, EditError> {
    let Some(current) = new.nodes.get(&node).cloned() else {
        return Err(EditError::UnknownNode {
            id: SpokenNode::absent(node),
        });
    };
    if !current.operand_rows().iter().any(|(at, _)| *at == slot) {
        return Err(EditError::UnknownSlot {
            id: doc.spoken(node),
            slot: SlotId::Operand(slot),
        });
    }
    let spoken = || doc.spoken(node);
    let (read, role, indices) = read.parts();
    // An index may read a deleted variable that the node reads already.
    let lowering = Lowering::start(new, fresh)?.rewriting(doc, &current);
    let mut rewritten = current;
    if let Some(held) = rewritten.seat_role_mut(slot) {
        *held = role;
    }
    if let Some(body) = rewritten.body_read_mut(slot) {
        // As many as are written, which is what the seat's kind asks; each
        // is lowered below, after the read, as an insert's is.
        body.at = vec![VarId::new(0, 0); indices.len()];
    } else if !indices.is_empty() {
        return Err(EditError::UnknownSlot {
            id: spoken(),
            slot: SlotId::Index { seat: slot, k: 0 },
        });
    }
    let plain = rewritten.seat_kind(slot);
    let var = lower_seat(new, &lowering, &spoken, slot, (read, role), plain)?;
    for (at, held) in rewritten.operand_rows_mut() {
        if at == slot {
            *held = var;
        }
    }
    let indices = (indices.iter().enumerate())
        .map(|(k, index)| {
            let slot = SlotId::Index { seat: slot, k };
            lower_index(new, &lowering, &spoken(), slot, index)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(body) = rewritten.body_read_mut(slot) {
        body.at = indices;
    }
    let record = write_reads(doc, new, reported, node, rewritten)?;
    Ok(EditRecord {
        fresh: lowering.finish(new)?,
        ..record
    })
}

/// **Every line of `new` that a section is turned about can be its
/// axis** ([`crate::LineFault`]): what an edit of a profile a line
/// is of is held to, the nodes that read the line being others.
fn check_lines<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &Doc<P>,
) -> Result<(), EditError> {
    new.first_line_fault()
        .map_or(Ok(()), |(at, reader, fault)| {
            Err(EditError::AxisLine {
                node: before.spoken(at),
                reader,
                fault,
            })
        })
}

/// **The profile an edit took `piece` from**: the one that drew it
/// before, where none draws it now. The edit dropped the piece's step,
/// deleted the profile, or kept the step and left it drawing no such
/// piece.
fn taken_from<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &Doc<P>,
    piece: &crate::DrawnPiece,
) -> Option<SpokenNode> {
    if new.profile_drawing(piece).is_some() {
        return None;
    }
    before.profile_drawing(piece).map(|was| before.spoken(was))
}

/// **Every node the edit left turning about a piece no profile draws**
/// ([`Maintenance::StrandedAxis`]), in document order. An edit that keeps
/// the piece's step and stops drawing the piece is refused
/// ([`check_lines`]) and so reports none.
fn stranded_axes<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &Doc<P>,
) -> Vec<Maintenance> {
    new.nodes
        .iter()
        .filter_map(|(&id, node)| {
            let piece = new.axis_line(node)?.1.piece()?;
            Some(Maintenance::StrandedAxis {
                node: before.spoken(id),
                of: taken_from(before, new, piece)?,
                piece: piece.clone(),
            })
        })
        .collect()
}

/// **Every strut end the edit left on a piece no profile draws**
/// ([`Maintenance::StrandedStrut`]), in document order.
fn stranded_struts<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &Doc<P>,
) -> Vec<Maintenance> {
    let mut out = Vec::new();
    for (&id, node) in new.nodes.iter() {
        for (strut, section, end) in strut_ends(node) {
            let piece = end.piece();
            if let Some(of) = taken_from(before, new, piece) {
                out.push(Maintenance::StrandedStrut {
                    node: before.spoken(id),
                    strut,
                    section,
                    of,
                    piece: piece.clone(),
                });
            }
        }
    }
    out
}

/// Every strut end of a loft's match, with its strut's place in the list
/// and its section; none for any other node.
fn strut_ends<P>(
    node: &Node<P>,
) -> impl Iterator<Item = (usize, usize, &crate::LoftStrutEnd<VarId>)> {
    let struts = node.loft_match().map_or(&[][..], crate::LoftMatch::struts);
    struts.iter().enumerate().flat_map(|(strut, listed)| {
        let ends = listed.ends.iter().enumerate();
        ends.map(move |(section, end)| (strut, section, end))
    })
}

/// **A strut end that `node` writes on a piece its profile does not
/// draw** ([`LoftFault::StrutUndrawn`]), `held` being the node as it
/// stood: an end on a piece that the loft already ended a strut on was not
/// written here, so a loft that an edit of a profile stranded takes every
/// other edit still.
fn undrawn_strut<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: &Node<P>,
    held: Option<&Node<P>>,
) -> Option<LoftFault> {
    strut_ends(node).find_map(|(strut, section, end)| {
        let piece = end.piece();
        let astray = doc.profile_of_step(piece.step).is_some()
            && doc.profile_drawing(piece).is_none()
            && !held
                .into_iter()
                .flat_map(strut_ends)
                .any(|(_, _, was)| was.piece() == piece);
        astray.then(|| LoftFault::StrutUndrawn {
            strut,
            section,
            piece: piece.clone(),
        })
    })
}

/// **The slot door's common half on an operand** (DM6: no edit infers
/// a re-point): `rewritten` is the node `id` with the reads its edit
/// named in full, each already lowered at its seat's kind
/// ([`lower_operand`]). It passes every check the insert door makes of
/// a node ([`check_written_node`]), acyclicity over reads, and, but
/// for a placement's re-target, one space over its reads (held at the
/// [`door`]), and the
/// root list follows the moved reads. The write reports, and never
/// refuses, the payload names it strands: a name whose minting node is
/// no longer upstream of the node that carries it
/// ([`Maintenance::Strand`] with [`Took::Reach`]).
fn write_reads<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    reported: &mut Vec<Maintenance>,
    id: RecipeNodeId,
    rewritten: Node<P>,
) -> Result<EditRecord, EditError> {
    check_written_node(doc, new, id, &rewritten, Writes::Reads)?;
    new.nodes_mut().insert(id, rewritten);
    check_acyclic(new, Some(id))?;
    // A profile re-pointed to another frame leaves the coordinates a
    // line turned about was in.
    check_lines(doc, new)?;
    reported.extend(stranded_by_repoint(doc, new, id));
    Ok(EditRecord {
        minted: None,
        minted_constraints: Vec::new(),
        minted_var: None,
        structural: true,
        fresh: Vec::new(),
        outputs: Vec::new(),
    })
}

/// **The names a re-point of `id`'s reads strands**: for `id` and every
/// node downstream of it in `new`, each payload name it carries whose
/// minting node was upstream of it in `before` and is not in `new`; then
/// each name of a selection whose body is `id` or downstream of it,
/// read or not, or which `id` or a node downstream of it reads, that
/// its body cannot reach in `new` — the body's
/// operation or upstream of it — where it could in `before`, or, for a
/// selection the edit authored at `id`, where the read it replaced
/// there could. Payload rows in document order, within a node in
/// [`Node::payload_names`]' order; then selection rows; then the
/// appearance keys read in such a body, in key order.
/// **Whether a re-point took `name` out of reach**: a node that it or a
/// name it carries was minted at was reached before the edit (`was`) and is
/// not after it (`now`). A name an instance marked is reached where the
/// instance is.
fn taken_out_of_reach<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    was: &std::collections::BTreeSet<RecipeNodeId>,
    now: &std::collections::BTreeSet<RecipeNodeId>,
    name: &StableName,
) -> bool {
    (before.spells(name).nodes.iter()).any(|node| was.contains(node) && !now.contains(node))
}

fn stranded_by_repoint<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &Doc<P>,
    id: RecipeNodeId,
) -> Vec<Maintenance> {
    let reach = |doc: &Doc<P>, var: VarId| -> Option<std::collections::BTreeSet<RecipeNodeId>> {
        let at = doc.read_operation(var)?;
        let mut reach = crate::doc::strict_ancestors(doc, at);
        reach.insert(at);
        Some(reach)
    };
    let mut selections: Vec<VarId> = Vec::new();
    let mut rows = Vec::new();
    for (&carrier, node) in new.nodes.iter() {
        let names = node.payload_names();
        if names.is_empty() {
            continue;
        }
        let after = crate::doc::strict_ancestors(new, carrier);
        if carrier != id && !after.contains(&id) {
            continue;
        }
        let was = crate::doc::strict_ancestors(before, carrier);
        for name in names {
            if taken_out_of_reach(before, &was, &after, name) {
                rows.push(Maintenance::Strand {
                    node: before.spoken(carrier),
                    name: before.spoken_name(name),
                    took: Took::Reach,
                });
            }
        }
    }
    for (&var, held) in new.vars() {
        if held.def().select().is_none() {
            continue;
        }
        let Some(at) = new.read_operation(var) else {
            continue;
        };
        if at == id || crate::doc::strict_ancestors(new, at).contains(&id) {
            selections.push(var);
        }
    }
    for (&reader, node) in new.nodes.iter() {
        if reader != id && !crate::doc::strict_ancestors(new, reader).contains(&id) {
            continue;
        }
        for (_, var) in node.operand_rows() {
            if new.selection(var).is_some() && !selections.contains(&var) {
                selections.push(var);
            }
        }
    }
    for var in selections {
        let (Some(select), Some(after)) = (new.selection(var), reach(new, var)) else {
            continue;
        };
        // A selection this edit authored at `id` is held to the read
        // it replaced there: a name that read could reach and this one
        // cannot is one the edit took. A name no read there ever
        // reached is evaluation's to refuse, as at the insert door; and
        // one the replaced selection did not hold was never read in its
        // body, so nothing took it from there.
        let replaced = || {
            let slot = new
                .nodes
                .get(&id)?
                .operand_rows()
                .into_iter()
                .find(|(_, v)| *v == var)?
                .0;
            let old = before
                .nodes
                .get(&id)?
                .operand_rows()
                .into_iter()
                .find(|(at, _)| *at == slot)?
                .1;
            Some(old)
        };
        let old = match before.selection(var) {
            Some(_) => Some(var),
            None => replaced(),
        };
        let Some((old, was)) = old.and_then(|old| Some((old, reach(before, old)?))) else {
            continue;
        };
        let held_there = |name: &StableName| {
            before
                .selection(old)
                .is_none_or(|select| select.names.contains(name))
        };
        for name in select.names.iter().filter(|name| held_there(name)) {
            if taken_out_of_reach(before, &was, &after, name) {
                rows.push(Maintenance::StrandedSelection {
                    var: new.spoken_var(var),
                    readers: selection_readers(before, new, var),
                    name: before.spoken_name(name),
                    took: Took::Reach,
                });
            }
        }
    }
    // An appearance key is read in its body read as a selection is
    // (NAMES N1), so a re-point upstream of that read takes its name
    // out of reach the same way.
    for key in new.appearance().keys() {
        let (Some(at), Some(after), Some(was)) = (
            new.read_operation(key.at),
            reach(new, key.at),
            reach(before, key.at),
        ) else {
            continue;
        };
        if (at == id || crate::doc::strict_ancestors(new, at).contains(&id))
            && taken_out_of_reach(before, &was, &after, &key.name)
        {
            rows.push(Maintenance::StrandedAppearance {
                body: new.spoken_var(key.at),
                name: before.spoken_name(&key.name),
                took: Took::Reach,
            });
        }
    }
    rows
}

/// Reject cycles in the recipe DAG (spec D3/D6): a loop of reads
/// ([`Doc::read_loop`], the walk the load door asks too), named by
/// `edited` where it is on the loop.
fn check_acyclic<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    edited: Option<RecipeNodeId>,
) -> Result<(), EditError> {
    match doc.read_loop(edited, None, false) {
        Some(found) => Err(loop_refusal(found, |at| doc.spoken(at))),
        None => Ok(()),
    }
}

/// **The refusal of a loop of reads**, in the words every door gives
/// it: a loop of reads alone is [`EditError::WouldCycle`], one a space
/// read by name closes [`EditError::ReadsItsReader`], each at the node
/// [`Doc::read_loop`] names, spoken by `spoken`.
fn loop_refusal(
    found: crate::doc::ReadLoop,
    spoken: impl Fn(RecipeNodeId) -> SpokenNode,
) -> EditError {
    match found {
        crate::doc::ReadLoop::Reads(at) => EditError::WouldCycle { at: spoken(at) },
        crate::doc::ReadLoop::Space(at) => EditError::ReadsItsReader { at: spoken(at) },
    }
}

/// **The loop refusal an edit after which `node` reads `read` would
/// meet**, or `None`: the variant and the node the edit door's own
/// classification gives ([`EditError::WouldCycle`],
/// [`EditError::ReadsItsReader`]), asked of `doc` as it would be were
/// `node` to read `read` besides what it reads now — the edge such an
/// edit adds, and every loop it could close passes through it. A pick
/// asks it before the write that answers it exists: a face whose chart
/// is read off an evaluation, at the commit.
#[must_use]
pub fn reading_refusal<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
    read: RecipeNodeId,
) -> Option<EditError> {
    doc.read_loop(Some(node), Some((node, read)), true)
        .map(|found| loop_refusal(found, |at| doc.spoken(at)))
}

/// **The node an edit writes in place**, whose refusals it names
/// first: the node of a [`DocEdit::SetParam`] (a re-target too), a
/// [`DocEdit::SetMembers`], a [`DocEdit::SetLoftSections`], a
/// [`DocEdit::SetDrawnOn`] or a [`DocEdit::SetShellOpen`]. Every other edit names none.
fn edited_node<P: crate::program::ProfilePayload>(edit: &DocEdit<P>) -> Option<RecipeNodeId> {
    match edit {
        DocEdit::SetParam { node, .. }
        | DocEdit::SetMembers { node, .. }
        | DocEdit::SetLoftSections { node, .. }
        | DocEdit::SetDrawnOn { node, .. }
        | DocEdit::SetShellOpen { node, .. } => Some(*node),
        _ => None,
    }
}

/// **What [`Recording::measure`] inserted**: the measures, one per
/// primitive in order, and each one's output in the same order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measured {
    /// The `Measure` nodes, one per primitive.
    pub measures: Vec<RecipeNodeId>,
    /// Each measure's output, the observed scalar it defines.
    pub outputs: Vec<VarId>,
}

impl Recording<'_, crate::ProfileProgram> {
    /// **A profile drawn on a face** (D10 `[placement]`;
    /// `REFERENCES.md` DM1): `loops` drawn on the face's chart, the frame
    /// a plane placement onto `face` of `body` gives under `on`'s
    /// orientation, spin and slides
    /// ([`chart_on_face`]), tracing `on`'s faces of that body's space, as
    /// one profile node in that space. Nothing is placed. An orientation
    /// `None` is the one nearest the face, read off the face as it stands
    /// under `opts` and written into the recipe. A sweep
    /// of the profile by a signed depth is a boss above the face or a
    /// pocket's tool into it.
    ///
    /// # Errors
    ///
    /// The insert door's refusal.
    pub fn draw_on_face(
        &mut self,
        body: crate::BodyRead<Formula>,
        face: crate::StableName,
        loops: Vec<crate::LoopEntry<Formula>>,
        on: OnFace,
        (opts, cancel): (&crate::EvalOptions, &crate::CancelToken),
    ) -> Result<RecipeNodeId, EditError> {
        let ev = on.orient.is_none().then(|| self.evaluated(opts, cancel));
        let frame = chart_on_face(self.doc(), ev.as_ref(), body, face, &on, self.tol());
        self.insert(Node::Profile(crate::ProfileProgram {
            loops,
            ids: Vec::new(),
            on: Some(crate::DrawnOn {
                frame,
                faces: on.traced,
            }),
        }))
    }

    /// **Add `mate` to `placement`'s bundle, as a gesture**: the edit
    /// [`DocEdit::AddConstraint`] writes, read off the copy's geometry
    /// where the copy stands (D10 `[placement.values]`, "the gesture
    /// writes the one nearest where the copy stands"):
    ///
    /// - the chart's mate ([`crate::mate::pin::chart_mate`]), its
    ///   orientation unwritten ([`crate::mate::Mating::orient`] `None`),
    ///   is written the seat's ([`crate::mate::seat::seated`]); a written
    ///   one is kept, and any other mate's unwritten one is the identity;
    /// - its slides are the ones it leaves read off the geometry: the
    ///   structural door's bundle is tried first, and where its slides do
    ///   not span what the mate leaves, the bundle is written again
    ///   ([`DocEdit::SetConstraints`], every kept constraint under its own
    ///   id) with the slides that solve's refusal names
    ///   ([`crate::NoChartWhy::SlidesDoNotSpan`], the slides
    ///   [`crate::mate::turn::slides_left_along`] picks), each value along
    ///   them kept and the rest reported dropped;
    /// - each constant on a freedom new to the bundle, or read through a
    ///   chart the mate changes, is written the number it reads where the
    ///   copy stands seated ([`crate::mate::seat::Seat::read`]) where it
    ///   is not the number written within the band, so the copy moves
    ///   the least way that makes the mate hold; a number the bundle
    ///   held so re-written is reported
    ///   ([`Maintenance::ValueRemeasured`]); a named variable or an
    ///   expression is kept as written
    ///   ([`crate::mate::seat::keeps_as_written`]).
    ///
    /// The evaluation reads the copy under `opts`. Answers the
    /// constraints it minted, the mate's first.
    ///
    /// # Errors
    ///
    /// As [`DocEdit::AddConstraint`]'s, and [`EditError::SeatUnread`]
    /// where the chart's orientation is unwritten and the seat reads
    /// none.
    pub fn constrain(
        &mut self,
        placement: RecipeNodeId,
        mate: impl Into<crate::mate::Mating>,
        opts: &crate::EvalOptions,
        cancel: &crate::CancelToken,
    ) -> Result<Vec<crate::node::ConstraintId>, EditError> {
        self.rebundle_by_geometry(placement, Some(mate.into()), None, (opts, cancel))
    }

    /// **Take `constraint` out of `placement`'s bundle, as a gesture**:
    /// [`DocEdit::RemoveConstraint`]'s bundle, its slides read off the
    /// copy's geometry as [`Self::constrain`] reads them. Answers the
    /// constraints it minted.
    ///
    /// # Errors
    ///
    /// As [`DocEdit::RemoveConstraint`]'s.
    pub fn remove_mate(
        &mut self,
        placement: RecipeNodeId,
        constraint: crate::node::ConstraintId,
        opts: &crate::EvalOptions,
        cancel: &crate::CancelToken,
    ) -> Result<Vec<crate::node::ConstraintId>, EditError> {
        self.rebundle_by_geometry(placement, None, Some(constraint), (opts, cancel))
    }

    /// **Place a fresh copy of `source` into `target` on `mates`, as a
    /// gesture** (D10 `[placement.values]`): the copy stands where its
    /// source's own coordinates put it, at the identity, so the chart's
    /// mate ([`crate::mate::pin::chart_mate`]), its orientation unwritten,
    /// is written the seat's there ([`crate::mate::seat::seated`], as
    /// [`nearest_to_face`] is), its slides are read off the geometry
    /// under the orientation written ([`crate::mate::seat::Seat::along`]),
    /// and every freedom is the constant `0`
    /// ([`crate::mate::Placed::of_along`]): the copy stands at the
    /// chart's zero, as a profile drawn on a face at
    /// [`OnFace::nearest`] does. Every other mate's unwritten
    /// orientation is the identity. The evaluation reads the copy under
    /// `opts`. Answers the placement.
    ///
    /// # Errors
    ///
    /// The insert door's refusals, [`DocEdit::SetConstraints`]'s, and
    /// [`EditError::SeatUnread`] where the chart's orientation is
    /// unwritten and the seat reads none.
    pub fn place_mated(
        &mut self,
        source: impl Into<crate::BodyRead<Formula>>,
        target: impl Into<crate::Operand>,
        mates: Vec<crate::mate::Mating>,
        (opts, cancel): (&crate::EvalOptions, &crate::CancelToken),
    ) -> Result<RecipeNodeId, EditError> {
        use crate::mate::{Placed, pin, seat};
        let placement = self.insert(Node::place(source, target, crate::mate::stand().bundle()))?;
        let identity: Vec<crate::mate::Mate<Formula>> = mates
            .iter()
            .map(|m| m.clone().oriented(crate::Orientation::IDENTITY))
            .collect();
        let chart = pin::chart_mate(self.doc(), &identity);
        let (orient, along) = match chart {
            Some(k) => {
                let ev = self.evaluated(opts, cancel);
                let seated = seat::seat(self.doc(), &ev, placement, &identity, self.tol);
                let orient = mates[k].orient().or(seated.as_ref().and_then(|s| s.orient));
                let Some(orient) = orient else {
                    let bundle = Placed::of(self.doc(), identity, Vec::new()).bundle();
                    return Err(self.seat_unread(
                        placement,
                        &DocEdit::SetConstraints {
                            placement,
                            constraints: bundle,
                            fresh: Vec::new(),
                        },
                    ));
                };
                (Some(orient), seated.and_then(|s| s.along(Some(orient))))
            }
            None => (None, None),
        };
        let mates: Vec<crate::mate::Mate<Formula>> = mates
            .into_iter()
            .enumerate()
            .map(|(k, m)| match orient {
                Some(o) if chart == Some(k) => m.oriented(o),
                _ => m.oriented(crate::Orientation::IDENTITY),
            })
            .collect();
        let constraints = Placed::of_along(self.doc(), mates, Vec::new(), along).bundle();
        self.apply(DocEdit::SetConstraints {
            placement,
            constraints,
            fresh: Vec::new(),
        })?;
        Ok(placement)
    }

    /// **The gesture's refusal where the seat reads no orientation**,
    /// ending the action: the door's own refusal of `raw` (the edit the
    /// gesture would write under the identity) where it refuses it, so
    /// a bundle that does not write says why; otherwise
    /// [`EditError::SeatUnread`].
    fn seat_unread(
        &mut self,
        placement: RecipeNodeId,
        raw: &DocEdit<crate::ProfileProgram>,
    ) -> EditError {
        let refusal = match apply_spaced(self.doc(), raw, None, self.tol) {
            Err(refused) => refused,
            Ok(_) => EditError::SeatUnread {
                node: self.doc().spoken(placement),
            },
        };
        self.end(refusal)
    }

    /// [`Self::constrain`] and [`Self::remove_mate`]: the structural
    /// door's bundle where its slides span, and otherwise the bundle
    /// with the slides the solve names; an added mate's orientation and
    /// constants read off the seat ([`Self::constrain`],
    /// [`reread_seated`]).
    fn rebundle_by_geometry(
        &mut self,
        placement: RecipeNodeId,
        added: Option<crate::mate::Mating>,
        removed: Option<crate::node::ConstraintId>,
        (opts, cancel): (&crate::EvalOptions, &crate::CancelToken),
    ) -> Result<Vec<crate::node::ConstraintId>, EditError> {
        use crate::mate::{Mate, pin, seat};
        self.open()?;
        let held = held_bundle(self.doc(), self.doc(), placement);
        let held = held.map_err(|e| self.end(e))?;
        let held_mates: Vec<(crate::node::ConstraintId, Mate<Formula>)> = held
            .iter()
            .filter_map(|c| c.mate().map(|m| (c.id, written_mate(m))))
            .collect();
        let held_chart =
            pin::chart_mate(self.doc(), held_mates.iter().map(|(_, m)| m)).map(|k| held_mates[k].0);
        // The copy where it stands now, read once and only where the seat
        // is asked.
        let read = std::cell::OnceCell::new();
        let added = match added {
            Some(mating) => {
                let candidate = mating.clone().oriented(crate::Orientation::IDENTITY);
                if mating.orient().is_none()
                    && held_chart.is_none()
                    && pin::chart_mate(self.doc(), [&candidate]).is_some()
                {
                    let mates: Vec<Mate<Formula>> = held_mates
                        .iter()
                        .map(|(_, m)| m.clone())
                        .chain([candidate])
                        .collect();
                    let ev = self.standing(&read, (opts, cancel));
                    let seated = seat::seat(self.doc(), ev, placement, &mates, self.tol);
                    let Some(orient) = seated.and_then(|s| s.orient) else {
                        let raw = DocEdit::AddConstraint {
                            placement,
                            mate: Box::new(mating.oriented(crate::Orientation::IDENTITY)),
                            fresh: Vec::new(),
                        };
                        return Err(self.seat_unread(placement, &raw));
                    };
                    Some(mating.oriented(orient))
                } else {
                    Some(candidate)
                }
            }
            None => None,
        };
        let raw = match (&added, removed) {
            (Some(mate), _) => DocEdit::AddConstraint {
                placement,
                mate: Box::new(mate.clone()),
                fresh: Vec::new(),
            },
            (None, Some(constraint)) => DocEdit::RemoveConstraint {
                placement,
                constraint,
            },
            (None, None) => unreachable!("a gesture adds a mate or takes one out"),
        };
        let tried = apply_spaced(self.doc(), &raw, None, self.tol);
        let tried = tried.map_err(|e| self.end(e))?;
        let solved = self.solved(&tried.doc, opts, cancel);
        let along = match crate::SolvedPoses::of(&tried.doc, &solved).fault(placement) {
            Some(crate::MateFault::NoChart {
                why: crate::NoChartWhy::SlidesDoNotSpan { write, .. },
                ..
            }) => Some(*write),
            _ => None,
        };
        let adding = added.is_some();
        let doc = self.doc();
        let mut reported = Vec::new();
        let removed: Vec<_> = removed.into_iter().collect();
        let whole = rebundled(doc, doc, &mut reported, placement, added, &removed, along);
        let mut whole = whole.map_err(|e| self.end(e))?;
        // An added mate's constants: each on a freedom new to the bundle,
        // or read through a chart the mate changes, is read where the
        // copy stands seated.
        let doc = self.doc();
        let mates: Vec<(crate::node::ConstraintId, &Mate<Formula>)> = whole
            .iter()
            .filter_map(|c| c.mate().map(|m| (c.id, m)))
            .collect();
        let chart = pin::chart_mate(doc, mates.iter().map(|&(_, m)| m)).map(|k| mates[k]);
        let chart_kept = chart.map(|(id, _)| id) == held_chart;
        let chart_orient = chart.map(|(_, m)| m.orient());
        let reread: Vec<bool> = whole
            .iter()
            .map(|c| {
                adding
                    && c.value().is_some()
                    && (!held.iter().any(|h| h.id == c.id)
                        || !seat::keeps_as_written(doc, placement, c.id, chart_kept))
            })
            .collect();
        let (moved, remeasured) = if reread.contains(&true) {
            let ev = self.standing(&read, (opts, cancel));
            let read = Reread {
                held: &held,
                reread: &reread,
                chart_orient,
            };
            reread_seated(self.doc(), ev, placement, &mut whole, read, self.tol)
        } else {
            (false, Vec::new())
        };
        if along.is_none() && !moved {
            let minted = tried.record.minted_constraints.clone();
            self.take(raw, tried);
            return Ok(minted);
        }
        let edit = DocEdit::SetConstraints {
            placement,
            constraints: whole,
            fresh: Vec::new(),
        };
        let applied = apply_spaced(self.doc(), &edit, None, self.tol);
        let mut applied = applied.map_err(|e| self.end(e))?;
        applied.maintenance.extend(reported);
        applied.maintenance.extend(remeasured);
        let minted = applied
            .record
            .minted_constraints
            .iter()
            .copied()
            .filter(|id| !held.iter().any(|c| c.id == *id))
            .collect();
        self.take(edit, applied);
        Ok(minted)
    }

    /// The document as it stands now, evaluated: what it is served from
    /// ([`Self::served_from`]) while no edit is made and it holds every
    /// node of the document, and otherwise its own evaluation
    /// ([`Self::evaluated`]), run once into `read`.
    fn standing<'r>(
        &'r self,
        read: &'r std::cell::OnceCell<crate::Evaluation<f64>>,
        (opts, cancel): (&crate::EvalOptions, &crate::CancelToken),
    ) -> &'r crate::Evaluation<f64> {
        let held = |ev: &crate::Evaluation<f64>, id| {
            !matches!(ev.stand(id), Err(crate::NodeStanding::NotInDocument { .. }))
        };
        match self.served {
            Some(ev)
                if self.is_empty()
                    && self
                        .doc()
                        .nodes
                        .iter()
                        .all(|(&id, node)| node.is_space() || held(ev, id)) =>
            {
                ev
            }
            _ => read.get_or_init(|| self.evaluated(opts, cancel)),
        }
    }

    /// The document as it stands now, evaluated under `opts`.
    fn evaluated(
        &self,
        opts: &crate::EvalOptions,
        cancel: &crate::CancelToken,
    ) -> crate::Evaluation<f64> {
        self.solved(self.doc(), opts, cancel)
    }

    /// `doc` evaluated, or, where the run stopped, as much of it as
    /// settled: a gesture reads where a copy stands, and where the run
    /// did not get to it the gesture refuses as it does where nothing
    /// stands there.
    fn solved(
        &self,
        doc: &Doc<crate::ProfileProgram>,
        opts: &crate::EvalOptions,
        cancel: &crate::CancelToken,
    ) -> crate::Evaluation<f64> {
        let served = self.served.map(|ev| ev as &dyn crate::PriorRun<f64>);
        crate::evaluate(doc, served, cancel, opts, self.tol)
            .unwrap_or_else(|stopped| stopped.settled_alone())
    }
}

/// **The face's chart a profile drawn on `face` of `body` under `on`
/// stands on** ([`crate::pose::PoseDef::FaceChart`]), as an operand: the
/// frame [`Recording::draw_on_face`] draws on, and the one a reader that
/// reads it before anything is drawn there reads (a trace shown before
/// the gesture commits), so the two cannot differ. Its orientation is
/// `on`'s, or where `on` writes none the one nearest the face read off
/// `ev` ([`nearest_to_face`]); where the face does not read there (or no
/// evaluation is given), the identity, which the chart's own read then
/// refuses typed at evaluation, in that read's words.
#[must_use]
pub fn chart_on_face(
    doc: &Doc<crate::ProfileProgram>,
    ev: Option<&crate::Evaluation<f64>>,
    body: crate::BodyRead<Formula>,
    face: crate::StableName,
    on: &OnFace,
    tol: Tol,
) -> crate::Operand {
    let orient = on.orient.unwrap_or_else(|| {
        ev.and_then(|ev| nearest_to_face(doc, ev, &body, &face, tol).ok())
            .unwrap_or(crate::Orientation::IDENTITY)
    });
    crate::Operand::Pose(Box::new(crate::pose::PoseDef::FaceChart {
        face: crate::Operand::select(body, vec![face]),
        orient,
        spin: on.spin.clone(),
        slides: on.slides.clone(),
    }))
}

/// **Why no orientation reads off a face** ([`nearest_to_face`]).
#[derive(Debug)]
pub enum FaceUnread {
    /// The body is read through no node or variable.
    NoBody,
    /// The body is one member of a family, and the evaluation holds no
    /// face of that member under the name.
    NoMember,
    /// The face's own read refused.
    Face(crate::InterrogateError),
    /// The face's normal is no direction the band mints.
    Normal,
}

impl crate::Say for FaceUnread {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NoBody => f.write_str("the face is read through no node of the document"),
            Self::NoMember => f.write_str("the family has no such face at the member read"),
            Self::Face(e) => say!(f, Said(&e, by)),
            Self::Normal => f.write_str("the face's normal is no direction the tolerance mints"),
        }
    }
}

/// Its sentence, each node said by tag.
impl core::fmt::Display for FaceUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for FaceUnread {}

/// **The orientation nearest where a profile on `face` of `body`
/// stands**: the seat's ([`crate::mate::seat::seated`]) of the
/// profile's `z` onto the face's outward normal, read off the face in
/// `ev`, an evaluation of `doc`, the profile standing at the identity:
/// the orientation nearest the least turn carrying `z` onto the
/// normal, or on a face whose normal stands within the band of `−z`
/// (where that turn is undetermined), the one nearest the identity
/// that puts `z` down it. The drawn-on-face gesture's orientation
/// ([`chart_on_face`]).
///
/// # Errors
///
/// [`FaceUnread`] where the face does not read in `ev`, or its normal
/// is no direction `tol`'s band mints.
pub fn nearest_to_face(
    doc: &Doc<crate::ProfileProgram>,
    ev: &crate::Evaluation<f64>,
    body: &crate::BodyRead<Formula>,
    face: &crate::StableName,
    tol: Tol,
) -> Result<crate::Orientation, FaceUnread> {
    let at = match &body.read {
        crate::Operand::Output { node, port } => doc
            .output(*node, *port)
            .map_or(crate::At::Node(*node), crate::At::Read),
        crate::Operand::Node(node) => crate::At::Node(*node),
        crate::Operand::Var(var) => crate::At::Read(*var),
        _ => return Err(FaceUnread::NoBody),
    };
    // A member's face is named by the member's own name: the family's
    // table names it otherwise.
    let family_name;
    let face = if body.is_indexed() {
        family_name = body
            .written_member(doc)
            .and_then(|member| crate::names::family_entity(ev, at, &member, face))
            .ok_or(FaceUnread::NoMember)?;
        &family_name
    } else {
        face
    };
    let pose = crate::names::interrogate::face_frame(ev, at, face).map_err(FaceUnread::Face)?;
    let outward = geom_brep::OutwardNormal::from_chart(pose.axis, pose.sense).vec();
    geom_core::Band::linear(tol)
        .ok()
        .and_then(|band| {
            crate::mate::seat::seated(
                geom_core::RigidMotion::identity(),
                geom_core::linalg::Vec3::new(0.0, 0.0, 1.0),
                outward,
                band,
                tol,
            )
        })
        .ok_or(FaceUnread::Normal)
}

/// **Where a profile drawn on a face stands on it**
/// ([`Recording::draw_on_face`]): its chart's orientation (`None` the
/// one nearest the face), its spin about the face's outward normal and
/// its two slides ([`crate::pose::PoseDef::FaceChart`]), and the faces
/// of the face's body's space it traces ([`crate::DrawnOn::faces`]).
#[derive(Debug, Clone)]
pub struct OnFace {
    /// The orientation, `None` for the one nearest the face.
    pub orient: Option<crate::Orientation>,
    /// The spin (Angle).
    pub spin: Formula,
    /// The two slides (Length), along the target axes the orientation
    /// leaves ([`crate::mate::face_chart_slides`]).
    pub slides: [Formula; 2],
    /// The traced faces: `Face` selections of the face's body's space.
    pub traced: Vec<crate::Operand>,
}

impl OnFace {
    /// **At the face's chart's zero**: the nearest orientation, every
    /// value the constant `0`, tracing nothing.
    #[must_use]
    pub fn nearest() -> Self {
        Self {
            orient: None,
            spin: Formula::zero(crate::expr::Dimension::Angle),
            slides: [
                Formula::zero(crate::expr::Dimension::Length),
                Formula::zero(crate::expr::Dimension::Length),
            ],
            traced: Vec::new(),
        }
    }
}

/// [`fn@draw_on_face`]'s outcome: the action applied, and the profile
/// it inserted.
#[derive(Debug)]
pub struct DrawnOnFace {
    /// The document the action produced.
    pub doc: Doc<crate::ProfileProgram>,
    /// The edits that produce `doc` from the start.
    pub edits: Vec<DocEdit<crate::ProfileProgram>>,
    /// The maintenance they reported.
    pub maintenance: Vec<Maintenance>,
    /// The profile, drawn on the face's chart.
    pub profile: RecipeNodeId,
}

/// **A profile drawn on a face, as one action**
/// ([`Recording::draw_on_face`]): the door the library and the viewer
/// both draw on a face through.
///
/// # Errors
///
/// The insert door's refusal; the document is untouched.
#[allow(clippy::too_many_arguments)] // the gesture and its document
pub fn draw_on_face(
    doc: &Doc<crate::ProfileProgram>,
    body: crate::BodyRead<Formula>,
    face: crate::StableName,
    loops: Vec<crate::LoopEntry<Formula>>,
    on: OnFace,
    opts: &crate::EvalOptions,
    cancel: &crate::CancelToken,
    tol: Tol,
) -> Result<DrawnOnFace, EditError> {
    let mut action = Recording::start(doc, tol);
    let profile = action.draw_on_face(body, face, loops, on, (opts, cancel))?;
    let Recorded {
        doc,
        edits,
        maintenance,
        ..
    } = action.finish()?;
    Ok(DrawnOnFace {
        doc,
        edits,
        maintenance,
        profile,
    })
}

/// [`fn@measure`]'s outcome: the action applied, and what it inserted.
#[derive(Debug)]
pub struct MeasureOutcome<P: crate::program::ProfilePayload> {
    /// The document the action produced.
    pub doc: Doc<P>,
    /// The edits that produce `doc` from the start, one insert per
    /// measure.
    pub edits: Vec<DocEdit<P>>,
    /// The maintenance they reported.
    pub maintenance: Vec<Maintenance>,
    /// The measures and their outputs.
    pub measured: Measured,
}

/// **Measures, as one action** (E3, D10): one [`Node::Measure`] per
/// primitive, each defining one observed scalar ([`Recording::measure`]).
/// The edit list is the split's shape: the edits, and the document they
/// produce.
///
/// # Errors
///
/// The insert door's refusals; the document is untouched.
pub fn measure<P: Clone + crate::program::ProfilePayload, R: Clone + Into<crate::Operand>>(
    doc: &Doc<P>,
    primitives: &[crate::measure::MeasurePrimitive<R>],
    tol: Tol,
) -> Result<MeasureOutcome<P>, EditError> {
    let mut action = Recording::start(doc, tol);
    let measured = action.measure(primitives)?;
    let Recorded {
        doc,
        edits,
        maintenance,
        ..
    } = action.finish()?;
    Ok(MeasureOutcome {
        doc,
        edits,
        maintenance,
        measured,
    })
}

/// The nodes a cascading delete of `id` must remove — the GUI's
/// "delete with everything downstream" — ordered consumers first, `id`
/// last.
///
/// The set is `id` plus everything that reads it, directly or through
/// other readers: the closure of [`Doc::upstream`] in the consumer
/// direction, and of the spaces a node reads by name (a placement's
/// `target`, which is no input to its evaluation), so no node it leaves
/// standing reads one it removes. A [`DocEdit::DeleteNode`] of a read
/// node is accepted on its own and leaves its readers unresolved (D10);
/// this is the convenience that removes them with it. The order is the
/// reverse of the evaluation schedule's, so each delete in turn removes
/// a node nothing left standing reads; a `new_space()`, scheduled
/// nowhere, is last.
///
/// The answer is empty for an id the document does not hold.
pub fn cascade_delete_order<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    id: RecipeNodeId,
) -> Vec<RecipeNodeId> {
    walk_readers(doc, id, |_, _| true)
}

/// **The walk a delete of `id` takes over its readers**, the one both
/// deletes share ([`cascade_delete_order`] and
/// [`crate::continuation::splice`]): in evaluation order, each node that
/// reads a node the walk has taken — through [`Doc::upstream`] or a
/// space it reads by name, the edges of `Doc::inputs_of` — is handed
/// to `joins`, which is the walk's own stop, and is taken with
/// `id` where `joins` answers `true`. Answers the taken nodes in the
/// order the door accepts their deletes: consumers first, `id` last, a
/// `new_space()` (scheduled nowhere) after everything. Empty for an id
/// the document does not hold.
pub(crate) fn walk_readers<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    id: RecipeNodeId,
    mut joins: impl FnMut(RecipeNodeId, &Node<P>) -> bool,
) -> Vec<RecipeNodeId> {
    use std::collections::BTreeSet;
    let Some(root) = doc.node(id) else {
        return Vec::new();
    };
    let order = crate::eval::schedule::schedule(doc).order;
    let mut doomed: BTreeSet<RecipeNodeId> = BTreeSet::from([id]);
    for &n in &order {
        if doomed.contains(&n) {
            continue;
        }
        let Some(node) = doc.node(n) else { continue };
        let reads_a_doomed = doc
            .inputs_of(n, true)
            .into_iter()
            .any(|input| doomed.contains(&input));
        if reads_a_doomed && joins(n, node) {
            doomed.insert(n);
        }
    }
    let unscheduled = root.is_space().then_some(id);
    order
        .into_iter()
        .rev()
        .filter(|n| doomed.contains(n))
        .chain(unscheduled)
        .collect()
}

/// Apply one edit to a document — pure (spec D2): the input is
/// untouched, and the output is a function of `doc` and `edit`; on
/// acceptance a new value comes back with the [`EditRecord`] and the
/// maintenance reports ([`Applied::maintenance`]). All validation is
/// here — refs resolve, no cycles, dimension checks re-run on touched
/// expressions (spec D6), and a mate being inserted passes the solve's
/// own per-mate admission ([`EditError::MateRefused`]).
pub fn apply<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    edit: &DocEdit<P>,
    tol: Tol,
) -> Result<Applied<P>, EditError> {
    apply_with(doc, edit, tol)
}

/// **Replay one edit**: the edit through every door [`apply`] has —
/// no solve, no store. No edit records a frame and no maintenance
/// needs one (A11 (2)), so the edits ARE the log.
///
/// # Errors
///
/// [`apply`]'s.
pub fn apply_replayed<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    edit: &DocEdit<P>,
    tol: Tol,
) -> Result<Applied<P>, EditError> {
    apply_with(doc, edit, tol)
}

/// [`apply`] and [`apply_replayed`]: one door.
fn apply_with<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    edit: &DocEdit<P>,
    tol: Tol,
) -> Result<Applied<P>, EditError> {
    apply_spaced(doc, edit, repointed(edit), tol)
}

/// **The node `edit` re-points**, whose reads it rewrites in place:
/// a [`DocEdit::SetParam`] at an operand but a placement's `target`,
/// a [`DocEdit::SetMembers`], a [`DocEdit::SetLoftSections`], a
/// [`DocEdit::SetDrawnOn`], or a [`DocEdit::SetShellOpen`]. Such
/// a node is held to D10
/// `[placement.spaces]` as one written whole is. A re-target is not:
/// it is the one write that may leave reads in two spaces, reported
/// ([`Maintenance::StrandedSpace`]) and refused at evaluation.
fn repointed<P: crate::program::ProfilePayload>(edit: &DocEdit<P>) -> Option<RecipeNodeId> {
    match edit {
        DocEdit::SetParam {
            node,
            slot: SlotId::Operand(slot),
            ..
        } if *slot != crate::OperandSlot::Space => Some(*node),
        DocEdit::SetMembers { node, .. }
        | DocEdit::SetLoftSections { node, .. }
        | DocEdit::SetDrawnOn { node, .. }
        | DocEdit::SetShellOpen { node, .. } => Some(*node),
        _ => None,
    }
}

/// [`apply_with`], refusing a space fault the edit leaves on `held`
/// (the node it re-points), or none: a [`Recording`] holds its re-points
/// to the rule once, when the action ends ([`Recording::finish`]).
fn apply_spaced<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    edit: &DocEdit<P>,
    held: Option<RecipeNodeId>,
    tol: Tol,
) -> Result<Applied<P>, EditError> {
    let (doc, record, maintenance) = door(doc, held, edited_node(edit), |new, reported| {
        write_edit(doc, new, reported, edit, tol)
    })?;
    Ok(Applied {
        doc,
        record,
        maintenance,
    })
}

/// [`apply`] of the [`DocEdit::InsertNode`] of `node`, answering the
/// id it minted beside the [`Applied`]: the same door, with the id
/// in the type rather than in [`EditRecord::minted`]'s `Option`.
pub(crate) fn apply_insert<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    node: &Node<P::Authored, Formula>,
) -> Result<(Applied<P>, RecipeNodeId), EditError> {
    let (doc, minted, maintenance) =
        door(doc, None, None, |new, _| insert_into(doc, new, node, &[]))?;
    let id = minted.0;
    let applied = Applied {
        doc,
        record: inserted(minted),
        maintenance,
    };
    Ok((applied, id))
}

/// **Every edit door's frame**: `write` the edit into a copy of `doc`,
/// then hold the result to the backstops every edit answers to. The
/// input is untouched (spec D2).
fn door<P: Clone + crate::program::ProfilePayload, T>(
    doc: &Doc<P>,
    held: Option<RecipeNodeId>,
    edited: Option<RecipeNodeId>,
    write: impl FnOnce(&mut Doc<P>, &mut Vec<Maintenance>) -> Result<T, EditError>,
) -> Result<(Doc<P>, T, Vec<Maintenance>), EditError> {
    let mut new = doc.clone();
    // The report read at the door that made it: DM7's strands a delete
    // made, or the strands a reshaped program made. `DeleteNode` fills it, the only edit that removes
    // a node, and `SetProgram`, the only edit that drops a profile
    // step. `Rebind` moves references onto a live name at the author's
    // word and reports nothing.
    let mut reported: Vec<Maintenance> = Vec::new();
    let wrote = write(&mut new, &mut reported)?;
    // VR7, on EVERY arm: an anonymous variable goes with its reader, so
    // the edit that detached it removes it. The mint log keeps its id.
    for var in new.unread_anonymous_vars() {
        new.vars_mut().remove(&var);
        reported.push(Maintenance::AnonymousVarRemoved {
            var: doc.spoken_var(var),
            distribution: doc.free(var).and_then(FreeVar::distribution).copied(),
        });
    }
    // On EVERY arm: a sketched number goes with its profile, and a
    // drawing holds what the document does.
    for (var, profile) in new.orphaned_numbers() {
        new.vars_mut().remove(&var);
        new.var_names_mut().remove(&var);
        reported.push(Maintenance::SketchedNumberRemoved {
            var: doc.spoken_var(var),
            profile: doc.spoken(profile),
        });
    }
    new.drop_stale_drawings();
    // D10 `[repetition]`, on EVERY arm: a yield goes with its variable,
    // and the edit reports it (`Maintenance::YieldRemoved`).
    let gone: Vec<(VarId, crate::Index)> = new
        .vars
        .iter()
        .filter_map(|(&id, var)| {
            let index = var.def().index()?;
            let crate::IndexSeat::Binder { yields } = &index.seat else {
                return None;
            };
            yields
                .iter()
                .any(|y| !new.vars.contains_key(y))
                .then(|| (id, index.clone()))
        })
        .collect();
    for (id, mut index) in gone {
        if let crate::IndexSeat::Binder { yields } = &mut index.seat {
            for &y in yields.iter().filter(|y| !new.vars.contains_key(y)) {
                reported.push(Maintenance::YieldRemoved {
                    binder: doc.spoken_var(id),
                    var: doc.spoken_var(y),
                });
            }
            yields.retain(|y| new.vars.contains_key(y));
        }
        new.vars_mut()
            .insert(id, Var::written(crate::WrittenDef::Index(index)));
    }
    // D10 `[repetition]`, on EVERY arm: the yield rules' one home.
    yields_door(doc, &new)?;
    // D10 `[placement.spaces]`, on EVERY arm: the node an edit
    // re-points (`held`) is refused reading two spaces, as one written
    // whole is at its own door; any other node an edit left reading two
    // spaces — downstream of a re-target, or of a delete — is reported.
    // The document before is walked only when the one after has a
    // fault, so an edit that leaves none walks the recipe once.
    let faults = new.space_faults();
    let before: std::collections::BTreeSet<RecipeNodeId> = if faults.is_empty() {
        std::collections::BTreeSet::new()
    } else {
        doc.space_faults()
            .into_iter()
            .map(|(id, _, _)| id)
            .collect()
    };
    for (node, a, b) in faults {
        if held == Some(node) {
            return Err(EditError::SpaceMismatch {
                node: spoken_before_else_after(doc, &new, node),
                a: Box::new(new.spoken_space(a)),
                b: Box::new(new.spoken_space(b)),
            });
        }
        if !before.contains(&node) {
            reported.push(Maintenance::StrandedSpace {
                node: new.spoken(node),
                a: new.spoken_space(a),
                b: new.spoken_space(b),
            });
        }
    }
    // D10 `[repetition]`, on EVERY arm: a reader repeats inside one
    // binder. An edit that leaves a reader of two binders' indices
    // refuses, naming the first in id order that the document before did
    // not hold.
    if let Some((node, a, b)) = new
        .indices_faults()
        .into_iter()
        .find(|fault| !doc.indices_faults().contains(fault))
    {
        return Err(EditError::TwoBinders {
            node: spoken_before_else_after(doc, &new, node),
            a: Box::new(new.spoken_var(a)),
            b: Box::new(new.spoken_var(b)),
        });
    }
    // D10 `[placement.mates]`, on EVERY arm: a side of a sensed mate an
    // edit leaves reading its own sense reversed refuses at the door —
    // the mate's own write, or a rewrite of a pose it reads (a
    // `DefineVar`, a re-pointed operand). A reversal the document before
    // held already is evaluation's to refuse, so a document loaded
    // holding one can still be repaired.
    let held_reversed: Vec<crate::mate::MateRef> =
        reversed_sides(doc).into_iter().map(|(at, _)| at).collect();
    if let Some((at, fault)) = reversed_sides(&new)
        .into_iter()
        .find(|(at, _)| !held_reversed.contains(at))
    {
        let placement = at.placement;
        return Err(EditError::MateRefused {
            node: new.spoken(placement),
            held: crate::spoken::held_by(&*fault, &new),
            fault,
        });
    }
    // D10 `[repetition]`, on EVERY arm: a yield is a family to every
    // reader, so an edit that leaves one read at a seat for one body, or
    // a member read of a variable no binder yields, refuses by kind,
    // naming the first the document before did not hold.
    let family_faults = new.family_read_faults();
    if !family_faults.is_empty() {
        let before = doc.family_read_faults();
        if let Some(crate::repetition::FamilyReadFault::Seat {
            node,
            slot,
            var,
            found,
        }) = family_faults.into_iter().find(|f| !before.contains(f))
        {
            return Err(EditError::SlotVarKind {
                var: Box::new(new.spoken_var(var)),
                node: spoken_before_else_after(doc, &new, node),
                slot: SlotId::Operand(slot),
                found,
                expected: new
                    .node(node)
                    .map_or_else(|| slot.kind(), |held| held.seat_kind(slot)),
            });
        }
    }
    // On every arm, a profile's blocks (`Doc::block_fault`): a slot set
    // or a variable redefined can make a read outside a block's braces
    // reach its index, which the insert door alone would not see.
    for (&id, node) in new.nodes.iter() {
        if let Node::Profile(program) = node
            && let Some(refusal) = new.block_fault(program)
        {
            return Err(EditError::ProfileProgramRefused {
                node: spoken_before_else_after(doc, &new, id),
                refusal: Box::new(refusal),
            });
        }
    }
    check_left_out(doc, &new)?;
    // VR2, on EVERY arm: an anonymous variable has one reader, so the
    // edit that gave it a second, or cleared the name two share, refuses
    // until it is named.
    if let Some(&var) = new.shared_unnamed_vars().first() {
        // Spoken as the document before the edit held it: a cleared
        // name is the one to give back.
        let held = if doc.var(var).is_some() { doc } else { &new };
        return Err(EditError::SharedVarNeedsName {
            var: held.spoken_var(var),
        });
    }
    // D10, on EVERY arm: a construction reads what was written. A slot
    // write, a read's repoint and a redefinition can each make a
    // construction's slot read an observed variable, and this is the
    // one place that refuses it.
    if let Some((node, slot, var)) = new.observed_read_fault() {
        return Err(EditError::ConstructionReadsObserved {
            node: spoken_before_else_after(doc, &new, node),
            slot,
            var: Box::new(new.spoken_var(var)),
        });
    }
    // D10 `[operations]`, on EVERY arm: the slot reads a body in the
    // world. `SetProduct` refuses any other read at its own door; an
    // edit that moves the body the slot reads out of the world (a
    // re-target of its copy) is reported, as a re-target leaving reads
    // in two spaces is, and the gather refuses the slot until it reads
    // a body in the world again.
    if let Some(var) = new.product() {
        match product_fault(&new, var) {
            None => {}
            Some(ProductReadFault::Space { space }) => {
                if product_fault(doc, var).is_none() {
                    reported.push(Maintenance::ProductOutsideWorld {
                        read: new.spoken_var(var),
                        space: *space,
                    });
                }
            }
            Some(fault) => {
                return Err(EditError::ProductRead {
                    read: Box::new(crate::Operand::Var(var)),
                    fault,
                });
            }
        }
    }
    // D3, on EVERY arm: the recipe reads no loop, counting a space read
    // by name (D10 `[placement.spaces]`: a node placed into the space of
    // what is built from it reads itself). An arm that writes reads
    // refuses a loop of reads where it writes them, a more specific
    // refusal first; this is the backstop every arm answers to, so the
    // invariant is the one door's, not the named arms'. A loop is named
    // by the node the edit wrote where it is on it ([`Doc::read_loop`]).
    if let Some(found) = new.read_loop(edited, None, true) {
        return Err(loop_refusal(found, |at| {
            spoken_before_else_after(doc, &new, at)
        }));
    }
    Ok((new, wrote, reported))
}

/// The record of an accepted insert that minted `id`.
fn inserted(
    (id, fresh, outputs, constraints): (
        RecipeNodeId,
        Vec<VarId>,
        Vec<VarId>,
        Vec<crate::node::ConstraintId>,
    ),
) -> EditRecord {
    EditRecord {
        minted: Some(id),
        minted_constraints: constraints,
        minted_var: None,
        structural: true,
        fresh,
        outputs,
    }
}

/// What an accepted insert minted: the node, its fresh variables, its
/// outputs and its constraints' ids.
type Inserted = (
    RecipeNodeId,
    Vec<VarId>,
    Vec<VarId>,
    Vec<crate::node::ConstraintId>,
);

/// [`DocEdit::InsertNode`] of `node`, written into `new` (a copy of
/// `doc`): the id it mints, or the door's refusal.
fn insert_into<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    authored: &Node<P::Authored, Formula>,
    fresh: &[FreshEntry],
) -> Result<Inserted, EditError> {
    // A refusal speaks the node by the id drawn from it with every name
    // the document holds lowered, so a node authored by name and the
    // same node authored by id speak one id even where some other name
    // does not lower.
    let before_lowering = new.mint.clone();
    let would = || {
        let scope = |name: &VarName| doc.lowering_scope(name);
        let mut held = authored.clone();
        for formula in held.own_exprs_mut() {
            *formula = formula.lower_held(&scope);
        }
        if let Some(axis) = held.turned_line_mut() {
            *axis = axis.lower_held(&scope);
        }
        let would = before_lowering.clone().insert(&held);
        SpokenNode::entering(would, &held)
    };
    // The node as the door writes it, lowered before anything else is
    // asked of it. Its id is minted from the lowered node, so a node
    // authored by name and the same node authored by id mint one id.
    let (node, lowering) = lower_authored(new, authored, fresh, would)?;
    let node = &node;
    // N1: the node's id is minted from the document's mint
    // chain, extended by the node as the edit states it, and
    // then every authored step's, from the same chain. Minting
    // extends a mint held aside, so a refusal further down
    // leaves the document's untouched.
    let mut mint = new.mint.clone();
    let id = mint.insert(node);
    check_written_node(doc, new, id, node, Writes::Node)?;
    let entering = SpokenNode::entering(id, node);
    let mut node = node.clone();
    if let Node::Profile(p) | Node::Path(p) = &mut node {
        p.mint_step_ids(&mut mint)
            .map_err(|fault| EditError::StepIdsRefused {
                node: entering.clone(),
                fault,
            })?;
    }
    if let Some(ids) = node.loft_section_ids() {
        if ids.iter().any(Option::is_some) {
            return Err(EditError::SectionIdsRefused {
                node: entering,
                fault: crate::node::SectionIdFault::Preminted,
            });
        }
        let sections = mint.sections_of_insert(ids.len());
        node.set_loft_section_ids(sections);
        let struts = node.loft_strut_ids().unwrap_or_default();
        if struts.iter().any(Option::is_some) {
            return Err(EditError::StrutIdsRefused {
                node: entering,
                fault: crate::node::StrutIdFault::Preminted,
            });
        }
        node.set_loft_strut_ids(mint.struts_of_insert(struts.len()));
    }
    // D10: the node defines one variable per port of its signature,
    // minted after its steps. Its inputs are live, but a source's body
    // may be gone. Only a node that takes its kind from that body is
    // refused here: elsewhere the read is evaluation's to refuse, since a
    // delete can leave the same node standing.
    let Some(signature) = new.signature_of(&node) else {
        let gone = node
            .operand_rows()
            .into_iter()
            .find(|&(_, read)| new.unresolved_read(read).is_some());
        let Some((slot, source)) = gone else {
            unreachable!("a node whose reads resolve has a signature")
        };
        return Err(EditError::SourceBodyGone {
            node: entering,
            slot: SlotId::Operand(slot),
            source: Box::new(new.spoken_var(source)),
        });
    };
    let ports = u8::try_from(signature.len())
        .unwrap_or_else(|_| unreachable!("a signature is a handful of ports"));
    let outputs = mint.outputs_of_insert(ports);
    new.mint = mint;
    for ((port, (_, kind)), &var) in (0u8..).zip(&signature).zip(&outputs) {
        new.vars_mut().insert(var, Var::output(*kind, id, port));
    }
    // A placement's constraints are minted after its outputs, each
    // with its own id, in bundle order: the ids the authored bundle
    // held were placeholders.
    let placement = bundle_of_mut(&mut node).is_some();
    let minted = bundle_of_mut(&mut node)
        .map(|bundle| mint_bundle(&mut new.mint, id, bundle, &[]))
        .unwrap_or_default();
    new.nodes_mut().insert(id, node);
    let fresh = lowering.finish(new)?;
    // Each constraint's own admission speaks before the cycle check,
    // as `add_constraint`'s does.
    for &c in &minted {
        admit_written_constraint(new, id, c)?;
    }
    check_acyclic(new, Some(id))?;
    // Last, the bundle's make-up, as `add_constraint` asks it: an empty
    // bundle pins nothing, so it refuses as any other unpinned one.
    if placement {
        admit_bundle_make_up(new, id)?;
    }
    Ok((id, fresh, outputs, minted))
}

/// **An authored node lowered as the door writes it** (VR4): the
/// edit's fresh table minted, then every slot the variable it stores
/// and every read the variable it reads, then D6's slot rule of the
/// formulas as written, after the names: each carries the dimension
/// its address fixes (`Node::formula_dimension_fault`). The insert
/// door and [`DocEdit::SetLoftSections`] lower through it, and both
/// then write the node through [`check_written_node`].
fn lower_authored<P: crate::program::ProfilePayload>(
    new: &mut Doc<P>,
    authored: &Node<P::Authored, Formula>,
    fresh: &[FreshEntry],
    spoken: impl Fn() -> SpokenNode,
) -> Result<(Node<P>, Lowering), EditError> {
    let lowering = Lowering::start(new, fresh)?;
    let node = lower_node(new, &lowering, authored, spoken)?;
    if let Some(SlotDimensionFault {
        slot,
        read,
        expected,
        found,
    }) = authored.formula_dimension_fault()
    {
        return Err(EditError::SlotDimensionMismatch {
            slot,
            read,
            expected,
            found,
        });
    }
    Ok((node, lowering))
}

/// **A bundle as written, minted** onto `placement`: each constraint's
/// id drawn from `mint`, in bundle order, but for one whose id as
/// written the placement already holds (`held`), which keeps it — a
/// whole-bundle rewrite moves no id of a constraint it writes again,
/// so the [`crate::MateRef`]s that name it still do. Answers the ids,
/// in bundle order.
fn mint_bundle(
    mint: &mut crate::mint::Mint,
    placement: RecipeNodeId,
    bundle: &mut [crate::mate::Constraint],
    held: &[crate::node::ConstraintId],
) -> Vec<crate::node::ConstraintId> {
    bundle
        .iter_mut()
        .map(|c| {
            if !held.contains(&c.id) {
                c.id = mint.add_constraint(placement, &c.kind);
            }
            c.id
        })
        .collect()
}

/// **A placement's bundle as a whole, at the edit door**, asked by
/// every edit that writes a constraint into a bundle or takes one out:
/// no constraint fixes an equation the rest already fix
/// ([`crate::mate::solve::overconstrained`]), and a bundle with no mate
/// writes every freedom ([`crate::mate::solve::unpinned`]), each read
/// off the bundle's definitions, measuring nothing.
fn admit_bundle_make_up<P: crate::program::ProfilePayload>(
    new: &Doc<P>,
    placement: RecipeNodeId,
) -> Result<(), EditError> {
    let Some(bundle) = new
        .nodes
        .get(&placement)
        .and_then(crate::mate::solve::bundle_of)
    else {
        return Ok(());
    };
    let equations = crate::mate::solve::equations_of(new, bundle);
    crate::mate::solve::overconstrained(placement, &equations)
        .and_then(|()| crate::mate::solve::unpinned(placement, &equations))
        .map_err(|fault| EditError::MateRefused {
            node: new.spoken(placement),
            held: crate::spoken::held_by(&*fault, new),
            fault,
        })
}

/// **The door of [`DocEdit::AddConstraint`],
/// [`DocEdit::RemoveConstraint`] and [`DocEdit::RemoveConstraints`]**:
/// `placement`'s bundle written whole again ([`add_constraints`]) with
/// `added` joining its mates and the constraints `removed` taken out.
/// Each mate it keeps is read by its own poses and keeps its id. A
/// removed value is the constant `0` in its own place, so a removal
/// re-means no other value. Each value the new mates' residual leaves
/// is kept by [`crate::mate::pin::kept`]'s rule, its number read by its
/// own variable, and each it does not is reported dropped
/// ([`Maintenance::ValueDropped`]); the constant `0` is written on each
/// freedom left unnamed ([`crate::mate::pin::unnamed`]). Answers the
/// ids it minted, the added mate's first, and the fresh table's
/// variables.
#[allow(clippy::too_many_arguments)]
fn rebundle<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    reported: &mut Vec<Maintenance>,
    placement: RecipeNodeId,
    added: Option<crate::mate::Mate<Formula>>,
    removed: &[crate::node::ConstraintId],
    fresh: &[FreshEntry],
) -> Result<(Vec<crate::node::ConstraintId>, Vec<VarId>), EditError> {
    let bundle = held_bundle(doc, new, placement)?;
    let whole = rebundled(doc, new, reported, placement, added, removed, None)?;
    let (ids, fresh) = add_constraints(doc, new, placement, whole, true, fresh)?;
    // The ids it minted: the added mate's first, then each `0`'s.
    let minted = ids
        .into_iter()
        .filter(|id| !bundle.iter().any(|c| c.id == *id))
        .collect();
    Ok((minted, fresh))
}

/// **A held mate as written**: each side's variable read as an
/// operand, its sense and orientation kept. The one spelling [`rebundled`] keeps a
/// held mate by and a gesture reads the held bundle's mates by.
fn written_mate(m: &crate::mate::Mate) -> crate::mate::Mate<Formula> {
    crate::mate::Mate {
        on: m.on.map(|&v| crate::Operand::Var(v)),
        to: m.to.map(|&v| crate::Operand::Var(v)),
        sensed: m.sensed,
    }
}

/// **What [`reread_seated`] reads a bundle against**: the bundle the
/// placement held, which of the new bundle's constraints are read
/// again, and the orientation the new bundle writes its chart's mate.
struct Reread<'a> {
    held: &'a [crate::mate::Constraint],
    reread: &'a [bool],
    chart_orient: Option<crate::Orientation>,
}

/// **A gesture's re-read** ([`Recording::constrain`]): each value of
/// `whole` that `read` marks written the number it reads where the copy
/// stands seated on `whole`'s mates ([`crate::mate::seat::Seat::read`],
/// the slides read together, so every value's freedom is read), where
/// that number is not the one the value writes now within the band
/// ([`crate::mate::seat::same_number`]): float noise keeps the value as
/// written. Answers whether any value moved, and a
/// [`Maintenance::ValueRemeasured`] row for each value the bundle held
/// that it re-wrote. Where the seat reads nothing every value stays as
/// written.
fn reread_seated(
    doc: &crate::ProfileDoc,
    ev: &crate::Evaluation<f64>,
    placement: RecipeNodeId,
    whole: &mut [crate::mate::Constraint<Formula>],
    read: Reread<'_>,
    tol: Tol,
) -> (bool, Vec<Maintenance>) {
    use crate::mate::{ConstraintKind, seat};
    let mates: Vec<crate::mate::Mate<Formula>> =
        whole.iter().filter_map(|c| c.mate().cloned()).collect();
    let Some(seated) = seat::seat(doc, ev, placement, &mates, tol) else {
        return (false, Vec::new());
    };
    let Ok(band) = geom_core::Band::linear(tol) else {
        return (false, Vec::new());
    };
    let coords: Vec<crate::mate::Coord<crate::Operand>> = whole
        .iter()
        .filter_map(|c| c.value().map(|v| v.coord.clone()))
        .collect();
    let mut numbers = seated.read(read.chart_orient, &coords, tol).into_iter();
    let (mut moved, mut rows) = (false, Vec::new());
    for (c, &reread) in whole.iter_mut().zip(read.reread) {
        let id = c.id;
        let ConstraintKind::Value(v) = &mut c.kind else {
            continue;
        };
        let dim = v.coord.dimension();
        let Some(n) = numbers.next().flatten() else {
            continue;
        };
        if !reread {
            continue;
        }
        let held = read
            .held
            .iter()
            .find(|h| h.id == id)
            .and_then(|h| h.value());
        let was = match held {
            Some(h) => doc.written(&crate::Expr::var(h.by, dim)),
            None => v.by.clone(),
        };
        if was
            .literal_or_zero()
            .is_some_and(|was| seat::same_number(was, n, dim, band))
        {
            continue;
        }
        let Some(by) = seat::number(n, dim) else {
            continue;
        };
        v.by = by;
        moved = true;
        if let Some(h) = held {
            rows.push(Maintenance::ValueRemeasured {
                placement: doc.spoken(placement),
                coord: h.coord,
                by: doc.spoken_var(h.by),
            });
        }
    }
    (moved, rows)
}

/// `placement`'s bundle in `new`, as [`rebundle`] reads it.
fn held_bundle<P>(
    doc: &Doc<P>,
    new: &Doc<P>,
    placement: RecipeNodeId,
) -> Result<Vec<crate::mate::Constraint>, EditError> {
    match new.nodes.get(&placement) {
        Some(node) => match crate::mate::solve::bundle_of(node) {
            Some(bundle) => Ok(bundle.to_vec()),
            None => Err(EditError::ConstraintOnNonPlacement {
                node: doc.spoken(placement),
            }),
        },
        None => Err(EditError::UnknownNode {
            id: SpokenNode::absent(placement),
        }),
    }
}

/// **[`rebundle`]'s bundle, before it is written**: the mates kept and
/// `added`, the values kept, and the constant `0` on each freedom left
/// unnamed, each kept constraint under its own id and each new one
/// under the next placeholder. `along` is the slides a gesture read
/// off the copy's geometry ([`crate::mate::turn::slides_left_along`]);
/// `None` keeps and fills them in axis order, reading no geometry.
fn rebundled<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
    reported: &mut Vec<Maintenance>,
    placement: RecipeNodeId,
    added: Option<crate::mate::Mate<Formula>>,
    removed: &[crate::node::ConstraintId],
    along: Option<crate::SlideAxes>,
) -> Result<Vec<crate::mate::Constraint<Formula>>, EditError> {
    use crate::mate::{Constraint, ConstraintKind, Value};
    let bundle = held_bundle(doc, new, placement)?;
    if let Some(&constraint) = removed
        .iter()
        .find(|id| !bundle.iter().any(|c| c.id == **id))
    {
        return Err(EditError::UnknownConstraint {
            node: doc.spoken(placement),
            constraint,
        });
    }
    let left: Vec<&crate::mate::Constraint> =
        bundle.iter().filter(|c| !removed.contains(&c.id)).collect();
    let mut families: Vec<crate::SubgroupFamily> = left
        .iter()
        .filter_map(|c| c.mate())
        .filter_map(|m| crate::mate::side_kind(new, m.on).and_then(crate::VarKind::symmetry))
        .collect();
    if let Some(mate) = &added
        && let Some(family) =
            crate::mate::pin::side_kind(new, &mate.on).and_then(crate::VarKind::symmetry)
    {
        families.push(family);
    }
    let residual = crate::mate::pin::residual(families);
    let mates = left.iter().filter_map(|c| {
        c.mate().map(|m| Constraint {
            id: c.id,
            kind: ConstraintKind::Mate(written_mate(m)),
        })
    });
    // The values in the order written, a removed value standing as the
    // constant `0` in its own place: a removal sets its freedom back to
    // the identity and re-means no other value (a chain keeps its order).
    let values: Vec<(
        Option<(crate::node::ConstraintId, VarId)>,
        crate::mate::Coord,
    )> = bundle
        .iter()
        .filter_map(|c| {
            let v = c.value()?;
            Some(if removed.contains(&c.id) {
                (None, v.coord)
            } else {
                (Some((c.id, v.by)), v.coord)
            })
        })
        .collect();
    let written: Vec<crate::mate::Coord> = values.iter().map(|&(_, c)| c).collect();
    let keep = crate::mate::pin::kept(residual, &written, along);
    let mut kept = Vec::new();
    for ((held, coord), keep) in values.into_iter().zip(keep) {
        match (held, keep) {
            (held, true) => kept.push((held, coord)),
            (Some((_, by)), false) => reported.push(Maintenance::ValueDropped {
                placement: doc.spoken(placement),
                coord,
                by: doc.spoken_var(by),
            }),
            (None, false) => {}
        }
    }
    let named: Vec<crate::mate::Coord> = kept.iter().map(|&(_, c)| c).collect();
    let zeros = crate::mate::pin::unnamed(residual, &named, along);
    let mut placeholder = (1..).map(crate::node::ConstraintId::placeholder);
    let mut next = || {
        placeholder
            .next()
            .unwrap_or_else(|| unreachable!("the ids are endless"))
    };
    let mut whole: Vec<Constraint<Formula>> = mates.collect();
    if let Some(mate) = added {
        whole.push(Constraint::of_mate(next(), mate));
    }
    for (held, coord) in kept {
        let (id, by) = match held {
            Some((id, by)) => (id, Formula::var(by, coord.dimension())),
            None => (next(), Formula::zero(coord.dimension())),
        };
        whole.push(Constraint::of_value(
            id,
            Value {
                coord: crate::mate::Coord::authored(coord),
                by,
            },
        ));
    }
    for coord in zeros {
        whole.push(Constraint::of_value(
            next(),
            Value {
                coord: crate::mate::Coord::authored(coord),
                by: Formula::zero(coord.dimension()),
            },
        ));
    }
    Ok(whole)
}

/// The record of a removal written whole again: the ids it minted for
/// the constant `0`s it wrote.
fn removed((ids, _): (Vec<crate::node::ConstraintId>, Vec<VarId>)) -> EditRecord {
    EditRecord {
        minted: None,
        minted_constraints: ids,
        minted_var: None,
        structural: true,
        fresh: Vec::new(),
        outputs: Vec::new(),
    }
}

/// A placement's bundle, writable; `None` for a node that is no
/// placement.
fn bundle_of_mut<P>(node: &mut Node<P>) -> Option<&mut Vec<crate::mate::Constraint>> {
    node.bundle_mut()
}

/// **The door of every edit that writes a bundle**
/// ([`DocEdit::SetConstraints`], and [`rebundle`]'s):
/// `constraints` lowered as an insert lowers its node, each id minted
/// in order ([`mint_bundle`]), appended to `placement`'s bundle (or
/// replacing it, for `replace`), and admitted against the bundle before
/// them as one write. The record's ids and the fresh table's variables
/// come back.
fn add_constraints<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    placement: RecipeNodeId,
    constraints: Vec<crate::mate::Constraint<Formula>>,
    replace: bool,
    fresh: &[FreshEntry],
) -> Result<(Vec<crate::node::ConstraintId>, Vec<VarId>), EditError> {
    match new.nodes.get(&placement) {
        Some(node) if crate::mate::solve::bundle_of(node).is_some() => {}
        Some(_) => {
            return Err(EditError::ConstraintOnNonPlacement {
                node: doc.spoken(placement),
            });
        }
        None => {
            return Err(EditError::UnknownNode {
                id: SpokenNode::absent(placement),
            });
        }
    }
    // The constraints lowered as a bundle of their own: their reads at
    // their seats, under the ids as written, which the mint replaces. The
    // carrier is the placement that reads nothing but its bundle (a
    // datum in the world), so it lowers whatever the placement places;
    // the written node is checked whole below.
    let carrier: Node<P::Authored, Formula> = Node::Datum {
        target: crate::Operand::Var(VarId::WORLD),
        constraints,
    };
    let lowering = Lowering::start(new, fresh)?;
    let lowered = lower_node(new, &lowering, &carrier, || doc.spoken(placement))?;
    let Node::Datum {
        mut constraints, ..
    } = lowered
    else {
        unreachable!("a datum lowers to a datum")
    };
    // A whole rewrite keeps the id of a constraint it writes again.
    let held: Vec<crate::node::ConstraintId> = if replace {
        new.nodes
            .get(&placement)
            .and_then(crate::mate::solve::bundle_of)
            .map(|bundle| bundle.iter().map(|c| c.id).collect())
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let ids = mint_bundle(&mut new.mint, placement, &mut constraints, &held);
    let Some(bundle) = new.nodes_mut().get_mut(&placement).and_then(bundle_of_mut) else {
        unreachable!("the placement was checked above")
    };
    if replace {
        // What the old bundle alone read goes with it, by the door's
        // VR7 pass.
        bundle.clear();
    }
    bundle.extend(constraints);
    let Some(written) = new.nodes.get(&placement).cloned() else {
        unreachable!("the placement was checked above")
    };
    check_written_node(doc, new, placement, &written, Writes::Node)?;
    let fresh = lowering.finish(new)?;
    // Each constraint's own admission speaks before the cycle check: a
    // mate whose `on` reads a copy through its own placement is no
    // mate of that copy, which is the more specific refusal.
    for &id in &ids {
        admit_written_constraint(new, placement, id)?;
    }
    check_acyclic(new, Some(placement))?;
    // Last, the bundle's make-up.
    admit_bundle_make_up(new, placement)?;
    Ok((ids, fresh))
}

/// **The admission of a constraint an edit just wrote** (A11 rule 1),
/// asked of the document it now stands in: what the recipe decides of
/// a mate alone ([`crate::mate::solve::admit_mate`],
/// [`crate::mate::solve::admit_sides`]) — its `on` reads the copy, its
/// two poses are of one kind, it holds a sense as its kind does, and no
/// side of a sensed mate reads its own sense reversed. The
/// bundle as a whole, every value's freedom included, is
/// [`admit_bundle_make_up`]'s. The one call every edit that writes a
/// constraint (`DocEdit::writes_a_mates_datum`, a test roster) makes.
fn admit_written_constraint<P: Clone + crate::program::ProfilePayload>(
    new: &Doc<P>,
    placement: RecipeNodeId,
    constraint: crate::node::ConstraintId,
) -> Result<(), EditError> {
    let Some(bundle) = new
        .nodes
        .get(&placement)
        .and_then(crate::mate::solve::bundle_of)
    else {
        unreachable!(
            "the edit wrote {} into the document",
            crate::sentence!(crate::Speaker::of(new).node(placement))
        )
    };
    let Some(added) = bundle.iter().find(|c| c.id == constraint) else {
        unreachable!("the edit wrote constraint {constraint} into the bundle")
    };
    let at = crate::mate::MateRef::new(placement, constraint);
    match &added.kind {
        crate::mate::ConstraintKind::Mate(mate) => crate::mate::solve::admit_mate(new, at, mate)
            .and_then(|()| crate::mate::solve::admit_sides(new, at, mate))
            .map_err(|fault| EditError::MateRefused {
                node: new.spoken(placement),
                held: crate::spoken::held_by(&*fault, new),
                fault,
            }),
        // A value's number is the slot's dimension, which the lowering
        // checks; its freedom is the bundle's to admit.
        crate::mate::ConstraintKind::Value(_) => Ok(()),
    }
}

/// **Every sensed mate in `doc` with a side reading its own sense
/// reversed** ([`crate::mate::solve::admit_sides`]), each by its
/// address, in node order.
fn reversed_sides<P>(doc: &Doc<P>) -> Vec<(crate::mate::MateRef, Box<crate::mate::MateFault>)> {
    doc.nodes
        .iter()
        .filter_map(|(&node, n)| Some((node, crate::mate::solve::bundle_of(n)?)))
        .flat_map(|(node, bundle)| {
            bundle.iter().filter_map(move |c| {
                let mate = c.mate()?;
                let at = crate::mate::MateRef::new(node, c.id);
                crate::mate::solve::admit_sides(doc, at, mate)
                    .err()
                    .map(|fault| (at, fault))
            })
        })
        .collect()
}

/// One edit written into `new` (a copy of `doc`), its maintenance
/// into `reported`: the record, or the door's refusal.
#[allow(clippy::too_many_lines)] // one arm per DocEdit variant, each short
fn write_edit<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    reported: &mut Vec<Maintenance>,
    edit: &DocEdit<P>,
    tol: Tol,
) -> Result<EditRecord, EditError> {
    Ok(match edit {
        DocEdit::InsertNode { node, fresh } => inserted(insert_into(doc, new, node, fresh)?),
        DocEdit::DeleteNode { id } => {
            if !new.nodes.contains_key(id) {
                return Err(EditError::UnknownNode {
                    id: SpokenNode::absent(*id),
                });
            }
            // The world is minted with the document and outlives every
            // edit (D10).
            if *id == RecipeNodeId::WORLD {
                return Err(EditError::WorldIsUndeletable {
                    node: doc.spoken(*id),
                });
            }
            *reported = remove_node(doc, new, *id);
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetMembers { node, members } => {
            let Some(current) = new.nodes.get(node).cloned() else {
                return Err(EditError::UnknownNode {
                    id: SpokenNode::absent(*node),
                });
            };
            let spoken = || doc.spoken(*node);
            let mut rewritten = current.clone();
            let seats = match &rewritten {
                Node::Subtract { .. } => crate::operand::Seats::CUTS,
                _ => crate::operand::Seats::MEMBERS,
            };
            let lower =
                |new: &mut Doc<P>, slot: crate::OperandSlot, member: &crate::BodyRead<Formula>| {
                    lower_operand(
                        new,
                        &spoken,
                        SlotId::Operand(slot),
                        &member.read,
                        // A splice, `…xs`, reads a family (D10
                        // `[repetition]`).
                        match members.family_in(seats, slot) {
                            Some(_) => crate::SlotKind::Is(VarKind::Bodies),
                            None => member.kind(slot),
                        },
                    )
                };
            match &mut rewritten {
                Node::Union { members: list, .. }
                | Node::Intersect { members: list, .. }
                | Node::Assemble { members: list, .. }
                | Node::Subtract { tool: list, .. } => {
                    // The reads first, then every index, each walked in
                    // the list's own order.
                    let mut reads = members
                        .seated_in(seats)
                        .into_iter()
                        .map(|(slot, member)| lower(new, slot, member))
                        .collect::<Result<Vec<_>, _>>()?
                        .into_iter();
                    let mut indices = members
                        .rows(seats)
                        .into_iter()
                        .map(|(slot, formula)| {
                            lower_index(new, &Lowering::none(), &spoken(), slot, formula)
                        })
                        .collect::<Result<Vec<_>, _>>()?
                        .into_iter();
                    let next = |of: Option<VarId>| {
                        Ok::<_, EditError>(of.unwrap_or_else(|| {
                            unreachable!("one variable per read and per index, in one order")
                        }))
                    };
                    *list = members.try_map_slots(
                        seats,
                        &mut |_| next(indices.next()),
                        &mut |_, _| next(reads.next()),
                    )?;
                }
                Node::Loft { first, then, .. } => {
                    let crate::Bodies::Spelled(sections) = members else {
                        return Err(EditError::LoftSectionsSpelled { node: spoken() });
                    };
                    if sections.len() != then.len() + 1 {
                        return Err(EditError::LoftSectionCount {
                            node: spoken(),
                            sections: then.len() + 1,
                            given: sections.len(),
                        });
                    }
                    let mut reads = sections
                        .iter()
                        .enumerate()
                        .map(|(i, section)| {
                            let slot = crate::OperandSlot::Section(i);
                            let section = section.read();
                            if section.is_member() {
                                return Err(EditError::UnknownSlot {
                                    id: spoken(),
                                    slot: SlotId::Index { seat: slot, k: 0 },
                                });
                            }
                            lower(new, slot, section)
                        })
                        .collect::<Result<Vec<_>, _>>()?
                        .into_iter();
                    for read in
                        core::iter::once(first).chain(then.iter_mut().map(|s| &mut s.profile))
                    {
                        *read = reads.next().unwrap_or_else(|| {
                            unreachable!("one read per section: the count was checked")
                        });
                    }
                }
                _ => {
                    return Err(EditError::SetMembersOnNonList { node: spoken() });
                }
            }
            write_reads(doc, new, reported, *node, rewritten)?
        }
        DocEdit::SetLoftSections {
            node,
            first,
            first_id,
            then,
            matching,
            fresh,
        } => {
            let (v_degree, old, old_struts) = match new.nodes.get(node) {
                None => {
                    return Err(EditError::UnknownNode {
                        id: SpokenNode::absent(*node),
                    });
                }
                Some(loft @ Node::Loft { v_degree, .. }) => (
                    *v_degree,
                    loft.loft_section_ids().unwrap_or_default(),
                    loft.loft_strut_ids().unwrap_or_default(),
                ),
                Some(_) => {
                    return Err(EditError::SetLoftSectionsOnNonLoft {
                        node: doc.spoken(*node),
                    });
                }
            };
            check_section_ids(
                &doc.spoken(*node),
                &old,
                core::iter::once(*first_id)
                    .chain(then.iter().map(|section| section.id))
                    .flatten(),
            )?;
            check_strut_ids(&doc.spoken(*node), &old_struts, matching)?;
            let authored: Node<P::Authored, Formula> = Node::Loft {
                first: first.clone(),
                first_id: *first_id,
                then: then.clone(),
                matching: matching.clone(),
                v_degree: Formula::var(v_degree, SlotId::VDegree.expr_dimension()),
            };
            let (mut rewritten, lowering) =
                lower_authored(new, &authored, fresh, || doc.spoken(*node))?;
            let (sections, struts) = new.mint.set_loft_sections(*node, &rewritten);
            rewritten.set_loft_section_ids(sections);
            rewritten.set_loft_strut_ids(struts);
            let record = write_reads(doc, new, reported, *node, rewritten)?;
            EditRecord {
                fresh: lowering.finish(new)?,
                ..record
            }
        }
        DocEdit::SetProgram {
            node,
            loops,
            ids,
            fresh,
        } => {
            // A path's program is replaced as a profile's is, and asked
            // what a path is asked besides.
            let (payload, path) = match new.nodes.get(node) {
                None => {
                    return Err(EditError::UnknownNode {
                        id: SpokenNode::absent(*node),
                    });
                }
                Some(Node::Profile(p)) => (p.clone(), false),
                Some(Node::Path(p)) => (p.clone(), true),
                Some(_) => {
                    return Err(EditError::SetProgramOnNonProfile {
                        node: doc.spoken(*node),
                    });
                }
            };
            let payload = &payload;
            let Some(old_ids) = payload.step_ids() else {
                return Err(EditError::SetProgramOnNonProfile {
                    node: doc.spoken(*node),
                });
            };
            // Every argument as written, in program order, at its
            // address: its lowering and its reads, then its dimension
            // (D6) — the first argument that does not hold refuses.
            let rows: Vec<(SlotId, &Formula)> = loops
                .iter()
                .enumerate()
                .flat_map(|(li, lp)| {
                    lp.rows().into_iter().map(move |((step, arg), formula)| {
                        let loop_ = crate::program::program_index(li);
                        (SlotId::Profile { loop_, step, arg }, formula)
                    })
                })
                .collect();
            let lowering = match doc.nodes.get(node) {
                Some(held) => Lowering::start(new, fresh)?.rewriting(doc, held),
                None => Lowering::start(new, fresh)?,
            };
            let loops = lower_loops(new, &lowering, doc.spoken(*node), loops)?;
            let read = doc.node(*node).and_then(Node::read_as).unwrap_or_default();
            for &(slot, formula) in &rows {
                slot_admits(slot, read, formula)?;
            }
            // The ids FIRST: ids the door could not honour make the
            // program's own fault below moot, and the caller mends the field named
            // rather than the program. Minting extends a mint held
            // aside, so a refusal further down leaves the document's
            // untouched.
            let mut mint = new.mint.clone();
            let (minted, dropped) =
                settle_step_ids(&doc.spoken(*node), old_ids, &loops, ids, &mut mint)?;
            let Some(rewritten) = payload.with_program(loops, minted) else {
                return Err(EditError::SetProgramOnNonProfile {
                    node: doc.spoken(*node),
                });
            };
            // The rewritten node walks the insert door's own slot
            // checks — the same function, not a mirror: dimensions and
            // parameter references over every argument of every loop.
            let probe = if path {
                Node::Path(rewritten)
            } else {
                Node::Profile(rewritten)
            };
            check_node_slots(new, doc, *node, &probe, &lowering.kept)?;
            let (Node::Profile(rewritten) | Node::Path(rewritten)) = &probe else {
                unreachable!("the probe was built as a profile or path node above")
            };
            // Then what the insert door asks.
            let shaped = if path {
                rewritten.path_fault()
            } else {
                rewritten.door_fault()
            };
            shaped.map_err(|refusal| EditError::ProfileProgramRefused {
                node: doc.spoken(*node),
                refusal: Box::new(refusal),
            })?;
            let reshaped = reshaped(doc, *node, payload, rewritten, &dropped)?;
            new.nodes_mut().insert(*node, probe);
            new.mint = mint;
            // A step that keeps its id keeps drawing the straight piece a
            // node turns about; a dropped step's read is reported.
            check_lines(doc, new)?;
            let fresh = lowering.finish(new)?;
            *reported = stranded_steps(doc, new, &dropped, reshaped.as_ref());
            reported.extend(stranded_axes(doc, new));
            reported.extend(stranded_struts(doc, new));
            // Structural whatever moved: the edit's class is a
            // rewrite of program structure — verbs, order, count —
            // and the record classifies the edit, as
            // `SetStructuralParam` is structural whether or not the
            // count it writes differs. An identity program is this
            // edit with nothing to do, not a different edit.
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::SetDrawnOn { node, on } => {
            let refused = || EditError::SetDrawnOnNonProfile {
                node: doc.spoken(*node),
            };
            let payload = match new.nodes.get(node) {
                None => {
                    return Err(EditError::UnknownNode {
                        id: SpokenNode::absent(*node),
                    });
                }
                Some(Node::Profile(p)) => p.clone(),
                Some(_) => return Err(refused()),
            };
            let spoken = || doc.spoken(*node);
            let on = on
                .as_ref()
                .map(|on| {
                    on.try_map(&mut |slot, read| {
                        lower_operand(new, &spoken, SlotId::Operand(slot), read, slot.kind())
                    })
                })
                .transpose()?;
            let rewritten = payload.with_drawn_on(on).ok_or_else(refused)?;
            write_reads(doc, new, reported, *node, Node::Profile(rewritten))?
        }
        DocEdit::SetShellOpen { node, open, fresh } => {
            let thickness = match new.nodes.get(node) {
                None => {
                    return Err(EditError::UnknownNode {
                        id: SpokenNode::absent(*node),
                    });
                }
                Some(Node::Shell { thickness, .. }) => *thickness,
                Some(_) => {
                    return Err(EditError::SetShellOpenOnNonShell {
                        node: doc.spoken(*node),
                    });
                }
            };
            let authored: Node<P::Authored, Formula> = Node::Shell {
                thickness: Formula::var(thickness, SlotId::ShellThickness.expr_dimension()),
                open: open.clone(),
            };
            let (rewritten, lowering) =
                lower_authored(new, &authored, fresh, || doc.spoken(*node))?;
            let record = write_reads(doc, new, reported, *node, rewritten)?;
            EditRecord {
                fresh: lowering.finish(new)?,
                ..record
            }
        }
        DocEdit::SetParam {
            node,
            slot,
            value,
            fresh,
        } => {
            if slot.is_structural() {
                return Err(EditError::StructuralSlotNeedsStructuralEdit {
                    slot: *slot,
                    read: doc.node(*node).and_then(Node::read_as).unwrap_or_default(),
                });
            }
            let formula = match (slot, value) {
                (SlotId::Operand(operand), SlotValue::Read(read)) => {
                    let record = set_operand(doc, new, reported, *node, *operand, read, fresh)?;
                    // A mate's pose re-pointed is a mate written: its
                    // two kinds must still agree. A value's direction
                    // re-pointed is a value written.
                    if let crate::OperandSlot::Side { constraint, .. }
                    | crate::OperandSlot::Along { constraint }
                    | crate::OperandSlot::About { constraint } = operand
                    {
                        admit_written_constraint(new, *node, *constraint)?;
                        admit_bundle_make_up(new, *node)?;
                    }
                    return Ok(record);
                }
                (_, SlotValue::Formula(formula)) => std::borrow::Cow::Borrowed(formula),
                // A read at a scalar slot is the formula of the one
                // variable it resolves to, held to every rule a formula
                // is.
                (_, SlotValue::Read(read)) => {
                    let spoken = || doc.spoken(*node);
                    held_slot(new, doc, *node, *slot)?;
                    // At a bound any number is read here, and
                    // `set_slot` holds its dimension to the claim's, in
                    // the words a formula's is refused in.
                    let var = lower_number(new, &spoken, *slot, read)?;
                    let Some(dim) = new.vars.get(&var).and_then(|v| v.kind().dimension()) else {
                        return Err(EditError::SlotUnresolvedVar {
                            var: doc.spoken_var(var),
                            node: spoken(),
                            slot: *slot,
                        });
                    };
                    std::borrow::Cow::Owned(Formula::var(var, dim))
                }
            };
            let fresh = set_slot(new, doc, *node, *slot, &formula, fresh)?;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::SetStructuralParam {
            node,
            slot,
            expr,
            fresh,
        } => {
            if !slot.is_structural() {
                return Err(EditError::NotStructuralSlot {
                    slot: *slot,
                    read: doc.node(*node).and_then(Node::read_as).unwrap_or_default(),
                });
            }
            let fresh = set_slot(new, doc, *node, *slot, expr, fresh)?;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::SetExpression { path, expr } => {
            if !new.nodes.contains_key(&path.node) {
                return Err(EditError::UnknownNode {
                    id: SpokenNode::absent(path.node),
                });
            }
            // The path addresses the slot as written
            // (`Doc::slot_expansion`). The slot is expanded only along
            // it (`Doc::expansion_along`), the subtree it names replaced,
            // and the slot re-lowered from the whole, so every variable
            // the rest of it reads — an anonymous one included — is read
            // again by id.
            let Some(var) = new.slot(path.node, path.slot) else {
                return Err(EditError::UnknownSlot {
                    id: doc.spoken(path.node),
                    slot: path.slot,
                });
            };
            let dim = new
                .vars
                .get(&var)
                .and_then(|v| v.kind().dimension())
                .or_else(|| new.slot_dimension(path.node, path.slot).read_at());
            let off_tree = || EditError::PathOffTree {
                node: doc.spoken(path.node),
                slot: path.slot,
                path: path.path.clone(),
            };
            // An operand's read is no expression, and has no tree.
            let root = dim
                .and_then(|dim| new.expansion_along(&Expr::var(var, dim), &path.path))
                .ok_or_else(off_tree)?;
            let rebuilt = Formula::from(&root)
                .with_replaced(&path.path, expr.clone())
                .ok_or_else(off_tree)?
                .map_err(EditError::Dimension)?;
            let structural = path.slot.is_structural();
            set_slot(new, doc, path.node, path.slot, &rebuilt, &[])?;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::DeclareVar { name, def } => {
            if let Some(holder) = doc.var_named(name.as_str()) {
                return Err(EditError::VarNameTaken {
                    name: name.clone(),
                    holder: doc.spoken_var(holder),
                });
            }
            // A free definition is checked BEFORE anything is minted, and
            // a refused declare speaks the id it would have minted. What
            // a defined one reads is asked after, with the rest of its
            // checks.
            let spoken = SpokenVar::new(new.mint.would_declare(def.kind()), Some(name.clone()));
            if let VarDecl::Free(free) = def {
                check_var_def(&spoken, &WrittenDef::Free(free.clone()))?;
            }
            let id = new.mint.declare(def.kind());
            // The declared variable mints first, its definition's
            // written quantities after it (`mint_quantities` says why
            // the slot door's order is the other way round).
            let def = lower_decl(new, &Lowering::none(), &spoken, def)?;
            new.vars_mut().insert(id, Var::written(def.clone()));
            new.var_names_mut().insert(id, name.clone());
            check_definition(new, id, tol)?;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: Some(id),
                structural: is_structural(def.kind()),
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::DefineVar { var, def, fresh } => {
            let Some(id) = doc.resolve_var(var) else {
                return Err(EditError::UnknownVar {
                    var: var.clone(),
                    door: CarryForwardDoor::Definition,
                });
            };
            let spoken = doc.spoken_var(id);
            refuse_output(doc, id, CarryForwardDoor::Definition)?;
            // The kind first: a definition of another kind is refused
            // whatever it reads, and what it reads is asked after.
            let kind = doc.var(id).map_or(def.kind(), Var::kind);
            if def.kind() != kind {
                return Err(EditError::VarKindFixed {
                    var: spoken,
                    kind,
                    offered: def.kind(),
                });
            }
            let lowering = Lowering::start(new, fresh)?;
            let def = lower_decl(new, &lowering, &spoken, def)?;
            let record = match def {
                WrittenDef::Free(value) => write_free(new, id, &spoken, value)?,
                WrittenDef::Defined(_)
                | WrittenDef::Index(_)
                | WrittenDef::Source(_)
                | WrittenDef::Threads(_)
                | WrittenDef::Size(_)
                | WrittenDef::Text(_)
                | WrittenDef::Font(_) => {
                    check_var_def(&spoken, &def)?;
                    // A binder's first index declared after another index
                    // joins that index's binder, which yields what it
                    // yielded (D10 `[repetition]`).
                    let carried: Vec<VarId> = match (doc.var(id).map(Var::def), &def) {
                        (Some(VarDef::Index(held)), WrittenDef::Index(written))
                            if written.after().is_some() =>
                        {
                            match &held.seat {
                                crate::IndexSeat::Binder { yields } => yields.clone(),
                                crate::IndexSeat::After(_) => Vec::new(),
                            }
                        }
                        _ => Vec::new(),
                    };
                    new.vars_mut().insert(id, Var::written(def));
                    if !carried.is_empty()
                        && let Some(binder) = new.binder_of(id)
                        && let Some(VarDef::Index(index)) = new.var(binder).map(Var::def)
                    {
                        let mut index = index.clone();
                        if let crate::IndexSeat::Binder { yields } = &mut index.seat {
                            for y in carried {
                                if !yields.contains(&y) {
                                    yields.push(y);
                                }
                            }
                        }
                        new.vars_mut()
                            .insert(binder, Var::written(WrittenDef::Index(index)));
                    }
                    check_definition(new, id, tol)?;
                    EditRecord {
                        minted: None,
                        minted_constraints: Vec::new(),
                        minted_var: None,
                        structural: is_structural(kind),
                        fresh: Vec::new(),
                        outputs: Vec::new(),
                    }
                }
                WrittenDef::Select(..)
                | WrittenDef::Pose(..)
                | WrittenDef::Pose2(..)
                | WrittenDef::Pick(..)
                | WrittenDef::Sketched(..) => {
                    unreachable!("a declaration lowers to no selection, pose, line, pick or sketch")
                }
            };
            if let Some(number) = doc.sketched(id) {
                made_ordinary(doc, new, id, number.profile);
            }
            EditRecord {
                fresh: lowering.finish(new)?,
                ..record
            }
        }
        DocEdit::SetVarValue { var, value } => {
            let (id, spoken, declared) = standing_var(doc, var, CarryForwardDoor::Value)?;
            // THE carry-forward: the definition is read off the
            // document and reused whole, so the kind and the
            // distribution cannot be dropped by an omission here.
            let Some(written) = declared.with_value(*value) else {
                return Err(EditError::VarValueKindMismatch {
                    var: spoken,
                    declared: declared.dim(),
                    offered: *value,
                });
            };
            write_free(new, id, &spoken, written)?
        }
        DocEdit::SetVarUnit { var, unit } => {
            if let Some((id, held)) = doc
                .resolve_var(var)
                .and_then(|id| Some((id, *doc.sketched(id)?)))
            {
                if unit.measures() != held.dim() {
                    return Err(EditError::VarUnitMismatch {
                        var: doc.spoken_var(id),
                        unit: unit.measures(),
                        declared: held.dim(),
                    });
                }
                let written = WrittenDef::Sketched(crate::Sketched {
                    unit: *unit,
                    ..held
                });
                new.vars_mut().insert(id, Var::written(written));
                return Ok(unminted(false));
            }
            let (id, spoken, declared) = standing_var(doc, var, CarryForwardDoor::Notation)?;
            // THE carry-forward, over the notation. Both reasons it
            // can refuse are the DOOR's — this routes them, and decides
            // neither.
            let written = declared.with_display_unit(*unit).map_err(|why| match why {
                DisplayUnitRefusal::CountHasNoNotation => EditError::VarCountHasNoUnit {
                    var: spoken.clone(),
                },
                DisplayUnitRefusal::Mismatch { unit, declared } => EditError::VarUnitMismatch {
                    var: spoken.clone(),
                    unit,
                    declared,
                },
            })?;
            write_free(new, id, &spoken, written)?
        }
        DocEdit::SetVarDistribution { var, distribution } => {
            let (id, spoken, declared) = standing_var(doc, var, CarryForwardDoor::Annotation)?;
            // THE carry-forward, over the annotation.
            let written = declared
                .with_distribution(*distribution)
                .map_err(|why| match why {
                    DistributionRefusal::CountHasNoAnnotation => {
                        EditError::VarCountHasNoDistribution {
                            var: spoken.clone(),
                        }
                    }
                    DistributionRefusal::Invalid { fault } => {
                        distribution_fault_error(&spoken, fault)
                    }
                    DistributionRefusal::NotAWrittenValue => {
                        unreachable!("a free variable's own distribution is a written value's")
                    }
                })?;
            write_free(new, id, &spoken, written)?
        }
        DocEdit::RenameVar { var, name } => {
            let Some(id) = doc.resolve_var(var) else {
                return Err(EditError::UnknownVar {
                    var: var.clone(),
                    door: CarryForwardDoor::Rename,
                });
            };
            if doc.var_name(id) == name.as_ref() {
                return Err(EditError::VarNameUnchanged {
                    var: doc.spoken_var(id),
                });
            }
            match name {
                Some(name) => {
                    if let Some(holder) = doc.var_named(name.as_str()) {
                        return Err(EditError::VarNameTaken {
                            name: name.clone(),
                            holder: doc.spoken_var(holder),
                        });
                    }
                    new.var_names_mut().insert(id, name.clone());
                }
                None => {
                    if matches!(
                        doc.var(id).map(Var::kind),
                        Some(VarKind::ThreadTable | VarKind::ThreadSize)
                    ) {
                        return Err(EditError::ThreadsUnnamed {
                            var: doc.spoken_var(id),
                        });
                    }
                    new.var_names_mut().remove(&id);
                    if new.unread_anonymous_vars().contains(&id) {
                        return Err(EditError::AnonymousVarUnread {
                            var: doc.spoken_var(id),
                        });
                    }
                }
            }
            // A reader holds the id: nothing evaluated moves.
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::Sketch { var, profile } => {
            reported.extend(sketch(doc, new, var, *profile)?);
            unminted(true)
        }
        DocEdit::SetHeld { var, held } => unminted(set_held(doc, new, var, *held)?),
        DocEdit::Redraw { profile, drawing } => {
            redraw(doc, new, *profile, drawing)?;
            unminted(false)
        }
        DocEdit::CarryDrawing {
            profile,
            drawing,
            held,
        } => {
            reported.extend(carry_drawing(doc, new, *profile, drawing, held)?);
            unminted(true)
        }
        DocEdit::DeleteVar { var } => {
            let Some(id) = doc.resolve_var(var) else {
                return Err(EditError::UnknownVar {
                    var: var.clone(),
                    door: CarryForwardDoor::Delete,
                });
            };
            refuse_output(doc, id, CarryForwardDoor::Delete)?;
            if doc.var_name(id).is_none() {
                return Err(EditError::DeleteAnonymousVar {
                    var: doc.spoken_var(id),
                });
            }
            new.vars_mut().remove(&id);
            new.var_names_mut().remove(&id);
            // The readers stay, unresolved: each now refuses at
            // evaluation, which is structural; a variable nothing read
            // moves nothing evaluated.
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: !doc.var_readers(id).is_empty(),
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::Rebind { body, from, to } => {
            if from == to {
                return Err(EditError::RebindIdentity {
                    name: doc.spoken_name(from),
                });
            }
            if from.kind != to.kind {
                return Err(EditError::RebindKindMismatch {
                    from: from.kind,
                    to: to.kind,
                });
            }
            // The target must denote a LIVE node (node existence now;
            // name-level resolution at evaluation — the Declare
            // carve-out's split, spec D3).
            if !new.nodes.contains_key(&to.node) {
                return Err(EditError::RebindTargetMissingNode {
                    name: doc.spoken_name(to),
                });
            }
            check_name_steps(doc, new, to)?;
            // The source must have ONCE existed (ids are monotone and
            // never reused): dead-but-once-lived is exactly the
            // NodeGone repair. One never minted is of a document saved
            // before an instance marked its copy's names, and a sited
            // repair reaches it.
            if !new.has_minted(from.node) && body.is_none() {
                return Err(EditError::RebindUnknownName {
                    name: doc.spoken_name(from),
                });
            }
            // A body's selections (`Doc::rewrite_selection_names`), or
            // else every payload site and the appearance store
            // (`Node::payload_names` lists the payload sites and
            // `Node::rebind_payload_names` is its rewriting twin, so no
            // payload carrier can be repaired here and missed there).
            // Zero sites = nothing to repair, refused.
            let mut name_sites = 0usize;
            let mut appearance_sites = 0usize;
            if let Some(body) = body {
                name_sites += new
                    .rewrite_selection_names(*body, &mut |name| (name == from).then(|| to.clone()));
            } else {
                for node in new.nodes_mut().values_mut() {
                    name_sites += node.rebind_payload_names(from, to);
                }
                // Appearance keys are rebind sites (the attribute rides
                // the name). A per-kind collision with an attribute
                // already on `to` is refused loudly: which value
                // survives would be an auto-pick —
                // `move_appearance_record` is the one home for that rule.
                // Each key keeps the body read it is read in (N1): only
                // the name moves.
                let keys: Vec<crate::appearance::AppearanceKey> = new
                    .appearance
                    .keys()
                    .filter(|key| key.name == *from)
                    .cloned()
                    .collect();
                for key in keys {
                    let Some(moved) = new.appearance.remove(&key) else {
                        continue;
                    };
                    appearance_sites += 1;
                    let onto = crate::appearance::AppearanceKey::new(key.at, to.clone());
                    move_appearance_record(doc, &mut new.appearance, moved, &onto)?;
                }
            }
            if name_sites + appearance_sites == 0 {
                return Err(EditError::RebindNoReferences {
                    name: doc.spoken_name(from),
                });
            }
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                // A payload name changed: content keys move and the
                // threading consumes them — structural, whichever
                // carrier held it. An appearance-only rebind is
                // presentation motion: no content key moves, nothing
                // recomputes.
                structural: name_sites > 0,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetAppearance { body, name, attr } => {
            // v1 scope: faces and bodies (M4-PLAN item 7); edges/
            // vertices stay a typed refusal until ratified.
            if !matches!(name.kind, EntityKind::Face | EntityKind::Body) {
                return Err(EditError::AppearanceWrongKind {
                    name: doc.spoken_name(name),
                });
            }
            // Node existence NOW, name-level resolution at evaluation
            // (the ruled Declare carve-out, applied to the second
            // name-referencing edit).
            check_appearance_name(doc, new, name)?;
            check_appearance_body(doc, new, *body, name)?;
            new.appearance
                .entry(crate::appearance::AppearanceKey::new(*body, name.clone()))
                .or_default()
                .attrs
                .insert(attr.kind(), attr.clone());
            // Presentation only: never structural, never a recompute.
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::ClearAppearance { body, name, kind } => {
            let not_set = || EditError::AppearanceNotSet {
                name: doc.spoken_name(name),
                kind: *kind,
            };
            let key = crate::appearance::AppearanceKey::new(*body, name.clone());
            let Some(rec) = new.appearance.get_mut(&key) else {
                return Err(not_set());
            };
            if rec.attrs.remove(kind).is_none() {
                return Err(not_set());
            }
            if rec.is_empty() {
                new.appearance.remove(&key);
            }
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetTolerance { eps } => {
            // The recorded ε's admission rule, by the one predicate the
            // save/load validator also asks of a snapshot
            // (`crate::doc::epsilon_admissible`).
            if !crate::doc::epsilon_admissible(*eps, tol) {
                return Err(EditError::InvalidTolerance {
                    value: *eps,
                    k: tol.get().k,
                });
            }
            new.epsilon = *eps;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                // ε parameterizes every content key (and every
                // predicate band): the whole cone recomputes.
                structural: true,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetAppearanceMeta {
            body,
            name,
            key,
            value,
        } => {
            // Same v1 scope and node-liveness carve-out as
            // SetAppearance: the metadata rides the SAME record.
            if !matches!(name.kind, EntityKind::Face | EntityKind::Body) {
                return Err(EditError::AppearanceWrongKind {
                    name: doc.spoken_name(name),
                });
            }
            check_appearance_name(doc, new, name)?;
            check_appearance_body(doc, new, *body, name)?;
            // D7's producer convention, by the one predicate
            // `MetaValue::require_versioned`, which the save/load
            // validator also calls. Only the WALK differs between the
            // two doors, and irreducibly: this door holds the one value
            // it is about to write, and the validator holds a map that
            // arrived whole.
            if let Err(error) = value.require_versioned() {
                return Err(EditError::MetaUnversioned {
                    name: doc.spoken_name(name),
                    key: key.clone(),
                    error,
                });
            }
            if let Some(path) = value.first_non_finite() {
                return Err(EditError::MetaNonFinite {
                    name: doc.spoken_name(name),
                    key: key.clone(),
                    path,
                });
            }
            new.appearance
                .entry(crate::appearance::AppearanceKey::new(*body, name.clone()))
                .or_default()
                .metadata
                .insert(key.clone(), value.clone());
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::ClearAppearanceMeta { body, name, key } => {
            let not_set = || EditError::MetaNotSet {
                name: doc.spoken_name(name),
                key: key.clone(),
            };
            let at = crate::appearance::AppearanceKey::new(*body, name.clone());
            let Some(rec) = new.appearance.get_mut(&at) else {
                return Err(not_set());
            };
            if rec.metadata.remove(key).is_none() {
                return Err(not_set());
            }
            if rec.is_empty() {
                new.appearance.remove(&at);
            }
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::AddConstraint {
            placement,
            mate,
            fresh,
        } => {
            let (ids, fresh) = rebundle(
                doc,
                new,
                reported,
                *placement,
                Some((**mate).clone()),
                &[],
                fresh,
            )?;
            EditRecord {
                minted: None,
                minted_constraints: ids,
                minted_var: None,
                structural: true,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::SetConstraints {
            placement,
            constraints,
            fresh,
        } => {
            let (ids, fresh) =
                add_constraints(doc, new, *placement, constraints.clone(), true, fresh)?;
            EditRecord {
                minted: None,
                minted_constraints: ids,
                minted_var: None,
                structural: true,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::RemoveConstraint {
            placement,
            constraint,
        } => removed(rebundle(
            doc,
            new,
            reported,
            *placement,
            None,
            &[*constraint],
            &[],
        )?),
        DocEdit::RemoveConstraints {
            placement,
            constraints,
        } => removed(rebundle(
            doc,
            new,
            reported,
            *placement,
            None,
            constraints,
            &[],
        )?),
        DocEdit::SetProduct { product } => {
            let read = product
                .as_ref()
                .map(|read| product_read(new, read))
                .transpose()?;
            new.product = read;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetYields { binder, yields } => {
            let unknown = |var: &VarRef| EditError::UnknownVar {
                var: var.clone(),
                door: CarryForwardDoor::Yields,
            };
            let Some(first) = doc.resolve_var(binder) else {
                return Err(unknown(binder));
            };
            let refused = |fault| EditError::Yields {
                binder: doc.spoken_var(first),
                fault,
            };
            let Some(index) = doc
                .var(first)
                .and_then(|held| held.def().index())
                .filter(|index| index.after().is_none())
            else {
                return Err(refused(YieldsFault::NotABinder));
            };
            let mut written = Vec::with_capacity(yields.len());
            for read in yields {
                let Some(var) = doc.resolve_var(read) else {
                    return Err(unknown(read));
                };
                written.push(var);
            }
            // The yield rules' one home (`Doc::yield_rule`), which every
            // arm and load ask too ([`yields_door`]).
            if let Some(rule) =
                doc.yield_rule(first, &written, &mut crate::repetition::Reach::own(doc))
            {
                return Err(refused(yields_fault(doc, rule)));
            }
            let index = crate::Index {
                count: index.count.clone(),
                seat: crate::IndexSeat::Binder { yields: written },
            };
            new.vars_mut()
                .insert(first, Var::written(crate::WrittenDef::Index(index)));
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetLabel { node, label } => {
            if !new.nodes.contains_key(node) {
                return Err(EditError::UnknownNode {
                    id: SpokenNode::absent(*node),
                });
            }
            if new.labels.get(node) == label.as_ref() {
                return Err(EditError::LabelUnchanged {
                    node: doc.spoken(*node),
                });
            }
            match label {
                Some(label) => new.labels_mut().insert(*node, label.clone()),
                None => new.labels_mut().remove(node),
            };
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: false,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
        DocEdit::SetBoundShape { node, shape } => {
            let fresh = set_bound_shape(doc, new, reported, *node, *shape)?;
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh,
                outputs: Vec::new(),
            }
        }
        DocEdit::UpdateReference { node, new_pin } => {
            // Three refusals, each naming its own subject — an unknown
            // id and a live-but-wrong-kind node are different mistakes
            // and must not collapse into one message.
            let Some(target) = new.nodes_mut().get_mut(node) else {
                return Err(EditError::UnknownNode {
                    id: SpokenNode::absent(*node),
                });
            };
            let Node::InstantiatePart { doc_ref, .. } = target else {
                return Err(EditError::UpdateOnNonInstance {
                    node: doc.spoken(*node),
                });
            };
            if doc_ref.pin == *new_pin {
                return Err(EditError::PinUnchanged {
                    node: doc.spoken(*node),
                    pin: *new_pin,
                });
            }
            // Only the version half moves: A4's document id answers
            // "which part", and no update ever changes that answer.
            doc_ref.pin = *new_pin;
            // Structural: the pin decides WHICH content this instance
            // materializes, so it is recipe shape, not a continuous
            // slot value — and it moves this document's own pin.
            EditRecord {
                minted: None,
                minted_constraints: Vec::new(),
                minted_var: None,
                structural: true,
                fresh: Vec::new(),
                outputs: Vec::new(),
            }
        }
    })
}

/// **A node removed** (D10: deleting a variable leaves its readers
/// unresolved, typed, never re-pointed): it leaves the node table, the
/// order and the label store, and its outputs leave
/// the variable table. Nothing is refused: the answer is the report of
/// what it stranded — each operand still reading one of its outputs
/// ([`Maintenance::StrandedRead`], [`stranded_reads`]), then DM7's
/// surviving names whose minting node just left
/// ([`stranded_references`]). The mint log keeps the ids: they are
/// never reused (D3). `before` is the document the door was handed.
fn remove_node<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    new: &mut Doc<P>,
    id: RecipeNodeId,
) -> Vec<Maintenance> {
    let outputs = new.outputs(id);
    if new.nodes_mut().remove(&id).is_none() {
        unreachable!("node {} is removed only while live", id)
    }
    let mut reported = stranded_reads(before, new, &outputs);
    reported.extend(stranded_axes(before, new));
    reported.extend(stranded_struts(before, new));
    reported.extend(stranded_references(before, new, id));
    new.labels_mut().remove(&id);
    for var in outputs {
        new.vars_mut().remove(&var);
        new.var_names_mut().remove(&var);
    }
    reported
}

/// The nodes of `doc` that read the selection `var`, in document order,
/// spoken from `before`.
fn selection_readers<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    var: VarId,
) -> Vec<SpokenNode> {
    doc.ids()
        .into_iter()
        .filter(|&id| {
            doc.node(id).is_some_and(|node| {
                node.operand_rows()
                    .iter()
                    .any(|&(_, read)| seat_reads(doc, read).contains(&var))
            })
        })
        .map(|id| before.spoken(id))
        .collect()
}

/// **The selections of `doc` that go with the edit** (VR7): unnamed,
/// with no reader left once the unread poses reading them go too. A
/// name one holds is stranded by nothing.
fn selections_going<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
) -> std::collections::BTreeSet<VarId> {
    doc.unread_anonymous_vars()
        .into_iter()
        .filter(|id| doc.selection(*id).is_some())
        .collect()
}

/// **What a read at a seat reaches**: the read itself, a selection's
/// body, through a pose written in place (an anonymous definition) every
/// read inside it, in read order, and through an anonymous source its
/// body read. A named pose or source is a read of its own and is not
/// walked: removing what it reads strands it, not the seat
/// ([`stranded_reads`]).
pub(crate) fn seat_reads<P>(doc: &Doc<P>, var: VarId) -> Vec<VarId> {
    reached(doc, var, false)
}

/// **What a read at a seat reads, through every pose**: [`seat_reads`],
/// walking a named pose as one written in place. The seat's rules on
/// the selections it reads ([`selection_body_fault`]) hold however the
/// pose reaching them is spelled: a mate side reading `flip(q)` reads
/// `q`'s face at the side. The edit door and the load door gather the
/// selections they hold to those rules here.
pub(crate) fn seat_selections<P>(doc: &Doc<P>, var: VarId) -> Vec<VarId> {
    reached(doc, var, true)
        .into_iter()
        .filter(|&leaf| doc.selection(leaf).is_some())
        .collect()
}

fn reached<P>(doc: &Doc<P>, var: VarId, named: bool) -> Vec<VarId> {
    fn walk<P>(doc: &Doc<P>, var: VarId, named: bool, out: &mut Vec<VarId>) {
        if out.contains(&var) {
            return;
        }
        out.push(var);
        match doc.var(var).map(crate::Var::def) {
            Some(crate::var::VarDef::Select(select)) => walk(doc, select.body.read, named, out),
            Some(crate::var::VarDef::Pose(def)) if named || doc.var_name(var).is_none() => {
                for (_, &read, _, _) in def.reads() {
                    walk(doc, read, named, out);
                }
            }
            Some(crate::var::VarDef::Source(body)) if named || doc.var_name(var).is_none() => {
                walk(doc, body.read, named, out);
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(doc, var, named, &mut out);
    out
}

/// **Every operand of `doc` reading one of `removed`**, directly, as a
/// selection's body or through a pose written in place ([`seat_reads`]),
/// in document order and within a node in field order, as the strand
/// rows a removal reports, spoken from `before`, which still holds them.
fn stranded_reads<P: crate::program::ProfilePayload>(
    before: &Doc<P>,
    doc: &Doc<P>,
    removed: &[VarId],
) -> Vec<Maintenance> {
    doc.nodes
        .iter()
        .flat_map(|(&node, n)| {
            n.operand_rows().into_iter().flat_map(move |(slot, read)| {
                seat_reads(doc, read)
                    .into_iter()
                    .filter(|var| removed.contains(var))
                    .map(move |var| Maintenance::StrandedRead {
                        node: before.spoken(node),
                        slot,
                        var: before.spoken_var(var),
                    })
            })
        })
        .collect()
}

/// **One index of an indexed read as the door writes it**
/// ([`SlotId::Index`]): a `Count` formula, lowered as a slot's is and
/// held to the reads a slot's are.
fn lower_index<P>(
    new: &mut Doc<P>,
    lowering: &Lowering,
    spoken: &SpokenNode,
    slot: SlotId,
    formula: &Formula,
) -> Result<VarId, EditError> {
    let mut formula = formula.clone();
    zero_at(slot.dimension(), &mut formula);
    let formula = &formula;
    slot_admits(slot, profile::ReadAs::default(), formula)?;
    let var = lowering
        .slot(new, formula)
        .map_err(|fault| fault.at(new, spoken.clone(), ExprSite::Slot(slot)))?;
    if !lowering.kept.contains(&var) {
        check_reads(
            new,
            spoken,
            ExprSite::Slot(slot),
            &Expr::var(var, slot.expr_dimension()),
        )?;
    }
    Ok(var)
}

/// **What dimension a held slot takes** ([`Doc::slot_dimension`]),
/// refused where the document holds no such node, or the node no such
/// slot.
fn held_slot<P: crate::program::ProfilePayload>(
    new: &Doc<P>,
    before: &Doc<P>,
    id: RecipeNodeId,
    slot: SlotId,
) -> Result<SlotDimension, EditError> {
    if !new.nodes.contains_key(&id) {
        return Err(EditError::UnknownNode {
            id: SpokenNode::absent(id),
        });
    }
    // Whether the node HAS the slot is this door's own question: the
    // subject is an address a caller named, and `SetParam` aimed at a
    // radius on an extrude is a reachable mistake rather than the
    // node-layer invariant `Node::formula_dimension_fault` asserts.
    match new.slot_dimension(id, slot) {
        SlotDimension::Absent => Err(EditError::UnknownSlot {
            id: before.spoken(id),
            slot,
        }),
        held => Ok(held),
    }
}

/// Shared slot-write path: node exists, slot exists, dimension
/// matches, the formula lowers and its reads hold — then the slot
/// stores the variable it lowers to (VR4), its fresh table minted
/// first.
fn set_slot<P: Clone + crate::program::ProfilePayload>(
    new: &mut Doc<P>,
    before: &Doc<P>,
    id: RecipeNodeId,
    slot: SlotId,
    formula: &Formula,
    fresh: &[FreshEntry],
) -> Result<Vec<VarId>, EditError> {
    let takes = held_slot(new, before, id, slot)?.dimension();
    let spoken = before.spoken(id);
    let mut formula = formula.clone();
    zero_at(takes, &mut formula);
    let formula = &formula;
    // D6's comparison, from its one home ([`slot_admits`]) — the same
    // rule the node-wide walk asks, of a formula the node does not
    // hold yet. A value claim's bound is held to its value instead
    // (E10), in the words the insert refuses it with.
    let read = before.node(id).and_then(Node::read_as).unwrap_or_default();
    slot_admits(slot, read, formula)?;
    // Where nothing says what the slot takes, the formula does.
    let dim = takes.unwrap_or(formula.dim());
    if let Some(AssertionBoundFault { measured, bound }) =
        AssertionBoundFault::against(dim, formula.dim())
    {
        return Err(EditError::AssertionDimension {
            node: spoken,
            measured,
            bound,
        });
    }
    let lowering = Lowering::start(new, fresh)?;
    let var = lowering
        .slot(new, formula)
        .map_err(|fault| fault.at(new, spoken.clone(), ExprSite::Slot(slot)))?;
    let reader = Expr::var(var, dim);
    check_reads(new, &spoken, ExprSite::Slot(slot), &reader)?;
    // A line's number is held by the line the node reads.
    let line = new.nodes.get(&id).and_then(|n| Some(new.axis_line(n)?.0));
    let target = match slot {
        SlotId::AxisLine(at) => line
            .and_then(|line| new.vars_mut().get_mut(&line)?.pose2_mut())
            .and_then(|def| def.scalar_mut(at)),
        _ => new.nodes_mut().get_mut(&id).and_then(|n| n.expr_mut(slot)),
    };
    let Some(target) = target else {
        return Err(EditError::UnknownSlot { id: spoken, slot });
    };
    *target = var;
    lowering.finish(new)
}

/// **The door of [`DocEdit::SetBoundShape`]**: `id`'s claim in `shape`.
/// A clearance keeps the ends [`crate::ClearanceBounds::reshaped`]
/// keeps; an end it gains is written at the constant `0`, and the high
/// end `= c` gains as a band reads `c` again, each lowered as the slot
/// door lowers a formula ([`Lowering::slot`]). Each end it drops that
/// read a variable other than an anonymous one is reported
/// ([`Maintenance::BoundDropped`]). The shape the claim already has is
/// refused ([`BoundShapeFault::Unchanged`]).
fn set_bound_shape<P: Clone + crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &mut Doc<P>,
    reported: &mut Vec<Maintenance>,
    id: RecipeNodeId,
    shape: crate::BoundShape,
) -> Result<Vec<VarId>, EditError> {
    let spoken = doc.spoken(id);
    let refused = |fault| EditError::BoundShape {
        node: spoken.clone(),
        fault,
    };
    let Some(held) = new.nodes_mut().get_mut(&id) else {
        return Err(EditError::UnknownNode {
            id: SpokenNode::absent(id),
        });
    };
    let Node::Assertion(claim) = held else {
        return Err(refused(BoundShapeFault::NotAnAssertion));
    };
    if claim.shape() == Some(shape) {
        return Err(refused(BoundShapeFault::Unchanged { shape }));
    }
    let bounds = match claim {
        crate::measure::Claim::Value { relation, .. } => {
            *relation = shape
                .relation()
                .ok_or_else(|| refused(BoundShapeFault::BandOverValue))?;
            return Ok(Vec::new());
        }
        crate::measure::Claim::Clearance { bounds, .. } => bounds.clone(),
        crate::measure::Claim::Releases { .. } | crate::measure::Claim::LeastDraft { .. } => {
            return Err(refused(BoundShapeFault::OneShape));
        }
    };
    let (reshaped, dropped) = bounds.reshaped(shape);
    for (end, var) in dropped {
        let mut reads = Vec::new();
        held_reads(doc, var, &mut reads);
        if !reads.is_empty() {
            reported.push(Maintenance::BoundDropped {
                assertion: spoken.clone(),
                end,
                reads: reads.into_iter().map(|var| doc.spoken_var(var)).collect(),
            });
        }
    }
    let kept = |at: crate::BoundEnd| {
        reshaped
            .rows()
            .into_iter()
            .find_map(|(slot, end)| match end {
                crate::ReshapedEnd::Kept(var) if slot == SlotId::ClearanceBound(at) => Some(*var),
                _ => None,
            })
    };
    let lowering = Lowering::none();
    let mut written = Vec::new();
    for (slot, end) in reshaped.rows() {
        let formula = match end {
            crate::ReshapedEnd::Kept(_) => continue,
            crate::ReshapedEnd::Gained => Formula::zero(Dimension::Length),
            crate::ReshapedEnd::Echo(at) => {
                let Some(source) = kept(*at) else {
                    unreachable!("an echo reads an end the reshape kept")
                };
                Formula::from(doc.written(&Expr::var(source, Dimension::Length)))
            }
        };
        let var = lowering
            .slot(new, &formula)
            .map_err(|fault| fault.at(new, spoken.clone(), ExprSite::Slot(slot)))?;
        written.push(var);
    }
    // `try_map` walks the ends low to high, as `rows` does.
    let mut written = written.into_iter();
    let Ok(bounds) = reshaped.try_map(|end| {
        Ok::<_, core::convert::Infallible>(match end {
            crate::ReshapedEnd::Kept(var) => *var,
            crate::ReshapedEnd::Gained | crate::ReshapedEnd::Echo(_) => {
                written.next().unwrap_or_else(|| {
                    unreachable!("each end the reshape did not keep was written above")
                })
            }
        })
    });
    let Some(Node::Assertion(crate::measure::Claim::Clearance { bounds: held, .. })) =
        new.nodes_mut().get_mut(&id)
    else {
        unreachable!("the clearance read above is still the node's claim");
    };
    *held = bounds;
    lowering.finish(new)
}

/// **The variables `var` reads that outlive it**, into `out` in id
/// order: `var` itself when it is named or a node's output, and
/// otherwise, an anonymous variable being its reader's formula, what
/// its definition reads.
fn held_reads<P>(doc: &Doc<P>, var: VarId, out: &mut Vec<VarId>) {
    let Some(held) = doc.var(var) else {
        return;
    };
    if doc.var_name(var).is_some() || held.def().output().is_some() {
        if let Err(at) = out.binary_search(&var) {
            out.insert(at, var);
        }
        return;
    }
    if held.def().computed() == Some(Computed::ByFormula) {
        for read in doc.definition_reads(var) {
            held_reads(doc, read, out);
        }
    }
}

impl<P: Clone + crate::program::ProfilePayload> Doc<P> {
    /// Method form of [`apply`] (spec D2's pure edit entry point —
    /// pure over the document and the reach).
    pub fn apply(&self, edit: &DocEdit<P>, tol: Tol) -> Result<Applied<P>, EditError> {
        apply(self, edit, tol)
    }

    /// Replay a logged edit list from the EMPTY document under the
    /// given identity (spec D7): the result reproduces the edits'
    /// document BIT-IDENTICALLY (floats are stored exactly; ids
    /// re-mint deterministically; nothing is solved —
    /// [`apply_replayed`] — so no store is in hand and none is needed). The document id is supplied, not
    /// replayed: identity is authored data the log never carries
    /// (ASM-1 D-1).
    ///
    /// The answer is the document, not the maintenance its edits
    /// performed: [`Applied::maintenance`] is a fact about ONE
    /// application, reported to the caller who made it, and what it
    /// did is already in the document it produced — a removed
    /// variable is gone, and a stranded
    /// name (DM7) resolves to nothing until rebound, which the next
    /// evaluation reports typed (N5). The replayed document is the
    /// state, which is what a save file holds (GQ3); the round trip is
    /// lossless because the same delete against the replayed document reports
    /// the same strands, which DM7's round-trip row pins.
    ///
    /// # Errors
    ///
    /// [`apply_replayed`]'s.
    pub fn replay(
        id: crate::DocumentId,
        log: &[DocEdit<P>],
        tol: Tol,
    ) -> Result<Doc<P>, EditError> {
        let mut doc = Doc::empty(id, tol);
        for edit in log {
            doc = apply_replayed(&doc, edit, tol)?.doc;
        }
        Ok(doc)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic, clippy::expect_used)]

    use super::DocEdit;
    use crate::program::ProfileProgram;
    use crate::test_support::len;

    /// **The constraint question is answered by the edit too**: the
    /// insert of a placement holding a mate, an `AddConstraint` and a
    /// re-point at a mate's pose write a constraint, and nothing else
    /// does — not the insert of another node, not a slot edit at a
    /// value's number (a number, never a kind), not the
    /// rebind that moves a face (a reference, not the constraint), not
    /// the structural edit that shrinks a pattern under one. The
    /// per-constraint admission is asked at exactly the edits this
    /// answers `true` for.
    #[test]
    fn exactly_the_mate_insert_writes_a_mates_datum() {
        let id = crate::node::RecipeNodeId::new(0, 1);
        let name = |node| crate::names::StableName {
            kind: crate::names::EntityKind::Face,
            node,
            path: vec![],
        };
        let plane = |node| {
            crate::Operand::Pose(Box::new(crate::pose::PoseDef::Plane {
                face: crate::Operand::from(crate::node::SitedFace::at_mint(
                    crate::names::FaceName::new(name(node)).expect("a face"),
                )),
            }))
        };
        let mate = crate::mate::Mate {
            on: plane(crate::node::RecipeNodeId::new(0, 3)).into(),
            to: plane(crate::node::RecipeNodeId::new(0, 2)).into(),
            sensed: Some(crate::mate::Sensed::new(crate::mate::MateSense::Same)),
        };
        let constraint = crate::node::ConstraintId(crate::MintId::new(0, 4));
        let writing: [DocEdit<ProfileProgram>; 3] = [
            DocEdit::place(
                crate::BodyRead::plain(crate::node::RecipeNodeId::new(0, 3)),
                crate::Operand::Var(crate::VarId::WORLD),
                vec![crate::mate::Constraint::of_mate(
                    crate::node::ConstraintId::placeholder(1),
                    mate.clone(),
                )],
            ),
            DocEdit::AddConstraint {
                placement: id,
                mate: Box::new(mate.clone()),
                fresh: Vec::new(),
            },
            DocEdit::SetParam {
                node: id,
                slot: crate::node::SlotId::Operand(crate::OperandSlot::Side {
                    constraint,
                    side: crate::mate::MateSide::To,
                }),
                value: plane(crate::node::RecipeNodeId::new(0, 5)).into(),
                fresh: Vec::new(),
            },
        ];
        for edit in &writing {
            assert!(edit.writes_a_mates_datum(), "{edit:?} writes a constraint");
        }
        let step = crate::node::SlotId::ValueSpin { constraint };
        let at_a_step: [DocEdit<ProfileProgram>; 2] = [
            DocEdit::SetParam {
                node: id,
                slot: step,
                value: crate::test_support::ang(0.5).into(),
                fresh: Vec::new(),
            },
            DocEdit::SetExpression {
                path: crate::expr::ExprPath {
                    node: id,
                    slot: step,
                    path: vec![],
                },
                expr: crate::test_support::ang(0.5),
            },
        ];
        for edit in &at_a_step {
            assert!(
                !edit.writes_a_mates_datum(),
                "{edit:?} moves a value's number, never its kind"
            );
        }
        let others: [DocEdit<ProfileProgram>; 4] = [
            DocEdit::InsertNode {
                node: Box::new(crate::node::Node::Tube {
                    major_radius: len(1.0),
                    window: crate::node::TubeWindow::Full,
                    minor_radius: len(0.25),
                }),
                fresh: Vec::new(),
            },
            DocEdit::Rebind {
                body: None,
                from: name(id),
                to: name(crate::node::RecipeNodeId::new(0, 2)),
            },
            DocEdit::SetStructuralParam {
                node: id,
                slot: crate::node::SlotId::VDegree,
                expr: crate::Formula::count(1),
                fresh: Vec::new(),
            },
            DocEdit::SetParam {
                node: id,
                slot: crate::node::SlotId::RevolveAngle,
                value: crate::test_support::ang(0.5).into(),
                fresh: Vec::new(),
            },
        ];
        for edit in &others {
            assert!(
                !edit.writes_a_mates_datum(),
                "{edit:?} writes no mate's datum; what it strands is the solve's"
            );
        }
    }
}

/// **The sentence a pick that picks no piece is refused in**
/// ([`pick_fault`]'s answer), its subject the read refused: the edit
/// door's seat, the product slot's read, the load door's variable.
pub(crate) struct PicksNoPiece<S> {
    /// The read refused.
    pub(crate) read: S,
    /// The verb, agreeing with it.
    pub(crate) picks: &'static str,
    /// The step of the path that names no piece.
    pub(crate) at: Option<usize>,
}

impl<S: crate::Put> crate::Put for PicksNoPiece<S> {
    fn put(self, f: &mut Sentence) {
        crate::Put::put(self.read, f);
        let _ = write!(f, " {} no piece: ", self.picks);
        let _ = match self.at {
            Some(at) => write!(
                f,
                "step {} of its path names no one operand of the assemble the walk reaches",
                at + 1
            ),
            None => f.write_str("it reads no placement's copy, or its path is empty"),
        };
    }
}

/// **Why a read is no product** ([`EditError::ProductRead`]).
#[derive(Debug, Clone, PartialEq)]
pub enum ProductReadFault {
    /// The read names no live variable.
    Unresolved,
    /// The read is a live source, and the body it reads is gone.
    SourceBodyGone {
        /// The source.
        source: Box<SpokenVar>,
    },
    /// The variable read is of another kind than `Body`.
    Kind {
        /// Its kind.
        found: VarKind,
    },
    /// The body read is in another space than the world.
    Space {
        /// The space it is in.
        space: Box<crate::spoken::SpokenSpace>,
    },
    /// The slot reads one member of a family, through a source. A member
    /// is a body (D10 `[repetition]`), and a placement or a `⊔` reads
    /// one; the product's gather does not, so the slot refuses it rather
    /// than gather the family whole.
    Member,
    /// The body read reads an index, so it is one member at each value
    /// of it, and a reader outside its binder reads only what the
    /// binder yields (D10 `[repetition]`).
    PerMember,
    /// A pick written at the slot picks no piece ([`EditError::PickPath`]'s
    /// rule).
    Path {
        /// The step that names no piece, `None` where the read is no
        /// copy or the path is empty.
        at: Option<usize>,
    },
}

impl crate::Say for ProductReadFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Unresolved => f.write_str("it names no live variable"),
            Self::SourceBodyGone { source } => say!(
                f,
                "it reads ",
                by.var(source),
                ", a source whose body is no longer in this document"
            ),
            Self::Kind { found } => write!(
                f,
                "it reads {} {found}, not a body",
                crate::sentence::article(&found.to_string())
            ),
            Self::Space { space } => {
                say!(f, "its body is in ", Said(&space, by), ", not the world")
            }
            Self::Member => f.write_str(
                "it reads one member of a family, which the product's gather does not read",
            ),
            Self::PerMember => f.write_str(
                "it reads a body that reads an index, which is one member at each value; the \
                 product reads a family its binder yields",
            ),
            Self::Path { at } => say!(
                f,
                PicksNoPiece {
                    read: "it",
                    picks: "picks",
                    at: *at
                }
            ),
        }
    }
}

/// **A yield rule, in the door's words** ([`YieldsFault`]).
fn yields_fault<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    rule: crate::repetition::YieldRule,
) -> YieldsFault {
    use crate::repetition::YieldRule as R;
    let spoken = |var| Box::new(doc.spoken_var(var));
    match rule {
        R::Nothing => YieldsFault::Nothing,
        // A yield the door resolved is live; one an edit removed went
        // with its variable (`Maintenance::YieldRemoved`).
        R::NotLive(var) | R::Outside(var) => YieldsFault::Outside { var: spoken(var) },
        R::Index(var) => YieldsFault::Index { var: spoken(var) },
        R::Twice(var) => YieldsFault::Twice { var: spoken(var) },
        R::Elsewhere { var, binder } => YieldsFault::Elsewhere {
            var: spoken(var),
            binder: spoken(binder),
        },
    }
}

/// **The yield rules on every arm** (D10 `[repetition]`): an edit that
/// leaves a binder breaking a rule it did not break before refuses
/// ([`EditError::Yields`]) — a redefinition that leaves a yield reading
/// none of its binder's indices, say. `doc` is the document the edit
/// entered and `new` the one it would leave.
fn yields_door<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    new: &Doc<P>,
) -> Result<(), EditError> {
    let before = doc.yield_faults();
    match new
        .yield_faults()
        .into_iter()
        .find(|fault| !before.contains(fault))
    {
        None => Ok(()),
        Some((binder, rule)) => Err(EditError::Yields {
            binder: new.spoken_var(binder),
            fault: yields_fault(new, rule),
        }),
    }
}

/// Its sentence, each node said by tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for ProductReadFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

/// **The body a `SetProduct` read names**, held to be a `Body` in the
/// world ([`EditError::ProductRead`]). The slot reads its body as a
/// node's body seat does ([`lower_read`]): a node, a port or a variable
/// by id or name is itself, and a pick or a source written in place is
/// minted as an anonymous variable the slot alone reads (VR2). A read the
/// seat lowering refuses is refused in the slot's words where it names
/// the read (it resolves to nothing, to another kind, or picks no
/// piece); any other refusal (an index formula of a source written in
/// place) is the lowering's own.
fn product_read<P: Clone + crate::program::ProfilePayload>(
    doc: &mut Doc<P>,
    read: &crate::Operand,
) -> Result<VarId, EditError> {
    let refused = |fault| EditError::ProductRead {
        read: Box::new(read.clone()),
        fault,
    };
    // A selection or a pose is no body: refused before it is minted.
    if matches!(
        read,
        crate::Operand::Select { .. } | crate::Operand::Pose(_)
    ) {
        return Err(refused(ProductReadFault::Unresolved));
    }
    // The product reads one body, or a family a binder yields whole.
    let lower = |doc: &mut Doc<P>, kind: VarKind| {
        let body = crate::SlotKind::Is(kind);
        lower_read(
            doc,
            &|| SpokenNode::absent(RecipeNodeId::WORLD),
            SlotId::Operand(crate::OperandSlot::Source),
            read,
            body,
            Reader::of(body),
        )
    };
    let mut trial = doc.clone();
    let var = match lower(&mut trial, VarKind::Body) {
        Err(EditError::SlotVarKind {
            found: VarKind::Bodies,
            ..
        }) => lower(doc, VarKind::Bodies),
        written => {
            *doc = trial;
            written
        }
    }
    .map_err(|error| match error {
        EditError::UnresolvedInput { .. }
        | EditError::DefinesNothing { .. }
        | EditError::AmbiguousOutput { .. }
        | EditError::OperandUnresolved { .. } => refused(ProductReadFault::Unresolved),
        EditError::SlotVarKind { found, .. } => refused(ProductReadFault::Kind { found }),
        EditError::PickPath { at, .. } => refused(ProductReadFault::Path { at }),
        other => other,
    })?;
    if doc.unresolved_read(var).is_some() {
        let live_source = doc
            .var(var)
            .is_some_and(|held| matches!(held.def(), VarDef::Source(_)));
        return Err(refused(if live_source {
            ProductReadFault::SourceBodyGone {
                source: Box::new(doc.spoken_var(var)),
            }
        } else {
            ProductReadFault::Unresolved
        }));
    }
    match product_fault(doc, var) {
        None => Ok(var),
        Some(fault) => Err(refused(fault)),
    }
}

/// **What is wrong with the slot reading `var`**: a live variable of
/// another kind than `Body`, a body that reads an index and that no
/// binder yields (one member at each value, read only inside its
/// binder: D10 `[repetition]`'s containment), or a body outside the
/// world. `None` for a slot that reads a body in the world, and for one
/// whose variable or space is gone, which is a stranded reader
/// ([`crate::ProductError::StrandedProduct`]).
///
/// The one home of the slot's rules: `SetProduct`'s door, every other
/// arm (an edit that leaves the slot on a k-reader refuses) and load
/// all ask it.
pub(crate) fn product_fault<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    var: VarId,
) -> Option<ProductReadFault> {
    let held = doc.var(var)?;
    if held.kind() != VarKind::Body {
        return Some(ProductReadFault::Kind { found: held.kind() });
    }
    if doc.yielding(var).is_none() && !doc.var_reach(var).is_none() {
        return Some(ProductReadFault::PerMember);
    }
    if doc.through_sources(var).is_indexed() {
        return Some(ProductReadFault::Member);
    }
    match doc.space_of(var) {
        Some(VarId::WORLD) | None => None,
        Some(space) => Some(ProductReadFault::Space {
            space: Box::new(doc.spoken_space(space)),
        }),
    }
}
