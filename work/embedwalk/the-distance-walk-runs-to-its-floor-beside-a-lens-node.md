---
id: the-distance-walk-runs-to-its-floor-beside-a-lens-node
kind: issue
title: Beside a lens's node, cells clear of the node are asked by distance, where the faces approach tangentially, and the walk runs to its depth floor (a seam near the node)
status: open
opened: 2026-12-05
---


## Finding

Filed by `embedchart/lens-pencil` (PR 8236) on 2026-12-05, at review (B NOTE-1).

Once `injective::pencil` parts a lens at its node, the census door (every solid
asked alone, dev opt-level 1, `embedchart/lens-pencil-measure`) moves 17 node
asks from `Uncertified { Vertex(V), SecondOrder }` to `Budget { Depth 40 }`,
the distance walk's floor (`clearance.rs`, the `EngineRefusal::Budget` site:
a departure split at the floor reads `Uncertified { arm }`, never `Budget`).
Three of them name the lens pair itself:
`bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node`, `6v3 × 9v3`
once and `3v1 × 10v9` twice. The other fourteen name another pair the lens's
refusal hid (`a_rod_against_a_bore_builds_every_operation` 6,
`slanted_bores_build_every_operation_one_difference_pinched_to_itself` 6,
`an_arc_beside_a_far_node_refuses_as_itself` 2).

Traced for the lens pair (`TMPREFUSE site=distance`, measure branch): the floor
cells stand about `5·10⁻³` from the node `(−1, 0, 0)`, about `3·10⁻³` wide,
neither holding the node or a shared edge, so they are asked by distance, not
by the departure: e.g. `3v1` at `(−0.9999991, 0.00133, −0.00586)`, `u ∈
[3.13852, 3.14159]`, `v ∈ [1.99219, 1.99609]`, against `10v9` at
`(−0.9999941, −0.00195, −0.00344)`. The faces there part by the lens's
sagitta, about `κ·s²/2 ≈ 10⁻⁵`, far past the band, but tangentially, so a
cell's enclosure is wider than the gap until it is about that small. The seam
near the node keeps these cells from the pencil (`crowded`), and with the
pencil's split now bounded by the ball it concedes, the walk's distance arm
is what runs out. Not decided here: whether a cell pair beside a second-order
contact should be read by the second-order reading rather than by distance
(`[topology.tiers]`: "a cell holding such a contact is read by that reading
and never cut down to the walk's floor").

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

Cylinder pairs beside a lens or rim-star node run the distance path to the depth floor.

- `sweep` `bisector_nodes::a_branch_capped_off_the_station_builds_with_its_seam_at_the_nodes_angle`: Depth Cylinder/Cylinder; Depth Cylinder/Plane; Depth Plane/Cylinder
- `sweep` `bisector_nodes::a_pierce_with_no_recorded_branch_lies_flat_in_the_tangent_plane`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`: Depth Cylinder/Cylinder; Depth Cylinder/Plane; Depth Plane/Cylinder
- `sweep` `bisector_nodes::a_rim_through_the_nodes_builds_at_an_oblique_angle`: Depth Cylinder/Cylinder; Depth Plane/Cylinder
- `sweep` `bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::a_seam_near_a_node_answers_alike_in_either_operand_order`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::an_arc_beside_a_far_node_refuses_as_itself`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::an_edge_near_a_node_crosses_through_the_bisector_planes`: Depth Cylinder/Cylinder; Depth Plane/Cylinder
- `sweep` `bisector_nodes::an_oblique_seam_near_a_node_builds`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::the_near_node_poses_at_the_witness_band`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::the_pipe_cross_builds_with_its_seams_through_the_nodes`: Depth Cylinder/Cylinder
- `sweep` `bisector_nodes::the_tee_and_the_capped_cross_build_with_a_rim_through_the_nodes`: Depth Cylinder/Cylinder; Depth Cylinder/Plane; Depth Plane/Cylinder
- `sweep` `rim_star_nodes::a_bores_square_mouth_through_the_nodes_builds`: Depth Cylinder/Cylinder; Depth Plane/Cylinder; Depth Plane/Plane
- `sweep` `rim_star_nodes::a_rods_foot_on_a_plate_through_the_nodes_builds`: Depth Cylinder/Cylinder; Depth Plane/Plane
- `sweep` `rim_star_nodes::a_rods_steep_end_through_the_nodes_builds`: Depth Cylinder/Cylinder; Depth Plane/Cylinder
- `sweep` `rim_star_nodes::the_square_mouth_and_the_foot_against_a_foot_and_an_oblique_cap_build`: Depth Cylinder/Cylinder
