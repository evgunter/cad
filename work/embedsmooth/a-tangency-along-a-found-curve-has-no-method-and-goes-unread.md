---
id: a-tangency-along-a-found-curve-has-no-method-and-goes-unread
kind: issue
title: A smooth join along a curve that was found numerically has no method, so the edge goes unread
status: open
opened: 2026-12-23
priority: P3
cost: H
design: true
---

C7 (`crates/geom-brep/README.md`) proves a tangency by a bound, over the whole edge, on the angle at which the two faces leave it. The methods for that bound cover an edge whose curve is known in advance: a line or a conic between analytic faces, and a row of spline charts. Along a curve that was found numerically, `contact_over` has none, so the edge goes unread.

**No body is known to need it.** The demo census on PR 9374 found no smooth join beside a spline face off a shared row.

**The question to settle first.** Where two faces nearly touch, a found curve can lie within ε of both and far from where they meet. With ε = 1 nm, `z = 0` and `z = (y² − a²)/2`, `a` = 40 µm, cross at `y = ±a`, and a curve at `y = 0` lies within 0.8 ε of both with no angle between them there. Two designers weighed what the class of such an edge says:
- it is about the faces trimmed at the edge as stored, which do join smoothly within ε, so "tangent" is right; or
- it is about the curve that the edge stands for ([edges]: the stored curve is a cache), which is one of the two crossings, so "tangent" is wrong.
