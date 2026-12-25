---
id: a-block-whose-face-holds-part-of-a-lofts-end-rim-refuses
kind: issue
title: A block whose side holds part of a loft's end rim, and ends partway along it, refuses the union, the difference and the common part
status: open
opened: 2026-12-25
priority: P0
cost: M
---

A normal pair on round numbers. The loft has square sections of half-width
1, 1.4, 1 at z = 0, 1, 2, degree 2 (volume 12.949333). The block bites into
the side x > 0 and rises past the loft's top, z in [0.9, 3], x up to 3. The
loft's top rim runs along x = 1. Measured at eps 1e-9 on the head of PR 10752;
not run at the other tolerances, nor on main itself.

| Block | Union, loft less block | Block less loft | Common part |
| --- | --- | --- | --- |
| x from 1, y in [0, 0.9] | `EdgeInFace { SplineFace }` | builds, 3.504120 | `ResultInvalid` |
| x from 1, y in [0, 1] | `EdgeInFace { SplineFace }` | builds, 3.893467 | `ResultInvalid` |
| x from 1, y in [-1, 1] | `EdgeInFace { SplineFace }` | builds, 7.786933 | builds, 0.613067 |
| x from 1, y in [-2, 2], holding the whole rim | builds | builds | builds, 0.815520 |
| x from 1, y in [0, 1], z up to 1.9 | builds | builds | builds, 0.302667 |
| x from 0.9, y in [0, 1] | builds | builds | builds, 0.416533 |

z from 1 and from 1.1 answer as from 0.9. With y in [0, 1] and z from -1, past
both rims, only the common part refuses. Every volume that builds is within
1e-7 of an integral of the loft's width.

`ResultInvalid` is `NotFinished`, two pcurve findings on one half-edge:
`RowInterval`, and `Certify { ResidualExceeded { MapResidual, sample 0 } }`.
The finish check caught it, so nothing wrong was handed out.

**Where it refuses.** `EdgeInFaceGap::SplineFace` comes from the last arm of
`crates/topo/src/boolean/slit.rs` (`conic_or_line_on`): a line that does not
cross the chart at isolated points is unread on a spline face, and a piece of
the rim lies along the wall's edge. `parting/the-parting-reads-no-edge-lying-in-a-torus-or-spline-face`
(closed) left that refusal until a point on a chart could be decided. The rim
is a side row of the wall's chart, so its place there is known in advance and
owes no such reading. Not traced: what mints the half-edge that the common
part's check refuses, and whether the two have one cause.
