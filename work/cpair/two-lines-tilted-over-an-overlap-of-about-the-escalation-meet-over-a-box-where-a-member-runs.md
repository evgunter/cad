---
id: two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs
kind: issue
title: Two lines tilted over an overlap of about the escalation: a box says that they cross where a member says that they run, and the two orders part
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 11235, whose two readers of the overlap leave it
as it was: main cd0996b5fc7 answers the same.

## What is wrong

Three readers in `crates/geom-brep/src/curve_pair/pose.rs` ask how long two
lines overlap. `beside` and `run_left_open` measure it along the first line
alone, and `Laid::length` along both. Where the lines tilt the two lengths
part, by up to about 0.07 ε where the overlap is 10 ε, so near the escalation
the readers and the two orders part too.

**A box against its member.** `beside` drops an overlap that the box leaves
undecided without a record, and the pair goes on to the tilt, which answers a
crossing. The member reads the overlap past the band and both offsets zero: a
run. The box's answer is the wrong one of the two. The boxes traced carry an
open `MeetRead::Same`, which stops no reader behind
`crates/topo/src/census/curved.rs`'s `meet_unlogged`: it drops the escalations
of a pair that decides.

**One order against the other**, at a point: the same reading, less than 10 ε
along the first line and more along the second.

**Measured** (`meet`, 20,000 drawn pairs with overlaps of 8 to 12 ε, at ε 1e-9
and at 1.37e-12): 106 and 147 answers of a box against a member, 135 and 128
between the orders. Twelve of the first and twelve of the second were traced
by their logs, and all are as said above.

## The poses

In the plane at ε 1e-9: the first line from the origin along `+x` for 1 m, the
second from `(b0, off)` at angle `tilt` for `lb`.

- Box against member: `b0` 0.49999999495074976, `off` -6.065953415215277e-10,
  `tilt` 0.08957447986858869, `lb` 1.0098500474507367e-8, the first's start
  boxed by ± 0.1388 ε. The box crosses; the member at -0.1388 ε runs.
- The orders: `b0` 0.9999999898132659, `off` 5.352621274951981e-10, `tilt`
  -0.11757469001455442, `lb` 1.0040392509174831e-8, the first's stop at
  1 m - 0.07832 ε. The first order crosses, the second runs.

## What a body can hold

No body was found where a box answers (1e-9, `Sym<Interval>`): an edge of 10 ε
or less is refused its description, one of 10.01 to 10.1 ε leaves its loop's
self-meeting undecided, and the union and the intersection of two blocks whose
edges pass each other by 8 to 40 ε at a tilt of 0.04 or 0.095 are refused in
all 160 poses, over the box and at each member. That is a search and not a
proof. Lofts and the STEP importer ask `meet` too, and were not tried.

## Where a cure starts

One measure for the three. They have to move together: with `run_left_open`
alone on `Laid::length`, a box can be past the escalation along the second
line at every member while `beside` left the first undecided. Nothing is then
open, the pose is a crossing, and the caller reads "no run" with no doubt
beside it. And `beside` has to leave a record where it passes over a reading
that is open. The length from above is already charged for how far the two can
part (`Laid::length`), which is what keeps a box's "no run" true there.
