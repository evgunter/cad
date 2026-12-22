---
id: the-gap-between-two-rays-is-dropped-where-their-points-read-equal-so-a-box-decides-a-corner-twice
kind: issue
title: extent::Origin::gap_to drops the gap where two rays' points read equal, so f64 decides a side once where a box decides it off its gap twice
status: dispatched
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/a-corners-gap-asks-alike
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
