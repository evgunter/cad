---
id: curved-props-and-tangent-take-bare-vec3-axes-their-callers-strip-from-units
kind: issue
title: props/curved.rs and tangent.rs take bare Vec3 axes their callers strip from unit witnesses
status: open
opened: 2026-12-10
priority: P3
cost: E
refs: [tangent-perp-takes-an-unchecked-unit-direction, 8856]
---

Found reviewing PR 8856 (`tangent-perp-takes-an-unchecked-unit-direction`), which gave `tangent.rs`'s `perp` a `UnitVec3`. The same shape remains beside it:

- `crates/geom-brep/src/props/curved.rs` still takes about seven axes as bare `Vec3`: `:507`, `:512`, `:527`, `:594` (`about_axis`), `:1051`, `:1203`, `:1773`. Their callers hold a `UnitVec3` and strip it with `.get()` to pass it (`:1734`, `:2344`, `:3353`, `:3402`), so the unit witness is dropped at the call and each callee's unit assumption is prose again.
- `crates/geom-brep/src/tangent.rs:361`: `circle_span_bounds` takes `u_ref: Vec3<T>`, fed `f.u_ref()` at `:282`, though `Frame::u_ref_unit()` (`crates/geom/src/frame.rs:103`) exists.
- `crates/geom-brep/src/tangent.rs:303` reads `frame.axis()` bare where `frame.axis_unit()` states the unit (`:279` already uses it).

Fix: take `UnitVec3<T>` in each, pass the caller's witness through, and call `.get()` inside only where a raw vector is needed.

Also, one wrapper under two names: `Seat::turn` (`crates/topo/src/seat.rs:83`) and `Framed::dir_in_space` (`crates/editor-core/src/eval/framed.rs:377`) each map a `UnitVec3` through an optional `RigidMotion::turn`, the identity where there is none. One name, or one delegating to the other, would do.
