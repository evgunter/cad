---
id: two-walls-of-a-loft-beside-a-walls-point-refuse-departure
kind: issue
title: Where a loft's wall comes to a point, the two walls either side of a strut to that point refuse Departure beside it, so valid lofts are refused
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding]
---

## Finding

**The gate would lose bodies that main builds.** A loft from a section of four
corners to one of three has a wall that comes to a point. Main's finish passes it,
and main's `clearance::embedded` refuses it, as the gate's finish does.

The body is that of `crates/sweep/tests/a_seam_that_turns_is_two_edges.rs`: the
square (0,0), (2,0), (2,2), (0,2) under a triangle a unit up, (0.5, 1), (1.5, y),
(1.5, 2), the square's first side going to the triangle's first corner. Main
`8553ed12b5b`, `f64`, ε 1e-9:

| y | seams that turn | refused |
|---|---|---|
| 1.5 | none | 3v1/4v1 (5,592 splits, 8 s) and 3v1/6v1 (5,221, 6 s) |
| 1.2 | none | the same two (10,240 and 5,221) |
| 0 | one | the same two (6,854 and 5,223), with the turn cured |

`3v1` is the wall that comes to a point, and the other two are its neighbours. Each
refusal is `Uncertified`, `Departure`, at the edge that the two share, at the
depth floor. **No turn is needed for it.**

Tests that build such a body, and that the gate would turn red:
`a_strut_to_a_walls_point_turns_flat_and_refuses_a_fold_and_a_pinch` and
`a_turn_that_is_not_told_stays_whole_within_the_band_alone`. The second has a wall
under a band wide besides, and spends the pair budget: whether it is this cause
alone was not traced.

## What is known of the cause

In 3v1/6v1 at y = 1.5, the last 1,472 of 1,500 pairs asked are alike. The cell of
`3v1` is beside the point and off the shared edge, presented with no zero. The
wall narrows to nothing at its point, so there the cell is within the band of the
edge: 6e-5 of the wall's width off it, 6e-5 of the height below the point, is some
4e-9 m. The edge's graph signs the neighbour, and reads that cell's distance, which
is in the band. Smaller cells there are nearer still.

A cell beside a shared edge is meant to be read as one grown to the edge
(`injective::strip`). That pair is grown and not parted: why was not traced.

## Not this row

- `embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`
  (closed) is a wall against itself.
- `embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`
  is a pair that `f64` holds.
- `embedsmooth/the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`
  is about a rim's class, which the finish asks for.
