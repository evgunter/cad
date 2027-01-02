//! The Properties pane: what the current selection is, and the slot,
//! variable and instance fields that edit it.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;
use pncad::document::{
    BoundShape, Claim, Dimension, Doc, Evaluation, Formula, FreeVar, HeldNodes, MateRef, Node,
    OperandSlot, ProfileProgram, RecipeNodeId, Said, Sentence, SlotId, Speaker, ThreadName, VarId,
    VarName,
};
use pncad::quantity::UnitDef;
use pncad::select::Resolution;

use crate::app::ViewerBehavior;
use crate::display::free_move_check;
use crate::drafts::{
    Asked, AskedField, EntryField, NameDraft, NoNumber, PlacementField, RenameDraft, VariableFocus,
};
use crate::forms::FieldWriting;
use crate::frame::Tone;
use crate::nodes::PickedName;
use crate::nodes::Settled;
use crate::props::{self, Notation, SlotDriver, SlotRow, SlotValue, VariableRow};
use crate::session::{
    NamingEntry, RangeTarget, Refusal, Selection, SessionOp, Standing, ValueGestureName,
};
use crate::sizes::{LengthEntry, LengthReads, LengthRow, SizeRow, SizeTo, ThreadsOf, ThreadsRow};
use crate::theme::Theme;
use crate::tools::{Edited, ToolKind};
use crate::widgets::{
    CANCEL, DoorPicked, FieldRoom, FieldShowing, FieldVocabulary, ProbeOps, UNIT_PICKER_WIDTH,
    commit_row, delete_button, form_door, free_move_gesture, pick_unit, unit_choices,
    value_field_ops, value_gesture, vec3_row_ops,
};

/// What the door that opens the add-variable form says.
pub(crate) const NEW_VARIABLE: &str = "New variable…";

/// Why `Add to the product` is greyed on a node its run gave no value.
pub(crate) const PRODUCT_WAITS_FOR_A_VALUE: &str =
    "it did not evaluate, so it has no body to add: its status says why";

/// Why `Add to the product` is greyed on a body the picture does not
/// draw (an operation reads it, and is drawn in its place).
pub(crate) const PRODUCT_WAITS_FOR_A_PICTURE: &str =
    "an operation reads it, so the product has its body through that operation";

/// The label on a listed mate's remove button.
pub(crate) const REMOVE_CONSTRAINT: &str = "remove";

/// The label on the button that opens a placement's editor.
pub(crate) const EDIT_PLACEMENT: &str = "edit placement";

/// What [`EDIT_PLACEMENT`] says on hover: a person who wants a mate looks
/// for the word.
pub(crate) const EDITS_PLACEMENT: &str =
    "where this copy stands: mates to other parts, offsets and turns";

/// The label on the button that opens a datum's editor, in the words of
/// that editor's own line ([`crate::placement::PlacementEditor::prompt`]).
pub(crate) const EDIT_DATUM: &str = "edit datum";

/// What [`EDIT_DATUM`] says on hover, as [`EDITS_PLACEMENT`] does.
pub(crate) const EDITS_DATUM: &str =
    "where this datum stands: mates to what it meets, offsets and turns";

/// The width of the selected node's name, which is its label field.
const LABEL_FIELD_WIDTH: f32 = 160.0;

/// The room between a label field's edge and its text.
const LABEL_FIELD_MARGIN: egui::Margin = egui::Margin::symmetric(4, 2);

/// How many of a body's copies are listed under its name before they
/// fold into one row that opens them.
const COPIES_LISTED: usize = 4;

/// What the inspector says of a selected variable, whose row is where
/// it is edited.
pub(crate) const VARIABLE_EDITED_BELOW: &str =
    "its value is edited on its row in the Variables pane";

/// What the inspector says of a selected table of threads, whose rows the
/// Variables pane lists and no field of the window edits.
pub(crate) const TABLE_EDITED_BY_A_SCRIPT: &str =
    "its threads are listed in the Variables pane, and a script can redefine it";

/// What the door that opens the form for a new thread's size says.
pub(crate) const NEW_SIZE: &str = "New thread size…";

/// What that form's commit says.
pub(crate) const NEW_SIZE_COMMIT: &str = "Create size";

/// That form's name field.
const NEW_SIZE_FIELD: &str = "new_size_name";

/// What a table's rows are folded under.
pub(crate) const THREADS_OF_A_TABLE: &str = "Its threads";

/// How tall the list of a table's threads opens, in points: the coarse
/// table whole.
const SIZES_TALL: f32 = 640.0;

/// A size's choice that is no row of its table.
pub(crate) const WRITTEN_OUT: &str = "written out";

/// What [`WRITTEN_OUT`] does.
const WRITTEN_OUT_HOVER: &str =
    "its diameter and pitch as numbers of its own, which start at the ones it has";

/// Why [`WRITTEN_OUT`] is withheld.
const WRITTEN_OUT_WAITS: &str =
    "its table does not have it, so it has no diameter or pitch to write out";

/// What the folded display section is headed.
pub(crate) const DISPLAY: &str = "Display";

/// What the rename field's commit button says.
pub(crate) const RENAME_COMMIT: &str = "Rename";

/// What the add-variable form's commit button says: what it makes, so
/// it reads apart from every other commit on screen.
pub(crate) const NEW_VARIABLE_COMMIT: &str = "Create variable";

impl ViewerBehavior<'_> {
    /// **What the pane edits, and nothing else** ([`Edited`]): the open
    /// tool ([`Self::open_tool_ui`]), and under it the selected node's
    /// failure where it failed; or, with no tool open, the selection
    /// ([`Self::selection_ui`]). The part chooser is a window of its
    /// own. What can be made is the create bar's (`pane::create`), and
    /// the document's variables are their own pane
    /// ([`Self::variables_pane_ui`]).
    pub(crate) fn properties_ui(&mut self, ui: &mut egui::Ui) {
        // The room the hold reserves (`pane::hold`) heads the pane: the
        // open tool's lines that change are blocks of their own, as
        // what is said about the selection is, so a pointer on one is
        // held when another above it arrives, leaves or wraps.
        super::hold::reserved(ui);
        let from = self.ops.len();
        let edited = self.tools.edited(self.session.selection());
        if edited != Edited::Tool(ToolKind::Place) {
            self.drafts.sync_placement_door(None);
        }
        match &edited {
            Edited::Tool(tool) => {
                self.open_tool_ui(ui, *tool);
                self.failure_under_tool_ui(ui);
            }
            Edited::Selection(selection) => self.selection_ui(ui, selection),
        }
        self.add_part_ui(ui);
        super::hold::settle(ui, &edited, self.tools.edited_node());
        // **A Delete goes after the pane's other ops**: it is drawn above
        // the fields, but the click on it is what takes the keyboard from
        // one, whose entry the person made first (the sort is stable).
        if let Some(asked) = self.ops.get_mut(from..) {
            asked.sort_by_key(|op| matches!(op, SessionOp::DeleteNode { .. }));
        }
    }

    /// **The selected node's failure under an open tool**: its name, what
    /// is shown in its place, and its status, with the offers it carries,
    /// and nothing that edits it. Nothing where the node did not fail. This pane is the one
    /// place a failure is read whole (GUI-DESIGN G6).
    fn failure_under_tool_ui(&mut self, ui: &mut egui::Ui) {
        let Standing::Node {
            node,
            present: true,
        } = self.session.standing()
        else {
            return;
        };
        if self.failed_row(node).is_none() {
            return;
        }
        let name = crate::nodes::node_label(self.session.doc(), node, self.session.part_files());
        super::hold::block(ui, "failed name", |ui| {
            ui.separator();
            ui.strong(name);
        });
        self.stand_in_ui(ui);
        self.node_status_ui(ui, node, false);
    }

    /// **The inspector of `selection`**, top to bottom: its name, status
    /// and Delete; the acts that take it; what edits it
    /// ([`EditSurface`]); then, folded, what it reads and what reads it,
    /// and its display.
    fn selection_ui(&mut self, ui: &mut egui::Ui, selection: &Selection) {
        // First the selection's name and verdict, then its status, then
        // its Delete.
        let standing = self.session.standing();
        super::hold::block(ui, "name", |ui| self.standing_ui(ui, &standing));
        self.stands_ui(ui);
        self.stand_in_ui(ui);
        // Under the node's name, above everything that edits it: what
        // its run said, the one place a failure is put into words.
        // Its status draws each of its pieces as a block of its own
        // (`pane::status::status_ui`).
        if let Standing::Node {
            node,
            present: true,
        } = &standing
        {
            let editor = crate::sketch::held_written(self.session.committed_doc(), *node).is_ok();
            self.node_status_ui(ui, *node, editor);
        }
        // On a row of its own, so it is whole in a narrow pane.
        super::hold::block(ui, "delete", |ui| {
            if let Standing::Node {
                node,
                present: true,
            } = &standing
                && delete_button(
                    ui,
                    self.session,
                    *node,
                    crate::widgets::DeleteDrawn::UnderTheName,
                )
            {
                self.ops.push(SessionOp::DeleteNode { node: *node });
            }
        });
        // The acts that take the selection, each live only while it
        // would produce something: Extrude and Revolve on a profile,
        // the product's door, the steps a placed copy offers. The
        // product's and the copy's each draw their sentence and their
        // act as blocks apart.
        super::hold::block(ui, "outline_acts", |ui| self.outline_acts_ui(ui));
        self.product_ui(ui);
        self.placement_ui(ui);
        match selection {
            Selection::None => {
                ui.weak("select a feature");
            }
            Selection::Node(_) | Selection::Body(_) => {
                if let Some(node) = selection.node(self.session.doc()) {
                    // `live()`: a deleted node has no surface because it
                    // has no node, and the header has already said which.
                    if standing.live() {
                        let surface = self.edit_surface(node);
                        self.edit_surface_ui(ui, node, surface);
                    }
                    self.relations_ui(ui, node);
                }
            }
            // The surface of the feature that MADE the picked entity —
            // the node `slot_rows` itself answered for, so the rows
            // shown and the node an edit lands on are one answer. A
            // pick is a way of reaching that feature, which is what
            // G3's click-to-select is for, and an edge reaches it the
            // same way a face does. The placement drawn is the one the
            // ray met ([`Selection::seat_node`]), where that is another.
            // The document may not hold that feature: an entity stands by
            // the landed run, which outlives a deletion, and a face of a
            // placed part is its part's. There is then no feature here to
            // edit or to say anything of, and the placement is still this
            // document's to edit.
            Selection::Face(_) | Selection::Edge(_) | Selection::Vertex(_) => {
                if let Some(feature) = selection.node(self.session.doc())
                    && standing.live()
                {
                    let held = self.session.committed_doc().node(feature).is_some();
                    if held {
                        let surface = self.edit_surface(feature);
                        self.edit_surface_ui(ui, feature, surface);
                    }
                    if selection.seat_node() != Some(feature) {
                        self.placement_editing_ui(ui);
                    }
                    if held {
                        self.relations_ui(ui, feature);
                    }
                }
            }
            // A variable is edited on its own row in the Variables
            // pane: the inspector names it, and the header above says,
            // for an undeclared variable, that nothing is selected
            // ([`standing_verdict`]).
            Selection::Variable(var) => {
                if standing.live() {
                    let kind = self.session.doc().var(*var).map(pncad::document::Var::kind);
                    ui.weak(match kind {
                        Some(pncad::document::VarKind::ThreadTable) => TABLE_EDITED_BY_A_SCRIPT,
                        _ => VARIABLE_EDITED_BELOW,
                    });
                }
            }
        }
        if let Some(node) = selection.node(self.session.doc()) {
            self.display_fold_ui(ui, node);
        }
    }

    /// **Where the selected body stands, and where each of its copies
    /// does** ([`crate::spaces`]), in a fixed place under its name. Each
    /// copy's line names the copy as a link to it. The lines are blocks
    /// of their own: what shares the space changes when the document
    /// does, under a pointer that rests on a row below.
    fn stands_ui(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.doc();
        let node = self
            .session
            .selection()
            .seat_node()
            .filter(|&node| doc.node(node).is_some());
        let line = node.and_then(|node| {
            let stands = crate::spaces::Stands::of(doc, node)?;
            Some(stands.line(doc, &self.toggles.groups, node))
        });
        let copies = node.map_or_else(Vec::new, |node| crate::spaces::copies(doc, node));
        let mut followed = super::hold::block(ui, "stands", |ui| {
            line.and_then(|line| crate::widgets::sentence(ui, &line, doc, None))
        });
        let mut listed = |ui: &mut egui::Ui| {
            for (copy, said) in &copies {
                let at = super::hold::block(ui, ("copy stands", copy), |ui| {
                    crate::widgets::sentence(ui, said, doc, None)
                });
                followed = followed.take().or(at);
            }
        };
        if copies.len() > COPIES_LISTED {
            // The fold's own row is held with what it folds.
            super::hold::block(ui, "copies fold", |ui| {
                crate::widgets::fold(ui, format!("{} copies", copies.len()))
                    .id_salt("copies stand")
                    .show(ui, listed);
            });
        } else {
            listed(ui);
        }
        self.ops.extend(followed.map(SessionOp::Follow));
    }

    /// **What the picture shows of the selection in place of what**
    /// ([`crate::pickindex::InPlace`]), where the selection is a stand-in
    /// or a node one stands in for: the picture's own words, each node
    /// named a link to it.
    fn stand_in_ui(&mut self, ui: &mut egui::Ui) {
        let doc = self.session.doc();
        let node = self.session.selection().seat_node();
        let said: Vec<_> = self
            .index
            .zip(node)
            .map(|(index, node)| {
                index
                    .shown_in_place(self.unseen_display)
                    .into_iter()
                    .filter(|one| one.node == node || one.readers.contains(&node))
                    .filter_map(|one| one.said(doc))
                    .collect()
            })
            .unwrap_or_default();
        for (k, said) in said.iter().enumerate() {
            let followed = super::hold::block(ui, ("stand-in", k), |ui| {
                crate::widgets::sentence(ui, said, doc, None)
            });
            self.ops.extend(followed.map(SessionOp::Follow));
        }
    }

    /// **The Variables pane**: the document's variables, each its own
    /// row ([`Self::variables_ui`]), the named sources, the tables of
    /// threads and the sizes in them, and the door to a new variable. It reads the document, never the selection, so
    /// it does not move when the selection changes.
    pub(crate) fn variables_pane_ui(&mut self, ui: &mut egui::Ui) {
        ui.strong(crate::app::VARIABLES_TAB_TITLE);
        self.variables_ui(ui);
        for row in crate::props::source_rows(self.session.doc()) {
            self.source_row_ui(ui, &row);
        }
        // The tables last: one that is open is long, and is never edited.
        let mut threads = crate::sizes::threads_rows(self.session.doc());
        if !crate::sizes::mutant("sort") {
            threads.sort_by_key(|row| matches!(row.of, ThreadsOf::Table { .. }));
        }
        for row in threads {
            ui.scope_builder(row_scope(row.var), |ui| self.threads_row_ui(ui, &row));
        }
        if self.drafts.new_variable_open || self.drafts.new_size_open {
            self.add_variable_ui(ui);
            self.add_size_ui(ui);
            return;
        }
        // The two doors on one line, so the pane keeps its height.
        crate::widgets::row(ui, |ui| {
            if form_door(ui, NEW_VARIABLE, &mut self.drafts.new_variable_open) {
                crate::widgets::open_door(ui.ctx(), egui::Id::new(NEW_VARIABLE_FIELD));
            }
            if form_door(ui, NEW_SIZE, &mut self.drafts.new_size_open) {
                crate::widgets::open_door(ui.ctx(), egui::Id::new(NEW_SIZE_FIELD));
            }
        });
    }

    /// **The row of a table of threads or of a size**: its name, which
    /// selects it, then a table's rows behind a fold, or what a size is
    /// and can be.
    fn threads_row_ui(&mut self, ui: &mut egui::Ui, row: &ThreadsRow) {
        let name = crate::nodes::spelled_var(&row.label);
        let follow = SessionOp::Follow(Selection::Variable(row.var));
        match &row.of {
            ThreadsOf::Table { source, rows } => {
                if crate::widgets::message_link(ui, format!("{name} = {}", row.said)).clicked() {
                    self.ops.push(follow);
                }
                crate::widgets::fold(ui, THREADS_OF_A_TABLE)
                    .id_salt(("threads", row.var.full().to_string()))
                    .show(ui, |ui| {
                        crate::widgets::message(ui, source.as_str());
                        for row in rows {
                            crate::widgets::message(ui, row.said.as_str());
                        }
                    });
            }
            ThreadsOf::Size(size) => {
                crate::widgets::row(ui, |ui| {
                    if crate::widgets::message_link(ui, format!("{name} =")).clicked() {
                        self.ops.push(follow);
                    }
                    self.size_choice_ui(ui, row.var, size);
                });
                crate::widgets::message(ui, size.after.as_str());
                for length in &size.written {
                    self.size_length_ui(ui, row.var, length);
                }
            }
        }
    }

    /// **What a size is, as a choice**: a row of its table, or
    /// [`WRITTEN_OUT`], which keeps the lengths it has and gives them
    /// fields.
    fn size_choice_ui(&mut self, ui: &mut egui::Ui, var: VarId, size: &SizeRow) {
        let shown = size.row.as_ref().map_or(WRITTEN_OUT, ThreadName::as_str);
        let salt = ("size", var.full().to_string());
        let mut to = None;
        let combo = crate::widgets::combo(ui, salt, shown, UNIT_PICKER_WIDTH);
        crate::widgets::tall_list(ui, combo, SIZES_TALL, |ui| {
            for offered in &size.offered {
                let held = size.row.as_ref() == Some(&offered.name);
                if ui.selectable_label(held, offered.said.as_str()).clicked() {
                    to = Some(SizeTo::Row(offered.name.clone()));
                }
            }
            // A name that its table lacks has no lengths to write out.
            let has = (size.row.as_ref()).is_none_or(|row| {
                crate::sizes::mutant("has")
                    || size.offered.iter().any(|offered| offered.name == *row)
            });
            let option = ui
                .add_enabled_ui(has, |ui| {
                    ui.selectable_label(size.row.is_none(), WRITTEN_OUT)
                })
                .inner
                .on_hover_text(WRITTEN_OUT_HOVER)
                .on_disabled_hover_text(WRITTEN_OUT_WAITS);
            if option.clicked() {
                to = Some(SizeTo::WrittenOut);
            }
        });
        if let Some(to) = to {
            self.ops.push(SessionOp::SetThreadSize { var, to });
        }
    }

    /// The field of one length of the size `var`, which is written out,
    /// and under it why the text that stands in it was refused.
    fn size_length_ui(&mut self, ui: &mut egui::Ui, var: VarId, length: &LengthRow) {
        let which = length.which;
        let entry = move |by| SessionOp::SetThreadSize {
            var,
            to: SizeTo::Length { which, by },
        };
        let at = EntryField::SizeLength { var, which };
        if let Some(text) = self.drafts.reenter(&at) {
            self.ops.push(entry(LengthEntry::Text(text)));
        }
        let notation = *self.notation;
        // A number is dragged as the variable that holds it; a drag over a
        // formula is refused at the size.
        let (shown, dragged) = match &length.reads {
            LengthReads::Number(row) => (variable_showing(row, notation), row.var),
            LengthReads::Formula(row) => (defined_showing(row, notation), var),
        };
        let standing = self.drafts.standing(&at).map(str::to_owned);
        let mut shown = FieldShowing {
            name: Some(which.word().to_owned()),
            unit: shown.writing.unit.map(|unit| unit.symbol()),
            ..shown
        };
        if let Some(text) = &standing {
            shown = FieldShowing {
                expression: None,
                text: Some(text.clone()),
                source: None,
                standing: true,
                ..shown
            };
        }
        let field = crate::widgets::row(ui, |ui| {
            let room = left_after(ui, &[]);
            value_field_ops(
                ui,
                None,
                FieldShowing {
                    room: FieldRoom::Left(room),
                    ..shown
                },
                value_gesture(ValueGestureName::Variable(dragged)),
                FieldVocabulary {
                    number: move |value: SlotValue| entry(LengthEntry::Number(value.as_f64())),
                    text: move |text| entry(LengthEntry::Text(text)),
                },
                self.ops,
            )
        })
        .inner;
        if let Some(text) = standing {
            let refused = self.session.size_text_refusal(var, which, &text);
            let refused = refused.map(|refused| standing_words(&refused, Dimension::Length));
            standing_note(
                ui,
                &self.theme,
                if crate::sizes::mutant("why") {
                    None
                } else {
                    refused
                },
            );
            if crate::widgets::escape::take_for_refused_text(
                ui.ctx(),
                field.as_ref().map(|field| field.id),
            ) && !crate::sizes::mutant("esc")
            {
                self.drafts.release(&at);
            }
        }
    }

    /// **`New thread size…` declares a size** as one
    /// [`SessionOp::DeclareThreadSize`]: its name, and the row that it is
    /// of a table the document holds, or of the coarse table, which comes
    /// with it where the document holds none.
    fn add_size_ui(&mut self, ui: &mut egui::Ui) {
        let was_open = self.drafts.new_size_open;
        if !form_door(ui, NEW_SIZE, &mut self.drafts.new_size_open) {
            return;
        }
        if !was_open {
            crate::widgets::open_door(ui.ctx(), egui::Id::new(NEW_SIZE_FIELD));
        }
        let doc = self.session.committed_doc();
        let tables = crate::sizes::tables_offered(doc);
        // One of a table that is gone is picked no longer.
        let offered = |(table, row): &(Option<VarId>, ThreadName)| {
            let of = tables.iter().find(|offered| offered.table == *table);
            of.is_some_and(|of| of.rows.iter().any(|offered| offered.name == *row))
        };
        self.drafts.new_size_row = self
            .drafts
            .new_size_row
            .take()
            .filter(|r| offered(r) || crate::sizes::mutant("gone"));
        let entered = crate::widgets::row(ui, |ui| {
            let field = crate::widgets::door_field(
                ui,
                egui::TextEdit::singleline(&mut self.drafts.new_size_name)
                    .hint_text("name")
                    .desired_width(90.0),
                egui::Id::new(NEW_SIZE_FIELD),
            );
            let picked = &mut self.drafts.new_size_row;
            let shown = (picked.as_ref())
                .map_or("size", |(_, row)| row.as_str())
                .to_owned();
            let combo = crate::widgets::combo(ui, "new_size", &shown, UNIT_PICKER_WIDTH);
            crate::widgets::tall_list(ui, combo, SIZES_TALL, |ui| {
                for of in &tables {
                    ui.weak(of.label.as_str());
                    for row in &of.rows {
                        let this = Some((of.table, row.name.clone()));
                        ui.selectable_value(picked, this, row.said.as_str());
                    }
                }
            });
            crate::widgets::entered(ui, &field)
        })
        .inner;
        let typed = self.drafts.new_size_name.trim();
        let gate = match VarName::new(typed) {
            Err(_) if typed.is_empty() => Err(("name the size".to_owned(), Tone::Advisory)),
            Err(fault) => Err((fault.to_string(), Tone::Actionable)),
            Ok(name) if doc.var_named(name.as_str()).is_some() => Err((
                format!("the document already has a variable {name}"),
                Tone::Actionable,
            )),
            Ok(name) => match self.drafts.new_size_row.clone() {
                Some(row) => Ok((name, row)),
                None => Err(("pick a size first".to_owned(), Tone::Advisory)),
            },
        };
        if let Err((words, tone)) = &gate {
            crate::widgets::message_toned(ui, words, &self.theme, *tone);
        }
        let closing = commit_row(
            ui,
            NEW_SIZE_COMMIT,
            gate.as_ref().err().map(|(words, _)| words.as_str()),
            |_| {},
        );
        if closing.cancel.clicked() {
            self.drafts.close_new_size();
        }
        if (closing.commit || (entered && !crate::sizes::mutant("enter")))
            && let Ok((name, (table, row))) = gate
        {
            self.ops
                .push(SessionOp::DeclareThreadSize { name, table, row });
        }
    }

    /// **What edits `node`**, as one value ([`EditSurface`]): the
    /// profile editor where it can hold the profile, or the path — one it
    /// cannot hold is edited by its slot rows, under why — else its slot
    /// rows, a placement's, or nothing. A query: it asks whether the
    /// editor could hold the profile ([`crate::sketch::held_written`])
    /// and loads nothing; the editor loads its draft when it is drawn.
    fn edit_surface(&self, node: RecipeNodeId) -> EditSurface {
        let doc = self.session.committed_doc();
        let rows = props::slot_rows(self.session.doc(), node);
        if let Some((read, _)) = crate::sketch::steps_of(doc, node) {
            return match crate::sketch::held_written(doc, node) {
                Ok(_) => EditSurface::Profile,
                Err(refusal) => EditSurface::Slots {
                    rows,
                    unheld: Some(format!(
                        "the {noun} editor cannot hold this {noun}: {refusal}",
                        noun = read.noun()
                    )),
                },
            };
        }
        let placement = doc.node(node).is_some_and(|held| held.bundle().is_some());
        let claim = matches!(doc.node(node), Some(Node::Assertion(_)));
        match (placement, rows.is_empty() && !claim) {
            (true, _) => EditSurface::Placement(rows),
            (false, false) => EditSurface::Slots { rows, unheld: None },
            (false, true) => EditSurface::Nothing,
        }
    }

    /// **The surface that edits `node`, drawn**: its slot rows, the
    /// profile editor, a placement's rows and mates, or the one line
    /// saying it carries no parameters.
    fn edit_surface_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, surface: EditSurface) {
        match surface {
            EditSurface::Slots { rows, unheld } => {
                if let Some(unheld) = unheld {
                    crate::widgets::message_toned(ui, unheld, &self.theme, Tone::Actionable);
                }
                self.match_row_ui(ui, node);
                let flip = (self.axis_row_ui(ui, node)).or_else(|| self.lean_row_ui(ui, node));
                self.slot_rows_ui(ui, node, &rows);
                // After the rows, whose fields enter what was typed in
                // them as the press leaves them.
                self.ops.extend(flip);
            }
            EditSurface::Profile => self.edit_profile_ui(ui, node),
            EditSurface::Placement(rows) => {
                self.slot_rows_ui(ui, node, &rows);
                self.placement_editing_ui(ui);
            }
            EditSurface::Nothing => {
                crate::widgets::message_toned(
                    ui,
                    "this feature carries no parameters",
                    &self.theme,
                    Tone::Advisory,
                );
            }
        }
    }

    /// **What `node` reads and what reads it**, each folded under a
    /// header naming them, so the inspector at rest is one line each.
    fn relations_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let doc = self.session.doc();
        let related =
            crate::relations::relations(doc, doc.read_index(), node, self.session.part_files());
        // Aimed over the document the rows are drawn from, so a row
        // offers the button exactly where it shows the read; a value
        // gesture's scratch shares the committed graph, whose door the
        // commit enters.
        let tol = self.session.tol();
        let mut repick = None;
        for (direction, rows) in [
            (Direction::Reads, &related.reads),
            (Direction::ReadBy, &related.read_by),
        ] {
            if rows.is_empty() {
                continue;
            }
            // Each node once, however many of its seats reach this one.
            let mut seen: Vec<(Option<Selection>, String)> = Vec::new();
            for entry in rows.iter().flat_map(|row| row.entries.iter()) {
                let one = (entry.selects(), crate::nodes::said_in(doc, entry.said()));
                if !seen.contains(&one) {
                    seen.push(one);
                }
            }
            let named: Vec<String> = seen.into_iter().map(|(_, said)| said).collect();
            let heading = format!("{} ({})", direction.fold(), named.join(", "));
            crate::widgets::fold(ui, heading)
                .id_salt(("relations", direction.fold()))
                .default_open(false)
                .show(ui, |ui| {
                    let aim = |slot| match direction {
                        Direction::Reads => crate::combine::RepickTool::aimed(doc, node, slot, tol),
                        Direction::ReadBy => None,
                    };
                    if let Some(tool) = relation_rows(ui, doc, direction, rows, self.ops, aim) {
                        repick = Some(tool);
                    }
                });
        }
        let drawn = drawn_on_ui(ui, self.session, node, tol, self.ops);
        if let Some(tool) = repick.or(drawn) {
            // A member's names are the family's, which the last run that has
            // the reader has too.
            let run = (self.session.picked_in(node)).or_else(|| self.session.evaluation());
            self.tools
                .open_repick(tool.reading(self.session.committed_doc(), run));
        }
    }

    /// **The selection's display, folded**: shown, and the free-move
    /// probe ([`Self::display_ui`]). Nothing where the node admits no
    /// display state.
    fn display_fold_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        if self.session.body_toggle_refusal(node).is_some() {
            return;
        }
        crate::widgets::fold(ui, DISPLAY)
            .id_salt("display")
            .default_open(false)
            .show(ui, |ui| self.display_ui(ui, node));
    }

    /// **The variables list: every variable a door can name is its
    /// own row, and the row is where it is edited** — a free one's
    /// value, dimension and unit, a defined one's formula, an index's
    /// count ([`Self::variable_row_ui`]). Which variables those are is
    /// [`props::listed`]'s answer; a row is spelled as the viewer speaks
    /// its variable everywhere else, by its name or its tag.
    ///
    /// **An `edit <var>` door brings its variable's row into view and
    /// focuses its field** ([`Drafts::variable_focus`]), and so does the
    /// add-variable form's declaration once it lands. A variable
    /// selected from elsewhere — a mention followed, or a click into
    /// its own row's field — brings its row into view on the frame the
    /// selection arrives, without taking the keyboard.
    ///
    /// **The rows read the previewed document**: a row's field IS the
    /// drag, so it shows the value the gesture is previewing.
    ///
    /// Each row is drawn in a scope of its variable's own id
    /// ([`row_scope`]), so what the pane draws above the list — which
    /// changes with the selection a click into a row makes — does not
    /// move the keyboard off its field.
    ///
    /// [`Drafts::variable_focus`]: crate::drafts::Drafts::variable_focus
    fn variables_ui(&mut self, ui: &mut egui::Ui) {
        let focus = self
            .drafts
            .variable_focus
            .take()
            .and_then(|focus| match focus {
                VariableFocus::Var(var) => Some(var),
                VariableFocus::Declared(name) => self.session.doc().var_named(name.as_str()),
            });
        let now = self.session.selection().clone();
        let saw = egui::Id::new(VARIABLES_SAW);
        let seen = ui.ctx().data(|data| data.get_temp::<Selection>(saw));
        ui.ctx().data_mut(|data| data.insert_temp(saw, now.clone()));
        let arrived = match now {
            Selection::Variable(var) if seen != Some(Selection::Variable(var)) => Some(var),
            _ => None,
        };
        let bring = |var: VarId| Bring {
            focus: focus == Some(var),
            into_view: focus == Some(var) || arrived == Some(var),
        };
        let doc = self.session.doc();
        let free = props::variable_rows(doc);
        let defined = props::defined_rows(doc);
        let indices: Vec<props::DefinedRow> = props::index_vars(doc)
            .into_iter()
            .filter_map(|index| props::index_count_row(doc, index))
            .collect();
        let notation = *self.notation;
        for row in &free {
            ui.scope_builder(row_scope(row.var), |ui| {
                let shown = FieldShowing {
                    name: Some(crate::nodes::spelled_var(&row.label)),
                    ..variable_showing(row, notation)
                };
                let pickers = RowPickers {
                    dimension: Some(row.dimension),
                    unit: unit_shown(row, notation),
                    range: true,
                };
                self.variable_row_ui(ui, row.var, shown, pickers, bring(row.var));
                self.variable_range_ui(ui, row);
            });
        }
        // A defined variable's dimension is its definition's, and its
        // value has no written unit: it reads in the working notation.
        for row in &defined {
            let name = crate::nodes::spelled_var(&row.label);
            ui.scope_builder(row_scope(row.var), |ui| {
                let shown = FieldShowing {
                    name: Some(name.clone()),
                    ..defined_showing(row, notation)
                };
                let pickers = RowPickers {
                    dimension: Some(row.dimension),
                    unit: None,
                    range: false,
                };
                self.variable_row_ui(ui, row.var, shown, pickers, bring(row.var));
                self.reading_notes_ui(ui, &name, row);
            });
        }
        // An index's row says its COUNT, so the count is what it names:
        // `count of k = 3`, where `k = 3` would say the index is 3. A
        // count is a count, so there is no dimension to say.
        for row in &indices {
            let name = format!("count of {}", crate::nodes::spelled_var(&row.label));
            ui.scope_builder(row_scope(row.var), |ui| {
                let shown = FieldShowing {
                    name: Some(name.clone()),
                    ..defined_showing(row, notation)
                };
                let pickers = RowPickers {
                    dimension: None,
                    unit: None,
                    range: false,
                };
                self.variable_row_ui(ui, row.var, shown, pickers, bring(row.var));
                self.reading_notes_ui(ui, &format!("the {name}"), row);
            });
        }
    }

    /// **A variable's row**, the one shape every kind of variable's row
    /// has: its field, which says its name ahead of its value
    /// ([`FieldShowing::name`]), then the pickers `pickers` asks for —
    /// `[ x = 0.3 ] [ length ▾ ] [ mm ▾ ]` for a free variable. The
    /// field has the width the pickers leave it.
    ///
    /// **A click into the field selects the variable**, so the scene
    /// lights what it moves ([`crate::marks::focus`]) while the list
    /// stays where it is; a focus the row was asked for (`bring`) does
    /// not, which is how an `edit <var>` door leaves the selection
    /// alone.
    fn variable_row_ui(
        &mut self,
        ui: &mut egui::Ui,
        var: VarId,
        shown: FieldShowing,
        pickers: RowPickers,
        bring: Bring,
    ) {
        let said = shown.name.clone().unwrap_or_default();
        let dimension = shown.dimension;
        let at = EntryField::Variable(var);
        let standing = self.drafts.standing(&at).map(str::to_owned);
        let shown = match &standing {
            Some(text) => FieldShowing {
                expression: None,
                text: Some(text.clone()),
                source: None,
                standing: true,
                ..shown
            },
            None => shown,
        };
        if let Some(text) = self.drafts.reenter(&at) {
            self.ops.push(SessionOp::SetVariableText { var, text });
        }
        let row = crate::widgets::row(ui, |ui| {
            let room = left_after(ui, &[]) - pickers.width(ui);
            let field = value_field_ops(
                ui,
                None,
                FieldShowing {
                    room: FieldRoom::Left(room),
                    ..shown
                },
                value_gesture(ValueGestureName::Variable(var)),
                variable_doors(var),
                self.ops,
            );
            if let Some(dimension) = pickers.dimension {
                self.dimension_picker_ui(ui, var, dimension);
            }
            if let Some(written) = pickers.unit {
                self.variable_unit_ui(ui, var, dimension, written);
            }
            if pickers.range {
                crate::widgets::at_the_right_edge(ui, |ui| {
                    self.variable_doors_ui(ui, var, field.as_ref());
                });
            }
            field
        });
        if let Some(field) = &row.inner
            && field.clicked()
            && *self.session.selection() != Selection::Variable(var)
        {
            // select-pick: admitted — a variable row clicked: the variables list's row pick, how
            // split and mirror take a plane
            self.ops.push(SessionOp::Select(Selection::Variable(var)));
        }
        if let Some(text) = standing {
            let refused = self.session.variable_text_refusal(var, &text);
            let refused = refused.map(|refused| standing_words(&refused, dimension));
            standing_note(ui, &self.theme, refused);
            if crate::widgets::escape::take_for_refused_text(
                ui.ctx(),
                row.inner.as_ref().map(|field| field.id),
            ) {
                self.drafts.release(&EntryField::Variable(var));
            }
        }
        bring.apply(ui, row.response.rect, row.inner, &said, self.notices);
    }

    /// **The selected variable's rename field**, the inspector's header: its
    /// name, editable, committed as one [`SessionOp::RenameVar`] on
    /// [`RENAME_COMMIT`] or Enter ([`RenameDraft`]). A text that is no
    /// name disables the commit and says why on hover, in the name
    /// door's words; a text naming what the variable is already called
    /// commits nothing. A name another variable holds is the edit
    /// door's to refuse, and its refusal is the status line's.
    fn rename_ui(&mut self, ui: &mut egui::Ui, var: VarId) {
        if *self.session.selection() != Selection::Variable(var) {
            return;
        }
        let named = self.session.committed_doc().var_name(var).cloned();
        let draft = match &mut self.drafts.rename_draft {
            Some(draft) if draft.var == var && draft.seeded == named => draft,
            slot => slot.insert(RenameDraft {
                var,
                text: named.as_ref().map(ToString::to_string).unwrap_or_default(),
                seeded: named.clone(),
            }),
        };
        let mut commit = None;
        crate::widgets::row(ui, |ui| {
            let field = ui.add(egui::TextEdit::singleline(&mut draft.text).desired_width(120.0));
            let entered = crate::widgets::entered(ui, &field);
            let name = VarName::new(draft.text.trim());
            let button = ui.add_enabled(name.is_ok(), egui::Button::new(RENAME_COMMIT).small());
            let button = match &name {
                Ok(_) => button,
                Err(fault) => button.on_disabled_hover_text(fault.to_string()),
            };
            if entered || button.clicked() {
                commit = name.ok().filter(|name| named.as_ref() != Some(name));
            }
        });
        if let Some(name) = commit {
            self.ops.push(SessionOp::RenameVar {
                var,
                name: Some(name),
            });
        }
    }

    /// What a definition reads at each member, or why it reads nothing,
    /// under its row, `said` naming it ([`reading_notes`]).
    fn reading_notes_ui(&self, ui: &mut egui::Ui, said: &str, row: &props::DefinedRow) {
        let doc = self.session.doc();
        for line in reading_notes(said, &row.value, row.dimension, *self.notation, doc) {
            crate::widgets::message_toned(ui, line, &self.theme, Tone::Advisory);
        }
    }

    /// **A variable's dimension, with why no other can be picked**: the
    /// dimension it was declared with, and every other dimension drawn
    /// disabled with the refusal the definition door answers it with
    /// ([`Refusal::kind_fixed`], VARIABLES VR3: a new dimension is a
    /// new variable).
    fn dimension_picker_ui(&self, ui: &mut egui::Ui, var: VarId, dimension: Dimension) {
        let salt = ("variable_dimension", var.full().to_string());
        crate::widgets::combo(ui, salt, &dimension.to_string(), UNIT_PICKER_WIDTH).show_ui(
            ui,
            |ui| {
                for offered in Dimension::ALL {
                    let refused = Refusal::kind_fixed(self.session.committed_doc(), var, offered);
                    let option = ui
                        .add_enabled_ui(refused.is_none(), |ui| {
                            ui.selectable_label(offered == dimension, offered.to_string())
                        })
                        .inner;
                    if let Some(refused) = refused {
                        option.on_disabled_hover_text(crate::shown(&refused));
                    }
                }
            },
        );
    }

    /// **A named source's row** (VARIABLES VR4): `bracket = B`, and its
    /// body field, set by picking — the button re-points the source onto
    /// the body selected in the graph or the picture
    /// ([`crate::session::DocSession::repoint_button`]), disabled with the
    /// reason where the offer would withhold it.
    fn source_row_ui(&mut self, ui: &mut egui::Ui, row: &crate::props::SourceRow) {
        let button = self
            .session
            .repoint_button(row.var, self.session.selection().node(self.session.doc()));
        let plural = if row.copies == 1 { "y" } else { "ies" };
        crate::widgets::row(ui, |ui| {
            if crate::widgets::message_link(
                ui,
                format!(
                    "{} = {} ({} cop{plural})",
                    crate::nodes::spelled_var(&row.label),
                    row.body,
                    row.copies
                ),
            )
            .clicked()
            {
                self.ops
                    .push(SessionOp::Follow(Selection::Variable(row.var)));
            }
            if let Some(button) = button {
                crate::widgets::repoint_button(ui, button, self.ops);
            }
        });
    }

    /// **A feature's slot rows**: its bound shape, for an assertion, and
    /// how its walls end, for a shell that opens faces, then one row per value ([`Self::slot_row_ui`]).
    fn slot_rows_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, rows: &[SlotRow]) {
        if let Some(Node::Assertion(claim)) = self.session.committed_doc().node(node)
            && let Some(shape) = bound_shape_row(ui, claim)
        {
            self.ops.push(SessionOp::SetBoundShape { node, shape });
        }
        if let Some(Node::Shell { open, .. }) = self.session.committed_doc().node(node)
            && let Some(opening) = open.opening()
            && let Some(mode) = super::create::opening_mode_row(ui, opening.mode)
        {
            self.ops.push(SessionOp::SetOpeningMode { node, mode });
        }
        for row in rows {
            self.slot_row_ui(ui, node, row);
        }
    }

    /// **The axis a node turns about, as a row above its values**: the
    /// line in words ([`crate::axispick::axis_said`]), and, for a revolve,
    /// the door that picks another in the picture, and **Flip**, which
    /// turns it the other way by negating its angle. A screw's row says its
    /// axis alone: the axis tool re-points a revolve
    /// ([`crate::axispick::AxisTool::of`]), and a screw's hand is its
    /// climb's sign. Nothing for a node with no such line. The
    /// numbers a moved axis has are rows of their own under it. Answers a
    /// press of Flip, for the caller to push once the angle's own field is
    /// drawn.
    #[must_use = "a press of Flip does nothing until its op is pushed"]
    fn axis_row_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) -> Option<SessionOp> {
        let doc = self.session.committed_doc();
        let said = crate::axispick::axis_said(doc, node)?;
        let tool = crate::axispick::AxisTool::of(doc, node);
        let (mut pick, mut flip) = (false, false);
        crate::widgets::row(ui, |ui| {
            ui.label(format!("{AXIS_ROW}: {said}"));
            if tool.is_none() {
                return;
            }
            pick = (ui.small_button(PICK_AXIS))
                .on_hover_text("click the line it turns about in the picture")
                .clicked();
            flip = (ui.small_button(FLIP))
                .on_hover_text("turn the other way about the same line: the angle is negated")
                .clicked();
        });
        if pick && let Some(tool) = tool {
            self.tools.open_axis(tool);
        }
        flip.then_some(SessionOp::NegateSlot {
            node,
            slot: SlotId::RevolveAngle,
        })
    }

    /// **A draft's lean, as a row above its angle**: **Flip** leans the
    /// walls the other way by negating the angle. Nothing for any other
    /// node. Answers a press as [`Self::axis_row_ui`] does.
    #[must_use = "a press of Flip does nothing until its op is pushed"]
    fn lean_row_ui(&self, ui: &mut egui::Ui, node: RecipeNodeId) -> Option<SessionOp> {
        let Some(Node::Draft { .. }) = self.session.committed_doc().node(node) else {
            return None;
        };
        let mut flip = false;
        crate::widgets::row(ui, |ui| {
            ui.label("which way the walls lean")
                .on_hover_text(crate::drafttool::FROM_THE_PULL);
            flip = (ui.small_button(FLIP))
                .on_hover_text(format!(
                    "lean the walls the other way: the angle is negated; {}",
                    crate::drafttool::FROM_THE_PULL
                ))
                .clicked();
        });
        flip.then_some(SessionOp::NegateSlot {
            node,
            slot: SlotId::DraftAngle,
        })
    }

    /// **`New variable…` creates a variable's row** (`crates/viewer/
    /// README.md`, "A create gesture commits the node"): the form asks
    /// what the variable IS — its name and its dimension (VARIABLES VR2,
    /// VR3) — and one [`SessionOp::DeclareVar`] declares it at zero, in
    /// the working notation's unit for its dimension
    /// ([`Notation::length`] for a length). Its value and unit are then
    /// edited on its own row, which the declaration focuses once it
    /// lands ([`crate::drafts::Drafts::accepted`]).
    ///
    /// **Opened by an entry's unknown name** ([`crate::drafts::Drafts::asker`]),
    /// the form declares the variable and enters the text that asked, as
    /// one undo step ([`SessionOp::DeclareInto`]). The dimension is the
    /// entry's to decide ([`crate::drafts::Asked::dimensions`]): where
    /// only one fits, the form says it with the number the variable
    /// starts at, and where several do it offers those.
    ///
    /// Two deliberate frictions, both refusals-in-advance. Where no
    /// entry decides it, the dimension starts UNPICKED and the commit
    /// waits for it: a silent default would be a guess. And a name that
    /// is already declared shows the
    /// already-exists sentence ([`Refusal::exists_wording`]) with the
    /// edit door to that variable's row offered, before the click ever
    /// reaches the declare's own refusal of a taken name
    /// (`EditError::VarNameTaken`).
    pub(crate) fn add_variable_ui(&mut self, ui: &mut egui::Ui) {
        let was_open = self.drafts.new_variable_open;
        if !form_door(ui, NEW_VARIABLE, &mut self.drafts.new_variable_open) {
            return;
        }
        // Opened by its button's click, not by an offer.
        if !was_open {
            crate::widgets::open_door(ui.ctx(), egui::Id::new(NEW_VARIABLE_FIELD));
        }
        // The offer from an unknown-variable parse refusal, shown
        // while the name field still says the offered name.
        if let Some(offered) = self.drafts.new_variable_offer.clone() {
            if offered.name.as_str() == self.drafts.new_variable_name.trim() {
                crate::widgets::message_toned(
                    ui,
                    Refusal::offer_wording(&offered.name),
                    &self.theme,
                    Tone::Advisory,
                );
            } else {
                // The user typed past the offer; it is stale.
                self.drafts.new_variable_offer = None;
            }
        }
        let (entered, starting) = crate::widgets::row(ui, |ui| {
            let field = crate::widgets::door_field(
                ui,
                egui::TextEdit::singleline(&mut self.drafts.new_variable_name)
                    .hint_text("name")
                    .desired_width(90.0),
                egui::Id::new(NEW_VARIABLE_FIELD),
            );
            let starting = self.starting();
            match starting.dimensions.as_slice() {
                [decided] => {
                    let (_, value) = starting.at(*decided, *self.notation);
                    ui.weak(format!("{decided}, {value}"));
                }
                // One button per dimension the variable may have, in
                // the KERNEL's order and under its own word for it
                // (`Dimension::ALL`, and the `Display` that
                // `editor_core::expr` calls the one home of the
                // dimension-in-prose rule): a choice that decides what
                // the variable is, so a button rather than a field.
                several => {
                    for &dimension in several {
                        ui.radio_value(
                            &mut self.drafts.new_variable_dimension,
                            Some(dimension),
                            dimension.to_string(),
                        );
                    }
                }
            }
            (crate::widgets::entered(ui, &field), starting)
        })
        .inner;
        // The draft text is offered to the one door that decides what
        // a variable name is; a refused text leaves the control
        // disabled, and the refusal's own sentence is said under it.
        let typed = self.drafts.new_variable_name.trim().to_owned();
        let named = VarName::new(typed.as_str());
        let name = named.as_ref().ok().cloned();
        // The declare door applies to `committed_doc()`, so the notice
        // ahead of the click asks it too: a notice drawn from the
        // previewed document would be answering about a document the
        // door will not see.
        let committed = self.session.committed_doc();
        let existing = name
            .as_ref()
            .and_then(|name| crate::props::named_variable(committed, name));
        if let (Some(name), Some((var, dimension))) = (&name, existing) {
            if exists_notice(ui, &self.theme, name, dimension) {
                self.drafts.variable_focus = Some(VariableFocus::Var(var));
            }
            if ui.button(CANCEL).clicked() {
                self.drafts.close_new_variable();
            }
            return;
        }
        // **The commit's gate, evaluated once**: whether the button is
        // live, the reason said under the row while it is not, and the
        // declaration a click pushes are all this one answer, so the
        // form cannot offer a click that does nothing. The name first,
        // as the form reads; then the dimension. A refusal is said in
        // its door's words.
        let picked = starting.picked(self.drafts.new_variable_dimension);
        let gate = match named {
            Err(_) if typed.is_empty() => Err(("name the variable".to_owned(), Tone::Advisory)),
            Err(fault) => Err((fault.to_string(), Tone::Actionable)),
            Ok(name) => picked
                .map(|dimension| (name, dimension))
                .ok_or_else(|| ("pick a dimension first".to_owned(), Tone::Advisory)),
        };
        if let Err((words, tone)) = &gate {
            crate::widgets::message_toned(ui, words, &self.theme, *tone);
        }
        // A start that is not the field's own number is said, with why.
        if let Some(why) = starting.unlike_the_field(picked, *self.notation) {
            crate::widgets::message(ui, why);
        }
        let closing = commit_row(
            ui,
            NEW_VARIABLE_COMMIT,
            gate.as_ref().err().map(|(words, _)| words.as_str()),
            |_| {},
        );
        if closing.cancel.clicked() {
            self.drafts.close_new_variable();
        }
        // The form closes when the document accepts the declaration
        // (`Drafts::accepted`), so a refused one keeps what was typed.
        if (closing.commit || entered)
            && let Ok((name, dimension)) = gate
        {
            let (value, _) = starting.at(dimension, *self.notation);
            let entry = self
                .naming_entry(&name, dimension)
                .filter(|entry| self.session.declares_into(&name, value.clone(), entry));
            // An entry the document would refuse with the variable
            // there, or that a draft holding other changes takes, is made
            // again once the variable is ([`Drafts::reentry`]).
            self.ops.push(match entry {
                Some(entry) => SessionOp::DeclareInto { name, value, entry },
                None => SessionOp::DeclareVar { name, value },
            });
        }
    }

    /// **What the add-variable form's variable may start as**: read off
    /// the entry that asked for it, where one waits
    /// ([`crate::drafts::Drafts::asker`]).
    fn starting(&self) -> Starting {
        let doc = self.session.committed_doc();
        let any = Starting {
            dimensions: Dimension::ALL.to_vec(),
            field: None,
        };
        let Some((asked, name)) = self
            .drafts
            .asker()
            .zip(self.drafts.new_variable_offer.as_ref())
            .map(|(asked, offer)| (asked, &offer.name))
        else {
            return any;
        };
        let Some(field) = self.asked_field(&asked.field) else {
            return any;
        };
        let dimensions = asked.dimensions(doc, name, field.dimension);
        Starting {
            field: Some(field),
            dimensions: if dimensions.is_empty() {
                any.dimensions
            } else {
                dimensions
            },
        }
    }

    /// What `field` reads now; `None` where it is gone.
    fn asked_field(&self, field: &EntryField) -> Option<AskedField> {
        let doc = self.session.committed_doc();
        let formula = |formula: &Formula, dimension| AskedField {
            dimension,
            value: props::formula_reading(doc, formula, dimension)
                .map_or(Err(NoNumber::Unread), NoNumber::or_one),
            unit: formula.display_unit(),
        };
        match field {
            EntryField::Slot { node, slot } => {
                let row = props::slot_rows(doc, *node)
                    .into_iter()
                    .find(|row| row.slot == *slot)?;
                Some(AskedField {
                    dimension: row.dimension,
                    value: NoNumber::or_one(row.value),
                    unit: row.unit,
                })
            }
            EntryField::Variable(var) => {
                let var = *var;
                // The row's own number: a free variable's, a definition's,
                // or an index's count.
                let read = props::index_count_row(doc, var).or_else(|| {
                    props::defined_rows(doc)
                        .into_iter()
                        .find(|row| row.var == var)
                });
                let free = || {
                    props::variable_rows(doc)
                        .into_iter()
                        .find(|row| row.var == var)
                };
                match read {
                    Some(row) => Some(AskedField {
                        dimension: row.dimension,
                        value: NoNumber::or_one(row.value),
                        unit: None,
                    }),
                    None => free().map(|row| AskedField {
                        dimension: row.dimension,
                        value: Ok(row.value),
                        unit: row.unit,
                    }),
                }
            }
            EntryField::SizeLength { var, which } => {
                let expr = doc.var(*var)?.def().size()?.size().written(*which)?;
                let written = doc.written(expr);
                Some(formula(&written, Dimension::Length))
            }
            EntryField::Placed { placement, field } => {
                let editor = self.placing(*placement)?;
                match field {
                    PlacementField::Value(coord) => {
                        let landed = self.session.placement_proposal(editor)?;
                        let proposal = (*landed.proposed).as_ref().ok()?;
                        let row = proposal.values.iter().find(|row| row.coord == *coord)?;
                        let mut read = formula(&row.by, coord.dimension());
                        if row.from == crate::placement::ValueFrom::Unmeasured {
                            read.value = Err(NoNumber::Unread);
                        }
                        Some(read)
                    }
                    PlacementField::Offset(key) => {
                        let row = &editor.rows()[editor.live_row(*key)?];
                        let none = Formula::zero(Dimension::Length);
                        Some(formula(row.offset().unwrap_or(&none), Dimension::Length))
                    }
                    PlacementField::WholeOffset(id) => {
                        let row = (editor.rows().iter()).position(|row| row.loaded() == Some(*id));
                        let none = Formula::zero(Dimension::Length);
                        let by = editor.whole_offset(row?)?.unwrap_or(&none);
                        Some(formula(by, Dimension::Length))
                    }
                }
            }
        }
    }

    /// The placement editor, where it edits `placement`.
    fn placing(&self, placement: RecipeNodeId) -> Option<&crate::placement::PlacementEditor> {
        self.tools.placement().filter(|editor| {
            editor
                .door()
                .is_some_and(|door| door.placement == placement)
        })
    }

    /// **The entry that asked, as the document takes it once `name` is a
    /// variable of `dimension`.** `None` where nothing asked, where the
    /// field is gone, whose text is then said not to be entered
    /// ([`crate::drafts::Drafts::unentered`]), or where an
    /// editor holds changes of its own the entry would have to land with.
    fn naming_entry(&self, name: &VarName, dimension: Dimension) -> Option<NamingEntry> {
        let doc = self.session.committed_doc();
        let Asked { field, text } = self.drafts.asker()?;
        // Nothing is entered in a field that shows nothing.
        self.asked_field(field)?;
        match field {
            EntryField::Slot { node, slot } => Some(NamingEntry::Slot {
                node: *node,
                slot: *slot,
                text: text.clone(),
            }),
            EntryField::Variable(var) => Some(NamingEntry::Variable {
                var: *var,
                text: text.clone(),
            }),
            EntryField::SizeLength { var, which } => Some(NamingEntry::SizeLength {
                var: *var,
                which: *which,
                text: text.clone(),
            }),
            EntryField::Placed { placement, field } => {
                let editor = self.placing(*placement)?;
                if editor.holds_changes() || self.session.run_for_draft(editor).is_err() {
                    return None;
                }
                let by = crate::session::parse_text_naming(doc, text, (name, dimension))?;
                let mut editor = editor.clone();
                match field {
                    PlacementField::Offset(key) if by.dim() == Dimension::Length => {
                        editor.set_offset(editor.live_row(*key)?, Some(by));
                    }
                    PlacementField::WholeOffset(id) if by.dim() == Dimension::Length => {
                        let row = (editor.rows().iter()).position(|row| row.loaded() == Some(*id));
                        editor.set_whole_offset(row?, Some(by));
                    }
                    PlacementField::Value(coord) if by.dim() == coord.dimension() => {
                        editor.type_value(coord.clone(), by);
                    }
                    _ => return None,
                }
                // Judged with the variable in the document, not here.
                let op = editor
                    .offer_proposed(|tool| self.session.placement_proposal(tool), |_| Ok(()))?;
                let SessionOp::SetBundle {
                    placement,
                    base,
                    target,
                    constraints,
                } = op
                else {
                    unreachable!("the placement editor offers its bundle")
                };
                Some(NamingEntry::Bundle {
                    placement,
                    base,
                    target,
                    constraints,
                })
            }
        }
    }

    /// The selection's own header: what is selected, whether it still
    /// denotes anything, and the affordances that depend on it.
    ///
    /// **The unresolved state renders here and disables nothing by
    /// hand**: the enabling condition is `standing.live()` in every
    /// case, and the rows themselves are already empty because
    /// `DocSession::slot_rows` refuses to produce them. Two places
    /// would be two policies.
    pub(crate) fn standing_ui(&mut self, ui: &mut egui::Ui, standing: &Standing) {
        self.drafts.rename_shown_for(match standing {
            Standing::Node {
                node,
                present: true,
            } => Some(*node),
            _ => None,
        });
        let landed = self.session.landed_pair();
        let said = self.session.selection_said();
        match standing {
            Standing::Empty | Standing::Variable { present: false, .. } => {}
            // A variable's name is renamed here, as a node's is: its row
            // in the Variables pane, under the pointer that selected it,
            // does not change.
            Standing::Variable { var, present: true } => {
                self.rename_ui(ui, var.id());
                return;
            }
            Standing::Node { node, present } => {
                ui.horizontal(|ui| {
                    if *present {
                        // The node's name IS its label field: renamed
                        // in place, its hover saying which node it is.
                        // Its Delete is under its status
                        // ([`Self::properties_ui`]).
                        self.label_ui(ui, *node);
                    } else {
                        let heading = selected_node_heading(
                            landed.map(|(doc, _)| doc),
                            self.session.part_files(),
                            said,
                            *node,
                        );
                        let heading =
                            crate::widgets::sentence(ui, &heading, self.session.doc(), None);
                        self.ops.extend(heading.map(SessionOp::Follow));
                    }
                    // Beside the node's name, which is the node it is about.
                    let followed = standing_verdict(
                        ui,
                        &self.theme,
                        standing,
                        landed,
                        self.session.standing_doc(),
                        said,
                        self.session.doc(),
                    );
                    self.ops.extend(followed.map(SessionOp::Follow));
                });
                return;
            }
            Standing::Face { face, .. } => {
                let picked = PickedName::face(face);
                self.entity_header_ui(ui, &picked, standing);
            }
            Standing::Edge { edge, .. } => {
                let picked = PickedName::edge(edge);
                self.entity_header_ui(ui, &picked, standing);
            }
            Standing::Vertex { vertex, .. } => {
                let picked = PickedName::vertex(vertex);
                self.entity_header_ui(ui, &picked, standing);
            }
        }
        let followed = standing_verdict(
            ui,
            &self.theme,
            standing,
            landed,
            self.session.standing_doc(),
            said,
            self.session.doc(),
        );
        self.ops.extend(followed.map(SessionOp::Follow));
    }

    /// **The rename field** (DESIGN.md Band 1, "Node labels"): the
    /// node's label, editable in place. Leaving the field commits what
    /// was typed as one [`SessionOp::SetLabel`] — blank clears the
    /// label, and the label the node already has is no edit
    /// (`DocSession::writes_nothing`). A text the label rule refuses
    /// is said on the status line, and the field goes back to the
    /// node's label.
    fn label_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        let doc = self.session.doc();
        let spoken = doc.spoken(node);
        let mut text = match &self.drafts.label_text {
            Some((typed_for, typed)) if *typed_for == node => typed.clone(),
            _ => doc
                .label(node)
                .map(|label| label.as_str().to_owned())
                .unwrap_or_default(),
        };
        let hover = crate::nodes::node_label(doc, node, self.session.part_files());
        let hover = format!("{}\n{hover}", crate::nodes::node_hover(&spoken));
        let name = crate::nodes::called(doc, &spoken);
        let edit = egui::TextEdit::singleline(&mut text)
            .font(egui::TextStyle::Heading)
            .margin(LABEL_FIELD_MARGIN);
        // As wide as the name it holds needs, in the pane: a copy's is a
        // phrase, and it is read here whole.
        let written = ui
            .painter()
            .layout_no_wrap(
                name.clone(),
                egui::TextStyle::Heading.resolve(ui.style()),
                egui::Color32::PLACEHOLDER,
            )
            .size()
            .x;
        let response = ui
            .add(
                edit.hint_text(egui::RichText::new(name).heading())
                    .desired_width(
                        (written.ceil() + LABEL_FIELD_MARGIN.sum().x + 1.0).max(LABEL_FIELD_WIDTH),
                    ),
            )
            .on_hover_text(hover);
        if response.changed() {
            self.drafts.label_text = Some((node, text));
        }
        if response.lost_focus()
            && let Some((typed_for, typed)) = self.drafts.label_text.take()
            && typed_for == node
        {
            match crate::drafts::label_typed(&typed) {
                Ok(label) => self.ops.push(SessionOp::SetLabel { node, label }),
                Err(fault) => self.notices.push(crate::frame::tool_news(
                    &crate::tools::FormKind::Label.refuses(&fault),
                )),
            }
        }
    }

    /// A picked entity's header line ([`entity_header`]): the entity as
    /// the chrome says a pick, and the delete the feature that made it
    /// offers. Its verdict is [`standing_verdict`]'s, on the lines
    /// under it.
    fn entity_header_ui(
        &mut self,
        ui: &mut egui::Ui,
        picked: &PickedName<'_>,
        standing: &Standing,
    ) {
        // The entity's sentence can fill the line, so its feature's
        // Delete stands on the line under it rather than past the edge.
        let by = crate::frame::landed_speaker(self.session.landed_pair())
            .or_held(self.session.selection_said());
        let (label, feature) = entity_header(picked, by);
        let label = crate::widgets::sentence(ui, &label, self.session.doc(), None);
        self.ops.extend(label.map(SessionOp::Follow));
        if standing.live()
            && let Some(feature) = feature
            && delete_button(
                ui,
                self.session,
                feature,
                crate::widgets::DeleteDrawn::Alone,
            )
        {
            self.ops.push(SessionOp::DeleteNode { node: feature });
        }
    }

    /// The selected node's display controls: the hide toggle and the
    /// free-move probe. Draws nothing for a node the document does not
    /// admit display state on — one the picture draws nothing of, or an
    /// id the document no longer holds.
    ///
    /// **Silence is the whole answer for both refusals, and for the
    /// absent id it is half of a rule rather than a discard.** A
    /// selection outlives the thing it names ([`Standing`]: *a vanished
    /// reference is a STATE, not an event*), so this door really is
    /// reached with an id the document no longer holds — and in that
    /// frame [`Self::standing_ui`] has already drawn the vanished
    /// verdict, from the same `doc().node(..)` lookup, directly above
    /// this section. The rule's other clause is that *the affordances
    /// that need a live entity switch off*, which is this. Saying it
    /// again here would be one fact spelled twice in one pane, which
    /// this panel does nowhere.
    ///
    /// The body's toggle pushes [`SessionOp::SetBodyOn`], whose
    /// admission ([`crate::session::DocSession::body_toggle_refusal`])
    /// is the test that gates this section, so the toggle is offered
    /// exactly where the op accepts. A node the op would refuse has no
    /// section at all rather than a disabled toggle: every profile,
    /// measure and datum would otherwise wear one.
    pub(crate) fn display_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId) {
        // **The COMMITTED document, because that is the one the doors
        // read.** `set_body_on` and `begin_free_move` are handed
        // `history.doc()`, and both ops are permitted during a value
        // gesture, so a panel reading the previewed document would be
        // answering a different question from the click it is standing
        // in for. Reading the same document makes the agreement
        // structural instead of circumstantial.
        //
        // The refusal is discarded HERE, at the party that decides the
        // two refusals are one answer, rather than by a door that
        // answered a `bool` and could not have offered anything else.
        // It is the op's own admission, read through the session's one
        // spelling of it.
        let shown = self.session.body_toggle_refusal(node).is_none();
        // The toggle, then why there is no probe and the probe or its
        // recourse: each a block (`pane::hold`), so nothing pointable is
        // under a sentence that changes in its own block. The node is
        // not named again: the fold's heading says what this is, under
        // the selection's own name.
        super::hold::block(ui, "display toggle", |ui| {
            if !shown {
                return;
            }
            let mut on = self.toggles.body_on(node);
            if body_toggle(ui, &mut on) {
                self.ops.push(SessionOp::SetBodyOn { node, on });
            }
        });
        self.free_move_ui(ui, node, shown);
    }

    /// The free-move probe of `node`, or why it has none and its
    /// recourse, where `shown` ([`Self::display_ui`]): the sentence and
    /// what is pointed at, blocks apart.
    fn free_move_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, shown: bool) {
        let doc = self.session.committed_doc();
        // The evaluation the op reads (DI5: free-move moves a shown
        // space, and a body with no value has no picture to move).
        let check = shown.then(|| {
            free_move_check(
                doc,
                &self.session.run_standing(),
                self.session.space_evaluation(),
                node,
            )
        });
        // The typed ineligibility, shown where the control would be —
        // the same sentence the op would refuse with. Advisory for every
        // fault that reaches here: a body in the world (the document
        // working as written), a picture not known yet (an evaluation
        // still on its way), or a space no drawn body is in, none of
        // which asks anything of the reader. A node with no value has
        // its failure said at the top of this pane, which is all there
        // is to say of it: no words of its own are added under it.
        super::hold::block(ui, "probe said", |ui| {
            if let Some(Err(fault)) = &check
                && !matches!(fault, crate::display::AdmissionFault::NoSpace { .. })
            {
                crate::widgets::message_toned(ui, fault.to_string(), &self.theme, Tone::Advisory);
            }
        });
        super::hold::block(ui, "probe act", |ui| match &check {
            // The recourse the sentence names, where it is one: a copy
            // placed into the world is given a space of its own, which
            // the probe then moves.
            Some(Err(fault)) => {
                if matches!(fault, crate::display::AdmissionFault::InTheWorld { .. })
                    && doc
                        .node(node)
                        .is_some_and(pncad::document::Node::makes_a_copy)
                {
                    // Offered only where one press lands and breaks
                    // nothing; the steps in words where none does.
                    let held = self.session.own_space_held(node);
                    match held.answer {
                        None => {
                            let button = egui::Button::new("Into a space of its own");
                            let waits = held.waits.map(|waits| waits.said(doc));
                            if crate::widgets::gated_button(ui, button, waits.as_deref(), None) {
                                self.ops.push(SessionOp::IntoOwnSpace { placement: node });
                            }
                        }
                        Some(steps) => {
                            crate::widgets::trial_words(
                                ui,
                                &steps,
                                held.waits.map(|waits| waits.said(doc)),
                                &self.theme,
                            );
                        }
                    }
                }
            }
            Some(Ok(key)) => {
                let current = self
                    .unseen_display
                    .moved
                    .get(key)
                    .map_or([0.0; 3], |frame| frame.origin().to_array());
                free_move_probe(ui, node, current, *self.notation, self.ops);
            }
            None => {}
        });
    }

    /// **The copy the selection is on, and the steps it offers**
    /// ([`crate::frame::placement_offers`]): the way to the original
    /// body from a placed copy, and the re-point of a body's placements
    /// onto a body built on it, each beside the fact it acts on. Read
    /// off the committed document, once per change ([`crate::session::DocSession::placement_offers`]).
    fn placement_ui(&mut self, ui: &mut egui::Ui) {
        let Some(node) = self.session.selection().seat_node() else {
            return;
        };
        // Each offer's sentence and its button are blocks of their own
        // (`pane::hold`), keyed by what the offer offers (its button's
        // label, and how many like it came before): a sentence that
        // changes, or an offer arriving ahead, moves no button.
        let mut seen: Vec<(String, usize)> = Vec::new();
        let offers = self.session.placement_offers(node);
        let doc = self.session.committed_doc();
        let waits = (offers.waits).map(|waits| waits.said(doc));
        for offer in offers.answer {
            // A way to a node reads the document alone, and changes nothing.
            let leads = matches!(&offer.op, SessionOp::Follow(Selection::Node(to))
                if doc.node(*to).is_some());
            let waits = waits.as_deref().filter(|_| !leads);
            let count = match seen.iter_mut().find(|(label, _)| *label == offer.label) {
                Some((_, count)) => {
                    *count += 1;
                    *count
                }
                None => {
                    seen.push((offer.label.clone(), 0));
                    0
                }
            };
            let key = ("placement", offer.label.clone(), count);
            super::hold::block(ui, (key.clone(), "said"), |ui| {
                crate::widgets::message(ui, offer.said);
            });
            super::hold::block(ui, (key, "act"), |ui| {
                let button = egui::Button::new(offer.label);
                if crate::widgets::gated_button(ui, button, waits, None) {
                    self.ops.push(offer.op);
                }
            });
        }
    }

    /// **The selected placement's mates and the doors onto its editor**
    /// ([`placement_controls`]), read off the committed document, the
    /// one the editor opens on. The placement is the one the selection
    /// draws ([`Selection::seat_node`]): under a viewport pick the copy
    /// the ray met, not the feature that minted the face.
    fn placement_editing_ui(&mut self, ui: &mut egui::Ui) {
        let Some(node) = self.session.selection().seat_node() else {
            return;
        };
        let doc = self.session.committed_doc();
        let Some(held) = doc.node(node).filter(|held| held.bundle().is_some()) else {
            return;
        };
        let doors = editor_doors(doc, node, self.session.selection().entity_name());
        let clicks = placement_controls(ui, &crate::nodes::constraint_rows(node, held), &doors);
        let opened = if let Some(mate) = clicks.remove {
            crate::placement::PlacementEditor::edit_striking(doc, mate)
        } else if let Some(placement) = clicks.edit {
            crate::placement::PlacementEditor::edit(doc, placement)
        } else {
            return;
        };
        if let Some(news) = self.tools.open_placement_or_news(opened) {
            self.notices.push(news);
        }
    }

    /// **Whether the selected body is in what the document makes**, and
    /// the control that says it is or is not (D10 `[operations]`): a body
    /// the product reads, or a member of a group it reads, can be taken
    /// out of it ([`SessionOp::TakeFromProduct`]),
    /// and any other drawn body the run gave a value added to it through
    /// the one door ([`SessionOp::AddToProduct`]). The body is the one the selection
    /// draws ([`Selection::seat_node`]): under a viewport pick the copy
    /// the ray met, not the feature that minted the face, and for a piece
    /// of a group's copy the member it is ([`crate::group::body_picked`]).
    /// The group's own box is the whole group. Read off the
    /// committed document, the one the ops read.
    fn product_ui(&mut self, ui: &mut egui::Ui) {
        let selection = self.session.selection();
        let Some(node) = selection.seat_node() else {
            return;
        };
        let body = selection.seat_body();
        let doc = self.session.committed_doc();
        let read_of = |node, body| {
            crate::world::body_read(doc, node, body)
                .and_then(|read| crate::world::read_var(doc, &read))
        };
        // A piece of a group the product holds is that member of it.
        let whole = read_of(node, body);
        let (node, body) =
            if whole.is_some_and(|var| crate::world::product_read_of(doc, var).is_some()) {
                crate::group::body_picked(doc, node, body, selection.entity_name())
            } else {
                (node, body)
            };
        let read = read_of(node, body);
        let standing = self.session.run_standing();
        // Held itself, or listed by a group the product holds.
        let held = read.filter(|&var| {
            crate::group::in_product_for(doc, var, body)
                .is_some_and(|listed| listed.shows(doc, body))
        });
        let Settled {
            answer: act,
            waits: unread,
        } = self.session.product_act(node, body);
        let unread = unread.map(|waits| waits.said(doc));
        // What the body's standing says and the button that changes it
        // are blocks apart (`pane::hold`): the sentence arriving moves
        // no button under the pointer.
        super::hold::block(ui, "product said", |ui| {
            if held.is_some() {
                crate::widgets::message(ui, "in the product");
            }
        });
        // A node that makes a body is offered the door, greyed with what
        // it waits for until the add would put a body in the product. The
        // product's own are offered it only while the door would bring
        // more in: a body mated to them since.
        let op = super::hold::block(ui, "product act", |ui| {
            let out = held.map(|var| crate::group::take_out_label(doc, var, body));
            let taken = out
                .is_some_and(|label| {
                    crate::widgets::losing(ui, "take out", (node, body), |ui| {
                        ui.add(egui::Button::new(label).wrap())
                    })
                })
                .then_some(SessionOp::TakeFromProduct { node, body });
            let Some(act) = act.filter(|act| {
                held.is_none() || (act.joins && (act.held.is_none() || unread.is_some()))
            }) else {
                return taken;
            };
            let waits = if unread.is_some() {
                unread.as_deref()
            } else if !crate::world::has_a_body_to_add(doc, &standing, node, body) {
                Some(PRODUCT_WAITS_FOR_A_VALUE)
            } else if held.is_none() && !crate::world::is_drawn(doc, &standing, node) {
                Some(PRODUCT_WAITS_FOR_A_PICTURE)
            } else {
                act.held.as_deref()
            };
            let add = egui::Button::new(act.label.as_str()).wrap();
            let added = crate::widgets::gated_button(ui, add, waits, None)
                .then_some(SessionOp::AddToProduct { node, body });
            taken.or(added)
        });
        self.ops.extend(op);
    }

    /// **One row per value**: a slot, its field (numbers AND
    /// expressions, one widget) and its doors behind one `…` at the row's
    /// right edge ([`Self::value_doors_ui`]). A used `range…` door's
    /// state is on the row, beside the doors ([`Self::range_state_ui`]);
    /// a naming field and the doors to the variables the slot reads
    /// ([`edit_doors`]) are drawn under it.
    pub(crate) fn slot_row_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, row: &SlotRow) {
        let beside = crate::widgets::row(ui, |ui| {
            ui.label(row.label.as_str());
            // The field is all the row holds besides its doors
            // and its words, so an expression has the rest.
            let mut after = Vec::new();
            if row.structural {
                after.push(WHOLE_NUMBER.to_owned());
            }
            let mut room = left_after(ui, &after) - crate::widgets::doors_width(ui);
            // A range state's cell is budgeted while a reading
            // stands for the field, so the field gives it room
            // and the doors stay where they stand; not where that
            // would leave no room for a number, since the state is
            // then under the row.
            let number = crate::widgets::NumberField::room(ui, "");
            if self.has_range_reading(node, row) && room - range_cell_width(ui) >= number {
                room -= range_cell_width(ui);
            }
            let field = self.slot_value_ui(ui, node, row, FieldRoom::Left(room));
            if row.structural {
                ui.weak(WHOLE_NUMBER);
            }
            // At the row's right edge, so every row's doors stand
            // in one column and none moves as its field's text
            // does.
            crate::widgets::at_the_right_edge(ui, |ui| {
                self.slot_doors_ui(ui, node, row, field.as_ref(), true);
                self.beside_the_doors_ui(ui, node, row)
            })
        })
        .inner;
        self.edit_doors_ui(ui, [row]);
        self.range_line_ui(ui, node, row, beside.range_under);
        self.offers_line_ui(ui, node, &[(row, "")], beside.offers_under);
        self.slot_notes_ui(ui, node, row);
    }

    /// **What stands beside a value's `…`**, right to left in what its row
    /// has left: the state of a range run, then an offer. Each is there
    /// where it fits whole, so neither lies over the row's number nor goes
    /// past its left edge, and under the row where it does not, which is
    /// what this answers. The `…` is drawn first, and moves for neither.
    fn beside_the_doors_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        row: &SlotRow,
    ) -> Beside {
        let mut beside = Beside {
            range_under: false,
            offers_under: false,
        };
        if self.has_range_reading(node, row) {
            if range_cell_width(ui) <= ui.available_width() {
                ui.horizontal(|ui| self.range_state_ui(ui, node, row));
            } else {
                beside.range_under = true;
            }
        }
        let offered = self.offers_of(node, &[(row, "")]);
        if !offered.is_empty() {
            if offers_width(ui, &offered) <= ui.available_width() {
                ui.horizontal(|ui| self.offer_doors(ui, node, offered));
            } else {
                beside.offers_under = true;
            }
        }
        beside
    }

    /// **A row's range state on a line of its own under it**, where it is
    /// `shown` there: the line it has on the row, one line high whatever
    /// the run writes, in a block of its own (`pane::hold`).
    fn range_line_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, row: &SlotRow, shown: bool) {
        super::hold::block(ui, ("range state", node, row.slot), |ui| {
            if shown {
                crate::widgets::row(ui, |ui| self.range_state_ui(ui, node, row));
            }
        });
    }

    /// **A row's offers on a line of their own under it**, where they are
    /// `shown` there: a block of its own (`pane::hold`), keyed by the slots
    /// it offers for, since the line comes and goes.
    fn offers_line_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        rows: &[(&SlotRow, &str)],
        shown: bool,
    ) {
        let slots: Vec<SlotId> = rows.iter().map(|(row, _)| row.slot).collect();
        super::hold::block(ui, ("offers", node, slots), |ui| {
            let offered = self.offers_of(node, rows);
            if shown && !offered.is_empty() {
                crate::widgets::row(ui, |ui| self.offer_doors(ui, node, offered));
            }
        });
    }

    /// **The one value field: a number AND an expression.**
    ///
    /// It is a `DragValue` — the scrub gesture is the widget's whole
    /// point — wearing a `custom_parser`, which is egui's seam for a
    /// field whose text is not necessarily a number: a parser that
    /// answers `None` rejects the text and leaves the value alone,
    /// which is exactly what an expression needs. So what a user typed
    /// is read once, by [`crate::props::field_edit`], and takes one of two
    /// doors: a bare number through `SessionOp::SetSlot`, anything
    /// else — an operator, a variable, a unit — through
    /// `SessionOp::SetSlotExpression`. The panel parses nothing.
    ///
    /// The field commits on Enter or on leaving it
    /// (`update_while_editing(false)`), never per keystroke: half of
    /// `thickness * 2` is a parse refusal at best and a DIFFERENT
    /// variable at worst.
    ///
    /// The number is shown in the unit the slot is WRITTEN in, dragged
    /// to round numbers of that same unit, and authored back through the same
    /// factor ([`FieldWriting`], the text door's one-multiply
    /// semantics), the unit said after the number
    /// ([`FieldShowing::unit`]): the field is where the unit is read,
    /// and its doors' unit door is where it is changed.
    /// `room` is the room the row gives the field ([`FieldRoom`]).
    pub(crate) fn slot_value_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        row: &SlotRow,
        room: FieldRoom,
    ) -> Option<egui::Response> {
        let at = EntryField::Slot {
            node,
            slot: row.slot,
        };
        if let Some(text) = self.drafts.reenter(&at) {
            self.ops.push(SessionOp::SetSlotExpression {
                node,
                slot: row.slot,
                text,
            });
        }
        let draft = self.drafts.standing(&at);
        // **The panel's value field, both doors and the gesture** —
        // the variable row's field is this same call with its own
        // two operations. What a slot contributes is what the field
        // shows and what its edit opens on ([`slot_showing`]): a
        // number typed over a driven slot's reading is no echo of
        // anything, so it replaces the expression even when the number
        // happens to match.
        let field = value_field_ops(
            ui,
            Some(crate::widgets::slot_field_key(node, row.slot)),
            FieldShowing {
                room,
                unit: unit_in_field(row, *self.notation),
                stops: None,
                ..slot_showing(row, None, draft, *self.notation)
            },
            value_gesture(ValueGestureName::Slot {
                node,
                slot: row.slot,
            }),
            slot_doors(node, row.slot),
            self.ops,
        );
        // Escape at a field holding refused text gives it back the
        // value the document holds: in the field, or with nothing
        // focused once Enter has left it. An Escape typed into ANOTHER
        // field is that field's.
        if draft.is_some()
            && crate::widgets::escape::take_for_refused_text(
                ui.ctx(),
                field.as_ref().map(|field| field.id),
            )
        {
            self.drafts.release(&EntryField::Slot {
                node,
                slot: row.slot,
            });
        }
        // A creation's default, focused once for the person to type
        // over ([`crate::drafts::Drafts::slot_focus`]).
        if self.drafts.slot_focus == Some((node, row.slot)) {
            self.drafts.slot_focus = None;
            if let Some(field) = &field {
                crate::widgets::type_over(&field.ctx, field.id);
            }
        }
        field
    }

    /// **What stands under a row of a profile editor's held fields**
    /// (`pane::profile`'s `held_field`): a door opened from the row's
    /// menu ([`Self::held_slot_door_menu_ui`]) to the variables the
    /// row's fields read ([`edit_doors`]), then each slot's notes
    /// ([`Self::slot_notes_ui`]): its refused text, its reading, its
    /// range reading and its naming field; its refused text the held
    /// row says, under its fields. Each row is the committed
    /// slot's, as the document holds it: the slot every door here acts
    /// on.
    pub(crate) fn held_slot_doors_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        rows: &[(SlotRow, String)],
    ) {
        self.edit_doors_ui(ui, rows.iter().map(|(row, _)| row));
        // On a line of their own, so taking one moves no row (README,
        // `same value as`).
        let tagged: Vec<(&SlotRow, &str)> = (rows.iter())
            .map(|(row, name)| (row, name.as_str()))
            .collect();
        self.offers_line_ui(ui, node, &tagged, true);
        // The refused text is said by the held row, once, under its
        // fields (`pane::profile`): here, the readings and the naming
        // field.
        for (row, _) in rows {
            self.slot_readings_ui(ui, node, row, RangeShown::Under);
            self.name_field_ui(ui, node, row.slot);
        }
    }

    /// **The doors of a profile step's held fields, in its handle's
    /// menu**: the doors menu's list ([`crate::widgets::doors_list`])
    /// once per dimension the row's fields share, so a unit door writes
    /// only fields it can (a point's two coordinates, not the angle
    /// beside them). The offers stand under the row
    /// ([`Self::held_slot_doors_ui`]).
    pub(crate) fn held_slot_door_menu_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        rows: &[(SlotRow, String)],
    ) {
        let mut dimensions: Vec<Dimension> = Vec::new();
        for (row, _) in rows {
            if !dimensions.contains(&row.dimension) {
                dimensions.push(row.dimension);
            }
        }
        for dimension in dimensions {
            let tagged: Vec<(&SlotRow, &str)> = rows
                .iter()
                .filter(|(row, _)| row.dimension == dimension)
                .map(|(row, name)| (row, name.as_str()))
                .collect();
            let (doors, writable) = self.value_doors(node, &tagged, true);
            let picked = crate::widgets::doors_list(ui, &doors);
            self.door_picked(ui.ctx(), node, &tagged, &writable, picked);
        }
    }

    /// **A held field's right-click doors**: the doors menu of its one
    /// committed slot, opened from the `field` the profile editor drew
    /// for it ([`crate::widgets::doors_context`]).
    pub(crate) fn held_slot_context_doors(
        &mut self,
        node: RecipeNodeId,
        (row, name): (&SlotRow, &str),
        field: &egui::Response,
    ) {
        if !field.secondary_clicked() && !field.context_menu_opened() {
            return;
        }
        let rows = [(row, name)];
        let (doors, writable) = self.value_doors(node, &rows, true);
        let picked = crate::widgets::doors_context(field, &doors);
        self.door_picked(&field.ctx, node, &rows, &writable, picked);
    }

    /// The written-unit picker for a document variable's row.
    ///
    /// **"How do I want this number written" is an edit**, here as at
    /// a slot row: the notation rides on the declaration and persists,
    /// so the picker emits `SessionOp::SetVariableUnit` and the change
    /// enters the history like any other.
    ///
    /// The row asks for it with the unit `written` the value is shown
    /// in, which is [`unit_shown`]'s answer: none for a dimension with
    /// no units to choose between (`Scalar`, `Count`), so the row's
    /// width and what it draws are one fact.
    ///
    /// The combo itself is `widgets::pick_unit`, the creation forms'
    /// — the options, the width and the selected row are one
    /// question at every picker in the chrome. What this row adds is
    /// that a pick is an EDIT, and that re-picking the row already
    /// shown is not one.
    pub(crate) fn variable_unit_ui(
        &mut self,
        ui: &mut egui::Ui,
        var: VarId,
        dimension: Dimension,
        written: UnitDef,
    ) {
        if let Some(unit) = pick_unit(
            ui,
            "variable_unit",
            &var.full().to_string(),
            dimension,
            written,
        ) && unit != written
        {
            self.ops.push(SessionOp::SetVariableUnit { var, unit });
        }
    }

    /// **What a value's unit door offers for `rows`**: `None` where it
    /// offers nothing (no rows, or a dimension with no units to choose
    /// between); else its choices, each component with the unit it is
    /// shown in or what `SetSlotUnit` would refuse it with, and the unit
    /// they agree on.
    fn unit_picker<'r>(&self, node: RecipeNodeId, rows: &'r [SlotRow]) -> Option<UnitPicker<'r>> {
        let first = rows.first()?;
        let options = unit_choices(first.dimension);
        if options.is_empty() {
            return None;
        }
        let mut writable: Vec<(&SlotRow, Option<UnitDef>)> = Vec::new();
        let mut refused: Vec<(&SlotRow, Refusal)> = Vec::new();
        for row in rows {
            match self.session.slot_unit_refusal(node, row.slot) {
                Some(refusal) => refused.push((row, refusal)),
                None => writable.push((
                    row,
                    props::rendering_unit(row.dimension, row.unit, *self.notation),
                )),
            }
        }
        let first_unit = writable.first().and_then(|(_, unit)| *unit);
        let common = writable
            .iter()
            .all(|(_, unit)| *unit == first_unit)
            .then_some(first_unit)
            .flatten();
        Some(UnitPicker {
            options,
            writable,
            refused,
            common,
        })
    }

    /// The doors to the variables `rows` read ([`edit_doors`]), one
    /// line for the whole row.
    fn edit_doors_ui<'r>(
        &mut self,
        ui: &mut egui::Ui,
        rows: impl IntoIterator<Item = &'r SlotRow>,
    ) {
        match edit_doors(ui, self.session.doc(), rows) {
            Some(Door::Edit(var)) => self.drafts.variable_focus = Some(VariableFocus::Var(var)),
            Some(Door::Follow(selection)) => self.ops.push(SessionOp::Follow(selection)),
            None => {}
        }
    }

    /// What a slot has to SAY, under its row: why the text its field
    /// holds was refused ([`refused_words`]), its readings
    /// ([`Self::slot_readings_ui`]), then its naming field.
    fn slot_notes_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, row: &SlotRow) {
        let standing = (self.drafts)
            .standing(&EntryField::Slot {
                node,
                slot: row.slot,
            })
            .map(|text| {
                if let Some(fault) = props::number_fault(row.dimension, text) {
                    return Some(standing_words(&Refusal::Dimension(fault), row.dimension));
                }
                match crate::session::parse_text(self.session.committed_doc(), text) {
                    Err(refused) => Some(refused_words(&refused, row.dimension)),
                    Ok(formula) => (formula.dim() != row.dimension && !formula.is_zero())
                        .then(|| wrong_kind_words(formula.dim(), row.dimension)),
                }
            });
        super::hold::block(ui, ("refused", node, row.slot), |ui| {
            if let Some(refused) = standing {
                standing_note(ui, &self.theme, refused);
            }
        });
        // The bound the node's failure states for this slot, beside the
        // field its lead opens, in a block of its own: a failure that
        // lands later moves no row under the pointer.
        let bound = self.slot_bound(node, row.slot);
        super::hold::block(ui, ("bound", node, row.slot), |ui| {
            if let Some(bound) = bound {
                crate::widgets::message_toned(ui, bound, &self.theme, Tone::Actionable);
            }
        });
        self.slot_readings_ui(ui, node, row, RangeShown::OnTheRow);
        self.name_field_ui(ui, node, row.slot);
    }

    /// **The bound `node`'s failure states for `slot`**, "49.9 mm builds",
    /// told in the frame's working notation: read off the lead its
    /// failed row offers for the slot ([`ViewerBehavior::failed_rows`]).
    fn slot_bound(&self, node: RecipeNodeId, slot: pncad::document::SlotId) -> Option<String> {
        self.failed_row(node)?
            .offers
            .iter()
            .find_map(|offer| match offer {
                crate::recourse::Offer::Lead(crate::recourse::Lead::Slot { slot: at, .. })
                    if *at == slot =>
                {
                    offer.bound(*self.notation)
                }
                _ => None,
            })
    }

    /// The notes a slot says under its row ([`slot_notes`]), in a hold
    /// block of their own: a reading that lands later moves no row
    /// under the pointer. Where the row has no room for its `range…`
    /// reading ([`RangeShown::Under`]), the reading and its stop are
    /// here too.
    fn slot_readings_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        row: &SlotRow,
        range: RangeShown,
    ) {
        let target = RangeTarget::Slot {
            node,
            slot: row.slot,
        };
        let (lines, proving) = match range {
            RangeShown::Under => self.range_lines(&target),
            RangeShown::OnTheRow => (Vec::new(), false),
        };
        super::hold::block(ui, ("readings", node, row.slot), |ui| {
            let clicked = slot_notes(
                ui,
                &self.theme,
                row,
                &lines,
                self.session.doc(),
                *self.notation,
            );
            self.ops.extend(clicked.map(SessionOp::Follow));
        });
        // The stop, a door, in a block of its own under the readings: a
        // reading that grows above it is taken up by the hold.
        super::hold::block(ui, ("readings_stop", node, row.slot), |ui| {
            if proving && stop_link(ui) {
                self.ops.push(SessionOp::StopRange);
            }
        });
    }

    /// **A used `range…` door's state, on its row** or the line under it
    /// ([`Self::range_line_ui`]), `proven 5…20 mm`: the reading's first line, in a
    /// cell of fixed width ([`range_cell_width`]) on one line, cut short
    /// where it is longer, the whole reading on its hover; beside it a
    /// slot of fixed width that holds the run's stop while it proves.
    /// Nothing the run writes changes the row's height or moves its
    /// doors: the cell is the same size whatever it says. Nothing while
    /// no run was taken for the field.
    fn range_state_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, row: &SlotRow) {
        let target = RangeTarget::Slot {
            node,
            slot: row.slot,
        };
        let (lines, proving) = self.range_lines(&target);
        let Some(first) = lines.first() else {
            return;
        };
        let doc = self.session.doc();
        let height = ui.spacing().interact_size.y;
        // The stop's slot stands rightmost, nearest the doors, drawn empty
        // once the run has stopped: first on the row, which is laid right to
        // left, and last on a line of its own.
        let stop_width = text_width(ui, STOP, egui::TextStyle::Body);
        let mut stop = |ui: &mut egui::Ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(stop_width, height),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.set_min_width(stop_width);
                    if proving && stop_link(ui) {
                        self.ops.push(SessionOp::StopRange);
                    }
                },
            );
        };
        let beside = ui.layout().prefer_right_to_left();
        let width = if beside {
            stop(ui);
            RANGE_STATE_WIDTH
        } else {
            let line = ui.available_size_before_wrap().x;
            (line - stop_width - ui.spacing().item_spacing.x).max(RANGE_STATE_WIDTH)
        };
        let state = crate::nodes::said_in(doc, first);
        let detail: Vec<String> = lines
            .iter()
            .map(|line| crate::nodes::said_in(doc, line))
            .collect();
        let said = crate::app::toned(state, &self.theme, Tone::Advisory);
        let said = egui::Label::new(said).truncate();
        let cell = if beside {
            ui.add_sized(egui::vec2(width, height), said)
        } else {
            let from_the_left = egui::Layout::left_to_right(egui::Align::Center);
            let line = ui.allocate_ui_with_layout(egui::vec2(width, height), from_the_left, |ui| {
                ui.set_min_width(width);
                ui.add(said)
            });
            line.inner
        };
        let _ = cell.on_hover_text(detail.join("\n"));
        if !beside {
            stop(ui);
        }
    }
    /// **The offer a typed value earns** (D10), on its row's doors
    /// line: `same value as`, then one menu per row on offer — its
    /// arrow alone for a row drawn without a tag. The menu lists each existing
    /// variable of equal value as a button whose click makes the slot
    /// read it ([`SessionOp::SetSlotVariable`]), and a button that
    /// declines, keeping the variable the typing minted
    /// ([`SessionOp::DeclineOffer`]). An unnamed variable's button
    /// opens the naming field instead, empty: a variable two slots
    /// share has a name (VR2), and the commit names it and shares it as
    /// one step. Nothing is drawn while nothing is offered
    /// (`DocSession::offered`).
    ///
    /// **A menu on a line the row already has**, where that has the room
    /// ([`Self::beside_the_doors_ui`]), so an offer arriving moves no row
    /// under the pointer.
    fn offer_doors(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        offered: Vec<(SlotId, String, Vec<props::Offered>)>,
    ) {
        crate::widgets::message_toned(ui, OFFERED, &self.theme, Tone::Advisory);
        for (slot, tag, offered) in offered {
            crate::widgets::arrow_menu(ui, &tag, OFFERED, |ui| {
                for offer in offered {
                    let named = self.session.committed_doc().var_name(offer.var).is_some();
                    let hover = if named { OFFER_HOVER } else { SHARE_HOVER };
                    if !ui
                        .button(offer.label.as_str())
                        .on_hover_text(hover)
                        .clicked()
                    {
                        continue;
                    }
                    if named {
                        self.ops.push(SessionOp::SetSlotVariable {
                            node,
                            slot,
                            var: offer.var,
                            name: None,
                        });
                    } else {
                        self.open_name_field(ui.ctx(), node, slot, offer.var, true);
                    }
                }
                let keep = ui.button(KEEP_SEPARATE).on_hover_text(DECLINE_HOVER);
                if crate::widgets::clicked_away(&keep) {
                    self.ops.push(SessionOp::DeclineOffer { node, slot });
                }
            });
        }
    }

    /// **What is offered for each of `rows`** ([`Self::offer_doors`]), with
    /// its tag: those with nothing on offer left out.
    fn offers_of(
        &self,
        node: RecipeNodeId,
        rows: &[(&SlotRow, &str)],
    ) -> Vec<(SlotId, String, Vec<props::Offered>)> {
        rows.iter()
            .map(|(row, tag)| {
                let offered = self.session.offered(node, row.slot);
                (row.slot, (*tag).to_owned(), offered)
            })
            .filter(|(_, _, offered)| !offered.is_empty())
            .collect()
    }

    /// **Open the naming field** for `var`, the variable `slot` reads
    /// (`share`: on offer there, to be shared once named), empty, and
    /// taking the keyboard as it is drawn.
    fn open_name_field(
        &mut self,
        ctx: &egui::Context,
        node: RecipeNodeId,
        slot: SlotId,
        var: VarId,
        share: bool,
    ) {
        self.drafts.name_draft = Some(NameDraft {
            node,
            slot,
            var,
            share,
            text: String::new(),
        });
        crate::widgets::open_door(ctx, name_field_id(node, slot, var));
    }

    /// The unnamed variable `row`'s slot reads, which its naming
    /// button names — `None` where it reads a named one, or none.
    fn unnamed(&self, node: RecipeNodeId, row: &SlotRow) -> Option<VarId> {
        let doc = self.session.committed_doc();
        let var = doc.slot(node, row.slot)?;
        (doc.var_name(var).is_none() && doc.var(var).is_some()).then_some(var)
    }

    /// **The naming field**, under the row whose button opened it: the
    /// person's text, committed as one
    /// [`SessionOp::RenameVar`] of the variable the field was opened
    /// for — or, opened from an offer, as the
    /// [`SessionOp::SetSlotVariable`] that names it and makes the slot
    /// read it — on its button or Enter, abandoned on `cancel`. A text
    /// that is no name disables the commit and says why on hover, in
    /// the name door's words.
    ///
    /// The field stands while that variable is unnamed and the slot
    /// reads it, or it is still on offer there ([`NameDraft`]): a
    /// commit the door takes names it, and the field closes on the next
    /// frame; a commit the door refuses (a name taken) leaves it
    /// unnamed, so the field and its text stay for the person to amend.
    fn name_field_ui(&mut self, ui: &mut egui::Ui, node: RecipeNodeId, slot: SlotId) {
        let Some(draft) = &self.drafts.name_draft else {
            return;
        };
        if (draft.node, draft.slot) != (node, slot) {
            return;
        }
        let (var, share) = (draft.var, draft.share);
        let doc = self.session.committed_doc();
        let opened_for = if share {
            self.session
                .offered(node, slot)
                .iter()
                .any(|offer| offer.var == var)
        } else {
            doc.slot(node, slot) == Some(var)
        };
        if !opened_for || doc.var_name(var).is_some() {
            self.drafts.name_draft = None;
            return;
        }
        let mut commit = None;
        let mut cancel = false;
        crate::widgets::row(ui, |ui| {
            let Some(draft) = self.drafts.name_draft.as_mut() else {
                return;
            };
            let field = crate::widgets::door_field(
                ui,
                egui::TextEdit::singleline(&mut draft.text).desired_width(120.0),
                name_field_id(node, slot, var),
            );
            let entered = crate::widgets::entered(ui, &field);
            let name = VarName::new(draft.text.trim());
            let button = ui.add_enabled(name.is_ok(), egui::Button::new("Name").small());
            let button = match &name {
                Ok(_) => button,
                Err(fault) => button.on_disabled_hover_text(fault.to_string()),
            };
            if entered || button.clicked() {
                commit = name.ok();
            }
            cancel = ui.add(egui::Button::new("cancel").small()).clicked();
        });
        if let Some(name) = commit {
            self.ops.push(if share {
                SessionOp::SetSlotVariable {
                    node,
                    slot,
                    var,
                    name: Some(name),
                }
            } else {
                SessionOp::RenameVar {
                    var,
                    name: Some(name),
                }
            });
        } else if cancel {
            self.drafts.name_draft = None;
        }
    }

    /// Whether a `range?` run for `target` is proving: its button then
    /// starts it again, dropping what it has proven.
    fn proving(&self, target: &RangeTarget) -> bool {
        self.session
            .range()
            .is_some_and(|reading| reading.target == *target && reading.proving())
    }

    /// **The session's `range?` reading for `target`**: its lines, and
    /// whether the run is still proving. No lines while no run was taken
    /// for that field, or the document changed since.
    /// Whether a `range?` reading stands for `row`'s field.
    fn has_range_reading(&self, node: RecipeNodeId, row: &SlotRow) -> bool {
        let target = RangeTarget::Slot {
            node,
            slot: row.slot,
        };
        self.session
            .range()
            .is_some_and(|reading| reading.target == target)
    }

    fn range_lines(&self, target: &RangeTarget) -> (Vec<Sentence>, bool) {
        self.session
            .range()
            .filter(|reading| reading.target == *target)
            .map_or((Vec::new(), false), |reading| {
                (reading.said_lines(self.session.doc()), reading.proving())
            })
    }

    /// **One slot's doors menu** ([`crate::widgets::doors_menu`]): its
    /// `…`, which a right-click on its `field` also opens, offering its
    /// unit, its range run and, where its variable has no name and
    /// `naming` holds, naming it. What a door opens is drawn under the
    /// row by [`Self::slot_notes_ui`].
    pub(crate) fn slot_doors_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        row: &SlotRow,
        field: Option<&egui::Response>,
        naming: bool,
    ) {
        self.value_doors_ui(ui, node, &[(row, "")], field, naming);
    }

    /// **A value row's doors menu**: [`Self::slot_doors_ui`] over the
    /// components of one value, each tagged, under one unit door that
    /// writes every literal component.
    pub(crate) fn value_doors_ui(
        &mut self,
        ui: &mut egui::Ui,
        node: RecipeNodeId,
        rows: &[(&SlotRow, &str)],
        field: Option<&egui::Response>,
        naming: bool,
    ) {
        let Some((first, _)) = rows.first() else {
            return;
        };
        let (doors, writable) = self.value_doors(node, rows, naming);
        let salt = ("doors", node.0, format!("{:?}", first.slot));
        let picked = crate::widgets::doors_menu(ui, salt, field, &doors);
        self.door_picked(ui.ctx(), node, rows, &writable, picked);
    }

    /// **What a value's doors offer** ([`Self::value_doors_ui`]), and
    /// the components a unit pick writes.
    fn value_doors(
        &self,
        node: RecipeNodeId,
        rows: &[(&SlotRow, &str)],
        naming: bool,
    ) -> (crate::widgets::ValueDoors, Vec<SlotId>) {
        let owned: Vec<SlotRow> = rows.iter().map(|(row, _)| (*row).clone()).collect();
        let picker = self.unit_picker(node, &owned);
        let writable: Vec<SlotId> = picker
            .as_ref()
            .map(|picker| picker.writable.iter().map(|(row, _)| row.slot).collect())
            .unwrap_or_default();
        let unit = picker.map(|picker| {
            let refusals: Vec<String> = picker
                .refused
                .iter()
                .map(|(_, refusal)| crate::shown(refusal))
                .collect();
            let refusals = refusals.join("\n");
            let written: Vec<String> = picker
                .writable
                .iter()
                .map(|(row, _)| row.label.clone())
                .collect();
            let skipped: Vec<String> = picker
                .refused
                .iter()
                .map(|(row, _)| row.label.clone())
                .collect();
            crate::widgets::UnitDoor {
                options: picker.options,
                shown: picker.common,
                refused: picker.writable.is_empty().then(|| refusals.clone()),
                skips: (!picker.writable.is_empty() && !picker.refused.is_empty()).then(|| {
                    format!(
                        "a pick writes {} and skips {}:\n{refusals}",
                        written.join(", "),
                        skipped.join(", "),
                    )
                }),
            }
        });
        let slots = rows
            .iter()
            .map(|(row, tag)| {
                let target = RangeTarget::Slot {
                    node,
                    slot: row.slot,
                };
                let range = match self.session.range_refusal(&target) {
                    Some(refusal) => Err(crate::shown(&refusal)),
                    None => Ok(self.proving(&target)),
                };
                let doors = crate::widgets::SlotDoors {
                    name: naming && self.unnamed(node, row).is_some(),
                    range,
                };
                ((*tag).to_owned(), doors)
            })
            .collect();
        (crate::widgets::ValueDoors { unit, slots }, writable)
    }

    /// **What a door picked in a value's doors menu does**: naming opens
    /// the naming field under the row, a range starts its run, and a
    /// unit is written into every `writable` component, in one op.
    fn door_picked(
        &mut self,
        ctx: &egui::Context,
        node: RecipeNodeId,
        rows: &[(&SlotRow, &str)],
        writable: &[SlotId],
        picked: Option<DoorPicked>,
    ) {
        match picked {
            Some(DoorPicked::Name(i)) => {
                if let Some((row, _)) = rows.get(i)
                    && let Some(var) = self.unnamed(node, row)
                {
                    self.open_name_field(ctx, node, row.slot, var, false);
                }
            }
            Some(DoorPicked::Range(i)) => {
                if let Some((row, _)) = rows.get(i) {
                    self.ops.push(SessionOp::ProveRange {
                        target: RangeTarget::Slot {
                            node,
                            slot: row.slot,
                        },
                    });
                }
            }
            Some(DoorPicked::Unit(unit)) => self.ops.push(SessionOp::SetSlotUnit {
                node,
                slots: writable.to_vec(),
                unit,
            }),
            None => {}
        }
    }

    /// **A free variable's doors menu**: its `…`, which a right-click
    /// on its field also opens, offering its range run. Its unit and
    /// dimension are pickers on its row.
    fn variable_doors_ui(&mut self, ui: &mut egui::Ui, var: VarId, field: Option<&egui::Response>) {
        let target = RangeTarget::Variable { var };
        let range = match self.session.range_refusal(&target) {
            Some(refusal) => Err(crate::shown(&refusal)),
            None => Ok(self.proving(&target)),
        };
        let doors = crate::widgets::ValueDoors {
            unit: None,
            slots: vec![(
                String::new(),
                crate::widgets::SlotDoors { name: false, range },
            )],
        };
        let salt = ("variable-doors", var.full().to_string());
        if let Some(DoorPicked::Range(_)) = crate::widgets::doors_menu(ui, salt, field, &doors) {
            self.ops.push(SessionOp::ProveRange { target });
        }
    }

    /// The `range?` reading and button for a DOCUMENT VARIABLE — the one
    /// field that is not a slot: the reading on its own lines, its stop
    /// while it proves, and the button under them.
    pub(crate) fn variable_range_ui(&mut self, ui: &mut egui::Ui, row: &VariableRow) {
        let target = RangeTarget::Variable { var: row.var };
        let (lines, proving) = self.range_lines(&target);
        let asked = range_notes(ui, &self.theme, &lines, self.session.doc(), proving);
        self.ops.extend(asked.followed.map(SessionOp::Follow));
        if asked.stop {
            self.ops.push(SessionOp::StopRange);
        }
    }
}

/// What the row of a count says beside its field: what it takes.
const WHOLE_NUMBER: &str = "whole number";

/// **An assertion's bound shape row**, `must be: at least`: the shapes
/// its claim can take ([`crate::combine::shape_choices`]), the one it
/// has chosen. It is named by what it chooses, and the value's row under
/// it is the bound. Answers
/// the shape a click chose, where it is another, and draws nothing for a
/// claim with no choice of bound.
pub(crate) fn bound_shape_row(ui: &mut egui::Ui, claim: &Claim) -> Option<BoundShape> {
    let held = claim.shape()?;
    let mut chosen = held;
    crate::widgets::row(ui, |ui| {
        ui.label("must be");
        for &(shape, label) in crate::combine::shape_choices(claim) {
            ui.radio_value(&mut chosen, shape, label);
        }
    });
    (chosen != held).then_some(chosen)
}

/// **A selected node's heading**: as the landed document holds it
/// ([`crate::nodes::node_label`]) — the document the picture and the
/// face header beside it speak — and, where that document does not hold
/// it (deleted, or not landed yet), as the last document that held it
/// spoke it (`DocSession::selection_said`).
fn selected_node_heading(
    landed: Option<&Doc<ProfileProgram>>,
    files: &crate::parts::PartFiles,
    said: &HeldNodes,
    node: RecipeNodeId,
) -> Sentence {
    match landed.filter(|doc| doc.node(node).is_some()) {
        Some(doc) => crate::relations::Related::node(doc, node, files)
            .said()
            .clone(),
        None => Sentence::from(crate::nodes::spelled(&said.spoken(node))),
    }
}

/// **Which way a relation row reads**: what the node reads, or what
/// reads the node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Direction {
    /// `profile: Profile 1`.
    Reads,
    /// `profile of: Revolve 3`.
    ReadBy,
}

impl Direction {
    /// The heading over the rows.
    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Reads => "reads",
            Self::ReadBy => "read by",
        }
    }

    /// The fold its rows are under in the inspector.
    pub(crate) fn fold(self) -> &'static str {
        match self {
            Self::Reads => "Reads",
            Self::ReadBy => "Read by",
        }
    }

    /// A row's seat, as its line opens.
    pub(crate) fn seat(self, seat: crate::relations::Seat) -> String {
        match self {
            Self::Reads => format!("{}:", seat.label()),
            Self::ReadBy => format!("{} of:", seat.label()),
        }
    }
}

/// **What edits a node**, as one value the inspector draws by matching
/// on (`ViewerBehavior::edit_surface_ui`): so "carries no parameters"
/// is the one arm with nothing else to draw, and cannot be said over a
/// profile's editor.
#[derive(Clone, Debug)]
pub(crate) enum EditSurface {
    /// Its slot rows, one per value; for a profile the editor cannot
    /// hold, under why it cannot.
    Slots {
        /// The rows.
        rows: Vec<SlotRow>,
        /// Why the profile editor does not hold it, where it is a
        /// profile.
        unheld: Option<String>,
    },
    /// The profile editor, whose fields are its slots'.
    Profile,
    /// A placement: its slot rows, then its mates and the door to its
    /// editor.
    Placement(Vec<SlotRow>),
    /// Nothing edits it.
    Nothing,
}

/// What a click on a placement's controls asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct PlacementClicks {
    /// The mate whose remove button was clicked.
    pub(crate) remove: Option<MateRef>,
    /// The placement whose editor was asked for.
    pub(crate) edit: Option<RecipeNodeId>,
}

/// **One door onto the placement editor**: the placement it opens on, and
/// what its button says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlacementDoor {
    pub(crate) placement: RecipeNodeId,
    pub(crate) says: String,
    /// What the editor is for, on hover.
    pub(crate) edits: &'static str,
    /// What the button says on hover besides: the body copied, by its tag, which
    /// tells two of one name apart (G4).
    pub(crate) hover: Option<String>,
}

/// **The doors onto the editors of `placements`**
/// ([`crate::world::placements_through`]), each saying what it moves, no
/// two alike: [`EDIT_PLACEMENT`] alone for a copy of one body; for a piece
/// of a placed `⊔`, the piece within its group, its whole group, and each
/// group around that. A group with a label is named by it too.
pub(crate) fn placement_doors(
    doc: &Doc<ProfileProgram>,
    placements: &[RecipeNodeId],
) -> Vec<PlacementDoor> {
    let grouped = placements
        .iter()
        .any(|&at| crate::world::group_copied(doc, at).is_some());
    // The first is the piece's own where it copies no group; the groups
    // follow, innermost first.
    let own = usize::from(
        placements
            .first()
            .is_some_and(|&at| crate::world::group_copied(doc, at).is_none()),
    );
    placements
        .iter()
        .enumerate()
        .map(|(i, &placement)| {
            let copied = crate::world::copy_source(doc, placement, 0)
                .filter(|_| grouped)
                .map(|source| doc.spoken(source.operation));
            let moves = copied.as_ref().map(|body| {
                let group = match i.checked_sub(own) {
                    None => return format!("{} within its group", crate::nodes::called(doc, body)),
                    Some(0) => "its whole group".to_owned(),
                    Some(1) => "the outer group".to_owned(),
                    Some(out) => format!("the group {out} levels out"),
                };
                match body.label() {
                    Some(label) => format!("{group} ({})", label.as_str()),
                    None => group,
                }
            });
            PlacementDoor {
                placement,
                says: moves.map_or_else(
                    || EDIT_PLACEMENT.to_owned(),
                    |moves| format!("{EDIT_PLACEMENT} of {moves}"),
                ),
                edits: EDITS_PLACEMENT,
                hover: copied.as_ref().map(crate::nodes::node_hover),
            }
        })
        .collect()
}

/// **The doors a selection of `node`, through the entity `name`, offers**:
/// a datum's own editor ([`EDIT_DATUM`]), since it is placed as a copy is
/// and copies nothing; otherwise those of the placements it stands through
/// ([`placement_doors`]).
pub(crate) fn editor_doors(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    name: Option<&pncad::prelude::StableName>,
) -> Vec<PlacementDoor> {
    if doc.node(node).is_some_and(Node::is_datum) {
        return vec![PlacementDoor {
            placement: node,
            says: EDIT_DATUM.to_owned(),
            edits: EDITS_DATUM,
            hover: None,
        }];
    }
    placement_doors(doc, &crate::world::placements_through(doc, node, name))
}

/// The doors drawn as buttons, one under another; the placement clicked.
pub(crate) fn placement_door_buttons(
    ui: &mut egui::Ui,
    doors: &[PlacementDoor],
) -> Option<RecipeNodeId> {
    let mut clicked = None;
    for door in doors {
        let button = ui.small_button(&door.says).on_hover_text(door.edits);
        let button = match &door.hover {
            Some(hover) => button.on_hover_text(hover),
            None => button,
        };
        if button.clicked() {
            clicked = Some(door.placement);
        }
    }
    clicked
}

/// **A placement's mates and the doors onto its editor, drawn**: one
/// line per mate of `constraints`, said by its number in the bundle,
/// with the button that opens the placement editor with it struck out,
/// then the buttons that open the editor as it stands, one per placement
/// of `doors`. A value draws no line: its freedom is always set, so it has
/// no remove, and its number is the placement's slot row. A placement
/// that holds nothing yet has its doors alone.
pub(crate) fn placement_controls(
    ui: &mut egui::Ui,
    constraints: &[crate::nodes::ConstraintRow],
    doors: &[PlacementDoor],
) -> PlacementClicks {
    let mut clicks = PlacementClicks::default();
    for mate in constraints.iter().filter(|held| held.is_mate) {
        crate::widgets::row(ui, |ui| {
            ui.label(&mate.said);
            let removes = crate::widgets::losing(ui, "remove mate", mate.mate, |ui| {
                ui.small_button(REMOVE_CONSTRAINT)
            });
            if removes {
                clicks.remove = Some(mate.mate);
            }
        });
    }
    clicks.edit = placement_door_buttons(ui, doors);
    clicks
}

/// **A node's relation rows, drawn** ([`crate::relations::Relations`]):
/// under the direction's heading, each row its seat, then its entries,
/// then `through` and the named variable read, where there is one. Each
/// entry is a link that selects what it names, or words where it names
/// nothing this document holds. Nothing at all for no rows.
///
/// **A row whose seat `aim` opens the re-pick tool on carries the
/// tool's button** ([`ToolKind::button`]), and the answer is the tool a
/// click opened.
pub(crate) fn relation_rows(
    ui: &mut egui::Ui,
    on_screen: &Doc<ProfileProgram>,
    direction: Direction,
    rows: &[crate::relations::RelationRow],
    ops: &mut Vec<SessionOp>,
    aim: impl Fn(OperandSlot) -> Option<crate::combine::RepickTool>,
) -> Option<crate::combine::RepickTool> {
    if rows.is_empty() {
        return None;
    }
    let mut opened = None;
    ui.weak(direction.heading());
    for row in rows {
        crate::widgets::row(ui, |ui| {
            ui.label(direction.seat(row.seat));
            for entry in &row.entries {
                related_entry(ui, on_screen, entry, ops);
            }
            if let Some(through) = &row.through {
                ui.label(THROUGH);
                related_entry(ui, on_screen, through, ops);
            }
            let tool = match row.seat {
                crate::relations::Seat::Operand(slot) => aim(slot),
                crate::relations::Seat::Part | crate::relations::Seat::Constraint { .. } => None,
            };
            if let Some(tool) = tool
                && ui
                    .small_button(tool.button())
                    .on_hover_ui(|ui| {
                        ui.label(tool.hover());
                    })
                    .clicked()
            {
                opened = Some(tool);
            }
        });
    }
    opened
}

/// **Where a profile is drawn**, under its relations, which are folded:
/// **Draw on…**, which puts it on a face or a datum (a framed profile
/// has it on its frame's row too), and on a framed profile **Draw
/// free**, which takes it off its frame ([`SessionOp::DrawFree`]), its
/// hover saying what moves with it ([`crate::combine::moved_with`]).
/// Nothing for any other node. The answer is the tool a click opened.
fn drawn_on_ui(
    ui: &mut egui::Ui,
    session: &crate::session::DocSession,
    node: RecipeNodeId,
    tol: pncad::geom_core::Tol,
    ops: &mut Vec<SessionOp>,
) -> Option<crate::combine::RepickTool> {
    let doc = session.committed_doc();
    let Some(pncad::document::Node::Profile(profile)) = doc.node(node) else {
        return None;
    };
    let mut opened = None;
    crate::widgets::row(ui, |ui| {
        if profile.on.is_none() {
            ui.label("drawn free, in its own coordinates");
        }
        let tool = crate::combine::RepickTool::aimed(doc, node, OperandSlot::Frame, tol);
        if let Some(tool) = tool
            && ui
                .small_button(tool.button())
                .on_hover_ui(|ui| {
                    ui.label(tool.hover());
                })
                .clicked()
        {
            opened = Some(tool);
        }
        if profile.on.is_some() {
            // Said only on hover, read once per document change.
            let said = || {
                let moves = session.moved_with(node);
                crate::combine::moves_line(&moves, doc)
            };
            let free = ui.small_button(DRAW_FREE).on_hover_ui(|ui| {
                ui.label(format!(
                    "take it off its frame, into its own coordinates; {}",
                    said()
                ));
            });
            if free.clicked() {
                ops.push(SessionOp::DrawFree { node });
            }
        }
    });
    opened
}

/// The name a revolve's axis row opens with.
pub(crate) const AXIS_ROW: &str = "axis";

/// The button on a revolve's axis row that picks another line.
pub(crate) const PICK_AXIS: &str = "Re-pick…";

/// The button on a revolve's axis row that turns it the other way.
pub(crate) const FLIP: &str = "Flip";

/// The button that takes a profile off its frame.
pub(crate) const DRAW_FREE: &str = "Draw free";

/// The word between what a read reaches and the named variable it
/// reads it through; the placement editor's "copy of" row says it too.
pub(crate) const THROUGH: &str = "through";

/// One [`crate::relations::Related`], drawn ([`crate::widgets::sentence`]
/// against `on_screen`): its mention a link pushing its selection, the
/// rest words.
pub(crate) fn related_entry(
    ui: &mut egui::Ui,
    on_screen: &Doc<ProfileProgram>,
    entry: &crate::relations::Related,
    ops: &mut Vec<SessionOp>,
) {
    let said = crate::widgets::sentence(ui, entry.said(), on_screen, None);
    ops.extend(said.map(SessionOp::Follow));
}

/// **A picked entity's header**: the pick as the chrome says one
/// ([`PickedName`]), and the node its Delete deletes — the feature the
/// words name ([`PickedName::feature`]), so the button deletes what the
/// label names, and none is offered where they name none. It is the node [`crate::session::FaceSelection::feature`]
/// answers too, so the graph marks what the header deletes.
pub(crate) fn entity_header(
    picked: &PickedName<'_>,
    by: pncad::document::Speaker<'_>,
) -> (Sentence, Option<RecipeNodeId>) {
    (Said(picked, by).sentence(), picked.feature(by))
}

/// **What the selection's standing has to SAY, drawn**: the state of a
/// selection that no longer denotes ([`Standing::said`]), always quiet,
/// and the rebind count under a failed name. Draws nothing for a
/// selection that still denotes, or for none. Answers what a link in it
/// selects, when one was followed.
///
/// A picked entity's resolution was asked of the run that answers the
/// shown document, or is the selection's kept verdict
/// (`DocSession::standing`); `asked` is the document it was asked over
/// (`DocSession::standing_doc`), which its words are said against. Its
/// nodes are said from `landed`, each name within that run's tables; a
/// node it no longer holds, as `said` keeps it, the last document that
/// held it (`DocSession::selection_said`); by their tags when neither
/// says it. A node `on_screen` holds is a link.
///
/// A free function over the `Ui` so a headless drive can reach it
/// (`crate::pane::headless`).
pub(crate) fn standing_verdict(
    ui: &mut egui::Ui,
    theme: &Theme,
    standing: &Standing,
    landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    asked: Option<&Doc<ProfileProgram>>,
    said: &HeldNodes,
    on_screen: &Doc<ProfileProgram>,
) -> Option<Selection> {
    // With nothing landed, the document on screen says its nodes: a node
    // it holds is never "not in this document".
    let by = landed
        .map_or_else(
            || Speaker::of(on_screen),
            |landed| crate::frame::landed_speaker(Some(landed)),
        )
        .or_held(said);
    let followed = standing.said(asked, by).and_then(|line| {
        crate::widgets::sentence(ui, &line, on_screen, Some((theme, Tone::Advisory)))
    });
    if let Some(Resolution::Failed(failure)) = standing.unresolved()
        && !failure.offers.is_empty()
    {
        // A count and a fixed literal, so a name. Weak as secondary
        // text: the verdict above it carries the words, and this line
        // only counts what that verdict offers.
        ui.weak(format!(
            "{} rebind candidate(s) offered",
            failure.offers.len()
        ));
    }
    followed
}

/// **The already-declared notice and the edit door it offers**, each
/// on a line of its own.
///
/// Both are sentences: the wording quotes a name the user typed, and
/// so does the door. Neither shares a row with anything, because a
/// sentence beside a control is laid out from the control's right-hand
/// edge and a sentence beside a sentence is drawn past the pane's.
///
/// Answers whether the door was clicked.
fn exists_notice(ui: &mut egui::Ui, theme: &Theme, name: &VarName, dimension: Dimension) -> bool {
    // The already-exists sentence, and the edit door it offers instead
    // — refuse-then-offer, ahead of the click.
    crate::widgets::message_toned(
        ui,
        Refusal::exists_wording(name, dimension),
        theme,
        Tone::Advisory,
    );
    crate::widgets::message_link(ui, format!("edit {}", name.as_str())).clicked()
}

/// **What a slot's value field shows, and what its keyboard edit
/// opens on** — `name` is the name the field carries ahead of its
/// number, where its row does not say it beside, and `draft` is the
/// refused text the field holds for a re-type, when it holds one,
/// shown as typed.
///
/// The field says its [`props::slot_equation`]: its name, and the
/// expression where one drives it, ahead of the number
/// ([`props::Equation::head`], cut to the field's room by
/// [`crate::widgets::value_field_ops`]), and the value in the number's
/// place. The number is in the unit the slot is WRITTEN in
/// ([`FieldWriting`]). A slot with no one value — it did not evaluate,
/// or it has one per member — is still drawn, over a zero it does not
/// show. A literal that evaluated shows its number
/// ([`props::field_text`]).
pub(crate) fn slot_showing(
    row: &SlotRow,
    name: Option<&str>,
    draft: Option<&str>,
    notation: Notation,
) -> FieldShowing {
    let writing = FieldWriting::of(row.dimension, row.unit, notation);
    let number = props::slot_number(row, notation);
    let said = props::slot_equation(row, name, notation);
    let (expression, text, source) = match draft {
        Some(draft) => (None, Some(draft.to_owned()), None),
        None => (
            said.expression.map(str::to_owned),
            props::field_text(row, notation),
            props::field_source(row),
        ),
    };
    FieldShowing {
        name: name.map(str::to_owned),
        expression,
        room: FieldRoom::Number,
        writing,
        dimension: row.dimension,
        number,
        text,
        standing: draft.is_some(),
        source,
        unit: None,
        stops: None,
    }
}

/// **The unit a slot's field says after its number**: the unit it is
/// written in, where its dimension has units to choose between — the
/// one its doors' unit door picks.
pub(crate) fn unit_in_field(row: &SlotRow, notation: Notation) -> Option<&'static str> {
    if unit_choices(row.dimension).is_empty() {
        return None;
    }
    props::rendering_unit(row.dimension, row.unit, notation).map(|unit| unit.symbol())
}

/// **The width a row leaves its field** — what is left of `ui`'s line
/// once the words `after` it have theirs, each with the row's spacing.
/// What else the row draws after the field (a unit picker,
/// `unit_picker_width`) is the caller's to take off.
fn left_after(ui: &egui::Ui, after: &[String]) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let words: f32 = after
        .iter()
        .map(|text| spacing + text_width(ui, text, egui::TextStyle::Body))
        .sum();
    ui.available_size_before_wrap().x - words
}

/// **The pickers a variable's row draws after its field**
/// (`ViewerBehavior::variable_row_ui`).
#[derive(Clone, Copy, Debug)]
struct RowPickers {
    /// The dimension's, showing this one.
    dimension: Option<Dimension>,
    /// The written unit's, showing this one ([`unit_shown`]).
    unit: Option<UnitDef>,
    /// Whether its doors menu offers a range run.
    range: bool,
}

impl RowPickers {
    /// The width the pickers take on their row: what they show is
    /// what they are measured by.
    fn width(self, ui: &egui::Ui) -> f32 {
        // The spacing before each picker included.
        let picker = |label: &str| {
            let width = crate::widgets::combo_width(ui, label, UNIT_PICKER_WIDTH);
            ui.spacing().item_spacing.x + width
        };
        let dimension = self
            .dimension
            .map_or(0.0, |dimension| picker(&dimension.to_string()));
        let unit = self.unit.map_or(0.0, |unit| picker(unit.symbol()));
        let doors = if self.range {
            crate::widgets::doors_width(ui)
        } else {
            0.0
        };
        dimension + unit + doors
    }
}

/// **The unit a free variable's row writes its value in, where it has
/// a choice of units**: `None` for a dimension with no units to choose
/// between (`widgets::unit_choices`), which then draws no unit picker.
fn unit_shown(row: &VariableRow, notation: Notation) -> Option<UnitDef> {
    if unit_choices(row.dimension).is_empty() {
        return None;
    }
    props::rendering_unit(row.dimension, row.unit, notation)
}

/// **The scope each variable's row is drawn in**
/// (`ViewerBehavior::variables_ui`): an id of the variable's own,
/// independent of what the pane drew before the row, so the row's
/// widgets keep their ids — and its field the keyboard — when the rows
/// above it change, as they do when a click into the field selects its
/// variable. A child id alone would not: egui derives a child's widget
/// ids from its parent's count of what came before.
fn row_scope(var: VarId) -> egui::UiBuilder {
    egui::UiBuilder::new().id(egui::Id::new(("variable_row", var.full().to_string())))
}

/// `text`'s width on one line in `style`.
fn text_width(ui: &egui::Ui, text: &str, style: egui::TextStyle) -> f32 {
    let font = style.resolve(ui.style());
    ui.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
    })
}

/// What a value's unit door offers and writes
/// (`ViewerBehavior::unit_picker`).
struct UnitPicker<'r> {
    /// The units to choose between.
    options: Vec<UnitDef>,
    /// The components a pick writes, each with the unit it is shown in.
    writable: Vec<(&'r SlotRow, Option<UnitDef>)>,
    /// The components a pick skips, each with why.
    refused: Vec<(&'r SlotRow, Refusal)>,
    /// The unit the writable components agree on.
    common: Option<UnitDef>,
}

/// **A free variable's value field**: its number, in the unit it was
/// DECLARED in, with no text over it and no source to seed its edit
/// with. A defined one's is [`defined_showing`].
pub(crate) fn variable_showing(row: &VariableRow, notation: Notation) -> FieldShowing {
    let writing = FieldWriting::of(row.dimension, row.unit, notation);
    FieldShowing {
        name: None,
        expression: None,
        room: FieldRoom::Number,
        writing,
        dimension: row.dimension,
        number: props::shown_value(writing.unit, row.value.as_f64()),
        text: None,
        standing: false,
        source: None,
        unit: None,
        stops: None,
    }
}

/// **A defined variable's value field**: its [`props::defined_equation`]
/// as a driven slot's field says one ([`slot_showing`]) — the
/// expression ahead of the number, the value in its place — with the
/// formula as the text an edit starts from. A literal definition — a
/// count may be one — says its value alone, as a fixed text: the field
/// still steps under a drag, and an arrow key there is put back. A
/// definition with no one value — it refuses, or it has one per member
/// — holds a zero under its text, which no edit writes: a drag is
/// refused by the value door.
pub(crate) fn defined_showing(row: &props::DefinedRow, notation: Notation) -> FieldShowing {
    let writing = FieldWriting::of(row.dimension, None, notation);
    let said = props::defined_equation(row, None, notation);
    FieldShowing {
        name: None,
        expression: said.expression.map(str::to_owned),
        room: FieldRoom::Number,
        writing,
        dimension: row.dimension,
        number: props::shown_value(
            writing.unit,
            row.value
                .as_ref()
                .ok()
                .and_then(props::Reading::one)
                .map_or(0.0, SlotValue::as_f64),
        ),
        text: Some(said.value),
        standing: false,
        source: Some(row.definition.formula.clone()),
        unit: None,
        stops: None,
    }
}
/// **The two doors a variable's field has**: a bare number is a
/// value in the field's notation and nothing else moves; anything
/// else is text for `SessionOp::SetVariableText`, which reads a number
/// and its notation through the one parser and refuses what is
/// neither.
pub(crate) fn variable_doors(
    var: VarId,
) -> FieldVocabulary<impl Fn(SlotValue) -> SessionOp, impl Fn(String) -> SessionOp> {
    FieldVocabulary {
        number: move |value| SessionOp::SetVariable { var, value },
        text: move |text| SessionOp::SetVariableText { var, text },
    }
}

/// **The two doors a slot's field has**: a bare number through
/// `SessionOp::SetSlot`, which replaces an expression as it replaces a
/// literal, anything else through `SessionOp::SetSlotExpression`. A
/// bare zero is the constant `0`, through the text door.
pub(crate) fn slot_doors(
    node: RecipeNodeId,
    slot: SlotId,
) -> FieldVocabulary<impl Fn(SlotValue) -> SessionOp, impl Fn(String) -> SessionOp> {
    FieldVocabulary {
        // A lone `0` reads the constant, as the text door reads `0`
        // (`props::is_lone_zero`): a count's `0` too, the integer
        // constant.
        number: move |value| {
            if props::is_lone_zero(value) {
                SessionOp::SetSlotExpression {
                    node,
                    slot,
                    text: "0".to_owned(),
                }
            } else {
                SessionOp::SetSlot { node, slot, value }
            }
        },
        text: move |text| SessionOp::SetSlotExpression { node, slot, text },
    }
}

/// **What a reading has to say under its row**, one line each, every
/// line naming `subject` — the slot or defined variable it is of:
///
/// * why it reads nothing, where it does not evaluate;
/// * its value at each member, where it has one per member
///   ([`props::MemberValues::spelled`]);
/// * each refusal among its members, with the members it refused at
///   ([`props::MemberValues::refusals`]).
///
/// Nothing for a reading of one value: its field shows it. The one home
/// of these lines for a slot row ([`slot_notes`]) and a defined
/// variable's.
pub(crate) fn reading_notes(
    subject: &str,
    value: &Result<props::Reading, props::SlotFault>,
    dimension: Dimension,
    notation: Notation,
    doc: &Doc<ProfileProgram>,
) -> Vec<String> {
    let values = match value {
        Ok(props::Reading::PerMember(members)) => Some(format!(
            "{subject} at each member: {}",
            members.spelled(dimension, notation)
        )),
        Ok(props::Reading::One(_)) | Err(_) => None,
    };
    values
        .into_iter()
        .chain(reading_faults(subject, value, doc))
        .collect()
}

/// **Why a reading reads nothing, wholly or at some members**, one line
/// each and every line naming `subject`: the fault where it does not
/// evaluate, each refusal among its members with the members it
/// refused at. Empty for a reading that refused nowhere: the part of
/// [`reading_notes`] that is about refusals.
///
/// Each fault is spoken by `doc`, the document the reading was read
/// from: a variable it holds by its name, one it does not in words, never
/// by its id (G4).
pub(crate) fn reading_faults(
    subject: &str,
    value: &Result<props::Reading, props::SlotFault>,
    doc: &Doc<ProfileProgram>,
) -> Vec<String> {
    match value {
        Ok(props::Reading::One(_)) => Vec::new(),
        Ok(props::Reading::PerMember(members)) => members
            .refusals(doc)
            .into_iter()
            .map(|line| format!("{subject} {line}"))
            .collect(),
        Err(error) => vec![format!(
            "{subject}: {}",
            crate::nodes::said_in(doc, &Said(error, Speaker::of(doc)).sentence())
        )],
    }
}

/// **What a slot has to SAY, under its row**:
///
/// * why it reads nothing, where it does not evaluate;
/// * its value at each member, where it has one per member, and every
///   member that refused with its refusal;
/// * the range `reading`, when one has been taken for this field.
///
/// Every one of them is drawn under the row rather than in it: a
/// sentence in the row would be laid out from the field's right-hand
/// edge. Each note names the slot it is about. What drives a driven slot is its field's to say
/// ([`slot_showing`]), and the doors to the variables it reads are its
/// row's ([`edit_doors`]).
///
/// Answers the selection a mention in the reading opened.
fn slot_notes(
    ui: &mut egui::Ui,
    theme: &Theme,
    row: &SlotRow,
    reading: &[Sentence],
    on_screen: &Doc<ProfileProgram>,
    notation: Notation,
) -> Option<Selection> {
    for line in reading_notes(&row.label, &row.value, row.dimension, notation, on_screen) {
        crate::widgets::message_toned(ui, line, theme, Tone::Advisory);
    }
    let mut clicked = None;
    for (i, line) in reading.iter().enumerate() {
        let line = if i == 0 {
            pncad::document::sentence!(format_args!("{}: ", row.label), line)
        } else {
            line.clone()
        };
        let followed =
            crate::widgets::sentence(ui, &line, on_screen, Some((theme, Tone::Advisory)));
        clicked = clicked.or(followed);
    }
    clicked
}

/// **The doors to the variables a row's driven slots read**: one
/// `edit <var>` link per variable, each once however many of `rows`
/// read it, in first-read order, on ONE wrapping line separated by
/// ` · ` — so a row of three driven fields spends one line on them,
/// not three. Nothing where no slot of the row is driven.
///
/// The doors stand ahead of any edit, so the user can reach what moves
/// a value before fighting its field; a drag over it is still refused
/// with the affordance ([`Refusal::DrivenByExpression`]).
///
/// **A door lands on a row, or it is not a door.** A variable the
/// variables list draws ([`props::listed`]) gets `edit <var>`, whose
/// click brings that row into view and focuses it
/// ([`ViewerBehavior::variables_ui`]). A variable `doc` does not
/// declare — one a `DeleteVar` left read — is said to be missing
/// ([`Refusal::undeclared_wording`]), the words a mention of it says.
/// A declared variable the list does not draw (an operation's output)
/// is said as the document speaks its value (`Doc::spoken_value`),
/// whose mention leads where it is defined.
fn edit_doors<'r>(
    ui: &mut egui::Ui,
    doc: &Doc<ProfileProgram>,
    rows: impl IntoIterator<Item = &'r SlotRow>,
) -> Option<Door> {
    let mut variables: Vec<&pncad::document::SpokenVar> = Vec::new();
    for row in rows {
        if let SlotDriver::Expression { variables: read } = &row.driver {
            for var in read {
                if !variables.iter().any(|seen| seen.id() == var.id()) {
                    variables.push(var);
                }
            }
        }
    }
    if variables.is_empty() {
        return None;
    }
    let mut clicked = None;
    crate::widgets::row(ui, |ui| {
        for (i, var) in variables.iter().enumerate() {
            if i > 0 {
                ui.weak(EDIT_DOOR_SEPARATOR);
            }
            let id = var.id();
            if props::listed(doc, id) {
                if crate::widgets::message_link(
                    ui,
                    format!("edit {var}", var = crate::nodes::spelled_var(var)),
                )
                .clicked()
                {
                    clicked = Some(Door::Edit(id));
                }
            } else if doc.var(id).is_none() {
                ui.weak(Refusal::undeclared_wording(var));
            } else if let Some(followed) =
                crate::widgets::sentence(ui, &doc.spoken_value(id), doc, None)
            {
                clicked = Some(Door::Follow(followed));
            }
        }
    });
    clicked
}

/// What a click on one of [`edit_doors`] asks for.
#[derive(Clone, Debug, PartialEq)]
enum Door {
    /// Bring this variable's row into view and focus it.
    Edit(VarId),
    /// Follow a mention.
    Follow(Selection),
}

/// **What the variables list does with one row this frame**
/// ([`ViewerBehavior::variables_ui`]).
#[derive(Clone, Copy, Debug)]
struct Bring {
    /// Focus the row's field: its `edit <var>` door was clicked, or its
    /// declaration landed.
    focus: bool,
    /// Scroll the row into view: it is being focused, or its variable
    /// was just selected.
    into_view: bool,
}

impl Bring {
    /// Bring the row drawn over `row` into view, and its `field` into
    /// focus, as asked — scrolling no further than it takes.
    ///
    /// **A row with no field says why the keyboard did not land**: a
    /// value its notation cannot name is drawn as that fact, with no
    /// field (`widgets::value_field_ops`), and a focus asked of it is
    /// told on the frame's notices, `said` naming the row.
    fn apply(
        self,
        ui: &egui::Ui,
        row: egui::Rect,
        field: Option<egui::Response>,
        said: &str,
        notices: &mut Vec<crate::frame::Message>,
    ) {
        if self.into_view {
            ui.scroll_to_rect(row, None);
        }
        if !self.focus {
            return;
        }
        match field {
            Some(field) => crate::widgets::type_over(ui.ctx(), field.id),
            None => notices.push(crate::frame::Message::new(
                crate::frame::Subject::Document,
                no_field_wording(said),
                crate::frame::Retold::Again,
            )),
        }
    }
}

/// What a focus asked of a row with no field says, `said` naming the
/// row ([`Bring::apply`]).
pub(crate) fn no_field_wording(said: &str) -> String {
    format!("{said} has no field to type into: its notation cannot name its value")
}

/// **What the add-variable form's variable may start as.**
struct Starting {
    /// The dimensions it may have; one is decided, and more are asked.
    dimensions: Vec<Dimension>,
    /// The field of the entry that asked for it.
    field: Option<AskedField>,
}

impl Starting {
    /// The dimension the form declares: the one decided, or the one
    /// `chosen` among those asked.
    fn picked(&self, chosen: Option<Dimension>) -> Option<Dimension> {
        match self.dimensions.as_slice() {
            [decided] => Some(*decided),
            several => chosen.filter(|chosen| several.contains(chosen)),
        }
    }

    /// **The declaration at `dimension`, and its value as read**: the
    /// field's own number where the variable has the field's dimension,
    /// so the name alone changes nothing the document builds. A factor
    /// or a count in a field's text starts at one, since at zero it
    /// would empty the field it was typed in, and everything else at zero.
    fn at(&self, dimension: Dimension, notation: Notation) -> (FreeVar, String) {
        let same = self.field.filter(|field| field.dimension == dimension);
        let factor =
            self.field.is_some() && matches!(dimension, Dimension::Scalar | Dimension::Count);
        let value = same.and_then(|field| field.value.ok()).unwrap_or_else(|| {
            // One and zero are finite counts every `i64` range holds, so
            // `SlotValue::of` refuses them in no dimension.
            let Ok(value) = SlotValue::of(dimension, if factor { 1.0 } else { 0.0 }) else {
                unreachable!("every dimension carries a one and a zero")
            };
            value
        });
        let unit = FieldWriting::of(dimension, same.and_then(|field| field.unit), notation).unit;
        (
            props::doc_variable(dimension, value, unit),
            props::shown_text(unit, value.as_f64()),
        )
    }

    /// **What the variable starts at where the field has no one number to
    /// give it**, and why; `None` where the field gives it one, or none
    /// asked. Before a dimension is `picked`, what each would start at.
    fn unlike_the_field(&self, picked: Option<Dimension>, notation: Notation) -> Option<String> {
        let field = self.field?;
        let why = field.value.err()?.said();
        let at = match picked {
            Some(dimension) => self.at(dimension, notation).1,
            None => "1 as a scalar or a count, and at 0 otherwise".to_owned(),
        };
        Some(format!("the variable starts at {at}: the field {why}"))
    }
}

/// What a field says under a text the document would take now, and has
/// not been given: the variable it was refused for is declared since.
pub(crate) const NOT_ENTERED: &str =
    "not entered yet — Enter in the field enters it, Escape puts back the value held";

/// **What a field says under the text standing in it**: why it is
/// refused, or [`NOT_ENTERED`] once nothing refuses it.
pub(crate) fn standing_note(
    ui: &mut egui::Ui,
    theme: &crate::theme::Theme,
    refused: Option<String>,
) {
    let (said, tone) = match refused {
        Some(why) => (why, Tone::Actionable),
        None => (NOT_ENTERED.to_owned(), Tone::Advisory),
    };
    crate::widgets::message_toned(ui, said, theme, tone);
}

/// **Why a field of `dimension` refused its text**, in one voice for
/// every field: [`refused_words`] for text that did not parse,
/// [`wrong_kind_words`] for another kind of value, and the door's own
/// sentence otherwise.
pub(crate) fn standing_words(refused: &Refusal, dimension: Dimension) -> String {
    match refused {
        Refusal::Parse(error) => {
            refused_words(&crate::session::ParseRefusal(error.clone()), dimension)
        }
        Refusal::Edit(error) => match **error {
            pncad::document::EditError::SlotDimensionMismatch { found, .. } => {
                wrong_kind_words(found, dimension)
            }
            _ => crate::shown(refused),
        },
        Refusal::Dimension(_) => {
            format!("{}. Escape puts back the value held", crate::shown(refused))
        }
        _ => crate::shown(refused),
    }
}

/// **What a field holding refused text says under it**: an unknown
/// unit names the units a value of `dimension` is written in, and
/// Escape; any other refusal is the parser's sentence.
pub(crate) fn refused_words(
    refused: &crate::session::ParseRefusal,
    dimension: Dimension,
) -> String {
    let pncad::document::ParseError::UnknownUnit { symbol, .. } = &*refused.0 else {
        return format!("{refused} — Escape puts back the value held");
    };
    let symbols: Vec<&str> = dimension
        .quantity()
        .map(|quantity| quantity.units().map(|unit| unit.symbol()).collect())
        .unwrap_or_default();
    // A count has no unit table, and a scalar's holds the bare number
    // (the empty symbol) beside its named units.
    let bare = symbols.is_empty() || symbols.contains(&"");
    let named: Vec<&str> = symbols.into_iter().filter(|s| !s.is_empty()).collect();
    let listed = match named.as_slice() {
        [] => None,
        [one] => Some((*one).to_owned()),
        [head @ .., last] => Some(format!("{} or {last}", head.join(", "))),
    };
    let written = match (bare, listed) {
        (_, None) => "is a bare number".to_owned(),
        (true, Some(listed)) => format!("is a bare number or written in {listed}"),
        (false, Some(listed)) => format!("is written in {listed}"),
    };
    let a = dimension.article();
    format!("{symbol:?} is not a unit: {a} {dimension} {written}. Escape puts back the value held")
}

/// **What a field says under refused text that reads as another kind of
/// value**, `found`, than the `wanted` one it takes, in the shape
/// [`refused_words`] says a parse refusal.
fn wrong_kind_words(found: Dimension, wanted: Dimension) -> String {
    format!(
        "that is {} {found}, and this is {} {wanted}. Escape puts back the value held",
        found.article(),
        wanted.article()
    )
}

/// Where the variables list remembers the selection it last drew, so a
/// variable selected since is brought into view once
/// ([`ViewerBehavior::variables_ui`]).
const VARIABLES_SAW: &str = "variables_saw";

/// The naming field of `var`, read by `slot` on `node`.
fn name_field_id(node: RecipeNodeId, slot: SlotId, var: VarId) -> egui::Id {
    egui::Id::new(("name-field", node, slot, var))
}

/// The add-variable form's name field.
const NEW_VARIABLE_FIELD: &str = "new-variable-name";

/// What stands between two [`edit_doors`] on their line.
const EDIT_DOOR_SEPARATOR: &str = "·";

/// **The free-move probe's row**: the three translation components of
/// `current`, an eligible instance's display frame, written in the
/// working `notation`'s length unit, and the gesture that drags or
/// types them onto `ops`.
///
/// A LENGTH field written in the working notation — so the conversion
/// and the drag's rate are the panel's own ([`FieldWriting`]) and the
/// probe reads in the unit every other value nobody wrote reads in.
/// Three components of one frame, one writing.
fn free_move_probe(
    ui: &mut egui::Ui,
    node: RecipeNodeId,
    current: [f64; 3],
    notation: Notation,
    ops: &mut Vec<SessionOp>,
) {
    let field = FieldWriting::of(Dimension::Length, None, notation);
    let unit = notation.length.def();
    ui.label(format!(
        "free-move probe ({}, display only):",
        unit.symbol()
    ));
    // **Asked, not formed**, as the panel's value fields ask
    // ([`crate::props::shown_value`]): a translation dragged or typed in
    // a coarse notation can have no value in a finer one the notation
    // was switched to.
    let over = match current.map(|canonical| crate::props::shown_value(field.unit, canonical)) {
        [Ok(x), Ok(y), Ok(z)] => [x, y, z],
        [Err(unit), ..] | [_, Err(unit), _] | [.., Err(unit)] => {
            crate::widgets::message(ui, crate::props::no_reading(unit));
            return;
        }
    };
    let mut written = over.map(crate::props::FieldNumber::shown);
    // The G1 gesture triple over DISPLAY state, through the one
    // widget→gesture mapping (`drag_ops`) so the typed-input arm exists
    // here too: typing a value performs a one-shot begin/preview/commit,
    // exactly one committed display value. The instance has ONE probe
    // and all three components drive it, so the row is one gesture and
    // `vec3_row_ops` maps it once — its docs carry what a triple per box
    // costs. Each preview composes the FULL frame from all three, so
    // dragging x does not zero y and z. The chrome offers the
    // translation components; the op vocabulary takes any rigid frame.
    let frame_of = |written: [f64; 3]| {
        let by = pncad::geom_core::Vec3::from_array(written.map(|v| field.authored(v)));
        crate::session::ProbeFrame::from(pncad::geom_core::RigidMotion::translation(by))
    };
    let ProbeOps { gesture, typed } = free_move_gesture(node, frame_of);
    // Under an id of its own, the node's, as a slot's value field is
    // (`widgets::slot_field_key`): the blocks above it come and go, and
    // a drag in flight on a field whose id moved is never told it ended.
    let key = egui::Id::new(("free-move probe row", node));
    ui.scope_builder(egui::UiBuilder::new().id(key), |ui| {
        crate::widgets::row(ui, |ui| {
            vec3_row_ops(ui, field, (&mut written, over), gesture, typed, ops);
        });
    });
}

/// What a `range?` line's controls were asked this frame.
#[derive(Clone, Debug, Default, PartialEq)]
struct RangeAsked {
    /// The stop, under a run that is proving.
    stop: bool,
    /// What a mention clicked in the reading selects.
    followed: Option<Selection>,
}

/// **A document variable's `range?` reading and the button that starts
/// one** — each line on its own, the stop under them while the run
/// proves, and the button last, which is the order a slot's reading
/// ([`slot_notes`]) and its range row are drawn in.
///
/// The reading is sentences whose numbers are the search's, so none is
/// drawn beside a control: there it would be laid out from the
/// control's edge rather than the pane's.
fn range_notes(
    ui: &mut egui::Ui,
    theme: &Theme,
    lines: &[Sentence],
    on_screen: &Doc<ProfileProgram>,
    proving: bool,
) -> RangeAsked {
    let mut followed = None;
    for line in lines {
        let clicked = crate::widgets::sentence(ui, line, on_screen, Some((theme, Tone::Advisory)));
        followed = followed.or(clicked);
    }
    RangeAsked {
        followed,
        stop: proving && stop_link(ui),
    }
}

/// **The stop under a proving `range?` run**: it keeps what the run has
/// proven. Answers whether it was clicked.
fn stop_link(ui: &mut egui::Ui) -> bool {
    crate::widgets::message_link(ui, STOP)
        .on_hover_text(STOP_HOVER)
        .clicked()
}

/// **The body's toggle**: answers whether it was changed.
fn body_toggle(ui: &mut egui::Ui, on: &mut bool) -> bool {
    ui.checkbox(on, "shown in viewport").changed()
}

/// What stops a `range?` run that is proving.
const STOP: &str = "stop";

/// **The width of a range state's cell on its row**
/// ([`ViewerBehavior::range_state_ui`]): fixed, so a state arriving or
/// changing moves nothing on the row.
const RANGE_STATE_WIDTH: f32 = 120.0;

/// **The room a range state takes on its row**, its stop's slot and the
/// spacing before each included.
fn range_cell_width(ui: &egui::Ui) -> f32 {
    2.0 * ui.spacing().item_spacing.x
        + RANGE_STATE_WIDTH
        + text_width(ui, STOP, egui::TextStyle::Body)
}

/// **How wide a row's offers are** (`ViewerBehavior::offer_doors`): the
/// words ahead of them and each one's menu, the spacing before each
/// included.
fn offers_width(ui: &egui::Ui, offered: &[(SlotId, String, Vec<props::Offered>)]) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let menus: f32 = (offered.iter())
        .map(|(_, tag, _)| spacing + crate::widgets::arrow_menu_width(ui, tag))
        .sum();
    spacing + text_width(ui, OFFERED, egui::TextStyle::Body) + menus
}

/// **What a value's row had no room for beside its `…`**
/// ([`ViewerBehavior::beside_the_doors_ui`]).
struct Beside {
    /// Whether its range state is under it.
    range_under: bool,
    /// Whether its offers are under it.
    offers_under: bool,
}

/// **Where a slot's `range?` reading is drawn**: on its row, or on a line
/// under it as long ([`ViewerBehavior::range_state_ui`]), or in full under
/// it, where the row is a held field's doors line.
#[derive(Clone, Copy)]
enum RangeShown {
    /// On the row; nothing of it under the row.
    OnTheRow,
    /// Under the row, with its stop.
    Under,
}

/// What stands ahead of a row's offer menus (`ViewerBehavior::offer_doors`).
pub(crate) const OFFERED: &str = "same value as";

/// The offer menu's entry that declines it.
pub(crate) const KEEP_SEPARATE: &str = "keep separate";

/// What an offered variable's button says on hover.
const OFFER_HOVER: &str = "read this variable here instead of the value typed: the two slots then \
                           move together";

/// What an unnamed offered variable's button says on hover.
const SHARE_HOVER: &str = "name this variable to read it here instead of the value typed: a \
                           variable two slots share has a name";

/// What the decline button says on hover.
const DECLINE_HOVER: &str = "keep the value typed as its own variable";

/// What the stop under a proving run says on hover.
const STOP_HOVER: &str = "stop proving, and keep what is proven so far";

/// **Where this pane's sentences LAND** — each measured in a pane
/// narrower than the sentence, through `crate::pane::headless::landed`,
/// as `crate::widgets::message_tests` measures the widget itself.
///
/// What each row holds is the layout, not only the widget: a sentence
/// on a line of its own, every row of it inside the pane and starting
/// at the pane's left edge, and the control it is about on a line
/// above or below it rather than beside it. A sentence drawn beside a
/// control in a `ui.horizontal` is laid out from the control's
/// right-hand edge at infinite width, and fails the first of those.
#[cfg(test)]
mod layout_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{Dimension, SlotId, SpokenVar, VarId, VarName};

    use eframe::egui;

    use super::{edit_doors, exists_notice, range_notes, reading_notes, slot_notes, slot_showing};
    use crate::pane::headless::{
        Landed, SLACK, assert_inside, assert_own_lines, assert_under, drawn_in, find,
    };
    use crate::props::{
        MemberValues, Notation, Reading, SlotDriver, SlotFault, SlotRow, SlotValue,
    };
    use crate::session::Refusal;
    use crate::theme::Theme;

    /// A narrow pane, and wider than `crate::widgets::message_floor`,
    /// so these rows read the region and not the floor.
    const REGION: f32 = 260.0;

    /// A named variable, its id derived from the name so two names
    /// are two variables.
    fn variable(name: &'static str) -> SpokenVar {
        let id = name
            .bytes()
            .fold(0_u64, |h, b| h.wrapping_mul(31).wrapping_add(u64::from(b)));
        SpokenVar::new(VarId::new(0, id), Some(VarName::from_static(name)))
    }

    /// An extrude distance row with `driver` and `value`.
    fn distance_row(driver: SlotDriver, value: Result<SlotValue, SlotFault>) -> SlotRow {
        SlotRow {
            slot: SlotId::Distance,
            label: SlotId::Distance.label(crate::sketch::ReadAs::Loops),
            dimension: Dimension::Length,
            structural: false,
            driver,
            value: value.map(crate::props::Reading::One),
            unit: None,
            source: None,
        }
    }

    /// **What the pane draws under a row read per member**: its value
    /// at each member, and each refusal once with the members it
    /// refused at — read off what is painted, not off the strings the
    /// row hands it.
    #[test]
    fn a_per_member_rows_values_and_refusals_are_drawn_under_it() {
        let k = variable("k");
        let refused = pncad::document::EvalError::NonFiniteResult;
        let members = MemberValues::new(
            vec![k.clone()],
            (0..10)
                .map(|at| {
                    let value = if at == 3 || at == 7 {
                        Err(refused.clone())
                    } else {
                        Ok(SlotValue::Continuous(0.001 * at as f64))
                    };
                    (vec![at], value)
                })
                .collect(),
        );
        let spelled = members.spelled(Dimension::Length, Notation::DEFAULT);
        let row = SlotRow {
            value: Ok(Reading::PerMember(members)),
            ..distance_row(
                SlotDriver::Expression {
                    variables: vec![k.clone()],
                },
                Ok(SlotValue::Continuous(0.0)),
            )
        };
        let (region, painted) = drawn_in(REGION, |ui| {
            slot_notes(
                ui,
                &Theme::DEFAULT,
                &row,
                &[],
                &pncad::document::Doc::empty_derived(
                    "slot-notes",
                    pncad::geom_core::Tol::witness(),
                ),
                Notation::DEFAULT,
            );
        });
        let label = SlotId::Distance.label(crate::sketch::ReadAs::Loops);
        let values = find(&painted, &format!("{label} at each member: {spelled}"));
        assert_own_lines(region, values);
        let refusal = find(
            &painted,
            &format!(
                "{label} refused at {k} = 3, 7: {refused}",
                k = crate::nodes::spelled_var(&k)
            ),
        );
        assert_own_lines(region, refusal);
        assert_under(values, refusal);
    }

    /// **A reading that refuses says why**, a defined variable's as a
    /// slot's: the one home of the lines under a reading.
    #[test]
    fn a_refused_reading_says_its_fault() {
        let fault = SlotFault::Eval(pncad::document::EvalError::NonFiniteResult);
        assert_eq!(
            reading_notes(
                "step",
                &Err(fault.clone()),
                Dimension::Length,
                Notation::DEFAULT,
                &pncad::document::Doc::empty_derived("refused", pncad::tolerance::witness())
            ),
            [format!("step: {fault}")]
        );
    }

    #[test]
    fn a_declared_names_notice_and_its_door_each_take_a_line_inside_the_pane() {
        let name = VarName::from_static("outer_enclosure_wall_thickness");
        let wording = Refusal::exists_wording(&name, Dimension::Length);
        let door = format!("edit {}", name.as_str());
        let (region, painted) = drawn_in(REGION, |ui| {
            exists_notice(ui, &Theme::DEFAULT, &name, Dimension::Length);
        });
        let notice = find(&painted, &wording);
        assert!(
            notice.rows.len() > 1,
            "the notice is longer than the pane, so it wraps ({:?})",
            notice.rows
        );
        assert_own_lines(region, notice);
        let edit = find(&painted, &door);
        assert_own_lines(region, edit);
        assert_under(notice, edit);
    }

    /// **A row's doors to the variables its fields read share one
    /// line**: a variable two fields read is one door, the doors run in
    /// first-read order separated by ` · `, and the line stays inside
    /// the pane.
    ///
    /// Red if the doors go back to a line per field, if a variable two
    /// fields read gets a door each, or if they wrap past the pane.
    #[test]
    fn a_rows_edit_doors_share_one_line_inside_the_pane() {
        let tol = pncad::geom_core::Tol::witness();
        let declare = |name| pncad::document::DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: pncad::document::VarDecl::Free(pncad::document::FreeVar::continuous(
                Dimension::Length,
                0.004,
            )),
        };
        let mut doc = crate::test_support::declared(
            "doors",
            &VarName::from_static("l"),
            pncad::document::FreeVar::continuous(Dimension::Length, 0.004),
            tol,
        );
        for name in ["w", "b"] {
            doc = crate::test_support::edited(&doc, declare(name), tol).0;
        }
        let spoken = |name| doc.spoken_var(doc.var_named(name).expect("declared"));
        let (l, w, b) = (spoken("l"), spoken("w"), spoken("b"));
        let value = SlotValue::of(Dimension::Length, 0.004).expect("a finite length");
        let driven = |variables: Vec<SpokenVar>| {
            distance_row(SlotDriver::Expression { variables }, Ok(value))
        };
        let rows = [
            driven(vec![l.clone()]),
            distance_row(SlotDriver::Literal, Ok(value)),
            driven(vec![w.clone(), l.clone()]),
            driven(vec![b.clone()]),
        ];
        let (region, painted) = drawn_in(REGION, |ui| {
            edit_doors(ui, &doc, &rows);
        });
        let doors: Vec<&Landed> = [&l, &w, &b]
            .iter()
            .map(|var| {
                find(
                    &painted,
                    &format!("edit {}", crate::nodes::spelled_var(var)),
                )
            })
            .collect();
        let texts: Vec<&str> = painted.iter().map(|landed| landed.text.as_str()).collect();
        assert_eq!(
            texts,
            ["edit l", "·", "edit w", "·", "edit b"],
            "one door per variable, first-read order, ` · ` between"
        );
        for door in &doors {
            assert_inside(region, door);
            assert_eq!(door.rows.len(), 1, "`{}` is one row", door.text);
            assert!(
                (door.rows[0].top() - doors[0].rows[0].top()).abs() <= SLACK,
                "`{}` shares the first door's line ({:?} against {:?})",
                door.text,
                door.rows,
                doors[0].rows
            );
        }
        let (_, none) = drawn_in(REGION, |ui| {
            edit_doors(ui, &doc, &[distance_row(SlotDriver::Literal, Ok(value))]);
        });
        assert!(none.is_empty(), "a literal row has no doors: {none:?}");
    }

    /// **A door to a variable the document does not declare is no
    /// door**: it says the variable is missing, in the words a mention
    /// of it says (`Refusal::undeclared_wording`), and draws no `edit`
    /// link that would land on no row.
    ///
    /// Red if an `edit <var>` is drawn for a variable with no row, or
    /// the missing variable goes unsaid.
    #[test]
    fn a_door_to_an_undeclared_variable_says_it_is_missing() {
        let tol = pncad::geom_core::Tol::witness();
        let doc = crate::test_support::declared(
            "undeclared doors",
            &VarName::from_static("l"),
            pncad::document::FreeVar::continuous(Dimension::Length, 0.004),
            tol,
        );
        let gone = variable("gone");
        let value = SlotValue::of(Dimension::Length, 0.004).expect("a finite length");
        let row = distance_row(
            SlotDriver::Expression {
                variables: vec![gone.clone()],
            },
            Ok(value),
        );
        let (_, painted) = drawn_in(REGION, |ui| {
            assert_eq!(edit_doors(ui, &doc, &[row]), None, "nothing to click");
        });
        let texts: Vec<&str> = painted.iter().map(|landed| landed.text.as_str()).collect();
        assert_eq!(
            texts,
            [Refusal::undeclared_wording(&gone).as_str()],
            "the variable is said missing, and no door is drawn"
        );
    }

    /// **A driven slot's notes do not repeat its field**: neither its
    /// `label = source` nor the refusal's affordance is drawn under it
    /// standing — its field says the expression and its value
    /// ([`slot_showing`]), and the affordance is the refusal's, said
    /// when a drag is refused.
    #[test]
    fn a_driven_slots_notes_do_not_repeat_its_field() {
        let value = SlotValue::of(Dimension::Length, 0.004).expect("a finite length");
        let thickness = variable("thickness");
        let row = SlotRow {
            source: Some("thickness * 2".to_owned()),
            ..distance_row(
                SlotDriver::Expression {
                    variables: vec![thickness.clone()],
                },
                Ok(value),
            )
        };
        let (_, painted) = drawn_in(REGION, |ui| {
            slot_notes(
                ui,
                &Theme::DEFAULT,
                &row,
                &[],
                &pncad::document::Doc::empty_derived(
                    "slot-notes",
                    pncad::geom_core::Tol::witness(),
                ),
                Notation::DEFAULT,
            );
        });
        assert!(
            painted.is_empty(),
            "nothing under a driven slot that reads one value: {painted:?}"
        );
        let refusal = Refusal::affordance_said(
            &[thickness],
            Dimension::Length,
            Some(value),
            Notation::DEFAULT,
            pncad::document::Speaker::TAG,
        )
        .to_string();
        assert!(
            refusal.contains("currently 0.004 m"),
            "the refusal still says the value as the field does: {refusal}"
        );
    }

    /// **What a slot field shows, arm by arm**: a driven slot says its
    /// name and its expression ahead of the number and its value in the
    /// number's place — `name = source = value` in the one shape — with
    /// its edit opening on the source; a literal says its name and its
    /// number, `name = value`; a held draft is shown as typed, with no
    /// expression and nothing to seed, over a driven slot and a literal
    /// alike.
    #[test]
    fn a_slot_field_shows_its_reading_or_its_draft() {
        let value = SlotValue::of(Dimension::Length, 0.004).expect("a finite length");
        let driven = SlotRow {
            source: Some("t * 2".to_owned()),
            ..distance_row(
                SlotDriver::Expression {
                    variables: vec![variable("t")],
                },
                Ok(value),
            )
        };
        let showing = slot_showing(&driven, None, None, Notation::DEFAULT);
        assert_eq!(showing.name, None, "its row names it beside");
        assert_eq!(showing.expression.as_deref(), Some("t * 2"));
        assert_eq!(showing.text.as_deref(), Some("0.004 m"));
        assert_eq!(showing.source.as_deref(), Some("t * 2"));
        let named = slot_showing(&driven, Some("target x"), None, Notation::DEFAULT);
        assert_eq!(named.name.as_deref(), Some("target x"));
        assert_eq!(
            crate::props::slot_equation(&driven, Some("target x"), Notation::DEFAULT).to_string(),
            "target x = t * 2 = 0.004 m",
            "a driven argument says the one shape whole"
        );

        let literal = SlotRow {
            unit: Some(pncad::quantity::MM.def()),
            source: Some("4 mm".to_owned()),
            ..distance_row(SlotDriver::Literal, Ok(value))
        };
        let showing = slot_showing(&literal, Some("target x"), None, Notation::DEFAULT);
        assert_eq!(showing.text, None, "egui formats it");
        assert_eq!(
            (showing.name.as_deref(), showing.expression),
            (Some("target x"), None),
            "after its name, with no expression"
        );
        assert_eq!(
            crate::props::slot_equation(&literal, Some("target x"), Notation::DEFAULT).to_string(),
            "target x = 4 mm",
            "a literal says its name and its value"
        );
        for row in [&driven, &literal] {
            let showing = slot_showing(row, None, Some("t * undeclared"), Notation::DEFAULT);
            assert_eq!(
                showing.text.as_deref(),
                Some("t * undeclared"),
                "the draft is shown as typed"
            );
            assert_eq!(showing.expression, None, "with no expression ahead of it");
            assert_eq!(showing.source, None, "and is what the edit opens on");
        }
    }

    /// **A driven field too narrow for its expression cuts the
    /// expression, never the value, and says the whole equation on
    /// hover — once**: drawn by the real `value_field_ops`.
    ///
    /// Red if the head is laid out past the room the field's name gives
    /// it, if the value is cut, or if the hover says anything but the
    /// whole equation, or says it twice.
    #[test]
    fn a_cut_expression_is_said_whole_on_hover_and_only_there() {
        let long = "outer_enclosure_wall_thickness * 2 + gasket_compression_allowance";
        let value = SlotValue::of(Dimension::Length, 0.004).expect("a finite length");
        let row = SlotRow {
            source: Some(long.to_owned()),
            ..distance_row(
                SlotDriver::Expression {
                    variables: vec![variable("outer_enclosure_wall_thickness")],
                },
                Ok(value),
            )
        };
        let draw = |ui: &mut egui::Ui| {
            let mut ops = Vec::new();
            ui.horizontal(|ui| {
                super::value_field_ops(
                    ui,
                    Some(egui::Id::new("depth")),
                    slot_showing(&row, Some("depth"), None, Notation::DEFAULT),
                    super::value_gesture(crate::session::ValueGestureName::Slot {
                        node: pncad::document::RecipeNodeId::new(0, 1),
                        slot: SlotId::Distance,
                    }),
                    super::slot_doors(pncad::document::RecipeNodeId::new(0, 1), SlotId::Distance),
                    &mut ops,
                );
            });
        };
        let (region, painted) = drawn_in(REGION, draw);
        let head = painted
            .iter()
            .find(|run| run.text.starts_with("depth = "))
            .unwrap_or_else(|| panic!("the head is painted: {painted:?}"));
        assert!(
            head.text.contains('…'),
            "the expression is cut: {}",
            head.text
        );
        let shown = find(&painted, "0.004 m");
        assert_inside(region, head);
        assert_inside(region, shown);
        let whole = format!("depth = {long} = 0.004 m");
        let hovered = crate::pane::headless::painted_while_hovering("0.004 m", 0, draw);
        assert_eq!(
            hovered.matches(whole.as_str()).count(),
            1,
            "the hover says the whole equation once: {hovered}"
        );
    }

    #[test]
    fn a_slots_fault_is_said_under_its_row_inside_the_pane() {
        let row = distance_row(SlotDriver::Literal, Err(SlotFault::NoExpression));
        let (region, painted) = drawn_in(REGION, |ui| {
            slot_notes(
                ui,
                &Theme::DEFAULT,
                &row,
                &[],
                &pncad::document::Doc::empty_derived(
                    "slot-notes",
                    pncad::geom_core::Tol::witness(),
                ),
                Notation::DEFAULT,
            );
        });
        let fault = find(
            &painted,
            &format!(
                "{}: {}",
                SlotId::Distance.label(crate::sketch::ReadAs::Loops),
                SlotFault::NoExpression
            ),
        );
        assert_own_lines(region, fault);
    }

    #[test]
    fn a_variables_range_reading_is_said_over_its_stop_inside_the_pane() {
        let lines = [
            "proven 0.0012345678901234567 m…12.345678901234567 m".to_owned(),
            "checked to 0 m…24.691357802469134 m".to_owned(),
        ];
        let (region, painted) = drawn_in(REGION, |ui| {
            range_notes(
                ui,
                &Theme::DEFAULT,
                &lines.clone().map(pncad::document::Sentence::from),
                &pncad::document::Doc::empty_derived(
                    "range-notes",
                    pncad::geom_core::Tol::witness(),
                ),
                true,
            );
        });
        let stop = find(&painted, "stop");
        for line in &lines {
            let said = find(&painted, line);
            assert_own_lines(region, said);
            assert_under(said, stop);
        }
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use std::cell::Cell;

    use super::{body_toggle, free_move_probe};
    use crate::pane::headless::{painted_after_clicking, painted_text};
    use crate::props::Notation;
    use crate::session::SessionOp;
    use eframe::egui;
    use pncad::document::RecipeNodeId;

    const NODE: RecipeNodeId = RecipeNodeId::new(0, test_utils::refusal::tagged(4));

    /// **A start that is not the field's own number is said, with why**:
    /// where the field holds a number for each copy, or none, and never
    /// where it gives the variable its number.
    #[test]
    fn a_start_the_field_does_not_decide_is_said() {
        use super::{Dimension, Starting};
        use crate::drafts::{AskedField, NoNumber};
        use crate::props::{Notation, SlotValue};

        let count = Dimension::Count;
        let said = |value, picked| {
            Starting {
                dimensions: vec![count, Dimension::Length],
                field: Some(AskedField {
                    dimension: count,
                    value,
                    unit: None,
                }),
            }
            .unlike_the_field(picked, Notation::DEFAULT)
        };
        assert_eq!(said(Ok(SlotValue::Count(4)), Some(count)), None);
        assert_eq!(
            said(Err(NoNumber::PerMember), Some(count)).as_deref(),
            Some("the variable starts at 1: the field holds a number for each copy")
        );
        assert_eq!(
            said(Err(NoNumber::Unread), Some(Dimension::Length)).as_deref(),
            Some("the variable starts at 0 m: the field reads no number now")
        );
        assert!(said(Err(NoNumber::Unread), None).is_some(), "before a pick");
    }

    /// **A slot's number door reads a lone `0` as the constant, a
    /// count's too** (intended: G4's lone `0` is the constant at any
    /// dimension, and a count's zero is the integer constant): a zero,
    /// of either sign or a count, goes through the text door as `0`; any
    /// other number, and so `0 mm` too, which is text before it reaches
    /// either door, does not.
    #[test]
    fn a_slots_number_door_reads_a_lone_zero_as_the_constant() {
        use crate::props::SlotValue;
        use pncad::document::SlotId;
        let doors = super::slot_doors(NODE, SlotId::Distance);
        for zero in [
            SlotValue::Continuous(0.0),
            SlotValue::Continuous(-0.0),
            SlotValue::Count(0),
        ] {
            assert!(
                matches!(
                    (doors.number)(zero),
                    SessionOp::SetSlotExpression { ref text, .. } if text == "0"
                ),
                "{zero:?} is the constant"
            );
        }
        for value in [SlotValue::Continuous(0.002), SlotValue::Count(3)] {
            assert!(
                matches!((doors.number)(value), SessionOp::SetSlot { .. }),
                "{value:?} is a value typed"
            );
        }
    }

    /// **An assertion's shape row answers the shape a click chose**: a
    /// clearance's row offers every shape, and a click on `between`
    /// answers the band; a click on the shape it has answers nothing;
    /// a value claim's row offers no band.
    ///
    /// Red if a click answers another shape or none, the held shape is
    /// answered as a change, or a value is offered a band.
    #[test]
    fn the_bound_shape_row_answers_the_shape_clicked() {
        use pncad::document::{AssertionRelation, BoundShape, Claim, ClearanceBounds, VarId};
        let var = VarId::new(0, test_utils::refusal::tagged(7));
        let clearance = Claim::Clearance {
            a: var,
            b: var,
            bounds: ClearanceBounds::AtLeast(var),
        };
        let clicked = |claim: &Claim, label: &str| {
            let chosen = Cell::new(None);
            painted_after_clicking(label, |ui| {
                if let Some(shape) = super::bound_shape_row(ui, claim) {
                    chosen.set(Some(shape));
                }
            });
            chosen.get()
        };
        assert_eq!(clicked(&clearance, "between"), Some(BoundShape::Within));
        assert_eq!(clicked(&clearance, "at least"), None, "the shape it has");
        let value = Claim::Value {
            value: var,
            bound: var,
            relation: AssertionRelation::AtMost,
        };
        assert_eq!(clicked(&value, "exactly"), Some(BoundShape::Equal));
        let painted = painted_text(|ui| {
            let _ = super::bound_shape_row(ui, &value);
        });
        assert!(
            painted.contains("at most") && !painted.contains("between"),
            "a value is offered no band: {painted}"
        );
    }

    /// **A placement's mates are listed with their remove buttons, and
    /// each button removes its own mate**; a value has no line and no
    /// button, and the editor's door stands under the list.
    ///
    /// Red if a mate loses its remove button, a button answers another
    /// mate, a value is offered a remove, or a click on a mate's words
    /// or on `edit placement` removes anything.
    #[test]
    fn a_placements_mates_are_removable_from_the_properties() {
        use super::{EDIT_PLACEMENT, PlacementClicks, REMOVE_CONSTRAINT, placement_controls};
        use crate::nodes::test_constraint_row;
        use crate::pane::headless::painted_after_clicking_nth;
        use pncad::document::Coord;

        let bundle = [
            test_constraint_row(NODE, 8, 1, None),
            test_constraint_row(NODE, 9, 2, Some(Coord::SPIN)),
            test_constraint_row(NODE, 10, 3, None),
        ];
        let doors = [super::PlacementDoor {
            placement: NODE,
            says: EDIT_PLACEMENT.to_owned(),
            edits: super::EDITS_PLACEMENT,
            hover: None,
        }];
        assert_eq!(
            painted_text(|ui| {
                placement_controls(ui, &bundle, &doors);
            }),
            [
                "constraint 1: mate",
                REMOVE_CONSTRAINT,
                "constraint 3: mate",
                REMOVE_CONSTRAINT,
                EDIT_PLACEMENT,
            ]
            .join("\n"),
            "each mate with its button, no line for the value, then the editor's door"
        );
        assert_eq!(
            painted_text(|ui| {
                placement_controls(ui, &[], &doors);
            }),
            EDIT_PLACEMENT,
            "a placement that holds nothing yet has its editor's door alone"
        );
        let clicked = |target: &str, nth: usize| {
            let asked = Cell::new(PlacementClicks::default());
            painted_after_clicking_nth(target, nth, |ui| {
                let clicks = placement_controls(ui, &bundle, &doors);
                if clicks != PlacementClicks::default() {
                    asked.set(clicks);
                }
            });
            asked.take()
        };
        for (nth, mate) in [(0, bundle[0].mate), (1, bundle[2].mate)] {
            assert_eq!(
                clicked(REMOVE_CONSTRAINT, nth),
                PlacementClicks {
                    remove: Some(mate),
                    edit: None
                },
                "remove button {nth} removes its own mate"
            );
        }
        assert_eq!(
            clicked("constraint 1: mate", 0),
            PlacementClicks::default(),
            "a mate's words remove nothing"
        );
        assert_eq!(
            clicked(EDIT_PLACEMENT, 0),
            PlacementClicks {
                remove: None,
                edit: Some(NODE)
            },
            "the editor's door opens the editor and removes nothing"
        );
    }

    /// **The header's Delete deletes the node its label calls the
    /// feature, the node the graph marks selected.** A name the attribution
    /// walk cannot classify (here, no path) is said as made by its own
    /// node; the header deletes that one, says the drawn node as where
    /// the pick was taken, and `FaceSelection::feature` — what the graph
    /// highlights — answers the same node. A classified cap likewise.
    #[test]
    fn the_entity_headers_delete_is_the_feature_its_label_names() {
        use crate::nodes::PickedName;
        use crate::session::FaceSelection;
        use pncad::prelude::{CapEnd, EntityKind, StableName};
        let node = |n| RecipeNodeId::new(0, test_utils::refusal::tagged(n));
        let (named, drawn) = (node(3), node(5));
        let face = |path| FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: named,
                path,
            },
            node: drawn,
            body: 0,
        };
        let doc = pncad::document::Doc::empty_derived("no doc", pncad::geom_core::Tol::witness());
        let unclassified = face(Vec::new());
        let in_doc = pncad::document::Speaker::of(&doc);
        assert_eq!(
            (
                unclassified.feature(&doc),
                super::entity_header(&PickedName::face(&unclassified), in_doc).1
            ),
            (None, None),
            "a face no document here holds is of no feature, and none is offered"
        );
        let by = pncad::document::Speaker::TAG;
        let (said, feature) = super::entity_header(&PickedName::face(&unclassified), by);
        assert_eq!(
            (said.to_string(), feature),
            (
                "the face of node 000000000003, on node 000000000005".to_owned(),
                Some(named)
            ),
        );
        let cap = face(vec![editor_core::test_support::synthetic_cap(CapEnd::End)]);
        let (said, feature) = super::entity_header(&PickedName::face(&cap), by);
        assert_eq!(
            (said.to_string(), feature),
            (
                "the end cap of node 000000000003, on node 000000000005".to_owned(),
                Some(named)
            ),
        );
        assert_eq!(cap.feature(&doc), None);
    }

    /// **A click on the body's toggle flips it.**
    #[test]
    fn a_body_toggle_flips() {
        let changed = Cell::new(false);
        painted_after_clicking("shown in viewport", |ui| {
            let mut on = true;
            if body_toggle(ui, &mut on) {
                changed.set(true);
            }
        });
        assert!(changed.get(), "the click reached the checkbox");
    }

    /// The working notation every free-move row below is drawn in:
    /// millimetres, which is not the default, so a probe that kept a
    /// fixed unit reds whichever one it kept.
    const MILLIMETRES: Notation = Notation {
        length: pncad::quantity::MM,
        ..Notation::DEFAULT
    };

    /// **The free-move probe reads in the working notation**: its label
    /// names the notation's length unit, and its boxes show the
    /// translation in it.
    #[test]
    fn the_free_move_probe_is_labelled_and_shown_in_the_working_unit() {
        let painted = painted_text(|ui| {
            free_move_probe(ui, NODE, [0.25, 0.0, 0.0], MILLIMETRES, &mut Vec::new());
        });
        assert!(
            painted.contains("free-move probe (mm, display only):"),
            "the label names the working unit: {painted}"
        );
        assert!(
            painted
                .lines()
                .any(|line| line.trim().parse::<f64>() == Ok(250.0)),
            "and 0.25 m shows as 250 in it: {painted}"
        );
    }

    /// **A number typed into the probe commits in the working unit** —
    /// `5` in a millimetre box previews a frame 5 mm along x, which is
    /// `field.authored` and not the number as typed.
    #[test]
    fn a_number_typed_into_the_free_move_probe_commits_in_the_working_unit() {
        let ctx = egui::Context::default();
        let mut emitted: Vec<SessionOp> = Vec::new();
        let mut frame = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                free_move_probe(ui, NODE, [0.0; 3], MILLIMETRES, &mut emitted);
            });
            // The font atlas is built on the first pass and epaint
            // panics on a dropped delta nobody uploaded; nothing here
            // paints.
            output.textures_delta.clear();
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        frame(Vec::new());
        // Tab lands on x, which takes the focus with its text selected,
        // so the typed number replaces it.
        frame(vec![key(egui::Key::Tab)]);
        frame(vec![egui::Event::Text("5".to_owned())]);
        frame(vec![key(egui::Key::Enter)]);
        let previewed: Vec<[f64; 3]> = emitted
            .iter()
            .filter_map(|op| match op {
                SessionOp::PreviewFreeMove { node, frame } if *node == NODE => {
                    frame.motion().ok().map(|at| at.origin().to_array())
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            previewed,
            [[5.0 * 1.0e-3, 0.0, 0.0]],
            "one typed value, previewed as millimetres: {emitted:?}"
        );
        assert!(
            emitted
                .iter()
                .any(|op| matches!(op, SessionOp::CommitFreeMove { node } if *node == NODE)),
            "and committed: {emitted:?}"
        );
    }

    /// **A translation the working unit cannot name has no box to show
    /// it in**: the row says which notation could not name it and draws
    /// no field, where a coarser notation still shows the same value.
    #[test]
    fn a_free_move_the_working_unit_cannot_name_draws_no_reading() {
        let unnameable = [1.0e306, 0.0, 0.0];
        let mut emitted = Vec::new();
        let painted = painted_text(|ui| {
            free_move_probe(ui, NODE, unnameable, MILLIMETRES, &mut emitted);
        });
        assert!(
            painted.contains("no mm reading"),
            "the row says the millimetre value does not exist: {painted}"
        );
        assert!(
            !painted.contains("inf"),
            "and spells no infinity: {painted}"
        );
        assert!(emitted.is_empty(), "with no field there is nothing to emit");
        let metres = painted_text(|ui| {
            free_move_probe(ui, NODE, unnameable, Notation::DEFAULT, &mut Vec::new());
        });
        assert!(
            !metres.contains("no m reading"),
            "metres still name it, so the refusal is the notation's: {metres}"
        );
    }
}

/// **The variables list says each variable's value**, in the unit its
/// own field shows it in.
#[cfg(test)]
mod variable_lines {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use pncad::document::{Dimension, EvalError, SpokenVar, VarId, VarName};

    use super::{defined_showing, reading_faults, reading_notes, variable_showing};
    use crate::props::{
        DefinedRow, Definition, NO_VALUE, Notation, Reading, SlotDriver, SlotFault, SlotValue,
        VariableRow,
    };

    fn spoken(name: &'static str) -> SpokenVar {
        SpokenVar::new(VarId::new(0, 7), Some(VarName::from_static(name)))
    }

    fn defined(value: Result<Reading, SlotFault>) -> DefinedRow {
        DefinedRow {
            var: VarId::new(0, 8),
            label: spoken("w"),
            dimension: Dimension::Length,
            definition: Definition {
                formula: "2 * t".to_owned(),
                driver: SlotDriver::Expression {
                    variables: vec![spoken("t")],
                },
            },
            value,
        }
    }

    /// **A defined variable's field says its definition and its value
    /// in the one shape** — `= 2 * t =` ahead of the number, `40 mm` in
    /// its place, the formula what an edit opens on — and a literal
    /// count says its value alone.
    ///
    /// Red if the field goes back to the formula alone (it said no
    /// value), or if a literal count reads `= 4 = 4`.
    #[test]
    fn a_defined_variables_field_says_its_definition_and_its_value() {
        let millimetres = Notation {
            length: pncad::quantity::MM,
            ..Notation::DEFAULT
        };
        let row = defined(Ok(Reading::One(SlotValue::Continuous(0.04))));
        let showing = defined_showing(&row, millimetres);
        assert_eq!(
            (showing.expression.as_deref(), showing.text.as_deref()),
            (Some("2 * t"), Some("40 mm"))
        );
        assert_eq!(showing.source.as_deref(), Some("2 * t"));
        let count = DefinedRow {
            dimension: Dimension::Count,
            definition: Definition {
                formula: "4".to_owned(),
                driver: SlotDriver::Literal,
            },
            value: Ok(Reading::One(SlotValue::Count(4))),
            ..row
        };
        let showing = defined_showing(&count, Notation::DEFAULT);
        assert_eq!(
            (showing.expression, showing.text.as_deref()),
            (None, Some("4")),
            "a literal count says its value alone"
        );
    }

    /// **A free variable's field reads its value in its own unit**: a
    /// length declared in millimetres shows `20` in millimetres whatever
    /// the working notation, one remembering no unit reads in the
    /// working notation's (review of #6242), and a count reads as the
    /// number it is.
    #[test]
    fn a_free_variable_reads_its_value_in_its_own_unit() {
        let millimetres = Notation {
            length: pncad::quantity::MM,
            ..Notation::DEFAULT
        };
        let shows = |row: &VariableRow, notation| {
            let showing = variable_showing(row, notation);
            let number = showing.number.expect("the value has a reading");
            (
                showing.writing.unit.map(|unit| unit.symbol()),
                number.shown(),
            )
        };
        let row = VariableRow {
            var: VarId::new(0, 7),
            label: spoken("t"),
            dimension: Dimension::Length,
            value: SlotValue::Continuous(0.02),
            unit: Some(pncad::quantity::MM.def()),
        };
        assert_eq!(shows(&row, Notation::DEFAULT), (Some("mm"), 20.0));
        let unremembered = VariableRow {
            unit: None,
            ..row.clone()
        };
        assert_eq!(shows(&unremembered, millimetres), (Some("mm"), 20.0));
        let count = VariableRow {
            dimension: Dimension::Count,
            value: SlotValue::Count(3),
            unit: None,
            ..row
        };
        assert_eq!(shows(&count, Notation::DEFAULT), (None, 3.0));
    }

    /// A definition that reads nothing says the field's `?` in its
    /// value's place.
    #[test]
    fn a_defined_variable_that_reads_nothing_says_so_in_its_field() {
        let showing = defined_showing(
            &defined(Err(SlotFault::Eval(EvalError::NonFiniteResult))),
            Notation::DEFAULT,
        );
        assert_eq!(
            (showing.expression.as_deref(), showing.text.as_deref()),
            (Some("2 * t"), Some(NO_VALUE))
        );
    }

    /// **A definition refused at some members says why**: its field
    /// shows the span, and its notes are the values line and the
    /// refusals.
    #[test]
    fn a_partly_refused_definition_says_its_refusals_as_its_row_does() {
        let members = crate::props::MemberValues::new(
            vec![spoken("k")],
            vec![
                (vec![0], Ok(SlotValue::Continuous(0.01))),
                (vec![1], Err(EvalError::NonFiniteResult)),
            ],
        );
        let value = Ok(Reading::PerMember(members));
        let doc = pncad::document::Doc::empty_derived("refused", pncad::tolerance::witness());
        let faults = reading_faults("w", &value, &doc);
        assert!(!faults.is_empty(), "the refused member is said");
        let notes = reading_notes("w", &value, Dimension::Length, Notation::DEFAULT, &doc);
        assert_eq!(
            notes[1..],
            faults[..],
            "the row's refusal lines, and only those"
        );
        assert!(
            defined_showing(&defined(value), Notation::DEFAULT)
                .text
                .is_some_and(|text| text.contains(NO_VALUE)),
            "the span says a member refused"
        );
    }
}

/// **The selection's verdict is drawn quiet in every arm**, read off
/// the paint and held against fixed colours
/// ([`crate::pane::headless::Voices`]), through [`standing_verdict`] —
/// the function the header calls — so a loud tone put back at any arm
/// turns a row red.
#[cfg(test)]
mod verdict_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use editor_core::resolve::RecipeEditRef;
    use pncad::document::{
        Doc, HeldNodes, Label, NodeStanding, ProfileProgram, RecipeNodeId, SpokenVar, VarId,
        VarName,
    };
    use pncad::prelude::{CapEnd, EntityKind, StableName};
    use pncad::select::{Resolution, ResolutionFailure, ResolveError, ResolveIndeterminate};

    use super::standing_verdict;
    use crate::pane::headless::{Landed, Voices, find, find_opening, landed_voiced};
    use crate::session::{
        DocSession, EdgeSelection, FaceSelection, Selection, SessionOp, Standing,
    };
    use crate::theme::Theme;

    fn name(kind: EntityKind) -> StableName {
        StableName {
            kind,
            node: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
            path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
        }
    }

    fn face(resolution: Option<Resolution>) -> Standing {
        Standing::Face {
            face: FaceSelection {
                name: name(EntityKind::Face),
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(2)),
                body: 0,
            },
            resolution: resolution.map(Box::new),
        }
    }

    fn vanished(offers: Vec<StableName>) -> Resolution {
        Resolution::Failed(ResolutionFailure {
            error: ResolveError::NodeGone {
                name: name(EntityKind::Face),
                edit: RecipeEditRef::NodeDeleted {
                    node: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                },
            },
            offers,
        })
    }

    /// What [`standing_verdict`] painted for `standing`, with nothing
    /// landed.
    fn drawn(standing: &Standing) -> (Vec<Landed>, Voices) {
        drawn_over(standing, None)
    }

    /// What [`standing_verdict`] painted for `standing` over `landed`,
    /// keeping nothing of the selection's nodes.
    fn drawn_over(
        standing: &Standing,
        landed: Option<(&Doc<ProfileProgram>, &pncad::document::Evaluation<f64>)>,
    ) -> (Vec<Landed>, Voices) {
        drawn_keeping(standing, landed, &HeldNodes::default())
    }

    /// What [`standing_verdict`] painted for `standing` with nothing
    /// landed, `on_screen` the document shown.
    fn drawn_on(standing: &Standing, on_screen: &Doc<ProfileProgram>) -> String {
        let (painted, _) = landed_voiced(&Theme::DEFAULT, |ui, theme| {
            standing_verdict(
                ui,
                theme,
                standing,
                None,
                None,
                &HeldNodes::default(),
                on_screen,
            );
        });
        painted
            .iter()
            .map(|run| run.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// What [`standing_verdict`] painted for `standing` over `landed`,
    /// with `said` kept of the selection's nodes.
    fn drawn_keeping(
        standing: &Standing,
        landed: Option<(&Doc<ProfileProgram>, &pncad::document::Evaluation<f64>)>,
        said: &HeldNodes,
    ) -> (Vec<Landed>, Voices) {
        let nothing = Doc::empty_derived("verdict", pncad::tolerance::witness());
        let on_screen = landed.map_or(&nothing, |(doc, _)| doc);
        landed_voiced(&Theme::DEFAULT, |ui, theme| {
            standing_verdict(
                ui,
                theme,
                standing,
                landed,
                landed.map(|(doc, _)| doc),
                said,
                on_screen,
            );
        })
    }

    /// **A picked entity's verdict says its nodes as the landed
    /// document holds them**: the failed arm's name and the
    /// indeterminate arm's standing each say the block by its label
    /// over the document they were asked of, and in words with none;
    /// a minting node that document no longer holds, in words when
    /// the selection kept nothing.
    #[test]
    fn a_pick_verdict_says_its_nodes_from_the_landed_document() {
        let tol = pncad::tolerance::witness();
        let (mut doc, block, _) = crate::test_support::boss_on_block("verdict-speaks", tol);
        crate::test_support::edit_into(
            &mut doc,
            pncad::document::DocEdit::SetLabel {
                node: block,
                label: Some(pncad::document::Label::new("base block").expect("a label")),
            },
            tol,
        );
        let landed = editor_core::test_support::evaluate(
            &doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            tol,
        );
        // A block no document holds is words, its tag on hover (G4).
        let by_tag = "a node not in this document".to_owned();
        let name = StableName {
            kind: EntityKind::Face,
            node: block,
            path: vec![editor_core::test_support::cap_role(
                &doc,
                block,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        };
        let face = |resolution: Resolution| Standing::Face {
            face: FaceSelection {
                name: name.clone(),
                node: block,
                body: 0,
            },
            resolution: Some(Box::new(resolution)),
        };
        let gone = face(Resolution::Failed(ResolutionFailure {
            error: ResolveError::Vanished {
                name: name.clone(),
                diagnosis: editor_core::resolve::Diagnosis::BorderDelta {
                    node: block,
                    gone: Vec::new(),
                    new: Vec::new(),
                },
                last_good: None,
            },
            offers: Vec::new(),
        }));
        let waiting = face(Resolution::Indeterminate(ResolveIndeterminate {
            standing: NodeStanding::Failed { node: block },
        }));
        for (arm, standing, opening) in [
            (
                "failed",
                &gone,
                "this face no longer resolves in this evaluation: ",
            ),
            ("indeterminate", &waiting, "this face waits on "),
        ] {
            let (over_doc, _) = drawn_over(standing, Some((&doc, &landed)));
            let said = &find_opening(&over_doc, opening).text;
            assert!(
                said.contains("base block") && !said.contains(&by_tag),
                "the {arm} verdict says the block by its label over the landed document: {said}"
            );
            // Nothing landed: the document on screen says the block,
            // by its label — it is in that document.
            let shown = drawn_on(standing, &doc);
            assert!(
                shown.contains("base block") && !shown.contains(&by_tag),
                "the {arm} verdict says the block by its label with nothing landed: {shown}"
            );
            // Nor in that one: words, its tag on hover.
            let (untied, _) = drawn(standing);
            let said = &find_opening(&untied, opening).text;
            assert!(
                said.contains(&by_tag) && !said.contains("base block"),
                "the {arm} verdict says a block no document holds in words: {said}"
            );
        }

        // A node the landed document no longer holds has no label to
        // say: it is said in words over that document too, its tag on
        // hover.
        let deleted = RecipeNodeId::new(0, test_utils::refusal::tagged(1));
        assert!(doc.node(deleted).is_none(), "the fixture's id is absent");
        let stranded = StableName {
            kind: EntityKind::Face,
            node: deleted,
            path: vec![editor_core::test_support::synthetic_cap(CapEnd::End)],
        };
        let (over_doc, _) = drawn_over(
            &face(Resolution::Failed(ResolutionFailure {
                error: ResolveError::NodeGone {
                    name: stranded,
                    edit: RecipeEditRef::NodeDeleted { node: deleted },
                },
                offers: Vec::new(),
            })),
            Some((&doc, &landed)),
        );
        let said = &find_opening(&over_doc, "this face is stranded: ").text;
        assert!(
            !said.contains("end cap"),
            "the verdict is about this face, and does not say its name again: {said}"
        );
        assert!(
            said.contains("a node not in this document")
                && !said.contains(&test_utils::refusal::tag(deleted.0.digest())),
            "a deleted minting node is said in words over the landed document: {said}"
        );
    }

    /// **A selection whose node is deleted says it as it was picked**:
    /// the session keeps the selection's nodes spoken when it is made, so
    /// once the landed document no longer holds the face's minting node
    /// the verdict says the label it had, and a selected node deleted
    /// since heads the pane with it. Kept nothing, both say the tag.
    #[test]
    fn a_selection_whose_node_is_deleted_says_the_label_it_had_when_picked() {
        let tol = pncad::tolerance::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("verdict-keeps", tol);
        let picked_face = Selection::Face(FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: block,
                path: vec![editor_core::test_support::cap_role(
                    &doc,
                    block,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: block,
            body: 0,
        });
        // A node is named by its label, or its kind where nothing
        // speaks it (GUI-DESIGN G4).
        let labelled = "base block".to_owned();
        let by_tag = "node".to_owned();
        for selection in [picked_face, Selection::Node(block)] {
            let mut session = DocSession::inline(doc.clone(), tol);
            let named = session.perform(SessionOp::SetLabel {
                node: block,
                label: Some(Label::new("base block").expect("a label")),
            });
            assert!(named.refusal.is_none(), "{:?}", named.refusal);
            session.pump();
            session.perform(SessionOp::Select(selection.clone()));
            let deleted = session.perform(SessionOp::DeleteNode { node: block });
            assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
            session.pump();
            let (landed, evaluation) = session.landed_pair().expect("the delete landed");
            assert!(
                landed.node(block).is_none(),
                "the landed document lost the block"
            );
            let said = session.selection_said();
            match (&selection, session.standing()) {
                (Selection::Face(_), standing @ Standing::Face { .. }) => {
                    let (kept, _) = drawn_keeping(&standing, Some((landed, evaluation)), said);
                    let text = &find_opening(&kept, "this face is stranded: ").text;
                    assert!(
                        text.contains(&labelled) && !text.contains(&by_tag),
                        "the verdict says the minting node as it was picked: {text}"
                    );
                    let (bare, _) = drawn_over(&standing, Some((landed, evaluation)));
                    let text = &find_opening(&bare, "this face is stranded: ").text;
                    assert!(
                        text.contains(&by_tag),
                        "kept nothing, it is said by its kind: {text}"
                    );
                }
                (
                    Selection::Node(_),
                    Standing::Node {
                        node,
                        present: false,
                    },
                ) => {
                    let files = crate::parts::PartFiles::default();
                    assert_eq!(
                        super::selected_node_heading(Some(landed), &files, said, node),
                        labelled,
                        "a deleted node heads the pane by the label it had"
                    );
                    assert_eq!(
                        super::selected_node_heading(
                            Some(landed),
                            &files,
                            &HeldNodes::default(),
                            node,
                        ),
                        by_tag,
                        "kept nothing, it is said by its kind"
                    );
                }
                (_, other) => panic!("{selection:?} stands deleted as {other:?}"),
            }
        }
    }

    /// **A pick off the landed run is kept from it**: the viewport and
    /// the Checks window pick from the landed run, which can still hold
    /// a node the shown document has just deleted, so the selection
    /// keeps the node as the landed document says it.
    #[test]
    fn a_selection_keeps_what_the_document_it_was_picked_in_says() {
        let tol = pncad::tolerance::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("verdict-picked-in", tol);
        let face = Selection::Face(FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: block,
                path: vec![editor_core::test_support::cap_role(
                    &doc,
                    block,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node: block,
            body: 0,
        });

        let mut session = DocSession::inline(doc, tol);
        let named = session.perform(SessionOp::SetLabel {
            node: block,
            label: Some(Label::new("base block").expect("a label")),
        });
        assert!(named.refusal.is_none(), "{:?}", named.refusal);
        session.pump();
        let deleted = session.perform(SessionOp::DeleteNode { node: block });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        assert!(
            session.doc().node(block).is_none(),
            "the shown document lost the block before the pick"
        );
        session.perform(SessionOp::Select(face));
        assert_eq!(
            crate::nodes::spelled(&session.selection_said().spoken(block)),
            "base block",
            "the landed run still held the block, so the pick keeps its label"
        );
    }

    /// **A graph pick is kept from the shown document**: a node inserted
    /// since the last landing is held by the shown document alone, and
    /// the Properties pane draws it there, so the selection keeps it as
    /// the shown document says it.
    #[test]
    fn a_tree_pick_of_a_node_not_yet_landed_keeps_its_label() {
        let tol = pncad::tolerance::witness();
        let (doc, _, _) = crate::test_support::boss_on_block("verdict-unlanded", tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let added = session.perform(SessionOp::AddProfile {
            loops: vec![crate::test_support::rectangle_loop([0.0, 0.0], 0.01, 0.01).into()],
        });
        assert!(added.refusal.is_none(), "{:?}", added.refusal);
        let profile = *session.doc().ids().last().expect("the added profile");
        let named = session.perform(SessionOp::SetLabel {
            node: profile,
            label: Some(Label::new("floor").expect("a label")),
        });
        assert!(named.refusal.is_none(), "{:?}", named.refusal);
        assert!(
            session
                .landed_pair()
                .is_some_and(|(landed, _)| landed.node(profile).is_none()),
            "the landed run does not hold the profile yet"
        );
        let labelled = crate::nodes::name_of(session.doc(), profile);
        assert_eq!(labelled, "floor");
        session.perform(SessionOp::Select(Selection::Node(profile)));
        let deleted = session.perform(SessionOp::DeleteNode { node: profile });
        assert!(deleted.refusal.is_none(), "{:?}", deleted.refusal);
        session.pump();
        let files = crate::parts::PartFiles::default();
        assert_eq!(
            super::selected_node_heading(
                session.landed_pair().map(|(doc, _)| doc),
                &files,
                session.selection_said(),
                profile,
            ),
            labelled,
            "the deleted profile heads the pane as the shown document said it"
        );
    }

    /// **The kept nodes follow the last document that held them**: a
    /// label written or changed after the pick is the one a deleted
    /// node is said by, not the one it had when it was picked.
    #[test]
    fn a_deleted_selection_says_the_last_label_its_node_had() {
        let tol = pncad::tolerance::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("verdict-last-label", tol);
        let label = |name: &str| Some(Label::new(name).expect("a label"));
        for (what, at_pick, after) in [
            ("unlabelled, then labelled", None, "base"),
            ("labelled, then renamed", label("a"), "b"),
        ] {
            let mut session = DocSession::inline(doc.clone(), tol);
            let named = session.perform(SessionOp::SetLabel {
                node: block,
                label: at_pick,
            });
            assert!(named.refusal.is_none(), "{what}: {:?}", named.refusal);
            session.pump();
            session.perform(SessionOp::Select(Selection::Node(block)));
            let renamed = session.perform(SessionOp::SetLabel {
                node: block,
                label: label(after),
            });
            assert!(renamed.refusal.is_none(), "{what}: {:?}", renamed.refusal);
            let deleted = session.perform(SessionOp::DeleteNode { node: block });
            assert!(deleted.refusal.is_none(), "{what}: {:?}", deleted.refusal);
            session.pump();
            assert_eq!(
                super::selected_node_heading(
                    session.landed_pair().map(|(doc, _)| doc),
                    &crate::parts::PartFiles::default(),
                    session.selection_said(),
                    block,
                ),
                after.to_owned(),
                "{what}: the deleted node is said by its last label"
            );
        }
    }

    /// **A present node heads the pane as the landed document holds
    /// it**, as the face header beside it does: a rename that has not
    /// landed is not the heading yet.
    #[test]
    fn a_selected_nodes_heading_says_the_landed_label_while_a_rename_has_not_landed() {
        let tol = pncad::tolerance::witness();
        let (doc, block, _) = crate::test_support::boss_on_block("heading-landed", tol);
        let mut session = DocSession::inline(doc, tol);
        let label = |name: &str| SessionOp::SetLabel {
            node: block,
            label: Some(Label::new(name).expect("a label")),
        };
        assert!(session.perform(label("landed")).refusal.is_none());
        session.pump();
        session.perform(SessionOp::Select(Selection::Node(block)));
        assert!(session.perform(label("shown")).refusal.is_none());
        assert_eq!(
            crate::nodes::said(&super::selected_node_heading(
                session.landed_pair().map(|(doc, _)| doc),
                &crate::parts::PartFiles::default(),
                session.selection_said(),
                block,
            )),
            "landed",
            "the heading waits for the rename to land"
        );
    }

    /// **A name that no longer resolves is a state, not an error**, so
    /// it is drawn quiet — and the rebind count under it is secondary
    /// text, weak.
    #[test]
    fn a_vanished_faces_verdict_is_drawn_quiet_and_its_offer_count_weak() {
        let (painted, voices) = drawn(&face(Some(vanished(vec![name(EntityKind::Face)]))));
        assert_eq!(
            find_opening(&painted, "this face is stranded: ").ink,
            Some(voices.weak)
        );
        assert_eq!(
            find(&painted, "1 rebind candidate(s) offered").ink,
            Some(voices.weak)
        );
    }

    /// **An entity waiting on a failed node is quiet and names it** —
    /// the edge arm, and its noun off its own arm.
    #[test]
    fn an_edge_waiting_on_a_failed_node_is_drawn_quiet_and_names_it() {
        let standing = Standing::Edge {
            edge: EdgeSelection {
                name: name(EntityKind::Edge),
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(2)),
                body: 0,
            },
            resolution: Some(Box::new(Resolution::Indeterminate(ResolveIndeterminate {
                standing: NodeStanding::Failed {
                    node: RecipeNodeId::new(0, test_utils::refusal::tagged(1)),
                },
            }))),
        };
        let (painted, voices) = drawn(&standing);
        // The failed node is in no document here: words, never its tag
        // (G4).
        let failed = "this edge waits on a node not in this document, which failed";
        assert_eq!(find(&painted, failed).ink, Some(voices.weak));
    }

    /// **No evaluation yet is not a verdict about the pick**: it is
    /// said, quietly.
    #[test]
    fn a_pick_with_no_evaluation_behind_it_is_said_weak() {
        let (painted, voices) = drawn(&face(None));
        assert_eq!(
            find(&painted, "no evaluation yet to resolve this against").ink,
            Some(voices.weak)
        );
    }

    /// **A deleted node's one word is quiet**, beside its name.
    #[test]
    fn a_deleted_nodes_verdict_is_drawn_quiet() {
        let (painted, voices) = drawn(&Standing::Node {
            node: RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
            present: false,
        });
        assert_eq!(find(&painted, "deleted").ink, Some(voices.weak));
    }

    /// **An undeclared variable is said once, quiet** — the only line
    /// the pane draws for it (`properties_ui`'s `Variable` arm draws none)
    /// — and in the refusal vocabulary's words: the line is
    /// `Refusal::undeclared_wording`, which `Refusal::NoSuchVariable`
    /// opens with, so the pane and a drag's refusal cannot drift apart.
    #[test]
    fn an_undeclared_variables_verdict_is_drawn_quiet() {
        let var = SpokenVar::new(VarId::new(0, 9), Some(VarName::from_static("width")));
        let said = crate::session::Refusal::undeclared_wording(&var);
        assert_eq!(said, "variable width is not in this document");
        let (painted, voices) = drawn(&Standing::Variable {
            var,
            present: false,
        });
        assert_eq!(find(&painted, &said).ink, Some(voices.weak));
    }

    /// **A selection that still denotes has no verdict**, so nothing
    /// is said at all — not a quiet "fine".
    #[test]
    fn a_standing_that_still_denotes_says_nothing() {
        for standing in [
            Standing::Empty,
            Standing::Node {
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(3)),
                present: true,
            },
            Standing::Variable {
                var: SpokenVar::new(VarId::new(0, 9), Some(VarName::from_static("width"))),
                present: true,
            },
        ] {
            let (painted, _) = drawn(&standing);
            assert!(
                painted.is_empty(),
                "{standing:?} painted {:?}",
                painted.len()
            );
        }
    }
}

#[cfg(test)]
mod negated_text_tests {
    #![allow(clippy::expect_used)]

    use pncad::document::{Pose2Def, SketchAxis, SlotId};
    use pncad::geom_core::Tol;

    use crate::props::negated_text;
    use crate::session::{DocSession, SessionOp};
    use crate::test_support::{ang, len, square_profile};

    /// **An angle negated reads as a person would write it, and negated
    /// again as it was**, whatever it was written as.
    ///
    /// *Red if* the minus binds to the first term of a sum, or a second
    /// one is put before the first.
    #[test]
    fn an_angle_is_negated_and_back_whatever_it_is_written_as() {
        let tol = Tol::witness();
        let doc = pncad::document::Doc::empty_derived("negated", tol);
        let (doc, profile) = square_profile(&doc, 0.02, tol);
        let mut session = DocSession::inline(doc, tol);
        let revolve = session
            .perform(SessionOp::AddRevolve {
                profile,
                axis: Pose2Def::moved(SketchAxis::X, [len(0.0), len(0.05)], ang(0.0)),
                angle: ang(1.0),
            })
            .made
            .expect("a revolve");
        let slot = SlotId::RevolveAngle;
        let set = |session: &mut DocSession, text: &str| {
            let outcome = session.perform(SessionOp::SetSlotExpression {
                node: revolve,
                slot,
                text: text.to_owned(),
            });
            assert!(outcome.refusal.is_none(), "{text}: {:?}", outcome.refusal);
        };
        let sweep = pncad::document::VarName::from_static("sweep");
        let declared = session.perform(SessionOp::DeclareVar {
            name: sweep,
            value: pncad::document::FreeVar::continuous(pncad::document::Dimension::Angle, 1.0),
        });
        assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
        let shared = |session: &DocSession| {
            let doc = session.committed_doc();
            format!("{:?}", doc.var(doc.var_named("sweep").expect("declared")))
        };
        let variable = shared(&session);
        for (written, want) in [
            // The variable's readers are not its own to turn round.
            ("sweep", "-sweep"),
            ("90 deg", "-90 deg"),
            ("turn", "-turn"),
            ("turn + 5 deg", "-(turn + 5 deg)"),
            ("-(turn) + 5 deg", "-(-turn + 5 deg)"),
        ] {
            set(&mut session, written);
            let was = session.committed_doc().slot_expansion(revolve, slot);
            let negated = negated_text(session.committed_doc(), revolve, slot).expect("a slot");
            assert_eq!(negated, want, "{written}");
            set(&mut session, &negated);
            let back = negated_text(session.committed_doc(), revolve, slot).expect("a slot");
            set(&mut session, &back);
            let is = session.committed_doc().slot_expansion(revolve, slot);
            assert_eq!(is, was, "{written} and back by {negated} and {back}");
            assert_eq!(shared(&session), variable, "{written} leaves the variable");
        }
    }
}
