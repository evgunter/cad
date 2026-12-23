//! **A file dropped on the window**: **Open…** by another door, on the
//! desktop and in a browser's page. One file is opened as a chosen one
//! is, so it is asked about where work would be lost
//! ([`ViewerApp::settle_leaving`]) and refused in the same words. More
//! than one is refused whole, since one document is open at a time and
//! which of them was meant is the person's to say.
//!
//! Module kind: **driver** — part of the app driver: it reads the
//! frame's dropped files and moves the [`ViewerApp`]'s state.

use eframe::egui;

use super::ViewerApp;
use crate::frame;
use crate::page::HandedFile;
use crate::session::SessionOp;

/// The margin between the hover's words and its frame, and between that
/// frame and the picture's edge.
const MARGIN: f32 = 8.0;

impl ViewerApp {
    /// **Take what was dropped since the last frame**: a path to open, or
    /// a file the page reads and answers as it does a chosen one.
    pub(super) fn take_dropped(&mut self, ctx: &egui::Context, ops: &mut Vec<SessionOp>) {
        let files = ctx.input_mut(|input| core::mem::take(&mut input.raw.dropped_files));
        match files.as_slice() {
            [] => {}
            [file] => {
                if let Some(page) = &self.page {
                    page.read(Box::pin(handed(file.clone())));
                    return;
                }
                #[cfg(not(target_family = "wasm"))]
                self.remember_dir(file.path());
                ops.push(SessionOp::Open(file.path().to_path_buf()));
            }
            many => self.notices.push(frame::Message::new(
                frame::Subject::Document,
                format!(
                    "{} files were dropped and none opened: drop one at a time",
                    many.len()
                ),
                frame::Retold::Again,
            )),
        }
    }
}

/// `file` as a page hands one over.
#[cfg(target_family = "wasm")]
async fn handed(file: egui::DroppedFileHandle) -> HandedFile {
    match file.web_file() {
        Some(file) => super::page::handed(file.clone()).await,
        None => HandedFile {
            name: name_of(&*file),
            bytes: Err("the browser gave no file".to_owned()),
        },
    }
}

/// `file` as a page hands one over: a driven app's page, whose files are
/// on the disk.
#[cfg(not(target_family = "wasm"))]
async fn handed(file: egui::DroppedFileHandle) -> HandedFile {
    HandedFile {
        name: name_of(&*file),
        bytes: file.bytes().map(Into::into),
    }
}

/// The file's name, without its folder.
fn name_of(file: &dyn egui::DroppedFile) -> String {
    said_name(file.path())
}

/// **What a file is called**: the last part of its `path`, as text.
pub(super) fn said_name(path: &std::path::Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// What a drop of `held` would do, while something is over the window;
/// `None` where nothing is. A page is told no name before the drop, and a
/// browser counts what is held in its own way (a piece of text is two), so
/// over a page neither is said.
fn would(held: &[egui::HoveredFile], in_page: bool) -> Option<String> {
    match held {
        [] => None,
        _ if in_page => Some("Drop a document here to open it".to_owned()),
        [file] => Some(match &file.path {
            Some(path) => format!("Drop to open {}", said_name(path)),
            None => "Drop to open this file".to_owned(),
        }),
        _ => Some("One document is open at a time: drop one file".to_owned()),
    }
}

/// **What a drop does, over the `picture`** while a file is held over the
/// window. Painted alone, so it takes no pointer and moves nothing.
pub(super) fn held_over(ctx: &egui::Context, picture: egui::Rect, in_page: bool) {
    let Some(words) = ctx.input(|input| would(&input.raw.hovered_files, in_page)) else {
        return;
    };
    let style = ctx.global_style();
    let visuals = &style.visuals;
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("what a drop does"));
    let painter = ctx.layer_painter(layer);
    let galley = painter.layout(
        words,
        egui::TextStyle::Body.resolve(&style),
        visuals.strong_text_color(),
        (picture.width() - 4.0 * MARGIN).max(0.0),
    );
    let at = egui::Rect::from_center_size(picture.center(), galley.size());
    painter.rect(
        at.expand(MARGIN),
        visuals.window_corner_radius,
        visuals.window_fill,
        visuals.window_stroke,
        egui::StrokeKind::Inside,
    );
    painter.galley(at.min, galley, visuals.strong_text_color());
}
