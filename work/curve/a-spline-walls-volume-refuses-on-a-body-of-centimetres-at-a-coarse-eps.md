---
id: a-spline-walls-volume-refuses-on-a-body-of-centimetres-at-a-coarse-eps
kind: issue
title: A body of spline walls two centimetres high refuses its volume at ε 1e-6, on a quadrature bracket that is not finite
status: open
opened: 2026-12-28
priority: P2
cost: M
---

From the review of PR 11663. The waist (squares of half-widths 1.4, 1 and 1.4
at `z` 0, 1 and 2, degree 1) and the block `x` 1 to 3, `y` ±3, `z` −1 to 3,
both made at a hundredth of that size: their intersection and the block less
the waist each build at ε 1e-6, with faces and edges as at full size, and
`topo::mass_properties` refuses the body on a spline face with
`QuadratureUnsupported`, "a quadrature enclosure with a non-finite width or
area (a refused bracket)". The closed forms are 1.0111e-6 and 46.9889e-6 m³.
At full size the same bodies hold their volumes at three ε.

Not traced. Which bracket refuses, and whether the loft alone measures at
that size and ε, is where to start.
