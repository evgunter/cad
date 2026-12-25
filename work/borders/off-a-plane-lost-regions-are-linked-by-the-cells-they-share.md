---
id: off-a-plane-lost-regions-are-linked-by-the-cells-they-share
kind: issue
title: On a curved carrier, and at a corner held as several vertices, lost regions are linked by the cells the steps left in common, so which walls a piece cites can turn on member order
status: open
opened: 2026-12-24
priority: P1
cost: M
---


## What

On a plane, `Obstacles::plane_walls` (`crates/editor-core/src/names/borders.rs`)
reads the lost regions themselves: two that touch are one obstacle
(`topo::region_meeting`), and a border counts where the two extents along the edge
overlap. On any other carrier, and at an operand corner that the result holds as
several vertices (`Obstacles::split_corner`), `Obstacles::walls` still links two
discards by the edges and vertices that the steps left in common (`seams`,
`touches`, `meets`, `bounds`, `joined_from`) and takes descent's word for a
border.

So both faults that the planes had are still open there, silently:

- a wall along an edge that a join lengthened is credited to a region beside its
  other half;
- two lost regions that meet under a third member share no cell, and are two
  obstacles.

One shape shows a wrong table on a cylinder's wall, on main as well. It was found
by the review of PR 10872. A union of three, boxes written `[x] × [y] × [z]`:

- a cylinder of radius 3.2 about `(3,3)`, `z` in `[0,2]`;
- `a` = `[5,6] × [5,13] × [0,3]`;
- `b` = `[5,9] × [1,2] × [0,3]`.

In 2 of 6 member orders the pieces of the cylinder's wall cite its bottom as well.
The planar shapes that showed each fault are pinned in `emit_union_borders`, and
the same shapes on a cylinder's or a cone's wall are where to look for the rest.

## What stands in the way

- **Curved carriers.** The door reads a curved face's region already, and the
  probe that measured the planes refused 41 classes that main names, all on
  curved walls, because it looked at planes only. No class that is named today
  may refuse, so run the two readings side by side over the naming suites first.
- **Spline carriers.** `topo::region_meeting` refuses them (`SplineCarrier`): the trim is
  read on its chart, which the door does not do.
- **Corners.** A corner's faces lie on several carriers, so its lost regions meet
  across the edges between them, and the corner itself must not count as a
  contact. It needs a design of its own (round 3 of
  `analysis/design-fork/borders-joined-edge`).

`plane_walls` and `walls` are two readers of one rule, and this row is what ends
that: `touches`, `meets`, `whole`, `bounds` and the seam grouping go with the last
reader of them.
