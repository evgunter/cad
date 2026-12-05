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
