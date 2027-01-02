---
id: laying-the-division-is-most-of-meshing-two-crossing-bars
kind: issue
title: Laying the division is most of what meshing two crossing bars costs, 7 to 22 ms at every call
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## The finding

On a round bar cut by another, `chords::compute_chords` (the division laid
into the chains, `crate::division::lay`, and the chords minted from them)
is most of the meshing call, and a second call pays it again. Release,
4 vCPU, δ a thousandth and a three-thousandth of the bodies' length:

| body | call | `compute_chords` | `chords::chains` | faces |
|---|---|---|---|---|
| radius 1 drilled square by 0.4 | 8.6 / 10.4 ms | 6.6 / 8.2 | 1.1 / 1.0 | 0.7 / 1.0 |
| radius 1 cut by 0.98 | 18.3 / 25.3 ms | 15.3 / 21.7 | 1.5 / 1.5 | 1.2 / 1.7 |

The mesh is 256 to 892 triangles. It is 2 to 6 ms on a ball, cone or ring
with a spline section. Which part of `compute_chords` it is was not
measured; the bodies that pay it have spline section edges, and two equal
bars, whose edges are ellipses, take 0.5 ms.

It is under what a person notices on one body. It is met once a body, so a
document of many such parts pays it many times.
