---
id: main-red-two-cones-through-one-apex-refuse-at-1e-6
kind: issue
title: main-red at 1e-6: two_cones_through_one_apex_build_across_the_pose_families
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `shell/open-conic` (2026-12-24). The row passes at 1e-9 and
1e-12 and fails at `CAD_TOLERANCE_EPS=1e-6`, on that branch and on main
(`4e73077ff`) with the same message:

`10/10, near-coaxial, tipped: the intersection Escalated { decision:
Coincidence(SectorSide, Moot), margin -4.887e-6, band 1e-6 / 1e-5,
predicate geom_brep::WallRead::Departure }`
(`crates/sweep/tests/a_cone_apex_meets_a_vertex.rs`,
`two_cones_through_one_apex_build_across_the_pose_families`).

The near-coaxial pose's walls part by less than the band at 1e-6. Either
the pose is out of the row's reach at that ε and the row should say so,
or the sector reading's lever is short there.
