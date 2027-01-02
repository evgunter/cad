---
id: a-level-edge-that-ends-on-a-walls-seam-refuses-its-sense-at-import
kind: issue
title: An imported level edge that ends on a closed spline wall's seam refuses its sense
status: closed
opened: 2026-12-29
priority: P1
cost: C
closed: 2027-01-02
---

## What

At ε 1e-9 `import_step` refuses the file `step_string` writes of
`(w ∩ b) ∩ {z > 0.42}`:

    edge #2519: an edge on a wall's own curve whose printed curve runs back
    along it at its middle, where its sense is read

`w` is
`barrel_solid(&straight_barrel(), (0.2, 0.7), tol)` (`topo::test_support`), a
round wall about `z`, one spline net closed in `u`, its seam at `(1, 0)`.
`b` is the brick `[0.5, 1.5] × [-0.1, 0.1] × [-0.1, 0.1]`, turned by 0.5 about
`x` and raised by 0.45, so that it lies across the seam. The same body on the
wall's far side, clear of the seam, imports.

The edge is the level one from `(0.99533, -0.09756, 0.42)` to `(1, 0, 0.42)`. It
ends on the seam from the chart's high side, and its printed curve starts there
and goes round the wall the other way. By reading, and not traced: the end on
the seam is taken for the low side's. The wall's row is a loop, whose two
domain ends are one point, and `spline_end_param`
(`crates/step-import/src/build.rs`) answers the first domain end that the vertex
stands at, which is the low one. `params` then finds the edge's end before its
start. On a loop, the edge's other end says which of the two it is.

A level edge ends there wherever the Boolean cuts a round spline wall across its
seam, since it puts a vertex on the seam.

## Closed

The file imports, with its counts and its volume
(`a_level_edge_that_ends_on_a_seam_reads_back`). The cause was as read: the edge runs
with the curve built for it, so an edge that ends where a closed one starts ends at
the high end of its domain, and `spline_end_param` is told which end it reads.
