---
id: a-collapse-the-chart-reader-does-not-report-is-cut-by-metres
kind: issue
title: A collapse the chart reader does not report is cut by metres, not by the relative rule
status: open
opened: 2026-12-16
priority: P3
cost: M
---


## Finding

Filed by lane `embedwalk/loft-cut` (PR 9448), from the review's NOTE 6.

The touching split (`crates/topo/src/clearance.rs:6566`,
`meets_singular_set`) takes the relative rule only where the cell meets
a line of `singular_lines` (`clearance.rs:4699`). That set is what
`geom_brep::chart_singularity::singular_points`
(`crates/geom-brep/src/chart_singularity.rs:197`) reports:
- a sphere's poles;
- a cone's apex;
- a spindle sheet's apexes;
- a spline net's sides whose control points are one stored point
  (`collapsed_sides`, `:238`; `one_stored_row`, `:258`).

A cell beside a collapse the reader does not report is cut by metres.
Before PR 9448 it was the 8× speed ratio that cut such cells. Two
shapes:
- a cone face whose apex vertex is in band of the carrier's apex but
  not on it, so the face reaches within a few bands of `v = 0` without
  its window holding it;
- a spline side whose control points are within rounding of one point
  but not one stored point. `collapsed_sides` reads that side as a
  short regular side, by design (DESIGN `[extensibility]`).

Either may cost the walk the pair budget there. As at a true collapse,
metres would only halve toward the near-collapse and never narrow the
turn. That is a refusal, not a wrong answer: an axis choice decides no
verdict.

**Unbuilt; no witness.** No row in the `topo`, `sweep` or `mesh` slow
sets showed it on PR 9448's head. It needs a fixture of each shape,
asked through the verdict door at default ε and `1e-12`.

## What would close it

A row for each shape that reads `Embedded`, or a typed refusal that is
not `Budget(Pairs)`. Where it does spend the budget, the fix is to key
the touching split to a near-collapse as well. One option is a cell
within a few of its own widths of the singular set, measured in the
chart. That fix would be the subject of its own design weighing.
