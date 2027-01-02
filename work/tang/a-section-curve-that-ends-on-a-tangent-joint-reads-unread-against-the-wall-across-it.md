---
id: a-section-curve-that-ends-on-a-tangent-joint-reads-unread-against-the-wall-across-it
kind: issue
title: A drill through a pipe's tangent joint refuses three of its four answers: the section curve on one wall touches the other wall at both ends, and a spline's place on a torus it touches is unread
status: open
opened: 2026-12-26
priority: P2
cost: M
refs: [an-unread-rider-related-only-by-its-own-vertices-refuses, an-edge-that-touches-a-spline-face-or-a-spline-edge-that-touches-a-plane-refuses]
---

Found with the bound on `κ_rel`'s drift along a circle, which certifies the
joint's own pieces, so the cut now gets as far as this.

## Finding

A bend (tube radius 0.25 m, ring 1 m) united with a flare of the same bore
(a 0.1 m concave fillet, revolved), and a drill of radius 0.06 m along `y`
through the joint at `x` 0.21:

| ε | at that size | at a tenth of it, turned |
|---|---|---|
| 1e-9, 1.37e-12 | all four build | all four build |
| 1e-6 | all four build | pipe ∩ drill and drill ∩ pipe refuse, `EdgeInFace { CarrierUnread }` |

On a main of 2026-12-26 with the same bound, three of the four refused so at
every size and ε. What main gained since has not been looked for.

The edge is the drill's section curve with one torus, an interpolated spline
between the two points where the drill's wall crosses the joint (`x` 0.15,
`y` ±0.2, `z` 0). The face is the **other** torus. The joint bounds it, so both
ends of the edge are its own vertices, and nothing else relates the two:
no record names the pair (`Names { ends: true, record: false }`). Both pairs
refuse, the flare's curve against the bend's wall and the bend's against the
flare's.

`slit::spline_crosses` reads a spline off an analytic surface only where every
piece is clear of it or crosses it. The two walls are tangent along the joint,
so the curve on one leaves the other as the square of the distance, and the
piece at each end neither clears nor crosses.

The boss and capsule refusals once recorded in
`work/importgate/a-swept-pipes-joint-cut-on-its-second-half-refuses-as-a-lifted-image.md`
("1 each, the drill's common, the same") are likely this case. They are not
read here.

## What would answer it

- The edge lies on the first wall, and the two walls part along the joint at
  `κ_rel`, which the joint's own certificate bounds away from zero. So a piece of
  the edge that starts on the joint and leaves it is off the second wall.
- Or the lineage exemption of
  `work/splice/an-unread-rider-related-only-by-its-own-vertices-refuses.md`, if it
  is made to cover a section curve and not only an operand's own edge: this edge
  is in neither operand's input.

## Priority

P2: the drill builds at its volume but for the common of a small pipe at the
coarse ε.

## Done when

The four answers of the small drill above build at their volumes at ε 1e-6, and
`crates/sweep/tests/a_bend_that_opens_on_a_flare_is_cut_at_its_joint.rs` asks
for them (`DRILL` at scale 0.1, turned).
