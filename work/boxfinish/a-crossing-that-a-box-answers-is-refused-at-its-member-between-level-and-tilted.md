---
id: a-crossing-that-a-box-answers-is-refused-at-its-member-between-level-and-tilted
kind: issue
title: A crossing that a box answers is refused at its member, whose nearer span reads level and whose offset does not
status: open
opened: 2026-12-27
priority: P3
---

`route` (`crates/geom-brep/src/curve_pair/pose.rs`) asks first whether a pair
is level where it can meet: the tilt over the nearer span's reach within the
zero. Only where that is no, or is open, does it ask whether the tilt over the
farther span's reach is past the band, a crossing. A pair can be both. Read as
level, it must then have its offset decided, and one line's offset can lie
between the two edges of the band there. So the pair is refused at the point,
while a box round it, over which the level reading is open, goes on to the tilt
and answers the crossing.

No answer is false: the pair crosses, and shares no run. What it costs is an
answer. A point refused so is refused for good on an enclosure
(`terminal_sliver`), and a box whose witness is refused holds no certificate.

**The least pair** (measured, ε 1e-9, K 10): the first metre of the x axis, and
from (0, 1.1 ε) to (1 mm, −y), y over the box from 0.8 ε to 1 ε. The box answers
one crossing in both orders, and so does the member at 1 ε. The member at 0.8 ε
is refused on `EdgePairPose::Offset`, at `f64` and for good at a point
`Interval`.

**How often.** Of 200,000 drawn pairs in both orders, the box answered a
crossing and its member was refused at 1,440 of 400,000 readings. Main before
PR 11827 had 2,511, by the same function.

A tilt past the band over the farther span is a crossing whatever the nearer
span reads, so it could be asked first, or asked again where the level reading
leaves the offset open. That changes which of the two a pair within both is, so
it is a change of answers and wants its own count.

## Done when

The member at 0.8 ε answers what its box does, by a row, and no pair that
answers today is refused or answers something else for it.
