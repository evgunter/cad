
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

#[path = "a_ball_sunk_in_a_block_certifies_over_its_height_interval.rs"]
mod a_ball_sunk_in_a_block_certifies_over_its_height_interval;
#[path = "a_driven_leaf_holds_its_members_wall_normals.rs"]
mod a_driven_leaf_holds_its_members_wall_normals;
#[path = "a_tilted_cut_is_read_through_the_door_interval.rs"]
mod a_tilted_cut_is_read_through_the_door_interval;
#[path = "a_tilted_cut_with_a_pocket_parts_nowhere.rs"]
mod a_tilted_cut_with_a_pocket_parts_nowhere;
#[path = "docm9_range.rs"]
mod docm9_range;
#[path = "gap_reads_a_cell_against_a_round_face.rs"]
mod gap_reads_a_cell_against_a_round_face;
#[path = "read_door_cost_interval.rs"]
mod read_door_cost_interval;


#[path = "a_boxed_rectangle_certifies_over_its_box.rs"]
mod a_boxed_rectangle_certifies_over_its_box;
#[path = "a_taken_slab_over_a_box_is_never_refused_as_a_flip.rs"]
mod a_taken_slab_over_a_box_is_never_refused_as_a_flip;
#[path = "m10_3_driver_interval.rs"]
mod m10_3_driver_interval;
#[path = "m10_3_r1_probes_interval.rs"]
mod m10_3_r1_probes_interval;

#[path = "m10_4_stackup_interval.rs"]
mod m10_4_stackup_interval;
#[path = "m10_5_clearance_interval.rs"]
mod m10_5_clearance_interval;
#[path = "m10_5_r1_probes_interval.rs"]
mod m10_5_r1_probes_interval;
#[path = "m10_6_r1_probes_interval.rs"]
mod m10_6_r1_probes_interval;
#[path = "m10_7_plate.rs"]
mod m10_7_plate;
#[path = "m10_7_r1_probes_interval.rs"]
mod m10_7_r1_probes_interval;








#[path = "m10_7_r2_probes_interval.rs"]
mod m10_7_r2_probes_interval;

#[path = "m10_8_arc_family_interval.rs"]
mod m10_8_arc_family_interval;
#[path = "m10_8_harness.rs"]
mod m10_8_harness;
#[path = "m10_8_r1_probes_interval.rs"]
mod m10_8_r1_probes_interval;

#[path = "m10_8_r2_probes_interval.rs"]
mod m10_8_r2_probes_interval;

#[path = "m10_9_pins_interval.rs"]
mod m10_9_pins_interval;

#[path = "m10_9_r2_probes_interval.rs"]
mod m10_9_r2_probes_interval;


#[path = "m10_9_r1_probes_interval.rs"]
mod m10_9_r1_probes_interval;

#[path = "sym_9_retry_interval.rs"]
mod sym_9_retry_interval;


#[path = "m10_10_r1_probes_interval.rs"]
mod m10_10_r1_probes_interval;
#[path = "m10_10_r2_probes_interval.rs"]
mod m10_10_r2_probes_interval;
#[path = "m10_derived_frame_interval.rs"]
mod m10_derived_frame_interval;
#[path = "m10_derived_frame_tilted_interval.rs"]
mod m10_derived_frame_tilted_interval;


#[path = "emit_sphere_cut_in_cap.rs"]
mod emit_sphere_cut_in_cap;



#[path = "zz_gathered.rs"]
mod zz_gathered;
#[path = "zz_prim.rs"]
mod zz_prim;
#[path = "zz_sweep.rs"]
mod zz_sweep;
#[path = "a_flared_rod_certifies_over_a_box_on_its_radius.rs"]
mod a_flared_rod_certifies_over_a_box_on_its_radius;
#[path = "zz_member.rs"]
mod zz_member;
