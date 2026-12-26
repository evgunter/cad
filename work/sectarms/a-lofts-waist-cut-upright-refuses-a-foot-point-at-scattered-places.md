---
id: a-lofts-waist-cut-upright-refuses-a-foot-point-at-scattered-places
kind: issue
title: A loft cut upright through its waist refuses at scattered places, on a foot point that would not converge
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
refs: [a-foot-refusal-prints-nan-for-its-last-distance]
---


Found by SECTARMS (2026-12-24) while driving cuts of a loft's waist for
PR 10531, on that branch with main merged at PR 10365. The PR changes nothing
that these refusals pass through.

## What

A square loft of half-widths 1.4, 1, 1.4 at z = 0, 1, 2 (v-degree 2), and a
box whose face is upright at x, from there to x = 3. `intersect` and
`subtract` at x = 1.000 to 1.100 in steps of 0.005, at ε 1e-6, 1e-9 and
1.37e-12. The two operations agree, and so do the three ε:

| x | what it does |
|---|---|
| 1.000 | refuses `Escalated`, `Crossing(OnEdge)`: the face touches the waist, which is its own question |
| 1.020 and 1.030 | refuses `GermSectionUnbuilt`, wall against plane: "ssi: the certified foot point at t = 0.5 would not converge" |
| 1.045 | refuses `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: PlaneNurbs(FootPointInconclusive { sample: 2, .. }) })))` |
| the other 17 | build |

These are ordinary cuts, 20 to 45 mm into a metre's waist, and three of the
twenty past the touch refuse. No pose beside them does, so where a cut
refuses can't be told from its place.

Read at 0.005 steps only. A finer scan may find more, and other waists were
not driven.

## Cause

Not read. All three stop at a foot point on the wall that a projection
found no iterate for, and it is the middle of the arc where the place is
named (t = 0.5). The loft is symmetric about its waist, so the middle of the
section lies at z = 1, on the wall's own line of symmetry. That the places
are the same at every ε says that the band is not what decides it.

The number that the refusal prints for its last distance is a NaN, at each of
them: `work/sectarms/a-foot-refusal-prints-nan-for-its-last-distance.md`.

## What closes it

The scan's twenty cuts past the touch build at the three ε, each holding its
volume, with the two halves summing to the whole.

## Closed (2026-12-24)

**Cause.** The entry of a section's image on a wall is the wall's all-answers
inversion (`geom::NurbsSurface::invert_within`), which halves the chart into
cells. The middle of each refused section lies on the wall's middle line
`u = 1/2`, the first edge the chart is cut at. Newton rounds the foot an ulp
across it, to `0.49999999999999994`. The only cell that holds the foot starts
at 0.5, and a cell proved to hold one foot was held to its own edges even at
the floor, where an unproved cell is allowed what the chart tells apart. So
the cell was reported unsettled, and the image was refused. The rounding
falls that way at some places and not at others, which is what scattered them.

It was not the waist's alone: a level cut of a barrel at z = 0.4 and of the
loft prism at z = 0.45 refused, among fourteen heights driven of each.

**Fix.** At the floor every cell is allowed what the chart tells apart.

**Driven with it**: this row's twenty places, both operations, at ε 1e-6, 1e-9
and 1.37e-12, each piece at its closed-form volume within its stated bar; the
fourteen heights of the barrel and of the prism, both operations, at 1e-9, the
same. `sweep` `a_lofts_wall_clipped_or_cut_twice_has_a_volume` keeps the three
places, with their meshes.

The `NaN` that the refusal printed is still printed where an inversion really
is unsettled: `a-foot-refusal-prints-nan-for-its-last-distance`.
