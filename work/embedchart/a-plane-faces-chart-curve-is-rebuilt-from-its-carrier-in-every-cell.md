---
id: a-plane-faces-chart-curve-is-rebuilt-from-its-carrier-in-every-cell
kind: issue
title: A plane face's chart curve is derived again from its carrier in every cell the walk asks (plane_curve → chart_pcurve_over), with no cache
status: closed
opened: 2026-12-03
closed: 2026-12-24
priority: P2
cost: C
---


## Finding

From `embedchart/chart-image`'s review (PR 8050). A plane stores no
pcurve rows (geom-brep's C4), so the certificate's chart curve of a
plane face's curved edge is the image `geom_brep` derives when asked:
`injective::plane_curve` calls `geom_brep::chart_pcurve_over` on the
edge's carrier and span. It is called through `injective::chart_curve`
(and `reads_curve`, `reading`, `vertex_corner`, `wall_paths`,
`curve_onward`) for every cell the walk asks about, with no cache: the
same derivation, with its sector and certification checks, is redone at
every depth for every cell that holds the edge.

That PR's census door measured the presented plane sides costing time:
the fat bar 16 s → 152 s, the spline row 29 s → 332 s, donuts
36 s → 129 s (dev profile, opt-level 1; upper estimates, the runs
shared a CPU). Part of that is new depth reached (refusals that moved
from depth 0 to the depth budget); how much is this rebuild was not
measured.

## What a fix needs

The plane's image derived once per edge per question, as a curved
face's row is read once from the lift: held on the lifted boundary
beside `Use::curve` (`Rim` or `Use`), or memoised by edge key for the
question. Measure the census door's times before and after.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

Shape only, not re-measured: a cost finding (no cache), with no failing case.

## Closed (2026-12-24, tracker clean-up): fixed

`plane_curve` (`crates/topo/src/injective.rs`) reads the image off `Rim::plane_image`, derived once for each edge of a face and kept, so it is no longer rebuilt in every cell. The row for the same cost, `a-plane-faces-image-of-a-curved-edge-is-derived-again-at-every-presentation`, closed on 2026-12-23.
