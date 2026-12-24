---
id: a-leaning-body-within-a-sixth-of-a-degree-of-its-sketch-plane-escalates-the-census
kind: issue
title: A body leaned to within about a sixth of a degree of its sketch plane builds and finishes, and the pseudomanifold check answers undecided or unsupported
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by PR 10812's review, which let an arc extrude along any vector.

An oval of four quarter turns, of radii 2 and 0.5 and each tangent to the
next, extruded along a vector a few hundredths of a degree above its sketch
plane, builds and finishes, and `topo::validate_pseudomanifold` does not
answer for it. Measured at ε 1e-9:

- along `(3, 1, z)` the census is clean from 1° to 0.1°, `CensusEscalated` at
  0.05°, and `CensusUnsupported` at 0.03°, 0.02° and 0.01°;
- along `(0.6, 0.8, z)` it is clean to 0.05°, `CensusEscalated` at 0.03°, and
  `CensusUnsupported` below.

The unsupported cause is `ContactLane(NotCertifiable)` on two of the oval's
walls: "two walls tangent along two lines, of which the lane states one". At
ε 1.37e-12 every one of them is clean, as is an obround along the same
vectors at both. A rounded rectangle bored through is met by the same two
answers along `(10, 4, 0.1)`, half a degree up, at ε 1e-6, and the review met
it at 1e-9 from about 0.15°; its export then refuses to import for the same
reason. No wrong body: the refusal is typed, and the volume is its
closed form.

## Done when

The oval along `(3, 1, z)` at 0.03° reads clean at ε 1e-9, or the body
refuses to build where its walls are that close.
