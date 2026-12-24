---
id: the-spline-chart-arms-read-an-uncharged-f64-cut
kind: issue
title: A spline chart's arms are read off an f64 cut with no rounding charge
status: closed
opened: 2026-11-04
closed: 2026-12-24
priority: P2
cost: M
---



Filed by `splice/spline-region-charge`, from its sweep for the class "an f64 cut of a control net (knot insertion, de Casteljau, a window restriction, out of homogeneous form) whose box, hull or offsets decide, with no charge for the cut's rounding". That PR charges the spline face placement's two instances (`topo/src/spline_region.rs`, now `topo/src/spline_trim.rs`: the carrier floor and the trim's pieces), where a point on a sheet `1e5` out read off its carrier and a query on a trim curve was given a side at the 1e-12 row. **This row was read, not reproduced.** Confidence: high that it is uncharged, low that it matters (the slack is relative).

## What

`topo/src/spline_trim.rs` `window_arms` reads each Bézier cell
restricted to the window (`Patch::restricted`, then `Patch::surface`) into
`topo/src/chart_region.rs` `spline_chart_arms` (line ~2850) and `gate_arm`
(~2828), whose arms meter the trim's clearance decisions (`Trim::exits_clear`,
`Trim::copy`). The arms come from `geom_brep::chart_stretch_inf`
(`geom-brep/src/pcurve_cache.rs` ~7688), whose `floor` closure is the bracket's
lower end: at `f64` that is the value, so nothing is charged for the rounding of
the restricted net it is read off. The `chart_stretch_inf` docs call the `f64`
slack "a few ulps" and "not an argument". A speed is a difference of control
points, so the slack is relative: an arm over-read by a few ulps over-reads a
metered gap by the same few ulps of itself.

`splice/spline-region-charge` now carries a rounding bound on every point of
the restricted net (`Patch::net`, `point_rounding`). This row did not fold
it in: `spline_chart_arms` takes a `Surface` and has no door for a per-point
bound.

## Fix

Charge the arm for its net's rounding, the bound the cut now carries, or show
the relative slack below every band the arm meters, and say so where the arm
is gated.

## The cut is well conditioned (2026-12-11, `oneround/spline-drift`)

Under `[simple.conditioned]` (Ev, PRs 6329 and 8299: nothing at `f64`
charges, pads or estimates rounding) this row's ask, a charge for the
restricted net's rounding, is not one the kernel takes. The net an arm is
read off is a convex blend of exact control data: each Boehm insertion
blends at a ratio of sorted knots in `[0, 1]`, each restriction splits at
a fraction inside the cell's own range, and every weight is shown
positive, so each cut point is a weighted average of the chart's control
points, held about the control box's middle, and computed at `f64` as
if exact. `Patch::net` now carries no bound at all (`Tracked` is gone),
so the door this row found missing has nothing to carry. Closing the row
is its owner's call.

## Closed (2026-12-24, tracker clean-up): not wanted

`[simple.conditioned]` in `docs/DESIGN.md` (ratified after this row was
filed) rules that at `f64` nothing charges, pads or estimates float
rounding. The charge that this row asks for is one of those, and the
cut is a convex blend of control data, so it needs no re-posing either
(the section above).
