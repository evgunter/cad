---
id: the-injective-chart-reads-an-enclosure-against-a-cells-side-three-ways
kind: unit
title: The injective chart reads an enclosure against a cell's side three ways, and its last ulp slacks go
status: closed
opened: 2026-12-18
priority: P1
cost: H
design: true
refs: [9588, 9030]
branch: oneround/corner-readings
parent: the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps
closed: 2026-12-27
pr: 9588
---


This unit builds the outcome of the corner fork, which is `[ev]` PR 9588. It merges only after Ev answers that PR. The design question is the parent row's C1 and C2: what the injective chart's touch, reach and cover read at a corner, and how a cell's overlap with a periodic face's extent reads a whole-turn window, with no ulp slack.

## What it builds

1. **One comparison.** A chart value held as an enclosure is compared with a cell's exact side three ways: certainly before it, certainly past it, or holding it. "Holding" is read as being at the side.
   - `few_ulps` leaves `corner_cut`, `line_on_side`, `vacuous`'s touch, `present_chart_in`'s cell past a line and the zero-width guard.
   - `inward` leaves `covered` and `meets`.
   - `chart_slack` leaves `sheets`.
2. **A span along a line** is one type with two enclosed ends, and it has two readings: certain (the reach) and possible (the cover). The outward `f64` pairs go: `along`'s hull, `sheets`' copies, `Extent` and `Sheet::Copy`.
3. **Two types.** An enclosure of one value (a stored line, a joint off the chart's singular set) offers the equality reading. A hull of many values (a posed line, a joint at a pole) does not.
4. **Ends as enclosures.**
   - A joint is still read as the one enclosure of PR 7991/8821's row. The module doc lists the width that equality concedes at a joint under the joint concession (`4ε` in metres), not under rounding.
   - The face extent's ends are carried as enclosures, from `clearance::extent_of`, `face_extent` and `Sheet::Copy`. The prototype's stand-in, which matches bounds against lines and joints, does not land.
5. **The window.** The canonical turn starts at `0`, not at `0.0.next_down()`. Its end stays as `turn_from` makes it: the start moved on by a turn's enclosure. The turn count is the P3 row `a-value-moved-by-whole-turns-is-a-count-and-its-stored-value`, not this unit.
6. **Pins re-stated.** Two `Interval` refusals of valid bodies now embed: the notched half donut `T − P` as built, and the bar `T ∪ P` mirrored. Their pins are re-stated, and so are the tracker rows they cite (EMBEDSMOOTH's tie row and `work/sectcone/the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps.md`).

## Measured by the designers, to re-measure

All eight class-1 and class-2 bodies embed at `f64` with every slack deleted, and `sweep`'s fast set passes (2,952 of 2,952).

Not yet run:
- ε 1e-6 and 1e-12;
- `topo`'s unit rows, `editor-core` and `step-import`;
- the posed sphere readings;
- the `Interval` poses after each row's first pin;
- whether ulp-wide cells always certify.

A newly refusing class goes to Ev only where it would refuse geometry someone is likely to write naturally (PR 8299).
