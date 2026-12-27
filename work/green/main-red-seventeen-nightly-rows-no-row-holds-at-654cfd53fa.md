---
id: main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa
kind: issue
title: Main red: seventeen rows of the 12-27 nightly that no open row holds
status: open
opened: 2026-12-27
priority: P1
cost: M
---


The nightly of 2026-12-27 (run 52062352842, main `654cfd53fa`) fails 194
tests, 76 of them not failing on 12-26 (run 51902506956). These seventeen
are held by no open row (searched by test name over `work/`, closed rows
left out). The ε labels are the nightly's shards: default (1e-9), 1E-06,
and least (1.37e-12).

- `editor-core::all a_gather_carries_its_finished_members::at_the_pair_the_census_between_carried_members_finds_the_overlap_in_one_place_and_none_apart` (default, 1e-6, least)
- `editor-core::all a_hole_that_moves_or_grows_certifies_once_the_plate_is_cut::a_plate_whose_hole_moves_or_grows_certifies_whole_once_cut` (1e-6)
- `editor-core::all review_11210_a_written_coordinates_place::a_heading_near_half_a_turn_places_its_leg` (1e-6)
- `geom-brep::all cone_pair_section::a_crossings_lobes_are_carried_to_it` (least)
- `sweep::all a_ball_cut_from_a_cone_beside_its_apex::a_cone_less_a_ball_a_millimetre_from_its_apex` (default, 1e-6)
- `sweep::all a_body_on_a_rods_cap_glues_as_its_rim_reads::a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way` (default, 1e-6, least)
- `sweep::all a_bored_prism_meets_a_round_body_in_every_order::a_bored_triangle_through_a_ball_is_one_solid_in_every_order` (1e-6)
- `sweep::all a_brick_through_what_a_cut_took_from_a_loft::an_upright_edge_through_the_corner_meets_it_where_it_is_still_there` (default, 1e-6)
- `sweep::all a_lofts_wall_clipped_or_cut_twice_has_a_volume::a_clipped_belly_thins_to_nothing` (least)
- `sweep::all a_spheroid_face_refuses_by_its_kind_at_rest::a_spheroids_body_is_crossed_and_compared_by_no_door_yet` (1e-6)
- `sweep::all a_spheroids_body_measures_its_closed_form::a_spheroids_body_is_enclosed_with_its_closed_form` (1e-6, least)
- `sweep::all a_spheroids_body_measures_its_closed_form::a_spheroids_body_measures_its_closed_form` (1e-6)
- `sweep::all a_torus_wall_corner_against_its_cutting_plane::the_lens_holds_in_every_pose` (default, 1e-6, least)
- `sweep::all parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew` (1e-6)
- `sweep::all review_4831_probes::p3_a_nested_touch_just_off_tangent` (least)
- `sweep::all what_a_band_adds_is_read_whole::a_leaning_piece_beside_a_fill_is_said_as_its_points_say` (1e-6)
- `sweep::all what_a_band_adds_is_read_whole::a_wall_a_hair_off_a_strip_overlaps_nothing` (1e-6)

Done when: each is green on main, re-blessed with the merge that moved it,
pinned at main's reading with a P2 on its owner, or held on its owner's row
(a timeout or memory blow-up).
