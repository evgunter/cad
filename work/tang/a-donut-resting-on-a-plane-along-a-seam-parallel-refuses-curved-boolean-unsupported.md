---
id: a-donut-resting-on-a-plane-along-a-seam-parallel-refuses-curved-boolean-unsupported
kind: issue
title: A donut resting on a plane, or touched by one, along a seam parallel or seam meridian refuses CurvedBooleanUnsupported { Torus } in every op, both orders, at every ε
status: open
opened: 2026-12-17
priority: P1
cost: H
refs: [c5-plane-torus-cone-cylinder-arms, a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported, a-point-touch-on-a-balls-seam-meridian-refuses]
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`), on TANG's slate because the stops are in the reduction's touch handling (`vtxfac`, `reduce`), beside the ball's (`a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported`, `a-point-touch-on-a-balls-seam-meridian-refuses`).

## Measured

The donut is `sweep::revolve` of a circle of radius 0.5 centred at `(2, 0)`, drawn as two half-circle arcs with vertices at `(2, ±0.5)`, about the `y` axis, `Revolution::Full`, so its top and bottom circles (`y = ±0.5`) are seam parallels and the profile's start is a seam meridian. Every op, both orders, at ε 1e-6, 1e-9 and 1e-12 refuses `CurvedBooleanUnsupported { Torus }` for:

- a box above `y = 0.5` (the donut lying under a slab), a box below `y = −0.5` (the donut resting on a table), and a box holding the donut with its top at `y = 0.5`;
- a half-space `x ≥ 2.5` touching the outer equator on the seam meridian;
- a half-space `x ≥ 1.5` touching the inner equator, and a Villarceau plane, each on the seam meridian.

The first two are raised in `vtxfac::unglued_flat_sector` (a curved piercing sector); the last two in `reduce::vertex_refusal` (`VertexRefusal::Tangent`). The same tangent circle inside a face builds: a one-face torus (a single-arc profile, its seam on the outer equator) under or over the same boxes gives ∪ two solids, ∩ empty and ∖ the operand. So the stop is the touch landing on a seam edge or vertex, not the tangency. `germ_plane_torus_frame`'s `a_touching_plane_keeps_its_on_carrier_refusal` pins it today.

## Why P1

A donut resting on a table is an everyday pose (verb breadth, `work/README.md` Priority), as the ball on a brick was, and its answers are closed form.
