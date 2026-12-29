---
id: a-pocket-flush-with-a-lofts-rim-from-inside-refuses
kind: issue
title: A pocket or through-hole whose wall is flush with a loft's end rim from inside refuses the union and the loft less the tool
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the review of PR 11583. Square lofts; the union in both orders and the
loft less the tool refuse `EdgeInFace { CarrierUnread }` at eps 1e-9, and at
1e-6 and 1.37e-12 where run. The other three operations build.

| Loft, half-widths at z | Tool |
| --- | --- |
| 1, 1.4, 1 at 0, 1, 2, degree 2 | x 0..1, y ±0.5, z 1.5..3 |
| the same | the same down to z = 0.5 |
| 1, 1.5 at 0, 2, degree 1 | x 0..1, y ±0.5, z -1..0.5 |

The tool's side x = 1 holds part of the rim. It builds where the tool stops at
the cap, where the pocket reaches a corner, and as a slot from x = -1 to 1.

Read, not traced: the edge is a straight piece of the rim that carries a spline
and lies in the cap's plane, and nothing reads a spline lying in a plane
(`carrier_on_surface`, `crates/topo/src/boolean/slit.rs`). The branch
`sectarms/image-crosses-the-seam-3` at `69ea619ec14` refuses the same way at
eps 1e-9.
