---
id: a-points-boundary-reading-asks-every-edge-of-every-other-cycle
kind: issue
title: Tier 3 reads each cycle's distance to every edge of every other cycle, clear or not, and that is half of what placing holes still costs
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Left by `sect/clear-loops-skipped` on 2026-12-24, which stopped the paths of
tier 3's one-region clause from crossing edges that they stand clear of.

`Region::on_boundary` (`crates/topo/src/region.rs`) reads a point's distance
to every edge of the region before any path, and on a spline edge that is a
search (`spline_edge_hit`). The clause asks each cycle against each other
one, so a wall with n holes is asked about n² pairs, and each pair pays it.

Callgrind, one thread, on `sect/fitted-spans` at `a3562ee921e` with that
branch's change (10⁹ instructions, a cylinder united with a body of n pins):

| pins | `one_region::door_side` calls | `door_side` | of it, `on_boundary` | whole process |
|---|---|---|---|---|
| 3 | 60 | 0.36 | 0.13 | 19.7 |
| 10 | 480 | 2.48 | 1.24 | 67.5 |

So it is 2% of the ten-pin part, and grows with the square of the holes.

The edge's cover (`RegionEdge::cover`) says from outside that a point is far
from it, and would answer nearly all of these. It was left alone because
each distance is a decision on the region's own row and is recorded,
outside `k_stats::read_in_turn`, so that pruning one takes a record away.
The paths' readings are inside it, where a skipped one was never recorded.

## Done when

It is decided whether a distance that a cover shows to be past the band is
still recorded, and on what margin. If it need not be, the pre-pass leaves
such an edge out, on every door that has one.
