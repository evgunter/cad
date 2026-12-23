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

#[path = "a_bar_tangent_to_a_pipe_is_read_at_its_horns.rs"]
mod a_bar_tangent_to_a_pipe_is_read_at_its_horns;
#[path = "a_cone_cavitys_cap_holds_across_its_hyperbola.rs"]
mod a_cone_cavitys_cap_holds_across_its_hyperbola;
#[path = "a_conical_ended_football_revolves.rs"]
mod a_conical_ended_football_revolves;
#[path = "a_reflex_corner_on_a_cells_side.rs"]
mod a_reflex_corner_on_a_cells_side;
#[path = "a_shallow_dome_holds_at_its_circle.rs"]
mod a_shallow_dome_holds_at_its_circle;
#[path = "a_slit_tip_on_a_curved_face_reads_its_full_turn.rs"]
mod a_slit_tip_on_a_curved_face_reads_its_full_turn;
#[path = "a_split_through_a_wrap_edges_vertex.rs"]
mod a_split_through_a_wrap_edges_vertex;
#[path = "a_tied_vertex_is_kept_as_a_fact.rs"]
mod a_tied_vertex_is_kept_as_a_fact;
#[path = "a_torus_wall_corner_against_its_cutting_plane.rs"]
mod a_torus_wall_corner_against_its_cutting_plane;
#[path = "a_wall_against_itself_at_its_collapsed_side.rs"]
mod a_wall_against_itself_at_its_collapsed_side;
#[path = "an_approximated_face_is_embedded_as_its_fit.rs"]
mod an_approximated_face_is_embedded_as_its_fit;
#[path = "band_closed_mixed_chain_shapes.rs"]
mod band_closed_mixed_chain_shapes;
#[path = "band_mixed_corner.rs"]
mod band_mixed_corner;
#[path = "bool3_torus_doors.rs"]
mod bool3_torus_doors;
#[path = "pinned_corners_at_the_loft_door.rs"]
mod pinned_corners_at_the_loft_door;
#[path = "pinned_corners_build.rs"]
mod pinned_corners_build;
#[path = "review_arm_vs_reach_probes.rs"]
mod review_arm_vs_reach_probes;
#[path = "self_intersection_proves_injectivity.rs"]
mod self_intersection_proves_injectivity;
#[path = "sheets_part_on_slanted_rims.rs"]
mod sheets_part_on_slanted_rims;

#[path = "band_mixed_vertex.rs"]
mod band_mixed_vertex;
#[path = "band_open_mixed_chain.rs"]
mod band_open_mixed_chain;
#[path = "band_planar_cut_off.rs"]
mod band_planar_cut_off;
#[path = "band_planar_mitre.rs"]
mod band_planar_mitre;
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
#[path = "conic_edge_curved_face.rs"]
mod conic_edge_curved_face;
#[path = "encl_curved_loft_shell.rs"]
mod encl_curved_loft_shell;
#[path = "reach_wall_chord_rows.rs"]
mod reach_wall_chord_rows;
#[path = "shell_cavity_embedded.rs"]
mod shell_cavity_embedded;

#[path = "a_curved_pair_parting_beside_a_shared_arc.rs"]
mod a_curved_pair_parting_beside_a_shared_arc;
#[path = "a_lens_cell_wide_past_its_ball.rs"]
mod a_lens_cell_wide_past_its_ball;
#[path = "split_section_rings.rs"]
mod split_section_rings;
#[path = "verbs_germarms2.rs"]
mod verbs_germarms2;

test_utils::every_suite_file_is_aggregated!();











#[path = "germ_interior_oval.rs"]
mod germ_interior_oval;
#[path = "germ_plane_torus_chord.rs"]
mod germ_plane_torus_chord;
#[path = "germ_plane_torus_frame.rs"]
mod germ_plane_torus_frame;
#[path = "germ_plane_torus_spiric.rs"]
mod germ_plane_torus_spiric;
#[path = "germ_sphere_torus_placements.rs"]
mod germ_sphere_torus_placements;
#[path = "germ_torus_components.rs"]
mod germ_torus_components;
#[path = "mate7a_r1_probes.rs"]
mod mate7a_r1_probes;
#[path = "near_tangent_pierce_poses.rs"]
mod near_tangent_pierce_poses;



















#[path = "a_thin_slabs_end_face_is_read_whole.rs"]
mod a_thin_slabs_end_face_is_read_whole;
































#[path = "wedge_end_doors.rs"]
mod wedge_end_doors;









#[path = "rest_nested_strut.rs"]
mod rest_nested_strut;


#[path = "a_near_right_angle_drum_pair.rs"]
mod a_near_right_angle_drum_pair;
#[path = "a_slab_over_a_box_is_embedded.rs"]
mod a_slab_over_a_box_is_embedded;


#[path = "a_cone_apex_meets_a_vertex.rs"]
mod a_cone_apex_meets_a_vertex;

#[path = "the_walk_cuts_where_its_cells_read.rs"]
mod the_walk_cuts_where_its_cells_read;

#[path = "a_box_along_a_fillets_line_arc_junction.rs"]
mod a_box_along_a_fillets_line_arc_junction;

#[path = "a_ringed_wall_divided_by_a_carried_chord.rs"]
mod a_ringed_wall_divided_by_a_carried_chord;
#[path = "cylinder_sphere_frame.rs"]
mod cylinder_sphere_frame;
