---
id: a-fillets-radius-cannot-vary-along-its-edge
kind: issue
title: a fillet has one radius: none can vary along its edge
status: parked
opened: 2026-12-23
priority: P0
cost: H
blocked_on: [a-fillet-along-two-crossing-cylinders-refuses]
design: true
---

A fillet takes one radius for the whole edge. A radius that runs from one
value to another along it, which other CAD tools offer beside the
constant one, has no spelling. `docs/KERNEL-VERBS.md` lists it, "Band-3;
re-opens the canal unit with a consumer". Not measured: there is no door
to ask.

## What it takes

Even between two planes the ball's envelope is a cone and not a
cylinder, and in general it is the canal surface of
`a-fillet-along-two-crossing-cylinders-refuses`, which this waits on.
Then the radius becomes a function of the station: what a person writes
(two end radii, or a radius at each of several points), and what the
corner rules and the reach read where a chain's radii differ.

## Done when

A box edge filleted from 1 mm to 3 mm, and one edge of the tee fillet
with a varying radius, build, validate and match a quadrature.
