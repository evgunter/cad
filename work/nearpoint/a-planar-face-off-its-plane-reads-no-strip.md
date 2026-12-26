---
id: a-planar-face-off-its-plane-reads-no-strip
kind: issue
title: A planar face whose loop stands off its plane reads no strip, so its flux moves with its anchor and with a vertex added on an edge
status: closed
opened: 2026-12-24
priority: P2
cost: M
closed: 2026-12-26
---


## What

`planar_face` reads `a·A⃗ − d(a)·(A⃗·N)`: the patch's shape, with its position taken from the stored loop and no strip. Two measurements from the fork's designer, on main:
- A unit square whose loop tilts off its record by `z = δ·x` (δ = 1e-6) reads flux −0.5·δ. With one vertex added mid-edge on its carrier, it reads −0.6·δ. The strip reading is −1.5·δ both times.
- A unit box whose top rim is stored δ high bounds exactly 1 by its stored surfaces. The plane's reading gives 1 + 2δ/3.

The cure: add `∮ h·(x − a)·(n × dx)`, exact for a plane, and a polynomial for line edges. The area is `|A⃗·N|`.


## Ruling

Ev answered `[ev]` PR 10638 (2026-12-24) and approved `[geom-brep.face-anchored.strip]`: "this works! it seems like a clean solution, but if it ends up harder to compute than more ad-hoc definitions then it might not be worth the uniformity". A face is its surface out to the feet of its stored boundary (the surface's nearest points to it), joined to the boundary by a strip of segments from each foot. Its flux and vector area are that surface's, and its area is that of the part inside the feet. Every kind and every scalar reads this one real, and an enclosure holds it.

**Cost is part of the ruling.** Measure what the strip costs against today's reading. If it is clearly harder to compute, bring that back before landing it, since Ev weighed uniformity against cost.

## Done when

This kind reads the strip, at `f64` and `Interval`. Two properties are pinned: sliding a boundary point along the normal moves only the strip term, and inserting a vertex on an edge moves nothing. The face is held against an independent reference with its boundary off the surface by up to the band, and the *Not yet* beside `.strip` drops this row.
