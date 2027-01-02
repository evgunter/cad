//! **The text field that has the keyboard**: the one record of it, and
//! the one answer to whether a person has typed in it. Every rule about a
//! field between frames reads these: how far its own undo reaches and
//! leaving it (`app::keys`), what Enter and Tab make of it
//! ([`super::tabbing`]), whose an Escape is ([`super::escape`]),
//! whether an edit has begun ([`super::value_field_ops`]), and whether a
//! click selects the text ([`super::click_selects`]).
//!
//! The record is written between frames, in this order: what the last
//! frame left ([`between_frames`]), then what the next is handed
//! ([`handed`]). So it says where the keyboard was as a frame began, for
//! as long as that frame draws. **A key that moves the keyboard or leaves a
//! field is the last thing its frame is handed** ([`ends_the_frame`]), so
//! what was pressed after it is read where the keyboard then is.
//!
//! egui keeps a field's undo under the field's id for as long as the
//! context lives, and each of its points is a text and where the caret
//! stood in it. Here a field's undo is of ONE typing in it, begun when it
//! takes the keyboard ([`between_frames`]), and a step is a change of the
//! TEXT, since a caret that moves takes back nothing a person typed.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

use super::tabbing;
use crate::session::refuse::Step;

/// The record, as the frame before left it and the next was handed it.
#[derive(Clone, Copy, Debug, Default)]
struct Typing {
    /// The text field that has the keyboard.
    field: Option<egui::Id>,
    /// Whether a person has typed in it ([`types`]) since it took the
    /// keyboard, or since an Enter opened it.
    typed: bool,
    /// Whether a key moved the keyboard to it, and it is not open yet: an
    /// Enter opens it.
    reached: bool,
    /// The text field that the keyboard last left for nothing, by a key.
    left: Option<egui::Id>,
    /// What the frame was handed.
    now: Did,
    /// What the one before it was: egui does a Shift+Tab's move, and
    /// draws the field that an arrow key reaches, a frame late.
    before: Did,
}

/// What one frame's keys and pointer did, as far as the rules ask.
#[derive(Clone, Copy, Debug, Default)]
struct Did {
    /// Tab, Shift+Tab or an arrow key: egui moves the keyboard on each.
    moved: bool,
    /// Tab or Shift+Tab.
    tabbed: bool,
    /// Shift+Tab.
    back: bool,
    /// Enter.
    enter: bool,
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
                        did.back |= modifiers.shift;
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
                    _ => {}
                },
                egui::Event::PointerButton { pressed: true, .. } => did.pressed = true,
                _ => {}
            }
        }
        did
    }
}

/// **Whether `event` types in the field with the keyboard**: text, a
/// paste, a cut, a deletion, or what an input method commits. What it is
/// still composing is not in the field yet, and a modifier or an arrow
/// changes no text.
fn types(event: &egui::Event) -> bool {
    match event {
        egui::Event::Text(_)
        | egui::Event::Paste(_)
        | egui::Event::Cut
        | egui::Event::Key {
            key: egui::Key::Backspace | egui::Key::Delete,
            pressed: true,
            ..
        } => true,
        egui::Event::Ime(
            ime @ (egui::ImeEvent::Commit(_) | egui::ImeEvent::DeleteSurrounding { .. }),
        ) => composes(ime),
        _ => false,
    }
}

/// Where [`Typing`] is kept.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::typing")
}

fn record(ctx: &egui::Context) -> Typing {
    ctx.data(|data| data.get_temp::<Typing>(home()))
        .unwrap_or_default()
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

/// The text field that had the keyboard as the frame being drawn began.
pub(crate) fn began_in(ctx: &egui::Context) -> Option<egui::Id> {
    record(ctx).field
}

/// **Whether a person has typed in `field`** since it took the keyboard,
/// this frame's typing included.
pub(crate) fn typed_in(ctx: &egui::Context, field: egui::Id) -> bool {
    let was = record(ctx);
    was.typed && was.field == Some(field)
}

/// **Take up what the last frame left**, between it and the next: which
/// text field has the keyboard, whether the Enter it was handed opens the
/// field that a key had just reached ([`tabbing::open`]), and which field
/// the keyboard left for nothing.
///
/// A field's undo begins where its typing does, so that of a field which
/// has just taken the keyboard, or been opened, is cleared. What egui kept
/// before is of an earlier typing in it, or the number that a driven field
/// shows until its expression replaces it.
pub(crate) fn between_frames(ctx: &egui::Context) {
    let was = record(ctx);
    let mut next = Typing {
        now: was.now,
        before: was.before,
        ..Typing::default()
    };
    if let Some(field) = focused(ctx) {
        next.field = Some(field);
        if was.field == Some(field) {
            next.typed = was.typed;
            next.reached = was.reached && !was.now.moved;
        } else {
            next.reached = (was.now.moved || was.before.moved) && !was.now.pressed;
            begin_undo(ctx, field);
            if next.reached {
                tabbing::arrive(ctx, field);
            }
        }
    } else if ctx.memory(egui::Memory::focused).is_none() && !was.now.pressed {
        match was.field {
            Some(field)
                if was.now.enter && was.reached && !was.typed && tabbing::open(ctx, field) =>
            {
                next.field = Some(field);
                begin_undo(ctx, field);
            }
            // Tab past the window's last control leaves for its first.
            Some(field) => {
                let tabbed_past = was.now.moved || was.before.back;
                next.left = (!tabbed_past).then_some(field);
            }
            None => next.left = was.left,
        }
    }
    ctx.data_mut(|data| data.insert_temp(home(), next));
}

/// Forget what egui keeps to undo in `field`.
fn begin_undo(ctx: &egui::Context, field: egui::Id) {
    if let Some(mut state) = egui::TextEdit::load_state(ctx, field) {
        state.clear_undoer();
        state.store(ctx, field);
    }
}

/// **What the frame about to begin is handed**: whether it types in the
/// field with the keyboard, and, for a Tab with the keyboard on nothing,
/// that it goes on from the field the keyboard left ([`tabbing::go_on`]).
pub(crate) fn handed(ctx: &egui::Context, events: &[egui::Event]) {
    let mut next = record(ctx);
    next.before = next.now;
    next.now = Did::of(events);
    next.typed |= next.field.is_some() && events.iter().any(types);
    if next.now.tabbed
        && let Some(field) = next.left
        && tabbing::go_on(ctx, field)
    {
        next.field = Some(field);
        next.left = None;
    }
    ctx.data_mut(|data| data.insert_temp(home(), next));
}

/// **Whether the keyboard is still moving**: egui does a Shift+Tab's move
/// at the end of the frame after it, and what was pressed since waits.
pub(crate) fn still_moving(ctx: &egui::Context) -> bool {
    record(ctx).now.back
}

/// **Whether `next` waits for the frame after the one handed `events`**: a
/// Tab does for what was typed or clicked before it, which egui, moving the
/// keyboard as the frame begins, would give to the field after.
pub(crate) fn waits(events: &[egui::Event], next: &egui::Event) -> bool {
    Did::of(core::slice::from_ref(next)).tabbed
        && (events.iter())
            .any(|event| types(event) || matches!(event, egui::Event::PointerButton { .. }))
}

/// **Whether `event` is the last thing its frame is handed**: Tab, which
/// moves the keyboard, and Enter, which leaves the field or opens it.
pub(crate) fn ends_the_frame(event: &egui::Event) -> bool {
    let did = Did::of(core::slice::from_ref(event));
    did.tabbed || did.enter
}

/// **Let the record go**, with the field: the document it stood over is
/// another.
pub(crate) fn forget(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<Typing>(home()));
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
    if undoer.is_in_flux() && record(ctx).typed {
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
