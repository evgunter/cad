---
id: the-gap-between-two-rays-is-dropped-where-their-points-read-equal-so-a-box-decides-a-corner-twice
kind: issue
title: extent::Origin::gap_to drops the gap where two rays' points read equal, so f64 decides a side once where a box decides it off its gap twice
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/a-corners-gap-asks-alike
pr: 9853
closed: 2026-12-23
---

Found by the chart-region-tilt unit's sweep (PR 9751). Read from the code,
not measured on a document.

`geom_brep::extent`'s `Origin::gap_to` hands no gap where the two rays'
points read equal (`same_point`), and `read_off` then decides once; with a
gap it decides `m - gap` and `m + gap`. Two points computed two ways can be
one double at `f64` and two enclosures over a box, so `f64` logs one
decision where the box logs two. `EdgeReach::placed_at` had the same gate
and lost it in PR 9751, which counts there on structure: a placed reach is
read at both bounds. The bolted document does not meet this one: both sides
of its corners leave one stored point.

`EdgeReach::of_edge`'s `same_point` (whether an end is the vertex) chooses
a chord and no count of decisions, and `CornerArm::of`'s asserts.

**What done is.** The gap carried by where the two sides' points come from,
not by what they read, and a row that logs a corner alike at `f64` and over
a box. Carrying it always would double every corner reading, so the cost is
to be measured first.

**Check it before the switch's deletion**
(`delete-the-box-scalar-sweep-leaf-switch`): it parts the lanes the way
`placed_at` did, once every `⊔`'s census runs at both.

## Built (PR 9853)

- A gap is read across: a reading off its point by up to a gap goes
  through `geom_core::k_stats::decide_across`, whose record depends on the
  sign it answers and never on what the gap reads.
- The gap comes from where the points come from. A corner's own two sides
  leave one point by construction (one stored vertex, or one foot) and
  carry none; every other pair carries it, though the two points read
  equal, since two enclosures that read equal are not one point.
- Measured on the deletion's tree (700b45667e), `kitchen_sink`, one
  variable at a time over ±ε/16: 13 of 37 parted there and certify on
  main; with this change 7 certify in one leaf. The other six (mint
  ordinals 22, 53, 77, 163, 165, 231) part on `curve_carrier_gap` against
  `curve_carrier_clear`, a foot's abandoned reading left on the record,
  which has its own lane.
- Seven more (1, 19, 25, 41, 43, 62, 161) are undecided there on
  `curve_carrier_gap` and decide on a narrower leaf. 19, 25, 41, 43 and 62
  then certify; 1 and 161 still part.

## Closed

PR 9853. A corner logs alike at `f64`, `Interval` and `Sym<Interval>` where
its two points differ only in how they were computed, and the reported case
(`kitchen_sink`, mint ordinal 21) certifies in one leaf on a scratch merge
with the deletion's branch. The wide boxes at 1e-5 and 1e-4 and the tour's
pins read the same with and without it. What it leaves:
`a-third-side-at-a-corners-own-point-is-read-across-that-points-distance-from-itself` (P3).
