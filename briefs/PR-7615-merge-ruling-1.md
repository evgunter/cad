# PR 7615: ruling on the merge's interim (the (c) list, the slowness)

Confirm receipt in one line.

**(c), the property row** (`trimmed::tests::a_first_guess_four_times_coarse_meshes_in_the_budget_under_the_rule`): as you propose. The cell was pinned on the budget's edge, so any change to the first guess was going to move it; that is the row's fault and not an interaction to repair in the lane. Re-run the rule-swap probe on the merged tree (scales 2 to 8, δ 1e-2 and 1e-3, the three rules) and pin a cell where the shipped rule meshes with rounds to spare and both alternatives refuse. Assert the relation (meshes within the budget; the alternatives refuse), not the round count. If no such cell exists, drop the row and say in the PR body that `mesh` holds the rule only by the unit row and the count pins; do not keep a row at the edge.

**(b)**: re-pin each with a base run on `origin/main`, as you say. Two I want said in the PR body in so many words: the quarter-turn needle funnel's cone half at [558] against main's [1226] (main's new row pins a lattice this unit coarsens: say what that row is for and that it still holds what it is for, or tell me it does not); and `review_pick_r2`'s deletion on main (the unit's pin is gone with the file: say what, if anything, now holds the viewer's pick tally against a change of sizing).

**(a)**: before the report, show each red you call main's on `origin/main` alone, the fold row excepted.

**The slowness.** If your base timing shows the 75-fold slowdown (15.6 s to 1,181 s in `geom_brep::pcurve_cache::spline_incidence::refined` under `topo::region::landings`) on `origin/main` alone, send me the two numbers, the two stack samples and the test names at once, as a message of its own: it is a finding against main that every lane building such bodies pays, and I file it. Then for this unit's pre-push list: run everything that does not build those bodies as planned; for the rows that do (`quadric_pair_sections`, `crossing_rods…`, the spline-section rows, and `sweep`'s modules that build quadric pairs), run them ONCE, detached, at ε 1e-9 only, and say in the report which rows ran at which ε and how long each took. Do not spend hours repeating them at three ε; hosted CI's slow-set step and the other two ε on the fast rows cover the rest, and I will say so in the PR.

**The rate**: over `mesh` first, then as much of `sweep` as the fast modules allow; say what was left out. If it is far from 2.8%, stop and tell me.
