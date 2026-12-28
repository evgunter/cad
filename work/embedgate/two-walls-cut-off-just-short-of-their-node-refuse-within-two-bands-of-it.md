---
id: two-walls-cut-off-just-short-of-their-node-refuse-within-two-bands-of-it
kind: issue
title: Two rods' walls whose node a cap cut off are refused where they part by one to two bands
status: open
opened: 2026-12-28
priority: P2
cost: M
branch: embedgate/strip-pencil
---

## Finding

Two unit rods square to each other, one capped `d` past the other's axis: the
cap cuts off the node where the walls' two section arcs would cross, so the
two walls share both arcs and no vertex between them, and stand
`(d² − t²)/2` apart along the cut, `t` from its middle. Unions, asked whole
with 65,536 pairs on main `d9d1190aedf`. `d²/2` is over the band's upper edge.

| `d²/2` | ε 1e-9, refused of 14 (7 poses) | ε 1e-6, refused of 2 (2 poses) |
| --- | --- | --- |
| 1.05 | 14, `Sliver` | 2, `Sliver` |
| 1.5 | 5, `Uncertified` | 1, `Uncertified` |
| 2, 3, 5, 10, 30, 100 | 0 | 0 |

At 1.1 and 1.3, in two poses, main refuses the turned unions and embeds the
rest. A refusal takes 32 to 48 s at 1e-9 and 2 to 12 minutes at 1e-6, where
some spend the whole budget.

## Direction

`embedgate/strip-pencil` holds a reading: the two walls' quadrics as one
pencil through both arcs, over the strip between them, with no vertex. It
embeds every one of these bodies from 1.1 on, at 1e-9 and 1e-6 (at 1.05 it
refuses `Sliver` as main does), in 4 to 8 s, and adds splits to no body. At
1.37e-12 it certifies the walls, and each union still refuses on
`a-flat-face-and-a-wall-sharing-one-edge-refuse-at-the-least-eps-where-a-cap-cuts-a-rod-near-anothers-axis`.

It is parked behind that row. PR 10175 builds a pencil through arcs with a
vertex; there should be one home for the two.
