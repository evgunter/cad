//! **The part catalogue**: which documents the open document's own
//! directory offers as instances, and the chooser state the `Add
//! part…` door holds while a user reads them.
//!
//! # The directory rule, consumed rather than restated
//!
//! A reference resolves against the directory of the file the session
//! opened ([`crate::docio::DirResolver`]), so that same directory is
//! the only place an instance can be picked FROM: a catalogue built
//! anywhere else would offer parts the authored reference could not
//! resolve. The listing is therefore [`pncad::workspace::Workspace`]'s
//! own scan of that one directory, taken through the resolver that
//! owns it ([`DirResolver::workspace`]) — and a session with no
//! backing file has no catalogue at all, which is the same fact the
//! resolver states about resolution.
//!
//! # One read of the folder, held by the session
//!
//! Reading a folder costs a scan of every `.pncad` header, and a head
//! costs a full load of its file, so the session reads its folder ONCE
//! at a time and holds the answer as a value ([`StoreRead`]). Every
//! question the session asks the folder between two reads is answered
//! by that one value: the chooser lists from it ([`PartCensus`]), a
//! reference's standing is read off it ([`StoreRead::standing`]), a new
//! instance pins the head it holds, and an accept moves onto that head.
//!
//! The read is taken:
//!
//! - at New, as the read of no folder ([`StoreRead::unbacked`]);
//! - at open, and after each of the session's own saves (Save, Save as
//!   a new document);
//! - when the Add part chooser opens and at its Rescan
//!   (`SessionOp::ReadFolder`), and at `SessionOp::Reevaluate`;
//! - by the two doors that act on what the folder answers, before they
//!   act: adding an instance pins the head of the read it takes, and an
//!   accept moves onto it ([`StoreRead::pin_of`]);
//! - at a landing that contradicts it.
//!
//! The last is there because one more reader sits outside the read: the
//! evaluation resolves a reference against the folder as it is when it
//! runs, which for a reference the memo cannot serve is later than the
//! read. So a landing whose instance fails in a way the read
//! contradicts ([`StoreRead::contradicted_by`]), that references a part
//! the read never looked at, or that draws an instance while the read's
//! scan refused, is evidence the read is stale, and the session takes
//! it again then.
//!
//! Module kind: **vocabulary** (`crates/viewer/README.md`, Module
//! boundaries). It names no driver type and no `app`-only crate: what
//! the chooser needs from a session arrives as [`PartCensus`], which
//! the session mints.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pncad::document::{ContentPin, DocRef, DocumentId, Node, ProfileDoc, ResolveFault};
use pncad::geom_core::Tol;
use pncad::workspace::WorkspaceError;

use crate::docio::DirResolver;
use crate::frame::Tone;
use crate::platform::Folders;
use crate::session::Refusal;

/// One document the catalogue offers, as the chooser shows it: which
/// part it is, which file it lives in, and whether it is the open
/// document itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartEntry {
    /// The document's stable identity — what the authored reference
    /// carries (A4's "which part"; the version is minted at commit).
    pub id: DocumentId,
    /// The file the scan found it in, inside the catalogue's
    /// directory.
    pub path: PathBuf,
    /// Set for the entry that IS the document being edited.
    ///
    /// Kept in the listing rather than filtered out of it, because a
    /// door that cannot open should say so rather than vanish: a user
    /// looking for their own document's name finds it, disabled, with
    /// the reason — where a silently shorter list reads as a missing
    /// file. The op refuses this entry typed
    /// ([`Refusal::SelfInstance`]).
    pub open_document: bool,
}

impl PartEntry {
    /// Why this entry cannot be picked, or `None` when it can — the
    /// SAME refusal the op answers a click on it with, so the disabled
    /// reason and the refused action cannot say different things. The
    /// chrome renders this rather than minting a refusal of its own.
    pub fn refusal(&self) -> Option<Refusal> {
        self.open_document
            .then_some(Refusal::SelfInstance { id: self.id })
    }

    /// The file's own name, as the chooser labels it — the whole path
    /// when the path names no file (which the scan cannot produce, and
    /// which is shown rather than hidden if it ever does).
    pub fn file_name(&self) -> String {
        file_name(&self.path)
    }
}

/// A path's file name, as the chrome names a document — the whole path
/// when it names no file.
fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// The documents one scan of the session's store offers as parts, with
/// the open document's own entry marked.
///
/// **Ordered by FILE NAME**, with the id as the tie-break. The scan
/// answers a `BTreeMap<DocumentId, _>`, so its own iteration order is
/// by identity — and an id is a 32-digit hash, which sorts a chooser
/// into an order no reader can predict or scan. The name is what a
/// person picks by, so it is what the listing is sorted on; the id
/// tie-break keeps two same-named files (different directories cannot
/// arise here, but a rename race can) in a deterministic order.
fn catalogue(documents: &BTreeMap<DocumentId, PathBuf>, open: DocumentId) -> Vec<PartEntry> {
    let mut entries: Vec<PartEntry> = documents
        .iter()
        .map(|(&id, path)| PartEntry {
            id,
            path: path.clone(),
            // The rule's one home, so the entry the chooser disables
            // and the id the op refuses are decided by one predicate.
            open_document: Refusal::self_instance(open, id).is_some(),
        })
        .collect();
    entries.sort_by(|a, b| a.file_name().cmp(&b.file_name()).then(a.id.cmp(&b.id)));
    entries
}

/// **A reference's standing**, read off the session's [`StoreRead`]:
/// whether the version it pins is the head its part's file held when
/// the folder was last read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The reference pins the head.
    Current,
    /// The part's file held another version than the one pinned: the
    /// reference is offered the accept of it.
    Behind,
}

impl Standing {
    /// **What an instance row says of its standing**: that its part's
    /// file holds another version, where it is behind, and nothing where
    /// it is current.
    #[must_use]
    pub fn badge(self) -> Option<&'static str> {
        match self {
            Self::Current => None,
            Self::Behind => Some(Self::ANOTHER_VERSION),
        }
    }

    /// The badge of a reference that is behind.
    pub const ANOTHER_VERSION: &str = "its file holds another version";
}

/// **One read of the session's folder** ([the module docs](self) say
/// when it is taken): the documents it holds, and the head pin of each
/// document the open document references, through nested assemblies.
///
/// A head is read only for a referenced id, since reading one loads
/// the whole file. A referenced part whose file is missing or refuses
/// to load has no head here, and the read keeps the store's refusal in
/// its place, for a door that asks ([`Self::pin_of`]); the evaluation
/// that resolves it says why on its instance's row.
#[derive(Debug)]
pub struct StoreRead {
    dir: Option<PathBuf>,
    read: Result<Folder, Unread>,
    /// The file names the scan found ([`PartFiles`]), read off it once.
    files: PartFiles,
}

/// Why a read holds no folder: there is none to read, or its scan
/// refused. Kept so every question asked of the read answers that
/// refusal again, in the store's own words ([`Unread::refusal`]).
#[derive(Debug)]
enum Unread {
    /// A session with no backing file, and the folders it could have
    /// one in.
    NoFolder(Folders),
    /// The scan's own refusal.
    Refused(Arc<WorkspaceError>),
}

impl Unread {
    /// The refusal this stands for, as a door or the chooser says it.
    fn refusal(&self) -> Refusal {
        match self {
            Self::NoFolder(folders) => Refusal::NoDocumentDirectory(*folders),
            Self::Refused(error) => Refusal::Workspace(Arc::clone(error)),
        }
    }
}

/// What a clean scan of the folder answered.
#[derive(Debug)]
struct Folder {
    /// The document the read was taken for, which is never its own part.
    open: DocumentId,
    /// Every document in the folder, by id.
    documents: BTreeMap<DocumentId, PathBuf>,
    /// Each referenced document the read looked at: its head pin, or
    /// the store's refusal where its file is missing or did not load.
    heads: BTreeMap<DocumentId, Result<ContentPin, Arc<WorkspaceError>>>,
}

impl StoreRead {
    /// The read of a session with no backing file: no folder to read,
    /// which every question to it refuses ([`Refusal::NoDocumentDirectory`]).
    #[must_use]
    pub fn unbacked(folders: Folders) -> Self {
        Self::of(None, Err(Unread::NoFolder(folders)))
    }

    /// The read of `dir` that answered `read`, with its file names.
    fn of(dir: Option<PathBuf>, read: Result<Folder, Unread>) -> Self {
        let files = PartFiles::of(&read);
        Self { dir, read, files }
    }

    /// **Read `resolver`'s folder for `doc`**, and for the part `also`
    /// where one is about to be referenced: the scan, then the head of
    /// each part `doc` references and, through each head, of each part
    /// that one references in turn. With no resolver, the
    /// [`Self::unbacked`] read of a session with `folders`.
    #[must_use]
    pub fn taken(
        resolver: Option<&DirResolver>,
        folders: Folders,
        doc: &ProfileDoc,
        also: Option<DocumentId>,
        tol: Tol,
    ) -> Self {
        let Some(resolver) = resolver else {
            return Self::unbacked(folders);
        };
        let read = resolver
            .workspace()
            .map_err(|error| Unread::Refused(Arc::new(error)))
            .map(|workspace| {
                let mut heads = BTreeMap::new();
                // The open document is never its own part, so it is never
                // loaded as one, even where a part refers back to it.
                let mut seen = BTreeSet::from([doc.id()]);
                let mut owed = referenced(doc);
                owed.extend(also);
                while let Some(id) = owed.pop() {
                    if !seen.insert(id) {
                        continue;
                    }
                    let head = workspace
                        .head(id, tol)
                        .map_err(Arc::new)
                        .map(|(part, pin)| {
                            owed.extend(referenced(&part));
                            pin
                        });
                    heads.insert(id, head);
                }
                Folder {
                    open: doc.id(),
                    documents: workspace.documents().clone(),
                    heads,
                }
            });
        Self::of(Some(resolver.dir().to_path_buf()), read)
    }

    /// The folder that was read; `None` for a session with no file.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// **The head this read holds for `id`**: `None` where it holds
    /// none — a folder that did not scan, a part that did not load, or
    /// one the read never looked at.
    #[must_use]
    pub fn head(&self, id: DocumentId) -> Option<ContentPin> {
        self.read
            .as_ref()
            .ok()?
            .heads
            .get(&id)?
            .as_ref()
            .ok()
            .copied()
    }

    /// **The read's answer for the part `id`, as a door acts on it**:
    /// its head, or the refusal that stands where the read holds none
    /// (no folder, the scan's refusal, the part's own). A door asks this
    /// of a read taken for `id`, which leaves unread only the open
    /// document itself, refused as such.
    ///
    /// # Errors
    ///
    /// The refusal the read holds for `id`.
    ///
    /// # Panics
    ///
    /// If the read was not taken for `id`: a door that asks of a part
    /// its read never looked at has skipped the read it acts on.
    pub fn pin_of(&self, id: DocumentId) -> Result<ContentPin, Refusal> {
        let folder = self.read.as_ref().map_err(Unread::refusal)?;
        match folder.heads.get(&id) {
            Some(Ok(pin)) => Ok(*pin),
            Some(Err(error)) => Err(Refusal::Workspace(Arc::clone(error))),
            None => match Refusal::self_instance(folder.open, id) {
                Some(refusal) => Err(refusal),
                None => unreachable!("a door takes its read for the part it asks of: {id:?}"),
            },
        }
    }

    /// **The file names this read's scan found** ([`PartFiles`]).
    #[must_use]
    pub fn files(&self) -> &PartFiles {
        &self.files
    }

    /// **Whether this read's scan of a folder refused**, which a
    /// session with no folder's read did not.
    #[must_use]
    pub fn refused(&self) -> bool {
        matches!(self.read, Err(Unread::Refused(_)))
    }

    /// **`doc_ref`'s standing**: `None` where the read holds no head
    /// for its part ([`Self::head`]).
    #[must_use]
    pub fn standing(&self, doc_ref: &DocRef) -> Option<Standing> {
        let head = self.head(doc_ref.id)?;
        Some(if head == doc_ref.pin {
            Standing::Current
        } else {
            Standing::Behind
        })
    }

    /// **Whether the read looked at `id`**: false only for a part a
    /// clean scan holds no answer for, which a reference made since the
    /// read is. A read whose scan refused, or of no folder, has nothing
    /// more to look at.
    #[must_use]
    pub fn looked_at(&self, id: DocumentId) -> bool {
        match &self.read {
            Ok(folder) => folder.heads.contains_key(&id),
            Err(_) => true,
        }
    }

    /// **Whether an instance of `doc_ref` failing to resolve with
    /// `fault` contradicts this read**, which is then stale: a pin that
    /// does not hold where the read calls the reference current or
    /// holds no head for it, and a part that cannot be read where the
    /// read holds its head. A tolerance seam says nothing of versions.
    #[must_use]
    pub fn contradicted_by(&self, doc_ref: &DocRef, fault: &ResolveFault) -> bool {
        if self.read.is_err() {
            return false;
        }
        match fault {
            ResolveFault::NotHeld => self.standing(doc_ref) != Some(Standing::Behind),
            ResolveFault::Unresolved => self.head(doc_ref.id).is_some(),
            ResolveFault::EpsilonSeam => false,
        }
    }

    /// **The parts this read offers to `open`**, or why it offers none
    /// ([`catalogue`]): the scan's refusal is the read's whole answer,
    /// so a folder that is not a healthy store lists nothing at all.
    pub fn catalogue(&self, open: DocumentId) -> Result<Vec<PartEntry>, Refusal> {
        self.read
            .as_ref()
            .map(|folder| catalogue(&folder.documents, open))
            .map_err(Unread::refusal)
    }

    /// **A line's summary of this read**: the folder and how many
    /// documents and heads it holds, or its refusal.
    #[must_use]
    pub fn summary(&self) -> String {
        let dir = self
            .dir
            .as_deref()
            .map_or_else(|| "no folder".to_owned(), |dir| dir.display().to_string());
        match &self.read {
            Ok(folder) => format!(
                "{dir}: {} documents, {} of {} referenced heads read",
                folder.documents.len(),
                folder.heads.values().filter(|head| head.is_ok()).count(),
                folder.heads.len()
            ),
            Err(unread) => format!("{dir}: refused: {}", unread.refusal()),
        }
    }
}

#[cfg(test)]
impl StoreRead {
    /// A read of `dir` whose scan answered `documents`, with no heads:
    /// a listing to draw, without a folder on disk.
    pub(crate) fn scanned(
        dir: Option<PathBuf>,
        documents: Option<BTreeMap<DocumentId, PathBuf>>,
    ) -> Self {
        let read = documents
            .map(|documents| Folder {
                open: DocumentId::derive("parts-scanned-open"),
                documents,
                heads: BTreeMap::new(),
            })
            .ok_or(Unread::NoFolder(Folders::OnDisk));
        Self::of(dir, read)
    }
}

/// The ids of the parts `doc` instantiates, once each.
fn referenced(doc: &ProfileDoc) -> Vec<DocumentId> {
    let ids: BTreeSet<DocumentId> = doc
        .ids()
        .iter()
        .filter_map(|&node| match doc.node(node) {
            Some(Node::InstantiatePart { doc_ref, .. }) => Some(doc_ref.id),
            _ => None,
        })
        .collect();
    ids.into_iter().collect()
}

/// **The `Add part…` listing of one read**, for one open document: the
/// session's [`StoreRead`] and the document it is offered to, as the
/// session hands it out ([`crate::session::DocSession::part_census`]).
/// The listing itself is the read's answer, asked of it when drawn
/// ([`PartChooser::offered`]), so it is held nowhere twice.
///
/// The session mints it so that this module names no driver;
/// `crates/viewer/README.md`'s *What a vocabulary reads, it is handed*
/// carries the argument for hoisting rather than widening the rule.
#[derive(Debug)]
pub struct PartCensus {
    read: Arc<StoreRead>,
    open: DocumentId,
}

impl PartCensus {
    /// The listing `read` offers the document `open`.
    #[must_use]
    pub fn of(read: Arc<StoreRead>, open: DocumentId) -> Self {
        Self { read, open }
    }

    /// Whether this is the listing of `read` for `open`: the same read,
    /// held, not an equal one.
    fn is_of(&self, read: &Arc<StoreRead>, open: DocumentId) -> bool {
        Arc::ptr_eq(&self.read, read) && self.open == open
    }
}

/// The `Add part…` chooser's held state: the listing it draws, of
/// the session's read of its folder.
///
/// Layer-3 state and nothing else — it never enters the document,
/// never enters the history, and dies with the chooser (G1's
/// transient-state rule, the placement editor's posture one size down).
#[derive(Debug)]
pub struct PartChooser {
    /// The listing this chooser draws.
    census: PartCensus,
}

impl PartChooser {
    /// Open a chooser over a census the session has already taken.
    #[must_use]
    pub fn opened(census: PartCensus) -> Self {
        Self { census }
    }

    /// **Follow the session's read**: take the listing again when the
    /// session holds another read, or another document, than the one
    /// it was taken for.
    pub fn follow(&mut self, read: &Arc<StoreRead>, open: DocumentId) {
        if !self.census.is_of(read, open) {
            self.census = PartCensus::of(Arc::clone(read), open);
        }
    }

    /// The directory the entries came from, for the chooser's header.
    /// `None` for a session with no backing file — the case
    /// [`Self::offered`] refuses.
    pub fn dir(&self) -> Option<&Path> {
        self.census.read.dir()
    }

    /// The read's answer: the parts on offer, or the refusal to show
    /// instead of a list ([`StoreRead::catalogue`]).
    pub fn offered(&self) -> Result<Vec<PartEntry>, Refusal> {
        self.census.read.catalogue(self.census.open)
    }

    /// **How loud the chooser's answer is drawn** — read off the scan,
    /// so the arms of [`Self::offered`] are not each given a voice at
    /// the call site.
    ///
    /// A listing with entries in it is [`Tone::Advisory`]: a report of
    /// what is on offer. Every other answer is [`Tone::Actionable`],
    /// because the chooser offers nothing until the reader acts:
    ///
    /// - a refusal — no file to list beside (save the document), or
    ///   the directory's own fault (repair it) — and then a re-read;
    /// - an EMPTY listing, which is worse news than it looks. A saved
    ///   session's own file is in its own directory, so a clean scan
    ///   that finds nothing means that file has gone from under the
    ///   session, and the instances already placed will stop
    ///   resolving.
    #[must_use]
    pub fn tone(&self) -> Tone {
        match self.offered() {
            Ok(entries) if !entries.is_empty() => Tone::Advisory,
            Ok(_) | Err(_) => Tone::Actionable,
        }
    }
}

/// **Which file each document in the session's directory is**, by file
/// name: how a node's row names a part, where the document layer
/// can only name it by its id.
///
/// Read off the scan of each [`StoreRead`] once ([`StoreRead::files`]),
/// and named from the session's current read wherever a part is named,
/// so a node's row names a part from the same read its standing comes from:
/// a file renamed or removed on disk is named as it was until the folder
/// is read again.
///
/// It says which of three things it knows, and a surface names a part
/// by that, never by its id ([`PartFiles::name`]): no scan yet, a scan
/// that refused, or a scan that found no file for this id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PartFiles {
    /// No scan has been taken: the session has landed no run of a
    /// document that instantiates a part.
    #[default]
    Unscanned,
    /// The directory could not be scanned. The refusal is not lost: the
    /// same scan refuses every resolution through that directory, typed,
    /// on the instance rows it reaches.
    Refused,
    /// One scan's file names, by document id. A session with no
    /// directory has scanned nothing, so it names no file.
    Scanned(BTreeMap<DocumentId, String>),
}

impl PartFiles {
    /// What a surface names a part before any scan.
    pub const UNSCANNED: &str = "part files not read yet";
    /// What a surface names a part when the scan refused.
    pub const REFUSED: &str = "part files unreadable";
    /// What a surface names a part the scan found no file for.
    pub const NO_FILE: &str = "no file for this part";

    /// The file names a read's scan found: none for a session with no
    /// folder, which has scanned nothing, and [`Self::Refused`] where
    /// the scan refused.
    fn of(read: &Result<Folder, Unread>) -> Self {
        match read {
            Err(Unread::NoFolder(_)) => Self::Scanned(BTreeMap::new()),
            Ok(folder) => Self::Scanned(
                folder
                    .documents
                    .iter()
                    .map(|(&id, path)| (id, file_name(path)))
                    .collect(),
            ),
            Err(Unread::Refused(_)) => Self::Refused,
        }
    }

    /// The file `id` lives in, by name, or which of the three things
    /// this value knows instead.
    #[must_use]
    pub fn name(&self, id: DocumentId) -> &str {
        match self {
            Self::Unscanned => Self::UNSCANNED,
            Self::Refused => Self::REFUSED,
            Self::Scanned(files) => files.get(&id).map_or(Self::NO_FILE, String::as_str),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PartFiles, StoreRead};
    use crate::docio::DirResolver;
    use crate::platform::Folders;
    use pncad::document::{Doc, DocumentId};
    use pncad::geom_core::Tol;

    /// **What a part is named by says which of three things is known**:
    /// no scan yet, a scan that refused, or a scan with no file for the
    /// id — never one of them in the words of another.
    #[test]
    fn a_part_with_no_name_says_why() {
        let id = DocumentId::derive("parts-three-states");
        let missing = std::env::temp_dir().join("parts-three-states-no-such-directory");
        assert!(!missing.exists(), "the fixture path names no directory");
        let tol = Tol::witness();
        let doc = Doc::empty_derived("parts-three-states-open", tol);
        let read = StoreRead::taken(
            Some(&DirResolver::new(missing)),
            Folders::OnDisk,
            &doc,
            None,
            tol,
        );
        let refused = read.files().clone();
        assert_eq!(
            refused,
            PartFiles::Refused,
            "a directory that cannot be read"
        );
        let none = StoreRead::unbacked(Folders::OnDisk).files().clone();
        let named = [
            PartFiles::Unscanned.name(id),
            refused.name(id),
            none.name(id),
        ];
        assert_eq!(
            named,
            [PartFiles::UNSCANNED, PartFiles::REFUSED, PartFiles::NO_FILE],
            "each state names the part in its own words"
        );
    }
}
