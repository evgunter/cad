//! Aggregated integration-test binary for `step-import`.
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
//! WHY: each extra test binary is a whole codegen+link of the ~40-rlib
//! graph, re-monomorphizing the kernel's generic `T: Real` code into its
//! own compilation unit. #179 collapsed the rest of the workspace this way
//! (249 targets -> 12); `step-import` was missed and kept its 26, which was
//! two thirds of every remaining test target in the workspace.
//!
//! ADDING A SUITE: drop the file in `tests/` AND add a `#[path]` line
//! below. `autotests = false` in Cargo.toml means a file that is not
//! listed here does not compile and does not run — `every_suite_file_is_
//! aggregated` below fails loudly if you forget.
//!
//! Test IDs gain a module prefix (`parser::round_trip` rather than
//! `round_trip`, under binary `all` rather than binary `parser`); the set
//! of tests is otherwise identical.

// The shared helper trees, declared ONCE for the whole binary. This file
// is the crate root, so a plain `mod` resolves against `tests/` —
// `tests/common/mod.rs` — and every consumer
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

#[path = "a_bent_pipe_round_trips.rs"]
mod a_bent_pipe_round_trips;
#[path = "a_carrier_the_kernel_builds_is_reported_where_it_is_not_the_printed_one.rs"]
mod a_carrier_the_kernel_builds_is_reported_where_it_is_not_the_printed_one;
#[path = "a_certified_body_measures_only_itself.rs"]
mod a_certified_body_measures_only_itself;
#[path = "a_closed_rim_promotes_whatever_its_spline_form.rs"]
mod a_closed_rim_promotes_whatever_its_spline_form;
#[path = "a_cone_split_along_an_open_conic_reads_back.rs"]
mod a_cone_split_along_an_open_conic_reads_back;
#[path = "a_conic_quarter_torus_measures_a_bracket_at_the_wall.rs"]
mod a_conic_quarter_torus_measures_a_bracket_at_the_wall;
#[path = "a_corner_on_a_line_three_faces_share_reads_back.rs"]
mod a_corner_on_a_line_three_faces_share_reads_back;
#[path = "a_drilled_rod_read_back_shells.rs"]
mod a_drilled_rod_read_back_shells;
#[path = "a_drilled_spline_wall_reads_back.rs"]
mod a_drilled_spline_wall_reads_back;
#[path = "a_far_plane_or_axis_is_held_in_the_box.rs"]
mod a_far_plane_or_axis_is_held_in_the_box;
#[path = "a_files_solids_are_the_operands_of_an_assemble.rs"]
mod a_files_solids_are_the_operands_of_an_assemble;
#[path = "a_folded_printed_edge_reads_back.rs"]
mod a_folded_printed_edge_reads_back;
#[path = "a_foreign_carrier_splits_at_each_c0_knot.rs"]
mod a_foreign_carrier_splits_at_each_c0_knot;
#[path = "a_grooved_block_read_back_shells.rs"]
mod a_grooved_block_read_back_shells;
#[path = "a_hyperbola_is_read_between_its_edges_ends.rs"]
mod a_hyperbola_is_read_between_its_edges_ends;
#[path = "a_joint_a_hair_off_tangent_round_trips.rs"]
mod a_joint_a_hair_off_tangent_round_trips;
#[path = "a_leaning_round_body_crosses_the_wire.rs"]
mod a_leaning_round_body_crosses_the_wire;
#[path = "a_line_beside_a_straight_spline_joins.rs"]
mod a_line_beside_a_straight_spline_joins;
#[path = "a_line_two_planes_meet_in_is_stored_in_the_box.rs"]
mod a_line_two_planes_meet_in_is_stored_in_the_box;
#[path = "a_lofts_cap_rim_is_its_walls_row.rs"]
mod a_lofts_cap_rim_is_its_walls_row;
#[path = "a_marched_edge_reads_back.rs"]
mod a_marched_edge_reads_back;
#[path = "a_moved_spline_edge_that_crosses_itself_refuses.rs"]
mod a_moved_spline_edge_that_crosses_itself_refuses;
#[path = "a_pipe_is_cut_across_its_joint.rs"]
mod a_pipe_is_cut_across_its_joint;
#[path = "a_printed_curve_that_bulges_between_samples_is_measured.rs"]
mod a_printed_curve_that_bulges_between_samples_is_measured;
#[path = "a_printed_rim_is_read_on_its_own_stretch.rs"]
mod a_printed_rim_is_read_on_its_own_stretch;
#[path = "a_promoted_kind_is_the_same_whichever_way_the_net_runs.rs"]
mod a_promoted_kind_is_the_same_whichever_way_the_net_runs;
#[path = "a_promotion_no_edge_carries_is_not_reported.rs"]
mod a_promotion_no_edge_carries_is_not_reported;
#[path = "a_read_back_body_whose_seam_slides_shells.rs"]
mod a_read_back_body_whose_seam_slides_shells;
#[path = "a_relation_the_file_band_reads_zero_is_snapped.rs"]
mod a_relation_the_file_band_reads_zero_is_snapped;
#[path = "a_retimed_straight_rim_imports_on_its_wall.rs"]
mod a_retimed_straight_rim_imports_on_its_wall;
#[path = "a_revolved_pole_or_apex_imports_as_built.rs"]
mod a_revolved_pole_or_apex_imports_as_built;
#[path = "a_rim_on_uneven_weights_that_dips_is_never_sound.rs"]
mod a_rim_on_uneven_weights_that_dips_is_never_sound;
#[path = "a_rim_that_comes_back_to_the_plate_is_never_sound.rs"]
mod a_rim_that_comes_back_to_the_plate_is_never_sound;
#[path = "a_ringed_curved_face_reads_back.rs"]
mod a_ringed_curved_face_reads_back;
#[path = "a_rod_joint_read_back_moves_its_flat.rs"]
mod a_rod_joint_read_back_moves_its_flat;
#[path = "a_round_section_is_read_by_how_the_file_writes_it.rs"]
mod a_round_section_is_read_by_how_the_file_writes_it;
#[path = "a_rounded_rim_is_told_how_far_it_is_off.rs"]
mod a_rounded_rim_is_told_how_far_it_is_off;
#[path = "a_ruled_vase_comes_back.rs"]
mod a_ruled_vase_comes_back;
#[path = "a_screw_round_trips.rs"]
mod a_screw_round_trips;
#[path = "a_seamless_frustum_wall_stands_at_the_origin.rs"]
mod a_seamless_frustum_wall_stands_at_the_origin;
#[path = "a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs"]
mod a_section_edge_printed_against_its_build_is_carried_on_it_run_back;
#[path = "a_short_piece_of_a_bowed_wall_stays_a_spline.rs"]
mod a_short_piece_of_a_bowed_wall_stays_a_spline;
#[path = "a_smooth_join_imports_by_the_must_carry_rule.rs"]
mod a_smooth_join_imports_by_the_must_carry_rule;
#[path = "a_smooth_joint_read_back_shells.rs"]
mod a_smooth_joint_read_back_shells;
#[path = "a_spline_walls_pole_is_read_where_its_half_bands_meet.rs"]
mod a_spline_walls_pole_is_read_where_its_half_bands_meet;
#[path = "a_split_edge_on_a_spline_wall_is_one_edge.rs"]
mod a_split_edge_on_a_spline_wall_is_one_edge;
#[path = "a_step_placement_is_built_by_its_axes.rs"]
mod a_step_placement_is_built_by_its_axes;
#[path = "a_straight_seam_on_a_retimed_column_imports.rs"]
mod a_straight_seam_on_a_retimed_column_imports;
#[path = "a_surface_curve_is_read_as_its_3d_curve.rs"]
mod a_surface_curve_is_read_as_its_3d_curve;
#[path = "a_swept_bar_round_trips.rs"]
mod a_swept_bar_round_trips;
#[path = "a_threads_flank_is_stated_in_patches.rs"]
mod a_threads_flank_is_stated_in_patches;
#[path = "a_turned_blend_beside_a_cone_or_another_blend_imports_as_built.rs"]
mod a_turned_blend_beside_a_cone_or_another_blend_imports_as_built;
#[path = "a_turned_seam_round_trips.rs"]
mod a_turned_seam_round_trips;
#[path = "a_vertex_its_description_fixes_is_built_where_its_surfaces_meet.rs"]
mod a_vertex_its_description_fixes_is_built_where_its_surfaces_meet;
#[path = "a_vertex_on_two_passes_of_its_spline.rs"]
mod a_vertex_on_two_passes_of_its_spline;
#[path = "a_wall_is_stated_longer_than_its_face.rs"]
mod a_wall_is_stated_longer_than_its_face;
#[path = "a_wall_slotted_from_its_side_reads_back.rs"]
mod a_wall_slotted_from_its_side_reads_back;
#[path = "a_wall_torn_by_its_weights_does_not_import.rs"]
mod a_wall_torn_by_its_weights_does_not_import;
#[path = "a_wide_hole_reaches_each_pole_however_its_edges_split.rs"]
mod a_wide_hole_reaches_each_pole_however_its_edges_split;
#[path = "an_edge_against_a_decimal_knot_column_is_carried_on_the_column_run_back.rs"]
mod an_edge_against_a_decimal_knot_column_is_carried_on_the_column_run_back;
#[path = "an_edge_is_read_on_its_description_whatever_recognition_says.rs"]
mod an_edge_is_read_on_its_description_whatever_recognition_says;
#[path = "an_elliptic_cylinder_crosses_the_wire.rs"]
mod an_elliptic_cylinder_crosses_the_wire;
#[path = "an_elliptic_wall_is_read_where_a_round_one_is.rs"]
mod an_elliptic_wall_is_read_where_a_round_one_is;
#[path = "an_imported_solid_resting_on_itself_is_parted.rs"]
mod an_imported_solid_resting_on_itself_is_parted;
#[path = "an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs"]
mod an_off_iso_line_on_a_spline_wall_imports_its_general_row;
#[path = "an_offset_carries_an_imported_record.rs"]
mod an_offset_carries_an_imported_record;
#[path = "an_open_arc_trims_inside_what_its_spline_covers.rs"]
mod an_open_arc_trims_inside_what_its_spline_covers;
#[path = "bands_of_one_round_wall_come_back.rs"]
mod bands_of_one_round_wall_come_back;
#[path = "cert1_r1_import_probes.rs"]
mod cert1_r1_import_probes;
#[path = "cert_n2r2_consumer_probes.rs"]
mod cert_n2r2_consumer_probes;
#[path = "chart_singularity_vertex.rs"]
mod chart_singularity_vertex;
#[path = "conic_cut_cones_read_back.rs"]
mod conic_cut_cones_read_back;
#[path = "corpus_fold.rs"]
mod corpus_fold;
#[path = "curve_promotion_report.rs"]
mod curve_promotion_report;
#[path = "cusp_round_trip.rs"]
mod cusp_round_trip;
#[path = "each_length_is_read_in_its_own_contexts_unit.rs"]
mod each_length_is_read_in_its_own_contexts_unit;
#[path = "each_part_is_read_at_its_own_uncertainty.rs"]
mod each_part_is_read_at_its_own_uncertainty;
#[path = "every_cell_says_what_it_is_of_the_file.rs"]
mod every_cell_says_what_it_is_of_the_file;
#[path = "freecad.rs"]
mod freecad;
#[path = "halfcap_pole.rs"]
mod halfcap_pole;
#[path = "hollow_bodies_round_trip.rs"]
mod hollow_bodies_round_trip;
#[path = "imported_loft_rim_offset.rs"]
mod imported_loft_rim_offset;
#[path = "inst_review_probes.rs"]
mod inst_review_probes;
#[path = "lamina_annulus_round_trip.rs"]
mod lamina_annulus_round_trip;
#[path = "nurbs_import.rs"]
mod nurbs_import;
#[path = "onb_wild_normal_census.rs"]
mod onb_wild_normal_census;
#[path = "one_record_forms_its_sets_first.rs"]
mod one_record_forms_its_sets_first;
#[path = "one_record_reads_facing_at_the_faces.rs"]
mod one_record_reads_facing_at_the_faces;
#[path = "p1b_r1_import_scan.rs"]
mod p1b_r1_import_scan;
#[path = "parser.rs"]
mod parser;
#[path = "per_part_gate_policy.rs"]
mod per_part_gate_policy;
#[path = "perf12_census_goldens.rs"]
mod perf12_census_goldens;
#[path = "placed_m7_8_instance.rs"]
mod placed_m7_8_instance;
#[path = "poleguard.rs"]
mod poleguard;
#[path = "poles_inside_a_seam_region.rs"]
mod poles_inside_a_seam_region;
#[path = "probe_dup.rs"]
mod probe_dup;
#[path = "probe_eps.rs"]
mod probe_eps;
#[path = "probe_fuzz.rs"]
mod probe_fuzz;
#[path = "probe_knot.rs"]
mod probe_knot;
#[path = "probe_mirror.rs"]
mod probe_mirror;
#[path = "probe_outer.rs"]
mod probe_outer;
#[path = "probe_refusals.rs"]
mod probe_refusals;
#[path = "probe_review.rs"]
mod probe_review;
#[path = "probe_sense.rs"]
mod probe_sense;
#[path = "probe_vol.rs"]
mod probe_vol;
#[path = "r1_dm1_probe.rs"]
mod r1_dm1_probe;
#[path = "recognize_pins.rs"]
mod recognize_pins;
#[path = "records_follow_the_file.rs"]
mod records_follow_the_file;
#[path = "rev_import_probe.rs"]
mod rev_import_probe;
#[path = "review_band_probes.rs"]
mod review_band_probes;
#[path = "review_k3_probe.rs"]
mod review_k3_probe;
#[path = "review_pole_vertex_probes.rs"]
mod review_pole_vertex_probes;
#[path = "review_probes.rs"]
mod review_probes;
#[path = "review_probes_m7_3.rs"]
mod review_probes_m7_3;
#[path = "review_r1_tier_gate_probes.rs"]
mod review_r1_tier_gate_probes;
#[path = "rods_of_nearly_one_radius_read_back.rs"]
mod rods_of_nearly_one_radius_read_back;
#[path = "roundtrip.rs"]
mod roundtrip;
#[path = "rw2_probes.rs"]
mod rw2_probes;
#[path = "s58_iso_rectangle.rs"]
mod s58_iso_rectangle;
#[path = "shell_openings_read_back.rs"]
mod shell_openings_read_back;
#[path = "shell_reads_a_chart_worn_both_ways.rs"]
mod shell_reads_a_chart_worn_both_ways;
#[path = "spiric_roundtrip.rs"]
mod spiric_roundtrip;
#[path = "split_iso_side.rs"]
mod split_iso_side;
#[path = "tcost_k3_import_certificate.rs"]
mod tcost_k3_import_certificate;
#[path = "the_interpretation_layer_reads_the_file_at_its_band.rs"]
mod the_interpretation_layer_reads_the_file_at_its_band;
#[path = "tier_gate.rs"]
mod tier_gate;
#[path = "two_records_of_one_round_surface_become_one.rs"]
mod two_records_of_one_round_surface_become_one;

#[path = "a_file_whose_wall_folds_over_its_cap_does_not_import.rs"]
mod a_file_whose_wall_folds_over_its_cap_does_not_import;
#[path = "verbs_chamfer_roundtrip.rs"]
mod verbs_chamfer_roundtrip;
#[path = "wall_column_structure.rs"]
mod wall_column_structure;
#[path = "what_is_not_read_is_refused_or_said.rs"]
mod what_is_not_read_is_refused_or_said;
#[path = "whole_torus_one_face.rs"]
mod whole_torus_one_face;
#[path = "wild.rs"]
mod wild;
#[path = "wrap_tip_review_witnesses.rs"]
mod wrap_tip_review_witnesses;

test_utils::every_suite_file_is_aggregated!();
