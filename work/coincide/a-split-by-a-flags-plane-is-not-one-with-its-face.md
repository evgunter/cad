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
