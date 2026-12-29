---
id: a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses
kind: issue
title: a tee or a cross-drilled rod does not shell where the inset slides a pipe's seam past another seam, off the loop, or into a hole
status: closed
opened: 2026-12-24
priority: P1
cost: H
branch: shell/seam-slides
closed: 2026-12-25
pr: 11443
---

Found by `shell/marched-moved-edge`; the last two by its review.

Insetting two crossing walls moves their loop, and a wall's seam does not move with
it: the seam stays at its own angle. So the seam's place on the loop slides, and
three things can happen to it that change which edges the inset body has. Each
refused typed, and each solid is an ordinary part. The seams are where the charts
were cut, and no user drew them, so the ways out that the refusals give (a thinner
wall, or a round wall turned so that its seam stands clear) work round a limit of
the topology that the kernel chose. Runs below have radius 10 mm.

- **Past the other pipe's seam** (`ReplaceFaceError::MovedCornersPass`, read by
  `corners_in_order`; `shell_pipe_tee::a_shell_that_slides_one_seam_past_another_refuses`).
  A branch of radius 6 mm, its axis 2 mm off the run's and its seam turned 0.4 rad,
  shelled by 1 mm. The branch's seam meets the loop at `y = 2 − 6·sin 0.4 = −0.34`
  mm, and the inset branch's at `2 − 5·sin 0.4 = +0.05` mm. The run's seam is at
  `y = 0` on both.
- **Off the loop** (`CornerVerdict::NoRoot`;
  `shell_pipe_tee::a_seam_that_leaves_the_loop_refuses`). A run's seam at
  `sin β = 0.595` crosses a branch of radius 6 mm at `y = 5.95` mm; inset by 0.5 mm
  it is at `y = 5.65` mm, and the branch reaches 5.5 mm.
- **Into a hole it stood clear of** (`ReplaceFaceError::MovedEdgesMeet`, read by
  `moved_edges_apart`;
  `shell_pipe_tee::a_seam_the_inset_moves_into_a_hole_refuses`). A run less a
  through hole of radius 6 mm, shelled by 1 mm, its seam at `β` from the hole's
  axis: the seam passes the hole where `10·sin β > 6`, and on the inset walls, of
  radii 9 and 7, runs into it where `9·sin β < 7`. So every `β` from 37° to 51°
  refuses, which is one rod in seven or so of those whose seam nobody placed.

## Built (`shell/seam-slides`)

Each cut stays at its own angle. Where the move refuses on a cut, that line of
cuts is taken off, the rest of the wall moves, and it is laid again between the
loops the moved wall has (`crates/topo/src/cuts.rs`). The door returns which edge
of the result came from which of the operand (`crates/topo/src/moved_cells.rs`),
and the shell's record and its names read that. All three cases shell, closed and
opened.
The rows named above are now
`a_shell_that_slides_one_seam_past_another_builds`,
`a_seam_that_leaves_the_loop_runs_whole` and
`a_seam_the_inset_moves_into_a_hole_is_cut_by_it`, all in `shell_pipe_tee`.

The chart was not turned to clear the seam, which this row had proposed: a wall
keeps the cuts its author wrote.

What still refuses is filed:
`a-cut-that-touches-a-moved-hole-away-from-a-corner-refuses`,
`two-seams-that-end-at-one-loop-vertex-part-when-shelled`,
`a-keyed-shaft-whose-inset-slides-a-seam-into-the-keyway-refuses`,
`a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses`,
`a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed` (its last
body), and, for a body read back from STEP where each cut that could come off parts two arcs
of one loop,
`work/honejoin/two-arcs-that-a-file-states-on-splines-of-their-own-do-not-join.md`.
A name that a cavity keeps and that then stands elsewhere is
`two-arcs-of-a-loop-whose-corners-pass-each-other-trade-places`.
