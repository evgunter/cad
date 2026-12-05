certificate-decides: INTEGRATION, first readings and the (c) list so far. Nothing repaired, nothing re-pinned, nothing pushed (the merge is one local commit, 62ab3ba31f, on 0c8419b36d; `origin/tesslane/join-split` at 0ac014e78ff).

THE MERGE, by meaning:
- `trimmed.rs` (20 hunks): join-split's retry loop whole (its `Rounds`, the fold split by an inside point on `MAX_FOLD_ROUNDS`, `Next::Rebuild`, the `Book`), with this unit's correction standing where its refinement stood: `correction::Pass` in `Emitted`; the round after the fold arm (`refine.round(&measure.verdict, rounds.corrections)`) on `correction::budget()`; on EVERY row (its refinement ran on spline and cylinder rows only, at the centroid). Gone with its side: the shared-side cure in the lane, the fold's dropped set, `MAX_GRID_RETRIES` (the correction's budget takes the place its refinement budget held), my `Cause` enum. The loop bound is `budget(MAX_FOLD_ROUNDS) + correction::budget()`. `LAST_ATTEMPT` is now the fold budget's seam only (the correction has its own), which is what "the correction has its own budget" in my forced row needs.
- Both moved one mechanism at two places: the loop in `attempt` (above), and `emit`'s per-triangle tail (its `book.push(.., wound.of(ids), ..)` kept; my lazy `correction_point` closure kept beside its `a_fold`).
- `curved.rs` (1 hunk): my correction loop carrying its `join::Book` (made per pass, returned from the loop with the accepted pass).
- `reach_probes.rs`, `route_rows.rs`: my quarter-turn doc and pins (to re-measure), its crossing-rods name and doc. Two work rows: both sides.
- The module doc's cure order is re-argued as "The order of the two cures" (fold, then correction): the fold arm changed shape (it splits, it drops nothing), so the consequence "a fold can drop a correction's point" is gone and replaced by "neither cure removes a point"; "a fold at the fold budget's end refuses without a correction tried" stands; the ceiling stays 13 (6 + 6 + 1).

ITEM 2, readings in so far (dev, ε 1e-9):
- THE FOLD CELLS MESH, all three rows green: `mesh` `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause`; `sweep` `tilted_sphere_pair::a_circle_near_the_pole_meshes_at_a_coarse_delta`; `sweep` `spheres_crossing_off_every_edge::a_trimmed_face_cut_beside_its_pole_builds`. (The digest at three ε is still to take.)
- The two `bisector_nodes` volume-oracle rows PASS (`an_oblique_seam_near_a_node_builds`, `equal_cylinders_with_meeting_axes_build_every_operation_at_the_closed_forms`); the per-triangle distance and the δ·A form are still to take.
- The crossing rods (`reach_probes::crossing_rods_mesh_manifold`) pass.
- `mesh` whole with its slow set, less main's one 37-minute row: 586 of 589. No `chord segment` panic.
- Running now: the spur scan; rounds per chart over `mesh` and `sweep` (same meter); triangle counts on `spheres_crossing_off_every_edge` here and on join-split alone.

(b) so far, pins the two units move together (base runs to follow on join-split alone and on my head alone):
- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: [544, 420] (join-split alone 1214; my head alone 558).
- `route_rows::a_body_that_meshes_records_mains_k_stream`, the slab's row: a new digest (2,963 vertices, 5,922 triangles).
- `rowless_cylinders::a_cut_wall_is_its_boundary_points_alone`: "two notches, δ 0.1" inserts 0 points where my table pins 2; the row stops at the first cell, the rest of the `CORRECTED` table is to read. With the shared-side insert gone the first triangulation differs, so fewer faces need a round there.

(c) SO FAR, ONE, before any repair:
- `sweep` `snowman::a_cap_thinner_than_delta_encloses_its_volume` (join-split's row): "the three-face cap of height 0.03 toward latitude 68, azimuth 0, δ 0.1: encloses 0.2437 of the body's volume", where the row's band is [0.5, 1]. The mesh is returned, a closed manifold (the row checks that first) and within δ by its certificates; it is a cap thinner than δ meshed coarser. The row's 30 two-face cells all pass before it; it stops at this cell, so the other two "foot's witness" cells (latitude 70, δ 1 and 0.3) are unread; I will print all three. The row's own doc says of the fourth three-face cap that the family "meshes down to a few hundredths of its volume" and holds that one only to a positive volume. The half is a measured margin taken with the sphere arm at δ/2; at δ the chord count on the cap's rim falls. I do not repair it: either the band for the three-face cells is re-derived (what a cap of height h under δ can lose), or the cell is held as the fourth is, or it is a finding that a thin cap at δ loses three quarters of its volume and something should hold it. Your ruling; the three ratios follow when printed.

The three `bisector_nodes` reds on the integrated tree are main's own (red on main alone, in my report).
