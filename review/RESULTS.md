# Review A (torus-wedge, frozen head 7070a6ec) — MEASUREMENT/PROBE ONLY

Mutants (topo lib, dev opt-level 1):
- M1 wedge_advances always true: red a_wedge_turning_in_u_at_its_vertex_refuses_typed only.
- M2 walls_run turn guard dropped: all 415 injective rows green.
- M4 graph_read's apart on curve_onward's other runs dropped: red on two PLANE rows only
  (a_curved_next_edge_that_comes_back_into_r, corners_of_two_conics_are_read_as_their_loops_at_random); no torus row.
- M5 curve_onward later-piece advance unchecked: green.
- M6 apart's copies -1/+1 dropped: all 415 injective rows green.
- M7 reading_in's walls_run dropped from the Wedge arm: green.
- M8 runs_on admits any torus: green.
Base: boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section failed in some runs (timing; passed in M6's run).

Bar (TMP_GATE, measure branch + 7070a6ec, with and without PR 8295 4f9aa6e1a):
264 asks each, 184 Embedded / 80 Refused, 0 Crosses, per-ask verdict lists identical.
the_lens_holds_in_every_pose passes on both.
