---
id: a-crossing-at-a-riders-own-end-refuses-end-on-boundary
kind: issue
title: An edge-edge record whose meeting is the rider's own end refuses EndOnBoundary at the division, where a vertex-on-edge record of that end now rests it on a vertex of the boundary
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P3
cost: E
---


Found by `heldrecords/rim-wrap` (2026-12-07), in its sweep for the
configuration it builds: an end of an edge lying in a face that touches
the inside of an edge of the face's boundary.

## What

`boolean/slit.rs` `part_riders` now rests such an end on a vertex where
a vertex-on-edge record names the touch (`rest_on_boundary`): the
boundary edge is divided at the end's point and the record becomes a
vertex-vertex record, which the parting joins. The same touch named by
an edge-edge record of the rider and the boundary edge, read by the
division of a rider that runs on past the face, still refuses:
`crossing_named` reads the meeting with `meet`, and where it lies at the
rider's own end (`Hit::End`, not `Hit::On`) it returns
`EdgeInFaceGap::EndOnBoundary`.

No suite reaches that arm on main at the time of filing: every pose that
refused `EndOnBoundary` in `a_closed_rider_lying_in_a_face`,
`a_tube_ending_on_a_ball` and `pi_seam_and_kiss_through_the_boolean`
carried a vertex-on-edge record. So this is a gap in reach, not a
measured refusal.

## Done when

A pose whose carry records the touch edge-edge is built or found, and
either the division rests the end on a vertex of the boundary (dividing
the boundary edge there, a vertex-vertex record the parting joins), or
the refusal is pinned with the reason the record kind changes the answer.

## Closed (2026-12-24, tracker clean-up): merged into `one-reading-for-an-end-touching-a-boundary-edge`

It is that row's third site, and the one reading owed there reaches it.
