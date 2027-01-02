---
id: main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b
kind: issue
title: Main red: seventeen slow rows that no open row holds, in the nightly of 2026-12-23 at d35fffba5b
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the BOXFINISH orchestrator in the nightly of 2026-12-23 (run 51255719130, main at `d35fffba5b`), whose full suite has 171 red tests. The other 154 are named in the tracker already (matched by test name, not read one by one). Nothing below is bisected, and nothing is compared with a later main.

The last column is the nightly of 2026-12-22 (run 50980679397, `3787c9bca9`). "Not seen" means that its logs hold no result for the test.

**Six time out at 1800 s**, all in `sweep`'s `a_rod_crossing_a_cones_side_at_a_tangency`, last edited on 2026-12-22 (SECTCONE's PR 9749). None was seen the day before. So the first question is whether they ever finished on a hosted runner, and what they cost.

| row | ε |
|---|---|
| `a_rod_crossing_a_cones_side_builds_in_every_order` | default, 1e-12 |
| `a_narrow_cone_crossing_the_cones_side_builds_with_k_second_but_its_difference` | default, 1e-12 |
| `a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order` | default |
| `a_rod_near_the_generator_builds_in_every_order` | default |
| `a_narrow_cone_crossing_the_cones_side_builds_with_k_first` | 1e-12 |
| `a_rod_turned_in_the_tangent_plane_builds_in_every_order` | 1e-12 |

**What one costs with no limit** (ONEROUND, 2026-12-24): `a_rod_turned_in_the_tangent_plane_builds_in_every_order` passes at the default ε in 30 min 56 s, run alone in a cloud session on `1541ba5339` (PR 10260's reviewed head). It took 1,791 s in this nightly, nine seconds under the limit, so it is a seventh at the default ε on a slightly slower runner. It finishes and its answer is right: this one is cost, and no wrong reading.

**Three of the six at the least ε, with no limit** (SECT, 2026-12-25). Main at `24bc50b194e`, ε 1.37e-12, debug build, two to four jobs on four cores, and the check of held readings switched off in a scratch checkout. Every body's volume agrees with the chords'.

| row | points answered | cost |
|---|---|---|
| `a_rod_crossing_a_cones_side_builds_in_every_order` | six runs, 313 of 313 each, 0 wrong: passes | 12,640 s |
| `a_narrow_cone_crossing_the_cones_side_builds_with_k_first` | three runs, 291 of 291 each, 0 wrong: passes | 14,857 s |
| `a_narrow_cone_crossing_the_cones_side_builds_with_k_second` (once `…_but_its_difference`) | three runs, 291 of 291 each, 0 wrong: passes | 11,398 s |

- **They answer since PR 10953**, by which a bisection's piece budget no longer counts the knot spans it starts from. The rod's section edges hold 4,444 and 4,449 spans at this ε, past the budget of 4,096. With that rule undone the rod's ∩, K first, builds, and refuses 154 of the 188 points it was read at, all as `EdgeCarrierUnsupported`, `Uncrossable`, `Spline`.
- **They stay listed as timeouts**: three to four hours is no slow row's cost.
- **What the cost is.** Nine stack samples, three a row, are all inside point queries and none inside the Boolean. Four are in `topo::region`'s `meetings`, a path read against a face's edges. Four are in `cover::face_ball_about` under `solid_contain::selection_ball`, which every query asks for each face: on a cone face `cone_hull_may_miss_apex` (`crates/topo/src/cover.rs:1279`) lifts each loop again (`Lift::decided`, `:1295`), which projects the edge's thousands of spans to the cone's chart. That repeat is `work/boxes/a-face-cover-is-read-again-for-every-direction.md`'s.
- **Time them again after PR 11224**, whose fitted section curve holds only the spans that its branch needs.

**The other eleven**, in `sweep` but for the last:

| row | ε | reads | the day before |
|---|---|---|---|
| `a_curved_pair_parting_beside_a_shared_arc::the_difference_holds_in_every_pose_at_interval` | 1e-6 | `SectionArcTangent` for a body | passed in 141 s and 189 s, at the shards that ran it |
| `a_plane_through_a_cones_apex::a_plane_through_a_60_degree_cones_apex_cuts_its_closed_forms` | default | lands at tilt 0.001, where `SectionGermsEscalated` is pinned. Its 30° sibling has GREEN's `main-red-a-plane-a-milliradian-off-a-cones-ruling-lands-where-the-row-pins-the-apex-pair-in-band` | passed |
| `a_spiric_cut_far_off_and_turned_reads_as_at_home::a_carried_region_at_the_certified_scalar_holds_its_volume` | 1e-12 | `SeamUnspanned`, `contact_touch` over `[0, 3.3e-6]`. Leads: PR 9695 and PR 9839, both on that reader and both in the window | passed |
| `a_vertex_on_a_grazing_plane::a_far_stated_planes_section_reading_is_the_stored_planes` | 1e-6 | `SliverSector`, `enters_material` in band | passed at two ε |
| `cylinder_sphere_frame::a_brick_into_the_chorded_cap_combines_with_a_result_holding_it` | 1e-12 | `CurvedPierceUnsupported` for all three operations, after 404 s | not seen |
| `germ_plane_torus_frame::a_plane_at_45_degrees_off_the_centre_builds_every_op_to_its_volume` | 1e-12 | times out at 1800 s | passed in 1245 s |
| `review_5956_r2_probes::r2_cone_on_a_cylinder` | 1e-12 | 56 of 63 normals land, under its floor of 93% | passed |
| `section_ellipse_seam_poses::planes_nearly_along_the_axis_through_a_seam_vertex_split` | 1e-12 | `SectionUnresolved` for a body. Its sibling `planes_through_the_axis_nearly_along_it_split` is named in the tracker | not seen |
| `split_cylindrical_feature_box::a_box_with_a_bore_along_y_splits_on_the_cutaway_plane` | 1e-12 | the pads sum to 5.0e-10, past 4e-10 | not seen |
| `wedge_end_doors::a_plane_tangent_to_a_holes_union_is_embedded_whichever_side_hole_and_tilt` | 1e-6, 1e-12 | at 1e-12 `pc_axis_plane_parallel` escalates where a body is wanted; at 1e-6 a body lands where an escalation is wanted | failed |
| `topo`'s `a_circle_no_row_holds_ends_alike_in_every_form::a_rim_no_row_holds_ends_alike_in_every_form_at_interval` | 1e-12 | `pcurve_map_residual` escalates, over `[0, 2.5e-12]` | passed |

- 2026-12-24 (PERF): `planes_nearly_along_the_axis_through_a_seam_vertex_split` is red at the default ε too, on main `309ecd214`: `Finish EdgeJoin`, at θ 3e-4 and 3e-5, for (1, 0) with c 50 and for (-1, 1) with c -50.

**Where to start.** The run's `attribution` job was still bisecting when this was filed. Read its result first.

**What done is.** Each row green, or pinned at a reading shown right, with a row on the program whose merge moved it.
- 2026-12-25 (SECTARMS, PR 10478): two more poses of `planes_nearly_along_the_axis_through_a_seam_vertex_split` read the same `Finish EdgeJoin` with that PR, θ 1e-4 for (1, 0) with c 50 and for (-1, 1) with c -50. Main refused them earlier, at a cut of the star's own, and its table pinned that.

- 2027-01-02, ε 1e-6, main `00023a7daf5` and `f4e1aa9ab2c` alike: `a_curved_pair_parting_beside_a_shared_arc::the_difference_holds_in_every_pose_at_f64` is red too, with the `SectionArcTangent` of its interval twin in the table, and no open row named it.
- The same runs: `a_far_stated_planes_section_reading_is_the_stored_planes` stops otherwise than the table says, at ψ 1e-5, L 100: `CrossingEscalated`, `AxisParallel` in band, margin 9.9999999998e-6 (`geom_brep::EdgeFacePose::PlaneRun`).

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424:

- `review_5956_r2_probes::r2_pit_secants` is red, which no open row says: the 30°
  pit lands 56 of 63 normals, under the floor of 93%. The seven at γ 1.5707 refuse
  `Join(SectionUnresolved)`, on an edge end 2.9e-12 to 3.4e-12 off.
  `r2_cone_on_a_cylinder` in the table above, with the same count, passes.
- `a_carried_region_at_the_certified_scalar_holds_its_volume` still stops on
  `SeamUnspanned`, its touch now over `[0, 1.370022e-12]`, just past the band's zero.
