---
id: a-prism-with-a-joint-a-hair-off-tangent-does-not-shell
kind: issue
title: A prism whose line runs into its arc a hair off tangent does not shell
status: closed
opened: 2026-12-26
closed: 2026-12-29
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

## What PR 12076 left of it

Near a touch the azimuth is now the old corner's, carried
(`carried_corner`). Counted again on that branch, over the sketches of the
file above with each body's volume read against a closed form: walls of 0.5, 2
and 10 mm, sealed and with one end opened.

| ε | refused at 2 mm, decided | undecided | tangent |
|---|---|---|---|
| 1e-9 | 6 of 286 | 1 of 27 | 2 of 95 |
| 1e-6 | 1 of 74 | 1 of 36 | 1 of 80 |
| 1.37e-12 | 7 of 318 | 3 of 49 | 0 of 64 |

At 0.5 mm none refuses. Every body that is built has the volume it should.
Every one that refuses, at 2 mm and at 10, is a sketch whose arc the wall uses
up: its line no longer meets the moved arc, or the arc's ends have passed.

Left:

- **The tie outside the band of a touch.** `Branch` still compares the two
  azimuths by their distance from the old corner. On a joint δ off tangent
  that is about 2δ²r(r − t)/t, and the comparison is undecided out
  to 10 ε while the carry ends where the gap rδ²/2 leaves the band, so a wall
  thicker than some 0.8 r has joints that fall to neither. The sketches above
  hold none; the review's own prisms gave two at 1e-9 and 2 mm.
- **The words.** An arc that the wall uses up is told that the plane "does
  not cut this corner's circle transversally".

## What closed it

**`shell/axial-corner-pairs`: the corner keeps the sense its two curves cross
in** (`offset_axial::meet`), at the azimuth and in the profile alike. No
offset moves a centre or turns a line, so the two crossings stay mirror
images in one fixed line, and at the one the curves cross the one way round,
at the other the other. Nothing is compared by its distance from the old
corner. `shell_smooth_joints::a_plate_whose_line_runs_into_its_arc_a_hair_off_tangent_shells`
has the tie outside the band, and an arc that the wall uses up is refused
because its corners have passed, or because the surfaces have parted.

The reading that stood here before was near it: on which side of the pair's
foot the old corner stands is that sense, for a line and a circle.

As it stood: the profile solve beside this one already meets the
same tie: it asks on which side of the pair's foot the old corner stands
(`OffsetAxialRead::BranchSide`), which is of first order in δ. The azimuth
needs the same question, and where the separation itself is zero the foot is
the corner. Neither reads the class of the joint.
