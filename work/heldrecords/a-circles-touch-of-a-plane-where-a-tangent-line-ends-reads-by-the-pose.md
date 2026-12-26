---
id: a-circles-touch-of-a-plane-where-a-tangent-line-ends-reads-by-the-pose
kind: issue
title: Whether a circle's touch of a plane reads, where the line that its wall touches the plane along ends, hangs on the pose
status: open
opened: 2026-12-26
priority: P3
cost: M
---


## Finding

A rod of radius 0.5 about y, and a block whose flat side lies on its wall along
one ruling. The rod's rim is blended at 0.2, so the ruling ends at the trimline,
a full circle that touches the block's side there at one point. The census's
confirm of a record of that circle and that side
(`RecordConfirm::meets`, `crates/topo/src/census.rs`) answers by the pose:

| the block's side at | fillet | chamfer |
|---|---|---|
| `x = -0.5` | no touch | no touch |
| `z = 0.5` | a touch | no touch |
| `z = -0.5` | a touch | no touch |

It is one configuration, turned, and in each the circle meets the plane at one
point exactly. The answer is definite each time, and not undecided.

Nothing is lost there: the record of the two faces holds the line and its ends.
But a carry whose record has that circle for its one image would refuse `Stale`
in four of the six, and the same operation has a record more in the other two.

The row that shows it:
`a_touch_along_a_rod_ends_where_its_rim_is_blended`
(`crates/sweep/tests/blend_carries_records.rs`), which leaves the trimline's
touch out of its count.

## Done when

- The six poses read alike, and the row counts the trimline's touch.
