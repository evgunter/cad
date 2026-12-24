---
id: two-walls-tangent-along-the-ruling-where-both-have-their-seam-spend-the-pair-budget
kind: issue
title: Two cylinder walls nested and tangent along the ruling where both have their seam are parted at no depth, and the pair spends the whole budget
status: closed
opened: 2026-12-24
closed: 2026-12-24
refs: [a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material]
priority: P1
---

## Closed: the body is malformed, not unread

This is `work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material.md`, met at the at-rest gate. The crescents beside the line are material, so the line owes two coincident cusp edges and no record (Ev, PR 5395). The body has each wall's own seam and a record of the two, so it should refuse before the embedding question is asked. The fix is that row's.

## What was measured

The body is `A ∩ B` of the "aligned" poses at the end of `sweep::all a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`: a boss of radius 0.3 on `z ∈ [0, 1]`, met with a plate on `z ∈ [0, 0.5]` whose hole of radius 0.1 touches the boss's rim from inside. The test pins it as built, so **that pin turns with the fix**. The gate refuses it at 1e-9, 1e-6 and 1e-12:

- **each rim one segment**: `Budget { Pairs { 65536 } }` between the two walls. All 132 splits sampled at 1e-9 were of this pair, about the one edge the record makes of the two seams, each wall presented with no zero there;
- **each rim two arcs**: `Uncertified { shared: Edge(_), arm: SecondOrder }` between two wall halves. Not traced.
