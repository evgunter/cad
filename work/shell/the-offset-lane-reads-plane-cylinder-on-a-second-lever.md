---
id: the-offset-lane-reads-plane-cylinder-on-a-second-lever
kind: issue
title: The offset lane reads plane × cylinder on its closed form over the edge's region, ahead of the section value that builds the pair
status: open
opened: 2026-12-06
priority: P2
refs: [the-elsewhere-pairs-are-spelled-three-times]
---


Filed by SHELL's one-dispatch unit (`the-elsewhere-pairs-are-spelled-three-times`, PR 8611).

`topo` `offset_derive::closed_candidates` opens with a bypass. For a plane and a cylinder it reads `geom_brep::intersect::plane_cylinder_section` over `region`, the old edge's `Reach`, so its pose rows are levered at the edge (`hinge_lever`, `turn_lever`). It never asks `geom_brep::pair_section`, whose `Arm::PlaneCylinder` builds every pose of the pair: `PlaneCylinderPose::decide` over `region.ball()` (`pair_section/conic_pairs.rs`). That is two readings of one pose at two levers, which D3 "One reading per question" forbids. The two can decide a pose differently inside the band.

The bypass is also the reason `closed_candidates` still matches on kinds ahead of the value.

## Shape

Either the value's plane × cylinder pose reads its rows at the reach its consumer hands it, so the offset lane reads the built section through `listed`; or the closed form is the one reading and the value takes it. Measure first which offset rows and `replace_face` `pose_reach_rows` move when the lane reads the value. The lever is what those rows pin.
