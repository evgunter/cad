---
id: a-cones-rulings-are-measured-from-its-apex-so-a-slanted-hole-through-a-drafted-boss-is-refused
kind: issue
title: A slanted hole through a boss with 1° of draft or less can be refused: a cone's rulings are measured from its apex, tens of metres off
status: dispatched
opened: 2026-12-27
priority: P0
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/cone-rulings-beside-the-region
---


Unit U1 of `site-rounding-charges-owed-a-re-posing`.

## What goes wrong

`topo::subtract` of a rod from a drafted boss, through its middle, at ε 1e-9
on `dbec2bbc876`. The boss is a frustum of radius 1 m at its mid-height, the
rod has radius 0.3 m. Drafts 0.5°, 1°, 2° and 3°; heights 1 m and 2 m; the rod
at 90°, 60°, 45° and 30° to the axis, and 0, 0.13 and 0.37 m off it. Of the 96,
**5 are refused**, all at a draft of 1° or less, where there are 48:

| draft | height | slant | offset |
|---|---|---|---|
| 1° | 1 m | 60° | 0.13 m |
| 1° | 2 m | 45° | 0.13 m |
| 1° | 2 m | 30° | 0.37 m |
| 0.5° | 2 m | 45° | 0.37 m |
| 0.5° | 2 m | 30° | 0.37 m |

Each escalates `RulingRead::CutStraddle`. Poses beside them build, so whether
a part builds comes and goes with the region that the operation reads. The
other 91 were seen to build, and their volumes were not checked.

## Why

`pair_section::ruling`'s `RuledCone` writes the partner's quadratic along a
ruling, `p₂t² + p₁t + p₀`, with `t` measured from the apex. That is 57 m off at
1° on a 1 m boss, so `p₀` rounds at the square of 57 m. Two charges hold that
rounding, `RuledCone::charges` and the slack of the wall's axis at the apex's
foot (`cones::against_wall`), which enters `p₀` at four times the apex's
distance. Isolated at `pair_section`, over 924 readings of drafts 1° and 0.5°
with 44 refused: both at zero leave 4, the slack alone at zero 20, `charges`
alone 43. That shows what refuses, and not that an answer past it is right. It
was not repeated through `subtract`.

## The sites (9)

`ruling.rs`: `RuledCone`'s `charges`, `axis_distance` (2), `centre_distance`,
`point` and `form_ceiling` (2). `cones.rs`: `parallel_plane` and
`against_wall`.

## What removes them

A ruling's quadratic may be measured from any point of the ruling, and its
discriminant does not depend on which. Measured from the ruling's point on a
circle of the cone beside the region, the lengths are the region's own, and the
apex enters once, through that circle's height, unsquared. The wall's axis is
read beside the region too.

## Perhaps the same, not measured

`a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band`
(SECTCONE) holds the rod at `π/3` refused on `CutStraddle` at the least ε, over
`[-3.87e-11, 3.26e-11]`. Its other poses escalate the tangency's ceiling, which
reads `form_ceiling` and `point` here.
