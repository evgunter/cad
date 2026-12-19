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
