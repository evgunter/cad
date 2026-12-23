---
id: main-red-ten-nightly-rows-no-row-holds-at-d35fffba5b
kind: issue
title: Main red (nightly 12-23, d35fffba5b): ten rows red that no open row names, mostly at 1e-12
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Found by the GREEN orchestrator comparing nightly 51255719130 (main d35fffba5b, 2026-12-23) with 12-22's (50980679397). 12-23 is the first night under VIGIL's 180-minute leg budget with 1e-6 in two shards, so rows that the old budget never reached now report: 152 distinct failing tests against 104. Of 86 not red on 12-22, these ten are named by no open item (the rest are held, many by `main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b`):

- `editor-core::all one_mate_implies_another::rv_random_pairs_are_implied_only_where_every_pose_holds` (1e-12)
- `viewer::all one_mate::a_tie_between_corners_is_settled_by_their_order` (1e-12)
- `viewer::all one_mate::rv_small_and_far_bodies_are_offered_the_frame` (1e-12)
- `sweep::all band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form` (1e-6 and 1e-12)
- `sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses` (1e-6)
- `sweep::all cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped` (1e-12)
- `sweep::all germ_sphere_torus_placements::a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded` (1e-12)
- `sweep::all mate7a_r1_probes::a_stem_window_reaching_over_a_loop_does_not_glue` (1e-12)
- `sweep::all self_intersection_proves_injectivity::a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement` (1e-12)
- `sweep::all self_intersection_proves_injectivity::the_rounded_octagon_holds_at_both_scalars_in_every_pose` (1e-12)

First check, for each, whether it is a new red or a row the old budget never ran (green on an earlier night when its leg reached it). Then: bisect and re-bless with the merge's reason, or pin at main's reading with the fix row on the owner, or show it held by another row.
