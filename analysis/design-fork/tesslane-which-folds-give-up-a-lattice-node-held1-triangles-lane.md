(lattice-node-out) Held item 1: triangles against TODAY'S MAIN. Measured, ci set. The baseline is main's behaviour with the removal off. The removal never fires on the ci set, so that equals main there. Pairing is per face and occurrence, over faces that mesh in both; rows that stopped early (the 4 moved pins and patch_memo) are excluded.

Run-wide (DIV2, `LANE_DIV_ENDS=run`) over main: 298,141 → 300,021 triangles, +0.63%.
- lattice cone 21,353 → 22,385 (+4.83%)
- walked cone 3,107 → 3,400 (+9.43%)
- lattice cylinder 7,350 → 7,550 (+2.72%)
- walked cylinder 50,358 → 50,493 (+0.27%)
- other (spindle) 28,964 → 29,044 (+0.28%)
- sphere 105,411 → 105,477 (+0.06%)
- torus 81,598 → 81,672 (+0.09%)

Plain division over main: 298,141 → 299,875, +0.58%. By kind, the same as run-wide except lattice cylinder +1.06% (7,428) and torus +0.06% (81,648).

Own-face end lines, (c): identical to run-wide on the ci set, to the triangle.

Largest growth on one face:
- Absolute: a_cone_face_through_its_apex_meshes_on_the_cone_row, cone face 1v3, 4,604 → 5,424 (+820, ratio 1.18). The same body's 1,021 → 1,189 is next. Then survives_near_axis_vertex_arc_endpoint's spindle face 4v1, 400 → 480.
- Ratio: review_m2_pr6_walk_shapes::survives_mirror_nappe_wedges, faces 4v1 and 5v1 (cones), 2 → 4 triangles, ratio exactly 2.0. The same in plain, (c) and run-wide.
- Faces MORE than doubling: none, under any of the three.

Next, held item 2: cell A's 1v11 fold round under run-wide.
