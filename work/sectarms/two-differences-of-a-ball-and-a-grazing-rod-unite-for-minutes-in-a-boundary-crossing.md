---
id: two-differences-of-a-ball-and-a-grazing-rod-unite-for-minutes-in-a-boundary-crossing
kind: issue
title: Two differences of a ball and a rod run past 570 s in the boundary crossing's curve walk at the least ε
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the review of PR 12196, 2026-12-29. It is on both arms of that review,
so the change did not bring it. P1 until the operation is shown to end.

## What

A is a ball of radius 1 at the origin with its poles along
`(0.6, 0.48, 0.64)`, and B a rod of radius 0.4 along `z` with its axis at
`x = 0.6 + 30 ε`, so that it all but touches the ball from inside. At
1.37e-12, `(A ∖ B) ∪ (B ∖ A)` had not answered after 570 s. The time is in the
curve-pair walk of `boundary_crossing`
(`crates/topo/src/boolean/carrier_cross.rs`).

Not traced: which two curves are walked, and whether the walk ends.

## Done when

The union answers, or refuses with a type, in the time that its neighbours take
(`crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs`), with a row at this
pose.
