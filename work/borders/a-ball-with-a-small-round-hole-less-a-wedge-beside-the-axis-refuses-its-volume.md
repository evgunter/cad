---
id: a-ball-with-a-small-round-hole-less-a-wedge-beside-the-axis-refuses-its-volume
kind: issue
title: A ball with a small round hole, less a wedge beside the axis, refuses: a face's share of the volume is undecided
status: open
opened: 2026-12-26
priority: P1
cost: M
---


## What a user meets

A ball of radius 1, one full revolve, with one small round hole in its side,
less a wedge that does not reach the axis:

> the Boolean's result is not a finished body, so no body is returned: a solid's
> volume could not be computed to check that it is not inside-out: a face's
> contribution is undecided

## Measured

`f64`, the default ε, on PR 11306's head `1fa32bf4b8d`. The hole is a radial
peg from radius 0.2 out; the wedge a prism with its edge 0.3 from the axis at
azimuth 250, from azimuth 240 to 260, over heights -2 to 2. Azimuths are from
the seam.

| Hole | Ball less wedge | Union, in both orders |
|---|---|---|
| radius 0.07 at azimuth 140, height -0.04 | refuses | refuses |
| radius 0.04 at azimuth 0, height -0.37 | refuses | refuses |

It refuses so with a second hole, and with a second wedge over both poles, too:
36 results of 1,152 scenes cut down from the review of PR 11306. The same
wedge past a sector-shaped hole builds.

## Not known

Whose limit the reading meets: how small the hole is, or what the wedge's off-axis
section is. Not run on main without PR 11306, nor with a larger hole.

## Done when

The table builds in every op.
