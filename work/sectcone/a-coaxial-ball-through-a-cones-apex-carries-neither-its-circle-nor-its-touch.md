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
(`crates/geom-brep/src/pair_section/door_value.rs:206`): the circle a
loop, the apex a point with no carrier (`NoCarrier::ApexTouch`, under
`kc_apex_on_partner`). `PairSection::carry` refuses wherever a component
has no carrier, so the circle's germs refuse
`GermSectionUnbuilt { why: Carry(Unminted(ApexTouch)) }` where the apex
touch alone would refuse at the apex's pierce. Before the unit the table
held nothing for the pair and the apex's pierce refused
`CurvedBooleanUnsupported` on the sphere. Pinned by sweep
`a_cone_with_a_ball_or_a_cone_in_every_order::a_ball_on_the_cones_axis_or_a_parallel_cone_through_its_apex_refuses_typed_in_every_order`.

Plane × cone's apex touch carries nothing for the same reason, but there
it is the whole section.

## Done when

The circle carries beside a touch that mints nothing (the carry carries
the components that have a carrier and the touch is read at the apex's
pierce), or the page says why the two must refuse together.
