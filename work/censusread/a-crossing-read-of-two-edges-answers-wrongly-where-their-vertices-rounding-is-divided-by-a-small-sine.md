---
id: a-crossing-read-of-two-edges-answers-wrongly-where-their-vertices-rounding-is-divided-by-a-small-sine
kind: issue
title: The census decides an edge pair's crossing wrongly far out, where its vertices' own rounding is divided by a small sine that no charge carries
status: open
opened: 2026-12-23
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

**What would close it.** This is `[simple.conditioned]`'s gap: a sine that can
vanish. The reading is to be posed so that the angle is not divided by, or to
say that the pair is undecided where the vertices' places cannot tell. A
charge for something else that happens to hide it (PR 10137 first charged
every end both edges' miss, and turned some of these into escalations) is not
the cure.
