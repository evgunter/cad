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

- A cell is sized over its points' enclosures, so no member's is larger.
- A cell is also not quartered on once it is within twice its widest
  coordinate's enclosure, since quartering takes it no lower. Without that
  a box as wide as the band ran to the walk's cap of visits.

**Why twice**, over 90 timed readings (two walls, on and off, at `f64`
and over four boxes, ε 1e-9): at 1 they took 71 s and the slowest 11.2 s, at 2 they
took 2.4 s and 0.15 s, and at 4 they took 2.1 s and 0.16 s. All three gave
the same 90 answers. At 4 the draw of boxes answered one fewer.

## What a leaf gains

**`Off`, and not yet `In`.** Of 840 boxes about walls that move, 286 are
answered with nothing left open, where main answered 92 of 420, each of
them off the carrier. A point read in is read beside hundreds of
escalations, at `f64` too
(`a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64`).

**No driven document gains.** BOXFINISH's four lofts with a block through
their side, united or cut out, driven at ±1e-3, fail alike with the cure
and without: a crossing is not placed on its edge first, and the `f64`
run leaves over a thousand `SplineRegionRead::Carrier` open.
