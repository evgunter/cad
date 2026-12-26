---
id: a-thread-is-seldom-cut-at-a-loose-tolerance
kind: issue
title: An M6 thread's flanks are not cut by a cylinder at a tolerance of 1e-7 or looser
status: open
opened: 2026-12-26
priority: P1
cost: M
---

At a tolerance of 1e-7 a cylinder about an M6 x 1 thread's axis, between root
and crest, does not cut its flanks: of 40 random booleans of 1 to 3 turns, the
26 that cut a flank all refused, and so did all of 25 at 1e-6. They refuse as
undecided, nearly always `BooleanDecision::PierceCurvature` ("whether an edge
leaves a curved face steeply enough against its bend"), with an enclosure from
about 2e-7 up to infinity. Cuts square to the axis mostly refuse at 1e-6 too: 3
of 25 were made. At 1e-8, 39 of 40 were made. The other 14 were made at 1e-7, and right: shanks wider than the
crest, and shanks that only touch the thread's end, none of which needs a
column.

At 20 turns, a radius of 2.8 mm and 1e-7, a die, a bore and a shank that
reaches down into the thread all refuse so.

The likely cause, which has not been traced: a wall's bend is bounded over a
stretch of it and charged over a reach that grows with the tolerance, until the
charge is as large as the side that is read. A screw's wall has a bend that its screw and
its section state at a point.

## Done when

The cuts of `crates/sweep/tests/screw_walls_turned_and_bored.rs` are made at
1e-7, or the refusal names a tolerance at which they are.
