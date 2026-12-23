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

use crate::session::refuse::Step;

/// The text field that has the keyboard, as the frame before left it.
#[derive(Clone, Copy, Debug)]
struct Typing {
    field: egui::Id,
    /// Whether it was handed anything typed ([`handed`]).
    typed: bool,
}

/// Where [`Typing`] is kept.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::typing")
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

/// **A field's undo begins where its typing does**: called between frames,
/// it clears the undo of a field that has just taken the keyboard. What
/// egui kept before is of an earlier typing in it, or the number that a
/// driven field shows until its expression replaces it.
pub(crate) fn between_frames(ctx: &egui::Context) {
    let now = focused(ctx);
    let was = ctx.data(|data| data.get_temp::<Typing>(home()));
    if was.map(|was| was.field) == now {
        return;
    }
    if let Some(field) = now
        && let Some(mut state) = egui::TextEdit::load_state(ctx, field)
    {
        state.clear_undoer();
        state.store(ctx, field);
    }
    ctx.data_mut(|data| match now {
        Some(field) => {
            let typed = false;
            data.insert_temp(home(), Typing { field, typed });
        }
        None => data.remove::<Typing>(home()),
    });
}

/// **What the frame about to begin hands the field with the keyboard**, for
/// [`holds_text`].
pub(crate) fn handed(ctx: &egui::Context, events: &[egui::Event]) {
    let typing = events.iter().any(|event| {
        matches!(
            event,
            egui::Event::Text(_)
                | egui::Event::Paste(_)
                | egui::Event::Cut
                | egui::Event::Key {
                    key: egui::Key::Backspace | egui::Key::Delete,
                    pressed: true,
                    ..
                }
        ) || matches!(event, egui::Event::Ime(ime) if composes(ime))
    });
    ctx.data_mut(|data| {
        if let Some(mut was) = data.get_temp::<Typing>(home()) {
            was.typed |= typing;
            data.insert_temp(home(), was);
        }
    });
}

/// **Whether an input method's `ime` types anything**: it also reports
/// that it is there with nothing composed.
pub(crate) fn composes(ime: &egui::ImeEvent) -> bool {
    match ime {
        egui::ImeEvent::Preedit { text, .. } | egui::ImeEvent::Commit(text) => !text.is_empty(),
        egui::ImeEvent::DeleteSurrounding { .. } => true,
        // The two egui no longer sends.
        _ => false,
    }
}

/// **Whether the field with the keyboard holds text a person typed**, and
/// has not entered: what it holds is not what its typing began with.
pub(crate) fn holds_text(ctx: &egui::Context) -> bool {
    let Some(mut undoer) = focused(ctx)
        .and_then(|field| egui::TextEdit::load_state(ctx, field))
        .map(|state| state.undoer())
    else {
        return false;
    };
    let typed = ctx
        .data(|data| data.get_temp::<Typing>(home()))
        .is_some_and(|was| was.typed);
    if undoer.is_in_flux() && typed {
        return true;
    }
    let Some(held) = kept(&undoer) else {
        return false;
    };
    let mut first = held.clone();
    while let Some(before) = undoer.undo(&first) {
        first = before.clone();
    }
    first.1 != held.1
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
pub(crate) fn reach(ctx: &egui::Context, way: Step) -> Option<Reach> {
    let id = focused(ctx)?;
    let mut undoer = egui::TextEdit::load_state(ctx, id)?.undoer();
    if undoer.is_in_flux() {
        // A change since the last point leaves nothing to put back.
        return (way == Step::Undo).then_some(Reach::Unsettled);
    }
    let held = kept(&undoer)?;
    let mut at = held.clone();
    let mut steps = 0;
    loop {
        at = match way {
            Step::Undo => undoer.undo(&at),
            Step::Redo => undoer.redo(&at),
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
