---
id: a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses
kind: issue
title: a round wall refuses to shell where an inset parts one of its faces in two beside a straight cut, joins two into one, or uses one up
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Where a move refuses on a round wall's straight cut, the offset door takes that
line of cuts off, moves the rest and lays it again
(`crates/topo/src/cuts.rs`). It asks that the moved wall has the faces the wall
had, each once. Where the move parts one in two, makes two one, or uses one up,
`TakenOff::lay` says `Unlaid::PartLost`, and the door returns what the move
first refused on, as it did before cuts came off (`MovedCornersPass`,
`CornerSection` or `MovedEdgesMeet`).

The inset solid is an ordinary one in each of these. Runs have radius 10 mm and
the wall is 1 mm:

- an outline of four arcs, two corners at 40° to 50° either side of a through
  hole of 6 mm: the widened hole reaches both rulings, and the face between them
  is two, one at each end of the hole;
- an outline of six arcs, two corners at 30° either side of a branch of
  5.3 mm: both rulings leave the branch's loop, and the two faces between them,
  one at each end of the branch, are one;
- two holes that overlap along the run, a seam at their waist: a strip
  1.2 mm wide between them is used up.

A cavity whose wall has other faces needs `ShellNaming::inner` to say which
face has no twin, which has two, or which two share one: `crates/topo/src/moved_cells.rs`
says that for edges and vertices alone.
