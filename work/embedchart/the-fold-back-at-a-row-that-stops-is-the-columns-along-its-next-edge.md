---
id: the-fold-back-at-a-row-that-stops-is-the-columns-along-its-next-edge
kind: issue
title: graph_read's fold-back is the corner read in columns along its next edge, for a next edge in the chart's own columns
status: open
opened: 2026-12-23
priority: P3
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

## What to build

Drop the fold-back, `stays_behind` and the cell's widening to the next edge's
column, and let those corners come to `along_the_next_edge`. First count, over
the tests that ask `embedded`, the cells that certify by one and not the
other: the two sign the separator's rate along different directions, and the
column axis did matter for the reading that `along_the_next_edge` replaced
(`two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator`).
