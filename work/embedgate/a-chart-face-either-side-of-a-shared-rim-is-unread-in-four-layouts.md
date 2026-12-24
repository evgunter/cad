---
id: a-chart-face-either-side-of-a-shared-rim-is-unread-in-four-layouts
kind: issue
title: The question reads a chart face either side of a rim it holds twice, but not in four layouts
status: open
opened: 2026-12-24
---

## Finding

`injective::present_two_sides` reads a chart face either side of a rim that it holds twice
and the pair shares. In four layouts it does not, and the pair is refused or its cells
split. No body is known to have one.

- **A visit three quarters round the rim's end.** The face holds the rim and an edge
  across it twice, and fills all four quadrants there. The sector runs on across the rim's
  line, so cut to its own side it would lose a quadrant (`sector_on_its_side`). Read as two
  parts, one a side, it would hold.
- **A second rim held twice, off the vertex.** It is left out, as an analytic seam is, so
  its points lie in the middle of a part, where no separator through it signs them.
- **A rim that is no coordinate line of its chart.** A use has no line to cut the cell at.
- **A section curve and a shared rim in one cell.** The readers of a curved wall leave a
  rim held twice out (`strip_empty`, `walls_beside`), and no separator signs a part with
  that line inside it. Argued from the code.

## Next

Nothing, until a body asks. The first is a few lines.
