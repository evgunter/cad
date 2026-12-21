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

## From the review of PR 9676 (2026-12-21)

Citations are at PR 9676's head, `crates/topo/src/injective.rs`:
`strip` :2015, `strip_rect` :2056, `Piece::walls` :1496.

**Readers of `local.edges` that ignore `toward`.** Each reads the cell's
own reach alone, so a piece presented toward an edge is read there as
its cell. Each is a missed certificate at worst, never a false one,
since the strip keeps only `Certified`:
- `plane_part_corners` (:4586, :4591): the plane part reading;
- `unplaced_line` (:5254): a line in reach with no place at any depth;
- `poses_of` (:7451): the sphere's poses, as above;
- `strip_empty` (:18172);
- `needs_smaller` (:21617): a shared edge in reach presented with no zero.

**A curved shared edge that is a coordinate line on one face** (a
circle on a cylinder or a cone, a latitude on a sphere) is no chart
wall there, so a piece presented toward it is read by
`present_chart_in`'s line loop (:6626), which widens the rectangle to
the line only where the gap is no wider than the cell. It is never
grown to the edge as `present_curved` grows a curve. Reviewer A's
MINOR-3. The one rule asked for above would cover it.

**Pinned by nothing.**
- `Piece::walls`' dedupe (:1499, `!walls.contains(&i)`): removing it
  leaves every row green, as a wall read twice reads the same.
- The mutant that skips re-reading `Local` over a grown `R`
  (`graph_read`) is red on one row only, the presentation row
  `injective::presentation_rows::a_wall_crossing_the_curve_inside_the_region_grown_toward_it_is_never_presented`;
  no pair or body row reaches it.
