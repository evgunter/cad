---
id: the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid
kind: issue
title: The at-rest gate ties an edge touching a face of its own solid at a point only for a circle's edge and a flat or cylindrical face, and refuses the rest (EdgeFaceOffPlanes)
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid, the-gate-has-no-tie-reading-for-a-vertex-on-a-curved-or-tied-edge-inside-a-solid]
---

## Finding

An edge–face record of a circle's edge that touches a plane's or a
cylinder's face of its own solid at one point inside both is a tie
(`crates/topo/README.md`, the embedding question's ties;
`census::ties::edge_touch_of`). What still refuses as
`SelfContactUnread { kind: EdgeFaceOffPlanes }`:

- **an edge on an ellipse, a conic or a spline**. The question cuts a rim at
  a tied point only on a line or a circle (`census::ties::cut_carrier`), and
  a wider set needs more than a parameter: two such edges can meet again at
  their far ends;
- **a face on a sphere, a cone or a torus**, which the question does not read
  punctured (`census::ties::puncturable`). Those carriers part a face from
  the punctured one as a plane does, but can hold a pole or an apex inside
  the face;
- **a circle's edge on a face where its rim is not read in pieces**: an
  oblique circle on a cylinder's face (`census::ties::cut_on_its_face`).

A line edge tangent to a cylinder's face at one point is none of these. Its
record is read as a slit's, and refuses in the same words.

No test seen so far refuses for any of the four. In the landing census's
runs one body refused here, the rod on the plate, a circle and a plane, and
it is now built (`crates/sweep/tests/a_rim_touches_a_face.rs`).

## Next

Each of the four waits for a body that asks for it. The line edge on a
cylinder is the nearest: the confirm reads its point already, and the edge
and the face are both ones the question can cut and puncture.
