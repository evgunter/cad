---
id: a-ball-with-a-small-round-hole-less-a-wedge-beside-the-axis-refuses-its-volume
kind: issue
title: A ball with a round hole, less a narrow wedge beside the axis, refuses: a face's share of the volume is undecided
status: open
opened: 2026-12-26
priority: P1
cost: M
---


## What a user meets

A ball of radius 1, one full revolve, with one round hole in its side,
less a narrow wedge that does not reach the axis:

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
| radius 0.2 there | refuses | refuses |
| radius 0.04 at azimuth 0, height -0.37 | refuses | refuses |
| none, or a sector from azimuth 136 to 144 | builds | builds |

The wedge less the ball and the common part build in every line. A wedge with its
edge at azimuth 200 answers alike. One of 40 degrees, from 230 to 270, builds with
each hole.

The review of PR 11365 read the same three refusals on main before that PR
(`review-probes/ball-wedge-11306/gen10.py vol`, on the branch
`doors/lists-keep-their-entries-review`). It
refuses so with a second wedge over both poles too.

## Not known

Which reading of the holed face's volume stays undecided, and what the wedge's
width has to do with it: the wedge's sides cut the ball in circles that miss the
axis, and the narrow wedge's meet at a sharper corner.

## Done when

The table builds in every op.
