---
id: a-point-touch-on-a-balls-seam-meridian-refuses
kind: issue
title: A point touch on a ball's seam meridian away from its poles refuses CurvedBooleanUnsupported { Sphere }, and a pole ball under a generic ball refuses CurvedPierceUnsupported
status: open
opened: 2026-11-30
priority: P2
cost: M
refs: [a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported, two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer]
---

Found by the review of PR 7905 (branch `tang/ball-on-brick-pole`) and filed by its implementer from the reviewer's measurement; not re-measured by the filer.

## Measured (the reviewer's)

- A ball resting on a plane face with the touch on its seam meridian, away from both poles: every op in both orders refuses `CurvedBooleanUnsupported { Sphere }`, at ε default, 1e-6 and 1e-12.
- A ball whose pole is the touch, under a ball poled generically: every op refuses `CurvedPierceUnsupported`.

## Where each starts (read from the code, not measured)

`boolean/point_touch.rs` glues a touch held by both faces (its near band inside each) or at a VERTEX of the sphere's face. On the seam meridian the point is on an edge of the sphere's face: the door places it neither way and glues nothing, the sweep records the meridian's touch on the plane, and the stage that meets the flat pair unglued refuses it as it did before the door existed (`vtxfac::unglued_flat_sector` is the site the pole pose raised the same refusal at). The second pose is the crossing layer's, an edge ending tangent on the partner: `two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer` holds it, and this pose is evidence for that row.

## What a fix owes

A third place for the door's touch, on an edge of the sphere's face inside the partner's face: the sweep's edge–face record is the touch's, as the vertex's is at a pole, and the readers of the edge's two sides take the sphere outside the partner on the door's decision. Pin the seam pose at its closed forms: ∪ two solids with an edge–face point record, ∖ the operand, ∩ empty.

## 2026-12-26: a touch along a seam is a different arm (TANG)

A donut that touches a plane along a seam parallel builds now, and that arm does not answer this row. There the whole edge is the touch, and the door that glues a circle decided it already. Here the touch is one point of an edge that leaves the plane on both sides, and the point-touch door (`boolean/point_touch.rs`) has no place for it. What this row says a fix owes still stands.

The same third place would serve a torus that touches a plane at a point of its seam meridian (the donut against `x ≥ 2.5`). That pose also needs the point touch of a torus and a plane, which has no closed form in the door or in the census (`secttorus/a-plane-touching-a-torus-off-its-seams-has-no-tangent-carrier`).
