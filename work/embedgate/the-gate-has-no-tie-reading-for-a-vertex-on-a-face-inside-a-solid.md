---
id: the-gate-has-no-tie-reading-for-a-vertex-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for a vertex resting on a face of its own solid, and refuses SelfContactUnread (VertexFace)
status: open
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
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

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`topo` `a_vertex_read_again_classes_every_edge::every_edge_a_vertex_read_again_reads_is_classed_against_the_germ`
holds no record, and its asks refuse `Budget(Depth)`. Assigned here by
shape, not by a record (runs 48538232207 and 48542494378):
- The refused pair is Plane `1v1` against Plane `12v1`, at 90°, sharing
  nothing. Its distance lower bound is in the band (7e-10), and the
  carriers' samples meet to 6e-6 at (1.501, 1.000, 1.0), cells being 7e-4.
- Whether that touch is a vertex on a face, and so this kind, is not
  read.
- Of the same test's 1,730 log-and-pass asks, 30 refuse on a budget and
  85 answer `Crosses` at a distance of 9.7e-16 to 1.9e-15. That is a sub-ε crossing
  verdict, not a budget, and it is not traced here.

## Read 2026-12-26 (nothing run)

Is the tie reading on main? No. This checkout has no `crates/topo/src/census/ties.rs`, no `self_ties`
and no `SelfContactUnread`: a search of `crates/` finds none of the three names. So the refusal this row
retires cannot be met on main, and the row is work on top of the gate's branch. Whoever takes it has to
start from a branch that holds PR 8650's code, and the counts above are that branch's, not main's.
