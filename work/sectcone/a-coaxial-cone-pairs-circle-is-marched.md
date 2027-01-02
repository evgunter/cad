---
id: a-coaxial-cone-pairs-circle-is-marched
kind: issue
title: two coaxial cones' section is a circle, and the section value answers the general rung for it
status: closed
opened: 2026-12-24
priority: P2
cost: E
branch: sectcone/coaxial-cones-circle
pr: 12016
closed: 2026-12-28
---

Found by `shell/marched-moved-edge`.

Two cones on one axis with different half-angles meet in circles about it, as a
coaxial cone and torus do, which have a closed form (`cone_torus_section`). The
section value lists the cone pair's components as `ClassCarrier::General`, so a
coaxial rim is carried as a fit. `topo::replace_face_offset` of one cone of a
tube with two (`verbs_offd::a_cone_moves_along_its_cone_neighbour`) then stores a
spline where the operand held a circle: right to within ε, but no longer read as
a circle by anything that asks for one, and over a minute's march in a dev build.

## Built (`sectcone/coaxial-cones-circle`, PR 12016)

The cone pair's pose reads two apertures on one axis
(`pair_section/cones.rs` `coaxial_cone_circles`,
`ConeDecision::ConesCoaxial` across the tilt's swing over the listed
circles) and lists both circles of `tan α₁|h| = tan α₂|h − c|` in closed
form, as it lists a coaxial wall's: `ClassCarrier::Closed` loops winding
about both cones, each radius decided off the band of a point
(`ConeDecision::CoaxialCircleRadius`). A pose whose coaxial reading is in
band, or whose region lists no circle, is swept as on main (the review's
fix pass). `verbs_offd::a_cone_moves_along_its_cone_neighbour`
stores its rim as a circle and left the slow set. Two cones through one
apex on one axis stay `Unclassified`, as on main
(`three-cone-poses-have-no-section`); the circle's second closed form
(step import's) is `a-coaxial-cone-pairs-circle-has-two-closed-forms`; the
window's unbounded pad near one aperture is
`a-coaxial-cone-pairs-circle-pad-grows-without-bound-as-its-apertures-close`.
