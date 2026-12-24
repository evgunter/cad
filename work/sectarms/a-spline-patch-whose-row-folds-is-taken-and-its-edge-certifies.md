---
id: a-spline-patch-whose-row-folds-is-taken-and-its-edge-certifies
kind: issue
title: A spline patch whose row folds back on itself is taken, and the edge along the fold certifies
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`NurbsSurface::new` takes a patch one of whose rows folds: a bilinear net
raised in degree, whose side runs from 0 to 0.8 and back to 0.3 along one
line. An edge described as that side's row certifies, since the carrier is
the row. The surface is no immersion where the row turns.

It is the surface's question and not the edge's. Nothing here says
whether a body can hold such a wall.

**What is owed, in this order:**

1. Drive a body with such a wall to `topo::finish`: does tier 3 refuse it?
   If it finishes, this is P0.
2. Decide where a patch that folds is refused: where it is made, or where
   it is a face.
