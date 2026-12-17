---
id: a-needles-tip-cell-holding-its-third-edge-is-presented-by-no-corner
kind: issue
title: A sliver triangle's cell at its tip holds its third edge at every depth and is presented by no corner: the sliver branch reads a corner off the cell
status: open
opened: 2026-12-17
priority: P3
cost: M
---



## Finding (embedcorner/tongue-needle, 2026-12-17)

The control tongue's needle `G` (`S1`, `Ga`, `Tb`; `6e-8` across at
`Tb`) is never split across its width, so every cell of `G` holding
`Tb` also holds the far edge `Ga–S1`: three edges. `present_plane`'s
three-edge branch reads the corner of the first edge with a neighbour at
each end, ordered by both ends in the cell (none are), and skips a
corner whose cap is a shared edge. On the trace of `B`, `G` (main at
`8bb750d9d5`, 61 reads of cells holding `Tb` on both faces) it read a
corner at `S1` or `Ga`, off the cell, and refused `Local` at every depth.
The pair is refused before this on `embedcorner/tongue-needle`
(`OpensWithinBand`), so no verdict rests on it; a sliver whose tip
corner does part from its partner would meet it.
