---
id: a-sphere-cell-read-in-a-pose-drops-a-strip-no-stored-cell-is-taken-out-over
kind: issue
title: A sphere cell read in a pose may drop a strip beside the pose's line that no neighbouring cell is taken out over
status: open
opened: 2026-12-24
priority: P1
---


A sphere's cell that its stored chart does not read is read in a chart about
a circle in its reach (`present_posed`, `crates/topo/src/injective.rs`), by
`present_chart_in` with that chart's own lines. There too a cell past a line
by all but a strip reads `Vacuous`, by the touch (`vacuous`), and drops the
strip.

**The argument for a dropped strip is made on the stored chart.** The module
docs ("A dropped strip is the neighbouring cell's") give the strip to the cell
the other side of the dropping cell's side, taken out to the line. A pose's
line is no line of the stored chart, and lies along no side of the walk's
cells. The neighbour is taken out to the lines of its own chart and, where it
too is read in the pose, to the pose's; but a neighbour that the stored chart
reads by that circle as a curve is presented over its own columns, and a face
point of the strip may lie a rounding outside those.

**How large:** a strip at most, a quarter of the clearing distance (2.5ε). A
point in it is within a strip of the neighbour, so the neighbour's pair is
asked; what is not shown is that its presentation holds the point.

**It predates PR 10210**, which bounds the strip; before it the same strip had
no bound but `few_ulps`.

**No pair and no body that certifies wrongly by it is known.** PR 10210's review
found no crossing in 8,000 points. One could hide only within 2.5ε of the pose's
line, which is the face's own edge. A pose places the cell as a rectangle over
its box, so it usually reaches well past the cell, and the dropped strip then
holds none of the cell. That is not so where the box is tight at a corner of
the cell.

**Ways to close it:** grant a pose no strip (`Strips` of no width), if the
cells whose corner lies on the pose's line are then still read at some depth;
or decide that the dropped strip of the pose's rectangle holds no point of the
cell.
