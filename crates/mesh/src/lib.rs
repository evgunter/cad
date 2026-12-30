//! Tessellation: watertight triangle meshes from B-rep bodies (M2 PR 6).
//!
//! [`fn@tessellate`] triangulates every face of a closed body into a
//! [`Mesh`] whose triangles are certified to lie within a caller-chosen
//! **chordal tolerance δ** of the exact analytic surfaces. Planar faces
//! (rings included) go through constrained Delaunay triangulation (CDT,
//! the `spade` crate) in the face plane; every other face through the
//! chart lane (`trimmed` module): the face's domain, every loop's lift
//! placed in one sheet by `topo::Body::face_lift`, provides the chart
//! trim polygon, a cylinder or cone face whose lift is two rows is walked
//! (`ruled_walk`), and every other face's polygon is triangulated with a
//! lattice laid in its chart, the planar lane's even-odd flood fill
//! classifying the interior.
//!
//! # Chordal tolerance δ is NOT the kernel tolerance ε
//!
//! δ is a **per-call display/export parameter**: how far the piecewise
//! linear mesh may sag from the exact geometry. It is deliberately not
//! the kernel's global ε (D4 ¶1, unaffected): ε defines what the *model*
//! is (predicate bands, residual certification); δ defines how coarsely
//! a *view* of the model is allowed to approximate it. Two calls with
//! different δ see the same body; no kernel state depends on δ.
//!
//! The bound is **certified-conservative** (ratified 2026-07-16): each
//! emitted triangle carries a closed-form per-surface-kind deviation
//! certificate checked against δ — an export promise, explicitly not a
//! kernel validity invariant. The certificates (derivations on
//! [`cert`]): plane — exact 0; cylinder — `r − dist(axis, T)` (radial
//! convexity, exact); sphere — `r − dist(center, T)` (the triangle
//! plane cuts the sphere in its circumcircle, exact); spheroid — the
//! sphere's on the unit sphere it is a stretch of, times the distance to
//! the tangent plane there ([`cert::cert_spheroid`]); cone —
//! the flat triangle's own deviation, the largest sag of its three
//! chords or its height over the axis (perpendicular distance to the
//! generator ray at each point's azimuth, which peaks on an edge or on
//! the axis); torus — `(A·Δu² + 2B·Δu·Δv + C·Δv²)/8`
//! over the triangle's UV extents (linear interpolation against the
//! closed-form second-partial sups `A = R + r·max cos φ`,
//! `B = r·max |sin φ|`, `C = r` over the triangle's own φ range — the
//! doubly-curved bound `sizing::torus_grid_steps` derives and inverts);
//! described NURBS (M7, the trimmed-NURBS lane) — the
//! same interpolation derivation against a **hull-derived** Hessian
//! bound (second-derivative control nets by knot differencing, sup by
//! convexity — the `nurbs_cert` module's anisotropic
//! `(muu·a_u² + 2·muv·a_u·a_v + mvv·a_v²)/4`; RATIONAL faces since
//! M8-5, through the second-order quotient statement over the
//! homogeneous nets); illegal-rational or C⁰-creased
//! NURBS faces refuse typed (partial coverage stated, never an
//! estimated bound). All
//! bounds are exact-arithmetic statements about the vertex positions;
//! two documented additive slacks sit outside them: boundary vertices
//! lie on certified edge carriers (within the kernel's ε of each
//! adjacent surface, D4 ¶2) rather than exactly on the surface, and
//! f64 rounding of the evaluations themselves. The honest promise is
//! therefore δ + ε (+ rounding). Each lane sizes its worst triangle at
//! δ by its own theorem (`crates/mesh/README.md` `[mesh.sizing]`) and
//! takes no margin for the slacks.
//!
//! **No sizing function reads ε**, and *"mesh structure is a function
//! of (body, δ)"* holds **for every body in the tree** — a statement
//! about the tree, not a theorem, and weaker than *"ε cannot move an
//! emitted coordinate"*, which is false. ε arrives once, in
//! [`fn@tessellate`]; `sizing::SizingTols`'s doc states what its reads may do
//! and where that claim stops, and each read's `// eps-read:` marker,
//! held by `scripts/gates/mesh-eps-reads.sh`, says where they are (D9).
//!
//! # Watertightness and the memo-key contract
//!
//! Shared-edge chord points are computed **once per edge** from the
//! edge's certified carrier and consumed by both adjacent faces; chord
//! polyline endpoints are the topology vertices' points bitwise. Every
//! boundary polyline segment is inserted as a CDT constraint in both
//! adjacent faces, so the two triangulations conform to the same
//! segments and the mesh is watertight by construction. Mesh ids follow
//! the body's cells and positions follow its geometry: where the body
//! touches itself (two coincident edges between one vertex pair), its
//! edges chord to distinct ids at one position, never to one shared
//! segment (`chords`, the coincident-end floor), so every mesh edge lies
//! in one edge or face of the body.
//! [`validate::check_mesh`] re-derives that over an emitted mesh and
//! is what the acceptance suites run — but **[`fn@tessellate`] does
//! not call it**, so a mesh whose construction argument failed is
//! returned as `Ok` unless the caller runs it — a qualifier this crate
//! now carries at every site that names `check_mesh` as a backstop.
//!
//! **Invariant (ratified via PR #32, and the memo-key contract): per-face
//! tessellation is a pure function of the inputs its lane reads.** The
//! one list of those inputs, per lane, is [`memo`]'s docs (*The key, per
//! lane*), and [`memo::PatchMemo`]'s key folds exactly that list; this
//! page does not restate it. A face whose inputs are unchanged
//! re-tessellates identically and its patch can be reused across
//! rebuilds. [`fn@tessellate_with`] is that consumer: it keys each face by
//! those bits and places a stored patch through the same fold the lane's
//! fresh one takes, so its mesh is byte-identical to [`fn@tessellate`]'s.
//! A neighbour enters a face's inputs only as that list says: through
//! the shared chord points, which the one chord rule in [`chords`] sizes
//! from both faces, never as the neighbour's identity or its geometry. A
//! patch is a function of its face and δ, and the join adds the split
//! points: a side two patches both have inside, and a side of a triangle
//! two faces both lay on only the points they share, is split in each
//! patch that has it inside where they join (`join`), at the foot on that
//! face's own surface of the side's straight midpoint.

//! # Structure kept, structure dropped
//!
//! - **Per-face patch separability** (ratified): [`Mesh`] keeps one
//!   [`FacePatch`] per face, individually addressable; nothing flattens
//!   the per-face structure away. The only keying machinery is
//!   [`memo`]'s, beside the door that takes it.
//! - **Entity back-references** (ratified, incl. the PR #32 Vertex-key
//!   addition): every patch carries its source `FaceKey`; every
//!   boundary polyline its source `EdgeKey` (each segment is a
//!   consecutive point pair of that polyline) and its endpoint
//!   `VertexKey`s. STL export (PR 7) simply drops them.
//! - **No appearance artifact** (final, Ev 2026-07-20): display
//!   attributes live in the document layer from M4, keyed by stable
//!   names — nothing attaches anywhere at M2 (DESIGN.md Band 1).
//! - **No face merging** (ratified): coplanar/cosurface neighbors stay
//!   separate patches; conventional split edges tessellate like any
//!   other shared edge.
//!
//! # Orientation, seams, poles
//!
//! Outward triangle winding falls out of the loop conventions (D1
//! interior-left): the polygon a face's boundary draws in its chart is
//! counter-clockwise exactly when the face's outward normal is the
//! chart normal, which is when `topo::Face::sense` is set. That rule's
//! home is `geom_brep::PolygonOrientation`, and a lane that pairs a chart
//! polygon with the bit reads it there.
//!
//! **What reads the polygon, and what reads the bit.** The emit passes
//! (`planar`, `trimmed`) wind their triangles by the polygon's own signed
//! area, which follows the loop's *stored traversal*: `revert` reverses
//! the loops and flips `sense` together, so a reversed face arrives with
//! a clockwise polygon and flips itself, and folding the sense in as well
//! would double-count the reversal. The bit is read where the traversal
//! cannot answer: `trimmed` checks an analytic arm's polygon against
//! `PolygonOrientation::of_face` and refuses one wound against its face,
//! and reads each triangle against the face's outward normal at its
//! corners (`validate::folded`).
//!
//! Seams and poles are read from the stored lift: each half-edge's image
//! is the chart curve the lift places it on, so a seam's two traversals
//! stand a period apart and a pole or apex is a chart point its rows
//! meet. The boundary points are the shared chord points, so a seam is
//! welded by id, and a pole's polygon entries are copies of one mesh
//! vertex. The chart lane's pole guard (`trimmed::repeat_columns`) keeps
//! exactly one lattice column from standing between two chart places of
//! one vertex, the shape of #678's non-manifold fan. Beside a spline
//! chart's pole, where the lattice has no such count, the triangles two
//! copies of the pole enclose are left out (`trimmed_pockets.rs`), and on
//! every chart a side that still has more than two triangles is divided or
//! refuses. A `debug_assert`
//! re-derives that over each patch that holds a vertex at two chart
//! places (`boundary::overused_identified_edge_in`), and `tessellate`
//! counts the uses of every side between two shared ids across the whole
//! mesh where it joins the patches (`tessellate::joined`), the
//! cross-face half no per-patch census can see. A side two patches have
//! inside is split there (`crate::join`). After it, each such side is
//! two triangles traversing it in opposite directions, `check_mesh`'s
//! rule: one used past twice, or twice the same way, is a lane's or the
//! join's own bug and panics, in every profile; so is one used fewer
//! times, since the body is finished and so closed. Either, at a tie one
//! face holds whose two chains are not one chain bitwise, refuses typed
//! (`TessellateError::TieChainsApart`). The per-patch census is
//! `#[cfg(debug_assertions)]`, which cargo's
//! release default would drop — so whether a release build carries it
//! is a manifest setting, and the root `Cargo.toml` currently sets
//! `debug-assertions = true` for `[profile.release]` (a pre-publish
//! posture, on `DESIGN.md`'s *Before publishing* list).
//!
//! # Determinism (D9)
//!
//! Byte-identical [`Mesh`] for identical (body, δ): mesh vertex ids are
//! minted in fixed arena iteration order (vertices, then per-edge
//! interior chord points, then per-face interior grid points); chord
//! and grid counts come from deterministic ceil arithmetic; CDT
//! insertion order is fixed (boundary walk order, then grid points
//! row-major), and `spade`'s insertion algorithm is deterministic in
//! insertion order (Vec-based DCEL, no randomized data structures in
//! the insertion/constraint path — the one place insertion order could
//! leak is cocircular tie-breaking, which is a function of insertion
//! order and therefore fixed here).
//!
//! **And it holds at any thread count.** The per-face dispatch is D9's
//! idiom 1 — an indexed parallel map over the face arena into a
//! pre-sized buffer — combined by the sequential arena-order fold that
//! places each patch (idiom 2). Combination is positional, so the
//! schedule cannot reach the bytes; the fold is where the mesh arena,
//! the patch memo's counters and the budget meter's rows are touched,
//! and it visits faces in arena order whatever the map did.
//! `tests/d9_mesh_goldens.rs` digests the corpus under an explicit
//! 1-thread and an explicit 4-thread pool and asserts both against the
//! committed table.
//!
//! A refusal costs more than an answer does: every face is computed
//! before the fold picks the first refusal in arena order, so a body
//! that refuses pays for the faces after the refusing one and throws
//! them away.
//!
//! # What a caller owes rayon (documented characteristic)
//!
//! [`tessellate()`] runs its per-face map on the **process-global rayon
//! pool**, from whatever thread calls it, and three things follow that
//! a caller may need:
//!
//! * a call from a thread that is not itself a pool worker injects the
//!   map into the pool and parks — measured at about **0.05 ms** of
//!   fixed cost per call on a 4-vCPU box, which is most of the cost of
//!   a body under a few hundred triangles and nothing at all above
//!   that (`work/perf/parallel-map-costs-a-fixed-price-on-a-cheap-body.md`
//!   has the sweep and the split);
//! * a caller that owns a pool gets that pool:
//!   `pool.install(|| tessellate(..))` runs the lanes on its workers,
//!   which is how the width-pinned rows in
//!   `tests/d9_mesh_goldens.rs` are written and how a caller keeps the
//!   kernel off cores it wants for something else. `RAYON_NUM_THREADS`
//!   configures the global pool ONCE per process, so it cannot give one
//!   process two widths;
//! * on **wasm32** there is no thread to spawn: the map runs on
//!   rayon-core's current-thread fallback, so it is the serial walk with
//!   the map's bookkeeping. Nothing in this tree executes that — the
//!   wasm job is a compile — so it is a compile-time guarantee and not a
//!   measured one.
//!
//! Both of the tessellation's thread-local recording channels survive
//! the map: the budget meter ([`budget`]) and the K-funnel's verdicts,
//! escalations and `probe` samples
//! (`geom_core::k_stats::detached`/`splice`). Each face's lane records
//! into a channel of its own and the arena-order fold hands both on, so
//! a `Bracket` or an armed meter around [`tessellate()`] reads what a
//! serial walk would have written, element for element
//! (`tests/k_funnel_composition.rs`).
//!
//! # Performance (documented characteristic)
//!
//! Wall-clock on the CDT insertion path is **quadratic for faces whose
//! boundary is two or more nested near-cocircular loops** — a planar
//! face with a hole (washer, plate-with-hole, counterbore, boss∪plate,
//! die pip) — and **near-linear otherwise**. It is NOT general in
//! per-face point count: a swept UV rectangle and a single circular
//! loop both run near-linearly at the same point counts an annulus
//! chokes on. Fine-tolerance STL export should expect this; the
//! [`TessellateError::ResolutionOverflow`] 2²⁴ cap bounds *allocation*,
//! not wall-clock — a δ well inside the cap can still take hours.
//!
//! Neither insertion order nor `spade`'s hint generators rescue it: the
//! cost is the flip/legalization cascade against a degenerate
//! cocircular hull, not point location.
//!
//! **Bulk loading is the remedy that works** — `spade`'s
//! `bulk_load_cdt` is more than an order of magnitude faster on a large
//! annulus, and the gap grows with point count. It has NOT been
//! adopted, and it must not be adopted against stock `spade` 2.15.1:
//! that version's bulk loader iterates a `std::collections::HashSet`
//! under the default randomly-seeded `RandomState` on its
//! skipped-vertex/skipped-edge paths, which fire on cocircular input —
//! exactly ours — and would let mesh bytes vary run to run, violating
//! D9. Upstream a `Vec`/`BTreeSet` fix and `[patch.crates-io]` it
//! first.
//!
//! The measurements behind all of this live in
//! `docs/PERF-SCAN-2026-08.md` (finding 7b), which is where the perf
//! lane re-takes them. Nothing here has a mechanical guard and nothing
//! can: every figure is a wall-clock timing on a named box.
//!
//! # Scalar policy (judgment call, reported in the PR)
//!
//! This crate is **f64-only**: it takes `&Body<f64>` and performs raw
//! f64 comparisons freely. Tessellation is a display/export operation
//! downstream of the kernel — none of its branches decide kernel
//! topology or feed anything back into a body, so the Q1 reified-
//! predicate discipline does not apply (its comparisons are honest
//! display-layer choices, backstopped by the per-triangle certificates
//! — which [`fn@tessellate`] does check — and by
//! [`validate::check_mesh`], which it does not; see above).
//! Genericity over `Real` would buy
//! nothing here (a mesh of intervals is not a displayable artifact) and
//! `spade` wants f64 coordinates; D8 replay at other scalars reaches
//! display through the f64 lane.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
// The tessellation budget meter's kernel half (issue #320). Public in
// both configurations, because its measurement types are the CONTRACT
// with the consumer half (`tools/tess-meter`), which reads them
// without needing the instrument compiled in. What the feature gates
// is the instrument itself: `arm` and `take` exist only in the live
// half, so a build without the feature exports the measurement types,
// a `const fn armed()` answering `false`, and no way to arm anything.
mod boundary;
mod bounds;
pub mod budget;
mod cdt;
pub mod cert;
mod chart_table;
mod chords;
mod correction;
mod division;
mod join;
mod lens;
// The per-face patch memo behind `tessellate_with`: its key, stated
// per lane, and its eviction rule. Public for the memo type and the
// digests a caller keeps alive; the key itself is crate-private.
pub mod memo;
mod nurbs_cert;
// `nurbs_cert`'s randomized sweeps, in a module of their own so the per-file
// test gate can skip them without skipping that file's deterministic pins.
#[cfg(test)]
mod nurbs_cert_fuzz;
mod planar;
mod region;
mod rests;
mod ruled_walk;
mod schedule;
// The sizing vocabulary is this crate's own: nothing in the module is
// `pub`, and its shared names are `pub(crate)`. The module itself is
// `mod` rather than `pub mod` so that `dead_code` reports one the crate
// stops using — a `pub` item inside a `pub mod` is exempted on the
// assumption of an external caller, which `[workspace.lints]`'s
// `unreachable_pub` paragraph records as false for this workspace.
// `--document-private-items` keeps the module's prose in the rendered
// docs.
mod sizing;
// The oracle that the suites' `tests/common` reads too, where it is `pub`.
#[cfg(test)]
#[allow(unreachable_pub)]
#[path = "../tests/common/spheroid_distance.rs"]
mod spheroid_distance;
#[cfg(test)]
mod spheroid_rows;
mod tessellate;
mod trimmed;
pub mod types;
pub mod validate;

pub use bounds::{BoundaryFailure, Bounds, Unbounded, read_bounds};
pub use memo::{PatchDigest, PatchKeys, PatchMemo, StoredPatchId};
pub use planar::PlanarRead;
pub use tessellate::{Tessellation, tessellate, tessellate_with};
pub use types::{BoundaryPolyline, FacePatch, Mesh, TessellateError};
