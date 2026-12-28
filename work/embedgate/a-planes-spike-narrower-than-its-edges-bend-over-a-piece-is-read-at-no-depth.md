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
`PIECES` = 64 pieces (`crates/topo/src/injective.rs:6082`), and a curve read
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

A piece at the vertex that gets finer with the cell. `monotone_run` would halve
the edge's end piece toward the vertex until the near half has left the columns,
and hand the far half on as a run of its own, to be held apart from the rectangle
as any other run is (`apart`). The arc does come back over the spike's columns, a
distance of about `δ` away, so the far half has to be read, and not dropped. That
changes the reader of every chart, and `Run`'s members are then no longer indices
of one cut (`Pieces`, `Node`, `reaches_end`). No body is known to need it.
