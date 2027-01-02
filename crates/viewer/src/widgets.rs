//! **The free helpers over `egui::Ui` that the chrome shares.**
//!
//! Mostly the panes; [`message`] is also the toolbar's and the checks
//! window's, because where a sentence wraps is a question about the
//! region it is drawn in rather than about which pane drew it.
//!
//! This module is part of the `app` driver rather than a vocabulary —
//! it names `egui`, and [`delete_button`] reads a
//! [`crate::session::DocSession`] because the wording it draws is the
//! session's own answer.
//!
//! None of the others reads the application or the session: the pane
//! modules own that, and hand these numbers, units and labels.
//!
//! **Most of what is here draws one row or one field** from values the
//! caller already holds, and returns what the user did with it. The
//! rule that produces the exceptions is *a function that takes no
//! `ui: &mut egui::Ui`*, and there are forty-seven — re-derived from this
//! file's own text by
//! `roster_tests::the_helpers_that_take_no_ui_are_the_ones_named_here`,
//! so the list below goes red rather than stale: `wrapped_in_region`,
//! which lays a sentence out without drawing it; [`message_floor`] and
//! [`widest_number`], which measure the width it is laid out at, with
//! `overrun` and [`column_left`], which measure what its column leaves it;
//! `rest_of_the_line`, `left_of_the_line` and `goes_past`, which say what
//! a row has left and what does not fit there, with `button_width`,
//! [`arrow_menu_width`],
//! [`combo_width`], `widest` and `field_room`, which measure what is asked
//! of it; `typed_count`, which reads the text typed at a form's count;
//! [`fold`], which lays a fold's heading out and leaves it to be shown;
//! [`number_text`] and [`number_field`], which render
//! and build rather than draw;
//! [`unit_choices`], which reads the unit table for a chooser;
//! [`install_number_formatter`], which writes a style; `twin`, which
//! picks a fused step's arrival role, and `direction_args`, which names the
//! arguments a direction is written by; [`value_gesture`] and
//! [`free_move_gesture`],
//! which mint a gesture's operations from its name; and [`drag_ops`]
//! with [`drag_gesture_ops`], which read a `Response`; and
//! [`let_go_of_the_focused_edit`], which writes a context's focus and
//! memory, and [`clicked_away`], which lets a button that goes give the
//! focus up, noting when under `let_go_id`, with `hand_keyboard` and
//! `take_keyboard`, which pass it to the commit the press leads to;
//! `context_menu`, which hangs a menu on a `Response`; [`type_over`],
//! which opens a value field to be typed over, and `select_all`, which selects its text;
//! [`open_door`], which leaves word in it for a door field;
//! [`doors_context`], which hangs a menu on a field's `Response`;
//! [`doors_width`], which measures the `…` a row leaves room for;
//! `doors_hover`, which says what a `…` offers; [`hold_working_notation`]
//! with `working_notation`, which leave the frame's working notation in
//! the context's memory and read it back where a sentence is drawn;
//! [`slot_field_key`], which names the id a slot's value field is drawn
//! under; [`text_in_the_field`], which answers what is typed in the
//! focused value field and nowhere else, with `untaken_slot`, which names
//! where that text is kept; [`entered`], which reads the Enter that left
//! a one-line field; `under`, which answers the widget at a point of the
//! last frame; `begins_at`, which reads a frame's time before it
//! begins; `drops_driven`, which says why a choice that would drop an
//! expression is greyed; and `closes_a_path`, which says why a choice
//! that would close a path is.
//! Every read of Escape is [`escape`]'s, the one record of the field with
//! the keyboard is [`typing`]'s, and where the keyboard goes on from a
//! field it left is [`tabbing`]'s.
//!
//! [`drag_ops`] is the one worth naming — it is the one mapping from a
//! `DragValue` to session operations, and the whole reason a dragged
//! number in this crate emits one committed edit rather than one per
//! frame.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

pub(crate) mod arrival;
pub(crate) mod escape;
pub(crate) mod tabbing;
pub(crate) mod typing;

use eframe::egui;
use pncad::document::{Dimension, RecipeNodeId, StepArg};
use pncad::geom_core::Point2;
use pncad::profile::{
    ArcArrival, ArcData, ArcMode, ArcSide, ArcSweep, CoordinateAxis, DirectedTarget, Direction,
    FilletFrom, FilletTo, LineArrival, Rounding, SpecForms, Step, Target, TargetKind, TipState,
    ToForm, arc_specs_at,
};
use pncad::quantity::{AngleUnit, LengthUnit, UnitDef};

use crate::drafts::{CountOf, Refused};
use crate::forms::{
    FieldWriting, MAX_CIRCLE_SPLIT, MIN_CIRCLE_SPLIT, arc_mode_hover, axis_label, side_label,
    target_kind_meaning, winding_label,
};
use crate::props;
use crate::session::{DocSession, FreeMoveName, GestureName, SessionOp, ValueGestureName};
use crate::sketch;
use crate::theme::Theme;

/// What an open form's or tool's closing button says where nothing it
/// did has landed: it drops what the form holds, and that is all of it.
pub(crate) const CANCEL: &str = "Cancel";

/// What a live editor's closing button says: its changes landed as they
/// were made and stay, so closing it cancels nothing.
pub(crate) const CLOSE: &str = "Close";

/// **The door to a form or a tool**: the one button that opens what
/// `label` names, drawn while it is closed. Every door in the panes is
/// drawn here, so a door looks one way wherever it stands; what a click
/// opens is the caller's, which is why this answers the response.
pub(crate) fn door(ui: &mut egui::Ui, label: impl Into<egui::WidgetText>) -> egui::Response {
    ui.button(label)
}

/// **A form whose open state is a flag**, behind its [`door`]: closed,
/// the door, which opens it when clicked. Answers whether the form is
/// open — whether the caller draws it.
pub(crate) fn form_door(ui: &mut egui::Ui, label: &str, open: &mut bool) -> bool {
    if !*open && door(ui, label).clicked() {
        *open = true;
    }
    *open
}

/// **A menu behind a button**: every menu of the chrome is drawn here, or
/// is a [`context_menu`]; a profile step's own closes as its entries say.
/// A `Tab` into it reaches its first entry, and an entry picked by a key
/// closes it as one picked by a click does ([`closing_on_a_key`]).
pub(crate) fn menu<'a, R>(
    ui: &mut egui::Ui,
    label: impl egui::IntoAtoms<'a>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let add = |ui: &mut egui::Ui| closing_on_a_key(ui, add);
    if egui::containers::menu::is_in_menu(ui) {
        // egui draws a menu in a menu, and leaves no say in its background.
        return ui.menu_button(label, add);
    }
    let button = ui.button(label);
    let drawn = egui::Popup::menu(&button).sense(NO_STOP).show(add);
    egui::InnerResponse::new(drawn.map(|menu| menu.inner), button)
}

/// **The menu a secondary click on `on` opens**, otherwise a [`menu`].
pub(crate) fn context_menu(on: &egui::Response, add: impl FnOnce(&mut egui::Ui)) {
    let _ = egui::Popup::context_menu(on)
        .sense(NO_STOP)
        .show(|ui| closing_on_a_key(ui, add));
}

/// What a menu's own background senses: the click that raises it over
/// what it covers, and no keyboard. egui's own choice takes the keyboard
/// too, and is then a stop of `Tab` where there is nothing to press.
pub(crate) const NO_STOP: egui::Sense = egui::Sense::CLICK;

/// **`add` drawn in a menu, which closes on the frame a key presses one
/// of its entries**: egui closes a menu on a click of the pointer alone.
/// Not where that press opened or shut a menu in this one.
fn closing_on_a_key<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    use egui::containers::menu::MenuState;
    let pressed = ui
        .input(|input| input.key_pressed(egui::Key::Enter) || input.key_pressed(egui::Key::Space))
        && !ui.ctx().text_edit_focused();
    let on_an_entry = pressed
        && (ui.memory(egui::Memory::focused))
            .and_then(|id| ui.ctx().read_response(id))
            .is_some_and(|entry| entry.layer_id == ui.layer_id() && entry.sense.senses_click());
    let (id, inner_open) = MenuState::from_ui(ui, |state, stack| (stack.id, state.open_item));
    let answer = add(ui);
    if on_an_entry && inner_open.is_none() && MenuState::is_deepest_open_sub_menu(ui.ctx(), id) {
        ui.close();
    }
    answer
}

/// What a form's [`commit_row`] was clicked for this frame.
#[derive(Clone, Debug)]
pub(crate) struct Closing {
    /// The commit was clicked.
    pub(crate) commit: bool,
    /// The commit's button, where it can be pressed.
    pub(crate) live: Option<egui::Id>,
    /// [`CANCEL`], for its click and what its hover adds.
    pub(crate) cancel: egui::Response,
}

/// **An open form's closing row**: its commit, labelled with what it
/// makes, then whatever else the form keeps beside it (`between`), then
/// [`CANCEL`]. `blocked` is why the commit is withheld, said on the
/// disabled commit's hover; `None` leaves it live. A form that says the
/// reason in the open as well hands the same words to both.
///
/// The row wraps, so a commit whose words are long (a combine naming the
/// placements it writes) stays in the pane.
///
/// The form closes on its Cancel here, and on its commit only once the
/// document ACCEPTS the op — that is the caller's to read, so a refused
/// commit keeps what was typed.
pub(crate) fn commit_row(
    ui: &mut egui::Ui,
    commit: impl Into<egui::WidgetText>,
    blocked: Option<&str>,
    between: impl FnOnce(&mut egui::Ui),
) -> Closing {
    row(ui, |ui| {
        let commit = gated(ui, egui::Button::new(commit), blocked, None);
        between(ui);
        Closing {
            commit: commit.clicked(),
            live: commit.enabled().then_some(commit.id),
            cancel: ui.button(CANCEL),
        }
    })
    .inner
}

/// **A sentence drawn so that it WRAPS INSIDE THE REGION it is drawn
/// in** — a refusal, a fault, a check finding, the status line.
///
/// egui wraps a label by its LAYOUT (`egui::Ui::wrap_mode`; nothing in
/// this chrome sets a style wrap mode), and both answers a layout gives
/// are wrong for a sentence:
///
/// - in an ordinary horizontal row the mode is `Extend`, so a sentence
///   wider than the pane is drawn past its right-hand edge;
/// - in a WRAPPING row — the toolbar — `egui::Label::layout_in_ui`
///   starts the text beside the widget before it and puts every later
///   line at the left edge of the panel, which for the toolbar is the
///   window's.
///
/// So the text is handed over as a galley already laid out
/// ([`wrapped_in_region`]), the one path `layout_in_ui` neither extends
/// nor re-places, and the wrap mode is asked for rather than inherited,
/// so a future context-wide `Style::wrap_mode` would leave a message
/// where it is.
///
/// **The width is the region's** (`egui::Ui::available_width`), which
/// egui answers three ways: from the cursor to the right-hand edge in an
/// ordinary row; the whole row in a wrapping one, where the galley is
/// then too wide for what is left and moves whole to the next line; and
/// **in a container that sizes itself, the width it began at or the
/// widest content it has held since** — `egui::Resize::begin` ratchets
/// up to last frame's content and never back, so a sentence wraps at
/// that width and a wider row beside it widens the container rather
/// than the other way round. An `egui::Window` begins at egui's own
/// default unless it is given a width; the Checks window
/// (`crate::app`'s `checks_window`) and the part chooser
/// (`crate::pane::create`'s `part_window`) each give theirs one.
///
/// # A floor, and then the pane scrolls
///
/// Below [`message_floor`] a message stops narrowing: it is laid out at
/// the floor, wider than its region, and the scroll area each chrome
/// pane is drawn in (`crate::app`'s `ViewerBehavior::pane_ui`) scrolls
/// to the rest. Wrapping on down gives four characters a line. The
/// floor also keeps a number whole: epaint breaks a line at a space
/// while there is one to break at, and the floor leaves room for the
/// widest number [`crate::readout`] tells and the space after
/// it. A longer word — a path, or a number glued to punctuation — can
/// still be broken where epaint's own rule breaks it.
///
/// A message that reaches the floor is a finding about the layout that
/// put it there; `crate::pane::status`'s `nested_indent` is one this
/// chrome answered. The toolbar's status line is another: the panel it
/// is in does not scroll, so the line has a row of its own that does
/// (`crate::app`'s `toolbar_ui`).
///
/// # Characters or width: the rule
///
/// **A VALUE is bounded by its characters, at its source; a SENTENCE is
/// bounded by its region, here.** What decides is what a line break does
/// to the text: a number broken or clipped reads as a different number
/// ([`crate::readout::MAX_CHARS`]), while a sentence broken between
/// words still says what it said. A field's text is a value with no
/// bound: its exact spelling is as long as it is ([`number_text`]). The two meet at the floor, which is the width of the widest
/// value a sentence can quote.
///
/// The voice is the caller's, through [`message_toned`].
pub(crate) fn message(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) -> egui::Response {
    let galley = wrapped_in_region(ui, text);
    ui.add(egui::Label::new(galley))
}

/// [`message`], as a link — the same wrap, and a click.
///
/// A message that points at the row to fix is one gesture from it
/// rather than an id to hunt for, and a pointer long enough to need
/// wrapping is exactly the one worth clicking.
///
/// It wears the one link look ([`as_link`]), the look a mention in a
/// [`sentence`] wears, and the same hover ground behind it.
pub(crate) fn message_link(ui: &mut egui::Ui, text: impl crate::nodes::Plain) -> egui::Response {
    let text = as_link(ui, egui::RichText::new(text.to_string()));
    let galley = wrapped_in_region(ui, text);
    let ground = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(egui::Label::new(galley).sense(egui::Sense::click()));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let fill = ui.visuals().widgets.hovered.weak_bg_fill;
        ui.painter()
            .set(ground, egui::Shape::rect_filled(response.rect, 2.0, fill));
    }
    response
}

/// **The one look of a link in the chrome**: the hyperlink colour,
/// underlined — a [`message_link`], and each linkable mention a
/// [`sentence`] draws.
fn as_link(ui: &mut egui::Ui, text: egui::RichText) -> egui::RichText {
    text.color(ui.visuals().hyperlink_color).underline()
}

/// [`message`] in the voice its [`frame::Tone`] asks for — the one
/// line a call site needs for both halves of how a message is drawn.
///
/// The wrap stays [`message`]'s and the voice stays
/// [`crate::app::toned`]'s, which is the chrome's one tone-to-colour
/// mapping and the same one the toolbar's badges and the node
/// rows' badges read. A call site that spelled `.weak()` itself
/// would be a third answer to what `Advisory` looks like.
///
/// [`frame::Tone`]: crate::frame::Tone
pub(crate) fn message_toned(
    ui: &mut egui::Ui,
    text: impl crate::nodes::Plain,
    theme: &Theme,
    tone: crate::frame::Tone,
) -> egui::Response {
    message(ui, crate::app::toned(text, theme, tone))
}

/// **A kernel sentence, drawn**: [`message`]'s wrap, its words in
/// `tone`'s voice where it has one ([`crate::app::toned`]'s mapping),
/// and each mention [`crate::relations::link`] answers for `on_screen`
/// in the one link look ([`as_link`]); a mention it answers nothing for
/// — another document's, or a node `on_screen` no longer holds — is
/// drawn as words. Answers what the mention clicked this frame
/// selects, if one was.
///
/// The sentence is ONE galley, one section per run, so it wraps as the
/// same text drawn by [`message`] does, a mention included, and it is
/// an `egui::Label` over that galley: its text selects and copies as a
/// message's does, and it carries the label's widget info. A click is
/// placed on its character by `egui::Galley::cursor_from_pos` and
/// confirmed against that character's box (`pos_from_cursor` either
/// side of it), so a click past a row's end, or between two rows,
/// lands on nothing; the character's run is found by counting
/// characters, since a glyph's section index is epaint's own. The
/// mention under the pointer is drawn on the hover ground.
pub(crate) fn sentence(
    ui: &mut egui::Ui,
    said: &pncad::document::Sentence,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    tone: Option<(&Theme, crate::frame::Tone)>,
) -> Option<crate::session::Selection> {
    sentence_drawn(ui, said, on_screen, tone).1
}

/// [`sentence`], with the label's response beside what it selects: for
/// a caller that hangs a hover on the whole sentence (a toolbar badge,
/// `app::draw_badge`).
pub(crate) fn sentence_drawn(
    ui: &mut egui::Ui,
    said: &pncad::document::Sentence,
    on_screen: &pncad::document::Doc<pncad::document::ProfileProgram>,
    tone: Option<(&Theme, crate::frame::Tone)>,
) -> (egui::Response, Option<crate::session::Selection>) {
    use pncad::document::{Mentioned, Run};
    // A mention's text: the kernel's one spelling, which is what
    // `Sentence::from(mention)` spells too — the text
    // `frame::Message::new`'s mark rule reads.
    // A node's mention is its name alone; its hover says which node
    // (GUI-DESIGN G4).
    let mut hovers: Vec<Option<String>> = Vec::new();
    let said_runs: Vec<(String, Option<crate::session::Selection>)> = said
        .runs()
        .iter()
        .map(|run| match run {
            Run::Words(words) => {
                hovers.push(None);
                (words.clone(), None)
            }
            // A surface that chose a notation (a failure's) told the
            // sentence in it before drawing it; a told run left is said
            // in the frame's working notation, never in metres by default.
            Run::Told(told) => {
                hovers.push(None);
                (told.in_notation(working_notation(ui)), None)
            }
            // Its own hover, which tells it from another said in the
            // same words (two copies "not in this document").
            Run::ByTag(tagged) => {
                hovers.push(Some(crate::nodes::by_tag_hover(tagged)));
                (crate::nodes::by_tag_text(tagged), None)
            }
            Run::Mention(mention) => {
                hovers.push(Some(match mention.mentioned() {
                    Mentioned::Node(node) => crate::nodes::node_hover(node),
                    Mentioned::Var(var) => crate::nodes::var_hover(var),
                }));
                (
                    crate::nodes::mention_in(on_screen, mention),
                    crate::relations::link(on_screen, mention),
                )
            }
        })
        .collect();
    // A run said as nothing (an id given as an aside) has no character
    // to hover: its hover rides on the run before it.
    for at in 1..said_runs.len() {
        if said_runs[at].0.is_empty()
            && let Some(aside) = hovers[at].take()
        {
            hovers[at - 1] = Some(match hovers[at - 1].take() {
                Some(before) => format!("{before}\n{aside}"),
                None => aside,
            });
        }
    }
    let linked = said_runs.iter().any(|(_, selects)| selects.is_some());
    let mut job = egui::text::LayoutJob::default();
    // Each run's first character, and its selection where it is a link.
    let mut runs: Vec<(usize, Option<crate::session::Selection>)> = Vec::new();
    let mut chars = 0;
    // A node's name has a look of its own (G4): its link is strong.
    let nodes: Vec<bool> = said
        .runs()
        .iter()
        .map(|run| matches!(run, Run::Mention(mention) if mention.node().is_some()))
        .collect();
    for ((text, selects), node) in said_runs.into_iter().zip(&nodes) {
        runs.push((chars, selects.clone()));
        chars += text.chars().count();
        let rich = egui::RichText::new(text);
        let rich = match (selects.is_some(), tone) {
            (true, _) if *node => as_link(ui, rich).strong(),
            (true, _) => as_link(ui, rich),
            (false, Some((theme, tone))) => crate::app::voiced(rich, theme, tone),
            // A linked sentence's label is interactive, and egui tints
            // an interactive label's unset colour on hover: its words
            // keep the text colour.
            (false, None) if linked => rich.color(ui.visuals().text_color()),
            (false, None) => rich,
        };
        rich.append_to(
            &mut job,
            ui.style(),
            egui::FontSelection::Default,
            ui.text_valign(),
        );
    }
    let galley = wrapped_in_region(ui, job);
    let ground = ui.painter().add(egui::Shape::Noop);
    // An unlinked sentence is a message's label as it is, its text
    // selectable; a linked one is clicked.
    let label = egui::Label::new(std::sync::Arc::clone(&galley));
    let label = if linked {
        label.sense(egui::Sense::click())
    } else {
        label
    };
    let mut response = ui.add(label);
    let origin = response.rect.min;
    // The run whose character the pointer is on.
    let on_run = |at: egui::Pos2| -> Option<usize> {
        let local = at - origin;
        let near = galley.cursor_from_pos(local).index.0;
        let on = [near.checked_sub(1), Some(near)]
            .into_iter()
            .flatten()
            .filter(|&at| at < chars)
            .find(|&at| {
                let from = galley.pos_from_cursor(egui::text::CCursor::new(at));
                let to = galley.pos_from_cursor(egui::text::CCursor::new(at + 1));
                (from.min.x..to.min.x).contains(&local.x)
                    && (from.min.y..=from.max.y).contains(&local.y)
            })?;
        Some(runs.partition_point(|(first, _)| *first <= on) - 1)
    };
    // The run under the pointer, if it is a link's.
    let under = |at: egui::Pos2| on_run(at).filter(|&run| runs[run].1.is_some());
    // A run that is no link and says something on hover: its own.
    if let Some(run) = response.hover_pos().and_then(&on_run)
        && runs[run].1.is_none()
        && let Some(Some(hover)) = hovers.get(run)
    {
        response = response.on_hover_text(hover);
    }
    if let Some(run) = response.hover_pos().and_then(&under) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        let end = runs.get(run + 1).map_or(chars, |(first, _)| *first);
        let fill = ui.visuals().widgets.hovered.weak_bg_fill;
        let mut ground_rects: Vec<egui::Rect> = Vec::new();
        for at in runs[run].0..end {
            let from = galley.pos_from_cursor(egui::text::CCursor::new(at));
            let to = galley.pos_from_cursor(egui::text::CCursor::new(at + 1));
            let char_box = egui::Rect::from_min_max(from.min, egui::pos2(to.min.x, from.max.y));
            match ground_rects.last_mut() {
                Some(last) if (last.min.y - char_box.min.y).abs() < 0.5 => {
                    *last = last.union(char_box);
                }
                _ => ground_rects.push(char_box),
            }
        }
        let shapes = ground_rects
            .into_iter()
            .map(|rect| egui::Shape::rect_filled(rect.translate(origin.to_vec2()), 2.0, fill))
            .collect();
        ui.painter().set(ground, egui::Shape::Vec(shapes));
        if let Some(Some(hover)) = hovers.get(run) {
            response = response.on_hover_text(hover);
        }
    }
    let followed = if response.clicked() {
        response
            .interact_pointer_pos()
            .and_then(&under)
            .and_then(|run| runs[run].1.clone())
    } else {
        None
    };
    (response, followed)
}

/// The one place the wrap rule [`message`]'s doc states is spelled,
/// so its three doors cannot drift apart.
///
/// **The text style is the chrome's, not one of its own.** The
/// fallback font is `egui::FontSelection::Default`, the one
/// `egui::Label::layout_in_ui` passes, so a message and a `ui.label`
/// are the same call on this argument rather than two calls that
/// happen to agree. They would agree either way today: egui consults
/// `egui::Style::override_font_id` and
/// `egui::Style::override_text_style` ahead of any fallback, for a
/// plain string and a `RichText` alike, so a context-wide style
/// override moves both. The wrap MODE is a decision about messages
/// ([`message`] says why); the font is not.
fn wrapped_in_region(
    ui: &egui::Ui,
    text: impl Into<egui::WidgetText>,
) -> std::sync::Arc<egui::Galley> {
    // A region that asks for one line (a toolbar entry bounded in
    // width) is cut with an ellipsis; every other region wraps.
    let mode = match ui.style().wrap_mode {
        Some(egui::TextWrapMode::Truncate) => egui::TextWrapMode::Truncate,
        _ => egui::TextWrapMode::Wrap,
    };
    text.into().into_galley(
        ui,
        Some(mode),
        (ui.available_width() - overrun(ui)).max(message_floor(ui)),
        egui::FontSelection::Default,
    )
}

/// The tag a [`column()`] is found by.
const COLUMN: &str = "a pane's column";

/// **A pane's column**: `add`, in a region whose right-hand edge its rows
/// and its sentences keep to, whatever is drawn past it.
///
/// A control drawn past the edge of an `egui::Ui` widens it, and all that
/// is drawn in it after wraps at the wider edge, so without this one long
/// row carries every row under it out of view. A region that is widened
/// so that it scrolls sideways (the toolbar, `crate::app`'s `sideways`)
/// is no column.
pub(crate) fn column<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let tagged = egui::UiStackInfo::default().with_tag(COLUMN);
    ui.scope_builder(egui::UiBuilder::new().ui_stack_info(tagged), add)
        .inner
}

/// **How far past its [`column()`]'s right-hand edge `ui` has been
/// widened**, in points: nothing outside a column. The edge is the
/// narrowest that `ui` and the regions between it and the column began
/// with.
fn overrun(ui: &egui::Ui) -> f32 {
    let widened = ui.max_rect().right();
    let mut edge = widened;
    for region in ui.stack().iter() {
        edge = edge.min(region.max_rect.right());
        if region.info.tags.contains(COLUMN) {
            return widened - edge;
        }
    }
    0.0
}

/// **What is left of `ui` inside its column**: its room, less what it has
/// been widened by ([`overrun`]).
pub(crate) fn column_left(ui: &egui::Ui) -> egui::Rect {
    let mut rect = ui.available_rect_before_wrap();
    rect.max.x = (rect.right() - overrun(ui)).max(rect.left());
    rect
}

/// **A row of controls, whole in a pane of any width**: one that does not
/// fit beside the last starts a line of its own, at the edge the column
/// began with ([`column_left`]). Every row of a pane that ends in a button
/// or a choice is drawn by this: a value past the edge can be scrolled to,
/// and a button past it says half of what it does.
pub(crate) fn row<R>(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let room = egui::vec2(column_left(ui).width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true);
    ui.allocate_ui_with_layout(room, layout, add)
}

/// **What is left of `ui`'s line where a thing drawn next could start a
/// line instead**: `None` in a row that does not wrap, and for the first
/// thing on its line, which has nowhere better to go.
///
/// No more than is on screen: a pane narrower than the line it lays out
/// (a side panel at the window's edge) clips it.
fn left_of_the_line(ui: &egui::Ui) -> Option<f32> {
    let wraps = ui.layout().is_horizontal() && ui.layout().main_wrap();
    (wraps && ui.cursor().left() > ui.max_rect().left() + 0.5).then(|| rest_of_the_line(ui))
}

/// Whether a thing `width` points wide, its natural width, goes past what
/// is `left` of its line ([`left_of_the_line`]): the half point is the
/// rounding between a width measured and one drawn.
fn goes_past(left: Option<f32>, width: f32) -> bool {
    left.is_some_and(|left| width > left + 0.5)
}

/// **Where a thing goes in a wrapping row, by its natural width**: beside
/// the last where it fits there, and on a line of its own where it does
/// not. The one place that decides it.
///
/// egui moves a label or a button by itself. What it does not move is a
/// thing drawn in a region of its own, which it lays out in whatever is
/// left of the line: a picker ([`combo`]), a number ([`NumberField`]), a
/// value's `…` ([`doors_menu`]), a button that breaks its words
/// ([`whole_button`]) and one that waits for the pointer ([`losing`]).
/// Each asks here before it is drawn, with the width it would have on a
/// line of any length, never the width it was drawn at.
pub(crate) fn place(ui: &mut egui::Ui, width: f32) {
    if goes_past(left_of_the_line(ui), width) {
        ui.end_row();
    }
}

/// **The narrowest width a [`message`] is laid out at**: the widest
/// number [`crate::readout`] tells ([`widest_number`]) and
/// one space after it, in the font a message resolves to.
///
/// The space is what keeps that number whole. epaint tests a glyph for
/// overflow BEFORE it records the glyph as a place to break
/// (`epaint::text::text_layout`'s `line_break`), so when a number
/// starts a line, the overflow that ends the line fires on the space
/// after it — and with no space yet recorded on that line, the break
/// falls back to a `-`, a `.`, or any character, inside the number. A
/// line wide enough for the number and its space never overflows
/// there.
pub(crate) fn message_floor(ui: &egui::Ui) -> f32 {
    let font = egui::FontSelection::Default.resolve(ui.style());
    widest_number(ui, &font) + ui.fonts_mut(|fonts| fonts.glyph_width(&font, ' '))
}

/// **How wide the widest number [`crate::readout`] tells lays
/// out in `font`**, in points: `readout`'s own bound over the glyphs it
/// writes ([`crate::readout::widest_render`]), and one pixel.
///
/// The pixel is epaint's: it snaps each glyph's position to the pixel
/// grid, which can move a line's last glyph right of what the advances
/// sum to by up to half a pixel. Measured: `-1.7976931348623157e308` in
/// monospace, where it fills all twenty-three widest glyphs, ends 0.09
/// points past them at a scale of 1.01.
pub(crate) fn widest_number(ui: &egui::Ui, font: &egui::FontId) -> f32 {
    let render =
        ui.fonts_mut(|fonts| crate::readout::widest_render(|glyph| fonts.glyph_width(font, glyph)));
    render + 1.0 / ui.ctx().pixels_per_point()
}

/// **The text a bare numeric field shows**: a number with no unit,
/// spelled by the fields' one rule ([`props::FieldNumber::text`]) —
/// its exact shortest digits, positional at every magnitude. The
/// context's default formatter ([`install_number_formatter`]).
///
/// `egui` hands a formatter a decimal range off the drag speed, and
/// that range is no part of the answer: a field's text is the value's
/// exact spelling, which has one length whatever the drag would round
/// to. A drag commits `round_to_decimals(value, auto_decimals)`
/// (`egui::DragValue::ui`), so the text a drag steps through is the
/// short spelling of what it commits.
pub(crate) fn number_text(value: f64) -> String {
    props::FieldNumber::bare(value).text(value)
}

/// **A whole number a form holds**, and the one of its kind a count
/// field's `f64` lands as.
pub(crate) trait Held: egui::emath::Numeric {
    fn holding(number: f64) -> Self;
}

/// A count field's `f64` is whole and within the type's range already
/// ([`count_field`]).
macro_rules! held_whole {
    ($($whole:ty),*) => {$(
        impl Held for $whole {
            fn holding(number: f64) -> Self {
                number as $whole
            }
        }
    )*};
}
held_whole!(i64, u32, usize);

/// **Every numeric field in the chrome**, written as `writing` says: an
/// arrow key moves it by the writing's tick, and a drag by a share of
/// the value it starts from ([`props::Scrub`]).
///
/// One constructor rather than an `egui::DragValue::new` at each site,
/// because the text is one decision about all of them rather than a
/// patch to the length ones: `over` is the value the field is over and
/// the unit it is written in, and the text is that value's exact
/// spelling in that unit ([`props::FieldNumber::text`]), the same rule
/// at every dimension. A count field is a bare number whose value is an
/// integer, so it reads as its digits.
///
/// # Text the field itself produced is not an edit
///
/// The text is a render AND a commit path: an `egui::DragValue` seeds
/// its keyboard edit with the text it last showed and writes the parse
/// back when focus leaves, so clicking into a field and clicking away
/// again hands the chrome's own render straight back at it — an edit
/// nobody made, charged an undo step, and read through the number
/// door's float, which from sixteen figures can land a float away from
/// the value the text names
/// (`work/told/a-float-door-loses-what-the-text-door-keeps.md`).
///
/// **The echo is identifiable as text, exactly**, which is why the
/// rule is a comparison rather than a tolerance: the formatter below
/// is the one that produced what the keyboard edit was seeded with, so
/// the text it returned is kept and the parser compares the typed text
/// against it ([`crate::props::echoed`], the rule's one home). Equal
/// is the field talking to itself and parses to nothing; different is
/// the user's and takes the number door.
///
/// **Here rather than at each write-back**, for the reason the
/// formatter is here: a field's write-back is spelled at every call
/// site and this is the one constructor they share.
/// [`crate::pane::properties`]' two value fields arrive through
/// [`value_field_ops`], which replaces both closures because it also
/// has to say which DOOR a typed text took; it asks
/// [`crate::props::echoed`] the same question in the same words.
///
/// **`egui`'s builders REPLACE rather than compose, so at that one
/// call site the cell and both closures below are built and
/// discarded** — `custom_formatter` and `custom_parser` each
/// overwrite an `Option`. The rule there is carried by
/// [`value_field_ops`]' own pair and by nothing here, so deleting
/// that parser as redundant would not fall back to this one: it would
/// leave the field on `egui`'s default parser with no echo veto at
/// all. Two spellings of one rule, and this sentence is the only
/// thing standing between them and a silent merge.
///
/// **What this does not reach is the twelfth site** — see
/// [`install_number_formatter`], which can carry the render as a
/// context default and cannot carry this, because `egui::Style` has a
/// `number_formatter` and no parser. There is no such site:
/// `roster_tests::no_numeric_field_bypasses_the_door` refuses one
/// anywhere in the crate outside this file.
pub(crate) fn number_field(
    value: &mut f64,
    writing: FieldWriting,
    over: props::FieldNumber,
) -> NumberField<'_> {
    // The text this frame's field rendered, taken from the formatter
    // that rendered it rather than re-derived: `egui` chooses the
    // decimal range from the drag speed and the display scaling, so a
    // second call here could disagree with the one the field used.
    let rendered = std::rc::Rc::new(core::cell::RefCell::new(String::new()));
    let parsed = std::rc::Rc::clone(&rendered);
    let started = *value;
    // Where a drag's number lands, while one is on this field.
    let landing: Landing = std::rc::Rc::default();
    let lands = std::rc::Rc::clone(&landing);
    let drag = egui::DragValue::from_get_set(move |moved| {
        if let Some(moved) = moved {
            *value = lands.get().unwrap_or(moved);
        }
        *value
    });
    let drag = drag.speed(writing.tick).custom_parser(move |text| {
        if props::echoed(text, &parsed.borrow()) {
            return None;
        }
        match props::field_edit(text) {
            props::FieldEdit::Number(number) => Some(number),
            // Not a number at all: the field keeps the value it
            // holds, which is what `egui`'s own parser does with a
            // text it cannot read.
            props::FieldEdit::Expression(_) | props::FieldEdit::Empty => None,
        }
    });
    NumberField {
        drag,
        scrubbed: ((started, over), writing, landing),
        stops: (f64::NEG_INFINITY, f64::INFINITY),
        prefix: String::new(),
        rendered,
        spells: Box::new(move |value| over.text(value)),
        room: None,
        said: None,
        live: true,
    }
    .custom_formatter(move |value, _| over.text(value))
}

/// **The widest a numeric field's number is drawn**, in widest glyphs
/// of the field's font: a sign, ten figures and a point.
///
/// A field's text is its value's exact spelling, which can take
/// seventeen figures and the zeros of its magnitude
/// ([`props::FieldNumber::text`]), and an `egui::DragValue` lays its
/// text out unwrapped, as wide as it is. Three such boxes in a row
/// (the free-move probe's) are wider than a properties pane, so a field
/// as wide as its text would push the pane out and change width
/// mid-drag. A field is as wide as its text up to this, and a longer
/// text is clipped at the field's edge, marked with `…`, and said whole
/// on hover ([`NumberField`]).
pub(crate) const FIELD_GLYPHS: usize = 12;

/// **Where a number stands in its row while a hand is on it**: where it
/// stood as the hand came, for as long as it is typed in or dragged.
///
/// An open field shows its text without the name ahead of it, and a
/// dragged one a number of another length, so a field drawn as wide as
/// what it shows would let the next one in the row come under the pointer
/// resting on it, and a second press would then be on that one. An open
/// field is therefore no smaller than it was, and keeps its line; a
/// longer text widens it, up to its room. A row of another width is another
/// row, where it is placed anew.
#[derive(Clone, Copy)]
struct Seat {
    field: egui::Id,
    size: egui::Vec2,
    starts_a_line: bool,
    /// How wide its row was.
    row: f32,
}

impl Seat {
    /// **Take the seat kept `at` a place in its row**, for a field whose
    /// natural width is `width`: the one held where a hand is on it, and
    /// where it fits ([`place`]) otherwise.
    fn take(ui: &mut egui::Ui, at: egui::Id, width: f32) -> (Option<Self>, bool) {
        let held = ui.data(|data| data.get_temp::<Self>(at)).filter(|held| {
            ui.memory(|memory| memory.has_focus(held.field))
                || ui.ctx().is_being_dragged(held.field)
        });
        let left = left_of_the_line(ui);
        let row = Self::row(ui);
        let held = held.map(|mut held| {
            if (held.row - row).abs() > 0.5 {
                held.size.x = held.size.x.min(row);
                held.starts_a_line = goes_past(left, held.size.x);
                held.row = row;
            }
            held
        });
        let moves = held.map_or_else(|| goes_past(left, width), |held| held.starts_a_line);
        if moves && left.is_some() {
            ui.end_row();
        }
        (held, moves)
    }

    /// How wide the row `ui` draws is, whatever has widened it since.
    fn row(ui: &egui::Ui) -> f32 {
        ui.max_rect().width() - overrun(ui)
    }

    /// Keep the seat of the field `drawn`, for the next pass to
    /// [`Self::take`].
    fn keep(
        ui: &egui::Ui,
        at: egui::Id,
        (held, moves): (Option<Self>, bool),
        drawn: &egui::Response,
    ) {
        let seat = Self {
            field: drawn.id,
            size: held.map_or(drawn.rect.size(), |held| held.size),
            starts_a_line: moves,
            row: held.map_or_else(|| Self::row(ui), |held| held.row),
        };
        ui.data_mut(|data| data.insert_temp(at, seat));
    }
}

/// **A numeric field: [`number_field`]'s `egui::DragValue`, drawn no
/// wider than [`FIELD_GLYPHS`] allow.**
///
/// egui offers no width for a `DragValue` (it builds its button with
/// `TextWrapMode::Extend`), so the field is laid out in a child `Ui`
/// whose clip rect is the field's room, and the parent's cursor moves
/// past the room only. Its text is still the whole positional spelling:
/// what a keyboard edit opens on and what the echo veto compares are
/// unchanged. Clipped, the field ends in `…` and says its whole text on
/// hover. A keyboard edit over a text longer than the room shows its
/// head: egui's edit inside a `DragValue` does not clip, so it does not
/// scroll to its cursor either.
///
/// The builder methods are the `egui::DragValue` ones the chrome uses.
/// [`Self::custom_formatter`] records what the formatter returned, which
/// is the text [`number_field`]'s echo veto compares against and the
/// text the hover says.
pub(crate) struct NumberField<'a> {
    drag: egui::DragValue<'a>,
    /// The number the field opened on and the value it is over, how it
    /// is written, and where the field's setter reads the drag on it.
    scrubbed: ((f64, props::FieldNumber), FieldWriting, Landing),
    /// Where a drag of the field stops, either way.
    stops: (f64, f64),
    prefix: String,
    rendered: std::rc::Rc<core::cell::RefCell<String>>,
    /// How the field spells a number, for where it goes in its row
    /// before it is drawn.
    spells: Box<dyn Fn(f64) -> String + 'a>,
    /// The room the field is drawn in, where it is not the one its
    /// prefix asks for ([`Self::room`]).
    room: Option<f32>,
    /// What the field says on hover, whole, where that is not its
    /// prefix and its text, and whether its prefix cut it short
    /// ([`Self::said`]).
    said: Option<(String, bool)>,
    /// Whether the field's value takes a number as it is typed, which is
    /// egui's own way ([`Self::update_while_editing`]).
    live: bool,
}

/// The number the drag on a field has it at ([`props::Scrub::landed`]),
/// set as the field is drawn and read by its setter in place of egui's
/// own; `None` where no drag is on it.
type Landing = std::rc::Rc<core::cell::Cell<Option<f64>>>;

/// **The drag on a value field, as it started**: the pointer drags one
/// field at a time.
#[derive(Clone, Copy)]
pub(crate) struct Scrubbing {
    field: egui::Id,
    scrub: props::Scrub,
    /// The value the field was over when it started.
    began: props::FieldNumber,
    /// What the drag has added so far, in the field's unit, and where the
    /// pointer was when it had.
    travel: f64,
    at: egui::Pos2,
}

impl Scrubbing {
    /// Where the drag is kept.
    fn slot() -> egui::Id {
        egui::Id::new("the_field_dragged")
    }

    /// Where [`Self::over_picture`] keeps the picture.
    fn picture() -> egui::Id {
        egui::Id::new("what_the_picture_shows")
    }

    /// **Tell the frame's fields what the picture shows**: the bodies
    /// drawn, and how far it reaches in metres from its middle to its
    /// edge, which is all there is to read where none is. A drag of a
    /// length from zero is scaled to it ([`Self::shown`]).
    pub(crate) fn over_picture(
        ctx: &egui::Context,
        scene: &std::sync::Arc<crate::scene::SceneMesh>,
        reach: f64,
    ) {
        let picture = (std::sync::Arc::clone(scene), reach);
        ctx.data_mut(|data| data.insert_temp(Self::picture(), picture));
    }

    /// **The size of what the picture shows**, metres: the longest side
    /// of the bodies drawn, else how far it reaches. Measured as a drag
    /// starts, since it walks every corner drawn.
    fn shown(ctx: &egui::Context) -> Option<f64> {
        let (scene, reach) = ctx.data(|data| {
            data.get_temp::<(std::sync::Arc<crate::scene::SceneMesh>, f64)>(Self::picture())
        })?;
        Some(scene.longest_side().unwrap_or(reach))
    }

    /// **The drag on the field `id`**, with the pointer where it is now,
    /// and whether it is a fine one (Shift held); `None` where none is on
    /// it. The first pass of a drag reads it off the number the field
    /// holds then, and the value it is over.
    fn on(
        ctx: &egui::Context,
        id: egui::Id,
        ((value, over), writing): ((f64, props::FieldNumber), FieldWriting),
    ) -> Option<(Self, bool)> {
        let held = ctx
            .data(|data| data.get_temp::<Self>(Self::slot()))
            .filter(|held| held.field == id);
        if !ctx.is_being_dragged(id) {
            if held.is_some() {
                ctx.data_mut(|data| data.remove::<Self>(Self::slot()));
            }
            return None;
        }
        let (at, delta, fine) = ctx.input(|input| {
            (
                input.pointer.interact_pos(),
                input.pointer.delta(),
                input.modifiers.shift_only(),
            )
        });
        let mut held = held.unwrap_or_else(|| Self {
            field: id,
            scrub: props::Scrub::of(value, writing.dimension, writing.unit, Self::shown(ctx)),
            began: over,
            travel: 0.0,
            at: at.unwrap_or_default() - delta,
        });
        // Measured from where the pointer was last read, so a frame drawn
        // in two passes counts its motion once.
        if let Some(at) = at {
            let moved = at - held.at;
            held.travel += held.scrub.travel(f64::from(moved.x - moved.y), fine);
            held.at = at;
        }
        ctx.data_mut(|data| data.insert_temp(Self::slot(), held));
        Some((held, fine))
    }

    /// **The value the number `number` of the field `id` stands for**, the
    /// field being over `over`: the value the drag on it began on, to its
    /// last bit, where the drag is back there.
    fn stands_for(ctx: &egui::Context, id: egui::Id, over: props::FieldNumber, number: f64) -> f64 {
        ctx.data(|data| data.get_temp::<Self>(Self::slot()))
            .filter(|held| held.field == id && held.began.shown().to_bits() == number.to_bits())
            .map_or_else(|| over.canonical_of(number), |held| held.began.canonical())
    }
}

/// **The text a value field's open edit holds and nothing took**, under
/// the field's id: written by the field each frame it has the focus
/// ([`NumberField`]).
#[derive(Clone)]
struct Untaken {
    field: egui::Id,
    text: String,
}

/// Where [`Untaken`] is kept: one field at a time has the keyboard.
fn untaken_slot() -> egui::Id {
    egui::Id::new("text_in_the_field")
}

/// **The text typed over the value of the focused field, and in nothing
/// but the field**: `None` where no value field has the focus, or it
/// holds what it showed, or a number its value has already taken.
///
/// Every value field is a [`NumberField`], so this answers for all of
/// them. A name's or a label's field keeps its text in `Drafts`, whose
/// own answer is `Drafts::typed_texts`.
pub(crate) fn text_in_the_field(ctx: &egui::Context) -> Option<String> {
    let focused = ctx.memory(egui::Memory::focused)?;
    ctx.data(|data| data.get_temp::<Untaken>(untaken_slot()))
        .filter(|untaken| untaken.field == focused)
        .map(|untaken| untaken.text)
}

impl<'a> NumberField<'a> {
    /// `egui::DragValue::prefix`, and the prefix counted in the room.
    pub(crate) fn prefix(mut self, prefix: impl ToString) -> Self {
        let prefix = prefix.to_string();
        self.drag = self.drag.prefix(prefix.clone());
        self.prefix = prefix;
        self
    }

    /// **Draw the field in `room` points**, whatever its prefix: a field
    /// whose prefix says more than its name keeps the room its name
    /// gave it.
    pub(crate) fn in_room(mut self, room: f32) -> Self {
        self.room = Some(room);
        self
    }

    /// **What the field says on hover**: `said`, and said whenever the
    /// field is clipped or `shortened` — one hover, never two.
    pub(crate) fn said(mut self, said: String, shortened: bool) -> Self {
        self.said = Some((said, shortened));
        self
    }

    /// Stop a drag of the field at `stops`; what is typed is its
    /// reader's to judge.
    fn stopping_at(mut self, stops: (f64, f64)) -> Self {
        self.stops = stops;
        self
    }

    /// `egui::DragValue::update_while_editing`.
    pub(crate) fn update_while_editing(mut self, update: bool) -> Self {
        self.drag = self.drag.update_while_editing(update);
        self.live = update;
        self
    }

    /// `egui::DragValue::custom_formatter`, which REPLACES the one
    /// [`number_field`] built; what `formatter` returns is recorded for
    /// the clipped field's hover.
    pub(crate) fn custom_formatter(
        mut self,
        formatter: impl 'a + Fn(f64, core::ops::RangeInclusive<usize>) -> String,
    ) -> Self {
        let rendered = std::rc::Rc::clone(&self.rendered);
        let formatter = std::rc::Rc::new(formatter);
        let spells = std::rc::Rc::clone(&formatter);
        self.spells = Box::new(move |value| spells(value, 0..=0));
        self.drag = self.drag.custom_formatter(move |value, range| {
            let text = formatter(value, range);
            rendered.replace(text.clone());
            text
        });
        self
    }

    /// `egui::DragValue::custom_parser`, which REPLACES the one
    /// [`number_field`] built.
    pub(crate) fn custom_parser(mut self, parser: impl 'a + Fn(&str) -> Option<f64>) -> Self {
        self.drag = self.drag.custom_parser(parser);
        self
    }

    /// **`draw`, the field `id`, letting go of the keyboard at a press
    /// outside it** rather than at the click that press may become: the
    /// typed text lands as the button goes down, so what the release
    /// presses is worked out from the document that has it, and a control
    /// the new number greys does nothing. A press on the field itself
    /// keeps its edit.
    fn landing_at_a_press(
        ctx: &egui::Context,
        id: egui::Id,
        draw: impl FnOnce() -> egui::Response,
    ) -> egui::Response {
        if !ctx.memory(|memory| memory.has_focus(id)) {
            return draw();
        }
        let press = egui::SurrenderFocusOn::Presses;
        let before = ctx.options_mut(|options| {
            core::mem::replace(&mut options.input_options.surrender_focus_on, press)
        });
        let response = draw();
        ctx.options_mut(|options| options.input_options.surrender_focus_on = before);
        response
    }

    /// The room a field with `prefix` has in `ui`: the prefix, then
    /// [`FIELD_GLYPHS`] of the widest glyph a number is spelled in,
    /// inside the button's padding; never under egui's own minimum.
    pub(crate) fn room(ui: &egui::Ui, prefix: &str) -> f32 {
        let font = egui::TextStyle::Button.resolve(ui.style());
        let (prefix, glyph) = ui.fonts_mut(|fonts| {
            let prefix = if prefix.is_empty() {
                0.0
            } else {
                fonts
                    .layout_no_wrap(prefix.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            };
            let glyph = crate::readout::GLYPHS
                .chars()
                .map(|glyph| fonts.glyph_width(&font, glyph))
                .fold(0.0, f32::max);
            (prefix, glyph)
        });
        let text = prefix + FIELD_GLYPHS as f32 * glyph + 1.0 / ui.ctx().pixels_per_point();
        (text + 2.0 * ui.spacing().button_padding.x).max(ui.spacing().interact_size.x)
    }
}

impl egui::Widget for NumberField<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let Self {
            mut drag,
            scrubbed: (value, writing, landing),
            stops: (lowest, highest),
            prefix,
            rendered,
            spells,
            room,
            said,
            live,
        } = self;
        let room = room.unwrap_or_else(|| NumberField::room(ui, &prefix));
        let natural = button_width(ui, &format!("{prefix}{}", spells(value.0)));
        let natural = natural.max(ui.spacing().interact_size.x).min(room);
        let at = ui.next_auto_id().with("seat");
        let seat = Seat::take(ui, at, natural);
        // What egui draws the field in at the least, open or not.
        let least = seat.0.map_or(egui::Vec2::ZERO, |held| held.size);
        let room = room.max(least.x);
        let origin = ui.cursor().min;
        let height = ui.spacing().interact_size.y;
        let bounds = egui::Rect::from_min_size(origin, egui::vec2(room, height));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(bounds)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.set_clip_rect(
            ui.clip_rect()
                .intersect(bounds.expand2(egui::vec2(0.0, 1.0e4))),
        );
        let width = &mut child.spacing_mut().interact_size.x;
        *width = width.max(least.x);
        // The id the field is about to take.
        let id = child.next_auto_id();
        if let Some((held, fine)) = Scrubbing::on(ui.ctx(), id, (value, writing)) {
            drag = drag.speed(held.scrub.per_point);
            let lands = held.scrub.landed(held.travel, fine);
            landing.set(Some(lands.max(lowest).min(highest)));
        }
        let mut response = Self::landing_at_a_press(ui.ctx(), id, || child.add(drag));
        if response.has_focus() {
            let id = response.id;
            ui.data_mut(|data| {
                let text = data.get_temp::<String>(id).filter(|text| {
                    !(live && matches!(props::field_edit(text), props::FieldEdit::Number(_)))
                });
                match text {
                    Some(text) => {
                        data.insert_temp(untaken_slot(), Untaken { field: id, text });
                    }
                    None => data.remove::<Untaken>(untaken_slot()),
                }
            });
        }
        let laid = response.rect;
        let clipped = laid.width() > room;
        // An open field's box is a point lower than a closed one's.
        let height = laid.height().max(least.y);
        let rect = egui::Rect::from_min_size(
            egui::pos2(laid.left(), laid.center().y - height / 2.0),
            egui::vec2(laid.width().min(room), height),
        );
        ui.advance_cursor_after_rect(rect);
        response.rect = rect;
        response.interact_rect = response.interact_rect.intersect(rect);
        Seat::keep(ui, at, seat, &response);
        if clipped && !response.has_focus() {
            let visuals = ui.style().interact(&response);
            let font = egui::TextStyle::Button.resolve(ui.style());
            let painter = ui.painter_at(rect);
            let mark = painter.layout_no_wrap("…".to_owned(), font, visuals.text_color());
            let pad = ui.spacing().button_padding.x;
            let cover = egui::Rect::from_min_max(
                egui::pos2(rect.right() - mark.size().x - pad, rect.top() + 1.0),
                egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
            );
            painter.rect_filled(cover, 0.0, visuals.weak_bg_fill);
            painter.galley(
                egui::pos2(cover.left(), rect.center().y - mark.size().y / 2.0),
                mark,
                visuals.text_color(),
            );
        }
        match said {
            Some((said, shortened)) if clipped || shortened => {
                response = response.on_hover_text(said);
            }
            Some(_) => {}
            None if clipped => {
                let whole = rendered.borrow().clone();
                response = response.on_hover_text(format!("{prefix}{whole}"));
            }
            None => {}
        }
        response
    }
}

/// **The floor under [`number_field`]: the same rule, as the
/// context's own default.**
///
/// [`number_field`] states the rule where a reader can see it, and
/// that is why it exists — but a constructor can only bind the sites
/// that call it. A twelfth field written as a bare
/// `egui::DragValue::new`, a helper that wraps the widget instead of
/// this door, or an `egui::Slider` (which renders its value through a
/// `DragValue` of its own) each gets `egui`'s precision rule back, and
/// nothing at the call site says so.
///
/// Setting [`egui::Style::number_formatter`] answers that as a
/// DEFAULT rather than as a detection: a site that does not
/// deliberately spell its own `custom_formatter` is already right, so
/// there is no arrival to notice. A site that DOES spell one is
/// making a statement — a hex or a clock field — and is left alone.
///
/// **`all_styles_mut` rather than `style_mut`, and that is
/// load-bearing.** `egui` keeps one `Style` per theme and
/// `crate::app`'s `apply_polarity` states a theme PREFERENCE rather
/// than freezing visuals, so the user can move between them at any
/// time; a formatter written onto only the theme in force at startup
/// would be dropped by the first switch, in the direction nobody
/// looks. `field_tests::a_bare_field_survives_a_theme_switch` is the
/// assertion that would break.
///
/// **The floor carries the RENDER and cannot carry the COMMIT.**
/// [`number_field`]'s other half — *text the field itself produced is
/// not an edit* — lives in a `custom_parser`, and `egui::Style` has a
/// `number_formatter` and no counterpart for parsing. So a bare
/// `egui::DragValue` on a context this has run on shows its float's
/// exact spelling, with no unit to spell a value in, and writes that
/// text back when a click leaves it: the same float, so the value
/// stands (`field_tests::a_bare_field_writes_its_render_back_unmoved`).
///
/// **So the twelfth site is refused rather than relied on**:
/// `roster_tests::no_numeric_field_bypasses_the_door` reds on a bare
/// `egui::DragValue` anywhere under `crates/viewer/src` outside this
/// file. The floor stays — it is what makes a site that slips past a
/// gate revision show the right text anyway — but *every numeric
/// field in this crate goes through the door* is a standing fact now
/// rather than a census somebody took once.
pub(crate) fn install_number_formatter(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.number_formatter = egui::style::NumberFormatter::new(|value, _| number_text(value));
    });
}

/// **One gesture vocabulary**: the four operations a drag on one field
/// emits, in the words that field's own doors speak.
///
/// A struct rather than four parameters because [`Self::commit`] and
/// [`Self::cancel`] are the same type and mean opposite things —
/// positionally they sit one transposition away from a chrome that
/// lands what the user abandoned and abandons what they landed, with
/// nothing between the mistake and the user to catch it.
///
/// **The four name ONE gesture, and the fields are private so that
/// they cannot name four.** The only way to build one outside this
/// module is [`value_gesture`] or [`free_move_gesture`], each of which
/// takes the gesture's name once and mints all four operations from
/// it ([`GestureName`]); a panel that spelled the target per operation
/// could preview into one field and commit another, which is a
/// convention away from a real edit landing on the wrong slot.
///
/// **The value [`Self::preview`] carries is the GESTURE's, not a
/// widget's.** A slot and a variable each drag one number, so for
/// those two the distinction is invisible; the free-move probe drags a
/// rigid frame written as three millimetre boxes, and every preview it
/// emits carries the WHOLE frame ([`vec3_row_ops`]). The type is
/// therefore the caller's, and the bound that says so lives on
/// [`drag_ops`] and [`drag_gesture_ops`] where the value is applied.
pub(crate) struct GestureVocabulary<Preview, Op = SessionOp> {
    /// Open the gesture: emitted on the press.
    begin: Op,
    /// Move it: emitted on every frame the value changes under the
    /// pointer, carrying that value. Nothing it emits is committed.
    preview: Preview,
    /// Land it: emitted when a pointer release ends the drag.
    commit: Op,
    /// Abandon it: emitted when Escape ends the drag instead
    /// ([`drag_gesture_ops`]).
    cancel: Op,
}

impl<Preview, Op> GestureVocabulary<Preview, Op> {
    /// **A gesture over a HELD value** — one a draft holds rather than
    /// the session: the press is `begin`, where the held field judges
    /// the drag as the session judges a slot's, and every frame the
    /// value moves is `preview` of it. The release is `rest`: the draft
    /// already holds what the drag left, so nothing is landed. Escape is
    /// `abandon`, which puts back what the draft held at the press, as
    /// every other drag's Escape does.
    pub(crate) fn held(begin: Op, preview: Preview, rest: Op, abandon: Op) -> Self {
        Self {
            begin,
            preview,
            commit: rest,
            cancel: abandon,
        }
    }
}

/// **The four operations of a VALUE drag**, minted from the one slot
/// or variable they all name.
///
/// The caller spells the target once and writes no operation at all,
/// so the begin, the preview and the commit cannot come to name
/// different fields and the cancel cannot be the other drag's.
pub(crate) fn value_gesture(
    name: ValueGestureName,
) -> GestureVocabulary<impl Fn(f64) -> SessionOp> {
    let gesture = GestureName::Value(name.clone());
    GestureVocabulary {
        begin: gesture.begin(),
        commit: gesture.commit(),
        cancel: gesture.cancel(),
        preview: move |value| name.preview(value),
    }
}

/// **Both halves of what one probe row hands [`drag_ops`]**: the four
/// operations a drag emits and the one-shot triple a TYPED value
/// spells.
///
/// A struct rather than a tuple because the two are passed as separate
/// arguments and are the same shape at the call, so a transposition
/// hands the drag arm to the typed parameter with nothing between the
/// mistake and the user — the argument [`GestureVocabulary`] makes
/// about its own four members.
///
/// **Boxed rather than generic.** Both members are closures minted
/// here, so a caller never names their types; spelling them as two
/// type parameters makes this function's return type the widest thing
/// in the module and says nothing a reader wants. One allocation per
/// probe row per frame is not a cost this chrome can measure.
pub(crate) struct ProbeOps<'a> {
    /// What the pointer drives.
    pub(crate) gesture: GestureVocabulary<BoxedPreview<'a>>,
    /// What a typed value spells: a begin, a preview and a commit in
    /// one batch.
    pub(crate) typed: Box<dyn Fn([f64; 3]) -> Vec<SessionOp> + 'a>,
}

/// One preview operation of a probe, minted from the row's three
/// boxes, in the unit they are written in.
type BoxedPreview<'a> = Box<dyn Fn([f64; 3]) -> SessionOp + 'a>;

/// **A FREE-MOVE probe's whole vocabulary**, minted from the one
/// instance every operation in it names: the four a drag emits, and
/// the one-shot triple a TYPED value spells.
///
/// The typed arm is minted here rather than beside the call because it
/// names the same probe — a begin, a preview and a commit in one
/// batch — and a hand-written copy of it is the one place the panel
/// could still name a second instance. Both arms go to [`drag_ops`],
/// which is why they are returned together.
///
/// `frame_of` is the panel's own writing — the three boxes' numbers, in
/// the working notation's length unit, composed into the rigid frame a
/// preview carries — and is
/// the only part of the probe's vocabulary that is not the name's.
pub(crate) fn free_move_gesture<'a>(
    node: RecipeNodeId,
    frame_of: impl Fn([f64; 3]) -> crate::session::ProbeFrame + Copy + 'a,
) -> ProbeOps<'a> {
    let name = FreeMoveName { node };
    let gesture = GestureName::FreeMove(name);
    ProbeOps {
        gesture: GestureVocabulary {
            begin: gesture.begin(),
            commit: gesture.commit(),
            cancel: gesture.cancel(),
            preview: Box::new(move |shown| name.preview(frame_of(shown))),
        },
        typed: Box::new(move |shown| {
            vec![name.begin(), name.preview(frame_of(shown)), name.commit()]
        }),
    }
}

/// **The one mapping from a `DragValue` to session operations**, and
/// the only place in this crate that turns a widget into a gesture.
///
/// G1 ratifies the shape: a continuous gesture emits previews against
/// scratch state and exactly ONE committed edit on release. egui's
/// `DragValue` does not hand that over — it conflates dragging with
/// typing and fires `changed()` every frame of a drag — so the
/// translation is the `drag_started` / `dragged` / `drag_stopped`
/// triple below.
///
/// **It is a function because the same file once had two copies of it
/// and one of them was wrong**: the slot rows mapped the triple and the
/// document-variable row mapped a bare `changed()`, so dragging a
/// variable committed one edit, one undo step and one re-evaluation
/// per frame. Two spellings of a ratified rule is one spelling too
/// many. Any future dragged number in this file calls this; nothing but
/// this comment enforces that, which is the honest state of it.
/// Generalized over the [`GestureVocabulary`] because the free-move
/// probe runs the same gesture over
/// display ops rather than document ops — one mapping, two
/// vocabularies, and the typed-input arm (`changed() && !dragged()`)
/// covered for BOTH, which is the arm a hand-mapped copy of this
/// function silently dropped once already.
///
/// The DRAG half is [`drag_gesture_ops`], which the slot field calls
/// directly: a field that reads its own text decides for itself what
/// was typed, so `changed()` is not what tells it.
///
/// **`widget` is the gesture's hand, which is not always one widget.**
/// Everything below is read off one `Response`, and a gesture written
/// as several boxes hands over the union of theirs ([`vec3_row_ops`]):
/// `dragged()` then means *the pointer is holding this gesture*
/// rather than *this box*, which is the question the typed arm is
/// asking.
pub(crate) fn drag_ops<Value: Copy>(
    widget: &egui::Response,
    value: Value,
    gesture: GestureVocabulary<impl Fn(Value) -> SessionOp>,
    typed: impl Fn(Value) -> Vec<SessionOp>,
    ops: &mut Vec<SessionOp>,
) {
    if drag_gesture_ops(widget, value, gesture, ops) {
        return;
    }
    if widget.changed() && !widget.dragged() {
        // Typed, not dragged: whatever the vocabulary spells a direct
        // value entry as — one edit for a document slot, a one-shot
        // begin/preview/commit for the display probe.
        ops.extend(typed(value));
    }
}

/// The drag half of [`drag_ops`]'s triple: begin on press, preview on
/// every frame the value moves, and on the frame the drag ends either
/// the commit or the cancel. Answers whether the drag ended, i.e.
/// whether this frame's change was a gesture's and belongs to nothing
/// else.
///
/// **A drag has two ends and they mean opposite things.** A pointer
/// release lands the previewed value; Escape abandons it, and the
/// abandoning end is the only one a user has while the button is still
/// down — the cancel doors ([`DocSession::cancel_doors`]) are toolbar
/// controls, so reaching one costs the release that would land the
/// value. `egui` collapses the two into one `drag_stopped`, which is
/// why the cancel is a member of [`GestureVocabulary`] rather than a
/// control beside the field.
///
/// **The key is read, not bound.** Escape is already `egui`'s abort:
/// it clears the drag whatever this crate does, so what this branch
/// decides is which of the two things the toolkit did the chrome
/// reports — not which key means cancel. Read directly rather than
/// inferred from the absence of a pointer release, because a long
/// touch also ends a drag with no release and means something else
/// entirely.
///
/// **Every gesture vocabulary has a cancel**, so
/// [`GestureVocabulary::cancel`] is a `SessionOp` rather than an
/// `Option`: `gesture_table.rs`'s
/// `every_gesture_cancel_has_a_chrome_door` names every [`SessionOp`],
/// and is where a gesture with no cancel reds.
pub(crate) fn drag_gesture_ops<Value, Op>(
    widget: &egui::Response,
    value: Value,
    gesture: GestureVocabulary<impl Fn(Value) -> Op, Op>,
    ops: &mut Vec<Op>,
) -> bool {
    let GestureVocabulary {
        begin,
        preview,
        commit,
        cancel,
    } = gesture;
    if widget.drag_started() {
        ops.push(begin);
    }
    if widget.dragged() && widget.changed() {
        ops.push(preview(value));
    }
    if widget.drag_stopped() {
        let escaped = escape::ends_drag(&widget.ctx);
        ops.push(if escaped { cancel } else { commit });
        return true;
    }
    false
}

/// **The two doors one panel value field has**, as the operations to
/// emit through each.
///
/// [`GestureVocabulary`]'s companion for the half of a field that is
/// not a drag. A slot's number door is `SessionOp::SetSlot` and its
/// text door `SessionOp::SetSlotExpression`; a variable's are
/// `SessionOp::SetVariable` and `SessionOp::SetVariableText`. The SHAPE is
/// the same at both rows, which is why it is a parameter rather than
/// a branch: what differs between the two fields is only which
/// operation each door spells.
pub(crate) struct FieldVocabulary<Number, Text> {
    /// A bare number, already read out of the field's notation and
    /// into the value it authors.
    pub(crate) number: Number,
    /// Everything the field's parser could not read as a number, as
    /// the trimmed text the user left in it.
    pub(crate) text: Text,
}

/// **What one panel value field is SHOWING**, as the row it is drawn
/// for answers it.
///
/// Facts about one field rather than arguments, because they are one
/// answer: what the field is written in decides both the number it
/// displays and how it is dragged, and the dimension decides what
/// a number read out of it becomes.
#[derive(Clone, Debug)]
pub(crate) struct FieldShowing {
    /// The quantity's name, said ahead of its number
    /// ([`crate::props::Equation::head`]); `None` for a field whose row
    /// names it beside.
    pub(crate) name: Option<String>,
    /// The expression driving the value, said between the name and the
    /// value; `None` for a literal and for a draft.
    pub(crate) expression: Option<String>,
    /// The room the row gives the field ([`FieldRoom`]).
    pub(crate) room: FieldRoom,
    /// The notation the field shows and authors in, and its tick.
    pub(crate) writing: crate::forms::FieldWriting,
    /// What the value IS — [`crate::props::SlotValue::of`]'s argument,
    /// so a count field holds a count.
    pub(crate) dimension: Dimension,
    /// The value it is over and the number it holds for it, in
    /// `writing`'s notation — or the unit whose notation cannot name
    /// the value at all ([`crate::props::shown_value`]). `Err` is not a
    /// fault in the document: the value is a number and the unit is a
    /// unit, and the value written in that unit is neither.
    pub(crate) number: Result<props::FieldNumber, UnitDef>,
    /// A text it shows INSTEAD of that number — a driven slot's
    /// reading ([`crate::props::field_text`]), or the refused text a
    /// slot's draft holds. `None` is a field showing its number, which
    /// is every variable row and every literal slot that evaluated.
    pub(crate) text: Option<String>,
    /// **Whether `text` is a text the document has not taken**, standing
    /// in the field it was typed in. Entering it, typed again or as it
    /// stands, is an entry: only the text of a value the document holds
    /// is an echo.
    pub(crate) standing: bool,
    /// **The text a keyboard edit starts from, where the field does
    /// not show it** — a driven slot's source
    /// ([`crate::props::field_source`]). `None` is an edit seeded with
    /// what the field shows, which is egui's own seed.
    pub(crate) source: Option<String>,
    /// **The unit said after the number**, where the field carries its
    /// unit rather than a picker beside it: the symbol of `writing`'s
    /// unit. Not said over a fixed `text`, which spells its own.
    pub(crate) unit: Option<&'static str>,
    /// **Where a drag of the field stops**, the least and the most of
    /// what the value's holder takes; `None` for a value of the
    /// document, which bounds none.
    pub(crate) stops: Option<(f64, f64)>,
}

/// **Whether `button`, which goes with what its press removes, was
/// clicked**: it lets go of the keyboard as it goes, or the next row's
/// button, drawn in its place, would have it, and the next Enter would
/// remove a row nobody aimed at.
pub(crate) fn clicked_away(button: &egui::Response) -> bool {
    let clicked = button.clicked();
    if clicked {
        if button.has_focus() {
            let frame = button.ctx.cumulative_frame_nr();
            (button.ctx).data_mut(|data| data.insert_temp(let_go_id(), frame));
        }
        button.surrender_focus();
    }
    clicked
}

/// Where [`clicked_away`] says on which frame it let go of the keyboard.
fn let_go_id() -> egui::Id {
    egui::Id::new("a button that went let go of the keyboard")
}

/// **The keyboard that a [`clicked_away`] button let go of on this frame,
/// handed to the control called `to`**, which the press leads to and which
/// takes it as it is next drawn ([`take_keyboard`]). A press of the pointer
/// had none to let go of, and hands none on.
pub(crate) fn hand_keyboard(ctx: &egui::Context, to: egui::Id) {
    let frame = ctx.cumulative_frame_nr();
    ctx.data_mut(|data| {
        if data.remove_temp::<u64>(let_go_id()) == Some(frame) {
            data.insert_temp(to, frame);
        }
    });
}

/// **`control`, called `name`, takes the keyboard where it was handed it**
/// ([`hand_keyboard`]) on this frame or the last: the press shows in what is
/// drawn a frame later. `None` is a control that cannot be pressed, and
/// where it still cannot by then, nothing has the keyboard.
pub(crate) fn take_keyboard(ctx: &egui::Context, name: egui::Id, control: Option<egui::Id>) {
    let Some(control) = control else { return };
    let handed = ctx.data_mut(|data| data.remove_temp::<u64>(name));
    if handed.is_some_and(|frame| ctx.cumulative_frame_nr() <= frame + 1) {
        ctx.memory_mut(|memory| memory.request_focus(control));
    }
}

/// **Let go of the focused field's keyboard edit, unwritten** — what a
/// replaced document owes the field typed into over the outgoing one.
///
/// The focus is surrendered and egui's text buffer for the field is
/// removed with it, so the field's next draw neither keeps editing nor
/// parses the buffer at its loss of focus (`egui::DragValue` applies a
/// buffer it finds on the frame focus leaves); every [`OpenEdit`] goes
/// with them.
pub(crate) fn let_go_of_the_focused_edit(ctx: &egui::Context) {
    let focused = ctx.memory(egui::Memory::focused);
    if let Some(id) = focused {
        ctx.memory_mut(|memory| memory.surrender_focus(id));
    }
    ctx.data_mut(|data| {
        if let Some(id) = focused {
            data.remove::<String>(id);
        }
        data.remove_by_type::<OpenEdit>();
    });
    typing::forget(ctx);
}

/// **One open keyboard edit**, remembered under its field's own
/// widget id from the frame the field takes focus to the frame it
/// loses it — and not a frame longer, so nothing accumulates.
///
/// A named type rather than a bare `String`, and that is load-bearing:
/// `egui::Memory`'s store is keyed by id AND type, and `egui` keeps the
/// OPEN edit's buffer under the same id as a `String`
/// (`egui-0.36.1/src/widgets/drag_value.rs`). A `String` written here
/// would not sit beside that buffer — it would BE it.
#[derive(Clone, Default, PartialEq)]
struct OpenEdit {
    /// What the edit opened on: the text the field shows as it first
    /// draws the edit, `None` from [`type_over`] until then. Until the
    /// person types ([`typing::typed_in`]) it is the field's own text even
    /// after the document moved under it; once they have, the same
    /// characters are an act.
    seed: Option<String>,
    /// The buffer as of the last frame, for a field showing fixed text:
    /// an arrow key makes `egui::DragValue` step its number and discard
    /// the buffer (`drag_value.rs`, `change != 0.0`), and a field
    /// showing text is not stepped by a key.
    copy: String,
}

/// **The room a row gives a value field.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FieldRoom {
    /// The room a field over a number has, its literal head ahead of
    /// it ([`NumberField::room`]): a row of several fields that does
    /// not wrap (a point's coordinates).
    Number,
    /// What the row leaves the field, where that is more than
    /// [`Self::Number`]: a row whose field is all it holds besides its
    /// words and picker.
    Left(f32),
    /// **A wrapping line's**: the width left from where the field would
    /// be drawn; where its whole equation does not fit there, the field
    /// starts the next line and has that line's whole width. Only on a
    /// line of its own is its head cut. A profile editor's held step,
    /// whose arguments wrap under its controls (`ui.horizontal_wrapped`).
    Wrapping,
}

/// **What a value field says ahead of its value, in the room it says
/// it in** ([`Self::fit`]).
struct FieldHead {
    /// The head, and whether it cut the expression short to fit.
    head: (String, bool),
    /// The field's room.
    room: f32,
}

impl FieldHead {
    /// **The head over a number**: `<name> =`, or `=` alone where the
    /// row names the field beside it (a Properties row's label), so a
    /// row reads `distance = 0.004` beside `distance = 2 * t = 0.004 m`.
    fn literal(said: &props::Equation<'_>) -> String {
        props::Equation {
            name: said.name,
            expression: None,
            value: String::new(),
        }
        .head()
        .unwrap_or_else(|| props::DRIVEN.to_owned())
    }

    /// The width a field saying `head` then `value` is drawn at: both
    /// texts in the field's font, inside its button padding.
    fn width(ui: &egui::Ui, head: &str, value: &str) -> f32 {
        let font = egui::TextStyle::Button.resolve(ui.style());
        let text = |text: String| {
            ui.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(text, font.clone(), egui::Color32::PLACEHOLDER)
                    .size()
                    .x
            })
        };
        text(format!("{head} ")) + text(value.to_owned()) + 2.0 * ui.spacing().button_padding.x
    }

    /// **The field's [`props::Equation::head`] in `room`**: the whole
    /// head where it and `value` fit, else the expression cut short
    /// ([`props::Equation::head_fitting`]) until they do. Over a number
    /// the head is [`Self::literal`].
    fn fit(ui: &egui::Ui, said: &props::Equation<'_>, value: &str, room: f32) -> Self {
        let (head, shortened) = said.head_fitting(|head| Self::width(ui, head, value) <= room);
        Self {
            head: (head.unwrap_or_else(|| Self::literal(said)), shortened),
            room,
        }
    }
}

/// **The room `kind` gives a field saying `said` over `value`**, and the
/// width it has where nothing bounds it but that room, by which it is
/// placed in its row before it is drawn.
fn field_room(
    ui: &egui::Ui,
    said: &props::Equation<'_>,
    value: &str,
    kind: FieldRoom,
) -> (Option<f32>, f32) {
    let head = said.head().unwrap_or_else(|| FieldHead::literal(said));
    let whole = FieldHead::width(ui, &head, value);
    let number = || NumberField::room(ui, &format!("{} ", FieldHead::literal(said)));
    let room = match kind {
        FieldRoom::Number => number(),
        FieldRoom::Left(left) => number().max(left),
        FieldRoom::Wrapping => return (None, whole),
    };
    (Some(room), whole.min(room))
}

/// What is left of `ui`'s line, on screen.
fn rest_of_the_line(ui: &egui::Ui) -> f32 {
    let shown = ui.clip_rect().right() - ui.cursor().min.x;
    ui.available_size_before_wrap().x.min(shown)
}

/// The key a slot's value field is drawn under ([`value_field_ops`]).
pub(crate) fn slot_field_key(node: RecipeNodeId, slot: pncad::document::SlotId) -> egui::Id {
    egui::Id::new(("slot value field", node, slot))
}

/// **A panel value field: one number, two doors and a gesture** — the
/// whole of what `pane::properties`' slot row and variable row draw,
/// spelled once.
///
/// `writing` is how the field is written (`crate::forms::FieldWriting`
/// — the notation it shows and authors in, and how it is dragged),
/// `showing` is the number it holds IN that notation, `fixed` is a
/// text it shows instead of a number, and `source` is the text a
/// keyboard edit opens on where that is not what the field shows (a
/// driven slot's expression, [`OpenEdit::seed`]). `dimension` is what turns
/// a typed number into the value the vocabulary's number door carries,
/// and a typed number it refuses goes to the text door, which refuses
/// it in the dimension's words and so keeps it in the field.
///
/// # Text the field itself produced is not an edit
///
/// An `egui::DragValue` seeds its keyboard edit with the text it last
/// rendered and writes the parse back when focus leaves, so clicking
/// into a field and clicking away again hands the chrome's own render
/// straight back at it — a value nobody typed, committed as an edit
/// and charged an undo step.
///
/// **The echo is identifiable as text, exactly**, which is why this
/// is where the rule lives. The formatter below is the one that
/// produced what the keyboard edit was seeded with, so the text it
/// returned is kept and the parser compares against it
/// ([`crate::props::echoed`]): text equal to the field's own render is
/// the field talking to itself and emits nothing, and text that
/// differs is the user's and takes its door. No tolerance, no second
/// opinion about what a number means, and the same rule for a field
/// showing a number and a field showing an expression. A field whose
/// edit was seeded with a source it does not show produced that source
/// too. And until the user types, what the edit opened on is the
/// field's own even after the document has moved under it — the render
/// and the source compared at the parse are the NEW ones, and an
/// untouched buffer written back would revert a change nobody undid
/// ([`OpenEdit`]).
///
/// **Whether the edit CHANGES anything is not this question.** A user
/// who re-types a number the document already holds has still typed
/// it, and what the document does with an edit that writes what
/// stands is the document's answer, at the door that applies it.
///
/// # One keyboard edit is one operation, and Escape is none
///
/// `egui` parses the text it buffered on TWO consecutive frames — once
/// where the text box reports `lost_focus`, and again at the top of
/// the next frame, where `Memory::lost_focus` is still true and the
/// buffered text is removed and parsed a second time
/// (`egui-0.36.1/src/widgets/drag_value.rs`). The second parse skips
/// Escape only on the frame Escape was pressed, so an edit Escape
/// abandoned is parsed — and would be committed — one frame later.
///
/// So a parse is an edit only while the field has an [`OpenEdit`], and
/// the edit is forgotten on the frame focus leaves, after that frame's
/// parse: a text handed over once is not handed over again, and an
/// edit abandoned with Escape (which that frame does not parse) hands
/// over nothing. A new focus opens a new edit, so the same characters
/// typed again are a second act.
///
/// **The id comes off the `Response`, never re-derived.** A
/// `DragValue`'s id is `ui.next_auto_id()` read before the widget is
/// added, so a caller that re-derived it inside the parser closure
/// would be betting that the widget consumes exactly one auto-id —
/// an implementation detail the toolkit does not promise. The
/// `Response` carries the id it actually used.
///
/// **`crate::session::DocSession::writes_nothing` is a DIFFERENT
/// rule and stays where it is.** This one answers *did the widget
/// hand one text over twice*; that one answers *does this edit write
/// what the document already holds*, which is what a person re-typing
/// `50 mm` over a variable declared `50 mm` reaches. A reader who
/// collapses them re-opens both.
///
/// # A field is not drawn for a value its notation cannot name
///
/// `showing.number` is a conversion ([`crate::props::shown_value`]),
/// and a notation is a change of exponent that can leave the type: a
/// length above `f64::MAX * MILLI` has no millimetre value at all. A
/// `DragValue` cannot spell that — it is handed the `f64` it holds,
/// with no unit in scope — so where the conversion has no answer and
/// the field would be showing its own number, the row draws
/// [`crate::props::no_reading`] and no field. A field showing FIXED
/// TEXT is not showing its number and keeps its text door, which is
/// how a driven slot and a slot mid-expression stay editable.
///
/// `key` names what the field edits ([`slot_field_key`]); the field is
/// drawn under an id of its own from it. `None` is a field whose row is
/// already drawn under one (a variable's, `row_scope`).
///
/// Answers the field drawn, for a row that brings it into view and
/// focuses it; `None` where none was.
pub(crate) fn value_field_ops<Op>(
    ui: &mut egui::Ui,
    key: Option<egui::Id>,
    showing: FieldShowing,
    gesture: GestureVocabulary<impl Fn(f64) -> Op, Op>,
    doors: FieldVocabulary<impl Fn(props::SlotValue) -> Op, impl Fn(String) -> Op>,
    ops: &mut Vec<Op>,
) -> Option<egui::Response> {
    let FieldShowing {
        name,
        expression,
        room: kind,
        writing,
        dimension,
        number,
        text: fixed,
        standing,
        source,
        unit,
        stops,
    } = showing;
    // The number as the field spells it: its formatter's text, and its
    // unit after it where the field carries one.
    let spelled = |text: String| match unit {
        Some(unit) => format!("{text} {unit}"),
        None => text,
    };
    let (over, mut number) = match number {
        Ok(over) => (over, over.shown()),
        // No number for the field to hold, so no field is built. It
        // makes no difference whether the field would have SHOWN that
        // number or a fixed text over it: an `egui::DragValue` is
        // handed an `f64` whichever it renders, a drag carries that
        // `f64` through the gesture's doors, and the plausible
        // stand-in — `0.0` — is a small literal landing over an
        // expression nobody typed.
        Err(unit) => {
            let said = props::Equation {
                name: name.as_deref(),
                expression: expression.as_deref(),
                value: props::no_reading(unit),
            };
            let (room, whole) = field_room(ui, &said, &said.value, kind);
            place(ui, whole);
            let room = room.unwrap_or_else(|| rest_of_the_line(ui));
            let (head, shortened) = FieldHead::fit(ui, &said, &said.value, room).head;
            let response = ui.weak(format!("{head} {}", said.value));
            if shortened {
                response.on_hover_text(said.to_string());
            }
            return None;
        }
    };
    // The text this frame's field rendered, taken from the formatter
    // that rendered it rather than re-derived: `egui` chooses the
    // decimal range from the drag speed and the display scaling, so a
    // second call here could disagree with the one the field used.
    let rendered = core::cell::RefCell::new(String::new());
    // The parser runs inside `ui.add`, so what it read comes back out
    // through a cell rather than a return value — the text as well as
    // its reading, because the text is what the two-frame hand-over
    // below is recognised by.
    let typed: core::cell::RefCell<Option<(String, props::FieldEdit)>> =
        core::cell::RefCell::new(None);
    // Read before the widget consumes them ([`OpenEdit::copy`]).
    let arrowed = fixed.is_some()
        && ui.input(|input| {
            input.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Key {
                        key: egui::Key::ArrowUp | egui::Key::ArrowDown,
                        pressed: true,
                        ..
                    }
                )
            })
        });
    let said = props::Equation {
        name: name.as_deref(),
        expression: expression.as_deref(),
        value: fixed.clone().unwrap_or_default(),
    };
    // What the field will draw in the value's place: its fixed text,
    // or its number as the formatter spells it.
    let value = fixed.clone().unwrap_or_else(|| spelled(over.text(number)));
    let (room, whole) = field_room(ui, &said, &value, kind);
    // Its seat in the row is taken here: the field itself is drawn in a
    // region of its own, where it is first on its line.
    let at = ui.next_auto_id().with("value seat");
    let seat = Seat::take(ui, at, whole);
    let room = room.unwrap_or_else(|| rest_of_the_line(ui));
    let FieldHead {
        head: (head, shortened),
        room,
    } = FieldHead::fit(ui, &said, &value, room);
    let mut field = number_field(&mut number, writing, over)
        .in_room(room)
        .prefix(format!("{head} "));
    if let Some(stops) = stops {
        field = field.stopping_at(stops);
    }
    if said.expression.is_some() {
        field = field.said(said.to_string(), shortened);
    }
    // Under its own id, from `key` rather than from where it falls in
    // the row: a line above that comes or goes moves every counted id
    // below it, and a drag in flight on a field whose id moved is never
    // told it ended. A caller with no key has keyed the row already.
    let field = field.update_while_editing(false);
    let scope = key.map_or_else(egui::UiBuilder::new, |key| egui::UiBuilder::new().id(key));
    let widget = ui
        .scope_builder(scope, |ui| {
            ui.add(
                field
                    // `number_field`'s own formatter, plus the two things this
                    // field needs from it: the fixed text a row shows instead
                    // of its number, and a copy of whatever it returned.
                    //
                    // These two REPLACE the constructor's pair rather than
                    // wrapping it — `egui`'s builders overwrite an `Option` —
                    // so the echo veto below is the one that runs here and
                    // the constructor's is inert. Deleting either of these
                    // leaves this field on `egui`'s default parser, not on
                    // `number_field`'s.
                    .custom_formatter(|value, _| {
                        let text = fixed.clone().unwrap_or_else(|| spelled(over.text(value)));
                        rendered.replace(text.clone());
                        text
                    })
                    .custom_parser(|text| {
                        let edit = props::field_edit(text);
                        let number = match edit {
                            props::FieldEdit::Number(number) => Some(number),
                            // Rejected as a number, which routes it to the
                            // text door and leaves the field where it was
                            // until the document answers.
                            _ => None,
                        };
                        typed.replace(Some((text.to_owned(), edit)));
                        number
                    }),
            )
        })
        .inner;
    Seat::keep(ui, at, seat, &widget);
    // The drag half only. A typed value is dispatched below, by the
    // match that knows which door the text takes — [`drag_ops`]'s
    // typed arm would emit the number door's operation before that
    // match ran and for every text the widget marked changed,
    // including the echo this field is built to swallow.
    let value = Scrubbing::stands_for(ui.ctx(), widget.id, over, number);
    drag_gesture_ops(&widget, value, gesture, ops);
    let id = widget.id;
    // Every edit opens one way ([`type_over`]), whether the person's
    // click or key gave the focus this frame or the chrome did before
    // it. A field focused this frame has read none of its keys.
    let reads_keys = widget.has_focus() && !widget.gained_focus();
    if widget.gained_focus() {
        type_over(ui.ctx(), id);
    }
    let mut open = ui
        .data(|data| data.get_temp::<OpenEdit>(id))
        .or_else(|| widget.has_focus().then(OpenEdit::default));
    if let Some(edit) = open.as_ref()
        && arrowed
        && reads_keys
        && edit.seed.is_some()
    {
        let copy = edit.copy.clone();
        ui.data_mut(|data| data.insert_temp(id, copy));
    }
    let typed_in = typing::typed_in(ui.ctx(), id);
    if let Some(edit) = open
        .as_mut()
        .filter(|edit| widget.has_focus() && edit.seed.is_none())
    {
        let seed = source.clone().unwrap_or_else(|| rendered.borrow().clone());
        // The widget seeds the edit with its render, which a driven
        // field's expression is not; what was typed already stands.
        if !typed_in {
            ui.data_mut(|data| data.insert_temp(id, seed.clone()));
            select_all(ui.ctx(), id);
        }
        edit.seed = Some(seed);
    }
    if let Some(edit) = open.as_mut()
        && let Some(buffer) = ui.data(|data| data.get_temp::<String>(id))
    {
        edit.copy = buffer;
    }
    // Text the field itself produced: this frame's render, the source
    // a driven slot's edit opens on, and — until the user types — what
    // the edit opened on. Text standing refused is nobody's render once
    // it is typed or entered: a blur over it alone enters nothing.
    let entered = standing && ui.input(|input| input.key_pressed(egui::Key::Enter));
    let own = |text: &str, edit: &OpenEdit| {
        if standing && (typed_in || entered) {
            return false;
        }
        props::echoed(text, &rendered.borrow())
            || source
                .as_deref()
                .is_some_and(|source| props::echoed(text, source))
            || (!typed_in
                && edit
                    .seed
                    .as_deref()
                    .is_some_and(|seed| props::echoed(text, seed)))
    };
    let handed = match (typed.into_inner(), &open) {
        (Some((text, edit)), Some(open)) if !own(&text, open) => Some((text, edit)),
        _ => None,
    };
    if widget.has_focus() {
        if let Some(open) = open {
            // The field alone counts any text of an edit whose value
            // does not follow it.
            if own(&open.copy, &open) {
                ui.data_mut(|data| data.remove::<Untaken>(untaken_slot()));
            }
            ui.data_mut(|data| data.insert_temp(id, open));
        }
    } else {
        ui.data_mut(|data| data.remove::<OpenEdit>(id));
    }
    match handed {
        // A number the dimension cannot carry has no value for the
        // number door, so it goes as the text it is: the text door
        // refuses it in the same words ([`props::number_fault`]), and
        // its refusal is what keeps the text in the field.
        Some((text, props::FieldEdit::Number(written))) => {
            ops.push(
                match props::SlotValue::of(dimension, over.canonical_of(written)) {
                    Ok(value) if props::number_fault(dimension, &text).is_none() => {
                        (doors.number)(value)
                    }
                    Ok(_) | Err(_) => (doors.text)(text.trim().to_owned()),
                },
            );
        }
        Some((_, props::FieldEdit::Expression(text))) => ops.push((doors.text)(text)),
        // An emptied field is not an edit: there is no value it could
        // mean, and blanking a field is not a way to delete anything
        // in this vocabulary.
        Some((_, props::FieldEdit::Empty)) | None => {}
    }
    Some(widget)
}

/// **A value field's keyboard edit opened, all of it selected, so what is
/// typed replaces it**: the one way an edit opens, by the person's click
/// or key ([`value_field_ops`], as the field takes focus) or by the
/// chrome, which gives `field` the keyboard here once it is drawn.
/// `field` is a value field's alone: the [`OpenEdit`] left under its id is
/// taken up as [`value_field_ops`] draws it, and by nothing else.
///
/// What the edit opened on is the field's to say, and it is recorded as
/// the field next draws ([`OpenEdit::seed`]); a key that arrives with
/// that drawing is typed over it.
pub(crate) fn type_over(ctx: &egui::Context, field: egui::Id) {
    ctx.memory_mut(|memory| memory.request_focus(field));
    ctx.data_mut(|data| data.insert_temp(field, OpenEdit::default()));
    select_all(ctx, field);
}

/// **The widget under `at`**, as the last frame drew the window: the
/// smallest one there, in the layer that a press there reaches.
pub(crate) fn under(ctx: &egui::Context, at: egui::Pos2) -> Option<egui::WidgetRect> {
    let layer = ctx.layer_id_at(at)?;
    ctx.viewport(|viewport| {
        // The pass that painted the last frame: egui swaps the two as
        // one ends, so `this_pass` holds the one before it.
        let widgets = viewport.prev_pass.widgets.get_layer(layer);
        let mut smallest: Option<egui::WidgetRect> = None;
        for widget in widgets.filter(|widget| widget.interact_rect.contains(at)) {
            if smallest.is_none_or(|held| widget.rect.area() <= held.rect.area()) {
                smallest = Some(*widget);
            }
        }
        smallest
    })
}

/// **When the frame `input` begins**, asked between it and the last.
pub(crate) fn begins_at(ctx: &egui::Context, input: &egui::RawInput) -> f64 {
    input
        .time
        .unwrap_or_else(|| ctx.input(|last| last.time) + f64::from(input.predicted_dt))
}

/// The whole text of the edit `field` selected: `egui::DragValue`'s own
/// `select_all_text`, over the public `egui::TextEdit` state, since the
/// widget selects only on the frame focus arrives, and only the length
/// of its own render.
fn select_all(ctx: &egui::Context, field: egui::Id) {
    let mut state = egui::TextEdit::load_state(ctx, field).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::default(),
            // The edit clamps it to its text.
            egui::text::CCursor::new(usize::MAX),
        )));
    state.store(ctx, field);
}

/// **Three boxes, ONE gesture**: a row of draggable components over a
/// single value, mapped through [`drag_ops`] exactly once.
///
/// The free-move probe is this shape — three millimetre fields over
/// one instance's frame, all three driving the one probe that instance
/// has. Spelling the triple once per box is what makes the second box
/// a SECOND gesture, and the boxes are reachable one at a time only by
/// the pointer: a `DragValue` enters keyboard-edit mode the frame it
/// takes focus, so Tab and an arrow key change a component while the
/// pointer holds another. Mapped per box, that frame emits a whole
/// begin/preview/commit through the typed arm — a begin the open probe
/// refuses and a commit that lands and CLOSES the probe the pointer is
/// still holding, which is a refusal describing a state its own batch
/// destroyed. Mapped once, the same frame is what it is: another hand
/// on the open gesture, one preview, nothing ended.
///
/// So the union is the point. `egui::Response`'s `|` is its own
/// summary of a row (`Response::union`), and under it `drag_started`,
/// `dragged`, `drag_stopped` and `changed` answer for the ROW: the
/// pointer opens the gesture from whichever box it pressed, every
/// component that moves previews into it, and the drag ends once.
///
/// **The previewed value is composed AFTER all three are drawn**, so a
/// component changed this frame is in the value this frame previews —
/// the caller's `gesture.preview` and `typed` take the whole `[f64; 3]`
/// rather than one box's number.
///
/// `over` is the value each box is over in `writing`'s unit
/// ([`props::FieldNumber`]), and `components` the number each box holds,
/// which starts as each one's [`props::FieldNumber::shown`].
///
/// It does not draw the label: the probe names its row above it, in a
/// sentence that carries the unit.
pub(crate) fn vec3_row_ops(
    ui: &mut egui::Ui,
    writing: FieldWriting,
    (components, over): (&mut [f64; 3], [props::FieldNumber; 3]),
    gesture: GestureVocabulary<impl Fn([f64; 3]) -> SessionOp>,
    typed: impl Fn([f64; 3]) -> Vec<SessionOp>,
    ops: &mut Vec<SessionOp>,
) {
    let [x, y, z] = components;
    let [ox, oy, oz] = over;
    let row = ui.add(number_field(x, writing, ox))
        | ui.add(number_field(y, writing, oy))
        | ui.add(number_field(z, writing, oz));
    drag_ops(&row, *components, gesture, typed, ops);
}

/// **One dimensioned field of a creation form**, with the quantity's
/// NAME written into the field itself (none where `name` is empty).
///
/// The draft behind it is CANONICAL (metres, radians) and the field
/// is what that value looks like written as `writing` says — the
/// property panel's own rule ([`FieldWriting`], the text door's one
/// multiply), applied to the forms so a number typed into a form and
/// the same number typed into a panel field mean the same thing, at
/// the same tick.
///
/// Held canonical rather than as-typed for the reason the panel holds
/// it that way: switching the unit is a change of NOTATION, and a
/// draft that stored what was typed would silently become a different
/// length when the picker moved.
///
/// A prefix rather than a `Label` beside it, and that is the point: a
/// path step's row is a horizontal strip of controls, and the labels
/// that used to sit between them belonged to whichever field a reader
/// guessed. `arc_fillet` is the case that made it matter — an arc
/// radius and a fillet radius, both written `r`, both in the same row,
/// with nothing saying which was which. A prefix cannot drift away
/// from its field.
///
/// The name is the QUANTITY, never the unit: the picker beside the
/// form says the unit, and a second statement of it here would be
/// free to disagree ([`length_picker`]'s own rule).
///
/// # A field is not drawn for a value its notation cannot name
///
/// The number this draws is a CONVERSION — `canonical / factor` — and
/// a notation is a change of exponent that can leave the type: a
/// length above `f64::MAX * MILLI` has no millimetre value at all
/// ([`crate::props::written`]). Forming it anyway puts `inf` in a
/// `DragValue`, and that text is what an edit would start from.
///
/// So the refusal is asked AT the conversion
/// ([`crate::props::shown_value`]) and the row draws
/// [`crate::props::no_reading`] where the field would be. A disabled
/// field is not the alternative it sounds like: a `DragValue` is
/// handed the `f64` it holds and the only `f64` here is the `inf`
/// this door exists to keep off the screen, so a greyed field would
/// show exactly the wrong number it is greyed for. The marker names
/// the unit because the unit is half of what failed and the picker
/// beside the form is the repair.
///
/// Answers the field drawn — `None` where the marker stands in its
/// place — whose `changed()` is whether the person edited the value
/// this frame, the widget's own word.
pub(crate) fn named_field(
    ui: &mut egui::Ui,
    name: &str,
    writing: FieldWriting,
    canonical: &mut f64,
) -> Option<egui::Response> {
    // A draft that is itself not finite is the same non-number in every
    // notation, so it is shown as it is and stays a field to type over.
    let shown = if canonical.is_finite() {
        props::shown_value(writing.unit, *canonical)
    } else {
        Ok(props::FieldNumber::bare(*canonical))
    };
    let (over, mut written) = match shown {
        Ok(over) => (over, over.shown()),
        Err(unit) => {
            let marker = props::no_reading(unit);
            ui.weak(if name.is_empty() {
                marker
            } else {
                format!("{name} {marker}")
            });
            return None;
        }
    };
    let mut field = number_field(&mut written, writing, over);
    if !name.is_empty() {
        field = field.prefix(format!("{name} "));
    }
    let response = ui.add(field);
    // Written back only on a real edit: an untouched field would
    // otherwise round-trip its value through a divide and a multiply
    // every frame, which is a drift nobody asked for.
    if response.changed() {
        *canonical = Scrubbing::stands_for(ui.ctx(), response.id, over, written);
    }
    Some(response)
}

/// The names a text may say, each at the dimension it is read at.
type Names = std::collections::BTreeMap<pncad::document::VarName, Dimension>;

/// **What a form's counts are read and kept by**: the names a text may
/// say, as the document has them, and the texts the counts refused.
pub(crate) struct CountDoor<'a> {
    pub(crate) scope: &'a dyn Fn() -> Names,
    pub(crate) held: &'a mut Refused<CountOf>,
}

impl<'a> CountDoor<'a> {
    /// The door where no name is read.
    pub(crate) fn nameless(held: &'a mut Refused<CountOf>) -> Self {
        Self {
            scope: &Names::new,
            held,
        }
    }
}

/// **`text` as the count a form holds**, from `least` to `most`: read as
/// a document's count is ([`crate::session::parse_text`], and the slot's
/// own rule), so a sum of whole numbers is its value. A form holds the
/// number alone, so a text that reads a variable is refused, where a
/// document's count takes it.
///
/// # Errors
///
/// What the field says under the text.
fn typed_count(
    scope: &dyn Fn() -> Names,
    text: &str,
    (least, most): (f64, f64),
) -> Result<f64, String> {
    use crate::session::Refusal;
    use pncad::document::{EvalError, SlotId, VarEnv, eval_count, slot_admits};
    const PUTS_BACK: &str = "Escape puts back the value held";
    let words = |refusal| crate::pane::properties::standing_words(&refusal, Dimension::Count);
    if let Some(fault) = props::number_fault(Dimension::Count, text) {
        return Err(words(Refusal::Dimension(fault)));
    }
    let formula =
        crate::session::parse_in(&scope(), text).map_err(|refused| words(refused.into()))?;
    // Any slot that is a count answers alike, and its words name none.
    slot_admits(SlotId::VDegree, sketch::ReadAs::default(), &formula)
        .map_err(|error| words(Refusal::Edit(Box::new(error))))?;
    let count = if formula.is_zero() {
        0
    } else {
        eval_count(&formula, &VarEnv::<f64>::default()).map_err(|error| match error {
            EvalError::UnresolvedVar { .. } => {
                format!("a count here is a number, and that reads a variable. {PUTS_BACK}")
            }
            error => format!("{error}. {PUTS_BACK}"),
        })?
    };
    let count = props::SlotValue::Count(count).as_f64();
    if (least..=most).contains(&count) {
        return Ok(count);
    }
    let least = number_text(least);
    let takes = if most == i64::MAX as f64 {
        format!("{least} or more")
    } else {
        format!("{least} to {}", number_text(most))
    };
    Err(format!("a count here is {takes}. {PUTS_BACK}"))
}

/// **A whole-number field of a form** — an index, an instance, a
/// subdivision count — over `value`, which the form holds: the value
/// field every other value has ([`value_field_ops`]), taking what
/// [`typed_count`] takes. `of` is what is counted; `key` names the field
/// across frames.
///
/// Text it does not take stands in the field ([`CountDoor::held`]) until
/// the field takes a value or Escape puts back the one held. A drag stops
/// at the ends of `range`. A `value` outside it is shown as it is: the
/// range is what a person enters here, and drawing a field writes
/// nothing.
///
/// Answers what is said under the field's row of the text standing in it
/// ([`count_note`]).
#[must_use = "why the text stands is said under the field's row"]
pub(crate) fn count_field<Num: Held>(
    ui: &mut egui::Ui,
    door: CountDoor<'_>,
    (key, of): (egui::Id, &CountOf),
    name: Option<&str>,
    value: &mut Num,
    range: core::ops::RangeInclusive<Num>,
) -> Option<CountNote> {
    let CountDoor { scope, held } = door;
    let ends = (range.start().to_f64(), range.end().to_f64());
    let refused = held.text(of).map(str::to_owned);
    let writing = FieldWriting::of(Dimension::Count, None, props::Notation::CANONICAL);
    let showing = FieldShowing {
        name: name.map(str::to_owned),
        expression: None,
        room: FieldRoom::Wrapping,
        writing,
        dimension: Dimension::Count,
        number: Ok(props::FieldNumber::bare(value.to_f64())),
        standing: refused.is_some(),
        text: refused,
        source: None,
        unit: None,
        stops: Some(ends),
    };
    let mut acts = Vec::new();
    let field = value_field_ops(
        ui,
        Some(key),
        showing,
        GestureVocabulary::held(
            CountAct::Press,
            CountAct::Drag,
            CountAct::Rest,
            CountAct::Abandon,
        ),
        FieldVocabulary {
            number: |number: props::SlotValue| CountAct::Text(number_text(number.as_f64())),
            text: CountAct::Text,
        },
        &mut acts,
    );
    let at_press = key.with("held at press");
    for act in acts {
        match act {
            CountAct::Press => {
                ui.data_mut(|data| data.insert_temp(at_press, value.to_f64()));
            }
            CountAct::Drag(number) => {
                *value = Num::holding(number);
                held.settle(of);
            }
            CountAct::Rest => ui.data_mut(|data| data.remove::<f64>(at_press)),
            CountAct::Abandon => {
                if let Some(pressed) = ui.data_mut(|data| data.remove_temp::<f64>(at_press)) {
                    *value = Num::holding(pressed);
                }
            }
            CountAct::Text(text) => match typed_count(scope, &text, ends) {
                Ok(number) => {
                    *value = Num::holding(number);
                    held.settle(of);
                }
                Err(_) => held.refuse(of.clone(), text),
            },
        }
    }
    if held.text(of).is_some()
        && escape::take_for_refused_text(ui.ctx(), field.map(|field| field.id))
    {
        held.settle(of);
    }
    held.text(of)
        .map(|text| CountNote(typed_count(scope, text, ends).err()))
}

/// **Why a count's field holds the text standing in it**, `None` once it
/// would take it.
#[derive(Clone, Debug)]
pub(crate) struct CountNote(Option<String>);

/// `note`, drawn where text stands, by the rule of every value's
/// ([`crate::pane::properties::standing_note`]).
pub(crate) fn count_note(ui: &mut egui::Ui, theme: &Theme, note: Option<CountNote>) {
    if let Some(CountNote(refused)) = note {
        crate::pane::properties::standing_note(ui, theme, refused);
    }
}

/// **A form's row over a count**: `label`, the count's field
/// ([`count_field`]), what `after` draws beside it, handed the text
/// standing in the field and the count held, and under the row why the
/// text stands.
pub(crate) fn count_row<Num: Held, R>(
    ui: &mut egui::Ui,
    theme: &Theme,
    door: CountDoor<'_>,
    of: &CountOf,
    label: impl Into<egui::WidgetText>,
    (value, range): (&mut Num, core::ops::RangeInclusive<Num>),
    after: impl FnOnce(&mut egui::Ui, Option<&str>, Num) -> R,
) -> R {
    let key = egui::Id::new(("a form's count", format!("{of:?}")));
    let (note, drawn) = row(ui, |ui| {
        ui.label(label);
        let CountDoor { scope, held } = door;
        let door = CountDoor {
            scope,
            held: &mut *held,
        };
        let note = count_field(ui, door, (key, of), None, value, range);
        (note, after(ui, held.text(of), *value))
    })
    .inner;
    crate::pane::hold::block(ui, ("refused", key), |ui| count_note(ui, theme, note));
    drawn
}

/// What one gesture or keyboard edit of a [`count_field`] does.
enum CountAct {
    /// A drag's press.
    Press,
    /// A drag: the count moves to this number.
    Drag(f64),
    /// A drag's release: the form already holds what it left.
    Rest,
    /// A drag's Escape: the form gets back what it held at the press.
    Abandon,
    /// Text typed, a number's included.
    Text(String),
}

/// **What a step row's fields draw for each argument** — the seam
/// between the step list, which knows WHICH argument each number is
/// (its row and its [`StepArg`], the role the document's slot walk
/// gives it), and the editor the list is drawn for, which knows what
/// that argument is: the field over the argument as the draft holds it
/// (`pane::profile`'s `HeldArgs`), or, for a row made this frame, a
/// number in the editor's notation ([`WrittenIn`]).
pub(crate) trait ArgDoors {
    /// The units a number placed in a row is round in.
    fn notation(&self) -> props::Notation;
    /// The units that a row added after the last is placed and written in.
    fn next_notation(&self) -> props::Notation {
        self.notation()
    }
    /// Argument `arg` of row `row`, named `name` in its field, its
    /// number `value` held canonical. Answers the field's id, where a
    /// field was drawn (a marker can stand in its place).
    fn field(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        arg: StepArg,
        name: &str,
        value: &mut f64,
    ) -> Option<egui::Id>;
    /// The count `value` of row `row`, named `name` in its field: the
    /// step's shape, which no slot addresses, so it has no argument.
    fn count(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        name: &str,
        value: &mut usize,
        range: core::ops::RangeInclusive<usize>,
    );
    /// The doors of row `row`'s arguments, in the menu its handle
    /// opens: answers whether it drew any. The unit a field is written
    /// in is one of them: the row itself has no unit picker.
    fn doors(&mut self, _ui: &mut egui::Ui, _row: usize) -> bool {
        false
    }
    /// What the steps are read as: a path takes no step that closes it
    /// ([`closes_a_path`]).
    fn read_as(&self) -> sketch::ReadAs {
        sketch::ReadAs::Loops
    }
    /// **The arguments of row `row` that an expression drives.** A
    /// choice whose step would not have one is greyed
    /// ([`drops_driven`]). None where no row is held to a document.
    fn driven(&self, _row: usize) -> Vec<StepArg> {
        Vec::new()
    }
    /// Whether row `row` holds a slot with doors where it drew no field
    /// to say so: a step shown as written, its values a committed
    /// step's slots. No default: an adapter that forgot it would hide
    /// those doors without a word.
    fn written_doors(&self, row: usize) -> bool;
    /// What row `row`'s arguments say under the row once it is drawn:
    /// a door opened from its menu, and its notes.
    fn under(&mut self, ui: &mut egui::Ui, row: usize);
}

/// **Why a path does not take what closes a loop**, where `read` is one:
/// what a verb or an end that closes is greyed with.
pub(crate) fn closes_a_path(read: sketch::ReadAs) -> Option<String> {
    match read {
        sketch::ReadAs::Loops => None,
        sketch::ReadAs::Path => Some("a path ends open, and this closes it".to_owned()),
    }
}

/// **Why a step's change from the arguments `was` to `now` is refused**,
/// where it is: one of `driven` would go, and the expression driving it
/// with it. `choice` is what the change was picked as.
pub(crate) fn drops_driven(
    driven: &[StepArg],
    was: &[StepArg],
    now: &[StepArg],
    choice: &str,
) -> Option<String> {
    let lost: Vec<&str> = (driven.iter())
        .filter(|arg| was.contains(arg) && !now.contains(arg))
        .map(|arg| arg.label())
        .collect();
    (!lost.is_empty()).then(|| {
        format!(
            "{choice} has no {}, which an expression drives here: write a number over the \
             expression first",
            lost.join(" and no ")
        )
    })
}

/// **A door's text field, which takes the keyboard when the click that
/// opened it asked** ([`open_door`]): that click is the one that asked
/// to type. A field drawn again — after a pick elsewhere, or opened by
/// anything but a click — leaves the keyboard where the person put it.
/// `id` names the field across frames.
pub(crate) fn door_field(
    ui: &mut egui::Ui,
    edit: egui::TextEdit<'_>,
    id: egui::Id,
) -> egui::Response {
    let asked = ui
        .ctx()
        .data_mut(|data| data.remove_temp::<()>(id.with(DOOR_OPENED)))
        .is_some();
    let field = ui.add(edit.id(id));
    if asked {
        field.request_focus();
    }
    field
}

/// How wide an [`arrow_menu`]'s button is under `label`.
pub(crate) fn arrow_menu_width(ui: &egui::Ui, label: &str) -> f32 {
    let gap = if label.is_empty() {
        0.0
    } else {
        ui.spacing().icon_spacing
    };
    button_width(ui, label) + gap + ui.spacing().icon_width
}

/// **A menu's button marked by the arrow the pickers carry**
/// (`egui::ComboBox`'s own, drawn and not typed), after `label`, which
/// may be empty; `said` is what a screen reader calls a button with no
/// label.
pub(crate) fn arrow_menu(
    ui: &mut egui::Ui,
    label: &str,
    said: &str,
    contents: impl FnOnce(&mut egui::Ui),
) {
    let side = ui.spacing().icon_width;
    let arrow = egui::Atom::custom(egui::Id::new("menu arrow"), egui::Vec2::splat(side));
    let button = if label.is_empty() {
        menu(ui, arrow, contents)
    } else {
        menu(ui, (label, arrow), contents)
    }
    .response;
    if label.is_empty() {
        button.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), said)
        });
    }
    let centre = egui::pos2(
        button.rect.right() - ui.spacing().button_padding.x - side / 2.0,
        button.rect.center().y,
    );
    let head = egui::Rect::from_center_size(centre, egui::vec2(side * 0.7, side * 0.45));
    ui.painter().add(egui::Shape::convex_polygon(
        vec![head.left_top(), head.right_top(), head.center_bottom()],
        ui.style().interact(&button).fg_stroke.color,
        egui::Stroke::NONE,
    ));
}

/// **Whether Enter was pressed in the one-line text `field`**, which
/// leaves it: the press that makes what a one-field form makes.
pub(crate) fn entered(ui: &egui::Ui, field: &egui::Response) -> bool {
    field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

/// **The click that opens the door field `id`**: its next drawing
/// takes the keyboard ([`door_field`]).
pub(crate) fn open_door(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|data| data.insert_temp(id.with(DOOR_OPENED), ()));
}

/// Where a click left word that a door field is to take the keyboard.
const DOOR_OPENED: &str = "door_opened";

/// **Plain numbers in one notation**: the profile editor's arguments
/// where a field is no committed slot yet. Each field is written as
/// its role's dimension is in that notation ([`FieldWriting`]), and
/// the editor's notation row says the units ([`length_picker`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct WrittenIn(pub(crate) props::Notation);

impl ArgDoors for WrittenIn {
    fn notation(&self) -> props::Notation {
        self.0
    }

    fn field(
        &mut self,
        ui: &mut egui::Ui,
        _: usize,
        arg: StepArg,
        name: &str,
        value: &mut f64,
    ) -> Option<egui::Id> {
        named_field(
            ui,
            name,
            FieldWriting::of(arg.dimension(), None, self.0),
            value,
        )
        .map(|field| field.id)
    }

    /// A row made this frame keeps no refused text: the draft that will
    /// hold it draws its field from the next.
    fn count(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        name: &str,
        value: &mut usize,
        range: core::ops::RangeInclusive<usize>,
    ) {
        let mut kept = Refused::default();
        let door = CountDoor::nameless(&mut kept);
        let key = ui.id().with(("count", row));
        let _kept = count_field(
            ui,
            door,
            (key, &CountOf::Instance(None)),
            Some(name),
            value,
            range,
        );
    }

    /// Plain numbers are no slots: no row of them has doors.
    fn written_doors(&self, _: usize) -> bool {
        false
    }

    fn under(&mut self, _: &mut egui::Ui, _: usize) {}
}

/// A point's two coordinates as arguments `x` and `y` of row `row`.
fn point_args(
    ui: &mut egui::Ui,
    args: &mut dyn ArgDoors,
    row: usize,
    (x, y): (StepArg, StepArg),
    point: &mut Point2<f64>,
) {
    args.field(ui, row, x, "x", &mut point.x);
    args.field(ui, row, y, "y", &mut point.y);
}

/// One number as argument `arg` of row `row`.
fn number_arg(
    ui: &mut egui::Ui,
    args: &mut dyn ArgDoors,
    row: usize,
    arg: StepArg,
    name: &str,
    value: &mut f64,
) {
    args.field(ui, row, arg, name, value);
}

/// The incoming spec's role, or the arrival spec's twin of it — a
/// fused step's second spec carries roles of its own
/// ([`StepArg::Target2X`]).
fn twin(second: bool, incoming: StepArg, arrival: StepArg) -> StepArg {
    if second { arrival } else { incoming }
}

/// **A path verb's target**: an authored point, the entry vertex
/// (which CLOSES the loop), or the entry vertex with the seam's
/// tangent joint declared.
///
/// One control because they are one decision — where this leg ends —
/// and `Start` is not a point somebody could type: it is the bound
/// entry, and aiming at it is what closing IS in this algebra
/// (`pncad::profile::path`, which has no `close()` alias). The forms
/// are the kernel's [`TargetKind::ALL`], so a form the vocabulary
/// gains is offered here without an edit.
///
/// Switching form REPLACES the target with a fresh one, for the
/// reason [`arc_fields`] replaces a spec: only one form has fields.
pub(crate) fn target_fields(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row, second): (&mut dyn ArgDoors, usize, bool),
    admitted: Option<&Admitted<'_, TargetKind>>,
    target: &mut Target<f64>,
) {
    let before = target.kind();
    let coordinates = [
        twin(second, StepArg::TargetX, StepArg::Target2X),
        twin(second, StepArg::TargetY, StepArg::Target2Y),
    ];
    let holds = |option: TargetKind| match option {
        TargetKind::Point => coordinates.to_vec(),
        TargetKind::Start | TargetKind::StartArriving => Vec::new(),
    };
    let kind = target_kind_picker(ui, salt, (&*args, row), admitted, before, holds);
    if kind != before {
        *target = sketch::fresh_target(kind);
    }
    match target {
        Target::Point(point) => point_args(ui, args, row, coordinates.into(), point),
        Target::Start | Target::StartArriving => {}
    }
}

/// The picker of a target's form, and the form it now stands at. `holds`
/// is [`arg_picker`]'s: the arguments the step has under each.
fn target_kind_picker(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row): (&dyn ArgDoors, usize),
    admitted: Option<&Admitted<'_, TargetKind>>,
    mut kind: TargetKind,
    holds: impl Fn(TargetKind) -> Vec<StepArg>,
) -> TargetKind {
    let read = args.read_as();
    let choice = |option: TargetKind| {
        let refused = match option {
            TargetKind::Point => None,
            TargetKind::Start | TargetKind::StartArriving => closes_a_path(read),
        };
        ArgChoice {
            label: option.phrase(),
            meaning: target_kind_meaning(option).to_owned(),
            refused,
        }
    };
    arg_picker(
        ui,
        ("path_target", salt),
        (args, row),
        admitted,
        &mut kind,
        TargetKind::ALL,
        (choice, holds),
    );
    kind
}

/// **Where a side ends and the direction it arrives along**: an
/// `arc_onto`'s target, or a fillet's (`second`). Where it ends is as
/// [`target_fields`] says it, and the direction follows, but where the
/// start's own is taken.
///
/// Switching where it ends keeps the direction where both forms write
/// one; from the form that writes none, a fresh one is written. A profile
/// row whose end switched is then placed again ([`sketch::replaced`]),
/// which off a direction bound before it takes the arrival that direction
/// asks for in its place. Switching the direction's form keeps the
/// direction.
fn directed_target_fields(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row, second): (&mut dyn ArgDoors, usize, bool),
    target: &mut DirectedTarget<f64>,
) {
    let (x, y) = (
        twin(second, StepArg::TargetX, StepArg::Target2X),
        twin(second, StepArg::TargetY, StepArg::Target2Y),
    );
    let before = target.kind();
    // The form a direction is written in, or would be.
    let form = target.dir().unwrap_or_else(sketch::fresh_direction);
    let holds = |option: TargetKind| match option {
        TargetKind::Point => [vec![x, y], direction_args(&form)].concat(),
        TargetKind::Start => direction_args(&form),
        TargetKind::StartArriving => Vec::new(),
    };
    let kind = target_kind_picker(ui, salt, (&*args, row), None, before, holds);
    if kind != before {
        *target = sketch::re_ended(target, sketch::fresh_target(kind));
    }
    if let DirectedTarget::Point { p, .. } = target {
        point_args(ui, args, row, (x, y), p);
    }
    if let DirectedTarget::Point { dir, .. } | DirectedTarget::Start { dir } = target {
        direction_fields(ui, salt, (args, row), dir);
    }
}

/// The arguments a direction is written by.
fn direction_args(dir: &Direction<f64>) -> Vec<StepArg> {
    match dir {
        Direction::Toward { .. } => vec![StepArg::DirX, StepArg::DirY],
        Direction::Angle(_) => vec![StepArg::AngleVal],
    }
}

/// **The direction a side arrives along**: its form, then its numbers.
fn direction_fields(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row): (&mut dyn ArgDoors, usize),
    dir: &mut Direction<f64>,
) {
    let was = *dir;
    let (mut toward, other) = (
        matches!(was, Direction::Toward { .. }),
        sketch::in_the_other_form(was),
    );
    let before = toward;
    let choice = |toward: bool| {
        let (label, meaning) = if toward {
            (
                "arriving toward",
                "the direction it arrives along, as exact x and y components",
            )
        } else {
            (
                "arriving at angle",
                "the direction it arrives along, as an angle",
            )
        };
        ArgChoice {
            label,
            meaning: meaning.to_owned(),
            refused: None,
        }
    };
    arg_picker(
        ui,
        ("path_arrival", salt),
        (&*args, row),
        None,
        &mut toward,
        &[false, true],
        (choice, |option| {
            direction_args(if option == before { &was } else { &other })
        }),
    );
    if toward != before {
        *dir = other;
    }
    match dir {
        Direction::Angle(angle) => number_arg(ui, args, row, StepArg::AngleVal, "angle", angle),
        Direction::Toward { dx, dy } => {
            number_arg(ui, args, row, StepArg::DirX, "dx", dx);
            number_arg(ui, args, row, StepArg::DirY, "dy", dy);
        }
    }
}

/// The ways a fillet's second side is written, in the order they are
/// picked from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Onto {
    LineAlong,
    LineTo,
    ArcAbout,
    ArcOf,
    ArcVia,
}

impl Onto {
    const ALL: [Self; 5] = [
        Self::LineTo,
        Self::LineAlong,
        Self::ArcAbout,
        Self::ArcOf,
        Self::ArcVia,
    ];

    fn of(to: &FilletTo<f64>) -> Self {
        match to {
            FilletTo::Line(LineArrival::Along { .. }) => Self::LineAlong,
            FilletTo::Line(LineArrival::EndsAt(_)) => Self::LineTo,
            FilletTo::Arc(ArcArrival::Center { .. }) => Self::ArcAbout,
            FilletTo::Arc(ArcArrival::Radius { .. }) => Self::ArcOf,
            FilletTo::Arc(ArcArrival::Via { .. }) => Self::ArcVia,
        }
    }

    /// A fresh side of this form that ends where `was` does.
    fn fresh(self, was: &FilletTo<f64>) -> FilletTo<f64> {
        let end = match ToForm::from(was) {
            ToForm::EndsAt(end) | ToForm::Center(_, end) | ToForm::Via(end) => end,
            ToForm::Along | ToForm::Radius(_) => TargetKind::Point,
        };
        sketch::fresh_fillet_to(match self {
            Self::LineAlong => ToForm::Along,
            Self::LineTo => ToForm::EndsAt(end),
            Self::ArcAbout => ToForm::Center(ArcSweep::Ccw, end),
            Self::ArcOf => ToForm::Radius(ArcSide::Left),
            Self::ArcVia => ToForm::Via(end),
        })
    }

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::LineTo => (
                "onto a line to",
                "the line that ends at a point, along a direction; on the start it closes the \
                 loop",
            ),
            Self::LineAlong => (
                "onto the line through",
                "the line through a point, along a direction. The step ends where the fillet \
                 meets it, and the point may stand anywhere on it",
            ),
            Self::ArcAbout => ("onto an arc about", "the arc about a centre, to its end"),
            Self::ArcOf => (
                "onto an arc of radius",
                "the arc of a radius that ends at a point, along a direction",
            ),
            Self::ArcVia => (
                "onto an arc through",
                "the arc through a point that ends at another, along a direction",
            ),
        }
    }
}

/// **A fillet's fields**, left to right as the path runs: the side it
/// leaves, the round, and the side it arrives on.
///
/// Where a side is an arc the two can cross twice, and the way the path
/// turns says at which crossing it is rounded; between two straight sides
/// there is one corner and nothing to say.
fn fillet_fields(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row): (&mut dyn ArgDoors, usize),
    (state, at): (Option<TipState>, Option<(TipState, &SpecForms)>),
    fillet: &mut Rounding<f64>,
) {
    let (mut from, mut to) = (fillet.from(), fillet.to());
    let mut side = fillet.turns().unwrap_or(ArcSide::Left);
    let mut radius = fillet.radius();

    let was = matches!(from, FilletFrom::Arc(_));
    let fresh = || {
        at.and_then(|(_, forms)| sketch::fresh_spec(forms))
            .unwrap_or_else(|| sketch::fresh_arc(ArcMode::Center))
    };
    let held = match from {
        FilletFrom::Arc(arc) => arc,
        FilletFrom::Ahead => fresh(),
    };
    let heads = state.map(|state| Admitted {
        state,
        admits: Box::new(move |arc: bool| {
            arc || matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming)
        }),
    });
    let mut arc = was;
    arg_picker(
        ui,
        ("fillet_from", salt),
        (&*args, row),
        heads.as_ref(),
        &mut arc,
        &[false, true],
        (
            |arc| ArgChoice {
                label: if arc { "off an arc" } else { "straight ahead" },
                meaning: if arc {
                    "draws an arc from here, and rounds off it".to_owned()
                } else {
                    "runs along the direction bound here, and rounds off that".to_owned()
                },
                refused: None,
            },
            |arc| match arc {
                true => sketch::arc_args(&held, false),
                false => Vec::new(),
            },
        ),
    );
    if arc != was {
        from = match arc {
            true => FilletFrom::Arc(held),
            false => FilletFrom::Ahead,
        };
    }
    if let FilletFrom::Arc(spec) = &mut from {
        let salt = format!("{salt}_in");
        arc_fields(ui, &salt, "in arc", (&mut *args, row, false), at, spec);
    }

    number_arg(ui, args, row, StepArg::Radius, "fillet r", &mut radius);
    if Rounding::between(from, radius, side, to).turns().is_some() {
        ui.label("turning");
        side_picker(ui, &format!("{salt}_turns"), &mut side);
    }

    let before = Onto::of(&to);
    let mut onto = before;
    let held = to;
    arg_picker(
        ui,
        ("fillet_to", salt),
        (&*args, row),
        None,
        &mut onto,
        &Onto::ALL,
        (
            |onto| {
                let (label, meaning) = onto.words();
                ArgChoice {
                    label,
                    meaning: meaning.to_owned(),
                    refused: None,
                }
            },
            |onto| {
                let to = if onto == before {
                    held
                } else {
                    onto.fresh(&held)
                };
                sketch::fillet_to_args(to)
            },
        ),
    );
    if onto != before {
        to = onto.fresh(&held);
    }
    const END: (StepArg, StepArg) = (StepArg::Target2X, StepArg::Target2Y);
    let out = format!("{salt}_out");
    match &mut to {
        FilletTo::Line(LineArrival::Along { p, dir }) => {
            point_args(ui, args, row, END, p);
            direction_fields(ui, &out, (args, row), dir);
        }
        FilletTo::Line(LineArrival::EndsAt(end)) => {
            directed_target_fields(ui, &out, (args, row, true), end);
        }
        FilletTo::Arc(ArcArrival::Center { c, winding, target }) => {
            let centre = (StepArg::Center2X, StepArg::Center2Y);
            point_args(ui, args, row, centre, c);
            winding_picker(ui, &out, winding);
            target_fields(ui, &out, (args, row, true), None, target);
        }
        FilletTo::Arc(ArcArrival::Radius { r, side, p, dir }) => {
            number_arg(ui, args, row, StepArg::CarrierRadius2, "out arc r", r);
            side_picker(ui, &out, side);
            ui.label("to");
            point_args(ui, args, row, END, p);
            direction_fields(ui, &out, (args, row), dir);
        }
        FilletTo::Arc(ArcArrival::Via { q, end }) => {
            point_args(ui, args, row, (StepArg::Via2X, StepArg::Via2Y), q);
            directed_target_fields(ui, &out, (args, row, true), end);
        }
    }
    *fillet = Rounding::between(from, radius, side, to);
}

/// **What the lattice takes at a tip**, for one picker: the state (the
/// words a greyed-out choice is explained with) and the test a choice
/// has to pass.
pub(crate) struct Admitted<'a, V> {
    state: TipState,
    admits: Box<dyn Fn(V) -> bool + 'a>,
}

/// **One choice of a picker that changes which arguments a step has**
/// ([`arg_picker`]).
struct ArgChoice<'a> {
    /// The choice as it is picked.
    label: &'a str,
    /// What it says on hover.
    meaning: String,
    /// Why it is not taken here, where something but the tip and the
    /// step's expressions says so.
    refused: Option<String>,
}

/// **A picker whose choice changes which arguments row `row` has**: the
/// one door of these, so each states what the step holds under a choice,
/// and one that would drop an expression is greyed ([`drops_driven`]).
fn arg_picker<'a, V: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: impl core::hash::Hash + core::fmt::Debug,
    (args, row): (&dyn ArgDoors, usize),
    admitted: Option<&Admitted<'_, V>>,
    chosen: &mut V,
    options: &[V],
    (choice, holds): (impl Fn(V) -> ArgChoice<'a>, impl Fn(V) -> Vec<StepArg>),
) {
    let (was, driven) = (*chosen, args.driven(row));
    let least = widest(ui, options.iter().map(|&option| choice(option).label));
    combo(ui, id, choice(was).label, least).show_ui(ui, |ui| {
        for &option in options {
            let ArgChoice {
                label,
                meaning,
                refused,
            } = choice(option);
            let drops = |_| {
                refused.clone().or_else(|| {
                    (!driven.is_empty())
                        .then(|| drops_driven(&driven, &holds(was), &holds(option), label))
                        .flatten()
                })
            };
            offer(ui, (admitted, &drops), chosen, option, (label, &meaning));
        }
    });
}

/// One picker choice: offered when the lattice takes it here (or when
/// nothing is known about the tip), greyed otherwise. It says `meaning`
/// on hover, under why where it is greyed: the tip's state, or what
/// `drops` answers where the choice would lose an expression. The choice
/// ALREADY made stays selectable, so a spec the tip refuses still shows
/// what it is.
fn offer<V: Copy + PartialEq>(
    ui: &mut egui::Ui,
    (admitted, drops): (Option<&Admitted<'_, V>>, &dyn Fn(V) -> Option<String>),
    chosen: &mut V,
    option: V,
    (label, meaning): (&str, &str),
) {
    let refused = (option != *chosen)
        .then(|| {
            (admitted.filter(|a| !(a.admits)(option)))
                .map(|a| sketch::not_here(label, a.state))
                .or_else(|| drops(option))
        })
        .flatten();
    let row = ui.add_enabled(
        refused.is_none(),
        egui::Button::selectable(*chosen == option, label),
    );
    match refused {
        Some(why) => {
            row.on_disabled_hover_text(format!("{why}\n{meaning}"));
        }
        None => {
            if row.on_hover_text(meaning).clicked() {
                *chosen = option;
            }
        }
    }
}

/// Which way an arc bends off its direction of travel: the side its
/// centre sits on.
pub(crate) fn side_picker(ui: &mut egui::Ui, salt: &str, side: &mut ArcSide) {
    let options = [ArcSide::Left, ArcSide::Right];
    let least = widest(ui, options.map(side_label));
    combo(ui, ("arc_side", salt), side_label(*side), least).show_ui(ui, |ui| {
        for option in options {
            ui.selectable_value(side, option, side_label(option));
        }
    });
}

/// Which way round an arc about a named centre travels.
pub(crate) fn winding_picker(ui: &mut egui::Ui, salt: &str, winding: &mut ArcSweep) {
    let options = [ArcSweep::Ccw, ArcSweep::Cw];
    let least = widest(ui, options.map(winding_label));
    combo(ui, ("arc_winding", salt), winding_label(*winding), least).show_ui(ui, |ui| {
        for option in options {
            ui.selectable_value(winding, option, winding_label(option));
        }
    });
}

/// **One arc leg's spec**: which of the kernel's modes, then that
/// mode's own fields.
///
/// Switching the mode REPLACES the spec with a fresh one of the new
/// mode rather than carrying numbers across. The modes do not share a
/// meaning for their fields — a `radius` mode's `r` is a carrier and
/// a `sweep` mode's is the same carrier with a swept angle beside it,
/// but a `via` point is not a radius at all — so a carried number
/// would sometimes be the right one and sometimes be a coincidence,
/// and a form cannot tell which.
pub(crate) fn arc_fields(
    ui: &mut egui::Ui,
    salt: &str,
    role: &str,
    (args, row, second): (&mut dyn ArgDoors, usize, bool),
    at: Option<(TipState, &SpecForms)>,
    spec: &mut ArcData<f64>,
) {
    // What to call this arc's own radius. A step can hold TWO arcs and
    // a fillet between them (`arc_fillet_arc`), and every one of the
    // three has a radius: unqualified, all three fields read `r` and
    // the row is unreadable. The caller names the role because only
    // the caller knows which arc of the step this is.
    let radius = if role.is_empty() {
        "r".to_owned()
    } else {
        format!("{role} r")
    };
    // What the lattice takes here, when the tip is known: the modes
    // this spec's dispatcher admits, and the target forms each admits.
    let modes = at.map(|(state, forms)| Admitted {
        state,
        admits: Box::new(move |mode: ArcMode| forms.admits_mode(mode)),
    });
    let targets = at.map(|(state, forms)| {
        let mode = spec.mode();
        Admitted {
            state,
            admits: Box::new(move |kind: TargetKind| forms.admits(mode, Some(kind))),
        }
    });
    let mut mode = spec.mode();
    let before = mode;
    let fresh = |mode| match at {
        Some((_, forms)) => sketch::fresh_arc_in(mode, forms),
        None => sketch::fresh_arc(mode),
    };
    let read = args.read_as();
    let choice = |option: ArcMode| ArgChoice {
        label: option.phrase(),
        meaning: arc_mode_hover(option, read),
        refused: None,
    };
    let was = &*spec;
    let holds = |option: ArcMode| match option == before {
        true => sketch::arc_args(was, second),
        false => sketch::arc_args(&fresh(option), second),
    };
    arg_picker(
        ui,
        ("arc_mode", salt),
        (&*args, row),
        modes.as_ref(),
        &mut mode,
        ArcMode::ALL,
        (choice, holds),
    );
    if mode != before {
        *spec = fresh(mode);
    }
    let targets = targets.as_ref();
    let carrier = twin(second, StepArg::CarrierRadius, StepArg::CarrierRadius2);
    match spec {
        ArcData::Radius { r, side } => {
            number_arg(ui, args, row, carrier, &radius, r);
            side_picker(ui, salt, side);
        }
        ArcData::Bulge { target, b } => {
            target_fields(ui, salt, (&mut *args, row, second), targets, target);
            let bulge = twin(second, StepArg::Bulge, StepArg::Bulge2);
            number_arg(ui, args, row, bulge, "bulge", b);
        }
        ArcData::Via { q, target } => {
            ui.label("via");
            let via = (
                twin(second, StepArg::ViaX, StepArg::Via2X),
                twin(second, StepArg::ViaY, StepArg::Via2Y),
            );
            point_args(ui, args, row, via, q);
            target_fields(ui, salt, (args, row, second), targets, target);
        }
        ArcData::Center { c, winding, target } => {
            ui.label("centre");
            let centre = (
                twin(second, StepArg::CenterX, StepArg::Center2X),
                twin(second, StepArg::CenterY, StepArg::Center2Y),
            );
            point_args(ui, args, row, centre, c);
            winding_picker(ui, salt, winding);
            target_fields(ui, salt, (args, row, second), targets, target);
        }
        ArcData::Sweep { r, side, angle } => {
            number_arg(ui, args, row, carrier, &radius, r);
            side_picker(ui, salt, side);
            let sweep = twin(second, StepArg::SweepVal, StepArg::SweepVal2);
            number_arg(ui, args, row, sweep, "sweep", angle);
        }
        ArcData::ArcLen { r, side, len } => {
            number_arg(ui, args, row, carrier, &radius, r);
            side_picker(ui, salt, side);
            let len_arg = twin(second, StepArg::ArcLenVal, StepArg::ArcLenVal2);
            number_arg(ui, args, row, len_arg, "arc length", len);
        }
        ArcData::End { target } => {
            target_fields(ui, salt, (args, row, second), targets, target);
        }
    }
}

/// **The first field a row draws, and whether it has values at all**,
/// recorded as the fields pass through to the doors that draw them: a
/// value with no reading in the notation draws a marker, no field, and
/// is a value all the same.
struct FirstField<'a> {
    doors: &'a mut dyn ArgDoors,
    first: Option<egui::Id>,
    values: bool,
}

impl ArgDoors for FirstField<'_> {
    fn notation(&self) -> props::Notation {
        self.doors.notation()
    }

    fn field(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        arg: StepArg,
        name: &str,
        value: &mut f64,
    ) -> Option<egui::Id> {
        let id = self.doors.field(ui, row, arg, name, value);
        self.first = self.first.or(id);
        self.values = true;
        id
    }

    fn count(
        &mut self,
        ui: &mut egui::Ui,
        row: usize,
        name: &str,
        value: &mut usize,
        range: core::ops::RangeInclusive<usize>,
    ) {
        self.doors.count(ui, row, name, value, range);
    }

    fn doors(&mut self, ui: &mut egui::Ui, row: usize) -> bool {
        self.doors.doors(ui, row)
    }

    fn read_as(&self) -> sketch::ReadAs {
        self.doors.read_as()
    }

    fn driven(&self, row: usize) -> Vec<StepArg> {
        self.doors.driven(row)
    }

    fn written_doors(&self, row: usize) -> bool {
        self.doors.written_doors(row)
    }

    fn under(&mut self, ui: &mut egui::Ui, row: usize) {
        self.doors.under(ui, row);
    }
}

/// [`path_step_fields`], answering the id of the first field it drew
/// (the one a step brought into view puts the keyboard in) and whether
/// the step has any value at all (a field or a no-reading marker).
pub(crate) fn path_step_fields_first(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row): (&mut dyn ArgDoors, usize),
    state: Option<TipState>,
    step: &mut Step<f64>,
) -> (Option<egui::Id>, bool) {
    let mut recording = FirstField {
        doors: args,
        first: None,
        values: false,
    };
    path_step_fields(ui, salt, (&mut recording, row), state, step);
    (recording.first, recording.values)
}

/// **One authoring verb's own fields.**
///
/// Every [`Step`] has its row here, as every verb has a starting step
/// in [`sketch::fresh_step`]: a verb in the menu with no fields would
/// be a verb nobody can use.
pub(crate) fn path_step_fields(
    ui: &mut egui::Ui,
    salt: &str,
    (args, row): (&mut dyn ArgDoors, usize),
    state: Option<TipState>,
    step: &mut Step<f64>,
) {
    // The forms each of this step's arc specs takes at the tip, in the
    // step's field order; empty when the tip is not known.
    let forms = state.map_or(&[][..], |state| arc_specs_at(step.verb(), state));
    let at = |i: usize| Some((state?, *forms.get(i)?));
    // **Every field says which quantity it is**, and which argument
    // it is: its role, the document's own name for it (the slot walk's
    // order, `Node::own_slots`). The arms below are split further than the
    // step's shapes would need — `line` and `fillet` both carry one
    // Length — because what a number MEANS is the thing a row has to
    // say, and a shared arm can only give two different quantities one
    // name.
    const POINT: (StepArg, StepArg) = (StepArg::PointX, StepArg::PointY);
    const CENTRE: (StepArg, StepArg) = (StepArg::CenterX, StepArg::CenterY);
    match step {
        Step::Start(point) | Step::At(point) => point_args(ui, args, row, POINT, point),
        Step::FarEndTo(point) => {
            ui.label("far end");
            point_args(ui, args, row, POINT, point);
        }
        Step::Angle(angle) => number_arg(ui, args, row, StepArg::AngleVal, "angle", angle),
        Step::Turn(angle) => number_arg(ui, args, row, StepArg::TurnVal, "turn", angle),
        Step::Toward { dx, dy } => {
            number_arg(ui, args, row, StepArg::DirX, "dx", dx);
            number_arg(ui, args, row, StepArg::DirY, "dy", dy);
        }
        Step::Line(length) => number_arg(ui, args, row, StepArg::Length, "length", length),
        Step::LineToCoordinate { axis, at } => {
            let before = *axis;
            // The coordinate of the leg's end that is written.
            let written = |axis| match axis {
                CoordinateAxis::X => StepArg::TargetX,
                CoordinateAxis::Y => StepArg::TargetY,
            };
            arg_picker(
                ui,
                ("coordinate_axis", salt),
                (&*args, row),
                None,
                axis,
                &[CoordinateAxis::X, CoordinateAxis::Y],
                (
                    |axis| ArgChoice {
                        label: axis_label(axis),
                        meaning: format!("Runs along the heading to where {axis} is this"),
                        refused: None,
                    },
                    |axis| vec![written(axis)],
                ),
            );
            // The two coordinates do not share a number, as the arc modes
            // do not ([`arc_fields`]).
            if *axis != before
                && let Step::LineToCoordinate { at: fresh, .. } =
                    sketch::fresh_step(pncad::profile::Verb::LineToCoordinate)
            {
                *at = fresh;
            }
            let label = axis.to_string();
            number_arg(ui, args, row, written(*axis), &label, at);
        }
        Step::FilletOne(fillet) => fillet_fields(ui, salt, (args, row), (state, at(0)), fillet),
        Step::Fillet { radius } => number_arg(ui, args, row, StepArg::Radius, "fillet r", radius),
        Step::LineTo(target) => target_fields(ui, salt, (args, row, false), None, target),
        Step::ArcOnto(target) => directed_target_fields(ui, salt, (args, row, false), target),
        Step::ArcTo(spec) => arc_fields(ui, salt, "", (args, row, false), at(0), spec),
        Step::EllipseTo {
            c,
            along,
            factor,
            winding,
            target,
        } => {
            ui.label("centre");
            point_args(ui, args, row, CENTRE, c);
            number_arg(ui, args, row, StepArg::DirX, "along dx", &mut along.x);
            number_arg(ui, args, row, StepArg::DirY, "dy", &mut along.y);
            number_arg(ui, args, row, StepArg::Stretch, "stretch", factor);
            winding_picker(ui, salt, winding);
            target_fields(ui, salt, (args, row, false), None, target);
        }
        // The two mixed verbs read in the order their names do, so the
        // row is the step spelled left to right. A fillet-then-arc's
        // arc is the step's ARRIVAL spec, and carries its roles.
        Step::FilletArc { radius, spec } => {
            number_arg(ui, args, row, StepArg::Radius, "fillet r", radius);
            arc_fields(ui, salt, "arc", (args, row, true), at(0), spec);
        }
        Step::ArcFillet { spec, radius } => {
            arc_fields(ui, salt, "arc", (&mut *args, row, false), at(0), spec);
            number_arg(ui, args, row, StepArg::Radius, "fillet r", radius);
        }
        Step::ArcFilletArc {
            spec,
            radius,
            spec2,
        } => {
            let incoming = format!("{salt}_in");
            arc_fields(
                ui,
                &incoming,
                "in arc",
                (&mut *args, row, false),
                at(0),
                spec,
            );
            number_arg(ui, args, row, StepArg::Radius, "fillet r", radius);
            let arrival = format!("{salt}_out");
            arc_fields(ui, &arrival, "out arc", (args, row, true), at(1), spec2);
        }
        // The complete-loop verbs: the whole loop in one step.
        Step::Circle { centre, radius } => {
            ui.label("centre");
            point_args(ui, args, row, CENTRE, centre);
            number_arg(ui, args, row, StepArg::Radius, "radius", radius);
        }
        Step::CircleSplit {
            centre,
            radius,
            n,
            phase,
        } => {
            ui.label("centre");
            point_args(ui, args, row, CENTRE, centre);
            number_arg(ui, args, row, StepArg::Radius, "radius", radius);
            // Bounded both ways. Below two the lattice refuses, and
            // the form does not offer that; above the cap the preview
            // would build the whole subdivision every frame, and a
            // typed count is enough to exhaust memory doing it.
            //
            // The range bounds what a person AUTHORS here, never what
            // is shown: the field can be handed a committed profile's
            // count, which the document admits above the cap, and a
            // drawn widget must not rewrite a document value.
            args.count(ui, row, "n", n, MIN_CIRCLE_SPLIT..=MAX_CIRCLE_SPLIT);
            number_arg(ui, args, row, StepArg::Phase, "phase", phase);
        }
        Step::Ellipse {
            centre,
            along,
            a,
            b,
        } => {
            ui.label("centre");
            point_args(ui, args, row, CENTRE, centre);
            number_arg(ui, args, row, StepArg::DirX, "along dx", &mut along.x);
            number_arg(ui, args, row, StepArg::DirY, "dy", &mut along.y);
            number_arg(ui, args, row, StepArg::SemiAlong, "semi-axis along", a);
            number_arg(ui, args, row, StepArg::SemiAcross, "semi-axis across", b);
        }
        Step::Rectangle {
            centre,
            width,
            height,
        } => {
            ui.label("centre");
            point_args(ui, args, row, CENTRE, centre);
            number_arg(ui, args, row, StepArg::Width, "width", width);
            number_arg(ui, args, row, StepArg::Height, "height", height);
        }
        // Structural verbs: the verb IS the whole step.
        Step::Tangent | Step::Cusp | Step::CloseTo => {}
    }
}

/// **The creation forms' written-unit picker.**
///
/// The panel's picker as a form control: the same options
/// ([`unit_choices`], read off the closed unit table) and the
/// same rule about what the label beside a field may say. There is no
/// "nothing chosen" state to fall back from — a form is always
/// authoring in some notation, and says which. **The unit is the picker's
/// to say, not the field's**, which is why the form labels next to
/// these are bare ("radius", not "radius (m)"): a label with the unit
/// baked in is a second place for it to be stated, free to say metres
/// beside a field written in millimetres.
///
/// It differs from the panel's in one way, and deliberately: the
/// panel's picker is an EDIT (`SessionOp::SetSlotUnit` — how a
/// literal that exists is written), while this one only decides how
/// the field beside it reads. Nothing here reaches a document until
/// the form's own commit button.
///
/// **It is drawn after the fields it governs**, so a unit picked now
/// re-writes them on the NEXT frame: the fields were built before
/// this widget ran, and the pick is an input event, so that next
/// frame is the one egui draws in response to it. Drawing it first
/// would close the gap and put the unit above the number it is the
/// unit of, which is the worse trade for a lag nobody can see.
pub(crate) fn length_picker(ui: &mut egui::Ui, salt: &str, chosen: &mut LengthUnit) {
    if let Some(row) = pick_unit(ui, "creation_unit", salt, Dimension::Length, chosen.def())
        && let Some(unit) = row.as_length()
    {
        *chosen = unit;
    }
}

/// [`length_picker`]'s angle twin. Two functions rather than one over
/// a dimension, because a length picker that could write a `deg` into
/// its draft is the mismatch the typed views exist to make
/// unrepresentable — the pairing is checked by the compiler here, not
/// by a branch.
pub(crate) fn angle_picker(ui: &mut egui::Ui, salt: &str, chosen: &mut AngleUnit) {
    if let Some(row) = pick_unit(ui, "creation_unit", salt, Dimension::Angle, chosen.def())
        && let Some(unit) = row.as_angle()
    {
        *chosen = unit;
    }
}

/// How wide a button saying `label` on one line is.
fn button_width(ui: &egui::Ui, label: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let text = ui.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
    });
    text + 2.0 * ui.spacing().button_padding.x
}

/// **How wide a picker showing `label` is drawn**, its arrow and its
/// padding with it: `least` points, or more where they need it.
pub(crate) fn combo_width(ui: &egui::Ui, label: &str, least: f32) -> f32 {
    let arrow = ui.spacing().icon_spacing + ui.spacing().icon_width;
    (button_width(ui, label) + arrow).max(least)
}

/// **The width of a picker over `labels`**, whichever it shows: the
/// widest's, so choosing one moves nothing beside it.
fn widest<'l>(ui: &egui::Ui, labels: impl IntoIterator<Item = &'l str>) -> f32 {
    (labels.into_iter()).fold(0.0, |least, label| combo_width(ui, label, least))
}

/// **A picker**: a combo box showing `label`, at least `least` points
/// wide. Every picker in the chrome is made here, and drawn at once after:
/// egui draws one in a region of its own, so where it goes in its row is
/// decided first ([`place`]).
pub(crate) fn combo(
    ui: &mut egui::Ui,
    salt: impl core::hash::Hash + core::fmt::Debug,
    label: &str,
    least: f32,
) -> egui::ComboBox {
    let width = combo_width(ui, label, least);
    place(ui, width);
    egui::ComboBox::from_id_salt(salt)
        .selected_text(label)
        .width(least)
}

/// **`combo`'s list, open as far as `height`** before it scrolls. `egui`
/// lays a new popup out in the style's `default_area_size`, 400 points
/// tall, and [`egui::ComboBox::height`] only ever lowers that. So the
/// default is `height` while this list is laid out, and no other popup's.
pub(crate) fn tall_list<R>(
    ui: &mut egui::Ui,
    combo: egui::ComboBox,
    height: f32,
    list: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    let ctx = ui.ctx().clone();
    let room = ctx.global_style().spacing.default_area_size.y;
    ctx.global_style_mut(|style| style.spacing.default_area_size.y = height);
    let shown = combo.height(height).show_ui(ui, list);
    ctx.global_style_mut(|style| style.spacing.default_area_size.y = room);
    shown
}

/// **A fold under `heading`**, its words whole: a heading longer than a
/// line of the pane goes on to the next, which egui's own does not.
pub(crate) fn fold(ui: &egui::Ui, heading: impl Into<egui::WidgetText>) -> egui::CollapsingHeader {
    let width = column_left(ui).width() - ui.spacing().indent - ui.spacing().button_padding.x;
    let galley = heading.into().into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        width.max(0.0),
        egui::TextStyle::Button,
    );
    egui::CollapsingHeader::new(galley)
}

/// **How wide a written-unit combo is drawn**, in points.
///
/// Wide enough for the longest symbol the table carries (`pi rad`)
/// plus the combo's arrow. One constant rather than a number at each
/// combo: every picker in the chrome offers rows off the SAME table
/// ([`crate::props::unit_options`]), so the width they need is one
/// property of that table and a second spelling of it is free to be
/// narrower than the symbol it has to show.
pub(crate) const UNIT_PICKER_WIDTH: f32 = 72.0;

/// **The units a chooser offers for `dimension`**: its rows
/// ([`crate::props::unit_options`]) where there are two or more to
/// choose between, and none otherwise — a count has no unit and a
/// bare scalar one, and one option is not a choice
/// (`UnitQuantity::Scalar`'s rule for whatever draws the chooser). Every
/// unit combo in the chrome draws these.
pub(crate) fn unit_choices(dimension: Dimension) -> Vec<UnitDef> {
    let rows = props::unit_options(dimension);
    if rows.len() < 2 { Vec::new() } else { rows }
}

/// The combo itself: the rows `dimension` admits, with `shown`
/// selected; `Some(row)` when this frame's click chose one.
///
/// `prefix` and `salt` are the two halves of the combo's id — the
/// FAMILY of picker and which one of it. Two families that shared a
/// prefix would collide the day two of their salts agreed, and egui
/// identifies a popup by its id, so a collision opens one picker over
/// two fields rather than failing.
pub(crate) fn pick_unit(
    ui: &mut egui::Ui,
    prefix: &str,
    salt: &str,
    dimension: Dimension,
    shown: UnitDef,
) -> Option<UnitDef> {
    let options = unit_choices(dimension);
    if options.is_empty() {
        return None;
    }
    let mut picked = None;
    combo(ui, (prefix, salt), shown.symbol(), UNIT_PICKER_WIDTH).show_ui(ui, |ui| {
        for option in options {
            if ui
                .selectable_label(shown == option, option.symbol())
                .clicked()
            {
                picked = Some(option);
            }
        }
    });
    picked
}

/// What the button that opens a value's doors says: an ellipsis, the
/// one the chrome's fonts draw (they hold no `⋯`).
pub(crate) const DOORS: &str = "…";

/// What a slot's naming door says.
pub(crate) const NAME_DOOR: &str = "name…";

/// What a slot's range door says, and while its run proves.
pub(crate) const RANGE_DOOR: &str = "range…";
/// What the range door says while its run is proving: a click starts it
/// again.
pub(crate) const RANGE_RESTART: &str = "restart range";

/// What the unit door's submenu says.
pub(crate) const UNIT_DOOR: &str = "unit";

/// **The doors of one value row** — what its `…` menu offers
/// ([`doors_menu`]): the unit its literal components are written in,
/// and each component's naming and range doors.
#[derive(Clone, Debug, Default)]
pub(crate) struct ValueDoors {
    /// The unit door, where the value's dimension has units to choose
    /// between.
    pub(crate) unit: Option<UnitDoor>,
    /// Each component's doors, tagged (`x`, `y`, `z`, or a field's
    /// name); one untagged entry for a scalar.
    pub(crate) slots: Vec<(String, SlotDoors)>,
}

/// **The unit door**: the units on offer, the one the writable
/// components agree on, why a pick writes nothing (every component
/// refuses one), and what a pick skips.
#[derive(Clone, Debug)]
pub(crate) struct UnitDoor {
    /// The units to choose between.
    pub(crate) options: Vec<UnitDef>,
    /// The unit shown, where the writable components agree on one.
    pub(crate) shown: Option<UnitDef>,
    /// Why no pick writes anything, where none does.
    pub(crate) refused: Option<String>,
    /// What a pick writes and skips, where it skips some.
    pub(crate) skips: Option<String>,
}

/// **One component's doors**: naming its variable, where that has no
/// name, and proving its range.
#[derive(Clone, Debug)]
pub(crate) struct SlotDoors {
    /// Whether the variable it reads has no name, so naming is a door.
    pub(crate) name: bool,
    /// The range door: `Err` with why the run refuses, else whether a
    /// run is proving (the door then restarts it).
    pub(crate) range: Result<bool, String>,
}

/// What a click in a [`doors_menu`] picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DoorPicked {
    /// Open the naming field for the `n`th component's variable.
    Name(usize),
    /// Start the `n`th component's range run.
    Range(usize),
    /// Write the value in this unit.
    Unit(UnitDef),
}

/// **A value's doors, behind `…`**: the button beside its field opens
/// the menu, and so does a right-click on the `field` itself; both draw
/// the same [`ValueDoors`], and a click in either answers what it
/// picked and closes it. `salt` tells two rows' menus apart.
///
/// A door that is not offered is not drawn; one that is refused is
/// drawn disabled with why on its hover.
pub(crate) fn doors_menu(
    ui: &mut egui::Ui,
    salt: impl core::hash::Hash + core::fmt::Debug,
    field: Option<&egui::Response>,
    doors: &ValueDoors,
) -> Option<DoorPicked> {
    place(ui, button_width(ui, DOORS));
    let Some(hover) = doors_hover(doors) else {
        // Nothing to open: the `…` keeps its place in the column,
        // disabled, saying so.
        let _ = ui
            .push_id(salt, |ui| ui.add_enabled(false, egui::Button::new(DOORS)))
            .inner
            .on_disabled_hover_text(NO_DOORS);
        return None;
    };
    let mut picked = None;
    let button = ui.push_id(salt, |ui| menu(ui, DOORS, |ui| doors_list(ui, doors)));
    let button = button.inner;
    let _ = button.response.on_hover_text(hover);
    if let Some(inner) = button.inner.flatten() {
        picked = Some(inner);
    }
    if let Some(field) = field {
        picked = picked.or(doors_context(field, doors));
    }
    picked
}

/// **`add`, laid right to left from the visible right edge of the
/// region** — its clip, not the content width a scroll area may run
/// past — so a row's doors stand in one column at the pane's edge, and
/// none is cut off by it.
///
/// **Where the row has no room left for a `…`**, a pane narrower than the
/// row's own label and field, they stand at that same edge on the next
/// line ([`place`]). Which it is, is decided by where the row stands
/// before `add` draws anything — by the pane's width and the row's own
/// controls — never by what `add` draws: a state arriving in it moves
/// none of its doors. What `add` draws after the `…` has what the row has
/// left, which egui would lay on past its start: it asks first whether that
/// is enough (`pane::properties`' `beside_the_doors_ui`).
pub(crate) fn at_the_right_edge<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    place(ui, doors_width(ui));
    let right = ui.clip_rect().right() - ui.spacing().item_spacing.x;
    let room = right - ui.cursor().min.x;
    ui.allocate_ui_with_layout(
        egui::vec2(room, ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        add,
    )
    .inner
}

/// **A value's doors, opened by a right-click on its `field` alone** —
/// the half of [`doors_menu`] a field with no `…` of its own has.
pub(crate) fn doors_context(field: &egui::Response, doors: &ValueDoors) -> Option<DoorPicked> {
    // A field with no door opens no empty menu.
    doors_hover(doors)?;
    let mut picked = None;
    context_menu(field, |ui| picked = doors_list(ui, doors));
    picked
}

/// **The width a [`doors_menu`]'s `…` takes on its row**, the spacing
/// before it included.
pub(crate) fn doors_width(ui: &egui::Ui) -> f32 {
    ui.spacing().item_spacing.x + button_width(ui, DOORS)
}

/// What a `…` with no door to offer says on hover.
const NO_DOORS: &str = "this value has no unit, name or range to set";

/// **What the `…` says on hover**: the doors it offers, and that a
/// right-click on the field opens them too; `None` where it offers
/// none.
fn doors_hover(doors: &ValueDoors) -> Option<String> {
    let mut offered: Vec<&str> = Vec::new();
    if doors.unit.is_some() {
        offered.push(UNIT_DOOR);
    }
    if doors.slots.iter().any(|(_, slot)| slot.name) {
        offered.push(NAME_DOOR);
    }
    if !doors.slots.is_empty() {
        offered.push(RANGE_DOOR);
    }
    (!offered.is_empty()).then(|| format!("{} (or right-click the field)", offered.join(", ")))
}

/// **What a [`doors_menu`] lists**: the unit door, then each
/// component's naming and range doors, under its tag where it has one.
pub(crate) fn doors_list(ui: &mut egui::Ui, doors: &ValueDoors) -> Option<DoorPicked> {
    let mut picked = None;
    if let Some(unit) = &doors.unit {
        let menu = ui.add_enabled_ui(unit.refused.is_none(), |ui| {
            menu(ui, UNIT_DOOR, |ui| {
                let mut chosen = None;
                for &option in &unit.options {
                    let selected = unit.shown == Some(option);
                    if ui.selectable_label(selected, option.symbol()).clicked() && !selected {
                        chosen = Some(option);
                    }
                }
                chosen
            })
        });
        let response = menu.inner.response.clone();
        match (&unit.refused, &unit.skips) {
            (Some(why), _) => {
                let _ = response.on_disabled_hover_text(why);
            }
            (None, Some(skips)) => {
                let _ = response.on_hover_text(skips);
            }
            (None, None) => {}
        }
        if let Some(option) = menu.inner.inner.flatten() {
            picked = Some(DoorPicked::Unit(option));
        }
    }
    for (i, (tag, slot)) in doors.slots.iter().enumerate() {
        if !tag.is_empty() {
            ui.separator();
            ui.weak(tag.as_str());
        }
        if slot.name && ui.button(NAME_DOOR).clicked() {
            picked = Some(DoorPicked::Name(i));
        }
        let label = match slot.range {
            Ok(true) => RANGE_RESTART,
            _ => RANGE_DOOR,
        };
        let refused = slot.range.as_ref().err().map(String::as_str);
        if gated_button(ui, egui::Button::new(label), refused, None) {
            picked = Some(DoorPicked::Range(i));
        }
    }
    if picked.is_some() {
        ui.close();
    }
    picked
}

/// **The words a trial leaves where no one press does an act**: greyed,
/// as [`gated_button`] is, while they are the last run's and this one's
/// answer `waits`, which their hover says.
pub(crate) fn trial_words(ui: &mut egui::Ui, words: &str, waits: Option<String>, theme: &Theme) {
    let said = ui
        .add_enabled_ui(waits.is_none(), |ui| {
            message_toned(ui, words, theme, crate::frame::Tone::Advisory)
        })
        .inner;
    if let Some(waits) = waits {
        said.on_disabled_hover_text(waits);
    }
}

/// **A button gated on a reason**: disabled while `blocked` holds one,
/// which it says on the hover a disabled button still shows; `live` is
/// the hover it shows while enabled. Whether it was clicked.
pub(crate) fn gated_button(
    ui: &mut egui::Ui,
    button: egui::Button<'_>,
    blocked: Option<&str>,
    live: Option<&str>,
) -> bool {
    gated(ui, button, blocked, live).clicked()
}

/// [`gated_button`], as drawn.
fn gated(
    ui: &mut egui::Ui,
    button: egui::Button<'_>,
    blocked: Option<&str>,
    live: Option<&str>,
) -> egui::Response {
    let response = ui.add_enabled(blocked.is_none(), button);
    match (blocked, live) {
        (Some(why), _) => response.on_disabled_hover_text(why),
        (None, Some(text)) => response.on_hover_text(text),
        (None, None) => response,
    }
}

/// What a button that waits for the pointer to leave it says on hover.
pub(crate) const WAITS_FOR_THE_POINTER: &str =
    "it came to stand under the pointer: move the pointer off it and back to press it";

/// **Draw a button that loses something**, the one `add` draws, and
/// answer whether it was pressed. No press aimed at something else
/// reaches it, by two rules:
///
/// - **It has an id of its own**: `what` it is and `of` what, which no
///   other control has. egui gives a click to an id, and names a control
///   that has none by its place among its neighbours, so one that took
///   the place of a button pressed a moment ago would hear a press aimed
///   at that button.
/// - **Come to stand under a pointer that was there already, it waits**
///   until the pointer has left it and come back ([`arrival`]): under a
///   pointer that rested where it was drawn, or uncovered, by a menu or a
///   window that closed, under one that rested or moved on it. It is drawn
///   faded, and the pointer's presses there are taken by what is laid over
///   it. Why is said on its hover, and at the pointer from the first press
///   ([`WAITS_FOR_THE_POINTER`]). The keyboard's presses still reach it.
///
/// In a line that wraps it starts a new one where it does not fit
/// ([`place`]). Its natural width is what `add` answers, so it is kept
/// from the pass before, and the first pass is drawn again where that
/// puts it elsewhere.
pub(crate) fn losing(
    ui: &mut egui::Ui,
    what: &'static str,
    of: impl std::hash::Hash + core::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> bool {
    let id = egui::Id::new(("a control that loses something", what)).with(of);
    let wide = id.with("wide");
    let left = left_of_the_line(ui);
    let held = ui.data(|data| data.get_temp::<f32>(wide));
    let moved = held.is_some_and(|wide| goes_past(left, wide));
    if moved {
        ui.end_row();
    }
    ui.scope_builder(egui::UiBuilder::new().id(id), |ui| {
        let button = add(ui);
        // Its width on a line of any length: what is left of this one may
        // have broken its words.
        let natural = (button.intrinsic_size()).map_or(button.rect.width(), |size| size.x);
        ui.data_mut(|data| data.insert_temp(wide, natural));
        if goes_past(left, natural) != moved {
            ui.ctx()
                .request_discard("a control starts a line of its own");
        }
        let told = id.with("told why it waits");
        if arrival::waits(ui, id, button.rect) && button.enabled() {
            let faded = ui.visuals().panel_fill.gamma_multiply(0.6);
            ui.painter().rect_filled(button.rect, 0.0, faded);
            let over = ui.interact(button.rect, id.with("waits"), egui::Sense::CLICK);
            if over.is_pointer_button_down_on() || over.clicked() {
                ui.data_mut(|data| data.insert_temp(told, true));
            }
            if ui.data(|data| data.get_temp(told)).unwrap_or(false) {
                // egui says nothing on hover after a press, until the
                // pointer moves.
                egui::Tooltip::always_open(
                    ui.ctx().clone(),
                    ui.layer_id(),
                    over.id,
                    egui::PopupAnchor::Pointer,
                )
                .gap(12.0)
                .show(|ui| ui.label(WAITS_FOR_THE_POINTER));
            } else {
                over.on_hover_text_at_pointer(WAITS_FOR_THE_POINTER);
            }
        } else {
            ui.data_mut(|data| data.remove_temp::<bool>(told));
        }
        button.clicked()
    })
    .inner
}

/// The delete button: a renderer for [`DocSession::delete_affordance`]
/// and [`DocSession::delete_refusal`] and nothing else, so the places a
/// delete is reachable from (a node selection, and a face or edge
/// selection) cannot state different costs for the same operation or
/// offer it where it refuses, and the sentences themselves are testable
/// without a window. Drawn disabled where the op would refuse
/// ([`gated_button`]).
pub(crate) fn delete_button(
    ui: &mut egui::Ui,
    session: &DocSession,
    node: RecipeNodeId,
    drawn: DeleteDrawn,
) -> bool {
    let affordance = session.delete_affordance(node);
    let label = match drawn {
        DeleteDrawn::UnderTheName => affordance.beside,
        DeleteDrawn::Alone => affordance.label,
    };
    let refusal = session
        .delete_refusal(node)
        .map(|refusal| crate::shown(&*refusal));
    losing(ui, "delete", (node, drawn), |ui| {
        gated(
            ui,
            egui::Button::new(label),
            refusal.as_deref(),
            affordance.hover.as_deref(),
        )
    })
}

/// **Where a [`delete_button`] is drawn**, which decides whether it
/// names its node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum DeleteDrawn {
    /// Under the node's own name and its status: `Delete` and its
    /// cost.
    UnderTheName,
    /// Where nothing beside it names the node: `Delete <name>`.
    Alone,
}

/// What an enabled re-point button says on hover.
const REPOINT_HOVER: &str = "every placement reading this source copies the selected body";

/// **A re-point button** ([`crate::frame::RepointButton`]): a named
/// source's row and a placement's "copy of" row both draw it, and it is
/// enabled exactly where the value holds an op, so neither row can draw
/// it live past the check the value asked ([`gated_button`]).
pub(crate) fn repoint_button(
    ui: &mut egui::Ui,
    button: crate::frame::RepointButton,
    ops: &mut Vec<SessionOp>,
) {
    let crate::frame::RepointButton { label, op } = button;
    let clicked = gated_button(
        ui,
        egui::Button::new(label).small(),
        op.as_ref().err().map(String::as_str),
        Some(REPOINT_HOVER),
    );
    if clicked && let Ok(op) = op {
        ops.push(op);
    }
}

/// **The two hand-written censuses about this module, re-derived.**
///
/// A count or a roster in prose is a measurement, and a measurement
/// owes something that goes red when it stops being true. Both rows
/// here read source text rather than behaviour, which is the point:
/// the subject IS the text.
#[cfg(test)]
mod roster_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    /// **The module doc's "there are eleven".**
    ///
    /// The rule it states — *a function that takes no
    /// `ui: &mut egui::Ui`* — is decidable from the file's own text,
    /// so the list is derived here and compared by NAME rather than
    /// by count: a helper added and a helper renamed are different
    /// edits to the doc, and a count cannot tell them apart.
    #[test]
    fn the_helpers_that_take_no_ui_are_the_ones_named_here() {
        let source = test_utils::source::code_only(include_str!("widgets.rs"));
        let mut found: Vec<&str> = Vec::new();
        let mut lines = source.lines().peekable();
        while let Some(line) = lines.next() {
            // Top-level items only: a `fn` inside a test module or a
            // nested walker is indented, and the doc's rule is about
            // the module's own surface.
            let Some(name) = line
                .strip_prefix("pub(crate) fn ")
                .or_else(|| line.strip_prefix("pub fn "))
                .or_else(|| line.strip_prefix("fn "))
                .map(|rest| rest.split(['(', '<']).next().unwrap_or(rest))
            else {
                continue;
            };
            let mut signature = line.to_owned();
            while !signature.trim_end().ends_with('{') {
                let Some(next) = lines.next() else { break };
                signature.push_str(next);
            }
            if !signature.contains("ui: &mut egui::Ui") {
                found.push(name);
            }
        }
        // The module doc's list, in its own order.
        let named = [
            "wrapped_in_region",
            "message_floor",
            "widest_number",
            "overrun",
            "column_left",
            "number_text",
            "number_field",
            "unit_choices",
            "install_number_formatter",
            "twin",
            "direction_args",
            "value_gesture",
            "free_move_gesture",
            "drag_ops",
            "drag_gesture_ops",
            "let_go_of_the_focused_edit",
            "clicked_away",
            "let_go_id",
            "hand_keyboard",
            "take_keyboard",
            "context_menu",
            "select_all",
            "type_over",
            "doors_context",
            "doors_width",
            "rest_of_the_line",
            "left_of_the_line",
            "goes_past",
            "button_width",
            "arrow_menu_width",
            "combo_width",
            "widest",
            "typed_count",
            "field_room",
            "fold",
            "doors_hover",
            "open_door",
            "hold_working_notation",
            "working_notation",
            "slot_field_key",
            "text_in_the_field",
            "untaken_slot",
            "entered",
            "under",
            "begins_at",
            "drops_driven",
            "closes_a_path",
        ];
        found.sort_unstable();
        let mut named_sorted = named;
        named_sorted.sort_unstable();
        assert_eq!(
            found,
            named_sorted,
            "the module doc names {} helpers that take no `ui`; the file has {}. \
             Update the doc's list (and its count) to what is here.",
            named.len(),
            found.len()
        );
    }

    /// **A picker is made here** ([`combo`]), which asks whether it fits
    /// beside the last thing in its row.
    ///
    /// *Breaks if* an `egui::ComboBox` is made anywhere else in the crate,
    /// or twice in this file.
    #[test]
    fn no_picker_bypasses_the_door() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let made: Vec<(std::path::PathBuf, usize)> = test_utils::source::rust_sources(&src)
            .into_iter()
            .map(|path| {
                let text = test_utils::source::code_only(
                    &std::fs::read_to_string(&path).expect("a source file"),
                );
                let made = text.matches("ComboBox::").count();
                (path, made)
            })
            .filter(|(_, made)| *made > 0)
            .collect();
        assert_eq!(made, [(src.join("widgets.rs"), 1)]);
    }

    /// **The roster of message call sites**, which
    /// `crates/viewer/README.md` states twice — once in the module
    /// table's `widgets` row and once in the *Where a MESSAGE wraps*
    /// paragraph, which enumerates them.
    ///
    /// Derived from the crate's own source, by the one spelling every
    /// call site uses: the qualified path, called — so a file that
    /// only measures the floor (`message_floor`) is not a message
    /// site. That spelling is what
    /// makes this mechanical, so a site that imported the name
    /// instead would be invisible here — which is why there is no
    /// such site and why this row's failure message says so.
    #[test]
    fn the_message_roster_is_what_the_crate_actually_calls() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut callers: Vec<String> = Vec::new();
        let mut stack = vec![src.clone()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("the crate's own source tree") {
                let path = entry.expect("a directory entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().is_none_or(|ext| ext != "rs") || path == src.join("widgets.rs")
                {
                    continue;
                }
                let text = test_utils::source::code_only(
                    &std::fs::read_to_string(&path).expect("a source file"),
                );
                if [
                    "widgets::message(",
                    "widgets::message_link(",
                    "widgets::message_toned(",
                ]
                .iter()
                .any(|call| text.contains(call))
                {
                    callers.push(
                        path.strip_prefix(&src)
                            .expect("a path under src")
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        callers.sort();
        assert_eq!(
            callers,
            [
                "app.rs",
                "app/leave.rs",
                "pane/create.rs",
                "pane/loft.rs",
                "pane/profile.rs",
                "pane/properties.rs",
                "pane/status.rs",
                "pane/view.rs"
            ],
            "the README's `widgets` table row and its *Where a MESSAGE wraps* \
             paragraph name these files; a call site that is not here, or one \
             that reached the name through a `use` rather than the qualified \
             path, makes both stale"
        );
    }

    /// **Every numeric field goes through [`super::number_field`].** A bare
    /// `egui::DragValue` spells its float with no unit and writes its own
    /// render back when a click leaves it
    /// (`field_tests::a_bare_field_writes_its_render_back_unmoved`); the
    /// door carries the unit and the echo veto. This file is the door's home and holds its
    /// harness's bare fields, so it is the one file not scanned. Code only,
    /// test modules included; `egui::Slider` is not matched (the crate has
    /// none).
    #[test]
    fn no_numeric_field_bypasses_the_door() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let bare: Vec<String> = test_utils::source::rust_sources(&src)
            .into_iter()
            .filter(|path| *path != src.join("widgets.rs"))
            .filter(|path| {
                let text = test_utils::source::code_only(
                    &std::fs::read_to_string(path).expect("a source file"),
                );
                text.contains("DragValue::new") || text.contains("DragValue::from_get_set")
            })
            .map(|path| path.display().to_string())
            .collect();
        assert!(
            bare.is_empty(),
            "a bare egui::DragValue outside widgets.rs; build it with widgets::number_field: {bare:?}"
        );
    }

    /// **Every menu goes through [`super::menu`] or
    /// [`super::context_menu`]**, but one: a profile step's, which stays
    /// open over the fields it may hold and says itself when it closes.
    #[test]
    fn no_menu_bypasses_the_door() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let bare: Vec<String> = test_utils::source::rust_sources(&src)
            .into_iter()
            .filter(|path| *path != src.join("widgets.rs"))
            .filter(|path| {
                let text = test_utils::source::code_only(
                    &std::fs::read_to_string(path).expect("a source file"),
                );
                let steps = usize::from(path.ends_with("pane/profile.rs"));
                text.contains(".menu_button(")
                    || text.contains(".context_menu(")
                    || text.contains("Popup::context_menu(")
                    || text.matches("Popup::menu(").count() != steps
            })
            .map(|path| path.display().to_string())
            .collect();
        assert!(
            bare.is_empty(),
            "a menu built outside widgets::menu and widgets::context_menu: {bare:?}"
        );
    }
}

/// **A menu by the keyboard**, in a menu and with a field in it.
#[cfg(test)]
mod menu_tests {
    use egui::Key;

    /// A menu holding a field and a menu, driven a key at a time.
    #[derive(Default)]
    struct Drawn {
        ctx: egui::Context,
        text: String,
        chosen: usize,
        /// Whether the menu, and the menu in it, are drawn.
        open: (bool, bool),
        ids: Vec<egui::Id>,
    }

    impl Drawn {
        fn frame(&mut self, events: Vec<egui::Event>) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600.0, 400.0),
                )),
                events,
                ..Default::default()
            };
            let ctx = self.ctx.clone();
            let mut output = ctx.run_ui(input, |ui| {
                (self.open, self.ids) = ((false, false), Vec::new());
                let button = super::menu(ui, "outer", |ui| {
                    self.open.0 = true;
                    self.ids.push(ui.text_edit_singleline(&mut self.text).id);
                    let inner = super::menu(ui, "inner", |ui| {
                        self.open.1 = true;
                        let entry = ui.button("entry");
                        self.chosen += usize::from(entry.clicked());
                        self.ids.push(entry.id);
                    });
                    self.ids.insert(1, inner.response.id);
                });
                self.ids.insert(0, button.response.id);
            });
            output.textures_delta.clear();
        }

        /// `key` pressed on control `at`: the menu, its field, the menu in
        /// it, and that one's entry.
        fn press(&mut self, at: usize, key: Key) {
            let id = self.ids[at];
            self.ctx.memory_mut(|memory| memory.request_focus(id));
            self.frame(Vec::new());
            for pressed in [true, false] {
                self.frame(vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }]);
            }
            self.frame(Vec::new());
        }
    }

    /// **A key closes a menu by picking, and by nothing else**: typing in
    /// its field leaves it, a menu in it opens and shuts over it, and an
    /// entry picked in that one closes both.
    #[test]
    fn a_key_closes_a_menu_only_by_picking_an_entry() {
        let mut drawn = Drawn::default();
        drawn.frame(Vec::new());
        drawn.press(0, Key::Enter);
        assert_eq!(drawn.open, (true, false), "opened");
        drawn.press(1, Key::Space);
        assert_eq!(drawn.open, (true, false), "typed in");
        drawn.press(2, Key::Enter);
        assert_eq!(drawn.open, (true, true), "the inner opened");
        drawn.press(2, Key::Enter);
        assert_eq!(drawn.open, (true, false), "the inner shut");
        drawn.press(2, Key::Enter);
        drawn.press(3, Key::Enter);
        assert_eq!((drawn.chosen, drawn.open), (1, (false, false)), "picked");
    }
}

/// **Where a message LANDS**, which is the whole of what [`message`]
/// changes: the same sentence, drawn in the same row, in a different
/// place.
///
/// Every row here measures one drive of a real `egui::Context` through
/// `crate::pane::headless::landed` — the region the caller laid out and
/// the rows the galley landed in, read off one frame, so an assertion
/// compares two numbers from the same layout rather than one number
/// against a remembered constant.
///
/// Each row measures what egui does WITHOUT this widget too. That
/// reading is not decoration: it is what says the assertion above it
/// can fail, and it is the one thing that would tell a reader the
/// widget had stopped being needed rather than stopped working.
///
/// **One row carries the weight**, and it is worth saying which:
/// `a_message_fills_the_region_it_is_given_rather_than_a_fixed_width`
/// is the only assertion here that a sentence laid out at a CONSTANT
/// width cannot satisfy. The others are all monotone the wrong way —
/// narrower is easier — so they hold the symptom and that one holds
/// the claim. The toolbar's own reading is in `app`, against the real
/// `toolbar_ui`.
#[cfg(test)]
pub(crate) mod message_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::{message, wrapped_in_region};
    use crate::pane::headless::SLACK;
    use eframe::egui;

    /// A refusal-length sentence: longer than [`REGION`] at the
    /// default text style, so a row that does not wrap it has to put
    /// it somewhere.
    const SENTENCE: &str = "loop 0 is not closed: its last row has to end at \"Start (close)\", the start of the loop it began";

    /// What stands where a badge, a jump button or a control would —
    /// so the message starts part-way along its row, which is the
    /// state both defects need.
    const PRECEDING: &str = "checks";

    /// Three region widths, all narrow on purpose: a pane docked
    /// beside a viewport is narrow, and the defect is about a sentence
    /// that does not fit. Each leaves the sentence more than
    /// [`super::message_floor`] after [`PRECEDING`], so these rows read the
    /// region and not the floor — [`BELOW_THE_FLOOR`] is the floor's.
    /// Three rather than one because
    /// [`a_message_fills_the_region_it_is_given_rather_than_a_fixed_width`]
    /// needs a region that VARIES — one width cannot tell a wrap at
    /// the region from a wrap at a constant.
    const REGIONS: [f32; 3] = [260.0, 330.0, 420.0];

    /// The region the single-width rows use.
    const REGION: f32 = REGIONS[1];

    /// The widest row of a laid-out galley — what the sentence
    /// actually asked the layout for.
    fn widest(rows: &[egui::Rect]) -> f32 {
        rows.iter()
            .map(egui::Rect::width)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    /// [`drawn_in`] at [`REGION`].
    fn drawn(wrapping: bool, draw: impl FnOnce(&mut egui::Ui)) -> (egui::Rect, Vec<egui::Rect>) {
        drawn_in(REGION, wrapping, draw)
    }

    /// One headless frame: a region `width` points wide, a widget
    /// already in the row, then `draw`. Answers with the region and
    /// with the rows [`SENTENCE`]'s galley landed in.
    fn drawn_in(
        width: f32,
        wrapping: bool,
        draw: impl FnOnce(&mut egui::Ui),
    ) -> (egui::Rect, Vec<egui::Rect>) {
        let region = core::cell::Cell::new(egui::Rect::NOTHING);
        let painted = crate::pane::headless::landed(|ui| {
            ui.allocate_ui(egui::vec2(width, 400.0), |ui| {
                region.set(ui.max_rect());
                let row = |ui: &mut egui::Ui| {
                    ui.label(PRECEDING);
                    draw(ui);
                };
                if wrapping {
                    ui.horizontal_wrapped(row);
                } else {
                    ui.horizontal(row);
                }
            });
        });
        let rows = painted
            .into_iter()
            .find(|landed| landed.text == SENTENCE)
            .expect("the sentence was painted")
            .rows;
        (region.get(), rows)
    }

    /// **The region it wraps at is the region it is IN**, and not a
    /// width of its own.
    ///
    /// The other rows here are all satisfied by a sentence laid out
    /// NARROWER than its region — "inside the region", "more than one
    /// line", "every line under the first" each get easier as the
    /// galley shrinks, so a `wrapped_in_region` that passed a literal
    /// would keep every one of them green. This is the row that
    /// cannot be answered by a constant: the widest line has to GROW
    /// with the region, across three regions, so no single number
    /// satisfies all three.
    ///
    /// It closes the other degradation too. A plain `ui.label` in a
    /// non-wrapping row is laid out at infinite width, which is also
    /// the same widest line in all three — the reading below, which
    /// is what says this row can fail.
    #[test]
    fn a_message_fills_the_region_it_is_given_rather_than_a_fixed_width() {
        let measured: Vec<(f32, f32)> = REGIONS
            .iter()
            .map(|&width| {
                let (region, rows) = drawn_in(width, false, |ui| {
                    message(ui, SENTENCE);
                });
                let past = rows
                    .iter()
                    .map(|row| row.right() - region.right())
                    .fold(f32::NEG_INFINITY, f32::max);
                assert!(
                    past <= SLACK,
                    "a {width}-point region still holds the sentence \
                     ({past} points past, rows {rows:?})"
                );
                (width, widest(&rows))
            })
            .collect();
        for pair in measured.windows(2) {
            let ((narrow, at_narrow), (wide, at_wide)) = (pair[0], pair[1]);
            assert!(
                at_wide > at_narrow + SLACK,
                "the sentence's widest line grows with the region it is \
                 laid out in: {at_narrow} points at {narrow}, {at_wide} at \
                 {wide} — a wrap at a fixed width reads the same number twice"
            );
        }

        let plain: Vec<f32> = REGIONS
            .iter()
            .map(|&width| {
                let (_, rows) = drawn_in(width, false, |ui| {
                    ui.label(SENTENCE);
                });
                widest(&rows)
            })
            .collect();
        assert!(
            plain.windows(2).all(|pair| pair[0] == pair[1]),
            "and a plain label's widest line does NOT move with the region \
             — it is laid out at infinite width in all three, which is the \
             reading that says the assertion above can fail ({plain:?})"
        );
    }

    /// **And it wraps at the width a reader can SEE**, inside the
    /// scroll container every chrome pane is drawn in.
    ///
    /// `app::ViewerBehavior::pane` wraps each chrome pane in
    /// `egui::ScrollArea::both()` with `auto_shrink` off on both axes,
    /// so a pane's rows are horizontally scrollable — and a widget
    /// that laid a sentence out at the CONTENT width would wrap at a
    /// width nobody is looking at, or not at all, and answer this
    /// unit's symptom with a scrollbar. egui hands its inner `Ui` the
    /// visible size rather than an infinite one, on the stated ground
    /// that wrapping text beats a horizontal scrollbar; this is the
    /// reading that says so, because it is egui's choice and not this
    /// crate's. That holds above [`super::message_floor`], which [`REGION`]
    /// is; below it the scrollbar IS the answer, and
    /// [`below_the_floor_a_message_stops_narrowing`] is that row.
    #[test]
    fn a_message_in_a_scrolled_pane_wraps_at_the_width_the_reader_can_see() {
        let region = core::cell::Cell::new(egui::Rect::NOTHING);
        let painted = crate::pane::headless::landed(|ui| {
            ui.allocate_ui(egui::vec2(REGION, 400.0), |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        region.set(ui.clip_rect());
                        ui.horizontal(|ui| {
                            ui.label(PRECEDING);
                            message(ui, SENTENCE);
                        });
                    });
            });
        });
        let rows = painted
            .into_iter()
            .find(|landed| landed.text == SENTENCE)
            .expect("the sentence was painted")
            .rows;
        let region = region.get();
        let past = rows
            .iter()
            .map(|row| row.right() - region.right())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            past <= SLACK,
            "no line of the message reaches past what the scroll area \
             shows ({past} points past, visible {region:?}, rows {rows:?})"
        );
        assert!(
            rows.len() > 1,
            "and it did have to wrap to manage it: {rows:?}"
        );
    }

    /// **A message in an ordinary row stays inside it.**
    ///
    /// The first of the two things a reader sees: egui lays a label out
    /// at infinite width in a non-wrapping horizontal layout, so a
    /// sentence longer than the pane is drawn past its right-hand edge.
    #[test]
    fn a_message_in_a_row_wraps_inside_the_row_rather_than_running_past_it() {
        let (region, rows) = drawn(false, |ui| {
            message(ui, SENTENCE);
        });
        let past = rows
            .iter()
            .map(|row| row.right() - region.right())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            past <= SLACK,
            "no line of the message reaches past the region's right edge \
             ({past} points past, region {region:?}, rows {rows:?})"
        );
        assert!(
            rows.len() > 1,
            "the fixture has to be longer than the region, or this row is \
             not about wrapping: {rows:?}"
        );

        let (region, plain) = drawn(false, |ui| {
            ui.label(SENTENCE);
        });
        assert!(
            plain[0].right() > region.right() + SLACK,
            "and a plain label in the same row does run past it — the \
             reading that says the row above can fail (plain {:?}, region \
             {region:?})",
            plain[0]
        );
    }

    /// **A message in a WRAPPING row begins every line in the same
    /// place.**
    ///
    /// The second thing a reader sees, and the toolbar's own: egui
    /// starts a wrapped label beside the widget before it and puts
    /// every line after the first at the left edge of the containing
    /// region — for a top panel, the left edge of the window.
    #[test]
    fn a_message_in_a_wrapping_row_begins_every_line_in_the_same_place() {
        let (_, rows) = drawn(true, |ui| {
            message(ui, SENTENCE);
        });
        assert!(
            rows.len() > 1,
            "the fixture has to be longer than the region, or this row is \
             not about wrapping: {rows:?}"
        );
        let first = rows[0].left();
        let stray = rows
            .iter()
            .map(|row| (row.left() - first).abs())
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            stray <= SLACK,
            "every line of the message begins under the first \
             ({stray} points of drift across {rows:?})"
        );

        let (region, plain) = drawn(true, |ui| {
            ui.label(SENTENCE);
        });
        assert!(
            plain[0].left() > plain[1].left() + SLACK,
            "and a plain label in the same row does not — its second line \
             begins left of its first ({plain:?})"
        );
        assert!(
            (plain[1].left() - region.left()).abs() <= SLACK,
            "all the way back at the region's own left edge, which for the \
             toolbar is the window's ({:?} vs {region:?})",
            plain[1]
        );
    }

    /// Two regions narrower than any floor a readable body font
    /// gives: a pane squeezed beside the viewport, and the ribbon
    /// row's own measurement.
    const BELOW_THE_FLOOR: [f32; 2] = [40.0, 90.0];

    /// **Below the floor a message stops narrowing**, and the scroll
    /// area it is drawn in offers the rest.
    ///
    /// Two regions under the floor lay the sentence out alike — the
    /// same rows, as wide as each other and wider than either region —
    /// and it still wraps, because the floor is a width and not an
    /// `Extend`. Without the floor the two regions give two different
    /// ribbons, which is the reading that says the first assertion can
    /// fail.
    #[test]
    fn below_the_floor_a_message_stops_narrowing() {
        let [narrow, wide] = BELOW_THE_FLOOR.map(|width| {
            drawn_in(width, false, |ui| {
                message(ui, SENTENCE);
            })
        });
        assert_eq!(
            narrow.1, wide.1,
            "the sentence lands in the same rows at {} and {} points",
            BELOW_THE_FLOOR[0], BELOW_THE_FLOOR[1]
        );
        assert!(
            widest(&wide.1) > wide.0.width() + SLACK,
            "and wider than the region, which is what the pane scrolls to \
             ({:?} in {:?})",
            wide.1,
            wide.0
        );
        assert!(
            wide.1.len() > 1,
            "and it still wraps, at the floor: {:?}",
            wide.1
        );
    }

    /// Numbers at the widest a told number is written
    /// (`geom_core::WIDEST_NUMBER`, which `-1.2345678901234567e-300`
    /// reaches): the top of the type both ways, long decimal
    /// spellings, the small end's three-digit exponents, and the
    /// non-finite spellings.
    const WIDEST_NUMBERS: [f64; 10] = [
        f64::MAX,
        -f64::MAX,
        1e21,
        -1e20,
        -1.2345678901234567e-300,
        -f64::MIN_POSITIVE,
        -5e-324,
        f64::NAN,
        f64::NEG_INFINITY,
        -8888888888888888.0,
    ];

    /// The fonts a message can be drawn in here: the body font, and a
    /// monospace one through a context-wide style override — where every
    /// glyph is one width, so the widest spelling is the one with the
    /// most characters.
    const STYLES: [Option<egui::TextStyle>; 2] = [None, Some(egui::TextStyle::Monospace)];

    /// Display scales a glyph's position is snapped at: each moves where
    /// the pixel grid falls under a line, so a line that ends past its
    /// advances at one scale may not at another. `1.01` and `1.19` are
    /// two where the monospace top-of-type spelling ends past its
    /// twenty-three advances (by 0.09 and 0.08 points, measured).
    const SCALES: [f32; 6] = [1.0, 1.01, 1.19, 1.5, 2.0, 3.0];

    /// **[`super::widest_number`] holds every number `readout` renders**,
    /// on one line, in both fonts and at every scale — read off where
    /// epaint put the last glyph, which is the edge a line break is
    /// decided against.
    #[test]
    fn the_widest_number_holds_every_number_readout_renders() {
        for scale in SCALES {
            for style in STYLES {
                let ctx = egui::Context::default();
                ctx.set_pixels_per_point(scale);
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    ui.style_mut().override_text_style = style.clone();
                    let font = egui::FontSelection::Default.resolve(ui.style());
                    let bound = super::widest_number(ui, &font);
                    for value in WIDEST_NUMBERS {
                        let spelling =
                            crate::readout::bare(value, pncad::quantity::UnitQuantity::Length);
                        let galley = egui::WidgetText::from(spelling.as_str()).into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            egui::FontSelection::Default,
                        );
                        let end = galley.rows[0]
                            .glyphs
                            .last()
                            .map_or(0.0, egui::epaint::text::Glyph::max_x);
                        assert!(
                            end <= bound,
                            "{spelling} ends at {end} points in {style:?} at scale \
                             {scale}, past the {bound}-point bound"
                        );
                    }
                });
                output.textures_delta.clear();
            }
        }
    }

    /// **A line never breaks inside a number `readout` renders**, in a
    /// region below the floor, in either font.
    ///
    /// The number is the widest there is and carries a sign, a point
    /// and an `e` — each a place epaint breaks a word at when it has no
    /// space to break at. It starts a line (the sentence before it is
    /// too long to share one with it), which is the case where the
    /// overflow ending that line fires on the space AFTER the number.
    #[test]
    fn a_line_never_breaks_inside_a_number_readout_renders() {
        let number = crate::readout::bare(-f64::MAX, pncad::quantity::UnitQuantity::Length);
        assert!(
            ['-', '.', 'e'].iter().all(|glyph| number.contains(*glyph)),
            "the fixture carries every glyph epaint could break at: {number}"
        );
        let text = format!("the offset the solver was handed was {number} mm and it refused");
        for style in STYLES {
            let rows = core::cell::RefCell::new(Vec::new());
            crate::pane::headless::landed(|ui| {
                ui.style_mut().override_text_style = style.clone();
                ui.allocate_ui(egui::vec2(BELOW_THE_FLOOR[0], 400.0), |ui| {
                    let galley = wrapped_in_region(ui, text.as_str());
                    rows.borrow_mut().extend(
                        galley.rows.iter().map(|row| {
                            row.glyphs.iter().map(|glyph| glyph.chr).collect::<String>()
                        }),
                    );
                });
            });
            let rows = rows.into_inner();
            assert!(
                rows.iter().any(|row| row.contains(&number)),
                "one line holds the whole number in {style:?}: {rows:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::{
        ProbeOps, drag_gesture_ops, free_move_gesture, number_field, value_gesture, vec3_row_ops,
    };
    use crate::session::{SessionOp, ValueGestureName};
    use eframe::egui;
    use pncad::document::{LineMove, RecipeNodeId, SlotId};

    const NODE: RecipeNodeId = RecipeNodeId::new(0, 7);

    /// Every character outside ASCII that `text` writes outside a
    /// comment, as itself or as a `\u{…}` escape, with the spelling it is
    /// written in. Each line is lexed alone, and only a line that may hold
    /// one, so the sweep stays quick.
    fn written_glyphs(text: &str) -> Vec<(char, String)> {
        text.lines()
            .filter(|line| !line.is_ascii() || line.contains("\\u{"))
            .map(test_utils::source::code_and_literals)
            .flat_map(|line| {
                let escapes = line.match_indices("\\u{").filter_map(|(at, _)| {
                    let code = line[at + 3..].split('}').next()?;
                    let glyph = u32::from_str_radix(&code.replace('_', ""), 16).ok()?;
                    Some((char::from_u32(glyph)?, format!("\\u{{{code}}}")))
                });
                line.chars()
                    .filter(|glyph| !glyph.is_ascii())
                    .map(|glyph| (glyph, glyph.to_string()))
                    .chain(escapes)
                    .collect::<Vec<_>>()
            })
            .filter(|(glyph, _)| !glyph.is_ascii() && !glyph.is_control())
            .collect()
    }

    /// **Every glyph the app writes is in the fonts it ships**: each
    /// character of a string or a character constant this crate writes,
    /// and of the crates whose refusals and names it shows, asked of
    /// egui's own fonts. A glyph in none of them is drawn as an empty box,
    /// and nothing reports it. Only a file that writes one the fonts lack
    /// is read as Rust, to tell its literals from its comments and tests.
    #[test]
    fn every_glyph_written_is_in_the_bundled_fonts() {
        use std::collections::BTreeSet;
        let crates = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("..");
        let sources = SPEAKING.map(|name| (name, crates.join(name).join("src")));
        let written: BTreeSet<(char, String)> = sources
            .iter()
            .flat_map(|(_, src)| test_utils::source::rust_sources(src))
            .flat_map(|path| {
                written_glyphs(&std::fs::read_to_string(path).expect("a readable source"))
            })
            .collect();
        assert!(
            written.contains(&('☰', crate::app::GLYPH_HANDLE.to_owned())),
            "premise: the sweep reads the constants: {written:?}"
        );
        let mut missing = Vec::new();
        crate::pane::headless::landed_after(1, |ui| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            let held =
                |glyph: char| ui.fonts_mut(|fonts| fonts.has_glyphs(&font, &glyph.to_string()));
            assert!(!held('\u{25be}'), "premise: a missing glyph is found out");
            missing = written
                .iter()
                .filter(|(glyph, _)| !held(*glyph) && *glyph != JOIN)
                .map(|(_, spelling)| spelling.as_str())
                .collect();
        });
        let writes_one = |text: &str| {
            let written = written_glyphs(text);
            (written.iter()).any(|(_, spelling)| missing.contains(&spelling.as_str()))
        };
        let boxes: Vec<String> = sources
            .iter()
            .flat_map(|(name, src)| {
                test_utils::source::production_literal_sites_among(src, &missing, &writes_one)
                    .into_iter()
                    .map(move |site| format!("{name}/{site}"))
            })
            .filter(|site| !ONLY_READ.iter().any(|file| site.starts_with(file)))
            .collect();
        assert!(
            boxes.is_empty(),
            "drawn as an empty box, of {missing:?}: {boxes:#?}"
        );
    }

    /// The files whose glyphs are only read, never said: the characters a
    /// label may not hold.
    const ONLY_READ: [&str; 1] = ["editor-core/label.rs:"];

    /// The sweep reads a glyph in each way the code can write one.
    #[test]
    fn the_glyph_sweep_reads_every_way_one_is_written() {
        let missed: Vec<&str> = [
            r#"let a = "a → b";"#,
            r#"let a = "\u{2192}";"#,
            r#"let a = "\u{21_92}";"#,
            r#"let a = "press '→' now";"#,
            r#"text.push('→');"#,
            r#"const ARROW: char = '\u{2192}';"#,
        ]
        .into_iter()
        .filter(|source| {
            !written_glyphs(source)
                .iter()
                .any(|(glyph, _)| *glyph == '→')
        })
        .collect();
        assert!(missed.is_empty(), "written, and not swept: {missed:#?}");
    }

    /// The sign of the join in the code's own notes, said only where an
    /// invariant broke and the app stops.
    const JOIN: char = '⊔';

    /// The crates whose words the app shows: its own, and those whose
    /// refusals, names and units it says as they are. The geometry
    /// kernel's own notes write mathematics the fonts do not hold
    /// (`work/ux/a-kernel-refusal-writes-glyphs-the-viewer-cannot-draw.md`).
    const SPEAKING: [&str; 5] = ["viewer", "editor-core", "profile", "quantity", "pncad"];

    /// **A count field steps by one**: `egui` moves a focused field by
    /// one tick per arrow key and then rounds an integer field to a
    /// whole number, so the count tick is what the keyboard can reach.
    /// Red at any tick below one half, which rounds the step away and
    /// leaves the field where it was.
    #[test]
    fn a_count_field_steps_by_one_at_the_keyboard() {
        let ctx = egui::Context::default();
        let mut count: i64 = 3;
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
                let key = egui::Id::new("count");
                let of = super::CountOf::Instance(None);
                let mut kept = super::Refused::default();
                let door = super::CountDoor::nameless(&mut kept);
                let _said =
                    super::count_field(ui, door, (key, &of), None, &mut count, 0..=i64::MAX);
            });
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
        frame(vec![key(egui::Key::Tab)]);
        frame(vec![key(egui::Key::ArrowUp)]);
        frame(vec![key(egui::Key::Enter)]);
        assert_eq!(count, 4, "one arrow key is one more instance");
    }

    /// How many Tab/ArrowUp pairs the row spends looking for the
    /// focus. A budget rather than a count: which step the focus
    /// reaches a second component on is egui's Tab order, not this
    /// crate's, and pinning it would make the row a reading of egui's
    /// traversal instead of of this chrome's ops.
    const TAB_BUDGET: usize = 8;

    /// Which gesture vocabulary the field under test is wired with.
    ///
    /// The two the panel drags are mapped by the same function, so a
    /// rule about the mapping is a rule about both, and a row that
    /// drove only one would be reading half of what it claims.
    #[derive(Clone, Copy)]
    enum Vocabulary {
        /// The free-move probe's display triple, through
        /// [`vec3_row_ops`] — `crate::pane::properties`'s
        /// `instance_ui`, which wires its three components as ONE
        /// gesture.
        FreeMove,
        /// The value gesture's three components, each a document slot of
        /// its own, through [`drag_gesture_ops`] directly —
        /// `crate::pane::properties`'s `slot_value_ui`, which reads its
        /// own text and so does not want the typed arm.
        Slot,
    }

    struct Probe {
        ctx: egui::Context,
        vocabulary: Vocabulary,
        mm: [f64; 3],
        /// The whole row's rect, which is what the two vocabularies
        /// share: the free-move arm draws its three boxes inside
        /// [`vec3_row_ops`] and hands back no per-box response, so a
        /// pointer aims at the row and [`Probe::aim`] picks the box.
        row: egui::Rect,
    }

    impl Probe {
        fn new() -> Self {
            Self::of(Vocabulary::FreeMove)
        }

        fn of(vocabulary: Vocabulary) -> Self {
            Self {
                ctx: egui::Context::default(),
                vocabulary,
                mm: [0.0; 3],
                row: egui::Rect::NOTHING,
            }
        }

        /// Where to press for the FIRST of the row's three boxes: the
        /// middle of its first third, the boxes being three of a size.
        /// Which box the pointer takes does not matter to the rules
        /// below — that the keyboard can reach a different one does.
        fn aim(&self) -> egui::Pos2 {
            self.row.left_center() + egui::vec2(self.row.width() / 6.0, 0.0)
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<SessionOp> {
            let mut ops = Vec::new();
            let ctx = self.ctx.clone();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let mm = &mut self.mm;
            let row = &mut self.row;
            let ops_ref = &mut ops;
            let vocabulary = self.vocabulary;
            let mut output = ctx.run_ui(input, |ui| {
                let laid_out = ui.horizontal(|ui| match vocabulary {
                    Vocabulary::FreeMove => {
                        let frame_of = |mm: [f64; 3]| {
                            editor_core::test_support::shift(mm.map(|v| v * 1.0e-3)).into()
                        };
                        let ProbeOps { gesture, typed } = free_move_gesture(NODE, frame_of);
                        let writing = crate::forms::FieldWriting::of(
                            pncad::document::Dimension::Length,
                            None,
                            crate::props::Notation::CANONICAL.with(pncad::quantity::MM.def()),
                        );
                        // Each box over the value its float of a
                        // millimetre stands for, through the one door.
                        let over = mm.map(|v| {
                            crate::props::shown_value(writing.unit, writing.authored(v))
                                .expect("millimetres name a dragged value")
                        });
                        vec3_row_ops(ui, writing, (mm, over), gesture, typed, ops_ref);
                    }
                    Vocabulary::Slot => {
                        // Three numbers, three SLOTS, three
                        // gestures: the value drag's identity is the
                        // field, so each box spells its own triple and
                        // the sibling case is refused at the door
                        // (`gesture_table.rs`'s
                        // `a_drag_on_another_field_cannot_steer_the_open_one`).
                        for (axis, component) in mm.iter_mut().enumerate() {
                            let over = crate::props::FieldNumber::bare(*component);
                            let widget = ui.add(number_field(
                                component,
                                crate::forms::FieldWriting::millimetres(),
                                over,
                            ));
                            let slot = SlotId::AxisLine(LineMove::ALL[axis]);
                            drag_gesture_ops(
                                &widget,
                                *component,
                                value_gesture(ValueGestureName::Slot { node: NODE, slot }),
                                ops_ref,
                            );
                        }
                    }
                });
                *row = laid_out.response.rect;
            });
            output.textures_delta.clear();
            ops
        }

        fn key(&mut self, key: egui::Key) -> Vec<SessionOp> {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }])
        }
    }

    /// What each operation DOES to the gesture, with the vocabulary
    /// that spells it dropped: the rules below are about the shape of
    /// the triple, and reading them off the variant names would make
    /// each row a row about one vocabulary.
    fn kind(op: &SessionOp) -> &'static str {
        match op {
            SessionOp::BeginFreeMove { .. } | SessionOp::BeginGesture { .. } => "begin",
            SessionOp::PreviewFreeMove { .. } | SessionOp::PreviewGesture { .. } => "preview",
            SessionOp::CommitFreeMove { .. } | SessionOp::CommitGesture { .. } => "commit",
            SessionOp::CancelFreeMove | SessionOp::CancelGesture => "cancel",
            _ => "other",
        }
    }

    /// Lay the field out, then open a drag on its x component: the
    /// press and the move that makes `egui` call it a drag rather than
    /// a click.
    fn open_a_drag(probe: &mut Probe) {
        // Two frames: egui interacts against the PREVIOUS frame's
        // widget rects, so nothing is hittable until one has been laid
        // out.
        probe.frame(Vec::new());
        probe.frame(Vec::new());
        let x = probe.aim();
        probe.frame(vec![egui::Event::PointerMoved(x)]);
        probe.frame(vec![egui::Event::PointerButton {
            pos: x,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }]);
        let opened = probe.frame(vec![egui::Event::PointerMoved(x + egui::vec2(40.0, 0.0))]);
        assert_eq!(
            opened.iter().map(kind).collect::<Vec<_>>(),
            ["begin", "preview"],
            "the pointer drag opens a gesture and holds it open"
        );
    }

    /// **A keyboard bump on a sibling component STEERS the held drag**
    /// rather than opening a second probe under it.
    ///
    /// The probe field is three `DragValue`s over one instance, and a
    /// pointer holds at most one of them: egui carries `dragged`,
    /// `drag_started` and `drag_stopped` as a single `Option<Id>` each,
    /// so no second pointer and no touch can open a second drag. The
    /// keyboard is the other hand. A `DragValue` enters edit mode the
    /// moment it takes focus and answers the arrow keys there, so Tab
    /// and ArrowUp change a component nobody is pointing at.
    ///
    /// The instance has one probe and all three components drive it,
    /// so that keystroke belongs to the gesture already open —
    /// [`vec3_row_ops`] maps the row once and the frame it previews is
    /// composed from all three, so the bump arrives as a preview
    /// carrying the pointer's component and the keyboard's together.
    ///
    /// Every frame after the press below carries keyboard events only,
    /// so the drag opened by the pointer is in flight at each of them:
    /// the assertion that nothing but previews is emitted is what says
    /// so in the ops themselves.
    ///
    /// Where it goes red: spell the triple per box again and the
    /// sibling bump takes the typed arm instead — a begin the open
    /// probe refuses `FreeMoveInFlight`, a preview that overwrites the
    /// pointer's frame, and a commit that lands it and closes the
    /// probe the pointer is still holding, leaving the user a refusal
    /// describing a state its own batch destroyed.
    #[test]
    fn a_keyboard_bump_steers_the_held_drag_rather_than_beginning_a_second_probe() {
        let mut probe = Probe::new();
        open_a_drag(&mut probe);
        let held = probe
            .mm
            .iter()
            .position(|component| *component != 0.0)
            .expect("the pointer drag moved the component it is holding");

        let mut emitted: Vec<&'static str> = Vec::new();
        let mut steered: Option<pncad::geom_core::RigidMotion<f64>> = None;
        // Tab walks the focus over the three components and the
        // surrounding chrome; the bound is a budget, not a measurement
        // of where the focus lands on any particular step.
        for _ in 0..TAB_BUDGET {
            emitted.extend(probe.key(egui::Key::Tab).iter().map(kind));
            let bumped = probe.key(egui::Key::ArrowUp);
            emitted.extend(bumped.iter().map(kind));
            if let Some(frame) = bumped.iter().find_map(|op| match op {
                SessionOp::PreviewFreeMove { frame, .. } => frame.motion().ok(),
                _ => None,
            }) && frame
                .origin()
                .to_array()
                .iter()
                .enumerate()
                .any(|(axis, moved)| axis != held && *moved != 0.0)
            {
                steered = Some(frame);
                break;
            }
        }
        let steered =
            steered.expect("a keyboard bump reaches a component the pointer is not holding");
        assert!(
            !emitted.contains(&"begin")
                && !emitted.contains(&"commit")
                && !emitted.contains(&"cancel"),
            "the keyboard drives the open gesture and neither opens nor ends one; the \
             frames under the held drag carried {emitted:?}"
        );
        assert!(
            steered.origin().to_array()[held] != 0.0,
            "and what it previews is the WHOLE frame — the pointer's own component is \
             still in it, at {:?}",
            steered.origin().to_array()
        );
    }

    /// **And with no drag open the same keystroke still spells the
    /// whole triple**, which is the half the rule above must not buy.
    ///
    /// A typed value is one committed display value and needs its own
    /// begin and its own commit: deleting the typed arm, or guarding
    /// it on anything wider than *is this gesture already open*, would
    /// satisfy the row above by making the field unusable from the
    /// keyboard alone.
    #[test]
    fn a_keyboard_bump_with_no_drag_open_still_spells_the_whole_triple() {
        let mut probe = Probe::new();
        probe.frame(Vec::new());
        probe.frame(Vec::new());
        let mut bumped: Vec<SessionOp> = Vec::new();
        for _ in 0..TAB_BUDGET {
            probe.key(egui::Key::Tab);
            bumped = probe.key(egui::Key::ArrowUp);
            if !bumped.is_empty() {
                break;
            }
        }
        assert_eq!(
            bumped.iter().map(kind).collect::<Vec<_>>(),
            ["begin", "preview", "commit"],
            "no pointer anywhere, so the keystroke is a whole gesture of its own"
        );
    }

    /// **Escape abandons a free-move probe rather than landing it.**
    ///
    /// `egui` aborts a drag on Escape and on nothing else, by clearing
    /// the dragged widget — so the abort reaches
    /// [`drag_gesture_ops`] as a `drag_stopped` frame, indistinguishable
    /// from a release unless the key is read. The two ends of a drag
    /// mean opposite things, and this is the one that means abandon.
    ///
    /// It is also the ONLY abandon a user has while the button is
    /// still down: [`crate::session::DocSession::cancel_doors`] puts
    /// *"Cancel free-move"* in the toolbar, and reaching a toolbar
    /// control costs the pointer release that lands the frame.
    ///
    /// Where it goes red: drop the Escape branch and the probed frame
    /// is committed into `DisplayState::moved` by the key every other
    /// control in this chrome spells *abandon*.
    #[test]
    fn escape_abandons_a_free_move_drag_instead_of_landing_it() {
        let mut probe = Probe::of(Vocabulary::FreeMove);
        open_a_drag(&mut probe);
        assert_eq!(
            probe
                .key(egui::Key::Escape)
                .iter()
                .map(kind)
                .collect::<Vec<_>>(),
            ["cancel"],
            "the abort ends the probe, and ends it the way the user asked"
        );
    }

    /// The same reading on the OTHER drag the panel maps, because it
    /// is the same function: a value gesture's release arm is
    /// [`drag_gesture_ops`]' release arm.
    ///
    /// The stake is larger here rather than smaller. A free-move
    /// commit lands a display frame no history holds; a value-gesture
    /// commit reaches the DOCUMENT — one applied edit and one undo
    /// step for a gesture the user asked to throw away.
    #[test]
    fn escape_abandons_a_value_drag_instead_of_committing_it() {
        let mut probe = Probe::of(Vocabulary::Slot);
        open_a_drag(&mut probe);
        assert_eq!(
            probe
                .key(egui::Key::Escape)
                .iter()
                .map(kind)
                .collect::<Vec<_>>(),
            ["cancel"],
            "the abort ends the drag without an edit behind it"
        );
    }

    /// **And the ordinary end is still a commit**, at both doors: the
    /// rule above is about which end happened, not about ending a drag
    /// quietly. A release that committed nothing would lose exactly
    /// the work the rule above exists to protect.
    #[test]
    fn releasing_the_pointer_still_commits_both_gestures() {
        for vocabulary in [Vocabulary::FreeMove, Vocabulary::Slot] {
            let mut probe = Probe::of(vocabulary);
            open_a_drag(&mut probe);
            let released = probe.frame(vec![egui::Event::PointerButton {
                pos: probe.aim() + egui::vec2(40.0, 0.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }]);
            assert_eq!(
                released.iter().map(kind).collect::<Vec<_>>(),
                ["commit"],
                "a released drag lands what it previewed"
            );
        }
    }

    /// **Every operation one drag emits names the SAME gesture.**
    ///
    /// The concept both vocabularies are spellings of is
    /// [`crate::session::GestureName`], and this is the row that says a
    /// control cannot drive two: the four operations are minted from
    /// one name ([`value_gesture`], [`free_move_gesture`]) rather than
    /// written per operation, so a preview cannot land in one field and
    /// a commit in another.
    ///
    /// Driven through the real widget rather than off the constructor,
    /// because what is being asserted is what a pointer causes: the
    /// press, the move and the release each emit through
    /// [`drag_gesture_ops`], and it is their ops that are read back.
    /// Both vocabularies, because one mapping serves both.
    #[test]
    fn every_operation_one_drag_emits_names_the_same_gesture() {
        for vocabulary in [Vocabulary::FreeMove, Vocabulary::Slot] {
            let mut probe = Probe::of(vocabulary);
            probe.frame(Vec::new());
            probe.frame(Vec::new());
            let x = probe.aim();
            probe.frame(vec![egui::Event::PointerMoved(x)]);
            let mut emitted = probe.frame(vec![egui::Event::PointerButton {
                pos: x,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }]);
            emitted.extend(probe.frame(vec![egui::Event::PointerMoved(x + egui::vec2(40.0, 0.0))]));
            emitted.extend(probe.frame(vec![egui::Event::PointerButton {
                pos: x + egui::vec2(40.0, 0.0),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }]));
            assert_eq!(
                emitted.iter().map(kind).collect::<Vec<_>>(),
                ["begin", "preview", "commit"],
                "the drag this row reads back"
            );
            let named: Vec<_> = emitted
                .iter()
                .filter_map(SessionOp::names_gesture)
                .collect();
            assert_eq!(named.len(), emitted.len(), "an operation named no gesture");
            assert!(
                named.windows(2).all(|pair| pair[0] == pair[1]),
                "one drag drove more than one gesture: {named:?}"
            );
        }
    }

    /// **The TYPED arm names the same gesture the drag does**, and it
    /// is a separate row because it is a separate spelling.
    ///
    /// A keystroke with no pointer anywhere emits a whole
    /// begin/preview/commit of its own
    /// ([`a_keyboard_bump_with_no_drag_open_still_spells_the_whole_triple`]),
    /// and that triple is handed to [`drag_ops`] beside the drag's
    /// four rather than inside them. So the drag row above cannot see
    /// it, and a probe whose typed arm named a neighbouring instance
    /// would commit a frame onto a part the user never touched, in
    /// silence.
    ///
    /// Only the free-move vocabulary: the value drag's typed arm is
    /// `SetSlot` or `SetVariable`, a direct edit that drives no gesture
    /// and names none.
    #[test]
    fn the_typed_arm_names_the_gesture_the_drag_does() {
        let mut probe = Probe::of(Vocabulary::FreeMove);
        probe.frame(Vec::new());
        probe.frame(Vec::new());
        let mut bumped: Vec<SessionOp> = Vec::new();
        for _ in 0..TAB_BUDGET {
            probe.key(egui::Key::Tab);
            bumped = probe.key(egui::Key::ArrowUp);
            if !bumped.is_empty() {
                break;
            }
        }
        assert_eq!(
            bumped.iter().map(kind).collect::<Vec<_>>(),
            ["begin", "preview", "commit"],
            "the typed triple this row reads back"
        );
        let named: Vec<_> = bumped.iter().filter_map(SessionOp::names_gesture).collect();
        assert_eq!(named.len(), bumped.len(), "an operation named no gesture");
        assert!(
            named.windows(2).all(|pair| pair[0] == pair[1]),
            "the typed triple drove more than one gesture: {named:?}"
        );
        let drawn = free_move_gesture(NODE, |mm: [f64; 3]| {
            editor_core::test_support::shift(mm).into()
        })
        .gesture
        .commit
        .names_gesture();
        assert_eq!(
            named.first(),
            drawn.as_ref(),
            "the typed triple names an instance the row is not drawing"
        );
    }
}

/// **What a numeric field says, and what saying it commits.**
///
/// [`super::number_text`] is a render, so the rows over it are a table;
/// the row that matters is not, because the defect is that the render
/// is ALSO the text a click-in and a click-away hands back to the
/// document, and only driving the real widget says whether it is.
#[cfg(test)]
mod field_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::{install_number_formatter, number_field, number_text};
    use eframe::egui;
    use pncad::document::RecipeNodeId;

    /// **Every text a frame painted** — what a person actually reads
    /// off the row.
    ///
    /// A rule about what a field SHOWS is answered by the shapes and
    /// by nothing else: a row that read the value back out of the
    /// harness would pass unchanged over a field rendering `inf`
    /// beside it, which is the whole of what
    /// [`a_form_field_is_not_drawn_for_a_value_its_notation_cannot_name`]
    /// is about.
    pub(super) fn painted_texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn walk(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::epaint::Shape::Vec(nested) => {
                    for shape in nested {
                        walk(shape, out);
                    }
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in shapes {
            walk(&clipped.shape, &mut out);
        }
        out
    }

    /// **A bare field's text is its value's exact spelling**, and the
    /// toolkit's own spelling is not consulted: 40 nm in millimetres is
    /// `0.000` to `egui` over the range a length field is handed, and
    /// zero is `0.0`.
    #[test]
    fn a_bare_field_spells_its_value_exactly() {
        for (value, text) in [
            (1.6e-3_f64, "0.0016"),
            (4.0e-5, "0.00004"),
            (-4.0e-5, "-0.00004"),
            (1.0e-11, "0.00000000001"),
            (0.0, "0"),
            (1024.5, "1024.5"),
            (1_234.567_890_123_456_7, "1234.5678901234567"),
            (2.5e17, "250000000000000000"),
            // A count is a bare number whose value is an integer.
            (3.0, "3"),
            (-12.0, "-12"),
            (1.0e24, "1000000000000000000000000"),
        ] {
            assert_eq!(number_text(value), text, "the field's text for {value}");
        }
    }

    /// **No bare field's text is in exponent form, and every one is
    /// its value to the bit**, from the least subnormal to the top of
    /// the type — so the band below `1e-4` and the band past `1e16`,
    /// where a told number turns scientific, are in the sweep.
    #[test]
    fn no_bare_field_text_is_in_exponent_form_or_another_value() {
        let mut value = f64::from_bits(1);
        let mut steps = 0_u32;
        while value.is_finite() {
            for signed in [value, -value, value * 1.7]
                .into_iter()
                .filter(|v| v.is_finite())
            {
                let text = number_text(signed);
                assert!(!text.contains(['e', 'E']), "{signed:e} is spelled {text}");
                assert_eq!(
                    text.parse::<f64>().map(f64::to_bits),
                    Ok(signed.to_bits()),
                    "{signed:e} is spelled {text}, which is another number"
                );
            }
            steps += 1;
            value *= 3.1;
        }
        assert!(steps > 1_000, "the sweep covered only {steps} magnitudes");
    }

    /// **A long value does not widen the pane**: the free-move probe's
    /// three boxes over seventeen-figure computed coordinates take no
    /// more than three fields' room ([`super::FIELD_GLYPHS`]), in a pane
    /// that wide; a short value is as wide as its text. The texts are
    /// wider than the room, which is what gives the row its teeth.
    #[test]
    fn a_long_value_does_not_widen_the_pane() {
        let mm = pncad::quantity::MM.def();
        let writing = crate::forms::FieldWriting::of(
            pncad::document::Dimension::Length,
            None,
            crate::props::Notation::CANONICAL.with(mm),
        );
        let row = |canonical: [f64; 3]| {
            let over = canonical.map(|canonical| {
                crate::props::shown_value(writing.unit, canonical).expect("millimetres name it")
            });
            let mut shown = over.map(crate::props::FieldNumber::shown);
            let ctx = egui::Context::default();
            let mut measured = (0.0, 0.0, 0.0, 0.0);
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let room = super::NumberField::room(ui, "");
                let spacing = ui.spacing().item_spacing.x;
                let pane = 3.0 * room + 2.0 * spacing;
                let font = egui::TextStyle::Button.resolve(ui.style());
                let widest = ui.fonts_mut(|fonts| {
                    over.map(|number| {
                        fonts
                            .layout_no_wrap(number.seed(), font.clone(), egui::Color32::PLACEHOLDER)
                            .size()
                            .x
                    })
                    .into_iter()
                    .fold(0.0, f32::max)
                });
                let frame_of = |shown: [f64; 3]| {
                    editor_core::test_support::shift(shown.map(|v| writing.authored(v))).into()
                };
                let super::ProbeOps { gesture, typed } =
                    super::free_move_gesture(RecipeNodeId::new(0, 7), frame_of);
                let panel = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(pane, 100.0));
                let width = ui
                    .scope_builder(egui::UiBuilder::new().max_rect(panel), |ui| {
                        ui.horizontal(|ui| {
                            super::vec3_row_ops(
                                ui,
                                writing,
                                (&mut shown, over),
                                gesture,
                                typed,
                                &mut Vec::new(),
                            );
                        })
                        .response
                        .rect
                        .width()
                    })
                    .inner;
                measured = (width, pane, room, widest);
            });
            output.textures_delta.clear();
            measured
        };
        let long = [1.612_685_348_386_884_8, -0.005 / 3.0, 1.0e-7 / 3.0];
        let (width, pane, room, widest) = row(long);
        assert!(
            widest > room,
            "the fixture's texts ({widest} points) fit the room ({room}): no teeth"
        );
        assert!(
            width <= pane + 0.5,
            "three boxes over long values take {width} points of a {pane}-point pane"
        );
        let (short, _, _, _) = row([0.0025, 0.0, -0.1]);
        assert!(
            short < width,
            "a short value is as wide as its text: {short} vs {width}"
        );
    }

    /// **Every kind of field shows, and so opens its keyboard edit on,
    /// its value's exact spelling in its unit, never in exponent form**
    /// — read off what the widget PAINTED, below `1e-4` and past `1e16`
    /// of the unit. An `egui::DragValue` opens its edit on the text it
    /// showed. The panel's value fields are
    /// `value_field_tests::a_panel_fields_edit_opens_on_its_value_positionally`,
    /// the δ field `pane::view`'s
    /// `the_fields_seed_is_delta_positionally_and_types_back`.
    #[test]
    fn every_kind_of_field_shows_its_value_positionally() {
        let mm = pncad::quantity::MM.def();
        let cases = [
            (4.0e-8_f64, "0.00004"),
            (-1.5e-12, "-0.0000000015"),
            (2.5e14, "250000000000000000"),
        ];
        // A creation form's field, over a canonical draft shown in
        // millimetres.
        for (canonical, seed) in cases {
            let mut field = Field::named(canonical);
            field.frame(Vec::new());
            field.frame(Vec::new());
            assert!(
                field.texts.iter().any(|text| text == seed),
                "a form field over {canonical} m shows {:?}, not {seed}",
                field.texts
            );
        }
        // The free-move probe's three boxes, in millimetres.
        let writing = crate::forms::FieldWriting::of(
            pncad::document::Dimension::Length,
            None,
            crate::props::Notation::CANONICAL.with(mm),
        );
        let over = cases.map(|(canonical, _)| {
            crate::props::shown_value(writing.unit, canonical).expect("millimetres name it")
        });
        let mut shown = over.map(crate::props::FieldNumber::shown);
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let frame_of = |shown: [f64; 3]| {
                editor_core::test_support::shift(shown.map(|v| writing.authored(v))).into()
            };
            let super::ProbeOps { gesture, typed } =
                super::free_move_gesture(RecipeNodeId::new(0, 7), frame_of);
            ui.horizontal(|ui| {
                super::vec3_row_ops(
                    ui,
                    writing,
                    (&mut shown, over),
                    gesture,
                    typed,
                    &mut Vec::new(),
                );
            });
        });
        output.textures_delta.clear();
        let painted = painted_texts(&output.shapes);
        for (canonical, seed) in cases {
            assert!(
                painted.iter().any(|text| text == seed),
                "a free-move box over {canonical} m shows {painted:?}, not {seed}"
            );
        }
        // A count field: an integer, as its digits.
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let mut held = 100_000_000_000_000_000_i64;
            let of = (egui::Id::new("count"), &super::CountOf::Instance(None));
            let mut kept = super::Refused::default();
            let door = super::CountDoor::nameless(&mut kept);
            let _said = super::count_field(ui, door, of, None, &mut held, 0..=i64::MAX);
        });
        output.textures_delta.clear();
        let painted = painted_texts(&output.shapes);
        assert!(
            painted.iter().any(|text| text == "100000000000000000"),
            "a count field over 1e17 shows {painted:?}"
        );
    }

    /// Which constructor the harness builds its field with.
    ///
    /// [`Built::Bare`] is the twelfth site: an `egui::DragValue` that
    /// has never seen [`number_field`], written the way a lane that
    /// does not know the door exists would write it — and therefore
    /// the only widget in this file that reads the rule off the
    /// CONTEXT rather than off its own builder.
    #[derive(Clone, Copy)]
    enum Built {
        Door,
        Bare,
        /// The creation forms' constructor, which holds its value
        /// CANONICAL and renders it in a display unit
        /// ([`super::named_field`]). It reaches [`number_field`]
        /// through one more conversion than the panel does, and is the
        /// half of the chrome whose write-back is `response.changed()`.
        Named,
        /// A bare field whose parser COUNTS. Not a rule under test —
        /// the subject is `egui` itself, and what it holds is the
        /// toolkit fact every hand-over row rests on: one keyboard
        /// edit is parsed on two consecutive frames.
        Counting,
    }

    /// One field, laid out and driven by events, so the rule below is
    /// read off the widget rather than off the function under it.
    struct Field {
        ctx: egui::Context,
        value: f64,
        rect: egui::Rect,
        built: Built,
        /// Every text the last frame painted ([`painted_texts`]).
        texts: Vec<String>,
        /// How many times this field's parser has been handed a text
        /// ([`Built::Counting`] only).
        parses: std::rc::Rc<core::cell::Cell<usize>>,
    }

    impl Field {
        fn new(value: f64) -> Self {
            Self::with(value, Built::Door)
        }

        /// A bare field on a context the rule has been installed on —
        /// production's arrangement, minus the door.
        fn bare(value: f64) -> Self {
            let field = Self::with(value, Built::Bare);
            install_number_formatter(&field.ctx);
            field
        }

        /// The same bare field on a context nothing has been installed
        /// on, which is what the twelfth site gets today.
        fn bare_without_the_rule(value: f64) -> Self {
            Self::with(value, Built::Bare)
        }

        /// A creation form's field over a CANONICAL value, shown in
        /// millimetres — [`super::named_field`], the constructor the
        /// panel's two value fields do not go through.
        fn named(canonical: f64) -> Self {
            Self::with(canonical, Built::Named)
        }

        /// A bare field that counts its parses — the toolkit's own
        /// behaviour, with nothing of this crate's on the parse path.
        fn counting(value: f64) -> Self {
            Self::with(value, Built::Counting)
        }

        fn with(value: f64, built: Built) -> Self {
            Self {
                ctx: egui::Context::default(),
                value,
                rect: egui::Rect::NOTHING,
                built,
                texts: Vec::new(),
                parses: std::rc::Rc::new(core::cell::Cell::new(0)),
            }
        }

        fn frame(&mut self, events: Vec<egui::Event>) {
            let ctx = self.ctx.clone();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let value = &mut self.value;
            let rect = &mut self.rect;
            let built = self.built;
            let parses = std::rc::Rc::clone(&self.parses);
            let mut output = ctx.run_ui(input, |ui| {
                *rect = match built {
                    Built::Door => {
                        let over = crate::props::FieldNumber::bare(*value);
                        ui.add(number_field(
                            value,
                            crate::forms::FieldWriting::millimetres(),
                            over,
                        ))
                        .rect
                    }
                    Built::Bare => ui.add(egui::DragValue::new(value).speed(0.5)).rect,
                    Built::Named => {
                        ui.scope(|ui| {
                            super::named_field(
                                ui,
                                "",
                                crate::forms::FieldWriting::of(
                                    pncad::document::Dimension::Length,
                                    None,
                                    crate::props::Notation::CANONICAL
                                        .with(pncad::quantity::MM.def()),
                                ),
                                value,
                            );
                        })
                        .response
                        .rect
                    }
                    Built::Counting => {
                        ui.add(
                            egui::DragValue::new(value)
                                .speed(0.5)
                                // The panel field's own setting: with
                                // it left on, `egui` parses once per
                                // KEYSTROKE as well, and the count
                                // below would be about typing speed.
                                .update_while_editing(false)
                                .custom_parser({
                                    let parses = std::rc::Rc::clone(&parses);
                                    move |text| {
                                        parses.set(parses.get() + 1);
                                        text.trim().parse().ok()
                                    }
                                }),
                        )
                        .rect
                    }
                };
            });
            self.texts = painted_texts(&output.shapes);
            output.textures_delta.clear();
        }

        /// Lay the field out, click into it, click somewhere else, and
        /// settle — the gesture that makes a field's render its commit
        /// path. Two frames before the first click because egui
        /// interacts against the PREVIOUS frame's widget rects.
        fn click_in_and_away(&mut self) {
            self.frame(Vec::new());
            self.frame(Vec::new());
            let target = self.rect.center();
            self.click(target);
            self.frame(Vec::new());
            self.click(egui::pos2(700.0, 500.0));
            self.frame(Vec::new());
            self.frame(Vec::new());
        }

        fn click(&mut self, at: egui::Pos2) {
            self.frame(vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
    }

    /// **The rule this whole door exists for.** A `DragValue` seeds its
    /// keyboard edit with the text it last showed and writes the parse
    /// back when it loses focus, so a field's render is what clicking
    /// into it and clicking away again COMMITS. Held over the values
    /// the widget's own spelling cannot name, because those are the
    /// ones it used to commit as something else — 40 nm as zero.
    #[test]
    fn clicking_into_a_field_and_away_again_leaves_the_value_alone() {
        for start in ROUND_TRIP {
            let mut field = Field::new(start);
            field.click_in_and_away();
            assert_eq!(
                field.value, start,
                "clicking into a field holding {start} and away again committed \
                 {} — the text it showed was not the value it held",
                field.value
            );
        }
    }

    /// **A drag moves a field by a share of the value it started on, and
    /// lands on round numbers of the unit**: a hundred points right
    /// double it whatever its size, ten add a tenth of it, and back to where it started is the
    /// value it had. Red at a fixed rate, where 3 would read 53.
    #[test]
    fn a_drag_moves_a_field_by_a_share_of_its_value() {
        for (start, ten, hundred) in [
            (3.0, 3.3, 6.0),
            (80.0, 88.0, 160.0),
            (0.3, 0.33, 0.6),
            (-80.0, -72.0, 0.0),
            (2000.0, 2200.0, 4000.0),
        ] {
            for (points, want) in [(10.0, ten), (100.0, hundred), (0.0, start)] {
                let mut field = Field::new(start);
                field.frame(Vec::new());
                let at = field.rect.center();
                field.frame(vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
                // Past the distance that tells a drag from a click, which
                // the first move that is one carries whole.
                for by in [50.0, points] {
                    field.frame(vec![egui::Event::PointerMoved(at + egui::vec2(by, 0.0))]);
                }
                assert_eq!(field.value, want, "{start} dragged {points} points");
            }
        }
    }

    /// The values the gesture rows are held over: three the widget's
    /// own spelling cannot name, and three it can.
    const ROUND_TRIP: [f64; 6] = [4.0e-5, 1.6e-3, 12.0, -4.0e-5, 0.0, 1024.5];

    /// Values of seventeen significant figures, the most a float's
    /// exact spelling takes.
    const SEVENTEEN_FIGURES: [f64; 3] = [
        1_234.567_890_123_456_7,
        -1_234.567_890_123_456_7,
        1.234_567_890_123_456_7e12,
    ];

    /// **A click through a field commits nothing at seventeen
    /// figures either**: the text the field seeds its keyboard edit
    /// with is every figure of the value, so a field whose text were a
    /// rounding (four figures, or a told grid) would move the value on
    /// lost focus.
    #[test]
    fn a_seventeen_figure_field_commits_nothing_on_a_click_through() {
        for start in SEVENTEEN_FIGURES {
            let mut field = Field::new(start);
            field.click_in_and_away();
            assert_eq!(
                field.value, start,
                "clicking into a field holding {start} and away again \
                 committed {}, which is the text it showed rather than the \
                 value it held",
                field.value
            );
        }
    }

    /// **And a creation form's field commits nothing either**, which is
    /// the half of the chrome the panel's own guard does not reach:
    /// `super::named_field` writes back on `response.changed()`, and
    /// `egui` marks a `DragValue` changed exactly when the value MOVED
    /// — so before the guard, the one gesture that fired that write was
    /// the echo that was not exact.
    ///
    /// Driven through `named_field` rather than through
    /// [`number_field`] because the form holds its value canonical and
    /// renders it in a display unit: the round trip under test is
    /// `crate::props::in_written` → render → parse →
    /// `crate::props::from_written`, and only the real constructor has
    /// all four.
    ///
    /// 1.6126853483868848 m is the row's teeth: its text,
    /// `1612.6853483868848`, types back to it through the text door, and
    /// read as an `f64` of millimetres it is a float away from the one
    /// the field holds, which the number door reads as another value (`work/told/a-float-door-loses-what-the-text-door-keeps.md`).
    /// So only the echo veto keeps this click from committing.
    #[test]
    fn a_creation_forms_field_commits_nothing_on_a_click_through() {
        const SHARED: f64 = 1.612_685_348_386_884_8;
        let mm = pncad::quantity::MM.def();
        let typed: f64 = "1612.6853483868848".parse().expect("a number");
        assert_ne!(
            crate::props::from_written(typed, mm),
            SHARED,
            "the fixture's text, read by the number door, is the value"
        );
        // 1.000001 m is 1000.001 mm, which `egui` spells `1000.0`.
        for canonical in [1.000_001_f64, -1.000_001, 0.012_5, 4.0e-8, 2.5e14, SHARED] {
            let mut field = Field::named(canonical);
            field.click_in_and_away();
            assert_eq!(
                field.value, canonical,
                "a form field holding {canonical} m committed {} after a \
                 click that typed nothing",
                field.value
            );
        }
    }

    /// **The floor under the door carries the render and not the
    /// commit**: a bare `egui::DragValue` takes [`number_text`] from
    /// the context's `number_formatter` and has no parser to take the
    /// echo rule from, because `egui::Style` has no counterpart for
    /// parsing. So it writes its render back on a click through, and
    /// what makes that harmless is the render alone: a bare number's
    /// exact spelling parses to the float it spells.
    #[test]
    fn a_bare_field_writes_its_render_back_unmoved() {
        for start in SEVENTEEN_FIGURES {
            let mut bare = Field::bare(start);
            bare.click_in_and_away();
            assert_eq!(
                bare.value, start,
                "the bare field showed its value's every figure, and wrote \
                 back {} over {start}",
                bare.value
            );
        }
    }

    /// **The twelfth site is held by the CONTEXT, not by the door.**
    ///
    /// A bare `egui::DragValue` — what a lane that has not met
    /// [`number_field`] writes, and what a new helper wrapping the
    /// widget produces — round-trips once
    /// [`install_number_formatter`] has run, because the rule is that
    /// context's default rather than a property of one constructor.
    #[test]
    fn a_bare_field_keeps_its_value_once_the_rule_is_installed() {
        for start in ROUND_TRIP {
            let mut field = Field::bare(start);
            field.click_in_and_away();
            assert_eq!(
                field.value, start,
                "a field built without the door, on a context the rule is \
                 installed on, committed {} over {start}",
                field.value
            );
        }
    }

    /// **And installing it is what does that**, held over the same
    /// widget on a context nothing has been installed on. Without this
    /// row the one above passes on every value `egui` already spells
    /// correctly and says nothing about the rule: these three are
    /// exactly the ones it does not.
    #[test]
    fn a_bare_field_without_the_rule_destroys_the_value() {
        for start in [4.0e-5_f64, -4.0e-5, 1.6e-3] {
            let mut field = Field::bare_without_the_rule(start);
            field.click_in_and_away();
            assert_ne!(
                field.value, start,
                "a bare field over {start} kept it with no rule installed — \
                 then the row above is proving nothing"
            );
        }
    }

    /// **A creation form's field is not drawn at all for a value its
    /// notation cannot name**, and the row says so where the field
    /// would have been.
    ///
    /// The number a form field shows is `canonical / factor`, and a
    /// notation is a change of exponent that can leave the type: at
    /// `1e306` m the millimetre quotient is `inf`
    /// ([`crate::props::written`] answers `None`), and before this
    /// door the field showed that — as the text an edit would start
    /// from. Read off the SHAPES rather than off the value, because
    /// the defect is what the row says, not what it commits.
    ///
    /// The second half is what makes the first falsifiable: the same
    /// assertions over a value the notation names must find a field
    /// and no marker, so a door that refused everything would red
    /// here.
    #[test]
    fn a_form_field_is_not_drawn_for_a_value_its_notation_cannot_name() {
        let mm = pncad::quantity::MM.def();
        let marker = crate::props::no_reading(mm);
        let unnameable = 1.0e306_f64;
        assert!(
            crate::props::written(unnameable, mm).is_none(),
            "{unnameable} m is only a row here because it has no millimetre value"
        );
        let mut field = Field::named(unnameable);
        field.click_in_and_away();
        let said = field.texts.join(" ");
        assert!(
            said.contains(&marker),
            "the row says which notation could not name the value: {said:?}"
        );
        assert!(
            !said.contains("inf"),
            "and nowhere says the quotient it refused to form: {said:?}"
        );
        assert_eq!(
            field.value, unnameable,
            "and the value the document holds is untouched by the gesture"
        );

        let nameable = 1.0_f64;
        let mut field = Field::named(nameable);
        field.click_in_and_away();
        let said = field.texts.join(" ");
        assert!(
            !said.contains(&marker),
            "a value the notation names is drawn as a field, not as the marker: {said:?}"
        );
        assert_eq!(field.value, nameable);
    }

    /// **`egui` hands one typed text to the parser on TWO consecutive
    /// frames** — the toolkit fact every hand-over rule in this module
    /// rests on, held here over the toolkit alone.
    ///
    /// A `DragValue` buffers the open keyboard edit's text under its
    /// own id and parses it twice: once where the text box reports
    /// `lost_focus`, and again at the top of the next frame, where
    /// `Memory::lost_focus` is still true and the buffered text is
    /// removed and parsed a second time. Nothing of this crate's is on
    /// the parse path here, so when the toolkit stops doing it this row
    /// is what says so — and `value_field_ops`' memory of the text it
    /// last handed over is then a guard against something that no
    /// longer happens.
    #[test]
    fn the_toolkit_hands_one_typed_text_over_on_two_frames() {
        let mut field = Field::counting(1000.0);
        field.frame(Vec::new());
        field.frame(Vec::new());
        let target = field.rect.center();
        field.click(target);
        field.frame(Vec::new());
        assert_eq!(
            field.parses.get(),
            0,
            "opening a keyboard edit parses nothing"
        );
        field.frame(vec![egui::Event::Text("1002".to_owned())]);
        field.click(egui::pos2(700.0, 500.0));
        field.frame(Vec::new());
        field.frame(Vec::new());
        assert_eq!(
            field.parses.get(),
            2,
            "one typed text, parsed on the frame the edit ends and again on the next"
        );
        assert_eq!(field.value, 1002.0);
    }

    /// **`all_styles_mut` rather than `style_mut`.**
    ///
    /// `egui` keeps one `Style` per theme and `crate::app`'s
    /// `apply_polarity` states a PREFERENCE, so the user moves between
    /// them while the chrome runs. A formatter written onto only the
    /// theme in force at install time is dropped by the first switch —
    /// silently, and in the direction nobody watches. Both directions,
    /// because a bare context's theme is whichever one it defaults to
    /// and this row must not depend on which.
    #[test]
    fn a_bare_field_survives_a_theme_switch() {
        for theme in [egui::ThemePreference::Light, egui::ThemePreference::Dark] {
            for start in [4.0e-5_f64, 1.6e-3] {
                let mut field = Field::bare(start);
                field.ctx.set_theme(theme);
                field.click_in_and_away();
                assert_eq!(
                    field.value, start,
                    "after switching to {theme:?} a bare field committed {} \
                     over {start} — the rule reached only one style",
                    field.value
                );
            }
        }
    }
}

/// **What the panel's value field EMITS**, read off the real widget
/// over a real session.
///
/// The rows above are about one field's text. These are about the row
/// a person edits: [`super::value_field_ops`] laid out on an
/// `egui::Context`, driven by pointer and key events, with everything
/// it emits performed against a `DocSession` the way the frame entry
/// point performs a frame's operations. Nothing here stands in for
/// anything — the field is the panel's own call, the session is the
/// document's own door, and what the assertions read is the history
/// the user would undo.
///
/// It exists because both of this field's defects lived exactly here:
/// an operation emitted by a path no value test could see, and a guard
/// that discarded edits no value test was asked about.
#[cfg(test)]
mod value_field_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use super::{value_field_ops, value_gesture};
    use crate::frame::{self, RankedVerdict};
    use crate::props;
    use crate::session::ValueGestureName;
    use crate::session::{DocSession, Refusal, SessionOp};
    use crate::test_support::{declared, inserted, len, square_profile};
    use eframe::egui;
    use pncad::document::{
        Dimension, DimensionError, Doc, Formula, FreeVar, Node, ProfileProgram, RecipeNodeId,
        SlotId, VarId, VarName,
    };
    use pncad::geom_core::Tol;
    use pncad::prelude::MM;
    use pncad::quantity::WrittenLength;

    /// A member read's index: the structural count slot a row of the
    /// count dimension is drawn for.
    const INDEX: SlotId = SlotId::Index {
        seat: pncad::document::OperandSlot::Source,
        k: 0,
    };

    /// **Which of the panel's two rows the field under test is drawn
    /// for.**
    ///
    /// `pane::properties` draws both through the one
    /// [`super::value_field_ops`] call, with the one formatter and the
    /// one parser — so a rule about the field is a rule about both,
    /// and a harness that drove only the variable row would be
    /// reading half of what it claims. The two differ in exactly what
    /// this enum carries: which pair of doors a typed text takes, and
    /// (at a slot) whether the field shows a number or a SOURCE.
    #[derive(Clone)]
    enum Subject {
        /// A document variable's row in the variables list.
        Variable(VarId),
        /// A feature's slot row — `slot_value_ui`.
        Slot { node: RecipeNodeId, slot: SlotId },
    }

    /// A panel value row: the field, the session behind it, and what
    /// the gesture emitted.
    struct Row {
        ctx: egui::Context,
        session: DocSession,
        subject: Subject,
        rect: egui::Rect,
        /// Every operation the frames of this gesture emitted, in
        /// order.
        emitted: Vec<SessionOp>,
        /// The subset of those that CHANGED the document — what the
        /// user would undo.
        landed: Vec<SessionOp>,
        /// Every text the last frame painted
        /// (`super::field_tests::painted_texts`).
        texts: Vec<String>,
        /// Each entry the dimension refused, in order.
        refused: Vec<(SessionOp, Refusal)>,
    }

    impl Row {
        /// One length variable, declared in millimetres and holding
        /// `canonical` metres.
        fn millimetres(label: &str, canonical: f64) -> Self {
            let tol = Tol::witness();
            let name = VarName::from_static("base_r");
            let doc: Doc<ProfileProgram> = Doc::empty_derived(label, tol);
            let mut session = DocSession::inline(doc, tol);
            let outcome = session.perform(SessionOp::DeclareVar {
                name: name.clone(),
                value: FreeVar::written_length(WrittenLength::canonical_in(canonical, MM)),
            });
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            let var = session
                .committed_doc()
                .var_named(name.as_str())
                .expect("the declare landed");
            Self {
                ctx: egui::Context::default(),
                session,
                subject: Subject::Variable(var),
                rect: egui::Rect::NOTHING,
                emitted: Vec::new(),
                landed: Vec::new(),
                texts: Vec::new(),
                refused: Vec::new(),
            }
        }

        /// **An extrude's distance slot**, written in millimetres and
        /// standing at `canonical` metres, over a square on the world
        /// xy frame — the row `slot_value_ui` draws, and the row the
        /// PR's expression door is reached from.
        ///
        /// One declared variable comes with it (`base_r`, 4 mm), so a
        /// row about a DRIVEN slot has something to drive it with.
        fn extrude_distance(label: &str, canonical: f64) -> Self {
            let tol = Tol::witness();
            let doc = declared(
                label,
                &VarName::from_static("base_r"),
                FreeVar::written_length(WrittenLength::canonical_in(0.004, MM)),
                tol,
            );
            let (doc, profile) = square_profile(&doc, 0.04, tol);
            let (doc, extrude) = inserted(
                &doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance: Formula::written_length(WrittenLength::canonical_in(canonical, MM))
                        .expect("a finite written length"),
                    slide: pncad::document::straight(),
                },
                tol,
            );
            Self {
                ctx: egui::Context::default(),
                session: DocSession::inline(doc, tol),
                subject: Subject::Slot {
                    node: extrude,
                    slot: SlotId::Distance,
                },
                rect: egui::Rect::NOTHING,
                emitted: Vec::new(),
                landed: Vec::new(),
                texts: Vec::new(),
                refused: Vec::new(),
            }
        }

        /// [`Self::extrude_distance`], driven by `source` through the
        /// session's own text door.
        fn driven_distance(label: &str, source: &str) -> Self {
            let mut row = Self::extrude_distance(label, 0.008);
            let Subject::Slot { node, slot } = row.subject.clone() else {
                panic!("the fixture is a slot row");
            };
            let outcome = row.session.perform(SessionOp::SetSlotExpression {
                node,
                slot,
                text: source.to_owned(),
            });
            assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            row
        }

        /// **A pattern's instance count**, standing at `count` — a
        /// `Count` slot, the dimension that refuses a number with no
        /// integer in it — patterning [`Self::extrude_distance`]'s
        /// extrude.
        fn pattern_count(label: &str, count: i64) -> Self {
            let tol = Tol::witness();
            let base = Self::extrude_distance(label, 0.01);
            let Subject::Slot { node: extrude, .. } = base.subject else {
                panic!("the base row is a slot row");
            };
            let index = pncad::document::VarName::new("k").expect("a name");
            let declared = pncad::document::apply(
                base.session.doc(),
                &pncad::document::DocEdit::DeclareVar {
                    name: index.clone(),
                    def: pncad::document::VarDecl::Index {
                        count: Formula::count(count + 1),
                        after: None,
                    },
                },
                tol,
            )
            .expect("an index declares")
            .doc;
            let target = declared.node_space(extrude).expect("the extrude's space");
            let row = pncad::pattern::linear_pattern(
                &index,
                pncad::document::BodyRead::plain(pncad::document::Operand::from(extrude)),
                pncad::document::Operand::Var(target),
                &[(
                    pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::Y),
                    len(0.08),
                )],
                None,
            )
            .expect("a length pitch");
            let (doc, row) = inserted(&declared, row, tol);
            // The index's binder yields the row (D10 `[repetition]`).
            let binder = doc.var_named(index.as_str()).expect("the index");
            let copy = doc.output(row, 0).expect("a placement defines its copy");
            let doc =
                pncad::document::apply(&doc, &pncad::pattern::yields_edit(binder, &[copy]), tol)
                    .expect("the binder yields the row")
                    .doc;
            let (doc, member) = inserted(
                &doc,
                Node::place(
                    pncad::document::BodyRead::indexed(row, vec![Formula::count(count)]),
                    pncad::document::Operand::Var(target),
                    pncad::document::stand().bundle(),
                ),
                tol,
            );
            Self {
                session: DocSession::inline(doc, tol),
                subject: Subject::Slot {
                    node: member,
                    slot: INDEX,
                },
                ..base
            }
        }

        /// **What `FieldShowing` carries**, by the panel's own two
        /// functions — minus the in-flight draft this harness has no
        /// draft store for.
        fn field(&self) -> super::FieldShowing {
            match &self.subject {
                Subject::Variable(_) => {
                    crate::pane::properties::variable_showing(&self.row(), self.session.notation())
                }
                Subject::Slot { .. } => crate::pane::properties::slot_showing(
                    &self.slot(),
                    None,
                    None,
                    self.session.notation(),
                ),
            }
        }

        /// What the row's field is showing, in the notation it is
        /// written in — the number, and the text the field renders for
        /// it (its fixed text where it has one, else the formatter's).
        ///
        /// Panics where the notation cannot name the value: a row that
        /// reads what a field shows is asking about a field, and
        /// [`super::value_field_ops`] draws no field there
        /// ([`a_field_is_not_drawn_for_a_value_its_notation_cannot_name`]
        /// is what holds that case).
        fn showing(&self) -> (f64, String) {
            let field = self.field();
            let number = field.number.expect("this row's notation names its value");
            (number.shown(), field.text.unwrap_or_else(|| number.seed()))
        }

        fn row(&self) -> props::VariableRow {
            let Subject::Variable(var) = &self.subject else {
                panic!("this row is not a variable row");
            };
            props::variable_rows(self.session.doc())
                .into_iter()
                .find(|row| row.var == *var)
                .expect("the variable is declared")
        }

        fn slot(&self) -> props::SlotRow {
            let Subject::Slot { node, slot } = &self.subject else {
                panic!("this row is not a slot row");
            };
            props::slot_rows(self.session.doc(), *node)
                .into_iter()
                .find(|row| row.slot == *slot)
                .expect("the slot is listed")
        }

        /// One frame: lay the field out, collect what it emitted, and
        /// perform it — the frame entry point's own order.
        fn frame(&mut self, events: Vec<egui::Event>) {
            let ctx = self.ctx.clone();
            // As the app does between frames (`ViewerApp::read_keys`).
            super::typing::between_frames(&ctx);
            super::typing::handed(&ctx, &events);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let field = self.field();
            let subject = self.subject.clone();
            let mut ops = Vec::new();
            let rect = &mut self.rect;
            let mut output = ctx.run_ui(input, |ui| {
                let showing = field.clone();
                match &subject {
                    Subject::Variable(var) => value_field_ops(
                        ui,
                        None,
                        showing,
                        value_gesture(ValueGestureName::Variable(*var)),
                        crate::pane::properties::variable_doors(*var),
                        &mut ops,
                    ),
                    Subject::Slot { node, slot } => value_field_ops(
                        ui,
                        Some(super::slot_field_key(*node, *slot)),
                        showing,
                        value_gesture(ValueGestureName::Slot {
                            node: *node,
                            slot: *slot,
                        }),
                        crate::pane::properties::slot_doors(*node, *slot),
                        &mut ops,
                    ),
                };
                *rect = ui.min_rect();
            });
            self.texts = super::field_tests::painted_texts(&output.shapes);
            output.textures_delta.clear();
            for op in ops {
                self.emitted.push(op.clone());
                let outcome = self.session.perform(op.clone());
                if let Some(refusal @ Refusal::Dimension(_)) = outcome.refusal {
                    self.refused.push((op, refusal));
                    continue;
                }
                // Any other refusal this field can reach (a drag over a
                // driven slot, an unparseable text) is a path `Row`
                // cannot hold, because a refused frame stops here.
                // Those stay with `tests/panel_edits.rs`, which reads
                // them at the session door.
                assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
                if !outcome.committed.is_empty() {
                    self.landed.push(op);
                }
            }
        }

        fn click(&mut self, at: egui::Pos2) {
            self.click_with(at, Vec::new());
        }

        /// A click at `at`, with `also` delivered in the same frame.
        fn click_with(&mut self, at: egui::Pos2, also: Vec<egui::Event>) {
            let mut events = vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
            events.extend(also);
            self.frame(events);
        }

        /// A key pressed, in a frame of its own.
        fn key(&mut self, key: egui::Key) {
            self.frame(vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
        }

        /// Settle the layout, then click into the field. Two frames
        /// first because egui interacts against the PREVIOUS frame's
        /// widget rects.
        fn click_in(&mut self) {
            self.frame(Vec::new());
            self.frame(Vec::new());
            let target = self.rect.center();
            self.click(target);
            // The frame the keyboard edit opens on: the text box takes
            // focus and selects what it was seeded with.
            self.frame(Vec::new());
        }

        /// Click somewhere else and settle — the gesture that makes a
        /// field's render its commit path.
        fn click_away(&mut self) {
            self.click(egui::pos2(700.0, 500.0));
            self.frame(Vec::new());
            self.frame(Vec::new());
        }

        /// Everything the gesture emitted since the last reading.
        fn taken(&mut self) -> Vec<SessionOp> {
            core::mem::take(&mut self.emitted)
        }

        /// The ones that moved the document.
        fn landed(&mut self) -> Vec<SessionOp> {
            core::mem::take(&mut self.landed)
        }
    }

    /// **Clicking into a variable field and away again emits
    /// nothing** — C5 at the panel, over the case the claim is
    /// actually about.
    ///
    /// The value has seventeen figures, all of which the field shows:
    /// the edit hands the render back on lost focus, so without the
    /// echo guard this would emit an edit nobody made.
    #[test]
    fn clicking_into_a_parameter_field_and_away_emits_no_operation() {
        let mut row = Row::millimetres("auth2-echo", 1.234_567_890_123_456_7);
        let (shown, text) = row.showing();
        assert_eq!(text, "1234.5678901234567", "every figure of the value");
        let before = row.session.history().len();
        row.click_in();
        row.click_away();
        let emitted = row.taken();
        assert!(
            emitted.is_empty(),
            "a click in and away is not an edit: {emitted:?}"
        );
        assert_eq!(
            row.session.history().len(),
            before,
            "and costs no undo step"
        );
        assert_eq!(row.showing().0, shown, "and moves the value nowhere");
    }

    /// **A number a `Count` field cannot carry is said, typed or
    /// dragged, in one sentence.**
    ///
    /// `inf` reads as a number on purpose (`props::field_edit`), so
    /// that the refusal downstream names the problem:
    /// `props::SlotValue::of` refuses it, it goes to the text door as
    /// typed, and the document does not move. The typed route owes the
    /// line the drag route gets — the session's gesture door
    /// refusing the same value [`Refusal::Dimension`].
    ///
    /// Held three ways, so no two of them can be wrong together: the
    /// typed route's line against the dimension error's own fixed
    /// words, the drag route's refusal against its exact variant, and
    /// the two lines against each other.
    #[test]
    fn a_count_the_dimension_refuses_is_said_typed_as_dragged() {
        let mut row = Row::pattern_count("vnews-typed-count", 2);
        assert_eq!(row.showing().0, 2.0, "the fixture stands at two");
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text("inf".to_owned())]);
        row.click_away();
        let typed_ops = row.taken();
        assert_eq!(row.session.history().len(), before, "and nothing lands");
        assert_eq!(row.showing().0, 2.0, "and the field keeps the count");
        let [(op, refusal)] = &row.refused[..] else {
            panic!("refused once: {:?}", row.refused);
        };
        assert!(
            matches!(op, SessionOp::SetSlotExpression { text, .. } if text == "inf"),
            "the text goes as it was typed: {op:?}"
        );
        assert!(refusal.keeps_text(), "and its field keeps it");
        let typed = frame::frame_status_untargeted(&[], &typed_ops, Some(refusal));
        let RankedVerdict::Show(said) = &typed else {
            panic!("the typed refusal reaches the line: {typed:?}");
        };
        assert_eq!(said.text(), "a literal value must be finite");
        assert_eq!(said.subject(), frame::Subject::Document);

        let Subject::Slot { node, slot } = row.subject.clone() else {
            panic!("the row is a slot row");
        };
        let begun = row.session.perform(SessionOp::BeginGesture { node, slot });
        assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
        let preview = SessionOp::PreviewGesture {
            node,
            slot,
            value: f64::INFINITY,
        };
        let dragged = row.session.perform(preview.clone());
        assert!(
            matches!(
                dragged.refusal,
                Some(Refusal::Dimension(DimensionError::NonFiniteLiteral))
            ),
            "the drag route's refusal: {:?}",
            dragged.refusal
        );
        assert_eq!(
            frame::frame_status_untargeted(&[], &[preview], dragged.refusal.as_ref()),
            typed,
            "a drag and a keyboard say the same thing about the same value"
        );
    }

    /// **One typed number is one operation and one undo step.**
    ///
    /// Held over the whole gesture rather than one frame: the defect
    /// this replaces emitted the value door's operation from two
    /// places, so a row reading only the last frame saw one of them.
    #[test]
    fn one_typed_number_is_one_undo_step() {
        let mut row = Row::millimetres("auth2-typed", 1.0);
        assert_eq!(row.showing().1, "1000");
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text("1002".to_owned())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariable { .. }]),
            "one number typed, one edit: {landed:?}"
        );
        assert_eq!(
            row.session.history().len(),
            before + 1,
            "one number typed, one undo step"
        );
        assert_eq!(row.showing().0, 1002.0);
        row.session.perform(SessionOp::Undo);
        assert_eq!(
            row.showing().0,
            1000.0,
            "and one undo takes the whole of it back"
        );
    }

    /// **`egui` hands one typed text over on TWO frames, and the
    /// field emits ONE operation for it.**
    ///
    /// The toolkit half is not asserted here — it is the subject of
    /// `field_tests::the_toolkit_hands_one_typed_text_over_on_two_frames`,
    /// which counts the parses with nothing of this crate's on the
    /// path. What this row holds is the chrome's answer to it: the
    /// field remembers, under its own widget id, the text it last
    /// turned into an operation, so the second hand-over of that text
    /// emits nothing at all.
    ///
    /// **The text is chosen so no OTHER rule could be the one
    /// answering.** The field spells 1002 as `1002`, so a user who typed
    /// `1002.0` is judged by [`props::echoed`] against `1002` — the
    /// echo guard cannot see this repeat, which is why
    /// the second hand-over used to reach the document and be absorbed
    /// there. `crate::session::DocSession::writes_nothing` still
    /// absorbs what reaches it and is a different rule about a
    /// different question ([`a_re_typed_text_after_focusing_again_is_a_second_act`]
    /// is where it is still the only answer); this row is about what
    /// the field EMITS.
    #[test]
    fn the_second_hand_over_of_one_typed_text_changes_nothing() {
        let mut row = Row::millimetres("auth2-twice", 1.0);
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text("1002.0".to_owned())]);
        row.click_away();
        let emitted = row.taken();
        // **The second parse is compared against the render of the
        // value the FIRST one landed**, so that render is what decides
        // whether the echo guard could have answered here. It cannot:
        // the field spells the value with no trailing zero. Read off
        // the field after the gesture rather than pinned as a spelling.
        let (_, rendered) = row.showing();
        assert!(
            !props::echoed("1002.0", &rendered),
            "the field renders the typed value back as the typed TEXT, so \
             the echo guard would answer this repeat and this row is no \
             longer reading the hand-over memory: {rendered:?}"
        );
        assert_eq!(
            emitted.len(),
            1,
            "one keyboard edit, one operation: {emitted:?}"
        );
        assert_eq!(row.landed().len(), 1, "and it moves the document");
        assert_eq!(
            row.session.history().len(),
            before + 1,
            "one number typed, one undo step"
        );
        assert_eq!(row.showing().0, 1002.0);
    }

    /// **Typing the same characters again, after clicking back in, is
    /// a second act** — which is what the memory being cleared on
    /// `gained_focus` buys, and the row that goes red if it is not.
    ///
    /// The field emits the edit a second time; what makes it cost
    /// nothing is `crate::session::DocSession::writes_nothing`, the
    /// document's own rule, and this is the case where that rule is
    /// the only answer there is. The two rules are genuinely two.
    #[test]
    fn a_re_typed_text_after_focusing_again_is_a_second_act() {
        // `1002.0` rather than the field's own `1002`, so the echo
        // guard is not what answers the second act.
        let mut row = Row::millimetres("auth2-retype", 1.0);
        row.click_in();
        row.frame(vec![egui::Event::Text("1002.0".to_owned())]);
        row.click_away();
        assert_eq!(row.taken().len(), 1);
        assert_eq!(row.landed().len(), 1);
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text("1002.0".to_owned())]);
        row.click_away();
        let emitted = row.taken();
        assert_eq!(
            emitted.len(),
            1,
            "the field took focus again, so the text it remembered is not \
             this edit's repeat: {emitted:?}"
        );
        assert!(
            row.landed().is_empty(),
            "and what makes a re-type of what stands cost nothing is the \
             document's rule, not the field's"
        );
        assert_eq!(row.session.history().len(), before);
    }

    /// **A typed text the render spells back exactly is still one
    /// edit**, and the field's own echo guard is what answers its
    /// second hand-over.
    ///
    /// `1000.4` is spelled `1000.4` by the formatter, so on the second
    /// frame the buffered text and the field's render are the same
    /// string and [`props::echoed`] answers without anything else
    /// being consulted. Since this branch the memory of the text last
    /// handed over would also answer it, so the row no longer
    /// SEPARATES the two guards — what it holds is the render property
    /// the original argument rested on, asserted as a round trip
    /// rather than as a spelling, and that a text the field renders
    /// back exactly is not thereby swallowed.
    #[test]
    fn the_field_swallows_the_second_hand_over_when_its_render_round_trips() {
        let mut row = Row::millimetres("auth2-twice-exact", 1.0);
        row.click_in();
        row.frame(vec![egui::Event::Text("1000.4".to_owned())]);
        row.click_away();
        let emitted = row.taken();
        let (shown, text) = row.showing();
        assert_eq!(
            text.trim().parse::<f64>().ok(),
            Some(shown),
            "the formatter spells the typed value back exactly: {text:?}"
        );
        assert_eq!(
            emitted.len(),
            1,
            "one keyboard edit, one operation: {emitted:?}"
        );
        assert_eq!(row.landed().len(), 1, "and the edit lands");
    }

    /// **A panel value field's keyboard edit opens on its value's exact
    /// spelling in the unit the row is written in, never in exponent
    /// form, and that text types back as the value** — a variable's
    /// field and a literal slot's, below `1e-4` and past `1e16` of a
    /// millimetre. The keystroke lands after the seed's last digit, so
    /// the edit reads as the seed with that digit appended.
    #[test]
    fn a_panel_fields_edit_opens_on_its_value_positionally() {
        for (canonical, seed) in [
            (4.0e-8_f64, "0.00004"),
            (-7.0e-13, "-0.0000000007"),
            (2.5e14, "250000000000000000"),
        ] {
            for mut row in [
                Row::millimetres("vgeom-seed-variable", canonical),
                Row::extrude_distance("vgeom-seed-slot", canonical),
            ] {
                let (_, shown) = row.showing();
                assert_eq!(shown, seed, "the field over {canonical} m shows {shown}");
                row.click_in();
                row.key(egui::Key::End);
                row.frame(vec![egui::Event::Text("7".to_owned())]);
                let edit = format!("{seed}7");
                assert!(
                    row.texts.contains(&edit),
                    "the edit over {canonical} m opened on {:?}, not {seed}",
                    row.texts
                );
                let typed = match props::field_edit(seed) {
                    props::FieldEdit::Number(typed) => typed,
                    other => panic!("{seed} is a number, not {other:?}"),
                };
                let writing = row.field().writing;
                assert_eq!(
                    writing.authored(typed).to_bits(),
                    canonical.to_bits(),
                    "{seed} types back through the field's number door as {canonical} m"
                );
            }
        }
    }

    /// **A panel field is not drawn for a value its notation cannot
    /// name**, and the row says which notation could not name it.
    ///
    /// A variable declared in millimetres and standing at `1e306` m
    /// has no millimetre value at all — the quotient leaves the type
    /// ([`crate::props::written`]) — so before this door the panel put
    /// `inf` in a `DragValue`, which is the text an edit starts from.
    /// Read off the SHAPES, because the claim is about what the row
    /// shows.
    ///
    /// The second half is what makes the first falsifiable: the same
    /// reading over a value the notation names must find no marker.
    #[test]
    fn a_field_is_not_drawn_for_a_value_its_notation_cannot_name() {
        let marker = props::no_reading(MM.def());
        let mut row = Row::millimetres("vgeom-no-reading", 1.0e306);
        assert!(
            props::shown_value(Some(MM.def()), 1.0e306).is_err(),
            "the fixture is a value millimetres cannot name"
        );
        row.frame(Vec::new());
        row.frame(Vec::new());
        let said = row.texts.join(" ");
        assert!(
            said.contains(&marker),
            "the row says which notation could not name the value: {said:?}"
        );
        assert!(
            !said.contains("inf"),
            "and nowhere says the quotient it refused to form: {said:?}"
        );
        row.click_in();
        row.click_away();
        let emitted = row.taken();
        assert!(
            emitted.is_empty(),
            "and there is no field for a click to commit: {emitted:?}"
        );

        let mut row = Row::millimetres("vgeom-nameable", 1.0);
        row.frame(Vec::new());
        row.frame(Vec::new());
        let said = row.texts.join(" ");
        assert!(
            !said.contains(&marker),
            "a value the notation names is drawn as a field: {said:?}"
        );
    }

    /// **A driven slot keeps its text door when the working notation
    /// cannot name its value.**
    ///
    /// The refusal is a fact about a PAIR — a value and a notation —
    /// and a driven slot reads in the working notation, which may be
    /// one whose conversion leaves the type: `base_r` times 10^308 in
    /// millimetres has no value. Its row still shows its reading, as
    /// the no-reading marker after the driven mark, and still opens its
    /// keyboard edit on its SOURCE, because the field under that text is
    /// the slot's only door to its expression; the number the field
    /// holds is one no drag writes, since the driven guard refuses it.
    /// In metres the same row reads a number.
    #[test]
    fn a_driven_slot_past_its_notations_range_keeps_its_text_door() {
        let mut row = Row::extrude_distance("vgeom-driven-unnameable", 0.008);
        let Subject::Slot { node, slot } = row.subject.clone() else {
            panic!("the fixture is a slot row");
        };
        // A product far past `f64::MAX * MILLI`: written in
        // millimetres, its conversion leaves the type. Each factor is a
        // constant in range (a bare number in a formula is exact).
        let source = format!("base_r{} * 100000000.0", " * 1000000000000000.0".repeat(20));
        let outcome = row.session.perform(SessionOp::SetSlotExpression {
            node,
            slot,
            text: source.clone(),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        row.session.set_notation(crate::props::Notation {
            length: MM,
            ..crate::props::Notation::DEFAULT
        });
        let super::FieldShowing {
            writing,
            number,
            text,
            source: seed,
            ..
        } = row.field();
        assert_eq!(
            writing.unit,
            Some(MM.def()),
            "it reads in the working notation"
        );
        assert_eq!(
            text,
            Some("4e308 mm".to_owned()),
            "and says its value in the working unit"
        );
        assert_eq!(
            seed.as_deref(),
            Some(source.as_str()),
            "while its edit still opens on its SOURCE"
        );
        assert_eq!(
            number.map(|number| number.shown()),
            Ok(0.0),
            "over a field that is drawn"
        );

        row.session.set_notation(crate::props::Notation::DEFAULT);
        let super::FieldShowing { text, number, .. } = row.field();
        assert_eq!(
            text,
            Some(props::computed_text(
                Dimension::Length,
                // The chain's own products, left to right.
                (0..20).fold(0.004, |v, _| v * 1e15) * 1e8,
                crate::props::Notation::DEFAULT
            )),
            "in metres the same row reads its value"
        );
        assert!(number.is_ok(), "{number:?}");
    }

    /// **A number a hair from what the field shows is still an
    /// edit**, the echo veto being a comparison of texts and not of
    /// numbers.
    ///
    /// A field showing `1000` millimetres and a user typing
    /// `1000.00000000001`: a guard that judged the two numbers rather
    /// than the two TEXTS, within any tolerance, would discard it —
    /// silently, with the field reverting and no refusal to read.
    #[test]
    fn a_number_a_hair_from_the_fields_text_is_still_an_edit() {
        const TYPED: f64 = 1_000.000_000_000_01;
        let mut row = Row::millimetres("auth2-near", 1.0);
        let (_, text) = row.showing();
        assert_eq!(text, "1000");
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text(format!("{TYPED}"))]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariable { .. }]),
            "the edit the user typed: {landed:?}"
        );
        assert_eq!(row.session.history().len(), before + 1);
        assert_eq!(row.showing().0, TYPED, "and the field says what they typed");
    }

    /// **A unit-bearing text takes the OTHER door**, from the same
    /// field and the same gesture.
    #[test]
    fn a_unit_bearing_text_takes_the_text_door() {
        let mut row = Row::millimetres("auth2-unit-text", 1.0);
        row.click_in();
        row.frame(vec![egui::Event::Text("2 m".to_owned())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariableText { .. }]),
            "{landed:?}"
        );
        let after = row.row();
        assert_eq!(after.value, props::SlotValue::Continuous(2.0));
        assert_eq!(after.unit.map(|unit| unit.symbol()), Some("m"));
    }

    /// The doc-variable fixture, read back: a declaration minted at
    /// `canonical` metres really is written in millimetres, so the
    /// rows above are about a field whose render and whose value are
    /// in different notations.
    #[test]
    fn the_fixture_is_written_in_millimetres() {
        let row = Row::millimetres("auth2-fixture", 0.05);
        assert_eq!(row.row().unit.map(|unit| unit.symbol()), Some("mm"));
        assert_eq!(row.showing().0, 50.0);
    }

    /// **Re-typing a literal slot's own SOURCE writes nothing.**
    ///
    /// The slot row's text door is the one the field's guard cannot
    /// answer for, and this is why: a literal slot that evaluated
    /// shows its NUMBER (`slot_value_ui` pins no text for it), so the
    /// field's render is `8.0` while the slot's source is `8 mm` — and
    /// `props::echoed` is right to let the second through, because it
    /// is not the field's render. What answers it is the DOCUMENT's
    /// rule at the expression door: the parse of `8 mm` is the
    /// expression already standing, so nothing is written and nothing
    /// is undone.
    #[test]
    fn re_typing_a_literal_slots_own_source_is_not_an_edit() {
        let mut row = Row::extrude_distance("auth2-slot-source", 0.008);
        let (shown, render) = row.showing();
        assert_eq!(shown, 8.0, "the slot is shown in millimetres");
        assert_eq!(render, "8", "and a literal that evaluated shows a NUMBER");
        let source = row.slot().source.expect("a literal has source");
        assert_eq!(source, "8 mm", "written in the unit it was authored in");
        assert!(
            !props::echoed(&source, &render),
            "the source is not the field's render, so the field's guard \
             cannot be what answers this"
        );

        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text(source.clone())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            landed.is_empty(),
            "re-typing the slot's own source writes nothing: {landed:?}"
        );
        assert_eq!(
            row.session.history().len(),
            before,
            "and costs no undo step"
        );
        assert_eq!(row.showing().0, shown, "and moves the value nowhere");
    }

    /// **The same rule for a DRIVEN slot re-typed in different
    /// characters** — the field shows the value its expression equals
    /// and its edit opens on the source, so the echo guard swallows
    /// the source spelled exactly; re-spaced, it is a different text
    /// and reaches the door, where the same expression parses back out
    /// of it.
    #[test]
    fn re_typing_a_driven_slots_source_respaced_is_not_an_edit() {
        let mut row = Row::driven_distance("auth2-slot-driven", "base_r * 2.0");
        let source = "base_r * 2.0".to_owned();
        let respaced = source.replace(' ', "");
        assert!(
            !props::echoed(&respaced, &source),
            "re-spaced, it is not the field's source"
        );
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text(respaced)]);
        row.click_away();
        let landed = row.landed();
        assert!(
            landed.is_empty(),
            "the same expression, differently spelled, writes nothing: {landed:?}"
        );
        assert_eq!(
            row.session.history().len(),
            before,
            "and costs no undo step"
        );
    }

    /// **A driven field shows its value, and its keyboard edit opens on
    /// the whole source, all of it selected.**
    ///
    /// The field's rest text is `0.008 m`, seven characters; the
    /// source is twelve. The widget selects the length of what it
    /// rendered, so an edit seeded without re-selecting would replace
    /// the first nine characters of the source and keep the rest —
    /// typing `base_r * 3.0` would land `base_r * 3.02.0`, which
    /// the exact text below refuses. And clicking in and away hands
    /// the source back untouched, which is not an edit.
    #[test]
    fn a_driven_fields_edit_opens_on_its_whole_source() {
        let mut row = Row::driven_distance("chrome-driven-seed", "base_r * 2.0");
        let (_, render) = row.showing();
        assert_eq!(
            render, "0.008 m",
            "a driven slot shows the value its expression equals, and its unit"
        );
        row.click_in();
        assert!(
            row.texts.iter().any(|text| text == "base_r * 2.0"),
            "the open edit shows the source: {:?}",
            row.texts
        );
        row.click_away();
        let emitted = row.taken();
        assert!(
            emitted.is_empty(),
            "a click in and away is not an edit: {emitted:?}"
        );

        row.click_in();
        row.frame(vec![egui::Event::Text("base_r * 3.0".to_owned())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(
                landed.as_slice(),
                [SessionOp::SetSlotExpression { text, .. }] if text == "base_r * 3.0"
            ),
            "the typed text replaced the whole source: {landed:?}"
        );
    }

    /// **An open edit the document moved under is still the field's
    /// own text**, at a driven slot and at a variable.
    ///
    /// The field is focused, the value under it changes elsewhere (an
    /// undo, another pane), and the user clicks away without typing.
    /// The buffer still holds what the edit opened on; the render and
    /// the source are the NEW ones. Compared only against those, the
    /// old text reads as typed and is written back over the change —
    /// an edit nobody made, reverting one somebody did.
    #[test]
    fn an_untouched_edit_does_not_write_back_over_a_change_made_elsewhere() {
        let mut row = Row::driven_distance("chrome-stale-slot", "base_r * 2.0");
        let Subject::Slot { node, slot } = row.subject.clone() else {
            panic!("the fixture is a slot row");
        };
        row.click_in();
        let outcome = row.session.perform(SessionOp::SetSlotExpression {
            node,
            slot,
            text: "base_r * 3.0".to_owned(),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        row.click_away();
        let emitted = row.taken();
        assert!(
            emitted.is_empty(),
            "the untouched edit emits nothing: {emitted:?}"
        );
        assert_eq!(
            row.slot().source.as_deref(),
            Some("base_r * 3.0"),
            "and the change made elsewhere stands"
        );

        let mut var_row = Row::millimetres("chrome-stale-var_row", 0.01);
        let Subject::Variable(var) = var_row.subject.clone() else {
            panic!("the fixture is a variable row");
        };
        var_row.click_in();
        let outcome = var_row.session.perform(SessionOp::SetVariable {
            var,
            value: props::SlotValue::Continuous(0.02),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        var_row.click_away();
        let emitted = var_row.taken();
        assert!(
            emitted.is_empty(),
            "the untouched variable edit emits nothing: {emitted:?}"
        );
        assert_eq!(
            var_row.showing().0,
            20.0,
            "and the 20 mm set elsewhere stands"
        );
    }

    /// **An arrow key does not throw away a driven field's open edit.**
    /// `egui::DragValue` steps its number on Up and Down and discards
    /// the buffer; a field showing text is not stepped, so the text
    /// being edited survives the key and is what lands.
    #[test]
    fn an_arrow_key_keeps_a_driven_fields_open_edit() {
        let mut row = Row::driven_distance("chrome-arrow", "base_r * 2.0");
        row.click_in();
        row.frame(vec![egui::Event::Text("base_r * 5.0".to_owned())]);
        row.frame(vec![egui::Event::Key {
            key: egui::Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }]);
        row.frame(Vec::new());
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(
                landed.as_slice(),
                [SessionOp::SetSlotExpression { text, .. }] if text == "base_r * 5.0"
            ),
            "the edit typed before the key is what lands: {landed:?}"
        );
    }

    /// **A new edit opens on the document's source, not on an old
    /// edit's buffer** — the probe: commit `base_r * 5.0`, change the
    /// source elsewhere to `base_r * 7.0`, then click the field with an
    /// arrow key in the same batch. Restoring a buffer kept from the
    /// LAST edit would open this one on `base_r * 5.0` and clicking
    /// away would write it back over the change.
    #[test]
    fn an_arrow_key_with_the_click_does_not_reopen_an_old_edit() {
        let mut row = Row::driven_distance("chrome-stale-copy", "base_r * 2.0");
        let Subject::Slot { node, slot } = row.subject.clone() else {
            panic!("the fixture is a slot row");
        };
        row.click_in();
        row.frame(vec![egui::Event::Text("base_r * 5.0".to_owned())]);
        row.click_away();
        assert_eq!(row.slot().source.as_deref(), Some("base_r * 5.0"));
        row.taken();
        let outcome = row.session.perform(SessionOp::SetSlotExpression {
            node,
            slot,
            text: "base_r * 7.0".to_owned(),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        row.frame(Vec::new());
        row.frame(Vec::new());
        let target = row.rect.center();
        row.click_with(
            target,
            vec![egui::Event::Key {
                key: egui::Key::ArrowUp,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        row.frame(Vec::new());
        assert!(
            row.texts.iter().any(|text| text == "base_r * 7.0"),
            "the edit opens on the current source: {:?}",
            row.texts
        );
        row.click_away();
        let emitted = row.taken();
        assert!(emitted.is_empty(), "nothing was typed: {emitted:?}");
        assert_eq!(row.slot().source.as_deref(), Some("base_r * 7.0"));
    }

    /// **Typing the text the edit opened on is an act once the
    /// document has moved.** The field opens on 10 mm, 20 mm is set
    /// elsewhere, and the user types `10.0` back: that is a revert
    /// they asked for, not the field's own text handed back.
    #[test]
    fn typing_the_opening_text_back_after_a_change_is_an_edit() {
        let mut row = Row::millimetres("chrome-deliberate-revert", 0.01);
        let Subject::Variable(var) = row.subject.clone() else {
            panic!("the fixture is a variable row");
        };
        let (_, opening) = row.showing();
        row.click_in();
        let outcome = row.session.perform(SessionOp::SetVariable {
            var,
            value: props::SlotValue::Continuous(0.02),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        row.frame(vec![egui::Event::Text(opening.clone())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariable { .. }]),
            "typing `{opening}` back is one edit: {landed:?}"
        );
        assert_eq!(row.showing().0, 10.0, "and the value is 10 mm again");
    }

    /// **An IME commit of the opening text is an edit too** — composed
    /// input is typing, so it reverts an outside change as `Text` does.
    #[test]
    fn an_ime_commit_of_the_opening_text_is_an_edit() {
        let mut row = Row::millimetres("chrome-ime-revert", 0.01);
        let Subject::Variable(var) = row.subject.clone() else {
            panic!("the fixture is a variable row");
        };
        let (_, opening) = row.showing();
        row.click_in();
        let outcome = row.session.perform(SessionOp::SetVariable {
            var,
            value: props::SlotValue::Continuous(0.02),
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        row.frame(vec![egui::Event::Ime(egui::ImeEvent::Commit(
            opening.clone(),
        ))]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariable { .. }]),
            "composing `{opening}` back is one edit: {landed:?}"
        );
        assert_eq!(row.showing().0, 10.0, "and the value is 10 mm again");
    }

    /// **An arrow key still steps a VARIABLE's field** — the field
    /// shows its number, so keeping a buffer across the key is only for
    /// a field showing text.
    #[test]
    fn an_arrow_key_steps_a_parameter_field() {
        let mut row = Row::millimetres("chrome-step-param", 0.01);
        row.click_in();
        row.key(egui::Key::ArrowUp);
        row.frame(Vec::new());
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetVariable { .. }]),
            "one step, one edit: {landed:?}"
        );
        assert!(row.showing().0 > 10.0, "and the value moved up");
    }

    /// **Escape abandons an edit**, at a variable and at a driven
    /// slot: `egui` parses the buffer again the frame after focus
    /// leaves, and that parse does not see the Escape.
    #[test]
    fn escape_abandons_an_edit() {
        let mut row = Row::millimetres("chrome-escape-param", 0.01);
        row.click_in();
        row.frame(vec![egui::Event::Text("12".to_owned())]);
        row.key(egui::Key::Escape);
        row.frame(Vec::new());
        row.frame(Vec::new());
        let emitted = row.taken();
        assert!(emitted.is_empty(), "Escape commits nothing: {emitted:?}");
        assert_eq!(row.showing().0, 10.0);

        let mut row = Row::driven_distance("chrome-escape-slot", "base_r * 2.0");
        row.click_in();
        row.frame(vec![egui::Event::Text("base_r * 5.0".to_owned())]);
        row.key(egui::Key::Escape);
        row.frame(Vec::new());
        row.frame(Vec::new());
        let emitted = row.taken();
        assert!(emitted.is_empty(), "Escape commits nothing: {emitted:?}");
        assert_eq!(row.slot().source.as_deref(), Some("base_r * 2.0"));
    }

    /// **A slot row's number door still lands**, so the two rows above
    /// are reading a guard rather than a field that emits nothing.
    #[test]
    fn a_number_typed_over_a_slot_is_one_undo_step() {
        let mut row = Row::extrude_distance("auth2-slot-number", 0.008);
        let before = row.session.history().len();
        row.click_in();
        row.frame(vec![egui::Event::Text("12".to_owned())]);
        row.click_away();
        let landed = row.landed();
        assert!(
            matches!(landed.as_slice(), [SessionOp::SetSlot { .. }]),
            "one number typed, one edit: {landed:?}"
        );
        assert_eq!(row.session.history().len(), before + 1);
        assert_eq!(row.showing().0, 12.0);
    }
}

#[cfg(test)]
mod repoint_button_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use super::{REPOINT_HOVER, repoint_button};
    use crate::frame::RepointButton;
    use crate::pane::headless::{painted_after_clicking, painted_while_hovering};
    use crate::session::SessionOp;

    const LABEL: &str = "Re-point bracket onto U";
    const WHY: &str = "the recipe graph would cycle";

    fn button(op: Result<SessionOp, String>) -> RepointButton {
        RepointButton {
            label: LABEL.to_owned(),
            op,
        }
    }

    /// **The button is enabled exactly where its value holds an op**:
    /// one holding a refusal is drawn disabled, saying the refusal on
    /// the hover only a disabled button shows, and a click pushes
    /// nothing; one holding an op shows the live hover, and a click
    /// pushes it.
    ///
    /// *Breaks if* the widget draws the button enabled past an `Err`
    /// (its reason is then never shown) or disabled past an `Ok`.
    #[test]
    fn a_refused_re_point_is_a_disabled_button_saying_why() {
        let hovered = painted_while_hovering(LABEL, 0, |ui| {
            repoint_button(ui, button(Err(WHY.to_owned())), &mut Vec::new());
        });
        assert!(
            hovered.contains(WHY),
            "the refusal on the disabled hover: {hovered}"
        );
        assert!(
            !hovered.contains(REPOINT_HOVER),
            "and no live hover: {hovered}"
        );
        let mut ops = Vec::new();
        painted_after_clicking(LABEL, |ui| {
            repoint_button(ui, button(Err(WHY.to_owned())), &mut ops);
        });
        assert!(ops.is_empty(), "a disabled button pushes nothing: {ops:?}");

        let hovered = painted_while_hovering(LABEL, 0, |ui| {
            repoint_button(ui, button(Ok(SessionOp::Reevaluate)), &mut Vec::new());
        });
        assert!(hovered.contains(REPOINT_HOVER), "the live hover: {hovered}");
        let mut ops = Vec::new();
        painted_after_clicking(LABEL, |ui| {
            repoint_button(ui, button(Ok(SessionOp::Reevaluate)), &mut ops);
        });
        assert_eq!(ops, [SessionOp::Reevaluate], "a live click pushes the op");
    }
}

/// **Every whole-number field steps by one, by keyboard and by
/// pointer**, at each site that draws one through [`count_field`]: the
/// part form's instance, a member row's position, and a circle split's
/// `n`. Each site is drawn as the form draws it, the field is found by
/// Tab and bumped by ArrowUp, then dragged by the pointer; a tick
/// below a half leaves the keyboard bump at zero and a tenth-of-one
/// tick moves a twenty-point drag by two.
#[cfg(test)]
mod count_site_tests {
    #![allow(clippy::expect_used, clippy::panic)]
    use eframe::egui;
    use pncad::profile::{Step, Verb};

    /// Every text a frame painted.
    fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for clipped in shapes {
            walk(&clipped.shape, &mut out);
        }
        out
    }

    struct Site<S> {
        ctx: egui::Context,
        state: S,
        painted: Vec<String>,
    }

    impl<S> Site<S> {
        fn frame(&mut self, events: Vec<egui::Event>, draw: &impl Fn(&mut egui::Ui, &mut S)) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1200.0, 600.0),
                )),
                events,
                ..Default::default()
            };
            let state = &mut self.state;
            let mut output = self.ctx.run_ui(input, |ui| draw(ui, state));
            output.textures_delta.clear();
            self.painted = texts(&output.shapes);
        }
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// What one ArrowUp and one twenty-point drag move the site's count
    /// by, read by `read`.
    fn bumped<S>(
        state: S,
        draw: impl Fn(&mut egui::Ui, &mut S),
        read: impl Fn(&S, &[String]) -> i64,
    ) -> (i64, i64) {
        let mut site = Site {
            ctx: egui::Context::default(),
            state,
            painted: Vec::new(),
        };
        site.frame(Vec::new(), &draw);
        site.frame(Vec::new(), &draw);
        let mut field = None;
        let mut keyboard = 0;
        for _ in 0..12 {
            site.frame(vec![key(egui::Key::Tab)], &draw);
            let before = read(&site.state, &site.painted);
            site.frame(vec![key(egui::Key::ArrowUp)], &draw);
            let on = site.ctx.memory(|m| m.focused());
            site.frame(vec![key(egui::Key::Enter)], &draw);
            site.frame(Vec::new(), &draw);
            let after = read(&site.state, &site.painted);
            if after != before {
                keyboard = after - before;
                field = on;
                break;
            }
            // Enter let the keyboard go: Tab goes on from where it was.
            if let Some(on) = on {
                site.ctx.memory_mut(|m| m.request_focus(on));
            }
        }
        let field = match field {
            Some(id) => id,
            // The keyboard never moved it: walk the focus again and
            // keep the first widget a pointer drag moves the count by.
            None => return (0, drag_some(&mut site, &draw, &read)),
        };
        site.frame(vec![key(egui::Key::Escape)], &draw);
        site.frame(Vec::new(), &draw);
        let rect = site
            .ctx
            .read_response(field)
            .expect("the count field was laid out")
            .rect;
        (keyboard, drag(&mut site, &draw, &read, rect.center()))
    }

    fn drag<S>(
        site: &mut Site<S>,
        draw: &impl Fn(&mut egui::Ui, &mut S),
        read: &impl Fn(&S, &[String]) -> i64,
        at: egui::Pos2,
    ) -> i64 {
        site.frame(Vec::new(), draw);
        let before = read(&site.state, &site.painted);
        site.frame(vec![egui::Event::PointerMoved(at)], draw);
        site.frame(
            vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            draw,
        );
        for step in 1..=4 {
            site.frame(
                vec![egui::Event::PointerMoved(
                    at + egui::vec2(5.0 * step as f32, 0.0),
                )],
                draw,
            );
        }
        let end = at + egui::vec2(20.0, 0.0);
        site.frame(
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            draw,
        );
        site.frame(Vec::new(), draw);
        read(&site.state, &site.painted) - before
    }

    /// The fallback when the keyboard reached nothing: Tab to each
    /// focus in turn and drag it, keeping the first that moves.
    fn drag_some<S>(
        site: &mut Site<S>,
        draw: &impl Fn(&mut egui::Ui, &mut S),
        read: &impl Fn(&S, &[String]) -> i64,
    ) -> i64 {
        for _ in 0..12 {
            site.frame(vec![key(egui::Key::Tab)], draw);
            let Some(id) = site.ctx.memory(|m| m.focused()) else {
                continue;
            };
            let Some(rect) = site.ctx.read_response(id).map(|r| r.rect) else {
                continue;
            };
            site.frame(vec![key(egui::Key::Escape)], draw);
            let moved = drag(site, draw, read, rect.center());
            if moved != 0 {
                return moved;
            }
        }
        0
    }

    fn assert_steps_by_one(site: &str, (keyboard, dragged): (i64, i64)) {
        assert_eq!(keyboard, 1, "{site}: one arrow key is one more");
        assert!(
            (1..=3).contains(&dragged),
            "{site}: a twenty-point drag moves a small count about two, not twenty: {dragged}"
        );
    }

    #[test]
    fn the_part_forms_instance_steps_by_one() {
        let moved = bumped(
            1_i64,
            |ui, instance| {
                crate::pane::create::part_selector_rows(
                    ui,
                    &crate::theme::Theme::DEFAULT,
                    super::CountDoor::nameless(&mut super::Refused::default()),
                    &super::CountOf::Instance(None),
                    instance,
                );
            },
            |instance, _| *instance,
        );
        assert_steps_by_one("part instance", moved);
    }

    #[test]
    fn a_member_rows_position_steps_by_one() {
        let members: Vec<Vec<i64>> = (0..60).map(|i| vec![i]).collect();
        let moved = bumped(
            (),
            move |ui, ()| {
                crate::pane::create::member_rows(
                    ui,
                    &crate::theme::Theme::DEFAULT,
                    super::CountDoor::nameless(&mut super::Refused::default()),
                    [crate::pane::create::MemberRow {
                        of: super::CountOf::Member {
                            family: pncad::document::RecipeNodeId::new(0, 1),
                            among: 0,
                        },
                        pick: 0,
                        called: "pick".to_owned(),
                        members: members.clone(),
                        widens: false,
                    }],
                );
            },
            |(), painted| {
                painted
                    .iter()
                    .find_map(|run| {
                        run.strip_prefix("read [")
                            .and_then(|rest| rest.strip_suffix(']'))
                            .and_then(|n| n.parse().ok())
                    })
                    .unwrap_or_else(|| panic!("a read button is drawn: {painted:?}"))
            },
        );
        assert_steps_by_one("member position", moved);
    }

    #[test]
    fn a_circle_splits_count_steps_by_one() {
        let moved = bumped(
            crate::sketch::fresh_step(Verb::CircleSplit),
            |ui, step| {
                ui.horizontal(|ui| {
                    super::path_step_fields(
                        ui,
                        "probe",
                        (&mut super::WrittenIn(crate::props::Notation::CANONICAL), 0),
                        None,
                        step,
                    );
                });
            },
            |step, _| match step {
                Step::CircleSplit { n, .. } => i64::try_from(*n).expect("a small count"),
                other => panic!("still a circle split: {other:?}"),
            },
        );
        assert_steps_by_one("circle split n", moved);
    }
}

/// **What a click on a drawn offer asked for** ([`offer_controls`]).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Taken {
    /// A [`crate::recourse::Commit`]'s op, to perform.
    Op(SessionOp),
    /// A [`crate::recourse::Lead`], to open its form.
    Lead(crate::recourse::Lead),
}

/// What taking a lead lets go of, as its hover says it.
pub(crate) type Loses<'a> = &'a dyn Fn(&crate::recourse::Lead) -> Option<String>;

/// **A failure's offers, drawn** — the one drawer of
/// [`crate::recourse::offers`]: a [`crate::recourse::Commit`] or a
/// [`crate::recourse::Lead`] as a button, in a wrapping row, and an
/// act no door here takes as its words. A lead with no control
/// ([`crate::recourse::Heard::CreateVariable`], taken when its refusal
/// is heard) draws nothing. `loses` answers each lead's hover
/// ([`offer_control`]). The offer whose button was clicked.
pub(crate) fn offer_controls(
    ui: &mut egui::Ui,
    offers: &[crate::recourse::Offer],
    theme: &Theme,
    loses: Loses<'_>,
) -> Option<Taken> {
    offers_labelled(ui, offers, theme, loses, |_| None)
}

/// **A Checks row's offers, drawn** as [`offer_controls`] draws them,
/// beside a sentence that has just said what each is of: a control is
/// labelled by its act alone where it has one
/// ([`crate::recourse::Offer::act`]), its whole label on hover.
pub(crate) fn row_offers(
    ui: &mut egui::Ui,
    offers: &[crate::recourse::Offer],
    theme: &Theme,
    loses: Loses<'_>,
) -> Option<Taken> {
    offers_labelled(ui, offers, theme, loses, crate::recourse::Offer::act)
}

fn offers_labelled(
    ui: &mut egui::Ui,
    offers: &[crate::recourse::Offer],
    theme: &Theme,
    loses: Loses<'_>,
    act: impl Fn(&crate::recourse::Offer) -> Option<&'static str>,
) -> Option<Taken> {
    let mut taken = None;
    let (controls, words): (Vec<_>, Vec<_>) =
        offers.iter().partition(|offer| offer.label().is_some());
    if !controls.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for offer in controls {
                taken = taken
                    .take()
                    .or(offer_labelled(ui, offer, act(offer), theme, loses));
            }
        });
    }
    for offer in words {
        offer_control(ui, offer, theme, loses);
    }
    taken
}

/// The least room a line gives an offer's button: past the end of what
/// is shown, it is scrolled to.
const OFFER_FLOOR: f32 = 48.0;

/// **A failure's offers, drawn on one line** (the toolbar's) with `room`
/// left of it: [`offer_controls`], but a button whose label is longer
/// than the room is cut with "…" and says all of it on hover.
pub(crate) fn offer_controls_on_a_line(
    ui: &mut egui::Ui,
    offers: &[crate::recourse::Offer],
    theme: &Theme,
    room: f32,
) -> Option<Taken> {
    use crate::recourse::Offer;
    let begun = ui.cursor().left();
    let mut taken = None;
    for offer in offers {
        let took = match offer {
            Offer::Unoffered(_) | Offer::LastSaid(_) => {
                offer_control(ui, offer, theme, &|_| None);
                continue;
            }
            Offer::Commit(commit) => Some(Taken::Op(commit.op.clone())),
            Offer::Lead(lead) => Some(Taken::Lead(lead.clone())),
            Offer::Checking(_) => None,
        };
        let Some(label) = offer.label() else {
            continue;
        };
        let room = (room - (ui.cursor().left() - begun)).max(OFFER_FLOOR);
        let says = match offer {
            Offer::Commit(commit) => commit.hover,
            _ => None,
        };
        if cut_button(ui, (label, says), took.is_none(), room) && taken.is_none() {
            taken = took;
        }
    }
    taken
}

/// A button no wider than `room`, its label whole on hover where it is
/// cut, and what it `says` beside that; greyed with why while its act is
/// being `checked`. Whether it was clicked.
fn cut_button(
    ui: &mut egui::Ui,
    (label, says): (&str, Option<&str>),
    checked: bool,
    room: f32,
) -> bool {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let wide = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER)
        .size()
        .x
        + 2.0 * ui.spacing().button_padding.x;
    let cut = wide > room;
    let why = crate::nodes::Waits::TRIAL;
    let blocked = match (checked, cut) {
        (false, _) => None,
        (true, false) => Some(why.to_owned()),
        (true, true) => Some(format!("{label}\n{why}")),
    };
    let hover: Vec<&str> = cut.then_some(label).into_iter().chain(says).collect();
    let hover = (!hover.is_empty()).then(|| hover.join("\n"));
    let live = hover.as_deref();
    if !cut {
        return gated_button(ui, egui::Button::new(label), blocked.as_deref(), live);
    }
    let size = egui::vec2(room, ui.spacing().interact_size.y);
    ui.allocate_ui(size, |ui| {
        ui.set_max_width(room);
        let button = egui::Button::new(label).truncate();
        gated_button(ui, button, blocked.as_deref(), live)
    })
    .inner
}

/// The key the frame's working notation is held under in egui's
/// memory ([`hold_working_notation`]).
const WORKING_NOTATION: &str = "the frame's working notation";

/// **Holds the frame's working notation where every drawn sentence reads
/// it**: a told run that reaches the screen untold is said in it
/// ([`sentence`]). Set before the frame's panes are drawn.
pub(crate) fn hold_working_notation(ctx: &egui::Context, notation: crate::props::Notation) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::new(WORKING_NOTATION), notation));
}

/// The frame's working notation ([`hold_working_notation`]). A frame
/// that draws a told run without having held one is a viewer bug, and a
/// debug assertion (on in every profile) says so; past it the run reads
/// in metres and radians, the text no reader chose.
fn working_notation(ui: &egui::Ui) -> crate::props::Notation {
    let held = ui
        .ctx()
        .data(|data| data.get_temp(egui::Id::new(WORKING_NOTATION)));
    debug_assert!(
        held.is_some(),
        "a told run reached the screen in a frame that held no working notation \
         (`widgets::hold_working_notation`)"
    );
    held.unwrap_or(pncad::geom_core::Notation::CANONICAL)
}

/// **A row whose words stay inside the region, whatever its `lead`
/// takes**: `lead`'s controls, tops aligned, then `said` (a
/// [`message`] or a [`sentence`]) beside them while it has half the row
/// there, and its floor ([`message_floor`]), and on a line of its own, at the whole width, where it has not.
/// A sentence beside controls is laid out in what they leave it, and
/// never under its floor, so without the second line a long control pushes
/// it past the edge.
pub(crate) fn led<R>(
    ui: &mut egui::Ui,
    lead: impl FnOnce(&mut egui::Ui),
    said: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let row = egui::vec2(column_left(ui).width(), ui.spacing().interact_size.y);
    let beside = egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true);
    ui.allocate_ui_with_layout(row, beside, |ui| {
        lead(ui);
        let left = ui.available_size_before_wrap().x;
        if left < row.x / 2.0 || left < message_floor(ui) {
            ui.end_row();
        }
        said(ui)
    })
    .inner
}

/// A button in a wrapping row, its label whole: one too long for what is
/// left of the row starts a row of its own, and wraps where it is wider
/// than a row.
pub(crate) fn whole_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let wide = button_width(ui, label);
    place(ui, wide);
    ui.add(egui::Button::new(label).wrap())
}

/// **One offer, drawn**: its button where it is an act this viewer
/// takes, answering what a click took; its words where it is not. A
/// [`crate::recourse::Lead`] opens an editor in place of the one open,
/// and `loses` answers what its hover says that lets go of.
pub(crate) fn offer_control(
    ui: &mut egui::Ui,
    offer: &crate::recourse::Offer,
    theme: &Theme,
    loses: Loses<'_>,
) -> Option<Taken> {
    offer_labelled(ui, offer, None, theme, loses)
}

/// [`offer_control`], its button labelled `act` where there is one, and
/// the offer's own label then on hover.
fn offer_labelled(
    ui: &mut egui::Ui,
    offer: &crate::recourse::Offer,
    act: Option<&str>,
    theme: &Theme,
    loses: Loses<'_>,
) -> Option<Taken> {
    use crate::recourse::Offer;
    let button = |ui: &mut egui::Ui| {
        let label = offer.label()?;
        Some(match act {
            Some(act) => whole_button(ui, act).on_hover_text(label),
            None => whole_button(ui, label),
        })
    };
    match offer {
        Offer::Commit(commit) => {
            let button = button(ui)?;
            match commit.hover {
                Some(says) => button.on_hover_text(says),
                None => button,
            }
            .clicked()
            .then(|| Taken::Op(commit.op.clone()))
        }
        Offer::Lead(lead) => {
            let button = button(ui)?;
            match loses(lead) {
                Some(goes) => button.on_hover_text(goes),
                None => button,
            }
            .clicked()
            .then(|| Taken::Lead(lead.clone()))
        }
        Offer::Checking(label) => {
            let button = egui::Button::new(label.as_str()).wrap();
            gated_button(ui, button, Some(crate::nodes::Waits::TRIAL), None);
            None
        }
        Offer::Unoffered(act) => {
            trial_words(ui, act.words(), None, theme);
            None
        }
        Offer::LastSaid(act) => {
            trial_words(
                ui,
                act.words(),
                Some(crate::nodes::Waits::TRIAL.to_owned()),
                theme,
            );
            None
        }
    }
}

/// **The last run's steps are not drawn as this one's.**
#[cfg(test)]
mod trial_words_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::panic)]

    use eframe::egui;

    use crate::recourse::{Offer, Unoffered};

    /// The alpha `offer`'s words are painted in, out of 255.
    fn alpha(offer: &Offer) -> u8 {
        let ctx = egui::Context::default();
        let theme = crate::theme::Theme::DEFAULT;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            super::offer_control(ui, offer, &theme, &|_| None);
        });
        output.textures_delta.clear();
        let words: Vec<u8> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => text
                    .galley
                    .rows
                    .iter()
                    .flat_map(|row| &row.visuals.mesh.vertices)
                    .map(|vertex| vertex.color.a())
                    .max(),
                _ => None,
            })
            .collect();
        let [alpha] = words[..] else {
            panic!("one line of words: {words:?}")
        };
        alpha
    }

    /// Red if a pane says the last document's steps in the look it says
    /// this one's in.
    #[test]
    fn the_last_trials_words_are_dimmed_while_the_next_is_out() {
        let steps = || Unoffered::Steps("place it there".to_owned());
        let (last, now) = (
            alpha(&Offer::LastSaid(steps())),
            alpha(&Offer::Unoffered(steps())),
        );
        assert!(last < now, "{last} against {now}");
    }
}

/// **A kernel sentence drawn by [`sentence`]**: a mention inside one
/// laid-out, wrapped galley is hit on its own characters and nowhere
/// else, it is a link only for the document on screen while that
/// document holds it, and the sentence wraps where its text does.
#[cfg(test)]
mod sentence_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used, clippy::panic)]

    use eframe::egui;
    use pncad::document::{Doc, DocumentId, ProfileProgram, RecipeNodeId, Sentence, Speaker};

    use crate::session::{DocSession, SessionOp};

    use crate::pane::headless::Landed;
    use crate::session::Selection;

    /// Narrow enough that [`said`] wraps to several rows, the mention
    /// on one past the first.
    const REGION: f32 = 260.0;

    /// The plate fixture, and its extrude.
    fn plate() -> (Doc<ProfileProgram>, RecipeNodeId) {
        let (doc, _) =
            crate::scene::plate_with_hole(pncad::tolerance::witness()).expect("the plate fixture");
        let extrude = doc.ids()[1];
        (doc, extrude)
    }

    /// A refusal-length sentence naming `node` as `by` says it, with
    /// words on both sides.
    fn said(by: Speaker<'_>, doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Sentence {
        pncad::document::sentence!(
            "the chain does not close yet — its last step reads ",
            by.mention(&doc.spoken(node)),
            " which is not the start of the loop it began",
        )
    }

    /// One frame of `said` drawn in [`REGION`] on `ctx` against
    /// `on_screen`, with `events`: what it painted, and what a click
    /// selected.
    fn frame(
        ctx: &egui::Context,
        said: &Sentence,
        on_screen: &Doc<ProfileProgram>,
        events: Vec<egui::Event>,
    ) -> (Vec<Landed>, Option<Selection>) {
        let mut selects = None;
        let mut output = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                ui.allocate_ui(egui::vec2(REGION, 400.0), |ui| {
                    selects = super::sentence(ui, said, on_screen, None);
                });
            },
        );
        output.textures_delta.clear();
        (crate::pane::headless::landed_in(&output.shapes), selects)
    }

    /// What a click at `at` selects, on a context that has drawn the
    /// sentence once.
    fn click(
        said: &Sentence,
        on_screen: &Doc<ProfileProgram>,
        at: egui::Pos2,
    ) -> Option<Selection> {
        let ctx = egui::Context::default();
        let _ = frame(&ctx, said, on_screen, Vec::new());
        let _ = frame(&ctx, said, on_screen, vec![egui::Event::PointerMoved(at)]);
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        frame(&ctx, said, on_screen, vec![press(true), press(false)]).1
    }

    /// The one galley the sentence painted.
    fn galley(said: &Sentence, on_screen: &Doc<ProfileProgram>) -> Landed {
        let (painted, _) = frame(&egui::Context::default(), said, on_screen, Vec::new());
        let [only] = &painted[..] else {
            panic!("a sentence is one galley: {painted:?}")
        };
        only.clone()
    }

    /// **A click lands on the mention's characters and on nothing
    /// beside them**, inside one wrapped galley: its first and last
    /// characters select the node; the characters either side of it and
    /// a point past a row's end select nothing.
    ///
    /// *Breaks if* a click is mapped to the wrong run (an off-by-one at
    /// the cursor, or a run boundary counted in bytes rather than
    /// characters), or a point outside every glyph is taken as the
    /// nearest one.
    #[test]
    fn a_click_selects_the_mention_it_lands_on_and_nothing_beside_it() {
        let (doc, extrude) = plate();
        let said = said(Speaker::of(&doc), &doc, extrude);
        let landed = galley(&said, &doc);
        assert!(
            landed.rows.len() >= 3,
            "the sentence wraps at {REGION}: {:?}",
            landed.rows
        );
        let name = crate::nodes::name_of(&doc, extrude);
        let start = landed.text[..landed.text.find(&name).expect("the mention is painted")]
            .chars()
            .count();
        let end = start + name.chars().count();
        let [first, last, before, after] =
            [start, end - 1, start - 1, end].map(|index| landed.char_centre(index));
        assert!(
            first.y > landed.rows[0].max.y,
            "the mention is on a row past the first, so a row's offset counts"
        );
        let short = landed.rows.last().expect("a painted sentence has rows");
        assert!(
            short.max.x < landed.allocated.max.x - 2.0,
            "the last row stops short of the galley's edge: {short:?}"
        );
        let past_row_end = egui::pos2(landed.allocated.max.x - 1.0, short.center().y);
        for (at, selects, what) in [
            (first, Some(Selection::Node(extrude)), "its first character"),
            (last, Some(Selection::Node(extrude)), "its last character"),
            (before, None, "the character before it"),
            (after, None, "the character after it"),
            (past_row_end, None, "past the last row's end"),
        ] {
            assert_eq!(
                click(&said, &doc, at),
                selects,
                "a click on {what}, at {at:?}"
            );
        }
    }

    /// Where the run reading `name` in `said`'s galley is, drawn against
    /// `on_screen`.
    fn mention_at(said: &Sentence, on_screen: &Doc<ProfileProgram>, name: &str) -> egui::Pos2 {
        galley(said, on_screen)
            .at(name)
            .expect("the mention is painted")
    }

    /// Whether some run of `said` is drawn in a voice of its own — the
    /// link's — rather than the words'.
    fn is_voiced_apart(said: &Sentence, on_screen: &Doc<ProfileProgram>) -> bool {
        galley(said, on_screen).ink.is_none()
    }

    /// **A mention of another document's node is words**: the same
    /// node, said by a document with another identity, drawn against
    /// the plate, is neither underlined in the link's voice nor
    /// clicked through.
    ///
    /// *Breaks if* a link is decided by the node's id alone — an id is
    /// not document-scoped, so the click would select whatever this
    /// document holds under it.
    #[test]
    fn a_mention_of_another_documents_node_is_not_a_link() {
        let (doc, extrude) = plate();
        let other = doc
            .clone()
            .under_identity(DocumentId::derive("another part"));
        let name = crate::nodes::name_of(&doc, extrude);
        let here = said(Speaker::of(&doc), &doc, extrude);
        let there = said(Speaker::of(&other), &other, extrude);
        assert!(
            is_voiced_apart(&here, &doc),
            "the document's own mention is a link"
        );
        assert!(
            !is_voiced_apart(&there, &doc),
            "another document's mention is drawn as words"
        );
        assert_eq!(
            click(&there, &doc, mention_at(&there, &doc, &name)),
            None,
            "and a click on it selects nothing"
        );
    }

    /// **A node the document no longer holds is words**: a profile
    /// added, mentioned, then undone is a link while the document holds
    /// it and words once it does not.
    ///
    /// *Breaks if* a link is decided by the mention's document alone.
    #[test]
    fn a_node_the_document_no_longer_holds_is_not_a_link() {
        let (doc, _) = plate();
        let mut session = DocSession::inline(doc, pncad::tolerance::witness());
        session.perform(SessionOp::AddProfile {
            loops: vec![
                pncad::document::LoopProgram::circle(0.02, 0.0, 0.005)
                    .expect("a finite circle")
                    .into(),
            ],
        });
        let added = *session
            .committed_doc()
            .ids()
            .last()
            .expect("the profile is added");
        let held = session.committed_doc().clone();
        let mentioned = said(Speaker::of(&held), &held, added);
        let name = crate::nodes::name_of(&held, added);
        assert_eq!(
            click(&mentioned, &held, mention_at(&mentioned, &held, &name)),
            Some(Selection::Node(added)),
            "a link while the document holds it"
        );
        session.perform(SessionOp::Undo);
        let after = session.committed_doc();
        assert!(after.node(added).is_none(), "the undo took the profile out");
        assert!(
            !is_voiced_apart(&mentioned, after),
            "drawn as words once the document does not hold it"
        );
        assert_eq!(
            click(&mentioned, after, mention_at(&mentioned, after, &name)),
            None,
            "and a click on it selects nothing"
        );
    }

    /// **A sentence wraps where its text does**: a refusal-length
    /// sentence with a mention in it, drawn by [`super::sentence`], lands
    /// in the same rows as its text drawn by [`super::message`], at
    /// three region widths.
    ///
    /// *Breaks if* the widget lays its runs out in a font, a wrap mode
    /// or a width of its own, or breaks a line at a run boundary.
    #[test]
    fn a_sentence_wraps_where_its_text_does() {
        let (doc, extrude) = plate();
        let said = said(Speaker::of(&doc), &doc, extrude);
        let text = crate::nodes::said(&said);
        for width in [200.0, 260.0, 420.0] {
            let rows = |draw: &dyn Fn(&mut egui::Ui)| {
                let painted = crate::pane::headless::landed(|ui| {
                    ui.allocate_ui(egui::vec2(width, 400.0), |ui| draw(ui));
                });
                crate::pane::headless::find(&painted, &text).rows.clone()
            };
            let drawn = rows(&|ui| {
                super::sentence(ui, &said, &doc, None);
            });
            let message = rows(&|ui| {
                super::message(ui, text.as_str());
            });
            assert!(drawn.len() > 1, "the sentence wraps at {width}");
            assert_eq!(drawn, message, "the rows at {width}");
        }
    }

    /// **A sentence that holds a link selects and copies as a message
    /// does**: a drag across the whole galley, then a copy, puts the
    /// sentence's text, mention included, on the clipboard.
    ///
    /// *Breaks if* the link path paints its galley itself rather than
    /// through a label, which takes away egui's text selection.
    #[test]
    fn a_linked_sentence_selects_and_copies_its_text() {
        let (doc, extrude) = plate();
        let said = said(Speaker::of(&doc), &doc, extrude);
        let landed = galley(&said, &doc);
        let start = landed.char_centre(0);
        let end = landed.char_centre(landed.text.chars().count() - 1);
        let ctx = egui::Context::default();
        let button = |pressed, at| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let mut copied = Vec::new();
        for events in [
            Vec::new(),
            vec![egui::Event::PointerMoved(start)],
            vec![button(true, start)],
            vec![egui::Event::PointerMoved(end)],
            vec![button(false, end)],
            vec![egui::Event::Copy],
        ] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.allocate_ui(egui::vec2(REGION, 400.0), |ui| {
                        super::sentence(ui, &said, &doc, None);
                    });
                },
            );
            output.textures_delta.clear();
            copied.extend(
                output
                    .platform_output
                    .commands
                    .into_iter()
                    .filter_map(|command| match command {
                        egui::OutputCommand::CopyText(text) => Some(text),
                        _ => None,
                    }),
            );
        }
        let text = crate::nodes::said(&said);
        assert!(
            copied
                .iter()
                .any(|copy| copy.contains(&crate::nodes::name_of(&doc, extrude))
                    && text.contains(copy.as_str())
                    && copy.len() > text.len() / 2),
            "the copy is the sentence's text, its mention in it: {copied:?} of {text:?}"
        );
    }

    /// **The mention under the pointer is drawn on the hover ground**,
    /// and the sentence's words are not: hovering the mention paints a
    /// filled box in egui's hovered fill under it; hovering the words
    /// paints none.
    ///
    /// *Breaks if* a link's only hover feedback is the cursor icon.
    #[test]
    fn a_hovered_mention_is_drawn_on_the_hover_ground() {
        let (doc, extrude) = plate();
        let said = said(Speaker::of(&doc), &doc, extrude);
        let landed = galley(&said, &doc);
        let name = crate::nodes::name_of(&doc, extrude);
        let grounds = |at: egui::Pos2| {
            let ctx = egui::Context::default();
            let mut found = 0;
            for events in [Vec::new(), vec![egui::Event::PointerMoved(at)]] {
                let fill = egui::Visuals::default().widgets.hovered.weak_bg_fill;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        ui.allocate_ui(egui::vec2(REGION, 400.0), |ui| {
                            super::sentence(ui, &said, &doc, None);
                        });
                    },
                );
                output.textures_delta.clear();
                fn count(shape: &egui::Shape, fill: egui::Color32) -> usize {
                    match shape {
                        egui::Shape::Rect(rect) if rect.fill == fill => 1,
                        egui::Shape::Vec(inner) => inner.iter().map(|s| count(s, fill)).sum(),
                        _ => 0,
                    }
                }
                found = output
                    .shapes
                    .iter()
                    .map(|clipped| count(&clipped.shape, fill))
                    .sum();
            }
            found
        };
        assert!(
            grounds(landed.at(&name).expect("the mention is painted")) > 0,
            "the hovered mention is on the hover ground"
        );
        assert_eq!(
            grounds(landed.at("the chain").expect("the words are painted")),
            0,
            "hovered words are not"
        );
    }

    /// **A node's mention is drawn by its name alone** (GUI-DESIGN G4):
    /// the galley of a sentence of one mention reads the viewer's
    /// spelling of it, linked or not — the text `frame::Message::new`'s
    /// mark rule reads — and never its tag.
    ///
    /// *Breaks if* the widget spells a mention another way.
    #[test]
    fn a_mention_is_drawn_by_its_name_alone() {
        let (doc, extrude) = plate();
        let other = doc
            .clone()
            .under_identity(DocumentId::derive("another part"));
        for by in [Speaker::of(&doc), Speaker::of(&other), Speaker::TAG] {
            let said = pncad::document::sentence!(by.mention(&doc.spoken(extrude)));
            let mention = said.mentions().next().expect("one mention").clone();
            let drawn = galley(&said, &doc).text;
            assert_eq!(
                drawn,
                crate::nodes::said(&Sentence::from(mention)),
                "drawn as the viewer names it"
            );
            assert!(
                !drawn.contains(&test_utils::refusal::tag(extrude.0.digest())),
                "never its tag: {drawn}"
            );
        }
    }

    /// **A refusal's kernel payload keeps its mentions**: a placement
    /// draft that would not stand, refused for the placement's unset
    /// freedom, names the placement as a link in the document that
    /// raised it — the fault is said, never spelled into words first.
    ///
    /// *Breaks if* `Refusal::write` spells a payload that has `Say`
    /// before it writes the sentence.
    #[test]
    fn a_refusals_said_payload_names_its_node_as_a_link() {
        let (doc, _) = plate();
        let placement = doc.ids()[2];
        let refusal = crate::session::Refusal::PlacementFails {
            fault: Some(Box::new(pncad::document::MateFault::Unpinned {
                placement,
                free: 1,
            })),
        };
        let said = refusal.said(Speaker::of(&doc), None);
        assert!(
            said.mentions()
                .any(|mention| crate::relations::link(&doc, mention)
                    == Some(Selection::Node(placement))),
            "the placement is a link: {said:?}"
        );
    }
}

/// Review of PR 10166: a losing button in a row that wraps.
#[cfg(all(test, feature = "app"))]
mod review_narrow_losing {
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use eframe::egui;

    /// One frame of a row of `before` and a losing button in a column
    /// `width` wide: the button's rows, its left edge past the column's,
    /// its right edge past the column's, and the passes the frame took.
    fn frame(ctx: &egui::Context, width: f32, before: &str) -> (usize, f32, f32, u64) {
        let first = ctx.cumulative_pass_nr();
        let edges = core::cell::Cell::new((0.0, 0.0));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(900.0, 600.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            ui.set_max_width(width);
            super::column(ui, |ui| {
                edges.set((ui.max_rect().left(), ui.max_rect().right()));
                super::row(ui, |ui| {
                    ui.label(before);
                    super::losing(ui, "review", (), |ui| ui.button("Discard pending changes"));
                });
            });
        });
        output.textures_delta.clear();
        let run = crate::app::drive::landed_in(&output.shapes)
            .into_iter()
            .find(|run| run.text.contains("Discard"))
            .expect("the button");
        let (left, right) = edges.get();
        (
            run.rows.len(),
            run.allocated.left() - left,
            run.allocated.right() - right,
            ctx.cumulative_pass_nr() - first,
        )
    }

    /// Where the row has no room left for the button it starts a line,
    /// rather than breaking its words in what is left.
    #[test]
    fn a_losing_button_starts_a_line_before_it_breaks_its_words() {
        let mut bad = Vec::new();
        for width in (180..=320).step_by(10) {
            let ctx = egui::Context::default();
            for _ in 0..3 {
                frame(&ctx, width as f32, "Close");
            }
            let (rows, left, past, passes) = frame(&ctx, width as f32, "a mate on it");
            if rows > 1 || past > 1.0 {
                bad.push(format!(
                    "{width}: {rows} rows at {left}, {past} past, {passes}"
                ));
            }
            let fresh = egui::Context::default();
            let (rows, left, past, passes) = frame(&fresh, width as f32, "a mate on it");
            if rows > 1 || past > 1.0 {
                bad.push(format!(
                    "fresh {width}: {rows} rows at {left}, {past} past, {passes}"
                ));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// At rest it asks for no second pass, at any width.
    #[test]
    fn a_losing_button_at_rest_asks_for_nothing() {
        let ctx = egui::Context::default();
        for width in (120..=320).step_by(1) {
            for _ in 0..2 {
                frame(&ctx, width as f32, "a mate on it");
            }
            let first = frame(&ctx, width as f32, "a mate on it");
            let again = frame(&ctx, width as f32, "a mate on it");
            assert_eq!(first, again, "{width}");
            assert_eq!(first.3, 1, "{width}: {first:?}");
        }
    }

    /// How it is laid out is decided by the width, not by the widths it
    /// has had.
    #[test]
    fn a_losing_button_lands_where_its_width_says() {
        let mut bad = Vec::new();
        for width in (120..=320).step_by(5) {
            let mut seen = Vec::new();
            for start in [900.0, 100.0] {
                let ctx = egui::Context::default();
                for _ in 0..3 {
                    frame(&ctx, start, "a mate on it");
                }
                for _ in 0..2 {
                    frame(&ctx, width as f32, "a mate on it");
                }
                seen.push(frame(&ctx, width as f32, "a mate on it"));
            }
            if seen[0] != seen[1] {
                bad.push(format!("{width}: {seen:?}"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
