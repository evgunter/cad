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

## 2026-12-23: the pair certifies once no run gates a cell (`embed/no-run-gate`, PR 8537)

`OpensWithinBand` is gone with the lever its argument rested on, and
`B`, `G` is `Embedded` in 9 to 10 splits at both scalars, in every pose
that builds, at ε 1e-6 and 1e-9. So the walk certifies the control
tongue's tip without this corner. Whether a cell still meets the
three-edge branch there was not traced.
