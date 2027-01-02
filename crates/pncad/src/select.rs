//! **Structural selectors, and the name doors they need**.
//!
//! A selection is a set of [`StableName`](editor_core::StableName)s:
//! the naming table, the four whole-body materializers, a pattern
//! language over the SHAPE of a name, the geometric filters that
//! narrow one, and the doors from a name back to geometry.
//!
//! The selector vocabulary is re-exported from `editor_core::names`;
//! it lives beside the role enum it mirrors, which is what
//! makes its exhaustive match a compile-time tripwire when the role
//! enum grows. The façade's job is to make it reachable in one
//! import. The two doors below it — picking (`ray → StableName`) and
//! resolution (`stored name → this run's verdict`) — are here for the
//! same reason: both speak names, so they belong beside the vocabulary
//! rather than one crate deeper. Each is cut to what a consumer
//! actually needs to ask, not to the whole of what `editor-core`
//! exports about the subject; the stanzas below say what was left out
//! and why.
//!
//! Three invariants govern the surface, and each is worked through
//! in [`crate::guide::selecting`] — the page this module's examples
//! live on:
//!
//! 1. **A selector MATERIALIZES.** [`select`] answers as of one
//!    evaluation and hands back a `Vec<StableName>` you store. There
//!    is no live query in a recipe; a stored "all edges" would
//!    silently grow under an upstream edit.
//! 2. **Patterns are structural; geometry is a second stage.**
//!    [`Selector`] speaks role paths only. Geometry is a filter at
//!    the materializer — [`select_where`] over a conjunction of
//!    [`GeomPred`] atoms: EXACT tag reads that cannot refuse, DECIDED
//!    comparisons that are funnel sites and refuse in-band, and KEPT
//!    readings of what the kernel decided when it accepted the body,
//!    which refuse where it kept no answer (`docs/SELECT-DESIGN.md`
//!    §§1-2).
//! 3. **A name answers with values, never keys.** [`face_frame`],
//!    [`edge_frame`], [`vertex_position`] and [`denotation`] speak
//!    names and hand back a [`Pose`] or a count, and
//!    [`face_carrier_kind`] hands back the face's stored
//!    [`SurfaceKind`](crate::prelude::SurfaceKind) tag — a value too, the one "is this face
//!    planar" is a comparison of — with [`edge_carrier_kind`] doing
//!    the same for an edge's [`CurveKind`] tag. [`entity_pose`] answers
//!    with the plane, axis or point a pose definition would read off the
//!    entity, [`entity_pose_beside`] with the flag or pivot one would read
//!    off a face and an entity beside it, and [`entity_measure`] with the number a measure over two
//!    entities would read. Arena keys are
//!    body-lineage-scoped and do not leave `editor-core`; a NURBS
//!    face or edge has no canonical frame, so the frame doors refuse
//!    it rather than nominating one (its kind is still readable).
//!
//! **A name can also be MINTED, not only answered.** A selection that
//! is AUTHORED rather than materialized — a shell's open list, a
//! fillet's frozen selection — is written before any evaluation of
//! the minting node exists, so there is nothing to select against and
//! the name has to be spelled. [`band`], [`band_rim`],
//! [`meridian_vertex`] and [`carried`] are that
//! direction of the vocabulary [`SegPat::tag`] matches in: each
//! mints one [`StableName`](editor_core::StableName) with the
//! [`EntityKind`] its role denotes already fixed.
//!
//! **A name is read in words.** [`leaf_role`] says which entity a
//! name denotes as a person tells it from its neighbours: its role, the
//! feature that made it, and each secondary operand it was joined
//! through (`the end cap of Extrude e548, cut in at Subtract 1669`,
//! `the part above the split of the side wall over loop 0 step 2 of
//! Extrude e548`). [`role_leaf`] is the name
//! the role is read off; a name's own `Display` is these words.
//!
//! **A name also says which node MADE the entity.** [`attribute`]
//! walks a name's carry-through segments — `From`,
//! `Instance` and their siblings — down to the role that minted it,
//! so "which feature is this face's" is answered by the name rather
//! than by whichever node happens to draw the body.

/// A cap's role and its region, read off a document's own recipe: how a
/// suite spells a cap's name without evaluating.
#[cfg(feature = "test-support")]
#[doc(hidden)]
pub use editor_core::test_support::{cap_role, swept_region};

// `NamingError` is in this list by the payload rule `crate::document`
// states: it is what `document::NodeErrorKind::Naming` holds, and the
// emission layer that raises it is this module's. A consumer able to
// match the arm and unable to name what it caught reads the emission
// failure out of prose.
//
// **That placement is the general rule and not a one-name
// exception**, and `EntityKind`, `SplitHalf`, `RimShare` and the
// naming shapes below are the rest of it. `EntityKind` and
// `SplitHalf` are `document::NodeErrorKind`'s payload as well — and
// `PartSelect`'s — and both are the naming-role
// vocabulary this module owns, beside `RoleSeg`, `SegTag` and
// `Denotation`. `RimShare` is on the list for the payload rule alone,
// one level further in: it is the typed discriminant
// `NamingError::SharedRim` carries instead of prose, as each `*Shape`
// is for its variant, so a consumer that cannot name it is back to
// reading the refusal out of its sentence, which is what that payload
// exists to stop. A payload whose vocabulary one of the curated lists
// owns lives on THAT list, spelled once; a payload whose only home is
// the refusal holding it rides its carrier, which is what
// `crate::document`'s `NodeRefusal` does. The cost is one extra `use`
// for a consumer of `pncad::document` alone, and the cost the other
// way is the same name on two lists.
pub use editor_core::{
    At, BoundaryEdge, CONTACT_RECOURSE, CapEnd, Cmp, ContactPair, ContactReach, ContactRefusal,
    CrossingSensesShape, CurveKind, CurveKindSet, Denotation, DisagreeShape, DuplicateName,
    EdgeTurn, EdgeTurnSet, EdgeTurnTo, EntityKind, EntityNamed, GeomPred, InterrogateError,
    JoinShape, KindMismatch, LeafRole, Lean, LeanSet, LeanUnread, LoftFacing, LoftRim, MeridianEnd,
    NameOrigin, NamePat, NameRef, NameTable, NamingError, OffsetIs, OffsetUnread, OpGroup, PartEnd,
    PieceRole, PieceRun, PlacedPart, ProfileEdgeRef, ProfilePieces, ProfileVertexRef, RegionRef,
    RimShare, RimSupport, RolePath, RoleSeg, RunLine, SeamSidesShape, SeamVertexShape,
    SeatingRefusal, SectionCircle, SegPat, SegTag, SelectRefusal, SelectionRead, Selector, Sense,
    ShortTie, Side, SplitHalf, StepId, SurfaceKindSet, TagPat, TurnUnread, UnionNameShape,
    WayShape, all_bodies, all_edges, all_faces, all_vertices, attribute, band, band_rim,
    boundary_corners, carried, denotation, edge_carrier_kind, edge_facing, edge_frame, edge_name,
    entity_measure, entity_pose, entity_pose_beside, face_carrier_kind, face_frame, face_name,
    faces_share_area, family_entity, leaf_role, member_entity, member_table, meridian_vertex,
    one_body, role_leaf, select, select_member, select_where, select_where_member, vertex_position,
};
/// The kernel contact FINDING — "this face pair would verify as this
/// class" — the last part of a vocabulary this list already carried the
/// rest of.
///
/// [`ContactRefusal`] and [`ContactPair`] are above, lifted from
/// `editor_core`, and [`GlueClass`] below; the finding itself is `topo`'s
/// and was reachable only one module hop away. It is what
/// `CensusContact::ConformalPatch` and `CensusContact::FaceFaceTangent`
/// carry, so a caller matching a
/// prelude-curated `ValidationError` down to that arm was binding a
/// value whose type this list did not name — and it is what the flush
/// detector's own vocabulary is built from, since a
/// `FlushFinding` is a finding plus the pair it was found on.
///
/// Its field is already here, which is what makes the stop under it a
/// stop rather than a deferral: a finding is a [`ContactPair`], by
/// composition, carried above.
pub use topo::ContactFinding;
/// **The class a contact claim names** — [`ContactPair`]'s `class`,
/// so a caller matching a contact refusal down to its claim can name
/// the class it holds.
pub use topo::GlueClass;
/// The frame type the geometry doors answer with and its refusal —
/// re-exported from the kernel's read-back module so a façade user
/// names one crate, not two. [`ReadbackError::Dangling`]'s payload is
/// an [`EntityId`](topo::EntityId), carried with the keys.
pub use topo::readback::{CarrierKind, Pose, ReadbackError};

// **Picking: the fourth door onto a name.** The three above answer
// "which entities match this shape" (`select`), "where is this named
// entity" (`face_frame` and friends) and "how many does it denote"
// (`denotation`). This one answers **"what is under this ray"**: the
// hit-test service resolves a ray against tessellated bodies and hands
// back a `StableName`, which is the same currency every door here
// speaks. A picking consumer that had to reach `editor_core` directly
// would be reaching past the seal for a service whose whole public
// answer is a name.
//
// `Ray` is `bvh`'s, re-exported by `editor_core` for exactly this
// reason.
//
// **The raw-assembly lane is NOT carried, and its absence is
// structural twice over.** `MeshPick` stays interior, so a façade
// consumer cannot NAME one; and both raw mints — `MeshPick::build`
// and `PickTarget::new` — now live behind `editor-core`'s
// `test-support` feature, which no consumer's manifest wires onto an
// edge of its own — the claim `scripts/gates/test-features-dev-only.sh`
// holds across every manifest in the repository, and the strongest one
// a feature carries, since a build COMMAND may always ask for a feature
// by name (that gate's header retracted the absolute this sentence used
// to make). So a build of this façade has neither mint. The type is
// carried only because `pick_face`'s signature names it. `NodePick`
// is therefore not merely the door to prefer: it is the only one, here
// and in `editor_core` itself.
//
// **`MeshPickError` is carried and its index is not, and the two
// facts do not pull against each other.** The absence above is about
// CONSTRUCTION: an index a consumer cannot build is a target a
// consumer cannot mis-pair. A refusal is not constructed — it arrives
// as `NodePickError::Index`'s payload, out of a door that is carried
// — and what a curated list owes about a refusal it names is that the
// refusal is MATCHABLE through it. Every other arm of `NodePickError`
// is: `Standing` carries a curated `NodeStanding`, `Tessellate` a
// prelude-curated `TessellateError`, the two the door owns carry a
// `RecipeNodeId` and a `u32`. Carrying the payload alone leaves the
// index unbuildable and closes that one exception. `UnnamedEntity` is
// carried by the same rule: it is what `HitTestError::Unnamed` holds
// and the whole per-slot refusal of `NodePick::patch_names` and
// `boundary_names`, so a slot read through this façade is matchable;
// and `NameLookupError` is those two doors' refusal of the whole call.
pub use editor_core::{
    HitTestError, MeshPickError, NameLookupError, NodePick, NodePickError, PickHit, PickMemo,
    PickTarget, Ray, UnnamedEntity, pick_face,
};

// **The resolution verdict a stored name gets at the next
// evaluation** — the machinery the ratified resolution-failure
// semantics are expressed in. A consumer that stores names (a
// selection, a tool's pick) needs to ask, each run, whether each one
// still denotes something: `resolve` answers `Resolution`, and the
// failure arms carry the typed N5 diagnosis rather than a message.
//
// WHAT THIS SEAL IS, STATED CORRECTLY. The façade's document rule is
// that arena keys — `EntityRef`, `EntityKey`, `Entry` — are not
// nameable through `pncad`, and this list does not name them.
//
// **That is a naming barrier, not a capability barrier, and the
// difference matters.** An earlier version of this comment claimed a
// consumer "cannot store one in its own state"; that is false as
// compiled code. `Resolution::Resolved(r)` binds a value whose type is
// unnameable here, and a generic field — `struct Stash<T>(T)` — stores
// it anyway; the payload derives `PartialEq`, so two arena keys minted
// by two DIFFERENT evaluations can be compared, which is exactly the
// body-lineage-scoped comparison G1's rule exists to forbid. Both
// reviewers of the unit that opened this door demonstrated it with
// compiling code that names only `pncad`.
//
// So what the seal buys is precise and worth having: **no consumer
// reaches an arena key by accident**, because every route to one is a
// deliberate contortion that a reader of the code can see. It does not
// make the reach impossible, and narrowing the payloads' own derives
// to make it so was assessed and declined — `Resolved`'s `PartialEq`
// is `Resolution`'s, which `editor-core`'s own resolution suites
// compare, so removing it is a cascade through the kernel's tests
// rather than a small façade edit. The cheaper narrowing was taken
// instead: `Resolved`, `Tombstone` and `MeshPatchKey` are not carried
// at all, so nothing here names a key-bearing payload as a TYPE.
//
// What is carried is the verdict a consumer that stores names must
// read on every re-evaluation, plus the three types its arms are —
// `ResolutionFailure`, its `ResolveError`, and `ResolveIndeterminate`
// — so that a consumer can branch on WHICH failure it got and not
// only on THAT it failed. `vanished`, `ambiguous` and `node_gone` ask
// for three different repairs, and `target_failed` /
// `target_poisoned` / `target_not_evaluated` name three different
// nodes to look at; without the types those six facts arrive as two
// words and a sentence.
//
// The richer-diagnosis vocabulary underneath them stays interior:
// `Diagnosis`, `Tombstone`, `TieWitness`, `RecipeEditRef` and
// `resolve_with_prior` are the telemetry and key-bearing half, and
// `Resolved` is the arm that holds an `EntityRef` outright. A caller
// BINDS those and branches on the discriminant the arm gives it,
// which is what a curated list owes; nothing here names one as a
// type.
pub use editor_core::{
    AboutReference, ReadEdit, Resolution, ResolutionFailure, ResolveError, ResolveIndeterminate,
    ResolveRefusal, RunCtx, resolve, resolve_underway, stranded_at,
};
