---
id: a-cone-faces-side-and-loop-areas-divide-its-vector-area-by-the-half-angles-sine
kind: issue
title: A cone face's side and hole decisions read its loops' areas as their vector areas over the half angle's sine
status: open
opened: 2026-12-24
priority: P3
cost: E
---


`cone_loops` (`crates/geom-brep/src/props/curved.rs`) reads a cone face's
side (`ConeFaceRead::AreaSide`), and each loop's area for the hole decisions
(`per_loop`, read by `require_cone_holes`, which refuses
`HolesExceedFace`), as the vector area's axial part over `sin α`. The
face's measured area is no longer read so (`props::cone_shape`).

Each is a decision in a band and not a measure, and the vector area under
it is summed about the face's anchor, so a needle loses digits only as
`1/sin α` over a face of its own size. No body is known to be refused or
decided wrongly by it, hence P3.

The cure is to decide on the same Green sums that `cone_shape` reads, a
loop at a time. The side is decided before the loops' windings are, and
those sums need each edge's turn, so the order of `cone_face_read`'s
steps would change with it.
