//! The workspace store: a folder's heads and every version they pin,
//! read and written.
//!
//! A workspace is a folder of `*.pncad` save files, its *heads*, each a
//! document's current state, and a store beside them that keeps every
//! version it is given and only grows (ASSEMBLY AQ1). A *version* is a
//! document's canonical bytes, named by its pin; the store keeps each
//! once, in one of two areas ([`Area`]): the versions area holds every
//! head and everything a head pins, transitively, and is the only area
//! a resolution reads; the history area holds each document's undo
//! history ([`history`]). Beside each
//! version the store marks which documents hold it, since a fork shares
//! its original's versions and a pin alone does not say which document
//! it is of. Where the files live is a [`Backend`]: a directory
//! ([`Workspace::open`]) or memory ([`Workspace::in_memory`]); the
//! layout is in [`store`]'s docs.
//!
//! [`Workspace::open`] scans the heads, reading each file's `id:`
//! header line (never the body) into an id → path map; a duplicate id
//! is a typed refusal naming both paths, because identity is the
//! store's uniqueness invariant. A store whose format file this build
//! does not read refuses ([`WorkspaceError::StoreFormat`]).
//!
//! [`Workspace::resolve`] takes a [`DocRef`] and serves the version it
//! pins, whatever the document's head: from the versions area where
//! the store marks the document as holding it, the bytes checked
//! against the pin they are named by, or from the head when the head is
//! that version. Either way the document comes through the full load
//! door sequence ([`crate::document::load`]: validation and ambient-ε
//! reconciliation). Any other version refuses typed
//! ([`WorkspaceError::NotHeld`]): a reference is never silently
//! retargeted, and a pin asked for under another document's id is not
//! that document's version. A plain folder with no store resolves its
//! heads as before, and its store is made by the first write.
//!
//! **A version is a file whose bytes hash to its name.** A file under a
//! version's name that does not is no version: a resolution serves the
//! head instead where the head is that version, and refuses
//! [`WorkspaceError::VersionHash`] where nothing else holds it; a write
//! door that has the true bytes writes them over it. Once a file holds
//! its version it is never written again.
//!
//! **Every door that moves a head writes the version and its closure.**
//! [`Workspace::create`], [`Workspace::resave`], [`Workspace::save_at`]
//! and [`Workspace::save_as_new_document`] each write the document's
//! version and every version it pins, transitively, into the versions
//! area before the head, copying each pinned version's bytes from this
//! store or from the [`VersionSource`]s the caller names, and refuse
//! [`WorkspaceError::NotHeld`] only when none has it — unless the
//! caller names [`Missing::Keep`], which leaves such a version not held,
//! as it already was in the document being saved. So every pin a head
//! carries is held, except one that was already not held in the
//! document being saved. A head a door
//! replaces is kept in the versions area first, so a reference pinning
//! it still resolves, and a head that cannot be kept is not replaced
//! ([`WorkspaceError::WouldDropHead`]). The doors that write over a
//! head name the head they replace ([`Replaces`]) and refuse
//! [`WorkspaceError::HeadMoved`] when another writer moved it. A door
//! reads the folder afresh, and holds the store's lock from that read
//! until its head is written, so no other writer moves the head
//! between the check and the write.
//!
//! **A save is two acts** (ASSEMBLY A4). [`Workspace::save_at`] writes
//! a document at a caller-named file in the store and KEEPS its
//! identity, so it refuses typed when the store already holds that id
//! under another name, and refuses a target file that holds a
//! DIFFERENT document. [`Workspace::save_as_new_document`] is the
//! other act: the same content under a FRESH id, an explicit fork that
//! leaves every inbound `DocRef` pinning the old id resolving to the
//! original. A head is the CURRENT state as a snapshot with an empty
//! log; history is the history area's.
//!
//! [`DocumentId::derive`]: crate::document::DocumentId::derive

pub mod history;
pub mod store;

pub use editor_core::persist::Version;
pub use history::{Attached, HistoryArea, HistoryNode, NodeId, Nodes};
pub use store::{
    Area, Backend, DirBackend, MemoryBackend, STORE_DIR, STORE_FORMAT, STORE_IGNORE, StoreLock,
};

use editor_core::say;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::document::{
    ContentPin, DocRef, DocumentId, HeldNodes, Labelled, LabelledBy, Labels, Node, PartResolver,
    PersistError, ProfileDoc, Recourse, ResolveFailure, ResolveFault, Speaker, Staged, content_pin,
    header_document_id, load, save,
};
/// The recourse a [`WorkspaceError::NotHeld`] ends on at the store's
/// own door, after its `Recourse:` label; a part's failure states it
/// after the store's diagnosis.
pub use editor_core::part::NOT_HELD_RECOURSE;
use editor_core::persist::files_named;
use editor_core::{File, FileHash};
use geom_core::Tol;

/// Mints a fresh random [`DocumentId`] from OS randomness — the
/// interactive-authoring constructor. It lives HERE, in
/// the document layer, so the kernel stays
/// deterministic-by-construction: corpus and demo regeneration use
/// [`DocumentId::derive`] and never touch ambient randomness.
///
/// # Errors
///
/// [`WorkspaceError::RandomnessUnavailable`] if the OS entropy source
/// refuses — surfaced, never papered over with a weaker source.
pub fn random_document_id() -> Result<DocumentId, WorkspaceError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| WorkspaceError::RandomnessUnavailable {
        message: e.to_string(),
    })?;
    Ok(DocumentId(u128::from_be_bytes(bytes)))
}

/// The recourse a SAVE refused [`WorkspaceError::NotHeld`] ends on, after
/// its `Recourse:` label: the three ways out for a document that pins a
/// version nothing holds. The last is [`Missing::Keep`].
pub const SAVE_NOT_HELD_RECOURSE: &str = "delete the instance that pins it, accept another \
     version of the part (\"accept updated version\"), or save anyway, which leaves that \
     version not held, as it already is";

/// The recourse a [`WorkspaceError::SaveWouldReplaceDocument`] ends on,
/// after its `Recourse:` label.
pub const SAVE_WOULD_REPLACE_RECOURSE: &str =
    "save under another name, or remove that document from the store first";

/// The extension of a store's heads: a folder's heads are the
/// `*.pncad` files directly in it.
pub const DOC_EXTENSION: &str = "pncad";

/// The recourse a [`WorkspaceError::HeadMoved`] ends on, after its
/// `Recourse:` label: the three ways on for a save whose head another
/// writer moved.
pub const HEAD_MOVED_RECOURSE: &str = "overwrite it, save this as a new document, or reopen it";

/// The recourse a [`WorkspaceError::VersionHash`] ends on, after its
/// `Recourse:` label.
pub const VERSION_HASH_RECOURSE: &str =
    "restore the file from a copy of the store (git restores it), or remove it";

/// The recourse a [`WorkspaceError::StoreFormat`] ends on, after its
/// `Recourse:` label.
pub const STORE_FORMAT_RECOURSE: &str =
    "open the folder with the pncad that wrote its store, or restore the store's `format` file";

/// The recourse a [`WorkspaceError::WouldDropHead`] ends on, after its
/// `Recourse:` label.
pub const WOULD_DROP_HEAD_RECOURSE: &str =
    "repair that file or move it out of the folder, then save again";

/// **A document's head and the version it is**: what a refusal about
/// another version of the document names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadAt {
    /// The head's file.
    pub path: PathBuf,
    /// The version it is.
    pub pin: ContentPin,
}

/// Typed workspace refusal (fail loud; no silent best-effort scans
/// or resolves).
#[derive(Debug)]
pub enum WorkspaceError {
    /// A filesystem operation failed, naming the path.
    Io {
        /// The path the operation touched (the directory for the
        /// scan's `read_dir`, the file otherwise).
        path: PathBuf,
        /// The OS error's class: a resolution states one way through
        /// for a file that is not there and another for one that is.
        kind: std::io::ErrorKind,
        /// The OS error's message.
        message: String,
    },
    /// Two files in the workspace claim the same document id — the
    /// store's uniqueness invariant, refused naming BOTH paths so the
    /// fix is mechanical.
    DuplicateId {
        /// The contested id.
        id: DocumentId,
        /// The path scanned first.
        first: PathBuf,
        /// The path that repeated the id.
        second: PathBuf,
    },
    /// A file's header refused (no or malformed `id:` line), naming
    /// the file.
    Header {
        /// The refusing file.
        path: PathBuf,
        /// The typed persistence refusal (boxed: `PersistError` is a
        /// large enum and this error rides many `Result`s).
        error: Box<PersistError>,
    },
    /// The workspace has no document with the requested id.
    UnknownId {
        /// The id no scanned file claims.
        id: DocumentId,
    },
    /// The resolved file refused to load (the full door sequence:
    /// parse, validate, ε reconciliation), naming the file.
    Load {
        /// The refusing file.
        path: PathBuf,
        /// The typed persistence refusal (boxed, as in `Header`).
        error: Box<PersistError>,
    },
    /// The document loaded, but recomputing its content pin refused
    /// (the canonical serializer itself failed — unreachable short of
    /// a serde bug, since the load just validated the same document;
    /// surfaced under its own arm rather than mislabeled as a load
    /// refusal).
    Pin {
        /// The file whose loaded document would not pin.
        path: PathBuf,
        /// The typed persistence refusal (boxed, as in `Header`).
        error: Box<PersistError>,
    },
    /// The store does not hold the version for the document: its
    /// versions area does not keep it marked as that document's, and
    /// its head is not that version. Recourse: [`NOT_HELD_RECOURSE`].
    NotHeld {
        /// The document.
        id: DocumentId,
        /// The version asked for.
        wanted: ContentPin,
        /// The document's head, where the store has one.
        head: Option<HeadAt>,
    },
    /// The store's format file names a layout this build does not
    /// read, or the store holds versions and has no format file: it was
    /// written by another pncad, and reading it as this one's would
    /// misread it. Recourse: [`STORE_FORMAT_RECOURSE`].
    StoreFormat {
        /// The format file.
        path: PathBuf,
        /// What it holds (its first line), or `None` where there is
        /// none.
        found: Option<String>,
    },
    /// A write would replace the head at `path`, which does not read as
    /// a version the store can keep, so the replaced head would be
    /// lost. Nothing is written. Recourse: [`WOULD_DROP_HEAD_RECOURSE`].
    WouldDropHead {
        /// The head.
        path: PathBuf,
        /// Why it does not read (boxed: this enum).
        error: Box<WorkspaceError>,
    },
    /// A file of the versions area whose bytes are not the version it
    /// is named by: it changed after it was written. Recourse:
    /// [`VERSION_HASH_RECOURSE`].
    VersionHash {
        /// The file.
        path: PathBuf,
        /// The pin its bytes hash to.
        found: ContentPin,
    },
    /// A write that names the head it replaces ([`Replaces::Head`])
    /// found another there: another writer saved the document since.
    /// Nothing is written. Recourse: [`HEAD_MOVED_RECOURSE`].
    HeadMoved {
        /// The document.
        id: DocumentId,
        /// Its head.
        path: PathBuf,
        /// The head the write named.
        expected: ContentPin,
        /// The head there now, or `None` where there is none.
        found: Option<ContentPin>,
    },
    /// The document refused to serialize for a workspace write (the
    /// same shared validator every save runs) — surfaced before any
    /// file is touched, so a refused write leaves the store unchanged.
    Save {
        /// The document that would not save.
        id: DocumentId,
        /// The typed persistence refusal (boxed, as in `Header`).
        error: Box<PersistError>,
    },
    /// A [`Workspace::save_at`] would give one document a SECOND
    /// file: the store already holds this id at another path.
    ///
    /// Distinct from [`WorkspaceError::DuplicateId`] because the
    /// recourse is: nothing is wrong on disk, and the fix is to
    /// choose an act — resave in place, or save AS A NEW DOCUMENT
    /// ([`Workspace::save_as_new_document`]), which mints a fresh id.
    /// `DuplicateId` reports a store that already holds two such
    /// files, whose only fix is deleting one.
    SaveWouldDuplicateId {
        /// The id both files would claim.
        id: DocumentId,
        /// The scanned file that already claims it.
        existing: PathBuf,
        /// The file this save would have written.
        requested: PathBuf,
    },
    /// A [`Workspace::save_at`] target that is the file of ANOTHER
    /// document: the write would replace it, and the store would lose
    /// that part with every reference pinning it. Nothing is wrong on
    /// disk; the recourse is another name, or removing that document
    /// first.
    SaveWouldReplaceDocument {
        /// The document the target file holds.
        id: DocumentId,
        /// The target file.
        path: PathBuf,
    },
    /// A [`Workspace::save_at`] target that is not a document file of
    /// THIS store. A store is a flat directory of `*.pncad` files, so
    /// a target under another directory, or with another extension,
    /// names a file this store's scan would never read.
    SaveTargetNotInStore {
        /// The refused target, as the caller spelled it.
        path: PathBuf,
    },
    /// The OS entropy source refused ([`random_document_id`]).
    RandomnessUnavailable {
        /// The source's message.
        message: String,
    },
    /// [`update_to_store`] found the store's current pin, and the
    /// document-layer elaboration refused it: the id is
    /// referenced nowhere, or every reference already names that pin.
    /// The store did its part; the refusal is about the ASSEMBLY.
    Update {
        /// The typed elaboration refusal.
        error: crate::document::UpdateError,
    },
}

impl core::fmt::Display for WorkspaceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", Labelled(self, Labels::Kept))
    }
}

// The sentence a carrier that names the stage renders (a part whose
// reference did not resolve, a scan the viewer's resolver makes) drops
// the store's stage word, the load door's inside a load it forwards,
// and the label clause the scan and read arms open with. `Update`
// forwards the elaboration's own sentence, `update:` word and all: no
// carrier that names the stage raises it.
//
// A path is text the caller chose, echoed back inside a sentence, so
// every arm delimits it: an undelimited path runs into the prose
// around it and the reader cannot see where the name ends.
impl Staged for WorkspaceError {
    const STAGE: &'static str = "workspace";

    fn say_labelled(
        &self,
        f: &mut editor_core::Sentence,
        labels: Labels,
        by: Speaker<'_>,
    ) -> core::fmt::Result {
        match self {
            Self::Io { path, message, .. } => match labels {
                Labels::Kept => write!(f, "io error at `{}`: {message}", path.display()),
                Labels::Stripped => {
                    write!(f, "`{}` could not be accessed: {message}", path.display())
                }
            },
            Self::DuplicateId { id, first, second } => match labels {
                Labels::Kept => write!(
                    f,
                    "duplicate document id {id}: `{}` and `{}` both claim it — \
                     document ids are unique per workspace",
                    first.display(),
                    second.display()
                ),
                Labels::Stripped => write!(
                    f,
                    "`{}` and `{}` both claim document id {id}, and document ids are unique \
                     per workspace",
                    first.display(),
                    second.display()
                ),
            },
            Self::Header { path, error } => {
                say!(
                    f,
                    format_args!("`{}` refused: ", path.display()),
                    LabelledBy(&**error, labels, by)
                )
            }
            Self::UnknownId { id } => {
                write!(f, "no document with id {id}")
            }
            Self::Load { path, error } => {
                say!(
                    f,
                    format_args!("`{}` refused to load: ", path.display()),
                    LabelledBy(&**error, labels, by)
                )
            }
            Self::Pin { path, error } => say!(
                f,
                format_args!(
                    "`{}` loaded but its content pin would not compute: ",
                    path.display()
                ),
                LabelledBy(&**error, labels, by)
            ),
            Self::NotHeld { id, wanted, head } => {
                write!(f, "this store holds no version {wanted} of document {id}")?;
                if let Some(HeadAt { path, pin }) = head {
                    write!(f, "; its head `{}` is version {pin}", path.display())?;
                }
                // A carrier that names the stage says the recourse
                // itself, after the diagnosis (`PartFault`).
                match labels {
                    Labels::Kept => write!(f, ". {}", Recourse(NOT_HELD_RECOURSE)),
                    Labels::Stripped => Ok(()),
                }
            }
            Self::VersionHash { path, found } => write!(
                f,
                "the version file `{}` hashes to {found}, not to the pin it is named by. {}",
                path.display(),
                Recourse(VERSION_HASH_RECOURSE)
            ),
            Self::StoreFormat { path, found } => {
                match found {
                    Some(found) => write!(
                        f,
                        "the store's format file `{}` says `{found}`, a layout this pncad does \
                         not read: a newer pncad wrote it",
                        path.display()
                    )?,
                    None => write!(
                        f,
                        "the store holds versions but has no format file `{}`, so this pncad \
                         cannot tell how they are laid out",
                        path.display()
                    )?,
                }
                write!(f, ". {}", Recourse(STORE_FORMAT_RECOURSE))
            }
            Self::WouldDropHead { path, error } => {
                say!(
                    f,
                    format_args!(
                        "this save would replace `{}`, which does not read as a version the \
                         store could keep: ",
                        path.display()
                    ),
                    LabelledBy(&**error, Labels::Stripped, by)
                )?;
                write!(f, ". {}", Recourse(WOULD_DROP_HEAD_RECOURSE))
            }
            Self::HeadMoved {
                id,
                path,
                expected,
                found,
            } => {
                match found {
                    Some(found) => write!(
                        f,
                        "the head of document {id} at `{}` is version {found}, not {expected}, \
                         the version this save replaces: it was saved since",
                        path.display()
                    )?,
                    None => write!(
                        f,
                        "document {id} has no head at `{}`, so it is not version {expected}, \
                         the version this save replaces",
                        path.display()
                    )?,
                }
                write!(f, ". {}", Recourse(HEAD_MOVED_RECOURSE))
            }
            Self::Save { id, error } => {
                say!(
                    f,
                    format_args!("document {id} refused to save: "),
                    LabelledBy(&**error, labels, by)
                )
            }
            Self::SaveWouldDuplicateId {
                id,
                existing,
                requested,
            } => write!(
                f,
                "document {id} is already stored at `{}`, so saving it at `{}` \
                 would leave two files claiming one identity — resave it in place, or save \
                 it as a NEW document, which mints a fresh id",
                existing.display(),
                requested.display()
            ),
            Self::SaveWouldReplaceDocument { id, path } => write!(
                f,
                "`{}` holds document {id}, a different document, so saving there would \
                 replace it. {}",
                path.display(),
                Recourse(SAVE_WOULD_REPLACE_RECOURSE)
            ),
            Self::SaveTargetNotInStore { path } => write!(
                f,
                "`{}` is not a save target in this store — a stored document is \
                 a `*.pncad` file directly in the store's root directory, and a different \
                 root is a different store",
                path.display()
            ),
            Self::RandomnessUnavailable { message } => {
                write!(f, "OS randomness unavailable: {message}")
            }
            Self::Update { error } => write!(f, "{error}"),
        }
    }
}

impl core::error::Error for WorkspaceError {}

/// **Which head a write replaces**, named by the writer: a door that
/// writes over a head refuses [`WorkspaceError::HeadMoved`] when the
/// head is not the one named. Required at every such door, with no
/// default: a writer that has not read the head says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Replaces {
    /// The head the writer last read, by its pin.
    Head(ContentPin),
    /// Whatever head is there: the writer means to replace it unread.
    Overwrite,
}

/// **What a write door does with a pinned version nothing holds**:
/// neither this store, nor the document's head, nor any source the
/// caller names. Required at every write door, with no default: saving
/// a document that pins such a version is an act the caller names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// Refuse the write [`WorkspaceError::NotHeld`], naming the first
    /// such version; nothing is written.
    Refuse,
    /// Write anyway: every pinned version something holds is carried as
    /// under [`Missing::Refuse`], and a version nothing holds is left
    /// not held, as it already was, so the head pins it and a
    /// resolution of it refuses: `NotHeld` where the store has a head
    /// of that document, `UnknownId` where it holds nothing of it. A
    /// version is never lost by this, since nothing held it.
    Keep,
}

/// **Somewhere a write door can copy a pinned version from**, beside
/// the target store itself: another folder's store, or the parts an
/// evaluation holds.
pub trait VersionSource {
    /// The version `doc_ref` pins, where this source holds it as
    /// document `doc_ref.id`'s, or `None` where it does not. A write
    /// door takes only a version of that pin.
    ///
    /// # Errors
    ///
    /// The source's own refusal for a version it has and cannot read.
    fn version(&self, doc_ref: &DocRef, tol: Tol) -> Result<Option<Version>, WorkspaceError>;
}

/// A store is a source of every version it resolves.
impl VersionSource for Workspace {
    fn version(&self, doc_ref: &DocRef, tol: Tol) -> Result<Option<Version>, WorkspaceError> {
        match self.served(doc_ref, tol) {
            Ok(Served::Kept(version)) => Ok(Some(version)),
            Ok(Served::Head(doc)) => version_of(&doc, tol).map(Some),
            Err(WorkspaceError::NotHeld { .. } | WorkspaceError::UnknownId { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// An opened workspace: its store, the scanned id → head map, and the
/// write doors. See the module docs.
#[derive(Debug, Clone)]
pub struct Workspace {
    /// Where the heads and versions live; clones share it.
    store: Arc<dyn Backend>,
    /// Document id → head, from the scan.
    by_id: BTreeMap<DocumentId, PathBuf>,
}

/// **The version that `doc` is.**
///
/// # Errors
///
/// [`WorkspaceError::Save`] for a document the shared validator refuses.
pub fn version_of(doc: &ProfileDoc, tol: Tol) -> Result<Version, WorkspaceError> {
    Version::of(doc, tol).map_err(|error| WorkspaceError::Save {
        id: doc.id(),
        error: Box::new(error),
    })
}

/// **The version that `bytes`, read at `path`, are**, with the files that
/// they name from `store`: a refusal of the version within where the store
/// does not have one of them.
///
/// # Errors
///
/// [`WorkspaceError::Io`] for a file that cannot be read.
fn with_files(
    store: &dyn Backend,
    path: impl FnOnce() -> PathBuf,
    bytes: Vec<u8>,
) -> Result<Result<Version, WorkspaceError>, WorkspaceError> {
    let mut files = BTreeMap::new();
    for name in files_named(&bytes) {
        // Bytes that do not hash to the name are not that file.
        if let Some(file) = store.file(name)?.map(File::new)
            && file.hash() == name
        {
            files.insert(name, file);
        }
    }
    Ok(
        Version::of_bytes(bytes, &files).map_err(|error| WorkspaceError::Load {
            path: path(),
            error: Box::new(error),
        }),
    )
}

/// **Writes `version` into `area`**, after each file that it names and the
/// store does not hold, so a version held is held whole. A file that is
/// there and whole is never written over, and a [`Version`] holds no bytes
/// but the ones that their name is the hash of.
fn write_version(store: &dyn Backend, area: Area, version: &Version) -> Result<(), WorkspaceError> {
    for (&name, file) in version.files() {
        let whole = |bytes: Vec<u8>| FileHash::of_bytes(&bytes) == name;
        if !store.file(name)?.is_some_and(whole) {
            store.write_file(name, file.bytes())?;
        }
    }
    store.write_version(area, version.pin(), version.bytes())
}

/// What a resolution serves: a version from the versions area, or the
/// head, which is that version.
enum Served {
    Kept(Version),
    Head(Box<ProfileDoc>),
}

/// What the versions area has under a version's name.
enum Kept {
    /// The version: bytes that hash to its name, and the files they name.
    Held(Version),
    /// A file whose bytes do not, or a version that names a file the store
    /// does not have: no version, refused as the error it carries
    /// ([`WorkspaceError::VersionHash`], [`WorkspaceError::Load`]) where
    /// nothing else holds the version.
    Bad(WorkspaceError),
    /// No file.
    Absent,
}

/// A version a write door owes the store: it whole where the versions
/// area does not hold it, and the mark of the document holding it.
struct Owe {
    id: DocumentId,
    pin: ContentPin,
    version: Option<Version>,
}

/// The versions a write door owes the versions area, gathered before
/// anything is written.
#[derive(Default)]
struct Closure {
    /// The (document, version) pairs already looked at.
    seen: BTreeSet<(DocumentId, ContentPin)>,
    /// What to write, each after the versions it pins.
    owed: Vec<Owe>,
    /// The head each id was looked up at, once per write.
    heads: BTreeMap<DocumentId, Option<(PathBuf, ContentPin, ProfileDoc)>>,
}

/// Whether a missing version refuses the write, or is passed over.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owed {
    /// The version written, under [`Missing::Refuse`]: everything it
    /// pins must be held.
    All,
    /// A head being replaced, or the version written under
    /// [`Missing::Keep`]: what it pins that the store, a head or a
    /// source holds is kept, and a version nothing holds stays not
    /// held.
    Held,
}

/// The folder's heads, read into an id → head map, after the store's
/// format is checked. See [`Workspace::open`].
fn scan(store: &dyn Backend) -> Result<BTreeMap<DocumentId, PathBuf>, WorkspaceError> {
    scan_with(store, |unread| Err(unread.error))
}

/// **A `.pncad` the scan could not read as a document**: its file, and
/// the store's refusal of it, a `Header` or a read's `Io`
/// ([`Workspace::open_reporting`]).
#[derive(Debug)]
pub struct UnreadHead {
    /// The file.
    pub path: PathBuf,
    /// Why it did not read.
    pub error: WorkspaceError,
}

/// [`scan`], with each head that does not read (its file, or its `id:`
/// header) handed to `unread`, which refuses the scan or sets it aside.
fn scan_with(
    store: &dyn Backend,
    mut unread: impl FnMut(UnreadHead) -> Result<(), WorkspaceError>,
) -> Result<BTreeMap<DocumentId, PathBuf>, WorkspaceError> {
    check_format(store)?;
    let mut by_id: BTreeMap<DocumentId, PathBuf> = BTreeMap::new();
    for path in store.heads()? {
        let id = store.read_head(&path).and_then(|text| {
            header_document_id(&text).map_err(|error| WorkspaceError::Header {
                path: path.clone(),
                error: Box::new(error),
            })
        });
        let id = match id {
            Ok(id) => id,
            Err(error) => {
                unread(UnreadHead { path, error })?;
                continue;
            }
        };
        if let Some(first) = by_id.get(&id) {
            return Err(WorkspaceError::DuplicateId {
                id,
                first: first.clone(),
                second: path,
            });
        }
        by_id.insert(id, path);
    }
    Ok(by_id)
}

/// **Writes the store's format file where it has none** — the store's
/// first write, by whichever area makes it. The caller holds the
/// store's lock, so two first writers do not both write it.
fn write_format_if_absent(store: &dyn Backend) -> Result<(), WorkspaceError> {
    if store.format()?.is_none() {
        store.write_format(STORE_FORMAT.as_bytes())?;
    }
    Ok(())
}

/// Refuses a store this build does not read: a format file naming
/// another layout, or none where the store holds anything.
fn check_format(store: &dyn Backend) -> Result<(), WorkspaceError> {
    let refuse = |found| WorkspaceError::StoreFormat {
        path: store::format_path(store.root()),
        found,
    };
    match store.format()? {
        Some(bytes) if bytes == STORE_FORMAT.as_bytes() => Ok(()),
        Some(bytes) => Err(refuse(Some(
            String::from_utf8_lossy(&bytes)
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned(),
        ))),
        None if store.holds_any()? => Err(refuse(None)),
        None => Ok(()),
    }
}

impl Workspace {
    /// The store of directory `dir`: scans it for `*.pncad` files and
    /// builds the id → head map from their `id:` header lines (bodies
    /// stay unparsed until [`Self::resolve`]). Non-`.pncad` entries
    /// and subdirectories, the store's own among them, are not heads;
    /// everything CLAIMING to be a document must scan clean, so a
    /// `.pncad` file with an unreadable header refuses the whole open.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the failing path,
    /// [`WorkspaceError::StoreFormat`] for a store this build does not
    /// read, [`WorkspaceError::Header`] for an unreadable header,
    /// [`WorkspaceError::DuplicateId`] naming both claimants.
    pub fn open(dir: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        Self::over(Arc::new(DirBackend::new(dir.as_ref().to_path_buf())))
    }

    /// **The store of directory `dir`, read past its unreadable heads**:
    /// [`Self::open`]'s scan, except that a `.pncad` whose file or `id:`
    /// header does not read is set aside, its refusal answered beside
    /// the store, rather than refusing the whole folder. For a reader
    /// that lists or resolves what the folder holds: a write door still
    /// scans as [`Self::open`] does, since a head it cannot read may
    /// hold the id it writes.
    ///
    /// # Errors
    ///
    /// As [`Self::open`], less the per-file `Header` and `Io` refusals
    /// of a head, which are answered in the list ([`UnreadHead`]).
    pub fn open_reporting(
        dir: impl AsRef<Path>,
    ) -> Result<(Self, Vec<UnreadHead>), WorkspaceError> {
        let store: Arc<dyn Backend> = Arc::new(DirBackend::new(dir.as_ref().to_path_buf()));
        let mut set_aside = Vec::new();
        let by_id = scan_with(&*store, |unread| {
            set_aside.push(unread);
            Ok(())
        })?;
        Ok((Self { store, by_id }, set_aside))
    }

    /// An empty store held in memory, its files spelled as bare names.
    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            store: Arc::new(MemoryBackend::unrooted()),
            by_id: BTreeMap::new(),
        }
    }

    /// The store `store` holds, scanned as [`Self::open`] scans a
    /// directory.
    ///
    /// # Errors
    ///
    /// As [`Self::open`].
    pub fn over(store: Arc<dyn Backend>) -> Result<Self, WorkspaceError> {
        let by_id = scan(&*store)?;
        Ok(Self { store, by_id })
    }

    /// The folder the store is of.
    pub fn root(&self) -> &Path {
        self.store.root()
    }

    /// Where the store's files live.
    pub fn store(&self) -> &Arc<dyn Backend> {
        &self.store
    }

    /// The scanned id → head map (path-sorted scan, so iteration is
    /// deterministic). A write door scans again, so after one this is
    /// the folder as that door found it.
    pub fn documents(&self) -> &BTreeMap<DocumentId, PathBuf> {
        &self.by_id
    }

    /// Resolves a [`DocRef`]: the version it pins, from the versions
    /// area where the store marks the document as holding it, or from
    /// the head when the head is that version, loaded through the full
    /// door sequence.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::NotHeld`] for a version the store does not
    /// hold as that document's, carrying the head where there is one;
    /// [`WorkspaceError::UnknownId`] for an id with no head and no
    /// version held; [`WorkspaceError::VersionHash`] for a version file
    /// whose bytes are not the version it is named by, where the head
    /// is not that version either; [`WorkspaceError::Io`],
    /// [`WorkspaceError::Load`] (any [`PersistError`], the ambient-ε
    /// reconciliation refusal included) and [`WorkspaceError::Pin`]
    /// for the file read.
    pub fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, WorkspaceError> {
        match self.served(doc_ref, tol)? {
            Served::Kept(version) => {
                version
                    .load(doc_ref.id, tol)
                    .map_err(|error| WorkspaceError::Load {
                        path: Area::Versions.path(self.root(), doc_ref.pin),
                        error: Box::new(error),
                    })
            }
            Served::Head(doc) => Ok(*doc),
        }
    }

    /// What [`Self::resolve`] serves, unloaded where it is bytes.
    fn served(&self, doc_ref: &DocRef, tol: Tol) -> Result<Served, WorkspaceError> {
        let DocRef { id, pin } = *doc_ref;
        let marked = self.store.marked(id, pin)?;
        let mut bad = None;
        if marked {
            match self.kept(pin)? {
                Kept::Held(version) => return Ok(Served::Kept(version)),
                Kept::Bad(e) => bad = Some(e),
                Kept::Absent => {}
            }
        }
        let Some(path) = self.by_id.get(&id) else {
            return Err(bad.unwrap_or(if marked {
                WorkspaceError::NotHeld {
                    id,
                    wanted: pin,
                    head: None,
                }
            } else {
                WorkspaceError::UnknownId { id }
            }));
        };
        let (doc, head) = match self.load_head(path, tol) {
            Ok(head) => head,
            Err(e) => return Err(bad.unwrap_or(e)),
        };
        if head == pin {
            // A bad file under this version's name is repaired at the
            // next write that owes the version.
            return Ok(Served::Head(Box::new(doc)));
        }
        Err(bad.unwrap_or(WorkspaceError::NotHeld {
            id,
            wanted: pin,
            head: Some(HeadAt {
                path: path.clone(),
                pin: head,
            }),
        }))
    }

    /// **The head of `id`**: its file's document, with the pin it
    /// hashes to (the pin is of the canonical form of its state, never
    /// the file bytes).
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::UnknownId`], [`WorkspaceError::Io`],
    /// [`WorkspaceError::Load`], [`WorkspaceError::Pin`].
    pub fn head(
        &self,
        id: DocumentId,
        tol: Tol,
    ) -> Result<(ProfileDoc, ContentPin), WorkspaceError> {
        let path = self
            .by_id
            .get(&id)
            .ok_or(WorkspaceError::UnknownId { id })?;
        self.load_head(path, tol)
    }

    /// The head at `path`, loaded and pinned.
    fn load_head(&self, path: &Path, tol: Tol) -> Result<(ProfileDoc, ContentPin), WorkspaceError> {
        let text = self.store.read_head(path)?;
        Self::parse_head(path, &text, tol)
    }

    /// The head `text` read from `path`, loaded and pinned.
    fn parse_head(
        path: &Path,
        text: &str,
        tol: Tol,
    ) -> Result<(ProfileDoc, ContentPin), WorkspaceError> {
        let doc = load(text, tol).map_err(|error| WorkspaceError::Load {
            path: path.to_path_buf(),
            error: Box::new(error),
        })?;
        let pin = content_pin(&doc, tol).map_err(|error| WorkspaceError::Pin {
            path: path.to_path_buf(),
            error: Box::new(error),
        })?;
        Ok((doc, pin))
    }

    /// What the versions area has under version `pin`'s name: the one
    /// test of whether a file is that version is its bytes' hash.
    fn kept(&self, pin: ContentPin) -> Result<Kept, WorkspaceError> {
        let Some(bytes) = self.store.version(Area::Versions, pin)? else {
            return Ok(Kept::Absent);
        };
        let found = ContentPin::of_bytes(&bytes);
        if found != pin {
            return Ok(Kept::Bad(WorkspaceError::VersionHash {
                path: Area::Versions.path(self.root(), pin),
                found,
            }));
        }
        Ok(
            match with_files(
                &*self.store,
                || Area::Versions.path(self.root(), pin),
                bytes,
            )? {
                Ok(version) => Kept::Held(version),
                Err(error) => Kept::Bad(error),
            },
        )
    }

    /// Runs write door `door` holding the store's lock, over the folder
    /// read afresh: no other writer moves a head between the door's
    /// read and its write.
    fn locked<T>(
        &mut self,
        door: impl FnOnce(&mut Self) -> Result<T, WorkspaceError>,
    ) -> Result<T, WorkspaceError> {
        let store = Arc::clone(&self.store);
        let _lock = store.lock()?;
        self.by_id = scan(&*store)?;
        door(self)
    }

    /// Creates a head for `doc` at `{id}.pncad` (split's write side)
    /// and returns its path. The name is a function of the identity,
    /// so two split runs write byte-identical stores (D9). A new head
    /// replaces nothing: an id the store already holds refuses as the
    /// scan does, naming its file, and a file there that holds another
    /// document refuses as [`Self::save_at`] does.
    ///
    /// Everything `doc` pins must be held, by this store or by one of
    /// `from`: an assembly is created after its parts, or with the
    /// store that holds them named.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::DuplicateId`] (`second` names the path this
    /// create would have written),
    /// [`WorkspaceError::SaveWouldReplaceDocument`],
    /// [`WorkspaceError::Save`] for a document the shared validator
    /// refuses, [`WorkspaceError::NotHeld`] for a pinned version no
    /// store has under [`Missing::Refuse`], [`WorkspaceError::Io`].
    pub fn create(
        &mut self,
        doc: &ProfileDoc,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        self.locked(|ws| {
            let id = doc.id();
            let path = ws.root().join(format!("{id}.{DOC_EXTENSION}"));
            if let Some(first) = ws.by_id.get(&id) {
                return Err(WorkspaceError::DuplicateId {
                    id,
                    first: first.clone(),
                    second: path,
                });
            }
            ws.land(doc, path, Replaces::Overwrite, from, missing, tol)
        })
    }

    /// Rewrites the head of an EXISTING document with `doc`'s state
    /// (the remainder's write side). The id must already be in the
    /// store (this door never creates) and the head keeps its path, so
    /// references by id stay valid; the head it replaces stays held,
    /// so references by pin do too.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::UnknownId`] for an id the folder has no head
    /// of, [`WorkspaceError::HeadMoved`] for a head `replaces` does not
    /// name, [`WorkspaceError::WouldDropHead`] for a head that cannot
    /// be kept, then [`Self::create`]'s write refusals.
    pub fn resave(
        &mut self,
        doc: &ProfileDoc,
        replaces: Replaces,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        self.locked(|ws| {
            let id = doc.id();
            let Some(path) = ws.by_id.get(&id).cloned() else {
                return Err(WorkspaceError::UnknownId { id });
            };
            ws.land(doc, path, replaces, from, missing, tol)
        })
    }

    /// Saves `doc` at `target`, a head of this store — the ordinary
    /// "save at path", the FIRST of the two acts a save is (ASSEMBLY
    /// A4). The document's identity is kept: a save says which version
    /// of a part is on disk, never which part it is.
    ///
    /// The folder, read afresh, decides which act this is, before
    /// anything is written:
    ///
    /// - `target` is the head of a DIFFERENT document — refused
    ///   [`WorkspaceError::SaveWouldReplaceDocument`], because the
    ///   write would remove that document from the folder;
    /// - the id is claimed by a head at a DIFFERENT path — refused
    ///   [`WorkspaceError::SaveWouldDuplicateId`], naming both, because
    ///   two files claiming one identity make every later scan of this
    ///   store refuse for every document in it;
    /// - the id is claimed at `target` — a resave of the head
    ///   `replaces` names;
    /// - the id is unclaimed — a create at `target`, under the
    ///   caller's name rather than `{id}.pncad`; there is no head, so
    ///   only [`Replaces::Overwrite`] names it.
    ///
    /// `target` names a head of THIS store: a bare file name, or a
    /// path whose parent is [`Self::root`], with extension `pncad`.
    /// A different root is a different store, and saving into one is
    /// that store's door, with this one a [`VersionSource`].
    ///
    /// Nothing is written on any refusal.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::SaveTargetNotInStore`],
    /// [`WorkspaceError::SaveWouldReplaceDocument`],
    /// [`WorkspaceError::SaveWouldDuplicateId`],
    /// [`WorkspaceError::HeadMoved`], [`WorkspaceError::WouldDropHead`],
    /// then [`Self::create`]'s write refusals.
    pub fn save_at(
        &mut self,
        doc: &ProfileDoc,
        target: impl AsRef<Path>,
        replaces: Replaces,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        let path = self.store_path(target.as_ref())?;
        self.locked(|ws| ws.save_at_path(doc, path, replaces, from, missing, tol))
    }

    /// [`Self::save_at`] at the store's own spelling of the target,
    /// holding the lock.
    fn save_at_path(
        &mut self,
        doc: &ProfileDoc,
        path: PathBuf,
        replaces: Replaces,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        let id = doc.id();
        // Replacing another document is refused first: it is refused
        // whichever act this would have been, so a save that also
        // collides on its own id is offered the choice only when both
        // ways on would land.
        if let Some((&held, _)) = self
            .by_id
            .iter()
            .find(|&(&held, at)| held != id && at == &path)
        {
            return Err(WorkspaceError::SaveWouldReplaceDocument { id: held, path });
        }
        if let Some(existing) = self.by_id.get(&id)
            && existing != &path
        {
            return Err(WorkspaceError::SaveWouldDuplicateId {
                id,
                existing: existing.clone(),
                requested: path,
            });
        }
        self.land(doc, path, replaces, from, missing, tol)
    }

    /// Saves `doc` AS A NEW DOCUMENT: the same content under a fresh
    /// random identity, at `target` (a head of this store, as
    /// [`Self::save_at`] reads it). The SECOND of the two acts a save
    /// is (ASSEMBLY A4) — an explicit fork, answering the new identity
    /// and its file. A fresh identity has no head, so the fork
    /// replaces nothing.
    ///
    /// The original is untouched — its file, its id and its content
    /// all stay as they were — so every inbound `DocRef` pinning the
    /// old id still resolves to it.
    ///
    /// The fork's CONTENT PIN equals the original's: the pin's
    /// preimage is the canonical bytes, which leave the id out (A4 —
    /// the id answers which part, the pin which version), so the fork
    /// shares its original's version files, and the store marks the
    /// new id as holding them. The two heads differ, in the `id:`
    /// header line and the snapshot's own id.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::RandomnessUnavailable`] if the OS entropy
    /// source refuses the fresh id, then [`Self::save_at`]'s own arms
    /// ([`WorkspaceError::SaveWouldDuplicateId`] is reachable here only
    /// on a random collision).
    pub fn save_as_new_document(
        &mut self,
        doc: &ProfileDoc,
        target: impl AsRef<Path>,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<(DocumentId, PathBuf), WorkspaceError> {
        let id = random_document_id()?;
        let path = self.save_at(
            &doc.clone().under_identity(id),
            target,
            Replaces::Overwrite,
            from,
            missing,
            tol,
        )?;
        Ok((id, path))
    }

    /// **The one write every head-moving door ends in**, holding the
    /// store's lock. Reads the head at `path` from the folder and checks
    /// it is the one `replaces` names, gathers the versions owed —
    /// `doc`'s closure, then the replaced head's — and only then writes
    /// them, each after what it pins, then the head.
    fn land(
        &mut self,
        doc: &ProfileDoc,
        path: PathBuf,
        replaces: Replaces,
        from: &[&dyn VersionSource],
        missing: Missing,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        let id = doc.id();
        let replaced = self.replaced(id, &path, replaces, tol)?;
        let text = save(doc, tol).map_err(|error| WorkspaceError::Save {
            id,
            error: Box::new(error),
        })?;
        let mut closure = Closure::default();
        let owed = match missing {
            Missing::Refuse => Owed::All,
            Missing::Keep => Owed::Held,
        };
        self.owe(doc, owed, from, &mut closure, tol)?;
        self.owe_version(id, version_of(doc, tol)?, &mut closure)?;
        if let Some(old) = &replaced {
            self.owe(old, Owed::Held, &[], &mut closure, tol)?;
            self.owe_version(id, version_of(old, tol)?, &mut closure)?;
        }
        write_format_if_absent(&*self.store)?;
        let mut written = BTreeSet::new();
        for Owe { id, pin, version } in closure.owed {
            if let Some(version) = version
                && written.insert(pin)
            {
                write_version(&*self.store, Area::Versions, &version)?;
            }
            if !self.store.marked(id, pin)? {
                self.store.mark(id, pin)?;
            }
        }
        // A state is a version no head is: each written into the
        // versions area above, whole and flushed, leaves the history
        // area, and stays held.
        for &pin in &written {
            self.store.forget_state(pin)?;
        }
        self.store.write_head(&path, &text)?;
        self.by_id.insert(id, path.clone());
        Ok(path)
    }

    /// The head at `path` a write replaces, read from the folder:
    /// `None` where there is none, the head's document where it is the
    /// one `replaces` names, and a refusal otherwise. A head that does
    /// not read as a version cannot be kept, so it is not replaced.
    fn replaced(
        &self,
        id: DocumentId,
        path: &Path,
        replaces: Replaces,
        tol: Tol,
    ) -> Result<Option<ProfileDoc>, WorkspaceError> {
        let text = match self.store.read_head(path) {
            Ok(text) => text,
            Err(WorkspaceError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            }) => {
                return match replaces {
                    Replaces::Overwrite => Ok(None),
                    Replaces::Head(expected) => Err(WorkspaceError::HeadMoved {
                        id,
                        path: path.to_path_buf(),
                        expected,
                        found: None,
                    }),
                };
            }
            Err(e) => return Err(e),
        };
        let unkept = |error| WorkspaceError::WouldDropHead {
            path: path.to_path_buf(),
            error: Box::new(error),
        };
        let held = header_document_id(&text).map_err(|error| {
            unkept(WorkspaceError::Header {
                path: path.to_path_buf(),
                error: Box::new(error),
            })
        })?;
        if held != id {
            return Err(WorkspaceError::SaveWouldReplaceDocument {
                id: held,
                path: path.to_path_buf(),
            });
        }
        let (old, found) = Self::parse_head(path, &text, tol).map_err(unkept)?;
        if let Replaces::Head(expected) = replaces
            && found != expected
        {
            return Err(WorkspaceError::HeadMoved {
                id,
                path: path.to_path_buf(),
                expected,
                found: Some(found),
            });
        }
        Ok(Some(old))
    }

    /// Adds `version` of document `id` to `closure`: it whole where the
    /// versions area does not hold it (a bad file under its name is
    /// written over), and its mark.
    fn owe_version(
        &self,
        id: DocumentId,
        version: Version,
        closure: &mut Closure,
    ) -> Result<(), WorkspaceError> {
        let pin = version.pin();
        if !closure.seen.insert((id, pin)) {
            return Ok(());
        }
        let version = match self.kept(pin)? {
            Kept::Held(_) => None,
            Kept::Bad(_) | Kept::Absent => Some(version),
        };
        closure.owed.push(Owe { id, pin, version });
        Ok(())
    }

    /// Adds to `closure` every version `doc` pins, transitively, that
    /// the store does not hold as its document's: each from the
    /// versions area where the bytes are there under another document,
    /// from its document's head where the head is that version, or
    /// from the first of `from` that has bytes hashing to the pin,
    /// after the versions it pins in turn.
    ///
    /// A version the store holds as its document's is not walked: a
    /// door that wrote it under [`Owed::All`] wrote its closure, so it
    /// holds every version it pins, and a head kept when replaced
    /// ([`Owed::Held`]) holds what of its closure the store or a head
    /// held then, and a pin of it that nothing held resolves
    /// [`WorkspaceError::NotHeld`] when asked for.
    fn owe(
        &self,
        doc: &ProfileDoc,
        owed: Owed,
        from: &[&dyn VersionSource],
        closure: &mut Closure,
        tol: Tol,
    ) -> Result<(), WorkspaceError> {
        for node in doc.ids() {
            let Some(Node::InstantiatePart { doc_ref, .. }) = doc.node(node) else {
                continue;
            };
            let DocRef { id, pin } = *doc_ref;
            if !closure.seen.insert((id, pin)) {
                continue;
            }
            let kept = self.kept(pin)?;
            if matches!(kept, Kept::Held(_)) {
                if !self.store.marked(id, pin)? {
                    closure.owed.push(Owe {
                        id,
                        pin,
                        version: None,
                    });
                }
                continue;
            }
            let head = match closure.heads.get(&id) {
                Some(head) => head.clone(),
                None => {
                    let head = match self.by_id.get(&id) {
                        None => None,
                        Some(path) => {
                            let (doc, pin) = self.load_head(path, tol)?;
                            Some((path.clone(), pin, doc))
                        }
                    };
                    closure.heads.insert(id, head.clone());
                    head
                }
            };
            let mut found = match head {
                Some((_, at, part)) if at == pin => Some(part),
                _ => None,
            };
            for source in from {
                if found.is_some() {
                    break;
                }
                let Some(version) = source.version(doc_ref, tol)? else {
                    continue;
                };
                if version.pin() != pin {
                    continue;
                }
                found = Some(
                    version
                        .load(id, tol)
                        .map_err(|error| WorkspaceError::Load {
                            path: Area::Versions.path(self.root(), pin),
                            error: Box::new(error),
                        })?,
                );
            }
            let Some(part) = found else {
                if owed == Owed::Held {
                    continue;
                }
                return Err(match kept {
                    Kept::Bad(e) => e,
                    Kept::Held(_) | Kept::Absent => WorkspaceError::NotHeld {
                        id,
                        wanted: pin,
                        head: closure.heads[&id].as_ref().map(|(path, pin, _)| HeadAt {
                            path: path.clone(),
                            pin: *pin,
                        }),
                    },
                });
            };
            self.owe(&part, owed, from, closure, tol)?;
            closure.owed.push(Owe {
                id,
                pin,
                version: Some(version_of(&part, tol)?),
            });
        }
        Ok(())
    }

    /// The head `target` names, or a typed refusal.
    ///
    /// A store's heads are the `*.pncad` files directly in its root, so
    /// a target belongs to it iff it names such a file there — spelled
    /// bare, or with the root written out. The answer is always
    /// `root.join(file_name)`, so what the store records is the
    /// store's own spelling of the path whichever way the caller wrote
    /// it.
    fn store_path(&self, target: &Path) -> Result<PathBuf, WorkspaceError> {
        let refuse = || WorkspaceError::SaveTargetNotInStore {
            path: target.to_path_buf(),
        };
        let Some(name) = target.file_name() else {
            return Err(refuse());
        };
        if !target.extension().is_some_and(|ext| ext == DOC_EXTENSION) {
            return Err(refuse());
        }
        match target.parent() {
            // A bare file name: the store's root is implied.
            None => {}
            Some(parent) if parent.as_os_str().is_empty() || parent == self.root() => {}
            Some(_) => return Err(refuse()),
        }
        Ok(self.root().join(name))
    }
}

/// **When a resolver takes the store's scan**, which decides what a
/// part the scan did not see needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scan {
    /// Once, at [`Workspace::open`], and held: a file put in the
    /// directory afterwards is seen only by a store opened again. A
    /// [`Workspace`] resolving as itself, and Python's `resolver=`.
    AtOpen,
    /// Again at every resolution, so a file put in the directory is
    /// seen at the next one (the viewer's resolver).
    PerResolution,
}

impl WorkspaceError {
    /// A refused [`Workspace::resolve`] as the document seam's
    /// refusal: the store's sentence without its stage word, since the
    /// part's own sentence names the stage ("the reference did not
    /// resolve"), then the way through for a resolver that takes its
    /// scan as `scan` does. The refusal is of the part `part`'s file, so
    /// each node it names is mentioned in that document.
    pub fn resolve_failure(&self, scan: Scan, part: DocumentId) -> ResolveFailure {
        let held = HeldNodes::of_nodes(part, []);
        let mut message =
            editor_core::sentence!(LabelledBy(self, Labels::Stripped, Speaker::held(&held)));
        if let Some(ending) = resolve_recourse(self, scan) {
            let _ = say!(&mut message, ". ", ending);
        }
        ResolveFailure {
            fault: resolve_fault(self),
            message,
        }
    }
}

/// The document seam: a workspace
/// IS what an evaluation resolves references through, over the scan it
/// was opened with.
///
/// The verdict classification is this layer's because this layer is the
/// one that knows: only the store can tell "the version is not held" from
/// "the ε does not reconcile" from "no such document". Every other
/// refusal is `Unresolved` — honestly wide, since the kernel acts the
/// same on all of them, and what the author does about each is this
/// layer's to say (`resolve_recourse`).
impl PartResolver for Workspace {
    fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        Workspace::resolve(self, doc_ref, tol)
            .map_err(|e| e.resolve_failure(Scan::AtOpen, doc_ref.id))
    }
}

/// **What the author does about a refused resolution**, where the
/// store's sentence does not already say it and the kernel's class
/// does not either. Stated here rather than in [`WorkspaceError`]'s
/// sentence because another door raises the same arm with another way
/// through: an unknown id at [`Workspace::resave`] is a document to
/// create, not a file to put back.
///
/// Exhaustive, for [`resolve_fault`]'s reason.
fn resolve_recourse(e: &WorkspaceError, scan: Scan) -> Option<String> {
    let recourse = |action: &str| Some(Recourse(action).to_string());
    match e {
        WorkspaceError::UnknownId { .. } => match scan {
            Scan::AtOpen => {
                recourse("put the part's file in this store's directory, then open the store again")
            }
            Scan::PerResolution => recourse("put the part's file in this store's directory"),
        },
        // Removed after the scan saw it: the scan's path is where the
        // store looks, whichever scan.
        WorkspaceError::Io {
            kind: std::io::ErrorKind::NotFound,
            ..
        } => recourse("put the part's file back at that path"),
        WorkspaceError::Io { .. } => recourse("make the part's file readable by this process"),
        // Computing a pin over a document that has just loaded fails
        // only on a serializer defect.
        WorkspaceError::Pin { .. } => Some(geom_core::KERNEL_DEFECT_ENDING.to_owned()),
        // The part's sentence says `NOT_HELD_RECOURSE` after the
        // store's diagnosis, so a second statement here would say it
        // twice.
        WorkspaceError::NotHeld { .. } => None,
        // Their sentences end on their own recourse.
        WorkspaceError::VersionHash { .. } | WorkspaceError::StoreFormat { .. } => None,
        // The part's own sentence states the ε seam's recourse, which
        // is the same whatever the store; every other load refusal
        // forwards the load door's sentence and what that states.
        WorkspaceError::Load { .. } => None,
        // Raised by the scan and the write doors, never by a resolution
        // over a store already opened.
        WorkspaceError::DuplicateId { .. }
        | WorkspaceError::Header { .. }
        | WorkspaceError::Save { .. }
        | WorkspaceError::SaveWouldDuplicateId { .. }
        | WorkspaceError::SaveWouldReplaceDocument { .. }
        | WorkspaceError::SaveTargetNotInStore { .. }
        | WorkspaceError::RandomnessUnavailable { .. }
        | WorkspaceError::HeadMoved { .. }
        | WorkspaceError::WouldDropHead { .. }
        | WorkspaceError::Update { .. } => None,
    }
}

/// Which seam rule a store refusal broke.
///
/// Both this match and [`load_fault`] are EXHAUSTIVE, with no
/// wildcard arm. The kernel's fault vocabulary is deliberately coarse
/// — `Unresolved` is the honest answer wherever the recourse is the
/// same — but coarse has to be a decision taken per arm: a wildcard
/// would classify the next refusal silently, and the two arms that
/// are NOT `Unresolved` exist precisely because the kernel acts
/// differently on them.
fn resolve_fault(e: &WorkspaceError) -> ResolveFault {
    match e {
        WorkspaceError::NotHeld { .. } => ResolveFault::NotHeld,
        WorkspaceError::Load { error, .. } => load_fault(error),
        WorkspaceError::Io { .. }
        | WorkspaceError::DuplicateId { .. }
        | WorkspaceError::Header { .. }
        | WorkspaceError::UnknownId { .. }
        | WorkspaceError::Pin { .. }
        | WorkspaceError::Save { .. }
        | WorkspaceError::SaveWouldDuplicateId { .. }
        | WorkspaceError::SaveWouldReplaceDocument { .. }
        | WorkspaceError::SaveTargetNotInStore { .. }
        | WorkspaceError::RandomnessUnavailable { .. }
        | WorkspaceError::VersionHash { .. }
        | WorkspaceError::StoreFormat { .. }
        | WorkspaceError::HeadMoved { .. }
        | WorkspaceError::WouldDropHead { .. }
        | WorkspaceError::Update { .. } => ResolveFault::Unresolved,
    }
}

/// Which seam rule a LOAD refusal broke — the classification by
/// [`PersistError`] variant, matched on the type rather than read out
/// of a rendered message.
fn load_fault(error: &PersistError) -> ResolveFault {
    match error {
        // The ε seam, observed exactly where the load door already
        // refuses it: one process, one ε, so a document recording a
        // different one cannot be evaluated at all.
        PersistError::ToleranceConflict { .. } => ResolveFault::EpsilonSeam,
        PersistError::NonFinite { .. }
        | PersistError::Distribution { .. }
        | PersistError::DisplayUnit { .. }
        | PersistError::ProfileProgram { .. }
        | PersistError::Serialize { .. }
        | PersistError::HeaderId { .. }
        | PersistError::IdMismatch { .. }
        | PersistError::FileMissing { .. }
        | PersistError::FileMismatched { .. }
        | PersistError::FileUnnamed { .. }
        | PersistError::Parse { .. }
        | PersistError::Unreadable { .. }
        | PersistError::Dimension { .. }
        | PersistError::IndexBeforeBinders { .. }
        | PersistError::Snapshot(_)
        | PersistError::ToleranceInvalid { .. } => ResolveFault::Unresolved,
    }
}

/// "Update every reference to `id` in `doc` to the document's head" —
/// the workspace-layer convenience over the document layer's
/// [`crate::document::update_references`].
///
/// The ONE thing this adds is the pin: the elaboration is pure and
/// storeless by design, so somebody has to say which version "the new
/// one" is, and only the store knows. That answer is
/// [`Workspace::head`] — the canonical pin of the id's head, computed
/// through the same load door every resolve uses.
///
/// Returns the ordinary edit list, applied to nothing, one
/// independent edit per site, exactly as the storeless door's. The
/// document is READ here and never written — persisting the updated
/// assembly is [`Workspace::resave`]'s job, and keeping those separate
/// is what lets an author inspect (or lint) the result before it lands.
///
/// # Errors
///
/// The read side's own vocabulary for a store miss
/// ([`WorkspaceError::UnknownId`], [`WorkspaceError::Io`],
/// [`WorkspaceError::Load`], [`WorkspaceError::Pin`]), and
/// [`WorkspaceError::Update`] carrying the elaboration's typed refusal
/// — an id this document never references, or one every reference
/// already pins.
pub fn update_to_store(
    doc: &ProfileDoc,
    id: DocumentId,
    workspace: &Workspace,
    tol: Tol,
) -> Result<Vec<crate::document::DocEdit<crate::document::ProfileProgram>>, WorkspaceError> {
    let (_, new_pin) = workspace.head(id, tol)?;
    crate::document::update_references(doc, id, new_pin)
        .map_err(|error| WorkspaceError::Update { error })
}
