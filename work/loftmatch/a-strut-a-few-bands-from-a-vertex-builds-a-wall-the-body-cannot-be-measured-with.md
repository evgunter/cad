---
id: a-strut-a-few-bands-from-a-vertex-builds-a-wall-the-body-cannot-be-measured-with
kind: issue
title: a strut 2e-8 m from a vertex is accepted, and the body then has a wall whose area is undecided
status: open
opened: 2026-12-24
priority: P3
---


A strut's end is asked to be apart from its side's two vertices
(`StrutRead::EndWithin`, `crates/sweep/src/strut.rs`), at the linear band.
An end 2e-8 m from one passes at ε 1e-9, and the wall between the two
struts is then 2e-8 m wide. What happens next, at v-degree 1:

- **a square of side 2 to the same square, one above it**, cut 6.7e-9 to
  2e-8 m along a flat wall: the body builds, and its volume and surface area
  refuse, "whether the face's area is positive is undecided", since the
  face's area of 6.7e-9 lies in the band. From 3.3e-8 m on it measures.
- **a circle of radius 1 to one of radius 0.5**, cut within 1e-7 m of a
  vertex: the body refuses at rest, the angle between two faces at an edge
  being undecided. The recourse there speaks of the angle, and not of the
  strut.

Neither body is wrong. Wanted: the match refuses an end so near a vertex
that its wall cannot be decided, and says to end the strut at the vertex or
further along; or a narrow wall is accepted by the readers after it. The
width that suffices depends on the wall's length, so it is no constant
multiple of the band.
