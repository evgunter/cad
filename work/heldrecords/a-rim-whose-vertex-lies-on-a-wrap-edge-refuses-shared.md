---
id: a-rim-whose-vertex-lies-on-a-wrap-edge-refuses-shared
kind: issue
title: A rim lying in a curved face whose vertex lies on the face's wrap edge refuses Shared: its end joins a vertex the face's loop passes twice, which the parting reads as two ends
status: closed
opened: 2026-11-25
priority: P1
cost: M
closed: 2026-12-07
---


Found by `heldrecords/parting-division` (2026-11-25), on
`heldrecords/split-on` at `80f11deb86` with that branch's narrowed
`CurvedFace` gate, at the default ε. Before it these refused
`CurvedFace` ahead of the surgery; now they reach it and refuse
`EdgeInFace { gap: Shared }`, pinned by
`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs`
`a_rim_whose_vertex_lies_on_a_wrap_edge_refuses_there`:

- the tube of radii 1 and 2 about `y` less the full revolve of
  `(1, .5), (1.2, .7), (1.2, .3)`: a closed circle in the bore;
- the solid torus `R = 3, r = 1` about `y` less the full revolve of
  `(3, 1), (2.8, .6), (3.2, .6)`, and a quarter turn of it;
- SECT's torus `R = 2, r = 1` less the puck `ρ ≤ 2.5`,
  `y ∈ [0, √3/2]` (its top rim the parallel at tube angle `π/3`), as
  built and turned 1 rad about `y`
  (`a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs`,
  2026-11-20 note).

## What

The rim's vertex lies on the face's wrap edge, an edge both of whose
halves bound the face, so a vertex-vertex record joins the rim's end
to a vertex the face's loop passes twice. `boolean/slit.rs`
`part_riders` lists a closed edge's one vertex as both its ends, so
`joined` holds the pair twice; `part`'s second joint finds the end
already fused (`loop_leaving` of it is empty) and refuses `Shared`. An
open arc ending on the wrap edge refuses the same way at its joint.

The words are true (the end lies on the face's loop more than once),
but the configuration is ordinary. The rim runs once round the face's
chart from one side of the wrap edge to the other, so the face divides
there. The two copies of the end belong one to each side of the wrap
edge, read by which of the two passes of the loop each copy's
half-edges leave along.

## Done when

A rim whose vertex lies on a wrap edge divides the face, each end
parted or joined at the pass of the loop on its own side. The rows
above build at their closed forms with tiers 3 and 3′ at three ε, or
meet `PartsTouch` where they part the result into pieces: the torus
less the puck does (`∩ = 13.381483883`).

## 2026-12-06 — two gaps, and two sphere poses join (PR 7481 on main)

On main's records the rim's vertex on the wrap edge is read before its
joins. The tube's bore, the torus's top parallel (full and quarter turn)
and the puck as built now refuse `EndOnBoundary`, since a carried record
puts the vertex on the inside of the wrap edge
(`boolean/slit.rs`, `touches_boundary_between`). The puck turned 1 rad
still refuses `Shared`. Two poses of `a_rim_on_a_sphere_divides_its_face`
that divided their lunes on the branch before it took main now refuse
`Shared` too: the poled ball's keel turned 1.2 about `x`, and the
revolved ball's turned 0.3, each with an arc ending on the face's wrap
meridian. Against main they were refused before (`Curved`) and are
refused still. Pinned in
`a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_refuses_there`
and `::a_rim_on_a_sphere_divides_its_face`.

## 2026-12-06 — re-banded P1 (HELDRECORDS `stack-land`, PR 7481)

The P1 row `work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md`
is now parked on this one: its `ball ∖ tube` refuses here (pinned in
`a_tube_ending_on_a_ball::a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`).
A blocker takes the band of what waits on it.

## 2026-12-07 — the face divides at the wrap edge (HELDRECORDS `rim-wrap`)

Built in `boolean/slit.rs` on `heldrecords/rim-wrap`. The class started
in `part`, which read *the* half-edge of the face's loops leaving a
vertex and refused `Shared` where there were two. Now:

- an end a vertex-on-edge record puts inside an edge of the face's
  boundary rests on a vertex there (`rest_on_boundary`): the edge is
  divided at the end's point, the record becomes vertex-vertex, and a
  record resting another vertex on that edge goes to the piece holding
  it. This is what the `EndOnBoundary` poses were: the same
  configuration, read before the wrap edge had a vertex at the rim;
- where the face's loops pass the end's vertex (or the vertex it joins)
  more than once, the pass is the one whose corner holds the way the
  edge leaves the end (`pass_into`, decision `RiderPass`);
- a closed rim joined twice at one vertex joins its start at one pass
  and parts its end off at the other as a copy (`mev_null`, `kemr`,
  `mfkrh`). The face divides, and the vertex becomes two, one per wedge:
  a second fuse would leave one vertex with two orbits, which tier 1
  refuses.

Measured at the default ε, 1e-6 and 1e-12
(`a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`,
renamed from `…_refuses_there`):

- the tube less the bore keel builds, tiers 1, 3 and 3′, one edge–edge
  record, at `3π − 2π·(3.4/3)·0.04 = 9.139940227`;
- the torus `R = 3, r = 1` less the full top-parallel keel builds the
  same way at `6π² − 2π·3·0.08 = 57.709661933`;
- the torus less the puck, as built and turned 1 rad, meets
  `PartsTouch` (its `∩` builds at `13.381483883`);
- the quarter turn of the top-parallel keel, an open arc from the wrap
  edge into the face, leaves a slit in the torus face and refuses
  `CurvedFace`. That is the gate's own reason (a slit in a curved face
  is not measured), not this row's class;
- the two sphere poses of `a_rim_on_a_sphere_divides_its_face` (the
  poled ball's keel turned 1.2 about `x`, the revolved ball's turned
  0.3) join at the wrap edge and then refuse a later arc's reading in
  the face: `Unread(Curved(RegionRayExhausted))`, the region walk
  settling no path
  (`work/inside/region-ray-exhausted-folds-an-arcs-unsettled-reading.md`).
