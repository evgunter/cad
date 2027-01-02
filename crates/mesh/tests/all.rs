//! Aggregated integration-test binary for `mesh`.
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
mod euler_cube_support;

#[path = "a_certified_mesh_is_within_delta_far_from_the_origin.rs"]
mod a_certified_mesh_is_within_delta_far_from_the_origin;
#[path = "a_cut_beside_a_bound_cell_meshes.rs"]
mod a_cut_beside_a_bound_cell_meshes;
#[path = "a_cut_sphere_wedge_meshes.rs"]
mod a_cut_sphere_wedge_meshes;
#[path = "a_face_across_its_walls_seam_meshes.rs"]
mod a_face_across_its_walls_seam_meshes;
#[path = "a_filleted_rods_cap_meshes.rs"]
mod a_filleted_rods_cap_meshes;
#[path = "a_fraction_of_a_turn_counts_alike.rs"]
mod a_fraction_of_a_turn_counts_alike;
#[path = "a_merged_spline_wall_meshes.rs"]
mod a_merged_spline_wall_meshes;
#[path = "a_remnant_keeps_its_seam.rs"]
mod a_remnant_keeps_its_seam;
#[path = "a_ring_outside_its_face_refuses.rs"]
mod a_ring_outside_its_face_refuses;
#[path = "a_section_by_a_pole_is_embedded.rs"]
mod a_section_by_a_pole_is_embedded;
#[path = "a_solid_mesh_bounds_a_region.rs"]
mod a_solid_mesh_bounds_a_region;
#[path = "a_solid_mesh_bounds_a_region_fuzz.rs"]
mod a_solid_mesh_bounds_a_region_fuzz;
#[path = "a_turned_seam_meshes.rs"]
mod a_turned_seam_meshes;
#[path = "budget_meter.rs"]
mod budget_meter;
#[path = "d9_mesh_goldens.rs"]
mod d9_mesh_goldens;
#[path = "errors.rs"]
mod errors;
#[path = "exact_vs_mesh.rs"]
mod exact_vs_mesh;
#[path = "genus.rs"]
mod genus;
#[path = "iso_rectangle_door.rs"]
mod iso_rectangle_door;
#[path = "issue111_az_needle.rs"]
mod issue111_az_needle;
#[path = "issue1362_band_placement.rs"]
mod issue1362_band_placement;
#[path = "issue303_signed_volume_recentring.rs"]
mod issue303_signed_volume_recentring;
#[path = "issue555_subfloor_cap.rs"]
mod issue555_subfloor_cap;
#[path = "issue685_nu1_sizing.rs"]
mod issue685_nu1_sizing;
#[path = "issue896_pole_guard.rs"]
mod issue896_pole_guard;
#[path = "issue897_s65_cost.rs"]
mod issue897_s65_cost;
#[path = "k_funnel_composition.rs"]
mod k_funnel_composition;
#[path = "lift_probes.rs"]
mod lift_probes;
#[path = "lofted_circle.rs"]
mod lofted_circle;
#[path = "loops_the_meridian_guard_admits.rs"]
mod loops_the_meridian_guard_admits;
#[path = "loops_with_no_rim.rs"]
mod loops_with_no_rim;
#[path = "m5_pr11_trimmed.rs"]
mod m5_pr11_trimmed;
#[path = "m5_s10_face_sense.rs"]
mod m5_s10_face_sense;
#[path = "m5_s11_concave_sense.rs"]
mod m5_s11_concave_sense;
#[path = "m7_nurbs_trimmed.rs"]
mod m7_nurbs_trimmed;
#[path = "meridian_free_face.rs"]
mod meridian_free_face;
#[path = "mesh10r1_digest.rs"]
mod mesh10r1_digest;
#[path = "mesh10r1_probes.rs"]
mod mesh10r1_probes;
#[path = "mesh10r2_digest.rs"]
mod mesh10r2_digest;
#[path = "mesh10r2_probes.rs"]
mod mesh10r2_probes;
#[path = "mesh11_arc_branch.rs"]
mod mesh11_arc_branch;
#[path = "mesh11r1_probes.rs"]
mod mesh11r1_probes;
#[path = "mesh11r2_probes.rs"]
mod mesh11r2_probes;
#[path = "mesh12_rim_row_reach.rs"]
mod mesh12_rim_row_reach;
#[path = "mesh7r1_probes.rs"]
mod mesh7r1_probes;
#[path = "mesh8r1_probes.rs"]
mod mesh8r1_probes;
#[path = "mesh8r2_probes.rs"]
mod mesh8r2_probes;
#[path = "newell_probes.rs"]
mod newell_probes;
#[path = "one_division.rs"]
mod one_division;
#[path = "patch_memo.rs"]
mod patch_memo;
#[path = "perf1_torus_sizing.rs"]
mod perf1_torus_sizing;
#[path = "placed_balls.rs"]
mod placed_balls;
#[path = "prisms.rs"]
mod prisms;
#[path = "probe_review.rs"]
mod probe_review;
#[path = "profile_overrides.rs"]
mod profile_overrides;
#[path = "quadric_pair_sections.rs"]
mod quadric_pair_sections;
#[path = "r1_probe_bool_route.rs"]
mod r1_probe_bool_route;
#[path = "r1_probe_hash.rs"]
mod r1_probe_hash;
#[path = "r1_probes_issue303.rs"]
mod r1_probes_issue303;
#[path = "r2_bool_door.rs"]
mod r2_bool_door;
#[path = "r2_bytes.rs"]
mod r2_bytes;
#[path = "r2_cert9_probes.rs"]
mod r2_cert9_probes;
#[path = "r2_mesh2_probes.rs"]
mod r2_mesh2_probes;
#[path = "r2_mesh6_probes.rs"]
mod r2_mesh6_probes;
#[path = "r2_split_door.rs"]
mod r2_split_door;
#[path = "reach_probes.rs"]
mod reach_probes;
#[path = "review_m2_pr6_cert_oracle.rs"]
mod review_m2_pr6_cert_oracle;
#[path = "review_m2_pr6_checkmesh_audit.rs"]
mod review_m2_pr6_checkmesh_audit;
#[path = "review_m2_pr6_determinism.rs"]
mod review_m2_pr6_determinism;
#[path = "review_m2_pr6_errors.rs"]
mod review_m2_pr6_errors;
#[path = "review_m2_pr6_walk_shapes.rs"]
mod review_m2_pr6_walk_shapes;
#[path = "revolves.rs"]
mod revolves;
#[path = "rowless_cylinders.rs"]
mod rowless_cylinders;
#[path = "sizing_theorem_rows.rs"]
mod sizing_theorem_rows;
#[path = "spline_section_trims.rs"]
mod spline_section_trims;
#[path = "swept_faces_split_and_placed.rs"]
mod swept_faces_split_and_placed;
#[path = "the_one_face_ball.rs"]
mod the_one_face_ball;
#[path = "wedge.rs"]
mod wedge;
#[path = "winding_rows.rs"]
mod winding_rows;

test_utils::every_suite_file_is_aggregated!();

#[path = "r2_mesh7_probes.rs"]
mod r2_mesh7_probes;
#[path = "r2_sense_e2e.rs"]
mod r2_sense_e2e;

#[path = "a_rim_corner_is_the_lifts.rs"]
mod a_rim_corner_is_the_lifts;
#[path = "a_seamless_band_refuses_its_outer_loop.rs"]
mod a_seamless_band_refuses_its_outer_loop;
#[path = "a_section_edge_is_searched_once.rs"]
mod a_section_edge_is_searched_once;
#[path = "a_spline_wall_is_bounded_once.rs"]
mod a_spline_wall_is_bounded_once;
#[path = "a_thin_lemons_poles_are_its_rows.rs"]
mod a_thin_lemons_poles_are_its_rows;
#[path = "a_threads_mesh_runs_along_its_flank.rs"]
mod a_threads_mesh_runs_along_its_flank;
#[path = "route_rows.rs"]
mod route_rows;
#[path = "the_one_slit_band.rs"]
mod the_one_slit_band;
