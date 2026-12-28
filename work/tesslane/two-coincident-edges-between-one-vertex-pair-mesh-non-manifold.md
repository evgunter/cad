---
id: two-coincident-edges-between-one-vertex-pair-mesh-non-manifold
kind: issue
title: Two coincident edges between one vertex pair mesh as one segment of four triangles, which check_mesh refuses
status: closed
opened: 2026-10-02
priority: P1
cost: M
closed: 2026-12-12
pr: 9046
---



## What

Two solids touching along a line leave a body with two coincident edges
between one vertex pair. That shape is a legal pseudomanifold edge, and
3′ passes it. Both edges are straight, so each one's chord is the single
segment between those two vertex ids. The four faces meeting there each
use that segment, and `mesh::validate::check_mesh` refuses the mesh:
`NonManifoldEdge { count: 4 }`.

The tessellator's own census, `unpaired_chord_segment`
(`crates/mesh/src/tessellate.rs`), counts two uses per chord carrying a
segment. It therefore accepts this mesh. So "the mesh of the body" is
not "a closed 2-manifold mesh" for this body, and the two checks answer
differently on purpose. The census reports what it checks; `check_mesh`
stays the definition of watertight.

## Witnesses

From `crates/editor-core/tests/union_pinch_member_order.rs`
(`DOUBLED_EDGE`), on branch `tang/pinch-union-order`:

- X ∩ plate and plate ∩ X, where X = `block((-1,4),(-1,3),0.5,2.5)` − p1
  − p2, with p1 = `block((1,1.5),(-2,1),0.3,2)` and
  p2 = `block((1.5,2),(1,4),0.27,1.73)`. The result is two L-prisms
  touching along x = 1.5, y = 1, z ∈ [0.5, 1]. 3′ passes, the volume is
  the closed form, and `check_mesh` refuses.
- The TANG reviewer reports the same refusal for X, X − P, X ∩ P and
  P ∩ X in the side-face poses of that fixture.

## Owed

Decide what the mesh of a pseudomanifold edge is:

- coincident ids, which a consumer gets as a non-manifold mesh, as now;
  or
- one id per sheet, which makes it a 2-manifold mesh with coincident
  positions, a combinatorial distinction `check_mesh` already admits.

Then make the census and `check_mesh` agree on that answer.

## Measured (JOIN's pinch unit, base `f9bf3bca`)

With `tessellate` at δ = 0.05 added to `outcome`, `SOUND` bodies of two
JOIN batteries panic at the cross-face census (`tessellate.rs`,
`unpaired_chord_segment`: "chord segment … is an edge of 4 face
triangles"):
- 18 lines of `join_pierce_runs_sweep::pierce_runs_battery`, e.g.
  `edge i=3 j=1 psi=0 pc S`;
- 86 lines of `corner_pairs_battery`.

Each holds `v` as one vertex, and no face passes it twice. The lines
are identical on main and on the pinch unit's head, so they are this
row's class, not a pinch's.

## Measured: the split's zero-area ring (`cleave/keel-slit-ring`, PR 5350)

The box `[0, 4] × [0, 4] × [−1, 1]` less a V-trench along x over
`x ∈ [1.5, 2.5]`, split at `z = 0`
(`crates/topo/tests/a_keel_wrapped_at_both_ends_splits_as_a_ring.rs`,
row "closed at both ends"). The side above carries the keel as a ring of
two coincident straight edges between one vertex pair, and passes tiers
1–3 and 3′. `tessellate` then `check_mesh` refuses
`NonManifoldEdge { count: 4 }` at that pair, at chordal 5e-3 and 0.1,
either normal; `signed_volume` is exact (15.7). The one-end slit (the
trench over `x ∈ [1.5, 4.5]`) meshes clean: its two edges end at two
copies of the open end.

No public door runs `check_mesh` (the STL writer does not), so the
ring's mesh, and its STL, are non-manifold without a word.

Curved, measured on the same branch before it stopped building the
curved ring (the split now refuses it, `CurvedSlitTrace`): the curved
ring's walls side gave `MismatchedWinding` at the V's tip on the plane
and at `+0.6 ε`, and passed at `−0.6 ε`. The curved one-end slit, which
main builds, refuses loudly: its walls side refuses `tessellate` at
every δ from 1e-3 to 0.1, `PinchWedge` with the V turned −20° and
`Triangulation` turned 160°
(`crates/sweep/tests/a_curved_keel_in_the_plane.rs`'s fixture).

## Moved to TESSLIE (the mesh answers Ok, or panics, where it should refuse or mesh right) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

## On a cylinder face (TESSLIE walk-slit, 2026-11-20)

The same mesh on a curved face, `Ok` from `tessellate`: the slit block of
`crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs`
(`slit_block`) with its trench closed above `z = 3` as well — the lower
tool there unioned with the V prism over `z ∈ [3, 6]` — so the keel runs
`(1, 0, 2)`–`(1, 0, 3)` on the bore's ruling. The union leaves the bore
as two cylinder faces, the keel two coincident line edges between one
vertex pair; tier 3 passes, props hold the closed form (55.7168), and at
δ = 5e-3 the mesh's volume is 55.7347 while `check_mesh` refuses
`NonManifoldEdge { edge: (16, 18), count: 4 }`, ids 16 and 18 the
keel's two ends. The throwaway harness is not committed.

## 2026-11-22 — the curved ring builds again (HELDRECORDS split-on)

`heldrecords/split-on` records a slit's two coincident edges and lifts
the split's `CurvedSlitTrace` and the Boolean's `EdgeInFaceGap::Curved`
(`work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`),
so the curved ring ships again. Measured on that branch at the default
ε, `tessellate` then `check_mesh` over each side of
`crates/sweep/tests/a_curved_keel_in_the_plane.rs`'s `keeled`:

- **The ring (V turned 60°)**: the walls' side meshes `Ok` and
  `check_mesh` refuses `MismatchedWinding` with the tip on the plane and
  at `+0.6 ε`, at chordal 1e-2 (and 0.1 at `+0.6 ε`; at the tip on the
  plane 0.1 refuses `PinchWedge`), either normal; at `−0.6 ε` it meshes
  clean. The other side meshes clean.
- **The one-end slit (−20°)**: the walls' side refuses `PinchWedge` at
  1e-2 and 0.1 with the tip at 0 and `+0.6 ε`, and meshes clean at
  `−0.6 ε`.
- **The Boolean's twin**
  (`crates/sweep/tests/a_curved_keel_on_the_floor_builds_its_slit_form.rs`),
  both forms: clean at 1e-2 and 0.1, `Triangulation` at 1e-3.

## Re-banded P1 (2026-11-23, HELDRECORDS split-on, on its orchestrator's word)

A silently wrong output is now newly reachable from a shape that used to
refuse: PR 7481 ships the split's curved ring, where the split refused
`CurvedSlitTrace` before. The walls' side of
`crates/sweep/tests/a_curved_keel_in_the_plane.rs`'s `keeled(s, 60°)`
split by `y = 1` meshes `Ok` from `tessellate` and `check_mesh` refuses
`MismatchedWinding`, with the tip on the plane and at `+0.6 ε`, either
normal (measurements in the 2026-11-22 section above). A wrong mesh with
no refusal is a P1 by `work/README.md` Priority. The split side passes
tier 3′ on its records, so the defect is the mesher's reading of the two
coincident arcs, not the body. Making `tessellate` refuse typed on two
coincident edges between one vertex pair (curved or straight) closes the
silent half before the mesh itself is built right.

## A curved witness, and what it does at a coarse δ (TESSLANE, 2026-12-08, trace 7i)

Measured by TESSLANE's traces lane on main as it stood on 2026-12-08 (local debug runs, throwaway rows; `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, trace 7i): a disc of radius 1 less a rod of radius 0.2 at (0.8, 0), tangent inside the rim along the line through (1, 0). At δ 0.01 `tessellate` returns `Ok` and `check_mesh` refuses `NonManifoldEdge { count: 4 }`, this row's shape with curved faces on both sides. At δ 1e9 and 0.1 the same body does not mesh at all: `UnresolvedWinding` at eight pieces a turn, and `Triangulation` at five at δ 1e9. There the hole's chord points lie on the outer rim's chord lines to rounding (dots about 1e-17 against a bound of 1.4e-15, measured); which step refuses was not traced. That puts the coarse refusal with the rim-chord rows (`work/tesslane/a-shallow-frustum-walks-into-a-fold.md`, `[ev]` PR 8761) and not with this one; it is noted here because a fix of this row would be judged on a body that today meshes only at a fine δ.

## 2026-12-12 — ids per cell (TESSLIE, `tesslie/tie-ids`, PR 9046)

`chords::coincident_end_floors` no longer exempts line carriers, so two edges sharing both end vertices are never chorded to one segment (`[mesh.ties]`). The join's census (`tessellate::joined`) reads `check_mesh`'s rule, with the per-chord multiplier retired. A side used past twice, or twice the same way, panics in every profile. A side used fewer times is read in debug builds only. Either one, at a tie that one face holds whose chains are not one chain bitwise, refuses `TieChainsApart`. Measured on the branch:

- The bore slit closed at both ends (the 2026-11-20 section's body) meshes clean at δ 0.1 and 5e-3. It is committed as `a_keel_closed_at_both_ends_on_the_bore_meshes_as_two_edges`.
- Trace 7i's disc less a tangent rod meshes clean at δ 0.01 and 5e-3. At δ 1e9 and 0.1 it still refuses `Triangulation`, as on main.
- `a_closed_conic_in_the_partners_face`'s crescent ∩ and short-arc unions now pass `check_mesh`.
- The keel ring turned "flipped and turned" (`meeting::poses`) has chains 5.6e-17 apart, not bitwise one, and meshes clean.
- JOIN's batteries, each body through `tessellate` at δ 0.05 and then `check_mesh` (a throwaway hook): the outcome lines are identical on main (`d0a802066`) and the branch. `pierce_runs_battery`: 4326 bodies, all clean, and 210 runs with no body. `corner_pairs_battery`: 16271 bodies, all clean, and 109 with no body. The 18 and 86 census failures measured at `f9bf3bca` no longer reproduce on main; which change retired them was not traced.

## Closed (2026-12-12, PR 9046)

Ev ruled the answer on PR 8836 (`[mesh.ties]` in `crates/mesh/README.md`): at a tie the mesh holds distinct ids at one position, never one shared id. PR 9046 builds the part that was live:
- `chords::coincident_end_floors` no longer exempts `Curve3::Line`, so two edges between one vertex pair never chord to one segment.
- The edge-use verdict has one home, `validate::EdgeUses`, which `check_mesh`, the cross-face census and `join::census` all read. The per-chord multiplier is gone.
- The live witness (the bore keel closed at both ends) and TESSLANE's trace-7i disc less a rod now mesh clean, with volume unchanged.

The row's other witnesses had gone stale before this PR. The straight keel ring was already clean through the short-loop floor, the curved ring is refused at its tie by the split, and the JOIN batteries' 18 + 86 failures no longer reproduce on main.

What remains has rows: `tessellate-takes-the-finished-body` (P1) moves the under-use arm to every build, and `a-ties-edges-are-chorded-alike-from-its-contact-records` (P2) chords a tie's edges alike from the records.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
