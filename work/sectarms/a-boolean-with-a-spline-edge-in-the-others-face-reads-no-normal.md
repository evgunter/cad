---
id: a-boolean-with-a-spline-edge-in-the-others-face-reads-no-normal
kind: issue
title: A boolean whose spline edge lies in the other body's face refuses, its walls' normals unread
status: open
opened: 2026-12-24
priority: P1
cost: M
---

A square loft of degree 1 with half-widths 1.4, 1, 1.4 at z = 0, 1, 2,
intersected with the block x in [1, 3], y in [-3, 3], z in [-1, 3], refuses
`EdgeInFace { gap: NoNormal }`: the waist's ring edge lies in the block's face
x = 1. The plane x = 1 splits the same loft, with two solids above, so that is
the answer to match.

A union refuses there too: a block touching a frustum's wide rim, or a
degree-1 belly's ring, from outside. The belly's planar twin builds two solids
(measured by the lane of PR 10531, which has this row).

The site, traced there on main at `1a12c31d2`: `walls_inside` (`crates/topo/src/boolean/slit.rs`)
reads the edge's own two faces at its midpoint by
`face_outward_normal_or_why`, which has no arm for a spline at a point alone.
The gate at rest had the same gap, and reads such a face now where the edge's
stored image on it puts the point (`spline_outward_normal_on_image` in
`crates/topo/src/face_normal.rs`). Whether `bend_across` reads a spline wall
after that is not known.
