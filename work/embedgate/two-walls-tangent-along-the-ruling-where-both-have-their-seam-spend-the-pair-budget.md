---
id: two-walls-tangent-along-the-ruling-where-both-have-their-seam-spend-the-pair-budget
kind: issue
title: Two cylinder walls nested and tangent along the ruling where both have their seam are parted at no depth, and the pair spends the whole budget
status: open
opened: 2026-12-24
priority: P1
---

## Finding

`sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose` ends on an "aligned" body: a boss of radius 0.3 on `z ∈ [0, 1]` met with a plate of a hole of radius 0.1 that touches the boss's rim from inside, both on the same half metre. `A ∩ B` is a crescent prism pinched along the ruling through the touch. The test pins it as valid by its closed-form volume, its census and its mesh. The at-rest gate refuses it at 1e-9, 1e-6 and 1e-12:

- **each rim one segment**: `Budget { Pairs { 65536 } }` between the two walls, `4v1` and `9v3`, in 210 s to 390 s with the rest of the test;
- **each rim two arcs**: `Uncertified { shared: Edge(_), arm: SecondOrder }` between a half of the one wall and a half of the other. Not traced.

Traced at 1e-9 on the one-segment body: each wall is closed at its seam, both seams lie on the pinch ruling, and the contact record of the two seams makes them one shared edge to the question, with no class (`class_of` reads none across a tie). A cell of either wall about that ruling is presented with no zero (`Zero::None`), at every depth, and no separator parts the pair: the two surfaces are tangent along the whole ruling, the one inside the other, and part at order two on both sides of it. All 132 splits sampled of the walk were of this pair.

## What is near it

- `embedgate/touch-line` reads two faces tangent along a straight line inside both, off the face–face record. Here the line is an edge of both and the record is the two edges'.
- PR 10264 parts a pair near two shared edges. This pair shares one.

## Next

Read a cell pair beside two tied line edges whose faces run on through them tangent to each other, by the two surfaces' second derivatives across the line, each side of it on its own: the reading `embedgate/touch-line` makes inside the faces, handed the edges' record.
