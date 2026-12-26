---
id: the-gate-has-no-tie-reading-for-a-vertex-on-an-edge-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a vertex resting on an edge of its own solid, and refuses SelfContactUnread (VertexEdge)
status: open
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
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

## Read 2026-12-26 (nothing run)

Is the tie reading on main? No. This checkout has no `crates/topo/src/census/ties.rs`, no `self_ties`
and no `SelfContactUnread`: a search of `crates/` finds none of the three names. So the refusal this row
retires cannot be met on main, and the row is work on top of the gate's branch. Whoever takes it has to
start from a branch that holds PR 8650's code, and the counts above are that branch's, not main's.
