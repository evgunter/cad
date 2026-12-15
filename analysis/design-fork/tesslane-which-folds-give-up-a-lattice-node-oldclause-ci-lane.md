Results under the OLD-clause State 3 (K 1024, chained per-face clusters, run before the correction). Measured.
- ci set (mesh, profile ci): 418 pass and 6 fail out of 424, the same 6 reds as the run-wide probe (the moved pins: pi6 cone, route_rows k_stream, wrap-tip, the eps inventory, patch_memo, the δ row).
- Pole map: 39 cells mesh and 9 refuse FoldedTriangle. The 9 are exactly the cells main pins as refusing: 1e-7 from the pole × δ {0.05, 0.02, 0.005} × {a ∪ b, b ∪ a, a ∖ b}. No other cell changes outcome. Rounds: not yet compared with main.
- Tangent cell, State 2 (1/16, K 1024): all 21 built cells mesh, no round, nothing under 1e3 × the bound.
  - The rim piece is 0.97 of a step at α 0.01 (the division point dropped).
  - At α 1e-6 and 1e-7 there is no short piece, except 1e-3 of a gap, where the piece is 0.999 of a step.
- Tangent cell, State 3 K 16: all built cells mesh, no round.
  - α 0.01: at gaps 3–3000 A the division point is dropped (nothing under 1e3); at g 1e-5 and 1e-3 it is laid, with pieces 1.27e-5 and 1.27e-3 steps and nothing under 1e3.
  - α 1e-6: a piece of 1.273e-6 steps at every gap of 3–3000 A, least dot 279 × the bound. This is the rim's own two ends, 2α apart, not the division point.
  - α 1e-7: the ends fall within the fraction and merge (nothing small).
- State 3 K 1024 and today's arm on the tangent cell: still running.
- Your reopen test (ii), the tangent cell failing above the fraction at an angle a body can have: NONE SEEN. The boolean builds α 1e-2, 1e-6 and 1e-7 and refuses 1e-4 (the belly-graze escalation); the least dot at a laid piece is 279.

Now running under the CORRECTED clause (State 3 K 1024, LANE_R2C): the 100 controls (bytes against the old State 3 run), the regression sweep (r 0.1 at δ 1e9, 1, 0.1; ×100, r 0.05 and r 0.001 at δ 1e9; g 1e-16 to π/40 m, both sides; main beside), the notched pipe (both rows, against main), the ci set and the pole map.
