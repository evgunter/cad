---
id: a-flat-on-a-ball-with-a-round-hole-refuses-unless-the-seam-runs-through-the-flat
kind: issue
title: A flat milled on a ball that has a round hole off its centre refuses, unless the ball's seam runs through the flat
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
cost: M
branch: borders/ring-through-a-wall
---



## What a user meets

A ball drilled with a round hole whose axis misses the ball's centre, less a flat
milled anywhere clear of the hole. It refuses unless the ball's seam happens to run through the flat:

> the Boolean cannot be sure whether one lies inside the other (a boundary edge
> of the sphere face is not a circle)

A square hole in the same place builds, and so does a round one aimed at the
centre.

P1: a usual cut on a usual part, but it refuses loudly, and a hole aimed at the centre
builds.

## Measured

By the review of PR 11398 (`roundhole` of
`review-probes/ball-wedge-11306/gen12.py`, on the branch
`doors/lists-keep-their-entries-review`), on main and on that PR alike.
`f64`, the default ε: a ball of radius 1, a radial peg of radius 0.05 at height
0.2, 100 degrees round from the flat, and a flat 0.95 from the centre.

Every op answers alike, on that PR (azimuth of the flat from the seam):

| Peg | 0, 5, 15 | 40, 60, 180, 300 |
|---|---|---|
| radius 0.05 or 0.2, axis 0.2 above the centre | builds | refuses |
| radius 0.05 or 0.2, axis through the centre | builds | builds |

## The cause

The flat's circle crosses no edge, so the ball is cut along the meridian through
the circle's middle (`apply_cut_ins`, `crates/topo/src/boolean/ops.rs`). It reads
where the face's boundary meets that meridian, edge by edge, and reads circles
alone. A round hole whose axis misses the ball's centre meets the ball in no
circle, so the cut is refused, however far from the meridian the hole stands.

## Done when

It builds, at least where the hole's edge is certified clear of the meridian,
with the volumes of the same cut turned onto the seam.

## PR 11525 cures it (SECTARMS, 2026-12-29)

Merged in scratch over PR 12090, it builds every pose of the table above, at the row's pole and ε, with one volume
for each operation. What it leaves refused at other poles is in `work/splitdoor/log.md`, 2026-12-29.

## Done (2026-12-29)

An edge of any other carrier is no hit where the region it can occupy, its
certified cover, is clear of the cut's half-meridian
(`interior_cuts::clear_of_meridian`). So the table builds, and so do holes before
and past the flat, two at once, one that stops in the ball, one through it, one
askew, one that tapers, and one across the seam. Rows: `sweep`'s
`a_flat_on_a_ball_leaves_its_round_holes_alone`,
`a_flat_on_a_ball_bored_through_leaves_both_rims` and
`a_flat_on_a_ball_with_a_tapered_hole_leaves_it`.

A round hole that the meridian runs into still refuses, as a square one there
does: `a-flat-across-the-mouth-of-a-balls-hole-refuses`.
