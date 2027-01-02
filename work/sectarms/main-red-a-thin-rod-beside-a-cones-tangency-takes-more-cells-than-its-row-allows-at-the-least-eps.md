---
id: main-red-a-thin-rod-beside-a-cones-tangency-takes-more-cells-than-its-row-allows-at-the-least-eps
kind: issue
title: Main red at 1.37e-12: a thin rod beside a cone's tangency is covered in 76,558 cells where its row allows 65,536
status: open
opened: 2027-01-02
priority: P3
cost: E
---


`pair_section::wiring::a_thin_rod_beside_a_cones_tangency_carries`
(`crates/geom-brep/src/pair_section.rs`) fails at ε 1.37e-12, in a debug build:

> Coverage { cells: 76558, depth: 13 }

The row allows a quarter of `COVERAGE_CELLS`, which is 65,536. So the section is
traced and its coverage closes; only the walk's headroom is less than the row asks.
At 1e-9 and 1e-6 the row passes.

Read with the same count before and after PR 12424 merged, so that PR did not cause
it. Which change did was not looked for. Pinned at the least ε.

## Done when

The walk closes within a quarter of its cells there too, or the row's bar is retaken
with the reason the finer tubes cost more. Either takes the pin out.
