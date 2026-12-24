//! **The chrome over a page's files** ([`crate::page`]): what Open…,
//! Save, Save As… and Copy document do in a build whose files are
//! handed over by a browser, and the browser's own side of it.
//!
//! Module kind: **driver** — part of the app driver: it reads and
//! moves the [`ViewerApp`]'s state and draws its controls.

use eframe::egui;

use super::{Control, Stands, UNTITLED, ViewerApp, save_as_file_name};
use crate::frame;
use crate::loss::Goes;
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

    /// The name the document's file goes out under.
    pub(super) fn download_name(&self) -> String {
        save_as_file_name(self.session.backing())
            .unwrap_or_else(|| format!("{UNTITLED}.{}", pncad::workspace::DOC_EXTENSION))
    }

    /// **What `control` asks of the page**, where there is one and the
    /// control is one of its own: which are is said here alone.
    fn page_does(&self, control: Control) -> Option<PageAct> {
        self.page.as_ref()?;
        match control {
            Control::Open => Some(PageAct::Choose),
            Control::Save | Control::SaveAs => Some(PageAct::Download),
            Control::CopyDocument => Some(PageAct::Copy),
            Control::New
            | Control::Undo
            | Control::Redo
            | Control::ZoomToFit
            | Control::Controls => None,
        }
    }

    /// **How `control` stands as the page's** ([`ViewerApp::stands`]),
    /// where it is one of the page's.
    pub(super) fn page_stands(&self, control: Control) -> Option<Stands> {
        let (words, blocked) = match self.page_does(control)? {
            PageAct::Choose => ("choose a document's file to open".to_owned(), None),
            PageAct::Download => {
                let history = self.session.history();
                let note = download_note(
                    &self.download_name(),
                    history.len() > 1,
                    self.session.display().holds_frames(),
                );
                (note, None)
            }
            PageAct::Copy => (
                format!("copies the text that {} would hold", self.download_name()),
                (self.page.as_ref())
                    .and_then(|page| page.no_clipboard())
                    .map(str::to_owned),
            ),
        };
        Some(Stands { blocked, words })
    }

    /// **`control` pressed as the page's**, where it is one of the
    /// page's; answers whether it was.
    pub(super) fn page_press(&mut self, control: Control) -> bool {
        let act = self.page_does(control);
        self.page_acts.extend(act);
        act.is_some()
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
            page.ask_before_leaving(!self.losses(ctx, Goes::Everything).is_empty());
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
    pub(super) fn refused(&self, refusal: &Refusal) -> frame::Message {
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

    /// **A chosen file, or a dropped one**: read once, then opened
    /// ([`ViewerApp::settle_leaving`]). One that does not read as a
    /// document is refused and replaces nothing, a question about an
    /// earlier one included.
    fn file_chosen(&mut self, file: &HandedFile, ops: &mut Vec<SessionOp>) {
        match self.session.read_handed(file) {
            Err(refusal) => {
                let by = pncad::document::Speaker::of(self.session.committed_doc());
                let said = frame::chosen_file_refused(&file.name, &refusal, by);
                self.notices.push(said);
            }
            Ok(read) => ops.push(SessionOp::OpenHanded(read)),
        }
    }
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

#[cfg(target_family = "wasm")]
pub(super) use browser::handed;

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

    use crate::page::{HandedFile, PageAnswer, PageFault, PageFiles, Reading, Turns};

    /// The answers that have arrived, and the wake that has them read.
    #[derive(Clone)]
    struct Inbox {
        arrived: Rc<RefCell<VecDeque<PageAnswer>>>,
        /// Which file was handed over last.
        turns: Turns,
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

    /// `file`, read.
    pub(in crate::app) async fn handed(file: web_sys::File) -> HandedFile {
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
        HandedFile {
            name: file.name(),
            bytes,
        }
    }

    /// Put what `file` reads as into the inbox, where no other has been
    /// handed over while it was read ([`Turns`]).
    fn read(file: impl Future<Output = HandedFile> + 'static, inbox: Inbox) {
        let turn = inbox.turns.next();
        wasm_bindgen_futures::spawn_local(async move {
            let file = file.await;
            if turn.is_last() {
                inbox.put(PageAnswer::Chosen(file));
            }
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
                    turns: Turns::default(),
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
                    read(handed(file), inbox.clone());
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

        fn read(&self, dropped: Reading) {
            read(dropped, self.inbox.clone());
        }

        fn ask_before_leaving(&self, ask: bool) {
            self.asks.set(ask);
        }

        fn poll(&self) -> Option<PageAnswer> {
            self.inbox.arrived.borrow_mut().pop_front()
        }
    }
}
