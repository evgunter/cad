---
id: a-box-that-takes-a-sliver-off-a-lofts-corner-runs-out-of-chart-boxes
kind: issue
title: A box that takes a millimetre or less off the corner a loft's wall comes to refuses SplineCrossingUnsettled, its boxes spent
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by the review of PR 12336, and measured again on its branch at f64, ε
1e-9. That PR did not cause it.

A 20 × 10 rectangle lofted to a circle of radius 4, 6 up, less a box that takes
0.001 or less of one corner in `x` and in `y`, refuses
`SplineCrossingUnsettled { why: Spent(RanOut) }`: 4097 of
`span_chart_boxes`, on an edge of the box against the wall that comes to the
corner. The review ran 1e-3, 1e-4, 1e-5 and 1e-6.

A box that takes 0.01 to 0.2 refuses on another ground
(`a-split-or-a-cut-beside-a-spline-walls-collapsed-side-reads-no-arm`), and one
that takes 0.5 builds. Not traced.

**Done when** the boxes from 1e-3 down to some 100 ε build and hold their
volumes.
