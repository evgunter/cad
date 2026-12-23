---
id: a-cell-diagonally-outside-a-convex-corner-is-unread-where-the-face-spans-the-turn
kind: issue
title: A cell diagonally outside a torus face's convex corner is read at no depth where the face spans the whole turn and a spline's box runs past its parallel
status: open
opened: 2026-12-23
priority: P1
---


## Finding

From the torus-line lane (2026-12-23, f64, ε 1e-9), on the two-donut union at
placement 3 (`germ_torus_components::two_donuts_in_general_pose_pass_the_germ_mint`),
with PRs 10091, 10151 and 10207. Two torus/torus pairs refuse `Uncertified`,
`Departure`: `2v7`, `5v1` at edge 2v1 (245 splits), and `2v7`, `10v7` at edge
10v1 (1,403). They stop on one corner, of `2v7`.

`2v7` has a convex corner at the vertex 2v1, `(u, v) = (2π, π/2)`: the
parallel 10v1 arrives there and the meridian 2v1 leaves downward. The deepest
cells logged are diagonally outside it, `u ∈ (0, 6e-6)` and `v` from `π/2` to
`1.2e-5` above. There `2v7` reads `Local`, while the partner is read.

The extent cannot say that such a cell misses the face:

- **on `u`** the face's rows span the whole turn (its own seam 8v1 is at both
  0 and `2π`), so the axis is left free;
- **on `v`** the extent runs to `2.7e-5` past the parallel `v = π/2`, though
  no vertex of the face lies above it, so it still meets the cell. That is
  taken to be a section spline's box; which row's was not logged.

Not read here: why `vacuous` declines the cell, whose only boundary is the
corner's own vertex.

## What a fix needs

Either end of it: the cell opposite a convex corner read as holding the vertex
alone, or the extent on `v` ended at the parallel. The second may be the
extent of PR 10207's kind, but the overrun is `2.7e-5` rad, far past ε, so it
is no end read as its vertex.
