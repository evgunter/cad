---
id: a-crossing-read-of-two-edges-answers-wrongly-where-their-vertices-rounding-is-divided-by-a-small-sine
kind: issue
title: The census decides an edge pair's crossing wrongly far out, where its vertices' own rounding is divided by a small sine that no charge carries
status: closed
opened: 2026-12-23
closed: 2026-12-25
pr: 11045
branch: censusread/small-sine
priority: P1
cost: H
---

Found by the second review of PR 10137 (`review/readers-2`, `r1`), on the
base as much as on the head: main has it.

**What is there.** `census.rs`'s `ee_lines_closest` divides by `s`, the sine
of the angle between two edges' lines, and charges the rounding of its own
arithmetic, counted by lengths. The vertices themselves are rounded where
they lie, `u·|p|` each, and nothing charges that: over `s` it moves a reach
past the band.

**Measured**, at `f64`: a T contact, one edge starting on the interior of
another, edges of 1 mm to 1 m, angles down to thirty bands over the shorter
length; 6,000 pairs a line, each vertex rounded where it lies. "Wrong" is a
crossing decided where there is none.

| ε | distance from the origin | decided wrongly on the chords |
|---|---|---|
| 1e-9 | 900 m | 47 |
| 1e-12 | 100 m | 293 |

The rows are the reviewer's probe, which nothing on main re-takes.

**A direction's rounding turns the answer there too.** Another review
(`review/readers-1`, `rv_base_against_head_crossings`, ε 1e-9) read the same two
edges twice, along their chords and along directions that join their vertices to
rounding, over 400,000 pairs. Crossings decided oppositely by the two:

| angle between the edges | decided oppositely | where |
|---|---|---|
| 1e-4 rad and more | 0 | |
| 1e-5 to 1e-3 rad, edges of 1 cm and more | 47 | all 600 m or 1000 m out |
| 1e-7 to 1e-5 rad, edges of 1 m and more | 665 | from 30 m out |

Hundreds of them stood clear of every threshold. PR 10137 reads an edge on one
line at `f64`, its chord, and so chooses between no two.

**What would close it.** This is `[simple.conditioned]`'s gap: a sine that can
vanish. The reading is to be posed so that the angle is not divided by, or to
say that the pair is undecided where the vertices' places cannot tell. A
charge for something else that happens to hide it (PR 10137 first charged
every end both edges' miss, and turned some of these into escalations) is not
the cure.

## 2026-12-25: closed (`censusread/small-sine`)

**The chain asks no place along an edge.** `crossing_run` (`census.rs`) reads
each end's distance from the other's line, each edge's least distance from it,
and, where those leave the pair undecided, how far one lies past the other's
end. None divides by the angle, so none moves further than the vertices do. An
end within the zero of the other's line takes the crossing, as it does in the
curve-pair table.

**The table was wrong too**, which this row did not say: of a T contact it
called about one in twenty a crossing at ε = 1e-12, at `f64`, from a metre out.
Its rule that a crossing joined to an end by a run on the other line is that
end's (C5) read the run on a plane through both lines, whose normal is a
quotient by the sine. `run_on_curve` reads a line's run on a line at its two
ends instead.

The T contacts of the table above, redrawn: 6,000 a line, at `f64`, crossings
decided.

| ε | out | chain, before | after | table, before | after |
|---|---|---|---|---|---|
| 1e-9 | 900 m | 6 | 0 | 0 | 0 |
| 1e-12 | 1 m | 33 | 0 | 302 | 0 |
| 1e-12 | 100 m | 481 | 0 | 303 | 0 |
| 1e-12 | 900 m | 778 | 0 | 299 | 0 |

Kept by `segment_fuzz::the_ends_places_decide_a_crossing_across_the_box` and
`segment_fuzz::a_t_contact_at_a_small_angle_is_no_crossing`.

The same shape elsewhere: a chart region's outline crossings
(`work/charttail/a-chart-region-crossing-is-placed-by-a-quotient-by-the-segments-sine.md`),
and a ray's edge pass, which still divides
(`work/oneround/a-quotient-by-a-decided-sine-rounds-past-the-floor-on-the-definite-arm.md`).
