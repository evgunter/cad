---
id: two-directions-near-a-tie-are-still-levered-at-curved-edges
kind: issue
title: Three readings near a corner still order two curved edges by their tangents at a reach
status: open
opened: 2026-12-24
---

`geom_brep::sector_shape::corner_shape` orders two curved edges that leave
a corner within 60° of each other by the edges themselves. These readers
still take the turn between two tangents times a reach, which on a curved
edge is no point's stand-off, so a definite sign from them can be false
near a tie:

- **A spline face's normal at a corner on a crease**
  (`geom_brep::chart_normal_beside`, called from
  `topo::sector_face`): whether the corner is convex about the normal
  beside the crease, by `sector_shape` on the two tangents. A thin corner
  read convex where it is reflex takes one side of the crease for both.
  It has the two edges' pcurves in hand and not the edges.
- **A corner at a cone's apex** (`topo::sector_shape::apex_corner_shape`):
  the window between the two edges' tangents in azimuth, metered at the
  arm. `edge_side` reads two edges about a normal, and an apex has none.
- **The dihedral wedge along a curved edge** (`topo::wedge_reach`): the
  reach is measured from the edge's middle, and the normals are read at
  stations off the tangent line there. Measured on a dome's equator: a
  fold levered at 2.0, the diameter, where no point of the face stands
  more than 0.7071 off the other's tangent plane. The verdict there is
  right, at a margin no point has.

No body is recorded on which one of the three is wrong.

What would answer them: for the first, the corner's own edges handed to
`corner_shape`; for the second, the two edges' stand-off on the cone in its
developed plane; for the third, a known point of each face past the edge.
