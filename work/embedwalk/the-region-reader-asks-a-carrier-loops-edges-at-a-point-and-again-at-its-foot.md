---
id: the-region-reader-asks-a-carrier-loops-edges-at-a-point-and-again-at-its-foot
kind: issue
title: Placing a point in a curved face asks its loop's edges twice, at the point and at the point's foot on the surface
status: open
opened: 2026-12-28
priority: P3
cost: M
---


## Finding

Where a cell's point is placed in a curved face, its loop's edges are asked for
the point's distance twice. The region's door asks the carrier loop where the
point stands (`place_off`, which names the edge that holds it). Then the region
asks the same edges at the point's foot on the surface (`contains_beside`,
`on_boundary`).

They are two points, and their decisions are recorded under names of their own
(`ContainRead`, and the region's), so it is not one reading made twice, and
neither can be dropped as it stands. A caller that handed the region the first
answer would have to say what a point off the surface by up to the band tells of
its foot. Read in the code; the two values were not compared, and what it costs
was not measured apart from the rest of the placing, which is a third of the time
of the ball and turned donut's question.
