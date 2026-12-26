---
id: a-forced-split-on-a-long-spheroid-can-refuse-as-folded
kind: issue
title: Splitting every side of a long spheroid's zone refuses FoldedTriangle where its sphere's meshes
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Where two faces make one side, `join.rs`'s `point_at` splits it, on a
spheroid at the surface point on the ray from the centre through the
side's midpoint. That is the sphere's foot under the stretch. A stretch
keeps which side of a plane a point is on, and does not keep the angle
between a triangle's normal and the surface's, which is what
`validate::folded` reads. So a piece can read folded on the spheroid where
it does not on the sphere.

**Found** by the review of PR 11524, on one body: the zone from latitude
−0.5 to 0.9 over 2 rad, radii 1 and 10, with every inside side split by the
tests' own switch. It refuses `FoldedTriangle` at δ 0.3, 0.1 and 0.03. The
round zone, and radii 1:2, 2:1 and 10:1, mesh. Held in
`join::tests::a_forced_split_of_a_long_spheroids_zone_refuses_as_folded`.

It is a typed refusal and never a bad mesh. No body has been found that
meets it without the switch, in 567 meshes of the review's.

**A better point is thinkable and not known to be better.** The nearest
point to the midpoint is the root of a quartic, by a few of Newton's steps
from the ray's point. On the sphere it is the same point. Whether its
pieces fold less was not measured, and that is the first thing to do.
