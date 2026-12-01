---
id: a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray
kind: issue
title: a curved edge's definite sign at a corner is levered at its samples' chord from the vertex, which is no point's stand-off from the other direction's line
status: parked
opened: 2026-11-30
priority: P1
cost: H
blocked_on: [7948]
---


## The finding

From the second round of the fork on
`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`, and
confirmed by the `sector-departure` lane (PR 7942) on 2026-11-30.

A sector's first-order signs are a sine or cosine between the TANGENT
directions out of the pivot, times a lever. For a curved edge the lever
from below is the greatest distance of the edge's samples from the pivot
(`geom_brep::edge_reach_bounds`, its sampled reach): a lower bound on the
edge's far distance from the vertex. A sample of an arc is not on the
tangent ray, so that chord times the sine is not a lower bound on any known
point's stand-off from the other direction's line. Two arcs that leave a
vertex at angle θ and bend toward each other with relative curvature κ stand
`sθ − κs²/2` apart, at most `θ²/2κ`, where the lever reads `sθ`. On a line
edge the product is exact. The departure record's bend enters only one
order down (the parting, where a first-order sign reads Zero along a
bound), not the first-order sign.

PR 7942 is no worse than main here: the lever it replaces bounded the
edge's diameter from below, up to about 10% longer on the suites' ellipses.

## What it waits on

PR 7948's text: a lever from below only "along an edge that runs straight
out of that point", and a definite sign otherwise a known point's own
stand-off. With Ev's yes this row is a unit: a curved edge's definite sign
at a corner read at a known point of the edge against the other direction's
line (or plane), counting every body whose outcome moves.

Also to settle in that unit, from a designer: a divider's lever from below
assumes the point at the corner's arm along the divider lies in the part
where both edges run; a face boundary that cuts into the sector before the
arm would break that.
