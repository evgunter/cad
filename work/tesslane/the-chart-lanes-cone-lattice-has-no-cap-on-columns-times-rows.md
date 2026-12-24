---
id: the-chart-lanes-cone-lattice-has-no-cap-on-columns-times-rows
kind: issue
title: The chart lane's cone lattice caps each axis's count but not their product: a needle frustum asks for 5.4 GB
status: closed
opened: 2026-12-05
closed: 2026-12-24
priority: P2
cost: E
---


Found by the rectangle-lane measurement (branch `tesslane/rectangle-measure`, base `dfa1b3c780`).

`mesh/src/trimmed.rs`, `tessellate_trimmed`'s analytic arm: `nu` comes from `ceil_count` and the rows from `AnalyticRow::lattice_rows` (its cone arm, `mesh/src/chart_table.rs`). `sizing::ceil_count` caps each count at `MAX_COUNT` (2^24), and `[mesh]`'s constants list says MAX_COUNT "caps allocation". Nothing caps `lattice_candidates`' `nu × rows`, though. The `mesh` suite was run with the measurement switch on (`CAD_MESH_RECTANGLES_ON_CHART_LANE=1`, each process under `ulimit -v 5000000`). There, `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it` (the needle frustum, δ 1e-3 to 1e-5) aborts on "memory allocation of 5368709120 bytes failed". With no cap the same row was SIGKILLed by the box's OOM killer. `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` aborts the same way under the cap. The curved lane meshes both, since it lays `nv = 1` on a cone.

On main a needle cone face that is not a rectangle takes this arm too. Whether one in the suites gets near the product is not measured. The density half is `a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`. This row is the missing cap: a lattice whose size passes the allocation cap refuses typed (`ResolutionOverflow`), as each count already does.

- 2026-12-05 (second pass, `148358f8512`) — with the cone's `lattice_rows` switched off, `winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it` no longer asks for 5.4 GB, and `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` still aborts on allocation. So that second lattice is not the cone's rows; which face and which arm lays it is not traced. The cap is owed whatever the cone's rows become.
- 2026-12-06 — **the `quadric_pair_sections` abort above is withdrawn** (the measuring lane's own finding, `tesslane/rectangle-measure` @ `53d2a226ca2`): that test never calls the mesher, and aborts under the lane's `ulimit -v` at the default ε with no switch set; it passes uncapped. The needle frustum's 5.4 GB is the evidence this row stands on.
- 2026-12-24 — closed: `trimmed::lattice_candidates` holds the lattice's points to `MAX_COUNT` before it makes one (`sizing::capped_product`), pinned by `trimmed::tests::an_analytic_lattice_past_the_cap_refuses_by_its_points`. With `how-near-a-bound-cell-a-wall-is-cut-sets-its-whole-lattice`.
