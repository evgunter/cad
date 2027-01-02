//! **Leaving the open document**: what every operation that replaces
//! the document ([`SessionOp::replaces_the_document`]) and closing the
//! window have in common. Each takes the document away, so each comes
//! through one state ([`Leaving`]), which asks first exactly where
//! something would be lost ([`crate::loss`]): a document's going is
//! settled at the end of a frame ([`ViewerApp::settle_leaving`]), the
//! window's before the frame and at its end
//! ([`ViewerApp::answer_close`]).
//!
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state and draws its question.

use std::path::PathBuf;

use eframe::egui;

use super::{Floating, ViewerApp, document_name};
use crate::docio::HandedDocument;
use crate::loss::{Goes, Loss};
use crate::session::{FileStands, SessionOp};

/// **What takes the open document away.**
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Leave {
    /// Another document.
    Open(Chosen),
    /// A new document of this name.
    New(String),
    /// The window, closed. A browser's tab asks in the browser's own
    /// words (`PageFiles::ask_before_leaving`).
    Close,
}

/// **The file chosen to open**, which has been read once by now: a file
/// that does not open asks nothing.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Chosen {
    /// The file at a path, read again when it opens: what opens is what
    /// it holds then.
    Path(PathBuf),
    /// A file a browser handed over, held as it was read: there is
    /// nothing to read again.
    Handed(HandedDocument),
}

impl Chosen {
    /// The file's name.
    fn name(&self) -> String {
        match self {
            Self::Path(path) => super::dropped::said_name(path),
            Self::Handed(file) => file.name.clone(),
        }
    }
}

/// **How far a leaving has come**: one at a time, the last one asked
/// for.
#[derive(Debug, Default)]
pub(super) enum Leaving {
    /// Nothing takes the document away.
    #[default]
    No,
    /// Asked for this frame, and settled once the frame's ops have
    /// landed ([`ViewerApp::settle_leaving`]).
    Pressed(Leave),
    /// It would lose work ([`ViewerApp::losses`]): held until the person
    /// answers ([`Floating::Leave`]).
    Asked(Leave),
    /// The person said yes, this frame.
    Agreed(Leave),
    /// The window is closing, with nothing left to ask.
    Closing,
}

impl Leave {
    /// What goes with it.
    fn goes(&self) -> Goes {
        match self {
            Self::Open(_) | Self::New(_) => Goes::Document,
            Self::Close => Goes::Everything,
        }
    }

    /// What it does to the document called `here`.
    fn said(&self, here: &str) -> String {
        match self {
            Self::Open(file) => format!("Opening {} closes {here}.", file.name()),
            Self::New(name) => format!("Creating {name} closes {here}."),
            Self::Close => format!("Closing the window closes {here}."),
        }
    }

    /// The button that goes ahead.
    fn yes(&self) -> &'static str {
        match self {
            Self::Open(_) => "Open it",
            Self::New(_) => "Create it",
            Self::Close => "Close the window",
        }
    }
}

impl ViewerApp {
    /// **What would be lost if `goes` went away now**
    /// ([`crate::loss::losses`]), of the file and its folder as they were
    /// last looked at.
    pub(super) fn losses(&self, ctx: &egui::Context, goes: Goes) -> Vec<Loss> {
        crate::loss::losses(
            goes,
            self.session.kept(),
            &self.drafts,
            &self.tools,
            crate::widgets::text_in_the_field(ctx).as_deref(),
            self.session.committed_doc(),
        )
    }

    /// **Whether `goes` going away now loses nothing**: the file and its
    /// folder looked at first, since another writer can have changed them.
    fn loses_nothing(&mut self, ctx: &egui::Context, goes: Goes) -> bool {
        self.session.look_at_the_file();
        self.losses(ctx, goes).is_empty()
    }

    /// The words for how the document's changes are kept, for the
    /// question that says they would be lost; `None` where no control
    /// does.
    fn keeping(&self) -> Option<String> {
        let here = document_name(self.session.backing());
        if self.page.is_some() {
            return Some(format!("Save As… downloads {here} first."));
        }
        match self.session.file_stands() {
            Some(FileStands::AsRead) => Some("Save keeps them.".to_owned()),
            Some(FileStands::Moved(choice)) => Some(choice.keeping()),
            None | Some(FileStands::Unread) => self
                .chooser
                .unusable()
                .is_none()
                .then(|| "Save As… keeps them in a file.".to_owned()),
        }
    }

    /// `ops`, without those that leave the document, and the frame's
    /// offers without theirs (`Reopen <file>`): the last of them is
    /// settled once the rest have landed ([`Self::settle_leaving`]). A
    /// file is read here, so one that does not open is refused and
    /// nothing is asked.
    pub(super) fn hold_leaving(&mut self, ops: Vec<SessionOp>) -> Vec<SessionOp> {
        let offered = core::mem::take(&mut self.offered);
        self.offered = self.without_leaving(offered);
        self.without_leaving(ops)
    }

    fn without_leaving(&mut self, ops: Vec<SessionOp>) -> Vec<SessionOp> {
        let mut stay = Vec::with_capacity(ops.len());
        for op in ops {
            let leave = match op {
                SessionOp::Open(path) => {
                    if let Err(refusal) = self.session.reads(&path) {
                        let said = self.refused(&refusal);
                        self.notices.push(said);
                        continue;
                    }
                    Leave::Open(Chosen::Path(path))
                }
                SessionOp::OpenHanded(file) => Leave::Open(Chosen::Handed(file)),
                SessionOp::NewDocument { name } => Leave::New(name),
                op => {
                    debug_assert!(!op.replaces_the_document(), "asked about: {op:?}");
                    stay.push(op);
                    continue;
                }
            };
            self.leaving = Leaving::Pressed(leave);
        }
        stay
    }

    /// **Leave the document, or ask first**: after this frame's ops have
    /// landed, so that a change the same click committed is counted. What
    /// the person agreed to goes ahead, unless something would now be
    /// lost that the question did not name, since another writer can have
    /// saved while it stood; then it is asked again. What was asked for
    /// this frame goes ahead where nothing would be lost, and is asked
    /// about ([`Floating::Leave`]) where something would.
    pub(super) fn settle_leaving(&mut self, ctx: &egui::Context) {
        match core::mem::take(&mut self.leaving) {
            Leaving::Agreed(leave) => {
                let named = self.losses(ctx, leave.goes());
                self.session.look_at_the_file();
                let lost = self.losses(ctx, leave.goes());
                if lost.iter().all(|loss| named.contains(loss)) {
                    self.go(ctx, leave);
                } else {
                    self.leaving = Leaving::Asked(leave);
                }
            }
            Leaving::Pressed(leave) if self.loses_nothing(ctx, leave.goes()) => {
                self.go(ctx, leave);
            }
            Leaving::Pressed(leave) => self.leaving = Leaving::Asked(leave),
            rest @ (Leaving::No | Leaving::Asked(_) | Leaving::Closing) => {
                self.leaving = rest;
                return;
            }
        }
        // The question, or the document that came, is the next frame's.
        ctx.request_repaint();
    }

    /// **A request to close the window, before the frame it came in**,
    /// or with no frame where the window is minimized or covered: judged
    /// anew, of the file and its folder as they are now
    /// ([`Self::answer_close`]).
    pub(super) fn close_requested(&mut self, ctx: &egui::Context) {
        if !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        if matches!(self.leaving, Leaving::Asked(Leave::Close)) {
            self.leaving = Leaving::No;
        }
        self.session.look_at_the_file();
        self.answer_close(ctx);
    }

    /// **Answer a request to close the window**: let it close where
    /// nothing would be lost, and otherwise take the close back and ask
    /// ([`Floating::Leave`]). Asked before the frame, which a hidden
    /// window does not draw, and again once the frame's ops have landed,
    /// for what the frame's own input made: a close already asked about,
    /// or agreed to, is answered. A window that is hidden draws no
    /// question, so it is brought up; where the system lets no program do
    /// that, it asks for the person's attention.
    pub(super) fn answer_close(&mut self, ctx: &egui::Context) {
        let (requested, away) = ctx.input(|input| {
            let window = input.viewport();
            let away = window.visible() == Some(false)
                || window.minimized == Some(true)
                || window.focused == Some(false);
            (window.close_requested(), away)
        });
        if !requested
            || matches!(
                self.leaving,
                Leaving::Asked(Leave::Close) | Leaving::Closing
            )
            || self.losses(ctx, Goes::Everything).is_empty()
        {
            return;
        }
        self.leaving = Leaving::Asked(Leave::Close);
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        if away {
            for bring_up in [
                egui::ViewportCommand::Minimized(false),
                egui::ViewportCommand::Focus,
                egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational),
            ] {
                ctx.send_viewport_cmd(bring_up);
            }
        }
        ctx.request_repaint();
    }

    /// **⌘Q in the desktop app on a Mac is a request to close the window**,
    /// asked as the window's close button is ([`Self::answer_close`]): the
    /// app has no menu of its own whose Quit would end it unasked (`run`).
    /// A browser keeps ⌘Q. It is no toolbar control, so it is not in the
    /// keys' table (`keys.rs`). While the question is up, a held or second
    /// ⌘Q asks nothing more.
    pub(super) fn quit_by_keys(&self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if self.page.is_some() || !ctx.os().is_mac() || input.viewport_id != egui::ViewportId::ROOT
        {
            return;
        }
        let before = input.events.len();
        input.events.retain(|event| !quits(event));
        let asking = matches!(
            self.leaving,
            Leaving::Asked(Leave::Close) | Leaving::Closing
        );
        if input.events.len() < before && !asking {
            let root = input.viewports.entry(egui::ViewportId::ROOT).or_default();
            root.events.push(egui::ViewportEvent::Close);
        }
    }

    /// Answer the question no where this frame's `input` holds an Escape
    /// for it ([`crate::widgets::escape::take_for_the_question`]).
    pub(super) fn escape_the_question(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if matches!(self.leaving, Leaving::Asked(_))
            && crate::widgets::escape::take_for_the_question(ctx, input)
        {
            self.leaving = Leaving::No;
        }
    }

    /// `leave`, done.
    fn go(&mut self, ctx: &egui::Context, leave: Leave) {
        let op = match leave {
            Leave::Open(Chosen::Path(path)) => SessionOp::Open(path),
            Leave::Open(Chosen::Handed(file)) => SessionOp::OpenHanded(file),
            Leave::New(name) => SessionOp::NewDocument { name },
            Leave::Close => {
                self.leaving = Leaving::Closing;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        };
        self.perform_batch(vec![op]);
    }

    /// **Whether the document may go**, asked in a window that closing,
    /// Cancel and Escape all answer no.
    pub(super) fn leave_window(&mut self, ctx: &egui::Context, room: egui::Rect) {
        let Leaving::Asked(leave) = &self.leaving else {
            return;
        };
        let here = document_name(self.session.backing());
        // Read as they stand: the document can be downloaded while the
        // question does.
        let losses = self.losses(ctx, leave.goes());
        let (asked, yes) = (leave.said(&here), leave.yes());
        let leave = leave.clone();
        let keeping = self.keeping();
        let file = self.download_name();
        let mut open = true;
        let (mut commit, mut cancel) = (false, false);
        let kept = egui::Id::new("leave_losses_height");
        let held = ctx.data(|data| data.get_temp::<f32>(kept));
        let drawn = Floating::Leave
            .window(room)
            .open(&mut open)
            .resizable(false)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.set_width(ui.available_width());
                crate::widgets::message(ui, asked);
                let height = held_room(ui, held, |ui| {
                    for loss in &losses {
                        crate::widgets::message(ui, loss.said(&here, &file, keeping.as_deref()));
                    }
                });
                let closing = crate::widgets::commit_row(ui, yes, None, |_| {});
                (commit, cancel) = (closing.commit, closing.cancel.clicked());
                // The window's first pass only measures it.
                (!ui.is_sizing_pass()).then_some(held.unwrap_or(height))
            });
        // Pressing a button commits the text a field still holds, which
        // rewords the losses between the press and its release.
        let over = drawn.and_then(|drawn| {
            let height = drawn.inner??;
            drawn.response.contains_pointer().then_some(height)
        });
        ctx.data_mut(|data| match over {
            Some(height) => {
                data.insert_temp(kept, height);
            }
            None => data.remove::<f32>(kept),
        });
        if commit {
            self.leaving = Leaving::Agreed(leave);
        } else if cancel || !open {
            self.leaving = Leaving::No;
        }
    }
}

/// **Draw `add` in the room it had when the pointer came to it**
/// (`held`), so what is under it stays where it was: words that grow
/// past the room scroll in it, and fewer leave it standing. With no
/// room held, in as much as they take. Answers the height they take.
fn held_room(ui: &mut egui::Ui, held: Option<f32>, add: impl FnOnce(&mut egui::Ui)) -> f32 {
    // One widget either way, so the buttons under it keep their ids as
    // the pointer arrives.
    egui::ScrollArea::vertical()
        .max_height(held.unwrap_or(f32::INFINITY))
        .min_scrolled_height(held.unwrap_or(0.0))
        .auto_shrink([false, held.is_none()])
        .show(ui, add)
        .content_size
        .y
}

/// Whether `event` is ⌘Q pressed, a Mac's Quit, and not ⌃⌘Q, its Lock
/// Screen.
fn quits(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::Q,
            pressed: true,
            modifiers,
            ..
        } if modifiers.matches_exact(egui::Modifiers::MAC_CMD)
    )
}
