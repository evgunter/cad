---
id: an-arc-pieces-ball-is-sized-by-the-whole-arcs-speed
kind: issue
title: A piece of an arc is read in a ball sized by the whole arc's speed, so a long hyperbola spends the split budget
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## What

`ArcPiece::ball` (`crates/topo/src/shell.rs`) sizes the ball of each piece of a
spiric or spline edge by one speed bound, the whole arc's. A long hyperbola is
one span whose parameter runs fastest at its ends, by about the square of its
weight over the middle. So a piece in the middle is read far wider than it is,
and the cut spends its budget of 1024 splits.

A three-quarter frustum, base radius 1, 2 high, hollowed at `f64` (review of PR
10884):

| base to top | wall, of the top's radius | |
|---|---|---|
| 100:1 | 2, 20 and 40 % | builds |
| 300:1 | 2, 20 and 40 % | refuses `OffsetsCross` |
| 172:1, 2.9 high | drawn | refuses `OffsetsCross` |
| 542:1 | drawn | refuses `OffsetsCross`, and did before the arc was one span |

Before the arc was one span, 300:1 and 172:1 passed this gate and were refused
at the finish, so no body that built is lost.

## What is owed

A piece's ball by the speed over the piece
(`geom::carrier_speed::speed_sup_between`), with the four shapes as rows.
`work/tesslane/a-long-hyperbolas-one-span-is-meshed-in-proportion-to-its-weight.md`
is the same bound read by the mesher.
