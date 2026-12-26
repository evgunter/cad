---
id: a-chart-region-crossing-is-placed-by-a-quotient-by-the-segments-sine
kind: issue
title: chart_region decides whether two outline segments cross from quotients by their determinant, so at a small angle a touch at a segment's end reads a crossing or a miss
status: open
opened: 2026-12-25
priority: P1
cost: M
---


Found by the sweep of
`a-crossing-read-of-two-edges-answers-wrongly-where-their-vertices-rounding-is-divided-by-a-small-sine`
(CENSUSREAD), which is the same shape in the census's edge pairs.

## What

`crates/topo/src/chart_region.rs`, `proper_crossings`, its transverse lane:
where `ChartRegionRead::Parallel` reads the determinant `r × s` past the band
over the shorter segment, `Line2::meet` divides by it, and
`ChartRegionRead::CrossSpan` decides the four clearances `t·|r|`,
`(1 − t)·|r|`, `u·|s|`, `(1 − u)·|s|`. The ends' own rounding, `u·C` each at
a distance `C` out, moves a clearance by about `u·C / sin φ`, which nothing
charges, and past a small angle that is past the band.

## Measured

The lane's arithmetic copied to a script at `f64`, not run through the crate:
a T contact, `a` starting on `b`'s interior to rounding, segments of 1 mm to
1 m, angles down to thirty bands over the shorter length, 20,000 pairs a line.
The right answer is a touch.

| ε | out | read a crossing | read apart | undecided |
|---|---|---|---|---|
| 1e-6 | 900 m | 0 | 0 | 0 |
| 1e-9 | 30 m | 0 | 0 | 13 |
| 1e-9 | 900 m | 39 | 27 | 652 |
| 1e-12 | 1 m | 2085 | 2060 | 2535 |
| 1e-12 | 100 m | 4820 | 4888 | 2668 |

**Not traced:** what a wrong answer here does to the region's area or to
`TouchingBoundary`. The two answers place the crossing within the band of the
outline either way, so the area may be right all the same.

## What would close it

Read the ends' distances from the other's line and divide by nothing: ends
past the band on opposite sides both ways are a crossing, an end within the
zero is a touch or, past the segment, none. `census.rs` `crossing_run` and
`crates/profile/src/seg.rs` `line_line` are two readers of that shape. The
crossing's parameters are then formed only once the crossing is decided.

## Read 2026-12-26 (nothing run)

The "Not traced" question, what a wrong answer does to the region's area
(`crates/topo/src/chart_region.rs`):

- `proper_crossings` is called by `walked_area` alone, and in `shared_area`
  that reading can answer only `PositiveArea` or refuse. `Empty` comes from
  `matched_area` and `outlines_area`, so a wrong crossing or miss here cannot
  give a false `Empty`.
- The walk runs after those two, and not at all where `outlines_area` has
  reported `Touching`. So a plain touch from outside reaches this code only
  where that reading did not show it.
- One wrong crossing or miss makes the count odd, and `intersection_pieces`
  refuses an odd count `Corrupt`. An error in two pairs keeps it even; the
  walk then cuts out a piece whose mean width `shared_width` must still find
  past the band, so a sliver within the band refuses there.
- Likely, then, the usual harm is a refusal (`Corrupt` or `Escalated`) of a
  pair that should decide. A false `PositiveArea` was not ruled out for the
  case of no crossings left, where `walked_area` goes by `polygon_relation`'s
  first definite vertex.

Next step: a pose with one T contact at a small angle on a true overlap, to
see whether `Corrupt` comes out of `chart_region_overlap`.
