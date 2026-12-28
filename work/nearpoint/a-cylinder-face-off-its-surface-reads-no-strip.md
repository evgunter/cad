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


## Ruling

Ev answered `[ev]` PR 10638 (2026-12-24) and approved `[geom-brep.face-anchored.strip]`: "this works! it seems like a clean solution, but if it ends up harder to compute than more ad-hoc definitions then it might not be worth the uniformity". A face is its surface out to the feet of its stored boundary (the surface's nearest points to it), joined to the boundary by a strip of segments from each foot. Its flux and vector area are that surface's, and its area is that of the part inside the feet. Every kind and every scalar reads this one real, and an enclosure holds it.

**Cost is part of the ruling.** Measure what the strip costs against today's reading. If it is clearly harder to compute, bring that back before landing it, since Ev weighed uniformity against cost.

## Done when

This kind reads the strip, at `f64` and `Interval`. Two properties are pinned: sliding a boundary point along the normal moves only the strip term, and inserting a vertex on an edge moves nothing. The face is held against an independent reference with its boundary off the surface by up to the band, and the *Not yet* beside `.strip` drops this row.
