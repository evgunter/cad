7h: report. Branch tesslane/pieces-a-turn-traces @ 63190b467 (main merged in, tracker text only, lint ok). Measured on main 1b411d1d3, N = 8, debug; the hack is not committed.

CHANGED OUTCOMES FIRST. Two spellings were run.
- B′ (drop only the face's own LATTICE nodes; never a point the centre cure or the δ correction added; any other fold keeps the centre cure): NO CHANGED OUTCOME.
  - Pole-circle map: all 48 meshed cells the same as main (39 meshes, 9 FoldedTriangle at 1e-7, δ 5e-2/2e-2/5e-3). The drop ran in 21 of the cells that mesh in both.
  - mesh ci set: 495/495 pass, as on main.
- B (drop the node of ANY folded triangle with two boundary corners, including cure and correction points): 21 of 48 map cells change, plus one ci row.
  - 1e-3, δ 0.2 and 0.1, all 3 ops: meshes → CertificateExceeded (bound 0.288, 0.188), after 7 drop rounds and 14 nodes.
  - 1e-7, δ 0.2, 0.1, 2e-4: meshes → FoldedTriangle (64 drop rounds, then the fold budget).
  - 1e-7, δ 5e-2 and 2e-2: FoldedTriangle → CertificateExceeded.
  - ci: reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice goes red ("meshes, got FoldedTriangle{6v3}"; 32 drops, 32 fold rounds).
  - Cause in each: B drops the cure's or the correction's own points, which come back, a drop-and-cure cycle. So the rule has to name lattice nodes.
- My 7e hack was B. On the two thin-torus cells, the dropped nodes were lattice nodes (round 1 is before any cure), so 7e's result holds under B′. That is read from the order of rounds, not re-run.

THE 12 FOLD-ROUND FACE MESHINGS ON MAIN (ci set)
- Which: the sphere faces of a_first_guess_four_times_coarse..., a_pole_triangle_through_the_axis..., an_over_delta_first_guess..., route_rows::a_body_that_meshes..., and the funnel's cone.
- Their folds, all attempts, by lattice-or-added corners: 70 boundary-points-alone, 8 with one, 20 with two, 4 with three.
- The 8 with exactly two boundary corners are all on cure-added points. B′ drops none, and every face meshes as on main.
- 6 of the 12 have boundary-only folds, which the centre cure clears (main and B′ alike).

ON THE MAP UNDER B′
- The faces folding at 1e-3 fold on one-lattice-corner triangles. They drop nodes and mesh, passing the cell's geometry check.
- The 1e-7 faces also have boundary-only folds (2–3 per face), keep the centre cure, and end as on main.

NOT RUN: the slow set, sweep's other modules, a release build. Worktree removed.
