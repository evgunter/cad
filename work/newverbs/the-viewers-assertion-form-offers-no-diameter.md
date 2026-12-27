---
id: the-viewers-assertion-form-offers-no-diameter
kind: issue
title: The viewer's assertion form cannot assert the diameter of a hole or a shank
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`diameter` is one of a document's measures (`crates/editor-core/src/measure.rs`,
`MeasurePrimitive::Diameter`) and an assertion over it is shown like any other.
The form that writes an assertion offers a clearance, a gap, a distance and a
count of solids (`crates/viewer/src/combine.rs`, `AssertionMeasure`), so a
diameter is asserted from Rust or Python and not from the viewer.

What it takes: a choice in that form with one seat, a round face or a circular
edge, as `Solids` has one seat for a body.
