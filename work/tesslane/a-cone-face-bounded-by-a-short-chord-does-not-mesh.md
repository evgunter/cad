---
id: a-cone-face-bounded-by-a-short-chord-does-not-mesh
kind: issue
title: a cone's wall that a slit or a ring of a line no generator bounds does not mesh, since the chart lane reads no speed for a line's projected image
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Filed by SPLICE's span-lies lane.

## What

A line that is no generator of a cone, and is too short to leave the band of
its wall, lies in the wall (`crates/geom-brep/README.md`, C5). A block cut from the
solid along such an edge leaves the wall a slit or a ring of no area there. The body
finishes, passes tier 3′ and measures. `mesh::tessellate` refuses it typed:

```
UnsupportedCurve { edge, note: "trimmed analytic face bounded by the projected image
of a line carrier — the chart lane reads the UV speed of a conic's or a spline's
image only" }
```

Measured at ε 1e-9, δ 5e-3: the frustum of radius 1 m at `y = 0`, its wall leaning in
by 0.2 rad, a metre tall, less a block 0.2 m square whose edge is the chord of the wall
`√(3ε)` long from height 0.4, 0.7 rad off the generator. The same on a cylinder
meshes (`a_ring_in_a_wall_is_measured_and_meshes`,
`crates/sweep/tests/a_block_edge_ending_at_a_cones_wall_beside_its_rim.rs`).

Before the wall took the ring, the Boolean left the edge as one, tier 3′ refused that
body, and its wall had no such trim.

## What would close it

A bound on the speed of a segment's image on a cone's chart, beside the conic's.
