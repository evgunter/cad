---
id: the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a vertex resting on a face of its own solid, and refuses SelfContactUnread (VertexFace)
status: review
opened: 2026-12-07
priority: P0
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
pr: 8737
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A vertex–face record refuses `SelfContactUnread { kind: VertexFace }`. Retiring this kind means the injectivity question reading the vertex as a point it shares with the face's interior: the face's run from that point, and the face's side against the vertex's cone.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 14 tests refuse with this kind: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
  - Ten are `a_vertex_read_by_two_sector_passes` and `three_solids_on_one_line` rows.
  - `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::a_ridge_resting_on_its_own_solids_floor_passes_tier_3_prime`.
  - `union_flush_onto_edge_contact::a_dangling_null_edge_holding_another_pairs_cut_builds_in_every_op`.
  - `census::self_touch::the_mould_of_a_pyramid_on_a_plate_holds_tier_three_prime` (slow set, `topo` lib): the pyramid's apex on the plate.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` estimated about 56 across the workspace with `sweep::all` extrapolated (`the-at-rest-gate-certifies-embedding`, `## Measured (lane C, 2026-12-06)`). This change leaves that kind as it was.

## Measured on the merged gate (2026-12-07)

The gate lane's re-census on `embedgate/gate` 4e99a34f35 counts about 80 tests workspace-wide (28 observed outside `sweep::all`, 5 in its sample). Groups: `a_vertex_read_by_two_sector_passes` 8, `three_solids_on_one_line` 4, `emit_union_borders` 4. It is the largest self-contact class at the gate. Rebanded P0.

## Spec

Branch `embedgate/vertex-face-ties`. It stacks on `embedgate/vertex-edge-ties` (the same lane, second), off `embedgate/gate` once that lands. The rule is ratified (PR 8574).

1. **The shared point.** At a confirmed vertex–face record (vertex v resting at chart point (u, w) inside face f), the question reads v as a point it shares with f's interior. f's boundary gains no rim. The shared point is a puncture: a feature of f at (u, w) carrying v's class name, which the question's shared-cell reading treats as it treats a shared vertex. Where that reading needs a vertex on f's boundary, extend it to an interior point or refuse typed.
2. **Runs.** f needs a run from (u, w), meaning how far f's sheet reaches from the point. Each face at v keeps its run from v, as now.
3. **Sides.** Tier 3′ reads the sides at v against f: v's cone lies on f's empty side. If the census's vertex–face confirm reads coincidence only, add the sector reading, or refuse typed.
4. **Pins.**
   - The pyramid's apex on the plate (`the_mould_of_a_pyramid_on_a_plate_holds_tier_three_prime`) and a `a_vertex_read_by_two_sector_passes` row certify `Embedded` at the gate.
   - With a crossing elsewhere, the body refuses.
   - A wrong-sided apex (into the plate's material) refuses.
   - `kind_rows` moves.
   - Mutants red.
5. **Census:** before and after.

Review tier: dual Opus.
