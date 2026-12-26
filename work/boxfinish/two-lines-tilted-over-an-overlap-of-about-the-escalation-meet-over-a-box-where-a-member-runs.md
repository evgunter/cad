---
id: two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs
kind: issue
title: Two lines tilted over an overlap of about the escalation: a box says that they cross where a member says that they run, and the two orders part
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-meeting-over-a-box-decides-no-run-where-a-member-shares-one]
---

Found by the review of PR 11235, whose two readers of the overlap leave it
as it was: main cd0996b5fc7 answers the same.

## What is wrong

Two faults, and a cure of one leaves the other.

**1. An open reading is passed over and answered past.** `beside`
(`crates/geom-brep/src/curve_pair/pose.rs`) drops an overlap that the box
leaves undecided, with no record of it, and the pair goes on to the tilt, which
answers a crossing. The member reads the overlap past the band and both offsets
zero: a run. The box's answer is the wrong one of the two. This is so whatever
the lengths are; near the escalation is where a small box leaves the overlap
open.

**2. The overlap is measured along the first line alone**, there and in
`run_left_open`, so the answer hangs on which edge comes first. Where the lines
tilt their two lengths part, by up to about 0.07 ε where the overlap is 10 ε.
At a point, one order reads less than 10 ε and crosses, and the other reads
more and runs.

**Measured** (`meet`, 20,000 drawn pairs with overlaps of 8 to 12 ε, at ε 1e-9
and at 1.37e-12): 106 and 147 answers of a box against a member, 135 and 128
between the orders. Twelve of the first and twelve of the second were traced
by their logs, and all are as said above. The boxes traced were all short of
the escalation at some member and past it at another.

## The poses

In the plane at ε 1e-9: the first line from the origin along `+x` for 1 m, the
second from `(b0, off)` at angle `tilt` for `lb`.

- Box against member: `b0` 0.49999999495074976, `off` -6.065953415215277e-10,
  `tilt` 0.08957447986858869, `lb` 1.0098500474507367e-8, the first's start
  boxed by ± 0.1388 ε. The box crosses; the member at -0.1388 ε runs.
- The orders: `b0` 0.9999999898132659, `off` 5.352621274951981e-10, `tilt`
  -0.11757469001455442, `lb` 1.0040392509174831e-8, the first's stop at
  1 m - 0.07832 ε. The first order crosses, the second runs.

## An open escalation is no protection at `topo`'s door

Each of the boxes traced carries an open `MeetRead::Same`. `meet_unlogged`
(`crates/topo/src/census/curved.rs`, ledger row F54) drops the escalations of a
pair that `meet` decides, as superseded by its decision. By reading, that is
sound where the decision holds for every member of the box, and two routes of
`line_line` do not see to it:

- `beside`'s overlap, above, which is not even logged;
- an offset left open at an end of the overlap, which the tilt's crossing
  passes over (`held.passed()`):
  `a-meeting-over-a-box-decides-no-run-where-a-member-shares-one`. It needs no
  short edge: 33 m and 13 mm long from one corner, the far end 0.9 ε off, is
  one meeting over a box and a run at each member it was compared with.

So F54 is no third fault. It is right about a decision that holds, and it is
what makes these two reach a caller as clean. The other pairs that `meet`
decides were not read for the same.

## What a body can hold

No body was found where a box answers and a member answers otherwise. The
search: extruded polygons and their booleans, over `Sym<Interval>`, at the one
ε 1e-9.

- An edge of 10 ε or less is refused its description, and one of 10.01 to
  10.1 ε leaves its loop's self-meeting undecided.
- The union and the intersection of two blocks whose edges pass each other by
  8 to 40 ε at a tilt of 0.04 or 0.095: refused in all 160 poses, over the box
  and at each member.
- Edges of 13 mm and up that lie within 0.9 ε of another, in one loop, and in
  the union, the intersection and the difference of a block and one that rests
  on it so: 112 poses. The box answers in 18, and there each member does. A
  loop so folded is refused over the box too, by the vertex that lies on the
  other edge.

That is a search and not a proof. Lofts and the STEP importer ask `meet` too,
and were not tried.

## Where a cure starts

One measure for the three. They have to move together: with `run_left_open`
alone on `Laid::length`, a box can be past the escalation along the second
line at every member while `beside` left the first undecided. Nothing is then
open, the pose is a crossing, and the caller reads "no run" with no doubt
beside it. And `beside` has to leave a record where it passes over a reading
that is open.

`Laid::length` charges the length from above for how far the two lengths can
part. No pose was found where an answer rests on that charge: without it the
overlap's ends still refuse the box (`Found::finish`), and it costs a few
refusals. One measure for the three should say whether it needs the charge.
