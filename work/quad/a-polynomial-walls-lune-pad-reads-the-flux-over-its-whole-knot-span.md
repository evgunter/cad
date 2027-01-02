---
id: a-polynomial-walls-lune-pad-reads-the-flux-over-its-whole-knot-span
kind: issue
title: A trimmed polynomial wall's lune pad reads the flux over the whole knot span, so a thin lens's volume holds zero at the last round
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2027-01-02
branch: quad/lune-pad-at-its-box
pr: 12542
---

## Seen (ONEROUND, 2026-12-27)

A thin rod grazing the bulge of a lofted wall, intersected with it, leaves a
lens. The wall is `x = 1.3 - 1.2 (z - 1/2)^2` and the rod's radius 5 mm, run
1000 ε into the bulge, at ε = 1e-9. The section is right, and the body is
refused by its own volume's sign: `ResultInvalid`, `NotFinished`,
`VolumeSignUnresolved { limit: Quadrature }`, bracket
`(-1.8e-13, 4.7e-13)` m³.

The wall's face runs every round of its schedule, and what is left at the
last (4096 pieces) is one term. The flux of the face is `3.6e-13`; its lune
pad is `9.6e-13`; its envelope pad is `3.4e-15`; and the rod's own face
pads `1.1e-15` in all.

## Why

A lune's pad is its area times `sup|f|` over its box
(`Polygon::at`, `crates/geom-brep/src/props/quad/trimmed.rs`), `f` the flux
integrand about the face's reference point. On a polynomial wall
`Chart::flux` reads that sup off the control net of the whole knot span the
box lies in: here the wall is one span, and `|f|` reads up to 2.9 where the
lens lies within `1e-6` m of the reference point's own tangent plane. So the
pad narrows with the lune's area alone, and not with the lune's place. A
rational wall's is read at the box (`Quotient::over`, whose doc says why).

A read at the lune's own box, by blossom or by a Taylor form about its
middle, would take the pad down by up to the ratio of the two, about `1e6`
here.

## What it costs

Of 63 operations on 21 thin rods, radius 2 mm to 0.4 m, run 30, 1000
and 10,000 ε into the wall, the intersections refused with this sentence at
ε = 1e-9 are the depths of 30 ε at radii 5, 10, 20, 50, 200 and 400 mm, and
of 1000 ε at 2, 5, 10 and 20 mm: ten valid bodies. The term by term reading
above was taken on one of them. At 1e-6 none is.

## Closed (QUAD, 2027-01-02)

Every box of a polynomial wall is read at the box, by the reading a rational
wall's had (`Breaks::over`, `Chart::over`): de Boor's recurrence at the box's
own parameter ranges, span by span. The lunes of the flux and of the area, the
sups and rates over the trim box, the gap's lever and the composite rule's
first-order bounds all take it.

The same 63 operations at ε = 1e-9 on main (841e33cdc5c) and here:

| | main | here |
|---|---|---|
| refused by the volume's sign | 8 intersections: 30 ε at 5, 10, 20, 50, 200 and 400 mm, 1000 ε at 2 and 5 mm | none |
| refused otherwise | 3, the 2 mm rod 30 ε deep: a seam coincidence in band | the same 3 |
| build, at a volume that holds the closed form | 52 | 60 |

The 1000 ε lenses at 10 and 20 mm of the table above had built since PR 11224,
with a bracket over half their volume wide. Asked at ε they now read to a
thousandth of it.
