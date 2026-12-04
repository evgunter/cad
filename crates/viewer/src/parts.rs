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
//! at a time and holds the answer as a value ([`StoreRead`]): at open,
//! after its own saves, and at `SessionOp::Reevaluate`, which is the
//! door a folder that changed under the session is re-read through.
//! Everything that asks the folder a question between those moments
//! reads that one value: the chooser lists from it ([`PartCensus`]),
//! and a reference's standing is read off it ([`StoreRead::standing`]),
//! which is what the accept of a newer version is offered from.
//!
//! What a stale entry does when picked follows from the pin being
//! minted at the COMMIT, from the store's current content, never from
//! anything this value remembers: an entry whose file is gone refuses
//! (the store has no such id), and an entry whose file merely CHANGED
//! succeeds — against the new content, which is the version the author
//! is looking at and the one A4 says a fresh reference should carry.
//!
//! Module kind: **vocabulary** (`crates/viewer/README.md`, Module
//! boundaries). It names no driver type and no `app`-only crate: what
//! the chooser needs from a session arrives as [`PartCensus`], which
//! the session mints.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pncad::document::{ContentPin, DocRef, DocumentId, Node, ProfileDoc};
use pncad::geom_core::Tol;
use pncad::workspace::Workspace;

use crate::docio::DirResolver;
use crate::frame::Tone;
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
/// whether the version it pins is its part's head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The reference pins the head.
    Current,
    /// The part's file holds another version than the one pinned: the
    /// reference is offered the accept of it.
    Behind,
}

impl Standing {
    /// **What an instance row says of its standing**: that its part
    /// has a newer version, where it is behind, and nothing where it
    /// is current.
    #[must_use]
    pub fn badge(self) -> Option<&'static str> {
        match self {
            Self::Current => None,
            Self::Behind => Some(Self::NEWER_VERSION),
        }
    }

    /// The badge of a reference that is behind.
    pub const NEWER_VERSION: &str = "newer version saved";
}

/// **One read of the session's folder** ([the module docs](self) say
/// when it is taken): the documents it holds, and the head pin of each
/// document the open document references, through nested assemblies.
///
/// A head is read only for a referenced id, since reading one loads
/// the whole file. A referenced part whose file is missing or refuses
/// to load has no head here: the evaluation that resolves it says why,
/// on its instance's row.
#[derive(Debug)]
pub struct StoreRead {
    dir: Option<PathBuf>,
    read: Result<Folder, Refusal>,
}

/// What a clean scan of the folder answered.
#[derive(Debug)]
struct Folder {
    /// Every document in the folder, by id.
    documents: BTreeMap<DocumentId, PathBuf>,
    /// The head pin of each referenced document that loaded.
    heads: BTreeMap<DocumentId, ContentPin>,
}

impl StoreRead {
    /// The read of a session with no backing file: no folder to read,
    /// which every question to it refuses ([`Refusal::NoDocumentDirectory`]).
    #[must_use]
    pub fn unbacked() -> Self {
        Self {
            dir: None,
            read: Err(Refusal::NoDocumentDirectory),
        }
    }

    /// **Read `resolver`'s folder for `doc`**: its scan, then the head
    /// of each part `doc` references and, through each head, of each
    /// part that one references in turn. With no resolver, the
    /// [`Self::unbacked`] read.
    #[must_use]
    pub fn taken(resolver: Option<&DirResolver>, doc: &ProfileDoc, tol: Tol) -> Self {
        let Some(resolver) = resolver else {
            return Self::unbacked();
        };
        let read = resolver
            .workspace()
            .map_err(Refusal::from)
            .map(|workspace| {
                let mut heads = BTreeMap::new();
                // The open document is never its own part, so it is never
                // loaded as one, even where a part refers back to it.
                let mut seen = BTreeSet::from([doc.id()]);
                let mut owed = referenced(doc);
                while let Some(id) = owed.pop() {
                    if !seen.insert(id) {
                        continue;
                    }
                    if let Ok((part, pin)) = workspace.head(id, tol) {
                        heads.insert(id, pin);
                        owed.extend(referenced(&part));
                    }
                }
                Folder {
                    documents: workspace.documents().clone(),
                    heads,
                }
            });
        Self {
            dir: Some(resolver.dir().to_path_buf()),
            read,
        }
    }

    /// The folder that was read; `None` for a session with no file.
    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// **`doc_ref`'s standing**: `None` where the read holds no head
    /// for its part — a folder that did not scan, a part that did not
    /// load, or one referenced since the read was taken.
    #[must_use]
    pub fn standing(&self, doc_ref: &DocRef) -> Option<Standing> {
        let head = self.read.as_ref().ok()?.heads.get(&doc_ref.id)?;
        Some(if *head == doc_ref.pin {
            Standing::Current
        } else {
            Standing::Behind
        })
    }

    /// **The parts this read offers to `open`**, or why it offers none
    /// ([`catalogue`]): the scan's refusal is the read's whole answer,
    /// so a folder that is not a healthy store lists nothing at all.
    pub fn catalogue(&self, open: DocumentId) -> Result<Vec<PartEntry>, &Refusal> {
        self.read
            .as_ref()
            .map(|folder| catalogue(&folder.documents, open))
    }
}

#[cfg(test)]
impl StoreRead {
    /// A read of `dir` whose scan answered `documents`, with no heads:
    /// a listing to draw, without a folder on disk.
    pub(crate) fn scanned(
        dir: Option<PathBuf>,
        documents: Result<BTreeMap<DocumentId, PathBuf>, Refusal>,
    ) -> Self {
        Self {
            dir,
            read: documents.map(|documents| Folder {
                documents,
                heads: BTreeMap::new(),
            }),
        }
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
/// session's [`StoreRead`] and the entries it offers that document,
/// as the session hands it out
/// ([`crate::session::DocSession::part_census`]).
///
/// The session mints it so that this module names no driver;
/// `crates/viewer/README.md`'s *What a vocabulary reads, it is handed*
/// carries the argument for hoisting rather than widening the rule.
#[derive(Debug)]
pub struct PartCensus {
    read: Arc<StoreRead>,
    open: DocumentId,
    entries: Vec<PartEntry>,
}

impl PartCensus {
    /// The listing `read` offers the document `open`.
    #[must_use]
    pub fn of(read: Arc<StoreRead>, open: DocumentId) -> Self {
        let entries = read.catalogue(open).unwrap_or_default();
        Self {
            read,
            open,
            entries,
        }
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
/// transient-state rule, the mate tool's posture one size down).
#[derive(Debug)]
pub struct PartChooser {
    /// The listing this chooser draws. Held as the value it arrived as
    /// rather than unpacked, which would be a second copy of
    /// [`PartCensus`] thirty lines from the first.
    census: PartCensus,
}

impl PartChooser {
    /// Open a chooser over a census the session has already taken.
    #[must_use]
    pub fn opened(census: PartCensus) -> Self {
        Self { census }
    }

    /// **Follow the session's read**: re-take the listing when the
    /// session holds another read, or another document, than the one it
    /// was taken for. `census` is asked for only then, so a frame that
    /// draws an unchanged chooser derives nothing.
    pub fn follow(
        &mut self,
        read: &Arc<StoreRead>,
        open: DocumentId,
        census: impl FnOnce() -> PartCensus,
    ) {
        if !self.census.is_of(read, open) {
            self.census = census();
        }
    }

    /// The directory the entries came from, for the chooser's header.
    /// `None` for a session with no backing file — the case
    /// [`Self::offered`] refuses.
    pub fn dir(&self) -> Option<&Path> {
        self.census.read.dir()
    }

    /// The read's answer: the parts on offer, or the refusal to show
    /// instead of a list.
    pub fn offered(&self) -> Result<&[PartEntry], &Refusal> {
        self.census
            .read
            .read
            .as_ref()
            .map(|_| self.census.entries.as_slice())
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
/// name: how the feature tree names a part, where the document layer
/// can only name it by its id.
///
/// A snapshot of one scan, like [`StoreRead`], and for the same
/// reason: the tree is drawn every frame and a scan reads every file's
/// header. The session takes it when a run lands, with a scan of its
/// own: a run served from the memo read nothing, so this is the
/// directory as it stands at the landing, which a run that did resolve
/// may have read a moment earlier. A file renamed or removed on disk is
/// named as it was until the next landing.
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

    /// The file names one scan of `workspace` found.
    #[must_use]
    pub fn of(workspace: &Workspace) -> Self {
        Self::Scanned(
            workspace
                .documents()
                .iter()
                .map(|(&id, path)| (id, file_name(path)))
                .collect(),
        )
    }

    /// One scan of `resolver`'s directory; with no directory, a scan
    /// that found nothing.
    #[must_use]
    pub fn scanned(resolver: Option<&DirResolver>) -> Self {
        match resolver.map(DirResolver::workspace) {
            None => Self::Scanned(BTreeMap::new()),
            Some(Ok(workspace)) => Self::of(&workspace),
            Some(Err(_)) => Self::Refused,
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
    use super::PartFiles;
    use crate::docio::DirResolver;
    use pncad::document::DocumentId;

    /// **What a part is named by says which of three things is known**:
    /// no scan yet, a scan that refused, or a scan with no file for the
    /// id — never one of them in the words of another.
    #[test]
    fn a_part_with_no_name_says_why() {
        let id = DocumentId::derive("parts-three-states");
        let missing = std::env::temp_dir().join("parts-three-states-no-such-directory");
        assert!(!missing.exists(), "the fixture path names no directory");
        let refused = PartFiles::scanned(Some(&DirResolver::new(missing)));
        assert_eq!(
            refused,
            PartFiles::Refused,
            "a directory that cannot be read"
        );
        let none = PartFiles::scanned(None);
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
