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
through a vertex is cut over about twice its span. The cut is the edge's, and does
not get finer with the cell.

The edges of a spike `δ` wide leave it `δ/2` off its middle. An arc that turns by
more than `δ/2` over the piece at the vertex turns back along the axis inside
that piece, so its advance has no one sign there, in every cell. For two arcs of
half a radian that is a spike under about 0.031 radians (1.8°).

Such a corner is refused at once: the stored chart's answer that it is stuck
stands (`a_spike_too_narrow_for_its_edges_pieces_is_stuck_at_once`). It is a
reading that is missing, and not a wrong one. Where the stored chart answers
`Local` instead, the pair is split to the depth floor
(`a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell`).

## What it would take

A piece at the vertex that gets finer with the cell. PR 12036
(`embedgate/curve-cut-to-the-cell`) has it: `Pieces::cut_to` halves the pieces in
a cell's columns until each is no wider than the columns are, for the chart's own
axes. The turned chart's run would be cut by the same function. The arc comes back
over the spike's columns about `δ` away, and is held apart from the rectangle as
any other run is (`apart`).

`Turned::leaves` then has to follow. It asks whether any depth reads the corner,
by the pieces as they are cut now, and its *no* rests on their not getting finer.
`cut_to` stops halving at `RATE_SPAN` of a piece, so there would still be a spike too
narrow to read, and the question would be asked of the finest cut.
No body is known to need it.
