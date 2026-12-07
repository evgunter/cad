---
id: region-ray-exhausted-folds-an-arcs-unsettled-reading
kind: issue
title: RegionRefusal::RayExhausted folds an arc's unsettled reading (a per-edge limit) into the walk's exhaustion, so the solid door routes it as GRAZED with the move recourse
status: open
opened: 2026-11-25
priority: P1
cost: M
---


Found in the delta review of PR 7748 (lane `inside-contain-small`),
which made a curved face's region exhaustion the solid door's
`PointInSolidError::RegionRayExhausted { face }`.

## The finding

`RegionRefusal::RayExhausted` (`crates/topo/src/region.rs`) has two
sources:

- `region::walk`: no path of the walk settled
  (`ray_walk::NoRaySettled`). This is an in-band reading of the point,
  and moving the point or the geometry is the repair.
- `region::circle_edge_hit`: `ConicHit::Unsettled`, one arc's own
  reading (`ConicArc::hit`) left the point unplaced, for example an
  ellipse edge's span walk running out of budget. This is a limit of one
  edge's reading, like `Uncrossable`, which the solid door states as
  `EdgeCarrierUnsupported` with `NOT_YET_ENDING`.

Both arrive as `RegionRayExhausted`. They are routed as the walk's:
`in_band`, census `WitnessGrazed`, validate `GRAZED` with
`MOVE_RECOURSE`, and the Boolean's `NoRaySettled` text.

## The two readings

- **Leave as is:** `circle_edge_hit`'s doc says that on a circle the
  nearest foot walks nothing, so `Unsettled` "does not arise". If so,
  only the walk feeds the arm, and the fold is harmless.
- **Split:** wherever an arc can answer `Unsettled` (an ellipse, or a
  conic the hit reads by a bounded walk), its refusal is a per-edge limit
  with its edge in hand. It should be `RegionRefusal::Unreadable`, or an
  arm of its own carrying the edge, read as a limit (`NOT_YET_ENDING`),
  not as an in-band graze whose recourse is to move the geometry.

## The repair

Decide whether `ConicHit::Unsettled` is reachable from `circle_edge_hit`'s
callers (sphere, torus and ruled `on_edge`). If it is, give it a per-edge
refusal and route it as a limit.

## 2026-12-06 — re-banded P1 (HELDRECORDS `stack-land`, PR 7481)

The P1 row `work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md`
is now parked on this one: its `ball ∖ tube` refuses here (pinned in
`a_tube_ending_on_a_ball::a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`).
A blocker takes the band of what waits on it.

## 2026-12-07 — more poses reach it (HELDRECORDS `rim-wrap`)

Since `heldrecords/rim-wrap` built the parting at a wrap edge, these poses
get past the parting's joins and refuse `EdgeInFace { gap:
Unread(Some(Curved(RegionRayExhausted { face }))) }` from `holding`'s
reading of a later arc's piece in a sphere face. The face is one the
parting has just given a slit or a division at the seam vertex:

- all six inside poses of `ball ∖ tube`
  (`a_tube_ending_on_a_ball::a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube`),
  the upright ones newly;
- the poled ball less the keel turned 1.2 about `x`, and the revolved
  ball less the keel turned 0.3
  (`a_closed_rider_lying_in_a_face::a_rim_on_a_sphere_divides_its_face`).

Which source feeds the arm here (the walk's `NoRaySettled`, or an arc's
`Unsettled`) was not split out.

## 2026-12-07 — what those re-pins can see (HELDRECORDS `rim-wrap`, review)

The eight `RegionRayExhausted` re-pins above (six `ball ∖ tube` poses,
two sphere keels) assert only the refusal. They cannot see the parting
surgery that ran before it, whether its join chose the right pass or
its division was sound, because the boolean refuses before the result
is read. Once this row lets those poses build, each wants its solids,
records and tiers pinned, and the pass choice is checked there for the
first time.
