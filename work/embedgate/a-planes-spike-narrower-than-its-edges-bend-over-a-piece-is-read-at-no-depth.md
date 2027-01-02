---
id: a-planes-spike-narrower-than-its-edges-bend-over-a-piece-is-read-at-no-depth
kind: issue
title: A plane's reflex corner is read at no depth where one of its edges bends more over a piece than it leaves the corner's middle by
status: open
opened: 2026-12-28
---

## Finding

From the reviews of PR 10475 (2026-12-28). A plane's reflex corner is read over a
turned axis (`crates/topo/src/injective/turned.rs`) only where each edge advances
one way along it over its whole piece at the vertex. An edge is cut into
`PIECES` = 64 pieces (`crates/topo/src/injective.rs:6085`), and a curve read
through a vertex is cut over about twice its span. That cut is the edge's, whatever
the cell.

The edges of a spike `δ` wide leave it `δ/2` off its middle. An arc that turns by
more than `δ/2` over the piece at the vertex turns back along the axis inside
that piece, so its advance has no one sign there. For two arcs of
half a radian that is a spike under about 0.031 radians (1.8°).

Such a corner is refused at once: the stored chart's answer that it is stuck
stands (`a_spike_too_narrow_for_its_edges_pieces_is_stuck_at_once`). It is a
reading that is missing, and not a wrong one. Where the stored chart answers
`Local` instead, the pair is split to the depth floor
(`a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell`).

## What it would take

`Turned::leaves` has to ask a finer piece. Since PR 12036 a run is cut finer in a
small cell (`Pieces::cut_to`), down to `RATE_SPAN` = 1/1024 of a piece, and the turned
chart's run is cut by it too. `leaves` still asks the edge's own piece, so it says no
before the finer ones are reached.

**Tried** (2026-12-28, PR 10475's head with PR 12036 merged, ε = 1e-9): with that
question left out, two unit arcs of half a radian, `δ` apart at the vertex, in cells
of `0.02 / 2ᵏ`. Every reading was held to the face's own points.

| `δ` (rad) | read first at `k` | cell |
|---|---|---|
| 0.03 | 9 | 3.9e-5 |
| 0.02 | 11 | 9.8e-6 |
| 0.01 | 13 | 2.4e-6 |
| 0.00245 | 17 | 1.5e-7 |
| 0.001 | 19 | 3.8e-8 |
| 0.0001 | 26 | 3.0e-10 |
| 1e-6, 1e-8 | not by 29 | 3.7e-11 |

So the question has to stay, for the spikes that no cut reads, and be asked of the
piece `RATE_SPAN` of the edge's own at the vertex. That is the finest there is, so
its *no* would hold at every depth. What such a pair then costs is to be measured: the
cell shrinks by about `δ²`.
No body is known to need it.
