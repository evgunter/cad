---
id: a-join-does-not-read-a-spline-wall-that-closes-on-itself
kind: issue
title: No join reads a section that runs round a spline wall closed in u or crosses its seam, so a loft of circles drawn as one arc is laid in two faces and not one
status: open
opened: 2026-12-26
priority: P1
cost: H
---

Found by the review of PR 10996, which made a lofted arc one wall.

`crates/sweep/README.md`, "Where a loft's walls are cut", says that a lofted
circle is as many walls as its author drew arcs. A circle drawn as one arc then
gives one wall whose chart closes on itself, its strut a seam of the face with
itself. The body is right and it finishes, but a Boolean on it refuses where
main, which cut that wall in four, builds. So the loft cuts such a wall in two
(`skin::halved`), which is what this row takes out again.

## What refuses on one closed wall

ε 1e-9, v-degree 1, each circle one arc from the same start unless said. The
volumes are main's (`bd8aaf0daa`).

| | Body | On one closed wall |
|---|---|---|
| L1 | Two lofts stacked on one rim, radii 0.8 to 1 over z −1..0 and 1 to 0.7 over 0..1 | `SplineCrossingUnsettled { why: Floor }`: the strut ends on the other wall's seam, which is two places of that chart, and `curve_face::spline_face::isolate` takes one foot for each end |
| L2 | A loft 1 to 0.8 with a hole of 0.35, on a two-arc foot 0.7 to 1 started at 0.4 | `SectionInvariant "a carried chord would cross its component's seat"` |
| L3 | A loft with a ball whose parallel is its rim | out of `section_search_cells` after 43 s |
| L4 | 1 to 0.7 over 0..1, cut by the box ±3, ±3, 0.41..9: 1.1361181 and 1.1572445 | `SectionInvariant`, as L2 |
| L5 | The same, notched over its strut by 0.4..3, −0.3..0.25, 0.3..0.6: 2.2191451 and 0.0742176 | `RingIslandUnread { kind: Nurbs }` |

No door on main lays a spline wall that closes on itself: a loft and a path
sweep cut a one-arc circle in four, and a revolve's and an extrude's round
walls are analytic. An imported one is not asked.

## What it takes

The join has to read, on a spline wall closed in `u`: a section that is a ring
round it, a chord that crosses its seam, a point on the seam as one point with
two places, and an island on it. The round walls' join reads all four on a
chart that is periodic (`topo::boolean`, `geom_brep::chart_cover` for the
places of one point), so what they do comes first. The question is asked of
the chart, closed or not by its own record, and never of the word "loft".

The bodies above are the acceptance, with the sweep of closed outlines in
PR 10996's report. When they build on one wall, `skin::halved` goes, and with
it the second strut and wall of a one-arc circle. The loft that swept such a
loop whole is in the history (`SlabEnds` and `full_turn` in `loft::assemble`,
at `e843f992c`).

**Names that go then:** the second piece of the segment's wall and its rims,
and the joint between the two. The first piece keeps its name.
