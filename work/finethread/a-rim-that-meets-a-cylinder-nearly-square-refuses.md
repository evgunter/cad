---
id: a-rim-that-meets-a-cylinder-nearly-square-refuses
kind: issue
title: A thread's flank that is within a hair of square to a cylinder is refused, not cut
status: dispatched
opened: 2026-12-26
priority: P2
cost: M
branch: finethread/bend-at-a-point
---


Where a cylinder about a thread's axis meets a flank that runs straight out
from the axis, the flank's end edge stands at a right angle to the cylinder,
and a direction square to that edge lies in the cylinder's tangent plane. A
square thread, whose flanks are straight and exactly so, is cut
(`crates/sweep/tests/screw_walls_turned_and_bored.rs`,
`a_square_thread_is_turned_bored_and_joined`). Two others are refused by
name, as a pierce that is too near tangent:

- a flank within about 1e-5 of square, as a part of the climb: the crest
  0.5 of a climb long and the flank 1e-5 of one;
- a round wire bored or turned at its own middle, to within about a
  micrometre: a coil of a 0.5 mm wire's radius about 5 mm, and a cylinder of
  radius 5.0 mm. At 5.001 mm and at 4.7 mm it is cut. Its flank is square to
  the cylinder at that one radius.

The reading is `boolean::sectors::pierce_side`, on the side of the bisector of
the end face's sector (`EntersRead::Enters`). The edge's direction is the
fit's derivative, which is about 2e-7 off the screw's, and by the sector's arm
of 7 mm that is 1.5e-9 m, inside the band. The two ends of the edge, which
stand well off the cylinder on either side, already say that the corner
crosses it.

The same error of the fit's normal stops
`a-cylinder-as-wide-as-a-threads-crest-refuses`, and its first way on (a
normal read off the screw and its section) would serve this too.

## Done when

A coil of round wire is bored at its own middle radius.
