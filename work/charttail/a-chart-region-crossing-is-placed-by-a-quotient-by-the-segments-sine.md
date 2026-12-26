---
id: a-chart-region-crossing-is-placed-by-a-quotient-by-the-segments-sine
kind: issue
title: chart_region decides whether two outline segments cross from quotients by their determinant, so at a small angle a touch at a segment's end reads a crossing or a miss
status: open
opened: 2026-12-25
priority: P1
cost: M
design: true
branch: charttail/crossing-by-its-ends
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

## 2026-12-26: built, and stopped at a fork (cross-program sitting)

**Built** on `charttail/crossing-by-its-ends` (not merged, no PR):
`proper_crossings`' transverse lane reads a pair by its ends, as
`census.rs` `crossing_run` does (`ends_meeting`, rows
`ChartRegionRead::EndSide`, `EndAlong`, `Beside`, which replace
`CrossSpan`). Each end's signed distance from the other's line: both of
one segment's ends past the band on one side are apart. An end within the
zero, read along the other from either end: between them a touch, past
one nothing. Every end past the band on opposite sides both ways is a
crossing, and only then are `t`, `u` formed. Where a side is in the band,
how far one lies past the other's end. Apart or a touch answers past a
reading in the band (`Answering::Any`; the two exclude each other).

**The row's table, redrawn through the crate**
(`chart_region/crossing_rows.rs`,
`a_t_contact_at_a_small_angle_is_a_touch`): 3,000 T contacts a line, each
read at `f64` and `Interval` in both orders (12,000 readings), seed
`0x5eed0001`, effort 50. Main, then the branch:

| ε | out | crossing | apart | undecided | some walks cross |
|---|---|---|---|---|---|
| 1e-6 | 900 m | 0 → 0 | 0 → 0 | 20 → 20 | 0 → 0 |
| 1e-9 | 30 m | 0 → 0 | 0 → 0 | 0 → 0 | 0 → 0 |
| 1e-9 | 900 m | 24 → 0 | 16 → 0 | 292 → 0 | 0 → 0 |
| 1e-12 | 1 m | 660 → 0 | 584 → 0 | 2587 → 0 | 14 → 0 |
| 1e-12 | 100 m | 2700 → 0 | 2728 → 0 | 1674 → 0 | 0 → 0 |

The 20 left at 1e-6 start within the band of `b`'s end. "Some walks
cross" is main reading one pair as crossing in some of the four walks of
its two two-vertex outlines and not in others.

**What it costs.** The census's rule, ported, also refuses what main
decides on the crossing's distance from an end *along* a segment where an
end's distance *across* the other's line is in the band: at a small angle
that is the across distance over the sine. On random pairs
(`the_ends_places_decide_a_crossing_across_the_box`'s draw, 6,000 readings
a line, one order, exact arithmetic for the truth): main's decided
crossings of segments that do cross, an end `ε` to `Kε` off the other's
line, read undecided 368 to 590 times a line; its decided "apart" of
segments whose nearest end is in the band, 378 to 512. Main's crossings and
misses with an end within `ε` of the other read a touch (470 to 1,700 a
line). No reading on the branch is refuted by the exact ends; on main
about 1 in 4 is, by this measure.

**The fork.** `lane_rows::a_touch_beside_a_crossing_hides_no_area`
(BOXFINISH, `0e2354b11d38`, 2026-12-23) pins `PositiveArea` for an outline
that crosses a block's top and, beside the crossing, has a wide corner
(edges at about 1e-3 rad) within the band of the top, "across the edge a
touch, and along it, as the walk measures, clear of it". That is the
measure this row calls the defect. On the branch the corner 0.5 zeros
outside, and 0.5 and 0.9 zeros inside, reads a touch, so the walk refuses
`TouchingBoundary`; 3 zeros inside reads in the band and refuses
`Escalated`, as `outline_apart` already does there (its `OutlineRead::Side`
is the refusal named); 20 zeros decides. The area is real in all five.
`from_computed_rows::the_interior_witness_enters_as_computed` moves by
three decisions (kept 1652 → 1655), a count. At `241324fe6762` clippy and
the gates are green; `topo`'s lib tests were read to 3,781 of 6,693 (a
50-minute cap, slow set included), red only on these two beside main's own
`offer_rows::every_withdrawn_tolerance_stays_withdrawn`
(`work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`)
and `square_search::the_square_wall_arm_agrees_with_the_traced_section`,
which passes alone. `topo`'s integration tests were not run.

Options:

- **(a) The port as built**: a touch refuses the walk, as the row's
  "the right answer is a touch" says, and BOXFINISH's row is re-pinned to
  refuse at four of its five depths. One reading of two segments in the
  region door, the census's and `outline_apart`'s.
- **(b) A touch is no crossing for the walk**: `Meeting::Touch` passes
  instead of refusing. Tried on the branch: BOXFINISH's row then holds at
  −0.5, 0.5 and 0.9 and still refuses at 3 (in band), and the witness row
  certifies before its witness (kept 1154, opaque 0). Not safe as it
  stands: a boundary that passes through a vertex of the other is then
  missed by both edges beside it, an odd count, and `Corrupt` aborts the
  whole query where `TouchingBoundary` was a refusal in band.
- **(c) Keep the along measure where its rounding is certified**: the
  ends first, then the old clearance where an end is in the band or
  within the zero, at `Interval` as is and at `f64` charged `u·C/sin φ`.
  Keeps all five depths. It is the hand-written charge PR 8299's ruling
  retires elsewhere (ONEROUND's option (a)).
- **(d) Place an end within the band by its own side's sign past its
  rounding**, once per vertex so the two edges beside it agree, and walk
  on. Keeps the five depths; decides inside the band.

The branch's tests that pin the port either way:
`a_t_contact_at_a_small_angle_is_a_touch`,
`a_t_contact_a_quotient_misread_is_a_touch` (nine drawn counterexamples of
main at `f64` and one at any scalar), `a_touch_reads_past_an_end_in_the_band`,
`the_ends_places_decide_a_crossing_across_the_box`; and
`a_line_met_in_band_off_its_edge_leaves_no_escalation` pins the climb.

**Sweep**, for the quotient by a sine read against the band after the
sine is decided (`\.meet(`, `meet_transversal(` across `crates/`):
`profile`'s ray pass and fillet corner
(`work/profile/a-ray-pass-and-a-fillet-corner-decide-an-advance-that-is-a-quotient-by-a-sine.md`);
the clip walk's crossing order on one edge
(`work/charttail/the-clip-walk-orders-two-crossings-on-an-edge-by-quotients-by-their-sines.md`);
ONEROUND's ray edge pass, left to it. `profile` `seg.rs` `line_line` and
`outline_apart`'s `place` already read the ends.
