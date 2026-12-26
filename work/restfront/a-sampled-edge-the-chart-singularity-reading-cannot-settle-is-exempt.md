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
  number (`geom::carrier_speed::speed_range`'s sup), and every
  **rational spline** (`speed_bound`): `speed_range` certifies its
  bound only at `Interval`, and at `f64` the same expressions in
  round-to-nearest are no bound at extreme weights. The reading is
  generic over the scalar and cannot tell the two apart, so it takes
  no bound for a rational spline at either, and a walk over one is
  `Unread::Loop` (the sibling row). A certified bound at `f64` (or a
  door that names the scalar) would take both out of the exemption.

Import refuses the same reading (`foreign_carrier`), so nothing passes
import that tier 3 would refuse; the exemption is a body at rest built
otherwise.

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
code, not traced, the rational one passes by the "no bound" exemption here. So
to close it before
`a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest` would make
those cuts refuse.

**What is left (IMPORTGATE, `importgate/conic-cut-cones`, 2026-12-26).** A
clamped spline has a proved speed bound at every scalar now, read by knot
span (`geom::carrier_speed::ProvedSpeed`), so a sphere's pole or a cone's
apex is read against a rational spline edge as against any other, at import
and at rest. Exempt still:

- a conic whose slow end passes the point, by the budget: its bound is over
  the whole carrier (`sampled_near`), and `carrier_speed::speed_sup_between`
  is the local one. With it, an ellipse in band of a pole refuses where it is
  passed over today;
- a spline wall's collapsed side against a rational spline edge
  (`CarrierUnread::RationalUnderASide`), by rule and not for want of a
  bound. It waits on `a-spline-wall-cut-clear-of-its-collapsed-side-refuses-at-rest`,
  as the egg above says.
