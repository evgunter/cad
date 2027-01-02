---
id: a-loft-cut-by-a-leaning-rod-refuses-its-ring-since-pr-11156
kind: issue
title: A loft cut by a leaning rod built before PR 11156 and refuses RingIslandUnread since
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11975
priority: P0
cost: M
---


Found by IMPORTGATE's survey of bodies written to STEP and read back
(`importgate/survey-round-trips`), which builds them with the public verbs
first. Four cuts that built no longer do.

## The two mains

`0baf723a35c` (PR 11362, the first parent) builds each of them, and
`bd104e0bf97` (PR 11156, "a round hole that grows certifies once cut") refuses
each with

```
cut: Join(BooleanJoin(RingIslandUnread { face, kind: Nurbs }))
```

at `f64`. That is as far as the cause was followed: the merge, and not which of
its readings. Main at `fda858234c6` (2026-12-27)
still refuses all four the same way at ε = 1e-9.

## The pose

In metres, ε = 1e-9:

- **the loft**, degree 1, two circles in level planes: centre
  (0.0028460599, 0.0034689807), radius 0.0154429653 at z = 0, and centre
  (0, 0), radius 0.0116137539 at z = 0.0451733957;
- **the rod**, radius 0.0037407054, length 0.2, from
  (−0.0389499034, 0.0106270868, −0.0957758442) along
  (0.2875739331, 0, 0.9577584419). It goes in through one cap and out through
  the other, and breaks through the loft's side.

| | before PR 11156 (`eb0950bb039`) | after it (`753f9419a53`) |
|---|---|---|
| loft − rod | 2.43911580e-5 ± 6.5e-10 | refused |
| rod − loft | 7.0367225e-6 ± 5.2e-10 | 7.0366055e-6 ± 1.6e-9 |
| loft ∪ rod | 3.31829803e-5 ± 4.1e-9 | refused |
| loft ∩ rod | 1.7551826e-6 ± 1.8e-10 | refused |

Volumes in m³. The old answers agree with each other: the cut and the common
part make up the loft (2.6146425e-5 ± 1.5e-9). At ε = 1e-6 all four refuse on
both, for an undecided coincidence.

## The other three

- **A loft of three rectangles, degree 2, and a rod**, all four operations, at
  ε = 1e-9 and 1e-6. The rectangles, as (x from, x to, y from, y to) at z:
  (−0.0087249470, 0.0132608124, −0.0132873392, 0.0242329289) at 0;
  (−0.0194675713, 0.0282120848, −0.0071699362, 0.0203721681) at 0.0291485656;
  (−0.0136835568, 0.0225323904, −0.0074791212, 0.0157470381) at 0.0530256362.
  The rod has radius 0.0044226964 about (−0.0030829826, 0.0102367245), from
  z = −0.0028312667 to 0.1, and is then moved to the origin
  (−0.0033277959, 0.0091994659, −0.0016788319) with x along
  (−0.3094227035, 0.6540435144, 0.6902786915) and z along
  (0.0999059580, −0.6995259889, 0.7075889982). The old cut is
  6.0736798e-5 ± 2.0e-9 and the old common part 1.4999565e-6 ± 8.0e-10, of a
  loft of 6.2236698e-5.
- **A bored loft of three circles, degree 2, and a bent pipe**, all four
  operations, at ε = 1e-9 and 1e-6. This is `pair-sweep` 50 of the survey, seed 1.
- **`pair-sweep` 2 of seed 2**, at ε = 1e-9; only the cut was asked. At
  ε = 1e-6 nothing was lost there.

`SURVEY_SEED`, `SURVEY_FAMILY=pair-sweep`, `SURVEY_ONLY` and `SURVEY_N` (60 for
seed 1, 40 for seed 2) name one to `survey_round_trips`, a test
that commit 12cff1c1a54 of that branch holds.

## One went the other way

`pair-sweep` 36 of seed 2 refused `RingIslandUnread` on `0baf723a35c` and builds
on `bd104e0bf97`, at ε = 1e-9. So the refusal was there before, and the merge
changed which bodies meet it: one gained and four lost, of 2,600 drawn.

## Priority

P0: a plain cut that built is refused. No wrong body is made. PR 11156 says of
an aim that a spline wall offers no path to that no row pins it, "since none
builds such a wall"; whether that is what these meet is the first thing to look
at.

## What it was, and what reads it

**The re-homing, and not the winding.** The join walls off a piece of the
loft's wall while a ring still waits, and `path_ring_side` asks on which side
the ring lies, by the arcs of the piece's loop. The loop holds the loft's own
cap rim, a circle described on the cap's plane, and a spline wall's reader took
no edge but a section of the wall. PR 11156 changed which piece is walled off
while a ring waits. The refusal was there before it: over every start and
direction of the join's list the default sketch's `loft − rod` refused in 8
orders of 19 and built in 11, and the rod's seam turned about did as much. So
no order is the cure.

`CertifiedArc::of_side` (`crates/topo/src/ring_path.rs`) takes an edge that lies
on the wall by what the body records of it: its description, as a section of
the wall or in the wall's own chart, or the side's own chart row. Every operation then builds in every order, with the same
cells and volumes that add up. The three-rectangle loft, `pair-sweep` 50 of
seed 1 and `pair-sweep` 2 of seed 2 build too.
