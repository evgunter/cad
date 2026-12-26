//! The workspace store: a directory of documents, or a store held in
//! memory (`Workspace.in_memory`), the pins that say
//! WHICH VERSION of one, and the references that pair the two.
//!
//! Three vocabularies, and they are deliberately separate. A
//! [`super::doc::Doc`]'s id answers "which part" and survives every
//! edit. A [`ContentPin`] answers "which version of it" — the SHA-256
//! of the document's canonical semantic bytes, so it moves whenever
//! the content does. A [`DocRef`] pairs them, and that pair is what a
//! cross-document reference carries: Cargo.lock semantics, where
//! editing the referenced document never silently retargets the
//! reference — the store keeps every version it is given, and serves
//! the one the reference pins.
//!
//! Identity crosses as the canonical 32 hex digits (`Doc.id`'s own
//! spelling) rather than as an opaque handle class, so the id a
//! caller reads off a document, a save header, or a store listing is
//! one value in one alphabet. A pin does NOT: it is a class, because
//! a pin is compared far more often than it is read, and a bare
//! 64-character string invites the substring comparisons the type
//! forbids.

use std::path::PathBuf;
use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyString};

use crate::errors::ErrorClass;
use crate::py::doc::persist_err;
use crate::py::typed_err;
use crate::tags::workspace_error_tag;
use pncad::document as d;
use pncad::tolerance::Tol;
use pncad::workspace as ws;

/// Parse the canonical 32-hex-digit identity spelling.
///
/// A malformed id is a boundary `ValueError`, the same class of
/// refusal as a string where a `SketchPlane` belongs: there is no
/// kernel refusal to forward, because `DocumentId::parse_hex` answers
/// an `Option`. A WELL-FORMED id the store does not hold refuses at
/// the store's own door (`WorkspaceError`, `variant == "unknown_id"`),
/// which is where that belongs.
pub(super) fn document_id(text: &str) -> PyResult<d::DocumentId> {
    d::DocumentId::parse_hex(text).ok_or_else(|| {
        pyo3::exceptions::PyValueError::new_err(format!(
            "not a document id: {text:?} — an id is exactly 32 lowercase \
             hex digits, the spelling `Doc.id` answers"
        ))
    })
}

/// Raise `WorkspaceError` carrying the refusal's stable tag and the
/// arm's own payload.
///
/// Every attribute is set on every arm, `None` where the arm does not
/// carry it (the `SelectRefusal` posture): a caller reads
/// `err.wanted` without first branching on `err.variant`, and an
/// attribute that is absent rather than `None` would be an
/// `AttributeError` in the middle of error handling.
///
/// The tag comes from [`workspace_error_tag`], which is total over
/// the enum — the map is the store's fact to state, not this raise
/// site's to assume.
fn workspace_err(py: Python<'_>, err: &ws::WorkspaceError) -> PyErr {
    use ws::WorkspaceError as E;
    let path = |p: &PathBuf| -> Py<PyAny> {
        PyString::new(py, &p.display().to_string())
            .unbind()
            .into_any()
    };
    let id = |i: &d::DocumentId| -> Py<PyAny> { PyString::new(py, &i.hex()).unbind().into_any() };
    let pin = |p: &d::ContentPin| -> Py<PyAny> {
        // Materialising the pyclass can only fail if the interpreter
        // is out of memory; a failure there would surface as a
        // different Python error rather than being swallowed.
        Py::new(py, ContentPin(*p))
            .map(|v| v.into_any())
            .unwrap_or_else(|_| py.None())
    };
    let none = || py.None();
    // Field extraction and message rendering are separate: the
    // message is `WorkspaceError`'s own `Display` (real prose,
    // including `NOT_HELD_RECOURSE`), and the payload is these
    // attributes.
    let (p, i, first, second, wanted, found) = match err {
        E::Io { path: at, .. } => (path(at), none(), none(), none(), none(), none()),
        E::DuplicateId {
            id: which,
            first: a,
            second: b,
        } => (none(), id(which), path(a), path(b), none(), none()),
        // The two paths of a SAVE-door duplicate ride the same pair of
        // attributes as the scan's, the claimant first and the
        // contested target second — so error handling reads
        // `first`/`second` for any duplicate-id refusal without first
        // branching on which door raised it. `create`'s own
        // `duplicate_id` already answers a `second` that is not on
        // disk, so "both exist" was never what the pair meant.
        E::SaveWouldDuplicateId {
            id: which,
            existing,
            requested,
        } => (
            none(),
            id(which),
            path(existing),
            path(requested),
            none(),
            none(),
        ),
        E::Header { path: at, .. }
        | E::Load { path: at, .. }
        | E::Pin { path: at, .. }
        | E::SaveTargetNotInStore { path: at }
        | E::StoreFormat { path: at, .. }
        | E::WouldDropHead { path: at, .. } => (path(at), none(), none(), none(), none(), none()),
        E::UnknownId { id: which } | E::Save { id: which, .. } => {
            (none(), id(which), none(), none(), none(), none())
        }
        // The id is the document the target file holds, and `path`
        // that file.
        E::SaveWouldReplaceDocument {
            id: which,
            path: at,
        } => (path(at), id(which), none(), none(), none(), none()),
        // `path` and `found` are the document's head, where it has one.
        E::NotHeld {
            id: which,
            wanted: w,
            head,
        } => match head {
            Some(pncad::workspace::HeadAt { path: at, pin: f }) => {
                (path(at), id(which), none(), none(), pin(w), pin(f))
            }
            None => (none(), id(which), none(), none(), pin(w), none()),
        },
        E::VersionHash { path: at, found: f } => (path(at), none(), none(), none(), none(), pin(f)),
        // `wanted` is the head the save named, `found` the one there.
        E::HeadMoved {
            id: which,
            path: at,
            expected: w,
            found: f,
        } => (
            path(at),
            id(which),
            none(),
            none(),
            pin(w),
            f.as_ref().map_or_else(none, pin),
        ),
        E::RandomnessUnavailable { .. } | E::Update { .. } => {
            (none(), none(), none(), none(), none(), none())
        }
    };
    typed_err(
        py,
        ErrorClass::Workspace,
        err.to_string(),
        &[
            (
                "variant",
                PyString::new(py, workspace_error_tag(err))
                    .unbind()
                    .into_any(),
            ),
            ("path", p),
            ("id", i),
            ("first", first),
            ("second", second),
            ("wanted", wanted),
            ("found", found),
        ],
    )
}

/// A Python hash of a 32-byte digest, from the canonical hex of the
/// digest: its first eight bytes, which are as good a hash as any
/// function of the whole.
fn digest_hash(hex: &str) -> u64 {
    hex.chars().take(16).fold(0, |hash, digit| {
        (hash << 4) | u64::from(digit.to_digit(16).unwrap_or_default())
    })
}

/// A document version's content pin: the SHA-256 of its canonical
/// semantic bytes.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct ContentPin(pub(crate) d::ContentPin);

#[pymethods]
impl ContentPin {
    /// Parse the canonical text form — exactly 64 lowercase hex
    /// digits, anything else a boundary `ValueError`. The strict
    /// spelling is what `hex` emits, so a loose one is a foreign or
    /// tampered value, not data.
    #[new]
    fn new(hex: &str) -> PyResult<Self> {
        d::ContentPin::parse_hex(hex).map(Self).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "not a content pin: {hex:?} — a pin is exactly 64 lowercase \
                 hex digits, the spelling `ContentPin.hex` answers"
            ))
        })
    }

    /// The canonical text form: exactly 64 lowercase hex digits.
    #[getter]
    fn hex(&self) -> String {
        self.0.hex()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __hash__(&self) -> u64 {
        digest_hash(&self.0.hex())
    }

    fn __str__(&self) -> String {
        self.0.hex()
    }

    fn __repr__(&self) -> String {
        format!("ContentPin({:?})", self.0.hex())
    }
}

/// A cross-document reference: which part, and which version of it.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct DocRef(pub(crate) d::DocRef);

#[pymethods]
impl DocRef {
    /// Pair an identity with a pin.
    ///
    /// Nothing here consults a store: a `DocRef` is a VALUE, and
    /// whether any store holds that version is `Workspace.resolve`'s
    /// question. Constructing one that resolves nowhere is legal and
    /// is exactly what a stale reference is.
    #[new]
    fn new(id: &str, pin: &ContentPin) -> PyResult<Self> {
        Ok(Self(d::DocRef {
            id: document_id(id)?,
            pin: pin.0,
        }))
    }

    /// The referenced document's identity, 32 lowercase hex digits.
    #[getter]
    fn id(&self) -> String {
        self.0.id.hex()
    }

    /// The pinned version.
    #[getter]
    fn pin(&self) -> ContentPin {
        ContentPin(self.0.pin)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __hash__(&self) -> u64 {
        (self.0.id.0 as u64) ^ digest_hash(&self.0.pin.hex())
    }

    fn __repr__(&self) -> String {
        // Rust's `Display` abbreviates the pin for prose; a repr is
        // read to reconstruct a value, so it carries both in full.
        format!(
            "DocRef({:?}, ContentPin({:?}))",
            self.0.id.hex(),
            self.0.pin.hex()
        )
    }
}

/// A history node's name: the SHA-256 of the node's bytes.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct HistoryNodeId(ws::NodeId);

#[pymethods]
impl HistoryNodeId {
    /// Parse the canonical text form — exactly 64 lowercase hex
    /// digits, anything else a boundary `ValueError`.
    #[new]
    fn new(hex: &str) -> PyResult<Self> {
        ws::NodeId::parse_hex(hex).map(Self).ok_or_else(|| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "not a history node id: {hex:?} — a node id is exactly 64 lowercase \
                 hex digits, the spelling `HistoryNodeId.hex` answers"
            ))
        })
    }

    /// The canonical text form: exactly 64 lowercase hex digits.
    #[getter]
    fn hex(&self) -> String {
        self.0.hex()
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __hash__(&self) -> u64 {
        digest_hash(&self.0.hex())
    }

    fn __str__(&self) -> String {
        self.0.hex()
    }

    fn __repr__(&self) -> String {
        format!("HistoryNodeId({:?})", self.0.hex())
    }
}

/// One action's place in a document's history: the document, the node
/// it was taken from, and the version it reached.
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
#[derive(Clone, Copy)]
pub(crate) struct HistoryNode(ws::HistoryNode);

#[pymethods]
impl HistoryNode {
    /// The node's own name, the hash of its bytes.
    #[getter]
    fn name(&self) -> HistoryNodeId {
        HistoryNodeId(self.0.name())
    }

    /// The document, 32 lowercase hex digits.
    #[getter]
    fn id(&self) -> String {
        self.0.id.hex()
    }

    /// The node the action was taken from; `None` at a root.
    #[getter]
    fn parent(&self) -> Option<HistoryNodeId> {
        self.0.parent.map(HistoryNodeId)
    }

    /// The version the action reached.
    #[getter]
    fn pin(&self) -> ContentPin {
        ContentPin(self.0.pin)
    }

    fn __eq__(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    fn __hash__(&self) -> u64 {
        HistoryNodeId(self.0.name()).__hash__()
    }

    fn __repr__(&self) -> String {
        let parent = self
            .0
            .parent
            .map_or_else(|| "None".to_owned(), |p| format!("{:?}", p.hex()));
        format!(
            "HistoryNode(name={:?}, parent={parent}, pin={:?})",
            self.0.name().hex(),
            self.0.pin.hex()
        )
    }
}

/// A document's history as the store held it when `Workspace.history`
/// read it: its nodes, the node its head is, and the node files passed
/// over.
#[pyclass(frozen, module = "pncad", skip_from_py_object)]
pub(crate) struct History {
    id: d::DocumentId,
    area: ws::HistoryArea,
    nodes: std::collections::BTreeMap<ws::NodeId, ws::HistoryNode>,
    at: Option<ws::NodeId>,
    skipped: Vec<Py<PyAny>>,
    head_refused: Option<Py<PyAny>>,
}

impl History {
    /// The node `name` names, or a `KeyError` naming it.
    fn held(&self, name: &HistoryNodeId) -> PyResult<ws::HistoryNode> {
        let HistoryNodeId(node) = *name;
        self.nodes.get(&node).copied().ok_or_else(|| {
            pyo3::exceptions::PyKeyError::new_err(format!(
                "document {}'s history holds no node {node}",
                self.id
            ))
        })
    }
}

#[pymethods]
impl History {
    /// The document, 32 lowercase hex digits.
    #[getter]
    fn id(&self) -> String {
        self.id.hex()
    }

    /// Every node the store holds of the document, by name, in name
    /// order.
    fn nodes(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let out = PyDict::new(py);
        for (name, node) in &self.nodes {
            out.set_item(HistoryNodeId(*name), HistoryNode(*node))?;
        }
        Ok(out.unbind())
    }

    /// **The node the document's head is**: the node its cursor names,
    /// where that node is held and pins the head; else the node pinning
    /// the head with the smallest name. `None` where no held node pins
    /// the head, a head the store has never seen, or where the
    /// document has no head. Where the head does not read
    /// (`head_refused`), the held node its cursor names, else `None`.
    #[getter]
    fn at(&self) -> Option<HistoryNodeId> {
        self.at.map(HistoryNodeId)
    }

    /// The refusal of each node file passed over, a `WorkspaceError`
    /// apiece, in name order: a file whose bytes do not hash to its
    /// name (`version_hash`), or that spells no node of this document
    /// (`io`). One bad file costs its node, not the history; an undo
    /// stops at the gap it leaves (`parent`).
    #[getter]
    fn skipped(&self, py: Python<'_>) -> Vec<Py<PyAny>> {
        self.skipped.iter().map(|e| e.clone_ref(py)).collect()
    }

    /// **Why the document's head did not read**, a `WorkspaceError`;
    /// `None` where it read or there is no head. Where it did not, `at`
    /// is the node the document's cursor names, where that node is
    /// held, since which node pins the head cannot be read off it.
    #[getter]
    fn head_refused(&self, py: Python<'_>) -> Option<Py<PyAny>> {
        self.head_refused.as_ref().map(|e| e.clone_ref(py))
    }

    /// The node `name` was taken from, or `None` at a root.
    ///
    /// Raises `KeyError` for a name this history does not hold, and
    /// `WorkspaceError` (`variant == "io"`, `path` the missing node's
    /// file) where the node names a parent the store holds no readable
    /// node under — the gap a skipped file leaves.
    fn parent(&self, py: Python<'_>, name: &HistoryNodeId) -> PyResult<Option<HistoryNode>> {
        let Some(parent) = self.held(name)?.parent else {
            return Ok(None);
        };
        match self.nodes.get(&parent) {
            Some(node) => Ok(Some(HistoryNode(*node))),
            None => Err(workspace_err(py, &self.area.missing_node(self.id, parent))),
        }
    }

    /// The nodes taken from `name`, in name order: a node with two
    /// children is where the history branched.
    ///
    /// Raises `KeyError` for a name this history does not hold.
    fn children(&self, name: &HistoryNodeId) -> PyResult<Vec<HistoryNode>> {
        self.held(name)?;
        Ok(self
            .nodes
            .values()
            .filter(|node| node.parent == Some(name.0))
            .map(|node| HistoryNode(*node))
            .collect())
    }

    /// **The version node `name` reached**, read from the store's
    /// history or versions area through the full door sequence
    /// `resolve` runs. Reports no `last_maintenance`.
    ///
    /// Raises `KeyError` for a name this history does not hold, and
    /// `WorkspaceError`, typed: `io` where neither area holds the
    /// state, `version_hash` where the only file under its name is not
    /// that version, `load` for one that does not load.
    fn state(&self, py: Python<'_>, name: &HistoryNodeId) -> PyResult<super::doc::Doc> {
        let node = self.held(name)?;
        self.area
            .state(self.id, node.pin, Tol::witness())
            .map(|inner| super::doc::Doc {
                inner,
                maintenance: Vec::new(),
                action: None,
            })
            .map_err(|err| workspace_err(py, &err))
    }

    fn __len__(&self) -> usize {
        self.nodes.len()
    }

    fn __repr__(&self) -> String {
        format!("History({:?}, {} nodes)", self.id.hex(), self.nodes.len())
    }
}

/// Which head a save replaces: a `ContentPin`, the head the caller
/// last read, or `"overwrite"`, whatever head is there. Anything else
/// is a boundary `ValueError`.
fn replaces(arg: &Bound<'_, PyAny>) -> PyResult<ws::Replaces> {
    if let Ok(pin) = arg.extract::<ContentPin>() {
        return Ok(ws::Replaces::Head(pin.0));
    }
    if arg
        .extract::<String>()
        .is_ok_and(|text| text == "overwrite")
    {
        return Ok(ws::Replaces::Overwrite);
    }
    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "not a head to replace: {arg} — `replaces` is the ContentPin of the head this save \
         replaces, or \"overwrite\""
    )))
}

/// What a write door does with a pinned version no store holds, from
/// Python's `missing=`: `"refuse"` or `"keep"`, and nothing else.
fn missing(arg: &str) -> PyResult<ws::Missing> {
    match arg {
        "refuse" => Ok(ws::Missing::Refuse),
        "keep" => Ok(ws::Missing::Keep),
        other => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "not what to do with a missing version: {other:?} — where a pinned version is held \
             nowhere, `missing` is \"refuse\" to write nothing, or \"keep\" to save anyway and \
             leave it not held"
        ))),
    }
}

/// The stores a write door may copy a pinned version from, from
/// Python's `from_=`: one `Workspace`, a sequence of them, or `None`
/// for none. Each source's id → head map is a snapshot taken before
/// the target store is borrowed, so a store named as its own source is
/// no borrow conflict; the store behind it is shared, read live.
fn sources(arg: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<ws::Workspace>> {
    let Some(arg) = arg.filter(|arg| !arg.is_none()) else {
        return Ok(Vec::new());
    };
    if let Ok(one) = arg.cast::<Workspace>() {
        return Ok(vec![one.borrow().inner.clone()]);
    }
    let many: Vec<PyRef<'_, Workspace>> = arg.extract().map_err(|_| {
        pyo3::exceptions::PyTypeError::new_err(format!(
            "not a source of versions: {arg} — `from_` is a Workspace or a sequence of them"
        ))
    })?;
    Ok(many.iter().map(|w| w.inner.clone()).collect())
}

/// `sources` as the Rust doors' `from`.
fn as_from(sources: &[ws::Workspace]) -> Vec<&dyn ws::VersionSource> {
    sources
        .iter()
        .map(|s| s as &dyn ws::VersionSource)
        .collect()
}

/// A folder's heads, scanned into an id → path map, and the store
/// beside them that keeps every version it is given — or the same held
/// in memory (`in_memory`). It reads a document's history and writes
/// none: only the viewer's session writes history.
#[pyclass(module = "pncad")]
pub(crate) struct Workspace {
    inner: ws::Workspace,
}

impl Workspace {
    /// This store AS the document seam an evaluation crosses — the
    /// `resolver=` argument of [`super::value::evaluate`].
    ///
    /// A store IS a `PartResolver` (`pncad::workspace`'s own impl), so
    /// nothing is adapted here; what this door adds is a SNAPSHOT.
    /// The kernel wants an owned `Arc<dyn PartResolver>` and the
    /// Python object is mutable through its write doors, so the scan
    /// is copied as of the call: the evaluation resolves against the
    /// store the caller passed, and a `create` made while it runs
    /// cannot change what it already resolved. The copy is the id →
    /// path map, not the documents — bodies are read from the store at
    /// resolve time either way.
    pub(crate) fn resolver(&self) -> Arc<dyn d::PartResolver> {
        Arc::new(self.inner.clone())
    }
}

#[pymethods]
impl Workspace {
    /// Scan `path` for `*.pncad` files and read each one's `id:`
    /// header — never its body, which is the header's whole purpose.
    ///
    /// Everything CLAIMING to be a document must scan clean: a
    /// `.pncad` file with an unreadable header refuses the whole
    /// open, and two files claiming one id refuse naming both
    /// (`variant == "duplicate_id"`, with `first` and `second`).
    /// Non-`.pncad` entries and subdirectories are ignored — they are
    /// not documents.
    ///
    /// Raises `WorkspaceError`, typed.
    #[new]
    fn new(py: Python<'_>, path: &str) -> PyResult<Self> {
        ws::Workspace::open(path)
            .map(|inner| Self { inner })
            .map_err(|err| workspace_err(py, &err))
    }

    /// **An empty store held in memory**: nothing is read from or
    /// written to disk, and its files are spelled as bare names (its
    /// `root` is empty). Every door reads it as it reads a folder's
    /// store, and it can be a source (`from_=`) of a save into one.
    #[staticmethod]
    fn in_memory() -> Self {
        Self {
            inner: ws::Workspace::in_memory(),
        }
    }

    /// The scanned directory; empty for an in-memory store.
    #[getter]
    fn root(&self) -> String {
        self.inner.root().display().to_string()
    }

    /// The scan, as identity → file path. Iteration order is the
    /// store's own: sorted by id, from a path-sorted scan, so it does
    /// not depend on readdir order.
    fn documents(&self, py: Python<'_>) -> PyResult<Py<PyDict>> {
        let out = PyDict::new(py);
        for (id, path) in self.inner.documents() {
            out.set_item(id.hex(), path.display().to_string())?;
        }
        Ok(out.unbind())
    }

    /// Load the version a `DocRef` pins, whatever the document's head,
    /// through the full door sequence `load` runs — validation, replay,
    /// ambient-ε reconciliation. The store serves any version it holds:
    /// every head, and every version a save through this store ever
    /// wrote or pinned.
    ///
    /// A version the store does not hold is a typed refusal
    /// (`variant == "not_held"`, carrying `wanted`, and the head as
    /// `path` and `found` where the document has one), never a silent
    /// retarget: a reference names a VERSION.
    ///
    /// The load's replay runs below the `Doc` wrapper, so the returned
    /// document reports no `last_maintenance` even where the replayed
    /// history's last edit performed some — that reading starts here.
    ///
    /// Raises `WorkspaceError`, typed.
    fn resolve(&self, py: Python<'_>, reference: &DocRef) -> PyResult<super::doc::Doc> {
        let tol = Tol::witness();
        self.inner
            .resolve(&reference.0, tol)
            .map(|inner| super::doc::Doc {
                inner,
                maintenance: Vec::new(),
                action: None,
            })
            .map_err(|err| workspace_err(py, &err))
    }

    /// **The document's head**: the document its file holds, and the
    /// pin it hashes to — the version a reference would move onto, and
    /// the one a save names as the head it replaces (`replaces=`).
    ///
    /// The head is read whole, through the full door sequence
    /// `resolve` runs, and reports no `last_maintenance`.
    ///
    /// Raises `WorkspaceError`, typed: `unknown_id` for an id the scan
    /// never saw, `load` or `pin` for a head that does not read.
    fn head(&self, py: Python<'_>, id: &str) -> PyResult<(super::doc::Doc, ContentPin)> {
        let tol = Tol::witness();
        self.inner
            .head(document_id(id)?, tol)
            .map(|(inner, pin)| {
                (
                    super::doc::Doc {
                        inner,
                        maintenance: Vec::new(),
                        action: None,
                    },
                    ContentPin(pin),
                )
            })
            .map_err(|err| workspace_err(py, &err))
    }

    /// The pin of the document's head: `head(id)[1]`, for the save
    /// that names the head it replaces and wants nothing else.
    ///
    /// Raises `WorkspaceError`, typed, as `head`.
    fn current_pin(&self, py: Python<'_>, id: &str) -> PyResult<ContentPin> {
        let tol = Tol::witness();
        self.inner
            .head(document_id(id)?, tol)
            .map(|(_, pin)| ContentPin(pin))
            .map_err(|err| workspace_err(py, &err))
    }

    /// **Document `id`'s history as the store holds it**, read now: every
    /// node the store holds of it, and the node its head is.
    ///
    /// The nodes are a snapshot of this call; a node's state is read
    /// from the store when `History.state` asks for it, and is the
    /// same bytes whenever it is read, being named by their hash.
    ///
    /// No Python door writes history — the viewer's session writes a
    /// node per action — so a folder only scripts have written holds
    /// none, and its documents' histories are empty.
    ///
    /// The history never costs the head, nor the head the history: a
    /// head that does not read is `History.head_refused`, and the head
    /// attaches at the node its cursor names, where that node is held.
    /// An id with no head whose every node file is passed over reads as
    /// an empty history with `skipped` saying why.
    ///
    /// Raises `WorkspaceError`, typed: `unknown_id` for an id with no
    /// head and no node file, `store_format` for a store this build
    /// does not read, `io` where the nodes or the cursor cannot be read.
    fn history(&self, py: Python<'_>, id: &str) -> PyResult<History> {
        let id = document_id(id)?;
        let err = |e: ws::WorkspaceError| workspace_err(py, &e);
        let area = ws::HistoryArea::over(Arc::clone(self.inner.store())).map_err(err)?;
        let has_head = self.inner.documents().contains_key(&id);
        let head = has_head.then(|| self.inner.head(id, Tol::witness()));
        let (attached, head_refused) = match head {
            Some(Ok((_, pin))) => (area.attach(id, pin).map_err(err)?, None),
            refused => {
                let ws::Nodes { held, skipped } = area.nodes(id).map_err(err)?;
                if refused.is_none() && held.is_empty() && skipped.is_empty() {
                    return Err(err(ws::WorkspaceError::UnknownId { id }));
                }
                let at = match refused {
                    Some(_) => area
                        .cursor(id)
                        .map_err(err)?
                        .filter(|at| held.contains_key(at)),
                    None => None,
                };
                let head_refused = refused
                    .and_then(Result::err)
                    .map(|e| workspace_err(py, &e).into_value(py).into_any());
                let attached = ws::Attached {
                    nodes: held,
                    at,
                    skipped,
                };
                (attached, head_refused)
            }
        };
        let skipped = attached
            .skipped
            .iter()
            .map(|e| workspace_err(py, e).into_value(py).into_any())
            .collect();
        Ok(History {
            id,
            area,
            nodes: attached.nodes,
            at: attached.at,
            skipped,
            head_refused,
        })
    }

    /// Write `doc` into the store as a new file, `{id}.pncad`, and
    /// answer its path.
    ///
    /// The name is a pure function of the identity, so two runs write
    /// the same store. An id the store already holds refuses
    /// (`variant == "duplicate_id"`) and nothing is written. The file
    /// is the document's state, exactly as `Doc.save` writes it, and
    /// the store keeps the version and every version it pins, copying
    /// each one it does not hold from a store `from_` names (one
    /// `Workspace` or a sequence of them, in-memory or a folder's). A
    /// pinned version neither holds refuses (`variant == "not_held"`).
    /// So an assembly is created after its parts, or with the store
    /// that holds them named: created first with none named, it refuses
    /// `not_held` for the first part it pins.
    ///
    /// `missing` is required, and says what to do about such a version:
    /// `"refuse"` writes nothing, and `"keep"` saves anyway. A pinned
    /// version nothing holds is then left not held, as it already was,
    /// and every version the store or a source holds is kept as before.
    ///
    /// Raises `WorkspaceError`, typed.
    #[pyo3(signature = (doc, *, missing, from_ = None))]
    fn create(
        slf: &Bound<'_, Self>,
        doc: &super::doc::Doc,
        missing: &str,
        from_: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let py = slf.py();
        let tol = Tol::witness();
        let sources = self::sources(from_)?;
        let missing = self::missing(missing)?;
        slf.borrow_mut()
            .inner
            .create(&doc.inner, &as_from(&sources), missing, tol)
            .map(|p| p.display().to_string())
            .map_err(|err| workspace_err(py, &err))
    }

    /// Rewrite an EXISTING document's file with `doc`'s current
    /// state, keeping its path, and answer that path.
    ///
    /// This door never creates: an id the scan never saw refuses
    /// (`variant == "unknown_id"`). The identity is unchanged and the
    /// content is not; the head replaced stays in the store, so every
    /// reference by id and every reference by PIN stays valid.
    ///
    /// `replaces` is required: the `ContentPin` of the head this save
    /// replaces (`current_pin(id)` when it was read), or `"overwrite"`.
    /// A head that is not the one named refuses (`variant ==
    /// "head_moved"`, `wanted` the head named and `found` the one
    /// there) and nothing is written.
    ///
    /// `missing` is required, as at `create`: where a pinned version is
    /// held nowhere, `"refuse"` writes nothing and `"keep"` saves
    /// anyway, leaving it not held. `from_` is as `create` reads it.
    ///
    /// Raises `WorkspaceError`, typed.
    #[pyo3(signature = (doc, *, replaces, missing, from_ = None))]
    fn resave(
        slf: &Bound<'_, Self>,
        doc: &super::doc::Doc,
        replaces: &Bound<'_, PyAny>,
        missing: &str,
        from_: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let py = slf.py();
        let tol = Tol::witness();
        let replaces = self::replaces(replaces)?;
        let sources = self::sources(from_)?;
        let missing = self::missing(missing)?;
        slf.borrow_mut()
            .inner
            .resave(&doc.inner, replaces, &as_from(&sources), missing, tol)
            .map(|p| p.display().to_string())
            .map_err(|err| workspace_err(py, &err))
    }

    /// Save `doc` at `target`, a save file of this store, and answer
    /// its path — the ordinary "save at path", the FIRST of the two
    /// acts a save is (ASSEMBLY-DESIGN A4).
    ///
    /// **The identity is kept.** A save says which VERSION of a part
    /// is on disk, never which part it is — so a save beside the
    /// original, which would leave two files claiming one identity,
    /// refuses (`variant == "save_would_duplicate_id"`, with `first`
    /// the file that already claims the id and `second` the file this
    /// save would have written) and NOTHING is written. Without that
    /// refusal the directory would then hold a duplicate, and every
    /// later scan of it would refuse for every document in it. To
    /// write the content as a SECOND part, use
    /// `save_as_new_document`.
    ///
    /// A `target` that is the file of a DIFFERENT document refuses too
    /// (`variant == "save_would_replace_document"`, with `id` the
    /// document that file holds and `path` the file), because the
    /// write would delete that part from the store.
    ///
    /// Otherwise the scan says which act this is: at the id's own
    /// scanned path it is a resave of the head `replaces` names, as
    /// `resave` reads it, and for an unclaimed id it is a create at the
    /// caller's name (`create` forces `{id}.pncad`; this door does not),
    /// which only `"overwrite"` names, there being no head.
    ///
    /// `target` names a file in THIS store: a bare file name, or a
    /// path whose parent is `root`, with the `.pncad` extension.
    /// Anything else refuses (`variant ==
    /// "save_target_not_in_store"`) — a different root is a different
    /// store, and copying a document between stores is not this door.
    ///
    /// `missing` is required, as at `create`: where a pinned version is
    /// held nowhere, `"refuse"` writes nothing and `"keep"` saves
    /// anyway, leaving it not held. `from_` is as `create` reads it.
    ///
    /// Raises `WorkspaceError`, typed.
    #[pyo3(signature = (doc, target, *, replaces, missing, from_ = None))]
    fn save_at(
        slf: &Bound<'_, Self>,
        doc: &super::doc::Doc,
        target: &str,
        replaces: &Bound<'_, PyAny>,
        missing: &str,
        from_: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<String> {
        let py = slf.py();
        let tol = Tol::witness();
        let replaces = self::replaces(replaces)?;
        let sources = self::sources(from_)?;
        let missing = self::missing(missing)?;
        slf.borrow_mut()
            .inner
            .save_at(
                &doc.inner,
                target,
                replaces,
                &as_from(&sources),
                missing,
                tol,
            )
            .map(|p| p.display().to_string())
            .map_err(|err| workspace_err(py, &err))
    }

    /// Save `doc` AS A NEW DOCUMENT — the same content under a fresh
    /// random identity, at `target` (a save file of this store, read as
    /// `save_at` reads it) — and answer `(new id, path)`. The SECOND of the two acts a save is
    /// (ASSEMBLY-DESIGN A4): an explicit fork.
    ///
    /// **The original is untouched**, so every inbound `DocRef`
    /// pinning the old id still resolves to it. That is what a fork
    /// means, and it is why this act is spelled apart from `save_at`
    /// rather than being what a save at a second path silently does.
    ///
    /// The fork's CONTENT PIN equals the original's: the pin's
    /// preimage is `canonical_bytes`, the document's serde form with
    /// the `id` key removed, so the same content under a fresh
    /// identity is detectably the same version. The two save FILES
    /// differ, in the `id:` header line and the snapshot's own id.
    ///
    /// The `doc` passed in is not modified: its identity is the
    /// caller's value and the fresh one is answered here.
    ///
    /// `missing` is required, as at `create`: where a pinned version is
    /// held nowhere, `"refuse"` writes nothing and `"keep"` saves
    /// anyway, leaving it not held. `from_` is as `create` reads it.
    ///
    /// Raises `WorkspaceError`, typed.
    #[pyo3(signature = (doc, target, *, missing, from_ = None))]
    fn save_as_new_document(
        slf: &Bound<'_, Self>,
        doc: &super::doc::Doc,
        target: &str,
        missing: &str,
        from_: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<(String, String)> {
        let py = slf.py();
        let tol = Tol::witness();
        let sources = self::sources(from_)?;
        let missing = self::missing(missing)?;
        slf.borrow_mut()
            .inner
            .save_as_new_document(&doc.inner, target, &as_from(&sources), missing, tol)
            .map(|(id, path)| (id.hex(), path.display().to_string()))
            .map_err(|err| workspace_err(py, &err))
    }

    /// The edits that move every reference to `id` onto the version
    /// the STORE currently holds — `update_references` with the pin
    /// computed from disk.
    ///
    /// **When this reads the store: once, now.** The current pin is
    /// recomputed from the file on disk at this call, and the returned
    /// edits carry it as a literal. Nothing re-reads later: a resave
    /// between this call and the caller's `apply` leaves the applied
    /// pin naming the older version, because the edits are a snapshot
    /// of the store at this instant and not a subscription to it. Nor
    /// does applying them check that the pin resolves — a pin is
    /// recipe data, and whether it resolves is evaluation's question.
    ///
    /// **What it does NOT read: `doc` from the store.** The document
    /// passed here is the caller's in-memory value, and the edits are
    /// computed against ITS reference sites. Passing a document the
    /// store has never seen is legal and normal — a document being
    /// authored has no file yet.
    ///
    /// Pure: nothing is applied and nothing is written. The edits are
    /// `update_references`', one per site and independent of each other.
    ///
    /// Raises `WorkspaceError`, typed. The store's own arms fire when
    /// the id is unknown or its file will not load; the elaboration's
    /// refusal arrives under `variant == "update"` — the store did its
    /// part and the refusal is about the ASSEMBLY (the id is
    /// referenced nowhere, or every site already names that pin).
    fn update_to_store(
        &self,
        py: Python<'_>,
        doc: &super::doc::Doc,
        id: &str,
    ) -> PyResult<Vec<super::doc::DocEdit>> {
        let tol = Tol::witness();
        ws::update_to_store(&doc.inner, document_id(id)?, &self.inner, tol)
            .map(|edits| {
                edits
                    .into_iter()
                    .map(|inner| super::doc::DocEdit { inner })
                    .collect()
            })
            .map_err(|err| workspace_err(py, &err))
    }

    fn __len__(&self) -> usize {
        self.inner.documents().len()
    }

    fn __repr__(&self) -> String {
        let count = self.inner.documents().len();
        match self.inner.store().dir() {
            Some(dir) => format!(
                "Workspace({:?}, {count} documents)",
                dir.display().to_string()
            ),
            None => format!("Workspace.in_memory({count} documents)"),
        }
    }
}

/// Mint a fresh random document identity from OS randomness — the
/// interactive-authoring constructor, and the same door `Doc()` uses.
///
/// Raises `IdentityError` if the OS entropy source refuses. Identity
/// is never defaulted.
#[pyfunction]
pub(crate) fn random_document_id(py: Python<'_>) -> PyResult<String> {
    ws::random_document_id().map(|id| id.hex()).map_err(|err| {
        typed_err(
            py,
            ErrorClass::Identity,
            err.to_string(),
            &[(
                "variant",
                PyString::new(py, workspace_error_tag(&err))
                    .unbind()
                    .into_any(),
            )],
        )
    })
}

/// The document's canonical semantic bytes — what the pin is the
/// SHA-256 of.
///
/// Canonical means what it says: the same document authored two ways
/// serialises to the same bytes, so two callers agree on a pin
/// without agreeing on whitespace. Runs the shared validator first,
/// so an invalid document has no bytes rather than nonsense ones.
///
/// Raises `PersistError`, typed.
#[pyfunction]
pub(crate) fn canonical_bytes(py: Python<'_>, doc: &super::doc::Doc) -> PyResult<Py<PyBytes>> {
    let tol = Tol::witness();
    let bytes = d::canonical_bytes(&doc.inner, tol).map_err(|err| persist_err(py, &err))?;
    Ok(PyBytes::new(py, &bytes).unbind())
}

/// The document's content pin: which VERSION this document is.
///
/// Raises `PersistError`, typed.
#[pyfunction]
pub(crate) fn content_pin(py: Python<'_>, doc: &super::doc::Doc) -> PyResult<ContentPin> {
    let tol = Tol::witness();
    d::content_pin(&doc.inner, tol)
        .map(ContentPin)
        .map_err(|err| persist_err(py, &err))
}

/// Read a save file's identity out of its header alone, without
/// parsing the body — the store's scan door.
///
/// Raises `PersistError`, typed: a missing or malformed header, or a
/// schema too old to carry an id line.
#[pyfunction]
pub(crate) fn header_document_id(py: Python<'_>, text: &str) -> PyResult<String> {
    d::header_document_id(text)
        .map(|id| id.hex())
        .map_err(|err| persist_err(py, &err))
}

/// Register the workspace-store surface on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<ContentPin>()?;
    m.add_class::<DocRef>()?;
    m.add_class::<Workspace>()?;
    m.add_class::<HistoryNodeId>()?;
    m.add_class::<HistoryNode>()?;
    m.add_class::<History>()?;
    m.add_function(wrap_pyfunction!(random_document_id, m)?)?;
    m.add_function(wrap_pyfunction!(canonical_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(content_pin, m)?)?;
    m.add_function(wrap_pyfunction!(header_document_id, m)?)?;
    m.add("NOT_HELD_RECOURSE", ws::NOT_HELD_RECOURSE)?;
    m.add("HEAD_MOVED_RECOURSE", ws::HEAD_MOVED_RECOURSE)?;
    Ok(())
}
