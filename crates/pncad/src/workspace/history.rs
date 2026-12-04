//! **A folder's history area**: the nodes of each document's undo
//! history and the states they name, and the local cursor that says
//! which node a document's head is (ASSEMBLY AQ1).
//!
//! A [`HistoryNode`] is (document id, parent node, pin), one per
//! action, named by the hash of its own bytes ([`NodeId`]); it holds no
//! clock and no edits. A document that returns to a version it held
//! makes a new node, since the parent differs, so a node's parent is a
//! function of the node and undo is a walk up a tree. A node's state is
//! a version, a document's canonical bytes named by its pin, kept in
//! the history area unless the versions area already holds it. A fork
//! shares its original's states and holds its nodes under its own id
//!.
//!
//! The *cursor* is the one store file that changes and the one the
//! store keeps out of git: per document, the node its head is, written
//! when a head is saved. Reopening attaches there ([`HistoryArea::attach`]).
//!
//! Every name is a hash of what its file holds, so writing a node or a
//! state needs no lock: two writers of one name write the same bytes.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::store::{self, Area, Backend, DirBackend};
use super::{STORE_FORMAT, WorkspaceError, check_format};
use crate::document::{ContentPin, DocumentId, ProfileDoc, canonical_bytes};
use editor_core::persist::load_canonical;
use geom_core::Tol;

/// **A history node's name**: the SHA-256 of its bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(ContentPin);

impl NodeId {
    /// The least name, below every node's.
    pub(crate) const MIN: Self = Self(ContentPin([0; 32]));

    /// The name of a node whose bytes are `bytes`.
    #[must_use]
    pub fn of_bytes(bytes: &[u8]) -> Self {
        Self(ContentPin::of_bytes(bytes))
    }

    /// The canonical text form: 64 lowercase hex digits.
    #[must_use]
    pub fn hex(&self) -> String {
        self.0.hex()
    }

    /// Parses [`Self::hex`]'s form; anything else is `None`.
    #[must_use]
    pub fn parse_hex(text: &str) -> Option<Self> {
        ContentPin::parse_hex(text).map(Self)
    }
}

impl core::fmt::Display for NodeId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.hex())
    }
}

/// The first line of a node's bytes.
const NODE_MAGIC: &str = "pncad-history-node";

/// **One action's place in a document's history**: the document, the
/// node it was taken from (`None` for a root), and the version it
/// reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HistoryNode {
    /// The document.
    pub id: DocumentId,
    /// The node the action was taken from; `None` for a root.
    pub parent: Option<NodeId>,
    /// The version the action reached.
    pub pin: ContentPin,
}

impl HistoryNode {
    /// The node's bytes: four lines, the parent spelled `-` at a root.
    #[must_use]
    pub fn bytes(&self) -> Vec<u8> {
        let parent = self.parent.map_or_else(|| "-".to_owned(), |p| p.hex());
        format!(
            "{NODE_MAGIC}\nid {}\nparent {parent}\npin {}\n",
            self.id,
            self.pin.hex()
        )
        .into_bytes()
    }

    /// The node's name: the hash of [`Self::bytes`].
    #[must_use]
    pub fn name(&self) -> NodeId {
        NodeId::of_bytes(&self.bytes())
    }

    /// The node `bytes` spell, or `None` where they spell none.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let text = core::str::from_utf8(bytes).ok()?;
        let mut lines = text.strip_suffix('\n')?.split('\n');
        if lines.next()? != NODE_MAGIC {
            return None;
        }
        let id = DocumentId::parse_hex(lines.next()?.strip_prefix("id ")?)?;
        let parent = match lines.next()?.strip_prefix("parent ")? {
            "-" => None,
            hex => Some(NodeId::parse_hex(hex)?),
        };
        let pin = ContentPin::parse_hex(lines.next()?.strip_prefix("pin ")?)?;
        if lines.next().is_some() {
            return None;
        }
        let node = Self { id, parent, pin };
        // One spelling per node, so a name is a function of the node.
        (node.bytes() == bytes).then_some(node)
    }
}

/// **A version's canonical bytes and its pin**, hashed once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Version {
    pin: ContentPin,
    bytes: Vec<u8>,
}

impl Version {
    /// The version `bytes` are.
    #[must_use]
    pub fn of_bytes(bytes: Vec<u8>) -> Self {
        Self {
            pin: ContentPin::of_bytes(&bytes),
            bytes,
        }
    }

    /// The version `doc` is.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Save`] for a document the shared validator
    /// refuses.
    pub fn of(doc: &ProfileDoc, tol: Tol) -> Result<Self, WorkspaceError> {
        canonical_bytes(doc, tol)
            .map(Self::of_bytes)
            .map_err(|error| WorkspaceError::Save {
                id: doc.id(),
                error: Box::new(error),
            })
    }

    /// The version's pin.
    #[must_use]
    pub fn pin(&self) -> ContentPin {
        self.pin
    }

    /// The version's canonical bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// **Where a reopened document's history attaches.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attached {
    /// Every node the store holds of the document, by name.
    pub nodes: BTreeMap<NodeId, HistoryNode>,
    /// The node the head is, or `None` where the store holds none of
    /// the head's version: that head starts a new root.
    pub at: Option<NodeId>,
}

/// **A folder's history area**, over its store's files. Clones share
/// the store.
#[derive(Clone, Debug)]
pub struct HistoryArea {
    store: Arc<dyn Backend>,
    /// Whether the store's format file is known to be there, so a
    /// write need not read it again.
    formatted: Arc<AtomicBool>,
}

impl HistoryArea {
    /// The history area of directory `dir`'s store. Its heads are not
    /// read.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::StoreFormat`] for a store this build does not
    /// read, [`WorkspaceError::Io`].
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, WorkspaceError> {
        Self::over(Arc::new(DirBackend::new(dir.into())))
    }

    /// The history area of `store`.
    ///
    /// # Errors
    ///
    /// As [`Self::open`].
    pub fn over(store: Arc<dyn Backend>) -> Result<Self, WorkspaceError> {
        check_format(&*store)?;
        let formatted = store.format()?.is_some();
        Ok(Self {
            store,
            formatted: Arc::new(AtomicBool::new(formatted)),
        })
    }

    /// The folder the store is of.
    #[must_use]
    pub fn root(&self) -> &std::path::Path {
        self.store.root()
    }

    /// **Writes `node` and its state**, `state`, which must be the
    /// version `node` pins: the state into the history area unless
    /// either area holds it, then the node unless the store holds it.
    /// Answers the node's name.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`].
    ///
    /// # Panics
    ///
    /// Where `state` is not the version `node` pins.
    pub fn write(&self, node: &HistoryNode, state: &Version) -> Result<NodeId, WorkspaceError> {
        assert_eq!(node.pin, state.pin, "a node is written with its own state");
        self.formatted()?;
        if !self.holds_state(state.pin)? {
            self.store
                .write_version(Area::History, state.pin, &state.bytes)?;
        }
        let bytes = node.bytes();
        let name = NodeId::of_bytes(&bytes);
        let held = self.store.node(node.id, name)?;
        if held.as_deref() != Some(&bytes[..]) {
            self.store.write_node(node.id, name, &bytes)?;
        }
        Ok(name)
    }

    /// Writes the format file where the store has none, under the
    /// store's lock.
    fn formatted(&self) -> Result<(), WorkspaceError> {
        if self.formatted.load(Ordering::Relaxed) {
            return Ok(());
        }
        let _lock = self.store.lock()?;
        if self.store.format()?.is_none() {
            self.store.write_format(STORE_FORMAT.as_bytes())?;
        }
        self.formatted.store(true, Ordering::Relaxed);
        Ok(())
    }

    /// Whether either area holds version `pin`: a file under its name
    /// whose bytes hash to it.
    fn holds_state(&self, pin: ContentPin) -> Result<bool, WorkspaceError> {
        for area in [Area::History, Area::Versions] {
            if let Some(bytes) = self.store.version(area, pin)?
                && ContentPin::of_bytes(&bytes) == pin
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// **The state version `pin` of document `id`**, from the history
    /// area or the versions area, loaded through the full door
    /// sequence.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`] of kind `NotFound` where neither area
    /// holds it,
    /// [`WorkspaceError::VersionHash`] where the only file under its
    /// name is not that version, [`WorkspaceError::Load`],
    /// [`WorkspaceError::Io`].
    pub fn state(
        &self,
        id: DocumentId,
        pin: ContentPin,
        tol: Tol,
    ) -> Result<ProfileDoc, WorkspaceError> {
        let (area, version) = self.find_state(id, pin)?;
        load_canonical(&version.bytes, id, tol).map_err(|error| WorkspaceError::Load {
            path: area.path(self.root(), pin),
            error: Box::new(error),
        })
    }

    /// The bytes of state `pin`, as [`Self::state`] finds them.
    ///
    /// # Errors
    ///
    /// As [`Self::state`], less the load.
    pub fn state_bytes(&self, id: DocumentId, pin: ContentPin) -> Result<Version, WorkspaceError> {
        self.find_state(id, pin).map(|(_, version)| version)
    }

    /// State `pin` and the area it was read from.
    fn find_state(
        &self,
        id: DocumentId,
        pin: ContentPin,
    ) -> Result<(Area, Version), WorkspaceError> {
        let mut bad = None;
        for area in [Area::History, Area::Versions] {
            let Some(bytes) = self.store.version(area, pin)? else {
                continue;
            };
            let version = Version::of_bytes(bytes);
            if version.pin == pin {
                return Ok((area, version));
            }
            bad.get_or_insert(WorkspaceError::VersionHash {
                path: area.path(self.root(), pin),
                found: version.pin,
            });
        }
        Err(bad.unwrap_or_else(|| WorkspaceError::Io {
            path: Area::History.path(self.root(), pin),
            kind: std::io::ErrorKind::NotFound,
            message: format!("document {id}'s history names this state, and neither area holds it"),
        }))
    }

    /// **Every node the store holds of document `id`**, by name. A file
    /// not named as a node is no node, and is passed over.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::VersionHash`] for a node file whose bytes do
    /// not hash to its name, [`WorkspaceError::Io`] of kind
    /// `InvalidData` for one that spells no node of `id`, and
    /// [`WorkspaceError::Io`].
    pub fn nodes(&self, id: DocumentId) -> Result<BTreeMap<NodeId, HistoryNode>, WorkspaceError> {
        let mut nodes = BTreeMap::new();
        for name in self.store.nodes(id)? {
            let path = store::node_path(self.root(), id, name);
            let Some(bytes) = self.store.node(id, name)? else {
                continue;
            };
            let found = NodeId::of_bytes(&bytes);
            if found != name {
                return Err(WorkspaceError::VersionHash {
                    path,
                    found: found.0,
                });
            }
            let node = HistoryNode::parse(&bytes)
                .filter(|node| node.id == id)
                .ok_or_else(|| WorkspaceError::Io {
                    path,
                    kind: std::io::ErrorKind::InvalidData,
                    message: format!("not a history node of document {id}"),
                })?;
            nodes.insert(name, node);
        }
        Ok(nodes)
    }

    /// The node document `id`'s cursor names, where it has one that
    /// reads as a node name.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`].
    pub fn cursor(&self, id: DocumentId) -> Result<Option<NodeId>, WorkspaceError> {
        Ok(self.store.cursor(id)?.and_then(|bytes| {
            core::str::from_utf8(&bytes)
                .ok()
                .and_then(|text| NodeId::parse_hex(text.trim_end()))
        }))
    }

    /// **Sets document `id`'s cursor** to `node`, the node its head is.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Io`].
    pub fn set_cursor(&self, id: DocumentId, node: NodeId) -> Result<(), WorkspaceError> {
        self.formatted()?;
        self.store
            .write_cursor(id, format!("{}\n", node.hex()).as_bytes())
    }

    /// **Where document `id`'s history attaches** for a head that is
    /// version `head`: the node its cursor names, where that node is
    /// held and pins `head`; else the one node pinning `head`; else, of
    /// several, the one with the smallest name; and none where no node
    /// pins `head`, a head the store has never seen.
    ///
    /// # Errors
    ///
    /// As [`Self::nodes`] and [`Self::cursor`].
    pub fn attach(&self, id: DocumentId, head: ContentPin) -> Result<Attached, WorkspaceError> {
        let nodes = self.nodes(id)?;
        let cursor = self
            .cursor(id)?
            .filter(|at| nodes.get(at).is_some_and(|node| node.pin == head));
        let at = cursor.or_else(|| {
            nodes
                .iter()
                .find(|(_, node)| node.pin == head)
                .map(|(&name, _)| name)
        });
        Ok(Attached { nodes, at })
    }
}
