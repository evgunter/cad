//! **The profile editor**: the one surface a profile's loops are
//! authored on, opened on a profile node from the Properties pane
//! ([`ViewerBehavior::edit_profile_ui`]). A new profile is inserted
//! with no loops (`pane::create`'s New profile) and filled in here.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{Doc, Formula, ProfileProgram, RecipeNodeId, SlotId, StepArg, StepId};
use pncad::geom_core::{Tell, Tol};
use pncad::profile::{ArcData, DirectedTarget, Step, Target, TipState, Verb};
use pncad::quantity::{AngleUnit, LengthUnit};

use crate::app::{GLYPH_HANDLE, ViewerBehavior};
use crate::drafts::{Change, CountOf, HeldEntry, Refused, Row, RowEdit, StepsEdit};
use crate::forms::ShapeKind;
use crate::frame;
use crate::pane::properties::slot_showing;
use crate::props::{self, Notation, SlotRow, SlotValue};
use crate::session::{DocSession, SessionOp};
use crate::sketch::{self, HeldStep, PreviewError, ProfilePreview, ReadAs};
use crate::theme::Theme;
use crate::tools::FormKind;
use crate::widgets::{
    ArgDoors, FieldRoom, FieldShowing, FieldVocabulary, GestureVocabulary, WrittenIn, angle_picker,
    closes_a_path, length_picker, path_step_fields_first, value_field_ops,
};

impl ViewerBehavior<'_> {
    /// **The profile editor, opened on the profile `node`**: the
    /// step list ([`step_rows_ui`]), the notation row
    /// ([`notation_row`]) and what its steps need or are refused for
    /// ([`Place`]), drawn over each held step's view at plain
    /// numbers ([`crate::drafts::StepsEdit`]): the node's program as
    /// written, loaded by [`crate::sketch::held_loops`], each change
    /// committed whole by [`SessionOp::EditSteps`] as it is made
    /// ([`edit_door_ui`]).
    ///
    /// **Each argument's field is its slot's field** ([`HeldArgs`]):
    /// the slot row's field over the argument as the draft holds it,
    /// in its unit, and for a kept step the slot's own doors — the
    /// unit, the range, the name — in the step's handle menu and on a
    /// right-click of the field, so the node has no second set of rows
    /// for its arguments. An argument an expression drives is
    /// held as that expression, its number the reading, locked; text
    /// typed into any field is an expression the draft holds.
    ///
    /// Drawn only for a node the editor can hold
    /// ([`crate::sketch::held_written`], which the inspector's
    /// `EditSurface` asked): one it cannot is edited by its slot rows,
    /// under why, and draws nothing here.
    pub(crate) fn edit_profile_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let session = self.session;
        let doc = session.committed_doc();
        if self.drafts.steps_edit(doc, node).is_err() {
            return;
        }
        self.profile_drawn.edit = true;
        notation_row(
            ui,
            "edit_path",
            &mut self.notation.length,
            &mut self.notation.angle,
        );
        let (notation, theme, previews) = (*self.notation, self.theme, self.profile_previews);
        // Held apart from the drafts for the frame, so the slot doors
        // below can borrow the pane whole.
        let Some(mut edit) = self.drafts.steps_edit.take() else {
            unreachable!("`Drafts::steps_edit` answered Ok, so the draft is open")
        };
        // The refused text standing in a field: the slot door's own
        // home for it, at the argument as the person reads it.
        let was = self.drafts.values.of_profile(node);
        let mut news = FieldNews {
            standing: was.clone(),
            focus: self.drafts.step_focus,
            again: self.drafts.reenter_held(node),
            show_said: core::mem::take(&mut self.drafts.show_steps_said),
            counts: core::mem::take(&mut self.drafts.counts),
            ..FieldNews::default()
        };
        let mut slots = PaneSlots { pane: self, node };
        let formed = edit_door_ui(
            ui,
            session,
            (theme, notation),
            &mut edit,
            previews.edit.as_ref(),
            Some(&mut slots),
            &mut news,
        );
        self.drafts.steps_edit = Some(edit);
        self.drafts.counts = news.counts;
        self.drafts.step_focus = news.focus;
        self.drafts.step_lit = news.lit;
        if let Some(op) = formed {
            self.ops.push(op);
        }
        self.notices.append(&mut news.notices);
        let edited = news.edited.map(|step| crate::marks::EditedStep {
            profile: node,
            step,
        });
        *self.step_edited = edited;
        // The note the last focus built found, said only while the step
        // it was found for is the one held now.
        if let Some(note) = self.step_note.and_then(|note| note.for_held(edited)) {
            crate::widgets::message_toned(ui, note.to_string(), &theme, frame::Tone::Advisory);
        }
        // Escape puts back what the draft holds where refused text
        // stood, by the slot row's own rule.
        let fields = news.standing_fields;
        news.standing.settle_where(|slot| {
            let own = fields.iter().find(|(at, _)| at == slot);
            crate::widgets::escape::take_for_refused_text(ui.ctx(), own.map(|(_, field)| *field))
        });
        if news.standing != was {
            self.drafts.values.set_of_profile(node, news.standing);
        }
        // A refusal's lead is taken as it is heard, for the text that
        // now stands in its field.
        for (heard, slot) in news.refused.iter().flat_map(|(slot, refused)| {
            let offers = crate::recourse::offers(crate::recourse::Failure::Refused(refused));
            offers.heard.into_iter().map(|heard| (heard, *slot))
        }) {
            let asked = (self.drafts.values.text(&(node, slot))).map(|text| crate::drafts::Asked {
                field: crate::drafts::EntryField::Slot { node, slot },
                text: text.to_owned(),
            });
            let news =
                self.drafts
                    .take_heard(heard, asked, self.tools, self.session.committed_doc());
            self.notices.extend(news);
        }
    }
}

/// **The pane's doors over one node's slots** — [`SlotDoors`] drawn by
/// the slot row's own methods (`pane::properties`): the doors menu's
/// list in the step's handle menu
/// ([`ViewerBehavior::held_slot_door_menu_ui`]) and on a right-click of
/// a field ([`ViewerBehavior::held_slot_context_doors`]), and the open
/// doors and notes under a row ([`ViewerBehavior::held_slot_doors_ui`]).
struct PaneSlots<'p, 'a> {
    pane: &'p mut ViewerBehavior<'a>,
    node: RecipeNodeId,
}

impl SlotDoors for PaneSlots<'_, '_> {
    fn doors(&mut self, ui: &mut egui::Ui, rows: &[(SlotRow, String)]) {
        self.pane.held_slot_door_menu_ui(ui, self.node, rows);
    }

    fn under(&mut self, ui: &mut egui::Ui, rows: &[(SlotRow, String)]) {
        self.pane.held_slot_doors_ui(ui, self.node, rows);
    }

    fn context(&mut self, field: &egui::Response, row: (&SlotRow, &str)) {
        self.pane.held_slot_context_doors(self.node, row, field);
    }

    fn steps_said(&mut self, ui: &mut egui::Ui) {
        self.pane.steps_said_ui(ui, self.node);
    }
}

/// **What a committed slot's field has behind it** at the edit door:
/// the doors an argument of a kept step has because it is a slot,
/// each handed the committed slot's row — the slot every op they emit
/// acts on, so what a door judges is what it acts on. Behind a trait
/// so a row can drive [`edit_door_ui`] with no pane.
pub(crate) trait SlotDoors {
    /// The doors of `rows`, each with its field's name, in the menu
    /// the row's handle opens: the unit each is written in, its range
    /// and its name.
    fn doors(&mut self, ui: &mut egui::Ui, rows: &[(SlotRow, String)]);
    /// A door opened from that menu, and the notes of `rows`, under
    /// the row that drew them.
    fn under(&mut self, ui: &mut egui::Ui, rows: &[(SlotRow, String)]);
    /// The doors of `row` (its slot and its field's name), opened by a
    /// right-click on the `field` drawn for it.
    fn context(&mut self, _field: &egui::Response, _row: (&SlotRow, &str)) {}
    /// What the landed run says of the profile's steps ([`steps_said`]),
    /// in the words of the node's status.
    fn steps_said(&mut self, _ui: &mut egui::Ui) {}
}

/// What one gesture or keyboard edit of a held field does
/// ([`held_field`]).
#[derive(Clone, Debug)]
enum HeldAct {
    /// A drag's press: judged by the driven-slot rule.
    Begin,
    /// A drag: the held number moves to this canonical value.
    Hold(f64),
    /// A number typed into the field.
    Number(SlotValue),
    /// Text typed into the field.
    Text(String),
    /// A drag's release: the draft already holds what it left.
    Rest,
    /// A drag's Escape: the draft gets back what it held at the press.
    Abandon,
}

/// What a held field's draft held when its drag was pressed: what
/// Escape puts back.
#[derive(Clone, Copy, Debug)]
struct HeldAtPress(f64);

/// **One argument's field over what the draft holds** — the slot row's
/// value field ([`ViewerBehavior::slot_value_ui`]: the same widget, the
/// same echo rule, [`slot_showing`]) drawn over `row`, the argument as
/// the draft holds it ([`StepsEdit::held_row`]), with `name` in the
/// field. Nothing it does reaches the document: the draft holds it.
///
/// - **A literal** shows and holds `held` (canonical) in the unit it is
///   written in; a drag writes `held` every frame it moves, which is
///   what makes the draft's preview follow the drag.
/// - **An argument an expression drives does not drag**: the field
///   shows the expression's reading, a drag moves nothing, and its
///   press is refused as the slot row's is
///   ([`crate::session::driven_refusal`]), onto `notices`.
/// - **An entry is answered for the draft to write**
///   ([`StepsEdit::write_entry`]), over a literal or an expression
///   alike, as the slot row's entry is: text for it to parse, a number
///   as the literal it types, in the unit the field showed it in.
///   `refused` is text the draft refused here, shown in place of the
///   field's own until the draft moves.
fn held_field(
    ui: &mut egui::Ui,
    (node, notation): (RecipeNodeId, Notation),
    (row, name): (&SlotRow, &str),
    held: &mut f64,
    refused: Option<&str>,
    notices: &mut Vec<frame::Message>,
) -> (Option<HeldEntry>, Option<egui::Response>) {
    // The step's arguments wrap on lines of their own (`step_rows_ui`):
    // a field that has no room left on this one goes to the next,
    // where it has all of it.
    let mut showing = FieldShowing {
        room: FieldRoom::Wrapping,
        unit: crate::pane::properties::unit_in_field(row, notation),
        ..slot_showing(row, Some(name), refused, notation)
    };
    let driven = row.driver.is_driven();
    if !driven {
        showing.number = props::shown_value(showing.writing.unit, *held);
    }
    // The unit the field showed, as the slot row's door reads it
    // (`DocSession`'s `set_slot`): written, else the working notation's.
    let (dimension, unit) = (
        row.dimension,
        props::rendering_unit(row.dimension, row.unit, notation),
    );
    let key = crate::widgets::slot_field_key(node, row.slot);
    // What the draft held when the drag was pressed, until it ends.
    let pressed_at = key.with("held at press");
    let mut acts = Vec::new();
    let field = value_field_ops(
        ui,
        Some(key),
        showing,
        GestureVocabulary::held(
            HeldAct::Begin,
            move |value| {
                if driven {
                    HeldAct::Rest
                } else {
                    HeldAct::Hold(value)
                }
            },
            HeldAct::Rest,
            HeldAct::Abandon,
        ),
        FieldVocabulary {
            number: HeldAct::Number,
            text: HeldAct::Text,
        },
        &mut acts,
    );
    let mut typed = None;
    for act in acts {
        match act {
            // The slot row's drag is refused at the session's door by
            // this same rule (`guard_driven`), in the same words.
            HeldAct::Begin => {
                if let Err(refusal) = crate::session::driven_refusal(node, row, notation) {
                    notices.push(frame::refusal_message_untargeted(&refusal));
                }
                ui.ctx()
                    .data_mut(|data| data.insert_temp(pressed_at, HeldAtPress(*held)));
            }
            HeldAct::Abandon => {
                if let Some(HeldAtPress(value)) = ui.ctx().data_mut(|data| {
                    let at_press = data.get_temp::<HeldAtPress>(pressed_at);
                    data.remove::<HeldAtPress>(pressed_at);
                    at_press
                }) {
                    *held = value;
                }
            }
            HeldAct::Hold(value) => *held = value,
            // A typed lone `0` is written as a literal here, not the
            // constant: work/ux/a-template-zero-is-written-as-a-typed-literal.md.
            HeldAct::Number(value) => match props::typed_literal(dimension, value, unit) {
                Ok(literal) => typed = Some(HeldEntry::Literal(literal)),
                Err(error) => notices.push(frame::refusal_message_untargeted(
                    &crate::session::Refusal::Dimension(error),
                )),
            },
            HeldAct::Text(text) => typed = Some(HeldEntry::Text(text)),
            HeldAct::Rest => {}
        }
    }
    (typed, field)
}

/// **The edit door's arguments**, for one held loop. Every argument
/// is drawn as the draft holds it ([`held_field`]); one of a row
/// loaded as a committed step also has its committed slot's doors
/// beside it, through `slots`, judged and acted on as the committed
/// slot they reach. What a field typed is kept for the door to write
/// into the draft.
struct HeldArgs<'d, 'o> {
    slots: Option<&'d mut (dyn SlotDoors + 'o)>,
    node: RecipeNodeId,
    /// The loop's index in the draft.
    index: usize,
    /// What the steps are read as.
    read: ReadAs,
    notation: Notation,
    /// The units a row added after the last is written in.
    next_notation: Notation,
    theme: Theme,
    /// Per held row, each argument's row as the draft holds it.
    rows: Vec<Vec<(StepArg, SlotRow)>>,
    /// Per held row, each argument's committed slot row, where the row
    /// was loaded as a committed step that has it.
    committed: Vec<Vec<(StepArg, SlotRow)>>,
    /// The refused texts standing in fields of this loop: each one's row,
    /// its argument, the text, and why it is refused now (`None` once the
    /// document admits it: a variable it names declared since).
    standing: Vec<(usize, StepArg, String, Option<crate::session::Refusal>)>,
    /// The row that the profile is refused at, and what says so.
    refused: Option<(usize, StepsSaid)>,
    /// Whether that is to be brought into view.
    show_said: bool,
    /// The committed slot fields drawn in the row being drawn, with
    /// their names.
    drawn: Vec<(usize, SlotRow, String)>,
    /// Per field typed into: its row, its argument and the entry.
    typed: Vec<(usize, StepArg, HeldEntry)>,
    /// The fields refused texts stand in, as drawn: each one's row and
    /// argument.
    standing_fields: Vec<(usize, StepArg, egui::Id)>,
    /// The document whose names a count's text may say.
    landed: &'d pncad::document::Doc<pncad::document::ProfileProgram>,
    /// The loop's own key, which its count is of.
    key: crate::drafts::LoopKey,
    /// The texts the counts refused.
    counts: Refused<CountOf>,
    /// What a count's row says of the text standing in it, once drawn.
    counted: Option<(usize, crate::widgets::CountNote)>,
    /// What the fields said.
    notices: Vec<frame::Message>,
}

impl ArgDoors for HeldArgs<'_, '_> {
    fn notation(&self) -> Notation {
        self.notation
    }

    fn next_notation(&self) -> Notation {
        self.next_notation
    }

    fn read_as(&self) -> ReadAs {
        self.read
    }

    fn field(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        arg: StepArg,
        name: &str,
        value: &mut f64,
    ) -> Option<egui::Id> {
        let of = |rows: &[Vec<(StepArg, SlotRow)>]| {
            rows.get(row)
                .and_then(|args| args.iter().find(|(each, _)| *each == arg))
                .map(|(_, found)| found.clone())
        };
        let Some(held) = of(&self.rows) else {
            // A row the list made this frame, before the draft holds it.
            return WrittenIn(self.notation).field(ui, row, arg, name, value);
        };
        let refused = self
            .standing
            .iter()
            .find(|(at, each, _, _)| *at == row && *each == arg)
            .map(|(_, _, text, _)| text.as_str());
        let (entry, field) = held_field(
            ui,
            (self.node, self.notation),
            (&held, name),
            value,
            refused,
            &mut self.notices,
        );
        if let Some(entry) = entry {
            self.typed.push((row, arg, entry));
        }
        if refused.is_some() {
            let drawn = field.as_ref().map(|field| (row, arg, field.id));
            self.standing_fields.extend(drawn);
        }
        if let Some(committed) = of(&self.committed) {
            if let (Some(doors), Some(field)) = (self.slots.as_deref_mut(), field.as_ref()) {
                doors.context(field, (&committed, name));
            }
            self.drawn.push((row, committed, name.to_owned()));
        }
        field.map(|field| field.id)
    }

    fn doors(&mut self, ui: &mut egui::Ui, row: usize) -> bool {
        let rows = self.slot_rows(row);
        match self.slots.as_deref_mut() {
            Some(doors) if !rows.is_empty() => {
                doors.doors(ui, &rows);
                true
            }
            _ => false,
        }
    }

    fn driven(&self, row: usize) -> Vec<StepArg> {
        self.rows.get(row).map_or_else(Vec::new, |args| {
            args.iter()
                .filter(|(_, held)| held.driver.is_driven())
                .map(|&(arg, _)| arg)
                .collect()
        })
    }

    fn written_doors(&self, row: usize) -> bool {
        self.slots.is_some() && self.committed.get(row).is_some_and(|args| !args.is_empty())
    }

    fn count(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        name: &str,
        value: &mut usize,
        range: core::ops::RangeInclusive<usize>,
    ) {
        let of = CountOf::Pieces {
            profile: self.node,
            loop_: self.key,
        };
        let landed = self.landed;
        let door = crate::widgets::CountDoor {
            scope: &|| landed.var_scope(),
            held: &mut self.counts,
        };
        // By its place, as the row's other fields are: a landed change
        // gives the step an id, and the keyboard stays in the field.
        let key = egui::Id::new(("step count", self.node, self.index, row));
        let note = crate::widgets::count_field(ui, door, (key, &of), Some(name), value, range);
        self.counted = note.map(|note| (row, note)).or(self.counted.take());
    }

    fn under(&mut self, ui: &mut egui::Ui, row: usize) {
        // Said once, here, under the row: the committed slot's doors
        // below say no refusal of their own.
        let said = self.standing.iter().filter(|(at, ..)| *at == row);
        let counted = self.counted.take_if(|(at, _)| *at == row);
        super::hold::block(ui, ("refused", self.node, self.index, row), |ui| {
            crate::widgets::count_note(ui, &self.theme, counted.map(|(_, note)| note));
            for (_, arg, _, why) in said {
                // The argument's own role says its dimension.
                super::properties::standing_note(
                    ui,
                    &self.theme,
                    (why.as_ref())
                        .map(|why| super::properties::standing_words(why, arg.dimension())),
                );
            }
        });
        super::hold::block(ui, ("step refused", self.node, self.index, row), |ui| {
            if let Some((_, said)) = self.refused.as_ref().filter(|(at, _)| *at == row) {
                said.ui(ui, &self.theme, self.slots.as_deref_mut(), self.show_said);
            }
        });
        let rows = self.slot_rows(row);
        self.drawn.retain(|(at, _, _)| *at != row);
        if let Some(doors) = self.slots.as_deref_mut()
            && !rows.is_empty()
        {
            doors.under(ui, &rows);
        }
    }
}

impl HeldArgs<'_, '_> {
    /// **Row `row`'s slots, as its doors serve them**: those its fields
    /// drew this frame, each under the field's name; for a row that
    /// drew none (one shown as written), its committed slots, each
    /// named by its role. The menu's doors ([`ArgDoors::doors`]) and
    /// what an opened door draws under the row ([`ArgDoors::under`])
    /// read the one list, so a door a row offers is a door it serves.
    fn slot_rows(&self, row: usize) -> Vec<(SlotRow, String)> {
        let drawn: Vec<(SlotRow, String)> = self
            .drawn
            .iter()
            .filter(|(at, _, _)| *at == row)
            .map(|(_, committed, name)| (committed.clone(), name.clone()))
            .collect();
        if !drawn.is_empty() {
            return drawn;
        }
        self.committed.get(row).map_or_else(Vec::new, |args| {
            args.iter()
                .map(|(arg, committed)| (committed.clone(), arg.label().to_owned()))
                .collect()
        })
    }
}

/// **What the edit door's fields hand the pane**, beside the op a
/// change forms. The refused text standing in a field lives with the slot
/// door's (`Drafts::values`): the pane
/// hands it in and takes back what this frame leaves.
#[derive(Debug, Default)]
pub(crate) struct FieldNews {
    /// The refused texts standing in fields, each at its argument as the
    /// person reads it ([`StepsEdit::held_slot`]): in, as the pane
    /// holds it; out, as this frame leaves it. A change to the rows
    /// leaves it: it follows its step as the change lands
    /// (`Drafts::fields_gone`).
    pub(crate) standing: Refused<SlotId>,
    /// The texts the counts of forms refused: in and out, as `standing`
    /// is.
    pub(crate) counts: Refused<CountOf>,
    /// The refusal of text typed this frame, for the offer the slot
    /// door's refusal makes ([`crate::recourse::Heard::CreateVariable`]).
    pub(crate) refused: Option<(SlotId, crate::session::Refusal)>,
    /// What the fields said this frame.
    pub(crate) notices: Vec<frame::Message>,
    /// The step being edited ([`step_rows_ui`]'s `held` row), where the
    /// draft keeps it as a committed step ([`StepsEdit::ids`]): the
    /// step whose walls the picture lights.
    pub(crate) edited: Option<StepId>,
    /// In: a step (loop, place) to bring into view and put the keyboard
    /// in — a segment clicked in the viewport. Out: `None` once done.
    pub(crate) focus: Option<(usize, usize)>,
    /// The step (loop, place) the picture lights on the drawn loop: the
    /// one being edited, else the one whose row the pointer is over.
    pub(crate) lit: Option<(usize, usize)>,
    /// A text to enter again, at the argument as the person reads it: in,
    /// once the variable it was refused for is declared.
    pub(crate) again: Option<(SlotId, String)>,
    /// Whether what is said of the steps is to be brought into view.
    pub(crate) show_said: bool,
    /// The field the refused text stands in, where it was drawn this
    /// frame: whose Escape is that text's own.
    pub(crate) standing_fields: Vec<(SlotId, egui::Id)>,
}

/// **The edit door's body, over its draft**: one step list
/// per loop, the preview's verdict, and the discard control — a free
/// function over the `Ui`, so a row can drive the door a person uses
/// rather than a copy of it.
///
/// A profile's loops are added and removed, its steps inserted,
/// removed, reordered and re-verbed, and its arcs, targets and split
/// counts changed. **Each change lands as it is made**: a field once
/// it is committed (Enter, focus leaving it, a drag released), a row
/// or a loop at its click, each its own offer in the order it was
/// made ([`StepsEdit::offer`]), as ONE [`SessionOp::EditSteps`]
/// saying which committed step each held step is ([`StepsEdit::ids`])
/// — one undo step. An outline that has not closed, or whose steps do
/// not follow, lands like any other: the node's status says so. What the
/// document could not hold is greyed in the menus, with why. A name on a
/// step the program drops, or on a kept step's piece it stops drawing, is
/// stranded, and the op's outcome reports each.
///
/// Each row is the held step's view at plain numbers, its fields
/// written back over the step ([`StepsEdit::write_step`]); a step
/// with no view (one that lowers against the pen) is shown as written,
/// with its row's controls. Every argument is drawn as the draft holds
/// it ([`HeldArgs`]), what is typed into it written into the draft over
/// what it held ([`StepsEdit::write_entry`]); an argument of a kept step
/// also has its committed slot's doors, through `slots` (`None` draws
/// none). A moved argument of a kept step is written in the unit its
/// slot is written in, so the number a slot field shows is the number
/// that lands; what did not move is committed as it is written.
///
/// Answers the op a change formed. A change that does not lower (a
/// non-finite field) is said on `news`, and the frame's other changes
/// stand.
///
/// **What is wrong with the steps, or missing, is said once, where it
/// is** ([`Place`]): under the row that is refused, under the rows of the
/// loop that has not closed, beside [`ADD_STEP`], and under all of them
/// for what is wrong with the loops together. The words are the landed
/// run's, through `slots`, and `preview`'s while the draft is ahead of it.
pub(crate) fn edit_door_ui(
    ui: &mut egui::Ui,
    session: &DocSession,
    (theme, notation): (Theme, Notation),
    edit: &mut StepsEdit,
    preview: Option<&Result<ProfilePreview, PreviewError>>,
    mut slots: Option<&mut dyn SlotDoors>,
    news: &mut FieldNews,
) -> Option<SessionOp> {
    let node = edit.node;
    let (landed, tol) = (session.doc(), session.tol());
    // A change put off last frame, made now over the program the op
    // then landed (`StepsEdit::defer`).
    for change in edit.take_deferred() {
        match edit.apply(change, notation) {
            Ok(()) => edit.changed(),
            Err(fault) => news
                .notices
                .push(frame::tool_news(&FormKind::EditSteps.refuses(&fault))),
        }
    }
    let read = edit.read;
    ui.label(format!(
        "{} {}",
        read.noun(),
        crate::nodes::name_of(landed, node)
    ));
    // Above the loops, which are added at the list's end: pressed again on
    // the same spot, it adds another. A path is its one chain.
    let added = match read {
        ReadAs::Loops => add_loop_row(ui),
        ReadAs::Path => None,
    };
    let loops = edit.loops().len();
    // Whether the draft is ahead of the landed run: it holds what the
    // document does not, or the run has no result of the profile's yet.
    let ahead = edit.differs_from_base() || session.is_behind(node);
    // Told as the node's own failure is (`Failure::notation`): in
    // the units its values were written in, the working notation
    // for the rest, so the preview and the run say one refusal alike.
    let told = pncad::document::failure_notation(landed, node, None).over(notation);
    let (place, said) = {
        let run = (slots.is_some() && (!ahead || preview.is_none()))
            .then(|| steps_said(session, node))
            .flatten();
        match run {
            // The rows may not be the ones that the run read.
            Some(place) => (
                if ahead { Place::Loops } else { place },
                StepsSaid::ByTheRun,
            ),
            None => (
                preview.map_or(Place::Loops, preview_place),
                match preview {
                    Some(preview) => StepsSaid::of(preview, told, sketch::no_loops(landed, node)),
                    // No run has said where the profile is drawn.
                    None if sketch::drawn_plane(landed, session.evaluation(), node).is_none() => {
                        StepsSaid::before_a_run(edit, landed)
                    }
                    None => StepsSaid::Quiet,
                },
            ),
        }
    };
    let place = place.among(edit.loops());
    let views = edit.steps(landed, tol);
    let within = drawn_extent(preview);
    let mut rows = Vec::new();
    let mut written = Vec::new();
    let mut typed = Vec::new();
    let mut removed = None;
    // The rows the committed slots' doors read: the landed document's,
    // so a reading under a field follows a drag of what it reads.
    let committed_rows = props::slot_rows(landed, node);
    // Each loop as the preview's replay draws it alone, where its rows
    // read at plain numbers: what a new loop keeps clear of when the
    // whole preview draws nothing. Each by its identity: the committed
    // step it starts with.
    let loop_keys: Vec<Option<StepId>> = edit
        .ids()
        .iter()
        .map(|ids| ids.iter().flatten().next().copied())
        .collect();
    remember_drawn(ui, node, preview, &loop_keys);
    let last_circle =
        views
            .iter()
            .enumerate()
            .rev()
            .find_map(|(at, steps)| match steps.as_slice() {
                [Ok(Step::Circle { radius, .. })] => Some((at, *radius)),
                _ => None,
            });
    for (index, view) in views.into_iter().enumerate() {
        // Every loop can be removed, the last one too: a profile with
        // no loops is the empty region. The loop's number only where
        // there is more than one: "loop 0" over the only loop is a
        // number with nothing to tell apart.
        // The loop's own, not its place's: the next loop moves up to the
        // place of the one removed. A loop with no committed step goes by
        // its number in the draft.
        let own = (node, loop_keys[index].ok_or(edit.loop_number(index)));
        super::hold::block(ui, ("loop", node, index), |ui| {
            if read == ReadAs::Path {
                return;
            }
            crate::widgets::row(ui, |ui| {
                if loops > 1 {
                    ui.label(loop_name(index));
                }
                let removes =
                    crate::widgets::losing(ui, "remove loop", own, |ui| ui.button(REMOVE_LOOP));
                if removes {
                    removed = Some(index);
                }
            });
        });
        let salt = format!("edit_{}_{index}", node.full());
        let held_rows = edit.loops()[index]
            .iter()
            .enumerate()
            .map(|(row, held)| {
                held.args()
                    .into_iter()
                    .filter_map(|(arg, _)| Some((arg, edit.held_row(landed, (index, row), arg)?)))
                    .collect()
            })
            .collect();
        let committed = edit
            .loaded_at(index)
            .into_iter()
            .map(|kept| {
                let Some((loop_, step)) = kept else {
                    return Vec::new();
                };
                committed_rows
                    .iter()
                    .filter_map(|row| match row.slot {
                        SlotId::Profile {
                            loop_: at,
                            step: of,
                            arg,
                        } if (at, of) == (loop_, step) => Some((arg, row.clone())),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        let standing = (news.standing.iter()).filter_map(|(slot, text)| {
            let SlotId::Profile { loop_, step, arg } = *slot else {
                return None;
            };
            let at = (usize::try_from(loop_).ok()?, usize::try_from(step).ok()?);
            (at.0 == index).then(|| {
                let why = StepsEdit::judge_text((read, at), arg, text, landed).err();
                (at.1, arg, text.to_owned(), why)
            })
        });
        let standing = standing.collect();
        let mut args = HeldArgs {
            slots: slots.as_deref_mut(),
            node,
            index,
            notation,
            read: edit.read,
            next_notation: edit.authored_notation(notation),
            theme,
            rows: held_rows,
            committed,
            standing,
            refused: match place {
                Place::Step(at, step) if at == index => Some((step, said.clone())),
                _ => None,
            },
            show_said: news.show_said,
            drawn: Vec::new(),
            typed: Vec::new(),
            standing_fields: Vec::new(),
            landed,
            key: edit.loop_key(index),
            counts: core::mem::take(&mut news.counts),
            counted: None,
            notices: Vec::new(),
        };
        // A step with no view at plain numbers is shown as written.
        let mut steps =
            view.into_iter()
                .zip(&edit.loops()[index])
                .enumerate()
                .map(|(row, (view, held))| match view {
                    Ok(step) => StepRow::Step(step),
                    Err(_) => StepRow::Written(
                        held.words_after_verb(
                            landed,
                            args.rows.get(row).map_or(&[], Vec::as_slice),
                            notation,
                        ),
                        held.verb(),
                    ),
                });
        let mut list: Vec<StepRow> = edit
            .rows(index)
            .iter()
            .map(|row| match row {
                Row::Step => steps.next().unwrap_or_else(|| {
                    unreachable!("a loop's rows name one step row per held step")
                }),
                Row::Blank => StepRow::Blank,
            })
            .collect();
        let shown = list.clone();
        let mut focus = RowsFocus {
            focus: news
                .focus
                .filter(|(at, _)| *at == index)
                .map(|(_, step)| step),
            ..RowsFocus::default()
        };
        let whole = landed_builds(session, edit, index, ahead);
        if let Some(row) = step_rows_ui(
            ui,
            (&salt, egui::Id::new(own), within),
            (tol, whole),
            &mut args,
            &mut list,
            &mut focus,
        ) {
            rows.push((index, row));
        }
        if let Some(step) = focus.focus {
            news.focus = Some((index, step));
        } else if news.focus.is_some_and(|(at, _)| at == index) {
            news.focus = None;
        }
        if let Some(row) = focus.held {
            news.edited = edit.ids().get(index).and_then(|ids| *ids.get(row)?);
        }
        if let Some(step) = focus.lit {
            news.lit = Some((index, step));
        }
        let close = super::hold::block(ui, ("close", node, index), |ui| {
            (read == ReadAs::Loops && unclosed(preview, index))
                .then(|| closing_row(&shown))
                .flatten()
                .filter(|&(row, closed)| {
                    let label = format!("Close {} at its start", loop_name(index));
                    let blocked = match &shown[row] {
                        StepRow::Step(was) => crate::widgets::drops_driven(
                            &args.driven(steps_among(&shown, row)),
                            &sketch::step_args(was),
                            &sketch::step_args(&closed),
                            pncad::profile::TargetKind::Start.phrase(),
                        ),
                        StepRow::Written(..) | StepRow::Blank => None,
                    };
                    ui.add_enabled(blocked.is_none(), egui::Button::new(label))
                        .on_hover_text(CLOSE_HOVER)
                        .on_disabled_hover_text(blocked.unwrap_or_default())
                        .clicked()
                })
        });
        if let Some((row, closed)) = close {
            rows.push((
                index,
                RowEdit::Replace {
                    index: row,
                    step: closed,
                },
            ));
        }
        super::hold::block(ui, ("verdict", node, index), |ui| {
            if place == Place::Loop(index) {
                said.ui(ui, &theme, args.slots.as_deref_mut(), news.show_said);
                let adds = adds_step(edit.rows(index));
                way_on_ui(ui, &theme, preview, (read, adds));
            }
        });
        typed.extend(
            args.typed
                .drain(..)
                .map(|(row, arg, text)| ((index, row), arg, text)),
        );
        news.notices.append(&mut args.notices);
        news.counts = args.counts;
        news.standing_fields.extend(
            (args.standing_fields.iter())
                .map(|&(row, arg, field)| (StepsEdit::held_slot((index, row), arg), field)),
        );
        let held_steps = shown.iter().zip(&list).filter(|(was, _)| !was.is_blank());
        for (at, (was, now)) in held_steps.enumerate() {
            if let (StepRow::Step(was), StepRow::Step(now)) = (was, now)
                && !sketch::same_step(was, now)
            {
                written.push(((index, at), *now));
            }
        }
    }
    // **The fields first**: a field's commit (focus leaving it, Enter)
    // is the change a person made before the click that took the focus
    // from it, and their rows are the list as drawn, before its shape
    // changes.
    let committed = props::slot_rows(session.committed_doc(), node);
    let noted = |slot: SlotId| committed.iter().find(|row| row.slot == slot)?.unit;
    let mut faults = Vec::new();
    if typed.is_empty()
        && let Some((SlotId::Profile { loop_, step, arg }, text)) = news.again.take()
        && let (Ok(loop_), Ok(row)) = (usize::try_from(loop_), usize::try_from(step))
    {
        typed.push(((loop_, row), arg, HeldEntry::Text(text)));
    }
    // A number written in a field, over whatever text stood refused there.
    let entered = |news: &mut FieldNews, at, arg| {
        news.standing.settle(&StepsEdit::held_slot(at, arg));
    };
    for (at, step) in written {
        let args = |edit: &StepsEdit| -> Vec<(StepArg, Formula)> {
            let held = edit.loops()[at.0][at.1].args();
            (held
                .into_iter()
                .map(|(arg, formula)| (arg, formula.clone())))
            .collect()
        };
        let was = args(edit);
        match edit.write_step(at, step, notation, &noted) {
            Ok(()) => {
                for (arg, _) in args(edit).iter().filter(|now| !was.contains(now)) {
                    entered(news, at, *arg);
                }
                edit.changed();
            }
            Err(fault) => faults.push(fault),
        }
    }
    for (at, arg, entry) in typed {
        match (edit.write_entry(at, arg, &entry, landed), entry) {
            (Ok(()), _) => {
                entered(news, at, arg);
                edit.changed();
            }
            // Held in its field, said under it from the next frame.
            (Err(refusal), HeldEntry::Text(text))
                if !matches!(refusal, crate::session::Refusal::NoSuchSlot { .. }) =>
            {
                let slot = StepsEdit::held_slot(at, arg);
                news.standing.refuse(slot, text);
                news.refused = Some((slot, refusal));
            }
            (Err(refusal), _) => {
                entered(news, at, arg);
                news.notices.push(frame::refusal_message(
                    &refusal,
                    pncad::document::Speaker::of(session.committed_doc()),
                ));
            }
        }
    }
    let clicks: Vec<Change> = rows
        .into_iter()
        .map(|(index, row)| Change::Row(index, row))
        .chain(removed.map(Change::RemoveLoop))
        .chain(added.and_then(|kind| {
            // Only an add reads the loops drawn alone: replayed here, on
            // its click.
            let outlines: Vec<Option<Outline>> = edit
                .steps(landed, tol)
                .iter()
                .map(|steps| drawn_alone(steps, tol))
                .collect();
            let drawn = placed_among(ui, node, preview, (&outlines, &loop_keys));
            let change = new_loop(kind, edit, last_circle, &drawn, (notation, landed));
            if change.is_none() {
                news.notices.push(frame::Message::new(
                    frame::Subject::Document,
                    format!(
                        "there is no room inside the outline for a new {} loop",
                        shape_word(kind)
                    ),
                    frame::Retold::Again,
                ));
            }
            change
        }))
        .collect();
    // **Each change is its own offer, in the order it was made.** The
    // draft is offered once it settles (no drag still moving a number),
    // as one `SetProgram`, and a click made in the same frame waits for
    // the next, over the program that lands.
    let dragging = ui.ctx().dragged_id().is_some();
    let offer = |edit: &mut StepsEdit, faults: &mut Vec<pncad::document::RecordedProgramError>| {
        edit.offer(dragging).unwrap_or_else(|fault| {
            faults.push(fault);
            None
        })
    };
    let mut formed = offer(edit, &mut faults);
    for change in clicks {
        // Waits on the op formed above, or is made now when none did.
        let Some(change) = edit.defer(change) else {
            continue;
        };
        match edit.apply(change, notation) {
            Ok(()) => edit.changed(),
            Err(fault) => faults.push(fault),
        }
    }
    if formed.is_none() {
        formed = offer(edit, &mut faults);
    }
    // A change that did not lower is said, and every other change of
    // its frame stands.
    news.notices.extend(
        faults
            .iter()
            .map(|fault| frame::tool_news(&FormKind::EditSteps.refuses(fault))),
    );
    super::hold::block(ui, ("verdict", node), |ui| {
        if edit.runs_from_the_pen() {
            crate::widgets::message_toned(ui, PEN_UNDRAWN, &theme, frame::Tone::Advisory);
        }
        if place == Place::Loops {
            said.ui(ui, &theme, slots, news.show_said);
        }
    });
    formed
}

/// **Where in the editor a refusal of the profile's steps is said**: at
/// what it is about, since what is said anywhere else can be out of sight
/// while the person writes there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// Under the row of a step of a loop.
    Step(usize, usize),
    /// Under a loop's rows, where its next step goes.
    Loop(usize),
    /// Under every loop.
    Loops,
}

impl Place {
    /// This place, or the nearest around it that `loops` have.
    fn among(self, loops: &[Vec<sketch::HeldStep>]) -> Self {
        match self {
            Self::Step(at, _) | Self::Loop(at) if at >= loops.len() => Self::Loops,
            Self::Step(at, step) if step >= loops[at].len() => Self::Loop(at),
            place => place,
        }
    }

    /// The words for the way here, after the node's state: "failed at
    /// step 5 of loop 0". A path, being one chain, is not said to have
    /// loops.
    pub(crate) fn said(self, read: ReadAs) -> String {
        match (self, read) {
            (Self::Step(at, step), ReadAs::Loops) => {
                format!("at step {step} of {}", loop_name(at))
            }
            (Self::Loop(at), ReadAs::Loops) => format!("at the end of {}", loop_name(at)),
            (Self::Loops, ReadAs::Loops) => "in its loops".to_owned(),
            (Self::Step(_, step), ReadAs::Path) => format!("at step {step}"),
            (Self::Loop(_), ReadAs::Path) => "at its end".to_owned(),
            (Self::Loops, ReadAs::Path) => "in its steps".to_owned(),
        }
    }

    /// The place of the argument `slot`'s step.
    fn of_slot(slot: SlotId) -> Self {
        match slot {
            SlotId::Profile { loop_, step, .. } => Self::at(loop_, usize::try_from(step).ok()),
            _ => Self::Loops,
        }
    }

    /// The place of step `step` of the program's loop `loop_`, or of the
    /// loop.
    fn at(loop_: u32, step: Option<usize>) -> Self {
        match (usize::try_from(loop_), step) {
            (Ok(at), Some(step)) => Self::Step(at, step),
            (Ok(at), None) => Self::Loop(at),
            (Err(_), _) => Self::Loops,
        }
    }
}

/// **Where the landed run finds the steps of `node` wanting**, or `None`
/// where it says nothing of them. What it says there is the node's own
/// status ([`ViewerBehavior::steps_said_ui`]).
pub(crate) fn steps_said(session: &DocSession, node: RecipeNodeId) -> Option<Place> {
    use pncad::document::NodeErrorKind;
    let run = session.evaluation()?;
    // failure-read: admitted — `steps_said` reads which step the edited profile's refusal is at, so
    // that its words are drawn there and not in the status over it; it says no word
    let error = run.node_error(node).filter(|error| error.node == node);
    let Some(error) = error else {
        return run.unfinished(node).then_some(Place::Loops);
    };
    match &error.kind {
        NodeErrorKind::ProfileReplay { loop_, error, .. } => Some(Place::at(
            *loop_,
            (!error.is_unfinished()).then(|| error.step()),
        )),
        NodeErrorKind::ProfileLaneReplay { loop_, step, .. } => {
            Some(Place::at(*loop_, Some(*step)))
        }
        NodeErrorKind::Expr { slot, .. } => Some(Place::of_slot(*slot)),
        NodeErrorKind::Profile(_) | NodeErrorKind::RepeatedProfile { .. } => Some(Place::Loops),
        _ => None,
    }
}

/// [`steps_said`] of what `preview` says.
fn preview_place(preview: &Result<ProfilePreview, PreviewError>) -> Place {
    let refused = match preview {
        Ok(drawn) => match drawn.hold() {
            Some(sketch::PreviewHold::Refusal(error) | sketch::PreviewHold::Unfinished(error)) => {
                error
            }
            Some(sketch::PreviewHold::Invalid(_)) | None => return Place::Loops,
        },
        Err(error) => error,
    };
    match refused {
        PreviewError::Transition {
            loop_, verb: None, ..
        }
        | PreviewError::Unflattenable { loop_, .. } => Place::Loop(*loop_),
        PreviewError::Transition { loop_, step, .. }
        | PreviewError::Geometry { loop_, step, .. } => Place::Step(*loop_, *step),
        PreviewError::Resolve { slot, .. } => Place::of_slot(*slot),
        PreviewError::Lowering(_) => Place::Loops,
    }
}

/// **What the editor says of the steps**, once, at their [`Place`].
#[derive(Clone, Debug)]
enum StepsSaid {
    /// The landed run's words, which the pane draws
    /// ([`SlotDoors::steps_said`]).
    ByTheRun,
    /// The preview's.
    ByThePreview(String, frame::Tone),
    /// Nothing is wrong with them: what is drawn.
    Drawn(String),
    /// Nothing.
    Quiet,
}

impl StepsSaid {
    /// What `preview` says, told in `notation`, and `no_loops` where it has
    /// none ([`sketch::no_loops`]).
    ///
    /// The sentence and its tone are the value's, both read off one
    /// partition of it ([`ProfilePreview::hold`] for a drawn preview,
    /// [`PreviewError`] for a refusal).
    fn of(
        preview: &Result<ProfilePreview, PreviewError>,
        notation: Notation,
        no_loops: &str,
    ) -> Self {
        match preview {
            Ok(drawn) => match drawn.hold() {
                Some(hold) => Self::ByThePreview(hold.told_in(notation).to_string(), hold.tone()),
                None => Self::Drawn(match &drawn.loops[..] {
                    [] => no_loops.to_owned(),
                    [Some(path)] if matches!(path.end, sketch::LoopEnd::Open) => format!(
                        "{} leg(s), drawn in the viewport",
                        path.vertices.len().saturating_sub(1)
                    ),
                    loops => loops_drawn(loops),
                }),
            },
            Err(error) => Self::ByThePreview(error.told_in(notation).to_string(), error.tone()),
        }
    }

    /// What is said of the loops `edit` holds while no run has said where
    /// the profile is drawn, so that it has no preview.
    fn before_a_run(edit: &StepsEdit, doc: &Doc<ProfileProgram>) -> Self {
        if edit.loops().is_empty() {
            return Self::Drawn(sketch::no_loops(doc, edit.node).to_owned());
        }
        let of_face = |rows: &[HeldStep]| matches!(rows, [row] if row.is_of_face());
        let undrawn = (edit.loops().iter().enumerate()).filter(|(_, rows)| of_face(rows));
        undrawn_said(undrawn.map(|(index, _)| index)).map_or(Self::Quiet, Self::Drawn)
    }

    /// The words, drawn, and brought into view where `show`.
    fn ui(
        &self,
        ui: &mut egui::Ui,
        theme: &Theme,
        slots: Option<&mut (dyn SlotDoors + '_)>,
        show: bool,
    ) {
        let drawn = ui.scope(|ui| match self {
            Self::ByTheRun => {
                if let Some(slots) = slots {
                    slots.steps_said(ui);
                }
            }
            Self::ByThePreview(sentence, tone) => {
                crate::widgets::message_toned(ui, sentence.as_str(), theme, *tone);
            }
            Self::Drawn(state) => {
                ui.weak(state);
            }
            Self::Quiet => {}
        });
        if show {
            drawn.response.scroll_to_me(None);
        }
    }
}

/// **Under what says that a loop has not closed**: the button over it
/// that writes the loop's next row, where that can be pressed (`adds`),
/// and why nothing is drawn, where nothing is.
fn way_on_ui(
    ui: &mut egui::Ui,
    theme: &Theme,
    preview: Option<&Result<ProfilePreview, PreviewError>>,
    (read, adds): (ReadAs, bool),
) {
    let adds = adds.then(|| format!("{ADD_STEP:?} writes the next one"));
    let undrawn =
        matches!(preview, Some(Err(error)) if error.is_unfinished()).then(|| match read {
            ReadAs::Loops => NOTHING_DRAWN_YET.to_owned(),
            ReadAs::Path => NO_LEG_DRAWN_YET.to_owned(),
        });
    let rest: Vec<String> = adds.into_iter().chain(undrawn).collect();
    if !rest.is_empty() {
        crate::widgets::message_toned(ui, rest.join("; "), theme, frame::Tone::Advisory);
    }
}

/// Where the profile editor keeps the loops the last preview that drew
/// drew, for `node`.
fn drawn_id(node: RecipeNodeId) -> egui::Id {
    egui::Id::new("profile_last_drawn").with(node)
}

/// A loop's outline, as a closed polyline in sketch-plane metres.
type Outline = Vec<[f64; 2]>;

/// What a loop is remembered by: the committed step it starts with, and
/// what the preview drew of it.
type Remembered = Vec<(StepId, Outline)>;

/// **Keep the loops a preview drew**, every frame one draws, each by the
/// committed step it starts with (`keys`, in the draft's loop order): a
/// loop the editor made has none, and is not kept. [`placed_among`]'s
/// fallback for a loop that cannot be drawn alone.
fn remember_drawn(
    ui: &egui::Ui,
    node: RecipeNodeId,
    preview: Option<&Result<ProfilePreview, PreviewError>>,
    keys: &[Option<StepId>],
) {
    if let Some(Ok(drawn)) = preview {
        let loops: Remembered = keys
            .iter()
            .zip(&drawn.loops)
            .filter_map(|(key, each)| Some(((*key)?, each.as_ref()?.points.clone())))
            .collect();
        ui.data_mut(|data| data.insert_temp(drawn_id(node), loops));
    }
}

/// **What a loop added to the profile is placed among**: the loops the
/// preview draws; while it draws none (a loop not closed yet, a step it
/// refuses), each loop as the preview's replay draws it alone (`drawn`,
/// [`drawn_alone`]), and, for a loop that cannot be drawn alone, that
/// loop as the last preview that drew drew it ([`remember_drawn`]),
/// found by the committed step it starts with (`keys`).
fn placed_among(
    ui: &egui::Ui,
    node: RecipeNodeId,
    preview: Option<&Result<ProfilePreview, PreviewError>>,
    (drawn, keys): (&[Option<Outline>], &[Option<StepId>]),
) -> Vec<Vec<[f64; 2]>> {
    if let Some(Ok(preview)) = preview {
        return preview
            .loops
            .iter()
            .flatten()
            .map(|each| each.points.clone())
            .collect();
    }
    let remembered = ui
        .data(|data| data.get_temp::<Remembered>(drawn_id(node)))
        .unwrap_or_default();
    drawn
        .iter()
        .zip(keys)
        .filter_map(|(drawn, key)| {
            drawn.clone().or_else(|| {
                let key = (*key)?;
                remembered
                    .iter()
                    .find(|(each, _)| *each == key)
                    .map(|(_, points)| points.clone())
            })
        })
        .collect()
}

/// The chord a loop drawn alone for placing is flattened to, in metres.
const PLACING_CHORD: f64 = 1.0e-5;

/// **A loop as the preview's replay draws it alone**
/// ([`sketch::preview`], the viewport's geometry): every verb, an arc as
/// the arc it is. `None` for a loop with a row that has no view at plain
/// numbers, or drawn as fewer than three points (nothing, or a prefix of
/// one leg, which bounds no room): such a loop is placed against as it
/// was last drawn whole, where it was ([`placed_among`]).
fn drawn_alone(
    steps: &[Result<Step<f64>, sketch::HeldStepFault>],
    tol: Tol,
) -> Option<Vec<[f64; 2]>> {
    let steps: Vec<Step<f64>> = steps
        .iter()
        .map(|step| step.as_ref().ok().copied())
        .collect::<Option<_>>()?;
    let drawn = sketch::preview(sketch::profile_plane(), &[steps], tol, PLACING_CHORD).ok()?;
    let points = drawn.loops.into_iter().next()??.points;
    (points.len() >= 3).then_some(points)
}

/// **The loop `Add … loop` appends** ([`crate::drafts::template_steps`]):
/// placed among `drawn` ([`placed_among`]), sized as the last circle the
/// draft holds (`like`: its loop, and its radius at plain numbers), its
/// numbers round in the length unit the author writes the profile in. A
/// circle that takes that circle's radius reads the named variable its
/// radius reads, where it reads one in `landed`. `None` where there is
/// no room for it.
fn new_loop(
    kind: ShapeKind,
    edit: &StepsEdit,
    like: Option<(usize, f64)>,
    drawn: &[Vec<[f64; 2]>],
    (notation, landed): (
        Notation,
        &pncad::document::Doc<pncad::document::ProfileProgram>,
    ),
) -> Option<Change> {
    let unit = edit
        .authored_unit(StepArg::Radius, notation)
        .unwrap_or_else(|| notation.unit_of(pncad::quantity::UnitQuantity::Length));
    let (steps, took) = crate::drafts::template_steps(
        kind,
        crate::drafts::TemplateRoom {
            drawn,
            like: like.map(|(_, radius)| radius),
            unit,
        },
    )?;
    let radius = like.filter(|_| took).and_then(|(at, _)| {
        let (loop_, step) = edit.loaded_at(at).first().copied().flatten()?;
        let var = landed.slot(
            edit.node,
            SlotId::Profile {
                loop_,
                step,
                arg: StepArg::Radius,
            },
        )?;
        let name = landed.var_name(var)?.clone();
        Some(Formula::named(name, pncad::document::Dimension::Length))
    });
    Some(Change::AddLoop { steps, radius })
}

/// **Whether the preview says loop `index` is not closed** — drawn
/// short of a close, or undrawable for want of one.
fn unclosed(preview: Option<&Result<ProfilePreview, PreviewError>>, index: usize) -> bool {
    match preview {
        Some(Ok(drawn)) => drawn
            .loops
            .get(index)
            .is_some_and(|each| each.as_ref().is_some_and(|each| each.end.is_unfinished())),
        Some(Err(PreviewError::Transition {
            loop_, verb: None, ..
        })) => *loop_ == index,
        Some(Err(_)) | None => false,
    }
}

/// **The row that closes a loop whose last row ends on its start**: a
/// last row targeting the point its `start` row names, retargeted to
/// the start itself — the same leg, now the one that closes the loop
/// (PATHS-DESIGN: a loop closes on a step that targets `Start`, never
/// on a point that happens to be there). Its row among `shown`, and the
/// step. `None` for any other loop, and for a verb with arguments
/// besides its target.
fn closing_row(shown: &[StepRow]) -> Option<(usize, Step<f64>)> {
    let mut steps = shown.iter().enumerate().filter_map(|(at, row)| match row {
        StepRow::Step(step) => Some((at, step)),
        StepRow::Blank | StepRow::Written(..) => None,
    });
    let (_, Step::Start(start)) = steps.next()? else {
        return None;
    };
    let (at, last) = steps.next_back()?;
    let on_start =
        |end: &Target<f64>| matches!(end, Target::Point(end) if end.equals_exactly(*start));
    let closed = match last {
        Step::LineTo(end) if on_start(end) => Step::LineTo(Target::Start),
        Step::ArcOnto(at @ DirectedTarget::Point { p, .. }) if p.equals_exactly(*start) => {
            Step::ArcOnto(sketch::re_ended(at, Target::Start))
        }
        Step::ArcTo(ArcData::End { target }) if on_start(target) => Step::ArcTo(ArcData::End {
            target: Target::Start,
        }),
        _ => return None,
    };
    Some((at, closed))
}

/// Which step of its loop row `row` of `shown` is.
fn steps_among(shown: &[StepRow], row: usize) -> usize {
    shown[..row].iter().filter(|row| !row.is_blank()).count()
}

/// What the button that closes a loop at its start says on hover.
const CLOSE_HOVER: &str = "the last row ends on the start point; a loop closes on a row whose end \
    is the start itself, which this sets";

/// **The box the drawn loops span**, `[min, max]`, where the preview
/// drew any: what a loop added to the profile is placed inside
/// ([`crate::drafts::template_steps`]).
fn drawn_extent(preview: Option<&Result<ProfilePreview, PreviewError>>) -> Option<[[f64; 2]; 2]> {
    let Some(Ok(drawn)) = preview else {
        return None;
    };
    sketch::span(
        drawn
            .loops
            .iter()
            .flatten()
            .flat_map(|each| each.points.iter().map(|&at| [at, at])),
    )
    .filter(|[lo, hi]| hi[0] > lo[0] && hi[1] > lo[1])
}

/// **What the editor says of the loops its preview draws**: how many,
/// and each loop of the face that is not among them, which is read off
/// the body.
fn loops_drawn(loops: &[Option<sketch::PreviewLoop>]) -> String {
    let drawn = loops.iter().flatten().count();
    let said = format!("{drawn} loop(s), drawn in the viewport");
    let undrawn = (loops.iter().enumerate()).filter(|(_, each)| each.is_none());
    match undrawn_said(undrawn.map(|(index, _)| index)) {
        Some(undrawn) => format!("{said}; {undrawn}"),
        None => said,
    }
}

/// What the editor says of the loops of the face at `places`, which are not
/// drawn; `None` for none.
fn undrawn_said(places: impl Iterator<Item = usize>) -> Option<String> {
    let names: Vec<String> = places.map(loop_name).collect();
    (!names.is_empty()).then(|| format!("{} {FACE_UNDRAWN}", crate::nodes::listed(&names)))
}

/// What the editor says of a loop of the face that no landed run drew.
pub(crate) const FACE_UNDRAWN: &str = "is read off the body, and is drawn once the profile is \
    worked out";

/// What the edit door says while a held step lowers against the pen.
pub(crate) const PEN_UNDRAWN: &str = "a step reads a trace, which only an evaluation lowers: the \
    viewport shows the outline as the document has it";

/// **What a loop is called**, on its header row, on the picture and in a
/// refusal: its place in the program, from zero.
pub(crate) fn loop_name(index: usize) -> String {
    format!("loop {index}")
}

/// The button that drops a loop, on its loop's header row.
pub(crate) const REMOVE_LOOP: &str = "Remove loop";

/// The button that appends a loop starting as `kind`'s template.
pub(crate) fn add_loop_label(kind: ShapeKind) -> String {
    format!("Add {} loop", shape_word(kind))
}

/// The word a template shape is called by (`ShapeKind::ALL`'s label).
fn shape_word(kind: ShapeKind) -> &'static str {
    ShapeKind::ALL
        .into_iter()
        .find_map(|(each, label)| (each == kind).then_some(label))
        .unwrap_or_else(|| unreachable!("`ShapeKind::ALL` lists every shape"))
}

/// **The editor's add-loop row**, one button per template
/// ([`ShapeKind`]): the template clicked, if one was.
pub(crate) fn add_loop_row(ui: &mut egui::Ui) -> Option<ShapeKind> {
    let row = |ui: &mut egui::Ui| {
        let mut added = None;
        for (kind, _) in ShapeKind::ALL {
            if ui.button(add_loop_label(kind)).clicked() {
                added = Some(kind);
            }
        }
        added
    };
    own_row(ui, "add loop", |ui| crate::widgets::row(ui, row).inner)
}

/// **A row under or between the editor's lists, drawn in ids of its
/// own**, so its buttons keep theirs, and the keyboard with them, when a
/// loop or a step arrives or leaves above it (egui counts a child's
/// widgets from what came before the child).
fn own_row<R>(
    ui: &mut egui::Ui,
    row: impl std::hash::Hash + core::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let id = egui::Id::new("profile editor row").with(row);
    ui.scope_builder(egui::UiBuilder::new().id(id), add).inner
}

/// What the editor says of `preview` alone, over a draft with no row that
/// [`ADD_STEP`] can follow.
#[cfg(test)]
pub(crate) fn preview_verdict(
    ui: &mut egui::Ui,
    (theme, notation): (Theme, Notation),
    preview: &Result<ProfilePreview, PreviewError>,
) {
    StepsSaid::of(preview, notation, sketch::NO_LOOPS).ui(ui, &theme, None, false);
    if matches!(preview_place(preview), Place::Loop(_)) {
        way_on_ui(ui, &theme, Some(preview), (ReadAs::Loops, false));
    }
}

/// Why the picture is empty while a loop is still being written: a
/// loop none of whose sides is settled has nothing to draw, and
/// [`sketch::preview`] then draws none.
pub(crate) const NOTHING_DRAWN_YET: &str =
    "nothing is drawn until every loop has a side with both its ends written";

/// [`NOTHING_DRAWN_YET`], of a path.
pub(crate) const NO_LEG_DRAWN_YET: &str =
    "nothing is drawn until the path has a leg with both its ends written";

/// **The notation row**: the two pickers every length and angle field
/// of a path editor is written in.
pub(crate) fn notation_row(
    ui: &mut egui::Ui,
    salt: &str,
    length_unit: &mut LengthUnit,
    angle_unit: &mut AngleUnit,
) {
    crate::widgets::row(ui, |ui| {
        ui.weak("written in");
        length_picker(ui, &format!("{salt}_length"), length_unit);
        angle_picker(ui, &format!("{salt}_angle"), angle_unit);
    });
}

/// **One row of a step list, as [`step_rows_ui`] draws it**: a step at
/// plain numbers, whose verb and fields it draws, or a step it has no
/// such view of, shown in words as written — the edit door's step
/// that lowers against the pen, which keeps its row's controls.
#[derive(Clone, Debug)]
pub(crate) enum StepRow {
    /// A step at plain numbers.
    Step(Step<f64>),
    /// A step shown as written: its words after its verb
    /// ([`crate::sketch::HeldStep::words_after_verb`]), and the path
    /// verb it is written with, which the row says by its phrase at the
    /// row's tip and hovers as any row's verb does
    /// ([`sketch::verb_hover`]).
    Written(String, Option<Verb>),
    /// A row with no verb yet ([`crate::drafts::Row::Blank`]): its verb
    /// picker and its controls, and nothing else.
    Blank,
}

impl StepRow {
    /// Whether this row has no verb yet, and so holds no step.
    pub(crate) fn is_blank(&self) -> bool {
        matches!(self, Self::Blank)
    }
}

/// **The path editor's step list**: one row per step, and under them
/// the controls of the whole list, `Clear` and, while the chain is open,
/// [`ADD_STEP`] — the list the profile editor draws for each loop, whose
/// own identity `of` is.
///
/// **The list's shape is the caller's to change.** Fields write their
/// numbers in place; a row inserted, removed, moved or re-verbed, or
/// the list cleared, is answered as a [`RowEdit`] for the caller to
/// apply — the edit door carries which committed step each row is
/// through it ([`StepsEdit::edit_row`]). One per frame: two
/// gestures in one frame do not compound into a move nobody asked for.
///
/// **Drawing it never writes a value.** A field writes back only on
/// its own edit, and a bounded field does not pull a document value it
/// was handed into its authoring range (`widgets::path_step_fields`'s
/// split-circle count).
///
/// **A step is one row**: `☰ N <verb> <its fields>`, wrapping onto a
/// second line only where the pane is too narrow for its fields.
/// The verb is said as a person's phrase for it ([`Verb::phrase`]).
/// Changing a row's verb replaces the step with a fresh one of that
/// verb rather than carrying numbers across: two verbs' fields mean
/// different things (a `line`'s length is not a `turn`'s angle), so a
/// carried number would be a guess the editor cannot check.
///
/// **The handle (`☰`) is the row's one control.** Dragging it onto
/// another row moves the step there; clicking it opens the row's menu:
/// insert a step after, remove it, move it a place earlier or later,
/// and its fields' doors ([`ArgDoors::doors`]). Nothing follows a
/// loop's close, so a closing row's menu offers no insert after it.
///
/// **The row number is the one the refusals use** and the one the
/// viewport draws at the step's vertex: the step's place in its loop's
/// program. A preview refusal reads "loop 0 step 2", so it is
/// zero-based, matching the sentence. A row with no verb yet
/// ([`StepRow::Blank`]) has none: it is no step of the program, so the
/// rows after it keep the numbers the program gives their steps.
///
/// **`Add step` makes the chain's next step** ([`next_steps`]): an
/// outline's last verb again, else a line, where the tip takes it, and a
/// path's way on along its heading, which is two steps in one edit at a
/// leg's end. Its numbers are placed as a picked verb's are, and the last
/// step's first number takes the keyboard. Where nothing can follow, it
/// adds a row with no verb. A path has [`ADD_BEND`] beside it, two steps
/// in one edit.
///
/// **Insert adds a row with no verb yet**, and picking its verb makes
/// it a step whose numbers are placed where the row stands
/// ([`sketch::placed_step`]): a leg in the middle of a loop bends out
/// off the leg it splits rather than doubling back on it, and one at
/// the open end of a chain turns a corner off it, at the size of what
/// is drawn around it (`within`, the profile's drawn extent, where the
/// loop has none of its own).
///
/// **The verb menu offers only what the lattice admits at that
/// tip**, each phrase beside its sentence ([`Verb::meaning`]), and
/// shows the rest greyed with the tip's state as their hover text. The
/// tip comes from replaying the rows before it
/// ([`sketch::tip_state_at`]); what it admits is read off the kernel's
/// own transition table ([`sketch::admits_at`]) and, for an arc spec,
/// off its dispatcher's forms — both projected from the declarations
/// the replay runs, so the editor keeps no copy of the lattice. A verb
/// picked lands in the first arc form its row takes; one that takes the
/// place of another verb keeps the numbers both have, in that verb's
/// form where the row takes it.
///
/// Rows shown as written ([`StepRow::Written`]) keep their handle. The
/// tip after one is the evaluation's, so a row past one has no tip
/// state and admits every verb ([`sketch::admits_at`]).
///
/// The fields' doors (`args`) and `rows.held` name a row by its step's
/// place in the program: `held` is set to the step whose widgets hold
/// the keyboard focus or the drag, the doors under it included: the
/// step being edited. `rows.lit` is set to that step, else to the step
/// whose row the pointer is over: the step the viewport lights.
/// `rows.focus` is a step to bring into view and put the keyboard in
/// (a segment clicked in the viewport, a step just added); it is taken
/// once done, and left at the step that [`ADD_STEP`] makes.
#[must_use = "a row edit the caller drops is a gesture that did nothing"]
pub(crate) fn step_rows_ui(
    ui: &mut egui::Ui,
    (salt, of, within): (&str, egui::Id, Option<[[f64; 2]; 2]>),
    (tol, whole): (Tol, WholeBuilds),
    args: &mut dyn ArgDoors,
    steps: &mut [StepRow],
    rows: &mut RowsFocus,
) -> Option<RowEdit> {
    // The frame's one row edit, answered after the loop (a list cannot
    // be reordered or shortened while it is being iterated); the first
    // gesture of the frame is the one answered.
    let mut edit: Option<RowEdit> = None;
    // Each row's step's place in the program; a blank row's is the
    // place its step would take.
    let places: Vec<usize> = steps
        .iter()
        .scan(0, |place, row| {
            let at = *place;
            *place += usize::from(!row.is_blank());
            Some(at)
        })
        .collect();
    // The tip each row's step lands on, read off the replay of the
    // steps before it. Every frame rather than only while a menu is
    // open, because the arc pickers grey their refused modes from
    // it too; a replay per row of a hand-authored path is cheap.
    let viewed: Vec<Step<f64>> = steps
        .iter()
        .filter(|row| !row.is_blank())
        .map_while(|row| match row {
            StepRow::Step(step) => Some(*step),
            StepRow::Written(..) | StepRow::Blank => None,
        })
        .collect();
    // One replay per place of the viewed steps, read by every row: the
    // tip its step lands on, and whether the step after it closes.
    let tips: Vec<Option<TipState>> = (0..=viewed.len())
        .map(|place| sketch::tip_state_at(&viewed, place, tol))
        .collect();
    let states: Vec<Option<TipState>> = places
        .iter()
        .map(|&place| tips.get(place).copied().flatten())
        .collect();
    // The rows as the frame began: a step per step row, nothing for a
    // blank one; and where the first row shown as written stands.
    let listed: Vec<Option<Step<f64>>> = steps
        .iter()
        .map(|row| match row {
            StepRow::Step(step) => Some(*step),
            StepRow::Written(..) | StepRow::Blank => None,
        })
        .collect();
    let listed_blank: Vec<bool> = steps.iter().map(StepRow::is_blank).collect();
    let verbs: Vec<Option<Verb>> = steps
        .iter()
        .map(|row| match row {
            StepRow::Step(step) => Some(step.verb()),
            StepRow::Written(_, verb) => *verb,
            StepRow::Blank => None,
        })
        .collect();
    let steps_held = listed_blank.iter().filter(|blank| !**blank).count();
    let written_at = steps
        .iter()
        .position(|row| matches!(row, StepRow::Written(..)))
        .unwrap_or(steps.len());
    // The rows a move is judged over, and how what they build is
    // counted: the whole path, or the rows before one shown as written
    // ([`move_refused`]).
    let judged_rows = &listed[..written_at];
    // The rows before a written one cannot see what the rows from it on
    // decide; the whole path, as its landed run says, can. The whole
    // path's own count needs no cap.
    let (built, whole): (Built, Option<WholeBuilds>) = if written_at == steps.len() {
        (sketch::replayable_prefix, None)
    } else {
        (sketch::open_prefix, Some(whole))
    };
    // What the list builds, replayed once and only when a move is asked
    // about (a menu open, a drag live).
    let prefix_now = std::cell::OnceCell::new();
    let move_refusal = |from: usize, to: usize| -> Option<String> {
        let now = *prefix_now.get_or_init(|| {
            let open = built(
                &judged_rows.iter().flatten().copied().collect::<Vec<_>>(),
                tol,
            );
            whole.map_or(open, |whole| whole.capping(open))
        });
        move_refused(judged_rows, (from, to), (now, built), tol)
    };
    let last = steps.len().saturating_sub(1);
    // Whether row `index` closes the loop, so nothing follows it. What a
    // step shown as written does is the evaluation's to say: a path that
    // built whole, one such row in it, closed.
    let read = args.read_as();
    let closes = |index: usize| {
        let ends = (places[index] + 1).min(viewed.len());
        !listed_blank[index]
            && (tips.get(ends).copied().flatten() == Some(TipState::Closed)
                || index == last && whole == Some(WholeBuilds::All) && read == ReadAs::Loops)
    };
    let list = egui::Id::new((salt, "step_rows"));
    // The held widget, and whether it has been drawn yet this pass:
    // the row it is first drawn in is the one it sits in.
    let holding = ui
        .ctx()
        .memory(egui::Memory::focused)
        .or_else(|| ui.ctx().dragged_id());
    let drawn = |ui: &egui::Ui| {
        holding.is_some_and(|id| {
            ui.ctx()
                .viewport(|vp| vp.this_pass.widgets.get(id).is_some())
        })
    };
    let mut was_drawn = drawn(ui);
    let mut hovered: Option<usize> = None;
    for (index, &state) in states.iter().enumerate() {
        let row_salt = format!("{salt}_step_{index}");
        let place = places[index];
        let blank = steps[index].is_blank();
        // A step the viewport asked for: its row is scrolled to and its
        // first field takes the keyboard.
        let focusing = !blank && rows.focus == Some(place);
        if focusing {
            rows.focus = None;
        }
        // A row's controls and fields are one block, keyed by the loop
        // and the row's index: a row above the pointer's that rewraps
        // (a field's text refused or typed over) moves no row under the
        // pointer (`pane::hold`). What is said under the row is drawn
        // outside it, a block of its own (`ArgDoors::under`), so no
        // control sits under a changing part of the row's block.
        super::hold::block(ui, (salt, "row", index), |ui| {
            let (mut first, mut verb_menu, mut values) = (None, None, false);
            let row = crate::widgets::row(ui, |ui| {
                let handle = ui
                    .add(egui::Label::new(GLYPH_HANDLE).sense(egui::Sense::click_and_drag()))
                    .on_hover_text(HANDLE_HOVER);
                handle.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, HANDLE_NAME)
                });
                if handle.drag_started() {
                    handle.dnd_set_drag_payload(RowDrag { list, index });
                }
                if handle.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                } else if handle.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                // Zero-based, because "loop 0 step 2" is; a row with no
                // verb is no step, and has no number.
                if blank {
                    ui.weak("·");
                } else {
                    ui.weak(format!("{place}"));
                }
                let verb = match &mut steps[index] {
                    StepRow::Step(step) => Some(step.verb()),
                    StepRow::Blank => None,
                    StepRow::Written(words, verb) => {
                        // The verb said as a viewed row of it says it,
                        // then what is written after it.
                        let phrase = verb.map_or("", |verb| verb.phrase());
                        let label = ui.label(format!("{phrase}{words}"));
                        if let Some(verb) = verb {
                            label.on_hover_text(sketch::verb_hover(*verb, read));
                        }
                        return handle;
                    }
                };
                let shown = verb.map_or(PICK_A_VERB, |verb| verb.phrase());
                let combo = crate::widgets::combo(ui, (salt, "verb", index), shown, VERB_WIDTH);
                // Every verb in view at once, as far as the window
                // allows: a list scrolled past half its verbs hides the
                // ones a person is choosing between.
                let height = ui.ctx().content_rect().height() - VERB_MENU_SPARE;
                let combo = crate::widgets::tall_list(ui, combo, height, |ui| {
                    ui.set_min_width(VERB_MENU_WIDTH);
                    ui.set_max_width(VERB_MENU_WIDTH);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let driven = args.driven(place);
                    for &option in sketch::offered_verbs() {
                        let picked = || {
                            reverb(
                                (index, option, state, read),
                                (&viewed, places[index], blank),
                                &driven,
                                within,
                                args.notation(),
                                tol,
                            )
                        };
                        let drops = || match (&listed[index], picked()) {
                            (Some(was), RowEdit::Replace { step, .. }) => {
                                crate::widgets::drops_driven(
                                    &driven,
                                    &sketch::step_args(was),
                                    &sketch::step_args(&step),
                                    option.phrase(),
                                )
                            }
                            _ => None,
                        };
                        let refusal = if Some(option) == verb {
                            None
                        } else if let Err(state) = sketch::admits_at(state, option) {
                            Some(sketch::refused_verb_hover(option, state, read))
                        } else if let Some(why) =
                            closes_a_path(read).filter(|_| closes_a_loop(option))
                        {
                            Some(why)
                        } else if let Some(why) = whole_loop_refusal(&verbs, index, option) {
                            Some(why.to_owned())
                        } else if driven.is_empty() || blank {
                            None
                        } else {
                            drops()
                        };
                        ui.horizontal(|ui| {
                            // `add_enabled` on the widget itself, not
                            // an `add_enabled_ui` around it: the reason
                            // a choice is greyed out is told through
                            // `on_disabled_hover_text`, and that is a
                            // `Response`'s door.
                            let choice = ui.add_enabled(
                                refusal.is_none(),
                                egui::Button::selectable(Some(option) == verb, option.phrase())
                                    .min_size(egui::vec2(VERB_WIDTH, 0.0)),
                            );
                            // One line per verb, so the whole list is in
                            // view; the sentence in full is the hover.
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(option.meaning_as(read)).weak().small(),
                                )
                                .truncate(),
                            );
                            match refusal {
                                Some(why) => {
                                    choice.on_disabled_hover_text(why);
                                }
                                None => {
                                    let choice =
                                        choice.on_hover_text(sketch::verb_hover(option, read));
                                    if choice.clicked() && Some(option) != verb {
                                        edit = edit.take().or_else(|| Some(picked()));
                                    }
                                }
                            }
                        });
                    }
                });
                verb_menu = Some(combo.response.id);
                if let Some(verb) = verb {
                    combo.response.on_hover_text(sketch::verb_hover(verb, read));
                }
                if let StepRow::Step(step) = &mut steps[index] {
                    let was = *step;
                    (first, values) =
                        path_step_fields_first(ui, &row_salt, (&mut *args, place), state, step);
                    // A target or an arc switched to another form is placed
                    // where the row stands, as a picked verb is, rather than
                    // at the form's fixed starting numbers.
                    let around = (
                        &viewed[..place.min(viewed.len())],
                        &viewed[(place + 1).min(viewed.len())..],
                    );
                    let driven = args.driven(place);
                    let was = sketch::Was {
                        step: &was,
                        driven: &driven,
                    };
                    if let Some(placed) =
                        sketch::replaced(was, (step, read), around, within, args.notation(), tol)
                    {
                        *step = placed;
                    }
                }
                handle
            });
            let handle = row.inner;
            let row = row.response;
            if focusing {
                row.scroll_to_me(None);
                // A step with no number (a close onto the start) holds the
                // keyboard at its verb.
                match (first, verb_menu) {
                    (Some(field), _) => crate::widgets::type_over(ui.ctx(), field),
                    (None, Some(verb)) => ui.memory_mut(|memory| memory.request_focus(verb)),
                    (None, None) => {}
                }
            }
            let written = matches!(steps[index], StepRow::Written(..));
            let doors = values || (written && args.written_doors(place));
            let menu = step_menu_ui(
                &handle,
                egui::Id::new((salt, "step_menu", index)),
                (index, last, closes(index)),
                &move_refusal,
                doors.then_some((&mut *args, place)),
            );
            let dropped = row_drop_ui(ui, &row, (list, index), &move_refusal);
            edit = edit.take().or(menu).or(dropped);
            if row.contains_pointer() && !blank {
                hovered = Some(place);
            }
        });
        if !steps[index].is_blank() {
            args.under(ui, place);
            let now = drawn(ui);
            if now && !was_drawn {
                rows.held = Some(place);
            }
            was_drawn = now;
        }
    }
    rows.lit = rows.held.or(hovered);
    let open = steps.is_empty() || !closes(last);
    let waits = steps
        .last()
        .is_some_and(StepRow::is_blank)
        .then_some(STEP_WAITS_FOR_A_VERB);
    let tip = (viewed.len() == steps_held)
        .then(|| tips.last().copied().flatten())
        .flatten();
    let no_bend = waits.map(str::to_owned).or_else(|| match tip {
        None => Some(NO_END_TO_BEND.to_owned()),
        Some(tip) => {
            (sketch::admits_at(Some(tip), Verb::Tangent).err()).map(|_| ADD_A_LEG_FIRST.to_owned())
        }
    });
    let foot = super::hold::block(ui, (salt, "foot"), |ui| {
        own_row(ui, (salt, "foot"), |ui| {
            // `Clear` first and never missing, so that neither a chain that
            // closes nor one that is cleared moves a control.
            crate::widgets::row(ui, |ui| {
                let cleared = crate::widgets::losing(ui, "clear", of, |ui| {
                    let clear = ui.add_enabled(!steps.is_empty(), egui::Button::new("Clear"));
                    clear.on_disabled_hover_text(NOTHING_TO_CLEAR)
                });
                let added = open
                    && crate::widgets::gated_button(ui, egui::Button::new(ADD_STEP), waits, None);
                let bent = read == ReadAs::Path
                    && crate::widgets::gated_button(
                        ui,
                        egui::Button::new(ADD_BEND),
                        no_bend.as_deref(),
                        Some(ADD_BEND_HOVER),
                    );
                (cleared, added, bent)
            })
            .inner
        })
    });
    let foot = match foot {
        (true, ..) => Some(RowEdit::Clear),
        (false, true, _) => {
            let next = next_steps((&viewed, read), tip, within, args.next_notation(), tol);
            Some(match next {
                Some(next) => {
                    if edit.is_none() {
                        rows.focus = Some(steps_held + next.len() - 1);
                    }
                    RowEdit::Append(next)
                }
                None => RowEdit::Blank(steps.len()),
            })
        }
        (false, false, true) => {
            // The arc's radius takes the keyboard.
            if edit.is_none() {
                rows.focus = Some(steps_held + 1);
            }
            let bend = sketch::bend(&viewed, within, args.next_notation(), tol);
            Some(RowEdit::Append(bend.to_vec()))
        }
        (false, false, false) => None,
    };
    edit.or(foot)
}

/// **Why `option` cannot be the verb of row `index`** of rows whose verbs
/// are `verbs`: a verb that is a whole loop stands alone in its loop, and
/// the document holds no program of one among other steps.
fn whole_loop_refusal(verbs: &[Option<Verb>], index: usize, option: Verb) -> Option<&'static str> {
    let mut others = (verbs.iter().enumerate())
        .filter(|&(at, _)| at != index)
        .filter_map(|(_, verb)| *verb)
        .peekable();
    if others.peek().is_some() && option.is_loop_form() {
        return Some(VERB_IS_A_LOOP);
    }
    (others.any(Verb::is_loop_form)).then_some(ANOTHER_ROW_IS_THE_LOOP)
}

/// Whether a step of `verb` closes the loop it is in, whatever its
/// numbers: a whole loop, or the closing arc.
fn closes_a_loop(verb: Verb) -> bool {
    verb.is_loop_form() || verb == Verb::CloseTo
}

/// **Whether [`ADD_STEP`] can be pressed under an open chain of `rows`**:
/// not while the last has no verb ([`STEP_WAITS_FOR_A_VERB`]).
fn adds_step(rows: &[Row]) -> bool {
    rows.last() != Some(&Row::Blank)
}

/// **The steps that [`ADD_STEP`] writes after `steps`**, whose tip is
/// `tip`, as one edit, placed as a picked verb's are.
///
/// **An outline's is one step**: of the last step's own verb where the tip
/// takes it, so a polygon's corner is one press and its two numbers; else
/// a line to a point, which is what follows a start and a leg by a length.
/// The line is also what follows where the last verb's step would be
/// refused and the line would not.
///
/// **A path goes on along its heading**, by a length or an angle and to
/// no point, so an edit of an earlier leg carries the later ones along: at
/// a leg's end on smoothly by a length ([`sketch::straight_on`], two
/// steps), and an arc after a step its author wrote to say that the path
/// goes on smoothly. It runs to a point only where the tip has no heading
/// to go on along, and turns a corner only where its author turns one.
///
/// `None` where the tip takes none of these, or is not known (a step
/// before it is refused): the person picks.
fn next_steps(
    (steps, read): (&[Step<f64>], ReadAs),
    tip: Option<TipState>,
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> Option<Vec<Step<f64>>> {
    let tip = tip?;
    let last = steps.last()?.verb();
    let takes = |verb| sketch::admits_at(Some(tip), verb).is_ok();
    let placed = |verb| {
        let verb = (verb, Some(tip), read);
        sketch::placed_step(verb, None, (steps, &[]), within, notation, tol)
    };
    if read == ReadAs::Path {
        if takes(Verb::Tangent) {
            return Some(sketch::straight_on(steps, within, notation, tol).to_vec());
        }
        let on = [Verb::Line, Verb::LineTo]
            .into_iter()
            .find(|&verb| takes(verb));
        let verb = if last == Verb::Tangent {
            Some(Verb::ArcTo)
        } else {
            on
        };
        return verb.map(|verb| vec![placed(verb)]);
    }
    let ways: Vec<Step<f64>> = ([last, Verb::LineTo].into_iter())
        .filter(|&verb| takes(verb))
        .map(placed)
        .collect();
    let clean = |step: &&Step<f64>| sketch::stands_clean(&[steps, &[**step]].concat(), tol);
    let way = ways.iter().find(clean).or(ways.first());
    way.map(|&step| vec![step])
}

/// **The step a verb picked in row `index`'s menu makes**: a fresh
/// step of `verb` at `state`, its numbers placed between the steps
/// either side of the row's own ([`sketch::placed_step`]) — a blank
/// row's step goes in between `viewed`'s, a step row's is replaced and
/// keeps the numbers both verbs have.
fn reverb(
    (index, verb, state, read): (usize, Verb, Option<TipState>, ReadAs),
    (viewed, place, blank): (&[Step<f64>], usize, bool),
    driven: &[StepArg],
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> RowEdit {
    let place = place.min(viewed.len());
    let after = (place + usize::from(!blank)).min(viewed.len());
    RowEdit::Replace {
        index,
        step: sketch::placed_step(
            (verb, state, read),
            (viewed[place..after].first()).map(|step| sketch::Was { step, driven }),
            (&viewed[..place], &viewed[after..]),
            within,
            notation,
            tol,
        ),
    }
}

/// **Row `index`'s handle menu** (of rows up to `last`), the edit
/// picked in it: insert a step after (not after a step that `closes`
/// the loop), remove it, move it a place earlier or later (greyed with
/// `move_refusal`'s why), and, where `doors` names the doors' row,
/// its fields' doors ([`ArgDoors::doors`]).
fn step_menu_ui(
    handle: &egui::Response,
    id: egui::Id,
    (index, last, closes): (usize, usize, bool),
    move_refusal: &dyn Fn(usize, usize) -> Option<String>,
    doors: Option<(&mut dyn ArgDoors, usize)>,
) -> Option<RowEdit> {
    egui::Popup::menu(handle)
        .sense(crate::widgets::NO_STOP)
        .id(id)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let act = |ui: &mut egui::Ui, label: &str, blocked: Option<&str>| {
                let button = ui.add_enabled(blocked.is_none(), egui::Button::new(label));
                let clicked = match blocked {
                    None => button.clicked(),
                    Some(why) => button.on_disabled_hover_text(why).clicked(),
                };
                if clicked {
                    ui.close();
                }
                clicked
            };
            let after = match (closes, index) {
                (false, _) => None,
                (true, 0) => Some(STEP_IS_THE_LOOP),
                (true, _) => Some(STEP_CLOSES),
            };
            let earlier = match index {
                0 => Some(STEP_IS_FIRST.to_owned()),
                _ => move_refusal(index, index - 1),
            };
            let later = match index == last {
                true => Some(STEP_IS_LAST.to_owned()),
                false => move_refusal(index, index + 1),
            };
            let inserts = act(ui, INSERT_AFTER, after);
            let removes =
                crate::widgets::losing(ui, "remove step", id, |ui| ui.button(REMOVE_STEP));
            if removes {
                ui.close();
            }
            let edit = [
                inserts.then_some(RowEdit::Blank(index + 1)),
                removes.then_some(RowEdit::Remove(index)),
                act(ui, MOVE_EARLIER, earlier.as_deref()).then(|| RowEdit::Move(index, index - 1)),
                act(ui, MOVE_LATER, later.as_deref()).then(|| RowEdit::Move(index, index + 1)),
            ]
            .into_iter()
            .flatten()
            .next();
            // A step's values' doors, whether a value drew a field or the
            // marker of a value with no reading (whose repair is its unit
            // door); a step with no values says nothing of doors.
            if let Some((args, place)) = doors {
                ui.separator();
                if !args.doors(ui, place) {
                    ui.weak(NO_DOORS);
                }
            }
            edit
        })
        .and_then(|shown| shown.inner)
}

/// **A handle dropped on `row`** (row `index` of the list `list`): the
/// move of its step here, unless `move_refusal` greys it. A row the
/// drag is over draws where the step would land.
fn row_drop_ui(
    ui: &egui::Ui,
    row: &egui::Response,
    (list, index): (egui::Id, usize),
    move_refusal: &dyn Fn(usize, usize) -> Option<String>,
) -> Option<RowEdit> {
    // The move under the pointer, judged once a frame: the frame it is
    // released on reads the same judgement it drew its line by.
    let live = row.dnd_hover_payload::<RowDrag>().filter(|from| {
        from.list == list && from.index != index && move_refusal(from.index, index).is_none()
    })?;
    let y = if live.index < index {
        row.rect.bottom()
    } else {
        row.rect.top()
    };
    ui.painter()
        .hline(row.rect.x_range(), y, ui.visuals().selection.stroke);
    row.dnd_release_payload::<RowDrag>()
        .filter(|from| *from == live)
        .map(|from| RowEdit::Move(from.index, index))
}

/// **Which step the list is about**, beside the list itself: in, a
/// step to bring into view; out, the step being edited and the step
/// the viewport lights ([`step_rows_ui`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RowsFocus {
    /// A step to scroll to and put the keyboard in, taken once done.
    pub(crate) focus: Option<usize>,
    /// The step whose widgets hold the keyboard or the drag.
    pub(crate) held: Option<usize>,
    /// The held step, else the step whose row the pointer is over.
    pub(crate) lit: Option<usize>,
}

/// **What the whole path builds, as its landed run says** — the cap
/// on what the rows before a written one count as built now
/// ([`step_rows_ui`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WholeBuilds {
    /// The run cannot say: the draft is ahead of it, an earlier loop
    /// refused, or the profile failed for another cause. Caps the count
    /// at none, so no move before a written row is greyed.
    CannotSay,
    /// Every step: the profile has a value, or a later loop refused.
    All,
    /// The steps before the one the run refused in this loop.
    Before(usize),
}

impl WholeBuilds {
    /// `open`, the open count of the rows before a written one, capped
    /// by what the whole path builds.
    fn capping(self, open: usize) -> usize {
        match self {
            Self::CannotSay => 0,
            Self::All => open,
            Self::Before(step) => open.min(step),
        }
    }
}

/// **What loop `loop_` of the whole path builds, as the landed run
/// says** ([`WholeBuilds`]) — read off its evaluation, with no replay
/// of its own: every step where the profile has a value or the run
/// refused a later loop, the steps before the refused one where it
/// refused this one (`NodeErrorKind::ProfileReplay`; a chain's written
/// step lowers to one kernel step, so that step is the row's place),
/// and nothing it can say where an earlier loop refused or the profile
/// failed for another cause.
///
/// The run answers the draft only while the draft holds what the
/// document does and that document's run has landed. While the draft is
/// `ahead` of it (an edit not yet landed, a run owed), it cannot say,
/// which greys no move a row shown as written could make; the draft's
/// own refusal then speaks for it. So it never says more is built than
/// the whole path builds.
fn landed_builds(session: &DocSession, edit: &StepsEdit, loop_: usize, ahead: bool) -> WholeBuilds {
    use pncad::document::NodeErrorKind;
    if ahead {
        return WholeBuilds::CannotSay;
    }
    let Some(run) = session.evaluation() else {
        return WholeBuilds::CannotSay;
    };
    // standing-read: admitted — `landed_builds` asks whether the landed run built the edited
    // profile, to cap the move check before a row shown as written; it draws nothing
    if run.built(edit.node).is_ok() {
        return WholeBuilds::All;
    }
    // failure-read: admitted — `landed_builds` reads which step the landed run refused the edited
    // profile at, to cap the move check before a row shown as written; it says no word
    match run.node_error(edit.node) {
        Some(error) if error.node == edit.node => match &error.kind {
            NodeErrorKind::ProfileReplay {
                loop_: at, error, ..
            } => match usize::try_from(*at).map(|at| at.cmp(&loop_)) {
                Ok(core::cmp::Ordering::Equal) => WholeBuilds::Before(error.step()),
                Ok(core::cmp::Ordering::Greater) => WholeBuilds::All,
                Ok(core::cmp::Ordering::Less) | Err(_) => WholeBuilds::CannotSay,
            },
            _ => WholeBuilds::CannotSay,
        },
        _ => WholeBuilds::CannotSay,
    }
}

/// How many of a list's steps replay before one is refused
/// ([`sketch::replayable_prefix`], [`sketch::open_prefix`]).
type Built = fn(&[Step<f64>], Tol) -> usize;

/// **Why moving row `from` to stand at row `to` of `rows` is refused**
/// — `rows` a step per step row and `None` for a blank one, `built`
/// how many of a list's steps replay before one is refused, and `now`
/// that count for `rows` as they stand. A move is refused exactly when
/// the moved list builds fewer steps than the list does: it breaks a
/// step the list builds. A move that repairs an order lengthens the
/// prefix, and one past the list's first refusal cannot be judged by
/// it, so both are live. A blank row is no step and moves as nothing.
///
/// `rows` is the whole path ([`sketch::replayable_prefix`]), or the rows
/// before one shown as written ([`sketch::open_prefix`]): such a row's
/// step lowers against the pen its prefix leaves, so what it becomes
/// after a move is known only to an evaluation of the moved draft. There
/// `now` is what the whole path builds as its landed run says, capped by
/// the open count of `rows` ([`landed_builds`]), never more than the
/// whole path builds; and the open count of the moved rows is never
/// less than what the whole moved path builds (`sketch::open_prefix`).
/// So a move greyed builds less than the path does; the breaks let
/// through are the ones the open replay cannot see (the README's
/// list). A move of a row at or past `rows`' end is not judged here.
///
/// Answers the sentence for the step the moved list stops at: the
/// lattice's where the step order is what it refuses, else that its
/// geometry does not build there.
fn move_refused(
    rows: &[Option<Step<f64>>],
    (from, to): (usize, usize),
    (now, built): (usize, Built),
    tol: Tol,
) -> Option<String> {
    if from >= rows.len() || to >= rows.len() || rows[from].is_none() {
        return None;
    }
    let mut moved = rows.to_vec();
    let row = moved.remove(from);
    moved.insert(to, row);
    let moved: Vec<Step<f64>> = moved.into_iter().flatten().collect();
    let at = built(&moved, tol);
    if at >= now {
        return None;
    }
    let verb = moved[at].verb();
    let tip = sketch::tip_state_at(&moved, at, tol);
    let why = match sketch::admits_at(tip, verb) {
        Err(state) => sketch::not_here(verb.phrase(), state),
        Ok(()) => format!("{} does not build there", verb.phrase()),
    };
    Some(format!("there, step {at} would refuse: {why}"))
}

/// What a dragged handle carries: which list, and which row in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RowDrag {
    list: egui::Id,
    index: usize,
}

/// The button that adds a chain's next step, under its last row.
pub(crate) const ADD_STEP: &str = "Add step";

/// The button that adds a path's bend, under its last row
/// ([`sketch::bend`]): live where the path ends at the end of a leg.
pub(crate) const ADD_BEND: &str = "Add bend";

/// What [`ADD_BEND`] says on hover.
const ADD_BEND_HOVER: &str = "goes on smoothly from the last leg into an arc of a quarter turn";

/// Why [`ADD_BEND`] is not live where the path does not end at the end of
/// a leg.
const ADD_A_LEG_FIRST: &str = "add a leg first";

/// Why [`ADD_BEND`] is not live where the rows do not say where the path
/// ends.
const NO_END_TO_BEND: &str = "a step above is refused, or runs against a trace, so where the path \
     ends is not known here";

/// Why [`ADD_STEP`] is not live under a row with no verb.
const STEP_WAITS_FOR_A_VERB: &str = "pick the last row's verb first";

/// Why `Clear` is not live on a loop with no rows.
const NOTHING_TO_CLEAR: &str = "it has no steps";

/// What a row with no verb yet shows in its verb menu.
pub(crate) const PICK_A_VERB: &str = "pick a verb";

/// The handle's name, for a reader that does not see its glyph.
const HANDLE_NAME: &str = "step menu";

/// What the handle says on hover.
const HANDLE_HOVER: &str = "drag to move this step; click for insert, remove and its values' doors";

/// The handle menu's insert.
pub(crate) const INSERT_AFTER: &str = "Insert step after";
/// The handle menu's remove.
pub(crate) const REMOVE_STEP: &str = "Remove step";
/// The handle menu's move a place earlier.
pub(crate) const MOVE_EARLIER: &str = "Move earlier";
/// The handle menu's move a place later.
pub(crate) const MOVE_LATER: &str = "Move later";
/// What the handle menu says of a row whose values have no doors: the
/// doors read the evaluated document, and the run that has the row in it
/// has not landed.
const NO_DOORS: &str = "its values get their doors once this change is evaluated";

/// How wide the verb menu's button is, and its phrases' column.
const VERB_WIDTH: f32 = 130.0;
/// How wide the verb menu opens: a phrase and its sentence.
const VERB_MENU_WIDTH: f32 = 640.0;
/// How much shorter than the window the verb menu stops and scrolls: its
/// own frame, and a little of the window either side.
const VERB_MENU_SPARE: f32 = 24.0;

/// Why a row's move-earlier control is not live.
const STEP_IS_FIRST: &str = "it is already the first step";

/// Why a row's move-later control is not live.
const STEP_IS_LAST: &str = "it is already the last step";

/// Why a closing row's insert-after control is not live.
const STEP_CLOSES: &str =
    "nothing follows the step that ends on the start: insert after an earlier row";

/// Why a row that is a whole loop on its own (a circle, a rectangle)
/// takes no step after it.
const STEP_IS_THE_LOOP: &str = "this row is the whole loop: add another loop for more";

/// Why a verb that is a whole loop on its own cannot be picked in a loop
/// that has other steps.
const VERB_IS_A_LOOP: &str = "this is a whole loop on its own, and the loop has other steps: add \
    another loop for it, or remove them first";

/// Why no verb can be picked beside a row that is a whole loop.
const ANOTHER_ROW_IS_THE_LOOP: &str = "another row is the whole loop: add another loop for more";

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]
    /// **The row a held field sits in is the step being edited**: a
    /// click into the third row's field holds that row, and a frame with
    /// nothing held holds none.
    #[test]
    fn the_row_holding_the_keyboard_is_the_held_step() {
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};

        let mut rows: Vec<super::StepRow> = [
            Step::Start(Point2::new(0.0, 0.0)),
            Step::LineTo(Target::Point(Point2::new(0.0311, 0.0))),
            Step::LineTo(Target::Point(Point2::new(0.0311, 0.0577))),
            Step::LineTo(Target::Start),
        ]
        .into_iter()
        .map(super::StepRow::Step)
        .collect();
        let mut held = Vec::new();
        let painted = crate::pane::headless::painted_after_clicking("0.0577", |ui| {
            let mut focus = super::RowsFocus::default();
            let _ = super::step_rows_ui(
                ui,
                ("held", egui::Id::new("held"), None),
                (pncad::geom_core::Tol::witness(), super::WholeBuilds::All),
                &mut crate::widgets::WrittenIn(crate::props::Notation::CANONICAL),
                &mut rows,
                &mut focus,
            );
            held.push(focus.held);
        });
        assert_eq!(
            held,
            vec![None, None, Some(2)],
            "laid out, clicked, then held: {painted}"
        );
    }

    /// How `steps` stand alone under the preview: 0 clean or still open,
    /// 1 invalid, 2 refused.
    fn review_stands(steps: &[Step<f64>]) -> u8 {
        let tol = Tol::witness();
        match sketch::preview(sketch::profile_plane(), &[steps.to_vec()], tol, 1.0e-4) {
            Err(error) if error.is_unfinished() => 0,
            Err(_) => 2,
            Ok(drawn) => match drawn.hold() {
                None | Some(PreviewHold::Unfinished(_)) => 0,
                Some(sketch::PreviewHold::Invalid(_)) => 1,
                Some(PreviewHold::Refusal(_)) => 2,
            },
        }
    }

    /// **Review: `Add step` writes no step that is refused where a line
    /// would have been taken**, after every clean open chain of placed
    /// verbs, up to three past `start at`.
    #[test]
    fn review_add_step_writes_nothing_refused_where_a_line_is_taken() {
        let tol = Tol::witness();
        let place = |verb, tip, before: &[Step<f64>]| {
            sketch::placed_step(
                (verb, tip, crate::sketch::ReadAs::Loops),
                None,
                (before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            )
        };
        let mut chains = vec![vec![Step::Start(Point2::new(0.0, 0.0))]];
        let (mut bad, mut tried) = (Vec::new(), 0);
        for depth in 0..3 {
            let mut grown = Vec::new();
            for chain in &chains {
                let tip = sketch::tip_state_at(chain, chain.len(), tol);
                for &verb in sketch::offered_verbs() {
                    if tip.is_none() || sketch::admits_at(tip, verb).is_err() {
                        continue;
                    }
                    let mut next = chain.clone();
                    next.push(place(verb, tip, chain));
                    let after = sketch::tip_state_at(&next, next.len(), tol);
                    if review_stands(&next) != 0 || matches!(after, None | Some(TipState::Closed)) {
                        continue;
                    }
                    let notation = Notation::DEFAULT;
                    if let Some(added) = super::next_steps(
                        (&next, sketch::ReadAs::Loops),
                        after,
                        None,
                        notation,
                        tol,
                    ) {
                        tried += 1;
                        let with = |steps: &[Step<f64>]| [&next[..], steps].concat();
                        let line = sketch::admits_at(after, Verb::LineTo).is_ok()
                            && review_stands(&with(&[place(Verb::LineTo, after, &next)])) == 0;
                        if review_stands(&with(&added)) != 0 && line {
                            bad.push(format!("{:?}", with(&added)));
                        }
                    }
                    grown.push(next);
                }
            }
            if depth < 2 {
                chains = grown;
            }
        }
        assert!(tried > 20, "premise: {tried}");
        assert!(
            bad.is_empty(),
            "{} of {tried}:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    /// The arcs a step draws.
    fn review_arcs(step: &Step<f64>) -> Vec<pncad::profile::ArcData<f64>> {
        match *step {
            Step::ArcTo(spec) | Step::FilletArc { spec, .. } | Step::ArcFillet { spec, .. } => {
                vec![spec]
            }
            Step::ArcFilletArc { spec, spec2, .. } => vec![spec, spec2],
            _ => vec![],
        }
    }

    /// **Review: an arc whose verb is changed still turns the way it
    /// did**: its centre, end and radius are kept, so its side is too.
    #[test]
    fn review_a_changed_verb_keeps_the_way_an_arc_turns() {
        use pncad::geom_core::ArcSweep;
        use pncad::profile::{ArcData, ArcSide};
        let tol = Tol::witness();
        // A leg's end, and the same end with a bearing: a verb that takes
        // one is picked there.
        let leg_end = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.02, 0.0)];
        let headed = [leg_end[0], leg_end[1], Step::Tangent];
        let target = Target::Point(Point2::new(0.02, 0.02));
        let mut turned = Vec::new();
        for spec in [
            ArcData::Center {
                c: Point2::new(0.02, 0.01),
                winding: ArcSweep::Cw,
                target,
            },
            ArcData::Center {
                c: Point2::new(0.02, 0.01),
                winding: ArcSweep::Ccw,
                target,
            },
            ArcData::Radius {
                r: 0.01,
                side: ArcSide::Left,
            },
            ArcData::Radius {
                r: 0.01,
                side: ArcSide::Right,
            },
            ArcData::Bulge { target, b: 0.4 },
            ArcData::Bulge { target, b: -0.4 },
        ] {
            let was = [
                Step::ArcTo(spec),
                Step::ArcFillet {
                    spec,
                    radius: 0.001,
                },
                Step::FilletArc {
                    radius: 0.001,
                    spec,
                },
            ];
            for was in was {
                for verb in [
                    Verb::ArcTo,
                    Verb::ArcFillet,
                    Verb::FilletArc,
                    Verb::ArcFilletArc,
                ] {
                    if verb == was.verb() {
                        continue;
                    }
                    let by_radius = matches!(spec, ArcData::Radius { .. });
                    let before: &[Step<f64>] = match verb {
                        Verb::FilletArc => &headed,
                        Verb::ArcFillet | Verb::ArcFilletArc if by_radius => &headed,
                        _ => &leg_end,
                    };
                    let state = sketch::tip_state_at(before, before.len(), tol);
                    assert!(
                        sketch::admits_at(state, verb).is_ok(),
                        "{verb} at {state:?}"
                    );
                    let now = sketch::placed_step(
                        (verb, state, crate::sketch::ReadAs::Loops),
                        Some(sketch::Was::plain(&was)),
                        (before, &[]),
                        None,
                        Notation::DEFAULT,
                        tol,
                    );
                    // The arc that ends the step, unless it opened it.
                    let at =
                        usize::from(was.verb() != Verb::ArcFillet && verb == Verb::ArcFilletArc);
                    let kept = review_arcs(&now)[at];
                    if kept.mode() == spec.mode() && format!("{kept:?}") != format!("{spec:?}") {
                        turned.push(format!("{} -> {verb:?}: {spec:?} -> {kept:?}", was.verb()));
                    }
                }
            }
        }
        assert!(
            turned.is_empty(),
            "{}:\n{}",
            turned.len(),
            turned.join("\n")
        );
    }

    /// **Review: an arc about a centre whose end is switched to the start
    /// is no worse than main's**, which placed the centre again.
    #[test]
    fn review_an_arcs_end_switched_to_the_start_still_builds() {
        use pncad::geom_core::ArcSweep;
        use pncad::profile::ArcData;
        let tol = Tol::witness();
        let before = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.02, 0.0)];
        let (mut bad, mut tried) = (Vec::new(), 0);
        for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
            let spec = |target| {
                Step::ArcTo(ArcData::Center {
                    c: Point2::new(0.01, 0.0),
                    winding,
                    target,
                })
            };
            // A quarter turn from (20, 0) to (10, 10), about (10, 0).
            let was = spec(Target::Point(Point2::new(0.01, 0.01)));
            let mut with = before.to_vec();
            with.push(was);
            if review_stands(&with) != 0 {
                eprintln!("{winding:?}: not a premise");
                continue;
            }
            tried += 1;
            let now = sketch::replaced(
                sketch::Was::plain(&was),
                (&spec(Target::Start), sketch::ReadAs::Loops),
                (&before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            )
            .expect("the form moved");
            with.pop();
            with.push(now);
            if review_stands(&with) != 0 {
                bad.push(format!("{now:?}"));
            }
        }
        assert!(tried > 0, "premise");
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// **Review: no arc form change is refused where placing the new form
    /// afresh, as main did, builds**: a kept number costs no loop.
    #[test]
    fn review_no_form_change_is_refused_where_a_fresh_placing_builds() {
        use pncad::geom_core::ArcSweep;
        use pncad::profile::{ArcData, ArcMode, TargetKind};
        let tol = Tol::witness();
        let before = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.02, 0.0)];
        let end = Target::Point(Point2::new(0.016, 0.012));
        let (mut bad, mut tried) = (Vec::new(), 0);
        let centre = Point2::new(0.012, 0.004);
        for spec in [
            ArcData::Center {
                c: centre,
                winding: ArcSweep::Ccw,
                target: end,
            },
            ArcData::Bulge {
                target: end,
                b: 0.4,
            },
            ArcData::Via {
                q: Point2::new(0.021, 0.006),
                target: end,
            },
        ] {
            let was = Step::ArcTo(spec);
            let stands = |step| review_stands(&[&before[..], &[step]].concat());
            assert_eq!(stands(was), 0, "premise: {spec:?}");
            for mode in [
                ArcMode::Center,
                ArcMode::Bulge,
                ArcMode::Via,
                ArcMode::Radius,
            ] {
                for kind in [TargetKind::Point, TargetKind::Start] {
                    let mut to = if mode == spec.mode() {
                        spec
                    } else {
                        sketch::fresh_arc(mode)
                    };
                    if let Some(at) = to.target_mut()
                        && at.kind() != kind
                    {
                        *at = sketch::fresh_target(kind);
                    }
                    let to = Step::ArcTo(to);
                    let around = (&before[..], &[][..]);
                    let Some(now) = sketch::replaced(
                        sketch::Was::plain(&was),
                        (&to, sketch::ReadAs::Loops),
                        around,
                        None,
                        Notation::DEFAULT,
                        tol,
                    ) else {
                        continue;
                    };
                    let main = sketch::placed(
                        (to, sketch::ReadAs::Loops),
                        None,
                        around,
                        None,
                        Notation::DEFAULT,
                        tol,
                    );
                    tried += 1;
                    if stands(main) == 0 && stands(now) != 0 {
                        bad.push(format!("{spec:?}; now {now:?}; a fresh one {main:?}"));
                    }
                }
            }
        }
        assert!(tried > 5, "premise: {tried}");
        assert!(
            bad.is_empty(),
            "{} of {tried}:\n{}",
            bad.len(),
            bad.join("\n")
        );
    }

    /// [`super::step_rows_ui`] over steps at plain numbers, its fields
    /// written back in place.
    fn path_steps_ui(
        ui: &mut eframe::egui::Ui,
        salt: &str,
        tol: pncad::geom_core::Tol,
        args: &mut dyn crate::widgets::ArgDoors,
        steps: &mut [pncad::profile::Step<f64>],
    ) -> Option<crate::drafts::RowEdit> {
        let mut rows: Vec<super::StepRow> =
            steps.iter().copied().map(super::StepRow::Step).collect();
        let edit = super::step_rows_ui(
            ui,
            (salt, eframe::egui::Id::new(salt), None),
            (tol, super::WholeBuilds::All),
            args,
            &mut rows,
            &mut super::RowsFocus::default(),
        );
        for (step, row) in steps.iter_mut().zip(rows) {
            if let super::StepRow::Step(drawn) = row {
                *step = drawn;
            }
        }
        edit
    }

    use eframe::egui;
    use pncad::document::{Doc, Node, ProfileProgram};
    use pncad::geom_core::{Point2, Tol};
    use pncad::profile::{
        ArcData, DirectedTarget, Direction, PathErrorKind, SketchPlane, Step, Target, TipState,
        Verb,
    };

    use super::preview_verdict;
    use crate::app::GLYPH_HANDLE;
    use crate::drafts::Drafts;
    use crate::pane::headless::{
        Landed, Voices, find, find_opening, landed_voiced, painted_while_hovering,
        painted_while_hovering_opened, painted_while_hovering_opened_nth,
    };
    use crate::props::Notation;
    use crate::sketch::{self, LoopEnd, PreviewError, PreviewHold, ProfilePreview};
    use crate::test_support::{self, inserted, len, line_to, try_inserted, two_legs};
    use crate::theme::Theme;

    /// **Drawing the editor never rewrites a document value.** A
    /// committed `circle_split` above the editor's count cap (the
    /// document admits any count) is loaded into the edit door and
    /// DRAWN once, untouched: its count is the committed one, and
    /// nothing reads as moved.
    #[test]
    fn drawing_a_split_circle_above_the_cap_leaves_it_alone() {
        use crate::forms::MAX_CIRCLE_SPLIT;
        let doc = Doc::empty_derived("probe", Tol::witness());
        let n = MAX_CIRCLE_SPLIT + 1;
        // **The figure's scale is the run's ε times a constant, and
        // that is forced.** A circle split n ways is conditioned
        // purely relatively: the validator reads the sagitta
        // s = r·(1 − cos(π/n)) to call each piece an arc rather than a
        // chord, and reads the carrier-identity margin — nought in the
        // reals, in floating point the residue of rebuilding each
        // arc's centre from a chord of length 2r·sin(π/n) — to call two
        // pieces one circle. Both are proportional to r and both are
        // read against the band (ε, K·ε), so the radii that never
        // escalate are an interval in ε, and both its walls are walls
        // in r/ε:
        //
        //   r > K·ε/(1 − cos(π/n)) — closed form; at n = 1025, K = 10
        //     that is 2.129e6·ε. Below it the sagitta is in band;
        //     below ε it reads as a chord, and the chord ladder
        //     escalates instead (the ladder paragraph below).
        //   r < ~1.5e12·ε at n = 1025 — MEASURED, not closed form:
        //     the f64 identity residue reaches ε there and "same
        //     carrier" stops being decidable. **This wall carries n
        //     even though its spelling does not**, and it falls as
        //     ~1/n: measured at ε = 1e-9, centre origin, n = 256 →
        //     1.08e13·ε, 512 → 5.07e12, 1024 → 2.57e12, 2048 →
        //     1.24e12, 4096 → 6.17e11, with odd counts paying about
        //     another 1.7× (n = 1025 reads 1.49e12, not 2.6e12).
        //     Raising MAX_CIRCLE_SPLIT moves BOTH walls — the lower
        //     up as n², this one down as 1/n.
        //
        // **No constant radius sits in that window, and only just
        // not.** At its narrowest it is 5.84 decades wide at n = 1025
        // (2.129e6·ε to 1.467e12·ε, the lowest upper wall measured
        // over ε ∈ [1e-13, 1e-5]); a constant across the gated
        // ε = 1e-6 … 1e-12 needs 6.00. ε = 1e-6 wants r > 2.129 m and ε = 1e-12 wants
        // r < 1.467 m: disjoint by a factor of 1.45. The miss hangs
        // entirely on the SOFTER wall — the lower one is exact and
        // ε-independent (measured = closed form to five digits at five
        // ε), the upper is an empirical residue that moves a few per
        // cent with ε and 1.7× with the parity of n. Had it come out
        // at 3.2e12·ε instead, a constant radius would have worked.
        //
        // **1e8 is chosen for the model envelope, not for numeric
        // symmetry**, and the trade is worth naming. The window's
        // geometric centre is 1.77e9, which stands ~700× clear of both
        // walls but makes this fixture a 1.5 km circle at ε = 1e-6 and
        // a 15 km one at the 1e-5 the sweep reaches — outside D4 ¶1's
        // ratified micron-to-kilometre coverage. 1e8·ε holds the
        // figure inside that envelope at every ε the suite runs at —
        // 1 km at 1e-5, the envelope's very top, down to 10 µm at
        // 1e-13, and 0.1 m at the default — and it
        // spends margin on the EXACT wall — 47× clear — to buy ~1.5e4×
        // on the empirical one, which is the wall the paragraph above
        // rests on. An ε-scaled fixture literal of this MAGNITUDE is
        // ordinary house style — `crates/sweep/tests` spells figure
        // scales `1.0e9 * eps` and `1.0e12 * eps` — but in those the
        // multiplier is the figure's size in metres at the default ε
        // and reads off the line, and in the small multiples (0.5,
        // 3.0, 100.0) the multiplier IS the margin. Here it is a
        // window placement, which reads off nothing, and that is why
        // the derivation above it is this long.
        //
        // **The chord ladder closes the "pick another rung" escape,
        // for any regular polygon and not just this one.** Where the
        // sagitta falls below ε the pieces read as chords, and the
        // `profile::Gate::ChordSide` ladder over the polygon's own vertices is
        // dⱼ = r(cos(π/n) − cos((2j+1)π/n)): it starts at d₁ = 8s
        // (exactly 8 in the small-angle limit, 7.99994 at n = 1025),
        // climbs with consecutive ratio (j + 2)/j ≤ 3, and tops out
        // near 2r. A bottom under the band and a top over it therefore
        // force some rung INTO (ε, K·ε), because no ≤3× step clears a
        // factor-K window. Two of those inequalities are facts about
        // the ratified K = 10 (`docs/DESIGN.md`, #89) and not about the structure —
        // `CAD_AMBIGUITY_K` sets any K above
        // `geom_core::tolerance::K_FLOOR`, and at K ≤ 8 the
        // "nearest rung is 8s, still under K·ε" step fails outright
        // while at K ≤ 3 the ladder can step over the band. Below
        // r ≈ 1.6e3·ε the chord 2r·sin(π/n) is itself in band or under
        // ε and `profile::Gate::VertexSeparation` answers before the ladder does.
        //
        // **What guards this.** The claim the literal makes — that the
        // radius clears both walls — is guarded by the row itself: a
        // multiplier under the lower wall or over the upper one reds
        // this test at every ε it runs. Nothing computes with the
        // clearance FIGURES above, and no register re-measures them;
        // they are unguardable in that narrow sense and that is the
        // whole of the debt. One consequence to carry: this is the
        // viewer's only ε-relative fixture literal, so it is invisible
        // to the instrument that catches an absolutely-scaled fixture
        // drifting towards a wall — running the population at
        // neighbouring ε — and its own expect is what catches it
        // instead.
        let radius = 1e8 * Tol::witness().get().eps;
        let loops = vec![
            sketch::path_program(
                &[Step::CircleSplit {
                    centre: Point2::origin(),
                    radius,
                    n,
                    phase: 0.0,
                }],
                Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("finite")
            .into(),
        ];
        let node = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        let (doc, profile) = try_inserted(&doc, node, Tol::witness())
            .expect("the document admits a split circle above the editor's cap");
        let mut drafts = Drafts::default();
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        assert!(!edit.differs_from_base(), "fresh load");
        let mut steps = vec![edit.step_at(&doc, (0, 0))];
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let row = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
            assert!(row.is_none(), "nothing was clicked");
        });
        output.textures_delta.clear();
        edit.set_step(&doc, (0, 0), steps[0]);
        let held_n = match edit.step_at(&doc, (0, 0)) {
            Step::CircleSplit { n, .. } => n,
            _ => panic!("a split circle"),
        };
        assert_eq!(held_n, n, "drawing the editor rewrote the count");
        assert!(!edit.differs_from_base(), "drawing alone moved the draft");
    }

    /// A row's step as a person writing a chain first picks it: `start`
    /// to open it, `line_to` after.
    fn fresh_row(at: usize) -> Step<f64> {
        sketch::fresh_step(if at == 0 { Verb::Start } else { Verb::LineTo })
    }

    /// What a pointer resting on `target` reads once the `nth` row's
    /// handle has opened its menu, over a list of `rows` fresh steps.
    fn hovering_in_menu(rows: usize, nth: usize, target: &str) -> String {
        let mut steps: Vec<Step<f64>> = (0..rows).map(fresh_row).collect();
        painted_while_hovering_opened_nth((GLYPH_HANDLE, nth), target, 0, |ui| {
            let _hovered_only = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
        })
    }

    /// **No place in a path is said to be a loop's**, and each place in a
    /// profile still is.
    #[test]
    fn a_place_in_a_path_names_no_loop() {
        for place in [
            super::Place::Step(0, 2),
            super::Place::Loop(0),
            super::Place::Loops,
        ] {
            let path = place.said(sketch::ReadAs::Path);
            assert!(!path.contains("loop"), "{path}");
            let profile = place.said(sketch::ReadAs::Loops);
            assert!(profile.contains("loop"), "{profile}");
        }
    }

    /// What a pointer resting on the choice `target` reads once the
    /// combo showing `opener` is open, over a list of `steps`.
    fn hovering_a_choice(mut steps: Vec<Step<f64>>, opener: &str, target: &str) -> String {
        painted_while_hovering_opened(opener, target, 0, |ui| {
            let _hovered_only = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
        })
    }

    /// Whether `painted` carries each line of `verb`'s hover.
    fn says_its_hover(painted: &str, verb: Verb, what: &str) {
        for line in sketch::verb_hover(verb, sketch::ReadAs::Loops).lines() {
            assert!(
                painted.lines().any(|painted| painted == line),
                "{what} does not say {line:?}: {painted}"
            );
        }
    }

    /// **A row's verb says what it does and what it follows on hover**
    /// — the closed combo showing the row's verb, a choice its open
    /// list offers, and a row shown as written, each read
    /// [`sketch::verb_hover`]'s two lines.
    #[test]
    fn a_verb_says_what_it_does_and_what_it_follows_on_hover() {
        let mut steps = vec![fresh_row(0)];
        let closed = painted_while_hovering("start at", 0, |ui| {
            let _hovered_only = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
        });
        says_its_hover(&closed, Verb::Start, "the closed combo");
        let offered = hovering_a_choice(vec![fresh_row(0)], "start at", "head at angle");
        says_its_hover(&offered, Verb::Angle, "an offered choice");
        let mut rows = vec![
            super::StepRow::Step(fresh_row(0)),
            super::StepRow::Written(" as written".to_owned(), Some(Verb::LineTo)),
        ];
        let written = painted_while_hovering("line to as written", 0, |ui| {
            let _hovered_only = super::step_rows_ui(
                ui,
                ("probe", egui::Id::new("probe"), None),
                (Tol::witness(), super::WholeBuilds::All),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut rows,
                &mut super::RowsFocus::default(),
            );
        });
        says_its_hover(&written, Verb::LineTo, "a row shown as written");
    }

    /// **The verb menu lists every verb by its phrase, its sentence
    /// beside it** — opened on a lone `start at` row, every verb of
    /// `sketch::offered_verbs` is offered (greyed or live) under
    /// [`Verb::phrase`], and its [`Verb::meaning`] is painted with
    /// it (cut to the row with `…`, whole on hover), so a person
    /// choosing reads what each does without hovering.
    #[test]
    fn the_verb_menu_says_each_verbs_phrase_and_sentence() {
        let mut steps = vec![fresh_row(0)];
        let opened = crate::pane::headless::painted_after_clicking_in(&[("start at", 0)], |ui| {
            let _clicked_only = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
        });
        for &verb in sketch::offered_verbs() {
            let phrase = verb.phrase();
            assert!(
                opened.lines().any(|line| line == phrase),
                "{verb:?}: the menu does not say {phrase:?}: {opened}"
            );
            let meaning = verb.meaning();
            assert!(
                opened.lines().any(|line| line == meaning
                    || line
                        .strip_suffix('…')
                        .is_some_and(|cut| cut.len() > 20 && meaning.starts_with(cut))),
                "{verb:?}: the menu does not say {meaning:?}: {opened}"
            );
        }
    }

    /// **Both pickers grey a refused choice with the one sentence** —
    /// the verb combo, at a lone row whose tip is the entry, and an arc
    /// spec's mode picker, at an `arc_to` off a plain point. Each is
    /// the text [`sketch::not_here`] composes, word for word.
    #[test]
    fn both_pickers_say_a_refused_choice_is_refused_in_one_sentence() {
        let verb = hovering_a_choice(vec![fresh_row(0)], "start at", "line to");
        let said = "\"line to\" cannot be written here, as the first step";
        assert_eq!(
            sketch::not_here(Verb::LineTo.phrase(), TipState::Entry),
            said
        );
        assert!(verb.lines().any(|line| line == said), "verb combo: {verb}");
        says_its_hover(&verb, Verb::LineTo, "refused choice");

        let arc = sketch::fresh_step_at(Verb::ArcTo, Some(TipState::PlainPoint));
        assert!(
            matches!(arc, Step::ArcTo(pncad::profile::ArcData::Bulge { .. })),
            "the arc lands in bulge, so its mode combo reads `bulge`: {arc:?}"
        );
        let mode = hovering_a_choice(vec![fresh_row(0), arc], "bulge", "radius");
        let said = "\"radius\" cannot be written here, at a point no side arrives at";
        assert!(mode.lines().any(|line| line == said), "mode picker: {mode}");
    }

    /// **A row's menu stops a move the list cannot take and says why**:
    /// past an end (a lone row is both), and a move the lattice would
    /// refuse, in its sentence for the first step that would refuse —
    /// `start at` moved after a `line to`, or a `line to` before it. A
    /// move between two `line to`s is live and says nothing.
    #[test]
    fn a_rows_menu_says_why_a_move_is_stopped() {
        let refused = "there, step 0 would refuse: \"line to\" cannot be written here";
        for (rows, nth, target, why) in [
            (1, 0, super::MOVE_EARLIER, super::STEP_IS_FIRST),
            (1, 0, super::MOVE_LATER, super::STEP_IS_LAST),
            (3, 0, super::MOVE_LATER, refused),
            (3, 1, super::MOVE_EARLIER, refused),
        ] {
            let hovered = hovering_in_menu(rows, nth, target);
            assert!(
                hovered.lines().any(|line| line.starts_with(why)),
                "{rows} rows, row {nth}, {target}: {hovered}"
            );
        }
        for (nth, target) in [(1, super::MOVE_LATER), (2, super::MOVE_EARLIER)] {
            let hovered = hovering_in_menu(3, nth, target);
            for why in [super::STEP_IS_FIRST, super::STEP_IS_LAST, "there, step"] {
                assert!(
                    !hovered.lines().any(|line| line.starts_with(why)),
                    "row {nth}'s live {target} carried a reason: {hovered}"
                );
            }
        }
    }

    /// **Each row's menu acts on its own row**: on four rows, the third
    /// row's insert, remove and moves answer edits at row 2.
    #[test]
    fn a_rows_menu_acts_on_its_own_row() {
        use crate::drafts::RowEdit;
        for (target, want) in [
            (super::INSERT_AFTER, RowEdit::Blank(3)),
            (super::REMOVE_STEP, RowEdit::Remove(2)),
            (super::MOVE_EARLIER, RowEdit::Move(2, 1)),
            (super::MOVE_LATER, RowEdit::Move(2, 3)),
        ] {
            let mut steps: Vec<Step<f64>> = (0..4).map(fresh_row).collect();
            let mut edits = Vec::new();
            let _ = crate::pane::headless::painted_after_clicking_in(
                &[(GLYPH_HANDLE, 2), (target, 0)],
                |ui| {
                    edits.extend(path_steps_ui(
                        ui,
                        "probe",
                        Tol::witness(),
                        &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                        &mut steps,
                    ));
                },
            );
            assert_eq!(
                format!("{edits:?}"),
                format!("{:?}", [want]),
                "{target} on row 2"
            );
        }
    }

    /// **A blank row leaves the move check on**: over `start at, line
    /// to, ·, line to`, "Move earlier" on the first `line to`, which would put
    /// it in front of `start at`, is greyed and answers nothing.
    #[test]
    fn a_mixed_list_still_greys_a_move_the_lattice_refuses() {
        let mut rows = vec![
            super::StepRow::Step(fresh_row(0)),
            super::StepRow::Step(fresh_row(1)),
            super::StepRow::Blank,
            super::StepRow::Step(fresh_row(3)),
        ];
        let mut edits = Vec::new();
        let _ = crate::pane::headless::painted_after_clicking_in(
            &[(GLYPH_HANDLE, 1), (super::MOVE_EARLIER, 0)],
            |ui| {
                edits.extend(super::step_rows_ui(
                    ui,
                    ("probe", egui::Id::new("probe"), None),
                    (Tol::witness(), super::WholeBuilds::All),
                    &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                    &mut rows,
                    &mut super::RowsFocus::default(),
                ));
            },
        );
        assert!(
            edits.is_empty(),
            "a move the lattice refuses was answered: {edits:?}"
        );
    }

    /// **A move toward the repair is offered on a list already refused**:
    /// over `line to, line to, start at, to(Start)`, step 0 refuses at the
    /// entry, and "Move earlier" on `start at` builds no fewer steps, so it is
    /// live: the menu alone can walk `start at` to the front.
    #[test]
    fn a_move_on_an_already_refused_list_is_not_greyed_for_the_old_refusal() {
        let mut steps: Vec<Step<f64>> = vec![
            fresh_row(1),
            fresh_row(2),
            fresh_row(0),
            Step::LineTo(Target::Start),
        ];
        let hovered =
            painted_while_hovering_opened_nth((GLYPH_HANDLE, 2), super::MOVE_EARLIER, 0, |ui| {
                let _hovered_only = path_steps_ui(
                    ui,
                    "probe",
                    Tol::witness(),
                    &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                    &mut steps,
                );
            });
        assert!(
            !hovered.lines().any(|line| line.starts_with("there, step")),
            "greyed for a refusal the list already had: {hovered}"
        );
    }

    /// Three sides of a rounded square, each a point, an angle and a fillet
    /// (the form the lattice takes a fillet in), then a fourth fillet
    /// straight after the third: `fillet` at `Open`, which the lattice
    /// refuses, at step 9.
    fn filleted_chain() -> Vec<Step<f64>> {
        use core::f64::consts::{FRAC_PI_2, PI};
        let mut steps = crate::test_support::filleted_sides(
            0.006,
            &[(0.03, 0.0, 0.0), (0.06, 0.02, FRAC_PI_2), (0.03, 0.04, PI)],
        );
        steps.push(Step::Fillet { radius: 0.006 });
        steps
    }

    /// **A drag that breaks an earlier step is refused even where the
    /// list already has a refusal of that kind**: row 5's fillet dragged onto
    /// row 3 stands straight after row 2's, so step 3 is refused
    /// (`fillet` at `Open`) while step 9's old refusal stays where it
    /// was. The move adds a refusal that shares only its (verb, tip
    /// state) pair with the one the list had; the check judges where
    /// the list first breaks, so it greys the move.
    #[test]
    fn a_move_adding_a_refusal_of_the_same_kind_is_refused() {
        let mut steps = filleted_chain();
        let mut edits = Vec::new();
        crate::pane::headless::dragged_between((GLYPH_HANDLE, 5), (GLYPH_HANDLE, 3), |ui| {
            edits.extend(path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            ));
        });
        assert!(
            edits.is_empty(),
            "a drop adding a second `fillet at Open` refusal moved: {edits:?}"
        );
    }

    /// **A repair is offered though the list refuses further on**: row
    /// 1's fillet stands before its side's `angle` (`fillet` at a plain point,
    /// refused at step 1), and the chain ends on two fillets (a
    /// refusal at `Open` the replay never reaches, since it stops at
    /// step 1). Moving the `angle` earlier is the repair of step 1; the
    /// moved list's first refusal is the trailing one this list
    /// already has, so the move should stay live.
    #[test]
    fn a_repair_is_not_greyed_for_a_refusal_the_list_already_had() {
        let mut steps = filleted_chain();
        steps.swap(1, 2);
        let hovered =
            painted_while_hovering_opened_nth((GLYPH_HANDLE, 2), super::MOVE_EARLIER, 0, |ui| {
                let _hovered_only = path_steps_ui(
                    ui,
                    "probe",
                    Tol::witness(),
                    &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                    &mut steps,
                );
            });
        assert!(
            !hovered.lines().any(|line| line.starts_with("there, step")),
            "the repair is greyed for a refusal the list already had: {hovered}"
        );
    }

    /// **A row showing only a marker still offers its doors**: a fillet
    /// whose radius has no reading in millimetres draws the no-reading marker,
    /// not a field, and the handle's menu still asks the row's doors, among
    /// them the unit door that is the marker's repair; a drawn field's row
    /// asks them too.
    #[test]
    fn a_row_showing_only_a_marker_still_offers_its_doors() {
        let mm = Notation {
            length: pncad::quantity::MM,
            angle: pncad::quantity::DEG,
        };
        let asked = |radius: f64| {
            let mut steps = vec![
                Step::Start(Point2::new(0.0, 0.0)),
                line_to(0.04, 0.0),
                Step::Tangent,
                Step::Fillet { radius },
            ];
            crate::pane::headless::painted_after_clicking_in(&[(GLYPH_HANDLE, 3)], |ui| {
                let _ = path_steps_ui(
                    ui,
                    "probe",
                    Tol::witness(),
                    &mut crate::widgets::WrittenIn(mm),
                    &mut steps,
                );
            })
            .contains(super::NO_DOORS)
        };
        assert!(asked(0.002), "control: a drawn field's row asks its doors");
        assert!(
            asked(1.0e308),
            "a row whose only number is the no-reading marker asks no doors"
        );
    }

    /// **A row's handle dragged onto another row moves its step there**:
    /// on four rows, row 1's handle dropped on row 3 answers
    /// `Move(1, 3)`; and `start at`'s, dropped where the lattice refuses
    /// it, moves nothing.
    #[test]
    fn a_handle_dragged_onto_a_row_moves_its_step_there() {
        let mut steps: Vec<Step<f64>> = (0..4).map(fresh_row).collect();
        let mut edits = Vec::new();
        crate::pane::headless::dragged_between((GLYPH_HANDLE, 1), (GLYPH_HANDLE, 3), |ui| {
            edits.extend(path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            ));
        });
        assert_eq!(
            format!("{edits:?}"),
            format!("{:?}", [crate::drafts::RowEdit::Move(1, 3)])
        );
        let mut steps: Vec<Step<f64>> = (0..4).map(fresh_row).collect();
        let mut edits = Vec::new();
        crate::pane::headless::dragged_between((GLYPH_HANDLE, 0), (GLYPH_HANDLE, 2), |ui| {
            edits.extend(path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            ));
        });
        assert!(edits.is_empty(), "a refused drop moves nothing: {edits:?}");
    }

    /// A chord fine enough that nothing here is short of points.
    const CHORD: f64 = 1.0e-4;

    /// What [`preview_verdict`] painted for `preview`.
    fn drawn(preview: &Result<ProfilePreview, PreviewError>) -> (Vec<Landed>, Voices) {
        landed_voiced(&Theme::DEFAULT, |ui, theme| {
            let notation = crate::props::Notation::DEFAULT;
            preview_verdict(ui, (*theme, notation), preview);
        })
    }

    /// The editor's own preview of `loops`.
    fn previewed(loops: &[Vec<Step<f64>>]) -> Result<ProfilePreview, PreviewError> {
        sketch::preview(SketchPlane::xy(), loops, Tol::witness(), CHORD)
    }

    /// The editor's own preview of one path loop.
    fn path(steps: Vec<Step<f64>>) -> Result<ProfilePreview, PreviewError> {
        previewed(&[steps])
    }

    fn start(x: f64, y: f64) -> Step<f64> {
        Step::Start(Point2::new(x, y))
    }

    /// **A chain being written is quiet, drawn or not.** The drawn
    /// open chain and the one-point chain that ended before anything
    /// could be drawn are one state, so they are one voice — and both
    /// hold the commit.
    #[test]
    fn an_unfinished_chain_is_quiet_and_holds_the_commit() {
        let open = path(two_legs(0.0, 0.0));
        assert!(
            matches!(&open, Ok(drawn) if drawn.has_unfinished_chain()),
            "a fixture that draws an open chain: {open:?}"
        );
        let (painted, voices) = drawn(&open);
        assert_eq!(
            find_opening(&painted, "loop 0 is not closed").ink,
            Some(voices.weak)
        );

        let ended = path(vec![start(0.0, 0.0)]);
        let Err(error) = &ended else {
            panic!("a one-point chain does not replay: {ended:?}")
        };
        assert!(
            matches!(error, PreviewError::Transition { verb: None, .. }),
            "{error}"
        );
        let (painted, voices) = drawn(&ended);
        // The picture is empty, and the sentence says why.
        for said in [error.to_string(), super::NOTHING_DRAWN_YET.to_owned()] {
            assert_eq!(find(&painted, &said).ink, Some(voices.weak));
        }
    }

    /// **A refusal that blames a written step is loud**: an ill-typed
    /// verb, and a leg whose geometry refused.
    #[test]
    fn a_refusal_of_a_written_step_is_loud() {
        let ill_typed = path(vec![start(0.0, 0.0), Step::Tangent]);
        assert!(
            matches!(
                &ill_typed,
                Err(PreviewError::Transition {
                    verb: Some(Verb::Tangent),
                    ..
                })
            ),
            "{ill_typed:?}"
        );
        let geometry = Err(PreviewError::Geometry {
            loop_: 0,
            step: 1,
            kind: PathErrorKind::JunctionTurnWithinTolerance,
            read: super::ReadAs::Loops,
            rendered: "the leg has no answer".into(),
        });
        for refused in [ill_typed, geometry] {
            let Err(error) = &refused else {
                panic!("both fixtures are refusals: {refused:?}")
            };
            let (painted, voices) = drawn(&refused);
            assert_eq!(
                find(&painted, &error.to_string()).ink,
                Some(voices.actionable),
                "{error}"
            );
        }
    }

    /// **A refused step's loop draws, and the editor says the refusal
    /// loud.** The `arc_fillet_arc` the editor hands an author who picks
    /// it after two legs is refused on arrival; what is said under the
    /// step list is that refusal in the actionable voice, holding the
    /// commit — never the unfinished chain's quiet sentence, though the
    /// loop drawn does not close.
    ///
    /// Red if `ProfilePreview::hold` asks the unfinished chain before
    /// the refusal, or if the refusal's hold takes the advisory tone.
    #[test]
    fn a_refused_step_draws_and_is_said_loud() {
        let mut steps = two_legs(0.0, 0.0);
        let state = sketch::tip_state_at(&steps, steps.len(), Tol::witness());
        steps.push(sketch::fresh_step_at(Verb::ArcFilletArc, state));
        steps.push(Step::LineTo(Target::Start));
        let cut = path(steps);
        let Ok(cut_short) = &cut else {
            panic!("the steps before the refused one draw: {cut:?}")
        };
        let refused = cut_short.loops[0]
            .as_ref()
            .expect("drawn")
            .end
            .refusal()
            .expect("the loop carries its refusal");
        let (painted, voices) = drawn(&cut);
        assert_eq!(
            find(&painted, &refused.to_string()).ink,
            Some(voices.actionable),
            "{refused}"
        );
        assert!(
            !painted
                .iter()
                .any(|landed| landed.text.starts_with("loop 0 is not closed")),
            "{:?}",
            painted.iter().map(|l| &l.text).collect::<Vec<_>>()
        );
    }

    /// **A chain with an unclosable tip draws the legs before it, and
    /// the editor says that tip's own sentence, quietly** — at every
    /// state no straight close is aimed from
    /// ([`test_support::tips_no_close_is_aimed_from`]). What is painted under the step list is the end-of-program refusal at
    /// the tip, in the weak voice; never a close the tip cannot take.
    ///
    /// A tip whose side is written draws that side too, to its anchor.
    ///
    /// Red if the preview draws nothing for such a tip, if a written side
    /// is left out or runs past its anchor, if it drops the tip's refusal,
    /// or if that refusal is said loud.
    #[test]
    fn an_unclosable_tip_draws_its_legs_and_says_its_own_sentence_quietly() {
        let census = test_support::tips_no_close_is_aimed_from();
        for state in [
            TipState::RadiusArrival,
            TipState::DirectedPlain,
            TipState::DirectedIncoming,
        ] {
            assert!(
                census.contains(&state),
                "the census has {state:?}: {census:?}"
            );
        }
        let legs = two_legs(0.0, 0.0);
        let Ok(open) = path(legs.clone()) else {
            panic!("the legs alone draw")
        };
        for state in census {
            let Some(way_in) = ::profile::test_support::way_in(state) else {
                assert_eq!(state, TipState::Entry, "only the entry has no way in");
                continue;
            };
            let steps = [legs.clone(), way_in].concat();
            let steps_len = steps.len();
            // The one such tip whose side is settled: a fillet, then the
            // next side's anchor and heading. It draws that far.
            let anchor = match (state, steps[steps_len - 2]) {
                (TipState::DirectedPlain, Step::At(anchor)) => Some(anchor.to_array()),
                (TipState::DirectedPlain, other) => {
                    panic!("the way in binds its side at an anchor: {other:?}")
                }
                _ => None,
            };
            let unclosable = PreviewError::Transition {
                loop_: 0,
                step: steps.len(),
                state,
                verb: None,
                after: steps.last().map(Step::verb),
                read: super::ReadAs::Loops,
            };
            let preview = path(steps);
            let Ok(prefix) = &preview else {
                panic!("{state:?}: the legs before the tip draw: {preview:?}")
            };
            let (points, legs_alone) = (
                &prefix.loops[0].as_ref().expect("drawn").points,
                &open.loops[0].as_ref().expect("drawn").points,
            );
            match anchor {
                None => assert_eq!(points, legs_alone, "{state:?}: the legs, and only those"),
                Some(anchor) => {
                    assert!(points.starts_with(legs_alone), "{state:?}: {points:?}");
                    let end = points.last().expect("it draws");
                    assert!(
                        (end[0] - anchor[0]).hypot(end[1] - anchor[1]) < 1e-9,
                        "{state:?}: the written side ends at its anchor {anchor:?}: {end:?}"
                    );
                }
            }
            let LoopEnd::Unfinished(Some(cut)) = &prefix.loops[0].as_ref().expect("drawn").end
            else {
                panic!(
                    "{state:?}: cut at its tip: {:?}",
                    prefix.loops[0].as_ref().expect("drawn").end
                )
            };
            assert!(!cut.closes, "{state:?}");
            // The refusal is the end-of-program transition at the tip,
            // field by field (a `PreviewError` has no equality: it can
            // keep a sentence).
            assert!(
                matches!(
                    cut.refusal,
                    PreviewError::Transition { loop_: 0, step, state: at, verb: None, .. }
                        if step == steps_len && at == state
                ),
                "{state:?}: {:?}",
                cut.refusal
            );
            let (painted, voices) = drawn(&preview);
            assert_eq!(
                find(&painted, &unclosable.to_string()).ink,
                Some(voices.weak),
                "{state:?}"
            );
            assert!(
                matches!(prefix.hold(), Some(PreviewHold::Unfinished(_))),
                "{state:?}: {:?}",
                prefix.hold()
            );
        }
    }

    /// **A chain no straight close could finish says only that it is not
    /// closed, quietly** — at every shape of such a close
    /// ([`test_support::geometry_refused_closes`]). Nobody has written
    /// the close, so nothing is said about it.
    ///
    /// Red if the pane blames a close or a step nobody wrote, or says
    /// the sentence loud.
    #[test]
    fn a_chain_no_close_could_finish_says_only_that_it_is_not_closed() {
        for fixture in test_support::geometry_refused_closes() {
            let preview = path(fixture.steps.clone());
            let Ok(drawn_legs) = &preview else {
                panic!("{:?}: the legs written draw: {preview:?}", fixture.steps)
            };
            let hold = drawn_legs.hold().expect("it holds the commit");
            assert_eq!(hold.not_closed(), Some(0), "{:?}", fixture.steps);
            let (painted, voices) = drawn(&preview);
            assert_eq!(
                find(&painted, &hold.to_string()).ink,
                Some(voices.weak),
                "{:?}",
                fixture.steps
            );
        }
    }

    /// **The loops drawn beside a loop of the face are previewed**, and
    /// the face's own is said to be read off the body until a run has
    /// drawn it. Two circles apart, which no face's outline need refuse,
    /// are not refused; two that cross are, by their written places.
    #[test]
    fn loops_beside_a_loop_of_the_face_are_previewed() {
        use crate::sketch::{LoopShape, PreviewLoop, ReadAs};
        let circle = |x: f64| {
            let centre = Point2::new(x, 0.0);
            LoopShape::Steps(vec![Step::Circle {
                centre,
                radius: 0.01,
            }])
        };
        // Any step: what a run drew is given here.
        let (session, node) = square_session();
        let Some(Node::Profile(program)) = session.committed_doc().node(node) else {
            panic!("a profile")
        };
        let step = program.ids[0][0];
        let beside = |face: Option<PreviewLoop>, apart: f64| {
            let of = (SketchPlane::xy(), ReadAs::Loops);
            let loops = [LoopShape::OfFace(Some(step)), circle(0.0), circle(apart)];
            let as_run = |at| face.clone().filter(|_| at == step);
            sketch::drawn_beside_face_loops(of, &loops, as_run, (Tol::witness(), CHORD)).0
        };
        let unread = beside(None, 0.05);
        let drawn_loops = &unread.as_ref().expect("the circles draw").loops;
        let undrawn: Vec<bool> = drawn_loops.iter().map(Option::is_none).collect();
        assert_eq!(undrawn, [true, false, false]);
        let (painted, voices) = drawn(&unread);
        let said = format!(
            "2 loop(s), drawn in the viewport; loop 0 {}",
            super::FACE_UNDRAWN
        );
        assert_eq!(find(&painted, &said).ink, Some(voices.weak));

        let square = vec![[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]];
        let outline = PreviewLoop::unmapped(square.clone(), vec![0, 1, 2, 3], LoopEnd::Closed);
        let read = beside(Some(outline), 0.05);
        let drawn_loops = &read.as_ref().expect("all three draw").loops;
        assert_eq!(drawn_loops[0].as_ref().expect("drawn").points, square);
        find(&drawn(&read).0, "3 loop(s), drawn in the viewport");

        let crossing = beside(None, 0.015).expect("the circles draw").invalid;
        let crossing = crossing.expect("they cross").to_string();
        assert!(
            crossing.contains("loop 1") && crossing.contains("loop 2"),
            "{crossing}"
        );

        // A chain refused at its replay, and one refused as it lowers.
        for radius in [-0.01, f64::MAX] {
            let centre = Point2::origin();
            let wrong = LoopShape::Steps(vec![Step::Circle { centre, radius }]);
            let loops = [LoopShape::OfFace(None), circle(0.0), wrong];
            let of = (SketchPlane::xy(), ReadAs::Loops);
            let tol = (Tol::witness(), CHORD);
            let refused = sketch::drawn_beside_face_loops(of, &loops, |_| None, tol).0;
            let refused = refused.expect_err("no circle").to_string();
            assert!(refused.contains("loop 2"), "{radius}: {refused}");
        }
    }

    /// **Before any run has said where a profile on a face is drawn**, the
    /// editor says what it holds: that its loop of the face is not read yet,
    /// or, of an empty one, how a loop is added. A run that has it draws it,
    /// and neither is said.
    #[test]
    fn a_loop_of_the_face_is_said_before_any_run_draws_it() {
        use pncad::document::{
            BodyRead, CancelToken, EvalOptions, FaceLoop, OnFace, Operand, draw_on_face,
        };
        let tol = Tol::witness();
        let (session, square) = square_session();
        let solid = Node::Extrude {
            profile: square.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        };
        let (doc, solid) = inserted(session.committed_doc(), solid, tol);
        let mut session = crate::session::DocSession::inline(doc.clone(), tol);
        session.pump();
        let ev = session.evaluation().expect("landed");
        let face = pncad::select::all_faces(ev, solid).remove(0);
        let outline = super::FACE_UNDRAWN;
        for (held, said) in [
            (vec![FaceLoop::Outline.into()], outline),
            (Vec::new(), sketch::NO_LOOPS_ON_A_FACE),
        ] {
            let drawn = draw_on_face(
                &doc,
                BodyRead::plain(Operand::output(solid, 0)),
                face.clone(),
                held,
                OnFace::nearest(),
                &EvalOptions::default(),
                &CancelToken::new(),
                tol,
            )
            .expect("drawn on the face");
            let mut session = crate::session::DocSession::inline(drawn.doc, tol);
            let mut says = || {
                let (painted, _) =
                    click_door_in(&session, &mut Drafts::default(), drawn.profile, &[]);
                session.pump();
                painted
            };
            let before = says();
            assert!(before.contains(said), "{before}");
            let after = says();
            assert!(!after.contains(said), "{after}");
        }
    }

    /// **A drawn preview that does not validate is loud**, and a valid
    /// one is a quiet count that holds nothing.
    #[test]
    fn an_invalid_preview_is_loud_and_a_valid_one_is_a_quiet_count() {
        let crossing = previewed(&[
            vec![Step::Circle {
                centre: Point2::origin(),
                radius: 0.01,
            }],
            vec![Step::Circle {
                centre: Point2::new(0.015, 0.0),
                radius: 0.01,
            }],
        ]);
        assert!(
            matches!(&crossing, Ok(drawn) if drawn.invalid.is_some()),
            "{crossing:?}"
        );
        let (painted, voices) = drawn(&crossing);
        assert_eq!(
            find_opening(&painted, "does not validate: ").ink,
            Some(voices.actionable)
        );

        let square = path(vec![
            start(0.0, 0.0),
            line_to(0.01, 0.0),
            line_to(0.01, 0.01),
            Step::LineTo(Target::Start),
        ]);
        let (painted, voices) = drawn(&square);
        assert_eq!(
            find(&painted, "1 loop(s), drawn in the viewport").ink,
            Some(voices.weak)
        );

        let (painted, voices) = drawn(&previewed(&[]));
        assert_eq!(find(&painted, sketch::NO_LOOPS).ink, Some(voices.weak));
        assert!(
            !painted.iter().any(|l| l.text.contains("loop(s)")),
            "no loop count is drawn over no loops"
        );
    }

    /// **Closed loops that are wrong beside an open one are said loud**:
    /// a circle drawn twice and a chain of two legs. Red if the open
    /// chain is said over what no more steps of it mend.
    #[test]
    fn wrong_loops_beside_an_open_one_are_said_loud() {
        let circle = vec![Step::Circle {
            centre: Point2::new(0.05, 0.0),
            radius: 0.01,
        }];
        let (painted, voices) = drawn(&previewed(&[circle.clone(), circle, two_legs(0.0, 0.0)]));
        assert_eq!(
            find_opening(&painted, "does not validate: ").ink,
            Some(voices.actionable)
        );
        assert!(
            !(painted.iter()).any(|landed| landed.text.contains("is not closed")),
            "{:?}",
            painted.iter().map(|l| &l.text).collect::<Vec<_>>()
        );
    }

    // -------------------------------------------------------------- //
    // The edit door, driven through the panel
    // -------------------------------------------------------------- //

    /// A session over a 10 mm square profile authored as the path
    /// template's chain, a unit extrude of it, and a shell opening the wall
    /// step `named` draws — a payload carrier of one profile piece's
    /// name. Answers the session, the profile, the carrier and
    /// the name.
    fn named_square(
        named: usize,
    ) -> (
        crate::session::DocSession,
        pncad::document::RecipeNodeId,
        pncad::document::RecipeNodeId,
        pncad::prelude::StableName,
    ) {
        use pncad::prelude::{EntityKind, ProfileEdgeRef, RoleSeg, StableName};
        use pncad::select::PieceRole;

        let tol = Tol::witness();
        let doc = Doc::empty_derived("edit-door", tol);
        let loops = vec![
            sketch::path_program(
                &crate::test_support::square_path(),
                Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("the square lowers")
            .into(),
        ];
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let (doc, extrude) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: crate::test_support::len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let wall = StableName {
            kind: EntityKind::Face,
            node: extrude,
            path: vec![RoleSeg::Lateral(
                ProfileEdgeRef::Piece {
                    step: program.ids[0][named],
                    role: PieceRole::Leg,
                    member: Vec::new(),
                }
                .into(),
            )],
        };
        let (doc, carrier) = inserted(
            &doc,
            Node::Shell {
                thickness: crate::test_support::len(0.001),
                open: crate::test_support::flat(extrude, vec![wall.clone()]),
            },
            tol,
        );
        (
            crate::session::DocSession::inline(doc, tol),
            profile,
            carrier,
            wall,
        )
    }

    /// What the pane edits with `profile` selected and no tool open.
    fn editing(profile: pncad::document::RecipeNodeId) -> crate::tools::Edited {
        crate::tools::Edited::Selection(crate::session::Selection::Node(profile))
    }

    /// **The edit door, clicked** — the `nth` painting of `target`,
    /// over the draft `drafts` holds of `profile`, through
    /// [`super::edit_door_ui`]. Answers what the door painted once
    /// clicked and the op the click's change formed, if it formed one.
    fn click_door(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
        target: &str,
        nth: usize,
    ) -> (String, Option<crate::session::SessionOp>) {
        click_door_in(session, drafts, profile, &[(target, nth)])
    }

    /// [`click_door`] on `target` in the menu the `row`th step row's
    /// handle opens, counted over every loop's rows.
    fn click_row_menu(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
        target: &str,
        row: usize,
    ) -> (String, Option<crate::session::SessionOp>) {
        click_door_in(
            session,
            drafts,
            profile,
            &[(GLYPH_HANDLE, row), (target, 0)],
        )
    }

    /// [`click_door`] over a sequence of clicks, each found in the
    /// frame after the one before.
    fn click_door_in(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
        clicks: &[(&str, usize)],
    ) -> (String, Option<crate::session::SessionOp>) {
        let mut formed = None;
        let painted = crate::pane::headless::painted_after_clicking_in(clicks, |ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("the editor holds the profile");
            if let Some(op) = super::edit_door_ui(
                ui,
                session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                None,
                &mut super::FieldNews::default(),
            ) {
                formed = Some(op);
            }
        });
        (painted, formed)
    }

    /// **The edit door, settled** — one frame over the draft `drafts`
    /// holds of `profile` after a change made to it directly, as a
    /// field's commit settles one. Answers what the door painted and
    /// the op it formed, if the draft passed the door.
    fn settle_door(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
    ) -> (String, Option<crate::session::SessionOp>) {
        let mut formed = None;
        let painted = crate::pane::headless::painted_text(|ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("the editor holds the profile");
            edit.changed();
            if let Some(op) = super::edit_door_ui(
                ui,
                session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                None,
                &mut super::FieldNews::default(),
            ) {
                formed = Some(op);
            }
        });
        (painted, formed)
    }

    /// **The step the door hands up is the committed step its held row
    /// was loaded as**: a click into step 2's field names step 2's
    /// minted id, which is what the picture lights the walls of.
    #[test]
    fn a_held_field_names_its_committed_step() {
        let tol = Tol::witness();
        let loop_ = sketch::path_program(
            &[
                Step::Start(Point2::new(0.0, 0.0)),
                Step::LineTo(Target::Point(Point2::new(0.0311, 0.0))),
                Step::LineTo(Target::Point(Point2::new(0.0311, 0.0577))),
                Step::LineTo(Target::Start),
            ],
            Notation::CANONICAL,
            &|_, _| None,
        )
        .expect("the triangle lowers");
        let (doc, profile) = inserted(
            &Doc::empty_derived("held-step", tol),
            Node::Profile(ProfileProgram {
                loops: vec![loop_.into()],
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let ids = program.ids.clone();
        let session = crate::session::DocSession::inline(doc, tol);
        let mut drafts = Drafts::default();
        let mut edited = Vec::new();
        let painted = crate::pane::headless::painted_after_clicking("0.0577 m", |ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("the editor holds the profile");
            let mut news = super::FieldNews::default();
            let _ = super::edit_door_ui(
                ui,
                &session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                None,
                &mut news,
            );
            edited.push(news.edited);
        });
        assert_eq!(
            edited,
            vec![None, None, Some(ids[0][2])],
            "laid out, clicked, then step 2 held: {painted}"
        );
    }

    /// **A committed profile reshaped in the panel lands as one edit,
    /// one undo, and its names follow.** The door's `+` on the first
    /// row adds a blank row, which changes nothing the document holds;
    /// a leg to a new corner is picked into it, and the
    /// settled draft — which strands nothing — forms one op, which
    /// lands as one `SetProgram` and one history state.
    /// The shell opening the right wall still spells that wall's step, the
    /// reshaped program still draws the step's leg, nothing is
    /// reported, and one undo restores the square.
    #[test]
    fn a_reshaped_profile_lands_as_one_edit_and_its_names_follow() {
        use pncad::document::DocEdit;
        use pncad::prelude::{ProfileEdgeRef, RoleSeg};
        use pncad::select::PieceRole;

        let (mut session, profile, carrier, wall) = named_square(2);
        let before = session.committed_doc().clone();
        let mut drafts = Drafts::default();
        let (_, inserted) = click_row_menu(&session, &mut drafts, profile, super::INSERT_AFTER, 0);
        assert!(
            inserted.is_none(),
            "a blank row is no change to the document"
        );
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        assert_eq!(edit.rows(0).len(), 6, "the + inserted a row");
        assert_eq!(edit.loops()[0].len(), 5, "a blank one, holding no step");
        edit.edit_row(
            0,
            crate::drafts::RowEdit::Replace {
                index: 1,
                step: Step::LineTo(Target::Point(Point2::new(0.005, -0.005))),
            },
            Notation::CANONICAL,
        )
        .expect("its verb picked");
        edit.changed();
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let op = formed.expect("the change formed the op");
        let state = session.history().current();
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "one whole-program edit: {:?}",
            out.committed
        );
        assert!(out.maintenance.is_empty(), "{:?}", out.maintenance);
        let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
            panic!("a profile")
        };
        assert_eq!(program.ids[0].len(), 6);
        let RoleSeg::Lateral(run) = wall.path[0].clone() else {
            unreachable!("built as a lateral wall")
        };
        let Some(piece) = run.single() else {
            unreachable!("built as a one-piece wall")
        };
        let ProfileEdgeRef::Piece { step, role, .. } = piece else {
            unreachable!("built as a piece")
        };
        assert_eq!(role, PieceRole::Leg);
        assert_eq!(
            program.ids[0][3], step,
            "the named step moved down a row, id and all"
        );
        let drawn = program
            .pieces(&session.committed_doc().var_env::<f64>(), Tol::witness())
            .expect("the reshaped program replays");
        assert!(
            drawn.edges.iter().flatten().any(|edge| *edge == piece),
            "the reshaped program still draws the named leg: {:?}",
            drawn.edges
        );
        assert!(
            matches!(
                session.committed_doc().node(carrier),
                Some(Node::Shell { open, .. })
                    if session.committed_doc().selection(open.opening().expect("opened").faces).map(|s| s.names.clone())
                        == Some(vec![wall.clone()])
            ),
            "the carrier's name is untouched"
        );
        assert!(
            session
                .perform(crate::session::SessionOp::Undo)
                .refusal
                .is_none()
        );
        assert_eq!(session.history().current(), state, "one undo");
        assert!(
            session.committed_doc().bit_eq(&before),
            "the square is back"
        );
    }

    /// **A template loop is added inside the profile, not at the
    /// origin.** On a 20 × 10 mm rectangle centred at (50, 30) mm, `Add
    /// circle loop` offers a circle on the rectangle's centre with a
    /// quarter of its shorter side as radius, which lands as a hole.
    #[test]
    fn a_template_loop_is_added_inside_the_profile() {
        use crate::forms::ShapeKind;
        use crate::session::{DocSession, SessionOp};
        use pncad::document::LoopProgram;

        let tol = Tol::witness();
        let mut session = DocSession::inline(Doc::empty_derived("inside", tol), tol);
        let rectangle = sketch::path_program(
            &[Step::Rectangle {
                centre: Point2::new(0.05, 0.03),
                width: 0.02,
                height: 0.01,
            }],
            Notation::CANONICAL,
            &|_, _| None,
        )
        .expect("finite");
        let out = session.perform(SessionOp::AddProfile {
            loops: vec![rectangle.into()],
        });
        let profile = out.made.expect("a profile");
        let mut drafts = Drafts::default();
        let preview = {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("held");
            sketch::preview(
                sketch::profile_plane(),
                &edit.shapes(session.doc(), tol).expect("drawn").steps(),
                tol,
                1e-4,
            )
        };
        let mut formed = None;
        let label = super::add_loop_label(ShapeKind::Circle);
        crate::pane::headless::painted_after_clicking(&label, |ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("held");
            if let Some(op) = super::edit_door_ui(
                ui,
                &session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                Some(&preview),
                None,
                &mut super::FieldNews::default(),
            ) {
                formed = Some(op);
            }
        });
        let Some(SessionOp::EditSteps { loops, .. }) = formed else {
            panic!("the circle inside the rectangle lands: {formed:?}")
        };
        let pncad::document::LoopEntry::Drawn(LoopProgram::Circle { centre, radius }) = &loops[1]
        else {
            panic!("a circle: {:?}", loops[1])
        };
        let near = |formula: &pncad::document::Formula, want: f64| {
            formula
                .literal_value()
                .is_some_and(|got| (got - want).abs() < 1e-12)
        };
        assert!(
            near(&centre[0], 0.05) && near(&centre[1], 0.03) && near(radius, 0.0025),
            "on the rectangle's centre, a quarter of its height: {:?}",
            loops[1]
        );
    }

    /// **A rectangle loop reopens in the editor as the centre, width
    /// and height it was written as, and
    /// a width edit lands as that one value.** The rectangle,
    /// committed, is one `rectangle` step; the door draws that step's
    /// centre, width and height, and no corner; its width moved and
    /// applied is one `SetProgram` whose width slot holds the new value
    /// while the height and centre keep theirs.
    #[test]
    fn a_rectangle_loop_reopens_as_its_centre_width_and_height() {
        use pncad::document::{DocEdit, LoopEntry, LoopProgram, SlotId, StepArg};

        let tol = Tol::witness();
        let mut session =
            crate::session::DocSession::inline(Doc::empty_derived("rectangle", tol), tol);
        let rectangle = sketch::path_program(
            &[Step::Rectangle {
                centre: Point2::new(0.002, -0.001),
                width: 0.03,
                height: 0.01,
            }],
            Notation::CANONICAL,
            &|_, _| None,
        )
        .expect("the template lowers");
        let out = session.perform(crate::session::SessionOp::AddProfile {
            loops: vec![rectangle.into()],
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let profile = out.made.expect("the insert made a profile");
        let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
            panic!("a profile")
        };
        assert!(
            matches!(
                program.loops[..],
                [LoopEntry::Drawn(LoopProgram::Rectangle { .. })]
            ),
            "the insert stores the rectangle as written: {:?}",
            program.loops
        );

        let mut drafts = Drafts::default();
        let painted = crate::pane::headless::painted(|ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("the editor holds the profile");
            let _no_click = super::edit_door_ui(
                ui,
                &session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                None,
                &mut super::FieldNews::default(),
            );
        });
        assert!(
            painted.iter().any(|text| text == "centre"),
            "the door draws the rectangle's centre: {painted:?}"
        );
        // Each field is the run painted next after its head,
        // `<name> = ` ([`crate::props::Equation::head`]).
        for field in [
            ["x = ", "0.002 m"],
            ["y = ", "-0.001 m"],
            ["width = ", "0.03 m"],
            ["height = ", "0.01 m"],
        ] {
            assert!(
                painted.windows(2).any(|pair| pair == field),
                "the door draws {field:?}: {painted:?}"
            );
        }
        assert!(
            !painted.iter().any(|text| text.contains("line to")),
            "the door draws no corner leg: {painted:?}"
        );
        let doc = session.committed_doc().clone();
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        assert_eq!(
            edit.loops().iter().map(Vec::len).collect::<Vec<_>>(),
            [1],
            "one loop of one step"
        );
        let Step::Rectangle {
            centre,
            width,
            height,
        } = edit.step_at(&doc, (0, 0))
        else {
            panic!("one rectangle step: {:?}", edit.step_at(&doc, (0, 0)))
        };
        assert_eq!(
            (centre.x, centre.y, width, height),
            (0.002, -0.001, 0.03, 0.01),
            "held as written"
        );
        edit.set_step(
            &doc,
            (0, 0),
            Step::Rectangle {
                centre,
                width: 0.04,
                height,
            },
        );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("the change formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "one whole-program edit: {:?}",
            out.committed
        );
        let read = |arg| {
            session
                .committed_doc()
                .slot_expansion(
                    profile,
                    SlotId::Profile {
                        loop_: 0,
                        step: 0,
                        arg,
                    },
                )
                .and_then(|expr| expr.literal_value())
        };
        assert_eq!(
            [
                StepArg::Width,
                StepArg::Height,
                StepArg::CenterX,
                StepArg::CenterY
            ]
            .map(read),
            [Some(0.04), Some(0.01), Some(0.002), Some(-0.001)],
            "the width moved as one value and nothing else did"
        );
    }

    /// **An old corner-polygon rectangle edits as a path**: a document
    /// written before the `rectangle` step, holding a rectangle as its
    /// corners, opens and edits as the path it is. No migration and no guess: the door holds its five
    /// chain steps, draws `line_to`, and an edit of one corner lands as
    /// one `SetProgram` that keeps the loop a chain.
    #[test]
    fn an_old_corner_polygon_edits_as_a_path() {
        use pncad::document::{DocEdit, LoopEntry, LoopProgram};
        let tol = Tol::witness();
        let doc = Doc::empty_derived("old-rectangle", tol);
        let (doc, profile) = inserted(
            &doc,
            test_support::rectangle([-0.01, -0.005], 0.02, 0.01),
            tol,
        );
        let session = crate::session::DocSession::inline(doc, tol);
        let mut session = session;
        let mut drafts = Drafts::default();
        let painted = crate::pane::headless::painted(|ui| {
            let edit = drafts
                .steps_edit(session.committed_doc(), profile)
                .expect("the editor holds the profile");
            let _ = super::edit_door_ui(
                ui,
                &session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                None,
                &mut super::FieldNews::default(),
            );
        });
        assert!(
            painted.iter().any(|t| t.contains("line to")),
            "the door draws the corner legs: {painted:?}"
        );
        assert!(
            !painted.iter().any(|t| t == "width"),
            "no rectangle fields are guessed: {painted:?}"
        );
        let doc = session.committed_doc().clone();
        let edit = drafts.steps_edit(&doc, profile).expect("held");
        assert_eq!(
            edit.loops().iter().map(Vec::len).collect::<Vec<_>>(),
            [5],
            "at plus four line_to"
        );
        let step = edit.step_at(&doc, (0, 2));
        let Step::LineTo(Target::Point(_)) = step else {
            panic!("a corner leg: {step:?}")
        };
        edit.set_step(
            &doc,
            (0, 2),
            Step::LineTo(Target::Point(Point2::new(0.012, 0.005))),
        );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("the change formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "{:?}",
            out.committed
        );
        let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
            panic!("a profile")
        };
        assert!(
            matches!(&program.loops[..], [LoopEntry::Drawn(LoopProgram::Chain(steps))] if steps.len() == 5),
            "still a five-step chain: {:?}",
            program.loops
        );
    }

    /// **A step removed in the panel strands the names on it, and the
    /// author is told.** The door's `×` on the right wall's row drops
    /// that step, and the click lands it: the op's outcome reports the
    /// strand, and the status line words it. Undo is the way back.
    #[test]
    fn a_removed_step_strands_its_names_and_says_so() {
        use pncad::document::Maintenance;

        let (mut session, profile, carrier, wall) = named_square(2);
        let mut drafts = Drafts::default();
        let (_, formed) = click_row_menu(&session, &mut drafts, profile, super::REMOVE_STEP, 2);
        let op = formed.expect("the removal formed the op");
        let before = session.committed_doc().clone();
        let out = session.perform(op.clone());
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        // The removed step is said by its tag: its old row is now
        // another step's, and the line is read with the new program on
        // screen.
        let name = before
            .spoken_name(&wall)
            .steps_respoken(session.committed_doc());
        assert!(
            (pncad::document::Said(&name, pncad::document::Speaker::TAG).sentence())
                .to_string()
                .contains("the profile step "),
            "a removed step is said by its tag: {name}",
            name = pncad::document::Said(&name, pncad::document::Speaker::TAG).sentence()
        );
        let Some(Node::Shell { open, .. }) = before.node(carrier) else {
            panic!("the carrier is a shell")
        };
        let face = open.opening().expect("the shell opens a face").faces;
        let expected = vec![Maintenance::StrandedSelection {
            var: before.spoken_var(face),
            readers: vec![before.spoken(carrier)],
            name,
            took: pncad::document::Took::Step,
        }];
        // Beside the strand, the outcome carries the anonymous
        // variables the rewritten arguments were written in, which the
        // status line does not say (`frame::maintenance_notices`).
        let (anonymous, named): (Vec<_>, Vec<_>) = out
            .maintenance
            .iter()
            .cloned()
            .partition(Maintenance::is_silent_retirement);
        assert_eq!(named, expected, "the door reports the strand");
        assert!(
            !anonymous.is_empty(),
            "the reshaping retires the variables it rewrote"
        );
        let line: Vec<String> = crate::frame::outcome_notices(&out)
            .map(|notice| notice.text().to_owned())
            .collect();
        assert_eq!(
            line,
            vec![crate::nodes::said(
                &pncad::document::Said(&expected[0], pncad::document::Speaker::TAG).sentence()
            )],
            "the status line carries it in its own words"
        );
    }

    /// review 6295: preview verdict vs the door's refusal across containment cases.
    #[test]
    fn review_6295_containment_preview_agrees_with_the_door() {
        let tol = Tol::witness();
        let chord = 1.0e-4;
        let circle = |x: f64, y: f64, r: f64| {
            vec![Step::Circle {
                centre: Point2::new(x, y),
                radius: r,
            }]
        };
        let rect = |w: f64, h: f64| {
            vec![Step::Rectangle {
                centre: Point2::origin(),
                width: w,
                height: h,
            }]
        };
        // A case's name and its loops, in description order.
        let cases: Vec<(&'static str, Vec<Vec<Step<f64>>>)> = vec![
            ("outside", vec![rect(0.01, 0.01), circle(0.02, 0.0, 0.0025)]),
            (
                "overlap edge",
                vec![rect(0.01, 0.01), circle(0.005, 0.0, 0.0025)],
            ),
            (
                "two holes overlap",
                vec![
                    rect(0.02, 0.02),
                    circle(-0.001, 0.0, 0.002),
                    circle(0.001, 0.0, 0.002),
                ],
            ),
            (
                "island",
                vec![rect(0.02, 0.02), rect(0.01, 0.01), circle(0.0, 0.0, 0.0025)],
            ),
            (
                "hole first",
                vec![circle(0.0, 0.0, 0.0025), rect(0.01, 0.01)],
            ),
            ("identical", vec![rect(0.005, 0.005), rect(0.005, 0.005)]),
            (
                "touching",
                vec![rect(0.01, 0.01), circle(0.0025, 0.0, 0.0025)],
            ),
            (
                "tangent inside",
                vec![circle(0.0, 0.0, 0.005), circle(0.0025, 0.0, 0.0025)],
            ),
            (
                "a bore plus an added hole",
                vec![
                    circle(0.0, 0.0, 0.01),
                    circle(0.0, 0.0, 0.002),
                    circle(0.006, 0.0, 0.001),
                ],
            ),
        ];
        let mut disagree = Vec::new();
        for (name, loops) in cases {
            let preview = sketch::preview(sketch::profile_plane(), &loops, tol, chord);
            let preview_refuses = match &preview {
                Ok(p) => p.invalid.is_some(),
                Err(_) => true,
            };
            let op = crate::session::SessionOp::AddProfile {
                loops: loops
                    .iter()
                    .map(|steps| {
                        sketch::path_program(steps, Notation::DEFAULT, &|_, _| None)
                            .expect("lowers")
                            .into()
                    })
                    .collect(),
            };
            let doc = pncad::document::Doc::empty_derived("containment", tol);
            let mut session = crate::session::DocSession::inline(doc, tol);
            let out = session.perform(op);
            let door_refuses = out.refusal.is_some();
            // and does the evaluation fail?
            session.pump();
            let eval_err = session
                .evaluation()
                .map(|e| {
                    session
                        .committed_doc()
                        .ids()
                        .into_iter()
                        .filter_map(|id| e.node_error(id).map(|err| format!("{err:?}")))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if preview_refuses != (door_refuses || !eval_err.is_empty()) {
                disagree.push(name);
            }
        }
        assert!(
            disagree.is_empty(),
            "preview and door disagree on {disagree:?}"
        );
    }

    /// **A plate of three loops**: a 20 mm square centred on the
    /// origin, a 4 mm square hole left of centre (loop 1), and a 4 mm
    /// square hole right of it (loop 2), whose far corner's x reads the
    /// variable `w`; an extrude, and a shell opening the left hole's
    /// bottom wall, a name on loop 1's step 1. Answers the session, the
    /// profile and the driven slot.
    fn three_loop_plate() -> (
        crate::session::DocSession,
        pncad::document::RecipeNodeId,
        pncad::document::SlotId,
    ) {
        use crate::session::SessionOp;
        use pncad::document::{Dimension, FreeVar, SlotId, StepArg, VarName};
        use pncad::prelude::{EntityKind, ProfileEdgeRef, RoleSeg, StableName};
        use pncad::select::PieceRole;

        let tol = Tol::witness();
        let hole = |x0: f64| {
            vec![
                Step::Start(Point2::new(x0, -0.002)),
                line_to(x0 + 0.004, -0.002),
                line_to(x0 + 0.004, 0.002),
                line_to(x0, 0.002),
                Step::LineTo(Target::Start),
            ]
        };
        let loops = [
            vec![Step::Rectangle {
                centre: Point2::origin(),
                width: 0.02,
                height: 0.02,
            }],
            hole(-0.006),
            hole(0.002),
        ]
        .map(|steps| {
            sketch::path_program(&steps, Notation::CANONICAL, &|_, _| None)
                .expect("a chain lowers")
                .into()
        })
        .to_vec();
        let doc = Doc::empty_derived("three-loops", tol);
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let (doc, extrude) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: crate::test_support::len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let Some(Node::Profile(program)) = doc.node(profile) else {
            panic!("a profile")
        };
        let wall = StableName {
            kind: EntityKind::Face,
            node: extrude,
            path: vec![RoleSeg::Lateral(
                ProfileEdgeRef::Piece {
                    step: program.ids[1][1],
                    role: PieceRole::Leg,
                    member: Vec::new(),
                }
                .into(),
            )],
        };
        let (doc, _carrier) = inserted(
            &doc,
            Node::Shell {
                thickness: crate::test_support::len(0.001),
                open: crate::test_support::flat(extrude, vec![wall]),
            },
            tol,
        );
        let mut session = crate::session::DocSession::inline(doc, tol);
        let driven = SlotId::Profile {
            loop_: 2,
            step: 1,
            arg: StepArg::TargetX,
        };
        for op in [
            SessionOp::DeclareVar {
                name: VarName::from_static("w"),
                value: FreeVar::continuous(Dimension::Length, 0.006),
            },
            SessionOp::SetSlotExpression {
                node: profile,
                slot: driven,
                text: "w".to_owned(),
            },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        (session, profile, driven)
    }

    /// **A verb changed on a row keeps the variable that a number both
    /// verbs have reads**: the hole's first side, whose end reads `w`,
    /// made an arc, ends where it did and still reads `w`.
    ///
    /// Red where the new step is written fresh, its end at `w`'s number.
    #[test]
    fn a_changed_verb_keeps_the_variable_a_shared_number_reads() {
        use pncad::document::StepArg;
        let tol = Tol::witness();
        let (session, profile, _) = three_loop_plate();
        let mut drafts = Drafts::default();
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        let end = |edit: &crate::drafts::StepsEdit| -> Vec<_> {
            (edit.loops()[2][1].args().into_iter())
                .filter(|(arg, _)| matches!(arg, StepArg::TargetX | StepArg::TargetY))
                .collect()
        };
        let was = end(edit);
        assert!(was[0].1.literal_value().is_none(), "the end reads `w`");
        let steps = edit
            .shapes(session.committed_doc(), tol)
            .expect("every step has a view")
            .steps()
            .remove(2);
        let state = sketch::tip_state_at(&steps, 1, tol);
        let picked = super::reverb(
            (1, Verb::ArcTo, state, sketch::ReadAs::Loops),
            (&steps, 1, false),
            &[],
            None,
            Notation::CANONICAL,
            tol,
        );
        edit.edit_row(2, picked, Notation::CANONICAL)
            .expect("finite");
        assert_eq!(edit.loops()[2][1].verb(), Some(Verb::ArcTo));
        assert_eq!(end(edit), was, "as it was written");
    }

    /// The step ids of `profile`'s loops, as `session` holds them.
    fn loop_ids(
        session: &crate::session::DocSession,
        profile: pncad::document::RecipeNodeId,
    ) -> Vec<Vec<pncad::document::StepId>> {
        let Some(Node::Profile(program)) = session.committed_doc().node(profile) else {
            panic!("a profile")
        };
        program.ids.clone()
    }

    /// **A loop is added in the edit door, and another removed, in one
    /// undo each, and the loops kept keep their step ids and their
    /// expressions.** On the three-loop plate, `Add circle loop` holds
    /// a fourth loop; moved into the plate's top half and applied, it
    /// lands as one `SetProgram` and one history state, the three
    /// loops before it keep their ids, and loop 2's driven corner still
    /// reads `w`. Undone, the plate is back. Then loop 1's `Remove
    /// loop`: the click lands it, the outcome reports the strand on
    /// that loop's wall, loop
    /// 2 becomes loop 1 with its ids and its expression, and one undo
    /// restores the plate.
    #[test]
    fn a_loop_is_added_and_removed_in_one_undo_each_keeping_the_others() {
        use crate::forms::ShapeKind;
        use crate::session::SessionOp;
        use pncad::document::{DocEdit, Maintenance, SlotId};

        let (mut session, profile, driven) = three_loop_plate();
        let before = session.committed_doc().clone();
        let ids = loop_ids(&session, profile);
        let reads_w = |session: &crate::session::DocSession, slot: SlotId| {
            let row = row_of(session, profile, slot);
            row.driver.is_driven() && row.source.as_deref() == Some("w")
        };
        assert!(reads_w(&session, driven), "the fixture drives loop 2");
        let mut drafts = Drafts::default();
        let added = super::add_loop_label(ShapeKind::Circle);
        let (_, _added) = click_door(&session, &mut drafts, profile, &added, 0);
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        assert_eq!(edit.loops().len(), 4, "{added} held a fourth loop");
        edit.set_step(
            session.doc(),
            (3, 0),
            Step::Circle {
                centre: Point2::new(0.0, 0.006),
                radius: 0.002,
            },
        );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let state = session.history().current();
        let out = session.perform(formed.expect("the change formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "one whole-program edit: {:?}",
            out.committed
        );
        let now = loop_ids(&session, profile);
        assert_eq!(now.len(), 4, "the profile holds the added loop");
        assert_eq!(now[..3], ids[..], "the loops before it keep their ids");
        assert!(reads_w(&session, driven), "loop 2 still reads w");
        assert!(
            session.perform(SessionOp::Undo).refusal.is_none(),
            "the add undoes"
        );
        assert_eq!(session.history().current(), state, "in one undo");
        assert!(session.committed_doc().bit_eq(&before), "the plate is back");

        let mut drafts = Drafts::default();
        let (_, formed) = click_door(&session, &mut drafts, profile, super::REMOVE_LOOP, 1);
        let out = session.perform(formed.expect("the removal formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "one whole-program edit: {:?}",
            out.committed
        );
        assert!(
            out.maintenance
                .iter()
                .any(|row| matches!(row, Maintenance::StrandedSelection { .. })),
            "the outcome reports the stranded name: {:?}",
            out.maintenance
        );
        let now = loop_ids(&session, profile);
        assert_eq!(
            now,
            vec![ids[0].clone(), ids[2].clone()],
            "loop 1 went, and loop 2 is loop 1 with its ids"
        );
        let SlotId::Profile { step, arg, .. } = driven else {
            unreachable!("built as a profile slot")
        };
        let moved = SlotId::Profile {
            loop_: 1,
            step,
            arg,
        };
        assert!(reads_w(&session, moved), "and still reads w");
        assert!(
            session.perform(SessionOp::Undo).refusal.is_none(),
            "the removal undoes"
        );
        assert_eq!(session.history().current(), state, "in one undo");
        assert!(session.committed_doc().bit_eq(&before), "the plate is back");
    }

    /// **An `End` back to where its chain began is offered the close**:
    /// the same arc, its end the start itself. Ended anywhere else, it is
    /// not.
    #[test]
    fn an_end_arc_back_to_the_start_offers_the_close() {
        use super::{StepRow, closing_row};
        use pncad::geom_core::Point2;
        use pncad::profile::{ArcData, Step, Target};
        let ending = |x, y| {
            [
                Step::Start(Point2::new(0.0, 0.0)),
                Step::LineTo(Target::Point(Point2::new(0.02, 0.0))),
                Step::Toward { dx: 0.0, dy: 1.0 },
                Step::ArcTo(ArcData::End {
                    target: Target::Point(Point2::new(x, y)),
                }),
            ]
            .map(StepRow::Step)
        };
        let offered = closing_row(&ending(0.0, 0.0));
        assert!(
            matches!(
                offered,
                Some((
                    3,
                    Step::ArcTo(ArcData::End {
                        target: Target::Start
                    })
                ))
            ),
            "{offered:?}"
        );
        let elsewhere = closing_row(&ending(0.0, 0.01));
        assert!(elsewhere.is_none(), "{elsewhere:?}");
    }

    /// The square's closing row moved up past its last corner: a chain
    /// that runs on after it closes, which the door refuses. Answers
    /// what the door painted and the op it formed.
    fn unclose(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
    ) -> (String, Option<crate::session::SessionOp>) {
        // The row menu greys this move (the lattice refuses a corner
        // after the close), so the draft is moved directly: a draft can
        // still come to hold an unclosed chain, which is what is tested.
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("the editor holds the profile")
            .edit_row(0, crate::drafts::RowEdit::Move(4, 3), Notation::CANONICAL)
            .expect("a move makes no row");
        settle_door(session, drafts, profile)
    }

    /// **A click that waited on an op is made over what that op wrote,
    /// or let go of, said — never replayed over another program.**
    /// A corner removed forms an op, and a second removal waits on it.
    /// Refused at its perform, the op leaves the waiting removal
    /// dropped (`NotLanded`). Landed, then undone before the reload,
    /// the program is not the one the removal was made over, so it is
    /// dropped the same way and the loops stay as the undo left them.
    /// Landed and reloaded over its own program, the removal is made.
    #[test]
    fn a_waiting_click_is_made_over_its_landed_op_or_said_dropped() {
        use crate::drafts::Change;
        use crate::offer::DropWhy;
        use crate::session::SessionOp;

        let waiting = |session: &crate::session::DocSession, drafts: &mut Drafts| {
            let (_, formed) =
                click_row_menu(session, drafts, profile_of(session), super::REMOVE_STEP, 1);
            let op = formed.expect("the removal formed its op");
            let edit = drafts.steps_edit.as_mut().expect("open");
            assert!(
                edit.defer(Change::Row(0, crate::drafts::RowEdit::Remove(1)))
                    .is_none()
            );
            op
        };
        let (mut session, profile) = square_session();
        let mut drafts = Drafts::default();
        let op = waiting(&session, &mut drafts);
        drafts.landed(&op, None);
        assert_eq!(
            drafts
                .take_dropped()
                .iter()
                .map(|d| d.why)
                .collect::<Vec<_>>(),
            vec![DropWhy::NotLanded],
            "refused, the waiting click is said dropped"
        );

        let mut drafts = Drafts::default();
        let op = waiting(&session, &mut drafts);
        assert!(session.perform(op.clone()).refusal.is_none());
        drafts.landed(&op, Some(session.committed_doc()));
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        assert_eq!(
            drafts
                .take_dropped()
                .iter()
                .map(|d| d.why)
                .collect::<Vec<_>>(),
            vec![DropWhy::NotLanded],
            "moved first, the waiting click is said dropped"
        );
        let edit = drafts.steps_edit.as_mut().expect("reloaded");
        assert!(edit.take_deferred().is_empty(), "and not replayed");

        let mut drafts = Drafts::default();
        let op = waiting(&session, &mut drafts);
        assert!(session.perform(op.clone()).refusal.is_none());
        drafts.landed(&op, Some(session.committed_doc()));
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        assert!(drafts.take_dropped().is_empty(), "landed, nothing is lost");
        let edit = drafts.steps_edit.as_mut().expect("reloaded");
        assert_eq!(edit.take_deferred().len(), 1, "the removal is made over it");
    }

    /// The one profile `session`'s document holds.
    fn profile_of(session: &crate::session::DocSession) -> pncad::document::RecipeNodeId {
        let doc = session.committed_doc();
        doc.ids()
            .into_iter()
            .find(|id| matches!(doc.node(*id), Some(Node::Profile(_))))
            .expect("a profile")
    }

    /// **Each change lands as it is made, an outline that does not close
    /// or does not follow too, and Undo and Redo take one each.** The
    /// square's close moved up a row runs the chain on past it; removing
    /// the corner left past the close closes the chain on three corners.
    #[test]
    fn each_change_lands_and_undo_and_redo_take_one_each() {
        use crate::session::SessionOp;
        use pncad::document::DocEdit;

        let (mut session, profile) = square_session();
        let mut stood = vec![session.committed_doc().clone()];
        let mut drafts = Drafts::default();
        for change in 0..2 {
            drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
            let (_, formed) = if change == 0 {
                unclose(&session, &mut drafts, profile)
            } else {
                click_row_menu(&session, &mut drafts, profile, super::REMOVE_STEP, 4)
            };
            let op = formed.expect("the change formed its op");
            let out = session.perform(op.clone());
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            assert!(
                matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
                "one whole-program edit: {:?}",
                out.committed
            );
            drafts.landed(&op, Some(session.committed_doc()));
            stood.push(session.committed_doc().clone());
        }
        assert_eq!(loop_ids(&session, profile)[0].len(), 4, "a closed triangle");
        for (op, at) in [
            (SessionOp::Undo, 1),
            (SessionOp::Undo, 0),
            (SessionOp::Redo, 1),
            (SessionOp::Redo, 2),
        ] {
            assert!(session.perform(op).refusal.is_none());
            drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
            assert!(session.committed_doc().bit_eq(&stood[at]), "change {at}");
            let edit = drafts.steps_edit.as_ref().expect("still open");
            assert!(!edit.differs_from_base(), "the editor shows change {at}");
        }
        assert!(drafts.take_dropped().is_empty(), "nothing was let go of");
    }

    /// **The last loop is removed like any other**: the one-loop
    /// square's header offers `Remove loop`, and its click lands the
    /// profile with no loops as one `SetProgram`, one undo from the
    /// square.
    #[test]
    fn the_last_loop_is_removed_and_lands_the_empty_region() {
        use crate::session::SessionOp;
        use pncad::document::DocEdit;

        let (mut session, profile) = square_session();
        let before = session.committed_doc().clone();
        let mut drafts = Drafts::default();
        let (_, formed) = click_door(&session, &mut drafts, profile, super::REMOVE_LOOP, 0);
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        assert!(edit.loops().is_empty(), "the click removed the only loop");
        let out = session.perform(formed.expect("the removal formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { loops, .. }] if loops.is_empty()),
            "one whole-program edit to no loops: {:?}",
            out.committed
        );
        assert!(loop_ids(&session, profile).is_empty(), "no loop is left");
        assert!(
            session.perform(SessionOp::Undo).refusal.is_none(),
            "the removal undoes"
        );
        assert!(
            session.committed_doc().bit_eq(&before),
            "the square is back"
        );
    }

    /// A session over a 10 mm square path loop as a committed
    /// profile, and the profile.
    fn square_session() -> (crate::session::DocSession, pncad::document::RecipeNodeId) {
        let tol = Tol::witness();
        let doc = Doc::empty_derived("held-slots", tol);
        let loops = vec![
            sketch::path_program(
                &crate::test_support::square_path(),
                Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("the square lowers")
            .into(),
        ];
        let (doc, profile) = inserted(
            &doc,
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        (crate::session::DocSession::inline(doc, tol), profile)
    }

    /// Argument `arg` of the square's step `step`.
    fn corner(step: u32, arg: pncad::document::StepArg) -> pncad::document::SlotId {
        pncad::document::SlotId::Profile {
            loop_: 0,
            step,
            arg,
        }
    }

    /// One slot's row, as `session` now holds it.
    fn row_of(
        session: &crate::session::DocSession,
        profile: pncad::document::RecipeNodeId,
        slot: pncad::document::SlotId,
    ) -> crate::props::SlotRow {
        crate::props::slot_rows(session.committed_doc(), profile)
            .into_iter()
            .find(|row| row.slot == slot)
            .expect("the profile lists the slot")
    }

    /// **Editing another argument of a driven profile commits one
    /// `SetProgram`, and the expression stays.** The far corner's x
    /// reads a variable; the editor holds the profile, the next
    /// corner's x is moved in the draft, and the settled draft forms one op that
    /// lands as one whole-program edit: the moved number is written
    /// and the driven argument still reads its variable.
    #[test]
    fn editing_another_argument_keeps_the_expression() {
        use crate::session::SessionOp;
        use pncad::document::{Dimension, DocEdit, FreeVar, StepArg, VarName};

        let (mut session, profile) = square_session();
        let driven = corner(2, StepArg::TargetX);
        for op in [
            SessionOp::DeclareVar {
                name: VarName::from_static("w"),
                value: FreeVar::continuous(Dimension::Length, 0.013),
            },
            SessionOp::SetSlotExpression {
                node: profile,
                slot: driven,
                text: "w".to_owned(),
            },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        let mut drafts = Drafts::default();
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("the editor holds a driven profile");
        assert!(!edit.differs_from_base(), "a fresh load is untouched");
        edit.set_step(
            session.doc(),
            (0, 3),
            Step::LineTo(Target::Point(Point2::new(0.0, 0.02))),
        );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("the change formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "one whole-program edit: {:?}",
            out.committed
        );
        let row = row_of(&session, profile, driven);
        assert!(
            row.driver.is_driven(),
            "the driven argument is still driven"
        );
        assert_eq!(row.source.as_deref(), Some("w"), "by the same expression");
        let moved = row_of(&session, profile, corner(3, StepArg::TargetY));
        assert_eq!(
            moved
                .value
                .map(|value| value.one().expect("one value").as_f64())
                .ok(),
            Some(0.02),
            "the moved number landed"
        );
    }

    /// The rows a door handed its slot doors, in the order it handed
    /// them.
    #[derive(Default)]
    struct Handed(Vec<crate::props::SlotRow>);

    impl super::SlotDoors for Handed {
        fn doors(&mut self, _: &mut egui::Ui, rows: &[(crate::props::SlotRow, String)]) {
            self.0.extend(rows.iter().map(|(row, _)| row.clone()));
        }

        fn under(&mut self, _: &mut egui::Ui, rows: &[(crate::props::SlotRow, String)]) {
            self.0.extend(rows.iter().map(|(row, _)| row.clone()));
        }
    }

    /// **The doors beside a held field judge what they act on**: the
    /// committed slot. The draft holds a formula over a committed
    /// literal; the `range?` beside it acts on the committed slot,
    /// so the row it is judged on is the committed literal's — offered,
    /// not refused.
    #[test]
    fn the_doors_beside_a_held_formula_judge_the_committed_slot() {
        use crate::session::{RangeTarget, SessionOp};
        use pncad::document::StepArg;

        let (mut session, profile) = square_session();
        let slot = corner(0, StepArg::PointX);
        let mut drafts = Drafts::default();
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        edit.write_entry(
            (0, 0),
            StepArg::PointX,
            &crate::drafts::HeldEntry::Text("2 mm * 2".to_owned()),
            session.doc(),
        )
        .expect("the draft holds the formula");
        let mut handed = Handed::default();
        crate::pane::headless::painted(|ui| {
            let _ = super::edit_door_ui(
                ui,
                &session,
                (Theme::DEFAULT, Notation::CANONICAL),
                edit,
                None,
                Some(&mut handed),
                &mut super::FieldNews::default(),
            );
        });
        let row = handed
            .0
            .iter()
            .find(|row| row.slot == slot)
            .expect("the anchor's x has its slot's doors");
        assert!(
            !row.driver.is_driven(),
            "the doors read the committed literal, not the held formula: {row:?}"
        );
        let target = RangeTarget::Slot {
            node: profile,
            slot: row.slot,
        };
        assert!(
            session.range_refusal(&target).is_none(),
            "so `range?` is offered"
        );
        let out = session.perform(SessionOp::ProveRange { target });
        assert!(
            out.refusal.is_none(),
            "and the session takes it: {:?}",
            out.refusal
        );
    }

    /// **Text for a role the row no longer has is dropped and said**,
    /// never a panic: the anchor has no radius.
    #[test]
    fn text_for_a_role_the_row_lacks_is_refused_not_a_panic() {
        use crate::session::Refusal;
        use pncad::document::StepArg;

        let (session, profile) = square_session();
        let mut drafts = Drafts::default();
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        let before = edit.programs().expect("lowers");
        let out = edit.write_entry(
            (0, 0),
            StepArg::Radius,
            &crate::drafts::HeldEntry::Text("2 mm".to_owned()),
            session.doc(),
        );
        assert!(
            matches!(out, Err(Refusal::NoSuchSlot { .. })),
            "refused as a slot the row lacks: {out:?}"
        );
        assert_eq!(edit.programs().expect("lowers"), before, "and nothing held");
    }

    /// **A kept argument lands in the unit its slot is written in.**
    /// The slot field shows a kept argument in its slot's unit, so
    /// the settled draft writes a moved one in that unit too, not the editor's: a
    /// corner written in millimetres, moved in a door working in
    /// metres, is still written in millimetres.
    #[test]
    fn a_moved_kept_argument_keeps_its_slots_unit() {
        use crate::session::SessionOp;
        use pncad::document::StepArg;

        let (mut session, profile) = square_session();
        let slot = corner(1, StepArg::TargetX);
        let out = session.perform(SessionOp::SetSlotUnit {
            node: profile,
            slots: vec![slot],
            unit: pncad::quantity::MM.def(),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let mut drafts = Drafts::default();
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .set_step(
                session.doc(),
                (0, 1),
                Step::LineTo(Target::Point(Point2::new(0.012, 0.0))),
            );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("the change formed the op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let row = row_of(&session, profile, slot);
        assert_eq!(
            row.value
                .map(|value| value.one().expect("one value").as_f64())
                .ok(),
            Some(0.012)
        );
        assert_eq!(
            row.unit,
            Some(pncad::quantity::MM.def()),
            "written in the slot's unit, not the door's metres"
        );
    }

    /// The arguments a step's fields drew, in order.
    #[derive(Default)]
    struct Drawn(Vec<pncad::document::StepArg>);

    impl crate::widgets::ArgDoors for Drawn {
        fn notation(&self) -> crate::props::Notation {
            crate::props::Notation::CANONICAL
        }

        fn count(
            &mut self,
            _: &mut egui::Ui,
            _: usize,
            _: &str,
            _: &mut usize,
            _: core::ops::RangeInclusive<usize>,
        ) {
        }

        fn field(
            &mut self,
            _: &mut egui::Ui,
            _: usize,
            arg: pncad::document::StepArg,
            _: &str,
            _: &mut f64,
        ) -> Option<egui::Id> {
            self.0.push(arg);
            None
        }

        fn written_doors(&self, _: usize) -> bool {
            false
        }

        fn under(&mut self, _: &mut egui::Ui, _: usize) {}
    }

    /// **Each field names the argument the document's slot walk names
    /// there**, in the walk's order: for a step of every verb and every
    /// arc mode in every arc position, the roles the step's fields hand
    /// their doors are the roles its lowered program enumerates
    /// (`LoopProgram::step_args`). A field naming another role would
    /// put a slot's expression, unit and range beside the wrong number.
    #[test]
    fn every_field_names_the_argument_the_slot_walk_names() {
        use pncad::document::LoopProgram;
        use pncad::profile::ArcMode;

        let mut steps: Vec<Step<f64>> = sketch::offered_verbs()
            .map(|&verb| sketch::fresh_step(verb))
            .collect();
        for &mode in ArcMode::ALL {
            let arc = sketch::fresh_arc(mode);
            steps.push(Step::ArcTo(arc));
            steps.push(Step::FilletArc {
                radius: 0.001,
                spec: arc,
            });
            steps.push(Step::ArcFillet {
                spec: arc,
                radius: 0.001,
            });
            steps.push(Step::ArcFilletArc {
                spec: arc,
                radius: 0.001,
                spec2: arc,
            });
        }
        for mut step in steps {
            let mut drawn = Drawn::default();
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                crate::widgets::path_step_fields(ui, "roles", (&mut drawn, 0), None, &mut step);
            });
            output.textures_delta.clear();
            let walked: Vec<pncad::document::StepArg> = LoopProgram::from_recorded(&[step])
                .unwrap_or_else(|error| panic!("{step:?} lifts alone: {error}"))
                .step_args()
                .into_iter()
                .map(|(_, arg)| arg)
                .collect();
            assert_eq!(
                drawn.0, walked,
                "{step:?}: the fields' roles are the walk's"
            );
        }
    }

    /// The far corner's x of the outline the edit door previews — what
    /// the viewport draws in place of the committed profile — once the
    /// draft is brought up to `session` as a frame brings it.
    fn drawn_corner_x(
        session: &crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
    ) -> f64 {
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        let held = drafts
            .door_loops(session.doc(), session.tol())
            .expect("the edit door holds loops");
        match held.steps()[0][2] {
            Step::LineTo(Target::Point(corner)) => corner.x,
            other => panic!("the far corner is a point leg: {other:?}"),
        }
    }

    /// **The drawn outline follows what a driven argument reads**, set,
    /// undone, dragged and released, over an untouched draft and over
    /// one holding edits. The far corner's x reads `w`: a committed
    /// value of `w` and its undo move the previewed corner; a drag of
    /// `w` moves it while the pointer is down and it stays where the
    /// release left it; and a draft holding another edit follows the
    /// same drag, its edit kept.
    #[test]
    fn the_drawn_outline_follows_what_a_driven_argument_reads() {
        use crate::props::SlotValue;
        use crate::session::SessionOp;
        use pncad::document::{Dimension, FreeVar, StepArg, VarName};

        let (mut session, profile) = square_session();
        for op in [
            SessionOp::DeclareVar {
                name: VarName::from_static("w"),
                value: FreeVar::continuous(Dimension::Length, 0.013),
            },
            SessionOp::SetSlotExpression {
                node: profile,
                slot: corner(2, StepArg::TargetX),
                text: "w".to_owned(),
            },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        let var = session.committed_doc().var_named("w").expect("w declared");
        let mut drafts = Drafts::default();
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        assert_eq!(drawn_corner_x(&session, &mut drafts, profile), 0.013);
        let perform = |session: &mut crate::session::DocSession, op| {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        };
        perform(
            &mut session,
            SessionOp::SetVariable {
                var,
                value: SlotValue::Continuous(0.02),
            },
        );
        assert_eq!(
            drawn_corner_x(&session, &mut drafts, profile),
            0.02,
            "a committed value of w moves the drawn corner"
        );
        perform(&mut session, SessionOp::Undo);
        assert_eq!(
            drawn_corner_x(&session, &mut drafts, profile),
            0.013,
            "and its undo moves it back"
        );
        perform(&mut session, SessionOp::BeginVariableGesture { var });
        perform(
            &mut session,
            SessionOp::PreviewVariableGesture { var, value: 0.03 },
        );
        assert_eq!(
            drawn_corner_x(&session, &mut drafts, profile),
            0.03,
            "mid-drag the drawn corner follows the scratch"
        );
        perform(&mut session, SessionOp::CommitVariableGesture { var });
        assert_eq!(
            drawn_corner_x(&session, &mut drafts, profile),
            0.03,
            "after the release it stays where the drag left it"
        );
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .set_step(
                session.doc(),
                (0, 3),
                Step::LineTo(Target::Point(Point2::new(0.0, 0.02))),
            );
        perform(&mut session, SessionOp::BeginVariableGesture { var });
        perform(
            &mut session,
            SessionOp::PreviewVariableGesture { var, value: 0.04 },
        );
        assert_eq!(
            drawn_corner_x(&session, &mut drafts, profile),
            0.04,
            "a draft holding edits follows the drag too"
        );
        perform(&mut session, SessionOp::CommitVariableGesture { var });
        assert_eq!(drawn_corner_x(&session, &mut drafts, profile), 0.04);
        let edit = drafts.steps_edit.as_ref().expect("still held");
        assert!(
            matches!(edit.step_at(session.doc(), (0, 3)), Step::LineTo(Target::Point(p)) if p.y == 0.02),
            "the held edit is kept"
        );
    }

    /// **A profile whose driving variable was deleted is edited as any
    /// other**: the far corner's x reads `w`; with `w` deleted another
    /// corner moves, the move lands, and the far corner's x still reads
    /// what it was written as.
    #[test]
    fn a_deleted_driving_variable_leaves_the_other_steps_to_edit() {
        use crate::session::SessionOp;
        use pncad::document::{Dimension, FreeVar, StepArg, VarName};

        let (mut session, profile) = square_session();
        let slot = corner(2, StepArg::TargetX);
        for op in [
            SessionOp::DeclareVar {
                name: VarName::from_static("w"),
                value: FreeVar::continuous(Dimension::Length, 0.013),
            },
            SessionOp::SetSlotExpression {
                node: profile,
                slot,
                text: "w".to_owned(),
            },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        let var = session.committed_doc().var_named("w").expect("w declared");
        let out = session.perform(SessionOp::DeleteVar { var });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let was = row_of(&session, profile, slot).source;
        let mut drafts = Drafts::default();
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .set_step(
                session.doc(),
                (0, 3),
                Step::LineTo(Target::Point(Point2::new(0.0, 0.02))),
            );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("the move formed its op"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert_eq!(row_of(&session, profile, slot).source, was);
    }

    // ---------------- review 6295 probes ----------------

    /// The `nth` loop removed by its `Remove loop`, as a person clicks
    /// it: the click's own offer, performed — the outcome when the door
    /// took it, or what the door painted when the draft went pending.
    fn remove_and_land(
        session: &mut crate::session::DocSession,
        drafts: &mut Drafts,
        profile: pncad::document::RecipeNodeId,
        nth: usize,
    ) -> Result<crate::session::OpOutcome, String> {
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        match click_door(session, drafts, profile, super::REMOVE_LOOP, nth) {
            (_, Some(op)) => Ok(session.perform(op)),
            (painted, None) => Err(painted),
        }
    }

    /// How many names `out` strands.
    fn strands(out: &crate::session::OpOutcome) -> usize {
        out.maintenance
            .iter()
            .filter(|row| matches!(row, pncad::document::Maintenance::StrandedSelection { .. }))
            .count()
    }

    /// review 6295: removing the outer loop of a plate with two holes
    /// leaves two regions, one in each hole's place: the editor's preview
    /// draws them, and once the removal lands the profile evaluates to
    /// them.
    #[test]
    fn review_6295_removing_the_outer_of_two_holes_leaves_two_regions() {
        let (mut session, profile, _driven) = three_loop_plate();
        let before = session.committed_doc().clone();
        let mut drafts = Drafts::default();
        click_door(&session, &mut drafts, profile, super::REMOVE_LOOP, 0);
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held");
        let preview = sketch::preview(
            sketch::profile_plane(),
            &edit
                .shapes(session.doc(), Tol::witness())
                .expect("drawn")
                .steps(),
            Tol::witness(),
            1e-4,
        );
        assert!(
            matches!(&preview, Ok(p) if p.invalid.is_none() && p.loops.len() == 2),
            "the preview draws both: {preview:?}"
        );
        let out = remove_and_land(&mut session, &mut Drafts::default(), profile, 0)
            .expect("the door reads no value");
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            !session.committed_doc().bit_eq(&before),
            "the removal landed"
        );
        let ev = editor_core::test_support::evaluate::<f64>(
            session.committed_doc(),
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            Tol::witness(),
        );
        let Some(pncad::document::ValuePayload::Profile(p)) = ev.value(profile).map(|v| &v.payload)
        else {
            panic!("the profile evaluates: {:?}", ev.node_error(profile));
        };
        assert_eq!(p.validated.regions().len(), 2);
    }

    #[test]
    fn review_6295_remove_the_driven_loop() {
        let (mut session, profile, _driven) = three_loop_plate();
        let ids = loop_ids(&session, profile);
        let out = remove_and_land(&mut session, &mut Drafts::default(), profile, 2).expect("lands");
        assert_eq!(strands(&out), 0, "the shell names loop 1, which is kept");
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert_eq!(
            loop_ids(&session, profile),
            vec![ids[0].clone(), ids[1].clone()]
        );
    }

    /// **A removal lands on its own, and so does each later change.**
    /// Loop 1 removed is one step, stranding the shell's name. A circle
    /// added at the origin crosses the remaining hole; it lands as its
    /// own step (the door reads no value, and the profile refuses at
    /// evaluation). Moved clear, it lands as one more step, its loop
    /// with fresh ids, loop 1 still reading `w`. Each step undoes on its
    /// own.
    #[test]
    fn review_6295_a_removal_an_added_loop_and_its_move_land_one_step_each() {
        use crate::forms::ShapeKind;
        use pncad::document::SlotId;
        let (mut session, profile, driven) = three_loop_plate();
        let ids = loop_ids(&session, profile);
        let before = session.committed_doc().clone();
        let mut drafts = Drafts::default();
        let out = remove_and_land(&mut session, &mut drafts, profile, 1).expect("lands");
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert_eq!(strands(&out), 1, "the removal strands the shell's name");
        let removed = session.committed_doc().clone();
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        let added = super::add_loop_label(ShapeKind::Circle);
        let (painted, formed) = click_door(&session, &mut drafts, profile, &added, 0);
        let out = session.perform(formed.unwrap_or_else(|| panic!("the circle lands: {painted}")));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let crossing = session.committed_doc().clone();
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        let edit = drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("open");
        edit.set_step(
            session.doc(),
            (2, 0),
            Step::Circle {
                centre: Point2::new(0.0, 0.006),
                radius: 0.002,
            },
        );
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let out = session.perform(formed.expect("moved clear, the draft lands"));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let now = loop_ids(&session, profile);
        assert_eq!(now.len(), 3);
        assert_eq!(now[..2], [ids[0].clone(), ids[2].clone()]);
        assert!(
            !ids.iter().flatten().any(|id| now[2].contains(id)),
            "the new loop has fresh ids"
        );
        let SlotId::Profile { step, arg, .. } = driven else {
            unreachable!()
        };
        let row = row_of(
            &session,
            profile,
            SlotId::Profile {
                loop_: 1,
                step,
                arg,
            },
        );
        assert_eq!(row.source.as_deref(), Some("w"));
        let undo = |session: &mut crate::session::DocSession| {
            assert!(
                session
                    .perform(crate::session::SessionOp::Undo)
                    .refusal
                    .is_none()
            );
        };
        undo(&mut session);
        assert!(
            session.committed_doc().bit_eq(&crossing),
            "undo takes the move"
        );
        undo(&mut session);
        assert!(
            session.committed_doc().bit_eq(&removed),
            "undo takes the add"
        );
        undo(&mut session);
        assert!(
            session.committed_doc().bit_eq(&before),
            "and then the removal"
        );
    }

    /// **Every hole removed, each removal one undo step**: loop 2 goes
    /// stranding nothing (the shell names loop 1), then loop 1 goes
    /// stranding the shell's name; one undo brings loop 1 back, the
    /// next the plate.
    #[test]
    fn review_6295_remove_every_hole_one_step_each() {
        let (mut session, profile, _driven) = three_loop_plate();
        let ids = loop_ids(&session, profile);
        let before = session.committed_doc().clone();
        let mut drafts = Drafts::default();
        let out = remove_and_land(&mut session, &mut drafts, profile, 2).expect("lands");
        assert_eq!(strands(&out), 0);
        let one_hole = session.committed_doc().clone();
        let out = remove_and_land(&mut session, &mut drafts, profile, 1).expect("lands");
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert_eq!(strands(&out), 1);
        assert_eq!(loop_ids(&session, profile), vec![ids[0].clone()]);
        for (was, said) in [(&one_hole, "loop 1 back"), (&before, "the plate back")] {
            assert!(
                session
                    .perform(crate::session::SessionOp::Undo)
                    .refusal
                    .is_none()
            );
            assert!(session.committed_doc().bit_eq(was), "{said}");
        }
    }

    // ---- review 6302 probes ----

    fn op_unit_of(
        op: &crate::session::SessionOp,
        loop_: usize,
        step: usize,
        arg: pncad::document::StepArg,
    ) -> Option<pncad::quantity::UnitDef> {
        let crate::session::SessionOp::EditSteps { loops, .. } = op else {
            panic!("an edit-profile op: {op:?}")
        };
        let held = crate::sketch::HeldStep::rows(&loops[loop_]);
        held[step]
            .args()
            .into_iter()
            .find(|(a, _)| *a == arg)
            .and_then(|(_, f)| f.display_unit())
    }

    /// **Claim 2 probe**: a corner edited in the draft, THEN its slot's
    /// unit changed through the unit door (`SetSlotUnit`, which the
    /// draft survives: it is notation-blind). The field now shows mm.
    /// What unit does the settled draft write?
    #[test]
    fn review_6302_unit_door_after_an_edit() {
        use crate::session::SessionOp;
        use pncad::document::StepArg;
        let (mut session, profile) = square_session();
        let mut drafts = Drafts::default();
        let x = corner(1, StepArg::TargetX);
        let y = corner(1, StepArg::TargetY);
        let m = row_of(&session, profile, x).unit;
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .set_step(
                session.doc(),
                (0, 1),
                Step::LineTo(Target::Point(Point2::new(0.02, 0.0))),
            );
        let mm = pncad::quantity::MM.def();
        for slot in [x, y] {
            let out = session.perform(SessionOp::SetSlotUnit {
                node: profile,
                slots: vec![slot],
                unit: mm,
            });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        drafts.sync_profile_edit(session.committed_doc(), &editing(profile));
        let kept = drafts
            .steps_edit
            .as_ref()
            .map(|e| e.step_at(session.doc(), (0, 1)));
        eprintln!("review_6302: draft after SetSlotUnit: {kept:?}");
        let (painted, formed) = settle_door(&session, &mut drafts, profile);
        let op = formed.unwrap_or_else(|| panic!("the draft formed nothing: {painted}"));
        let moved_unit = op_unit_of(&op, 0, 1, StepArg::TargetX);
        let unmoved_unit = op_unit_of(&op, 0, 1, StepArg::TargetY);
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let landed_x = row_of(&session, profile, x).unit;
        let landed_y = row_of(&session, profile, y).unit;
        eprintln!(
            "review_6302: slot unit at load {m:?}; set to {mm:?}; op x {moved_unit:?} y {unmoved_unit:?}; landed x {landed_x:?} y {landed_y:?}"
        );
        assert_eq!(
            landed_y,
            Some(mm),
            "the unmoved neighbour keeps the unit the door set"
        );
        assert_eq!(
            landed_x,
            Some(mm),
            "the moved corner lands in the unit its field showed"
        );
    }

    /// **Claim 2 probe**: a row inserted while the editor's notation is
    /// mm, settled while it is metres (the field shows metres).
    #[test]
    fn review_6302_a_fresh_row_lands_in_the_notation_it_was_made_in() {
        use pncad::document::StepArg;
        let (session, profile) = square_session();
        let mut drafts = Drafts::default();
        let mm = Notation {
            length: pncad::quantity::MM,
            angle: pncad::quantity::DEG,
        };
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .edit_row(0, crate::drafts::RowEdit::Blank(4), mm)
            .expect("a blank row makes no step");
        drafts
            .steps_edit(session.committed_doc(), profile)
            .expect("held")
            .edit_row(
                0,
                crate::drafts::RowEdit::Replace {
                    index: 4,
                    step: Step::LineTo(Target::Point(Point2::new(-0.002, 0.005))),
                },
                mm,
            )
            .expect("finite");
        let (_, formed) = settle_door(&session, &mut drafts, profile);
        let op = formed.expect("the change formed the op");
        eprintln!(
            "review_6302: fresh row made in mm, applied under canonical: {:?}",
            op_unit_of(&op, 0, 4, StepArg::TargetX)
        );
        assert_eq!(
            op_unit_of(&op, 0, 4, StepArg::TargetX),
            Some(pncad::quantity::MM.def()),
            "a fresh row lands in the unit it was made, and is shown, in"
        );
    }

    // ---------------------------------------------------------------
    // The move rule, checked over every move of many small lists.
    // ---------------------------------------------------------------

    /// The rows the reviewer's lists are drawn from: an entry, three
    /// corners of a 30 × 20 mm box, a close, a fillet that fits and
    /// one that does not, a heading, a side's anchor, a leg by length,
    /// a leg back onto the start, `close with the fillet`, the two
    /// joints, and a blank row.
    fn pool() -> Vec<Option<Step<f64>>> {
        use core::f64::consts::FRAC_PI_2;
        let p = Point2::new;
        vec![
            Some(Step::Start(p(0.0, 0.0))),
            Some(line_to(0.03, 0.0)),
            Some(line_to(0.03, 0.02)),
            Some(line_to(0.0, 0.02)),
            Some(Step::LineTo(Target::Start)),
            Some(Step::Fillet { radius: 0.004 }),
            Some(Step::Fillet { radius: 1.0 }),
            Some(Step::Angle(FRAC_PI_2)),
            Some(Step::At(p(0.03, 0.01))),
            Some(Step::Line(0.01)),
            Some(line_to(0.0, 0.0)),
            Some(Step::CloseTo),
            Some(Step::Tangent),
            Some(Step::Cusp),
            None,
        ]
    }

    /// How many of `steps` the PREVIEW shows built: the place of the
    /// step its refusal names, or all of them for a loop drawn whole or
    /// a chain only unfinished. `None` where the preview refuses with
    /// no step (a lowering).
    fn shown_prefix(steps: &[Step<f64>], tol: Tol) -> Option<usize> {
        let len = steps.len();
        let at = |error: &PreviewError| match error {
            PreviewError::Transition { verb: None, .. } => Some(len),
            PreviewError::Transition { step, .. } | PreviewError::Geometry { step, .. } => {
                Some((*step).min(len))
            }
            PreviewError::Lowering(_)
            | PreviewError::Resolve { .. }
            | PreviewError::Unflattenable { .. } => None,
        };
        match sketch::preview(SketchPlane::xy(), &[steps.to_vec()], tol, 1.0e-4) {
            Err(error) => at(&error),
            Ok(drawn) => match &drawn.loops[0].as_ref().expect("drawn").end {
                LoopEnd::Closed | LoopEnd::Open | LoopEnd::Unfinished(None) => Some(len),
                LoopEnd::Unfinished(Some(cut)) | LoopEnd::Refused(cut) => at(&cut.refusal),
            },
        }
    }

    /// `count` seeded lists of 3–6 rows off [`pool`], most
    /// opening on the entry.
    fn sampled_lists(count: usize, seed: u64) -> Vec<Vec<Option<Step<f64>>>> {
        let pool = pool();
        let mut state = seed;
        let mut next = move |n: usize| -> usize {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(state >> 33).expect("fits") % n
        };
        (0..count)
            .map(|_| {
                let len = 3 + next(4);
                (0..len)
                    .map(|i| {
                        if i == 0 && next(10) < 7 {
                            pool[0]
                        } else {
                            pool[next(pool.len())]
                        }
                    })
                    .collect()
            })
            .collect()
    }

    /// Row `from` taken out and put back at `to`, as `RowEdit::Move`
    /// moves it, and the rows' steps.
    fn moved(rows: &[Option<Step<f64>>], (from, to): (usize, usize)) -> Vec<Step<f64>> {
        let mut moved = rows.to_vec();
        let row = moved.remove(from);
        moved.insert(to, row);
        moved.into_iter().flatten().collect()
    }

    /// Hand-built lists: the lane's own falsify cases, a crossing, a
    /// zero-length leg, and the round-2 reviewer's filleted chain both
    /// ways.
    fn hand_lists() -> Vec<Vec<Option<Step<f64>>>> {
        let start = Some(Step::Start(Point2::new(0.0, 0.0)));
        let l = |x: f64, y: f64| Some(line_to(x, y));
        let close = Some(Step::LineTo(Target::Start));
        let mut swapped: Vec<Option<Step<f64>>> = filleted_chain().into_iter().map(Some).collect();
        swapped.swap(1, 2);
        vec![
            // The last leg lands on the start by its point, not by `Start`.
            vec![start, l(0.03, 0.0), l(0.03, 0.02), l(0.0, 0.0)],
            // ... and a trailing fillet, its next side not written.
            vec![
                start,
                l(0.03, 0.0),
                l(0.03, 0.02),
                Some(Step::Tangent),
                Some(Step::Fillet { radius: 1.0 }),
            ],
            // A blank row past the first refusal.
            vec![
                start,
                Some(Step::Fillet { radius: 0.004 }),
                l(0.03, 0.0),
                None,
                l(0.03, 0.02),
                close,
            ],
            // A zero-length leg, then a blank row.
            vec![
                start,
                l(0.03, 0.0),
                l(0.03, 0.0),
                None,
                l(0.03, 0.02),
                l(0.0, 0.02),
                close,
            ],
            // A crossing: the box's corners in bow-tie order.
            vec![start, l(0.03, 0.02), l(0.03, 0.0), l(0.0, 0.02), close],
            filleted_chain().into_iter().map(Some).collect(),
            swapped,
        ]
    }

    /// **the move check is THE RULE, both ways,
    /// over every move of 407 lists of 3–10 rows** — the lane's three
    /// falsify cases, a crossing, a zero-length leg, the round-2
    /// filleted chain both ways, and 400 seeded lists mixing legs, a
    /// close, fillets that fit and that do not, a heading, an anchor,
    /// a leg by length, joints and blank rows. Each move's verdict is
    /// compared with the prefix rule recomputed (`replayable_prefix`
    /// of the moved rows against the list's), and with the prefix the
    /// PREVIEW shows (the step its refusal names).
    #[test]
    fn the_move_check_is_the_rule_over_every_move() {
        let tol = Tol::witness();
        let mut lists = hand_lists();
        lists.extend(sampled_lists(400, 0x9161_0003));
        let (mut moves, mut greyed, mut refused_lists, mut unknown) = (0, 0, 0, 0);
        let mut against_rule = Vec::new();
        let mut against_preview = Vec::new();
        let mut past_refusal_greyed = Vec::new();
        for rows in &lists {
            let steps: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
            let now = sketch::replayable_prefix(&steps, tol);
            let shown_now = shown_prefix(&steps, tol);
            refused_lists += usize::from(now < steps.len());
            for from in 0..rows.len() {
                for to in (0..rows.len()).filter(|&to| to != from) {
                    moves += 1;
                    let got = super::move_refused(
                        rows,
                        (from, to),
                        (now, sketch::replayable_prefix),
                        tol,
                    );
                    greyed += usize::from(got.is_some());
                    // README: a move past the first refused step "cannot be
                    // judged and is offered too".
                    let flat = |row: usize| rows[..row].iter().flatten().count();
                    if got.is_some() && flat(from.min(to)) > now {
                        past_refusal_greyed.push(format!("{rows:?} move {from}->{to}: {got:?}"));
                    }
                    let moved = moved(rows, (from, to));
                    let after = sketch::replayable_prefix(&moved, tol);
                    let rule = rows[from].is_some() && after < now;
                    if got.is_some() != rule {
                        against_rule.push(format!("{rows:?} move {from}->{to}: {got:?}"));
                    }
                    match (shown_now, shown_prefix(&moved, tol)) {
                        (Some(before), Some(shown)) => {
                            let want = rows[from].is_some() && shown < before;
                            if got.is_some() != want {
                                against_preview.push(format!(
                                    "{rows:?} move {from}->{to}: {got:?}; the preview shows \
                                     {before} then {shown}, the prefix is {now} then {after}"
                                ));
                            }
                        }
                        _ => unknown += 1,
                    }
                }
            }
        }
        eprintln!(
            "{} lists ({refused_lists} refused as they stand), {moves} moves, \
             {greyed} greyed, {unknown} the preview names no step for, {} against the \
             preview's prefix",
            lists.len(),
            against_preview.len()
        );
        for line in against_preview.iter().take(6) {
            eprintln!("against the preview: {line}");
        }
        eprintln!(
            "{} moves wholly past the first refused step greyed",
            past_refusal_greyed.len()
        );
        for line in past_refusal_greyed.iter().take(3) {
            eprintln!("past the refusal, greyed: {line}");
        }
        assert!(
            against_rule.is_empty(),
            "{} moves disagree with the rule: {:#?}",
            against_rule.len(),
            &against_rule[..against_rule.len().min(4)]
        );
        assert!(
            greyed > 0 && refused_lists > 0,
            "premise: the lists exercise both"
        );
    }

    /// **the lane's three falsify cases.** An unfinished chain whose tip
    /// is on its start builds all its steps; so does one ending on a
    /// fillet whose next side is not written, whatever its radius; and
    /// in a list refused at step 1 with a blank row past it, a move past
    /// the refusal is live while one that breaks step 0 is greyed.
    #[test]
    fn the_lanes_three_falsify_cases() {
        let tol = Tol::witness();
        let lists = hand_lists();
        let steps = |rows: &[Option<Step<f64>>]| -> Vec<Step<f64>> {
            rows.iter().flatten().copied().collect()
        };
        assert_eq!(sketch::replayable_prefix(&steps(&lists[0]), tol), 4);
        assert_eq!(
            shown_prefix(&steps(&lists[0]), tol),
            Some(4),
            "the preview agrees: unfinished, not refused"
        );
        // A trailing fillet: nothing says how big it may be until the side
        // after it is written, so it counts as built.
        assert_eq!(sketch::replayable_prefix(&steps(&lists[1]), tol), 5);
        assert_eq!(shown_prefix(&steps(&lists[1]), tol), Some(5));
        eprintln!(
            "a trailing fillet too big for the close previews as {:?}",
            sketch::preview(SketchPlane::xy(), &[steps(&lists[1])], tol, 1.0e-4).map(|drawn| drawn
                .loops[0]
                .as_ref()
                .expect("drawn")
                .end
                .clone())
        );
        // A crossing is no refusal of the replay: the bow-tie builds every
        // step, and only validation, which the preview reports as
        // `invalid`, refuses it. A move into a crossing is never greyed.
        let bow_tie = steps(&lists[4]);
        let drawn = sketch::preview(
            SketchPlane::xy(),
            std::slice::from_ref(&bow_tie),
            tol,
            1.0e-4,
        );
        eprintln!(
            "bow-tie: prefix {} of {}, invalid {:?}",
            sketch::replayable_prefix(&bow_tie, tol),
            bow_tie.len(),
            drawn.as_ref().map(|drawn| drawn.invalid.clone())
        );
        let square: Vec<Option<Step<f64>>> = vec![
            lists[4][0],
            Some(line_to(0.03, 0.0)),
            Some(line_to(0.03, 0.02)),
            Some(line_to(0.0, 0.02)),
            lists[4][4],
        ];
        assert_eq!(
            super::move_refused(&square, (2, 3), (5, sketch::replayable_prefix), tol),
            None,
            "a move that crosses the square is offered"
        );
        let rows = &lists[2];
        let now = sketch::replayable_prefix(&steps(rows), tol);
        assert_eq!(now, 1, "premise: the fillet after `start at` is refused");
        assert_eq!(
            super::move_refused(rows, (4, 3), (now, sketch::replayable_prefix), tol),
            None
        );
        assert_eq!(
            super::move_refused(rows, (3, 5), (now, sketch::replayable_prefix), tol),
            None
        );
        assert!(super::move_refused(rows, (2, 0), (now, sketch::replayable_prefix), tol).is_some());
    }

    /// **A move before a row shown as written is greyed only for what it
    /// breaks, and every break it lets through is one the open replay
    /// cannot see** ([`super::move_refused`] over the rows before it,
    /// counted as an open path and capped by what the whole path builds,
    /// [`sketch::open_prefix`]). Over every place a written row could
    /// stand in the sampled lists (its step known here, as the
    /// evaluation knows it, and the whole path's count the evaluation's
    /// stand-in): no move is greyed that does not shorten what the whole
    /// list builds, and every move let through that does breaks it at
    /// or past the written row, or at a fillet.
    #[test]
    fn a_move_before_a_row_shown_as_written_is_greyed_only_for_what_breaks_before_it() {
        let tol = Tol::witness();
        let mut lists = hand_lists();
        lists.extend(sampled_lists(400, 0x9161_0003));
        let mut judged = 0;
        let (mut let_through, mut greyed_for_the_close) = (Vec::new(), Vec::new());
        for rows in &lists {
            let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
            let whole_now = sketch::replayable_prefix(&whole, tol);
            for written in 1..rows.len() {
                if rows[written].is_none() {
                    continue;
                }
                let before = &rows[..written];
                let steps: Vec<Step<f64>> = before.iter().flatten().copied().collect();
                let open_now = sketch::open_prefix(&steps, tol);
                let now = open_now.min(whole_now);
                let w = steps.len();
                for from in (0..written).filter(|&from| rows[from].is_some()) {
                    for to in (0..written).filter(|&to| to != from) {
                        judged += 1;
                        let got = super::move_refused(
                            before,
                            (from, to),
                            (now, sketch::open_prefix),
                            tol,
                        );
                        let moved_whole = moved(rows, (from, to));
                        let after = sketch::replayable_prefix(&moved_whole, tol);
                        let say = || {
                            format!(
                                "{rows:?}, row {written} written, move {from}->{to}: {got:?}; \
                                 the whole list builds {whole_now} then {after}"
                            )
                        };
                        // Let through, and outside the zone the README
                        // names: a break before the written row, raised
                        // before it too (a refusal the written row, a
                        // step after it or the close raises may name an
                        // earlier step, a fillet's above all, yet only
                        // they decide it), and before where the rows
                        // before it already stop (past that no move is
                        // judged).
                        let raised_past =
                            match pncad::profile::path::program::replay(&moved_whole, tol) {
                                Ok(_) => true,
                                Err(error) => error.raised_at() >= w,
                            };
                        // A geometric refusal the last row before the
                        // written one raises: the open replay cannot
                        // tell its own end's from one the written row
                        // settles, so it counts the row taken.
                        let at_the_open_end = after + 1 == w
                            && matches!(
                                pncad::profile::path::program::replay_open(&moved_whole[..w], tol),
                                Err(error) if matches!(
                                    error.kind,
                                    pncad::profile::path::program::ReplayErrorKind::Path(_)
                                ) && error.raised_at() + 1 >= w
                            );
                        let undisclosed =
                            after < w && !raised_past && after < open_now && !at_the_open_end;
                        match (got.is_some(), after < whole_now) {
                            (false, true) if undisclosed => let_through.push(say()),
                            (true, false) => greyed_for_the_close.push(say()),
                            _ => {}
                        }
                    }
                }
            }
        }
        eprintln!(
            "{judged} moves before a written row; {} let through outside the disclosed zone, \
             {} greyed that do not shorten the whole list",
            let_through.len(),
            greyed_for_the_close.len()
        );
        for line in let_through.iter().take(4) {
            eprintln!("let through: {line}");
        }
        for line in greyed_for_the_close.iter().take(4) {
            eprintln!("greyed: {line}");
        }
        assert!(
            greyed_for_the_close.is_empty() && let_through.is_empty(),
            "{} greyed that do not shorten the whole list, {} let through outside the \
             disclosed zone, of {judged}",
            greyed_for_the_close.len(),
            let_through.len()
        );
    }

    /// **the fail-open edge.**
    /// Over `start at, line to, line to, <written>, line to, close`, a
    /// move wholly before the written row that breaks step 0 is greyed;
    /// "Move later" on row 2, onto the written row's place, is offered
    /// unjudged; so is a move after it.
    #[test]
    fn moves_touching_a_written_row_are_offered_and_before_it_judged() {
        let rows = || {
            vec![
                super::StepRow::Step(Step::Start(Point2::new(0.0, 0.0))),
                super::StepRow::Step(line_to(0.03, 0.0)),
                super::StepRow::Step(line_to(0.03, 0.02)),
                super::StepRow::Written(
                    " until it crosses traced face 1 (crossing 1)".to_owned(),
                    Some(Verb::LineTo),
                ),
                super::StepRow::Step(line_to(0.0, 0.02)),
                super::StepRow::Step(Step::LineTo(Target::Start)),
            ]
        };
        let hovered = |nth: usize, target: &str| {
            let mut rows = rows();
            painted_while_hovering_opened_nth((GLYPH_HANDLE, nth), target, 0, |ui| {
                let _hovered_only = super::step_rows_ui(
                    ui,
                    ("probe", egui::Id::new("probe"), None),
                    (Tol::witness(), super::WholeBuilds::All),
                    &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                    &mut rows,
                    &mut super::RowsFocus::default(),
                );
            })
        };
        let greyed = |painted: &str| painted.lines().any(|line| line.starts_with("there, step"));
        assert!(
            greyed(&hovered(1, super::MOVE_EARLIER)),
            "before it: judged"
        );
        assert!(!greyed(&hovered(2, super::MOVE_LATER)), "onto it: offered");
        assert!(!greyed(&hovered(4, super::MOVE_LATER)), "after it: offered");
    }

    /// **no move is replayed on a frame with no
    /// menu open and no drag live, and a live one replays a bounded
    /// number per frame.** Six rows: per frame, the count of every
    /// replay the move check runs (`sketch::PREFIX_REPLAYS`: the whole
    /// list's, and the open replays of the rows before a written one),
    /// and of tip replays (`tip_state_at`), while the rows are laid out,
    /// while a row's menu is opened and open, and through a drag.
    #[test]
    fn no_move_replays_without_a_menu_or_a_drag() {
        use std::cell::{Cell, RefCell};
        let read = || {
            (
                sketch::PREFIX_REPLAYS.with(Cell::get),
                sketch::TIP_REPLAYS.with(Cell::get),
            )
        };
        let counts: RefCell<Vec<(usize, usize)>> = RefCell::new(Vec::new());
        let mut steps: Vec<Step<f64>> = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.03, 0.0),
            line_to(0.03, 0.02),
            line_to(0.01, 0.03),
            line_to(0.0, 0.02),
            Step::LineTo(Target::Start),
        ];
        let mut draw = |ui: &mut egui::Ui| {
            let before = read();
            let _ = path_steps_ui(
                ui,
                "probe",
                Tol::witness(),
                &mut crate::widgets::WrittenIn(Notation::CANONICAL),
                &mut steps,
            );
            let after = read();
            counts
                .borrow_mut()
                .push((after.0 - before.0, after.1 - before.1));
        };
        let _ = crate::pane::headless::painted_after_clicking_in(&[(GLYPH_HANDLE, 2)], &mut draw);
        let menu = counts.take();
        crate::pane::headless::dragged_between((GLYPH_HANDLE, 1), (GLYPH_HANDLE, 4), &mut draw);
        let drag = counts.take();
        eprintln!("per frame (move replays, tip replays): menu {menu:?}, drag {drag:?}");
        assert_eq!(menu[0].0, 0, "laid out, no menu: no move replay: {menu:?}");
        assert_eq!(
            drag[0].0 + drag[1].0,
            0,
            "no drag yet: no move replay: {drag:?}"
        );
        assert!(
            menu.iter().chain(&drag).all(|&(moves, _)| moves <= 3),
            "a live menu or drag replays the list once and each candidate once: {menu:?} {drag:?}"
        );
        assert!(
            menu.iter().any(|&(moves, _)| moves > 0),
            "premise: the menu was asked"
        );
        assert!(
            drag.iter().any(|&(moves, _)| moves > 0),
            "premise: the drag was asked"
        );
    }

    /// Every number of `step` scaled past what millimetres can say, so
    /// each length or angle draws the no-reading marker; `None` for a
    /// step with a number that marker cannot stand for (a scalar).
    fn past_millimetres(step: Step<f64>) -> Option<Step<f64>> {
        const HUGE: f64 = 1.0e308;
        let far = Point2::new(HUGE, HUGE);
        Some(match step {
            Step::Start(_) => Step::Start(far),
            Step::At(_) => Step::At(far),
            Step::FarEndTo(_) => Step::FarEndTo(far),
            Step::Angle(_) => Step::Angle(HUGE),
            Step::Turn(_) => Step::Turn(HUGE),
            Step::Line(_) => Step::Line(HUGE),
            Step::LineToCoordinate { axis, .. } => Step::LineToCoordinate { axis, at: HUGE },
            Step::Fillet { .. } => Step::Fillet { radius: HUGE },
            Step::LineTo(Target::Point(_)) => Step::LineTo(Target::Point(far)),
            Step::ArcTo(ArcData::End {
                target: Target::Point(_),
            }) => Step::ArcTo(ArcData::End {
                target: Target::Point(far),
            }),
            Step::ArcOnto(DirectedTarget::Point { .. }) => Step::ArcOnto(DirectedTarget::Point {
                p: far,
                dir: Direction::Angle(HUGE),
            }),
            Step::EllipseTo { winding, .. } => Step::EllipseTo {
                c: far,
                along: pncad::geom_core::Vec2::new(HUGE, HUGE),
                factor: HUGE,
                winding,
                target: Target::Point(far),
            },
            Step::Circle { .. } => Step::Circle {
                centre: far,
                radius: HUGE,
            },
            Step::Ellipse { .. } => Step::Ellipse {
                centre: far,
                along: pncad::geom_core::Vec2::new(HUGE, HUGE),
                a: HUGE,
                b: HUGE,
            },
            Step::Rectangle { .. } => Step::Rectangle {
                centre: far,
                width: HUGE,
                height: HUGE,
            },
            _ => return None,
        })
    }

    /// **doors are asked exactly where the step
    /// holds a value**, for every verb's fresh step, every target and
    /// arc form a value-less step can take, and every kind again with
    /// each number past millimetres' reach (the marker alone). Whether
    /// the step holds a value is the document's slot walk
    /// (`HeldStep::args`), not the row's drawing. A row asks its doors
    /// where the menu says `NO_DOORS` ([`crate::widgets::WrittenIn`]
    /// has none).
    #[test]
    fn doors_are_asked_exactly_where_a_step_holds_a_value() {
        use pncad::profile::ArcData;
        let mm = Notation {
            length: pncad::quantity::MM,
            angle: pncad::quantity::DEG,
        };
        let mut kinds: Vec<Step<f64>> = sketch::offered_verbs()
            .map(|&verb| sketch::fresh_step(verb))
            .collect();
        kinds.extend([
            Step::LineTo(Target::Start),
            Step::LineTo(Target::StartArriving),
            Step::ArcTo(ArcData::End {
                target: Target::Start,
            }),
            Step::ArcOnto(DirectedTarget::Start {
                dir: Direction::Angle(1.0),
            }),
            Step::ArcOnto(DirectedTarget::Start {
                dir: Direction::Toward { dx: 0.0, dy: 1.0 },
            }),
            Step::ArcOnto(DirectedTarget::StartArriving),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Start,
                b: 0.5,
            }),
        ]);
        let marked: Vec<Step<f64>> = kinds.iter().copied().filter_map(past_millimetres).collect();
        let mut bad = Vec::new();
        let mut asked_count = 0;
        for (step, marker) in kinds
            .iter()
            .map(|&step| (step, false))
            .chain(marked.iter().map(|&step| (step, true)))
        {
            let holds = !sketch::HeldStep::fresh(step, Notation::CANONICAL, &|_| None)
                .expect("lowers")
                .args()
                .is_empty();
            let mut steps = vec![Step::Start(Point2::new(0.0, 0.0)), step];
            let painted =
                crate::pane::headless::painted_after_clicking_in(&[(GLYPH_HANDLE, 1)], |ui| {
                    let _ = path_steps_ui(
                        ui,
                        "probe",
                        Tol::witness(),
                        &mut crate::widgets::WrittenIn(mm),
                        &mut steps,
                    );
                });
            let asked = painted.contains(super::NO_DOORS);
            asked_count += usize::from(asked);
            if marker && !painted.contains(" reading") {
                bad.push(format!(
                    "premise: {step:?} past millimetres draws no marker"
                ));
            }
            if asked != holds {
                bad.push(format!(
                    "{step:?} (marker {marker}): holds a value {holds}, doors asked {asked}"
                ));
            }
        }
        eprintln!(
            "{} kinds, {} marker kinds, doors asked on {asked_count}",
            kinds.len(),
            marked.len()
        );
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// **A move breaking a step before a row shown as written is greyed**:
    /// the round-2 filleted chain with row 4 (side 2's heading) written,
    /// and the fillet of side 1 moved a place later, which the rows before
    /// the written one no longer build.
    #[test]
    fn a_move_breaking_a_step_before_a_written_row_is_greyed() {
        let tol = Tol::witness();
        let rows: Vec<Option<Step<f64>>> = filleted_chain().into_iter().map(Some).collect();
        let before = &rows[..4];
        let flat = |rows: &[Option<Step<f64>>]| -> Vec<Step<f64>> {
            rows.iter().flatten().copied().collect()
        };
        let now = sketch::open_prefix(&flat(before), tol)
            .min(sketch::replayable_prefix(&flat(&rows), tol));
        let moved_before = moved(before, (2, 3));
        eprintln!(
            "written at row 4: the rows before it build {now} of 4, moved {}; the whole list {} then {}",
            sketch::replayable_prefix(&moved_before, tol),
            sketch::replayable_prefix(&flat(&rows), tol),
            sketch::replayable_prefix(&moved(&rows, (2, 3)), tol),
        );
        assert!(
            super::move_refused(before, (2, 3), (now, sketch::open_prefix), tol).is_some(),
            "the move breaks a step before the written row, and the whole list then builds 2 of 9"
        );
    }

    /// **the lane's move-check test starts on a list
    /// already refused.** `start at, line to, line to` of fresh rows is
    /// two `line to (0.01, 0)`: the second is a leg of no length, so the
    /// list builds two steps, and "two `line to`s trade" swaps two
    /// equal rows, which cannot be refused.
    #[test]
    fn the_lanes_fresh_rows_are_refused_at_step_two() {
        let steps: Vec<Step<f64>> = (0..3).map(fresh_row).collect();
        assert_eq!(sketch::replayable_prefix(&steps, Tol::witness()), 2);
        assert!(
            sketch::same_step(&steps[1], &steps[2]),
            "the two rows are one step"
        );
    }

    /// **The same move before a written row is greyed or offered by what
    /// the written row decides.** The rows before it, `start at (30, 0)
    /// mm, head at 0°, fillet 6 mm, anchor side at (60, 20) mm`, and the
    /// fillet moved a place later, are the same both times. Written
    /// `head at 90°` next, the fillet builds and the whole path builds 8,
    /// then 2: the move breaks it and is greyed. Written `head at 0°`,
    /// parallel to the first side, the fillet has no corner and the
    /// whole path builds 2 before and after: the move breaks nothing and
    /// is offered. No reading of the rows before alone can answer both,
    /// so the check reads what the whole path builds.
    #[test]
    fn the_same_move_before_a_written_row_is_greyed_or_offered_by_the_whole_path() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let tol = Tol::witness();
        let p = Point2::new;
        let fillet = Step::Fillet { radius: 0.006 };
        let before: Vec<Option<Step<f64>>> = [
            Step::Start(p(0.03, 0.0)),
            Step::Angle(0.0),
            fillet,
            Step::At(p(0.06, 0.02)),
        ]
        .into_iter()
        .map(Some)
        .collect();
        let judge = |written: Step<f64>| {
            let mut rows = before.clone();
            rows.push(Some(written));
            rows.extend(
                [
                    fillet,
                    Step::At(p(0.03, 0.04)),
                    Step::Angle(PI),
                    fillet,
                    Step::CloseTo,
                ]
                .into_iter()
                .map(Some),
            );
            let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
            let whole_now = sketch::replayable_prefix(&whole, tol);
            let after = sketch::replayable_prefix(&moved(&rows, (2, 3)), tol);
            let open: Vec<Step<f64>> = before.iter().flatten().copied().collect();
            let now = sketch::open_prefix(&open, tol).min(whole_now);
            let got = super::move_refused(&before, (2, 3), (now, sketch::open_prefix), tol);
            (whole_now, after, got)
        };
        let (builds, then, got) = judge(Step::Angle(FRAC_PI_2));
        assert_eq!(
            (builds, then),
            (8, 2),
            "premise: written 90°, the move breaks the path"
        );
        assert!(got.is_some(), "written 90°: the move is greyed");
        let (builds, then, got) = judge(Step::Angle(0.0));
        assert_eq!(
            (builds, then),
            (2, 2),
            "premise: written 0°, the path is refused already"
        );
        assert_eq!(got, None, "written 0°: the move is offered");
    }

    /// **A repair whose rows end on a refusal only the written row
    /// settles is offered.** `start at, line to (30, 0) mm, cusp, line
    /// 10 mm, line to (20, 20) mm`, then `line to (20, 30) mm` written:
    /// the list is refused at the written row (5), which runs straight on
    /// from the row before it. Moving that row up before the cusp repairs
    /// it, building 7, though the open replay of the five moved rows
    /// refuses the cusp's leg, doubling back over the leg before it, at
    /// their end, and the written row takes it off again. The open end's
    /// refusal is not counted, so the repair is not greyed.
    #[test]
    fn a_repair_ending_on_a_refusal_the_written_row_settles_is_offered() {
        let tol = Tol::witness();
        let p = Point2::new;
        let rows: Vec<Option<Step<f64>>> = [
            Step::Start(p(0.0, 0.0)),
            line_to(0.03, 0.0),
            Step::Cusp,
            Step::Line(0.01),
            line_to(0.02, 0.02),
            line_to(0.02, 0.03),
            Step::Angle(core::f64::consts::FRAC_PI_2),
        ]
        .into_iter()
        .map(Some)
        .collect();
        let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
        let whole_now = sketch::replayable_prefix(&whole, tol);
        let after = sketch::replayable_prefix(&moved(&rows, (4, 2)), tol);
        assert_eq!(
            (whole_now, after),
            (5, 7),
            "premise: the move repairs the path"
        );
        let before = &rows[..5];
        let open: Vec<Step<f64>> = before.iter().flatten().copied().collect();
        let now = sketch::open_prefix(&open, tol).min(whole_now);
        assert_eq!(
            super::move_refused(before, (4, 2), (now, sketch::open_prefix), tol),
            None,
            "the repair is offered"
        );
    }

    /// **A move ending the rows before a written one on a leg doubling back
    /// is let through, in the README's open-end class.** `start at, line to
    /// (0, 20) mm, line to (30, 20) mm, line to (0, 0) mm, line to (0, 20)
    /// mm`, then `tangent` and `line 10 mm` written. Moving the second row
    /// a place later leaves the last row before the written one doubling
    /// straight back over the leg before it: the whole path builds 9, then
    /// 4. The open replay raises that refusal at its last row, where it
    /// cannot tell it from one the written row would settle, so the move is
    /// offered, and its break is that class's: the row before the written
    /// one, refused on its geometry at the open end.
    #[test]
    fn a_leg_doubling_back_before_a_written_row_is_let_through_at_the_open_end() {
        let tol = Tol::witness();
        let rows: Vec<Option<Step<f64>>> = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.0, 0.02),
            line_to(0.03, 0.02),
            line_to(0.0, 0.0),
            line_to(0.0, 0.02),
            Step::Tangent,
            Step::Line(0.01),
            Step::Tangent,
            Step::Fillet { radius: 0.004 },
        ]
        .into_iter()
        .map(Some)
        .collect();
        let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
        let moved_whole = moved(&rows, (1, 2));
        let (whole_now, after) = (
            sketch::replayable_prefix(&whole, tol),
            sketch::replayable_prefix(&moved_whole, tol),
        );
        assert_eq!(
            (whole_now, after),
            (9, 4),
            "premise: the move breaks the path at 4"
        );
        let w = 5;
        let before = &rows[..w];
        let open: Vec<Step<f64>> = before.iter().flatten().copied().collect();
        let now = sketch::open_prefix(&open, tol).min(whole_now);
        assert_eq!(
            super::move_refused(before, (1, 2), (now, sketch::open_prefix), tol),
            None,
            "the move is let through"
        );
        let refused = pncad::profile::path::program::replay_open(&moved_whole[..w], tol)
            .expect_err("the moved rows before the written one refuse");
        assert!(
            after + 1 == w
                && matches!(
                    refused.kind,
                    pncad::profile::path::program::ReplayErrorKind::Path(_)
                )
                && refused.raised_at() + 1 >= w,
            "the open-end class: the row before the written one, a geometric refusal raised \
             at the last row: {refused:?}"
        );
    }

    /// The delta-5 review's pool: [`pool`] widened with a leg that may
    /// run straight on, a tangent arc, a heading by direction, a second
    /// anchor and a short leg by length, so the zone test meets more
    /// ways a written row can decide a step before it.
    fn reviewer5_pool() -> Vec<Option<Step<f64>>> {
        let p = Point2::new;
        let mut pool = pool();
        pool.extend([
            Some(Step::LineTo(Target::Point(p(0.05, 0.0)))),
            Some(Step::ArcTo(ArcData::End {
                target: Target::Point(p(0.0, 0.03)),
            })),
            Some(Step::Toward { dx: 0.0, dy: 1.0 }),
            Some(Step::At(p(0.0, 0.02))),
            Some(Step::Line(0.002)),
            Some(Step::Fillet { radius: 0.002 }),
        ]);
        pool
    }

    /// **Every move offered before a row shown as written either keeps
    /// what the whole list builds, or breaks it in a class the README
    /// names** — at the written row or past it ("what the move does to
    /// the written row and the rows after it"), or at a fillet whose
    /// arrival the rows from the written one on decide. No move that
    /// keeps the whole list's prefix is greyed. Over the lane's lists
    /// and 1500 lists drawn from a wider pool, every place a written row
    /// could stand (its step known here, as an evaluation knows it).
    #[test]
    fn reviewer5_every_let_through_before_a_written_row_is_a_disclosed_class() {
        let tol = Tol::witness();
        let mut lists = hand_lists();
        lists.extend(sampled_lists(400, 0x9161_0005));
        let wide = reviewer5_pool();
        let mut state = 0x9161_5005_u64;
        let mut next = move |n: usize| -> usize {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(state >> 33).expect("fits") % n
        };
        for _ in 0..1500 {
            let len = 4 + next(4);
            lists.push(
                (0..len)
                    .map(|i| {
                        if i == 0 && next(10) < 7 {
                            wide[0]
                        } else {
                            wide[next(wide.len())]
                        }
                    })
                    .collect(),
            );
        }
        let (mut judged, mut at_or_past, mut fillet_bound_later) = (0, 0, 0);
        let mut at_the_open_end = 0;
        let (mut undisclosed, mut greyed_keeping) = (Vec::new(), Vec::new());
        for rows in &lists {
            let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
            let whole_now = sketch::replayable_prefix(&whole, tol);
            for written in 1..rows.len() {
                if rows[written].is_none() {
                    continue;
                }
                let before = &rows[..written];
                let w = before.iter().flatten().count();
                let steps: Vec<Step<f64>> = before.iter().flatten().copied().collect();
                let now = sketch::open_prefix(&steps, tol).min(whole_now);
                for from in (0..written).filter(|&from| rows[from].is_some()) {
                    for to in (0..written).filter(|&to| to != from) {
                        judged += 1;
                        let got = super::move_refused(
                            before,
                            (from, to),
                            (now, sketch::open_prefix),
                            tol,
                        );
                        let moved_whole = moved(rows, (from, to));
                        let after = sketch::replayable_prefix(&moved_whole, tol);
                        let say = || {
                            format!(
                                "{rows:?}, row {written} written (step {w}), move {from}->{to}: \
                                 {got:?}; the whole list builds {whole_now} then {after}"
                            )
                        };
                        if got.is_some() && after >= whole_now {
                            greyed_keeping.push(say());
                        }
                        if got.is_none() && after < whole_now {
                            if after >= w {
                                at_or_past += 1;
                            } else if matches!(moved_whole[after], Step::Fillet { .. }) {
                                fillet_bound_later += 1;
                            } else if after + 1 == w
                                && matches!(
                                    pncad::profile::path::program::replay_open(&moved_whole[..w], tol),
                                    Err(error) if matches!(
                                        error.kind,
                                        pncad::profile::path::program::ReplayErrorKind::Path(_)
                                    ) && error.raised_at() + 1 >= w
                                )
                            {
                                // The README's open-end class: the row
                                // before the written one refused on its
                                // geometry, raised at the open end.
                                at_the_open_end += 1;
                            } else {
                                undisclosed.push(say());
                            }
                        }
                    }
                }
            }
        }
        eprintln!(
            "{} lists, {judged} moves before a written row; let through: {at_or_past} breaking \
             at or past the written row, {fillet_bound_later} at a fillet, {at_the_open_end} at \
             the open end, {} in no disclosed class; {} greyed that keep the whole list's prefix",
            lists.len(),
            undisclosed.len(),
            greyed_keeping.len()
        );
        for line in undisclosed.iter().take(6) {
            eprintln!("undisclosed: {line}");
        }
        for line in &greyed_keeping {
            eprintln!("greyed, keeping: {line}");
        }
        assert!(
            undisclosed.is_empty() && greyed_keeping.is_empty(),
            "{} let through in no disclosed class, {} greyed keeping the prefix, of {judged}",
            undisclosed.len(),
            greyed_keeping.len()
        );
    }

    /// **delta-5 review (claim 1): a move before a row shown as written
    /// that keeps what the whole path builds is not greyed.** `start at,
    /// line to (30, 0) mm, tangent, fillet 4 mm, anchor side at (30, 10)
    /// mm`, then `line to (30, 20) mm` shown as written. The whole path is
    /// refused at the fillet (step 3): its arrival, which the written row
    /// ends, starts past where the fillet would meet it. Moving the fillet
    /// a place later leaves the path refused at step 3, building just as
    /// much (the rule offers it), yet the rows before the written one,
    /// replayed open, build all five as they stand and the check greys the
    /// move.
    #[test]
    fn reviewer5_a_move_keeping_the_whole_paths_prefix_before_a_written_row_is_offered() {
        let tol = Tol::witness();
        let rows: Vec<Option<Step<f64>>> = vec![
            Some(Step::Start(Point2::new(0.0, 0.0))),
            Some(line_to(0.03, 0.0)),
            Some(Step::Tangent),
            Some(Step::Fillet { radius: 0.004 }),
            Some(Step::At(Point2::new(0.03, 0.01))),
            Some(line_to(0.03, 0.02)),
        ];
        let whole: Vec<Step<f64>> = rows.iter().flatten().copied().collect();
        let (now, after) = (
            sketch::replayable_prefix(&whole, tol),
            sketch::replayable_prefix(&moved(&rows, (3, 4)), tol),
        );
        assert!(
            after >= now,
            "premise: the whole path builds {now} then {after}"
        );
        let before = &rows[..5];
        let open: Vec<Step<f64>> = before.iter().flatten().copied().collect();
        let got = super::move_refused(
            before,
            (3, 4),
            (
                sketch::open_prefix(&open, tol).min(now),
                sketch::open_prefix,
            ),
            tol,
        );
        assert_eq!(
            got, None,
            "the whole path builds {now} then {after}, yet the move is greyed"
        );
    }
}
