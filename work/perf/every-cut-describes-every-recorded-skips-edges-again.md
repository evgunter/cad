---
id: every-cut-describes-every-recorded-skips-edges-again
kind: issue
title: every cut describes the edges of every curved run it leaves unmerged again
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-chain-of-cuts-re-checks-the-whole-body-at-every-cut]
---


Counted in instructions (callgrind, one thread, assertions off) on
`perf/cut-quadratics`, in the plate scenario of
`a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`: one more hole
through a plate that already has 24, 99 or 199.

## The finding

A hole's wall is two half cylinders, which the merge leaves unmerged and
records as skipped, since gluing them would close the cylinder's period.
`describe_worklist` (`crates/topo/src/boolean/ops.rs`) puts every edge of
every skipped run on the list of edges to describe, and
`describe_edges` describes each again. So a cut describes the edges of
every hole already there, which it did not move: 804 `restate_edge`
calls for one cut at 199 holes.

| `describe_minted_edges` | 24 | 99 | 199 | last exponent |
|---|---:|---:|---:|---:|
| each edge walking its two faces' boundaries | 74M | 367M | 946M | 1.35 |
| each boundary walked once a pass | 66M | 260M | 537M | 1.04 |

The walks were 416M of the 946M and grew with the square. A pass now
holds what it has walked (`wedge_reach::Describing`), so what is left is
in proportion to the holes already there. It is still 14% of the cut, for
edges that the cut did not touch.

Counted again on main `2057ed3ff`: the pass is 74M without the shared walk
and 66M with it at 24 holes, 368M and 260M at 99, and the whole cut 1,832M
and 1,722M at 99.

## What a description rests on

Read from `describe_edges` and `Body::certify_edge_spec`:

1. the edge's carrier, interval and end points;
2. the surfaces of its two faces, keys and values;
3. on a spline face, the edge's stored image in that face's chart;
4. the reach: how far the two faces' vertices stand from the edge's
   middle, and, where that reads a Zero, their covers. It levers the
   wedge's angle, so it decides smooth against transverse;
5. for an edge that is still a scaffold, the runs recorded as skipped.

All but the reach are the edge's own. The reach is of the whole face, and
every hole changes the top face, so asking whether the face changed would
describe every rim again.

**What a trim leaves true of the reach.** The bound from below rests on
one vertex of each face, its farthest, and holds while that vertex is in
the face. The bound from above is the cover, and a trimmed face stays in
its old cover. A trim's new vertices lie in it too, so they raise the
bound from below no farther than the old bound from above. So where the
farthest vertex stays, the reach stays between the two old bounds: a
definite sign read at the one from below stands, and a Zero that held at
the one from above stands. A face that grew, by a union or a merge, or
that lost its farthest vertex, has no such bound.

## What to do

Pass over an edge that did not change, with the carry for each edge that
the chain-of-cuts row asks for, which compares the reach as a value by
the argument above. A skipped run that both operands' bodies already
carried unmerged then keeps its descriptions. `describe_edges` already
leaves a smooth edge whose description is not stale.

**Not taken**: passing over every edge whose description names its faces'
current surfaces, and leaving the reach to tier 3. Where a trim removes
the farthest vertex, an edge that is corrected silently today could be
refused at the gate.
