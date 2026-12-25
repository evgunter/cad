//! Aggregated integration-test binary for `geom`.
//!
//! Every suite under `tests/` is included here VERBATIM via `#[path]`,
//! so this one binary stands in for one test target per suite. The
//! files themselves are untouched: each keeps its own `//!` docs and its
//! inner attributes (`#![cfg(feature = "probe")]` and friends work as
//! module-level attributes).
//!
//! The suite count is deliberately NOT restated in prose here:
//! `every_suite_file_is_aggregated` below checks this file against the
//! directory on every run, and a number written out beside it is a
//! second, unchecked copy of a set the compiler already knows.
//!
//! The suites are grouped in `tests/curves/` and `tests/surfaces/`,
//! mirroring the crate's two modules — the two halves were separate
//! crates and their suite names collide (`boxes.rs`,
//! `span_window_pairing.rs`, `review_m5_pr3_attack*.rs`,
//! `decoration_certified_coords.rs`). A suite does NOT carry a
//! `mod <helper>;` line of its own: the shared helper trees are declared
//! once, below, as modules of THIS root, and a suite that wants one says
//! `use crate::<group>::<helper>;`. One declaration means one parse, one
//! resolve, one type-check and one codegen of that helper per binary
//! instead of one per including suite.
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
//! ADDING A SUITE: drop the file in `tests/curves/` or
//! `tests/surfaces/` AND add a `#[path]` line below. `autotests = false`
//! in Cargo.toml means a file that is not listed here does not compile
//! and does not run — `every_suite_file_is_aggregated` below fails
//! loudly if you forget.
//!
//! Test IDs gain a module prefix (`curves_projection::round_trip` rather
//! than `round_trip`, under binary `all` rather than binary
//! `projection`); the set of tests is otherwise identical.

// The shared helper trees, declared ONCE for the whole binary. This one
// lives INSIDE a group directory (`tests/curves/n1r2_fixtures/mod.rs`),
// so it is declared inside an inline `mod curves` block: an inline
// module extends the directory its children resolve against, which is
// what puts `tests/curves/` on the path. Every consumer reaches that one
// instance through `use crate::curves::n1r2_fixtures;`.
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
mod curves {
    pub mod meter_fixture;
    pub mod n1r2_fixtures;
}
mod exact_q;

// ---- curves ----
#[path = "curves/a_closed_splines_length.rs"]
mod curves_a_closed_splines_length;
#[path = "curves/accel_upper_bound.rs"]
mod curves_accel_upper_bound;
#[path = "curves/anchored_resolution.rs"]
mod curves_anchored_resolution;
#[path = "curves/arc_window_adversarial.rs"]
mod curves_arc_window_adversarial;
#[path = "curves/belly_after_turns.rs"]
mod curves_belly_after_turns;
#[path = "curves/boxes.rs"]
mod curves_boxes;
#[path = "curves/compose.rs"]
mod curves_compose;
#[path = "curves/cover_box_against_the_whole_span_eval.rs"]
mod curves_cover_box_against_the_whole_span_eval;
#[path = "curves/curve3_r1_probes.rs"]
mod curves_curve3_r1_probes;
#[path = "curves/curvo_oracle.rs"]
mod curves_curvo_oracle;
#[path = "curves/decoration_certified_coords.rs"]
mod curves_decoration_certified_coords;
#[path = "curves/derivative_at_is_ders1s.rs"]
mod curves_derivative_at_is_ders1s;
#[path = "curves/ders1_from.rs"]
mod curves_ders1_from;
#[path = "curves/ders1_meter.rs"]
mod curves_ders1_meter;
#[path = "curves/ders1_r2_probes.rs"]
mod curves_ders1_r2_probes;
#[path = "curves/directional_extent.rs"]
mod curves_directional_extent;
#[path = "curves/domain_door.rs"]
mod curves_domain_door;
#[path = "curves/elevation_conditioning.rs"]
mod curves_elevation_conditioning;
#[path = "curves/fit_certify.rs"]
mod curves_fit_certify;
#[path = "curves/fitting.rs"]
mod curves_fitting;
#[path = "curves/held_weights_and_knots.rs"]
mod curves_held_weights_and_knots;
#[path = "curves/hull_circle_rehearsal.rs"]
mod curves_hull_circle_rehearsal;
#[path = "curves/knot_algebra_at_interval.rs"]
mod curves_knot_algebra_at_interval;
#[path = "curves/lt_r1_probes.rs"]
mod curves_lt_r1_probes;
#[path = "curves/m5_pr7_speed_meter.rs"]
mod curves_m5_pr7_speed_meter;
#[path = "curves/m8_14_long_turn_meter.rs"]
mod curves_m8_14_long_turn_meter;
#[path = "curves/n1r1_c24_dump.rs"]
mod curves_n1r1_c24_dump;
#[path = "curves/n1r1_c24_meter.rs"]
mod curves_n1r1_c24_meter;
#[path = "curves/n1r1_lift_probes.rs"]
mod curves_n1r1_lift_probes;
#[path = "curves/n1r2_bench.rs"]
mod curves_n1r2_bench;
#[path = "curves/n1r2_dump.rs"]
mod curves_n1r2_dump;
#[path = "curves/n1r2_lift_probes.rs"]
mod curves_n1r2_lift_probes;
#[path = "curves/n1r2_lift_probes_interval.rs"]
mod curves_n1r2_lift_probes_interval;
#[path = "curves/nearest_on.rs"]
mod curves_nearest_on;
#[path = "curves/nurbs_differential.rs"]
mod curves_nurbs_differential;
#[path = "curves/nurbs_interval.rs"]
mod curves_nurbs_interval;
#[path = "curves/one_foot_exact.rs"]
mod curves_one_foot_exact;
#[path = "curves/param_near.rs"]
mod curves_param_near;
#[path = "curves/param_near_interval.rs"]
mod curves_param_near_interval;
#[path = "curves/piece_coverage_meter.rs"]
mod curves_piece_coverage_meter;
#[path = "curves/projection.rs"]
mod curves_projection;
#[path = "curves/quotient_bound.rs"]
mod curves_quotient_bound;
#[path = "curves/r2_lt_probes.rs"]
mod curves_r2_lt_probes;
#[path = "curves/review_knots_weights_seal.rs"]
mod curves_review_knots_weights_seal;
#[path = "curves/review_m5_pr2_e2e.rs"]
mod curves_review_m5_pr2_e2e;
#[path = "curves/review_m5_pr3_attack.rs"]
mod curves_review_m5_pr3_attack;
#[path = "curves/review_m5_pr3_attack_interval.rs"]
mod curves_review_m5_pr3_attack_interval;
#[path = "curves/review_m5_pr4_adversarial.rs"]
mod curves_review_m5_pr4_adversarial;
#[path = "curves/same_content.rs"]
mod curves_same_content;
#[path = "curves/second_derivative.rs"]
mod curves_second_derivative;
#[path = "curves/span_window_pairing.rs"]
mod curves_span_window_pairing;
#[path = "curves/speed_upper_bound.rs"]
mod curves_speed_upper_bound;
#[path = "curves/split_at.rs"]
mod curves_split_at;
#[path = "curves/swaying_corner_meter.rs"]
mod curves_swaying_corner_meter;
#[path = "depth_gap_rounding.rs"]
mod depth_gap_rounding;
#[path = "dual_foot_tangent.rs"]
mod dual_foot_tangent;
#[path = "net_finiteness.rs"]
mod net_finiteness;
#[path = "net_finiteness_interval.rs"]
mod net_finiteness_interval;
#[path = "r2_turn_probes.rs"]
mod r2_turn_probes;
#[path = "review_turn_follow_ups_probes.rs"]
mod review_turn_follow_ups_probes;
#[path = "span_bit_identity.rs"]
mod span_bit_identity;
#[path = "span_bit_identity_ext.rs"]
mod span_bit_identity_ext;

// ---- surfaces ----
#[path = "surfaces/boxes.rs"]
mod surfaces_boxes;
#[path = "surfaces/decoration_certified_coords.rs"]
mod surfaces_decoration_certified_coords;
#[path = "surfaces/inversion.rs"]
mod surfaces_inversion;
#[path = "surfaces/m5_pr7_ders3.rs"]
mod surfaces_m5_pr7_ders3;
#[path = "surfaces/m5_pr7_surface_projection.rs"]
mod surfaces_m5_pr7_surface_projection;
#[path = "surfaces/nurbs_surface.rs"]
mod surfaces_nurbs_surface;
#[path = "surfaces/nurbs_surface_interval.rs"]
mod surfaces_nurbs_surface_interval;
#[path = "surfaces/poison_parameter.rs"]
mod surfaces_poison_parameter;
#[path = "surfaces/rect_enclosure.rs"]
mod surfaces_rect_enclosure;
#[path = "surfaces/review_10890_slope_probes.rs"]
mod surfaces_review_10890_slope_probes;
#[path = "surfaces/review_m2_pr1.rs"]
mod surfaces_review_m2_pr1;
#[path = "surfaces/review_m2_pr1_interval.rs"]
mod surfaces_review_m2_pr1_interval;
#[path = "surfaces/review_m5_pr3_attack.rs"]
mod surfaces_review_m5_pr3_attack;
#[path = "surfaces/review_m5_pr3_attack_interval.rs"]
mod surfaces_review_m5_pr3_attack_interval;
#[path = "surfaces/s32_jet_projection.rs"]
mod surfaces_s32_jet_projection;
#[path = "surfaces/second_quotients.rs"]
mod surfaces_second_quotients;
#[path = "surfaces/span_window_pairing.rs"]
mod surfaces_span_window_pairing;
#[path = "surfaces/stretch_floor.rs"]
mod surfaces_stretch_floor;
#[path = "surfaces/stretch_sup.rs"]
mod surfaces_stretch_sup;
#[path = "surfaces/value_views.rs"]
mod surfaces_value_views;

test_utils::every_suite_file_is_aggregated!();
#[path = "a_scaled_knot_vector_keeps_its_curve.rs"]
mod a_scaled_knot_vector_keeps_its_curve;
#[path = "curves/n3r2_c24_meter.rs"]
mod curves_n3r2_c24_meter;
#[path = "curves/n3r2_probes.rs"]
mod curves_n3r2_probes;
#[path = "n3r1_probes.rs"]
mod n3r1_probes;
