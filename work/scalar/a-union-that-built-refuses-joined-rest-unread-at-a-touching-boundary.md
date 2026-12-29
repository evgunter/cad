---
id: a-union-that-built-refuses-joined-rest-unread-at-a-touching-boundary
kind: issue
title: Twelve unions that built refuse JoinedRestUnread, the pair's chart region reading TouchingBoundary
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-26
pr: 11305
---

Main at `5cced93e659` refuses 12 union orders of plain solids that main at
`e3f2b080819` built at the right volume. The refusal is
`JoinedRestUnread { operand: A, why: Area(TouchingBoundary) }`, which
PR 11129 brought (`Held::joined`, `crates/topo/src/boolean/ops.rs`). Main
was run alone, with no other branch in it. Found by the SPLICE lane of
PR 11174, whose head answers the same.

**To repeat:** `analysis/splice/joined-run-battery/review2/rv9_random.rs`
on the branch `splice/review2-11174-extra-record-row`, with `RV_SEED=1
RV_N=40 RV_ONLY=15,28`, at ε 1e-9. 2 scenes of the 40 are
touched. The faces that each refusal names:

- Scene 15, a block, a ramp, a prism and a bar, lean -19.0811 degrees. The
  bar is joined last, and that step refuses: `[0,1,2,3]` 13 and 3, 8 and 1;
  `[0,2,1,3]` 7 and 3, 13 and 9; `[1,0,2,3]` 13 and 3, 2 and 1; `[1,2,0,3]`
  18 and 1, 2 and 1; `[2,0,1,3]` 12 and 1, 13 and 9; `[2,1,0,3]` 18 and 1, 8
  and 1.
- Scene 28, the same four and a second ramp, lean 9.5144 degrees. The bar is
  again joined last, after the second ramp: six orders, with the same pairs.

**What is not known:** whether the two faces rest on each other. The
volumes are right, and a crack does not show in a volume (SCALAR's log says
so of the arc seats: such a row is held by the area). If they do rest, the
refusal is right and its name is the poorer one. If they only share a
stretch of boundary, the reading refuses ordinary unions.

## 2026-12-26: they share boundary only

Measured on main at `6062b7c09d5`, ε 1e-9. Each of the twelve is the block's
top against the ramp's underside, opposite ways up in one plane, the ramp's
foot on the block's rim. By polygon clipping of their loops, apart from the
kernel, they share an area of exactly zero and a stretch of rim: the volumes
were right, and so were the solids.

The prism stands on the block with a corner of its foot on that same rim, so
the block's top passes that point twice. The region door proves the two apart
and touching, and has no way to say so but `TouchingBoundary`;
`census::face_interiors_meet` is asked next, and refused `Unbuilt` for the one
reason that `census::face_cone` read no cone of a face that passes a point more
than once.

Over `RV_SEED` 1 to 8, `RV_N=60`, 32 of 11,520 union orders refused so (0.28%),
in 6 scenes of 480, every one with this shape and this reason. The parent of
`5a9ab4d7f53` built 30 of the 32 at the right volume and refused the other two
elsewhere.

## Closed by PR 11305 (2026-12-26)

A face that passes a point more than once has a cone there: the bounds that
leave the point and those that arrive at it, with no say which goes with which
(`census::Cone`). 30 of the 32 orders build again, right in volume and area
against an oracle apart from the kernel, and the other two refuse `Escalated`
as they did before PR 11129. Two slow rows of `sweep` that PR 11129 had left
red (`join_pierce_runs_sweep`, the notch's corner) are green again. What is
read of a face at a point is still read from one of its cells there:
[the next row](a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it.md).
