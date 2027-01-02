//! **The in-flight form state**: what a panel is mid-edit on, and its
//! lowering to the document's own types.
//!
//! A VOCABULARY module (`crates/viewer/README.md`, Module boundaries).
//! [`Drafts`] is layer-3 state that never enters the document — an
//! expression the user is typing is not an edit until they commit it —
//! and its methods turn typed field values into [`Expr`](editor_core::Expr)s and
//! [`LoopEntry`]s. Nothing here names `DocSession`, `ViewerApp` or
//! `egui`; the panels write these fields and read nothing back.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use pncad::document::{
    Dimension, DimensionError, Doc, Evaluation, Formula, Label, LabelFault, LoopEntry, Node,
    ProfileProgram, RecipeNodeId, RecordedProgramError, Sentence, SlotId, Speaker, StepArg, StepId,
    SweepMotion, ThreadLength, ThreadName, VarId, VarName, slot_admits,
};
use pncad::geom_core::{Point2, Tol, Vec2};
use pncad::profile::{Step, Target, Verb};
use pncad::quantity::UnitDef;
use pncad::topo::BooleanOp;

use crate::blend::BlendKindChoice;
use crate::combine::{AssertionMeasure, PatternOutputChoice};
use crate::forms::{PatternLayoutChoice, ShapeKind};
use crate::frame::Tone;
use crate::loss::Goes;
use crate::nodes::HeldPick;
use crate::offer::{DropWhy, Dropped, Editor, Lost, TextGone, TextWent};
use crate::onface::OnFaceTool;
use crate::props::{self, Notation, SlotRow};
use crate::seats::{FaceRole, SeatError};
use crate::session::{FaceSelection, Refusal, SessionOp, SketchTrace, SketchTraceFault};
use crate::sizes::{LengthEntry, SizeTo};
use crate::sketch::{self, HeldRefusal, HeldStep, HeldStepFault};
use crate::tools::{Edited, ToolKind, Tools, Way};

/// Transient text a panel is mid-edit on.
///
/// Layer-3 state that never enters the document: an expression the
/// user is typing is not an edit until they commit it, and a draft
/// abandoned by selecting elsewhere leaves nothing behind.
///
/// **Two kinds of field**: chrome, which outlives the document, and
/// what is held about the document, which a replacement drops — every
/// field is one or the other at [`Self::document_replaced`].
#[derive(Debug)]
pub(crate) struct Drafts {
    /// The View pane's δ field, in the working length unit AS TYPED: `Some` only
    /// once a keystroke has landed in it, and only while it holds the
    /// focus that keystroke arrived under. `None` otherwise, so a
    /// field nobody has typed into shows the δ actually in force —
    /// including one the triangle budget chose after this field last
    /// committed — and has nothing of its own to commit when the focus
    /// leaves it.
    pub(crate) delta_text: Option<String>,
    /// The text each value field refused, by the slot it is of.
    ///
    /// The field's text is egui's while it has focus and the
    /// document's afterwards, so there is only one thing this layer
    /// has to remember: text whose own refusal sent it back
    /// ([`crate::session::Refusal::keeps_text`]). Acting on the refusal — going off to
    /// declare the variable it named — must not cost the text that
    /// raised it, so the field keeps showing it until its own next entry,
    /// a number or a text ([`crate::session::SessionOp::field_entry`]).
    pub(crate) values: Refused<(RecipeNodeId, SlotId)>,
    /// The naming field, while it is open ([`NameDraft`]).
    pub(crate) name_draft: Option<NameDraft>,
    /// The selected variable's rename field ([`RenameDraft`]).
    pub(crate) rename_draft: Option<RenameDraft>,
    /// **Whether the add-variable form is open** — its `New variable…`
    /// door clicked, or an unknown-variable refusal's offer landed
    /// ([`crate::recourse::Heard::CreateVariable`]). Closed, the form's fields
    /// below are not drawn.
    pub(crate) new_variable_open: bool,
    /// The add-variable form's name field.
    pub(crate) new_variable_name: String,
    /// Its chosen dimension — `None` until the user picks one, and
    /// the commit button waits for the pick. The offer path lands
    /// here from an expression whose context does not determine the
    /// new variable's dimension, and a silently-defaulted one would
    /// be a guess none of this program's doors make.
    pub(crate) new_variable_dimension: Option<Dimension>,
    /// **The variable whose row the variables list brings into view and
    /// focuses on its next drawing** ([`VariableFocus`]), once: an
    /// `edit <var>` door clicked, or the add-variable form's
    /// declaration accepted.
    pub(crate) variable_focus: Option<VariableFocus>,
    /// **The slot whose field the Properties pane focuses on its next
    /// drawing**, once: the value a creation inserted at a default the
    /// person is meant to type over ([`Self::creation_landed`]).
    pub(crate) slot_focus: Option<(RecipeNodeId, SlotId)>,
    /// **The profile step (loop, place) the editor brings into view and
    /// focuses on its next drawing**, once: a segment of the edited
    /// profile clicked in the viewport.
    pub(crate) step_focus: Option<(usize, usize)>,
    /// **What is said of the edited profile's steps is brought into view
    /// at the editor's next drawing**, once: the way to it on the status
    /// line was followed.
    pub(crate) show_steps_said: bool,
    /// **The profile step (loop, place) the viewport lights** on the
    /// edited profile's drawing: the step being edited, else the one
    /// whose row the pointer is over. Written by the editor each frame
    /// it draws.
    ///
    /// Not the app's `step_edited`, which lights the walls a committed
    /// step swept: that one names a committed step by its id and follows
    /// the keyboard only, while this one names a row by its place —
    /// a step the draft made has no id yet — and follows the pointer
    /// too, on the profile's own drawing rather than on a body.
    pub(crate) step_lit: Option<(usize, usize)>,
    /// The variable an unknown-variable refusal offered to create
    /// ([`crate::recourse::Heard::CreateVariable`]), and the entry that
    /// asked for it; shown over the form while the name field still says
    /// the name.
    pub(crate) new_variable_offer: Option<VariableOffer>,
    /// **The field whose standing text is to be entered again**: the
    /// variable it lacked was declared by itself ([`Self::accepted`]). The
    /// field takes it as it is next drawn ([`Self::reenter`]), and no
    /// other does.
    pub(crate) reentry: Option<EntryField>,
    /// The text a variable's row refused, as [`Self::values`] is a
    /// slot's: it stands in the row's field until another entry there is
    /// taken or Escape puts back the variable's value.
    /// A thread's size has a field for each of its lengths, and no other.
    pub(crate) variable_text: Refused<(VarId, Option<ThreadLength>)>,
    /// Whether the form that declares a thread's size is open.
    pub(crate) new_size_open: bool,
    /// Its name field.
    pub(crate) new_size_name: String,
    /// The table and the row picked in it; `None` until one is.
    pub(crate) new_size_row: Option<(Option<VarId>, ThreadName)>,
    /// What the placement editor's number fields hold beside its draft.
    pub(crate) placement_fields: PlacementFields,
    /// The placement whose editor they are typed in, as it was last
    /// spoken: another, or none, drops them, said.
    pub(crate) placement_value_door: Option<crate::nodes::Named>,
    /// The text each count of a form refused, by what the count is of.
    pub(crate) counts: Refused<CountOf>,
    /// The toolbar's New… form: `Some(text)` while the name field is
    /// open, `None` while it is not. The op is not emitted until
    /// its commit — a name in flight is a draft, not a document.
    pub(crate) new_doc_name: Option<String>,
    /// The trace's branches: which crossing, and which sense.
    pub(crate) trace_gesture: sketch::TraceGesture,
    /// The trace the profile-on-a-face tool's two faces show, as last
    /// read against the landed evaluation ([`Self::trace_wanted`], [`Self::show_trace`]).
    pub(crate) trace_shown: Option<TraceShown>,
    /// The pattern tool's rule choice.
    pub(crate) pattern_kind: PatternLayoutChoice,
    /// Its output choice — which of the two doors the commit button
    /// calls, and so whether the placements come out as separate
    /// instances or as one fused body.
    pub(crate) pattern_output: PatternOutputChoice,
    /// Which instance of a pattern it projects — an INTEGER all the
    /// way from the field: the slot it lands in is Count-typed and a
    /// number rounded on the way could differ from the one on screen.
    pub(crate) part_instance: i64,
    /// The blend form's kind choice — which of the two doors the
    /// commit button calls.
    pub(crate) blend_kind: BlendKindChoice,
    /// The assertion form's choice of measure.
    pub(crate) assertion_measure: AssertionMeasure,
    /// **The path editor opened on a committed profile** — its
    /// program as written, held for the edit door
    /// ([`Drafts::steps_edit`] loads it). `None` while no profile is
    /// selected, and dropped the moment the selection leaves the node
    /// it was loaded from ([`Drafts::abandon_profile_edit_off`]).
    pub(crate) steps_edit: Option<StepsEdit>,
    /// The pending drafts let go of since the frame last said them
    /// ([`Self::take_dropped`]).
    dropped: Vec<Dropped>,
    /// **The rename field's text, as typed**, and the node it renames:
    /// `Some` once a keystroke has landed, taken when the field
    /// commits. `None` shows the label the node has.
    pub(crate) label_text: Option<(RecipeNodeId, String)>,
    /// **A create form's label, as typed**, by the kind noun the form
    /// creates. A form nobody has typed into has no entry and shows
    /// the proposal ([`crate::nodes::proposed_label`]) for that moment;
    /// the entry is taken when the form commits.
    pub(crate) creation_labels: BTreeMap<&'static str, String>,
}

/// The kind noun of a profile, by the forms that draw one:
/// `node_kind_noun`'s word, held to the node their op mints by
/// `creation_nouns` (`crate::pane::create`).
pub(crate) const PROFILE_NOUN: &str = "Profile";

/// **The text typed over `held`**, where it is not what `held` says
/// already ([`props::echoed`]): the one answer to whether a field's text
/// is anything the document does not have.
fn over<'a>(text: &'a str, held: &str) -> Option<&'a str> {
    (!props::echoed(text, held)).then_some(text)
}

/// **A number field of the placement editor.**
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PlacementField {
    /// The value on a freedom the mates leave.
    Value(pncad::document::Coord<pncad::document::Operand>),
    /// A mate row's offset, by the row's own key
    /// ([`crate::placement::MateRow::key`]), which stays the row's as the
    /// rows before it leave.
    Offset(crate::placement::RowKey),
    /// The offset of a whole mate that says several pairs.
    WholeOffset(pncad::document::ConstraintId),
}

/// **The texts the fields `Of` names refused**, at most one a field,
/// which stands in it until the field takes a value, Escape puts back
/// the one held, or the field goes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Refused<Of>(Vec<(Of, String)>);

impl<Of> Default for Refused<Of> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<Of: PartialEq> Refused<Of> {
    /// The text `of` refused.
    pub(crate) fn text(&self, of: &Of) -> Option<&str> {
        self.0
            .iter()
            .find(|(at, _)| at == of)
            .map(|(_, text)| text.as_str())
    }

    /// `of` refused `text`, which it holds in place of any before.
    pub(crate) fn refuse(&mut self, of: Of, text: String) {
        self.settle(&of);
        self.0.push((of, text));
    }

    /// `of` holds no refused text.
    pub(crate) fn settle(&mut self, of: &Of) {
        self.0.retain(|(at, _)| at != of);
    }

    /// The texts refused by the fields `stands` does not name, let go of.
    fn take_gone(&mut self, stands: impl Fn(&Of) -> bool) -> Vec<(Of, String)> {
        self.0.extract_if(.., |(of, _)| !stands(of)).collect()
    }

    /// No field that `settled` answers for holds one.
    pub(crate) fn settle_where(&mut self, settled: impl Fn(&Of) -> bool) {
        self.0.retain(|(at, _)| !settled(at));
    }

    /// Each field that holds one, and its text.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Of, &str)> {
        self.0.iter().map(|(of, text)| (of, text.as_str()))
    }

    /// Whether no field holds one.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Every text held.
    fn texts(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(_, text)| text.as_str())
    }

    /// What each text's field is of, to be renamed.
    fn fields_mut(&mut self) -> impl Iterator<Item = &mut Of> {
        self.0.iter_mut().map(|(of, _)| of)
    }
}

impl Refused<(RecipeNodeId, SlotId)> {
    /// The texts refused at the steps of the profile `node`.
    pub(crate) fn of_profile(&self, node: RecipeNodeId) -> Refused<SlotId> {
        let of = |(at, slot): &(RecipeNodeId, SlotId)| {
            (*at == node && matches!(slot, SlotId::Profile { .. })).then_some(*slot)
        };
        Refused(
            (self.0.iter())
                .filter_map(|(at, text)| Some((of(at)?, text.clone())))
                .collect(),
        )
    }

    /// [`Self::of_profile`] is `texts` now.
    pub(crate) fn set_of_profile(&mut self, node: RecipeNodeId, texts: Refused<SlotId>) {
        self.settle_where(|(at, slot)| *at == node && matches!(slot, SlotId::Profile { .. }));
        let texts = texts.0.into_iter();
        self.0
            .extend(texts.map(|(slot, text)| ((node, slot), text)));
    }
}

/// **A held loop's own key in the profile editor**, wherever the loops
/// before it go: the committed step it starts with, or its number in the
/// draft ([`StepsEdit::loop_number`]) while the document holds none of
/// it.
pub(crate) type LoopKey = Result<StepId, usize>;

/// **What a form's count is of**: what is counted, and never where its
/// field is drawn, so a text refused at one count is no other's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CountOf {
    /// The pieces a split circle of the profile editor is cut into.
    Pieces {
        /// The profile edited.
        profile: RecipeNodeId,
        /// The loop the split circle is.
        loop_: LoopKey,
    },
    /// The projection tool's instance, of the pattern picked.
    Instance(Option<RecipeNodeId>),
    /// The boolean tool's member, of a family picked.
    Member {
        /// The family.
        family: RecipeNodeId,
        /// Which of the picks reading that family, in pick order.
        among: usize,
    },
    /// The crossing a traced path runs to, of the face traced.
    Crossing(FaceSelection),
}

impl CountOf {
    /// The node whose value or program is counted.
    fn node(&self) -> Option<RecipeNodeId> {
        match self {
            Self::Pieces { profile, .. } => Some(*profile),
            Self::Instance(pattern) => *pattern,
            Self::Member { family, .. } => Some(*family),
            Self::Crossing(face) => Some(face.node),
        }
    }
}

/// **What the placement editor's number fields hold beside its draft**:
/// each field's own refused text, and at most one drag, as the pointer
/// is one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PlacementFields {
    /// The text each field refused.
    pub(crate) refused: Refused<PlacementField>,
    /// The number a field is dragged to, taken by the draft at the
    /// release.
    pub(crate) dragged: Option<(PlacementField, pncad::document::Formula)>,
}

impl PlacementFields {
    /// What is held for a field `keeps` does not name is let go of, its
    /// refused text answered ([`Refused::take_gone`]).
    fn retain(&mut self, keeps: impl Fn(&PlacementField) -> bool) -> Vec<(PlacementField, String)> {
        self.dragged.take_if(|(field, _)| !keeps(field));
        self.refused.take_gone(keeps)
    }
}

/// **A label field's text, as the document's label**: a field that
/// shows nothing ([`Label::is_blank`]) clears (`None`); anything else
/// is held to the label rule.
///
/// # Errors
///
/// [`LabelFault`] for a text the rule refuses.
pub(crate) fn label_typed(text: &str) -> Result<Option<Label>, LabelFault> {
    if Label::is_blank(text) {
        return Ok(None);
    }
    Label::new(text).map(Some)
}

/// **One value per profile panel that draws in the viewport** — the
/// profile-on-a-face form (`create`), which shows the trace its latches
/// read, and the profile editor (`edit`), which shows its draft. What
/// the frame loop takes per panel — the preview, whether the panel
/// drew — is one of these.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ProfileDoors<T> {
    /// The profile-on-a-face form's.
    pub(crate) create: T,
    /// The profile editor's.
    pub(crate) edit: T,
}

impl<T> ProfileDoors<T> {
    /// Borrowed.
    pub(crate) fn as_ref(&self) -> ProfileDoors<&T> {
        ProfileDoors {
            create: &self.create,
            edit: &self.edit,
        }
    }

    /// Both doors' values, create first.
    pub(crate) fn into_array(self) -> [T; 2] {
        [self.create, self.edit]
    }
}

/// What the profile editor would preview: its loops at plain numbers,
/// drawn on the profile's own plane ([`sketch::profile_plane`]).
#[derive(Clone, Debug)]
pub(crate) struct DoorLoops {
    /// What they are read as.
    pub(crate) read: sketch::ReadAs,
    /// The loops, in description order.
    pub(crate) loops: Vec<Vec<Step<f64>>>,
}

impl DoorLoops {
    /// Whether `other` previews the same thing — loops that lower
    /// alike ([`sketch::authors_same_loops`]).
    pub(crate) fn previews_as(&self, other: &Self) -> bool {
        self.read == other.read && sketch::authors_same_loops(&self.loops, &other.loops)
    }
}

/// **A committed profile's or path's program, held as it is written**
/// ([`sketch::steps_of`]) — one
/// [`HeldStep`] per authored step, per loop: each argument the formula
/// it was written as, a literal or the expression that drives it. The
/// profile editor's step list edits it through the kernel's [`Step`]
/// at plain numbers, a view of each held step ([`Self::steps`]) whose
/// edits are written back over the step ([`Self::write_step`]); a
/// step with no such view (one that lowers against the pen) is held,
/// shown and committed as written.
///
/// It keeps the program it was loaded FROM, which is what tells the
/// holder the document has moved under it, and beside every held step
/// the committed step it was loaded as ([`Self::ids`]) — which is what
/// the edit door is told each step IS, so a name on a committed step
/// follows it through the reshaping or is reported stranded.
#[derive(Debug)]
pub(crate) struct StepsEdit {
    /// The profile or path node.
    pub(crate) node: RecipeNodeId,
    /// What its steps are read as: a profile's loops, or a path.
    pub(crate) read: sketch::ReadAs,
    /// The committed program the loops were loaded from, as written
    /// ([`sketch::written_program`]).
    base: ProfileProgram<Formula>,
    /// The loops as the editor holds them, in description order.
    loops: Vec<Vec<HeldStep>>,
    /// Per held loop, per held step: the committed step it was loaded
    /// as, carried through every row edit ([`Self::edit_row`]); `None`
    /// for a row the editor made. The same shape as `loops`, always.
    loaded_as: Vec<Vec<Option<StepId>>>,
    /// Per held loop, the editor's rows in order: one [`Row::Step`] per
    /// held step, and a [`Row::Blank`] where the person added a row and
    /// has not picked its verb. The document never sees a blank row.
    rows: Vec<Vec<Row>>,
    /// Per held loop, its number in this draft ([`Self::loop_number`]).
    numbers: Vec<usize>,
    /// The number the next loop added takes: past every one the draft
    /// has given, so a removed loop's is not given again.
    next_number: usize,
    /// **Where the draft stands with the document** ([`Offer`]).
    offer: Offer,
    /// The blank row the last change added, as `(loop, row)`: what an
    /// undo takes back ([`Self::take_back`]).
    last_blank: Option<(usize, usize)>,
    /// Whether the document last changed by an undo ([`Self::take_blanks`]).
    undone: bool,
    /// The node as the document it was loaded from spoke it, for what
    /// is said when a change waiting on another is dropped.
    said: String,
}

/// **What one row of the profile editor's step list is**: a held step,
/// or a row with no verb yet — added by `+`, "Add step" or a path loop,
/// drawn with nothing in it and left out of the program until its verb
/// is picked. A loop with no steps is loaded as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// The next held step of its loop.
    Step,
    /// A row with no verb yet.
    Blank,
}

/// **What one entry at a held field writes** ([`StepsEdit::write_entry`]):
/// the field's two doors, as the slot row's are.
#[derive(Clone, Debug)]
pub(crate) enum HeldEntry {
    /// Text, for the draft to parse.
    Text(String),
    /// A typed number, as the literal it writes (`props::typed_literal`).
    Literal(Formula),
}

/// **One change to the shape of the profile editor's draft** — what a
/// click asks for, applied after the fields of its frame
/// ([`StepsEdit::apply`]).
#[derive(Clone, Debug)]
pub(crate) enum Change {
    /// A row edit of one loop's step list.
    Row(usize, RowEdit),
    /// A loop removed.
    RemoveLoop(usize),
    /// A loop added, starting as these steps.
    AddLoop {
        /// The loop's steps.
        steps: Vec<Step<f64>>,
        /// What a radius among them reads instead of its number: the
        /// named variable the last circle's radius reads.
        radius: Option<Formula>,
    },
}

/// **Where the profile editor's draft stands with the document** — the
/// live editors' one state machine ([`crate::offer::Offer`]): a change
/// is a [`Change`], and a landed op wrote a program. Each change lands as
/// it is made, so no draft is held for a reason: there is none to hold.
type Offer = crate::offer::Offer<core::convert::Infallible, Change, ProfileProgram<Formula>>;

impl StepsEdit {
    /// The draft of `program`, every step held as written
    /// ([`sketch::held_rows`]) and loaded as itself.
    fn load(
        (node, read): (RecipeNodeId, sketch::ReadAs),
        program: ProfileProgram<Formula>,
        said: String,
    ) -> Self {
        let loops = sketch::held_rows(&program);
        Self {
            node,
            read,
            rows: loops
                .iter()
                .map(|steps| match steps.len() {
                    0 => vec![Row::Blank],
                    held => vec![Row::Step; held],
                })
                .collect(),
            loaded_as: program.kept_in_place(),
            numbers: (0..loops.len()).collect(),
            next_number: loops.len(),
            loops,
            base: program,
            offer: Offer::Quiet,
            last_blank: None,
            undone: false,
            said,
        }
    }

    /// **Undo, taken by the editor**: the blank row its last change
    /// added goes. Every other change is the document's, and the
    /// history's to step. Answers whether it took the undo.
    fn take_back(&mut self) -> bool {
        let Some((loop_, row)) = self.last_blank.take() else {
            return false;
        };
        self.rows[loop_].remove(row);
        true
    }

    /// **The blank rows of `was`, set in this draft of the same profile**
    /// as another op than the editor's own left it: a blank row is the
    /// editor's, and a change to the document does not take it. Each goes
    /// beside the step it stood beside there. Where that step is gone and
    /// another holds its place, it goes beside that one; where none does,
    /// it goes with its step if an undo took the step ([`Self::undone`]),
    /// and after the step before it otherwise.
    fn take_blanks(&mut self, was: &Self) {
        let ids = &self.base.ids;
        let at = |id: StepId| {
            (ids.iter().enumerate())
                .find_map(|(loop_, steps)| Some((loop_, steps.iter().position(|it| *it == id)?)))
        };
        let held = |id: &StepId| was.loaded_as.iter().flatten().any(|it| *it == Some(*id));
        let mut beside: Vec<(usize, usize, bool)> = Vec::new();
        for (own, (steps, rows)) in was.loaded_as.iter().zip(&was.rows).enumerate() {
            let stands: Vec<Option<(usize, usize)>> =
                steps.iter().map(|id| id.and_then(at)).collect();
            let home =
                (stands.iter().flatten().next().map(|(loop_, _)| *loop_))
                    .or((was.rows.len() == ids.len()).then_some(own));
            for (row, _) in (rows.iter().enumerate()).filter(|(_, row)| **row == Row::Blank) {
                let before = steps_before(rows, row);
                let after = before > 0;
                let Some(step) = before.checked_sub(1).or((!steps.is_empty()).then_some(0)) else {
                    continue;
                };
                let place = stands[step].or_else(|| {
                    let kept = (0..step).rev().find(|&each| stands[each].is_some());
                    let (loop_, since) = match kept.and_then(|each| Some((each, stands[each]?))) {
                        Some((each, (loop_, place))) => (loop_, place + step - each),
                        None => (home?, step),
                    };
                    if ids[loop_].get(since).is_some_and(|id| !held(id)) {
                        return Some((loop_, since));
                    }
                    if was.undone { None } else { stands[kept?] }
                });
                beside.extend(place.map(|(loop_, step)| (loop_, step, after)));
            }
        }
        for (loop_, step, after) in beside {
            let rows = &mut self.rows[loop_];
            let of_step = (rows.iter().enumerate())
                .filter(|(_, row)| **row == Row::Step)
                .nth(step)
                .map(|(row, _)| row);
            let Some(mut row) = of_step else { continue };
            if after {
                row += 1;
                while rows.get(row) == Some(&Row::Blank) {
                    row += 1;
                }
            }
            rows.insert(row, Row::Blank);
        }
    }

    /// **The draft over `now`, the program its own op wrote**: it keeps
    /// its blank rows and its loops' numbers, so the rows and the loops
    /// on screen are the ones that were there. `None` over any other
    /// program.
    fn resume(&self, now: &ProfileProgram<Formula>) -> Option<Self> {
        let Offer::Landed { written, .. } = &self.offer else {
            return None;
        };
        if written != now {
            return None;
        }
        let mut loaded = Self::load((self.node, self.read), now.clone(), self.said.clone());
        let fits = loaded.loops.len() == self.rows.len()
            && loaded.loops.iter().zip(&self.rows).all(|(steps, rows)| {
                rows.iter().filter(|row| **row == Row::Step).count() == steps.len()
            });
        if fits {
            loaded.rows.clone_from(&self.rows);
            loaded.numbers.clone_from(&self.numbers);
            loaded.next_number = self.next_number;
        }
        Some(loaded)
    }

    /// Whether a row has no verb yet.
    fn has_blank(&self) -> bool {
        self.rows.iter().flatten().any(|row| *row == Row::Blank)
    }

    /// **Held loop `loop_`'s number in this draft**: given when it is
    /// loaded or added, and its own wherever the loops before it go.
    pub(crate) fn loop_number(&self, loop_: usize) -> usize {
        self.numbers[loop_]
    }

    /// **Held loop `loop_`'s own key** ([`LoopKey`]).
    pub(crate) fn loop_key(&self, loop_: usize) -> LoopKey {
        let loaded = self.loaded_as[loop_].iter().flatten().next();
        loaded.copied().ok_or(self.loop_number(loop_))
    }

    /// Whether a held loop of the key `key` is a split circle, whose
    /// count its row draws.
    fn splits(&self, key: LoopKey) -> bool {
        (0..self.loops.len()).any(|loop_| {
            self.loop_key(loop_) == key
                && matches!(&self.loops[loop_][..], [step] if step.verb() == Some(Verb::CircleSplit))
        })
    }

    /// Held loop `loop_`'s rows, in order.
    pub(crate) fn rows(&self, loop_: usize) -> &[Row] {
        &self.rows[loop_]
    }

    /// **The base's step `id`**: where it stands, as `(loop, step)`,
    /// and how it is written.
    fn base_step(&self, id: StepId) -> Option<((u32, u32), HeldStep)> {
        self.base.ids.iter().enumerate().find_map(|(loop_, ids)| {
            let step = ids.iter().position(|each| *each == id)?;
            let held = HeldStep::rows(self.base.loops.get(loop_)?)
                .into_iter()
                .nth(step)?;
            Some(((program_index(loop_), program_index(step)), held))
        })
    }

    /// **Where each row of held loop `loop_` was loaded from** — the
    /// committed `(loop, step)` of the step it was loaded as, `None`
    /// for a row the editor made. The one answer to "which committed
    /// step is this row" for everything a row reads of its committed
    /// step: a driven argument's reading, the unit its slot is written
    /// in, its slot's doors, the expressions a re-moded arc drops.
    pub(crate) fn loaded_at(&self, loop_: usize) -> Vec<Option<(u32, u32)>> {
        self.loaded_as[loop_]
            .iter()
            .map(|id| Some(self.base_step((*id)?)?.0))
            .collect()
    }

    /// **The document re-wrote the base and moved no value** — `now`
    /// is the base by value, its units (say) picked again at a slot's
    /// door. The draft rebases onto it: every row loaded as a committed
    /// step is [`HeldStep::rebased`] over that step as it was and as it
    /// now is, so an unmoved argument is written as the document now
    /// writes it and a moved literal lands in the unit its field now
    /// shows.
    fn rewritten(&mut self, now: ProfileProgram<Formula>) {
        let now_rows = sketch::held_rows(&now);
        for (steps, loaded_as) in self.loops.iter_mut().zip(&self.loaded_as) {
            for (held, id) in steps.iter_mut().zip(loaded_as) {
                let Some(id) = *id else {
                    continue;
                };
                let was = self.base.ids.iter().enumerate().find_map(|(loop_, ids)| {
                    let step = ids.iter().position(|each| *each == id)?;
                    Some((loop_, step))
                });
                let Some((loop_, step)) = was else {
                    continue;
                };
                let (Some(was), Some(now)) = (
                    HeldStep::rows(&self.base.loops[loop_])
                        .into_iter()
                        .nth(step),
                    now_rows.get(loop_).and_then(|rows| rows.get(step)),
                ) else {
                    continue;
                };
                *held = held.rebased(&was, now);
            }
        }
        self.base = now;
    }

    /// The held loops, in description order.
    pub(crate) fn loops(&self) -> &[Vec<HeldStep>] {
        &self.loops
    }

    /// **Argument `arg` of held row `row` of loop `loop_` as the person
    /// reads it**: the slot it takes where it is drawn, the rows as the
    /// editor shows them — what a sentence about it names.
    pub(crate) fn held_slot((loop_, row): (usize, usize), arg: StepArg) -> SlotId {
        SlotId::Profile {
            loop_: program_index(loop_),
            step: program_index(row),
            arg,
        }
    }

    /// **Argument `arg` of held row `row` of loop `loop_` as a slot's
    /// row** ([`props::formula_row`]): the formula the draft holds,
    /// its names read by id and read under `landed`'s variables, at
    /// [`Self::held_slot`]. What its
    /// field shows, and what a driven argument reads, so the number
    /// beside an expression moves when what it reads moves (a variable
    /// set, dragged, undone) — an expression typed into the draft as
    /// much as one the document holds. `None` where the step has no
    /// such role.
    pub(crate) fn held_row(
        &self,
        landed: &Doc<ProfileProgram>,
        (loop_, row): (usize, usize),
        arg: StepArg,
    ) -> Option<SlotRow> {
        let (_, formula) = self
            .loops
            .get(loop_)?
            .get(row)?
            .args()
            .into_iter()
            .find(|(each, _)| *each == arg)?;
        let (slot, dimension) = (Self::held_slot((loop_, row), arg), arg.dimension());
        // A name typed into the draft is read as the variable `landed`
        // names so; one it does not hold reads nothing, and says why.
        Some(match landed.resolve(&formula) {
            Ok(read) => props::formula_row(landed, (slot, dimension), slot.label(self.read), &read),
            Err(fault) => props::SlotRow {
                value: Err(props::SlotFault::Unresolved(fault)),
                ..props::formula_row(landed, (slot, dimension), slot.label(self.read), &formula)
            },
        })
    }

    /// **What argument `arg` of held row `row` of loop `loop_` reads
    /// on `landed`**: its formula's one value ([`Self::held_row`]);
    /// `None` for one that reads no one value.
    fn reading(
        &self,
        landed: &Doc<ProfileProgram>,
        at: (usize, usize),
        arg: StepArg,
    ) -> Option<f64> {
        let row = self.held_row(landed, at, arg)?;
        row.value.ok()?.one().map(|value| value.as_f64())
    }

    /// **The held loops at plain numbers**, row by row, as `landed`
    /// reads them ([`HeldStep::step`]): what the step list's fields
    /// draw. A row with no view — one that lowers against the pen, or
    /// whose expression reads no one value — answers why.
    pub(crate) fn steps(
        &self,
        landed: &Doc<ProfileProgram>,
        tol: Tol,
    ) -> Vec<Vec<Result<Step<f64>, HeldStepFault>>> {
        self.loops
            .iter()
            .enumerate()
            .map(|(loop_, steps)| {
                steps
                    .iter()
                    .enumerate()
                    .map(|(row, held)| {
                        held.step(&|arg| self.reading(landed, (loop_, row), arg), tol)
                    })
                    .collect()
            })
            .collect()
    }

    /// **`step` written over held row `row` of loop `loop_`**
    /// ([`HeldStep::written`]) — what its fields write back: every
    /// argument the view did not move keeps the formula it is written
    /// as, and so does every driven one; a moved literal is written in
    /// the unit `noted` names for its committed slot, else in
    /// `notation`.
    ///
    /// # Errors
    ///
    /// [`sketch::path_program`]'s: a non-finite field.
    pub(crate) fn write_step(
        &mut self,
        (loop_, row): (usize, usize),
        step: Step<f64>,
        notation: Notation,
        noted: &dyn Fn(SlotId) -> Option<UnitDef>,
    ) -> Result<(), RecordedProgramError> {
        let kept = self.loaded_at(loop_).get(row).copied().flatten();
        let written = self.loops[loop_][row].written(step, notation, &|arg| {
            let (loop_, step) = kept?;
            noted(SlotId::Profile { loop_, step, arg })
        })?;
        self.loops[loop_][row] = written;
        self.last_blank = None;
        Ok(())
    }

    /// **`text` as argument `arg` of held row `at` would hold it**:
    /// parsed against `doc`'s variables by the slot door's own parse
    /// ([`crate::session::parse_text`]) and admitted at the argument's
    /// slot by the edit door's own rule ([`slot_admits`]), so a text
    /// refused here is refused in the words the commit would use.
    ///
    /// # Errors
    ///
    /// The parse's [`Refusal`]; [`Refusal::Edit`] for a formula of
    /// another dimension than the argument's.
    pub(crate) fn judge_text(
        (read, at): (sketch::ReadAs, (usize, usize)),
        arg: StepArg,
        text: &str,
        doc: &Doc<ProfileProgram>,
    ) -> Result<Formula, Refusal> {
        let formula = crate::session::parse_text(doc, text)?;
        Self::admit((read, at), arg, &formula)?;
        // As the door writes it: a lone `0` at the slot's dimension.
        Ok(if formula.is_zero() {
            Formula::zero(arg.dimension())
        } else {
            formula
        })
    }

    /// Whether argument `arg` of held row `at` takes `formula`: the
    /// edit door's own rule ([`slot_admits`]), in its words.
    fn admit(
        (read, at): (sketch::ReadAs, (usize, usize)),
        arg: StepArg,
        formula: &Formula,
    ) -> Result<(), Refusal> {
        admit(Self::held_slot(at, arg), read, formula)
    }

    /// **What a held field's entry writes into argument `arg` of held
    /// row `at`** — a text, judged ([`Self::judge_text`]) and written as
    /// the formula it reads, or a number, as the literal it types
    /// (`props::typed_literal`) — over whatever the argument held, a
    /// literal or an expression alike, committed with the rest of the
    /// program. A refusal changes nothing the draft holds.
    ///
    /// # Errors
    ///
    /// [`Self::judge_text`]'s, and [`Refusal::NoSuchSlot`] where the
    /// row no longer has that role (a row edit landed between the
    /// field's frame and this one): the entry is dropped and said.
    pub(crate) fn write_entry(
        &mut self,
        (loop_, row): (usize, usize),
        arg: StepArg,
        entry: &HeldEntry,
        doc: &Doc<ProfileProgram>,
    ) -> Result<(), Refusal> {
        let formula = match entry {
            HeldEntry::Text(text) => Self::judge_text((self.read, (loop_, row)), arg, text, doc)?,
            HeldEntry::Literal(formula) => {
                Self::admit((self.read, (loop_, row)), arg, formula)?;
                formula.clone()
            }
        };
        let written = self
            .loops
            .get(loop_)
            .and_then(|steps| steps.get(row))
            .and_then(|held| held.with_arg(arg, formula))
            .ok_or_else(|| Refusal::NoSuchSlot {
                node: doc.spoken(self.node),
                called: Self::held_slot((loop_, row), arg).label(self.read),
            })?;
        self.loops[loop_][row] = written;
        self.last_blank = None;
        Ok(())
    }

    /// **The unit the author writes `arg`'s quantity in**: the unit
    /// most of the profile's arguments of that quantity read in
    /// ([`props::rendering_unit`], the one choice every reader makes),
    /// the working `notation`'s on a tie or where none has the
    /// quantity. A literal zero does not count. A profile whose numbers were typed in `mm` under a
    /// notation of `m` takes a new loop's numbers in `mm` too, so one
    /// loop does not read `0.015` beside `5`; one hole typed in `in`
    /// does not turn the rest's `mm`. A row made in a field is written
    /// in the notation the field showed it in, and does not read this.
    pub(crate) fn authored_unit(&self, arg: StepArg, notation: Notation) -> Option<UnitDef> {
        sketch::authored_unit(self.loops.iter().flatten(), arg, notation)
    }

    /// **`notation`, in the units the author writes in**
    /// ([`Self::authored_unit`]).
    pub(crate) fn authored_notation(&self, notation: Notation) -> Notation {
        let unit = |arg| self.authored_unit(arg, notation);
        Notation {
            length: (unit(StepArg::TargetX).and_then(UnitDef::as_length))
                .unwrap_or(notation.length),
            angle: (unit(StepArg::AngleVal).and_then(UnitDef::as_angle)).unwrap_or(notation.angle),
        }
    }

    /// Apply a row edit to held loop `loop_`, and to what each of its
    /// rows was loaded as; a row it makes is written in `notation`, but one
    /// added with its step already made, which no field has shown, is
    /// written in the author's units ([`Self::authored_unit`]).
    ///
    /// The edit names rows as the editor draws them, blank rows
    /// included ([`Self::rows`]). A blank row is the editor's alone:
    /// adding, moving or removing one changes no held step, and
    /// replacing one inserts its step where the row stands. A step that
    /// replaces another is written over it ([`HeldStep::written`]), so
    /// what both verbs have keeps its formula: its unit, or the variable
    /// it reads.
    ///
    /// # Errors
    ///
    /// [`HeldStep::fresh`]'s, for the step a row is made of; the draft
    /// is then as it was.
    pub(crate) fn edit_row(
        &mut self,
        loop_: usize,
        edit: RowEdit,
        notation: Notation,
    ) -> Result<(), RecordedProgramError> {
        let authored = |step: &Step<f64>| {
            HeldStep::fresh(*step, notation, &|arg| self.authored_unit(arg, notation))
        };
        let made = match &edit {
            RowEdit::Replace { index, step }
                if self.rows[loop_].get(*index) == Some(&Row::Step) =>
            {
                let was = &self.loops[loop_][steps_before(&self.rows[loop_], *index)];
                vec![was.written(*step, notation, &|_| None)?]
            }
            RowEdit::Replace { step, .. } => vec![HeldStep::fresh(*step, notation, &|_| None)?],
            RowEdit::Insert { step, .. } => vec![authored(step)?],
            RowEdit::Append(steps) => steps.iter().map(authored).collect::<Result<_, _>>()?,
            RowEdit::Remove(_) | RowEdit::Move(..) | RowEdit::Clear | RowEdit::Blank(_) => {
                Vec::new()
            }
        };
        let rows = &mut self.rows[loop_];
        let blank = |rows: &[Row], row: usize| rows.get(row) == Some(&Row::Blank);
        let step_of = |rows: &[Row], row: usize| steps_before(rows, row);
        let edit = match edit {
            RowEdit::Blank(at) => {
                rows.insert(at, Row::Blank);
                return Ok(());
            }
            RowEdit::Remove(index) if blank(rows, index) => {
                rows.remove(index);
                return Ok(());
            }
            RowEdit::Replace { index, step } if blank(rows, index) => {
                let at = step_of(rows, index);
                rows[index] = Row::Step;
                RowEdit::Insert { at, step }
            }
            RowEdit::Replace { index, step } => RowEdit::Replace {
                index: step_of(rows, index),
                step,
            },
            RowEdit::Remove(index) => {
                let at = step_of(rows, index);
                rows.remove(index);
                RowEdit::Remove(at)
            }
            RowEdit::Insert { at, step } => {
                let step_at = step_of(rows, at);
                rows.insert(at, Row::Step);
                RowEdit::Insert { at: step_at, step }
            }
            RowEdit::Append(steps) => {
                rows.extend(steps.iter().map(|_| Row::Step));
                RowEdit::Append(steps)
            }
            RowEdit::Move(from, to) if blank(rows, from) => {
                let moved = rows.remove(from);
                rows.insert(to, moved);
                return Ok(());
            }
            RowEdit::Move(from, to) => {
                let from_step = step_of(rows, from);
                let moved = rows.remove(from);
                rows.insert(to, moved);
                RowEdit::Move(from_step, step_of(rows, to))
            }
            RowEdit::Clear => {
                rows.clear();
                RowEdit::Clear
            }
        };
        edit.shape(&mut self.loaded_as[loop_], |_| None);
        let mut made = made.into_iter();
        edit.shape(&mut self.loops[loop_], |_| {
            made.next()
                .unwrap_or_else(|| unreachable!("a row edit that makes a row carries its step"))
        });
        Ok(())
    }

    /// Append a loop of `steps`, every one a row the editor made,
    /// written in the author's unit ([`Self::authored_unit`]), else in
    /// `notation` — or, for no steps, a loop of one blank row, which
    /// the person starts by picking its verb. A radius among `steps`
    /// is written as `radius` where that is given.
    ///
    /// # Errors
    ///
    /// [`HeldStep::fresh`]'s.
    pub(crate) fn add_loop(
        &mut self,
        steps: Vec<Step<f64>>,
        radius: Option<Formula>,
        notation: Notation,
    ) -> Result<(), RecordedProgramError> {
        let held = steps
            .into_iter()
            .map(|step| -> Result<HeldStep, RecordedProgramError> {
                let fresh =
                    HeldStep::fresh(step, notation, &|arg| self.authored_unit(arg, notation))?;
                Ok(radius
                    .clone()
                    .and_then(|radius| fresh.with_arg(StepArg::Radius, radius))
                    .unwrap_or(fresh))
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.rows.push(if held.is_empty() {
            vec![Row::Blank]
        } else {
            vec![Row::Step; held.len()]
        });
        self.loaded_as.push(vec![None; held.len()]);
        self.loops.push(held);
        self.numbers.push(self.next_number);
        self.next_number += 1;
        Ok(())
    }

    /// Drop held loop `loop_` and what its rows were loaded as: its
    /// committed steps are then steps the program does not keep, and
    /// every other loop's rows keep the ids they hold.
    pub(crate) fn remove_loop(&mut self, loop_: usize) {
        self.rows.remove(loop_);
        self.loaded_as.remove(loop_);
        self.loops.remove(loop_);
        self.numbers.remove(loop_);
    }

    /// **Which committed step each held step is** — `SetProgram`'s
    /// `ids`: per loop, per step, the id it was loaded as while it
    /// still draws that step's pieces ([`HeldStep::draws_as`]), else
    /// `None`, so a kept id never hands a name a piece of another role.
    pub(crate) fn ids(&self) -> Vec<Vec<Option<StepId>>> {
        self.loops
            .iter()
            .zip(&self.loaded_as)
            .map(|(steps, loaded_as)| {
                steps
                    .iter()
                    .zip(loaded_as)
                    .map(|(step, id)| {
                        let id = (*id)?;
                        let (_, was) = self.base_step(id)?;
                        was.draws_as(step).then_some(id)
                    })
                    .collect()
            })
            .collect()
    }

    /// **The held loops as the preview takes them**, at plain
    /// numbers as `landed` reads them ([`Self::steps`]) — `None` where
    /// a row has no such view: a step that lowers against the pen,
    /// which only an evaluation draws, or an expression that reads no
    /// one value.
    pub(crate) fn shapes(
        &self,
        landed: &Doc<ProfileProgram>,
        tol: Tol,
    ) -> Option<Vec<Vec<Step<f64>>>> {
        self.steps(landed, tol)
            .into_iter()
            .map(|steps| steps.into_iter().collect::<Result<Vec<_>, _>>().ok())
            .collect()
    }

    /// **Whether a held step lowers against the pen**
    /// ([`HeldStep::runs_from_the_pen`]), so that only an evaluation
    /// draws the held program.
    pub(crate) fn runs_from_the_pen(&self) -> bool {
        self.loops.iter().flatten().any(HeldStep::runs_from_the_pen)
    }

    /// **The held program** — what `SessionOp::EditSteps` carries:
    /// each loop's steps as written ([`HeldStep::program`]).
    ///
    /// # Errors
    ///
    /// [`HeldStep::program`]'s: a carrier among other steps.
    pub(crate) fn programs(&self) -> Result<Vec<LoopEntry<Formula>>, RecordedProgramError> {
        self.loops
            .iter()
            .map(|steps| HeldStep::program(steps))
            .collect()
    }

    /// **Whether the held state differs from the committed program at
    /// all**: it edits it, or it cannot be read as it. The first is
    /// the held program, every step kept where it was loaded, not
    /// being the committed one (by value, blind to notation — the
    /// door's own no-op); the second is a held state that does not
    /// lower, and applying it writes nothing — it is how its refusal
    /// is said.
    pub(crate) fn differs_from_base(&self) -> bool {
        let untouched = self
            .programs()
            .is_ok_and(|loops| sketch::is_committed(&self.base, &loops, &self.ids()));
        !untouched
    }

    /// Put the loops back to the program they were loaded from: a change
    /// the document refused is not held.
    fn revert(&mut self) {
        *self = Self::load((self.node, self.read), self.base.clone(), self.said.clone());
    }

    /// **Whether letting go of the draft loses a change**: one not yet
    /// offered, or one waiting on another to land. A change landing
    /// lands whatever is open.
    fn holds_changes(&self) -> bool {
        match &self.offer {
            Offer::Landing { deferred, .. } => !deferred.is_empty(),
            _ => self.offer.holds_changes(self.differs_from_base()),
        }
    }

    /// **A change was made to the draft**: it waits to be offered.
    pub(crate) fn changed(&mut self) {
        self.offer.changed();
    }

    /// `change`, made to the draft in the editor's `notation`.
    ///
    /// # Errors
    ///
    /// A row or loop that does not lower.
    pub(crate) fn apply(
        &mut self,
        change: Change,
        notation: Notation,
    ) -> Result<(), RecordedProgramError> {
        let blank = match &change {
            Change::Row(loop_, RowEdit::Blank(row)) => Some((*loop_, *row)),
            _ => None,
        };
        self.last_blank = None;
        match change {
            Change::Row(loop_, row) => self.edit_row(loop_, row, notation),
            Change::RemoveLoop(loop_) => {
                self.remove_loop(loop_);
                Ok(())
            }
            Change::AddLoop { steps, radius } => self.add_loop(steps, radius, notation),
        }?;
        self.last_blank = blank;
        Ok(())
    }

    /// **`change` waits on the op this frame's offer formed**, to be
    /// made over the program it lands ([`Self::take_deferred`]).
    ///
    /// Answers `change` back when no op is landing for it to wait on:
    /// it is the caller's to make now.
    #[must_use = "a change no op waits for is the caller's to make"]
    pub(crate) fn defer(&mut self, change: Change) -> Option<Change> {
        self.offer.defer(change)
    }

    /// The changes that waited on an op which has landed, to be made
    /// now over the program it wrote; taken.
    pub(crate) fn take_deferred(&mut self) -> Vec<Change> {
        self.offer.take_deferred()
    }

    /// **Whether a change offered now would be settled** — moved since
    /// the last offer, and with no drag still moving a number
    /// (`dragging`): a drag lands once, at its release.
    #[must_use]
    pub(crate) fn settles(&self, dragging: bool) -> bool {
        self.offer.unsettled() && !dragging
    }

    /// **Offer the draft to the document**, once it [`Self::settles`]:
    /// the one op that lands the whole of it, which the draft then waits
    /// on ([`Drafts::landed`]), or nothing where it holds nothing the
    /// document does not.
    ///
    /// # Errors
    ///
    /// The held steps are not a program's shape (a complete-loop step
    /// among others, which the verb menu greys): the draft goes back to
    /// the document's program.
    pub(crate) fn offer(
        &mut self,
        dragging: bool,
    ) -> Result<Option<SessionOp>, RecordedProgramError> {
        if !self.settles(dragging) {
            return Ok(None);
        }
        self.offer = Offer::Quiet;
        if !self.differs_from_base() {
            return Ok(None);
        }
        let loops = match self.programs() {
            Ok(loops) => loops,
            Err(error) => {
                self.revert();
                return Err(error);
            }
        };
        let op = SessionOp::EditSteps {
            node: self.node,
            base: self.base.clone(),
            loops,
            ids: self.ids(),
        };
        self.offer = Offer::Landing {
            op: Box::new(op.clone()),
            deferred: Vec::new(),
        };
        Ok(Some(op))
    }
}

// Panicking is a test's failure mechanism (workspace lint note).
#[cfg(test)]
#[allow(clippy::panic)]
impl StepsEdit {
    /// The committed program the loops were loaded from — what
    /// `SessionOp::EditSteps` carries so the door can refuse numbers
    /// loaded from a program the document no longer holds.
    pub(crate) fn base(&self) -> &ProfileProgram<Formula> {
        &self.base
    }
    /// Held row `at` at plain numbers, as `landed` reads it: what the
    /// row's fields show.
    pub(crate) fn step_at(
        &self,
        landed: &Doc<ProfileProgram>,
        (loop_, row): (usize, usize),
    ) -> Step<f64> {
        self.steps(landed, Tol::witness())[loop_][row]
            .clone()
            .unwrap_or_else(|fault| panic!("row {row} of loop {loop_} has no view: {fault:?}"))
    }

    /// `step` written over held row `at` as its fields write it back:
    /// a moved argument of a kept step in its slot's unit on `landed`,
    /// every other in the canonical notation.
    pub(crate) fn set_step(
        &mut self,
        landed: &Doc<ProfileProgram>,
        at: (usize, usize),
        step: Step<f64>,
    ) {
        let rows = props::slot_rows(landed, self.node);
        let noted = |slot: SlotId| rows.iter().find(|row| row.slot == slot)?.unit;
        self.write_step(at, step, Notation::CANONICAL, &noted)
            .unwrap_or_else(|error| panic!("{error}"));
    }
}

/// The step of the profile `node` that `slot` is an argument of.
fn step_of(doc: &Doc<ProfileProgram>, node: RecipeNodeId, slot: SlotId) -> Option<StepId> {
    let (Some((_, program)), SlotId::Profile { loop_, step, .. }) =
        (sketch::steps_of(doc, node), slot)
    else {
        return None;
    };
    let steps = program.ids.get(usize::try_from(loop_).ok()?)?;
    steps.get(usize::try_from(step).ok()?).copied()
}

/// `slot`, an argument of a step of the profile `node`, at the place
/// where `doc` holds `step`; `None` where it does not, or where the step
/// has no such argument.
fn slot_of_step(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    step: StepId,
    slot: SlotId,
) -> Option<SlotId> {
    let (Some((_, program)), SlotId::Profile { arg, .. }) = (sketch::steps_of(doc, node), slot)
    else {
        return None;
    };
    let at = (program.ids.iter().enumerate())
        .find_map(|(loop_, steps)| Some((loop_, steps.iter().position(|each| *each == step)?)))?;
    let now = StepsEdit::held_slot(at, arg);
    doc.slot(node, now).map(|_| now)
}

/// A position in a profile program as the slot vocabulary spells it.
fn program_index(i: usize) -> u32 {
    let Ok(narrowed) = u32::try_from(i) else {
        unreachable!(
            "position {i}: a profile program is addressed by `SlotId`'s u32 positions, and a held \
             program is one loaded from the document and edited a row per click"
        )
    };
    narrowed
}

/// **A change to the SHAPE of one step list** — what a step row's
/// glyph controls, its verb picker and the list's own controls ask
/// for, applied once the list has been drawn (a list cannot be
/// reshaped while its rows are being iterated).
#[derive(Clone, Debug)]
pub(crate) enum RowEdit {
    /// Row `index` becomes `step`: a fresh step of the verb the row's
    /// picker chose, written over the step it replaces.
    Replace {
        /// The row.
        index: usize,
        /// The fresh step.
        step: Step<f64>,
    },
    /// Row `index` goes.
    Remove(usize),
    /// `step` is inserted at `at`.
    Insert {
        /// Where it lands.
        at: usize,
        /// The fresh step.
        step: Step<f64>,
    },
    /// The row at the first index is taken out and put back so that it
    /// stands at the second: a step dragged to another place.
    Move(usize, usize),
    /// These steps go in after the last row, as one change: a gesture that
    /// writes more than one.
    Append(Vec<Step<f64>>),
    /// Every row goes.
    Clear,
    /// A row with no verb yet goes in at `at` ([`Row::Blank`]).
    Blank(usize),
}

impl RowEdit {
    /// The edit made to a list of one entry per row, where a replaced
    /// or inserted row holds `fresh` of its step.
    fn shape<T>(&self, rows: &mut Vec<T>, mut fresh: impl FnMut(&Step<f64>) -> T) {
        match self {
            Self::Replace { index, step } => rows[*index] = fresh(step),
            Self::Remove(index) => {
                rows.remove(*index);
            }
            Self::Insert { at, step } => rows.insert(*at, fresh(step)),
            Self::Append(steps) => rows.extend(steps.iter().map(fresh)),
            Self::Move(from, to) => {
                let moved = rows.remove(*from);
                rows.insert(*to, moved);
            }
            Self::Clear => rows.clear(),
            // A blank row is no held step's.
            Self::Blank(_) => {}
        }
    }
}

/// **Which held step row `row` of `rows` is, or would be**: the steps
/// the rows before it hold — a blank row holds none.
pub(crate) fn steps_before(rows: &[Row], row: usize) -> usize {
    rows[..row]
        .iter()
        .filter(|each| **each == Row::Step)
        .count()
}

/// **The naming field**: the slot it is drawn under, the variable it
/// was opened for, and the text in it — empty when it opens, since
/// nothing proposes a name (Ev, PR 4247), and stored in the document
/// only when the person commits it (VR2).
///
/// **It names the variable it was opened for, never the slot's reader
/// at commit.** The field stands only while that variable is still
/// unnamed and still the one it was opened for: the slot's own, or the
/// unnamed variable on offer there (`share`). An accepted offer, a
/// retype or an undo closes it, so a name typed for one variable can
/// never land on another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NameDraft {
    /// The node whose row the field is drawn under.
    pub(crate) node: RecipeNodeId,
    /// The slot of that row.
    pub(crate) slot: SlotId,
    /// The variable the field was opened for, and the one it names.
    pub(crate) var: VarId,
    /// Whether the field was opened by accepting an offer of an unnamed
    /// variable: its commit names the variable and makes the slot read
    /// it, as one step, since a variable two slots share has a name
    /// (VR2).
    pub(crate) share: bool,
    /// The text in the field.
    pub(crate) text: String,
}

/// **The selected variable's rename field**: the variable, the name
/// the document gave it when the text was seeded from it, and the text.
///
/// The text is the document's name until the person types; a rename
/// the door refuses leaves the document's name where it was, so the
/// text stays to amend. Any other change of the name (a rename that
/// landed, an undo) reseeds it from the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RenameDraft {
    /// The variable the field renames.
    pub(crate) var: VarId,
    /// The document's name for it when the text was seeded.
    pub(crate) seeded: Option<VarName>,
    /// The text in the field.
    pub(crate) text: String,
}

/// **What each field that can hold text not entered is of**, as the
/// document spoke it ([`Drafts::typed_for`]), `None` where it holds none.
#[derive(Debug)]
pub(crate) struct TypedFor {
    /// The value field holding refused text.
    refused: Vec<RefusedFor>,
    /// The variable whose row holds refused text.
    variables: Vec<((VarId, Option<ThreadLength>), String)>,
    /// The placement the editor is on, whose fields hold refused text.
    placed: Option<(RecipeNodeId, String)>,
    /// The node each count holding refused text is of.
    counts: Vec<(RecipeNodeId, String)>,
    /// The naming field.
    name: Option<String>,
    /// The variable's rename field.
    rename: Option<String>,
    /// The node's label field.
    label: Option<String>,
}

/// **What a value field holding refused text is of** ([`TypedFor`]).
#[derive(Debug)]
struct RefusedFor {
    of: (RecipeNodeId, SlotId),
    /// The node, spoken.
    said: String,
    text: String,
    /// The profile step it is an argument of, where it is one's: what
    /// the text goes with, wherever that step's place is after a change.
    step: Option<StepId>,
}

/// **Which variable's row to bring into view and focus**
/// ([`Drafts::variable_focus`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum VariableFocus {
    /// A variable the document holds: an `edit <var>` door's.
    Var(VarId),
    /// The variable the add-variable form declared, by the name it was
    /// declared under: the declaration's id is the document's to mint.
    Declared(VarName),
}

impl Default for Drafts {
    /// The creation forms' sensible defaults (the GAUTH-1 spec): a
    /// 10 mm circle or rectangle, a split plane and a pattern axis
    /// through the origin along +z.
    /// Everything else starts empty.
    fn default() -> Self {
        Self {
            delta_text: None,
            values: Refused::default(),
            name_draft: None,
            rename_draft: None,
            new_variable_name: String::new(),
            new_variable_open: false,
            new_variable_dimension: None,
            variable_focus: None,
            slot_focus: None,
            step_focus: None,
            show_steps_said: false,
            step_lit: None,
            new_variable_offer: None,
            reentry: None,
            variable_text: Refused::default(),
            new_size_open: false,
            new_size_name: String::new(),
            new_size_row: None,
            placement_fields: PlacementFields::default(),
            counts: Refused::default(),
            placement_value_door: None,
            new_doc_name: None,
            trace_gesture: sketch::TraceGesture::default(),
            trace_shown: None,
            pattern_kind: PatternLayoutChoice::Linear,
            pattern_output: PatternOutputChoice::Instances,
            // The FIRST instance, which is the copy rather than the
            // original: a projection of instance 0 is the master where
            // it already stands, so the index a person opening this
            // form wants is the one that selects something new.
            part_instance: 1,
            blend_kind: BlendKindChoice::Fillet,
            assertion_measure: AssertionMeasure::default(),
            steps_edit: None,
            dropped: Vec::new(),
            label_text: None,
            creation_labels: BTreeMap::new(),
        }
    }
}

/// **The value a creation inserted at a default the person is meant to
/// type over**: the size its click could not know, whose field takes the
/// keyboard once ([`Drafts::creation_landed`]) whether or not the node
/// built. `None` for a node that carries no such value, and for a
/// placement, whose rows are a pattern's formulas in its index
/// (`scalar(k) * 80 mm`) or the placement editor's: a number typed over
/// the formula would put every copy in one place.
///
/// Exhaustive, so a new node kind says which it is.
fn typed_over(node: &Node<ProfileProgram>) -> Option<SlotId> {
    match node {
        Node::Extrude { .. } => Some(SlotId::Distance),
        Node::Revolve { .. } => Some(SlotId::RevolveAngle),
        Node::Tube { .. } | Node::HollowTube { .. } => Some(SlotId::TubeMajorRadius),
        Node::Fillet { .. } => Some(SlotId::Radius),
        Node::Chamfer { .. } => Some(SlotId::ChamferDistance),
        Node::Shell { .. } => Some(SlotId::ShellThickness),
        Node::Draft { .. } => Some(SlotId::DraftAngle),
        Node::Sweep { motion, .. } => Some(match motion {
            SweepMotion::Path { .. } => SlotId::Heading,
            SweepMotion::Screw { .. } => SlotId::Climb,
        }),
        // The second section's height, the first of the loft's rows; the
        // low bound of a clearance, or the one it has.
        Node::Loft { .. } | Node::Assertion(_) => node.own_slots().first().copied(),
        Node::Place { .. }
        | Node::InstantiatePart { .. }
        | Node::Datum { .. }
        | Node::Profile(_)
        | Node::Path(_)
        | Node::World
        | Node::Space
        | Node::Split { .. }
        | Node::Mirror { .. }
        | Node::Subtract { .. }
        | Node::Union { .. }
        | Node::Intersect { .. }
        | Node::Assemble { .. }
        | Node::Measure { .. } => None,
    }
}

/// Whether `slot` takes `formula`, in the edit door's words.
fn admit(slot: SlotId, read: sketch::ReadAs, formula: &Formula) -> Result<(), Refusal> {
    slot_admits(slot, read, formula).map_err(|error| Refusal::Edit(Box::new(error)))
}

/// **A variable offered for a refused text's unknown name**.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VariableOffer {
    /// The name the document holds no variable by.
    pub(crate) name: VarName,
    /// The entry the text was typed as; `None` once nothing waits for it.
    pub(crate) asked: Option<Asked>,
}

/// **A field that keeps the text it refused**, named by what it is of,
/// so a text typed in one is never another's.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum EntryField {
    /// A slot's field, the profile editor's for one included.
    Slot {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
    },
    /// A variable's own row.
    Variable(VarId),
    /// A length of a thread's size.
    SizeLength {
        /// The size.
        var: VarId,
        /// Which length.
        which: ThreadLength,
    },
    /// A number field of the placement editor on `placement`.
    Placed {
        /// The placement edited.
        placement: RecipeNodeId,
        /// Which of its fields.
        field: PlacementField,
    },
}

/// **An entry refused for a name the document does not hold**: the field
/// it was typed in, and the text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Asked {
    /// Where it was typed.
    pub(crate) field: EntryField,
    /// What was typed.
    pub(crate) text: String,
}

impl EntryField {
    /// **The field `op` is an entry at**, a number's, a text's or a
    /// drag's; `None` for every other op.
    pub(crate) fn of(op: &SessionOp) -> Option<Self> {
        let slot = op
            .field_entry()
            .map(|(node, slot)| Self::Slot { node, slot });
        let size = || match op {
            SessionOp::SetThreadSize {
                var,
                to: SizeTo::Length { which, .. },
            } => Some(Self::SizeLength {
                var: *var,
                which: *which,
            }),
            _ => None,
        };
        slot.or_else(|| op.row_entry().map(Self::Variable))
            .or_else(size)
    }
}

impl Asked {
    /// The entry `op` makes, where its text may name a variable.
    pub(crate) fn of(op: &SessionOp) -> Option<Self> {
        let (field, text) = match op {
            SessionOp::SetSlotExpression { node, slot, text } => (
                EntryField::Slot {
                    node: *node,
                    slot: *slot,
                },
                text,
            ),
            SessionOp::SetVariableText { var, text } => (EntryField::Variable(*var), text),
            SessionOp::SetThreadSize {
                var,
                to:
                    SizeTo::Length {
                        which,
                        by: LengthEntry::Text(text),
                    },
            } => (
                EntryField::SizeLength {
                    var: *var,
                    which: *which,
                },
                text,
            ),
            _ => return None,
        };
        Some(Self {
            field,
            text: text.clone(),
        })
    }

    /// **The dimensions `name` may have for the text to be its field's
    /// entry**, the field being of dimension `field`. The name alone is
    /// the field's value, so it has the field's own dimension; any other
    /// text is read with the name at each dimension in turn. None where
    /// it is refused at every one: for a second name the document does
    /// not hold, or a quantity the field does not take.
    pub(crate) fn dimensions(
        &self,
        doc: &Doc<ProfileProgram>,
        name: &VarName,
        field: Dimension,
    ) -> Vec<Dimension> {
        if self.text.trim() == name.as_str() {
            return vec![field];
        }
        Dimension::ALL
            .into_iter()
            .filter(|&dimension| {
                crate::session::parse_text_naming(doc, &self.text, (name, dimension))
                    .is_some_and(|formula| formula.dim() == field)
            })
            .collect()
    }
}

/// **What the field an entry was typed in reads now**, whose dimension
/// and number a variable made for the entry starts with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AskedField {
    /// The field's dimension.
    pub(crate) dimension: Dimension,
    /// Its one value, or why it has none.
    pub(crate) value: Result<props::SlotValue, NoNumber>,
    /// The unit it is written in, where it remembers one.
    pub(crate) unit: Option<UnitDef>,
}

/// **Why a field has no one number** for a variable to start at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoNumber {
    /// It reads a value for each copy of a pattern.
    PerMember,
    /// It reads none: what it holds does not evaluate here.
    Unread,
}

impl NoNumber {
    /// The one value `read` is, or why it is none.
    pub(crate) fn or_one<E>(read: Result<props::Reading, E>) -> Result<props::SlotValue, Self> {
        let read = read.map_err(|_| Self::Unread)?;
        read.one().ok_or(Self::PerMember)
    }

    /// What the field does instead, said after its name.
    pub(crate) fn said(self) -> &'static str {
        match self {
            Self::PerMember => "holds a number for each copy",
            Self::Unread => "reads no number now",
        }
    }
}

/// The kind noun of the node a combine by `op` creates.
fn boolean_noun(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "Union",
        BooleanOp::Intersect => "Intersect",
        BooleanOp::Subtract => "Subtract",
    }
}

impl Drafts {
    /// **The add-variable form closes**, at its Cancel or once its
    /// declaration is accepted ([`Self::accepted`]), and its fields go
    /// with it: the next `New variable…` starts empty.
    pub(crate) fn close_new_variable(&mut self) {
        self.new_variable_open = false;
        self.new_variable_name.clear();
        self.new_variable_dimension = None;
        self.new_variable_offer = None;
    }

    /// The form that declares a thread's size closes, and its fields go.
    pub(crate) fn close_new_size(&mut self) {
        self.new_size_open = false;
        self.new_size_name.clear();
        self.new_size_row = None;
    }

    /// **A form whose op the document ACCEPTED comes to rest** — called
    /// once per op a batch performed without a refusal.
    ///
    /// The add-variable form closes on its own declaration.
    ///
    /// A REFUSED add leaves the drafts alone, so correcting what was
    /// refused does not cost what was typed.
    ///
    /// The edit door needs nothing here: an accepted
    /// `SessionOp::EditSteps` changes the program its draft was
    /// loaded from, and the draft rebases onto the new one on its own
    /// (`Drafts::sync_profile_edit`, at the top of the next frame) —
    /// untouched again, and still open on the node, which is where the
    /// person is still working.
    pub(crate) fn accepted(&mut self, op: &SessionOp) {
        // A labelled creation settles the form its creation came from.
        let op = match op {
            SessionOp::CreateLabelled { creation, .. } => creation.op(),
            op => op,
        };
        let undone = match op {
            SessionOp::Undo => Some(true),
            SessionOp::Redo | SessionOp::EditSteps { .. } => Some(false),
            _ => None,
        };
        if let (Some(edit), Some(undone)) = (&mut self.steps_edit, undone) {
            edit.undone = undone;
        }
        // An undo or a redo may step across the entry that a profile
        // field's text was typed over: the field shows another value now,
        // and the text goes. Over the editor's own change it goes on with
        // its step ([`Self::fields_gone`]).
        if matches!(op, SessionOp::Undo | SessionOp::Redo) {
            let _said_by_fields_gone =
                (self.values).take_gone(|(_, slot)| !matches!(slot, SlotId::Profile { .. }));
        }
        // The add-variable form's own declaration landed: the one
        // naming the variable its field still says. Its row edits it
        // from here.
        match op {
            SessionOp::DeclareThreadSize { .. } if !crate::sizes::mutant("close") => {
                self.close_new_size()
            }
            SessionOp::DeclareVar { name, .. } | SessionOp::DeclareInto { name, .. }
                if self.new_variable_open && name.as_str() == self.new_variable_name.trim() =>
            {
                let asked = self.asker().map(|asked| asked.field.clone());
                self.close_new_variable();
                self.variable_focus = Some(VariableFocus::Declared(name.clone()));
                if matches!(op, SessionOp::DeclareVar { .. }) {
                    self.reentry = asked;
                } else if let Some(field) = asked {
                    self.release(&field);
                }
            }
            _ => {}
        }
    }

    /// **What the fields holding text not entered are of**, spoken by
    /// `doc`, before an op that may take them away
    /// ([`Self::fields_gone`]).
    pub(crate) fn typed_for(&self, doc: &Doc<ProfileProgram>) -> TypedFor {
        let node = |node| crate::nodes::name_of(doc, node);
        let var = |var| match doc.var_name(var) {
            Some(name) => name.to_string(),
            None => "a variable".to_owned(),
        };
        TypedFor {
            refused: (self.values.0.iter())
                .map(|(of, text)| RefusedFor {
                    of: *of,
                    said: node(of.0),
                    text: text.clone(),
                    step: step_of(doc, of.0, of.1),
                })
                .collect(),
            variables: (self.variable_text.0.iter())
                .map(|(at, _)| (*at, var(at.0)))
                .collect(),
            placed: (self.placement_value_door.as_ref()).map(|at| (at.id(), node(at.id()))),
            counts: (self.counts.0.iter())
                .filter_map(|(of, _)| of.node())
                .map(|at| (at, node(at)))
                .collect(),
            name: self.name_draft.as_ref().map(|draft| node(draft.node)),
            rename: self.rename_draft.as_ref().map(|draft| var(draft.var)),
            label: self.label_text.as_ref().map(|(at, _)| node(*at)),
        }
    }

    /// **An op landed and left `doc`: the text of a field that went with
    /// what it was of is let go of**, here and nowhere else, and answered
    /// to be said. A later node can have the id of one undone away, so
    /// text kept past its node would stand in a field of the next.
    ///
    /// Where the op `stepped` the history, so is the text of a field that
    /// stands and shows something else now. Any other op that changes what
    /// a field shows is the field's own entry, or an editor's beside it.
    /// `was` is [`Self::typed_for`] of the document before the op.
    pub(crate) fn fields_gone(
        &mut self,
        was: TypedFor,
        stepped: bool,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<TextGone> {
        let mut lost: Vec<TextGone> = Vec::new();
        let mut gone = |said, text: String, stays| {
            if !text.trim().is_empty() {
                let why = if stays {
                    TextWent::Changed
                } else {
                    TextWent::Deleted
                };
                lost.push(TextGone { said, text, why });
            }
        };
        let held = |node| doc.node(node).is_some();
        let mut moved = Vec::new();
        for RefusedFor {
            of,
            said,
            text,
            step,
        } in was.refused
        {
            let (node, slot) = of;
            // A profile's field goes with its step.
            let now = match step {
                Some(step) => slot_of_step(doc, node, step, slot),
                None => held(node).then_some(slot),
            };
            let stood = self.values.text(&of).is_some();
            moved.push((of, now));
            // One that a step of the history took is let go of already
            // ([`Self::accepted`]).
            if if stood { now.is_none() } else { stepped } {
                gone(said, text, held(node));
            }
        }
        self.values_moved(&moved);
        let unlisted = (self.variable_text).take_gone(|(var, length)| match length {
            None => crate::props::listed(doc, *var),
            Some(_) => {
                crate::sizes::mutant("take")
                    || doc
                        .var(*var)
                        .is_some_and(|held| held.def().size().is_some())
            }
        });
        for (at, text) in unlisted {
            if let Some((_, said)) = was.variables.iter().find(|(of, _)| *of == at) {
                gone(said.clone(), text, false);
            }
        }
        if let Some((placement, said)) = was.placed {
            let bundle = doc.node(placement).and_then(Node::bundle);
            let stands = |field: &PlacementField| match (bundle, field) {
                (None, _) => false,
                // The draft's to list ([`Self::retain_placement_values`],
                // [`Self::retain_placement_offsets`]).
                (Some(_), PlacementField::Value(_) | PlacementField::Offset(_)) => true,
                (Some(held), PlacementField::WholeOffset(id)) => held.iter().any(|at| at.id == *id),
            };
            for (_, text) in self.placement_fields.refused.take_gone(stands) {
                gone(said.clone(), text, bundle.is_some());
            }
        }
        // A profile's goes with a step of the history, as a value of its
        // steps does ([`Self::accepted`]).
        let counted = self.counts.take_gone(|of| {
            of.node().is_none_or(held) && !(stepped && matches!(of, CountOf::Pieces { .. }))
        });
        for (of, text) in counted {
            let at = of.node();
            if let Some((node, said)) = was.counts.iter().find(|(node, _)| Some(*node) == at) {
                gone(said.clone(), text, held(*node));
            }
        }
        if let Some(said) = was.name
            && let Some(draft) = self.name_draft.take_if(|draft| {
                let elsewhere = !draft.share && doc.slot(draft.node, draft.slot) != Some(draft.var);
                !held(draft.node) || (stepped && elsewhere)
            })
        {
            gone(said, draft.text, held(draft.node));
        }
        if let Some(said) = was.rename
            && let Some(draft) = self.rename_draft.take_if(|draft| {
                let renamed = doc.var_name(draft.var) != draft.seeded.as_ref();
                doc.var(draft.var).is_none() || (stepped && renamed)
            })
            && draft.seeded.as_ref().map(ToString::to_string).as_ref() != Some(&draft.text)
        {
            gone(said, draft.text, doc.var_name(draft.var).is_some());
        }
        if let Some(said) = was.label
            && let Some((_, text)) = self.label_text.take_if(|(node, _)| !held(*node))
        {
            gone(said, text, false);
        }
        lost
    }

    /// Each value field of `moved` is at its second slot now, or gone:
    /// the text refused at it, and what a form was opened for it by,
    /// follow.
    fn values_moved(&mut self, moved: &[((RecipeNodeId, SlotId), Option<SlotId>)]) {
        let now = |of: &(RecipeNodeId, SlotId)| {
            let at = moved.iter().find(|(was, _)| was == of);
            at.map_or(Some(of.1), |(_, now)| *now)
        };
        let _said = self.values.take_gone(|of| now(of).is_some());
        for of in self.values.fields_mut() {
            of.1 = now(of).unwrap_or(of.1);
        }
        let asked = (self.new_variable_offer.as_mut()).and_then(|offer| offer.asked.as_mut());
        for field in asked
            .map(|asked| &mut asked.field)
            .into_iter()
            .chain(&mut self.reentry)
        {
            if let EntryField::Slot { node, slot } = field {
                *slot = now(&(*node, *slot)).unwrap_or(*slot);
            }
        }
    }

    /// **The rename field is showing `shown`'s label** (`None`: no
    /// rename field is showing). A rename typed for any other node is
    /// dropped, so it can neither reappear on a later visit nor commit
    /// against a node it was not typed for.
    pub(crate) fn rename_shown_for(&mut self, shown: Option<RecipeNodeId>) {
        if self
            .label_text
            .as_ref()
            .is_some_and(|(typed_for, _)| Some(*typed_for) != shown)
        {
            self.label_text = None;
        }
    }

    /// **A creation landed**: the label its form held is spent, so the
    /// next creation of that kind proposes afresh. The form is found by
    /// the kind noun of the node the action made
    /// ([`crate::session::OpOutcome::made`]) — the noun a
    /// form's label field is keyed by, which is that node's kind
    /// (`creation_nouns`). Called only for an op that committed, so a
    /// refused creation keeps what was typed.
    pub(crate) fn creation_landed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        made: Option<RecipeNodeId>,
    ) {
        if let Some((id, node)) = made.and_then(|id| Some((id, doc.node(id)?))) {
            self.creation_labels
                .remove(pncad::document::node_kind_noun(node));
            self.slot_focus = typed_over(node).map(|slot| (id, slot));
        }
    }

    /// **The edit draft for the profile `node`** — the held one when
    /// it is this node's and the document still holds the program it
    /// was loaded from, a fresh load otherwise.
    ///
    /// A draft of another node, or of a program the document no longer
    /// holds (an undo, a redo, an apply, a slot edit from elsewhere),
    /// is replaced: its numbers were an edit of something that is not
    /// there any more, and applying them would write them over a
    /// program nobody was looking at. Compared by the program's VALUE,
    /// which is blind to notation, so a unit rewrite keeps the draft —
    /// rebased onto the program as now written
    /// ([`StepsEdit::rewritten`]), so what its fields show in the new
    /// unit is what lands.
    ///
    /// # Errors
    ///
    /// [`HeldRefusal`] when the node is not a profile the editor can
    /// hold — and the open draft is dropped with it (said, when it
    /// held changes: [`Self::take_dropped`]), so nothing stale
    /// survives the refusal.
    pub(crate) fn steps_edit(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Result<&mut StepsEdit, HeldRefusal> {
        let current = sketch::written_steps_of(doc, node);
        let held = self.steps_edit.as_mut().filter(|held| held.node == node);
        match (held, current) {
            // A draft whose op landed is reloaded over what it wrote,
            // even where the document has since gone back to its base.
            (Some(held), Some(current))
                if current == held.base && !matches!(held.offer, Offer::Landed { .. }) =>
            {
                // The same values: a re-written unit is carried, not
                // reloaded over what the draft holds.
                if !sketch::programs_written_as(&current, &held.base) {
                    held.rewritten(current);
                }
            }
            (held, current) => {
                // The loops as they were keyed before the draft's own op
                // gave the steps it made an id.
                let landed_as: Vec<LoopKey> = held.as_deref().map_or_else(Vec::new, |held| {
                    let its_own = matches!(&held.offer, Offer::Landed { written, .. }
                        if current.as_ref() == Some(written));
                    let loops = 0..if its_own { held.loops.len() } else { 0 };
                    loops.map(|loop_| held.loop_key(loop_)).collect()
                });
                // Over what its own op wrote the draft goes on, and the
                // changes that waited on that op are made over it, and
                // over no other program.
                let resumed = held.zip(current.as_ref()).and_then(|(held, now)| {
                    let mut resumed = held.resume(now)?;
                    if let Offer::Landed { deferred, .. } = &mut held.offer
                        && !deferred.is_empty()
                    {
                        resumed.offer = Offer::Deferred(core::mem::take(deferred));
                    }
                    Some(resumed)
                });
                let loaded = match resumed {
                    Some(resumed) => resumed,
                    None => {
                        let why = match (&self.steps_edit, &current) {
                            (Some(was), _) if was.node != node => DropWhy::SelectionLeft,
                            (_, None) => DropWhy::NodeGone,
                            (Some(was), Some(_)) if matches!(was.offer, Offer::Landed { .. }) => {
                                DropWhy::NotLanded
                            }
                            _ => DropWhy::DocumentMoved,
                        };
                        let was = self.let_go(why);
                        let base = sketch::held_written(doc, node)?;
                        let read = sketch::steps_of(doc, node).map_or_else(
                            || unreachable!("`held_written` answered, so the node has steps"),
                            |(read, _)| read,
                        );
                        let mut loaded =
                            StepsEdit::load((node, read), base, crate::nodes::name_of(doc, node));
                        if let Some(was) = was.filter(|was| was.node == node) {
                            loaded.take_blanks(&was);
                        }
                        loaded
                    }
                };
                for of in self.counts.fields_mut() {
                    if let CountOf::Pieces { profile, loop_ } = of
                        && *profile == node
                        && let Some(at) = landed_as.iter().position(|was| was == loop_)
                        && at < loaded.loops.len()
                    {
                        *loop_ = loaded.loop_key(at);
                    }
                }
                self.steps_edit = Some(loaded);
            }
        }
        let Some(held) = self.steps_edit.as_mut() else {
            unreachable!("the edit draft was kept or loaded just above")
        };
        Ok(held)
    }

    /// **Bring the held edit draft up to the document, before anything
    /// reads it this frame**: dropped when the pane edits something else
    /// ([`Self::abandon_profile_edit_off`]), reloaded when the
    /// document no longer holds the program it was loaded from (an
    /// undo, a redo, an apply), dropped when that reload refuses. It
    /// never LOADS a draft that is not held — opening one is the
    /// pane's act ([`Self::steps_edit`]). A [`Self::slot_focus`] for
    /// another node than the edited one is let go of here too.
    pub(crate) fn sync_profile_edit(&mut self, doc: &Doc<ProfileProgram>, edited: &Edited) {
        // A focus waiting for a node's row is for that node's surface:
        // the pane editing anything else lets it go, so it never lands
        // on the row later.
        if self
            .slot_focus
            .is_some_and(|(node, _)| Some(node) != edited.node(doc))
        {
            self.slot_focus = None;
        }
        if self
            .steps_edit
            .as_ref()
            .is_some_and(|held| sketch::steps_of(doc, held.node).is_none())
        {
            self.let_go(DropWhy::NodeGone);
        }
        self.abandon_profile_edit_off(doc, edited);
        if let Some(node) = self.steps_edit.as_ref().map(|held| held.node) {
            // A refusal drops the draft (`steps_edit`'s contract) and
            // is said by the pane when it next draws.
            let _refused = self.steps_edit(doc, node).is_err();
        }
    }

    /// **What the profile editor holds for its preview**: the loops
    /// of the profile it is open on, at plain numbers as `landed`
    /// reads them (`None` while none is open, or while one of its steps
    /// has no such view: [`StepsEdit::shapes`]).
    pub(crate) fn door_loops(&self, landed: &Doc<ProfileProgram>, tol: Tol) -> Option<DoorLoops> {
        self.steps_edit.as_ref().and_then(|edit| {
            Some(DoorLoops {
                read: edit.read,
                loops: edit.shapes(landed, tol)?,
            })
        })
    }

    /// **The committed profile the edit door is drawing in place of
    /// its committed loops** — the draft's node, whenever the edit
    /// door took a preview this frame (`edit_preview`, taken from
    /// [`Self::door_loops`]'s `edit`) and something in the draft waits:
    /// a change the document does not hold yet, a row with no verb, or
    /// a change the document holds whose run has not landed (`landed`,
    /// the document the picture was drawn from, holds another program
    /// for the node than `committed`).
    /// The committed-profile pass leaves it out (`sketch::committed`'s
    /// `except`), so the node shows only the edit: what its preview
    /// draws, which for a refused step is the prefix before it and may
    /// be nothing, beside the form's sentence. Whether the committed
    /// shape shows does not turn on whether a prefix happened to
    /// replay. Where nothing waits, the node is drawn as the document
    /// has it: its evaluated loops, or the loops a failed profile
    /// wrote, standing in for it.
    pub(crate) fn edited_in_place(
        &self,
        edit_preview: Option<&Result<sketch::ProfilePreview, sketch::PreviewError>>,
        committed: &Doc<ProfileProgram>,
        landed: Option<&Doc<ProfileProgram>>,
    ) -> Option<RecipeNodeId> {
        let drawn = |node| {
            landed.is_some_and(|landed| {
                sketch::written_steps_of(landed, node) == sketch::written_steps_of(committed, node)
            })
        };
        self.steps_edit
            .as_ref()
            .filter(|edit| {
                edit_preview.is_some()
                    && (edit.differs_from_base() || edit.has_blank() || !drawn(edit.node))
            })
            .map(|edit| edit.node)
    }

    /// **What leaving the open editor by `way` lets go of**: what the
    /// tools of `tools` hold, said over `landed`. The profile editor's
    /// changes are in the document as they are made.
    pub(crate) fn opening_loses(
        &self,
        tools: &Tools,
        way: Way,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<Lost> {
        let mut lost = tools.leaving_loses(way, landed);
        // The editor's draft and its fields' text go as one.
        if let Some(text) = self.placement_text_loses()
            && !lost.contains(&text)
        {
            lost.push(text);
        }
        lost
    }

    /// **Close the edit draft unless its node is what the pane edits**: a
    /// tool opened, or the selection moved off the profile. The outline is
    /// in the document, and is there when its profile is opened again.
    pub(crate) fn abandon_profile_edit_off(&mut self, doc: &Doc<ProfileProgram>, edited: &Edited) {
        let open = self.steps_edit.as_ref().map(|held| held.node);
        if open.is_none() || open == edited.node(doc) {
            return;
        }
        self.let_go(match edited {
            Edited::Tool(_) => DropWhy::ToolOpened,
            Edited::Selection(_) => DropWhy::SelectionLeft,
        });
    }

    /// **Let go of the edit draft**, recording it as [`Dropped`] for
    /// `why` when it held changes the document does not: the one place
    /// a draft is dropped, so none is dropped unsaid. Answers the draft.
    fn let_go(&mut self, why: DropWhy) -> Option<StepsEdit> {
        let was = self.steps_edit.take()?;
        if was.holds_changes() {
            self.say_dropped(was.said.clone(), Editor::Profile, why);
        }
        Some(was)
    }

    /// Changes of the draft of `said` in `editor` let go of, for `why`: the one
    /// record of a drop, read by [`Self::take_dropped`].
    fn say_dropped(&mut self, said: String, editor: Editor, why: DropWhy) {
        self.dropped.push(Dropped {
            lost: Lost::Changes { said, editor },
            why,
        });
    }

    /// **The texts typed in these drafts' fields and not in the
    /// document**, of the ones that `goes` takes: a value its field
    /// refused, a name or a label typed and not committed, a number of
    /// the placement editor's, and, kept over a replaced document
    /// ([`Self::document_replaced`]), what a create form's fields hold.
    /// A text that is what its field showed ([`over`]) is not among them,
    /// nor is the label of a tool that is neither open in `tools` nor
    /// waiting behind the placement editor; blank ones are.
    ///
    /// Every field is named, so a new one is a text or not before this
    /// compiles.
    pub(crate) fn typed_texts(
        &self,
        goes: Goes,
        tools: &Tools,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<&str> {
        let Self {
            // Text.
            values,
            name_draft,
            rename_draft,
            label_text,
            placement_fields,
            counts,
            new_variable_name,
            new_variable_offer,
            new_size_name,
            creation_labels,
            new_doc_name,
            // The display δ: a way of looking, as the view's moves are.
            delta_text: _,
            // Its changes are in the document as they are made.
            steps_edit: _,
            // Picks, and which forms are open.
            new_variable_open: _,
            new_variable_dimension: _,
            new_size_open: _,
            new_size_row: _,
            trace_gesture: _,
            trace_shown: _,
            pattern_kind: _,
            pattern_output: _,
            part_instance: _,
            blend_kind: _,
            assertion_measure: _,
            // What a next drawing owes, and what was let go of.
            variable_focus: _,
            slot_focus: _,
            step_focus: _,
            show_steps_said: _,
            step_lit: _,
            placement_value_door: _,
            dropped: _,
            // The field of a text held above.
            reentry: _,
            variable_text,
        } = self;
        let name = name_draft.as_ref().map(|draft| draft.text.as_str());
        let rename = rename_draft.as_ref().and_then(|draft| {
            let named = draft.seeded.as_ref().map(ToString::to_string);
            over(&draft.text, &named.unwrap_or_default())
        });
        let label = label_text
            .as_ref()
            .and_then(|(node, text)| over(text, doc.label(*node).map_or("", Label::as_str)));
        let placed = placement_fields.refused.texts();
        // The name a refusal offered is not one the person typed.
        let offered = new_variable_offer
            .as_ref()
            .is_some_and(|offer| offer.name.as_str() == new_variable_name.trim());
        let variable = (!offered).then_some(new_variable_name.as_str());
        // The label of the open tool, or of the boolean tool that comes
        // back when the placement editor closes: a cancelled one's is on
        // no field a person could look at.
        let made = tools
            .open_kind()
            .filter(|kind| kind.offers_label())
            .and_then(|kind| self.tool_noun(tools, kind))
            .or_else(|| Some(boolean_noun(tools.waiting()?.operation())))
            .and_then(|noun| {
                let proposed = crate::nodes::proposed_label(doc, noun);
                over(
                    creation_labels.get(noun)?,
                    proposed.as_ref().map_or("", Label::as_str),
                )
            });
        let kept = [
            variable,
            made,
            new_doc_name.as_deref(),
            Some(new_size_name.as_str())
                .filter(|name| !name.is_empty() && !crate::sizes::mutant("kept")),
        ]
        .into_iter()
        .flatten()
        .filter(|_| goes == Goes::Everything);
        (values.texts())
            .chain(variable_text.texts())
            .chain([name, rename, label].into_iter().flatten())
            .chain(placed)
            .chain(counts.texts())
            .chain(kept)
            .collect()
    }

    /// **The kind noun of the node `kind`'s commit creates**, as `tools`
    /// and these drafts have it chosen: what its label is proposed and
    /// kept under. `None` for a tool whose commit creates no node.
    pub(crate) fn tool_noun(&self, tools: &Tools, kind: ToolKind) -> Option<&'static str> {
        Some(match kind {
            // A re-pick writes a slot; it creates no node.
            ToolKind::Place | ToolKind::Repick => return None,
            ToolKind::Boolean => boolean_noun(
                tools
                    .boolean()
                    .map_or(BooleanOp::Union, |tool| tool.operation()),
            ),
            ToolKind::Split => "Split",
            ToolKind::Mirror => "Mirror",
            ToolKind::Pattern => match self.pattern_output {
                PatternOutputChoice::Instances => "Place",
                PatternOutputChoice::Fused => "Union",
            },
            ToolKind::Blend => match self.blend_kind {
                BlendKindChoice::Fillet => "Fillet",
                BlendKindChoice::Chamfer => "Chamfer",
            },
            ToolKind::Part => "Part",
            ToolKind::Assertion => "Assertion",
            // A match written on a loft there is creates no node.
            ToolKind::Loft if tools.edited_node().is_some() => return None,
            ToolKind::Loft => "Loft",
            ToolKind::Sweep => "Sweep",
            ToolKind::Shell => "Shell",
            ToolKind::Draft => "Draft",
            // A re-pointed axis creates no node; a new revolve is named
            // where its click commits.
            ToolKind::RevolveAxis => "Revolve",
            ToolKind::ProfileOnFace => PROFILE_NOUN,
        })
    }

    /// **Undo takes back the blank row the editor's last change added**,
    /// before it steps the history: the document never held that row.
    /// Answers whether it did, and the undo is then spent.
    pub(crate) fn undo_blank(&mut self) -> bool {
        self.steps_edit.as_mut().is_some_and(StepsEdit::take_back)
    }

    /// **Whether an undo now takes back a blank row** ([`Self::undo_blank`]):
    /// the Undo button is live over it, whatever the history holds.
    pub(crate) fn takes_undo(&self) -> bool {
        self.steps_edit
            .as_ref()
            .is_some_and(|edit| edit.last_blank.is_some())
    }

    /// **`op` was performed**: when it is the op the editor's draft
    /// waits on, the draft now waits on the program it wrote
    /// (`landed`, the document after it) — or, refused, it is back at the
    /// document's program, and the changes that waited on it are let go
    /// of, said, since they were made over a program that never came to
    /// be.
    pub(crate) fn landed(&mut self, op: &SessionOp, landed: Option<&Doc<ProfileProgram>>) {
        let Some(edit) = self.steps_edit.as_mut() else {
            return;
        };
        let Offer::Landing { op: waited, .. } = &edit.offer else {
            return;
        };
        if **waited != *op {
            return;
        }
        let Offer::Landing { deferred, .. } = core::mem::replace(&mut edit.offer, Offer::Quiet)
        else {
            unreachable!("matched as landing just above")
        };
        let written = landed.and_then(|doc| sketch::written_steps_of(doc, edit.node));
        match written {
            Some(program) => {
                edit.offer = Offer::Landed {
                    written: program,
                    deferred,
                }
            }
            None => {
                edit.revert();
                if !deferred.is_empty() {
                    let said = edit.said.clone();
                    self.say_dropped(said, Editor::Profile, DropWhy::NotLanded);
                }
            }
        }
    }

    /// Whether a let-go draft is waiting to be said.
    pub(crate) fn has_dropped(&self) -> bool {
        !self.dropped.is_empty()
    }

    /// **The pending drafts let go of since last asked**, for the
    /// status line.
    pub(crate) fn take_dropped(&mut self) -> Vec<Dropped> {
        core::mem::take(&mut self.dropped)
    }

    /// **Take a drawn lead** ([`crate::recourse::Lead`]): open the form
    /// its act is authored in, filled with what the failure determines,
    /// over `doc`, the committed document. The interference's pair opens
    /// the assertion tool on a `Gap` bounded from above, its seats the
    /// pair's faces; the bound's value stays the person's. A refused
    /// bundle opens its placement editor. A slot is edited on its node's
    /// rows, which an open tool stands in place of, so the tool is left.
    /// Answers the editor's refusal, for the line, where it cannot open.
    #[must_use = "an editor that did not open says why"]
    pub(crate) fn take_lead(
        &mut self,
        lead: crate::recourse::Lead,
        tools: &mut crate::tools::Tools,
        doc: &Doc<ProfileProgram>,
    ) -> Option<crate::frame::Message> {
        match lead {
            crate::recourse::Lead::AssertGap { pair, .. } => {
                tools.open_assertion(crate::combine::AssertionTool::led(&pair));
                self.assertion_measure = AssertionMeasure::Gap;
                None
            }
            crate::recourse::Lead::EditPlacement { placement, .. } => tools
                .open_placement_or_news(crate::placement::PlacementEditor::edit(doc, placement)),
            // The node's own rows hold the field; its bound is drawn
            // beside it off the node's failure.
            crate::recourse::Lead::Slot { node, slot, .. } => {
                tools.leave();
                tools.show();
                self.slot_focus = Some((node, slot));
                None
            }
        }
    }

    /// **Take a refusal's heard lead** ([`crate::recourse::Heard`]), as
    /// the refusal is heard: a variable to create opens the add-variable
    /// form on its name, for the entry that `asked`; a held target change opens the placement
    /// editor holding it, over `doc`, the committed document.
    #[must_use = "a held target the editor refuses is only reported if its news is shown"]
    pub(crate) fn take_heard(
        &mut self,
        heard: crate::recourse::Heard,
        asked: Option<Asked>,
        tools: &mut crate::tools::Tools,
        doc: &Doc<ProfileProgram>,
    ) -> Option<crate::frame::Message> {
        match heard {
            crate::recourse::Heard::CreateVariable { name } => {
                self.offer_variable(name, asked);
                None
            }
            crate::recourse::Heard::HoldTarget { placement, target } => {
                tools.hold_target(placement, target, doc)
            }
        }
    }

    /// **Offer to declare `name`**, the variable a refused expression
    /// read and the document does not hold: the add-variable form opens
    /// with the name in it and no dimension picked. Where the entry that
    /// `asked` decides one, the form reads it off that entry
    /// ([`Asked::dimensions`]).
    pub(crate) fn offer_variable(&mut self, name: VarName, asked: Option<Asked>) {
        self.new_variable_name = name.as_str().to_owned();
        self.new_variable_dimension = None;
        self.new_variable_offer = Some(VariableOffer { name, asked });
        self.new_variable_open = true;
    }

    /// **The text standing refused in `field`**, the one answer to
    /// whether a text is still where it was typed: `None` once it was
    /// typed over, taken or put back, or its field is gone
    /// ([`Self::fields_gone`], [`Self::sync_placement_door`]).
    pub(crate) fn standing(&self, field: &EntryField) -> Option<&str> {
        match field {
            EntryField::Slot { node, slot } => self.values.text(&(*node, *slot)),
            EntryField::Variable(var) => self.variable_text.text(&(*var, None)),
            EntryField::SizeLength { var, which } => self.variable_text.text(&(*var, Some(*which))),
            EntryField::Placed { placement, field } => (self.placement_value_door.as_ref())
                .filter(|edited| edited.id() == *placement)
                .and_then(|_| self.placement_fields.refused.text(field)),
        }
    }

    /// **`asked`'s text stands refused in its field**, in place of any
    /// before: the one door by which a slot's field and a variable's row
    /// come to hold one. The rule for which text stays is
    /// [`Refusal::keeps_text`].
    pub(crate) fn hold(&mut self, Asked { field, text }: Asked) {
        match field {
            EntryField::Slot { node, slot } => {
                self.values.refuse((node, slot), text);
            }
            EntryField::Variable(var) => self.variable_text.refuse((var, None), text),
            EntryField::SizeLength { var, which } => {
                self.variable_text.refuse((var, Some(which)), text);
            }
            EntryField::Placed { field, .. } => self.placement_fields.refused.refuse(field, text),
        }
    }

    /// The text standing in `field` is let go of, and answered.
    pub(crate) fn release(&mut self, field: &EntryField) -> Option<String> {
        let text = self.standing(field)?.to_owned();
        match field {
            EntryField::Slot { node, slot } => self.values.settle(&(*node, *slot)),
            EntryField::Variable(var) => self.variable_text.settle(&(*var, None)),
            EntryField::SizeLength { var, which } => {
                self.variable_text.settle(&(*var, Some(*which)));
            }
            EntryField::Placed { field, .. } => self.placement_fields.refused.settle(field),
        }
        Some(text)
    }

    /// **The entry the add-variable form's variable is for**: the offer's,
    /// while the form still says the name offered and the text still
    /// stands where it was typed ([`Self::standing`]). With none, the form
    /// is the person's own ([`Self::sync_new_variable`]), and enters nothing.
    pub(crate) fn asker(&self) -> Option<&Asked> {
        let offer = self
            .new_variable_offer
            .as_ref()
            .filter(|offer| offer.name.as_str() == self.new_variable_name.trim())?;
        (offer.asked.as_ref())
            .filter(|asked| self.standing(&asked.field) == Some(asked.text.as_str()))
    }

    /// **The add-variable form goes with the text that opened it**: a
    /// name offered to a text no longer standing where it was typed is one
    /// nobody asks for. A form that says another name than the one offered
    /// is the person's own, and stays.
    pub(crate) fn sync_new_variable(&mut self) {
        let offered = self.new_variable_offer.as_ref().is_some_and(|offer| {
            offer.asked.is_some() && offer.name.as_str() == self.new_variable_name.trim()
        });
        if offered && self.asker().is_none() {
            self.close_new_variable();
        }
    }

    /// The text standing in `field`, where it is to be entered again
    /// ([`Self::reentry`]): taken by that field, as it is drawn.
    pub(crate) fn reenter(&mut self, field: &EntryField) -> Option<String> {
        self.reentry.take_if(|again| again == field)?;
        self.standing(field).map(str::to_owned)
    }

    /// [`Self::reenter`] for whichever field of the profile editor on
    /// `node` is to enter its text, with its argument as drawn.
    pub(crate) fn reenter_held(&mut self, node: RecipeNodeId) -> Option<(SlotId, String)> {
        let Some(EntryField::Slot {
            node: at,
            slot: slot @ SlotId::Profile { .. },
        }) = self.reentry
        else {
            return None;
        };
        let text = (at == node).then(|| self.reenter(&EntryField::Slot { node, slot }))??;
        Some((slot, text))
    }

    /// **A text no field took to enter again** is let go of, and answered
    /// to be said: the field it was typed in was not drawn, and it is
    /// entered nowhere else.
    pub(crate) fn unentered(&mut self) -> Option<crate::offer::NotEntered> {
        let field = self.reentry.take()?;
        let text = self.release(&field)?;
        Some(crate::offer::NotEntered { text })
    }

    /// **Another document replaced the one these drafts were made
    /// over** (an open, a new document): everything held about that
    /// document goes, and only the chrome stays — text typed into a
    /// form that names nothing in either document, the choices a form
    /// offers. The profile editor's draft is said as
    /// it goes.
    ///
    /// A value naming a node, slot, variable, face or placement of the
    /// outgoing document is never kept: node and variable ids are drawn
    /// from a mint chain every document starts alike, so the next
    /// document may hold the same id as something else, and a kept
    /// value would resolve, mark and commit there. The fields are
    /// destructured whole, so a field added to [`Drafts`] does not
    /// compile until it is put on one side.
    pub(crate) fn document_replaced(&mut self) {
        self.let_go(DropWhy::DocumentMoved);
        if self.asker().is_some() {
            self.close_new_variable();
        }
        let Self {
            delta_text,
            new_variable_open,
            new_variable_name,
            new_variable_dimension,
            new_size_open,
            new_size_name,
            new_doc_name,
            trace_gesture,
            pattern_kind,
            pattern_output,
            part_instance,
            blend_kind,
            assertion_measure,
            creation_labels,
            dropped,
            // Held about the outgoing document.
            values: _,
            name_draft: _,
            rename_draft: _,
            new_variable_offer: _,
            reentry: _,
            variable_text: _,
            new_size_row: _,
            variable_focus: _,
            slot_focus: _,
            step_focus: _,
            show_steps_said: _,
            step_lit: _,
            placement_fields: _,
            counts: _,
            placement_value_door: _,
            trace_shown: _,
            steps_edit: _,
            label_text: _,
        } = core::mem::take(self);
        *self = Self {
            delta_text,
            new_variable_open,
            new_variable_name,
            new_variable_dimension,
            new_size_open,
            new_size_name,
            new_doc_name,
            trace_gesture,
            pattern_kind,
            pattern_output,
            part_instance,
            blend_kind,
            assertion_measure,
            creation_labels,
            dropped,
            ..Self::default()
        };
    }

    /// **Keep what the placement editor's number fields hold to the
    /// placement edited** (`editing`, `None` with the editor closed):
    /// another placement, or none, lets go of it, and text a field
    /// refused is said to go, as any change left unfinished is
    /// ([`Self::take_dropped`]). A reload of the same placement keeps it.
    /// Called before any of the editor's fields is drawn, so a field
    /// never shows or commits text typed in another editor.
    pub(crate) fn sync_placement_door(
        &mut self,
        editing: Option<(&crate::placement::PlaceDoor, &crate::nodes::Named)>,
    ) {
        let said = editing.map(|(_, said)| said);
        let was = self.placement_value_door.as_ref();
        if was.map(crate::nodes::Named::id) != said.map(crate::nodes::Named::id) {
            let why = match said {
                None => DropWhy::Closed,
                Some(_) => DropWhy::OtherPlacement,
            };
            if let Some(Lost::Changes { said, editor }) = self.placement_text_loses() {
                self.say_dropped(said, editor, why);
            }
            self.placement_fields = PlacementFields::default();
        }
        if self.placement_value_door.as_ref() != said {
            self.placement_value_door = said.cloned();
        }
    }

    /// **What leaving the placement editor loses of its fields**: the text
    /// they refused, a change to the placement left unfinished.
    pub(crate) fn placement_text_loses(&self) -> Option<Lost> {
        let said = self.placement_value_door.as_ref()?;
        (!self.placement_fields.refused.is_empty()).then(|| Lost::Changes {
            said: said.to_string(),
            editor: Editor::Placement,
        })
    }

    /// **Drop what is held for a freedom the draft no longer lists**
    /// (`coords`), with its row, and answer the text to be said, `doc`
    /// naming the placement. `None` while the draft derives no rows: none
    /// is drawn, and none is gone.
    pub(crate) fn retain_placement_values(
        &mut self,
        coords: Option<&[pncad::document::Coord<pncad::document::Operand>]>,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<TextGone> {
        let gone = self.placement_fields.retain(|field| match field {
            PlacementField::Value(coord) => coords.is_none_or(|coords| coords.contains(coord)),
            PlacementField::Offset(_) | PlacementField::WholeOffset(_) => true,
        });
        self.placement_texts_gone(gone, doc)
    }

    /// The texts `gone` from the placement editor's fields, the placement
    /// still standing, as they are said.
    fn placement_texts_gone(
        &self,
        gone: Vec<(PlacementField, String)>,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<TextGone> {
        let Some(door) = self.placement_value_door.as_ref() else {
            return Vec::new();
        };
        gone.into_iter()
            .map(|(_, text)| TextGone {
                said: crate::nodes::name_of(doc, door.id()),
                text,
                why: TextWent::Unasked,
            })
            .collect()
    }

    /// **Drop the text of a count no form asks for any more**, its loop,
    /// its pick or its form gone from `tools` or from the profile editor,
    /// and answer it to be said, `doc` naming what it was of.
    pub(crate) fn retain_counts(
        &mut self,
        tools: &Tools,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<TextGone> {
        if self.counts.is_empty() {
            return Vec::new();
        }
        let edit = self.steps_edit.as_ref();
        let boolean = tools.boolean().or_else(|| tools.waiting().cloned());
        let gone = self.counts.take_gone(|of| match of {
            // The loop is in the document with the editor closed.
            CountOf::Pieces { profile, loop_ } => match edit.filter(|edit| edit.node == *profile) {
                Some(edit) => edit.splits(*loop_),
                None => sketch::steps_of(doc, *profile).is_some_and(|(_, program)| {
                    let mut loops = program.ids.iter().filter_map(|steps| steps.first());
                    loops.any(|first| Ok(*first) == *loop_)
                }),
            },
            CountOf::Instance(pattern) => {
                tools.part().is_some_and(|tool| tool.pattern() == *pattern)
            }
            CountOf::Member { family, among } => boolean.as_ref().is_some_and(|tool| {
                let of = |(_, held): &(usize, RecipeNodeId)| held == family;
                tool.family_picks().iter().filter(|pick| of(pick)).count() > *among
            }),
            CountOf::Crossing(_) => tools.on_face().and_then(crossing_of).as_ref() == Some(of),
        });
        gone.into_iter()
            .map(|(of, text)| TextGone {
                said: of.node().map_or_else(
                    || ToolKind::Part.name().to_owned(),
                    |node| crate::nodes::name_of(doc, node),
                ),
                text,
                why: TextWent::Unasked,
            })
            .collect()
    }

    /// **Whether a form may be committed over its count `of`**, called
    /// `field` on its row.
    ///
    /// # Errors
    ///
    /// [`CommitFault::Unentered`] while the field shows text it refused,
    /// and so not the count the form holds.
    pub(crate) fn shows_its_count(
        &self,
        of: &CountOf,
        field: &'static str,
    ) -> Result<(), CommitFault> {
        self.counts.text(of).map_or(Ok(()), |text| {
            Err(CommitFault::Unentered {
                field,
                text: text.to_owned(),
            })
        })
    }

    /// **Drop what is held for an offset no row of `tool` draws**, and
    /// answer the text to be said, `doc` naming the placement: its row
    /// removed, or of a kind that stands off by nothing.
    pub(crate) fn retain_placement_offsets(
        &mut self,
        tool: &crate::placement::PlacementEditor,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<TextGone> {
        let rows = tool.rows();
        let drawn = |key| {
            rows.iter()
                .any(|row| row.key() == key && !row.struck() && row.offset_role().is_some())
        };
        let gone = self.placement_fields.retain(|field| match field {
            PlacementField::Value(_) => true,
            PlacementField::Offset(key) => drawn(*key),
            PlacementField::WholeOffset(id) => (rows.iter().enumerate())
                .any(|(at, row)| row.loaded() == Some(*id) && tool.whole_offset(at).is_some()),
        });
        self.placement_texts_gone(gone, doc)
    }

    /// **The faces a trace is to be read for** — while the
    /// profile-on-a-face tool `open` holds both a face to draw on and a
    /// face to trace, and the trace shown was not read for them against
    /// `landed`. The one shown for them is kept while a run `goes_on` that no
    /// name can be read against yet: the next that is whole reads it again.
    /// Drops the trace shown while the tool holds no such pair.
    pub(crate) fn trace_wanted(
        &mut self,
        open: Option<&OnFaceTool>,
        landed: Option<&Arc<Evaluation<f64>>>,
        goes_on: bool,
    ) -> Option<(FaceSelection, FaceSelection)> {
        let Some((plane, face)) =
            open.and_then(|tool| Some((tool.face()?.face(), tool.trace()?.face())))
        else {
            self.trace_shown = None;
            return None;
        };
        let current = self.trace_shown.as_ref().is_some_and(|shown| {
            shown.plane == *plane
                && shown.face == *face
                && (goes_on
                    || landed.is_some_and(|ev| Weak::ptr_eq(&shown.against, &Arc::downgrade(ev))))
        });
        (!current).then(|| (plane.clone(), face.clone()))
    }

    /// **The trace of `plane` and `face`, read against `landed`**
    /// ([`crate::session::DocSession::sketch_trace`]), held for the
    /// form and the viewport to show.
    pub(crate) fn show_trace(
        &mut self,
        (plane, face): (FaceSelection, FaceSelection),
        landed: Option<&Arc<Evaluation<f64>>>,
        read: Result<SketchTrace, SketchTraceFault>,
    ) {
        self.trace_shown = Some(TraceShown {
            plane,
            face,
            against: landed.map_or_else(Weak::new, Arc::downgrade),
            read,
        });
    }

    /// **The profile-on-a-face tool's op**, off its picks: an empty profile drawn on the
    /// latched datum ([`SessionOp::DrawOnDatum`]), or a profile drawn on
    /// the latched face's chart. Where a face to trace is latched too, it
    /// traces that face, its one chain the traced template
    /// ([`traced_template`]) with the trace's steps between its halves;
    /// otherwise it is an empty profile the editor fills.
    ///
    /// # Errors
    ///
    /// [`SeatError::NoFace`] naming [`FaceRole::DrawnOn`] while no face
    /// or datum is latched to draw on, [`CommitFault::Waits`] while the trace
    /// that sizes the profile waits for the run, and the template's chain
    /// refused at the lift.
    pub(crate) fn on_face_op(
        &self,
        tool: &OnFaceTool,
        notation: Notation,
    ) -> Result<SessionOp, CommitFault> {
        if let Some(datum) = tool.datum() {
            return Ok(SessionOp::DrawOnDatum { datum: datum.id() });
        }
        let on = tool.face().ok_or(SeatError::NoFace {
            role: FaceRole::DrawnOn,
        })?;
        let (traced, chains) = match tool.trace() {
            Some(face) => {
                if let Some(of) = crossing_of(tool) {
                    self.shows_its_count(&of, TO_CROSSING)?;
                }
                let read = self.trace_shown.as_ref().map(|shown| &shown.read);
                if let Some(Err(SketchTraceFault::Unevaluated)) = read {
                    return Err(CommitFault::Waits(crate::nodes::Waits::Run));
                }
                let shown = read.and_then(|read| read.as_ref().ok());
                let (steps, after) = traced_template(shown, notation.length);
                let chain = sketch::traced_loop(&steps, after, &self.trace_gesture, 0, notation)
                    .map_err(CommitFault::Traced)?;
                (vec![face.face().clone()], vec![chain])
            }
            None => (Vec::new(), Vec::new()),
        };
        Ok(SessionOp::DrawOnFace {
            face: on.face().clone(),
            traced,
            chains,
        })
    }
}

/// **Where a loop added in the profile editor is put, and its size
/// before placement**: the loops the preview drew, the radius of the
/// last circle the author drew, and the length unit the author writes
/// in, as its size in metres.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TemplateRoom<'d> {
    /// Each drawn loop's polyline, in sketch-plane metres.
    pub(crate) drawn: &'d [Vec<[f64; 2]>],
    /// The radius of the last circle loop, where there is one.
    pub(crate) like: Option<f64>,
    /// The author's length unit: what the place and the size are round
    /// numbers of.
    pub(crate) unit: pncad::quantity::UnitDef,
}

/// **The steps a loop added in the profile editor starts as**, and
/// whether a circle took the radius of the last circle (`room.like`),
/// so it is written as that circle's is.
///
/// **A loop is put where it is valid**: inside the outer outline (the
/// drawn loop of greatest area), clear of every other loop by half its
/// own size, at the spot of a grid farthest from every drawn loop. The
/// grid is a round number of the author's unit, so the centre reads as
/// a number the author would type. A circle takes the last circle's
/// radius where that fits there, else the largest round radius that
/// does; an ellipse is a circle's size along the sketch's x and half as
/// much across it; a rectangle is half the outline's width and height, scaled
/// down to fit. A size too small for the grid is the largest round
/// number that fits. With nothing drawn, a circle of diameter
/// [`sketch::NOTHING_DRAWN`], an ellipse that long and half as wide, or a
/// square of that side on the origin.
///
/// **A new loop never crosses one drawn**: with no room inside the
/// outline, `None`, which the editor says rather than add a loop that
/// fails the profile.
///
/// A path starts as no steps: one row with no verb yet
/// ([`StepsEdit::add_loop`]), whose verb the person picks.
pub(crate) fn template_steps(
    kind: ShapeKind,
    room: TemplateRoom<'_>,
) -> Option<(Vec<Step<f64>>, bool)> {
    if kind == ShapeKind::Path {
        return Some((Vec::new(), false));
    }
    let Some(outer) = room
        .drawn
        .iter()
        .filter(|points| points.len() >= 3)
        .max_by(|a, b| polygon_area(a).abs().total_cmp(&polygon_area(b).abs()))
    else {
        return Some((
            match kind {
                ShapeKind::Circle => vec![Step::Circle {
                    centre: Point2::origin(),
                    radius: 0.5 * sketch::NOTHING_DRAWN,
                }],
                ShapeKind::Ellipse => vec![Step::Ellipse {
                    centre: Point2::origin(),
                    along: Vec2::new(1.0, 0.0),
                    a: 0.5 * sketch::NOTHING_DRAWN,
                    b: 0.25 * sketch::NOTHING_DRAWN,
                }],
                ShapeKind::Rectangle => vec![Step::Rectangle {
                    centre: Point2::origin(),
                    width: sketch::NOTHING_DRAWN,
                    height: sketch::NOTHING_DRAWN,
                }],
                ShapeKind::Path => unreachable!("a path has returned"),
            },
            false,
        ));
    };
    let Some([lo, hi]) = sketch::span(outer.iter().map(|&at| [at, at])) else {
        unreachable!("an outline of three points spans a box")
    };
    let [w, h] = [hi[0] - lo[0], hi[1] - lo[1]];
    let metres = room.unit.factor();
    let step = round_step(w.min(h) / 16.0, metres);
    let (spot, clear) = free_spot(outer, room.drawn, [lo, hi], step)?;
    let counted = |length: f64| crate::props::counted(length, room.unit);
    let spot = Point2::new(counted(spot.x), counted(spot.y));
    // What fits at the spot, a round number of `step` where one does.
    let within = |room_for: f64| round_within(room_for, step, metres).map(counted);
    // The reach of a round loop at the spot, and whether it is `wanted`:
    // that where there is half as much room again, else what fits so.
    let reach = |wanted: f64| {
        if clear >= 1.5 * wanted {
            Some((wanted, true))
        } else {
            within(clear / 1.5).map(|less| (less, false))
        }
    };
    match kind {
        ShapeKind::Circle => {
            let wanted = room
                .like
                .unwrap_or_else(|| counted(round_down(0.25 * w.min(h), step)));
            let (radius, fits) = reach(wanted)?;
            Some((
                vec![Step::Circle {
                    centre: spot,
                    radius,
                }],
                fits && room.like.is_some(),
            ))
        }
        ShapeKind::Ellipse => {
            let wanted = counted(round_down(0.25 * w.min(h), step));
            let (a, _) = reach(wanted)?;
            Some((
                vec![Step::Ellipse {
                    centre: spot,
                    along: Vec2::new(1.0, 0.0),
                    a,
                    b: counted(0.5 * a),
                }],
                false,
            ))
        }
        ShapeKind::Path => unreachable!("a path has returned"),
        ShapeKind::Rectangle => {
            let (width, height) = (round_down(0.5 * w, step), round_down(0.5 * h, step));
            let half_diagonal = 0.5 * length_of(width, height);
            let scale = (clear / (1.5 * half_diagonal)).min(1.0);
            let shrink = |side: f64| {
                if scale < 1.0 {
                    within(scale * side)
                } else {
                    Some(counted(side))
                }
            };
            Some((
                vec![Step::Rectangle {
                    centre: spot,
                    width: shrink(width)?,
                    height: shrink(height)?,
                }],
                false,
            ))
        }
    }
}

/// **The grid spot inside `outer` and outside every other drawn loop
/// that is farthest from all of them**, and that distance; the nearer
/// to the box's centre of two equally clear. `None` where no spot of
/// the grid is inside with room around it.
fn free_spot(
    outer: &[[f64; 2]],
    drawn: &[Vec<[f64; 2]>],
    [lo, hi]: [[f64; 2]; 2],
    step: f64,
) -> Option<(Point2<f64>, f64)> {
    let centre = [
        pncad::geom::mid_param(lo[0], hi[0]),
        pncad::geom::mid_param(lo[1], hi[1]),
    ];
    let span = |from: f64, to: f64| {
        let first = (from / step).ceil() as i64;
        let last = (to / step).floor() as i64;
        first..=last
    };
    // A loop spanning the outline's own box is the outline drawn again
    // (the last preview's beside the rows' own), not a hole in it.
    let size = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    let holds_out = |other: &Vec<[f64; 2]>| {
        sketch::span(other.iter().map(|&at| [at, at])).is_none_or(|[a, b]| {
            [a[0] - lo[0], a[1] - lo[1], b[0] - hi[0], b[1] - hi[1]]
                .iter()
                .any(|gap| gap.abs() > 1e-6 * size)
        })
    };
    let mut best: Option<([f64; 2], f64, f64)> = None;
    for i in span(lo[0], hi[0]) {
        for j in span(lo[1], hi[1]) {
            let at = [i as f64 * step, j as f64 * step];
            if !inside(outer, at)
                || drawn
                    .iter()
                    .any(|other| holds_out(other) && inside(other, at))
            {
                continue;
            }
            let clear = drawn
                .iter()
                .map(|points| distance_to(points, at))
                .fold(f64::INFINITY, f64::min);
            let off = length_of(at[0] - centre[0], at[1] - centre[1]);
            if best.is_none_or(|(_, was, was_off)| clear > was || (clear == was && off < was_off)) {
                best = Some((at, clear, off));
            }
        }
    }
    best.filter(|(_, clear, _)| *clear > 0.0)
        .map(|(at, clear, _)| (Point2::from_array(at), clear))
}

/// **A round grid step near `about`**, in metres: 1, 2 or 5 times a
/// power of ten of `unit`, at most `about`.
fn round_step(about: f64, unit: f64) -> f64 {
    let in_unit = about / unit;
    if !(in_unit.is_finite() && in_unit > 0.0) {
        return unit;
    }
    let mut decade = 1.0;
    while decade * 10.0 <= in_unit {
        decade *= 10.0;
    }
    while decade > in_unit {
        decade /= 10.0;
    }
    let mantissa = [5.0, 2.0, 1.0]
        .into_iter()
        .find(|&each| each * decade <= in_unit)
        .unwrap_or(1.0);
    mantissa * decade * unit
}

/// The length of `(dx, dy)`.
fn length_of(dx: f64, dy: f64) -> f64 {
    (dx.powi(2) + dy.powi(2)).sqrt()
}

/// `value` rounded down to a whole number of `step`s, at least one; a
/// quotient a rounding short of whole counts as whole.
fn round_down(value: f64, step: f64) -> f64 {
    ((value / step + 1e-9).floor() * step).max(step)
}

/// **The largest round size at most `value`**: a whole number of
/// `step`s where one fits, else 1, 2 or 5 times a power of ten of
/// `unit` ([`round_step`]). `None` below a hundredth of `step`, a size
/// too small to see beside the loops the grid was laid over: no room.
fn round_within(value: f64, step: f64, unit: f64) -> Option<f64> {
    if !(value.is_finite() && value >= 0.01 * step) {
        return None;
    }
    Some(if value >= step {
        round_down(value, step)
    } else {
        round_step(value, unit)
    })
}

/// A closed polyline's signed area.
fn polygon_area(points: &[[f64; 2]]) -> f64 {
    let n = points.len();
    0.5 * (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
}

/// Whether `at` is inside the closed polyline `points` (even-odd).
fn inside(points: &[[f64; 2]], at: [f64; 2]) -> bool {
    let n = points.len();
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (points[i], points[(i + 1) % n]);
        if (a[1] > at[1]) != (b[1] > at[1]) {
            let x = a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if at[0] < x {
                odd = !odd;
            }
        }
    }
    odd
}

/// The distance from `at` to the closed polyline `points`.
fn distance_to(points: &[[f64; 2]], at: [f64; 2]) -> f64 {
    let n = points.len();
    (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.powi(2) + dy.powi(2);
            let t = if length > 0.0 {
                (((at[0] - a[0]) * dx + (at[1] - a[1]) * dy) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            length_of(at[0] - a[0] - t * dx, at[1] - a[1] - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

/// **The chain a traced profile starts as**, and the row the trace's
/// steps follow: from the frame's origin heading `+y` onto the trace,
/// on along it a leg, and home — a triangle whichever way the trace
/// heads. The leg is a quarter ([`sketch::SCALED_SHARE`]) of the longer
/// side of the box around the trace as the form shows it (`shown`), at
/// one figure of `unit`, and [`sketch::NOTHING_DRAWN`] where it shows
/// none. Every number is the editor's to change once the profile is in.
pub(crate) fn traced_template(
    shown: Option<&SketchTrace>,
    unit: pncad::quantity::LengthUnit,
) -> (Vec<Step<f64>>, usize) {
    let leg = shown
        .and_then(|trace| {
            sketch::span(trace.marks.marks.iter().map(|mark| {
                let at = [mark.at.x, mark.at.y];
                [at, at]
            }))
        })
        .and_then(sketch::longer_side)
        .map_or(sketch::NOTHING_DRAWN, |side| sketch::SCALED_SHARE * side);
    (
        vec![
            Step::Start(Point2::origin()),
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::Line(crate::props::one_figure(
                leg,
                unit,
                crate::props::Rounding::Nearest,
            )),
            Step::LineTo(Target::Start),
        ],
        1,
    )
}

/// **A face's trace as the traced path's form shows it**: the latches
/// it was read for, the evaluation it was read against, and what the
/// read said.
#[derive(Debug)]
pub(crate) struct TraceShown {
    plane: FaceSelection,
    face: FaceSelection,
    against: Weak<Evaluation<f64>>,
    /// The trace's points, or why it shows none.
    pub(crate) read: Result<SketchTrace, SketchTraceFault>,
}

/// Why a creation form's commit did not produce an op.
///
/// Two faults reach one button: a seat a tool still needs, and a draft
/// the literal door refuses. They are separate types because they are
/// separate facts — one is about the picks, one about the numbers — and
/// this carries them to the status line without flattening either into
/// a string at the raising site.
#[derive(Debug)]
pub(crate) enum CommitFault {
    /// A pick the commit needs is not held, or not read yet.
    Seat(SeatError),
    /// The match is not stated, or not one the loft builds by: what is
    /// still asked for, the match row saying the rest.
    Unmatched(String),
    /// The measure chosen is not taken over what the seats hold, or not
    /// known to be yet.
    Unmeasured(crate::combine::Unmeasured),
    /// A count's field shows text it refused.
    Unentered {
        /// What the form calls the count.
        field: &'static str,
        /// The text.
        text: String,
    },
    /// A draft field is not a value a literal may hold.
    Dimension(DimensionError),
    /// A profile draft is not a program's shape.
    Program(RecordedProgramError),
    /// A traced path does not lower.
    Traced(sketch::TracedLoopError),
    /// The session would refuse the press, or refused what a default is
    /// read off (a pattern's spacing, measured off its body).
    Refused(Arc<Refusal>),
    /// A pattern row's default spacing could not be written.
    Spacing(crate::combine::RowSpacingFault),
    /// What a default or a check is read off has no result yet.
    Waits(crate::nodes::Waits),
}

impl CommitFault {
    /// **Whether the commit is withheld over this fault** before the
    /// click: a pick, a reading or a count it waits for, one that rules
    /// the choice out, or the session's refusal of the press. A literal the
    /// click would be refused over is said at the click.
    pub(crate) fn withholds(&self) -> bool {
        match self {
            Self::Seat(_)
            | Self::Unmatched(_)
            | Self::Unmeasured(_)
            | Self::Unentered { .. }
            | Self::Refused(_)
            | Self::Waits(_) => true,
            Self::Dimension(_) | Self::Program(_) | Self::Traced(_) | Self::Spacing(_) => false,
        }
    }

    /// **Its sentence where the commit is withheld over it, and how loud**:
    /// a refusal of what is picked in a refusal's tone, and what the form
    /// asks for or waits for in the form's own.
    pub(crate) fn withheld_said(&self, by: Speaker<'_>) -> (Sentence, Tone) {
        match self {
            Self::Refused(refusal) => (
                refusal.withheld_said(by),
                match **refusal {
                    Refusal::StepClear(crate::combine::StepClearFault::Waits(_)) => Tone::Advisory,
                    _ => Tone::Actionable,
                },
            ),
            Self::Waits(waits) => (pncad::document::Said(waits, by).sentence(), Tone::Advisory),
            _ => (self.to_string().into(), Tone::Advisory),
        }
    }
}

impl From<SeatError> for CommitFault {
    fn from(error: SeatError) -> Self {
        Self::Seat(error)
    }
}

impl From<RecordedProgramError> for CommitFault {
    fn from(error: RecordedProgramError) -> Self {
        Self::Program(error)
    }
}

impl From<crate::combine::RowSpacingFault> for CommitFault {
    fn from(fault: crate::combine::RowSpacingFault) -> Self {
        Self::Spacing(fault)
    }
}

impl From<crate::nodes::Waits> for CommitFault {
    fn from(waits: crate::nodes::Waits) -> Self {
        Self::Waits(waits)
    }
}

impl From<Arc<Refusal>> for CommitFault {
    fn from(refusal: Arc<Refusal>) -> Self {
        Self::Refused(refusal)
    }
}

impl From<DimensionError> for CommitFault {
    fn from(error: DimensionError) -> Self {
        Self::Dimension(error)
    }
}

impl std::fmt::Display for CommitFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Seat(error) => error.fmt(f),
            Self::Unmatched(why) => f.write_str(why),
            Self::Unmeasured(why) => why.fmt(f),
            Self::Unentered { field, text } => f.write_str(&unentered(field, text)),
            Self::Dimension(error) => error.fmt(f),
            Self::Program(error) => error.fmt(f),
            Self::Traced(error) => error.fmt(f),
            Self::Refused(refusal) => refusal.fmt(f),
            Self::Spacing(fault) => fault.fmt(f),
            Self::Waits(waits) => waits.fmt(f),
        }
    }
}

/// **What a button over a count waits for** while the count's field,
/// called `field`, shows `text`, which it refused.
pub(crate) fn unentered(field: &str, text: &str) -> String {
    format!(
        "“{text}” is not entered at {field}: type a count it takes, or Escape there puts back the \
         one held"
    )
}

/// What the traced path's count is called on its row.
pub(crate) const TO_CROSSING: &str = "to crossing";

/// **The crossing the traced path of `tool` runs to**, where it traces a
/// face.
pub(crate) fn crossing_of(tool: &OnFaceTool) -> Option<CountOf> {
    Some(CountOf::Crossing(tool.trace()?.face().clone()))
}

/// Each fault's words; a refusal's through [`crate::nodes::said`].
impl crate::nodes::Plain for CommitFault {}

/// **A form's latch row, said**: the held pick by `by` ([`HeldPick`]) and
/// over the document `landed`, a
/// node `by` no longer holds as the latch kept it; the empty pick's one
/// spelling ([`crate::seats::NONE_PICKED`]) while nothing is held.
pub(crate) fn latch_said(
    held: Option<&HeldPick>,
    by: Speaker<'_>,
    landed: Option<&Doc<ProfileProgram>>,
) -> String {
    held.map_or_else(
        || crate::seats::NONE_PICKED.to_owned(),
        |held| crate::nodes::said_landed(landed, &pncad::document::Said(held, by).sentence()),
    )
}

#[cfg(test)]
impl Drafts {
    /// The value field whose text was refused last, of those that hold one.
    pub(crate) fn refused_value(&self) -> Option<(RecipeNodeId, SlotId)> {
        self.values.0.last().map(|(of, _)| *of)
    }

    /// Its text, or none.
    pub(crate) fn refused_text(&self) -> &str {
        self.values.0.last().map_or("", |(_, text)| text)
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use editor_core::test_support::evaluate;
    use pncad::document::{
        CancelToken, Dimension, Doc, DocEdit, EvalOptions, Formula, LoopProgram, Node,
        ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, StepArg,
    };
    use pncad::geom_core::{Point2, Tol};
    use pncad::profile::{ArcData, Step, Target};

    use pncad::prelude::{CapEnd, EntityKind, StableName};

    use super::{Drafts, Edited, RowEdit, StepsEdit};
    use crate::forms::ShapeKind;
    use crate::loss::Goes;
    use crate::props::Notation;
    use crate::session::FaceSelection;
    use crate::session::{Selection, SessionOp};
    use crate::sketch;
    use crate::test_support::{inserted, try_edited, try_inserted};
    use crate::tools::{ToolKind, Tools, Way};

    /// A rename draft survives only while its own node's field shows.
    #[test]
    fn a_rename_draft_is_dropped_when_the_pane_moves_off_its_node() {
        let (typed_for, other) = (RecipeNodeId::new(0, 3), RecipeNodeId::new(0, 4));
        let mut drafts = Drafts {
            label_text: Some((typed_for, "lid".to_owned())),
            ..Drafts::default()
        };
        drafts.rename_shown_for(Some(typed_for));
        assert!(drafts.label_text.is_some(), "kept while its node shows");
        drafts.rename_shown_for(Some(other));
        assert_eq!(drafts.label_text, None, "dropped on another node");
        drafts.label_text = Some((typed_for, "lid".to_owned()));
        drafts.rename_shown_for(None);
        assert_eq!(drafts.label_text, None, "dropped with no node shown");
    }

    /// **A replaced document takes every draft that names something in
    /// it, and leaves the chrome**: every field of [`Drafts`] set off its
    /// default, then each one read after the door — the kept ones as
    /// set, the dropped ones empty.
    #[test]
    fn a_replaced_document_keeps_only_the_chrome() {
        use crate::blend::BlendKindChoice;
        use crate::combine::{AssertionMeasure, PatternOutputChoice};
        use crate::forms::PatternLayoutChoice;
        use pncad::document::{
            Coord, Dimension, Operand, ProfileProgram, SlotId, TargetAxis, VarId, VarName,
        };
        let node = RecipeNodeId::new(0, 3);
        let face = FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node,
                path: vec![editor_core::test_support::synthetic_cap(CapEnd::Start)],
            },
            node,
            body: 0,
        };
        let gesture = sketch::TraceGesture {
            sense: pncad::document::TraceSense::Against,
            ..sketch::TraceGesture::default()
        };
        let notice = super::Dropped {
            lost: super::Lost::Changes {
                said: "Profile".to_owned(),
                editor: super::Editor::Profile,
            },
            why: super::DropWhy::Undo,
        };
        let mut drafts = Drafts {
            // Chrome.
            delta_text: Some("0.1".to_owned()),
            new_variable_open: true,
            new_variable_name: "zz".to_owned(),
            new_variable_dimension: Some(Dimension::Length),
            new_doc_name: Some("next".to_owned()),
            trace_gesture: gesture,
            pattern_kind: PatternLayoutChoice::Circular,
            pattern_output: PatternOutputChoice::Fused,
            part_instance: 3,
            blend_kind: BlendKindChoice::Chamfer,
            assertion_measure: AssertionMeasure::Gap,
            dropped: vec![notice.clone()],
            // Held about the document.
            values: super::Refused(vec![((node, SlotId::Distance), "zz/2".to_owned())]),
            name_draft: Some(super::NameDraft {
                node,
                slot: SlotId::Distance,
                var: VarId::new(0, 5),
                share: false,
                text: "depth".to_owned(),
            }),
            new_variable_offer: Some(super::VariableOffer {
                name: VarName::from_static("zz"),
                asked: None,
            }),
            reentry: Some(super::EntryField::Variable(VarId::new(0, 5))),
            variable_text: super::Refused(vec![((VarId::new(0, 5), None), "zz".to_owned())]),
            variable_focus: Some(super::VariableFocus::Var(VarId::new(0, 5))),
            placement_fields: super::PlacementFields {
                refused: super::Refused(vec![(
                    super::PlacementField::Value(<Coord<Operand>>::slide(TargetAxis::X)),
                    "5 deg".to_owned(),
                )]),
                dragged: None,
            },
            placement_value_door: Some(pncad::document::SpokenNode::absent(node).into()),
            trace_shown: Some(super::TraceShown {
                plane: face.clone(),
                face,
                against: std::sync::Weak::new(),
                read: Err(crate::session::SketchTraceFault::Unevaluated),
            }),
            steps_edit: Some(StepsEdit::load(
                (node, sketch::ReadAs::Loops),
                ProfileProgram {
                    loops: Vec::new(),
                    ids: Vec::new(),
                    on: None,
                },
                "Profile".to_owned(),
            )),
            label_text: Some((node, "lid".to_owned())),
            ..Drafts::default()
        };
        drafts
            .creation_labels
            .insert("extrude", "plinth".to_owned());
        drafts.document_replaced();

        assert_eq!(drafts.delta_text.as_deref(), Some("0.1"), "the δ field");
        assert_eq!(
            (
                drafts.new_variable_open,
                drafts.new_variable_name.as_str(),
                drafts.new_variable_dimension,
            ),
            (true, "zz", Some(Dimension::Length)),
            "the add-variable form"
        );
        assert_eq!(drafts.new_doc_name.as_deref(), Some("next"), "New…");
        assert_eq!(drafts.trace_gesture, gesture, "the trace's branches");
        assert_eq!(
            (
                drafts.pattern_kind,
                drafts.pattern_output,
                drafts.part_instance,
                drafts.blend_kind,
                drafts.assertion_measure,
            ),
            (
                PatternLayoutChoice::Circular,
                PatternOutputChoice::Fused,
                3,
                BlendKindChoice::Chamfer,
                AssertionMeasure::Gap,
            ),
            "the forms' choices"
        );
        assert_eq!(
            drafts.creation_labels.get("extrude").map(String::as_str),
            Some("plinth"),
            "a create form's typed label"
        );
        assert_eq!(drafts.dropped, [notice], "a drop not yet said");

        assert_eq!(
            (drafts.refused_value(), drafts.refused_text()),
            (None, ""),
            "the refused text"
        );
        assert_eq!(drafts.name_draft, None, "the naming field");
        assert_eq!(drafts.new_variable_offer, None, "the offer");
        assert_eq!(drafts.reentry, None, "a text to enter again");
        assert!(drafts.variable_text.is_empty(), "a variable's refused text");
        assert_eq!(drafts.variable_focus, None, "the row to focus");
        assert!(
            drafts.placement_fields == super::PlacementFields::default()
                && drafts.placement_value_door.is_none(),
            "the placement editor's fields"
        );
        assert!(drafts.trace_shown.is_none(), "the trace shown");
        assert!(drafts.steps_edit.is_none(), "the profile editor's draft");
        assert_eq!(drafts.label_text, None, "the rename");
    }

    /// A landed creation spends the label draft of the kind it minted,
    /// and only that kind's.
    #[test]
    fn a_landed_creation_spends_its_kinds_label_draft() {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("drafts-creation-landed", tol);
        let mut drafts = Drafts::default();
        drafts
            .creation_labels
            .insert("Profile", "sketch".to_owned());
        drafts.creation_labels.insert("Extrude", "plate".to_owned());
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops: Vec::new(),
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        drafts.creation_landed(&doc, Some(profile));
        assert_eq!(
            drafts.creation_labels.keys().copied().collect::<Vec<_>>(),
            vec!["Extrude"],
            "the profile's draft is spent, the extrude's kept"
        );
    }

    /// Blank clears; a label is kept as typed; a text the rule refuses
    /// is refused.
    #[test]
    fn a_label_field_reads_blank_as_clear_and_holds_the_rest_to_the_rule() {
        assert_eq!(super::label_typed(" \t "), Ok(None));
        assert_eq!(
            super::label_typed("\u{200b}"),
            Ok(None),
            "a field of a zero-width space shows nothing, so it clears"
        );
        assert_eq!(
            super::label_typed(" lid ").map(|label| label.map(|l| l.as_str().to_owned())),
            Ok(Some(" lid ".to_owned()))
        );
        assert!(matches!(
            super::label_typed("a\u{7}b"),
            Err(pncad::document::LabelFault::Control { at: 1, .. })
        ));
    }

    fn rev_circle(cx: f64, cy: f64, r: f64) -> Vec<[f64; 2]> {
        (0..64)
            .map(|i| {
                let t = f64::from(i) * core::f64::consts::TAU / 64.0;
                [cx + r * t.cos(), cy + r * t.sin()]
            })
            .collect()
    }

    fn rev_rect(cx: f64, cy: f64, w: f64, h: f64) -> Vec<[f64; 2]> {
        vec![
            [cx - w / 2.0, cy - h / 2.0],
            [cx + w / 2.0, cy - h / 2.0],
            [cx + w / 2.0, cy + h / 2.0],
            [cx - w / 2.0, cy + h / 2.0],
        ]
    }

    /// distance from p to closed polyline
    fn rev_dist(points: &[[f64; 2]], p: [f64; 2]) -> f64 {
        super::distance_to(points, p)
    }

    /// The circle placed among `drawn`, `None` where there is no room.
    fn rev_try_place(drawn: &[Vec<[f64; 2]>], like: Option<f64>) -> Option<(f64, f64, f64, bool)> {
        let (steps, took) = super::template_steps(
            ShapeKind::Circle,
            super::TemplateRoom {
                drawn,
                like,
                unit: pncad::quantity::MM.def(),
            },
        )?;
        let [Step::Circle { centre, radius }] = steps.as_slice() else {
            panic!("{steps:?}")
        };
        Some((centre.x, centre.y, *radius, took))
    }

    fn rev_place(drawn: &[Vec<[f64; 2]>], like: Option<f64>) -> (f64, f64, f64, bool) {
        let (steps, took) = super::template_steps(
            ShapeKind::Circle,
            super::TemplateRoom {
                drawn,
                like,
                unit: pncad::quantity::MM.def(),
            },
        )
        .expect("room for a circle");
        let [Step::Circle { centre, radius }] = steps.as_slice() else {
            panic!("{steps:?}")
        };
        (centre.x, centre.y, *radius, took)
    }

    /// REVIEW: a tight ring: is the new circle clear of every loop?
    #[test]
    fn rev_a_tight_room_gets_a_circle_that_fits_or_none() {
        let drawn = vec![
            rev_rect(0.0, 0.0, 0.08, 0.05),
            rev_rect(0.0, 0.0, 0.076, 0.046),
        ];
        let (x, y, r, _) = rev_place(&drawn, None);
        let clear = drawn
            .iter()
            .map(|l| rev_dist(l, [x, y]))
            .fold(f64::INFINITY, f64::min);
        assert!(
            r < clear,
            "circle at ({x}, {y}) r {r} crosses a loop {clear} away"
        );
        // No room at all: a hole filling the outline but for a gap
        // narrower than any grid spot.
        let full = vec![
            rev_rect(0.0, 0.0, 0.08, 0.05),
            rev_rect(0.0, 0.0, 0.07998, 0.04998),
        ];
        let placed = rev_try_place(&full, None);
        assert_eq!(placed, None, "no room: no circle");
    }

    /// **A loop added while the preview draws nothing is placed among
    /// the last preview's loops and the rows' own shapes**, which draw
    /// the outline and the hole twice: the copy of the outline is not a
    /// hole, and the circle lands inside it, clear of the hole.
    #[test]
    fn a_loop_placed_among_the_outline_drawn_twice_lands_inside_it() {
        let drawn = vec![
            rev_rect(0.0, 0.0, 0.08, 0.05),
            rev_circle(0.0, 0.0, 0.012),
            rev_rect(0.0, 0.0, 0.08, 0.05),
            rev_circle(0.0, 0.0, 0.012),
        ];
        let (x, y, r, _) = rev_place(&drawn, None);
        let clear = drawn
            .iter()
            .map(|l| rev_dist(l, [x, y]))
            .fold(f64::INFINITY, f64::min);
        assert!(
            super::inside(&drawn[0], [x, y]),
            "inside the outline: ({x}, {y})"
        );
        assert!(
            !super::inside(&drawn[1], [x, y]),
            "outside the hole: ({x}, {y})"
        );
        assert!(r < clear, "clear: ({x}, {y}) r {r}, {clear} away");
    }

    /// REVIEW: an L-shaped outline: inside, clear.
    #[test]
    fn rev_an_l_outline_gets_a_circle_inside() {
        let l = vec![
            [0.0, 0.0],
            [0.06, 0.0],
            [0.06, 0.02],
            [0.02, 0.02],
            [0.02, 0.06],
            [0.0, 0.06],
        ];
        let drawn = vec![l.clone()];
        let (x, y, r, _) = rev_place(&drawn, None);
        assert!(super::inside(&l, [x, y]), "inside the L: ({x},{y})");
        assert!(r < rev_dist(&l, [x, y]), "clear: ({x},{y}) r {r}");
        // with a 4mm like
        let (x, y, r, took) = rev_place(&drawn, Some(0.004));
        assert!(
            super::inside(&l, [x, y]) && r < rev_dist(&l, [x, y]),
            "({x},{y}) r {r} {took}"
        );
    }

    /// REVIEW: a circular outline with an off-centre hole.
    #[test]
    fn rev_a_round_outline_with_a_hole() {
        let outer = rev_circle(0.0, 0.0, 0.03);
        let hole = rev_circle(0.0, 0.0, 0.01);
        let drawn = vec![outer.clone(), hole.clone()];
        for like in [None, Some(0.004), Some(0.02)] {
            let (x, y, r, took) = rev_place(&drawn, like);
            let clear = drawn
                .iter()
                .map(|l| rev_dist(l, [x, y]))
                .fold(f64::INFINITY, f64::min);
            assert!(
                super::inside(&outer, [x, y]) && !super::inside(&hole, [x, y]),
                "{like:?} ({x},{y})"
            );
            assert!(
                r < clear,
                "{like:?}: ({x},{y}) r {r} clear {clear} took {took}"
            );
            eprintln!("round {like:?}: ({x},{y}) r {r} took {took}");
        }
    }

    /// REVIEW: two outer boundaries side by side: inside the bigger, clear of the smaller.
    #[test]
    fn rev_two_outers() {
        let big = rev_rect(-0.03, 0.0, 0.04, 0.04);
        let small = rev_rect(0.03, 0.0, 0.03, 0.03);
        let drawn = vec![small.clone(), big.clone()];
        let (x, y, r, _) = rev_place(&drawn, None);
        assert!(super::inside(&big, [x, y]), "({x},{y})");
        assert!(r < rev_dist(&big, [x, y]), "({x},{y}) r {r}");
        eprintln!("two outers: ({x},{y}) r {r}");
    }

    /// REVIEW: the place written in mm reads as round mm.
    #[test]
    fn rev_grid_spots_are_round_in_the_unit_at_the_bits() {
        let drawn = vec![rev_rect(0.0, 0.0, 0.08, 0.05), rev_circle(0.0, 0.0, 0.0125)];
        let (x, y, r, _) = rev_place(&drawn, None);
        for v in [x, y, r] {
            let shortest = format!("{}", v / 0.001);
            eprintln!("{v} m -> {shortest} mm");
        }
    }

    /// **A circle added to a plate with a hole lands inside the plate,
    /// clear of the hole, at round millimetres**, with the radius of
    /// the last circle; and with no circle to copy, at a radius that
    /// fits there.
    #[test]
    fn a_new_circle_is_put_inside_the_outline_clear_of_the_others() {
        let outline = vec![
            [-0.04, -0.025],
            [0.04, -0.025],
            [0.04, 0.025],
            [-0.04, 0.025],
        ];
        let hole: Vec<[f64; 2]> = (0..64)
            .map(|i| {
                let t = f64::from(i) * core::f64::consts::TAU / 64.0;
                [0.0125 * t.cos(), 0.0125 * t.sin()]
            })
            .collect();
        let drawn = vec![outline, hole];
        for (like, took) in [(Some(0.0025), true), (None, false)] {
            let (steps, copied) = super::template_steps(
                ShapeKind::Circle,
                super::TemplateRoom {
                    drawn: &drawn,
                    like,
                    unit: pncad::quantity::MM.def(),
                },
            )
            .expect("room in the plate");
            let [Step::Circle { centre, radius }] = steps.as_slice() else {
                panic!("one circle: {steps:?}");
            };
            assert_eq!(
                copied, took,
                "{like:?}: whether the radius was the last circle's"
            );
            if let Some(like) = like {
                assert_eq!(
                    *radius, like,
                    "the last circle's radius fits, so it is taken"
                );
            }
            assert!(
                centre.x.abs() + radius < 0.04 && centre.y.abs() + radius < 0.025,
                "{like:?}: inside the plate: {centre:?} r {radius}"
            );
            assert!(
                centre.x.hypot(centre.y) > 0.0125 + radius,
                "{like:?}: clear of the hole: {centre:?} r {radius}"
            );
            let placed = like.map_or(*radius, |_| 0.0);
            for value in [centre.x, centre.y, placed] {
                let mm = value / 0.001;
                assert!(
                    (mm - mm.round()).abs() < 1e-9,
                    "{like:?}: {value} is round in mm"
                );
            }
        }
    }

    /// **An ellipse added starts as one that validates**, drawn whole,
    /// and beside a drawn loop it stands inside the outline, clear of
    /// the hole.
    #[test]
    fn an_added_ellipse_is_whole_and_inside_the_outline() {
        let placed = |drawn: &[Vec<[f64; 2]>]| {
            let room = super::TemplateRoom {
                drawn,
                like: Some(0.0025),
                unit: pncad::quantity::MM.def(),
            };
            super::template_steps(ShapeKind::Ellipse, room).expect("room for one")
        };
        let (steps, took) = placed(&[]);
        assert!(!took, "no radius was taken");
        let preview = sketch::preview(sketch::profile_plane(), &[steps], Tol::witness(), 1.0e-4)
            .expect("one ellipse previews");
        assert!(preview.loops[0].end.is_whole(), "drawn whole");
        assert!(preview.invalid.is_none(), "{:?}", preview.invalid);

        let drawn = [
            rev_rect(0.0, 0.0, 0.08, 0.05),
            rev_rect(0.0, 0.0, 0.03, 0.02),
        ];
        let (steps, _) = placed(&drawn);
        let [Step::Ellipse { centre, a, b, .. }] = steps[..] else {
            panic!("one ellipse: {steps:?}");
        };
        assert!(a > b && b > 0.0, "{a} by {b}");
        for lp in &drawn {
            let clear = rev_dist(lp, centre.to_array());
            assert!(
                a < clear,
                "{a} about {centre:?} reaches a loop {clear} away"
            );
        }
    }

    /// A 40 × 20 mm rectangle with two circle templates moved apart:
    /// the preview draws three whole loops in description order, each
    /// hole's polyline on its own circle, and validation passes —
    /// containment makes the two circles holes.
    #[test]
    fn template_loops_preview_each_and_their_holes() {
        let tol = Tol::witness();
        let chord = 1.0e-4;
        let holes = [[-0.01, 0.0], [0.01, 0.0]];
        let mut loops = vec![vec![Step::Rectangle {
            centre: Point2::origin(),
            width: 0.04,
            height: 0.02,
        }]];
        for centre in holes {
            let (mut hole, _) = super::template_steps(
                ShapeKind::Circle,
                super::TemplateRoom {
                    drawn: &[],
                    like: None,
                    unit: pncad::quantity::M.def(),
                },
            )
            .expect("nothing drawn: room everywhere");
            if let [Step::Circle { centre: at, .. }] = hole.as_mut_slice() {
                *at = Point2::from_array(centre);
            }
            loops.push(hole);
        }
        let preview = sketch::preview(sketch::profile_plane(), &loops, tol, chord)
            .expect("the plate with two holes previews");
        assert_eq!(preview.loops.len(), 3, "the outer and both holes are drawn");
        assert!(
            preview.invalid.is_none(),
            "two holes inside the outer validate: {:?}",
            preview.invalid
        );
        for (drawn, centre) in preview.loops[1..].iter().zip(holes) {
            assert!(drawn.end.is_whole(), "a hole is drawn whole");
            assert!(
                drawn.points.iter().all(|p| {
                    let r = (p[0] - centre[0]).hypot(p[1] - centre[1]);
                    (r - 0.5 * sketch::NOTHING_DRAWN).abs() < 1e-9
                }),
                "the hole at {centre:?} is drawn on its own circle: {:?}",
                drawn.points
            );
        }
    }

    /// **A traced profile's leg is a quarter of the trace shown**, at one
    /// figure, and a centimetre with none shown.
    #[test]
    fn a_traced_profiles_leg_is_read_off_the_trace() {
        use pncad::geom_core::Vec2;
        use pncad::trace::{TraceMark, TraceMarks};
        let trace = |side: f64| crate::session::SketchTrace {
            marks: TraceMarks {
                marks: [[-0.5 * side, 0.0], [0.5 * side, 0.1 * side]]
                    .map(|at| TraceMark {
                        at: Point2::from_array(at),
                        tangent: Vec2::new(1.0, 0.0),
                    })
                    .to_vec(),
                refused: 0,
            },
            plane: None,
        };
        for (shown, want) in [(None, 0.01), (Some(0.08), 0.02), (Some(0.003), 0.0008)] {
            let shown = shown.map(trace);
            let (steps, _) = super::traced_template(shown.as_ref(), pncad::quantity::MM);
            assert!(
                matches!(steps[2], Step::Line(leg) if (leg - want).abs() < 1e-15),
                "{want}: {steps:?}"
            );
        }
    }

    /// A document holding one 10 mm square path loop
    /// ([`crate::test_support::square_path`]), lowered in the default
    /// notation.
    /// Answers the document, fresh drafts, and the profile node.
    fn authored_as_a_square() -> (Doc<ProfileProgram>, Drafts, RecipeNodeId) {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("drafts-edit", tol);
        let loops = vec![
            sketch::path_program(
                &crate::test_support::square_path(),
                Notation::DEFAULT,
                &|_, _| None,
            )
            .expect("the square lowers")
            .into(),
        ];
        let node = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, tol).expect("the square is a profile");
        (doc, Drafts::default(), profile)
    }

    /// **Text whose field goes with its node is let go of and answered**,
    /// for every field that `Drafts` keeps the text of, and text whose
    /// field stands is kept. Red where a field is left out, or where a
    /// name nobody changed is said.
    #[test]
    fn text_goes_with_what_its_field_was_of() {
        use pncad::document::{SlotId, VarId, VarName};
        let (doc, mut drafts, profile) = authored_as_a_square();
        let before = Doc::empty_derived("drafts-edit-before", Tol::witness());
        let var = VarId::new(0, 3);
        let mut typed = |rename: &str| {
            drafts
                .values
                .refuse((profile, SlotId::Distance), "3 furlongs".to_owned());
            drafts.name_draft = Some(super::NameDraft {
                node: profile,
                slot: SlotId::Distance,
                var,
                share: true,
                text: "depth".to_owned(),
            });
            drafts.rename_draft = Some(super::RenameDraft {
                var,
                seeded: Some(VarName::from_static("width")),
                text: rename.to_owned(),
            });
            drafts.label_text = Some((profile, "post".to_owned()));
            let was = drafts.typed_for(&doc);
            let gone = drafts.fields_gone(was, false, &before);
            gone.into_iter().map(|gone| gone.text).collect::<Vec<_>>()
        };
        assert_eq!(typed("breadth"), ["3 furlongs", "depth", "breadth", "post"]);
        assert_eq!(typed("width"), ["3 furlongs", "depth", "post"]);
        drafts
            .values
            .refuse((profile, SlotId::Distance), "3 furlongs".to_owned());
        drafts.label_text = Some((profile, "post".to_owned()));
        let was = drafts.typed_for(&doc);
        assert_eq!(drafts.fields_gone(was, true, &doc), []);
        assert!(drafts.refused_value().is_some() && drafts.label_text.is_some());
    }

    /// **What a draft says it would lose**: each text typed and not
    /// committed, a rename only where it differs from the name.
    #[test]
    fn typed_texts_would_be_lost() {
        use pncad::document::{Coord, SlotId, TargetAxis, VarId, VarName};
        let (doc, mut drafts, profile) = authored_as_a_square();
        let mut tools = Tools::new();
        tools.open(ToolKind::Boolean);
        let typed = |drafts: &Drafts, goes| -> Vec<String> {
            let texts = drafts.typed_texts(goes, &tools, &doc);
            texts.into_iter().map(str::to_owned).collect()
        };
        drafts.steps_edit(&doc, profile).expect("held");
        assert!(typed(&drafts, Goes::Document).is_empty());

        let var = VarId::new(0, 3);
        let named = VarName::from_static("width");
        let rename = |text: &str| super::RenameDraft {
            var,
            seeded: Some(named.clone()),
            text: text.to_owned(),
        };
        drafts.rename_draft = Some(rename("width"));
        assert!(typed(&drafts, Goes::Document).is_empty(), "the name it has");
        drafts
            .values
            .refuse((profile, SlotId::Distance), "3 furlongs".to_owned());
        drafts.name_draft = Some(super::NameDraft {
            node: profile,
            slot: SlotId::Distance,
            var,
            share: false,
            text: "depth".to_owned(),
        });
        drafts.rename_draft = Some(rename("breadth"));
        drafts.label_text = Some((profile, "post".to_owned()));
        drafts.placement_fields.refused = super::Refused(vec![(
            super::PlacementField::Value(Coord::slide(TargetAxis::X)),
            "5 deg".to_owned(),
        )]);
        assert_eq!(
            typed(&drafts, Goes::Document),
            ["3 furlongs", "depth", "breadth", "post", "5 deg"]
        );
        drafts.new_variable_name = "gap".to_owned();
        drafts.creation_labels.insert("Extrude", "rod".to_owned());
        drafts.creation_labels.insert("Union", "plate".to_owned());
        drafts.new_doc_name = Some("next".to_owned());
        drafts.delta_text = Some("0.1".to_owned());
        assert_eq!(
            typed(&drafts, Goes::Document).len(),
            5,
            "the forms outlive the document"
        );
        assert_eq!(
            typed(&drafts, Goes::Everything)[5..],
            ["gap", "plate", "next"],
            "the label of the open tool alone"
        );
        // Waiting behind the placement editor, the tool shows no field,
        // and its label would be lost as an open one's is.
        let mut waits = Tools::new();
        waits.open(ToolKind::Boolean);
        let said = |tools: &Tools| -> Vec<String> {
            let texts = drafts.typed_texts(Goes::Everything, tools, &doc);
            texts.into_iter().map(str::to_owned).collect()
        };
        let open = said(&waits);
        let _ = waits.edit_in_the_way(|tools| {
            tools.open(ToolKind::Place);
            None
        });
        assert!(waits.boolean().is_none(), "premise: the editor is open");
        assert_eq!(said(&waits), open, "the waiting tool's label");
        // Each typed back to what its field showed, or the document says.
        let had = drafts.creation_labels.clone();
        let proposed = crate::nodes::proposed_label(&doc, "Union").expect("proposed");
        drafts
            .creation_labels
            .insert("Union", proposed.as_str().to_owned());
        assert_eq!(typed(&drafts, Goes::Everything)[5..], ["gap", "next"]);
        drafts.creation_labels = had;
        drafts.label_text = Some((
            profile,
            doc.label(profile)
                .map_or_else(String::new, |label| label.as_str().to_owned()),
        ));
        drafts.placement_fields.refused = super::Refused::default();
        assert_eq!(
            typed(&drafts, Goes::Document),
            ["3 furlongs", "depth", "breadth"]
        );
        drafts.document_replaced();
        assert!(
            typed(&drafts, Goes::Document).is_empty(),
            "all of them go with it"
        );
        assert_eq!(
            typed(&drafts, Goes::Everything),
            ["gap", "plate", "next"],
            "and the forms' stay"
        );
        drafts.offer_variable(VarName::from_static("zz"), None);
        assert_eq!(
            typed(&drafts, Goes::Everything),
            ["plate", "next"],
            "a name offered is not typed"
        );
    }

    /// **An offer is for the text that asked, while it stands where it was
    /// typed**: at every kind of field, typing over it, another field
    /// holding the same text, the field's own node, variable, copy or mate
    /// row gone, and another name in the form each leave it for nothing.
    #[test]
    fn an_offer_enters_only_a_text_that_stands_where_it_was_typed() {
        use super::{Asked, EntryField, PlacementField};
        use crate::placement::{PlaceDoor, RowKey};
        use pncad::document::{Coord, Operand, SlotId, TargetAxis, VarId, VarName};

        let empty = Doc::empty(
            pncad::document::DocumentId::derive("nothing"),
            pncad::tolerance::witness(),
        );
        let zz = VarName::from_static("zz");
        let (node, slot) = (RecipeNodeId::new(0, 1), SlotId::Distance);
        let door = |placement| PlaceDoor {
            placement,
            base: crate::session::PlacementBase {
                target: Operand::Var(VarId::new(0, 3)),
                constraints: pncad::document::stand().bundle(),
            },
        };
        let placed = |placement, field| EntryField::Placed { placement, field };
        let value = PlacementField::Value(<Coord<Operand>>::slide(TargetAxis::X));
        let other = RecipeNodeId::new(0, 9);
        let stand = |drafts: &mut Drafts, field: &EntryField, text: &str| {
            let text = text.to_owned();
            match field {
                EntryField::Slot { node, slot } => {
                    drafts.values = super::Refused(vec![((*node, *slot), text)]);
                }
                EntryField::Variable(var) => {
                    drafts.variable_text = super::Refused(vec![((*var, None), text)]);
                }
                EntryField::SizeLength { var, which } => {
                    drafts.variable_text = super::Refused(vec![((*var, Some(*which)), text)]);
                }
                EntryField::Placed { placement, field } => {
                    let said = pncad::document::SpokenNode::absent(*placement).into();
                    drafts.sync_placement_door(Some((&door(*placement), &said)));
                    drafts.placement_fields.refused = super::Refused(vec![(field.clone(), text)]);
                }
            }
        };
        for (field, elsewhere) in [
            (
                EntryField::Slot { node, slot },
                EntryField::Slot { node: other, slot },
            ),
            (
                EntryField::Variable(VarId::new(0, 7)),
                EntryField::Variable(VarId::new(0, 8)),
            ),
            (
                EntryField::SizeLength {
                    var: VarId::new(0, 7),
                    which: pncad::document::ThreadLength::Pitch,
                },
                EntryField::SizeLength {
                    var: VarId::new(0, 7),
                    which: pncad::document::ThreadLength::Diameter,
                },
            ),
            (placed(node, value.clone()), placed(other, value.clone())),
            (
                placed(node, PlacementField::Offset(RowKey::nth(1))),
                placed(node, PlacementField::Offset(RowKey::nth(2))),
            ),
        ] {
            let asked = Asked {
                field: field.clone(),
                text: "zz".to_owned(),
            };
            let offered = || {
                let mut drafts = Drafts::default();
                stand(&mut drafts, &field, "zz");
                drafts.offer_variable(zz.clone(), Some(asked.clone()));
                assert_eq!(drafts.asker(), Some(&asked), "it stands");
                drafts
            };

            let mut renamed = offered();
            renamed.new_variable_name = "yy".to_owned();
            assert_eq!(renamed.asker(), None, "{field:?}: another variable");

            let mut retyped = offered();
            stand(&mut retyped, &field, "zz + 1");
            assert_eq!(retyped.asker(), None, "{field:?}: typed over");

            let mut moved = offered();
            stand(&mut moved, &elsewhere, "zz");
            assert_eq!(moved.asker(), None, "{field:?}: the same text elsewhere");

            // An op left a document holding nothing the texts are of, and
            // no editor open.
            let mut gone = offered();
            let was = gone.typed_for(&empty);
            gone.fields_gone(was, false, &empty);
            gone.sync_placement_door(None);
            assert_eq!(gone.asker(), None, "{field:?}: gone");

            let mut looked = offered();
            looked.accepted(&SessionOp::Select(crate::session::Selection::None));
            assert_eq!(looked.asker(), Some(&asked), "a look moves nothing");

            // Declared by itself, the variable's text is that field's to
            // enter, once, and no other's.
            let mut declared = offered();
            declared.accepted(&SessionOp::DeclareVar {
                name: zz.clone(),
                value: pncad::document::FreeVar::Count { value: 1 },
            });
            assert_eq!(declared.reenter(&elsewhere), None, "{elsewhere:?}");
            assert_eq!(declared.reenter(&field).as_deref(), Some("zz"));
            assert_eq!(declared.reenter(&field), None, "{field:?}: once");
            assert_eq!(declared.unentered(), None);

            // Not taken, it is let go of and said.
            let mut hidden = offered();
            hidden.accepted(&SessionOp::DeclareVar {
                name: zz.clone(),
                value: pncad::document::FreeVar::Count { value: 1 },
            });
            let said = hidden.unentered().expect("said").to_string();
            assert!(said.starts_with("“zz” was not entered"), "{said}");
            assert_eq!(hidden.standing(&field), None, "{field:?}: let go of");
        }
    }

    /// **Refused text held for a profile slot is released when the
    /// history is stepped**: the step may be across the value that it was
    /// typed over. An op that steps nothing, or a step with the text held
    /// on a slot that is not a profile step's, keeps it.
    #[test]
    fn a_held_refused_expression_is_released_when_the_history_is_stepped() {
        use pncad::document::{SlotId, StepArg};

        let (_, mut drafts, profile) = authored_as_a_square();
        let slot = SlotId::Profile {
            loop_: 0,
            step: 1,
            arg: StepArg::TargetX,
        };
        let hold = |drafts: &mut Drafts, target| {
            drafts.values.refuse(target, "w +".to_owned());
        };
        let held =
            |drafts: &Drafts| drafts.refused_value().is_some() && !drafts.refused_text().is_empty();
        for (target, op, kept) in [
            ((profile, slot), SessionOp::Undo, false),
            ((profile, slot), SessionOp::Redo, false),
            ((profile, slot), SessionOp::Hover(None), true),
            ((profile, SlotId::Distance), SessionOp::Undo, true),
        ] {
            hold(&mut drafts, target);
            drafts.accepted(&op);
            assert_eq!(held(&drafts), kept, "{target:?} after {op:?}");
        }
    }

    /// `doc` with the one `SetProgram` the edit door would make for
    /// `edit`'s held program.
    fn applied(doc: &Doc<ProfileProgram>, edit: &StepsEdit) -> Doc<ProfileProgram> {
        let edit = DocEdit::SetProgram {
            node: edit.node,
            loops: edit.programs().expect("a program's shape"),
            ids: edit.ids(),
            fresh: Vec::new(),
        };
        try_edited(doc, edit, Tol::witness())
            .expect("the edit door takes it")
            .0
    }

    /// **A committed square opens in the editor untouched**: the draft
    /// holds the square's own steps, says nothing moved, and what it
    /// would commit writes no argument.
    #[test]
    fn a_committed_square_opens_untouched_and_would_write_nothing() {
        let (doc, mut drafts, profile) = authored_as_a_square();
        let authored = vec![crate::test_support::square_path()];
        let edit = drafts
            .steps_edit(&doc, profile)
            .expect("the editor holds the square");
        assert!(
            !edit.differs_from_base(),
            "a fresh load has nothing to apply"
        );
        let shapes = edit.shapes(&doc, Tol::witness()).expect("drawn");
        assert!(sketch::authors_same_loops(&shapes, &authored));
        let Some(Node::Profile(current)) = doc.node(profile) else {
            panic!("a profile")
        };
        assert!(
            sketch::is_committed(
                &sketch::written_program(&doc, current),
                &edit.programs().expect("a program's shape"),
                &edit.ids()
            ),
            "the held program, every step its committed self, is the committed one"
        );
    }

    /// **The draft follows the document, not the other way round.** A
    /// moved number is held until applied; the applied program is the
    /// new base, so the draft is untouched again; going back to the
    /// earlier document (an undo) replaces the draft with the program
    /// held there; and a selection that leaves the node drops it.
    /// **What the placement editor's fields hold lives with the
    /// placement edited**: each field's refused text survives a reload of
    /// that placement and the draft deriving no rows, goes alone with its
    /// own row, and all of it goes, said once, when the editor leaves the
    /// placement.
    ///
    /// *Red if* a reload drops it, one field's text goes with another's
    /// row, or leaving says nothing.
    #[test]
    fn what_the_placement_editors_fields_hold_lives_with_its_placement() {
        use super::PlacementField::Value;
        use crate::placement::PlaceDoor;
        use pncad::document::{Coord, Operand, RecipeNodeId, TargetAxis};
        let x = || <Coord<Operand>>::slide(TargetAxis::X);
        let y = || <Coord<Operand>>::slide(TargetAxis::Y);
        let tol = pncad::tolerance::witness();
        let named = |node| {
            crate::nodes::Named::of(
                &Doc::<ProfileProgram>::empty_derived("drafts-placement-fields", tol),
                RecipeNodeId::new(0, node),
            )
        };
        let door = |node, constraints| PlaceDoor {
            placement: RecipeNodeId::new(0, node),
            base: crate::session::PlacementBase {
                target: Operand::Var(pncad::document::VarId::WORLD),
                constraints,
            },
        };
        let (seven, nine) = (named(7), named(9));
        let mut drafts = Drafts::default();
        drafts.sync_placement_door(Some((&door(7, Vec::new()), &seven)));
        drafts
            .placement_fields
            .refused
            .refuse(Value(x()), "5 deg".to_owned());
        drafts
            .placement_fields
            .refused
            .refuse(Value(y()), "7 deg".to_owned());
        let reloaded = door(7, pncad::document::stand().bundle());
        drafts.sync_placement_door(Some((&reloaded, &seven)));
        let doc = Doc::empty_derived("drafts-placement-text", Tol::witness());
        assert_eq!(drafts.retain_placement_values(None, &doc), Vec::new());
        assert_eq!(
            drafts.placement_fields.refused.text(&Value(x())),
            Some("5 deg")
        );
        let gone = drafts.retain_placement_values(Some(&[x()]), &doc);
        let texts: Vec<&str> = gone.iter().map(|gone| gone.text.as_str()).collect();
        assert_eq!(texts, ["7 deg"], "the text that goes is answered");
        assert_eq!(
            drafts.placement_fields.refused.text(&Value(x())),
            Some("5 deg")
        );
        assert_eq!(drafts.placement_fields.refused.text(&Value(y())), None);
        assert!(drafts.take_dropped().is_empty(), "nothing was left");
        for next in [Some((&door(9, Vec::new()), &nine)), None] {
            drafts.sync_placement_door(Some((&reloaded, &seven)));
            drafts
                .placement_fields
                .refused
                .refuse(Value(x()), "5 deg".to_owned());
            drafts.take_dropped();
            drafts.sync_placement_door(next);
            assert!(drafts.placement_fields.refused.is_empty());
            assert_eq!(drafts.take_dropped().len(), 1);
        }
        drafts.sync_placement_door(Some((&reloaded, &seven)));
        drafts.sync_placement_door(None);
        assert!(drafts.take_dropped().is_empty(), "it held nothing");
    }

    /// **Text that a profile's field refused stays with that field** as the
    /// selection leaves the profile, as any slot's does: its step is in the
    /// document. Nothing says that it goes.
    #[test]
    fn text_a_held_field_refused_stays_as_the_selection_leaves() {
        let slot = pncad::document::SlotId::Profile {
            loop_: 0,
            step: 1,
            arg: pncad::document::StepArg::Radius,
        };
        let (doc, mut drafts, profile) = authored_as_a_square();
        drafts.steps_edit(&doc, profile).expect("held");
        drafts.values.refuse((profile, slot), "gap".to_owned());
        let goes = drafts.opening_loses(&Tools::new(), Way::Open(ToolKind::Boolean), None);
        assert_eq!(goes, []);
        drafts.abandon_profile_edit_off(&doc, &Edited::default());
        assert!(drafts.steps_edit.is_none());
        assert_eq!(drafts.refused_value(), Some((profile, slot)));
        assert_eq!(drafts.refused_text(), "gap");
        assert!(drafts.take_dropped().is_empty());
    }

    #[test]
    fn the_edit_draft_reloads_on_undo_and_is_abandoned_off_selection() {
        let (before, mut drafts, profile) = authored_as_a_square();
        let moved_to = Step::LineTo(Target::Point(Point2::new(0.02, 0.0)));
        let same_step = |a: Step<f64>, b: Step<f64>| {
            sketch::authors_same_loops(
                &[vec![Step::Start(Point2::origin()), a]],
                &[vec![Step::Start(Point2::origin()), b]],
            )
        };
        let edit = drafts.steps_edit(&before, profile).expect("held");
        edit.set_step(&before, (0, 1), moved_to);
        assert!(edit.differs_from_base());
        // Held across frames while the document stands still.
        let edit = drafts.steps_edit(&before, profile).expect("held");
        assert!(
            edit.differs_from_base(),
            "the typed number survived a second read"
        );
        let after = applied(&before, edit);
        let edit = drafts.steps_edit(&after, profile).expect("held");
        assert!(
            !edit.differs_from_base(),
            "the applied program is the new base"
        );
        assert!(same_step(edit.step_at(&after, (0, 1)), moved_to));
        // Undo: the document the history steps back to.
        let edit = drafts.steps_edit(&before, profile).expect("held");
        assert!(!edit.differs_from_base());
        assert!(
            !same_step(edit.step_at(&before, (0, 1)), moved_to),
            "the undone number is gone from the draft"
        );
        // Discarding puts typed numbers back.
        let moved = Step::LineTo(Target::Point(Point2::new(0.03, 0.03)));
        edit.set_step(&before, (0, 2), moved);
        assert!(edit.differs_from_base());
        edit.revert();
        assert!(!edit.differs_from_base());
        drafts.abandon_profile_edit_off(&before, &Edited::Selection(Selection::Node(profile)));
        assert!(drafts.steps_edit.is_some(), "still selected, still held");
        drafts.abandon_profile_edit_off(&before, &Edited::default());
        assert!(drafts.steps_edit.is_none(), "selection left, draft gone");
        // A node the editor cannot hold leaves nothing stale behind.
        assert!(drafts.steps_edit(&before, RecipeNodeId::new(0, 0)).is_err());
        assert!(drafts.steps_edit.is_none());
    }

    /// A draft of a one-loop profile of `steps`, committed on a fresh
    /// document; `(doc, drafts, profile)`.
    fn held_path(steps: Vec<Step<f64>>) -> (Doc<ProfileProgram>, Drafts, RecipeNodeId) {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("drafts-ids", tol);
        let loops = vec![
            sketch::path_program(&steps, Notation::CANONICAL, &|_, _| None)
                .expect("finite")
                .into(),
        ];
        let node = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, tol).expect("a profile");
        (doc, Drafts::default(), profile)
    }

    /// **A constant zero in a profile is a number to its editor.** On a
    /// triangle whose zeros are the constant and whose other lengths are
    /// in `mm`: a new loop's radius is written in `mm`, the zeros
    /// counting for no unit; a corner re-aimed at the start drops its
    /// zero without being told an expression drives it; and `(0)` typed
    /// at an argument is held as the zero the slot will hold.
    #[test]
    fn a_constant_zero_is_a_number_to_the_profile_editor() {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("drafts-zeros", tol);
        let zero = || Formula::zero(Dimension::Length);
        let mm = pncad::quantity::unit_by_symbol("mm").expect("a unit");
        let five = || Formula::literal_with_unit(0.005, Dimension::Length, mm).expect("finite");
        let node = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start([zero(), zero()]),
                    ProgramStep::LineTo(ProgramTarget::Point([five(), zero()])),
                    ProgramStep::LineTo(ProgramTarget::Point([five(), five()])),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, tol).expect("a profile");
        let mut drafts = Drafts::default();
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        assert_eq!(
            edit.authored_unit(StepArg::Radius, Notation::CANONICAL),
            Some(mm),
            "the unit its author writes lengths in"
        );
        let entry = super::HeldEntry::Text("(0)".to_owned());
        edit.write_entry((0, 2), StepArg::TargetY, &entry, &doc)
            .expect("a zero is admitted at a length");
        let drawn = &edit.steps(&doc, tol)[0][2];
        assert!(drawn.is_ok(), "its row still draws fields: {drawn:?}");
        edit.revert();
        let zero = edit.held_row(&doc, (0, 1), StepArg::TargetY).expect("held");
        assert!(!zero.driver.is_driven(), "a re-aim loses no expression");
    }

    /// The held loop 0 of `edit` at plain numbers, as `doc` reads it.
    fn drawn_steps(edit: &StepsEdit, doc: &Doc<ProfileProgram>) -> Vec<Step<f64>> {
        edit.shapes(doc, Tol::witness())
            .expect("every step has a view")
            .remove(0)
    }

    /// **A row with no verb yet is the editor's alone, and its verb
    /// places a step that keeps the loop valid.** On the closed square,
    /// a blank row after each step but the closing one reshapes no
    /// held step and writes no program; a
    /// `line_to` picked for it lands where the row stands, and the loop
    /// still previews whole and valid — the step bends out off the leg
    /// it splits rather than doubling back on it.
    #[test]
    fn a_blank_row_is_the_editors_and_its_verb_places_a_step_that_keeps_the_loop_valid() {
        use super::Row::{Blank, Step as Held};
        use pncad::profile::Verb;
        let tol = Tol::witness();
        for after in 0..4 {
            let (doc, mut drafts, profile) = held_path(crate::test_support::square_path());
            let edit = drafts.steps_edit(&doc, profile).expect("held");
            let program = edit.programs().expect("a program");
            let at = after + 1;
            edit.edit_row(0, RowEdit::Blank(at), Notation::CANONICAL)
                .expect("a blank row makes no step");
            let mut rows = vec![Held; 5];
            rows.insert(at, Blank);
            assert_eq!(edit.rows(0), rows, "row {at} is blank");
            assert_eq!(
                edit.programs().expect("a program"),
                program,
                "row {at}: the program does not see a blank row"
            );
            assert!(!edit.differs_from_base(), "row {at}: nothing to offer");
            let steps = drawn_steps(edit, &doc);
            let placed = sketch::placed_step(
                (Verb::LineTo, None, crate::sketch::ReadAs::Loops),
                None,
                (&steps[..at], &steps[at..]),
                None,
                Notation::CANONICAL,
                tol,
            );
            edit.edit_row(
                0,
                RowEdit::Replace {
                    index: at,
                    step: placed,
                },
                Notation::CANONICAL,
            )
            .expect("the picked verb makes a step");
            assert_eq!(edit.rows(0), vec![Held; 6], "row {at} holds its step");
            let steps = drawn_steps(edit, &doc);
            assert!(
                sketch::same_step(&steps[at], &placed),
                "row {at}: the step went in where the row stood: {steps:?}"
            );
            let preview = sketch::preview(sketch::profile_plane(), &[steps], tol, 1.0e-4)
                .expect("the loop previews");
            assert!(
                preview.hold().is_none(),
                "row {at}: the loop closes and validates: {:?}",
                preview.hold().map(|hold| hold.to_string())
            );
        }
    }

    /// **A blank row moves and goes without touching a held step**,
    /// and a step row's edit is made on the step it shows, the blank
    /// rows before it not counted.
    #[test]
    fn a_row_edit_past_a_blank_row_edits_the_step_the_row_shows() {
        use super::Row::{Blank, Step as Held};
        let (doc, mut drafts, profile) = held_path(crate::test_support::square_path());
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        let ids = edit.ids();
        edit.edit_row(0, RowEdit::Blank(1), Notation::CANONICAL)
            .expect("blank");
        edit.edit_row(0, RowEdit::Move(1, 2), Notation::CANONICAL)
            .expect("the blank moves past a step");
        assert_eq!(edit.rows(0), [Held, Held, Blank, Held, Held, Held]);
        assert_eq!(edit.ids(), ids, "no held step moved");
        edit.edit_row(0, RowEdit::Remove(3), Notation::CANONICAL)
            .expect("the step after the blank goes");
        assert_eq!(edit.rows(0), [Held, Held, Blank, Held, Held]);
        let mut kept = ids[0].clone();
        kept.remove(2);
        assert_eq!(
            edit.ids()[0],
            kept,
            "the step row 3 showed went: the program's step 2"
        );
        edit.edit_row(0, RowEdit::Remove(2), Notation::CANONICAL)
            .expect("the blank goes");
        assert_eq!(edit.rows(0), [Held; 4]);
        assert_eq!(edit.ids()[0], kept, "removing a blank row removes no step");
    }

    /// **Undo takes back a blank row while adding it was the last change,
    /// and the history's step otherwise.** A blank row added is taken back;
    /// added again and its verb picked, the step is in the document, and
    /// the undo is the history's.
    #[test]
    fn undo_takes_back_a_blank_row_only_while_it_was_the_last_change() {
        use super::Change;
        use super::Row::Step as Held;
        use pncad::profile::Verb;
        let tol = Tol::witness();
        let (before, mut drafts, profile) = held_path(crate::test_support::square_path());
        let blank = |drafts: &mut Drafts| {
            let edit = drafts.steps_edit(&before, profile).expect("held");
            edit.apply(Change::Row(0, RowEdit::Blank(4)), Notation::CANONICAL)
                .expect("blank");
            edit.changed();
            let offered = edit.offer(false).expect("a program");
            assert!(offered.is_none(), "a blank row offers nothing");
        };
        blank(&mut drafts);
        assert!(drafts.takes_undo() && drafts.undo_blank());
        let edit = drafts.steps_edit(&before, profile).expect("held");
        assert_eq!(edit.rows(0), [Held; 5], "the blank row is taken back");
        assert!(!drafts.takes_undo() && !drafts.undo_blank(), "once");

        blank(&mut drafts);
        let edit = drafts.steps_edit(&before, profile).expect("held");
        let steps = drawn_steps(edit, &before);
        let step = sketch::placed_step(
            (Verb::LineTo, None, crate::sketch::ReadAs::Loops),
            None,
            (&steps[..4], &steps[4..]),
            None,
            Notation::CANONICAL,
            tol,
        );
        let filled = Change::Row(0, RowEdit::Replace { index: 4, step });
        edit.apply(filled, Notation::CANONICAL).expect("filled");
        edit.changed();
        let op = edit.offer(false).expect("a program");
        let after = applied(&before, edit);
        drafts.landed(&op.expect("the filled row is offered"), Some(&after));
        let edit = drafts.steps_edit(&after, profile).expect("held");
        assert_eq!(edit.rows(0), [Held; 6], "landed, the filled row is a step");
        assert!(!drafts.takes_undo(), "the history's to undo");
        let edit = drafts.steps_edit(&before, profile).expect("held");
        assert_eq!(edit.rows(0), [Held; 5], "undone, as the document has it");
        assert!(drafts.take_dropped().is_empty(), "nothing was lost");
    }

    /// **A blank row stays over a change that lands beside it, and does
    /// not spend its undo**: a blank row added to the square, then a
    /// corner moved and landed, undone and redone.
    #[test]
    fn a_blank_row_left_over_a_landed_change_leaves_its_undo_to_the_history() {
        use super::Row::{Blank, Step as Held};
        let (before, mut drafts, profile) = held_path(crate::test_support::square_path());
        let edit = drafts.steps_edit(&before, profile).expect("held");
        let step = Step::LineTo(Target::Point(Point2::new(0.02, 0.0)));
        for row in [RowEdit::Blank(4), RowEdit::Replace { index: 1, step }] {
            edit.apply(super::Change::Row(0, row), Notation::CANONICAL)
                .expect("a row");
            edit.changed();
        }
        let op = edit.offer(false).expect("a program");
        let op = op.expect("the move is offered");
        let after = applied(&before, edit);
        drafts.landed(&op, Some(&after));
        let edit = drafts.steps_edit(&after, profile).expect("held");
        assert_eq!(edit.rows(0), [Held, Held, Held, Held, Blank, Held]);
        assert!(
            !drafts.takes_undo(),
            "the landed move is the history's to undo, blank row or no"
        );
        for (way, now) in [(SessionOp::Undo, &before), (SessionOp::Redo, &after)] {
            drafts.accepted(&way);
            let edit = drafts.steps_edit(now, profile).expect("held");
            assert_eq!(
                edit.rows(0),
                [Held, Held, Held, Held, Blank, Held],
                "{way:?}"
            );
            assert!(!edit.differs_from_base(), "over the document as it is");
        }
        assert!(drafts.take_dropped().is_empty(), "nothing was lost");
    }

    /// **A blank row goes with an undo that takes the step it stands
    /// beside, and with no other step of the history**: on the square, a
    /// blank row beside its fourth step, whose verb is then changed
    /// (undone, the row stands beside the step as it was), which is then
    /// removed (redone, the row stands beside the step before it), or
    /// which an undo takes back to never written.
    #[test]
    fn a_blank_row_goes_with_the_undo_of_its_step_alone() {
        use super::Row::{Blank, Step as Held};
        let steps = crate::test_support::square_path();
        let (square, mut drafts, profile) = held_path(steps.clone());
        // The square with `row` made to it.
        let mut changed = |row: RowEdit| {
            let edit = drafts.steps_edit(&square, profile).expect("held");
            edit.edit_row(0, row, Notation::CANONICAL).expect("a row");
            let after = applied(&square, edit);
            drafts = Drafts::default();
            after
        };
        let step = steps[1];
        let reverbed = changed(RowEdit::Replace {
            index: 3,
            step: Step::Line(0.01),
        });
        let removed = changed(RowEdit::Remove(3));
        let written = changed(RowEdit::Insert { at: 4, step });
        // The rows once the document is `now`, by `way`, over a blank row
        // set at `row` while it was `was`.
        let rows = |was: &Doc<ProfileProgram>, row, now, way: SessionOp| {
            let mut drafts = Drafts::default();
            let edit = drafts.steps_edit(was, profile).expect("held");
            edit.edit_row(0, RowEdit::Blank(row), Notation::CANONICAL)
                .expect("blank");
            drafts.accepted(&way);
            let edit = drafts.steps_edit(now, profile).expect("held");
            edit.rows(0).to_vec()
        };
        let (undo, redo) = (SessionOp::Undo, SessionOp::Redo);
        assert_eq!(
            rows(&reverbed, 4, &square, undo.clone()),
            [Held, Held, Held, Held, Blank, Held],
            "beside the step as it was"
        );
        assert_eq!(
            rows(&square, 4, &removed, redo),
            [Held, Held, Held, Blank, Held],
            "beside the step before the one removed"
        );
        assert_eq!(
            rows(&square, 0, &removed, undo.clone()),
            [Blank, Held, Held, Held, Held],
            "ahead of the first step"
        );
        assert_eq!(rows(&written, 5, &square, undo), [Held; 5], "with its step");
    }

    /// **Each refused text goes with its own step**: of texts refused at
    /// two steps' `x`, as the steps change places, and as one is removed.
    /// Red where one text is held for them all, or where the second
    /// follows the first to the place that the first has just taken.
    #[test]
    fn two_refused_texts_each_go_with_their_own_step() {
        let (doc, mut drafts, profile) = authored_as_a_square();
        let x = |step| StepsEdit::held_slot((0, step), pncad::document::StepArg::TargetX);
        let text = |drafts: &Drafts, step| {
            let text = drafts.values.text(&(profile, x(step)));
            text.map(str::to_owned)
        };
        drafts.values.refuse((profile, x(1)), "one".to_owned());
        drafts.values.refuse((profile, x(2)), "two".to_owned());
        let landed = |drafts: &mut Drafts, doc: &Doc<ProfileProgram>, row| {
            let edit = drafts.steps_edit(doc, profile).expect("held");
            edit.edit_row(0, row, Notation::CANONICAL).expect("a row");
            let after = applied(doc, edit);
            let was = drafts.typed_for(doc);
            let gone = drafts.fields_gone(was, false, &after);
            (
                after,
                gone.into_iter().map(|gone| gone.text).collect::<Vec<_>>(),
            )
        };
        let (swapped, gone) = landed(&mut drafts, &doc, RowEdit::Move(1, 2));
        assert_eq!(gone, [""; 0]);
        assert_eq!(text(&drafts, 1).as_deref(), Some("two"));
        assert_eq!(text(&drafts, 2).as_deref(), Some("one"));
        let (_, gone) = landed(&mut drafts, &swapped, RowEdit::Remove(1));
        assert_eq!(gone, ["two"], "said as its step goes");
        assert_eq!(text(&drafts, 1).as_deref(), Some("one"));
        assert_eq!(text(&drafts, 2), None);
    }

    /// **A count's refused text stays with its loop as the loop lands**:
    /// the step is new until then and has an id after, and the text is
    /// that loop's by either, and no other's. Red where the text is keyed
    /// by the draft's number for the loop alone, or by the loop's place.
    #[test]
    fn a_counts_refused_text_stays_with_its_loop_as_it_lands() {
        use super::CountOf;
        let (doc, mut drafts, profile) = authored_as_a_square();
        let tools = Tools::new();
        let of = |edit: &StepsEdit, loop_| CountOf::Pieces {
            profile,
            loop_: edit.loop_key(loop_),
        };
        let split = |x| Step::CircleSplit {
            centre: Point2::new(x, 0.005),
            radius: 0.001,
            n: 4,
            phase: 0.0,
        };
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        for x in [0.003, 0.007] {
            edit.add_loop(vec![split(x)], None, Notation::CANONICAL)
                .expect("a loop");
        }
        edit.changed();
        let (first, second) = (of(edit, 1), of(edit, 2));
        let op = edit
            .offer(false)
            .expect("a program's shape")
            .expect("the loops are offered");
        let after = applied(&doc, edit);
        drafts.counts.refuse(second.clone(), "2.5".to_owned());
        assert_eq!(drafts.counts.text(&first), None);
        assert!(drafts.retain_counts(&tools, &doc).is_empty(), "it stands");

        drafts.landed(&op, Some(&after));
        let edit = drafts.steps_edit(&after, profile).expect("held");
        let (first, now) = (of(edit, 1), of(edit, 2));
        assert_ne!(now, second, "the premise: the step has an id now");
        assert_eq!(drafts.counts.text(&now), Some("2.5"));
        assert_eq!(drafts.counts.text(&first), None);
        assert!(drafts.retain_counts(&tools, &after).is_empty(), "it stands");

        drafts.abandon_profile_edit_off(&after, &Edited::default());
        assert!(
            drafts.retain_counts(&tools, &after).is_empty(),
            "the loop is in the document with the editor closed"
        );

        let edit = drafts.steps_edit(&after, profile).expect("held");
        edit.remove_loop(2);
        let gone = drafts.retain_counts(&tools, &after);
        let texts: Vec<&str> = gone.iter().map(|gone| gone.text.as_str()).collect();
        assert_eq!(texts, ["2.5"], "and is said as its loop goes");
        assert!(drafts.counts.is_empty());
    }

    /// **A held step is its committed step through every row edit
    /// around it**: an insert is new, a removal is dropped, a reorder
    /// moves the id with its row, and a moved number or a changed
    /// target form is still the step. A verb re-picked in the row's
    /// combo is a fresh step, and so is a verb changed any other way.
    #[test]
    fn a_held_step_keeps_its_id_through_row_edits_and_loses_it_with_its_verb() {
        let (doc, mut drafts, profile) = authored_as_a_square();
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        let &[a, b, c, d, e] = edit.base().ids[0].as_slice() else {
            panic!("the square is five steps")
        };
        let point = |x, y| Step::LineTo(Target::Point(Point2::new(x, y)));
        let notation = Notation::DEFAULT;
        edit.edit_row(
            0,
            RowEdit::Insert {
                at: 2,
                step: point(0.02, 0.005),
            },
            notation,
        )
        .expect("finite");
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), Some(b), None, Some(c), Some(d), Some(e)]],
            "an inserted row is new"
        );
        edit.edit_row(0, RowEdit::Move(3, 4), notation)
            .expect("finite");
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), Some(b), None, Some(d), Some(c), Some(e)]],
            "a reordered row carries its id"
        );
        edit.edit_row(0, RowEdit::Remove(1), notation)
            .expect("finite");
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), None, Some(d), Some(c), Some(e)]],
            "a removed row's id is dropped"
        );
        edit.edit_row(0, RowEdit::Move(1, 4), notation)
            .expect("finite");
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), Some(d), Some(c), Some(e), None]],
            "a row dragged past three others lands after them, carrying its id"
        );
        edit.edit_row(0, RowEdit::Move(4, 1), notation)
            .expect("finite");
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), None, Some(d), Some(c), Some(e)]],
            "and dragged back, lands where it was"
        );
        edit.set_step(&doc, (0, 2), point(0.0, 0.02));
        edit.set_step(&doc, (0, 4), Step::LineTo(Target::StartArriving));
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), None, Some(d), Some(c), Some(e)]],
            "a moved number and a changed target form are the same step"
        );
        edit.edit_row(
            0,
            RowEdit::Replace {
                index: 3,
                step: point(0.01, 0.01),
            },
            notation,
        )
        .expect("finite");
        let rounded = Step::ArcOnto(pncad::profile::DirectedTarget::Point {
            p: Point2::new(0.0, 0.02),
            dir: pncad::profile::toward(1.0, 0.0),
        });
        edit.set_step(&doc, (0, 2), rounded);
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), None, None, None, Some(e)]],
            "a re-picked verb is a fresh step, even back to the same verb, and a changed verb is \
             one however it changed"
        );
        edit.revert();
        assert_eq!(
            edit.ids(),
            vec![vec![Some(a), Some(b), Some(c), Some(d), Some(e)]],
            "a revert loads every step as itself again"
        );
        assert!(!edit.differs_from_base());
        let same = edit.step_at(&doc, (0, 1));
        edit.edit_row(
            0,
            RowEdit::Replace {
                index: 1,
                step: same,
            },
            notation,
        )
        .expect("finite");
        assert!(
            edit.differs_from_base(),
            "a step re-made with the numbers it had is still a new step, which the editor writes"
        );
    }

    /// **An arc's mode is the step; a split circle's count is not.** An
    /// arc drawn another way still draws its one leg. A circle split
    /// into another number of pieces draws other pieces — its
    /// `Piece(k)` is another arc — so it keeps nothing, while its
    /// radius and phase are numbers like any other.
    #[test]
    fn an_arc_mode_keeps_the_step_and_a_split_count_does_not() {
        let (doc, mut drafts, profile) = held_path(vec![
            Step::Start(Point2::new(-0.01, 0.0)),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Point(Point2::new(0.01, 0.0)),
                b: 1.0,
            }),
            Step::LineTo(Target::Start),
        ]);
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        let kept = edit.base().kept_in_place();
        let via = Step::ArcTo(ArcData::Via {
            q: Point2::new(0.0, 0.01),
            target: Target::Point(Point2::new(0.01, 0.0)),
        });
        edit.set_step(&doc, (0, 1), via);
        assert_eq!(edit.ids(), kept, "an arc mode moved");

        let split = |radius, n, phase| Step::CircleSplit {
            centre: Point2::origin(),
            radius,
            n,
            phase,
        };
        let (doc, mut drafts, profile) = held_path(vec![split(0.01, 3, 0.0)]);
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        let kept = edit.base().kept_in_place();
        edit.set_step(&doc, (0, 0), split(0.02, 3, 0.5));
        assert_eq!(edit.ids(), kept, "a split circle's radius and phase moved");
        edit.set_step(&doc, (0, 0), split(0.02, 4, 0.5));
        assert_eq!(edit.ids(), vec![vec![None]], "its count moved");
    }

    /// **The profile being edited shows its live preview only while a
    /// change waits in it.** Opened, the draft holds nothing the
    /// document does not, so the node is drawn as the document has it
    /// and the committed drawing stays. A held change makes the edit
    /// door's preview stand in for the node, which the committed-profile
    /// pass then leaves out; with no preview taken, nothing stands in.
    /// A refused preview's rows are the viewport's
    /// (`a_refused_edit_hides_the_committed_profile_with_or_without_a_prefix`),
    /// where the lanes it paints can be read.
    #[test]
    fn the_edited_profile_is_drawn_as_its_preview_only_while_a_change_waits() {
        let tol = Tol::witness();
        let chord = 1.0e-4;
        let (doc, mut drafts, profile) = authored_as_a_square();
        let evaluation = evaluate(
            &doc,
            None,
            &CancelToken::default(),
            &EvalOptions::default(),
            tol,
        );
        let drawn = |except| {
            sketch::committed(&doc, &evaluation, chord, except)
                .drawn
                .iter()
                .map(|profile| profile.node)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            drawn(None),
            vec![profile],
            "the control: drawn when nothing edits it"
        );
        let preview_of = |drafts: &Drafts| {
            let held = drafts
                .door_loops(&doc, tol)
                .expect("the editor holds loops");
            sketch::preview(sketch::profile_plane(), &held.loops, tol, chord)
        };
        drafts.steps_edit(&doc, profile).expect("held");
        let preview = preview_of(&drafts);
        assert!(
            matches!(&preview, Ok(p) if !p.loops.is_empty()),
            "the live preview draws"
        );
        assert_eq!(
            drafts.edited_in_place(Some(&preview), &doc, Some(&doc)),
            None,
            "opened, nothing waits: the document's drawing is the picture"
        );
        drafts.steps_edit.as_mut().expect("held").set_step(
            &doc,
            (0, 2),
            crate::test_support::line_to(0.02, 0.01),
        );
        let preview = preview_of(&drafts);
        let except = drafts.edited_in_place(Some(&preview), &doc, Some(&doc));
        assert_eq!(except, Some(profile), "a held change stands in");
        assert!(drawn(except).is_empty(), "the committed loops are left out");
        assert_eq!(
            drafts.edited_in_place(None, &doc, Some(&doc)),
            None,
            "no preview taken"
        );
    }

    /// **A change that landed in the document is drawn as the editor's
    /// preview until its run lands**: the draft reloads over the
    /// program it wrote and holds nothing, but while the picture was
    /// drawn from the document before it, the committed drawing is the
    /// old shape, so the preview stays in place. Once the landed
    /// document holds the program, the document's drawing is the
    /// picture.
    #[test]
    fn a_landed_change_is_drawn_as_the_preview_until_its_run_lands() {
        let tol = Tol::witness();
        let (doc, mut drafts, profile) = authored_as_a_square();
        drafts.steps_edit(&doc, profile).expect("held");
        drafts.steps_edit.as_mut().expect("held").set_step(
            &doc,
            (0, 2),
            crate::test_support::line_to(0.02, 0.01),
        );
        let committed = applied(&doc, drafts.steps_edit.as_ref().expect("held"));
        drafts.sync_profile_edit(&committed, &Edited::Selection(Selection::Node(profile)));
        let edit = drafts
            .steps_edit
            .as_ref()
            .expect("reloaded over the landed program");
        assert!(
            !edit.holds_changes(),
            "the premise: the draft holds nothing"
        );
        let held = drafts.door_loops(&committed, tol).expect("loops");
        let preview = sketch::preview(sketch::profile_plane(), &held.loops, tol, 1.0e-4);
        assert_eq!(
            drafts.edited_in_place(Some(&preview), &committed, Some(&doc)),
            Some(profile),
            "the picture still draws the old square: the preview stands in"
        );
        assert_eq!(
            drafts.edited_in_place(Some(&preview), &committed, Some(&committed)),
            None,
            "the run landed: the document's drawing is the picture"
        );
    }
}
