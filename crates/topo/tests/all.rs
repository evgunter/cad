//! Aggregated integration-test binary for `topo`.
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

// The shared helper trees, named ONCE for the whole binary. This file is
// the crate root, so a plain `mod` resolves against `tests/` —
// `tests/fixture/mod.rs` — and every consumer reaches that one instance
// through `use crate::<helper>;`.
//
// `common` is the same name over a different thing: the Euler-op
// fixture family lives in the library, where this crate's own `src/`
// can name it too, and `topo::test_support` is the door the
// `test-support` feature opens onto it. The alias keeps `common::X` as
// every suite's spelling of it; a crate-root `use` is private but
// visible to descendants, which is every suite module below.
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
use topo::test_support as common;

mod dual_copies;
mod fixture;
mod probe_support;

#[path = "a_band_cut_at_its_hole_alone.rs"]
mod a_band_cut_at_its_hole_alone;
#[path = "a_bending_carrier_on_a_spline_wall_takes_the_general_lane.rs"]
mod a_bending_carrier_on_a_spline_wall_takes_the_general_lane;
#[path = "a_block_flush_on_one_whose_side_moves_certifies.rs"]
mod a_block_flush_on_one_whose_side_moves_certifies;
#[path = "a_block_resting_in_the_zero_band_unions.rs"]
mod a_block_resting_in_the_zero_band_unions;
#[path = "a_boolean_of_overlapping_solids.rs"]
mod a_boolean_of_overlapping_solids;
#[path = "a_callers_interval_is_refused_at_its_door.rs"]
mod a_callers_interval_is_refused_at_its_door;
#[path = "a_circle_no_row_holds_ends_alike_in_every_form.rs"]
mod a_circle_no_row_holds_ends_alike_in_every_form;
#[path = "a_class_across_members_is_read_in_no_order.rs"]
mod a_class_across_members_is_read_in_no_order;
#[path = "a_conic_torus_whole_and_as_tiles_spend_alike.rs"]
mod a_conic_torus_whole_and_as_tiles_spend_alike;
#[path = "a_corner_reads_only_its_own_sectors.rs"]
mod a_corner_reads_only_its_own_sectors;
#[path = "a_corrupted_row_is_never_read_as_its_carrier_off_the_face.rs"]
mod a_corrupted_row_is_never_read_as_its_carrier_off_the_face;
#[path = "a_cut_through_an_inner_corner_certifies_over_a_box.rs"]
mod a_cut_through_an_inner_corner_certifies_over_a_box;
#[path = "a_decided_overlap_decides_its_pair.rs"]
mod a_decided_overlap_decides_its_pair;
#[path = "a_definite_sign_over_a_face_is_levered_past_its_displacement_arm.rs"]
mod a_definite_sign_over_a_face_is_levered_past_its_displacement_arm;
#[path = "a_doubled_line_does_not_revert.rs"]
mod a_doubled_line_does_not_revert;
#[path = "a_dual_runs_no_row_certification_at_rest.rs"]
mod a_dual_runs_no_row_certification_at_rest;
#[path = "a_duals_boolean_and_split_read_a_needle_at_its_base.rs"]
mod a_duals_boolean_and_split_read_a_needle_at_its_base;
#[path = "a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs"]
mod a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat;
#[path = "a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs"]
mod a_face_inside_an_edges_wedge_refuses_at_tier_3_prime;
#[path = "a_figure_eight_hole_cut_through_its_pinch.rs"]
mod a_figure_eight_hole_cut_through_its_pinch;
#[path = "a_glued_class_is_read_whole.rs"]
mod a_glued_class_is_read_whole;
#[path = "a_keel_on_the_floor_subtracts_as_a_slit.rs"]
mod a_keel_on_the_floor_subtracts_as_a_slit;
#[path = "a_keel_wrapped_at_both_ends_splits_as_a_ring.rs"]
mod a_keel_wrapped_at_both_ends_splits_as_a_ring;
#[path = "a_plane_through_a_spline_walls_pole_splits_it.rs"]
mod a_plane_through_a_spline_walls_pole_splits_it;
#[path = "a_recorded_point_is_read_for_sides.rs"]
mod a_recorded_point_is_read_for_sides;
#[path = "a_rim_moved_down_a_chain_keeps_its_arm.rs"]
mod a_rim_moved_down_a_chain_keeps_its_arm;
#[path = "a_rim_that_comes_back_over_its_run.rs"]
mod a_rim_that_comes_back_over_its_run;
#[path = "a_run_out_along_two_edges_and_back_along_one_chord_builds.rs"]
mod a_run_out_along_two_edges_and_back_along_one_chord_builds;
#[path = "a_run_past_a_slit_of_its_own_operand_takes_the_ties_order.rs"]
mod a_run_past_a_slit_of_its_own_operand_takes_the_ties_order;
#[path = "a_short_side_in_the_plane_says_nothing_of_its_corner.rs"]
mod a_short_side_in_the_plane_says_nothing_of_its_corner;
#[path = "a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it.rs"]
mod a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it;
#[path = "a_shown_miss_holds_at_every_corner_of_the_box.rs"]
mod a_shown_miss_holds_at_every_corner_of_the_box;
#[path = "a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs"]
mod a_slit_tip_at_a_cone_apex_reads_its_full_turn;
#[path = "a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs"]
mod a_sliver_whose_wall_closes_a_lens_at_one_vertex;
#[path = "a_solid_whose_faces_meet_themselves_is_cut_and_stood_on.rs"]
mod a_solid_whose_faces_meet_themselves_is_cut_and_stood_on;
#[path = "a_spline_faces_stated_image_ends_by_its_carriers_incidence.rs"]
mod a_spline_faces_stated_image_ends_by_its_carriers_incidence;
#[path = "a_spline_walls_volume_holds_at_every_degree.rs"]
mod a_spline_walls_volume_holds_at_every_degree;
#[path = "a_split_along_a_reflex_corners_side_ties_at_the_bands_edge.rs"]
mod a_split_along_a_reflex_corners_side_ties_at_the_bands_edge;
#[path = "a_split_along_an_edge_copies_it_onto_both_sides.rs"]
mod a_split_along_an_edge_copies_it_onto_both_sides;
#[path = "a_split_past_a_cut_certifies_over_the_height_of_its_plane.rs"]
mod a_split_past_a_cut_certifies_over_the_height_of_its_plane;
#[path = "a_station_is_placed_on_its_own_sheet.rs"]
mod a_station_is_placed_on_its_own_sheet;
#[path = "a_strip_cut_narrow_beside_a_wall_builds.rs"]
mod a_strip_cut_narrow_beside_a_wall_builds;
#[path = "a_thin_faces_middle_is_read_as_its_strip.rs"]
mod a_thin_faces_middle_is_read_as_its_strip;
#[path = "a_trace_reads_a_piece_against_its_carrier.rs"]
mod a_trace_reads_a_piece_against_its_carrier;
#[path = "a_verdict_moves_only_the_faces_it_read.rs"]
mod a_verdict_moves_only_the_faces_it_read;
#[path = "a_wall_torn_at_its_seam_by_its_weights.rs"]
mod a_wall_torn_at_its_seam_by_its_weights;
#[path = "a_zero_vertex_pair_keeps_the_kept_sides_point.rs"]
mod a_zero_vertex_pair_keeps_the_kept_sides_point;
#[path = "an_aimed_ray_beside_a_boxed_cylinders_moving_rim.rs"]
mod an_aimed_ray_beside_a_boxed_cylinders_moving_rim;
#[path = "an_off_iso_straight_edge_takes_its_general_row.rs"]
mod an_off_iso_straight_edge_takes_its_general_row;
#[path = "an_operand_with_no_solid.rs"]
mod an_operand_with_no_solid;
#[path = "analytic_rung3_at_rest.rs"]
mod analytic_rung3_at_rest;
#[path = "at_rest_pcurve_rows.rs"]
mod at_rest_pcurve_rows;
#[path = "bool4_material_containment.rs"]
mod bool4_material_containment;
#[path = "bool4r1_probes.rs"]
mod bool4r1_probes;
#[path = "bool4r2_base_probe.rs"]
mod bool4r2_base_probe;
#[path = "bool4r2_probes.rs"]
mod bool4r2_probes;
#[path = "boolean_covered.rs"]
mod boolean_covered;
#[path = "boolean_pinch_copies.rs"]
mod boolean_pinch_copies;
#[path = "box_with_hole.rs"]
mod box_with_hole;
#[path = "boxed_revolved_bodies_read_what_their_members_read.rs"]
mod boxed_revolved_bodies_read_what_their_members_read;
#[path = "carried_citations_past_index_zero.rs"]
mod carried_citations_past_index_zero;
#[path = "carried_vertex_pairs_share_a_key.rs"]
mod carried_vertex_pairs_share_a_key;
#[path = "cell_pair_records.rs"]
mod cell_pair_records;
#[path = "census_g2_carrier.rs"]
mod census_g2_carrier;
#[path = "census_records_what_it_decides.rs"]
mod census_records_what_it_decides;
#[path = "census_words.rs"]
mod census_words;
#[path = "clearance_windows_on_a_spline_chart.rs"]
mod clearance_windows_on_a_spline_chart;
#[path = "coincident_line_wedges.rs"]
mod coincident_line_wedges;
#[path = "cone_apex_cap_body.rs"]
mod cone_apex_cap_body;
#[path = "cone_apex_sector_joints.rs"]
mod cone_apex_sector_joints;
#[path = "contact12_crossing_cuts.rs"]
mod contact12_crossing_cuts;
#[path = "contact1_touch_cones.rs"]
mod contact1_touch_cones;
#[path = "contact5_gate_and_beam.rs"]
mod contact5_gate_and_beam;
#[path = "contact7_touch_sweeps.rs"]
mod contact7_touch_sweeps;
#[path = "contact8_dangling_seam.rs"]
mod contact8_dangling_seam;
#[path = "contact9_side_codes.rs"]
mod contact9_side_codes;
#[path = "contained_flush_witness.rs"]
mod contained_flush_witness;
#[path = "corner_table.rs"]
mod corner_table;
#[path = "cube_by_hand.rs"]
mod cube_by_hand;
#[path = "cube_doors_agree.rs"]
mod cube_doors_agree;
#[path = "display_contract.rs"]
mod display_contract;
#[path = "edge_meeting_ray_probes.rs"]
mod edge_meeting_ray_probes;
#[path = "euler_site_pcurve_rows.rs"]
mod euler_site_pcurve_rows;
#[path = "every_measurement_name_takes_a_finished_body.rs"]
mod every_measurement_name_takes_a_finished_body;
#[path = "fused_into_live_cells.rs"]
mod fused_into_live_cells;
#[path = "gate_reads_coincident_wedges.rs"]
mod gate_reads_coincident_wedges;
#[path = "geometric_cube.rs"]
mod geometric_cube;
#[path = "graft_disjoint.rs"]
mod graft_disjoint;
#[path = "h14_census_deferrals.rs"]
mod h14_census_deferrals;
#[path = "hollow_island.rs"]
mod hollow_island;
#[path = "inside_out_operand.rs"]
mod inside_out_operand;
#[path = "interval_body.rs"]
mod interval_body;
#[path = "issue86_double_subtract.rs"]
mod issue86_double_subtract;
#[path = "issue93_nested_islands.rs"]
mod issue93_nested_islands;
#[path = "join1_r2_topo_probes.rs"]
mod join1_r2_topo_probes;
#[path = "join_star_fixture.rs"]
mod join_star_fixture;
#[path = "join_whole_orbit_rows.rs"]
mod join_whole_orbit_rows;
#[path = "long_edges_on_one_line.rs"]
mod long_edges_on_one_line;
#[path = "loop_reparenting_pcurve_rows.rs"]
mod loop_reparenting_pcurve_rows;
#[path = "m3_pr1_surgery.rs"]
mod m3_pr1_surgery;
#[path = "m3_pr2_reduce.rs"]
mod m3_pr2_reduce;
#[path = "m3_pr3_split.rs"]
mod m3_pr3_split;
#[path = "m3_pr4_boolean.rs"]
mod m3_pr4_boolean;
#[path = "m3_pr5_boolean_ops.rs"]
mod m3_pr5_boolean_ops;
#[path = "m3_pr6_saddle.rs"]
mod m3_pr6_saddle;
#[path = "m3_pr6_tier3prime.rs"]
mod m3_pr6_tier3prime;
#[path = "m4_pr2_transform.rs"]
mod m4_pr2_transform;
#[path = "m4_remint_transform.rs"]
mod m4_remint_transform;
#[path = "m5_pr7_split_meter.rs"]
mod m5_pr7_split_meter;
#[path = "m5_pr8_bvh_diff.rs"]
mod m5_pr8_bvh_diff;
#[path = "m6_2_fitted_at_rest.rs"]
mod m6_2_fitted_at_rest;
#[path = "m6_3_chart_completion.rs"]
mod m6_3_chart_completion;
#[path = "m9_1_contact_vocabulary.rs"]
mod m9_1_contact_vocabulary;
#[path = "m9_2_census_door.rs"]
mod m9_2_census_door;
#[path = "m9_2b_r2_probes.rs"]
mod m9_2b_r2_probes;
#[path = "m9_c1_r1_probes.rs"]
mod m9_c1_r1_probes;
#[path = "m9_c1_rest_face_rung.rs"]
mod m9_c1_rest_face_rung;
#[path = "mate4a_ef_bound_rung.rs"]
mod mate4a_ef_bound_rung;
#[path = "mate5_cyl_eps_rung.rs"]
mod mate5_cyl_eps_rung;
#[path = "mate8_witness_schedule.rs"]
mod mate8_witness_schedule;
#[path = "mate9_crossing_rung.rs"]
mod mate9_crossing_rung;
#[path = "merge_skip.rs"]
mod merge_skip;
#[path = "mesh12_parse_vs_certification.rs"]
mod mesh12_parse_vs_certification;
#[path = "missed_ray_side.rs"]
mod missed_ray_side;
#[path = "narrow_needle_containment.rs"]
mod narrow_needle_containment;
#[path = "needle_cavity_probe.rs"]
mod needle_cavity_probe;
#[path = "neighbours_across_a_closed_edge.rs"]
mod neighbours_across_a_closed_edge;
#[path = "ngon_prism_offset_scaling.rs"]
mod ngon_prism_offset_scaling;
#[path = "offset_a_corner_kiss.rs"]
mod offset_a_corner_kiss;
#[path = "offset_doors_read_charts_not_material.rs"]
mod offset_doors_read_charts_not_material;
#[path = "on_verdict.rs"]
mod on_verdict;
#[path = "one_record_carry.rs"]
mod one_record_carry;
#[path = "pcurve_door_refusals.rs"]
mod pcurve_door_refusals;
#[path = "projected_row_chart_box.rs"]
mod projected_row_chart_box;
#[path = "props_sphere_cap_door.rs"]
mod props_sphere_cap_door;
#[path = "r1_lane1_bracket_read_census.rs"]
mod r1_lane1_bracket_read_census;
#[path = "r1_mate4a_probes.rs"]
mod r1_mate4a_probes;
#[path = "r1_mate5_probe.rs"]
mod r1_mate5_probe;
#[path = "r1_mate8_decomp_probe.rs"]
mod r1_mate8_decomp_probe;
#[path = "r1_mate8_probes.rs"]
mod r1_mate8_probes;
#[path = "r2_probes.rs"]
mod r2_probes;
#[path = "readback_sense_kind.rs"]
mod readback_sense_kind;
#[path = "records_cite_their_decision.rs"]
mod records_cite_their_decision;
#[path = "result_gate_sites.rs"]
mod result_gate_sites;
#[path = "review_4996_carry_probes.rs"]
mod review_4996_carry_probes;
#[path = "review_4996_r2_probes.rs"]
mod review_4996_r2_probes;
#[path = "review_census_fixpass_probes.rs"]
mod review_census_fixpass_probes;
#[path = "review_census_r2_probes.rs"]
mod review_census_r2_probes;
#[path = "review_cleave_farplane.rs"]
mod review_cleave_farplane;
#[path = "review_cleave_nurbs_lane.rs"]
mod review_cleave_nurbs_lane;
#[path = "review_intent_census_r1_probes.rs"]
mod review_intent_census_r1_probes;
#[path = "review_m1_pr5.rs"]
mod review_m1_pr5;
#[path = "review_m2_pr3.rs"]
mod review_m2_pr3;
#[path = "review_m2_pr7.rs"]
mod review_m2_pr7;
#[path = "review_m3_pr1.rs"]
mod review_m3_pr1;
#[path = "review_m3_pr2.rs"]
mod review_m3_pr2;
#[path = "review_m3_pr3_bob.rs"]
mod review_m3_pr3_bob;
#[path = "review_m3_pr3_consumer.rs"]
mod review_m3_pr3_consumer;
#[path = "review_m3_pr3_order.rs"]
mod review_m3_pr3_order;
#[path = "review_m3_pr3_pil.rs"]
mod review_m3_pr3_pil;
#[path = "review_m3_pr3_rings.rs"]
mod review_m3_pr3_rings;
#[path = "review_m3_pr4.rs"]
mod review_m3_pr4;
#[path = "review_m3_pr5.rs"]
mod review_m3_pr5;
#[path = "review_m3_pr55.rs"]
mod review_m3_pr55;
#[path = "review_m3_pr6.rs"]
mod review_m3_pr6;
#[path = "review_m4_pr2_transform.rs"]
mod review_m4_pr2_transform;
#[path = "review_m6_2_probes.rs"]
mod review_m6_2_probes;
#[path = "review_m9_1_probes.rs"]
mod review_m9_1_probes;
#[path = "review_m9_1_r2_probes.rs"]
mod review_m9_1_r2_probes;
#[path = "review_mate4a_r2_probes.rs"]
mod review_mate4a_r2_probes;
#[path = "review_mate9_r1_probes.rs"]
mod review_mate9_r1_probes;
#[path = "review_mate9_r2_probes.rs"]
mod review_mate9_r2_probes;
#[path = "review_s6_probe.rs"]
mod review_s6_probe;
#[path = "review_ssiflat_r1_probes.rs"]
mod review_ssiflat_r1_probes;
#[path = "review_ssiflat_r2_probes.rs"]
mod review_ssiflat_r2_probes;
#[path = "rigid_map_near_eps_approx.rs"]
mod rigid_map_near_eps_approx;
#[path = "rigid_map_near_eps_plane_nurbs.rs"]
mod rigid_map_near_eps_plane_nurbs;
#[path = "rim_dim_boolean_twins.rs"]
mod rim_dim_boolean_twins;
#[path = "rim_dim_review_probes.rs"]
mod rim_dim_review_probes;
#[path = "shell_operand_gate.rs"]
mod shell_operand_gate;
#[path = "shell_role_reader.rs"]
mod shell_role_reader;
#[path = "shell_roles.rs"]
mod shell_roles;
#[path = "shell_tolerance_chain.rs"]
mod shell_tolerance_chain;
#[path = "shell_winding.rs"]
mod shell_winding;
#[path = "site_mint_scaling.rs"]
mod site_mint_scaling;
#[path = "sliver_shell_role.rs"]
mod sliver_shell_role;
#[path = "solid_separation.rs"]
mod solid_separation;
#[path = "sphere_twin_rows_interval.rs"]
mod sphere_twin_rows_interval;
#[path = "split_edge_pcurve_rows.rs"]
mod split_edge_pcurve_rows;
#[path = "split_gate_per_face.rs"]
mod split_gate_per_face;
#[path = "split_operand_gate.rs"]
mod split_operand_gate;
#[path = "stated_general_image_mint.rs"]
mod stated_general_image_mint;
#[path = "surgery_carries_records.rs"]
mod surgery_carries_records;
#[path = "the_given_channel_is_the_nary_doors_own.rs"]
mod the_given_channel_is_the_nary_doors_own;
#[path = "two_long_tops_beside_a_wall.rs"]
mod two_long_tops_beside_a_wall;
#[path = "two_solids_crossing_at_a_point_are_read_from_every_cell_there.rs"]
mod two_solids_crossing_at_a_point_are_read_from_every_cell_there;
#[path = "two_solids_whose_material_overlaps.rs"]
mod two_solids_whose_material_overlaps;
#[path = "union_flush_onto_edge_contact.rs"]
mod union_flush_onto_edge_contact;
#[path = "vertex_on_edge_records.rs"]
mod vertex_on_edge_records;
#[path = "void_door.rs"]
mod void_door;
#[path = "wedge_flush_on_a_block_top.rs"]
mod wedge_flush_on_a_block_top;
#[path = "wedge_flush_review_probes.rs"]
mod wedge_flush_review_probes;

test_utils::every_suite_file_is_aggregated!();
#[path = "f7d_delta_probes.rs"]
mod f7d_delta_probes;
#[path = "fuzz_ops_along_one_line.rs"]
mod fuzz_ops_along_one_line;
#[path = "probe_census.rs"]
mod probe_census;
#[path = "probe_s5_sectors.rs"]
mod probe_s5_sectors;
#[path = "review_f7_pole_r1_probes.rs"]
mod review_f7_pole_r1_probes;
#[path = "verbs_cylsph_tangent_residuals.rs"]
mod verbs_cylsph_tangent_residuals;
#[path = "verbs_f7_collinear_seam.rs"]
mod verbs_f7_collinear_seam;
#[path = "verbs_f7_r2_probes.rs"]
mod verbs_f7_r2_probes;

#[path = "rim_of.rs"]
mod rim_of;

#[path = "rim_of_r1_probes.rs"]
mod rim_of_r1_probes;

#[path = "r2_rim_probes.rs"]
mod r2_rim_probes;

#[path = "lane0_r2_probes.rs"]
mod lane0_r2_probes;
#[path = "lane2_r2_probes.rs"]
mod lane2_r2_probes;
#[path = "replace_face_band_probes.rs"]
mod replace_face_band_probes;

#[path = "a_boxed_rod_on_a_plane_touches_at_sym.rs"]
mod a_boxed_rod_on_a_plane_touches_at_sym;
#[path = "a_corner_flat_at_its_short_bounds.rs"]
mod a_corner_flat_at_its_short_bounds;
#[path = "a_face_across_its_walls_seam_at_rest.rs"]
mod a_face_across_its_walls_seam_at_rest;
#[path = "a_face_across_its_walls_seam_is_embedded.rs"]
mod a_face_across_its_walls_seam_is_embedded;
#[path = "a_fused_tip_rests_on_a_face_its_seam_leaves_alone.rs"]
mod a_fused_tip_rests_on_a_face_its_seam_leaves_alone;
#[path = "a_gap_in_band_is_not_shown_apart.rs"]
mod a_gap_in_band_is_not_shown_apart;
#[path = "a_gather_carries_its_finished_members_verdicts.rs"]
mod a_gather_carries_its_finished_members_verdicts;
#[path = "a_leafs_take_relogs_what_its_finish_records.rs"]
mod a_leafs_take_relogs_what_its_finish_records;
#[path = "a_links_least_covers_a_root_its_box_gives_no_place.rs"]
mod a_links_least_covers_a_root_its_box_gives_no_place;
#[path = "a_meridian_witness_contradicts_only_off_its_locus.rs"]
mod a_meridian_witness_contradicts_only_off_its_locus;
#[path = "a_reflex_corner_pierced_through_a_plate.rs"]
mod a_reflex_corner_pierced_through_a_plate;
#[path = "a_rest_is_one_record_however_many_segments.rs"]
mod a_rest_is_one_record_however_many_segments;
#[path = "a_ring_crossed_along_its_line_places_its_germs_apart.rs"]
mod a_ring_crossed_along_its_line_places_its_germs_apart;
#[path = "a_ring_crossed_at_its_vertices_is_divided_or_refused.rs"]
mod a_ring_crossed_at_its_vertices_is_divided_or_refused;
#[path = "a_scheduled_ray_set_aside_leaves_nothing_on_the_record.rs"]
mod a_scheduled_ray_set_aside_leaves_nothing_on_the_record;
#[path = "a_seamless_pipe_cut_by_an_oblique_plane_measures.rs"]
mod a_seamless_pipe_cut_by_an_oblique_plane_measures;
#[path = "a_seamless_spline_tube_reads_its_sense.rs"]
mod a_seamless_spline_tube_reads_its_sense;
#[path = "a_turned_side_leaves_another_record.rs"]
mod a_turned_side_leaves_another_record;
#[path = "a_vertex_read_again_classes_every_edge.rs"]
mod a_vertex_read_again_classes_every_edge;
#[path = "a_vertex_read_by_two_sector_passes.rs"]
mod a_vertex_read_by_two_sector_passes;
#[path = "a_vertex_through_a_declared_seat.rs"]
mod a_vertex_through_a_declared_seat;
#[path = "a_whole_spiric_oval_bounds_its_mirror_torus.rs"]
mod a_whole_spiric_oval_bounds_its_mirror_torus;
#[path = "a_whole_villarceau_circle_bounds_a_torus_face.rs"]
mod a_whole_villarceau_circle_bounds_a_torus_face;
#[path = "a_widened_rotation_moves_a_body.rs"]
mod a_widened_rotation_moves_a_body;
#[path = "an_all_pending_cube_at_public_doors.rs"]
mod an_all_pending_cube_at_public_doors;
#[path = "certified_enclosure_impl_census.rs"]
mod certified_enclosure_impl_census;
#[path = "check_12_is_what_the_merge_leaves.rs"]
mod check_12_is_what_the_merge_leaves;
#[path = "cleave_mint_doors.rs"]
mod cleave_mint_doors;
#[path = "divided_cell_carry.rs"]
mod divided_cell_carry;
#[path = "glue_where_faces_meet.rs"]
mod glue_where_faces_meet;
#[path = "holes_meeting_at_a_vertex.rs"]
mod holes_meeting_at_a_vertex;
#[path = "offer_keys_read_a_results_findings.rs"]
mod offer_keys_read_a_results_findings;
#[path = "pierce_strut_at_a_pinch.rs"]
mod pierce_strut_at_a_pinch;
#[path = "review_4694_carry_probes.rs"]
mod review_4694_carry_probes;
#[path = "review_4730_divided_carry_probes.rs"]
mod review_4730_divided_carry_probes;
#[path = "review_4740_r1_probes.rs"]
mod review_4740_r1_probes;
#[path = "review_cleave_mint_doors.rs"]
mod review_cleave_mint_doors;
#[path = "review_pinch_corner_split.rs"]
mod review_pinch_corner_split;
#[path = "spline_reanchor_rows.rs"]
mod spline_reanchor_rows;
#[path = "split_along_a_pinch_face.rs"]
mod split_along_a_pinch_face;
#[path = "split_tangent_edge.rs"]
mod split_tangent_edge;
#[path = "split_through_a_union_pinch.rs"]
mod split_through_a_union_pinch;
#[path = "split_through_an_apex.rs"]
mod split_through_an_apex;
#[path = "tangent_touch_reads_the_signed_separation.rs"]
mod tangent_touch_reads_the_signed_separation;
#[path = "the_fin_crown_winds_as_a_solid.rs"]
mod the_fin_crown_winds_as_a_solid;
#[path = "the_gate_confirms_every_record.rs"]
mod the_gate_confirms_every_record;
#[path = "the_offset_door_reads_a_far_spline_pair_about_its_own_point.rs"]
mod the_offset_door_reads_a_far_spline_pair_about_its_own_point;
#[path = "the_offset_door_sections_a_cone_with_a_coaxial_sphere_or_torus.rs"]
mod the_offset_door_sections_a_cone_with_a_coaxial_sphere_or_torus;
#[path = "the_placed_boolean_door_is_the_pair_door.rs"]
mod the_placed_boolean_door_is_the_pair_door;
#[path = "the_rest_of_a_closed_surface_is_no_chart_region.rs"]
mod the_rest_of_a_closed_surface_is_no_chart_region;
#[path = "three_solids_on_one_line.rs"]
mod three_solids_on_one_line;
#[path = "two_copies_filling_one_volume.rs"]
mod two_copies_filling_one_volume;

#[path = "a_result_meets_its_own_operand_again.rs"]
mod a_result_meets_its_own_operand_again;
#[path = "review_pair_walk.rs"]
mod review_pair_walk;
