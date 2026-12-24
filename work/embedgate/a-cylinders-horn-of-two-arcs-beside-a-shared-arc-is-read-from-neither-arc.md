---
id: a-cylinders-horn-of-two-arcs-beside-a-shared-arc-is-read-from-neither-arc
kind: issue
title: A cylinder face's horn between two arcs is read from neither where one of them is shared, so a rod's cap and wall refuse beside a ridge resting at its rim
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

`sweep` `a_rim_in_a_face_beside_a_resting_ridge::a_rim_in_a_face_beside_a_resting_ridge_answers_every_op_as_before`
is refused by the gate at `cd2e8960f0` with PR 10028's horn readings on:
`Uncertified { shared: Edge, arm: Departure }` between the common part's cap
and one of its walls, across the circle they share. `f64`, default ε. The
refusal is the same with those readings off. Before PR 10025 the body was
refused sooner, between the cap and the ridge's slope at a vertex.

**The place.** The common part of the rod (radius 0.5 about `(0.3, 0)`) and the
ridge has its top in `z = 1.4` and a slope in `z = 1 - 2x`. At `V = (-0.2, 0,
1.4)` the wall's boundary is the top's circle and the slope's ellipse. Both
leave `V` along the wall's parallel, and the ellipse falls away from the circle
at 4 per metre. So the wall has a horn there: its face is between two tangent
arcs, and one of them is the shared one.

**Why nothing reads it.** `horn_beside` reads such a horn on a plane alone. On
a chart with a periodic axis `reading_in` gives two tangent curves no reading.
At a vertex shared alone a cylinder's horn is read (`horn_axes`), but not
beside a shared arc.

This is read off the body's definition and the code. The refused cell was not
traced.

**The body is valid there.** The wall is square to the cap and meets it in the
shared arc alone.

## What is missing

The plane's argument (`a-horn-of-two-arcs-on-a-plane-is-read-from-neither-arc`)
on the cylinder's chart: the bend and the depth are chart readings on any
surface, and a cylinder's chart is flat. What it does not cover is the copies
by whole turns.
