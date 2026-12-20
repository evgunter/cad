---
id: a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose
kind: issue
title: A cone × sphere tangency beside a crossing refuses Pinched at the pose, where the crossing's Krawczyk claim could decide it a node
status: open
opened: 2026-12-17
priority: P3
cost: M
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (branch `sectcone/crossing-tangency`), a narrowing of that row.

A cone × sphere pose whose foot tangency `|g±| − R` is decided Zero beside another component (the other line nearer than `R`, or the apex inside the ball) refuses the section `Pinched { kc_sphere_tangency }` (`pair_section/cones.rs`, the `ConeStance::Sheets if pose.tangent.is_some()` arm, `SphereTangency::Crossing`). The pose cannot tell a touch beside other components from a node there. So no sphere's crossing reaches the march that now ends arcs at crossing tangencies (`ssi::crossing`).

The crossing's claim reads a sphere as well as a cylinder or a cone (`crossing::Quadric::of`), and it tells a node from a touch by the sign of the bordered determinant. The pose could list such a foot as a node where that claim, over a cube about the foot, reads `Node`, and as a touch where it reads `Touch`. The sweep has to list the crossing's rays (`ruling::Crossing`'s `NodeEnds`) for the march's arcs to end at. No row exercises this pose's carry today.
