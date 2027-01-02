//! **Where the keyboard goes on from a field that Enter or Escape
//! left.** egui opens a value field as Tab reaches it, and gives the
//! keyboard to nothing as Enter leaves it, so of its own an Enter on a
//! field just reached closes it, and the Tab after an Enter starts over
//! at the window's first control. Two rules stand in for that:
//!
//! - **Enter on a value field that Tab or an arrow key has just reached
//!   opens it**: it keeps the keyboard, all of its text selected, for
//!   the next thing typed to replace. An Enter after anything typed, or
//!   after that first Enter, lands the value and leaves the field.
//! - **Tab goes on from the field the keyboard last left** by Enter or
//!   Escape, and Shift+Tab back from it, for as long as it is drawn. The
//!   keyboard is on nothing until then, so the window's own keys are
//!   heard. A press of the pointer ends it: that person is elsewhere.
//!
//! When each applies is read off the one record of the field with the
//! keyboard ([`super::typing`]), between frames, for every text field in
//! the window at once, so no pane has a rule of its own. What each does to
//! a field is here.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// The mark a value's plain text field leaves under its own id
/// ([`holds_a_value`]).
#[derive(Clone, Copy, Debug)]
struct Value;

/// That the edit of a field [`holds_a_value`] marks has had a click or a
/// drag ([`super::click_selects`]), kept under its id while it has the
/// keyboard.
#[derive(Clone, Copy, Debug)]
struct Pointed;

/// **`field` is a text field that holds a value** and that no
/// `egui::DragValue` draws. Its keyboard then does what a value field's
/// does: its text is selected as a key reaches it and at the first click
/// of an edit ([`super::click_selects`]), and an Enter opens it. Called
/// once `field` is drawn.
pub(crate) fn holds_a_value(field: &egui::Response) {
    // A mark left by an edit that lost the keyboard undrawn is no mark of
    // this one.
    let had = !field.gained_focus()
        && (field.ctx).data(|data| data.get_temp::<Pointed>(field.id).is_some());
    let pointed = field.has_focus() && super::click_selects(field, had);
    (field.ctx).data_mut(|data| {
        data.insert_temp(field.id, Value);
        if pointed {
            data.insert_temp(field.id, Pointed);
        } else {
            data.remove::<Pointed>(field.id);
        }
    });
}

fn marked(ctx: &egui::Context, field: egui::Id) -> bool {
    ctx.data(|data| data.get_temp::<Value>(field)).is_some()
}

/// **A key has reached `field`**: a plain field's text is selected, as a
/// `DragValue` selects its own.
pub(super) fn arrive(ctx: &egui::Context, field: egui::Id) {
    if marked(ctx, field) {
        super::select_all(ctx, field);
    }
}

/// **Open `field`, which an Enter has just left**, where it holds a value:
/// answers whether it does. A name's or a label's field has no edit to
/// open, and Enter leaves it at the first press.
pub(super) fn open(ctx: &egui::Context, field: egui::Id) -> bool {
    if marked(ctx, field) {
        ctx.memory_mut(|memory| memory.request_focus(field));
        super::select_all(ctx, field);
        return true;
    }
    // A `DragValue` keeps its open text under its own id.
    let dragged = ctx.data(|data| data.get_temp::<String>(field)).is_some();
    if dragged {
        super::type_over(ctx, field);
    }
    dragged
}

/// **Give the keyboard back to `field` for the Tab the next frame begins
/// with**, which egui moves on from what has it: answers whether `field`
/// is still drawn.
pub(super) fn go_on(ctx: &egui::Context, field: egui::Id) -> bool {
    let drawn = ctx.read_response(field).is_some();
    if drawn {
        ctx.memory_mut(|memory| memory.request_focus(field));
    }
    drawn
}
