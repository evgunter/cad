---
id: a-brick-flush-with-a-lofts-widest-station-refuses-in-every-operation
kind: issue
title: A brick whose face is at a loft's widest station refuses in every operation, but on two straight-sided lofts
status: open
opened: 2026-12-28
priority: P1
cost: H
---

A brick outside the loft with one face in the plane at the loft's widest
station, which the loft only touches: x from 1.4 to 3, z from 0.37 to 1.83, and
y from -3 to 3 (wide) or -0.53 to 0.61 (narrow). Lofts of squares or circles,
stations one apart, the plane through the round ones' seam. At eps 1e-9:

| Loft | Less | Met | United |
| --- | --- | --- | --- |
| round, degree 1, 1 1.4 1 | the loft | nothing | builds |
| square, degree 1, 1 1.4 1 | the loft | nothing | refuses, `EdgeInFace`: `NoNormal` wide, `SplineFace` narrow |
| square and round, degree 1, 1 1.4 1.4 1 | refuses | refuses | refuses, all `SplineCrossingUnsettled { Floor }` |
| square and round, degree 2, 1 1.4 1 | refuses | refuses | refuses, `Escalated { Crossing(OnEdge) }`, and `SplineCrossingUnsettled { Floor }` for the narrow brick on the square loft |

The split answers all of these planes: the loft is nowhere past one, so it is
all on one side (`census/stands_on/one_side.rs`). For the first two columns the
same is true of the pair: the loft is on one side of the face's plane and the
brick on the other, so nothing is shared but a touch, and what is left of the
loft is the loft. Whether the Boolean may answer from that before it reads the
touch is not decided. The union has to glue what touches, so it needs the touch
read: `splice/an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses`
for the smooth lofts, `sectarms/a-plane-that-holds-a-spline-edge-is-not-read-as-holding-it`
for the edge in the plane; and a reading of a wall that touches the plane along
a line, or lies in it, for the third line of the table.
