---
id: a-half-typed-value-hides-the-part-and-moves-the-pane
kind: issue
title: a half-typed circle that crosses the outline fails the profile, the part vanishes, and a status block pushes Remove loop under the next click
status: review
opened: 2026-12-11
priority: P1
cost: M
pr: 9033
branch: ux/editing
---

## Finding

Driven (exploratory drive 1, main 17cbe570a6, 1400 × 900): plate profile,
`Add circle loop`, click the circle's x field, type `30 mm`, Enter, then
click the y field.

- The default r = 12.5 mm circle moved to x = 30 crosses the outline, so
  the profile fails, the extrude "has no picture" and the plate vanishes,
  rather than being drawn as it last was.
- A ~48 px status block is inserted above the loop rows, so the click
  aimed at y lands on loop 1's `Remove loop` and deletes the hole. Nothing
  says the click went elsewhere.
- The author must edit fields in a "valid at every step" order (radius
  first).
- Keyboard focus sits visibly on `Remove loop` after selecting a profile.

This is the-viewport-moves-under-the-pointer's twin in Properties, with a
destructive button in the landing spot. Wanted: the status does not
reflow the rows above the pointer (reserve its place, or put it below),
and a failed node keeps its last good picture, marked as stale.
Sites: status rows in `crates/viewer/src/pane/properties.rs`; per-field
commit of profile edits.
