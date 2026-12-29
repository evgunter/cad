//! The hit-test service (G1: `ray → stable ref`, an editor-core
//! service on the mesh back-references and the [`super::hit`]
//! inversion).
//!
//! The chain: [`bvh::Bvh::ray`] over the patches' boxes, then over
//! the candidate patches' per-triangle boxes, merged into one
//! candidate sequence ([`MeshPick`]) → the ray posed inside the session
//! box and carried once into each target's mesh coordinates → each
//! triangle's crossing computed at `f64` as if exact, as a point of
//! the triangle — a convex combination of its corners — with its
//! parameter read off that point ([`ray_triangle`]). **The pick has no
//! graze**: a ray meets a drawn face at every slope, and a slope
//! changes which crossings tie through the band, never whether a face
//! is met. A shallow slope slides a crossing along the ray, inside its
//! plane, so the point's distance from that plane — what every order
//! verdict reads — keeps the rounding of its height → the crossings
//! ordered by the band: two are unordered
//! where either one's point lies within `K·ε` of the other's closed
//! triangle, and the front — the least crossings and everything joined
//! to them through unordered pairs — is answered as one face where it
//! names one and REFUSED with all of them where it names several
//! ([`pick_front`], [`HitTestError::Ambiguous`]) → the answered patch's
//! [`mesh::FacePatch::face`] back-reference →
//! [`super::hit::entity_name`] → [`StableName`]. **No arena key crosses the layer-2/3 boundary as
//! a selection value**: the service's public answer is a name (plus
//! node id, `t`, and hit point) or a typed error; the
//! [`topo::FaceKey`]s live inside the private [`MeshPick`] state and
//! the private winning-triangle lookup. The one stated exception is
//! the [`UnnamedEntity`] BUG report (the payload of
//! [`HitTestError::Unnamed`], and the whole per-entity refusal of the
//! name doors), which carries the unnamed [`EntityRef`] — that is a
//! naming-emission diagnostic for a kernel bug report, never a
//! selection value, and typed beats stringly even there.
//!
//! Every value here is computed as DESIGN `[simple.conditioned]`
//! computes every value: posed well-conditioned where it is decided,
//! then treated as exact, with no rounding charged. What IS kept is
//! determinism — fixed iteration order, an answer that is a function of
//! the crossing SET, no hashing — so the same pick against the same
//! state answers bit-identically.
//!
//! # Where the acceleration state lives, and when it dies
//!
//! [`MeshPick`] is per-mesh state, built once per tessellated mesh and
//! held inside the [`NodePick`] that built it: a consumer reaches an
//! index only by holding that `NodePick`, because a `MeshPick` is
//! minted only inside [`NodePick::build`] — or by the memoised door
//! [`MeshPick::build_with`], which serves each patch's table whole
//! from [`PickMemo`] where the tessellation reused that patch and
//! builds it where it did not — self-contained (it copies the
//! triangle geometry out of the mesh), and valid exactly as long
//! as the mesh it was built from is the one being displayed. A static
//! scene therefore never rebuilds per query. The obvious invalidator
//! is the evaluation epoch: a new [`Evaluation`] means new meshes,
//! so a consumer keys its `NodePick` cache by
//! ([`Evaluation::epoch`], node, body) and drops entries whose epoch
//! is stale — exactly the staleness discipline the epoch exists for.
//! That keying is a CONSUMER obligation this module cannot check;
//! [`NodePick`] below is the door that discharges it by construction.
//!
//! # Provenance: the one confident-wrong-answer lane, and its door
//!
//! Arena keys collide numerically across sibling nodes, so a
//! [`PickTarget`] whose `(node, body)` is not the pair its mesh was
//! tessellated from makes [`pick_face`] invert the hit face's key
//! against the WRONG node's table — a plausible, confidently wrong
//! [`StableName`], not an error ([`PickTarget`]'s contract). The
//! typed door that closes the lane is [`NodePick`]: it fetches the
//! body from the evaluation payload itself (through the same
//! output-body indexing the name tables key by), tessellates and
//! indexes in one call, and hands back the mesh alongside — so the
//! pairing is established by construction and the display mesh and
//! the pick index are the same tessellation.
//!
//! **It is the only door a consumer has.** Raw assembly — a
//! [`MeshPick`] of one's own, declared to be of a document, a node and
//! a body — is the move that makes both halves a claim, so both of its
//! constructors (`MeshPick::build` and `PickTarget::new`) sit behind
//! this crate's `test-support` cargo feature and exist in no build that
//! does not ask for them. What the rows behind that feature measure is
//! written at [`PickTarget`]; what a consumer can hold is a target
//! whose document half [`pick_face`] checks and whose node, body and
//! mesh came from one tessellation.

use crate::say;
use std::collections::HashMap;
use std::sync::Arc;

use bvh::{Aabb, Bvh, Ray};
use geom_core::{Decide, Point3, RigidMotion, Tol};
use mesh::{Mesh, PatchKeys, PatchMemo, StoredPatchId, TessellateError, tessellate_with};
use topo::FaceKey;

use super::hit::{HitTestError, UnnamedEntity, entity_name, lookup};
use crate::eval::{ContentKey, Evaluation, NamingKey, NodeStanding};
use crate::ident::DocumentId;
use crate::names::{EntityKey, EntityRef, StableName};
use crate::node::RecipeNodeId;
use crate::product::node_sources;

/// The pick's two ray queries: the patches, then each patch's triangles.
const PICK_PATCHES: geom_core::k_stats::QuerySite =
    geom_core::k_stats::QuerySite::new("pick_patches", "the mesh patches a pick ray may hit");
const PICK_TRIANGLES: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "pick_triangles",
    "the triangles of a patch a pick ray may hit",
);

/// One triangle of the pick index: its corner geometry, copied out of
/// the mesh's position buffer so the index cannot drift out of sync
/// with a mesh it merely borrowed. Its face is its patch's
/// ([`PickPatch::face`]).
#[derive(Clone, Copy, Debug)]
struct PickTri {
    /// The corners, in the mesh's winding — the exact test's operand.
    corners: [Point3<f64>; 3],
}

/// One patch's pick table: its triangles' corners copied out of the
/// mesh's position buffer, the tree over their boxes, and the hull of
/// those boxes.
///
/// **Everything here is a function of the patch's placed corners and
/// nothing else** — the boxes are each triangle's exact corner hull,
/// the tree is `bvh`'s arena-order build over them, the hull is the
/// fold over them left to right. That is what lets [`PickMemo`] serve
/// the whole table across pictures under
/// [`mesh::StoredPatchId`], which says the placed
/// corners are bit-identical: same corners, same table, with nothing
/// per triangle to recompute or compare. The `Arc` is the memo's
/// handle and this index's, one build.
#[derive(Debug)]
struct PickTable {
    /// The patch's triangles, in emitted order.
    tris: Vec<PickTri>,
    /// Tree over the triangles' exact vertex-hull boxes (tree item `i`
    /// ↔ `tris[i]`).
    tree: Bvh,
    /// The hull of those boxes, folded left to right (fixed
    /// association order) — the patch's box in the top-level tree. A
    /// patch with no triangles is poison: never pruned, and its empty
    /// tree answers nothing.
    hull: Aabb,
}

/// One patch of the pick index: its table, and the two things the
/// table cannot carry because neither is a function of the patch's own
/// geometry — the face it belongs to (an arena key, lineage-scoped)
/// and where its triangles start in the mesh's patch-major order.
#[derive(Clone, Debug)]
struct PickPatch {
    /// The corners, the tree and the hull ([`PickTable`]).
    table: Arc<PickTable>,
    /// The owning face ([`mesh::FacePatch::face`]) — private: this key
    /// never leaves the service.
    face: FaceKey,
    /// The flat position of `table.tris[0]` in the mesh's patch-major
    /// triangle order: the refusal list's coordinate.
    base: usize,
}

impl PickTable {
    /// The table of the patch at position `pi`: one box per triangle
    /// (the exact hull of its three corners — a triangle is inside its
    /// corners' hull, so no padding is needed; the ray query's own
    /// conservative slab test supplies the rounding margin), the tree
    /// over those boxes, and their hull.
    ///
    /// A NaN position poisons its triangle's box, which the tree then
    /// never prunes (fail-safe); the exact ray test refuses NaN
    /// triangles, so poisoned geometry is un-hittable but never
    /// silently un-pruned.
    ///
    /// # Errors
    ///
    /// [`MeshPickError::PositionOutOfRange`] when a triangle indexes
    /// outside [`Mesh::positions`] — corrupt input, never skipped.
    fn build(mesh: &Mesh, pi: usize, patch: &mesh::FacePatch) -> Result<Self, MeshPickError> {
        let mut tris = Vec::with_capacity(patch.triangles.len());
        let mut boxes = Vec::with_capacity(patch.triangles.len());
        for (ti, tri) in patch.triangles.iter().enumerate() {
            let mut corners = [Point3::new(0.0, 0.0, 0.0); 3];
            for (slot, &index) in corners.iter_mut().zip(tri) {
                *slot = *mesh.positions.get(index as usize).ok_or(
                    MeshPickError::PositionOutOfRange {
                        patch: pi,
                        triangle: ti,
                        index,
                    },
                )?;
            }
            // `from_points` is `None` only for an empty iterator;
            // three points always yield a box. The unreachable arm
            // degrades to poison — never pruned — rather than a
            // panic (fail-safe direction).
            boxes.push(Aabb::from_points(corners).unwrap_or_else(Aabb::poison));
            tris.push(PickTri { corners });
        }
        let hull = boxes
            .iter()
            .fold(None::<Aabb>, |acc, b| Some(acc.map_or(*b, |a| a.hull(b))))
            .unwrap_or_else(Aabb::poison);
        Ok(Self {
            tree: Bvh::build(&boxes),
            tris,
            hull,
        })
    }
}

/// Typed failure of the index build ([`MeshPick::build_every_table`]),
/// reached by a consumer as [`NodePickError::Index`] (closed; no
/// silent lanes).
///
/// Deliberately arena-key-free: the offending site is named by patch
/// position and triangle position within the mesh value, which is the
/// vocabulary a layer-3 consumer holding that mesh can act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshPickError {
    /// A triangle indexes outside the mesh's position buffer — the
    /// mesh violates its own invariant (corrupt input, surfaced rather
    /// than skipped).
    PositionOutOfRange {
        /// Position of the offending patch in [`Mesh::patches`].
        patch: usize,
        /// Position of the offending triangle within that patch.
        triangle: usize,
        /// The out-of-range position index.
        index: u32,
    },
}

// The human-readable rendering: the one arm states the PROBLEM in the
// type's own arena-key-free vocabulary — patch position, triangle
// position, the out-of-range index — and calls the violation what it
// is: a mesh that breaks its own invariant is corrupt input to report,
// never geometry to guess at.
impl core::fmt::Display for MeshPickError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PositionOutOfRange {
                patch,
                triangle,
                index,
            } => write!(
                f,
                "pick index: triangle {triangle} of patch {patch} references position {index}, \
                 outside the mesh's position buffer — the mesh violates its own invariant, so \
                 this is corrupt input, surfaced rather than skipped"
            ),
        }
    }
}

impl core::error::Error for MeshPickError {}

/// The per-mesh picking acceleration state (module docs: consumer-
/// held, epoch-invalidated): **two levels of tree**. One [`Bvh`] per
/// patch over that patch's triangles, and one top-level [`Bvh`] over
/// the patches' boxes, in [`Mesh::patches`] order (face arena order).
///
/// Triangles are addressed patch-major in patch order, triangles
/// within a patch in their emitted order — the **flat order** the
/// refusal's list below is stated in ([`PickPatch::base`] plus the
/// position within the patch).
///
/// # Why the two-level query answers exactly as one tree over every
/// triangle would
///
/// A pick is a function of the candidate SET: each candidate's
/// crossing ([`ray_triangle`]) reads the ray and the triangle and
/// nothing else, and the box cull skips only candidates the band rule
/// cannot keep ([`pick_front`]). What the order otherwise decides is
/// the WORK — which candidates are tested before the cull fires — so
/// [`MeshPick::candidates`] reproduces the single-tree sequence
/// verbatim, and the two-level index costs what one tree would:
///
/// - **Same set.** `bvh`'s contract: a query's candidates are a
///   function of the item boxes alone, independent of tree shape, and
///   an item is a candidate iff its own box passes [`Ray::slab_enter`].
///   That test is monotone in the box — every per-axis endpoint is a
///   correctly rounded subtraction then division, so a box's slab
///   interval contains that of any box it contains — hence a
///   triangle whose box passes has a patch box that passes: the top
///   level never prunes a patch holding a single-tree candidate, and
///   within a candidate patch the per-triangle test is the same test
///   on the same box. (The one seam is `slab_t`'s exact recompute of
///   an OVERFLOWED subtraction, which can disagree with the direct
///   formula by ~2 ULP; it is reached only when a bound and the ray
///   origin differ by more than `f64::MAX`, which no mesh does.)
/// - **Same values.** Each candidate's `t_enter` is the same function
///   of the same triangle box.
/// - **Same order.** The merged list is sorted by
///   `(t_enter under total_cmp, flat position)`, the single tree's
///   documented order.
///
/// So the walk in [`pick_front`] sees the sequence one tree over all
/// the triangles would give it, and answers bit-identically — the
/// invariant `viewer`'s `index_memo` differential pins against a
/// single-level reference that tests every candidate, the tied rows
/// included.
///
/// # The two doors, and why they answer the same index
///
/// [`MeshPick::build_every_table`] builds every patch's [`PickTable`];
/// [`MeshPick::build_with`] serves the tables [`PickMemo`] holds for
/// the patches this tessellation reused and builds the rest. The
/// second answers table for table and tree for tree what the first
/// would — a table is a function of its patch's placed corners alone,
/// and the memo's key says those corners are bit-identical — which is
/// the row the same differential asserts after every landing.
///
/// Interior (the pncad façade does not carry it): a raw index a hand-built
/// `PickTarget` needs, so `NodePick` stays the only door to a pick.
#[derive(Debug, Clone)]
pub struct MeshPick {
    /// Tree over the patches' boxes (item `i` ↔ `patches[i]`); a patch
    /// with no triangles carries the poison box, so it is never pruned
    /// and its empty tree answers nothing.
    top: Bvh,
    /// The patches, in [`Mesh::patches`] order.
    patches: Vec<PickPatch>,
}

/// One merged candidate of [`MeshPick::candidates`].
#[derive(Clone, Copy, Debug)]
struct Candidate {
    /// The triangle box's conservative entry parameter
    /// ([`bvh::RayCandidate::t_enter`]).
    t_enter: f64,
    /// Flat position (patch-major) — the refusal list's coordinate.
    flat: usize,
    /// Position in [`MeshPick::patches`].
    patch: usize,
    /// Position in that patch's `tris`.
    tri: usize,
}

impl MeshPick {
    /// The raw index door — **test support**: it exists only in a build
    /// that asks for this crate's `test-support` feature. The body is
    /// [`MeshPick::build_every_table`]'s, which is where what it builds
    /// and what it refuses are written; this door only makes it
    /// nameable from outside the crate.
    ///
    /// A `MeshPick` is the pairing's other half: the index a
    /// [`PickTarget`] is built over. A consumer reaches one through
    /// [`NodePick`], which tessellates and indexes in one call so that
    /// the index and the `(document, node, body)` it is offered under
    /// come from one evaluation. Building one BY HAND is the move that
    /// makes a target's declaration a claim, so it is a fixture door,
    /// and [`MeshPick::build_every_table`] — the same body,
    /// crate-private — is what [`NodePick::build`] calls.
    ///
    /// **Not `#[doc(hidden)]`, and that has a cost.**
    /// `scripts/doc-gate.sh` renders this crate at `--all-features`, so
    /// in the rendered docs this mint sits among the public API with
    /// nothing marking it but the paragraphs above. The trade is
    /// deliberate: a hidden door is one a reader cannot find, and what
    /// keeps a consumer out is the feature gate rather than the docs —
    /// nothing written against this name compiles unless the build asks
    /// for the feature.
    ///
    /// # Errors
    ///
    /// As [`MeshPick::build_every_table`].
    #[cfg(any(test, feature = "test-support"))]
    pub fn build(mesh: &Mesh) -> Result<Self, MeshPickError> {
        Self::build_every_table(mesh)
    }

    /// Builds the index from a tessellated mesh: a [`PickTable`] per
    /// patch — corners, per-triangle boxes, tree, hull — and the
    /// top-level tree over the patches' hulls. Every table is built
    /// here; the memoised form is [`MeshPick::build_with`].
    ///
    /// Crate-private in every build: [`NodePick::build`] calls it
    /// after tessellating, which is how a consumer reaches an index
    /// without ever holding one. `MeshPick::build` is the same body
    /// under the `test-support` feature.
    ///
    /// # Errors
    ///
    /// [`MeshPickError::PositionOutOfRange`] when a triangle indexes
    /// outside [`Mesh::positions`] — corrupt input, never skipped.
    pub(crate) fn build_every_table(mesh: &Mesh) -> Result<Self, MeshPickError> {
        Self::assemble(mesh, |pi, patch| {
            Ok(Arc::new(PickTable::build(mesh, pi, patch)?))
        })
    }

    /// [`MeshPick::build_every_table`] over `memo`'s per-patch tables: the patch at
    /// position `i` is served the table the memo holds under the memo
    /// entry `keys` reports for it, and builds (and stores) one
    /// otherwise. Nothing per triangle runs on a served patch — no
    /// corner copy, no box, no tree — because the entry identity says
    /// the placed corners are the stored ones' bit for bit
    /// ([`mesh::StoredPatchId`]). The top-level
    /// tree is built every time. The index is the same, table for
    /// table and tree for tree, as [`MeshPick::build_every_table`]'s
    /// ([`PickMemo`]'s table level).
    ///
    /// `keys` is the tessellation's, one row per patch in the same
    /// order. Both come from one `tessellate_with`, which emits one
    /// patch and one row per face, so a count mismatch is a state only
    /// a kernel bug reaches: it panics (D9 — a bug announces itself),
    /// in every build.
    ///
    /// # Errors
    ///
    /// As [`MeshPick::build_every_table`].
    pub(crate) fn build_with(
        mesh: &Mesh,
        keys: &PatchKeys,
        memo: &mut PickMemo,
    ) -> Result<Self, MeshPickError> {
        if keys.len() != mesh.patches.len() {
            unreachable!(
                "pick index: {} keys for {} patches — a tessellation carries one key per face",
                keys.len(),
                mesh.patches.len()
            );
        }
        memo.open();
        Self::assemble(mesh, |pi, patch| {
            memo.table(keys.stored(pi), patch.triangles.len(), || {
                PickTable::build(mesh, pi, patch)
            })
        })
    }

    /// The walk both doors share: per patch, `table_for(patch
    /// position, patch)`, then the top-level tree over the tables'
    /// hulls.
    ///
    /// The walk itself is O(#patches): a patch's triangles are touched
    /// only inside [`PickTable::build`], which the memoised door calls
    /// only on a miss.
    fn assemble(
        mesh: &Mesh,
        mut table_for: impl FnMut(usize, &mesh::FacePatch) -> Result<Arc<PickTable>, MeshPickError>,
    ) -> Result<Self, MeshPickError> {
        let mut patches = Vec::with_capacity(mesh.patches.len());
        let mut hulls = Vec::with_capacity(mesh.patches.len());
        let mut base = 0;
        for (pi, patch) in mesh.patches.iter().enumerate() {
            let table = table_for(pi, patch)?;
            hulls.push(table.hull);
            patches.push(PickPatch {
                table,
                face: patch.face,
                base,
            });
            base += patch.triangles.len();
        }
        Ok(Self {
            top: Bvh::build(&hulls),
            patches,
        })
    }

    /// The ray's candidates, in the single-tree order (type docs): the
    /// top level's candidate patches, each patch's candidate
    /// triangles, merged and sorted by `(t_enter, flat position)`.
    fn candidates(&self, ray: &Ray) -> Vec<Candidate> {
        let mut out = Vec::new();
        for pc in self.top.ray(PICK_PATCHES, ray) {
            let Some(patch) = self.patches.get(pc.item) else {
                // Unreachable: the top level was built over exactly
                // `patches`.
                continue;
            };
            out.extend(
                patch
                    .table
                    .tree
                    .ray(PICK_TRIANGLES, ray)
                    .into_iter()
                    .map(|c| Candidate {
                        t_enter: c.t_enter,
                        flat: patch.base + c.item,
                        patch: pc.item,
                        tri: c.item,
                    }),
            );
        }
        // Flat positions are distinct, so the key is a strict total
        // order and the sort is a permutation with no ties to break.
        out.sort_unstable_by(|a, b| a.t_enter.total_cmp(&b.t_enter).then(a.flat.cmp(&b.flat)));
        out
    }

    /// The triangle at a candidate, with its patch's face.
    fn triangle(&self, cand: &Candidate) -> Option<(&PickTri, FaceKey)> {
        let patch = self.patches.get(cand.patch)?;
        Some((patch.table.tris.get(cand.tri)?, patch.face))
    }
}

/// One displayed mesh offered to a pick: which document and which
/// node/body the mesh renders, and its prebuilt index.
///
/// # Every half a consumer can reach is paired by construction (DI3, A2a)
///
/// [`NodePick::target`] is the only mint a consumer can reach, and it
/// takes nothing: the document, the node, the body and the mesh index
/// all come from the one tessellation [`NodePick::build`] performed, so
/// there is nothing for a caller to declare and nothing to declare
/// wrongly. The stamp matters because node ids are minted per document:
/// a twin recipe's evaluation satisfies every standing check and
/// answers every name lookup, about other geometry. So [`pick_face`]
/// refuses an evaluation of any OTHER document before it reads a
/// triangle — the one predicate every pairing door shares — and that
/// refusal is a statement about the TYPE, because every target a
/// consumer can mint carries a stamp it did not choose.
///
/// The fields are private, so a minted target cannot be taken apart and
/// re-stamped, and neither [`NodePick`] nor this type hands its
/// `MeshPick` out; a forged half would need a mesh index the forger
/// built, and the door that builds one is test support (below).
///
/// # The raw mint is TEST SUPPORT
///
/// `PickTarget::new` — the caller supplies a [`MeshPick`] of its own
/// and DECLARES which document, node and body it is of — exists only
/// under this crate's `test-support` feature, on a dev-dependency edge
/// no consumer's build graph carries. On that path every half is a
/// claim: the node half cannot be checked even in principle (arena keys
/// collide numerically across sibling nodes OF ONE DOCUMENT, so
/// [`pick_face`] resolves the hit triangle's face key against the wrong
/// node's table and answers a **plausible, confidently wrong name** —
/// the failure a selection consumer cannot detect, same convention
/// family as [`super::MeshPatchKey`]), and the document half is checked
/// against the handed evaluation rather than against the mesh, so a
/// caller that declares one document's mesh to be of another is taken
/// at its word. That is the whole of issue #1098's raw-assembly class,
/// and it is now closed AT THE API rather than documented: the class
/// lives where the feature does, which is the rows that measure it
/// (`edit_pair_apply_names::a_raw_target_is_a_claim_in_every_half` for
/// the document half, the ignored witness
/// `gui1_pick_r2::a_mesh_paired_with_the_wrong_node_does_not_answer_a_name`
/// for the node half) and the rows that need a mesh no tessellation
/// produces or a node [`NodePick::build`] refuses.
///
/// Re-stamping a minted target is a compile error, which is what makes
/// the paragraphs above a statement about the type rather than about
/// its callers:
///
/// ```compile_fail,E0451
/// use editor_core::{DocumentId, PickTarget};
/// fn forge<'a>(honest: PickTarget<'a>, other: DocumentId) -> PickTarget<'a> {
///     PickTarget { document: other, ..honest }
/// }
/// ```
///
/// `Debug` dumps the whole target, the mesh index included, which is
/// how a row compares two indexes table for table without a door that
/// hands the index itself out (one that did would re-open the mint
/// above).
#[derive(Clone, Copy, Debug)]
pub struct PickTarget<'a> {
    /// The document whose evaluation produced the displayed body —
    /// the half [`pick_face`] checks against the handed evaluation.
    document: DocumentId,
    /// The node whose evaluation produced the displayed body.
    node: RecipeNodeId,
    /// The output body index within that node's value.
    body: u32,
    /// The body's mesh index ([`MeshPick::build_every_table`]).
    pick: &'a MeshPick,
    /// **The map the mesh is drawn under**: the body's frame (D10
    /// `[placement.frame]`; the mesh is in the body's own coordinates),
    /// composed, once [`PickTarget::drawn`], with the map the picture
    /// puts the node under. `None` for a mesh in the coordinates the
    /// ray is in.
    map: Option<RigidMotion<f64>>,
    /// Whether the target says where the picture draws it
    /// ([`PickTarget::drawn`]): its coordinates are then the picture's,
    /// not its space's.
    drawn: bool,
}

impl<'a> PickTarget<'a> {
    /// **This target as the picture draws it**: under `display`, the
    /// map the picture puts its node under (a free-move frame, a
    /// placement draft's carry, composed by the picture), after the
    /// body's own frame; `None` for no such map. A drawn target is read
    /// in the picture's coordinates, so drawn targets of several spaces
    /// answer one call ([`pick_front`]).
    #[must_use]
    pub fn drawn(self, display: Option<RigidMotion<f64>>) -> Self {
        let map = match (display, self.map) {
            (None, map) => map,
            (Some(display), None) => Some(display),
            (Some(display), Some(map)) => Some(map.carried_by(display)),
        };
        Self {
            map,
            drawn: true,
            ..self
        }
    }

    /// **`ray` carried into the coordinates this target's mesh is in**,
    /// through the inverse of the map it is drawn under: the one carry
    /// a pick makes per target, of the ray [`posed_in_box`] poses. An
    /// affine map keeps a ray's parameter.
    #[must_use]
    pub fn ray_in_frame(&self, ray: &Ray) -> Ray {
        self.map.map_or(*ray, |map| {
            let back = map.to_affine().inverse();
            Ray {
                origin: back.transform_point(ray.origin),
                dir: back.transform_vec(ray.dir),
            }
        })
    }

    /// **How far along `ray` it first meets this target**, in the ray's
    /// own parameter; `None` where it does not. Nothing is named, so no
    /// evaluation is asked: it answers for a body whose node has no value
    /// any more, whose last tessellation is still drawn.
    #[must_use]
    pub fn met_at(&self, ray: &Ray) -> Option<f64> {
        let (posed, t0) = posed_in_box(ray);
        let ray = self.ray_in_frame(&posed);
        (self.pick.candidates(&ray).iter())
            .filter_map(|cand| crossed(&ray, &self.pick.triangle(cand)?.0.corners, -t0))
            .map(|(t, _)| t0 + t)
            .min_by(f64::total_cmp)
    }

    /// A point of this target's mesh, where it is drawn.
    #[must_use]
    pub fn drawn_at(&self, point: Point3<f64>) -> Point3<f64> {
        self.map.map_or(point, |map| map.transform_point(point))
    }

    /// A point where it is drawn, in this target's mesh coordinates.
    fn in_mesh(&self, point: Point3<f64>) -> Point3<f64> {
        self.map.map_or(point, |map| {
            map.to_affine().inverse().transform_point(point)
        })
    }

    /// A target assembled BY HAND from a mesh index the caller built —
    /// **test support**: it exists only in a build that asks for this
    /// crate's `test-support` feature, which is what makes the rest of
    /// this type's contract a statement about the type.
    ///
    /// **Not `#[doc(hidden)]`, and that has a cost.**
    /// `scripts/doc-gate.sh` renders this crate at `--all-features`, so
    /// in the rendered docs this mint sits among the public API with
    /// nothing marking it but this paragraph and the one above. The
    /// trade is deliberate: a hidden door is one a reader cannot find,
    /// and what keeps a consumer out is the feature gate rather than
    /// the docs — nothing written against this name compiles unless the
    /// build asks for the feature.
    ///
    /// The document half is not an argument — it is read off `eval`,
    /// the evaluation `pick`'s mesh is claimed to have been
    /// tessellated from — so not even a row can name a document it has
    /// no evaluation of. Everything else is the caller's word: which
    /// node, which body, and which mesh the index was built over. What
    /// that is worth is this type's docs.
    ///
    /// What it exists for is the rows [`NodePick`] cannot express: a
    /// mesh scaled by hand so a ray oracle runs in exact integers, a
    /// target naming a node whose value failed or is absent (which
    /// [`NodePick::build`] refuses, and so mints nothing for), and the
    /// two witnesses of the raw-assembly class itself.
    #[cfg(any(test, feature = "test-support"))]
    pub fn new<T: Decide + topo::AtRestPolicy>(
        eval: &Evaluation<T>,
        node: RecipeNodeId,
        body: u32,
        pick: &'a MeshPick,
    ) -> Self {
        Self {
            document: eval.document,
            node,
            body,
            pick,
            map: None,
            drawn: false,
        }
    }
}

/// Typed failure of [`NodePick::build`] (closed; no silent lanes).
#[derive(Debug, Clone, PartialEq)]
pub enum NodePickError {
    /// The node has no value in this evaluation, so there is no body
    /// to index.
    Standing(NodeStanding),
    /// The node's value denotes no output body at all (pose,
    /// profile, declarations, mate).
    NotABody {
        /// The non-body node.
        node: RecipeNodeId,
    },
    /// The node's value has no output body at this index (out of
    /// range, an empty boolean, or an empty split side).
    NoSuchBody {
        /// The queried node.
        node: RecipeNodeId,
        /// The absent output-body index.
        body: u32,
    },
    /// Tessellation refused — the kernel's typed error, unaltered.
    Tessellate(TessellateError),
    /// The tessellated mesh failed indexing (corrupt back-references).
    Index(MeshPickError),
}

// The human-readable rendering (LIB-DOORS F6 shape): the two arms this
// door owns state the PROBLEM in the pick-build vocabulary — which
// node, and why its payload offers no body to index — and keep the
// two payload distinctions the enum draws ("never draws" vs "draws
// nothing today"). `Standing` puts this door's prefix on the
// standing's own sentence; `Tessellate`/`Index` FORWARD their
// payload's `Display` verbatim, each carrying its own door's words,
// prefix included.
impl crate::spoken::Say for NodePickError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Standing(standing) => {
                say!(f, "pick: ", crate::spoken::Said(standing, by))
            }
            Self::NotABody { node } => say!(
                f,
                "pick: ",
                by.node(*node),
                format_args!(
                    "'s value is not body-denoting (a pose, profile, declaration, or \
                 mate), so there is nothing to tessellate and index. {}",
                    crate::sentence::Recourse("offer a body-producing node instead")
                )
            ),
            Self::NoSuchBody { node, body } => say!(
                f,
                "pick: ",
                by.node(*node),
                format_args!(
                    "'s value has no output body at index {body} — the index is stale, or \
                 that body is currently empty (an annihilated boolean, an empty split side)"
                )
            ),
            // The tessellator reads the body at rest.
            Self::Tessellate(error) => {
                // reads-at: at_rest — the tessellator reads the body at rest
                write!(f, "{}", error.render(geom_brep::recourse::Reading::AtRest))
            }
            Self::Index(error) => write!(f, "{error}"),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for NodePickError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl NodePickError {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]). The door
    /// reads an evaluation alone, so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for NodePickError {}

/// The node's standing, at the door that needed its body.
impl From<NodeStanding> for NodePickError {
    fn from(standing: NodeStanding) -> Self {
        Self::Standing(standing)
    }
}

/// **Why [`NodePick::patch_names`] or [`NodePick::boundary_names`]
/// refused the whole call** (closed): the evaluation is of another
/// document, or the node has no table in it. A per-entity refusal is
/// not here — it rides its own slot as [`UnnamedEntity`].
///
/// No hit test runs at these doors, so the refusal is its own type and
/// says a name lookup refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameLookupError {
    /// The handed evaluation is of another document (DI3, A2a): node
    /// ids are minted per document, so its tables would answer about
    /// other geometry. `expected` is the document the index was built
    /// from.
    EvaluationOfAnotherDocument(crate::ident::Mispaired),
    /// The node has no value in the handed evaluation, so there is no
    /// table to read.
    Standing(NodeStanding),
}

impl From<crate::ident::Mispaired> for NameLookupError {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::EvaluationOfAnotherDocument(m)
    }
}

impl From<NodeStanding> for NameLookupError {
    fn from(standing: NodeStanding) -> Self {
        Self::Standing(standing)
    }
}

impl crate::spoken::Say for NameLookupError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::EvaluationOfAnotherDocument(m) => write!(
                f,
                "name lookup: the evaluation is of document {}, not of document {} — the index \
                 and the tables it is read against are of two documents",
                m.found, m.expected
            ),
            Self::Standing(standing) => {
                say!(f, "name lookup: ", crate::spoken::Said(standing, by))
            }
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for NameLookupError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl NameLookupError {
    /// **The refusal as the frame holding the evaluated document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]). The door
    /// reads an evaluation alone, so the refusal holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for NameLookupError {}

/// One boundary polyline's answer from [`NodePick::boundary_rims`]:
/// the names of its rim's arcs, `None` for an edge on no rim of two or
/// more, or the loud arm.
pub type BoundaryRim = Result<Option<Vec<StableName>>, RimNameFault>;

/// **Why a drawn edge's rim could not be answered as names**
/// ([`NodePick::boundary_rims`]): a naming bug, or a part read against
/// an evaluation other than the one it was built from — never "this
/// edge is on no rim", which is that door's `None` (closed enum, D4 ¶3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RimNameFault {
    /// An arc of the rim evaluated but has no name in its table.
    Unnamed(UnnamedEntity),
    /// The evaluation holds no body where the part says it drew one:
    /// [`NodePickError::NoSuchBody`]'s case, met by a part held across
    /// an edit that removed it.
    NoBody {
        /// The part's node.
        node: RecipeNodeId,
        /// The part's output body.
        body: u32,
    },
    /// A drawn edge is not in the body this evaluation holds: the part
    /// was built against an earlier evaluation of the document, which
    /// the pairing admits (a caller holding a `NodePick` across an
    /// edit by hand). [`NodePick::boundary_names`] reads the same slot
    /// as [`UnnamedEntity`], because a table read cannot tell a key
    /// absent from the body from one the table did not name; the walk
    /// can, so it says the narrower thing.
    Stale {
        /// The part's node.
        node: RecipeNodeId,
        /// The part's output body.
        body: u32,
    },
}

impl crate::spoken::Say for RimNameFault {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Unnamed(unnamed) => {
                say!(f, "rim names: ", crate::spoken::Said(unnamed, by))
            }
            Self::NoBody { node, body } => say!(
                f,
                "rim names: ",
                crate::spoken::Said(
                    &NodePickError::NoSuchBody {
                        node: *node,
                        body: *body
                    },
                    by
                )
            ),
            Self::Stale { node, body } => say!(
                f,
                format_args!("rim names: a drawn edge of body {body} of "),
                by.node(*node),
                format_args!(
                    " is not in the body this evaluation \
                 holds — the pick was built against an earlier evaluation; rebuild it against \
                 this one"
                )
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for RimNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl core::error::Error for RimNameFault {}

/// A pick index whose `(node, body)` ↔ mesh pairing is TRUE BY
/// CONSTRUCTION: [`NodePick::build`] fetches the body from the
/// evaluation payload itself — through the same output-body indexing
/// the name tables key by — then tessellates and indexes it in one
/// call. The fields are private and there is no other constructor,
/// so a `NodePick` cannot assert a pairing it does not have (the
/// closure of [`PickTarget`]'s provenance contract).
///
/// The tessellated mesh rides along ([`NodePick::mesh`]) so a viewer
/// can display exactly what it picks against — one tessellation, one
/// source of truth. The mesh and the index are shared, so a clone is
/// a handle: [`PickMemo`] keeps one per displayed (node, body) across
/// pictures, and the index the viewer holds is another.
///
/// **The building evaluation's document is stamped too**, because the
/// pairing a constructor establishes has to survive the constructor:
/// the doors that take a SECOND evaluation —
/// [`NodePick::patch_names`], [`NodePick::boundary_names`], and
/// [`pick_face`] through [`NodePick::target`] — read THAT
/// evaluation's tables, and node ids are minted per document, so an
/// evaluation of a twin recipe answers every one of those lookups out
/// of its own tables, in patch order, with no refusal. Each door runs
/// `ident::mispaired` against this stamp before reading anything of
/// the evaluation (DI3, A2a). The version half is deliberately not
/// stamped — a later evaluation of the SAME document is admitted, and
/// what may be reused across it is the content keys' business.
///
/// **What admission costs a caller that went through [`PickMemo`]:
/// nothing.** An index is served back only on the node's keys and the
/// run's computing frame, which between them fix the body tessellated
/// (the memo's other conditions are about what a value records, not
/// where its body's points are), so a later run in which this node's
/// value MOVED misses the memo and rebuilds; the admitted case is reachable
/// only by holding an index across pictures by hand. The rows are
/// `edit_pair_apply_names::a_later_evaluation_of_the_same_document_is_admitted`
/// (what the doors answer) and `::what_the_admitted_later_evaluation_answers`
/// (what it costs, and the memo's miss).
#[derive(Debug, Clone)]
pub struct NodePick {
    document: DocumentId,
    node: RecipeNodeId,
    body: u32,
    /// The frame the mesh is in: the body's (D10 `[placement.frame]`),
    /// composed into its space by [`crate::mate::in_space`] alone.
    pub(crate) frame: crate::eval::Frame<f64>,
    mesh: Arc<Mesh>,
    pick: Arc<MeshPick>,
}

/// One memoised (node, body): what it was built for, and the pick.
///
/// The document half of the key is not a field here: it is the stamp
/// the memoised [`NodePick`] already carries, so the two cannot drift
/// into an entry whose pick is of one document and whose key says
/// another.
struct PickEntry {
    content_key: ContentKey,
    /// The body tessellated: a value whose frame alone moved (a copy
    /// under a value edit) holds this same `Arc`, and is served this
    /// tessellation under its own frame.
    body: crate::eval::Held<f64>,
    naming_key: NamingKey,
    /// The computing frame of the run the body was built in
    /// (`Evaluation::computing_frame`): no key hashes it, and a body
    /// built in another frame is another body under the same keys.
    #[cfg(any(test, feature = "test-support"))]
    built_in: Option<[u64; 7]>,
    /// δ and the ambient ε and k, by bit pattern.
    tolerances: [u64; 3],
    pick: NodePick,
    keys: PatchKeys,
    picture: u64,
}

impl PickEntry {
    /// Whether this is the pick of `body`, a node's value in `eval` under
    /// `value`'s keys, at these tolerances.
    fn answers(
        &self,
        eval: &Evaluation<f64>,
        body: &crate::eval::Held<f64>,
        value: &Keys,
        delta: f64,
        tol: Tol,
    ) -> bool {
        let keyed = self.content_key == value.content_key && self.naming_key == value.naming_key;
        #[cfg(any(test, feature = "test-support"))]
        let keyed = keyed && self.built_in == eval.computing_frame();
        self.pick.document == eval.document
            && self.tolerances == tolerance_bits(delta, tol)
            && (keyed || self.body.same(body))
    }
}

/// What the pick index reuses across pictures: the previous picture's
/// [`NodePick`]s, by (node, body), the per-face patch memo under them,
/// and beside it the per-patch pick tables under the entry
/// identities that memo reports.
///
/// **Node level.** The key is the evaluation memo's own reuse
/// condition, exactly — [`crate::eval::NodeValue::content_key`] AND
/// [`crate::eval::NodeValue::naming_key`] (`eval_node`'s memo hit, whose doc carries
/// the argument: the content key proves the body's bits, the naming
/// key its names and so the face keys the id map is built on) — plus
/// the document's identity (node ids are minted per document) and
/// `(δ, ε, k)`. Under that key the previous picture's `NodePick` IS this
/// picture's, BVH included, because a `NodePick` is a pure function of
/// what the key names. The two keys may also be answered by the body
/// itself: a value holding the entry's very `Arc` (a copy whose values
/// moved, D10 `[placement.frame]`) holds the bits and the face keys the
/// keys stood for — the naming key hashes the content key, so it moves
/// with the value though the body did not — and is that tessellation
/// under the frame it stands in now, so a value edit moves a frame, not
/// a mesh.
///
/// **The document comparison is this memo's DI3 refusal**, and it is
/// the only half of the key that CAN refuse a prior of another
/// document: node ids are minted per document, so two documents of one
/// recipe carry the same ids AND the same content and naming keys for
/// the same node, and every other half of the key matches. The row is
/// `edit_pair_apply_names::the_memo_refuses_a_prior_of_another_document`
/// — the seam owns one memo across builds
/// (`viewer::evalseam::build_index`), so a second document's build
/// reaching the first document's entry is a live shape and not a
/// hypothetical one.
///
/// **Face level.** A node that was recomputed is tessellated through
/// [`mesh::tessellate_with`] over the patch memo, which answers every
/// face whose inputs did not change; a node reused at node level keeps
/// its faces alive in that memo ([`PatchMemo::keep`]) without looking
/// them up.
///
/// **Table level.** A patch's whole pick table — its triangles'
/// corners, the boxes, the tree over them, their hull ([`PickTable`])
/// — is a function of the patch's PLACED CORNERS alone, and lives
/// here rather than in `mesh`, which stays free of `bvh`. The entry is
/// found by the identity the tessellation reports for the patch
/// ([`mesh::StoredPatchId`]), and that identity
/// is the proof: the patch memo mints one per stored entry and reports
/// it only where it answered a face from that entry — after comparing
/// the entry's FULL key bytes — so two patches under one id have the
/// same key bytes, and the key covers every input their corners are a
/// function of. What the key covers, and why byte-equal keys mean
/// bit-identical placed corners, is stated where the key lives:
/// `mesh::memo`'s module docs, `FaceInputs`, and `StoredPatchId`'s own
/// type docs. Nothing is compared here, per triangle or at all —
/// which is the point: a hit is O(1) per patch, so the only per-build
/// work left is the top-level tree over `#patches` hulls and the
/// patches that missed. A node reused at node level keeps its tables
/// alive without looking them up, as it keeps its patches.
///
/// The two levels are STAMPED in different places, though — a patch
/// entry in `PatchMemo::record`, a table here — so they do not evict
/// in lockstep in one case: a tessellation that refuses partway has
/// counted and stamped its patch hits and never reaches this level for
/// them, so the picture it is closed in keeps those entries with no
/// tables beside them and the next picture rebuilds those tables. A
/// wasted rebuild after a refused picture, never a wrong table.
///
/// **Memory.** The table map holds `Arc`s to the same tables the
/// node-level entries' [`NodePick`]s hold, so its marginal cost is one
/// map slot per patch (an id, a stamp and a pointer — about 3 KB on
/// the tour die's 89 faces), not the tables; the corners, boxes and
/// trees are the index's own, retained by the node level for a picture
/// either way. Moving the corners behind that `Arc` added no copy of
/// them: the index held exactly one before and holds exactly one now.
///
/// **Lifetime.** Whoever builds pictures owns the memo and calls
/// [`PickMemo::end_picture`] after each: entries not used in the
/// picture just built are dropped, at all three levels, so the memo
/// holds exactly one picture's worth.
///
/// The picture/open/close counter machinery here re-spells
/// [`PatchMemo`]'s, twice over (the node level and the table level);
/// the consolidation is
/// `work/perf/fnv-digest-and-memo-machinery-copies.md`.
#[derive(Default)]
pub struct PickMemo {
    nodes: HashMap<(RecipeNodeId, u32), PickEntry>,
    patches: PatchMemo,
    /// The per-patch pick tables, by the memo entry their patch was
    /// placed from (the table level above). Stamped with this memo's
    /// picture, evicted with its nodes.
    tables: HashMap<StoredPatchId, TableEntry>,
    picture: u64,
    /// As [`PatchMemo`]'s: the counts describe the closed picture until
    /// the next build starts.
    closed: bool,
    node_hits: usize,
    node_misses: usize,
    table_hits: usize,
    table_misses: usize,
}

/// One memoised per-patch table and the picture it was last used in.
struct TableEntry {
    table: Arc<PickTable>,
    picture: u64,
}

/// **The dump is held to the declaration**: `Self` is destructured
/// exhaustively, so a field added to [`PickMemo`] is an E0027
/// unbound-pattern error rather than a value silently absent from every
/// dump. `nodes` and `tables` are carried as their COUNTS — the fact a
/// dump is asked for, where the maps themselves are every patch's
/// corners, boxes and trees.
///
/// `closed` is not carried, so this ends in `finish_non_exhaustive`:
/// `finish` claims every field is shown. It is the bit the four
/// counters beside it are qualified by, and a dump that named it would
/// be the better dump — `work/tesslane/memo-dumps-hide-the-closed-bit-the-counters-depend-on.md`,
/// which holds [`PatchMemo`]'s identical omission with this one.
impl core::fmt::Debug for PickMemo {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            nodes,
            patches,
            tables,
            picture,
            closed: _,
            node_hits,
            node_misses,
            table_hits,
            table_misses,
        } = self;
        f.debug_struct("PickMemo")
            .field("nodes", &nodes.len())
            .field("patches", patches)
            .field("tables", &tables.len())
            .field("picture", picture)
            .field("node_hits", node_hits)
            .field("node_misses", node_misses)
            .field("table_hits", table_hits)
            .field("table_misses", table_misses)
            .finish_non_exhaustive()
    }
}

impl PickMemo {
    /// An empty memo.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many (node, body) picks the memo holds.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether the memo holds nothing.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// **The bodies of `node` that the next [`NodePick::build_all_with`]
    /// tessellates**, each with how many faces it has: those the memo does
    /// not serve. None for a node with no body in `eval`.
    #[must_use]
    pub fn unserved(
        &self,
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        delta: f64,
        tol: Tol,
    ) -> Vec<(u32, usize)> {
        let (Ok(Some(sources)), Ok(stand)) = (node_sources(eval, node), eval.stand(node)) else {
            return Vec::new();
        };
        let keys = Keys {
            content_key: stand.content_key(),
            naming_key: stand.naming_key(),
        };
        (sources.into_iter())
            .filter(|(body, held, _)| {
                !(self.nodes.get(&(node, *body)))
                    .is_some_and(|entry| entry.answers(eval, held.holding(), &keys, delta, tol))
            })
            .map(|(body, held, _)| (body, held.holding().at_f64().faces().count()))
            .collect()
    }

    /// The face-level memo under the node-level one.
    pub fn patches(&self) -> &PatchMemo {
        &self.patches
    }

    /// (node, body)s answered whole from the memo in the current
    /// picture — or, once [`PickMemo::end_picture`] has closed it and
    /// no build has started the next, in that closed picture.
    pub fn node_hits(&self) -> usize {
        self.node_hits
    }

    /// (node, body)s tessellated (through the patch memo), counted as
    /// [`PickMemo::node_hits`].
    pub fn node_misses(&self) -> usize {
        self.node_misses
    }

    /// How many per-patch pick tables the memo holds (the table
    /// level's [`PickMemo::len`]).
    pub fn table_len(&self) -> usize {
        self.tables.len()
    }

    /// Patches whose whole pick table was served from the memo, over
    /// the same picture [`PickMemo::node_hits`] counts.
    pub fn table_hits(&self) -> usize {
        self.table_hits
    }

    /// Patches whose pick table was built, over the same picture.
    pub fn table_misses(&self) -> usize {
        self.table_misses
    }

    /// The first build after a close starts the next picture's counts.
    fn open(&mut self) {
        if self.closed {
            self.closed = false;
            self.node_hits = 0;
            self.node_misses = 0;
            self.table_hits = 0;
            self.table_misses = 0;
        }
    }

    /// The table level's half of one patch: the stored table under
    /// `stored`, else `build()`, remembered under that identity.
    ///
    /// `stored` is `None` for a patch the patch memo holds no entry
    /// for (the tessellation ran without a memo, or the face's key
    /// could not name one): nothing to serve and nothing to store, so
    /// the table is built and dropped with the index.
    ///
    /// `triangles` is what the mesh says this patch has. A served
    /// table with a different count would mean the identity named
    /// another patch's geometry — a broken threading rather than a
    /// state, so it panics (D9) instead of desynchronising the flat
    /// positions the refusal's list is stated in.
    fn table(
        &mut self,
        stored: Option<StoredPatchId>,
        triangles: usize,
        build: impl FnOnce() -> Result<PickTable, MeshPickError>,
    ) -> Result<Arc<PickTable>, MeshPickError> {
        let picture = self.picture;
        if let Some(id) = stored
            && let Some(entry) = self.tables.get_mut(&id)
        {
            if entry.table.tris.len() != triangles {
                unreachable!(
                    "pick index: the memo's table for {id:?} has {} triangles and the mesh's \
                     patch has {triangles}",
                    entry.table.tris.len()
                );
            }
            entry.picture = picture;
            self.table_hits += 1;
            return Ok(Arc::clone(&entry.table));
        }
        self.table_misses += 1;
        let table = Arc::new(build()?);
        if let Some(id) = stored {
            self.tables.insert(
                id,
                TableEntry {
                    table: Arc::clone(&table),
                    picture,
                },
            );
        }
        Ok(table)
    }

    /// Mark `keys`' tables as part of the picture being built (the
    /// table level's [`PatchMemo::keep`]): the caller reused a whole
    /// index and its tables were never looked up.
    fn keep_tables(&mut self, keys: &PatchKeys) {
        let picture = self.picture;
        for id in keys.stored_ids() {
            if let Some(entry) = self.tables.get_mut(&id) {
                entry.picture = picture;
            }
        }
    }

    /// Close the picture at all three levels: drop every entry not
    /// used in it. The counts then describe the picture just closed
    /// until the next build starts.
    ///
    /// The caller's obligation to call this after every picture is
    /// what bounds the memo — the node map, the patch memo AND the
    /// table map: a picture never closed keeps every table it looked
    /// up or built, alive beside the index that holds it.
    pub fn end_picture(&mut self) {
        let picture = self.picture;
        self.nodes.retain(|_, entry| entry.picture == picture);
        self.tables.retain(|_, entry| entry.picture == picture);
        self.picture += 1;
        self.closed = true;
        self.patches.end_picture();
    }
}

fn tolerance_bits(delta: f64, tol: Tol) -> [u64; 3] {
    let ambient = tol.get();
    [delta.to_bits(), ambient.eps.to_bits(), ambient.k.to_bits()]
}

/// `build` of each of `bodies`, in their order, passing over one whose place
/// in `node`'s value is empty. An index the value has no place for is
/// refused, as is any other failure of `build`.
fn each_held(
    eval: &Evaluation<f64>,
    node: RecipeNodeId,
    bodies: &[u32],
    mut build: impl FnMut(u32) -> Result<NodePick, NodePickError>,
) -> Result<Vec<NodePick>, NodePickError> {
    let mut held = Vec::with_capacity(bodies.len());
    for &body in bodies {
        match build(body) {
            Ok(pick) => held.push(pick),
            Err(NodePickError::NoSuchBody { .. }) if eval.has_body_place(node, body) => {}
            Err(refused) => return Err(refused),
        }
    }
    Ok(held)
}

impl NodePick {
    /// **The bodies of `node` a picture of `eval` tessellates**, each with
    /// which it is, as [`Self::build_all_with`] hands them to the
    /// tessellator. None for a node with no body in `eval`.
    #[must_use]
    pub fn bodies(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
    ) -> Vec<(u32, Arc<topo::AtRestBody<f64>>)> {
        let Ok(Some(sources)) = node_sources(eval, node) else {
            return Vec::new();
        };
        (sources.into_iter())
            .map(|(body, held, _)| (body, Arc::clone(held.holding().arc())))
            .collect()
    }

    /// Tessellates and indexes output body `body` of `node` at
    /// chordal tolerance `delta`, against `eval`'s own payload.
    ///
    /// # Errors
    ///
    /// [`NodePickError`], each arm typed: node standing, non-body or
    /// absent-body payloads, tessellation refusals (unaltered), and
    /// mesh-index refusals.
    pub fn build(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        body: u32,
        delta: f64,
        tol: Tol,
    ) -> Result<Self, NodePickError> {
        // The payload's body-denoting sources, tagged with the SAME
        // output-body indices the node's name table keys its rows by
        // (`product::node_sources` — the one shipped enumeration; using
        // anything else here would re-mint the pairing this door
        // exists to guarantee).
        let Some(sources) = node_sources(eval, node)? else {
            return Err(NodePickError::NotABody { node });
        };
        let Some((_, body_arc, _)) = sources.into_iter().find(|(ix, _, _)| *ix == body) else {
            return Err(NodePickError::NoSuchBody { node, body });
        };
        let mesh = mesh::tessellate(body_arc.holding().at_f64(), delta, tol)
            .map_err(NodePickError::Tessellate)?;
        let pick = MeshPick::build_every_table(&mesh).map_err(NodePickError::Index)?;
        Ok(Self {
            document: eval.document,
            node,
            body,
            frame: body_arc.frame().clone(),
            mesh: Arc::new(mesh),
            pick: Arc::new(pick),
        })
    }

    /// [`NodePick::build`] over `memo`: the previous picture's pick for
    /// this (node, body) when the node's content and naming keys (or the
    /// body's very `Arc`), the document and `(delta, tol)` all match,
    /// else a build whose
    /// tessellation goes through the patch memo. The answer is byte-identical to
    /// [`NodePick::build`]'s either way ([`PickMemo`]).
    ///
    /// # Errors
    ///
    /// As [`NodePick::build`].
    pub fn build_with(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        body: u32,
        delta: f64,
        tol: Tol,
        memo: &mut PickMemo,
    ) -> Result<Self, NodePickError> {
        let Some(sources) = node_sources(eval, node)? else {
            return Err(NodePickError::NotABody { node });
        };
        let Some((_, body_arc, _)) = sources.into_iter().find(|(ix, _, _)| *ix == body) else {
            return Err(NodePickError::NoSuchBody { node, body });
        };
        // The node's keys, a value's or a family's: it has sources, so it
        // evaluated.
        let value = eval
            .stand(node)
            .map(|stand| Keys {
                content_key: stand.content_key(),
                naming_key: stand.naming_key(),
            })
            .unwrap_or_else(|_| unreachable!("{node:?} has sources, so it evaluated"));
        memo.open();
        let tolerances = tolerance_bits(delta, tol);
        let picture = memo.picture;
        if let Some(entry) = memo.nodes.get_mut(&(node, body))
            && entry.answers(eval, body_arc.holding(), &value, delta, tol)
        {
            entry.picture = picture;
            memo.patches.keep(&entry.keys);
            let keys = entry.keys.clone();
            // The same body under the frame it stands in now: a value
            // edit moves a frame, not a mesh.
            let pick = Self {
                frame: body_arc.frame().clone(),
                ..entry.pick.clone()
            };
            entry.pick = pick.clone();
            entry.content_key = value.content_key;
            entry.naming_key = value.naming_key;
            #[cfg(any(test, feature = "test-support"))]
            {
                entry.built_in = eval.computing_frame();
            }
            memo.keep_tables(&keys);
            memo.node_hits += 1;
            return Ok(pick);
        }
        memo.node_misses += 1;
        let tessellation =
            tessellate_with(body_arc.holding().at_f64(), delta, tol, &mut memo.patches)
                .map_err(NodePickError::Tessellate)?;
        let pick = MeshPick::build_with(&tessellation.mesh, &tessellation.keys, memo)
            .map_err(NodePickError::Index)?;
        let pick = Self {
            document: eval.document,
            node,
            body,
            frame: body_arc.frame().clone(),
            mesh: Arc::new(tessellation.mesh),
            pick: Arc::new(pick),
        };
        memo.nodes.insert(
            (node, body),
            PickEntry {
                content_key: value.content_key,
                body: body_arc.holding().clone(),
                naming_key: value.naming_key,
                #[cfg(any(test, feature = "test-support"))]
                built_in: eval.computing_frame(),
                tolerances,
                pick: pick.clone(),
                keys: tessellation.keys,
                picture,
            },
        );
        Ok(pick)
    }

    /// The pick target this index answers for — pre-paired in both
    /// halves ([`PickTarget`]), ready for [`pick_face`], and the only
    /// mint of a target a consumer can reach (the raw one is test
    /// support).
    pub fn target(&self) -> PickTarget<'_> {
        PickTarget {
            document: self.document,
            node: self.node,
            body: self.body,
            pick: &self.pick,
            map: self.frame.map().copied(),
            drawn: false,
        }
    }

    /// Every output body of `node`, each tessellated and indexed —
    /// the enumerating form of [`NodePick::build`].
    ///
    /// A consumer that wants to offer a whole node to a pick, and holds
    /// no indices of its own ([`NodePick::build_each`] takes those), cannot
    /// ask "how many bodies does it have": the payload's body indices
    /// are the ones the product gather's `sources_of` assigns and they
    /// are not a dense range (a split with one empty half occupies
    /// index 1 and not index 0). Probing `build` at 0, 1, 2, … until
    /// it refuses is precisely the by-hand pairing this type exists to
    /// remove. So the enumeration is taken HERE, from the same
    /// function the name tables key by, and each element is a
    /// `NodePick` with its pairing established the ordinary way.
    ///
    /// The bodies come back in payload order.
    ///
    /// **An empty vector is a legal answer**, and it means something
    /// narrower than it looks: the node's payload IS body-denoting but
    /// currently denotes none — a boolean that annihilated, a split
    /// whose sides are both empty. A node whose payload is not
    /// body-denoting at all (pose, profile, declarations, mate)
    /// answers [`NodePickError::NotABody`] instead, because "this kind
    /// of node never draws" and "this node draws nothing today" are
    /// different states and only the second changes under an edit.
    ///
    /// # Errors
    ///
    /// As [`NodePick::build`]: node standing, non-body payloads,
    /// tessellation refusals (the first body that refuses stops the
    /// whole enumeration — a partial answer would be a partial
    /// picture), and mesh-index refusals.
    pub fn build_all(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        delta: f64,
        tol: Tol,
    ) -> Result<Vec<Self>, NodePickError> {
        let Some(sources) = node_sources(eval, node)? else {
            return Err(NodePickError::NotABody { node });
        };
        sources
            .into_iter()
            .map(|(ix, _, _)| ix)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|body| Self::build(eval, node, body, delta, tol))
            .collect()
    }

    /// [`NodePick::build_all`] over `memo` — each body through
    /// [`NodePick::build_with`].
    ///
    /// # Errors
    ///
    /// As [`NodePick::build_all`].
    pub fn build_all_with(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        delta: f64,
        tol: Tol,
        memo: &mut PickMemo,
    ) -> Result<Vec<Self>, NodePickError> {
        let Some(sources) = node_sources(eval, node)? else {
            return Err(NodePickError::NotABody { node });
        };
        sources
            .into_iter()
            .map(|(ix, _, _)| ix)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|body| Self::build_with(eval, node, body, delta, tol, memo))
            .collect()
    }

    /// **The bodies of `node` at the indices `bodies`**, as
    /// [`NodePick::build_all`] builds every one: an index at which the
    /// value holds an empty body (a half of a split that the plane misses,
    /// an annihilated boolean) contributes nothing, as it does there.
    ///
    /// # Errors
    ///
    /// As [`NodePick::build`], [`NodePickError::NoSuchBody`] only for an
    /// index the value has no place for.
    pub fn build_each(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        bodies: &[u32],
        delta: f64,
        tol: Tol,
    ) -> Result<Vec<Self>, NodePickError> {
        each_held(eval, node, bodies, |body| {
            Self::build(eval, node, body, delta, tol)
        })
    }

    /// [`NodePick::build_each`] over `memo`, each body through
    /// [`NodePick::build_with`].
    ///
    /// # Errors
    ///
    /// As [`NodePick::build_each`].
    pub fn build_each_with(
        eval: &Evaluation<f64>,
        node: RecipeNodeId,
        bodies: &[u32],
        delta: f64,
        tol: Tol,
        memo: &mut PickMemo,
    ) -> Result<Vec<Self>, NodePickError> {
        each_held(eval, node, bodies, |body| {
            Self::build_with(eval, node, body, delta, tol, memo)
        })
    }

    /// The tessellation this index was built from — the mesh to
    /// display so that what is drawn is what is picked.
    pub fn mesh(&self) -> &Mesh {
        &self.mesh
    }

    /// The stable name of every face patch of [`NodePick::mesh`], in
    /// patch order (one entry per [`Mesh::patches`] element).
    ///
    /// **The inversion a DISPLAY consumer needs**, and the reason it
    /// lives here: a patch's identity in the mesh is its
    /// [`mesh::FacePatch::face`] arena key, and G1 forbids that key
    /// crossing into layer 3 — so a viewer cannot ask "which name is
    /// this patch" without either handling a key or re-deriving the
    /// pairing this type owns. Both are the failure [`PickTarget`]'s
    /// contract describes. Here the key never leaves: the patch index
    /// goes in, the name comes out.
    ///
    /// Total, per patch, and honest about the loud arm: an
    /// evaluated-but-unnamed face is [`UnnamedEntity`] in ITS OWN
    /// slot rather than a refusal of the whole call, because one
    /// naming-emission bug should not cost a consumer the names of
    /// every other patch it is drawing. That is the only thing a slot
    /// can hold besides a name — the node's standing is one fact
    /// about the call and is settled before any slot is filled — so
    /// the slot's type is exactly that, and a reader of it handles no
    /// hit-test arm: no hit test runs here, and the refusal's own
    /// sentence says a lookup did.
    ///
    /// **`eval` must be an evaluation OF the document this index was
    /// built from** (DI3, A2a). The index is built from one evaluation
    /// and handed another here, and node ids and output-body indices
    /// are minted per document, so a twin recipe's evaluation answers
    /// these lookups out of ITS tables: other geometry's names, in
    /// patch order, with no `Unnamed` and no refusal. The pairing is
    /// checked against the building evaluation's stamp before any
    /// table is read.
    ///
    /// The refusal is of the CALL and sits OUTSIDE the vector, which
    /// is the shape of the fact: a mispairing, or a node with no table
    /// in `eval`, is one thing that is wrong with the arguments, not
    /// one thing wrong with each patch, and a per-slot `Err` repeating
    /// it once per patch would read as `n` unnamed faces. The
    /// per-patch lane keeps its own meaning.
    ///
    /// A LATER evaluation of the SAME document is admitted, even one
    /// that re-tessellated this node: identity is what a pairing is
    /// about (DI3), and whether the patches still line up is the
    /// content keys' business, which is what [`PickMemo`] reads them
    /// for. A later evaluation in which this node FAILED is admitted
    /// by the pairing and refused by the standing: the stale index
    /// has no table to read, and the call says so once.
    ///
    /// # Errors
    ///
    /// [`NameLookupError::EvaluationOfAnotherDocument`] for the
    /// pairing; [`NameLookupError::Standing`] when `eval` holds no table
    /// for this node. Nothing else refuses the call.
    pub fn patch_names(
        &self,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError> {
        self.names_of(
            eval,
            self.mesh
                .patches
                .iter()
                .map(|patch| EntityKey::Face(patch.face)),
        )
    }

    /// The stable name of every boundary polyline of
    /// [`NodePick::mesh`], in polyline order (one entry per
    /// [`Mesh::boundaries`] element).
    ///
    /// The edge twin of [`NodePick::patch_names`], and it exists for
    /// the same reason: a polyline's identity in the mesh is its
    /// [`mesh::BoundaryPolyline::edge`] arena key, and G1 forbids that
    /// key crossing into layer 3. A consumer that wants to hit-test
    /// against the drawn edge polylines therefore addresses them by
    /// POSITION — a display coordinate valid for one tessellation —
    /// and reads the name out of here; the key never leaves.
    ///
    /// Total, per polyline, with the loud arm in its own slot: an
    /// evaluated-but-unnamed edge is [`UnnamedEntity`] for that
    /// polyline alone, because one naming-emission bug should not
    /// cost a consumer the names of every other edge it is drawing —
    /// and it is the only thing a slot holds besides a name, for
    /// [`NodePick::patch_names`]' reason.
    ///
    /// The pairing and the standing are [`NodePick::patch_names`]',
    /// for the same reason and with the same boundary: `eval` must be
    /// an evaluation of the document this index was built from, a
    /// later evaluation of that document is admitted, and a refusal
    /// is of the call rather than of each polyline.
    ///
    /// # Errors
    ///
    /// As [`NodePick::patch_names`]: the pairing arm, or a standing
    /// arm. Nothing else refuses the call.
    pub fn boundary_names(
        &self,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError> {
        self.names_of(
            eval,
            self.mesh
                .boundaries
                .iter()
                .map(|boundary| EntityKey::Edge(boundary.edge)),
        )
    }

    /// **The vertices boundary polyline `boundary` of [`NodePick::mesh`]
    /// runs between, as names**: its first point's vertex, then its
    /// last's ([`mesh::BoundaryPolyline::start_vertex`],
    /// [`mesh::BoundaryPolyline::end_vertex`]) — the name-level twin of
    /// a polyline's end keys, for [`NodePick::boundary_names`]' reason.
    /// `None` for a position the mesh holds no polyline at. Each slot
    /// holds a name or the lookup's one refusal, per vertex.
    ///
    /// # Errors
    ///
    /// As [`NodePick::boundary_names`]: the pairing arm, or a standing
    /// arm.
    pub fn boundary_end_names(
        &self,
        eval: &Evaluation<f64>,
        boundary: usize,
    ) -> Result<Option<[Result<StableName, UnnamedEntity>; 2]>, NameLookupError> {
        self.admitted(eval)?;
        Ok(self.mesh.boundaries.get(boundary).map(|polyline| {
            [polyline.start_vertex, polyline.end_vertex]
                .map(|vertex| self.name_in(eval, EntityKey::Vertex(vertex)))
        }))
    }

    /// **Whether each end of each boundary polyline of
    /// [`NodePick::mesh`] only divides one curve**, first point then
    /// last, in polyline order: the edge ends at it that are no seam are
    /// two, both between one pair of surfaces, so the curve the two
    /// surfaces meet in carries on through it. A joint of a rim's arcs
    /// does; a corner, where a third surface arrives, does not, and
    /// neither does a vertex only seams end at (a sphere's pole).
    ///
    /// Read off the topology, as [`topo::query::rim_of`] is, and of any
    /// carrier kind. An end that is not a vertex of the body this
    /// evaluation holds divides none; [`NodePick::boundary_rims`] says so
    /// for its edge.
    ///
    /// # Errors
    ///
    /// As [`NodePick::boundary_names`]: the pairing arm, or a standing
    /// arm.
    pub fn boundary_ends_dividing(
        &self,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<[bool; 2]>, NameLookupError> {
        let drawn = self
            .admitted(eval)?
            .and_then(|sources| sources.into_iter().find(|(ix, _, _)| *ix == self.body));
        // By vertex, how many edge ends no seam's are at it, and the one
        // pair of surfaces they lie between, where it is one.
        let mut met: HashMap<topo::VertexKey, (usize, Option<[topo::SurfaceKey; 2]>)> =
            HashMap::new();
        if let Some((_, body, _)) = &drawn {
            let body = body.body();
            for (edge, _) in body.edges() {
                let (Ok(sides), Some((a, b))) = (
                    topo::readback::edge_sides(body, edge),
                    body.edge_vertices(edge),
                ) else {
                    continue;
                };
                let (plus, minus) = sides.surfaces();
                if plus == minus {
                    continue;
                }
                let pair = Some([plus.min(minus), plus.max(minus)]);
                for end in [a, b] {
                    let (ends, on) = met.entry(end).or_insert((0, pair));
                    *ends += 1;
                    if *on != pair {
                        *on = None;
                    }
                }
            }
        }
        let divides = |vertex| matches!(met.get(&vertex), Some((2, Some(_))));
        Ok(self
            .mesh
            .boundaries
            .iter()
            .map(|boundary| [boundary.start_vertex, boundary.end_vertex].map(divides))
            .collect())
    }

    /// **The rim each boundary polyline of [`NodePick::mesh`] is an arc
    /// of, as names**, in polyline order (one entry per
    /// [`Mesh::boundaries`] element): `Some` of every arc's name, in
    /// [`topo::query::rim_of`]'s order, when the polyline's edge is one
    /// arc of a closed rim of two or more; `None` when it is on no such
    /// rim (not a circle arc, a seam between one surface and itself, a
    /// chain that dangles or branches, or a rim of that edge alone).
    ///
    /// The name-level twin of `rim_of`, for the reason
    /// [`NodePick::boundary_names`] is the name-level twin of a
    /// polyline's key: a layer-3 consumer that draws a rim as one
    /// circle needs to know which names the circle is, and the keys the
    /// walk runs over never leave this crate.
    ///
    /// Total per polyline, with the loud arms in their own slot
    /// ([`RimNameFault`]): an arc without a name, a body the evaluation
    /// does not hold where the part says it drew one, or an edge that
    /// is not in the body this evaluation holds. One should not cost a
    /// consumer every other rim.
    ///
    /// # Errors
    ///
    /// As [`NodePick::boundary_names`]: the pairing arm, or a standing
    /// arm.
    pub fn boundary_rims(
        &self,
        eval: &Evaluation<f64>,
    ) -> Result<Vec<BoundaryRim>, NameLookupError> {
        let sources = self.admitted(eval)?;
        let edges = self.mesh.boundaries.iter().map(|boundary| boundary.edge);
        // The body this part was drawn from, read the way
        // [`NodePick::build`] reads it, so the two cannot disagree
        // about which body index means which body.
        let drawn =
            sources.and_then(|sources| sources.into_iter().find(|(ix, _, _)| *ix == self.body));
        let Some((_, body, _)) = drawn else {
            let fault = RimNameFault::NoBody {
                node: self.node,
                body: self.body,
            };
            return Ok(edges.map(|_| Err(fault)).collect());
        };
        let body = body.body();
        let named = |edge: topo::EdgeKey| {
            self.name_in(eval, EntityKey::Edge(edge))
                .map_err(RimNameFault::Unnamed)
        };
        Ok(edges
            .map(|edge| match topo::query::rim_of(body, edge) {
                Ok(rim) if rim.len() > 1 => rim
                    .into_iter()
                    .map(named)
                    .collect::<Result<Vec<_>, _>>()
                    .map(Some),
                Ok(_)
                | Err(
                    topo::query::RimError::NotAnArc { .. }
                    | topo::query::RimError::CoSurface { .. }
                    | topo::query::RimError::NotOneRim { .. },
                ) => Ok(None),
                Err(topo::query::RimError::Stale(_)) => Err(RimNameFault::Stale {
                    node: self.node,
                    body: self.body,
                }),
            })
            .collect())
    }

    /// The two name doors' one body: the pairing, then the standing,
    /// then one table read per key, in the order the keys come.
    fn names_of(
        &self,
        eval: &Evaluation<f64>,
        keys: impl Iterator<Item = EntityKey>,
    ) -> Result<Vec<Result<StableName, UnnamedEntity>>, NameLookupError> {
        self.admitted(eval)?;
        Ok(keys.map(|key| self.name_in(eval, key)).collect())
    }

    /// **The preamble every name door runs**: the pairing (DI3, A2a),
    /// then the node's standing, answering its body-denoting sources
    /// ([`node_sources`]).
    fn admitted(
        &self,
        eval: &Evaluation<f64>,
    ) -> Result<Option<Vec<crate::product::Source0<f64>>>, NameLookupError> {
        if let Some(m) = crate::ident::mispaired(self.document, eval.document) {
            return Err(m.into());
        }
        Ok(node_sources(eval, self.node)?)
    }

    /// One entity of this part's body, named through its node's table.
    fn name_in(&self, eval: &Evaluation<f64>, key: EntityKey) -> Result<StableName, UnnamedEntity> {
        lookup(
            eval,
            self.node,
            EntityRef {
                body: self.body,
                key,
            },
        )
        .cloned()
    }

    /// The node this index answers for.
    pub fn node(&self) -> RecipeNodeId {
        self.node
    }

    /// The output-body index this index answers for.
    pub fn body(&self) -> u32 {
        self.body
    }
}

/// A face pick's answer: the stable name plus where and what was
/// hit. No arena key — the name IS the reference selection state
/// holds (G1).
///
/// One of these is the door's success; a LIST of them is
/// [`HitTestError::Ambiguous`], the tie between faces the band does not
/// order, where each one is equally true.
#[derive(Debug, Clone)]
pub struct PickHit {
    /// The picked face's stable name.
    pub name: StableName,
    /// The node whose body was hit.
    pub node: RecipeNodeId,
    /// The output body index within that node's value.
    pub body: u32,
    /// The parameter of the hit along the ray this call was given, in
    /// units of `|ray.dir|`. An affine map carries a ray's parameter
    /// with it, so a target drawn under a map is met at a parameter of
    /// the caller's ray.
    pub t: f64,
    /// The hit point: the point of the face the ray crossed it at,
    /// where the picture draws it — on the ray this call was given, at
    /// `t`, to within rounding.
    pub point: Point3<f64>,
}

/// **Field-wise equality, floats included** — written out because
/// [`Point3`] has none to derive from.
///
/// It exists for [`HitTestError`], whose [`HitTestError::Ambiguous`]
/// arm carries these: two refusals are the same refusal when they
/// name the same faces at the same parameters and the same points, and
/// nothing weaker would let a row pin a refusal at all. `==` on the
/// floats, so a hit carrying a NaN parameter equals nothing, itself
/// included — unreachable here ([`ray_triangle`] answers only a finite
/// parameter) and the fail-loud direction if it ever were not.
impl PartialEq for PickHit {
    fn eq(&self, other: &Self) -> bool {
        // Destructured exhaustively on BOTH sides: a field added to
        // `PickHit` is E0027 here rather than a field silently outside
        // equality.
        let Self {
            name,
            node,
            body,
            t,
            point,
        } = self;
        let Self {
            name: other_name,
            node: other_node,
            body: other_body,
            t: other_t,
            point: other_point,
        } = other;
        let xyz = |p: &Point3<f64>| p.to_array();
        name == other_name
            && node == other_node
            && body == other_body
            && t == other_t
            && xyz(point) == xyz(other_point)
    }
}

/// **A point offered to the band order beside the crossings** — the
/// point of a drawn line a cursor is aiming at, asking whether a face
/// hides it ([`mark_in_front`]).
#[derive(Clone, Copy, Debug)]
pub struct Mark<'a> {
    /// The target whose coordinates `point` is in — the part a drawn
    /// edge belongs to, as that part is drawn — or `None` for a point
    /// in the coordinates the ray is in.
    pub on: Option<PickTarget<'a>>,
    /// The point.
    pub point: Point3<f64>,
}

/// The face pick: the face in front along a ray across `targets`,
/// resolved to a stable name.
///
/// `Ok(Some(hit))` is the face in front; **`Ok(None)` is the typed
/// miss** — the ray crosses no offered triangle. A tie between several
/// faces is the refusal [`HitTestError::Ambiguous`], carrying every
/// tied face's own hit; the faces themselves, without the refusal, are
/// [`pick_front`], whose contract this is.
///
/// # Errors
///
/// [`HitTestError`] as [`pick_front`], plus [`HitTestError::Ambiguous`]
/// where the front names more than one face.
pub fn pick_face<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    targets: &[PickTarget<'_>],
    ray: &Ray,
) -> Result<Option<PickHit>, HitTestError> {
    let mut front = pick_front(eval, targets, ray)?;
    if front.len() > 1 {
        return Err(HitTestError::Ambiguous { hits: front });
    }
    Ok(front.pop())
}

/// **What is in front along `ray`**, one [`PickHit`] per face: none for
/// the miss, one where the front names one face, every tied face where
/// it names several.
///
/// - every target must be OF the document `eval` is of — a target
///   stamped with another document answers
///   [`HitTestError::EvaluationOfAnotherDocument`] up front (first
///   offending target in slice order), before any standing is read,
///   because node ids are minted per document and a twin's evaluation
///   would answer every standing check and then name the hit out of
///   its own tables (DI3, A2a);
/// - every target's node must have an `Ok` value in `eval` — a target
///   whose node has no result / failed / was poisoned answers the
///   corresponding [`HitTestError`] up front (first offending target
///   in slice order), because a mesh being displayed for such a node
///   cannot belong to this evaluation;
/// - targets not [drawn](PickTarget::drawn) are read in their space's
///   coordinates, so two of different spaces answer
///   [`HitTestError::AcrossSpaces`]: a ray is in one set of coordinates
///   (A9, A11 (2)). A drawn target is in the picture's coordinates, and
///   the undrawn targets' one space is taken to be drawn where the ray
///   is: a caller mixing the two says so by handing them together;
/// - every face in front inverts through [`entity_name`]; an
///   evaluated-but-unnamed face is the loud [`HitTestError::Unnamed`]
///   bug report, propagated verbatim.
///
/// **The rule** (DESIGN, "Picking back-references";
/// `[simple.conditioned]`). The ray is posed from inside the session
/// box ([`posed_in_box`]) and carried into each target's own
/// coordinates once ([`PickTarget::ray_in_frame`]); each triangle's
/// crossing is posed and computed there at `f64` as if exact
/// ([`ray_triangle`]). Two crossings are UNORDERED where either one's
/// point lies within `K·ε` of the other's closed triangle, each read in
/// that triangle's own coordinates on its own carried ray. The front is
/// the least-`t` crossings and every crossing joined to them through a
/// chain of unordered pairs — the closure, so whether a crossing is in
/// it does not turn on which of two unordered crossings rounded nearer
/// — grouped by face:
///
/// - a front naming ONE face — the same `(node, body, face)` met on
///   several of its triangles, which is every ray across a triangle
///   diagonal or an in-face shared edge — is one hit, at the least `t`
///   among its members;
/// - a front naming several faces lists them in the caller's target
///   order and then face-arena order. That is an order for a LIST and
///   decides nothing: neither where the model sits nor the order the
///   targets were offered in can reach which faces it names.
///
/// **The box cull prunes nothing the rule keeps.** A crossing's
/// parameter is its point's projection onto the ray, and its point is
/// a point of its triangle. So two unordered crossings are within the
/// larger of their triangles' diameters plus `K·ε` of each other along
/// the ray (one's ray point lies within `K·ε` of a point of the other's
/// triangle, whose projection is within that triangle's diameter of
/// the other's own). And a crossing is never before its own box's entry
/// by more than the box's extent, √3 of the triangle's diameter. A
/// crossing joins the front only through a member it is unordered with,
/// so a candidate whose box is entered beyond every member's parameter
/// plus both reaches (over `|dir|`) is set aside uncomputed. The
/// set-aside candidates are asked again whenever the front grows, until
/// a pass computes none of them.
///
/// A poisoned/NaN ray is legal input: every crossing is refused and
/// the answer is the typed miss.
///
/// # Errors
///
/// [`HitTestError`] as above — the targets' pairing first, then their
/// standing and spaces, then the front faces' inversion.
pub fn pick_front<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    targets: &[PickTarget<'_>],
    ray: &Ray,
) -> Result<Vec<PickHit>, HitTestError> {
    let walk = Walk::run(eval, targets, ray, None)?;
    let mut members = walk.members();
    // The order the front LISTS its faces in: target order, then flat
    // triangle order, so a face's first member says where it goes.
    members.sort_unstable_by_key(|&i| (walk.met[i].target, walk.met[i].flat));
    let ts: Vec<f64> = members.iter().map(|&i| walk.met[i].t).collect();
    let keys: Vec<(RecipeNodeId, u32, FaceKey)> = members
        .iter()
        .map(|&i| {
            let met = &walk.met[i];
            let target = &targets[met.target];
            (target.node, target.body, met.face)
        })
        .collect();
    let mut faces = grouped(&ts, &keys, 0..members.len());
    faces.sort_by_key(|face| (walk.met[members[face.first]].target, face.face.2));
    faces
        .iter()
        .map(|face| {
            let (node, body, key) = face.face;
            let name = entity_name(
                eval,
                node,
                EntityRef {
                    body,
                    key: EntityKey::Face(key),
                },
            )?;
            Ok(PickHit {
                name: name.clone(),
                node,
                body,
                t: walk.t0 + face.t,
                point: targets[walk.met[members[face.member]].target]
                    .drawn_at(walk.met[members[face.member]].point),
            })
        })
        .collect()
}

/// **Whether `mark` is in front along `ray`**: offered to the band
/// order beside every crossing of `targets` ([`pick_front`]'s rule),
/// whether it is one of the front. A mark and a crossing are unordered
/// where the mark lies within `K·ε` of the crossing's closed triangle;
/// a point of a drawn edge lies on its own faces, so they never hide it.
///
/// # Errors
///
/// As [`pick_front`], the mark's own target included in the pairing and
/// standing checks; no tie is an error here.
pub fn mark_in_front<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    targets: &[PickTarget<'_>],
    ray: &Ray,
    mark: &Mark<'_>,
) -> Result<bool, HitTestError> {
    let walk = Walk::run(eval, targets, ray, Some(mark))?;
    Ok(walk.mark_inside)
}

/// One admitted crossing of [`Walk`].
#[derive(Clone, Copy, Debug)]
struct Crossed {
    /// Position of its target in the caller's slice.
    target: usize,
    /// Flat (patch-major) triangle position in that target's mesh.
    flat: usize,
    /// The face it belongs to.
    face: FaceKey,
    /// Its parameter along the posed ray.
    t: f64,
    /// The triangle, in its target's coordinates.
    tri: [Point3<f64>; 3],
    /// The triangle's diameter.
    reach: f64,
    /// The point of the triangle it crosses at, in its target's
    /// coordinates.
    point: Point3<f64>,
}

/// The mark of a [`mark_in_front`] walk, read once.
struct MarkRead {
    /// The mark's parameter along the posed ray.
    t: f64,
    /// The mark's point read into each target's coordinates.
    in_target: Vec<Point3<f64>>,
}

/// **One walk of the rule** [`pick_front`] states: the admitted
/// crossings, and the mark where one is offered.
struct Walk {
    /// The caller's parameter at the posed origin.
    t0: f64,
    /// The posed ray carried into each target's coordinates.
    rays: Vec<Ray>,
    /// `K·ε`: beyond it, two points are definitely apart.
    apart: f64,
    /// Every admitted crossing, in the order they were met.
    met: Vec<Crossed>,
    /// The mark, for [`mark_in_front`].
    mark: Option<MarkRead>,
    /// The least parameter met, the mark's included.
    least: f64,
    /// Which crossings are in the front, kept as they are met.
    inside: Vec<bool>,
    /// Whether the mark is in the front.
    mark_inside: bool,
}

impl Walk {
    fn run<T: topo::AtRestPolicy + Decide>(
        eval: &Evaluation<T>,
        targets: &[PickTarget<'_>],
        ray: &Ray,
        mark: Option<&Mark<'_>>,
    ) -> Result<Self, HitTestError> {
        let marked = mark.and_then(|mark| mark.on);
        // The pairing, before any standing is read: a foreign
        // evaluation has an `Ok` value for these node ids too (docs).
        for target in targets.iter().chain(&marked) {
            if let Some(m) = crate::ident::mispaired(target.document, eval.document) {
                return Err(m.into());
            }
        }
        for target in targets.iter().chain(&marked) {
            eval.built(target.node)?;
        }
        // Targets read in their space's coordinates share one space.
        let mut undrawn = targets.iter().filter(|target| !target.drawn);
        if let Some(first) = undrawn.next() {
            for target in undrawn {
                if let Some((a, b)) = eval.across_spaces(first.node, target.node) {
                    return Err(HitTestError::AcrossSpaces { a, b });
                }
            }
        }

        let tolerance = eval.tolerance();
        let (posed, t0) = posed_in_box(ray);
        let from = -t0;
        let rays: Vec<Ray> = targets
            .iter()
            .map(|target| target.ray_in_frame(&posed))
            .collect();
        let length = posed.dir.norm();

        let mark = mark.map(|mark| {
            let ray = mark.on.map_or(posed, |on| on.ray_in_frame(&posed));
            let t = (mark.point - ray.origin).dot(ray.dir) / ray.dir.dot(ray.dir);
            let seen = mark.on.map_or(mark.point, |on| on.drawn_at(mark.point));
            let in_target = targets.iter().map(|target| target.in_mesh(seen)).collect();
            MarkRead { t, in_target }
        });

        // Every target's candidates, one sequence in entry order: the
        // cull below argues over one parameter, and the targets' rays
        // share it.
        let mut waiting: Vec<(usize, Candidate)> = Vec::new();
        for (position, target) in targets.iter().enumerate() {
            let ray = &rays[position];
            waiting.extend(
                target
                    .pick
                    .candidates(ray)
                    .into_iter()
                    .map(|c| (position, c)),
            );
        }
        waiting.sort_unstable_by(|(ta, a), (tb, b)| {
            a.t_enter
                .total_cmp(&b.t_enter)
                .then(ta.cmp(tb))
                .then(a.flat.cmp(&b.flat))
        });

        let least = mark.as_ref().map_or(f64::INFINITY, |mark| mark.t);
        let mut walk = Self {
            t0,
            rays,
            apart: tolerance.k * tolerance.eps,
            mark_inside: mark.is_some(),
            met: Vec::new(),
            mark,
            least,
            inside: Vec::new(),
        };
        // The front's reach: its members' greatest parameter, and their
        // greatest parameter plus their own triangle's diameter.
        let mut reach = walk.reach(length);
        loop {
            let asked = waiting.len();
            let mut aside = Vec::new();
            for (position, cand) in waiting {
                let Some((tri, face)) = targets[position].pick.triangle(&cand) else {
                    // Unreachable: the trees were built over exactly the
                    // patches' triangles.
                    continue;
                };
                let across = diameter(&tri.corners);
                if let Some((last, farthest)) = reach
                    && cand.t_enter
                        > (last + across / length).max(farthest)
                            + (2.0 * across + walk.apart) / length
                {
                    // No crossing of this triangle is unordered with a
                    // member of the front as it stands (docs).
                    aside.push((position, cand));
                    continue;
                }
                if let Some((t, at_point)) = crossed(&walk.rays[position], &tri.corners, from) {
                    walk.met.push(Crossed {
                        target: position,
                        flat: cand.flat,
                        face,
                        t,
                        tri: tri.corners,
                        reach: across,
                        point: at_point,
                    });
                    walk.join();
                    reach = walk.reach(length);
                }
            }
            if aside.len() == asked || aside.is_empty() {
                break;
            }
            waiting = aside;
        }
        Ok(walk)
    }

    /// The front's reach along the posed ray, `None` before anything is
    /// met: the members' greatest parameter, and their greatest
    /// parameter plus their own triangle's diameter over `length`.
    fn reach(&self, length: f64) -> Option<(f64, f64)> {
        let front = self.members();
        if front.is_empty() {
            return None;
        }
        let (mut last, mut farthest) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        for i in front {
            let across = self.met.get(i).map_or(0.0, |met| met.reach);
            last = last.max(self.t(i));
            farthest = farthest.max(self.t(i) + across / length);
        }
        Some((last, farthest))
    }

    /// The parameter of entry `i`: a crossing, or the mark at
    /// `met.len()`.
    fn t(&self, i: usize) -> f64 {
        match self.met.get(i) {
            Some(met) => met.t,
            None => self.mark.as_ref().map_or(f64::NAN, |mark| mark.t),
        }
    }

    /// **Whether the band leaves entries `i` and `j` unordered**: two
    /// crossings by [`unordered`]; the mark and a crossing where the
    /// mark lies within `K·ε` of the crossing's closed triangle, read in
    /// that triangle's coordinates.
    fn tied(&self, i: usize, j: usize) -> bool {
        match (self.met.get(i), self.met.get(j)) {
            (Some(a), Some(b)) => unordered(
                &self.rays,
                self.apart,
                (a.target, a.t, &a.tri),
                (b.target, b.t, &b.tri),
            ),
            (Some(a), None) | (None, Some(a)) => self
                .mark
                .as_ref()
                .is_some_and(|mark| distance_to(mark.in_target[a.target], &a.tri) <= self.apart),
            (None, None) => true,
        }
    }

    /// How many entries there are: the crossings, and the mark.
    fn entries(&self) -> usize {
        self.met.len() + usize::from(self.mark.is_some())
    }

    /// Whether entry `i` is in the front.
    fn member(&self, i: usize) -> bool {
        self.inside.get(i).copied().unwrap_or(self.mark_inside)
    }

    fn set_member(&mut self, i: usize) {
        match self.inside.get_mut(i) {
            Some(inside) => *inside = true,
            None => self.mark_inside = true,
        }
    }

    /// **The front** as positions — crossings, and the mark at
    /// `met.len()`.
    fn members(&self) -> Vec<usize> {
        (0..self.entries()).filter(|&i| self.member(i)).collect()
    }

    /// **The front read whole** ([`front_of`]), from the least `t` up.
    fn settle(&mut self) {
        let ts: Vec<f64> = (0..self.entries()).map(|i| self.t(i)).collect();
        self.least = ts.iter().copied().fold(f64::INFINITY, f64::min);
        let front = front_of(&ts, |i, j| self.tied(i, j));
        self.inside = vec![false; self.met.len()];
        self.mark_inside = false;
        for i in front {
            self.set_member(i);
        }
    }

    /// **The crossing just met, joined to the front.** A new least
    /// parameter reads the front whole again. Otherwise the closure is
    /// what it was plus whatever the new crossing joins it to: a chain
    /// from the least to the new crossing that left the old front would
    /// need an unordered pair from a member to a non-member, and the
    /// only new pairs are the new crossing's.
    fn join(&mut self) {
        let k = self.met.len() - 1;
        self.inside.push(false);
        let t = self.met[k].t;
        if t < self.least {
            self.settle();
            return;
        }
        let entries = self.entries();
        let joins =
            t == self.least || (0..entries).any(|i| i != k && self.member(i) && self.tied(i, k));
        if !joins {
            return;
        }
        self.set_member(k);
        let mut open = vec![k];
        while let Some(i) = open.pop() {
            let joined: Vec<usize> = (0..entries)
                .filter(|&j| !self.member(j) && self.tied(i, j))
                .collect();
            for j in joined {
                self.set_member(j);
                open.push(j);
            }
        }
    }
}

/// **The front of a set of crossings**: the positions at the least `t`,
/// and every position joined to one of them through a chain of `tied`
/// pairs, ascending. A function of the set: no position's place in the
/// slice reaches it, and a position joins it through any member, not
/// only through the least.
fn front_of(ts: &[f64], tied: impl Fn(usize, usize) -> bool) -> Vec<usize> {
    let least = ts.iter().copied().fold(f64::INFINITY, f64::min);
    let mut inside: Vec<bool> = ts.iter().map(|&t| t == least).collect();
    let mut open: Vec<usize> = (0..ts.len()).filter(|&i| inside[i]).collect();
    while let Some(i) = open.pop() {
        let joined: Vec<usize> = (0..ts.len())
            .filter(|&j| !inside[j] && tied(i, j))
            .collect();
        for j in joined {
            inside[j] = true;
            open.push(j);
        }
    }
    (0..ts.len()).filter(|&i| inside[i]).collect()
}

/// **The posed ray**: the caller's, with its origin moved forward to
/// where it enters the session box when it starts outside, and the
/// caller's parameter at that point — what [`pick_front`] carries into
/// each target ([`PickTarget::ray_in_frame`]).
///
/// A target's ray is the posed ray carried through the inverse of the
/// map the target is drawn under. Carried from an origin inside the
/// box, that carry is a short chain on in-box coordinates, whose
/// rounding the run's admission rule fits inside the band's headroom
/// (`crates/geom-core/README.md`, "Float rounding"); carried from a far
/// eye it would round by the eye's distance. A ray that never enters
/// the box meets nothing drawn, and is left as handed. That rests on
/// everything drawn being inside the box: IDENTITY DI5 refuses a
/// gesture that would carry a picture past it, and the frames written
/// without a gesture are
/// `work/vgeom/a-frame-written-without-a-gesture-is-not-asked-the-session-box.md`.
// Public to `resolve`'s test-support re-export alone.
#[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
#[doc(hidden)]
#[must_use]
pub fn posed_in_box(ray: &Ray) -> (Ray, f64) {
    let reach = geom_core::tolerance::SESSION_BOX_EXTENT;
    let origin = ray.origin.to_array();
    if origin.iter().all(|c| c.abs() <= reach) {
        return (*ray, 0.0);
    }
    let dir = ray.dir.to_array();
    let (mut enter, mut leave) = (0.0_f64, f64::INFINITY);
    for (o, d) in origin.into_iter().zip(dir) {
        if d == 0.0 {
            if o.abs() > reach {
                return (*ray, 0.0);
            }
            continue;
        }
        let (a, b) = ((-reach - o) / d, (reach - o) / d);
        enter = enter.max(a.min(b));
        leave = leave.min(a.max(b));
    }
    let enters = enter <= leave;
    if enters {
        let origin = ray.origin + ray.dir * enter;
        (
            Ray {
                origin,
                dir: ray.dir,
            },
            enter,
        )
    } else {
        (*ray, 0.0)
    }
}

/// The point of `ray` at `t`.
fn at(ray: &Ray, t: f64) -> Point3<f64> {
    ray.origin + ray.dir * t
}

/// The longest of a triangle's three edges.
fn diameter(&[a, b, c]: &[Point3<f64>; 3]) -> f64 {
    (b - a).norm().max((c - b).norm()).max((a - c).norm())
}

/// **A triangle's corners in one order whatever order they came in**:
/// ascending by `x`, then `y`, then `z` ([`f64::total_cmp`]), so every
/// labelling of one triangle reads one normal, bit for bit.
fn canonical(tri: &[Point3<f64>; 3]) -> [Point3<f64>; 3] {
    let mut corners = *tri;
    corners.sort_unstable_by(|p, q| {
        p.x.total_cmp(&q.x)
            .then(p.y.total_cmp(&q.y))
            .then(p.z.total_cmp(&q.z))
    });
    corners
}

/// **How far `p` lies from the closed triangle**: from its plane where
/// it projects inside, else from the nearest edge — a length, and
/// continuous across the two arms. A triangle with no area is its three
/// segments.
fn distance_to(p: Point3<f64>, tri: &[Point3<f64>; 3]) -> f64 {
    let [a, b, c] = canonical(tri);
    let n = (b - a).cross(c - a);
    let nn = n.dot(n);
    let edges = [(a, b), (b, c), (c, a)];
    if nn > 0.0
        && edges
            .iter()
            .all(|&(x, y)| n.dot((y - x).cross(p - x)) >= 0.0)
    {
        return n.dot(p - a).abs() / nn.sqrt();
    }
    edges
        .iter()
        .map(|&(x, y)| {
            let e = y - x;
            let ee = e.dot(e);
            let s = if ee > 0.0 {
                ((p - x).dot(e) / ee).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (p - (x + e * s)).norm()
        })
        .fold(f64::INFINITY, f64::min)
}

/// **The ray/triangle crossing**, at `f64` as if exact
/// (`[simple.conditioned]`): the parameter at which `ray` crosses the
/// CLOSED triangle at `t ≥ 0`, or `None`.
///
/// **Whether the ray meets the triangle is the ray's side of each
/// edge**, the sign of the orientation `dir · ((p − o) × (q − o))` of
/// the ray's line about the edge `p → q`, read exactly ([`side_of`]):
/// the ray meets the closed triangle where no two disagree. Exact signs
/// make the verdict the real one for the `f64` ray in hand: a triangle
/// relabelled by a rotation or a reflection of its corners gets the
/// same verdict, a ray down an edge two triangles share is on both or
/// between neither, and a ray through a vertex meets the triangles of
/// its fan. It meets the triangle at any slope; a ray lying exactly in
/// the triangle's plane (all three orientations zero) crosses nothing
/// there, and the triangle's edges and neighbours answer for it.
///
/// **Where it meets the triangle is a point of the triangle**
/// ([`crossed`]), and the parameter is that point's along the ray.
///
/// A triangle with no area, a ray with no direction and any NaN are
/// misses; so is a crossing whose parameter is not finite.
#[must_use]
pub fn ray_triangle(ray: &Ray, tri: &[Point3<f64>; 3]) -> Option<f64> {
    crossed(ray, tri, 0.0).map(|(t, _)| t)
}

/// [`ray_triangle`] at parameters from `from` on, with the point of
/// the triangle it is read off — what [`pick_front`] asks of the posed
/// ray, whose `from` is the caller's origin. **Test support**: the door
/// a reference loop reads the posed ray with.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn ray_triangle_from(
    ray: &Ray,
    tri: &[Point3<f64>; 3],
    from: f64,
) -> Option<(f64, Point3<f64>)> {
    crossed(ray, tri, from)
}

/// **The crossing as a point of the triangle, and its parameter.**
///
/// Whether it crosses is the three exact sides ([`side_of`]). Where it
/// does, each corner's weight is the orientation about the edge
/// opposite it, **read beside that edge**: from the ray's point nearest
/// the edge's lesser endpoint ([`lesser`]), not from the ray's origin.
/// The orientation is the same at every point of the ray's line, but
/// its rounding is the size of the vectors it crosses: read from a far
/// origin it rounds by the square of the origin's distance over the
/// edge's length, read beside the edge by the edge's own size. A weight
/// whose exact side is on the edge is zero, and one whose `f64` reading
/// has the other sign from its exact side is clamped to zero.
///
/// The point is `Σ (wᵢ / Σw) · cornerᵢ`, a convex combination of the
/// corners, so it lies on the triangle at every slope, and its only
/// division is a weight over the sum that bounds it. The parameter is
/// that point's along the ray. The corners are read in one order
/// ([`canonical`]), so every labelling of a triangle answers one point.
/// Whether the crossing is ahead of `from` is the side of the plane the
/// ray's point at `from` is on, so a ray starting on a triangle crosses
/// it at `t = 0`.
fn crossed(ray: &Ray, tri: &[Point3<f64>; 3], from: f64) -> Option<(f64, Point3<f64>)> {
    let [a, b, c] = canonical(tri);
    let d = ray.dir;
    let n = (b - a).cross(c - a);
    let (nn, dd) = (n.dot(n), d.dot(d));
    if !(nn > 0.0 && nn.is_finite() && dd > 0.0 && dd.is_finite()) {
        return None;
    }
    // Which side of each edge `p → q` the ray's line passes, exactly
    // ([`side_of`]); and each corner's weight, the orientation about the
    // edge opposite it read beside that edge.
    let sides = [
        side_of(ray, b, c)?,
        side_of(ray, c, a)?,
        side_of(ray, a, b)?,
    ];
    let sign = if sides.iter().all(|&s| s >= 0) {
        1
    } else if sides.iter().all(|&s| s <= 0) {
        -1
    } else {
        return None;
    };
    if sides == [0, 0, 0] {
        // The ray lies in the triangle's plane.
        return None;
    }
    let near = |p: Point3<f64>, q: Point3<f64>| {
        let low = lesser(p, q);
        let o = ray.origin + d * ((low - ray.origin).dot(d) / dd);
        d.dot((p - o).cross(q - o))
    };
    let read = [near(b, c), near(c, a), near(a, b)];
    let signed = f64::from(sign);
    let mut w = [0.0; 3];
    for i in 0..3 {
        if sides[i] * sign > 0 {
            w[i] = (signed * read[i]).max(0.0);
        }
    }
    let mut sum = w[0] + w[1] + w[2];
    if sum == 0.0 {
        // Every weight read beside its edge rounded to nothing while an
        // exact side is off its edge: the corners off their edges share
        // the crossing equally, a point of the triangle.
        w = sides.map(|s| if s * sign > 0 { 1.0 } else { 0.0 });
        sum = w[0] + w[1] + w[2];
    }
    let point = a + (b - a) * (w[1] / sum) + (c - a) * (w[2] / sum);
    let t = (point - ray.origin).dot(d) / dd;
    // Ahead of `from` where the ray's point at `from` is on the near
    // side of the plane, or on it: a sign of a height, rather than of a
    // parameter read off a point a rounding away from the origin.
    let slope = n.dot(d);
    let height = n.dot(a - ray.origin) - from * slope;
    let ahead = slope == 0.0 || height == 0.0 || (height > 0.0) == (slope > 0.0);
    (ahead && t.is_finite()).then_some((t, point))
}

/// **Which side of the edge `p → q` the ray's line passes, exactly**:
/// the sign of `dir · ((p − o) × (q − o))`, `o` the ray's origin, in
/// real arithmetic on the `f64` inputs
/// ([`geom_core::exact::line_side`]). Swapping `p` and `q` negates that
/// value exactly, so two triangles sharing an edge read opposite sides
/// of it, and the sides about one vertex are the one exact line's, so a
/// ray through a vertex meets its fan. `None` where a coordinate is not
/// finite.
fn side_of(ray: &Ray, p: Point3<f64>, q: Point3<f64>) -> Option<i8> {
    let arr = |x: Point3<f64>| [x.x, x.y, x.z];
    let dir = [ray.dir.x, ray.dir.y, ray.dir.z];
    geom_core::exact::line_side(dir, arr(ray.origin), arr(p), arr(q)).map(|o| o as i8)
}

/// The lesser of two corners in [`canonical`]'s order.
fn lesser(p: Point3<f64>, q: Point3<f64>) -> Point3<f64> {
    let order =
        p.x.total_cmp(&q.x)
            .then(p.y.total_cmp(&q.y))
            .then(p.z.total_cmp(&q.z));
    if order.is_le() { p } else { q }
}

/// **One face's share of an answer**: the face its members name, the
/// least parameter among them, and where in the offered slice those
/// readings come from.
// Public to `resolve`'s test-support re-export alone.
#[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceAnswer<K> {
    /// The key every member of this group carries.
    pub face: K,
    /// The least parameter among the members.
    pub t: f64,
    /// The position, in the offered slice, of the member `t` was read
    /// from: the earlier position at an equality. It is the member
    /// whose POINT the caller reports.
    pub member: usize,
    /// The position, in the offered slice, where this face was first
    /// met. Groups are listed in this order, which is the caller's own.
    pub first: usize,
    /// How many members of the front named this face.
    pub members: usize,
}

/// **What the front says**, once `answer_of` has grouped it by face.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum Answer<K> {
    /// Nothing crossed: the typed miss.
    Miss,
    /// The front named one face, which is the answer.
    One(FaceAnswer<K>),
    /// The front named more than one face: the tie, in first-met order.
    Ambiguous(Vec<FaceAnswer<K>>),
}

#[cfg(any(test, feature = "test-support"))]
impl<K> Answer<K> {
    /// The faces this answer names, in the order it lists them: none
    /// for the miss, one for a hit, the whole tie for a refusal.
    pub fn faces(self) -> Vec<FaceAnswer<K>> {
        match self {
            Self::Miss => Vec::new(),
            Self::One(one) => vec![one],
            Self::Ambiguous(faces) => faces,
        }
    }
}

/// **Whether the band leaves two crossings unordered**: either one's
/// point within `K·ε` (`apart`) of the other's closed triangle, the
/// point read off the other's own ray at its own parameter — so a
/// crossing is read in the coordinates of the triangle it is held
/// against. Each crossing is `(its ray in rays, its parameter, its
/// triangle)`. Both halves are needed: a steep crossing's point can lie
/// within the band of a grazing face's triangle while that face's
/// crossing, far along the ray, lies nowhere near the steep one's.
fn unordered(
    rays: &[Ray],
    apart: f64,
    (ray_a, t_a, tri_a): (usize, f64, &[Point3<f64>; 3]),
    (ray_b, t_b, tri_b): (usize, f64, &[Point3<f64>; 3]),
) -> bool {
    distance_to(at(&rays[ray_b], t_a), tri_b) <= apart
        || distance_to(at(&rays[ray_a], t_b), tri_a) <= apart
}

/// **One admitted crossing offered to `answer_of`**: which of the
/// rays it was met on, its parameter there ([`ray_triangle`]), its
/// triangle in that ray's coordinates, and the key saying which face
/// it belongs to.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct Met<K> {
    /// Its ray's position in the rays offered.
    pub ray: usize,
    /// Its parameter along that ray.
    pub t: f64,
    /// The triangle it crosses, in that ray's coordinates.
    pub tri: [Point3<f64>; 3],
    /// The face it names; compared for equality alone.
    pub face: K,
}

/// **The door's rule for a reference loop** — test support: the front
/// of `met` (`front_of` over `unordered`, [`pick_front`]'s rule)
/// grouped by the face each crossing names (`grouped`), the same
/// three functions the door runs.
///
/// `rays` is one ray read into each set of coordinates a crossing was
/// met in — every one the same ray, carried, so they share one
/// parameter — and `met` every admitted crossing, in the order the
/// caller wants the answer LISTED in. A reference loop keeps its own
/// candidate ENUMERATION, which is what makes it a reference.
/// Positions in the returned [`FaceAnswer`]s index `met`.
#[cfg(any(test, feature = "test-support"))]
pub fn answer_of<K: Clone + PartialEq>(
    rays: &[Ray],
    met: &[Met<K>],
    tolerance: geom_core::Tolerance,
) -> Answer<K> {
    let apart = tolerance.k * tolerance.eps;
    let ts: Vec<f64> = met.iter().map(|m| m.t).collect();
    let keys: Vec<K> = met.iter().map(|m| m.face.clone()).collect();
    let front = front_of(&ts, |i, j| {
        let (a, b) = (&met[i], &met[j]);
        unordered(rays, apart, (a.ray, a.t, &a.tri), (b.ray, b.t, &b.tri))
    });
    let groups = grouped(&ts, &keys, front);
    match <[FaceAnswer<K>; 1]>::try_from(groups) {
        Ok([only]) => Answer::One(only),
        Err(groups) if groups.is_empty() => Answer::Miss,
        Err(groups) => Answer::Ambiguous(groups),
    }
}

/// The members of a front, grouped by the key each carries, in
/// first-met order: one [`FaceAnswer`] per key, at its members' least
/// parameter.
fn grouped<K: Clone + PartialEq>(
    ts: &[f64],
    keys: &[K],
    members: impl IntoIterator<Item = usize>,
) -> Vec<FaceAnswer<K>> {
    let mut groups: Vec<FaceAnswer<K>> = Vec::new();
    for i in members {
        match groups.iter_mut().find(|group| group.face == keys[i]) {
            Some(group) => {
                if ts[i] < group.t {
                    group.t = ts[i];
                    group.member = i;
                }
                group.members += 1;
            }
            None => groups.push(FaceAnswer {
                face: keys[i].clone(),
                t: ts[i],
                member: i,
                first: i,
                members: 1,
            }),
        }
    }
    groups
}

/// A node's two keys, a value's or a family's, as the pick memo keys a
/// node's mesh by them.
struct Keys {
    content_key: crate::eval::ContentKey,
    naming_key: crate::eval::NamingKey,
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    //! The table level's arms no picture reaches, and the crossing and
    //! the band rule on fixtures a mesh does not produce. The rest of
    //! [`PickMemo`] is pinned by `viewer`'s `index_memo` differential.

    use bvh::Ray;
    use geom_core::{Point3, Tol, Tolerance, Vec3};
    use mesh::tessellate_with;
    use test_utils::fuzz;

    use crate::test_support::{aimed, det_and_conditioning, down_from};

    use super::{
        Answer, MeshPick, MeshPickError, Met, PickMemo, PickTable, answer_of, at, crossed,
        distance_to, ray_triangle,
    };

    fn band() -> Tolerance {
        Tol::witness().get()
    }

    fn unit_prism() -> topo::AtRestBody<f64> {
        let cube = sweep::test_support::cube::<f64>(1.0, Tol::witness());
        topo::test_support::finished("the unit prism", cube, Tol::witness())
    }

    /// A patch the memo holds no entry for is built every time and
    /// stored nowhere: there is no identity to serve it under, so a
    /// second ask builds a second table rather than finding the first.
    #[test]
    fn a_patch_with_no_entry_identity_is_built_and_never_stored() {
        let mut memo = PickMemo::new();
        let build = || {
            Ok::<_, MeshPickError>(PickTable {
                tris: Vec::new(),
                tree: bvh::Bvh::build(&[]),
                hull: bvh::Aabb::poison(),
            })
        };
        let first = memo.table(None, 0, build).expect("the build succeeds");
        let second = memo.table(None, 0, build).expect("the build succeeds");
        assert!(
            !std::sync::Arc::ptr_eq(&first, &second),
            "with no identity there is nothing to serve: two builds, two tables"
        );
        assert_eq!(memo.table_len(), 0, "and nothing was stored");
        assert_eq!((memo.table_hits(), memo.table_misses()), (0, 2));
    }

    /// The stored table IS served — the build closure is never called
    /// on a hit — and it is served under the identity the tessellation
    /// reported, not under the digest.
    #[test]
    fn a_stored_table_is_served_without_building() {
        let body = unit_prism();
        let mut memo = PickMemo::new();
        let tess = tessellate_with(&body, 0.5, Tol::witness(), &mut memo.patches)
            .expect("the prism meshes");
        let id = tess.keys.stored(0).expect("the first face was stored");
        let patch = &tess.mesh.patches[0];
        let count = patch.triangles.len();
        let built = memo
            .table(Some(id), count, || PickTable::build(&tess.mesh, 0, patch))
            .expect("the build succeeds");
        let served = memo
            .table(Some(id), count, || {
                panic!("a hit must not build");
            })
            .expect("the memo answers");
        assert!(std::sync::Arc::ptr_eq(&built, &served));
        assert_eq!((memo.table_hits(), memo.table_misses()), (1, 1));
    }

    /// **A patch split where the patches join is never served a stored
    /// table.** The rod sliver through one memo over three pictures, each
    /// face answered from the patch memo after the first and each split
    /// again where the patches join: a split patch names no entry
    /// (`mesh::PatchKeys::stored`), so its table is built every picture,
    /// the others are served from the second on, and the index is the one
    /// a build of every table makes.
    #[test]
    fn a_patch_split_where_the_patches_join_is_built_every_picture() {
        let body = topo::test_support::finished(
            "the rod sliver",
            sweep::test_support::rod_sliver(Tol::witness()),
            Tol::witness(),
        );
        let mut memo = PickMemo::new();
        for picture in 0..3 {
            let tess = tessellate_with(&body, 2e-2, Tol::witness(), &mut memo.patches)
                .expect("the sliver meshes");
            let n = tess.mesh.patches.len();
            let split = (0..n).filter(|&i| tess.keys.stored(i).is_none()).count();
            assert!(
                split >= 2,
                "picture {picture}: the join split both faces of the arc"
            );
            let served = MeshPick::build_with(&tess.mesh, &tess.keys, &mut memo)
                .expect("the memoised index builds");
            let fresh = MeshPick::build_every_table(&tess.mesh).expect("the index builds");
            assert_eq!(
                format!("{served:?}"),
                format!("{fresh:?}"),
                "picture {picture}: the memoised index is the fresh one"
            );
            let want = if picture == 0 {
                (0, n)
            } else {
                (n - split, split)
            };
            assert_eq!(
                (memo.table_hits(), memo.table_misses()),
                want,
                "picture {picture}: split patches built, the rest served"
            );
            memo.end_picture();
        }
    }

    /// A served table whose triangle count is not the mesh patch's
    /// would mean the identity named another patch's geometry — a
    /// broken threading, not a state, so it announces itself (D9)
    /// instead of desynchronising the flat positions the refusal's
    /// list is stated in.
    #[test]
    #[should_panic(expected = "triangles and the mesh's patch has")]
    fn a_served_table_that_is_not_this_patchs_panics() {
        let body = unit_prism();
        let mut memo = PickMemo::new();
        let tess = tessellate_with(&body, 0.5, Tol::witness(), &mut memo.patches)
            .expect("the prism meshes");
        let id = tess.keys.stored(0).expect("the first face was stored");
        let patch = &tess.mesh.patches[0];
        let count = patch.triangles.len();
        memo.table(Some(id), count, || PickTable::build(&tess.mesh, 0, patch))
            .expect("the build succeeds");
        let _ = memo.table(Some(id), count + 1, || {
            panic!("the guard fires before the build")
        });
    }

    // ---------------- the exact test's own rows ----------------
    //
    /// The hit a well-conditioned interior crossing owes: met, at
    /// `reach` to the test's own accuracy (`~u / conditioning`
    /// relative), which for conditioning ≥ 1e-7 is under 1e-8 —
    /// asserted at 1e-6 so the row reads the class, not the ULP.
    fn assert_interior_hit(ray: &Ray, tri: &[Point3<f64>; 3], reach: f64, what: &str) {
        let t = ray_triangle(ray, tri).unwrap_or_else(|| {
            panic!(
                "{what}: a well-conditioned interior hit refused; {ray:?} {tri:?}; {}",
                fuzz::replay()
            )
        });
        assert!(
            ((t - reach) / reach).abs() < 1e-6,
            "{what}: t = {t} for a hit at {reach}; {ray:?} {tri:?}; {}",
            fuzz::replay()
        );
    }

    /// **A well-conditioned interior hit is accepted, general
    /// position.** Random triangles; a ray aimed at an interior
    /// point (`u, v ∈ [0.15, 0.6]`, `u + v ≤ 0.85`) with an
    /// out-of-plane component from `1e-6` to `1e-2` of the normal, so
    /// the conditioning spans the near-tangent crossings a pick makes
    /// looking along a face. Every draw with conditioning ≥ 1e-7 is a
    /// hit at `reach`. Shape: counterexample search (varying seed,
    /// effort dial); the static witness is the fixture row above.
    #[test]
    fn a_well_conditioned_interior_hit_is_accepted() {
        let mut rng = fuzz::start("pick: interior hits in general position");
        for _ in 0..fuzz::scaled(20_000) {
            let pt = |r: &mut fuzz::Rng| {
                Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0))
            };
            let tri = [pt(&mut rng), pt(&mut rng), pt(&mut rng)];
            let (bu, bv) = (rng.range(0.15, 0.6), rng.range(0.15, 0.6));
            if bu + bv > 0.85 {
                continue;
            }
            let (e1, e2) = (tri[1] - tri[0], tri[2] - tri[0]);
            let target = tri[0] + e1 * bu + e2 * bv;
            let inplane = e1 * rng.range(-1.0, 1.0) + e2 * rng.range(-1.0, 1.0);
            let dir: Vec3<f64> = inplane + e1.cross(e2) * 10f64.powf(rng.range(-6.0, -2.0));
            let reach = rng.range(0.5, 4.0);
            let ray = aimed(target, dir, reach);
            if det_and_conditioning(&ray, &tri).1 < 1e-7 {
                continue;
            }
            assert_interior_hit(&ray, &tri, reach, "general position");
        }
    }

    /// **A well-conditioned interior hit is accepted on an axis-planar
    /// triangle** — a flat cap, an extruded planar face, any
    /// sketch-plane geometry — whose own box has zero (or 1e-14 to
    /// 1e-6) extent along one axis. This is the geometry on which a
    /// guard comparing the rounded `t` against the box's entry refused
    /// 7% of interior hits; the crossing reads no box.
    #[test]
    fn a_flat_triangles_interior_hits_are_accepted() {
        axis_planar_interior_hits(&mut fuzz::start(AXIS_PLANAR));
    }

    /// The label of [`a_flat_triangles_interior_hits_are_accepted`]'s
    /// stream.
    const AXIS_PLANAR: &str = "pick: interior hits on axis-planar triangles";

    /// **A draw of [`a_flat_triangles_interior_hits_are_accepted`] that
    /// misses its parameter**, pinned red at every ε: on seed
    /// `0x50a1039edb18f7b5` a hit at 2.8990773847605107 reads
    /// `t = 2.8990700121127175`, off by 2.5e-6 of the reach where the row
    /// allows 1e-6 (`work/vgeom/an-axis-planar-pick-reads-its-parameter-off-by-more-than-the-row-allows.md`).
    /// The random row meets it only on that seed.
    #[test]
    fn a_flat_triangles_interior_hits_are_accepted_on_a_found_seed() {
        test_utils::pinned_red::row(
            geom_core::Tol::witness().eps(),
            &test_utils::pinned_red::every_row(),
            "an axis-planar hit's parameter",
            &["axis-planar: t = 2.8990700121127175 for a hit at 2.8990773847605107"],
            || {
                axis_planar_interior_hits(&mut fuzz::pinned_sweep(
                    AXIS_PLANAR,
                    0x50a1_039e_db18_f7b5,
                ))
            },
        );
    }

    /// The draws [`a_flat_triangles_interior_hits_are_accepted`] reads.
    fn axis_planar_interior_hits(rng: &mut fuzz::Rng) {
        for _ in 0..fuzz::scaled(20_000) {
            let zc = rng.range(-1.0, 1.0);
            let thick = if rng.below(2) == 0 {
                0.0
            } else {
                10f64.powf(rng.range(-14.0, -6.0))
            };
            let a = Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), zc);
            let zb = zc + thick * rng.unit();
            let b = Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), zb);
            let zcc = zc + thick * rng.unit();
            let c = Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), zcc);
            let tri = [a, b, c];
            let (bu, bv) = (rng.range(0.15, 0.6), rng.range(0.15, 0.6));
            if bu + bv > 0.85 {
                continue;
            }
            let (e1, e2) = (b - a, c - a);
            let target = a + e1 * bu + e2 * bv;
            let inplane = e1 * rng.range(-1.0, 1.0) + e2 * rng.range(-1.0, 1.0);
            let dir: Vec3<f64> = inplane + e1.cross(e2) * 10f64.powf(rng.range(-8.0, -2.0));
            let reach = rng.range(0.5, 4.0);
            let ray = aimed(target, dir, reach);
            if det_and_conditioning(&ray, &tri).1 < 1e-7 {
                continue;
            }
            assert_interior_hit(&ray, &tri, reach, "axis-planar");
        }
    }

    /// **A fan-triangulated cap accepts every interior hit**: the
    /// shape a tessellator emits for a round planar face — 64 thin
    /// axis-planar wedges at a non-dyadic height — picked nearly
    /// edge-on. A point in a wedge's OPEN interior is shared by no
    /// sibling, so a refusal there is a lost pick, not a moved one.
    #[test]
    fn a_fan_triangulated_cap_accepts_its_interior_hits() {
        let z = 0.5772156649015329;
        let n = 64usize;
        let centre = Point3::new(0.0, 0.0, z);
        let rim: Vec<Point3<f64>> = (0..n)
            .map(|i| {
                let a = (i as f64) * std::f64::consts::TAU / (n as f64);
                Point3::new(a.cos(), a.sin(), z)
            })
            .collect();
        let tris: Vec<[Point3<f64>; 3]> =
            (0..n).map(|i| [centre, rim[i], rim[(i + 1) % n]]).collect();
        let mut rng = fuzz::start("pick: interior hits on a fan-triangulated cap");
        for _ in 0..fuzz::scaled(20_000) {
            let tri = tris[rng.below(n)];
            let (bu, bv) = (rng.range(0.15, 0.6), rng.range(0.15, 0.6));
            if bu + bv > 0.85 {
                continue;
            }
            let target = tri[0] + (tri[1] - tri[0]) * bu + (tri[2] - tri[0]) * bv;
            let slope = 10f64.powf(rng.range(-6.0, -1.5));
            let theta = rng.range(0.0, std::f64::consts::TAU);
            let dir = Vec3::new(theta.cos(), theta.sin(), -slope);
            let reach = rng.range(0.5, 3.0);
            let ray = aimed(target, dir, reach);
            if det_and_conditioning(&ray, &tri).1 < 1e-7 {
                continue;
            }
            assert_interior_hit(&ray, &tri, reach, "fan cap");
        }
    }

    /// **The prism's cap answers an edge-on pick**, through the
    /// service's own candidate loop over [`MeshPick`]: the unit prism
    /// tessellated at δ = 0.01 and moved to a non-dyadic place, a
    /// target in the interior of its top cap, a ray descending onto it
    /// at a slope from 1e-5 to
    /// 1e-1.5 — above the cap until it lands,
    /// so the cap is the first and only face on the way. The nearest
    /// accepted candidate is the cap at `reach`.
    #[test]
    fn the_prism_cap_answers_an_edge_on_pick() {
        let body = unit_prism();
        let mut pmemo = mesh::PatchMemo::new();
        let mut mesh = tessellate_with(&body, 0.01, Tol::witness(), &mut pmemo)
            .expect("the prism tessellates")
            .mesh;
        let off = Vec3::new(0.3141592653589793, 0.2718281828459045, 0.5772156649015329);
        for p in &mut mesh.positions {
            *p = *p + off;
        }
        let index = MeshPick::build(&mesh).expect("the prism indexes");
        let mut rng = fuzz::start("pick: the prism cap edge-on");
        for _ in 0..fuzz::scaled(5_000) {
            let target = Point3::new(
                rng.range(0.15, 0.85) + off.x,
                rng.range(0.15, 0.85) + off.y,
                1.0 + off.z,
            );
            let slope = 10f64.powf(rng.range(-5.0, -1.5));
            let theta = rng.range(0.0, std::f64::consts::TAU);
            let dir = Vec3::new(theta.cos(), theta.sin(), -slope);
            let reach = rng.range(0.5, 3.0);
            let ray = aimed(target, dir, reach);
            let mut best: Option<f64> = None;
            for cand in index.candidates(&ray) {
                let (tri, _) = index.triangle(&cand).expect("a built candidate");
                if let Some(t) = ray_triangle(&ray, &tri.corners)
                    && best.is_none_or(|b| t < b)
                {
                    best = Some(t);
                }
            }
            let t = best.unwrap_or_else(|| {
                panic!(
                    "the cap is missed at {target:?} along {dir:?}; {}",
                    fuzz::replay()
                )
            });
            assert!(
                ((t - reach) / reach).abs() < 1e-6,
                "the nearest candidate is not the cap at {reach}: t = {t}; {}",
                fuzz::replay()
            );
        }
    }

    /// **The closed triangle, pinned one ULP each way.** An axis-aligned
    /// fixture whose arithmetic is exact: the triangle `(1, 1, 1)`,
    /// `(5, 1, 1)`, `(1, 5, 1)` and a ray straight down, so every edge's
    /// orientation and the parameter are computed without a rounding. A
    /// ray ON an edge, at a corner, or starting on the plane is met; one
    /// ULP past any of them is not. A static witness (§8 shape 2).
    #[test]
    fn the_closed_triangle_is_met_at_its_bounds_and_missed_one_ulp_past() {
        let tri = [
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(5.0, 1.0, 1.0),
            Point3::new(1.0, 5.0, 1.0),
        ];
        let down = |x: f64, y: f64, z: f64| Ray {
            origin: Point3::new(x, y, z),
            dir: Vec3::new(0.0, 0.0, -1.0),
        };
        let below_one = 1.0_f64.next_down();
        let above_three = 3.0_f64.next_up();
        for (ray, met, what) in [
            (down(2.0, 2.0, 3.0), Some(2.0), "the interior"),
            (down(2.0, 1.0, 3.0), Some(2.0), "the edge y = 1"),
            (down(2.0, below_one, 3.0), None, "one ULP below y = 1"),
            (down(1.0, 2.0, 3.0), Some(2.0), "the edge x = 1"),
            (down(below_one, 2.0, 3.0), None, "one ULP below x = 1"),
            (down(3.0, 3.0, 3.0), Some(2.0), "the hypotenuse"),
            (
                down(3.0, above_three, 3.0),
                None,
                "one ULP past the hypotenuse",
            ),
            (down(1.0, 1.0, 3.0), Some(2.0), "the corner"),
            (down(2.0, 2.0, 1.0), Some(0.0), "an origin on the plane"),
            (
                down(2.0, 2.0, below_one),
                None,
                "an origin one ULP behind it",
            ),
        ] {
            assert_eq!(ray_triangle(&ray, &tri), met, "{what}");
        }
    }

    /// **The verdict does not read the corners' labelling.** Random
    /// triangles and rays aimed at a corner, a point of an edge, or a
    /// point inside or just outside — transverse to the plane, or at a
    /// slope down to 1e-12: all six labellings of the corners give one
    /// verdict, and one parameter to the bit. Shape: counterexample
    /// search.
    #[test]
    fn every_labelling_of_a_triangle_gets_one_verdict() {
        let mut rng = fuzz::start("pick: a relabelled triangle");
        for _ in 0..fuzz::scaled(5_000) {
            let pt = |r: &mut fuzz::Rng| {
                Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0))
            };
            let [a, b, c] = [pt(&mut rng), pt(&mut rng), pt(&mut rng)];
            let (e1, e2) = (b - a, c - a);
            let target = match rng.below(4) {
                0 => [a, b, c][rng.below(3)],
                1 => a + e1 * rng.unit(),
                2 => a + e1 * rng.range(0.0, 0.5) + e2 * rng.range(0.0, 0.5),
                _ => a + e1 * rng.range(-0.1, 1.1) + e2 * rng.range(-0.1, 1.1),
            };
            let normal = e1.cross(e2);
            let normal = normal * (1.0 / normal.norm());
            let dir = if rng.below(2) == 0 {
                normal + e1 * rng.range(-1.0, 1.0) + e2 * rng.range(-1.0, 1.0)
            } else {
                // A shallow slope, down to a millionth of a millionth.
                let along = e1 * (1.0 / e1.norm());
                let sine = 10f64.powf(rng.range(-12.0, -2.0));
                along * (1.0 - sine * sine).sqrt() + normal * sine
            };
            let ray = aimed(target, dir, rng.range(0.5, 4.0));
            let verdicts: Vec<Option<u64>> = [
                [a, b, c],
                [b, c, a],
                [c, a, b],
                [a, c, b],
                [c, b, a],
                [b, a, c],
            ]
            .iter()
            .map(|tri| ray_triangle(&ray, tri).map(f64::to_bits))
            .collect();
            assert!(
                verdicts.iter().all(|&v| v == verdicts[0]),
                "{verdicts:?} for {ray:?} onto {:?}; {}",
                [a, b, c],
                fuzz::replay()
            );
        }
    }

    /// **The exact oracle on integer coordinates**: whether the ray
    /// `o + t·d`, `t ≥ 0`, meets the closed triangle, by the signs of the
    /// three edge orientations and of the plane side, in `i128`.
    fn exactly_met(o: [i128; 3], d: [i128; 3], [a, b, c]: [[i128; 3]; 3]) -> bool {
        let sub = |p: [i128; 3], q: [i128; 3]| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        let cross = |u: [i128; 3], v: [i128; 3]| {
            [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ]
        };
        let dot = |u: [i128; 3], v: [i128; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
        let side = |p, q| dot(d, cross(sub(p, o), sub(q, o))).signum();
        let sides = [side(b, c), side(c, a), side(a, b)];
        let one_signed = sides.iter().all(|&s| s >= 0) || sides.iter().all(|&s| s <= 0);
        let n = cross(sub(b, a), sub(c, a));
        let (height, slope) = (dot(n, sub(a, o)).signum(), dot(n, d).signum());
        let ahead = slope == 0 || height == 0 || height == slope;
        one_signed && sides != [0, 0, 0] && ahead
    }

    /// The `f64` point of integer coordinates, exactly.
    fn float(p: [i128; 3]) -> Point3<f64> {
        #[allow(clippy::cast_precision_loss)]
        let f = |x: i128| {
            let y = x as f64;
            assert_eq!(y as i128, x, "{x} is not an f64");
            y
        };
        Point3::new(f(p[0]), f(p[1]), f(p[2]))
    }

    /// Asserts `ray_triangle` meets exactly the triangles the exact
    /// oracle meets, and answers how many those are.
    fn meets_as_the_oracle(
        o: [i128; 3],
        d: [i128; 3],
        tris: &[[[i128; 3]; 3]],
        what: &str,
    ) -> usize {
        let dir = float(d);
        let ray = Ray {
            origin: float(o),
            dir: Vec3::new(dir.x, dir.y, dir.z),
        };
        let mut met = 0;
        for &tri in tris {
            let exact = exactly_met(o, d, tri);
            let got = ray_triangle(&ray, &tri.map(float)).is_some();
            assert_eq!(got, exact, "{what}: o={o:?} d={d:?} onto {tri:?}");
            met += usize::from(exact);
        }
        met
    }

    /// **A ray through a cube's corner meets the triangles at it**: the
    /// unit cube's three faces at `(1, 1, 1)`, each split along either
    /// diagonal, and rays from integer origins through the corner —
    /// among them `o = (2, 0, 0)`, `d = (−2, 2, 2)`, which read each edge
    /// beside it at `f64` slipped between the triangles of the corner's
    /// fan. Every triangle answers as the exact oracle does, and the
    /// corner is met.
    #[test]
    fn a_ray_through_a_cube_corner_meets_the_triangles_at_it() {
        let faces = [
            [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]],
            [[0, 1, 0], [0, 1, 1], [1, 1, 1], [1, 1, 0]],
            [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]],
        ];
        let mut tris = Vec::new();
        for [p, q, r, s] in faces {
            tris.extend([[p, q, r], [p, r, s], [p, q, s], [q, r, s]]);
        }
        for o in [[2, 0, 0], [3, -1, 2], [2, 2, 3], [-1, 3, 2], [5, 4, 2]] {
            let d = [1 - o[0], 1 - o[1], 1 - o[2]].map(|x| 2 * x);
            let met = meets_as_the_oracle(o, d, &tris, "a cube corner");
            assert!(met > 0, "the corner is met: o={o:?}");
        }
    }

    /// The six corners of a fan about `v`, `r` out, tilted by `tilt`.
    fn fan(v: [i128; 3], r: i128, tilt: [i128; 6]) -> Vec<[[i128; 3]; 3]> {
        let ring: Vec<[i128; 3]> = [(2, 0), (1, 2), (-1, 2), (-2, 0), (-1, -2), (1, -2)]
            .iter()
            .zip(tilt)
            .map(|(&(x, y), z)| [v[0] + x * r, v[1] + y * r, v[2] + z])
            .collect();
        (0..6).map(|i| [v, ring[i], ring[(i + 1) % 6]]).collect()
    }

    /// **A ray through a fan's vertex meets the fan**: six triangles
    /// about a vertex some millions of units out, rays from origins a
    /// thousand times farther through the vertex exactly, at integer
    /// coordinates whose orientations are past `f64`'s 53 bits. Every
    /// triangle answers as the exact oracle does, and the fan is met.
    #[test]
    fn a_ray_through_a_fans_vertex_meets_the_fan() {
        let v = [3_000_001, -2_000_003, 1_000_007];
        let tilts = [
            [5, -3, 7, -2, 4, -6],
            [0, 0, 0, 0, 0, 0],
            [100_003, -70_001, 90_007, -30_011, 50_021, -80_009],
        ];
        let origins = [
            [3_000_001_337, 2_100_000_123, -4_000_000_457],
            [-1_234_567_891, -2_000_003, 7_654_321_099],
            [999_999_937, 1_000_000_007, 1_000_000_009],
        ];
        for tilt in tilts {
            let tris = fan(v, 1_000_003, tilt);
            for o in origins {
                let d = [v[0] - o[0], v[1] - o[1], v[2] - o[2]];
                let met = meets_as_the_oracle(o, d, &tris, "a fan's vertex");
                assert!(met > 0, "the fan is met: o={o:?} tilt={tilt:?}");
            }
        }
    }

    /// **A ray along a shared edge's line meets neither triangle**: it
    /// lies in both triangles' planes, so every orientation is exactly
    /// zero. Origins far out on the line through the edge's two
    /// endpoints, at integer coordinates past `f64`'s 53 bits.
    #[test]
    fn a_ray_along_a_shared_edges_line_meets_neither_triangle() {
        let (p, q) = (
            [3_000_001, -2_000_003, 1_000_007],
            [3_700_013, -1_100_029, 1_900_031],
        );
        let e = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        for (left, right) in [
            (
                [2_000_017, 1_000_003, 9_000_011],
                [5_000_003, -5_000_011, -3_000_019],
            ),
            (
                [3_300_007, -1_500_001, 1_450_003],
                [3_400_009, -1_600_007, 1_450_029],
            ),
        ] {
            let tris = [[p, q, left], [q, p, right]];
            for k in [-1_000, -997, 1_001, 2_003] {
                let o = [p[0] + k * e[0], p[1] + k * e[1], p[2] + k * e[2]];
                let d = if k < 0 { e } else { e.map(|x| -x) };
                let met = meets_as_the_oracle(o, d, &tris, "a shared edge's line");
                assert_eq!(met, 0, "the line lies in both planes: o={o:?}");
            }
        }
    }

    /// **A ray down a shared edge is never lost between its two
    /// triangles**: the edge's orientation is computed as exact
    /// negatives from either side, so a ray onto a rounded point of the
    /// edge is met by one triangle or both. Shape: counterexample search.
    #[test]
    fn a_ray_onto_a_shared_edge_meets_one_of_its_triangles() {
        let mut rng = fuzz::start("pick: a ray onto a shared edge");
        for _ in 0..fuzz::scaled(5_000) {
            let pt = |r: &mut fuzz::Rng| {
                Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-0.1, 0.1))
            };
            let [p, q] = [pt(&mut rng), pt(&mut rng)];
            let e = q - p;
            let dir = Vec3::new(rng.range(-0.5, 0.5), rng.range(-0.5, 0.5), -1.0);
            // One triangle on each side of the plane the edge and the
            // ray span, as a mesh has them.
            let across = e.cross(dir);
            let r = p + e * rng.unit() + across * rng.range(0.2, 1.0);
            let s = p + e * rng.unit() - across * rng.range(0.2, 1.0);
            let along = p + e * rng.unit();
            let ray = aimed(along, dir, rng.range(0.5, 4.0));
            let met = [[p, q, r], [q, p, s]].map(|tri| ray_triangle(&ray, &tri));
            assert!(
                met.iter().any(Option::is_some),
                "both triangles of the edge {p:?}–{q:?} missed {ray:?}; {}",
                fuzz::replay()
            );
        }
    }

    /// A ray through `target` from `reach` back, along the plane
    /// `z = target.z` in `x`, descending at the slope whose sine is
    /// `sine`.
    fn sloped(target: Point3<f64>, sine: f64, reach: f64) -> Ray {
        aimed(
            target,
            Vec3::new((1.0 - sine * sine).sqrt(), 0.0, -sine),
            reach,
        )
    }

    /// **Every slope crosses a planar face, whatever its triangles'
    /// size.** A triangle a seventh of a micrometre across, inside a
    /// metre-wide one of the same face, at the slopes a small triangle
    /// inside a planar face is seen at (1.6°, 0.55°, 0.0055°) and on down
    /// to 1e-12: the face is the answer at every one, at its reach to
    /// within the slide a rounding of the ray's height makes over the
    /// slope. Down to 1e-4 the small triangle alone is crossed too: its
    /// crossing slides less than its own size.
    #[test]
    fn every_slope_crosses_a_planar_face_whatever_its_triangles_size() {
        let at = Point3::new(0.25, 0.25, 0.5);
        let big = [
            Point3::new(0.0, 0.0, 0.5),
            Point3::new(1.0, 0.0, 0.5),
            Point3::new(0.0, 1.0, 0.5),
        ];
        let leg = 1.0e-7;
        let small = [
            Point3::new(at.x - leg / 3.0, at.y - leg / 3.0, 0.5),
            Point3::new(at.x + 2.0 * leg / 3.0, at.y - leg / 3.0, 0.5),
            Point3::new(at.x - leg / 3.0, at.y + 2.0 * leg / 3.0, 0.5),
        ];
        let degrees = |d: f64| d.to_radians().sin();
        for sine in [
            degrees(1.6),
            degrees(0.55),
            degrees(0.0055),
            1e-4,
            1e-6,
            1e-9,
            1e-12,
        ] {
            let ray = sloped(at, sine, 1.0);
            let offered: Vec<Met<&str>> = [big, small]
                .into_iter()
                .filter_map(|tri| {
                    Some(Met {
                        ray: 0,
                        t: ray_triangle(&ray, &tri)?,
                        tri,
                        face: "face",
                    })
                })
                .collect();
            match answer_of(&[ray], &offered, band()) {
                Answer::One(face) => {
                    // The aimed ray's own rounding (a few ulps of its
                    // height) slides its crossing by that over the slope,
                    // and no further; and the ray there is on the face.
                    let slide = (face.t - 1.0).abs();
                    assert!(
                        slide <= 1e-15 / sine + band().k * band().eps,
                        "the face at its reach at sine {sine:e}: t = {}",
                        face.t
                    );
                    let off = distance_to(super::at(&ray, face.t), &offered[face.member].tri);
                    assert!(
                        off <= band().k * band().eps,
                        "the ray at t lies {off:e} off the face at sine {sine:e}"
                    );
                }
                other => panic!("the face is met at sine {sine:e}: {other:?}"),
            }
            if sine >= 1e-4 {
                assert!(
                    ray_triangle(&ray, &small).is_some(),
                    "the small triangle is crossed at sine {sine:e}"
                );
            }
        }
    }

    /// **The crossing is a point of its triangle at every slope.** Rays
    /// at slopes from 1e-10 down to 1e-14, aimed a ten-millionth inside an
    /// edge and running out across it: the plane's quotient would slide
    /// such a crossing along the ray by the rounding of its height over
    /// the slope, off the triangle; the point a convex combination of
    /// the corners reads never leaves it, and the ray at its parameter
    /// — what the verdicts read — is on its plane. Shape: counterexample
    /// search.
    #[test]
    fn a_shallow_crossing_is_a_point_of_its_triangle() {
        let mut rng = fuzz::start("pick: a shallow crossing near an edge");
        let tri = [
            Point3::new(0.1, 0.2, 0.3),
            Point3::new(1.3, 0.1, 0.4),
            Point3::new(0.4, 1.1, 0.2),
        ];
        let (e1, e2) = (tri[1] - tri[0], tri[2] - tri[0]);
        let normal = e1.cross(e2);
        let normal = normal * (1.0 / normal.norm());
        let mut met = 0usize;
        for _ in 0..fuzz::scaled(2_000) {
            // A point a ten-millionth inside the edge from corner 0 to 1.
            let along = e1 * rng.range(0.2, 0.8);
            let inward = normal.cross(e1);
            let inward = inward * (1.0 / inward.norm());
            let target = tri[0] + along + inward * 1e-7;
            // Out across that edge, nearly in the plane.
            let sine = 10f64.powf(rng.range(-14.0, -10.0));
            let flat = (inward * -1.0) + e1 * (rng.range(-0.5, 0.5) / e1.norm());
            let flat = flat * (1.0 / flat.norm());
            let dir = flat * (1.0 - sine * sine).sqrt() - normal * sine;
            let ray = aimed(target, dir, rng.range(0.5, 2.0));
            if let Some((t, point)) = crossed(&ray, &tri, 0.0) {
                met += 1;
                let off = distance_to(point, &tri);
                assert!(
                    off < 1e-12,
                    "the crossing lies {off:e} off its triangle at sine {sine:e}: {ray:?}; {}",
                    fuzz::replay()
                );
                // And the ray at its parameter, which the verdicts read,
                // is on the triangle's plane: a slope this shallow lets
                // it slide along the ray, across the free edge by up to
                // the rounding of its height over the slope
                // (`work/vgeom/a-face-past-a-free-edge-can-answer-for-it-at-a-shallow-slope.md`),
                // but never off the plane.
                let off_plane = normal.dot(at(&ray, t) - tri[0]).abs();
                assert!(
                    off_plane < 1e-12,
                    "the ray at t lies {off_plane:e} off the plane at sine {sine:e}: {ray:?}; {}",
                    fuzz::replay()
                );
            }
        }
        assert!(met > 0, "the rays reached a crossing; {}", fuzz::replay());
    }

    /// **A floor met before its far edge answers in front of the wall
    /// past it, at every slope.** A floor a hundred metres across,
    /// crossed a little before its far edge, and a small wall square on
    /// to the ray past that edge, both some hundreds of metres from the
    /// origin, at slopes from 1e-12 to a third: the floor answers, as
    /// exact arithmetic does. The wall stands well past the floor's edge
    /// — ten bands of height above the floor's plane, or half the floor
    /// along — so the band orders the two. Shape: counterexample search.
    #[test]
    fn a_floor_met_before_its_far_edge_answers_in_front_of_the_wall_past_it() {
        let mut rng = fuzz::start("pick: a shallow floor and a wall");
        let apart = band().k * band().eps;
        for _ in 0..fuzz::scaled(400) {
            let centre = Point3::new(
                rng.range(-400.0, 400.0),
                rng.range(-400.0, 400.0),
                rng.range(-400.0, 400.0),
            );
            let size = 100.0;
            // The floor in z = centre.z, its far edge the line x = centre.x.
            let floor = [
                centre + Vec3::new(-size, -size, 0.0),
                centre + Vec3::new(0.0, size, 0.0),
                centre + Vec3::new(0.0, -size, 0.0),
            ];
            let sine = 10f64.powf(rng.range(-12.0, -0.5));
            let dir = Vec3::new((1.0 - sine * sine).sqrt(), 0.0, -sine);
            // Where the ray reaches the floor's plane, short of its edge,
            // and how far past that the wall stands.
            let gap = (10.0 * apart / sine).min(0.5 * size);
            let before = gap * rng.range(0.1, 0.9);
            let crossing = centre + Vec3::new(-before, rng.range(-0.5, 0.5), 0.0);
            let wall_at = crossing + dir * gap;
            let across = Vec3::new(0.0, 1.0, 0.0) * 0.01;
            let up = Vec3::new(sine, 0.0, (1.0 - sine * sine).sqrt()) * 0.01;
            let wall = [wall_at - across - up, wall_at + across - up, wall_at + up];
            let ray = aimed(crossing, dir, 3.0);
            let offered: Vec<Met<&str>> = [(floor, "floor"), (wall, "wall")]
                .into_iter()
                .filter_map(|(tri, face)| {
                    let t = ray_triangle(&ray, &tri)?;
                    Some(Met {
                        ray: 0,
                        t,
                        tri,
                        face,
                    })
                })
                .collect();
            match answer_of(&[ray], &offered, band()) {
                Answer::One(face) => assert_eq!(
                    face.face,
                    "floor",
                    "sine {sine:e} at {centre:?}; {}",
                    fuzz::replay()
                ),
                other => panic!(
                    "the floor is in front at sine {sine:e} at {centre:?}: {other:?}; {}",
                    fuzz::replay()
                ),
            }
        }
    }

    /// Three crossings square on to a ray down `z`, of `faces`, at the
    /// heights `zs`.
    fn stacked(zs: [f64; 3], faces: [&'static str; 3]) -> (Ray, Vec<Met<&'static str>>) {
        let ray = down_from(0.25, 0.25, 2.0);
        let met = zs
            .into_iter()
            .zip(faces)
            .map(|(z, face)| {
                let tri = [
                    Point3::new(0.0, 0.0, z),
                    Point3::new(1.0, 0.0, z),
                    Point3::new(0.0, 1.0, z),
                ];
                Met {
                    ray: 0,
                    t: ray_triangle(&ray, &tri).expect("square on"),
                    tri,
                    face,
                }
            })
            .collect();
        (ray, met)
    }

    /// **The front is closed under unordered pairs**: crossings A, B, C
    /// a little over half a band apart in turn, so A and B are
    /// unordered, B and C are, and A and C are not. Whichever of the
    /// three is least, the front holds all three, so the answer does not
    /// turn on which of two unordered crossings rounded nearer: A and B
    /// of one face and C of another refuse, whatever order they are
    /// offered in.
    #[test]
    fn the_front_is_closed_under_unordered_pairs() {
        let apart = band().k * band().eps;
        let step = 0.7 * apart;
        for zs in [
            [1.0, 1.0 - step, 1.0 - 2.0 * step],
            [1.0 - step, 1.0, 1.0 + step],
        ] {
            let (ray, mut met) = stacked(zs, ["F", "F", "G"]);
            for _ in 0..3 {
                met.rotate_left(1);
                match answer_of(&[ray], &met, band()) {
                    Answer::Ambiguous(faces) => {
                        let mut named: Vec<&str> = faces.iter().map(|f| f.face).collect();
                        named.sort_unstable();
                        assert_eq!(named, ["F", "G"], "heights {zs:?}");
                    }
                    other => panic!("heights {zs:?}: the chain is one front: {other:?}"),
                }
            }
        }
    }

    /// A steep small triangle square on to `x` at the origin, and a wide
    /// floor in `z = 0`, for the two unordered-pair rows below.
    fn steep_and_floor(h: f64) -> ([Point3<f64>; 3], [Point3<f64>; 3]) {
        let steep = [
            Point3::new(0.0, -0.01, h - 0.01),
            Point3::new(0.0, 0.01, h - 0.01),
            Point3::new(0.0, 0.0, h + 0.01),
        ];
        let floor = [
            Point3::new(-1.0, -1.0, 0.0),
            Point3::new(1.0, -1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        (steep, floor)
    }

    /// The answer over a steep crossing and a floor crossing on `ray`.
    fn steep_against_floor(ray: &Ray, h: f64) -> Answer<&'static str> {
        let (steep, floor) = steep_and_floor(h);
        let offered: Vec<Met<&str>> = [(steep, "steep"), (floor, "floor")]
            .into_iter()
            .map(|(tri, face)| Met {
                ray: 0,
                t: ray_triangle(ray, &tri).expect("both are crossed"),
                tri,
                face,
            })
            .collect();
        answer_of(&[*ray], &offered, band())
    }

    /// **A steep crossing within the band of a floor met later is
    /// unordered with it.** The ray passes the steep triangle half a
    /// band above the floor, then sinks to the floor at a slope of a
    /// thousandth, so far along that the floor's crossing is nowhere
    /// near the steep triangle: only the steep point read against the
    /// floor's triangle sees the tie.
    #[test]
    fn a_steep_crossing_within_the_band_of_a_floor_met_later_ties_with_it() {
        let apart = band().k * band().eps;
        let h = 0.5 * apart;
        let sine = 1e-3_f64;
        let ray = sloped(Point3::new(0.0, 0.0, h), sine, 0.5);
        match steep_against_floor(&ray, h) {
            Answer::Ambiguous(faces) => assert_eq!(faces.len(), 2),
            other => panic!("the steep crossing lies on the floor's band: {other:?}"),
        }
    }

    /// **A floor crossing met before a steep one within its band is
    /// unordered with it** — the row above mirrored: the ray rises from
    /// the floor at a slope of a thousandth and passes the steep
    /// triangle half a band above it, so only the LATER point read
    /// against the EARLIER triangle sees the tie.
    #[test]
    fn a_floor_crossing_met_before_a_steep_one_in_its_band_ties_with_it() {
        let apart = band().k * band().eps;
        let h = 0.5 * apart;
        let sine = 1e-3_f64;
        let rising = Vec3::new((1.0 - sine * sine).sqrt(), 0.0, sine);
        let ray = aimed(Point3::new(0.0, 0.0, h), rising, 0.5);
        match steep_against_floor(&ray, h) {
            Answer::Ambiguous(faces) => assert_eq!(faces.len(), 2),
            other => panic!("the steep crossing lies on the floor's band: {other:?}"),
        }
    }

    /// **Several triangles of one face are one answer**: a ray down the
    /// diagonal two triangles of one face share is met by both, and the
    /// face is the answer, at the least `t`.
    #[test]
    fn a_ray_down_an_in_face_diagonal_answers_the_face() {
        let ray = down_from(0.5, 0.5, 2.0);
        let square = [
            [
                Point3::new(0.0, 0.0, 1.0),
                Point3::new(1.0, 0.0, 1.0),
                Point3::new(1.0, 1.0, 1.0),
            ],
            [
                Point3::new(0.0, 0.0, 1.0),
                Point3::new(1.0, 1.0, 1.0),
                Point3::new(0.0, 1.0, 1.0),
            ],
        ];
        let offered: Vec<Met<&str>> = square
            .iter()
            .map(|&tri| Met {
                ray: 0,
                t: ray_triangle(&ray, &tri).expect("the diagonal is on both"),
                tri,
                face: "face",
            })
            .collect();
        match answer_of(&[ray], &offered, band()) {
            Answer::One(face) => {
                assert_eq!((face.face, face.members, face.t), ("face", 2, 1.0));
            }
            other => panic!("one face, met twice: {other:?}"),
        }
    }

    /// Two triangles `size` across sharing an edge, in a random plane
    /// near the origin, and a ray from `reach` back crossing the shared
    /// edge's neighbourhood at slope `sine` — a point `h` inside the
    /// first triangle, from the second's side. Answers the two
    /// triangles, the ray, and the plane's unit normal.
    fn across_a_shared_edge(
        rng: &mut fuzz::Rng,
        size: f64,
        reach: f64,
        sine: f64,
    ) -> ([[Point3<f64>; 3]; 2], Ray, Vec3<f64>) {
        let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
        let centre = Point3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        let normal = unit(Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ));
        let u = unit(normal.cross(Vec3::new(0.3, 0.5, 0.7)));
        let v = normal.cross(u);
        let at = |x: f64, y: f64| centre + u * (x * size) + v * (y * size);
        let (p, q) = (at(0.0, -0.5), at(0.0, 0.5));
        let first = [p, q, at(0.9, rng.range(-0.3, 0.3))];
        let second = [q, p, at(-0.9, rng.range(-0.3, 0.3))];
        let h = 10f64.powf(rng.range(-14.0, -6.0));
        let target = at(h / size, rng.range(-0.3, 0.3));
        let angle = rng.range(-1.2, 1.2);
        let flat = u * angle.cos() + v * angle.sin();
        let dir = unit(flat * (1.0 - sine * sine).sqrt() - normal * sine);
        ([first, second], aimed(target, dir, reach), normal)
    }

    /// The height above `normal`'s plane through `on` of `point`.
    fn height(point: Point3<f64>, on: Point3<f64>, normal: Vec3<f64>) -> f64 {
        normal.dot(point - on).abs()
    }

    /// **A ray read from far off is on its triangle where the verdicts
    /// read it.** Two floor triangles 0.3 mm across share an edge; the
    /// ray comes from 1000 m back — the session box's face, where a far
    /// eye is posed — at a slope of a tenth, across the shared edge. The
    /// ray at the parameter answered lies on the floor to a rounding of
    /// the triangles' own size; and a wall standing three bands above the
    /// floor, square on to the ray just in front of it, answers alone.
    /// Read from the origin, an edge's orientation rounds by the square
    /// of that distance over the edge's length, which put the ray on the
    /// wrong side of the shared edge and its point ten bands off the
    /// plane, behind the wall. Shape: counterexample search.
    #[test]
    fn a_far_ray_across_a_shared_edge_is_on_the_floor_it_meets() {
        let mut rng = fuzz::start("pick: a far ray across a shared edge");
        let apart = band().k * band().eps;
        let sine = 0.1;
        for _ in 0..fuzz::scaled(2_000) {
            let (floor, ray, normal) = across_a_shared_edge(&mut rng, 3e-4, 1000.0, sine);
            let mut offered: Vec<Met<&str>> = Vec::new();
            for tri in floor {
                if let Some(t) = ray_triangle(&ray, &tri) {
                    let off = height(at(&ray, t), tri[0], normal);
                    assert!(
                        off < 1e-12,
                        "the ray at t lies {off:e} off the floor: {ray:?}; {}",
                        fuzz::replay()
                    );
                    offered.push(Met {
                        ray: 0,
                        t,
                        tri,
                        face: "floor",
                    });
                }
            }
            let Some(floor_t) = offered.iter().map(|m| m.t).reduce(f64::min) else {
                panic!("the shared edge is watertight: {ray:?}; {}", fuzz::replay());
            };
            // A wall square on to the ray three bands above the floor.
            let before = 3.0 * apart / sine;
            let wall_at = at(&ray, floor_t - before / ray.dir.norm());
            let across = normal.cross(ray.dir);
            let across = across * (1e-4 / across.norm());
            let up = ray.dir.cross(across);
            let up = up * (1e-4 / up.norm());
            let wall = [wall_at - across - up, wall_at + across - up, wall_at + up];
            if let Some(t) = ray_triangle(&ray, &wall) {
                offered.push(Met {
                    ray: 0,
                    t,
                    tri: wall,
                    face: "wall",
                });
            }
            match answer_of(&[ray], &offered, band()) {
                Answer::One(face) => assert_eq!(face.face, "wall", "{ray:?}; {}", fuzz::replay()),
                other => panic!(
                    "the wall is in front: {other:?}; {ray:?}; {}",
                    fuzz::replay()
                ),
            }
        }
    }

    /// **The same at a small scale**: 10 µm triangles sharing an edge, the
    /// eye 5 m back, a slope of a hundredth (0.57°): the ray at the
    /// parameter answered lies on the floor to a rounding of the
    /// triangles' size, which at ε = 1e-12 is what keeps a wall a band or
    /// two above the floor in front of it. Shape: counterexample search.
    #[test]
    fn a_ray_across_a_shared_edge_of_small_triangles_is_on_the_floor_it_meets() {
        let mut rng = fuzz::start("pick: a ray across a small shared edge");
        for _ in 0..fuzz::scaled(2_000) {
            let (floor, ray, normal) = across_a_shared_edge(&mut rng, 1e-5, 5.0, 0.01);
            let mut met = false;
            for tri in floor {
                if let Some(t) = ray_triangle(&ray, &tri) {
                    met = true;
                    let off = height(at(&ray, t), tri[0], normal);
                    assert!(
                        off < 1e-14,
                        "the ray at t lies {off:e} off the floor: {ray:?}; {}",
                        fuzz::replay()
                    );
                }
            }
            assert!(
                met,
                "the shared edge is watertight: {ray:?}; {}",
                fuzz::replay()
            );
        }
    }

    /// **A ray passing clear of a free edge misses it, read from far
    /// off.** A triangle a millimetre across, the eye 1000 m back, a
    /// slope of a tenth, the ray passing 1e-10 to 1e-7 m outside one of
    /// its edges: no crossing. Read from the origin, that edge's
    /// orientation rounded by some 1e-8 m of the ray's height, and the
    /// triangle was met. Shape: counterexample search.
    #[test]
    fn a_far_ray_passing_clear_of_a_free_edge_misses_it() {
        let mut rng = fuzz::start("pick: a far ray clear of a free edge");
        let unit = |v: Vec3<f64>| v * (1.0 / v.norm());
        for _ in 0..fuzz::scaled(2_000) {
            let centre = Point3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            let normal = unit(Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ));
            let u = unit(normal.cross(Vec3::new(0.3, 0.5, 0.7)));
            let v = normal.cross(u);
            let size = 1e-3;
            let at_ = |x: f64, y: f64| centre + u * (x * size) + v * (y * size);
            // The free edge is x = 0; the triangle lies at x > 0.
            let tri = [at_(0.0, -0.5), at_(0.0, 0.5), at_(0.9, 0.0)];
            let clear = 10f64.powf(rng.range(-10.0, -7.0));
            let target = at_(-clear / size, rng.range(-0.3, 0.3));
            // In the plane along the edge, then down through it.
            let sine = 0.1_f64;
            let along = v * rng.range(-1.0, 1.0) + u * rng.range(-0.2, 0.2);
            let along = unit(along);
            let dir = unit(along * (1.0 - sine * sine).sqrt() - normal * sine);
            let ray = aimed(target, dir, 1000.0);
            assert_eq!(
                ray_triangle(&ray, &tri),
                None,
                "a ray {clear:e} m clear of the edge is met: {ray:?}; {}",
                fuzz::replay()
            );
        }
    }
}
