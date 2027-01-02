//! The document session: everything the panels operate on, and the
//! typed operations that operate on it.
//!
//! # What this module is allowed to contain
//!
//! The driver, and nothing else. `session` owns [`DocSession`] and
//! dispatches [`SessionOp`]; what stays here is that state, its
//! `Gesture`, its [`Derived`] block with the [`LandedRun`] inside it,
//! [`Landing`], [`AtRestBadge`], [`Outstanding`],
//! [`DocSession::perform`]
//! and the operation doors — every door mutates the session, and
//! `perform`'s dispatch is the one place an operation becomes state.
//! The three values are what the session says about itself and are
//! minted nowhere else.
//!
//! The values those doors speak in are vocabularies beside it, six of
//! them: what is selected is [`select`], the refusal ladder with its
//! recourse wording is [`refuse`], the operation vocabulary itself is
//! [`op`], the authoring specs and their lowering to nodes are
//! [`author`], the delete cascade's wording is [`delete`], and the
//! `range?` reading is [`range`] (`crates/viewer/README.md`, Module
//! boundaries). None of their `use` blocks names [`DocSession`].
//!
//! # One shape, from the toolkit and from a test
//!
//! G1's rule is that every operation the GUI performs is itself API.
//! [`SessionOp`] is that vocabulary for the panels, [`DocSession::perform`]
//! is the only function that performs one, and [`OpOutcome`] reports
//! what it emitted. A widget's job is to name an op; a test's job is to
//! name the same op and read the outcome. Nothing the panels can do is
//! expressible only as a click.
//!
//! # Preview and commit are the same edit, entered differently
//!
//! A continuous gesture — dragging a slider over a dimension —
//! evaluates PREVIEW edits against a scratch document and commits
//! exactly one `DocEdit` on release. The scratch document is a value
//! beside the history, never in it, so a gesture leaves no trace if it
//! is abandoned and exactly one undo step if it is not. Transient
//! gesture state (which slot, the value in flight) lives here in layer
//! 3 and never enters the document.
//!
//! # Every edit re-enters at the same door
//!
//! `apply` is pure, so a committed edit produces a new document value,
//! which is pushed onto the history and submitted to the evaluation
//! seam under a fresh generation. There is one such door
//! ([`DocSession::commit`]) and one submit ([`DocSession::request_eval`]);
//! undo, redo, open and every edit route through them, which is why
//! "the picture agrees with the document" is a property of the
//! structure rather than of each call site remembering.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pncad::document::coincide::KeptProofs;
use pncad::document::pose::{PoseRole, RoleRead};
use pncad::document::{
    CheckId, ChecksError, ChecksReport, ContentPin, Dimension, DimensionError, Doc, DocEdit,
    DocRef, DocumentId, EditError, EvalOptions, Evaluation, Formula, FreeValue, FreeVar, Halted,
    HeldNodes, HeldVersion, KeptResults, Label, LoopEntry, LoopProgram, Maintenance, Node, Operand,
    OperandSlot, PartResolver, ProductError, ProfileProgram, RecipeNodeId, Recorded, Recording,
    RunOf, SlotId, StepId, SweepMotion, VarId, VarName, apply, parse_formula,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use pncad::quantity::UnitDef;
use pncad::select::Resolution;
use pncad::topo::{AtRestBody, OpenFaces, Opening, OpeningMode};
use pncad::workspace::{HistoryArea, Missing, Replaces, WorkspaceError};

use crate::blend::BlendKindChoice;
use crate::combine::{self, PatternOutputChoice, StepClearFault};
use crate::display::{DisplayFault, DisplayState, DisplayView};
use crate::docio::{self, DirResolver, HandedDocument, NoFile};
use crate::evalseam::{
    CertifyDone, CertifyRequest, CertifyService, CheckDone, CheckRequest, CheckService, DoorDone,
    DoorRequest, DoorService, EvalRequest, EvalService, InlineCertifier, InlineChecker,
    InlineEvaluator, InlineProver, InlineRanger, InlineTrier, ProductRead, RangeReport,
    RangeRequest, RangeRun, RangeService, RangeState, TrialService, Word,
};
use crate::g1;
use crate::generation::{Generation, KeyedMemo, Landed, Moment, RunMemo};
use crate::graph::RecipeGraph;
use crate::history::{History, HistoryId, Rehome};
use crate::layout::{self, Layout, LayoutFault, LayoutReport};
use crate::lists::{Makes, Plan, Results};
use crate::nodes::{self, NodeRow};
use crate::nodes::{Settled, Waits};
use crate::page::HandedFile;
use crate::parts::{self, PartFiles};
use crate::pickcache;
use crate::platform::Folders;
use crate::props::{self, Notation, SlotDriver, SlotRow, SlotValue};
use crate::sketch;
use crate::spaces::Stands;

pub mod author;
pub mod delete;
pub mod op;
pub mod product;
pub mod range;
pub mod refuse;
pub mod select;

pub use author::{
    BooleanSpec, EachMember, EachOffer, PartSelectSpec, PatternDirection, PatternRuleSpec, Relation,
};
pub use delete::DeleteAffordance;
pub use op::{
    AssertedClaim, AssertedSeat, CancelDoor, Creation, DatumSeat, FileStands, FreeMoveName,
    GestureName, Kept, MouldClaim, NamingEntry, OpOutcome, PlaceTarget, PlacementBase, ProbeFrame,
    PullSense, Repicked, SaveAct, Saved, SessionOp, TakenPlane, ToolPlane, Unnamed,
    ValueGestureName,
};
pub use range::{RangeReading, RangeTarget};
pub use refuse::{
    AnywayChoice, BundleRefusal, FILE_NAME_BYTES, FileName, FileNameFault, GestureFrameFault,
    HeadChoice, NodeKindWanted, ParseRefusal, RESERVED_FILE_NAMES, Refusal, SaveChoice, Step,
    StillReads, admits, admits_read, no_document_directory,
};
pub use select::{
    EdgeSelection, FaceSelection, Holds, HoldsNothing, Hovered, Selection, Standing,
    VertexSelection,
};

/// What a gesture is dragging.
#[derive(Clone, Debug)]
enum GestureTarget {
    /// A node's named slot, with its dimension ([`props::slot_dimension`])
    /// and the display unit its literal remembered when the gesture opened.
    ///
    /// Captured at `begin_gesture` rather than re-read per preview
    /// because a gesture is defined against its BASE document (the one
    /// every preview is applied to), and the notation is a fact about
    /// that base. Re-reading it would read the scratch document the
    /// previews are writing — the gesture's own output.
    Slot {
        node: RecipeNodeId,
        slot: SlotId,
        dimension: Dimension,
        unit: Option<UnitDef>,
    },
    /// A document variable, with the dimension it is declared at.
    ///
    /// **No unit, and it is not the slot arm's omission.** A slot's
    /// edit rebuilds the literal, so the notation has to be carried
    /// into it or the drag rewrites it; a variable's edit is the
    /// value door (`DocEdit::SetVarValue`), which writes a number
    /// into the standing declaration and leaves the authored unit
    /// beside it untouched. There is nothing here for a captured unit
    /// to protect. The panel still SHOWS the drag in the variable's
    /// written unit — it converts before the value crosses into this
    /// layer, which is canonical throughout.
    Variable { var: VarId, dimension: Dimension },
}

impl GestureTarget {
    /// This target's dimension — a slot's as the document fixes it, a
    /// variable's from its declaration.
    fn dimension(&self) -> Dimension {
        match self {
            Self::Slot { dimension, .. } | Self::Variable { dimension, .. } => *dimension,
        }
    }

    /// Which arm a dragged `f64` becomes, through
    /// [`SlotValue::of`] — the one home for that rule, refusal
    /// included.
    ///
    /// # Errors
    ///
    /// [`SlotValue::of`]'s, for a `Count` target where the literal door
    /// is not on the path: `Formula::literal`'s own finiteness refusal,
    /// or a count no `i64` holds.
    fn value_of(&self, value: f64) -> Result<SlotValue, pncad::document::DimensionError> {
        SlotValue::of(self.dimension(), value)
    }

    /// What an operation has to name to drive this gesture: the
    /// subject half of this target, without the facts the begin
    /// looked up.
    ///
    /// A target carries the display unit or the declared dimension
    /// its begin read off the base document; an operation arriving
    /// from the chrome carries neither and has no business asserting
    /// them. So the comparison that decides whether a preview belongs
    /// to the open gesture is over [`ValueGestureName`], and this is
    /// the one place a target becomes one.
    fn name(&self) -> ValueGestureName {
        match self {
            Self::Slot { node, slot, .. } => ValueGestureName::Slot {
                node: *node,
                slot: *slot,
            },
            Self::Variable { var, .. } => ValueGestureName::Variable(*var),
        }
    }

    /// The edit that writes `value` into this target.
    ///
    /// A variable's edit is the VALUE door, so the variable's
    /// declaration — its dimension and any distribution — is read off
    /// the document by the edit itself rather than reassembled here.
    fn edit(
        &self,
        doc: &Doc<ProfileProgram>,
        value: SlotValue,
    ) -> Result<DocEdit<ProfileProgram>, DimensionError> {
        match self {
            Self::Slot {
                node, slot, unit, ..
            } => props::slot_edit(doc, *node, *slot, value, *unit),
            // A count dragged on an index is its count, as typed text is.
            Self::Variable { var, .. } => Ok(match value {
                SlotValue::Count(count) => {
                    props::index_count_edit(doc, *var, Formula::count(count))
                }
                SlotValue::Continuous(_) => None,
            }
            .unwrap_or_else(|| props::variable_edit(*var, value))),
        }
    }
}

/// What a value gesture holds for its life: layer-3 state only.
///
/// The value in flight is not here — it is [`g1::Slot`]'s, along with
/// the three rules that move it.
#[derive(Debug)]
struct Gesture {
    target: GestureTarget,
    /// The document the previews are applied to — the history's
    /// current value, held so each preview replaces the last rather
    /// than stacking.
    base: Doc<ProfileProgram>,
}

/// **The value drag's words for the three G1 states**, declared once
/// and handed to [`g1::Slot`] at every door.
///
/// The machine is shared with the free-move probe and the
/// vocabularies are not: these three sentences are about a field's
/// drag, and the probe's three are about a space's display frame
/// ([`crate::display::DisplayFault`]).
fn gesture_words() -> g1::Refusals<Refusal> {
    g1::Refusals {
        none: Refusal::NoGesture,
        in_flight: Refusal::GestureInFlight,
        wrong: Refusal::WrongGesture,
    }
}

/// Whether `expr` reads any variable, by id or by name.
fn reads_a_variable(expr: &Formula) -> bool {
    let (mut ids, mut names) = (Vec::new(), Vec::new());
    expr.var_reads(&mut ids);
    expr.named_reads(&mut names);
    !ids.is_empty() || !names.is_empty()
}

/// Refuse a drag over a driven slot, with the
/// affordance, or say the slot is not there.
///
/// Over a document rather than over the session, so a begin's target
/// check can run inside [`g1::Slot::begin`]'s closure, where the
/// session's gesture field is already borrowed.
fn guard_driven(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    slot: SlotId,
    notation: Notation,
) -> Result<(), Refusal> {
    let row = props::slot_rows(doc, node)
        .into_iter()
        .find(|row| row.slot == slot)
        .ok_or_else(|| Refusal::NoSuchSlot {
            node: doc.spoken(node),
            called: props::slot_called(doc, node, slot),
        })?;
    driven_refusal(node, &row, notation)
}

/// **A drag over `row`, where an expression drives
/// it**, refused with the affordance: the driven-slot rule, for a slot
/// the document holds ([`guard_driven`]), for an argument a profile
/// editor's draft holds as a formula (its held field's drag), and for
/// the control that asks it ahead of the click.
pub(crate) fn driven_refusal(
    node: RecipeNodeId,
    row: &SlotRow,
    notation: Notation,
) -> Result<(), Refusal> {
    match &row.driver {
        SlotDriver::Literal => Ok(()),
        SlotDriver::Expression { variables } => Err(Refusal::DrivenByExpression {
            node,
            slot: row.slot,
            variables: variables.clone(),
            dimension: row.dimension,
            current: row.value.as_ref().ok().and_then(props::Reading::one),
            notation,
        }),
    }
}

/// **Typed text as an expression over `doc`'s variables** — the one
/// parse every text door runs: a slot's, a variable's, and a profile
/// editor's held argument. Its refusal is said in the slot door's
/// words ([`Refusal::Parse`]).
///
/// # Errors
///
/// [`ParseRefusal`], carrying `parse_formula`'s own refusal.
pub(crate) fn parse_text(doc: &Doc<ProfileProgram>, text: &str) -> Result<Formula, ParseRefusal> {
    doc.parse_formula(text)
        .map_err(|error| ParseRefusal(Box::new(error)))
}

/// [`parse_text`] over the names `scope` holds.
pub(crate) fn parse_in(
    scope: &std::collections::BTreeMap<VarName, Dimension>,
    text: &str,
) -> Result<Formula, ParseRefusal> {
    parse_formula(text, scope).map_err(|error| ParseRefusal(Box::new(error)))
}

/// [`parse_text`], as it reads once a variable `name` of `dimension` is
/// declared: `None` where the text is still refused.
pub(crate) fn parse_text_naming(
    doc: &Doc<ProfileProgram>,
    text: &str,
    (name, dimension): (&VarName, Dimension),
) -> Option<Formula> {
    let mut scope = doc.var_scope();
    scope.insert(name.clone(), dimension);
    parse_formula(text, &scope).ok()
}

/// Whether `text` is the name alone, however it is bracketed, read once a
/// variable `name` of `dimension` is declared.
fn is_the_name(
    doc: &Doc<ProfileProgram>,
    text: &str,
    (name, dimension): (&VarName, Dimension),
) -> bool {
    let read = |text| parse_text_naming(doc, text, (name, dimension));
    read(text).is_some_and(|formula| read(name.as_str()) == Some(formula))
}

/// **A variable's definition by a text that is no constant**: an index's
/// count, or a formula reading a variable. `None` for a constant, which
/// is a value to write.
fn variable_definition(
    doc: &Doc<ProfileProgram>,
    var: VarId,
    expr: &Formula,
) -> Option<DocEdit<ProfileProgram>> {
    props::index_count_edit(doc, var, expr.clone()).or_else(|| {
        reads_a_variable(expr).then(|| DocEdit::DefineVar {
            var: var.into(),
            def: pncad::document::VarDecl::defined(expr.clone()),
            fresh: Vec::new(),
        })
    })
}

/// **A profile editor's program with every unmoved argument of every
/// kept step carried from the committed program** — the variable the
/// document holds, so its identity and its distribution survive the
/// reshaping; what moved is written as the program holds it, over an
/// expression as over a literal ([`SessionOp::SetSlot`]'s rule).
///
/// A step is the committed one when `ids` keeps its id; the argument
/// is the same one when it has the same
/// [`pncad::document::StepArg`] on that step, and unmoved when it reads
/// the committed variable or is written as the committed argument is
/// written ([`sketch::written_as`]: the bits and the unit).
///
/// An id that is not the committed program's, or `ids` of the wrong
/// shape, carries nothing here: the edit door refuses those typed
/// ([`pncad::document::EditError::StepIdsRefused`]).
fn carry_unmoved(
    doc: &Doc<ProfileProgram>,
    current: &ProfileProgram,
    loops: Vec<LoopEntry<Formula>>,
    ids: &[Vec<Option<StepId>>],
) -> Vec<LoopEntry<Formula>> {
    let was: std::collections::HashMap<StepId, (u32, u32)> = current
        .ids
        .iter()
        .enumerate()
        .flat_map(|(loop_, steps)| {
            steps
                .iter()
                .enumerate()
                .map(move |(step, id)| (*id, (program_index(loop_), program_index(step))))
        })
        .collect();
    let was = &was;
    let now: std::collections::HashMap<(u32, u32), (u32, u32)> = ids
        .iter()
        .enumerate()
        .flat_map(|(loop_, steps)| {
            steps.iter().enumerate().filter_map(move |(step, kept)| {
                let at = (program_index(loop_), program_index(step));
                was.get(&(*kept)?).map(|&was| (was, at))
            })
        })
        .collect();
    let old = Node::Profile(current.clone());
    let mut new = Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    });
    for slot in old.own_slots() {
        let SlotId::Profile { loop_, step, arg } = slot else {
            unreachable!(
                "a profile node lists only profile slots, and {} is not one",
                slot.label(sketch::ReadAs::Loops)
            )
        };
        // A step the program drops: nothing of it is written.
        let Some(&(new_loop, new_step)) = now.get(&(loop_, step)) else {
            continue;
        };
        let Some(&committed) = old.expr(slot) else {
            unreachable!(
                "`Node::own_slots` is the domain of `Node::expr`, and {} was listed by it",
                slot.label(sketch::ReadAs::Loops)
            )
        };
        let moved = SlotId::Profile {
            loop_: new_loop,
            step: new_step,
            arg,
        };
        // An argument written as it was keeps the variable it read, so
        // its identity and its distribution survive the reshaping
        // (`Node::authored`'s rule).
        let reader = Formula::var(committed, arg.dimension());
        let written =
            Formula::from(doc.written(&pncad::document::Expr::var(committed, arg.dimension())));
        if let Some(held) = new.expr_mut(moved)
            && (held.bit_eq(&reader) || sketch::written_as(held, &written))
        {
            *held = reader;
        }
    }
    let Node::Profile(program) = new else {
        unreachable!("the carried program was built as a profile node")
    };
    program.loops
}

/// The sources a save copies pinned versions from: the session's own
/// store, where it has one and it scans, then the parts its evaluation
/// holds.
fn sources<'a, E>(
    source: &'a Result<Option<pncad::workspace::Workspace>, E>,
    held: &'a HeldParts,
) -> Vec<&'a dyn pncad::workspace::VersionSource> {
    source
        .iter()
        .flatten()
        .map(|s| s as &dyn pncad::workspace::VersionSource)
        .chain([held as &dyn pncad::workspace::VersionSource])
        .collect()
}

/// **The parts the landed evaluation holds, as a source a save copies a
/// pinned version from** ([`Evaluation::held_version`]): a part held off
/// its pin is no source.
pub(crate) struct HeldParts(Option<Arc<Evaluation<f64>>>);

impl HeldParts {
    /// The parts `evaluation` holds.
    pub(crate) fn of(evaluation: Option<Arc<Evaluation<f64>>>) -> Self {
        Self(evaluation)
    }

    /// What the evaluation holds for `doc_ref`, `None` where it holds no
    /// document for it.
    pub(crate) fn held(&self, doc_ref: &DocRef, tol: Tol) -> Option<HeldVersion> {
        self.0.as_ref()?.held_version(doc_ref, tol)
    }
}

impl pncad::workspace::VersionSource for HeldParts {
    fn version(
        &self,
        doc_ref: &DocRef,
        tol: Tol,
    ) -> Result<Option<pncad::workspace::Version>, pncad::workspace::WorkspaceError> {
        Ok(match self.held(doc_ref, tol) {
            Some(HeldVersion::Version(version)) => Some(version),
            Some(HeldVersion::OffPin) | None => None,
        })
    }
}

/// A save's refusal, said as the reason where it is: a version the
/// target store does not hold, when the session's own folder, the
/// source it would have been copied from, did not scan, refuses with
/// that scan's refusal, since a folder that does not scan is never
/// read as a folder that holds nothing; otherwise a version not held
/// refuses with the offer to save anyway by the same door `act`, saying
/// so where the evaluation held a document for it that is not that
/// version.
fn save_refusal(
    error: pncad::workspace::WorkspaceError,
    source: Result<Option<pncad::workspace::Workspace>, pncad::workspace::WorkspaceError>,
    held: &HeldParts,
    act: SaveAct,
    path: &Path,
    tol: Tol,
) -> Refusal {
    match (&error, source) {
        (pncad::workspace::WorkspaceError::NotHeld { .. }, Err(scan)) => scan.into(),
        (pncad::workspace::WorkspaceError::NotHeld { id, wanted, .. }, Ok(_)) => {
            let off_pin = held.held(
                &DocRef {
                    id: *id,
                    pin: *wanted,
                },
                tol,
            ) == Some(HeldVersion::OffPin);
            Refusal::SaveNotHeld {
                error: Arc::new(error),
                off_pin,
                act,
                path: path.to_path_buf(),
            }
        }
        _ => error.into(),
    }
}

/// A position in a profile program as the slot vocabulary spells it.
fn program_index(i: usize) -> u32 {
    let Ok(narrowed) = u32::try_from(i) else {
        unreachable!("a collection of {i} elements does not fit in memory")
    };
    narrowed
}

/// The lines of one profile, each with the kernel's verdict on it
/// ([`DocSession::axis_lines`]).
pub type AxisLines = Arc<Vec<crate::axispick::Candidate>>;

/// **Why a profile has no lines on offer now.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoLines {
    /// Its last change is still to be evaluated.
    Waits(Waits),
    /// Its outline is only unfinished: what it still needs, in the words
    /// that its row in the graph has.
    Unfinished(String),
    /// It has no value.
    NoValue,
}

impl NoLines {
    /// The words a control that needs the profile's extent is greyed with.
    pub(crate) fn said(self, doc: &Doc<ProfileProgram>) -> String {
        match self {
            Self::Waits(waits) => waits.said(doc),
            Self::Unfinished(needs) => needs,
            Self::NoValue => "the profile does not evaluate, so it has no size to go by".to_owned(),
        }
    }
}

/// `profile`'s value in `run`, a run of `doc`; or, of one with no value, why.
fn valued<'r>(
    doc: &Doc<ProfileProgram>,
    run: &'r Evaluation<f64>,
    profile: RecipeNodeId,
) -> Result<&'r pncad::document::NodeValue<f64>, NoLines> {
    run.value(profile).ok_or_else(|| {
        // Not `Evaluation::unfinished`, which is false once a revolve
        // reads the outline.
        // failure-read: admitted — only whether the profile's outline is unfinished, and
        // its words for that; any other failure is left to its row
        let error = run.node_error(profile);
        match error.filter(|error| error.kind.is_unfinished()) {
            Some(error) => NoLines::Unfinished(
                error
                    .failure(doc, pncad::document::Speaker::of(doc))
                    .headline
                    .to_string(),
            ),
            None => NoLines::NoValue,
        }
    })
}

/// The whole of what the document panels operate on.
pub struct DocSession {
    history: History,
    tol: Tol,
    gesture: g1::Slot<Gesture, SlotValue>,
    eval: Box<dyn EvalService>,
    /// Where the runs that were replaced go.
    retired: crate::evalseam::Retired,
    /// **The check seam**: each landing's product is gathered and checked
    /// here, and the next landing stops it ([`DocSession::land`]).
    checker: Box<dyn CheckService>,
    /// **The coincidence door's seam**: the landed report's door runs
    /// here, at rest, and the next request cancels it
    /// ([`DocSession::request_eval`]).
    door: Box<dyn DoorService>,
    /// **The door's answers, kept from landing to landing**, with all each
    /// was read off ([`pncad::document::coincide::KeptProofs`]): handed to
    /// the check seam and to the door's, which share the one store.
    kept_proofs: KeptProofs,
    /// **The certify seam**: a landing that holds a clearance
    /// requirement has it answered here, at rest, at the certifying
    /// scalar, and the next request cancels it
    /// ([`DocSession::request_eval`]).
    certifier: Box<dyn CertifyService>,
    /// **The range seam**: a `range?` run steps here, at rest, beside
    /// every other seam, and an edit stops it
    /// ([`DocSession::request_eval`]).
    ranger: Box<dyn RangeService>,
    /// The last [`RangeRun`] minted: each `range?` takes the next, so a
    /// report of a run since replaced is told from the current one.
    range_runs: u64,
    generation: Generation,
    /// Where the current request's run ran out of its member budget,
    /// once it has landed so; cleared by the next request.
    exhausted: Option<OutOfBudget>,
    /// Whether the run asked for last was told to stop
    /// ([`Outstanding::Canceling`]).
    told_to_stop: bool,
    /// The resolver the current request resolves through, which its landing's
    /// certify run resolves through too.
    requested_resolver: Option<Arc<dyn PartResolver>>,
    /// Everything this session knows *because of* the document under
    /// it — one value, so that replacing that document is one
    /// assignment ([`DocSession::clear_for_new_document`]).
    derived: Derived,
    /// **The results of the document's runs, kept for its next**
    /// ([`EvalRequest::kept`]): the seam's, a takeover's, and those of an act
    /// tried before it is pressed.
    kept: KeptResults<f64>,
    /// The same, holding on to what the acts tried on the landed state used
    /// ([`KeptResults::trying`]), so that each is pressed for nothing: until
    /// another state lands ([`Self::let_go_of_trials`]). A draft that the
    /// window judges has a hold of its own, beside the judgement ([`Stood`],
    /// [`Self::relating`]).
    trying: KeptResults<f64>,
    /// The document they are of.
    kept_of: DocumentId,
    /// What the document is called and where it lives.
    backing: Backing,
    /// Layer-3 display state — hide and free-move — with its one home
    /// here (the seam-friction inventory rule). Never persisted; reset
    /// by `Open`; pruned against every new document value.
    display: DisplayState,
    /// What the prunes on landed evaluations withdrew and nobody has
    /// taken yet ([`DocSession::take_landed_withdrawals`]). A landing is
    /// not an operation, so its withdrawals ride no [`OpOutcome`].
    landed_withdrawals: Vec<crate::display::PruneReport>,
    /// **The frames an opened document's saved layout holds**, kept
    /// until the first landing that answers that document: a frame
    /// belongs to its space while the space is shown, which is the
    /// landed run's to say ([`DocSession::run_standing`]), so they are
    /// judged under that run's standing and not before it lands.
    held_layout: Option<Vec<crate::layout::SavedFrame>>,
    /// What restoring [`DocSession::held_layout`] at a landing dropped
    /// and nobody has taken yet ([`DocSession::take_landed_layout`]).
    landed_layout: Vec<LayoutReport>,
    /// The space of each part just added whose picture has landed, until
    /// it is taken ([`DocSession::take_landed_inserts`]).
    landed_inserts: Vec<VarId>,
    /// **The frames "Add part…" gestures write**, by the history state
    /// each gesture's action made: measured once the evaluation answering
    /// the insert lands, taken back by that state's undo and written
    /// again by its redo. Keyed by the state, never by the space, so an
    /// action that mints the same space id elsewhere inherits nothing.
    inserts: std::collections::BTreeMap<HistoryId, Insert>,
    /// **The selection each step taken this session replaced**
    /// ([`Pressed`]), by the history state it made, as
    /// [`Self::inserts`] is keyed. In memory only: a step read from the
    /// folder has none, and its undo moves no selection.
    presses: std::collections::BTreeMap<HistoryId, Pressed>,
    /// What stayed selected after the last undo or redo, its own
    /// selection performed or withheld: a selection still equal to it is
    /// no choice the person has made since.
    stepped: Option<Selection>,
    /// The document seam: the opened file's own directory, consulted
    /// lazily (the directory rule and the scan-at-resolution posture
    /// are [`DirResolver`]'s docs). A session over an in-memory
    /// document carries none, and its instantiate nodes refuse through
    /// [`NoFile`]. Replaced — never inherited — on every `Open`, so a
    /// document can never silently resolve against the previous
    /// document's directory.
    resolver: Option<Arc<DirResolver>>,
    /// **The session's one read of its folder** ([`parts::StoreRead`];
    /// that module's docs say when it is taken): what the Add part
    /// listing, every reference's standing, a new instance's pin and an
    /// accept's are read off.
    store: Arc<parts::StoreRead>,
    /// **Whether this session's document can have a folder**
    /// ([`crate::platform::folders`]; [`DocSession::set_folders`]): what
    /// a part that cannot be found is refused in the words of.
    folders: Folders,
    /// **The head the session last read at its file**: the version of
    /// the document opened there, or of the session's own last save,
    /// by pin, or of the last file handed over by a browser build
    /// ([`Self::handed_over`]). A save at the session's file names it as the head it
    /// replaces ([`SessionOp::Save`]); `None` for a document no file
    /// has held, whose first save replaces whatever is there. Taken by
    /// the doors that read or write the file, never by a re-read of
    /// the folder ([`Self::store`]), which leaves the session's
    /// document as it was.
    read_head: Option<ContentPin>,
    /// **The version the file holds**, as it was last looked at
    /// ([`Self::look_at_the_file`]), read or written: [`Self::read_head`]
    /// until another writer saves the document. `None` where no version
    /// of the document can be read there.
    file_head: Option<ContentPin>,
    /// **The version last handed to the browser as a download**
    /// ([`DocSession::handed_over`]).
    handed: Option<ContentPin>,
    /// The working notation ([`props::Notation`]): what a value nobody
    /// wrote reads in, here because the refusals this session answers
    /// read such values. Per person and never in
    /// the document, so no `Open` or new document resets it.
    notation: Notation,
    /// **The placement offers last read**
    /// ([`DocSession::placement_offers`]), per moment and node: the
    /// properties pane asks every frame, and the offer's rows each ask
    /// the re-point's own checks (a definition door run with the load's
    /// whole check behind it).
    offers: crate::generation::RunMemo<RecipeNodeId, PlacementOffers>,
    /// **What moves with the profile last asked of, with the generation
    /// and profile it was read for** ([`DocSession::moved_with`]): the
    /// Draw on panel asks every frame and the Draw free hover on every
    /// hovered frame, and the readers are a walk of the whole recipe, so
    /// it is read once per document change and profile.
    moved: crate::generation::GenerationMemo<RecipeNodeId, Vec<RecipeNodeId>>,
    /// **The delete last rehearsed, with the history state and node it
    /// was rehearsed for** ([`DocSession::priced_delete`]): the delete
    /// button asks its wording and its refusal every frame, and one
    /// rehearsal of the whole delete answers both.
    ///
    /// Keyed by the history state because the committed document is all
    /// a rehearsal reads, and a gesture's previews move the generation
    /// without moving it. A state's document changes under its id only
    /// where the history is replaced or re-identified, and both drop
    /// this ([`DocSession::clear_for_new_document`],
    /// [`DocSession::save_as_new_document`]). Behind a mutex because
    /// the panes ask through a shared borrow.
    priced: std::sync::Mutex<Option<(HistoryId, RecipeNodeId, PricedDelete)>>,
    /// **The re-point buttons read this generation**
    /// ([`DocSession::repoint_button`]), each source row and "copy of" row
    /// asking under its own source and selected body: each asks the same
    /// check as an offer's row, so once per document change.
    repoints: crate::generation::RunMemo<
        (VarId, Option<RecipeNodeId>),
        Option<crate::frame::RepointButton>,
    >,
    /// **What the assertion tool's two faces read** ([`DocSession::pair_reads`]),
    /// kept per moment and pair: the panel asks every frame.
    pairs: crate::generation::RunMemo<combine::FacePair, Option<combine::PairRead>>,
    /// **The door's judgement of the placement editor's last bundle**
    /// ([`DocSession::bundle_judgement`]), kept per generation and op, and
    /// by the copies that the landed run has, which it stands
    /// ([`DocSession::copies_settled`]): the panel, the picture and the
    /// op's own landing ask it of one change, and a scratch solve is a whole
    /// evaluation.
    bundles: crate::generation::GenerationMemo<SessionOp, BundleJudgement, JudgedAt>,
    /// **The generation the committed document was last submitted at**:
    /// what an answer read off that document is kept by. A gesture's
    /// previews mint generations and leave it.
    standing: Generation,
    /// **The combine last offered** ([`DocSession::combine_offer`]), kept
    /// per committed document, spec and which operands are drawn apart:
    /// the panel asks every frame, and the answer is the op's whole run.
    combines: crate::generation::GenerationMemo<(BooleanSpec, Vec<usize>), CombineOffer>,
    /// **What the open tool's creation was last refused with**
    /// ([`DocSession::creation_refusal`]), kept per committed document, op
    /// and, where the op's door reads it, landed run.
    rehearsals:
        crate::generation::GenerationMemo<(SessionOp, Option<Landed>), Option<Arc<Refusal>>>,
    /// **The steps measured** ([`DocSession::step_clear_of`]), kept per
    /// moment and body read: the pattern tool asks every frame, and each
    /// is two meshes of the body.
    steps: crate::generation::RunMemo<Operand, Result<f64, Arc<Refusal>>>,
    /// **What the placement editor's draft last read**
    /// ([`DocSession::draft_reads`]), kept per document and draft: to ask is
    /// to stage the draft's bundle, an edit of the whole document, and the
    /// panel asks every frame.
    draft_reads:
        crate::generation::GenerationMemo<crate::placement::ProposalInputs, Arc<Vec<RecipeNodeId>>>,
    /// **The placement editor's bundle last derived**
    /// ([`DocSession::placement_proposal`]), kept per landing and
    /// the draft it reads: the panel draws its value rows every frame.
    proposals: crate::generation::GenerationMemo<
        crate::placement::ProposalInputs,
        crate::placement::Proposed,
        Landed,
    >,
    /// **The act trial's seam**: what a press would do is found here,
    /// beside the landing it is asked of, and the next request cancels it
    /// ([`DocSession::request_eval`]).
    trials: Box<dyn TrialService>,
    /// What the panes have asked and no trial has answered
    /// ([`DocSession::trying`]). Behind a mutex because the panes ask
    /// through a shared borrow.
    unanswered: std::sync::Mutex<product::Unanswered>,
    /// What this moment's acts are tried on.
    trial_bench: Option<(Moment, Arc<dyn crate::evalseam::Trial>)>,
    /// **What the product door on each body asked of says**
    /// ([`DocSession::product_act`]), per moment.
    product_acts: RunMemo<crate::recourse::BodyAsked, Option<crate::recourse::ProductAct>>,
    /// **Why each copy asked of has no space of its own to go to**
    /// ([`DocSession::own_space_held`]), per moment.
    own_spaces: RunMemo<RecipeNodeId, Option<std::borrow::Cow<'static, str>>>,
    /// What a press bends at each corner asked of ([`Current::bend`]), per
    /// moment.
    bends: RunMemo<crate::recourse::BendAsked, Option<crate::recourse::Bend>>,
    /// What the act that brings the product into the world is called, or
    /// its steps, per moment.
    into_world: RunMemo<(), Result<String, String>>,
    /// **What the picture shows and hides** ([`DocSession::display_view`]),
    /// per document shown, what the landed run lacks, and display state: a
    /// landing that lacks what the one before did asks nothing again.
    display_view: KeyedMemo<DisplayedAt, DisplayView>,
    /// **The recipe graph before its rows are dressed**
    /// ([`DocSession::recipe_graph_sharing`]), per landing, or, with none, per
    /// document shown, and per part files. What settles into a landing later
    /// is dressed onto the rows.
    graph: KeyedMemo<(RowsOf, PartFiles), RecipeGraph>,
    /// **The show and hide toggles** ([`DocSession::toggles`]), as
    /// `display_view`, per submission of the committed document.
    toggles: KeyedMemo<DisplayedAt, crate::display::Toggles>,
    /// **Whether the run landed draws the profile last asked of as the
    /// committed document does** ([`DocSession::landed_as_drawn`]), per
    /// submission of that document, run landed and profile.
    drawn_alike: KeyedMemo<(Generation, Option<Generation>, RecipeNodeId), bool>,
    /// **The lines a profile can turn about** ([`DocSession::axis_lines`]),
    /// per value of the profile and turn.
    axis_lines: KeyedMemo<
        (
            RecipeNodeId,
            editor_core::eval::ContentKey,
            crate::axispick::Turn,
        ),
        Option<AxisLines>,
    >,
    /// **What each offered act was found to do** ([`DocSession::lands`],
    /// [`DocSession::clears`]), per moment.
    asked: RunMemo<crate::recourse::ActAsked, bool>,
    /// **What trying each loft the loft tool drafts said**
    /// ([`DocSession::loft_tried`]), per moment. A draft changes by a
    /// click, and two are asked each frame (the match in order, and the one
    /// shown), which one slot would answer in turn for ever.
    lofts: RunMemo<Box<SessionOp>, crate::loftmatch::Tried>,
    /// **The way out of the editor's refused pair**
    /// ([`DocSession::way_out`]), kept as [`Self::proposals`] is, with
    /// whether the draft is held over a refusal: finding it solves the
    /// offer.
    ways_out: crate::generation::GenerationMemo<
        (crate::placement::ProposalInputs, bool),
        crate::one_mate::WayOut,
        Landed,
    >,
    /// **What would relate the bodies of a draft held between two spaces**
    /// ([`DocSession::relating`]), kept per landed generation and draft:
    /// the panel draws it every frame, and each act is a scratch solve. What
    /// they used is held beside it, for the press.
    relating: crate::generation::GenerationMemo<
        crate::placement::ProposalInputs,
        Option<Related>,
        Landed,
    >,
    /// **The last `SetBundle` committed**, with where the door's scratch
    /// solve of it stands each copy ([`DocSession::bundle_landing`]).
    landing: Option<BundleLanding>,
    /// The first run asked for since the document last went back to one
    /// there was ([`DocSession::forward_from`]).
    forward_from: Generation,
    /// The run whose door was asked and not stopped since
    /// ([`DocSession::ask_the_door`]).
    door_asked: Option<Generation>,
    /// **The newest state of the shown document's run**, or the last word
    /// of one that it replaced, while it is not whole and not shown yet ([`DocSession::show_part_way`]).
    on_its_way: Option<OnItsWay>,
    /// Whether a run is shown as it goes ([`DocSession::show_part_way`]).
    shows_part_way: Option<crate::pickindex::LastDrawn>,
    /// The nodes said to be worked out again
    /// ([`DocSession::mark_awaited`]).
    awaited: std::collections::BTreeSet<RecipeNodeId>,
}

/// A run to be shown as far as it has got.
#[derive(Debug)]
struct OnItsWay {
    generation: Generation,
    doc: Arc<Doc<ProfileProgram>>,
    run: crate::evalseam::Ran,
}

/// **A committed `SetBundle` whose run may not have landed**: the
/// generation it made, the placement and the bundle it wrote, and where
/// its scratch solve stands each copy.
#[derive(Debug, Clone)]
struct BundleLanding {
    made: Generation,
    placement: RecipeNodeId,
    holds: Option<PlacementBase>,
    stood: Arc<Stood>,
}

/// **What the rows and the graph are read of** ([`DocSession::rows_pair`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowsOf {
    /// The landed run, as far as it had got.
    Run(Landed),
    /// The document shown, while nothing has landed.
    Shown(Generation),
}

/// **The door's judgement of a `SetBundle`**: where its scratch solve
/// stands each copy, `None` for an op that writes what the placement
/// holds, or the refusal it would land with.
pub type BundleJudgement = Result<Option<Arc<Stood>>, BundleRefusal>;

/// What the picture's display state is read of: the submission of the
/// document, what the landed run lacks, and the state's revision
/// ([`DisplayState::revision`]).
type DisplayedAt = (Generation, crate::world::RunStanding, u64);

/// When a bundle was judged: the generation, and the landed run with how
/// many of its copies had settled ([`DocSession::copies_settled`]).
type JudgedAt = (Generation, Option<(Generation, usize)>);

/// **Where a scratch solve stands each copy**: each placement that
/// evaluated, the space it stands in and its pose there, beside the
/// evaluation the solve read them off, which the picture composes each
/// copy's frame from (`crate::pickindex::preview_copies`).
#[derive(Debug, Clone)]
pub struct Stood {
    /// Placement → its space and its pose in it.
    pub copies:
        std::collections::BTreeMap<RecipeNodeId, (VarId, pncad::geom_core::RigidMotion<f64>)>,
    /// The scratch evaluation the poses were read off.
    pub evaluation: Arc<Evaluation<f64>>,
    /// Holds on to what that used, for the press.
    _tried: KeptResults<f64>,
}

impl PartialEq for Stood {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            copies,
            evaluation,
            _tried: _,
        } = self;
        copies.len() == other.copies.len()
            && (copies.iter().zip(&other.copies))
                .all(|((a, p), (b, q))| a == b && p.0 == q.0 && p.1.bit_eq(&q.1))
            && Arc::ptr_eq(evaluation, &other.evaluation)
    }
}

/// A draft's [`Relating`], and a hold on what trying its acts used, for the
/// press.
#[derive(Clone)]
struct Related {
    acts: Arc<Relating>,
    _tried: KeptResults<f64>,
}

/// **The acts that would relate the two spaces a draft is held between**
/// ([`DocSession::relating`]), each tried whole on a scratch document.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Relating {
    /// The spaces the placement itself can be moved into in one press, the
    /// rest of the draft written with it, each with what that leaves
    /// behind, if anything.
    pub into: std::collections::BTreeMap<VarId, Option<String>>,
    /// The body picked, placed where the draft is.
    pub here: Option<PlaceHere>,
    /// The acts tried that are no press, by the space they would have
    /// related, each with what stopped it.
    pub stopped: Vec<(VarId, Stopped)>,
}

/// **The body picked in another space, placed where the draft is and
/// mated there in one press** ([`SessionOp::PlaceAndSetBundle`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceHere {
    /// The body, and the space it stands in.
    pub body: crate::placement::OffTargetBody,
    /// The one act.
    pub op: SessionOp,
    /// The rows each of its mates says
    /// ([`crate::placement::PlacementProposal::wrote`]).
    pub wrote: Vec<Vec<usize>>,
    /// What it leaves behind, if anything.
    pub leaves: Option<String>,
}

/// **Why an act that would relate two spaces is no press**, as its try
/// found it.
#[derive(Debug, Clone, PartialEq)]
pub enum Stopped {
    /// Moving the placement into the space lands, and costs this: what it
    /// breaks, in words ([`crate::placement::said_broken`]).
    IntoBreaks(String),
    /// Moving the placement into the space is refused.
    Into(crate::placement::Held),
    /// Placing the body picked here is refused.
    Here(crate::placement::OffTargetBody, crate::placement::Held),
}

/// **What a draft written on a scratch document did**
/// ([`DocSession::tried`]).
enum Tried {
    /// It lands, the draft holds nothing after it, and nothing lost its
    /// value: a press. With what it leaves behind.
    Lands(Option<String>),
    /// It lands and breaks this.
    Breaks(String),
    /// It lands, and the draft would write something more: no one press.
    StillHeld,
}

/// **What [`crate::frame::placement_offers`] answers**: each row's
/// sentence, button label and op.
pub type PlacementOffers = Vec<crate::frame::PlacementOffer>;

/// What the session knows because of the document under it: what is
/// picked out of it, what a drag is previewing over it, what the last
/// run said about it, and what a `range?` run proved in it.
///
/// **One value, because replacing the document invalidates all of it
/// at once.** `Open` and `NewDocument` install a different document
/// under a live session, and every field here is a statement about
/// the document that was there before — left in place they answer
/// about the previous model until the first run lands, which is the
/// stale badge these two doors exist to prevent. Held together,
/// [`Derived::none`] is the ONE spelling of "nothing is known yet":
/// the constructor's value, both doors' value, and what
/// [`DocSession::land`] overwrites a part of. A field added here is
/// therefore reset by being declared, not by being remembered at
/// three call sites.
///
/// **Three neighbours are outside it, each for a reason absorbing
/// them would destroy.**
///
/// - [`DocSession::display`] is reset by [`DisplayState::clear`], not
///   by reconstruction: its revision counter is the chrome's "does
///   the drawn scene need rebuilding" key and is monotonic across the
///   reset, so a fresh value would send it backwards and a scene
///   built under the old count would read as current. Its own
///   `clear` closes the same hazard inside it.
/// - [`DocSession::gesture`] is cleared by nothing, and must not be.
///   The refusal runs the other way round: while a value drag is in
///   flight the DOOR is refused — `Open` and `NewDocument` are two of
///   the rows [`SessionOp::permitted_during_value_gesture`] says no
///   to, checked once in [`DocSession::perform`] — and the drag is
///   left untouched, because a gesture silently dissolved under the
///   pointer is the half-acted state that refusal exists to prevent.
///   A walk that cleared it would encode the opposite policy. The
///   precondition is therefore ESTABLISHED at `perform`, before a
///   door writes anything, which is also why neither door restates it
///   and why nothing here re-checks it: a check inside this function
///   could only fire with the session already half-replaced.
///
///   **That table governs VALUE gestures only, and there is a
///   second.** The free-move drag [`DisplayState`] owns is a
///   different value with a different owner, so it gets its own row
///   list ([`SessionOp::permitted_during_free_move`]) rather than a
///   widened one — the two drags refuse different sets, and a single
///   table could only serve both by refusing the union. What the two
///   agree on is exactly these two doors: a replacement drops the
///   display state whole, so both are refused while either drag is
///   open, and neither is ever dissolved under the pointer.
/// - `path` and `resolver` are facts about the backing FILE rather
///   than about the document, and are the part of the two doors that
///   genuinely differs: `Open` sets both, `NewDocument` clears both.
struct Derived {
    selection: Selection,
    /// The nodes [`Derived::selection`] names, as the last document that
    /// held them spoke them ([`DocSession::selection_said`]).
    said: HeldNodes,
    /// What the cursor is over: transient, never persisted, and its
    /// ONE home. A widget that kept its own copy would be the
    /// per-widget shadow the panels' inventory discipline forbids.
    hover: Option<Hovered>,
    /// The document the panels show in place of the history's current
    /// value while a gesture previews against it — `Some` only while
    /// [`DocSession::gesture`] is `Some`, which is what makes clearing
    /// it in `clear_for_new_document` a no-op rather than half a
    /// dissolved drag.
    scratch: Option<Arc<Doc<ProfileProgram>>>,
    /// The last completed run and everything taken from it; `None`
    /// before anything has landed.
    ///
    /// Shared with whoever draws it, so an answer settling into it leaves
    /// a reader's copy as it was.
    landed: Option<Arc<LandedRun>>,
    /// **The last whole run**, which is `landed`'s but while that goes on,
    /// with the document that it answers: what a run of some nodes alone
    /// starts from on the window's thread ([`DocSession::memo`]), and what a
    /// draft is derived against that the landed run cannot answer yet. An act
    /// tried whole goes over the store instead ([`DocSession::trying`]).
    whole: Option<DocAndRun>,
    /// **The `range?` run**, and the field it was taken for: layer-3
    /// state, never persisted, and its one home.
    ///
    /// A range is a statement about one document, so the reading is
    /// DROPPED, never repaired, the moment the shown document changes:
    /// at every submit ([`DocSession::request_eval`]), which also stops
    /// the run. Showing yesterday's range beside today's number is the
    /// class of stale-confident answer this crate's staleness rules
    /// exist to prevent.
    range: Option<RangeReading>,
    /// The slot whose typed value is offered the variables of equal
    /// value ([`DocSession::offered`]), and the variable that typing
    /// minted. It stands until it is accepted or declined, or until the
    /// slot no longer reads that variable at the value typed — a retype,
    /// a drag of that very variable, a move of it by its own door — or
    /// the history steps (an undo, a redo), so an offer is only ever
    /// made about a value as it was typed. An edit elsewhere leaves it.
    offer: Option<SlotOffer>,
    /// **The run a takeover's door made of the committed document**,
    /// with that document and the generation submitted for it
    /// ([`DocSession::create`]): an evaluation in hand of a document
    /// newer than the landed one, which answers a name that followed
    /// the takeover at its commit while the landing is owed
    /// ([`DocSession::name_run`]). Dropped with everything else here
    /// when the document is replaced.
    seeded: Option<SeededRun>,
    /// **Which run answers the shown document's names** while its own
    /// run is owed, decided at its request ([`DocSession::name_run`]).
    names: Names,
    /// **The selection's last verdict**, with the selection it is of:
    /// what its standing reads while no run answers the shown document
    /// ([`DocSession::name_run`]).
    /// The document it was asked over rides along, so its words are
    /// said against that document ([`DocSession::standing_doc`]).
    #[allow(clippy::type_complexity)]
    verdict: Option<(
        Selection,
        Option<Box<Resolution>>,
        Option<Arc<Doc<ProfileProgram>>>,
    )>,
}

/// **A delete rehearsed against the committed document**
/// ([`DocSession::priced_delete`]): what its button says, and the
/// refusal the click would get.
#[derive(Clone)]
struct PricedDelete {
    affordance: DeleteAffordance,
    refusal: Option<Arc<Refusal>>,
}

/// **Which run answers the shown document's names while its own run is
/// owed** ([`DocSession::name_run`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Names {
    /// The landed run: its document is the shown one.
    Landed,
    /// A takeover door's run of the shown document (`Derived::seeded`).
    Seeded,
    /// None in hand.
    Abstain,
}

/// A document, and a run of it.
type DocAndRun = (Arc<Doc<ProfileProgram>>, Arc<Evaluation<f64>>);

/// A door's evaluation of a committed document, kept for the name
/// questions asked before that document's run lands.
#[derive(Debug)]
struct SeededRun {
    generation: Generation,
    doc: Arc<Doc<ProfileProgram>>,
    evaluation: Arc<Evaluation<f64>>,
}

/// A typed value's offer: the slot it was typed at, the variable it
/// minted there, and the value typed.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SlotOffer {
    node: RecipeNodeId,
    slot: SlotId,
    var: VarId,
    typed: props::SlotValue,
}

impl SlotOffer {
    /// Whether the slot still reads the variable typing minted, at the
    /// bits typed.
    fn stands(&self, doc: &Doc<ProfileProgram>) -> bool {
        doc.slot(self.node, self.slot) == Some(self.var)
            && props::variable_value(doc, self.var)
                .is_some_and(|now| props::bit_equal(now, self.typed))
    }
}

impl Derived {
    /// Nothing known about the document underneath: nothing picked,
    /// nothing hovered, no preview, nothing landed, no range taken.
    fn none() -> Self {
        Self {
            selection: Selection::None,
            said: HeldNodes::default(),
            hover: None,
            scratch: None,
            landed: None,
            whole: None,
            range: None,
            offer: None,
            seeded: None,
            names: Names::Abstain,
            verdict: None,
        }
    }
}

/// Exhaustive by destructuring; every field is carried, so this walk
/// `finish`es. The rule the four walks share is one paragraph in
/// `crates/viewer/README.md` ("The dump is held to the same
/// declaration"), not restated here.
///
/// `scratch` is carried as its presence: it is a whole `Doc`, and that
/// one is in flight is the fact — it is `Some` exactly while
/// [`DocSession::gesture`] is. It renders as an ELISION —
/// `Some(<Doc>)`, never the `bool` the presence is — because `finish`
/// says only that every field is SHOWN, and whether the value shown is
/// the whole field is a question each summarised field answers for
/// itself.
impl core::fmt::Debug for Derived {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            selection,
            said,
            hover,
            scratch,
            landed,
            whole,
            range,
            offer,
            seeded,
            names,
            verdict,
        } = self;
        f.debug_struct("Derived")
            .field("selection", selection)
            .field("said", said)
            .field("hover", hover)
            .field("scratch", &scratch.as_ref().map(|_| format_args!("<Doc>")))
            .field("landed", landed)
            .field(
                "whole",
                &whole.as_ref().map(|_| format_args!("<Evaluation>")),
            )
            .field("range", range)
            .field("offer", offer)
            .field("seeded", &seeded.as_ref().map(|run| run.generation))
            .field("names", names)
            .field("verdict", verdict)
            .finish()
    }
}

/// **A landed run that is the committed document's run** — the one
/// value a document-editing offer is read off
/// ([`crate::recourse::Failure::Run`]). Only [`DocSession::run_so_far`]
/// and [`DocSession::whole_run`] make one, and only while the landed and
/// the committed generations match, so what the run reports describes the document the offer's op
/// acts on. It lives no longer than the borrow of the session.
#[derive(Clone, Copy)]
pub struct Current<'a> {
    run: &'a LandedRun,
    files: &'a PartFiles,
    session: &'a DocSession,
}

impl<'a> Current<'a> {
    /// The document the run answers: the committed one.
    pub fn doc(self) -> &'a Doc<ProfileProgram> {
        &self.run.doc
    }

    /// **Who says what this run reports**: each node as its document holds
    /// it, each name within the run's tables.
    pub fn speaker(self) -> pncad::document::Speaker<'a> {
        pncad::document::Speaker::of(self.doc()).within(&*self.run.evaluation)
    }

    /// The run's standing ([`DocSession::run_standing`]).
    pub fn run_standing(self) -> &'a crate::world::RunStanding {
        &self.run.standing
    }

    /// The run's advisory-check report ([`DocSession::checks`]).
    pub fn checks(self) -> Option<&'a ChecksReport> {
        self.run.checks.as_ref()
    }

    /// **`finding`, as a failure this run reports**
    /// ([`crate::recourse::Ran`]): `None` unless it is one of this run's
    /// own findings, the value itself and not an equal one from another
    /// run's report.
    pub fn finding(
        self,
        finding: &pncad::document::CheckFinding,
    ) -> Option<crate::recourse::Ran<'a>> {
        let own = self
            .checks()?
            .findings
            .iter()
            .find(|own| core::ptr::eq(*own, finding))?;
        Some(crate::recourse::Ran::finding(self, own))
    }

    /// Every finding of this run's report, as failures it reports.
    pub fn findings(self) -> impl Iterator<Item = crate::recourse::Ran<'a>> {
        self.checks()
            .into_iter()
            .flat_map(|report| report.findings.iter())
            .map(move |finding| crate::recourse::Ran::finding(self, finding))
    }

    /// **The run's gather refusal, as a failure it reports**: `None`
    /// where the product gathers.
    pub fn gather_refusal(self) -> Option<crate::recourse::Ran<'a>> {
        let fault = self.run.product_fault()?;
        Some(crate::recourse::Ran::gather_refusal(self, fault))
    }

    /// **The node `id`'s own failure, as a failure this run reports**:
    /// `None` where the node did not fail itself (`nodes::own_error`).
    pub fn node(self, id: RecipeNodeId) -> Option<crate::recourse::Ran<'a>> {
        // failure-read: admitted — `Current::node` and the rows' offers read the row's failure
        // value and the error's kind for its levers and recourse, which the status draws;
        // `contradicts_the_read` asks whether a part's refusal is the store's
        let error = nodes::own_error(id, &self.run.evaluation)?;
        Some(crate::recourse::Ran::node(self, error))
    }

    /// The part files the session's current read names
    /// ([`DocSession::part_files`]).
    pub fn files(self) -> &'a PartFiles {
        self.files
    }
}

/// One completed evaluation, landed: the pair it answers and every
/// verdict taken for that pair.
///
/// **These move together or not at all.** Each is a statement about
/// ONE (document, evaluation) pair, taken in [`DocSession::land`] or, for
/// an answer the landing owes (its product and checks first), settled
/// into it later under its generation ([`DocSession::settle`]);
/// one field of this value read beside
/// another run's would describe a run that never happened. As one
/// value, `land` writes exactly what [`Derived::none`] clears, and a
/// new thing taken at landing cannot be computed at one door and
/// forgotten at the other.
///
/// The gather's outcome is one `Result`: a refusal carries nothing
/// the gather would have produced, so no at-rest badge and no body can
/// sit beside a gather refusal. That is all the shape rules out.
#[derive(Clone)]
pub struct LandedRun {
    evaluation: Arc<Evaluation<f64>>,
    /// Which nodes [`LandedRun::evaluation`] leaves without a value,
    /// taken once at landing: what the picture reads
    /// ([`DocSession::run_standing`]).
    standing: crate::world::RunStanding,
    /// The document [`LandedRun::evaluation`] answers.
    ///
    /// **Resolution is a question about a PAIR.** `resolve` reads the
    /// recipe and the evaluation together, so asking it about the
    /// document as it stands now and the evaluation as it stood one
    /// edit ago is asking about a run that never happened — and the
    /// diagnosis it answers with would be about that non-run. The two
    /// move together here, one generation behind the shown document
    /// while a run is outstanding, which is exactly what the picture
    /// does.
    doc: Arc<Doc<ProfileProgram>>,
    /// The generation this run answered ([`DocSession::busy`] compares
    /// it against the one the session is waiting on).
    generation: Generation,
    /// What the gather left this pair ([`Gathered`]), or its refusal
    /// ([`DocSession::product_fault`]); `None` while the check seam is
    /// reading it ([`DocSession::checking`]), and in a landing that is not
    /// [`Reach::Whole`], whose product nothing gathers.
    gather: Option<Arc<Result<Gathered, ProductError>>>,
    /// The advisory-check report for this pair
    /// ([`DocSession::checks`]), every check pending in it until the check
    /// seam has run them ([`owed_report`]), which it does once a landing is
    /// whole; `None` when the registry itself refused, or did not run, as
    /// over a run that was stopped. It sits outside [`LandedRun::gather`]
    /// because one refusal still has a report: the one
    /// `ProductErrorKind::means_no_body` reads as an absence.
    checks: Option<ChecksReport>,
    /// **The registry's own refusal**, where it was run and refused
    /// ([`DocSession::checks_refusal`]): `None` beside a report, and
    /// where the registry did not run because the product has no
    /// subject to give it.
    checks_refused: Option<Arc<ChecksError>>,
    /// **The coincidence door's rows, from the checks until its findings
    /// are in**: what [`DocSession::ask_the_door`] asks, again after a
    /// request that stopped it and then landed nothing.
    door: Option<pncad::document::DoorJob>,
    /// How many answers have settled into this run: with its generation,
    /// which state of it a reader read.
    settled: u32,
    /// How far the run had got.
    reach: Reach,
    /// What the run before said of each node that this one has no result
    /// for yet; empty for a run that has stopped, which will have none.
    before: Arc<std::collections::BTreeMap<RecipeNodeId, NodeRow>>,
    /// For each node that this run has no result for, the last run landed
    /// that had one: what a pick of it was made in. A run is held while some
    /// node has no later result.
    had: Arc<std::collections::BTreeMap<RecipeNodeId, Arc<Evaluation<f64>>>>,
    /// What is drawn of a node this run has no result for yet: none, of a
    /// run that has stopped.
    last: crate::pickindex::LastDrawn,
    /// Which landing of its generation this is: a run that is shown as it
    /// goes lands once for each state shown.
    part: u32,
    /// **Whether this pair instantiates a part**, so names one: its
    /// instances and their carried lines are named from the session's
    /// current read ([`DocSession::part_files`]). A document that
    /// instantiates nothing never asks.
    names_parts: bool,
    /// **What the certifying scalar said of this pair's clearance
    /// requirements** ([`Clearances`]): owed by the landing, and settled
    /// into it when the certify seam answers ([`DocSession::settle`]).
    clearances: Clearances,
    /// **The answers the landing before had to the clearances this one
    /// asks the same** ([`LandedRun::certified`]): said while this
    /// landing's own are owed.
    kept: Vec<KeptAnswer>,
}

/// A clearance answer, and the content of the requirement it answers: its
/// bounds and everything it reads.
#[derive(Clone, Debug)]
struct KeptAnswer {
    of: editor_core::eval::ContentKey,
    answer: pncad::analysis::ClearanceAnswer,
}

/// **How far a landed run had got, and what becomes of the rest.** Where it
/// is not all of a run, [`LandedRun::evaluation`] holds the nodes that
/// settled, and the run held here says of each other why it has no result.
#[derive(Debug, Clone)]
pub enum Reach {
    /// Every node of the document that was shown has its result.
    Whole,
    /// It goes on, and lands again.
    OnItsWay(pncad::document::Underway<f64>),
    /// It was stopped: nothing works out the rest, nor checks what there is.
    Stopped(pncad::document::Underway<f64>),
    /// A later run replaced it, and works out the rest.
    Overtaken(pncad::document::Underway<f64>),
    /// A later run replaced it, though it had got to every node: a step on
    /// the way to the document shown, and nothing is checked of it.
    OvertakenWhole,
}

impl Reach {
    /// The run, where it is not all of one.
    fn run(&self) -> Option<&pncad::document::Underway<f64>> {
        match self {
            Self::OnItsWay(run) | Self::Stopped(run) | Self::Overtaken(run) => Some(run),
            Self::Whole | Self::OvertakenWhole => None,
        }
    }
}

impl LandedRun {
    /// The document this run answers, and the run.
    pub fn pair(&self) -> (&Doc<ProfileProgram>, &Evaluation<f64>) {
        (&self.doc, &self.evaluation)
    }

    /// The generation this run answered.
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// This run in the state it is in: which landing it is, and how many
    /// answers have settled into it.
    pub fn state(&self) -> (Landed, u32) {
        let landed = Landed {
            run: self.generation,
            part: self.part,
        };
        (landed, self.settled)
    }

    /// What is drawn of a node with no result here.
    #[cfg(test)]
    pub(crate) fn last_drawn(&self) -> &crate::pickindex::LastDrawn {
        &self.last
    }

    /// Which landing of its generation this is ([`DocSession::land`]).
    pub fn part(&self) -> u32 {
        self.part
    }

    /// How far it had got.
    pub fn reach(&self) -> &Reach {
        &self.reach
    }

    /// Whether it is all there is of the document that was asked for: every
    /// node has its result, and no later run replaced it.
    pub fn is_whole(&self) -> bool {
        matches!(self.reach, Reach::Whole)
    }

    /// Whether what it has no result for is still to come, from it or from
    /// the run that replaced it.
    pub fn goes_on(&self) -> bool {
        matches!(self.reach, Reach::OnItsWay(_) | Reach::Overtaken(_))
    }

    /// Whether a later run replaced it before it landed.
    pub fn overtaken(&self) -> bool {
        matches!(self.reach, Reach::Overtaken(_) | Reach::OvertakenWhole)
    }

    /// The nodes with no result here, in the document's order.
    pub fn owes(&self) -> impl Iterator<Item = RecipeNodeId> + '_ {
        (self.reach.run().into_iter())
            .flat_map(|run| run.order().iter().copied())
            .filter(|&node| crate::world::is_owed(&self.evaluation, node))
    }

    /// **Why `node` has no result here**; `None` where it has one, or
    /// where the document does not hold it.
    pub fn owed(&self, node: RecipeNodeId) -> Option<pncad::document::Owed> {
        use pncad::document::Owed;
        let run = (self.reach.run()).filter(|_| crate::world::is_owed(&self.evaluation, node))?;
        let owed = run.owed(node)?;
        // The run that replaced it has it still to do.
        let next = self.overtaken() && owed == Owed::Stopped;
        Some(if next { Owed::Queued } else { owed })
    }

    /// What a reader of `node`'s result waits for ([`Self::owed`]).
    fn waits_for(&self, node: RecipeNodeId) -> Option<Waits> {
        let owed = self.owed(node)?;
        Some(Waits::Node { node, owed })
    }

    /// Whether a body of the instance `id` is drawn: its result is one, or
    /// is awaited while the last body it had stands in its place. `None`
    /// where it is awaited and there is no such body.
    fn draws_instance(&self, id: RecipeNodeId) -> Option<bool> {
        if self.owed(id).is_some() {
            return self.last.pictures(id).then_some(true);
        }
        // failure-read: admitted — asks whether the instance failed, never what it says
        Some(nodes::own_error(id, &self.evaluation).is_none())
    }

    /// Whether there is nothing more to hear of its product and its checks:
    /// they are in, or nothing checks it.
    pub fn checked(&self) -> bool {
        match self.reach {
            Reach::Whole => self.gather.is_some(),
            Reach::Stopped(_) => true,
            Reach::OnItsWay(_) | Reach::Overtaken(_) | Reach::OvertakenWhole => false,
        }
    }

    /// Why nothing checks it, where nothing does.
    pub fn unchecked(&self) -> Option<&'static str> {
        let Reach::Stopped(run) = &self.reach else {
            return None;
        };
        Some(match run.halted() {
            Some(Halted::Exhausted { .. }) => {
                "nothing is checked: the evaluation ran out of its budget"
            }
            Some(Halted::Canceled) | None => "nothing is checked: the evaluation was canceled",
        })
    }

    /// [`DocSession::checks`], of this run.
    pub fn checks(&self) -> Option<&ChecksReport> {
        self.checks.as_ref()
    }

    /// [`DocSession::checks_refusal`], of this run.
    pub fn checks_refusal(&self) -> Option<&ChecksError> {
        self.checks_refused.as_deref()
    }

    /// [`DocSession::product_fault`], of this run.
    pub fn product_fault(&self) -> Option<&ProductError> {
        self.gather.as_deref()?.as_ref().err()
    }

    /// [`DocSession::at_rest`], of this run.
    pub fn at_rest(&self) -> Option<&AtRestBadge> {
        let gathered = self.gather.as_deref()?.as_ref().ok()?;
        gathered.at_rest.as_ref()
    }

    /// **What this landing says of the clearance requirement
    /// `assertion`**, which it has a result for: the certifying scalar's answer; while it is owed,
    /// or its job was stopped, the answer the landing before had to the
    /// same question; else that it is owed. `None` where the landing owes
    /// none, or its answers leave this one out.
    fn certified(&self, assertion: RecipeNodeId) -> Option<nodes::Certified> {
        let kept = || {
            let now = asked_of(&self.evaluation, assertion)?;
            let kept = (self.kept.iter())
                .find(|kept| kept.answer.assertion == assertion && kept.of == now)?;
            Some(nodes::Certified::Answered(kept.answer.answer.clone()))
        };
        match &self.clearances {
            Clearances::None => None,
            Clearances::Certifying => Some(kept().unwrap_or(nodes::Certified::Certifying)),
            Clearances::Stopped => Some(kept().unwrap_or(nodes::Certified::Stopped)),
            Clearances::NotRun => Some(kept().unwrap_or(nodes::Certified::NotRun)),
            Clearances::OutOfBudget(sentence) => Some(nodes::Certified::OutOfBudget {
                sentence: sentence.clone(),
            }),
            Clearances::Settled(answers) => answers
                .iter()
                .find(|a| a.assertion == assertion)
                .map(|a| nodes::Certified::Answered(a.answer.clone())),
        }
    }

    /// `row`, one of this run's, says what the certifying scalar said.
    fn answer(&self, row: &mut NodeRow) {
        if let Some(nodes::Readout::Clearance(cleared)) = &mut row.readout
            && let Some(answer) = self.certified(row.id)
        {
            cleared.answer = answer;
        }
    }

    /// **The answers of this landing that `next` may go on saying**: each
    /// to a clearance whose content key is the same in both runs, so its
    /// bounds and everything it reads are ([`ContentKey`]), or that `next`
    /// has not got to, for a later landing to say. A name is no
    /// part of that key, so a rename keeps them, and an answer kept says
    /// the old name until the new one is in.
    ///
    /// [`ContentKey`]: pncad::document::Evaluation
    fn answers_kept(&self, doc: &Doc<ProfileProgram>, next: &Evaluation<f64>) -> Vec<KeptAnswer> {
        if self.doc.id() != doc.id() {
            return Vec::new();
        }
        let answers = match &self.clearances {
            Clearances::Settled(answers) => (answers.iter())
                .filter_map(|answer| {
                    Some(KeptAnswer {
                        of: asked_of(&self.evaluation, answer.assertion)?,
                        answer: answer.clone(),
                    })
                })
                .collect(),
            Clearances::Certifying | Clearances::Stopped | Clearances::NotRun => self.kept.clone(),
            Clearances::None | Clearances::OutOfBudget(_) => return Vec::new(),
        };
        (answers.into_iter())
            .filter(|kept| {
                let assertion = kept.answer.assertion;
                crate::world::is_owed(next, assertion) || asked_of(next, assertion) == Some(kept.of)
            })
            .collect()
    }
}

/// What `run` asks by the requirement `assertion`: its content, `None` where
/// it has no value.
fn asked_of(
    run: &Evaluation<f64>,
    assertion: RecipeNodeId,
) -> Option<editor_core::eval::ContentKey> {
    run.stand(assertion).ok().map(|stand| stand.content_key())
}

/// **A landing's clearance answers**: none owed, owed, or in.
///
/// A landing whose `f64` run holds a clearance requirement owes an
/// answer only the certifying scalar can give, so it is taken at rest
/// beside the landing rather than in it, and lands into it later.
#[derive(Clone, Debug)]
enum Clearances {
    /// The document holds no clearance requirement.
    None,
    /// The certify seam is answering this landing, or will answer the whole
    /// one that it is on the way to.
    Certifying,
    /// The next request stopped the certify job before it answered: the
    /// landing stands, and nothing is certifying it.
    Stopped,
    /// The landing is of a run that was stopped, which nothing certifies.
    NotRun,
    /// The certify job ran out of its member budget before it answered:
    /// the row's sentence, with the recourse.
    OutOfBudget(pncad::document::Sentence),
    /// The certifying scalar's answer, one per clearance assertion, in
    /// document order.
    Settled(Vec<pncad::analysis::ClearanceAnswer>),
}

/// What a gather that succeeded left the landing ([`LandedRun::gather`]'s
/// `Ok`): the at-rest badge read off the checks report, and the
/// product's body.
struct Gathered {
    /// The at-rest badge for this pair ([`DocSession::at_rest`]);
    /// `None` where [`AtRestBadge`] says none is taken.
    at_rest: Option<AtRestBadge>,
    /// **The aggregate the check seam's gather produced**, in the
    /// world's coordinates ([`crate::scene::product_in_world`]), kept so
    /// that a consumer which needs the product does not gather it a
    /// second time ([`DocSession::landed_body`]).
    ///
    /// `viewer/tests/landing_gathers.rs` counts the gathers of every
    /// path that must not pay one, so a change that made
    /// [`DocSession::landed_body`] gather, or that stopped `settle`
    /// keeping the body, reds there.
    body: Arc<AtRestBody<f64>>,
}

/// Exhaustive by destructuring, through [`Gathered`] too; the shared
/// rule is `crates/viewer/README.md`'s.
///
/// The two `_` arms are the run's DATA — `evaluation` is the result
/// DAG and `doc` is the recipe DAG it answers — and everything else
/// here is a verdict ABOUT that pair. The gather renders as the arm it
/// took: its refusal as `fault`, or what it left as `at_rest` and
/// `body`. `checks` is a `Vec` per finding and is carried as its two
/// counts; `body` is a gathered aggregate and is carried as the elision
/// `<Body>`. Both render as SUMMARIES, so neither can be read as the
/// field's own value; `finish_non_exhaustive` here is about the `_`
/// arms and says nothing about them.
impl core::fmt::Debug for LandedRun {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            evaluation: _,
            standing: _,
            doc: _,
            generation,
            gather,
            checks,
            checks_refused,
            names_parts,
            clearances,
            kept,
            door,
            settled,
            reach,
            part,
            before: _,
            had: _,
            last: _,
        } = self;
        let mut out = f.debug_struct("LandedRun");
        out.field("generation", generation);
        out.field("part", part);
        out.field(
            "reach",
            &format_args!(
                "{}",
                match reach {
                    Reach::Whole => "whole",
                    Reach::OnItsWay(_) => "on its way",
                    Reach::Stopped(_) => "stopped",
                    Reach::Overtaken(_) => "overtaken",
                    Reach::OvertakenWhole => "overtaken whole",
                }
            ),
        );
        match gather.as_deref() {
            None => out.field("gather", &format_args!("<owed>")),
            Some(Ok(Gathered { at_rest, body: _ })) => out
                .field("at_rest", at_rest)
                .field("body", &format_args!("<Body>")),
            Some(Err(fault)) => out.field("fault", fault),
        };
        out.field("names_parts", names_parts);
        out.field("clearances", clearances);
        out.field("kept", kept);
        // The door's rows are carried as the fact that they are owed.
        out.field("door", &door.as_ref().map(|_| format_args!("<DoorJob>")));
        out.field("settled", settled);
        match checks {
            Some(report) => out.field(
                "checks",
                &format_args!(
                    "{} finding(s), {} skipped",
                    report.findings.len(),
                    report.skipped.len()
                ),
            ),
            None => out.field("checks", &Option::<()>::None),
        };
        out.field("checks_refused", checks_refused);
        out.finish_non_exhaustive()
    }
}

/// **An answer that follows its landing**, run at rest on its own seam and settled
/// into the landing under its generation ([`DocSession::settle`]).
#[derive(Debug)]
pub enum LateAnswer {
    /// The product, and the checks at rest over it.
    Checks(CheckDone),
    /// The coincidence door's findings.
    Door(DoorDone),
    /// The certifying scalar's clearance answers.
    Certify(CertifyDone),
}

/// **A clearance witness, as the picture can draw it**
/// ([`DocSession::witness`]): the two faces the pair lies on, named in
/// the run the picture is drawn from, and the two points in the frame
/// the pair was decided in, which the picture composes into where it
/// draws them (`crate::pickindex::witness_leg`).
#[derive(Clone, Debug)]
pub struct Witnessed<'a> {
    /// The first seat's face, then the second's.
    pub faces: [FaceSelection; 2],
    /// The frame the pair was decided in: the operands' computing frame
    /// ([`pncad::document::Framed::computing_among`]).
    pub computing: &'a pncad::document::Framed<f64>,
    /// The pair's two points, in [`Self::computing`]'s coordinates.
    pub points: [pncad::geom_core::Point3<f64>; 2],
}

/// **The at-rest badge for the landed pair**: the at-rest check's
/// findings over the landed product and every `⊔` beside it, counted
/// (`CheckId::AtRest` in the landing's checks report). Nothing at rest
/// refuses, so the badge says what the check found: overlaps between
/// copies, loud and quiet, and the findings the check could not look at.
///
/// Taken wherever the product gathered and the checks ran, whatever
/// the document instantiates: the census is each `⊔`'s, and a `⊔` of
/// the document's own bodies is censused as one of instances is. A
/// gather refusal, of any class, leaves no product to read, so it
/// takes no badge: it is [`DocSession::product_fault`]'s, and
/// `frame::badge_site` routes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtRestBadge {
    /// The interference findings no assertion quiets.
    pub loud: usize,
    /// The interference findings an assertion quiets.
    pub quiet: usize,
    /// The findings the check could not look at, which nothing quiets.
    pub could_not_look: usize,
}

impl AtRestBadge {
    /// The badge `report`'s at-rest findings make.
    #[must_use]
    pub fn of(report: &ChecksReport) -> Self {
        let mut badge = Self {
            loud: 0,
            quiet: 0,
            could_not_look: 0,
        };
        for finding in report
            .findings
            .iter()
            .filter(|f| f.check == CheckId::AtRest)
        {
            if finding.evidence.could_not_look() {
                badge.could_not_look += 1;
            } else if finding.quiet.is_some() {
                badge.quiet += 1;
            } else {
                badge.loud += 1;
            }
        }
        badge
    }
}

/// What happened to a result the seam handed back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// It answered the current document and is now the session's.
    Landed,
    /// It answered an older request and was discarded.
    Stale,
    /// It answered an older request, and what it finished before the newer
    /// one is shown until that has something of its own.
    Overtaken,
    /// It is the current request's run on its way, which lands once it is
    /// whole.
    Underway,
    /// It answered the current request but was CANCELED, so it is no
    /// evaluation of the document, only as far as the run got. The
    /// last good evaluation stays on screen and the session goes on
    /// owing an answer.
    Canceled,
    /// It answered the current request but ran out of its member budget
    /// ([`pncad::document::Halted::Exhausted`]), so it stopped short as a
    /// canceled one does, and the last good evaluation stays.
    /// Unlike a cancel, evaluating the same document again runs out at
    /// the same node: the recourse is a smaller count.
    Exhausted(OutOfBudget),
}

/// **Where a run ran out of its member budget**
/// ([`pncad::document::Halted::Exhausted`]'s fields).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutOfBudget {
    /// The node whose charge crossed the budget: a family, or an
    /// instance whose part's listing did.
    pub at: RecipeNodeId,
    /// The listing steps the nodes before it were charged.
    pub held: u64,
    /// The budget.
    pub budget: u64,
}

impl OutOfBudget {
    /// **What a run that ran out says**, `at` the node it ran out at,
    /// as `doc` speaks it: where, how much was held, and the one recourse
    /// of a run that ran out (`pncad::document::RAISE_THE_MEMBER_BUDGET`).
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>) -> String {
        format!(
            "ran out of the member budget at {} ({} of {} listing steps held before it); {}",
            crate::nodes::name_of(doc, self.at),
            self.held,
            self.budget,
            pncad::document::RAISE_THE_MEMBER_BUDGET
        )
    }
}

/// **A `range?` request the kernel's admission door admitted**: the
/// field, and the seed it is searched over.
struct AdmittedRange {
    field: pncad::analysis::RangeField,
    seed: pncad::analysis::RangeSeed,
}

/// What the session owes at one moment: the picture against the
/// document, and the seam against the picture.
///
/// [`DocSession::busy`] and [`DocSession::running`] answer those two
/// separately and both stay, because each is useful alone. **Read
/// together they are one fact**, and this is that fact as
/// a value — the only thing a consumer of it is handed
/// ([`DocSession::outstanding`] is the one site that reads both).
/// `crates/viewer/README.md`, The session's vocabularies, argues why,
/// and why [`crate::frame::Progress`] shares two of these names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outstanding {
    /// The picture answers the document the session holds: nothing is
    /// owed and nothing is running.
    Current,
    /// The picture is older than the document and the seam is working
    /// on it.
    Evaluating,
    /// The run was told to stop ([`SessionOp::CancelEvaluation`]) and has
    /// not ended: an operation that it is in cannot be stopped, and what
    /// that makes is still to come. There is nothing left to cancel.
    Canceling,
    /// The picture is older than the document and NOTHING is working
    /// on it — a cancel. [`SessionOp::Reevaluate`] is what recovers
    /// from it, and the state exists so the chrome does not spin over
    /// an idle seam forever.
    Canceled,
    /// The picture is older than the document and nothing is working
    /// on it because the current request ran out of its member budget
    /// ([`Landing::Exhausted`]). Re-evaluating the same document runs
    /// out again; an edit that lowers a count is the recourse.
    Exhausted(OutOfBudget),
}

impl DocSession {
    /// A session over `doc`, evaluated through `eval`.
    ///
    /// The first evaluation is requested here, so a session is never
    /// in a state where the document and the picture disagree because
    /// nobody asked.
    pub fn new(doc: Doc<ProfileProgram>, tol: Tol, eval: Box<dyn EvalService>) -> Self {
        let folders = crate::platform::folders();
        let kept = KeptResults::default();
        let mut session = Self {
            // The `request_eval` below writes it before anything reads it.
            requested_resolver: None,
            kept_of: doc.id(),
            history: History::new(doc, tol).unwrap_or_else(|error| {
                unreachable!("a session opens on a document the validator takes: {error}")
            }),
            tol,
            gesture: g1::Slot::closed(),
            eval,
            checker: Box::new(InlineChecker::new()),
            door: Box::new(InlineProver::new()),
            kept_proofs: KeptProofs::default(),
            certifier: Box::new(InlineCertifier::new()),
            ranger: Box::new(InlineRanger::new()),
            range_runs: 0,
            generation: Generation::FIRST,
            exhausted: None,
            told_to_stop: false,
            retired: crate::evalseam::Retired::default(),
            derived: Derived::none(),
            trying: kept.trying(),
            kept,
            backing: Backing::Untitled,
            display: DisplayState::new(),
            landed_withdrawals: Vec::new(),
            held_layout: None,
            landed_layout: Vec::new(),
            landed_inserts: Vec::new(),
            inserts: std::collections::BTreeMap::new(),
            presses: std::collections::BTreeMap::new(),
            stepped: None,
            resolver: None,
            store: Arc::new(parts::StoreRead::unbacked(folders)),
            folders,
            read_head: None,
            file_head: None,
            handed: None,
            notation: Notation::DEFAULT,
            offers: crate::generation::RunMemo::default(),
            moved: crate::generation::GenerationMemo::default(),
            priced: std::sync::Mutex::new(None),
            repoints: crate::generation::RunMemo::default(),
            pairs: crate::generation::RunMemo::default(),
            bundles: crate::generation::GenerationMemo::default(),
            standing: Generation::FIRST,
            combines: crate::generation::GenerationMemo::default(),
            rehearsals: crate::generation::GenerationMemo::default(),
            steps: crate::generation::RunMemo::default(),
            draft_reads: crate::generation::GenerationMemo::default(),
            proposals: crate::generation::GenerationMemo::default(),
            trials: Box::new(InlineTrier::new()),
            unanswered: std::sync::Mutex::default(),
            trial_bench: None,
            product_acts: RunMemo::default(),
            own_spaces: RunMemo::default(),
            bends: RunMemo::default(),
            into_world: RunMemo::default(),
            display_view: KeyedMemo::default(),
            graph: KeyedMemo::default(),
            toggles: KeyedMemo::default(),
            drawn_alike: KeyedMemo::default(),
            axis_lines: KeyedMemo::default(),
            asked: RunMemo::default(),
            lofts: RunMemo::default(),
            ways_out: crate::generation::GenerationMemo::default(),
            relating: crate::generation::GenerationMemo::default(),
            landing: None,
            forward_from: Generation::FIRST,
            door_asked: None,
            on_its_way: None,
            shows_part_way: None,
            awaited: std::collections::BTreeSet::new(),
        };
        session.request_eval();
        session
    }

    /// **Give this session `folders`**, in place of this build's
    /// ([`crate::platform::folders`]): what the app does where its files
    /// go through a page. The run is taken again where they differ, since
    /// a part with no folder is refused in their words.
    pub fn set_folders(&mut self, folders: Folders) {
        if self.folders != folders {
            self.folders = folders;
            self.reread_store(None);
            self.request_eval();
        }
    }

    /// This session with each landing's product gathered and checked
    /// through `checker`, in place of the inline seam [`DocSession::new`]
    /// gives it, which does both inside [`DocSession::pump`]. Taken before
    /// the first pump: a job the replaced seam holds is dropped with it.
    #[must_use]
    pub fn with_checker(mut self, checker: Box<dyn CheckService>) -> Self {
        self.checker = checker;
        self
    }

    /// This session with its coincidence door run through `door`, in
    /// place of the inline seam [`DocSession::new`] gives it, which runs
    /// a landing's door inside [`DocSession::pump`]. Taken before the
    /// first pump: a job the replaced seam holds is dropped with it.
    #[must_use]
    pub fn with_door(mut self, door: Box<dyn DoorService>) -> Self {
        self.door = door;
        self
    }

    /// This session with its clearance requirements certified through
    /// `certifier`, in place of the inline seam [`DocSession::new`]
    /// gives it, which certifies a landing inside [`DocSession::pump`].
    /// Taken before the first pump: a job the replaced seam holds is
    /// dropped with it.
    #[must_use]
    pub fn with_certifier(mut self, certifier: Box<dyn CertifyService>) -> Self {
        self.certifier = certifier;
        self
    }

    /// This session with its `range?` runs stepped through `ranger`, in
    /// place of the inline seam [`DocSession::new`] gives it, which takes
    /// one step per [`DocSession::pump`]. Taken before the first
    /// `range?`: a run the replaced seam holds is dropped with it.
    #[must_use]
    pub fn with_ranger(mut self, ranger: Box<dyn RangeService>) -> Self {
        self.ranger = ranger;
        self
    }

    /// This session with its runs over `kept`, for a test that holds what
    /// they work out. Taken before the first pump.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_kept(mut self, kept: KeptResults<f64>) -> Self {
        self.kept_of = self.committed_doc().id();
        self.kept = kept;
        self.let_go_of_trials();
        self.request_eval();
        self
    }

    /// A session running the seam inline — the shape a test and the
    /// wasm build use.
    pub fn inline(doc: Doc<ProfileProgram>, tol: Tol) -> Self {
        Self::new(doc, tol, Box::new(InlineEvaluator::new()))
    }

    /// The document the panels show: the gesture's scratch value while
    /// one is in flight, the history's current value otherwise.
    pub fn doc(&self) -> &Doc<ProfileProgram> {
        self.doc_shared()
    }

    /// [`Self::doc`], to share: its run is asked of it and lands with it, so
    /// what is worked out of the document once (`Doc::copy_index`) is there
    /// for the panels, the run and the landing alike.
    fn doc_shared(&self) -> &Arc<Doc<ProfileProgram>> {
        self.derived
            .scratch
            .as_ref()
            .unwrap_or_else(|| self.history.doc_shared())
    }

    /// The document the history is on, ignoring any preview.
    pub fn committed_doc(&self) -> &Doc<ProfileProgram> {
        self.history.doc()
    }

    /// The edit history.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// The working notation a value nobody wrote reads in
    /// ([`props::Notation`]), [`Notation::DEFAULT`] until one is set.
    pub fn notation(&self) -> Notation {
        self.notation
    }

    /// Read every value nobody wrote in `notation` from now on. Not an
    /// edit: no document changes and nothing enters the history.
    pub fn set_notation(&mut self, notation: Notation) {
        self.notation = notation;
    }

    /// **What a delete of `node` would cost, said before it is paid.**
    ///
    /// The `cascade` field is the deletion order itself — exactly what
    /// [`SessionOp::DeleteNode`] applies — so the number on the button
    /// and the number of features that vanish are one list read twice.
    /// The `stranded` field counts what the delete's own rehearsal
    /// reports ([`Self::priced_delete`]), so the number of names the
    /// button says it strands is the number the click's
    /// [`OpOutcome::maintenance`] is about. A delete the click would
    /// refuse ([`Self::delete_refusal`]) removes and strands nothing,
    /// and its affordance says so.
    ///
    /// Read off the COMMITTED document, which is the one the edits
    /// apply to; the delete op is one of the table's refusals
    /// ([`SessionOp::permitted_during_value_gesture`]) while a gesture
    /// holds a scratch value, so the two never disagree at a live
    /// button.
    pub fn delete_affordance(&self, node: RecipeNodeId) -> DeleteAffordance {
        self.priced_delete(node).affordance
    }

    /// **The chrome's cancel doors, one per gesture** — the exits
    /// that are not the widget the gesture was opened on, and the only
    /// exits a gesture whose widget is no longer drawn has left
    /// ([`CancelDoor`] carries that argument).
    ///
    /// **Two, and the population is the operations that cancel a
    /// GESTURE** rather than everything the enum spells `Cancel`:
    /// [`SessionOp::CancelEvaluation`] cancels a run, not a gesture,
    /// and has its own control beside the spinner that reports the
    /// run. The census is held from the operation vocabulary's side by
    /// `crates/viewer/tests/gesture_table.rs`'s
    /// `every_gesture_cancel_has_a_chrome_door`, which names every
    /// `SessionOp`.
    ///
    /// Each door reads the state of its OWN gesture: this session's
    /// value drag, and [`crate::display::DisplayState::probing`] for
    /// the free-move probe. The two are independent and can be in
    /// flight together, so one control standing for both would have
    /// nothing to say about which it closed.
    pub fn cancel_doors(&self) -> [CancelDoor; 2] {
        [
            CancelDoor::of(
                refuse::CANCEL_DRAG,
                SessionOp::CancelGesture,
                self.gesture.held().is_some(),
                Refusal::NoGesture,
            ),
            CancelDoor::of(
                "Cancel free-move",
                SessionOp::CancelFreeMove,
                self.display.probing().is_some(),
                Refusal::Display(DisplayFault::NoFreeMove),
            ),
        ]
    }

    /// The ε this session decides at.
    pub fn tol(&self) -> Tol {
        self.tol
    }

    /// The current selection.
    pub fn selection(&self) -> &Selection {
        &self.derived.selection
    }

    /// **The selection's nodes as the last document that held them
    /// spoke them** ([`Selection::nodes`]): what a sentence about the
    /// selection says a node by once the document it is spoken from no
    /// longer holds it (`Speaker::or_held`). Spoken when the selection
    /// is made, and again from the shown document after every
    /// operation (`SpokenNode::respoken`'s rule), so a deleted node
    /// is said by the last label it had.
    pub fn selection_said(&self) -> &HeldNodes {
        &self.derived.said
    }

    /// What the cursor is over, if anything.
    pub fn hover(&self) -> Option<&Hovered> {
        self.derived.hover.as_ref()
    }

    /// Whether the selection still denotes something in the evaluation
    /// on screen.
    ///
    /// **A pure function of (shown document, the run names are judged
    /// by, selection)** — recomputed, never cached, so it cannot be
    /// stale with respect to the state it describes. A name is judged
    /// only by a run that answers the document it lives in
    /// ([`Self::name_run`]). A face's verdict comes
    /// from the shipped `resolve` door; nothing here re-implements the
    /// resolution ladder, and the one reading made of its answer is the
    /// rows', of which node an indeterminate verdict waits on.
    pub fn standing(&self) -> Standing {
        match &self.derived.selection {
            Selection::None => Standing::Empty,
            Selection::Node(node) => Standing::Node {
                node: *node,
                present: self.doc().node(*node).is_some(),
            },
            Selection::Body(body) => Standing::Node {
                node: body.node(),
                present: self.doc().node(body.node()).is_some(),
            },
            Selection::Variable(var) => Standing::Variable {
                var: self.doc().spoken_var(*var),
                present: self.doc().var(*var).is_some(),
            },
            Selection::Face(face) => Standing::Face {
                face: face.clone(),
                resolution: self.standing_verdict(face.node, face.body, &face.name),
            },
            Selection::Edge(edge) => Standing::Edge {
                edge: edge.clone(),
                resolution: self.standing_verdict(edge.node, edge.body, &edge.name),
            },
            Selection::Vertex(vertex) => Standing::Vertex {
                vertex: vertex.clone(),
                resolution: self.standing_verdict(vertex.node, vertex.body, &vertex.name),
            },
        }
    }

    /// **The nodes `selection` names, as the session speaks them now**:
    /// each as the shown document holds it, or as the landed run's
    /// document does where the shown one no longer holds it. A selection
    /// is picked in one of the two: the Properties pane draws the shown
    /// document, and the viewport and the Checks window the landed run.
    /// Both are versions of this session's one document, so an id
    /// names one node in each (`SpokenNode::respoken`'s soundness
    /// paragraph); a replaced document drops the landed run with the
    /// selection.
    ///
    /// A picked entity keeps the words it is said in too, with the
    /// document of the part it is of: it goes on being that copy's entity
    /// once the copy is deleted.
    fn spoken_now(&self, selection: &Selection) -> HeldNodes {
        let landed = self.landed_pair();
        let nodes = HeldNodes::of_nodes(
            self.doc().id(),
            selection.nodes(self.doc()).into_iter().map(|id| {
                let shown = self.doc().spoken(id);
                match landed {
                    Some((landed, _)) if shown.kind().is_none() => landed.spoken(id),
                    Some(_) | None => shown,
                }
            }),
        );
        let picked = match selection {
            Selection::Face(face) => crate::nodes::PickedName::face(face),
            Selection::Edge(edge) => crate::nodes::PickedName::edge(edge),
            Selection::Vertex(vertex) => crate::nodes::PickedName::vertex(vertex),
            Selection::None | Selection::Node(_) | Selection::Body(_) | Selection::Variable(_) => {
                return nodes;
            }
        };
        nodes.with_words_of(match landed {
            Some((doc, evaluation)) => {
                pncad::document::held_within(&picked, doc, evaluation).respoken(self.doc())
            }
            None => pncad::document::held_by(&picked, self.doc()),
        })
    }

    /// One picked name's verdict against the run a name question is
    /// asked of ([`Self::name_run`]) — the shipped `resolve` door, asked
    /// once and spelled once for both entity kinds, with the node it
    /// waits on named as its row names it
    /// ([`crate::nodes::resolution_as_drawn`]).
    fn entity_resolution(
        &self,
        node: RecipeNodeId,
        body: u32,
        name: &StableName,
    ) -> Option<Box<Resolution>> {
        self.name_run_of(node)
            .map(|(doc, eval)| Box::new(crate::nodes::pick_resolution(doc, eval, node, body, name)))
    }

    /// **The run that a name on `node` is asked of**: [`Self::name_run`],
    /// or, where that has none, the shown document's run as far as it has
    /// got, once it has the node's result.
    fn name_run_of(&self, node: RecipeNodeId) -> Option<(&Doc<ProfileProgram>, &Evaluation<f64>)> {
        self.name_run_of_held(node)
            .map(|(doc, evaluation)| (doc.as_ref(), evaluation))
    }

    /// [`Self::name_run_of`], its document as held.
    fn name_run_of_held(
        &self,
        node: RecipeNodeId,
    ) -> Option<(&Arc<Doc<ProfileProgram>>, &Evaluation<f64>)> {
        self.name_run_held().or_else(|| {
            let run = (self.derived.landed.as_ref())
                .filter(|run| run.generation == self.generation && run.owed(node).is_none())?;
            Some((&run.doc, run.evaluation.as_ref()))
        })
    }

    /// **The run a name question is asked of**: an evaluation that
    /// answers the shown document, with that document; `None` where no
    /// run in hand answers it. The one gate every held name is judged
    /// through — the selection's standing, an open tool's survival, the
    /// sketch trace and the held edges' marks.
    ///
    /// Which run that is, is decided by identity, once per request
    /// (`Derived::names`, [`Self::request_eval_from`]), never by which
    /// run is newer:
    ///
    /// - the landed run, while it answers the shown document: when it
    ///   is the run of the shown document's request, or while that run
    ///   is owed, when the document it answers is the shown document
    ///   (an undo back onto it);
    /// - the evaluation a takeover's door made of the shown document
    ///   (`Derived::seeded`), while that document's run is owed: a name
    ///   that followed the takeover at its commit lives in it;
    /// - else no run: the question abstains. A held pick is then judged
    ///   by nothing and dropped by nothing, and the selection's last
    ///   verdict stands (`Derived::verdict`) until a run answers.
    ///
    /// An undo or a redo is no special case: it is a request whose
    /// document either is the landed one's, or has no run in hand. After
    /// a cancel (`SessionOp::CancelEvaluation`) the decision of the
    /// cancelled request stands until the next one.
    pub fn name_run(&self) -> Option<(&Doc<ProfileProgram>, &Evaluation<f64>)> {
        self.name_run_held()
            .map(|(doc, evaluation)| (doc.as_ref(), evaluation))
    }

    /// [`Self::name_run`], its document as held, so a verdict taken of
    /// it can keep the document it was asked over.
    fn name_run_held(&self) -> Option<(&Arc<Doc<ProfileProgram>>, &Evaluation<f64>)> {
        let landed = self.derived.landed.as_ref().filter(|run| run.is_whole());
        if !self.busy() {
            return landed.map(|run| (&run.doc, run.evaluation.as_ref()));
        }
        match self.derived.names {
            Names::Landed => landed.map(|run| (&run.doc, run.evaluation.as_ref())),
            Names::Seeded => self
                .derived
                .seeded
                .as_ref()
                .filter(|run| run.generation == self.generation)
                .map(|run| (&run.doc, run.evaluation.as_ref())),
            Names::Abstain => None,
        }
    }

    /// **The document the selection's standing was asked over**: the run
    /// that answers the shown document now, or where none does, the one
    /// the selection's kept verdict was taken of ([`Self::standing`]).
    /// What the verdict's words are said against
    /// (`session::Standing::said`).
    pub fn standing_doc(&self) -> Option<&Doc<ProfileProgram>> {
        if let Some((doc, _)) = self.name_run() {
            return Some(doc);
        }
        self.derived
            .verdict
            .as_ref()
            .filter(|(selection, ..)| *selection == self.derived.selection)
            .and_then(|(_, _, doc)| doc.as_deref())
    }

    /// **The witness pair of the clearance requirement `assertion`**, as
    /// the picture can draw it: its two faces, each named in the run
    /// the picture is drawn from, and the pair's two points in the frame
    /// the pair was decided in ([`Witnessed`]).
    ///
    /// `None` unless the answer the landing on screen says
    /// ([`LandedRun::certified`]) has a pair ([`nodes::witness_pair`]), and unless names are
    /// judged by the run the picture is drawn from — the gate every held
    /// mark asks ([`Self::name_run`], [`Self::names_ahead_of_the_picture`]):
    /// a verdict of an older document is never drawn over a newer one,
    /// and while no run answers the shown document the question
    /// abstains.
    pub fn witness(&self, assertion: RecipeNodeId) -> Option<Witnessed<'_>> {
        if self.names_ahead_of_the_picture() {
            return None;
        }
        // Not ahead of the picture, so the run names are judged by is
        // the landed one.
        let (_, eval) = self.name_run()?;
        let run = self.derived.landed.as_ref()?;
        let nodes::Certified::Answered(answer) = run.certified(assertion)? else {
            return None;
        };
        let pair = nodes::witness_pair(&answer)?;
        // Each face where the kernel read it: the node and the output
        // body — a pattern's member, for a face seat on one — that the
        // seat resolved to and the pair carries, named by its key in
        // that body's table. The certifying run and this one are runs of
        // one document, so the key is the same face in both.
        let seat = |(node, body): (RecipeNodeId, u32), key: pncad::topo::FaceKey| {
            let (read, entity, name) = face_named(eval, (node, body), key)?;
            let framed = eval.read_body(read, entity.body).ok()?.ok()?;
            Some((FaceSelection { name, node, body }, framed))
        };
        let [side_a, side_b] = pair.bodies;
        let (face_a, framed_a) = seat(side_a, pair.face_a)?;
        let (face_b, framed_b) = seat(side_b, pair.face_b)?;
        let computing = pncad::document::Framed::computing_among([framed_a, framed_b])?;
        let point = |[x, y, z]: [f64; 3]| pncad::geom_core::Point3::new(x, y, z);
        Some(Witnessed {
            faces: [face_a, face_b],
            computing,
            points: [point(pair.a), point(pair.b)],
        })
    }

    /// **What a claim about a mould fails on**, as the picture can draw it
    /// ([`crate::marks::undercut`]): `None` unless `assertion` is one that
    /// failed in the run the picture is drawn from, by [`Self::witness`]'s
    /// gate.
    pub fn mould_failure(&self, assertion: RecipeNodeId) -> Option<nodes::MouldFailure> {
        if self.names_ahead_of_the_picture() {
            return None;
        }
        self.name_run()?;
        let (doc, eval) = self.landed_pair()?;
        nodes::mould_failure(doc, eval, assertion)
    }

    /// **Whether names are judged by a run the picture is not drawn
    /// from** ([`Self::name_run`]: a door's run of the shown document
    /// while its landing is owed). A reader that maps a held name onto
    /// what is drawn (the held marks) then cannot, and says nothing of
    /// it until the picture catches up.
    pub fn names_ahead_of_the_picture(&self) -> bool {
        self.busy() && self.derived.names == Names::Seeded
    }

    /// **The selection's verdict, taken again where a run answers the
    /// shown document**: kept for the frames in which none does
    /// ([`Self::name_run`]), so the last verdict stands rather than
    /// none. Called after every operation and every landing.
    fn judge_selection(&mut self) {
        let asked = match self.derived.selection.seat_node() {
            Some(node) => self.name_run_of_held(node),
            None => self.name_run_held(),
        };
        let Some((asked, _)) = asked else {
            return;
        };
        let asked = Some(Arc::clone(asked));
        let resolution = match &self.derived.selection {
            Selection::Face(face) => self.entity_resolution(face.node, face.body, &face.name),
            Selection::Edge(edge) => self.entity_resolution(edge.node, edge.body, &edge.name),
            Selection::Vertex(vertex) => {
                self.entity_resolution(vertex.node, vertex.body, &vertex.name)
            }
            Selection::None | Selection::Node(_) | Selection::Body(_) | Selection::Variable(_) => {
                None
            }
        };
        self.derived.verdict = Some((self.derived.selection.clone(), resolution, asked));
    }

    /// One picked name's standing verdict: asked of the run that answers
    /// the shown document, or where none does, the selection's last
    /// verdict while it is still this selection's.
    fn standing_verdict(
        &self,
        node: RecipeNodeId,
        body: u32,
        name: &StableName,
    ) -> Option<Box<Resolution>> {
        if self.name_run_of(node).is_some() {
            return self.entity_resolution(node, body, name);
        }
        self.derived
            .verdict
            .as_ref()
            .filter(|(selection, ..)| *selection == self.derived.selection)
            .and_then(|(_, verdict, _)| verdict.clone())
    }

    /// The most recent evaluation that answered the current document.
    pub fn evaluation(&self) -> Option<&Evaluation<f64>> {
        Some(self.derived.landed.as_ref()?.evaluation.as_ref())
    }

    /// **The landed run's standing** ([`crate::world::RunStanding`]): what
    /// every reader of the picture reads its readers' values from, so
    /// the picture is the landed run's whatever the shown document is.
    /// No node lacks a value before a run has landed.
    pub fn run_standing(&self) -> crate::world::RunStanding {
        self.derived
            .landed
            .as_ref()
            .map_or_else(crate::world::RunStanding::healthy, |run| {
                run.standing.clone()
            })
    }

    /// The most recent evaluation, shared.
    pub fn evaluation_arc(&self) -> Option<&Arc<Evaluation<f64>>> {
        Some(&self.derived.landed.as_ref()?.evaluation)
    }

    /// The landed evaluation together with the document it answers —
    /// the pair every name question is asked of.
    ///
    /// The two are one value ([`LandedRun`]), so a caller cannot pick
    /// up one without the other.
    pub fn landed_pair(&self) -> Option<(&Doc<ProfileProgram>, &Evaluation<f64>)> {
        let run = self.derived.landed.as_ref()?;
        Some((run.doc.as_ref(), run.evaluation.as_ref()))
    }

    /// **The evaluation that answers the shown document's spaces**
    /// (DI5): the landed one, when the document it answers is the
    /// committed one or the shown one; `None` while it answers an older
    /// document, until the next landing — what free-move admission
    /// reads ([`crate::display::free_move_check`]).
    ///
    /// Mid-drag the two differ only by a value gesture's edits, which
    /// leave the node graph alone
    /// ([`SessionOp::permitted_during_value_gesture`]), and which space
    /// a copy is placed into is a function of that graph — each
    /// placement's `target` — so a landing of either answers both.
    pub fn space_evaluation(&self) -> Option<&Evaluation<f64>> {
        space_evaluation(&self.derived, &self.history)
    }

    /// **The part files the session's current read names**
    /// ([`PartFiles`]): what a row names an instance's part by, read
    /// off the same read the instance's standing is, so one moment
    /// feeds both. Unscanned while no run of a document that
    /// instantiates a part has landed.
    pub fn part_files(&self) -> &PartFiles {
        static UNSCANNED: PartFiles = PartFiles::Unscanned;
        match &self.derived.landed {
            Some(run) if run.names_parts => self.store.files(),
            _ => &UNSCANNED,
        }
    }

    /// Why the landed evaluation's product does not gather, if it does
    /// not — every class, whichever channel reports it
    /// (`frame::badge_site` decides that).
    ///
    /// `None` when the product is well formed, when nothing has landed
    /// yet ([`DocSession::landed_pair`]) and while it is being gathered
    /// ([`DocSession::checking`]).
    pub fn product_fault(&self) -> Option<&ProductError> {
        self.derived.landed.as_ref()?.product_fault()
    }

    /// **Whether the landed run's product is still being gathered and
    /// checked** ([`crate::evalseam::CheckService`]): until it is,
    /// [`Self::product_fault`], [`Self::at_rest`] and [`Self::landed_body`]
    /// answer `None` for want of an answer, and [`Self::checks`] reads
    /// every check pending.
    pub fn checking(&self) -> bool {
        self.derived
            .landed
            .as_ref()
            .is_some_and(|run| !run.checked())
    }

    /// The at-rest badge for the landed pair ([`AtRestBadge`]),
    /// when [`AtRestBadge`] says one is taken. `None` otherwise, before
    /// anything lands, and while it is being checked.
    pub fn at_rest(&self) -> Option<&AtRestBadge> {
        self.derived.landed.as_ref()?.at_rest()
    }

    /// **The `range?` reading**: the field, and what the run has proven
    /// so far. `None` before any run, and after every change of the
    /// shown document (`request_eval`'s discard); never a reading of
    /// another document than the one shown.
    pub fn range(&self) -> Option<&RangeReading> {
        self.derived.range.as_ref()
    }

    /// Whether a `range?` run is stepping — the range seam's work, not
    /// the picture's: [`DocSession::busy`] does not read it.
    pub fn ranging(&self) -> bool {
        self.ranger.busy()
    }

    /// **The variables a value typed at `slot` on `node` is offered**
    /// (D10: typing a value offers an existing variable of equal
    /// value): empty unless a value was typed there, still stands as
    /// typed, and has not been accepted or declined — a drag, a retype,
    /// an undo or a redo closes it — and empty where no variable
    /// equals it ([`props::equal_variables`]). Read off the committed
    /// document, which is the one the accepting edit applies to.
    pub fn offered(&self, node: RecipeNodeId, slot: SlotId) -> Vec<props::Offered> {
        let doc = self.committed_doc();
        match self.derived.offer {
            Some(offer) if offer.node == node && offer.slot == slot && offer.stands(doc) => {
                props::equal_variables(doc, node, slot)
            }
            Some(_) | None => Vec::new(),
        }
    }

    /// **The gathered product of the landed run** — the aggregate a
    /// display fit sizes itself on, and the aggregate a scene is
    /// tessellated from.
    ///
    /// **Handed over rather than re-derived**, and **free to ask**:
    /// this is a borrow of what the check seam gathered, never a
    /// gather of its own. On this lane's 165-body, 990-face
    /// measurement a gather is 87 ms; handing this body on is an
    /// `Arc` clone.
    ///
    /// **A plain `&self` getter, deliberately.** A door that could
    /// gather behind a getter would put 87 ms behind a read, and —
    /// the cost that decided it — a `&mut self` accessor cannot be
    /// called from a worker or from an `&DocSession`-shaped request
    /// builder, which is exactly the move the off-thread pick-index
    /// work has filed against this probe. A read that a background
    /// thread cannot make is a read that forecloses its own future.
    ///
    /// `None` has three causes and they are not the same question:
    /// nothing has landed, the product is still being gathered
    /// ([`DocSession::checking`]), or the gather REFUSED, so no product
    /// exists ([`DocSession::product_fault`] says so).
    pub fn landed_body(&self) -> Option<&AtRestBody<f64>> {
        let gather = self.derived.landed.as_ref()?.gather.as_deref()?;
        Some(&gather.as_ref().ok()?.body)
    }

    /// The advisory-check report for the landed pair — findings in
    /// deterministic order, the residents that were configured `Off`,
    /// and what still runs at rest ([`ChecksReport::pending`]): every check
    /// until the landing's are in, then the coincidence door. `None` before anything lands, or
    /// when the registry refused (which is distinct from an empty
    /// report: "not checked" and "checked and fine" are different
    /// answers).
    pub fn checks(&self) -> Option<&ChecksReport> {
        self.derived.landed.as_ref()?.checks.as_ref()
    }

    /// **The advisory registry's own refusal for the landed pair**:
    /// `Some` where it was run and refused — a placement with no value,
    /// a tolerance that forms no band — so [`Self::checks`] is `None`
    /// because the checks could not run, not because nothing has landed
    /// or the product has no subject to give them.
    pub fn checks_refusal(&self) -> Option<&ChecksError> {
        self.derived.landed.as_ref()?.checks_refusal()
    }

    /// The file this session is backed by, if any.
    pub fn path(&self) -> Option<&Path> {
        match &self.backing {
            Backing::File(path) => Some(path),
            Backing::Untitled | Backing::Named(_) => None,
        }
    }

    /// What the document is called and where it lives.
    pub fn backing(&self) -> &Backing {
        &self.backing
    }

    /// The layer-3 display state (hide, free-move).
    pub fn display(&self) -> &DisplayState {
        &self.display
    }

    /// The display snapshot the scene and pick paths consume.
    pub fn display_view(&self) -> DisplayView {
        let standing = self.run_standing();
        let key = (self.generation, standing, self.display.revision());
        self.display_view
            .get_or(key, || self.display.view(self.doc(), &self.run_standing()))
    }

    /// **Every show/hide toggle** ([`crate::display::Toggles`]), read
    /// over the committed document — the one the toggle's own door
    /// decides against ([`SessionOp::SetBodyOn`]), so what a checkbox
    /// shows and what its click does read one document.
    pub fn toggles(&self) -> crate::display::Toggles {
        let standing = self.run_standing();
        let key = (self.standing, standing, self.display.revision());
        self.toggles.get_or(key, || {
            self.display
                .toggles(self.committed_doc(), &self.run_standing())
        })
    }

    /// Whether the views kept are what they would be read as now.
    #[cfg(test)]
    pub(crate) fn kept_views_are_as_read(&self) -> bool {
        let standing = self.run_standing();
        let view = self.display.view(self.doc(), &standing);
        let toggles = self.display.toggles(self.committed_doc(), &standing);
        let (doc, run) = self.rows_pair();
        let read = RecipeGraph::of(doc, run.map(|run| &*run.evaluation), self.part_files());
        format!("{view:?}") == format!("{:?}", self.display_view())
            && toggles == self.toggles()
            && self.undressed_graph().said() == read.said()
    }

    /// The directory this session resolves part references against —
    /// the opened file's own, or `None` for an in-memory document
    /// (the [`DirResolver`] directory rule).
    pub fn resolve_dir(&self) -> Option<&Path> {
        self.resolver.as_deref().map(DirResolver::dir)
    }

    /// **The options this session's document evaluates under**: its
    /// resolver (the directory rule, above), the defaults otherwise —
    /// the same options the evaluation seam submits, so a caller that
    /// solves the document outside a run (the placement editor's proposal,
    /// a suite reading the solve back) resolves each mated part the
    /// way the landed evaluation resolved it.
    pub fn eval_options(&self) -> EvalOptions {
        crate::evalseam::options(&self.run_resolver())
    }

    /// **The resolver every evaluation of this session's documents runs
    /// under** — the seam's runs and the ones taken beside it alike.
    fn run_resolver(&self) -> Option<Arc<dyn PartResolver>> {
        Some(self.resolver_seam())
    }

    /// **The last whole run as a memo** for the runs taken beside the
    /// seam, under any resolver (IDENTITY DI2):
    /// one that is still on its way has nothing to say of the nodes it has
    /// not got to, and each of them would be worked out in the frame.
    fn memo(&self) -> Option<Arc<Evaluation<f64>>> {
        let (_, evaluation) = self.derived.whole.as_ref()?;
        Some(Arc::clone(evaluation))
    }

    /// **The evaluation that a pick on `node` is read in**: the landed
    /// one, once it has the node's result, and until then the last landed
    /// that had, whole or not. The pick was made in that one, or its name
    /// has been judged in it since: nothing takes a pick of a body from
    /// before, so a node is picked in the last run that has it.
    pub(crate) fn picked_in(&self, node: RecipeNodeId) -> Option<&Evaluation<f64>> {
        let landed = self.derived.landed.as_ref()?;
        match landed.owed(node) {
            None => Some(&landed.evaluation),
            Some(_) => landed.had.get(&node).map(Arc::as_ref),
        }
    }

    /// **The session's resolver as the document seam** — the directory
    /// rule's resolver, widened to the trait every door that resolves
    /// a part takes; [`NoFile`] when the session has no directory, so a
    /// part's refusal states the viewer's way through.
    fn resolver_seam(&self) -> Arc<dyn PartResolver> {
        match &self.resolver {
            Some(dir) => Arc::clone(dir) as Arc<dyn PartResolver>,
            None => NoFile::seam(self.folders),
        }
    }

    /// The nodes that `tool`'s draft reads in `doc`, the document of
    /// generation `of` ([`crate::placement::PlacementEditor::reads`]).
    fn draft_reads(
        &self,
        tool: &crate::placement::PlacementEditor,
        doc: &Doc<ProfileProgram>,
        of: Generation,
    ) -> Arc<Vec<RecipeNodeId>> {
        self.draft_reads.get_or(of, &tool.proposal_inputs(), || {
            Arc::new(tool.reads(doc, self.tol))
        })
    }

    /// **The run a placement draft reads**, once each node that the draft
    /// names has its result
    /// ([`crate::placement::PlacementEditor::reads`]).
    ///
    /// # Errors
    ///
    /// What the draft waits for.
    pub(crate) fn run_for_draft(
        &self,
        tool: &crate::placement::PlacementEditor,
    ) -> Result<(&Doc<ProfileProgram>, &Evaluation<f64>), Waits> {
        let reads = self.draft_reads(tool, self.committed_doc(), self.standing);
        self.run_for(reads.iter().copied())
    }

    /// **The committed document's run, as far as it has got**
    /// ([`Current`]): `None` while the one landed is of an earlier
    /// document, a gesture's scratch preview is shown, or nothing has
    /// landed. For a reader that asks of each node by itself, and says
    /// nothing of one that has no result yet; one that needs some of them
    /// asks [`Self::run_for`], and one that needs them all
    /// [`Self::whole_run`].
    pub fn run_so_far(&self) -> Option<Current<'_>> {
        // A gesture's preview is a scratch document the history does not
        // hold, and a run of it describes no committed document.
        let run = (self.derived.landed.as_ref())
            .filter(|run| run.generation == self.generation && self.derived.scratch.is_none())?;
        Some(Current {
            run,
            files: self.part_files(),
            session: self,
        })
    }

    /// **The committed document's run, every node with its result**: for a
    /// reader of the whole document.
    pub fn whole_run(&self) -> Option<Current<'_>> {
        self.run_so_far().filter(|current| current.run.is_whole())
    }

    /// **What a reader of the whole document waits for**: the node worked
    /// out now, of those with no result.
    fn whole_waits(&self) -> Option<Waits> {
        let Some(Current { run, .. }) = self.run_so_far() else {
            return Some(Waits::Run);
        };
        let owed = || {
            (run.owes()).filter_map(|node| {
                let owed = run.owed(node)?;
                Some(Waits::Node { node, owed })
            })
        };
        let running = |waits: &Waits| {
            let owed = pncad::document::Owed::Running;
            matches!(waits, Waits::Node { owed: held, .. } if *held == owed)
        };
        owed().find(running).or_else(|| owed().next())
    }

    /// **The committed document's run, for a reader that names every node
    /// it reads**: the document and its evaluation, once each of `nodes`
    /// has its result. A node's result is in only after those of what it
    /// reads, so a reader names what it reads itself and no further. One
    /// the document does not hold is waited for by nobody: the evaluation
    /// says so.
    ///
    /// # Errors
    ///
    /// What the reader waits for.
    pub(crate) fn run_for(
        &self,
        nodes: impl IntoIterator<Item = RecipeNodeId>,
    ) -> Result<(&Doc<ProfileProgram>, &Evaluation<f64>), Waits> {
        let Current { run, .. } = self.run_so_far().ok_or(Waits::Run)?;
        match nodes.into_iter().find_map(|node| run.waits_for(node)) {
            None => Ok(run.pair()),
            Some(waits) => Err(waits),
        }
    }

    /// How many copies the landed run has got to, and which run it is, while
    /// that is part of one: in a run they only get more.
    fn copies_settled(&self) -> Option<(Generation, usize)> {
        let run = (self.derived.landed.as_ref()).filter(|run| !run.is_whole())?;
        let copies = run.doc.placements();
        let settled = copies.iter().filter(|&&copy| run.owed(copy).is_none());
        Some((run.generation, settled.count()))
    }

    /// **Whether the landed run says nothing of `node` as the document
    /// shown has it**: it is of an earlier one, or has no result for it yet.
    pub(crate) fn is_behind(&self, node: RecipeNodeId) -> bool {
        self.landed_generation() != Some(self.generation) || self.waits_for(node).is_some()
    }

    /// What a reader of `node`'s result waits for, where the landed run has
    /// none of it yet.
    pub(crate) fn waits_for(&self, node: RecipeNodeId) -> Option<Waits> {
        self.derived.landed.as_ref()?.waits_for(node)
    }

    /// **The landed run**, for what draws it to hold while it is drawn.
    pub fn landed_run(&self) -> Option<&Arc<LandedRun>> {
        self.derived.landed.as_ref()
    }

    /// **The first run on the way to the document shown.** An undo, a redo
    /// and a gesture given up go back to a document there was: a run asked
    /// for before one of them is of a document the person has left, so its
    /// picture is no step towards the one they wait for.
    pub fn forward_from(&self) -> Generation {
        self.forward_from
    }

    /// The generation the session is waiting for a result on.
    pub fn generation(&self) -> Generation {
        self.generation
    }

    /// **The placement offers for `node`** ([`crate::frame::placement_offers`])
    /// of the committed document, read once per moment and node and
    /// kept (`DocSession::offers`).
    pub fn placement_offers(&self, node: RecipeNodeId) -> Settled<PlacementOffers> {
        self.off_the_run(&self.offers, &node, || {
            crate::frame::placement_offers(
                self.committed_doc(),
                &self.run_standing(),
                node,
                self.tol,
            )
        })
    }

    /// Which landing is shown.
    pub(crate) fn landed(&self) -> Option<Landed> {
        let run = self.derived.landed.as_ref()?;
        Some(Landed {
            run: run.generation,
            part: run.part,
        })
    }

    /// The document shown and the run landed, now.
    fn moment(&self) -> Moment {
        Moment {
            document: self.generation,
            run: self.landed(),
        }
    }

    /// **An answer that reads the landed run**, kept in `memo`: asked
    /// anew once the run is the committed document's
    /// ([`Self::whole_run`]), and until then the last one there was, or
    /// `ask`'s of the run at hand, unsettled.
    fn off_the_run<K: PartialEq + Clone, V: Clone>(
        &self,
        memo: &RunMemo<K, V>,
        key: &K,
        ask: impl FnOnce() -> V,
    ) -> Settled<V> {
        let waits = self.whole_waits();
        let last = waits.and_then(|_| memo.last(key));
        Settled {
            answer: last.unwrap_or_else(|| memo.get_or(self.moment(), key, ask)),
            waits,
        }
    }

    /// **The lines of `profile` a revolve can turn about, and what is
    /// wrong with the others** ([`crate::axispick::candidates`]): for a
    /// new revolve's whole turn, or for `revolve`'s own angle where one is
    /// re-pointed. Asked once for a value of the profile and a turn.
    ///
    /// # Errors
    ///
    /// [`NoLines`]: the run landed has the profile otherwise than the
    /// document does, or has no value of it.
    pub fn axis_lines(
        &self,
        profile: RecipeNodeId,
        revolve: Option<RecipeNodeId>,
    ) -> Result<AxisLines, NoLines> {
        use crate::axispick::Turn;
        let turn = match revolve {
            None => Turn::Whole,
            Some(it) => crate::sketch::revolve_angle(self.committed_doc(), it)
                .map_or(Turn::Unvalued, Turn::By),
        };
        let value = self.profile_as_it_stands(profile)?;
        self.axis_lines
            .get_or((profile, value.content_key, turn), || {
                crate::axispick::candidates(value, turn, self.tol).map(Arc::new)
            })
            .ok_or(NoLines::NoValue)
    }

    /// **`profile`'s value in the run landed**, while that run has it as
    /// the committed document does.
    ///
    /// # Errors
    ///
    /// [`NoLines`]: it has it otherwise, still owes its result, or has no
    /// value of it.
    pub(crate) fn profile_as_it_stands(
        &self,
        profile: RecipeNodeId,
    ) -> Result<&pncad::document::NodeValue<f64>, NoLines> {
        let Some(run) = self.derived.landed.as_ref() else {
            return Err(NoLines::Waits(Waits::Run));
        };
        let (doc, evaluation) = run.pair();
        if !self.landed_as_drawn(doc, profile) {
            return Err(NoLines::Waits(Waits::Run));
        }
        if let Some(waits) = run.waits_for(profile) {
            return Err(NoLines::Waits(waits));
        }
        valued(doc, evaluation, profile)
    }

    /// **Whether `landed`, the document of the run landed, draws `profile`
    /// as the committed one does** ([`crate::axispick::same_drawing`]). The
    /// run of the committed document does; of another it is asked once, and
    /// kept: a many-sided profile is long to compare, and a panel asks
    /// every frame.
    fn landed_as_drawn(&self, landed: &Doc<ProfileProgram>, profile: RecipeNodeId) -> bool {
        let of = self.landed_generation();
        of == Some(self.standing)
            || self.drawn_alike.get_or((self.standing, of, profile), || {
                crate::axispick::same_drawing(landed, self.committed_doc(), profile)
            })
    }

    /// **Why an act that reads `profile`'s value cannot be pressed now**:
    /// the run landed has it as the document does and it has no value, or
    /// the act waits for the run. `None` where the run has its value, and
    /// where the profile can be worked out in the frame
    /// ([`Self::read_profile`]). One that is drawn on a body, or traces
    /// one, waits for the run, since the body can take any time.
    pub(crate) fn profile_unread(&self, profile: RecipeNodeId) -> Option<NoLines> {
        let waits = match self.profile_as_it_stands(profile) {
            Ok(_) => return None,
            Err(NoLines::Waits(waits)) => waits,
            Err(none) => return Some(none),
        };
        let doc = self.committed_doc();
        let (mut seen, mut next) = (std::collections::BTreeSet::new(), vec![profile]);
        while let Some(node) = next.pop() {
            let is_profile = matches!(doc.node(node), Some(Node::Profile(_)));
            if !is_profile && doc.outputs(node).into_iter().any(|var| doc.holds_body(var)) {
                return Some(NoLines::Waits(waits));
            }
            if seen.insert(node) {
                next.extend(doc.upstream(node));
            }
        }
        None
    }

    /// **What `read` says of `profile`'s value in the committed
    /// document**: the run's, where it has the profile as the document
    /// does, and else that of the profile worked out here, alone. For a
    /// press, and not for each frame.
    ///
    /// # Errors
    ///
    /// What it waits for ([`Self::profile_unread`]), or that the profile
    /// has no value.
    pub(crate) fn read_profile<T>(
        &self,
        profile: RecipeNodeId,
        read: impl FnOnce(&pncad::document::NodeValue<f64>) -> T,
    ) -> Result<T, NoLines> {
        if let Ok(value) = self.profile_as_it_stands(profile) {
            return Ok(read(value));
        }
        if let Some(none) = self.profile_unread(profile) {
            return Err(none);
        }
        let doc = self.committed_doc();
        let run = (self.read_run(doc, None, &[profile])).map_err(|_| NoLines::NoValue)?;
        valued(doc, &run, profile).map(read)
    }

    /// **What moves with `profile` put on another frame or taken off
    /// one** ([`crate::combine::moved_with`]) in the committed document,
    /// read once per generation and profile and kept
    /// (`DocSession::moved`).
    pub fn moved_with(&self, profile: RecipeNodeId) -> Vec<RecipeNodeId> {
        self.moved.get_or(self.generation, &profile, || {
            crate::combine::moved_with(self.committed_doc(), profile)
        })
    }

    /// **The re-point button of `source` onto `onto`**
    /// ([`crate::frame::repoint_button`]) of the committed document, read
    /// once per moment, source and body and kept
    /// (`DocSession::repoints`).
    pub fn repoint_button(
        &self,
        source: VarId,
        onto: Option<RecipeNodeId>,
    ) -> Option<crate::frame::RepointButton> {
        self.repoints.get_or(self.moment(), &(source, onto), || {
            crate::frame::repoint_button(self.committed_doc(), source, onto, self.tol)
        })
    }

    /// **What a gap and a distance read over the two faces `tool`
    /// holds**, off the run landed ([`combine::PairRead`]): what greys the
    /// assertion form's choices and withholds its commit
    /// ([`combine::AssertionTool::unmeasured`]).
    pub fn pair_reads(&self, tool: &combine::AssertionTool) -> combine::PairReads {
        let doc = self.committed_doc();
        let Some(pair) = tool.faces(doc) else {
            return combine::PairReads::Unasked;
        };
        let eval = match self.run_for(nodes_of(doc, &pair)) {
            Ok((_, eval)) => eval,
            Err(waits) => return combine::PairReads::Waits(waits),
        };
        self.pair_read(eval, &pair)
            .map_or(combine::PairReads::Unasked, combine::PairReads::Read)
    }

    /// What the measures of `pair` read in `eval`, the run landed: asked
    /// once per moment and pair and kept (`DocSession::pairs`), whoever
    /// asks.
    fn pair_read(
        &self,
        eval: &Evaluation<f64>,
        pair: &combine::FacePair,
    ) -> Option<combine::PairRead> {
        self.pairs.get_or(self.moment(), pair, || {
            combine::PairRead::of(self.committed_doc(), eval, pair, self.tol)
        })
    }

    /// **What a requirement or a measure is told where its negative gap is
    /// read** ([`combine::LOOK_AWAY`]): `node` a gap's measure, or a
    /// broken requirement of one, over two faces that look away from each
    /// other. The tool's own answer over the same two faces
    /// ([`Self::pair_reads`]). `None` for any other node, and while the
    /// run landed is of an earlier document.
    pub fn gap_note(&self, node: RecipeNodeId) -> Option<&'static str> {
        let doc = self.committed_doc();
        let (_, eval) = self.run_for([node]).ok()?;
        let measure = match doc.node(node)? {
            Node::Measure { .. } => node,
            Node::Assertion(pncad::document::Claim::Value { value, .. }) => {
                let pncad::document::ValuePayload::Assertion(verdict) = &eval.value(node)?.payload
                else {
                    return None;
                };
                if verdict.holds() != Some(false) {
                    return None;
                }
                doc.defined_by(*value)?.0
            }
            _ => return None,
        };
        let Some(Node::Measure {
            primitive: pncad::document::MeasurePrimitive::Gap { outer, inner },
        }) = doc.node(measure)
        else {
            return None;
        };
        let pair = read_faces(doc, eval, measure, [*outer, *inner])?;
        combine::PairReads::Read(self.pair_read(eval, &pair)?).note(combine::AssertionMeasure::Gap)
    }

    /// The generation of the result currently on screen — what a
    /// consumer derived from the evaluation (the scene) compares
    /// against to know whether its own copy is current.
    pub fn landed_generation(&self) -> Option<Generation> {
        Some(self.derived.landed.as_ref()?.generation)
    }

    /// Whether the result on screen answers a document the session has
    /// already moved past — what the busy indicator reads. A VALUE the
    /// chrome consumes, not a spinner the seam draws.
    ///
    /// Defined against the SESSION's own two generations rather than
    /// by asking the seam whether it has work: those agree whenever
    /// the seam is the only source of results, and where they differ
    /// this is the honest one. "Am I showing the current document" is
    /// the question a busy indicator answers.
    pub fn busy(&self) -> bool {
        !(self.derived.landed.as_ref())
            .is_some_and(|run| run.generation == self.generation && run.is_whole())
    }

    /// **Say of `nodes` that they are being worked out**, or what they wait
    /// for, where the run shown has no result for them yet. Any other such
    /// node says what it said before: the caller has the clock, and a mark
    /// of a wait that is over at once would only blink.
    pub fn mark_awaited(&mut self, nodes: std::collections::BTreeSet<RecipeNodeId>) {
        self.awaited = nodes;
    }

    /// **Show the run of the shown document as far as it has got**, before
    /// it is whole.
    ///
    /// `last` is what the window drew last of each node, which stands in
    /// the place of a node that the run has no result for yet while the
    /// run goes on; `None` shows whole runs alone.
    pub fn show_part_way(&mut self, last: Option<crate::pickindex::LastDrawn>) {
        self.shows_part_way = last;
    }

    /// Whether the seam actually has work outstanding.
    ///
    /// [`DocSession::busy`] asks "is the picture older than the
    /// document"; this asks "is anyone doing something about it". They
    /// agree except in one state, and that state is the whole reason
    /// this exists: after a Cancel the picture is older and **nothing
    /// is running**, so a chrome that only read `busy` would show a
    /// spinner over an idle seam forever. `busy() && !running()` is
    /// "canceled, showing an older result" — what
    /// [`SessionOp::Reevaluate`] recovers from.
    pub fn running(&self) -> bool {
        self.eval.busy()
    }

    /// Whether the picture is of the newest document, and that one's run is
    /// not whole: what is said of a run that stopped on the way.
    pub(crate) fn shows_newest_in_part(&self) -> bool {
        self.busy() && self.landed_generation() == Some(self.generation)
    }

    /// The two reads above as [`Outstanding`] — the one value a
    /// consumer of "is there work outstanding" is given, read here by
    /// NAME rather than paired into an argument list.
    ///
    /// `!busy() && running()` reaches the first arm and reads as
    /// [`Outstanding::Current`], because the picture is what the
    /// chrome describes. **That combination is unreachable through
    /// both shipped seams, by two mechanisms and not by the shape of
    /// this function**: [`DocSession::request_eval`] bumps the
    /// generation on EVERY submit, so `!busy()` means the newest
    /// generation submitted is the one that landed; and both seams
    /// answer [`EvalService::busy`] for the run submitted last alone, so
    /// that one's landing leaves neither busy, though a run that it
    /// replaced may still be finishing an operation.
    /// The second is a property of the two implementations rather than
    /// of [`EvalService`], which is why the arm is executed by a row
    /// holding a seam that reports work anyway
    /// (`tests/eval_seam.rs`) instead of being left to the comment.
    pub fn outstanding(&self) -> Outstanding {
        if !self.busy() {
            Outstanding::Current
        } else if self.running() {
            if self.told_to_stop {
                Outstanding::Canceling
            } else {
                Outstanding::Evaluating
            }
        } else if let Some(out) = self.exhausted {
            Outstanding::Exhausted(out)
        } else {
            Outstanding::Canceled
        }
    }

    /// **The pair every node's row is read over**: the landed run's
    /// document and the run, or the shown document and no run while
    /// nothing has landed, which renders every row `Unevaluated`.
    ///
    /// **The landed PAIR, not the shown document against the landed
    /// evaluation.** A row's status is a statement about what a run
    /// said about a node, so reading it off a document that run never
    /// saw describes a run that never happened — the defect
    /// `landed_pair` exists to make unreachable. While a run is
    /// outstanding the rows therefore read the picture's document,
    /// which is what the viewport shows too. The part files are
    /// [`Self::part_files`], unscanned while nothing has landed.
    fn rows_pair(&self) -> (&Doc<ProfileProgram>, Option<&LandedRun>) {
        match &self.derived.landed {
            Some(run) => (&*run.doc, Some(run)),
            None => (self.doc(), None),
        }
    }

    /// **Every node's row for the shown document**, in evaluation
    /// order, the spaces it schedules nowhere after: the rows the
    /// recipe graph's boxes wear ([`Self::recipe_graph`]).
    pub fn node_rows(&self) -> Vec<NodeRow> {
        let (doc, run) = self.rows_pair();
        let evaluation = run.map(|run| &*run.evaluation);
        let mut rows = nodes::rows(doc, evaluation, self.part_files());
        self.dress(run, rows.iter_mut());
        rows
    }

    /// **One node's row** ([`Self::node_rows`]'s for `id`), built alone:
    /// what the node's status in Properties reads each frame. `None`
    /// for a node the rows' document does not hold, and for the world.
    pub fn node_row(&self, id: RecipeNodeId) -> Option<NodeRow> {
        let (doc, run) = self.rows_pair();
        let node = doc.node(id).filter(|node| nodes::has_row(node))?;
        let evaluation = run.map(|run| &*run.evaluation);
        let mut row = nodes::row(
            doc,
            doc.read_index(),
            id,
            node,
            evaluation,
            self.part_files(),
        );
        self.dress(run, std::iter::once(&mut row));
        Some(row)
    }

    /// **Each failed node's row, built once for the frame**: the rows
    /// drawn `Failed` ([`nodes::failed_rows`]) of the landed run, in the
    /// rows' order, each with its offers. What the viewport's callouts,
    /// the status section and the fields a failure's leads open all
    /// read, so one failure is said from one row.
    pub fn failed_rows(&self) -> Vec<(RecipeNodeId, NodeRow)> {
        let Some(run) = &self.derived.landed else {
            return Vec::new();
        };
        // One that had failed, and has no result yet, is still said to have
        // until it is said to be worked out again.
        let before = (run.owes().filter(|id| !self.awaited.contains(id))).filter(|id| {
            (run.before.get(id)).is_some_and(|row| {
                // failure-read: admitted — asks which rows are failed ones, and says no word
                matches!(row.status, crate::nodes::RowStatus::Failed { .. })
            })
        });
        nodes::failed_rows(&run.doc, &run.evaluation)
            .into_iter()
            .chain(before)
            .filter_map(|id| Some((id, self.node_row(id)?)))
            .collect()
    }

    /// **Each requirement's row that has an answer or is owed one**
    /// ([`NodeRow::requirement`]), in document order, by the door every
    /// row is built through ([`Self::node_rows`]): what the toolbar's
    /// `checks:` badge counts, the Checks window lists and the picture
    /// marks. Empty before a run lands.
    pub fn requirement_rows(&self) -> Vec<(RecipeNodeId, NodeRow)> {
        (self.derived.landed.as_ref())
            .map(|run| self.requirement_rows_of(run))
            .unwrap_or_default()
    }

    /// [`Self::requirement_rows`], of `run`, which may be one the landed
    /// run replaced: such a row has no acts.
    pub fn requirement_rows_of(&self, run: &LandedRun) -> Vec<(RecipeNodeId, NodeRow)> {
        let mut held = run
            .doc
            .ids()
            .into_iter()
            .filter_map(|id| Some((id, run.doc.node(id)?)))
            .filter(|(_, node)| matches!(node, Node::Assertion(_)))
            .peekable();
        if held.peek().is_none() {
            return Vec::new();
        }
        let index = run.doc.read_index();
        let mut rows: Vec<(RecipeNodeId, NodeRow)> = held
            .map(|(id, node)| {
                let row = nodes::row(
                    &run.doc,
                    index,
                    id,
                    node,
                    Some(&run.evaluation),
                    self.part_files(),
                );
                (id, row)
            })
            .collect();
        self.dress(Some(run), rows.iter_mut().map(|(_, row)| row));
        rows.retain(|(_, row)| row.requirement().is_some());
        rows
    }

    /// **What each broken requirement among `rows` is about, for the
    /// picture to mark** ([`crate::marks::site`]): the faces its answer
    /// names (the pair too close together, the two faces that cross),
    /// and the faces, edges and vertices it was asked of. One asked of
    /// whole bodies whose answer names no face, as a count of solids,
    /// names the body.
    pub fn broken_sites(&self, rows: &[(RecipeNodeId, NodeRow)]) -> Vec<crate::marks::BrokenSite> {
        (self.derived.landed.as_ref())
            .map(|run| Self::broken_sites_of(run, rows))
            .unwrap_or_default()
    }

    /// [`Self::broken_sites`], of `run`, whose the rows are.
    pub fn broken_sites_of(
        run: &LandedRun,
        rows: &[(RecipeNodeId, NodeRow)],
    ) -> Vec<crate::marks::BrokenSite> {
        use crate::marks::{BrokenSite, SiteEntity};
        let eval = &*run.evaluation;
        let named = |(at, key)| {
            let (read, _, name) = face_named(eval, at, key)?;
            Some(SiteEntity {
                output: eval.read_port(read),
                name: Some(name),
            })
        };
        let asked = |var: VarId| match run.doc.selection(var) {
            Some(select) => select
                .names
                .iter()
                .map(|name| SiteEntity {
                    output: eval.read_port(select.body.read),
                    name: Some(name.clone()),
                })
                .collect(),
            None => vec![SiteEntity {
                output: eval.read_port(var),
                name: None,
            }],
        };
        rows.iter()
            .filter(|(_, row)| {
                row.requirement()
                    .is_some_and(|held| held.judged() == nodes::Judged::Broken)
            })
            .map(|(id, row)| {
                let mut entities: Vec<SiteEntity> = match &row.readout {
                    Some(nodes::Readout::Clearance(cleared)) => {
                        cleared.faces().into_iter().filter_map(named).collect()
                    }
                    Some(nodes::Readout::Mould(moulded)) => {
                        // On the body the claim is of, as its faces are
                        // named there.
                        let output = nodes::moulded_body(&run.doc, *id)
                            .and_then(|body| eval.read_port(body.read));
                        (moulded.faces().iter())
                            .map(|name| SiteEntity {
                                output,
                                name: Some(name.clone()),
                            })
                            .collect()
                    }
                    _ => Vec::new(),
                };
                for entity in nodes::asked_of(&run.doc, *id).into_iter().flat_map(asked) {
                    if !entities.contains(&entity) {
                        entities.push(entity);
                    }
                }
                // A body is named only where no part of one is.
                if entities.iter().any(|entity| entity.name.is_some()) {
                    entities.retain(|entity| entity.name.is_some());
                }
                BrokenSite {
                    requirement: *id,
                    entities,
                }
            })
            .collect()
    }

    /// **The recipe graph of the shown document** ([`RecipeGraph`]),
    /// each box wearing its node's row ([`Self::node_rows`]).
    pub fn recipe_graph(&self) -> RecipeGraph {
        self.recipe_graph_sharing(&[])
    }

    /// [`Self::recipe_graph`], each node among `built` wearing the row
    /// the frame already built and dressed for it ([`Self::failed_rows`]),
    /// as it is: the rest are the kept graph's ([`Self::undressed_graph`]),
    /// dressed here.
    pub fn recipe_graph_sharing(&self, built: &[(RecipeNodeId, NodeRow)]) -> RecipeGraph {
        let (_, run) = self.rows_pair();
        let mut graph = self.undressed_graph().wearing(built);
        let shared = |row: &NodeRow| built.iter().any(|(id, _)| *id == row.id);
        self.dress(run, graph.rows_mut().filter(|row| !shared(row)));
        graph
    }

    /// [`Self::recipe_graph`], its rows not dressed: built once for what
    /// they are read of ([`RowsOf`]) and the names of the part files.
    fn undressed_graph(&self) -> RecipeGraph {
        let (doc, run) = self.rows_pair();
        let of = run.map_or(RowsOf::Shown(self.generation), |run| {
            RowsOf::Run(run.state().0)
        });
        self.graph.get_or((of, self.part_files().clone()), || {
            RecipeGraph::of(doc, run.map(|run| &*run.evaluation), self.part_files())
        })
    }

    /// **The document [`Self::recipe_graph`] is drawn from**: the landed
    /// run's, or the shown document while nothing has landed. What the
    /// graph reads of a document beside its boxes (a variable's readers)
    /// is read here, so it agrees with the arrows drawn.
    pub fn graph_doc(&self) -> &Doc<ProfileProgram> {
        self.derived
            .landed
            .as_ref()
            .map_or_else(|| self.doc(), |run| &run.doc)
    }

    /// **What a landed run's rows read beside the evaluation**: a
    /// clearance's certified answer, the acts a row offers and an
    /// instance's standing. Nothing while no run has landed.
    fn dress<'r>(&self, run: Option<&LandedRun>, rows: impl Iterator<Item = &'r mut NodeRow>) {
        let Some(run) = run else {
            return;
        };
        let mut rows: Vec<&mut NodeRow> = rows.collect();
        for row in &mut rows {
            let Some(owed) = run.owed(row.id) else {
                continue;
            };
            if self.awaited.contains(&row.id) {
                row.status = crate::nodes::RowStatus::Underway {
                    owed,
                    said: nodes::owed_said(&run.doc, owed),
                };
                // A requirement is still one, and pending.
                row.readout =
                    (run.before.get(&row.id)).and_then(|before| before.readout.clone()?.pending());
            } else if let Some(before) = run.before.get(&row.id) {
                row.status = before.status.clone();
                row.repair_at = before.repair_at.clone();
                row.readout = before.readout.clone();
            }
        }
        // A clearance row reads what the certifying scalar said
        // ([`LandedRun::certified`]).
        for row in &mut rows {
            // One this run has not got to says what it said before.
            if run.owed(row.id).is_none() {
                run.answer(row);
            }
        }
        // An offer acts on the COMMITTED document, so it is read
        // only off a run of that document: one read off an older
        // run could be the edit that run is still answering.
        // Words answer the failure, not the document, so they are
        // read off any run.
        //
        // A reference's standing is the same: it says what the
        // read holds against the run's document, read off any
        // run, and what it offers is read only off a current one.
        let current =
            (self.run_so_far()).filter(|_| self.landed_generation() == Some(run.generation));
        for row in &mut rows {
            // Off the failure value the row already holds: one build of it
            // per row per frame.
            // failure-read: admitted — `Current::node` and the rows' offers read the row's failure
            // value and the error's kind for its levers and recourse, which the status draws;
            // `contradicts_the_read` asks whether a part's refusal is the store's
            row.offers = match (&row.status, nodes::own_error(row.id, &run.evaluation)) {
                // failure-read: admitted — `Current::node` and the rows' offers read the row's
                // failure value and the error's kind for its levers and recourse, which the status
                // draws; `contradicts_the_read` asks whether a part's refusal is the store's
                (nodes::RowStatus::Failed { failure, .. }, Some(error)) => {
                    let ran = current.filter(|current| current.node(row.id).is_some());
                    crate::recourse::failure_offers(ran, failure, &error.kind)
                }
                _ => Vec::new(),
            };
            let Some(Node::InstantiatePart { doc_ref, .. }) = run.doc.node(row.id) else {
                continue;
            };
            row.standing = self.instance_standing(run, row.id, doc_ref);
            if let (Some(current), Some(standing)) = (current, row.standing) {
                row.offers.extend(crate::recourse::standing_offers(
                    current, doc_ref.id, standing,
                ));
            }
        }
    }

    /// **The standing of `run`'s instance `id`** in the session's read of
    /// its folder ([`parts::StoreRead::standing`]). An instance that
    /// failed is not drawn from a kept version: its failure says its
    /// part's file is gone, and its standing says nothing.
    fn instance_standing(
        &self,
        run: &LandedRun,
        id: RecipeNodeId,
        doc_ref: &pncad::document::DocRef,
    ) -> Option<parts::Standing> {
        let standing = self.store.standing(doc_ref)?;
        let kept = match standing {
            parts::Standing::Gone | parts::Standing::GoneOrDamaged | parts::Standing::Damaged => {
                run.draws_instance(id)?
            }
            parts::Standing::Current | parts::Standing::Behind => true,
        };
        kept.then_some(standing)
    }

    /// **The parts whose file is not what the landed run draws of them**
    /// ([`parts::PartApart`]), each once, in the order of their first
    /// instances. Off the document's own instances: what a part's
    /// part pins is that part's to accept. Read off any run, as the rows'
    /// standings are, and offered only off a current one.
    #[must_use]
    pub fn parts_apart(&self) -> Vec<parts::PartApart> {
        let Some(run) = self.derived.landed.as_ref() else {
            return Vec::new();
        };
        let current = self.run_so_far();
        let mut found: Vec<(DocumentId, parts::PartApart)> = Vec::new();
        for id in run.doc.ids() {
            let Some(Node::InstantiatePart { doc_ref, .. }) = run.doc.node(id) else {
                continue;
            };
            let Some(standing) = self
                .instance_standing(run, id, doc_ref)
                .filter(|&standing| standing != parts::Standing::Current)
            else {
                continue;
            };
            // Nothing is said of an instance that nothing is known of yet.
            let Some(drawn) = run.draws_instance(id) else {
                continue;
            };
            if let Some((_, part)) = found.iter_mut().find(|(part, _)| *part == doc_ref.id) {
                part.instances.push(id);
                part.drawn |= drawn;
                continue;
            }
            let part = parts::PartApart {
                standing,
                instances: vec![id],
                drawn,
                file: match standing {
                    parts::Standing::Gone | parts::Standing::GoneOrDamaged => None,
                    _ => Some(self.store.files().name(doc_ref.id).to_owned()),
                },
                why: self.store.why_no_head(doc_ref.id),
                offers: current.map_or_else(Vec::new, |current| {
                    crate::recourse::standing_offers(current, doc_ref.id, standing)
                }),
            };
            found.push((doc_ref.id, part));
        }
        found.into_iter().map(|(_, part)| part).collect()
    }

    /// The property rows for the selected node — the node itself, or a
    /// picked face's owning node ([`Selection::node`]); empty for any
    /// other selection.
    ///
    /// **A selection whose referent has vanished offers no rows.**
    /// That is the "disables dependent affordances" half of the
    /// resolution-failure semantics, taken at the source rather than
    /// at each widget: a panel that cannot get rows cannot offer an
    /// edit against a face that is no longer there.
    pub fn slot_rows(&self) -> Vec<props::SlotRow> {
        if !self.standing().live() {
            return Vec::new();
        }
        match self.derived.selection.node(self.doc()) {
            Some(id) => props::slot_rows(self.doc(), id),
            None => Vec::new(),
        }
    }

    /// Settle the landed run's product and checks, where they are in.
    /// [`DocSession::pump`] does it for the run it lands; a reader that
    /// wants the run before that one's calls this first.
    pub fn settle_checks(&mut self) {
        while let Some(done) = self.checker.poll() {
            self.settle(LateAnswer::Checks(done));
        }
    }

    /// Take whatever the seam has finished, discarding results for
    /// documents the session has moved past.
    ///
    /// Returns one entry per result handled, so a caller can assert on
    /// what was discarded rather than infer it.
    pub fn pump(&mut self) -> Vec<Landing> {
        let before = (self.derived.landed.clone(), self.derived.whole.clone());
        let mut landings = Vec::new();
        let mut older = Vec::new();
        while let Some(mut seen) = self.eval.poll() {
            older.append(&mut seen.older);
            landings.push(self.land(seen));
            // A run on its way may have a newer state at once, and that is
            // the next frame's.
            // So is the first state of the run that replaced one.
            if matches!(
                landings.last(),
                Some(Landing::Underway | Landing::Overtaken)
            ) {
                break;
            }
        }
        self.land_part_way();
        landings.extend(older.into_iter().map(|seen| self.land(seen)));
        let stands = match (&before.0, &self.derived.landed) {
            (Some(before), Some(landed)) => Arc::ptr_eq(before, landed),
            (before, landed) => before.is_none() && landed.is_none(),
        };
        if !stands {
            self.retired.let_go(before);
        }
        self.judge_selection();
        // The checks before the door, whose job they hand on.
        self.settle_checks();
        while let Some(done) = self.door.poll() {
            self.settle(LateAnswer::Door(done));
        }
        self.ask_the_door();
        while let Some(done) = self.certifier.poll() {
            self.settle(LateAnswer::Certify(done));
        }
        if let Some(report) = self.ranger.poll() {
            self.take_range(report);
        }
        self.try_acts();
        landings
    }

    /// **Settles an answer the landing owed into it** — its product and
    /// its checks report, the coincidence door's findings into the report
    /// they were split from, the certified clearances into the landing's
    /// rows — and only into that landing: an answer for a landing since replaced, or one the next request
    /// canceled, is dropped, and a second answer for one already settled
    /// is dropped too.
    pub fn settle(&mut self, answer: LateAnswer) {
        let generation = match &answer {
            LateAnswer::Checks(done) => done.generation,
            LateAnswer::Door(done) => done.generation,
            LateAnswer::Certify(done) => done.generation,
        };
        let Some(run) = self
            .derived
            .landed
            .as_mut()
            .filter(|run| run.generation == generation)
            .map(Arc::make_mut)
        else {
            return;
        };
        run.settled += 1;
        match answer {
            LateAnswer::Checks(done) => {
                let Some(ProductRead { body, checks }) = done.read.filter(|_| run.gather.is_none())
                else {
                    return;
                };
                // A refusal of the registry itself leaves no report rather
                // than a clean one — "not checked" is not "checked and
                // fine" — and is kept, so the chrome can say the checks
                // refused rather than that they did not run.
                let (ran, refused) = match checks {
                    Some(Ok(ran)) => (Some(ran), None),
                    Some(Err(refusal)) => (None, Some(refusal)),
                    None => (None, None),
                };
                let (report, door) =
                    ran.map_or((None, None), |(report, door)| (Some(report), door));
                run.gather = Some(Arc::new(body.map(|body| Gathered {
                    at_rest: report.as_ref().map(AtRestBadge::of),
                    body,
                })));
                run.checks = report;
                run.checks_refused = refused.map(Arc::new);
                // **The door runs at rest**: the report reads it pending
                // until its job settles.
                run.door = door;
                self.ask_the_door();
            }
            LateAnswer::Door(done) => {
                if let (Some(report), Ok(findings)) = (run.checks.as_mut(), done.findings)
                    && report.pending.contains(&CheckId::UnprovenCoincidence)
                {
                    report.settle(findings);
                    run.door = None;
                }
            }
            LateAnswer::Certify(done) => {
                if matches!(run.clearances, Clearances::Certifying) {
                    run.clearances = match done.answers {
                        Ok(answers) => Clearances::Settled(answers),
                        Err(pncad::document::Stopped::Exhausted { budget }) => {
                            Clearances::OutOfBudget(pncad::document::sentence!(format_args!(
                                "certifying ran out of the member budget of {budget} listing \
                                 steps before it answered. {}",
                                pncad::document::Recourse(pncad::document::RAISE_THE_MEMBER_BUDGET)
                            )))
                        }
                        // A canceled job was superseded: the request that
                        // canceled it makes this landing stale.
                        Err(pncad::document::Stopped::Canceled) => Clearances::Stopped,
                    };
                }
            }
        }
    }

    /// **Asks the coincidence door for the landed run's rows**, where the
    /// run owes them and no job of the seam is at them.
    ///
    /// Not while a newer run is on its way, which would replace the
    /// answer: a request stops the door ([`Self::request_eval`]), and is
    /// itself cancelled, or runs out of its budget, with the landed run
    /// still on screen and its door still owed.
    fn ask_the_door(&mut self) {
        let Some(run) = self.derived.landed.as_ref() else {
            return;
        };
        if self.running() || self.door_asked == Some(run.generation) {
            return;
        }
        let Some(job) = run.door.clone() else {
            return;
        };
        self.door_asked = Some(run.generation);
        self.door.submit(DoorRequest {
            generation: run.generation,
            doc: Arc::clone(&run.doc),
            job,
            kept: self.kept_proofs.clone(),
        });
    }

    /// Whether the landing's clearance requirements are still being
    /// certified at rest.
    pub fn certifying(&self) -> bool {
        self.certifier.busy()
    }

    /// Whether the landed report's coincidence door is still running
    /// at rest.
    pub fn proving(&self) -> bool {
        self.door.busy()
    }

    /// Decide one result's fate. Public so the staleness rule is
    /// testable without a scheduler.
    ///
    /// **Two filters, and both are refusals to show a wrong picture.**
    /// A result for a superseded request is [`Landing::Stale`]. A
    /// result for the CURRENT request that did not complete is
    /// [`Landing::Canceled`]: a canceled run answers with what it
    /// finished before the token was seen, which is no evaluation of the
    /// document. The last good evaluation
    /// therefore stays, and [`DocSession::busy`] goes on reporting that
    /// the picture is older than the document, which it is.
    ///
    /// A run that is not whole, on its way or stopped, is shown as far as
    /// it got where the session is told to ([`Self::show_part_way`]).
    pub fn land(&mut self, done: crate::evalseam::EvalSeen) -> Landing {
        if done.generation != self.generation {
            return self.land_overtaken(done);
        }
        let shown = |run| OnItsWay {
            generation: done.generation,
            doc: Arc::clone(&done.doc),
            run: Err(run),
        };
        let evaluation = match done.word {
            Word::OnTheWay(run) => {
                self.on_its_way = Some(shown(run));
                return Landing::Underway;
            }
            Word::Last(Ok(evaluation)) => evaluation,
            Word::Last(Err(run)) => {
                let halted = run.halted();
                self.on_its_way = Some(shown(run));
                let (at, held, budget) = match halted {
                    None => unreachable!("a run that owes a node at its end was halted"),
                    Some(Halted::Canceled) => return Landing::Canceled,
                    Some(Halted::Exhausted { at, held, budget }) => (at, held, budget),
                };
                let out = OutOfBudget { at, held, budget };
                self.exhausted = Some(out);
                return Landing::Exhausted(out);
            }
        };
        let doc = done.doc;
        // The run resolved against the folder as it is now, which may be
        // later than the read: where it contradicts the read, the read is
        // stale, and is taken again before anything is read off it.
        if contradicts_the_read(&self.store, &doc, &evaluation) {
            self.reread_store(None);
        }
        // **The picture lands and its checks follow it**: the product is
        // gathered and checked at rest, and until that settles the report
        // reads every check pending ([`DocSession::settle`]).
        self.checker.submit(CheckRequest {
            generation: done.generation,
            doc: Arc::clone(&doc),
            evaluation: Arc::clone(&evaluation),
            tol: self.tol,
            kept: self.kept_proofs.clone(),
        });
        // **A clearance is certified at rest**: at `f64` it reads the
        // third state, so the landing owes the certifying scalar's
        // answer, and until it settles its rows read the answer the
        // landing before had to the same question, or that it is owed
        // ([`LandedRun::certified`]).
        //
        // Its parts are the ones this run read, not the files as they
        // are by then: the answer is about the picture beside it.
        if !states_a_clearance(&doc) {
            self.certifier.forget();
        }
        let landed = self.lands_as(
            (done.generation, &doc, &evaluation),
            Reach::Whole,
            crate::pickindex::LastDrawn::default(),
        );
        if matches!(landed.clearances, Clearances::Certifying) {
            self.certifier.submit(CertifyRequest {
                generation: done.generation,
                doc: Arc::clone(&doc),
                resolver: evaluation.parts_as_read(),
                tol: self.tol,
            });
        }
        self.on_its_way = None;
        self.derived.whole = Some((Arc::clone(&doc), evaluation));
        self.stand(landed);
        // **The second prune** (DI5): whether a free-move gesture's copy
        // still evaluates is asked here, of the evaluation and the
        // document it answers, rather than when the edit committed. A
        // landing of a value gesture's scratch shares the committed
        // graph but not its values, so it prunes on what the graph
        // decides alone (`DisplayState::prune_structural`), and a
        // placement a previewed value refuses — which the user may
        // still cancel — discards nothing committed.
        if let Some(run) = self.derived.landed.as_ref() {
            let eval = run.evaluation.as_ref();
            let standing = &run.standing;
            let report = if *doc == *self.history.doc() {
                self.display.prune(&doc, standing, Some(eval))
            } else {
                self.display.prune_structural(&doc, standing, eval)
            };
            if !report.is_empty() {
                self.landed_withdrawals.push(report);
            }
            if *doc == *self.history.doc()
                && let Some(frames) = self.held_layout.take()
            {
                let dropped = self.display.restore(&doc, standing, &frames);
                if !dropped.is_empty() {
                    self.landed_layout.push(LayoutReport {
                        dropped,
                        ..LayoutReport::default()
                    });
                }
            }
        }
        self.measure_inserts();
        Landing::Landed
    }

    /// Which landing of `generation`'s run the next one is.
    fn next_part(&self, generation: Generation) -> u32 {
        (self.derived.landed.as_ref())
            .filter(|run| run.generation == generation)
            .map_or(0, |run| run.part + 1)
    }

    /// **Where each part just added stands**: the frame of each insert on the
    /// history's path that is not measured yet and whose part the landed run
    /// has got to, in history order, clear of what is drawn and of the frames
    /// measured before it, and never of a space still waiting, which stands
    /// where it will not stay. So a part is where it stays from its first
    /// picture on.
    fn measure_inserts(&mut self) {
        let Some(run) = self.derived.landed.clone() else {
            return;
        };
        if *run.doc != *self.history.doc() {
            return;
        }
        let path = self.history.path();
        let unmeasured: Vec<HistoryId> = (path.iter().copied())
            .filter(|state| {
                (self.inserts.get(state)).is_some_and(|insert| {
                    insert.frame.is_none() && run.doc.var(insert.space).is_some()
                })
            })
            .collect();
        for (at, state) in unmeasured.iter().enumerate() {
            let ignored: std::collections::BTreeSet<VarId> = (unmeasured.iter())
                .enumerate()
                .filter(|&(other, state)| {
                    other != at
                        && (self.inserts.get(state)).is_some_and(|insert| insert.frame.is_none())
                })
                .map(|(_, state)| self.inserts[state].space)
                .collect();
            let Some(insert) = self.inserts.get_mut(state) else {
                continue;
            };
            if run.owed(insert.node).is_some() {
                continue;
            }
            let view = self.display.view(&run.doc, &run.standing);
            let frame = crate::pickindex::clear_of_drawn(
                (&run.doc, &run.evaluation, &run.last),
                &view,
                insert.space,
                &ignored,
                self.tol,
            )
            .unwrap_or(pncad::geom_core::RigidMotion::identity());
            insert.frame = Some(frame);
            self.landed_inserts.push(insert.space);
            if !frame.is_identity_bits() {
                self.display.place_space(insert.space, insert.node, frame);
            }
        }
    }

    /// The last run landed that had each node that `run` has no result for
    /// ([`LandedRun::had`]).
    fn had_before(
        &self,
        generation: Generation,
        run: &pncad::document::Underway<f64>,
    ) -> Arc<std::collections::BTreeMap<RecipeNodeId, Arc<Evaluation<f64>>>> {
        let Some(landed) = &self.derived.landed else {
            return Arc::default();
        };
        // The nodes a run has no result for only get fewer.
        if landed.generation == generation {
            return Arc::clone(&landed.had);
        }
        let had = |id: RecipeNodeId| match landed.owed(id) {
            Some(_) => landed.had.get(&id).cloned(),
            None => (landed.doc.node(id).is_some()).then(|| Arc::clone(&landed.evaluation)),
        };
        of_each_owed(run, had)
    }

    /// **What runs before `run`, `generation`'s, finished of each node that it
    /// has no result for yet**: the newest there is, landed or not, and none
    /// of a document that the person has left ([`Self::forward_from`]).
    fn finished_before(
        &self,
        generation: Generation,
        run: &pncad::document::Underway<f64>,
    ) -> crate::pickindex::Finished {
        let Some(landed) = &self.derived.landed else {
            return Arc::default();
        };
        let finished = |id: RecipeNodeId| {
            let own = (landed.generation < generation && landed.owed(id).is_none())
                .then(|| (landed.generation, &landed.evaluation))
                .filter(|(_, evaluation)| has_a_body(evaluation, id));
            own.map(|(of, evaluation)| (of, Arc::clone(evaluation)))
                .or_else(|| landed.last.finished().get(&id).cloned())
                .filter(|(of, _)| *of >= self.forward_from)
        };
        of_each_owed(run, finished)
    }

    /// **What was said last of each node that `run` has no result for yet**:
    /// by the landed run, or, where that had none either, by the one before.
    fn said_before(
        &self,
        generation: Generation,
        run: &pncad::document::Underway<f64>,
    ) -> Arc<std::collections::BTreeMap<RecipeNodeId, NodeRow>> {
        let Some(landed) = &self.derived.landed else {
            return Arc::default();
        };
        // The nodes a run has no result for only get fewer.
        if landed.generation == generation {
            return Arc::clone(&landed.before);
        }
        let index = landed.doc.read_index();
        let said = |id: RecipeNodeId| {
            if let Some(row) = landed.before.get(&id).filter(|_| landed.owed(id).is_some()) {
                return Some(row.clone());
            }
            let node = landed.doc.node(id).filter(|node| nodes::has_row(node))?;
            let mut row = nodes::row(
                &landed.doc,
                index,
                id,
                node,
                Some(&landed.evaluation),
                self.part_files(),
            );
            landed.answer(&mut row);
            Some(row)
        };
        of_each_owed(run, said)
    }

    /// **What `evaluation` of `doc` lands as**, having got to `reach`, `last`
    /// drawn of the nodes it has no result for: with the verdicts that follow
    /// it still owed, or never to come ([`Reach`]).
    fn lands_as(
        &self,
        (generation, doc, evaluation): (
            Generation,
            &Arc<Doc<ProfileProgram>>,
            &Arc<Evaluation<f64>>,
        ),
        reach: Reach,
        last: crate::pickindex::LastDrawn,
    ) -> LandedRun {
        let clearances = match &reach {
            Reach::Whole if holds_a_clearance(evaluation) => Clearances::Certifying,
            Reach::Whole => Clearances::None,
            _ if !states_a_clearance(doc) => Clearances::None,
            Reach::Stopped(_) => Clearances::NotRun,
            Reach::OnItsWay(_) | Reach::Overtaken(_) | Reach::OvertakenWhole => {
                Clearances::Certifying
            }
        };
        let kept = match (&clearances, &self.derived.landed) {
            (Clearances::None, _) | (_, None) => Vec::new(),
            (_, Some(before)) => before.answers_kept(doc, evaluation),
        };
        let checks = match reach {
            Reach::Stopped(_) => None,
            _ => Some(owed_report(doc)),
        };
        let before = match &reach {
            Reach::OnItsWay(run) | Reach::Overtaken(run) => self.said_before(generation, run),
            Reach::Stopped(_) | Reach::Whole | Reach::OvertakenWhole => Arc::default(),
        };
        LandedRun {
            standing: last.standing(doc, evaluation),
            evaluation: Arc::clone(evaluation),
            doc: Arc::clone(doc),
            generation,
            gather: None,
            checks,
            checks_refused: None,
            names_parts: instantiates_a_part(doc),
            clearances,
            kept,
            door: None,
            settled: 0,
            before,
            had: (reach.run()).map_or_else(Arc::default, |run| self.had_before(generation, run)),
            last,
            part: self.next_part(generation),
            reach,
        }
    }

    /// **Lands the shown document's run as far as it has got**, or what one
    /// that it replaced had finished, where the session shows it so
    /// ([`Self::show_part_way`]).
    ///
    /// Nothing that reads the whole document is asked of it: its product
    /// and its checks are owed until it is whole, and a clearance keeps
    /// the answer that it had to the same question.
    fn land_part_way(&mut self) {
        let Some(last) = self.shows_part_way.clone() else {
            return;
        };
        let Some(OnItsWay {
            generation,
            doc,
            run,
        }) = self.on_its_way.take()
        else {
            return;
        };
        let overtaken = generation != self.generation;
        let (evaluation, reach) = match run {
            // The shown document's own, whole, lands by [`Self::land`].
            Ok(evaluation) => {
                self.derived.whole = Some((Arc::clone(&doc), Arc::clone(&evaluation)));
                (evaluation, Reach::OvertakenWhole)
            }
            Err(run) => {
                let evaluation = Arc::new(run.reads_settled().into_evaluation());
                let reach = match (overtaken, run.halted()) {
                    (true, _) => Reach::Overtaken(run),
                    // One told to stop goes on until the operation it is in
                    // has ended, and lands what that made.
                    (false, _) if self.running() => Reach::OnItsWay(run),
                    (false, None) => Reach::OnItsWay(run),
                    (false, Some(_)) => Reach::Stopped(run),
                };
                (evaluation, reach)
            }
        };
        if overtaken && self.derived.names == Names::Landed {
            // The run named by was of the document shown, and this is not.
            self.derived.names = Names::Abstain;
        }
        let last = match &reach {
            Reach::OnItsWay(run) | Reach::Overtaken(run) => {
                (last.while_it_goes_on()).with_finished(self.finished_before(generation, run))
            }
            // Nothing works out what a stopped run has no result for: its
            // place is its inputs'.
            Reach::Stopped(_) | Reach::Whole | Reach::OvertakenWhole => {
                crate::pickindex::LastDrawn::default()
            }
        };
        let landed = self.lands_as((generation, &doc, &evaluation), reach, last);
        self.stand(landed);
        self.measure_inserts();
    }

    /// **Takes the last word of a run that a later one replaced**: the
    /// operation that the edit found running could not be stopped, and what
    /// it made is the newest body there is of its node. A drag of a body
    /// that takes longer than its steps is drawn by these alone.
    ///
    /// One of a document that the person has left
    /// ([`Self::forward_from`]), or that has a node deleted since, is
    /// [`Landing::Stale`], and so is any where runs are shown whole. One older
    /// than what is landed fills in what that has not got to
    /// ([`Self::fill_in`]).
    fn land_overtaken(&mut self, done: crate::evalseam::EvalSeen) -> Landing {
        let landed = self.landed_generation();
        let Word::Last(run) = done.word else {
            self.retired.let_go(done);
            return Landing::Stale;
        };
        if self.shows_part_way.is_none()
            || done.generation < self.forward_from
            || (done.doc.ids().iter()).any(|&node| self.doc().node(node).is_none())
        {
            self.retired.let_go(run);
            return Landing::Stale;
        }
        if landed.is_some_and(|landed| done.generation < landed) {
            return self.fill_in(done.generation, run);
        }
        self.on_its_way = Some(OnItsWay {
            generation: done.generation,
            doc: done.doc,
            run,
        });
        Landing::Overtaken
    }

    /// **Hands the picture what `run`, older than the landed one, finished of
    /// the nodes which that has no result for yet**, each where nothing newer
    /// is there. The landed run stays the one that is: what acts, and what is
    /// picked, reads no older one.
    fn fill_in(&mut self, generation: Generation, run: crate::evalseam::Ran) -> Landing {
        let Some(landed) = self.derived.landed.clone().filter(|run| run.goes_on()) else {
            self.retired.let_go(run);
            return Landing::Stale;
        };
        let evaluation = match run {
            Ok(evaluation) => evaluation,
            Err(run) => Arc::new(run.reads_settled().into_evaluation()),
        };
        let mut finished = Arc::clone(landed.last.finished());
        let mut news = false;
        for id in landed.owes() {
            let newer = |of: Generation| of >= generation;
            if finished.get(&id).is_some_and(|(of, _)| newer(*of))
                || landed.last.run_of(id).is_some_and(newer)
                || !has_a_body(&evaluation, id)
            {
                continue;
            }
            Arc::make_mut(&mut finished).insert(id, (generation, Arc::clone(&evaluation)));
            news = true;
        }
        self.retired.let_go(evaluation);
        if !news {
            return Landing::Stale;
        }
        let last = landed.last.clone().with_finished(finished);
        let mut fuller = (*landed).clone();
        fuller.standing = last.standing(&landed.doc, &landed.evaluation);
        fuller.last = last;
        fuller.part = self.next_part(landed.generation);
        self.stand(fuller);
        Landing::Overtaken
    }

    /// **What the landings' prunes withdrew** since the last call, in
    /// landing order: a gesture whose copy no longer evaluates. The
    /// chrome reports them as it
    /// reports an operation's [`OpOutcome::withdrawn`].
    pub fn take_landed_withdrawals(&mut self) -> Vec<crate::display::PruneReport> {
        core::mem::take(&mut self.landed_withdrawals)
    }

    /// **The spaces of the parts added since the last call whose picture
    /// has landed**, each where its frame puts it: what the camera then
    /// shows whole.
    ///
    /// One that `drawn` does not draw yet is kept for a later call.
    pub fn take_landed_inserts(&mut self, drawn: impl Fn(VarId) -> bool) -> Vec<VarId> {
        self.landed_inserts
            .extract_if(.., |&mut space| drawn(space))
            .collect()
    }

    /// **The saved frames a landing could not restore**, and nobody has
    /// taken yet: an opened document's layout is restored at the first
    /// landing that answers it ([`DocSession::held_layout`]), which is
    /// no operation, so its drops ride no [`OpOutcome`].
    pub fn take_landed_layout(&mut self) -> Vec<LayoutReport> {
        core::mem::take(&mut self.landed_layout)
    }

    /// Perform one operation.
    ///
    /// **The mid-drag policy is applied here and nowhere else**, as
    /// two tables — one per gesture, because the session has two
    /// independent drags that refuse different sets
    /// ([`SessionOp::permitted_during_free_move`] carries the argument
    /// for why they cannot be one). No arm below carries a guard
    /// against either drag of its own, so the set of operations a drag
    /// refuses is its table and only its table.
    ///
    /// The order is the value gesture first. Both drags can be open at
    /// once, and when both refuse the same operation the value
    /// gesture's refusal is the one shown: it names the drag whose
    /// preview the operation would have landed against, which is the
    /// nearer of the two answers.
    ///
    /// **Rule 1 is the one answer neither table spells**, for either
    /// drag. A begin that arrives under an open gesture is refused by
    /// the gesture's own door — [`g1::Slot::begin`], reached through
    /// [`DocSession::start`] for the value drag and through
    /// [`DisplayState::begin_free_move`] for the probe — with the same
    /// refusal a row here would raise, off the same state. So each
    /// begin is `true` in the table that would otherwise pre-empt it —
    /// [`SessionOp::BeginGesture`] and [`SessionOp::BeginVariableGesture`]
    /// in the value table, [`SessionOp::BeginFreeMove`] in the
    /// free-move one — and the set of operations a drag refuses is its
    /// table plus that one rule, held once for both drags rather than
    /// spelled per gesture and per table.
    pub fn perform(&mut self, op: SessionOp) -> OpOutcome {
        self.perform_with(op, &mut HoldsNothing)
    }

    /// [`Self::perform`], for a caller that holds picks of its own
    /// (`outside`: the chrome's forms and open tool). A takeover the
    /// operation makes reads where their names go too, and they follow
    /// it at the commit, with the session's selection
    /// ([`Self::create`]).
    pub fn perform_with(&mut self, op: SessionOp, outside: &mut dyn Holds) -> OpOutcome {
        let steps = op.replaces_the_document() || matches!(op, SessionOp::Undo | SessionOp::Redo);
        let selects = op.selects_what_it_makes();
        let (stood, replaced) = (self.history.current(), self.derived.selection.clone());
        let mut outcome = self.perform_op(op, None, outside);
        if selects {
            outcome.selects = outcome.made.map(Selection::Node);
        }
        if !steps && self.history.current() != stood {
            self.presses.insert(
                self.history.current(),
                Pressed {
                    replaced,
                    made: outcome.made.filter(|_| selects),
                },
            );
        }
        self.judge_selection();
        // Every document change is an operation, so this is the one
        // place the kept nodes follow the newest document that holds
        // them. A landing changes only the landed run, an earlier
        // version of the shown document.
        self.derived.said = self.derived.said.respoken(self.doc());
        // And the one place an offer closes once its value no longer
        // stands as typed: closed for good, so a value moved away and
        // back is never offered again — an offer is made straight after
        // a typing op and never by any other.
        let doc = self.history.doc();
        self.derived.offer = self.derived.offer.filter(|offer| offer.stands(doc));
        outcome
    }

    /// [`DocSession::perform`]'s operation, before the selection's kept
    /// nodes are spoken again — labelled `labelled` where it is a
    /// [`SessionOp::CreateLabelled`]'s creation.
    ///
    /// **The one dispatch.** A creating op's arm hands its door's
    /// [`Creating`] run, with the label, to [`Self::create`]; the label
    /// reaches no door. The match is exhaustive over [`SessionOp`], and a
    /// creating door answers a [`Creating`] rather than an outcome, so a
    /// creation that bypasses [`Self::create`] does not compile.
    fn perform_op(
        &mut self,
        op: SessionOp,
        mut labelled: Option<Label>,
        outside: &mut dyn Holds,
    ) -> OpOutcome {
        if self.gesture.held().is_some() && !op.permitted_during_value_gesture() {
            return OpOutcome::refused(Refusal::GestureInFlight);
        }
        if self.display.probing().is_some() && !op.permitted_during_free_move() {
            return OpOutcome::refused(Refusal::Display(DisplayFault::FreeMoveInFlight));
        }
        let outcome = match op {
            // select-pick: admitted — `perform`'s arm, shared with `Follow`
            SessionOp::Select(selection) | SessionOp::Follow(selection) => {
                self.derived.said = self.spoken_now(&selection);
                self.derived.selection = selection;
                OpOutcome::default()
            }
            SessionOp::Hover(hover) => {
                self.derived.hover = hover;
                OpOutcome::default()
            }
            SessionOp::DeleteNode { node } => self.delete_node(node),
            SessionOp::SetSlot { node, slot, value } => self.set_slot(node, slot, value),
            SessionOp::ProveRange { target } => self.prove_range(target),
            SessionOp::SetSlotUnit { node, slots, unit } => self.set_slot_unit(node, &slots, unit),
            SessionOp::SetSlotExpression { node, slot, text } => {
                self.set_slot_expression(node, slot, &text)
            }
            SessionOp::NegateSlot { node, slot } => {
                // A node without the slot takes any text to its refusal.
                let text = props::negated_text(self.committed_doc(), node, slot);
                self.set_slot_expression(node, slot, text.as_deref().unwrap_or("0"))
            }
            SessionOp::SetSlotVariable {
                node,
                slot,
                var,
                name,
            } => self.set_slot_variable(node, slot, var, name),
            SessionOp::DeclineOffer { node, slot } => {
                self.close_offer(node, slot);
                OpOutcome::default()
            }
            SessionOp::SetVariable { var, value } => self.set_variable(var, value),
            SessionOp::Recount { recount } => self.recount(&recount),
            SessionOp::SetVariableUnit { var, unit } => self.set_variable_unit(var, unit),
            SessionOp::SetVariableText { var, text } => self.set_variable_text(var, &text),
            SessionOp::DeclareVar { name, value } => self.declare_var(name, value),
            SessionOp::DeclareInto { name, value, entry } => {
                match self.stage_declared_into(&name, value, &entry) {
                    Ok(staged) => self.record_run(staged, None),
                    Err(refusal) => OpOutcome::refused(refusal),
                }
            }
            SessionOp::RenameVar { var, name } => self.commit(DocEdit::RenameVar {
                var: var.into(),
                name,
            }),
            SessionOp::DeleteVar { var } => self.commit(DocEdit::DeleteVar { var: var.into() }),
            SessionOp::BeginGesture { node, slot } => self.begin_gesture(node, slot),
            SessionOp::BeginVariableGesture { var } => self.begin_variable_gesture(var),
            SessionOp::PreviewGesture { node, slot, value } => {
                self.preview_gesture(&ValueGestureName::Slot { node, slot }, value)
            }
            SessionOp::CommitGesture { node, slot } => {
                self.commit_gesture(&ValueGestureName::Slot { node, slot })
            }
            SessionOp::PreviewVariableGesture { var, value } => {
                self.preview_gesture(&ValueGestureName::Variable(var), value)
            }
            SessionOp::CommitVariableGesture { var } => {
                self.commit_gesture(&ValueGestureName::Variable(var))
            }
            SessionOp::CancelGesture => match self.gesture.cancel(gesture_words()) {
                // Only a drag that actually put a scratch document on
                // screen owes a re-submit to take it away again, and
                // whether it did is what the cancel answers — the
                // scratch and the gesture's value are written by one
                // preview.
                Ok(previewed) => {
                    let scratch = self.derived.scratch.take();
                    debug_assert_eq!(
                        previewed,
                        scratch.is_some(),
                        "a cancelled drag's scratch document and its previewed value \
                         are written by one preview and must end together"
                    );
                    if previewed {
                        self.request_eval_back();
                    }
                    OpOutcome::default()
                }
                Err(refusal) => OpOutcome::refused(refusal),
            },
            SessionOp::Undo => self.step(Step::Undo),
            SessionOp::Redo => self.step(Step::Redo),
            SessionOp::CancelEvaluation => {
                self.eval.cancel();
                self.told_to_stop = true;
                OpOutcome::default()
            }
            SessionOp::StopRange => {
                self.ranger.stop();
                OpOutcome::default()
            }
            SessionOp::Reevaluate => {
                self.reread_store(None);
                self.request_eval();
                OpOutcome::default()
            }
            SessionOp::ReadFolder => {
                self.take_store_read(None, parts::Reach::Folder);
                OpOutcome::default()
            }
            SessionOp::Open(path) => self.open(&path),
            SessionOp::Save(path) => {
                let replaces = self.replaces_at(&path);
                self.save(&path, replaces, Missing::Refuse, SaveAct::Save)
            }
            SessionOp::Overwrite(path) => self.save(
                &path,
                Replaces::Overwrite,
                Missing::Refuse,
                SaveAct::Overwrite,
            ),
            SessionOp::SaveAsNewDocument(path) => self.save_as_new_document(&path, Missing::Refuse),
            SessionOp::SaveAnyway(act, path) => match act {
                SaveAct::Save => {
                    let replaces = self.replaces_at(&path);
                    self.save(&path, replaces, Missing::Keep, act)
                }
                SaveAct::Overwrite => self.save(&path, Replaces::Overwrite, Missing::Keep, act),
                SaveAct::NewDocument => self.save_as_new_document(&path, Missing::Keep),
            },
            SessionOp::SetBodyOn { node, on } => {
                match self
                    .display
                    .set_body_on(self.history.doc(), &self.run_standing(), node, on)
                {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::ShowBefore { nodes } => {
                match self.display.set_before(self.history.doc(), nodes) {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::SetSpaceHidden { space, hidden } => {
                match self
                    .display
                    .set_space_hidden(self.history.doc(), space, hidden)
                {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::BeginFreeMove { node } => {
                // `space_evaluation` over the two fields it reads: the
                // display state beside them is borrowed mutably.
                let standing = self.run_standing();
                let eval = space_evaluation(&self.derived, &self.history);
                match self
                    .display
                    .begin_free_move(self.history.doc(), &standing, eval, node)
                {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::PreviewFreeMove { node, frame } => {
                let standing = self.run_standing();
                let eval = space_evaluation(&self.derived, &self.history);
                match self.display.preview_free_move(
                    self.history.doc(),
                    &standing,
                    eval,
                    node,
                    frame,
                    self.tol,
                ) {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::CommitFreeMove { node } => {
                let standing = self.run_standing();
                let eval = space_evaluation(&self.derived, &self.history);
                match self.display.commit_free_move(
                    self.history.doc(),
                    &standing,
                    eval,
                    node,
                    self.tol,
                ) {
                    Ok(()) => OpOutcome::default(),
                    Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
                }
            }
            SessionOp::CancelFreeMove => match self.display.cancel_free_move() {
                Ok(()) => OpOutcome::default(),
                Err(fault) => OpOutcome::refused(Refusal::Display(fault)),
            },
            SessionOp::AddMate {
                placement,
                mate,
                values,
            } => self.add_mate(placement, &mate, values),
            SessionOp::SetBundle {
                placement,
                base,
                target,
                constraints,
            } => self.judged_bundle(placement, &base, target, constraints),
            op @ SessionOp::PlaceAndSetBundle { .. } => self.place_and_set_bundle(&op),
            SessionOp::RemoveConstraint { mate } => self.remove_constraint(mate),
            SessionOp::IntoOwnSpace { placement } => self.own_space(placement),
            SessionOp::NewDocument { name } => self.new_document(&name),
            SessionOp::OpenHanded(file) => self.open_handed(file),
            SessionOp::EditSteps {
                node,
                base,
                loops,
                ids,
            } => self.edit_profile(node, &base, loops, ids),
            op @ (SessionOp::AddProfile { .. }
            | SessionOp::AddPath { .. }
            | SessionOp::AddDatum { .. }
            | SessionOp::DrawOnFace { .. }
            | SessionOp::DrawOnDatum { .. }
            | SessionOp::AddExtrude { .. }
            | SessionOp::AddRevolve { .. }
            | SessionOp::AddTube { .. }
            | SessionOp::AddHollowTube { .. }
            | SessionOp::AddLoft { .. }
            | SessionOp::AddSweep { .. }
            | SessionOp::AddBoolean { .. }
            | SessionOp::AddSplit { .. }
            | SessionOp::AddMirror { .. }
            | SessionOp::EachMember(_)
            | SessionOp::AddAssertion { .. }
            | SessionOp::AssertQuieting { .. }
            | SessionOp::AssertSolids { .. }
            | SessionOp::AssertMould { .. }
            | SessionOp::Place { .. }
            | SessionOp::AddPattern { .. }
            | SessionOp::AddFusedPattern { .. }
            | SessionOp::AddFillet { .. }
            | SessionOp::AddShell { .. }
            | SessionOp::AddDraft { .. }
            | SessionOp::AddChamfer { .. }
            | SessionOp::AddPart { .. }
            | SessionOp::AddInstance { .. }
            | SessionOp::RepointPlacements { .. }) => {
                let inserts = matches!(op, SessionOp::AddInstance { .. });
                // Adding an instance acts on what the folder answers, so
                // the folder is read now, for this part as well, and the
                // instance pins the head that read holds.
                if let SessionOp::AddInstance { id } = op {
                    self.reread_store(Some(id));
                }
                let door = self.creation_door(op);
                let outcome = self.create(labelled.take(), door, outside);
                // An inserted part's space is drawn clear of what is
                // drawn: the frame belongs to this history step, and is
                // measured once its picture lands.
                if let Some(node) = outcome.made.filter(|_| inserts)
                    && let Some(space) = self.committed_doc().node_space(node)
                {
                    self.inserts.insert(
                        self.history.current(),
                        Insert {
                            space,
                            node,
                            frame: None,
                        },
                    );
                }
                outcome
            }
            SessionOp::AcceptPartVersion { id } => self.accept_part_version(id),
            SessionOp::SetLoftMatch { node, matching } => {
                match loft_match_edit(self.committed_doc(), node, matching) {
                    Ok(edit) => self.commit_written(edit),
                    Err(refusal) => OpOutcome::refused(refusal),
                }
            }
            SessionOp::SetBoundShape { node, shape } => {
                self.commit_written(DocEdit::SetBoundShape { node, shape })
            }
            SessionOp::DrawFree { node } => {
                self.commit_written(DocEdit::SetDrawnOn { node, on: None })
            }
            SessionOp::SetOpeningMode { node, mode } => match self.opening_mode_edit(node, mode) {
                Ok(edit) => self.commit_written(edit),
                Err(refusal) => OpOutcome::refused(refusal),
            },
            // The node changed is what the person is at, whatever they
            // picked for it.
            SessionOp::Repick { node, slot, pick } => {
                let mut outcome = self.repick(node, slot, pick);
                if outcome.refusal.is_none() {
                    outcome.selects = Some(Selection::Node(node));
                }
                outcome
            }
            SessionOp::SetLabel { node, label } => {
                self.commit_written(DocEdit::SetLabel { node, label })
            }
            SessionOp::SetProduct { bodies } => self.set_product(bodies),
            op @ (SessionOp::AddToProduct { .. }
            | SessionOp::ProductIntoWorld
            | SessionOp::TakeFromProduct { .. }) => self.product_act_done(&op, outside),
            SessionOp::CreateLabelled { creation, label } => {
                self.perform_op(creation.into_op(), Some(label), outside)
            }
        };
        assert!(
            labelled.is_none(),
            "a labelled op's arm handed its label to no creation's run"
        );
        outcome
    }

    /// **A creating operation's door**: the run it would record, or its
    /// refusal, decided off the session and writing nothing.
    fn creation_door(&self, op: SessionOp) -> Result<Creating, Refusal> {
        match op {
            SessionOp::AddProfile { loops } => self.add_profile(loops),
            SessionOp::AddPath { chain } => Ok(add_path(chain)),
            SessionOp::AddDatum { space, seat } => self.add_datum(space, seat.as_deref()),
            SessionOp::DrawOnFace {
                face,
                traced,
                chains,
            } => self.draw_on_face(&face, &traced, chains),
            SessionOp::DrawOnDatum { datum } => self.draw_on_datum(datum),
            SessionOp::AddExtrude { profile, distance } => self.add_extrude(profile, distance),
            SessionOp::AddRevolve {
                profile,
                axis,
                angle,
            } => self.add_revolve(profile, axis, angle),
            SessionOp::AddTube {
                major_radius,
                window,
                minor_radius,
            } => Ok(add_tube(major_radius, window, minor_radius)),
            SessionOp::AddHollowTube {
                major_radius,
                window,
                minor_radius,
                wall,
            } => Ok(add_hollow_tube(major_radius, window, minor_radius, wall)),
            SessionOp::AddLoft {
                first,
                then,
                matching,
                v_degree,
            } => self.add_loft(first, then, matching, v_degree),
            SessionOp::AddSweep {
                profile,
                path,
                heading,
            } => self.add_sweep(profile, path, heading),
            SessionOp::AddBoolean { spec, relates } => self.add_boolean(spec, &relates),
            SessionOp::AddSplit { target, plane } => self.add_split(target, &plane),
            SessionOp::AddMirror { body, plane } => self.add_mirror(body, &plane),
            SessionOp::EachMember(each) => self.each_member(each),
            SessionOp::AddAssertion { a, b, claim } => self.add_assertion(a, b, claim),
            SessionOp::AssertQuieting { quieting } => {
                assert_quieting(self.committed_doc(), quieting)
            }
            SessionOp::AssertSolids {
                of,
                relation,
                bound,
            } => self.assert_solids(of, relation, bound),
            SessionOp::AssertMould { of, pull, claim } => self.assert_mould(of, &pull, claim),
            SessionOp::Place { body, target, name } => self.place(body, target, name),
            SessionOp::AddPattern { input, count, rule } => {
                self.add_pattern(input, count, rule, PatternOutputChoice::Instances)
            }
            SessionOp::AddFusedPattern { input, count, rule } => {
                self.add_pattern(input, count, rule, PatternOutputChoice::Fused)
            }
            SessionOp::AddFillet {
                target,
                radius,
                selection,
            } => self.add_blend(target, radius, selection, BlendKindChoice::Fillet),
            SessionOp::AddChamfer {
                target,
                distance,
                selection,
            } => self.add_blend(target, distance, selection, BlendKindChoice::Chamfer),
            SessionOp::AddShell {
                target,
                thickness,
                open,
            } => self.add_shell(target, thickness, open),
            SessionOp::AddDraft {
                target,
                walls,
                neutral,
                pull,
                angle,
            } => self.add_draft(target, walls, &neutral, pull, angle),
            SessionOp::AddPart { of, select } => self.add_part(of, select),
            SessionOp::AddInstance { id } => self.add_instance(id),
            SessionOp::RepointPlacements { source, onto } => self.repoint_placements(source, &onto),
            other => unreachable!("only a creating operation reaches its door: {other:?}"),
        }
    }

    /// **The session's read of its folder** ([`parts::StoreRead`]):
    /// replaced, never edited, each time it is taken, so a holder of
    /// this `Arc` can tell a new read from the one it holds.
    pub fn store_read(&self) -> &Arc<parts::StoreRead> {
        &self.store
    }

    /// **The Add part listing, as a value** ([`parts::PartCensus`]):
    /// the session's read of its folder, offered to the committed
    /// document.
    ///
    /// The chooser is a vocabulary and may not name this driver, so
    /// the listing is hoisted to here rather than the rule widened
    /// (`crates/viewer/README.md`, *What a vocabulary reads, it is
    /// handed*).
    #[must_use]
    pub fn part_census(&self) -> parts::PartCensus {
        parts::PartCensus::of(Arc::clone(&self.store), self.committed_doc().id())
    }

    /// **Read the folder again** ([`parts::StoreRead::taken`]), for the
    /// committed document's references and the part `also`.
    fn reread_store(&mut self, also: Option<DocumentId>) {
        self.take_store_read(also, parts::Reach::Referenced);
    }

    /// **Read the folder as far as `reach` says**, for the committed
    /// document's references and the part `also`.
    fn take_store_read(&mut self, also: Option<DocumentId>, reach: parts::Reach) {
        self.store = Arc::new(match self.resolver.as_deref() {
            Some(resolver) => {
                parts::StoreRead::taken(resolver, self.committed_doc(), also, reach, self.tol)
            }
            None => parts::StoreRead::unbacked(self.folders),
        });
    }

    /// **What a pick index is built from** ([`pickcache::IndexInputs`]):
    /// the landed pair, the generation it answered and the ε to
    /// tessellate at — or `None` when nothing has landed, which is the
    /// cache's own "forget everything" case.
    ///
    /// Three of the four are read together for the same reason the
    /// pair is one value: one landing writes them, so a caller cannot
    /// pick up a generation without the run it answers. The fourth,
    /// `tol`, is this session's ε — construction-time, never rewritten
    /// by a landing — and rides along because the build needs it.
    /// The author's shows ride too ([`DisplayState::shown`]): a show
    /// draws a body the default leaves out, so the picture the index
    /// describes is the landing's drawing them.
    ///
    /// `pickcache` is a vocabulary and may not name this driver, so
    /// the read is hoisted rather than the rule widened
    /// (`crates/viewer/README.md`, *What a vocabulary reads, it is
    /// handed*, carries the argument).
    #[must_use]
    pub fn index_inputs(&self) -> Option<pickcache::IndexInputs<'_>> {
        let run = self.derived.landed.as_ref()?;
        Some(
            pickcache::IndexInputs::of(
                run.generation,
                &run.doc,
                &run.evaluation,
                self.tol,
                self.display.picture_shown(),
            )
            .in_part(
                run.part,
                &run.last,
                run.goes_on().then_some(self.forward_from),
            ),
        )
    }

    /// **What the display budget is handed to price `requested` on**,
    /// minted here for [`DocSession::index_inputs`]'s reason: the
    /// generation and the thing it describes leave this type paired,
    /// so nothing above can price one landing's body under another
    /// landing's number.
    ///
    /// The arm is the LANDING's shape, and it is read here because
    /// here is where that shape is known.
    /// [`crate::evalseam::FitSubject::Landed`] hands on the body the
    /// check seam gathered — an `Arc` clone, per
    /// [`DocSession::landed_body`] — so this costs this thread nothing.
    /// **The picture does not wait for the checks**, so while that gather
    /// is not in the fit makes one of its own
    /// ([`crate::evalseam::FitSubject::Ungathered`]).
    ///
    /// `None` before anything lands, for a document that names no
    /// product, and for a landing whose gather REFUSED
    /// ([`DocSession::product_fault`]): the budget prices the gathered
    /// product, and there is none. The index still draws the
    /// copies that have a value, unbudgeted
    /// (`work/vgeom/a-document-with-one-failed-copy-opens-with-no-display-budget.md`).
    pub fn fit_request(
        &self,
        requested: crate::scene::DisplayTolerance,
    ) -> Option<crate::evalseam::FitRequest> {
        let run = self.derived.landed.as_ref()?;
        let subject = match run.gather.as_deref() {
            _ if run.doc.product().is_none() => return None,
            _ if !run.is_whole() => crate::evalseam::FitSubject::PartWay {
                doc: Arc::clone(&run.doc),
                evaluation: Arc::clone(&run.evaluation),
                shown: self.display.shown(),
                last: run.last.clone(),
            },
            Some(Err(_)) => return None,
            Some(Ok(Gathered { body, .. })) => {
                crate::evalseam::FitSubject::Landed(Arc::clone(body))
            }
            None => crate::evalseam::FitSubject::Ungathered {
                doc: Arc::clone(&run.doc),
                evaluation: Arc::clone(&run.evaluation),
            },
        };
        Some(crate::evalseam::FitRequest {
            of: crate::evalseam::FitKey {
                landing: self.landed()?,
                requested,
            },
            subject,
            tol: self.tol,
        })
    }

    /// Insert an instance of the part `id` names, minting its
    /// reference from the session's read of its folder: identity as
    /// asked for, version the head the read holds, so the new instance
    /// and every one already placed are read against one head. The
    /// operation's arm takes that read first, for `id` as well.
    ///
    /// A part whose head the read cannot hold refuses HERE, in the
    /// store's own words as the read kept them ([`parts::StoreRead::pin_of`])
    /// — before a node exists — rather than as an unresolvable instance
    /// the user then has to delete.
    ///
    /// **Identity is checked before the directory**, deliberately: a
    /// document is its own document wherever its file lives, so the
    /// self-instance refusal is the one that survives saving, and
    /// naming the recoverable problem first would send a user off to
    /// save for nothing.
    fn add_instance(&self, id: DocumentId) -> Result<Creating, Refusal> {
        if let Some(refusal) = Refusal::self_instance(self.committed_doc().id(), id) {
            return Err(refusal);
        }
        let pin = self.store.pin_of(id)?;
        // A creation: a space of its own, and the instance into it by
        // the identity bundle.
        Ok(creating(move |run| {
            let space = run.insert(Node::Space)?;
            let Some(&space) = run.doc().outputs(space).first() else {
                unreachable!("a `new_space()` defines its one output")
            };
            run.insert(Node::instantiate_part(
                DocRef { id, pin },
                Operand::Var(space),
                pncad::document::stand().bundle(),
            ))
        }))
    }

    /// Move every reference to the part `id` onto the head its file
    /// holds now, as one action ([`pncad::document::update_references`]),
    /// applied whole. An accept acts on what the folder answers, so the
    /// folder is read first, for `id` as well, and the references move
    /// onto the head that read holds; where it holds none, its refusal
    /// is the answer ([`parts::StoreRead::pin_of`]).
    fn accept_part_version(&mut self, id: DocumentId) -> OpOutcome {
        self.reread_store(Some(id));
        match self.accepted_version(id) {
            Ok(edits) => self.commit_action(edits),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// The edits that move every reference to the part `id` onto the head
    /// the session's read of its folder holds.
    fn accepted_version(&self, id: DocumentId) -> Result<Vec<DocEdit<ProfileProgram>>, Refusal> {
        self.store
            .pin_of(id)
            .and_then(|head| self.moved_onto(id, head))
    }

    /// The edits that move every reference to the part `id` onto `head`.
    fn moved_onto(
        &self,
        id: DocumentId,
        head: ContentPin,
    ) -> Result<Vec<DocEdit<ProfileProgram>>, Refusal> {
        pncad::document::update_references(self.committed_doc(), id, head)
            .map_err(|error| Refusal::from(pncad::workspace::WorkspaceError::Update { error }))
    }

    /// **A number written at a slot**: the slot reads a literal of it,
    /// whatever it read before. A number over an expression replaces the
    /// expression, as the same number typed with its unit as text does
    /// ([`Self::set_slot_expression`]); only a drag over one is refused
    /// ([`Self::begin_gesture`]). The literal is written in the unit its
    /// field showed the number in: the one the slot is written in, else
    /// the working notation's ([`props::rendering_unit`], as a held
    /// field's number is).
    fn set_slot(&mut self, node: RecipeNodeId, slot: SlotId, value: SlotValue) -> OpOutcome {
        let unit = props::rendering_unit(
            props::slot_dimension(self.committed_doc(), node, slot),
            props::slot_unit(self.committed_doc(), node, slot),
            self.notation,
        );
        match props::slot_typed_edit(self.committed_doc(), node, slot, value, unit) {
            Ok(edit) => {
                let outcome = self.commit_written(edit);
                self.offer_after(node, slot, &outcome);
                outcome
            }
            Err(error) => OpOutcome::refused(Refusal::Dimension(error)),
        }
    }

    /// **Open the offer a typed value earns** (D10), once the edit that
    /// typed it has landed: the slot now reads a variable that typing
    /// minted, and [`Self::offered`] answers the variables of equal
    /// value. Text that reads a variable or computes one mints no typed
    /// value and opens nothing; a refused or empty edit leaves the
    /// standing offer as it was.
    fn offer_after(&mut self, node: RecipeNodeId, slot: SlotId, outcome: &OpOutcome) {
        if outcome.refusal.is_some() || outcome.committed.is_empty() {
            return;
        }
        let doc = self.committed_doc();
        self.derived.offer = doc
            .slot(node, slot)
            .filter(|&var| doc.is_typed_value(var))
            .and_then(|var| {
                let typed = props::variable_value(doc, var)?;
                Some(SlotOffer {
                    node,
                    slot,
                    var,
                    typed,
                })
            });
    }

    /// **Accept an offer**: the slot reads `var` — the slot-write
    /// gesture, one undo step. An unnamed `var` is named `name` in the
    /// same step, since a variable two slots share has a name (VR2);
    /// accepted without one, the door refuses it
    /// (`EditError::SharedVarNeedsName`). Only a variable on offer
    /// there ([`Self::offered`]) is accepted, so a stale button can
    /// never join a slot to a variable chosen against a value it no
    /// longer holds; the door checks the kind.
    fn set_slot_variable(
        &mut self,
        node: RecipeNodeId,
        slot: SlotId,
        var: VarId,
        name: Option<VarName>,
    ) -> OpOutcome {
        if !self
            .offered(node, slot)
            .iter()
            .any(|offered| offered.var == var)
        {
            let spoken = self.committed_doc().spoken_var(var);
            return OpOutcome::refused(Refusal::NotOffered(spoken));
        }
        if name.is_some() && self.committed_doc().var_name(var).is_some() {
            let spoken = self.committed_doc().spoken_var(var);
            return OpOutcome::refused(Refusal::OfferIsNamed(spoken));
        }
        let read = props::slot_read_edit(self.committed_doc(), node, slot, var);
        let outcome = match name {
            None => self.commit_written(read),
            Some(name) => self.commit_action(vec![
                DocEdit::RenameVar {
                    var: var.into(),
                    name: Some(name),
                },
                read,
            ]),
        };
        if outcome.refusal.is_none() {
            self.close_offer(node, slot);
        }
        outcome
    }

    /// **Decline an offer**: the slot keeps the variable its typed value
    /// minted, which is what makes it distinct from the ones offered
    /// (D10). It changes no document; declining where nothing is
    /// offered is the same nothing.
    fn close_offer(&mut self, node: RecipeNodeId, slot: SlotId) {
        if self
            .derived
            .offer
            .is_some_and(|offer| offer.node == node && offer.slot == slot)
        {
            self.derived.offer = None;
        }
    }

    /// **Start a `range?` run for `target`**: admit it as the control
    /// did ([`Self::range_refusal`]), stop any run in flight, and hand
    /// the shown document to the range seam under a fresh run. A refused
    /// request changes nothing, the run in flight included: a refusal
    /// is a no-op here as at every door.
    fn prove_range(&mut self, target: RangeTarget) -> OpOutcome {
        let admitted = match self.range_request(&target) {
            Ok(admitted) => admitted,
            Err(refusal) => return OpOutcome::refused(refusal),
        };
        self.range_runs += 1;
        let run = RangeRun(self.range_runs);
        self.derived.range = Some(RangeReading {
            unit: target.unit(self.doc(), self.notation),
            target,
            run,
            state: RangeState::Starting,
        });
        self.ranger.submit(RangeRequest {
            run,
            doc: Arc::clone(self.doc_shared()),
            field: admitted.field,
            seed: admitted.seed,
            resolver: self.run_resolver(),
            tol: self.tol,
        });
        OpOutcome::default()
    }

    /// **What `SessionOp::ProveRange` would answer for `target`, or
    /// `None` where it would start a run** — asked ahead of the click by
    /// the control that pushes the op, so the control greys with the
    /// refusal's own words. The kernel's admission door
    /// (`pncad::analysis::range::admit`) runs no geometry: it reads the
    /// field off the shown document and, where the picture answers that
    /// document, the session's own build of it.
    pub fn range_refusal(&self, target: &RangeTarget) -> Option<Refusal> {
        self.range_request(target).err()
    }

    /// The field and seed a run of `target` searches, admitted.
    fn range_request(&self, target: &RangeTarget) -> Result<AdmittedRange, Refusal> {
        let doc = self.doc();
        let field = target.field();
        let built = self
            .derived
            .landed
            .as_ref()
            .filter(|run| !self.busy() && run.generation == self.generation)
            .map(|run| &*run.evaluation);
        pncad::analysis::RangeSeed::of(doc, &field)
            .and_then(|seed| {
                pncad::analysis::range::admit(doc, &field, seed, built)
                    .map(|_| AdmittedRange { field, seed })
            })
            .map_err(|refusal| Refusal::Range(Box::new(refusal)))
    }

    /// **Takes a range seam's report** into the reading it answers, and
    /// only that one: a report of a run since replaced or dropped is
    /// dropped.
    fn take_range(&mut self, report: RangeReport) {
        if let Some(reading) = self
            .derived
            .range
            .as_mut()
            .filter(|reading| reading.run == report.run)
        {
            reading.state = report.state;
        }
    }

    /// Rewrite a slot literal's display unit — the value stays put.
    ///
    /// No `guard_driven` here, and deliberately: the driven refusal
    /// is a drag's, and this op is not one. What a driven
    /// slot refuses is the narrower `SlotUnitFault::NotALiteral` the
    /// panel model raises — an expression has no authored notation to
    /// change.
    fn set_slot_unit(&mut self, node: RecipeNodeId, slots: &[SlotId], unit: UnitDef) -> OpOutcome {
        let doc = self.committed_doc();
        let edits = slots
            .iter()
            .map(|&slot| props::slot_unit_edit(doc, node, slot, unit))
            .collect();
        match edits {
            Ok(edits) => self.commit_action(edits),
            Err(fault) => OpOutcome::refused(Refusal::SlotUnit(fault)),
        }
    }

    /// **What `SessionOp::SetSlotUnit` would answer for this slot
    /// whatever unit is picked, or `None` where the slot has a written
    /// notation to change** — asked ahead of the pick by the control
    /// that pushes the op.
    ///
    /// It is the unit-free half of the op's own slot admission
    /// ([`props::slot_literal`], which `props::slot_unit_edit` runs
    /// first), so the words it carries are the refusal's own. It is not
    /// everything `perform` can answer: the session-wide gate `perform`
    /// applies before any op (a held value gesture refuses
    /// `SetSlotUnit` with [`Refusal::GestureInFlight`]) is not read
    /// here, and neither is the unit-dependent arm, which the op
    /// answers at the pick.
    pub fn slot_unit_refusal(&self, node: RecipeNodeId, slot: SlotId) -> Option<Refusal> {
        props::slot_literal(self.committed_doc(), node, slot)
            .err()
            .map(Refusal::SlotUnit)
    }

    /// **What `SessionOp::SetBodyOn` would answer for `node`, or
    /// `None` where it would accept** — asked ahead of the click by the
    /// control that pushes the op.
    ///
    /// It is the whole of that op's admission: its door runs
    /// [`crate::display::drawing_check`] against the committed document,
    /// and neither drag's table in `perform` refuses it. The Properties
    /// pane's body section (`ViewerBehavior::display_ui`) is offered
    /// only where this answers `None`, and a node deleted since the last
    /// landing is refused here though the landed rows still draw it.
    pub fn body_toggle_refusal(&self, node: RecipeNodeId) -> Option<Refusal> {
        crate::display::drawing_check(self.committed_doc(), node)
            .err()
            .map(|fault| Refusal::Display(fault.into()))
    }

    fn set_slot_expression(&mut self, node: RecipeNodeId, slot: SlotId, text: &str) -> OpOutcome {
        let dimension = props::slot_dimension(self.committed_doc(), node, slot);
        if let Some(fault) = props::number_fault(dimension, text) {
            return OpOutcome::refused(Refusal::Dimension(fault));
        }
        let expr = match parse_text(self.committed_doc(), text) {
            Ok(expr) => expr,
            Err(refusal) => return OpOutcome::refused(refusal.into()),
        };
        // An entry is taken on a driven slot AND on a literal one, as
        // the number door's is: only a drag over a computation is
        // refused.
        let edit = props::slot_formula_edit(node, slot, expr);
        // **Through the written door**, like every other door that
        // writes a panel field's value. The field's own guard cannot
        // answer for this one: a literal slot that evaluated shows its
        // NUMBER, so the render the echo compares against is the bare
        // `8.0` while the slot's source is `8 mm`, and re-typing the
        // source is no echo of anything. `Self::writes_nothing` asks the question
        // that is actually being asked here — whether the expression
        // offered is the expression standing — and the `unparse` /
        // `parse_formula` round trip preserves both the bits and the
        // display unit, so a source re-typed as itself compares equal.
        let outcome = self.commit_written(edit);
        self.offer_after(node, slot, &outcome);
        outcome
    }

    /// The value door: write a declared variable's value.
    ///
    /// A variable the document does not hold takes the commit path so
    /// the typed refusal comes from the door rather than from here —
    /// `DocEdit::SetVarValue` carries an existing definition forward
    /// and refuses `EditError::UnknownVar` when there is none.
    ///
    /// A count written to an index redefines its count
    /// ([`props::index_count_edit`]).
    fn set_variable(&mut self, var: VarId, value: SlotValue) -> OpOutcome {
        self.commit_written(value_edit(self.committed_doc(), var, value))
    }

    /// The notation door: rewrite a declared variable's display unit,
    /// its value untouched.
    ///
    /// No pre-check, for [`Self::set_variable`]'s reason: every way this
    /// can refuse — a variable the document does not hold, a `Count`,
    /// a unit that does not measure the declared dimension — is refused by
    /// `DocEdit::SetVarUnit` in the door's own words, and a
    /// second opinion here could only agree or disagree.
    fn set_variable_unit(&mut self, var: VarId, unit: UnitDef) -> OpOutcome {
        self.commit_written(props::variable_unit_edit(var, unit))
    }

    /// The text door: a number, and the notation to write it in, from
    /// one piece of typed text — or an expression, which DEFINES the
    /// variable (`DocEdit::DefineVar`), keeping its identity.
    ///
    /// **One parser.** `parse_formula` reads `50 mm` into a literal that
    /// already carries the canonical value and remembers the unit —
    /// the unit's one door is the parser's — so what arrives here is read
    /// off the literal and never scaled again.
    ///
    /// **One action, therefore one undo.** The value and the notation
    /// go through [`Self::commit_action`], which is all-or-nothing: a
    /// unit that does not measure the variable's dimension refuses
    /// the whole action rather than landing a value in a notation the
    /// document would then refuse to save. The notation edit is first
    /// for that reason — the pairing is judged before any value moves.
    ///
    /// **Only the edits that change something are submitted**, and
    /// that is a DIFFERENT rule from the field's own guard. The
    /// field's ([`props::echoed`]) is about the text: a render the
    /// field handed back at itself is not something a person typed.
    /// This one is about the document: an edit that writes what the
    /// declaration already holds is submitted by nobody, so `50 mm`
    /// typed over a variable already declared `50 mm` costs no undo
    /// step even though the text is not the field's render of it. It
    /// is asked over the PAIR, because this door carries a pair —
    /// `0.05 m` over `50 mm` moves the notation and not the value.
    ///
    /// The number door has no such check and needs none: it changes
    /// one fact, and a number that reads back as the one standing
    /// cannot have got past the field's guard as anything but a
    /// deliberate re-type.
    fn set_variable_text(&mut self, var: VarId, text: &str) -> OpOutcome {
        match self.variable_text_edits(var, text) {
            Ok(edits) if edits.is_empty() => OpOutcome::default(),
            Ok(edits) => self.commit_action(edits),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// Why [`SessionOp::SetVariableText`] would refuse `text` at `var`
    /// now: the op's own edits, judged and not recorded.
    pub(crate) fn variable_text_refusal(&self, var: VarId, text: &str) -> Option<Refusal> {
        let edits = match self.variable_text_edits(var, text) {
            Ok(edits) => edits,
            Err(refusal) => return Some(refusal),
        };
        let mut run = Recording::start(self.committed_doc(), self.tol);
        for edit in edits {
            if let Err(error) = run.apply(edit) {
                return Some(Refusal::Edit(Box::new(error)));
            }
        }
        run.finish()
            .err()
            .map(|error| Refusal::Edit(Box::new(error)))
    }

    /// The edits [`Self::set_variable_text`] writes, none where the text
    /// says what the variable holds.
    fn variable_text_edits(
        &self,
        var: VarId,
        text: &str,
    ) -> Result<Vec<DocEdit<ProfileProgram>>, Refusal> {
        let held = self.committed_doc().var(var).map(|held| held.kind());
        if let Some(fault) = held
            .and_then(|kind| kind.dimension())
            .and_then(|dimension| props::number_fault(dimension, text))
        {
            return Err(Refusal::Dimension(fault));
        }
        let expr = parse_text(self.committed_doc(), text)?;
        if let Some(edit) = variable_definition(self.committed_doc(), var, &expr) {
            return Ok(vec![edit]);
        }
        // Constant text is a value, folded as a written quantity is, so
        // `50 mm + 1 mm` writes 51 mm and keeps the variable's identity
        // and distribution. Only a literal carries a notation to write.
        let env = pncad::document::VarEnv::<f64>::default();
        let value = props::evaluated(&expr, expr.dim(), &env).map_err(|source| {
            Refusal::ConstantRefused {
                var: self.committed_doc().spoken_var(var),
                source,
            }
        })?;
        let doc = self.committed_doc();
        let Some(held) = doc.var(var) else {
            // An undeclared variable takes the commit path so the typed
            // refusal comes from the door rather than from here, the
            // way [`Self::set_variable`]'s does.
            return Ok(vec![props::variable_edit(var, value)]);
        };
        let kind = held.kind();
        let defined = held.def().defined().map(pncad::document::Expr::dim);
        let notation = match (value, expr.display_unit()) {
            (SlotValue::Continuous(_), Some(unit)) => Some(props::variable_unit_edit(var, unit)),
            _ => None,
        };
        let written = props::variable_edit(var, value);
        // A value typed over a definition frees the variable first, at
        // its own kind and in its kind's canonical notation, and then
        // writes the value through the same doors a free variable's
        // field does — one action, so a value of another kind refuses
        // in the value door's words and leaves the definition standing.
        if let Some(dim) = defined {
            let freed = match dim {
                Dimension::Count => FreeVar::Count { value: 0 },
                dim => FreeVar::continuous(dim, 0.0),
            };
            let free_again = DocEdit::DefineVar {
                var: var.into(),
                def: pncad::document::VarDecl::Free(freed),
                fresh: Vec::new(),
            };
            return Ok(std::iter::once(free_again)
                .chain(notation)
                .chain([written])
                .collect());
        }
        // **A `Count` gets the VALUE edit and only that.** A count names
        // no notation at all, so the notation half of this door has
        // nothing to say about one, and submitting it anyway answers
        // what the user did — typing a value — in the words of a change
        // nobody asked for ("it has no display unit to change"). The
        // value edit is the act, and refusing it names the right half:
        // a count declared where a continuous value was typed.
        if kind == pncad::document::VarKind::Count {
            return Ok(vec![written]);
        }
        Ok(notation
            .into_iter()
            .chain([written])
            .filter(|edit| !self.writes_nothing(edit))
            .collect())
    }

    /// The create door: one `DeclareVar`. A taken name is the
    /// declare's to refuse (`EditError::VarNameTaken`), and reaches the
    /// caller through [`Refusal::Edit`] in the door's own words.
    fn declare_var(&mut self, name: VarName, value: FreeVar) -> OpOutcome {
        self.commit(DocEdit::DeclareVar {
            name,
            def: pncad::document::VarDecl::Free(value),
        })
    }

    /// **[`SessionOp::DeclareInto`], staged**: the declaration, then the
    /// entry read by the document that holds it. A bundle is judged as
    /// the placement editor's own change is ([`Self::bundle_door`]).
    fn stage_declared_into(
        &self,
        name: &VarName,
        value: FreeVar,
        entry: &NamingEntry,
    ) -> Result<Recorded<ProfileProgram>, Refusal> {
        let doc = self.committed_doc();
        let mut run = Recording::start(doc, self.tol);
        let refused = |error: EditError| Refusal::Edit(Box::new(error));
        // The slot's own value, named: the `name…` door's edit.
        if let NamingEntry::Slot { node, slot, text } = entry
            && let Some(var) = doc.slot(*node, *slot)
            && let Some(dimension) = doc.var(var).and_then(|held| held.kind().dimension())
            && is_the_name(doc, text, (name, dimension))
            && doc.var_name(var).is_none()
            && doc.free(var).is_some()
        {
            run.apply(DocEdit::RenameVar {
                var: var.into(),
                name: Some(name.clone()),
            })
            .map_err(refused)?;
            return run.finish().map_err(refused);
        }
        run.apply(DocEdit::DeclareVar {
            name: name.clone(),
            def: pncad::document::VarDecl::Free(value),
        })
        .map_err(refused)?;
        match entry {
            NamingEntry::Slot { node, slot, text } => {
                let expr = parse_text(run.doc(), text)?;
                run.apply(props::slot_formula_edit(*node, *slot, expr))
                    .map_err(refused)?;
            }
            NamingEntry::Variable { var, text } => {
                let expr = parse_text(run.doc(), text)?;
                let Some(edit) = variable_definition(run.doc(), *var, &expr) else {
                    return Err(Refusal::EntryReadsNoVariable {
                        name: name.clone(),
                        text: text.clone(),
                    });
                };
                run.apply(edit).map_err(refused)?;
            }
            NamingEntry::Bundle {
                placement,
                base,
                target,
                constraints,
            } => {
                self.bundle_fresh(*placement, base)?;
                bundle_run(&mut run, *placement, target, constraints.clone()).map_err(refused)?;
                let prior = self.landed_evaluation();
                self.stood(run.doc(), *placement, prior, &self.trying)?;
            }
        }
        run.finish().map_err(refused)
    }

    /// Whether [`SessionOp::DeclareInto`] would land: the op's own
    /// staging, not recorded.
    pub(crate) fn declares_into(
        &self,
        name: &VarName,
        value: FreeVar,
        entry: &NamingEntry,
    ) -> bool {
        self.stage_declared_into(name, value, entry).is_ok()
    }

    /// The slot door: a drag over a literal slot's number.
    ///
    /// The driven-slot guard is the TARGET check and runs inside
    /// [`Self::start`]'s closure, so it answers only for a gesture
    /// that is actually being opened.
    fn begin_gesture(&mut self, node: RecipeNodeId, slot: SlotId) -> OpOutcome {
        let notation = self.notation;
        self.start(move |doc| {
            guard_driven(doc, node, slot, notation)?;
            Ok(GestureTarget::Slot {
                node,
                slot,
                dimension: props::slot_dimension(doc, node, slot),
                unit: props::slot_unit(doc, node, slot),
            })
        })
    }

    /// The variable door: a drag over a declared variable's value. A
    /// defined one opens too, at its kind, and its first preview is
    /// refused by the value door in its own words
    /// ([`pncad::document::EditError::NotAFreeVar`]).
    fn begin_variable_gesture(&mut self, var: VarId) -> OpOutcome {
        self.start(move |doc| {
            let held = doc.var(var).ok_or(Refusal::NoSuchVariable(var))?;
            // An operation's output is no parameter: the value door
            // refuses it in its words.
            if let Some(refusal) =
                EditError::output_refusal(doc, var, pncad::document::CarryForwardDoor::Value)
            {
                return Err(Refusal::Edit(Box::new(refusal)));
            }
            let Some(dimension) = held.kind().dimension() else {
                unreachable!("a free, defined or index variable reads at a dimension")
            };
            Ok(GestureTarget::Variable { var, dimension })
        })
    }

    /// Open a gesture, refusing one that is already open and
    /// validating `target` only once the slot is known free.
    ///
    /// **Rule 1 is [`g1::Slot::begin`]'s and is spelled nowhere else**
    /// — the same door the probe's begin goes through, with this
    /// gesture's words. `BeginGesture` and `BeginVariableGesture` are
    /// therefore `true` in
    /// [`SessionOp::permitted_during_value_gesture`]: a row there
    /// would refuse the same state with the same
    /// [`Refusal::GestureInFlight`] one layer up, and the door's own
    /// arm would never run.
    ///
    /// `target` is the caller's check — a driven slot, a variable the
    /// document does not declare — and runs inside the slot's closure
    /// rather than ahead of it, so a begin arriving under an open drag
    /// is answered that a drag is still open rather than told about a
    /// field it was never going to open.
    fn start(
        &mut self,
        target: impl FnOnce(&Doc<ProfileProgram>) -> Result<GestureTarget, Refusal>,
    ) -> OpOutcome {
        // The committed document is borrowed beside the slot rather
        // than through `self`: the target's check reads it while the
        // gesture field is being written.
        let history = &self.history;
        match self.gesture.begin(gesture_words(), || {
            Ok(Gesture {
                target: target(history.doc())?,
                base: history.doc().clone(),
            })
        }) {
            Ok(()) => OpOutcome::default(),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// Move the gesture `named` names.
    ///
    /// The replacement and the two refusals are [`g1::Slot::preview`]'s
    /// — held there for both gestures — and what is this door's own is
    /// the edit, the scratch document and the eval request.
    ///
    /// **The name is checked before the value is used**, so a drag on
    /// a field that could not open its own gesture previews nothing
    /// rather than previewing its number into the open gesture's slot.
    /// The refusal is [`Refusal::WrongGesture`] and not
    /// [`Refusal::GestureInFlight`]: the operation IS permitted while
    /// a drag is open (`permitted_during_value_gesture`, which every
    /// driving operation has to be), and what it is not is about this
    /// drag.
    fn preview_gesture(&mut self, named: &ValueGestureName, value: f64) -> OpOutcome {
        let tol = self.tol;
        let previewed = self.gesture.preview(
            gesture_words(),
            |gesture| gesture.target.name() == *named,
            |gesture| {
                let slot_value = gesture.target.value_of(value).map_err(Refusal::Dimension)?;
                let edit = gesture
                    .target
                    .edit(&gesture.base, slot_value)
                    .map_err(Refusal::Dimension)?;
                // Applied to the gesture's BASE, so previews replace
                // one another instead of composing, and the history
                // never sees any of them.
                let applied = apply(&gesture.base, &edit, tol)
                    .map_err(|error| Refusal::Edit(Box::new(error)))?;
                // **The display layer's identity, held rather than
                // argued.** Every display predicate is a function of
                // the node graph, and the free-move probe is admitted
                // against the COMMITTED document while the view and
                // the panel — which run ONE admission test between
                // them, `display::free_move_check` — resolve against
                // this scratch, so the two agree only while a gesture's
                // edits leave the graph alone. This holds the half a
                // check can hold; the other half is that
                // [`GestureTarget::edit`] can produce nothing but
                // `SetParam`, `SetStructuralParam` and
                // `SetVarValue`, none of which removes a node
                // either.
                assert!(
                    applied.record.minted.is_none(),
                    "a value gesture's preview minted a node, which the display \
                     layer's admission tests are not re-run against"
                );
                Ok((slot_value, (edit, applied.doc)))
            },
        );
        match previewed {
            Ok((edit, doc)) => {
                self.derived.scratch = Some(Arc::new(doc));
                self.request_eval();
                OpOutcome {
                    previewed: vec![edit],
                    ..OpOutcome::default()
                }
            }
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// Land the gesture `named` names.
    ///
    /// The no-move rule and the name check are [`g1::Slot::commit`]'s,
    /// held there for both gestures: **the name is checked before the
    /// gesture is taken**, so a refused commit leaves the drag it does
    /// not name open — the release event of one field is not a release
    /// of another, and a gesture that ends here would end with nobody
    /// having let go of it. What is this door's own is what a landed
    /// value becomes: one `DocEdit` on the history, and one undo step.
    fn commit_gesture(&mut self, named: &ValueGestureName) -> OpOutcome {
        let landed = match self
            .gesture
            .commit(gesture_words(), |gesture| gesture.target.name() == *named)
        {
            Ok(landed) => landed,
            Err(refusal) => return OpOutcome::refused(refusal),
        };
        let previewed = self.derived.scratch.take().is_some();
        debug_assert_eq!(
            previewed,
            landed.is_some(),
            "the scratch document and the gesture's value are written by one preview \
             and must end together"
        );
        // A gesture that never moved commits nothing: one undo step
        // per gesture that CHANGED something, none for a click that
        // happened to land on a slider. It also asks for NOTHING —
        // dropping a scratch that was never set leaves the shown
        // document exactly as it was, and a request for a picture we
        // already have spends a generation and flickers the indicator
        // to say so.
        let Some((gesture, value)) = landed else {
            if previewed {
                self.request_eval_back();
            }
            return OpOutcome::default();
        };
        match gesture.target.edit(self.committed_doc(), value) {
            // Back where it began: the scratch document goes, and what
            // the picture showed before it is asked for again.
            Ok(edit) if self.writes_nothing(&edit) => {
                self.request_eval_back();
                OpOutcome::default()
            }
            Ok(edit) => {
                let outcome = self.commit(edit);
                // A refused landing recorded nothing, and the picture is
                // still the scratch document's.
                if outcome.refusal.is_some() {
                    self.request_eval_back();
                }
                outcome
            }
            Err(error) => {
                self.request_eval_back();
                OpOutcome::refused(Refusal::Dimension(error))
            }
        }
    }

    /// Undo or redo, by the direction the op names.
    ///
    /// **The refusal is the MOVE's own answer**, not a pre-check: the
    /// door attempts the step and refuses on the `None` the attempt
    /// returns, so a history whose `can_step` half ever disagreed with
    /// its move half would fail here rather than report a clean
    /// outcome for a step that did not happen. The chrome's
    /// [`Refusal::nothing_to_step`] composes the same refusal VALUE
    /// ahead of the click, because a button has to decide whether to
    /// offer the move; one composition of the words, two readings of
    /// the history, and this one is the one that acts.
    fn step(&mut self, direction: Step) -> OpOutcome {
        let left = self.history.current();
        let pinned = parts::pinned(self.history.doc());
        let moved = match direction {
            Step::Undo => self.history.undo(),
            Step::Redo => self.history.redo(),
        };
        match moved {
            Ok(Some(_)) => {}
            Ok(None) => return OpOutcome::refused(Refusal::NothingToDo { direction }),
            Err(error) => return OpOutcome::refused(error.into()),
        }
        // An insert's frame is its history step's: the undo of the step
        // takes it back, and its redo writes it again.
        let frame_of = |inserts: &std::collections::BTreeMap<HistoryId, Insert>, state| {
            inserts
                .get(&state)
                .and_then(|insert: &Insert| {
                    insert.frame.map(|frame| (insert.space, insert.node, frame))
                })
                .filter(|(_, _, frame)| !frame.is_identity_bits())
        };
        match direction {
            Step::Undo => {
                if let Some((space, _, frame)) = frame_of(&self.inserts, left) {
                    self.display.take_space_frame(space, frame);
                }
            }
            Step::Redo => {
                if let Some((space, node, frame)) = frame_of(&self.inserts, self.history.current())
                {
                    self.display.place_space(space, node, frame);
                }
            }
        }
        // The document moved, so the display state's derived facts
        // (which instances exist; which spaces are shown) may have
        // too — an undo past a re-target does NOT resurrect a
        // discarded frame (the value is gone, not parked), and a redo
        // over one discards the frame of the space it empties.
        let pruned = self
            .display
            .prune(self.history.doc(), &self.run_standing(), None);
        // A part's version that comes back may have moved on in its file,
        // and its build be held still, so that no run asks for it.
        if !parts::pinned(self.history.doc()).is_subset(&pinned) {
            self.reread_store(None);
        }
        self.request_eval_back();
        OpOutcome {
            selects: self.selection_stepped(direction, left),
            ..OpOutcome::from_prune(pruned)
        }
    }

    /// **What a step off `left` leaves selected**, where it moves the
    /// selection: undo takes back the whole press, its selection
    /// included, and redo puts it back.
    ///
    /// An undo that leaves the selection on what the document no longer
    /// holds goes back to what the press replaced; a selection the
    /// document still holds stands. A redo selects what the press made,
    /// unless something has been selected since the last undo or redo.
    fn selection_stepped(&mut self, direction: Step, left: HistoryId) -> Option<Selection> {
        let selection = &self.derived.selection;
        let selects = match direction {
            Step::Undo => self
                .presses
                .get(&left)
                .filter(|_| !selection.held_by(self.history.doc()))
                .map(|press| press.replaced.clone()),
            Step::Redo => self
                .presses
                .get(&self.history.current())
                .filter(|_| self.stepped.as_ref() == Some(selection))
                .and_then(|press| press.made)
                .map(Selection::Node),
        };
        self.stepped = Some(selection.clone());
        selects
    }

    /// **Perform the selection an operation asked for**
    /// ([`OpOutcome::selects`]), whose holder may withhold it instead: the
    /// program's selection, so the next redo does not read it as the
    /// person's.
    pub fn select_as_asked(&mut self, selection: Selection) -> OpOutcome {
        // select-pick: admitted — the selection an operation asked for,
        // performed at once; never fed to a tool
        let outcome = self.perform(SessionOp::Select(selection));
        if outcome.refusal.is_none() {
            self.stepped = Some(self.derived.selection.clone());
        }
        outcome
    }

    /// Refused mid-gesture by BOTH tables
    /// ([`SessionOp::permitted_during_value_gesture`] and
    /// [`SessionOp::permitted_during_free_move`]), shared with
    /// [`SessionOp::NewDocument`]: both doors replace the document a
    /// drag is previewing against and drop the display state whole, and
    /// a gesture silently dissolved under the pointer is the kind of
    /// half-acted state that refusal exists to prevent.
    fn open(&mut self, path: &Path) -> OpOutcome {
        match docio::open(path, self.tol) {
            Ok((history, notice)) => {
                // The directory rule: the resolver is the opened
                // file's own directory, consulted lazily at each
                // resolution (DirResolver's docs carry the posture).
                self.resolver = Some(Arc::new(DirResolver::new(docio::file_dir(path))));
                self.history = history;
                self.backing = Backing::File(path.to_path_buf());
                self.read_head = Some(self.committed_pin());
                self.file_head = self.read_head;
                self.clear_for_new_document();
                self.reread_store(None);
                let layout = self.restore_layout(path);
                self.request_eval();
                OpOutcome {
                    layout,
                    history: notice,
                    ..OpOutcome::default()
                }
            }
            Err(error) => OpOutcome::refused(Refusal::Io(Box::new(error))),
        }
    }

    /// **Whether the file at `path` would open** ([`docio::reads`]).
    ///
    /// # Errors
    ///
    /// The refusal **Open…** answers with.
    pub fn reads(&self, path: &Path) -> Result<(), Refusal> {
        docio::reads(path, self.tol).map_err(|error| Refusal::Io(Box::new(error)))
    }

    /// **The document in a file a browser handed over**
    /// ([`docio::read_handed`]), for [`SessionOp::OpenHanded`].
    ///
    /// # Errors
    ///
    /// As [`docio::read_handed`], as the refusal **Open…** answers with.
    pub fn read_handed(&self, file: &HandedFile) -> Result<HandedDocument, Refusal> {
        docio::read_handed(file, self.tol).map_err(|error| Refusal::Io(Box::new(error)))
    }

    /// [`Self::open`] for a document read from a file a browser handed
    /// over ([`SessionOp::OpenHanded`]): no path, so no resolver, no store
    /// and no layout, as [`Self::new_document`] leaves them.
    fn open_handed(&mut self, file: HandedDocument) -> OpOutcome {
        let HandedDocument { name, doc } = file;
        let history = match History::new(Arc::unwrap_or_clone(doc), self.tol) {
            Ok(history) => history,
            Err(error) => {
                return OpOutcome::refused(Refusal::Io(Box::new(docio::DocIoError::History(
                    Box::new(error),
                ))));
            }
        };
        let (backing, unnamed) = match Refusal::new_document_name(&name) {
            Ok(name) => (Backing::Named(name), None),
            Err(refused) => (
                Backing::Untitled,
                Some(Unnamed {
                    file: name,
                    refused,
                }),
            ),
        };
        self.resolver = None;
        self.store = Arc::new(parts::StoreRead::unbacked(self.folders));
        self.history = history;
        self.backing = backing;
        self.read_head = Some(self.committed_pin());
        self.file_head = self.read_head;
        self.clear_for_new_document();
        self.request_eval();
        OpOutcome {
            unnamed,
            ..OpOutcome::default()
        }
    }

    /// **The text a file of the committed document holds**
    /// ([`docio::text`]), for a build that hands it over
    /// ([`crate::page`]).
    ///
    /// # Errors
    ///
    /// As [`docio::text`], as the refusal a save answers with.
    pub fn document_text(&self) -> Result<String, Refusal> {
        docio::text(self.committed_doc(), self.tol).map_err(Refusal::from)
    }

    /// **The committed document was handed to the browser as a file**
    /// ([`Kept::Handed`]). A page is told only that the browser took the
    /// download, not that the person has it, so this is as much as can be
    /// known of it.
    pub fn handed_over(&mut self) {
        self.handed = Some(self.committed_pin());
    }

    /// **Look at the file and its folder's history as they are on disk
    /// now**, which [`Self::kept`] answers by: another writer, or another
    /// window on the same file, can have saved or edited since. Taken
    /// before what the answer decides, never while a pane draws.
    pub fn look_at_the_file(&mut self) {
        if let Backing::File(path) = &self.backing {
            self.file_head = docio::version_at(path, self.history.id(), self.tol);
            self.history.look(self.file_head);
        }
    }

    /// **What the file holds, against what this session last read or
    /// wrote there** ([`Self::look_at_the_file`]): what a save at it
    /// meets. `None` for a document with no file.
    #[must_use]
    pub fn file_stands(&self) -> Option<FileStands> {
        let path = self.path()?;
        Some(match self.file_head {
            None => FileStands::Unread,
            now if now == self.read_head => FileStands::AsRead,
            Some(_) => FileStands::Moved(HeadChoice::new(path.to_path_buf())),
        })
    }

    /// **Who holds the committed document as it stands**: the file, that
    /// file's folder, where opening the file again would bring it back,
    /// the version last handed to the browser, nobody. Of the file and
    /// the folder as they were last looked at
    /// ([`Self::look_at_the_file`]).
    ///
    /// The committed document alone: work undone and not redone is not
    /// counted, though **Redo** reaches it and replacing the document
    /// takes it away.
    #[must_use]
    pub fn kept(&self) -> Kept {
        let now = self.committed_pin();
        if let Some(head) = self.file_head {
            if head == now {
                return Kept::File;
            }
            if self.history.reopen_reaches(head) {
                return Kept::Folder;
            }
        }
        if self.read_head.is_none() && self.history.current() == self.history.root() {
            return Kept::Untouched;
        }
        if self.handed == Some(now) {
            Kept::Handed
        } else {
            Kept::Nowhere
        }
    }

    /// **Whether the committed document holds changes that go with this
    /// session** ([`Self::kept`]).
    #[must_use]
    pub fn unsaved(&self) -> bool {
        self.kept() == Kept::Nowhere
    }

    /// **Read the opened document's saved layout** ([`layout::read`]),
    /// after [`DocSession::clear_for_new_document`] dropped the outgoing
    /// document's: what it skipped or could not read is answered now, and
    /// its frames are held for the first landing that answers the
    /// document ([`DocSession::held_layout`], [`DisplayState::restore`]).
    /// A layout written for another document restores nothing; no layout
    /// restores nothing and says nothing.
    fn restore_layout(&mut self, path: &Path) -> LayoutReport {
        let document = self.history.doc().id();
        match layout::read(path) {
            Ok(None) => LayoutReport::default(),
            Ok(Some((saved, skipped))) if saved.document != document => LayoutReport {
                skipped,
                fault: Some(LayoutFault::OtherDocument {
                    path: layout::path_of(path),
                    layout: saved.document,
                    document,
                }),
                ..LayoutReport::default()
            },
            Ok(Some((saved, skipped))) => {
                self.held_layout = Some(saved.frames);
                LayoutReport {
                    skipped,
                    ..LayoutReport::default()
                }
            }
            Err(fault) => LayoutReport {
                fault: Some(fault),
                ..LayoutReport::default()
            },
        }
    }

    /// **Keep the committed frames beside the document just saved at
    /// `path`** ([`layout::write`]), under the id it was saved with.
    /// Answers what of that went wrong, which the save itself does not
    /// refuse on: the document is written.
    fn save_layout(&self, path: &Path) -> LayoutReport {
        let saved = Layout {
            document: self.history.doc().id(),
            frames: self
                .display
                .saved_frames(self.history.doc(), &self.run_standing()),
        };
        LayoutReport {
            fault: layout::write(path, &saved).err(),
            ..LayoutReport::default()
        }
    }

    /// **The head a save at `path` replaces** ([`SessionOp::Save`]):
    /// the one the session last read, at its own file however `path`
    /// spells it; whatever is there, at a file the person chose, or
    /// where the session read none.
    fn replaces_at(&self, path: &Path) -> Replaces {
        match self.read_head {
            Some(pin) if self.path().is_some_and(|own| docio::same_file(own, path)) => {
                Replaces::Head(pin)
            }
            _ => Replaces::Overwrite,
        }
    }

    /// The committed document's version, by pin: the one its history
    /// entry was named with, so nothing is serialised again.
    fn committed_pin(&self) -> ContentPin {
        self.history.entry(self.history.current()).pin()
    }

    /// The store the session's references resolve against, as the
    /// source a save into another folder copies pinned versions from;
    /// none where the session has no folder, and the scan's refusal
    /// where its folder does not scan.
    fn version_source(
        &self,
    ) -> Result<Option<pncad::workspace::Workspace>, pncad::workspace::WorkspaceError> {
        self.resolver
            .as_deref()
            .map(DirResolver::workspace)
            .transpose()
    }

    /// **The history a save at `path` under `id` writes before its
    /// head**: the session's nodes kept in their store and its cursor
    /// set, where the file stays in that folder under the same id; every
    /// node copied into the target folder's store under `id` otherwise
    /// (a save into another folder, a session's first save out of its
    /// store in memory, a fork),
    /// taken once the head lands.
    fn history_for(
        &mut self,
        path: &Path,
        id: pncad::document::DocumentId,
    ) -> Result<Option<Rehome>, WorkspaceError> {
        let dir = docio::file_dir(path);
        let home = self.history.folder();
        if id == self.history.id() && home.is_some_and(|root| docio::same_file(root, &dir)) {
            self.history.keep(None)?;
            self.history.set_cursor()?;
            return Ok(None);
        }
        self.history.rehome(id, HistoryArea::open(dir)?).map(Some)
    }

    /// Write the committed document at `path` through that folder's
    /// store ([`docio::save`]), identity kept, replacing the head
    /// `replaces` names, with every version it pins copied in from the
    /// session's folder or its evaluation ([`sources`]), after its
    /// history ([`Self::history_for`]); `act` is the door, which a
    /// refusal offers to repeat saving anyway.
    fn save(
        &mut self,
        path: &Path,
        replaces: Replaces,
        missing: Missing,
        act: SaveAct,
    ) -> OpOutcome {
        let rehome = match self.history_for(path, self.history.id()) {
            Ok(rehome) => rehome,
            Err(error) => return OpOutcome::refused(error.into()),
        };
        let source = self.version_source();
        let held = HeldParts::of(self.memo());
        let from = sources(&source, &held);
        match docio::save(path, self.history.doc(), replaces, &from, missing, self.tol) {
            Ok(_) => {
                if let Some(rehome) = rehome {
                    self.history.rehomed(rehome);
                }
                self.read_head = Some(self.committed_pin());
                self.file_head = self.read_head;
                self.bind_file(path);
                self.reread_store(None);
                OpOutcome {
                    saved: Some(Saved {
                        file: refuse::file_name(path).into_owned(),
                        as_new: false,
                    }),
                    layout: self.save_layout(path),
                    ..OpOutcome::default()
                }
            }
            Err(error) => {
                // What refused it may be the file, changed since.
                self.look_at_the_file();
                OpOutcome::refused(save_refusal(error, source, &held, act, path, self.tol))
            }
        }
    }

    /// The fork (DI4): the committed document under a fresh random
    /// id, written at `path` through that folder's store
    /// ([`docio::save_as_new_document`]) after the history's nodes are
    /// copied there under the new id ([`Self::history_for`]), and then
    /// the whole history re-identified under it. A refused write
    /// leaves the session as it was.
    fn save_as_new_document(&mut self, path: &Path, missing: Missing) -> OpOutcome {
        // The `Err` arm is UNTESTED, as at `new_document`.
        let id = match pncad::workspace::random_document_id() {
            Ok(id) => id,
            Err(error) => return OpOutcome::refused(error.into()),
        };
        let rehome = match self.history_for(path, id) {
            Ok(rehome) => rehome,
            Err(error) => return OpOutcome::refused(error.into()),
        };
        let source = self.version_source();
        let held = HeldParts::of(self.memo());
        let from = sources(&source, &held);
        match docio::save_as_new_document(path, self.history.doc(), id, &from, missing, self.tol) {
            Ok(_) => {
                if let Some(rehome) = rehome {
                    self.history.rehomed(rehome);
                }
                self.read_head = Some(self.committed_pin());
                self.file_head = self.read_head;
                // Every state's document changed under its id.
                self.forget_priced_delete();
                // The landed run is of the old identity, so a run is
                // owed whether or not the folder moved.
                if !self.bind_file(path) {
                    self.request_eval();
                }
                self.reread_store(None);
                OpOutcome {
                    saved: Some(Saved {
                        file: refuse::file_name(path).into_owned(),
                        as_new: true,
                    }),
                    layout: self.save_layout(path),
                    ..OpOutcome::default()
                }
            }
            Err(error) => OpOutcome::refused(save_refusal(
                error,
                source,
                &held,
                SaveAct::NewDocument,
                path,
                self.tol,
            )),
        }
    }

    /// **The session is now backed by `path`.** The directory rule
    /// follows the file: a save into another folder rebinds the
    /// resolver to it and re-evaluates, since a reference that failed
    /// may resolve there (the memo serves the rest), and the name typed
    /// at New… gives way to the file's. Answers whether it rebound.
    fn bind_file(&mut self, path: &Path) -> bool {
        self.backing = Backing::File(path.to_path_buf());
        let dir = docio::file_dir(path);
        let rebinds = self.resolver.as_deref().map(DirResolver::dir) != Some(dir.as_path());
        if rebinds {
            self.resolver = Some(Arc::new(DirResolver::new(dir)));
            self.request_eval();
        }
        rebinds
    }

    /// Replace the session with a fresh empty document under a fresh
    /// random id — the [`SessionOp::NewDocument`] semantics (that arm's
    /// docs say what is cleared). Every refusal — a blank name, a name
    /// that is not one file name, unavailable randomness — comes before
    /// anything is replaced.
    ///
    /// The same two doors as [`DocSession::open`] — a new history and
    /// [`DocSession::clear_for_new_document`] — with the file-shaped
    /// fields going the other way: no path and no resolver, because
    /// nothing backs this document until it is saved — only the name it
    /// was given ([`Backing::Named`]) until then.
    fn new_document(&mut self, name: &str) -> OpOutcome {
        let name = match Refusal::new_document_name(name) {
            Ok(name) => name,
            Err(refusal) => return OpOutcome::refused(refusal),
        };
        // The `Err` arm is UNTESTED, and labelled as such: `getrandom`
        // has no injection seam.
        let id = match pncad::workspace::random_document_id() {
            Ok(id) => id,
            Err(error) => return OpOutcome::refused(error.into()),
        };
        self.history = History::new(Doc::empty(id, self.tol), self.tol)
            .unwrap_or_else(|error| unreachable!("an empty document saves: {error}"));
        self.backing = Backing::Named(name);
        self.resolver = None;
        self.store = Arc::new(parts::StoreRead::unbacked(self.folders));
        self.read_head = None;
        self.file_head = None;
        self.clear_for_new_document();
        self.request_eval();
        OpOutcome::default()
    }

    /// **Drop everything the previous document left behind**, for the
    /// two doors that replace it ([`SessionOp::Open`],
    /// [`SessionOp::NewDocument`]). The history and the file-shaped
    /// fields are the caller's to set; everything else derived from
    /// the old document goes here.
    ///
    /// The landed run answered the PREVIOUS document: left in place it
    /// would render the old model's rows and resolve the new
    /// document's names against it until the first run lands. That is
    /// one instance of the rule, not the rule — hence one value
    /// rebuilt from nothing ([`Derived`]) rather than a field-by-field
    /// walk each door has to remember.
    ///
    /// G3: hide and free-move are display state of a SESSION over a
    /// document, never of the document — a fresh open starts with
    /// none, and an open then restores the frames the document's saved
    /// layout holds ([`DocSession::restore_layout`]); hides and shows
    /// are not kept. It is `clear`ed rather than rebuilt
    /// because its revision counter must not go backwards
    /// ([`Derived`]'s own docs carry that and the other two
    /// exclusions).
    ///
    /// **Nothing is checked here, and that is the point.** Three
    /// things hold on entry and none is this function's to enforce:
    /// **no value gesture is open** and **no free-move gesture is in
    /// flight**, because `perform` refused both doors while either was
    /// (the two tables' guarantee, a different guarantee from the one
    /// below), and `scratch` is already `None`, because a preview never
    /// outlives the gesture that wrote it (`Derived`'s own invariant,
    /// which is what makes clearing it below a no-op rather than half
    /// a dissolved drag). A check placed here could only fire after a
    /// caller had already written `history` and the file-shaped
    /// fields, which is the half-replaced session the refusal exists to
    /// prevent — so the precondition lives at `perform`, where refusing
    /// costs a `Refusal` and nothing has moved yet.
    ///
    /// The free-move half of that is newer than the rest of this walk
    /// and was the one asymmetry in it: the drag was dissolved here,
    /// silently, by the same `display.clear()` below, while the value
    /// drag one field over was protected by a refusal at the door. The
    /// two are the same state under a pointer and now get the same
    /// answer ([`SessionOp::permitted_during_free_move`]).
    fn clear_for_new_document(&mut self) {
        self.handed = None;
        // The reading goes with `Derived`; its run is stopped here too,
        // so no door that replaces the document can leave the outgoing
        // document's search stepping.
        self.ranger.stop();
        self.derived = Derived::none();
        // No run asked for so far is a step towards the incoming document,
        // whose nodes may have the outgoing one's ids.
        self.on_its_way = None;
        self.forward_from = self.generation.next();
        // No undo goes back to the outgoing document. A worker that still
        // proves it holds the old store, which goes with it.
        self.kept_proofs = KeptProofs::default();
        self.display.clear();
        // A landing's report names the outgoing document's nodes, which
        // the incoming one cannot speak (`DisplayState::clear`).
        self.landed_withdrawals.clear();
        self.held_layout = None;
        self.landed_layout.clear();
        self.landed_inserts.clear();
        // History ids are arena positions of the outgoing history.
        self.inserts.clear();
        self.presses.clear();
        self.stepped = None;
        self.trial_bench = None;
        self.forget_priced_delete();
        // A bundle's scratch solve names a placement of the outgoing
        // document, which the incoming one may hold by the same id.
        self.landing = None;
    }

    /// Drop the kept delete rehearsal (`DocSession::priced`).
    fn forget_priced_delete(&mut self) {
        *self
            .priced
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    }

    /// Insert one profile node ([`SessionOp::AddProfile`]), drawn on its
    /// own plane.
    ///
    /// No loop-count or nesting judgment here: every list goes to
    /// `commit`, the one door authored and hand-written programs share;
    /// a degenerate loop or a non-nested pair is the profile's
    /// evaluation's to refuse, in the profile layer's own words. An
    /// empty list is the empty region, and inserts.
    fn add_profile(&self, loops: Vec<LoopEntry<Formula>>) -> Result<Creating, Refusal> {
        Ok(creating(move |run| {
            run.insert(Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            }))
        }))
    }

    /// **An empty profile drawn on `datum`'s frame**
    /// ([`SessionOp::DrawOnDatum`]).
    /// The frame is the datum's one output, read whole, so a node that
    /// is no datum is the insert door's to refuse, by kind.
    fn draw_on_datum(&self, datum: RecipeNodeId) -> Result<Creating, Refusal> {
        Ok(creating(move |run| {
            run.insert(Node::Profile(ProfileProgram {
                loops: Vec::new(),
                ids: Vec::new(),
                on: Some(pncad::document::DrawnOn {
                    frame: Operand::Node(datum),
                    faces: Vec::new(),
                }),
            }))
        }))
    }

    /// **A profile drawn on `face`, tracing `traced`**
    /// ([`SessionOp::DrawOnFace`]): `chains` as the façade checks them
    /// ([`pncad::trace::chain_loops`]), drawn on the face's chart at its
    /// nearest orientation by the kernel's one door
    /// (`Recording::draw_on_face`), each pick read on the body it
    /// landed on ([`picked_body`]), against an evaluation of the
    /// committed document.
    fn draw_on_face(
        &self,
        face: &FaceSelection,
        traced: &[FaceSelection],
        chains: Vec<pncad::trace::Chain>,
    ) -> Result<Creating, Refusal> {
        let doc = self.committed_doc();
        let picked = |face: &FaceSelection| Refusal::PickedMember {
            node: doc.spoken(face.node),
        };
        let (body, name) =
            picked_body(doc, self.picked_in(face.node), face).ok_or_else(|| picked(face))?;
        self.require_read(&body.read, NodeKindWanted::Body)?;
        let faces = traced
            .iter()
            .map(|face| pick_read(doc, self.picked_in(face.node), face).ok_or_else(|| picked(face)))
            .collect::<Result<Vec<_>, _>>()?;
        let loops = pncad::trace::chain_loops(chains).map_err(|e| Refusal::Edit(Box::new(e)))?;
        let opts = self.eval_options();
        Ok(creating(move |run| {
            run.draw_on_face(
                body,
                name,
                loops,
                the_forms_chart(faces),
                (&opts, &pncad::document::CancelToken::new()),
            )
        }))
    }

    /// **`face`'s trace on `on`, for display**
    /// ([`pncad::trace::sketch_trace`]), against the landed evaluation:
    /// on the chart the form's profile on `on` stands on, read by the
    /// door the commit draws through ([`pncad::document::chart_on_face`],
    /// [`the_forms_chart`]), read as that
    /// profile would read it, and sampled across a square the traced
    /// body spans; and the plane that profile stands on
    /// ([`SketchTrace::plane`]). Nothing is written.
    ///
    /// # Errors
    ///
    /// [`SketchTraceFault`].
    pub fn sketch_trace(
        &self,
        on: &FaceSelection,
        face: &FaceSelection,
    ) -> Result<SketchTrace, SketchTraceFault> {
        let (doc, ev) = self.name_run().ok_or(SketchTraceFault::Unevaluated)?;
        let picked = |face: &FaceSelection| {
            SketchTraceFault::Picked(Arc::new(Refusal::PickedMember {
                node: doc.spoken(face.node),
            }))
        };
        let traced = pick_read(doc, Some(ev), face).ok_or_else(|| picked(face))?;
        let (body, name) = picked_body(doc, Some(ev), on).ok_or_else(|| picked(on))?;
        let frame = pncad::document::chart_on_face(
            doc,
            Some(ev),
            body,
            name,
            &the_forms_chart(vec![traced.clone()]),
            self.tol,
        );
        let half = TRACE_WINDOW_MARGIN * body_reach(ev, face.node, face.body).unwrap_or(1.0);
        let marks = pncad::trace::sketch_trace(
            doc,
            ev,
            frame.clone(),
            traced.clone(),
            (pncad::geom_core::Point2::origin(), half),
            SKETCH_TRACE_RAYS,
            self.tol,
        )
        .map_err(|fault| SketchTraceFault::Trace(Arc::new(fault)))?;
        // The plane the points stand on is the form's profile's, so it is
        // read off that profile: inserted as the commit inserts it, with
        // no loop yet, and evaluated with `ev` as its memo.
        let mut probe = Recording::start(doc, self.tol);
        let node = probe
            .insert(Node::Profile(ProfileProgram {
                loops: Vec::new(),
                ids: Vec::new(),
                on: Some(pncad::document::DrawnOn {
                    frame,
                    faces: vec![traced],
                }),
            }))
            .ok();
        let scratch = probe.doc();
        let plane = match node {
            None => None,
            Some(node) => {
                let ev = (self.read_run(scratch, Some(ev), &[node]))
                    .map_err(SketchTraceFault::Stopped)?;
                sketch::drawn_plane(scratch, Some(&ev), node)
                    .map(|plane| (plane, sketch::edited_frame(scratch, node)))
            }
        };
        Ok(SketchTrace { marks, plane })
    }

    /// Write the path editor's program over a committed profile's
    /// ([`SessionOp::EditSteps`], whose doc carries the rules).
    fn edit_profile(
        &mut self,
        node: RecipeNodeId,
        base: &ProfileProgram<Formula>,
        loops: Vec<LoopEntry<Formula>>,
        ids: Vec<Vec<Option<StepId>>>,
    ) -> OpOutcome {
        match set_program_of(self.committed_doc(), node, base, loops, ids) {
            Ok(Some(edit)) => self.commit(edit),
            Ok(None) => OpOutcome::default(),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **What [`SessionOp::EditSteps`] would report, without
    /// committing it** — the edit door's own `Applied::maintenance` for
    /// the one `SetProgram` the op would commit, netted by
    /// [`Recording`] as the commit nets it: every name on a step
    /// the reshaping drops, or on a kept step's piece it stops drawing,
    /// stranded. Empty when the op would write nothing.
    ///
    /// The profile editor asks it before a change lands, as the door's
    /// verdict on the held draft; the op's outcome carries the same
    /// rows after, beside the anonymous variables the rewrite retires,
    /// which this count leaves out unless one carried a tolerance
    /// (`Maintenance::is_silent_retirement`).
    ///
    /// # Errors
    ///
    /// The refusal the op itself would give.
    pub fn edit_profile_report(
        &self,
        node: RecipeNodeId,
        base: &ProfileProgram<Formula>,
        loops: Vec<LoopEntry<Formula>>,
        ids: Vec<Vec<Option<StepId>>>,
    ) -> Result<Vec<Maintenance>, Refusal> {
        let Some(edit) = set_program_of(self.committed_doc(), node, base, loops, ids)? else {
            return Ok(Vec::new());
        };
        let mut run = Recording::start(self.committed_doc(), self.tol);
        let refused = |error| Refusal::Edit(Box::new(error));
        run.apply(edit).map_err(refused)?;
        // What the count says is what the person would lose: a
        // reshaping retires the variables the arguments it rewrote were
        // written in, which is no name and no paint of theirs — unless
        // one carried a tolerance (`Maintenance::is_silent_retirement`).
        Ok(run
            .finish()
            .map_err(refused)?
            .maintenance
            .into_iter()
            .filter(|row| !row.is_silent_retirement())
            .collect())
    }

    /// Insert one extrude of an existing profile
    /// ([`SessionOp::AddExtrude`]).
    fn add_extrude(&self, profile: RecipeNodeId, distance: Formula) -> Result<Creating, Refusal> {
        self.require_kind(profile, NodeKindWanted::Profile)?;
        let node = Node::Extrude {
            profile: profile.into(),
            distance,
            slide: pncad::document::straight(),
        };
        Ok(creating(move |run| run.insert(node)))
    }

    /// Insert one revolve of an existing profile about a line in
    /// its coordinates ([`SessionOp::AddRevolve`]).
    fn add_revolve(
        &self,
        profile: RecipeNodeId,
        axis: pncad::document::Pose2Def<Formula>,
        angle: Formula,
    ) -> Result<Creating, Refusal> {
        self.require_kind(profile, NodeKindWanted::Profile)?;
        let node = Node::Revolve {
            profile: profile.into(),
            axis: axis.into(),
            angle,
        };
        Ok(creating(move |run| run.insert(node)))
    }

    /// Insert one loft through existing profiles ([`SessionOp::AddLoft`]),
    /// each section's kind checked in skin order; the insert door mints
    /// the section ids.
    fn add_loft(
        &self,
        first: RecipeNodeId,
        then: Vec<(RecipeNodeId, Vec<pncad::document::StationMove<Formula>>)>,
        matching: pncad::document::LoftMatch<Formula>,
        v_degree: Formula,
    ) -> Result<Creating, Refusal> {
        self.require_kind(first, NodeKindWanted::Profile)?;
        for (profile, _) in &then {
            self.require_kind(*profile, NodeKindWanted::Profile)?;
        }
        let node = loft_node(first, then, matching, v_degree);
        Ok(creating(move |run| run.insert(node)))
    }

    /// Insert one sweep of an existing profile along an existing path
    /// ([`SessionOp::AddSweep`]).
    fn add_sweep(
        &self,
        profile: RecipeNodeId,
        path: RecipeNodeId,
        heading: Formula,
    ) -> Result<Creating, Refusal> {
        self.require_kind(profile, NodeKindWanted::Profile)?;
        self.require_kind(path, NodeKindWanted::Path)?;
        let node = Node::Sweep {
            section: profile.into(),
            motion: SweepMotion::Path {
                path: path.into(),
                heading,
            },
        };
        Ok(creating(move |run| run.insert(node)))
    }

    /// Insert one boolean of existing bodies ([`SessionOp::AddBoolean`]):
    /// its seats gated ([`Self::combine_seats`]), its operands related
    /// ([`Self::combining`]).
    fn add_boolean(&self, spec: BooleanSpec, relates: &[Relation]) -> Result<Creating, Refusal> {
        let spec = boolean_reads(self.committed_doc(), &spec);
        self.combine_seats(&spec)?;
        self.combining(spec, relates)
    }

    /// **The gates a combine's seats ask**, whatever space it lands in.
    /// An operand reading one member of a family (`xs[i]`) is gated on
    /// its read being a family ([`NodeKindWanted::Instances`]), the
    /// part door's gate; a member out of range refuses at evaluation.
    fn combine_seats(&self, spec: &BooleanSpec) -> Result<(), Refusal> {
        // A union's and an intersect's members, and a subtract's tools,
        // are a list seat, which takes a family whole as well as one body
        // (D10 `[repetition]`); a subtract's `from` is a seat for one.
        if let BooleanSpec::Subtract { from, tool } = spec {
            if from.is_indexed() {
                self.require_read(&from.read, NodeKindWanted::Instances)?;
            } else {
                self.require_one_body(&from.read, || self.each_subtract(&from.read, tool))?;
            }
        }
        let list = match spec {
            BooleanSpec::Union(members) | BooleanSpec::Intersect(members) => members,
            BooleanSpec::Subtract { tool, .. } => tool,
        };
        for seat in list {
            self.require_list_seat(seat)?;
        }
        Ok(())
    }

    /// **A combine whose seats are admitted, its operands related by
    /// `relates`** ([`Self::related`]) and what reads them taken over. A
    /// node spelled twice is not refused: a repeated read glues (A∪A =
    /// A∩A = A, A−A the typed empty body), so it is a document like any
    /// other.
    fn combining(&self, spec: BooleanSpec, relates: &[Relation]) -> Result<Creating, Refusal> {
        let operands = spec.operands();
        let makes = makes_of(&spec);
        let relates = self.related(&operands, makes, relates)?;
        let home = relates.first().map(Relation::into_space);
        let takeover = self.takeover_of(&operands, makes, home)?;
        Ok(taking_over(takeover, move |run| {
            Ok(Wrote::one(insert_boolean(run, &spec, &relates)?))
        }))
    }

    /// Insert one split of an existing body ([`SessionOp::AddSplit`]):
    /// its tool the plane it is handed ([`tool_plane`]). Where
    /// something reads the target along a seen path, `above ⊔ below`
    /// takes it over there ([`Takeover`]), so each `⊔` and the product
    /// show the two halves where they showed the body. Where
    /// placements read the target, `above ⊔ below` is written as well:
    /// the new body the split makes, onto which they can be re-pointed
    /// ([`SessionOp::RepointPlacements`]), as onto a fillet.
    fn add_split(&self, target: Operand, plane: &ToolPlane) -> Result<Creating, Refusal> {
        let doc = self.committed_doc();
        let target = as_body(doc, target);
        self.require_one_body(&target, || {
            self.landing(EachMember::Split {
                target: target.clone(),
                plane: plane.clone(),
            })
        })?;
        let tool = self.committed_plane(plane)?;
        let takeover = self.takeover(&target.clone().into())?;
        // Where the product or a placement reads the body itself, a `⊔`
        // of the halves is written: what the slot reads, and what the
        // placements would be re-pointed onto
        // ([`SessionOp::RepointPlacements`]).
        let whole = takeover.plan.slot_is_the_result()
            || !crate::world::placements_of_read(doc, &target).is_empty();
        Ok(taking_over(takeover, move |run| {
            let split = run.insert(Node::Split {
                target: target.into(),
                tool,
            })?;
            let halves = pncad::select::SplitHalf::ALL
                .map(|half| pncad::document::BodyRead::plain(Operand::output(split, half.port())));
            let replacement = if whole {
                run.insert(Node::Assemble {
                    members: pncad::document::Bodies::spelled(halves.to_vec()),
                })?
            } else {
                split
            };
            Ok(Wrote {
                made: split,
                replacement,
                whole: whole.then_some(replacement),
                listed: Results::One(halves.map(pncad::document::Spell::One).to_vec()),
                intact: if whole {
                    run.doc().outputs(split)
                } else {
                    Vec::new()
                },
            })
        }))
    }

    /// **A datum at `space`'s origin** ([`SessionOp::AddDatum`]), written
    /// seated where `seat` lands ([`Self::datum_seated`]).
    fn add_datum(&self, space: VarId, seat: Option<&DatumSeat>) -> Result<Creating, Refusal> {
        let seated = match seat {
            Some(seat) => self.datum_seated(space, seat)?,
            None => None,
        };
        Ok(creating(move |run| {
            let datum = run.insert(datum_in(space))?;
            if let Some(constraints) = seated {
                bundle_run(run, datum, &PlaceTarget::Space(space), constraints)?;
            }
            Ok(datum)
        }))
    }

    /// **The bundle seating a new datum on `seat`**: the one the
    /// placement editor writes for that mate, formed and solved over a
    /// scratch copy the datum is inserted into, where it takes the id the
    /// commit mints. `None` where the mate does not form or solve.
    ///
    /// # Errors
    ///
    /// [`Refusal::Stopped`], where a run stopped before what the mate
    /// reads: whether it forms is not known.
    fn datum_seated(
        &self,
        space: VarId,
        seat: &DatumSeat,
    ) -> Result<Option<Vec<pncad::document::Constraint<Formula>>>, Refusal> {
        let mut run = Recording::start(self.committed_doc(), self.tol);
        let Ok(datum) = run.insert(datum_in(space)) else {
            return Ok(None);
        };
        let Ok(mut tool) = crate::placement::PlacementEditor::edit(run.doc(), datum) else {
            return Ok(None);
        };
        tool.add_mate(seat.kind);
        // What a pick does not fill is left out of the bundle, which then
        // holds no mate.
        let _ = tool.pick(run.doc(), seat.face.clone());
        let reads = tool.reads(run.doc(), self.tol);
        let standing = self.read_run(run.doc(), self.evaluation(), &reads)?;
        let Ok(proposal) = tool.proposal(run.doc(), &standing, self.tol) else {
            return Ok(None);
        };
        let bundle = proposal.bundle;
        let target = PlaceTarget::Space(space);
        if bundle.iter().all(|constraint| constraint.mate().is_none())
            || bundle_run(&mut run, datum, &target, bundle.clone()).is_err()
        {
            return Ok(None);
        }
        let seated = self.read_run(run.doc(), self.evaluation(), &[datum])?;
        let solved = pncad::document::SolvedPoses::of(run.doc(), &seated);
        let stands = solved.fault(datum).is_none() && solved.relative(datum).is_some();
        Ok(stands.then_some(bundle))
    }

    /// **The plane a split, a mirror or a draft committed now reads**
    /// ([`tool_plane`]).
    fn committed_plane(&self, plane: &ToolPlane) -> Result<RoleRead<Operand>, Refusal> {
        let eval = match plane {
            ToolPlane::Face(face) => self.picked_in(face.node),
            ToolPlane::Read(_) => None,
        };
        tool_plane(self.committed_doc(), eval, plane)
    }

    /// **The plane a split, a mirror or a draft takes of `plane`, as the
    /// picture has it**: read as the commit reads it ([`tool_plane`]), of the
    /// landed document and off its evaluation together
    /// ([`Self::landed_pair`]), so the plane and the bodies drawn are of
    /// one moment while a later document is evaluated. `None` where the
    /// landed document does not hold what `plane` picks, or where it has no
    /// value there: a curved face has no plane. Until the run has a result
    /// for what it reads it is that of the last run that had, which is the
    /// one of the body drawn ([`Self::picked_in`]).
    ///
    /// There are two reads, since the one a node's plane is bound by
    /// ([`editor_core::eval::bound_pose`]) reads a variable of the document,
    /// and a face is one only once the commit defines it. A face not yet
    /// written is read by the kernel's door for that
    /// ([`pncad::select::entity_pose`]), which is the evaluator's own read
    /// of the same definition.
    pub fn plane_taken(&self, plane: &ToolPlane) -> Option<TakenPlane> {
        let (doc, landed) = self.landed_pair()?;
        let of = match plane {
            ToolPlane::Face(face) => Some(face.node),
            ToolPlane::Read(read) => match read.read {
                Operand::Var(var) => doc.read_operation(var),
                _ => None,
            },
        };
        let eval = of.map_or(Some(landed), |node| self.picked_in(node))?;
        self.plane_read(plane, doc, eval)
    }

    /// [`Self::plane_taken`], read off `eval`, a run of `doc` or of the
    /// document before it.
    fn plane_read(
        &self,
        plane: &ToolPlane,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> Option<TakenPlane> {
        use pncad::document::pose::PoseValue;
        let read = tool_plane(doc, Some(eval), plane).ok()?;
        let pose = match (plane, &read.read) {
            (ToolPlane::Face(face), _) => pncad::select::entity_pose(
                eval,
                crate::marks::named_at(eval, crate::nodes::PickedEntity::on(face))?,
                &face.name,
                pncad::document::VarKind::Plane,
                self.tol,
            )
            .ok()?
            .ok()??,
            (ToolPlane::Read(_), Operand::Var(var)) => editor_core::eval::bound_pose(
                doc,
                eval,
                OperandSlot::Tool,
                RoleRead {
                    read: *var,
                    role: read.role,
                },
                self.tol,
            )
            .ok()?,
            (ToolPlane::Read(_), _) => return None,
        };
        let PoseValue::Plane { normal, offset } = pose else {
            return None;
        };
        Some(TakenPlane {
            space: doc.operand_space(&read.read),
            foot: PoseValue::plane_foot(normal, offset),
            normal: normal.get(),
        })
    }

    /// **The re-pick's write** ([`SessionOp::Repick`]).
    fn repick(&mut self, node: RecipeNodeId, slot: OperandSlot, pick: Repicked) -> OpOutcome {
        if let Repicked::Opening { target, open } = pick {
            return match self.shell_open(target, open) {
                Ok(open) => self.commit_written(DocEdit::SetShellOpen {
                    node,
                    open,
                    fresh: Vec::new(),
                }),
                Err(refusal) => OpOutcome::refused(refusal),
            };
        }
        match self.repicked(slot, pick) {
            Ok(read) if slot == OperandSlot::Frame => {
                let frame = read.parts().0.clone();
                let doc = self.committed_doc();
                self.commit_written(crate::combine::draw_on_write(doc, node, frame))
            }
            Ok(read) => self.commit_written(crate::combine::repick_write(node, slot, read)),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **What a shell re-picked opens**: `open` as picked on `target`.
    fn shell_open(
        &self,
        target: RecipeNodeId,
        open: Option<Opening<OpenFaces<StableName>>>,
    ) -> Result<pncad::document::ShellOpen<Formula>, Refusal> {
        let read = self.body_picked_on(target)?;
        let (names, mode) = open.map_or((Vec::new(), None), |open| {
            (open.faces.into_vec(), Some(open.mode))
        });
        let (body, names) = self.names_on(target, read, names)?;
        let open = mode.and_then(|mode| Opening::of_list(names, mode));
        Ok(pncad::document::ShellOpen::authored(body, open))
    }

    /// **How a shell's walls end, written** ([`SessionOp::SetOpeningMode`]):
    /// the faces it opens stay the ones it reads.
    fn opening_mode_edit(
        &self,
        node: RecipeNodeId,
        mode: OpeningMode,
    ) -> Result<DocEdit<ProfileProgram>, Refusal> {
        let doc = self.committed_doc();
        let opened = match doc.node(node) {
            Some(Node::Shell { open, .. }) => open.opening(),
            _ => None,
        };
        let faces = opened
            .ok_or_else(|| Refusal::NothingOpened {
                node: doc.spoken(node),
            })?
            .faces;
        Ok(DocEdit::SetShellOpen {
            node,
            open: pncad::document::ShellOpen::Faces(Opening {
                faces: Operand::Var(faces),
                mode,
            }),
            fresh: Vec::new(),
        })
    }

    /// **What a re-pick writes into `slot`** ([`SessionOp::Repick`]): the
    /// pick read as the node's insert reads it. A body seat's read is
    /// read as the body it defines and gated as a body
    /// ([`Self::require_read`]), a profile seat's as a profile, a path's
    /// as a path; a plane
    /// as a split's ([`tool_plane`]); a draft's pull off that plane as its
    /// insert reads it ([`pull_of`]); the face a profile is drawn on as its chart
    /// ([`pncad::document::chart_on_face`]), a face it traces as its
    /// pick ([`pick_read`]), any other reference as an assertion seat
    /// ([`Self::asserted`]); a set of entities as its insert reads it
    /// ([`Self::names_on`]).
    fn repicked(
        &self,
        slot: OperandSlot,
        pick: Repicked,
    ) -> Result<pncad::document::SeatRead, Refusal> {
        let plain = |read: Result<Operand, Refusal>| read.map(Into::into);
        let doc = self.committed_doc();
        let picked = |node: RecipeNodeId| Refusal::PickedMember {
            node: doc.spoken(node),
        };
        match pick {
            Repicked::Read(read) => match slot.kind() {
                pncad::document::SlotKind::Is(pncad::document::VarKind::Profile) => {
                    self.require_read(&read.read, NodeKindWanted::Profile)?;
                    Ok(read.into())
                }
                pncad::document::SlotKind::Is(pncad::document::VarKind::Path) => {
                    self.require_read(&read.read, NodeKindWanted::Path)?;
                    Ok(read.into())
                }
                // A member read (`xs[i]`) is gated on its read being a
                // family, as the subtract's insert gates its `from`.
                _ if read.is_indexed() => {
                    self.require_read(&read.read, NodeKindWanted::Instances)?;
                    Ok(read.into())
                }
                _ => {
                    let read = as_body(doc, read.read);
                    self.require_read(&read, NodeKindWanted::Body)?;
                    plain(Ok(read))
                }
            },
            Repicked::Plane(plane) => Ok(self.committed_plane(&plane)?.into()),
            Repicked::Pull { plane, sense } => {
                Ok(pull_of(self.committed_plane(&plane)?, sense).into())
            }
            Repicked::Seat(AssertedSeat::Face(face)) if slot == OperandSlot::Frame => {
                let (body, name) = picked_body(doc, self.picked_in(face.node), &face)
                    .ok_or_else(|| picked(face.node))?;
                plain(Ok(pncad::document::chart_on_face(
                    doc,
                    self.picked_in(face.node),
                    body,
                    name,
                    &the_forms_chart(Vec::new()),
                    self.tol,
                )))
            }
            Repicked::Frame(var) => plain(Ok(Operand::Var(var))),
            Repicked::Line(line) => plain(Ok(Operand::Pose2(Box::new(line)))),
            Repicked::Seat(AssertedSeat::Face(face)) if matches!(slot, OperandSlot::Traced(_)) => {
                plain(
                    pick_read(doc, self.picked_in(face.node), &face)
                        .ok_or_else(|| picked(face.node)),
                )
            }
            Repicked::Seat(seat) => plain(self.asserted(seat)),
            Repicked::Opening { .. } => {
                unreachable!("what a shell opens is written whole (`Self::repick`)")
            }
            Repicked::Entities { target, names } => {
                let read = self.body_picked_on(target)?;
                let (body, names) = self.names_on(target, read, names)?;
                plain(Ok(Operand::select(body, names)))
            }
        }
    }

    /// **Mirror a body across a plane** ([`SessionOp::AddMirror`],
    /// [`tool_plane`]): the image, and the symmetric part,
    /// the body and its image unioned, taking over what reads the body
    /// along a seen path ([`Takeover`]). The made node is the mirror,
    /// which the gesture's noun names: its label and the selection land
    /// there, and its rows hold what the gesture read.
    fn add_mirror(&self, body: Operand, plane: &ToolPlane) -> Result<Creating, Refusal> {
        let body = as_body(self.committed_doc(), body);
        self.require_one_body(&body, || {
            self.landing(EachMember::Mirror {
                body: body.clone(),
                plane: plane.clone(),
            })
        })?;
        let plane = self.committed_plane(plane)?;
        let takeover = self.takeover(&body.clone().into())?;
        let node = Node::mirror(body.clone(), plane);
        Ok(taking_over(takeover, move |run| {
            let image = run.insert(node)?;
            // The body FIRST: a union keeps its first member's carrier
            // for a face it merges, so a face of the body merged with its
            // image keeps the body's frame, and what is mated on it
            // stays where it stood
            // (`takeovers::the_mirrors_merged_top_keeps_the_old_tops_frame`).
            let part = run.insert(BooleanSpec::Union(vec![body.into(), image.into()]).node())?;
            Ok(Wrote {
                made: image,
                ..Wrote::one(part)
            })
        }))
    }

    /// **A creation once per member of a family**
    /// ([`SessionOp::EachMember`], D10 `[repetition]`):
    /// `{k in xs: op(xs[k])}`, the creation inserted with its seat for
    /// one body reading the member at the indices of the binder the
    /// family is yielded from, and every output it defines added to
    /// that binder's yields ([`DocEdit::yielding_more`]). It has one result
    /// for each member and so the family's own keys, where a pattern of a
    /// pattern has several for each: its keys have one index more, and a
    /// binder's yields all have the binder's keys, so it is in a binder of
    /// its own ([`Self::add_pattern`]). A subtract and a split take
    /// each member over where a list shows it ([`Takeover`]), a split with
    /// its two halves. A mirror's image is a body beside the one it is of,
    /// so it takes nothing over.
    fn each_member(&self, each: EachMember) -> Result<Creating, Refusal> {
        let doc = self.committed_doc();
        let family = as_body(doc, each.family().clone());
        let Some((binder, indices)) = family_binder(doc, &family) else {
            // No family: the gate's own refusal. A family no binder
            // yields (a step inside one) has no keys to range over: it
            // is no pattern either.
            required_read(doc, &family, NodeKindWanted::Instances)?;
            return Err(match crate::world::read_output(doc, &family) {
                Some((node, _)) => Refusal::WrongNodeKind {
                    node: doc.spoken(node),
                    wanted: NodeKindWanted::Instances,
                    each: None,
                },
                None => Refusal::NotABodyRead {
                    read: Box::new(family),
                },
            });
        };
        let family_read = family.clone();
        let member = member_at(family, &indices);
        let (node, takeover) = match each {
            EachMember::Split { plane, .. } => (
                Node::Split {
                    target: member,
                    tool: self.committed_plane(&plane)?,
                },
                self.takeover_of(&[family_read.into()], Makes::EachMember, None)?,
            ),
            EachMember::Mirror { plane, .. } => (
                Node::Mirror {
                    body: member,
                    plane: self.committed_plane(&plane)?,
                },
                Takeover::nothing(),
            ),
            EachMember::Subtract { tool, relates, .. } => {
                let spec = boolean_reads(doc, &BooleanSpec::Subtract { from: member, tool });
                if let BooleanSpec::Subtract { tool, .. } = &spec {
                    for seat in tool {
                        self.require_list_seat(seat)?;
                    }
                }
                let operands = family_operands(&family_read, &spec);
                let relates = self.related(&operands, Makes::EachMember, &relates)?;
                let takeover = self.takeover_of(&operands, Makes::EachMember, None)?;
                return Ok(taking_over(takeover, move |run| {
                    let made = insert_boolean(run, &spec, &relates)?;
                    yield_outputs(run, binder, made)
                }));
            }
        };
        Ok(taking_over(takeover, move |run| {
            let made = run.insert(node)?;
            yield_outputs(run, binder, made)
        }))
    }

    /// **Add an assertion** ([`SessionOp::AddAssertion`]): the claim
    /// between the two seats, through the document's own insert door —
    /// a clearance as its one node, a `Gap` or a `Distance` as the
    /// measure and the assertion over its output, in one action.
    ///
    /// **Each seat is read where it is drawn**: a requirement between
    /// two parts is about the parts as they stand, and two
    /// constructions share no space a sweep could run in. So a face is
    /// read on the drawn body it was picked on, never on the body a
    /// copy places, and a body that one world placement draws is read
    /// on that copy. A body seat of the wrong kind refuses
    /// [`Refusal::WrongNodeKind`]; a read seat is written as given. Two
    /// seats in different spaces, and a seat the measure cannot read,
    /// refuse at the insert door (`EditError::SpaceMismatch`,
    /// `EditError::SlotVarKind`). The bounds are written as they came:
    /// what is wrong with them is the evaluation's to say.
    fn add_assertion(
        &self,
        a: AssertedSeat,
        b: AssertedSeat,
        claim: AssertedClaim,
    ) -> Result<Creating, Refusal> {
        let (a, b) = (self.asserted(a)?, self.asserted(b)?);
        Ok(match claim {
            AssertedClaim::Clearance(bounds) => {
                let node = Node::clearance(a, b, bounds);
                creating(move |run| run.insert(node))
            }
            AssertedClaim::Value {
                measure,
                relation,
                bound,
            } => asserting(measure.over(a, b), relation, bound),
        })
    }

    /// **Assert how many solids a body is** ([`SessionOp::AssertSolids`]):
    /// the seat read as [`Self::add_assertion`] reads one, the count over
    /// it, and the assertion over the count, in one action.
    fn assert_solids(
        &self,
        of: AssertedSeat,
        relation: pncad::document::AssertionRelation,
        bound: Formula,
    ) -> Result<Creating, Refusal> {
        let of = self.asserted(of)?;
        Ok(asserting(
            pncad::document::MeasurePrimitive::Solids { of },
            relation,
            bound,
        ))
    }

    /// **Assert a claim about a mould** ([`SessionOp::AssertMould`]): the
    /// body read where it is drawn, a pattern's by the member the picked
    /// faces are on ([`Self::names_on`]), and the pull off the plane as a
    /// draft's is ([`pull_of`]). A pull in another space than the body's
    /// refuses at the insert door.
    fn assert_mould(
        &self,
        of: RecipeNodeId,
        pull: &ToolPlane,
        claim: MouldClaim,
    ) -> Result<Creating, Refusal> {
        let pull = pull_of(self.committed_plane(pull)?, PullSense::AlongTheNormal);
        let body = self.body_picked_on(of)?;
        let node = match claim {
            MouldClaim::Releases { on } => {
                let (body, _) = self.names_on(of, body, vec![on])?;
                Node::releases(body, pull)
            }
            MouldClaim::LeastDraft { faces, angle } => {
                let (body, faces) = self.names_on(of, body, faces)?;
                Node::least_draft(body, Some(faces), pull, angle)
            }
        };
        Ok(creating(move |run| run.insert(node)))
    }

    /// **One seat of an assertion, read** where it is drawn
    /// ([`Self::add_assertion`]).
    fn asserted(&self, seat: AssertedSeat) -> Result<Operand, Refusal> {
        let doc = self.committed_doc();
        match seat {
            AssertedSeat::Body(read) => {
                let read = as_body(doc, read);
                self.require_read(&read, NodeKindWanted::Body)?;
                Ok(drawn_copy(doc, &read).unwrap_or(read))
            }
            AssertedSeat::Face(face) => {
                let body =
                    crate::world::body_read(doc, face.node, Some(face.body)).ok_or_else(|| {
                        Refusal::NotABodyRead {
                            read: Box::new(Operand::Node(face.node)),
                        }
                    })?;
                let (body, names) =
                    picked_selection(doc, self.picked_in(face.node), body, vec![face.name])
                        .ok_or_else(|| Refusal::PickedMember {
                            node: doc.spoken(face.node),
                        })?;
                Ok(Operand::select(body, names))
            }
            AssertedSeat::Minted(reference) => Ok(reference.operand(doc)),
        }
    }

    /// **Write a finding's number in the assertion that fails**
    /// ([`recounted`]).
    fn recount(&mut self, recount: &pncad::document::Recount) -> OpOutcome {
        match recounted(self.committed_doc(), recount) {
            Ok(edit) => self.commit(edit),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// Insert one pattern of an existing body, fused or not
    /// ([`SessionOp::AddPattern`], [`SessionOp::AddFusedPattern`]): the
    /// index `k = index(count)` and one placement of the body in its own
    /// space whose values read it (D10 `[repetition]`,
    /// [`pncad::pattern`]) — a row slid `scalar(k)·spacing` along the
    /// rule's direction, or a ring spun `scalar(k)·step` about its axis
    /// — and, fused, a union reading the family whole. The family, or
    /// the union, takes over what read the body along a seen path
    /// ([`Takeover`]), so member 0 stands where the body stood.
    ///
    /// **One function for the two ops**, for `add_blend`'s reason: the
    /// prototype seat, the axis seat a circular rule adds and the
    /// commit are the same move for both, and the only difference —
    /// whether a union fuses the family — is one match below.
    fn add_pattern(
        &self,
        input: Operand,
        count: i64,
        rule: PatternRuleSpec,
        output: PatternOutputChoice,
    ) -> Result<Creating, Refusal> {
        let input = as_body(self.committed_doc(), input);
        repeatable(self.committed_doc(), &input)?;
        let doc = self.committed_doc();
        let target = self.home_space(&input)?;
        // A pattern of a family places each member of it, `{i in 0..N, k
        // in 0..M: place(xs[i])}`, in a binder of its own
        // ([`combine::KeyBinder`]).
        let combine::KeyBinder {
            edits: keys,
            indices,
            next: index,
            ..
        } = keys_of(doc, &input).map_err(Refusal::Dimension)?;
        let source = member_at(input.clone(), &indices);
        let placement = match rule {
            PatternRuleSpec::Linear { direction, spacing } => {
                let (along, across) = match direction {
                    PatternDirection::Axis(axis) => {
                        (pncad::pattern::RowDirection::Axis(axis), None)
                    }
                    picked => {
                        let (read, heading) =
                            self.picked_heading(&input, target, &picked, false)?;
                        (
                            pncad::pattern::RowDirection::Read(read),
                            Some(pncad::document::slides_across(&[heading])),
                        )
                    }
                };
                pncad::pattern::linear_pattern(
                    &index,
                    source,
                    Operand::Var(target),
                    &[(along, spacing)],
                    across,
                )
            }
            PatternRuleSpec::Circular { axis, step } => {
                let axis = match axis {
                    PatternDirection::Axis(axis) => pncad::pattern::RingAxis::Target(axis),
                    picked => pncad::pattern::RingAxis::About(
                        self.picked_heading(&input, target, &picked, true)?.0,
                    ),
                };
                pncad::pattern::circular_pattern(
                    doc,
                    &index,
                    source,
                    Operand::Var(target),
                    axis,
                    pncad::pattern::RingStep::By(step),
                )
            }
        };
        let placement = placement.map_err(Refusal::Dimension)?;
        let after = indices.last().cloned();
        // A family's copies go where each member was; one fused body, and the
        // copies of one, where what they are made of was.
        let of_family = !indices.is_empty() && output == PatternOutputChoice::Instances;
        let makes = if of_family {
            Makes::Copies
        } else {
            Makes::Joined
        };
        let takeover = self.takeover_of(&[input.into()], makes, None)?;
        Ok(taking_over(takeover, move |run| {
            for edit in keys {
                run.apply(edit)?;
            }
            let own = run.declare(
                index,
                pncad::pattern::index_def(Formula::count(count), after.as_ref()),
            )?;
            let row = run.insert(placement)?;
            // The binder yields the copies (D10 `[repetition]`).
            let copy = run
                .doc()
                .output(row, 0)
                .unwrap_or_else(|| unreachable!("a placement defines its copy"));
            let first = indices
                .first()
                .and_then(|name| run.doc().var_named(name.as_str()));
            let binder = first.unwrap_or(own);
            run.apply(DocEdit::yielding_more(run.doc(), binder, &[copy]))?;
            match output {
                // Several bodies, the family itself.
                PatternOutputChoice::Instances if of_family => Ok(Wrote {
                    listed: Results::Copies(Operand::Node(row)),
                    ..Wrote::one(row)
                }),
                PatternOutputChoice::Instances => Ok(Wrote {
                    listed: Results::One(vec![pncad::document::Spell::all(
                        pncad::document::BodyRead::plain(Operand::Node(row)),
                    )]),
                    ..Wrote::one(row)
                }),
                PatternOutputChoice::Fused => {
                    let fused = run.insert(Node::Union {
                        members: pncad::document::Bodies::Family(row.into()),
                    })?;
                    Ok(Wrote::one(fused))
                }
            }
        }))
    }

    /// **What a fused pattern of the family `read` brings into the lists that
    /// do not show it whole**, said before the press: one body holds the
    /// copies of every member. `None` where every list that shows any of it
    /// shows all.
    pub fn fused_in_lists(&self, read: &Operand) -> Option<String> {
        let doc = self.committed_doc();
        let read = as_body(doc, read.clone());
        family_binder(doc, &read)?;
        let var = crate::world::read_var(doc, &read)?;
        let (family, _) = crate::world::read_output(doc, &read)?;
        let plan = Takeover::of(doc, [&read.into()], Makes::Copies, None).plan;
        let own = crate::world::products_own_list(doc);
        let the_product = |list| list == RecipeNodeId::WORLD || own == Some(list);
        let source = |var| doc.through_sources(var).read;
        let is_it = |read| source(read) == source(var);
        let lacks = |&list: &RecipeNodeId| {
            let entries = if the_product(list) {
                crate::lists::of_the_product(doc)
            } else {
                crate::lists::entries(doc, list)
            };
            crate::lists::members_shown(doc, (list, &entries), var, &is_it)
                .is_some_and(|(count, shown)| u32::try_from(shown.len()) != Ok(count))
        };
        let mut lists = plan.of_the_family();
        lists.retain(lacks);
        // The product first, and then the others by name.
        let product = lists.iter().any(|&list| the_product(list));
        let others: BTreeSet<String> = (lists.iter())
            .filter(|&&list| !the_product(list))
            .map(|&list| crate::nodes::name_of(doc, list))
            .collect();
        let product = product.then(|| "the product".to_owned());
        let names: Vec<String> = product.into_iter().chain(others).collect();
        let does = match names.len() {
            0 => return None,
            1 => "does",
            _ => "do",
        };
        Some(format!(
            "The fused body holds the copies of every member of {}, those that {} {does} not \
             show too.",
            crate::nodes::name_of(doc, family),
            crate::nodes::listed(&names),
        ))
    }

    /// **The read a pattern's picked geometry is, and the direction it
    /// reads where the committed document stands**: an edge's line, a
    /// flat face's normal or a round face's axis — for a ring (`axis`),
    /// an edge's or a face's axis alone. Each is read as a value of a
    /// placement of `input` into `target` reads it, and the first that
    /// evaluates is the one written, so its direction is the one the
    /// row's other slides are chosen across
    /// ([`pncad::document::slides_across`]).
    ///
    /// # Errors
    ///
    /// [`GestureFrameFault::NoHeading`] where none evaluates, and
    /// [`Refusal::Stopped`] where a run stopped before what one reads.
    fn picked_heading(
        &self,
        input: &Operand,
        target: VarId,
        picked: &PatternDirection,
        axis: bool,
    ) -> Result<(RoleRead<Operand>, pncad::geom_core::linalg::Vec3<f64>), Refusal> {
        use pncad::document::pose::{PoseDef, PoseValue};
        let doc = self.committed_doc();
        let field = if axis {
            "pattern axis"
        } else {
            "pattern direction"
        };
        let pose = |def: PoseDef<Operand, Formula>| Operand::Pose(Box::new(def));
        let candidates: Vec<RoleRead<Operand>> = match picked {
            PatternDirection::Axis(_) => Vec::new(),
            PatternDirection::Edge(edge) => vec![RoleRead::plain(pose(PoseDef::Axis {
                of: pick_read(doc, self.picked_in(edge.node), edge).ok_or_else(|| {
                    Refusal::PickedMember {
                        node: doc.spoken(edge.node),
                    }
                })?,
            }))],
            PatternDirection::Face(face) => {
                let of = pick_read(doc, self.picked_in(face.node), face).ok_or_else(|| {
                    Refusal::PickedMember {
                        node: doc.spoken(face.node),
                    }
                })?;
                let normal =
                    RoleRead::through(pose(PoseDef::Plane { face: of.clone() }), PoseRole::Normal);
                let carrier = RoleRead::plain(pose(PoseDef::Axis { of }));
                if axis {
                    vec![carrier]
                } else {
                    vec![normal, carrier]
                }
            }
        };
        // The landed evaluation reads the pick where it answers the
        // committed document; only where it does not is what each
        // candidate reads run here.
        let landed = self
            .derived
            .landed
            .as_ref()
            .filter(|run| core::ptr::eq(run.doc.as_ref(), doc) || *run.doc == *doc);
        // The placement the candidates are written on, once: its source is
        // the door's to mint or share for `input` (VARIABLES VR4), and a
        // refusal here is no candidate's, so it fails loud.
        let mut base = Recording::start(doc, self.tol);
        let probe = base
            .insert(Node::place(
                pncad::document::BodyRead::plain(input.clone()),
                Operand::Var(target),
                pncad::document::Placed::unmated(Vec::new()).bundle(),
            ))
            .map_err(|e| Refusal::Edit(Box::new(e)))?;
        let placed = base.doc().clone();
        let read = |read: &RoleRead<Operand>| -> Result<Option<_>, Refusal> {
            let coord = if axis {
                pncad::document::Coord::SpinAbout(read.clone())
            } else {
                pncad::document::Coord::SlideAlong(read.clone())
            };
            let zero = Formula::zero(coord.dimension());
            let mut run = Recording::start(&placed, self.tol);
            // A refusal here is the candidate's alone: a read the door does
            // not take at this value (a role its pose cannot give) is no
            // candidate, and the next is asked.
            let written = run.apply(DocEdit::SetConstraints {
                placement: probe,
                constraints: pncad::document::Placed::unmated(vec![(coord, zero)]).bundle(),
                fresh: Vec::new(),
            });
            if written.is_err() {
                return Ok(None);
            }
            let scratch = run.doc();
            let Some(Node::Place { constraints, .. }) = scratch.node(probe) else {
                return Ok(None);
            };
            let Some((seat, at)) = constraints.iter().find_map(|c| {
                let coord = c.value()?.coord;
                Some((coord.seat(c.id), *coord.read()?))
            }) else {
                return Ok(None);
            };
            let ev = match landed {
                Some(run) => Arc::clone(&run.evaluation),
                None => {
                    let reads = reads_in(doc, scratch, probe);
                    Arc::new(self.read_run(doc, self.evaluation(), &reads)?)
                }
            };
            Ok(
                match editor_core::eval::bound_pose(scratch, &ev, seat, at, self.tol) {
                    Ok(PoseValue::Axis(line)) => Some(line.dir().get()),
                    Ok(PoseValue::Direction { dir }) if !axis => Some(dir.get()),
                    _ => None,
                },
            )
        };
        for candidate in candidates {
            if let Some(heading) = read(&candidate)? {
                return Ok((candidate, heading));
            }
        }
        Err(Refusal::Frame(Box::new(GestureFrameFault::NoHeading {
            field,
        })))
    }

    /// Insert one read of a family's member ([`SessionOp::AddPart`]).
    fn add_part(&self, of: RecipeNodeId, select: PartSelectSpec) -> Result<Creating, Refusal> {
        self.require_kind(of, NodeKindWanted::Instances)?;
        let node = combine::part_node(self.committed_doc(), of, select).ok_or_else(|| {
            Refusal::NotABodyRead {
                read: Box::new(of.into()),
            }
        })?;
        Ok(creating(move |run| run.insert(node)))
    }

    /// **The step that clears `input` along its space's `x`**
    /// ([`combine::step_clear_of`]), measured off the landed value of
    /// the current document: the spacing the pattern tool's row inserts
    /// with. Measured once per moment and body, and kept.
    ///
    /// # Errors
    ///
    /// [`Refusal::WrongNodeKind`] for a read that is no body, and
    /// [`Refusal::StepClear`] where the run landed is not the committed
    /// document's ([`Self::whole_run`]) or the body has no width to
    /// measure.
    pub fn step_clear_of(&self, input: &Operand) -> Result<f64, Arc<Refusal>> {
        let input = as_body(self.committed_doc(), input.clone());
        repeatable(self.committed_doc(), &input).map_err(Arc::new)?;
        let read = crate::world::read_output(self.committed_doc(), &input);
        let (doc, eval) = self
            .run_for(read.map(|(node, _)| node))
            .map_err(|waits| Arc::new(Refusal::StepClear(StepClearFault::Waits(waits))))?;
        self.steps.get_or(self.moment(), &input, || {
            combine::step_clear_of(doc, eval, &input, self.tol)
                .map_err(|fault| Arc::new(Refusal::StepClear(fault)))
        })
    }

    /// Insert one blend — fillet or chamfer — on a set of an existing
    /// body's edges ([`SessionOp::AddFillet`],
    /// [`SessionOp::AddChamfer`]).
    ///
    /// **One function for the two ops**, because everything a door
    /// does is the same for both: the same body seat, the same Length
    /// literal, the same commit. What
    /// differs is which node is minted and which slot the size lands
    /// in, and that difference is `kind`'s alone — spelled once in the
    /// match below, where a reader can see the two side by side
    /// instead of comparing two near-identical functions for the line
    /// that is not the same.
    fn add_blend(
        &self,
        target: RecipeNodeId,
        size: Formula,
        selection: Vec<StableName>,
        kind: BlendKindChoice,
    ) -> Result<Creating, Refusal> {
        // The CANONICALIZING constructors, never the struct literals:
        // canonical form is what makes two recipes over the same edges
        // bit-identical, and `persist`'s strict door treats a
        // non-canonical set on the wire as a corrupt file.
        let (body, selection, takeover) = self.picked_on(target, selection)?;
        let node = match kind {
            BlendKindChoice::Fillet => Node::fillet(body, size, selection),
            BlendKindChoice::Chamfer => Node::chamfer(body, size, selection),
        };
        // A feature gesture's one action (A10, Ev's residue 1): the
        // result, taking over what read the target, so the picture
        // shows the result where it showed the target and one undo
        // restores both.
        Ok(taking_over(takeover, move |run| {
            let result = run.insert(node)?;
            Ok(Wrote::one(result))
        }))
    }

    /// Insert one shell of an existing body, opened at `open`
    /// ([`SessionOp::AddShell`]).
    ///
    /// The blend door's shape ([`Self::add_blend`]): the target and the
    /// names read by [`Self::picked_on`], and the shell taking over what
    /// read the target (A10). Through the canonicalizing constructor
    /// (`Node::shell`), which keeps the faces' order and drops a repeat.
    fn add_shell(
        &self,
        target: RecipeNodeId,
        thickness: Formula,
        open: Option<Opening<OpenFaces<StableName>>>,
    ) -> Result<Creating, Refusal> {
        let (faces, mode) = open.map_or((Vec::new(), None), |open| {
            (open.faces.into_vec(), Some(open.mode))
        });
        let (body, faces, takeover) = self.picked_on(target, faces)?;
        let open = mode.and_then(|mode| Opening::of_list(faces, mode));
        let node = Node::shell(body, thickness, open);
        Ok(taking_over(takeover, move |run| {
            let result = run.insert(node)?;
            Ok(Wrote::one(result))
        }))
    }

    /// Insert one draft of an existing body's walls
    /// ([`SessionOp::AddDraft`]): the shell door's shape
    /// ([`Self::add_shell`]), its neutral plane read as a split's
    /// ([`tool_plane`]) and its pull off that same read ([`pull_of`]).
    fn add_draft(
        &self,
        target: RecipeNodeId,
        walls: Vec<StableName>,
        neutral: &ToolPlane,
        pull: PullSense,
        angle: Formula,
    ) -> Result<Creating, Refusal> {
        let neutral = self.committed_plane(neutral)?;
        let (body, walls, takeover) = self.picked_on(target, walls)?;
        let pull = pull_of(neutral.clone(), pull);
        let node = Node::draft(body, walls, neutral, pull, angle);
        Ok(taking_over(takeover, move |run| {
            let result = run.insert(node)?;
            Ok(Wrote::one(result))
        }))
    }

    /// **What an insert over picked entities reads and takes over**: the
    /// body of `target` and `names` there ([`Self::body_picked_on`],
    /// [`Self::names_on`]).
    fn picked_on(
        &self,
        target: RecipeNodeId,
        names: Vec<StableName>,
    ) -> Result<
        (
            pncad::document::BodyRead<Formula>,
            Vec<StableName>,
            Takeover,
        ),
        Refusal,
    > {
        let read = self.body_picked_on(target)?;
        let (body, names) = self.names_on(target, read, names)?;
        let takeover = self.takeover(&body)?;
        Ok((body, names, takeover))
    }

    /// **The body that entities picked on `target` are read on**: the one
    /// it defines (a revolve's body, not its axis), gated by kind, a family
    /// among them, since the names may pick one member.
    fn body_picked_on(&self, target: RecipeNodeId) -> Result<Operand, Refusal> {
        let doc = self.committed_doc();
        let read = as_body(doc, target.into());
        if !admits_read(doc, &read, NodeKindWanted::Instances) {
            match read {
                // A node with no body output: the kind gate's own refusal.
                Operand::Node(node) => self.require_kind(node, NodeKindWanted::Body)?,
                _ => self.require_read(&read, NodeKindWanted::Body)?,
            }
        }
        Ok(read)
    }

    /// **`names`, picked on `target`, in the body `read` of it**
    /// ([`picked_selection`]). A pick on a copy is read on that copy (Ev,
    /// PR 6353), under the names it carries verbatim from its body.
    fn names_on(
        &self,
        target: RecipeNodeId,
        read: Operand,
        names: Vec<StableName>,
    ) -> Result<(pncad::document::BodyRead<Formula>, Vec<StableName>), Refusal> {
        let doc = self.committed_doc();
        picked_selection(doc, self.picked_in(target), read, names).ok_or_else(|| {
            Refusal::PickedMember {
                node: doc.spoken(target),
            }
        })
    }

    /// **Redefine the source `source` as a read of `onto`**
    /// ([`SessionOp::RepointPlacements`], VARIABLES VR4: `bracket = F`):
    /// the kernel's takeover writes the `DefineVar`, so every placement
    /// reading the source copies `onto`, and rebinds what reads each copy
    /// and what selects in the source (each copy's mate `on` sides) where
    /// `onto` carries the name. Refused [`Refusal::NotABodyRead`] for a
    /// variable that is no source, where `onto` is no body, and where the
    /// redefinition would strand a pick ([`Takeover::stranded_pick`]); a
    /// source `onto` itself reads refuses at the definition door
    /// (`EditError::WouldCycle`).
    fn repoint_placements(&self, source: VarId, onto: &Operand) -> Result<Creating, Refusal> {
        let doc = self.committed_doc();
        let (onto, onto_node) = repoint_refusal(doc, source, onto, self.tol)?;
        let resolver = self.run_resolver();
        let kept = self.trying.clone();
        // A split's halves carry the body's entities as themselves: the
        // takeover looks for a name's successor in them too.
        let intact = split_halves_read(doc, onto_node);
        Ok(Box::new(move |run, held| {
            let mut taken = run.take_over(
                &[source],
                &onto,
                &intact,
                (
                    &crate::evalseam::options(&resolver),
                    &pncad::document::CancelToken::new(),
                ),
                Some(&kept),
                held,
            )?;
            Ok(Made {
                node: onto_node,
                moved: taken.moved,
                seed: taken.evaluation.take(),
            })
        }))
    }

    /// **The space the body `read` is in**, where a gesture writes what
    /// it makes of the body. A read in no space refuses
    /// [`Refusal::NotABodyRead`]: nothing lands in the world unasked.
    fn home_space(&self, read: &Operand) -> Result<VarId, Refusal> {
        self.committed_doc()
            .operand_space(read)
            .ok_or_else(|| Refusal::NotABodyRead {
                read: Box::new(read.clone()),
            })
    }

    /// **The takeover of the bodies `read` reads**, in the committed
    /// document ([`Takeover::of`]), refused where it would strand a pick
    /// ([`Takeover::stranded_pick`]): the takeover a gesture whose result
    /// holds no pieces makes (a feature, a mirror's union, a pattern).
    fn takeover(&self, read: &pncad::document::BodyRead<Formula>) -> Result<Takeover, Refusal> {
        self.takeover_of(core::slice::from_ref(read), Makes::Joined, None)
    }

    /// [`Self::takeover`] of all that `reads` read, by an operation that
    /// `makes` its result of them, refused too where a list it would write
    /// is one that an operand is built from
    /// ([`Refusal::ListedInOperand`]). Read off the committed document
    /// before the operands are placed, into `home` where they stand in
    /// several spaces.
    fn takeover_of(
        &self,
        reads: &[pncad::document::BodyRead<Formula>],
        makes: Makes,
        home: Option<VarId>,
    ) -> Result<Takeover, Refusal> {
        let doc = self.committed_doc();
        let takeover = Takeover {
            reads: TakeoverReads {
                kept: Some(self.trying.clone()),
                resolver: self.run_resolver(),
            },
            ..Takeover::of(doc, reads, makes, home)
        };
        if let Some(crate::lists::Held { read, list, why }) = takeover.plan.held
            && let Some(held) = doc.operation_of(read)
        {
            use crate::lists::Why;
            // The one press that takes a body out of a list: on a member of
            // a group that the product shows.
            let out =
                crate::group::in_product(doc, read).is_some_and(|at| at.group() == Some(list));
            let spoken = |node| Box::new(doc.spoken(node));
            return Err(Refusal::ListedInOperand {
                held: doc.spoken(held),
                list: spoken(list),
                why: match why {
                    Why::Built(built) => refuse::Listed::Built(spoken(built)),
                    Why::Cuts => refuse::Listed::Cuts,
                    Why::Shapes(cut) => refuse::Listed::Shapes(spoken(cut)),
                    Why::ShapesItself(cut) => refuse::Listed::ShapesItself(spoken(cut)),
                    Why::ReadBy(reader) => refuse::Listed::ReadBy {
                        reader: spoken(reader),
                        out,
                    },
                    Why::ReadByTheProduct => refuse::Listed::ReadByTheProduct,
                    Why::Emptied => refuse::Listed::Emptied,
                    Why::CutAway => refuse::Listed::CutAway,
                },
            });
        }
        takeover.stranded_pick(doc)?;
        Ok(takeover)
    }

    /// [`Self::require_kind`] of a seat's read: a node named alone, or
    /// one of its ports ([`admits_read`]).
    fn require_read(&self, read: &Operand, wanted: NodeKindWanted) -> Result<(), Refusal> {
        required_read(self.committed_doc(), read, wanted)
    }

    /// **The gate a seat for one body asks**: [`Self::require_read`] at a
    /// body, a family a binder yields refused by kind with the offer
    /// `each` answers, the creation once per member (D10
    /// `[repetition]`), only where taking it lands: an offer whose op
    /// the door would refuse for its other seats is no offer. What holds
    /// it back is then the refusal, in its own words; the edit door's,
    /// which speak of the edit, leave the refusal by kind.
    fn require_one_body(
        &self,
        read: &Operand,
        each: impl FnOnce() -> Result<EachMember, Refusal>,
    ) -> Result<(), Refusal> {
        let doc = self.committed_doc();
        required_read(doc, read, NodeKindWanted::Body).map_err(|refusal| match refusal {
            Refusal::WrongNodeKind {
                node,
                wanted,
                each: None,
            } if family_binder(doc, read).is_some() => match each() {
                Ok(each) => Refusal::WrongNodeKind {
                    node,
                    wanted,
                    each: Some(Box::new(EachOffer {
                        label: each_label(doc, &each),
                        creation: each,
                    })),
                },
                Err(Refusal::Edit(_)) => Refusal::WrongNodeKind {
                    node,
                    wanted,
                    each: None,
                },
                Err(held) => held,
            },
            other => other,
        })
    }

    /// **`each`, where it lands on the committed document**: its door and
    /// its whole run, staged on a scratch copy, asked every check the
    /// commit makes, and dropped.
    fn landing(&self, each: EachMember) -> Result<EachMember, Refusal> {
        let staged = self.rehearsed(self.each_member(each.clone()))?;
        pncad::workspace::version_of(&staged.doc, self.tol)?;
        Ok(each)
    }

    /// **Whether a creation's press lands**: the whole run its `door`
    /// answers, staged on a scratch copy, which is handed back.
    fn rehearsed(
        &self,
        door: Result<Creating, Refusal>,
    ) -> Result<Recorded<ProfileProgram>, Refusal> {
        let action = door?;
        let (staged, _) = self.stage_creation(|run| action(run, &|_| false))?;
        Ok(staged)
    }

    /// **What the press of `op`, a creation, would be refused with**, or
    /// `None` where it lands ([`Self::rehearsed`]): what a tool asks of
    /// the op it holds before it offers a commit.
    ///
    /// A combine is asked by [`Self::combine_offer`] instead, whose answer
    /// also reads what a free move draws.
    ///
    /// Kept per committed document and op, and per landed run where the
    /// door reads one ([`Self::reads_the_run`]), since the panel asks
    /// every frame: a value dragged elsewhere asks nothing again.
    pub fn creation_refusal(&self, op: &SessionOp) -> Option<Arc<Refusal>> {
        let run = self.reads_the_run(op).then(|| self.landed());
        self.rehearsals
            .get_or(self.standing, &(op.clone(), run.flatten()), || {
                self.rehearsed(self.creation_door(op.clone()))
                    .err()
                    .map(Arc::new)
            })
    }

    /// **Whether the door of `op` reads the landed run**: a plane picked on
    /// a family's face is read in the member the run holds it on
    /// ([`tool_plane`]). The other creations of the Combine menu read the
    /// document alone, and any other op is said to read the run.
    fn reads_the_run(&self, op: &SessionOp) -> bool {
        match op {
            SessionOp::AddSplit { plane, .. } | SessionOp::AddMirror { plane, .. } => {
                tool_plane(self.committed_doc(), None, plane).is_err()
            }
            SessionOp::AddPattern { .. }
            | SessionOp::AddFusedPattern { .. }
            | SessionOp::AddPart { .. }
            | SessionOp::AddBoolean { .. } => false,
            _ => true,
        }
    }

    /// **A subtract once per member of `family`**, carrying what brings
    /// its operands together ([`Self::bringing_together`]), where it lands.
    fn each_subtract(
        &self,
        family: &Operand,
        tool: &[pncad::document::BodyRead<Formula>],
    ) -> Result<EachMember, Refusal> {
        let each = |relates: &[Relation]| EachMember::Subtract {
            from: family.clone(),
            tool: tool.to_vec(),
            relates: relates.to_vec(),
        };
        let operands: Vec<_> = core::iter::once(pncad::document::BodyRead::plain(family.clone()))
            .chain(tool.iter().cloned())
            .collect();
        let (relates, lands) = self.bringing_together(&operands, Makes::EachMember, |relates| {
            self.landing(each(relates)).map(|_| ())
        });
        lands.map(|()| each(&relates))
    }

    /// **The spaces `operands` can come together in**, the one to choose
    /// first.
    ///
    /// Of a cut they are the operands' own, in their order. A union or an
    /// intersection has no first operand: it stands in the space of the body
    /// whose place it takes, by the one rule that says which body gives its
    /// place ([`Plan`]), so its spaces are those of the bodies that may, in
    /// that rule's order. Where no list shows an operand, they are the
    /// operands' own, that of the one made first in the document first.
    fn homes(&self, operands: &[pncad::document::BodyRead<Formula>], makes: Makes) -> Vec<VarId> {
        let doc = self.committed_doc();
        let spaces = spaces_of(doc, operands);
        if spaces.len() < 2 || !matches!(makes, Makes::Joined | Makes::Shared) {
            return spaces;
        }
        let gives = |home: VarId| {
            let plan = Takeover::of(doc, operands, makes, Some(home)).plan;
            (plan.stands).filter(|(node, _)| doc.node_space(*node) == Some(home))
        };
        let mut given: Vec<_> = (spaces.iter())
            .filter_map(|&home| gives(home).map(|body| (body, home)))
            .collect();
        if given.is_empty() {
            let first_of = |home: VarId| {
                let there = operands
                    .iter()
                    .filter(|operand| doc.operand_space(&operand.read) == Some(home));
                there
                    .filter_map(|operand| crate::world::read_output(doc, &operand.read))
                    .map(|(node, _)| node)
                    .min()
            };
            given = (spaces.iter())
                .filter_map(|&home| first_of(home).map(|node| ((node, None), home)))
                .collect();
        }
        given.sort_by_key(|(body, _)| *body);
        given.into_iter().map(|(_, home)| home).collect()
    }

    /// **What brings `operands` into one space, and whether it lands**
    /// (`lands`): the first of [`Self::homes`] where that leaves nothing
    /// owed, one that an operand is held out of ([`held_out_of`]) passed over
    /// untried. Where none lands, the relations into the first and what is in
    /// the way there.
    fn bringing_together(
        &self,
        operands: &[pncad::document::BodyRead<Formula>],
        makes: Makes,
        lands: impl Fn(&[Relation]) -> Result<(), Refusal>,
    ) -> (Vec<Relation>, Result<(), Refusal>) {
        let doc = self.committed_doc();
        let into = |home| relations(doc, operands, home, self.tol);
        let homes = self.homes(operands, makes);
        let Some((&first, others)) = homes.split_first() else {
            return (Vec::new(), lands(&[]));
        };
        let relates = into(first);
        let refusal = match lands(&relates) {
            Ok(()) => return (relates, Ok(())),
            Err(refusal) => refusal,
        };
        // Any other refusal is of the combine, whatever its space. What a
        // list holds back is of the place too, and a space has its own.
        if matches!(
            refusal,
            Refusal::TargetHeld { .. }
                | Refusal::ListedInOperand { .. }
                | Refusal::StrandedPick { .. }
                | Refusal::SpaceStillRead { .. }
                | Refusal::DrawnElsewhere { .. }
                | Refusal::Edit(_)
        ) && let Some(relates) = others
            .iter()
            .filter(|&&home| !held_out_of(doc, operands, home))
            .map(|&home| into(home))
            .find(|relates| lands(relates).is_ok())
        {
            return (relates, Ok(()));
        }
        let refusal = self.in_the_way(operands, &relates, refusal);
        (relates, Err(refusal))
    }

    /// **What holds a combine back, by name**, where the edit door
    /// refused it: something the picture is seen through, the product or
    /// a `⊔`, reads an operand `relates` brings elsewhere, and the
    /// combine's result, which takes that operand's place there, would
    /// stand in another space. Of several, the first that `relates` brings,
    /// the one made first in the document. Any other refusal as it is.
    fn in_the_way(
        &self,
        operands: &[pncad::document::BodyRead<Formula>],
        relates: &[Relation],
        refusal: Refusal,
    ) -> Refusal {
        if !matches!(refusal, Refusal::Edit(_)) {
            return refusal;
        }
        let doc = self.committed_doc();
        let node = |operand: &pncad::document::BodyRead<Formula>| {
            crate::world::read_output(doc, &operand.read).map(|(node, _)| node)
        };
        relates
            .iter()
            .find_map(|relation| {
                let mut whole = operands.iter().filter(|operand| !operand.is_indexed());
                let (operand, placement, into) = match relation {
                    Relation::Move { placement, into } => (
                        whole.find(|operand| node(operand) == Some(*placement))?,
                        Some(*placement),
                        *into,
                    ),
                    Relation::Place { body, into } => {
                        (whole.find(|operand| *operand == body)?, None, *into)
                    }
                };
                let node = node(operand)?;
                let read = Takeover::of(doc, [operand], Makes::Joined, None).plan;
                let reader = if read.slot.is_some() {
                    in_the_product(doc, node)
                } else {
                    StillReads::Node(doc.spoken(read.lists.first()?.list))
                };
                Some(Refusal::SpaceStillRead {
                    copy: doc.spoken(node),
                    placement,
                    into: Box::new(Stands::at(doc, into)),
                    reader,
                })
            })
            .unwrap_or(refusal)
    }

    /// **A combine's operands brought into one space by `named`**, the
    /// relations its control says: the ones the operands need
    /// ([`relations`]) to share the space `named` brings them into, or
    /// the first of [`Self::homes`] where it names none, refused where one is not
    /// named, or where writing it would leave something owed that the
    /// document already shows. What only the finished run shows is
    /// [`Self::stage_creation`]'s.
    fn related(
        &self,
        operands: &[pncad::document::BodyRead<Formula>],
        makes: Makes,
        named: &[Relation],
    ) -> Result<Vec<Relation>, Refusal> {
        let doc = self.committed_doc();
        let Some(home) = named
            .first()
            .map(Relation::into_space)
            .or_else(|| self.homes(operands, makes).first().copied())
        else {
            return Ok(Vec::new());
        };
        let needed = relations(doc, operands, home, self.tol);
        let drawn = |space: VarId| self.display.free_move_of(space).copied();
        for relation in &needed {
            let (operand, space) = match relation {
                Relation::Place { body, .. } => (
                    crate::world::read_output(doc, &body.read).map(|(node, _)| node),
                    doc.operand_space(&body.read),
                ),
                Relation::Move { placement, .. } => (Some(*placement), doc.node_space(*placement)),
            };
            let (Some(operand), Some(space)) = (operand, space) else {
                unreachable!("a relation is of an operand that stands in a space")
            };
            if !named.contains(relation) {
                return Err(Refusal::OperandInAnotherSpace {
                    operand: doc.spoken(operand),
                    space: Box::new(Stands::at(doc, space)),
                    into: Box::new(Stands::at(doc, home)),
                });
            }
            if let Relation::Move { placement, .. } = relation {
                target_change_held(doc, *placement, PlaceTarget::space(home))?;
            }
            if !crate::display::drawn_alike(drawn(space).as_ref(), drawn(home).as_ref())
                && let Some((at_home, _)) = operands
                    .iter()
                    .find(|operand| doc.operand_space(&operand.read) == Some(home))
                    .or(operands.first())
                    .and_then(|operand| crate::world::read_output(doc, &operand.read))
            {
                return Err(Refusal::DrawnElsewhere {
                    operand: doc.spoken(operand),
                    home: doc.spoken(at_home),
                    placement: match relation {
                        Relation::Move { placement, .. } => Some(*placement),
                        Relation::Place { .. } => None,
                    },
                });
            }
        }
        Ok(needed)
    }

    /// **A combine's commit, as its control says it**: its words, naming
    /// every placement it writes ([`crate::combine::relating_words`]),
    /// and the op that writes them, or what is in the way of it.
    ///
    /// Kept per committed document, spec, and which operands a free move draws
    /// apart, the one thing it reads off the display: the op's whole run
    /// is staged to answer it, and the panel asks every frame.
    pub fn combine_offer(&self, spec: &BooleanSpec) -> CombineOffer {
        let doc = self.committed_doc();
        let reads = boolean_reads(doc, spec);
        let operands = reads.operands();
        let key = (spec.clone(), self.drawn_apart(&operands));
        self.combines.get_or(self.standing, &key, || {
            let makes = makes_of(&reads);
            let homes = self.homes(&operands, makes);
            let (relates, lands) = match (self.combine_seats(&reads), homes.first()) {
                (Err(refusal), Some(&home)) => {
                    (relations(doc, &operands, home, self.tol), Err(refusal))
                }
                (Err(refusal), None) => (Vec::new(), Err(refusal)),
                (Ok(()), _) => self.bringing_together(&operands, makes, |relates| {
                    self.rehearsed(self.combining(reads.clone(), relates))
                        .map(|_| ())
                }),
            };
            CombineOffer {
                commit: crate::combine::relating_words(doc, spec.op(), &relates),
                spaces: Some(spaces_of(doc, &operands).len())
                    .filter(|&spaces| spaces > 1)
                    .map(|spaces| crate::combine::in_spaces(doc, &operands, spaces)),
                op: lands.map_err(Arc::new).map(|()| SessionOp::AddBoolean {
                    spec: spec.clone(),
                    relates,
                }),
            }
        })
    }

    /// **Which of `operands` are drawn together**: for each, the first
    /// one whose space a free move draws where it draws this one's.
    fn drawn_apart(&self, operands: &[pncad::document::BodyRead<Formula>]) -> Vec<usize> {
        let doc = self.committed_doc();
        let drawn: Vec<_> = operands
            .iter()
            .map(|operand| {
                doc.operand_space(&operand.read)
                    .and_then(|space| self.display.free_move_of(space))
            })
            .collect();
        drawn
            .iter()
            .enumerate()
            .map(|(i, &at)| {
                drawn
                    .iter()
                    .position(|&other| crate::display::drawn_alike(other, at))
                    .unwrap_or(i)
            })
            .collect()
    }

    /// **The gate a list seat asks** (a union's or an intersect's member,
    /// a subtract's tool): a family read whole is every member (D10
    /// `[repetition]`), a member read `xs[i]` wants a family, and any
    /// other read one body.
    fn require_list_seat(&self, seat: &pncad::document::BodyRead<Formula>) -> Result<(), Refusal> {
        if seat.is_indexed() {
            self.require_read(&seat.read, NodeKindWanted::Instances)
        } else if admits_read(self.committed_doc(), &seat.read, NodeKindWanted::Instances) {
            Ok(())
        } else {
            self.require_read(&seat.read, NodeKindWanted::Body)
        }
    }

    /// **The gate one placement's input asks**: one body, or one member of
    /// a family, which is what a `Place` reads. A family read whole is
    /// refused as several ([`Refusal::SeveralBodies`]), and anything else as
    /// a body seat refuses, naming the body it wanted.
    fn require_placeable(&self, read: &pncad::document::BodyRead<Formula>) -> Result<(), Refusal> {
        let doc = self.committed_doc();
        if read.is_indexed() {
            return required_read(doc, &read.read, NodeKindWanted::Instances);
        }
        match several_bodies(doc, &read.read) {
            Some(refusal) => Err(refusal),
            None => required_read(doc, &read.read, NodeKindWanted::Body),
        }
    }

    /// The node-kind gate every creation seat shares: the named node
    /// must be the wanted kind in the committed document — absent and
    /// wrong-kind refuse the same arm, because both mean "there is
    /// nothing of that kind there to consume".
    fn require_kind(&self, node: RecipeNodeId, wanted: NodeKindWanted) -> Result<(), Refusal> {
        require_kind(self.committed_doc(), node, wanted)
    }

    /// **An edit that writes what the document already holds is not
    /// submitted** — one rule, one home, asked of the EDIT so every
    /// door that writes a panel field's value or its notation gets
    /// the same answer.
    ///
    /// **A different rule from the field's own guard, and they are
    /// two because they answer two questions.** `props::echoed` asks
    /// whether a TEXT came out of the field itself, which is the
    /// question about a click that typed nothing. This asks whether
    /// the DOCUMENT would move, which is the question about the undo
    /// step — and it has to be asked separately, because a widget
    /// hands one typed text over on more than one frame and because a
    /// person may re-type, in different characters, the number that
    /// already stands.
    ///
    /// **It is asked AFTER a door's refusals, never before.** A
    /// driven slot is owed its affordance even when the number
    /// offered happens to match what the computation produced, so
    /// [`Self::set_slot`] guards first and reaches this second.
    ///
    /// **Every other edit submits**, and that is the conservative
    /// direction rather than a gap: an insert, a delete or a rename
    /// has no standing value of its own to be equal to.
    fn writes_nothing(&self, edit: &DocEdit<ProfileProgram>) -> bool {
        let doc = self.committed_doc();
        match edit {
            // A slot's expression, against the one the node stands at
            // — the same comparison for a structural slot, which
            // differs only in which edit carries it. The offered one is
            // compared as written, its name leaves read as the variables
            // they name, since the slot's written form reads ids.
            DocEdit::SetParam {
                node,
                slot,
                value: pncad::document::SlotValue::Formula(expr),
                ..
            }
            | DocEdit::SetStructuralParam {
                node, slot, expr, ..
            } => doc
                .resolve(expr)
                .is_ok_and(|offered| doc.slot_expansion(*node, *slot) == Some(offered)),
            // A read is lowered by the door, against the document it
            // enters: a selection or a pose authored at the slot mints
            // the variable the slot reads, so a re-pick
            // (`SessionOp::Repick`) has no standing value to equal, even
            // of the face the slot reads now.
            DocEdit::SetParam {
                value: pncad::document::SlotValue::Read(_),
                ..
            } => false,
            // A declaration's two independent fields, each against
            // its own half. A kind that does not match is no match:
            // the edit is a redeclaration and the door refuses it.
            DocEdit::SetVarValue { var, value } => {
                match (doc.resolve_var(var).and_then(|id| doc.free(id)), value) {
                    (
                        Some(FreeVar::Continuous { value: stood, .. }),
                        FreeValue::Continuous(offered),
                    ) => stood == offered,
                    (Some(FreeVar::Count { value: stood }), FreeValue::Count(offered)) => {
                        stood == offered
                    }
                    _ => false,
                }
            }
            DocEdit::SetVarUnit { var, unit } => matches!(
                doc.resolve_var(var).and_then(|id| doc.free(id)),
                Some(FreeVar::Continuous { display_unit, .. }) if display_unit == unit
            ),
            // The rename field's text, against the label the node has.
            DocEdit::SetLabel { node, label } => doc.label(*node) == label.as_ref(),
            // The shape row's choice, against the shape the claim has.
            DocEdit::SetBoundShape { node, shape } => matches!(
                doc.node(*node),
                Some(Node::Assertion(claim)) if claim.shape() == Some(*shape)
            ),
            // The match row's choice, against the match the loft has: the
            // sections are the loft's own ([`loft_match_edit`]).
            DocEdit::SetLoftSections {
                node,
                first,
                then,
                matching,
                fresh,
                ..
            } => fresh.is_empty() && loft_stands(doc, *node, first, then, matching),
            // Every other edit submits. The structure of the recipe and
            // the shape of the product: a node inserted, deleted,
            // re-parented or re-pointed has no standing value of its
            // own for an offered one to equal.
            DocEdit::InsertNode { .. }
            | DocEdit::DeleteNode { .. }
            | DocEdit::SetMembers { .. }
            | DocEdit::SetDrawnOn { .. }
            | DocEdit::SetShellOpen { .. }
            // What the document makes: structure, not a panel field.
            | DocEdit::SetProduct { .. }
            | DocEdit::SetYields { .. }
            // A profile's program replaced whole: structure, not a
            // panel field's value — and the identity program keeping
            // every step is the door's own no-op.
            | DocEdit::SetProgram { .. }
            | DocEdit::Rebind { .. }
            | DocEdit::UpdateReference { .. }
            // A placement's bundle gaining or losing a constraint is
            // structure: where a copy stands, not a panel field's value.
            | DocEdit::AddConstraint { .. }
            | DocEdit::RemoveConstraint { .. }
            | DocEdit::RemoveConstraints { .. }
            | DocEdit::SetConstraints { .. }
            // The variable doors that are not the value or the
            // notation half. A declare mints a variable and a
            // definition replaces one whole: each is an act the door
            // refuses or performs on its own terms. A distribution is
            // an annotation no panel field shows. A rename's unchanged
            // name is the door's own refusal (`VarNameUnchanged`), and
            // a delete has no standing value to equal.
            | DocEdit::DeclareVar { .. }
            | DocEdit::DefineVar { .. }
            | DocEdit::SetVarDistribution { .. }
            | DocEdit::RenameVar { .. }
            | DocEdit::DeleteVar { .. }
            // A subtree rewrite at an `ExprPath`, which no panel door
            // emits: the comparison it would want is against the
            // REBUILT ancestor rather than against the payload, and
            // inventing one here would be a second opinion about what
            // that edit means.
            | DocEdit::SetExpression { .. }
            // Presentation, tolerance and witnesses — none of them a
            // value a panel field writes.
            | DocEdit::SetAppearance { .. }
            | DocEdit::ClearAppearance { .. }
            | DocEdit::SetAppearanceMeta { .. }
            | DocEdit::ClearAppearanceMeta { .. }
            | DocEdit::SetTolerance { .. }
            | DocEdit::ReWitness { .. }
            | DocEdit::ReWitnessBulk { .. } => false,
        }
    }

    /// [`Self::commit`] under [`Self::writes_nothing`]: the door for
    /// an edit that CHANGES a value or a notation, where writing what
    /// already stands is not an action and costs no undo step.
    fn commit_written(&mut self, edit: DocEdit<ProfileProgram>) -> OpOutcome {
        if self.writes_nothing(&edit) {
            return OpOutcome::default();
        }
        self.commit(edit)
    }

    /// **The one door an edit enters the document through**: apply,
    /// record, re-evaluate — and reconcile the display state against
    /// what the document alone says: a free-move frame whose space is
    /// gone is discarded (see `display`'s module docs for why discard
    /// and not zero), and a hide the picture can no longer honour is
    /// dropped, each reported on the outcome with the fault that caused
    /// it. A frame a placement now pins goes when the edit's evaluation
    /// lands (`DocSession::land`'s second prune).
    fn commit(&mut self, edit: DocEdit<ProfileProgram>) -> OpOutcome {
        self.commit_action(vec![edit])
    }

    /// **The product set to `bodies`** ([`SessionOp::SetProduct`]), as
    /// one action ([`crate::lists::write_product`]).
    fn set_product(&mut self, bodies: Vec<Operand>) -> OpOutcome {
        self.commit_run(|run| {
            let list = bodies
                .into_iter()
                .map(|read| crate::lists::Rewritten::new(run.doc(), read))
                .collect();
            crate::lists::write_product(run, list)
        })
    }

    /// **Delete a node by continuation**, as one action and therefore
    /// one undo (DM6, `editor_core::continuation::splice`): each reader of the
    /// node is handed to the body it continues — a fillet's input, the
    /// one operand an operator is left with, a cut's target once its
    /// tool goes — through explicit edits, and the readers of a node
    /// that continues nothing go with it, consumers first. Nothing is
    /// recorded about how the node was made: the plan is read off the
    /// recipe, so adding a fillet and deleting it leaves the document as
    /// it was, after a reopen as before it.
    ///
    /// An id the document does not hold takes the single-edit path so
    /// the typed refusal comes from the door rather than from here.
    fn delete_node(&mut self, node: RecipeNodeId) -> OpOutcome {
        match spliced(self.committed_doc(), node) {
            Ok(Some(splice)) => self.commit_run(|run| splice.apply(run)),
            Ok(None) => self.commit(DocEdit::DeleteNode { id: node }),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **The refusal `SessionOp::DeleteNode` would answer for `node`,
    /// or `None` where the delete lands** — asked ahead of the click by
    /// the control that pushes the op.
    ///
    /// It is [`Self::delete_node`]'s own branch rehearsed over the
    /// document that op reads ([`Self::priced_delete`]): the plan's
    /// fault where the delete cannot splice, and otherwise the refusal
    /// of the first door that refuses one of its edits, staged and never
    /// recorded, so the refusal is `EditError`'s and has one home. A
    /// node the document does not hold takes the single edit, which the
    /// door refuses: a selection can outlive its feature here — a face
    /// resolves against the last LANDED run, which still holds a
    /// feature the committed document has dropped until the next run
    /// lands, and indefinitely after a cancel.
    ///
    /// Not everything `perform` can answer: a held value gesture
    /// refuses the op before this admission runs.
    pub fn delete_refusal(&self, node: RecipeNodeId) -> Option<Arc<Refusal>> {
        self.priced_delete(node).refusal
    }

    /// **The delete of `node` rehearsed against the committed
    /// document, kept** (`DocSession::priced`): rehearsed once per
    /// history state and node, and answered from then on.
    fn priced_delete(&self, node: RecipeNodeId) -> PricedDelete {
        let at = self.history.current();
        let mut kept = self
            .priced
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((state, of, priced)) = kept.as_ref()
            && *state == at
            && *of == node
        {
            return priced.clone();
        }
        let priced = self.rehearse_delete(node);
        *kept = Some((at, node, priced.clone()));
        priced
    }

    /// **[`Self::delete_node`]'s action, staged and dropped**: the
    /// nodes it removes and the rows it reports where every door
    /// accepts it, and the refusal where one does not.
    fn rehearse_delete(&self, node: RecipeNodeId) -> PricedDelete {
        let doc = self.committed_doc();
        let staged = match spliced(doc, node) {
            Ok(Some(splice)) => {
                let cascade = splice.deleted.clone();
                self.stage_run(|run| splice.apply(run))
                    .map(|(staged, ())| (cascade, staged.maintenance))
            }
            Ok(None) => self
                .stage_run(|run| run.apply(DocEdit::DeleteNode { id: node }).map(drop))
                .map(|(staged, ())| (vec![node], staged.maintenance)),
            Err(refusal) => Err(refusal),
        };
        match staged {
            Ok((cascade, report)) => PricedDelete {
                affordance: DeleteAffordance::of(doc, node, cascade, &report),
                refusal: None,
            },
            Err(refusal) => PricedDelete {
                affordance: DeleteAffordance::of(doc, node, Vec::new(), &[]),
                refusal: Some(Arc::new(refusal)),
            },
        }
    }

    /// The same door for an action that takes SEVERAL edits, a fixed
    /// list of them: one run of [`Self::commit_run`], so one user
    /// action is one undo.
    fn commit_action(&mut self, edits: Vec<DocEdit<ProfileProgram>>) -> OpOutcome {
        self.commit_run(|run| {
            for edit in edits {
                run.apply(edit)?;
            }
            Ok(())
        })
    }

    /// The same door again, for an action whose later edits name the
    /// ids its earlier ones MINTED: [`Self::stage_run`], then
    /// [`Self::record_run`].
    fn commit_run(
        &mut self,
        action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<(), EditError>,
    ) -> OpOutcome {
        match self.stage_run(action) {
            Ok((staged, ())) => self.record_run(staged, None),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **A creating door's run, recorded**, the node it made on the
    /// outcome ([`OpOutcome::made`]): [`Self::stage_run`], then
    /// [`Self::record_run`], as [`Self::commit_run`] does, with what the
    /// run took over kept between the two. Where `labelled` is given
    /// ([`SessionOp::CreateLabelled`]) the run ends with a `SetLabel`
    /// on that node, so the edits, the minted ids and the netted
    /// maintenance the outcome carries are the one recording's. A
    /// refused creation records nothing, its label included.
    ///
    /// A takeover in the run counts every pick held outside the document
    /// (the session's selection and `outside`'s) as a reader of the
    /// copies it holds a name on, and every one of them follows where
    /// the takeover moved its names, here, at the commit
    /// ([`Self::follow`]). The takeover's own evaluation, where its door
    /// made one, is where the run of the recorded document starts
    /// ([`pncad::document::TakenOver::evaluation`]).
    fn create(
        &mut self,
        labelled: Option<Label>,
        door: Result<Creating, Refusal>,
        outside: &mut dyn Holds,
    ) -> OpOutcome {
        let action = match door {
            Ok(action) => action,
            Err(refusal) => return OpOutcome::refused(refusal),
        };
        let mut held = std::collections::BTreeSet::new();
        select::held_on(&mut self.derived.selection, &mut held);
        select::held_on(outside, &mut held);
        let staged = self.stage_creation(|run| {
            let made = action(run, &|node| held.contains(&node))?;
            if let Some(label) = labelled {
                run.apply(DocEdit::SetLabel {
                    node: made.node,
                    label: Some(label),
                })?;
            }
            Ok(made)
        });
        match staged {
            Ok((staged, Made { node, moved, seed })) => {
                let recorded = self.record_run(staged, seed);
                if recorded.refusal.is_some() {
                    return recorded;
                }
                self.follow(&moved, outside);
                OpOutcome {
                    made: Some(node),
                    ..recorded
                }
            }
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **Every held pick follows a takeover**, at the commit that moved
    /// its names: the session's selection and each pick `outside` holds,
    /// their words spoken from the document the commit made. The one
    /// place a held name follows (`Holds::follow`).
    ///
    /// **The selection's last verdict follows with it, and only where
    /// `moved` names it.** `moved` names a pick only where the door's last
    /// run held the pick's successor as one entity of the pick's own body
    /// (the copy's successor, kept only where that body's table holds it
    /// whole and once). That run is of the document before the door's
    /// last rebinds at most. Those rebinds rewrite selections; a body
    /// they change is one that reads a rewritten selection, and such a
    /// body did not evaluate in that run (it read a name the copy no
    /// longer holds), so `moved` names nothing on it, and the door ran
    /// another round where a pick was held on it. So the body a followed
    /// name is read in, and that body's table, is the same in the made
    /// document as in that run. The followed name denotes there the one
    /// entity the takeover carried the picked one onto: the same face,
    /// so the verdict the picked name had stands for it. A pick `moved`
    /// does not name keeps its name, and its verdict with it.
    ///
    /// The carried verdict is not a verdict on the made document: none
    /// is asked while no run answers it (`name_run` abstains), and the
    /// landing judges the followed name afresh, as it judges every held
    /// name.
    fn follow(&mut self, moved: &pncad::document::Moved, outside: &mut dyn Holds) {
        if moved.is_empty() {
            return;
        }
        let doc = self.history.doc();
        let was = self.derived.selection.clone();
        select::follow(&mut self.derived.selection, moved, doc);
        select::follow(outside, moved, doc);
        // The selection moved only where `moved` named it (above): its
        // last verdict follows it, until the landing judges it.
        if let Some((selection, ..)) = self.derived.verdict.as_mut()
            && *selection == was
        {
            *selection = self.derived.selection.clone();
        }
    }

    /// **One constraint removed** ([`SessionOp::RemoveConstraint`]): a
    /// mate struck out of its placement's draft and the bundle written
    /// as the placement editor writes it ([`Self::drafted`]) — the
    /// freedoms it frees measured where the copy stands, by the slides
    /// its geometry leaves. A value is refused: a freedom is always set.
    fn remove_constraint(&mut self, mate: pncad::document::MateRef) -> OpOutcome {
        let doc = self.committed_doc();
        let is_value = held_bundle(doc, mate.placement)
            .iter()
            .any(|c| c.id == mate.id && c.value().is_some());
        if is_value {
            return OpOutcome::refused(Refusal::ValueNotRemoved {
                node: doc.spoken(mate.placement),
            });
        }
        let op = crate::placement::PlacementEditor::edit_striking(doc, mate)
            .map_err(|error| Refusal::Draft(Box::new(error)))
            .and_then(|tool| self.drafted(&tool));
        self.perform_bundle(op)
    }

    /// **A mate added to `placement`'s bundle** ([`SessionOp::AddMate`]):
    /// the placement editor on it, `mate` a row as written
    /// and `values` typed, applied as the editor applies ([`Self::drafted`]).
    fn add_mate(
        &mut self,
        placement: RecipeNodeId,
        mate: &pncad::document::Mate<Formula>,
        values: Vec<(pncad::document::Coord<Operand>, Formula)>,
    ) -> OpOutcome {
        let doc = self.committed_doc();
        let op = crate::placement::PlacementEditor::edit(doc, placement)
            .map(|mut tool| {
                tool.add_written(doc, mate);
                for (coord, by) in values {
                    tool.type_value(coord, by);
                }
                tool
            })
            .map_err(|error| Refusal::Draft(Box::new(error)))
            .and_then(
                |tool| match (self.drafted(&tool), tool.staged_reads(doc, self.tol)) {
                    // Over a run that stopped, the document's own refusal of the
                    // mate says why it is not made.
                    (Err(Refusal::Stopped(_)), Err(error)) => {
                        Err(Refusal::Edit(Box::new(error.respoken(doc))))
                    }
                    (drafted, _) => drafted,
                },
            );
        self.perform_bundle(op)
    }

    /// **The bundle the placement editor's draft `tool` writes**,
    /// derived against the committed document and its evaluation at the
    /// nodes the draft reads.
    fn drafted(&self, tool: &crate::placement::PlacementEditor) -> Result<SessionOp, Refusal> {
        let doc = self.committed_doc();
        let reads = tool.reads(doc, self.tol);
        let ev = self.read_run(doc, self.evaluation(), &reads)?;
        tool.proposal(doc, &ev, self.tol)
            .map(|proposal| proposal.op())
            .map_err(|error| Refusal::Draft(Box::new(error)))
    }

    /// A drafted [`SessionOp::SetBundle`], performed; its refusal as the
    /// outcome's.
    fn perform_bundle(&mut self, op: Result<SessionOp, Refusal>) -> OpOutcome {
        match op {
            Ok(SessionOp::SetBundle {
                placement,
                base,
                target,
                constraints,
            }) => self.set_bundle(placement, &base, target, constraints),
            Ok(other) => unreachable!("the placement editor drafts a `SetBundle`: {other:?}"),
            Err(refusal) => OpOutcome::refused(refusal),
        }
    }

    /// **A [`SessionOp::SetBundle`] judged by the door, then written**.
    fn judged_bundle(
        &mut self,
        placement: RecipeNodeId,
        base: &PlacementBase,
        target: PlaceTarget,
        constraints: Vec<pncad::document::Constraint<Formula>>,
    ) -> OpOutcome {
        let op = SessionOp::SetBundle {
            placement,
            base: base.clone(),
            target: target.clone(),
            constraints: constraints.clone(),
        };
        let stood = match self.bundle_judgement(&op) {
            Ok(stood) => stood,
            Err(refusal) => return OpOutcome::refused(refusal.into()),
        };
        let outcome = self.set_bundle(placement, base, target, constraints);
        if outcome.refusal.is_none()
            && let Some(stood) = stood
        {
            self.landing = Some(BundleLanding {
                made: self.generation,
                placement,
                holds: held_placement(self.committed_doc(), placement),
                stood,
            });
        }
        outcome
    }

    /// **A copy given a space of its own** ([`SessionOp::IntoOwnSpace`]):
    /// the target edit into a `new_space()`, its bundle as held.
    fn own_space(&mut self, placement: RecipeNodeId) -> OpOutcome {
        let doc = self.committed_doc();
        let Some(base) = held_placement(doc, placement) else {
            return OpOutcome::refused(Refusal::Draft(Box::new(
                crate::placement::PlacementError::NotAPlacement {
                    node: crate::nodes::Named::of(doc, placement),
                },
            )));
        };
        if let Err(refusal) = target_change_held(doc, placement, PlaceTarget::NewSpace) {
            return OpOutcome::refused(refusal);
        }
        let constraints = base.constraints.clone();
        self.judged_bundle(placement, &base, PlaceTarget::NewSpace, constraints)
    }

    /// **`placement`'s bundle written whole** ([`SessionOp::SetBundle`]).
    fn set_bundle(
        &mut self,
        placement: RecipeNodeId,
        base: &PlacementBase,
        target: PlaceTarget,
        constraints: Vec<pncad::document::Constraint<Formula>>,
    ) -> OpOutcome {
        if let Err(refusal) = self.bundle_fresh(placement, base) {
            return OpOutcome::refused(refusal.into());
        }
        if bundle_writes_nothing(self.committed_doc(), placement, base, &target, &constraints) {
            return OpOutcome::default();
        }
        self.commit_run(|run| bundle_run(run, placement, &target, constraints))
    }

    /// The editor's draft is of the target and the bundle `placement`
    /// holds.
    fn bundle_fresh(
        &self,
        placement: RecipeNodeId,
        base: &PlacementBase,
    ) -> Result<(), BundleRefusal> {
        let doc = self.committed_doc();
        if held_placement(doc, placement).as_ref() == Some(base) {
            Ok(())
        } else {
            Err(BundleRefusal::Stale {
                node: doc.spoken(placement),
            })
        }
    }

    /// **One placement of `body` where it stands** ([`SessionOp::Place`]):
    /// into the body's own space, no mate and every slide and spin at
    /// zero (`editor_core::stand`), taking over what read the body along
    /// a seen path — a `⊔` operand, the product — never a copy's source.
    /// The placement reads the body through its source
    /// ([`Self::source_to_place`]), named `name` in the same step where
    /// this placement makes an anonymous one shared.
    fn place(
        &self,
        body: Operand,
        target: Operand,
        name: Option<VarName>,
    ) -> Result<Creating, Refusal> {
        let doc = self.committed_doc();
        let body = as_body(doc, body);
        // Place places a body: a copy is edited by its own placement.
        if let Some((node, _)) = crate::world::read_output(doc, &body)
            && moves_copies(doc, node)
        {
            return Err(Refusal::PlaceOnACopy {
                copy: doc.spoken(node),
            });
        }
        // Asked of the body itself, since the one source that reads a
        // family may be of one member of it.
        self.require_placeable(&body.clone().into())?;
        let source = self.source_to_place(&body)?;
        let placed = match source {
            Some(source) => {
                let through = doc.through_sources(source);
                member_at(Operand::Var(through.read), &through.at)
            }
            None => body.clone().into(),
        };
        self.require_placeable(&placed)?;
        if let (Some(source), Some(_)) = (source, &name)
            && doc.var_name(source).is_some()
        {
            return Err(Refusal::SourceIsNamed {
                source: doc.spoken_var(source),
            });
        }
        let takeover = Takeover::of(doc, [&placed], Makes::Joined, None);
        takeover.stranded_pick(doc)?;
        Ok(taking_over(takeover, move |run| {
            let read = match source {
                Some(source) => {
                    if let Some(name) = name.clone() {
                        run.apply(DocEdit::RenameVar {
                            var: source.into(),
                            name: Some(name),
                        })?;
                    }
                    Operand::Var(source)
                }
                None => body,
            };
            let placement = placed_as_it_stands(run, read, target)?;
            if let (None, Some(name)) = (source, name)
                && let Some(minted) = run.doc().copied_read(placement)
            {
                run.apply(DocEdit::RenameVar {
                    var: minted.into(),
                    name: Some(name),
                })?;
            }
            Ok(Wrote::one(placement))
        }))
    }

    /// **The source a Place of `body` shares**
    /// ([`crate::world::source_to_place`]); several refuse
    /// [`Refusal::SeveralSources`], each offered as the body to place.
    fn source_to_place(&self, body: &Operand) -> Result<Option<VarId>, Refusal> {
        let doc = self.committed_doc();
        crate::world::source_to_place(doc, body).map_err(|sources| Refusal::SeveralSources {
            body: crate::world::read_var(doc, body)
                .map_or_else(|| doc.spoken_var(sources[0]), |var| doc.spoken_var(var)),
            sources: sources
                .iter()
                .map(|&source| doc.spoken_var(source))
                .collect(),
        })
    }

    /// **The document's door on the placement editor's `op`**, a
    /// [`SessionOp::SetBundle`], judged without committing it: the op's
    /// edits run on a scratch recording of the committed document and the
    /// result is solved, so the editor holds a draft the door would
    /// refuse — mates repeating an equation, two spaces, a side off the
    /// copy, a pick its kind cannot read — or one whose copy would not
    /// stand ([`Refusal::PlacementFails`]), and commits only what lands.
    /// Nothing enters the document or the history.
    ///
    /// # Errors
    ///
    /// The refusal `op` would land with.
    pub fn bundle_door(&self, op: &SessionOp) -> Result<(), Refusal> {
        self.bundle_judgement(op).map(drop).map_err(Refusal::from)
    }

    /// **[`Self::bundle_door`]'s judgement, with where its scratch solve
    /// stands every copy**, kept per generation and op, so the panel,
    /// the picture and the op's landing solve one change once.
    pub fn bundle_judgement(&self, op: &SessionOp) -> BundleJudgement {
        let at = (self.generation, self.copies_settled());
        self.bundles.get_or(at, op, || match op {
            SessionOp::SetBundle {
                placement,
                base,
                target,
                constraints,
            } => self
                .bundle_judged(*placement, base, target, constraints)
                .map(|stood| stood.map(Arc::new)),
            other => unreachable!("only the placement editor's bundle is judged: {other:?}"),
        })
    }

    /// **The placement editor's bundle** ([`crate::placement::PlacementEditor::proposal`])
    /// against the landed pair, kept per landed generation and the draft
    /// `tool` holds, so the panel's frames, the picture and the offer
    /// derive one draft state once; with the landed document it was
    /// derived against. While the run goes on and has no result yet for a
    /// node that the draft reads, it is the one last derived of the draft, and
    /// of a draft changed since then the one derived against the last whole
    /// run: what the panel lists does not go while the change before is
    /// worked out.
    /// `None` before any run lands, and where there is no such one.
    pub fn placement_proposal(
        &self,
        tool: &crate::placement::PlacementEditor,
    ) -> Option<crate::placement::LandedProposal<'_>> {
        let landed = self.landed()?;
        let run = self.derived.landed.as_ref()?;
        let (doc, ev) = run.pair();
        let inputs = tool.proposal_inputs();
        let waits = run.goes_on()
            && (self.draft_reads(tool, doc, run.generation).iter())
                .any(|&node| run.owed(node).is_some());
        let proposed = match waits {
            true => match self.proposals.last(|kept| *kept == inputs) {
                Some(proposed) => proposed,
                None => {
                    let (doc, ev) = self.derived.whole.as_ref()?;
                    // One made since then is not in it to be read.
                    (tool.door()).filter(|door| doc.node(door.placement).is_some())?;
                    self.proposals.get_or(landed, &inputs, || {
                        Arc::new(tool.proposal(doc, ev, self.tol))
                    })
                }
            },
            false => self.proposals.get_or(landed, &inputs, || {
                Arc::new(tool.proposal(doc, ev, self.tol))
            }),
        };
        Some(crate::placement::LandedProposal { doc, proposed })
    }

    /// **The way out of `tool`'s two refused mates**
    /// ([`crate::one_mate::WayOut::find`]), kept per landed generation
    /// and draft. Each change it asks of is judged by where it stands the
    /// copy alone ([`Self::copy_stands`]). While a value is dragged it is the answer last given for the
    /// draft, neither solved again at each landing nor taken away; asked
    /// otherwise while the picture answers an older document than the
    /// committed one, which it would be judged against, it is empty.
    pub fn way_out(&self, tool: &crate::placement::PlacementEditor) -> crate::one_mate::WayOut {
        let key = (tool.proposal_inputs(), tool.pending().is_some());
        if self.gesture.held().is_some() {
            return self.ways_out.last(|kept| *kept == key).unwrap_or_default();
        }
        if self.run_for_draft(tool).is_err() {
            return crate::one_mate::WayOut::default();
        }
        let (Some(landed), Some((doc, ev))) = (self.landed(), self.landed_pair()) else {
            return crate::one_mate::WayOut::default();
        };
        self.ways_out.get_or(landed, &key, || {
            crate::one_mate::WayOut::find(doc, ev, self.tol, tool, |op| self.copy_stands(op))
        })
    }

    /// **Where the door would stand `op`'s own copy**, `op` a
    /// [`SessionOp::SetBundle`]: the pose that [`Self::bundle_judgement`]
    /// gives it, read off a scratch run of the copy's reads alone over the
    /// landed run, so nothing that only reads the copy, such as the
    /// product, is made again for it. `None` where the door refuses `op`.
    /// It keeps nothing for the press, which is judged whole.
    fn copy_stands(&self, op: &SessionOp) -> Option<pncad::geom_core::RigidMotion<f64>> {
        let SessionOp::SetBundle {
            placement,
            base,
            target,
            constraints,
        } = op
        else {
            return None;
        };
        let doc = self.committed_doc();
        self.bundle_fresh(*placement, base).ok()?;
        if bundle_writes_nothing(doc, *placement, base, target, constraints) {
            // The copy stays put.
            let (doc, ev) = self.landed_pair()?;
            return pncad::document::SolvedPoses::of(doc, ev).relative(*placement);
        }
        let mut run = Recording::start(doc, self.tol);
        bundle_run(&mut run, *placement, target, constraints.clone()).ok()?;
        savable(run.doc(), self.tol).ok()?;
        let prior = match &self.derived.landed {
            Some(landed) if landed.owed(*placement).is_some() => {
                (self.derived.whole.as_ref()).map(|(_, evaluation)| &**evaluation)
            }
            _ => self.landed_evaluation(),
        };
        let evaluation = self.read_run(run.doc(), prior, &[*placement]).ok()?;
        pncad::document::SolvedPoses::of(run.doc(), &evaluation).relative(*placement)
    }

    /// **Where the last `SetBundle` committed stands every copy, until
    /// its run is drawn**: while the copy that the picture draws is of a
    /// run before its generation (`drawn` says of which, by the placement),
    /// and the document still holds the bundle it wrote (an undo
    /// takes it out, a redo puts it back; any other change leaves it).
    /// It is the committed document's pose, so it holds whatever the
    /// editor does — closed, or on another placement — and a canceled
    /// run keeps it until the next picture.
    pub fn bundle_landing(
        &self,
        drawn: impl FnOnce(RecipeNodeId) -> Option<Generation>,
    ) -> Option<Arc<Stood>> {
        let landing = self.landing.as_ref()?;
        let undrawn = drawn(landing.placement).is_none_or(|drawn| drawn < landing.made);
        let held = held_placement(self.committed_doc(), landing.placement) == landing.holds;
        (undrawn && held).then(|| Arc::clone(&landing.stood))
    }

    /// **What would relate the bodies of the draft `tool` holds between
    /// two spaces**, read off scratch runs of each act over the committed
    /// document: the placement moved into the space a held `to` reads,
    /// and the body picked placed into the draft's target instead, the
    /// draft written with either. One rule says which is a press
    /// ([`Self::tried`]), and what stopped an act that is none is kept.
    /// `None` while the picture answers another document than the
    /// committed one or a change is landing, when neither can be asked,
    /// and where nothing in the draft reads another space.
    pub fn relating(&self, tool: &crate::placement::PlacementEditor) -> Option<Arc<Relating>> {
        let landed = self.landed().filter(|_| !self.busy())?;
        if tool.landing().is_some() {
            return None;
        }
        let related = self.relating.get_or(landed, &tool.proposal_inputs(), || {
            let (doc, ev) = self.landed_pair()?;
            let spaces: std::collections::BTreeSet<VarId> = tool
                .off_target(doc, ev)
                .into_iter()
                .map(|(_, space)| space)
                .collect();
            (!spaces.is_empty()).then(|| {
                let mut relating = Relating::default();
                let kept = self.kept.trying();
                for space in spaces {
                    self.try_into(tool, space, &kept, &mut relating);
                }
                self.try_here(tool, &kept, &mut relating);
                Related {
                    acts: Arc::new(relating),
                    _tried: kept,
                }
            })
        });
        related.map(|related| related.acts)
    }

    /// **[`Self::relating`] as the panel shows it**: the answer, and
    /// whether it can be pressed. While a run is out the answer last read
    /// of this placement stands, not to be pressed, so nothing the panel
    /// draws of it leaves under a pointer.
    pub fn relating_shown(
        &self,
        tool: &crate::placement::PlacementEditor,
    ) -> Option<(Arc<Relating>, bool)> {
        if self.busy() || tool.landing().is_some() {
            let placement = tool.proposal_inputs().placement();
            let last = self.relating.last(|of| of.placement() == placement)?;
            return Some((last?.acts, false));
        }
        Some((self.relating(tool)?, true))
    }

    /// **The draft `tool` moved into `space` whole**, tried: the press the
    /// panel makes of it ([`crate::placement::PlacementEditor::set_target`]).
    fn try_into(
        &self,
        tool: &crate::placement::PlacementEditor,
        space: VarId,
        kept: &KeptResults<f64>,
        relating: &mut Relating,
    ) {
        let Some((doc, ev)) = self.landed_pair() else {
            return;
        };
        let Some(from) = tool.door().and_then(|door| doc.node_space(door.placement)) else {
            return;
        };
        let mut moved = tool.clone();
        moved.set_target(PlaceTarget::space(space));
        let run = Recording::start(doc, self.tol);
        match self.tried(moved, run, (doc, ev), from, kept) {
            Ok((_, Tried::Lands(leaves))) => {
                relating.into.insert(space, leaves);
            }
            Ok((_, Tried::Breaks(what))) => {
                relating.stopped.push((space, Stopped::IntoBreaks(what)));
            }
            Ok((_, Tried::StillHeld)) => {}
            Err(refusal) => {
                let held = crate::placement::Held::new(refusal);
                relating.stopped.push((space, Stopped::Into(held)));
            }
        }
    }

    /// **The body the draft's `to` is picked on, placed into the draft's
    /// target and mated there**, tried. Nothing is where there is no one
    /// such act: a copy picked, a new space for a target, a body whose
    /// source is still to be named or chosen
    /// ([`crate::world::place_asks`]).
    fn try_here(
        &self,
        tool: &crate::placement::PlacementEditor,
        kept: &KeptResults<f64>,
        relating: &mut Relating,
    ) {
        let Some((doc, ev)) = self.landed_pair() else {
            return;
        };
        let Some(body) = tool.off_target_body(doc, ev) else {
            return;
        };
        let Some(into) = tool
            .target()
            .and_then(crate::placement::PlacementEditor::target_space)
        else {
            return;
        };
        if crate::world::place_asks(doc, &body.read) != crate::world::PlaceAsks::Nothing {
            return;
        }
        let read = body.read.clone().into();
        let tried = self.require_placeable(&read).and_then(|()| {
            let mut run = Recording::start(doc, self.tol);
            let copy = place_in(&mut run, &body.read, into)
                .map_err(|error| Refusal::Edit(Box::new(error.respoken(doc))))?;
            let placed = run.doc().clone();
            // Whether or not a history could hold it.
            let stood = self.try_out(&placed, kept).map_err(stopped)?;
            let seated = tool
                .clone()
                .seated_on_copy((&placed, &stood), body.node, copy);
            let (proposal, tried) = self.tried(seated, run, (&placed, &stood), body.space, kept)?;
            Ok((copy, proposal, tried))
        });
        match tried {
            Ok((copy, proposal, Tried::Lands(leaves))) => {
                let wrote = proposal.wrote();
                let op = SessionOp::PlaceAndSetBundle {
                    body: body.read.clone(),
                    into,
                    copy,
                    placement: proposal.door.placement,
                    base: proposal.door.base,
                    target: proposal.target,
                    constraints: proposal.bundle,
                };
                relating.here = Some(PlaceHere {
                    body,
                    op,
                    wrote,
                    leaves,
                });
            }
            // It writes to nothing already there, so it breaks nothing.
            Ok((_, _, Tried::Breaks(_) | Tried::StillHeld)) => {}
            Err(refusal) => {
                let held = crate::placement::Held::new(refusal);
                relating
                    .stopped
                    .push((body.space, Stopped::Here(body, held)));
            }
        }
    }

    /// **Whether writing `draft` whole is a press, by its outcome**: its
    /// bundle, derived against `over`, is written on `run`, and the
    /// document that makes is solved. It is a press where the placement
    /// stands, the draft then holds nothing, and it raises no failure
    /// ([`Self::raised`]);
    /// what it leaves behind in `from` and what it breaks are read off
    /// that same run. It reads what every node of the document stands
    /// for, since any may be one it breaks.
    ///
    /// # Errors
    ///
    /// What the press would be refused with, and [`Refusal::Stopped`]
    /// where its run left a node owed.
    fn tried(
        &self,
        mut draft: crate::placement::PlacementEditor,
        mut run: Recording<'_, ProfileProgram>,
        over: (&Doc<ProfileProgram>, &Evaluation<f64>),
        from: VarId,
        kept: &KeptResults<f64>,
    ) -> Result<(crate::placement::PlacementProposal, Tried), Refusal> {
        let drafted = |error| Refusal::Draft(Box::new(error));
        let (doc, ev) = over;
        let proposal = draft.proposal(doc, ev, self.tol).map_err(drafted)?;
        let placement = proposal.door.placement;
        let refused = |error: EditError| Refusal::Edit(Box::new(error.respoken(doc)));
        bundle_run(
            &mut run,
            placement,
            &proposal.target,
            proposal.bundle.clone(),
        )
        .map_err(refused)?;
        let after = run.finish().map_err(refused)?;
        savable(&after.doc, self.tol)?;
        let ran = self.try_out(&after.doc, kept).map_err(stopped)?;
        let stood = Self::standing_at(&after.doc, placement, ran, kept)?.evaluation;
        draft.land(proposal.op(), proposal.wrote());
        let _ = draft.landed(&after.doc);
        let then = draft
            .proposal(&after.doc, &stood, self.tol)
            .map_err(drafted)?;
        if !bundle_writes_nothing(
            &after.doc,
            placement,
            &then.door.base,
            &then.target,
            &then.bundle,
        ) {
            return Ok((proposal, Tried::StillHeld));
        }
        let standing = crate::world::RunStanding::of(&stood);
        let raised = self.raised(&after.doc, &stood);
        let tried = if raised.is_empty() {
            Tried::Lands(crate::placement::said_left(&after.doc, &standing, from))
        } else {
            Tried::Breaks(crate::placement::said_broken(
                &after.doc,
                &after.maintenance,
                &raised,
            ))
        };
        Ok((proposal, tried))
    }

    /// **The failures a person sees in `doc`, a scratch document `ev`
    /// answers, that the landed one does not have**: a node's own, the
    /// product's, and a body nothing uses.
    fn raised(&self, doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>) -> crate::placement::Raised {
        let Some(landed) = &self.derived.landed else {
            return crate::placement::Raised::default();
        };
        let was = match &landed.gather {
            Some(_) => product::Faults::landed(
                &landed.doc,
                &landed.evaluation,
                landed.product_fault().map(ProductError::kind),
            ),
            // Its own gather is not in yet, so it is made here.
            None => product::Faults::of(&landed.doc, &landed.evaluation, self.tol),
        };
        product::Faults::of(doc, ev, self.tol).raised_since(&was)
    }

    /// **`run` is the landed one**. What was tried on the state before it is
    /// let go of ([`Self::let_go_of_trials`]) as the first part of another
    /// document's run lands: a later part of one run is of the same document,
    /// so an act tried on an earlier is pressed for nothing still.
    fn stand(&mut self, run: LandedRun) {
        if self.landed_generation() != Some(run.generation) {
            self.let_go_of_trials();
        }
        self.derived.landed = Some(Arc::new(run));
    }

    /// The acts tried on the state before this one are offered no more: what
    /// their trials used goes, but for what a run of the document used too.
    fn let_go_of_trials(&mut self) {
        self.trial_bench = None;
        self.trying = self.kept.trying();
    }

    /// The landed evaluation, what a scratch run starts from.
    fn landed_evaluation(&self) -> Option<&Evaluation<f64>> {
        self.landed_pair().map(|(_, ev)| ev)
    }

    /// [`try_out`] on this thread, which waits for it.
    fn try_out(&self, doc: &Doc<ProfileProgram>, kept: &KeptResults<f64>) -> Ran {
        let nobody = pncad::document::CancelToken::new();
        try_out(doc, kept, (&self.eval_options(), &nobody), self.tol)
    }

    /// **`nodes` of a scratch document, and what they read, evaluated**
    /// ([`editor_core::eval::evaluate_reads`]): what a trial that reads
    /// them alone runs. The member budget is charged for those nodes
    /// alone, so a family that they do not read leaves the trial as it is
    /// in a document without it.
    ///
    /// # Errors
    ///
    /// How the run stopped before one of `nodes`: the trial is not known
    /// to fail, it could not be made.
    fn read_run(
        &self,
        doc: &Doc<ProfileProgram>,
        prior: Option<&Evaluation<f64>>,
        nodes: &[RecipeNodeId],
    ) -> Result<Evaluation<f64>, pncad::document::Stopped> {
        let read = editor_core::eval::evaluate_reads(
            doc,
            nodes,
            prior.map(|ev| ev as _),
            &pncad::document::CancelToken::new(),
            &self.eval_options(),
            self.tol,
        )?;
        Ok(read.into_evaluation())
    }

    /// A [`SessionOp::PlaceAndSetBundle`] judged as a `SetBundle` is, and
    /// written.
    fn place_and_set_bundle(&mut self, op: &SessionOp) -> OpOutcome {
        let SessionOp::PlaceAndSetBundle { placement, .. } = op else {
            unreachable!("asked of its own op: {op:?}")
        };
        let (staged, stood) = match self.placed_and_judged(op) {
            Ok(judged) => judged,
            Err(refusal) => return OpOutcome::refused(refusal.into()),
        };
        let outcome = self.record_run(staged, None);
        if outcome.refusal.is_none() {
            self.landing = Some(BundleLanding {
                made: self.generation,
                placement: *placement,
                holds: held_placement(self.committed_doc(), *placement),
                stood: Arc::new(stood),
            });
        }
        outcome
    }

    /// **A [`SessionOp::PlaceAndSetBundle`] run on a scratch recording and
    /// solved**: the run, not yet recorded, and where it stands every copy.
    ///
    /// # Errors
    ///
    /// The refusal the op lands with.
    fn placed_and_judged(
        &self,
        op: &SessionOp,
    ) -> Result<(Recorded<ProfileProgram>, Stood), BundleRefusal> {
        let SessionOp::PlaceAndSetBundle {
            body,
            into,
            copy,
            placement,
            base,
            target,
            constraints,
        } = op
        else {
            unreachable!("asked of its own op: {op:?}")
        };
        let doc = self.committed_doc();
        self.bundle_fresh(*placement, base)?;
        let refused = |error: EditError| BundleRefusal::Edit(Box::new(error.respoken(doc)));
        let mut run = Recording::start(doc, self.tol);
        if place_in(&mut run, body, *into).map_err(refused)? != *copy {
            return Err(BundleRefusal::Stale {
                node: doc.spoken(*placement),
            });
        }
        bundle_run(&mut run, *placement, target, constraints.clone()).map_err(refused)?;
        let staged = run.finish().map_err(refused)?;
        let (prior, kept) = (self.landed_evaluation(), self.kept.trying());
        let stood = self.stood(&staged.doc, *placement, prior, &kept)?;
        Ok((staged, stood))
    }

    /// [`Self::bundle_judgement`] of a `SetBundle`'s parts, solved over the
    /// document's kept results, so only what the bundle moves is worked out
    /// again.
    fn bundle_judged(
        &self,
        placement: RecipeNodeId,
        base: &PlacementBase,
        target: &PlaceTarget,
        constraints: &[pncad::document::Constraint<Formula>],
    ) -> Result<Option<Stood>, BundleRefusal> {
        let doc = self.committed_doc();
        self.bundle_fresh(placement, base)?;
        if bundle_writes_nothing(doc, placement, base, target, constraints) {
            return Ok(None);
        }
        let mut run = Recording::start(doc, self.tol);
        bundle_run(&mut run, placement, target, constraints.to_vec())
            .map_err(|error| BundleRefusal::Edit(Box::new(error.respoken(doc))))?;
        let (prior, kept) = (self.landed_evaluation(), self.kept.trying());
        self.stood(run.doc(), placement, prior, &kept).map(Some)
    }

    /// **Where `doc`, a scratch document, stands every copy**, solved
    /// over the document's kept results; refused as its commit would be,
    /// where the history cannot hold it, and where `placement`'s does not
    /// stand. Of a run that stopped it is every copy that settled, and
    /// `placement`'s in any case, run by itself, over the run `prior`, where
    /// that run had not reached it. While the landed run is part of one it is
    /// `placement`'s and the copies that it has: to run the rest here is to
    /// work out what it is at.
    fn stood(
        &self,
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
        prior: Option<&Evaluation<f64>>,
        kept: &KeptResults<f64>,
    ) -> Result<Stood, BundleRefusal> {
        savable(doc, self.tol)?;
        if let Some(run) = (self.derived.landed.as_ref()).filter(|run| !run.is_whole()) {
            let settled = |copy: &RecipeNodeId| run.owed(*copy).is_none();
            let mut copies: Vec<_> = doc.placements().into_iter().filter(settled).collect();
            let prior = match settled(&placement) {
                true => prior,
                false => (self.derived.whole.as_ref()).map(|(_, evaluation)| &**evaluation),
            };
            copies.push(placement);
            let evaluation = self.read_run(doc, prior, &copies);
            return Self::standing_at(
                doc,
                placement,
                evaluation.map_err(BundleRefusal::Stopped)?,
                kept,
            );
        }
        let evaluation = match self.try_out(doc, kept) {
            Ok(whole) => whole,
            Err(run) if run.owed(placement).is_none() => run.reads_settled().into_evaluation(),
            Err(_) => (self.read_run(doc, prior, &[placement])).map_err(BundleRefusal::Stopped)?,
        };
        Self::standing_at(doc, placement, evaluation, kept)
    }

    /// Where `evaluation`, a run of `doc`, stands every copy it holds;
    /// refused where `placement`'s does not stand.
    fn standing_at(
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
        evaluation: Evaluation<f64>,
        kept: &KeptResults<f64>,
    ) -> Result<Stood, BundleRefusal> {
        let solved = pncad::document::SolvedPoses::of(doc, &evaluation);
        match (solved.fault(placement), solved.relative(placement)) {
            (Some(fault), _) => Err(BundleRefusal::Fails {
                fault: Some(Box::new(fault.clone())),
            }),
            (None, Some(_)) => Ok(Stood {
                copies: doc
                    .placements()
                    .into_iter()
                    .filter_map(|copy| Some((copy, (solved.space(copy)?, solved.relative(copy)?))))
                    .collect(),
                evaluation: Arc::new(evaluation),
                _tried: kept.clone(),
            }),
            (None, None) => Err(BundleRefusal::Fails { fault: None }),
        }
    }

    /// **An action's edits, applied and not yet recorded**, beside what
    /// `action` answered.
    ///
    /// `action` records its edits on the [`Recording`] it is handed — an
    /// insert through [`Recording::insert`], which answers the id it
    /// minted, so a later edit names the node the door actually
    /// created.
    ///
    /// **All or nothing**: each edit is applied to the value the last
    /// one produced and nothing is recorded until [`Self::record_run`]
    /// takes the result. A refused edit ends the run — the recording
    /// answers its refusal from then on, `finish` included — so a
    /// refusal leaves the session on the document it started from
    /// whether or not `action` stops at it, and so does a caller that
    /// drops the staged run. That is purity doing the work — no
    /// rollback exists to be got wrong.
    fn stage_run<T>(
        &self,
        action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<T, EditError>,
    ) -> Result<(Recorded<ProfileProgram>, T), Refusal> {
        // Nothing the door decides is recorded: the edits are the
        // history.
        let mut run = Recording::start(self.history.doc(), self.tol);
        let answer = action(&mut run);
        let refused = |error| Refusal::Edit(Box::new(error));
        let staged = run.finish().map_err(refused)?;
        let answer = answer.map_err(refused)?;
        if staged.edits.is_empty() {
            unreachable!("an action commits at least one edit")
        }
        Ok((staged, answer))
    }

    /// **A creation's run, staged** ([`Self::stage_run`]), and refused
    /// where a placement it moves into another space leaves a reader in
    /// the space it was in: a node whose reads the move puts in two
    /// spaces, or the product reading a body out of the world. The door
    /// admits such an edit; a creation that writes one as a step of
    /// making something else does not leave it owed. The one check the
    /// press and each offer of it ask.
    fn stage_creation<T>(
        &self,
        action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<T, EditError>,
    ) -> Result<(Recorded<ProfileProgram>, T), Refusal> {
        let (staged, made) = self.stage_run(action)?;
        let doc = self.committed_doc();
        let moved: Vec<(RecipeNodeId, VarId)> = staged
            .edits
            .iter()
            .filter_map(|edit| match edit {
                DocEdit::SetParam {
                    node,
                    slot: SlotId::Operand(OperandSlot::Space),
                    ..
                } => Some((*node, staged.doc.node_space(*node)?)),
                _ => None,
            })
            .collect();
        if moved.is_empty() {
            return Ok((staged, made));
        }
        let Some(reader) = staged.maintenance.iter().find_map(left_reading) else {
            return Ok((staged, made));
        };
        // Of several moved, the one the reader reads.
        let reading = match &reader {
            StillReads::Node(node) => Some(node.id()),
            StillReads::Product { .. } => doc.product().and_then(|var| doc.operation_of(var)),
        };
        let (placement, into) = moved
            .iter()
            .copied()
            .find(|&(placement, _)| {
                reading.is_some_and(|node| {
                    node == placement || doc.readers(placement, false).contains(&node)
                })
            })
            .unwrap_or(moved[0]);
        let reader = match reader {
            StillReads::Product { .. } => in_the_product(doc, placement),
            StillReads::Node(_) => reader,
        };
        Err(Refusal::SpaceStillRead {
            copy: doc.spoken(placement),
            placement: Some(placement),
            into: Box::new(Stands::at(doc, into)),
            reader,
        })
    }

    /// **A staged run, recorded**: the whole run is one history state,
    /// so one user action is one undo.
    ///
    /// `seed` is what the action evaluated of the document on the way.
    fn record_run(
        &mut self,
        staged: Recorded<ProfileProgram>,
        seed: Option<pncad::document::Answered>,
    ) -> OpOutcome {
        let Recorded {
            doc,
            edits,
            maintenance,
            minted,
        } = staged;
        let notice = match self.history.commit(doc) {
            Ok((_, notice)) => notice,
            Err(error) => return OpOutcome::refused(error.into()),
        };
        let committed = edits;
        let pruned = self
            .display
            .prune(self.history.doc(), &self.run_standing(), None);
        self.request_eval_from(seed);
        OpOutcome {
            committed,
            maintenance,
            // The ids the run minted, out to whoever asked for the
            // action — in the order the edits applied, which is the
            // order a caller that built one edit from another's id
            // reasoned in.
            minted: minted.into_iter().flatten().collect(),
            history: notice,
            ..OpOutcome::from_prune(pruned)
        }
    }

    /// **The one submit**: mint the next generation and hand the shown
    /// document to the seam.
    fn request_eval(&mut self) {
        self.request_eval_from(None);
    }

    /// [`Self::request_eval`], of a document there was
    /// ([`Self::forward_from`]).
    fn request_eval_back(&mut self) {
        self.request_eval();
        self.forward_from = self.generation;
    }

    /// [`Self::request_eval`], where `seed` is what the action that made
    /// the document evaluated of it.
    fn request_eval_from(&mut self, seed: Option<pncad::document::Answered>) {
        // **Every route that changes the shown document passes here**,
        // which is why the range run is stopped and its reading dropped
        // here: a commit, a gesture preview, an undo, an open, a new
        // document. `clear_for_new_document` drops the reading too, before
        // this runs, so the stop does not ask whether one was held. TWO
        // callers do not change the document — `Reevaluate`, and a
        // save-as into a different directory, which resubmits the same
        // document against a new resolver (`SessionOp::Save`'s row in
        // the mid-gesture table argues that half) — and discarding for
        // them too is the conservative direction: a range
        // recomputed on request costs a button press, a stale one costs
        // a wrong decision.
        self.derived.range = None;
        self.ranger.stop();
        self.generation = self.generation.next();
        if self.derived.scratch.is_none() {
            self.standing = self.generation;
        }
        self.exhausted = None;
        self.told_to_stop = false;
        self.on_its_way = None;
        // The shown document itself, which the session and the request share.
        let requested = Arc::clone(self.doc_shared());
        // Another document's results serve this one nothing.
        if self.kept_of != requested.id() {
            self.kept_of = requested.id();
            self.kept = KeptResults::default();
            self.let_go_of_trials();
            self.bundles = crate::generation::GenerationMemo::default();
            self.relating = crate::generation::GenerationMemo::default();
        }
        // A door's evaluation of this document answers the names that
        // followed its takeover until this run lands
        // ([`Self::name_run`]).
        self.derived.names = match &seed {
            // The door's run answers names of the shown document only
            // where it is a run of that document: a door whose last
            // round wrote rebinds, or a run the action went on past (a
            // label, a combine's deletes), ran on an earlier one.
            Some(seed) if **seed.doc() == *requested => {
                self.derived.seeded = Some(SeededRun {
                    generation: self.generation,
                    doc: Arc::clone(&requested),
                    evaluation: Arc::clone(seed.evaluation()),
                });
                Names::Seeded
            }
            _ if self
                .derived
                .landed
                .as_ref()
                .is_some_and(|run| *run.doc == *requested) =>
            {
                Names::Landed
            }
            _ => Names::Abstain,
        };
        self.requested_resolver = self.run_resolver();
        // The landing this request will replace no longer wants its door,
        // nor its certified clearances: its rows say certifying stopped,
        // which stays true if this request is cancelled in turn.
        // An act tried on the document this one replaces answers nothing.
        self.door.cancel();
        self.door_asked = None;
        self.certifier.cancel();
        self.trials.cancel();
        if let Some(run) = self.derived.landed.as_mut()
            && matches!(run.clearances, Clearances::Certifying)
        {
            let run = Arc::make_mut(run);
            run.clearances = Clearances::Stopped;
            run.settled += 1;
        }
        self.eval.submit(EvalRequest {
            generation: self.generation,
            doc: Arc::clone(&requested),
            tol: self.tol,
            resolver: self.requested_resolver.clone(),
            kept: (
                self.kept.clone(),
                match self.derived.scratch {
                    Some(_) => RunOf::Preview,
                    None => RunOf::Committed,
                },
            ),
        });
    }
}

/// `of` each node that `run` has no result for yet.
fn of_each_owed<T>(
    run: &pncad::document::Underway<f64>,
    of: impl Fn(RecipeNodeId) -> Option<T>,
) -> Arc<std::collections::BTreeMap<RecipeNodeId, T>> {
    let owed = (run.order().iter()).filter(|&&id| run.owed(id).is_some());
    Arc::new(owed.filter_map(|&id| Some((id, of(id)?))).collect())
}

/// Whether `run` finished a body of `node`, for a picture to draw.
fn has_a_body(run: &Evaluation<f64>, node: RecipeNodeId) -> bool {
    !pncad::select::NodePick::bodies(run, node).is_empty()
}

/// **The one `SetProgram` [`SessionOp::EditSteps`] commits**, or
/// `None` when it would write nothing.
fn set_program_of(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    base: &ProfileProgram<Formula>,
    loops: Vec<LoopEntry<Formula>>,
    ids: Vec<Vec<Option<StepId>>>,
) -> Result<Option<DocEdit<ProfileProgram>>, Refusal> {
    // A path is written in the same steps, and by the same door.
    let Some((_, current)) = sketch::steps_of(doc, node) else {
        return Err(Refusal::NoSteps {
            node: doc.spoken(node),
        });
    };
    // The editor's program is an edit OF the program it loaded;
    // over any other program it would be a guess about what the
    // person meant. Compared as written and by value, so a value
    // moved since the load refuses and a unit rewrite does not.
    if sketch::written_program(doc, current) != *base {
        return Err(Refusal::StepsEditStale {
            node: doc.spoken(node),
        });
    }
    let loops = carry_unmoved(doc, current, loops, &ids);
    // The carried loops read each unmoved argument's variable, so
    // they are compared with the program re-authored.
    let authored = ProfileProgram {
        loops: current.loops.iter().map(LoopEntry::authored).collect(),
        ids: current.ids.clone(),
        on: None,
    };
    let unchanged = sketch::is_committed(&authored, &loops, &ids);
    Ok((!unchanged).then_some(DocEdit::SetProgram {
        node,
        loops,
        ids,
        fresh: Vec::new(),
    }))
}

/// **Author a finding's assertion** ([`SessionOp::AssertQuieting`]):
/// the kernel's own edits for it (`Quieting::record`), one action.
/// **Its own check**: a document that already holds an assertion
/// saying the claim (`Quieting::held_in`) refuses
/// [`Refusal::ClaimHeld`], so the same offer taken twice authors one
/// assertion. A read the claim names that the document no longer
/// holds is the insert door's to refuse, in its own words.
fn assert_quieting(
    doc: &Doc<ProfileProgram>,
    quieting: pncad::document::Quieting,
) -> Result<Creating, Refusal> {
    if let Some(held) = quieting.held_in(doc) {
        return Err(Refusal::ClaimHeld {
            assertion: doc.spoken(held),
        });
    }
    Ok(creating(move |run| quieting.record(run)))
}

/// **Write a finding's number in the assertion that fails**
/// ([`SessionOp::Recount`]), the kernel's own edit for it
/// (`Recount::edit`). Where the assertion says it already the change is
/// refused [`Refusal::ClaimHeld`], so the same offer taken twice is one
/// undo; where it says another number, by the edit's own refusal.
fn recounted(
    doc: &Doc<ProfileProgram>,
    recount: &pncad::document::Recount,
) -> Result<DocEdit<ProfileProgram>, Refusal> {
    if let Some(held) = recount.held_in(doc) {
        return Err(Refusal::ClaimHeld {
            assertion: doc.spoken(held),
        });
    }
    recount
        .edit(doc)
        .map_err(|error| Refusal::Edit(Box::new(error)))
}

/// `node` is of the kind `wanted`, or the typed refusal saying it is not.
fn require_kind(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    wanted: NodeKindWanted,
) -> Result<(), Refusal> {
    if admits(doc, node, wanted) {
        Ok(())
    } else {
        Err(Refusal::WrongNodeKind {
            node: doc.spoken(node),
            wanted,
            each: None,
        })
    }
}

/// **An "Add part…" gesture's frame**: the space it minted, the instance
/// in it, and the display frame written for the space — `None` until the
/// evaluation answering the insert lands, the identity where nothing else
/// was drawn.
#[derive(Debug, Clone, Copy)]
struct Insert {
    space: VarId,
    node: RecipeNodeId,
    frame: Option<pncad::geom_core::RigidMotion<f64>>,
}

/// **What one step did to the selection**: what was selected when it was
/// taken, as the document before it held it, and the node it made where
/// it selects one ([`SessionOp::selects_what_it_makes`]).
#[derive(Debug, Clone)]
struct Pressed {
    replaced: Selection,
    made: Option<RecipeNodeId>,
}

/// **A creation's run, decided and not yet staged**: what a creating
/// door answers once its checks pass, the run answering the node it
/// made — the one a label or a form is about. The door reads the
/// session and writes nothing; [`DocSession::create`] stages the run,
/// labels it where asked, and records it.
///
/// The run is handed which drawn copies a pick outside the document
/// holds a name on (`Recording::take_over`'s `held`), and answers what
/// it took over beside the node it made ([`Made`]).
type Creating = Box<
    dyn FnOnce(
        &mut Recording<'_, ProfileProgram>,
        &dyn Fn(RecipeNodeId) -> bool,
    ) -> Result<Made, EditError>,
>;

/// **What a creation's run made**: the node, where a takeover in it
/// moved the names the copies held (empty where it moved none), and the
/// takeover door's own run under the resolver it ran under, where it
/// made one.
struct Made {
    node: RecipeNodeId,
    moved: pncad::document::Moved,
    seed: Option<pncad::document::Answered>,
}

/// **What a creating door's action wrote** ([`taking_over`]): the node
/// it answers, and what the taken body's readers read in its place.
struct Wrote {
    /// The node the action made, answered as the creation.
    made: RecipeNodeId,
    /// What replaces the taken body: what a copy of it copies.
    replacement: RecipeNodeId,
    /// What the product slot reads where the action wrote a `⊔` over
    /// what is `listed`; `None` for `listed` itself.
    whole: Option<RecipeNodeId>,
    /// The entries a `⊔` lists in the taken body's place: one for a body
    /// or a family, one for each half of a split. No `⊔` lists a `⊔` a
    /// feature wrote.
    listed: Results,
    /// The reads the action wrote that hold the taken body's entities
    /// as themselves (a split's halves): where the kernel's takeover
    /// looks for a successor beside the body (`Recording::take_over`).
    intact: Vec<VarId>,
}

impl Wrote {
    /// `node`, made and read in the taken body's place by every reader.
    fn one(node: RecipeNodeId) -> Self {
        Self {
            made: node,
            replacement: node,
            whole: None,
            listed: Results::One(vec![pncad::document::Spell::One(
                pncad::document::BodyRead::plain(Operand::Node(node)),
            )]),
            intact: Vec::new(),
        }
    }
}

/// **A creating door's run**: `action` makes the result and answers what
/// it wrote ([`Wrote`]), and `takeover` takes the body's readers over by
/// it. The one spelling of a creation; one that takes nothing over is
/// [`creating`].
fn taking_over(
    takeover: Takeover,
    action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<Wrote, EditError> + 'static,
) -> Creating {
    Box::new(move |run, held| {
        let wrote = action(run)?;
        takeover.repoint(run, wrote, held)
    })
}

/// **A measure and the assertion over its output**, one action: the
/// output read at its own kind's dimension, so a bound of another is the
/// door's `assertion_dimension`.
fn asserting(
    primitive: pncad::document::MeasurePrimitive<Operand>,
    relation: pncad::document::AssertionRelation,
    bound: Formula,
) -> Creating {
    creating(move |run| {
        let measured = run.measure(std::slice::from_ref(&primitive))?;
        let [output] = measured.outputs[..] else {
            unreachable!("one primitive measured defines one output")
        };
        let dim = run
            .doc()
            .var(output)
            .and_then(|var| var.kind().dimension())
            .unwrap_or_else(|| bound.dim());
        run.insert(Node::Assertion(pncad::document::Claim::Value {
            value: Formula::var(output, dim),
            bound,
            relation,
        }))
    })
}

/// `action` as a [`Creating`] run that takes nothing over: [`taking_over`]
/// with a takeover of nothing.
fn creating(
    action: impl FnOnce(&mut Recording<'_, ProfileProgram>) -> Result<RecipeNodeId, EditError> + 'static,
) -> Creating {
    taking_over(Takeover::nothing(), move |run| action(run).map(Wrote::one))
}

/// A datum at `space`'s origin, every value zero.
fn datum_in(space: VarId) -> pncad::document::AuthoredNode {
    Node::datum(Operand::Var(space), pncad::document::stand().bundle())
}

/// Insert one path ([`SessionOp::AddPath`]): it reads no node, so there
/// is no kind to refuse here, and its program is the insert door's to
/// judge.
fn add_path(chain: LoopProgram<Formula>) -> Creating {
    creating(move |run| {
        run.insert(Node::Path(ProfileProgram {
            loops: vec![chain.into()],
            ids: Vec::new(),
            on: None,
        }))
    })
}

/// Insert one solid tube ([`SessionOp::AddTube`]): it reads no node, so
/// nothing is checked before the insert.
fn add_tube(
    major_radius: Formula,
    window: pncad::document::TubeWindow<Formula>,
    minor_radius: Formula,
) -> Creating {
    creating(move |run| {
        run.insert(Node::Tube {
            major_radius,
            window,
            minor_radius,
        })
    })
}

/// Insert one hollow tube ([`SessionOp::AddHollowTube`]), `add_tube`'s
/// twin: it reads no node, and its wall is the tube's to judge.
fn add_hollow_tube(
    major_radius: Formula,
    window: pncad::document::TubeWindow<Formula>,
    minor_radius: Formula,
    wall: Formula,
) -> Creating {
    creating(move |run| {
        run.insert(Node::HollowTube {
            major_radius,
            window,
            minor_radius,
            wall,
        })
    })
}

/// `read` placed into the world by the identity bundle: its copy.
fn placed_in_world(
    run: &mut Recording<'_, ProfileProgram>,
    read: pncad::document::BodyRead<Formula>,
) -> Result<VarId, EditError> {
    let placement = run.insert(Node::place(
        read,
        Operand::Var(VarId::WORLD),
        editor_core::stand().bundle(),
    ))?;
    let Some(copy) = run.doc().output(placement, 0) else {
        unreachable!("a placement defines its copy")
    };
    Ok(copy)
}

/// **What a takeover re-points** (spec §5′.3 (a)): what shows the bodies
/// an operation reads along a path the picture is seen through — a `⊔`'s
/// entries and the product slot — read off the committed document
/// before the gesture's own nodes exist; or, for the re-point a person
/// accepts ([`SessionOp::RepointPlacements`]), the placements that read
/// it. No feature gesture re-points a placement's source (Ev, PR 6353).
///
/// Which entries change, and where the result goes, is
/// [`crate::lists::Plan`]'s.
struct Takeover {
    /// What the lists become.
    plan: Plan,
    /// The sources redefined onto the result: empty but for the
    /// accepted re-point ([`Takeover::source`]), which asks only
    /// [`Self::stranded_pick`] of it.
    sources: Vec<VarId>,
    /// What the kernel's takeover reads the result's table under
    /// ([`DocSession::takeover_of`]).
    reads: TakeoverReads,
}

impl Takeover {
    /// The takeover of no body: it re-points nothing.
    fn nothing() -> Self {
        Self {
            plan: Plan::default(),
            sources: Vec::new(),
            reads: TakeoverReads::default(),
        }
    }

    /// The takeover of the bodies `reads` read in `doc`, by an operation
    /// that `makes` its result of them.
    fn of<'r>(
        doc: &Doc<ProfileProgram>,
        reads: impl IntoIterator<Item = &'r pncad::document::BodyRead<Formula>>,
        makes: Makes,
        home: Option<VarId>,
    ) -> Self {
        Self {
            plan: Plan::of(doc, reads, makes, home),
            ..Self::nothing()
        }
    }

    /// **The redefinition of `source`**: the source to be redefined, and
    /// nothing else.
    fn source(source: VarId) -> Self {
        Self {
            sources: vec![source],
            ..Self::nothing()
        }
    }

    /// **The takeover refuses where it would strand a pick**
    /// ([`Refusal::StrandedPick`]): the first reader it re-points that a
    /// pick reads through — a copy of the body that is the pick's own
    /// placement, or a `⊔` whose operand is the piece the pick names,
    /// read by the pick's placement or along its path. A feature's
    /// result, a mirror's union, a combine and a pattern
    /// hold no pieces, and a pick is never re-pointed, so re-pointing
    /// that reader would leave the pick naming a piece its copy no
    /// longer holds.
    fn stranded_pick(&self, doc: &Doc<ProfileProgram>) -> Result<(), Refusal> {
        let picks: Vec<(VarId, &pncad::document::Pick)> = doc
            .vars()
            .iter()
            .filter_map(|(&var, held)| match held.def() {
                pncad::document::VarDef::Pick(pick) => Some((var, pick)),
                _ => None,
            })
            .collect();
        let stranded = |reader: RecipeNodeId, pick: VarId| {
            Err(Refusal::StrandedPick {
                copy: doc.spoken(reader),
                pick: doc.spoken_var(pick),
            })
        };
        let copies = self
            .sources
            .iter()
            .flat_map(|&source| doc.placements_of_var(source));
        for copy in copies {
            let outputs = doc.outputs(copy);
            if let Some(&(pick, _)) = picks
                .iter()
                .find(|(_, held)| outputs.contains(&held.placement))
            {
                return stranded(copy, pick);
            }
        }
        // What a pick's placement copies — down the whole chain of
        // copies, a copy of a copy included — and the
        // path to its piece.
        let reads = |held: &pncad::document::Pick| -> Vec<VarId> {
            let mut copied = Vec::new();
            let mut at = held.placement;
            while let Some(read) = doc
                .operation_of(at)
                .and_then(|node| doc.copied_read(node))
                .map(|source| doc.through_sources(source).read)
            {
                if copied.contains(&read) {
                    break;
                }
                copied.push(read);
                at = read;
            }
            copied.into_iter().chain(held.of.iter().copied()).collect()
        };
        for rewrite in &self.plan.lists {
            let (union, taken) = (rewrite.list, &rewrite.changed);
            let outputs = doc.outputs(union);
            let through = picks.iter().find(|(_, held)| {
                taken.iter().any(|taken| held.of.contains(taken))
                    && reads(held).iter().any(|var| outputs.contains(var))
            });
            if let Some(&(pick, _)) = through {
                return stranded(union, pick);
            }
        }
        Ok(())
    }

    /// **Re-point every reader to what the action `wrote`** (A10), in the
    /// action that authored it: each `⊔` lists it as the plan says, each
    /// body it became an entry of its own, and the product slot reads
    /// what is listed, or the `whole` where that is all it reads; and, for the
    /// accepted re-point alone, each placement of the body copies
    /// `replacement` in its place through the kernel's takeover
    /// (`Recording::take_over`), asked about the `intact` reads beside the
    /// body, which rebinds what read the copy where the result carries its
    /// names, and answers where they moved for the picks `held` says are
    /// held outside the document.
    ///
    /// The `⊔` and product re-points come first, so the takeover reads
    /// the document as the action leaves it.
    fn repoint(
        self,
        run: &mut Recording<'_, ProfileProgram>,
        wrote: Wrote,
        held: &dyn Fn(RecipeNodeId) -> bool,
    ) -> Result<Made, EditError> {
        let Wrote {
            made,
            replacement,
            whole,
            listed,
            intact,
        } = wrote;
        let alone = self.plan.slot_is_the_result();
        for rewrite in self.plan.lists {
            let members = crate::lists::written(rewrite.pieces, &listed);
            crate::lists::set_list(run, rewrite.list, members)?;
        }
        if let Some(pieces) = self.plan.slot {
            let listed = match whole.filter(|_| alone) {
                Some(whole) => Results::One(vec![crate::lists::listing(run.doc(), whole.into())]),
                None => listed,
            };
            let list = crate::lists::written(pieces, &listed);
            crate::lists::write_product(run, list.into_iter().map(Into::into).collect())?;
        }
        let mut taken = run.take_over(
            &self.sources,
            &replacement.into(),
            &intact,
            // The viewer's gesture runs on the UI thread with no token a
            // cancel reaches: a top-level door with no caller's stop.
            (
                &crate::evalseam::options(&self.reads.resolver),
                &pncad::document::CancelToken::new(),
            ),
            self.reads.kept.as_ref(),
            held,
        )?;
        let seed = taken.evaluation.take();
        Ok(Made {
            node: made,
            moved: taken.moved,
            seed,
        })
    }
}

/// **The halves of the one split `node`'s `⊔` reads**, where `node` is a
/// `⊔` spelling exactly a split's two outputs (the split gesture's
/// `above ⊔ below`); empty for any other node.
fn split_halves_read(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<VarId> {
    let Some(Node::Assemble {
        members: pncad::document::Bodies::Spelled(members),
    }) = doc.node(node)
    else {
        return Vec::new();
    };
    let Some(split) = members
        .first()
        .and_then(|member| doc.operation_of(member.read().read))
        .filter(|&at| matches!(doc.node(at), Some(Node::Split { .. })))
    else {
        return Vec::new();
    };
    let halves = doc.outputs(split);
    let read: Vec<VarId> = members.iter().map(|member| member.read().read).collect();
    if read == halves { halves } else { Vec::new() }
}

/// **The delete of `node` by continuation, planned**
/// ([`editor_core::continuation::splice`]): `None` for a node `doc` does
/// not hold, its fault as the session's refusal.
fn spliced(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Result<Option<editor_core::continuation::Splice<ProfileProgram>>, Refusal> {
    editor_core::continuation::splice(doc, node).map_err(|fault| {
        use editor_core::continuation::SpliceFault;
        let at = match fault {
            SpliceFault::MemberAtSeat { reader, .. } => reader,
            SpliceFault::MemberAtProduct => node,
            SpliceFault::MemberOfAMember { node } | SpliceFault::ContinuationCycle { node } => node,
        };
        Refusal::Unspliced {
            node: doc.spoken(at),
            fault,
        }
    })
}

/// **What a takeover reads the result's table under**: the session's
/// evaluation options, over the document's kept results
/// ([`DocSession::takeover`]). The default (no resolver, no results) is a
/// [`Takeover`]'s until the session gives it its own.
#[derive(Default, Clone)]
struct TakeoverReads {
    /// The resolver the door's evaluation runs under: its options are
    /// this resolver's ([`crate::evalseam::options`]).
    resolver: Option<Arc<dyn PartResolver>>,
    kept: Option<KeptResults<f64>>,
}

/// **The body `node` defines, as a read**: its first `Body` output (a
/// revolve defines its body and its axis, and naming it alone reads
/// neither), else the node alone.
fn body_of(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Operand {
    body_outputs(doc, node)
        .first()
        .map_or_else(|| node.into(), |&var| Operand::from(var))
}

/// **The `Body` outputs `node` defines**, in port order.
fn body_outputs(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Vec<VarId> {
    doc.outputs(node)
        .into_iter()
        .filter(|&var| {
            doc.var(var)
                .is_some_and(|v| v.kind() == pncad::document::VarKind::Body)
        })
        .collect()
}

/// **A boolean's operands as its door reads them**: each plain read as
/// the body it defines ([`as_body`]), a member read `xs[i]` as written.
fn boolean_reads(doc: &Doc<ProfileProgram>, spec: &BooleanSpec) -> BooleanSpec {
    spec.with_operands(
        spec.operands()
            .into_iter()
            .map(|read| {
                if read.is_indexed() {
                    read
                } else {
                    pncad::document::BodyRead::plain(as_body(doc, read.read))
                }
            })
            .collect(),
    )
}

/// **A boolean inserted**: `relates` written and its operands read
/// through them ([`write_relations`]), each family a list seat reads
/// spliced in whole ([`splice_families`]).
fn insert_boolean(
    run: &mut Recording<'_, ProfileProgram>,
    spec: &BooleanSpec,
    relates: &[Relation],
) -> Result<RecipeNodeId, EditError> {
    let operands = write_relations(run, &spec.operands(), relates)?;
    let node = splice_families(run.doc(), spec.with_operands(operands).node());
    run.insert(node)
}

/// **`made`'s outputs added to `binder`'s yields**, after what it yields
/// already ([`DocEdit::yielding_more`]); answers `made`, each output a
/// family a list splices in.
fn yield_outputs(
    run: &mut Recording<'_, ProfileProgram>,
    binder: VarId,
    made: RecipeNodeId,
) -> Result<Wrote, EditError> {
    let outputs = run.doc().outputs(made);
    run.apply(DocEdit::yielding_more(run.doc(), binder, &outputs))?;
    Ok(Wrote {
        listed: Results::EachMember(outputs.into_iter().map(Operand::Var).collect()),
        ..Wrote::one(made)
    })
}

/// **The binder the family `read` reads is yielded from, and its
/// indices**, outermost first; `None` for a read of no such family. A
/// copy of a family is read through its source.
fn family_binder(doc: &Doc<ProfileProgram>, read: &Operand) -> Option<(VarId, Vec<VarId>)> {
    let var = crate::world::read_var(doc, read).filter(|&var| doc.family_through_sources(var))?;
    let binder = doc.yielding(doc.through_sources(var).read)?;
    Some((binder, doc.binder_indices(binder)))
}

/// The edit that gives `var` the value `value`: an index's count is
/// redefined, and a free variable's value written.
fn value_edit(doc: &Doc<ProfileProgram>, var: VarId, value: SlotValue) -> DocEdit<ProfileProgram> {
    let count = match value {
        SlotValue::Count(count) => props::index_count_edit(doc, var, Formula::count(count)),
        _ => None,
    };
    count.unwrap_or_else(|| props::variable_edit(var, value))
}

/// **The binder a pattern of `read` repeats in** ([`combine::KeyBinder`]): over
/// the keys of the family that `read` reads, and over none for one body.
pub(crate) fn keys_of(
    doc: &Doc<ProfileProgram>,
    read: &Operand,
) -> Result<combine::KeyBinder, pncad::document::DimensionError> {
    let indices = family_binder(doc, read).map(|(_, indices)| indices);
    combine::KeyBinder::family(doc, &indices.unwrap_or_default())
}

/// **`read` at the member its binder's own `indices` name**, `xs[k]`;
/// `read` as it is with none.
fn member_at(
    read: Operand,
    indices: &[impl pncad::pattern::IndexRead],
) -> pncad::document::BodyRead<Formula> {
    if indices.is_empty() {
        pncad::document::BodyRead::plain(read)
    } else {
        pncad::document::BodyRead::indexed(
            read,
            indices
                .iter()
                .map(pncad::pattern::IndexRead::count_read)
                .collect(),
        )
    }
}

/// **The gate a seat reading `read` as `wanted` asks**
/// ([`DocSession::require_read`]), of `doc`.
fn required_read(
    doc: &Doc<ProfileProgram>,
    read: &Operand,
    wanted: NodeKindWanted,
) -> Result<(), Refusal> {
    if admits_read(doc, read, wanted) {
        return Ok(());
    }
    match crate::world::read_output(doc, read) {
        Some((node, _)) => Err(Refusal::WrongNodeKind {
            node: doc.spoken(node),
            wanted,
            each: None,
        }),
        None => match read {
            Operand::Var(var) => Err(Refusal::NoSuchVariable(*var)),
            _ => Err(Refusal::NotABodyRead {
                read: Box::new(read.clone()),
            }),
        },
    }
}

/// **Why re-pointing `source` onto `onto` refuses in `doc`**, or the body
/// read and node the re-point writes: every check
/// [`SessionOp::RepointPlacements`] asks before its takeover, then the
/// takeover's first edit (`source = onto`, the definition door with the
/// load's own whole-document check behind it) on a scratch copy. The
/// action asks this and the offer asks this
/// ([`crate::world::repoint_targets`]), so a row the offer shows is one the
/// action lands.
///
/// # Errors
///
/// The action's own refusal: no source, no body to re-point onto, a pick
/// the takeover would strand ([`Refusal::StrandedPick`]), or the door's.
pub(crate) fn repoint_refusal(
    doc: &Doc<ProfileProgram>,
    source: VarId,
    onto: &Operand,
    tol: Tol,
) -> Result<(Operand, RecipeNodeId), Refusal> {
    if doc.source(source).is_none() {
        return Err(Refusal::NotABodyRead {
            read: Box::new(Operand::Var(source)),
        });
    }
    let onto = as_body(doc, onto.clone());
    required_read(doc, &onto, NodeKindWanted::Body)?;
    let Some((onto_node, _)) = crate::world::read_output(doc, &onto) else {
        return Err(Refusal::NotABodyRead {
            read: Box::new(onto),
        });
    };
    Takeover::source(source).stranded_pick(doc)?;
    doc.apply(
        &DocEdit::DefineVar {
            var: source.into(),
            def: pncad::document::VarDecl::Source(pncad::document::BodyRead::plain(onto.clone())),
            fresh: Vec::new(),
        },
        tol,
    )
    .map_err(|e| Refusal::Edit(Box::new(e)))?;
    Ok((onto, onto_node))
}

/// **A list's picked members, each family spliced in whole** (D10
/// `[repetition]`): a union, an intersect or a subtract's tools picked
/// over a family read every member, `[a, …xs]`, as a list seat takes a
/// family; a member read `xs[i]` and a single body are read as they are.
fn splice_families(
    doc: &Doc<ProfileProgram>,
    node: pncad::document::AuthoredNode,
) -> pncad::document::AuthoredNode {
    let spell = |entries: Vec<crate::lists::Written>| -> Vec<crate::lists::Written> {
        entries
            .into_iter()
            .map(|entry| match entry {
                pncad::document::Spell::One(read) if !read.is_indexed() => {
                    crate::lists::listing(doc, read.read)
                }
                other => other,
            })
            .collect()
    };
    match node {
        Node::Union {
            members: pncad::document::Bodies::Spelled(entries),
        } => Node::Union {
            members: pncad::document::Bodies::Spelled(spell(entries)),
        },
        Node::Intersect {
            members: pncad::document::Bodies::Spelled(entries),
        } => Node::Intersect {
            members: pncad::document::Bodies::Spelled(spell(entries)),
        },
        Node::Subtract {
            from,
            tool: pncad::document::Bodies::Spelled(entries),
        } => Node::Subtract {
            from,
            tool: pncad::document::Bodies::Spelled(spell(entries)),
        },
        other => other,
    }
}

/// **A body seat's read of `read`**: a node named alone that is no body
/// itself but defines exactly one, a revolve beside its axis say, read
/// as that body ([`body_of`]); any other read as it is, so a split's two
/// halves still refuse at the kind gate. A node's copy was read this way
/// when a pick reached it through its placement; drawn unplaced, it is
/// picked on itself.
pub(crate) fn as_body(doc: &Doc<ProfileProgram>, read: Operand) -> Operand {
    match read {
        Operand::Node(node)
            if doc.node(node).is_some()
                && !admits(doc, node, NodeKindWanted::Body)
                && body_outputs(doc, node).len() == 1 =>
        {
            body_of(doc, node)
        }
        read => read,
    }
}

/// How a combine of `spec` makes its result of what it reads.
fn makes_of(spec: &BooleanSpec) -> Makes {
    match spec {
        BooleanSpec::Union(_) => Makes::Joined,
        BooleanSpec::Intersect(_) => Makes::Shared,
        BooleanSpec::Subtract { .. } => Makes::Cut,
    }
}

/// **The spaces `operands` stand in**, each once, in the operands'
/// order. An operand in no space adds none.
fn spaces_of(
    doc: &Doc<ProfileProgram>,
    operands: &[pncad::document::BodyRead<Formula>],
) -> Vec<VarId> {
    let mut spaces = Vec::new();
    for space in operands
        .iter()
        .filter_map(|operand| doc.operand_space(&operand.read))
    {
        if !spaces.contains(&space) {
            spaces.push(space);
        }
    }
    spaces
}

/// **Whether bringing `operands` into the space `home` would move one
/// that is held where it stands**, read off the document: a placement
/// whose own bundle reads the space it would leave
/// ([`target_change_held`]), or one that the product reads, which holds
/// only bodies in the world. No combine of them lands in `home`.
fn held_out_of(
    doc: &Doc<ProfileProgram>,
    operands: &[pncad::document::BodyRead<Formula>],
    home: VarId,
) -> bool {
    operands
        .iter()
        .filter(|operand| {
            doc.operand_space(&operand.read)
                .is_some_and(|space| space != home)
        })
        .any(|operand| match combined(doc, operand) {
            Combined::Moves(placement) => {
                target_change_held(doc, placement, PlaceTarget::space(home)).is_err()
                    || home != VarId::WORLD
                        && crate::world::read_var(doc, &operand.read)
                            .is_some_and(|read| crate::world::product_read_of(doc, read).is_some())
            }
            Combined::Body | Combined::Unread => false,
        })
}

/// **The operands a subtract once per member relates**: the family
/// whole, whose placement is what brings its members along, and the
/// tools of `each`, the subtract of one member.
fn family_operands(
    family: &Operand,
    each: &BooleanSpec,
) -> Vec<pncad::document::BodyRead<Formula>> {
    core::iter::once(pncad::document::BodyRead::plain(family.clone()))
        .chain(each.operands().into_iter().skip(1))
        .collect()
}

/// **What a combine writes to bring its operands into the space
/// `home`** (D10 `[placement.spaces]`): each copy or family standing in
/// another space moved there, then each other operand still standing
/// elsewhere placed there — after the moves, since a body built on a
/// moved copy goes with it. They are written in the order the operands were
/// made in, not picked, so that a refusal names the same one whatever the
/// picks. An operand spelled twice is related once. An operand in no space
/// is left as it is, for the edit door to refuse.
///
/// The one reading of what a press writes: the control names these and
/// the door writes these.
fn relations(
    doc: &Doc<ProfileProgram>,
    operands: &[pncad::document::BodyRead<Formula>],
    home: VarId,
    tol: Tol,
) -> Vec<Relation> {
    let elsewhere = |doc: &Doc<ProfileProgram>, operand: &pncad::document::BodyRead<Formula>| {
        doc.operand_space(&operand.read)
            .is_some_and(|space| space != home)
    };
    let mut operands: Vec<_> = operands.iter().collect();
    operands
        .sort_by_key(|operand| crate::world::read_output(doc, &operand.read).map(|(node, _)| node));
    let mut relates: Vec<Relation> = Vec::new();
    let mut moved = Recording::start(doc, tol);
    for &operand in operands.iter().filter(|operand| elsewhere(doc, operand)) {
        if let Combined::Moves(placement) = combined(doc, operand) {
            let relation = Relation::Move {
                placement,
                into: home,
            };
            if !relates.contains(&relation) {
                // A refusal here is the run's own to say.
                let _ = retarget(&mut moved, placement, &PlaceTarget::space(home));
                relates.push(relation);
            }
        }
    }
    for &operand in operands
        .iter()
        .filter(|operand| elsewhere(moved.doc(), operand))
    {
        if combined(doc, operand) == Combined::Body {
            let relation = Relation::Place {
                body: operand.clone(),
                into: home,
            };
            if !relates.contains(&relation) {
                relates.push(relation);
            }
        }
    }
    relates
}

/// **`relates` written**, in order, and `operands` as the combine then
/// reads them: a placed one through its placement, every other as it is.
fn write_relations(
    run: &mut Recording<'_, ProfileProgram>,
    operands: &[pncad::document::BodyRead<Formula>],
    relates: &[Relation],
) -> Result<Vec<pncad::document::BodyRead<Formula>>, EditError> {
    let mut read = operands.to_vec();
    for relation in relates {
        match relation {
            Relation::Move { placement, into } => {
                retarget(run, *placement, &PlaceTarget::space(*into))?;
            }
            Relation::Place { body, into } => {
                let placement = run.insert(Node::place(
                    body.clone(),
                    Operand::Var(*into),
                    pncad::document::stand().bundle(),
                ))?;
                for operand in read.iter_mut().filter(|operand| *operand == body) {
                    *operand = placement.into();
                }
            }
        }
    }
    Ok(read)
}

/// **What a combine's operand is**, by what brings it into another
/// space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Combined {
    /// A placement's copy, or a pattern's family, read whole: moved by
    /// this placement.
    Moves(RecipeNodeId),
    /// Any other body, a member read (`xs[i]`) included: placed.
    Body,
    /// A read that names no node's output.
    Unread,
}

/// [`Combined`] of `operand` in `doc`.
fn combined(doc: &Doc<ProfileProgram>, operand: &pncad::document::BodyRead<Formula>) -> Combined {
    match crate::world::read_output(doc, &operand.read) {
        None => Combined::Unread,
        Some((node, _)) if !operand.is_indexed() && moves_copies(doc, node) => {
            Combined::Moves(node)
        }
        Some(_) => Combined::Body,
    }
}

/// **The product as it reads `node`**: holding it, or the first body it
/// holds that is made from it.
fn in_the_product(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> StillReads {
    let held: Vec<RecipeNodeId> = crate::world::product_reads(doc)
        .into_iter()
        .filter_map(|var| doc.operation_of(var))
        .collect();
    let built = if held.contains(&node) {
        None
    } else {
        let made = doc.readers(node, false);
        held.into_iter().find(|held| made.contains(held))
    };
    StillReads::Product {
        built: built.map(|built| doc.spoken(built)),
    }
}

/// **What a run left reading the space a placement moved out of**, by
/// the maintenance it reports: `None` for maintenance that is no such
/// read.
fn left_reading(maintenance: &pncad::document::Maintenance) -> Option<StillReads> {
    match maintenance {
        pncad::document::Maintenance::StrandedSpace { node, .. } => {
            Some(StillReads::Node(node.clone()))
        }
        pncad::document::Maintenance::ProductOutsideWorld { .. } => {
            Some(StillReads::Product { built: None })
        }
        _ => None,
    }
}

/// **The label of the control that takes `each`**: "Each member", and
/// the relations it writes named where it writes any.
fn each_label(doc: &Doc<ProfileProgram>, each: &EachMember) -> String {
    let words = match each {
        EachMember::Subtract { relates, .. } => {
            crate::combine::relating_words(doc, pncad::topo::BooleanOp::Subtract, relates)
        }
        EachMember::Split { .. } | EachMember::Mirror { .. } => None,
    };
    match words {
        Some(words) => format!("{}: {words}", crate::recourse::EACH_MEMBER),
        None => crate::recourse::EACH_MEMBER.to_owned(),
    }
}

/// **A combine's commit** ([`DocSession::combine_offer`]).
#[derive(Debug, Clone)]
pub struct CombineOffer {
    /// The control's words where the press writes placements, every one
    /// named; `None` where its operands share a space. Where nothing
    /// lands, the words of the press into the space it would choose first.
    pub commit: Option<String>,
    /// That the operands are in several spaces, where they are, each
    /// named.
    pub spaces: Option<pncad::document::Sentence>,
    /// The op, or what is in the way of it.
    pub op: Result<SessionOp, Arc<Refusal>>,
}

/// **The spaces a constraint reads besides its copy's**: a mate's `to`,
/// a value's direction or axis read off a body — what a re-target leaves
/// reading the old space. The one rule the placement editor's marked rows
/// and the re-targeting doors share.
pub(crate) fn read_spaces(
    doc: &Doc<ProfileProgram>,
    constraint: &pncad::document::Constraint<Formula>,
) -> Vec<VarId> {
    let mut spaces: Vec<VarId> = Vec::new();
    for space in constraint
        .target_reads()
        .into_iter()
        .filter_map(|read| doc.operand_space(read))
    {
        if !spaces.contains(&space) {
            spaces.push(space);
        }
    }
    spaces
}

/// **A door's target change for `placement`, held where its own bundle
/// reads the space it leaves**: a door has no draft to hold the change
/// in, so it refuses [`Refusal::TargetHeld`], and the chrome opens the
/// placement editor on the copy with `target` set, where the change is
/// held with the rows that read the old space marked
/// ([`crate::tools::Tools::answered`]).
fn target_change_held(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    target: PlaceTarget,
) -> Result<(), Refusal> {
    let Some(space) = doc.node_space(placement) else {
        return Ok(());
    };
    let reading = held_bundle(doc, placement)
        .iter()
        .filter(|c| read_spaces(doc, c).contains(&space))
        .count();
    if reading == 0 {
        return Ok(());
    }
    Err(Refusal::TargetHeld {
        copy: doc.spoken(placement),
        placement,
        space: Box::new(Stands::at(doc, space)),
        reading,
        button: crate::spaces::remove_readers(doc, reading, space).into(),
        into: match target {
            PlaceTarget::Space(into) => Some(Box::new(Stands::at(doc, into))),
            PlaceTarget::NewSpace => None,
        },
        target,
    })
}

/// **`placement`'s bundle as authored**: each constraint re-authored,
/// so a value keeps reading its variable by id. Empty for a node that
/// is no placement.
pub(crate) fn held_bundle(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
) -> Vec<pncad::document::Constraint<Formula>> {
    doc.node(placement)
        .map(|node| node.authored(doc))
        .and_then(|node| node.bundle().map(<[_]>::to_vec))
        .unwrap_or_default()
}

/// **What `placement` holds, as authored**: its target and its bundle
/// ([`held_bundle`]). `None` for a node that is no placement.
pub(crate) fn held_placement(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
) -> Option<PlacementBase> {
    let node = doc.node(placement)?.authored(doc);
    Some(PlacementBase {
        target: node.placement_target()?.clone(),
        constraints: node.bundle()?.to_vec(),
    })
}

/// **`constraints` written onto `placement` whole**
/// ([`DocEdit::SetConstraints`]). A mate reads a pose in the space its
/// copy is placed into (D10 `[placement.spaces]`): a mate whose `to` is
/// outside the placement's target is refused by the door,
/// [`EditError::SpaceMismatch`] naming both spaces. Changing the target
/// is its own edit ([`retarget`]).
fn write_bundle(
    run: &mut Recording<'_, ProfileProgram>,
    placement: RecipeNodeId,
    constraints: Vec<pncad::document::Constraint<Formula>>,
) -> Result<(), EditError> {
    run.apply(DocEdit::SetConstraints {
        placement,
        constraints,
        fresh: Vec::new(),
    })?;
    Ok(())
}

/// **Whether a `SetBundle` of `target` and `constraints` over `base`
/// writes nothing**: the bundle the placement holds, and the space its
/// target reads in `doc`, however the slot spells it.
pub(crate) fn bundle_writes_nothing(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    base: &PlacementBase,
    target: &PlaceTarget,
    constraints: &[pncad::document::Constraint<Formula>],
) -> bool {
    constraints == base.constraints && holds_target(doc, placement, target)
}

/// Whether `placement` is placed into `target` in `doc` already.
pub(crate) fn holds_target(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    target: &PlaceTarget,
) -> bool {
    matches!(target, PlaceTarget::Space(space) if doc.node_space(placement) == Some(*space))
}

/// **The placement editor's change, applied**: `placement` re-targeted
/// where `target` is not the one it holds ([`retarget`]), then
/// `constraints` written whole where they are not the bundle it holds.
pub(crate) fn bundle_run(
    run: &mut Recording<'_, ProfileProgram>,
    placement: RecipeNodeId,
    target: &PlaceTarget,
    constraints: Vec<pncad::document::Constraint<Formula>>,
) -> Result<(), EditError> {
    retarget(run, placement, target)?;
    if held_bundle(run.doc(), placement) == constraints {
        return Ok(());
    }
    write_bundle(run, placement, constraints)
}

/// **The target edit**: `placement`'s `target` re-pointed at `target`
/// (a `new_space()` inserted first for [`PlaceTarget::NewSpace`]), its
/// bundle as written, every value keeping its number on the new
/// target's axes. It is the one edit that changes a placement's target,
/// and the kernel admits it where it leaves reads in two spaces
/// ([`pncad::document::Maintenance::StrandedSpace`]). A target the
/// placement holds already writes nothing.
pub(crate) fn retarget(
    run: &mut Recording<'_, ProfileProgram>,
    placement: RecipeNodeId,
    target: &PlaceTarget,
) -> Result<(), EditError> {
    if holds_target(run.doc(), placement, target) {
        return Ok(());
    }
    let read = match target {
        PlaceTarget::Space(space) => Operand::Var(*space),
        PlaceTarget::NewSpace => {
            let node = run.insert(Node::Space)?;
            let Some(&space) = run.doc().outputs(node).first() else {
                unreachable!("a `new_space()` defines its one output")
            };
            Operand::Var(space)
        }
    };
    run.apply(DocEdit::SetParam {
        node: placement,
        slot: SlotId::Operand(OperandSlot::Space),
        value: read.into(),
        fresh: Vec::new(),
    })?;
    Ok(())
}

/// The loft [`SessionOp::AddLoft`] inserts.
fn loft_node(
    first: RecipeNodeId,
    then: Vec<(RecipeNodeId, Vec<pncad::document::StationMove<Formula>>)>,
    matching: pncad::document::LoftMatch<Formula>,
    v_degree: Formula,
) -> Node<ProfileProgram<Formula>, Formula> {
    Node::Loft {
        first: first.into(),
        first_id: None,
        then: then
            .into_iter()
            .map(|(profile, station)| pncad::document::LoftSection {
                id: None,
                profile: profile.into(),
                station,
            })
            .collect(),
        matching,
        v_degree,
    }
}

/// **The loft `node` re-stated with `matching`**
/// ([`SessionOp::SetLoftMatch`]): each section and station as it is, by
/// the variables it reads.
///
/// # Errors
///
/// The edit door's own, for a node that is no loft.
fn loft_match_edit(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    matching: pncad::document::LoftMatch<Formula>,
) -> Result<DocEdit<ProfileProgram>, Refusal> {
    use pncad::document::StationMove as M;
    let Some(Node::Loft {
        first,
        first_id,
        then,
        ..
    }) = doc.node(node)
    else {
        let node = doc.spoken(node);
        let error = pncad::document::EditError::SetLoftSectionsOnNonLoft { node };
        return Err(Refusal::Edit(Box::new(error)));
    };
    let then = then
        .iter()
        .map(|section| pncad::document::LoftSection {
            id: section.id,
            profile: Operand::Var(section.profile),
            station: (section.station.iter())
                .map(|step| match *step {
                    M::Slide { along, by } => M::Slide {
                        along,
                        by: Formula::var(by, Dimension::Length),
                    },
                    M::Spin { about, by } => M::Spin {
                        about,
                        by: Formula::var(by, Dimension::Angle),
                    },
                })
                .collect(),
        })
        .collect();
    Ok(DocEdit::SetLoftSections {
        node,
        first: Operand::Var(*first),
        first_id: *first_id,
        then,
        matching,
        fresh: Vec::new(),
    })
}

/// Whether the loft `node` is as [`loft_match_edit`] re-stated it: the
/// match it has, under the sections it has.
fn loft_stands(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    first: &Operand,
    then: &[pncad::document::LoftSection<Operand, Formula>],
    matching: &pncad::document::LoftMatch<Formula>,
) -> bool {
    let has = crate::loftmatch::MatchDraft::of(doc, node).and_then(|has| has.stated(None).ok());
    has.as_ref() == Some(matching)
        && loft_match_edit(doc, node, matching.clone()).is_ok_and(|as_is| {
            matches!(as_is, DocEdit::SetLoftSections { first: f, then: t, .. }
                if f == *first && t == then)
        })
}

/// Whether the history could hold `doc`, a scratch document, as the commit of
/// what is tried on it asks.
///
/// # Errors
///
/// The history's refusal.
fn savable(doc: &Doc<ProfileProgram>, tol: Tol) -> Result<(), BundleRefusal> {
    pncad::workspace::version_of(doc, tol)
        .map(drop)
        .map_err(|error| BundleRefusal::Unsaved(Arc::new(error)))
}

/// **A scratch document run whole**, over the results that the document's runs
/// keep ([`RunOf::Trial`]): what every act tried before it is offered is judged
/// by. What it makes serves the act once it is pressed, for as long as `kept`
/// is held ([`KeptResults::trying`]). The run is handed on as it ended, whole
/// or stopped: whether a stop refuses the act is for what the act reads to
/// say.
fn try_out(
    doc: &Doc<ProfileProgram>,
    kept: &KeptResults<f64>,
    (options, cancel): (&EvalOptions, &pncad::document::CancelToken),
    tol: Tol,
) -> Ran {
    let watch = pncad::document::RunWatch::new();
    pncad::document::evaluate_kept(doc, (kept, RunOf::Trial), cancel, options, &watch, tol)
}

/// A scratch document's run, as it ended.
type Ran = Result<Evaluation<f64>, pncad::document::Underway<f64>>;

/// The refusal of a trial that reads every node of its document, of a run
/// that stopped.
fn stopped(run: pncad::document::Underway<f64>) -> Refusal {
    Refusal::Stopped(run.into())
}

/// **What `node` of `scratch` reads of `doc`**, the document `scratch` was
/// recorded over: the nodes it added are not of `doc`, and each stands
/// for what it reads.
fn reads_in(
    doc: &Doc<ProfileProgram>,
    scratch: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Vec<RecipeNodeId> {
    let mut reads = Vec::new();
    let mut next = scratch.upstream(node);
    while let Some(id) = next.pop() {
        if doc.node(id).is_none() {
            next.extend(scratch.upstream(id));
        } else if !reads.contains(&id) {
            reads.push(id);
        }
    }
    reads
}

/// **What `placement` would read once it held `constraints` in
/// `target`**, the bundle staged as the commit writes it
/// ([`bundle_run`]).
///
/// # Errors
///
/// The document's refusal of the bundle.
pub(crate) fn staged_reads(
    doc: &Doc<ProfileProgram>,
    placement: RecipeNodeId,
    target: &PlaceTarget,
    constraints: Vec<pncad::document::Constraint<Formula>>,
    tol: Tol,
) -> Result<Vec<RecipeNodeId>, EditError> {
    let mut run = Recording::start(doc, tol);
    bundle_run(&mut run, placement, target, constraints)?;
    Ok(reads_in(doc, run.doc(), placement))
}

/// **One placement of what `read` reads into `into`, by the identity
/// bundle** (`editor_core::stand`): the step every Place writes. Answers
/// the placement.
fn placed_as_it_stands(
    run: &mut Recording<'_, ProfileProgram>,
    read: Operand,
    into: Operand,
) -> Result<RecipeNodeId, EditError> {
    run.insert(Node::place(
        pncad::document::BodyRead::plain(read),
        into,
        editor_core::stand().bundle(),
    ))
}

/// **A placement of `body` in `into`**, through the source it shares
/// ([`crate::world::source_to_place`]) and with nothing taken over: what
/// reads `body` reads it still. Answers the placement.
fn place_in(
    run: &mut Recording<'_, ProfileProgram>,
    body: &Operand,
    into: VarId,
) -> Result<RecipeNodeId, EditError> {
    let read = match crate::world::source_to_place(run.doc(), body) {
        Ok(Some(source)) => Operand::Var(source),
        Ok(None) | Err(_) => body.clone(),
    };
    placed_as_it_stands(run, read, Operand::Var(into))
}

/// How many rays each way [`DocSession::sketch_trace`] samples a trace
/// with: enough points to read a circle's shape by, few enough to
/// redraw each time the picks or the landed evaluation move.
const SKETCH_TRACE_RAYS: u32 = 24;

/// How far past the traced body's reach the trace is shown: a quarter
/// more, so the body's own outline is inside the window.
const TRACE_WINDOW_MARGIN: f64 = 1.25;

/// **A face's trace as the profile-on-a-face form shows it**
/// ([`DocSession::sketch_trace`]).
#[derive(Debug, Clone)]
pub struct SketchTrace {
    /// The points, in the coordinates of the plane the form's profile is
    /// drawn on.
    pub marks: pncad::trace::TraceMarks,
    /// That plane in its space ([`sketch::drawn_plane`]), and the
    /// picture it is drawn in ([`sketch::edited_frame`]): where the
    /// form's profile stands once it is inserted. `None` where that
    /// profile has no value, and the points are drawn nowhere.
    pub plane: Option<(pncad::profile::SketchPlane<f64>, crate::display::FrameKey)>,
}

/// **Why a face's trace could not be shown** ([`DocSession::sketch_trace`]).
#[derive(Debug, Clone)]
pub enum SketchTraceFault {
    /// No run that names can be read against has landed, as while one goes on.
    Unevaluated,
    /// The trace's own refusal: the plane misses the face, the carrier
    /// has no closed form, or a read refused (the face drawn on is no
    /// plane, so it has no chart).
    Trace(Arc<pncad::trace::SketchTraceError>),
    /// A pick is read in no one body ([`Refusal::PickedMember`]).
    Picked(Arc<Refusal>),
    /// The run that works out where the profile stands stopped before it.
    Stopped(pncad::document::Stopped),
}

impl pncad::document::Say for SketchTraceFault {
    fn say(
        &self,
        out: &mut pncad::document::Sentence,
        by: pncad::document::Speaker<'_>,
    ) -> core::fmt::Result {
        use pncad::document::{Said, say};
        match self {
            Self::Unevaluated => say!(out, crate::nodes::Waits::RUN),
            Self::Trace(e) => say!(out, Said(&**e, by)),
            Self::Picked(refusal) => say!(out, refusal.said(by, None)),
            Self::Stopped(stopped) => say!(out, Refusal::Stopped(*stopped).said(by, None)),
        }
    }
}

/// Its sentence, each node by its tag.
impl core::fmt::Display for SketchTraceFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, pncad::document::Speaker::TAG, f)
    }
}

impl core::error::Error for SketchTraceFault {}

/// **The plane a split, a mirror or a draft reads** ([`ToolPlane`]) in
/// `doc`: a picked face read as its plane on the body it was picked on, or the read
/// as written. A face on a member of a pattern no node holds refuses
/// [`Refusal::PickedMember`].
fn tool_plane(
    doc: &Doc<ProfileProgram>,
    eval: Option<&Evaluation<f64>>,
    plane: &ToolPlane,
) -> Result<RoleRead<Operand>, Refusal> {
    match plane {
        ToolPlane::Face(face) => {
            let (on, name) = picked_body(doc, eval, face).ok_or_else(|| Refusal::PickedMember {
                node: doc.spoken(face.node),
            })?;
            Ok(RoleRead::plain(crate::placement::plane_of(
                Operand::select(on, vec![name]),
            )))
        }
        ToolPlane::Read(read) => Ok(read.clone()),
    }
}

/// **The pull square to `plane`**, running `sense`: the plane's normal, or
/// a frame's axis where the plane is one of its coordinate planes. Turned
/// round it is a flip of that, read plainly.
pub(crate) fn pull_of(plane: RoleRead<Operand>, sense: PullSense) -> RoleRead<Operand> {
    let normal = match plane.role {
        Some(PoseRole::Xy) => PoseRole::Z,
        Some(PoseRole::Yz) => PoseRole::X,
        Some(PoseRole::Zx) => PoseRole::Y,
        _ => PoseRole::Normal,
    };
    let along = RoleRead::through(plane.read, normal);
    match sense {
        PullSense::AlongTheNormal => along,
        PullSense::AgainstTheNormal => RoleRead::plain(Operand::Pose(Box::new(
            pncad::document::pose::PoseDef::Flip { pose: along },
        ))),
    }
}

/// **The body a pick is read on, and the entity's name there**: the
/// drawn body it landed on, a copy as itself (a copy carries its body's
/// names, so the name is the pick's) — the node's output by its port
/// where it holds several, its body output otherwise — read as one body
/// ([`picked_selection`]). `None` where that body is a family whose
/// member the pick cannot be read in.
pub(crate) fn picked_body(
    doc: &Doc<ProfileProgram>,
    ev: Option<&Evaluation<f64>>,
    pick: &impl crate::nodes::PickedEntity,
) -> Option<(pncad::document::BodyRead<Formula>, StableName)> {
    let on = pick.on();
    let body = match crate::world::seat_read(doc, on.node(), Some(on.body())) {
        (at, None) => body_of(doc, at),
        (at, port) => crate::seats::Output::named(port).read(at),
    };
    let (body, mut names) = picked_selection(doc, ev, body, vec![pick.name().clone()])?;
    Some((body, names.pop()?))
}

/// **The body entities picked on `read`'s drawn bodies are selected in,
/// and their names there** (REFERENCES DM3: a selection reads one body).
/// Where `read` is one body, `read` and the names as picked. Where it is
/// a family, a name its own table holds (a pick on a drawn member) is
/// read in the member that entity lies in, `xs[i]`, by the member's own
/// name ([`pncad::select::member_entity`]), and a name it does not hold
/// (a member's own, as the body a pattern copies names it) is read in
/// every member, the plain read. `None` where no selection reads them:
/// `read` is a family and there is no evaluation to look in, or the
/// names lie in two members, or mix the two spellings — the tool
/// refuses rather than author a selection that names nothing.
pub(crate) fn picked_selection(
    doc: &Doc<ProfileProgram>,
    ev: Option<&Evaluation<f64>>,
    read: Operand,
    names: Vec<StableName>,
) -> Option<(pncad::document::BodyRead<Formula>, Vec<StableName>)> {
    use pncad::document::BodyRead;
    let family = crate::world::read_var(doc, &read).filter(|var| is_a_family(doc, *var));
    let Some(var) = family else {
        return Some((BodyRead::plain(read), names));
    };
    let ev = ev?;
    let table = ev.table(var)?;
    let held = (names.iter())
        .filter(|name| table.lookup(name).is_some())
        .count();
    match held {
        0 => Some((BodyRead::plain(read), names)),
        held if held == names.len() => {
            let found: Vec<(Vec<u32>, StableName)> = names
                .iter()
                .map(|name| pncad::select::member_entity(ev, var, name))
                .collect::<Option<_>>()?;
            let (member, _) = found.first()?;
            if found.iter().any(|(other, _)| other != member) {
                return None;
            }
            Some((
                BodyRead::member(read, member),
                found.into_iter().map(|(_, own)| own).collect(),
            ))
        }
        _ => None,
    }
}

/// **[`picked_selection`] read back**: the drawn body that the selection
/// `var` reads and the names it holds there, which picked again would
/// write it. A member of a family is its place among the bodies the family
/// draws, its entities by the family's names for them. `None` for any
/// other variable, and for a selection no pick on one drawn body writes:
/// every member's, or a member the evaluation has no names for.
pub(crate) fn read_selection(
    doc: &Doc<ProfileProgram>,
    ev: Option<&Evaluation<f64>>,
    reader: RecipeNodeId,
    var: VarId,
) -> Option<(crate::nodes::DrawnBody, Vec<StableName>)> {
    let pncad::document::VarDef::Select(select) = doc.var(var)?.def() else {
        return None;
    };
    let (read, at) = (select.body.read, &select.body.at);
    match (at.is_empty(), is_a_family(doc, read)) {
        (true, false) => Some((crate::world::read_body(doc, read)?, select.names.clone())),
        (true, true) => None,
        (false, _) => {
            let body = crate::combine::drawn_member(doc, reader, read, at)?;
            let (_, at) = crate::world::seat_member(doc, body.node(), body.body())?;
            let member = at
                .into_iter()
                .map(|value| u32::try_from(value).ok())
                .collect::<Option<Vec<u32>>>()?;
            let names = (select.names.iter())
                .map(|own| pncad::select::family_entity(ev?, read, &member, own))
                .collect::<Option<_>>()?;
            Some((body, names))
        }
    }
}

/// **The pair of faces that `reader` measures**, `seats` its two
/// references ([`combine::face_pair`]): each as the pick that would write
/// it ([`read_selection`]), or, on a body no pick draws alone, by the
/// read it is written in. `None` where a seat is no one face of one body.
pub(crate) fn read_faces(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    reader: RecipeNodeId,
    seats: [VarId; 2],
) -> Option<combine::FacePair> {
    use combine::FaceOn;
    let [a, b] = seats.map(|var| {
        let (on, names) = match read_selection(doc, Some(eval), reader, var) {
            Some((body, names)) => (FaceOn::Drawn(body), names),
            None => {
                let select = doc.selection(var)?;
                let read = doc.selected_body(select);
                if read.is_indexed() {
                    return None;
                }
                (FaceOn::Read(read.read), select.names.clone())
            }
        };
        let [name] = <[StableName; 1]>::try_from(names).ok()?;
        Some((on, name))
    });
    combine::face_pair(doc, [a?, b?])
}

/// The operations whose bodies the faces of `pair` are on, a family's
/// member by the operation that places it. A face on a read that no
/// operation makes waits for none: its measure refuses it over any run.
fn nodes_of(
    doc: &Doc<ProfileProgram>,
    pair: &combine::FacePair,
) -> impl Iterator<Item = RecipeNodeId> {
    (pair.iter()).filter_map(|(read, _)| doc.operation_of(*read))
}

/// Whether `var` is a family: read whole, it is every member.
fn is_a_family(doc: &Doc<ProfileProgram>, var: VarId) -> bool {
    (doc.var_reach(var).chain()).is_some_and(|chain| !chain.is_empty())
}

/// **The entity a pick selects, as an operand** — a face, or for the
/// placement editor an edge or a vertex: its name on the body the pick is read
/// on ([`picked_body`]); `None` where no selection reads it.
pub(crate) fn pick_read(
    doc: &Doc<ProfileProgram>,
    ev: Option<&Evaluation<f64>>,
    pick: &impl crate::nodes::PickedEntity,
) -> Option<Operand> {
    let (body, name) = picked_body(doc, ev, pick)?;
    Some(Operand::select(body, vec![name]))
}

/// **Where the profile-on-a-face form's profile stands on its face**: the
/// chart's nearest orientation, no spin and no slide, tracing `traced`.
/// The one spelling both the commit ([`DocSession::draw_on_face`]) and
/// the trace shown before it ([`DocSession::sketch_trace`]) read.
fn the_forms_chart(traced: Vec<Operand>) -> pncad::document::OnFace {
    pncad::document::OnFace {
        traced,
        ..pncad::document::OnFace::nearest()
    }
}

/// How far `node`'s body at output `index` reaches from its own origin
/// across its `xy`: the window a trace is shown across. Read through
/// the body door ([`Evaluation::body_read_of`],
/// [`Evaluation::read_body`]), so a pattern member's face is read on
/// its member's body, as one value's is on its own.
fn body_reach(ev: &Evaluation<f64>, node: RecipeNodeId, index: u32) -> Option<f64> {
    let (var, at) = ev.body_read_of(node, index)?;
    let framed = ev.read_body(var, at).ok()?.ok()?;
    let body = framed.body();
    body.vertices()
        .filter_map(|(v, _)| pncad::topo::readback::vertex_point(body, v).ok())
        .map(|p| p.x.abs().max(p.y.abs()))
        .reduce(f64::max)
        .filter(|&r| r > 0.0)
}

/// **The shortest edge of `node`'s body at output `index`**, metres,
/// read as the distance between each edge's two vertices: a closed
/// edge (one vertex) measures nothing and is passed over. Read through
/// the body door as [`body_reach`] is.
#[cfg(feature = "app")]
pub(crate) fn shortest_edge(ev: &Evaluation<f64>, node: RecipeNodeId, index: u32) -> Option<f64> {
    let (var, at) = ev.body_read_of(node, index)?;
    let framed = ev.read_body(var, at).ok()?.ok()?;
    let body = framed.body();
    let point = |v| pncad::topo::readback::vertex_point(body, v).ok();
    body.edges()
        .filter_map(|(edge, _)| {
            let (a, b) = body.edge_vertices(edge)?;
            let (a, b) = (point(a)?, point(b)?);
            Some(((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt())
        })
        .filter(|length| length.is_finite() && *length > 0.0)
        .reduce(f64::min)
}

/// [`DocSession::space_evaluation`], over the two session fields it
/// reads: the shown document is the scratch while a value gesture
/// previews, the committed one otherwise ([`DocSession::doc`]).
fn space_evaluation<'a>(derived: &'a Derived, history: &History) -> Option<&'a Evaluation<f64>> {
    let run = derived.landed.as_ref()?;
    let committed = history.doc();
    let shown = derived.scratch.as_deref().unwrap_or(committed);
    (*run.doc == *committed || *run.doc == *shown).then(|| run.evaluation.as_ref())
}

/// The refusal of a family where one body is read; `None` where `read` reads
/// none.
fn several_bodies(doc: &Doc<ProfileProgram>, read: &Operand) -> Option<Refusal> {
    let (node, _) = crate::world::read_output(doc, read)?;
    admits_read(doc, read, NodeKindWanted::Instances).then(|| Refusal::SeveralBodies {
        node: doc.spoken(node),
    })
}

/// **The gate of what reads a family member by member**, as a pattern of it
/// and the product's door do: one body, or any family, whatever made its
/// members, since each is read by its keys ([`family_binder`]).
fn repeatable(doc: &Doc<ProfileProgram>, read: &Operand) -> Result<(), Refusal> {
    if family_binder(doc, read).is_some() {
        return Ok(());
    }
    required_read(doc, read, NodeKindWanted::Body)
}

/// **Whether `node`'s value is a placement's copy**: a placement or
/// an instance.
fn moves_copies(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
    doc.node(node).is_some_and(Node::makes_a_copy)
}

/// **The one world copy that draws `read`**, where exactly one world
/// placement copies it ([`crate::world::world_copies_of_read`]): the
/// body as it stands in the world. `None` for a read no world placement
/// copies, and for one several copy, which names no one of them — the
/// assertion tool refuses such a pick itself, in its own words
/// (`crate::combine::AssertionEvent::SeveralCopies`).
fn drawn_copy(doc: &Doc<ProfileProgram>, read: &Operand) -> Option<Operand> {
    match crate::world::world_copies_of_read(doc, read).as_slice() {
        [copy] => Some(Operand::Var(*copy)),
        _ => None,
    }
}

/// **A face an answer names, in `eval`**: the read that holds it, the
/// entity there, and its name. `at` is the node and output body the seat
/// resolved to; the certifying run and `eval` are runs of one document,
/// so `key` is the same face in both.
fn face_named(
    eval: &Evaluation<f64>,
    (node, body): (RecipeNodeId, u32),
    key: pncad::topo::FaceKey,
) -> Option<(VarId, editor_core::names::EntityRef, StableName)> {
    use editor_core::names::{EntityKey, EntityRef};
    let (read, entity) = eval.entity_read(
        node,
        EntityRef {
            body,
            key: EntityKey::Face(key),
        },
    )?;
    let name = eval.table(read)?.name_of(&entity)?.clone();
    Some((read, entity, name))
}

/// **The report of a landing whose checks are not in**: no finding, and
/// every check that is not off pending.
fn owed_report(doc: &Doc<ProfileProgram>) -> ChecksReport {
    let cfg = crate::evalseam::checks_config();
    let (skipped, pending) = CheckId::ALL
        .into_iter()
        .partition(|&check| cfg.severity(check) == pncad::document::Severity::Off);
    ChecksReport {
        document: doc.id(),
        findings: Vec::new(),
        skipped,
        pending,
    }
}

/// **Whether a landed run holds a clearance requirement the certifying
/// scalar answers**: a clearance verdict `evaluation` holds — at `f64`,
/// the third state the certifying scalar decides. One whose seats did
/// not resolve failed here, and the certifying scalar would fail it the
/// same way; one lifted over a pattern's members holds a family, which
/// its row refuses in its own words (`tree`'s `cleared`).
fn holds_a_clearance(evaluation: &Evaluation<f64>) -> bool {
    evaluation.order.iter().any(|&id| {
        // standing-read: admitted — `holds_a_clearance` asks only whether a clearance answered at
        // `f64`, to decide whether the landing owes a certified answer; one that refused is its own
        // row's failure, which the graph draws
        evaluation.usable(id).is_ok_and(|value| {
            matches!(
                value.payload,
                pncad::document::ValuePayload::Assertion(
                    pncad::document::AssertionVerdict::Clearance(_)
                )
            )
        })
    })
}

/// Whether a document states a clearance requirement, whatever it
/// answered.
fn states_a_clearance(doc: &Doc<ProfileProgram>) -> bool {
    use pncad::document::{Claim, Node};
    doc.ids()
        .iter()
        .any(|&id| matches!(doc.node(id), Some(Node::Assertion(Claim::Clearance { .. }))))
}

/// Whether a document instantiates a part, so has a part file to name
/// ([`PartFiles`]).
fn instantiates_a_part(doc: &Doc<ProfileProgram>) -> bool {
    doc.ids()
        .iter()
        .filter_map(|&id| doc.node(id))
        .any(puts_an_instance)
}

/// **Whether `evaluation` of `doc` contradicts the folder's read**
/// ([`crate::parts`] module docs): an instance of a part the read never
/// looked at, one whose failure to resolve the read contradicts
/// ([`parts::StoreRead::contradicted_by`]), or one that drew while the
/// read's scan refused.
fn contradicts_the_read(
    store: &parts::StoreRead,
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
) -> bool {
    doc.ids().iter().any(|&node| {
        let Some(Node::InstantiatePart { doc_ref, .. }) = doc.node(node) else {
            return false;
        };
        // failure-read: admitted — `Current::node` and the rows' offers read the row's failure
        // value and the error's kind for its levers and recourse, which the status draws;
        // `contradicts_the_read` asks whether a part's refusal is the store's
        let error = nodes::own_error(node, evaluation);
        !store.looked_at(doc_ref.id)
            || (store.refused() && error.is_none())
            || error
                .and_then(|error| error.kind.unresolved_reference())
                .is_some_and(|(_, fault)| store.contradicted_by(doc_ref, &fault))
    })
}

/// Whether a node puts an instance of another document's part into
/// this one — what [`instantiates_a_part`] asks of every node.
fn puts_an_instance(node: &Node<ProfileProgram>) -> bool {
    match node {
        Node::InstantiatePart { .. } => true,
        // Copies bodies this document already holds; its constraints
        // relate copies some other node put in the document.
        Node::Place { .. } => false,
        // Where copies stand, or a frame there; it puts nothing in.
        Node::World | Node::Space | Node::Datum { .. } => false,
        Node::Profile(_)
        | Node::Path(_)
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
        | Node::Split { .. }
        | Node::Mirror { .. }
        | Node::Subtract { .. }
        | Node::Union { .. }
        | Node::Intersect { .. }
        | Node::Assemble { .. }
        | Node::Measure { .. }
        | Node::Assertion(_) => false,
    }
}

/// **What a session's document is called and where it lives** — one
/// value, so the toolbar's name and the file Save As… offers read the
/// same answer and no reader decides which of two fields wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Backing {
    /// No file and no name: the document the viewer starts on.
    Untitled,
    /// No file yet, and the name **New…** was given.
    Named(FileName),
    /// The file it was opened from or last saved to.
    File(PathBuf),
}

/// Exhaustive by destructuring; the shared rule is
/// `crates/viewer/README.md`'s. [`Derived`] renders as ONE field, so
/// its members travel with their declaration rather than being listed
/// a second time here.
///
/// The `_` arms, one reason each: `tol` is `Tol(())`, a ZST with
/// no content to print; `eval`, `checker`, `door`, `certifier` and `ranger` are `dyn`
/// services and implement no `Debug`; `kept_proofs` is every row's cut of
/// the document; and `display` is not derived from
/// the document, is as large as the document's hidden and moved sets, and has its own [`DocSession::display`] door to be
/// dumped through.
///
/// Three carried fields are summaries and each says so where it
/// renders: `states` is the history's LENGTH, and a count cannot be
/// read as the `Vec`; `gesture` and `resolver` are elisions naming
/// what is there, `Some(<Gesture>)` and `Some(<DirResolver>)`, rather
/// than the `bool` their presence is. `finish_non_exhaustive` is about
/// the `_` arms above and is true for reasons unrelated to these.
impl core::fmt::Debug for DocSession {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            history,
            tol: _,
            gesture,
            eval: _,
            retired: _,
            checker: _,
            door: _,
            kept_proofs: _,
            certifier: _,
            ranger: _,
            range_runs,
            generation,
            exhausted,
            told_to_stop,
            requested_resolver: _,
            derived,
            kept,
            trying: _,
            kept_of: _,
            backing,
            display: _,
            landed_withdrawals: _,
            held_layout: _,
            landed_layout: _,
            landed_inserts: _,
            inserts: _,
            presses: _,
            stepped: _,
            resolver,
            store,
            read_head,
            file_head,
            handed,
            folders,
            notation,
            offers: _,
            moved: _,
            priced: _,
            repoints: _,
            pairs: _,
            bundles: _,
            standing: _,
            combines: _,
            rehearsals: _,
            steps: _,
            draft_reads: _,
            proposals: _,
            trials: _,
            unanswered: _,
            trial_bench: _,
            product_acts: _,
            own_spaces: _,
            lofts: _,
            bends: _,
            into_world: _,
            display_view: _,
            graph: _,
            toggles: _,
            drawn_alike: _,
            axis_lines: _,
            asked: _,
            ways_out: _,
            relating: _,
            landing: _,
            forward_from: _,
            door_asked: _,
            on_its_way: _,
            shows_part_way: _,
            awaited: _,
        } = self;
        f.debug_struct("DocSession")
            .field("range_runs", range_runs)
            .field("generation", generation)
            .field("exhausted", exhausted)
            .field("told_to_stop", told_to_stop)
            .field("states", &history.len())
            .field(
                "gesture",
                &gesture.held().map(|_| format_args!("<Gesture>")),
            )
            .field("kept", kept)
            .field("backing", backing)
            .field(
                "resolver",
                &resolver.as_ref().map(|_| format_args!("<DirResolver>")),
            )
            .field("store", &format_args!("{}", store.summary()))
            .field("read_head", read_head)
            .field("file_head", file_head)
            .field("handed", handed)
            .field("folders", folders)
            .field("derived", derived)
            .field("notation", notation)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use std::sync::Arc;

    use super::{DocSession, Refusal};
    use pncad::document::{Doc, Node, ProfileProgram};
    use pncad::geom_core::Tol;

    /// **The offer stands the copy where the door's whole trial does**, bit
    /// for bit: the offer of one mate for two refused reads its pose off a
    /// run of the copy's reads alone (`DocSession::copy_stands`), and the
    /// press is judged whole (`DocSession::bundle_judgement`), so a pose
    /// that moved between the two would offer a press that lands
    /// elsewhere. Two tubes in the world, so the whole trial assembles the
    /// product and the copy's run does not; the refused draft is refused by
    /// both.
    #[test]
    fn the_offer_stands_the_copy_where_the_door_does() {
        use crate::placement::{MatePick, PlacementEditor};
        use crate::test_support::{MATING_HEIGHT, inserted, len, placed, tube_section};
        use pncad::document::{RecipeNodeId, VarKind};
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};

        let tol = Tol::witness();
        let mut doc = Doc::empty_derived("two tubes", tol);
        let mut bodies = [RecipeNodeId::WORLD; 2];
        let mut copies = [RecipeNodeId::WORLD; 2];
        for (i, at) in [0.1, 0.15].into_iter().enumerate() {
            let (with, profile) = inserted(&doc, tube_section([at, 0.0]), tol);
            let (with, body) = inserted(
                &with,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(MATING_HEIGHT[i]),
                    slide: pncad::document::straight(),
                },
                tol,
            );
            (doc, copies[i]) = placed(&with, body, tol);
            bodies[i] = body;
        }
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let rim = |session: &DocSession, at: usize| -> MatePick {
            let (_, ev) = session.landed_pair().expect("landed");
            let name = pncad::select::all_edges(ev, bodies[at])
                .into_iter()
                .find(|name| {
                    pncad::select::edge_carrier_kind(ev, bodies[at], name)
                        .is_ok_and(|kind| kind == pncad::select::CurveKind::Circle)
                })
                .expect("a rim");
            let node = copies[at];
            super::EdgeSelection { name, node, body: 0 }.into()
        };
        let end = |at: usize, end| -> MatePick {
            let path = vec![RoleSeg::Cap(end)];
            let (kind, node) = (EntityKind::Face, bodies[at]);
            let name = StableName { kind, node, path };
            let node = copies[at];
            super::FaceSelection { name, node, body: 0 }.into()
        };
        let mut tool = PlacementEditor::edit(session.committed_doc(), copies[1]).expect("a copy");
        let offer = |session: &mut DocSession, tool: &mut PlacementEditor| {
            let s = &*session;
            let op = tool.offer_proposed(|tool| s.placement_proposal(tool), |op| s.bundle_door(op));
            if let Some(op) = op {
                assert_eq!(session.perform(op).refusal, None);
                session.pump();
                let _ = tool.landed(session.committed_doc());
            }
        };
        let mate = |session: &DocSession, tool: &mut PlacementEditor, kind, picks: [MatePick; 2]| {
            tool.add_mate(kind);
            for pick in picks {
                assert!(tool.pick(session.committed_doc(), pick).is_none());
            }
        };
        let rims = [rim(&session, 1), rim(&session, 0)];
        mate(&session, &mut tool, VarKind::Axis, rims);
        offer(&mut session, &mut tool);
        let ends = [end(1, CapEnd::Start), end(0, CapEnd::End)];
        mate(&session, &mut tool, VarKind::Plane, ends);
        offer(&mut session, &mut tool);
        assert!(tool.pending().is_some(), "the plane mate is refused");

        let judged = |tool: &PlacementEditor| {
            let (doc, ev) = session.landed_pair().expect("landed");
            let op = tool.proposal(doc, ev, tol).expect("a bundle").op();
            let stood = session.bundle_judgement(&op).map(|stood| {
                let stood = stood.expect("the bundle writes something");
                stood.copies.get(&copies[1]).expect("the copy stands").1
            });
            (session.copy_stands(&op), stood)
        };
        let (copy, whole) = judged(&tool);
        assert!(copy.is_none() && whole.is_err(), "the refused draft: {copy:?}");
        let one = session.way_out(&tool).one.expect("the offer");
        let mut taken = tool.clone();
        one.put(&mut taken);
        let (copy, whole) = judged(&taken);
        let (copy, whole) = (copy.expect("the offer's pose"), whole.expect("lands"));
        assert!(copy.bit_eq(&whole), "the offer's {copy:?}, the door's {whole:?}");
    }

    /// **An action that swallows a refusal commits nothing.** The
    /// action lands a square profile, has another refused (a circle split
    /// into one arc), ignores the refusal, lands a second square and
    /// answers success; the door still refuses the whole action, so
    /// neither square is committed. This reds if the run goes on past a
    /// refusal, which would commit the two squares around it.
    #[test]
    fn an_action_that_swallows_a_refusal_commits_nothing() {
        let tol = Tol::witness();
        let mut session = DocSession::inline(Doc::empty_derived("swallowed-refusal", tol), tol);
        let square = || crate::test_support::square(0.01);
        let before = session.history().len();
        let outcome = session.commit_run(|run| {
            run.insert(square())?;
            let one_arc = crate::sketch::path_program(
                &[pncad::profile::Step::CircleSplit {
                    centre: pncad::geom_core::Point2::origin(),
                    radius: 0.01,
                    n: 1,
                    phase: 0.0,
                }],
                crate::props::Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("a split circle lowers");
            let _ = run.insert(Node::Profile(ProfileProgram {
                loops: vec![one_arc.into()],
                ids: Vec::new(),
                on: None,
            }));
            let _ = run.insert(square());
            Ok(())
        });
        assert!(
            matches!(outcome.refusal, Some(Refusal::Edit(_))),
            "the profile's refusal is the action's: {:?}",
            outcome.refusal
        );
        assert!(outcome.committed.is_empty(), "nothing is committed");
        assert_eq!(session.history().len(), before, "nothing is recorded");
        assert!(session.committed_doc().is_empty(), "neither square landed");
    }

    /// **What a gap says of its two faces is asked once, by whoever asks
    /// first**: a requirement written off the tool's two faces, on a body
    /// of its own and on a pattern's copy, reads the pair the tool holds,
    /// and beside its number the answer is the one kept for the tool.
    ///
    /// Red where Properties derives another pair, or asks the kernel
    /// itself.
    #[test]
    fn a_gaps_note_is_the_answer_kept_for_the_tools_pair() {
        use super::{FaceSelection, PatternDirection, PatternRuleSpec, SessionOp};
        use crate::combine::{AssertionMeasure, AssertionTool, LOOK_AWAY};
        use pncad::select::{EntityKind, NamePat, Selector};
        let tol = Tol::witness();
        for copied in [false, true] {
            let (doc, [block, _], [left, _]) = crate::test_support::two_blocks_apart(tol);
            let mut session = DocSession::inline(doc, tol);
            session.pump();
            let node = if copied {
                let outcome = session.perform(SessionOp::AddPattern {
                    input: block.into(),
                    count: 3,
                    rule: PatternRuleSpec::Linear {
                        direction: PatternDirection::Axis(pncad::document::TargetAxis::Y),
                        spacing: crate::test_support::len(0.05),
                    },
                });
                assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
                session.pump();
                outcome.made.expect("the pattern")
            } else {
                left
            };
            let doc = session.committed_doc();
            let read = doc.read_of_body(node, 0).expect("a body");
            let eval = session.evaluation().expect("landed");
            let faces = editor_core::test_support::selected(
                eval,
                read,
                &Selector::of(NamePat::of_kind(EntityKind::Face)),
            );
            let holding = |a: usize, b: usize| {
                let mut tool = AssertionTool::new();
                for i in [a, b] {
                    let name = faces[i].clone();
                    tool.seat_face(
                        doc,
                        FaceSelection {
                            name,
                            node,
                            body: 0,
                        },
                    );
                }
                tool
            };
            let noted = |tool: &AssertionTool| {
                session
                    .pair_reads(tool)
                    .note(AssertionMeasure::Gap)
                    .is_some()
            };
            let tool = (0..faces.len())
                .flat_map(|a| (0..faces.len()).map(move |b| (a, b)))
                .map(|(a, b)| holding(a, b))
                .find(noted)
                .expect("two faces that look away from each other");
            let claim = AssertionMeasure::Gap.claim(
                pncad::document::AssertionRelation::AtLeast,
                crate::test_support::len(0.0),
            );
            let made = session.perform(tool.op(claim).expect("held")).made;
            session.pump();
            let pair = tool.faces(session.committed_doc()).expect("two faces");
            let kept = || session.pairs.at(session.moment(), &pair);
            assert_eq!(kept(), None, "the premise: the run landed anew");
            let note = session.gap_note(made.expect("made"));
            assert_eq!(note, Some(LOOK_AWAY), "copied: {copied}");
            assert!(kept().is_some(), "copied: {copied}: another pair is kept");
        }
    }

    /// **A pattern member's trace window is its own body's reach**
    /// (`body_reach`, read by `sketch_trace`): the pattern built, and
    /// its member at index 1 is read through the body door. Red if the
    /// reach asks the node for one value, which a family has none of,
    /// and so falls back to the unit window.
    #[test]
    fn a_pattern_members_reach_is_read_off_its_body() {
        use super::{PatternDirection, PatternRuleSpec, SessionOp, body_reach};
        let tol = Tol::witness();
        let (doc, [block, _], _) = crate::test_support::two_blocks_apart(tol);
        let mut session = DocSession::inline(doc, tol);
        let outcome = session.perform(SessionOp::AddPattern {
            input: block.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: crate::test_support::len_mm(0.05),
            },
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        let pattern = outcome.made.expect("the pattern is made");
        session.pump();
        let ev = session.evaluation().expect("the pattern landed");
        let block_reach = body_reach(ev, block, 0).expect("the block reaches");
        for member in [0, 1] {
            let reach = body_reach(ev, pattern, member).expect("a member is read on its body");
            assert!(
                reach >= block_reach,
                "member {member} reaches {reach}, at least its block's {block_reach}"
            );
        }
        assert!(body_reach(ev, pattern, 2).is_none(), "no third member");
    }

    /// **A body's shortest edge is read off its body**
    /// (`shortest_edge`, what a blend's default size is a quarter of):
    /// a square block extruded lower than it is wide reads its height,
    /// and a node with no body reads nothing.
    #[cfg(feature = "app")]
    #[test]
    fn a_blocks_shortest_edge_is_its_shorter_side() {
        use crate::test_support::{CLEARANCE_HEIGHT, CLEARANCE_SIDE};
        let tol = Tol::witness();
        let (doc, [block, _], _) = crate::test_support::two_blocks_apart(tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let ev = session.evaluation().expect("the blocks landed");
        let shortest = super::shortest_edge(ev, block, 0).expect("the block has edges");
        let want = CLEARANCE_SIDE.min(CLEARANCE_HEIGHT);
        assert!(
            (shortest - want).abs() < 1e-12,
            "the block's shortest edge is {want}, read {shortest}"
        );
        assert!(
            super::shortest_edge(ev, block, 1).is_none(),
            "no second output"
        );
    }

    /// **A verdict of the selection holds the document it was asked over**,
    /// and copies none: one is taken in every frame.
    ///
    /// *Red if* judging the selection clones the document.
    #[test]
    fn judging_the_selection_copies_no_document() {
        let tol = Tol::witness();
        let doc = pncad::document::Doc::empty_derived("idle", tol);
        let mut session = super::DocSession::inline(doc, tol);
        session.pump();
        session.pump();
        let landed = Arc::clone(&session.derived.landed.as_ref().expect("landed").doc);
        let (_, _, asked) = session.derived.verdict.as_ref().expect("a verdict");
        assert!(Arc::ptr_eq(asked.as_ref().expect("a document"), &landed));
    }

    /// **The hide admission is asked of the document the op reads, not
    /// of the one the graph is drawn from**: an instance deleted since
    /// the last landing still has a node row, and the answer for it is
    /// the refusal `SetBodyOn` gives.
    #[test]
    fn a_deleted_instance_not_yet_landed_is_refused_its_hide() {
        use pncad::document::{ContentPin, DocRef, DocumentId, ProfileDoc};

        use super::{DocSession, SessionOp};
        let tol = Tol::witness();
        let mut doc = ProfileDoc::empty(DocumentId::derive("hide-asm"), tol);
        let instance = crate::test_support::insert_into(
            &mut doc,
            Node::instantiate_part(
                DocRef {
                    id: DocumentId::derive("hide-part"),
                    pin: ContentPin::of_bytes(b"hide-part"),
                },
                pncad::document::Operand::Var(pncad::document::VarId::WORLD),
                pncad::document::stand().bundle(),
            ),
            tol,
        );
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        assert!(session.body_toggle_refusal(instance).is_none());
        let deleted = session.perform(SessionOp::DeleteNode { node: instance });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        assert!(
            session.node_rows().iter().any(|row| row.id == instance),
            "the graph still draws the landed document's row"
        );
        let said = session
            .body_toggle_refusal(instance)
            .expect("the committed document holds no such node")
            .to_string();
        let got = session
            .perform(SessionOp::SetBodyOn {
                node: instance,
                on: false,
            })
            .refusal
            .expect("the op refuses a deleted instance")
            .to_string();
        assert_eq!(said, got);
        assert_eq!(said, "node is not in the document");
    }

    /// **A reader waits for the nodes it names, and for no other**: over
    /// a run that has the result of one block of two, a reader of that
    /// block is handed the run and a reader of the other waits. Red if the
    /// door answers for the run as a whole, or hands out one that the
    /// reader's own node is missing from.
    #[test]
    fn a_reader_waits_for_the_nodes_it_names_alone() {
        use crate::nodes::Waits;
        let tol = Tol::witness();
        let (doc, [left, right], _) = crate::test_support::two_blocks_apart(tol);
        let (mut session, paced) = held_at(doc, tol, right);
        assert!(session.run_for([left]).is_ok(), "its result is in");
        let waits = Some(Waits::Node {
            node: right,
            owed: pncad::document::Owed::Running,
        });
        assert_eq!(session.run_for([right]).err(), waits);
        assert_eq!(session.run_for([left, right]).err(), waits);
        assert_eq!(session.whole_waits(), waits, "so does a reader of them all");

        paced.hold(None);
        session.pump();
        assert!(session.run_for([left, right]).is_ok(), "the whole run");
        assert_eq!(session.whole_waits(), None);
    }

    /// **A draft that no frame changes is staged once**: to ask what it
    /// reads is to apply its bundle to the whole document, and the panel
    /// asks every frame, while a name is typed as well. Red if
    /// [`DocSession::draft_reads`] stages it again for the same draft and
    /// document, or keeps the answer past either.
    #[test]
    fn what_a_draft_reads_is_kept_while_nothing_changes() {
        use crate::placement::PlacementEditor;
        use editor_core::test_support::derivations;
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("draft-kept", tol);
        let mut session = DocSession::inline(doc, tol);
        let space = session
            .committed_doc()
            .node_space(block)
            .expect("in a space");
        let made = session.perform(super::SessionOp::AddDatum { space, seat: None });
        session.pump();
        let seated = made.made.expect("a datum");
        let mut tool = PlacementEditor::edit(session.committed_doc(), seated).expect("opens");
        let staged = |session: &DocSession, tool: &PlacementEditor| {
            derivations(|| assert!(session.run_for_draft(tool).is_ok())) > 0
        };
        assert!(staged(&session, &tool), "the premise");
        assert!(!staged(&session, &tool), "asked again");
        tool.add_mate(pncad::document::VarKind::Plane);
        assert!(staged(&session, &tool), "the draft changed");
        assert!(!staged(&session, &tool), "asked again");
        let made = session.perform(super::SessionOp::AddDatum { space, seat: None });
        assert!(made.refusal.is_none());
        session.pump();
        assert!(staged(&session, &tool), "the document changed");
    }

    /// A session on `doc` whose first run has come to `node`, and goes no
    /// further until the evaluator lets it.
    fn held_at(
        doc: Doc<ProfileProgram>,
        tol: Tol,
        node: super::RecipeNodeId,
    ) -> (DocSession, crate::test_support::PacedEvaluator) {
        let paced = crate::test_support::PacedEvaluator::default();
        paced.hold(Some(node));
        let mut session = DocSession::new(doc, tol, Box::new(paced.clone()));
        session.show_part_way(Some(crate::pickindex::LastDrawn::default()));
        session.pump();
        (session, paced)
    }

    /// **A placement draft reads the nodes it names and no other**: over
    /// a run that holds those alone, with the boss beside them owed, it
    /// proposes what it does over the whole run, in a new row picked on a
    /// face, in the row as the bundle wrote it, and picked on a datum. Red
    /// if [`crate::placement::PlacementEditor::reads`] misses a node that
    /// the draft reads, or names every node.
    #[test]
    fn a_placement_draft_reads_the_nodes_it_names_alone() {
        use crate::nodes::Waits;
        use crate::placement::PlacementEditor;
        use pncad::document::VarKind;
        let tol = Tol::witness();
        let (doc, block, boss) = crate::test_support::boss_on_block("draft-reads", tol);
        let mut session = DocSession::inline(doc, tol);
        let datum = |session: &mut DocSession, of| {
            let space = session.committed_doc().node_space(of).expect("in a space");
            let made = session.perform(super::SessionOp::AddDatum { space, seat: None });
            session.pump();
            made.made.expect("a datum")
        };
        let [seated, beside] = [(); 2].map(|()| datum(&mut session, block));
        let agrees = |session: &DocSession, tool: &PlacementEditor| {
            let doc = session.committed_doc();
            let reads = tool.reads(doc, tol);
            let named = session
                .read_run(doc, None, &reads)
                .expect("nothing stops it");
            assert!(
                crate::world::is_owed(&named, boss),
                "the premise: {reads:?}"
            );
            let whole = session.evaluation().expect("landed");
            let of = |ev| tool.proposal(doc, ev, tol).expect("proposes");
            assert_eq!(of(&named), of(whole));
            of(whole).op()
        };

        let edit = |session: &DocSession| {
            PlacementEditor::edit(session.committed_doc(), seated).expect("opens")
        };
        let mut tool = edit(&session);
        tool.add_mate(VarKind::Plane);
        let face = super::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: block,
                path: vec![editor_core::test_support::cap_role(
                    session.committed_doc(),
                    block,
                    pncad::prelude::CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: block,
            body: 0,
        };
        assert!(tool.pick(session.committed_doc(), face).is_none());
        let op = agrees(&session, &tool);
        assert!(session.perform(op).refusal.is_none(), "it lands");
        session.pump();
        agrees(&session, &edit(&session));

        let mut tool = edit(&session);
        tool.add_mate(VarKind::Frame);
        tool.pick_datum(session.committed_doc(), beside);
        assert!(tool.reads(session.committed_doc(), tol).contains(&beside));

        let (session, _) = held_at(session.committed_doc().clone(), tol, beside);
        let waits = Waits::Node {
            node: beside,
            owed: pncad::document::Owed::Running,
        };
        assert!(session.run_for([boss]).is_ok(), "the premise");
        assert_eq!(session.run_for_draft(&tool).err(), Some(waits));
    }

    /// **A draft reads what a mate put in as written reads**
    /// (`PlacementEditor::add_written`): it holds no pick, and until the
    /// bundle lands the placement does not read what it reads. Red if
    /// [`crate::placement::PlacementEditor::reads`] lists picks alone: over
    /// the nodes it names the copy's spin then reads as not measured.
    #[test]
    fn a_draft_reads_what_a_mate_put_in_as_written_reads() {
        use crate::placement::PlacementEditor;
        use pncad::document::VarKind;
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("review-10755", tol);
        let mut session = DocSession::inline(doc, tol);
        // Everything stands in the world, whose space no operation makes.
        let world = pncad::document::VarId::WORLD;
        let copy_of = |body| {
            let doc = session.committed_doc();
            (doc.ids().into_iter())
                .find(|&id| {
                    crate::world::copy_source(doc, id, 0).is_some_and(|s| s.operation == body)
                })
                .expect("a copy in the world")
        };
        let on = copy_of(block);
        let made = session.perform(super::SessionOp::AddDatum {
            space: world,
            seat: None,
        });
        let seated = made.made.expect("a datum");
        session.pump();
        let doc = session.committed_doc();
        let whole = session.evaluation().expect("landed");
        let mut picked = PlacementEditor::edit(doc, seated).expect("opens");
        picked.add_mate(VarKind::Plane);
        let face = super::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: block,
                path: vec![editor_core::test_support::cap_role(
                    session.committed_doc(),
                    block,
                    pncad::prelude::CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: on,
            body: 0,
        };
        assert!(picked.pick(doc, face).is_none());
        assert!(picked.reads(doc, tol).contains(&on), "a pick is named");
        let proposed = picked.proposal(doc, whole, tol).expect("proposes");
        let mate = proposed.mates[0].mate.clone();

        let mut tool = PlacementEditor::edit(doc, seated).expect("opens");
        tool.add_written(doc, &mate);
        let reads = tool.reads(doc, tol);
        let named = session.read_run(doc, None, &reads).expect("runs");
        let of = |ev| tool.proposal(doc, ev, tol).expect("proposes").values;
        assert_eq!(
            of(&named),
            of(whole),
            "over the nodes it names, {reads:?}, and over the whole run"
        );
    }

    /// **A draft names no node that it does not read**: over a run that
    /// owes the body whose space it is put in, a draft with no mate, and
    /// one mated to a datum there, each propose what they do over the whole
    /// run. Red if the operation that makes the space is named: a placement
    /// depends on its target by name alone (`Doc::read_ports`).
    #[test]
    fn a_draft_does_not_wait_for_the_body_whose_space_it_is_in() {
        use crate::placement::PlacementEditor;
        use pncad::document::VarKind;
        let tol = Tol::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("draft-in-a-space", tol);
        let mut session = DocSession::inline(doc, tol);
        let space = session.committed_doc().node_space(block).expect("a space");
        let [seated, beside] = [(); 2].map(|()| {
            let made = session.perform(super::SessionOp::AddDatum { space, seat: None });
            made.made.expect("a datum")
        });
        session.pump();
        let doc = session.committed_doc();
        let bare = PlacementEditor::edit(doc, seated).expect("opens");
        let mut mated = bare.clone();
        mated.add_mate(VarKind::Frame);
        mated.pick_datum(doc, beside);
        let whole = session.evaluation().expect("landed");
        for (tool, reads) in [(bare, vec![seated]), (mated, vec![seated, beside])] {
            assert_eq!(tool.reads(doc, tol), reads);
            let named = session.read_run(doc, None, &reads).expect("runs");
            assert!(crate::world::is_owed(&named, block), "the premise");
            let of = |ev| tool.proposal(doc, ev, tol).expect("proposes");
            assert_eq!(of(&named), of(whole));
        }
    }

    /// **What a draft proposes over the nodes it names is what it proposes
    /// over the whole run**, its refusals too: rows struck, unfinished, with
    /// two picks or an offset, its target changed, a value typed on no
    /// mate. Red if `PlacementEditor::staged_reads` leaves out a row that
    /// the proposal reads.
    #[test]
    fn drafts_propose_the_same_over_the_nodes_they_name() {
        use crate::placement::PlacementEditor;
        use crate::test_support::len;
        use pncad::document::{Coord, VarKind};
        let tol = Tol::witness();
        let (doc, block, boss) =
            crate::test_support::boss_on_block("drafts-over-the-nodes-they-name", tol);
        let mut session = DocSession::inline(doc, tol);
        let world = pncad::document::VarId::WORLD;
        let copy_of = |session: &DocSession, body| {
            let doc = session.committed_doc();
            (doc.ids().into_iter())
                .find(|&id| {
                    crate::world::copy_source(doc, id, 0).is_some_and(|s| s.operation == body)
                })
                .expect("a copy in the world")
        };
        let (on_block, on_boss) = (copy_of(&session, block), copy_of(&session, boss));
        let inner = session.committed_doc().node_space(block).expect("a space");
        let [seated, beside] = [(); 2].map(|()| {
            let made = session.perform(super::SessionOp::AddDatum {
                space: world,
                seat: None,
            });
            made.made.expect("a datum")
        });
        session.pump();
        let face = |body, copy, end| super::FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: body,
                path: vec![editor_core::test_support::cap_role(
                    session.committed_doc(),
                    body,
                    end,
                    geom_core::Tol::witness(),
                )],
            },
            node: copy,
            body: 0,
        };
        use pncad::prelude::CapEnd;
        let (top, bottom) = (
            face(block, on_block, CapEnd::End),
            face(boss, on_boss, CapEnd::Start),
        );
        let doc = session.committed_doc().clone();
        let base = PlacementEditor::edit(&doc, seated).expect("opens");
        let with = |change: &dyn Fn(&mut PlacementEditor)| {
            let mut tool = base.clone();
            change(&mut tool);
            tool
        };
        let mated = |tool: &mut PlacementEditor, kind, face: &super::FaceSelection| {
            tool.add_mate(kind);
            let _ = tool.pick(&doc, face.clone());
        };
        let spin = Coord::Spin(None);
        let centimetre = len(0.01);
        let drafts: Vec<(&str, PlacementEditor)> = vec![
            ("bare", base.clone()),
            ("plane", with(&|t| mated(t, VarKind::Plane, &top))),
            (
                "offset",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.set_offset(0, Some(len(0.01)));
                }),
            ),
            (
                "struck",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.strike(0, true);
                }),
            ),
            (
                "struck beside one",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    mated(t, VarKind::Plane, &bottom);
                    t.strike(0, true);
                }),
            ),
            ("unfinished", with(&|t| t.add_mate(VarKind::Plane))),
            (
                "unfinished beside one",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.add_mate(VarKind::Frame);
                }),
            ),
            (
                "a kind that does not read it",
                with(&|t| mated(t, VarKind::Axis, &top)),
            ),
            (
                "two bodies",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    mated(t, VarKind::Plane, &bottom);
                }),
            ),
            (
                "a datum",
                with(&|t| {
                    t.add_mate(VarKind::Frame);
                    t.pick_datum(&doc, beside);
                }),
            ),
            (
                "a value on no mate",
                with(&|t| {
                    t.type_value(Coord::Slide(None), centimetre.clone());
                }),
            ),
            (
                "a value of the wrong unit",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.type_value(spin.clone(), centimetre.clone());
                }),
            ),
            (
                "a slide",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.type_value(
                        Coord::Slide(Some(pncad::document::TargetAxis::X)),
                        centimetre.clone(),
                    );
                }),
            ),
            (
                "into a body's space",
                with(&|t| {
                    t.set_target(crate::session::PlaceTarget::space(inner));
                }),
            ),
            (
                "into a body's space, mated outside it",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.set_target(crate::session::PlaceTarget::space(inner));
                }),
            ),
            (
                "into a new space",
                with(&|t| {
                    mated(t, VarKind::Plane, &top);
                    t.set_target(crate::session::PlaceTarget::NewSpace);
                }),
            ),
        ];
        let whole = session.evaluation().expect("landed");
        let mut unlike = Vec::new();
        for (what, tool) in &drafts {
            let reads = tool.reads(&doc, tol);
            let named = session.read_run(&doc, None, &reads).expect("runs");
            let of = |ev| format!("{:?}", tool.proposal(&doc, ev, tol));
            let (a, b) = (of(&named), of(whole));
            if a != b {
                unlike.push(format!("{what}: {a}\nagainst {b}"));
            }
        }
        assert!(unlike.is_empty(), "{}", unlike.join("\n"));
    }

    /// **No witness is named in a run its pair was not certified for**:
    /// while a takeover's door run judges the shown document's names
    /// (`Names::Seeded`), the picture and the certified pair are still
    /// the landing's, so `witness` abstains — even where that run's
    /// document reads the same.
    ///
    /// Red if `witness` takes the names run without asking whether it is
    /// the landing's.
    #[test]
    fn a_witness_abstains_while_a_door_run_judges_names() {
        use crate::test_support::len;
        use pncad::document::ClearanceBounds;
        let tol = Tol::witness();
        let (doc, blocks, _) = crate::test_support::two_blocks_apart(tol);
        let mut session = DocSession::inline(doc, tol);
        let added = session.perform(super::SessionOp::AddAssertion {
            a: super::AssertedSeat::Body(blocks[0].into()),
            b: super::AssertedSeat::Body(blocks[1].into()),
            claim: crate::session::AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.02))),
        });
        let violated = added.made.expect("the requirement is a node");
        session.pump();
        assert!(
            session.witness(violated).is_some(),
            "the premise: a pair to draw"
        );
        // The window a takeover opens: a run of the shown document that
        // is not the landing's judges its names until the landing.
        session.request_eval();
        let (doc, evaluation) = {
            let run = session.derived.landed.as_ref().expect("landed");
            (
                Arc::new(run.doc.as_ref().clone()),
                Arc::clone(&run.evaluation),
            )
        };
        session.derived.seeded = Some(super::SeededRun {
            generation: session.generation,
            doc,
            evaluation,
        });
        session.derived.names = super::Names::Seeded;
        assert!(session.names_ahead_of_the_picture(), "the premise");
        assert!(
            session.witness(violated).is_none(),
            "no pair is named in a run it was not certified for"
        );
    }

    /// **The evaluation is a source of a part's version only where the
    /// part's canonical bytes hash to the pin** ([`super::HeldParts`]):
    /// two versions of one part are each their own, by pin, and a
    /// resolver that answers a pin with other content leaves a part the
    /// evaluation holds that is no version of that pin, which a save
    /// refused for that version says. Red if the source hands back bytes
    /// under a pin they do not hash to, matches a part by its id alone,
    /// or the refusal stops saying why.
    #[test]
    fn the_evaluation_is_a_source_only_of_parts_that_hash_to_their_pin() {
        use super::{HeldParts, SaveAct};
        use pncad::document::{
            ContentPin, DocRef, DocumentId, EvalOptions, HeldVersion, Operand, PartResolver,
            ProfileDoc, ResolveFailure, VarId,
        };
        use pncad::workspace::{VersionSource, WorkspaceError};
        use std::collections::BTreeMap;

        /// Answers each pin it knows with its document, and any other
        /// with `rest`.
        #[derive(Debug)]
        struct Lying {
            by_pin: BTreeMap<ContentPin, ProfileDoc>,
            rest: ProfileDoc,
        }
        impl PartResolver for Lying {
            fn resolve(&self, doc_ref: &DocRef, _: Tol) -> Result<ProfileDoc, ResolveFailure> {
                Ok(self.by_pin.get(&doc_ref.pin).unwrap_or(&self.rest).clone())
            }
        }

        let tol = Tol::witness();
        let block = |height: f64| {
            let mut part = ProfileDoc::empty(DocumentId::derive("held-part"), tol);
            let profile = crate::test_support::insert_into(
                &mut part,
                crate::test_support::rectangle([0.0, 0.0], 0.01, 0.01),
                tol,
            );
            let extrude = crate::test_support::insert_into(
                &mut part,
                Node::Extrude {
                    profile: profile.into(),
                    distance: crate::test_support::len(height),
                    slide: pncad::document::straight(),
                },
                tol,
            );
            crate::test_support::placed(&part, extrude, tol).0
        };
        let versions = [block(0.01), block(0.02)];
        let refs = versions.each_ref().map(|part| DocRef {
            id: part.id(),
            pin: pncad::document::content_pin(part, tol).expect("pins"),
        });
        assert_ne!(refs[0].pin, refs[1].pin, "two versions of one part");
        let off = DocRef {
            id: versions[0].id(),
            pin: ContentPin::of_bytes(b"another version"),
        };
        let absent = DocRef {
            id: DocumentId::derive("held-elsewhere"),
            pin: ContentPin::of_bytes(b"absent"),
        };
        let mut asm = ProfileDoc::empty(DocumentId::derive("held-asm"), tol);
        for doc_ref in [refs[0], refs[1], off] {
            crate::test_support::insert_into(
                &mut asm,
                Node::instantiate_part(
                    doc_ref,
                    Operand::Var(VarId::WORLD),
                    pncad::document::stand().bundle(),
                ),
                tol,
            );
        }
        let lying = Lying {
            by_pin: refs
                .iter()
                .zip(&versions)
                .map(|(doc_ref, part)| (doc_ref.pin, part.clone()))
                .collect(),
            rest: versions[0].clone(),
        };
        let evaluation = editor_core::test_support::evaluate::<f64>(
            &asm,
            None,
            &pncad::document::CancelToken::new(),
            &EvalOptions {
                resolver: Some(Arc::new(lying)),
                ..EvalOptions::default()
            },
            tol,
        );
        let held = HeldParts::of(Some(Arc::new(evaluation)));

        for (doc_ref, part) in refs.iter().zip(&versions) {
            let version = pncad::workspace::version_of(part, tol).expect("serializes");
            assert_eq!(
                held.version(doc_ref, tol).expect("reads"),
                Some(version),
                "each version the evaluation holds is its own, by pin"
            );
        }
        assert_eq!(
            held.held(&off, tol),
            Some(HeldVersion::OffPin),
            "held, off its pin"
        );
        assert_eq!(
            held.version(&off, tol).expect("reads"),
            None,
            "a part held under a pin its bytes do not hash to is no source"
        );
        assert_eq!(held.held(&absent, tol), None, "a part not held");
        assert_eq!(held.version(&absent, tol).expect("reads"), None);

        let refusal = |wanted: DocRef| {
            super::save_refusal(
                WorkspaceError::NotHeld {
                    id: wanted.id,
                    wanted: wanted.pin,
                    head: None,
                },
                Ok(None),
                &held,
                SaveAct::Save,
                std::path::Path::new("assembly.pncad"),
                tol,
            )
        };
        const SAYS: &str = "the evaluation holds that part, but its document no longer writes \
                            as that version";
        let said = refusal(off);
        assert!(
            matches!(said, Refusal::SaveNotHeld { off_pin: true, .. }),
            "{said:?}"
        );
        assert!(said.to_string().contains(SAYS), "{said}");
        let said = refusal(absent);
        assert!(
            matches!(said, Refusal::SaveNotHeld { off_pin: false, .. }),
            "{said:?}"
        );
        assert!(!said.to_string().contains(SAYS), "{said}");
    }
}
