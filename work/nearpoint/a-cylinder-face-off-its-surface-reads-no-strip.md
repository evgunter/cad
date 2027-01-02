---
id: a-cylinder-face-off-its-surface-reads-no-strip
kind: issue
title: A cylinder face whose boundary stands off its cylinder reads no strip, so its near and far forms part by about the stand-off times the area
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

`cylinder_face`'s near and far forms each use `va = A⃗(boundary)`, where the flux about the anchor needs the region's own vector area, and both drop the strip. They part by about `δ·Area`. The fork's designer measured on main a band (R 1, height 1) whose top rim is at radius 1 + δ: it reads 2π − πδ wherever the anchor stands, and the strip reading is 2π − 2πδ.

The feet of a coaxial circle are a coaxial circle, so the strip is a band or an annulus in closed form.

**A body reaches it** (the review of PR 11815, `review/settle-idle-rule/report.md` at `43add07fb5`): two coaxial rods whose radii part by 0.9 ε, joined, at ε 1e-6. The joined rods, `r` 0.1 and 6 m long, read a volume of 0.1884952765 with a pad of 0. The two rods as drawn are 0.1884938628, and one rod of radius `r` throughout 0.1884955592. Cut by a post or a ball, 128 such bodies at 0.5 and 0.9 ε read 1e-7 to 4e-5 m³ outside their bracket, on main's reading as on PR 11815's.

**The quadrature lane takes the strip no more than the closed form does.** `rotational_face` (`crates/topo/src/props/quad_lane.rs`) reads the region that the face's pcurves bound on the wall. Its pad pays for the carriers' stand-off from the wall across the axis alone.


## Ruling

Ev answered `[ev]` PR 10638 (2026-12-24) and approved `[geom-brep.face-anchored.strip]`: "this works! it seems like a clean solution, but if it ends up harder to compute than more ad-hoc definitions then it might not be worth the uniformity". A face is its surface out to the feet of its stored boundary (the surface's nearest points to it), joined to the boundary by a strip of segments from each foot. Its flux and vector area are that surface's, and its area is that of the part inside the feet. Every kind and every scalar reads this one real, and an enclosure holds it.

**Cost is part of the ruling.** Measure what the strip costs against today's reading. If it is clearly harder to compute, bring that back before landing it, since Ev weighed uniformity against cost.

## Done when

This kind reads the strip, at `f64` and `Interval`. Two properties are pinned: sliding a boundary point along the normal moves only the strip term, and inserting a vertex on an edge moves nothing. The face is held against an independent reference with its boundary off the surface by up to the band, and the *Not yet* beside `.strip` drops this row.
