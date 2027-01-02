---
id: a-cut-frame-states-nothing-of-its-faces
kind: issue
title: a cut frame states nothing of the faces it is cut from, so a block put in a corner by one is a finding at two of its three faces
status: open
opened: 2026-12-25
priority: P2
---

`pose_at` (`crates/editor-core/src/coincide/stated.rs`) reads a pose's role
as what the definition read it off: a flag's plane is its face's, and a
pivot's axis and point are its rim's. Of a cut it does so for the plane of a
flag alone. A cut pivot and a cut frame are themselves through every role, so
a mate of two states that the two poses are one, and nothing of a face.

**What a person sees.**

- A block put in a corner by three pairs of faces, as one mate of two cut
  frames, is a finding at the second and the third. The first, which the
  frame holds whole, is proven by its carriers on a base that stands square
  (`flag_and_pivot_structural::a_block_in_a_corner_by_a_cut_frame_is_a_finding_at_two_faces`).
  On a base turned by two typed spins the check at rest left all three.
  They are loud, and true at every number.
- A bolt mated by its underside cut by its axis is proven, by its carriers,
  where the numbers under the seat and the fit are one, as by its rims. Where
  the underside is drawn between two typed heights, the fit is a finding too,
  which by the rims it is not
  (`flag_and_pivot_structural::a_bolt_mated_by_a_cut_pivot_is_proven_only_where_its_numbers_are_one`).

Nothing was seen wrongly proven.

**Part of it looks like a few lines.** What a cut holds whole is a role of
what it makes: the axis of an axis cut by a plane is that axis, and the `xy`
plane and the `x` line of a frame cut from a flag are the flag's. `pose_at`'s
arm for a cut already carries a flag's plane down so, with its flip. That the
frame's origin lies in the third plane is a statement of incidence and not of
one pose, so the third pair needs the shape that `Written` gives a flag's and
a pivot's cells.

**Done when** the block's three pairs carry no finding, and a number typed
twice still leaves one.

## 2026-12-29: a bolt turned to a ledge too

A pivot taken with a direction is a frame, and an axis taken with one a flag
(`[variables.poses]`). So a bolt mated by its rims, whose contact the pivot
states, is mated by a frame once a flat is picked to end its turn, and that
frame states nothing of the rims. The pivot is a role of the frame here as a
flag's plane is above: its `z` is the pivot's axis and its origin the pivot's
point. `pose_at` reads the line of a flag so made as the axis's own.
