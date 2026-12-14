---
id: the-offset-lane-reads-plane-cylinder-on-a-second-lever
kind: issue
title: The offset lane reads plane × cylinder on its closed form over the edge's region, ahead of the section value that builds the pair
status: closed
opened: 2026-12-06
priority: P2
refs: [the-elsewhere-pairs-are-spelled-three-times]
closed: 2026-12-07
pr: 8677
---


Filed by SHELL's one-dispatch unit (`the-elsewhere-pairs-are-spelled-three-times`, PR 8611).

`topo` `offset_derive::closed_candidates` opens with a bypass. For a plane and a cylinder it reads `geom_brep::intersect::plane_cylinder_section` over `region`, the old edge's `Reach`, so its pose rows are levered at the edge (`hinge_lever`, `turn_lever`). It never asks `geom_brep::pair_section`, whose `Arm::PlaneCylinder` builds every pose of the pair: `PlaneCylinderPose::decide` over `region.ball()` (`pair_section/conic_pairs.rs`). That is two readings of one pose at two levers, which D3 "One reading per question" forbids. The two can decide a pose differently inside the band.

The bypass is also the reason `closed_candidates` still matches on kinds ahead of the value.

## Shape

Either the value's plane × cylinder pose reads its rows at the reach its consumer hands it, so the offset lane reads the built section through `listed`; or the closed form is the one reading and the value takes it. Measure first which offset rows and `replace_face` `pose_reach_rows` move when the lane reads the value. The lever is what those rows pin.

## Closed (2026-12-07, PR 8677)

The offset lane's plane×cylinder bypass is deleted: the lane reads the pair on the section value, over the moved region. No row moved. A differential over 3545 plane×cylinder reads found 16 that differ only in the last ulp of a `Line` origin, and none in branch, selection or refusal. The gate (`route_pose`) still reads plane×cylinder's own pose over the edge's Reach; that is the gate's pose read, not a second lever in the lane.
