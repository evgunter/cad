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
//! pointer leaves the pane's rows, or what the pane edits changes, the
//! reserved room and the held scroll are given back: what the person
//! is not pointing at lays out as it would with no hold. That pass too
//! is drawn again, so the frame the pointer leaves on shows the rows
//! where a pointer arriving from it finds them.
//!
//! **A press that changed what the pane edits is not pressed twice**
//! ([`judge`]): the pane is then another set of rows, so a double click
//! on a tool's Close would put its second press on whatever came to
//! stand there, a Delete included, and one on a button that opens a tool
//! would put it on the tool's Close. That second press never reaches
//! the pane; a press on any other place, or at any later time, does.
//!
//! **The pane's rows** are what the pane draws, within the pane (not
//! the room past their end, nor beside their widest row), and each
//! popup the pane opened — a row's menu or combo list, wherever it
//! reaches, since it moves with the row that opened it. A popup is the
//! pane's when it is first shown while the pane draws; another tile's
//! menu over the pane is not one of its rows. Whether the pointer is on
//! them is judged once a frame, against what the last frame painted:
//! a block that shrinks above a pointer near the rows' end does not
//! take the rows out from under it, and a pass that gave the room back
//! does not bring them under a pointer that had left them.
//!
//! **The rule a block keeps: nothing a person can point at sits under
//! a changing part of its own block.** A pointer inside a block is on
//! what changed and is not held, so a button drawn under a sentence in
//! one block would move under the pointer when the sentence arrives.
//! Draw such a sentence as a block of its own, and the controls under
//! it in a block of their own, one control a line where others can
//! arrive ahead of it: the hold takes up a change in height, never a
//! move along a line. Where a block holds several pointables they
//! change together, as one thing, and a pointer on one is on what
//! changed: a profile row's handle, verb and fields, one line (a
//! field's own text rewraps the row, where the hand typing it is), a
//! status's pointers (the failure's
//! own, drawn on one line), and the selection's header (its link, its
//! delete door and its label field, which change with the selection,
//! never under it).
//!
//! **Adding a block.** Wrap what can arrive, leave or change height in
//! [`block`], under a key that names the same block on every frame it
//! is drawn: a constant for a part drawn once (`"display toggle"`); for
//! one drawn per item, what the item is — a slot's sentence by its slot
//! (`("refused", node, slot)`), a status's site line by the entry it
//! cites, a carried line by its words, an offer by what it offers, with
//! a count of the like before it where two can be the same. A profile
//! row is keyed by the editor's loop and row index, its sentence by the
//! loop and its step's place (`("refused", node, loop, place)`), the
//! offers under it by the slots it offers for, and a loop's `Close
//! loop` by its index: positional keys, which after a row is inserted
//! or removed name the next row, which the person's own click moved. A
//! mate row's are keyed by the mate (`MateRow::key`), wherever it stands,
//! and the room a removed one leaves under the pointer stands for its
//! blocks ([`stand_for`]). Never the `Ui`'s id, which shifts when
//! something arrives above it. A block drawn only while it has
//! something to say is a block new on the frame it arrives and gone on
//! the frame it leaves, which the hold places back where it stood
//! ([`moved_above`]). A block drawn inside another counts with the
//! outer one. What a block draws renames no widget outside it
//! ([`in_ids_of_its_own`]), so a button under one that changes between a
//! press and its release hears both. One more or one fewer `block` call
//! does rename them: draw a block that is sometimes empty on every pass,
//! and leave it empty. Draw it after [`reserved`], which a debug build
//! checks, and before [`settle`].
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use eframe::egui;

use crate::tools::Edited;

/// **The passes a frame may take: three.** egui's default is two: the
/// hold asks for the second when a block above the pointer changed on
/// the first. A change can first appear on that second pass — the
/// frame's ops are performed at the end of the first, and a run that
/// lands is taken at the top of the second — and, every pass being
/// judged against the layout the frame started from ([`settle`]), its
/// hold asks for a third, which egui would refuse at two and paint the
/// displaced pass. A third pass is drawn only on such a frame; a change
/// first appearing on the third is painted displaced for that one
/// frame, and held on the next.
pub(crate) const PASSES: core::num::NonZeroUsize = match core::num::NonZeroUsize::new(3) {
    Some(passes) => passes,
    None => unreachable!(),
};

/// Where the pane keeps the hold between frames.
const HOLD: &str = "properties_hold";

/// Points of room past a held scroll, for the pane's own margins.
const SLACK: f32 = 8.0;

/// One block's place on a pass: its top on screen and its height.
pub(crate) type Placed = (f32, f32);

/// **The hold the pane carries between frames.**
#[derive(Clone, Debug, Default)]
struct Hold {
    /// What the pane edited when the blocks were measured: another is a
    /// new layout, and is not held to the last one's.
    edited: Edited,
    /// Each block as the last frame's last pass placed it: the layout
    /// this frame started from, which every pass of it is judged
    /// against.
    base: Vec<(egui::Id, Placed)>,
    /// Each block as the latest pass placed it.
    last: Vec<(egui::Id, Placed)>,
    /// How far the correction the latest pass asked for moves every
    /// block, which a pass after it draws: where the frame's last pass
    /// asked, the next frame's first pass is the one that does.
    last_moves: f32,
    /// Each block as this pass places it.
    now: Vec<(egui::Id, Placed)>,
    /// The pane's rows as the latest pass drew them.
    rows: Option<egui::Rect>,
    /// The popups the pane opened ([`opened`]), while they are shown.
    menus: Vec<egui::LayerId>,
    /// Each of `menus` as the latest pass drew it.
    menu_rects: Vec<(egui::LayerId, egui::Rect)>,
    /// Where the pointer is on the pane's rows or menus this frame, as
    /// its first pass judged it ([`settle`]).
    pointer: Option<egui::Pos2>,
    /// The change above the pointer this frame's passes have taken up
    /// since `base`.
    taken: f32,
    /// Room left standing where blocks above the rows left.
    reserved: f32,
    /// How far this hold has scrolled the pane and not given back.
    scrolled: f32,
    /// The node the open tool edits, where it edits one: another is
    /// another thing edited, under one tool.
    on: Option<pncad::document::RecipeNodeId>,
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
    let pass = ui.ctx().cumulative_pass_nr();
    let shown = popups(ui.ctx());
    ui.ctx().data_mut(|data| {
        data.insert_temp(id().with(RESERVED_ON), pass);
        data.insert_temp(id().with(SHOWN_BEFORE), shown);
    });
    let room = load(ui.ctx()).reserved;
    if room > 0.0 {
        ui.add_space(room);
    }
}

/// **Draw `add` as a block whose height may change on its own**, keyed
/// by `key`, which names the same block on every frame it is drawn (a
/// positional key names whatever stands at that position; the module
/// doc says which are): a key, not the `Ui`'s id, since a `Ui`'s id
/// shifts when something arrives above it.
pub(crate) fn block<R>(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + core::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    // A block inside another is the outer one's: its height is counted
    // there, once.
    let add = |ui: &mut egui::Ui| {
        afresh(ui);
        add(ui)
    };
    let depth = id().with(DEPTH);
    let outer = ui
        .ctx()
        .data(|data| data.get_temp::<u32>(depth))
        .unwrap_or(0);
    ui.ctx().data_mut(|data| data.insert_temp(depth, outer + 1));
    let key = id().with(key);
    let top = ui.cursor().top();
    let answer = in_ids_of_its_own(ui, key, add);
    let height = ui.cursor().top() - top;
    ui.ctx().data_mut(|data| data.insert_temp(depth, outer));
    if outer == 0 {
        let mut hold = load(ui.ctx());
        // Every correction moves every block by the same amount only
        // while the reserve stands above them all: in a context the hold
        // settles in, a block comes after this pass's reserve.
        debug_assert!(
            hold.base.is_empty() && hold.last.is_empty()
                || ui
                    .ctx()
                    .data(|data| data.get_temp::<u64>(id().with(RESERVED_ON)))
                    == Some(ui.ctx().cumulative_pass_nr()),
            "a held block is drawn after `hold::reserved` on its pass"
        );
        hold.now.retain(|(each, _)| *each != key);
        hold.now.push((key, (top, height)));
        store(ui.ctx(), hold);
    }
    answer
}

/// **Draw `add` in a `Ui` whose widgets are named from `key`**, and that
/// counts as one widget in `ui` whatever it draws. egui names a widget
/// that has no id of its own by how many came before it, and gives a
/// click to the name that was pressed: a sentence arriving between a
/// press and its release would rename every button under it, and the
/// button pressed would never hear the release.
///
/// It is laid out as if drawn straight into `ui`: where `add` draws
/// nothing it takes no room, not even the spacing between two widgets.
fn in_ids_of_its_own<R>(
    ui: &mut egui::Ui,
    key: egui::Id,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let mut child = ui.new_child(egui::UiBuilder::new().id(key));
    let top = child.cursor().top();
    let answer = add(&mut child);
    let bottom = child.cursor().top();
    if bottom == top {
        ui.skip_ahead_auto_ids(1);
    } else {
        ui.advance_cursor_after_rect(child.min_rect());
        // What `add` ended on may be room and no widget, which no
        // spacing follows.
        let room = bottom - ui.cursor().top();
        if room != 0.0 {
            ui.add_space(room);
        }
    }
    answer
}

/// The blocks this pass drew inside `rect`, each by its place from the
/// rect's top, for [`stand_for`].
pub(crate) fn blocks_in(ctx: &egui::Context, rect: egui::Rect) -> Vec<(egui::Id, Placed)> {
    load(ctx)
        .now
        .into_iter()
        .filter(|(_, (top, height))| *top >= rect.top() && top + height <= rect.bottom())
        .map(|(key, (top, height))| (key, (top - rect.top(), height)))
        .collect()
}

/// How many times what the pane edits has changed ([`edits`]).
fn changes_id() -> egui::Id {
    id().with("edits")
}

/// **What the pane edits, said before anything of it is drawn**: from
/// here [`afresh`] counts from a place of its own each time that changes.
pub(crate) fn edits<T: Clone + PartialEq + Send + Sync + 'static>(ctx: &egui::Context, now: T) {
    ctx.data_mut(|data| {
        let was = data.get_temp::<(T, usize)>(changes_id());
        let changes = was.map_or(0, |(was, changes)| {
            changes.wrapping_add(usize::from(was != now))
        });
        data.insert_temp(changes_id(), (now, changes));
        data.insert_temp(changes_id(), changes);
    });
}

/// **Name `ui`'s widgets from here on apart from the last thing's the
/// pane edited** ([`edits`]), so that none of them has the id of one of
/// its: the keyboard does not pass from a button of the last selection to
/// the button at the same place of the next, a Delete say, which nobody
/// reached for. Every `Ui` of the pane named by a key and not by what
/// came before it owes this, as each block does.
///
/// It moves the count of a `Ui` and not its id. So a fold stays open or
/// shut across a selection, and a block is the same block to the hold,
/// neither of which a key that carried the selection would leave.
pub(crate) fn afresh(ui: &mut egui::Ui) {
    /// Room for every widget the pane draws of one thing.
    const APART: usize = 1 << 16;
    let changes = ui
        .data(|data| data.get_temp::<usize>(changes_id()))
        .unwrap_or(0);
    ui.skip_ahead_auto_ids(changes.wrapping_mul(APART));
}

/// **Room `height` tall standing for `blocks`** ([`blocks_in`]), which
/// are not drawn: each is held where it stood in what the room stands
/// for, so none counts as having left from above the pointer.
pub(crate) fn stand_for(
    ui: &mut egui::Ui,
    blocks: &[(egui::Id, Placed)],
    height: f32,
) -> egui::Rect {
    let size = egui::vec2(ui.available_width(), height);
    let rect = ui.allocate_exact_size(size, egui::Sense::hover()).0;
    let mut hold = load(ui.ctx());
    hold.now.extend(
        blocks
            .iter()
            .map(|(key, (top, height))| (*key, (rect.top() + top, *height))),
    );
    store(ui.ctx(), hold);
    rect
}

/// Where the hold counts how deep in blocks the drawing is.
const DEPTH: &str = "depth";

/// Where the hold keeps the pass its reserve was last drawn on.
const RESERVED_ON: &str = "reserved_on";

/// Where the hold keeps the popups shown before this pass drew the
/// pane.
const SHOWN_BEFORE: &str = "shown_before";

/// The popup layers (egui's `Foreground` order: menus, combo lists)
/// shown on the last pass or this one so far.
fn popups(ctx: &egui::Context) -> Vec<egui::LayerId> {
    ctx.memory(|memory| {
        memory
            .areas()
            .visible_layer_ids()
            .into_iter()
            .filter(|layer| layer.order == egui::Order::Foreground)
            .collect()
    })
}

/// **The popups the pane opened**: `held` while they are still shown,
/// and each popup first shown between this pass's [`reserved`] and
/// now. A row's menu or combo list is drawn as the row is, so it is
/// first shown while the pane draws; another tile's is drawn outside
/// it, and on every later pass was already shown on the one before.
fn opened(ctx: &egui::Context, mut held: Vec<egui::LayerId>) -> Vec<egui::LayerId> {
    let before = ctx
        .data(|data| data.get_temp::<Vec<egui::LayerId>>(id().with(SHOWN_BEFORE)))
        .unwrap_or_default();
    let shown = popups(ctx);
    held.retain(|layer| shown.contains(layer));
    for layer in shown {
        if !before.contains(&layer) && !held.contains(&layer) {
            held.push(layer);
        }
    }
    held
}

/// What the hold has reserved and scrolled and not given back.
#[cfg(test)]
pub(crate) fn outstanding(ctx: &egui::Context) -> (f32, f32) {
    let hold = load(ctx);
    (hold.reserved, hold.scrolled)
}

/// **Take up what the blocks did this pass**, at the pane's foot, under
/// `edited`, and `on` the node the open tool edits. Pads the foot while
/// a held scroll is outstanding.
pub(crate) fn settle(
    ui: &mut egui::Ui,
    edited: &Edited,
    on: Option<pncad::document::RecipeNodeId>,
) {
    let mut hold = load(ui.ctx());
    let now = core::mem::take(&mut hold.now);
    // A frame's first pass starts from where the last frame ended; a
    // later pass of the same frame is judged against that start too, so
    // a change first drawn on it is taken up on top of what the earlier
    // passes took, not judged against their displaced layout.
    if ui.ctx().current_pass_index() == 0 {
        // Where the last pass asked for a correction no pass drew, the
        // layout this frame starts from is that pass's moved by it.
        let moves = hold.last_moves;
        hold.base = shifted(core::mem::take(&mut hold.last), moves);
        hold.taken = 0.0;
        // Whether the pointer is on the pane's rows is judged once a
        // frame, against what the last frame painted, which is what the
        // person points at: the rows, within the pane, or a popup the
        // pane opened, wherever it reaches (it moves with the row that
        // opened it). No pass of this frame's displaces that: a pass
        // that took a change up, or gave the room back, was not painted.
        // A popup is read where the last frame painted it, and not at
        // all once the last frame did not paint it.
        let menus: Vec<egui::Rect> = ui.ctx().memory(|memory| {
            hold.menu_rects
                .iter()
                .filter(|(layer, _)| memory.areas().visible_last_frame(layer))
                .map(|(_, rect)| *rect)
                .collect()
        });
        hold.pointer = ui.ctx().pointer_hover_pos().filter(|pointer| {
            ui.clip_rect().contains(*pointer)
                && hold.rows.is_some_and(|rows| rows.contains(*pointer))
                || menus.iter().any(|menu| menu.contains(*pointer))
        });
    }
    hold.last = now.clone();
    // A held scroll the person has wheeled back over is no longer there
    // to give back: the pane's offset is what can be.
    let offset = (ui.clip_rect().top() - ui.max_rect().top()).max(0.0);
    hold.scrolled = hold.scrolled.min(offset);
    let (reserved, scrolled) = (hold.reserved, hold.scrolled);
    let was = hold.base.clone();
    let pointer = hold.pointer;
    if hold.edited != *edited || hold.on != on {
        hold.on = on;
        changed_the_pane(ui);
    }
    if hold.edited != *edited || pointer.is_none() {
        // Given back: nothing the person points at is held. The pass is
        // drawn again with the room given back, so what the person aims
        // at from this frame is where the pointer arrives.
        if hold.scrolled > 0.0 {
            scroll(ui, -hold.scrolled);
        }
        if hold.scrolled > 0.0 || hold.reserved > 0.0 {
            ui.ctx().request_discard("the hold gave back its room");
        }
        // The next pass of this frame is held against this one, as the
        // room given back moves it.
        hold.base = shifted(now, hold.scrolled - hold.reserved);
        hold.reserved = 0.0;
        hold.scrolled = 0.0;
        hold.edited = edited.clone();
        hold.taken = 0.0;
    } else if let Some(pointer) = pointer.filter(|_| !was.is_empty()) {
        // (A first pass has no layout before it to hold to.)
        let moved = moved_above(&was, &now, pointer.y) - hold.taken;
        if moved.abs() > 0.5 {
            hold.taken += moved;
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
    // The reserve stands above every block and the scroll moves them
    // all: what this pass asked for moves each block by the difference.
    hold.last_moves = (hold.reserved - reserved) - (hold.scrolled - scrolled);
    // Past whose end or beside whose widest row no row comes under the
    // pointer.
    hold.rows = Some(ui.min_rect());
    hold.menus = opened(ui.ctx(), core::mem::take(&mut hold.menus));
    hold.menu_rects = ui.ctx().memory(|memory| {
        hold.menus
            .iter()
            .filter_map(|menu| Some((*menu, memory.area_rect(menu.id)?)))
            .collect()
    });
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

/// Where the presses are kept between frames.
const PRESSED: &str = "pressed";

/// **The last press taken**, as [`judge`] reads the next against it.
#[derive(Clone, Copy, Debug, Default)]
struct Pressed {
    /// Where it landed.
    at: egui::Pos2,
    /// When it was released, `None` while it is down or before any.
    released: Option<f64>,
    /// The pane as it was drawn once what it edits had changed after the
    /// press, `None` where the press changed nothing.
    changed: Option<egui::Rect>,
    /// The menu or popup it landed on, where it did.
    popup: Option<egui::Id>,
    /// Whether a press refused is down: its release is refused with it.
    refusing: bool,
}

/// What the pane edits changed since the last press: noted on it,
/// whatever changed it, for [`judge`], which asks how long ago it was.
fn changed_the_pane(ui: &egui::Ui) {
    let pane = ui.clip_rect();
    ui.ctx().data_mut(|data| {
        let last: &mut Pressed = data.get_temp_mut_or_default(id().with(PRESSED));
        last.changed = Some(pane);
    });
}

/// **Refuse the second press of a double click whose first took away
/// what it was aimed at**, before anything reads it: out of the frame's raw
/// input, so it acts on nothing drawn in the first one's place, and with
/// its release, whichever frame that comes in. All three hold of it:
///
/// - what the pane edits changed since an earlier press, and this one is
///   on the pane; or that press landed on a menu or popup that has closed
///   since, whatever this one is on;
/// - it lands within egui's click distance of where that press landed;
/// - it starts within egui's double-click time of that press's release.
///
/// It is compared with that press, never with one refused, so steady
/// tapping gets through; and a double click in the picture, which moves
/// the selection and takes nothing from under the pointer, is two. A finger's two taps can land
/// further apart than that distance, and the second is then taken.
pub(crate) fn judge(ctx: &egui::Context, input: &mut egui::RawInput) {
    let options = ctx.options(|options| options.input_options);
    let now = input
        .time
        .unwrap_or_else(|| ctx.input(|last| last.time) + f64::from(input.predicted_dt));
    // A popup is an area of its own, whose layer has the popup's id.
    let popup = |at| {
        let layer = ctx.layer_id_at(at)?;
        egui::Popup::is_id_open(ctx, layer.id).then_some(layer.id)
    };
    let mut last = ctx
        .data(|data| data.get_temp::<Pressed>(id().with(PRESSED)))
        .unwrap_or_default();
    input.events.retain(|event| {
        let egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            ..
        } = event
        else {
            return true;
        };
        if !pressed {
            let refused = core::mem::take(&mut last.refusing);
            if !refused {
                last.released = Some(now);
            }
            return !refused;
        }
        let gone = last.changed.is_some_and(|pane| pane.contains(*pos))
            || last
                .popup
                .is_some_and(|popup| !egui::Popup::is_id_open(ctx, popup));
        last.refusing = gone
            && last.at.distance(*pos) <= options.max_click_dist
            && last
                .released
                .is_some_and(|then| now - then < options.max_double_click_delay);
        if !last.refusing {
            last = Pressed {
                at: *pos,
                popup: popup(*pos),
                ..Pressed::default()
            };
        }
        !last.refusing
    });
    ctx.data_mut(|data| data.insert_temp(id().with(PRESSED), last));
}

/// `layout` with every block moved down by `by`.
fn shifted(layout: Vec<(egui::Id, Placed)>, by: f32) -> Vec<(egui::Id, Placed)> {
    layout
        .into_iter()
        .map(|(key, (top, height))| (key, (top + by, height)))
        .collect()
}

/// **How much the blocks wholly above `pointer` grew**, from `was` to
/// `now`, classified in the frame of reference of the last frame — the
/// layout the pointer was on, which no correction of this pass moves.
/// A block that was drawn last frame counts where it lay wholly above
/// the pointer then. A block new this frame is placed back where the
/// layout it was inserted into stood: its top less the shift of the
/// last block drawn before it that was drawn last frame too, and less
/// the new blocks drawn between that one and it, so a block
/// arriving under the pointer's row while one above it leaves is not
/// counted as above. A block the pointer is inside is what changed,
/// and does not count. `now` is in drawing order.
fn moved_above(was: &[(egui::Id, Placed)], now: &[(egui::Id, Placed)], pointer: f32) -> f32 {
    let placed = |key| {
        was.iter()
            .find(|(each, _)| *each == key)
            .map(|(_, placed)| *placed)
    };
    let left: Vec<Placed> = was
        .iter()
        .filter(|(key, _)| !now.iter().any(|(each, _)| each == key))
        .map(|(_, placed)| *placed)
        .collect();
    // The block the pointer was inside, if it has left: what is drawn
    // where it stood is what changed under the pointer.
    let inside_left = left
        .iter()
        .find(|(top, height)| (*top..top + height).contains(&pointer));
    // Before the first block drawn last frame too there is none to read
    // the layout's shift from: it is read back from the first one after,
    // less the new blocks drawn before it, so a pass the hold's own
    // correction moved is judged as the frame started.
    let lead = now
        .iter()
        .scan(0.0, |inserted, &(key, (top, height))| {
            let found = placed(key).map(|(was_top, _)| top - was_top - *inserted);
            *inserted += height;
            Some(found)
        })
        .flatten()
        .next()
        .unwrap_or(0.0);
    let (mut shift, mut inserted) = (lead, 0.0);
    let mut moved = 0.0;
    for &(key, (top, height)) in now {
        match placed(key) {
            Some((was_top, was_height)) => {
                shift = (top + height) - (was_top + was_height);
                inserted = 0.0;
                if was_top + was_height <= pointer {
                    moved += height - was_height;
                }
            }
            None => {
                let at = top - shift - inserted;
                let replaces_the_pointers = inside_left.is_some_and(|(left_top, left_height)| {
                    (*left_top..left_top + left_height).contains(&at)
                });
                if at < pointer && !replaces_the_pointers {
                    moved += height;
                }
                inserted += height;
            }
        }
    }
    for &(top, height) in &left {
        if top + height <= pointer {
            moved -= height;
        }
    }
    moved
}

/// Scroll the pane so its content moves up by `by` points, on this
/// pass.
fn scroll(ui: &egui::Ui, by: f32) {
    ui.scroll_with_delta_animation(egui::vec2(0.0, -by), egui::style::ScrollAnimation::none());
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::*;

    fn key(n: u64) -> egui::Id {
        egui::Id::new(n)
    }

    /// **What a block holds is counted by the block**: a button after it
    /// keeps the keyboard when the block's arrives or leaves, and does not
    /// take the keyboard the block's button had. Red where a block's
    /// widgets are counted among its parent's.
    #[test]
    fn a_blocks_button_leaving_hands_the_keyboard_to_no_other() {
        let ctx = egui::Context::default();
        // Whether `block's`, then `after`, holds it.
        let frame = |shown: bool, reach: Option<usize>| {
            let held = std::cell::Cell::new([false; 2]);
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let inner = block(ui, "offer", |ui| shown.then(|| ui.button("offer")));
                let after = ui.button("Delete");
                let both = [inner, Some(after)];
                if let Some(button) = reach.and_then(|at| both[at].as_ref()) {
                    button.request_focus();
                }
                held.set(both.map(|button| button.is_some_and(|button| button.has_focus())));
            });
            output.textures_delta.clear();
            held.get()
        };
        frame(true, Some(1));
        assert_eq!(frame(true, None), [false, true], "the premise");
        assert_eq!(frame(false, None), [false, true], "it stays with `Delete`");
        frame(true, None);
        frame(true, Some(0));
        assert_eq!(frame(true, None), [true, false], "the premise");
        assert_eq!(frame(false, None), [false, false], "it goes with the offer");
    }

    /// **Which presses the pane does not take** ([`judge`]): the second
    /// at one place, soon after the first was released, where that
    /// changed what the pane edits. Place on one placement and on another
    /// are different things edited, though the tool is one. A refused
    /// press takes its release with it, whichever frame brings it.
    #[test]
    fn a_press_is_refused_only_where_all_three_hold() {
        use pncad::document::RecipeNodeId;
        let place = Edited::Tool(crate::tools::ToolKind::Place);
        let one = Some(RecipeNodeId::new(0, 1));
        let at = egui::pos2(100.0, 100.0);
        // What of a second press reaches the pane, both of it or none.
        let second = |on: Option<RecipeNodeId>, by: f32, after: f64, together: bool| {
            let ctx = egui::Context::default();
            let frame = |time: f64, on, events: Vec<(egui::Pos2, bool)>| {
                let events = events
                    .into_iter()
                    .map(|(pos, pressed)| egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    })
                    .collect();
                let mut input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 400.0),
                    )),
                    time: Some(time),
                    events,
                    ..Default::default()
                };
                judge(&ctx, &mut input);
                let left = input.events.len();
                ctx.run_ui(input, |ui| settle(ui, &place, on))
                    .textures_delta
                    .clear();
                left
            };
            frame(0.0, one, vec![]);
            // Held for a second: the time runs from the release.
            assert_eq!(frame(1.0, one, vec![(at, true)]), 1);
            assert_eq!(frame(2.0, one, vec![(at, false)]), 1);
            frame(2.01, on, vec![]);
            let at = at + egui::vec2(by, 0.0);
            let time = 2.0 + after;
            if together {
                frame(time, on, vec![(at, true), (at, false)])
            } else {
                frame(time, on, vec![(at, true)]) + frame(time + 1.0, on, vec![(at, false)])
            }
        };
        let other = Some(RecipeNodeId::new(0, 2));
        for together in [true, false] {
            assert_eq!(second(other, 5.0, 0.2, together), 0, "refused, whole");
            assert_eq!(second(one, 5.0, 0.2, together), 2, "nothing changed");
            assert_eq!(second(other, 7.0, 0.2, together), 2, "another place");
            assert_eq!(second(other, 5.0, 0.35, together), 2, "later");
        }
    }

    /// **What a block draws renames nothing under it and lays out as if
    /// drawn without the block**: the id and the top of the widget after
    /// it, over a block that draws nothing, one widget, several, and one
    /// that ends on room with no widget in it.
    #[test]
    fn a_blocks_contents_rename_nothing_under_it() {
        let draws: [fn(&mut egui::Ui); 4] = [
            |_| {},
            |ui| {
                ui.label("one");
            },
            |ui| {
                let _ = ui.button("one");
                ui.horizontal(|ui| ui.label("two"));
                ui.label("three");
            },
            |ui| {
                ui.label("one");
                ui.add_space(7.0);
            },
        ];
        let after = |draw: fn(&mut egui::Ui), blocked: bool| {
            let mut read = None;
            egui::Context::default()
                .run_ui(egui::RawInput::default(), |ui| {
                    ui.label("above");
                    if blocked {
                        in_ids_of_its_own(ui, key(1), draw);
                    } else {
                        draw(ui);
                    }
                    let under = ui.button("under");
                    read = Some((under.id, under.rect));
                })
                .textures_delta
                .clear();
            read.expect("drawn")
        };
        let (name, _) = after(draws[0], true);
        for (n, draw) in draws.into_iter().enumerate() {
            let (id, rect) = after(draw, true);
            assert_eq!(id, name, "block {n} renames the button under it");
            assert_eq!(rect, after(draw, false).1, "block {n} moves it");
        }
    }

    /// A frame around rows whose last is a block is as tall as around the
    /// same rows with no block, as a mate row ending on its `incomplete`
    /// line is. Red where the block hands its own spacing on as room.
    #[test]
    fn review_a_block_last_in_a_frame_leaves_the_frame_its_height() {
        let height = |blocked: bool| {
            let mut read = 0.0;
            egui::Context::default()
                .run_ui(egui::RawInput::default(), |ui| {
                    let framed = egui::Frame::NONE.show(ui, |ui| {
                        ui.label("above");
                        if blocked {
                            in_ids_of_its_own(ui, key(1), |ui| ui.label("last"));
                        } else {
                            ui.label("last");
                        }
                    });
                    read = framed.response.rect.height();
                })
                .textures_delta
                .clear();
            read
        };
        assert_eq!(height(true), height(false));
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

    /// **A sentence handed down a row in one frame**: 1 leaves above the
    /// pointer's row while 2, new, arrives just under it. Drawn 20 up by
    /// 1's leaving, 2's top is above the pointer this frame; in the
    /// layout the pointer was on it is below, and only 1 counts.
    #[test]
    fn a_block_arriving_under_the_pointer_as_one_above_leaves_is_not_above() {
        let was = [(key(1), (100.0, 20.0))];
        let now = [(key(1), (100.0, 0.0)), (key(2), (180.0, 20.0))];
        assert_eq!(moved_above(&was, &now, 190.0), -20.0);
        // The same with 2 drawn last frame, empty.
        let was = [(key(1), (100.0, 20.0)), (key(2), (200.0, 0.0))];
        assert_eq!(moved_above(&was, &now, 190.0), -20.0);
    }

    /// **Two blocks arriving together above the pointer both count**:
    /// new this frame, inserted together after `P`
    /// (old bottom 100) above a row at 100..140 the pointer is on (125):
    /// the row moves down by both, 40.
    #[test]
    fn two_blocks_arriving_together_above_the_pointer_both_count() {
        let was = [(key(1), (80.0, 20.0))];
        let now = [
            (key(1), (80.0, 20.0)),
            (key(2), (100.0, 20.0)),
            (key(3), (120.0, 20.0)),
        ];
        assert_eq!(moved_above(&was, &now, 125.0), 40.0);
        // The pointer nearer the insertion (115): 3 is drawn at 120,
        // under it this frame, but was inserted at 100 with 2.
        assert_eq!(moved_above(&was, &now, 115.0), 40.0);
    }

    /// The tops a row takes under the real hold, over a real egui context with
    /// `PASSES`. Block `a` (above) grows 40 on a frame's first pass;
    /// block `b`, which ends 9 px above the pointer's row, grows 20 on
    /// that frame's second pass (as a change performed at the end of
    /// the first). `control`: both on the first pass.
    fn row_tops(b_on_second_pass: bool) -> (f32, Vec<f32>, usize) {
        use std::cell::Cell;
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = PASSES);
        let frame = Cell::new(0u32);
        let row = Cell::new(0.0f32);
        let run = |pointer: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                let pass = ui.ctx().current_pass_index();
                let n = frame.get();
                let a = if n >= 6 { 40.0 } else { 0.0 };
                let b_grown = n > 6 || (n == 6 && (pass >= 1 || !b_on_second_pass));
                let b = if b_grown { 50.0 } else { 30.0 };
                // As the Properties pane's (`app.rs`, `Pane::Properties`).
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        reserved(ui);
                        block(ui, "a", |ui| ui.add_space(a));
                        block(ui, "b", |ui| ui.add_space(b));
                        let said = ui.label("ROW ROW ROW ROW");
                        row.set(said.rect.top());
                        ui.add_space(600.0);
                        settle(ui, &Edited::default(), None);
                    });
            });
            frame.set(frame.get() + 1);
            let mut output = output;
            output.textures_delta.clear();
            (row.get(), output.platform_output.num_completed_passes)
        };
        let (top, _) = run(egui::pos2(390.0, 290.0));
        let pointer = egui::pos2(10.0, top + 5.0);
        let mut tops = Vec::new();
        let mut most = 0;
        for _ in 0..10 {
            let (now, passes) = run(pointer);
            tops.push(now);
            most = most.max(passes);
        }
        (top, tops, most)
    }

    #[test]
    fn a_change_first_drawn_on_the_second_pass_is_held() {
        let (top, tops, passes) = row_tops(false);
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "control: both changes on the first pass are held: {top} then {tops:?} ({passes} passes)"
        );
        let (top, tops, passes) = row_tops(true);
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "a change first drawn on the second pass is held: {top} then {tops:?} ({passes} passes)"
        );
    }

    /// the row's painted top per frame under the real hold. Three
    /// blocks above the row (`a`, `b`, `d`), heights from
    /// `heights(frame, pass)`; the pointer rests on the row.
    fn row_tops_three(
        heights: impl Fn(u32, usize) -> [f32; 3],
        frames: u32,
    ) -> (f32, Vec<f32>, usize) {
        use std::cell::Cell;
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = PASSES);
        let frame = Cell::new(0u32);
        let row = Cell::new(0.0f32);
        let run = |pointer: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                let pass = ui.ctx().current_pass_index();
                let [a, b, d] = heights(frame.get(), pass);
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        reserved(ui);
                        block(ui, "a", |ui| ui.add_space(a));
                        block(ui, "b", |ui| ui.add_space(b));
                        block(ui, "d", |ui| ui.add_space(d));
                        let said = ui.label("ROW ROW ROW ROW");
                        row.set(said.rect.top());
                        ui.add_space(600.0);
                        settle(ui, &Edited::default(), None);
                    });
            });
            frame.set(frame.get() + 1);
            let mut output = output;
            output.textures_delta.clear();
            (row.get(), output.platform_output.num_completed_passes)
        };
        let (top, _) = run(egui::pos2(390.0, 290.0));
        let pointer = egui::pos2(10.0, top + 5.0);
        let mut tops = Vec::new();
        let mut most = 0;
        for _ in 0..frames {
            let (now, passes) = run(pointer);
            tops.push(now);
            most = most.max(passes);
        }
        (top, tops, most)
    }

    /// changes from three blocks on passes 1, 2 and 3 of
    /// one frame (frame 6). The third lands on the last pass: the doc
    /// allows that frame displaced; every later frame is held.
    #[test]
    fn changes_on_passes_one_two_and_three() {
        let (top, tops, _passes) = row_tops_three(
            |n, pass| {
                let on = |from: usize| n > 6 || (n == 6 && pass >= from);
                [
                    if on(0) { 50.0 } else { 10.0 },
                    if on(1) { 40.0 } else { 10.0 },
                    if on(2) { 30.0 } else { 10.0 },
                ]
            },
            12,
        );
        // tops[0] is frame 1; frame 6 is tops[5].
        assert!(
            tops.iter()
                .enumerate()
                .all(|(i, now)| i == 5 || (now - top).abs() < 1.0),
            "held on every frame but the one whose last pass changed: {top} then {tops:?}"
        );
        assert!(
            (tops[5] - top).abs() < 31.0,
            "and that frame is displaced by the last pass's change at most: {top} then {tops:?}"
        );
    }

    /// changes on passes 1 and 2 only (two different
    /// blocks), fully held within the frame.
    #[test]
    fn changes_on_passes_one_and_two_are_held_in_the_frame() {
        let (top, tops, _passes) = row_tops_three(
            |n, pass| {
                let on = |from: usize| n > 6 || (n == 6 && pass >= from);
                [
                    if on(0) { 50.0 } else { 10.0 },
                    10.0,
                    if on(1) { 5.0 } else { 30.0 },
                ]
            },
            12,
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "{top} then {tops:?}"
        );
    }

    /// a block that grows on pass 1 and is back on pass 2.
    #[test]
    fn a_block_that_grows_on_one_pass_and_shrinks_back_on_the_next() {
        let (top, tops, _passes) = row_tops_three(
            |n, pass| [if n == 6 && pass == 0 { 50.0 } else { 10.0 }, 10.0, 10.0],
            12,
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "{top} then {tops:?}"
        );
    }

    /// a block that shrinks on pass 1 (room reserved) and
    /// another that grows on pass 2 (takes the reserve).
    #[test]
    fn a_shrink_on_pass_one_and_a_growth_on_pass_two() {
        let (top, tops, _passes) = row_tops_three(
            |n, pass| {
                let on = |from: usize| n > 6 || (n == 6 && pass >= from);
                [
                    if on(0) { 10.0 } else { 50.0 },
                    if on(1) { 70.0 } else { 10.0 },
                    10.0,
                ]
            },
            12,
        );
        assert!(
            tops.iter().all(|now| (now - top).abs() < 1.0),
            "{top} then {tops:?}"
        );
    }

    /// a transient on the last pass only, then a transient
    /// on the first pass of the next frame.
    #[test]
    fn a_change_on_the_last_pass_is_held_from_the_next_frame() {
        let (top, tops, _passes) = row_tops_three(
            |n, pass| {
                let on = |from: usize| n > 6 || (n == 6 && pass >= from);
                [
                    if on(0) { 50.0 } else { 10.0 },
                    if on(1) { 40.0 } else { 10.0 },
                    // Grows on the last pass of frame 6, and is back at
                    // the first pass of frame 7.
                    if n == 6 && pass == 2 { 40.0 } else { 10.0 },
                ]
            },
            12,
        );
        assert!(
            tops.iter()
                .enumerate()
                .all(|(i, now)| i == 5 || (now - top).abs() < 1.0),
            "{top} then {tops:?}"
        );
    }

    /// **The pointer leaves a held change, then arrives where the row
    /// was painted.** Block `a` grows by 40 (`grows`) or shrinks by 40
    /// above the row the pointer rests on, and the hold takes it up by a
    /// scroll or by reserved room; the pointer then leaves the pane, and
    /// the room is given back; on the next frame it arrives on the row
    /// where the leaving frame painted it. Over a pane taller than its
    /// window (`tall`) and one shorter. Answers the row's top before
    /// the change, on each frame the pointer rests through it, on the
    /// leaving frame, and on each frame from the arrival on.
    fn left_then_arrived(tall: bool, grows: bool) -> (f32, Vec<f32>, f32, Vec<f32>) {
        use std::cell::Cell;
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = PASSES);
        let frame = Cell::new(0u32);
        let row = Cell::new(0.0f32);
        let run = |pointer: egui::Pos2| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events: vec![egui::Event::PointerMoved(pointer)],
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let changed = frame.get() >= 6;
                let a = match (grows, changed) {
                    (true, true) | (false, false) => 60.0,
                    _ => 20.0,
                };
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        reserved(ui);
                        block(ui, "a", |ui| ui.add_space(a));
                        let said = ui.label("ROW ROW ROW ROW");
                        row.set(said.rect.top());
                        ui.add_space(if tall { 600.0 } else { 20.0 });
                        settle(ui, &Edited::default(), None);
                    });
            });
            output.textures_delta.clear();
            frame.set(frame.get() + 1);
            row.get()
        };
        let away = egui::pos2(390.0, 290.0);
        let top = run(away);
        let pointer = egui::pos2(10.0, top + 5.0);
        let held: Vec<f32> = (1..10).map(|_| run(pointer)).collect();
        let left = run(away);
        let pointer = egui::pos2(10.0, left + 5.0);
        let arrived = (0..4).map(|_| run(pointer)).collect();
        (top, held, left, arrived)
    }

    /// **What the leaving frame paints is what the pointer arrives
    /// on**: the room given back as the pointer leaves is given back on
    /// the frame it leaves, so the row the person aims at from it is
    /// still there on the frame the pointer reaches it. Red where the
    /// give-back is painted a frame late, on the arrival.
    #[test]
    fn the_room_given_back_as_the_pointer_leaves_is_painted_as_it_leaves() {
        let mut moved = Vec::new();
        for tall in [true, false] {
            for grows in [true, false] {
                let (top, held, left, arrived) = left_then_arrived(tall, grows);
                if held.iter().any(|now| (now - top).abs() >= 1.0) {
                    moved.push(format!(
                        "tall {tall}, grows {grows}: resting at {top}, then {held:?}"
                    ));
                }
                if arrived.iter().any(|now| (now - left).abs() >= 1.0) {
                    moved.push(format!(
                        "tall {tall}, grows {grows}: left at {left}, then {arrived:?}"
                    ));
                }
            }
        }
        assert!(
            moved.is_empty(),
            "the row moves under the arriving pointer: {moved:#?}"
        );
    }

    /// **A menu a row opened, past the pane's rows, is on the pane**:
    /// the pointer rests on its item, which lies under the pane's last
    /// row (a short pane), and block `a` above grows by 40 (`grows`) or
    /// shrinks by 40. The menu moves with the row that opened it, so
    /// the hold keeps the item where the pointer is. Red where a pointer
    /// on such a menu is read as off the pane: the change is not held,
    /// or a room held while the pointer was on the row is given back as
    /// it moves onto the menu.
    #[test]
    fn a_menu_a_row_opened_past_the_rows_is_held_with_them() {
        use std::cell::Cell;
        let mut moved = Vec::new();
        for grows in [true, false] {
            let ctx = egui::Context::default();
            ctx.options_mut(|options| options.max_passes = PASSES);
            let frame = Cell::new(0u32);
            let item = Cell::new(egui::Rect::NOTHING);
            let run = |pointer: egui::Pos2| {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 300.0),
                    )),
                    events: vec![egui::Event::PointerMoved(pointer)],
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    let changed = frame.get() >= 6;
                    let a = if grows == changed { 60.0 } else { 20.0 };
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .animated(false)
                        .show(ui, |ui| {
                            reserved(ui);
                            block(ui, "a", |ui| ui.add_space(a));
                            let row = ui.label("ROW ROW ROW ROW");
                            egui::Area::new(egui::Id::new("menu"))
                                .order(egui::Order::Foreground)
                                .fixed_pos(row.rect.left_bottom() + egui::vec2(0.0, 60.0))
                                .show(ui.ctx(), |ui| item.set(ui.label("ITEM").rect));
                            settle(ui, &Edited::default(), None);
                        });
                });
                output.textures_delta.clear();
                frame.set(frame.get() + 1);
                item.get()
            };
            run(egui::pos2(390.0, 290.0));
            let at = run(egui::pos2(390.0, 290.0));
            let pointer = at.center();
            let tops: Vec<f32> = (2..12).map(|_| run(pointer).top()).collect();
            if tops.iter().any(|top| (top - at.top()).abs() >= 1.0) {
                moved.push(format!("grows {grows}: {} then {tops:?}", at.top()));
            }
        }
        assert!(
            moved.is_empty(),
            "the menu's item moves under the pointer: {moved:#?}"
        );
    }

    /// **A block shrinking after the person scrolled back over a held
    /// scroll.** Block `a` grows 40 above the row the pointer rests on:
    /// the hold scrolls the pane by 40. The person then wheels the pane
    /// back to its top (the pointer still in the pane, so nothing is
    /// given back) and the pointer follows the row, and `a` shrinks
    /// again. The pane has no scroll left to give back, so the hold
    /// reserves the room. Red if the row under the pointer moves on the
    /// shrink.
    #[test]
    fn a_shrink_after_the_person_scrolled_back_over_a_held_scroll_is_reserved() {
        use std::cell::Cell;
        let ctx = egui::Context::default();
        ctx.options_mut(|options| options.max_passes = PASSES);
        let frame = Cell::new(0u32);
        let row = Cell::new(0.0f32);
        let run = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(400.0, 300.0),
                )),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let n = frame.get();
                let a = if (6..30).contains(&n) { 50.0 } else { 10.0 };
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .animated(false)
                    .show(ui, |ui| {
                        reserved(ui);
                        block(ui, "a", |ui| ui.add_space(a));
                        let said = ui.label("ROW ROW ROW ROW");
                        row.set(said.rect.top());
                        ui.add_space(600.0);
                        settle(ui, &Edited::default(), None);
                    });
            });
            output.textures_delta.clear();
            frame.set(frame.get() + 1);
            row.get()
        };
        let moved = |at: egui::Pos2| vec![egui::Event::PointerMoved(at)];
        let top = run(moved(egui::pos2(390.0, 290.0)));
        let pointer = egui::pos2(10.0, top + 5.0);
        // Frames 1..=9: the growth at 6 is held.
        let held: Vec<f32> = (1..10).map(|_| run(moved(pointer))).collect();
        assert!(
            held.iter().all(|now| (now - top).abs() < 1.0),
            "premise: the growth is held: {top} then {held:?}"
        );
        let (reserved_room, scrolled) = outstanding(&ctx);
        assert!(
            scrolled > 39.0 && reserved_room == 0.0,
            "premise: held by a scroll: {reserved_room} reserved, {scrolled} scrolled"
        );
        // The person wheels the pane back to its top.
        run(vec![
            egui::Event::PointerMoved(pointer),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, 400.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::default(),
            },
        ]);
        // Frames 11..=27: the wheel's scroll plays out.
        let wheeled: Vec<f32> = (11..28).map(|_| run(moved(pointer))).collect();
        let before = *wheeled.last().expect("frames ran");
        assert!(
            (before - (top + 40.0)).abs() < 1.0,
            "premise: the person's wheel took the pane back to its top, \
             the row 40 lower: {top} then {wheeled:?}"
        );
        // The pointer follows the row down, onto it again: left where it
        // was, it would rest in `a`, which is then what changes.
        let pointer = egui::pos2(10.0, before + 5.0);
        run(moved(pointer));
        run(moved(pointer));
        // Frame 30: `a` shrinks back.
        let after: Vec<f32> = (30..40).map(|_| run(moved(pointer))).collect();
        assert!(
            after.iter().all(|now| (now - before).abs() < 1.0),
            "the row under the pointer stays where the person left it: \
             {before} then {after:?}"
        );
    }

    /// **The "replaces the pointer's block" rule's reach.** A new
    /// block landing in the span of a block that left is left uncounted
    /// only while the pointer was inside the one that left; with the
    /// pointer on a row under it, both the departure and the arrival
    /// count.
    #[test]
    fn a_new_block_in_a_departed_blocks_span_is_not_counted() {
        // 1 (100..160) leaves; 2, new, 20 tall, is drawn where it began.
        let was = [(key(9), (50.0, 10.0)), (key(1), (100.0, 60.0))];
        let now = [(key(9), (50.0, 10.0)), (key(2), (100.0, 20.0))];
        // Pointer on a row under 1: the row moves up 40.
        assert_eq!(moved_above(&was, &now, 170.0), -40.0);
        // Pointer inside 1, under where 2 lands: on what changed.
        assert_eq!(moved_above(&was, &now, 150.0), 0.0);
        // Two blocks leave (1 above the pointer's, 3 holding the
        // pointer) and a new one lands in 3's span: 1's departure
        // still counts, the arrival in 3's span does not.
        let was = [
            (key(9), (50.0, 10.0)),
            (key(1), (60.0, 40.0)),
            (key(3), (100.0, 60.0)),
        ];
        let now = [(key(9), (50.0, 10.0)), (key(2), (60.0, 20.0))];
        // 2 is placed back at 60, in 1's span and above the pointer:
        // it counts, and 1's leaving counts.
        assert_eq!(moved_above(&was, &now, 150.0), -20.0);
    }

    /// a block leaving while another arrives at the same y, and
    /// new blocks with no block drawn before them that was drawn last
    /// frame.
    #[test]
    fn moved_above_edges() {
        // 1 leaves, 2 arrives where it was; the pointer is under both.
        let was = [(key(9), (50.0, 10.0)), (key(1), (100.0, 20.0))];
        let now = [(key(9), (50.0, 10.0)), (key(2), (100.0, 20.0))];
        assert_eq!(moved_above(&was, &now, 150.0), 0.0);
        // The pointer inside the one that left: nothing under it moved.
        assert_eq!(
            moved_above(&was, &now, 110.0),
            0.0,
            "pointer inside the leaving block"
        );
    }

    /// two new blocks, one above the pointer's row and one just
    /// under it, with no block before them that was drawn last frame —
    /// judged again on the pass after the hold scrolled by the first.
    #[test]
    fn new_blocks_judged_after_the_holds_own_scroll() {
        // Last frame: only block 9, far below. Row at 120..145, pointer 130.
        let was = [(key(9), (400.0, 10.0))];
        // Pass 1: A (new, 20) at 100; row at 140; X (new, 16) at 165; 9 at 436.
        let pass1 = [
            (key(1), (100.0, 20.0)),
            (key(2), (165.0, 16.0)),
            (key(9), (436.0, 10.0)),
        ];
        assert_eq!(moved_above(&was, &pass1, 130.0), 20.0);
        // Pass 2, scrolled by 20: every top 20 up.
        let pass2 = [
            (key(1), (80.0, 20.0)),
            (key(2), (145.0, 16.0)),
            (key(9), (416.0, 10.0)),
        ];
        assert_eq!(
            moved_above(&was, &pass2, 130.0),
            20.0,
            "X is under the row on every pass"
        );
    }
}

/// **The give-back as the pointer leaves, the pane's rows as the last
/// frame painted them, and the popups the pane opened**, driven
/// over a pane that is one tile of the window (`PANE`), with another
/// tile beside it and under it.
#[cfg(test)]
mod reviewer_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::*;
    use std::cell::Cell;

    /// The window.
    const WINDOW: egui::Vec2 = egui::vec2(400.0, 400.0);

    /// The pane's tile: the left half, above a tile under it (as the
    /// Properties pane stands above the Variables pane).
    const PANE: egui::Rect =
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(200.0, 300.0));

    /// Where a pointer off every pane's rows rests: the window's corner,
    /// in the tile beside the pane.
    const AWAY: egui::Pos2 = egui::pos2(390.0, 390.0);

    /// What a frame's pass draws.
    #[derive(Clone, Copy, Debug)]
    struct Scene {
        /// Block `a`'s height above the row; `None` while it is not drawn.
        a: Option<f32>,
        /// A menu the row opened, this far under the row's foot.
        menu: Option<f32>,
        /// A layer drawn by another tile, of this order, at this rect.
        foreign: Option<(egui::Order, egui::Rect)>,
        /// The room under the row: a pane taller than its tile, or not.
        tail: f32,
    }

    /// One frame as painted.
    #[derive(Clone, Copy, Debug)]
    struct Painted {
        /// The row's top.
        row: f32,
        /// The menu's item, if one is open.
        item: Option<egui::Rect>,
        /// The passes the frame took.
        passes: usize,
        /// The hold's (reserved, scrolled).
        outstanding: (f32, f32),
        /// The foot of the pane's rows, as the last pass drew them.
        foot: f32,
    }

    /// A pane under the real hold: `scene(frame, pass)`.
    struct Rig<S: Fn(u32, usize) -> Scene> {
        ctx: egui::Context,
        frame: Cell<u32>,
        scene: S,
    }

    impl<S: Fn(u32, usize) -> Scene> Rig<S> {
        fn new(scene: S) -> Self {
            let ctx = egui::Context::default();
            ctx.options_mut(|options| options.max_passes = PASSES);
            Self {
                ctx,
                frame: Cell::new(0),
                scene,
            }
        }

        /// One frame with the pointer at `pointer`, or gone from the
        /// window.
        fn run(&self, pointer: Option<egui::Pos2>) -> Painted {
            let row = Cell::new(0.0f32);
            let foot = Cell::new(0.0f32);
            let item = Cell::new(None);
            let event = pointer.map_or(egui::Event::PointerGone, egui::Event::PointerMoved);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOW)),
                events: vec![event],
                ..Default::default()
            };
            let mut output = self.ctx.run_ui(input, |ui| {
                let scene = (self.scene)(self.frame.get(), ui.ctx().current_pass_index());
                item.set(None);
                ui.scope_builder(egui::UiBuilder::new().max_rect(PANE), |ui| {
                    ui.set_clip_rect(PANE);
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .animated(false)
                        .show(ui, |ui| {
                            reserved(ui);
                            // As the pane's header: a block on every frame.
                            block(ui, "lead", |ui| ui.add_space(10.0));
                            if let Some(a) = scene.a {
                                block(ui, "a", |ui| ui.add_space(a));
                            }
                            let said = ui.label("ROW ROW ROW");
                            row.set(said.rect.top());
                            if let Some(under) = scene.menu {
                                egui::Area::new(egui::Id::new("menu"))
                                    .order(egui::Order::Foreground)
                                    .fixed_pos(said.rect.left_bottom() + egui::vec2(0.0, under))
                                    .show(ui.ctx(), |ui| {
                                        item.set(Some(ui.label("ITEM ITEM").rect));
                                    });
                            }
                            ui.add_space(scene.tail);
                            foot.set(ui.min_rect().bottom());
                            settle(ui, &Edited::default(), None);
                        });
                });
                if let Some((order, rect)) = scene.foreign {
                    egui::Area::new(egui::Id::new("foreign"))
                        .order(order)
                        .fixed_pos(rect.min)
                        .show(ui.ctx(), |ui| {
                            ui.set_min_size(rect.size());
                            ui.label("FOREIGN");
                        });
                }
            });
            output.textures_delta.clear();
            self.frame.set(self.frame.get() + 1);
            Painted {
                row: row.get(),
                item: item.get(),
                passes: output.platform_output.num_completed_passes,
                outstanding: outstanding(&self.ctx),
                foot: foot.get(),
            }
        }
    }

    /// The four changes: `a` grows, shrinks, arrives, leaves; by 40.
    const CHANGES: [&str; 4] = ["grow", "shrink", "arrive", "leave"];

    fn a_height(change: &str, changed: bool) -> Option<f32> {
        match (change, changed) {
            ("grow", false) | ("shrink", true) => Some(20.0),
            ("grow", true) | ("shrink", false) => Some(60.0),
            ("arrive", false) | ("leave", true) => None,
            ("arrive", true) | ("leave", false) => Some(40.0),
            _ => unreachable!("a change of the four"),
        }
    }

    /// Where the pointer goes as it leaves the pane: another tile beside
    /// it, the tile under it, out of the window, or (short pane) the
    /// pane's own room past its rows.
    fn leave_to(to: &str, past_rows: egui::Pos2) -> Option<egui::Pos2> {
        match to {
            "beside" => Some(egui::pos2(300.0, 100.0)),
            "under" => Some(egui::pos2(100.0, 350.0)),
            "window" => None,
            "past rows" => Some(past_rows),
            _ => unreachable!("a place of the four"),
        }
    }

    /// The row's top with `a` at its height after `change` and no hold:
    /// a fresh pane, the pointer never on it.
    fn natural(change: &'static str, tall: bool) -> f32 {
        let tail = if tall { 600.0 } else { 20.0 };
        let rig = Rig::new(move |_, _| Scene {
            a: a_height(change, true),
            menu: None,
            foreign: None,
            tail,
        });
        rig.run(Some(AWAY));
        rig.run(Some(AWAY)).row
    }

    /// **Claim 1's matrix.** Over a tall and a short pane, each change
    /// landing on pass 1, 2 or 3 of frame 6 with the pointer resting on
    /// the row; then the pointer leaves (beside, under, out of the
    /// window, or past the rows) for 1, 2 or 5 frames and comes back to
    /// where the last leaving frame painted the row. The row must not
    /// move under the resting pointer (but on a frame whose last pass
    /// changed), the leaving frames must paint the layout with no hold
    /// (nothing given back twice or not at all) and not move after the
    /// first, and the row must stand where the pointer arrives.
    #[test]
    fn reviewer_leave_and_return_matrix() {
        let mut broken = Vec::new();
        for tall in [true, false] {
            for change in CHANGES {
                for pass in 0..3usize {
                    for to in ["beside", "under", "window", "past rows"] {
                        if tall && to == "past rows" {
                            continue;
                        }
                        for away in [1usize, 2, 5] {
                            let tail = if tall { 600.0 } else { 20.0 };
                            let rig = Rig::new(move |n, p| Scene {
                                a: a_height(change, n > 6 || (n == 6 && p >= pass)),
                                menu: None,
                                foreign: None,
                                tail,
                            });
                            let top = rig.run(Some(AWAY)).row;
                            let pointer = egui::pos2(10.0, top + 5.0);
                            let rested: Vec<Painted> =
                                (1..10).map(|_| rig.run(Some(pointer))).collect();
                            let case = format!(
                                "tall {tall}, {change} on pass {}, to {to}, {away} away",
                                pass + 1
                            );
                            for (i, painted) in rested.iter().enumerate() {
                                let frame = i + 1;
                                if (painted.row - top).abs() >= 1.0 && !(frame == 6 && pass == 2) {
                                    broken.push(format!(
                                        "{case}: resting row {top} → {} on frame {frame}",
                                        painted.row
                                    ));
                                }
                            }
                            // Past the rows: the pane's room 30 under the
                            // short pane's end, as painted.
                            let past = egui::pos2(10.0, rested[8].row + 20.0 + 30.0);
                            let left: Vec<Painted> =
                                (0..away).map(|_| rig.run(leave_to(to, past))).collect();
                            let want = natural(change, tall);
                            for painted in &left {
                                if (painted.row - want).abs() >= 1.0 {
                                    broken.push(format!(
                                        "{case}: away, row at {} where no hold lays it at {want}",
                                        painted.row
                                    ));
                                }
                                if painted.outstanding != (0.0, 0.0) {
                                    broken.push(format!(
                                        "{case}: away, outstanding {:?}",
                                        painted.outstanding
                                    ));
                                }
                            }
                            let last = left.last().expect("a frame away").row;
                            let pointer = egui::pos2(10.0, last + 5.0);
                            let arrived: Vec<f32> =
                                (0..4).map(|_| rig.run(Some(pointer)).row).collect();
                            if arrived.iter().any(|now| (now - last).abs() >= 1.0) {
                                broken.push(format!(
                                    "{case}: painted at {last} as it left, then {arrived:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert!(broken.is_empty(), "{} broken: {broken:#?}", broken.len());
    }

    /// **Claim 2: a pointer that leaves on the frame of a change.** The
    /// row is held (a growth at frame 6), then on frame 12 a second
    /// change lands on pass 1, 2 or 3 and the pointer leaves on that
    /// very frame. The room is given back by the frame after at the
    /// latest, and the row then stands where no hold lays it.
    #[test]
    fn reviewer_leaving_on_the_frame_of_a_change_gives_the_room_back() {
        let mut broken = Vec::new();
        for tall in [true, false] {
            for second in ["grow", "shrink"] {
                for pass in 0..3usize {
                    for to in ["beside", "window", "past rows"] {
                        if tall && to == "past rows" {
                            continue;
                        }
                        let tail = if tall { 600.0 } else { 20.0 };
                        let rig = Rig::new(move |n, p| {
                            let second_on = n > 12 || (n == 12 && p >= pass);
                            let base = if n >= 6 { 60.0 } else { 20.0 };
                            let delta = match (second, second_on) {
                                (_, false) => 0.0,
                                ("grow", true) => 30.0,
                                _ => -30.0,
                            };
                            Scene {
                                a: Some(base + delta),
                                menu: None,
                                foreign: None,
                                tail,
                            }
                        });
                        let top = rig.run(Some(AWAY)).row;
                        let pointer = egui::pos2(10.0, top + 5.0);
                        for _ in 1..12 {
                            rig.run(Some(pointer));
                        }
                        // Far enough past the rows that no give-back brings
                        // them under it.
                        let past = egui::pos2(10.0, PANE.bottom() - 10.0);
                        let after: Vec<Painted> =
                            (12..16).map(|_| rig.run(leave_to(to, past))).collect();
                        // With no hold, a ends at 60 ± 30, the row 40 ± 30
                        // lower than at the start.
                        let delta = if second == "grow" { 30.0 } else { -30.0 };
                        let want = top + 40.0 + delta;
                        let case = format!(
                            "tall {tall}, {second} on pass {} of the leaving frame, to {to}",
                            pass + 1
                        );
                        if after[1..]
                            .iter()
                            .any(|painted| painted.outstanding != (0.0, 0.0))
                        {
                            broken.push(format!(
                                "{case}: kept {:?}",
                                after.iter().map(|p| p.outstanding).collect::<Vec<_>>()
                            ));
                        }
                        if after[1..]
                            .iter()
                            .any(|painted| (painted.row - want).abs() >= 1.0)
                        {
                            broken.push(format!(
                                "{case}: rows {:?} where no hold lays it at {want}",
                                after.iter().map(|p| p.row).collect::<Vec<_>>()
                            ));
                        }
                    }
                }
            }
        }
        assert!(broken.is_empty(), "{} broken: {broken:#?}", broken.len());
    }

    /// **Claim 3: a menu a row opened that reaches past the pane's
    /// tile.** The row stands near the pane's foot; its menu's item
    /// lies under the pane, in the tile below (as a Properties row's
    /// menu reaches over the Variables pane). The pointer rests on the
    /// row while `a` grows (held by a scroll), then moves onto the
    /// item. The menu moves with the row, so a give-back moves the item
    /// under the pointer.
    #[test]
    fn reviewer_a_menu_reaching_past_the_panes_tile_is_held() {
        let mut broken = Vec::new();
        for change in ["grow", "shrink"] {
            let rig = Rig::new(move |n, _| Scene {
                a: a_height(change, n >= 6).map(|a| a + 200.0),
                menu: Some(60.0),
                foreign: None,
                tail: 20.0,
            });
            let start = rig.run(Some(AWAY));
            let pointer = egui::pos2(10.0, start.row + 5.0);
            let rested: Vec<Painted> = (1..10).map(|_| rig.run(Some(pointer))).collect();
            let item = rested[8].item.expect("the menu is open");
            assert!(
                item.center().y > PANE.bottom(),
                "premise: the item lies under the pane's tile: {item:?}"
            );
            let onto: Vec<Painted> = (0..4).map(|_| rig.run(Some(item.center()))).collect();
            let tops: Vec<f32> = onto.iter().map(|p| p.item.expect("open").top()).collect();
            if tops.iter().any(|top| (top - item.top()).abs() >= 1.0) {
                broken.push(format!("{change}: item at {} then {tops:?}", item.top()));
            }
        }
        assert!(
            broken.is_empty(),
            "the item moves under the pointer: {broken:#?}"
        );
    }

    /// **Claim 3: a menu closing with the pointer off the rows.** The
    /// pointer rests on the menu's item, which lies in the pane past its
    /// rows, while `a` grows (held). The menu then closes (frame 12) and
    /// the pointer stays in the pane's room past the rows: the room is
    /// given back within a frame and the frame after paints the layout
    /// with no hold.
    #[test]
    fn reviewer_a_closed_menu_gives_the_room_back() {
        let rig = Rig::new(|n, _| Scene {
            a: a_height("grow", n >= 6),
            menu: if n < 12 { Some(40.0) } else { None },
            foreign: None,
            tail: 20.0,
        });
        rig.run(Some(AWAY));
        let at = rig.run(Some(AWAY)).item.expect("open");
        let rested: Vec<Painted> = (2..12).map(|_| rig.run(Some(at.center()))).collect();
        assert!(
            rested
                .iter()
                .all(|p| (p.item.expect("open").top() - at.top()).abs() < 1.0),
            "premise: the menu's item is held: {at:?} then {rested:?}"
        );
        assert!(
            rested[9].outstanding.1 > 39.0,
            "premise: held by a scroll: {rested:?}"
        );
        let after: Vec<Painted> = (12..16).map(|_| rig.run(Some(at.center()))).collect();
        // The closed menu is read on the frame it closes on, where the
        // last frame painted it under the pointer: given back on the
        // frame after.
        assert!(
            after[1..].iter().all(|p| p.outstanding == (0.0, 0.0)),
            "given back once the menu closes: {after:?}"
        );
        let want = natural("grow", false);
        assert!(
            after[1..].iter().all(|p| (p.row - want).abs() < 1.0),
            "and painted as no hold lays it ({want}): {after:?}"
        );
    }

    /// **Claim 3: another tile's layer over the pane.** The row is held
    /// by a scroll; the pointer then moves into the pane's room past its
    /// rows, onto a layer another tile drew there: a menu
    /// (`Foreground`) or a tooltip (`Tooltip`). Answers whether the
    /// room is given back.
    fn foreign_over_the_pane(order: egui::Order) -> Vec<Painted> {
        let over = egui::Rect::from_min_size(egui::pos2(20.0, 230.0), egui::vec2(150.0, 40.0));
        let rig = Rig::new(move |n, _| Scene {
            a: a_height("grow", n >= 6),
            menu: None,
            foreign: (n >= 10).then_some((order, over)),
            tail: 20.0,
        });
        let start = rig.run(Some(AWAY));
        let pointer = egui::pos2(10.0, start.row + 5.0);
        for _ in 1..12 {
            rig.run(Some(pointer));
        }
        (12..16).map(|_| rig.run(Some(over.center()))).collect()
    }

    /// Another tile's menu over the pane is not one of its rows (the
    /// pane did not open it), and a tooltip is no menu: on either, the
    /// room is given back.
    #[test]
    fn reviewer_another_tiles_menu_and_a_tooltip_do_not_hold() {
        let menu = foreign_over_the_pane(egui::Order::Foreground);
        let tooltip = foreign_over_the_pane(egui::Order::Tooltip);
        assert!(
            menu.iter().all(|p| p.outstanding == (0.0, 0.0)),
            "another tile's menu over the pane does not hold it: {menu:?}"
        );
        assert!(
            tooltip[1..].iter().all(|p| p.outstanding == (0.0, 0.0)),
            "a tooltip over the pane does not: {tooltip:?}"
        );
    }

    /// **Claim 4: passes per frame.** The pointer rests a point under
    /// the short pane's rows (on the pane, off its rows) while `a` above
    /// grows and shrinks by 40 every `period` frames; and on the rows'
    /// last pixel. No frame takes more than `PASSES`, and a frame with
    /// no change takes one.
    #[test]
    fn reviewer_no_discard_repeats_on_a_still_frame() {
        let mut report = Vec::new();
        for edge in [-1.0f32, 1.0, 21.0, 41.0] {
            let rig = Rig::new(|n, _| Scene {
                a: Some(if (n / 5) % 2 == 1 { 60.0 } else { 20.0 }),
                menu: None,
                foreign: None,
                tail: 20.0,
            });
            let start = rig.run(Some(AWAY));
            let pointer = egui::pos2(10.0, start.foot + edge);
            let painted: Vec<Painted> = (1..40).map(|_| rig.run(Some(pointer))).collect();
            let passes: Vec<usize> = painted.iter().map(|p| p.passes).collect();
            let still: Vec<usize> = painted
                .iter()
                .enumerate()
                .filter(|(i, _)| (i + 1) % 5 != 0 && (i + 1) % 5 != 1)
                .map(|(_, p)| p.passes)
                .collect();
            if still.iter().any(|&n| n > 1) {
                report.push(format!("edge {edge}: passes {passes:?}"));
            }
        }
        assert!(
            report.is_empty(),
            "a still frame took more than one pass: {report:#?}"
        );
    }

    /// **A pointer off the rows as the frame starts is not held against
    /// a give-back no frame painted.** The row is held by a scroll of 40;
    /// the pointer moves 12 under the rows' foot (off them), and on that
    /// frame `a` grows by 30 on pass 1, 2 or 3. Pass 1 gives the scroll
    /// back, which brings the rows down under the pointer; a change on a
    /// later pass is then held against that unpainted layout. Red where
    /// the frame paints a layout that depends on the pass the change
    /// landed on: on pass 1 the rows lay out as no hold lays them, on
    /// pass 2 30 of room is kept. A pass the frame does not take (it
    /// takes two: the give-back's, and the one drawn again) is not
    /// compared.
    #[test]
    fn reviewer_the_layout_after_a_leave_does_not_depend_on_the_changes_pass() {
        let mut painted = Vec::new();
        for pass in 0..3usize {
            let rig = Rig::new(move |n, p| Scene {
                a: Some(
                    if n >= 6 { 60.0 } else { 20.0 }
                        + if n > 12 || (n == 12 && p >= pass) {
                            30.0
                        } else {
                            0.0
                        },
                ),
                menu: None,
                foreign: None,
                tail: 20.0,
            });
            let top = rig.run(Some(AWAY)).row;
            let pointer = egui::pos2(10.0, top + 5.0);
            let rested: Vec<Painted> = (1..12).map(|_| rig.run(Some(pointer))).collect();
            let past = egui::pos2(10.0, rested[10].foot + 12.0);
            let after: Vec<Painted> = (12..16).map(|_| rig.run(Some(past))).collect();
            // A change due on a pass the frame does not take lands on the
            // next frame, judged against the layout this one painted.
            if pass < after[0].passes {
                painted.push((pass + 1, after[0].row, after[3].row, after[3].outstanding));
            }
        }
        assert!(
            painted.len() >= 2,
            "premise: the change lands on two of the leaving frame's passes: {painted:?}"
        );
        assert!(
            painted
                .windows(2)
                .all(|two| (two[0].2 - two[1].2).abs() < 1.0 && two[0].3 == two[1].3),
            "(pass, row as it leaves, row 3 frames on, outstanding) by the change's pass: {painted:?}"
        );
    }
}
