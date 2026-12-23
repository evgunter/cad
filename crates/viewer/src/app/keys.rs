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
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state.

use std::collections::VecDeque;

use eframe::egui;

use super::{Control, ViewerApp};
use crate::frame;
use crate::session::SessionOp;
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
    fn steps(self) -> Option<typing::Way> {
        match self {
            Self::Undo => Some(typing::Way::Back),
            Self::Redo => Some(typing::Way::Forward),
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

/// One press of Undo or Redo, not yet given to the field that has the
/// keyboard or to the document.
#[derive(Clone, Debug)]
struct Step {
    control: Control,
    way: typing::Way,
    /// The event it came in, which is what a field takes it by.
    event: egui::Event,
}

/// **The presses read and not yet done.**
#[derive(Debug, Default)]
pub(super) struct Pressed {
    /// Each done on a frame of its own, after the one it was read for, so
    /// that a field has taken what was typed before it, and each finds
    /// what the one before it left.
    waiting: VecDeque<Control>,
    /// The one this frame does.
    due: Option<Control>,
    /// The key held down, whose further presses are repeats.
    held: Option<egui::Key>,
    /// The steps behind one a field took this frame: whose they are is
    /// read off what that one leaves.
    undecided: VecDeque<Step>,
    /// The field handed a step that may have moved its caret alone
    /// ([`typing::Reach::Unsettled`]), and the step.
    tried: Option<(egui::Id, Step)>,
}

impl Pressed {
    /// **`step`, given to the field that has the keyboard** while it has
    /// one of its own to make, as key events in `kept`, and to the
    /// document's control otherwise. `typed` is whether this frame types
    /// anything before it. Answers whether a field took it.
    fn decide(
        &mut self,
        ctx: &egui::Context,
        step: Step,
        typed: bool,
        kept: &mut Vec<egui::Event>,
    ) -> bool {
        let field = typing::focused(ctx);
        let reach = match step.way {
            // What the frame types is the field's to take back, and
            // leaves it nothing to put back.
            typing::Way::Back if typed => field.map(|_| typing::Reach::Unsettled),
            typing::Way::Forward if typed => None,
            way @ (typing::Way::Back | typing::Way::Forward) => typing::reach(ctx, way),
        };
        match reach {
            Some(typing::Reach::Unsettled) => {
                kept.push(step.event.clone());
                self.tried = field.map(|field| (field, step));
                true
            }
            Some(typing::Reach::Steps(steps)) => {
                kept.extend(core::iter::repeat_n(step.event, steps));
                true
            }
            None => {
                self.waiting.push_back(step.control);
                false
            }
        }
    }

    /// Whether anything read is still to be done on a later frame.
    fn owes(&self) -> bool {
        !self.waiting.is_empty() || !self.undecided.is_empty() || self.tried.is_some()
    }
}

impl ViewerApp {
    /// **Read the keys of the controls** out of the frame `input` begins,
    /// between it and the last.
    pub(super) fn read_keys(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        typing::between_frames(ctx);
        let paged = self.page.is_some();
        let pressed = &mut self.pressed;
        pressed.due = pressed.due.or_else(|| pressed.waiting.pop_front());
        let mut kept = Vec::with_capacity(input.events.len());
        // An undo that only moved the caret has still to be done.
        if let Some((field, step)) = pressed.tried.take()
            && typing::only_moved_the_caret(ctx, field)
        {
            pressed.undecided.push_front(step);
        }
        let mut taken = false;
        while !taken && let Some(step) = pressed.undecided.pop_front() {
            taken = pressed.decide(ctx, step, false, &mut kept);
        }
        // Whether a field's text may have changed since egui last kept it.
        let mut typed = false;
        for event in core::mem::take(&mut input.events) {
            let (key, modifiers) = match &event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => (*key, *modifiers),
                egui::Event::Key { key, .. } => {
                    pressed.held = pressed.held.filter(|held| held != key);
                    kept.push(event);
                    continue;
                }
                // Its release goes elsewhere.
                egui::Event::WindowFocused(false) => {
                    pressed.held = None;
                    kept.push(event);
                    continue;
                }
                // A Mac's browser never says that a key went up while ⌘
                // was down.
                egui::Event::ModifiersChanged(now) => {
                    pressed.held = pressed.held.filter(|_| now.command);
                    kept.push(event);
                    continue;
                }
                _ => {
                    typed |= matches!(
                        event,
                        egui::Event::Text(_)
                            | egui::Event::Paste(_)
                            | egui::Event::Cut
                            | egui::Event::Ime(_)
                    );
                    kept.push(event);
                    continue;
                }
            };
            let Some((control, keyed)) = Control::pressed_by(ctx, paged, modifiers, key) else {
                typed |= matches!(key, egui::Key::Backspace | egui::Key::Delete);
                kept.push(event);
                continue;
            };
            let repeat = pressed.held.replace(key) == Some(key);
            if repeat && !keyed.repeats {
                continue;
            }
            match control.steps() {
                Some(way) => {
                    let step = Step {
                        control,
                        way,
                        event,
                    };
                    if taken {
                        pressed.undecided.push_back(step);
                    } else {
                        taken = pressed.decide(ctx, step, typed, &mut kept);
                    }
                }
                None => pressed.waiting.push_back(control),
            }
        }
        input.events = kept;
    }

    /// **The press due this frame, done**, before anything draws.
    pub(super) fn press_due(&mut self, ctx: &egui::Context, ops: &mut Vec<SessionOp>) {
        if let Some(control) = self.pressed.due.take() {
            typing::leave(ctx);
            match self.stands(control).blocked {
                None => self.press(ctx, control, ops),
                // The same press says it again.
                Some(why) => self.notices.push(frame::Message::new(
                    frame::Subject::Document,
                    why,
                    frame::Retold::Again,
                )),
            }
            // The line is drawn from what the last frame left.
            ctx.request_repaint();
        }
        if self.pressed.owes() {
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
