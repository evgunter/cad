---
id: main-red-the-circles-slab-over-a-wide-box-stops-at-its-loops-own-meeting
kind: issue
title: Main red (slow set): the circle's slab over a wide box is refused at its loop's self-meeting, where the volume is pinned
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`sweep`'s
`a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`
(slow set) is red on main at `e45f81a1e0`, on one cell of its table:

    circle ±1e-6: pinned finish "VolumeUncomputable", got finish:
    NotFinished { findings: [LoopSelfMeetingUndecided { .., parts:
    [Edge(6v1), Edge(5v1)], why: Escalated(..) } ..

Every other cell reads as pinned. The slab still refuses at its finish, by a
finding that is asked before the volume; the test cuts the text there, so
whether the volume's finding is still behind it is not read.

The test also takes 351 s here. It took 61 s on a hosted run at
`fb96e7c9d7`, another machine.

## Range and cause

- Green at `fb96e7c9d7` (hosted run 51522153097), PR 10346's head.
- `LoopSelfMeetingUndecided` came to main in PR 9830 (`bae3de2f19`,
  RESTFRONT's loop crossing), after that head and before `e45f81a1e0`. No
  older tree can give this answer. Main at `bae3de2f19` was not run.

## What closes it

Two edges of one planar face's loop are read as perhaps meeting over a box
`1e-6` either side. The slab of a circle meets itself nowhere, at any member,
and over the row's narrow box it finishes. Which face and edges they are is
not traced. Decide whether that arm can read the two apart over this box. If it can, fix it there. If not, re-pin the cell to
the new finding, with the cause in the test's doc.
