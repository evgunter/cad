---
id: an-arc-nearly-along-the-line-at-a-joint-is-told-that-its-walls-cross
kind: issue
title: Two moved walls are told that they cross where an arc leaves their shared corner nearly along the line their planes share
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the review of PR 12187 (2026-12-29) on the crossing gate alone, and
measured again there. No body is known to meet it.

`MovedWall::cut` (`crates/topo/src/shell.rs`) clears the piece of an arc that
leaves a corner of both walls (`ArcPiece::sure_height`), whatever its angle to
`L`, the line that the two walls' planes share. The pieces after it are read by
their balls. At a height `y` over `L` a ball clears only when it is smaller than
`y`, so an arc at a slope `m` takes about `1/m` pieces for every doubling of its
height, and `ARC_SPLIT_BUDGET` is 1024. Past the budget the balls that are left
go into the set as they are, and `walls_cross` answers with the stretch of `L`
that they reach over. That is `ShellError::OffsetsCross` for walls that meet at
their corner alone.

**The pose.** One wall in `z = 0` has a corner at the origin. A parabola leaves
it with the control points `(0, 0)`, `(1/2, m/2)`, `(1, m + c·m)`, the wall above
it. The other wall, in `y = 0`, has the corner too and holds the `x` axis over
`[0, 1]`. At ε 1e-9 and 1.37e-12 the answers are the same:

| `m` | `c = 0.01` | `c = 1` | `c = 100` |
|---|---|---|---|
| 1e-2, 3e-3, 1e-3 | clear | clear | clear |
| 5e-4 | clear | clear | crosses, 2.4e-5 m |
| 2e-4 | clear | crosses, 3.9e-4 m | crosses, 1.2e-4 m |
| 1e-4 | clear | crosses, 4.6e-4 m | crosses, 2.4e-4 m |
| 1e-5 | clear | crosses, 4.9e-4 m | crosses, 9.8e-4 m |

At 1e-6 it begins sooner: at `c = 100` a slope of 3e-3 is told that it crosses,
and at `c = 0.01` one of 1e-5.

## What is owed

A piece away from the joint cleared by its height off `L`, and not by its ball:
its height at the middle, less what its slope there and its bend can take off
over half the piece. That is as cheap as the ball and does not shrink with the
slope, so the pieces at a slope `m` double in length as the ones at a steep one
do.
