---
id: a-claim-on-a-volume-stays-open-on-an-area-that-no-round-narrows
kind: issue
title: A claim on a volume, and a resolution, can stay open on a face's area that no round narrows
status: open
opened: 2026-12-26
priority: P1
cost: H
---

Read from the code by three designers (2026-12-26), and not run.

A volume's questions read the area in two places in `crates/topo/src/props.rs`:

- a resolution is metered as the flux width over three times the least area
  (`mean_boundary_displacement`), so an area enclosure that reaches zero
  leaves the meter infinite however narrow the flux is;
- a claim (`AtMost`, `AtLeast`, `Contains`) is widened by ε times the area's
  upper end (`BoundaryChange::at`), so an area read 10⁵ times too wide leaves
  a claim open that the model determines.

The walk ranks its work by flux width alone (`FaceWork::removable`), and the
patch lanes read a face's area once a call (`AreaRounds::Held`). So the budget
is spent on flux, which cannot help. The trimmed lane has a loop of its own for
this (`climb_area`), with a target that the lane chose.

## Done when

A question refines whatever its answer still waits on: the walk refines a
face's area, cell by cell, when the area is what keeps the question open, on
every lane, and by one mechanism. A steep-weight wall (the (11, 1) wall of
`a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area`) under a
claim that its true volume decides is the witness.

What a caller may ask of the area itself is
`a-measured-area-has-no-width-asked-of-it`, and is not this row's.
