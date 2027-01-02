---
id: a-curve-tangent-to-an-axiss-columns-at-a-vertex-is-graphed-over-it-in-no-cell
kind: issue
title: A curve tangent to an axis's columns at a vertex is graphed over that axis in no cell holding it, and the cell answers Local, so a corner that no axis reads is split to the depth floor
status: open
opened: 2026-12-01
priority: P3
cost: M
design: true
---


**Narrowed 2026-12-24 (EMBEDGATE, `embedgate/a-planes-corner-over-a-turned-axis`):**
a plane's corner is read over a turned axis (`injective/turned.rs`), so the four
fixtures below are read. Two kinds are left:
- a plane's corner that a turned axis does not read either
  (`a-planes-spike-narrower-than-its-edges-bend-over-a-piece-is-read-at-no-depth`),
  where one of its edges is tangent to the stored chart's columns;
- a curved face's corner, whose chart has no such turn. No fixture shows one.

**The fact can be had without an ε** (2026-12-28). A run is cut into pieces that
come no finer than `RATE_SPAN` of one of the edge's own (`Pieces::cut_to`, PR
12036). So where that finest piece at the vertex has no one sign of advance along
an axis, no cell holding the vertex graphs the edge over it. `turned.rs` asks the
like of the turned axis, of the edge's own piece (`Turned::leaves`). The same
question of the stored axes is what "What it would take" below looks for, and needs
no band.

## Finding

From `embed/stuck-typing`'s fix pass (PR 7974, 2026-12-01), measured.

`present_curved` (`crates/topo/src/injective.rs`) reads a curved edge
through a corner as a graph over `u` or over `v`. Each axis that gives
no graph says why: `Local` (not here; a smaller cell may) or
`Structural` (the run's line does not advance along this column, at any
depth: `line_onward`). Since PR 7974 the part is typed stuck only where
BOTH axes are out at any depth; one axis's `Structural` beside the
other's `Local` is `Local`, because a decided reflex corner out over
one axis is read as a run over the other in a smaller cell
(`a_run_out_on_one_axis_is_stuck_only_with_the_other`).

That leaves a case the cell cannot decide. Where the curve is TANGENT
to an axis's columns at the corner's vertex (the unit circle at
`(1, 0)` over `u`), that axis graphs it in no cell holding the vertex:
its answer is `Local` in every cell at every size (576 cells asked,
sizes 0.5 to 1e-6, four reflex lines). With the other axis out at any
depth the corner is stuck at every depth, and the code says `Local`,
"maybe smaller", forever. The four unit fixtures:

- `a_reflex_corner_of_a_curved_shared_edge_is_read_over_a_turned_axis_alone`
- `a_reflex_corner_whose_curve_falls_along_its_column_is_read_over_a_turned_axis_alone`
- `a_line_that_runs_back_over_the_columns_is_not_a_run` (its hairpin leg)
- `a_planes_line_edge_is_read_through_its_corner_with_an_arc` (its reflex leg)

Before PR 7974's fix pass these read `Structural`, by letting one
axis's answer stand for the corner's; that was right of these four and
wrong of a reflex corner at a generic point of the curve.

## What it costs

A pair holding such a corner is split to the depth floor instead of
refused at once. Measured on the cone census of `embed/stuck-typing`
(2,686 solids): no verdict moves; 288 splits of 1,502,484; two solids
of `two_cones_through_one_apex_build_across_the_pose_families` refuse
later (204 to 364 splits, 121 to 249).

## What it would take

A second axis fact: "this axis graphs the curve in no cell holding the
vertex", decided from the curve's tangent at the vertex against the
axis's column direction. Exact tangency is a decision at a band (a
direction against an axis), so it is a new ε concession with a scale
to choose, which is why it is a design row and was not built. Then a
part out on one axis at any depth and never graphed on the other is
stuck at the vertex, and the four rows read `Structural` again for the
reason that is true.
