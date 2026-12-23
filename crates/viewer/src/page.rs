//! The browser page's file doors: how a document leaves a build that
//! has no filesystem, and how a file comes back into one.
//!
//! # A file is handed over, never named
//!
//! A page has no paths. It hands the browser a name and a text to
//! download, puts a text on the clipboard, and is handed a file's name
//! and bytes when a person chooses one or drops one on it. [`PageFiles`]
//! is those acts, and the question a browser asks before it lets the page go; what a download holds and what an open does
//! are the session's ([`crate::docio::text`],
//! [`crate::session::SessionOp::OpenHanded`]), which every build has.
//! The browser's implementation is `crate::app`'s.
//!
//! # The answers come later
//!
//! A browser answers a chosen file and a clipboard write after the
//! frame that asked, so both arrive through [`PageFiles::poll`]. A
//! chooser a person dismissed answers nothing.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use core::cell::Cell;
use core::future::Future;
use core::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

/// **The largest file a page reads**, in bytes. A document is text of
/// a few kilobytes to a few megabytes, and a page that runs out of
/// memory is a page whose open document is gone, so a larger file is
/// refused before it is read.
pub const LARGEST_FILE: u64 = 64 * 1024 * 1024;

/// **A file as the browser handed it over**: the name it had where it
/// came from, and its bytes, or why they could not be read.
#[derive(Clone, PartialEq, Eq)]
pub struct HandedFile {
    /// The file's name, with its extension and without its folder.
    pub name: String,
    /// What it holds, unchecked.
    pub bytes: Result<Arc<[u8]>, String>,
}

impl HandedFile {
    /// Why a file of `size` bytes is not read, and `None` for one that
    /// is.
    #[must_use]
    pub fn too_large(size: u64) -> Option<String> {
        const MIB: u64 = 1024 * 1024;
        (size > LARGEST_FILE).then(|| {
            format!(
                "it is {} MB, and the browser build reads a file of at most {} MB",
                size.div_ceil(MIB),
                LARGEST_FILE / MIB
            )
        })
    }
}

/// The bytes are summarised by their length: a document's whole text
/// says nothing a reader of a dump wants.
impl core::fmt::Debug for HandedFile {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { name, bytes } = self;
        f.debug_struct("HandedFile")
            .field("name", name)
            .field("bytes", &bytes.as_ref().map(|bytes| bytes.len()))
            .finish()
    }
}

/// An act the browser did not do, in the words it gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageFault {
    /// The download was not started.
    Download(String),
    /// The text did not reach the clipboard.
    Copy(String),
    /// The file chooser did not open.
    Choose(String),
}

impl core::fmt::Display for PageFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (act, said) = match self {
            Self::Download(said) => ("start the download", said),
            Self::Copy(said) => ("copy the document", said),
            Self::Choose(said) => ("open its file chooser", said),
        };
        write!(f, "the browser did not {act}: {said}")
    }
}

impl core::error::Error for PageFault {}

/// What a page answers after the frame that asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAnswer {
    /// A person chose a file, or dropped one.
    Chosen(HandedFile),
    /// The clipboard took the text, or the browser's refusal.
    Copied(Result<(), PageFault>),
}

/// A dropped file on its way in.
pub type Reading = Pin<Box<dyn Future<Output = HandedFile>>>;

/// **The turns of the files handed over**: a browser reads each in its
/// own time, a small one before a larger one handed over first, and the
/// one handed over last is the one that opens.
#[derive(Clone, Debug, Default)]
pub struct Turns(Rc<Cell<u64>>);

/// One file's turn.
#[derive(Debug)]
pub struct Turn {
    turns: Turns,
    number: u64,
}

impl Turns {
    /// The turn of a file handed over now, which ends every earlier one's.
    #[must_use]
    pub fn next(&self) -> Turn {
        let number = self.0.get() + 1;
        self.0.set(number);
        Turn {
            turns: self.clone(),
            number,
        }
    }
}

impl Turn {
    /// Whether no other file has been handed over since this one was.
    #[must_use]
    pub fn is_last(&self) -> bool {
        self.turns.0.get() == self.number
    }
}

/// **The file acts a page has, and its leaving** (the module docs).
pub trait PageFiles {
    /// Hand the browser `text` to download as a file called `name`.
    /// `Ok` says the browser was asked: whether a person then kept the
    /// file, no page is told.
    ///
    /// # Errors
    ///
    /// [`PageFault::Download`].
    fn download(&self, name: &str, text: &str) -> Result<(), PageFault>;

    /// Put `text` on the clipboard, answered as [`PageAnswer::Copied`].
    fn copy(&self, text: &str);

    /// Why this page has no clipboard to copy to, for the whole run;
    /// `None` where it has one.
    fn no_clipboard(&self) -> Option<&'static str>;

    /// Put up the browser's file chooser, answered as
    /// [`PageAnswer::Chosen`].
    ///
    /// # Errors
    ///
    /// [`PageFault::Choose`].
    fn choose(&self) -> Result<(), PageFault>;

    /// Read a file dropped on the page, answered as
    /// [`PageAnswer::Chosen`]: a drop is the chooser's answer by another
    /// door.
    fn read(&self, dropped: Reading);

    /// **Whether closing or reloading the page asks the person first**,
    /// from now on. The browser asks in its own words, and only once the
    /// person has clicked or typed in the page.
    fn ask_before_leaving(&self, ask: bool);

    /// The next answer that has arrived.
    fn poll(&self) -> Option<PageAnswer>;
}

/// **A page that writes down what it is asked and answers what it is
/// told to**: the browser's stand-in for a driven app. A clone is a
/// handle on the same page.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Default)]
pub struct RecordedPage(std::rc::Rc<std::cell::RefCell<Record>>);

/// What a [`RecordedPage`] was asked, and has yet to answer.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Default)]
struct Record {
    downloads: Vec<(String, String)>,
    copies: Vec<String>,
    choosers: usize,
    answers: std::collections::VecDeque<PageAnswer>,
    refuses: Option<String>,
    no_clipboard: Option<&'static str>,
    asks_before_leaving: bool,
}

#[cfg(any(test, feature = "test-support"))]
impl RecordedPage {
    /// Every download started, name and text, oldest first.
    #[must_use]
    pub fn downloads(&self) -> Vec<(String, String)> {
        self.0.borrow().downloads.clone()
    }

    /// Every text copied, oldest first.
    #[must_use]
    pub fn copies(&self) -> Vec<String> {
        self.0.borrow().copies.clone()
    }

    /// How many times the file chooser was put up.
    #[must_use]
    pub fn choosers(&self) -> usize {
        self.0.borrow().choosers
    }

    /// Whether closing the page now asks first.
    #[must_use]
    pub fn asks_before_leaving(&self) -> bool {
        self.0.borrow().asks_before_leaving
    }

    /// Answer `answer` at the next poll.
    pub fn answer(&self, answer: PageAnswer) {
        self.0.borrow_mut().answers.push_back(answer);
    }

    /// Choose a file called `name` holding `bytes`.
    pub fn chosen(&self, name: &str, bytes: &[u8]) {
        self.answer(PageAnswer::Chosen(HandedFile {
            name: name.to_owned(),
            bytes: Ok(bytes.into()),
        }));
    }

    /// Refuse every act from now on, in `said`'s words.
    pub fn refuse(&self, said: &str) {
        self.0.borrow_mut().refuses = Some(said.to_owned());
    }

    /// Have no clipboard, for the reason `why`.
    pub fn without_clipboard(&self, why: &'static str) {
        self.0.borrow_mut().no_clipboard = Some(why);
    }
}

#[cfg(any(test, feature = "test-support"))]
impl PageFiles for RecordedPage {
    fn download(&self, name: &str, text: &str) -> Result<(), PageFault> {
        let mut record = self.0.borrow_mut();
        if let Some(said) = &record.refuses {
            return Err(PageFault::Download(said.clone()));
        }
        record.downloads.push((name.to_owned(), text.to_owned()));
        Ok(())
    }

    fn copy(&self, text: &str) {
        let mut record = self.0.borrow_mut();
        let answer = match &record.refuses {
            Some(said) => Err(PageFault::Copy(said.clone())),
            None => Ok(()),
        };
        if answer.is_ok() {
            record.copies.push(text.to_owned());
        }
        record.answers.push_back(PageAnswer::Copied(answer));
    }

    fn no_clipboard(&self) -> Option<&'static str> {
        self.0.borrow().no_clipboard
    }

    fn choose(&self) -> Result<(), PageFault> {
        let mut record = self.0.borrow_mut();
        if let Some(said) = &record.refuses {
            return Err(PageFault::Choose(said.clone()));
        }
        record.choosers += 1;
        Ok(())
    }

    /// The file is on the disk here, so it is read by the first poll.
    fn read(&self, mut dropped: Reading) {
        let mut cx = core::task::Context::from_waker(core::task::Waker::noop());
        let core::task::Poll::Ready(file) = dropped.as_mut().poll(&mut cx) else {
            unreachable!("a file on the disk is read at once");
        };
        self.answer(PageAnswer::Chosen(file));
    }

    fn ask_before_leaving(&self, ask: bool) {
        self.0.borrow_mut().asks_before_leaving = ask;
    }

    fn poll(&self) -> Option<PageAnswer> {
        self.0.borrow_mut().answers.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::{HandedFile, LARGEST_FILE, Turns};

    /// *Breaks if* a file read slowly opens over one handed over after it.
    #[test]
    fn the_file_handed_over_last_is_the_one_that_opens() {
        let turns = Turns::default();
        let slow = turns.next();
        assert!(slow.is_last(), "nothing came after it");
        let quick = turns.next();
        assert!(quick.is_last());
        assert!(!slow.is_last(), "read last, and handed over first");
    }

    #[test]
    fn a_file_is_refused_past_the_bound_and_not_at_it() {
        assert_eq!(HandedFile::too_large(LARGEST_FILE), None);
        assert_eq!(
            HandedFile::too_large(LARGEST_FILE + 1).as_deref(),
            Some("it is 65 MB, and the browser build reads a file of at most 64 MB")
        );
    }
}
