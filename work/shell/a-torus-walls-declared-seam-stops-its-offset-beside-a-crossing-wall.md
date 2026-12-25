---
id: a-torus-walls-declared-seam-stops-its-offset-beside-a-crossing-wall
kind: issue
title: a ring united with a rod cannot be shelled: the torus wall's split edges keep a declared sketch record its offset cannot carry
status: review
opened: 2026-12-24
priority: P1
cost: M
branch: shell/torus-declared-seam
pr: 10954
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

## What a fix has to decide

Whether the per-chart door re-authors a declared arc on a torus as the axial
door's `reauthor` does (concentric, by the tube's change of radius), or demotes
the record to the chart image that the edge's locus already is.
