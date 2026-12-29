---
id: a-planes-line-corner-and-the-quadrants-have-no-row-for-a-next-edge-stored-outside-the-reach
kind: issue
title: A plane's line corner and the quadrants have no row of their own for a next edge stored just outside the reach they walk
status: open
opened: 2026-12-29
priority: P3
cost: M
---

`grows_off_line` (`crates/topo/src/injective.rs`) walks a corner's other edge
over its reach widened to that edge's own start, since PR 12100. Three readers go
through it:

- **a coordinate line's corner** (`present_line_corner`) has a fast row,
  `next_edge_off_the_vertex_rows::a_lines_corner_is_read_from_its_next_edges_start`,
  red without the widening;
- **a plane's line corner** (`present_plane_corner`) has none. The poses tried, a
  line and an arc at an obtuse angle in a cell from the vertex on, are read without
  the widening too, as the reach in the line's own frame holds the arc's start;
- **the quadrants** (`quadrant`) have none. At the leans of today (`LEANS`, 1/16
  and 1/4) the reach holds a leg stored 0.9 ε off, in cells from 0.05 to 4 ε. The
  leaner quadrants of PR 12061 are where it does not: a lean of 2.5e-5 and a cell
  of 1e-5 m leave a leg stored 0.6 ε off outside, by that lane's own search.

A plane's line corner was also misread the other way, before the walk's rule: the
turned-corner lane's probe certifies two line corners that cross 4,055 ε deep on
main (`scratch/embedgate/gap-probe-on-main`, `gap_pairs`, seed 21, #692 at 1e-9).
That pair is refused now and is no row in the tree.

## What to add

- #692 as a must-refuse pair in `cut_corner_rows::on_an_edge`: a straight next edge
  at 270° and a cubic one at 234°, in cells that hold the line's side.
- With PR 12061, a quadrant's leg stored 0.6 ε outside, at the lean above, which is
  read, and is not without the widening.
