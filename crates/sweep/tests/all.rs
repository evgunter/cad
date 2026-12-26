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
mod mate2_common;
mod reversal_contract;
mod revolve_common;
mod seam_region_common;

#[path = "a_lofted_cylinder_less_a_ball_holds_its_volume.rs"]
mod a_lofted_cylinder_less_a_ball_holds_its_volume;
#[path = "a_rim_notch_in_a_lofted_wall_holds_its_volume.rs"]
mod a_rim_notch_in_a_lofted_wall_holds_its_volume;
#[path = "a_wall_against_itself_at_its_collapsed_side.rs"]
mod a_wall_against_itself_at_its_collapsed_side;
#[path = "an_approximated_face_is_embedded_as_its_fit.rs"]
mod an_approximated_face_is_embedded_as_its_fit;
#[path = "offc_r1_probes.rs"]
mod offc_r1_probes;
#[path = "offd_r1_probes.rs"]
mod offd_r1_probes;
#[path = "saddle_wall_offset_fit.rs"]
mod saddle_wall_offset_fit;
#[path = "band_closed_mixed_chain_shapes.rs"]
mod band_closed_mixed_chain_shapes;
#[path = "band_mixed_corner.rs"]
mod band_mixed_corner;
#[path = "band_open_mixed_chain.rs"]
mod band_open_mixed_chain;
#[path = "band_mixed_vertex.rs"]
mod band_mixed_vertex;
#[path = "band_planar_cut_off.rs"]
mod band_planar_cut_off;
#[path = "band_planar_mitre.rs"]
mod band_planar_mitre;
#[path = "band_turn_overrun_probe.rs"]
mod band_turn_overrun_probe;
#[path = "band_turn_overrun_verdict.rs"]
mod band_turn_overrun_verdict;
#[path = "stepcost_rows.rs"]
mod stepcost_rows;
#[path = "self_intersection_proves_injectivity.rs"]
mod self_intersection_proves_injectivity;

#[path = "encl_curved_loft_shell.rs"]
mod encl_curved_loft_shell;
#[path = "shell_cavity_embedded.rs"]
mod shell_cavity_embedded;
#[path = "shell_general_door.rs"]
mod shell_general_door;


test_utils::every_suite_file_is_aggregated!();

#[path = "m8_3_rational_volume.rs"]
mod m8_3_rational_volume;







































#[path = "shell7_common.rs"]
mod shell7_common;

#[path = "shell8_common.rs"]
mod shell8_common;

#[path = "shell7_seam_corner.rs"]
mod shell7_seam_corner;































#[path = "a_cut_loft_unites_again.rs"]
mod a_cut_loft_unites_again;
#[path = "a_slab_over_a_box_is_embedded.rs"]
mod a_slab_over_a_box_is_embedded;
#[path = "volume_premises_door_bodies.rs"]
mod volume_premises_door_bodies;


#[path = "a_cross_drilled_rod_is_embedded.rs"]
mod a_cross_drilled_rod_is_embedded;
#[path = "small_turned_parts_are_embedded.rs"]
mod small_turned_parts_are_embedded;

#[path = "a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume.rs"]
mod a_pinned_lofts_wall_cut_at_its_rim_holds_its_volume;
#[path = "shell_drafted_cup.rs"]
mod shell_drafted_cup;
#[path = "shell_measured_common.rs"]
mod shell_measured_common;
#[path = "shell_rounded_box.rs"]
mod shell_rounded_box;

