---
id: a-split-by-a-flags-plane-is-not-one-with-its-face
kind: issue
title: A split or a mirror whose plane is read through a flag's plane role is a construction of its own, not the face's the flag was read off
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by `msolve/flag-pivot-structural`, by reading; not run.

`coincide::plane` (`crates/editor-core/src/coincide.rs`) reads the plane of a
split's tool and of a mirror. A plane read off a face is that face's
construction, and any read through a role is the pose itself. A flag's plane
is a role now, and it is the plane of the face the flag was read off, or of
the plane it cuts. So a body split by `flag.plane` has a section face that is
two constructions with that face, where a split by the face read as a plane
has one. A mirror across it is the same.

`stated::pose_at` already reads the role down for a mate's side, flips
counted. `plane` can ask it, and drop the sense, as it does for a flip.

## Read 2026-12-26 (nothing run)

Still so: `coincide::plane` returns the pose itself as soon as
`plane.role.is_some()`. Four places read it, and all take that answer:
`on_its_tool` (a crossing vertex or section edge on its tool), the
section-face and mirror arms of `walk`, and `constructions` for a row's
`NamedCell::Tool`. One change in `plane` reaches all four.

`stated::pose_at` answers both shapes the row names: a `Flag` read through
`PoseRole::Plane` is its face's construction, and a `Cut` read through that
role is the plane it cuts. Two differences to carry over in a swap:
- `pose_at` answers `Flip` with the flip itself, where `plane` recurses
  through it. The mates' side unwinds first (`mate::unwound`), as
  `pose_at`'s own `Cut` arm does, so `plane` would have to as well.
- `pose_at` answers `None` where the selection is not one entity or the
  walk stops, where `plane` falls back to the pose.
