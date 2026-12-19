---
id: a-mirrored-fillet-joint-union-escalates-a-containment-predicate-at-interval-at-1e-12
kind: issue
title: At ε 1e-12 and Interval, a mirrored fillet joint's union escalated a containment predicate, and on main its sector and a face across one of its edges refuse across it
status: open
opened: 2026-12-19
priority: P3
cost: M
---


Found by `embedcorner/sectors-at-a-vertex` (PR 9515), measuring its
body row
`rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`.

## What

The body is the union of the filleted block `[−1, 1] × [−1, 1.5]`
(fillets of radius 0.1) and the prism resting on it, its corner at the
origin and its edges to the fillets' joints `(±1, 1.4, 1)`. Each
operand is built, then mirrored across the plane through
`(0.1, −0.2, 0.4)` normal to `(1, 2, 3)`.

At ε 1e-12 and `Interval` the union itself refuses
`BooleanError::Escalated`, the predicate `bool_curved_contain_carrier`
in band. At the default ε, 1e-6 and 1e-9 the same cell is embedded
through the door, and at `f64` it is embedded at every ε. The other
poses at ε 1e-12 build the union.

Not traced: which containment the boolean asks, of which point and
which carrier. The predicate is decided in `crates/topo/src/boolean/`
and `crates/topo/src/contain.rs`, whose owner this goes to once the
site is known.

Pinned: the body row's mirrored `Interval` cell at ε below 1e-9,
`Escalated`.

## On main the union builds and the door refuses across an edge

Probe 50536912800 (main at `bba16986e5`, ε 1e-12, this body row alone):
the mirrored `Interval` cell no longer escalates. The union builds and
the door refuses `Uncertified { a: 9v3, b: 15v1, shared: Edge(28v3),
arm: Departure }`: `9v3` is the block top's two-line sector at the
joint, as the as-built trace keys it, and `15v1` a face across one of
its edges, the shape of
`a-turned-horn-and-a-face-across-its-edge-refuse-across-it-at-interval-at-1e-12`
with the sector in the horn's place. The row was red on main at ε
1e-12 from that merge on; `embedcorner/horn-far-corner` (PR 9614),
which edits the row, reads the same refusal with its fix (probe
50535707833) and pins the cell there. Which merge moved it from the
escalation was not traced.

Pinned: the body row's mirrored `Interval` cell at ε below 1e-9,
`Uncertified` across an edge by the departure.

