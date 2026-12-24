//! **Escape, read in one place.** Every read of the key in this crate is
//! a call here, so who may act on a frame's Escape is decided once.
//!
//! One Escape does one thing. Its takers:
//!
//! - **egui's own**, which act on what they held when the frame before
//!   ended: a text field with the keyboard (egui drops the focus on
//!   Escape before anything draws), an open popup or menu, a drag in
//!   progress (egui aborts it), a label's selected text. What egui
//!   holds is recorded between frames ([`between_frames`]), after
//!   egui's end of pass and before its next begin, so a menu egui
//!   drops at its own end of pass is not recorded as open.
//! - **this crate's**: a field holding refused text puts back the value
//!   held ([`take_for_refused_text`]). It YIELDS to every one of
//!   egui's takers except its own field's, so an Escape that abandons
//!   a drag or closes a menu leaves refused text standing. And
//!   [`drag_gesture_ops`](super::drag_gesture_ops) tells an abandoned
//!   drag from a release ([`ends_drag`]); the drag is egui's taker, so
//!   it claims nothing.
//! - **the floating windows**, last in the frame: they close on an
//!   Escape none of the above took ([`unclaimed`]).
//! - **the question whether the document may go**, ahead of all of them
//!   but an open popup, a drag and a label's selection
//!   ([`take_for_the_question`]): it is answered no, and nothing else
//!   closes. It takes the key out of the input between frames, before
//!   any reader, a field with the keyboard included.
//!
//! No reader in a frame removes the key from the input: a consumed key is
//! gone for every reader drawn later in the frame, egui's included, and
//! an abandoned edit would then be written. A taker records a CLAIM for
//! the frame instead. A frame's Escape is one, however many presses it
//! holds: any claim takes it.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// Where this module keeps its three records, one per type.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::escape")
}

/// What egui held between the frame before and this one, each of
/// which acts on an Escape this frame.
#[derive(Clone, Copy, Debug, Default)]
struct Before {
    /// The text field that held the keyboard, if one did.
    editing: Option<egui::Id>,
    /// Whether a popup or menu was open.
    popup: bool,
    /// Whether a widget was being dragged.
    dragging: bool,
    /// Whether a label's text was selected.
    selecting: bool,
}

impl Before {
    /// Whether egui itself takes the frame's Escape, a text field's
    /// aside.
    fn holds_beside_typing(self) -> bool {
        self.popup || self.dragging || self.selecting
    }

    /// Whether egui itself takes the frame's Escape.
    fn holds(self) -> bool {
        self.editing.is_some() || self.holds_beside_typing()
    }
}

/// This crate's claim on one frame's Escape, by the frame's pass.
#[derive(Clone, Copy, Debug)]
struct Claim {
    pass: u64,
}

/// The Escape key is down.
#[derive(Clone, Copy, Debug)]
struct Held;

fn pressed(ctx: &egui::Context) -> bool {
    ctx.input(|input| input.key_pressed(egui::Key::Escape))
}

fn before(ctx: &egui::Context) -> Before {
    ctx.data(|data| data.get_temp::<Before>(home()))
        .unwrap_or_default()
}

fn claimed(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|data| data.get_temp::<Claim>(home()))
        .is_some_and(|claim| claim.pass == pass)
}

/// **Record what egui holds**, between one frame and the next: called
/// from `eframe::App::raw_input_hook`, which runs after egui's end of
/// pass and before its next begin. Idempotent: called twice between
/// the same two frames, it records the same state twice.
pub(crate) fn between_frames(ctx: &egui::Context) {
    let editing = ctx
        .text_edit_focused()
        .then(|| ctx.memory(egui::Memory::focused))
        .flatten();
    let now = Before {
        editing,
        popup: egui::Popup::is_any_open(ctx),
        dragging: ctx.dragged_id().is_some(),
        selecting: ctx
            .with_plugin(|state: &mut egui::text_selection::LabelSelectionState| {
                state.has_selection()
            })
            .unwrap_or(false),
    };
    ctx.data_mut(|data| data.insert_temp(home(), now));
}

/// **Take an Escape for the question on screen**, before the frame
/// `input` begins: answers whether one was pressed, and takes every key
/// event of it out, so that a field keeps the keyboard and its text,
/// and nothing else acts on it. Not where a popup, a drag or a label's
/// selection stands ([`between_frames`], called before this): the
/// Escape ends that.
pub(crate) fn take_for_the_question(ctx: &egui::Context, input: &mut egui::RawInput) -> bool {
    if before(ctx).holds_beside_typing() {
        return false;
    }
    let mut pressed = false;
    input.events.retain(|event| match event {
        egui::Event::Key {
            key: egui::Key::Escape,
            pressed: down,
            ..
        } => {
            pressed |= down;
            false
        }
        _ => true,
    });
    pressed
}

/// **Drop the repeats of a held Escape** from the frame `input` begins,
/// for every reader: egui counts each as a press, and one press does one
/// thing. Whether the key is down is recorded here, since a press the
/// question takes never reaches egui's own record.
pub(crate) fn drop_repeats(ctx: &egui::Context, input: &mut egui::RawInput) {
    let mut held = ctx.data(|data| data.get_temp::<Held>(home()));
    input.events.retain(|event| match event {
        egui::Event::Key {
            key: egui::Key::Escape,
            pressed,
            ..
        } => {
            let repeat = *pressed && held.is_some();
            held = pressed.then_some(Held);
            !repeat
        }
        // Its release goes elsewhere.
        egui::Event::WindowFocused(false) => {
            held = None;
            true
        }
        _ => true,
    });
    ctx.data_mut(|data| match held {
        Some(held) => {
            data.insert_temp(home(), held);
        }
        None => data.remove::<Held>(home()),
    });
}

/// **Whether Escape ended a drag this frame**: the one reader that acts
/// for egui's own taker (egui aborts a drag on Escape and on nothing
/// else), so it claims nothing.
pub(crate) fn ends_drag(ctx: &egui::Context) -> bool {
    pressed(ctx)
}

/// **Take this frame's Escape for refused text standing in a field**,
/// the properties pane's and the profile editor's one rule: answers
/// whether to put the held value back, and records the claim when it
/// does. `own` is the field holding the refused text, where it was
/// drawn.
///
/// The Escape is the refused text's when it was pressed with no text
/// field holding the keyboard, or with `own` holding it; it is NOT
/// when egui held a drag, a popup or a label selection, each of which
/// the Escape abandons instead. Ask it LAST in a reader's condition,
/// so the claim is made only when the reader acts.
pub(crate) fn take_for_refused_text(ctx: &egui::Context, own: Option<egui::Id>) -> bool {
    let before = before(ctx);
    let ours =
        !before.holds_beside_typing() && before.editing.is_none_or(|editing| Some(editing) == own);
    if !(ours && pressed(ctx)) {
        return false;
    }
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| data.insert_temp(home(), Claim { pass }));
    true
}

/// **Whether the frame's Escape is left for the floating windows**:
/// pressed, held by none of egui's takers, claimed by none of this
/// crate's. Asked at the very end of the frame, after every other
/// reader has drawn.
pub(crate) fn unclaimed(ctx: &egui::Context) -> bool {
    pressed(ctx) && !claimed(ctx) && !before(ctx).holds()
}
