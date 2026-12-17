---
id: a-corner-rod-overlapping-a-rounded-plate-refuses-the-tangent-plane-wall-germ-pair
kind: issue
title: A rod continuing a rounded plate's fillet and overlapping the plate in z refuses SectionInvariant on the tangent plane x wall germ pair, by op and member order
status: open
opened: 2026-11-30
priority: P2
cost: M
---


## What

A rod coaxial with the rounded plate's south-east fillet, of the
fillet's radius, so that its wall continues the fillet's carrier, and
overlapping the plate (`z ∈ [0, 1]`) in height refuses
`BooleanError::Join(BooleanJoin(SectionInvariant { what: "tangent
plane×wall germ pair in the boolean join …" }))`. It is raised in
`crates/topo/src/chord_join.rs` `bool_planar_chord_spec`, near line
2982. The fixture is `reach_continuation`'s `corner_rod` and `rounded`
plate (`crates/sweep/tests/reach_continuation.rs`).

Measured 2026-11-30 on `tang/strut-cover-cylinders`; the same on main,
per the TANG review of PR 7883:

| Rod `z` | plate, rod | rod, plate |
|---|---|---|
| `[0.5, 1.5]`, `[−0.5, 0.5]`, `[0, 1]`, `[0.25, 0.75]`, `[0, 2]`, `[−1, 2]` | ∪ builds; ∖ and ∩ refuse | ∪ refuses; ∖ and ∩ build |

- Every build is at its closed form.
- The plate cut back to `x ≤ W − r` (`rounded_west`, no fillet there)
  builds every op in both orders at every height.
- A rod of radius 0.3 on the same axis builds every op in both orders
  against both plates.
- Rods that only stack on the plate or hang under it build everything.
  `a_rod_continuing_a_fillet_is_covered_by_the_glued_line_touch` pins
  that.

So the refusal comes from the pair a flat wall makes with the rod's
wall where both stand over the same heights: the flat wall is tangent
to the rod along a ruling inside both faces. The refusal also depends
on the op and the member order.

## The work

Find why the join reads the pair in one member order and not the
other, and give the tangent plane × wall germ pair its lane, or show
the pair should never reach the join. The witness is the table above
building every op in both orders at its closed form.
