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
//! Both are asked between frames ([`between_frames`]) of every text field
//! in the window at once, so no pane has a rule of its own.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// Where this module keeps its record.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::tabbing")
}

/// The mark a value's plain text field leaves under its own id
/// ([`holds_a_value`]).
#[derive(Clone, Copy, Debug)]
struct Value;

/// **`field` is a text field that holds a value**: a formula's, which no
/// `egui::DragValue` draws. Its keyboard then does what a value field's
/// does: its text is selected as a key reaches it, and an Enter opens it.
pub(crate) fn holds_a_value(field: &egui::Response) {
    (field.ctx).data_mut(|data| data.insert_temp(field.id, Value));
}

/// What one frame's keys and pointer did, as far as the rules ask.
#[derive(Clone, Copy, Debug, Default)]
struct Did {
    /// Tab, Shift+Tab or an arrow key: egui moves the keyboard on each.
    moved: bool,
    /// Tab or Shift+Tab.
    tabbed: bool,
    /// Enter.
    enter: bool,
    /// Escape.
    escape: bool,
    /// Any other key, text, or an edit of it.
    typed: bool,
    /// A pointer button went down.
    pressed: bool,
}

impl Did {
    fn of(events: &[egui::Event]) -> Self {
        let mut did = Self::default();
        for event in events {
            match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => match key {
                    egui::Key::Tab if !modifiers.any() || modifiers.shift_only() => {
                        did.moved = true;
                        did.tabbed = true;
                    }
                    egui::Key::ArrowUp
                    | egui::Key::ArrowDown
                    | egui::Key::ArrowLeft
                    | egui::Key::ArrowRight
                        if !modifiers.any() =>
                    {
                        did.moved = true;
                    }
                    egui::Key::Enter => did.enter = true,
                    egui::Key::Escape => did.escape = true,
                    _ => did.typed = true,
                },
                egui::Event::Text(_)
                | egui::Event::Paste(_)
                | egui::Event::Cut
                | egui::Event::Ime(_) => did.typed = true,
                egui::Event::PointerButton { pressed: true, .. } => did.pressed = true,
                _ => {}
            }
        }
        did
    }
}

/// The record kept from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
struct Record {
    /// The text field that has the keyboard.
    editing: Option<egui::Id>,
    /// Whether a key moved the keyboard to it and nothing has been typed
    /// there since.
    reached: bool,
    /// The text field Enter or Escape left, the keyboard on nothing
    /// since.
    left: Option<egui::Id>,
    /// What the last frame did, and whether the one before it moved the
    /// keyboard: egui gives Shift+Tab's a frame late.
    did: Did,
    moved_before: bool,
}

impl Record {
    /// The record after a frame that ended with the keyboard on
    /// `focused`, which is a text field where `text` says so, and whether
    /// `Self::editing`, just left, is to be opened again.
    fn after(self, focused: Option<egui::Id>, text: bool) -> (Self, bool) {
        let did = self.did;
        let editing = focused.filter(|_| text);
        let next = Self {
            editing,
            ..Self::default()
        };
        if did.pressed {
            return (next, false);
        }
        if editing.is_some() {
            let arrived = editing != self.editing;
            let reached = if arrived {
                did.moved || self.moved_before
            } else {
                self.reached && !did.moved
            };
            return (
                Self {
                    reached: reached && !did.typed,
                    ..next
                },
                false,
            );
        }
        if focused.is_some() {
            return (next, false);
        }
        match self.editing {
            Some(_) if did.enter && self.reached && !did.typed => (
                Self {
                    editing: self.editing,
                    ..next
                },
                true,
            ),
            Some(_) if did.enter || did.escape => (
                Self {
                    left: self.editing,
                    ..next
                },
                false,
            ),
            Some(_) => (next, false),
            None => (
                Self {
                    left: self.left,
                    ..next
                },
                false,
            ),
        }
    }
}

/// **Apply the two rules between one frame and the next**, where `input`
/// begins the next: called from `eframe::App::raw_input_hook`, after
/// what takes an Escape out of `input` has.
///
/// A formula's text field is selected here as a key reaches it too, as a
/// `DragValue` selects its own.
pub(crate) fn between_frames(ctx: &egui::Context, input: &egui::RawInput) {
    let record = ctx
        .data(|data| data.get_temp::<Record>(home()))
        .unwrap_or_default();
    let moved_before = record.did.moved;
    let focused = ctx.memory(egui::Memory::focused);
    let before = record.editing;
    let (mut record, open) = record.after(focused, ctx.text_edit_focused());
    if let Some(field) = record.editing {
        // A value field alone has an edit to open: a name's or a label's
        // field is one that Enter leaves at the first press. A
        // `DragValue` keeps its open text under its own id.
        let dragged = || ctx.data(|data| data.get_temp::<String>(field)).is_some();
        let formula = ctx.data(|data| data.get_temp::<Value>(field)).is_some();
        if formula {
            if open {
                ctx.memory_mut(|memory| memory.request_focus(field));
            }
            if open || (record.reached && record.editing != before) {
                super::select_all(ctx, field);
            }
        } else if open && dragged() {
            super::type_over(ctx, field);
        } else if open {
            record = Record {
                left: Some(field),
                ..Record::default()
            };
        }
    }
    record.did = Did::of(&input.events);
    record.moved_before = moved_before;
    if record.did.tabbed
        && let Some(field) = record.left
        && ctx.read_response(field).is_some()
    {
        // egui moves on from what has the keyboard as the frame begins.
        ctx.memory_mut(|memory| memory.request_focus(field));
    }
    ctx.data_mut(|data| data.insert_temp(home(), record));
}
