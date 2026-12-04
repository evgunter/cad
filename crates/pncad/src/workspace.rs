//! The workspace store: a directory of save files, read and written.
//!
//! A workspace is a directory of `*.pncad` save files. [`Workspace::open`]
//! scans it, reading each file's `id:` header line (never the body —
//! that is the header's whole purpose) into an id → path
//! map; a duplicate id is a typed refusal naming both paths, because
//! identity is the store's uniqueness invariant (construction does
//! not enforce it). [`Workspace::resolve`] takes a
//! [`DocRef`], loads the named document through the full v5 door
//! sequence ([`crate::document::load`]: validation and ambient-ε
//! reconciliation — exactly as at any other load), recomputes the
//! canonical content pin, and refuses a moved pin typed
//! ([`WorkspaceError::PinMismatch`]) — an assembly is a self-contained
//! reproducible value (Cargo.lock semantics), so
//! an out-of-date pin is surfaced, never silently retargeted.
//!
//! The write side is deliberately MINIMAL — the refactorings' two
//! doors and the two acts a SAVE is, and no general mutation API.
//! [`Workspace::create`] mints a new save file at `{id}.pncad` from a
//! `Doc` (the id is the caller's: [`DocumentId::derive`] for
//! deterministic callers, [`random_document_id`] for interactive
//! authoring); [`Workspace::resave`] rewrites an existing document's
//! file by id.
//!
//! **A save is two acts** (ASSEMBLY-DESIGN A4).
//! [`Workspace::save_at`] writes a document at a caller-named file in
//! the store and KEEPS its identity, so it refuses typed when the
//! store already holds that id under another name — the ordinary
//! "save a copy beside the original" would otherwise leave two files
//! claiming one identity, and then every scan of that store refuses
//! for every document in it.
//! It also refuses a target file that holds a DIFFERENT document,
//! which the write would otherwise delete from the store.
//! [`Workspace::save_as_new_document`] is the other act: the same
//! content under a FRESH id at a caller-named file, an explicit fork
//! that leaves every inbound `DocRef` pinning the old id resolving to
//! the original.
//! Every writer here writes the CURRENT state as a snapshot with an
//! empty log (history is not state; a refactoring's own record is its
//! returned edit lists).
//!
//! [`DocumentId::derive`]: crate::document::DocumentId::derive

use editor_core::say;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::document::{
    ContentPin, DocRef, DocumentId, HeldNodes, Labelled, LabelledBy, Labels, PartResolver,
    PersistError, ProfileDoc, Recourse, ResolveFailure, ResolveFault, Speaker, Staged, content_pin,
    header_document_id, load, save,
};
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

/// The recourse a [`WorkspaceError::SaveWouldReplaceDocument`] ends on,
/// after its `Recourse:` label.
pub const SAVE_WOULD_REPLACE_RECOURSE: &str =
    "save under another name, or remove that document from the store first";

/// The extension of a store's document files: a store is a flat
/// directory of `*.pncad` files.
pub const DOC_EXTENSION: &str = "pncad";

/// The recourse a [`WorkspaceError::PinMismatch`] ends on, after its
/// `Recourse:` label, naming the edit that legitimately moves a pin
/// ("accept updated version" is a recorded `DocEdit` —
/// `DocEdit::UpdateReference`; pins never move silently). Public so
/// callers can assert on it without restating prose.
pub const PIN_MISMATCH_RECOURSE: &str = "if the new version is intended, record the \"accept updated \
     version\" edit (DocEdit::UpdateReference, or workspace::update_to_store for every site at \
     once); references are never retargeted silently";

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
    /// The document loaded, but its recomputed content pin is not the
    /// pin the reference carries: the referenced document CHANGED
    /// Recourse: [`PIN_MISMATCH_RECOURSE`].
    PinMismatch {
        /// The reference's id.
        id: DocumentId,
        /// The file that resolved.
        path: PathBuf,
        /// The pin the reference expects.
        wanted: ContentPin,
        /// The pin the document actually hashes to.
        found: ContentPin,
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
            Self::PinMismatch {
                id,
                path,
                wanted,
                found,
            } => write!(
                f,
                "document {id} at `{}` hashes to {found}, not to the pinned {wanted}. {}",
                path.display(),
                Recourse(PIN_MISMATCH_RECOURSE)
            ),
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

/// An opened workspace: the scanned id → path map, plus the write
/// doors — [`Workspace::create`] and [`Workspace::resave`] for the
/// refactorings, and [`Workspace::save_at`] and
/// [`Workspace::save_as_new_document`] for the two acts a save is.
/// See the module docs.
#[derive(Debug, Clone)]
pub struct Workspace {
    /// The scanned directory.
    root: PathBuf,
    /// Document id → save file, from the scan.
    by_id: BTreeMap<DocumentId, PathBuf>,
}

impl Workspace {
    /// Scans `dir` for `*.pncad` files and builds the id → path map
    /// from their `id:` header lines (bodies stay unparsed until
    /// [`Self::resolve`]). Non-`.pncad` entries and subdirectories
    /// are ignored — they are not documents; everything CLAIMING to
    /// be a document must scan clean, so a `.pncad` file with an
    /// unreadable header refuses the whole open.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the failing path,
    /// [`WorkspaceError::Header`] for an unreadable header,
    /// [`WorkspaceError::DuplicateId`] naming both claimants.
    pub fn open(dir: impl AsRef<Path>) -> Result<Self, WorkspaceError> {
        let root = dir.as_ref().to_path_buf();
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |e: std::io::Error| WorkspaceError::Io {
                path,
                kind: e.kind(),
                message: e.to_string(),
            }
        };
        let mut paths: Vec<PathBuf> = Vec::new();
        for entry in std::fs::read_dir(&root).map_err(io(&root))? {
            let entry = entry.map_err(io(&root))?;
            let path = entry.path();
            if path.is_file() && path.extension().is_some_and(|ext| ext == DOC_EXTENSION) {
                paths.push(path);
            }
        }
        // Deterministic scan order (D9 posture: no readdir-order
        // dependence), and the order that makes DuplicateId's
        // first/second stable.
        paths.sort();
        let mut by_id: BTreeMap<DocumentId, PathBuf> = BTreeMap::new();
        for path in paths {
            let text = std::fs::read_to_string(&path).map_err(io(&path))?;
            let id = header_document_id(&text).map_err(|error| WorkspaceError::Header {
                path: path.clone(),
                error: Box::new(error),
            })?;
            if let Some(first) = by_id.get(&id) {
                return Err(WorkspaceError::DuplicateId {
                    id,
                    first: first.clone(),
                    second: path,
                });
            }
            by_id.insert(id, path);
        }
        Ok(Self { root, by_id })
    }

    /// The scanned directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The scanned id → path map (insertion is path-sorted, so
    /// iteration is deterministic).
    pub fn documents(&self) -> &BTreeMap<DocumentId, PathBuf> {
        &self.by_id
    }

    /// Resolves a [`DocRef`]: loads the id's file through the full
    /// door sequence (validation and ambient-ε reconciliation — exactly
    /// as any load), recomputes the canonical content pin, and hands
    /// back the document iff the pin matches.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::UnknownId`], [`WorkspaceError::Io`],
    /// [`WorkspaceError::Load`] (any [`PersistError`], the ambient-ε
    /// reconciliation refusal included), [`WorkspaceError::Pin`] if
    /// recomputing the pin itself refuses, and
    /// [`WorkspaceError::PinMismatch`] carrying both pins and the
    /// recourse ([`PIN_MISMATCH_RECOURSE`]).
    pub fn resolve(&self, doc_ref: &DocRef, tol: Tol) -> Result<ProfileDoc, WorkspaceError> {
        let (path, doc, found) = self.load_pinned(doc_ref.id, tol)?;
        if found != doc_ref.pin {
            return Err(WorkspaceError::PinMismatch {
                id: doc_ref.id,
                path: path.clone(),
                wanted: doc_ref.pin,
                found,
            });
        }
        Ok(doc)
    }

    /// The pin the store's CURRENT content for `id` hashes to — the
    /// version an update would move a reference onto.
    /// Distinct from [`Workspace::resolve`] by exactly one thing: no
    /// expected pin is supplied, so there is nothing to disagree with.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::UnknownId`], [`WorkspaceError::Io`],
    /// [`WorkspaceError::Load`], [`WorkspaceError::Pin`] — the read
    /// side's own vocabulary, unchanged.
    pub fn current_pin(&self, id: DocumentId, tol: Tol) -> Result<ContentPin, WorkspaceError> {
        self.head(id, tol).map(|(_, pin)| pin)
    }

    /// **The store's current content for `id`, with its pin**: what
    /// [`Workspace::current_pin`] reads, the document kept, for a
    /// caller that goes on to read the part's own references.
    ///
    /// # Errors
    ///
    /// As [`Workspace::current_pin`].
    pub fn head(
        &self,
        id: DocumentId,
        tol: Tol,
    ) -> Result<(ProfileDoc, ContentPin), WorkspaceError> {
        let (_, doc, pin) = self.load_pinned(id, tol)?;
        Ok((doc, pin))
    }

    /// The shared read: locate, load through the full door sequence,
    /// and pin the loaded document (the pin is of the canonical form of
    /// its state — never the file bytes).
    fn load_pinned(
        &self,
        id: DocumentId,
        tol: Tol,
    ) -> Result<(&PathBuf, ProfileDoc, ContentPin), WorkspaceError> {
        let path = self
            .by_id
            .get(&id)
            .ok_or(WorkspaceError::UnknownId { id })?;
        let text = std::fs::read_to_string(path).map_err(|e| WorkspaceError::Io {
            path: path.clone(),
            kind: e.kind(),
            message: e.to_string(),
        })?;
        let doc = load(&text, tol).map_err(|error| WorkspaceError::Load {
            path: path.clone(),
            error: Box::new(error),
        })?;
        let pin = content_pin(&doc, tol).map_err(|error| WorkspaceError::Pin {
            path: path.clone(),
            error: Box::new(error),
        })?;
        Ok((path, doc, pin))
    }

    /// Creates a new save file for `doc` in the workspace (split's
    /// write side) and returns its path. The file is named
    /// `{id}.pncad` — a pure function of the identity, so two split
    /// runs write byte-identical stores (D9). A duplicate id refuses
    /// exactly as the scan does, naming the file that already claims
    /// it; nothing is written on any refusal.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::DuplicateId`] (the store's uniqueness
    /// invariant — `second` names the path this create would have
    /// written), [`WorkspaceError::Save`] for a document the shared
    /// validator refuses, [`WorkspaceError::Io`] naming the file.
    pub fn create(&mut self, doc: &ProfileDoc, tol: Tol) -> Result<PathBuf, WorkspaceError> {
        let id = doc.id();
        let path = self.root.join(format!("{id}.{DOC_EXTENSION}"));
        if let Some(first) = self.by_id.get(&id) {
            return Err(WorkspaceError::DuplicateId {
                id,
                first: first.clone(),
                second: path,
            });
        }
        let text = save(doc, tol).map_err(|error| WorkspaceError::Save {
            id,
            error: Box::new(error),
        })?;
        std::fs::write(&path, text).map_err(|e| WorkspaceError::Io {
            path: path.clone(),
            kind: e.kind(),
            message: e.to_string(),
        })?;
        self.by_id.insert(id, path.clone());
        Ok(path)
    }

    /// Rewrites the save file of an EXISTING document with `doc`'s
    /// current state (the remainder's write side). The id
    /// must already be in the store — this door never creates — and
    /// the file keeps its scanned path, so references by id stay
    /// valid while the content (and therefore the pin) moves.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::UnknownId`] for an id the scan never saw,
    /// [`WorkspaceError::Save`], [`WorkspaceError::Io`].
    pub fn resave(&mut self, doc: &ProfileDoc, tol: Tol) -> Result<PathBuf, WorkspaceError> {
        let id = doc.id();
        let Some(path) = self.by_id.get(&id).cloned() else {
            return Err(WorkspaceError::UnknownId { id });
        };
        let text = save(doc, tol).map_err(|error| WorkspaceError::Save {
            id,
            error: Box::new(error),
        })?;
        std::fs::write(&path, text).map_err(|e| WorkspaceError::Io {
            path: path.clone(),
            kind: e.kind(),
            message: e.to_string(),
        })?;
        Ok(path)
    }

    /// Saves `doc` at `target`, a save file of this store — the
    /// ordinary "save at path", the FIRST of the two acts a save is
    /// (ASSEMBLY-DESIGN A4). The document's identity is kept: a save
    /// says which version of a part is on disk, never which part it
    /// is.
    ///
    /// The scan decides which act this is, before anything is
    /// written:
    ///
    /// - `target` is the file of a DIFFERENT document — refused
    ///   [`WorkspaceError::SaveWouldReplaceDocument`], because the
    ///   write would delete that document from the store;
    /// - the id is claimed by a file at a DIFFERENT path — refused
    ///   [`WorkspaceError::SaveWouldDuplicateId`], naming both, because
    ///   two files claiming one identity make every later scan of this
    ///   store refuse for every document in it;
    /// - the id is claimed at `target` — a resave: content moves,
    ///   identity does not, and references by pin go stale;
    /// - the id is unclaimed — a create at `target`, which the store
    ///   gains. Unlike [`Self::create`] the file name is the
    ///   caller's, not `{id}.pncad`.
    ///
    /// `target` names a file in THIS store: a bare file name, or a
    /// path whose parent is [`Self::root`], with extension `pncad`.
    /// A different root is a different store, and copying a document
    /// between stores is not this door.
    ///
    /// Nothing is written on any refusal.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::SaveTargetNotInStore`] for a target outside
    /// this store, [`WorkspaceError::SaveWouldDuplicateId`] for an id
    /// this store holds elsewhere,
    /// [`WorkspaceError::SaveWouldReplaceDocument`] for a target that
    /// holds another document, [`WorkspaceError::Save`] for a
    /// document the shared validator refuses, and
    /// [`WorkspaceError::Io`] naming the file.
    pub fn save_at(
        &mut self,
        doc: &ProfileDoc,
        target: impl AsRef<Path>,
        tol: Tol,
    ) -> Result<PathBuf, WorkspaceError> {
        let path = self.store_path(target.as_ref())?;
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
        let text = save(doc, tol).map_err(|error| WorkspaceError::Save {
            id,
            error: Box::new(error),
        })?;
        std::fs::write(&path, text).map_err(|e| WorkspaceError::Io {
            path: path.clone(),
            kind: e.kind(),
            message: e.to_string(),
        })?;
        self.by_id.insert(id, path.clone());
        Ok(path)
    }

    /// Saves `doc` AS A NEW DOCUMENT: the same content under a fresh
    /// random identity, at `target` (a file of this store, as
    /// [`Self::save_at`] reads it). The SECOND of the two
    /// acts a save is (ASSEMBLY-DESIGN A4) — an explicit fork,
    /// answering the new identity and its file.
    ///
    /// The original is untouched — its file, its id and its content
    /// all stay as they were — so every inbound `DocRef` pinning the
    /// old id still resolves to it. That is what a fork means, and it
    /// is why this act is spelled apart from [`Self::save_at`] rather
    /// than being what a save at a second path silently does.
    ///
    /// The fork's CONTENT PIN equals the original's: the pin's
    /// preimage is the canonical bytes, which are the document's
    /// serde form with the `id` key removed (A4 — the id answers
    /// which part, the pin which version), so the same content under
    /// a fresh identity is detectably the same content. The two save
    /// FILES differ, in the `id:` header line and the snapshot's own
    /// id.
    ///
    /// Writes through [`Self::save_at`], so the fork runs the same
    /// target rules and shared validator every other write runs, and
    /// nothing is written on any refusal.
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
        tol: Tol,
    ) -> Result<(DocumentId, PathBuf), WorkspaceError> {
        let id = random_document_id()?;
        let path = self.save_at(&doc.clone().under_identity(id), target, tol)?;
        Ok((id, path))
    }

    /// The store file `target` names, or a typed refusal.
    ///
    /// A store is a FLAT directory of `*.pncad` files, so a target
    /// belongs to it iff it names such a file directly in the root —
    /// spelled bare, or with the root written out. The answer is
    /// always `root.join(file_name)`, so what the store records is
    /// the store's own spelling of the path whichever way the caller
    /// wrote it.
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
            Some(parent) if parent.as_os_str().is_empty() || parent == self.root => {}
            Some(_) => return Err(refuse()),
        }
        Ok(self.root.join(name))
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
/// one that knows: only the store can tell "the pin does not hold" from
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
        // Its sentence ends on its own recourse. `PIN_MISMATCH_RECOURSE`
        // is stated once at every door: the Python author suite and the
        // demo's update walk pin that count at one.
        WorkspaceError::PinMismatch { .. } => None,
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
        WorkspaceError::PinMismatch { .. } => ResolveFault::PinMismatch,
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
        | PersistError::Parse { .. }
        | PersistError::Unreadable { .. }
        | PersistError::Dimension { .. }
        | PersistError::IndexBeforeBinders { .. }
        | PersistError::Snapshot(_)
        | PersistError::ToleranceInvalid { .. } => ResolveFault::Unresolved,
    }
}

/// "Update every reference to `id` in `doc` to whatever the store
/// currently holds" — the workspace-layer convenience over the
/// document layer's [`crate::document::update_references`].
///
/// The ONE thing this adds is the pin: the elaboration is pure and
/// storeless by design, so somebody has to say which version "the new
/// one" is, and only the store knows. That answer is
/// [`Workspace::current_pin`] — the canonical pin of the id's current
/// file, computed through the same load door every resolve
/// uses, so "the version on disk" means exactly what it means
/// everywhere else.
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
    let new_pin = workspace.current_pin(id, tol)?;
    crate::document::update_references(doc, id, new_pin)
        .map_err(|error| WorkspaceError::Update { error })
}
