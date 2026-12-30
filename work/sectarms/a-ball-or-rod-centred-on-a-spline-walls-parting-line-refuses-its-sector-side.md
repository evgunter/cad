---
id: a-ball-or-rod-centred-on-a-spline-walls-parting-line-refuses-its-sector-side
kind: issue
title: A ball or a rod whose centre stands on a closed spline wall's parting line refuses CurvedSectorSideUnsupported
status: open
opened: 2026-12-26
priority: P2
---


Found by the drive of `every-driven-boolean-on-a-closed-spline-wall-refuses`.

The solid is `topo::test_support::barrel_solid(&straight_barrel(), (0.2, 0.7), tol)`. All runs are on main at `9c4e2be5cbd`, `topo::subtract(solid, partner)`.
The wall is parted at 72° and at 252° round the axis. With `r` the wall's
radius in the direction `d` of either angle, at ε 1e-6:

- a ball of radius 0.3 at `0.95·r·d`, z = 0.52, at 72° and at 252°;
- a rod of radius 0.2 along `d`, z = 0.52, its middle at `1.5·r·d` and
  `1.4·r` long, at 72° and at 252°.

All four refuse `CurvedSectorSideUnsupported { verdict: Zero }`, margins
2.5e-7 (balls) and 3.1e-7 m (rods). At 45° and at 110° neither partner
refuses there: each stops at another cause of that row. Not traced; run at
1e-6 alone.

Done when the four build with their volumes against a second path, or the
refusal is shown to be another row's.

**2026-12-30**, main with PR 12285: the four refuse alike at 1e-6, and all four
build with the right volumes at 1e-9 and 1.37e-12. At 45° and 110° the ball
builds at each ε, and the rod too but for one: at 110° and 1e-6 it refuses
`Escalated { decision: PierceCurvature }`, the margin's enclosure
[3.3e-7, ∞).
