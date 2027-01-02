//! Aggregated integration-test binary for `profile`.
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

#[path = "a_boxed_rectangle_validates.rs"]
mod a_boxed_rectangle_validates;
#[path = "a_filleted_rectangle_along_its_axes_validates_over_a_box.rs"]
mod a_filleted_rectangle_along_its_axes_validates_over_a_box;
#[path = "a_fillets_run_in_reaches_its_end.rs"]
mod a_fillets_run_in_reaches_its_end;
#[path = "a_lifted_direction_encloses_a_unit.rs"]
mod a_lifted_direction_encloses_a_unit;
#[path = "a_line_records_its_stride.rs"]
mod a_line_records_its_stride;
#[path = "a_radius_is_decided_before_it_is_read.rs"]
mod a_radius_is_decided_before_it_is_read;
#[path = "a_segment_names_the_zero_its_verb_chose_it_on.rs"]
mod a_segment_names_the_zero_its_verb_chose_it_on;
#[path = "a_shallow_crossing_beside_a_corner_is_the_corners_own.rs"]
mod a_shallow_crossing_beside_a_corner_is_the_corners_own;
#[path = "a_stored_line_reaches_its_end.rs"]
mod a_stored_line_reaches_its_end;
#[path = "a_thin_loop_is_read_by_its_gaps.rs"]
mod a_thin_loop_is_read_by_its_gaps;
#[path = "a_third_corner_is_read_from_any_start.rs"]
mod a_third_corner_is_read_from_any_start;
#[path = "an_arc_past_the_rounding_reach_is_refused.rs"]
mod an_arc_past_the_rounding_reach_is_refused;
#[path = "arc_fillet.rs"]
mod arc_fillet;
#[path = "arc_leg_full_turn.rs"]
mod arc_leg_full_turn;
#[path = "arc_modes_at_directed.rs"]
mod arc_modes_at_directed;
#[path = "arc_onto.rs"]
mod arc_onto;
#[path = "arc_read_back_sweep.rs"]
mod arc_read_back_sweep;
#[path = "arc_spec_census.rs"]
mod arc_spec_census;
#[path = "arc_to_end.rs"]
mod arc_to_end;
#[path = "arcs_drawn_on_one_circle_in_rounded_points_validate.rs"]
mod arcs_drawn_on_one_circle_in_rounded_points_validate;
#[path = "blend7_review_probes.rs"]
mod blend7_review_probes;
#[path = "bool11_probes.rs"]
mod bool11_probes;
#[path = "chain_shape_pieces.rs"]
mod chain_shape_pieces;
#[path = "chain_shape_random.rs"]
mod chain_shape_random;
#[path = "deferred_refusal_step.rs"]
mod deferred_refusal_step;
#[path = "fillet_constructions.rs"]
mod fillet_constructions;
#[path = "fillet_decided_tangency.rs"]
mod fillet_decided_tangency;
#[path = "fillet_refusal_envelope.rs"]
mod fillet_refusal_envelope;
#[path = "fused_end_and_radius.rs"]
mod fused_end_and_radius;
#[path = "review_fillet_attr_r1_probes.rs"]
mod review_fillet_attr_r1_probes;
#[path = "review_fillet_attr_r2_probes.rs"]
mod review_fillet_attr_r2_probes;
#[path = "review_fillet_overrun_nearest_fit_r1_probes.rs"]
mod review_fillet_overrun_nearest_fit_r1_probes;
#[path = "review_fillet_overrun_nearest_fit_r2_probes.rs"]
mod review_fillet_overrun_nearest_fit_r2_probes;
#[path = "two_arcs_beside_a_shallow_crossing.rs"]
mod two_arcs_beside_a_shallow_crossing;

#[path = "bool12_probes.rs"]
mod bool12_probes;

#[path = "bool12_r1_probes.rs"]
mod bool12_r1_probes;

#[path = "a_reversed_constructed_loop_keeps_its_joints.rs"]
mod a_reversed_constructed_loop_keeps_its_joints;
#[path = "bool12r2_probes.rs"]
mod bool12r2_probes;
#[path = "bool8_r1_probes.rs"]
mod bool8_r1_probes;
#[path = "bool9_probes.rs"]
mod bool9_probes;
#[path = "bool9r1_probes.rs"]
mod bool9r1_probes;
#[path = "canonical_invariance.rs"]
mod canonical_invariance;
#[path = "cert4r1_e2e.rs"]
mod cert4r1_e2e;
#[path = "cert4r2_e2e.rs"]
mod cert4r2_e2e;
#[path = "cusp_joints.rs"]
mod cusp_joints;
#[path = "ellipse_pairs.rs"]
mod ellipse_pairs;
#[path = "ellipse_segment.rs"]
mod ellipse_segment;
#[path = "ellipse_to.rs"]
mod ellipse_to;
#[path = "enclose_refusal_r2_probes.rs"]
mod enclose_refusal_r2_probes;
#[path = "fillet_centre.rs"]
mod fillet_centre;
#[path = "fillet_overrun_nearest_fit.rs"]
mod fillet_overrun_nearest_fit;
#[path = "fillet_recourse_followability.rs"]
mod fillet_recourse_followability;
#[path = "fillet_stored_tangency.rs"]
mod fillet_stored_tangency;
#[path = "gate_endings.rs"]
mod gate_endings;
#[path = "gate_kinds_followed.rs"]
mod gate_kinds_followed;
#[path = "generic_replay.rs"]
mod generic_replay;
#[path = "guided_replay.rs"]
mod guided_replay;
#[path = "hairpin_fillet_radius.rs"]
mod hairpin_fillet_radius;
#[path = "interval_lane.rs"]
mod interval_lane;
#[path = "junction_turn_lever.rs"]
mod junction_turn_lever;
#[path = "lift_census.rs"]
mod lift_census;
#[path = "line_to_a_coordinate.rs"]
mod line_to_a_coordinate;
#[path = "line_to_along_a_heading.rs"]
mod line_to_along_a_heading;
#[path = "onarc_probe.rs"]
mod onarc_probe;
#[path = "one_segment_loop.rs"]
mod one_segment_loop;
#[path = "open_path.rs"]
mod open_path;
#[path = "path_differential.rs"]
mod path_differential;
#[path = "path_program.rs"]
mod path_program;
#[path = "path_property.rs"]
mod path_property;
#[path = "pen.rs"]
mod pen;
#[path = "prefix_emission.rs"]
mod prefix_emission;
#[path = "r1_bool11_review_probes.rs"]
mod r1_bool11_review_probes;
#[path = "r2_bool11_review_probes.rs"]
mod r2_bool11_review_probes;
#[path = "r2_bool9_review_probes.rs"]
mod r2_bool9_review_probes;
#[path = "raw_door_census.rs"]
mod raw_door_census;
#[path = "recorded_directions.rs"]
mod recorded_directions;
#[path = "review_fillet_recourse_arm_r2_probes.rs"]
mod review_fillet_recourse_arm_r2_probes;
#[path = "unclosed_chain_review.rs"]
mod unclosed_chain_review;
#[path = "whole_ellipse.rs"]
mod whole_ellipse;

#[path = "review_r2_differential.rs"]
mod review_r2_differential;

#[path = "regions.rs"]
mod regions;
#[path = "rejections.rs"]
mod rejections;
#[path = "review_fillet_recourse_arm_r1_probes.rs"]
mod review_fillet_recourse_arm_r1_probes;
#[path = "review_fillet_stored_tangency_r1_probes.rs"]
mod review_fillet_stored_tangency_r1_probes;
#[path = "review_m2_pr2.rs"]
mod review_m2_pr2;
#[path = "review_m2_pr2_consumers.rs"]
mod review_m2_pr2_consumers;
#[path = "review_m2_pr2_probe.rs"]
mod review_m2_pr2_probe;
#[path = "review_s2.rs"]
mod review_s2;
#[path = "review_s2_probe.rs"]
mod review_s2_probe;
#[path = "review_s6_probe.rs"]
mod review_s6_probe;
#[path = "review_s8_probe.rs"]
mod review_s8_probe;
#[path = "round_leg.rs"]
mod round_leg;
#[path = "scalar_channels.rs"]
mod scalar_channels;
#[path = "scalar_channels_probe.rs"]
mod scalar_channels_probe;
#[path = "scalar_lift_door.rs"]
mod scalar_lift_door;
#[path = "seal.rs"]
mod seal;
#[path = "sketch_plane.rs"]
mod sketch_plane;
#[path = "table_arcs_inside_scene_resolution.rs"]
mod table_arcs_inside_scene_resolution;
#[path = "table_guided_validation.rs"]
mod table_guided_validation;
#[path = "tangent_arc_near_a_full_turn.rs"]
mod tangent_arc_near_a_full_turn;
#[path = "tangent_arc_on_the_ray.rs"]
mod tangent_arc_on_the_ray;
#[path = "tangent_joints.rs"]
mod tangent_joints;
#[path = "validate_ok.rs"]
mod validate_ok;
#[path = "validate_ok_probe.rs"]
mod validate_ok_probe;
#[path = "validated_map.rs"]
mod validated_map;

test_utils::every_suite_file_is_aggregated!();
#[path = "review_fillet_e2_probes.rs"]
mod review_fillet_e2_probes;
#[path = "review_fillet_stored_tangency_r2_probes.rs"]
mod review_fillet_stored_tangency_r2_probes;

#[path = "cusp_fillet_keeps_its_leg.rs"]
mod cusp_fillet_keeps_its_leg;

#[path = "fillet_radius_at_anchor.rs"]
mod fillet_radius_at_anchor;
#[path = "fillet_run_fit.rs"]
mod fillet_run_fit;

#[path = "a_one_circle_loop_is_read_as_its_disc_only_when_simple.rs"]
mod a_one_circle_loop_is_read_as_its_disc_only_when_simple;
#[path = "a_recorded_radial_points_at_its_own_vertex.rs"]
mod a_recorded_radial_points_at_its_own_vertex;
#[path = "an_outlines_rounding_does_not_grow_with_its_length.rs"]
mod an_outlines_rounding_does_not_grow_with_its_length;
#[path = "circle_disc_containment_review.rs"]
mod circle_disc_containment_review;
#[path = "review_2_11210.rs"]
mod review_2_11210;
