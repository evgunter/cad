---
id: a-ray-beside-a-curved-edge-reads-it-from-a-place-that-depends-on-where-it-started
kind: issue
title: a ray beside a curved edge reads it at a place that depends on where the search started, so a box answers over members that read it otherwise
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
pr: 11018
branch: attempts/curved-edge-sign
---


Two faults of `solid_contain::curved_edges::passes` on main, found by the
review of PR 11018 and by tracing what it found.

## The start

A face's crossing past the band from the edge is an answer of its own: the
ray is clear of the edge there. One not shown past was carried to where the
ray passes nearest, which can answer that the edge is met. The test was read
as one that only prunes, and left nothing. So a box about K·ε from the edge
held members of both answers, and certified.

**On main, for an edge met within ε.** The line x = 1 along y, a ray square
to it that passes 0.7 ε off, started 9 ± 1.3 ε along: the box and its middle
meet the edge, and the member started at 10.3 ε is clear of it. Of whole
rays aimed at this, 35,385 boxes certified on main, and none of the
certified boxes had such a seed.

## The search

The nearest place was sought by eight alternating feet. Each closes only the
square of the sine of the angle between ray and edge, so beside a shallow ray
they stop short, at a place that depends on the start. Over a box they could
also run away from the edge: 674 of 6,088 clean boxes wholly in band of a
10:1 ellipse read clear of it where every sampled member met it.

**On main**: a cylinder cut at 40°, aimed at (-0.11422507577557063,
0.48677780592672665, 2.09584621826423) by an aimed ray, which is 10° off the
normal it is given, here (0.7145154842653529, 0.15763552375452464,
-0.6816294186694738). The edge's one passage was read
at two places 10 ε apart. The box ±0.007 ε answered Out, and its member at
-0.007 ε grazed.

**The ray parts there and the answer does not.** `point_in_solid`, with all
its rays, gave the box, its middle and three members the same answer at the
aim and at 20 ε, 1e-6, 0.01 and 0.3 before and past it. Two limits: it picks
its own directions, so it need not have cast this ray, and the run was on
PR 11018's code with the cures and not on main's.

## What the search had hidden

A crossing stood for a met edge only within K·ε of the passage along the
ray. On a shallow ray the true passage lies many times that from a crossing
that is still in band of the edge, where no face can say whether it holds it.
The feet passed that rule by stopping near the crossing they came from. A
crossing is the edge's where it lies in band of the edge.
