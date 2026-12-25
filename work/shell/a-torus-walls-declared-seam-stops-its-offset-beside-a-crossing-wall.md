---
id: a-torus-walls-declared-seam-stops-its-offset-beside-a-crossing-wall
kind: issue
title: a ring united with a rod cannot be shelled: the torus wall's split edges keep a declared sketch record its offset cannot carry
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: shell/torus-declared-seam
---

Found by `shell/marched-moved-edge`.

`topo::shell` by 1 mm of a ring (radii 20 and 5) united with a rod of radius 2.5
along `x` refuses on the torus face:

> `CarrierLaneUnsupported`: its declared sketch record cannot follow the face,
> whose offset is not a rigid shift

So do a ring united with a ball of radius 7 on its spine circle, two rings, and a
ring with a frustum. The refusal is `carried_declaration`'s
(`crates/topo/src/replace_face.rs`, `plan_edge`), on an edge of the torus alone.
The edges between the two walls are not what stops it: the section of a rod and
a torus re-derives through the march
(`replace_face::pose_reach_rows::an_edge_on_a_marched_section_continues_on_the_moved_one`).
A ring alone shells, through the axial door, which re-authors the record.

## Decided

The per-chart door draws the record again, by the axial door's `reauthor`, which
now has one home in `crates/topo/src/offset_restate.rs`. The record is the
source of truth for the edge and an offset carries it (`docs/PCURVE-UNIFY-DESIGN.md`,
U2 and Q3), so dropping it would retire that clause.

The records in the way are the ring's two circles of latitude, each a sketch
point turned about the axis (`MappedSource::RevolvedPoint`). An offset moves the
point in its sketch and leaves the axis. Behind the refusal there was nothing
else: the four bodies shell with it gone. Two more families had the same
refusal, and shell or move now: a bent rod (`path_sweep`), and an elbow, whose
records also end elsewhere when its cap moves.

Rows: `crates/sweep/tests/shell_pipe_tee.rs`. The volume does not see a record,
so they read each one against its edge's carrier and faces
(`records_run_their_edges`).

## What the per-chart door still refuses

- A sketch arc whose edge's ends move along it. The one body found with such
  records is a lofted cylinder, whose end rims do not reach the arm: its walls'
  own offset stops first.
- A sketch segment, or a swept point's strut, on an edge whose transport is no
  rigid shift.

No body built today reaches either as a whole offset, so neither is lifted.
