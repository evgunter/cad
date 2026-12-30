---
id: a-torus-or-cone-face-that-ends-in-a-cusp-between-two-tangent-edges-refuses-folded
kind: issue
title: A face of a torus that ends in a cusp between a circle and a section tangent to it refuses to mesh, FoldedTriangle
status: open
opened: 2026-12-30
priority: P2
cost: M
---

## What a user meets

A donut and a round rod whose side touches the donut's top circle from round it: the solids combine, pass
tier 3 at their volumes, and three of the six results do not mesh.

## Measured

`f64`, ε 1e-9, 1e-6 and 1.37e-12, at mesh δ 2e-2 and 1e-2. The donut (radii 1.5 and 0.5 about `y`) is drawn
as two arcs, so its top and bottom circles of radius 1.5 are edges.

| Partner | Refuses `FoldedTriangle` | Meshes closed |
|---|---|---|
| a rod of radius 1.7, 0.2 aside | `b - a`, `a & b`, `b & a` | `a - b`, `a ∪ b`, `b ∪ a` |
| a rod of radius 1.5015, 0.0015 aside | the same | the same |
| a cone, 1.4 at the circle's height, 0.1 aside | `a - b`, `a ∪ b`, `b ∪ a` | `b - a`, `a & b`, `b & a` |

With the first rod at radius 1.7 and 0.19 or 0.21 aside, where nothing touches, all six mesh.

## Why

The results that fold are those that keep the part of the donut's face between the circle and the section.
The two are tangent at the touch, so the face ends there in a cusp of no angle. Where the triangle folds in
it was not traced.

The rows `a_donuts_circles_that_touch_a_rods_side`, `a_donuts_circle_that_touches_a_cones_side` and
`a_touch_of_nearly_equal_radii_is_cut_anywhere_on_its_arc`
(`crates/sweep/tests/an_edge_touching_a_curved_wall_is_cut_there.rs`) pin the refusal, and turn red when it meshes.
