---
id: a-director-holds-one-direction2-written-as-an-angle-or-a-ray
kind: unit
title: Every direction a profile step takes is one Direction2 variable, written as an angle or as a ray of two lengths
status: parked
opened: 2026-12-26
priority: P1
cost: H
blocked_on: [a-profile-point-argument-holds-one-point2-variable, the-four-fillet-verbs-and-their-arrival-states-retire]
parent: a-profile-cannot-refer-to-its-own-earlier-parts
---

The first half of U4 of `work/selfref/a-profile-cannot-refer-to-its-own-earlier-parts.md`, cut out on 2026-12-26 because it does not wait for U3.

**The design** is PATHS §1b and §2a item 5, and DESIGN `[variables.poses]`: a 2-D direction is one value, its unit ray, written as an angle or as a ray of two `Length`s, and each form is kept as it was written.

- `VarKind::Direction2`, beside U1's `Point2` and in its pattern: one slot, a written value makes an unnamed variable, and a name shares it.
- `ProgramStep::Angle` and `Toward` become one director that holds a `Direction2`. A ray's components change from `Scalar` to `Length`.
- **Every seat that takes a direction**: the director, `along` of `ellipse_to` and of `ellipse`, and the directions that REPEAT's one fillet verb and `arc_onto` carry in their targets. That is why it waits for `the-four-fillet-verbs-and-their-arrival-states-retire`: the old fillet verbs' seats are about to go.
- An angle lowers exactly at a written fraction of a turn (`geom_core::Angle`).
