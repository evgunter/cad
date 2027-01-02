---
id: a-cones-rulings-are-measured-from-its-apex-so-a-slanted-hole-through-a-drafted-boss-is-refused
kind: issue
title: A tapered hole that leans through a boss with 1° of draft or less can be refused: a cone's rulings are measured from its apex, tens of metres off
status: closed
opened: 2026-12-27
priority: P0
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/cone-rulings-beside-the-region
closed: 2027-01-02
pr: 12442
---


Unit U1 of `site-rounding-charges-owed-a-re-posing`.

## What goes wrong

`topo::subtract` of a **tapered hole from a tapered boss**, the hole leaning, on
main `7be8f2974de` at ε 1e-9. The boss is a frustum of radius 1 m at its
mid-height, 1 m or 2 m tall. The hole has radius 0.3 m there and 0.7 times the
boss's draft. Its axis stands at 90°, 75°, 60°, 45°, 30° or 15° to the boss's,
and 0.05, 0.2, 0.37 or 0.5 m off it: 48 poses to a draft.

| draft | refused of 48 |
|---|---|
| 2° | 0 |
| 1° | 6 |
| 0.5° | 6 |

Each escalates `RulingRead::BranchStraddle`. Poses beside them build, so whether
a part builds comes and goes with its pose. Every body that builds has the
volume of an integral that reads no kernel code, to 5e-6 m³.

**A round rod is cured on main.** On `dbec2bbc876` 5 of 96 round rods were
refused, all at 1° or less, on `RulingRead::CutStraddle`. Since `f6d32af538a`
(PR 10976) a wall's discriminant is read off the ruling's clearance as well, and
all 96 build, to 1.1e-7 m³ of their volumes. A cone partner has no such reading.

**Not this defect:** the same hole with its axis parallel to the boss's refuses
mostly where the two drafts are equal, one way up or the other, as
`CurvedPierceUnsupported`. That is
`a-line-parallel-to-a-cone-generator-has-no-root-lane`.

## Why

`pair_section::ruling`'s `RuledCone` writes the partner's quadratic along a
ruling, `p₂t² + p₁t + p₀`, with `t` measured from the apex. That is 57 m off at
1° on a 1 m boss, so `p₀` rounds at the square of 57 m. Two charges hold that
rounding, `RuledCone::charges` and the slack of the wall's axis at the apex's
foot (`cones::against_wall`), which enters `p₀` at four times the apex's
distance. Isolated at `pair_section`, over 924 readings of drafts 1° and 0.5°
with 44 refused: both at zero leave 4, the slack alone at zero 20, `charges`
alone 43 (on `dbec2bbc876`, against a round rod). That shows what refuses, and not that an answer past it is right. It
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

An apex within a hair of its partner, or of the partner's own apex, is the other
way about: the section has a part about it as small as that gap, which a circle
beside the region reads only to its own length. So the start is the better of the
two, and the sweep cuts a cell at its band's edge where the band holds every
place it would try.

## Not the same: SECTCONE's rod at π/3

`a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band` held
the rod at `π/3` refused on `CutStraddle` at the least ε. Since PR 10976 its
section is read there, and the union stops in the join
(`work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md`).
Its other poses escalate a tangency's ceiling, near a true one.
