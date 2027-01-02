//! **Where a folder's store keeps its files**: the [`Backend`]
//! interface, a directory backend ([`DirBackend`]) and an in-memory one
//! ([`MemoryBackend`]).
//!
//! A store holds a folder's *heads*, the `*.pncad` files directly in
//! its root, and under [`STORE_DIR`]:
//!
//! - `format`: the layout's name, its version and the hash a pin is
//!   ([`STORE_FORMAT`]), written at the store's first write;
//! - `versions/<pin>`: a version, a document's canonical bytes with the
//!   id left out, in a file named by its pin, so a fork shares its
//!   original's versions;
//! - `files/<hash>`: a file that a version of either area names, a font's
//!   or an import's, in a file named by the SHA-256 of its bytes, written before the
//!   version;
//! - `ids/<id>/<pin>`: an empty marker, saying document `id` holds
//!   version `pin`;
//! - `history/states/<pin>`: a state of the history area, a version
//!   no head is: a save that writes a state into `versions/` removes
//!   it from here ([`Backend::forget_state`]);
//! - `history/nodes/<id>/<node>`: a history node of document `id`, in
//!   a file named by the hash of its bytes ([`super::history`]);
//! - `cursors/<id>`: the node document `id`'s head is, the one file
//!   whose bytes change as the document moves, local to the folder's
//!   copy;
//! - `.gitignore`: written where the store has none ([`STORE_IGNORE`]:
//!   its cursors, its lock and its temporaries), and given the
//!   `/cursors/` line where it lacks it; any other line is the user's,
//!   and stays;
//! - `lock`: the file a write holds an OS lock on while it reads a head
//!   and writes over it;
//! - `tmp/`: where every write is made before it is renamed into place.
//!
//! No store file holds a clock. Every name but a cursor's is a
//! function of what its file holds, and once such a file holds what its
//! name says it is never written again, so two copies of a store merge
//! as the union of their files; cursors are not shared.
//!
//! **A write lands whole.** The directory backend writes a file under
//! `tmp/`, flushes it to disk, renames it into place and flushes the
//! directory it landed in, where the platform allows. After a crash or
//! a power cut, a file holds its old bytes or its new ones, never part
//! of either; a write the flush finished is there; and a write not yet
//! renamed leaves at most a file under `tmp/`, which nothing reads.
//!
//! The backend reads and writes bytes and decides nothing:
//! [`super::Workspace`] checks that a version's bytes hash to its name,
//! and holds the lock across a write.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use super::history::NodeId;
use super::{DOC_EXTENSION, WorkspaceError};
use crate::document::{ContentPin, DocumentId, FileHash};

/// The directory under a folder's root that holds its store.
pub const STORE_DIR: &str = ".pncad-store";

/// **What a store's `format` file holds**: the layout, its version, and
/// the hash a pin is. A store whose file says anything else was written
/// by another pncad, and this build refuses it rather than misread it.
pub const STORE_FORMAT: &str = "pncad-store 1 sha256\n";

/// The store's format file, under [`STORE_DIR`].
const FORMAT_FILE: &str = "format";
/// The file a write locks, under [`STORE_DIR`].
const LOCK_FILE: &str = "lock";
/// Where writes are made before they land, under [`STORE_DIR`].
const TMP_DIR: &str = "tmp";
/// The markers of which document holds which version, under
/// [`STORE_DIR`].
const IDS_DIR: &str = "ids";
/// The files that versions name, under [`STORE_DIR`].
const FILES_DIR: &str = "files";
/// The history area's states, under its directory.
const STATES_DIR: &str = "states";
/// The history area's nodes, under its directory.
const NODES_DIR: &str = "nodes";
/// The documents' cursors, under [`STORE_DIR`].
const CURSORS_DIR: &str = "cursors";
/// The store's ignore file, under [`STORE_DIR`].
const IGNORE_FILE: &str = ".gitignore";
/// The ignore line for the store's cursors, which are local to a copy.
const CURSORS_IGNORE: &str = "/cursors/";
/// **What the store writes as its ignore file where it has none**: its
/// cursors, its lock and its temporaries, none of which a copy of the
/// store needs.
pub const STORE_IGNORE: &str = "/cursors/\n/lock\n/tmp/\n";

/// **Which area of a store a version is in.** The door that writes a
/// version fixes its area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Area {
    /// Every head and everything a head pins, transitively: the only
    /// area a resolution reads.
    Versions,
    /// The states of the history nodes that no head was when they
    /// were written. Its nodes are not versions, and live beside them
    /// ([`node_path`]).
    History,
}

impl Area {
    /// The area's directory under [`STORE_DIR`].
    #[must_use]
    pub fn dir_name(self) -> &'static str {
        match self {
            Self::Versions => "versions",
            Self::History => "history",
        }
    }

    /// Where version `pin` of this area lives under `root`: what a
    /// refusal about that version names, whichever backend holds it.
    #[must_use]
    pub fn path(self, root: &Path, pin: ContentPin) -> PathBuf {
        let dir = root.join(STORE_DIR).join(self.dir_name());
        match self {
            Self::Versions => dir,
            Self::History => dir.join(STATES_DIR),
        }
        .join(pin.hex())
    }
}

/// The directory holding document `id`'s history nodes under `root`.
fn nodes_dir(root: &Path, id: DocumentId) -> PathBuf {
    root.join(STORE_DIR)
        .join(Area::History.dir_name())
        .join(NODES_DIR)
        .join(id.to_string())
}

/// Where history node `node` of document `id` lives under `root`.
#[must_use]
pub fn node_path(root: &Path, id: DocumentId, node: NodeId) -> PathBuf {
    nodes_dir(root, id).join(node.hex())
}

/// Where document `id`'s cursor lives under `root`.
#[must_use]
pub fn cursor_path(root: &Path, id: DocumentId) -> PathBuf {
    root.join(STORE_DIR).join(CURSORS_DIR).join(id.to_string())
}

/// Where the marker saying document `id` holds version `pin` lives
/// under `root`.
#[must_use]
pub fn marker_path(root: &Path, id: DocumentId, pin: ContentPin) -> PathBuf {
    root.join(STORE_DIR)
        .join(IDS_DIR)
        .join(id.to_string())
        .join(pin.hex())
}

/// Where the file `name` lives under `root`.
#[must_use]
pub fn file_path(root: &Path, name: FileHash) -> PathBuf {
    root.join(STORE_DIR).join(FILES_DIR).join(name.hex())
}

/// Where a store's format file lives under `root`.
#[must_use]
pub fn format_path(root: &Path) -> PathBuf {
    root.join(STORE_DIR).join(FORMAT_FILE)
}

/// **A store's write lock, held**: released when dropped, and by the OS
/// if the process dies holding it.
pub struct StoreLock<'a> {
    _held: Box<dyn Held + 'a>,
}

/// Anything a lock is held through.
trait Held {}
impl<T> Held for T {}

impl<'a> StoreLock<'a> {
    /// The lock `held` holds until it is dropped.
    pub fn holding<T: 'a>(held: T) -> Self {
        Self {
            _held: Box::new(held),
        }
    }
}

impl core::fmt::Debug for StoreLock<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("StoreLock")
    }
}

/// **A store's files**, behind one interface: the folder's heads, its
/// two areas of versions, the markers of which document holds which
/// version, its format file and its write lock. Paths are the store's
/// own spelling, under [`Backend::root`].
///
/// Every backend keeps one contract, which `pncad`'s store suite runs
/// against both of this module's: a head is a `*.pncad` file directly
/// in the root; a file that is not there reads as `None` (a head as
/// `Io` of kind `NotFound`), and a file that cannot be read refuses
/// `Io`; and every write lands whole.
pub trait Backend: core::fmt::Debug + Send + Sync {
    /// The folder the store is of: a directory, or a name the
    /// in-memory backend spells its files under.
    fn root(&self) -> &Path;

    /// The directory the store's files are in; `None` for a store held
    /// in memory, whose root names no directory.
    fn dir(&self) -> Option<&Path>;

    /// Every head, path-sorted: each `*.pncad` file directly in the
    /// root.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the root.
    fn heads(&self) -> Result<Vec<PathBuf>, WorkspaceError>;

    /// The text of the head at `path`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming `path`, of kind `NotFound` for a
    /// head that is not there.
    fn read_head(&self, path: &Path) -> Result<String, WorkspaceError>;

    /// Writes `text` as the head at `path`, whole.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming `path`.
    fn write_head(&self, path: &Path, text: &str) -> Result<(), WorkspaceError>;

    /// The bytes of the file named for version `pin` in `area`, as they
    /// are, or `None` where there is none. Whoever reads them checks
    /// they hash to `pin`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the version's file.
    fn version(&self, area: Area, pin: ContentPin) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Writes `bytes` whole as the file named for version `pin` in
    /// `area`, replacing whatever file is there. The store writes only
    /// bytes that hash to `pin`, and only where the file there does
    /// not.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the version's file.
    fn write_version(
        &self,
        area: Area,
        pin: ContentPin,
        bytes: &[u8],
    ) -> Result<(), WorkspaceError>;

    /// The bytes of the file named `name`, as they are, or `None` where
    /// there is none. Whoever reads them checks they hash to `name`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the file.
    fn file(&self, name: FileHash) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Writes `bytes` whole as the file named `name`. The store writes
    /// only bytes that hash to `name`, and only where the file there does
    /// not.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the file.
    fn write_file(&self, name: FileHash, bytes: &[u8]) -> Result<(), WorkspaceError>;

    /// Whether the store marks document `id` as holding version `pin`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the marker.
    fn marked(&self, id: DocumentId, pin: ContentPin) -> Result<bool, WorkspaceError>;

    /// Marks document `id` as holding version `pin`. The store marks
    /// only what it has not.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the marker.
    fn mark(&self, id: DocumentId, pin: ContentPin) -> Result<(), WorkspaceError>;

    /// What the store's format file holds, or `None` where it has none.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the file.
    fn format(&self) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Writes the store's format file, whole.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the file.
    fn write_format(&self, bytes: &[u8]) -> Result<(), WorkspaceError>;

    /// The bytes of history node `node` of document `id`, or `None`
    /// where there is none. Whoever reads them checks they hash to
    /// `node`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the node's file.
    fn node(&self, id: DocumentId, node: NodeId) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Writes `bytes` whole as history node `node` of document `id`.
    /// The store writes only bytes that hash to `node`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the node's file.
    fn write_node(&self, id: DocumentId, node: NodeId, bytes: &[u8]) -> Result<(), WorkspaceError>;

    /// The names of document `id`'s history nodes, sorted: each file
    /// in its nodes directory named as a node.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the directory.
    fn nodes(&self, id: DocumentId) -> Result<Vec<NodeId>, WorkspaceError>;

    /// What document `id`'s cursor holds, or `None` where it has none.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the cursor.
    fn cursor(&self, id: DocumentId) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Writes document `id`'s cursor whole, and the store's ignore
    /// file where a copy of the store could be shared: [`STORE_IGNORE`]
    /// where there is none, and the cursors' line added where it lacks
    /// it, every other line kept.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the cursor or the ignore file.
    fn write_cursor(&self, id: DocumentId, bytes: &[u8]) -> Result<(), WorkspaceError>;

    /// Removes state `pin` from the history area, where it is there.
    /// Called once the versions area holds `pin` written and flushed,
    /// so the state stays held.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the state's file.
    fn forget_state(&self, pin: ContentPin) -> Result<(), WorkspaceError>;

    /// Whether the store holds anything besides its format file, its
    /// lock, its cursors and its temporaries: a version, a marker, a
    /// history node or state.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the store's directory.
    fn holds_any(&self) -> Result<bool, WorkspaceError>;

    /// Takes the store's write lock, waiting while another holder has
    /// it.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the lock file.
    fn lock(&self) -> Result<StoreLock<'_>, WorkspaceError>;
}

/// The `Io` refusal of an operation on `path`.
fn io(path: &Path) -> impl FnOnce(std::io::Error) -> WorkspaceError + '_ {
    move |e| WorkspaceError::Io {
        path: path.to_path_buf(),
        kind: e.kind(),
        message: e.to_string(),
    }
}

/// Whether `path` names a head of a store rooted at `root`.
fn is_head(root: &Path, path: &Path) -> bool {
    path.parent() == Some(root) && path.extension().is_some_and(|ext| ext == DOC_EXTENSION)
}

/// **A store on disk**: heads in a directory, everything else under its
/// [`STORE_DIR`].
#[derive(Debug)]
pub struct DirBackend {
    root: PathBuf,
}

impl DirBackend {
    /// The store of directory `root`. Nothing is read or created until
    /// a door asks.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn store_dir(&self) -> PathBuf {
        self.root.join(STORE_DIR)
    }

    /// Writes `bytes` at `path` whole: into a file under the store's
    /// `tmp/`, flushed to disk, then renamed onto `path`, whose
    /// directory is then flushed. The store's directory is in the
    /// folder, so the rename stays on one filesystem. A temporary a
    /// failure leaves is removed.
    fn write_whole(&self, path: &Path, bytes: &[u8]) -> Result<(), WorkspaceError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let tmp_dir = self.store_dir().join(TMP_DIR);
        std::fs::create_dir_all(&tmp_dir).map_err(io(&tmp_dir))?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io(dir))?;
        }
        let tmp = tmp_dir.join(format!(
            "{}.{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let written = (|| {
            {
                // Closed at the block's end, before the rename.
                let mut file = std::fs::File::create(&tmp).map_err(io(&tmp))?;
                file.write_all(bytes).map_err(io(&tmp))?;
                file.sync_all().map_err(io(&tmp))?;
            }
            std::fs::rename(&tmp, path).map_err(io(path))
        })();
        if written.is_err() {
            // The write's own refusal is the one reported; removing the
            // temporary is owed besides.
            let _ = std::fs::remove_file(&tmp);
        }
        written?;
        match path.parent() {
            Some(dir) => sync_dir(dir),
            None => Ok(()),
        }
    }
}

/// Flushes directory `dir`, so a rename into it survives a power cut.
/// Where a directory cannot be opened to flush (Windows), a rename is
/// as durable as the platform makes it.
fn sync_dir(dir: &Path) -> Result<(), WorkspaceError> {
    #[cfg(unix)]
    std::fs::File::open(dir)
        .and_then(|d| d.sync_all())
        .map_err(io(dir))?;
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

/// **The ignore file to write over `held`**, the one there: none where
/// it has the cursors' line, [`STORE_IGNORE`] where there is no file,
/// and `held` with that line added otherwise.
fn ignored(held: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let Some(mut held) = held else {
        return Some(STORE_IGNORE.as_bytes().to_vec());
    };
    if held
        .split(|&b| b == b'\n')
        .any(|line| line.trim_ascii() == CURSORS_IGNORE.as_bytes())
    {
        return None;
    }
    if !held.is_empty() && !held.ends_with(b"\n") {
        held.push(b'\n');
    }
    held.extend_from_slice(CURSORS_IGNORE.as_bytes());
    held.push(b'\n');
    Some(held)
}

/// A file's bytes, or `None` where there is no file.
fn read_if_there(path: &Path) -> Result<Option<Vec<u8>>, WorkspaceError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(path)(e)),
    }
}

/// Whether directory `dir` has an entry, or `false` where there is no
/// directory.
fn has_entries(dir: &Path) -> Result<bool, WorkspaceError> {
    match std::fs::read_dir(dir) {
        Ok(mut entries) => Ok(entries.next().transpose().map_err(io(dir))?.is_some()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(io(dir)(e)),
    }
}

impl Backend for DirBackend {
    fn root(&self) -> &Path {
        &self.root
    }

    fn dir(&self) -> Option<&Path> {
        Some(&self.root)
    }

    fn heads(&self) -> Result<Vec<PathBuf>, WorkspaceError> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(&self.root).map_err(io(&self.root))? {
            let path = entry.map_err(io(&self.root))?.path();
            if path.is_file() && is_head(&self.root, &path) {
                paths.push(path);
            }
        }
        // No readdir-order dependence (D9).
        paths.sort();
        Ok(paths)
    }

    fn read_head(&self, path: &Path) -> Result<String, WorkspaceError> {
        std::fs::read_to_string(path).map_err(io(path))
    }

    fn write_head(&self, path: &Path, text: &str) -> Result<(), WorkspaceError> {
        self.write_whole(path, text.as_bytes())
    }

    fn version(&self, area: Area, pin: ContentPin) -> Result<Option<Vec<u8>>, WorkspaceError> {
        read_if_there(&area.path(&self.root, pin))
    }

    fn write_version(
        &self,
        area: Area,
        pin: ContentPin,
        bytes: &[u8],
    ) -> Result<(), WorkspaceError> {
        self.write_whole(&area.path(&self.root, pin), bytes)
    }

    fn file(&self, name: FileHash) -> Result<Option<Vec<u8>>, WorkspaceError> {
        read_if_there(&file_path(&self.root, name))
    }

    fn write_file(&self, name: FileHash, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.write_whole(&file_path(&self.root, name), bytes)
    }

    fn marked(&self, id: DocumentId, pin: ContentPin) -> Result<bool, WorkspaceError> {
        let path = marker_path(&self.root, id, pin);
        match std::fs::metadata(&path) {
            Ok(meta) => Ok(meta.is_file()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(io(&path)(e)),
        }
    }

    fn mark(&self, id: DocumentId, pin: ContentPin) -> Result<(), WorkspaceError> {
        self.write_whole(&marker_path(&self.root, id, pin), &[])
    }

    fn node(&self, id: DocumentId, node: NodeId) -> Result<Option<Vec<u8>>, WorkspaceError> {
        read_if_there(&node_path(&self.root, id, node))
    }

    fn write_node(&self, id: DocumentId, node: NodeId, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.write_whole(&node_path(&self.root, id, node), bytes)
    }

    fn nodes(&self, id: DocumentId) -> Result<Vec<NodeId>, WorkspaceError> {
        let dir = nodes_dir(&self.root, id);
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(io(&dir)(e)),
        };
        let mut nodes = Vec::new();
        for entry in entries {
            let name = entry.map_err(io(&dir))?.file_name();
            if let Some(node) = name.to_str().and_then(NodeId::parse_hex) {
                nodes.push(node);
            }
        }
        // No readdir-order dependence (D9).
        nodes.sort();
        Ok(nodes)
    }

    fn cursor(&self, id: DocumentId) -> Result<Option<Vec<u8>>, WorkspaceError> {
        read_if_there(&cursor_path(&self.root, id))
    }

    fn write_cursor(&self, id: DocumentId, bytes: &[u8]) -> Result<(), WorkspaceError> {
        let ignore = self.store_dir().join(IGNORE_FILE);
        if let Some(bytes) = ignored(read_if_there(&ignore)?) {
            self.write_whole(&ignore, &bytes)?;
        }
        self.write_whole(&cursor_path(&self.root, id), bytes)
    }

    fn forget_state(&self, pin: ContentPin) -> Result<(), WorkspaceError> {
        let path = Area::History.path(&self.root, pin);
        match std::fs::remove_file(&path) {
            Ok(()) => path.parent().map_or(Ok(()), sync_dir),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io(&path)(e)),
        }
    }

    fn format(&self) -> Result<Option<Vec<u8>>, WorkspaceError> {
        read_if_there(&format_path(&self.root))
    }

    fn write_format(&self, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.write_whole(&format_path(&self.root), bytes)
    }

    fn holds_any(&self) -> Result<bool, WorkspaceError> {
        let dir = self.store_dir();
        for held in [Area::Versions.dir_name(), Area::History.dir_name(), IDS_DIR] {
            if has_entries(&dir.join(held))? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn lock(&self) -> Result<StoreLock<'_>, WorkspaceError> {
        let dir = self.store_dir();
        std::fs::create_dir_all(&dir).map_err(io(&dir))?;
        let path = dir.join(LOCK_FILE);
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(io(&path))?;
        file.lock().map_err(io(&path))?;
        // Closing the file releases the lock.
        Ok(StoreLock::holding(file))
    }
}

/// **A store held in memory**: for the browser, for tests, and for a
/// session with no folder yet. Its files are spelled under a root that
/// names no directory, and clones of a [`super::Workspace`] over it
/// share it.
#[derive(Debug)]
pub struct MemoryBackend {
    root: PathBuf,
    files: Mutex<MemoryFiles>,
    writer: Mutex<()>,
}

#[derive(Debug, Default)]
struct MemoryFiles {
    heads: BTreeMap<PathBuf, String>,
    areas: BTreeMap<(Area, ContentPin), Vec<u8>>,
    files: BTreeMap<FileHash, Vec<u8>>,
    marks: BTreeSet<(DocumentId, ContentPin)>,
    nodes: BTreeMap<(DocumentId, NodeId), Vec<u8>>,
    cursors: BTreeMap<DocumentId, Vec<u8>>,
    format: Option<Vec<u8>>,
}

impl MemoryBackend {
    /// An empty store whose files are spelled under `root`.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            files: Mutex::new(MemoryFiles::default()),
            writer: Mutex::new(()),
        }
    }

    /// An empty store whose files are spelled as bare names: the store
    /// the in-memory areas start from. It holds no format file, so there
    /// is none to check.
    #[must_use]
    pub fn unrooted() -> Self {
        Self::new(PathBuf::new())
    }

    fn files(&self) -> std::sync::MutexGuard<'_, MemoryFiles> {
        // A panic while the lock was held cannot leave a file half
        // written: every write is one map insertion.
        self.files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Backend for MemoryBackend {
    fn root(&self) -> &Path {
        &self.root
    }

    fn dir(&self) -> Option<&Path> {
        None
    }

    fn heads(&self) -> Result<Vec<PathBuf>, WorkspaceError> {
        Ok(self
            .files()
            .heads
            .keys()
            .filter(|path| is_head(&self.root, path))
            .cloned()
            .collect())
    }

    fn read_head(&self, path: &Path) -> Result<String, WorkspaceError> {
        self.files()
            .heads
            .get(path)
            .cloned()
            .ok_or_else(|| WorkspaceError::Io {
                path: path.to_path_buf(),
                kind: std::io::ErrorKind::NotFound,
                message: "no such head in this in-memory store".to_owned(),
            })
    }

    fn write_head(&self, path: &Path, text: &str) -> Result<(), WorkspaceError> {
        self.files()
            .heads
            .insert(path.to_path_buf(), text.to_owned());
        Ok(())
    }

    fn version(&self, area: Area, pin: ContentPin) -> Result<Option<Vec<u8>>, WorkspaceError> {
        Ok(self.files().areas.get(&(area, pin)).cloned())
    }

    fn write_version(
        &self,
        area: Area,
        pin: ContentPin,
        bytes: &[u8],
    ) -> Result<(), WorkspaceError> {
        self.files().areas.insert((area, pin), bytes.to_vec());
        Ok(())
    }

    fn file(&self, name: FileHash) -> Result<Option<Vec<u8>>, WorkspaceError> {
        Ok(self.files().files.get(&name).cloned())
    }

    fn write_file(&self, name: FileHash, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.files().files.insert(name, bytes.to_vec());
        Ok(())
    }

    fn marked(&self, id: DocumentId, pin: ContentPin) -> Result<bool, WorkspaceError> {
        Ok(self.files().marks.contains(&(id, pin)))
    }

    fn mark(&self, id: DocumentId, pin: ContentPin) -> Result<(), WorkspaceError> {
        self.files().marks.insert((id, pin));
        Ok(())
    }

    fn node(&self, id: DocumentId, node: NodeId) -> Result<Option<Vec<u8>>, WorkspaceError> {
        Ok(self.files().nodes.get(&(id, node)).cloned())
    }

    fn write_node(&self, id: DocumentId, node: NodeId, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.files().nodes.insert((id, node), bytes.to_vec());
        Ok(())
    }

    fn nodes(&self, id: DocumentId) -> Result<Vec<NodeId>, WorkspaceError> {
        Ok(self
            .files()
            .nodes
            .range((id, NodeId::MIN)..)
            .take_while(|((of, _), _)| *of == id)
            .map(|(&(_, node), _)| node)
            .collect())
    }

    fn cursor(&self, id: DocumentId) -> Result<Option<Vec<u8>>, WorkspaceError> {
        Ok(self.files().cursors.get(&id).cloned())
    }

    fn write_cursor(&self, id: DocumentId, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.files().cursors.insert(id, bytes.to_vec());
        Ok(())
    }

    fn forget_state(&self, pin: ContentPin) -> Result<(), WorkspaceError> {
        self.files().areas.remove(&(Area::History, pin));
        Ok(())
    }

    fn format(&self) -> Result<Option<Vec<u8>>, WorkspaceError> {
        Ok(self.files().format.clone())
    }

    fn write_format(&self, bytes: &[u8]) -> Result<(), WorkspaceError> {
        self.files().format = Some(bytes.to_vec());
        Ok(())
    }

    fn holds_any(&self) -> Result<bool, WorkspaceError> {
        let files = self.files();
        Ok(!files.areas.is_empty() || !files.marks.is_empty() || !files.nodes.is_empty())
    }

    fn lock(&self) -> Result<StoreLock<'_>, WorkspaceError> {
        Ok(StoreLock::holding(
            self.writer
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        ))
    }
}
