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

## Done when

The circle carries beside a touch that mints nothing (the carry carries
the components that have a carrier and the touch is read at the apex's
pierce), or the page says why the two must refuse together. Either way
the conical hole's ball through its virtual apex (above) builds, or its
refusal names something on a face.
