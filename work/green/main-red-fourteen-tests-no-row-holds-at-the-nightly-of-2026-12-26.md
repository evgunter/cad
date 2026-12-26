---
id: main-red-fourteen-tests-no-row-holds-at-the-nightly-of-2026-12-26
kind: issue
title: main red: fourteen tests newly red in the nightly of 2026-12-26 that no row names
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Nightly 51902506956, main at 8ac85a28f1. Of its failures, 52 were not in the
nightly before it (51731502766, at 977a256b55); these fourteen of the 52 have
no open row that a search for the test's name finds. The rest have one. "Newly" is against that one nightly; no earlier one was compared.

- `a_body_on_a_rods_cap_glues_as_its_rim_reads::a_corner_in_band_far_off_leaves_the_walls_side_read` (eps 1E-06): `crates/sweep/tests/a_body_on_a_rods_cap_glues_as_its_rim_reads.rs:704`. It is red at every ε, the default too, since PR 10991 (merge 7fea6952022; its parent ae439362674 passes): an end of a curve that is refused in band before another reference answers it stays on the record (`LinkRead::Wedge` at 2.36e-9). All six operations build at the right volume. PR 10855 leaves it there on purpose (`a_reference_in_band_is_left_beside_the_answer`), and the row is red on its head too. At 1e-6 it was also red for its fixture, whose cut was a fixed length, and that is mended.
- `a_part_turn_of_a_spindle_capped_frustum_finishes_at_home::a_part_turn_of_a_spindle_capped_frustum_finishes_with_its_share_of_the_volume` (eps least): `crates/sweep/tests/a_part_turn_of_a_spindle_capped_frustum_finishes_at_home.rs`
- `a_ray_past_an_arc_leaves_no_belly_open::a_rod_two_long_and_a_quarter_ball_leave_nothing_open` (eps least): `crates/sweep/tests/a_ray_past_an_arc_leaves_no_belly_open.rs:75:5`
- `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open` (eps 1E-06, eps default, eps least): `crates/editor-core/tests/a_tilted_cut_read_on_a_later_aim_certifies_whole.rs`
- `a_wrap_is_held_to_a_minkowski_oracle::nothing_near_a_boundary_panics_or_gives_a_third_body` (eps 1E-06): `crates/sweep/tests/a_wrap_is_held_to_a_minkowski_oracle.rs:668:37`
- `an_aimed_ray_over_boxed_door_bodies::the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read` (eps 1E-06, eps default, eps least): `crates/sweep/tests/an_aimed_ray_over_boxed_door_bodies.rs:961:13`
- `blend_partial_revolve_rims::a_half_round_boss_with_a_drilled_wall_blends` (eps least): `crates/sweep/tests/blend_partial_revolve_rims.rs:417:25`
- `emit_union_borders::a_corner_on_the_near_half_of_a_seam_joined_twice_is_part_of_the_divider` (eps 1E-06, eps default, eps least): `crates/editor-core/tests/emit_union_borders.rs:2671:5`
- `emit_union_borders::an_obstacle_on_a_joined_seam_is_cited_by_the_half_it_touches` (eps 1E-06, eps default, eps least): `crates/editor-core/tests/emit_union_borders.rs:2671:5`
- `near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed` (eps 1E-06): `crates/sweep/tests/near_tangent_pierce_poses.rs:422:5`
- `review_chamfer_r1_probes::the_chamfers_probe_rows_are_exactly_its_own_questions` (all-features): `crates/sweep/tests/review_chamfer_r1_probes.rs:322:5`
- `tilted_sphere_pair_k_rows::a_carved_balls_meridian_fragments_record_no_clearance_charge` (all-features): `crates/sweep/tests/tilted_sphere_pair_k_rows.rs:93:17`, "a clearance recorded -0e0, under the metre floor". The closed row `work/topo/the-carved-balls-clearance-row-is-vacuous-on-main.md` is on this test but another failure: there no clearance was asked.
- `two_bodies_on_one_plane_that_never_touch_are_never_glued::two_bodies_that_never_touch_are_never_glued` (eps 1E-06): `crates/editor-core/tests/two_bodies_on_one_plane_that_never_touch_are_never_glued.rs`
- `union_fold_face_face_touch::a_tall_rod_leaning_on_a_plate_is_read_where_both_faces_are` (eps 1E-06): `crates/editor-core/tests/union_fold_face_face_touch.rs:160:5`

Neither the cause nor the commit of any was looked for.
