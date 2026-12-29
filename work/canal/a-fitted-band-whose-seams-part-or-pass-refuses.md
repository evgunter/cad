---
id: a-fitted-band-whose-seams-part-or-pass-refuses
kind: issue
title: A fillet refuses where its walls' seams part across the band at one vertex, or pass each other at every crossing, though the same solid drawn otherwise builds
status: open
opened: 2026-12-28
priority: P1
cost: M
---

A fitted band has one slit, which starts at a crossing of the edge
(`crates/sweep/src/blend/fitted.rs`, "Where the slit starts"). Two drawings
of a solid leave it nowhere to start, and refuse `BlendError::UnbuiltRun`:

- **`SeamsPart`.** A seam of each wall ends at the edge's one vertex, and
  they lie in two half-planes, so they cross the two trims at two places
  round the band. A ball of radius 10 mm with a 2 mm hole at (0, 1) mm
  whose seam is at -30 degrees, filleted at 1 mm. With the hole's seam at
  30 degrees it builds.
- **`SeamsPass`.** Whichever crossing the slit starts at, some trim meets
  its own wall's seams in another order than the edge does. The same ball
  with a boss of radius 4 mm at 8 mm from its axis, 11.5 degrees round from
  its seam, the boss's seam 1 or 2 degrees short of where its wall meets the
  half-plane of the ball's, filleted at 0.5 mm. With the seam 20 degrees on
  it builds.

Where the two places of the first are only a few tolerances apart, the same
drawing refuses as `SeamUnread` instead: a ball of radius
10 mm with a 2 mm hole at (1, 1e-5) mm whose seam ends where the ball's
does, at a tolerance of 1e-9 m.

The refusal says to draw a wall with its seam elsewhere, and that builds.
The rows are `two_seams_that_part_at_a_rims_one_vertex_refuse_by_name`,
`two_seams_a_few_tolerances_apart_at_a_rims_one_vertex_refuse_as_unread`
and `seams_that_pass_each_other_at_every_crossing_refuse_by_name`.

What stands in the way is that `cycle::carve` takes the crossings in one
order for both supports, and joins the two feet of each by a section of the
band. A slit from a strut's foot to a strut's foot at a place no seam meets
would serve both.

## Done when

Both build, at any place of the two seams.
