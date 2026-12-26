---
id: a-thread-is-seldom-cut-at-a-loose-tolerance
kind: issue
title: An M6 thread is refused in most cuts at a tolerance of 1e-7, and in all at 1e-6
status: open
opened: 2026-12-26
priority: P1
cost: M
---


At a tolerance of 1e-7 a cylinder about an M6 x 1 thread's axis, between root
and crest, seldom cuts it: 1 of 25 random cuts was made, and at 1e-6 none of
25. The rest refuse as undecided, most often `BooleanDecision::PierceCurvature`
("whether an edge leaves a curved face steeply enough against its bend"), with
an enclosure from about 2e-7 up to infinity. The base's cuts square to the axis
mostly refuse there too. A shank joined on the thread's end reads no
section, and is made at 1e-7.

At 20 turns, a radius of 2.8 mm and 1e-7, a die, a bore and a shank that
reaches down into the thread all refuse so.

The bend of a wall is bounded over a stretch of it, and the bound is charged
over a reach that grows with the tolerance, so that at 1e-6 the charge is as
large as the side that is read. A screw's wall has a bend that its screw and
its section state at a point.

## Done when

The cuts of `crates/sweep/tests/screw_walls_turned_and_bored.rs` are made at
1e-7, or the refusal names a tolerance at which they are.
