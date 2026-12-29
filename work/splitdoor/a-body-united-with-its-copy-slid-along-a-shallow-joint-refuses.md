---
id: a-body-united-with-its-copy-slid-along-a-shallow-joint-refuses
kind: issue
title: A body united with its own copy slid half way along a shallow joint refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the scan of a line drawn into an arc, tangent, and typed to 4 to 9
decimals (`crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`,
its sketches at turns 0 and 0.7, extruded 0.5).

## What

The prism ∪ and ∖ its own copy moved half its depth along the extrusion. The
copy's joint lies on the body's joint, and each has an end at the middle of
the other. Refused of tried:

| ε | joint decided a crease or a tangency | joint undecided |
|---|---|---|
| 1e-9 | 263 of 381 | 25 of 27 |
| 1e-6 | 108 of 154 | 34 of 36 |
| 1.37e-12 | 334 of 382 | 49 of 49 |

A copy moved its whole depth, which meets the body at a cap, refuses 7, 2 and
6 of the decided ones and none of the undecided. The decided joints refused
as often before a joint could be undecided at rest: 261 of 379 at 1e-9, at
the parent of PR 10868.

## Where it is asked

- **Decided, most of them: `CurvedSectorSideUnsupported`**, the charge
  decided zero (`boolean/sectors.rs`, `ReadFault::Charge` and
  `BoundSideFault::Charge`), at margins of 1e-10 and far below. The copy's end
  pierces the body at its joint, and its rims leave along the body's own
  walls.
- **Decided, the rest:** `FanRead::SheetsParallel` in the band
  (`Coincidence(Sectors, Moot)`): whether the plane and the cylinder of the
  joint are one sheet there.
- **Undecided:** `ContainRead::Edge` in the band (`Coincidence(Contact,
  Moot)`), reached off a recorded contact's witness: 33 of the 34 at 1e-6 and
  47 of the 49 at 1.37e-12. The rest are `FanRead::SheetsParallel`.

## What closes it

The walls are the same two on both bodies, so which side each rim leaves to is
known from the walls it lies on, and the measured direction adds nothing.
Which door drops that is not traced: the first step is one refused pose, such
as a line of 0.05 into an arc of radius 0.05 and 0.7 rad, turned 0.3 and typed
to 1e-7, followed from the pierce to the reading that refuses.
