//! **A button that loses something, come to stand under a pointer
//! that was there already, waits for the pointer to leave it.**
//!
//! A press is aimed at what the person sees under the pointer as they
//! decide to make it. A button that arrived there since — the pane drew
//! other rows, a row above it left, a menu over it closed — was not what
//! they aimed at, however slowly they press. So it takes no press from
//! that pointer until the pointer has left the button and come back
//! ([`waits`]), and is drawn waiting. The one caller is
//! [`losing`](super::losing).
//!
//! A pointer that comes to the button aims at it, so one that arrives in
//! the frame the button does is not made to wait. One that was over the
//! button all along, on the menu that covered it, does not aim at it,
//! however it moved. A finger leaves the screen between two taps, and the
//! keyboard's press goes to what has the focus: neither waits.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

/// Where this module keeps the pointer's place, and what each button's
/// record is keyed with.
fn home() -> egui::Id {
    egui::Id::new("viewer::widgets::arrival")
}

/// Where the pointer stood when the last frame ended, if it was over the
/// window.
#[derive(Clone, Copy, Debug, Default)]
struct Rested(Option<egui::Pos2>);

/// **Record where the pointer rests**, between one frame and the next,
/// before the new frame's input is read.
pub(crate) fn between_frames(ctx: &egui::Context) {
    let rested = Rested(ctx.input(|input| input.pointer.latest_pos()));
    ctx.data_mut(|data| data.insert_temp(home(), rested));
}

/// One button as one frame drew it.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    rect: egui::Rect,
    /// Whether it was waiting for the pointer to leave it.
    waits: bool,
    /// The menu or window that lay over it at the pointer.
    covered: Option<egui::LayerId>,
}

/// A button's record: the frame it was last drawn on, as that frame drew
/// it, and as the frame before did.
#[derive(Clone, Copy, Debug)]
struct Record {
    frame: u64,
    now: Drawn,
    before: Option<Drawn>,
}

/// **Whether the button `id`, drawn at `rect`, waits for the pointer to
/// leave it**, asked once on each pass that draws it.
///
/// It is judged against what the last frame painted, whichever pass of
/// this one asks: a pass the hold discards was never seen.
pub(crate) fn waits(ui: &egui::Ui, id: egui::Id, rect: egui::Rect) -> bool {
    let ctx = ui.ctx();
    let key = home().with(id);
    let frame = ctx.cumulative_frame_nr();
    let before = ctx
        .data(|data| data.get_temp::<Record>(key))
        .and_then(|record| match frame.checked_sub(record.frame)? {
            0 => record.before,
            1 => Some(record.now),
            _ => None,
        });
    let rested = ctx
        .data(|data| data.get_temp::<Rested>(home()))
        .unwrap_or_default()
        .0;
    let pointer = ctx.input(|input| input.pointer.latest_pos());
    let shown = rect.intersect(ui.clip_rect());
    let over = pointer.filter(|at| shown.contains(*at));
    let cover = |at: egui::Pos2| {
        ctx.layer_id_at(at)
            .filter(|layer| *layer != ui.layer_id() && layer.order != egui::Order::Background)
    };
    let covered = over.and_then(cover);
    let waits = match (over, rested.filter(|at| shown.contains(*at))) {
        (Some(_), Some(rested)) => match before {
            None => true,
            Some(before) => {
                // A pointer that moved off what still covers the rest of
                // the button aims at it; one that the cover left does not.
                let uncovered = before.covered.is_some() && covered.is_none();
                before.waits
                    || !before.rect.contains(rested)
                    || (uncovered && cover(rested) != before.covered)
            }
        },
        _ => false,
    };
    let now = Drawn {
        rect: shown,
        waits,
        covered,
    };
    ctx.data_mut(|data| data.insert_temp(key, Record { frame, now, before }));
    // One that is covered is out of reach, and what covers it can close
    // with no frame drawn after: it already refuses the press that would
    // come then.
    waits || covered.is_some()
}
