---
id: the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two
kind: issue
title: The page's walk reads a joint over the leaving leg's arm and validation over the lesser of its two, so beside a short leg they disagree
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
pr: 11353
---

**The choice is Ev's, and is to be weighed first.** It is between two
rules that are both written down, and nothing is built on it yet.

- PATHS section 4 item 1 (Ev, PR 8631): the walk's margin is `sin φ · arm`,
  "with the arm of the first piece that the step draws". Section 2 gives a
  self-aiming arc's check the arc's own arm. No earlier leg's arm is
  kept, which is what lets the walk carry only what is known.
- `crates/profile/README.md`, "Profile tangency": a junction's turn is
  "levered by the shorter of its legs' arms, in one reading that the path
  door and validation share" (`seg::joint_tangency`).

Today the walk reads the lesser arm at every joint, as validation does
(PATHS' *Not yet* table, first row).
`the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to` is to
change the walk, and says nothing of validation.

## What then disagrees

A leg that is long beside the one before it. A wall of 0.01 m, then a
head whose arm is 1 m, tilted off the wall by 50ε over that arm:

| | over the leaving leg's arm (1 m) | over the lesser (0.01 m) |
|---|---|---|
| the turn | 50ε, a corner | 0.5ε, none |

- Left bare, the walk draws it as a corner, and validation reads a smooth
  joint that nobody declared. That goes to the `unproven-coincidence`
  lint, whose way out is to declare it.
- Declared with `.tangent()`, the walk refuses `DepartureOffDirection`.
- A stored loop with that joint is smooth to validation and does not lift.

So the author is sent round in a circle, with the lint as one of its
steps. While `ellipse_to` read its own arm after `.tangent()` and a bare
leg read the lesser, the circle was inside the walk: from 2ε to 50ε,
each spelling refused and named the other (PR 10480's review, M1).

With the lesser arm in both places there is none. The same review drew
1,500 random joints at each of 11 turns, from 0 to 10⁴ε, after a line, an
arc and an ellipse arc, with arms from 1 mm to 10 m, at three tolerances:
the declared one draws at 0.95ε and under, the bare one at 10.5ε and over,
neither only between, and none draws both ways. (Probe `d5s_joints`,
`crates/profile/tests/review_d5_second.rs` at `c190dabff`.)

## What there is to choose between

- **The lesser arm in the walk.** It then has to know the arm of the leg
  before, which is one number that the principle would have to admit.
- **The leaving leg's arm in validation.** Its reading would then depend
  on which way a loop is walked, which `joint_tangency` avoids on purpose.
- **Both rules as they stand**, with the difference said where the author
  meets it.

## Closed

Ev, PR 11353 (2026-12-26): the lesser arm, in the walk and in validation.
The walk's state holds no arm. The chain judges each joint outside the
steps, off its two drawn pieces. `docs/PATHS-DESIGN.md` sections 2 and 4
have the rule, and `the-tip-is-five-shapes-and-the-walk-holds-nothing-else`
builds it.

One statement above is wrong: with the lesser arm in both places a circle
is left for a straight leg to a point after `.tangent()`. That is
`work/profile/a-long-line-after-a-short-leg-refuses-both-as-a-corner-and-as-a-continuation.md`.
