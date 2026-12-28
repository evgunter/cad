---
id: a-loop-pinched-at-a-sheets-apex-at-exactly-half-a-turn-is-refused-by-its-ties-copy
kind: issue
title: A loop pinched at a sheet's apex across exactly half a turn is refused by the copy its tie takes
status: open
opened: 2026-12-25
priority: P3
cost: C
---

## What

`crates/geom-brep/src/chart_singularity.rs` `sum_walk` names each step of a
loop's azimuth on the copy nearest zero. Across a singular point of the chart
that the loop passes through, a step can be exactly half a turn, and either
copy is right: which side of the loop any other point is on is the same by
both. The winding is not: the two copies sum to windings one apart.

That copy reaches an answer in one place. `walk_loop` keeps bisecting a loop
that reads no winding until its area clears the error bound, and gives none
where a bisection moved the certified steps and the winding then reads other
than zero. By one copy the loop winds and answers at once; by the other it does
not, and can be refused there.

**Two poses that show it**, found by a review of PR 11017, which forced both
copies on 96 loops (1,728 readings; no side moved):

- At `f64`, six poses of two petals pinched at a sheet's apex exactly half a
  turn apart are refused, and each answers with the copy forced either way. One
  is `R = -0.5`, `r = 1`, the lower apex, the rim at `v = 0.6`, run reversed.
- A box of the turn, `pi` give or take 1e-3, reads winding 0 where its member
  `pi + 5e-4` reads -1. So the two can differ in whether they answer, and not
  in the answer.

The refusal is loud (`Unread`), and no body was built that meets it.

## What a cure could be

The guard asks for the winding of one copy. It could ask whether the reading
moved by more than the copies of the steps at a singular point account for, or
take the other copy where the first is refused.
