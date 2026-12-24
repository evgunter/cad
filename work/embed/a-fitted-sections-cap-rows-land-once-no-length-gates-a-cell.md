---
id: a-fitted-sections-cap-rows-land-once-no-length-gates-a-cell
kind: issue
title: The rows of a cap bounded by one fitted section land once no length gates a cell's certificate
status: open
opened: 2026-12-24
priority: P2
cost: E
---


## To land

Three rows of `sweep`, written in PR 10477 and kept on its branch,
`embedgate/closed-section-run` (`d1215186c1`), in
`crates/sweep/tests/a_fitted_sections_cap_is_embedded.rs`. Each costs
minutes, so each needs its slow-set entry, which the branch has. On the
embedding gate `Budgets` has one more field (`max_decisions`) to state.

They land once PR 8537 is in, in this order:

1. `a_cap_off_its_edge_never_passes_tier_3`, **which must refuse**: a
   ball's cap moved a thousandth off its edge, bounded by a fitted section
   or by a circle, can read `Embedded` on fixture facts, and tier 3 must
   refuse every such body.
2. `a_ball_moved_through_its_patch_is_told_to_cross`: the same lens with
   its ball moved a hundredth across the wall.
3. `a_ball_through_a_wall_is_embedded_in_every_op`: ∩ and both
   differences, as built and turned, in 247 to 546 splits.

## Why PR 10477's own change is not needed

It gives a face bounded by one closed spline a run from that edge, for the
length a cell's certificate asks. PR 8537 takes that length out. With 8537's
change to the first-order arms copied into the gate at `be8ea023f5`, and
without PR 10477:

- the three rows pass;
- 20 of BALL-WALL's 24 tests pass, the same 20 as with PR 10477, and the
  same four fail.

The copy is not a merge of PR 8537, and that tree had no rest ask (PR
10220), so the rows are to be run again when they land.
