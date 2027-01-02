---
id: an-arc-pieces-ball-is-sized-by-the-whole-arcs-speed
kind: issue
title: A piece of an arc is read in a ball sized by the whole arc's speed, so a long hyperbola spends the split budget
status: closed
opened: 2026-12-25
priority: P2
cost: M
closed: 2026-12-29
pr: 12078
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

## 2026-12-25: a hyperbola's arc is cut to even spans

PR 10418 mints the hyperbola on simple inner knots, whose spans each cover a
ratio of 4 at most, so its speed is far more even and every shape of the
table builds, 542:1 with them. They are rows in
`sweep`'s `a_frustum_much_wider_at_its_base_hollows`. The ball is still sized
by the whole arc's speed, so an unevenly run arc of another kind still pays;
I have no body that does.

## Closed

PR 12078: each half is read at the speed of the spans that its own window
meets. The body that paid was a third-turn wedge of a whole cone, whose
arcs end up to a hundred times slower than they start
(`sf2b_r2_probes::a_whole_cones_wedge_hollows_at_its_apex_corner`). A piece
is also halved until its ball is zero to the band, where it stopped at the
escalation width.
