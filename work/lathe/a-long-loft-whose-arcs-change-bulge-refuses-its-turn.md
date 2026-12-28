---
id: a-long-loft-whose-arcs-change-bulge-refuses-its-turn
kind: issue
title: A loft of 60 sections whose arcs change bulge by a tenth from one to the next refuses with its turn undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found while re-basing a row of `sweep` in PR 11816, on its branch. The loft
of sections `k = 0, …, 59` at `v`-degree 3, matched in order, refuses:

`TurnUndecided { slab: 0, loop_index: 0, at: Joint { wall: 1, joint: 0 },
source: Indeterminate { margin: MarginDiag(Invalid), … } }`

at ε 1e-9, 1e-6 and 1.37e-12. Section `k` is a lens in the `xy` plane:
corners `(±h, 0)`, `h = 0.5 + 0.05·sin(1.7k)`, and the bulges
`−0.4 − m` and `−0.3 + m`, `m = 0.05·cos(2.9k)`. It stands at
`z = Σ_{i<k} (0.3 + 0.1·cos(2.3i))`. The body is an ordinary one: a metre
across, some 18 m long.

With `m = 0.005·cos(2.9k)`, or `m = 0` (the same arcs all along), it lofts.
The margin is invalid and not merely in the band, so what decides the turn at
a joint has no enclosure there, and not a close one. Why was not looked for;
the walls' weights move along `v` where the bulges do, and an interpolant
through 60 of them can swing past its data.

Two columns whose `m` only grows, to 0.05 and to 0.1 over the length, get
further and are refused at the finish (`SliverDihedral`, margins of 3 to 4 ε
at 1e-9). That is `a-lofts-refined-arc-sub-walls-crease-between-their-sections`
by its look, and was not checked.
