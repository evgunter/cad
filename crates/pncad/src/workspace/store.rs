//! **Where a folder's store keeps its files**: the [`Backend`]
//! interface, a directory backend ([`DirBackend`]) and an in-memory one
//! ([`MemoryBackend`]).
//!
//! A store holds a folder's *heads*, the `*.pncad` files directly in
//! its root, and its *versions* in two areas ([`Area`]). A version is a
//! document's canonical bytes (the id left out), in a file named by
//! its pin, so the name is a function of the bytes and a fork shares
//! its original's versions. A version file never changes once written:
//! [`Backend::put_version`] writes only one that is absent. Every write
//! lands whole, by an atomic rename in the directory backend, so a
//! reader sees a whole file or none. No store file holds a clock, and
//! the store writes no ignore entry for either area.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use super::{DOC_EXTENSION, WorkspaceError};
use crate::document::ContentPin;

/// The directory under a folder's root that holds its store's areas.
pub const STORE_DIR: &str = ".pncad-store";

/// **Which area of a store a version is in.** The door that writes a
/// version fixes its area.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Area {
    /// Every head and everything a head pins, transitively: the only
    /// area a resolution reads.
    Versions,
    /// The history nodes, and the states that never became a head.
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
        root.join(STORE_DIR).join(self.dir_name()).join(pin.hex())
    }
}

/// **A store's files**, behind one interface: the folder's heads and
/// its two areas of versions. Paths are the store's own spelling, under
/// [`Backend::root`].
pub trait Backend: core::fmt::Debug + Send + Sync {
    /// The folder the store is of: a directory, or a name the
    /// in-memory backend spells its files under.
    fn root(&self) -> &Path;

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

    /// Writes `text` as the head at `path`, whole: a reader sees the
    /// old text or the new, never part of either.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming `path`.
    fn write_head(&self, path: &Path, text: &str) -> Result<(), WorkspaceError>;

    /// The bytes of version `pin` in `area`, or `None` where the area
    /// does not hold it. The bytes are as written; whoever reads them
    /// checks they hash to `pin`.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the version's file.
    fn version(&self, area: Area, pin: ContentPin) -> Result<Option<Vec<u8>>, WorkspaceError>;

    /// Whether `area` holds version `pin`, without reading it.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the version's file.
    fn holds(&self, area: Area, pin: ContentPin) -> Result<bool, WorkspaceError>;

    /// Writes `bytes` into `area` under their own pin, unless the area
    /// already holds that version, and answers the pin.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] naming the version's file.
    fn put_version(&self, area: Area, bytes: &[u8]) -> Result<ContentPin, WorkspaceError>;
}

/// The `Io` refusal of an operation on `path`.
fn io(path: &Path) -> impl FnOnce(std::io::Error) -> WorkspaceError + '_ {
    move |e| WorkspaceError::Io {
        path: path.to_path_buf(),
        kind: e.kind(),
        message: e.to_string(),
    }
}

/// **A store on disk**: heads in a directory, versions under its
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

    /// Writes `bytes` at `path` through a sibling temporary file and a
    /// rename, so `path` holds the old bytes or the new, never part.
    /// The temporary name starts with a dot and ends `.tmp`, which no
    /// scan reads.
    fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), WorkspaceError> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let name = path.file_name().map_or_else(
            || std::borrow::Cow::Borrowed(""),
            std::ffi::OsStr::to_string_lossy,
        );
        let tmp = path.with_file_name(format!(
            ".{name}.{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&tmp, bytes).map_err(io(&tmp))?;
        std::fs::rename(&tmp, path).map_err(|e| {
            // The rename's refusal is the one reported; a temporary
            // left behind is never read.
            let _ = std::fs::remove_file(&tmp);
            io(path)(e)
        })
    }
}

impl Backend for DirBackend {
    fn root(&self) -> &Path {
        &self.root
    }

    fn heads(&self) -> Result<Vec<PathBuf>, WorkspaceError> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir(&self.root).map_err(io(&self.root))? {
            let path = entry.map_err(io(&self.root))?.path();
            if path.is_file() && path.extension().is_some_and(|ext| ext == DOC_EXTENSION) {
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
        Self::write_whole(path, text.as_bytes())
    }

    fn version(&self, area: Area, pin: ContentPin) -> Result<Option<Vec<u8>>, WorkspaceError> {
        let path = area.path(&self.root, pin);
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io(&path)(e)),
        }
    }

    fn holds(&self, area: Area, pin: ContentPin) -> Result<bool, WorkspaceError> {
        let path = area.path(&self.root, pin);
        path.try_exists().map_err(io(&path))
    }

    fn put_version(&self, area: Area, bytes: &[u8]) -> Result<ContentPin, WorkspaceError> {
        let pin = ContentPin::of_bytes(bytes);
        if self.holds(area, pin)? {
            return Ok(pin);
        }
        let path = area.path(&self.root, pin);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io(dir))?;
        }
        Self::write_whole(&path, bytes)?;
        Ok(pin)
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
}

#[derive(Debug, Default)]
struct MemoryFiles {
    heads: BTreeMap<PathBuf, String>,
    areas: BTreeMap<(Area, ContentPin), Vec<u8>>,
}

impl MemoryBackend {
    /// An empty store whose files are spelled under `root`.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            files: Mutex::new(MemoryFiles::default()),
        }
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

    fn heads(&self) -> Result<Vec<PathBuf>, WorkspaceError> {
        Ok(self.files().heads.keys().cloned().collect())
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

    fn holds(&self, area: Area, pin: ContentPin) -> Result<bool, WorkspaceError> {
        Ok(self.files().areas.contains_key(&(area, pin)))
    }

    fn put_version(&self, area: Area, bytes: &[u8]) -> Result<ContentPin, WorkspaceError> {
        let pin = ContentPin::of_bytes(bytes);
        self.files()
            .areas
            .entry((area, pin))
            .or_insert_with(|| bytes.to_vec());
        Ok(pin)
    }
}
