---
id: an-interval-pierce-of-a-spline-face-reads-its-arm-over-a-reach-that-is-no-point
kind: issue
title: An Interval pierce of a spline face refuses its lever as Poisoned: the arm is read over a reach that is no point
status: closed
opened: 2026-12-13
priority: P2
closed: 2026-12-23
branch: boxfinish/contact-crossing-splits-the-lanes
pr: 9839
---


Found by SCALAR's `a-dual-pierces-a-spline-face-on-the-value-channel`,
2026-12-13, building `topo`'s
`vtxfac_spline_rows::at_a_dual_a_pierce_of_a_spline_face_answers_as_its_base_build`.

## The finding

On the bump fixture (`vtxfac_spline_rows`' `bump`, the pierce at chart
point `(¼, ½)`), the `f64` build of a prism corner piercing the cube's
spline top classes every edge (`Ok([Out, Out, Out])`), and the
`Interval` build of the same pose refuses:
`PierceLeverUnread { operand: B, face, cause: Poisoned }`.

The lever is the chart's certified arm at the pierce point over the
sectors' farthest reach (`vtxfac.rs` `read_vertex_on_face`, the
`pierced_lever` match; `geom_brep::ScalarLanes::chart_arm`). At
`Interval` that reach is a sector's span, an enclosure, and
`certify.rs` `NurbsLane::certified_chart_arm` maps every argument that is
not one point to NaN, so `offset_meters.rs` `chart_arm` refuses
`Poisoned` before any cell is read. The reach is a bound the arm is read
within, not a datum the arm is a function of: its upper end serves (a
farther reach only lowers the arm). So an `Interval` pierce of a spline
face never reads a lever, wherever it is.

`bound_side.rs` `ChartLever::arm` (the charge lever a bound's side of
another sector's spline face is read at) takes the same door with the
same kind of reach.

## What is owed

Read the arm at an enclosure scalar over the reach's upper end (and the
point's enclosure, if the door can take one), or say why a point is
required; then the `Interval` row above answers as `f64` does. The row
compares `Dual<Interval>` with `Interval`, so it moves with this fix.

## Closed

The arm is read outward from the reach's and the point's brackets
(`ChartArmCells::arm_outward`, BOXFINISH's
`a-spline-walls-crossing-arm-is-read-only-where-the-reach-is-an-exact-number-so-a-lofts-finish-parts-the-lanes`).
The chart is walked to the reach's upper end, as this row proposed, so that a crease any member's
reach takes in refuses; the arm itself is cut at the lower end, since it is the largest radius
within the reach that the curvature bound allows and so only grows with the reach. The `Interval`
row above answers as `f64` does.
