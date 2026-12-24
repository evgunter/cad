---
id: main-red-demo-tour-wall-1-no-longer-refuses-at-default-eps
kind: issue
title: Main red (demos): demo-tour's wall 1, the two-hole plate cut, no longer refuses at default ε on main c2df2b2785, so certified_cells_run_green_at_default_eps fails
status: closed
opened: 2026-12-14
closed: 2026-12-24
priority: P2
---


Filed by the CONIC orchestrator on 2026-12-14, from PR 9157's hosted
run (run 49204343003, job `demos (tour + wild)`), and reproduced on
main alone by the `conic/three-doors` lane.

`demos/tour` `eps_regression::certified_cells_run_green_at_default_eps`
(debug) panics at `demos/tour/src/walls.rs:90`:

    wall 1 (the holes cut from the blank, the web read off the cut
    part's bore walls, over 1e-9 of the study) NO LONGER REFUSES — the
    two-hole plate can now say this. Retire the probe and re-author
    crate::plate::plate as the cut
    (work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md).

The lane's measurement:
- On `conic/three-doors` at `e93649d84f`, before it merged main, the row
  passes (935 s), so wall 1 still refuses there.
- On `origin/main` `c2df2b2785` alone, in a separate worktree, the row
  fails (1051 s) with the text above.

So the wall moved on main, somewhere in the 160 commits between the
lane's earlier merge base and `c2df2b2785`, most of them BOXFINISH's
(lane partings, approx-slot, held_in/on_carrier). Main's own CI skips
the demos job, so no main run shows it; every PR's merge-ref run does.

What is owed is what the probe says: retire the wall-1 probe and
re-author `crate::plate::plate` as the cut, under TALLY's
`a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound`. Each
answer the cut plate now gives is judged against its oracle. That row
may close with it. Which merge moved the wall is not measured; a bisect
over `demos/tour` is about 17 min a step in debug.


## 2026-12-14: a second witness (SECTARMS' PR 8993)

PR 8993's hosted run on head `c2a27234fd` (run 49193537688, job
`demos (tour + wild)`) went red the same way, after that PR merged main
`a5b01a29e3`. `demo-tour certified` built `--profile ci-tour` reproduces
it there, and again with the PR's one kernel change taken out
(`topo/src/boolean/slit.rs` put back to `a5b01a29e3`'s): wall 1 no longer
refuses either way. So the move is main's, and it reached main by
`a5b01a29e3`.

## Closed (2026-12-24, tracker clean-up): fixed

The probe is retired: `cut_wall` in `demos/tour/src/tolerance.rs` asserts that the cut plate certifies, and its doc names what had refused it (the gap at a carrier's foot, now `geom::one_foot`).
