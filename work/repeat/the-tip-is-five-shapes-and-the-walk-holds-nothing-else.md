---
id: the-tip-is-five-shapes-and-the-walk-holds-nothing-else
kind: unit
title: The tip is one of five shapes, and the walk holds nothing beside it
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
blocked_on: [the-four-fillet-verbs-and-their-arrival-states-retire]
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. The spec is `docs/PATHS-DESIGN.md` §2 *The state*, §4
and §5.

- `Tip<I, O: Outgoing<I>>`, and `DynTip` with exactly five open arms and
  the closed one. The joint (smooth, reversed, corner) is a value of the
  outgoing bearing.
- **The junction check stands outside the steps** (Ev, PR 11353). It is one
  function of the two drawn pieces and the joint's declaration, and
  returns a refusal or nothing. It reads the turn as validation does, over
  the lesser arm (`seg::joint_tangency`, given the sense of the turn, whose
  sign a parameter sweep reads). The chain calls it as each second piece
  is drawn, and at the seam.
  - `Incoming::arm`, `PendingJunction` and `first_leg_arm` go, and with
    them `junction_check`, `seam_arrival_check` and the part of
    `departure_check` that follows `.tangent()` and `.cusp()`.
  - No step's function can call it or be handed a piece, which the modules
    enforce and not a comment. A compile-fail test shows it.
  - `.tangent().line_to(q)` keeps its distance check after every piece.
  - A flat `.tangent().arc_to(End { p })`, which is stored as a line,
    leaves the tip directed along its departure reflected across its
    chord, and not along that line. So the corner after it is judged by a
    direction that no piece has. Measured at 1e-9, after a leg of 2 along
    +x: `End` to a point 0.9 ε off the ray and 2 ahead, then a leg of 2
    turning 11.2 ε off +x over its length, escalates at that turn. The
    same line written as a bulge of 0 closes and validates. Read off the
    drawn piece, the two agree. `arc_onto`'s flat leg does already
    (PR 11501).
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
