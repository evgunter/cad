---
id: a-pipe-cut-across-an-elbows-flared-joint-refuses-between-the-cone-and-the-cut
kind: issue
title: A pipe cut by a plane across the joint of an elbow and a flared leg is refused between the cone and the cut's plane
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

An elbow of a ring torus (`R = 2`, `r = 0.5`, 1.5 rad) joined with a leg a metre
long, less a block whose near side is a plane along the torus's axis, across the
joint. The body of `crates/sweep/tests/a_pipe_cut_across_its_elbows_joint.rs`,
its leg a cone's frustum and not a cylinder. `f64`, ε 1e-9, every face, 65,536
pairs:

| the leg's far radius | less the block, and within it |
|---|---|
| 0.5, a cylinder | all 8 cuts `Embedded` |
| 0.3, a taper | all 8 `Embedded` |
| 0.7, a flare | all 8 refused `Uncertified`, `Departure`, depth 40 spent, 391 to 658 splits |

The flare's pair is the cone and the cut's plane, across the conic they share
(planes at 1.2 and 0.7 from the axis, leaning either way, each subtracted and
intersected).

**Not traced to a cell.** What sets the flare apart is that its joint is concave,
so the cut's flat face has a reflex corner there, of a spiric and a conic, and the
taper's has a convex one.

## What a fix needs

First the stuck cell, and which of the two faces is unread in it.
