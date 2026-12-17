---
id: a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body
kind: issue
title: A line tangent to a rim circle at a tied point reads Crosses on a valid body: the faces part to second order, and the shared-vertex departure reads first order
status: open
opened: 2026-12-17
priority: P1
---

## Finding

A line edge tangent to a drum's rim circle at a point inside both, one solid, the meeting tied as tier 3′ keeps a decided record's, reads `Crosses` at the injectivity question: a coincidence beside the shared vertex, not `Embedded`. The body is valid. The drum and the wedge meet at that point alone.

**The pose** (`embedgate/circle-cut`, `record_ties::tangent_wedge`):
- the unit drum, `z ∈ [0, 1]`;
- a wedge whose edge runs `(t, −1, 1)`, tangent to the top rim at `(0, −1, 1)`, its material on `y ≤ −1`, `z ≥ 1`.

The question cuts both rims at the point, under one name (the circle cut). Asked of the question, it answers:

`Crosses(Coincidence { faces: (3v1, 5v1), stations: [(−3.05e−5, −1.0), (−0.25, −3.05e−5)], distance: 0.0 })`

There `3v1` is the drum's top and `5v1` the wedge's face `y = −1`, two faces that share only that point.

**Why.** The two faces part only to second order. Near the point the top's rim is `y = −1 + x²/2`, so its distance to the plane `y = −1` grows as `x²/2`, and within `√(2ε)` of the shared vertex the coincidence finder finds two points within ε. The departure that would excuse them at the shared vertex reads first order (`injective::departure`), and the two tangent cones meet along the line, so it does not part them. A false `Crosses` on a valid body: it fails closed (never `Embedded`), but it names a crossing that is not there.

**Bodies it holds.** The two `face_face_touch` bodies' line–arc touch at (0, 2, 0.6) has this shape. Past their other blockers (`FaceFace`, the edge–face point, and tier 3′'s link where the bridge's floor holds both edges: `work/embedgate/tier-three-primes-link-cannot-read-a-line-and-an-arc-meeting-inside-one-planar-face.md`) they would read this.

## Next

Spec a second-order reading at a shared vertex where the two faces' tangent cones meet along a line: the faces' curvature across it, the cusp reading's analogue at a point. Then pin the tangent drum `Embedded`.
