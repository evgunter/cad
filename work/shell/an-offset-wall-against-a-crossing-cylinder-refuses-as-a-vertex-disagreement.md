---
id: an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement
kind: issue
title: a pipe tee cannot be shelled: an offset wall against a crossing cylinder has no section its edge can follow
status: closed
opened: 2026-10-31
priority: P0
cost: H
branch: shell/marched-moved-edge
closed: 2026-12-24
pr: 10381
---


Found by SECTARMS's cylinder × cylinder stage 1 (PR 6139), whose
review asked what `replace_face`'s neighbour gate does now that the C5
pose question serves every cylinder pose.

## Measured

`sweep/tests/crossing_equal_rods.rs`,
`offsetting_the_mitred_wall_refuses_typed` (now
`offsetting_the_mitred_wall_alone_parts_its_corner`). `A ∪ B` at spins `(0, 0)`
puts the bisector ellipse between two radius-1 walls on meeting axes.
Moving `A`'s wall out by 0.05 (`topo::replace_faces_offset` over every
face that wears it) asks the pose of a radius-1.05 and a radius-1 wall.

- **Before PR 6139:** `route_pose` routed that pose to the general
  rung, and the gate in `replace_face` (`neighbour_section`'s
  `pose_route`, ~2774) refused `NeighborPoseUnroutable`.
- **Since:** the pose is served (two loops about the thinner wall), so
  the gate passes. The door then refuses `VertexDisagreement`, with a
  gap of 0.116 m at the moved vertex.

The refusal is still typed, but it now names a geometric disagreement
where the cause is an unbuilt neighbour section: no lane re-derives an
edge on a marched cylinder pair. `replace_face` has a second copy of
the gate (~3226).

## What a fix has to decide

Either the offset door gates on what it can build (a closed-form or
marched section it re-derives), not on what the pose question serves,
or it builds the re-derivation over the section value's carried
component.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

## The pipe tee, and P0 (2026-12-23)

A pipe tee is the everyday part this stops: a rod of radius 10 mm united
with one of radius 6 mm at right angles, then shelled. On main
`312541cf0e`, from Python, it refuses after 2.6 s:

> the offset cylindrical face meets a cylindrical neighbour along a curve
> the kernel cannot state: … a section the general rung marches, which
> this lane carries only in closed form. There is no way through yet

(`crates/topo/src/offset_derive.rs`, near line 118, through
`ReplaceFaceError::EdgeSection`.) So the first half of "What a fix has to
decide" is settled for this pose: the refusal now names the unbuilt
section. Whether the equal-radius witness above reads the same today was
not re-run. What is left is the second half, building the re-derivation:
the moved edge follows the marched section of the two offset walls.
Re-titled, re-priced H for that build, and banded P0 on request in chat.
Boring the tee out by hand works (6.2 s, valid).

## Built (`shell/marched-moved-edge`)

A moved edge follows the marched section of its two walls
(`crates/topo/src/offset_derive.rs`, `section_marched`), off the section value's one
carry, whatever analytic pair marches it. The tee shells closed and with its pipe
ends open.

- **The tee's first refusal was another one.** Behind the section stood
  `move_mapped_endpoint`: the branch's straight seam is a swept point's strut, and
  the door could re-end a sketch line only.
- **The equal-radius witness was right to refuse.** Its corner lies on four
  surfaces (both walls, the cutting plane, an end cap), and moving one wall alone
  parts it: the 0.116 m above is `½ − √(1 − (1.05² − ¼))`, the distance between the
  corner read on the cap and on the plane. No section can close it. Its name and
  its expected gap now say so. The equal *tee*, both walls moved, shells.
- What still refuses near it is filed:
  `a-torus-walls-declared-seam-stops-its-offset-beside-a-crossing-wall`,
  `a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses`,
  `a-corner-of-three-curved-walls-does-not-shell`,
  `two-seams-that-end-at-one-loop-vertex-part-when-shelled`.

Closed by PR 10381 (2026-12-24). A shell whose moved edges run into each other
refuses by name (`replace_face::moved_edges_apart`) instead of returning a broken
body.
