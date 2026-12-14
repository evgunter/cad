---
id: the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for an edge lying on a face of its own solid, and refuses SelfContactUnread (EdgeFace)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). An edge–face record (an edge whose interior meets a face's) refuses `SelfContactUnread { kind: EdgeFace }`. The Boolean parts a line lying in a face into two coincident edges (`boolean/slit.rs` `part_riders`), so its own results hold none at rest. A door that leaves one would refuse here.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 1: `reach_continuation::a_covered_touch_no_vertex_splits_answers_in_both_orders` (the comb, A ∪ B).
- Lane C's census on `embedgate/gate` did not list the kind.

## Measured after the vertex ties (2026-12-07)

Measured on `embedgate/vertex-face-ties` (PR 8737, now in the gate), locally, in CI's build configuration:

- `topo` + `editor-core`, every `ci`-profile test: 2 refuse EdgeFace: `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::a_ridge_resting_on_its_own_solids_floor_passes_tier_3_prime` and `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`.
- Named groups with the slow set: 5 refuse EdgeFace: `three_solids_on_one_line` ×4 and `a_ridge_resting…`. Each moved there from VertexFace.
- The orchestrator's figure of about 9 counts further groups outside this set.
