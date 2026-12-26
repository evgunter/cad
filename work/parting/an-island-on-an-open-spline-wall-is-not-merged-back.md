---
id: an-island-on-an-open-spline-wall-is-not-merged-back
kind: issue
title: An island on an open spline wall is not merged back: its last rim edge has no bridge on the wall
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
branch: parting/island-merge
---


## What

Two faces of one surface that meet round a whole ring merge edge by edge.
The last rim edge left has both ends free: a ring of the face holding
nothing but itself. It goes by way of a bridge from the face's outline
(`crates/topo/src/strut.rs`), which `mekr` mints as a line chord. A chord
lies in a plane's face and in no curved one's, so
`Body::plan_strut_prune` refuses `StrutRefusal::Curved` there, and the run
keeps its cut as a recorded skip (`MergeCoplanarError::PeriodClosure`).

So a spline wall with a piece cut out of its middle and put back keeps the
piece's rim. The body is right and has edges it does not need. A sphere's
and a spindle sheet's islands are the same. Pinned by
`merge_faces::spline_rows::an_island_in_an_open_spline_wall_is_left_as_it_stands`.

## Done when

The last rim edge of an island goes from a curved face, by a bridge that
lies in it or by an operator that needs none, and the merged body is the
one with no cut.

## Closed

No bridge is made, on any surface. `Body::delete_lone_ring`
(`crates/topo/src/strut.rs`) takes the ring and its vertex out in one step,
which is what `mekr` then `kev` leave, and `Body::plan_strut_prune` refuses
such a strut only where the face's chart needs one of its ends or where the
strut is the whole of the face's outline. A rim that is one closed edge ends
in the same step.

The witnesses, each back to the body with no cut:

- `merge_faces::spline_rows::an_island_in_an_open_spline_wall_merges_back`,
  with the contact records on the rim, and
  `a_dome_merged_back_is_the_domed_cube_at_rest`;
- `an_island_of_a_closed_sheet_merges_back` (sweep): a ball, by four sides
  and by one circle, a lemon's spindle sheet, and the half-turned walls of a
  cylinder and of a ring.

An island in a one-band wall that closes its own whole turn stays, for the
reason `work/lathe/a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip.md`
gives: the wall's own seam refuses the run.
