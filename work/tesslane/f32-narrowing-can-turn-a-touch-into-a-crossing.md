---
id: f32-narrowing-can-turn-a-touch-into-a-crossing
kind: issue
title: f32 narrowing can turn two triangles' exact touch into a crossing, which the boundary read refuses with a tail ('a finer δ may separate the faces') that is not true of it
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the second review of PR 9299 and pinned on its fix pass (`crates/mesh/tests/a_solid_mesh_bounds_a_region.rs`, `f32_narrowing_turns_a_touch_at_a_point_into_a_crossing`).

## What

Two tetrahedra on integer corners: one with a face on `x + y + z = 3`, the other with a corner at `(1, 1, 1)` touching that face from outside. At scale 1 the read passes them (a touch at a point). At scale 0.1 each coordinate rounds to f32 apart: the corner sums `3 · f32(0.1) = 0.30000000447` against the face's `f32(0.3) = 0.30000001192`, so it lies inside the first tetrahedron, and the read refuses: points beside it wind 2.

`crates/mesh/README.md` `[mesh.boundary]` says narrowing "can bring two triangles to touch along a line or at a point … and neither is a failure"; it does not say a touch can become a crossing. And the refusal's tail, "a finer δ may separate the faces", is not true of it: the touch is in the body, not in δ, and no δ separates it.

## What closing it takes

A decision, which is Ev's (the clause): whether a solid that touches itself is meshed at all (`[open.self-contact]`), and if so whether the read names a crossing that narrowing made as such (it can tell: the f64 mesh does not cross there) rather than with the finer-δ tail.
