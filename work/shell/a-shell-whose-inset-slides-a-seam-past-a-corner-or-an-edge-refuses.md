---
id: a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses
kind: issue
title: a tee or a cross-drilled rod does not shell where the inset slides a pipe's seam past another seam, off the loop, or into a hole
status: review
opened: 2026-12-24
priority: P1
cost: H
branch: shell/seam-slides
pr: 11443
---

Found by `shell/marched-moved-edge`; the last two by its review.

Insetting two crossing walls moves their loop, and a wall's seam does not move with
it: the seam stays at its own angle. So the seam's place on the loop slides, and
three things can happen to it that change which edges the inset body has. Each
refuses typed, and each solid is an ordinary part. The seams are where the charts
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

A fix makes the moved face's edges afresh where a seam's place on the loop changes:
two vertices that pass each other end in the other order, a seam that leaves the
loop runs whole from cap to cap and the loop loses its corner, and a seam that runs
into a hole is cut in two by it, with a corner on the loop at each cut. A seam is
the chart's own, so turning the moved wall's chart until its seam stands clear of
every loop would answer all three without a new cell.
