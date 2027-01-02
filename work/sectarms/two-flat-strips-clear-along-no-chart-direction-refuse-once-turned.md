---
id: two-flat-strips-clear-along-no-chart-direction-refuse-once-turned
kind: issue
title: Two flat strips clear of one another along none of their charts' directions read as drawn and refuse once turned
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-low-angle-pairs-arc-certifies-as-drawn-and-escalates-once-turned]
---

Two spline walls are held apart along the world's axes and along each wall's
own normal and tangent (`crates/geom-brep/src/ssi/own_frames.rs`). A pair that
stands clear along another direction alone is cleared in cells of the gap's
size, and where that direction is one of the world's as drawn, a turn takes it
away. `[tolerance.residuals]` asks that a rigid motion moves an answer by
rounding alone.

The pair of `walls_apart_along_an_axis_of_the_worlds_are_cleared_in_one_cell`
(`crates/geom-brep/src/pair_section/spline_pair/turned_rows.rs`): two flat
strips side by side in one plane, 10 m by 0.1 m, their charts at 45° across
them. At 1e-9, `Section::all`, turned 0.7 rad about (0.3, −0.5, 0.81):

| gap | as drawn | turned |
|---|---|---|
| 0.5 mm | 1 cell | 173,313 cells of 200,000 |
| 0.3 mm | 1 cell | refuses `PairBoundaryUnresolved { cause: Budget }`, 56 s |

Main before PR 11574 refuses the turned pair at 0.5 mm too. The refusal is
typed. The shape is rare: a wall long against its width, with its chart askew.

## Where to look

*By reading, not traced.* The strips are clear along the normal to their long
sides in their plane, which no chart direction is. The long direction of a
wall's own control points would give it, and turns with the wall.

## Done when

The pair takes about as many cells turned as drawn, at both gaps, and the *Not
yet* on `crates/geom-brep/README.md` (C3) is taken out.
