---
id: a-plane-unit-has-no-in-plane-lift-to-a-space-unit
kind: issue
title: A plane unit has no in-plane lift to a space unit: four sites set (x, y, 0) by hand and two measure it again
status: open
opened: 2026-12-06
priority: P3
cost: E
---


Found by PR 8364's review (BOXFINISH unit-vec2, 2026-12-05).
`geom_core::UnitVec2` has no maker that sets a plane unit into its
plane as a `UnitVec3` (`(x, y, 0)` is a unit exactly when `(x, y)` is).
Four sites spell it by hand:

- `geom_core::UnitVec2::new` did (`Vec3::new(v.x, v.y, 0)` into
  `decide_unit_direction`); deleted in the PR's fix pass with the maker;
- `geom_core::RigidMotion::spun_onto` (`along = (c.x, c.y, 0)`, then
  `transform_vec` and the frame's measurement);
- `editor_core::trace::heading_in_body`
  (`UnitVec3::checked(lift_vec(heading.get()))`: the witness dropped to
  a bare vector and measured again);
- `editor_core::mate::reach` (an arc's start radial,
  `Vec3::new(start.get().x, start.get().y, 0)`, handed to
  `RigidMotion::squared_about_stated`, which squares it).

Repair shape: `UnitVec2::in_plane(self) -> UnitVec3<T>`, exact at
every scalar, beside `UnitVec3`'s construction doors; the editor's two
sites then take the witness and measure nothing.
