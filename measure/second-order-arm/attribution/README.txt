NOTE-1 / NOTE-2 attribution (PR 8142 delta review). run.sh runs at each main commit, census door patched in (gate.patch = validate.rs + clearance.rs of this branch):
the three ruling tests' TMPGATE lines (gate-<c>.txt) and the slow row a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent (slow-<c>.txt).

Embedded / all asks         tipped_rod_far  wall_through_box_edge  rods_across_the_wall
34f45b58c (arm's pre-merge base, tied-vertex head)  60/62  73/73  84/84
bf5682378 (main before 8097)                        60/62  73/73  84/84
28c09a070 (8097 merged)                             60/62  73/73  84/84
d80b9497d (8073)                                    60/62  73/73  84/84
2e60acaa5 (8114 embedsmooth/cylinder-window)        48/62  65/73  78/84   <- all three losses: 12+8+6 asks to Uncertified{Edge, Departure}
14edcbed9 (pre-8126 and pre-8153)                   48/62  65/73  78/84
composed census (main dca091225 + arm)              48/62  65/73  78/84
Neither 8126 nor 8153 moves them.

Slow row: PASS at bf5682378; FAIL (TiedVertexUnread HigherOrder at 7v1, 8v1) at 28c09a070, 34f45b58c, d80b9497d, 2e60acaa5, 14edcbed9: 8097 turned it red.
