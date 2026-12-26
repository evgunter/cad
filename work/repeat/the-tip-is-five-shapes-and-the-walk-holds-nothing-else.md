---
id: the-tip-is-five-shapes-and-the-walk-holds-nothing-else
kind: unit
title: The tip is one of five shapes, and the walk holds nothing beside it
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
blocked_on: [the-four-fillet-verbs-and-their-arrival-states-retire, the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two]
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. The spec is `docs/PATHS-DESIGN.md` §2 *The state*, §4
and §5.

- `Tip<I, O: Outgoing<I>>`, and `DynTip` with exactly five open arms and
  the closed one. The joint (smooth, reversed, corner) is a value of the
  outgoing bearing.
- The junction check runs where the leaving piece is drawn, over the arm
  that `the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two` settles. `PendingJunction` and `first_leg_arm` go.
- `continues` is read after the close by the lowering of the whole loop.
  `Walk::last` and `Schedule::continue_the_one_joint` go.
- `Start`'s direction after a plain-point entry is the §1b read
  `Heading`.
- The step table is keyed on the state alone: a property test over every
  pair of a state and a step form (from `Verb::ALL` and the state enum)
  checks that admissibility and the role list depend on nothing else.

**Done when** `Walk` and the pen carry no fact beside the tip that a later
step reads, and the *Not yet* rows of PATHS for the walk are deleted.

Review: **dual**. Everything after this is built on the state. Difficulty H.
