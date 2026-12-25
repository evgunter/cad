---
id: a-ring-paths-piece-is-read-across-a-loop-arcs-plane-with-no-term-for-the-arcs-stand-off-its-surface
kind: issue
title: A ring path's piece is read across a loop arc's plane, with no term for how far the arc stands off its surface
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Filed by EMBED's `embed/leg-by-the-cones-parallel` lane, from its search
for other readers of an edge by a plane.

**What the code does.** `path_parity` (`crates/topo/src/ring_path.rs`)
decides whether a path on a face's surface crosses a loop arc, a circle,
an ellipse or a spiric, by where the path's piece crosses the arc's own
plane (`plane_roots`, on `LoopArc::plane`). That is a point of the
surface's section by the plane. The arc may stand `m` off the surface, up
to what its body was admitted with. What bounds the face is then the arc's
foot on the surface, and it stands up to `m` over the sine between the
plane and the surface from the section. The path's slack
(`path_resolution`) holds no such term. The crossing's place on the arc's
span (`span_readings`) and on the piece's own is read against the slack
alone.

**Shown at the reading, and not at a door.** `path_parity` over the paths
of `Quadric::paths`, on a cone's face moved ±0.9e-9 along its normal under
one of its plane sections, tilted half way to its rulings, on two half
arcs. Each path runs from a point 1.2 to 1000 bands from the edge's foot,
along its ruling, to one far outside the section, so its parity is whether
the first is inside. Of 512 readings, right / wrong / none:

| half-angle, face | band (0.5e-9, 1e-9) | band (1e-9, 1e-8) |
|---|---|---|
| 45°, moved either way | 440 / 0 / 72 | 460 / 0 / 52 |
| 80°, not moved | 290 / 0 / 222 | 368 / 0 / 144 |
| 80°, moved either way | 343 / 29 / 140 | 357 / 0 / 155 |
| 89°, moved either way | 231 / 90 / 191 | 222 / 0 / 290 |

Two causes are possible, and were not told apart: the arc's plane, and a
path's own parallel piece, whose plane a cone's edge is off by `m·tan a`.

**What is not known** is whether a door can ask it so. A parity is asked of
arcs that a cut has just minted on both carriers, which stand off by
rounding, and of a face's own edges, which may stand off by as much as
their body was admitted with (`chord_join.rs`'s climbs, `boolean/join.rs`).
No body was built that asks the second at a point this near an edge. If one
can be, this is a live wrong answer and P0.

The same reading in the region doors, a leg across an edge's plane, was
shown wrong on a torus and now holds the edge's stand in the meeting's reach
(`work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`,
`OnSurface::stand` in `crates/geom-brep/src/curve_pair/on_surface.rs`).
