---
id: a-coaxial-cone-pairs-circle-is-marched
kind: issue
title: two coaxial cones' section is a circle, and the section value answers the general rung for it
status: dispatched
opened: 2026-12-24
priority: P2
cost: E
branch: sectcone/coaxial-cones-circle
---

Found by `shell/marched-moved-edge`.

Two cones on one axis with different half-angles meet in circles about it, as a
coaxial cone and torus do, which have a closed form (`cone_torus_section`). The
section value lists the cone pair's components as `ClassCarrier::General`, so a
coaxial rim is carried as a fit. `topo::replace_face_offset` of one cone of a
tube with two (`verbs_offd::a_cone_moves_along_its_cone_neighbour`) then stores a
spline where the operand held a circle: right to within ε, but no longer read as
a circle by anything that asks for one, and over a minute's march in a dev build.
