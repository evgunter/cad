//! Aggregated integration-test binary for `editor-core`.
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
// `tests/corpus/mod.rs` and `tests/fixture/mod.rs` — and every consumer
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
mod blocks;
mod corpus;
mod fixture;
// The wire-surgery helper, editor-core's alone — `tests/fixture/` and
// `tests/corpus/` are symlinked into `crates/viewer/tests/`, and this
// one is not, because its subject is `serde_json`.
mod wire;

#[path = "a_ball_sunk_in_a_block_certifies_over_its_height_interval.rs"]
mod a_ball_sunk_in_a_block_certifies_over_its_height_interval;
#[path = "a_barrel_on_a_shaft_certifies_over_its_height_in_a_block_interval.rs"]
mod a_barrel_on_a_shaft_certifies_over_its_height_in_a_block_interval;
#[path = "a_bell_on_a_rod_interval.rs"]
mod a_bell_on_a_rod_interval;
#[path = "a_blend_over_an_assembly_is_each_pieces_blend.rs"]
mod a_blend_over_an_assembly_is_each_pieces_blend;
#[path = "a_blend_refusal_names_its_edge.rs"]
mod a_blend_refusal_names_its_edge;
#[path = "a_blends_remedy_is_one_that_works.rs"]
mod a_blends_remedy_is_one_that_works;
#[path = "a_blends_remedy_reviewed.rs"]
mod a_blends_remedy_reviewed;
#[path = "a_block_beside_a_rod_interval.rs"]
mod a_block_beside_a_rod_interval;
#[path = "a_bore_taken_alone_is_smooth_at_its_seams_interval.rs"]
mod a_bore_taken_alone_is_smooth_at_its_seams_interval;
#[path = "a_boxed_lofts_copies_census_as_at_the_nominal.rs"]
mod a_boxed_lofts_copies_census_as_at_the_nominal;
#[path = "a_bridges_minted_edges_meeting_is_quiet.rs"]
mod a_bridges_minted_edges_meeting_is_quiet;
#[path = "a_buried_body_violates_a_clearance_interval.rs"]
mod a_buried_body_violates_a_clearance_interval;
#[path = "a_capped_node_is_asked_again.rs"]
mod a_capped_node_is_asked_again;
#[path = "a_census_row_is_among_the_values_coincidences.rs"]
mod a_census_row_is_among_the_values_coincidences;
#[path = "a_check_carries_the_assertion_that_quiets_it.rs"]
mod a_check_carries_the_assertion_that_quiets_it;
#[path = "a_chord_that_runs_on_along_an_edge_is_a_chord.rs"]
mod a_chord_that_runs_on_along_an_edge_is_a_chord;
#[path = "a_containment_ray_set_aside_over_a_box_leaves_no_record.rs"]
mod a_containment_ray_set_aside_over_a_box_leaves_no_record;
#[path = "a_corner_divided_by_a_line_that_ends_at_it.rs"]
mod a_corner_divided_by_a_line_that_ends_at_it;
#[path = "a_corner_rounded_to_a_tolerance_certifies_over_its_box.rs"]
mod a_corner_rounded_to_a_tolerance_certifies_over_its_box;
#[path = "a_cut_by_an_assembly_names_each_box_where_it_cut.rs"]
mod a_cut_by_an_assembly_names_each_box_where_it_cut;
#[path = "a_cut_makes_a_finer_pose.rs"]
mod a_cut_makes_a_finer_pose;
#[path = "a_divided_thing_leaves_its_name.rs"]
mod a_divided_thing_leaves_its_name;
#[path = "a_document_sweeps_along_a_screw.rs"]
mod a_document_sweeps_along_a_screw;
#[path = "a_document_sweeps_along_its_path.rs"]
mod a_document_sweeps_along_its_path;
#[path = "a_door_reads_what_it_made.rs"]
mod a_door_reads_what_it_made;
#[path = "a_driven_leaf_holds_its_members_wall_normals.rs"]
mod a_driven_leaf_holds_its_members_wall_normals;
#[path = "a_dual_builds_gate_refuses_where_its_record_does.rs"]
mod a_dual_builds_gate_refuses_where_its_record_does;
#[path = "a_dual_corpus_copies_out_to_its_plain_build.rs"]
mod a_dual_corpus_copies_out_to_its_plain_build;
#[path = "a_dual_is_bound_to_its_build_of_record.rs"]
mod a_dual_is_bound_to_its_build_of_record;
#[path = "a_dual_stores_a_searched_crossing_as_its_record_does.rs"]
mod a_dual_stores_a_searched_crossing_as_its_record_does;
#[path = "a_failure_is_one_value.rs"]
mod a_failure_is_one_value;
#[path = "a_flared_rod_certifies_over_a_box_on_its_radius.rs"]
mod a_flared_rod_certifies_over_a_box_on_its_radius;
#[path = "a_flush_pair_unions_over_a_box_interval.rs"]
mod a_flush_pair_unions_over_a_box_interval;
#[path = "a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval.rs"]
mod a_flush_union_certifies_over_a_corner_moving_along_its_edge_interval;
#[path = "a_gap_held_at_nought_between_cells_that_touch_certifies_interval.rs"]
mod a_gap_held_at_nought_between_cells_that_touch_certifies_interval;
#[path = "a_gap_of_two_edges_covers_every_member_of_its_box.rs"]
mod a_gap_of_two_edges_covers_every_member_of_its_box;
#[path = "a_gather_carries_its_finished_members.rs"]
mod a_gather_carries_its_finished_members;
#[path = "a_gather_records_its_gate_once_at_every_taker.rs"]
mod a_gather_records_its_gate_once_at_every_taker;
#[path = "a_groove_that_reaches_a_pockets_floor_names.rs"]
mod a_groove_that_reaches_a_pockets_floor_names;
#[path = "a_half_ball_on_a_rod_certifies_interval.rs"]
mod a_half_ball_on_a_rod_certifies_interval;
#[path = "a_keel_on_the_floor_names_its_two_edges.rs"]
mod a_keel_on_the_floor_names_its_two_edges;
#[path = "a_node_failure_carries_its_site.rs"]
mod a_node_failure_carries_its_site;
#[path = "a_node_starts_once_what_it_reads_has_settled.rs"]
mod a_node_starts_once_what_it_reads_has_settled;
#[path = "a_notch_that_touches_a_top_names_in_every_order.rs"]
mod a_notch_that_touches_a_top_names_in_every_order;
#[path = "a_part_is_built_at_its_own_values_whatever_the_box.rs"]
mod a_part_is_built_at_its_own_values_whatever_the_box;
#[path = "a_parted_merge_names_each_half.rs"]
mod a_parted_merge_names_each_half;
#[path = "a_path_node.rs"]
mod a_path_node;
#[path = "a_pin_in_a_ring_certifies_over_a_box.rs"]
mod a_pin_in_a_ring_certifies_over_a_box;
#[path = "a_pipes_end_loops_revolve_into_an_elbow.rs"]
mod a_pipes_end_loops_revolve_into_an_elbow;
#[path = "a_plug_flush_with_a_plate_is_named_for_both.rs"]
mod a_plug_flush_with_a_plate_is_named_for_both;
#[path = "a_post_across_a_balls_rims_names_in_every_order.rs"]
mod a_post_across_a_balls_rims_names_in_every_order;
#[path = "a_post_as_wide_as_the_bore_it_crosses.rs"]
mod a_post_as_wide_as_the_bore_it_crosses;
#[path = "a_profile_holds_its_faces_own_loop.rs"]
mod a_profile_holds_its_faces_own_loop;
#[path = "a_profile_of_several_regions.rs"]
mod a_profile_of_several_regions;
#[path = "a_readers_log_follows_from_what_it_reads.rs"]
mod a_readers_log_follows_from_what_it_reads;
#[path = "a_reference_lost_by_a_boxs_width_splits_the_leaf_interval.rs"]
mod a_reference_lost_by_a_boxs_width_splits_the_leaf_interval;
#[path = "a_rerun_asks_again_only_what_changed.rs"]
mod a_rerun_asks_again_only_what_changed;
#[path = "a_rod_cut_on_a_slant_and_reunited_leaves_nothing_undecided.rs"]
mod a_rod_cut_on_a_slant_and_reunited_leaves_nothing_undecided;
#[path = "a_round_ellipses_circle_answers_for_its_zero.rs"]
mod a_round_ellipses_circle_answers_for_its_zero;
#[path = "a_run_over_a_memo_is_the_run_from_nothing.rs"]
mod a_run_over_a_memo_is_the_run_from_nothing;
#[path = "a_selection_by_offset_reads_every_point.rs"]
mod a_selection_by_offset_reads_every_point;
#[path = "a_shell_certifies_over_a_box.rs"]
mod a_shell_certifies_over_a_box;
#[path = "a_shell_says_how_its_walls_end.rs"]
mod a_shell_says_how_its_walls_end;
#[path = "a_side_read_past_an_edge_in_band_certifies_interval.rs"]
mod a_side_read_past_an_edge_in_band_certifies_interval;
#[path = "a_size_is_followed_as_a_definition.rs"]
mod a_size_is_followed_as_a_definition;
#[path = "a_sweep_follows_a_path_whose_joints_are_checked.rs"]
mod a_sweep_follows_a_path_whose_joints_are_checked;
#[path = "a_symbolic_nodes_key_is_its_expression_and_its_number.rs"]
mod a_symbolic_nodes_key_is_its_expression_and_its_number;
#[path = "a_tangent_arc_whose_radius_has_a_tolerance_builds_over_its_box.rs"]
mod a_tangent_arc_whose_radius_has_a_tolerance_builds_over_its_box;
#[path = "a_threads_size_is_a_row_of_its_table.rs"]
mod a_threads_size_is_a_row_of_its_table;
#[path = "a_tilted_cut_is_read_through_the_door_interval.rs"]
mod a_tilted_cut_is_read_through_the_door_interval;
#[path = "a_tilted_cut_with_a_pocket_parts_nowhere.rs"]
mod a_tilted_cut_with_a_pocket_parts_nowhere;
#[path = "a_touch_beside_a_glued_ruling_certifies_interval.rs"]
mod a_touch_beside_a_glued_ruling_certifies_interval;
#[path = "a_turned_discs_union_refuses_on_the_widened_copy.rs"]
mod a_turned_discs_union_refuses_on_the_widened_copy;
#[path = "a_vertexs_gap_from_an_edge_covers_every_member_of_its_box.rs"]
mod a_vertexs_gap_from_an_edge_covers_every_member_of_its_box;
#[path = "a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval.rs"]
mod a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval;
#[path = "a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval.rs"]
mod a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval;
#[path = "aligned_overlap_quiets.rs"]
mod aligned_overlap_quiets;
#[path = "an_evaluation_reports_the_factor_it_needed.rs"]
mod an_evaluation_reports_the_factor_it_needed;
#[path = "an_offset_agrees_with_points_of_the_entity.rs"]
mod an_offset_agrees_with_points_of_the_entity;
#[path = "an_operation_belongs_to_what_it_reads.rs"]
mod an_operation_belongs_to_what_it_reads;
#[path = "asm1_identity_pins.rs"]
mod asm1_identity_pins;
#[path = "asm2a_instantiate.rs"]
mod asm2a_instantiate;
#[path = "asm2b_multisolid.rs"]
mod asm2b_multisolid;
#[path = "asm4_split_inline.rs"]
mod asm4_split_inline;
#[path = "asm_parent_held_names.rs"]
mod asm_parent_held_names;
#[path = "asm_r2a_mate_solve.rs"]
mod asm_r2a_mate_solve;
#[path = "asm_r2a_mate_wire.rs"]
mod asm_r2a_mate_wire;
#[path = "asm_r2b_assembly.rs"]
mod asm_r2b_assembly;
#[path = "asm_r2b_interface_wire.rs"]
mod asm_r2b_interface_wire;
#[path = "asm_upd_pin_update.rs"]
mod asm_upd_pin_update;
#[path = "assemble_one_local_battery.rs"]
mod assemble_one_local_battery;
#[path = "atrest_carried_coincidence.rs"]
mod atrest_carried_coincidence;
#[path = "atrest_operation_rows_quiet.rs"]
mod atrest_operation_rows_quiet;
#[path = "band_closed_mixed_chain_names.rs"]
mod band_closed_mixed_chain_names;
#[path = "band_joined_rim_names.rs"]
mod band_joined_rim_names;
#[path = "band_mixed_corner_names.rs"]
mod band_mixed_corner_names;
#[path = "band_planar_cut_off_names.rs"]
mod band_planar_cut_off_names;
#[path = "band_planar_mitre_names.rs"]
mod band_planar_mitre_names;
#[path = "band_round_turn_names.rs"]
mod band_round_turn_names;
#[path = "band_run_wall_names.rs"]
mod band_run_wall_names;
#[path = "binder_split_halves.rs"]
mod binder_split_halves;
#[path = "blend5_r1_probes.rs"]
mod blend5_r1_probes;
#[path = "blend5_r2_probes.rs"]
mod blend5_r2_probes;
#[path = "blend5_rim_support.rs"]
mod blend5_rim_support;
#[path = "blend5_rim_support_wire.rs"]
mod blend5_rim_support_wire;
#[path = "blend_carries_contacts.rs"]
mod blend_carries_contacts;
#[path = "blend_dual_sensitivity.rs"]
mod blend_dual_sensitivity;
#[path = "bool12r2_ec_probe.rs"]
mod bool12r2_ec_probe;
#[path = "bool13_r1_probes.rs"]
mod bool13_r1_probes;
#[path = "bool13r2_probes.rs"]
mod bool13r2_probes;
#[path = "boolean_op_wire.rs"]
mod boolean_op_wire;
#[path = "boss_flush_offer.rs"]
mod boss_flush_offer;
#[path = "bound_shape_door.rs"]
mod bound_shape_door;
#[path = "cascade_delete.rs"]
mod cascade_delete;
#[path = "cert3r1_dump.rs"]
mod cert3r1_dump;
#[path = "check_headlines_over_the_corpus.rs"]
mod check_headlines_over_the_corpus;
#[path = "clearance_refusals_say_what_they_found.rs"]
mod clearance_refusals_say_what_they_found;
#[path = "coincidence_door.rs"]
mod coincidence_door;
#[path = "contradiction_corpus.rs"]
mod contradiction_corpus;
#[path = "corpus_finish_count.rs"]
mod corpus_finish_count;
#[path = "display_contract.rs"]
mod display_contract;
#[path = "dm3_indexed_read.rs"]
mod dm3_indexed_read;
#[path = "dm4_migration_one_shot.rs"]
mod dm4_migration_one_shot;
#[path = "dm4_names_by_variable.rs"]
mod dm4_names_by_variable;
#[path = "dm4_reads_key_booleans.rs"]
mod dm4_reads_key_booleans;
#[path = "dm7_delete_strands.rs"]
mod dm7_delete_strands;
#[path = "docm1_face_frame.rs"]
mod docm1_face_frame;
#[path = "docm1_face_frame_interval.rs"]
mod docm1_face_frame_interval;
#[path = "docm2_part.rs"]
mod docm2_part;
#[path = "docm2_part_interval.rs"]
mod docm2_part_interval;
#[path = "docm3_union.rs"]
mod docm3_union;
#[path = "docm4_evaluation_identity.rs"]
mod docm4_evaluation_identity;
#[path = "docm5_subject.rs"]
mod docm5_subject;
#[path = "docm6_seam_declarations.rs"]
mod docm6_seam_declarations;
#[path = "docm8_flat_merged.rs"]
mod docm8_flat_merged;
#[path = "docm9_range.rs"]
mod docm9_range;
#[path = "door_reads.rs"]
mod door_reads;
#[path = "door_reads_review.rs"]
mod door_reads_review;
#[path = "door_step_order.rs"]
mod door_step_order;
#[path = "draw_on_datum_doors.rs"]
mod draw_on_datum_doors;
#[path = "draw_on_datum_doors_3.rs"]
mod draw_on_datum_doors_3;
#[path = "dsc_checks.rs"]
mod dsc_checks;
#[path = "dual_slots.rs"]
mod dual_slots;
#[path = "dual_slots_counts.rs"]
mod dual_slots_counts;
#[path = "e4_dual_door.rs"]
mod e4_dual_door;
#[path = "e6_drive_over_a_loft_at_interval.rs"]
mod e6_drive_over_a_loft_at_interval;
#[path = "e6_split_reads_interval.rs"]
mod e6_split_reads_interval;
#[path = "edit_blend_canonical.rs"]
mod edit_blend_canonical;
#[path = "edit_blend_one_box_of_two.rs"]
mod edit_blend_one_box_of_two;
#[path = "edit_bore_chamfer.rs"]
mod edit_bore_chamfer;
#[path = "edit_bore_two_rims.rs"]
mod edit_bore_two_rims;
#[path = "edit_concave_bar.rs"]
mod edit_concave_bar;
#[path = "edit_doc_param_distribution.rs"]
mod edit_doc_param_distribution;
#[path = "edit_doc_param_unit.rs"]
mod edit_doc_param_unit;
#[path = "edit_has_minted.rs"]
mod edit_has_minted;
#[path = "edit_instance_crossing_names.rs"]
mod edit_instance_crossing_names;
#[path = "edit_ladder_rim.rs"]
mod edit_ladder_rim;
#[path = "edit_one_cycle_members.rs"]
mod edit_one_cycle_members;
#[path = "edit_one_predicate.rs"]
mod edit_one_predicate;
#[path = "edit_pair_apply_names.rs"]
mod edit_pair_apply_names;
#[path = "edit_placement_corpus_bits.rs"]
mod edit_placement_corpus_bits;
#[path = "edit_planar_carve.rs"]
mod edit_planar_carve;
#[path = "edit_recorded_notation.rs"]
mod edit_recorded_notation;
#[path = "edit_ruled_carve.rs"]
mod edit_ruled_carve;
#[path = "edit_set_drawn_on.rs"]
mod edit_set_drawn_on;
#[path = "edit_set_program.rs"]
mod edit_set_program;
#[path = "edit_step_segments.rs"]
mod edit_step_segments;
#[path = "edit_strip_mouth_cups.rs"]
mod edit_strip_mouth_cups;
#[path = "emit_ball_cut_by_brick.rs"]
mod emit_ball_cut_by_brick;
#[path = "emit_boolean_vertex_keys.rs"]
mod emit_boolean_vertex_keys;
#[path = "emit_union_member_order.rs"]
mod emit_union_member_order;
#[path = "empty_is_a_body.rs"]
mod empty_is_a_body;
#[path = "eval10_section_reads_the_nominal.rs"]
mod eval10_section_reads_the_nominal;
#[path = "eval4_accept_funnel.rs"]
mod eval4_accept_funnel;
#[path = "eval6_placers_over_instances.rs"]
mod eval6_placers_over_instances;
#[path = "eval6_placers_over_instances_interval.rs"]
mod eval6_placers_over_instances_interval;
#[path = "eval9_nominal_in_the_key.rs"]
mod eval9_nominal_in_the_key;
#[path = "f64_lane_validates_once.rs"]
mod f64_lane_validates_once;
#[path = "face_chart_and_signed_depth.rs"]
mod face_chart_and_signed_depth;
#[path = "face_face_touch_carry.rs"]
mod face_face_touch_carry;
#[path = "fillet_step_walk.rs"]
mod fillet_step_walk;
#[path = "fix_loop_polygon_expr.rs"]
mod fix_loop_polygon_expr;
#[path = "fix_pattern_mate_crossing.rs"]
mod fix_pattern_mate_crossing;
#[path = "flag_and_pivot_mates.rs"]
mod flag_and_pivot_mates;
#[path = "flag_and_pivot_structural.rs"]
mod flag_and_pivot_structural;
#[path = "fork7_shared_is_named.rs"]
mod fork7_shared_is_named;
#[path = "g_family_of_booleans.rs"]
mod g_family_of_booleans;
#[path = "g_family_review_rows.rs"]
mod g_family_review_rows;
#[path = "g_index_families.rs"]
mod g_index_families;
#[path = "g_ring_closure_measure.rs"]
mod g_ring_closure_measure;
#[path = "gap_reads_a_cell_against_a_round_face.rs"]
mod gap_reads_a_cell_against_a_round_face;
#[path = "gap_reads_vertex_and_edge_cells.rs"]
mod gap_reads_vertex_and_edge_cells;
#[path = "named_source.rs"]
mod named_source;
#[path = "one_mate_implies_another.rs"]
mod one_mate_implies_another;
#[path = "parts_whose_rims_meet_rest_quietly.rs"]
mod parts_whose_rims_meet_rest_quietly;
#[path = "placement_values_direction.rs"]
mod placement_values_direction;
#[path = "reach_slab_cut_sector_side.rs"]
mod reach_slab_cut_sector_side;
#[path = "read_door_cost_interval.rs"]
mod read_door_cost_interval;
#[path = "refactor_pose_definitions.rs"]
mod refactor_pose_definitions;
#[path = "refusal_concision.rs"]
mod refusal_concision;
#[path = "refusal_concision_at_rest.rs"]
mod refusal_concision_at_rest;
#[path = "refusal_concision_chains.rs"]
mod refusal_concision_chains;
#[path = "refusal_concision_refactor.rs"]
mod refusal_concision_refactor;
#[path = "remap_reorders_ids.rs"]
mod remap_reorders_ids;
#[path = "repeat_a_loop_with_each.rs"]
mod repeat_a_loop_with_each;
#[path = "resolve_cited_line.rs"]
mod resolve_cited_line;
#[path = "resolve_group_membership.rs"]
mod resolve_group_membership;
#[path = "resolve_piece_ladder.rs"]
mod resolve_piece_ladder;
#[path = "resolve_upstream_scope.rs"]
mod resolve_upstream_scope;
#[path = "revalue_corpus.rs"]
mod revalue_corpus;
#[path = "review_10171.rs"]
mod review_10171;
#[path = "review_10194.rs"]
mod review_10194;
#[path = "review_10277_b_scenes.rs"]
mod review_10277_b_scenes;
#[path = "review_10503_members.rs"]
mod review_10503_members;
#[path = "review_10503_poses_interval.rs"]
mod review_10503_poses_interval;
#[path = "review_10874.rs"]
mod review_10874;
#[path = "review_10879.rs"]
mod review_10879;
#[path = "review_9816.rs"]
mod review_9816;
#[path = "review_9816_delta.rs"]
mod review_9816_delta;
#[path = "review_a_10367.rs"]
mod review_a_10367;
#[path = "review_gather_taker_census.rs"]
mod review_gather_taker_census;
#[path = "review_replay_switch_rows.rs"]
mod review_replay_switch_rows;
#[path = "rv_dm7_probes.rs"]
mod rv_dm7_probes;
#[path = "set_drawn_on_doors.rs"]
mod set_drawn_on_doors;
#[path = "takeover_door.rs"]
mod takeover_door;
#[path = "the_comparison_reads_its_checks_before_the_branch_parts.rs"]
mod the_comparison_reads_its_checks_before_the_branch_parts;
#[path = "the_lanes_record_alike_at_the_nominal_interval.rs"]
mod the_lanes_record_alike_at_the_nominal_interval;
#[path = "two_caps_flush_on_one_plane.rs"]
mod two_caps_flush_on_one_plane;

#[path = "rv_matehead_probes.rs"]
mod rv_matehead_probes;

#[path = "a_body_cut_twice_certifies_over_its_box.rs"]
mod a_body_cut_twice_certifies_over_its_box;
#[path = "a_boxed_rectangle_certifies_over_its_box.rs"]
mod a_boxed_rectangle_certifies_over_its_box;
#[path = "a_cut_whose_seam_pairs_draw_equal_certifies_over_a_box.rs"]
mod a_cut_whose_seam_pairs_draw_equal_certifies_over_a_box;
#[path = "a_groove_that_moves_parts_a_merged_face_over_its_box.rs"]
mod a_groove_that_moves_parts_a_merged_face_over_its_box;
#[path = "a_hole_beside_a_rounding_leaves_no_pair_unread.rs"]
mod a_hole_beside_a_rounding_leaves_no_pair_unread;
#[path = "a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut.rs"]
mod a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut;
#[path = "a_pipe_joined_to_its_elbow_certifies_over_a_box_on_their_radius.rs"]
mod a_pipe_joined_to_its_elbow_certifies_over_a_box_on_their_radius;
#[path = "a_pipe_unions_with_its_elbow.rs"]
mod a_pipe_unions_with_its_elbow;
#[path = "a_placements_pole_is_read_at_its_shortest_arm_interval.rs"]
mod a_placements_pole_is_read_at_its_shortest_arm_interval;
#[path = "a_point_read_by_its_rays_over_a_box_interval.rs"]
mod a_point_read_by_its_rays_over_a_box_interval;
#[path = "a_taken_slab_over_a_box_is_never_refused_as_a_flip.rs"]
mod a_taken_slab_over_a_box_is_never_refused_as_a_flip;
#[path = "gui1_pick.rs"]
mod gui1_pick;
#[path = "gui1_pick_r2.rs"]
mod gui1_pick_r2;
#[path = "lib_dietool_crossing.rs"]
mod lib_dietool_crossing;
#[path = "lib_doors_node_result.rs"]
mod lib_doors_node_result;
#[path = "lib_g14_split_walls.rs"]
mod lib_g14_split_walls;
#[path = "lib_g16_blend_messages.rs"]
mod lib_g16_blend_messages;
#[path = "lib_g16_chamfer_node.rs"]
mod lib_g16_chamfer_node;
#[path = "lib_g16_corpus_name_digests.rs"]
mod lib_g16_corpus_name_digests;
#[path = "lib_g17_r1_probes.rs"]
mod lib_g17_r1_probes;
#[path = "lib_g17_r2_probes.rs"]
mod lib_g17_r2_probes;
#[path = "lib_g17_shell_node.rs"]
mod lib_g17_shell_node;
#[path = "lib_placedunion.rs"]
mod lib_placedunion;
#[path = "lib_sel1_geoselect.rs"]
mod lib_sel1_geoselect;
#[path = "lib_u5_interrogate.rs"]
mod lib_u5_interrogate;
#[path = "lib_u7_select.rs"]
mod lib_u7_select;
#[path = "load_door_payload_param_ref.rs"]
mod load_door_payload_param_ref;
#[path = "load_door_program_validate.rs"]
mod load_door_program_validate;
#[path = "load_door_slot_dimension.rs"]
mod load_door_slot_dimension;
#[path = "loft_section_ids.rs"]
mod loft_section_ids;
#[path = "m10_1_analysis.rs"]
mod m10_1_analysis;
#[path = "m10_1_distribution_wire.rs"]
mod m10_1_distribution_wire;
#[path = "m10_1_r2_probes.rs"]
mod m10_1_r2_probes;
#[path = "m10_2_measure.rs"]
mod m10_2_measure;
#[path = "m10_2_measure_wire.rs"]
mod m10_2_measure_wire;
#[path = "m10_2_r1_probes.rs"]
mod m10_2_r1_probes;
#[path = "m10_3_driver_interval.rs"]
mod m10_3_driver_interval;
#[path = "m10_3_driver_k_probe_interval.rs"]
mod m10_3_driver_k_probe_interval;
#[path = "m10_3_r1_probes_interval.rs"]
mod m10_3_r1_probes_interval;
#[path = "m10_3_r2_probes_interval.rs"]
mod m10_3_r2_probes_interval;
#[path = "m10_4_r1_probes_interval.rs"]
mod m10_4_r1_probes_interval;
#[path = "m10_4_seed.rs"]
mod m10_4_seed;
#[path = "maintenance_net.rs"]
mod maintenance_net;
#[path = "meet_by_construction.rs"]
mod meet_by_construction;
#[path = "member_budget.rs"]
mod member_budget;
#[path = "msolve10_door_admission.rs"]
mod msolve10_door_admission;
#[path = "msolve11_mate_log.rs"]
mod msolve11_mate_log;
#[path = "msolve13_read_at_operand.rs"]
mod msolve13_read_at_operand;
#[path = "msolve14_run_scalar.rs"]
mod msolve14_run_scalar;
#[path = "msolve1_transform_aware.rs"]
mod msolve1_transform_aware;
#[path = "msolve2_member_chain.rs"]
mod msolve2_member_chain;
#[path = "msolve3_placer_refused.rs"]
mod msolve3_placer_refused;
#[path = "msolve4_mate_memo.rs"]
mod msolve4_mate_memo;
#[path = "msolve5_operand_refusals.rs"]
mod msolve5_operand_refusals;
#[path = "msolve6_part_extent.rs"]
mod msolve6_part_extent;
#[path = "msolve7_member_residue.rs"]
mod msolve7_member_residue;
#[path = "msolve8_levered_clash.rs"]
mod msolve8_levered_clash;
#[path = "msolve9_from_face.rs"]
mod msolve9_from_face;
#[path = "on_verdict_rows.rs"]
mod on_verdict_rows;
#[path = "onb_seam_class_interval.rs"]
mod onb_seam_class_interval;
#[path = "onb_wall_normal_census.rs"]
mod onb_wall_normal_census;
#[path = "onehome_switch_parity_interval.rs"]
mod onehome_switch_parity_interval;
#[path = "outline_held.rs"]
mod outline_held;
#[path = "outline_held_random.rs"]
mod outline_held_random;
#[path = "rv_payloadrefs_probes.rs"]
mod rv_payloadrefs_probes;

#[path = "a_documents_loft_holds_its_match.rs"]
mod a_documents_loft_holds_its_match;
#[path = "a_question_costs_the_same_after_an_edit_and_its_undo.rs"]
mod a_question_costs_the_same_after_an_edit_and_its_undo;
#[path = "expr_nesting_bound.rs"]
mod expr_nesting_bound;
#[path = "m10_4_r2_probes_interval.rs"]
mod m10_4_r2_probes_interval;
#[path = "m10_4_stackup_interval.rs"]
mod m10_4_stackup_interval;
#[path = "m10_5_clearance_interval.rs"]
mod m10_5_clearance_interval;
#[path = "m10_5_r1_probes_interval.rs"]
mod m10_5_r1_probes_interval;
#[path = "m10_5_r2_probes_interval.rs"]
mod m10_5_r2_probes_interval;
#[path = "m10_6_ci_rows_interval.rs"]
mod m10_6_ci_rows_interval;
#[path = "m10_6_clearance_assertion_interval.rs"]
mod m10_6_clearance_assertion_interval;
#[path = "m10_6_mc_draws.rs"]
mod m10_6_mc_draws;
#[path = "m10_6_r1_probes_interval.rs"]
mod m10_6_r1_probes_interval;
#[path = "m10_6_reports_interval.rs"]
mod m10_6_reports_interval;
#[path = "m10_7_census_probe.rs"]
mod m10_7_census_probe;
#[path = "m10_7_lever.rs"]
mod m10_7_lever;
#[path = "m10_7_plate.rs"]
mod m10_7_plate;
#[path = "m10_7_probe_interval.rs"]
mod m10_7_probe_interval;
#[path = "m10_7_r1_census_probe.rs"]
mod m10_7_r1_census_probe;
#[path = "m10_7_r1_probes_interval.rs"]
mod m10_7_r1_probes_interval;
#[path = "m10_di_dual_corpus.rs"]
mod m10_di_dual_corpus;
#[path = "m10_p_fence.rs"]
mod m10_p_fence;
#[path = "m10_p_lift.rs"]
mod m10_p_lift;
#[path = "m4_pr1_dims.rs"]
mod m4_pr1_dims;
#[path = "m4_pr1_doc.rs"]
mod m4_pr1_doc;
#[path = "m4_pr1_eval.rs"]
mod m4_pr1_eval;
#[path = "m4_pr1_paths.rs"]
mod m4_pr1_paths;
#[path = "m4_pr2_eval.rs"]
mod m4_pr2_eval;
#[path = "m4_pr2_eval_interval.rs"]
mod m4_pr2_eval_interval;
#[path = "m4_pr2_frame.rs"]
mod m4_pr2_frame;
#[path = "m4_pr2_wire.rs"]
mod m4_pr2_wire;
#[path = "m4_pr3_names.rs"]
mod m4_pr3_names;
#[path = "m4_pr3_names_bool.rs"]
mod m4_pr3_names_bool;
#[path = "m4_pr3_names_ci.rs"]
mod m4_pr3_names_ci;
#[path = "m4_pr3_names_interval.rs"]
mod m4_pr3_names_interval;
#[path = "m4_pr3_names_rework.rs"]
mod m4_pr3_names_rework;
#[path = "m4_pr4_appearance_hook.rs"]
mod m4_pr4_appearance_hook;
#[path = "m4_pr4_banked.rs"]
mod m4_pr4_banked;
#[path = "m4_pr4_ci.rs"]
mod m4_pr4_ci;
#[path = "m4_pr4_diff.rs"]
mod m4_pr4_diff;
#[path = "m4_pr4_edits.rs"]
mod m4_pr4_edits;
#[path = "m4_pr4_hit.rs"]
mod m4_pr4_hit;
#[path = "m4_pr4_interval.rs"]
mod m4_pr4_interval;
#[path = "m4_pr4_resolve.rs"]
mod m4_pr4_resolve;
#[path = "m4_pr5_glue.rs"]
mod m4_pr5_glue;
#[path = "m4_pr6_eps_diff.rs"]
mod m4_pr6_eps_diff;
#[path = "m4_pr6_floats.rs"]
mod m4_pr6_floats;
#[path = "m4_pr6_golden.rs"]
mod m4_pr6_golden;
#[path = "m4_pr6_refusal.rs"]
mod m4_pr6_refusal;
#[path = "m4_pr6_review_probes.rs"]
mod m4_pr6_review_probes;
#[path = "m4_pr6_roundtrip.rs"]
mod m4_pr6_roundtrip;
#[path = "m4_pr7_appearance.rs"]
mod m4_pr7_appearance;
#[path = "m4_pr7_appearance_interval.rs"]
mod m4_pr7_appearance_interval;
#[path = "m4_pr8_corpus.rs"]
mod m4_pr8_corpus;
#[path = "m4_pr8_corpus_interval.rs"]
mod m4_pr8_corpus_interval;
#[path = "m4_pr8_k_probe.rs"]
mod m4_pr8_k_probe;
#[path = "m4_pr8_latency.rs"]
mod m4_pr8_latency;
#[path = "m5_pr10_nodes.rs"]
mod m5_pr10_nodes;
#[path = "m5_pr11_corpus_curved.rs"]
mod m5_pr11_corpus_curved;
#[path = "m5_pr12_fillet_node.rs"]
mod m5_pr12_fillet_node;
#[path = "m5_pr5_corpus.rs"]
mod m5_pr5_corpus;
#[path = "m5_pr5_corpus_probe.rs"]
mod m5_pr5_corpus_probe;
#[path = "m5_pr6_pcurve_persistence.rs"]
mod m5_pr6_pcurve_persistence;
#[path = "m5_pr8_bvh_diff.rs"]
mod m5_pr8_bvh_diff;
#[path = "m5_s1_rest_union.rs"]
mod m5_s1_rest_union;
#[path = "m6_5_downstream.rs"]
mod m6_5_downstream;
#[path = "m6_5_selection_refusals.rs"]
mod m6_5_selection_refusals;
#[path = "m6_5_selection_wire.rs"]
mod m6_5_selection_wire;
#[path = "m6_composed_node.rs"]
mod m6_composed_node;
#[path = "m9_d1_r1_probes.rs"]
mod m9_d1_r1_probes;
#[path = "m9_d1_r2_probes.rs"]
mod m9_d1_r2_probes;
#[path = "mate1_member_vocab.rs"]
mod mate1_member_vocab;
#[path = "mate1_r1_probes.rs"]
mod mate1_r1_probes;
#[path = "mate1r2_probes.rs"]
mod mate1r2_probes;
#[path = "mate6_gather_mints.rs"]
mod mate6_gather_mints;
#[path = "mate6r2_probes.rs"]
mod mate6r2_probes;
#[path = "meta_minted_ids.rs"]
mod meta_minted_ids;
#[path = "meta_nesting_bound.rs"]
mod meta_nesting_bound;
#[path = "name_depth.rs"]
mod name_depth;
#[path = "name_invariance.rs"]
mod name_invariance;
#[path = "name_size_against_cut_depth.rs"]
mod name_size_against_cut_depth;
#[path = "name_tables_by_position.rs"]
mod name_tables_by_position;
#[path = "name_words_corpus.rs"]
mod name_words_corpus;
#[path = "name_words_rows.rs"]
mod name_words_rows;
#[path = "names_pass_through_what_continues.rs"]
mod names_pass_through_what_continues;
#[path = "names_verbatim_edge_evaluator.rs"]
mod names_verbatim_edge_evaluator;
#[path = "node_labels.rs"]
mod node_labels;
#[path = "node_standing.rs"]
mod node_standing;
#[path = "p2_face.rs"]
mod p2_face;
#[path = "p2_gauge_offsets_and_spaces.rs"]
mod p2_gauge_offsets_and_spaces;
#[path = "p2_gauge_poses_and_doors.rs"]
mod p2_gauge_poses_and_doors;
#[path = "p2_gauges.rs"]
mod p2_gauges;
#[path = "p2_split.rs"]
mod p2_split;
#[path = "pair_seam_name_order.rs"]
mod pair_seam_name_order;
#[path = "parallel_node_map_interval.rs"]
mod parallel_node_map_interval;
#[path = "parallel_node_map_probe.rs"]
mod parallel_node_map_probe;
#[path = "part_depth_bound.rs"]
mod part_depth_bound;
#[path = "parts_beside_a_plate_with_an_arc.rs"]
mod parts_beside_a_plate_with_an_arc;
#[path = "parts_entered_before_the_map.rs"]
mod parts_entered_before_the_map;
#[path = "perf12_census_bvh_diff.rs"]
mod perf12_census_bvh_diff;
#[path = "perf2_name_keying_differential.rs"]
mod perf2_name_keying_differential;
#[path = "pick3_early_out.rs"]
mod pick3_early_out;
#[path = "pierce_ring_engraving.rs"]
mod pierce_ring_engraving;
#[path = "pirad_wire.rs"]
mod pirad_wire;
#[path = "place_mate_frame_offset.rs"]
mod place_mate_frame_offset;
#[path = "product_finishes_once.rs"]
mod product_finishes_once;
#[path = "props_verdict_shapes.rs"]
mod props_verdict_shapes;

#[path = "ops_over_an_overlapping_assemble.rs"]
mod ops_over_an_overlapping_assemble;
#[path = "peg_in_bore_union.rs"]
mod peg_in_bore_union;
#[path = "r1_bool11_ec_probe.rs"]
mod r1_bool11_ec_probe;
#[path = "r1_dual_probes.rs"]
mod r1_dual_probes;
#[path = "r1_m10_1_corruptions.rs"]
mod r1_m10_1_corruptions;
#[path = "r1_m10_1_probes.rs"]
mod r1_m10_1_probes;
#[path = "r2_cert3_coord_dump.rs"]
mod r2_cert3_coord_dump;
#[path = "r2_keydiff.rs"]
mod r2_keydiff;
#[path = "r2_m10_2_probes.rs"]
mod r2_m10_2_probes;
#[path = "r2_m10_6_probes_interval.rs"]
mod r2_m10_6_probes_interval;
#[path = "r2_m10_di_probes.rs"]
mod r2_m10_di_probes;
#[path = "rev_fix_xsplit_unreachable.rs"]
mod rev_fix_xsplit_unreachable;
#[path = "review_binders_b.rs"]
mod review_binders_b;
#[path = "review_gui1_r1.rs"]
mod review_gui1_r1;
#[path = "review_m4_pr1.rs"]
mod review_m4_pr1;
#[path = "review_m4_pr1_die.rs"]
mod review_m4_pr1_die;
#[path = "review_m4_pr2.rs"]
mod review_m4_pr2;
#[path = "review_m5_pr10_sweep_node.rs"]
mod review_m5_pr10_sweep_node;
#[path = "review_m5_pr1_e2e_interval.rs"]
mod review_m5_pr1_e2e_interval;
#[path = "review_m5_pr9_doc_probe.rs"]
mod review_m5_pr9_doc_probe;
#[path = "review_m6_5_pr2_probes.rs"]
mod review_m6_5_pr2_probes;
#[path = "review_outline_held.rs"]
mod review_outline_held;
#[path = "review_outline_held_2.rs"]
mod review_outline_held_2;
#[path = "ring_r1_names_probe.rs"]
mod ring_r1_names_probe;
#[path = "rv_onepred3_probes.rs"]
mod rv_onepred3_probes;
#[path = "scalar_frame_r1_probes.rs"]
mod scalar_frame_r1_probes;
#[path = "seat4_verb_lowering.rs"]
mod seat4_verb_lowering;
#[path = "seat7_sweep_lowering.rs"]
mod seat7_sweep_lowering;
#[path = "seat8_split_lowering.rs"]
mod seat8_split_lowering;
#[path = "select_member_read.rs"]
mod select_member_read;
#[path = "split_and_shell_carry_contacts.rs"]
mod split_and_shell_carry_contacts;
#[path = "split_carries_spaces.rs"]
mod split_carries_spaces;
#[path = "split_pinch_keeps.rs"]
mod split_pinch_keeps;
#[path = "step_handle_binding.rs"]
mod step_handle_binding;
#[path = "switch_display_units.rs"]
mod switch_display_units;
#[path = "switch_dump.rs"]
mod switch_dump;
#[path = "switch_naming.rs"]
mod switch_naming;
#[path = "switch_plate_param.rs"]
mod switch_plate_param;
#[path = "switch_program_key.rs"]
mod switch_program_key;
#[path = "switch_program_vocabulary.rs"]
mod switch_program_vocabulary;
#[path = "switch_slots.rs"]
mod switch_slots;
#[path = "the_tours_die_with_two_pips_run_together_builds.rs"]
mod the_tours_die_with_two_pips_run_together_builds;
#[path = "trim_3_windows_interval.rs"]
mod trim_3_windows_interval;
#[path = "u8a_parse.rs"]
mod u8a_parse;
#[path = "union_defects_in_evaluation_order.rs"]
mod union_defects_in_evaluation_order;
#[path = "union_flush_onto_edge_contact.rs"]
mod union_flush_onto_edge_contact;
#[path = "union_fold_face_face_touch.rs"]
mod union_fold_face_face_touch;
#[path = "union_pinch_member_order.rs"]
mod union_pinch_member_order;
#[path = "unreadable_by_this_build.rs"]
mod unreadable_by_this_build;

test_utils::every_suite_file_is_aggregated!();

#[path = "lib_tube_node.rs"]
mod lib_tube_node;

#[path = "lib_tube_r1_probes.rs"]
mod lib_tube_r1_probes;

#[path = "lib_tube_r1_dump.rs"]
mod lib_tube_r1_dump;

#[path = "lib_tube_r1_probes2.rs"]
mod lib_tube_r1_probes2;

#[path = "lib_tube_r2_probes.rs"]
mod lib_tube_r2_probes;

#[path = "m10_7_r2_probes_interval.rs"]
mod m10_7_r2_probes_interval;

#[path = "m10_8_arc_family_interval.rs"]
mod m10_8_arc_family_interval;
#[path = "m10_8_harness.rs"]
mod m10_8_harness;
#[path = "m10_8_pins_interval.rs"]
mod m10_8_pins_interval;
#[path = "m10_8_r1_probes_interval.rs"]
mod m10_8_r1_probes_interval;

#[path = "m10_8_r2_probes_interval.rs"]
mod m10_8_r2_probes_interval;

#[path = "m10_9_evidence_interval.rs"]
mod m10_9_evidence_interval;
#[path = "m10_9_pins_interval.rs"]
mod m10_9_pins_interval;

#[path = "m10_9_r2_probes_interval.rs"]
mod m10_9_r2_probes_interval;

#[path = "kernel_runs_take_the_callers_stop.rs"]
mod kernel_runs_take_the_callers_stop;
#[path = "kstats_bracket_rows.rs"]
mod kstats_bracket_rows;

#[path = "m10_9_r1_probes_interval.rs"]
mod m10_9_r1_probes_interval;

#[path = "a_document_claims_release_and_least_draft.rs"]
mod a_document_claims_release_and_least_draft;
#[path = "a_draft_is_a_document_node.rs"]
mod a_draft_is_a_document_node;
#[path = "a_drive_serves_a_node_result_once.rs"]
mod a_drive_serves_a_node_result_once;
#[path = "a_nodes_result_at_the_symbolic_scalar_is_its_keys.rs"]
mod a_nodes_result_at_the_symbolic_scalar_is_its_keys;
#[path = "a_pick_is_its_own_clearance_seat.rs"]
mod a_pick_is_its_own_clearance_seat;
#[path = "a_pick_of_a_pick_reaches_the_copy_it_reads.rs"]
mod a_pick_of_a_pick_reaches_the_copy_it_reads;
#[path = "sym_9_retry_interval.rs"]
mod sym_9_retry_interval;
#[path = "the_gather_reads_the_records_of_what_it_gathers.rs"]
mod the_gather_reads_the_records_of_what_it_gathers;

#[path = "m10_10_evidence_interval.rs"]
mod m10_10_evidence_interval;
#[path = "m10_10_pins_interval.rs"]
mod m10_10_pins_interval;

#[path = "m10_10_r1_probes_interval.rs"]
mod m10_10_r1_probes_interval;
#[path = "m10_10_r2_probes_interval.rs"]
mod m10_10_r2_probes_interval;
#[path = "m10_bulge_interval.rs"]
mod m10_bulge_interval;
#[path = "m10_derived_frame_interval.rs"]
mod m10_derived_frame_interval;
#[path = "m10_derived_frame_tilted_interval.rs"]
mod m10_derived_frame_tilted_interval;
#[path = "m10_sym_drive_memo_interval.rs"]
mod m10_sym_drive_memo_interval;
#[path = "m10_sym_profile_interval.rs"]
mod m10_sym_profile_interval;
#[path = "sym11_exact_channel_rows.rs"]
mod sym11_exact_channel_rows;

#[path = "wire_band_cause.rs"]
mod wire_band_cause;
#[path = "wire_legal_union_refusals.rs"]
mod wire_legal_union_refusals;
#[path = "wire_operand_door.rs"]
mod wire_operand_door;
#[path = "wire_product_gather_tie.rs"]
mod wire_product_gather_tie;
#[path = "wire_rv_bytes.rs"]
mod wire_rv_bytes;
#[path = "wire_rv_unknown.rs"]
mod wire_rv_unknown;
#[path = "wire_selection_kind_doors.rs"]
mod wire_selection_kind_doors;
#[path = "witness_premises_rows.rs"]
mod witness_premises_rows;

#[path = "a_copys_entity_is_said_as_its_parts.rs"]
mod a_copys_entity_is_said_as_its_parts;
#[path = "a_cut_is_no_coincidence_with_itself.rs"]
mod a_cut_is_no_coincidence_with_itself;
#[path = "a_cut_of_an_instances_copy_runs_its_checks.rs"]
mod a_cut_of_an_instances_copy_runs_its_checks;
#[path = "a_cut_through_a_conventional_vertex_reads_its_edge.rs"]
mod a_cut_through_a_conventional_vertex_reads_its_edge;
#[path = "a_datum_is_a_placed_frame.rs"]
mod a_datum_is_a_placed_frame;
#[path = "a_face_leans_against_a_pull.rs"]
mod a_face_leans_against_a_pull;
#[path = "a_face_tilted_a_few_eps_marks_no_passage_its_run_holds_in_band.rs"]
mod a_face_tilted_a_few_eps_marks_no_passage_its_run_holds_in_band;
#[path = "a_faces_loop_as_a_reader_meets_it.rs"]
mod a_faces_loop_as_a_reader_meets_it;
#[path = "a_faces_loop_on_any_body.rs"]
mod a_faces_loop_on_any_body;
#[path = "a_faces_loop_reads_each_joint_off_the_body.rs"]
mod a_faces_loop_reads_each_joint_off_the_body;
#[path = "a_fillets_spine_token_reads_alike_at_every_scalar.rs"]
mod a_fillets_spine_token_reads_alike_at_every_scalar;
#[path = "a_finding_names_an_edit_it_checked.rs"]
mod a_finding_names_an_edit_it_checked;
#[path = "a_fit_is_shown_apart_by_its_depth_over_a_box.rs"]
mod a_fit_is_shown_apart_by_its_depth_over_a_box;
#[path = "a_host_reports_as_many_findings_as_its_part.rs"]
mod a_host_reports_as_many_findings_as_its_part;
#[path = "a_keel_ring_names_its_two_edges.rs"]
mod a_keel_ring_names_its_two_edges;
#[path = "a_list_leaves_out_members.rs"]
mod a_list_leaves_out_members;
#[path = "a_mate_on_a_full_turn_bore_names.rs"]
mod a_mate_on_a_full_turn_bore_names;
#[path = "a_mirror_is_a_construction.rs"]
mod a_mirror_is_a_construction;
#[path = "a_random_cuts_certified_leaves_hold_no_change.rs"]
mod a_random_cuts_certified_leaves_hold_no_change;
#[path = "a_range_stated_is_a_range_that_builds.rs"]
mod a_range_stated_is_a_range_that_builds;
#[path = "a_refusals_record_is_its_own_sizes.rs"]
mod a_refusals_record_is_its_own_sizes;
#[path = "a_revolve_turns_about_a_line_of_its_profile.rs"]
mod a_revolve_turns_about_a_line_of_its_profile;
#[path = "a_ring_through_a_wall_unites_and_names.rs"]
mod a_ring_through_a_wall_unites_and_names;
#[path = "a_shell_names_the_parts_of_a_recut_seam.rs"]
mod a_shell_names_the_parts_of_a_recut_seam;
#[path = "a_sketch_whose_walls_draw_level_certifies_over_a_box.rs"]
mod a_sketch_whose_walls_draw_level_certifies_over_a_box;
#[path = "a_sketch_with_an_arc_certifies_whatever_digits_it_ends_on.rs"]
mod a_sketch_with_an_arc_certifies_whatever_digits_it_ends_on;
#[path = "a_slot_is_written_as_an_insert_writes_it.rs"]
mod a_slot_is_written_as_an_insert_writes_it;
#[path = "a_space_other_than_the_world_is_checked.rs"]
mod a_space_other_than_the_world_is_checked;
#[path = "a_split_names_alike_whichever_way_its_plane_faces.rs"]
mod a_split_names_alike_whichever_way_its_plane_faces;
#[path = "a_split_that_touches_a_rim_is_named.rs"]
mod a_split_that_touches_a_rim_is_named;
#[path = "a_split_through_two_crossing_bores_is_named.rs"]
mod a_split_through_two_crossing_bores_is_named;
#[path = "a_stated_bound_is_a_size_that_builds.rs"]
mod a_stated_bound_is_a_size_that_builds;
#[path = "a_subtract_cuts_by_every_tool.rs"]
mod a_subtract_cuts_by_every_tool;
#[path = "a_subtract_of_tools_meeting_on_a_rim.rs"]
mod a_subtract_of_tools_meeting_on_a_rim;
#[path = "a_tilted_cut_read_on_a_later_aim_certifies_whole.rs"]
mod a_tilted_cut_read_on_a_later_aim_certifies_whole;
#[path = "a_zero_budget_is_the_rules_off_baseline.rs"]
mod a_zero_budget_is_the_rules_off_baseline;
#[path = "an_edge_turns_as_its_body_keeps.rs"]
mod an_edge_turns_as_its_body_keeps;
#[path = "datum_carriage.rs"]
mod datum_carriage;
#[path = "datum_review_a.rs"]
mod datum_review_a;
#[path = "decide_1_self_dot_interval.rs"]
mod decide_1_self_dot_interval;
#[path = "decide_3_split_rows_interval.rs"]
mod decide_3_split_rows_interval;
#[path = "decide_6_read_cost_interval.rs"]
mod decide_6_read_cost_interval;
#[path = "decide_7_rule_g_cost_interval.rs"]
mod decide_7_rule_g_cost_interval;
#[path = "edit_refusal_recourse.rs"]
mod edit_refusal_recourse;
#[path = "emit_crossing_sense.rs"]
mod emit_crossing_sense;
#[path = "emit_crossing_sense_at_a_tie.rs"]
mod emit_crossing_sense_at_a_tie;
#[path = "emit_curved_rim_chord.rs"]
mod emit_curved_rim_chord;
#[path = "emit_edge_piece_locality.rs"]
mod emit_edge_piece_locality;
#[path = "emit_nested_union_flat.rs"]
mod emit_nested_union_flat;
#[path = "emit_pair_cut_and_merged.rs"]
mod emit_pair_cut_and_merged;
#[path = "emit_per_face_parent.rs"]
mod emit_per_face_parent;
#[path = "emit_seam_edge_merged.rs"]
mod emit_seam_edge_merged;
#[path = "emit_seam_junction.rs"]
mod emit_seam_junction;
#[path = "emit_shared_rim_several.rs"]
mod emit_shared_rim_several;
#[path = "emit_sphere_cut_in_cap.rs"]
mod emit_sphere_cut_in_cap;
#[path = "emit_split_duplicate.rs"]
mod emit_split_duplicate;
#[path = "emit_split_edge_lineage.rs"]
mod emit_split_edge_lineage;
#[path = "emit_union_borders.rs"]
mod emit_union_borders;
#[path = "emit_union_conventional_vertex_orders.rs"]
mod emit_union_conventional_vertex_orders;
#[path = "emit_union_curved_flush.rs"]
mod emit_union_curved_flush;
#[path = "emit_union_flush_names.rs"]
mod emit_union_flush_names;
#[path = "emit_union_rim_piece_ranks.rs"]
mod emit_union_rim_piece_ranks;
#[path = "emit_union_seam_rank.rs"]
mod emit_union_seam_rank;
#[path = "glue_on_zero_rows.rs"]
mod glue_on_zero_rows;
#[path = "intent_dprime1_target_space.rs"]
mod intent_dprime1_target_space;
#[path = "intent_dprime2_mates_read_geometry.rs"]
mod intent_dprime2_mates_read_geometry;
#[path = "intent_dprime3_assemble_product_slot.rs"]
mod intent_dprime3_assemble_product_slot;
#[path = "intent_e_operation_frame_of_reads.rs"]
mod intent_e_operation_frame_of_reads;
#[path = "intent_literals_a_definitions.rs"]
mod intent_literals_a_definitions;
#[path = "intent_literals_b_door.rs"]
mod intent_literals_b_door;
#[path = "intent_literals_c_slots.rs"]
mod intent_literals_c_slots;
#[path = "intent_literals_d_constants.rs"]
mod intent_literals_d_constants;
#[path = "intent_loft_set_sections.rs"]
mod intent_loft_set_sections;
#[path = "intent_part_census_seam.rs"]
mod intent_part_census_seam;
#[path = "intent_part_split_half.rs"]
mod intent_part_split_half;
#[path = "intent_placement_carries_at_rest.rs"]
mod intent_placement_carries_at_rest;
#[path = "intent_s2_a_outputs.rs"]
mod intent_s2_a_outputs;
#[path = "intent_s2_b_reads.rs"]
mod intent_s2_b_reads;
#[path = "intent_s2_c_world.rs"]
mod intent_s2_c_world;
#[path = "intent_s2_d_measure.rs"]
mod intent_s2_d_measure;
#[path = "intent_s2_e_select.rs"]
mod intent_s2_e_select;
#[path = "intent_s2_f_mates.rs"]
mod intent_s2_f_mates;
#[path = "intent_s3_a_poses.rs"]
mod intent_s3_a_poses;
#[path = "intent_s3_a_prime_moves.rs"]
mod intent_s3_a_prime_moves;
#[path = "intent_s3_b_placements.rs"]
mod intent_s3_b_placements;
#[path = "intent_s3_c_mates.rs"]
mod intent_s3_c_mates;
#[path = "intent_s3_d_placements.rs"]
mod intent_s3_d_placements;
#[path = "intent_s4_h_placed.rs"]
mod intent_s4_h_placed;
#[path = "intent_s5_a_relation.rs"]
mod intent_s5_a_relation;
#[path = "intent_s5_b_interference.rs"]
mod intent_s5_b_interference;
#[path = "intent_s5_c_at_rest_check.rs"]
mod intent_s5_c_at_rest_check;
#[path = "intent_s5_c_quietable.rs"]
mod intent_s5_c_quietable;
#[path = "intent_s6_c_trace.rs"]
mod intent_s6_c_trace;
#[path = "intent_s6_d_tangency.rs"]
mod intent_s6_d_tangency;
#[path = "intent_s6_e_traced_on_a_face.rs"]
mod intent_s6_e_traced_on_a_face;
#[path = "intent_unused_check.rs"]
mod intent_unused_check;
#[path = "intent_value_chart_orientation.rs"]
mod intent_value_chart_orientation;
#[path = "intent_vars_2_table.rs"]
mod intent_vars_2_table;
#[path = "intent_vars_3_readers.rs"]
mod intent_vars_3_readers;
#[path = "member_read_key.rs"]
mod member_read_key;
#[path = "member_read_shapes.rs"]
mod member_read_shapes;
#[path = "review_11210_a_written_coordinates_place.rs"]
mod review_11210_a_written_coordinates_place;
#[path = "review_2_11210.rs"]
mod review_2_11210;
#[path = "review_binders_a.rs"]
mod review_binders_a;
#[path = "review_datum_b.rs"]
mod review_datum_b;
#[path = "review_named_span_rows.rs"]
mod review_named_span_rows;
#[path = "review_s5b_r2_probes.rs"]
mod review_s5b_r2_probes;
#[path = "review_subtract_bodies.rs"]
mod review_subtract_bodies;
#[path = "review_subtract_bodies_a.rs"]
mod review_subtract_bodies_a;
#[path = "review_subtract_delta.rs"]
mod review_subtract_delta;
#[path = "run_wall_offers.rs"]
mod run_wall_offers;
#[path = "source_readers.rs"]
mod source_readers;
#[path = "split_joined_keys_tie.rs"]
mod split_joined_keys_tie;
#[path = "union_flush_fuses.rs"]
mod union_flush_fuses;
#[path = "union_member_orders_decide_alike.rs"]
mod union_member_orders_decide_alike;
#[path = "value_bound_slot.rs"]
mod value_bound_slot;
#[path = "value_chart_sweeps.rs"]
mod value_chart_sweeps;
#[path = "vessel_cavity_interval.rs"]
mod vessel_cavity_interval;

#[path = "a_claim_is_in_doubt_only_past_its_bound_interval.rs"]
mod a_claim_is_in_doubt_only_past_its_bound_interval;
#[path = "a_held_marched_section_is_the_one_derived_again.rs"]
mod a_held_marched_section_is_the_one_derived_again;
#[path = "a_kept_edge_laid_along_its_face_is_read_over_a_box.rs"]
mod a_kept_edge_laid_along_its_face_is_read_over_a_box;
#[path = "a_leaning_extrude.rs"]
mod a_leaning_extrude;
#[path = "a_pick_is_placed_by_every_copy_it_stands_in.rs"]
mod a_pick_is_placed_by_every_copy_it_stands_in;
#[path = "a_read_through_a_pick_reaches_its_copy_however_spelled.rs"]
mod a_read_through_a_pick_reaches_its_copy_however_spelled;
#[path = "kept_proofs.rs"]
mod kept_proofs;
#[path = "range_over_a_boolean_stack.rs"]
mod range_over_a_boolean_stack;
#[path = "review_10254_unread.rs"]
mod review_10254_unread;
#[path = "review_10323.rs"]
mod review_10323;
#[path = "review_10479.rs"]
mod review_10479;
#[path = "review_10773_a.rs"]
mod review_10773_a;
#[path = "review_binders_delta.rs"]
mod review_binders_delta;
#[path = "review_delta_dump.rs"]
mod review_delta_dump;
#[path = "review_door_readers.rs"]
mod review_door_readers;
#[path = "review_gather_records.rs"]
mod review_gather_records;

#[path = "crossing_review_a.rs"]
mod crossing_review_a;

#[path = "a_block_clear_of_a_cube_certifies_whole.rs"]
mod a_block_clear_of_a_cube_certifies_whole;
#[path = "a_boolean_over_a_wide_box_leaves_its_nominals_record_interval.rs"]
mod a_boolean_over_a_wide_box_leaves_its_nominals_record_interval;
#[path = "a_corpus_variable_moved_alone_certifies_interval.rs"]
mod a_corpus_variable_moved_alone_certifies_interval;
#[path = "a_document_holds_texts_and_fonts.rs"]
mod a_document_holds_texts_and_fonts;
#[path = "a_pattern_of_a_whole_matches_the_pieces_it_is_cut_into.rs"]
mod a_pattern_of_a_whole_matches_the_pieces_it_is_cut_into;
#[path = "a_refactor_carries_every_pick.rs"]
mod a_refactor_carries_every_pick;
#[path = "a_turned_lofts_sensitivity.rs"]
mod a_turned_lofts_sensitivity;
#[path = "a_webbed_bore_splits_on_a_slant.rs"]
mod a_webbed_bore_splits_on_a_slant;
#[path = "a_wrapped_lofts_names_stay_where_they_were.rs"]
mod a_wrapped_lofts_names_stay_where_they_were;
#[path = "an_edges_turn_is_its_angle_of_material.rs"]
mod an_edges_turn_is_its_angle_of_material;
#[path = "review_10701_b.rs"]
mod review_10701_b;
#[path = "review_10701_b_time.rs"]
mod review_10701_b_time;
#[path = "two_bodies_on_one_plane_that_never_touch_are_never_glued.rs"]
mod two_bodies_on_one_plane_that_never_touch_are_never_glued;
#[path = "two_bodies_on_tangent_carriers_that_never_touch_are_never_glued.rs"]
mod two_bodies_on_tangent_carriers_that_never_touch_are_never_glued;
#[path = "two_equal_rods_that_cross_square_name_where_they_touch.rs"]
mod two_equal_rods_that_cross_square_name_where_they_touch;
#[path = "two_faces_share_area_once_one_is_moved.rs"]
mod two_faces_share_area_once_one_is_moved;
#[path = "two_solids_are_read_for_an_overlap_over_a_box_interval.rs"]
mod two_solids_are_read_for_an_overlap_over_a_box_interval;
#[path = "two_walls_of_one_tool_that_meet_are_named_as_a_seam.rs"]
mod two_walls_of_one_tool_that_meet_are_named_as_a_seam;
