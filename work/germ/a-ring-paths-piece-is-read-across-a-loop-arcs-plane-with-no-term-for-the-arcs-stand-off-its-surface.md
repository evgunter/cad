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

## Read 2026-12-26 (nothing run)

On "whether a door can ask it so", from the callers under `crates/topo/src`:

- `path_parity` has one production route: `CarrierPath::parity`, called by the
  `read` method in `chord_join.rs` that takes `path.lean` and then the parity
  over `self.arcs`. Every other call found is in a test row.
- There the path ends at `q`, a point on one of the arcs it is read against
  (`arrives_on`), and the crossing at that arrival is dropped. It starts at a
  point of the face's outer loop (`read_paths`, `outer_references`).
- So the pose this row needs is an outer-loop reference within a band or so
  of the island arc's foot, not any point near an edge. The start is not the
  caller's to choose.
- `read_paths` asks every outer reference and refuses `SectionInvariant` if
  two decide differently. A wrong parity from one reference beside a right
  one from another is likely a refusal, and a wrong winding needs every
  deciding reference to be wrong together.
- Next step: look for a body with an outer loop that near an island, first
  through `boolean/join.rs`'s `ring_run_turn`, which that doc says reads a
  run before any gate has placed the island in the face.
