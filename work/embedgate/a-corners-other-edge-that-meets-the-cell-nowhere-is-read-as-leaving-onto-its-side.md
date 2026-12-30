---
id: a-corners-other-edge-that-meets-the-cell-nowhere-is-read-as-leaving-onto-its-side
kind: issue
title: A corner's other edge that meets the cell nowhere is read as leaving onto the face's side, so the region drops face beyond the vertex
status: closed
opened: 2026-12-29
priority: P0
cost: E
closed: 2026-12-29
branch: embedgate/fold-back-off-the-near-side
pr: 12100
---

## Finding

From the two reviews of PR 12081 (2026-12-29).

`walk_from_vertex` (`crates/topo/src/injective.rs`) reads a corner's other
edge piece by piece from the vertex. It skips each piece that misses the
rectangle `R`, and answered `Walked::Holds` when none met it. The edge's start
is held only to within the band of the vertex (`on_vertex`), and `R` may have the
vertex on its edge. So an edge that starts a rounding outside `R` and runs away
from it was read as leaving onto the face's side, whatever its side.

At a reflex corner the face is then presented by the shared curve's side alone,
and the face on the curve's far side is not in the region. A review's search
found that for 1,599 corners of 1,599 such at `present` on main, with face
points up to 9e6 ε outside the region. No body is known to be wrongly embedded by it.

**Pairs that cross are certified on it** (the turned-corner lane's probe,
`scratch/embedgate/gap-probe-on-main`): on main `6b9d35d4477` with ε 1e-9, 12 of
179 crossing pairs. The gaps are 1e-11 to 0.9 ε, and one is certified crossing
some 30,000 ε deep.

`leaves_curve` and `leaves_line` read the walk this way, and through them the
fold-back, a corner of two arcs, a line's corner, the quadrants and the columns
along a next edge. `rise_from_vertex` already took a walk that reads nothing as no
answer.

## Fix

- **The rectangle walked holds the edge's own start**, which `on_vertex` keeps
  within ε of the vertex: `graph_read` widens its cell to it, and `grows_off_line`
  its reach. So the walk has the piece at the vertex to read.
- **A walk that decides no piece is `Walked::Unread`**, for every caller.
