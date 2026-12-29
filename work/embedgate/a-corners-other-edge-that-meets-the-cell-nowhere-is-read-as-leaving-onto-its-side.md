---
id: a-corners-other-edge-that-meets-the-cell-nowhere-is-read-as-leaving-onto-its-side
kind: issue
title: A corner's other edge that meets the cell nowhere is read as leaving onto the face's side, so the region drops face beyond the vertex
status: closed
opened: 2026-12-29
priority: P1
cost: E
closed: 2026-12-29
branch: embedgate/fold-back-off-the-near-side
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
points up to 9e6 ε outside the region. A pair parted on such a region is not
shown apart where the face is. No body is known to be wrongly embedded by it.

`leaves_curve` and `leaves_line` read the walk this way. `rise_from_vertex`
already took a walk that reads nothing as no answer.

## Fix

A walk that decides no piece is `Walked::Unread`, for every caller
(`embedgate/fold-back-off-the-near-side`).
