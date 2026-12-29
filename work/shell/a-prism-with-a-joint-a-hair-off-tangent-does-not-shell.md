---
id: a-prism-with-a-joint-a-hair-off-tangent-does-not-shell
kind: issue
title: A prism whose line runs into its arc a hair off tangent does not shell
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
branch: shell/axial-corner-pairs
---

Found by the review of PR 10868, which builds these prisms: a line drawn into
an arc, tangent, typed to 4 to 9 decimals and extruded 0.5
(`crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`, its sketches
at turns 0 and 0.7).

## What

`topo::shell` by 0.002. Refused of tried:

| ε | joint decided | joint undecided |
|---|---|---|
| 1e-9 | 173 of 381 | 27 of 27 |
| 1e-6 | 44 of 154 | 36 of 36 |
| 1.37e-12 | 293 of 382 | 49 of 49 |

The decided ones refused as often before an undecided joint was legal: 173 of
379 at 1e-9. A joint that reads exactly tangent shells.

## Where it is asked

At the azimuth of the joint's corners, in the axial corner solve
(`crates/topo/src/offset_axial.rs`, the arm of one meridian plane). The moved
plane meets the corner's moved circle at two azimuths, one each side of the
plane's foot. With both walls moved by one distance t, on a joint δ off
tangent and an arc of radius r, they stand about 2δ·√(r(r − t)) apart.

- `Azimuth` decided zero ("does not cut this corner's circle transversally"):
  that separation is within the band. 142 of the 293 decided and 39 of the 49
  undecided at 1.37e-12. The two azimuths are then one point to within ε, and
  it is refused.
- `Branch` decided zero ("stand the same distance from the corner being
  moved") or in the band: 151 of the 293, 10 of the 49. The two are compared
  by how far each lies from the old corner, which is t away across the wall,
  so the comparison is of second order: about 2δ²r²/t. At t = 2 mm it is
  within 1e-9 for every δ·r under a micron, where the azimuths themselves
  stand well apart.

A joint that states or reads a tangency takes another way there: `touches`
carries the corner's azimuth, and asks only that the moved plane still passes
through it.

## What closes it

By reading; not tried. The profile solve beside this one already meets the
same tie: it asks on which side of the pair's foot the old corner stands
(`OffsetAxialRead::BranchSide`), which is of first order in δ. The azimuth
needs the same question, and where the separation itself is zero the foot is
the corner, as `tangent_foot` answers there. Neither reads the class of the
joint.
