---
id: a-ring-on-a-marched-spiric-section-is-uncrossable-to-ring-homing-at-1e-12
kind: issue
title: At 1e-12 the (1, 0.6) torus under a plane at 45° through its centre refuses its union at ring homing, Uncrossable on the marched spiric edge
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Filed by the SECTTORUS lane that made the ℝ³ one-arc walk count a
crossing on a box edge (branch `secttorus/tilt-45-march`), 2026-12-17.

## Measured

`sweep::all germ_plane_torus_frame::a_plane_at_45_degrees_to_the_axis_builds_every_op_to_its_volume`
at `CAD_TOLERANCE_EPS=1e-12` (local dev, opt 1): the donut `(2, 0.5)`
builds all six ops, valid to tier 3 and at their volumes. The `(1,
0.6)` torus under the half-space past the plane through its centre with
normal `(1, 1, 0)` marches and certifies its section (the stop is past
limb 3), then refuses `T ∪ P` at the join:

```
Join(BooleanJoin(RingHoming(Uncrossable(Uncrossable {
  loop: LoopKey(11v1), edge: EdgeKey(20v1), carrier: Spline }))))
```

The same pose builds all six ops at 1e-6 and at the default ε. The
section is two spiric loops round the tube, on marched (`Spline`)
edges; `chord_join`'s `ring_side` reads the ring's vertices against the
run through `point_in_loop`, whose crossing of the spline edge ran out
of depth or pieces at 1e-12.

The row tolerates exactly this refusal on this pose below 1e-10, by
this row's name; it goes red if any other refusal comes.

Beside it, not on main: PR 9507's
`green/main-red-the-torus-square-lever-meets-an-uncrossable-spline-ring-at-1e-12`
names the same stop on `section_end_poses`' tilted torus-square lever
at 1e-12. One fix likely answers both.

## Open

Why the crossing's halving runs out at 1e-12 on an edge whose pieces
are fitted to ε (a budget fixed in pieces against a carrier with more
spans at a finer ε, or a ray grazing the loop), and whether the homing
ray can be chosen clear of the marched edge.
