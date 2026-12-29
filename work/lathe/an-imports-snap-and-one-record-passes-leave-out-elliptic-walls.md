---
id: an-imports-snap-and-one-record-passes-leave-out-elliptic-walls
kind: issue
title: Import's snap, one-record, band and sense passes leave out an elliptic wall
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Four passes of `crates/step-import` read round walls and leave an elliptic
one as the file states it. None of them answers wrongly: what they would have
repaired is refused later, by another door and with that door's words.

- `one_record.rs` (`joinable`): two records of one elliptic wall stay two
  surfaces.
- `snap.rs` (`candidates`): a plane a hair off square or off tangent to an
  elliptic wall is not moved onto the relation.
- `normalize.rs` (`band_seam`): a whole elliptic tube stated as its two
  rims, with no seam, is refused, since the seam is minted between circles
  coaxial with the surface alone. A round tube whose rims are stated as
  ellipses, or lean, refuses the same way.
- `normalize.rs` (`wall_inversion`): a wall stated inside out is left to the
  finish, which refuses it
  (`an_elliptic_cylinder_crosses_the_wire::a_wall_stated_inside_out_is_refused`).

## Done when

Each of the four reads an elliptic wall where it reads a round one, with a row
that a round twin controls.
