# Rectangle measurement, third follow-up: four short probes

From the TESSLANE orchestrator, 2026-12-05, after your arm-A interim (branch @ `d320a346190`). Arm A is what the `[ev]` PR needed: thank you. These four are small and each is a line or two in the unit's file; do them in this order, after the tour run or beside it, and report each as it lands rather than all at the end. Mark every figure measured or not.

1. **The torus at δ at or above its tube radius** (`FoldedTriangle` on the chart lane only): run the body through `topo::validate`, `validate_closed`, `validate_geometric` and the finish, as you did the others. Also the short cone band of `split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes`.

2. **`quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` aborts on allocation with ruled rectangles on the walk too.** It passes on main, so the lattice that asks for the memory belongs to a rectangle the move sends to the lattice arm, and is not a cylinder's or a cone's. Which face (surface kind, its box, δ), and what are `nu`, the row count and their product at the raising site?

3. **A half-tube torus rectangle takes 2.5 to 7.6 times the curved lane's triangles on the chart lane.** `review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep`, the torus face with `u` span 2π and `v` span π: at δ 0.7 the curved lane lays 13 columns and 4 rows for 104 triangles; the chart lane lays 13 and 3, then its fold cure runs 3 rounds and adds 269 points, for 642 (474 points and 1,092 triangles at δ 0.35; 146 and 492 at δ 0.18). Worst deviation is equal on both lanes. Why does the fold cure fire: which triangles does the census read as folded on the first build, and where in the chart are they (near which `v`)? Is it the 3 rows against 4, so that a cell spans a third of the half-tube? Read it at the raising site; do not fit.

4. **`join::tests::every_lane_reads_the_pieces_of_its_split`, a torus rectangle with `v` span 0.62: 4 triangles more on the chart lane at every δ** (302 against 298 at δ 0.02, with 49 columns and 2 rows against 3; no fold or correction point). Where do the 4 come from: the boundary's point count on the two lanes, or the lattice?

Out of scope: any cure. Nothing here is built.
