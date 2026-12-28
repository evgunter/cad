---
id: a-trace-marks-unit-tangent-is-a-public-bare-vec2
kind: issue
title: A trace mark's unit tangent is a public bare Vec2
status: open
opened: 2026-12-05
priority: P4
cost: E
---


Found by the sweep of `boxfinish/unit-vec2` (the unit that made a
profile's recorded direction a `geom_core::UnitVec2`; it typed the
pen's heading, `profile::Pen::heading`, and `trace::ray_to`'s heading).
`editor_core::trace::TraceMark::tangent` (`crates/editor-core/src/trace.rs`)
is public, documented "The unit tangent, with the trace", and held as a
`Vec2<f64>`; `trace_marks` fills it with `tangent(...).normalize()`, so
it is a normalization, and a caller could write any vector there.

Repair shape: `tangent: UnitVec2<f64>`, filled by `UnitVec2::normalized`.
