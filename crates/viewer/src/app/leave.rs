//! **Leaving the open document**: what Open…, New… and closing the
//! window have in common. Each takes the document away, so each comes
//! through [`ViewerApp::settle_leaving`], which asks first exactly where
//! something would be lost ([`crate::loss`]).
//!
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state and draws its question.

use std::path::PathBuf;

use eframe::egui;

use super::{Floating, ViewerApp, document_name};
use crate::docio::HandedDocument;
use crate::loss::Loss;
use crate::session::SessionOp;

/// **What takes the open document away.**
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Leave {
    /// A file a browser handed over, read already.
    OpenHanded(HandedDocument),
    /// A file at a path.
    Open(PathBuf),
    /// A new document of this name.
    New(String),
    /// The window, closed. A browser's tab asks in the browser's own
    /// words (`PageFiles::ask_before_leaving`).
    Close,
}

impl Leave {
    /// What it does to the document called `here`.
    fn said(&self, here: &str) -> String {
        match self {
            Self::OpenHanded(file) => format!("Opening {} closes {here}.", file.name),
            Self::Open(path) => {
                let file = path.file_name().unwrap_or(path.as_os_str());
                format!("Opening {} closes {here}.", file.to_string_lossy())
            }
            Self::New(name) => format!("Creating {name} closes {here}."),
            Self::Close => format!("Closing the window closes {here}."),
        }
    }

    /// The button that goes ahead.
    fn yes(&self) -> &'static str {
        match self {
            Self::OpenHanded(_) | Self::Open(_) => "Open it",
            Self::New(_) => "Create it",
            Self::Close => "Close the window",
        }
    }
}

impl ViewerApp {
    /// **What would be lost if the document went away now**
    /// ([`crate::loss::losses`]).
    pub(super) fn losses(&self) -> Vec<Loss> {
        crate::loss::losses(
            self.session.kept(),
            &self.drafts,
            &self.tools,
            self.session.committed_doc(),
        )
    }

    /// The words for how the document's changes are kept, for the
    /// question that says they would be lost.
    fn keeping(&self) -> String {
        let here = document_name(self.session.backing());
        if self.page.is_some() {
            format!("Save As… downloads {here} first.")
        } else if self.session.path().is_some() {
            "Save keeps them.".to_owned()
        } else {
            "Save As… keeps them in a file.".to_owned()
        }
    }

    /// **Leave the document, or ask first**: after this frame's ops have
    /// landed, so that a change the same click committed is counted. What
    /// the person agreed to goes ahead; what was asked for this frame
    /// goes ahead where nothing would be lost, and is asked about
    /// ([`Floating::Leave`]) where something would. The last thing asked
    /// for is the one the question is about.
    pub(super) fn settle_leaving(&mut self, ctx: &egui::Context) {
        if let Some(leave) = self.agreed.take() {
            self.go(ctx, leave);
        }
        if ctx.input(|input| input.viewport().close_requested()) && !self.closing {
            if self.losses().is_empty() {
                return;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.leave = Some(Leave::Close);
        }
        let Some(leave) = self.leave.take() else {
            return;
        };
        if self.losses().is_empty() {
            self.asked = None;
            self.go(ctx, leave);
        } else {
            self.asked = Some(leave);
        }
        // The question, or the document that came, is the next frame's.
        ctx.request_repaint();
    }

    /// `leave`, done.
    fn go(&mut self, ctx: &egui::Context, leave: Leave) {
        let op = match leave {
            Leave::OpenHanded(file) => SessionOp::OpenHanded(file),
            Leave::Open(path) => SessionOp::Open(path),
            Leave::New(name) => SessionOp::NewDocument { name },
            Leave::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                return;
            }
        };
        self.perform_batch(vec![op]);
    }

    /// **Whether the document may go**, asked in a window that closing,
    /// Cancel and Escape all answer no.
    pub(super) fn leave_window(&mut self, ctx: &egui::Context, room: egui::Rect) {
        let Some(leave) = &self.asked else {
            return;
        };
        let here = document_name(self.session.backing());
        // Read as they stand: the document can be downloaded while the
        // question does.
        let losses = self.losses();
        let (asked, yes) = (leave.said(&here), leave.yes());
        let keeping = self.keeping();
        let file = self.download_name();
        let mut open = true;
        let mut closing = crate::widgets::Closing::default();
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
                        crate::widgets::message(ui, loss.said(&here, &file, &keeping));
                    }
                });
                closing = crate::widgets::commit_row(ui, yes, None, |_| {});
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
        if closing.commit
            && let Some(leave) = self.asked.take()
        {
            self.agreed = Some(leave);
        } else if closing.cancel || !open {
            self.answer_no();
        }
    }

    /// **The person kept the document**: what would have replaced it
    /// is dropped, and a download the question named is not asked about again.
    pub(super) fn answer_no(&mut self) {
        if self.asked.take().is_some() && self.losses().contains(&Loss::Download) {
            self.session.download_asked_about();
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
