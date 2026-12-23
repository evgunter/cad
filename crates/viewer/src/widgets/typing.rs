//! **What a text field that has the keyboard makes of the keys that also
//! mean something to the document** (`app::keys`): how far its own undo
//! reaches, and leaving it.
//!
//! egui keeps a field's undo under the field's id for as long as the
//! context lives, and each of its points is a text and where the caret
//! stood in it. Here a field's undo is of ONE typing in it, begun when it
//! takes the keyboard ([`between_frames`]), and a step is a change of the
//! TEXT, since a caret that moves takes back nothing a person typed.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// The text field that had the keyboard, kept to see it leave.
#[derive(Clone, Copy, Debug)]
struct Typing(egui::Id);

/// Where [`Typing`] is kept.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::typing")
}

/// Which way a step goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// Undo.
    Back,
    /// Redo.
    Forward,
}

/// **What the field with the keyboard does with one undo or redo.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    /// Its text changes after this many of egui's own steps, the ones
    /// before the last moving the caret alone.
    Steps(usize),
    /// It has been typed in, or its caret moved, since its last point:
    /// one of egui's steps goes back to that point, and only then can be
    /// asked whether the text changed ([`only_moved_the_caret`]).
    Unsettled,
}

/// The text field that has the keyboard.
pub(crate) fn focused(ctx: &egui::Context) -> Option<egui::Id> {
    ctx.text_edit_focused()
        .then(|| ctx.memory(egui::Memory::focused))
        .flatten()
}

/// **A field's undo ends where its typing does**: called between frames,
/// it clears the undo of the field the keyboard has left, so that the
/// next typing in that field cannot be undone into this one's text.
pub(crate) fn between_frames(ctx: &egui::Context) {
    let now = focused(ctx);
    let was = ctx.data(|data| data.get_temp::<Typing>(home()));
    if let Some(Typing(was)) = was.filter(|was| Some(was.0) != now)
        && let Some(mut state) = egui::TextEdit::load_state(ctx, was)
    {
        state.clear_undoer();
        state.store(ctx, was);
    }
    ctx.data_mut(|data| match now {
        Some(now) => {
            data.insert_temp(home(), Typing(now));
        }
        None => data.remove::<Typing>(home()),
    });
}

/// A text, and where the caret stood in it.
type Point = (egui::text::CCursorRange, String);

/// The point `undoer` last kept, which is what its field holds while
/// nothing is unsettled.
fn kept(undoer: &egui::util::undoer::Undoer<Point>) -> Option<Point> {
    // egui answers its last point to any state that is not that point.
    let other = (egui::text::CCursorRange::default(), "\0".to_owned());
    undoer.clone().undo(&other).cloned()
}

/// **How far the field with the keyboard takes a step in `way` itself**:
/// `None` where no field has the keyboard, or the one that has it has
/// nothing to take back or put back.
pub(crate) fn reach(ctx: &egui::Context, way: Way) -> Option<Reach> {
    let id = focused(ctx)?;
    let mut undoer = egui::TextEdit::load_state(ctx, id)?.undoer();
    if undoer.is_in_flux() {
        // A change since the last point leaves nothing to put back.
        return (way == Way::Back).then_some(Reach::Unsettled);
    }
    let held = kept(&undoer)?;
    let mut at = held.clone();
    let mut steps = 0;
    loop {
        at = match way {
            Way::Back => undoer.undo(&at),
            Way::Forward => undoer.redo(&at),
        }?
        .clone();
        steps += 1;
        if at.1 != held.1 {
            return Some(Reach::Steps(steps));
        }
    }
}

/// **Whether the undo the field `id` was just handed moved its caret and
/// nothing else** ([`Reach::Unsettled`]), while it still has the keyboard.
pub(crate) fn only_moved_the_caret(ctx: &egui::Context, id: egui::Id) -> bool {
    if focused(ctx) != Some(id) {
        return false;
    }
    let undoer = egui::TextEdit::load_state(ctx, id)
        .unwrap_or_default()
        .undoer();
    let Some(now) = kept(&undoer).filter(|_| !undoer.is_in_flux()) else {
        return false;
    };
    // The text it came from is the first it would put back.
    undoer
        .clone()
        .redo(&now)
        .is_none_or(|(_, text)| *text == now.1)
}

/// **Leave the text field that has the keyboard**, as a click elsewhere
/// does: called before a frame draws, so that the field, drawn in it,
/// hands over what was typed.
pub(crate) fn leave(ctx: &egui::Context) {
    if let Some(id) = focused(ctx) {
        ctx.memory_mut(|memory| memory.surrender_focus(id));
    }
}
