---
id: a-mass-property-cannot-be-measured-in-a-document
kind: issue
title: A document cannot measure a mass property: Measure has no volume, area or centroid
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

Disclosed at `docs/ERROR-DESIGN.md:80`. `MeasurePrimitive`
(`crates/editor-core/src/measure.rs:41`) has `distance`, `angle`, `gap`
and `solids`. The kernel computes a body's mass properties, but a
document cannot name one, state a requirement on it, or take it through
a stackup.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A volume, an area and a centroid are primitives, evaluated at every
scalar as the others are. An amount is the sum over the body's
solids (`[topology.amounts]`).
