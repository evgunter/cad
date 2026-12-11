---
id: the-cone-torus-coaxial-pose-is-decided-twice-and-counted-three-times
kind: issue
title: A coaxial cone × torus pose is decided by two coaxiality readings and counted by three spellings of its closed form
status: open
opened: 2026-11-23
priority: P2
cost: M
---


Found in PR 7395's dual review.

## Measured

Two readings decide whether a cone and a torus are coaxial:

- `pair_section/cone_torus.rs` `ConeTorusPose::decide` uses
  `torus::axis_pose` (`section_axes_tilt`, `section_axes_offset`) over
  the torus's own ball, with the coaxial arm's turn term. The section
  value, the march door, `route_pose`, the join and the section
  certificate all read this.
- `intersect.rs` `coaxial_cone_torus` (`cone_torus_section`) uses
  `kot_coaxial` (the torus centre's distance from the cone's axis) and
  `kot_axes_parallel` (the cross product levered at the caller's
  `lever`). The offset door reads this through the value's door
  (`geom_brep::ClosedDoor::ConeTorusCoaxial`, read by
  `offset_derive::closed_candidates` across `DoorReach::Edge`), and so
  does `route_pose`, across `DoorReach::Region`.

A pose at the band's edge can read coaxial in one and not in the
other. Then the value says `Elsewhere` while the closed form refuses
`RoutesToGeneralRung`, or the other way round.

The coaxial count is also spelled three times:

- `cone_torus_section`'s `kot_reach` per nappe, which mints the
  circles;
- `section_cert.rs` `cone_torus`'s `section_torus_coaxial_cone_near` /
  `_far`, read across the pose's slack;
- the value, which does not count: it reads the pose elsewhere.

## What the taker owes

One coaxial reading. Either the closed form takes the decided pose
(its slack, with `kot_reach` read across it), or the pose reads the
closed form's rows. Then one count, which the certificate reads off the
closed form's circles rather than re-deriving `r − |R cos α ∓ z sin α|`.
The `kot_*` and `section_torus_coaxial_cone_*` rows are k-lint names,
so the move re-baselines them.

**Added by SHELL's one-dispatch unit (PR 8611, its review).** Since PR 8611
the gate is a third reader of the coaxial pose. `route_pose` reads a pose
the value calls `Elsewhere(ConeTorusCoaxial)` through `cone_torus_section`,
which reads `kot_axes_parallel` again at the reach from the farther anchor
(`DoorReach::Region`). Before PR 8611 the gate served every such pose
without reading the closed form. Measured by the review, a cone with a
coaxial torus whose axis is tilted by `m·zero/6`:
- at reach 100, `m = 0.1` and `0.4` escalate, `0.8` and `0.95` are refused
  (the degree-eight general rung), and `m ≥ 1.05` is served;
- at reach `1e4`, every in-band tilt is refused;
- a near-tangent coaxial tube escalates at every lever.

So the gate's answer is not monotone in the tilt. The direction is safe:
the gate never serves what the closed form refuses. A row for whoever
settles this: `near_coaxial(0.8·zero/6, 0)` at `Reach::fixture(.., 100)`
is refused, while `1.05·zero/6` is served. One coaxial reading fixes it.
That fix should also re-pin `the_gate_levers_a_coaxial_door_at_the_farther_anchor`
(geom-brep, PR 8611), because it pins the farther-anchor lever that one coaxial
reading changes.
