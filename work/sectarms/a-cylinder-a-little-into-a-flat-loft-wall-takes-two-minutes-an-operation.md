---
id: a-cylinder-a-little-into-a-flat-loft-wall-takes-two-minutes-an-operation
kind: issue
title: A cylinder a little into a loft's flat wall, or 13 ε clear of it, takes two minutes an operation at 1e-9
status: dispatched
opened: 2026-12-29
priority: P1
cost: M
branch: ssi/egg-pole-split
---

## What

Two plain convex solids: the middle of a square loft with flat walls (half
width 1, cut to 0.7 < z < 1.4), and an upright cylinder of radius 0.3, 0.9 < z <
1.2, beside its wall at x = 1. The wall is a spline face that lies in a plane.
Where the cylinder reaches a little into the wall, or stands 13 ε clear of it,
one operation of the two takes two minutes, then builds or refuses by name. Of
what it built, only the solids were counted.

Release build at `d4fb4b1cb9`, which is on main, one operation at a time, with a
build beside it for part of the run. ε 1e-9; the common part takes as long as the
union to within a fifth:

| the cylinder | union, 1e-9 | | union, 1e-6 | |
|---|---|---|---|---|
| 100,000 ε in | 4.7 s | builds | 0.8 s | builds |
| 10,000 ε in | 26 s | builds | 1.0 s | builds |
| 1000 ε in | 104 s | builds | 1.7 s | builds |
| 300 ε in | 118 s | builds | 2.4 s | builds |
| 100 ε in | 138 s | builds | 5.8 s | builds |
| 50 ε in | 130 s | builds | 10 s | builds |
| 20 ε in | 144 s | `EdgeInFace` | 0.02 s | `SplineCrossingUnsettled` |
| 11, 5 and 1.5 ε in | under 0.1 s | `SplineCrossingUnsettled` | 0.1 s or less | the same |
| a touch | 0.02 s | `SplineCrossingUnsettled` | not run | |
| 13 ε clear | 130 s | two solids | 134 s | two solids |
| 30 and 100 ε clear | 0.3 s | two solids | 0.2 s (at 100 ε) | two solids |

**An operation on more bodies pays it several times.** A block less the loft's
low end and the cylinder, less the middle with a bar through it, taken as one
n-ary subtraction with the cylinder 20 ε in, took 12 minutes to refuse (at
`f7c1f8884c`). So did
the same with the cylinder lying on its side. Both ran side by side on a 4-core
box with builds beside them, so that is good to about a factor of two.

## Where the time goes

In the regularity sweep of the wall against the cylinder
(`crates/geom-brep/src/pair_section/spline_implicit/sweep.rs`, `sweep_for`), run
twice an operation. By count of its cells, for the cylinder 1e-4 m in: 6,141 a
sweep; 1e-5 m: 49,149; 1e-6 m, 1e-7 m and 20 ε in, and 13 ε clear: 200,000, which
is `REGULARITY_CELLS` (`crates/geom-brep/src/ssi/exhaust.rs`), 43 to 60 s a sweep,
and it declines. Four fifths of the time is the reading of whether a cell is
regular.

The wall is flat and the cylinder upright, so the cylinder's form is least along
a whole line up the wall. A cell on that line is neither regular nor excluded
until it is narrow enough for the depth. `UvRect::split` halves a cell across its
longer side, so the cells stay square, and the strip along the line has twice as
many at every halving.

## Done when

No operation of these two solids takes more than 20 s in release at any depth.
The first thing to try is to halve a cell along the side in which the form varies
more over it. Here it does not vary up the wall, and the strip stays one cell
tall.
