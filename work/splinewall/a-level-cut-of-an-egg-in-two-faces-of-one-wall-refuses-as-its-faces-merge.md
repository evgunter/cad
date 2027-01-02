---
id: a-level-cut-of-an-egg-in-two-faces-of-one-wall-refuses-as-its-faces-merge
kind: issue
title: A level cut of an egg whose one wall is two faces refuses KeptBoundaryUndecided when the split merges them
status: open
opened: 2027-01-02
priority: P1
cost: M
refs: [a-closed-collapsed-side-has-no-turn-or-side-reading]
---

Measured at `f64`, ε 1e-9, on `splinewall/pole-turn` with main of 2027-01-02
and `splinewall/seam-ring` (`cbcc8026a5a`) merged. The egg is
`topo::test_support::PoledWall::every_chart(false)[0]`, `halved((0.25, 0.75))`:
one closed wall in two faces that share two meridians from pole to pole. Split
by the plane z = 0.5 it refuses

`Finish(Merge { side: Above, KeptBoundaryUndecided { rung: Arm, margin: Invalid } })`

The same egg in one face splits there, and at 0.3 and 0.8, with its edge on the
seam and off it, each part's volume the closed form's to 1e-9. So does a cup.
On 2026-12-26, before main merged the faces of one spline wall, this egg split
too: 0.407212127 above and 0.665332665 below.

Not traced. Likely the merge takes away one meridian and states the other
again, and reads the lever of its two faces' angle at the pole, where the wall
has no one normal and the lever is zero.

P1: `the-egg-and-the-elliptic-prism-meet-the-bar` cuts an egg by a plane, and
half of one cut through its poles has such edges.
