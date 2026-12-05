# The mesh suite with the switch on (CAD_MESH_RECTANGLES_ON_CHART_LANE=1)

Tree: dfa1b3c780 + the seam (branch tesslane/rectangle-measure).
`ulimit -v 5000000; CAD_MESH_RECTANGLES_ON_CHART_LANE=1 cargo nextest run --release -p mesh --no-fail-fast -j 3`
589 run, 555 passed, 34 failed (log: data/mesh-switch.log.gz).

| class | binary | n | tests |
|---|---|---|---|
| digest / bytes / K-stream pins | mesh::all | 7 | d9_mesh_goldens x2 (24 of 64 body/δ pairs move), route_rows::an_obliquely_placed_rectangle..._to_mains_bytes, split_rulings::the_join_splits_the_same_at_every_eps, the_one_face_ball::a_wrap_tip_cap_meshes_off_its_rim, route_rows K-stream x2 |
| triangle-count pins | mesh | 2 | curved::tests::a_split_then_placed_swept_face_is_not_refused, trimmed::tests::the_cone_and_torus_arms_boundary_chords_step_within_their_lattice |
| triangle-count pins | mesh::all | 3 | issue685_nu1_sizing x2 (cone strips), revolves::sphere_pole_faces_are_floored_too_though_they_never_needed_it (pole floor nu=3 vs 4) |
| rows whose subject is the curved lane or its route | mesh | 5 | chords::tests::each_arm_of_the_rule_answers_its_lanes_lattice, curved::tests::a_pole_entry_sits_on_its_own_box_in_v, curved::tests::every_curved_walk_is_its_own_bounding_rectangle, join::tests::a_side_from_a_cones_apex_splits_on_the_rectangle_lane, walk::tests::a_rim_junction_inside_the_pole_band_trips_the_guard |
| rows whose subject is the curved lane or its route | mesh::all | 1 | the_one_slit_band::a_filleted_holes_one_slit_band_meshes_with_its_slit_points_between_rows |
| a refusal changes kind, or a mesh becomes a refusal | mesh::all | 14 | meridian_free_face x3 and loops_with_no_rim::a_rim_free_loop_on_a_chart_with_no_pole... and loops_the_meridian_guard_admits::a_strutted_cap... (DomainUnread OuterOpen), loops_with_no_rim x3 more (UnsupportedCurve no stored pcurve / MissingEntity), iso_rectangle_door::a_zero_width_slit... and patch_memo::the_curved_lane_misses... (LiftGap), the_one_face_ball::a_slit_between_the_tips_is_not_the_strip (SelfTouchingTrimLoop), split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes (SphereTrimShape DevelopedMerge), review_m2_pr6_errors::survives_certificate_exceeded_unreachable_over_body_sweep (FoldedTriangle, extreme torus δ=3), review_m2_pr6_errors::survives_denormal_delta_typed_overflow_on_curved_bodies (a count no longer overflows) |
| allocation failure (abort) | mesh::all | 2 | winding_rows::the_whole_frustum_refuses_in_its_window_and_meshes_outside_it (5 368 709 120-byte allocation: needle frustum's cone rows), quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale (allocation failure under the 5 GB cap) |

Render pins: none in this crate.
