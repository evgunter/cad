//! Aggregated integration-test binary for `sweep`.
//!
//! Every `tests/*.rs` suite is included here VERBATIM via `#[path]`, so
//! this one binary stands in for one test target per suite.
//! The suite count is deliberately NOT restated in prose here:
//! `every_suite_file_is_aggregated` below checks this file against the
//! directory on every run, and a number written out beside it is a
//! second, unchecked copy of a set the compiler already knows.
//!
//! Each suite keeps its own `//!` docs and its inner attributes
//! (`#![cfg(feature = "probe")]` and friends work as module-level
//! attributes). What it does NOT keep is a `mod <helper>;` line of its
//! own: the shared helper trees are declared once, below, as modules of
//! THIS root, and a suite that wants one says `use crate::<helper>;`.
//! One declaration means one parse, one resolve, one type-check and one
//! codegen of that helper per binary instead of one per including suite.
//!
//! What that gives up: a suite file is no longer compilable as its own
//! crate root, because `crate::` now names this binary. Nothing in the
//! tree compiles them that way — `autotests = false` plus the guard below
//! make this file the only root — but it was true before and is not now.
//!
//! WHY ONE BINARY: on the CI runner (2 vCPU) the per-binary codegen+link
//! constant dominated the workspace build job — the suites are small, so
//! that constant was the bill. The figures are deliberately NOT restated
//! here: they were measured once, nothing in the repo re-takes them, and
//! the LINK/DEBUGINFO note in .github/workflows/ci.yml is the one place
//! that carries them with their date, their provenance run and the record
//! of what has since changed.
//!
//! ADDING A SUITE: drop the file in `tests/` AND add a `#[path]` line
//! below. `autotests = false` in Cargo.toml means a file that is not
//! listed here does not compile and does not run — `every_suite_file_is_
//! aggregated` below fails loudly if you forget.
//!
//! Test IDs gain a module prefix (`export::round_trip` rather than
//! `round_trip`, under binary `all` rather than binary `export`); the set
//! of tests is otherwise identical.

// The shared helper trees, declared ONCE for the whole binary. This file
// is the crate root, so a plain `mod` resolves against `tests/` —
// `tests/common/mod.rs`, `tests/mate2_common/mod.rs`, `tests/revolve_common/mod.rs` — and every consumer
// reaches that one instance through `use crate::<helper>;`.
//
// NO `#[path]` ON THESE, deliberately: a path attribute in this file is
// the aggregation guard's census of SUITE files
// (`every_suite_file_is_aggregated` counts them against the directory
// walk), and a helper module directory is not a suite. `mod` without the
// attribute is also what `test_utils::source::suite_files` assumes when
// it skips a directory carrying a `mod.rs`.
//
// There is no `#![allow(clippy::duplicate_mod)]` here because no file is
// loaded twice any more; if one ever is, the lint is meant to fire.
mod common;
mod euler_cube_support;
mod flat_parts;
mod mate2_common;
mod reversal_contract;
mod revolve_common;
mod seam_region_common;

#[path = "a_ball_and_a_ring_cross_a_leaned_post.rs"]
mod a_ball_and_a_ring_cross_a_leaned_post;
#[path = "a_ball_and_rod_boolean_reads_what_its_doors_keep.rs"]
mod a_ball_and_rod_boolean_reads_what_its_doors_keep;
#[path = "a_ball_beside_a_lemon_unites.rs"]
mod a_ball_beside_a_lemon_unites;
#[path = "a_ball_cut_by_planes_keeps_and_loses_its_own_holes.rs"]
mod a_ball_cut_by_planes_keeps_and_loses_its_own_holes;
#[path = "a_ball_cut_from_a_cone_beside_its_apex.rs"]
mod a_ball_cut_from_a_cone_beside_its_apex;
#[path = "a_ball_resting_at_a_point_builds_its_closed_forms.rs"]
mod a_ball_resting_at_a_point_builds_its_closed_forms;
#[path = "a_bands_edges_read_as_its_description_says.rs"]
mod a_bands_edges_read_as_its_description_says;
#[path = "a_bar_tangent_to_a_pipe_is_read_at_its_horns.rs"]
mod a_bar_tangent_to_a_pipe_is_read_at_its_horns;
#[path = "a_barrel_standing_on_a_slanted_plane.rs"]
mod a_barrel_standing_on_a_slanted_plane;
#[path = "a_blend_leaves_a_smooth_edge_as_it_is.rs"]
mod a_blend_leaves_a_smooth_edge_as_it_is;
#[path = "a_blend_names_a_line_contact_as_its_site.rs"]
mod a_blend_names_a_line_contact_as_its_site;
#[path = "a_blend_reads_the_wedge_through_the_one_fold.rs"]
mod a_blend_reads_the_wedge_through_the_one_fold;
#[path = "a_block_an_epsilon_off_an_oblique_cut.rs"]
mod a_block_an_epsilon_off_an_oblique_cut;
#[path = "a_block_whose_side_holds_part_of_a_lofts_rim.rs"]
mod a_block_whose_side_holds_part_of_a_lofts_rim;
#[path = "a_body_beside_its_corner_is_sound_with_the_corner_on_record.rs"]
mod a_body_beside_its_corner_is_sound_with_the_corner_on_record;
#[path = "a_body_cut_in_two_unites_again.rs"]
mod a_body_cut_in_two_unites_again;
#[path = "a_body_on_a_rods_cap_glues_as_its_rim_reads.rs"]
mod a_body_on_a_rods_cap_glues_as_its_rim_reads;
#[path = "a_bore_opening_into_a_valley_is_read_over_the_ruling_beside_the_sector.rs"]
mod a_bore_opening_into_a_valley_is_read_over_the_ruling_beside_the_sector;
#[path = "a_box_and_a_leaned_wall_combine_as_their_twins.rs"]
mod a_box_and_a_leaned_wall_combine_as_their_twins;
#[path = "a_boxed_filleted_rectangle_keeps_its_fillet_axes.rs"]
mod a_boxed_filleted_rectangle_keeps_its_fillet_axes;
#[path = "a_boxed_fillets_joints_are_read_by_the_census.rs"]
mod a_boxed_fillets_joints_are_read_by_the_census;
#[path = "a_boxed_loft_records_alike_at_every_scalar.rs"]
mod a_boxed_loft_records_alike_at_every_scalar;
#[path = "a_boxed_lofts_finish_reads_every_crease.rs"]
mod a_boxed_lofts_finish_reads_every_crease;
#[path = "a_boxed_pins_caps_are_signed.rs"]
mod a_boxed_pins_caps_are_signed;
#[path = "a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn.rs"]
mod a_brick_on_a_tangent_cylinder_holds_a_tie_and_a_horn;
#[path = "a_brick_through_what_a_cut_took_from_a_loft.rs"]
mod a_brick_through_what_a_cut_took_from_a_loft;
#[path = "a_carried_record_no_reading_covers.rs"]
mod a_carried_record_no_reading_covers;
#[path = "a_chord_on_a_spline_wall_reads_its_sections_proof.rs"]
mod a_chord_on_a_spline_wall_reads_its_sections_proof;
#[path = "a_circle_of_one_radius_elsewhere_is_no_rim.rs"]
mod a_circle_of_one_radius_elsewhere_is_no_rim;
#[path = "a_claim_on_a_volume_states_its_tolerance.rs"]
mod a_claim_on_a_volume_states_its_tolerance;
#[path = "a_closed_cut_leaves_each_ball_one_face.rs"]
mod a_closed_cut_leaves_each_ball_one_face;
#[path = "a_closed_rider_lying_in_a_face.rs"]
mod a_closed_rider_lying_in_a_face;
#[path = "a_closed_spline_wall_cut_across_its_seam.rs"]
mod a_closed_spline_wall_cut_across_its_seam;
#[path = "a_coaxial_kiss_along_a_circle.rs"]
mod a_coaxial_kiss_along_a_circle;
#[path = "a_cone_across_a_lofted_wall_is_joined_on_its_section_value.rs"]
mod a_cone_across_a_lofted_wall_is_joined_on_its_section_value;
#[path = "a_cone_cap_whose_rim_overruns_its_crossing_is_refused.rs"]
mod a_cone_cap_whose_rim_overruns_its_crossing_is_refused;
#[path = "a_cone_cavitys_cap_holds_across_its_hyperbola.rs"]
mod a_cone_cavitys_cap_holds_across_its_hyperbola;
#[path = "a_cone_on_a_torus_meridian_in_every_order.rs"]
mod a_cone_on_a_torus_meridian_in_every_order;
#[path = "a_cone_with_a_ball_or_a_cone_in_every_order.rs"]
mod a_cone_with_a_ball_or_a_cone_in_every_order;
#[path = "a_conical_ended_football_revolves.rs"]
mod a_conical_ended_football_revolves;
#[path = "a_contact_is_placed_by_every_point_it_holds.rs"]
mod a_contact_is_placed_by_every_point_it_holds;
#[path = "a_continuation_spends_its_budget_past_the_gates_rounds.rs"]
mod a_continuation_spends_its_budget_past_the_gates_rounds;
#[path = "a_corner_between_ellipse_arcs_is_held.rs"]
mod a_corner_between_ellipse_arcs_is_held;
#[path = "a_corner_cut_on_a_far_wall_reads_its_sections_width.rs"]
mod a_corner_cut_on_a_far_wall_reads_its_sections_width;
#[path = "a_corner_walls_slices_stay_simple.rs"]
mod a_corner_walls_slices_stay_simple;
#[path = "a_corner_where_an_arc_ends_past_the_turn_is_on_no_record.rs"]
mod a_corner_where_an_arc_ends_past_the_turn_is_on_no_record;
#[path = "a_covered_curve_touching_twice.rs"]
mod a_covered_curve_touching_twice;
#[path = "a_crossings_path_cut_in_is_made_only_where_its_closing_is_total.rs"]
mod a_crossings_path_cut_in_is_made_only_where_its_closing_is_total;
#[path = "a_curve_off_its_face_at_a_build_is_the_kernels.rs"]
mod a_curve_off_its_face_at_a_build_is_the_kernels;
#[path = "a_curved_keel_in_the_plane.rs"]
mod a_curved_keel_in_the_plane;
#[path = "a_curved_keel_on_the_floor_builds_its_slit_form.rs"]
mod a_curved_keel_on_the_floor_builds_its_slit_form;
#[path = "a_cut_along_a_coves_edge_is_read_across_the_cove.rs"]
mod a_cut_along_a_coves_edge_is_read_across_the_cove;
#[path = "a_cut_beside_a_lofts_seam_splits.rs"]
mod a_cut_beside_a_lofts_seam_splits;
#[path = "a_cut_by_a_curved_seat_refuses_its_material.rs"]
mod a_cut_by_a_curved_seat_refuses_its_material;
#[path = "a_cut_by_a_seated_tool_cuts_its_ball_in.rs"]
mod a_cut_by_a_seated_tool_cuts_its_ball_in;
#[path = "a_cut_ins_rows_name_the_inputs_edges.rs"]
mod a_cut_ins_rows_name_the_inputs_edges;
#[path = "a_cylinder_split_just_off_its_rim_vertex.rs"]
mod a_cylinder_split_just_off_its_rim_vertex;
#[path = "a_described_edge_leaves_no_stale_row.rs"]
mod a_described_edge_leaves_no_stale_row;
#[path = "a_donut_and_a_prism_unite_in_either_order.rs"]
mod a_donut_and_a_prism_unite_in_either_order;
#[path = "a_draft_reads_a_hole_on_its_face.rs"]
mod a_draft_reads_a_hole_on_its_face;
#[path = "a_drafted_edge_trimmed_past_its_touch.rs"]
mod a_drafted_edge_trimmed_past_its_touch;
#[path = "a_dual_body_copies_out_to_its_plain_build.rs"]
mod a_dual_body_copies_out_to_its_plain_build;
#[path = "a_face_across_a_wavy_corner.rs"]
mod a_face_across_a_wavy_corner;
#[path = "a_face_entered_for_its_side_measures_as_the_body_alone.rs"]
mod a_face_entered_for_its_side_measures_as_the_body_alone;
#[path = "a_face_is_one_region.rs"]
mod a_face_is_one_region;
#[path = "a_face_moved_off_its_edges_ends_as_their_incidence_read_at_rest.rs"]
mod a_face_moved_off_its_edges_ends_as_their_incidence_read_at_rest;
#[path = "a_face_off_the_tangent_ruling.rs"]
mod a_face_off_the_tangent_ruling;
#[path = "a_face_reads_its_chart_image.rs"]
mod a_face_reads_its_chart_image;
#[path = "a_face_the_lane_sides_is_assembled_once.rs"]
mod a_face_the_lane_sides_is_assembled_once;
#[path = "a_finish_reads_each_faces_region_once.rs"]
mod a_finish_reads_each_faces_region_once;
#[path = "a_finished_revolved_body_moved_rigidly_stays_finished.rs"]
mod a_finished_revolved_body_moved_rigidly_stays_finished;
#[path = "a_fitted_sections_cap_is_embedded.rs"]
mod a_fitted_sections_cap_is_embedded;
#[path = "a_fitted_trim_a_rounding_off_its_wall_keeps_its_area.rs"]
mod a_fitted_trim_a_rounding_off_its_wall_keeps_its_area;
#[path = "a_flank_touch_at_a_shared_corner.rs"]
mod a_flank_touch_at_a_shared_corner;
#[path = "a_flat_frustum_revolves.rs"]
mod a_flat_frustum_revolves;
#[path = "a_flat_on_a_round_rimmed_disc_moves.rs"]
mod a_flat_on_a_round_rimmed_disc_moves;
#[path = "a_flat_ring_stands_from_its_axis_by_its_bores_radius.rs"]
mod a_flat_ring_stands_from_its_axis_by_its_bores_radius;
#[path = "a_flat_wall_has_no_end_there.rs"]
mod a_flat_wall_has_no_end_there;
#[path = "a_flipped_shallow_dimple.rs"]
mod a_flipped_shallow_dimple;
#[path = "a_fold_that_is_cut_is_refused_at_rest.rs"]
mod a_fold_that_is_cut_is_refused_at_rest;
#[path = "a_form_names_the_zero_it_was_chosen_on.rs"]
mod a_form_names_the_zero_it_was_chosen_on;
#[path = "a_groove_at_a_shafts_root_continues_its_wall.rs"]
mod a_groove_at_a_shafts_root_continues_its_wall;
#[path = "a_grown_bands_reach.rs"]
mod a_grown_bands_reach;
#[path = "a_grown_fillet_beside_another_piece.rs"]
mod a_grown_fillet_beside_another_piece;
#[path = "a_held_locus_compares_every_number.rs"]
mod a_held_locus_compares_every_number;
#[path = "a_held_section_at_sym_is_the_one_derived_again.rs"]
mod a_held_section_at_sym_is_the_one_derived_again;
#[path = "a_hole_square_to_a_balls_poles_builds.rs"]
mod a_hole_square_to_a_balls_poles_builds;
#[path = "a_join_builds_one_body_in_every_order.rs"]
mod a_join_builds_one_body_in_every_order;
#[path = "a_joint_typed_a_hair_off_tangent_builds.rs"]
mod a_joint_typed_a_hair_off_tangent_builds;
#[path = "a_keel_on_a_bores_ruling.rs"]
mod a_keel_on_a_bores_ruling;
#[path = "a_keel_ring_in_an_elliptic_section.rs"]
mod a_keel_ring_in_an_elliptic_section;
#[path = "a_keel_tree_in_the_plane.rs"]
mod a_keel_tree_in_the_plane;
#[path = "a_kept_edge_is_laid_along_its_dropped_face.rs"]
mod a_kept_edge_is_laid_along_its_dropped_face;
#[path = "a_lean_along_a_short_bore_leaves_no_wall_on_the_plane.rs"]
mod a_lean_along_a_short_bore_leaves_no_wall_on_the_plane;
#[path = "a_leaning_arcs_wall_across_the_choice_of_form.rs"]
mod a_leaning_arcs_wall_across_the_choice_of_form;
#[path = "a_line_contact_band_is_minted_whatever_its_seams.rs"]
mod a_line_contact_band_is_minted_whatever_its_seams;
#[path = "a_line_contact_between_pieces_of_unequal_length_builds.rs"]
mod a_line_contact_between_pieces_of_unequal_length_builds;
#[path = "a_line_contact_carves_alike_whatever_its_seams.rs"]
mod a_line_contact_carves_alike_whatever_its_seams;
#[path = "a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs"]
mod a_line_contact_fuses_its_caps_whatever_rings_they_hold;
#[path = "a_line_edges_carrier_ends_at_its_vertices.rs"]
mod a_line_edges_carrier_ends_at_its_vertices;
#[path = "a_loft_computes_its_walls_in_t.rs"]
mod a_loft_computes_its_walls_in_t;
#[path = "a_loft_set_a_small_gap_off_another_unites_with_it.rs"]
mod a_loft_set_a_small_gap_off_another_unites_with_it;
#[path = "a_loft_wall_runs_from_a_side_to_a_corner.rs"]
mod a_loft_wall_runs_from_a_side_to_a_corner;
#[path = "a_lofted_cylinder_less_a_ball_holds_its_volume.rs"]
mod a_lofted_cylinder_less_a_ball_holds_its_volume;
#[path = "a_lofted_lens_blade_certifies_its_sign.rs"]
mod a_lofted_lens_blade_certifies_its_sign;
#[path = "a_lofts_arc_junction_is_one_row_of_both_walls.rs"]
mod a_lofts_arc_junction_is_one_row_of_both_walls;
#[path = "a_lofts_chart_ends_read_as_placed.rs"]
mod a_lofts_chart_ends_read_as_placed;
#[path = "a_lofts_finish_is_logged_alike_at_every_scalar.rs"]
mod a_lofts_finish_is_logged_alike_at_every_scalar;
#[path = "a_lofts_match_decides_its_walls.rs"]
mod a_lofts_match_decides_its_walls;
#[path = "a_lofts_turns_against_its_slices.rs"]
mod a_lofts_turns_against_its_slices;
#[path = "a_lofts_wall_clipped_or_cut_twice_has_a_volume.rs"]
mod a_lofts_wall_clipped_or_cut_twice_has_a_volume;
#[path = "a_lofts_wall_that_comes_back_on_itself.rs"]
mod a_lofts_wall_that_comes_back_on_itself;
#[path = "a_lofts_wall_that_comes_to_a_point.rs"]
mod a_lofts_wall_that_comes_to_a_point;
#[path = "a_long_bound_beside_a_short_arm.rs"]
mod a_long_bound_beside_a_short_arm;
#[path = "a_long_cylinder_grazed_about_its_seam.rs"]
mod a_long_cylinder_grazed_about_its_seam;
#[path = "a_long_edge_over_two_bars_end_to_end_is_classed_as_over_flush_ones.rs"]
mod a_long_edge_over_two_bars_end_to_end_is_classed_as_over_flush_ones;
#[path = "a_long_edge_over_two_tied_walls_is_classed_as_over_flush_ones.rs"]
mod a_long_edge_over_two_tied_walls_is_classed_as_over_flush_ones;
#[path = "a_loop_past_an_open_wedge_is_out_at_a_dual.rs"]
mod a_loop_past_an_open_wedge_is_out_at_a_dual;
#[path = "a_lune_on_a_cap_reads_at_its_width.rs"]
mod a_lune_on_a_cap_reads_at_its_width;
#[path = "a_matched_wall_follows_its_sections.rs"]
mod a_matched_wall_follows_its_sections;
#[path = "a_minted_vertex_on_a_curved_face.rs"]
mod a_minted_vertex_on_a_curved_face;
#[path = "a_mirrored_loft_placement_is_no_sketch_plane.rs"]
mod a_mirrored_loft_placement_is_no_sketch_plane;
#[path = "a_motion_changes_no_parameter.rs"]
mod a_motion_changes_no_parameter;
#[path = "a_move_through_a_neighbour_inverts_the_body.rs"]
mod a_move_through_a_neighbour_inverts_the_body;
#[path = "a_moved_cap_beside_a_tapered_wall_is_the_walls_iso.rs"]
mod a_moved_cap_beside_a_tapered_wall_is_the_walls_iso;
#[path = "a_moved_cones_tip_stays_out_of_its_face.rs"]
mod a_moved_cones_tip_stays_out_of_its_face;
#[path = "a_moved_cylinders_axis_is_decided_along_its_caps_normal.rs"]
mod a_moved_cylinders_axis_is_decided_along_its_caps_normal;
#[path = "a_one_band_face_covers_its_face.rs"]
mod a_one_band_face_covers_its_face;
#[path = "a_part_turn_of_a_spindle_capped_frustum_finishes_at_home.rs"]
mod a_part_turn_of_a_spindle_capped_frustum_finishes_at_home;
#[path = "a_parted_edge_keeps_its_tangent.rs"]
mod a_parted_edge_keeps_its_tangent;
#[path = "a_pierce_held_in_a_curved_face.rs"]
mod a_pierce_held_in_a_curved_face;
#[path = "a_pin_through_a_countersink_reads_both_nappes.rs"]
mod a_pin_through_a_countersink_reads_both_nappes;
#[path = "a_pins_gate_decides_over_a_box.rs"]
mod a_pins_gate_decides_over_a_box;
#[path = "a_pits_apex_in_the_cut.rs"]
mod a_pits_apex_in_the_cut;
#[path = "a_plane_across_a_one_face_wall.rs"]
mod a_plane_across_a_one_face_wall;
#[path = "a_plane_across_a_spline_wall_is_read_along_their_edge.rs"]
mod a_plane_across_a_spline_wall_is_read_along_their_edge;
#[path = "a_plane_along_an_elliptic_cut.rs"]
mod a_plane_along_an_elliptic_cut;
#[path = "a_plane_grazing_a_short_ruling_at_an_apex_reads_the_ruling.rs"]
mod a_plane_grazing_a_short_ruling_at_an_apex_reads_the_ruling;
#[path = "a_plane_holding_a_conic_tangent_at_a_vertex.rs"]
mod a_plane_holding_a_conic_tangent_at_a_vertex;
#[path = "a_plane_moved_on_a_cone_takes_its_conic.rs"]
mod a_plane_moved_on_a_cone_takes_its_conic;
#[path = "a_plane_moved_to_a_cone_apex.rs"]
mod a_plane_moved_to_a_cone_apex;
#[path = "a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size.rs"]
mod a_plane_nearly_through_a_torus_axis_cuts_it_at_any_face_size;
#[path = "a_plane_off_a_long_bores_far_end_leaves_no_edge.rs"]
mod a_plane_off_a_long_bores_far_end_leaves_no_edge;
#[path = "a_plane_splits_a_leaned_wall.rs"]
mod a_plane_splits_a_leaned_wall;
#[path = "a_plane_splits_a_loft.rs"]
mod a_plane_splits_a_loft;
#[path = "a_plane_through_a_cones_apex.rs"]
mod a_plane_through_a_cones_apex;
#[path = "a_plane_through_a_lofts_edges_halves_it.rs"]
mod a_plane_through_a_lofts_edges_halves_it;
#[path = "a_plane_through_a_pole_cuts_a_cap.rs"]
mod a_plane_through_a_pole_cuts_a_cap;
#[path = "a_pocket_in_a_closed_spline_wall.rs"]
mod a_pocket_in_a_closed_spline_wall;
#[path = "a_pocket_in_a_cone_is_filled_again.rs"]
mod a_pocket_in_a_cone_is_filled_again;
#[path = "a_point_at_a_cut_cones_apex_is_placed.rs"]
mod a_point_at_a_cut_cones_apex_is_placed;
#[path = "a_point_on_a_lofts_axis_is_inside_it.rs"]
mod a_point_on_a_lofts_axis_is_inside_it;
#[path = "a_point_past_a_spline_solids_reach.rs"]
mod a_point_past_a_spline_solids_reach;
#[path = "a_points_side_reads_what_is_near.rs"]
mod a_points_side_reads_what_is_near;
#[path = "a_pole_and_an_apex_join_nothing.rs"]
mod a_pole_and_an_apex_join_nothing;
#[path = "a_prism_touching_a_block_records_over_a_box_as_its_members_do.rs"]
mod a_prism_touching_a_block_records_over_a_box_as_its_members_do;
#[path = "a_profile_of_lines_extrudes_along_any_lean.rs"]
mod a_profile_of_lines_extrudes_along_any_lean;
#[path = "a_profile_of_several_regions_sweeps_one_body.rs"]
mod a_profile_of_several_regions_sweeps_one_body;
#[path = "a_profile_swept_along_a_chain_is_one_body.rs"]
mod a_profile_swept_along_a_chain_is_one_body;
#[path = "a_profile_touching_its_axis_twice_revolves.rs"]
mod a_profile_touching_its_axis_twice_revolves;
#[path = "a_pyramid_apex_touching_a_spline_wall.rs"]
mod a_pyramid_apex_touching_a_spline_wall;
#[path = "a_quarter_turned_loft_builds.rs"]
mod a_quarter_turned_loft_builds;
#[path = "a_questions_refinement_is_the_same_on_a_large_body.rs"]
mod a_questions_refinement_is_the_same_on_a_large_body;
#[path = "a_ray_beside_a_shallow_spiric_edge_is_read_by_the_span_walk.rs"]
mod a_ray_beside_a_shallow_spiric_edge_is_read_by_the_span_walk;
#[path = "a_ray_meets_a_curved_edge_once_for_both_faces.rs"]
mod a_ray_meets_a_curved_edge_once_for_both_faces;
#[path = "a_ray_past_an_arc_leaves_no_belly_open.rs"]
mod a_ray_past_an_arc_leaves_no_belly_open;
#[path = "a_reach_holds_every_point_its_blend_changes.rs"]
mod a_reach_holds_every_point_its_blend_changes;
#[path = "a_recorded_edge_in_a_face_is_read_for_sides.rs"]
mod a_recorded_edge_in_a_face_is_read_for_sides;
#[path = "a_recorded_line_in_a_face_is_confirmed_with_its_sides.rs"]
mod a_recorded_line_in_a_face_is_confirmed_with_its_sides;
#[path = "a_recorded_point_touch_is_read_for_sides.rs"]
mod a_recorded_point_touch_is_read_for_sides;
#[path = "a_reflex_corner_on_a_cells_side.rs"]
mod a_reflex_corner_on_a_cells_side;
#[path = "a_reversed_bodys_stated_images_are_its_own.rs"]
mod a_reversed_bodys_stated_images_are_its_own;
#[path = "a_revolve_takes_a_profile_on_either_side_of_its_axis.rs"]
mod a_revolve_takes_a_profile_on_either_side_of_its_axis;
#[path = "a_revolved_torus_holds_the_ring_its_wall_decided.rs"]
mod a_revolved_torus_holds_the_ring_its_wall_decided;
#[path = "a_revolves_wall_names_the_zero_it_was_read_on.rs"]
mod a_revolves_wall_names_the_zero_it_was_read_on;
#[path = "a_rigid_turn_keeps_a_slivers_volume.rs"]
mod a_rigid_turn_keeps_a_slivers_volume;
#[path = "a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs"]
mod a_rim_arc_on_a_cylinder_beside_a_spline_wall;
#[path = "a_rim_covering_part_of_its_row_re_mints_the_rows_arc.rs"]
mod a_rim_covering_part_of_its_row_re_mints_the_rows_arc;
#[path = "a_rim_cut_in_two_on_a_turned_sphere.rs"]
mod a_rim_cut_in_two_on_a_turned_sphere;
#[path = "a_rim_in_a_face_beside_a_resting_ridge.rs"]
mod a_rim_in_a_face_beside_a_resting_ridge;
#[path = "a_rim_notch_in_a_lofted_wall_holds_its_volume.rs"]
mod a_rim_notch_in_a_lofted_wall_holds_its_volume;
#[path = "a_ring_beside_a_cone_over_a_wide_box_ends_at_its_windows_middle.rs"]
mod a_ring_beside_a_cone_over_a_wide_box_ends_at_its_windows_middle;
#[path = "a_ring_on_a_cone_face.rs"]
mod a_ring_on_a_cone_face;
#[path = "a_ring_on_a_sphere_face.rs"]
mod a_ring_on_a_sphere_face;
#[path = "a_rod_crossing_a_cones_side_at_a_tangency.rs"]
mod a_rod_crossing_a_cones_side_at_a_tangency;
#[path = "a_rod_down_the_donuts_tube_answers_its_chord_integral.rs"]
mod a_rod_down_the_donuts_tube_answers_its_chord_integral;
#[path = "a_rod_unions_with_what_ends_on_its_rim.rs"]
mod a_rod_unions_with_what_ends_on_its_rim;
#[path = "a_round_drill_crosses_a_leaned_post.rs"]
mod a_round_drill_crosses_a_leaned_post;
#[path = "a_round_edge_clear_of_a_leaned_wall_combines.rs"]
mod a_round_edge_clear_of_a_leaned_wall_combines;
#[path = "a_round_ellipse_sweeps_as_a_circle.rs"]
mod a_round_ellipse_sweeps_as_a_circle;
#[path = "a_round_trough_over_a_void_keeps_its_crossing.rs"]
mod a_round_trough_over_a_void_keeps_its_crossing;
#[path = "a_round_wall_clear_of_a_leaned_one_combines.rs"]
mod a_round_wall_clear_of_a_leaned_one_combines;
#[path = "a_ruled_edge_in_another_solids_face.rs"]
mod a_ruled_edge_in_another_solids_face;
#[path = "a_ruling_lying_on_a_wall.rs"]
mod a_ruling_lying_on_a_wall;
#[path = "a_ruling_through_a_box_corner_edge.rs"]
mod a_ruling_through_a_box_corner_edge;
#[path = "a_ruling_with_no_edge_along_it_is_read_over_its_own_length.rs"]
mod a_ruling_with_no_edge_along_it_is_read_over_its_own_length;
#[path = "a_seam_region_carrying_both_poles.rs"]
mod a_seam_region_carrying_both_poles;
#[path = "a_seam_region_covering_the_sphere_twice.rs"]
mod a_seam_region_covering_the_sphere_twice;
#[path = "a_section_a_few_eps_wide_is_cut.rs"]
mod a_section_a_few_eps_wide_is_cut;
#[path = "a_section_of_few_spans_measures_as_finely.rs"]
mod a_section_of_few_spans_measures_as_finely;
#[path = "a_shallow_dome_holds_at_its_circle.rs"]
mod a_shallow_dome_holds_at_its_circle;
#[path = "a_shallow_pits_ruling_too_short_to_place_a_point_is_unread.rs"]
mod a_shallow_pits_ruling_too_short_to_place_a_point_is_unread;
#[path = "a_sheath_grafted_on_its_blade.rs"]
mod a_sheath_grafted_on_its_blade;
#[path = "a_sheet_face_reads_its_apex_copy_off_its_stored_lift.rs"]
mod a_sheet_face_reads_its_apex_copy_off_its_stored_lift;
#[path = "a_short_rod_touching_another_along_a_ruling.rs"]
mod a_short_rod_touching_another_along_a_ruling;
#[path = "a_short_shallow_strut_between_wide_walls_is_a_corner.rs"]
mod a_short_shallow_strut_between_wide_walls_is_a_corner;
#[path = "a_slender_cone_halved_through_its_axis.rs"]
mod a_slender_cone_halved_through_its_axis;
#[path = "a_slit_tip_on_a_curved_face_reads_its_full_turn.rs"]
mod a_slit_tip_on_a_curved_face_reads_its_full_turn;
#[path = "a_sliver_is_halved_across_before_its_length.rs"]
mod a_sliver_is_halved_across_before_its_length;
#[path = "a_slots_air_is_no_wall.rs"]
mod a_slots_air_is_no_wall;
#[path = "a_sphere_moved_across_a_sphere_and_its_bore.rs"]
mod a_sphere_moved_across_a_sphere_and_its_bore;
#[path = "a_sphere_or_spindle_cover_holds_its_face.rs"]
mod a_sphere_or_spindle_cover_holds_its_face;
#[path = "a_spheroid_face_is_read_at_rest_as_its_spheres.rs"]
mod a_spheroid_face_is_read_at_rest_as_its_spheres;
#[path = "a_spheroid_face_whose_hole_leaves_it_is_refused.rs"]
mod a_spheroid_face_whose_hole_leaves_it_is_refused;
#[path = "a_spheroid_is_cut_aslant_by_a_plane_face.rs"]
mod a_spheroid_is_cut_aslant_by_a_plane_face;
#[path = "a_spheroid_is_cut_by_a_plane_face.rs"]
mod a_spheroid_is_cut_by_a_plane_face;
#[path = "a_spheroids_body_measures_its_closed_form.rs"]
mod a_spheroids_body_measures_its_closed_form;
#[path = "a_spiric_cut_far_off_and_turned_reads_as_at_home.rs"]
mod a_spiric_cut_far_off_and_turned_reads_as_at_home;
#[path = "a_spline_edge_lying_in_a_face.rs"]
mod a_spline_edge_lying_in_a_face;
#[path = "a_spline_seam_on_a_round_wall_is_cut.rs"]
mod a_spline_seam_on_a_round_wall_is_cut;
#[path = "a_split_and_reminted_loft_holds_its_volume.rs"]
mod a_split_and_reminted_loft_holds_its_volume;
#[path = "a_split_corner_off_a_merged_faces_plane.rs"]
mod a_split_corner_off_a_merged_faces_plane;
#[path = "a_split_edge_joins_back_on_its_carrier.rs"]
mod a_split_edge_joins_back_on_its_carrier;
#[path = "a_split_operand_does_not_finish.rs"]
mod a_split_operand_does_not_finish;
#[path = "a_split_reads_which_piece_of_a_ring_holds_the_outer_loop.rs"]
mod a_split_reads_which_piece_of_a_ring_holds_the_outer_loop;
#[path = "a_split_through_a_wrap_edges_vertex.rs"]
mod a_split_through_a_wrap_edges_vertex;
#[path = "a_square_cornered_loft_is_read_at_its_corners.rs"]
mod a_square_cornered_loft_is_read_at_its_corners;
#[path = "a_swaying_loft_corner_meters.rs"]
mod a_swaying_loft_corner_meters;
#[path = "a_sweep_keeps_the_frame_it_is_handed.rs"]
mod a_sweep_keeps_the_frame_it_is_handed;
#[path = "a_swept_arcs_walls_hold_one_column_of_weights.rs"]
mod a_swept_arcs_walls_hold_one_column_of_weights;
#[path = "a_swept_cusp_is_legal_at_rest.rs"]
mod a_swept_cusp_is_legal_at_rest;
#[path = "a_tangent_arc_at_other_boolean_vertices.rs"]
mod a_tangent_arc_at_other_boolean_vertices;
#[path = "a_tangent_joint_on_near_concentric_carriers.rs"]
mod a_tangent_joint_on_near_concentric_carriers;
#[path = "a_thin_cap_keeps_its_digits.rs"]
mod a_thin_cap_keeps_its_digits;
#[path = "a_thin_curved_wedge_meets_what_stands_in_its_band.rs"]
mod a_thin_curved_wedge_meets_what_stands_in_its_band;
#[path = "a_thin_plate_off_a_lofted_wall_settles_its_questions.rs"]
mod a_thin_plate_off_a_lofted_wall_settles_its_questions;
#[path = "a_thin_plug_in_a_pipes_wall_is_read.rs"]
mod a_thin_plug_in_a_pipes_wall_is_read;
#[path = "a_tied_vertex_is_kept_as_a_fact.rs"]
mod a_tied_vertex_is_kept_as_a_fact;
#[path = "a_torus_class_is_read_over_both_tori.rs"]
mod a_torus_class_is_read_over_both_tori;
#[path = "a_torus_cut_in_two_unites_again.rs"]
mod a_torus_cut_in_two_unites_again;
#[path = "a_torus_is_claimed_once.rs"]
mod a_torus_is_claimed_once;
#[path = "a_torus_wall_corner_against_its_cutting_plane.rs"]
mod a_torus_wall_corner_against_its_cutting_plane;
#[path = "a_torus_walls_boxes_move_with_the_model.rs"]
mod a_torus_walls_boxes_move_with_the_model;
#[path = "a_touch_beside_its_face_record_is_confirmed_on_the_line.rs"]
mod a_touch_beside_its_face_record_is_confirmed_on_the_line;
#[path = "a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs"]
mod a_touch_on_a_glued_tangent_line_reads_the_glues_decision;
#[path = "a_touch_on_record_clears_no_more_of_its_wall.rs"]
mod a_touch_on_record_clears_no_more_of_its_wall;
#[path = "a_touching_pair_is_asked_no_gap_over_a_box.rs"]
mod a_touching_pair_is_asked_no_gap_over_a_box;
#[path = "a_tube_ending_on_a_ball.rs"]
mod a_tube_ending_on_a_ball;
#[path = "a_turned_drafted_revolve_keeps_its_volume.rs"]
mod a_turned_drafted_revolve_keeps_its_volume;
#[path = "a_turned_prism_with_a_flat_bulge_keeps_its_volume.rs"]
mod a_turned_prism_with_a_flat_bulge_keeps_its_volume;
#[path = "a_turned_revolve_with_a_flat_bulge_keeps_its_volume.rs"]
mod a_turned_revolve_with_a_flat_bulge_keeps_its_volume;
#[path = "a_turned_spindle_body_stays_finished.rs"]
mod a_turned_spindle_body_stays_finished;
#[path = "a_validated_arcs_turn_is_its_sweeps_sign.rs"]
mod a_validated_arcs_turn_is_its_sweeps_sign;
#[path = "a_vertex_beside_a_lofted_wall_joins.rs"]
mod a_vertex_beside_a_lofted_wall_joins;
#[path = "a_vertex_on_a_grazing_plane.rs"]
mod a_vertex_on_a_grazing_plane;
#[path = "a_vertex_piercing_a_lens_wall.rs"]
mod a_vertex_piercing_a_lens_wall;
#[path = "a_wall_against_itself_at_its_collapsed_side.rs"]
mod a_wall_against_itself_at_its_collapsed_side;
#[path = "a_wall_beside_a_pinched_cap.rs"]
mod a_wall_beside_a_pinched_cap;
#[path = "a_wall_cut_clear_of_its_collapsed_side.rs"]
mod a_wall_cut_clear_of_its_collapsed_side;
#[path = "a_wall_drilled_through_its_seam.rs"]
mod a_wall_drilled_through_its_seam;
#[path = "a_wall_ending_in_a_point_has_no_ruling_to_leave.rs"]
mod a_wall_ending_in_a_point_has_no_ruling_to_leave;
#[path = "a_wall_ending_in_band_past_the_vertex_is_known_there.rs"]
mod a_wall_ending_in_band_past_the_vertex_is_known_there;
#[path = "a_wall_in_two_stretches_is_cut_as_one.rs"]
mod a_wall_in_two_stretches_is_cut_as_one;
#[path = "a_wall_over_wide_weights_is_read.rs"]
mod a_wall_over_wide_weights_is_read;
#[path = "a_wall_row_read_in_band_takes_the_lane_a_miss_takes.rs"]
mod a_wall_row_read_in_band_takes_the_lane_a_miss_takes;
#[path = "a_wall_seam_takes_the_column_it_lies_on.rs"]
mod a_wall_seam_takes_the_column_it_lies_on;
#[path = "a_wall_stands_on_a_plane_by_its_least_points.rs"]
mod a_wall_stands_on_a_plane_by_its_least_points;
#[path = "a_wall_that_two_solids_of_a_tool_made_is_not_told_apart.rs"]
mod a_wall_that_two_solids_of_a_tool_made_is_not_told_apart;
#[path = "a_wall_tilted_in_band_off_a_rods_axis.rs"]
mod a_wall_tilted_in_band_off_a_rods_axis;
#[path = "a_wall_with_a_short_and_a_long_ruling.rs"]
mod a_wall_with_a_short_and_a_long_ruling;
#[path = "a_wrap_tip_reads_its_full_turn_in_the_boolean.rs"]
mod a_wrap_tip_reads_its_full_turn_in_the_boolean;
#[path = "a_wrap_tip_sits_on_its_faces_chart_singularity.rs"]
mod a_wrap_tip_sits_on_its_faces_chart_singularity;
#[path = "a_wrapped_loft_is_the_hull_of_its_sections.rs"]
mod a_wrapped_loft_is_the_hull_of_its_sections;
#[path = "an_annular_tube_through_a_plate.rs"]
mod an_annular_tube_through_a_plate;
#[path = "an_apex_lying_in_a_partners_face.rs"]
mod an_apex_lying_in_a_partners_face;
#[path = "an_approximated_face_is_embedded_as_its_fit.rs"]
mod an_approximated_face_is_embedded_as_its_fit;
#[path = "an_approximating_faces_certificate_is_read_by_its_support.rs"]
mod an_approximating_faces_certificate_is_read_by_its_support;
#[path = "an_arc_extrudes_along_any_lean.rs"]
mod an_arc_extrudes_along_any_lean;
#[path = "an_arc_loft_seams_its_rational_wall_at_every_spacing.rs"]
mod an_arc_loft_seams_its_rational_wall_at_every_spacing;
#[path = "an_arc_off_a_plane_or_cylinder_face_ends_as_its_incidence_read.rs"]
mod an_arc_off_a_plane_or_cylinder_face_ends_as_its_incidence_read;
#[path = "an_arc_rim_picks_the_row_it_lies_on.rs"]
mod an_arc_rim_picks_the_row_it_lies_on;
#[path = "an_arc_tangent_at_a_boolean_vertex.rs"]
mod an_arc_tangent_at_a_boolean_vertex;
#[path = "an_arcs_sweep_structure_is_certified_for_every_member.rs"]
mod an_arcs_sweep_structure_is_certified_for_every_member;
#[path = "an_edge_holds_how_its_faces_meet.rs"]
mod an_edge_holds_how_its_faces_meet;
#[path = "an_edge_into_a_corner_is_kept_as_a_fact.rs"]
mod an_edge_into_a_corner_is_kept_as_a_fact;
#[path = "an_edge_join_over_a_box_joins_by_what_its_witness_joins_by.rs"]
mod an_edge_join_over_a_box_joins_by_what_its_witness_joins_by;
#[path = "an_edge_on_a_ruling_lying_in_its_own_face.rs"]
mod an_edge_on_a_ruling_lying_in_its_own_face;
#[path = "an_edge_running_past_a_face_reads_its_crossings.rs"]
mod an_edge_running_past_a_face_reads_its_crossings;
#[path = "an_edge_two_charts_share_is_stored_as_their_row.rs"]
mod an_edge_two_charts_share_is_stored_as_their_row;
#[path = "an_edges_image_on_a_spline_wall_is_made_once.rs"]
mod an_edges_image_on_a_spline_wall_is_made_once;
#[path = "an_edges_record_follows_a_parted_face.rs"]
mod an_edges_record_follows_a_parted_face;
#[path = "an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid.rs"]
mod an_ellipse_arc_centred_on_its_axis_revolves_to_a_spheroid;
#[path = "an_ellipse_arc_refuses_every_sweep_as_unbuilt.rs"]
mod an_ellipse_arc_refuses_every_sweep_as_unbuilt;
#[path = "an_inside_out_thin_tube_operand.rs"]
mod an_inside_out_thin_tube_operand;
#[path = "an_interior_loop_on_a_one_band_ball_is_cut_in_and_its_cut_closed.rs"]
mod an_interior_loop_on_a_one_band_ball_is_cut_in_and_its_cut_closed;
#[path = "an_island_of_a_closed_sheet_merges_back.rs"]
mod an_island_of_a_closed_sheet_merges_back;
#[path = "an_operations_searches_start_at_the_boxes.rs"]
mod an_operations_searches_start_at_the_boxes;
#[path = "at_rest_pcurve_faces.rs"]
mod at_rest_pcurve_faces;
#[path = "axial_meeting_line.rs"]
mod axial_meeting_line;
#[path = "band_apart_partners_on_a_steep_ellipse.rs"]
mod band_apart_partners_on_a_steep_ellipse;
#[path = "band_bolt_holes.rs"]
mod band_bolt_holes;
#[path = "band_chamfer_frustum.rs"]
mod band_chamfer_frustum;
#[path = "band_closed_mixed_chain.rs"]
mod band_closed_mixed_chain;
#[path = "band_closed_mixed_chain_shapes.rs"]
mod band_closed_mixed_chain_shapes;
#[path = "band_feet_and_mouths.rs"]
mod band_feet_and_mouths;
#[path = "band_mixed_corner.rs"]
mod band_mixed_corner;
#[path = "band_mixed_corner_odd_plus_one.rs"]
mod band_mixed_corner_odd_plus_one;
#[path = "band_mixed_corner_reach.rs"]
mod band_mixed_corner_reach;
#[path = "band_mixed_rim_shared_supports.rs"]
mod band_mixed_rim_shared_supports;
#[path = "band_round_patch.rs"]
mod band_round_patch;
#[path = "band_round_turn.rs"]
mod band_round_turn;
#[path = "band_slots.rs"]
mod band_slots;
#[path = "band_subdivided_side_walls.rs"]
mod band_subdivided_side_walls;
#[path = "bisector_lane_stubs.rs"]
mod bisector_lane_stubs;
#[path = "bisector_nodes.rs"]
mod bisector_nodes;
#[path = "blend_arms_centre_placement.rs"]
mod blend_arms_centre_placement;
#[path = "bool1_fix_pass.rs"]
mod bool1_fix_pass;
#[path = "bool1_r1_probes.rs"]
mod bool1_r1_probes;
#[path = "bool2_cone_doors.rs"]
mod bool2_cone_doors;
#[path = "bool2_cone_doors_interval.rs"]
mod bool2_cone_doors_interval;
#[path = "bool2_r1_probes.rs"]
mod bool2_r1_probes;
#[path = "bool2_r2_probes.rs"]
mod bool2_r2_probes;
#[path = "bool3_r1_probes.rs"]
mod bool3_r1_probes;
#[path = "bool3_torus_doors.rs"]
mod bool3_torus_doors;
#[path = "bool3_torus_doors_interval.rs"]
mod bool3_torus_doors_interval;
#[path = "bool5r2_wedge_reach.rs"]
mod bool5r2_wedge_reach;
#[path = "bool6_per_slab_stacking.rs"]
mod bool6_per_slab_stacking;
#[path = "bool6_r2_probes.rs"]
mod bool6_r2_probes;
#[path = "bool6r1_probes.rs"]
mod bool6r1_probes;
#[path = "bool6r1_probes_interval.rs"]
mod bool6r1_probes_interval;
#[path = "boolean_tangent_rim_review.rs"]
mod boolean_tangent_rim_review;
#[path = "carved_sphere_operand.rs"]
mod carved_sphere_operand;
#[path = "cell_region_bodies.rs"]
mod cell_region_bodies;
#[path = "clearance_reads_an_iso_bounded_wall.rs"]
mod clearance_reads_an_iso_bounded_wall;
#[path = "coaxial_blends.rs"]
mod coaxial_blends;
#[path = "coaxial_cylinders_end_to_end_off_axis.rs"]
mod coaxial_cylinders_end_to_end_off_axis;
#[path = "cone_join_lane.rs"]
mod cone_join_lane;
#[path = "cone_operand_rows.rs"]
mod cone_operand_rows;
#[path = "continuation_pose.rs"]
mod continuation_pose;
#[path = "crossing_equal_rods.rs"]
mod crossing_equal_rods;
#[path = "curved_copy_against_itself.rs"]
mod curved_copy_against_itself;
#[path = "curved_copy_review_probes.rs"]
mod curved_copy_review_probes;
#[path = "curved_edge_corpus.rs"]
mod curved_edge_corpus;
#[path = "curved_edge_ray_probes.rs"]
mod curved_edge_ray_probes;
#[path = "curved_trims_build_at_their_volumes.rs"]
mod curved_trims_build_at_their_volumes;
#[path = "cylinder_sphere_frame.rs"]
mod cylinder_sphere_frame;
#[path = "degree1_loft_slabs.rs"]
mod degree1_loft_slabs;
#[path = "edges_that_run_together_keep_their_sheets_apart.rs"]
mod edges_that_run_together_keep_their_sheets_apart;
#[path = "faces_have_a_least_draft.rs"]
mod faces_have_a_least_draft;
#[path = "finishing_a_finished_body_again.rs"]
mod finishing_a_finished_body_again;
#[path = "four_crossings_on_one_section_circle.rs"]
mod four_crossings_on_one_section_circle;
#[path = "general_circle_octant_dual.rs"]
mod general_circle_octant_dual;
#[path = "join_door_is_whole.rs"]
mod join_door_is_whole;
#[path = "lane1_r2_probes.rs"]
mod lane1_r2_probes;
#[path = "line_contact_support.rs"]
mod line_contact_support;
#[path = "long_edges_drawn_over_two_tied_solids.rs"]
mod long_edges_drawn_over_two_tied_solids;
#[path = "offb_r1_loft_probes.rs"]
mod offb_r1_loft_probes;
#[path = "offc_r1_probes.rs"]
mod offc_r1_probes;
#[path = "offd2_r1_probes.rs"]
mod offd2_r1_probes;
#[path = "offd_r1_probes.rs"]
mod offd_r1_probes;
#[path = "offset_axial_door_reads_charts_not_material.rs"]
mod offset_axial_door_reads_charts_not_material;
#[path = "offset_doors_end_with_the_join.rs"]
mod offset_doors_end_with_the_join;
#[path = "offset_restates_a_neighbour_chart_rim.rs"]
mod offset_restates_a_neighbour_chart_rim;
#[path = "one_door_for_coincident_sections.rs"]
mod one_door_for_coincident_sections;
#[path = "one_region_on_a_spline_sheet.rs"]
mod one_region_on_a_spline_sheet;
#[path = "one_region_rows.rs"]
mod one_region_rows;
#[path = "one_segment_loop.rs"]
mod one_segment_loop;
#[path = "onpair_rim_pcurves.rs"]
mod onpair_rim_pcurves;
#[path = "operand_gate_pose.rs"]
mod operand_gate_pose;
#[path = "operand_gate_support_plates.rs"]
mod operand_gate_support_plates;
#[path = "p1b_r1_probes.rs"]
mod p1b_r1_probes;
#[path = "parallel_cylinder_join.rs"]
mod parallel_cylinder_join;
#[path = "pcurve_p1b_r2_probes.rs"]
mod pcurve_p1b_r2_probes;
#[path = "pieces_oblique_bore.rs"]
mod pieces_oblique_bore;
#[path = "pinned_corners_at_the_loft_door.rs"]
mod pinned_corners_at_the_loft_door;
#[path = "pinned_corners_build.rs"]
mod pinned_corners_build;
#[path = "pins_of_todays_blend_refusals.rs"]
mod pins_of_todays_blend_refusals;
#[path = "pipeline_null_edge_rows.rs"]
mod pipeline_null_edge_rows;
#[path = "pis_arc_capped_poses.rs"]
mod pis_arc_capped_poses;
#[path = "pis_cut_cavity.rs"]
mod pis_cut_cavity;
#[path = "planar_ring_arc_closure.rs"]
mod planar_ring_arc_closure;
#[path = "pocket_ring_steep_ellipse.rs"]
mod pocket_ring_steep_ellipse;
#[path = "pocket_wall_crossing_a_side_face.rs"]
mod pocket_wall_crossing_a_side_face;
#[path = "point_in_loop_arc_cap.rs"]
mod point_in_loop_arc_cap;
#[path = "point_touch_records.rs"]
mod point_touch_records;
#[path = "pole_slit_window.rs"]
mod pole_slit_window;
#[path = "quad_frame_remeasure.rs"]
mod quad_frame_remeasure;
#[path = "r1_lane0_e2e.rs"]
mod r1_lane0_e2e;
#[path = "r1_mate3_probes.rs"]
mod r1_mate3_probes;
#[path = "r2_mate3_probes.rs"]
mod r2_mate3_probes;
#[path = "r2_mesh1_donut_probes.rs"]
mod r2_mesh1_donut_probes;
#[path = "rays_near_the_bands_edges_read_what_their_members_read.rs"]
mod rays_near_the_bands_edges_read_what_their_members_read;
#[path = "rehome_rings_lune.rs"]
mod rehome_rings_lune;
#[path = "review_10503_searches.rs"]
mod review_10503_searches;
#[path = "review_4704_flush_round_oracle.rs"]
mod review_4704_flush_round_oracle;
#[path = "review_4996_blend_cap.rs"]
mod review_4996_blend_cap;
#[path = "review_5956_r1_probes.rs"]
mod review_5956_r1_probes;
#[path = "review_5956_r2_probes.rs"]
mod review_5956_r2_probes;
#[path = "review_approx_through_a_motion.rs"]
mod review_approx_through_a_motion;
#[path = "review_arm_vs_reach_probes.rs"]
mod review_arm_vs_reach_probes;
#[path = "review_band_rays.rs"]
mod review_band_rays;
#[path = "review_copy_out_1.rs"]
mod review_copy_out_1;
#[path = "review_r2_vv_probes.rs"]
mod review_r2_vv_probes;
#[path = "review_sixx_r2_probes.rs"]
mod review_sixx_r2_probes;
#[path = "review_volume_tolerance.rs"]
mod review_volume_tolerance;
#[path = "rim_star_nodes.rs"]
mod rim_star_nodes;
#[path = "saddle_wall_offset_fit.rs"]
mod saddle_wall_offset_fit;
#[path = "scaffolding_on_a_blend_support_face_does_not_finish.rs"]
mod scaffolding_on_a_blend_support_face_does_not_finish;
#[path = "seam_region_cover_census.rs"]
mod seam_region_cover_census;
#[path = "self_intersection_proves_injectivity.rs"]
mod self_intersection_proves_injectivity;
#[path = "sf2a_r1.rs"]
mod sf2a_r1;
#[path = "sf2a_r1_head.rs"]
mod sf2a_r1_head;
#[path = "sf2a_r2_interval_probe.rs"]
mod sf2a_r2_interval_probe;
#[path = "sf2a_r2_probes.rs"]
mod sf2a_r2_probes;
#[path = "sf2b_axial.rs"]
mod sf2b_axial;
#[path = "sf2b_head.rs"]
mod sf2b_head;
#[path = "sf2b_interval_probe.rs"]
mod sf2b_interval_probe;
#[path = "sf2b_r1_probes.rs"]
mod sf2b_r1_probes;
#[path = "sf2b_r2_probes.rs"]
mod sf2b_r2_probes;
#[path = "shallow_arc_extrude_grid_interval.rs"]
mod shallow_arc_extrude_grid_interval;
#[path = "sheets_part_on_slanted_rims.rs"]
mod sheets_part_on_slanted_rims;
#[path = "shellfix1_bitdump.rs"]
mod shellfix1_bitdump;
#[path = "shellfix1_r1_probes.rs"]
mod shellfix1_r1_probes;
#[path = "sine_pose_battery.rs"]
mod sine_pose_battery;
#[path = "spheres_crossing_off_every_edge.rs"]
mod spheres_crossing_off_every_edge;
#[path = "spiric_faces_fuzz.rs"]
mod spiric_faces_fuzz;
#[path = "sym11_far_placement_rows.rs"]
mod sym11_far_placement_rows;
#[path = "the_cone_poses_read_elsewhere_build_through_their_door.rs"]
mod the_cone_poses_read_elsewhere_build_through_their_door;
#[path = "the_door_reads_seam_regions_as_tier_3_does.rs"]
mod the_door_reads_seam_regions_as_tier_3_does;
#[path = "the_lift_reads_one_held_line.rs"]
mod the_lift_reads_one_held_line;
#[path = "the_nary_door_reads_a_cut_in_accumulation_through_its_pieces.rs"]
mod the_nary_door_reads_a_cut_in_accumulation_through_its_pieces;
#[path = "the_result_gate_reads_a_curves_wedges.rs"]
mod the_result_gate_reads_a_curves_wedges;
#[path = "the_two_faces_asked_first.rs"]
mod the_two_faces_asked_first;
#[path = "the_two_implicit_faces_asked_first.rs"]
mod the_two_implicit_faces_asked_first;
#[path = "tilted_sphere_pair.rs"]
mod tilted_sphere_pair;
#[path = "tilted_sphere_pair_k_rows.rs"]
mod tilted_sphere_pair_k_rows;
#[path = "topo_ring_nesting.rs"]
mod topo_ring_nesting;
#[path = "torax_axial.rs"]
mod torax_axial;
#[path = "torax_interval.rs"]
mod torax_interval;
#[path = "torus_doors_join.rs"]
mod torus_doors_join;
#[path = "torus_region_probe.rs"]
mod torus_region_probe;
#[path = "transform_nurbs_walls.rs"]
mod transform_nurbs_walls;
#[path = "trimmed_sphere_aims.rs"]
mod trimmed_sphere_aims;
#[path = "tube_rim_touch_rows.rs"]
mod tube_rim_touch_rows;
#[path = "two_crossing_lofts_build.rs"]
mod two_crossing_lofts_build;
#[path = "two_faces_one_surface_or_two.rs"]
mod two_faces_one_surface_or_two;
#[path = "two_leaning_blocks_are_split_as_flush_ones.rs"]
mod two_leaning_blocks_are_split_as_flush_ones;
#[path = "two_loft_walls_on_one_net_read_as_one.rs"]
mod two_loft_walls_on_one_net_read_as_one;
#[path = "two_rims_review_probes.rs"]
mod two_rims_review_probes;
#[path = "two_rods_one_tilted_union.rs"]
mod two_rods_one_tilted_union;
#[path = "two_round_rods_that_cross.rs"]
mod two_round_rods_that_cross;
#[path = "two_torus_walls_apart_whose_tori_nearly_touch.rs"]
mod two_torus_walls_apart_whose_tori_nearly_touch;
#[path = "two_tubes_in_the_zero_band.rs"]
mod two_tubes_in_the_zero_band;
#[path = "two_walls_hinged_on_a_short_edge_are_an_operand_whatever_the_edges_length.rs"]
mod two_walls_hinged_on_a_short_edge_are_an_operand_whatever_the_edges_length;
#[path = "two_wedge_ends_on_one_line.rs"]
mod two_wedge_ends_on_one_line;
#[path = "two_wedges_glued_round_a_hole_keep_one_ringed_face.rs"]
mod two_wedges_glued_round_a_hole_keep_one_ringed_face;
#[path = "verbs_offc_consumer.rs"]
mod verbs_offc_consumer;
#[path = "verbs_offd.rs"]
mod verbs_offd;
#[path = "verbs_shell.rs"]
mod verbs_shell;

#[path = "a_divider_stands_clear_of_its_partner.rs"]
mod a_divider_stands_clear_of_its_partner;
#[path = "a_record_no_lane_reads.rs"]
mod a_record_no_lane_reads;
#[path = "a_regulated_arm_holds_what_predicate_3_decided.rs"]
mod a_regulated_arm_holds_what_predicate_3_decided;
#[path = "a_thin_tube_cut_by_a_brick_meshes.rs"]
mod a_thin_tube_cut_by_a_brick_meshes;
#[path = "a_thin_wall_bounds_the_band.rs"]
mod a_thin_wall_bounds_the_band;
#[path = "a_tiny_lune_on_a_wide_sphere_reads_its_own_extent.rs"]
mod a_tiny_lune_on_a_wide_sphere_reads_its_own_extent;
#[path = "axis_lap.rs"]
mod axis_lap;
#[path = "band_annulus_host_boundary.rs"]
mod band_annulus_host_boundary;
#[path = "band_co_requested_boundary.rs"]
mod band_co_requested_boundary;
#[path = "band_concave_bar.rs"]
mod band_concave_bar;
#[path = "band_dihedral_cups.rs"]
mod band_dihedral_cups;
#[path = "band_mixed_vertex.rs"]
mod band_mixed_vertex;
#[path = "band_one_cycle_members.rs"]
mod band_one_cycle_members;
#[path = "band_open_mixed_chain.rs"]
mod band_open_mixed_chain;
#[path = "band_open_mixed_chain_shapes.rs"]
mod band_open_mixed_chain_shapes;
#[path = "band_planar_consume.rs"]
mod band_planar_consume;
#[path = "band_planar_cut_off.rs"]
mod band_planar_cut_off;
#[path = "band_planar_cut_off_interval.rs"]
mod band_planar_cut_off_interval;
#[path = "band_planar_cut_off_meters.rs"]
mod band_planar_cut_off_meters;
#[path = "band_planar_cut_off_shapes.rs"]
mod band_planar_cut_off_shapes;
#[path = "band_planar_mitre.rs"]
mod band_planar_mitre;
#[path = "band_planar_oblique_fillet.rs"]
mod band_planar_oblique_fillet;
#[path = "band_reads_three_ways.rs"]
mod band_reads_three_ways;
#[path = "band_rims_sharing_a_face.rs"]
mod band_rims_sharing_a_face;
#[path = "band_ruled_cap_ring.rs"]
mod band_ruled_cap_ring;
#[path = "band_ruled_d_hole.rs"]
mod band_ruled_d_hole;
#[path = "band_strip_mouth_cups.rs"]
mod band_strip_mouth_cups;
#[path = "band_turn_bits.rs"]
mod band_turn_bits;
#[path = "band_turn_overrun_chamfer.rs"]
mod band_turn_overrun_chamfer;
#[path = "band_turn_overrun_fillet.rs"]
mod band_turn_overrun_fillet;
#[path = "band_turn_overrun_fillet_model.rs"]
mod band_turn_overrun_fillet_model;
#[path = "band_turn_overrun_oracles.rs"]
mod band_turn_overrun_oracles;
#[path = "band_turn_overrun_probe.rs"]
mod band_turn_overrun_probe;
#[path = "band_turn_overrun_verdict.rs"]
mod band_turn_overrun_verdict;
#[path = "band_turned_seams.rs"]
mod band_turned_seams;
#[path = "bitdump.rs"]
mod bitdump;
#[path = "blend1_r1_probes.rs"]
mod blend1_r1_probes;
#[path = "blend2_r2_probes.rs"]
mod blend2_r2_probes;
#[path = "blend3_concave_chamfer.rs"]
mod blend3_concave_chamfer;
#[path = "blend3_r2_probes.rs"]
mod blend3_r2_probes;
#[path = "blend4_concave_fillet.rs"]
mod blend4_concave_fillet;
#[path = "blend4_r1_probes.rs"]
mod blend4_r1_probes;
#[path = "blend6_verb_vocab.rs"]
mod blend6_verb_vocab;
#[path = "blend_ball_side_bits.rs"]
mod blend_ball_side_bits;
#[path = "blend_band_reach.rs"]
mod blend_band_reach;
#[path = "blend_band_reach_chain_ends.rs"]
mod blend_band_reach_chain_ends;
#[path = "blend_band_reach_oracle.rs"]
mod blend_band_reach_oracle;
#[path = "blend_band_reach_rows.rs"]
mod blend_band_reach_rows;
#[path = "blend_bore_two_rims.rs"]
mod blend_bore_two_rims;
#[path = "blend_carrier_frames_refuse.rs"]
mod blend_carrier_frames_refuse;
#[path = "blend_decision_endings.rs"]
mod blend_decision_endings;
#[path = "blend_dual_tangent.rs"]
mod blend_dual_tangent;
#[path = "blend_margin_payload_interval.rs"]
mod blend_margin_payload_interval;
#[path = "blend_operand_gate.rs"]
mod blend_operand_gate;
#[path = "blend_partial_revolve_rims.rs"]
mod blend_partial_revolve_rims;
#[path = "blend_seam_split_rim.rs"]
mod blend_seam_split_rim;
#[path = "blend_tworims.rs"]
mod blend_tworims;
#[path = "blend_value_decided_rows.rs"]
mod blend_value_decided_rows;
#[path = "bodies_that_touch_nowhere_hold_no_record.rs"]
mod bodies_that_touch_nowhere_hold_no_record;
#[path = "bool5r1_probes.rs"]
mod bool5r1_probes;
#[path = "census_asks_support.rs"]
mod census_asks_support;
#[path = "census_reads_conic_records.rs"]
mod census_reads_conic_records;
#[path = "cert5_offgrid_knot_rational.rs"]
mod cert5_offgrid_knot_rational;
#[path = "cert8_r1_probes.rs"]
mod cert8_r1_probes;
#[path = "closed_chain_junctions.rs"]
mod closed_chain_junctions;
#[path = "conic_edge_curved_face.rs"]
mod conic_edge_curved_face;
#[path = "conic_sizes_are_decided.rs"]
mod conic_sizes_are_decided;
#[path = "contact11_torus_chart_l.rs"]
mod contact11_torus_chart_l;
#[path = "contact_edge_must_carry.rs"]
mod contact_edge_must_carry;
#[path = "contained_flush_cylinder.rs"]
mod contained_flush_cylinder;
#[path = "contfp_reads_arcs_on_their_carriers.rs"]
mod contfp_reads_arcs_on_their_carriers;
#[path = "copied_carriers_at_interval.rs"]
mod copied_carriers_at_interval;
#[path = "corner_patch_chart_poles.rs"]
mod corner_patch_chart_poles;
#[path = "draft_beside.rs"]
mod draft_beside;
#[path = "draft_fuzz.rs"]
mod draft_fuzz;
#[path = "draft_plane_walls.rs"]
mod draft_plane_walls;
#[path = "edges_lying_in_a_face_part_wherever_they_lie.rs"]
mod edges_lying_in_a_face_part_wherever_they_lie;
#[path = "ellipse_torus.rs"]
mod ellipse_torus;
#[path = "encl_curved_loft_shell.rs"]
mod encl_curved_loft_shell;
#[path = "euler_site_row_frontiers.rs"]
mod euler_site_row_frontiers;
#[path = "euler_site_rows_equal_the_pass.rs"]
mod euler_site_rows_equal_the_pass;
#[path = "extrude_acceptance.rs"]
mod extrude_acceptance;
#[path = "extrude_interval.rs"]
mod extrude_interval;
#[path = "face_face_touch.rs"]
mod face_face_touch;
#[path = "issue93_az_intersect.rs"]
mod issue93_az_intersect;
#[path = "join1_r2_probes.rs"]
mod join1_r2_probes;
#[path = "join1_r2_rand.rs"]
mod join1_r2_rand;
#[path = "join_whole_orbit_cylinder.rs"]
mod join_whole_orbit_cylinder;
#[path = "k_report.rs"]
mod k_report;
#[path = "ladder_split_key.rs"]
mod ladder_split_key;
#[path = "lamina_annulus.rs"]
mod lamina_annulus;
#[path = "lib_u3_sections.rs"]
mod lib_u3_sections;
#[path = "loft_profiles_door.rs"]
mod loft_profiles_door;
#[path = "loft_v_is_the_section_set.rs"]
mod loft_v_is_the_section_set;
#[path = "m3_pr5_extrude_booleans.rs"]
mod m3_pr5_extrude_booleans;
#[path = "m5_pr10_frontier.rs"]
mod m5_pr10_frontier;
#[path = "m5_pr10_skin.rs"]
mod m5_pr10_skin;
#[path = "m5_pr10_skin_interval.rs"]
mod m5_pr10_skin_interval;
#[path = "m5_pr11_quad_interval.rs"]
mod m5_pr11_quad_interval;
#[path = "m5_pr11_quad_props.rs"]
mod m5_pr11_quad_props;
#[path = "m5_pr12_battery.rs"]
mod m5_pr12_battery;
#[path = "m5_pr12_blends.rs"]
mod m5_pr12_blends;
#[path = "m5_pr12_die.rs"]
mod m5_pr12_die;
#[path = "m5_pr12_die_body.rs"]
mod m5_pr12_die_body;
#[path = "m5_pr12_fix_pass.rs"]
mod m5_pr12_fix_pass;
#[path = "m5_pr12_refusals.rs"]
mod m5_pr12_refusals;
#[path = "m5_pr5_tilted_cut.rs"]
mod m5_pr5_tilted_cut;
#[path = "m5_pr6_pcurves.rs"]
mod m5_pr6_pcurves;
#[path = "m5_pr9_boss_union.rs"]
mod m5_pr9_boss_union;
#[path = "m5_pr9_cosurface_merge.rs"]
mod m5_pr9_cosurface_merge;
#[path = "m5_pr9_sector2.rs"]
mod m5_pr9_sector2;
#[path = "m5_pr9c_sphere_doors.rs"]
mod m5_pr9c_sphere_doors;
#[path = "m5_pr9c_sphere_doors_interval.rs"]
mod m5_pr9c_sphere_doors_interval;
#[path = "m5_s10_face_sense.rs"]
mod m5_s10_face_sense;
#[path = "m5_s11_concave_sense.rs"]
mod m5_s11_concave_sense;
#[path = "m5_s11_concave_sense_interval.rs"]
mod m5_s11_concave_sense_interval;
#[path = "m5_s12_curved_ops.rs"]
mod m5_s12_curved_ops;
#[path = "m5_s12_curved_ops_interval.rs"]
mod m5_s12_curved_ops_interval;
#[path = "m5_s13_pips.rs"]
mod m5_s13_pips;
#[path = "m5_s13_pips_interval.rs"]
mod m5_s13_pips_interval;
#[path = "m5_s13_review_probes.rs"]
mod m5_s13_review_probes;
#[path = "m6_5_fillet_naming.rs"]
mod m6_5_fillet_naming;
#[path = "m6_chart_mints.rs"]
mod m6_chart_mints;
#[path = "m6_loft_body.rs"]
mod m6_loft_body;
#[path = "m6_rider.rs"]
mod m6_rider;
#[path = "m6_surgery.rs"]
mod m6_surgery;
#[path = "m6_surgery_interval.rs"]
mod m6_surgery_interval;
#[path = "m6_tube.rs"]
mod m6_tube;
#[path = "m7_skin_integral.rs"]
mod m7_skin_integral;
#[path = "m8_14_long_turn_sweep.rs"]
mod m8_14_long_turn_sweep;
#[path = "m9_2b_r2_probes.rs"]
mod m9_2b_r2_probes;
#[path = "m9_d1_r1_probes.rs"]
mod m9_d1_r1_probes;
#[path = "m9_d1_r2_probes.rs"]
mod m9_d1_r2_probes;
#[path = "mass_props.rs"]
mod mass_props;
#[path = "mass_props_interval.rs"]
mod mass_props_interval;
#[path = "must_carry_rule.rs"]
mod must_carry_rule;
#[path = "near_circular_sections.rs"]
mod near_circular_sections;
#[path = "r1_probes_issue1362_donut.rs"]
mod r1_probes_issue1362_donut;
#[path = "r2_sense_fold_probes.rs"]
mod r2_sense_fold_probes;
#[path = "radius_headroom_sides.rs"]
mod radius_headroom_sides;
#[path = "ray_wall_margin_twins.rs"]
mod ray_wall_margin_twins;
#[path = "reach_aligned_half_rods.rs"]
mod reach_aligned_half_rods;
#[path = "reach_cone_root_lane.rs"]
mod reach_cone_root_lane;
#[path = "reach_cone_split.rs"]
mod reach_cone_split;
#[path = "reach_continuation.rs"]
mod reach_continuation;
#[path = "reach_split_gate_azimuth.rs"]
mod reach_split_gate_azimuth;
#[path = "reach_split_gate_per_face.rs"]
mod reach_split_gate_per_face;
#[path = "reach_split_gate_pose.rs"]
mod reach_split_gate_pose;
#[path = "reach_split_gate_window.rs"]
mod reach_split_gate_window;
#[path = "reach_wall_chord_rows.rs"]
mod reach_wall_chord_rows;
#[path = "readback_doors.rs"]
mod readback_doors;
#[path = "review_4704_r1_probes.rs"]
mod review_4704_r1_probes;
#[path = "review_4781_r1_probes.rs"]
mod review_4781_r1_probes;
#[path = "review_4781_r2_probes.rs"]
mod review_4781_r2_probes;
#[path = "review_arceval_r1_probes.rs"]
mod review_arceval_r1_probes;
#[path = "review_arms2_r1_probes.rs"]
mod review_arms2_r1_probes;
#[path = "review_arms3_r1_probes.rs"]
mod review_arms3_r1_probes;
#[path = "review_band_ruled_ring_probes.rs"]
mod review_band_ruled_ring_probes;
#[path = "review_blend1_r2_probes.rs"]
mod review_blend1_r2_probes;
#[path = "review_blend3_r1_probes.rs"]
mod review_blend3_r1_probes;
#[path = "review_blend4_r2_probes.rs"]
mod review_blend4_r2_probes;
#[path = "review_blend6_r1_probes.rs"]
mod review_blend6_r1_probes;
#[path = "review_blend6_r2_probes.rs"]
mod review_blend6_r2_probes;
#[path = "review_chamfer_r1_probes.rs"]
mod review_chamfer_r1_probes;
#[path = "review_cleave_wrongarc.rs"]
mod review_cleave_wrongarc;
#[path = "review_closed_chain_junctions_r2_probes.rs"]
mod review_closed_chain_junctions_r2_probes;
#[path = "review_contact_edge_must_carry_r2_probes.rs"]
mod review_contact_edge_must_carry_r2_probes;
#[path = "review_copy_out_differential.rs"]
mod review_copy_out_differential;
#[path = "review_d2_adv_probes.rs"]
mod review_d2_adv_probes;
#[path = "review_d2_recourse_at_the_site.rs"]
mod review_d2_recourse_at_the_site;
#[path = "review_d8_consumer_differential.rs"]
mod review_d8_consumer_differential;
#[path = "review_fillet_e1_probes.rs"]
mod review_fillet_e1_probes;
#[path = "review_fillet_e3_probes.rs"]
mod review_fillet_e3_probes;
#[path = "review_ladder_split_key_r1_probes.rs"]
mod review_ladder_split_key_r1_probes;
#[path = "review_ladder_split_key_r2_probes.rs"]
mod review_ladder_split_key_r2_probes;
#[path = "review_m2_pr4.rs"]
mod review_m2_pr4;
#[path = "review_m2_pr4_interval.rs"]
mod review_m2_pr4_interval;
#[path = "review_m2_pr5.rs"]
mod review_m2_pr5;
#[path = "review_m2_pr5_interval.rs"]
mod review_m2_pr5_interval;
#[path = "review_m2_pr7.rs"]
mod review_m2_pr7;
#[path = "review_m2_pr7_interval.rs"]
mod review_m2_pr7_interval;
#[path = "review_m3_pr1_sweep.rs"]
mod review_m3_pr1_sweep;
#[path = "review_m5_pr10.rs"]
mod review_m5_pr10;
#[path = "review_m5_pr10_interval.rs"]
mod review_m5_pr10_interval;
#[path = "review_m5_pr9_base_props_probe.rs"]
mod review_m5_pr9_base_props_probe;
#[path = "review_m5_pr9_boss_probe.rs"]
mod review_m5_pr9_boss_probe;
#[path = "review_m5_pr9_inband_at_rest.rs"]
mod review_m5_pr9_inband_at_rest;
#[path = "review_m6_3_loft_probes.rs"]
mod review_m6_3_loft_probes;
#[path = "review_m6_5_pr2_sweep_probes.rs"]
mod review_m6_5_pr2_sweep_probes;
#[path = "review_m6_surgery_probes.rs"]
mod review_m6_surgery_probes;
#[path = "review_must_carry_rule_r1_probes.rs"]
mod review_must_carry_rule_r1_probes;
#[path = "review_must_carry_rule_r2_probes.rs"]
mod review_must_carry_rule_r2_probes;
#[path = "review_pr12_probes.rs"]
mod review_pr12_probes;
#[path = "review_reach_on_values.rs"]
mod review_reach_on_values;
#[path = "review_recourse_roster_r2_probes.rs"]
mod review_recourse_roster_r2_probes;
#[path = "review_s11_adv.rs"]
mod review_s11_adv;
#[path = "review_s12_adv.rs"]
mod review_s12_adv;
#[path = "review_s6_probe.rs"]
mod review_s6_probe;
#[path = "review_verbs_rim_lever_probes.rs"]
mod review_verbs_rim_lever_probes;
#[path = "revolve_axis_gaps.rs"]
mod revolve_axis_gaps;
#[path = "revolve_ball.rs"]
mod revolve_ball;
#[path = "revolve_cone.rs"]
mod revolve_cone;
#[path = "revolve_determinism.rs"]
mod revolve_determinism;
#[path = "revolve_errors.rs"]
mod revolve_errors;
#[path = "revolve_interval.rs"]
mod revolve_interval;
#[path = "revolve_partial.rs"]
mod revolve_partial;
#[path = "revolve_ring.rs"]
mod revolve_ring;
#[path = "revolve_washer.rs"]
mod revolve_washer;
#[path = "ring_r1_probes.rs"]
mod ring_r1_probes;
#[path = "round_tube_on_plate.rs"]
mod round_tube_on_plate;
#[path = "s16_box_soundness.rs"]
mod s16_box_soundness;
#[path = "s393_start_frame_door.rs"]
mod s393_start_frame_door;
#[path = "s49_census_jurisdiction.rs"]
mod s49_census_jurisdiction;
#[path = "shell_cavity_embedded.rs"]
mod shell_cavity_embedded;
#[path = "shell_flat_parts.rs"]
mod shell_flat_parts;
#[path = "shell_general_door.rs"]
mod shell_general_door;
#[path = "straight_lofts_stacked_on_a_shared_rim.rs"]
mod straight_lofts_stacked_on_a_shared_rim;
#[path = "tangent_cover_on_cylinder_pairs.rs"]
mod tangent_cover_on_cylinder_pairs;
#[path = "two_cycles_of_a_face_that_touch_are_one.rs"]
mod two_cycles_of_a_face_that_touch_are_one;

#[path = "a_curved_pair_parting_beside_a_shared_arc.rs"]
mod a_curved_pair_parting_beside_a_shared_arc;
#[path = "a_lens_cell_wide_past_its_ball.rs"]
mod a_lens_cell_wide_past_its_ball;
#[path = "run_walls_built.rs"]
mod run_walls_built;
#[path = "section_ellipse_seam_poses.rs"]
mod section_ellipse_seam_poses;
#[path = "section_end_poses.rs"]
mod section_end_poses;
#[path = "split_across_a_revolve_seam.rs"]
mod split_across_a_revolve_seam;
#[path = "split_along_a_face_plane.rs"]
mod split_along_a_face_plane;
#[path = "split_cylindrical_feature_box.rs"]
mod split_cylindrical_feature_box;
#[path = "split_edge_fitted_rows.rs"]
mod split_edge_fitted_rows;
#[path = "split_edge_loft_charts.rs"]
mod split_edge_loft_charts;
#[path = "split_edge_on_faces_poses.rs"]
mod split_edge_on_faces_poses;
#[path = "split_seam_vanishing_tilt.rs"]
mod split_seam_vanishing_tilt;
#[path = "split_section_rings.rs"]
mod split_section_rings;
#[path = "split_tangent_edge_curved.rs"]
mod split_tangent_edge_curved;
#[path = "split_through_a_ruling.rs"]
mod split_through_a_ruling;
#[path = "turning_orientation.rs"]
mod turning_orientation;
#[path = "verbs_1031b_arcwind.rs"]
mod verbs_1031b_arcwind;
#[path = "verbs_arms1_annulus.rs"]
mod verbs_arms1_annulus;
#[path = "verbs_arms1_r1_probes.rs"]
mod verbs_arms1_r1_probes;
#[path = "verbs_arms2_arms.rs"]
mod verbs_arms2_arms;
#[path = "verbs_arms2_bud.rs"]
mod verbs_arms2_bud;
#[path = "verbs_arms3.rs"]
mod verbs_arms3;
#[path = "verbs_chamfer.rs"]
mod verbs_chamfer;
#[path = "verbs_cylcyl_probe.rs"]
mod verbs_cylcyl_probe;
#[path = "verbs_cylcyl_r1_review_probes.rs"]
mod verbs_cylcyl_r1_review_probes;
#[path = "verbs_cylcylb_r1_blinded_probes.rs"]
mod verbs_cylcylb_r1_blinded_probes;
#[path = "verbs_cylsph_opening.rs"]
mod verbs_cylsph_opening;
#[path = "verbs_ga_r2_probes.rs"]
mod verbs_ga_r2_probes;
#[path = "verbs_germarms.rs"]
mod verbs_germarms;
#[path = "verbs_germarms2.rs"]
mod verbs_germarms2;
#[path = "verbs_germarms2_interval.rs"]
mod verbs_germarms2_interval;
#[path = "verbs_germarms_interval.rs"]
mod verbs_germarms_interval;
#[path = "verbs_germarms_r1_probes.rs"]
mod verbs_germarms_r1_probes;
#[path = "verbs_pierce.rs"]
mod verbs_pierce;
#[path = "verbs_pierce_r1_probes.rs"]
mod verbs_pierce_r1_probes;
#[path = "verbs_pierce_r2_probes.rs"]
mod verbs_pierce_r2_probes;
#[path = "verbs_rim_closed_lever.rs"]
mod verbs_rim_closed_lever;
#[path = "verbs_rim_r1_probes.rs"]
mod verbs_rim_r1_probes;
#[path = "verbs_sphsph_chart.rs"]
mod verbs_sphsph_chart;
#[path = "verbs_sphsph_opening.rs"]
mod verbs_sphsph_opening;
#[path = "verbs_tubewall.rs"]
mod verbs_tubewall;
#[path = "verbs_tubewall_r1_fingerprint.rs"]
mod verbs_tubewall_r1_fingerprint;
#[path = "verbs_tubewall_r1_probes.rs"]
mod verbs_tubewall_r1_probes;
#[path = "verbs_tubewall_r2_probes.rs"]
mod verbs_tubewall_r2_probes;
#[path = "verbs_tubewall_r2_solidbits.rs"]
mod verbs_tubewall_r2_solidbits;
#[path = "wall_face_tangent_reach.rs"]
mod wall_face_tangent_reach;

test_utils::every_suite_file_is_aggregated!();

#[path = "m8_3_rational_volume.rs"]
mod m8_3_rational_volume;

#[path = "mass_props_are_thread_count_invariant.rs"]
mod mass_props_are_thread_count_invariant;

#[path = "thread_count_probe_populations.rs"]
mod thread_count_probe_populations;

#[path = "sign_walk_plus_v.rs"]
mod sign_walk_plus_v;

#[path = "shell_census_is_thread_count_invariant.rs"]
mod shell_census_is_thread_count_invariant;
#[path = "shell_keyed_shaft.rs"]
mod shell_keyed_shaft;
#[path = "shell_pipe_tee.rs"]
mod shell_pipe_tee;
#[path = "shell_winding_curved.rs"]
mod shell_winding_curved;

#[path = "continuation_is_thread_count_invariant.rs"]
mod continuation_is_thread_count_invariant;

#[path = "m8_4_intersection_iso.rs"]
mod m8_4_intersection_iso;

#[path = "m9_2_chart_region_loft.rs"]
mod m9_2_chart_region_loft;

#[path = "r2_probe_cert8.rs"]
mod r2_probe_cert8;

#[path = "m9_3_wall_door.rs"]
mod m9_3_wall_door;

#[path = "a_boolean_of_overlapping_drums.rs"]
mod a_boolean_of_overlapping_drums;
#[path = "a_boolean_on_a_pole_touching_octant.rs"]
mod a_boolean_on_a_pole_touching_octant;
#[path = "a_boolean_where_a_face_touches_itself.rs"]
mod a_boolean_where_a_face_touches_itself;
#[path = "a_corner_edge_touching_a_plane.rs"]
mod a_corner_edge_touching_a_plane;
#[path = "a_ringed_wall_divided_by_a_carried_chord.rs"]
mod a_ringed_wall_divided_by_a_carried_chord;
#[path = "extent_scan_off_face_tangency.rs"]
mod extent_scan_off_face_tangency;
#[path = "far_walls_read_their_whole_turns.rs"]
mod far_walls_read_their_whole_turns;
#[path = "full_turn_wall.rs"]
mod full_turn_wall;
#[path = "germ_circle_torus.rs"]
mod germ_circle_torus;
#[path = "germ_cone_apex_closure.rs"]
mod germ_cone_apex_closure;
#[path = "germ_cone_doors.rs"]
mod germ_cone_doors;
#[path = "germ_cone_section_rows.rs"]
mod germ_cone_section_rows;
#[path = "germ_conic_plane_roots.rs"]
mod germ_conic_plane_roots;
#[path = "germ_coplanar_conic.rs"]
mod germ_coplanar_conic;
#[path = "germ_interior_oval.rs"]
mod germ_interior_oval;
#[path = "germ_interior_saddle.rs"]
mod germ_interior_saddle;
#[path = "germ_plane_torus_chord.rs"]
mod germ_plane_torus_chord;
#[path = "germ_plane_torus_frame.rs"]
mod germ_plane_torus_frame;
#[path = "germ_plane_torus_spiric.rs"]
mod germ_plane_torus_spiric;
#[path = "germ_radial_hole.rs"]
mod germ_radial_hole;
#[path = "germ_sphere_no_crossings.rs"]
mod germ_sphere_no_crossings;
#[path = "germ_sphere_torus_placements.rs"]
mod germ_sphere_torus_placements;
#[path = "germ_tilted_rod.rs"]
mod germ_tilted_rod;
#[path = "germ_torus_components.rs"]
mod germ_torus_components;
#[path = "germ_torus_doors.rs"]
mod germ_torus_doors;
#[path = "germ_torus_rods.rs"]
mod germ_torus_rods;
#[path = "germs_along_a_spline_edge.rs"]
mod germs_along_a_spline_edge;
#[path = "join1_delta_probes.rs"]
mod join1_delta_probes;
#[path = "join1_mechanisms.rs"]
mod join1_mechanisms;
#[path = "join1_r1_probes.rs"]
mod join1_r1_probes;
#[path = "join1_r1_rows.rs"]
mod join1_r1_rows;
#[path = "join2_r1_probes.rs"]
mod join2_r1_probes;
#[path = "join2_r2_probes.rs"]
mod join2_r2_probes;
#[path = "join3_r2_probes.rs"]
mod join3_r2_probes;
#[path = "join3_review_r1.rs"]
mod join3_review_r1;
#[path = "join_pierce_runs_sweep.rs"]
mod join_pierce_runs_sweep;
#[path = "join_pierce_strut_facing.rs"]
mod join_pierce_strut_facing;
#[path = "join_rc_probes.rs"]
mod join_rc_probes;
#[path = "join_reflex_wedge_probes.rs"]
mod join_reflex_wedge_probes;
#[path = "m9_3_zip.rs"]
mod m9_3_zip;
#[path = "mate2_cyl_rest.rs"]
mod mate2_cyl_rest;
#[path = "mate2_r1_probes.rs"]
mod mate2_r1_probes;
#[path = "mate2_r2_probes.rs"]
mod mate2_r2_probes;
#[path = "mate7a_r1_probes.rs"]
mod mate7a_r1_probes;
#[path = "mate7a_torus_rest.rs"]
mod mate7a_torus_rest;
#[path = "near_tangent_census_edge_face_lane.rs"]
mod near_tangent_census_edge_face_lane;
#[path = "near_tangent_pierce_poses.rs"]
mod near_tangent_pierce_poses;
#[path = "nurbs_plane_guard.rs"]
mod nurbs_plane_guard;
#[path = "pi_seam_and_kiss_through_the_boolean.rs"]
mod pi_seam_and_kiss_through_the_boolean;
#[path = "pierce_tangent_off_face.rs"]
mod pierce_tangent_off_face;
#[path = "snowman.rs"]
mod snowman;
#[path = "tang_circle_cylinder.rs"]
mod tang_circle_cylinder;
#[path = "torus_touch_off_faces.rs"]
mod torus_touch_off_faces;

#[path = "review_probes_m8_4.rs"]
mod review_probes_m8_4;
#[path = "review_ring_clearance_r1_probes.rs"]
mod review_ring_clearance_r1_probes;
#[path = "review_ring_clearance_r2_probes.rs"]
mod review_ring_clearance_r2_probes;
#[path = "ring_clearance_forms.rs"]
mod ring_clearance_forms;
#[path = "vrev_acceptance_set.rs"]
mod vrev_acceptance_set;
#[path = "vrev_reversed_chart_hazard.rs"]
mod vrev_reversed_chart_hazard;

#[path = "r1_probes_m9_3.rs"]
mod r1_probes_m9_3;

#[path = "curved_mergedoor.rs"]
mod curved_mergedoor;

#[path = "a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta.rs"]
mod a_cylinder_wall_through_a_prism_corner_meshes_at_a_coarse_delta;
#[path = "curved_coincident_fates.rs"]
mod curved_coincident_fates;
#[path = "curved_copies_filling_one_volume.rs"]
mod curved_copies_filling_one_volume;
#[path = "curved_notch_pinch.rs"]
mod curved_notch_pinch;

#[path = "verbs_gate_r1_probes.rs"]
mod verbs_gate_r1_probes;

#[path = "f7d_delta_probes.rs"]
mod f7d_delta_probes;
#[path = "verbs_f7_r2_probes.rs"]
mod verbs_f7_r2_probes;
#[path = "verbs_shell_r2_probes.rs"]
mod verbs_shell_r2_probes;
#[path = "verbs_shell_r2b.rs"]
mod verbs_shell_r2b;

#[path = "r1_p2_probes.rs"]
mod r1_p2_probes;

#[path = "bool1_r2_probes.rs"]
mod bool1_r2_probes;
#[path = "cert_m2r1_head.rs"]
mod cert_m2r1_head;
#[path = "cert_m2r1_passes.rs"]
mod cert_m2r1_passes;
#[path = "r1_area_gauge_probes.rs"]
mod r1_area_gauge_probes;

#[path = "tcost_k3_certificate.rs"]
mod tcost_k3_certificate;

#[path = "fillet_h4_concave_rim.rs"]
mod fillet_h4_concave_rim;
#[path = "fillet_h4_concave_rim_interval.rs"]
mod fillet_h4_concave_rim_interval;
#[path = "fillet_h5_hostless_rim.rs"]
mod fillet_h5_hostless_rim;
#[path = "fillet_h5_hostless_rim_interval.rs"]
mod fillet_h5_hostless_rim_interval;
#[path = "fillet_h5_r2_probes.rs"]
mod fillet_h5_r2_probes;
#[path = "review_fillet_h5_r1_probes.rs"]
mod review_fillet_h5_r1_probes;

#[path = "blend_carries_records.rs"]
mod blend_carries_records;
#[path = "blend_junction_verdict.rs"]
mod blend_junction_verdict;
#[path = "blend_per_shell.rs"]
mod blend_per_shell;
#[path = "blend_per_shell_carry.rs"]
mod blend_per_shell_carry;
#[path = "blend_recourse_followability.rs"]
mod blend_recourse_followability;
#[path = "review_blend3_r3_probes.rs"]
mod review_blend3_r3_probes;

#[path = "review_fillet_e2_probes.rs"]
mod review_fillet_e2_probes;
#[path = "ring_carry_through_by_piece.rs"]
mod ring_carry_through_by_piece;

#[path = "review_h4_r1_probes.rs"]
mod review_h4_r1_probes;

#[path = "fillet_h4_r2_probes.rs"]
mod fillet_h4_r2_probes;
#[path = "rim_of_rows.rs"]
mod rim_of_rows;

#[path = "rim_of_rows_interval.rs"]
mod rim_of_rows_interval;

#[path = "rim_of_r1_probes.rs"]
mod rim_of_r1_probes;

#[path = "rim_of_structural_review_probes.rs"]
mod rim_of_structural_review_probes;

#[path = "fillet_h6_cap_rim.rs"]
mod fillet_h6_cap_rim;
#[path = "n3r1_d31.rs"]
mod n3r1_d31;
#[path = "n3r1_prune.rs"]
mod n3r1_prune;
#[path = "n3r2_d31_bitid.rs"]
mod n3r2_d31_bitid;

#[path = "a_thin_slabs_end_face_is_read_whole.rs"]
mod a_thin_slabs_end_face_is_read_whole;
#[path = "review_blend_e2_r1_probes.rs"]
mod review_blend_e2_r1_probes;
#[path = "review_fillet_h6_r1_probes.rs"]
mod review_fillet_h6_r1_probes;

#[path = "review_fillet_h6_r2_probes.rs"]
mod review_fillet_h6_r2_probes;

#[path = "review_blend_k_rk_probes.rs"]
mod review_blend_k_rk_probes;

#[path = "a_rod_pair_fillets_its_cylinder_cylinder_creases.rs"]
mod a_rod_pair_fillets_its_cylinder_cylinder_creases;

#[path = "fillet_h7_transverse_cap.rs"]
mod fillet_h7_transverse_cap;
#[path = "fillet_h7_transverse_cap_interval.rs"]
mod fillet_h7_transverse_cap_interval;

#[path = "review_blend1_r1_probes.rs"]
mod review_blend1_r1_probes;
#[path = "review_closed_chain_junctions_r1_probes.rs"]
mod review_closed_chain_junctions_r1_probes;
#[path = "review_fillet_h7_r1_probes.rs"]
mod review_fillet_h7_r1_probes;
#[path = "review_fillet_split_r2_probes.rs"]
mod review_fillet_split_r2_probes;
#[path = "review_fillet_t_r1_probes.rs"]
mod review_fillet_t_r1_probes;

#[path = "review_fillet_h7_r2_probes.rs"]
mod review_fillet_h7_r2_probes;

#[path = "review_fillet_t_r2_probes.rs"]
mod review_fillet_t_r2_probes;

#[path = "review_blend5_r5_probes.rs"]
mod review_blend5_r5_probes;

#[path = "review_blend4_r4_probes.rs"]
mod review_blend4_r4_probes;
#[path = "review_contact_edge_must_carry_r1_probes.rs"]
mod review_contact_edge_must_carry_r1_probes;
#[path = "shell5_r1_dump.rs"]
mod shell5_r1_dump;
#[path = "shell5_r1_probes.rs"]
mod shell5_r1_probes;
#[path = "shell5_r2_probes.rs"]
mod shell5_r2_probes;
#[path = "shell6_nappe_home.rs"]
mod shell6_nappe_home;
#[path = "shell6_r1_probes.rs"]
mod shell6_r1_probes;
#[path = "shell6_r2_probes.rs"]
mod shell6_r2_probes;

#[path = "shell7_common.rs"]
mod shell7_common;

#[path = "shell7_dump.rs"]
mod shell7_dump;
#[path = "shell8_common.rs"]
mod shell8_common;
#[path = "shell8_dump.rs"]
mod shell8_dump;
#[path = "shell8_multi_solid.rs"]
mod shell8_multi_solid;
#[path = "shell8_r1_probes.rs"]
mod shell8_r1_probes;
#[path = "shell8_r2_probes.rs"]
mod shell8_r2_probes;

#[path = "a_ball_on_a_round_lofts_axis_is_inside_it.rs"]
mod a_ball_on_a_round_lofts_axis_is_inside_it;
#[path = "a_bored_prism_meets_a_round_body_in_every_order.rs"]
mod a_bored_prism_meets_a_round_body_in_every_order;
#[path = "a_cap_with_poles_on_its_loop_is_held.rs"]
mod a_cap_with_poles_on_its_loop_is_held;
#[path = "a_lone_flipped_spline_face_is_refused_at_it.rs"]
mod a_lone_flipped_spline_face_is_refused_at_it;
#[path = "a_ring_joined_along_its_face_goes_with_its_partner.rs"]
mod a_ring_joined_along_its_face_goes_with_its_partner;
#[path = "a_side_no_lane_reads_is_read_at_a_point.rs"]
mod a_side_no_lane_reads_is_read_at_a_point;
#[path = "shell7_seam_corner.rs"]
mod shell7_seam_corner;
#[path = "spiric_rim.rs"]
mod spiric_rim;
#[path = "spline_spiric_operands.rs"]
mod spline_spiric_operands;
#[path = "spline_subtract_intersect_census.rs"]
mod spline_subtract_intersect_census;

#[path = "shell7_r1_diff.rs"]
mod shell7_r1_diff;

#[path = "shell7_r2_probes.rs"]
mod shell7_r2_probes;

#[path = "shell9_probe.rs"]
mod shell9_probe;

#[path = "revert_plane_charts.rs"]
mod revert_plane_charts;

#[path = "revert_periodic_wrap.rs"]
mod revert_periodic_wrap;

#[path = "shell9_rows.rs"]
mod shell9_rows;

#[path = "shell9_r1_probes.rs"]
mod shell9_r1_probes;

#[path = "shell9_r2_probes.rs"]
mod shell9_r2_probes;

#[path = "shell9_r2_dump.rs"]
mod shell9_r2_dump;

#[path = "shell10_scoped_walks.rs"]
mod shell10_scoped_walks;

#[path = "shell10_r1_probes.rs"]
mod shell10_r1_probes;

#[path = "shell10_r2_probes.rs"]
mod shell10_r2_probes;

#[path = "shell10_r2_cost.rs"]
mod shell10_r2_cost;

#[path = "shell10_r2_dump.rs"]
mod shell10_r2_dump;

#[path = "a_whole_rim_reads_its_gap_over_a_tilt_interval.rs"]
mod a_whole_rim_reads_its_gap_over_a_tilt_interval;
#[path = "cross_solid_apart.rs"]
mod cross_solid_apart;

#[path = "pair_doors_read_apart.rs"]
mod pair_doors_read_apart;

#[path = "holdings_of_a_sunk_boss.rs"]
mod holdings_of_a_sunk_boss;

#[path = "census_containment_cause.rs"]
mod census_containment_cause;

#[path = "wire_loft_end_profile_lift.rs"]
mod wire_loft_end_profile_lift;

#[path = "wedge_end_doors.rs"]
mod wedge_end_doors;

#[path = "edge_join_pair_loci.rs"]
mod edge_join_pair_loci;

#[path = "a_knife_edge_fillet_builds_where_its_ball_is_defined.rs"]
mod a_knife_edge_fillet_builds_where_its_ball_is_defined;

#[path = "review_4831_probes.rs"]
mod review_4831_probes;

#[path = "review_3701_probes.rs"]
mod review_3701_probes;

#[path = "review_ring2_r1_e2e.rs"]
mod review_ring2_r1_e2e;

#[path = "full_turn_bore_mate.rs"]
mod full_turn_bore_mate;

#[path = "wedge_through_a_full_turn_collar.rs"]
mod wedge_through_a_full_turn_collar;

#[path = "rest_mate_every_op.rs"]
mod rest_mate_every_op;
#[path = "witness_ladder.rs"]
mod witness_ladder;

#[path = "boss_flush_with_a_block_edge.rs"]
mod boss_flush_with_a_block_edge;
#[path = "far_thin_disc_sign.rs"]
mod far_thin_disc_sign;
#[path = "pinch_faces_tessellate.rs"]
mod pinch_faces_tessellate;
#[path = "rest_nested_strut.rs"]
mod rest_nested_strut;
#[path = "rest_zip_admission.rs"]
mod rest_zip_admission;
#[path = "session_box_reach.rs"]
mod session_box_reach;

#[path = "a_flat_across_a_rod_joint_moves_along_its_loops.rs"]
mod a_flat_across_a_rod_joint_moves_along_its_loops;
#[path = "a_grazed_rim_never_pinches.rs"]
mod a_grazed_rim_never_pinches;
#[path = "an_axial_offset_reads_a_cone_and_a_cap_once.rs"]
mod an_axial_offset_reads_a_cone_and_a_cap_once;
#[path = "an_offset_corner_travels_along_its_held_edge.rs"]
mod an_offset_corner_travels_along_its_held_edge;
#[path = "an_op_never_joins_two_pieces_that_rest_on_each_other.rs"]
mod an_op_never_joins_two_pieces_that_rest_on_each_other;
#[path = "an_op_settles_how_the_pieces_it_joins_meet.rs"]
mod an_op_settles_how_the_pieces_it_joins_meet;
#[path = "an_opened_face_is_no_wall.rs"]
mod an_opened_face_is_no_wall;
#[path = "letterform_intersects_in_every_order.rs"]
mod letterform_intersects_in_every_order;
#[path = "pole_ball_shells.rs"]
mod pole_ball_shells;
#[path = "seam_siblings_flipped_together.rs"]
mod seam_siblings_flipped_together;
#[path = "shell_curved_mouth.rs"]
mod shell_curved_mouth;
#[path = "sphere_face_flips_are_refused.rs"]
mod sphere_face_flips_are_refused;

#[path = "a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs"]
mod a_block_edge_ending_at_a_cones_wall_beside_its_rim;
#[path = "a_body_built_turned_is_the_body_turned.rs"]
mod a_body_built_turned_is_the_body_turned;
#[path = "a_body_releases_along_a_pull.rs"]
mod a_body_releases_along_a_pull;
#[path = "a_boxed_motion_moves_a_finished_body.rs"]
mod a_boxed_motion_moves_a_finished_body;
#[path = "a_closed_conic_in_the_partners_face.rs"]
mod a_closed_conic_in_the_partners_face;
#[path = "a_cone_with_a_tilted_seam.rs"]
mod a_cone_with_a_tilted_seam;
#[path = "a_corner_of_two_section_splines_is_embedded.rs"]
mod a_corner_of_two_section_splines_is_embedded;
#[path = "a_corner_resting_on_an_edge_is_on_its_chords.rs"]
mod a_corner_resting_on_an_edge_is_on_its_chords;
#[path = "a_cut_along_a_narrow_cove_is_a_knife_edge.rs"]
mod a_cut_along_a_narrow_cove_is_a_knife_edge;
#[path = "a_cut_body_answers_its_own_tool_again.rs"]
mod a_cut_body_answers_its_own_tool_again;
#[path = "a_cut_loft_unites_again.rs"]
mod a_cut_loft_unites_again;
#[path = "a_cut_square_to_a_bores_wall_lands_at_every_scalar.rs"]
mod a_cut_square_to_a_bores_wall_lands_at_every_scalar;
#[path = "a_cut_that_goes_on_past_another_leaves_whole_edges.rs"]
mod a_cut_that_goes_on_past_another_leaves_whole_edges;
#[path = "a_cut_through_a_pits_apex_reads_its_wedge_along_the_ruling_it_makes.rs"]
mod a_cut_through_a_pits_apex_reads_its_wedge_along_the_ruling_it_makes;
#[path = "a_cylinder_and_an_annulus_pinched_along_one_circle.rs"]
mod a_cylinder_and_an_annulus_pinched_along_one_circle;
#[path = "a_cylinder_through_a_hole_tangent_to_its_wall.rs"]
mod a_cylinder_through_a_hole_tangent_to_its_wall;
#[path = "a_half_ball_on_a_turned_rod.rs"]
mod a_half_ball_on_a_turned_rod;
#[path = "a_half_torus_is_cut_again_across_its_oval.rs"]
mod a_half_torus_is_cut_again_across_its_oval;
#[path = "a_loft_cut_twice_unites_again.rs"]
mod a_loft_cut_twice_unites_again;
#[path = "a_mirrored_body_is_its_image.rs"]
mod a_mirrored_body_is_its_image;
#[path = "a_moved_body_keeps_its_verdict.rs"]
mod a_moved_body_keeps_its_verdict;
#[path = "a_moved_gather_moves_what_its_arrivals_kept.rs"]
mod a_moved_gather_moves_what_its_arrivals_kept;
#[path = "a_near_right_angle_drum_pair.rs"]
mod a_near_right_angle_drum_pair;
#[path = "a_notched_plate_over_a_wide_family_is_embedded.rs"]
mod a_notched_plate_over_a_wide_family_is_embedded;
#[path = "a_revolved_wall_arc_join_reads_its_reach.rs"]
mod a_revolved_wall_arc_join_reads_its_reach;
#[path = "a_seam_inside_a_face_is_no_boundary_of_it.rs"]
mod a_seam_inside_a_face_is_no_boundary_of_it;
#[path = "a_slab_over_a_box_is_embedded.rs"]
mod a_slab_over_a_box_is_embedded;
#[path = "an_aimed_ray_from_far_reads_a_split_side_right.rs"]
mod an_aimed_ray_from_far_reads_a_split_side_right;
#[path = "an_aimed_ray_keeps_its_line_over_a_box.rs"]
mod an_aimed_ray_keeps_its_line_over_a_box;
#[path = "an_aimed_ray_over_boxed_door_bodies.rs"]
mod an_aimed_ray_over_boxed_door_bodies;
#[path = "join_lever_is_the_joined_edge.rs"]
mod join_lever_is_the_joined_edge;
#[path = "remeasure_after_the_doors.rs"]
mod remeasure_after_the_doors;
#[path = "review_4737_span_probes.rs"]
mod review_4737_span_probes;
#[path = "side_reader_aims_ask_nothing.rs"]
mod side_reader_aims_ask_nothing;
#[path = "sphere_aims_reader_ties.rs"]
mod sphere_aims_reader_ties;
#[path = "volume_premises_door_bodies.rs"]
mod volume_premises_door_bodies;
#[path = "volume_premises_over_a_box.rs"]
mod volume_premises_over_a_box;
#[path = "walls_that_share_a_side.rs"]
mod walls_that_share_a_side;

#[path = "fallback_rows_review.rs"]
mod fallback_rows_review;

#[path = "a_body_with_a_ringed_spline_face_is_usable.rs"]
mod a_body_with_a_ringed_spline_face_is_usable;
#[path = "a_box_along_a_fillets_line_arc_junction.rs"]
mod a_box_along_a_fillets_line_arc_junction;
#[path = "a_cone_apex_meets_a_vertex.rs"]
mod a_cone_apex_meets_a_vertex;
#[path = "a_cone_apex_on_a_plane_through_it.rs"]
mod a_cone_apex_on_a_plane_through_it;
#[path = "a_cone_apex_on_an_edge.rs"]
mod a_cone_apex_on_an_edge;
#[path = "a_cross_drilled_rod_is_embedded.rs"]
mod a_cross_drilled_rod_is_embedded;
#[path = "a_cylinder_resting_on_a_box_top_grazes_along_a_line.rs"]
mod a_cylinder_resting_on_a_box_top_grazes_along_a_line;
#[path = "a_join_on_one_description_records_nothing.rs"]
mod a_join_on_one_description_records_nothing;
#[path = "a_joined_runs_extruded_volume_is_what_its_walls_bound.rs"]
mod a_joined_runs_extruded_volume_is_what_its_walls_bound;
#[path = "a_loop_a_few_eps_thin_is_extruded_and_cut.rs"]
mod a_loop_a_few_eps_thin_is_extruded_and_cut;
#[path = "a_near_collinear_run_extrudes_at_every_joined_offset.rs"]
mod a_near_collinear_run_extrudes_at_every_joined_offset;
#[path = "a_plane_near_a_needle_cones_apex.rs"]
mod a_plane_near_a_needle_cones_apex;
#[path = "a_saddle_cut_by_its_tangent_plane.rs"]
mod a_saddle_cut_by_its_tangent_plane;
#[path = "a_tangent_seam_on_a_spline_wall_ends_as_its_incidence_read.rs"]
mod a_tangent_seam_on_a_spline_wall_ends_as_its_incidence_read;
#[path = "a_touch_is_read_alike_where_a_height_is_boxed.rs"]
mod a_touch_is_read_alike_where_a_height_is_boxed;
#[path = "a_tube_over_a_box_leaves_no_reading_undecided.rs"]
mod a_tube_over_a_box_leaves_no_reading_undecided;
#[path = "fallback_rows_review_head.rs"]
mod fallback_rows_review_head;
#[path = "review_5956_delta_needle.rs"]
mod review_5956_delta_needle;
#[path = "review_5993_probe.rs"]
mod review_5993_probe;
#[path = "review_6002_needle_join.rs"]
mod review_6002_needle_join;
#[path = "review_6020_seam_probes.rs"]
mod review_6020_seam_probes;
#[path = "review_r1_roots_split.rs"]
mod review_r1_roots_split;
#[path = "small_turned_parts_are_embedded.rs"]
mod small_turned_parts_are_embedded;
#[path = "the_football_revolves.rs"]
mod the_football_revolves;

#[path = "a_ball_with_no_room_at_its_rim_refuses_typed.rs"]
mod a_ball_with_no_room_at_its_rim_refuses_typed;
#[path = "a_block_at_a_closed_rims_vertex.rs"]
mod a_block_at_a_closed_rims_vertex;
#[path = "a_booleans_searches_name_what_stands.rs"]
mod a_booleans_searches_name_what_stands;
#[path = "a_boxed_plates_volume_holds_every_members_exact_volume.rs"]
mod a_boxed_plates_volume_holds_every_members_exact_volume;
#[path = "a_corner_past_a_grooves_middle_keeps_its_side.rs"]
mod a_corner_past_a_grooves_middle_keeps_its_side;
#[path = "a_curved_pinned_wall_cut_at_its_rim_holds_its_volume.rs"]
mod a_curved_pinned_wall_cut_at_its_rim_holds_its_volume;
#[path = "a_cut_spheroids_body_is_measured.rs"]
mod a_cut_spheroids_body_is_measured;
#[path = "a_face_in_the_split_plane_goes_with_its_material_whatever_its_kind.rs"]
mod a_face_in_the_split_plane_goes_with_its_material_whatever_its_kind;
#[path = "a_fillet_along_two_crossing_cylinders_is_carved.rs"]
mod a_fillet_along_two_crossing_cylinders_is_carved;
#[path = "a_finished_body_reads_no_cover_short_of_its_points.rs"]
mod a_finished_body_reads_no_cover_short_of_its_points;
#[path = "a_flat_past_the_end_of_its_smooth_edge_is_asked_whole.rs"]
mod a_flat_past_the_end_of_its_smooth_edge_is_asked_whole;
#[path = "a_general_edge_is_judged_by_its_growth.rs"]
mod a_general_edge_is_judged_by_its_growth;
#[path = "a_loop_round_its_wall_bounds_no_chart_region.rs"]
mod a_loop_round_its_wall_bounds_no_chart_region;
#[path = "a_loops_lift_runs_through_its_poles.rs"]
mod a_loops_lift_runs_through_its_poles;
#[path = "a_lump_cut_by_a_slab_is_one_body_however_it_is_written.rs"]
mod a_lump_cut_by_a_slab_is_one_body_however_it_is_written;
#[path = "a_notch_beside_a_tangent_ruling_reads_its_run.rs"]
mod a_notch_beside_a_tangent_ruling_reads_its_run;
#[path = "a_partner_across_a_lofted_wall_is_joined_on_its_section_value.rs"]
mod a_partner_across_a_lofted_wall_is_joined_on_its_section_value;
#[path = "a_peg_in_a_two_segment_bore_moves_only_its_wall.rs"]
mod a_peg_in_a_two_segment_bore_moves_only_its_wall;
#[path = "a_pending_end_face_is_refused_as_scaffolding.rs"]
mod a_pending_end_face_is_refused_as_scaffolding;
#[path = "a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume.rs"]
mod a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume;
#[path = "a_rest_on_a_cut_in_piece_lands_on_it.rs"]
mod a_rest_on_a_cut_in_piece_lands_on_it;
#[path = "a_rest_with_an_arc_is_one_record.rs"]
mod a_rest_with_an_arc_is_one_record;
#[path = "a_ring_is_homed_beside_a_lofts_own_rim.rs"]
mod a_ring_is_homed_beside_a_lofts_own_rim;
#[path = "a_rod_through_a_lofted_wall.rs"]
mod a_rod_through_a_lofted_wall;
#[path = "a_rods_wall_at_a_node_is_read_as_a_notch.rs"]
mod a_rods_wall_at_a_node_is_read_as_a_notch;
#[path = "a_seam_that_a_join_ended_stays_listed.rs"]
mod a_seam_that_a_join_ended_stays_listed;
#[path = "a_seam_that_turns_is_two_edges.rs"]
mod a_seam_that_turns_is_two_edges;
#[path = "a_slid_extrude_is_its_prism.rs"]
mod a_slid_extrude_is_its_prism;
#[path = "a_spline_face_shows_its_inside.rs"]
mod a_spline_face_shows_its_inside;
#[path = "a_spline_on_a_leaned_wall_bounds_its_faces.rs"]
mod a_spline_on_a_leaned_wall_bounds_its_faces;
#[path = "a_station_frame_is_minted_to_its_floor.rs"]
mod a_station_frame_is_minted_to_its_floor;
#[path = "a_wall_bent_by_a_little_moves_with_its_solid.rs"]
mod a_wall_bent_by_a_little_moves_with_its_solid;
#[path = "a_wrap_is_held_to_a_minkowski_oracle.rs"]
mod a_wrap_is_held_to_a_minkowski_oracle;
#[path = "a_wrapped_loft_over_random_outlines.rs"]
mod a_wrapped_loft_over_random_outlines;
#[path = "band_face_closes.rs"]
mod band_face_closes;
#[path = "band_mixed_chain_across_a_cut.rs"]
mod band_mixed_chain_across_a_cut;
#[path = "check_1_reads_no_frame_on_a_turned_disc.rs"]
mod check_1_reads_no_frame_on_a_turned_disc;
#[path = "check_seven_over_a_box_review.rs"]
mod check_seven_over_a_box_review;
#[path = "completion_keeps_what_a_face_stores.rs"]
mod completion_keeps_what_a_face_stores;
#[path = "completion_refuses_a_stale_row.rs"]
mod completion_refuses_a_stale_row;
#[path = "review_curved_sign.rs"]
mod review_curved_sign;
#[path = "review_curved_sign_2.rs"]
mod review_curved_sign_2;
#[path = "screw_walls_cut_square.rs"]
mod screw_walls_cut_square;
#[path = "screw_walls_turned_and_bored.rs"]
mod screw_walls_turned_and_bored;
#[path = "sections_swept_along_a_screw.rs"]
mod sections_swept_along_a_screw;
#[path = "separation_reads_turned_directions.rs"]
mod separation_reads_turned_directions;
#[path = "shell_drafted_cup.rs"]
mod shell_drafted_cup;
#[path = "shell_measured_common.rs"]
mod shell_measured_common;
#[path = "shell_openings_beside_risen_walls.rs"]
mod shell_openings_beside_risen_walls;
#[path = "shell_part_rounded_prism.rs"]
mod shell_part_rounded_prism;
#[path = "shell_rounded_box.rs"]
mod shell_rounded_box;
#[path = "shell_smooth_joints.rs"]
mod shell_smooth_joints;
#[path = "the_walk_cuts_where_its_cells_read.rs"]
mod the_walk_cuts_where_its_cells_read;
#[path = "two_curved_rims_tangent_at_a_vertex_alone.rs"]
mod two_curved_rims_tangent_at_a_vertex_alone;
#[path = "two_faces_on_carriers_that_touch_glue_only_where_they_meet.rs"]
mod two_faces_on_carriers_that_touch_glue_only_where_they_meet;
#[path = "two_like_rods_record_over_a_box_as_their_members_do.rs"]
mod two_like_rods_record_over_a_box_as_their_members_do;
#[path = "two_lofts_cross_at_a_corner_edge.rs"]
mod two_lofts_cross_at_a_corner_edge;
#[path = "two_solids_apart_on_one_carrier_are_joined.rs"]
mod two_solids_apart_on_one_carrier_are_joined;
#[path = "two_walls_leaned_one_way_combine.rs"]
mod two_walls_leaned_one_way_combine;
#[path = "walls_of_one_solid_that_cross.rs"]
mod walls_of_one_solid_that_cross;

#[path = "review_pair_walk_names.rs"]
mod review_pair_walk_names;

#[path = "a_loft_whose_wall_folds_over_its_cap_is_refused.rs"]
mod a_loft_whose_wall_folds_over_its_cap_is_refused;
#[path = "a_plane_a_loft_only_touches.rs"]
mod a_plane_a_loft_only_touches;
#[path = "a_ray_beside_a_ruling_crosses_no_face_far_off_it.rs"]
mod a_ray_beside_a_ruling_crosses_no_face_far_off_it;
#[path = "a_round_result_meets_its_own_operand_again.rs"]
mod a_round_result_meets_its_own_operand_again;
#[path = "an_elbow_unites_with_what_is_cut_from_it.rs"]
mod an_elbow_unites_with_what_is_cut_from_it;
#[path = "bodies_flush_at_the_size_of_the_box.rs"]
mod bodies_flush_at_the_size_of_the_box;
#[path = "what_a_band_adds_is_read_whole.rs"]
mod what_a_band_adds_is_read_whole;
