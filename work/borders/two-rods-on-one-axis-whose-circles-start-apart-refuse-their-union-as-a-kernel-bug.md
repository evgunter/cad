---
id: two-rods-on-one-axis-whose-circles-start-apart-refuse-their-union-as-a-kernel-bug
kind: issue
title: two rods of one radius on one axis that overlap in height refuse their union as a kernel bug where their circles start at different angles
status: open
opened: 2026-12-29
priority: P0
cost: M
---

**Measured** by the review of PR 11252, on main at `ee52aedee6c` and, that
morning, at `b2d7edfe558`; PR 11252's head `5bb40e67ef8` refuses it too.

Rod `a`: radius 1, z 0 to 1, its circle starting at 0°. Rod `b`: the same
axis and radius, z 0.7 to 1.6, its circle starting at 60°. `Union [a, b]`
refuses in both orders:

> one member edge meets no face at a union vertex no seam reaches

- So at every pair of different starts tried but two: 0 and 180°, 20 and
  200°, where the starts are half a turn apart and each rod's two seams
  stand on the other's.
- It builds where the rods don't overlap in height, and where the radii are
  1 and 0.8. Cuts and intersects of the same two build.
- With a third member, a box past both rods over their starts (x 0.5 to 1.5,
  y ±0.3, z 0 to 2.5), all six orders build on main.

**By reading**: the refusal is `emit_union.rs`'s, where one member edge ends
at a vertex and every face beside it is one the edge bounds. Here that would
be the end of one rod's seam in the middle of the other's wall, which the
two walls merged into one leave as a vertex of the body. Not traced.

The scenes are `review-probes/walls-11252/gen.py` at `eb5f3fede86`, on the
branch `doors/lists-keep-their-entries-review`.

**Two overlapping cones** on one axis, parts of one cone, refuse in the same
words at every pair of starts, equal ones too, in both orders. End to end
they unite. (Review of PR 11252 at `a64650f959d`, main `bcaaa285ac2`.)

**With a third rod**, most orders of rods that overlap and start apart refuse
as a kernel bug too, and some build.

**Done when** the two rods unite in both orders at any starts, with one
table, and so do the two cones, and a third member taken last or first changes nothing in it.
