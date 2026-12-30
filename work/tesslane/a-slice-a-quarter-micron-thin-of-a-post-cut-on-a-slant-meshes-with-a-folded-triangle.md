---
id: a-slice-a-quarter-micron-thin-of-a-post-cut-on-a-slant-meshes-with-a-folded-triangle
kind: issue
title: A slice a quarter micron thin of a post cut on a slant refuses to mesh with a folded triangle, though its body is sound
status: open
opened: 2026-12-29
priority: P2
cost: M
---


At ε 1e-9 two bodies finish with their right volumes and refuse to mesh, `FoldedTriangle`:

- `B ∖ A`, where A is three quarters of a round bar of radius 1.5, closed by a
  chord and kept under the plane `z = −0.3y + 1.2e-7`, and B a post of radius 0.5, `z` from −2.4e-7 to 0, inside A and
  touching its round wall along `x = y = 0`. `A ∪ B` folds too.
- `A ∩ B`, where A is a box with a wall in `x = 0`, kept under `z = −y − 2.4e-7`, and B a
  post of radius 0.5, `z` from 0 to 2.4e-7, that touches the wall from inside.

With B moved 20 ε off the wall, each op of both poses meshes, and so does it at ε 1.37e-12
with the heights scaled with `√ε`, but for the second pose's `A ∪ B` and `A ∖ B` once B
is off the wall, which refuse `UnresolvedWinding`. The poses are #195 and #109 of the
random touching posts of `sectarms/nurbs-cone-arm-4`; the triangle was not looked at.
