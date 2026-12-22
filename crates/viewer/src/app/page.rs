//! **The chrome over a page's files** ([`crate::page`]): what Open…,
//! Save, Save As… and Copy document do in a build whose files are
//! handed over by a browser, and the browser's own side of it.
//!
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state and draws its controls.

use eframe::egui;

use super::{Control, Floating, UNTITLED, ViewerApp, document_name, save_as_file_name};
use crate::frame;
use crate::loss::Loss;
use crate::page::{HandedFile, PageAnswer, PageFault, PageFiles};
use crate::platform::Folders;
use crate::session::{Refusal, SessionOp};

/// What a control asked of the page this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PageAct {
    /// Hand over the document's file.
    Download,
    /// Put the document's text on the clipboard.
    Copy,
    /// Put up the file chooser.
    Choose,
}

/// This build's page: the browser's, and none on a build with a
/// filesystem.
#[cfg(not(target_family = "wasm"))]
pub(super) fn of_this_build(_ctx: &egui::Context) -> Option<Box<dyn PageFiles>> {
    None
}

/// This build's page: the browser's, and none on a build with a
/// filesystem.
#[cfg(target_family = "wasm")]
pub(super) fn of_this_build(ctx: &egui::Context) -> Option<Box<dyn PageFiles>> {
    Some(Box::new(browser::Browser::new(ctx.clone())))
}

/// **What a download of `file` holds, and what stays behind in the
/// tab**: the document's undo history where it `has_undo`, and its
/// display frames where it `has_moves`. Neither is part of the document
/// (GQ3; IDENTITY DI5), and a save into a folder keeps both beside it.
fn download_note(file: &str, has_undo: bool, has_moves: bool) -> String {
    let left = match (has_undo, has_moves) {
        (false, false) => return format!("downloads {file}, which holds the whole document"),
        (true, false) => "Its undo history stays",
        (false, true) => "Where you moved things in the view stays",
        (true, true) => "Its undo history, and where you moved things in the view, stay",
    };
    format!("downloads {file}, which holds the whole document. {left} in this tab only")
}

impl ViewerApp {
    /// **Send this app's files through `page`**, or through dialogs
    /// where there is none: the one writer of `page`, so the session's
    /// folders are the page's answer to "is this a browser?" and never a
    /// second one.
    pub(super) fn go_through(&mut self, page: Option<Box<dyn PageFiles>>) {
        self.session.set_folders(match page {
            Some(_) => Folders::None,
            None => Folders::OnDisk,
        });
        self.page = page;
    }

    /// **What would be lost if the document went away now**
    /// ([`crate::loss::losses`]).
    fn losses(&self) -> Vec<Loss> {
        crate::loss::losses(
            self.session.kept(),
            &self.drafts,
            &self.tools,
            self.session.committed_doc(),
        )
    }

    /// The name the document's file goes out under.
    fn download_name(&self) -> String {
        save_as_file_name(self.session.backing())
            .unwrap_or_else(|| format!("{UNTITLED}.{}", pncad::workspace::DOC_EXTENSION))
    }

    /// **`control`, drawn as the page's**, where it is one of the
    /// page's; answers whether it was.
    pub(super) fn page_control_ui(&mut self, ui: &mut egui::Ui, control: Control) -> bool {
        let (act, note, blocked) = match control {
            Control::Open => (
                PageAct::Choose,
                "choose a document's file to open".to_owned(),
                None,
            ),
            Control::Save | Control::SaveAs => {
                let history = self.session.history();
                let note = download_note(
                    &self.download_name(),
                    history.len() > 1,
                    self.session.display().holds_frames(),
                );
                (PageAct::Download, note, None)
            }
            Control::CopyDocument => (
                PageAct::Copy,
                format!("copies the text that {} would hold", self.download_name()),
                self.page.as_ref().and_then(|page| page.no_clipboard()),
            ),
            Control::New
            | Control::Undo
            | Control::Redo
            | Control::ZoomToFit
            | Control::Controls => return false,
        };
        let button = ui.add_enabled(blocked.is_none(), egui::Button::new(control.label()));
        let button = match blocked {
            Some(reason) => button.on_disabled_hover_text(reason),
            None => button.on_hover_text(note),
        };
        if button.clicked() {
            self.page_acts.push(act);
        }
        true
    }

    /// **Do what this frame's controls asked of the page**, after its
    /// ops have landed, so a field committed by the click on Save is in
    /// the file; then say whether leaving the page would lose anything.
    pub(super) fn perform_page_acts(&mut self, ctx: &egui::Context) {
        for act in core::mem::take(&mut self.page_acts) {
            if let Some(said) = self.page_act(act) {
                self.notices.push(said);
                // The line is drawn from what the last frame left.
                ctx.request_repaint();
            }
        }
        if let Some(page) = &self.page {
            page.ask_before_leaving(!self.losses().is_empty());
        }
    }

    /// One act of the page, and what there is to say of it.
    fn page_act(&mut self, act: PageAct) -> Option<frame::Message> {
        let page = self.page.as_ref()?;
        let done = match act {
            PageAct::Choose => page.choose().map(|()| None),
            PageAct::Download | PageAct::Copy => {
                let text = match self.session.document_text() {
                    Ok(text) => text,
                    Err(refusal) => return Some(self.refused(&refusal)),
                };
                if act == PageAct::Copy {
                    page.copy(&text);
                    Ok(None)
                } else {
                    let name = self.download_name();
                    page.download(&name, &text).map(|()| {
                        self.session.handed_over();
                        Some(format!("handed {name} to the browser"))
                    })
                }
            }
        };
        match done {
            Ok(said) => said.map(document_news),
            Err(fault) => Some(page_refusal(&fault)),
        }
    }

    /// A refusal outside any operation, by the committed document.
    fn refused(&self, refusal: &Refusal) -> frame::Message {
        let by = pncad::document::Speaker::of(self.session.committed_doc());
        frame::refusal_message(refusal, by)
    }

    /// **Take what the page has answered since the last frame.**
    pub(super) fn take_page_answers(&mut self, ops: &mut Vec<SessionOp>) {
        while let Some(answer) = self.page.as_ref().and_then(|page| page.poll()) {
            match answer {
                PageAnswer::Chosen(file) => self.file_chosen(&file, ops),
                PageAnswer::Copied(Ok(())) => self.notices.push(document_news(
                    "the document's text is on the clipboard".to_owned(),
                )),
                PageAnswer::Copied(Err(fault)) => self.notices.push(page_refusal(&fault)),
            }
        }
    }

    /// **A chosen file**: read once, opened, and asked about first where
    /// that would lose work ([`Floating::OpenFile`]). One that does not
    /// read as a document is refused and replaces nothing, a question
    /// about an earlier one included.
    fn file_chosen(&mut self, file: &HandedFile, ops: &mut Vec<SessionOp>) {
        match self.session.read_handed(file) {
            Err(refusal) => {
                let by = pncad::document::Speaker::of(self.session.committed_doc());
                let said = frame::chosen_file_refused(&file.name, &refusal, by);
                self.notices.push(said);
            }
            Ok(read) if self.losses().is_empty() => {
                self.asked_open = None;
                ops.push(SessionOp::OpenHanded(read));
            }
            Ok(read) => self.asked_open = Some(read),
        }
    }

    /// **Whether the chosen file may replace the document**, asked in a
    /// window that closing, Cancel and Escape all answer no.
    pub(super) fn open_file_window(
        &mut self,
        ctx: &egui::Context,
        room: egui::Rect,
        ops: &mut Vec<SessionOp>,
    ) {
        let Some(chosen) = &self.asked_open else {
            return;
        };
        let here = document_name(self.session.backing());
        // Read as they stand: the document can be downloaded while the
        // question does.
        let losses = self.losses();
        let asked = format!("Opening {} closes {here}.", chosen.name);
        let file = self.download_name();
        let mut open = true;
        let mut closing = crate::widgets::Closing::default();
        let kept = egui::Id::new("open_file_losses_height");
        let held = ctx.data(|data| data.get_temp::<f32>(kept));
        let drawn = Floating::OpenFile
            .window(room)
            .open(&mut open)
            .resizable(false)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.set_width(ui.available_width());
                crate::widgets::message(ui, asked);
                let height = held_room(ui, held, |ui| {
                    for loss in &losses {
                        crate::widgets::message(ui, loss.said(&here, &file));
                    }
                });
                closing = crate::widgets::commit_row(ui, "Open it", None, |_| {});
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
            && let Some(chosen) = self.asked_open.take()
        {
            ops.push(SessionOp::OpenHanded(chosen));
        } else if closing.cancel || !open {
            self.answer_no();
        }
    }

    /// **The person kept the document**: the chosen file goes, and a
    /// download the question named is not asked about again.
    pub(super) fn answer_no(&mut self) {
        if self.asked_open.take().is_some() && self.losses().contains(&Loss::Download) {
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

/// News of an act on the document, said once.
fn document_news(said: String) -> frame::Message {
    frame::Message::new(frame::Subject::Document, said, frame::Retold::Never)
}

/// What the browser did not do, which the same click says again.
fn page_refusal(fault: &PageFault) -> frame::Message {
    frame::Message::new(
        frame::Subject::Document,
        fault.to_string(),
        frame::Retold::Again,
    )
}

/// **The browser's side**: the page's document, its clipboard and its
/// file chooser.
#[cfg(target_family = "wasm")]
mod browser {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::rc::Rc;

    use eframe::egui;
    use eframe::wasm_bindgen::closure::Closure;
    use eframe::wasm_bindgen::{JsCast as _, JsValue};
    use web_sys::js_sys;

    use crate::page::{HandedFile, PageAnswer, PageFault, PageFiles};

    /// The answers that have arrived, and the wake that has them read.
    #[derive(Clone)]
    struct Inbox {
        arrived: Rc<RefCell<VecDeque<PageAnswer>>>,
        ctx: egui::Context,
    }

    impl Inbox {
        fn put(&self, answer: PageAnswer) {
            self.arrived.borrow_mut().push_back(answer);
            self.ctx.request_repaint();
        }
    }

    /// The page's `<input type=file>` with its listener, which lives as
    /// long as it does.
    struct Chooser {
        input: web_sys::HtmlInputElement,
        _changed: Closure<dyn FnMut()>,
    }

    /// The browser page the viewer runs in.
    pub(super) struct Browser {
        inbox: Inbox,
        /// Made with the page and kept; made again at Open… where that
        /// failed, which says why.
        chooser: RefCell<Option<Chooser>>,
        /// Whether the page asks before it goes, and the listener that
        /// asks: made with the page, which it lives as long as.
        asks: Rc<Cell<bool>>,
        _leaving: Option<Closure<dyn FnMut(web_sys::BeforeUnloadEvent)>>,
        /// The last download's object URL. A browser reads it after the
        /// click returns, so it is let go of at the next download.
        last: RefCell<Option<String>>,
    }

    /// What a browser said, in words.
    fn said(error: &JsValue) -> String {
        match error.dyn_ref::<js_sys::Error>() {
            Some(error) => String::from(error.message()),
            None => error.as_string().unwrap_or_else(|| format!("{error:?}")),
        }
    }

    /// The page, or why there is none.
    fn page() -> Result<(web_sys::Document, web_sys::HtmlElement), String> {
        let none = || "there is no page".to_owned();
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or_else(none)?;
        let body = document.body().ok_or_else(none)?;
        Ok((document, body))
    }

    /// An element of the page, hidden: a control the toolbar clicks for
    /// the person.
    fn hidden<T: eframe::wasm_bindgen::JsCast>(tag: &str) -> Result<T, String> {
        let (document, body) = page()?;
        let element = document.create_element(tag).map_err(|e| said(&e))?;
        element.set_attribute("hidden", "").map_err(|e| said(&e))?;
        body.append_child(&element).map_err(|e| said(&e))?;
        element
            .dyn_into::<T>()
            .map_err(|_| format!("the page's <{tag}> is not one"))
    }

    /// Read `file` into the inbox.
    fn read(file: web_sys::File, inbox: Inbox) {
        wasm_bindgen_futures::spawn_local(async move {
            // A size is a whole number of bytes a `f64` holds exactly.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let size = file.size() as u64;
            let bytes = match HandedFile::too_large(size) {
                Some(why) => Err(why),
                None => wasm_bindgen_futures::JsFuture::from(file.array_buffer())
                    .await
                    .map(|buffer| js_sys::Uint8Array::new(&buffer).to_vec().into())
                    .map_err(|e| said(&e)),
            };
            inbox.put(PageAnswer::Chosen(HandedFile {
                name: file.name(),
                bytes,
            }));
        });
    }

    /// The listener that has the browser ask before the page goes, while
    /// `asks`.
    fn leaving(asks: Rc<Cell<bool>>) -> Option<Closure<dyn FnMut(web_sys::BeforeUnloadEvent)>> {
        let window = web_sys::window()?;
        let heard = Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(
            move |event: web_sys::BeforeUnloadEvent| {
                if asks.get() {
                    event.prevent_default();
                    // What a browser older than that rule reads.
                    event.set_return_value("leave");
                }
            },
        );
        window.set_onbeforeunload(Some(heard.as_ref().unchecked_ref()));
        Some(heard)
    }

    impl Browser {
        pub(super) fn new(ctx: egui::Context) -> Self {
            let asks = Rc::new(Cell::new(false));
            let browser = Self {
                _leaving: leaving(Rc::clone(&asks)),
                asks,
                inbox: Inbox {
                    arrived: Rc::default(),
                    ctx,
                },
                chooser: RefCell::default(),
                last: RefCell::default(),
            };
            browser.chooser.replace(browser.chooser().ok());
            browser
        }

        fn chooser(&self) -> Result<Chooser, String> {
            let input: web_sys::HtmlInputElement = hidden("input")?;
            input.set_type("file");
            input.set_accept(&format!(".{}", pncad::workspace::DOC_EXTENSION));
            let (heard, inbox) = (input.clone(), self.inbox.clone());
            let changed = Closure::<dyn FnMut()>::new(move || {
                if let Some(file) = heard.files().and_then(|files| files.get(0)) {
                    read(file, inbox.clone());
                }
                // Emptied, so choosing the same file again is a change.
                heard.set_value("");
            });
            input.set_onchange(Some(changed.as_ref().unchecked_ref()));
            Ok(Chooser {
                input,
                _changed: changed,
            })
        }

        fn start_download(&self, name: &str, text: &str) -> Result<(), String> {
            let parts = js_sys::Array::of1(&JsValue::from_str(text));
            // No type a browser knows, so none appends an extension of
            // its own to the name.
            let kind = web_sys::BlobPropertyBag::new();
            kind.set_type("application/octet-stream");
            let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &kind)
                .map_err(|e| said(&e))?;
            let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| said(&e))?;
            if let Some(old) = self.last.replace(Some(url.clone())) {
                web_sys::Url::revoke_object_url(&old).map_err(|e| said(&e))?;
            }
            let anchor: web_sys::HtmlAnchorElement = hidden("a")?;
            anchor.set_href(&url);
            anchor.set_download(name);
            anchor.click();
            anchor.remove();
            Ok(())
        }
    }

    impl PageFiles for Browser {
        fn download(&self, name: &str, text: &str) -> Result<(), PageFault> {
            self.start_download(name, text).map_err(PageFault::Download)
        }

        fn copy(&self, text: &str) {
            let inbox = self.inbox.clone();
            let Some(window) = web_sys::window() else {
                inbox.put(PageAnswer::Copied(Err(PageFault::Copy(
                    "there is no page".to_owned(),
                ))));
                return;
            };
            let write = window.navigator().clipboard().write_text(text);
            wasm_bindgen_futures::spawn_local(async move {
                let copied = wasm_bindgen_futures::JsFuture::from(write)
                    .await
                    .map(|_| ())
                    .map_err(|e| PageFault::Copy(said(&e)));
                inbox.put(PageAnswer::Copied(copied));
            });
        }

        fn no_clipboard(&self) -> Option<&'static str> {
            let secure = web_sys::window().is_some_and(|window| window.is_secure_context());
            (!secure).then_some(
                "a browser gives the clipboard only to a page served over https — Save As… \
                 downloads the document instead",
            )
        }

        fn choose(&self) -> Result<(), PageFault> {
            let mut held = self.chooser.borrow_mut();
            let chooser = match held.take() {
                Some(chooser) => chooser,
                None => self.chooser().map_err(PageFault::Choose)?,
            };
            chooser.input.click();
            *held = Some(chooser);
            Ok(())
        }

        fn ask_before_leaving(&self, ask: bool) {
            self.asks.set(ask);
        }

        fn poll(&self) -> Option<PageAnswer> {
            self.inbox.arrived.borrow_mut().pop_front()
        }
    }
}
