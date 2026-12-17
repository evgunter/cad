---
id: a-charts-singular-latitudes-are-spelled-twice-in-topo
kind: issue
title: A chart's singular latitudes are spelled twice in topo: Chart::poles and clearance's singular_lines
status: open
opened: 2026-12-16
priority: P3
cost: E
---


## Finding

Filed by lane `embedwalk/loft-cut` (PR 9448), from the review's S1/S2.

`topo` spells the latitude of a chart's singular points in two places:
- `crate::chart::Chart::poles` (`crates/topo/src/chart.rs:200`): at
  `f64`, as point values, for the analytic kinds only. A spline side is
  `unreachable!` there.
- `clearance::singular_lines` (`crates/topo/src/clearance.rs:4699`):
  enclosed, and with spline sides. The touching split reads a collapse
  off it.

Both map `geom_brep::chart_singularity::singular_points`' tags to
`v = ±π/2`, `0` or `±v*`, the latter from `geom::sheet_apex`.
`singular_lines` now reads its pole enclosures from `full_latitude`
(`clearance.rs:4346`), so the widened constants have one home. The tag
to latitude map is still written twice.

## What would close it

One reader of a tag's latitude, as an enclosure, that both call. Its
likely home is `geom_brep::chart_singularity`, next to `singular_points`,
which would give each point its latitude or side line. `Chart::poles`
would then read the midpoint and `singular_lines` the enclosure. It is
a refactor and decides nothing.
