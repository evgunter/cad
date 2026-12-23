---
id: a-line-corners-other-edge-in-the-cells-part-past-the-line-is-read-by-nothing
kind: issue
title: present_line_corner reads its other edge against R alone, and R leaves out the cell's part past the line, so a stretch of that edge there is checked by nothing
status: closed
opened: 2026-12-03
priority: P2
cost: E
closed: 2026-12-04
pr: 8126
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/short-other-edge` (2026-12-03)
while writing the far-end admission's argument; not constructed as a row.

`present_line_corner` presents `R`, the cell and the vertex clipped to
the line's face side (`across` is the cell's held range cut at the
line). Its argument needs the cell's part past the line, `P`, to hold
no boundary. Walls beside are read over the hull of `R` and the cell
(`corner_beside` over both reaches, `wall_within` over `whole`), so a wall
in `P` is refused. The corner's other edge `O` is not a wall: it is read
by `leaves_line` against `R` alone. Every piece of `O` that meets `R` is
on the run from the vertex, and a piece that comes back into `R` after
leaving it is refused (`gone`). A stretch of `O` that leaves `R` across
its far side on the moving axis, turns past the line outside `R`, and
enters `P` from below is met by neither check. The face may then reach
into `P`, which the presentation leaves out.

It needs the face's extent to reach past the line elsewhere: a cell past
the extent is clipped by the sheet first (`sheets`). The unit rows widen
the extent for this reason (`by_ruling`). If the far end of `O`
lies in `P`, the wall leaving it is in `whole` past the line, and
`wall_within` refuses it. The short-other-edge unit widens the hazard in
one case. `O` enters `P` from outside `R`, and its far end `F` lies out
of the cell but in reach. Before that unit, `F` in reach refused the
cell, by accident. Now `F` is admitted, the wall leaving it lies outside
`whole`, and nothing reads it.

## What a fix needs

Read `O` against the same hull the walls are read against
(`leaves_line` over `whole`, not `R`), or show that `P` is out of the
face's extent wherever a line corner is read. Then pin it with a row
whose other edge enters `P` this way.

## Resolution

Closed by PR 8126 (2026-12-04, EMBEDCORNER orchestrator). Its dual review's
MAJOR-1 demonstrated this hole: reviewer B's probe
`probe_b_other_edge_loops_…`, with the far-end copy for `O′`. The line
corner now walks `O` (from V) and `O′` (from V′), and reads its walls, over
one domain, hull_of(R, cell). The rows
`a_rulings_other_edge_looping_into_the_cells_part_across_the_line_is_not_read`
and `a_rulings_far_edge_looping_into_the_cells_part_across_the_line_is_not_read`
pin it, red under the walk-over-R mutant (ML).

Filed at P2 before that review, this was the class that review found at
MAJOR. A known hole filed below its weight is one a reviewer has to find
again.
