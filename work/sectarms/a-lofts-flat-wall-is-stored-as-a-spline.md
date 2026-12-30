---
id: a-lofts-flat-wall-is-stored-as-a-spline
kind: issue
title: A loft's flat wall is stored as a spline and not as a plane
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P1
cost: M
---


A loft stores every wall as a NURBS, also a wall that is flat, where an
extrusion of the same profile stores a plane. DESIGN `[surfaces]` stores an
analytic kind as what it is.

- Two flat walls in one plane, as a loft at degree 1 through three translated
  polygons has, never merge: neither wall's net reaches over the other, so no
  record that they wear holds both
  (`work/coincide/the-carrier-ladder-cannot-read-a-spline-carrier-so-coincident-spline-faces-never-merge.md`).
- STEP import promotes such a patch to a plane, so a loft that is exported and
  read back changes the kind of its walls.

Owed: the loft reads the plane off the two sections that the wall joins, by a
margin on the wall's fourth corner, at every scalar; in the band the wall stays
a NURBS, since this only chooses a form. Flip the pinned rows of
`crates/sweep/tests/degree1_loft_slabs.rs`. Cylinders and cones are
`a-lofts-cylinder-or-cone-wall-is-stored-as-a-spline`. Ruled by Ev on PR 10347
(2026-12-24): "yes, definitely, good catch!"

## Closed

The loft reads each wall's kind off the sections it joins
(`crates/sweep/src/loft/wall_kind.rs`), stores a plane where the margin
decides one, and ends with the ordinary merge, so the flat slabs of one plane
are one face. `crates/sweep/README.md`, "What kind a loft's wall is".
