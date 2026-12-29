---
id: a-corner-within-1e-7-of-an-edges-end-makes-an-stl-triangle-with-no-area
kind: issue
title: A body with a corner resting within 1e-7 of its edge's end meshes, and its STL is refused for a triangle with no area in f32
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What a user meets

The block [0, 4] × [0, 4] × [0, 3], less the prism over (2, 0), (3, 1), (2, 2),
(1, 1) from z = 0.5 to 4, less the box [2, 5] × [-1, 0.6] × [1, 2], less the box
[-1, 2] × [-1, 0.6] × [1 + g, 2 + g]. The two boxes end a step of `g` apart on the
prism's corner line. The body builds, meshes at a chord tolerance of 0.05, and the
mesh is closed. At `g` = 2e-8 and 1e-7 the STL writer refuses it,
`StlError::DegenerateTriangle` (`crates/stl/src/lib.rs`). From 2e-7 up it writes.

Before PR 12237 this order of the cuts was written, and other orders of the same
solid were refused already. That PR lays a chord point at a corner that rests on a
straight edge (`crates/mesh/src/rests.rs`), so the chord from there to the edge's
end is as short as the step. In the f32 coordinates of the file its triangles' corners
fall on one another.

Found and measured by the review of that PR, at ε 1e-9: `cargo run ladder` in
`analysis/review/edge-rests` at `55db15ed46a` runs the scene over `g`, three distances
from the origin, two poses and every order. Five of its random scenes lose their STL
the same way, each with a step near 3e-8: 1040, 1137, 1173, 1368 and 30039, some of
them turned or moved (`FROM=1137 COUNT=1 cargo run`).

## Direction, not weighed

By reasoning alone, with the review. There are two kinds, and the writer refuses
both alike:

- **Two corners are one point in the file.** The triangle can be left out: its two
  other sides are then one side, and the neighbours across them meet. In scene 1040
  the thinnest triangles are of this kind, a side of 3e-8. The other four were not
  read for it.
- **Three corners apart, on one line in the file.** Left out, it opens a gap, since
  its long side matches neither neighbour's short one. This kind has to stay refused,
  or be cured another way.

Also open: whether to say that something was left out, since the writer's rule is to
refuse and never to give a normal that it made up.

## Done when

The ladder's scene is written in every order at each `g`, and the file reads back
closed, or the refusal says which step is too small for the format.
