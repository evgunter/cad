//! Aggregated integration-test binary for `geom-core`.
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
// `tests/span_fixtures/mod.rs` — and every consumer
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
mod exact_q;
mod refusal;
mod sketch_equations;
mod span_fixtures;

#[path = "a_circle_reads_its_standing_off_a_torus_to_its_own_digits.rs"]
mod a_circle_reads_its_standing_off_a_torus_to_its_own_digits;
#[path = "a_claim_reads_alike_at_every_scalar.rs"]
mod a_claim_reads_alike_at_every_scalar;
#[path = "a_drives_table_and_what_is_outside_it.rs"]
mod a_drives_table_and_what_is_outside_it;
#[path = "a_length_is_past_the_band_alike_at_every_scalar.rs"]
mod a_length_is_past_the_band_alike_at_every_scalar;
#[path = "a_nodes_answer_at_the_symbolic_scalar_is_its_own.rs"]
mod a_nodes_answer_at_the_symbolic_scalar_is_its_own;
#[path = "a_plane_direction_crosses_a_records_map_as_lifted_does.rs"]
mod a_plane_direction_crosses_a_records_map_as_lifted_does;
#[path = "a_point_reads_its_foot_on_a_cone_to_its_own_digits.rs"]
mod a_point_reads_its_foot_on_a_cone_to_its_own_digits;
#[path = "a_point_reads_its_foot_on_an_axis_to_its_own_digits.rs"]
mod a_point_reads_its_foot_on_an_axis_to_its_own_digits;
#[path = "a_point_reads_its_standing_off_a_sphere_to_its_own_digits.rs"]
mod a_point_reads_its_standing_off_a_sphere_to_its_own_digits;
#[path = "a_remainder_is_known_only_to_its_bound.rs"]
mod a_remainder_is_known_only_to_its_bound;
#[path = "a_slope_that_rests_on_a_gap.rs"]
mod a_slope_that_rests_on_a_gap;
#[path = "a_slopes_sine_and_cosine_are_read_to_an_ulp.rs"]
mod a_slopes_sine_and_cosine_are_read_to_an_ulp;
#[path = "a_two_sided_reading_is_the_bands_alone.rs"]
mod a_two_sided_reading_is_the_bands_alone;
#[path = "a_value_with_no_expression_is_named_where_it_was_minted.rs"]
mod a_value_with_no_expression_is_named_where_it_was_minted;
#[path = "admission_families.rs"]
mod admission_families;
#[path = "agreeing_ladder_members_fuzz.rs"]
mod agreeing_ladder_members_fuzz;
#[path = "ambiguity_k_env.rs"]
mod ambiguity_k_env;
#[path = "band_tolerance.rs"]
mod band_tolerance;
#[path = "between_exact_fuzz.rs"]
mod between_exact_fuzz;
#[path = "cert3r1_poison_detail.rs"]
mod cert3r1_poison_detail;
#[path = "cert3r1_probes.rs"]
mod cert3r1_probes;
#[path = "certification_door_differential.rs"]
mod certification_door_differential;
#[path = "certified_door.rs"]
mod certified_door;
#[path = "coeffs_bit_identity.rs"]
mod coeffs_bit_identity;
#[path = "coeffs_bit_identity_ext.rs"]
mod coeffs_bit_identity_ext;
#[path = "coeffs_bit_identity_interval.rs"]
mod coeffs_bit_identity_interval;
#[path = "coeffs_pair_identity.rs"]
mod coeffs_pair_identity;
#[path = "d290_r2_probes.rs"]
mod d290_r2_probes;
#[path = "d8_knot_queries_adversarial.rs"]
mod d8_knot_queries_adversarial;
#[path = "decide_4_root_quotient_rows.rs"]
mod decide_4_root_quotient_rows;
#[path = "decoration_seam.rs"]
mod decoration_seam;
#[path = "enclosure_mints.rs"]
mod enclosure_mints;
#[path = "eps_provenance.rs"]
mod eps_provenance;
#[path = "flagged_census.rs"]
mod flagged_census;
#[path = "interval_backend_differential.rs"]
mod interval_backend_differential;
#[path = "interval_band.rs"]
mod interval_band;
#[path = "interval_exact_fuzz.rs"]
mod interval_exact_fuzz;
#[path = "interval_type_default_build.rs"]
mod interval_type_default_build;
#[path = "k_stats_doors.rs"]
mod k_stats_doors;
#[path = "k_stats_roles.rs"]
mod k_stats_roles;
#[path = "knot_queries_differential.rs"]
mod knot_queries_differential;
#[path = "less_sin_rows.rs"]
mod less_sin_rows;
#[path = "loose_knots_span_fuzz.rs"]
mod loose_knots_span_fuzz;
#[path = "m10_7_r1_retag_probe.rs"]
mod m10_7_r1_retag_probe;
#[path = "m10_7_r1_sym_probes.rs"]
mod m10_7_r1_sym_probes;
#[path = "m5_pr1_refusal_conservation.rs"]
mod m5_pr1_refusal_conservation;
#[path = "m5_pr7b_tensor_compose.rs"]
mod m5_pr7b_tensor_compose;
#[path = "normalize_prescale_review_rows.rs"]
mod normalize_prescale_review_rows;
#[path = "review_band_door.rs"]
mod review_band_door;
#[path = "review_bound_side.rs"]
mod review_bound_side;
#[path = "review_m0_pr2.rs"]
mod review_m0_pr2;
#[path = "review_m0_pr3.rs"]
mod review_m0_pr3;
#[path = "review_m0_pr4.rs"]
mod review_m0_pr4;
#[path = "review_m0_pr5.rs"]
mod review_m0_pr5;
#[path = "review_m0_pr6.rs"]
mod review_m0_pr6;
#[path = "review_m2_pr7_k.rs"]
mod review_m2_pr7_k;
#[path = "review_m5_pr1_launder.rs"]
mod review_m5_pr1_launder;
#[path = "review_m5_pr2_scratch.rs"]
mod review_m5_pr2_scratch;
#[path = "review_m5_pr2_scratch_hull.rs"]
mod review_m5_pr2_scratch_hull;
#[path = "review_m5_pr7_svd.rs"]
mod review_m5_pr7_svd;
#[path = "review_m5_pr7b_tensor.rs"]
mod review_m5_pr7b_tensor;
#[path = "review_margin_probe.rs"]
mod review_margin_probe;
#[path = "review_two_doors_2.rs"]
mod review_two_doors_2;
#[path = "ring0_review_probes.rs"]
mod ring0_review_probes;
#[path = "ring2_r2_probes.rs"]
mod ring2_r2_probes;
#[path = "span_basis_identity.rs"]
mod span_basis_identity;
#[path = "span_hull_window.rs"]
mod span_hull_window;
#[path = "span_newtype.rs"]
mod span_newtype;
#[path = "spline_hull.rs"]
mod spline_hull;
#[path = "sym11_witness_kind_interval_rows.rs"]
mod sym11_witness_kind_interval_rows;
#[path = "sym11_witness_kind_rows.rs"]
mod sym11_witness_kind_rows;
#[path = "sym_9_retry_rows.rs"]
mod sym_9_retry_rows;
#[path = "sym_constant_denominator_rows.rs"]
mod sym_constant_denominator_rows;
#[path = "sym_contradiction_instrument_rows.rs"]
mod sym_contradiction_instrument_rows;
#[path = "sym_deferred_rows.rs"]
mod sym_deferred_rows;
#[path = "sym_drive_memo.rs"]
mod sym_drive_memo;
#[path = "sym_resting_rows.rs"]
mod sym_resting_rows;
#[path = "sym_root_rows.rs"]
mod sym_root_rows;
#[path = "sym_rule_e_rows.rs"]
mod sym_rule_e_rows;
#[path = "sym_rule_f_interval_rows.rs"]
mod sym_rule_f_interval_rows;
#[path = "sym_rule_f_rows.rs"]
mod sym_rule_f_rows;
#[path = "the_gap_reads_the_difference.rs"]
mod the_gap_reads_the_difference;
#[path = "the_reader_door.rs"]
mod the_reader_door;
#[path = "the_reader_door_review.rs"]
mod the_reader_door_review;
#[path = "tolerance_init.rs"]
mod tolerance_init;

test_utils::every_suite_file_is_aggregated!();

#[path = "cert4r2_probes.rs"]
mod cert4r2_probes;

#[path = "homotopy.rs"]
mod homotopy;

#[path = "one_axis_weight_oracle.rs"]
mod one_axis_weight_oracle;

#[path = "period_fold_centred.rs"]
mod period_fold_centred;

#[path = "cert4r1_probe_period.rs"]
mod cert4r1_probe_period;

#[path = "r1_p2_onb_probes.rs"]
mod r1_p2_onb_probes;
#[path = "r2_cert3_probes.rs"]
mod r2_cert3_probes;
#[path = "rate_pair_doors.rs"]
mod rate_pair_doors;

#[path = "cert3_evidence.rs"]
mod cert3_evidence;

#[path = "m10_7_r2_sym_probes.rs"]
mod m10_7_r2_sym_probes;

#[path = "unit_segment.rs"]
mod unit_segment;

#[path = "props1_evidence.rs"]
mod props1_evidence;

#[path = "m10_8_r1_sym_probes.rs"]
mod m10_8_r1_sym_probes;
#[path = "props1_review_rows.rs"]
mod props1_review_rows;

#[path = "m10_8_r2_sym_probes.rs"]
mod m10_8_r2_sym_probes;

#[path = "m10_9_r1_sym_probes.rs"]
mod m10_9_r1_sym_probes;

#[path = "m10_9_r2_sym_probes.rs"]
mod m10_9_r2_sym_probes;

#[path = "m10_10_atan2_interval.rs"]
mod m10_10_atan2_interval;

#[path = "m10_10_r1_sym_probes.rs"]
mod m10_10_r1_sym_probes;
#[path = "m10_10_r2_probes.rs"]
mod m10_10_r2_probes;
#[path = "polar_enclosure_contains_the_polar_factor.rs"]
mod polar_enclosure_contains_the_polar_factor;
#[path = "shape_report_render_budget.rs"]
mod shape_report_render_budget;
#[path = "sym_square_read_review.rs"]
mod sym_square_read_review;
