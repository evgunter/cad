# Fix pass: `embedcorner/two-arc-horn`, PR 11444

Terms: `briefs/fix-common-1226.md`. Report to read: `review/two-arc-horn.md` on `origin/embedcorner/review-two-arc-horn`
(commit `c462ef6b53`). Reviewed head `af018d4374`.

TAKEN:
- **MINOR 1 (a tie overrides a decided reflex).** Where the first-order reading decides `Reflex`, that decision
  stands against the tie, as the line horn's rule in `graph_read` has it ("the decided sign stands against the
  concession"): the leans of 1e-3 and 1e-9 refuse at once as on main, and equal curvature refuses as it does today.
  The tie's reading applies only where the first order is undecided. Rows pin the exact refusal for each negative case.
- **MINOR 2**: add fixtures with the tie stored `O` first, so a mutant that drops `past` from `horn_tied` reds. Check
  the same `parting_dir · past` read at the other three sites the report names, and add a row where one is unpinned
  and reachable.
- **MINOR 3**: the negative rows assert the exact verdict (`Structural`, `Local`, or the refusal main gives), not "not
  E alone"; add rows that red the tied arm's `straight_angle` over the stretch and the depth-within-ε test in both
  tied arms.
- **MINOR 4 and the dispatcher's correction**: correct the PR body: `present_quadrant` is on main; only `HornRay` is
  missing. The vertex-alone half is not built here: it is EMBEDGATE's prototype on `embedgate/gate`, where no
  refusal at an unread cap corner is left in the four bodies, and it reaches main with the gate. Say in the body that
  the gate's `horn_beside` and this PR's reading meet in `leaves_curve`, and what the merge must keep (the reading
  from `V`, and the unit exit the review describes).
- **Style S1 and S2** as the report marks them.

ARGUED DOWN: none.
