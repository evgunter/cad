//! **The in-flight form state**: what a panel is mid-edit on, and its
//! lowering to the document's own types.
//!
//! A VOCABULARY module (`crates/viewer/README.md`, Module boundaries).
//! [`Drafts`] is layer-3 state that never enters the document — an
//! expression the user is typing is not an edit until they commit it —
//! and its methods turn typed field values into [`Expr`](editor_core::Expr)s and
//! [`LoopProgram`]s. Nothing here names `DocSession`, `ViewerApp` or
//! `egui`; the panels write these fields and read nothing back.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

use pncad::document::{
    Dimension, DimensionError, Doc, Evaluation, Formula, Label, LabelFault, LoopProgram, Node,
    ProfileProgram, RecipeNodeId, RecordedProgramError, Sentence, SlotId, Speaker, SpokenNode,
    StepArg, StepId, VarId, VarName, slot_admits,
};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{Step, Target};
use pncad::quantity::UnitDef;

use crate::blend::BlendKindChoice;
use crate::combine::{AssertionMeasure, PatternOutputChoice};
use crate::forms::{PatternLayoutChoice, ShapeKind};
use crate::loss::Goes;
use crate::props::{self, Notation, SlotRow};
use crate::seats::{FaceRole, SeatError};
use crate::session::{FaceSelection, Refusal, SessionOp, SketchTrace, SketchTraceFault};
use crate::sketch::{self, HeldRefusal, HeldStep, HeldStepFault};
use crate::tools::FormKind;
use crate::tree::HeldPick;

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
    /// The slot whose value field is holding REFUSED text.
    ///
    /// The field's text is egui's while it has focus and the
    /// document's afterwards, so there is only one thing this layer
    /// has to remember: text a parse refusal sent back
    /// ([`crate::frame::retype_draft`]). Acting on the refusal — going off to
    /// declare the variable it named — must not cost the text that
    /// raised it, so the field keeps showing it until the next entry at
    /// a field, a number or a text ([`crate::session::SessionOp::field_entry`]).
    pub(crate) expr_target: Option<(RecipeNodeId, SlotId)>,
    /// The refused text itself.
    pub(crate) expr_text: String,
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
    /// The name an unknown-variable refusal offered to create
    /// ([`crate::recourse::Heard::CreateVariable`]); shown over the form while the
    /// name field still says it.
    pub(crate) new_variable_offer: Option<VarName>,
    /// The placement editor's value fields being typed in, by freedom:
    /// the text, until the field loses focus and the draft takes it.
    pub(crate) placement_value_edits:
        Vec<(pncad::document::Coord<pncad::document::Operand>, String)>,
    /// The placement editor's offset fields being typed in, by the
    /// placement the editor edits and the mate row within its draft: the
    /// text, until the field loses focus and the draft takes it. Keyed by
    /// placement as well as row, so every editor drawing
    /// `pane::create::mate_offset_row` over this one buffer reads only
    /// its own rows' text.
    pub(crate) mate_offset_edits: Vec<((pncad::document::RecipeNodeId, usize), String)>,
    /// The door the value edits were typed under: a different door, or
    /// the same one over another bundle (a reload), drops them.
    pub(crate) placement_value_door: Option<crate::placement::PlaceDoor>,
    /// The toolbar's New… form: `Some(text)` while the name field is
    /// open, `None` while it is not. The op is not emitted until
    /// its commit — a name in flight is a draft, not a document.
    pub(crate) new_doc_name: Option<String>,
    /// **Whether the profile-on-a-face form is open** — its
    /// `New profile on a face…` door clicked. Whether it is on screen is a
    /// different read, the frame's (`ProfileDoors::create`): a section
    /// folded over an open form hides it too, and what the viewport
    /// shows of the form follows that read ([`Self::marked_face`],
    /// [`Self::trace_wanted`]).
    pub(crate) on_face_open: bool,
    /// The face the profile is drawn on, on its chart.
    ///
    /// A LATCH of the viewport's face pick rather than a read of the
    /// live selection: a face is not a node a combo can list, so the
    /// selection IS this form's picker, and an author who picks a face
    /// and then clicks the recipe graph to check something must not
    /// lose it.
    ///
    /// Held as every face pick is ([`HeldPick`]), its nodes spoken again
    /// from each later document ([`Self::respeak`]).
    pub(crate) on_face: Option<HeldPick>,
    /// **The datum the profile is drawn on**, in place of a face: a
    /// datum selected or picked while the form is open
    /// ([`Self::latch_on_datum`]), the node as the document last spoke
    /// it. At most one of it and [`Self::on_face`] is held.
    pub(crate) on_datum: Option<SpokenNode>,
    /// The face the profile traces, latched the same way: the form's
    /// optional pick, without which the profile traces nothing.
    pub(crate) trace_face: Option<HeldPick>,
    /// The last face selected while the form was open that it did not
    /// latch, being curved ([`Self::selection_landed`]): what the form
    /// says while that face stays the selection.
    pub(crate) on_face_curved: Option<FaceSelection>,
    /// What the `on` latch held before the last selection re-pointed it
    /// ([`Self::selection_landed`]): selecting a face to latch it as the
    /// face to trace re-points `on` first, and the trace's button puts
    /// it back ([`Self::latch_trace`]).
    on_face_before: Option<Option<HeldPick>>,
    /// The trace's branches: which crossing, and which sense.
    pub(crate) trace_gesture: sketch::TraceGesture,
    /// The trace the two latches show, as last read against the landed
    /// evaluation ([`Self::trace_wanted`], [`Self::show_trace`]).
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
    /// ([`Drafts::profile_edit`] loads it). `None` while no profile is
    /// selected, and dropped the moment the selection leaves the node
    /// it was loaded from ([`Drafts::abandon_profile_edit_off`]).
    pub(crate) profile_edit: Option<ProfileEdit>,
    /// The pending drafts let go of since the frame last said them
    /// ([`Self::take_dropped`]).
    dropped: Vec<Dropped>,
    /// **The rename field's text, as typed**, and the node it renames:
    /// `Some` once a keystroke has landed, taken when the field
    /// commits. `None` shows the label the node has.
    pub(crate) label_text: Option<(RecipeNodeId, String)>,
    /// **A create form's label, as typed**, by the kind noun the form
    /// creates. A form nobody has typed into has no entry and shows
    /// the proposal ([`crate::tree::proposed_label`]) for that moment;
    /// the entry is taken when the form commits.
    pub(crate) creation_labels: BTreeMap<&'static str, String>,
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
    /// The loops, in description order.
    pub(crate) loops: Vec<Vec<Step<f64>>>,
}

impl DoorLoops {
    /// Whether `other` previews the same thing — loops that lower
    /// alike ([`sketch::authors_same_loops`]).
    pub(crate) fn previews_as(&self, other: &Self) -> bool {
        sketch::authors_same_loops(&self.loops, &other.loops)
    }
}

/// **A committed profile's program, held as it is written** — one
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
pub(crate) struct ProfileEdit {
    /// The profile node.
    pub(crate) node: RecipeNodeId,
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
    /// **Where the draft stands with the document** ([`Offer`]).
    offer: Offer,
    /// The draft as it was offered last ([`Self::offer`]): what the
    /// next settled change is a change from.
    mark: Mark,
    /// The draft before each settled change, oldest first, each over
    /// the base it was made over: what Undo takes back
    /// ([`Self::take_back`], [`Self::resume`]).
    past: Vec<Mark>,
    /// The node as the document it was loaded from spoke it, for what
    /// is said when a pending draft is dropped.
    said: String,
}

/// **What one row of the profile editor's step list is**: a held step,
/// or a row with no verb yet — added by `+`, "Add step" or a path loop,
/// drawn with nothing in it and left out of the program until its verb
/// is picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    /// The next held step of its loop.
    Step,
    /// A row with no verb yet.
    Blank,
}

/// **The draft at one moment** — its rows over the base they were made
/// over: one entry of the draft's undo ([`ProfileEdit::past`]).
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    base: ProfileProgram<Formula>,
    loops: Vec<Vec<HeldStep>>,
    loaded_as: Vec<Vec<Option<StepId>>>,
    rows: Vec<Vec<Row>>,
}

/// **Why the document did not take a draft the profile editor
/// offered it** — the draft is then *pending*: shown over the
/// document, not in it, until a later change makes it pass or it is
/// discarded.
#[derive(Debug)]
pub(crate) enum Pending {
    /// The document's edit door refused the program.
    Door(Refusal),
    /// The held steps are not a program's shape (a complete-loop step
    /// among others).
    Shape(RecordedProgramError),
}

impl Pending {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Door(refusal) => {
                write!(f, "{}", pncad::geom_brep::recourse::read_at(refusal, at))
            }
            Self::Shape(error) => write!(f, "{error}"),
        }
    }
}

pncad::geom_brep::ended_by_write!(Pending);

/// **What one entry at a held field writes** ([`ProfileEdit::write_entry`]):
/// the field's two doors, as the slot row's are.
#[derive(Clone, Debug)]
pub(crate) enum HeldEntry {
    /// Text, for the draft to parse.
    Text(String),
    /// A typed number, as the literal it writes (`props::typed_formula`).
    Literal(Formula),
}

/// **One change to the shape of the profile editor's draft** — what a
/// click asks for, applied after the fields of its frame
/// ([`ProfileEdit::apply`]).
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
/// is a [`Change`], a held draft says a [`Pending`], and a landed op
/// wrote a program.
type Offer = crate::offer::Offer<Pending, Change, ProfileProgram<Formula>>;

/// **A pending draft the profile editor let go of**, and why — said
/// on the status line, so no path drops one silently
/// ([`Drafts::take_dropped`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Dropped {
    /// The node the draft edited, as the document the draft was made
    /// over spoke it.
    pub(crate) said: String,
    /// Why it went.
    pub(crate) why: DropWhy,
    /// Which editor held it.
    pub(crate) editor: Editor,
}

/// **The live editor a dropped draft was held in**: both drop a draft
/// alike, and the notice names which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Editor {
    /// The profile editor.
    Profile,
    /// The placement editor (`crate::placement::PlacementEditor`).
    Placement,
}

/// Why a pending draft was let go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropWhy {
    /// Undo took it back before stepping the history.
    Undo,
    /// The selection left the profile.
    SelectionLeft,
    /// The profile's program moved under it — an undo or redo, an
    /// edit made elsewhere — or another document replaced this one.
    DocumentMoved,
    /// The profile it was a draft of is no longer in the document.
    NodeGone,
    /// It was made over a change that did not land, or over a program
    /// that moved before it could be made.
    NotLanded,
}

impl Dropped {
    /// **As the line carries it**: the changes it held are gone from
    /// the editor, and the person is told which and why.
    /// [`crate::frame::Retold::Never`]: the draft is gone, and nothing
    /// will drop it again.
    pub(crate) fn notice(&self) -> crate::frame::Message {
        crate::frame::Message::new(
            crate::frame::Subject::Document,
            self.to_string(),
            crate::frame::Retold::Never,
        )
    }
}

impl std::fmt::Display for Dropped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let why = match self.why {
            DropWhy::Undo => "undo took them back first; undo again to step the history",
            DropWhy::SelectionLeft => "the selection left the profile",
            DropWhy::DocumentMoved => "the document changed under them",
            DropWhy::NodeGone => "the profile is no longer in the document",
            DropWhy::NotLanded => "the change they were made over did not land",
        };
        let editor = match self.editor {
            Editor::Profile => "profile editor",
            Editor::Placement => "placement editor",
        };
        write!(
            f,
            "{}: the changes pending in the {editor} were discarded — {why}",
            self.said
        )
    }
}

impl ProfileEdit {
    /// The draft of `program`, every step held as written
    /// ([`sketch::held_rows`]) and loaded as itself.
    fn load(node: RecipeNodeId, program: ProfileProgram<Formula>, said: String) -> Self {
        let loops = sketch::held_rows(&program);
        let mark = Mark {
            rows: loops
                .iter()
                .map(|steps| vec![Row::Step; steps.len()])
                .collect(),
            loaded_as: program.kept_in_place(),
            loops,
            base: program,
        };
        Self::at(node, mark, Vec::new(), said)
    }

    /// The draft `mark` of `node`, quiet, with `past` behind it.
    fn at(node: RecipeNodeId, mark: Mark, past: Vec<Mark>, said: String) -> Self {
        Self {
            node,
            base: mark.base.clone(),
            loops: mark.loops.clone(),
            loaded_as: mark.loaded_as.clone(),
            rows: mark.rows.clone(),
            offer: Offer::Quiet,
            mark,
            past,
            said,
        }
    }

    /// The draft as it now stands.
    fn marked(&self) -> Mark {
        Mark {
            base: self.base.clone(),
            loops: self.loops.clone(),
            loaded_as: self.loaded_as.clone(),
            rows: self.rows.clone(),
        }
    }

    /// **Undo, taken by the draft**: the draft goes back to what it was
    /// before its last settled change, when that change was made over
    /// the program the document still holds — a change that is pending,
    /// a blank row, or one formed this frame and not yet landed. A
    /// change that landed is the history's to step, and the reload
    /// after it resumes the draft from before it ([`Self::resume`]).
    /// Answers whether it took the undo.
    fn take_back(&mut self) -> bool {
        if matches!(self.offer, Offer::Landed { .. })
            || self.past.last().is_none_or(|last| last.base != self.base)
        {
            return false;
        }
        let Some(last) = self.past.pop() else {
            unreachable!("the last mark was read just above")
        };
        self.restore(last);
        true
    }

    /// The draft back at `mark`, to be offered again.
    fn restore(&mut self, mark: Mark) {
        self.base = mark.base.clone();
        self.loops = mark.loops.clone();
        self.loaded_as = mark.loaded_as.clone();
        self.rows = mark.rows.clone();
        self.mark = mark;
        self.offer = Offer::Unsettled(None);
    }

    /// **The draft over `now`, the document's program after it moved,
    /// where the draft goes on rather than reloading bare**: over the
    /// program its own op wrote, it keeps its blank rows and its undo;
    /// over the program its last landed change was made over (an undo
    /// of that change), it is the draft from before that change. `None`
    /// otherwise.
    fn resume(&mut self, now: &ProfileProgram<Formula>) -> Option<Self> {
        let past = core::mem::take(&mut self.past);
        if let Offer::Landed { written, .. } = &self.offer
            && written == now
        {
            let mut loaded = Self::load(self.node, now.clone(), self.said.clone());
            let fits = loaded.loops.len() == self.rows.len()
                && loaded.loops.iter().zip(&self.rows).all(|(steps, rows)| {
                    rows.iter().filter(|row| **row == Row::Step).count() == steps.len()
                });
            if fits {
                loaded.rows.clone_from(&self.rows);
                loaded.mark.rows.clone_from(&self.rows);
            }
            loaded.past = past;
            return Some(loaded);
        }
        let mut past = past;
        let last = past.pop().filter(|last| last.base == *now)?;
        let mut resumed = Self::at(self.node, last.clone(), past, self.said.clone());
        resumed.restore(last);
        Some(resumed)
    }

    /// Whether a row has no verb yet.
    fn has_blank(&self) -> bool {
        self.rows.iter().flatten().any(|row| *row == Row::Blank)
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
        let slot = Self::held_slot((loop_, row), arg);
        // A name typed into the draft is read as the variable `landed`
        // names so; one it does not hold reads nothing, and says why.
        Some(match landed.resolve(&formula) {
            Ok(read) => props::formula_row(landed, slot, slot.label(), &read),
            Err(fault) => props::SlotRow {
                value: Err(props::SlotFault::Unresolved(fault)),
                ..props::formula_row(landed, slot, slot.label(), &formula)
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
        at: (usize, usize),
        arg: StepArg,
        text: &str,
        doc: &Doc<ProfileProgram>,
    ) -> Result<Formula, Refusal> {
        let formula = crate::session::parse_text(doc, text)?;
        Self::admit(at, arg, &formula)?;
        Ok(formula)
    }

    /// Whether argument `arg` of held row `at` takes `formula`: the
    /// edit door's own rule ([`slot_admits`]), in its words.
    fn admit(at: (usize, usize), arg: StepArg, formula: &Formula) -> Result<(), Refusal> {
        slot_admits(Self::held_slot(at, arg), formula)
            .map_err(|error| Refusal::Edit(Box::new(error)))
    }

    /// **What a held field's entry writes into argument `arg` of held
    /// row `at`** — a text, judged ([`Self::judge_text`]) and written as
    /// the formula it reads, or a number, as the literal it types
    /// (`props::typed_formula`) — over whatever the argument held, a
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
            HeldEntry::Text(text) => Self::judge_text((loop_, row), arg, text, doc)?,
            HeldEntry::Literal(formula) => {
                Self::admit((loop_, row), arg, formula)?;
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
                slot: Self::held_slot((loop_, row), arg),
            })?;
        self.loops[loop_][row] = written;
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
        let dimension = arg.dimension();
        let working = props::rendering_unit(dimension, None, notation)?;
        let mut counts: Vec<(UnitDef, usize)> = Vec::new();
        for (each, formula) in self.loops.iter().flatten().flat_map(HeldStep::args) {
            // A zero reads the same in every unit, and says nothing
            // of the one its author writes in.
            if each.dimension() != dimension || formula.literal_value() == Some(0.0) {
                continue;
            }
            let Some(unit) = props::rendering_unit(dimension, formula.display_unit(), notation)
            else {
                continue;
            };
            match counts.iter_mut().find(|(seen, _)| *seen == unit) {
                Some((_, count)) => *count += 1,
                None => counts.push((unit, 1)),
            }
        }
        let most = counts.iter().map(|(_, count)| *count).max().unwrap_or(0);
        let leading: Vec<UnitDef> = counts
            .into_iter()
            .filter(|(_, count)| *count == most)
            .map(|(unit, _)| unit)
            .collect();
        Some(match leading.as_slice() {
            [one] => *one,
            _ => working,
        })
    }

    /// Apply a row edit to held loop `loop_`, and to what each of its
    /// rows was loaded as; a row it makes is written in `notation`.
    ///
    /// The edit names rows as the editor draws them, blank rows
    /// included ([`Self::rows`]). A blank row is the editor's alone:
    /// adding, moving or removing one changes no held step, and
    /// replacing one inserts its step where the row stands.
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
        let made = match &edit {
            RowEdit::Replace { step, .. } | RowEdit::Insert { step, .. } => {
                Some(HeldStep::fresh(*step, notation, &|_| None)?)
            }
            RowEdit::Remove(_) | RowEdit::Move(..) | RowEdit::Clear | RowEdit::Blank(_) => None,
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
        edit.shape(&mut self.loops[loop_], |_| {
            made.unwrap_or_else(|| unreachable!("a row edit that makes a row carries its step"))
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
        Ok(())
    }

    /// Drop held loop `loop_` and what its rows were loaded as: its
    /// committed steps are then steps the program does not keep, and
    /// every other loop's rows keep the ids they hold.
    pub(crate) fn remove_loop(&mut self, loop_: usize) {
        self.rows.remove(loop_);
        self.loaded_as.remove(loop_);
        self.loops.remove(loop_);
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

    /// **Whether a held step lowers against the pen** — reads a
    /// trace, or runs to a written coordinate along its heading — so
    /// that only an evaluation draws the held program.
    pub(crate) fn runs_from_the_pen(&self) -> bool {
        self.loops.iter().flatten().any(HeldStep::runs_from_the_pen)
    }

    /// **The first step a held loop puts out of the order a step that
    /// lowers against the pen needs** ([`sketch::pen_order`]): the
    /// draft waits on it, since the door would refuse the profile
    /// there.
    pub(crate) fn pen_order(&self) -> Option<pncad::document::TraceRefusal> {
        self.loops
            .iter()
            .enumerate()
            .find_map(|(loop_, rows)| sketch::pen_order(rows, program_index(loop_)))
    }

    /// **Every driven argument of a committed step that the held row
    /// loaded as it no longer has** — a re-moded arc dropping the role
    /// an expression drives — at the row as drawn
    /// ([`Self::held_slot`]). The edit door
    /// cannot write the program without writing over that expression,
    /// and its field is locked, so it says what to do instead.
    pub(crate) fn dropped_drivers(&self) -> Vec<SlotId> {
        let mut dropped = Vec::new();
        for (loop_, (steps, loaded_as)) in self.loops.iter().zip(&self.loaded_as).enumerate() {
            for (row, (held, id)) in steps.iter().zip(loaded_as).enumerate() {
                let Some((_, was)) = id.and_then(|id| self.base_step(id)) else {
                    continue;
                };
                let has: Vec<StepArg> = held.args().into_iter().map(|(arg, _)| arg).collect();
                dropped.extend(
                    was.args()
                        .into_iter()
                        .filter(|(arg, formula)| {
                            formula.literal_value().is_none() && !has.contains(arg)
                        })
                        .map(|(arg, _)| Self::held_slot((loop_, row), arg)),
                );
            }
        }
        dropped
    }

    /// **Every driven argument of a held step that reads no one value
    /// in `landed`**, at [`Self::held_slot`], with why: the number beside
    /// it reads nothing. Its expression did not evaluate (a variable it
    /// reads deleted, say), or it reads an index and has a value per
    /// member where a step holds one.
    pub(crate) fn unread_drivers(
        &self,
        landed: &Doc<ProfileProgram>,
    ) -> Vec<(SlotId, pncad::document::Sentence)> {
        let mut unread = Vec::new();
        for (loop_, steps) in self.loops.iter().enumerate() {
            for (row, held) in steps.iter().enumerate() {
                for (arg, formula) in held.args() {
                    if formula.literal_value().is_some() {
                        continue;
                    }
                    let Some(found) = self.held_row(landed, (loop_, row), arg) else {
                        continue;
                    };
                    let why = match &found.value {
                        Ok(props::Reading::One(_)) => continue,
                        Ok(props::Reading::PerMember(members)) => {
                            let indices: Vec<String> = members
                                .over()
                                .iter()
                                .map(crate::tree::spelled_var)
                                .collect();
                            pncad::document::Sentence::from(format!(
                                "it reads index {}, so it has a value per member and the editor \
                                 holds one",
                                indices.join(", ")
                            ))
                        }
                        // Its variables mentions, said by `landed`.
                        Err(fault) => {
                            pncad::document::Said(fault, pncad::document::Speaker::of(landed))
                                .sentence()
                        }
                    };
                    unread.push((found.slot, why));
                }
            }
        }
        unread
    }

    /// **The held program** — what `SessionOp::EditProfile` carries:
    /// each loop's steps as written ([`HeldStep::program`]).
    ///
    /// # Errors
    ///
    /// [`HeldStep::program`]'s: a carrier among other steps.
    pub(crate) fn programs(&self) -> Result<Vec<LoopProgram<Formula>>, RecordedProgramError> {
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

    /// Put the loops back to the program they were loaded from.
    pub(crate) fn revert(&mut self) {
        *self = Self::load(self.node, self.base.clone(), self.said.clone());
    }

    /// **Whether the draft holds anything the document does not** —
    /// changes pending, not yet offered, offered and still to land, or
    /// waiting on another change — which is what letting go of it would
    /// lose. A draft whose op has landed loses nothing but the changes
    /// that waited on it, and a blank row holds no value to lose.
    fn holds_changes(&self) -> bool {
        self.offer.holds_changes(self.differs_from_base())
    }

    /// **Whether "Discard pending changes" has anything to discard**:
    /// a held program the document does not hold, or a blank row.
    pub(crate) fn discardable(&self) -> bool {
        self.differs_from_base() || self.has_blank()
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
        match change {
            Change::Row(loop_, row) => self.edit_row(loop_, row, notation),
            Change::RemoveLoop(loop_) => {
                self.remove_loop(loop_);
                Ok(())
            }
            Change::AddLoop { steps, radius } => self.add_loop(steps, radius, notation),
        }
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

    /// **Offer the draft to the document**, once it [`Self::settles`]
    /// and nothing holds it back (`held_back`: a step order or a
    /// driven argument the editor names itself). `door` is the
    /// document's edit door's verdict on the program
    /// (`DocSession::edit_profile_report`). Answers the one op that
    /// lands the whole draft when the door takes it, which the draft
    /// then waits on ([`Drafts::landed`]); when the door refuses, the
    /// draft is pending with its refusal ([`Self::pending`]).
    pub(crate) fn offer(
        &mut self,
        dragging: bool,
        held_back: bool,
        door: impl FnOnce(
            &ProfileProgram<Formula>,
            Vec<LoopProgram<Formula>>,
            Vec<Vec<Option<StepId>>>,
        ) -> Result<(), Refusal>,
    ) -> Option<SessionOp> {
        if !self.settles(dragging) {
            return None;
        }
        let now = self.marked();
        if now != self.mark {
            self.past.push(core::mem::replace(&mut self.mark, now));
        }
        self.offer = Offer::Quiet;
        if held_back || !self.differs_from_base() {
            return None;
        }
        let loops = match self.programs() {
            Ok(loops) => loops,
            Err(error) => {
                self.offer = Offer::Pending(Pending::Shape(error));
                return None;
            }
        };
        let ids = self.ids();
        match door(&self.base, loops.clone(), ids.clone()) {
            Ok(()) => {
                let op = SessionOp::EditProfile {
                    node: self.node,
                    base: self.base.clone(),
                    loops,
                    ids,
                };
                self.offer = Offer::Landing {
                    op: Box::new(op.clone()),
                    deferred: Vec::new(),
                };
                Some(op)
            }
            Err(refusal) => {
                self.offer = Offer::Pending(Pending::Door(refusal));
                None
            }
        }
    }

    /// **Why the draft is pending**: the refusal of its last offer,
    /// while it still holds what was refused.
    pub(crate) fn pending(&self) -> Option<&Pending> {
        self.offer.refused().filter(|_| self.differs_from_base())
    }
}

// Panicking is a test's failure mechanism (workspace lint note).
#[cfg(test)]
#[allow(clippy::panic)]
impl ProfileEdit {
    /// The committed program the loops were loaded from — what
    /// `SessionOp::EditProfile` carries so the door can refuse numbers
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
    /// picker chose, with no number carried across.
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
    /// Every row goes.
    Clear,
    /// A row with no verb yet goes in at `at` ([`Row::Blank`]).
    Blank(usize),
}

impl RowEdit {
    /// The edit made to a list of one entry per row, where a replaced
    /// or inserted row holds `fresh` of its step.
    fn shape<T>(&self, rows: &mut Vec<T>, fresh: impl FnOnce(&Step<f64>) -> T) {
        match self {
            Self::Replace { index, step } => rows[*index] = fresh(step),
            Self::Remove(index) => {
                rows.remove(*index);
            }
            Self::Insert { at, step } => rows.insert(*at, fresh(step)),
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
            expr_target: None,
            expr_text: String::new(),
            name_draft: None,
            rename_draft: None,
            new_variable_name: String::new(),
            new_variable_open: false,
            new_variable_dimension: None,
            variable_focus: None,
            slot_focus: None,
            step_focus: None,
            step_lit: None,
            new_variable_offer: None,
            placement_value_edits: Vec::new(),
            mate_offset_edits: Vec::new(),
            placement_value_door: None,
            new_doc_name: None,
            on_face_open: false,
            on_face: None,
            on_datum: None,
            trace_face: None,
            on_face_curved: None,
            on_face_before: None,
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
            profile_edit: None,
            dropped: Vec::new(),
            label_text: None,
            creation_labels: BTreeMap::new(),
        }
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

    /// **A form whose op the document ACCEPTED comes to rest** — called
    /// once per op a batch performed without a refusal.
    ///
    /// The profile-on-a-face form closes with its one committed edit, as
    /// a tool does, and lets its face to trace go ([`Self::close_on_face`]):
    /// tracing is the form's option, so the next profile traces only what
    /// it is given. The face it was drawn on stays latched, so a second
    /// profile starts on the same face. The add-variable form closes on
    /// its own declaration.
    ///
    /// A REFUSED add leaves the drafts alone, so correcting what was
    /// refused does not cost what was typed.
    ///
    /// The edit door needs nothing here: an accepted
    /// `SessionOp::EditProfile` changes the program its draft was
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
        if matches!(
            op,
            SessionOp::DrawOnFace { .. } | SessionOp::DrawOnDatum { .. }
        ) {
            self.close_on_face();
        }
        // A reshaped program renumbers its slots, so text held for a
        // profile slot would show on whichever argument takes that
        // number: an editor change landing on its node, or an undo or redo,
        // which may step across one, releases it.
        let reshaped = |target: &(RecipeNodeId, SlotId)| match op {
            SessionOp::EditProfile { node, .. } => *node == target.0,
            SessionOp::Undo | SessionOp::Redo => matches!(target.1, SlotId::Profile { .. }),
            _ => false,
        };
        if self.expr_target.as_ref().is_some_and(reshaped) {
            self.expr_target = None;
            self.expr_text.clear();
        }
        // The add-variable form's own declaration landed: the one
        // naming the variable its field still says. Its row edits it
        // from here.
        if let SessionOp::DeclareVar { name, .. } = op
            && self.new_variable_open
            && name.as_str() == self.new_variable_name.trim()
        {
            self.close_new_variable();
            self.variable_focus = Some(VariableFocus::Declared(name.clone()));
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
            // The one value the creation could not read off what it
            // reads, focused for the person to type over.
            let typed_over = match node {
                Node::Extrude { .. } => Some(SlotId::Distance),
                Node::Fillet { .. } => Some(SlotId::Radius),
                Node::Chamfer { .. } => Some(SlotId::ChamferDistance),
                _ => None,
            };
            self.slot_focus = typed_over.map(|slot| (id, slot));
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
    /// ([`ProfileEdit::rewritten`]), so what its fields show in the new
    /// unit is what lands.
    ///
    /// # Errors
    ///
    /// [`HeldRefusal`] when the node is not a profile the editor can
    /// hold — and the open draft is dropped with it (said, when it
    /// held changes: [`Self::take_dropped`]), so nothing stale
    /// survives the refusal.
    pub(crate) fn profile_edit(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Result<&mut ProfileEdit, HeldRefusal> {
        let current = match doc.node(node) {
            Some(Node::Profile(program)) => Some(sketch::written_program(doc, program)),
            _ => None,
        };
        let held = self.profile_edit.as_mut().filter(|held| held.node == node);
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
                // The changes that waited on an op which landed are made
                // over the program it wrote, and only over that one.
                let deferred = match held.map(|held| &mut held.offer) {
                    Some(Offer::Landed {
                        written: program,
                        deferred,
                    }) if current.as_ref() == Some(program) => core::mem::take(deferred),
                    _ => Vec::new(),
                };
                // The draft goes on over what its own op wrote, or from
                // before its last landed change where an undo took
                // that change back.
                let resumed = match (
                    self.profile_edit.as_mut().filter(|held| held.node == node),
                    current.as_ref(),
                ) {
                    (Some(held), Some(now)) => held.resume(now),
                    _ => None,
                };
                // Changes that waited on a landed op the document no
                // longer holds are not made over another program: the
                // resumed draft goes on without them, and says so.
                let stranded = self.profile_edit.as_ref().is_some_and(|held| {
                    matches!(&held.offer, Offer::Landed { deferred, .. } if !deferred.is_empty())
                });
                let mut loaded = match resumed {
                    Some(resumed) => {
                        if stranded {
                            self.say_dropped(resumed.said.clone(), DropWhy::NotLanded);
                        }
                        resumed
                    }
                    None => {
                        let why = match (&self.profile_edit, &current) {
                            (Some(was), _) if was.node != node => DropWhy::SelectionLeft,
                            (_, None) => DropWhy::NodeGone,
                            (Some(was), Some(_)) if matches!(was.offer, Offer::Landed { .. }) => {
                                DropWhy::NotLanded
                            }
                            _ => DropWhy::DocumentMoved,
                        };
                        self.let_go(why);
                        let base = sketch::held_written(doc, node)?;
                        ProfileEdit::load(node, base, crate::tree::spelled(&doc.spoken(node)))
                    }
                };
                if !deferred.is_empty() {
                    loaded.offer = Offer::Deferred(deferred);
                }
                self.profile_edit = Some(loaded);
            }
        }
        let Some(held) = self.profile_edit.as_mut() else {
            unreachable!("the edit draft was kept or loaded just above")
        };
        Ok(held)
    }

    /// **Bring the held edit draft up to the document, before anything
    /// reads it this frame**: dropped when the selection has left its
    /// node ([`Self::abandon_profile_edit_off`]), reloaded when the
    /// document no longer holds the program it was loaded from (an
    /// undo, a redo, an apply), dropped when that reload refuses. It
    /// never LOADS a draft that is not held — opening one is the
    /// pane's act ([`Self::profile_edit`]). A [`Self::slot_focus`] for
    /// another node than the selected one is let go of here too.
    pub(crate) fn sync_profile_edit(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selected: Option<RecipeNodeId>,
    ) {
        // A focus waiting for a node's row is for that node's surface:
        // a selection elsewhere lets it go, so it never lands on the
        // row later.
        if self
            .slot_focus
            .is_some_and(|(node, _)| Some(node) != selected)
        {
            self.slot_focus = None;
        }
        if self
            .profile_edit
            .as_ref()
            .is_some_and(|held| !matches!(doc.node(held.node), Some(Node::Profile(_))))
        {
            self.let_go(DropWhy::NodeGone);
        }
        self.abandon_profile_edit_off(selected);
        if let Some(node) = self.profile_edit.as_ref().map(|held| held.node) {
            // A refusal drops the draft (`profile_edit`'s contract) and
            // is said by the pane when it next draws.
            let _refused = self.profile_edit(doc, node).is_err();
        }
    }

    /// **What the profile editor holds for its preview**: the loops
    /// of the profile it is open on, at plain numbers as `landed`
    /// reads them (`None` while none is open, or while one of its steps
    /// has no such view: [`ProfileEdit::shapes`]).
    pub(crate) fn door_loops(&self, landed: &Doc<ProfileProgram>, tol: Tol) -> Option<DoorLoops> {
        self.profile_edit
            .as_ref()
            .and_then(|edit| edit.shapes(landed, tol))
            .map(|loops| DoorLoops { loops })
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
        let written = |doc: &Doc<ProfileProgram>, node| match doc.node(node) {
            Some(Node::Profile(program)) => Some(sketch::written_program(doc, program)),
            _ => None,
        };
        let drawn =
            |node| landed.is_some_and(|landed| written(landed, node) == written(committed, node));
        self.profile_edit
            .as_ref()
            .filter(|edit| {
                edit_preview.is_some()
                    && (edit.holds_changes() || edit.has_blank() || !drawn(edit.node))
            })
            .map(|edit| edit.node)
    }

    /// **Drop the edit draft unless `selected` is its node** — the
    /// selection moving off a profile abandons what was typed into it,
    /// as every draft here is abandoned by selecting elsewhere.
    pub(crate) fn abandon_profile_edit_off(&mut self, selected: Option<RecipeNodeId>) {
        let Some(node) = self
            .profile_edit
            .as_ref()
            .map(|held| held.node)
            .filter(|node| Some(*node) != selected)
        else {
            return;
        };
        self.let_go(DropWhy::SelectionLeft);
        // Text a held field refused names a row of the draft it goes with.
        if self
            .expr_target
            .is_some_and(|(at, slot)| at == node && matches!(slot, SlotId::Profile { .. }))
        {
            self.expr_target = None;
            self.expr_text.clear();
        }
    }

    /// **Let go of the edit draft**, recording it as [`Dropped`] for
    /// `why` when it held changes the document does not: the one place
    /// a draft is dropped, so none is dropped unsaid.
    fn let_go(&mut self, why: DropWhy) {
        if let Some(was) = self.profile_edit.take()
            && was.holds_changes()
        {
            self.say_dropped(was.said, why);
        }
    }

    /// Changes of the draft of `said` let go of, for `why`: the one
    /// record of a drop, read by [`Self::take_dropped`].
    fn say_dropped(&mut self, said: String, why: DropWhy) {
        self.dropped.push(Dropped {
            said,
            why,
            editor: Editor::Profile,
        });
    }

    /// **The profile the editor holds changes to**, as the document the
    /// draft was made over spoke it: `None` where letting the draft go
    /// loses nothing.
    pub(crate) fn held_profile(&self) -> Option<&str> {
        self.profile_edit
            .as_ref()
            .filter(|edit| edit.holds_changes())
            .map(|edit| edit.said.as_str())
    }

    /// **The texts typed in these drafts' fields and not in the
    /// document**, of the ones that `goes` takes: a value its field
    /// refused, a name or a label typed and not committed, a number of
    /// the placement editor's, and, kept over a replaced document
    /// ([`Self::document_replaced`]), what a create form's fields hold.
    /// Blank ones are among them.
    ///
    /// Every field is named, so a new one is a text or not before this
    /// compiles.
    pub(crate) fn typed_texts(&self, goes: Goes) -> Vec<&str> {
        let Self {
            // Text.
            expr_target,
            expr_text,
            name_draft,
            rename_draft,
            label_text,
            placement_value_edits,
            mate_offset_edits,
            new_variable_name,
            new_variable_offer,
            creation_labels,
            new_doc_name,
            // The display δ: a way of looking, as the view's moves are.
            delta_text: _,
            // The profile editor's changes are its own answer
            // ([`Self::held_profile`]).
            profile_edit: _,
            // Picks, and which forms are open.
            new_variable_open: _,
            new_variable_dimension: _,
            on_face_open: _,
            on_face: _,
            on_datum: _,
            trace_face: _,
            on_face_curved: _,
            on_face_before: _,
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
            step_lit: _,
            placement_value_door: _,
            dropped: _,
        } = self;
        let refused = expr_target.map(|_| expr_text.as_str());
        let name = name_draft.as_ref().map(|draft| draft.text.as_str());
        let rename = rename_draft.as_ref().and_then(|draft| {
            let seeded = draft.seeded.as_ref().map(ToString::to_string);
            (draft.text != seeded.unwrap_or_default()).then_some(draft.text.as_str())
        });
        let label = label_text.as_ref().map(|(_, text)| text.as_str());
        let values = placement_value_edits.iter().map(|(_, text)| text);
        let offsets = mate_offset_edits.iter().map(|(_, text)| text);
        // The name a refusal offered is not one the person typed.
        let offered = new_variable_offer
            .as_ref()
            .is_some_and(|offer| offer.as_str() == new_variable_name.trim());
        let variable = (!offered).then_some(new_variable_name);
        let kept = variable
            .into_iter()
            .chain(creation_labels.values())
            .chain(new_doc_name)
            .filter(|_| goes == Goes::Everything);
        [refused, name, rename, label]
            .into_iter()
            .flatten()
            .chain(values.chain(offsets).chain(kept).map(String::as_str))
            .collect()
    }

    /// **Undo took back the placement editor's held draft first**
    /// (`crate::tools::Tools::undo_pending`), on the placement `said`:
    /// said with the profile editor's drops, on the same channel.
    pub(crate) fn placement_undone(&mut self, said: String) {
        self.dropped.push(Dropped {
            said,
            why: DropWhy::Undo,
            editor: Editor::Placement,
        });
    }

    /// **Undo takes back the draft's own changes first**: the last
    /// change made over the program the document holds — a pending one,
    /// a blank row, one formed and not yet landed — is taken back
    /// ([`ProfileEdit::take_back`]), said when it was the draft's last;
    /// a draft holding changes no mark reaches is let go of
    /// ([`Self::let_go`], said). Either way the undo is spent and the
    /// history does not step. A blank row alone is no change the
    /// document is without, so it never spends an undo the history
    /// owns: the history steps, and the draft resumes from before its
    /// landed change ([`ProfileEdit::resume`]). Answers whether the
    /// draft took the undo.
    pub(crate) fn undo_pending(&mut self) -> bool {
        let Some(edit) = self.profile_edit.as_mut() else {
            return false;
        };
        if edit.take_back() {
            if !edit.holds_changes() {
                let said = edit.said.clone();
                self.say_dropped(said, DropWhy::Undo);
            }
            return true;
        }
        if !edit.holds_changes() {
            return false;
        }
        self.let_go(DropWhy::Undo);
        true
    }

    /// **The op the editor's draft is waiting on to land**, if one
    /// formed this frame and has not been performed: an undo in the
    /// same batch takes it back before it lands
    /// (`ViewerApp::perform_batch`).
    pub(crate) fn landing(&self) -> Option<&SessionOp> {
        self.profile_edit.as_ref()?.offer.landing()
    }

    /// **`op` was performed**: when it is the op the editor's draft
    /// waits on, the draft now waits on the program it wrote
    /// (`landed`, the document after it) — or, refused, it is offered
    /// again on its next frame, and the changes that waited on it are
    /// let go of, said, since they were made over a program that never
    /// came to be.
    pub(crate) fn landed(&mut self, op: &SessionOp, landed: Option<&Doc<ProfileProgram>>) {
        let Some(edit) = self.profile_edit.as_mut() else {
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
        let written = landed.and_then(|doc| match doc.node(edit.node) {
            Some(Node::Profile(program)) => Some(sketch::written_program(doc, program)),
            _ => None,
        });
        match written {
            Some(program) => {
                edit.offer = Offer::Landed {
                    written: program,
                    deferred,
                }
            }
            None => {
                edit.offer = Offer::Unsettled(None);
                if !deferred.is_empty() {
                    let said = edit.said.clone();
                    self.say_dropped(said, DropWhy::NotLanded);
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
    /// bundle opens its placement editor. Answers the editor's refusal,
    /// for the line, where it cannot open.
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
                self.slot_focus = Some((node, slot));
                None
            }
        }
    }

    /// **Take a refusal's heard lead** ([`crate::recourse::Heard`]), as
    /// the refusal is heard: a variable to create opens the add-variable
    /// form on its name; a held target change opens the placement
    /// editor holding it, over `doc`, the committed document.
    #[must_use = "a held target the editor refuses is only reported if its news is shown"]
    pub(crate) fn take_heard(
        &mut self,
        heard: crate::recourse::Heard,
        tools: &mut crate::tools::Tools,
        doc: &Doc<ProfileProgram>,
    ) -> Option<crate::frame::Message> {
        match heard {
            crate::recourse::Heard::CreateVariable { name } => {
                self.offer_variable(name);
                None
            }
            crate::recourse::Heard::HoldTarget { placement, target } => {
                tools.hold_target(placement, target, doc)
            }
        }
    }

    /// **Offer to declare `name`**, the variable a refused expression
    /// read and the document does not hold: the add-variable form opens
    /// with the name in it and no dimension picked, since the text it
    /// came from does not decide one.
    pub(crate) fn offer_variable(&mut self, name: VarName) {
        self.new_variable_name = name.as_str().to_owned();
        self.new_variable_dimension = None;
        self.new_variable_offer = Some(name);
        self.new_variable_open = true;
    }

    /// **Another document replaced the one these drafts were made
    /// over** (an open, a new document): everything held about that
    /// document goes, and only the chrome stays — text typed into a
    /// form that names nothing in either document, which form is open,
    /// the choices a form offers. The profile editor's draft is said as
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
        let Self {
            delta_text,
            new_variable_open,
            new_variable_name,
            new_variable_dimension,
            new_doc_name,
            on_face_open,
            trace_gesture,
            pattern_kind,
            pattern_output,
            part_instance,
            blend_kind,
            assertion_measure,
            creation_labels,
            dropped,
            // Held about the outgoing document.
            expr_target: _,
            expr_text: _,
            name_draft: _,
            rename_draft: _,
            new_variable_offer: _,
            variable_focus: _,
            slot_focus: _,
            step_focus: _,
            step_lit: _,
            placement_value_edits: _,
            mate_offset_edits: _,
            placement_value_door: _,
            on_face: _,
            on_datum: _,
            trace_face: _,
            on_face_curved: _,
            on_face_before: _,
            trace_shown: _,
            profile_edit: _,
            label_text: _,
        } = core::mem::take(self);
        *self = Self {
            delta_text,
            new_variable_open,
            new_variable_name,
            new_variable_dimension,
            new_doc_name,
            on_face_open,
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

    /// **The faces the forms latch**, the one list of them: what a
    /// takeover moves ([`Self::held`]) and an operation speaks again
    /// ([`Self::respeak`]). The datum the profile-on-a-face form draws on
    /// is a node, not a pick, so it is not on it: no takeover moves a
    /// node; [`Self::respeak`] speaks it again beside these, and
    /// [`Self::survive`] lets it go once the document holds no such
    /// datum, which a face, a name judged where the form reads it, never
    /// needs.
    fn latches(&mut self) -> [&mut Option<HeldPick>; 2] {
        [&mut self.on_face, &mut self.trace_face]
    }

    /// **The picks the forms hold** ([`crate::session::Holds`]): the
    /// latched faces, the one list ([`Self::latches`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.latches()
            .into_iter()
            .flatten()
            .map(|held| crate::session::select::Held::One(held))
            .collect()
    }

    /// **The held picks' nodes, spoken again from `doc`**, the session's
    /// shown document after an operation (`SpokenNode::respoken`'s
    /// rule): a node `doc` holds takes its label now, and one it no
    /// longer holds keeps the last it had.
    pub(crate) fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        for held in self.latches().into_iter().flatten() {
            *held = held.respoken(doc);
        }
        if let Some(datum) = &mut self.on_datum {
            *datum = datum.respoken(doc);
        }
    }

    /// **Keep the placement editor's value and offset edits to its
    /// draft**: [`Self::sync_placement_door`], then
    /// [`Self::retain_placement_values`].
    pub(crate) fn sync_placement_edits(
        &mut self,
        door: Option<&crate::placement::PlaceDoor>,
        coords: &[pncad::document::Coord<pncad::document::Operand>],
    ) {
        self.sync_placement_door(door);
        self.retain_placement_values(coords);
    }

    /// **Drop the placement editor's value and offset edits when its
    /// door changes**: the editor closed (`door` is `None`), opened on
    /// another door, or reloaded its bundle. Called before any of the
    /// editor's fields is drawn, so a field never shows or commits text
    /// typed under another draft.
    pub(crate) fn sync_placement_door(&mut self, door: Option<&crate::placement::PlaceDoor>) {
        if self.placement_value_door.as_ref() != door {
            self.placement_value_edits.clear();
            self.mate_offset_edits.clear();
            self.placement_value_door = door.cloned();
        }
    }

    /// **Drop each value edit whose freedom the draft no longer lists**
    /// (`coords`), with its row.
    pub(crate) fn retain_placement_values(
        &mut self,
        coords: &[pncad::document::Coord<pncad::document::Operand>],
    ) {
        self.placement_value_edits
            .retain(|(coord, _)| coords.contains(coord));
    }

    /// **The face the viewport marks as held** (`crate::marks::Held`):
    /// the face the profile is drawn on, while the profile-on-a-face
    /// form was `drawn` on the last frame
    /// (`ProfileDoors::create`), the one read of whether the form is on
    /// screen — a form behind its door, in a folded section or in a
    /// pane not drawn holds nothing a reader can see.
    pub(crate) fn marked_face(&self, drawn: bool) -> Option<&FaceSelection> {
        self.on_face
            .as_ref()
            .filter(|_| drawn && self.on_face_open)
            .map(HeldPick::face)
    }

    /// **The latches a trace is to be read for** — when the form was
    /// `drawn` on the last frame (the read [`Self::marked_face`] takes),
    /// both the face drawn on and the face to trace are held, and the trace shown was
    /// not read for them against `landed`. Drops the trace shown
    /// otherwise.
    pub(crate) fn trace_wanted(
        &mut self,
        drawn: bool,
        landed: Option<&Arc<Evaluation<f64>>>,
    ) -> Option<(FaceSelection, FaceSelection)> {
        let (true, Some(plane), Some(face)) = (
            drawn && self.traces(),
            self.on_face.as_ref().map(HeldPick::face),
            self.trace_face.as_ref().map(HeldPick::face),
        ) else {
            self.trace_shown = None;
            return None;
        };
        let current = self.trace_shown.as_ref().is_some_and(|shown| {
            shown.plane == *plane
                && shown.face == *face
                && landed.is_some_and(|ev| Weak::ptr_eq(&shown.against, &Arc::downgrade(ev)))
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

    /// **A pick landed while the profile-on-a-face form is open**: a
    /// flat face picked is the face drawn on, latched over whatever the
    /// form held, as a tool takes its picks from the viewport; a curved
    /// face is not latched, and the form says so while it stays selected
    /// ([`Self::on_face_curved`]). Only a `Select` is a pick: a link
    /// followed to a face moves the selection and no latch, as it seats
    /// nothing in an open tool. Read where the pick lands, not where the
    /// form paints, so each new pick re-points the latch once; the
    /// form's door latches the face selected when it opens
    /// (`CreatePanel::profile_on_face_ui`).
    #[must_use = "a datum latched over a face says what it let go"]
    pub(crate) fn selection_landed(
        &mut self,
        op: &SessionOp,
        doc: &Doc<ProfileProgram>,
        evaluation: Option<&Evaluation<f64>>,
    ) -> Option<Sentence> {
        if !self.on_face_open {
            return None;
        }
        // select-pick: admitted — `Drafts::selection_landed` reads a picked face, or datum, into
        // the open profile-on-a-face form, as `Tools::feed` reads picks
        let SessionOp::Select(selection) = op else {
            return None;
        };
        let face = match selection {
            crate::session::Selection::Face(face) => face,
            crate::session::Selection::Node(node) => {
                let let_go: Vec<HeldPick> = [&self.on_face, &self.trace_face]
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect();
                if !self.latch_on_datum(*node, doc) || let_go.is_empty() {
                    return None;
                }
                return Some(let_go_said(&let_go, Speaker::of(doc)));
            }
            _ => return None,
        };
        let before = self.on_face.clone();
        if self.latch_on_face(face, doc, evaluation) {
            self.on_face_before = Some(before);
        }
        None
    }

    /// **`face` latched as the face to trace**, by its button: the face
    /// selected to latch it re-pointed `on` as it landed
    /// ([`Self::selection_landed`]), so `on` gets back what it held; a
    /// curved face selected to latch it was refused as the face drawn on
    /// ([`Self::on_face_curved`]), and latched here it is a refusal no
    /// longer.
    pub(crate) fn latch_trace(&mut self, face: &FaceSelection, doc: &Doc<ProfileProgram>) {
        if self
            .on_face
            .as_ref()
            .is_some_and(|held| held.face() == face)
            && let Some(before) = self.on_face_before.take()
        {
            self.on_face = before;
        }
        if self.on_face_curved.as_ref() == Some(face) {
            self.on_face_curved = None;
        }
        latch(&mut self.trace_face, doc, face);
    }

    /// **`face` latched as the face drawn on**, where it is flat; a
    /// curved face is remembered instead ([`Self::on_face_curved`]).
    /// A face whose carrier does not read is latched: the form's own
    /// read of it says why. Whether it latched.
    pub(crate) fn latch_on_face(
        &mut self,
        face: &FaceSelection,
        doc: &Doc<ProfileProgram>,
        evaluation: Option<&Evaluation<f64>>,
    ) -> bool {
        let flat = evaluation.is_none_or(|evaluation| {
            // standing-read: admitted — asks only whether a picked face is flat, to latch it; one
            // that does not read is latched, and the form's own read of it says why
            pncad::select::face_carrier_kind(evaluation, face.node, &face.name)
                .map_or(true, |kind| kind == pncad::prelude::SurfaceKind::Plane)
        });
        if flat {
            latch(&mut self.on_face, doc, face);
            self.on_datum = None;
            self.on_face_curved = None;
            self.on_face_before = None;
        } else {
            self.on_face_curved = Some(face.clone());
        }
        flat
    }

    /// **The form's survival step** for the datum it draws on: a datum the
    /// document `doc` no longer holds as a datum (a delete, an undo of its
    /// insert) is let go, and the sentence saying so answered, by the
    /// label it last had. A latched face is a name, judged where the form reads it; a
    /// datum is a node, so it is judged here, once per frame as the open
    /// tool's picks are (`ViewerApp::survive_tools`).
    pub(crate) fn survive(&mut self, doc: &Doc<ProfileProgram>) -> Option<Sentence> {
        let datum = self
            .on_datum
            .take_if(|datum| !doc.node(datum.id()).is_some_and(Node::is_datum))?;
        Some(pncad::document::sentence!(
            format_args!(
                "{}: the {} (",
                FormKind::ProfileOnFace.label(),
                FaceRole::DrawnOn.name()
            ),
            // As it was last spoken: the document holds it no longer.
            Speaker::of(doc).mention(&datum),
            ") is no longer in the document as a datum; the form let it go"
        ))
    }

    /// **`node` latched as the datum drawn on**, where it is one, in
    /// place of a face; the form draws on a datum tracing nothing, so a
    /// face to trace goes. Whether it latched.
    pub(crate) fn latch_on_datum(&mut self, node: RecipeNodeId, doc: &Doc<ProfileProgram>) -> bool {
        if !doc.node(node).is_some_and(Node::is_datum) {
            return false;
        }
        self.on_datum = Some(doc.spoken(node));
        self.on_face = None;
        self.on_face_curved = None;
        self.on_face_before = None;
        self.trace_face = None;
        self.trace_shown = None;
        true
    }

    /// **The profile-on-a-face form closes**, by its commit or its
    /// Cancel, and lets its face to trace go, with the trace it showed.
    pub(crate) fn close_on_face(&mut self) {
        self.on_face_open = false;
        self.trace_face = None;
        self.trace_shown = None;
        self.on_face_curved = None;
        self.on_face_before = None;
    }

    /// **Whether the profile-on-a-face form is open**, and so reads a
    /// trace where it holds a face to trace.
    pub(crate) fn traces(&self) -> bool {
        self.on_face_open
    }

    /// **The profile-on-a-face form's op**: an empty profile drawn on the
    /// latched datum ([`SessionOp::DrawOnDatum`]), or a profile drawn on
    /// the latched face's chart. Where a face to trace is latched too, it
    /// traces that face, its one chain the traced template
    /// ([`traced_template`]) with the trace's steps between its halves;
    /// otherwise it is an empty profile the editor fills.
    ///
    /// # Errors
    ///
    /// [`SeatError::NoFace`] naming [`FaceRole::DrawnOn`] while no face
    /// or datum is latched to draw on, and the template's chain refused at the
    /// lift.
    pub(crate) fn on_face_op(&self, notation: Notation) -> Result<SessionOp, CommitFault> {
        if let Some(datum) = &self.on_datum {
            return Ok(SessionOp::DrawOnDatum { datum: datum.id() });
        }
        let on = self.on_face.as_ref().ok_or(SeatError::NoFace {
            role: FaceRole::DrawnOn,
        })?;
        let (traced, chains) = match &self.trace_face {
            Some(face) => {
                let (steps, after) = traced_template();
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
    /// The author's length unit, in metres: what the place and the size
    /// are round numbers of.
    pub(crate) unit: f64,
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
/// does; a rectangle is half the outline's width and height, scaled
/// down to fit. A size too small for the grid is the largest round
/// number that fits. With nothing drawn, a circle of diameter
/// [`sketch::NOTHING_DRAWN`] or a square of that side on the origin.
///
/// **A new loop never crosses one drawn**: with no room inside the
/// outline, `None`, which the editor says rather than add a loop that
/// fails the profile.
///
/// A path starts as no steps: one row with no verb yet
/// ([`ProfileEdit::add_loop`]), whose verb the person picks.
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
                _ => vec![Step::Rectangle {
                    centre: Point2::origin(),
                    width: sketch::NOTHING_DRAWN,
                    height: sketch::NOTHING_DRAWN,
                }],
            },
            false,
        ));
    };
    let Some([lo, hi]) = sketch::span(outer.iter().map(|&at| [at, at])) else {
        unreachable!("an outline of three points spans a box")
    };
    let [w, h] = [hi[0] - lo[0], hi[1] - lo[1]];
    let step = round_step(w.min(h) / 16.0, room.unit);
    let (spot, clear) = free_spot(outer, room.drawn, [lo, hi], step)?;
    // What fits at the spot, a round number of `step` where one does.
    let within = |room_for: f64| round_within(room_for, step, room.unit);
    match kind {
        ShapeKind::Circle => {
            let wanted = room
                .like
                .unwrap_or_else(|| round_down(0.25 * w.min(h), step));
            let fits = clear >= 1.5 * wanted;
            let radius = if fits { wanted } else { within(clear / 1.5)? };
            Some((
                vec![Step::Circle {
                    centre: spot,
                    radius,
                }],
                fits && room.like.is_some(),
            ))
        }
        _ => {
            let (width, height) = (round_down(0.5 * w, step), round_down(0.5 * h, step));
            let half_diagonal = 0.5 * length_of(width, height);
            let scale = (clear / (1.5 * half_diagonal)).min(1.0);
            let shrink = |side: f64| {
                if scale < 1.0 {
                    within(scale * side)
                } else {
                    Some(side)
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
/// on along it 10 mm, and home — a triangle whichever way the trace
/// heads. Every number is the editor's to change once the profile is
/// in.
pub(crate) fn traced_template() -> (Vec<Step<f64>>, usize) {
    (
        vec![
            Step::At(Point2::origin()),
            Step::Toward { dx: 0.0, dy: 1.0 },
            Step::Line(0.01),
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
    /// A draft field is not a value a literal may hold.
    Dimension(DimensionError),
    /// A profile draft is not a program's shape.
    Program(RecordedProgramError),
    /// A traced path does not lower.
    Traced(sketch::TracedLoopError),
    /// The session refused what a default is read off: a pattern's
    /// spacing, measured off its body.
    Refused(Box<Refusal>),
    /// A pattern row's default spacing could not be written.
    Spacing(crate::combine::RowSpacingFault),
}

impl CommitFault {
    /// **Whether the commit is withheld over this fault** before the
    /// click: a pick it waits for, the fault the form itself is still
    /// short of. A literal or a measure the click would be refused over
    /// is said at the click.
    pub(crate) fn withholds(&self) -> bool {
        match self {
            Self::Seat(_) => true,
            Self::Dimension(_)
            | Self::Program(_)
            | Self::Traced(_)
            | Self::Refused(_)
            | Self::Spacing(_) => false,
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

impl From<Refusal> for CommitFault {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(Box::new(refusal))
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
            Self::Dimension(error) => error.fmt(f),
            Self::Program(error) => error.fmt(f),
            Self::Traced(error) => error.fmt(f),
            Self::Refused(refusal) => refusal.fmt(f),
            Self::Spacing(fault) => fault.fmt(f),
        }
    }
}

/// Each fault's words; a refusal's through [`crate::tree::said`].
impl crate::tree::Plain for CommitFault {}

/// **A form's face latch takes `face`**: held as a pick is
/// ([`HeldPick::new`]), its nodes as `doc` speaks them now. The face it already holds is kept as held, so its labels
/// stay the ones it kept while the selection stays on it (a later edit
/// may have taken a node `doc` no longer speaks).
pub(crate) fn latch(slot: &mut Option<HeldPick>, doc: &Doc<ProfileProgram>, face: &FaceSelection) {
    if slot.as_ref().is_some_and(|held| held.face() == face) {
        return;
    }
    *slot = Some(HeldPick::new(doc, face.clone()));
}

/// **What a datum latched over the form's faces says**: that it draws on
/// the datum now, and which faces it let go, each as it was said.
fn let_go_said(let_go: &[HeldPick], by: Speaker<'_>) -> Sentence {
    let faces: Vec<String> = let_go
        .iter()
        .map(|held| crate::tree::said(&pncad::document::Said(held, by).sentence()))
        .collect();
    Sentence::from(format!(
        "{}: drawing on the selected datum; let go: {}",
        FormKind::ProfileOnFace.label(),
        faces.join(", ")
    ))
}

/// **A form's latch row, said**: the held pick by `by` ([`HeldPick`]), a
/// node `by` no longer holds as the latch kept it; the empty pick's one
/// spelling ([`crate::seats::NONE_PICKED`]) while nothing is held.
pub(crate) fn latch_said(held: Option<&HeldPick>, by: Speaker<'_>) -> String {
    held.map_or_else(
        || crate::seats::NONE_PICKED.to_owned(),
        |held| crate::tree::said(&pncad::document::Said(held, by).sentence()),
    )
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{
        CancelToken, Doc, DocEdit, EvalOptions, Node, ProfileProgram, RecipeNodeId, evaluate,
    };
    use pncad::geom_core::{Point2, Tol};
    use pncad::profile::{ArcData, Step, Target};

    use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};

    use super::{Drafts, ProfileEdit, RowEdit};
    use crate::forms::ShapeKind;
    use crate::loss::Goes;
    use crate::props::Notation;
    use crate::session::FaceSelection;
    use crate::session::SessionOp;
    use crate::sketch;
    use crate::test_support::{inserted, try_edited, try_inserted};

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
                path: vec![RoleSeg::Cap(CapEnd::Start)],
            },
            node,
            body: 0,
        };
        let gesture = sketch::TraceGesture {
            sense: pncad::document::TraceSense::Against,
            ..sketch::TraceGesture::default()
        };
        let notice = super::Dropped {
            said: "Profile".to_owned(),
            why: super::DropWhy::Undo,
            editor: super::Editor::Profile,
        };
        let mut drafts = Drafts {
            // Chrome.
            delta_text: Some("0.1".to_owned()),
            new_variable_open: true,
            new_variable_name: "zz".to_owned(),
            new_variable_dimension: Some(Dimension::Length),
            new_doc_name: Some("next".to_owned()),
            on_face_open: true,
            trace_gesture: gesture,
            pattern_kind: PatternLayoutChoice::Circular,
            pattern_output: PatternOutputChoice::Fused,
            part_instance: 3,
            blend_kind: BlendKindChoice::Chamfer,
            assertion_measure: AssertionMeasure::Gap,
            dropped: vec![notice.clone()],
            // Held about the document.
            expr_target: Some((node, SlotId::Distance)),
            expr_text: "zz/2".to_owned(),
            name_draft: Some(super::NameDraft {
                node,
                slot: SlotId::Distance,
                var: VarId::new(0, 5),
                share: false,
                text: "depth".to_owned(),
            }),
            new_variable_offer: Some(VarName::from_static("zz")),
            variable_focus: Some(super::VariableFocus::Var(VarId::new(0, 5))),
            placement_value_edits: vec![(
                <Coord<Operand>>::slide(TargetAxis::X),
                "5 mm".to_owned(),
            )],
            mate_offset_edits: vec![((node, 0), "5 mm".to_owned())],
            placement_value_door: Some(crate::placement::PlaceDoor {
                placement: node,
                base: crate::session::PlacementBase {
                    target: Operand::Var(VarId::WORLD),
                    constraints: Vec::new(),
                },
            }),
            trace_shown: Some(super::TraceShown {
                plane: face.clone(),
                face,
                against: std::sync::Weak::new(),
                read: Err(crate::session::SketchTraceFault::Unevaluated),
            }),
            profile_edit: Some(ProfileEdit::load(
                node,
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
        assert!(drafts.on_face_open, "the profile-on-a-face form stays open");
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
            (drafts.expr_target, drafts.expr_text.as_str()),
            (None, ""),
            "the refused text"
        );
        assert_eq!(drafts.name_draft, None, "the naming field");
        assert_eq!(drafts.new_variable_offer, None, "the offer");
        assert_eq!(drafts.variable_focus, None, "the row to focus");
        assert!(
            drafts.placement_value_edits.is_empty()
                && drafts.mate_offset_edits.is_empty()
                && drafts.placement_value_door.is_none(),
            "the placement editor's typed values and offsets"
        );
        assert!(drafts.trace_shown.is_none(), "the trace shown");
        assert!(drafts.profile_edit.is_none(), "the profile editor's draft");
        assert_eq!(drafts.label_text, None, "the rename");
    }

    /// A labelled creation settles its form as the bare creation does,
    /// and spends the label draft of the kind it minted — only once it
    /// has landed, and only that kind's.
    #[test]
    fn a_landed_creation_spends_its_kinds_label_draft_and_settles_its_form() {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("drafts-creation-landed", tol);
        let mut drafts = Drafts {
            on_face_open: true,
            ..Drafts::default()
        };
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
        let face = FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: profile,
                path: vec![RoleSeg::Cap(CapEnd::Start)],
            },
            node: profile,
            body: 0,
        };
        let creation = crate::session::Creation::of(SessionOp::DrawOnFace {
            face: face.clone(),
            traced: vec![face],
            chains: Vec::new(),
        })
        .expect("a profile on a face creates a node");
        drafts.accepted(&SessionOp::CreateLabelled {
            creation,
            label: pncad::document::Label::new("sketch").expect("a label"),
        });
        assert!(
            !drafts.on_face_open,
            "the labelled add settles the form as the bare one does"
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
                unit: 0.001,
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
                unit: 0.001,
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
                    unit: 0.001,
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
                    unit: 1.0,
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
            .expect("the square lowers"),
        ];
        let node = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, tol).expect("the square is a profile");
        (doc, Drafts::default(), profile)
    }

    /// **What a draft says it would lose**: the profile it holds changes
    /// to, and none while it holds none; each text typed and not
    /// committed, a rename only where it differs from the name.
    #[test]
    fn typed_texts_and_a_changed_profile_would_be_lost() {
        use pncad::document::{Coord, SlotId, TargetAxis, VarId, VarName};
        let (doc, mut drafts, profile) = authored_as_a_square();
        drafts.profile_edit(&doc, profile).expect("held");
        assert_eq!(drafts.held_profile(), None, "as committed");
        assert!(drafts.typed_texts(Goes::Document).is_empty());
        let edit = drafts.profile_edit(&doc, profile).expect("held");
        edit.remove_loop(0);
        edit.changed();
        assert_eq!(
            drafts.held_profile(),
            Some(crate::tree::spelled(&doc.spoken(profile)).as_str())
        );

        let var = VarId::new(0, 3);
        let named = VarName::from_static("width");
        let rename = |text: &str| super::RenameDraft {
            var,
            seeded: Some(named.clone()),
            text: text.to_owned(),
        };
        drafts.rename_draft = Some(rename("width"));
        assert!(
            drafts.typed_texts(Goes::Document).is_empty(),
            "the name it has"
        );
        drafts.expr_target = Some((profile, SlotId::Distance));
        drafts.expr_text = "3 furlongs".to_owned();
        drafts.name_draft = Some(super::NameDraft {
            node: profile,
            slot: SlotId::Distance,
            var,
            share: false,
            text: "depth".to_owned(),
        });
        drafts.rename_draft = Some(rename("breadth"));
        drafts.label_text = Some((profile, "post".to_owned()));
        drafts.placement_value_edits = vec![(Coord::slide(TargetAxis::X), "5 mm".to_owned())];
        drafts.mate_offset_edits = vec![((profile, 0), "6 mm".to_owned())];
        assert_eq!(
            drafts.typed_texts(Goes::Document),
            ["3 furlongs", "depth", "breadth", "post", "5 mm", "6 mm"]
        );
        drafts.new_variable_name = "gap".to_owned();
        drafts.creation_labels.insert("Extrude", "plate".to_owned());
        drafts.new_doc_name = Some("next".to_owned());
        drafts.delta_text = Some("0.1".to_owned());
        assert_eq!(
            drafts.typed_texts(Goes::Document).len(),
            6,
            "the forms outlive the document"
        );
        assert_eq!(
            drafts.typed_texts(Goes::Everything)[6..],
            ["gap", "plate", "next"]
        );
        drafts.document_replaced();
        assert!(
            drafts.typed_texts(Goes::Document).is_empty(),
            "all of them go with it"
        );
        assert_eq!(
            drafts.typed_texts(Goes::Everything),
            ["gap", "plate", "next"],
            "and the forms' stay"
        );
        drafts.offer_variable(VarName::from_static("zz"));
        assert_eq!(
            drafts.typed_texts(Goes::Everything),
            ["plate", "next"],
            "a name offered is not typed"
        );
        assert_eq!(drafts.held_profile(), None);
    }

    /// **Refused text held for a profile slot is released when the
    /// program may have been reshaped under it** — an editor change landing
    /// on its node, an undo or a redo — since the slot's number then
    /// names whichever argument took it. An op that reshapes nothing,
    /// or a history move with the text held on a slot that is not a
    /// profile step's, keeps it.
    #[test]
    fn a_held_refused_expression_is_released_when_its_program_may_reshape() {
        use pncad::document::{SlotId, StepArg};

        let (doc, mut drafts, profile) = authored_as_a_square();
        let base = drafts
            .profile_edit(&doc, profile)
            .expect("held")
            .base()
            .clone();
        let slot = SlotId::Profile {
            loop_: 0,
            step: 1,
            arg: StepArg::TargetX,
        };
        let apply = |node| SessionOp::EditProfile {
            node,
            base: base.clone(),
            loops: Vec::new(),
            ids: Vec::new(),
        };
        let hold = |drafts: &mut Drafts, target| {
            drafts.expr_target = Some(target);
            drafts.expr_text = "w +".to_owned();
        };
        let held = |drafts: &Drafts| drafts.expr_target.is_some() && !drafts.expr_text.is_empty();
        for (target, op, kept) in [
            ((profile, slot), apply(profile), false),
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
    fn applied(doc: &Doc<ProfileProgram>, edit: &ProfileEdit) -> Doc<ProfileProgram> {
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
            .profile_edit(&doc, profile)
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
    /// **The placement editor's value edits live with its draft**: a
    /// freedom's typed text survives frames of the same draft, goes with
    /// its row when the draft stops listing the freedom, and all of it
    /// goes when the door changes (a reload's bundle) or the editor closes.
    #[test]
    fn the_placement_editors_value_edits_live_with_its_draft() {
        use crate::placement::PlaceDoor;
        use pncad::document::{Coord, Operand, RecipeNodeId, TargetAxis};
        let x = || <Coord<Operand>>::slide(TargetAxis::X);
        let y = || <Coord<Operand>>::slide(TargetAxis::Y);
        let base = |constraints| crate::session::PlacementBase {
            target: Operand::Var(pncad::document::VarId::WORLD),
            constraints,
        };
        let door = PlaceDoor {
            placement: RecipeNodeId::new(0, 7),
            base: base(Vec::new()),
        };
        let reloaded = PlaceDoor {
            placement: RecipeNodeId::new(0, 7),
            base: base(pncad::document::stand().bundle()),
        };
        let mut drafts = Drafts::default();
        drafts.sync_placement_edits(Some(&door), &[x(), y()]);
        drafts.placement_value_edits = vec![(x(), "5 mm".to_owned()), (y(), "6 mm".to_owned())];
        drafts.sync_placement_edits(Some(&door), &[x(), y()]);
        assert_eq!(
            drafts.placement_value_edits.len(),
            2,
            "kept across frames of one draft"
        );
        drafts.sync_placement_edits(Some(&door), &[x()]);
        assert_eq!(
            drafts.placement_value_edits,
            [(x(), "5 mm".to_owned())],
            "y's row left"
        );
        drafts.sync_placement_edits(Some(&reloaded), &[x()]);
        assert!(
            drafts.placement_value_edits.is_empty(),
            "a reload drops the edits"
        );
        drafts.placement_value_edits = vec![(x(), "5 mm".to_owned())];
        drafts.sync_placement_edits(
            Some(&PlaceDoor {
                placement: RecipeNodeId::new(0, 9),
                base: base(Vec::new()),
            }),
            &[x()],
        );
        assert!(
            drafts.placement_value_edits.is_empty(),
            "another door drops the edits"
        );
        drafts.placement_value_edits = vec![(x(), "5 mm".to_owned())];
        drafts.sync_placement_edits(None, &[]);
        assert!(
            drafts.placement_value_edits.is_empty(),
            "a closed editor holds none"
        );
    }

    #[test]
    fn the_edit_draft_reloads_on_undo_and_is_abandoned_off_selection() {
        let (before, mut drafts, profile) = authored_as_a_square();
        let moved_to = Step::LineTo(Target::Point(Point2::new(0.02, 0.0)));
        let same_step = |a: Step<f64>, b: Step<f64>| {
            sketch::authors_same_loops(
                &[vec![Step::At(Point2::origin()), a]],
                &[vec![Step::At(Point2::origin()), b]],
            )
        };
        let edit = drafts.profile_edit(&before, profile).expect("held");
        edit.set_step(&before, (0, 1), moved_to);
        assert!(edit.differs_from_base());
        // Held across frames while the document stands still.
        let edit = drafts.profile_edit(&before, profile).expect("held");
        assert!(
            edit.differs_from_base(),
            "the typed number survived a second read"
        );
        let after = applied(&before, edit);
        let edit = drafts.profile_edit(&after, profile).expect("held");
        assert!(
            !edit.differs_from_base(),
            "the applied program is the new base"
        );
        assert!(same_step(edit.step_at(&after, (0, 1)), moved_to));
        // Undo: the document the history steps back to.
        let edit = drafts.profile_edit(&before, profile).expect("held");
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
        drafts.abandon_profile_edit_off(Some(profile));
        assert!(drafts.profile_edit.is_some(), "still selected, still held");
        drafts.abandon_profile_edit_off(None);
        assert!(drafts.profile_edit.is_none(), "selection left, draft gone");
        // A node the editor cannot hold leaves nothing stale behind.
        assert!(
            drafts
                .profile_edit(&before, RecipeNodeId::new(0, 0))
                .is_err()
        );
        assert!(drafts.profile_edit.is_none());
    }

    /// A draft of a one-loop profile of `steps`, committed on a fresh
    /// document; `(doc, drafts, profile)`.
    fn held_path(steps: Vec<Step<f64>>) -> (Doc<ProfileProgram>, Drafts, RecipeNodeId) {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("drafts-ids", tol);
        let loops =
            vec![sketch::path_program(&steps, Notation::CANONICAL, &|_, _| None).expect("finite")];
        let node = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, tol).expect("a profile");
        (doc, Drafts::default(), profile)
    }

    /// The held loop 0 of `edit` at plain numbers, as `doc` reads it.
    fn drawn_steps(edit: &ProfileEdit, doc: &Doc<ProfileProgram>) -> Vec<Step<f64>> {
        edit.shapes(doc, Tol::witness())
            .expect("every step has a view")
            .remove(0)
    }

    /// **A row with no verb yet is the editor's alone, and its verb
    /// places a step that keeps the loop valid.** On the closed square,
    /// a blank row after each step but the closing one reshapes no
    /// held step and writes no program, yet is a change to discard; a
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
            let edit = drafts.profile_edit(&doc, profile).expect("held");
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
            assert!(edit.discardable(), "row {at}: a blank row is discarded");
            let steps = drawn_steps(edit, &doc);
            let placed =
                sketch::placed_step(Verb::LineTo, None, (&steps[..at], &steps[at..]), None, tol);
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
        let edit = drafts.profile_edit(&doc, profile).expect("held");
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

    /// **Undo takes back the editor's changes one at a time, a landed
    /// one too.** A blank row added, then its verb picked and landed:
    /// the first undo is the history's (the landing), and the draft
    /// reopens as it stood before that change, its blank row back; the
    /// second takes back the blank row, said as the draft's last
    /// pending change gone.
    #[test]
    fn undo_takes_back_the_drafts_changes_one_at_a_time() {
        use super::Row::{Blank, Step as Held};
        use pncad::profile::Verb;
        let tol = Tol::witness();
        let (before, mut drafts, profile) = held_path(crate::test_support::square_path());
        let take = |_: &ProfileProgram<pncad::document::Formula>, _, _| Ok(());
        let edit = drafts.profile_edit(&before, profile).expect("held");
        edit.edit_row(0, RowEdit::Blank(4), Notation::CANONICAL)
            .expect("blank");
        edit.changed();
        assert!(
            edit.offer(false, false, take).is_none(),
            "a blank row offers nothing"
        );
        let steps = drawn_steps(edit, &before);
        let placed = sketch::placed_step(Verb::LineTo, None, (&steps[..4], &steps[4..]), None, tol);
        edit.edit_row(
            0,
            RowEdit::Replace {
                index: 4,
                step: placed,
            },
            Notation::CANONICAL,
        )
        .expect("filled");
        edit.changed();
        let op = edit
            .offer(false, false, take)
            .expect("the filled row is offered");
        let after = applied(&before, edit);
        drafts.landed(&op, Some(&after));
        let edit = drafts.profile_edit(&after, profile).expect("held");
        assert_eq!(edit.rows(0), [Held; 6], "landed, the filled row is a step");
        assert!(
            !drafts.undo_pending(),
            "a landed change is the history's to undo"
        );
        let edit = drafts.profile_edit(&before, profile).expect("held");
        assert_eq!(
            edit.rows(0),
            [Held, Held, Held, Held, Blank, Held],
            "undone, the draft is as it stood before the landed change"
        );
        assert!(
            drafts.undo_pending(),
            "the blank row is the draft's to undo"
        );
        let edit = drafts.profile_edit(&before, profile).expect("held");
        assert_eq!(edit.rows(0), [Held; 5], "the blank row is taken back");
        assert!(!edit.discardable());
        assert!(
            drafts
                .take_dropped()
                .iter()
                .any(|dropped| dropped.why == super::DropWhy::Undo),
            "said"
        );
        assert!(!drafts.undo_pending(), "nothing left for the draft to undo");
    }

    /// **A blank row left over a landed change does not spend its
    /// undo.** A blank row added to the square, then a corner moved
    /// and landed: the draft goes on over the landing with its blank
    /// row, and Undo is the history's — the draft reopens as it stood
    /// before the move, blank row and all, nothing said dropped.
    #[test]
    fn a_blank_row_left_over_a_landed_change_leaves_its_undo_to_the_history() {
        use super::Row::{Blank, Step as Held};
        let (before, mut drafts, profile) = held_path(crate::test_support::square_path());
        let take = |_: &ProfileProgram<pncad::document::Formula>, _, _| Ok(());
        let edit = drafts.profile_edit(&before, profile).expect("held");
        edit.edit_row(0, RowEdit::Blank(4), Notation::CANONICAL)
            .expect("blank");
        edit.changed();
        assert!(edit.offer(false, false, take).is_none());
        let moved = Step::LineTo(Target::Point(Point2::new(0.02, 0.0)));
        edit.edit_row(
            0,
            RowEdit::Replace {
                index: 1,
                step: moved,
            },
            Notation::CANONICAL,
        )
        .expect("moved");
        edit.changed();
        let op = edit.offer(false, false, take).expect("the move is offered");
        let after = applied(&before, edit);
        drafts.landed(&op, Some(&after));
        let edit = drafts.profile_edit(&after, profile).expect("held");
        assert_eq!(edit.rows(0), [Held, Held, Held, Held, Blank, Held]);
        assert!(
            !drafts.undo_pending(),
            "the landed move is the history's to undo, blank row or no"
        );
        let edit = drafts.profile_edit(&before, profile).expect("held");
        assert_eq!(
            edit.rows(0),
            [Held, Held, Held, Held, Blank, Held],
            "the draft reopens from before the move"
        );
        assert!(!edit.differs_from_base(), "over the square as it was");
        assert!(drafts.take_dropped().is_empty(), "nothing was lost");
    }

    /// **A held step is its committed step through every row edit
    /// around it**: an insert is new, a removal is dropped, a reorder
    /// moves the id with its row, and a moved number or a changed
    /// target form is still the step. A verb re-picked in the row's
    /// combo is a fresh step, and so is a verb changed any other way.
    #[test]
    fn a_held_step_keeps_its_id_through_row_edits_and_loses_it_with_its_verb() {
        let (doc, mut drafts, profile) = authored_as_a_square();
        let edit = drafts.profile_edit(&doc, profile).expect("held");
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
        let continued = Step::ContinueTo(Target::Point(Point2::new(0.0, 0.02)));
        edit.set_step(&doc, (0, 2), continued);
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
            Step::At(Point2::new(-0.01, 0.0)),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Point(Point2::new(0.01, 0.0)),
                b: 1.0,
            }),
            Step::LineTo(Target::Start),
        ]);
        let edit = drafts.profile_edit(&doc, profile).expect("held");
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
        let edit = drafts.profile_edit(&doc, profile).expect("held");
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
        drafts.profile_edit(&doc, profile).expect("held");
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
        drafts.profile_edit.as_mut().expect("held").set_step(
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
        drafts.profile_edit(&doc, profile).expect("held");
        drafts.profile_edit.as_mut().expect("held").set_step(
            &doc,
            (0, 2),
            crate::test_support::line_to(0.02, 0.01),
        );
        let committed = applied(&doc, drafts.profile_edit.as_ref().expect("held"));
        drafts.sync_profile_edit(&committed, Some(profile));
        let edit = drafts
            .profile_edit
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
