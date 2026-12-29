---
id: a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim
kind: issue
title: A pocket cut in a drum's side and filled again keeps its rim
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip]
---


## What

A drum (radius 1, height 2, turned in one piece, so its wall is one face
whose two sides meet along a seam) less a block that reaches into its side
at mid height, and then united with the piece that was cut out. The union
has the drum's volume and keeps the pocket's rim: **4 faces, 7 edges and 6
vertices**, for the drum's 3, 3 and 2. ε 1e-9, with the pocket opposite the
seam, beside it and a quarter turn from it.

A ball treated the same way comes back as its one face, and so do an open
wall's island and a lemon's.

## Why

The merge refuses the whole run as `PeriodClosure`, at the wall's seam edge
(`crates/topo/src/merge_faces.rs`, `closes_its_period` and `merge_group`).
The seam's two halves bound the wall itself, so it closes a turn whether or
not the island is taken in. The island's own rim closes none: with its four
edges gone the wall is the drum's own.

## Relation

- `work/lathe/a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip.md`
  asks for two whole bands across a shared rim, and holds a measurement of an
  island cut by hand. This row is the island alone, off a union that an
  everyday part asks for.
- `work/topo/a-union-of-a-cylinders-two-halves-keeps-the-cut-rim.md` is the
  same skip over a run of whole wall pieces. There too the rim alone closes
  no turn.
- `work/topo/the-closed-run-skip-is-described-as-unfinished-and-as-the-design.md`
  settles whether the skip is the design. Read it before the cure.
- A cone's pocket, cut and filled the same way, refuses instead:
  `JoinUndecided`, `ChartClass(Image(ImageMismatch))`. That is the reading of
  `work/pcert/a-split-spline-seam-on-one-wall-never-joins-or-finishes.md`; the
  pocket's rim holds spline arcs. Not followed further.

## Done when

The three unions above are the drum again, 3 faces, 3 edges and 2 vertices,
as is the same pocket across the seam, or a ruling says that the rim stays.
