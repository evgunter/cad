---
id: a-two-curved-legs-quadrant-refuses-any-other-boundary-in-reach-by-absence
kind: issue
title: A vertex corner's quadrant between two curved legs refuses wherever any other boundary is in reach, where position could decide it
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Found by `embedcorner/horn-far-corner` (PR 9614), in its sweep for a
corner reading guarded by the absence of a boundary element where the
element's position could decide it.

## What

`quadrant` in `crates/topo/src/injective.rs` (the presentation
`present_quadrant` tries at each lean) presents a vertex corner between
two curved legs as a quadrant at `V`. After reading the legs' copies it
asks `reach_holds_only(piece, &reach, walls, &[v], band)`: every edge in
reach of `R` must be a leg or a wall the caller named, and every vertex
in reach `V`. Any other edge or vertex in reach refuses `Local`,
wherever it lies.

`present_plane_corner`'s cut at a vertex alone had the same shape until
PR 9614: a wall beside, or a far corner in reach, refused by being
there, and a valid horn read in its root cell was never cut. That cut
now reads each such edge by position (`wall_past`, strictly past `V`'s
line wherever it is in `R`). Here an edge strictly outside the
quadrant wherever it is in `R`, its ends with it, could be read the same
way.

No witness is known: no measured body is recorded refusing here, and
nothing shows it refusing a valid body that a finer cell would not
read. It is conservative, not unsound.

## Trace first

Find a body whose pair refuses `Local` at this check with an edge of
the face in reach that lies off the quadrant. Without one, close this
with that finding.
