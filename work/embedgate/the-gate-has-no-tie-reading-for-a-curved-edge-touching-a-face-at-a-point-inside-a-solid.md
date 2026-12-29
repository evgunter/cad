---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate finishes a body whose edge touches its own face at a point only where a circle's edge ends a touch line on a planar face
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
---

## Finding

A body finishes where a circle's edge touches a **planar** face of its own
solid at one point inside both **and a touch line of that face ends there**: a rod shorter than the plate it leans on
(`crates/sweep/tests/a_rim_touches_a_face.rs`). The edge–face record is then a
tie (`crates/topo/README.md`, the embedding question's ties;
`census::ties::edge_touch_of`).

**A tie is made and the body still refuses**, each a row of its own:

- a circle that touches a planar face with no touch line there
  (`a-circle-that-touches-a-planar-face-at-one-point-with-no-touch-line-is-refused-at-its-own-wall`);
- a touch line that ends inside a cylinder's face
  (`a-touch-line-that-ends-inside-a-cylinders-face-is-not-cut-behind-its-end`).

**No tie is made:**

- an oblique circle on a cylinder
  (`an-oblique-circle-touching-a-cylinder-is-read-as-no-touch`);
- a circle that touches a face too near the face's rim, or its own end: it has
  to be decided off the face, 10 ε of sagitta, before either, so the point has
  to be more than `√(20 ε r)` from both. For a rod of radius 1/2 that is 1e-4 m at
  ε = 1e-9. It refuses `EdgeFaceFlat`. This is a limit of the reading, and safe.

What still refuses as `SelfContactUnread { kind: EdgeFaceOffPlanes }`:

- **an edge on an ellipse, a conic or a spline**. The question cuts a rim at
  a tied point only on a line or a circle (`census::ties::cut_carrier`), and
  a wider set needs more than a parameter: two such edges can meet again at
  their far ends;
- **a face on a sphere, a cone or a torus**, which the question does not read
  punctured (`census::ties::reads_inside`). Those carriers part a face from
  the punctured one as a plane does, but can hold a pole or an apex inside
  the face;
- **a circle's edge on a face of its own where its rim is not read in
  pieces**: one that bounds a cylinder's face obliquely
  (`census::ties::cut_on_its_face`).

A line edge tangent to a cylinder's face at one point is none of these. Its
record is read as a slit's, which has no overlap there, and by reading refuses
as `EdgeFace`, or as `EdgeFaceOffPlanes` where a face of the edge is no plane.

No test seen so far refuses for any of these four. In the landing census's
runs one body refused here, the rod on the plate, a circle and a plane, and
it is now built (`crates/sweep/tests/a_rim_touches_a_face.rs`).

## Next

Each of the four waits for a body that asks for it. The line edge on a
cylinder is the nearest: the confirm reads its point already, and the edge
and the face are both ones the question can cut and puncture.

The three rows above come first: their bodies are ones that people build.

A touch of an edge and a face is kept beside a meeting of two edges, each in a
list and with a loop of its own (`RecordTies::{meetings, edge_touches}`,
`clearance`'s cuts, `TiePoint::key`'s even and odd names). A third kind of tied
point should fold them into one.
