---
id: a-moving-integral-charts-refined-cells-widen-with-the-square-of-the-refinement
kind: issue
title: The refined integral cells of a chart over a box widen with the square of the refinement, so chart_arm reads no arm where the raw spans do
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found building BOXFINISH's
`a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided`, which reads a
chart's cells on its net's brackets.

`patch_bound::cells_refined` refines an integral net by knot insertion in interval arithmetic and then
differences it. Each refined control point carries the net's own width, and the second differences divide it by
the square of the refined span, so at `chart_arm`'s 16 splits a net of width `w` reads second
partials about `256·w` wider than its raw spans do.

**Measured.** The trough `z = a(u − ½)²` over the unit square, `a ∈ [0.05, 0.1]`: `chart_arm` at its middle
refuses `Unbounded`; the raw spans' cells (`ChartArmCells::spans`) bound the arm.

Sound, and it only refuses: a seam's lower arm, a pierce's lever or a bound's side beside a spline face
moving by much goes unread. The walk's own readers are not affected (they read the raw spans and the quotient
statement, whose halving is a convex combination and widens nothing).

**A route.** Read the integral arm's refined cells from the quotient statement, as the turn bound does.
