---
id: a-ring-paths-piece-is-read-across-a-loop-arcs-plane-with-no-term-for-the-arcs-stand-off-its-surface
kind: issue
title: A ring path's piece is read across a loop arc's plane, with no term for how far the arc stands off its surface
status: open
opened: 2026-12-23
priority: P2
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

**Not demonstrated.** No wrong parity was built. The same reading in the
region doors, a leg across an edge's plane, was shown wrong on a torus and
now holds the edge's stand in the meeting's reach
(`work/embed/a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus.md`,
`OnSurface::stand` in `crates/geom-brep/src/curve_pair/on_surface.rs`). A
parity is asked of arcs that a cut has just minted on both carriers, and
of a face's own edges. Only the second may stand off by more than
rounding.

**To settle it**: a loop on a cone or a cylinder moved within the band
under its edges, on a plane tilted near its rulings, and a path that ends
between the section and the foot.
