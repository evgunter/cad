---
id: a-union-that-built-refuses-joined-rest-unread-at-a-touching-boundary
kind: issue
title: Twelve unions that built refuse JoinedRestUnread, the pair's chart region reading TouchingBoundary
status: open
opened: 2026-12-25
priority: P1
cost: E
---

Main at `5cced93e659` refuses 12 union orders of plain solids that main at
`e3f2b080819` built at the right volume. The refusal is
`JoinedRestUnread { operand: A, why: Area(TouchingBoundary) }`, which
PR 11129 brought (`Held::joined`, `crates/topo/src/boolean/ops.rs`). Main
was run alone, with no other branch in it. Found by the SPLICE lane of
PR 11174, whose head answers the same.

**To repeat:** `analysis/splice/joined-run-battery/review2/rv9_random.rs`
on the branch `splice/review2-11174-extra-record-row`, with `RV_SEED=1
RV_N=40 RV_ONLY=15,28`, at ε 1e-9. 2 scenes of the 40 are
touched. The faces that each refusal names:

- Scene 15, a block, a ramp, a prism and a bar, lean -19.0811 degrees. The
  bar is joined last, and that step refuses: `[0,1,2,3]` 13 and 3, 8 and 1;
  `[0,2,1,3]` 7 and 3, 13 and 9; `[1,0,2,3]` 13 and 3, 2 and 1; `[1,2,0,3]`
  18 and 1, 2 and 1; `[2,0,1,3]` 12 and 1, 13 and 9; `[2,1,0,3]` 18 and 1, 8
  and 1.
- Scene 28, the same four and a second ramp, lean 9.5144 degrees. The bar is
  again joined last, after the second ramp: six orders, with the same pairs.

**What is not known:** whether the two faces rest on each other. The
volumes are right, and a crack does not show in a volume (SCALAR's log says
so of the arc seats: such a row is held by the area). If they do rest, the
refusal is right and its name is the poorer one. If they only share a
stretch of boundary, the reading refuses ordinary unions.

**It reddens two rows of `sweep`'s slow set too**, with the same reason
(run on PR 11174's head, main at `5cced93e659` merged in, ε 1e-9):
`crates/sweep/tests/join_pierce_runs_sweep.rs`,
`a_six_crossing_pair_at_the_notchs_shared_corner_builds_in_both_orders` and
`a_four_and_a_two_crossing_pair_at_the_notchs_corner_build_every_op`, 3 runs
each, unions with `operand: B`. A pull request's gate does not run them.
