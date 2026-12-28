---
id: a-documents-measures-read-no-diameter
kind: issue
title: A document measures no diameter, so a hole's or a shank's width cannot be asserted
status: closed
opened: 2026-12-27
priority: P1
cost: E
closed: 2026-12-27
pr: 11900
branch: newverbs/diameter-measure
---

`MeasurePrimitive` (`crates/editor-core/src/measure.rs`) held `distance`,
`angle`, `gap` and `solids`, none of which reads one round face alone. So an
assertion could not say that a hole is as wide as something needs it to be.

`a-thread-is-written-by-its-standard-size` needs it, since it asserts that the
shank or the hole suits the thread.

## Closed

`diameter(of)` is a length: twice the radius of a cylinder's or a sphere's
face, or of a circular edge, whole or a part of its turn. Anything else refuses
by what it is (`eval/measure.rs`, `diameter`). Python has it as
`MeasurePrimitive.diameter`.
