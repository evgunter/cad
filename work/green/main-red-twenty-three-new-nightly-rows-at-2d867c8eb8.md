---
id: main-red-twenty-three-new-nightly-rows-at-2d867c8eb8
kind: issue
title: Twenty-three new reds in the 12-28 nightly at 2d867c8eb8
status: open
opened: 2026-12-28
priority: P1
cost: M
---


The 12-28 nightly (run 52231440220, main at 2d867c8eb8) fails 189 tests, 23 of them not failing on 12-27. Some leaf names appear in other rows, but none was checked to hold these reds. Each one is greened per the charter: re-blessed with the merge's reason, or pinned at main's reading with a P2 on the owner of the bisected merge. A timeout or a fuzz seed is held on its owner's row. PR 11990 (lane B, merged after this nightly) may already hold some. The bearing plate's demo-tour red under k-lint (release-default) is held by work/boxfinish/main-red-the-bearing-plates-violated-gap-runs-out-of-cell-pairs.md.

| test | failed at ε |
|---|---|
| `editor-core::all a_ball_sunk_in_a_block_certifies_over_its_height_interval::a_block_and_a_ball_sunk_in_its_top_meet_and_unite_over_the_balls_height` | least  |
| `editor-core::all a_ball_sunk_in_a_block_certifies_over_its_height_interval::a_block_less_a_ball_sunk_in_its_top_certifies_over_the_balls_height` | least  |
| `editor-core::all a_ball_sunk_in_a_block_certifies_over_its_height_interval::a_block_less_a_sunk_ball_is_refused_with_the_closed_forms_off` | 1E-06  |
| `editor-core::all a_gap_of_two_edges_covers_every_member_of_its_box::an_assertion_on_a_gap_does_not_hold_over_a_box_whose_member_violates_it` | 1E-06  |
| `editor-core::all a_ring_through_a_wall_unites_and_names::a_block_less_a_ring_cap_and_a_post_builds_in_both_tool_orders` | least  |
| `geom-brep::all a_line_meets_a_screws_wall_in_its_section::the_section_reads_what_the_walk_of_every_turn_does` | 1E-06  |
| `sweep::all a_body_cut_in_two_unites_again::a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim` | 1E-06 default least  |
| `sweep::all a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order` | least  |
| `sweep::all a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_loops_cut_beside_a_first_pass_section_builds` | 1E-06  |
| `sweep::all a_lofts_turns_against_its_slices::a_random_lofts_turns_are_the_blends` | least  |
| `sweep::all a_plane_splits_a_leaned_wall::a_leaned_post_is_cut_at_the_enclosure_scalar` | least  |
| `sweep::all a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64` | 1E-06  |
| `sweep::all a_thin_slabs_end_face_is_read_whole::a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish` | 1E-06  |
| `sweep::all curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` | 1E-06 default least  |
| `sweep::all germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint` | default least  |
| `sweep::all review_arm_vs_reach_probes::review_curved_unions_are_one_embedded_solid_past_the_shared_corner` | default least  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_first_quarter` | 1E-06  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_last_quarter` | 1E-06  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_second_quarter` | 1E-06  |
| `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_third_quarter` | 1E-06  |
| `sweep::all self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius` | least  |
| `test-utils::all deny_unknown_fields_census::every_deny_unknown_fields_attribute_has_a_named_field_to_deny` | 1E-06 default least  |
| `test-utils::all hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration` | 1E-06 default least  |

## Lane B's ten (GREEN, lane B, round 13)

- `sweep::all a_body_cut_in_two_unites_again::a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim`: **settled** on main by BOXFINISH's PR 11987 (`a6d0ef67f34`, "A circle alone in its loop is parted whole"), which names this row. Passes at 1e-9, 1e-6 and 1.37e-12 on main `97d835719df` (run locally).
