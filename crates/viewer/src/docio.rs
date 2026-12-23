//! Typed `open(path)` / `save(path)` over the shipped persistence.
//!
//! # Where the I/O lives, and why here
//!
//! The kernel's persistence doors are pure: `save` returns a `String`,
//! `load` consumes one, and neither touches a filesystem. Reading the
//! bytes is therefore an interaction-layer act, and writing them is the
//! store's ([`save`]). These are ordinary typed operations callable with
//! no renderer — a file dialog is a way of choosing the `Path` argument,
//! never a different code path — which is why the round trip is
//! exercised headlessly and only the dialog itself escapes.
//!
//! # A file is the document's state (GQ3)
//!
//! A save writes the current document, and [`open`] answers the
//! history the folder's store holds of it, attached at the node the
//! file is (`crate::history`): undo reaches back past the open.
//!
//! # The layout beside a file is not these doors'
//!
//! [`save`] and [`open`] write and read the document alone. The display
//! frames a session saves beside it are the session's
//! (`crate::session::DocSession`, through `crate::layout`), so a
//! document written through [`save`] or the API over a file the viewer
//! saved leaves that file's layout in place, and the next open through
//! the session restores it: each frame whose space the document still
//! shows with its witness standing in it, every other frame dropped and
//! said.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use pncad::document::{
    ContentPin, DocRef, DocumentId, PartResolver, PersistError, ProfileDoc, Recourse,
    ResolveFailure, Staged, load,
};
use pncad::geom_core::Tol;
use pncad::workspace::{
    HistoryArea, Missing, Replaces, Scan, Version, VersionSource, Workspace, WorkspaceError,
};

use crate::history::{History, HistoryNotice};
use crate::page::HandedFile;
use crate::platform::Folders;

/// The viewer's document seam: part references resolve against **the
/// opened file's own directory**, and nothing else.
///
/// **The directory rule, stated once.** The assembly gallery's part
/// documents sit beside the assembly that pins them, so the store a
/// session consults is exactly the directory of the file it opened —
/// never a remembered directory from a previous document, never a
/// search path. A session with no backing file resolves through
/// [`NoFile`], which refuses every reference stating the viewer's way
/// through: save the document beside its parts.
///
/// **The scan happens at RESOLUTION time, not at open.** Opening a
/// document must not fail because an unrelated sibling file is
/// corrupt or two junk files collide on an id — a directory is not
/// required to be a healthy store until something actually resolves
/// through it. A resolution reads past a `.pncad` whose header does not
/// read ([`DirResolver::listing`]); where the scan refuses the folder
/// (two heads of one id), that refusal arrives typed at the
/// instantiate node, carrying the store's sentence naming the
/// offending files — the status badge GUI-3 built is where it renders.
#[derive(Debug)]
pub struct DirResolver {
    dir: PathBuf,
}

impl DirResolver {
    /// A resolver over `dir`.
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// The directory this resolver consults.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// **The store, opened.** Every read of the session's directory
    /// goes through here — resolution below, and the authoring doors
    /// that list it or mint a pin from it — so the directory rule owns
    /// store access rather than merely describing it, and no second
    /// route can come to consult a different directory.
    ///
    /// The scan happens per call, which is the scan-at-resolution
    /// posture above: this type holds a path, never a cached store.
    ///
    /// # Errors
    ///
    /// The scan's own refusal — [`pncad::workspace::WorkspaceError::Io`],
    /// `Header`, `DuplicateId` — which every caller surfaces typed.
    pub fn workspace(&self) -> Result<Workspace, pncad::workspace::WorkspaceError> {
        Workspace::open(&self.dir)
    }

    /// **The store, opened past its unreadable heads**
    /// ([`Workspace::open_reporting`]): what a reader that lists or
    /// resolves the folder's documents opens, so one `.pncad` whose
    /// header does not read is answered as itself, beside the rest,
    /// rather than refusing the folder. A write still opens
    /// [`Self::workspace`].
    ///
    /// # Errors
    ///
    /// The scan's refusals of the folder as a whole: `Io` on the
    /// directory, `StoreFormat`, `DuplicateId`.
    pub fn listing(
        &self,
    ) -> Result<(Workspace, Vec<pncad::workspace::UnreadHead>), pncad::workspace::WorkspaceError>
    {
        Workspace::open_reporting(&self.dir)
    }
}

impl PartResolver for DirResolver {
    fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        // The scan's refusal is the store's sentence, without its stage
        // word as the store's own resolution carries it; the fault
        // classification is `Unresolved` because the reference itself
        // was never reached.
        let (workspace, _) = self.listing().map_err(|error| {
            ResolveFailure::unresolved(pncad::document::sentence!(error.sentence()))
        })?;
        workspace
            .resolve(doc_ref, tol)
            .map_err(|error| error.resolve_failure(Scan::PerResolution, doc_ref.id))
    }
}

/// **The resolver of a session with no backing file.** No directory
/// holds its parts, so every reference refuses; saving the document
/// beside its parts gives the session a [`DirResolver`] over them.
#[derive(Debug)]
pub struct NoFile(Folders);

impl NoFile {
    /// The one `NoFile` seam every session with `folders` shares. The
    /// evaluation's memo is keyed by its seam's identity, and this seam
    /// answers every reference the same way, so one identity serves all.
    pub fn seam(folders: Folders) -> Arc<dyn PartResolver> {
        static ON_DISK: OnceLock<Arc<dyn PartResolver>> = OnceLock::new();
        static NONE: OnceLock<Arc<dyn PartResolver>> = OnceLock::new();
        let seam = match folders {
            Folders::OnDisk => &ON_DISK,
            Folders::None => &NONE,
        };
        Arc::clone(seam.get_or_init(|| Arc::new(NoFile(folders))))
    }
}

impl PartResolver for NoFile {
    fn resolve(&self, _: &DocRef, _: Tol) -> Result<ProfileDoc, ResolveFailure> {
        Err(ResolveFailure::unresolved(no_file(self.0)))
    }
}

/// What a part reads as where the document has no file, in a session with
/// `folders`: a save beside its parts is the way through only where
/// there is a folder to save into.
pub fn no_file(folders: Folders) -> String {
    match folders {
        Folders::OnDisk => format!(
            "this document has no file, so no directory holds its parts. {}",
            Recourse("save it beside its parts")
        ),
        Folders::None => format!(
            "a browser tab has no folder, so nothing here holds this document's parts. {}",
            Recourse("open its file in the desktop viewer, from the folder that holds them")
        ),
    }
}

/// A refusal on the way from a file.
#[derive(Debug)]
pub enum DocIoError {
    /// The file could not be read.
    Read {
        /// What the OS said.
        message: String,
    },
    /// The document layer refused the bytes. Boxed so the refusal
    /// stays a small `Err`.
    Persist {
        /// The refusal.
        error: Box<PersistError>,
        /// Its sentence under its own stage word, said by the document
        /// the file spells ([`pncad::document::load_refusal_said`]).
        said: pncad::document::Sentence,
    },
    /// The folder's store refused the document's history.
    History(Box<WorkspaceError>),
}

impl core::fmt::Display for DocIoError {
    /// The refusal arms say the document layer's sentence as the viewer
    /// writes it, no id in plain view (G4).
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Read { message } => write!(f, "cannot read the file: {message}"),
            Self::Persist { said, .. } => f.write_str(&crate::tree::said(said)),
            Self::History(error) => write!(f, "{error}"),
        }
    }
}

impl core::error::Error for DocIoError {}

/// Open a document file as the history its folder's store holds of
/// it, on the state the file carries ([`History::open`]), and what of
/// that history was not read. The folder's heads are not read, and its
/// history refuses nothing: the file alone decides whether it opens.
///
/// # Errors
///
/// [`DocIoError::Read`] for the filesystem, [`DocIoError::Persist`]
/// for a file the document layer refuses, [`DocIoError::History`] for
/// a head the shared validator refuses.
pub fn open(path: &Path, tol: Tol) -> Result<(History, Option<HistoryNotice>), DocIoError> {
    open_read(path, document_at(path, tol)?, tol)
}

/// [`open`] for `doc`, read already from the file at `path`.
///
/// # Errors
///
/// [`DocIoError::History`], as [`open`].
pub fn open_read(
    path: &Path,
    doc: ProfileDoc,
    tol: Tol,
) -> Result<(History, Option<HistoryNotice>), DocIoError> {
    History::open(HistoryArea::open(file_dir(path)), doc, tol)
        .map_err(|e| DocIoError::History(Box::new(e)))
}

/// The document the file at `path` holds.
fn document_at(path: &Path, tol: Tol) -> Result<ProfileDoc, DocIoError> {
    let text = std::fs::read_to_string(path).map_err(|e| DocIoError::Read {
        message: e.to_string(),
    })?;
    loaded(&text, tol)
}

/// **The version of document `id` the file at `path` holds**, and
/// `None` where no version of it can be read there.
pub fn version_at(path: &Path, id: DocumentId, tol: Tol) -> Option<ContentPin> {
    let doc = document_at(path, tol).ok()?;
    (doc.id() == id)
        .then(|| Version::of(&doc, tol).ok())?
        .map(|version| version.pin())
}

/// The document `text` spells.
fn loaded(text: &str, tol: Tol) -> Result<ProfileDoc, DocIoError> {
    load(text, tol).map_err(|error| DocIoError::Persist {
        said: pncad::document::load_refusal_said(text, &error, pncad::document::Labels::Kept),
        error: Box::new(error),
    })
}

/// **A document read from a file, not opened yet**: read once, and
/// held while a question about it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadDocument {
    /// The file.
    pub from: ReadFrom,
    /// What it holds.
    pub doc: Arc<ProfileDoc>,
}

/// The file a [`ReadDocument`] was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadFrom {
    /// A file at a path ([`read_file`]).
    Path(PathBuf),
    /// A file of this name a browser handed over ([`read_handed`]).
    Handed(String),
}

impl ReadFrom {
    /// The file's name.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Path(path) => {
                let name = path.file_name().unwrap_or(path.as_os_str());
                name.to_string_lossy().into_owned()
            }
            Self::Handed(name) => name.clone(),
        }
    }
}

/// The document in the file at `path`.
///
/// # Errors
///
/// As [`open`], the history aside.
pub fn read_file(path: &Path, tol: Tol) -> Result<ReadDocument, DocIoError> {
    Ok(ReadDocument {
        doc: Arc::new(document_at(path, tol)?),
        from: ReadFrom::Path(path.to_path_buf()),
    })
}

/// The document in a file a browser handed over.
///
/// # Errors
///
/// As [`open`], in its words: [`DocIoError::Read`] for bytes the
/// browser could not read or that are not text, [`DocIoError::Persist`]
/// for text the document layer refuses.
pub fn read_handed(file: &HandedFile, tol: Tol) -> Result<ReadDocument, DocIoError> {
    let read = |message| DocIoError::Read { message };
    let bytes = file.bytes.as_ref().map_err(|said| read(said.clone()))?;
    // The reader `open` reads a file through, so bytes that are not
    // text are refused in one sentence.
    let text = std::io::read_to_string(&**bytes).map_err(|e| read(e.to_string()))?;
    Ok(ReadDocument {
        from: ReadFrom::Handed(file.name.clone()),
        doc: Arc::new(loaded(&text, tol)?),
    })
}

/// **The whole text of `doc`'s file**: byte for byte what [`save`]
/// writes at its path, for a build that hands the file over instead.
///
/// # Errors
///
/// [`WorkspaceError::Save`], as [`save`] refuses a document the shared
/// validator refuses.
pub fn text(doc: &ProfileDoc, tol: Tol) -> Result<String, WorkspaceError> {
    pncad::document::save(doc, tol).map_err(|error| WorkspaceError::Save {
        id: doc.id(),
        error: Box::new(error),
    })
}

/// Write `doc` at `path` through the store of the folder the file
/// lands in ([`file_dir`]): that folder's scan decides whether this is
/// a create, a resave, or a refusal, before anything is written
/// (`pncad::workspace::Workspace::save_at`).
///
/// # Errors
///
/// The scan's own refusal (`Io`, `Header`, `DuplicateId`), then
/// `save_at`'s: `SaveWouldDuplicateId` for an id the folder holds
/// under another file name, `SaveTargetNotInStore` for a target that
/// is not a `*.pncad` file, `SaveWouldReplaceDocument` for a target
/// that holds another document, `HeadMoved` for a head `replaces`
/// does not name, `NotHeld` for a pinned version neither the folder
/// nor `from` holds under `Missing::Refuse`, `Save` and `Io`.
pub fn save(
    path: &Path,
    doc: &ProfileDoc,
    replaces: Replaces,
    from: &[&dyn VersionSource],
    missing: Missing,
    tol: Tol,
) -> Result<PathBuf, WorkspaceError> {
    Workspace::open(file_dir(path))?.save_at(doc, path, replaces, from, missing, tol)
}

/// Fork `doc` at `path` through that folder's store: the same content
/// under `id`, a fresh id the caller minted
/// (`pncad::workspace::random_document_id`), the session's original
/// file untouched. It is
/// `pncad::workspace::Workspace::save_as_new_document` with the id
/// minted first, so the session writes the fork's history before its
/// head.
///
/// # Errors
///
/// The scan's own refusal, then [`save`]'s.
pub fn save_as_new_document(
    path: &Path,
    doc: &ProfileDoc,
    id: DocumentId,
    from: &[&dyn VersionSource],
    missing: Missing,
    tol: Tol,
) -> Result<PathBuf, WorkspaceError> {
    save(
        path,
        &doc.clone().under_identity(id),
        Replaces::Overwrite,
        from,
        missing,
        tol,
    )
}

/// The folder a document at `path` lives in — its parent, with a bare
/// file name reading as the current directory. It is both the store a
/// save writes through and the directory the session resolves against.
pub fn file_dir(path: &Path) -> PathBuf {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// Whether `a` and `b` name one file: the same path once each is made
/// absolute with its links followed, or, where either is not there to
/// follow, the same spelling.
pub fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
