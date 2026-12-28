---
id: a-point-far-from-a-marched-edge-reads-every-one-of-its-spans
kind: issue
title: A point far from a marched edge is read against every one of its spans, 2 ms a point at 1e-9 and 11 ms at the least ε
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query]
---

## What

`PiecedArc::contact` (`crates/topo/src/pieced_arc.rs`, `pieces_contact`)
places a point against a spline edge by reading a ball for each of its knot
spans (`SplineArc::roots`, `crates/topo/src/spline_arc.rs`), halving those
the point is not clear of. Nothing holds several spans at once, so a point
metres from the edge reads every span, and builds each one's control net.

## Measured

Tube ∖ ball of
`a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`,
opt 1, one local run (2026-12-25), over the 28 points that the walk reads off
an edge of its section:

| ε | spans | one point, mean | most |
|---|---|---|---|
| 1e-9 | 1 134 | 2.4 ms | 3.9 ms |
| 1.37e-12 | 5 893 | 11.1 ms | 14.6 ms |

About 2 µs a span. The op takes 5.8 s and 31 s, so these 28 readings are
about 1% of either. What else is read against the edge's spans in that time
(a ray's crossings, the validators) was not measured, nor how much of the
45° plane × torus rows' time at the least ε (1 142 s and 2 078 s) is this.

## Done when

- The spans are walked under a tree of boxes, or something that does as well,
  and a far point's reading does not grow with their count.
- What it saves an op is measured first: at 1% it is not worth its code.
