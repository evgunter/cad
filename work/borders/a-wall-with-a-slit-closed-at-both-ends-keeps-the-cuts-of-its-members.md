---
id: a-wall-with-a-slit-closed-at-both-ends-keeps-the-cuts-of-its-members
kind: issue
title: A curved wall with a slit closed at both ends keeps the cuts of its members, since one face of it would have a hole of no width
status: open
opened: 2026-12-29
priority: P1
cost: M
---

## Finding

`crates/topo/README.md`, `[topo.seams]`: a wall that does not wind round its
carrier is one face. A wall with a slit that is closed at both ends is not.

The witness is `keel_closed_at_both_ends` in
`crates/sweep/tests/a_slit_tip_on_a_curved_face_reads_its_full_turn.rs`: a
block with a half bore of radius 1 about the z axis, less a trench over the
triangle (1, 0), (3, -1), (3, 1) from z = 2 to 3, built as the union of its
two sides. The trench's keel lies on the bore's ruling through (1, 0). There
the bore has two coincident edges from (1, 0, 2) to (1, 0, 3), and it is
whole below and above them.

The union leaves the bore as two faces, parted along that ruling. Glued
across the ruling below and above, it would be one face with the two edges
as a ring of it, a hole of no width. The kernel refuses a face with such a
hole (`require_holes_against` in `crates/geom-brep/src/props/curved.rs`,
`PropsError::DegenerateFace`), so the merge leaves the run in its pieces and
records `MergeCoplanarError::HoleOfNoWidth`.

So it is on a cone too, with two such slits, and beside a slit that is open
at the top (`a_bore_with_a_closed_slit_stands_in_two_faces_on_a_cylinder_and_a_cone`,
same file).

**Where the wall is one face already, nothing is left to keep, and the union
refuses.** The slit is first left open at the top, so the two sides unite with
the bore one face; a prism then fills the trench from y = 3 to the top. The
slit is closed by that, the face has the hole of no width, and the union
refuses `VolumeUncomputable { DegenerateFace }`. Main refuses it the same way
(`d0bc007e210`). Filled before the sides unite, the same solid builds.

A slit that is open at one end is no hole: its edges are part of the wall's
outline, and the wall is one face.

## What is owed

Either the readers take a face with a slit for a hole (its area and flux are
nothing, but the mesh, the winding of a hole and the embedding question each
read it), or the wall keeps one cut, from the slit to its outline, at a place
that the finished body fixes. Today it keeps all the cuts that its members
had.
