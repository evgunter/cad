---
id: present-a-flat-spline-rectangle-re-enters-its-own-jet
kind: issue
title: A presentation whose own rectangle is flat on a spline chart re-enters its own jet's OnceCell: jet_on's flat-spline arm reads jet(), whose init is jet_on
status: open
opened: 2026-12-02
priority: P3
cost: E
---

## Finding

Found by the review of PR 8024 (its S6). Checked by the PR 8024 fix
pass; not reproduced.

`Presented::jet_on` (`crates/topo/src/injective.rs`) has this arm: under
`Map::Chart`, a rectangle with no extent on one axis on a
`Surface::Nurbs` returns `self.jet()`, the whole rectangle's. `jet()` is
`self.cache.jet.get_or_init(|| self.jet_on(self.x, self.y))`. So if a
presentation's *own* rectangle is flat on a spline chart, `jet()`
re-enters its own `OnceCell` initialiser, which panics.

What the fix-pass check found (a few minutes, no reproduction built):
- **Flat own rectangles do occur.** `present_chart` presents a cell that
  reaches a line from outside as a rectangle with no width across it.
  The row `a_line_corner_cell_reaching_the_line_from_outside_is_read_on_the_line`
  pins `p.y == (1.0, 1.0)` on a torus, and its separator is signed on
  that presentation, which reads `p.jet()`.
- **Spline faces are presented by `present_chart`** (the `sheet()`
  fixture is a NURBS patch).
- So the panic is reachable in principle, by a spline face whose cell
  touches one of its iso-line edges from outside. Nothing found refuses
  that case before `jet()` is read.
- The corner readers do not reach it: no corner reading admits a spline
  chart.

## What is needed

A row that presents a spline face in a cell reaching its iso line from
outside and reads its jet. Then make the flat-spline arm read the
spline's jet over the rectangle a side lies in by some means other than
the presentation's own cache: for example, the rectangle widened to the
cell, or `rect_jet` on a widened copy. Or show that the case is refused
upstream and say where.
