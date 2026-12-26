---
id: two-lofts-a-few-millimetres-apart-do-not-unite-and-the-gap-turns-on-how-they-stand
kind: issue
title: Two lofts a few millimetres apart refuse to unite: an edge's search along the other's wall runs out of boxes, sooner or later by how the pair stands
status: open
opened: 2026-12-26
priority: P0
cost: M
refs: [a-spline-pair-turned-off-the-axes-runs-out-of-search-cells]
---

Two lofted bodies that stand clear of one another by a few millimetres refuse
their union with `SplineCrossingUnsettled { why: Spent }`. A side edge of one
runs beside a spline wall of the other, and the search for where they meet
(`geom_brep::curve_face::spline_face::isolate_on`) runs out of boxes. The
refusal is typed and nothing wrong is built. It is P0 on two counts: parts
placed with a small clearance are everyday, and how small a clearance builds
turns on how the pair stands in space (`[tolerance.residuals]`).

## Measured

At 1e-9, opt 1, on PR 11574. The square barrel of half widths 1, 1.25 and 1,
2 m tall, and the loft beside it of
`crates/sweep/tests/two_loft_walls_on_one_net_read_as_one.rs` moved off along
`x`. Read as drawn, and with both turned 0.7 and 2.0 rad about
`(0.3, −0.5, 0.81)`:

| gap | as drawn | 0.7 rad | 2.0 rad |
|---|---|---|---|
| 30 mm | builds, 1.7 s | builds, 1.6 s | builds, 1.6 s |
| 20 mm | builds, 1.8 s | builds, 2.2 s | builds, 2.2 s |
| 15 mm | builds, 3.4 s | builds, 3.6 s | builds, 3.5 s |
| 10 mm | builds, 5.6 s | builds, 6.0 s | builds, 6.1 s |
| 7 mm | **refuses** | builds, 8.1 s | builds, 7.5 s |
| 5 mm | **refuses** | **refuses** | builds, 12.7 s |
| 3 mm | **refuses** | **refuses** | **refuses** |

At 2 mm main before that PR refuses the same way, as drawn and at 0.7 rad.

## Where to look

*By reading, not traced.* The walk drops a box of the edge and the wall where
`Pair::residual` stands off zero (`curve_face/spline_face.rs`). That is the
edge's box less the wall's (`Pair::gap`) met with a mean-value form, both by
components along the world's axes, and then the length of the three. The
other reading that a pair of walls has now, along the wall's own normal
(`ssi::own_frames`), may cure the placement. It may not cure the cost: the
time grows as the gap shrinks in every placement, and 2 m of edge at 3 mm
refuses in all three.

So the trace has two questions: which edge and wall, and how small a box has
to be before it is dropped, against the gap. A walk that reads the edge's
distance from the wall to second order would need boxes that go as the root
of the gap, and not as the gap.

`a-spline-walk-along-a-trim-close-by-spends-its-budget` (P2) is the same walk
spent on another shape: an edge that lies in the wall, beside a trim.
