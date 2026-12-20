---
id: a-mirrored-fillet-joint-union-escalates-a-containment-predicate-at-interval-at-1e-12
kind: issue
title: At ε 1e-12 and Interval, a mirrored fillet joint's union with its resting prism escalates a containment predicate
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
