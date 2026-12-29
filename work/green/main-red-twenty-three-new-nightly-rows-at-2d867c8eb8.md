---
id: main-red-twenty-three-new-nightly-rows-at-2d867c8eb8
kind: issue
title: Twenty-three new reds in the 12-28 nightly at 2d867c8eb8
status: closed
opened: 2026-12-28
closed: 2026-12-29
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

## Lane C's thirteen (GREEN, lane C, PR 12054, 2026-12-28)

Each read on main `97d835719df` at the ε the nightly failed it at, then dated
by building the merges on either side.

| test | what became of it |
|---|---|
| the two `test-utils` censuses | fixed at their sites: the screw extent's inert `deny_unknown_fields` (NEWVERBS PR 11899), the cone's `Debug` (ONEROUND PR 11785), and the implicit section's `Debug` (SECT PR 11224), red on today's main |
| the three `a_ball_sunk_in_a_block_…` rows | red where they fail since BOXFINISH PR 11896 added them; pinned at the least ε and 1e-6, `boxfinish/a-ball-sunk-in-a-block-certifies-at-neither-end-of-the-eps-rows-as-its-rows-say` (P2) |
| `a_gap_of_two_edges_…::an_assertion_on_a_gap_…` | red at 1e-6 since BOXFINISH PR 11942 (its first parent passes); pinned there, `boxfinish/at-1e-6-a-gap-of-two-edges-leaves-a-sliver-wider-than-its-row-allows-beside-the-bound` (P2) |
| `a_ring_through_a_wall_…::a_block_less_a_ring_cap_and_a_post_…` | killed at 760 s at the least ε; a time-out, held on its owner's `borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order` (P1), not pinned |
| `a_line_meets_a_screws_wall_…::the_section_reads_…` | a fuzz seed, `0xc98f414877de00c1`, red since NEWVERBS PR 10761 added the row; a deterministic row pinned at 1e-6, where the stream reaches the draw, `newverbs/a-screw-walls-section-meets-nothing-where-the-walk-crosses-a-patch` (P2) |
| the four `screw_walls_turned_and_bored::twenty_turns_…` quarters | red at 1e-6 since NEWVERBS PR 11577 added them; pinned there, `newverbs/at-1e-6-twenty-turns-leave-a-face-whose-area-the-band-does-not-decide` (P2) |
| `self_intersection_proves_injectivity::large_turned_balls_are_read_at_their_own_radius` | settled on main by EMBEDGATE PR 12026, which renamed it `large_turned_balls_hold` and states the ball's gap |

## Lane B's ten (GREEN, lane B, round 13)

- `sweep::all a_body_cut_in_two_unites_again::a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim`: **settled** on main by BOXFINISH's PR 11987 (`a6d0ef67f34`, "A circle alone in its loop is parted whole"), which names this row. Passes at 1e-9, 1e-6 and 1.37e-12 on main `97d835719df` (run locally).
- `sweep::all a_plane_splits_a_leaned_wall::a_leaned_post_is_cut_at_the_enclosure_scalar` (least ε): **settled** on main by LATHE's PR 10976 (`97ff94cf10c`, "A leaned extrusion's curved wall combines with round holes, balls, rings, cones and other leaned posts"). Red at the nightly's `2d867c8eb8` and at that merge's first parent, green at it (run locally at the least ε).
- `sweep::all a_lofts_turns_against_its_slices::a_random_lofts_turns_are_the_blends` (least ε): a **fuzz seed**, `0xc5030d5426e2ce9f`, from the nightly's log. It fails on replay at main, at the nightly's commit and at the 12-27 nightly's `654cfd53fa` alike, so it is a new draw and no merge's move. **Held** on LOFTMATCH's `a-random-lofts-turns-miss-two-struts-turns-at-seed-c5030d5426e2ce9f` (P2), not pinned.
- `sweep::all a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_loops_cut_beside_a_first_pass_section_builds` (1e-6): turned at ONEROUND's PR 11815 (`86def8c49dd`; green at `b9062143059`). The union's two orders read volumes 1.9e-12 apart. **Pinned** at 1e-6 on ONEROUND's `a-loop-cuts-union-reads-two-volumes-a-rounding-apart-in-its-two-orders-since-pr-11815` (P2).
- `sweep::all a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64` (1e-6), `sweep::all germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint` (default, least) and `sweep::all review_arm_vs_reach_probes::review_curved_unions_are_one_embedded_solid_past_the_shared_corner` (default, least): all three turned at ONEROUND's PR 9588 (`3b289eb4f8c`, the enclosure rule Ev agreed on 12-24; green at `fff221fe307`). The PR says no body its suites hold newly refuses; these slow rows do. **Pinned** at main's reading on ONEROUND's `three-sweep-rows-refuse-a-body-past-a-shared-corner-since-pr-9588` (P2); the dome's existing 1e-6 pin (EMBEDWALK) now names the new stop.
- `sweep::all a_thin_slabs_end_face_is_read_whole::a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish` (1e-6): turned at BOXFINISH's PR 11827 (`c33d1b0b3c2`; green at `fa41d1ce43d`). The slab now extrudes and its finish finds no refusal. **Pinned** at 1e-6 on BOXFINISH's `a-slab-turned-at-the-bands-edge-finds-no-refusal-at-its-finish-since-pr-11827` (P2).
- `sweep::all curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` (every ε): turned at BOXFINISH's PR 11872 (`54ac6a5f55e`; green at `a02d7165169`). A ball united with its copy moved half of ε exhausts its shell witness. **Pinned** at every ε on BOXFINISH's `a-ball-and-its-copy-moved-within-the-band-exhaust-their-shell-witness-since-pr-11872` (P2).
- `sweep::all a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_through_the_moved_cones_apex_builds_in_every_order` (least ε): a **timeout** at the nightly's 1800 s. Locally it passes in 2456 s at the 12-27 nightly's commit, 2646 s at this one, 1524 s at LATHE's PR 10976 and 761 s on main, so no merge slowed it. **Held** on SECTCONE's open `a-mirrored-ball-on-the-moved-cones-apex-mints-an-edge-whose-tube-probe-is-silent-at-1e-12`, which runs that test.

None of the ten traces to nearpoint.

## Closed (2026-12-29)

All twenty-three are greened: lane C's thirteen in PR 12054 and lane B's ten in PR 12062, each named above with what settled, held or pinned it. None traces to NEARPOINT.
