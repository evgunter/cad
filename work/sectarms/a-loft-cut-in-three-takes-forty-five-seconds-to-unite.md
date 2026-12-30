---
id: a-loft-cut-in-three-takes-forty-five-seconds-to-unite
kind: issue
title: A loft cut in three takes up to 45 s to unite in a release build
status: open
opened: 2026-12-28
priority: P1
cost: H
---

## What

One n-ary union of the three pieces of a square barrel (half widths 1, 1.2, 1
at z 0, 1, 2, cut at 0.6 and 1.3), alone on a 4-core cloud box, release build
with debug assertions, ε 1e-9:

| order | time |
|---|---|
| bottom, middle, top | 17 s |
| the two ends, then the middle | 45 s |

By stage, the pieces taken two at a time:

| stage | time |
|---|---|
| each cut from the loft | 0.3 to 0.6 s |
| bottom and middle, or middle and top | 1.7 s |
| the two ends, which do not touch | 10.5 s |
| bottom with middle, then the top | 1.4 s |
| the two ends, then the middle | 19.3 s |
| the finish of the whole | 0.02 s |

An n-ary union judges every pair first and then folds, so with the ends first
the 10.5 s is spent twice.

## Where the time goes

By stack samples of the slow stages (about ten in each):

- **the two ends**: all in the no-crossings pass, in the full section reading
  of two spline walls (`spline_pair::section_read`, `boundary_pass`). It is
  run on walls of neighbouring sides, which stand apart as the parts of them
  that the faces cover (`census::spline_faces_apart`) may show at once;
- **the middle against the two ends**: seven of ten in `point_in_solid_faces`,
  casting rays that are read against the spline walls, two in the same
  section reading, and one in the search for sector pairs.

## With walls that stand apart cleared

`walk_pairs` asks whether the two faces stand apart before it reads their section
(`census::spline_faces_apart`). The two ends of the barrel above then take 0.7 s,
and it unites in 10 s from the bottom up and 16 to 18 s with the ends first.

**That barrel's corners are exact.** With its corners computed by a cosine and a
sine, off by an ulp, and for other lofts, the ends first still take longer.
Release, ε 1e-9, one run of each, on a box shared for part of the time, so good
to about a factor of two:

| loft | the ends first, before | after | other orders, after |
|---|---|---|---|
| the barrel, computed corners | 105 and 94 s | 61 and 64 s | 13 to 17 s |
| a waist (1, 0.7, 1) | 123 and 116 s | 74 and 96 s | 21 to 24 s |
| the barrel with bowed sides | 87 and 81 s | 38 and 40 s | 17 to 21 s |
| a twist (0.2 a section) | 61 and 55 s | 24 and 20 s | 13 to 14 s |

**Most of what was left was rays that run along a wall.** In the computed barrel's
last step 55 of the 629 rays read against spline walls took 51 of its 61 s. Each
spent the cap of the patch walk, 16,384 cells
(`crates/geom-brep/src/curve_face/line_patch.rs`), and said nothing. The dearest
start at a corner of the loft and run along the straight row where a wall meets
its cap. The walk halved a cell across its longer way, so square cells doubled in
number all along the ray at every halving. The barrel with exact corners casts as
many such rays; its cells are only cheaper
(`a-patch-walk-that-spends-its-cells-takes-up-to-a-second`).

## With cells on a straight row left long

A cell that hardly moves across the ray along its longer way is halved across the
other (`geom_core::bisect::halve_along_u`). No ray of these unions spends the cap
now. Release, ε 1e-9, the ends first in both orders. The waist and the bowed barrel
were run twice each with nothing else on the box, the other two once on a busy one:

| loft | the ends first | other orders, on a busy box |
|---|---|---|
| the barrel, computed corners | 18 and 20 s | 13 to 15 s |
| a waist (1, 0.7, 1) | 17 to 21 s | 19 s |
| the barrel with bowed sides | 20 to 24 s | 17 to 20 s |
| a twist (0.2 a section) | 18 and 14 s | 13 to 15 s |

**What is left is the section reading of two walls**: 23 of 40 stack samples of the
bowed barrel from the bottom up are in `spline_pair::section_read`, and 9 in
`point_in_solid_faces`. The sections are read many times over
(`a-cut-lofts-union-reads-four-corner-sections-thirty-two-times`).

## Done when

No union of three pieces of such a loft takes more than 20 s in release, with
nothing else on the box. The next thing to do is the row on the repeated sections.
