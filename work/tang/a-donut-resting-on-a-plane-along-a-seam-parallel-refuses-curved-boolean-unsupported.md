---
id: a-donut-resting-on-a-plane-along-a-seam-parallel-refuses-curved-boolean-unsupported
kind: issue
title: A donut resting on a plane, or touched by one, along a seam parallel or seam meridian refuses CurvedBooleanUnsupported { Torus } in every op, both orders, at every ε
status: closed
opened: 2026-12-17
priority: P1
cost: H
closed: 2026-12-26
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

## Closed (2026-12-26, TANG)

**A touch along a seam parallel builds.** The glue door had left the circle unglued where an edge of the glued face's own surface lies on it, because the parting met that edge between two walls tangent to the plane and refused. The door glues it now, and the slit lane takes each wall's side from the door's decision. The donut under a slab, on a table, and in a box answers every op in both orders at the closed forms. Its union has the parallel on record, which the census confirms along the whole circle (`crates/sweep/tests/a_donut_touching_a_plane_on_its_seams.rs`). One pose stops at tier 3 prime: a torus of one face whose one vertex is on the touch (`censusread/a-solid-with-every-corner-on-another-is-not-placed-by-its-edges`).

**The box less the donut inside it refuses `EdgeInFace { gap: Tangent }`**, as the one-face torus's refuses `CuspEdgesMissing`: material is left only in the thin wedges, which needs two edges on the circle (C7), and nothing builds them.

**The other three poses were not the seam's.** This row said that the same touch inside a face builds. That is true of the circle alone. Turned off the seam, `x ≥ 2.5` refuses `FallbackExtentUnsupported`, and `x ≥ 1.5` and the Villarceau plane refuse `GermSectionUnbuilt`. The first is a touch at a point, which no reading of a torus and a plane finds. The other two are not touches alone: the plane cuts the ring in a curve that crosses itself where the two are tangent. `secttorus/a-plane-touching-a-torus-off-its-seams-has-no-tangent-carrier` holds all three, on the seam and off it, and on the seam they still refuse `CurvedBooleanUnsupported`.
