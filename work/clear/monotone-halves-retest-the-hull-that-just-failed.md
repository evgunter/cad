---
id: monotone-halves-retest-the-hull-that-just-failed
kind: issue
title: after a cell against itself fails the monotone arm, its two halves re-test the hull that just failed
status: open
opened: 2026-11-01
priority: P3
cost: E
---


Found by the PRICE designers (2026-11-01). When a cell against itself fails
the monotone arm, it splits, and each half re-tests a hull containing the
one that just failed. Measure, and skip the re-test where it cannot pass.

## Measured (2026-12-10, EMBEDWALK lane `spring-pairs`)

On the tour's round-wire spring (`demos/tour/src/projectbox.rs`,
`standing_spring`), at the gate's budgets, probe run 48527814072
(branch `embedwalk/spring-pairs-probe`, not for merge) logged every
cell pair. Of 47,439 adjacent same-face pairs that failed the monotone
arm and split, 28,841 (61%) asked `injective::monotone` over a hull
identical, bit for bit, to one that had failed one level up. The arm
is deterministic, so each of those re-tests was certain to fail.

Two shapes make them:

- `split_self`'s middle pair `(p, q)`, whose hull is the parent cell;
- `split_by` halving one cell of an adjacent pair along the side they
  share, which leaves the hull unchanged until the partner is halved.

They cost a level of reads, not leaves, and are not why that body
refuses `Budget(Pairs)` (EMBEDWALK's
`the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself`).
