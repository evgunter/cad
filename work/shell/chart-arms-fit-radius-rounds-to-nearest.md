---
id: chart-arms-fit-radius-rounds-to-nearest
kind: issue
title: chart_arm reads its fit radius 1/kappa rounded to nearest, where an arm has to round down
status: open
opened: 2026-12-10
priority: P3
cost: C
---


Found in the review of PR 8869. `crates/geom-brep/src/offset_meters.rs`,
`chart_arm`: `let fit = 1.0 / kappa;` is the radius of curvature an arm
is capped at, rounded to nearest. An arm is a bound from below on the
region the chart covers, so the quotient has to round DOWN. Its twin
further on in the same file already does: `(1.0 / k_fold).next_down()`.
`div_down` is imported in the file, so `div_down(1.0, kappa)` is the
whole change.

**The cells' distances round to nearest too** (measured in PR 9839's
review). `cell_distance` sums and squares its gaps in `f64`, so a cell can
stand a rounding nearer than it reads. A fuzz of the arm read outward from
brackets (`ChartArmCells::arm_outward`) against the arm at members of them
found 28 of 114,600 pairs where the outward arm is the longer, by at most
`2.2e-16` of it. Both roundings are its cause: the distance has to round
down with the fit.
