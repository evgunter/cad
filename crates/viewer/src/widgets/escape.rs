//! **Escape, read in one place.** Every read of the key in this crate is
//! a call here, so who may act on a frame's Escape is decided once.
//!
//! One Escape does one thing. Its takers, in the order a frame meets
//! them:
//!
//! - **egui's own**, which read the key themselves and act on what they
//!   held when the frame before ended: a focused text field (egui drops
//!   the focus on Escape before anything draws), an open popup or menu,
//!   a drag in progress (egui aborts it), a label's selected text.
//!   [`unclaimed_at_end`] records that state at the end of each frame
//!   for the next one to read.
//! - **this crate's**: a field holding refused text puts back the value
//!   held ([`take`], with [`focused_before`] to know whose Escape it
//!   was), and [`drag_gesture_ops`](super::drag_gesture_ops) tells an
//!   abandoned drag from a release ([`pressed`]: the drag is egui's
//!   taker, so it claims nothing).
//! - **the floating windows**, last in the frame: they close on an
//!   Escape none of the above took ([`unclaimed_at_end`]).
//!
//! No reader removes the key from the input: a consumed key is gone for
//! every reader drawn later in the frame, egui's included, and an
//! abandoned edit would then be written. A taker records a CLAIM for
//! the frame instead. A frame's Escape is one, however many presses it
//! holds: any claim takes it.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// Where this module keeps its two records, one per type.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::escape")
}

/// What egui held when the frame before ended, each of which acts on
/// an Escape the frame after.
#[derive(Clone, Copy, Debug, Default)]
struct Before {
    /// The widget that held the keyboard.
    focused: Option<egui::Id>,
    /// Whether that was a text field.
    typing: bool,
    /// Whether a popup or menu was open.
    popup: bool,
    /// Whether a widget was being dragged.
    dragging: bool,
    /// Whether a label's text was selected.
    selecting: bool,
}

impl Before {
    /// Whether egui itself takes the frame's Escape.
    fn holds(self) -> bool {
        self.typing || self.popup || self.dragging || self.selecting
    }
}

/// This crate's claim on one frame's Escape, by the frame's pass.
#[derive(Clone, Copy, Debug)]
struct Claim {
    pass: u64,
}

/// Whether Escape was pressed this frame. For a reader that acts for
/// one of egui's takers, which claims the key already.
pub(crate) fn pressed(ctx: &egui::Context) -> bool {
    ctx.input(|input| input.key_pressed(egui::Key::Escape))
}

/// **Take this frame's Escape**: answers whether one was pressed, and
/// if so records the caller's claim, so the floating windows do not act
/// on it too. Ask it LAST in a reader's condition, so the claim is made
/// only when the reader acts.
pub(crate) fn take(ctx: &egui::Context) -> bool {
    if !pressed(ctx) {
        return false;
    }
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|data| data.insert_temp(home(), Claim { pass }));
    true
}

/// **The widget that held the keyboard when the frame before ended.**
/// On an Escape frame egui has already let go of it, so this is how a
/// reader tells an Escape typed into a field from one pressed with none.
pub(crate) fn focused_before(ctx: &egui::Context) -> Option<egui::Id> {
    before(ctx).focused
}

fn before(ctx: &egui::Context) -> Before {
    ctx.data(|data| data.get_temp::<Before>(home()))
        .unwrap_or_default()
}

/// **Whether the frame's Escape is left for the floating windows**:
/// pressed, held by none of egui's takers, claimed by none of this
/// crate's. Asked once, at the very end of the frame, after every
/// other reader has drawn; it also records what egui holds now, for
/// the next frame's takers.
pub(crate) fn unclaimed_at_end(ctx: &egui::Context) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let claimed = ctx
        .data(|data| data.get_temp::<Claim>(home()))
        .is_some_and(|claim| claim.pass == pass);
    let left = pressed(ctx) && !claimed && !before(ctx).holds();
    let now = Before {
        focused: ctx.memory(egui::Memory::focused),
        typing: ctx.text_edit_focused(),
        popup: egui::Popup::is_any_open(ctx),
        dragging: ctx.dragged_id().is_some(),
        selecting: ctx
            .with_plugin(|state: &mut egui::text_selection::LabelSelectionState| {
                state.has_selection()
            })
            .unwrap_or(false),
    };
    ctx.data_mut(|data| data.insert_temp(home(), now));
    left
}
