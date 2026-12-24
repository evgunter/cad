---
id: a-shared-rim-held-twice-is-unread-at-a-sector-over-half-a-turn-and-off-a-charts-lines
kind: issue
title: The question reads a chart face either side of a rim it holds twice, but not at a sector over half a turn, nor where the rim is no coordinate line
status: open
opened: 2026-12-24
---

## Finding

`injective::present_two_sides` reads a chart face either side of a rim that it holds twice
and the pair shares. In two layouts it refuses the pair, and no body is known to have one.
A third, a sector between the rim and a curve, has its own row
(`a-sector-between-a-shared-rim-held-twice-and-a-curve-is-refused`).

- **A sector three quarters round the rim's end.** The face holds the rim and an edge
  across it twice, and fills all four quadrants there. The sector runs on across the rim's
  line, so cut to its own side it would lose a quadrant (`sector_on_its_side`). Read as two
  parts, one a side, it would hold.
- **A rim that is no coordinate line of its chart.** A use has no line to cut the cell at.

## Next

Nothing, until a body asks. The first is a few lines.
