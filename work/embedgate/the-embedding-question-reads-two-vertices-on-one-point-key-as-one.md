---
id: the-embedding-question-reads-two-vertices-on-one-point-key-as-one
kind: unit
title: The embedding question reads two vertices on one point key as one shared vertex
status: closed
opened: 2026-12-06
priority: P0
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate, a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate]
branch: embedgate/point-key-ties
pr: 8618
closed: 2026-12-06
---


## Why

Ev's answer on PR 8574 (`[topology.tiers]`, finished-body paragraph): a
solid's **ties** are its shared edges and vertices, its shared point keys
and its confirmed contact records, and the injectivity question reads
each tie as it reads a shared edge or vertex. Today the question's
`Shared` (`crates/topo/src/injective.rs:956`) is built from edge and
vertex *keys* alone. Two vertices an op knows to be one point share a
point key and owe no record (PR 5967 decision 2), but the question
reads them as two points of M. So a pinch reads `Crosses` at distance 0
whether or not anything is recorded. The census already reads the
same pinch as a self-touch from its point keys (`sweep_self_touch_points`,
`crates/topo/src/census.rs:9570`).

## Spec

Branch `embedgate/point-key-ties`, off `embedgate/gate`.

1. `Shared::of` takes the solid's point-key classes: two vertices of
   the two boundaries on one point key are one shared vertex. That
   holds for one face against itself as well as for two faces. Nothing
   else changes: the shared-vertex reading the question already has is
   the reading at a point-key tie (designers A and B, PR 8574: "no new
   reading").
2. The point keys come from the finished body the gate holds, not from
   geometry. The gate infers no tie.
3. Pins: a pinch built by the Boolean (`split_pinch_keeps`) and a
   pinched assemble, each certified `Embedded` at the gate. And a
   negative: two vertices at one place on *different* point keys still
   read `Crosses` (a meeting no tie states is a crossing).
4. Re-measure the slit row's 84-test census set on the head: report how
   many pinch rows clear, and which still refuse and why.

Out of scope: the sides reading at a point-key tie
(`a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`,
closed: the gate reads them) and records (`the-gate-reads-a-confirmed-contact-record-as-a-tie`).

Review tier: single Opus reviewer (a widening of one input to a reading
that exists).

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

Every refusing solid holds two or more vertices on one point key. Main's question reads those vertices as two points; this unit's reading, merged on `embedgate/gate` and not on main, reads them as one shared vertex. Whether these asks then certify is for the gate's re-census once the branch takes main.

- `sweep` `bisector_nodes::a_rod_against_a_bore_builds_every_operation`: Depth/tied Cylinder/Cylinder
- `sweep` `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself`: Depth Plane/Plane; Depth/tied Cylinder/Cylinder
- `sweep` `review_6020_seam_probes::review_6020_boolean_seam_poses`: Depth/tied Cylinder/Plane
- `topo` `holes_meeting_at_a_vertex::every_four_hole_grid_configuration_builds_p_minus_u_sound`: Depth/tied Plane/Plane
- `topo` `holes_meeting_at_a_vertex::every_root_of_the_ring_builds_in_every_op`: Depth/tied Plane/Plane
- `topo` `holes_meeting_at_a_vertex::every_three_hole_grid_configuration_builds_p_minus_u_sound`: Depth/tied Plane/Plane
- `topo` `holes_meeting_at_a_vertex::runs_one_between_others_build_in_every_op`: Depth/tied Plane/Plane
- `topo` `three_solids_on_one_line::pierces_of_one_point_build_one_body_in_every_member_order`: Depth/tied Plane/Plane

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

`topo` `holes_meeting_at_a_vertex::the_plate_against_the_holes_union_builds_sound_in_every_op`
belongs with the rows above. Runs 48535366431 and 48542494378:
- Of its 1,285 asks, 16 refuse `Budget(Depth)`. Fifteen of them are on
  solids holding one point key under two vertices.
- The traced pair is Plane `7v5` against Plane `14v1`, at 109°, sharing
  nothing. Its carriers' samples meet to 7e-6 at (1.5, 1.0, 1.0), cells
  being 4e-4.
- One refusal (`2v1`/`19v1`, 0.050 s) is on a solid with no tie, and was
  not traced.
