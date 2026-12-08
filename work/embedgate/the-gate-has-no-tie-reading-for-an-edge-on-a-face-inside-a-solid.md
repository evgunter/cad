---
id: the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for an edge lying on a face of its own solid, and refuses SelfContactUnread (EdgeFace)
status: review
opened: 2026-12-07
priority: P0
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
pr: 8781
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). An edge–face record (an edge whose interior meets a face's) refuses `SelfContactUnread { kind: EdgeFace }`. The Boolean parts a line lying in a face into two coincident edges (`boolean/slit.rs` `part_riders`), so its own results hold none at rest. A door that leaves one would refuse here.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 1: `reach_continuation::a_covered_touch_no_vertex_splits_answers_in_both_orders` (the comb, A ∪ B).
- Lane C's census on `embedgate/gate` did not list the kind.
