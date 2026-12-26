---
id: a-line-that-pierces-a-spline-wall-all-but-squarely-refuses-its-curvature
kind: issue
title: An edge that meets a spline wall all but squarely refuses PierceCurvature
status: open
opened: 2026-12-26
priority: P1
---

## What

A brick's edge pierces the closed wall `straight_barrel()` along `x` at
`y = -d`, `d` from the seam, where the wall's normal is `x` turned by about
`d`. Every operation builds at `d = 0` and at half of ε, refuses in band at
5 ε as it should, and then refuses `PierceCurvature`
(`BoundSideRead::SectorSideCurved`):

| ε | refuses at `d` | builds at `d` |
| --- | --- | --- |
| 1e-6 | 4e-5 and 1e-3 | 0.1 |
| 1e-9 | 4e-8, 1e-6 and 1e-4 | 0.13 |
| 1.37e-12 | 40 ε, 1000 ε and 1.37e-7 | 0.13 |

Found while a pocket's corner was moved off the seam, but the seam is not in
it. Read under a debugger at ε 1e-9, `d = 1e-4`: `read_vertex_on_face`
charges a direction of slope 9.62e-5 to the wall over a reach of half a
metre, and the charge (`sagitta_charge`, `crates/topo/src/bound_side.rs`) is
at most `slope² · lever / 4`, here 1.16e-9. The wall's lever is a bound, so
a charge in the band is undecided and is not read one order down, as it is
on a cylinder.

Where the slope comes from is read from the code and not run: a face that the
edge crosses takes up half a turn about it, its sector is halved by the
direction square to the edge in that face, and that direction lies in the
wall's tangent plane exactly where the edge meets the wall squarely. So the
refused poses are those off square by more than the band over the reach and
less than `2 √(10 ε / lever)`: 0.3 mrad at ε 1e-9 and 9 mrad at 1e-6.

At exactly square the direction ties and the edge's own side decides.

## What a fix has to settle

The halving direction is a choice of the reading and no part of the solid.
Another direction inside the same sector, off the wall's tangent plane by a
clear angle, answers the same question.

## Done when

The pocket whose lower face stands from 40 ε to 1e-3 off the seam builds at
every ε, and so does one on an ordinary generator of the wall.
