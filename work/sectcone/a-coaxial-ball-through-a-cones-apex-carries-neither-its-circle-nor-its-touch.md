---
id: a-coaxial-ball-through-a-cones-apex-carries-neither-its-circle-nor-its-touch
kind: issue
title: A ball centred on a cone's axis through its apex lists its circle and its apex touch, and the carry refuses both
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [the-cone-poses-read-elsewhere-have-no-germ-frame]
---



Filed by `the-cone-poses-read-elsewhere-have-no-germ-frame` (branch
`sectcone/elsewhere-cone-poses`).

A sphere centred on a cone's axis whose surface passes through the apex
meets the double cone in one circle and touches it at the apex (the
sphere's tangent plane there is square to the axis, where the cone's form
is definite). The pair's door lists both
(`crates/geom-brep/src/pair_section/door_value.rs:207`): the circle a
loop, the apex a point with no carrier (`NoCarrier::ApexTouch`, under
the row it was decided on, `kos_apex_station`,
`Coincident::SphereThroughApex`; a torus through the apex likewise,
`kot_apex_station`). `PairSection::carry` refuses wherever a component
has no carrier, so the circle's germs refuse
`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }` where the apex
touch alone would refuse at the apex's pierce. Before the unit the table
held nothing for the pair and the apex's pierce refused
`CurvedBooleanUnsupported` on the sphere. Pinned by sweep
`a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order`.

Plane × cone's apex touch carries nothing for the same reason, but there
it is the whole section.

**The apex need not be on any face.** The door reads the surfaces, not
the faces, so it lists the apex touch wherever the sphere passes through
the cone's apex, on a face or not. A plate `[−2, 2] × [−0.2, ½] × [−2, 2]`
less a 45° tool with its apex at `(0, −½, 0)` has a conical through hole
whose apex stands in the air under the plate. A ball of radius `0.7`
about `(0, 0.2, 0)` passes through that apex and crosses the hole's wall
in its circle at station `0.2`. Every op in either order refuses
`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }`, naming a touch
that lies on no face. On main it refused `GermFrameUnsupported`. A ball of
radius `1.3` about `(0, 0.8, 0)` also passes through that apex, but holds
the hole's whole wall, so no germ of the pair reaches the join. Its
interior-loop guard refuses `CurvedPairUnsupported` in every run. The
guard reads the door's section, whose apex touch is the apex coincidence
(`section_cert::of_pair_section`). Both poses come from PR 10139's review
probe. Neither is wrong: each is a typed refusal, and neither built on
main. A fix that carries the circle beside the touch should list the
touch only where the apex lies on a face of the cone's operand, or read
it at the apex's pierce, so that a touch in the air refuses nothing.

## 2026-12-25: the ball that holds the whole wall builds

The ball of radius `1.3` about `(0, 0.8, 0)` builds every op in either
order, in place and moved, at ε 1e-9, 1e-6 and 1.37e-12, each held to the
oracle of `a_ball_holding_a_conical_holes_whole_wall_builds_every_op_in_either_order`
(sweep, `the_cone_poses_read_elsewhere_build_through_their_door`), where it
now is. The section still refuses the apex touch. Since PR 10298 the
guard asks the two faces too where the section refuses
(`ops::pair_verdict`, `faces_first::clears`), and they hold no loop. With
that reading switched off the pair refuses `CurvedPairUnsupported` again. So
that half of "Done when" holds, by the faces and not by the carry.

The ball of radius `0.7` about `(0, 0.2, 0)` still refuses
`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }` in every run at the
three ε, pinned by `a_ball_through_a_conical_holes_apex_in_the_air_refuses_typed`:
its circle is on the wall, so its germs need the carry. That is what is left
here.

## 2026-12-26: it is every touch beside a crossing, not the coaxial ball alone (SPLITDOOR, `splitdoor/apex-one-home`)

A cone's tip *resting* on a curved face now builds: `vtxfac`'s gate on a
touch is gone, the pierce mints no germ there, and the certificate reads
the touch as the apex vertex's own. What still refuses is a touch whose
pair also crosses somewhere the germs need the carry, and it refuses here,
`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }`, in every op and
order: a cone standing *inside* a ball, a rod or a second cone with its tip
on the wall from within, and running out of it farther down. Measured in
general pose, the wall's normal 0.1 off the cone's axis at half-angles 30°
and 45° and 0.9 off it at 30°, the tip inside the face and on its edge, at ε
1e-6, and at 0.1 at 1e-9. The pierce asks nothing of the touch any more, so
the carry is the next stop; what lies past it is unmeasured.

## Done when

The circle carries beside a touch that mints nothing (the carry carries
the components that have a carrier and the touch is read at the apex's
pierce), or the page says why the two must refuse together. Either way
the conical hole's ball through its virtual apex (above) builds, or its
refusal names something on a face.
