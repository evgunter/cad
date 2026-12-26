---
id: pinches-on-sphere-cone-and-torus-faces-are-unmeasured
kind: issue
title: A pinched outer loop on a sphere, cone or torus face, and an unparted curved slit, are unmeasured in the mesh
status: open
opened: 2026-11-20
priority: P3
cost: M
---


Found by TESSLIE's walk-slit unit (branch `tesslie/walk-slit`).

## What

A curved face whose outer loop passes one point record at two vertices
(`mesh::walk::pinches`) is routed to the trimmed lane, and the curved lane
refuses one typed (`curved::PINCHED_FACE_ROUTED_HERE`). Only the cylinder
is measured, by two rows in
`crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs`
(`the_slit_block_meshes`, `a_full_height_slit_in_a_full_bore_meshes`). The
predicate reads no chart, so sphere, cone and torus faces take the same
route, but whether the trimmed lane meshes a pinch there is unmeasured.

The cone attempt does not build: revolve `(0, 0)`, `(1.6, 8)`, `(0, 8)`
about y, subtract it from the box `x ∈ [−3, 3]`, `y ∈ [3, 6]`,
`z ∈ [−3, 3]`, then cut the keel prisms along a ruling. The Boolean door
refuses `CurvedPierceUnsupported`.

Also unmeasured: a slit in a curved face whose two edges end at ONE vertex
on the boundary (unparted). Its loop meets that vertex twice, which is no
pinch, so it reaches the curved lane. If its tip is off the bbox, the
lane's domain guard refuses it typed (`UnsupportedCurvedDomain`), but
whether it panics or meshes wrong first is unmeasured. No door is known to
build the form.

## Re-read against the tree (2026-12-10)

PR 8613 retired the router's pinch fact (`walk::pinches`) and the curved lane with its `curved::PINCHED_FACE_ROUTED_HERE` refusal. There is no routing left to get wrong: every curved face meshes on the chart lane. That lane places each vertex by its own lifted image (`trimmed::loop_polygon`) and holds a pinch's vertices as one CDT handle per location (`planar::Pinches`, read in `TrimmedFace::insert_points` and `emit`).

What the row says is unmeasured still is:
- Whether that lane meshes a pinched outer loop (one point record at two vertices) on a sphere, cone or torus face. Only the cylinder rows in `sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs` measure it.
  - `sweep/tests/a_cone_apex_on_a_plane_through_it.rs` meshes a cone face pinched at the apex. Its lobes meet at ONE vertex, so it is not this row's pinch.
  - Its two-vertex sibling refuses at props' gate before meshing.
- The unparted slit (two edges ending at one boundary vertex). It no longer meets the curved lane's domain guard. It now meets the chart lane: `trimmed::one_location_per_branch` for a vertex met twice on one branch, and `face_domain`'s `DomainUnread`. What it answers there has not been built.

The site is now `trimmed::tessellate_trimmed` (`loop_polygon`, `one_location_per_branch`, `Pinches`).

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
