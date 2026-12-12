---
id: lens-graphs-far-vertex-check-compares-the-curve-with-itself
kind: issue
title: lens_graph's far-vertex on_vertex check compares the curve's value with itself, so it cannot fail
status: open
opened: 2026-12-09
priority: P3
cost: E
---


## Finding

Found by the review of PR 8827 (`review/census-injective-341.md`, S1,
on `embedcorner/review-census-injective-341`, `531696ab21`). The code is
pre-existing, from PR 8188 (`embedcorner/lens-second-order`). Cited at
main `02a71cadfb`.

- `lens_graph` builds the far vertex's `point` from the curve itself:
  `shifted(h.at(at(End::of(e, far).pick(span))), k)`
  (`crates/topo/src/injective.rs:12645-12647`).
- `lens_leaves` then recomputes `start = h.at(at(end.pick(span)))` for
  that vertex and checks `on_vertex(shifted(start, k'), point)`
  (`injective.rs:12538-12541`). That compares the value with itself, so
  on the graph path the check cannot fail.
- The far vertex's stored position (`b.vertices`) is never consulted on
  this path. The line-corner and plane paths pass an independent point
  (`point(vm_far)`, `[at(vx), …]`).

**Not measured:** whether something else on the graph path guarantees
that the far end lies at the vertex. If nothing does, a lens whose far
end misses its vertex is read as if it met it.

## Fix

Pass the far vertex's own position (`b.vertices`) as `point`, as the
line-corner and plane paths do. Then show a row that reds when the check
is made vacuous again: a mutant that passes the curve's own value.
