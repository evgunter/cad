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

#[path = "a_profile_of_several_regions_sweeps_one_body.rs"]
mod a;
#[path = "revolve_axis_gaps.rs"]
mod b;
#[path = "a_profile_touching_its_axis_twice_revolves.rs"]
mod c;
