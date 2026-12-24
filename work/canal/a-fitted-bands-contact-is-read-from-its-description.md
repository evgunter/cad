---
id: a-fitted-bands-contact-is-read-from-its-description
kind: issue
title: A fitted band's edges hold its own boundary rows, and whether they touch or cross is read from what the band describes
status: dispatched
opened: 2026-12-24
priority: P0
cost: M
parent: a-fillet-along-two-crossing-cylinders-refuses
blocked_on: [a-blends-band-is-fitted-and-certified]
refs: [an-offset-faces-dihedral-could-be-read-from-its-description]
branch: canal/band-contact
---


C7's paragraph on fitted faces (Ev, PR 10289), built. Each long edge of a
band is an `Intersection` of the band and a support, whose selector is an
index into the band's description. The class is read there while the face
across lies on the support that it names, and nowhere else.

The survey (`canal/survey-probes`, `canal-survey-report.md`): the row beside a cylinder already certifies as a `Chart`
curve, and its pcurves mint on both faces. No form that states a tangency
is implemented beside a spline, and tier 3 leaves such an edge
`Unmarked`. A later blend reads such an edge as `WedgeUnsettled`, where it
should leave a smooth edge alone.

## Done when

On a body with a band beside its supports, tier 3 marks the fillet's edges
as tangent and a chamfer's as creases, and a blend asked of the fillet's own
two edges leaves them as they are. Where the support is replaced, the edge
is read as any other.
