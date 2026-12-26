//! **The part store an assembly suite instantiates through** — the
//! `PartResolver` an `InstantiatePart` node reaches its document by
//! (ASM-2A D-3), plus the name an instantiated part's cap faces are
//! spelled with.
//!
//! Suites that instantiate parts each need a resolver, and a resolver
//! over an in-memory map is the same twenty lines every time. One
//! home for it means one place to fix if the trait's shape or the pin
//! rule moves, and one place a reader learns what an assembly suite's
//! substrate is.
//!
//! It is a REAL resolver, not a stub that answers anything: it
//! computes the pin of what it holds and refuses any other pin with
//! [`ResolveFault::NotHeld`], as a store on disk does for a version it
//! never held, so a suite that hands out a stale `DocRef` gets the
//! refusal the shipped door would give it. It keeps one version per
//! id, so replacing a document drops the version it held.

use std::collections::BTreeMap;

use editor_core::{
    CapEnd, DocRef, DocumentId, EntityKind, EvalOptions, PartResolver, ProfileDoc, RecipeNodeId,
    ResolveFailure, ResolveFault, RoleSeg, StableName, content_pin,
};
use geom_core::Tol;

/// An in-memory part store.
#[derive(Debug, Default, Clone)]
pub struct PartStore {
    docs: BTreeMap<DocumentId, ProfileDoc>,
}

impl PartStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes `doc` in, answering the reference an `InstantiatePart`
    /// node names it by: its id, and the pin of the bytes stored.
    pub fn insert(&mut self, doc: ProfileDoc, tol: Tol) -> DocRef {
        let pin = content_pin(&doc, tol).expect("the pin computes");
        let id = doc.id();
        for node in doc.ids() {
            if matches!(
                doc.node(node),
                Some(
                    editor_core::Node::Extrude { .. }
                        | editor_core::Node::Revolve { .. }
                        | editor_core::Node::Tube { .. }
                        | editor_core::Node::HollowTube { .. }
                        | editor_core::Node::Loft { .. }
                )
            ) {
                record_regions(&doc, node);
            }
        }
        self.docs.insert(id, doc);
        DocRef { id, pin }
    }

    /// [`Self::insert`] for a part builder's `(document, body)`, with
    /// `body` placed in the part's world first (A10: the part's product
    /// is its world), answering the reference with the body [`in_part`]
    /// names the part's caps through.
    pub fn insert_part(
        &mut self,
        (doc, body): (ProfileDoc, RecipeNodeId),
        tol: Tol,
    ) -> (DocRef, RecipeNodeId) {
        assert!(
            !is_yield(&doc, body),
            "insert_part places one body; a family part is insert_family_part"
        );
        self.placed_part(doc, body, super::place, tol)
    }

    /// [`Self::insert_part`] for a part whose `body` is a family: the part
    /// is its every member, placed one by one, `{k in xs: place(xs[k])}`
    /// (D10 `[repetition]`), so the host reads it as one multi-solid
    /// body. Panics where `body` is no yield.
    pub fn insert_family_part(
        &mut self,
        (doc, body): (ProfileDoc, RecipeNodeId),
        tol: Tol,
    ) -> (DocRef, RecipeNodeId) {
        assert!(
            is_yield(&doc, body),
            "insert_family_part places a family; one body is insert_part"
        );
        self.placed_part(doc, body, super::place_each, tol)
    }

    fn placed_part(
        &mut self,
        doc: ProfileDoc,
        body: RecipeNodeId,
        place: fn(ProfileDoc, RecipeNodeId) -> (ProfileDoc, RecipeNodeId),
        tol: Tol,
    ) -> (DocRef, RecipeNodeId) {
        let shape = super::body_read(&doc, body.into());
        let (doc, placement) = place(doc, body);
        let read = match shape {
            editor_core::Operand::Output { node, port } => doc.output(node, port),
            _ => doc.output(body, 0),
        }
        .expect("the placed body defines its output");
        record_placement(body, placement, read);
        record_regions(&doc, body);
        (self.insert(doc, tol), body)
    }

    /// The document stored under `id`, as the store holds it.
    pub fn doc(&self, id: DocumentId) -> ProfileDoc {
        self.docs
            .get(&id)
            .expect("the store holds that document")
            .clone()
    }

    /// Writes `doc` over whatever `id` held, WITHOUT minting a new
    /// [`DocRef`] — so every reference taken from the earlier insert
    /// now names bytes whose pin has moved, and [`Self::resolve`]
    /// refuses it. This is how a suite stages a stale reference; the
    /// name says so, because the refusal is the point of the call and
    /// a plain map write does not read that way.
    pub fn replace_without_repinning(&mut self, id: DocumentId, doc: ProfileDoc) {
        self.docs.insert(id, doc);
    }
}

impl PartResolver for PartStore {
    fn resolve(&self, doc_ref: &DocRef, _tol: Tol) -> Result<ProfileDoc, ResolveFailure> {
        let fail = |fault, message: &str| ResolveFailure {
            fault,
            message: message.into(),
        };
        let doc = self
            .docs
            .get(&doc_ref.id)
            .ok_or_else(|| fail(ResolveFault::Unresolved, "no such document"))?;
        let found = content_pin(doc, Tol::witness()).expect("the pin computes");
        if found != doc_ref.pin {
            return Err(fail(ResolveFault::NotHeld, "the version is not held"));
        }
        Ok(doc.clone())
    }
}

/// **Evaluation options that reach parts through `store`** — the one
/// thing a suite changes about `EvalOptions` to instantiate at all.
///
/// **This function is now how the population is reached, and a sweep
/// keyed on `resolver: Some(` no longer finds it.** That grep does not
/// come back short, it comes back CONFIDENTLY WRONG: every hit left in
/// the tree is a deliberate non-member — `asm2a_instantiate`'s
/// seam-refusing store and its `CyclicStore`, `asm_upd_pin_update`'s
/// version shelf, `msolve3_placer_refused`'s shared-`Arc` harness, and
/// `pncad`'s real `Workspace` — so a lane sweeping that shape reads a
/// list of exceptions as the population. Grep for this name instead,
/// beside `impl .*PartResolver for`, and across `crates/*/tests` and
/// not one crate: the copy this unit closed had a seventeenth instance
/// in `viewer`, found only when the sweep was widened.
pub fn with_resolver(store: PartStore) -> EvalOptions {
    EvalOptions {
        resolver: Some(std::sync::Arc::new(store)),
        ..EvalOptions::default()
    }
}

/// The placement [`PartStore::insert_part`] placed each body with, by
/// the body. A node id is the digest of the mint chain it was minted
/// at, and the placement is inserted right after its body, so one body
/// id names one placement id in every document that holds it.
static PLACED: std::sync::Mutex<BTreeMap<RecipeNodeId, (RecipeNodeId, editor_core::VarId)>> =
    std::sync::Mutex::new(BTreeMap::new());

/// The regions a stored part's sweeps are drawn over, start then end:
/// a cap is named over its region, which is a step of the part's own
/// document and none of the host's.
static REGIONS: std::sync::Mutex<BTreeMap<RecipeNodeId, [editor_core::RegionRef; 2]>> =
    std::sync::Mutex::new(BTreeMap::new());

fn record_regions(doc: &ProfileDoc, body: RecipeNodeId) {
    let regions = [CapEnd::Start, CapEnd::End].map(|end| {
        editor_core::test_support::swept_region(doc, body, end, geom_core::Tol::witness())
    });
    REGIONS
        .lock()
        .expect("the region record")
        .insert(body, regions);
}

/// **The role of `body`'s cap at `end`**, `body` a sweep of a part a
/// [`PartStore`] holds.
///
/// # Panics
///
/// If no stored part holds `body` as a sweep.
pub fn part_cap(body: RecipeNodeId, end: CapEnd) -> RoleSeg {
    let regions = REGIONS.lock().expect("the region record");
    let [start, finish] = regions
        .get(&body)
        .unwrap_or_else(|| panic!("{body:?} is no sweep of a part a store holds"));
    RoleSeg::Cap(
        end,
        if end == CapEnd::Start { start } else { finish }.clone(),
    )
}

fn record_placement(body: RecipeNodeId, placement: RecipeNodeId, read: editor_core::VarId) {
    PLACED
        .lock()
        .expect("the placement record")
        .insert(body, (placement, read));
}

/// **The world placement [`PartStore::insert_part`] placed `body`
/// with**: what the part's product names `body`'s entities under.
///
/// # Panics
///
/// If no part stored through [`PartStore::insert_part`] holds `body`.
pub fn placement_of(body: RecipeNodeId) -> RecipeNodeId {
    placed(body).0
}

/// The world placement and the read [`PartStore::insert_part`] placed
/// `body` with.
fn placed(body: RecipeNodeId) -> (RecipeNodeId, editor_core::VarId) {
    *PLACED
        .lock()
        .expect("the placement record")
        .get(&body)
        .unwrap_or_else(|| panic!("{body:?} is no body a part stored with `insert_part` placed"))
}

/// **A part's entity as an instance's copy carries it**: the part's
/// own name, verbatim, and the instance it is read at. A host reads a
/// part's name at the instance whose copy carries it — never at its
/// mint, which is a node of the part's document, not the host's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartName {
    /// The instance whose copy carries the name.
    pub at: RecipeNodeId,
    /// The part's own name.
    pub name: StableName,
}

impl From<PartName> for StableName {
    fn from(part: PartName) -> Self {
        part.name
    }
}

/// The name itself, wherever a reader wants only the name (a table
/// lookup, a comparison with what a product says).
impl std::ops::Deref for PartName {
    type Target = StableName;
    fn deref(&self) -> &StableName {
        &self.name
    }
}

impl PartialEq<StableName> for PartName {
    fn eq(&self, other: &StableName) -> bool {
        self.name == *other
    }
}

impl PartialEq<PartName> for StableName {
    fn eq(&self, other: &PartName) -> bool {
        *self == other.name
    }
}

/// **A cap face of `instance`'s part product**, as the instance's copy
/// carries it: the part's own name for the face — a cap of `body`,
/// which its placement's copy names as `body` does, and the part's
/// product, that one copy, names verbatim ([`PartStore::insert_part`]).
pub fn in_part(instance: RecipeNodeId, body: RecipeNodeId, cap: CapEnd) -> PartName {
    PartName {
        at: instance,
        name: in_world(body, cap),
    }
}

/// **A cap face of a part's product**, as the part names it: the body's
/// own cap, which its placement's copy carries verbatim.
pub fn in_world(body: RecipeNodeId, cap: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![part_cap(body, cap)],
    }
}

/// **A part's own entity `seg` of kind `kind`, as an instance of it
/// carries it**: the body's own name, verbatim through its placement's
/// copy and the instance's.
pub fn in_part_of(
    kind: editor_core::EntityKind,
    instance: RecipeNodeId,
    body: RecipeNodeId,
    seg: editor_core::RoleSeg,
) -> PartName {
    PartName {
        at: instance,
        name: StableName {
            kind,
            node: body,
            path: vec![seg],
        },
    }
}

/// Whether `body`'s read is a yield of `doc`.
fn is_yield(doc: &ProfileDoc, body: RecipeNodeId) -> bool {
    let shape = super::body_read(doc, body.into());
    super::operand_var(doc, &shape).is_some_and(|var| doc.yielding(var).is_some())
}
