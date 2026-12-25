---
id: a-rational-cells-other-quotients-are-raised-along-an-axis-its-weight-does-not-vary-on
kind: issue
title: A rational cell's point, second-order and measure quotients are read at the weight power's degree along an axis its weight does not vary on
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Left by PR 10837, which reads a cell's two first partials at `A`'s own
degree along an axis that the cell's weight does not vary on
(`crates/geom-core/src/spline/derivative.rs`, "A weight that varies along
one axis alone").

## What

Four readings of the same module still raise along both axes, for a weight
that varies along one:

- the point, `Homogeneous::point_raised`: `W` at `(p, q)`, where `(p, 0)`
  holds it. `A` is not raised today, so what falls is the weight's grid;
- the area element, `Homogeneous::area_raised`, over `W³`;
- the second partials, `Homogeneous::second_raised`, over `W³`;
- the measure quotients, `cell_measure_quotients`, over powers up to `W⁵`.
  A quadrature of a spline wall reads these, and PR 10837 left the measure
  of the probe's wall at the same count of instructions.

Their numerators drop the terms in the weight's derivative along that axis,
as the first partials' do.

**`cell_whole` also forms `W`, `W_u` and `W_v` over the whole cell** when
such a cell is read for its first partials alone, and nothing reads them.
They are formed because these four do. Where they read
`CellWeight::AlongU` and `AlongV` instead, the full grids go.

## What to weigh

The bound widens over a whole cell, by up to a tenth at degree 5 (measured
on the first partials, PR 10837), and not visibly over a cut. A reader that
does not cut pays that in full: a quadrature's cells are one, and its
rounds are bought by width. So each quotient needs its own measurement, and
its own rows against `one_axis_weight_oracle`'s exact arithmetic.
