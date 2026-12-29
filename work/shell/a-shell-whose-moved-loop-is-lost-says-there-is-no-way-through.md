---
id: a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through
kind: issue
title: A shell whose seams pass each other can lose its moved loop first, and refuses with "There is no way through yet", where a thinner wall builds
status: closed
closed: 2026-12-29
pr: 12102
opened: 2026-12-26
priority: P2
cost: E
refs: [a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses]
---

Found by `shell/drilled-rod-vertex`. A run of radius 10 mm less a through hole
of radius 1.5 mm crossing it at 60°, the hole's seam at 0.6 rad and the run's
at 0.1 rad, shelled by 2.5 mm, refuses:

> the offset cylindrical face meets a cylindrical neighbour along a curve the
> kernel cannot state: the moved surface no longer meets the neighbour there.
> There is no way through yet

This body is right to refuse, and its words are not. The two seams pass each other on
the loop where `(1.5 + t)·sin 0.6 > (10 - t)·sin 0.1`, from `t = 0.23` mm, so
at 2.5 mm the body has no edge between them to follow. A wall of 0.2 mm shells
to the right volume, and so does a wall of 2.5 mm with both seams at 0. At
0.5 and 1.5 mm the same body refuses `MovedCornersPass`, whose words name both
ways out. Written to STEP and read back, the 2.5 mm body refuses
`MovedCornersPass` too.

**The verdict alone does not say that seams passed.** The same `NoBranch` comes
from bodies whose seams keep their order, where the refusal itself is wrong:
cause 4 of
`work/shell/a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed.md`.

`ReplaceFaceError::EdgeSection` with `SectionVerdict::NoBranch` is raised for
the edge's section (`offset_derive::section_marched`) and is returned from
`replace_face::offset_charts_staged` before the corners' order is read
(`replace_face::corners_in_order`). Reading the section again over a ball that holds
the corners finds no branch either.

## Done when

Where the seams did pass, read as an order of its own and not off the verdict,
the refusal says so and names the ways out. Where they did not, it does not say
that they did.

## Closed

The 60° body refuses `MovedCornersPass`, which names the seams and both ways
out (`shell_pipe_tee::two_seams_that_pass_on_a_slanted_loop_refuse`), and so do
22 of the 22 bodies whose seams pass that the review of PR 12102 drew. The
section's component is no longer lost by its direction at one foot
(`offset_derive::continuing_at`), so the corners' order is read. Bodies whose
seams keep their order and that refuse in these words still are
`work/shell/a-moved-loop-that-its-ball-cut-open-refuses-as-if-its-corners-passed.md`.
