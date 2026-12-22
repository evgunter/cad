---
id: a-slanted-cut-of-a-thin-torus-tube-refuses-folded
kind: issue
title: A thin torus tube cut on a slant refuses FoldedTriangle: on main at all three cells measured, under the one division at two of them
status: open
opened: 2026-12-15
priority: P2
cost: M
refs: [a-thin-torus-less-a-box-folds-past-its-rim-chord, the-sphere-arm-triangulates-in-one-affine-image-of-its-chart]
---


## Finding

Measured by the implementer of the one-division probe (branch `tesslane/lattice-node-out-probe`, commit `8a4c23afb9`), 2026-12-15.

A torus tube of radius 0.01, cut so that the cut edge is not a meridian but moves along the turn about the axis by δu between its two ends (the probe's slanted cells):

| δu | main | under the one division of `[mesh.sizing]` |
|---|---|---|
| 0.3° | refuses `FoldedTriangle` | meshes, 128 triangles |
| 1° | refuses `FoldedTriangle` | refuses `FoldedTriangle` on face `8v1` |
| 2° | refuses `FoldedTriangle` | refuses `FoldedTriangle` on face `8v1` |

So the one division does not make these worse and cures one of them. The last fold at 1° has corners A52 (215.458°, 90°; a point the fold cure added), B5 (205.916°, 90°; the rim's end) and B79 (225°, 90°; a division point of the rim): it is on the rim itself. At 2° it is B132 (209.345°, 270°) and two cure points on the rim at 270°. The means that does not lay a division point beside a rim's end (the clearance bullet of `[mesh.sizing]`) makes no record on any of the three.

The implementer's reading, inferred and not traced: the slanted section's chord points cross the division's lines between the rim and the lattice's first row, or the fold sits on the rim between its end and the division point. A chord point at such a crossing is not built.

## Not measured

Tube radii below 0.01. A thinner cell (tube 0.001, the section crossing a division line 0.38 of a step from the rim's end) is not built: the boolean refuses `GermSectionUnbuilt { a: 3v1 Torus, b: 6v1 Plane, why: Carry(March(CellBudget { budget: 200000 })) }`, on main as well.

## Where to look first

The cut edge here holds neither chart coordinate fixed, as the cut's curve does on the sphere cells of `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`. Whether the two are one defect is not known.

## Done when

The two refusing cells mesh, or the row says which property of the face makes the refusal right.
