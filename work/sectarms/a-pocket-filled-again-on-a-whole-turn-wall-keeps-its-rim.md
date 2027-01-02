---
id: a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim
kind: issue
title: A pocket cut in a drum's side, or across a ball's own seam, and filled again keeps its rim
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

A ball treated the same way comes back as its one face where the pocket is
clear of the ball's own seam, and so do an open wall's island and a lemon's.

**Across the ball's seam the rim stays too**: 2 faces, 8 edges and 8 vertices,
for the ball's 1, 1 and 2. The one skip leaves every island that is in the run
with it, so with several pockets the result depends on the order they are filled
in. Four pockets, one of them on the seam, over 120 orders of filling: 2 faces
in 30 of them, 3 in 20 and 4 in 70, at the ball's volume each time. The maximal
faces that `[topology.conventions]` asks for are one complex and not three, and
an answer that depends on the order of the operands is a defect by
`[operations.operators]`. Read
by the review of PR 12234, on its base as on its head.

## Why

The merge refuses the whole run as `PeriodClosure`, at the wall's seam edge
(`crates/topo/src/merge_faces.rs`, `closes_its_period` and `merge_group`).
The seam's two halves bound the wall itself, so it closes a turn whether or
not the island is taken in. The island's own rim closes none: with its four
edges gone the wall is the drum's own.

**Across the ball's seam** the skip is `PeriodClosure` too, from the reading of
the merged face's outline. Read at 1e-9 on the unit ball about `y`, its seam on
`+x`, less the block `0.8 < x < 1.5`, `-0.2 < y < 0.25`, `-0.15 < z < 0.2`. The
piece that was cut out holds no part of the seam, so the union has two stretches
of it, one hanging from each pole, and a gap between them where the pocket was.
With the rim gone the ball's face does not close in its chart. The cure is to draw
the missing stretch again, which adds an edge. A pocket right over a pole
(`-0.2 < x < 0.25`, `y > 0.5`, `-0.15 < z < 0.3`) comes back as the ball.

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
  `a-pocket-filled-again-on-a-cone-refuses`.

## The first part

One skip leaves the whole run. A run with one member that cannot merge should
still lose the others: the rims that do not cross the seam. That alone makes the
ball's four pockets one answer, 2 faces, in every order, and can go before the
seam itself.

## Done when

The three unions above are the drum again, 3 faces, 3 edges and 2 vertices,
as is the same pocket across the seam, and the ball's across its own is the
ball, 1, 1 and 2, with any other pockets filled in any order, or a ruling says
that the rim stays.
