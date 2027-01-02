---
id: a-thread-is-seldom-cut-at-a-loose-tolerance
kind: issue
title: A fine thread's flanks, or any thread's at a loose tolerance, are not cut by a cylinder
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: finethread/bend-at-a-point
---

A cylinder between root and crest cuts a thread's flanks where the pitch
squared over the radius is more than about 4e4 times the tolerance, and
refuses below that. At the default 1e-9 every ISO coarse and fine size tried
from M2 to M30 is cut, and a pitch of 0.5 mm is up to a diameter of 12 mm but
not from 14 mm, and one of 0.75 mm up to 20 mm but not at 30 mm. A flank falls
to the root over a third of a turn, so the finer the thread, the smaller the
angle at which its end's edge meets the cylinder. The way through is a tighter
tolerance.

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

**What a person meets** who taps a hole with `pncad::thread` at 1e-6, drilled a
diameter less a pitch wide and 0.05 mm of clearance. An M6 is told of a
tolerance that refuses too, since 1e-7 does:

> the Boolean op refused: whether an edge leaves a curved face steeply enough
> against its bend to read which side it goes is undecided: enclosure
> [2.9188067367882783e-6, inf] cannot be classified against the ambiguity band
> (1e-6, 9.999999999999999e-6). Recourse: make the edge leave the face more
> steeply, or make the face curve less sharply there, or, if this departure
> beyond the bend is intended, tighten the tolerance below 2.918e-7 m

An M8 is told of no tolerance, though 1e-8 builds it:

> the Boolean op refused: at an edge of the first operand against a curved face
> of the other, where an edge meets a curve of a curved face's boundary is
> undecided: enclosure [9.998722419023294e-6, 9.99872241902961e-6] cannot be
> classified against the ambiguity band (1e-6, 9.999999999999999e-6). Recourse:
> move the parts so the edge clearly crosses that curve or clearly parts from
> it

## Done when

The cuts of `crates/sweep/tests/screw_walls_turned_and_bored.rs` are made at
1e-7, or the refusal names a tolerance at which they are.
