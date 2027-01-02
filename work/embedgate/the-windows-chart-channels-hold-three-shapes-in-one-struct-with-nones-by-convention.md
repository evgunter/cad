---
id: the-windows-chart-channels-hold-three-shapes-in-one-struct-with-nones-by-convention
kind: issue
title: The chart window's ChartChannels is three shapes in one struct, told apart by which fields are None, and None also means not read
status: open
opened: 2026-12-28
priority: P3
cost: E
---

## Finding

From the review of PR 12015. `cover::ChartChannels` (`crates/topo/src/cover.rs`)
holds `u`, `v`, `ends` and `cone`, each an `Option`, and is one of three shapes:

- circles of a fixed radius in one channel or both (a torus, a cylinder, an elliptic
  cylinder, a spindle sheet's `v`);
- a sphere or a spheroid, whose `u` is read on a floor near its poles, told by `u`
  and `ends` both being there (`PeriodicChartWindow::finish`);
- a cone, told by `cone`.

Which combinations are one of them is held by the constructors and by comments.
**`u: None` says two things**: that the carrier's `u` is not read, on a spindle
sheet, and on a cone that it is read, on a radius that no place of the carrier gives. A
reader of `u` alone cannot tell. `chart_first_exit` (`touch_at_rest.rs`) refuses on it,
which is right for both.

## What would close it

An enum of the three, matched by `finish` and by `chart_first_exit`.

After PR 11948, which touches the same readers.
