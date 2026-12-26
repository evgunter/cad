---
id: a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through
kind: issue
title: A shell whose moved loop runs clear of the old edge refuses with "There is no way through yet", where a thinner wall builds
status: open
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

The refusal is right and its words are not. The two seams pass each other on
the loop where `(1.5 + t)·sin 0.6 > (10 - t)·sin 0.1`, from `t = 0.23` mm, so
at 2.5 mm the body has no edge between them to follow. A wall of 0.2 mm shells
to the right volume, and so does a wall of 2.5 mm with both seams at 0. At
0.5 and 1.5 mm the same body refuses `MovedCornersPass`, whose words name both
ways out.

`ReplaceFaceError::EdgeSection` with `SectionVerdict::NoBranch` is raised for
the edge's section (`offset_derive::section_marched`) and is returned from
`replace_face::offset_charts_staged` before the corners' order is read
(`replace_face::corners_in_order`). Reading the section again over a ball that holds
the corners finds no branch either.

## Done when

The refusal names the ways out that exist, or says that the seams passed.
