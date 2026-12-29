---
id: a-tilted-plane-against-a-donut-refuses-ring-homing-uncrossable-at-1e-12
kind: issue
title: At ε 1e-12 a plane tilted 10° or 20° against a donut refuses ring homing as Uncrossable on its marched spline edge, in all six ops
status: open
opened: 2026-12-17
priority: P2
cost: M
refs: [c5-plane-torus-cone-cylinder-arms, a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord]
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`).

## Measured

The donut of `a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three` against a half-space whose normal is tilted 10° from the axis (two loops round the axis) or 20° (two loops round the tube), both planes through `(0, 0.1, 0)`. At ε 1e-12 every op in both orders refuses `Join(BooleanJoin(RingHoming(Uncrossable { carrier: Spline })))`, about three minutes a run. At 1e-9 and 1e-6 all six build with volumes matching the quadrature. A 70° null loop, TANG's boxes and the 40° to 50° unions (45° aside) build at 1e-12.

Not traced. SECT's `a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord` refuses the same homing on a spline wall and may share the cause: check it first.

## 2026-12-17: `section_end_poses`' torus lever row meets it too (SECTCONE, PR 9526)

`sweep`'s `section_end_poses::a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds`
(slow set) is red at ε 1e-12 on main `65325dabb` (hosted probe run
50064190451) and on PR 9526's branch (run 50061773875), with the same
text: its lever half, the block turned clearly off square at `h = 0.2`,
refuses `Join(BooleanJoin(RingHoming(Uncrossable { loop: LoopKey(9v1),
edge: EdgeKey(15v1), carrier: Spline })))` in ∪ and ∩. It passes at
1e-9 and 1e-6. The same homing on a plane tilted against a torus's
marched spline edge at 1e-12, so it is noted here rather than filed
apart.

## 2026-12-19: the (1, 0.6) torus at 45° meets it too (SECTTORUS, PR 9541)

`sweep`'s `germ_plane_torus_frame::a_plane_at_45_degrees_to_the_axis_builds_every_op_to_its_volume`
and `…_off_the_centre_builds_every_op_to_its_volume` (slow set) at ε
1e-12, local, opt 1: the `(1, 0.6)` torus against the half-space past
the plane with normal `(1, 1, 0)`, through its centre and through
`(0, 0.1, 0)`, marches and certifies its section (the one-arc walk
passes; the stop is past the march), then every op in both member
orders refuses `Join(BooleanJoin(RingHoming(Uncrossable { carrier:
Spline, .. })))`. The section is two spiric loops round the tube on
marched (`Spline`) edges. The donut at the same angle, through its
centre and through `(0, 0.1, 0)`, `(0, 0.05, 0)` and `(0.05, 0, 0)`,
builds all six ops at 1e-12, valid to tier 3 and at their volumes, and
both tori build all six at 1e-6 and at the default ε. Both rows stand
down on exactly this refusal on the `(1, 0.6)` torus below 1e-10, by
this row's name.

## 2026-12-25: the 45° rows and the lever answer

The cause at those was `a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`'s, fixed on `sectarms/guard-two-implicit-faces`:
both `germ_plane_torus_frame` rows at 45° and `section_end_poses`' lever pass
at 1.37e-12 and no longer stand down or are pinned. The 45° rows are slow
there (1 142 s and 2 078 s on a loaded 4-core box).

**Not read:** the 10° and 20° tilts under *Measured*, which no row holds.

## Read 2026-12-26 (nothing run)

Question: does no row hold the 10° and 20° tilts? One holds the 20° tilt.
- `a_general_pose_builds_to_its_volume` (`crates/sweep/tests/germ_plane_torus_frame.rs`) has the pose as its O1: the donut against a half-space whose normal is 20° off the axis, through `(0, 0.1, 0)`, in all six ops. It has no arm for `Join(BooleanJoin(RingHoming(Uncrossable)))` and no stand-down for this row, so at ε 1e-12 it panics if the refusal is still there. The 10° tilt is in none of that test's poses.
- So the 20° half is answered by that test's result at 1e-12, from a nightly after 2026-12-25 if one ran it. That was not looked up here.
- The fixed cause (`a-marched-edge-of-more-spans-than-the-piece-budget-is-read-by-no-point-query`, closed) is a budget and not a geometry: a spline edge of more than 4 096 spans was `Uncrossable` to nearly every point. That fits a refusal at 1e-12 alone, in every op, so it likely covers both tilts.

Next step: read that one result, then run the 10° pose once.
