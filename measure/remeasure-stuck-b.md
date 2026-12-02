# EMBEDCHART re-measure: tree STUCK, letter b

MEASUREMENT ONLY, never merged. Lane `embedchart-remeasure-stuck-b`.

**Tree.** `origin/embed/stuck-typing` at `e8d3e2cd5f` (EMBED's unit, PR
7974: `departure`'s both-stuck return narrowed to two parts stuck at a
common point, `stuck_together`; verdict-read merged). Its base is EMBED's
landing branch `66370b338c`, **not current main**, and it was measured
as it stands: main was not merged in. Two consequences for these rows:
the tree does **not** hold EMBED's cone unit (PR 7605: no `cone_regular`,
no focal chart curve), and main's pencil pin
(`a_cap_joining_arcs_of_two_ellipses_refuses_at_their_corner`) is not on
it (ported here as a printing test, below).

**Harness.** EMBEDCORNER's port (`origin/embedcorner/remeasure-stuck`
`140111aea`: the census door `TMP_GATE` asked from
`AtRestBody::validate` of every solid of every finished body, budgets
depth 40 / 65,536 pairs; the departure trace `TMP_TRACE`, `[R]` a
refusal with both presentations and `[D]` a floor's last split; sites
stamped by line) plus one `MEASUREMENT ONLY:` commit here (`c83ac54640`):
every `Sweep::run` resets the six-row trace share (so a direct ask, not
only a door, gets its rows), `TMP_TRACE_ALL` lifts the cap, and main's
`pencil_cut` is ported as `tmp_measure_pencil_cuts`.

**Sites named** (line numbers on this branch's `injective.rs`):
- `@5139` `beside_curve`'s unread corner (`Stuck::Vertices`): a cell
  holding a vertex where a curved edge meets another that no corner
  reading reads;
- `@2074` `unread`: a shared edge no presentation reads (`Stuck::Edge`);
  `Local@2076` its far-edge `Local`;
- `@6539` `leaves_graph`'s reflex corner (`Leaves::Reflex`);
- `@7191` `leaves_line`'s `Structural`; `@6577` `line_onward`'s;
- `@3063` `present_chart_in`: a line on a periodic axis whose sheet is
  unknown;
- `Local@5148` `beside_curve`'s last arm; `Local (other site)` any other
  `Local`.

**Both-stuck return** below means `departure`'s `stuck_together`
refusal on this tree: both parts stuck (`Structural`, or read past at the
vertex) at a common point, refused with no split. Each refusing solid
shows one exit, its first refused pair (the walk stops there).

**Profile.** release at **opt-level 1** (`CARGO_PROFILE_RELEASE_OPT_LEVEL=1`,
line tables): dev ran about 300× the census's opt-3 times, and opt 3 is
OOM in this container for the `all` crates. Every timing is opt-1, two
tests at a time on 4 cores while other builds ran. Counts are door asks
(`E` embedded, `R` refused, `C` crosses); a body validated twice counts
twice. Per-test logs are not committed (scratch).

## 1. `departure-reads-no-curved-corner-off-its-shared-edge` — PARTIAL (10 hold, 31 SAME, 15 SAME+MOVED, 10 MOVED, of 66)

Enumerated from the row's sections, by name, since its latest sections
scope it by test and by census bucket:
- **the cylinder census bucket** (2026-11-21, "49 tests", 11 families
  named, 18 singletons not): every census test (`census-c2a0c41f40.json`
  on `embed/gate-measure`) in the five cylinder buckets it names
  (cylinder/cylinder, cylinder/plane, plane/cylinder at an edge;
  cylinder/cylinder, cylinder/plane at a vertex) whose module is one of
  the 11 families: **48 tests**, not the 49 (the 18 singletons are not
  recoverable from the row; the trace lane's list was not committed).
  `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_takes_a_decided_door`
  is `…_is_read_as_skew` on this tree, run under that name;
- **the iso-end twelve** (2026-11-22), by name (six of them are in the
  families above);
- **the seven cone tests** (2026-11-23), by name;
- **the suite pins**: the lune's hollow with its seam off the equator
  (the title's "sphere where a meridian meets an off-axis circle"), the
  off-axis sphere bodies, the tee, the drum's cap disc, and main's
  pencil pin ported (`tmp_measure_pencil_cuts`: eight cuts, both
  scalars, printed not asserted).

The tour bodies the row names (`chute`, the buds, `diefillet`, the
heatsinks, SEAMDIAG's lily leaves and Klein loop) all hold on row 4's
walk.

Classification per test: **SAME** where every refused ask's first exit
has a face `Structural` at `beside_curve`'s unread corner (`@5139`, the
row's raising site), whether at the both-stuck return or at the depth
floor; **MOVED** where none has; **SAME+MOVED** where both occur.

| witness | result | door asks | exits (first refused pair per refused ask) |
|---|---|---|---|
| `a_ruling_lying_on_a_wall::a_half_rods_rim_across_a_rods_wall_moves_with_its_flat_face` | pass, 1.2 s | f64 5E, f64 4R | 3× both presented, floor; 1× Local (other site) |
| `a_ruling_lying_on_a_wall::a_prism_edge_on_the_tubes_wall_builds_every_op_but_its_parting` | pass, 1.2 s | f64 4C, f64 49E, f64 4R | 4× both presented, floor |
| `a_ruling_lying_on_a_wall::a_rim_across_a_walls_ellipse_builds_every_op_in_both_orders` | pass, 13.5 s | f64 66E, f64 18R | 12× both presented, floor; 4× S@5139 floor; 2× both-stuck(5139) |
| `a_ruling_lying_on_a_wall::a_ruling_across_an_ellipse_builds_every_op_but_its_slit` | pass, 0.5 s | f64 13E, f64 4R | 4× both-stuck(5139) |
| `a_ruling_lying_on_a_wall::two_slanted_bottoms_crossing_on_one_wall_build_every_op` | pass, 2.5 s | f64 25E, f64 6R | 6× both-stuck(5139) |
| `a_vertex_on_a_grazing_plane::an_unresolved_section_reading_keeps_the_offsets_verdict` | pass, 572.2 s | f64 66E, f64 34R | 17× both-stuck(5139); 10× both presented, floor; 7× both presented, pair budget |
| `a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section` | pass, 42.0 s | f64 154E, f64 32R | 30× both-stuck(5139); 2× both presented, floor |
| `a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section` | pass, 851.7 s | f64 56E, f64 88R | 48× both-stuck(5139); 36× both presented, floor; 4× Local@5148 |
| `bisector_lane_stubs::a_right_angle_stub_builds_every_operation_at_its_closed_form` | pass, 40.0 s | f64 66E, f64 30R | 28× Local@5148; 2× Local (other site) |
| `bisector_lane_stubs::a_slanted_stub_builds_every_operation_at_the_quadratures_intersection` | pass, 0.8 s | f64 6E, f64 16R | 16× both-stuck(5139) |
| `bisector_lane_stubs::a_wall_stored_far_off_its_faces_builds_at_the_closed_form` | pass, 36.5 s | f64 22E, f64 8R | 8× Local@5148 |
| `bisector_nodes::a_rim_vertex_on_a_node_refuses_as_a_node_on_the_boundary` | pass, 4.4 s | f64 16E, f64 4R | 4× Local@5148 |
| `bisector_nodes::a_rod_against_a_bore_builds_every_operation` | pass, 39.1 s | f64 23E, f64 42R | 40× both-stuck(5139); 2× Local@5148 |
| `bisector_nodes::a_rod_glued_in_its_bore_answers_alike_in_either_order` | pass, 4.4 s | f64 23E, f64 4R | 3× Local (other site); 1× both presented, floor |
| `bisector_nodes::a_seam_builds_from_twice_root_band_off_a_node` | pass, 2.7 s | f64 24E, f64 32R | 32× both-stuck(5139) |
| `bisector_nodes::a_single_cap_just_past_the_band_builds_as_the_parting_leaves_it` | pass, 168.3 s | f64 48E, f64 96R | 70× Local@5148; 17× S@7191 floor; 9× Local (other site) |
| `bisector_nodes::an_edge_near_a_node_crosses_through_the_bisector_planes` | pass, 101.5 s | f64 96E, f64 112R | 56× both-stuck(5139); 40× Local@5148; 9× Local (other site); 5× S@7191 floor; 2× S@5139 floor |
| `bisector_nodes::an_oblique_seam_near_a_node_builds` | pass, 4.0 s | f64 24E, f64 32R | 32× both-stuck(5139) |
| `bisector_nodes::equal_cylinders_with_meeting_axes_build_every_operation_at_the_closed_forms` | pass, 3.8 s | f64 20E, f64 40R | 40× both-stuck(5139) |
| `bisector_nodes::slanted_bores_build_every_operation_one_difference_pinched_to_itself` | pass, 51.7 s | f64 48E, f64 46R | 42× both-stuck(5139); 3× S@5139 floor; 1× both presented, floor |
| `bisector_nodes::the_family_re_posed_builds_the_same` | pass, 0.7 s | f64 4E, f64 8R | 8× both-stuck(5139) |
| `bisector_nodes::two_crossing_bores_build_every_operation_at_the_closed_forms` | pass, 2.3 s | f64 18E, f64 16R | 16× both-stuck(5139) |
| `crossing_equal_rods::a_rod_cut_obliquely_and_glued_back_is_the_rod` | pass, 3.9 s | f64 35E | — |
| `crossing_equal_rods::crossing_rods_at_rest_spins_hold_a_bounded_enclosure` | pass, 2.5 s | f64 29E, f64 4R | 2× S@5139 floor; 2× both-stuck(5139) |
| `crossing_equal_rods::crossing_rods_build_past_the_ellipse_edge_copy` | pass, 2.5 s | f64 29E, f64 4R | 2× S@5139 floor; 2× both-stuck(5139) |
| `parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling` | pass, 2.2 s | f64 22E, f64 6R | 4× Local (other site); 2× S@5139 floor |
| `parallel_cylinder_join::an_island_and_a_turned_pose_join_along_their_rulings` | pass, 4.8 s | f64 46E, f64 12R | 8× S@5139 floor; 4× Local@5148 |
| `parallel_cylinder_join::equal_wider_and_nested_rods_join_along_their_rulings` | pass, 8.9 s | f64 66E, f64 18R | 10× S@5139 floor; 8× Local (other site) |
| `parallel_cylinder_join::one_face_walls_read_their_axes_as_an_angle` | pass, 2.5 s | f64 56E, f64 12R | 12× S@5139 floor |
| `parallel_cylinder_join::rods_across_the_wall_join_along_their_rulings` | pass, 9.3 s | f64 64E, f64 20R | 12× S@5139 floor; 8× Local (other site) |
| `parallel_cylinder_join::seams_lying_on_the_walls_read_the_axes_across_the_region` | pass, 16.6 s | f64 147E, f64 42R | 26× S@5139 floor; 12× both-stuck(5139); 4× Local (other site) |
| `parallel_cylinder_join::the_rim_crossing_rods_build_in_every_op` | pass, 10.3 s | f64 49E, f64 24R | 16× S@5139 floor; 8× both-stuck(5139/6577) |
| `parallel_cylinder_join::the_walls_join_along_their_carried_rulings` | pass, 4.6 s | f64 16E, f64 6R | 4× Local (other site); 2× S@5139 floor |
| `pis_arc_capped_poses::every_tilted_cut_section_face_is_counter_clockwise` | pass, 6.2 s | f64 80E | — |
| `pis_arc_capped_poses::every_tilted_cut_wall_reads_its_truth` | pass, 9.8 s | f64 80E | — |
| `ring_carry_through_by_piece::a_concave_band_meters_a_polygonal_ring_off_the_stations` | pass, 4.8 s | f64 17E, f64 2R | 2× Local (other site) |
| `ring_carry_through_by_piece::a_curved_mates_ring_refuses_at_the_ladder_gate` | pass, 0.4 s | f64 9E | — |
| `ring_carry_through_by_piece::a_lens_ring_beside_a_hole_rim_builds_in_either_order` | pass, 9.0 s | f64 18E, f64 18R | 18× S@5139 floor |
| `ring_carry_through_by_piece::a_ring_refuses_at_its_least_margin_in_either_subtraction_order` | pass, 5.6 s | f64 15E, f64 12R | 12× S@5139 floor |
| `ring_carry_through_by_piece::a_three_arc_ring_is_metered_arc_by_arc_in_every_subtraction_order` | pass, 18.3 s | f64 36E, f64 36R | 36× S@5139 floor |
| `sheets_part_on_slanted_rims::a_rim_crossing_with_the_inner_plane_steeper_builds` | pass, 0.5 s | f64 11E | — |
| `sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op` | pass, 11.2 s | f64 162E, f64 18R | 18× both-stuck(5139) |
| `verbs_germarms2::every_pose_of_the_family_builds_at_its_closed_form` | pass, 15.7 s | f64 120E, f64 240R | 240× both-stuck(5139) |
| `verbs_germarms2::seams_off_the_pinch_build_every_operation_at_the_closed_form` | pass, 0.8 s | f64 6E, f64 12R | 12× both-stuck(5139) |
| `verbs_germarms2_interval::the_meeting_axes_pose_builds_at_the_certified_scalar` | pass, 1.8 s | Interval 4E, Interval 2R | 2× both-stuck(5139) |
| `boolean::node_probe_rows::a_piece_of_the_subtraction_built_by_hand_is_a_finished_body` | pass, 0.1 s | f64 1R | 1× both-stuck(5139) |
| `boolean::node_probe_rows::the_bicylinder_built_by_hand_is_a_finished_body` | pass, 0.1 s | f64 1R | 1× both-stuck(5139) |
| `a_plane_near_a_needle_cones_apex::a_needle_cone_cut_off_its_apex_lands_its_closed_forms` | pass, 101.4 s | f64 13E, f64 5R | 5× S@2074 floor |
| `a_plane_moved_to_a_cone_apex::a_plane_moved_to_the_apex_band_plans_the_ellipse_it_cuts` | pass, 1.8 s | f64 3E | — |
| `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces` | pass, 52.0 s | f64 490E, f64 104R | 98× both-stuck(5139); 2× other:D Depth d40 Cone 2v1 Local@2076 x Plane ; 2× S@2074 floor; 2× S@5139 floor |
| `a_cone_apex_meets_a_vertex::two_cones_through_one_apex_build_across_the_pose_families` | pass, 22.5 s | f64 2C, f64 90E, f64 74R | 72× both-stuck(5139); 1× S@5139 floor; 1× S@2074 floor |
| `a_cone_apex_meets_a_vertex::two_cones_through_one_apex_cross_along_their_common_rulings` | pass, 1.3 s | f64 5E, f64 5R | 5× both-stuck(5139) |
| `reach_cone_root_lane::every_op_on_a_cone_wall_answers_its_truth_or_refuses_typed` | **timed out** at 2,400 s (asks to then) | f64 37E, f64 13R | 13× both-stuck(5139) |
| `reach_probes::a_cone_face_met_on_its_axis_meshes_at_every_delta` | pass, 15.5 s | f64 39E, f64 21R | 18× both-stuck(5139); 3× S@5139 floor |
| `emit_union_seam_rank::crossings_of_one_open_arc_name_apart_by_sense_in_every_member_order` | pass, 10.9 s | f64 39E, f64 14R | 14× S@5139 floor |
| `intent_s6_d_tangency::a_tangent_arc_leaving_the_trace_proves` | pass, 4.0 s | Sym<f64> 2E, Sym<f64> 1R, f64 7E, f64 2R | 3× S@5139 floor |
| `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` | **FAILS**, 31.3 s (`m10_di_dual_corpus.rs:228`: `loft_prism` census disagrees across scalars, f64 `Some(false)` vs Interval `Some(true)`) | Interval 213E, f64 374E | — |
| `m4_pr8_corpus_interval::every_document_evaluates_green_at_interval` | pass, 47.9 s | Interval 453E, Interval 1R, f64 138E | 1× both presented, pair budget |
| `review_m5_pr9_doc_probe::the_boss_union_document_row_interval_bit_replay` | pass, 1.7 s | Interval 8E, f64 2E | — |
| `review_fillet_e2_probes::a_ring_of_arcs_of_two_circles_is_metered_arc_by_arc` | pass, 3.6 s | f64 14E, f64 8R | 8× S@5139 floor |
| `self_intersection_proves_injectivity::a_lunes_hollow_with_its_seam_off_the_equator_refuses_across_the_seam` | pass, 0.7 s | Interval 2E, f64 4E, f64 2R | 2× both-stuck(5139) |
| `self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk` | pass, 3.3 s | f64 46E | — |
| `self_intersection_proves_injectivity::tmp_measure_pencil_cuts` | pass, 2.5 s | Interval 8E, Interval 12R, f64 16E, f64 16R | 28× both-stuck(5139) |
| `self_intersection_proves_injectivity::a_cylinder_cylinder_tee_builds_and_its_injectivity_holds_where_two_arcs_of_its_ellipse_meet` | pass, 3.0 s | Interval 6E, Interval 1R, f64 18E | 1× S@5139 floor |
| `self_intersection_proves_injectivity::a_drum_cavitys_cap_disc_on_two_half_circles_holds` | pass, 0.6 s | f64 2E | — |
| `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew` | pass, 249.8 s | f64 63E, f64 6R | 6× S@5139 floor |

`intent_s6_d_tangency` asked one door at `Sym<f64>` (the harness prints
the scalar's type name). The suite pins ask their bodies partly by door
and partly directly; the lune's two refused asks are its f64 door asks.

**Cause.**
- **Still the row's, mostly at the both-stuck return.** In 46 of the 66
  tests the first exit of some refused ask is `beside_curve`'s unread
  corner. Where both faces are stuck there at the same vertices
  (bisector nodes, the germ arms, the cylinder census corners, the two
  cones through one apex, the off-equator lune's sphere halves `7v1 ×
  8v1` across the seam, all eight pencil cuts at both scalars) `departure`
  refuses at the **both-stuck return** with no split; where one face is
  presented, the pair runs to depth 40 (`S@5139 floor`: the parallel
  joins, the ring families, the iso-end editor rows).
- **The off-equator lune refuses at once**, both-stuck, where main's pin
  measures about 2,700 splits and 9 cells: this tree returns before
  splitting.
- **The tee holds at f64 but refuses at `Interval`** at a door ask: `A`'s
  wall `4v1` (`@5139`, unread corner at `1v3`, the two ellipse arcs at a
  vertex alone) × `B`'s cap `6v5` presented by its quadrant, depth 40.
  The pin asserts f64 only.
- **MOVED exits** (off the row): `beside_curve`'s last arm (`Local@5148`,
  EMBEDCORNER's converging-walls row) in the bisector stubs and nodes;
  pairs presented on both sides and unparted at the floor or the pair
  budget (the grazing-plane and ruling rows); `leaves_line`'s
  `Structural` (`@7191`) in two node rows; on the needle cone, `unread`
  (`@2074`) on the cone's section arc, which this tree cannot read without
  PR 7605.
- **HOLDS (10)**: every door ask embedded; among them the off-axis sphere bodies, the drum's cap
  disc and the plane moved to the cone's apex.
  `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`
  is among them by its door asks (587, all embedded) but **the test
  fails** on its own assertion (`loft_prism`'s census disagrees across
  scalars), reported, not traced.
- **`reach_cone_root_lane` timed out** at 2,400 s (opt 1; 20 s at opt 3
  in the census): 13 refused asks by then, all the both-stuck return.
- **Not separated**: which of the row's shapes (two different conics, a
  line and a conic, a spiric continued) each `@5139` corner is; the trace
  prints the vertex, not the corner's two edges.

## 2. `curved-presentation-reads-plane-and-cylinder-images-only` — PARTIAL (1 holds, 5 SAME, 9 SAME+MOVED)

Enumerated from the row's sections, by name: the two cone cavities
(2026-11-18), the spline-section group's named row, the two cone
sightings and the three plane/cone tests (2026-11-21/23), the seven
plane/torus tests (2026-11-22). The 24 cone/cone census tests are not
re-run here: the row's 2026-12-01 section hands a cone's section arc to
EMBED's `a-cones-section-arc-is-presented-as-a-curve-by-no-reading`
(those that are also row 1's are under row 1). The Villarceau unit pin
(`injective::focal_rows`) does not exist on this tree (no cone unit).
All 15 tests pass.

| witness | result | door asks | exits (first refused pair per refused ask) |
|---|---|---|---|
| `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges` | pass, 1.7 s | f64 12E, f64 4R | 4× both-stuck(5139) |
| `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` | pass, 0.5 s | f64 2E, f64 3R | 3× both-stuck(5139) |
| `lift_probes::the_spline_section_bodies_read_lifts_that_close` | pass, 707.9 s | f64 4E, f64 2R | 1× both-stuck(2074); 1× both-stuck(5139) |
| `lift_probes::every_loop_of_a_door_built_curved_face_has_a_lift_that_closes` | pass, 167.1 s | f64 94E, f64 10R | 4× both presented, floor; 3× both-stuck(5139/6539); 3× S@5139 floor |
| `reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta` | pass, 289.5 s | f64 78E, f64 6R | 6× S@2074 floor |
| `reach_probes::ringed_curved_faces_that_still_refuse_answer_by_cause` | pass, 71.0 s | f64 81E, f64 24R | 12× both-stuck(5139/6539); 8× S@2074 floor; 3× Local (other site); 1× S@5139 floor |
| `a_ring_on_a_cone_face::a_box_edge_through_a_cone_wall_crosses_it_at_the_rings_corners` | pass, 32.6 s | f64 90E | — |
| `split_rulings::a_run_on_a_cone_face_cut_by_an_oblique_plane_meshes` | pass, 33.2 s | f64 6E, f64 11R | 8× S@3063 floor; 3× S@5139 floor |
| `germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name` | pass, 2.4 s | f64 7E, f64 3R | 3× both-stuck(5139/6539) |
| `germ_plane_torus_spiric::the_donuts_spiric_poses_build_their_true_bodies` | pass, 67.9 s | f64 67E, f64 42R | 24× both-stuck(5139); 18× both-stuck(5139/6539) |
| `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` | pass, 34.8 s | f64 25E, f64 240R | 240× both-stuck(5139) |
| `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed` | pass, 1.5 s | f64 2E, f64 1R | 1× both-stuck(5139/6539) |
| `lift_probes::a_ring_sits_in_its_outer_loops_polygon_but_on_the_ball_less_the_tube` | pass, 139.4 s | f64 52E, f64 10R | 4× both presented, floor; 3× both-stuck(5139/6539); 3× S@5139 floor |
| `reach_probes::a_torus_wall_holding_a_spiric_ring_meshes_on_the_torus_row` | pass, 16.3 s | f64 19E, f64 12R | 12× both-stuck(5139/6539) |
| `reach_probes::a_ring_stored_a_period_away_meshes_where_the_door_moves_it` | pass, 32.8 s | f64 76E, f64 21R | 21× both-stuck(5139/6539) |

**Cause.**
- **SAME (5).** The cone cavities refuse plane `6v1` × cone `9v1`
  across the hyperbola `17v1` at the **both-stuck return**: both
  `Structural` at `beside_curve`'s unread corner at its two ends
  (`11v1`, `12v1`), no split. That is the row's two unread images (the
  cone's `Projected` hyperbola, a plane bounded by a spline), raised at
  the corner. The spline-section row refuses cylinder × sphere at the
  both-stuck return, one solid at `unread` itself (`@2074`, edge 0). The
  fat corner bar's lens (240 asks) is the both-stuck return at `@5139`
  on both faces, torus × plane and plane × plane. The unit funnel stops
  at the pair budget with the cone `unread` (`@2074`) at its last split.
- **SAME+MOVED (9).** In five of the seven plane/torus tests the pair
  is still refused at the both-stuck return, but only the **plane** is at
  the unread corner (`@5139`): the **torus** is now typed at
  `leaves_graph`'s reflex corner (`@6539`, `Leaves::Reflex`), so its
  spiric image is read through the corner and decided reflex rather than
  left unread. The donuts read 24 asks with both at `@5139`, 18 with the
  torus at `@6539`. The cone mesh rows add exits off this row:
  `present_chart_in`'s line with no sheet (`@3063`, eight asks of the run
  on a cone face) and plane × cylinder pairs presented on both sides and
  unparted at depth 40 (the two lift rows).
- **HOLDS (1).** `a_box_edge_through_a_cone_wall…`: 90 asks embedded.
- **Separation not done.** Whether a cone exit here (`@2074` on the
  funnel and `ringed_curved_faces…`) is a hyperbola/parabola (this row) or
  a section ellipse (EMBED's cone row, which this tree's missing PR 7605
  reads on main) was not printed.

## 3. `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64` — HOLDS (2 of 2)

| witness | result | door asks | exits |
|---|---|---|---|
| `self_intersection_proves_injectivity::the_ring_and_the_block_hold_mirrored_across_a_generic_plane` | pass, 2.3 s | Interval 7E, f64 16E | — |
| `self_intersection_proves_injectivity::a_flap_through_the_mirrored_rings_wall_never_holds` | pass, 0.8 s | Interval 2E, f64 4E | — |

The pin asserts the mirrored block (on the grid and off it) and the
mirrored near-full ring hold at **both** scalars (`holds_at_both`), and
the two faces at the block's vertex alone hold alone at both; it passes.
Its mirrored bodies are asked directly (no door): the trace printed no
refusal (no `[R]`, no `[D]`) under `TMP_TRACE`. The door asks (16 f64,
7 `Interval`) are the unmirrored builds, all embedded. The negative
beside it (a flap through the mirrored ring's wall) passes: `Violated`
as pinned.

**Cause.** No exit: the row's two halves (the ring's `sheets → Local`,
the block's unsigned corner at `Interval`) are both closed on this tree,
as the row's 2026-11-24 and 2026-11-30 sections found on main. Which
change closed the block's half on this tree was not traced.

## 4. `the-lily-lantern-refuses-departure-on-its-cone-torus-pair-in-a-tilted-frame` — HOLDS (1 of 1, f64 only)

The tour walk (`demos/tour`, `cargo run --example embed_walk`, built
release at opt 1, `TMP_TRACE` on), whole walk, ε 1e-9, depth 40, 65,536
pairs:

| witness | verdict | cand | disc | refused | splits | time |
|---|---|---:|---:|---:|---:|---:|
| `lily/lily_lantern` | `Embedded` | 14 | 1,498 | 0 | 1,484 | 0.25 s |

The row's refusal was `Uncertified { 3v1, 12v1, Edge(19v1), Departure }`
at 33 candidates, 20,254 discharged, 76 refused (main `2da45c59f`); EMBED's
collinear-cover lane read it `Embedded` at 33 / 5,620 / 0 / 5,587. Here
the lantern holds with **14 candidate pairs**, not 33: the body differs
from the one the row traced (fewer touching face pairs; not traced which
faces, nor whether the cone–torus pair across a split circle is still in
it). The walk prints no departure refusal for the lantern.

**The walk as a whole**: 82 of 85 hold; the three that do not are the
bench assemblies (`bench`, `bench60`, `bench90`), `Crosses (1v1, 8v1)`
at their recorded contacts, as on main. Row 1's tour bodies all hold
here: `chute`, the three buds, `diefillet`, `heatsink5/7/9`, the lily's
leaves (`lily_leaf_a` 3,339 splits) and both Klein bodies
(`klein_loop` 46,414 splits).

**Cause.** No exit at `f64`. The walk asks at `f64` only, so the
program's other poses and `Interval` were **not** asked of the lantern
(the tour builds its bodies at `f64`; no harness here re-poses it).

