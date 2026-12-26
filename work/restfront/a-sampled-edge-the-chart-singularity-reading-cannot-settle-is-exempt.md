---
id: a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt
kind: issue
title: A sampled edge the chart-singularity reading cannot settle on or off is exempt from tier 3
status: open
opened: 2026-10-30
priority: P3
cost: M
---


## What

`geom_brep::chart_singularity::locate` reads a sphere pole's or cone
apex's distance to an edge on a sampled carrier (anything but a line or
a circle) by refining the edge's samples against the carrier's speed
bound (`chart_singularity.rs:1070`, `sampled_near`). Where that settles
neither on nor off, it answers `Unread::Carrier`, and tier 3's
chart-singularity arm exempts the face (`crates/topo/src/validate.rs:10310`;
the not-yet-checked list names it). Two causes remain after PR 6054:

- **the budget**: `SAMPLED_CUTS` bisections (`chart_singularity.rs:1040`)
  run out before the band-wide stretch at the point resolves, which
  takes a speed bound far above the carrier's speed there (the slow end
  of a long ellipse; a spline whose control net is much wider than the
  curve). Row: `geom-brep/tests/chart_singularity_locate.rs`
  `a_loop_winding_twice_and_an_unsettled_carrier_are_exempt`.
- **no bound**: a carrier whose speed bound is not a finite positive
  number (`geom::carrier_speed::ProvedSpeed`'s).

Import refuses the same reading (`unsettled_edge`), so nothing passes
import that tier 3 would refuse; the exemption is a body at rest built
otherwise.

**What is read of a rational spline, and what is not.** Its speed has a
proved bound at `f64` (`ProvedSpeed`), so a **cone or sphere face** that one
bounds is read like any other, at rest and at import: a face that such an
edge brings to its pole or apex is no longer passed unread. A **spline
wall's collapsed side**, off a boundary that holds a rational spline, stays
exempt (`crates/topo/src/validate.rs`): the bodies below rest on that.

## Owed

A distance reading that settles a sampled carrier without the speed
bound's slack: a local speed bound per span (the spline's own
derivative hull, a conic's speed at its span), so the refinement's
count follows the curve rather than its worst stretch; or a closed-form
foot for the ellipse. Then the exemption is the in-band reading alone,
which is `Unread::Boundary`.

Filed by the RESTCURVE implementer in PR 6054's fix pass (adjudication
A2, Q6).

- 2026-11-02 — moved from RESTCURVE to RESTFRONT by `git mv` when RESTCURVE merged into RESTFRONT, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and RESTCURVE had fallen far under it).

**What rests on the exemption (SPLINEWALL, 2026-12-26).** Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall: an egg with
a rational meridian builds the cuts that part a pole from its wall, where the
unweighted one refuses `ChartSingularityUndecided { SplineSide }`. By the
code, not traced, the rational one passes by the exemption of a spline wall
here. So to close it before
`a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest` would make
those cuts refuse.
