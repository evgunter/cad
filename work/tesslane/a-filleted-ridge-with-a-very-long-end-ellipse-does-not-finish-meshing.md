---
id: a-filleted-ridge-with-a-very-long-end-ellipse-does-not-finish-meshing
kind: issue
title: a filleted ridge ended by a plane nearly along it takes about thirty times the mesh vertices for ten times the length, and does not finish
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Found in the review of PR 11604: a roof whose end ellipse has a major
semi-axis of 2e5 m did not finish meshing at a chord tolerance of 1e-2 in
15 minutes, before the PR or with it.

It is a matter of count, and not of one stuck step. The mesh grows faster
than the ellipse. A roof's ridge (faces of slope 0.3, 300 m each way)
filleted at `r = 1` and ended by a plane that leans `c` from the ridge,
meshed at 1e-2 (an opt-level 1 build; the same counts before the PR and
with it):

| `c` | major semi-axis, m | mesh vertices | time |
|---|---|---|---|
| 1e-1 | 10 | 79 | 4 ms |
| 3e-2 | 33 | 410 | 10 ms |
| 1e-2 | 100 | 2 075 | 44 ms |
| 3e-3 | 333 | 12 558 | 1.7 s |
| 1e-3 | 1 000 | 65 187 | 37 to 57 s |

So ten times the semi-axis gives 26 to 31 times the vertices, and the time
grows nearly as their square. At slope 0.05 the counts are 23, 367 and
11 185 for semi-axes of 10, 100 and 1 000 m, the same law.

Not traced: which face takes the vertices (the band's wall, whose end arc
runs far along it, or the end face), and why they grow so fast. The band is
a cylinder, straight along the ridge, so length alone should not need
them.

## Done when

The count grows no faster than the arc's own chords need, or the
tessellator refuses with the bound it ran past.
