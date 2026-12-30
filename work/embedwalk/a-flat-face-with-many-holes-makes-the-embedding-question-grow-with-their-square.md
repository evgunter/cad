---
id: a-flat-face-with-many-holes-makes-the-embedding-question-grow-with-their-square
kind: issue
title: The embedding question of a plate's cavity grows with the square of its holes, nearly all of it in the distance of a part to a face
status: open
opened: 2026-12-30
priority: P2
cost: M
---

`clearance::embedded` asked of the cavity of a flanged block with `n` round
holes through its two slabs, shelled by `topo::shell` in a release build at
`f64` on a shared machine. A wall of 0.004 is not asked and a wall of 0.006 is;
nothing else of the two differs but the wall:

| holes | faces | not asked | asked | the question |
|---|---|---|---|---|
| 20 | 96 | 1.2 s | 2.5 s | 1.3 s |
| 40 | 176 | 3.2 s | 7.4 s | 4.2 s |
| 80 | 336 | 9.1 s | 25 s | 16 s |
| 150 | 616 | 30 s | 75 s | 45 s |
| 300 | 1216 | 108 s | 325 s | 217 s |

Every one shells. The question is asked once, not once per near pair.

*Where it goes.* Of 28 stacks sampled of the shell of 80 holes, 21 were in the
question, and 19 of those in `part_distance::ask`. *Likely why* (read, not
traced): a flat face with `n` holes is a neighbour of all `n` walls, and the
distance of a part of each wall to it (`distance_to_face`) goes along all of its
boundary, which has two edges for each hole.

It costs a part that shells today only where the shell asks the question at
`f64`: beside a slot, or a pocket's floor beside a flange's foot
(`CavityGate::asked`). Once `the-f64-cavity-gate-refuses-thirty-two-valid-shells`
switches the question on, every plate with many holes pays it.
