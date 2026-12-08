# N = 5, `mesh` with the slow set, default eps: probe 47951948028 on 64ec0bfde54 (main 68635fc5a7d + PIECES_PER_TURN = 5.0)

601 run, 584 passed, 17 failed. Read from the log's panic messages by the orchestrator; no cause traced.

Counts and pins that name the value (15):
- chart_table::tests::a_whole_turn_counts_eight_on_an_angles_axis_and_one_on_a_lengths: (5, 1) vs (8, 1)
- sizing::tests::a_poisoned_step_refuses_through_the_angular_count: Ok(5) vs Ok(8)
- sizing::tests::a_whole_eighth_of_a_turn_counts_alike_however_it_was_read: 2 fifths at step 1: Ok(3) vs Ok(2) (the row's expectations are written for eighths)
- sizing::tests::every_whole_eighth_sits_a_ninth_of_a_piece_off_its_counts_edges: Ok(1) vs Ok(2)
- sizing::tests::the_cap_is_nine_sixty_fourths_of_a_turn: 0.24 vs 0.140625
- sizing::tests::every_step_function_answers_its_theorem_past_the_cap: "the ellipse's step 1.138 is past the cap" (the row's fixture is sized against the cap at 8: 0.883 rad; at 5 the cap is 1.508 rad)
- trimmed::tests::a_tube_thinner_than_its_sag_meshes_on_the_chart_lane: 36 vs 64
- trimmed::tests::repeat_columns_answers_the_least_count_that_clears: 5 vs 8
- a_cut_sphere_wedge_meshes_at_the_least_column_count: 6 vs 8 triangles
- a_rim_corner_is_the_lifts: [15] vs [24]
- a_thin_lemon_takes_one_row_where_its_steps_ask_none: 10 vs 16 ("the octagonal bipyramid")
- d9_mesh_goldens x2: 2 of 54 body/delta pairs moved (cone and washer at delta 0.15); the mesh is still one function of (body, delta) across thread counts (both threads give the same new digest)
- reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice: [554, 174] vs [554, 358]
- split_rulings::a_walked_face_whose_neighbour_holds_both_rims_shares_no_edge: 9 vs 15 sides split

Not a count (2):
- REFUSAL: join::tests::every_lane_reads_the_pieces_of_its_split, delta 1e9: FoldedTriangle { face: FaceKey(5v1) } (at N = 4 the lane read UnsupportedCurvedDomain on this row)
- MEASURED RELATION: split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit: the bored ball (sign 1, unsplit, placed) at delta 3 encloses 1.359 of the body's volume (1.105 at N = 6; the row's bound is 1, "a relation measured on these cells, not a promise")

No row reports a mesh not closed (the seven N = 4 rows with a chord segment on one triangle are green at 5).
