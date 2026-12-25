---
id: a-wedge-of-a-cone-or-of-a-balls-zone-does-not-open-at-its-flat-top
kind: issue
title: A wedge of a cone or of a ball's zone does not open at its flat top: its walls end at different heights on a curved edge, and no flat step closes that
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-wall-does-not-end-square-at-an-opening]
---

## Finding

A wedge (part of a turn) of a cone's frustum or of a ball's zone, opened at
its flat top, refuses:

> two walls beside it end at different heights, and the edge they share inside
> is curved, so no flat step closes the difference: give the wall that leans
> there a stretch square to the opened face

The flat side walls are upright, so they end at the top. The round wall leans
and ends higher or lower. The two ends therefore leave a step at each corner,
which `crates/geom-brep/README.md` (O4, *Opened*) closes along the joint: the
surface through the old edge and its moved twin. The old edge is a line on the
cone and a circle on the ball. Its moved twin is where a plane a thickness off
the axis cuts the moved cone or sphere, a hyperbola or a circle about another
axis, so the joint is in general no surface kind the kernel states.

Wedges of 1.2 rad and of half a turn, 30 mm high, at `t` = 0.5 and 2 mm:

| wedge | while an opened face was moved back out | with square ends |
|---|---|---|
| a cone that widens to the top | opened | **refuses** |
| a ball's zone | opened | **refuses** |
| a cone that narrows to the top | refused | refuses |

The first two are shapes that used to open. The advice in the refusal holds:
with a square stretch 0.5, 1 or 4 mm high at the top, all 36 cases tried open
(`shell_square_ends`,
`a_wedge_with_a_leaning_round_wall_opens_with_an_upright_stretch`).

## Another way to close the step, which is not O4's

The branch `shell/flat-wall-keeps-corner` stops the round wall's end at the
flat wall's inner plane. Every curve is then in one plane, and all three wedges
open. It makes another solid than O4 describes, and it chooses the wall that
gives way by its kind. A rule of that sort has to be stated for every pair of
walls without naming a kind, and it is Ev's to choose.

## Done when

The three wedges open, each with its volume checked against a figure worked
out apart from the kernel, and meshed.
