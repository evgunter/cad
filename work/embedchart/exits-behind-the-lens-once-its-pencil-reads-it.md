---
id: exits-behind-the-lens-once-its-pencil-reads-it
kind: issue
title: Once the pencil parts the lens, 41 node asks exit elsewhere (Departure across an edge, the distance walk's depth floor) and 14 still refuse SecondOrder at a node
status: open
opened: 2026-12-04
priority: P2
cost: M
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-04, from its census
door (`TMP_GATE`, every solid at rest asked alone, dev opt-level 1) over
`bisector_nodes::`, `verbs_germarms2` and `node_probe_rows`, before (main
`d2ab214363`) and after. All moves are at `f64`:

- 288 asks `Uncertified { SecondOrder }` at a node → `Embedded`.
- 23 → `Uncertified { Departure }` at an edge: `a_rod_against_a_bore_builds_every_operation` 8,
  `an_oblique_seam_near_a_node_builds` 8, `a_seam_builds_from_twice_root_band_off_a_node` 5,
  `an_arc_beside_a_far_node_refuses_as_itself` 2.
- 17 → `Budget { Depth }` (the distance walk's floor): `a_rod_against_a_bore…` 6,
  `slanted_bores_build_every_operation_one_difference_pinched_to_itself` 6,
  `a_seam_builds_from_twice_root_band_off_a_node` 3, `an_arc_beside_a_far_node…` 2.
- 1 → `Uncertified { Departure }` at a vertex (`an_arc_beside_a_far_node…`).
- 14 still refuse `SecondOrder` at a node: `a_rod_against_a_bore…` 8,
  `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` 5,
  `seams_off_the_pinch_build_every_operation_at_the_closed_form` 1.

The 41 were hidden behind the lens's refusal at depth 0, which ended each
walk first. Not traced: which pair each exit is, and whether the 14 are lenses
the pencil does not read (a cell on the node's corner alone whose one-arc
presentation is structural, a residual or sagitta in the band) or lens pairs
split to the floor. No ask moved from `Crosses` or any other refusal to
`Embedded`.
