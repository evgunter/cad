---
id: a-spline-walls-cells-have-no-size-over-a-box
kind: issue
title: over a box no point on or near a spline wall is placed, since the wall's cells have no size there
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11172
priority: P1
cost: E
---

## The finding

`spline_trim::Patch::extent` sized a cell by the `value_channel` of its
control points, which is NaN for an enclosure wider than a point.
`spline_region::carrier_walk` and `none_within` take a cell of no size for
one that cannot be quartered, so both walks stopped at the chart's first
cells. `none_within` read its ball's radius the same way. A refusal each
time, and no wrong answer.

**It was wider than a wall that moves.** A cell's points are divided by
their weights, and at `Interval` that alone leaves nearly every coordinate
wider than a point. So a wall that stands still was not read either: a
point on it, or a millimetre off it, was unsettled, and only one clear of
the whole cell's box was read, as off the carrier.

## The cure

- **PR 11808 sized a cell over its points' enclosures**, by the greatest that a
  member's cell can be. So the walks read a wall over a box. But they stop where a
  cell is small enough, and a member's own cell can be smaller: its walk stops one
  cell sooner, and refuses, where the box's goes on and answers. A box was shown clear
  of a ball over a member that is not shown clear (PR 11172's review, M1, and
  `spline_region::member_rows::a_ball_whose_walk_stops_within_the_box_holds_its_members`,
  red with that size).
- **PR 11172 sizes it by the least** that a member's cell can be
  (`spline_trim::Patch::extent`), so a walk stops where some member's may.
  `none_within` stops by the ball's greatest radius, which it had read as no value over
  a box. The least size falls to nothing where a box is as wide as the cell, so
  neither walk runs on to its cap there.

## What a leaf gains

**`Off`, and `In` at a cell's own centre.** Of 840 boxes about walls that move, 286
were answered with nothing left open, each off the carrier (before main was merged
in). A point read in is mostly read beside hundreds of escalations, at `f64` too
(`a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64`), but a point at the
centre of a quarter is its own foot: 11 of 120 of those read in with nothing open
(the review).

**No driven document gains.** BOXFINISH's four lofts with a block through
their side, united or cut out, driven at ±1e-3, fail alike with the cure
and without: a crossing is not placed on its edge first, and the `f64`
run leaves over a thousand `SplineRegionRead::Carrier` open.
