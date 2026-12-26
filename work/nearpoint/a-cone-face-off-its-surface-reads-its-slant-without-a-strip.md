---
id: a-cone-face-off-its-surface-reads-its-slant-without-a-strip
kind: issue
title: A cone face whose boundary stands off its cone reads its slant two ways and no strip, and its enclosure holds both readings
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

`cone_shape.rs` reads a slant by height over `cos α` up to 45°, and by radius over `sin α` past it (`Frame::slant`). Once a stored ellipse stands about 1e-13 off its cone, the two readings are two reals. PR 10179 widened the `Interval` enclosure to hold both, while `f64` reads one of them.

Under the ruling, the slant is read at the foot, plus the strip, and the enclosure holds the one real. A carrying other than the foot is allowed within 45° of the normal if it reads its own strip, so the 45° split can stay. Within the band of the apex the foot is the nearest point, and the strip is second order.


## Ruling

Ev answered `[ev]` PR 10638 (2026-12-24) and approved `[geom-brep.face-anchored.strip]`: "this works! it seems like a clean solution, but if it ends up harder to compute than more ad-hoc definitions then it might not be worth the uniformity". A face is its surface out to the feet of its stored boundary (the surface's nearest points to it), joined to the boundary by a strip of segments from each foot. Its flux and vector area are that surface's, and its area is that of the part inside the feet. Every kind and every scalar reads this one real, and an enclosure holds it.

**Cost is part of the ruling.** Measure what the strip costs against today's reading. If it is clearly harder to compute, bring that back before landing it, since Ev weighed uniformity against cost.

## Done when

This kind reads the strip, at `f64` and `Interval`. Two properties are pinned: sliding a boundary point along the normal moves only the strip term, and inserting a vertex on an edge moves nothing. The face is held against an independent reference with its boundary off the surface by up to the band, and the *Not yet* beside `.strip` drops this row.
