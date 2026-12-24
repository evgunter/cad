---
id: a-cut-torus-united-with-its-other-half-finds-no-ray-to-read-its-face
kind: issue
title: A torus cut by a plane off its axis refuses its two halves' union: no ray reads a point against the torus face
status: open
opened: 2026-12-24
priority: P0
cost: M
---

Found by the lane on `a-ball-cut-by-a-rod-combines-with-neither-again`,
2026-12-24.

## What

A torus about `y` (centre circle 2, tube 1) is cut by a brick from
`x = 1.5` to `5`. The half less the brick and the half in common with it
both build. **Their union refuses**, in both orders at 1e-6:
`PointInFaceRefused { refusal: Curved(RegionRayExhausted) }` on the near
half's torus face. At the least ε, 1.37e-12, it is
`Curved(EdgeCarrierUnsupported)`, the ray against the cut's spline edge
(`UncrossableCarrier::Spline`). Before a glued face's corner was read on its partner's
plane by the glue's record, it refused earlier, at `ConicBendRead::Bend`.

The less-the-brick operations on the same two halves build
(`a_torus_cut_by_a_plane_answers_the_brick_again`,
`crates/sweep/tests/a_cut_body_answers_its_own_tool_again.rs`).

## Why

Not traced. Every ray that the region door casts from the point is set
aside, on a face that a fitted spline edge bounds. The refusal is the face
door's region walk (`crates/topo/src/contain.rs` `region_placement`, on
`RegionRefusal::RayExhausted`). PR 10392 changes how a point is read
against a spline *face*, and does not reach it.

## Done when

The union is the torus, `4π²`, in both orders at 1e-6, 1e-9 and 1e-12.
