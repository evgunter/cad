---
id: a-plane-horn-of-two-arcs-is-read-by-no-corner
kind: issue
title: A plane face's horn of two arcs (curves leaving a vertex along one ray, one inside the other) is refused Structural by curve_onward; tier 3's tie is not read for it
status: closed
opened: 2026-12-17
priority: P3
cost: M
closed: 2026-12-23
---


## Finding

Found by reading, in the sweep for `embedcorner/horn-beside-vertex`.
That lane's `horn_graph` (`crates/topo/src/injective.rs`) reads a plane's
horn from its curve where the other edge is a line running back along the
curve's ray. `present_plane_corner` reads such a horn from its line. Both
take the line's side from tier 3's tie (`lens_leaves`).

When the corner's other edge is curved and its piece at the vertex runs
back across the columns, `graph_read` goes to `curve_onward`.
`curve_onward` refuses `Structural` where that piece is decided to run
back. That is the case for a horn of two arcs: two circles tangent inside
one another at the vertex, with the face between them. No reading takes
the tie for it. `lens_graph` reads a tied curve against a parallel only on
a cylinder.

No measured body has this shape yet. A body with one would refuse every
plane cell beside the vertex, whichever arc is shared. If a body is found,
the reading is the same argument as `horn_graph`. The only change is that
the straight side becomes the other arc, whose own bend `lens_leaves`
does not read.

**Closed 2026-12-23.** Bodies were found, and the horn is read at both of its
places: beside a shared arc
(`embedgate/a-horn-of-two-arcs-on-a-plane-is-read-from-neither-arc`) and at a
vertex shared alone
(`embedgate/a-horns-tip-at-a-vertex-two-faces-share-alone-is-read-about-its-ray`).
