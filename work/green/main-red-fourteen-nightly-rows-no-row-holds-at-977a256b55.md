---
id: main-red-fourteen-nightly-rows-no-row-holds-at-977a256b55
kind: issue
title: main red: fourteen tests new in the 12-25 nightly (main 977a256b55) that no row holds
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
---


The nightly of 2026-12-25 (run 51731502766, main `977a256b55`) has
166 distinct failing tests (133 on 12-24). 81 of them were not red the
night before. Every open row was searched by each test's name, and these
fourteen are held by none (the ε legs each is red at are in brackets; "least"
is the least-ε leg):

- `editor-core::all an_evaluation_reports_the_factor_it_needed::a_shell_of_two_solids_needs_the_larger` (default, 1e-6)
- `sweep::all a_ball_on_a_round_lofts_axis_is_inside_it::a_ball_on_a_round_lofts_axis_is_inside_it` (default, 1e-6)
- `sweep::all a_torus_wall_corner_against_its_cutting_plane::the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose` (default, least)
- `sweep::all a_vertex_beside_a_lofted_wall_joins::a_barrel_bossed_at_its_rim_and_shaved_is_the_barrel_again` (all three)
- `sweep::all germ_sphere_torus_placements::a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded` (default, least)
- `sweep::all self_intersection_proves_injectivity::a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose` (default, least)
- `sweep::all split_edge_fitted_rows::the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range` (default, 1e-6)
- `sweep::all the_walk_cuts_where_its_cells_read::a_needle_cone_cut_near_its_apex_is_embedded_below_the_cut` (default, least)
- `sweep::all torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance` (default, least)
- `test-utils::all deny_unknown_fields_census::every_deny_unknown_fields_attribute_has_a_named_field_to_deny` (all three)
- `test-utils::all hand_written_impl_census::every_hand_written_walk_is_held_to_its_declaration` (all three)
- `topo::all a_spline_walls_volume_holds_at_every_degree::a_degree_13_and_a_degree_21_walls_solids_hold_their_volume` (default, 1e-6)
- `topo::all a_spline_walls_volume_holds_at_every_degree::a_volume_beside_a_wide_area_is_measured_to_its_resolution` (default, 1e-6)
- `topo::all a_spline_walls_volume_holds_at_every_degree::at_interval_a_degree_13_and_a_degree_21_walls_solids_hold_their_volume` (default, 1e-6)

## Done when

Each one is green on main, re-blessed with its merge's reason, or pinned at
main's reading with a fix row on the owner that names the bisected merge.

## Closed (GREEN, lane B, PR 11275)

All fourteen are dealt with. Lane A's PR 11266 takes its seven (the two censuses, the three spline-volume rows, the editor-core shell, the torus near misses). PR 11275 takes these seven:

- the barrel bossed at its rim: settled on main by SECT's PR 11095;
- the sphere and torus sharing two halves: settled on main by ATTEMPTS's PR 11182 (bisected);
- the fat one-face ring and the pencil's cut: pinned at the least ε since PR 9580, with EMBEDCHART rows;
- the split edge's mint and the ball on a round loft: pinned at 1e-6 since PRs 10212 and 10914, with SECTARMS and LATHE rows;
- the needle cone cut: re-blessed. Since PR 9580 moved the least ε to 1.37e-12 the cut is `Embedded` there, so its refusal pin is keyed on 1e-12, where it still refuses (EMBEDCONE's row notes it).
