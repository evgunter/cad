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

## 2026-12-26: what U1's build and reviews teach this unit (SELFREF orchestrator)

U1 (PR 11480) did to points what this does to directions, so take its shape: one operand slot for the direction, a written definition in `Pose2Def`, its numbers listed under the reader's address by the one function that points and lines share (`OperandSlot::number`), and nothing of that address stored. Both its reviews found the same two faults, and each has a twin here:

- **Split and inline** made two variables of one that a node reads at two seats. Declare a written, named direction once, ahead of its node, as a point now is.
- **The path editor** (`carry_unmoved` in `crates/viewer/src/session.rs`) kept an unmoved number as a read of a variable that the shared definition still held, and the edit was refused. A direction written as a ray has two such numbers, and one written as an angle has one.

Faults that U1's own tests let live, so plant them: the edit door's `check_definition` ignoring the new kind (a direction defined by itself), equality of two reads always true, a deleted read lost inside the definition, the arrival's role of a fused step addressed as the incoming one, and a named definition written in place by the writer of `SetProgram`.

**Every pin that holds an id moves**, since a new variable mints one. The cheap proof that no geometry did: dump what each digest is fed on both sides, strike the ids out, and compare. The digests with no ids in them (`lib_g16_corpus_name_digests`, the seats' evaluation digests) should not move at all.
