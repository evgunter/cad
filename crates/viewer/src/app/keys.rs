//! **The document's controls by keyboard**: one table
//! ([`Control::keyed`]) says which keys press which of the toolbar's
//! controls and what each does, and the toolbar's hovers, the Controls
//! window and the reader of the keys all read it.
//!
//! A key presses its control: it goes through the control's own act
//! ([`ViewerApp::press`]), and where the control is greyed it says on the
//! status line what the control's hover says. As a click on the control
//! would, it first leaves the text field that has the keyboard, so what
//! was typed there lands before it. Undo and Redo are the exception,
//! while that field has something of its own to take back or put back
//! ([`crate::widgets::typing`]): then the key is the field's.
//!
//! **What a person did is done in the order they did it**, however much of
//! it one frame brings. Everything arrives in one queue
//! ([`Pressed::arrived`]), and a frame is handed the front of it, up to
//! the next key of a control: that key is decided at the start of a frame
//! of its own, over what everything before it has left, and what comes
//! after the control's act waits until the window has been drawn with it
//! done ([`Act`]). A click that waited is dropped, and said, where what it was aimed
//! at is no longer under it ([`Aim`]).
//!
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state.

use std::collections::VecDeque;

use eframe::egui;

use super::{Control, DocumentKey, ViewerApp};
use crate::frame;
use crate::session::SessionOp;
use crate::session::refuse::Step;
use crate::widgets::typing;

/// Whether a browser lets a page have a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Browser {
    /// It does.
    Gives,
    /// It keeps it: the page never hears it.
    Keeps,
    /// On a Mac it acts on it as well, whatever the page does.
    KeepsOnAMac,
}

/// Keys pressed together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Chord {
    keys: egui::KeyboardShortcut,
    browser: Browser,
}

impl Chord {
    /// `key` with ctrl, or ⌘ on a Mac.
    const fn command(key: egui::Key) -> Self {
        Self {
            keys: egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key),
            browser: Browser::Gives,
        }
    }

    /// `key` with shift as well.
    const fn shifted(key: egui::Key) -> Self {
        Self {
            keys: egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND.plus(egui::Modifiers::SHIFT),
                key,
            ),
            browser: Browser::Gives,
        }
    }

    const fn in_a_browser(self, browser: Browser) -> Self {
        Self { browser, ..self }
    }

    /// Whether this app has these keys, `paged` in a browser or not.
    fn is_ours(self, paged: bool, mac: bool) -> bool {
        !paged
            || match self.browser {
                Browser::Gives => true,
                Browser::Keeps => false,
                Browser::KeepsOnAMac => !mac,
            }
    }
}

/// A control's keys.
struct Keyed {
    /// What the control does, for its hover and the Controls window.
    does: &'static str,
    chords: Vec<Chord>,
    /// Whether holding the keys down presses it again and again.
    repeats: bool,
}

impl Control {
    /// **The table**: the keys that press this control, and what it does.
    /// `None` for a control with no keys.
    fn keyed(self) -> Option<Keyed> {
        use egui::Key;
        let (does, chords, repeats) = match self {
            Self::New => (
                "start a new document",
                vec![Chord::command(Key::N).in_a_browser(Browser::Keeps)],
                false,
            ),
            Self::Open => ("open a document", vec![Chord::command(Key::O)], false),
            Self::Save => ("save the document", vec![Chord::command(Key::S)], false),
            Self::SaveAs => (
                "save the document to another file",
                vec![Chord::shifted(Key::S)],
                false,
            ),
            Self::Undo => ("undo the last change", vec![Chord::command(Key::Z)], true),
            Self::Redo => (
                "redo the change last undone",
                vec![
                    Chord::shifted(Key::Z),
                    // A Mac's browser opens its history on it.
                    Chord::command(Key::Y).in_a_browser(Browser::KeepsOnAMac),
                ],
                true,
            ),
            Self::CopyDocument | Self::ZoomToFit | Self::Controls => return None,
        };
        Some(Keyed {
            does,
            chords,
            repeats,
        })
    }

    /// What the control does, where the table says it.
    pub(super) fn does(self) -> Option<&'static str> {
        self.keyed().map(|keyed| keyed.does)
    }

    /// **The keys that press this control in this build**, as a person
    /// reads them on this machine; `None` where it has none.
    pub(super) fn keys(self, ctx: &egui::Context, paged: bool) -> Option<String> {
        let mac = ctx.os().is_mac();
        let keys: Vec<String> = (self.keyed()?.chords.iter())
            .filter(|chord| chord.is_ours(paged, mac))
            .map(|chord| ctx.format_shortcut(&chord.keys))
            .collect();
        (!keys.is_empty()).then(|| keys.join(" or "))
    }

    /// The control that `key` presses under `modifiers`. The modifiers are
    /// matched exactly: AltGr is ctrl and alt together, and types letters.
    fn pressed_by(
        ctx: &egui::Context,
        paged: bool,
        modifiers: egui::Modifiers,
        key: egui::Key,
    ) -> Option<(Self, Keyed)> {
        let mac = ctx.os().is_mac();
        Self::ROW.into_iter().find_map(|control| {
            let keyed = control.keyed()?;
            let ours = keyed.chords.iter().any(|chord| {
                chord.is_ours(paged, mac)
                    && chord.keys.logical_key == key
                    && modifiers.matches_exact(chord.keys.modifiers)
            });
            ours.then_some((control, keyed))
        })
    }

    /// Which way the control steps a history, a field's own included.
    fn steps(self) -> Option<Step> {
        match self {
            Self::Undo => Some(Step::Undo),
            Self::Redo => Some(Step::Redo),
            Self::New
            | Self::Open
            | Self::Save
            | Self::SaveAs
            | Self::CopyDocument
            | Self::ZoomToFit
            | Self::Controls => None,
        }
    }
}

/// **What a press of the pointer was aimed at**: the widget under it in
/// the window as it stood when the press arrived, and the document that
/// was drawn. A press that waited for a key's act is handed on only while
/// both still hold ([`Aim::holds`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Aim {
    widget: Option<(egui::LayerId, egui::Id, egui::Rect)>,
    /// `None` for a press that is the same over any document: one on the
    /// toolbar, whose controls stay, or one that can only move the camera
    /// ([`crate::pane::viewport::only_moves_the_camera`]).
    over: Option<DocumentKey>,
}

impl Aim {
    /// Whether a press at `pos` is still aimed so, over the document
    /// `over`.
    fn holds(self, ctx: &egui::Context, pos: egui::Pos2, over: DocumentKey) -> bool {
        self.widget == widget_under(ctx, pos) && self.over.is_none_or(|was| was == over)
    }
}

/// The widget under `pos`, and where it was drawn.
fn widget_under(
    ctx: &egui::Context,
    pos: egui::Pos2,
) -> Option<(egui::LayerId, egui::Id, egui::Rect)> {
    crate::widgets::under(ctx, pos).map(|on| (on.layer_id, on.id, on.rect))
}

/// **A control's act by its key, and how far it is.** Nothing more of the
/// queue is handed on while there is one.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// This frame does it.
    Due(Control),
    /// Done, in a frame that drew the window as it was before: the next
    /// frame draws what it came to.
    Undrawn,
}

/// What arrived, and what it was aimed at, where it is a press of the
/// pointer.
#[derive(Clone, Debug)]
struct Arrived {
    event: egui::Event,
    aim: Option<Aim>,
}

/// A key held down.
#[derive(Clone, Copy, Debug)]
struct Held {
    key: egui::Key,
    /// The field that took its first press: the hold is that field's, and
    /// reaches the document by a new press alone.
    field: Option<egui::Id>,
    /// When it was last heard.
    at: f64,
}

/// How long after the last a press of a held key can still be its repeat,
/// where nothing says that the key went up: longer than a Mac's repeats
/// are apart, and shorter than a person's two presses. The first repeat of
/// a hold comes later than this, so it passes for a press.
const REPEATS_WITHIN: f64 = 0.12;

/// **What a person did, not yet done.**
#[derive(Debug, Default)]
pub(super) struct Pressed {
    /// Every event not yet handed to a frame, in the order they came. One
    /// at the front that presses a control is what the next frame decides.
    arrived: VecDeque<Arrived>,
    /// The act that the rest of the queue waits for.
    act: Option<Act>,
    /// The key held down, whose further presses are repeats.
    held: Option<Held>,
    /// The field handed the undo at the front, which may have moved its
    /// caret alone ([`typing::Reach::Unsettled`]).
    tried: Option<egui::Id>,
    /// Where the toolbar was last drawn.
    toolbar: Option<egui::Rect>,
}

impl Pressed {
    /// The toolbar as this frame drew it.
    pub(super) fn drew_toolbar(&mut self, at: egui::Rect) {
        self.toolbar = Some(at);
    }

    /// Whether everything that arrived is done, and drawn.
    #[cfg(all(any(test, feature = "test-support"), not(target_family = "wasm")))]
    pub(super) fn is_done(&self) -> bool {
        self.arrived.is_empty() && self.act.is_none()
    }
}

impl Pressed {
    /// **What is not a key of a control, heard on its way to the frame**:
    /// answers whether it is handed on. A press of the pointer that waited
    /// and is no longer over what it was aimed at is not, and `outrun` says
    /// so. Its release is, which clicks nothing without it.
    fn passes(
        &mut self,
        ctx: &egui::Context,
        next: &Arrived,
        over: DocumentKey,
        outrun: impl FnOnce(),
    ) -> bool {
        match &next.event {
            egui::Event::Key { key, .. } => {
                self.held = self.held.filter(|held| held.key != *key);
            }
            // Its release goes elsewhere.
            egui::Event::WindowFocused(false) => self.held = None,
            egui::Event::PointerButton {
                pos, pressed: true, ..
            } if next.aim.is_some_and(|aim| !aim.holds(ctx, *pos, over)) => {
                outrun();
                return false;
            }
            _ => {}
        }
        true
    }

    /// **The repeats of the held `key` that piled up behind a slow frame,
    /// dropped**: they are one with the one just read, up to the first
    /// thing a person did other than hold it ([`says_nothing`]).
    fn drop_repeats(&mut self, key: egui::Key) {
        let mut at = 0;
        while let Some(behind) = self.arrived.get(at) {
            if matches!(&behind.event, egui::Event::Key { key: again, pressed: true, .. } if *again == key)
            {
                self.arrived.remove(at);
            } else if says_nothing(&behind.event, key) {
                at += 1;
            } else {
                break;
            }
        }
    }
}

/// **Whether `event`, among the repeats of the held `key`, is nothing a
/// person did between two of them**: the pointer moves under a hand that
/// rests on it, and another key goes up.
fn says_nothing(event: &egui::Event, key: egui::Key) -> bool {
    match event {
        egui::Event::PointerMoved(_) | egui::Event::MouseMoved(_) | egui::Event::PointerGone => {
            true
        }
        egui::Event::Key {
            key: other,
            pressed: false,
            ..
        } => *other != key,
        egui::Event::Ime(ime) => !typing::composes(ime),
        _ => false,
    }
}

/// Who the key at the front of the queue is for.
enum Taker {
    /// A field, which makes this many steps of its own.
    Field(egui::Id, usize),
    /// A field, whose step has to be seen before it is known.
    Unsettled(egui::Id),
    /// A field that holds text and has nothing to put back.
    Keeps(egui::Id),
    /// The document's control.
    Document,
}

impl Taker {
    fn of(ctx: &egui::Context, control: Control) -> Self {
        let (Some(way), Some(field)) = (control.steps(), typing::focused(ctx)) else {
            return Self::Document;
        };
        match typing::reach(ctx, way) {
            Some(typing::Reach::Steps(steps)) => Self::Field(field, steps),
            Some(typing::Reach::Unsettled) => Self::Unsettled(field),
            None if way == Step::Redo && typing::holds_text(ctx) => Self::Keeps(field),
            None => Self::Document,
        }
    }
}

/// What a Redo says in a field that holds text and has nothing to put
/// back.
const NOTHING_TO_PUT_BACK: &str =
    "nothing to redo in the field, whose text is not in the document yet";

/// What is said of a click that waited and was dropped.
const CLICK_OUTRUN: &str =
    "the click came with a key pressed before it, which changed what it was on: click again";

/// A line about a key.
fn said(words: impl Into<String>) -> frame::Message {
    // The same press says it again.
    frame::Message::new(frame::Subject::Document, words.into(), frame::Retold::Again)
}

impl ViewerApp {
    /// **Hand the frame `input` begins the front of what has arrived**, up
    /// to the next key of a control, and decide that key where it is the
    /// first of all. Called between frames, ahead of everything else that
    /// reads the events, so that each reader sees what this frame does.
    pub(super) fn read_keys(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        typing::between_frames(ctx);
        let paged = self.page.is_some();
        let now = crate::widgets::begins_at(ctx, input);
        let over = self.document_key();
        let map = self.input;
        let pressed = &mut self.pressed;
        for event in core::mem::take(&mut input.events) {
            let aim = match &event {
                egui::Event::PointerButton {
                    pos,
                    button,
                    pressed: true,
                    ..
                } => {
                    let widget = widget_under(ctx, *pos);
                    let anywhere = pressed
                        .toolbar
                        .is_some_and(|toolbar| toolbar.contains(*pos))
                        || widget.is_some_and(|(_, id, _)| {
                            crate::pane::viewport::only_moves_the_camera(ctx, &map, id, *button)
                        });
                    let over = (!anywhere).then_some(over);
                    Some(Aim { widget, over })
                }
                _ => None,
            };
            pressed.arrived.push_back(Arrived { event, aim });
        }
        while pressed.act.is_none()
            && !typing::still_moving(ctx)
            && let Some(next) = pressed.arrived.pop_front()
        {
            let control = match &next.event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Control::pressed_by(ctx, paged, *modifiers, *key)
                    .map(|(control, keyed)| (control, keyed.repeats, *key)),
                _ => None,
            };
            let Some((control, repeats, key)) = control else {
                if typing::waits(&input.events, &next.event) {
                    pressed.arrived.push_front(next);
                    break;
                }
                let last = typing::ends_the_frame(&next.event);
                let notices = &mut self.notices;
                if pressed.passes(ctx, &next, over, || notices.push(said(CLICK_OUTRUN))) {
                    input.events.push(next.event);
                }
                if last {
                    break;
                }
                continue;
            };
            // Decided over what everything before it has left.
            if !input.events.is_empty() {
                pressed.arrived.push_front(next);
                break;
            }
            let hold = |field| {
                Some(Held {
                    key,
                    field,
                    at: now,
                })
            };
            // An undo that only moved the caret has still to be done.
            if let Some(field) = pressed.tried.take()
                && !typing::only_moved_the_caret(ctx, field)
            {
                pressed.held = hold(Some(field));
                continue;
            }
            // A Mac's browser says no key went up while ⌘ is down.
            let unsaid = paged && ctx.os().is_mac();
            let repeat = pressed
                .held
                .filter(|held| held.key == key && (!unsaid || now - held.at < REPEATS_WITHIN));
            // The field the hold began in, whose alone its repeats are.
            let begun_in = repeat.and_then(|held| held.field);
            pressed.held = hold(begun_in);
            if repeat.is_some() {
                pressed.drop_repeats(key);
                if !repeats {
                    continue;
                }
            }
            match Taker::of(ctx, control) {
                Taker::Keeps(_) | Taker::Document if begun_in.is_some() => {}
                Taker::Field(field, steps) => {
                    pressed.held = hold(Some(field));
                    (input.events).extend(core::iter::repeat_n(next.event, steps));
                }
                Taker::Unsettled(field) => {
                    pressed.tried = Some(field);
                    // As it was: the next frame decides the same press.
                    pressed.held = repeat.and(hold(begun_in));
                    input.events.push(next.event.clone());
                    pressed.arrived.push_front(next);
                    break;
                }
                Taker::Keeps(field) => {
                    pressed.held = hold(Some(field));
                    self.notices.push(said(NOTHING_TO_PUT_BACK));
                    break;
                }
                Taker::Document => pressed.act = Some(Act::Due(control)),
            }
        }
        typing::handed(ctx, &input.events);
    }

    /// **The press due this frame, done**, before anything draws.
    pub(super) fn press_due(&mut self, ctx: &egui::Context, ops: &mut Vec<SessionOp>) {
        let act = self.pressed.act.take();
        if let Some(Act::Due(control)) = act {
            self.pressed.act = Some(Act::Undrawn);
            typing::leave(ctx);
            match self.stands(control).blocked {
                None => self.press(ctx, control, ops),
                Some(why) => self.notices.push(said(why)),
            }
            // The line is drawn from what the last frame left.
            ctx.request_repaint();
        }
        if !self.pressed.arrived.is_empty() {
            ctx.request_repaint();
        }
    }

    /// **What a control's hover says** over `words`, what it does or why
    /// it cannot: the keys that press it, on a line under them.
    pub(super) fn with_its_keys(
        &self,
        ctx: &egui::Context,
        control: Control,
        words: &str,
    ) -> String {
        match control.keys(ctx, self.page.is_some()) {
            Some(keys) => format!("{words}\n{keys}"),
            None => words.to_owned(),
        }
    }
}

// Panicking is a test's failure mechanism (workspace lint note).
#[allow(clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::Control;

    /// **`README.md`'s "Keys" table is the table**, row for row, on a
    /// machine that is not a Mac. Red where either changes alone.
    #[test]
    fn the_readme_keys_table_is_the_table() {
        let ctx = eframe::egui::Context::default();
        ctx.set_os(eframe::egui::os::OperatingSystem::Nix);
        let rows: String = Control::ROW
            .into_iter()
            .filter_map(|control| Some((control.keys(&ctx, false)?, control.does()?)))
            .map(|(keys, does)| format!("| {keys} | {does} |\n"))
            .collect();
        let section = include_str!("../../README.md")
            .split_once("\n## Keys\n")
            .expect("the README has a `## Keys` section")
            .1;
        let table: String = section
            .lines()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(table, format!("| Keys | Action |\n| --- | --- |\n{rows}"));
    }
}
