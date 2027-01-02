//! Undo as a TREE, walked linearly, over a store's history area.
//!
//! # The invariant this module exists for
//!
//! **Nothing is ever destroyed.** An edit made after an undo mints a
//! SIBLING of the state redo would have reached; the abandoned branch
//! stays in the tree, reachable by id. The chrome above exposes only
//! undo/redo along the current branch, which is the degenerate walk of
//! that tree — the branch picker is future work, and this shape is what
//! makes it additive rather than a rewrite.
//!
//! # What "the current branch" means
//!
//! Every entry remembers which child redo reaches
//! ([`Entry::active_child`]). Undo sets the parent's active child to
//! the entry it left, so undo-then-redo returns where it was; a commit
//! makes the new entry active, so undo-edit-undo-redo returns to the
//! NEW work rather than to the branch the edit walked away from. Both
//! branches remain. A node read from the store redoes to its only
//! child, and to none where it has several.
//!
//! # An entry is ONE USER ACTION, which may be several edits
//!
//! An entry is a history node of the store (ASSEMBLY AQ1): the document,
//! the node it was taken from and the version it reached, named by the
//! hash of those. It holds no edits, so undo steps over a whole action
//! however many edits it applied. An action that reaches the version a
//! sibling already holds reaches that sibling's node.
//!
//! # The history is its store's
//!
//! Every history writes each action's node and state into a history
//! area as it is taken ([`History::commit`]). A history opened from a
//! file ([`History::open`]) writes into its folder's store, so undo
//! reaches across a reopen and unsaved work survives a crash. A history
//! with no folder ([`History::new`]: an untitled session, and every
//! session in the browser) writes into a store of its own held in
//! memory ([`HistoryArea::in_memory`]); a native session's is copied
//! into the folder at its first save. Which it is, the store says
//! ([`History::folder`]). [`History::keep`] is the one write an action
//! makes; a save also sets the cursor ([`History::set_cursor`]) or
//! copies the whole history ([`History::rehome`]). Reopening attaches at
//! the head's node ([`HistoryArea::attach`]).
//!
//! # The history never costs the document
//!
//! The head depends on nothing else (GUI-DESIGN GQ3), so a history that
//! cannot be read or written is said, never refused: a history the
//! folder cannot read opens the head alone, a node file that is not a
//! node is passed over and undo stops at the gap it leaves, and an
//! action the folder cannot keep is kept in the session, unwritten,
//! until a write succeeds ([`HistoryNotice`]).
//!
//! # States are loaded when they are needed
//!
//! The tree is the store's nodes, and the store holds every state; an
//! entry's document is a cache, filled when an action makes it or a
//! step reaches it, so a reopen reads the nodes and only the head's
//! state. Over a store in memory, undo drops the cache of the state it
//! leaves once the store holds it, so the store is the one holder of
//! every state off the path to the cursor. A folder's store can lose
//! its files while the session holds it, so there the session keeps
//! every state it made or read, and a redo does not depend on the
//! folder.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock};

use pncad::document::{ContentPin, Doc, DocumentId, ProfileProgram};
use pncad::geom_core::Tol;
use pncad::workspace::{HistoryArea, HistoryNode, NodeId, Version, WorkspaceError, version_of};

/// **What of a document's history the folder did not read or keep**:
/// said on the status line, and never a refusal of the open or the
/// action that met it.
#[derive(Debug)]
pub enum HistoryNotice {
    /// The folder's history could not be read, so the document opened
    /// with no past and writes no history there until a save does.
    Unread(Box<WorkspaceError>),
    /// Node files passed over at the open, each with its refusal; undo
    /// stops at the gap each leaves.
    Skipped(Vec<WorkspaceError>),
    /// The folder refused this action's history: the action is kept in
    /// the session, and written with the next write that succeeds.
    Unkept(Box<WorkspaceError>),
}

impl core::fmt::Display for HistoryNotice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unread(error) => write!(
                f,
                "history: the folder's history was not read ({error}), so the document opened with no undo past"
            ),
            Self::Skipped(errors) => {
                write!(
                    f,
                    "history: {} node file{} passed over, and undo stops there",
                    errors.len(),
                    if errors.len() == 1 { "" } else { "s" }
                )?;
                if let Some(first) = errors.first() {
                    write!(f, " ({first})")?;
                }
                Ok(())
            }
            Self::Unkept(error) => write!(
                f,
                "history: the folder is not keeping this document's history ({error}); this session keeps it, and writes it at the next write that succeeds"
            ),
        }
    }
}

/// An entry's identity in the history arena.
///
/// An index, deliberately opaque: entries are never removed, so an id
/// stays valid for the history's life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HistoryId(usize);

impl HistoryId {
    /// The arena position, for a caller rendering the tree.
    pub fn index(self) -> usize {
        self.0
    }
}

/// One document state, and where it sits in the tree.
#[derive(Debug)]
pub struct Entry {
    node: HistoryNode,
    name: NodeId,
    parent: Option<HistoryId>,
    doc: OnceLock<Arc<Doc<ProfileProgram>>>,
    children: Vec<HistoryId>,
    active_child: Option<HistoryId>,
}

impl Entry {
    /// The document this state holds, where it is loaded
    /// ([`History::doc_at`] loads it).
    pub fn doc(&self) -> Option<&Doc<ProfileProgram>> {
        self.doc.get().map(Arc::as_ref)
    }

    /// The store's node this state is.
    pub fn node(&self) -> &HistoryNode {
        &self.node
    }

    /// The node's name.
    pub fn name(&self) -> NodeId {
        self.name
    }

    /// The version this state is.
    pub fn pin(&self) -> ContentPin {
        self.node.pin
    }

    /// The state this one was edited from; `None` for a root.
    pub fn parent(&self) -> Option<HistoryId> {
        self.parent
    }

    /// Every state edited from this one, in arena order.
    pub fn children(&self) -> &[HistoryId] {
        &self.children
    }

    /// The child redo reaches from here.
    pub fn active_child(&self) -> Option<HistoryId> {
        self.active_child
    }
}

/// The document's edit history: an arena of states plus a cursor,
/// over a history area: the folder's where it has one, its own in
/// memory otherwise.
#[derive(Debug)]
pub struct History {
    entries: Vec<Entry>,
    current: HistoryId,
    by_name: HashMap<NodeId, HistoryId>,
    id: DocumentId,
    store: HistoryArea,
    /// **The nodes the store holds of the document**, by name, as last
    /// read there ([`Self::look`]) or written: the entries not among
    /// them are the ones [`Self::keep`] owes.
    held: BTreeMap<NodeId, HistoryNode>,
    tol: Tol,
}

/// **A history's every node, copied under an identity into a store**
/// ([`History::rehome`]): written, and taken by [`History::rehomed`]
/// once the save it belongs to has landed.
#[derive(Debug)]
#[must_use = "a rehome is taken once its save lands"]
pub struct Rehome {
    id: DocumentId,
    store: HistoryArea,
    nodes: Vec<(HistoryNode, NodeId)>,
}

impl History {
    /// A history holding one state, `doc`, over a store of its own held
    /// in memory.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Save`] for a document the shared validator
    /// refuses.
    pub fn new(doc: Doc<ProfileProgram>, tol: Tol) -> Result<Self, WorkspaceError> {
        let pin = version_of(&doc, tol)?.pin();
        let mut history = Self::empty(doc.id(), HistoryArea::in_memory(), tol);
        history.current = history.push_root(pin, doc);
        Ok(history)
    }

    /// **The history `store` holds of `head`**, the document a file
    /// holds: every node of its document, the cursor on the node the
    /// head is, and a new root where the store has never seen the head
    /// (written with the first action, or the next save). The notice
    /// says what of the history was not read: `store` itself, the
    /// folder's refusal of its store, or its nodes
    /// ([`HistoryArea::attach`]) open the head alone, over a store in
    /// memory as [`Self::new`]'s ([`HistoryNotice::Unread`]); node
    /// files passed over leave gaps ([`HistoryNotice::Skipped`]).
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Save`] for a head the shared validator
    /// refuses, and nothing the history holds.
    pub fn open(
        store: Result<HistoryArea, WorkspaceError>,
        head: Doc<ProfileProgram>,
        tol: Tol,
    ) -> Result<(Self, Option<HistoryNotice>), WorkspaceError> {
        let id = head.id();
        let pin = version_of(&head, tol)?.pin();
        let read = store.and_then(|store| store.attach(id, pin).map(|attached| (store, attached)));
        let (store, attached) = match read {
            Ok(read) => read,
            Err(error) => {
                let mut history = Self::empty(id, HistoryArea::in_memory(), tol);
                history.current = history.push_root(pin, head);
                return Ok((history, Some(HistoryNotice::Unread(Box::new(error)))));
            }
        };
        let notice =
            (!attached.skipped.is_empty()).then(|| HistoryNotice::Skipped(attached.skipped));
        let mut history = Self::empty(id, store, tol);
        history.read_tree(&attached.nodes);
        history.held = attached.nodes;
        history.current = match attached.at {
            Some(at) => {
                let current = history.by_name[&at];
                history.entries[current.0]
                    .doc
                    .set(Arc::new(head))
                    .unwrap_or_else(|_| unreachable!("no state is loaded yet"));
                current
            }
            None => history.push_root(pin, head),
        };
        // Undo then redo along the path to the head returns to it.
        let path = history.path();
        for step in path.windows(2) {
            history.entries[step[0].0].active_child = Some(step[1]);
        }
        Ok((history, notice))
    }

    fn empty(id: DocumentId, store: HistoryArea, tol: Tol) -> Self {
        Self {
            entries: Vec::new(),
            current: HistoryId(0),
            by_name: HashMap::new(),
            id,
            store,
            held: BTreeMap::new(),
            tol,
        }
    }

    /// Adds `nodes` to the arena, each after its parent: roots by name,
    /// then each node's children by name. A node whose parent the
    /// store does not hold is a root of the arena, its node still
    /// naming the parent: the gap undo stops at ([`Self::undo`]).
    fn read_tree(&mut self, nodes: &BTreeMap<NodeId, HistoryNode>) {
        let mut children: BTreeMap<Option<NodeId>, Vec<NodeId>> = BTreeMap::new();
        for (&name, node) in nodes {
            let parent = node.parent.filter(|p| nodes.contains_key(p));
            children.entry(parent).or_default().push(name);
        }
        let mut stack: Vec<NodeId> = children.get(&None).cloned().unwrap_or_default();
        stack.reverse();
        while let Some(name) = stack.pop() {
            let node = nodes[&name];
            let parent = node.parent.and_then(|p| self.by_name.get(&p).copied());
            self.push(node, name, parent);
            if let Some(kids) = children.get(&Some(name)) {
                stack.extend(kids.iter().rev().copied());
            }
        }
        for entry in &mut self.entries {
            if let [only] = entry.children[..] {
                entry.active_child = Some(only);
            }
        }
    }

    /// Adds an unwritten root holding `doc`, version `pin`.
    fn push_root(&mut self, pin: ContentPin, doc: Doc<ProfileProgram>) -> HistoryId {
        let node = HistoryNode {
            id: self.id,
            parent: None,
            pin,
        };
        let at = self.push(node, node.name(), None);
        let _ = self.entries[at.0].doc.set(Arc::new(doc));
        at
    }

    /// Adds `node`, named `name`, under `parent`, or answers the entry
    /// already holding it.
    fn push(&mut self, node: HistoryNode, name: NodeId, parent: Option<HistoryId>) -> HistoryId {
        if let Some(&at) = self.by_name.get(&name) {
            return at;
        }
        let at = HistoryId(self.entries.len());
        self.entries.push(Entry {
            node,
            name,
            parent,
            doc: OnceLock::new(),
            children: Vec::new(),
            active_child: None,
        });
        if let Some(parent) = parent {
            self.entries[parent.0].children.push(at);
        }
        self.by_name.insert(name, at);
        at
    }

    /// The document every state is of.
    pub fn id(&self) -> DocumentId {
        self.id
    }

    /// The folder whose store this history writes into; `None` for a
    /// history over a store in memory ([`HistoryArea::folder`]).
    pub fn folder(&self) -> Option<&std::path::Path> {
        self.store.folder()
    }

    /// The state the cursor is on.
    pub fn current(&self) -> HistoryId {
        self.current
    }

    /// The document the cursor is on.
    pub fn doc(&self) -> &Doc<ProfileProgram> {
        self.doc_shared()
    }

    /// [`Self::doc`], to share: what is worked out of it and kept in it is
    /// there for whoever else holds it.
    pub fn doc_shared(&self) -> &Arc<Doc<ProfileProgram>> {
        self.entry(self.current)
            .doc
            .get()
            .unwrap_or_else(|| unreachable!("the state the cursor is on is loaded"))
    }

    /// **The document state `at` holds**, loaded from the store where
    /// it is not yet.
    ///
    /// # Errors
    ///
    /// [`HistoryArea::state`]'s refusal for a state the store cannot
    /// serve.
    pub fn doc_at(&self, at: HistoryId) -> Result<&Doc<ProfileProgram>, WorkspaceError> {
        let entry = self.entry(at);
        if let Some(doc) = entry.doc.get() {
            return Ok(doc);
        }
        let doc = self.store.state(self.id, entry.node.pin, self.tol)?;
        Ok(entry.doc.get_or_init(|| Arc::new(doc)))
    }

    /// The root of the tree the cursor is in.
    pub fn root(&self) -> HistoryId {
        let mut at = self.current;
        while let Some(parent) = self.entry(at).parent {
            at = parent;
        }
        at
    }

    /// One entry, by id.
    ///
    /// Ids are arena positions and entries are append-only, so every
    /// id this history minted stays in range for its life; an id from
    /// a different history is a programming error, and indexing says
    /// so at the site rather than answering `None` for a state that
    /// exists somewhere else.
    pub fn entry(&self, id: HistoryId) -> &Entry {
        &self.entries[id.0]
    }

    /// How many states the history holds — the count that must NOT go
    /// down when a sibling is minted.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the history holds no EDIT — one state, and nothing to
    /// undo.
    ///
    /// The name is clippy's (`len_without_is_empty` pairs it with
    /// [`History::len`]) and it fights the arithmetic, because `len`
    /// counts STATES and a history's minimum is one. Read it as "empty
    /// of edits".
    pub fn is_empty(&self) -> bool {
        self.entries.len() <= 1
    }

    /// **Record an action** — the document the last of its edits
    /// produced — as one state, write it into the store, and move the
    /// cursor onto it. A store that refuses the write does not refuse
    /// the action: it is kept here, unwritten, and the notice says so
    /// ([`HistoryNotice::Unkept`]); the next [`Self::keep`] that
    /// succeeds writes it.
    ///
    /// When the cursor already has children this MINTS A SIBLING: the
    /// existing children keep their subtrees, and only the parent's
    /// active child moves. The caller supplies the document `apply`
    /// produced, so this function never re-runs an edit.
    ///
    /// # Errors
    ///
    /// [`WorkspaceError::Save`] for a document the shared validator
    /// refuses; the history is then as it was.
    pub fn commit(
        &mut self,
        doc: Doc<ProfileProgram>,
    ) -> Result<(HistoryId, Option<HistoryNotice>), WorkspaceError> {
        let version = version_of(&doc, self.tol)?;
        let parent = self.current;
        let node = HistoryNode {
            id: self.id,
            parent: Some(self.entry(parent).name),
            pin: version.pin(),
        };
        let at = self.push(node, node.name(), Some(parent));
        let _ = self.entries[at.0].doc.set(Arc::new(doc));
        self.entries[parent.0].active_child = Some(at);
        self.current = at;
        let notice = self
            .keep(Some(&version))
            .err()
            .map(|error| HistoryNotice::Unkept(Box::new(error)));
        Ok((at, notice))
    }

    /// **The one write an action makes**: every entry the store does
    /// not hold yet, each after its parent, its state with it —
    /// `fresh`, where given, is the cursor's.
    ///
    /// # Errors
    ///
    /// The store's refusal; what was written stays, and what was not is
    /// written by the next keep.
    pub fn keep(&mut self, fresh: Option<&Version>) -> Result<(), WorkspaceError> {
        for at in 0..self.entries.len() {
            if self.held.contains_key(&self.entries[at].name) {
                continue;
            }
            let state = match fresh {
                Some(version) if at == self.current.0 => version.clone(),
                _ => match self.state_of(HistoryId(at)) {
                    Ok(state) => state,
                    // The store lost a state this session never read:
                    // nothing holds it to write.
                    Err(_) if self.entries[at].doc.get().is_none() => continue,
                    Err(error) => return Err(error),
                },
            };
            let node = self.entries[at].node;
            let name = self.store.write(&node, &state)?;
            self.held.insert(name, node);
        }
        Ok(())
    }

    /// The version state `at` is: its document's, where loaded, or
    /// the bytes the history's store holds.
    fn state_of(&self, at: HistoryId) -> Result<Version, WorkspaceError> {
        let entry = self.entry(at);
        match entry.doc.get() {
            Some(doc) => version_of(doc, self.tol),
            None => self.store.state_bytes(self.id, entry.node.pin),
        }
    }

    /// **Writes the store's cursor**: the node the cursor is on is the
    /// head's. Written before the head, so a head the write then
    /// refuses leaves a cursor whose node is not the head's, which a
    /// reopen passes over.
    ///
    /// # Errors
    ///
    /// The store's refusal.
    pub fn set_cursor(&self) -> Result<(), WorkspaceError> {
        self.store
            .set_cursor(self.id, self.entry(self.current).name)
    }

    /// **Every node, copied under `id` into `store`**, states with
    /// them, and the cursor: what a save into another folder (`id`
    /// this history's) and a fork (`id` fresh, DI4) write before the
    /// head. The history is unchanged until [`Self::rehomed`] takes the
    /// answer, so a save that then refuses leaves it as it was; the
    /// nodes it wrote stay, as everything a store is given does.
    ///
    /// # Errors
    ///
    /// The refusal of a state this history cannot read, or of the
    /// store.
    pub fn rehome(&self, id: DocumentId, store: HistoryArea) -> Result<Rehome, WorkspaceError> {
        let mut nodes: Vec<(HistoryNode, NodeId)> = Vec::with_capacity(self.entries.len());
        for (at, entry) in self.entries.iter().enumerate() {
            let node = HistoryNode {
                id,
                parent: entry.parent.map(|p| nodes[p.0].1),
                pin: entry.node.pin,
            };
            store.write(&node, &self.state_of(HistoryId(at))?)?;
            nodes.push((node, node.name()));
        }
        store.set_cursor(id, nodes[self.current.0].1)?;
        Ok(Rehome { id, store, nodes })
    }

    /// **Takes a [`Rehome`]** whose save landed: the history is now
    /// the one it wrote, under its identity, in its store. No state
    /// keeps the old identity, so no undo or redo can return the
    /// session to it.
    pub fn rehomed(&mut self, rehome: Rehome) {
        let Rehome { id, store, nodes } = rehome;
        assert_eq!(
            nodes.len(),
            self.entries.len(),
            "a rehome is of this history"
        );
        let forked = id != self.id;
        self.by_name.clear();
        self.held = nodes.iter().map(|&(node, name)| (name, node)).collect();
        for (at, (entry, (node, name))) in self.entries.iter_mut().zip(nodes).enumerate() {
            entry.node = node;
            entry.name = name;
            if forked && let Some(doc) = entry.doc.take() {
                let doc = Arc::unwrap_or_clone(doc).under_identity(id);
                let _ = entry.doc.set(Arc::new(doc));
            }
            self.by_name.insert(name, HistoryId(at));
        }
        self.id = id;
        self.store = store;
    }

    /// Whether the cursor's node has a parent: one to undo to, or a
    /// gap [`Self::undo`] refuses at.
    pub fn can_undo(&self) -> bool {
        self.entry(self.current).node.parent.is_some()
    }

    /// Whether the current state has a branch to redo along.
    pub fn can_redo(&self) -> bool {
        self.entry(self.current).active_child.is_some()
    }

    /// Move the cursor to the parent, remembering the branch left so
    /// redo returns to it. `None` at a root.
    ///
    /// # Errors
    ///
    /// [`HistoryArea::missing_node`] for a parent the store held no
    /// readable node of (a gap), and [`Self::doc_at`]'s for one whose
    /// state it cannot serve; the cursor stays.
    pub fn undo(&mut self) -> Result<Option<HistoryId>, WorkspaceError> {
        let leaving = self.current;
        let entry = self.entry(leaving);
        let Some(parent) = entry.parent else {
            return match (entry.node.parent, self.store.folder()) {
                (Some(gap), Some(_)) => Err(self.store.missing_node(self.id, gap)),
                (Some(_), None) => {
                    unreachable!("a history in memory wrote every node it holds, so leaves no gap")
                }
                (None, _) => Ok(None),
            };
        };
        self.doc_at(parent)?;
        self.entries[parent.0].active_child = Some(leaving);
        self.current = parent;
        if self.store.folder().is_none() && self.held.contains_key(&self.entry(leaving).name) {
            // Off the path to the cursor, and the store in memory holds it.
            self.entries[leaving.0].doc.take();
        }
        Ok(Some(parent))
    }

    /// Move the cursor along the current branch. `None` at a leaf.
    ///
    /// # Errors
    ///
    /// [`Self::doc_at`]'s, for a child the store cannot serve; the
    /// cursor stays.
    pub fn redo(&mut self) -> Result<Option<HistoryId>, WorkspaceError> {
        let Some(child) = self.entry(self.current).active_child else {
            return Ok(None);
        };
        self.doc_at(child)?;
        self.current = child;
        Ok(Some(child))
    }

    /// **Read again which nodes the folder holds**, which another
    /// session on the same file writes too, and files can be lost from:
    /// what [`Self::reopen_reaches`] answers by, the file being version
    /// `head`. A folder that cannot be read holds none, and a node a
    /// reopen would step through to the cursor whose state does not read
    /// is not held. A store in memory is this history's alone.
    pub fn look(&mut self, head: Option<ContentPin>) {
        if self.folder().is_none() {
            return;
        }
        let nodes = self.store.nodes(self.id);
        self.held = nodes.map(|nodes| nodes.held).unwrap_or_default();
        let mut stepped: BTreeMap<NodeId, HistoryNode> = head
            .into_iter()
            .flat_map(|head| self.ways(head))
            .flatten()
            .flatten()
            .map(|name| (name, self.held[&name]))
            .collect();
        stepped.retain(|_, node| self.store.state_bytes(self.id, node.pin).is_err());
        self.held.retain(|name, _| !stepped.contains_key(name));
    }

    /// **Whether opening the file again brings the cursor's state
    /// back**, the file being version `head`: over the nodes the folder
    /// holds ([`Self::look`]), Undo or Redo from the head's node reaches
    /// the cursor's. Redo does not choose between branches after a
    /// reopen ([`Self::read_tree`]), so a state past a fork is not
    /// reached.
    ///
    /// Several nodes can be that version, and which one a reopen
    /// attaches to is the store's to say, so each must reach it.
    pub fn reopen_reaches(&self, head: ContentPin) -> bool {
        let ways = self.ways(head);
        self.folder().is_some() && !ways.is_empty() && ways.iter().all(Option::is_some)
    }

    /// From each node held that is version `head`, the nodes Undo alone
    /// or Redo alone steps to on its way to the cursor's, which is the
    /// last; `None` where neither reaches it.
    fn ways(&self, head: ContentPin) -> Vec<Option<Vec<NodeId>>> {
        let here = self.entry(self.current).name;
        // Each node's only child, and `None` where it has several.
        let mut only: BTreeMap<NodeId, Option<NodeId>> = BTreeMap::new();
        for (&name, node) in &self.held {
            if let Some(parent) = node.parent {
                only.entry(parent)
                    .and_modify(|child| *child = None)
                    .or_insert(Some(name));
            }
        }
        let undone = |at: &NodeId| {
            let parent = self.held.get(at)?.parent?;
            self.held.contains_key(&parent).then_some(parent)
        };
        let redone = |at: &NodeId| only.get(at).copied().flatten();
        let way = |from: NodeId, step: &dyn Fn(&NodeId) -> Option<NodeId>| {
            let steps: Vec<NodeId> = core::iter::successors(Some(from), step).collect();
            let end = steps.iter().position(|&at| at == here)?;
            Some(steps[1..=end].to_vec())
        };
        self.held
            .iter()
            .filter(|(_, node)| node.pin == head)
            .map(|(&from, _)| way(from, &undone).or_else(|| way(from, &redone)))
            .collect()
    }

    /// The states from the root to the cursor, root first.
    pub fn path(&self) -> Vec<HistoryId> {
        let mut path = Vec::new();
        let mut at = Some(self.current);
        while let Some(id) = at {
            path.push(id);
            at = self.entry(id).parent;
        }
        path.reverse();
        path
    }
}
