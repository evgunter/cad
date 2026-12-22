---
id: main-red-twelve-nightly-rows-no-row-holds-at-3787c9bca9
kind: issue
title: Main red (nightlies 12-20 to 12-22, last at 3787c9bca9): twelve rows red that no open row names, mostly at 1e-12
status: open
opened: 2026-12-22
priority: P1
cost: M
---


Found by the GREEN orchestrator comparing nightly 50980679397 (main 3787c9bca9, 2026-12-22) with 12-19's (50448586029). Each row below was green on 12-19, is red on 12-22, and is named by no open item. Totals by distinct failing test across the eps legs: 126 (12-19), 140 (12-20), 120 (12-21), 104 (12-22); the shared build kept its runner each night under PR 9593's cap.

- `editor-core::all a_nodes_result_at_the_symbolic_scalar_is_its_keys::two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without` (1e-12): "premise: the retrying drive splits".
- `editor-core::all contradiction_corpus::the_measured_documents_contradict_nothing_at_sym_interval` (default): the leg's 30-minute end (TIMEOUT).
- `editor-core::all review_replay_switch_rows::a_dual_over_interval_stands_where_interval_stands` (1e-12): "Dual<Interval> parts from Interval at 1 nodes".
- `sweep::all a_cone_with_a_ball_or_a_cone_in_every_order::a_cone_and_a_ball_off_its_axis_build_in_every_order` (1e-12): TIMEOUT.
- `sweep::all a_torus_wall_corner_against_its_cutting_plane::the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose` (1e-12).
- `sweep::all band_mixed_rim_shared_supports::a_cross_drilled_plates_top_rim_fillets_with_the_bore_on_its_mates` (1e-12): "cross-drilled at Interval: built where its touch escalates".
- `sweep::all cone_operand_rows::the_bite_rides_the_carried_cone_cylinder_section` (1e-12).
- `sweep::all cylinder_sphere_frame::a_ball_across_a_cylinder_wall_centre_on_the_wall`, `::…_centre_outside`, `::…_r_0_2_across_the_rim` (1e-12).
- `sweep::all germ_sphere_no_crossings::a_ball_scraping_the_tube_builds_through_a_cut_in` (1e-12).
- `sweep::all germ_torus_doors::a_near_perpendicular_bar_through_the_tube_never_comes_back_disjoint` (1e-12).

Done when each is bisected to its merge and re-blessed with the reason, pinned at main's reading with the fix row on the owner, or shown held by another row.
