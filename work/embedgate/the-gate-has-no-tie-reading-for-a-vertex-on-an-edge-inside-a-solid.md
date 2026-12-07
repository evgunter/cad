---
id: the-gate-has-no-tie-reading-for-a-vertex-on-an-edge-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a vertex resting on an edge of its own solid, and refuses SelfContactUnread (VertexEdge)
status: review
opened: 2026-12-07
priority: P0
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
branch: embedgate/vertex-edge-ties
pr: 8729
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A vertex–edge record refuses `SelfContactUnread { kind: VertexEdge }`. Retiring this kind means the question reading the vertex as a point it shares with the edge's interior, which no boundary names: the edge is not divided there.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 9 tests refuse with this kind: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
  - `three_solids_on_one_line` ×4.
  - `union_pinch_member_order` ×2.
  - `emit_boolean_vertex_keys::swapping_the_operands_changes_no_name`.
  - `emit_union_member_order::reordering_a_unions_two_members_rebinds_no_name`.
  - `a_keel_on_the_floor_subtracts_as_a_slit::a_fate_corner_inside_an_edge_of_its_faces_division_builds`.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` estimated about 32 across the workspace (`the-at-rest-gate-certifies-embedding`, `## Measured (lane C, 2026-12-06)`). This change leaves that kind as it was.

## Measured on the merged gate (2026-12-07)

The gate lane's re-census on `embedgate/gate` 4e99a34f35 (main merged, with PRs 7481, 8628 and 8660) counts about 50 tests workspace-wide. Groups: `three_solids_on_one_line` 13, `union_pinch_member_order` 12, `name_invariance` 6, `union_member_orders_decide_alike` 5. It is now the second-largest self-contact class at the gate. Rebanded P0: the gate does not land while it refuses valid bodies.

## Spec

Branch `embedgate/vertex-edge-ties` off `embedgate/gate`; PR into `embedgate/gate`. The rule is ratified (PR 8574): a confirmed record is a tie, tier 3′ reads its sides, and the question reads it as a shared cell and examines the rest. This unit only gives the vertex–edge kind its reading.

1. **The shared point.** At a confirmed vertex–edge record (vertex v of one sheet resting at parameter t inside edge e), the question reads v and e(t) as one shared vertex. Inside the reading only (never on the body), each face of e has its rim cut at t into two sub-rims. They take sub-spans, uses and chart rows, under names no body key uses, and the cut point carries v's class name. Tier 3's facts keyed by e (class, runs) serve both pieces.
2. **Runs.** Each face of e needs a run from the cut point. Keep them in the verdict with the record-tie facts (`keep_record_ties`, a run from a point inside an edge).
3. **Sides.** Tier 3′'s reading at the tie must read the sides at v against e's two faces. If the census's vertex–edge confirm reads coincidence only, add the sector reading at v (as `tied_point_sides` does for vertex ties), or refuse typed. Never Ok on unread sides.
4. **Pins.**
   - A body with a vertex resting inside an edge (from `three_solids_on_one_line` or `union_pinch_member_order`) certifies `Embedded` at the gate.
   - The same body with a face that also crosses elsewhere refuses `BoundaryMeetsItself`.
   - A wrong-sided vertex–edge tie refuses.
   - The vertex–edge row in `kind_rows` moves from refused to read.
   - Mutants: drop the cut, or the run, and a pin goes red.
5. **Census:** the vertex–edge set, before and after; no test moves from built to refused.

Review tier: dual Opus.
