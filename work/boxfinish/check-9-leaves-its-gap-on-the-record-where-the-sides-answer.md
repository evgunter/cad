---
id: check-9-leaves-its-gap-on-the-record-where-the-sides-answer
kind: issue
title: Check 9 leaves its gap and its undecided sides on the record where the pair of edges is answered past them
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`topo::validate`'s `gaps_apart` (`AtRestRead::RingMeetGap`) and `lines_meet`
read a ring's straight edge against its outer loop's as `profile::seg` read a
sketch's segments before PR 11024. The gap goes through `decide`: not shown
apart, its undecided reading stays on the node though the four sides answer,
and its sign turns as two edges draw level with nothing meeting. A side left
undecided stays too where the other edge's two sides separate the pair.

So over a box, a face whose hole draws level with its outline splits or is
refused as a flip where every member is one valid body. **Not seen in a
document**: 32 extruded sketches driven over ±1e-3, holes level with a wall
among them, certify whole and none stops there. What brings a body to check 9
over a box was not traced.

**Done** when the pair is one question whose record is its answer, the gap one
of its one-sided tests (`profile::validate`'s `judge_pair` and `seg`'s `Screen`
are the shape), with a row that is red without it.
