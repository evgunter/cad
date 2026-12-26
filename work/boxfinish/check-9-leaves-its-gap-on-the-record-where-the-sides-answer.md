---
id: check-9-leaves-its-gap-on-the-record-where-the-sides-answer
kind: issue
title: Check 9 leaves its gap and its undecided sides on the record where the pair of edges is answered past them
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
pr: 11199
---

`topo::validate`'s `gaps_apart` (`AtRestRead::RingMeetGap`) and `lines_meet`
read a ring's straight edge against its outer loop's as `profile::seg` read a
sketch's segments before PR 11024. The gap goes through `decide`: not shown
apart, its undecided reading stays on the node though the four sides answer,
and its sign turns as two edges draw level with nothing meeting. A side left
undecided stays too where the other edge's two sides separate the pair.

So over a box, a face whose hole draws level with its outline splits or is
refused as a flip where every member is one valid body.

**It asks this only of a body that something takes.** Over a box a body is
built to tier 2, and the operation that takes it finishes its tier 3, logged
(`AtRestBody`'s doc). A document that ends at an extrusion never runs check 9
over the box, so 32 extruded sketches that certified whole say nothing of it.

**Documents that it stops**, each a sketch extruded 1 m with its lower half cut
off by a slab, `s = 0 ± 1e-3`, and building at `f64` at both ends, the quarters
and the middle:

- **An L with a round hole whose top draws level with the shelf**: corners
  `(0,0) (5,0) (5,2) (4,2) (4,3) (0,3)`, the hole of radius 0.4 about
  `(1, 1.6 + s)`. No leaf certifies, and what flips is
  `AtRestRead::RingMeetReach`, the line and arc pair's first reading (whether
  the circle reaches the line at all): the shelf's line touches the circle at
  `s = 0`, 3 m from the shelf. It has the gap's shape and is part of this row.
- **The same L with a square hole whose side draws level with the wall**:
  `(3+s,1) (4+s,1) (4+s,1.5) (3+s,1.5)`. `AtRestRead::RingMeetGap` stays
  undecided on 24 readings, beside `geom::CarrierRead::On` on 28, which is what
  its leaves are refused on. So curing the gap alone does not certify it.

**Done** when the pair is one question whose record is its answer, the gap
and the reach among its one-sided tests (`profile::validate`'s `judge_pair` and `seg`'s `Screen`
are the shape), with a row that is red without it.
