---
id: a-weighted-egg-less-a-rod-refuses-an-unsupported-spline-face
kind: issue
title: A weighted egg less a thin upright rod refuses, whole or halved: CurvedBooleanUnsupported, or PierceLeverUnread near the axis
status: open
opened: 2026-12-30
priority: P0
cost: M
---


Found by the review of PR 12336 on a cut egg, and measured again on its branch
at f64, ε 1e-9. That PR did not cause it: the whole egg refuses as its halves
do.

The egg is of four walls, 2.3 tall, its meridian weighted (the fixture of
`sweep`'s `a_wall_cut_clear_of_its_collapsed_side`), and it is split level at
0.5. The rod is upright and right through, 0.1 square, over
`y ∈ (0.05, 0.15)`.

| Rod over `x` | Less it, the whole egg | The upper half | The lower half |
|---|---|---|---|
| 0.1 to 0.2 | `PierceLeverUnread`, cause `Unbounded` | `CurvedBooleanUnsupported` | `PierceLeverUnread`, cause `Unbounded` |
| 0.3 to 0.4 | `CurvedBooleanUnsupported` | the same | the same |

Every one names a wall of the egg, kind `Nurbs`. A post up the axis of an
unweighted egg builds
(`sectarms/a-post-up-the-axis-of-a-spline-egg-takes-a-minute`). Whether the
weights or the place of the rod make the difference was not tried, nor which
gate refuses.

**Done when** all six build and hold their volumes.
