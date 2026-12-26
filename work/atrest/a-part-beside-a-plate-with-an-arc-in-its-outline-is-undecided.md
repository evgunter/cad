---
id: a-part-beside-a-plate-with-an-arc-in-its-outline-is-undecided
kind: issue
title: Two parts that touch along straight edges give eight findings where one of the two flat faces has an arc elsewhere in its outline
status: open
opened: 2026-12-26
priority: P1
cost: M
refs: [one-rounded-corner-leaves-a-parts-flat-seat-undecided]
---

Measured on main at `a3c1da3fa4f`, as drawn and turned. A block stands beside
and above a plate `4 × 3 × 1`, so that the bottom edge of its side lies on the
top edge of the plate's side (block `[1, 2] × [3, 4]`, from `z = 1`).

| The plate | Rows | Findings |
|---|---|---|
| square | three `OnCarrier` | 0 |
| one corner rounded by 0.25, away from the block | none | 8 |
| a round hole of radius 0.3, away from the block | none | 8 |

The plate's top and the block's foot lie on one plane and touch along that
edge alone. The region door does not read an outline with an arc
(`work/charttail/a-planar-face-with-a-conic-trim-has-no-region-door.md`), so
nothing says that the two share no area.

A region door that reads circle and ellipse arcs is written, on a branch not
pushed yet, and this scene is quiet there. It was built for
`one-rounded-corner-leaves-a-parts-flat-seat-undecided`, before main answered
that row another way, and this is what is left for it to do.
