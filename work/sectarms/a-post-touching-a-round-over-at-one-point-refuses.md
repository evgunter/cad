---
id: a-post-touching-a-round-over-at-one-point-refuses
kind: issue
title: A lofted post that leaves a torus, sphere or cone tangent at one point refuses in union, at every ε
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found measuring what limb three's chart tube still refuses
([limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes](limb-threes-chart-tube-refuses-a-turned-pair-it-certifies-on-the-axes.md)).

## What happens

A knob is rounded over up to a flat top, a circle of radius 0.225 m where
the round-over's meridian stands 0.5 rad off upright. A post is lofted on
that circle to a circle 0.3 m higher. Their union builds where the post's
wall leans off the round-over all the way round. Where the wall leaves
tangent to it at one point of the rim, it refuses, typed. At rest, on main
`09ecd387c2`:

| round-over | wall | 1e-6 | 1e-9 | 1e-12 |
|---|---|---|---|---|
| torus, minor radius 0.1 m | leans 2 to 4 cm, or upright | builds | builds | builds |
| | tangent at a wall's end | refuses | refuses, tube | refuses, tube |
| | tangent mid-wall | refuses | refuses, tube | refuses, tube |
| | tangent at a wall's end, 0.13 of the lean | refuses | refuses, tube | refuses, tube |
| torus, minor radius 0.03 m | leans 2 to 4 cm | refuses, tube | builds | builds |
| | upright | builds | builds | builds |
| | tangent, each of the three | refuses | refuses, tube | refuses, tube |
| sphere | leans 2 to 4 cm, or upright | builds | builds | builds |
| | tangent, each of the three | refuses | refuses, tube | refuses, tube |
| cone | leans 2 to 4 cm, or upright | builds | builds | builds |
| | tangent mid-wall | refuses | refuses, tube | refuses, tube |
| | tangent at a wall's end, both leans | refuses | refuses | refuses |

"Tube" is `EdgeUndescribed` over `TransversalityTube`, its margin in band
about zero. The cone at a wall's end refuses `SplineCrossingUnsettled` over
`CompositeRead::Posed`, in under a second. At 1e-6 the others refuse in
different places: the edge's angle at a sample, the seam's wedge or lever,
or the pierce's curvature. A torus refusal takes 40 to 130 s (opt 1), a
sphere's 10 to 20.

A wall tangent all the way round refuses too, and is not counted here: the
two then have no crossing to read.

So this is not the torus's own. On a bare quarter rim the sphere and the
cone tangent at an end certify at every ε, and the torus alone refuses
there. The rim of a whole body is two arcs, each half a turn.

## PR 10279

PR 10279, which reads a wall's side at its true distance from a cone or a
torus, is held for its cost. Read at its head `9d42223ba8`, on the bare
torus rims at rest and four turns: 1e-6 and 1e-9 as on main, and at 1e-12
the wall tangent at the start certifies, in all five poses. The posts
above on the torus of 0.1 m, the sphere and the cone build and refuse at
each ε as on main, so it does not answer this.

## Not traced

Which reading refuses first at each pose, and whether the half-turn arc or
the closed rim's two nodes is what the bare quarter rim lacks.

## Done when

The table's tangent posts build, or each refuses by a reading of the
geometry in a few seconds.
