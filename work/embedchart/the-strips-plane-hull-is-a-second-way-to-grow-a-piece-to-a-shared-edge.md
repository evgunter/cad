---
id: the-strips-plane-hull-is-a-second-way-to-grow-a-piece-to-a-shared-edge
kind: issue
title: The strip grows a plane piece to a shared line by its own hull, beside the toward presentation that grows any piece to a curved one
status: open
opened: 2026-12-18
priority: P3
cost: E
---


## Finding (embedchart/curved-strip, 2026-12-18)

`injective::strip` (`crates/topo/src/injective.rs`) reads a routed pair
on a shared edge in two ways. On a curved edge each piece keeps its
cell and is presented toward the edge (`Piece::toward`), and
`present_curved`'s step 1 grows the cell to the part of the edge over
its columns, reading the boundary afresh there. On a line edge both
faces must be planes, and each rectangle is grown by its own hull to
the edge's two ends (`strip_rect`), its ball and `Local` read afresh in
`strip` itself. So a plane piece is grown to a line's whole span by
one rule, and any piece to a curve's part beside the cell by another,
and a line shared by a plane and a curved face (a cylinder's ruling on
a plane) is grown by neither.

The toward rule reads a line edge too: `Piece::walls` holds it, and the
plane and chart presentations read it as a wall in reach. Retiring
`strip_rect` for it is one rule, grown to the part of the edge beside
the cell. It is a follow-up only if the wedge-clears rows (EMBED's
`embed/wedge-clears` bodies, the plane sliver at 19.9ε) show no
regression through the census door, which this row did not measure.

A second limit of the same rule, found by the same unit's sweep of the
readers of a piece's walls: a sphere piece's poses (`present_posed`,
`poses_of`) are built from the cell's own `Local` and carry no
`toward`, so a sphere piece presented toward a circle the stored chart
does not read as a coordinate line is read on the stored chart alone.
That only misses a certificate (a reading without the edge is the
cell's own reading). No body is known to need it.
