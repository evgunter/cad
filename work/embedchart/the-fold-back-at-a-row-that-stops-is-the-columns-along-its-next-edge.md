---
id: the-fold-back-at-a-row-that-stops-is-the-columns-along-its-next-edge
kind: issue
title: Three readings stop a shared curve at its vertex, graph_read's fold-back, across_the_line and along_the_next_edge, where one would do
status: open
opened: 2026-12-23
priority: P2
---


## Finding

From `embedgate/corner-frame`. `graph_read`'s fold-back
(`crates/topo/src/injective.rs`, `stays_behind`) reads a shared row up to its
vertex where the next edge is straight in the chart and lies in, or falls back
from, its own column of a chart axis. `along_the_next_edge` reads the same
region for any next edge under a straight angle, in a frame whose columns run
along that edge, so nothing about the edge's step across the columns is
decided. One region has two spellings, and the fold-back's holds only where
the step is exactly zero or decided back.

`across_the_line` is a third: the curve over the axis that a coordinate line is
held on, where the first reading ran on along the line. `along_the_next_edge`
is asked after it, and neither takes every corner that the other does: that one
asks the curve in the cell alone, this one over the edge's whole span. A review
of PR 10438 counted 12 of 2,464 fixture cells that `across_the_line` alone
certifies. Two things to put right on the way: `in_columns`, which builds the
region, takes nine arguments, and `On::surface` is a flag that changes what the
list of edges beside it means.

**What the reviews of PR 10438 left, with no row that holds it.** None can certify
a pair that crosses.
- The far column is sought at 16 places along the shared edge (`PLACES_ALONG`). One
  past even the vertex's own column at none of them is refused at once, though a small
  enough cell might read it.
- A graze of the far column taken for a crossing (`across_at`'s upper end asked, not
  its lower) passes every row. The two differ by one evaluated point's rounding.
- The fine cell that decides whether a corner is split is 16 ε along each axis about
  the vertex, and the walk's last is 16 ε in diameter, where the halving put it. A
  corner with something else 8 to 16 ε off may be refused though the walk's would
  read it. A reviewer tried next edges 3 to 100 bands long and did not reproduce it.
- A gap of 1.2 ε between a corner's two edges, with nothing beside it, is split to the
  floor, where a sum past ε is refused at once. That is main's.
- The figures "0.214 ε at most, on 552 rows" and "128 of 200 rows lost" are of heads
  before PR 11224 changed how sections are fitted.

## What to build

One reader for the three. Drop the fold-back, `stays_behind` and the cell's
widening to the next edge's column, and `across_the_line`, and let their corners
come to `along_the_next_edge`. First count, over the tests that ask
`embedded`, the cells that certify by one and not the other: they sign the
separator's rate along different directions, and the column axis did matter for
the corner on a coordinate line
(`two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`).
