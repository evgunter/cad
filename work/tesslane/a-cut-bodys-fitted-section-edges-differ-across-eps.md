---
id: a-cut-bodys-fitted-section-edges-differ-across-eps
kind: issue
title: The boolean's fitted section edges of one cut torus differ at each eps, so its mesh bytes do; why the fit differs is not traced
status: open
opened: 2026-12-15
priority: P3
cost: M
refs: [a-thin-torus-less-a-box-folds-past-its-rim-chord]
---


## Finding

Measured by the implementer of the one-division probe (branch `tesslane/lattice-node-out-probe`, commit `8a4c23afb9`, with a body-dump switch), 2026-12-15, on the probe's one-rim control cell of tube radius 0.1 at c 0.95 (a cut torus), built at ε 1e-9, 1e-6 and 1e-12:

- The counts are the same at every ε (6 vertices, 9 edges, 3 faces). All 6 vertex positions, all 3 face surfaces and the 3 circle rims are bit-identical.
- The 6 NURBS section edges differ: their knots and control points differ at each ε, and the body's hash differs at all three.
- The mesh therefore differs: the section edges' chord points move by a few ulps (one, in the chart's u: −0.24165188186155145 against −0.24165189698141076 between 1e-9 and 1e-12), 54 of 136 polygon points differ, and 24 mesh vertices.
- The mesher reads no ε here: the division's own points are bit-identical at all three ε, and so are the lattice's rows. At 1e-6 a rim's end read from the section's pcurve differs by about 3e-14°.

Why the fit differs per ε was not traced. `[tolerance.chordal]` says the mesh layer never reads ε for sizing, and this does not contradict it: the difference is in the body the mesher is handed.

Beside it: the boolean refuses the thin body of the same family (tube radius 0.001, the rim's end 0.0127 of a step from a division point) at ε 1e-6 and builds it at 1e-9 and 1e-12.

## Whose it is

Found on TESSLANE's ground and filed here. Its ground is the boolean's section fit; when the code that takes ε is named, the row moves to that program's slate.

## Done when

The read of ε in the fit is named, and either it is the fit's tolerance by design (then this closes with that sentence) or it is removed.
