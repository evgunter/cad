---
id: a-face-pinched-between-two-tangent-curves-reads-as-a-crossing-in-the-loop-arm
kind: issue
title: the loop-crossing arm (unmerged) reads a face pinched between two tangent curves as a crossing: it compares half-discs, and the face's parts there are two horns that lie apart
status: closed
opened: 2026-12-22
closed: 2026-12-24
priority: P1
pr: 9830
---

Filed by EMBEDGATE against the unfinished branch `restfront/loop-crossing`
at `f7f4328602`; the arm is not on main.

## Finding

At a point where two edges' interiors are tangent, the arm reads one
half-disc per edge and refuses where one holds a side of the other
(`crates/topo/src/loop_crossing.rs`, `sectors_cross`). Where each curve
lies on the other's face side, the half-discs overlap, and the face's
parts there are not half-discs. They are the two horns between the
curves, one each way along the tangent, and they lie apart. By
DESIGN `[topology.tiers]` ("the parts of the face beside the meeting
(its sectors there) either lie apart, a **touch**, or two of them
overlap, a **crossing**") that is a touch.

**The branch's own row shows it.** `loop_crossing_rows::two_interiors_tangent`,
"the voids": the strip `[-3, 3] × [-1, 1]` with a round bite of radius 1
centred `(0, -1)` and one centred `(0, 1)`, meeting at the origin. The
face covers no point twice, and beside the origin it is a horn on the
left and a horn on the right. The row pins `crosses`.

**It refuses bodies the arm's spec says still finish**
(`tier3-never-checks-a-planar-loop-is-simple`: "Each recorded self-touch
in the 2026-12-19 census still finishes"). Measured on the branch by
EMBEDGATE's lane:
- the three `face_face_touch` bridge tests refuse
  `LoopCrossesItself { face: 19v1, parts: [Edge(31v3), Edge(42v1)] }`, a
  line tangent to an arc on one loop;
- `the_void_and_material_pinches_read_alike_at_every_pose` fails.

## Why the point does not decide it

Two lobes of one loop that overlap in the same two horns give the same
two directed curves at the point. What differs is how often the face
covers the regions beside it:

| | beyond either curve | in the horns |
|---|---|---|
| touch | 0 | 1 |
| overlap | 1 | 2 |

So the reading needs the loop's winding just beside the point, beyond
either curve. This is derived and not tested.

## Next

- Read the winding beside such a meeting. Rows: the voids as a touch,
  and two lobes overlapping in horns as a crossing.
- Tier 3′'s link reads a pinched floor by a reading of its own
  (`census::tangent_sectors`, `link::ends_at_other`), since it asks less. It
  takes each pass's own side of its edge and asks which edge the face meets
  first, and it never asks how often the face covers the regions beside the
  point: a face whose parts there do not make one material does not close,
  or refuses, in the link. The arm has one face and no link to refuse in, so
  it needs the winding.
- EMBEDGATE's tangent tie also needs `tied_vertex::leaving_inside`, which
  is only on this branch. Landing it ahead of the arm would unblock that.

## Closed (2026-12-24)

PR 9830 reads two voids that lie apart as a touch
(`loop_crossing.rs`, `two_cross`), so the strip between two bites passes
tier 3 and the bridged rods finish with their records
(`loop_crossing_rows::two_interiors_tangent`, `sweep`'s `face_face_touch`).

**The winding is not read, and need not be.** The table above is right that
two lobes overlapping in the horns give the same two curves at the point.
But if every self-meeting of a loop is a touch, the loop can be moved by as
little as one likes to one that does not meet itself, and that one winds 0
or 1 times round every point. A loop that covers a region twice therefore
crosses itself at some other meeting, and is refused there. That holds
where every meeting is read, so it leans on the arm's residue being closed.

`tied_vertex::leaving_inside`, which EMBEDGATE asked for, is in main with
this PR.
