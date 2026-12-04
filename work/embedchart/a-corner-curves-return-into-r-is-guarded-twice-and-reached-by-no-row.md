---
id: a-corner-curves-return-into-r-is-guarded-twice-and-reached-by-no-row
kind: issue
title: A corner's other edge coming back into R after leaving it is refused by walk_from_vertex's gone and, for a curve beside a curve, by leaves_curve's column advance; no row reaches the return, and dropping both leaves every row green
status: open
opened: 2026-12-03
---


## Finding

Found by EMBEDCHART's node-corner fix pass (PR 8052), running the
reviewers' surviving mutants after `leaves_line` and `leaves_curve`
were given one piece walk (`walk_from_vertex`, `crates/topo/src/injective.rs`).

Three guards keep a corner's other edge, read leaving the vertex,
from being read where it comes back into `R` after leaving it:

- `walk_from_vertex`'s `gone` (both readers): a piece meeting `R`
  after one that missed it refuses;
- `leaves_curve`'s column advance (a curve beside a curve): one strict
  sign over the run, so having left the columns, which are `R`'s
  extent on that axis, the edge does not come back into them;
- the height's own rate, which keeps the edge on the face's side only
  while it is in the columns.

Mutants, on the 331 corner rows of `topo`'s presentation suite and
`corners_of_two_conics_are_read_as_their_loops_at_random` at seeds
`0x181edd7b2c5eee4f`, `0x1028a234c56bf30d`, `0x9e3779b97f4a7c15`:
`gone` dropped, green; the advance dropped (or not read at all),
green; **both dropped, green**. So no row reaches a return.

Why none does: a conic other edge that leaves `R` and comes back
into it moving onto the face's side, without passing the vertex again
(its loop is simple), ends inside `R` (a vertex the corner's reach
refuses, `only`) or crosses another edge. That is an argument over
conics. A chart curve that is no conic's image (a projected or spline
row, a helix on a cylinder within one copy) is not covered by it, and
there the guards are what stands.

To close: a fixture whose other edge leaves `R` through a column end,
turns, and re-enters `R` below the curve continued moving up, ending
outside `R` (a projected row, or a spline image), red with `gone` and
the advance both dropped; or an argument that covers every row kind.
