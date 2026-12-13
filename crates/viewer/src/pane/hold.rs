//! **What arrives or leaves in the Properties pane moves no row under
//! the pointer, on any frame.**
//!
//! A status, a refused entry's sentence, a `Close loop` offer — each
//! is a *block* ([`block`]) whose height can change without the person
//! doing anything to the rows around it. While the pointer is in the
//! pane, a change in the height of the blocks above it is taken up so
//! the row under it stays where it was:
//!
//! - **a block that shrinks or leaves** first gives back a scroll this
//!   hold made, then leaves its room standing as *reserved* space at
//!   the top of what the pane says about the selection ([`reserved`]) —
//!   a scroll alone cannot hold it, since a pane at its top has no
//!   offset to give;
//! - **a block that grows or arrives** first takes reserved room, then
//!   scrolls the pane by the rest, padding the pane's foot so there is
//!   content to scroll over ([`settle`]).
//!
//! Either way the pass that saw the change is discarded and drawn
//! again with the room taken up, so no frame paints a row displaced. A
//! pointer inside a block is on what changed, and is not held. Once the
//! pointer leaves the pane's rows (the pane, or the room past its end),
//! or the selection changes, the reserved room
//! and the held scroll are given back: what the person is not pointing
//! at lays out as it would with no hold.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

use crate::session::Selection;

/// Where the pane keeps the hold between frames.
const HOLD: &str = "properties_hold";

/// Points of room past a held scroll, for the pane's own margins.
const SLACK: f32 = 8.0;

/// One block's place on a pass: its top on screen and its height.
type Placed = (f32, f32);

/// **The hold the pane carries between frames.**
#[derive(Clone, Debug, Default)]
struct Hold {
    /// The selection the blocks were measured under: a new one is a
    /// new layout, and is not held to the last one's.
    selection: Selection,
    /// Each block as the last settled pass placed it.
    was: Vec<(egui::Id, Placed)>,
    /// Each block as this pass places it.
    now: Vec<(egui::Id, Placed)>,
    /// Room left standing where blocks above the rows left.
    reserved: f32,
    /// How far this hold has scrolled the pane and not given back.
    scrolled: f32,
}

fn id() -> egui::Id {
    egui::Id::new(HOLD)
}

fn load(ctx: &egui::Context) -> Hold {
    ctx.data(|data| data.get_temp::<Hold>(id()))
        .unwrap_or_default()
}

fn store(ctx: &egui::Context, hold: Hold) {
    ctx.data_mut(|data| data.insert_temp(id(), hold));
}

/// **The room reserved above what the pane says about the selection**,
/// drawn where that begins.
pub(crate) fn reserved(ui: &mut egui::Ui) {
    let room = load(ui.ctx()).reserved;
    if room > 0.0 {
        ui.add_space(room);
    }
}

/// **Draw `add` as a block whose height may change on its own**, keyed
/// by `key`, which names the same block on every frame it is drawn and
/// no other block: a key, not the `Ui`'s id, since a `Ui`'s id shifts
/// when something arrives above it.
pub(crate) fn block<R>(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + core::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let top = ui.cursor().top();
    let answer = add(ui);
    let height = ui.cursor().top() - top;
    let key = id().with(key);
    let mut hold = load(ui.ctx());
    hold.now.retain(|(each, _)| *each != key);
    hold.now.push((key, (top, height)));
    store(ui.ctx(), hold);
    answer
}

/// **Take up what the blocks did this pass**, at the pane's foot, under
/// `selection`. Pads the foot while a held scroll is outstanding.
pub(crate) fn settle(ui: &mut egui::Ui, selection: &Selection) {
    let mut hold = load(ui.ctx());
    let now = core::mem::take(&mut hold.now);
    let was = core::mem::replace(&mut hold.was, now.clone());
    // On the pane's rows: in the pane and within what it draws, past
    // whose end or beside whose widest row no row comes under the
    // pointer.
    let pointer = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|pointer| ui.clip_rect().contains(*pointer) && ui.min_rect().contains(*pointer));
    if hold.selection != *selection || pointer.is_none() {
        // Given back: nothing the person points at is held.
        if hold.scrolled > 0.0 {
            scroll(ui, -hold.scrolled);
        }
        hold.reserved = 0.0;
        hold.scrolled = 0.0;
        hold.selection = selection.clone();
    } else if let Some(pointer) = pointer.filter(|_| !was.is_empty()) {
        // (A first pass has no layout before it to hold to.)
        let moved = moved_above(&was, &now, pointer.y);
        if moved.abs() > 0.5 {
            if moved > 0.0 {
                let taken = hold.reserved.min(moved);
                hold.reserved -= taken;
                let rest = moved - taken;
                if rest > 0.0 {
                    scroll(ui, rest);
                    hold.scrolled += rest;
                }
            } else {
                let given = hold.scrolled.min(-moved);
                if given > 0.0 {
                    scroll(ui, -given);
                    hold.scrolled -= given;
                }
                hold.reserved += -moved - given;
            }
            ui.ctx()
                .request_discard("a block above the pointer changed height");
        }
    }
    let scrolled = hold.scrolled;
    store(ui.ctx(), hold);
    // A held scroll needs content to scroll over: while one is held,
    // the pane reaches at least a window's height past it, so a pane
    // shorter than its window can still hold its rows.
    let short = ui.clip_rect().height() + scrolled + SLACK - ui.min_rect().height();
    if scrolled > 0.0 && short > 0.0 {
        ui.add_space(short);
    }
}

/// **How much the blocks wholly above `pointer` grew**, from `was` to
/// `now`: a block counts where it was above the pointer before, or, new,
/// where it is drawn above it now. A block the pointer is inside is
/// what changed, and does not count.
fn moved_above(was: &[(egui::Id, Placed)], now: &[(egui::Id, Placed)], pointer: f32) -> f32 {
    let height = |blocks: &[(egui::Id, Placed)], key| {
        blocks
            .iter()
            .find(|(each, _)| *each == key)
            .map(|(_, placed)| *placed)
    };
    let mut keys: Vec<egui::Id> = was.iter().map(|(key, _)| *key).collect();
    let arrived: Vec<egui::Id> = now
        .iter()
        .map(|(key, _)| *key)
        .filter(|key| !keys.contains(key))
        .collect();
    keys.extend(arrived);
    keys.into_iter()
        .filter_map(|key| {
            let (before, after) = (height(was, key), height(now, key));
            let above = match before {
                Some((top, height)) => top + height <= pointer,
                None => after.is_some_and(|(top, _)| top < pointer),
            };
            above.then(|| after.map_or(0.0, |(_, h)| h) - before.map_or(0.0, |(_, h)| h))
        })
        .sum()
}

/// Scroll the pane so its content moves up by `by` points, on this
/// pass.
fn scroll(ui: &egui::Ui, by: f32) {
    ui.scroll_with_delta_animation(egui::vec2(0.0, -by), egui::style::ScrollAnimation::none());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(n: u64) -> egui::Id {
        egui::Id::new(n)
    }

    /// Blocks above the pointer count, with arrivals, departures and
    /// resizes; one under it or holding it does not.
    #[test]
    fn only_blocks_above_the_pointer_count() {
        let was = [
            (key(1), (100.0, 20.0)),
            (key(2), (300.0, 10.0)),
            (key(3), (150.0, 40.0)),
        ];
        let now = [
            (key(1), (100.0, 50.0)),
            (key(4), (120.0, 16.0)),
            (key(3), (150.0, 60.0)),
        ];
        // 1 grew by 30 (above), 2 left (below the pointer: ignored), 4
        // arrived above (16), 3 holds the pointer (ignored).
        assert_eq!(moved_above(&was, &now, 170.0), 46.0);
        // With the pointer under everything, 2's departure counts and 3
        // grew by 20.
        assert_eq!(moved_above(&was, &now, 400.0), 30.0 + 16.0 + 20.0 - 10.0);
        // Above everything, nothing does.
        assert_eq!(moved_above(&was, &now, 50.0), 0.0);
    }
}
