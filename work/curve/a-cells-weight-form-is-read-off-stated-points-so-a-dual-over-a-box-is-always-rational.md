---
id: a-cells-weight-form-is-read-off-stated-points-so-a-dual-over-a-box-is-always-rational
kind: issue
title: A cell's weight form is read off stated points, so a dual over an interval cuts equal weights as rational where the interval cuts a polynomial
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by the sweep of `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`. Read, and not run.

`cell_whole` (`crates/geom-core/src/spline/derivative.rs`) chooses a cell's `CellWeight` by `Real::stated_point`, which answers at `Interval` alone. At `Dual<Interval>` equal point weights are `CellWeight::AlongBoth`, so the nets are the rational ones, and at `Interval` they are `Equal`, the polynomial's at its own degree. Both enclose the same map, at other widths, so the dual's value channel is not the plain run's (DL1), and a decision on the enclosure can part.

`f64` and `Dual<f64>` agree, since neither states a point. No derivative is wrong: the rational form carries the weights' tangents. A fix that selects on the value has to keep them (`SpanLocate::moving_as`), and which production readers run a cell at `Dual<Interval>` is not traced.
